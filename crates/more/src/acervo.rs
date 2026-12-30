//! Acervo livre: fotos, ilustrações, GIFs, músicas e efeitos do Openverse; vídeos do Wikimedia Commons. Sem conta nem chave.
//! Só busca quando a pessoa aperta Buscar. Traz só licenças que deixam usar e mudar, e sempre com o crédito do autor.
use crate::{base::*, rede::{self, pegar}};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use so_core::{cmd, s, Cmd};

const TIPOS: &[&str] = &["foto", "ilustracao", "gif", "musica", "efeito", "video"];
/// Nos testes (`SO_ACERVO`), um servidor falso deste computador.
fn base(q: &str) -> String { std::env::var("SO_ACERVO").unwrap_or_else(|_| q.to_owned()) }
fn cod(q: &str) -> String { q.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
fn licenca(l: &str, v: &str) -> String { match l { "cc0" => "CC0".into(), "pdm" => "Domínio público".into(), _ => format!("CC {} {v}", l.to_uppercase()).trim().to_owned() } }
fn curto(x: &str, n: usize) -> String { x.chars().take(n).collect() }
fn openverse(r: &Value, som: bool) -> Vec<Value> { linhas(r, "results").iter().filter(|x| txt(x, "url").starts_with("http")).map(|x| json!({"id":x["id"],"titulo":curto(txt(x, "title"), 200),"autor":curto(txt(x, "creator"), 120),"licenca":licenca(txt(x, "license"), txt(x, "license_version")),"url":x["url"],"mini":if som { Value::Null } else { x["thumbnail"].clone() },"pagina":x["foreign_landing_url"],"w":x["width"],"h":x["height"],"dur":x["duration"].as_f64().map(|d| d / 1000.),"ext":x["filetype"]})).collect() }
fn commons(r: &Value) -> Vec<Value> {
    let mut l: Vec<&Value> = r["query"]["pages"].as_object().into_iter().flat_map(|o| o.values()).collect(); l.sort_by_key(|x| x["index"].as_i64().unwrap_or(0));
    l.into_iter().filter_map(|x| { let i = &x["imageinfo"][0]; let li = txt(&i["extmetadata"]["LicenseShortName"], "value"); let b = li.to_lowercase(); if !(b.contains("cc by") || b.contains("cc0") || b.contains("public domain")) || b.contains("nc") || b.contains("nd") { return None } let n = txt(x, "title").trim_start_matches("File:"); Some(json!({"id":x["pageid"],"titulo":n.rsplit_once('.').map_or(n, |x| x.0),"autor":curto(texto(txt(&i["extmetadata"]["Artist"], "value")).trim(), 120),"licenca":li,"url":i["url"],"mini":i["thumburl"],"pagina":i["descriptionurl"],"w":i["width"],"h":i["height"],"dur":i["duration"],"tam":i["size"],"ext":n.rsplit('.').next()})) }).collect()
}
fn buscar(tipo: &str, q: &str, pag: u64) -> Result<Value> {
    if !TIPOS.contains(&tipo) { bail!("tipo inválido: use {}", TIPOS.join(", ")) } let q = q.trim(); if q.is_empty() || q.chars().count() > 100 { bail!("escreva o que procurar (até 100 letras)") } let q = cod(q); let pag = pag.clamp(1, 12);
    let json_de = |u: &str| -> Result<Value> { serde_json::from_slice(&pegar(u, true, 4 << 20)?.b).context("o acervo respondeu algo que não entendi; tente mais tarde") };
    if tipo == "video" { let r = json_de(&format!("{}/w/api.php?action=query&generator=search&gsrsearch=filetype:video%20{q}&gsrnamespace=6&gsrlimit=20&gsroffset={}&prop=imageinfo&iiprop=url%7Cextmetadata%7Csize%7Cmime&iiextmetadatafilter=LicenseShortName%7CArtist&iiurlwidth=320&format=json", base("https://commons.wikimedia.org"), (pag - 1) * 20))?; return Ok(json!({"itens":commons(&r),"mais":r["continue"].is_object() && pag < 12})) }
    let som = tipo == "musica" || tipo == "efeito"; let filtro = match tipo { "foto" => "&category=photograph", "ilustracao" => "&category=illustration", "gif" => "&extension=gif", "musica" => "&category=music", _ => "&source=freesound" };
    let r = json_de(&format!("{}/v1/{}/?q={q}&page_size=20&page={pag}&license=cc0,pdm,by,by-sa{filtro}", base("https://api.openverse.org"), if som { "audio" } else { "images" }))?; Ok(json!({"itens":openverse(&r, som),"mais":r["page_count"].as_u64().unwrap_or(0) > pag && pag < 12}))
}
fn ext_de(tipo: &str, url: &str) -> String { let u = url.split(['?', '#']).next().unwrap_or(""); let e = u.rsplit('/').next().unwrap_or("").rsplit_once('.').map(|x| x.1.to_lowercase()).filter(|e| (2..=4).contains(&e.len()) && e.bytes().all(|b| b.is_ascii_alphanumeric())); if let Some(e) = e { return e } match tipo { t if t.contains("mpeg") && t.contains("audio") => "mp3", t if t.contains("ogg") => "ogg", t if t.contains("wav") => "wav", t if t.contains("png") => "png", t if t.contains("gif") => "gif", t if t.contains("webm") => "webm", t if t.contains("mp4") => "mp4", _ => "jpg" }.into() }

pub fn comandos() -> Vec<Cmd> { vec![
    cmd("acervo", "Procura em acervos livres da internet (Openverse e Wikimedia Commons), só com licenças que deixam usar e mudar. A palavra procurada vai para o site do acervo", json!({"tipo":{"type":"string","enum":TIPOS},"q":t(),"pagina":{"type":"integer","minimum":1}}), &["tipo", "q"], false, |_, a| buscar(s(a, "tipo")?, s(a, "q")?, a["pagina"].as_u64().unwrap_or(1))),
    cmd("acervo_minis", "Miniaturas dos resultados de acervo, como dados de imagem", json!({"urls":{"type":"array","items":t()}}), &["urls"], false, |_, a| {
        let l: Vec<String> = linhas(a, "urls").iter().take(20).map(|x| x.as_str().unwrap_or("").to_owned()).collect(); let mut o = vec![Value::Null; l.len()];
        for (i, g) in l.chunks(5).enumerate() { let r: Vec<Option<String>> = std::thread::scope(|e| g.iter().map(|u| e.spawn(move || { let v = pegar(u, true, 3 << 20).ok()?; let k = rede::image_tipo(&v.b)?; Some(format!("data:image/{};base64,{}", if k == "jpg" { "jpeg" } else { k }, b64(&v.b))) })).collect::<Vec<_>>().into_iter().map(|h| h.join().ok().flatten()).collect()); for (j, x) in r.into_iter().enumerate() { o[i * 5 + j] = json!(x) } } Ok(json!(o)) }),
    cmd("acervo_baixar", "Traz um item do acervo para usar aqui", json!({"url":t(),"titulo":t()}), &["url"], false, |_, a| { let v = pegar(s(a, "url")?, true, 60 << 20)?; if v.tipo.contains("html") || v.b.is_empty() { bail!("o acervo não entregou o arquivo; tente outro") } let e = ext_de(&v.tipo, &v.url); let n: String = curto(txt(a, "titulo"), 60).chars().map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { ' ' }).collect(); let n = n.split_whitespace().collect::<Vec<_>>().join(" "); let n = format!("{}.{e}", if n.is_empty() { "acervo" } else { &n }); Ok(json!({"nome":n,"tipo":tipo(&n),"base64":b64(&v.b)})) }),
] }

#[cfg(test)] mod testes { use super::*;
    #[test] fn le_os_dois_acervos() {
        let o = openverse(&json!({"results":[{"id":"a","title":"Gato","creator":"Bia","license":"by","license_version":"2.0","url":"https://x/g.jpg","thumbnail":"https://x/t"},{"id":"b","url":"ftp://x"}]}), false); assert_eq!((o.len(), o[0]["licenca"].as_str()), (1, Some("CC BY 2.0")));
        let i = |l: &str| json!({"pageid":1,"index":1,"title":"File:Rio.webm","imageinfo":[{"url":"https://x/r.webm","extmetadata":{"LicenseShortName":{"value":l},"Artist":{"value":"<a href=x>Ana</a>"}}}]}); let c = commons(&json!({"query":{"pages":{"1":i("CC BY-SA 4.0"),"2":i("CC BY-NC 4.0")}}})); assert_eq!((c.len(), c[0]["autor"].as_str(), c[0]["titulo"].as_str()), (1, Some("Ana"), Some("Rio")));
        assert_eq!((cod("céu & mar").as_str(), ext_de("audio/mpeg", "https://x/previa").as_str(), ext_de("", "https://x/a.PNG?b").as_str()), ("c%C3%A9u%20%26%20mar", "mp3", "png")) }
}
