//! Macros de Slides e Publicador: leitura dos módulos, projeto VBA dentro do .pptm e figura do disco para `AddPicture`.
use crate::comum::{self as k, lista, t, Partes};
use anyhow::{bail, Result};
use serde_json::{json, Value};
use so_core::{cmd, Cmd};

pub fn modulos(nome: &str, d: &[u8]) -> Result<Vec<Value>> {
    let nm = nome.to_lowercase(); if !nm.ends_with(".bas") && !nm.ends_with(".cls") { return crate::planilha::macros::de_arquivo(d) }
    let s = String::from_utf8(d.to_vec()).unwrap_or_else(|_| d.iter().map(|b| *b as char).collect()); let n = s.lines().find_map(|l| l.strip_prefix("Attribute VB_Name = \"")).and_then(|x| x.split('"').next()).unwrap_or(nome.split('.').next().unwrap_or("Modulo")).to_owned();
    Ok(vec![json!({"nome":n,"tipo":if nm.ends_with(".cls") { "classe" } else { "padrao" },"codigo":s.lines().filter(|l| !l.starts_with("Attribute ")).collect::<Vec<_>>().join("\n")})])
}
/// Lê o projeto do pacote para o modelo, guardando o original para voltar igual se ninguém mexer no código.
pub fn le(p: &Partes, d: &mut Value) { if let Some(b) = p.get("ppt/vbaProject.bin") { if d["macros"].is_null() { if let Ok(m) = crate::planilha::macros::ler(b) { d["vba"] = json!(k::para_b64(b)); d["macros"] = json!(m) } } } }
/// Põe o projeto num .pptx já pronto, que passa a ser .pptm (ou .potm).
pub fn poe(v: &mut Vec<(String, Vec<u8>)>, d: &Value) -> Result<()> {
    let ms = lista(&d["macros"]); if ms.is_empty() { return Ok(()) } let b = match d["vba"].as_str().filter(|_| d["vbaMudou"] != true) { Some(b) => k::de_b64(b)?, None => crate::planilha::macros::grava_sobre(d["vba"].as_str().and_then(|b| k::de_b64(b).ok()).as_deref(), ms)? };
    v.retain(|x| x.0 != "ppt/vbaProject.bin"); v.push(("ppt/vbaProject.bin".into(), b));
    for (n, x) in v.iter_mut() { let (a, z) = match n.as_str() { "[Content_Types].xml" => ("</Types>", "<Override PartName=\"/ppt/vbaProject.bin\" ContentType=\"application/vnd.ms-office.vbaProject\"/></Types>"), "ppt/_rels/presentation.xml.rels" => ("</Relationships>", "<Relationship Id=\"rIdVba\" Type=\"http://schemas.microsoft.com/office/2006/relationships/vbaProject\" Target=\"vbaProject.bin\"/></Relationships>"), _ => continue }; *x = String::from_utf8_lossy(x).replacen(a, z, 1).into_bytes(); }
    Ok(())
}
pub fn comandos() -> Vec<Cmd> {
    let st = json!({"type":"string"});
    vec![
        cmd("vba", "Lê os módulos de macro de um .pptm, .potm, .docm, .xlsm, .bas ou .cls ('dados' em base64, ou 'caminho')", json!({"dados":st,"caminho":st,"nome":st}), &[], false, |_, a| { let (n, d) = k::dados_de(a)?; Ok(json!({"modulos":modulos(&n, &d)?})) }),
        cmd("figura_do_disco", "Lê uma imagem do computador: dados em data URI, largura e altura em pixels", json!({"caminho":st}), &["caminho"], false, |_, a| { let c = t(a, "caminho"); if !std::path::Path::new(c).is_file() { bail!("arquivo não encontrado: {c}") } let (u, w, h) = k::imagem_de(c)?; Ok(json!({"dados":u,"w":w,"h":h})) }),
    ]
}
#[cfg(test)] mod testes {
    use super::*;
    #[test] fn vai_e_volta_no_pptm() {
        let mut d = json!({"macros":[{"nome":"Modulo1","tipo":"padrao","codigo":"Sub Ola()\n    MsgBox \"Olá\"\nEnd Sub"}]}); let base = || vec![("[Content_Types].xml".to_owned(), b"<Types></Types>".to_vec()), ("ppt/_rels/presentation.xml.rels".to_owned(), b"<Relationships></Relationships>".to_vec())];
        let mut v = base(); poe(&mut v, &d).unwrap(); let p: Partes = v.iter().cloned().collect(); let mut l = json!({}); le(&p, &mut l); assert_eq!(l["macros"][0]["nome"], "Modulo1"); assert!(t(&l["macros"][0], "codigo").contains("MsgBox \"Olá\"")); assert!(String::from_utf8_lossy(&p["[Content_Types].xml"]).contains("vbaProject"));
        // Sem mudança no código, o projeto volta byte a byte.
        let mut z = base(); poe(&mut z, &l).unwrap(); assert_eq!(z.last().unwrap().1, v.last().unwrap().1); d["macros"] = json!([]); let mut z = base(); poe(&mut z, &d).unwrap(); assert_eq!(z.len(), 2);
    }
}
