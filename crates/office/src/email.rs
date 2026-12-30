//! Rascunho de e-mail (.eml) para o programa de e-mail da pessoa: monta a mensagem e abre. Nada é enviado daqui.
use crate::comum as k;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::Ctx;

fn t<'a>(v: &'a Value, c: &str) -> &'a str { v[c].as_str().unwrap_or("") }
fn linha(s: &str) -> String { s.replace(['\r', '\n'], " ").trim().to_string() }
fn b64(d: &[u8]) -> String { k::para_b64(d).as_bytes().chunks(76).map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join("\r\n") }
/// Palavra de cabeçalho com acento (RFC 2047), em pedaços que não passam do limite.
fn palavra(s: &str) -> String { if s.is_ascii() { s.into() } else { s.chars().collect::<Vec<_>>().chunks(14).map(|c| format!("=?UTF-8?B?{}?=", k::para_b64(c.iter().collect::<String>().as_bytes()))).collect::<Vec<_>>().join("\r\n ") } }
fn parametro(s: &str) -> String { let s = linha(s).replace(['"', '\\', '/'], "_"); if s.is_ascii() { format!("\"{s}\"") } else { format!("\"{}\"", palavra(&s).replace("\r\n ", " ")) } }
fn tipo(nome: &str) -> &'static str { match nome.rsplit('.').next().unwrap_or("").to_lowercase().as_str() { "pdf" => "application/pdf", "xps" => "application/vnd.ms-xpsdocument", "png" => "image/png", "jpg" | "jpeg" => "image/jpeg", "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document", "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation", _ => "application/octet-stream" } }
fn enderecos(s: &str) -> Result<String> {
    let v: Vec<String> = s.split([';', ',']).map(linha).filter(|x| !x.is_empty()).collect(); for x in &v { let e = x.rsplit('<').next().unwrap_or(x).trim_end_matches('>'); if !e.contains('@') || e.contains(char::is_whitespace) || !e.is_ascii() { bail!("endereço de e-mail inválido: {x}") } }
    Ok(v.iter().map(|x| match x.rsplit_once('<') { Some((n, e)) => format!("{} <{e}", palavra(n.trim().trim_matches('"'))), None => x.clone() }).collect::<Vec<_>>().join(", "))
}
/// {para, cc, cco, assunto, corpo, html, imagens: [{id, dados}], anexos: [{nome, dados}]} → bytes do .eml, marcado como não enviado.
pub fn monta(a: &Value) -> Result<Vec<u8>> {
    let mut o = String::new(); for (c, r) in [("para", "To"), ("cc", "Cc"), ("cco", "Bcc")] { let e = enderecos(t(a, c))?; if !e.is_empty() { o += &format!("{r}: {e}\r\n") } }
    o += &format!("Subject: {}\r\nX-Unsent: 1\r\nMIME-Version: 1.0\r\n", palavra(&linha(t(a, "assunto"))));
    let texto = |tp: &str, s: &str| format!("Content-Type: text/{tp}; charset=utf-8\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n", b64(s.as_bytes())); let junta = |tp: &str, n: u8, v: Vec<String>| { let l = format!("----superoffice-{n}"); let mut s = format!("Content-Type: multipart/{tp}; boundary=\"{l}\"\r\n\r\n"); for p in v { s += &format!("--{l}\r\n{p}") } s + &format!("--{l}--\r\n") };
    let (corpo, html) = (t(a, "corpo"), t(a, "html")); let mut m = if html.is_empty() { texto("plain", corpo) } else { junta("alternative", 1, vec![texto("plain", corpo), texto("html", html)]) };
    let im = a["imagens"].as_array().cloned().unwrap_or_default(); if !im.is_empty() { let mut v = vec![m]; for x in &im { let id = t(x, "id"); if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)) { bail!("imagem do corpo sem 'id' válido") } v.push(format!("Content-Type: image/png\r\nContent-ID: <{id}>\r\nContent-Disposition: inline; filename=\"{id}.png\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n", b64(&k::de_b64(t(x, "dados"))?))) } m = junta("related", 2, v) }
    let an = a["anexos"].as_array().cloned().unwrap_or_default(); if !an.is_empty() { let mut v = vec![m]; for x in &an { let n = parametro(t(x, "nome")); if n == "\"\"" { bail!("anexo sem nome") } v.push(format!("Content-Type: {}; name={n}\r\nContent-Disposition: attachment; filename={n}\r\nContent-Transfer-Encoding: base64\r\n\r\n{}\r\n", tipo(t(x, "nome")), b64(&k::de_b64(t(x, "dados"))?))) } m = junta("mixed", 3, v) }
    Ok((o + &m).into_bytes())
}
/// Grava o .eml (no 'caminho' pedido ou na pasta temporária) e, com 'abrir', chama o programa de e-mail. Sem tela, nunca abre nada.
pub fn entrega(c: &Ctx, a: &Value) -> Result<Value> {
    let d = monta(a)?; let p = match a["caminho"].as_str().filter(|s| !s.is_empty()) {
        Some(s) => { let p = std::path::PathBuf::from(s); if !p.is_absolute() || p.extension().is_none_or(|e| !e.eq_ignore_ascii_case("eml")) { bail!("'caminho' precisa ser absoluto e terminar em .eml") } if p.exists() && a["substituir"] != true { bail!("já existe um arquivo em {} (use substituir=true)", p.display()) } p }
        None => { let mut n: String = linha(t(a, "assunto")).chars().map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { '_' }).take(60).collect(); if n.trim().is_empty() { n = "Mensagem".into() } let q = std::env::temp_dir().join("SuperOffice-email"); std::fs::create_dir_all(&q)?; let seq = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|x| x.as_millis()).unwrap_or(0); q.join(format!("{} {seq}.eml", n.trim())) } };
    std::fs::write(&p, &d)?; let abre = a["abrir"] == true && !c.headless; if abre { chama(&p)? }
    Ok(json!({"caminho":p.to_string_lossy(),"aberto":abre,"bytes":d.len()}))
}
fn chama(p: &std::path::Path) -> Result<()> { std::process::Command::new("rundll32.exe").arg("url.dll,FileProtocolHandler").arg(p).spawn().map_err(|e| anyhow!("não consegui abrir o programa de e-mail: {e}"))?; Ok(()) }
/// Tipos que podem abrir direto de dentro de um arquivo. Programas, scripts, atalhos e arquivos com macro ficam de fora.
const ABRE: [&str; 29] = ["pdf", "txt", "csv", "rtf", "docx", "doc", "odt", "xlsx", "xls", "ods", "pptx", "ppt", "odp", "png", "jpg", "jpeg", "gif", "bmp", "webp", "tif", "tiff", "mp3", "wav", "m4a", "mp4", "webm", "vsdx", "publi", "epub"];
/// Grava uma cópia temporária e abre no programa da pessoa. Sem tela, só grava.
pub fn abre_copia(c: &Ctx, nome: &str, dados: &[u8]) -> Result<Value> {
    let limpo: String = nome.chars().map(|c| if "<>:\"/\\|?*".contains(c) || c.is_control() { '_' } else { c }).collect(); let limpo = limpo.trim_matches([' ', '.']).to_string(); let e = limpo.rsplit_once('.').map(|x| x.1.to_lowercase()).unwrap_or_default(); if !ABRE.contains(&e.as_str()) { bail!("por segurança, arquivos .{e} não abrem direto daqui; salve o arquivo e abra pela pasta") }
    let seq = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|x| x.as_millis()).unwrap_or(0); let q = std::env::temp_dir().join("SuperOffice-anexos").join(seq.to_string()); std::fs::create_dir_all(&q)?; let p = q.join(&limpo); std::fs::write(&p, dados)?; if !c.headless { chama(&p)? } Ok(json!({"caminho":p.to_string_lossy(),"aberto":!c.headless}))
}
/// Vários rascunhos de uma vez (mala direta), numa pasta própria. Sem tela, só grava.
pub fn abre_varios(c: &Ctx, v: &[(String, Vec<u8>)]) -> Result<Value> {
    if v.len() > 20 { bail!("são {} mensagens; abrir todas de uma vez encheria a tela. Guarde num .zip ou escolha até 20 registros", v.len()) }
    let seq = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|x| x.as_millis()).unwrap_or(0); let q = std::env::temp_dir().join("SuperOffice-email").join(format!("Mala direta {seq}")); std::fs::create_dir_all(&q)?; for (n, d) in v { let p = q.join(n); std::fs::write(&p, d)?; if !c.headless { chama(&p)? } }
    Ok(json!({"caminho":q.to_string_lossy(),"aberto":!c.headless,"mensagens":v.len()}))
}
/// Comando comum aos apps: rascunho pronto, com ou sem anexos.
pub fn comando() -> so_core::Cmd { let st = json!({"type":"string"}); so_core::cmd("email_rascunho", "Monta um rascunho de e-mail (.eml) com anexos. Não envia: com abrir=true mostra a mensagem no programa de e-mail da pessoa, que confere e envia. Endereços separados por ponto e vírgula", json!({"para":st,"cc":st,"cco":st,"assunto":st,"corpo":st,"html":st,"imagens":{"type":"array","items":{"type":"object"},"description":"[{id, dados}] PNG em base64, citado no html como cid:id"},"anexos":{"type":"array","items":{"type":"object"},"description":"[{nome, dados}] em base64"},"caminho":st,"substituir":{"type":"boolean"},"abrir":{"type":"boolean"}}), &[], false, entrega) }
#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn copia_segura() { let c = Ctx { dir: std::env::temp_dir(), headless: true }; for n in ["a.exe", "b.txt.lnk", "c.xlsm", "d.html", "semponto", "e.js"] { assert!(abre_copia(&c, n, b"x").is_err(), "{n}") } }
    #[test] fn rascunho() {
        let d = String::from_utf8(monta(&json!({"para":"José <jose@x.com>; b@y.com","assunto":"Olá\r\nBcc: z@z.com","corpo":"oi","html":"<b>oi</b>","imagens":[{"id":"p1","dados":"AAAA"}],"anexos":[{"nome":"relação.pdf","dados":"AAAA"}]})).unwrap()).unwrap();
        assert!(d.contains("X-Unsent: 1") && !d.contains("\r\nBcc:") && d.contains("<jose@x.com>, b@y.com") && d.contains("Content-ID: <p1>") && d.contains("application/pdf"), "{d}"); assert!(monta(&json!({"para":"sem arroba"})).is_err()); assert!(monta(&json!({"para":"a@b.com","imagens":[{"id":"x>\r\n","dados":""}]})).is_err());
    }
}
