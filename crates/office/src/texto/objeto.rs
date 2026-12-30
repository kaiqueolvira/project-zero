//! Objeto dentro do documento: planilha, outro documento, apresentação, modelo 3D ou qualquer arquivo, guardado junto ou vinculado.
use crate::{comum::*, planilha, slides};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{s, Ctx};

const LIM: usize = 50 << 20;
fn ext(n: &str) -> String { n.rsplit(['/', '\\']).next().unwrap_or("").rsplit_once('.').map_or(String::new(), |x| x.1.to_lowercase()) }
fn so_nome(n: &str) -> String { n.rsplit(['/', '\\']).next().unwrap_or("objeto").into() }
/// App que edita o arquivo por dentro do documento.
fn app_de(e: &str) -> Option<&'static str> { Some(match e { "xlsx" => "planilha", "docx" => "texto", "pptx" => "slides", _ => return None }) }
pub fn prog_id(e: &str) -> &'static str { match e { "xlsx" => "Excel.Sheet.12", "xlsm" => "Excel.SheetMacroEnabled.12", "docx" => "Word.Document.12", "pptx" => "PowerPoint.Show.12", _ => "Package" } }
fn trecho(l: &planilha::livro::Livro, a: &Value) -> Result<(usize, String)> {
    let i = match a["aba"].as_str() { Some(x) => l.abas.iter().position(|q| q.nome.to_lowercase() == x.to_lowercase()).ok_or_else(|| anyhow!("planilha não encontrada: {x}"))?, None => l.ativa.min(l.abas.len() - 1) };
    let (x, y) = match a["ref"].as_str().filter(|r| !r.is_empty()) { Some(r) => { let mut p = r.split(':').map(|q| planilha::formula::le_ref(&q.replace('$', "")).map(|z| z.a)); let x = p.next().flatten().ok_or_else(|| anyhow!("intervalo inválido: {r}"))?; let y = p.next().flatten().unwrap_or(x); ((x.0.min(y.0), x.1.min(y.1)), (x.0.max(y.0), x.1.max(y.1))) } None => { let u = l.abas[i].usado(); ((0, 0), (u.0.clamp(4, 60), u.1.clamp(2, 14))) } };
    Ok((i, planilha::edita::retrato(l, i, x, y)?))
}
/// Imagem que representa o arquivo no documento.
fn retrato(c: &Ctx, nome: &str, d: &[u8], a: &Value) -> Result<(Vec<u8>, f64)> {
    let e = ext(nome); if a["icone"] != true { match e.as_str() {
        "xlsx" | "xlsm" | "xls" | "xlsb" | "ods" => { let l = if matches!(e.as_str(), "xlsx" | "xlsm") { planilha::le::ler(d)?.0 } else { planilha::formatos::ler(d, &e)?.0 }; return Ok((png(&trecho(&l, a)?.1, 2.)?, 2.)) }
        "docx" => { let p = super::pagina::paginar(&super::docx::ler(d)?, false)?; return Ok((super::recorta(&png(&p.paginas[0].svg, 2.)?)?, 2.)) }
        "pptx" => { let m = slides::le::le(d)?; let r = chama(slides::app(), c, "exportar", &json!({"modelo":m,"formato":"png","slides":[1],"nome":"objeto"}))?; let x = de_b64(t(&r, "dados"))?; let w = image::load_from_memory(&x)?.width() as f64; return Ok((x, w / 420.)) }
        "glb" | "stl" | "obj" | "ply" | "3mf" | "fbx" => { let mut o = json!({"dados":para_b64(d),"w":300,"h":300,"giroX":-20,"giroY":30,"zoom3":1}); for q in ["giroX", "giroY", "zoom3"] { if a[q].is_number() { o[q] = a[q].clone() } } return Ok((planilha::modelo3d::desenha(&o)?, 2.)) }
        _ => {} } }
    let ex: String = e.to_uppercase().chars().take(4).collect(); let curto: String = nome.chars().take(26).collect(); let cor = match e.as_str() { "xlsx" | "xls" | "csv" | "ods" => "#107c41", "docx" | "doc" | "rtf" => "#185abd", "pptx" | "ppt" => "#c43e1c", "pdf" => "#b3261e", _ => "#5a5a5a" };
    Ok((png(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"120\" height=\"70\"><path d=\"M43 3h24l11 11v32h-35z\" fill=\"#fff\" stroke=\"#5a5a5a\"/><path d=\"M67 3v11h11\" fill=\"none\" stroke=\"#5a5a5a\"/><rect x=\"38\" y=\"24\" width=\"34\" height=\"15\" rx=\"2\" fill=\"{cor}\"/><text x=\"55\" y=\"35\" font-family=\"Segoe UI\" font-size=\"10\" font-weight=\"bold\" fill=\"#fff\" text-anchor=\"middle\">{}</text><text x=\"60\" y=\"62\" font-family=\"Segoe UI\" font-size=\"9\" fill=\"#1a1a1a\" text-anchor=\"middle\">{}</text></svg>", esc(&ex), esc(&curto)), 3.)?, 3.))
}
fn chama(app: so_core::App, c: &Ctx, nome: &str, a: &Value) -> Result<Value> { let m = app.cmds.iter().find(|m| m.name == nome).ok_or_else(|| anyhow!("comando interno ausente: {nome}"))?; (m.run)(c, a) }
fn vazio(c: &Ctx, e: &str) -> Result<Vec<u8>> { match e { "xlsx" => planilha::grava::gravar(&planilha::livro::Livro::novo()), "docx" => super::docx::gravar(&super::estilos::doc_vazio(), &[]), "pptx" => slides::gravar(&chama(slides::app(), c, "novo", &json!({}))?), _ => bail!("tipo de objeto desconhecido: {e}") } }
/// Um vínculo só é lido deste computador: endereço de rede ou da internet vindo de um documento é recusado.
fn local(c: &str) -> Result<()> { if c.replace('/', "\\").starts_with("\\\\") || c.contains("://") { bail!("só arquivos deste computador podem ser vinculados") } if !std::path::Path::new(c).is_absolute() { bail!("o caminho precisa ser absoluto") } Ok(()) }
/// Atributos da imagem que representa o objeto: {src, w, h, obj}.
pub fn criar(c: &Ctx, a: &Value) -> Result<Value> {
    let vinc = a["vinculo"] == true; let (nome, d) = if let Some(e) = a["novo"].as_str() { (format!("{}.{e}", match e { "xlsx" => "Planilha", "docx" => "Documento", _ => "Apresentação" }), vazio(c, e)?) } else { if let Some(p) = a["caminho"].as_str() { local(p)? } else if vinc { bail!("para vincular, informe o caminho do arquivo") } dados_de(a)? };
    if d.len() > LIM { bail!("arquivo maior que 50 MB: use um vínculo menor") } let curto = so_nome(&nome); let (img, esc) = retrato(c, &curto, &d, a)?; let im = image::load_from_memory(&img)?; let (mut w, mut h) = (im.width() as f64 / esc, im.height() as f64 / esc); if w > 600. { h *= 600. / w; w = 600. } if h > 800. { w *= 800. / h; h = 800. }
    let mut o = json!({"nome":curto}); if vinc { o["vinc"] = a["caminho"].clone() } else { o["dados"] = json!(para_b64(&d)) } for q in ["icone", "aba", "ref", "giroX", "giroY", "zoom3"] { if !a[q].is_null() && a[q] != false && a[q] != "" { o[q] = a[q].clone() } }
    Ok(json!({"src":format!("data:image/png;base64,{}", para_b64(&img)),"w":w.round(),"h":h.round(),"obj":o}))
}
fn pasta(c: &Ctx) -> std::path::PathBuf { c.dir.join(".objetos") }
/// Põe o arquivo do objeto num temporário para o app dele editar.
pub fn editar(c: &Ctx, a: &Value) -> Result<Value> {
    let o = &a["obj"]; let nome = so_nome(t(o, "nome")); let ap = app_de(&ext(&nome)).ok_or_else(|| anyhow!("este tipo de arquivo não é editado aqui: salve uma cópia"))?; if let Some(v) = o["vinc"].as_str() { local(v)?; if !std::path::Path::new(v).is_file() { bail!("arquivo vinculado não encontrado: {v}") } return Ok(json!({"caminho":v,"app":ap,"vinculo":true})) }
    let d = de_b64(t(o, "dados"))?; let q = pasta(c).join(format!("{:x}", chrono::Local::now().timestamp_nanos_opt().unwrap_or(0))); std::fs::create_dir_all(&q)?; let f = q.join(so_core::safe_name(&nome)?); std::fs::write(&f, d)?; Ok(json!({"caminho":f.to_string_lossy(),"app":ap}))
}
/// Lê de volta o temporário editado e refaz a imagem.
pub fn concluir(c: &Ctx, a: &Value) -> Result<Value> {
    let f = std::path::PathBuf::from(s(a, "caminho")?); let (raiz, real) = (pasta(c).canonicalize()?, f.canonicalize()?); if !real.starts_with(&raiz) { bail!("esse arquivo não é de um objeto aberto") } let mut q = a["obj"].clone(); if !q.is_object() { q = json!({}) } q["nome"] = json!(so_nome(&f.to_string_lossy())); q["dados"] = json!(para_b64(&std::fs::read(&real)?));
    let r = if a["descartar"] == true { Ok(json!({"ok":true})) } else { criar(c, &q) }; if let Some(p) = real.parent().filter(|p| **p != raiz) { let _ = std::fs::remove_dir_all(p); } r
}

// ---------- texto vinculado (INCLUDETEXT) ----------
fn abre(c: &str) -> Result<Value> { local(c)?; let p = std::path::Path::new(c); let d = ler_arquivo(p)?; match ext(c).as_str() { "docx" | "docm" => super::docx::ler(&d), "txt" | "md" => Ok(super::md::de_markdown(&String::from_utf8_lossy(&d))), e => bail!("não sei ler texto de .{e}") } }
fn puro(v: &Value) -> String { if t(v, "type") == "text" { return t(v, "text").into() } lista(&v["content"]).iter().map(puro).collect() }
fn paragrafos(v: &Value, o: &mut Vec<String>) { if t(v, "type") == "paragraph" { o.push(puro(v)) } else { lista(&v["content"]).iter().for_each(|x| paragrafos(x, o)) } }
/// Texto do arquivo todo ou de um indicador dele.
pub fn texto_de(c: &str, marca: Option<&str>) -> Result<String> { let m = abre(c)?; let s = match marca { Some(k) => super::campos::indicadores(&m).remove(k).ok_or_else(|| anyhow!("indicador não encontrado em {}: {k}", so_nome(c)))?, None => { let mut v = vec![]; paragrafos(&m, &mut v); v.join("\n") } }; Ok(s.chars().take(200_000).collect()) }
/// Põe um item na posição `em` (em letras) do parágrafo, partindo o texto se for preciso.
fn poe_em(p: &mut Value, em: usize, item: Value) {
    let mut o = vec![]; let mut k = 0; let mut item = Some(item); for x in lista(&p["content"]) { let q = puro(x).chars().count(); if item.is_some() && em <= k + q { if em == k { o.push(item.take().unwrap()); o.push(x.clone()) } else if em == k + q || t(x, "type") != "text" { o.push(x.clone()); o.push(item.take().unwrap()) } else { let cs: Vec<char> = t(x, "text").chars().collect(); let (mut a, mut b) = (x.clone(), x.clone()); a["text"] = json!(cs[..em - k].iter().collect::<String>()); b["text"] = json!(cs[em - k..].iter().collect::<String>()); o.push(a); o.push(item.take().unwrap()); o.push(b) } } else { o.push(x.clone()) } k += q }
    if let Some(i) = item { o.push(i) } p["content"] = json!(o);
}
pub fn vincular_texto(c: &Ctx, a: &Value) -> Result<Value> {
    let cam = s(a, "caminho")?; let instr = |m: &str| format!("INCLUDETEXT \"{}\"{}", cam.replace('\\', "\\\\"), if m.is_empty() { String::new() } else { format!(" {m}") }); let limpo = |x: &str| x.replace('\u{a0}', " ").trim().to_owned(); let ls: Vec<String> = t(a, "texto").lines().map(limpo).filter(|x| !x.is_empty()).collect();
    let mut m = abre(cam)?; if ls.is_empty() { return Ok(json!({"instrucao":instr(""),"valor":texto_de(cam, None)?})) } if ext(cam) != "docx" { bail!("só dá para vincular um trecho de arquivos .docx") }
    let ps: Vec<(usize, String)> = lista(&m["content"]).iter().enumerate().filter(|x| t(x.1, "type") == "paragraph").map(|(i, x)| (i, puro(x).replace('\u{a0}', " "))).filter(|x| !x.1.trim().is_empty()).collect(); let u = ls.len() - 1;
    let i = (0..ps.len().saturating_sub(u)).find(|i| if u == 0 { ps[*i].1.contains(&ls[0]) } else { ps[*i].1.trim_end().ends_with(&ls[0]) && (1..u).all(|k| ps[i + k].1.trim() == ls[k]) && ps[i + u].1.trim_start().starts_with(&ls[u]) }).ok_or_else(|| anyhow!("não achei esse trecho em {}: salve o documento de origem e copie de novo", so_nome(cam)))?;
    let conta = |s: &str, b: usize| s[..b].chars().count(); let (p0, t0) = &ps[i]; let (p1, t1) = &ps[i + u]; let a0 = if u == 0 { t0.find(&ls[0]) } else { t0.rfind(&ls[0]) }.unwrap_or(0); let b0 = if u == 0 { a0 } else { t1.find(&ls[u]).unwrap_or(0) } + ls[u].len(); let (ca, cb) = (conta(t0, a0), conta(t1, b0)); let (p0, p1) = (*p0, *p1);
    let tem = super::campos::indicadores(&m); let nome = (1..).map(|k| format!("OLE_LINK{k}")).find(|k| !tem.contains_key(k)).unwrap(); let p = std::path::Path::new(cam); if !perdas(&ler_arquivo(p)?).is_empty() { bail!("{} tem partes que o Texto não guarda: abra e salve uma cópia antes de vincular", so_nome(cam)) }
    poe_em(&mut m["content"][p1], cb, json!({"type":"indicador","attrs":{"nome":nome,"x":"fim"}})); poe_em(&mut m["content"][p0], ca, json!({"type":"indicador","attrs":{"nome":nome,"x":"ini"}})); let _t = trava(p)?; grava_doc(c, p, &super::docx::gravar(&m, &[])?)?; Ok(json!({"instrucao":instr(&nome),"valor":texto_de(cam, Some(&nome))?}))
}

// ---------- .docx ----------
/// Conteúdo e extensão da parte guardada no pacote.
pub fn parte(o: &Value) -> Result<(String, Vec<u8>)> { let d = de_b64(t(o, "dados"))?; let e = ext(t(o, "nome")); Ok(if prog_id(&e) != "Package" { (e, d) } else { ("bin".into(), planilha::inserir::ole(t(o, "nome"), &d)?) }) }
/// O que o .docx não tem onde guardar vai no título da imagem do objeto.
pub fn titulo(o: &Value) -> String { let mut v = json!({}); for q in ["aba", "ref", "giroX", "giroY", "zoom3"] { if !o[q].is_null() { v[q] = o[q].clone() } } if v.as_object().is_some_and(|m| m.is_empty()) { t(o, "nome").into() } else { v["nome"] = o["nome"].clone(); format!("so:{v}") } }
/// Objeto lido do pacote: nome da parte, bytes, título e se aparece como ícone.
pub fn lido(parte: &str, d: &[u8], titulo: &str, icone: bool) -> Value {
    let extra: Value = titulo.strip_prefix("so:").and_then(|x| serde_json::from_str(x).ok()).unwrap_or(Value::Null); let (nome, d) = planilha::inserir::de_ole(d).unwrap_or_else(|| (so_nome(parte), d.to_vec())); let nome = extra["nome"].as_str().filter(|x| ext(x) == ext(&nome)).map(String::from).unwrap_or(if titulo.starts_with("so:") || ext(titulo) != ext(&nome) { nome } else { titulo.into() });
    let mut o = json!({"nome":so_nome(&nome),"dados":para_b64(&d)}); poe_extra(&mut o, &extra); if icone { o["icone"] = json!(true) } o
}
pub fn poe_extra(o: &mut Value, extra: &Value) { for q in ["giroX", "giroY", "zoom3"] { if extra[q].is_number() { o[q] = extra[q].clone() } } for q in ["aba", "ref"] { if extra[q].is_string() { o[q] = extra[q].clone() } } }
#[cfg(test)]
mod testes { use super::*;
    #[test] fn objetos() {
        let c = Ctx { dir: std::env::temp_dir().join("so-obj-teste"), headless: true }; for e in ["xlsx", "docx", "pptx"] { let v = criar(&c, &json!({"novo":e})).unwrap(); assert!(v["w"].as_f64().unwrap() > 20., "{e}"); let (x, d) = parte(&v["obj"]).unwrap(); assert_eq!(x, e); assert!(d.starts_with(b"PK")) }
        let v = criar(&c, &json!({"nome":"nota.txt","dados":para_b64(b"oi")})).unwrap(); let (x, d) = parte(&v["obj"]).unwrap(); assert_eq!(x, "bin"); let q = lido("word/embeddings/oleObject1.bin", &d, &titulo(&v["obj"]), true); assert_eq!((t(&q, "nome"), t(&q, "dados")), ("nota.txt", para_b64(b"oi").as_str()));
        for p in ["\\\\casa\\a.xlsx", "http://a/b.xlsx", "a.xlsx"] { assert!(criar(&c, &json!({"caminho":p,"vinculo":true})).is_err()) }
        let p = c.dir.join("origem.docx"); std::fs::create_dir_all(&c.dir).unwrap(); std::fs::write(&p, super::super::docx::gravar(&super::super::md::de_markdown("Antes do trecho certo aqui\n\nLinha dois\n\nFim da história"), &[]).unwrap()).unwrap(); let cam = p.to_string_lossy().into_owned();
        let v = vincular_texto(&c, &json!({"caminho":cam,"texto":"trecho certo"})).unwrap(); assert_eq!(v["valor"], "trecho certo"); assert!(t(&v, "instrucao").ends_with("OLE_LINK1")); let v = vincular_texto(&c, &json!({"caminho":cam,"texto":"certo aqui\nLinha dois\nFim"})).unwrap(); let w = t(&v, "valor").replace('\n', ""); assert_eq!(w, "certo aquiLinha doisFim"); assert!(vincular_texto(&c, &json!({"caminho":cam,"texto":"não existe"})).is_err()); assert_eq!(texto_de(&cam, Some("OLE_LINK1")).unwrap(), "trecho certo");
        assert!(concluir(&c, &json!({"caminho":"C:\\Windows\\win.ini"})).is_err()); let _ = std::fs::remove_dir_all(&c.dir);
    }
}
