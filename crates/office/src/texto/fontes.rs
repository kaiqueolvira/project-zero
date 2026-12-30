//! Fontes gravadas dentro do .docx (Opções > Gravação), no formato embaralhado do padrão (.odttf).
use crate::comum::*;
use serde_json::Value;
use std::collections::BTreeSet;

fn usadas(doc: &Value) -> BTreeSet<String> {
    fn vai(v: &Value, o: &mut BTreeSet<String>) { for m in lista(&v["marks"]) { if t(m, "type") == "fonte" && !t(&m["attrs"], "f").is_empty() { o.insert(t(&m["attrs"], "f").into()); } } for x in lista(&v["content"]) { vai(x, o) } }
    let mut o = BTreeSet::new(); vai(doc, &mut o); for e in doc["attrs"]["estilos"].as_object().into_iter().flatten() { if let Some(f) = e.1["c"]["fonte"].as_str().filter(|f| !f.is_empty()) { o.insert(f.into()); } } if o.is_empty() { o.insert("Calibri".into()); } o
}
fn u32_em(d: &[u8], i: usize) -> Option<usize> { Some(u32::from_be_bytes(d.get(i..i + 4)?.try_into().ok()?) as usize) }
fn u16_em(d: &[u8], i: usize) -> Option<usize> { Some(u16::from_be_bytes(d.get(i..i + 2)?.try_into().ok()?) as usize) }
/// Tira uma fonte de dentro de uma coleção (.ttc); arquivo de uma fonte só volta como está.
fn separa(d: &[u8], k: u32) -> Option<Vec<u8>> {
    if d.get(..4)? != b"ttcf" { return Some(d.to_vec()) } let ini = u32_em(d, 12 + 4 * k as usize)?; let n = u16_em(d, ini + 4)?; let mut cab = d.get(ini..ini + 12)?.to_vec(); let mut corpo: Vec<u8> = vec![]; let base = 12 + 16 * n;
    for i in 0..n { let r = d.get(ini + 12 + 16 * i..ini + 28 + 16 * i)?; let (of, len) = (u32_em(r, 8)?, u32_em(r, 12)?); cab.extend(&r[..8]); cab.extend(((base + corpo.len()) as u32).to_be_bytes()); cab.extend((len as u32).to_be_bytes()); corpo.extend(d.get(of..of.checked_add(len)?)?); while corpo.len() % 4 != 0 { corpo.push(0) } }
    cab.extend(corpo); Some(cab)
}
fn guid(s: &str) -> String { let h = |k: u64| s.bytes().fold(0xcbf2_9ce4_8422_2325u64 ^ k, |h, c| (h ^ c as u64).wrapping_mul(0x100_0000_01b3)); let x = format!("{:016X}{:016X}", h(1), h(0x9e37_79b9)); format!("{{{}-{}-4{}-A{}-{}}}", &x[..8], &x[8..12], &x[13..16], &x[17..20], &x[20..32]) }
/// Os 32 primeiros bytes são trocados pela chave, lida de trás para a frente.
fn embaralha(d: &mut [u8], g: &str) { let h: String = g.chars().filter(char::is_ascii_hexdigit).collect(); let k: Vec<u8> = (0..16).rev().filter_map(|i| u8::from_str_radix(&h[i * 2..i * 2 + 2], 16).ok()).collect(); for (i, b) in d.iter_mut().take(32).enumerate() { *b ^= k[i % 16] } }
/// As faces de uma família que a licença deixa pôr no arquivo: (negrito, itálico, fonte).
pub fn faces(nome: &str) -> Vec<(bool, bool, Vec<u8>)> {
    use usvg::fontdb::Style; let db = fontes(); let mut v = vec![];
    for (neg, ita) in [(false, false), (true, false), (false, true), (true, true)] {
        let Some(f) = db.faces().filter(|f| f.families.iter().any(|z| z.0.eq_ignore_ascii_case(nome)) && (f.style != Style::Normal) == ita && if neg { f.weight.0 == 700 } else { f.weight.0 == 400 }).min_by_key(|f| f.stretch.to_number().abs_diff(5)) else { continue };
            let Some(mut d) = db.with_face_data(f.id, |d, k| { let p = ttf_parser::Face::parse(d, k).ok()?; if !matches!(p.permissions(), Some(ttf_parser::Permissions::Installable | ttf_parser::Permissions::Editable)) || d.len() > 40 << 20 { return None } separa(d, k) }).flatten() else { continue };
        v.push((neg, ita, d));
    }
    v
}
/// Fontes gravadas no .docx aberto.
pub fn le(p: &Partes) -> Vec<FonteArq> {
    let r = rels(p, "word/fontTable.xml"); let Some(d) = texto_de(p, "word/fontTable.xml").and_then(|x| xml(x).ok()) else { return vec![] };
    let mut v = vec![]; for f in filhos(d.root_element(), "font") { for (tag, neg, ita) in [("embedRegular", false, false), ("embedBold", true, false), ("embedItalic", false, true), ("embedBoldItalic", true, true)] { let Some(e) = filho(f, tag) else { continue }; let (Some(nome), Some(i), Some(g)) = (at(f, "name"), at(e, "id"), at(e, "fontKey")) else { continue }; if g.chars().filter(char::is_ascii_hexdigit).count() != 32 { continue } let Some(mut d) = r.get(i).and_then(|r| p.get(&r.0)).cloned() else { continue }; embaralha(&mut d, g); v.push(FonteArq { nome: nome.into(), neg, ita, d }) } } v
}
type Arquivos = Vec<(String, Vec<u8>)>;
/// fontTable.xml, os alvos das relações na ordem rId1, rId2… e os arquivos. Fonte que proíbe a cópia fica de fora.
pub fn partes(doc: &Value) -> Option<(String, Vec<String>, Arquivos)> {
    let (mut x, mut al, mut fs) = (String::new(), vec![], vec![]);
    for nome in usadas(doc) {
        let mut q = String::new();
        for (neg, ita, mut d) in faces(&nome) {
            let tag = match (neg, ita) { (false, false) => "embedRegular", (true, false) => "embedBold", (false, true) => "embedItalic", _ => "embedBoldItalic" };
            let g = guid(&format!("{nome}{tag}")); embaralha(&mut d, &g); let a = format!("fonts/font{}.odttf", fs.len() + 1); fs.push((format!("word/{a}"), d)); al.push(a); q += &format!("<w:{tag} r:id=\"rId{}\" w:fontKey=\"{g}\"/>", al.len());
        }
        x += &format!("<w:font w:name=\"{}\">{q}</w:font>", esc(&nome));
    }
    (!al.is_empty()).then(|| (format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:fonts xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">{x}</w:fonts>"), al, fs))
}
#[cfg(test)]
mod testes { use super::*; use serde_json::json;
    #[test] fn fontes_no_arquivo() {
        let doc = json!({"attrs":{"estilos":{"Normal":{"c":{"fonte":"Calibri"}}}},"content":[{"type":"paragraph","content":[{"type":"text","text":"a","marks":[{"type":"fonte","attrs":{"f":"Cambria"}}]}]}]}); let (x, al, fs) = partes(&doc).unwrap(); assert_eq!(al.len(), fs.len());
        for (i, (_, d)) in fs.iter().enumerate() { let ch = x.split(&format!("rId{}\" w:fontKey=\"", i + 1)).nth(1).unwrap().split('"').next().unwrap(); assert_eq!(ch.len(), 38); let mut d = d.clone(); embaralha(&mut d, ch); let f = ttf_parser::Face::parse(&d, 0).expect("fonte legível depois de desembaralhar"); assert!(f.glyph_index('a').is_some()) }
        assert!(x.contains("Calibri") && x.contains("Cambria") && x.contains("embedBold"))
    }
}
