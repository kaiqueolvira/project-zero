//! Imagem vinculada a um arquivo do disco e formatos que o navegador não abre.
use crate::comum::*;
use anyhow::{bail, Result};
use serde_json::{json, Value};

/// Caminho do Windows -> endereço de vínculo do .docx.
pub fn uri_de(c: &str) -> String { let s = c.replace('\\', "/"); let e: String = s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"/:._-~()!,'".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect(); if s.starts_with("//") { format!("file:{e}") } else if s.as_bytes().get(1) == Some(&b':') { format!("file:///{e}") } else { e } }
pub fn caminho_de(u: &str) -> String {
    let s = u.strip_prefix("file:///").or_else(|| u.strip_prefix("file:")).unwrap_or(u); let b = s.as_bytes(); let mut o = vec![]; let mut i = 0;
    while i < b.len() { if b[i] == b'%' { if let Some(v) = s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) { o.push(v); i += 3; continue } } o.push(b[i]); i += 1 }
    let s = String::from_utf8_lossy(&o).into_owned(); if u.starts_with("file:") { s.replace('/', "\\") } else { s }
}
/// Quadro mostrado quando o arquivo só guarda o vínculo.
pub fn vazia() -> String { para_uri("a.svg", br##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="150"><rect x="1" y="1" width="198" height="148" fill="#f3f3f3" stroke="#8a8a8a" stroke-dasharray="6 4"/><path d="M70 100l22-28 16 18 12-12 20 22z" fill="#c8c8c8"/></svg>"##).unwrap_or_default() }
/// Lê a imagem (do disco ou em base64) e devolve pronta para a tela. Um vínculo só é lido do próprio computador: endereço de rede ou da internet vindo de um documento é recusado.
pub fn importar(a: &Value) -> Result<Value> {
    if let Some(c) = a["caminho"].as_str() { let r = c.replace('/', "\\"); if r.starts_with("\\\\") || c.contains("://") { bail!("só imagens deste computador podem ser vinculadas") } }
    let (nome, d) = dados_de(a)?; let Some(src) = para_uri(&nome, &d) else { bail!("imagem não suportada: {nome}") }; let Some((w, h)) = medida_img(&src) else { bail!("imagem inválida") }; Ok(json!({"src":src,"w":w,"h":h}))
}
#[cfg(test)]
mod testes { use super::*;
    #[test] fn vinculos() { for c in ["C:\\Minhas fotos\\praça 1%.png", "\\\\casa\\fotos\\a.png"] { assert_eq!(caminho_de(&uri_de(c)), c) } assert_eq!(uri_de("C:\\a b.png"), "file:///C:/a%20b.png"); assert!(importar(&json!({"caminho":"\\\\casa\\x.png"})).is_err() && importar(&json!({"caminho":"//casa/x.png"})).is_err()); assert!(medida_img(&vazia()).is_some()) }
}
