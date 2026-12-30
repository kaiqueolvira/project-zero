//! Peças comuns dos apps deste grupo: banco JSON com trava e desfazer, campos validados, anexos, exportação.
use anyhow::{anyhow, bail, Context, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Map, Value};
use so_core::{cmd, s, save, Cmd, Ctx};
use std::{collections::HashSet, hash::{BuildHasher, Hasher}, path::{Path, PathBuf}, time::{Duration, SystemTime}};

pub fn id() -> String { format!("{:016x}", std::collections::hash_map::RandomState::new().build_hasher().finish())[..10].to_owned() }
pub fn agora() -> String { chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string() }
pub fn hoje() -> chrono::NaiveDate { chrono::Local::now().date_naive() }
pub fn txt<'a>(v: &'a Value, k: &str) -> &'a str { v[k].as_str().unwrap_or("") }
pub fn sim(v: &Value, k: &str) -> bool { v[k].as_bool().unwrap_or(false) }
pub fn num(v: &Value, k: &str, padrao: f64) -> f64 { v[k].as_f64().unwrap_or(padrao) }
pub fn data(t: &str) -> Result<chrono::NaiveDate> { chrono::NaiveDate::parse_from_str(t.get(..10).unwrap_or(t), "%Y-%m-%d").map_err(|_| anyhow!("data inválida: '{t}' (use AAAA-MM-DD)")) }
pub fn datahora(t: &str) -> Result<chrono::NaiveDateTime> {
    ["%Y-%m-%dT%H:%M:%S", "%Y-%m-%dT%H:%M"].iter().find_map(|f| chrono::NaiveDateTime::parse_from_str(t, f).ok()).ok_or_else(|| anyhow!("data e hora inválidas: '{t}' (use AAAA-MM-DDTHH:MM)"))
}
/// Minúsculas e sem acento, para busca.
pub fn plano(t: &str) -> String {
    t.to_lowercase().chars().map(|c| match c { 'á' | 'à' | 'â' | 'ã' | 'ä' => 'a', 'é' | 'ê' | 'è' | 'ë' => 'e', 'í' | 'ì' | 'ï' | 'î' => 'i', 'ó' | 'ô' | 'õ' | 'ò' | 'ö' => 'o', 'ú' | 'ù' | 'ü' | 'û' => 'u', 'ç' => 'c', 'ñ' => 'n', c => c }).collect()
}
/// Todas as palavras de `q` aparecem em `t`.
pub fn casa(t: &str, q: &str) -> bool { let t = plano(t); plano(q).split_whitespace().all(|p| t.contains(p)) }
pub fn esc(t: &str) -> String { t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;") }

// ---------- banco ----------
struct Trava(std::fs::File);
impl Drop for Trava { fn drop(&mut self) { let _ = self.0.unlock(); } }
fn travar(c: &Ctx) -> Result<Trava> {
    std::fs::create_dir_all(&c.dir)?;
    let f = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(c.dir.join(".trava"))?;
    f.lock()?; Ok(Trava(f))
}
fn ler_arq(c: &Ctx, semente: fn() -> Value) -> Result<Value> {
    match std::fs::read(c.dir.join("dados.json")) {
        Ok(b) => serde_json::from_slice(&b).context("dados.json está danificado; nada foi alterado"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => { let v = semente(); save(&c.dir.join("dados.json"), v.to_string().as_bytes())?; Ok(v) }
        Err(e) => Err(e.into()),
    }
}
pub fn ler(c: &Ctx, semente: fn() -> Value) -> Result<Value> { let _t = travar(c)?; ler_arq(c, semente) }
fn pilha(c: &Ctx, qual: &str) -> Vec<PathBuf> { pilha_em(&c.dir, qual) }
fn pilha_em(d: &std::path::Path, qual: &str) -> Vec<PathBuf> {
    let mut v: Vec<_> = std::fs::read_dir(d.join(qual)).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    v.sort(); v
}
fn empilhar(c: &Ctx, qual: &str, v: &Value) -> Result<()> {
    let p = pilha(c, qual);
    let n = p.last().and_then(|x| x.file_stem()?.to_str()?.parse::<u64>().ok()).unwrap_or(0) + 1;
    save(&c.dir.join(qual).join(format!("{n:012}.json")), v.to_string().as_bytes())?;
    if p.len() >= 40 { for x in &p[..p.len() - 39] { let _ = std::fs::remove_file(x); } }
    Ok(())
}
/// Lê, altera e grava sob trava entre processos (tela e MCP juntos). Se `f` falhar, nada muda.
/// `chave` não vazia agrupa edições seguidas do mesmo item num só passo do Desfazer.
pub fn tx<T>(c: &Ctx, semente: fn() -> Value, chave: &str, f: impl FnOnce(&mut Value) -> Result<T>) -> Result<T> {
    let _t = travar(c)?;
    let antes = ler_arq(c, semente)?;
    let mut v = antes.clone();
    let r = f(&mut v)?;
    if v != antes {
        let marca = c.dir.join(".ultimo");
        let junto = !chave.is_empty() && std::fs::read_to_string(&marca).is_ok_and(|x| x == chave)
            && std::fs::metadata(&marca).and_then(|m| m.modified()).is_ok_and(|m| SystemTime::now().duration_since(m).is_ok_and(|d| d < Duration::from_secs(3)));
        if !junto { empilhar(c, "desfazer", &antes)?; }
        std::fs::write(&marca, chave)?;
        for p in pilha(c, "refazer") { let _ = std::fs::remove_file(p); }
        save(&c.dir.join("dados.json"), v.to_string().as_bytes())?;
    }
    Ok(r)
}
/// Como `tx`, mas sem entrar no Desfazer (posição de leitura, ações com desfazer próprio, apagar de vez).
pub fn quieto<T>(c: &Ctx, semente: fn() -> Value, f: impl FnOnce(&mut Value) -> Result<T>) -> Result<T> {
    let _t = travar(c)?; let antes = ler_arq(c, semente)?; let mut v = antes.clone(); let r = f(&mut v);
    // Com arquivos em disco, o que já foi feito precisa ficar anotado mesmo se um passo seguinte falhar.
    if v != antes { save(&c.dir.join("dados.json"), v.to_string().as_bytes())?; } r
}
/// O passo mais novo na pilha de Desfazer (ou Refazer) de outro app do pacote.
fn topo(c: &Ctx, app: &str, qual: &str) -> String { c.dir.parent().map(|d| pilha_em(&d.join(app), qual)).and_then(|mut l| l.pop()).and_then(|p| Some(p.file_stem()?.to_str()?.to_owned())).unwrap_or_default() }
/// Roda um comando em outro app e, se ele mudou algo, põe esse passo na ordem do Desfazer daqui.
pub fn em_outro(c: &Ctx, app: &str, nome: &str, a: &Value) -> Result<Value> {
    let antes = topo(c, app, "desfazer"); let r = so_core::outro_app(app, nome, a)?; let depois = topo(c, app, "desfazer");
    if depois != antes && nome != "desfazer" && nome != "refazer" { empilhar(c, "desfazer", &json!({"__outro":app,"passo":depois}))?; let _ = std::fs::remove_file(c.dir.join(".ultimo")); for p in pilha(c, "refazer") { let _ = std::fs::remove_file(p); } }
    Ok(r)
}
fn voltar(c: &Ctx, de: &str, para: &str) -> Result<Value> {
    let _t = travar(c)?;
    let Some(p) = pilha(c, de).pop() else { return Ok(json!({"ok":false,"aviso":format!("nada para {de}")})) };
    let v: Value = serde_json::from_slice(&std::fs::read(&p)?)?;
    if let Some(app) = v["__outro"].as_str() {
        std::fs::remove_file(&p)?; let _ = std::fs::remove_file(c.dir.join(".ultimo"));
        if v["passo"] != topo(c, app, de).as_str() { return Ok(json!({"ok":false,"aviso":format!("isso já mudou no app {app}; desfaça por lá")})) }
        let r = so_core::outro_app(app, de, &json!({}))?; empilhar(c, para, &json!({"__outro":app,"passo":topo(c, app, para)}))?; return Ok(r);
    }
    let atual: Value = serde_json::from_slice(&std::fs::read(c.dir.join("dados.json"))?)?;
    empilhar(c, para, &atual)?;
    save(&c.dir.join("dados.json"), v.to_string().as_bytes())?;
    std::fs::remove_file(&p)?;
    let _ = std::fs::remove_file(c.dir.join(".ultimo"));
    Ok(json!({"ok":true}))
}
/// Comandos que todo app baseado em banco ganha.
pub fn comuns() -> Vec<Cmd> { let mut l = basicos(); l.extend(crate::ortografia::comandos()); l.extend(crate::equipe::comandos()); l.extend(crate::rede::comandos()); l.extend(crate::acervo::comandos()); l.extend(crate::por_email::comandos()); l.extend(crate::nuvem::comandos()); l.extend(crate::publicar::comandos()); l }
fn basicos() -> Vec<Cmd> {
    vec![
        cmd("desfazer", "Desfaz a última alteração (até 40 passos), feita na tela ou pelo MCP", json!({}), &[], true, |c, _| voltar(c, "desfazer", "refazer")),
        cmd("refazer", "Refaz a alteração desfeita", json!({}), &[], true, |c, _| voltar(c, "refazer", "desfazer")),
        cmd("anexo_enviar", "Guarda um arquivo no app e devolve o id do anexo. Informe 'caminho' (arquivo local) ou 'nome' + 'base64'. Para enviar em partes, repita com o 'id' devolvido.",
            json!({"caminho":{"type":"string"},"nome":{"type":"string"},"base64":{"type":"string"},"id":{"type":"string","description":"continua um envio em partes"}}), &[], true, |c, a| {
                let (nome, b) = entrada(a)?;
                Ok(json!({"id": match a["id"].as_str() { Some(i) => { anexar_mais(c, i, &b)?; i.to_owned() } None => anexar(c, &nome, &b)? }, "nome": nome}))
            }),
        cmd("anexo_ler", "Lê um anexo em base64, em partes de até 6 MB", json!({"id":{"type":"string"},"inicio":{"type":"integer"},"tamanho":{"type":"integer"}}), &["id"], false, |c, a| {
            use std::io::{Read, Seek};
            let p = anexo(c, s(a, "id")?)?;
            let mut f = std::fs::File::open(&p)?; let total = f.metadata()?.len();
            let mut m = [0u8; 6]; if total > 6 && f.read_exact(&mut m).is_ok() && m == MARCA_CIFRA { let b = ler_anexo(c, s(a, "id")?)?; let i = (a["inicio"].as_u64().unwrap_or(0) as usize).min(b.len()); let n = (a["tamanho"].as_u64().unwrap_or(6 << 20).min(6 << 20) as usize).min(b.len() - i); return Ok(json!({"base64":B64.encode(&b[i..i + n]),"total":b.len(),"tipo":tipo(txt(a, "id"))})) }
            f.seek(std::io::SeekFrom::Start(a["inicio"].as_u64().unwrap_or(0)))?;
            let mut b = vec![]; f.take(a["tamanho"].as_u64().unwrap_or(6 << 20).min(6 << 20)).read_to_end(&mut b)?;
            Ok(json!({"base64":B64.encode(b),"total":total,"tipo":tipo(txt(a,"id"))}))
        }),
        cmd("prefs", "Lê ou muda as preferências da tela (tema, faixa, acesso rápido, estilos de impressão). Não entra no Desfazer. null apaga a chave", json!({"mudar":{"type":"object"}}), &[], true, |c, a| {
            let _t = travar(c)?; let p = c.dir.join("prefs.json"); let mut v: Value = std::fs::read(&p).ok().and_then(|b| serde_json::from_slice(&b).ok()).filter(Value::is_object).unwrap_or(json!({}));
            if let Some(m) = a["mudar"].as_object() { for (k, x) in m { if x.is_null() { v.as_object_mut().unwrap().remove(k); } else { v[k] = x.clone() } } let t = v.to_string(); if t.len() > 1 << 20 { bail!("preferências grandes demais") } save(&p, t.as_bytes())? } Ok(v)
        }),
        cmd("pdf", "Transforma uma página HTML (com o CSS dentro dela) em PDF, na própria máquina. Tamanho em milímetros", p_saida(json!({"html":{"type":"string"},"nome":{"type":"string"},"largura":{"type":"number"},"altura":{"type":"number"}})), &["html"], false, |_, a| {
            let nome = a["nome"].as_str().unwrap_or("documento"); saida(a, &format!("{nome}.pdf"), &pdf_de_html(s(a, "html")?, num(a, "largura", 210.), num(a, "altura", 297.))?)
        }),
    ]
}
/// PDF feito pelo motor do Edge que vem no Windows, sem janela, sem rede e sem script.
pub fn pdf_de_html(html: &str, larg: f64, alt: f64) -> Result<Vec<u8>> {
    if !(20. ..=2000.).contains(&larg) || !(20. ..=2000.).contains(&alt) { bail!("tamanho de papel inválido") }
    let edge = ["ProgramFiles(x86)", "ProgramFiles"].iter().filter_map(|v| std::env::var_os(v)).map(|p| PathBuf::from(p).join("Microsoft/Edge/Application/msedge.exe")).find(|p| p.is_file()).ok_or_else(|| anyhow!("o PDF precisa do Microsoft Edge, que não foi encontrado"))?;
    let d = std::env::temp_dir().join(format!("so-pdf-{}", id())); std::fs::create_dir_all(&d)?; let (e, o) = (d.join("p.html"), d.join("p.pdf"));
    let regra = format!("<meta charset=\"utf-8\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; font-src data:; style-src 'unsafe-inline'\"><style>@page{{size:{larg}mm {alt}mm;margin:0}}</style>");
    let r = (|| { std::fs::write(&e, format!("<!doctype html>{regra}{html}"))?; let mut c = std::process::Command::new(edge);
        c.args(["--headless=new", "--disable-gpu", "--no-first-run", "--disable-extensions", "--disable-background-networking", "--disable-component-update", "--disable-sync", "--no-proxy-server", "--host-resolver-rules=MAP * ~NOTFOUND", "--no-pdf-header-footer"]).arg(format!("--user-data-dir={}", d.join("u").display())).arg(format!("--print-to-pdf={}", o.display())).arg(format!("file:///{}", e.display().to_string().replace('\\', "/")))
            .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }
        let mut f = c.spawn()?; let t = std::time::Instant::now(); let pronto = || std::fs::read(&o).ok().filter(|b| b.starts_with(b"%PDF") && b[b.len().saturating_sub(64)..].windows(5).any(|w| w == b"%%EOF"));
        // O Edge leva muito mais para se fechar do que para fazer o PDF: com o arquivo inteiro, o processo aberto aqui é encerrado.
        let r = loop { if let Some(b) = pronto() { break Ok(b) } if t.elapsed() > Duration::from_secs(60) { break Err(anyhow!("o PDF não foi gerado a tempo")) } std::thread::sleep(Duration::from_millis(60)) };
        let _ = f.kill(); let _ = f.wait(); r })();
    for _ in 0..20 { if std::fs::remove_dir_all(&d).is_ok() { break } std::thread::sleep(Duration::from_millis(100)) } r
}

// ---------- tabelas dentro do banco ----------
pub fn tab<'a>(v: &'a mut Value, t: &str) -> &'a mut Vec<Value> { if !v[t].is_array() { v[t] = json!([]) } v[t].as_array_mut().unwrap() }
pub fn linhas<'a>(v: &'a Value, t: &str) -> &'a [Value] { v[t].as_array().map(Vec::as_slice).unwrap_or(&[]) }
pub fn achar<'a>(v: &'a mut Value, t: &str, id: &str) -> Result<&'a mut Value> { tab(v, t).iter_mut().find(|x| x["id"] == id).ok_or_else(|| anyhow!("não existe em {t}: {id}")) }
pub fn ver<'a>(v: &'a Value, t: &str, id: &str) -> Result<&'a Value> { linhas(v, t).iter().find(|x| x["id"] == id).ok_or_else(|| anyhow!("não existe em {t}: {id}")) }
pub fn tirar(v: &mut Value, t: &str, id: &str) -> Result<Value> { let l = tab(v, t); let i = l.iter().position(|x| x["id"] == id).ok_or_else(|| anyhow!("não existe em {t}: {id}"))?; Ok(l.remove(i)) }
/// Põe o item antes de `antes` (ou no fim).
pub fn mover(v: &mut Value, t: &str, id: &str, antes: Option<&str>) -> Result<()> {
    if antes == Some(id) { return Ok(()) }
    let x = tirar(v, t, id)?; let l = tab(v, t);
    let i = antes.and_then(|a| l.iter().position(|y| y["id"] == a)).unwrap_or(l.len());
    l.insert(i, x); Ok(())
}

// ---------- campos ----------
#[derive(Clone, Copy)]
pub enum T { Txt, Html, Num, Bool, Data, Hora, DataHora, Cor, Op(&'static [&'static str]), Textos, Json }
pub type Campo = (&'static str, T, &'static str);
pub fn props(cs: &[Campo]) -> Value {
    let mut m = Map::new();
    for (n, t, d) in cs {
        let mut p = match t {
            T::Num => json!({"type":["number","null"]}), T::Bool => json!({"type":"boolean"}), T::Op(o) => json!({"type":"string","enum":o}),
            T::Textos => json!({"type":"array","items":{"type":"string"}}), T::Json => json!({}),
            T::Data => json!({"type":["string","null"],"format":"date"}), _ => json!({"type":["string","null"]}),
        };
        let dica = match t { T::Html => " (HTML simples; é saneado)", T::Data => " (AAAA-MM-DD, null limpa)", T::Hora => " (HH:MM)", T::DataHora => " (AAAA-MM-DDTHH:MM, hora local)", T::Cor => " (#rrggbb)", _ => "" };
        p["description"] = json!(format!("{d}{dica}")); m.insert((*n).into(), p);
    }
    Value::Object(m)
}
pub fn mais(cs: &[Campo], extra: Value) -> Value { let mut p = props(cs); for (k, v) in extra.as_object().unwrap() { p[k] = v.clone() } p }
pub fn t() -> Value { json!({"type":"string"}) }
pub fn cor_ok(c: &str) -> bool { c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit()) }
/// Copia para `alvo` os campos presentes em `a`, conferindo o tipo de cada um.
pub fn aplicar(alvo: &mut Value, a: &Value, cs: &[Campo]) -> Result<()> {
    for (n, t, _) in cs {
        let Some(v) = a.get(*n) else { continue };
        let ruim = || anyhow!("valor inválido para '{n}': {v}");
        if v.is_null() { alvo[*n] = match t { T::Txt | T::Html => json!(""), T::Bool => json!(false), T::Textos => json!([]), _ => Value::Null }; continue }
        alvo[*n] = match t {
            T::Txt => json!(v.as_str().ok_or_else(ruim)?), T::Html => json!(sanear(v.as_str().ok_or_else(ruim)?)),
            T::Num => { v.as_f64().ok_or_else(ruim)?; v.clone() } T::Bool => json!(v.as_bool().ok_or_else(ruim)?),
            T::Data => { let x = v.as_str().ok_or_else(ruim)?; if x.is_empty() { Value::Null } else { json!(data(x)?.to_string()) } }
            T::DataHora => { let x = v.as_str().ok_or_else(ruim)?; if x.is_empty() { Value::Null } else { json!(datahora(x)?.format("%Y-%m-%dT%H:%M").to_string()) } }
            T::Hora => { let x = v.as_str().ok_or_else(ruim)?; if x.is_empty() { Value::Null } else { chrono::NaiveTime::parse_from_str(x, "%H:%M").map_err(|_| ruim())?; json!(x) } }
            T::Cor => { let x = v.as_str().ok_or_else(ruim)?; if !cor_ok(x) { return Err(ruim()) } json!(x) }
            T::Op(o) => { if !o.contains(&v.as_str().ok_or_else(ruim)?) { bail!("valor inválido para '{n}': {v}. Opções: {}", o.join(", ")) } v.clone() }
            T::Textos => { if !v.as_array().ok_or_else(ruim)?.iter().all(Value::is_string) { return Err(ruim()) } v.clone() }
            T::Json => v.clone(),
        };
    }
    Ok(())
}

// ---------- HTML ----------
fn estilos() -> HashSet<&'static str> { "color,background-color,font-size,font-family,font-weight,font-style,text-decoration,text-decoration-line,text-align,width,height,vertical-align,padding-left,margin-left,border,border-collapse,white-space,list-style-type,line-height,float,margin-right,margin,padding,border-left,border-right,border-top,border-bottom,border-style,border-width,border-color".split(',').collect() }
/// Único caminho por onde HTML entra nos dados: sem script, evento, iframe ou estilo perigoso.
/// Imagem só entra embutida ou por data-anexo; endereço de fora sairia para a rede.
pub fn sanear(h: &str) -> String { limpar(h, false) }
/// Para e-mail recebido: guarda o endereço da imagem externa, que a tela mostra como bloqueada.
pub fn sanear_email(h: &str) -> String { limpar(h, true) }
fn limpar(h: &str, fora: bool) -> String {
    let mut b = ammonia::Builder::default();
    b.add_tags(["mark", "font", "u", "s", "figure", "figcaption"]).add_generic_attributes(["style", "data-anexo", "data-marca", "data-feita", "data-comp", "data-tipo", "data-tex", "data-id", "data-t", "data-fecha", "data-doc", "data-origem", "dir", "lang"]).add_tag_attributes("font", ["color", "size", "face"])
        .add_tag_attributes("td", ["colspan", "rowspan"]).filter_style_properties(estilos()).add_url_schemes(["data"]).link_rel(Some("noopener noreferrer"))
        .attribute_filter(move |e, a, v| if !fora && e == "img" && a == "src" && !v.trim_start().to_ascii_lowercase().starts_with("data:") { None } else if v.trim_start().to_ascii_lowercase().starts_with("data:") && !(e == "img" && a == "src" && v.trim_start().to_ascii_lowercase().starts_with("data:image/")) { None } else { Some(v.into()) });
    b.clean(h).to_string()
}
/// HTML para texto puro, com quebra nos blocos.
pub fn texto(h: &str) -> String {
    let mut o = String::new(); let mut tag = None::<String>;
    for ch in h.chars() {
        match (&mut tag, ch) {
            (None, '<') => tag = Some(String::new()),
            (Some(t), '>') => { let n: String = t.trim_start_matches('/').chars().take_while(|c| c.is_alphanumeric()).collect(); let fim = t.starts_with('/');
                if n == "br" || n == "hr" || (fim && ["p", "div", "li", "tr", "h1", "h2", "h3", "h4", "h5", "h6", "blockquote", "pre"].contains(&n.as_str())) { if !o.ends_with('\n') { o.push('\n') } } else if n == "li" { o.push_str("- ") } else if fim && (n == "td" || n == "th") { o.push('\t') } tag = None }
            (Some(t), c) => t.push(c), (None, c) => o.push(c),
        }
    }
    desesc(&o).trim().to_owned()
}
pub fn desesc(t: &str) -> String { t.replace("&nbsp;", " ").replace('\u{a0}', " ").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&amp;", "&") }
/// Troca <img data-anexo> por data: URI, para o arquivo exportado ser único.
pub fn embutir(c: &Ctx, h: &str) -> String {
    let mut o = String::new(); let mut r = h;
    while let Some(i) = r.find("data-anexo=\"") {
        let (a, b) = r.split_at(i + 12); o.push_str(a);
        let Some(f) = b.find('"') else { r = b; break }; o.push_str(&b[..=f]);
        if let Ok(u) = data_uri(c, &b[..f]) { o.push_str(&format!(" src=\"{u}\"")) } r = &b[f + 1..];
    }
    o + r
}
pub fn pagina(titulo: &str, css: &str, corpo: &str) -> String { format!("<!doctype html>\n<html lang=\"pt-BR\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><title>{}</title><style>{css}</style></head><body>{corpo}</body></html>\n", esc(titulo)) }

// ---------- arquivos ----------
pub fn tipo(n: &str) -> &'static str {
    match n.rsplit('.').next().unwrap_or("").to_lowercase().as_str() { "png" => "image/png", "jpg" | "jpeg" => "image/jpeg", "gif" => "image/gif", "webp" => "image/webp", "svg" => "image/svg+xml", "bmp" => "image/bmp",
        "mp4" | "m4v" | "mov" | "3gp" | "3g2" => "video/mp4", "webm" => "video/webm", "mkv" => "video/x-matroska", "mp3" => "audio/mpeg", "wav" => "audio/wav", "flac" => "audio/flac", "aac" => "audio/aac", "ogg" | "opus" => "audio/ogg", "m4a" => "audio/mp4", "pdf" => "application/pdf",
        "txt" | "md" | "csv" | "ics" | "vcf" | "eml" | "vtt" | "srt" => "text/plain", "html" | "htm" => "text/html", "json" => "application/json", _ => "application/octet-stream" }
}
pub fn anexo(c: &Ctx, i: &str) -> Result<PathBuf> { let p = c.dir.join("anexos").join(so_core::safe_name(i)?); if !p.is_file() { bail!("anexo não encontrado: {i}") } Ok(p) }
pub fn anexar(c: &Ctx, nome: &str, b: &[u8]) -> Result<String> {
    let ext: String = nome.rsplit_once('.').map(|x| x.1).unwrap_or("bin").chars().filter(char::is_ascii_alphanumeric).take(8).collect::<String>().to_lowercase();
    let i = format!("{}.{}", id(), if ext.is_empty() { "bin" } else { &ext }); save(&c.dir.join("anexos").join(&i), b)?; Ok(i)
}
fn anexar_mais(c: &Ctx, i: &str, b: &[u8]) -> Result<()> { use std::io::Write; std::fs::OpenOptions::new().append(true).open(anexo(c, i)?)?.write_all(b)?; Ok(()) }
/// Anexo de seção protegida fica cifrado no disco: começa com esta marca e quem abre é o app dono da chave.
pub const MARCA_CIFRA: &[u8] = b"SOCIF1";
pub static ABRE_CIFRA: std::sync::OnceLock<fn(&Ctx, &[u8]) -> Result<Vec<u8>>> = std::sync::OnceLock::new();
/// Conteúdo do anexo, decifrado se for de uma seção protegida já aberta.
pub fn ler_anexo(c: &Ctx, i: &str) -> Result<Vec<u8>> { let b = std::fs::read(anexo(c, i)?)?; if !b.starts_with(MARCA_CIFRA) { return Ok(b) } ABRE_CIFRA.get().ok_or_else(|| anyhow!("anexo protegido por senha"))?(c, &b) }
pub fn data_uri(c: &Ctx, i: &str) -> Result<String> { Ok(format!("data:{};base64,{}", tipo(i), B64.encode(ler_anexo(c, i)?))) }
pub fn de_b64(t: &str) -> Result<Vec<u8>> { B64.decode(t.trim()).map_err(|_| anyhow!("base64 inválido")) }
pub fn b64(b: &[u8]) -> String { B64.encode(b) }
/// Entrada de arquivo: 'caminho' local, 'base64' + 'nome', ou 'conteudo' em texto.
pub fn entrada(a: &Value) -> Result<(String, Vec<u8>)> {
    if let Some(p) = a["caminho"].as_str().filter(|p| !p.is_empty()) {
        let p = Path::new(p); return Ok((p.file_name().and_then(|x| x.to_str()).unwrap_or("arquivo").into(), std::fs::read(p).with_context(|| format!("não consegui ler {}", p.display()))?))
    }
    let nome = a["nome"].as_str().unwrap_or("arquivo").to_owned();
    if let Some(b) = a["base64"].as_str() { return Ok((nome, de_b64(b)?)) }
    if let Some(t) = a["conteudo"].as_str() { return Ok((nome, t.as_bytes().to_vec())) }
    bail!("informe 'caminho', 'base64' ou 'conteudo'")
}
/// UTF-8 (com ou sem BOM) ou, se não for, Windows-1252.
pub fn para_texto(b: &[u8]) -> String { let b = b.strip_prefix(b"\xef\xbb\xbf").unwrap_or(b); match std::str::from_utf8(b) { Ok(t) => t.to_owned(), Err(_) => b.iter().map(|&x| if (0x80..0xa0).contains(&x) { CP1252[x as usize - 0x80] } else { x as char }).collect() } }
pub fn cp1252(x: u8) -> char { if (0x80..0xa0).contains(&x) { CP1252[x as usize - 0x80] } else { x as char } }
const CP1252: [char; 32] = ['€', ' ', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', ' ', 'Ž', ' ', ' ', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', ' ', 'ž', 'Ÿ'];
pub fn p_entrada() -> Value { json!({"caminho":{"type":"string","description":"caminho completo do arquivo local"},"nome":{"type":"string"},"base64":{"type":"string"},"conteudo":{"type":"string","description":"texto do arquivo, no lugar do caminho"}}) }
pub fn p_saida(extra: Value) -> Value { let mut p = json!({"caminho":{"type":"string","description":"onde gravar; sem ele, o conteúdo volta na resposta"},"sobrescrever":{"type":"boolean"}}); for (k, v) in extra.as_object().unwrap() { p[k] = v.clone() } p }
/// Entrega o arquivo exportado: grava em 'caminho' ou devolve o conteúdo.
pub fn saida(a: &Value, nome: &str, b: &[u8]) -> Result<Value> {
    if let Some(p) = a["caminho"].as_str().filter(|p| !p.is_empty()) {
        let p = Path::new(p); if p.exists() && !sim(a, "sobrescrever") { bail!("já existe: {}. Use sobrescrever=true para trocar", p.display()) }
        save(p, b)?; return Ok(json!({"caminho":p,"bytes":b.len()}))
    }
    let nome: String = nome.chars().map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { '_' } else { c }).collect();
    Ok(match std::str::from_utf8(b) { Ok(t) if !nome.ends_with(".pdf") => json!({"nome":nome,"tipo":tipo(&nome),"conteudo":t}), _ => json!({"nome":nome,"tipo":tipo(&nome),"base64":B64.encode(b)}) })
}
/// Resposta de IA em JSON, tolerando texto em volta e bloco de código.
pub fn json_ia(t: &str) -> Result<Value> {
    let i = t.find(['{', '[']).ok_or_else(|| anyhow!("a IA local não devolveu dados; tente de novo"))?;
    serde_json::Deserializer::from_str(&t[i..]).into_iter::<Value>().next().and_then(Result::ok).ok_or_else(|| anyhow!("a IA local devolveu dados quebrados; tente de novo"))
}

// ---------- atalhos de cadastro ----------
/// Cria (sem id) ou edita (com id) uma linha de `tb`, com campos validados. `antes` confere a linha final.
pub fn gravar_em(c: &Ctx, sem: fn() -> Value, tb: &str, cs: &[Campo], a: &Value, padrao: Value, antes: fn(&Value, &mut Value) -> Result<()>) -> Result<Value> {
    let k = a["id"].as_str().map(|i| format!("{tb}{i}{:?}", a.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()))).unwrap_or_default();
    tx(c, sem, &k, |v| {
        let mut x = match a["id"].as_str() { Some(i) => ver(v, tb, i)?.clone(), None => { let mut p = padrao; p["id"] = json!(id()); p } };
        aplicar(&mut x, a, cs)?; antes(v, &mut x)?;
        match a["id"].as_str() { Some(i) => *achar(v, tb, i)? = x.clone(), None => tab(v, tb).push(x.clone()) }
        Ok(x)
    })
}
pub fn com_id(cs: &[Campo]) -> Value { mais(cs, json!({"id":{"type":"string","description":"sem id cria; com id edita só os campos enviados"}})) }
pub fn exige(x: &Value, k: &str) -> Result<()> { if txt(x, k).trim().is_empty() { bail!("'{k}' não pode ficar vazio") } Ok(()) }
pub fn ids(a: &Value) -> Result<Vec<String>> {
    if let Some(i) = a["id"].as_str() { return Ok(vec![i.into()]) }
    let l: Vec<String> = a["ids"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(Into::into)).collect(); if l.is_empty() { bail!("informe 'id' ou 'ids'") } Ok(l)
}

// ---------- repetição ----------
pub fn p_repete() -> Value { json!({"type":["object","null"],"description":"repetição: {freq: diaria|uteis|semanal|mensal|anual, cada: 1, dias: [0..6, 0=domingo, só na semanal]}. null tira.","properties":{"freq":{"type":"string","enum":["diaria","uteis","semanal","mensal","anual"]},"cada":{"type":"integer","minimum":1},"dias":{"type":"array","items":{"type":"integer"}}}}) }
pub fn repete_ok(r: &Value) -> Result<()> {
    if r.is_null() { return Ok(()) }
    if !["diaria", "uteis", "semanal", "mensal", "anual"].contains(&txt(r, "freq")) { bail!("repetição inválida: freq deve ser diaria, uteis, semanal, mensal ou anual") }
    if !r["cada"].is_null() && !r["cada"].as_u64().is_some_and(|n| (1..=999).contains(&n)) { bail!("'cada' vai de 1 a 999") }
    if !linhas(r, "dias").iter().all(|d| d.as_u64().is_some_and(|d| d < 7)) { bail!("'dias' vai de 0 (domingo) a 6 (sábado)") } Ok(())
}
/// Próxima data depois de `d`. `dia` é o dia do mês original, para 31 não virar 28 para sempre.
pub fn proxima(d: chrono::NaiveDate, r: &Value, dia: u32) -> Option<chrono::NaiveDate> {
    use chrono::{Datelike, Days, Months, NaiveDate}; let n = r["cada"].as_u64().unwrap_or(1).max(1);
    let no_mes = |b: NaiveDate| { let p = b.with_day(1)?; let fim = p.checked_add_months(Months::new(1))?.pred_opt()?.day(); p.with_day(dia.min(fim)) };
    match txt(r, "freq") {
        "diaria" => d.checked_add_days(Days::new(n)), "uteis" => { let mut x = d.succ_opt()?; while x.weekday().num_days_from_monday() > 4 { x = x.succ_opt()? } Some(x) }
        "semanal" => { let mut ds: Vec<u64> = linhas(r, "dias").iter().filter_map(Value::as_u64).collect(); ds.sort(); let h = d.weekday().num_days_from_sunday() as u64; if ds.is_empty() { ds.push(h) }
            Some(match ds.iter().find(|x| **x > h) { Some(x) => d.checked_add_days(Days::new(x - h))?, None => d.checked_sub_days(Days::new(h))?.checked_add_days(Days::new(7 * n + ds[0]))? }) }
        "mensal" => no_mes(d.with_day(1)?.checked_add_months(Months::new(n as u32))?), "anual" => no_mes(d.with_day(1)?.checked_add_months(Months::new(12 * n as u32))?), _ => None,
    }
}
/// Data em AAAA-MM-DD ou DD/MM/AAAA.
pub fn data_livre(t: &str) -> Option<chrono::NaiveDate> { let t = t.trim(); data(t).ok().or_else(|| chrono::NaiveDate::parse_from_str(t.get(..10).unwrap_or(t), "%d/%m/%Y").ok()) }

// ---------- desenho ----------
fn fontes() -> std::sync::Arc<resvg::usvg::fontdb::Database> {
    use resvg::usvg::fontdb::Database; use std::sync::{Arc, OnceLock}; static F: OnceLock<Arc<Database>> = OnceLock::new();
    F.get_or_init(|| { let mut d = Database::new(); let p = PathBuf::from(std::env::var("WINDIR").unwrap_or("C:/Windows".into())).join("Fonts"); let mut n = 0; for x in ["segoeui", "segoeuib", "segoeuii", "segoeuiz", "arial", "arialbd", "ariali", "arialbi", "georgia", "georgiab", "georgiai", "georgiaz", "consola", "consolab", "consolai", "consolaz", "verdana", "verdanab", "verdanai", "verdanaz", "times", "timesbd", "timesi", "timesbi", "impact", "comic", "comicbd", "comici", "comicz", "calibri", "calibrib", "calibrii", "calibriz", "trebuc", "trebucbd", "trebucit", "trebucbi", "pala", "palab", "palai", "palabi", "constan", "constanb", "constani", "constanz", "bahnschrift", "segoesc", "segoescb", "segoepr", "segoeprb", "gabriola", "inkfree", "cambriab", "cambriai", "seguisym"] { n += d.load_font_file(p.join(format!("{x}.ttf"))).is_ok() as u8 } if n < 2 { d.load_system_fonts() } d.set_sans_serif_family("Segoe UI"); Arc::new(d) }).clone()
}
/// Quebra o texto na largura medindo as letras da fonte de verdade. Volta cada linha com a largura dela.
pub fn quebrar_em(t: &str, fonte: &str, neg: bool, ita: bool, tam: f64, esp: f64, max: f64) -> Vec<(String, f64)> {
    use resvg::usvg::fontdb::{Family, Query, Style, Weight}; let f = fontes(); let q = |n: &str| f.query(&Query { families: &[Family::Name(n)], weight: if neg { Weight::BOLD } else { Weight::NORMAL }, style: if ita { Style::Italic } else { Style::Normal }, ..Default::default() });
    let faz = |l: &dyn Fn(char) -> f64| { let w = |t: &str| t.chars().map(|c| l(c) * tam + esp).sum::<f64>() - if t.is_empty() { 0. } else { esp }; let mut o: Vec<String> = vec![]; for lin in t.split('\n') { let mut a = String::new(); for p in lin.split(' ') { let n = if a.is_empty() { p.to_owned() } else { format!("{a} {p}") }; if w(&n) <= max { a = n; continue } if !a.is_empty() { o.push(std::mem::take(&mut a)) } for c in p.chars() { let mut n = a.clone(); n.push(c); if w(&n) > max && !a.is_empty() { o.push(std::mem::take(&mut a)) } a.push(c) } } o.push(a) } o.into_iter().map(|t| { let l = w(&t); (t, l) }).collect::<Vec<_>>() };
    q(fonte).or_else(|| q("Segoe UI")).and_then(|i| f.with_face_data(i, |d, n| ttf_parser::Face::parse(d, n).ok().map(|x| { let u = x.units_per_em() as f64; faz(&|c| x.glyph_index(c).and_then(|g| x.glyph_hor_advance(g)).map_or(if c as u32 > 0x2000 { 1.2 } else { 0.55 }, |a| a as f64 / u)) }))).flatten().unwrap_or_else(|| faz(&|c| largura(&c.to_string(), 1.)))
}
/// Desenha um SVG nosso em PNG. As letras vêm das fontes do Windows.
pub fn png_de_svg(svg: &str, escala: f32) -> Result<Vec<u8>> {
    use resvg::{tiny_skia, usvg}; let f = fontes();
    let t = usvg::Tree::from_str(svg, &usvg::Options { fontdb: f, font_family: "Segoe UI".into(), image_href_resolver: usvg::ImageHrefResolver { resolve_string: Box::new(|_, _| None), ..Default::default() }, ..Default::default() })?;
    let (w, h) = ((t.size().width() * escala).ceil() as u32, (t.size().height() * escala).ceil() as u32); if w == 0 || h == 0 || w as u64 * h as u64 > 100_000_000 { bail!("imagem grande demais: {w} × {h}") }
    let mut p = tiny_skia::Pixmap::new(w, h).ok_or_else(|| anyhow!("tamanho inválido"))?; resvg::render(&t, tiny_skia::Transform::from_scale(escala, escala), &mut p.as_mut()); Ok(p.encode_png()?)
}
/// Largura aproximada de um texto, para quebrar linhas fora do navegador.
pub fn largura(t: &str, tam: f64) -> f64 { t.chars().map(|c| match c { 'i' | 'l' | 'j' | 't' | 'f' | 'I' | '.' | ',' | ';' | ':' | '!' | '\'' | '|' | '(' | ')' | ' ' => 0.29, 'm' | 'w' | 'M' | 'W' | '@' | '%' => 0.87, 'A'..='Z' => 0.65, c if (c as u32) > 0x2000 => 1.1, _ => 0.55 }).sum::<f64>() * tam }
pub fn quebrar(t: &str, tam: f64, max: f64) -> Vec<String> {
    let mut o = vec![]; for l in t.lines() { let mut a = String::new(); for p in l.split(' ') { let n = if a.is_empty() { p.to_owned() } else { format!("{a} {p}") }; if largura(&n, tam) <= max { a = n; continue } if !a.is_empty() { o.push(std::mem::take(&mut a)) } for c in p.chars() { if largura(&a, tam) + largura(&c.to_string(), tam) > max && !a.is_empty() { o.push(std::mem::take(&mut a)) } a.push(c) } } o.push(a) } o
}

/// Componentes do app Blocos para mostrar em outro app. Sem `ids`, a lista; com `ids`, cada um em HTML já limpo.
pub fn componentes_blocos() -> Cmd { cmd("componentes_blocos", "Componentes do app Blocos para mostrar aqui. Com 'ids', devolve cada um em HTML", json!({"ids":{"type":"array","items":{"type":"string"}}}), &[], false, |_, a| { if !a["ids"].is_array() { return so_core::outro_app("blocos", "componentes", &json!({})) } Ok(json!(linhas(a, "ids").iter().take(200).filter_map(|i| { let k = so_core::outro_app("blocos", "componente_ver", &json!({"id":i})).ok()?; Some(json!({"id":k["id"],"titulo":k["titulo"],"itens":k["itens"],"html":sanear(txt(&k, "html"))})) }).collect::<Vec<_>>())) }) }
/// Mantém os componentes do Windows vivos até o app fechar. Sem isto eles são desmontados quando a última linha que os usa termina, e o uso seguinte quebra.
pub fn com_vivo() { static V: std::sync::Once = std::sync::Once::new(); V.call_once(|| unsafe { let _ = windows::Win32::System::Com::CoIncrementMTAUsage(); }) }
