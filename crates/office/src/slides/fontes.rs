//! Fontes dentro do .pptx: formato EOT (.fntdata), sem compactar.
use crate::{comum::*, texto::fontes::faces};
use serde_json::Value;
use std::collections::BTreeSet;

pub fn usadas(d: &Value) -> BTreeSet<String> {
    fn vai(v: &Value, o: &mut BTreeSet<String>) { match v { Value::Object(m) => for (k, x) in m { if k == "midia" { continue } if k == "fonte" { if let Some(f) = x.as_str().filter(|f| !f.is_empty() && !f.starts_with(['@', '+'])) { o.insert(f.into()); } } vai(x, o) }, Value::Array(a) => a.iter().for_each(|x| vai(x, o)), _ => {} } }
    let mut o = BTreeSet::new(); vai(d, &mut o); let mut te = vec![&d["tema"]]; te.extend(lista(&d["mestres"]).iter().map(|m| &m["tema"])); for x in te { for k in ["t", "c"] { let f = t(&x["fontes"], k); if !f.is_empty() { o.insert(f.into()); } } } o
}
/// Embrulha uma fonte TrueType no cabeçalho EOT (versão 2.1).
fn eot(nome: &str, neg: bool, ita: bool, d: &[u8]) -> Option<Vec<u8>> {
    let f = ttf_parser::Face::parse(d, 0).ok()?; let os2 = f.raw_face().table(ttf_parser::Tag::from_bytes(b"OS/2"))?; let head = f.raw_face().table(ttf_parser::Tag::from_bytes(b"head"))?;
    let u32b = |t: &[u8], i: usize| t.get(i..i + 4).map_or(0, |b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])); let u16b = |t: &[u8], i: usize| t.get(i..i + 2).map_or(0, |b| u16::from_be_bytes([b[0], b[1]]));
    let mut c: Vec<u8> = vec![]; c.extend((d.len() as u32).to_le_bytes()); c.extend(0x0002_0001u32.to_le_bytes()); c.extend(0u32.to_le_bytes()); c.extend(os2.get(32..42)?); c.push(1); c.push(ita as u8); c.extend((u16b(os2, 4) as u32).to_le_bytes()); c.extend(u16b(os2, 8).to_le_bytes()); c.extend(0x504Cu16.to_le_bytes());
    for i in [42, 46, 50, 54] { c.extend(u32b(os2, i).to_le_bytes()) } let pag = |i: usize| if u16b(os2, 0) >= 1 { u32b(os2, i) } else { 0 }; c.extend(pag(78).to_le_bytes()); c.extend(pag(82).to_le_bytes()); c.extend(u32b(head, 8).to_le_bytes()); c.extend([0; 16]);
    let est = match (neg, ita) { (false, false) => "Regular", (true, false) => "Bold", (false, true) => "Italic", _ => "Bold Italic" }; let versao = f.names().into_iter().find(|n| n.name_id == 5 && n.is_unicode()).and_then(|n| n.to_string()).unwrap_or_else(|| "Version 1.00".into()); let todo = if neg || ita { format!("{nome} {est}") } else { nome.into() };
    for s in [nome, est, &versao, &todo, ""] { let b: Vec<u8> = s.encode_utf16().flat_map(u16::to_le_bytes).collect(); c.extend([0, 0]); c.extend((b.len() as u16).to_le_bytes()); c.extend(b) }
    c.extend(d); let mut o = ((c.len() + 4) as u32).to_le_bytes().to_vec(); o.extend(c); Some(o)
}
/// Fonte crua de um EOT. O compactado (MTX) ainda não é lido.
fn de_eot(d: &[u8]) -> Option<Vec<u8>> {
    let n = |i: usize| Some(u32::from_le_bytes(d.get(i..i + 4)?.try_into().ok()?)); let (tam, ver, fl) = (n(4)? as usize, n(8)?, n(12)?); if !matches!(ver, 0x0001_0000 | 0x0002_0001 | 0x0002_0002) || fl & 4 != 0 { return None }
    let mut v = d.get(d.len().checked_sub(tam)?..)?.to_vec(); if fl & 0x1000_0000 != 0 { v.iter_mut().for_each(|b| *b ^= 0x50) } Some(v)
}
const TAGS: [(&str, bool, bool); 4] = [("regular", false, false), ("bold", true, false), ("italic", false, true), ("boldItalic", true, true)];
/// (nome, [(marca, arquivo)]) de cada família; a relação de cada arquivo é criada por quem grava.
pub fn partes(d: &Value) -> Vec<(String, Vec<(&'static str, Vec<u8>)>)> { usadas(d).into_iter().map(|n| { let v = faces(&n).into_iter().filter_map(|(g, i, f)| Some((TAGS.iter().find(|x| x.1 == g && x.2 == i)?.0, eot(&n, g, i, &f)?))).collect(); (n, v) }).filter(|x: &(String, Vec<_>)| !x.1.is_empty()).collect() }
/// Lê a lista de fontes da apresentação; devolve se ela tinha alguma.
pub fn le(p: &Partes, pr: No, alvo: impl Fn(&str) -> Option<String>) -> bool {
    let Some(l) = filho(pr, "embeddedFontLst") else { return false }; let mut v = vec![];
    for f in filhos(l, "embeddedFont") { let Some(nome) = filho(f, "font").and_then(|x| at(x, "typeface")) else { continue }; for (tag, neg, ita) in TAGS { if let Some(d) = filho(f, tag).and_then(|x| at(x, "id")).and_then(&alvo).and_then(|a| p.get(&a).and_then(|d| de_eot(d))) { v.push(FonteArq { nome: nome.into(), neg, ita, d }) } } } soma_fontes(v); true
}
#[cfg(test)]
mod testes { use super::*; use serde_json::json;
    #[test] fn fontes_eot() { let d = json!({"tema":{"fontes":{"t":"Cambria","c":"Calibri"}},"slides":[{"objs":[{"texto":{"ps":[{"rs":[{"t":"a","fonte":"Consolas"}]}]}}]}]}); let v = partes(&d); assert!(["Calibri", "Cambria", "Consolas"].iter().all(|n| v.iter().any(|x| x.0 == *n))); for (n, fs) in v { assert!(fs.iter().any(|x| x.0 == "regular")); for (_, e) in fs { assert_eq!(u32::from_le_bytes(e[..4].try_into().unwrap()) as usize, e.len()); let f = de_eot(&e).unwrap(); assert!(ttf_parser::Face::parse(&f, 0).unwrap().glyph_index('a').is_some(), "{n}") } } }
}
