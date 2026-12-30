//! Pedido HTTP feito só depois de quem chama autorizar o endereço, inclusive a cada redirecionamento.
use std::time::Duration;
pub struct Resp { pub status: u16, pub cab: Vec<(String, String)>, pub corpo: Vec<u8>, pub url: String }
pub struct Pedido<'a> { pub metodo: &'a str, pub url: String, pub cab: Vec<(String, String)>, pub corpo: Vec<u8>, pub segundos: u64 }
/// Protocolo e servidor de um endereço, em minúsculas.
pub fn origem(u: &str) -> Result<String, String> { let (p, r) = u.split_once("://").ok_or("o endereço precisa começar com http:// ou https://")?; let p = p.to_lowercase(); if p != "http" && p != "https" { return Err("só abro endereços http e https".into()) } let h = r.split(['/', '?', '#']).next().unwrap_or(""); if h.is_empty() || h.contains('@') || h.chars().any(|c| c.is_whitespace() || c.is_control()) { return Err("endereço inválido".into()) } Ok(format!("{p}://{}", h.to_lowercase())) }
pub fn escapa(s: &str) -> String { s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
/// Junta um caminho relativo a um endereço.
pub fn junta(base: &str, rel: &str) -> String { if rel.contains("://") { return rel.into() } let o = origem(base).unwrap_or_default(); if rel.starts_with("//") { return format!("{}:{rel}", o.split(':').next().unwrap_or("https")) } if rel.starts_with('/') { return format!("{o}{rel}") } let b = base.split(['?', '#']).next().unwrap_or(base); if rel.starts_with('?') { return format!("{b}{rel}") } let i = b.rfind('/').filter(|i| *i >= o.len()).map_or(format!("{o}/"), |i| b[..=i].into()); format!("{i}{rel}") }
pub fn pede(p: Pedido, pode: &dyn Fn(&str) -> Result<(), String>) -> Result<Resp, String> {
    let ag: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(p.segundos.clamp(1, 600)))).max_redirects(0).http_status_as_error(false).build().into(); let (mut url, mut metodo, mut corpo) = (p.url, p.metodo.to_uppercase(), p.corpo); let casa = origem(&url)?;
    for _ in 0..10 {
        let o = origem(&url)?; pode(&o)?; let mut b = ureq::http::Request::builder().method(metodo.as_str()).uri(&url); for (k, v) in &p.cab { if ["host", "content-length", "connection", "transfer-encoding"].contains(&k.to_lowercase().as_str()) { continue } if o != casa && ["authorization", "cookie", "proxy-authorization"].contains(&k.to_lowercase().as_str()) { continue } b = b.header(k, v) }
        let falha = |e: ureq::Error| format!("não consegui falar com {o}: {e}"); let mut r = if corpo.is_empty() { ag.run(b.body(()).map_err(|e| e.to_string())?) } else { ag.run(b.body(corpo.clone()).map_err(|e| e.to_string())?) }.map_err(falha)?;
        let st = r.status().as_u16(); let cab: Vec<(String, String)> = r.headers().iter().map(|(k, v)| (k.to_string(), String::from_utf8_lossy(v.as_bytes()).into_owned())).collect();
        if [301, 302, 303, 307, 308].contains(&st) { if let Some(l) = cab.iter().find(|x| x.0 == "location") { url = junta(&url, &l.1); if st == 303 || st < 303 && metodo == "POST" { metodo = "GET".into(); corpo = vec![] } continue } }
        let dados = r.body_mut().with_config().limit(300 << 20).read_to_vec().map_err(|e| format!("a resposta não chegou inteira: {e}"))?; return Ok(Resp { status: st, cab, corpo: dados, url })
    } Err("redirecionamentos demais".into())
}
