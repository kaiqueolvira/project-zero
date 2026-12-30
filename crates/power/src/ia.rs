//! IA local com ajustes: modelo, temperatura e formato de resposta. Sem ajuste nenhum, é a mesma da base.
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::Ctx;
use std::time::Duration;
#[derive(Default, Clone)]
pub struct Op { pub modelo: String, pub temperatura: Option<f64>, pub formato: Value, pub imagens: Vec<Vec<u8>>, /** Deixa o modelo raciocinar antes de responder, se ele souber. */ pub pensa: bool }
fn porta() -> u16 { std::env::var("SO_OLLAMA_PORTA").ok().and_then(|p| p.parse().ok()).unwrap_or(11434) }
/// O modelo escolhido nas preferências para este app.
fn padrao(c: &Ctx) -> String { if let Ok(m) = std::env::var("SO_AI_MODEL") { if !m.is_empty() { return m } } let v: Value = c.dir.parent().and_then(|d| std::fs::read(d.join(".config.json")).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(); let app = c.dir.file_name().and_then(|n| n.to_str()).unwrap_or(""); let m = [&v["ia"]["por_app"][app], &v["ia"]["modelo"]].into_iter().filter_map(Value::as_str).find(|s| !s.is_empty()).unwrap_or("qwen3.5:4b").to_owned(); m }
/// O modelo que vai responder: o pedido ou, vazio, o das preferências.
pub fn modelo(c: &Ctx, pedido: &str) -> String { if pedido.is_empty() { padrao(c) } else { pedido.to_owned() } }
/// O modelo entende imagem? None quando o Ollama não diz.
pub fn enxerga(c: &Ctx, m: &str) -> Option<bool> { if cfg!(test) { return None } let ag: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(5))).build().into(); let r = ag.post(format!("http://127.0.0.1:{}/api/show", porta())).header("content-type", "application/json").send(serde_json::to_vec(&json!({"model": modelo(c, m)})).ok()?).ok()?; let v: Value = serde_json::from_slice(&r.into_body().read_to_vec().ok()?).ok()?; v["capabilities"].as_array().map(|l| l.iter().any(|x| x == "vision")) }
/// Imagem pronta para o modelo: PNG de até 1280 pontos no lado maior.
pub fn imagem(b: &[u8]) -> Result<Vec<u8>> { let i = image::load_from_memory(b).map_err(|_| anyhow!("a imagem não abre"))?; let i = if i.width().max(i.height()) > 1280 { i.thumbnail(1280, 1280) } else { i }; let mut o = std::io::Cursor::new(vec![]); i.to_rgb8().write_to(&mut o, image::ImageFormat::Png)?; Ok(o.into_inner()) }
/// Modelos instalados, do menor para o maior: (nome, bytes, sabe raciocinar).
pub fn instalados() -> Vec<(String, u64, bool)> { let ag: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(3))).build().into(); let Some(v) = ag.get(format!("http://127.0.0.1:{}/api/tags", porta())).call().ok().and_then(|r| serde_json::from_slice::<Value>(&r.into_body().read_to_vec().ok()?).ok()) else { return vec![] }; let mut l: Vec<_> = v["models"].as_array().into_iter().flatten().filter(|m| !m["name"].as_str().unwrap_or("").contains("embed")).map(|m| (m["name"].as_str().unwrap_or("").to_owned(), m["size"].as_u64().unwrap_or(0), m["capabilities"].as_array().is_some_and(|l| l.iter().any(|x| x == "thinking")))).collect(); l.sort_by_key(|x| x.1); l }
/// "auto": pedido curto vai para o menor modelo instalado; pedido longo ou com raciocínio, para o maior que cabe na memória comum.
pub fn automatico(l: &[(String, u64, bool)], letras: usize, pensa: bool) -> Option<String> { let cabe: Vec<_> = l.iter().filter(|x| x.1 < 11 << 30).collect(); if pensa || letras > 6000 { cabe.iter().rev().find(|x| x.2 == pensa || !pensa).or(cabe.last()).map(|x| x.0.clone()) } else { cabe.first().map(|x| x.0.clone()) } }
pub fn pede(c: &Ctx, sis: &str, ped: &str, op: &Op) -> Result<String> { Ok(pede_tudo(c, sis, ped, op)?.0) }
/// Resposta e raciocínio. Modelo escolhido que não existe mais cai no das preferências; modelo que não raciocina responde sem isso.
pub fn pede_tudo(c: &Ctx, sis: &str, ped: &str, op: &Op) -> Result<(String, String)> {
    let mut op = op.clone(); if op.modelo == "auto" { op.modelo = automatico(&instalados(), sis.len() + ped.len(), op.pensa).unwrap_or_else(|| padrao(c)) }
    match uma(c, sis, ped, &op) { Err(e) if op.pensa && e.to_string().contains("thinking") => { op.pensa = false; uma(c, sis, ped, &op) } Err(e) if !op.modelo.is_empty() && op.modelo != padrao(c) && e.to_string().contains("not found") => { op.modelo = padrao(c); uma(c, sis, ped, &op) } r => r }
}
fn uma(c: &Ctx, sis: &str, ped: &str, op: &Op) -> Result<(String, String)> {
    if !op.pensa && op.modelo.is_empty() && op.temperatura.is_none() && op.formato.is_null() { return Ok((c.ai_com(sis, ped, &op.imagens.iter().map(Vec::as_slice).collect::<Vec<_>>())?, String::new())) }
    use base64::Engine; let m = if op.modelo.is_empty() { padrao(c) } else { op.modelo.clone() }; let mut u = json!({"role": "user", "content": ped}); if !op.imagens.is_empty() { u["images"] = op.imagens.iter().map(|i| base64::engine::general_purpose::STANDARD.encode(i)).collect() } let mut b = json!({"model": m, "stream": false, "keep_alive": "2m", "messages": [{"role": "system", "content": sis}, u]}); if op.pensa { b["think"] = json!(true) } else if m.starts_with("qwen") { b["think"] = json!(false) } if let Some(t) = op.temperatura { b["options"] = json!({"temperature": t.clamp(0.0, 1.0)}) } if !op.formato.is_null() { b["format"] = op.formato.clone() }
    let ag: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(300))).http_status_as_error(false).build().into(); let r = ag.post(format!("http://127.0.0.1:{}/api/chat", porta())).header("content-type", "application/json").send(serde_json::to_vec(&b)?).map_err(|e| anyhow!("IA local indisponível (Ollama aberto? modelo {m} baixado?): {e}"))?; let v: Value = serde_json::from_slice(&r.into_body().read_to_vec()?).map_err(|e| anyhow!("a IA local respondeu fora do esperado: {e}"))?; if let Some(e) = v["error"].as_str() { bail!("IA local: {e}") }
    let t = v["message"]["content"].as_str().unwrap_or("").trim().to_owned(); if t.is_empty() { bail!("a IA local respondeu vazio; tente de novo ou escolha outro modelo ({m})") } Ok((t, v["message"]["thinking"].as_str().unwrap_or("").trim().to_owned()))
}
/// O primeiro objeto JSON de um texto, mesmo com conversa em volta.
pub fn json_de(t: &str) -> Option<Value> { let a = t.find(['{', '['])?; let f = if t.as_bytes()[a] == b'{' { '}' } else { ']' }; let z = t.rfind(f)?; if z < a { return None } serde_json::from_str(&t[a..=z]).ok() }
pub fn pede_json(c: &Ctx, sis: &str, ped: &str, formato: Value, op: &Op) -> Result<Value> { let r = pede(c, sis, ped, &Op { formato, ..op.clone() })?; json_de(&r).ok_or_else(|| anyhow!("a IA local não respondeu no formato pedido")) }

/// Ollama de mentira para testes: responde na ordem e guarda o que foi pedido.
#[cfg(test)]
pub mod falsa {
    use super::*; use std::{io::{Read, Write}, sync::{Arc, Mutex, MutexGuard}};
    static UM: Mutex<()> = Mutex::new(());
    pub struct Falsa { pub pedidos: Arc<Mutex<Vec<Value>>>, _g: MutexGuard<'static, ()> }
    pub fn com(resp: Vec<String>) -> Falsa {
        let g = UM.lock().unwrap_or_else(|e| e.into_inner()); let s = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); unsafe { std::env::set_var("SO_OLLAMA_PORTA", s.local_addr().unwrap().port().to_string()) } let pedidos = Arc::new(Mutex::new(vec![])); let p = pedidos.clone();
        std::thread::spawn(move || { let mut fila = resp.into_iter(); for c in s.incoming() { let Ok(mut c) = c else { break }; let mut b = vec![]; let mut t = [0u8; 4096]; let corpo = loop { let n = c.read(&mut t).unwrap_or(0); if n == 0 { break vec![] } b.extend(&t[..n]); if let Some(i) = b.windows(4).position(|w| w == b"\r\n\r\n") { let cab = String::from_utf8_lossy(&b[..i]).to_lowercase(); if let Some(l) = cab.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|x| x.trim().parse::<usize>().ok()) { if b.len() >= i + 4 + l { break b[i + 4..].to_vec() } } else if b.ends_with(b"0\r\n\r\n") { break b[i + 4..].iter().copied().skip_while(|x| *x != b'{').collect::<Vec<u8>>().split(|x| *x == b'\r').next().unwrap_or(&[]).to_vec() } } }; p.lock().unwrap().push(serde_json::from_slice(&corpo).unwrap_or_default()); let r = match fila.next() { Some(x) => json!({"message": {"content": x}, "done": true}), None => json!({"error": "sem resposta de teste"}) }.to_string() + "\n"; let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{r}", r.len()); } });
        Falsa { pedidos, _g: g }
    }
}
