//! Alertas de dados, central de avisos e assinaturas: o relatório sai sozinho no horário marcado, numa pasta deste computador.
use super::{consulta::lista, painel, Loja};
use crate::{novo_id, txt};
use anyhow::{anyhow, bail, Result};
use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use serde_json::{json, Value};
use so_core::{s, Ctx};
use std::sync::Mutex;

static VEZ: Mutex<()> = Mutex::new(());
fn arq(c: &Ctx) -> std::path::PathBuf { c.dir.join("alertas.json") }
fn ler(c: &Ctx) -> Value { std::fs::read(arq(c)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_else(|| json!({"alertas": [], "avisos": [], "assinaturas": []})) }
pub fn editar<R>(c: &Ctx, f: impl FnOnce(&mut Value) -> Result<R>) -> Result<R> { let _v = VEZ.lock().unwrap_or_else(|e| e.into_inner()); let mut d = ler(c); let a = d.clone(); let r = f(&mut d)?; if d != a { so_core::save(&arq(c), d.to_string().as_bytes())? } Ok(r) }
const F: &str = "%Y-%m-%dT%H:%M:%S";
fn agora() -> NaiveDateTime { chrono::Local::now().naive_local() }
fn data(t: &str) -> Option<NaiveDateTime> { NaiveDateTime::parse_from_str(t, F).ok().or_else(|| NaiveDate::parse_from_str(t.get(..10)?, "%Y-%m-%d").ok().map(|d| d.and_time(NaiveTime::MIN))) }
fn numero(v: f64) -> String { let t = format!("{v:.2}"); let t = t.trim_end_matches('0').trim_end_matches('.'); let (i, d) = t.split_once('.').unwrap_or((t, "")); let neg = i.starts_with('-'); let i = i.trim_start_matches('-'); let mut o = String::new(); for (k, ch) in i.chars().enumerate() { if k > 0 && (i.len() - k) % 3 == 0 { o.push('.') } o.push(ch) } format!("{}{o}{}{d}", if neg { "-" } else { "" }, if d.is_empty() { "" } else { "," }) }

pub fn ver(c: &Ctx, _: &Value) -> Result<Value> { let mut d = ler(c); let n = lista(&d, "avisos").iter().filter(|x| x["lido"] != true).count(); d["novos"] = json!(n); for a in super::arr(&mut d, "assinaturas") { a["proxima"] = proxima(a, agora()).map_or(Value::Null, |x| json!(x.format(F).to_string())) } Ok(d) }
/// Valor do alvo: bloco de painel ou visual de relatório.
fn valor(c: &Ctx, x: &Value) -> Result<f64> {
    let r = if !txt(x, "painel").is_empty() { painel::bloco_ver(c, &json!({"painel": x["painel"], "id": x["bloco"]}))? } else { super::consultar_visual(c, &json!({"relatorio": x["relatorio"], "pagina": x["pagina"], "id": x["id"], "sem_svg": true}))? };
    let m = txt(x, "medida"); let d = &r["dados"]; if !m.is_empty() { if let Some(k) = lista(d, "cartoes").iter().find(|k| txt(k, "nome") == m) { return k["valor"].as_f64().ok_or_else(|| anyhow!("'{m}' está vazio")) } if let Some(k) = lista(d, "series").iter().find(|k| txt(k, "nome") == m) { return Ok(lista(k, "valores").iter().filter_map(Value::as_f64).sum()) } bail!("o visual não mostra mais '{m}'") }
    painel::valor_de(d).as_f64().or_else(|| lista(&d["series"][0], "valores").iter().filter_map(Value::as_f64).reduce(f64::max)).ok_or_else(|| anyhow!("este bloco não mostra um número"))
}
pub fn salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let n = &a["alerta"]; if !n.is_object() { bail!("'alerta' é um objeto") }
    editar(c, |d| {
        let l = super::arr(d, "alertas"); let id = txt(n, "id").to_owned(); let mut x = if id.is_empty() { if l.len() >= 250 { bail!("o limite é de 250 alertas") } json!({"id": novo_id("a"), "ligado": true, "frequencia": "dia"}) } else { l.iter().find(|x| txt(x, "id") == id).cloned().ok_or_else(|| anyhow!("alerta não encontrado"))? };
        super::mescla(&mut x, n); if !["acima", "abaixo"].contains(&txt(&x, "condicao")) { bail!("a condição é acima ou abaixo") } if !x["limite"].is_number() { bail!("informe o limite") } if !["hora", "dia"].contains(&txt(&x, "frequencia")) { bail!("a frequência é hora ou dia") } let v = valor(c, &x["alvo"])?; x["valor"] = json!(v);
        if txt(&x, "nome").trim().is_empty() { x["nome"] = json!(format!("{} de {}", if txt(&x, "condicao") == "acima" { "Acima" } else { "Abaixo" }, numero(x["limite"].as_f64().unwrap_or(0.0)))) } if !n["limite"].is_null() || !n["condicao"].is_null() { x["ultimo"] = Value::Null }
        let id = x["id"].clone(); match l.iter_mut().find(|y| y["id"] == id) { Some(y) => *y = x, None => l.push(x) } Ok(json!({"id": id, "valor": v}))
    })
}
pub fn excluir(c: &Ctx, a: &Value) -> Result<Value> { let id = s(a, "id")?; editar(c, |d| { for k in ["alertas", "assinaturas"] { let l = super::arr(d, k); let n = l.len(); l.retain(|x| txt(x, "id") != id); if l.len() < n { return Ok(json!({"ok": true})) } } bail!("não encontrado") }) }
/// Nomes dos fluxos da nuvem, para o alerta escolher.
pub fn fluxos(_: &Ctx, _: &Value) -> Result<Value> { let r = so_core::outro_app("fluxos", "listar", &json!({}))?; let l = ["fluxos", "itens"].iter().find_map(|k| r[*k].as_array()).cloned().or_else(|| r.as_array().cloned()).unwrap_or_default(); Ok(json!({"fluxos": l.iter().filter(|x| txt(x, "tipo") != "desktop").map(|x| x["nome"].clone()).collect::<Vec<_>>()})) }
/// Central: marcar lidos ou limpar.
pub fn central(c: &Ctx, a: &Value) -> Result<Value> { let id = txt(a, "id").to_owned(); let ac = s(a, "acao")?.to_owned(); editar(c, |d| { let l = super::arr(d, "avisos"); match &*ac { "lido" => for x in l.iter_mut() { if id.is_empty() || txt(x, "id") == id { x["lido"] = json!(true) } }, "excluir" => l.retain(|x| !id.is_empty() && txt(x, "id") != id), _ => bail!("ação desconhecida: {ac}") } Ok(json!({"ok": true})) }) }
fn avisa(d: &mut Value, v: Value) { let l = super::arr(d, "avisos"); let mut v = v; v["id"] = json!(novo_id("n")); v["quando"] = json!(agora().format(F).to_string()); l.insert(0, v); l.truncate(500) }

/// Confere os alertas e gera as assinaturas vencidas. `relatorio` limita aos de um relatório que acabou de atualizar.
pub fn conferir(c: &Ctx, a: &Value) -> Result<Value> {
    let ja = agora(); let (mut dis, mut er, mut ger) = (vec![], vec![], vec![]); let d = ler(c); let forca = a["forcar"] == true;
    for x in lista(&d, "alertas") {
        if x["ligado"] == false { continue } let v = match valor(c, &x["alvo"]) { Ok(v) => v, Err(e) => { er.push(json!({"alerta": x["nome"], "erro": e.to_string()})); continue } }; let lim = x["limite"].as_f64().unwrap_or(0.0); let acima = txt(x, "condicao") == "acima"; let bate = if acima { v > lim } else { v < lim };
        let passou = data(txt(x, "ultimo")).is_none_or(|u| ja - u >= if txt(x, "frequencia") == "hora" { Duration::hours(1) } else { Duration::days(1) }); let toca = bate && (passou || forca);
        editar(c, |d| { if let Some(y) = super::arr(d, "alertas").iter_mut().find(|y| y["id"] == x["id"]) { y["valor"] = json!(v); y["conferido"] = json!(ja.format(F).to_string()); if toca { y["ultimo"] = json!(ja.format(F).to_string()) } } if toca { avisa(d, json!({"tipo": "alerta", "alerta": x["id"], "titulo": x["nome"], "texto": format!("O valor é {} e passou do limite: {} de {}", numero(v), if acima { "acima" } else { "abaixo" }, numero(lim)), "alvo": x["alvo"]})) } Ok(()) })?;
        if toca { dis.push(json!({"alerta": x["nome"], "valor": v})); let f = txt(x, "fluxo"); if !f.is_empty() { if let Err(e) = so_core::outro_app("fluxos", "executar", &json!({"fluxo": f, "entradas": {"alerta": x["nome"], "valor": v, "limite": lim, "condicao": x["condicao"]}})) { er.push(json!({"alerta": x["nome"], "erro": format!("o fluxo não rodou: {e}")})) } } }
    }
    let so = txt(a, "relatorio");
    for x in lista(&d, "assinaturas") {
        if x["ligada"] == false { continue } let t = &x["quando"]; let vence = if txt(t, "tipo") == "atualizacao" { !so.is_empty() && txt(x, "relatorio") == so && vale(x, ja) } else { let u = data(txt(x, "ultima")).or_else(|| data(txt(x, "criada"))).unwrap_or(ja); proxima(x, u).is_some_and(|p| p <= ja) };
        if vence { match gera(c, x) { Ok(v) => ger.push(v), Err(e) => { er.push(json!({"assinatura": x["nome"], "erro": e.to_string()})); editar(c, |d| { if let Some(y) = super::arr(d, "assinaturas").iter_mut().find(|y| y["id"] == x["id"]) { y["ultima"] = json!(ja.format(F).to_string()); y["erro"] = json!(e.to_string()) } avisa(d, json!({"tipo": "erro", "titulo": x["nome"], "texto": format!("A assinatura não saiu: {e}")})); Ok(()) })? } } }
    }
    if !dis.is_empty() || !ger.is_empty() { crate::avisa_tela(&c.dir); } Ok(json!({"disparados": dis, "geradas": ger, "erros": er}))
}

// ---------- assinaturas ----------
fn hora(t: &str) -> Option<NaiveTime> { NaiveTime::parse_from_str(t, "%H:%M").ok() }
fn vale(x: &Value, q: NaiveDateTime) -> bool { let d = |k: &str| NaiveDate::parse_from_str(txt(x, k).get(..10).unwrap_or(""), "%Y-%m-%d").ok(); d("inicio").is_none_or(|i| q.date() >= i) && d("fim").is_none_or(|f| q.date() <= f) }
/// Primeiro horário depois de `de`. O fuso da assinatura converte para a hora deste computador.
pub fn proxima(x: &Value, de: NaiveDateTime) -> Option<NaiveDateTime> {
    use chrono::TimeZone; let t = &x["quando"]; let tipo = txt(t, "tipo"); let h = hora(txt(t, "hora"))?; if tipo == "atualizacao" || x["ligada"] == false { return None }
    let tz: Option<chrono_tz::Tz> = txt(t, "fuso").parse().ok(); let cv = |q: NaiveDateTime| -> Option<NaiveDateTime> { match tz { Some(z) => Some(z.from_local_datetime(&q).earliest()?.with_timezone(&chrono::Local).naive_local()), None => Some(q) } };
    let dias: Vec<i64> = lista(t, "dias").iter().filter_map(Value::as_i64).collect(); let ini = NaiveDate::parse_from_str(txt(x, "inicio").get(..10).unwrap_or(""), "%Y-%m-%d").ok().unwrap_or(de.date()).max(de.date()) - Duration::days(1);
    if tipo == "hora" { let mut q = ini.and_time(h); for _ in 0..24 * 400 { if let Some(p) = cv(q) { if p > de && vale(x, q) { return Some(p) } } q += Duration::hours(1) } return None }
    for k in 0..800 { let d = ini + Duration::days(k); let ok = match tipo { "semana" => dias.contains(&(d.weekday().num_days_from_sunday() as i64)), "mes" => { let u = NaiveDate::from_ymd_opt(d.year() + (d.month() / 12) as i32, d.month() % 12 + 1, 1).map_or(28, |z| (z - Duration::days(1)).day()) as i64; dias.iter().any(|q| *q == d.day() as i64 || *q > u && d.day() as i64 == u) } _ => true }; if ok { let q = d.and_time(h); if let Some(p) = cv(q) { if p > de && vale(x, q) { return Some(p) } } } } None
}
pub fn assinatura_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let n = &a["assinatura"]; if !n.is_object() { bail!("'assinatura' é um objeto") }
    editar(c, |d| {
        let l = super::arr(d, "assinaturas"); let id = txt(n, "id").to_owned(); let mut x = if id.is_empty() { json!({"id": novo_id("s"), "ligada": true, "formato": "pdf", "criada": agora().format(F).to_string(), "quando": {"tipo": "dia", "hora": "08:00"}}) } else { l.iter().find(|x| txt(x, "id") == id).cloned().ok_or_else(|| anyhow!("assinatura não encontrada"))? };
        super::mescla(&mut x, n); let t = &x["quando"]; let tp = txt(t, "tipo"); if !["hora", "dia", "semana", "mes", "atualizacao"].contains(&tp) { bail!("a frequência é hora, dia, semana, mes ou atualizacao") } if tp != "atualizacao" { let h = hora(txt(t, "hora")).ok_or_else(|| anyhow!("horário inválido: use HH:MM"))?; if h.minute() % 15 != 0 { bail!("o horário é em ponto ou aos 15, 30 e 45 minutos") } } if ["semana", "mes"].contains(&tp) && lista(t, "dias").is_empty() { bail!("escolha os dias") } if !txt(t, "fuso").is_empty() && txt(t, "fuso").parse::<chrono_tz::Tz>().is_err() { bail!("fuso desconhecido") }
        if !["pdf", "png", "pptx"].contains(&txt(&x, "formato")) { bail!("o formato é pdf, pptx ou png") } let r = txt(&x, "relatorio").to_owned(); let pn = txt(&x, "painel").to_owned(); if r.is_empty() == pn.is_empty() { bail!("escolha um relatório ou um painel") } if !r.is_empty() { Loja::new(c).ler(&r)?; } else { painel::loja(c).ler(&pn)?; }
        if txt(&x, "nome").trim().is_empty() { x["nome"] = json!(if r.is_empty() { &pn } else { &r }) } let id = x["id"].clone(); if l.iter().filter(|y| y["id"] != id && (!r.is_empty() && txt(y, "relatorio") == r || !pn.is_empty() && txt(y, "painel") == pn)).count() >= 24 { bail!("o limite é de 24 assinaturas por relatório ou painel") }
        let p = proxima(&x, agora()); match l.iter_mut().find(|y| y["id"] == id) { Some(y) => *y = x, None => l.push(x) } Ok(json!({"id": id, "proxima": p.map(|p| p.format(F).to_string())}))
    })
}
pub fn assinatura_rodar(c: &Ctx, a: &Value) -> Result<Value> { let id = s(a, "id")?; let d = ler(c); let x = lista(&d, "assinaturas").iter().find(|x| txt(x, "id") == id).ok_or_else(|| anyhow!("assinatura não encontrada"))?; gera(c, x) }
fn gera(c: &Ctx, x: &Value) -> Result<Value> {
    let (pags, texto) = paginas(c, x)?; if pags.len() > 50 { bail!("a assinatura leva no máximo 50 páginas") } let nome = txt(x, "nome").replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], " "); let ja = agora(); let f = txt(x, "formato");
    let b = match f { "png" => super::desenho::png(&pags[0].1, 2.0)?, "pptx" => pptx(&pags.iter().map(|(n, s)| Ok((n.clone(), super::desenho::png(s, 1.5)?))).collect::<Result<Vec<_>>>()?)?, _ => super::desenho::pdf(&pags.iter().map(|p| p.1.clone()).collect::<Vec<_>>())? }; if b.len() > 25 << 20 { bail!("o anexo passou de 25 MB") }
    let resumo = if x["resumo_ia"] == true { c.ai("Resuma em até três frases, em português, os números deste relatório. Use só os números dados.", &texto).unwrap_or_else(|e| format!("Resumo indisponível: {e}")) } else { String::new() };
    let p = c.dir.join("assinaturas").join(so_core::safe_name(nome.trim())?).join(format!("{} {}.{f}", nome.trim(), ja.format("%Y-%m-%d %Hh%M"))); so_core::save(&p, &b)?; let cam = p.to_string_lossy().into_owned();
    editar(c, |d| { if let Some(y) = super::arr(d, "assinaturas").iter_mut().find(|y| y["id"] == x["id"]) { y["ultima"] = json!(ja.format(F).to_string()); y["erro"] = Value::Null } avisa(d, json!({"tipo": "assinatura", "assinatura": x["id"], "titulo": x["nome"], "texto": if resumo.is_empty() { "O relatório está pronto".to_owned() } else { resumo.clone() }, "arquivo": cam})); Ok(()) })?;
    Ok(json!({"assinatura": x["nome"], "arquivo": cam, "paginas": pags.len(), "resumo": resumo}))
}
/// O arquivo gerado, para baixar pela tela.
pub fn arquivo(c: &Ctx, a: &Value) -> Result<Value> { let d = ler(c); let x = lista(&d, "avisos").iter().find(|x| txt(x, "id") == txt(a, "id")).ok_or_else(|| anyhow!("aviso não encontrado"))?; let p = std::path::PathBuf::from(txt(x, "arquivo")); if !p.starts_with(c.dir.join("assinaturas")) { bail!("este aviso não tem arquivo") } let b = std::fs::read(&p).map_err(|_| anyhow!("o arquivo não está mais na pasta"))?; let n = p.file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default(); let t = match n.rsplit('.').next().unwrap_or("") { "png" => "image/png", "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation", _ => "application/pdf" }; crate::saida(&json!({"caminho": a["caminho"], "sobrescrever": a["sobrescrever"]}), &n, t, &b) }
fn paginas(c: &Ctx, x: &Value) -> Result<(Vec<(String, String)>, String)> {
    super::imagens::pasta(&c.dir); let sel = lista(x, "filtros"); let mut tx = String::new(); let mut anota = |n: &str, d: &Value| { for k in lista(d, "cartoes") { tx += &format!("{n}: {} = {}\n", txt(k, "nome"), k["texto"].as_str().map_or_else(|| k["valor"].to_string(), str::to_owned)) } for k in lista(d, "series").iter().take(4) { let v: Vec<String> = lista(d, "categorias").iter().zip(lista(k, "valores")).take(12).map(|(a, b)| format!("{}: {b}", a.as_str().unwrap_or(""))).collect(); tx += &format!("{n}, {}: {}\n", txt(k, "nome"), v.join("; ")) } };
    if !txt(x, "painel").is_empty() { let pn = txt(x, "painel"); let d = painel::loja(c).ler(pn)?; let v = painel::desenho(c, pn, &d)?; for b in lista(&d, "blocos") { if ["visual", "tempo"].contains(&txt(b, "tipo")) { if let Ok(r) = painel::bloco_ver(c, &json!({"painel": pn, "id": b["id"]})) { anota(txt(b, "titulo"), &r["dados"]) } } } return Ok((vec![(pn.into(), v)], tx)) }
    let mut d = Loja::new(c).ler(txt(x, "relatorio"))?; super::tema::veste(&mut d); let m = super::modelo::carregar(&d, &c.dir)?; let mut o = vec![];
    for p in lista(&d, "paginas") { if let Some(so) = x["pagina"].as_str().filter(|x| !x.is_empty()) { if txt(p, "id") != so { continue } } else if p["oculta"] == true { continue } for v in lista(p, "visuais") { if v["oculto"] != true { if let Ok(r) = super::calcular(&d, &m, v, &super::filtros_de(&d, p, txt(v, "id")), sel, &json!({"sem_svg": true}), 400.0, 300.0, false) { anota(&super::titulo(v, &m), &r.dados) } } } o.push((txt(p, "nome").to_owned(), super::pagina_svg_com(&d, &m, p, sel))) }
    if o.is_empty() { bail!("nenhuma página para gerar") } Ok((o, tx))
}

/// Apresentação com uma imagem por slide.
pub fn pptx(l: &[(String, Vec<u8>)]) -> Result<Vec<u8>> {
    use std::io::Write; let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![])); let o = zip::write::SimpleFileOptions::default(); let x = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>"; let esc = super::grafico::esc; let (sw, sh) = (12_192_000i64, 6_858_000i64);
    let ns = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#; let rt = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"; let ct = "application/vnd.openxmlformats-officedocument.presentationml"; let rels = |v: &[(String, &str, String)]| format!("{x}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{}</Relationships>", v.iter().map(|(i, t, a)| format!("<Relationship Id=\"{i}\" Type=\"{rt}/{t}\" Target=\"{a}\"/>")).collect::<String>());
    let vazio = r#"<p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>"#; let mut fs: Vec<(String, Vec<u8>)> = vec![];
    fs.push(("[Content_Types].xml".into(), format!(r#"{x}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/><Override PartName="/ppt/presentation.xml" ContentType="{ct}.presentation.main+xml"/><Override PartName="/ppt/slideMasters/slideMaster1.xml" ContentType="{ct}.slideMaster+xml"/><Override PartName="/ppt/slideLayouts/slideLayout1.xml" ContentType="{ct}.slideLayout+xml"/><Override PartName="/ppt/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>{}</Types>"#, (1..=l.len()).map(|i| format!(r#"<Override PartName="/ppt/slides/slide{i}.xml" ContentType="{ct}.slide+xml"/>"#)).collect::<String>()).into_bytes()));
    fs.push(("_rels/.rels".into(), rels(&[("rId1".into(), "officeDocument", "ppt/presentation.xml".into())]).into_bytes()));
    fs.push(("ppt/presentation.xml".into(), format!(r#"{x}<p:presentation {ns}><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst><p:sldIdLst>{}</p:sldIdLst><p:sldSz cx="{sw}" cy="{sh}"/><p:notesSz cx="{sh}" cy="{sw}"/></p:presentation>"#, (0..l.len()).map(|i| format!(r#"<p:sldId id="{}" r:id="rId{}"/>"#, 256 + i, i + 2)).collect::<String>()).into_bytes()));
    let mut r = vec![("rId1".to_owned(), "slideMaster", "slideMasters/slideMaster1.xml".to_owned())]; for i in 1..=l.len() { r.push((format!("rId{}", i + 1), "slide", format!("slides/slide{i}.xml"))) } fs.push(("ppt/_rels/presentation.xml.rels".into(), rels(&r).into_bytes()));
    fs.push(("ppt/slideMasters/slideMaster1.xml".into(), format!(r#"{x}<p:sldMaster {ns}><p:cSld><p:bg><p:bgRef idx="1001"><a:schemeClr val="bg1"/></p:bgRef></p:bg><p:spTree>{vazio}</p:spTree></p:cSld><p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/><p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/></p:sldLayoutIdLst></p:sldMaster>"#).into_bytes()));
    fs.push(("ppt/slideMasters/_rels/slideMaster1.xml.rels".into(), rels(&[("rId1".into(), "slideLayout", "../slideLayouts/slideLayout1.xml".into()), ("rId2".into(), "theme", "../theme/theme1.xml".into())]).into_bytes()));
    fs.push(("ppt/slideLayouts/slideLayout1.xml".into(), format!(r#"{x}<p:sldLayout {ns} type="blank"><p:cSld name="Em branco"><p:spTree>{vazio}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>"#).into_bytes())); fs.push(("ppt/slideLayouts/_rels/slideLayout1.xml.rels".into(), rels(&[("rId1".into(), "slideMaster", "../slideMasters/slideMaster1.xml".into())]).into_bytes()));
    let cor = |n: &str, v: &str| format!(r#"<a:{n}><a:srgbClr val="{v}"/></a:{n}>"#); let ch = r#"<a:solidFill><a:schemeClr val="phClr"/></a:solidFill>"#; let ln = format!(r#"<a:ln w="9525">{ch}</a:ln>"#); let ef = "<a:effectStyle><a:effectLst/></a:effectStyle>"; let ft = r#"<a:latin typeface="Segoe UI"/><a:ea typeface=""/><a:cs typeface=""/>"#;
    fs.push(("ppt/theme/theme1.xml".into(), format!(r#"{x}<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="SuperOffice"><a:themeElements><a:clrScheme name="SuperOffice">{}</a:clrScheme><a:fontScheme name="SuperOffice"><a:majorFont>{ft}</a:majorFont><a:minorFont>{ft}</a:minorFont></a:fontScheme><a:fmtScheme name="SuperOffice"><a:fillStyleLst>{ch}{ch}{ch}</a:fillStyleLst><a:lnStyleLst>{ln}{ln}{ln}</a:lnStyleLst><a:effectStyleLst>{ef}{ef}{ef}</a:effectStyleLst><a:bgFillStyleLst>{ch}{ch}{ch}</a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>"#, [("dk1", "191919"), ("lt1", "FFFFFF"), ("dk2", "444444"), ("lt2", "F5F5F5"), ("accent1", "257DE0"), ("accent2", "F47230"), ("accent3", "00B894"), ("accent4", "F2A600"), ("accent5", "EE7FAC"), ("accent6", "6A4CE2"), ("hlink", "257DE0"), ("folHlink", "6A4CE2")].iter().map(|c| cor(c.0, c.1)).collect::<String>()).into_bytes()));
    for (i, (n, b)) in l.iter().enumerate() { let i = i + 1; let d = |k: usize| b.get(k..k + 4).map_or(1, |q| u32::from_be_bytes([q[0], q[1], q[2], q[3]])).max(1) as f64; let (w, h) = (d(16), d(20)); let e = (sw as f64 / w).min(sh as f64 / h); let (cw, ca) = ((w * e) as i64, (h * e) as i64); let n = esc(n);
        fs.push((format!("ppt/slides/slide{i}.xml"), format!(r#"{x}<p:sld {ns}><p:cSld name="{n}"><p:spTree>{vazio}<p:pic><p:nvPicPr><p:cNvPr id="2" name="{n}" descr="Página {n}"/><p:cNvPicPr><a:picLocks noChangeAspect="1"/></p:cNvPicPr><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId2"/><a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr><a:xfrm><a:off x="{}" y="{}"/><a:ext cx="{cw}" cy="{ca}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr></p:pic></p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>"#, (sw - cw) / 2, (sh - ca) / 2).into_bytes()));
        fs.push((format!("ppt/slides/_rels/slide{i}.xml.rels"), rels(&[("rId1".into(), "slideLayout", "../slideLayouts/slideLayout1.xml".into()), ("rId2".into(), "image", format!("../media/image{i}.png"))]).into_bytes())); fs.push((format!("ppt/media/image{i}.png"), b.clone())); }
    for (n, b) in fs { z.start_file(n, o)?; z.write_all(&b)? } Ok(z.finish()?.into_inner())
}
/// Na janela real, uma thread confere de minuto em minuto. Em teste e no MCP só o comando `alertas_conferir`.
pub fn vigia(c: &Ctx) {
    static V: std::sync::OnceLock<()> = std::sync::OnceLock::new(); if c.headless { return } let c = Ctx { dir: c.dir.clone(), headless: c.headless };
    V.get_or_init(|| { let _ = std::thread::Builder::new().stack_size(64 << 20).spawn(move || loop { std::thread::sleep(std::time::Duration::from_secs(60)); let d = ler(&c); if lista(&d, "alertas").is_empty() && lista(&d, "assinaturas").is_empty() { continue } if let Err(e) = conferir(&c, &json!({})) { eprintln!("alertas: {e:#}") } }); });
}
