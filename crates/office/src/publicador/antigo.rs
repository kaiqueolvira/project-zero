//! Resgate de .pub do Publisher. O formato não tem especificação publicada: só o contêiner (MS-CFB) e as figuras (MS-ODRAW) têm.
//! Por isso traz o texto e as figuras, sem a posição, a formatação nem a divisão em páginas do original.
use crate::comum as k;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use std::io::{Cursor, Read};

fn u16_(d: &[u8], i: usize) -> usize { d.get(i..i + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]) as usize) }
fn u32_(d: &[u8], i: usize) -> usize { d.get(i..i + 4).map_or(0, |b| u32::from_le_bytes(b.try_into().unwrap()) as usize) }

/// Figuras gravadas como registros OfficeArtBlip (MS-ODRAW 2.2.23): cabeçalho de 8 bytes, um ou dois UIDs de 16 bytes, 1 byte e o arquivo.
fn figuras(d: &[u8], o: &mut Vec<Vec<u8>>, fora: &mut usize) {
    let mut i = 0; while i + 8 < d.len() {
        let (vi, tp, l) = (u16_(d, i), u16_(d, i + 2), u32_(d, i + 4)); if !(0xF01A..=0xF02A).contains(&tp) || vi & 0xF != 0 || l < 26 { i += 1; continue } let Some(c) = d.get(i + 8..(i + 8).saturating_add(l)) else { i += 1; continue };
        let ins = vi >> 4; let pula = if matches!(ins, 0x6E1 | 0x46B | 0x6E3 | 0x7A9) { 33 } else { 17 };
        let q = match tp { 0xF01E => c.get(pula..).filter(|b| b.starts_with(b"\x89PNG")).map(<[u8]>::to_vec), 0xF01D | 0xF02A => c.get(pula..).filter(|b| b.starts_with(&[0xFF, 0xD8])).map(<[u8]>::to_vec), 0xF01F => c.get(pula..).and_then(dib), 0xF01A | 0xF01B if matches!(ins, 0x3D4 | 0x3D5 | 0x216 | 0x217) => { *fora += 1; i += 8 + l; continue } _ => None };
        match q { Some(b) => { if !o.contains(&b) { o.push(b) } i += 8 + l } None => i += 1 }
    }
}
/// DIB sem cabeçalho de arquivo vira PNG.
fn dib(b: &[u8]) -> Option<Vec<u8>> {
    let cab = u32_(b, 0); if cab < 40 { return None } let bits = u16_(b, 14); let usa = u32_(b, 32); let pal = if bits <= 8 { 4 * if usa > 0 { usa.min(256) } else { 1 << bits } } else if u32_(b, 16) == 3 && cab == 40 { 12 } else { 0 }; let ini = 14 + cab + pal; let mut f = b"BM".to_vec(); f.extend(((14 + b.len()) as u32).to_le_bytes()); f.extend([0; 4]); f.extend((ini as u32).to_le_bytes()); f.extend(b);
    let im = image::load_from_memory_with_format(&f, image::ImageFormat::Bmp).ok()?; let mut o = vec![]; im.write_to(&mut Cursor::new(&mut o), image::ImageFormat::Png).ok()?; Some(o)
}
fn letra(c: u16) -> bool { matches!(c, 9 | 10 | 11 | 12 | 13 | 0x20..=0x7E | 0xA0..=0x24F | 0x370..=0x52F | 0x2010..=0x2044 | 0x20AC | 0x2122) }
/// O maior trecho seguido de texto UTF-16 do fluxo; os nomes de fontes e estilos ficam em trechos menores.
fn texto(d: &[u8]) -> String {
    let mut m: (usize, String) = (0, String::new()); for par in 0..2 { let v: Vec<u16> = d.get(par..).unwrap_or(&[]).chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect(); for t in v.split(|c| !letra(*c)) { let q = t.iter().filter(|c| char::from_u32(**c as u32).is_some_and(char::is_alphabetic)).count(); if q > m.0 && q * 2 > t.len() { m = (q, String::from_utf16_lossy(t)) } } }
    m.1.replace("\r\n", "\n").replace(['\r', '\u{c}'], "\n").replace('\u{b}', "\n").trim().to_string()
}
pub fn le(nome: &str, d: &[u8]) -> Result<Value> {
    let mut c = cfb::CompoundFile::open(Cursor::new(d)).map_err(|_| anyhow!("não é um arquivo do Publisher"))?; let fs: Vec<_> = c.walk().filter(|e| e.is_stream() && e.len() < 400 << 20).map(|e| e.path().to_path_buf()).collect();
    if !fs.iter().any(|p| { let p = p.to_string_lossy().to_lowercase(); p.contains("quill") || p.contains("escher") }) { bail!("o arquivo não tem as partes de uma publicação do Publisher") }
    let (mut im, mut fora, mut tx) = (vec![], 0, String::new()); for p in fs { let mut b = vec![]; if c.open_stream(&p).and_then(|mut s| s.read_to_end(&mut b)).is_err() { continue } let q = p.to_string_lossy().to_lowercase(); if q.contains("escher") { figuras(&b, &mut im, &mut fora) } else if q.contains("quill") { let t = texto(&b); if t.len() > tx.len() { tx = t } } }
    if tx.is_empty() && im.is_empty() { bail!("não achei texto nem figuras que dê para ler neste .pub") }
    let mut m = super::modelos::modelo("branco", &json!({}))?; let (w, h) = super::pagina::medida(&m); let mg = 42.; let mut pgs: Vec<Vec<Value>> = vec![]; let mut us: Vec<Value> = vec![];
    // Texto em caixas de página inteira, quebrado nos parágrafos; quem abre recoloca.
    let (por, cab) = (((w - 2. * mg) / 5.6) as usize, ((h - 2. * mg) / 15.5) as usize); let mut l = 0; let mut at = String::new(); let mut cxs = vec![]; for p in tx.lines() { let q = p.chars().count() / por.max(1) + 1; if l + q > cab && !at.is_empty() { cxs.push(std::mem::take(&mut at)); l = 0 } if !at.is_empty() { at.push('\n') } at += p; l += q } if !at.trim().is_empty() { cxs.push(at) }
    let mut poe = |o: Value, us: &mut Vec<Value>| -> Result<Value> { let v = crate::cena::normaliza(&o, us)?; us.push(json!({"id":v["id"]})); Ok(v) };
    for x in &cxs { pgs.push(vec![poe(json!({"tipo":"texto","x":mg,"y":mg,"w":w - 2. * mg,"h":h - 2. * mg,"texto":x,"tam":11}), &mut us)?]) }
    let (cw, ch) = ((w - 3. * mg) / 2., (h - 4. * mg) / 3.); let mut nf = 0; for b in &im { let u = format!("data:image/{};base64,{}", if b[0] == 0x89 { "png" } else { "jpeg" }, k::para_b64(b)); let Some((iw, ih)) = k::medida_img(&u) else { continue }; if iw < 2. || ih < 2. { continue } if nf % 6 == 0 { pgs.push(vec![]) } let e = (cw / iw).min(ch / ih).min(1.); let (co, li) = ((nf % 2) as f64, (nf % 6 / 2) as f64); let v = poe(json!({"tipo":"imagem","src":u,"x":mg + co * (cw + mg),"y":mg + li * (ch + mg / 2.),"w":iw * e,"h":ih * e}), &mut us)?; pgs.last_mut().unwrap().push(v); nf += 1 }
    m["props"]["titulo"] = json!(k::titulo(std::path::Path::new(nome))); m["paginas"] = json!(pgs.into_iter().enumerate().map(|(i, o)| json!({"id":format!("p{}", i + 1),"objs":o})).collect::<Vec<_>>());
    let mut av = format!("O .pub é um formato fechado: vieram o texto e {nf} figura(s), sem a posição, as cores e as fontes do original."); if fora > 0 { av += &format!(" {fora} desenho(s) vetorial(is) antigo(s) ficaram de fora.") } m["avisos"] = json!([av]); super::confere(&m)?; Ok(m)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;
    /// Arquivo montado à mão com o contêiner e os registros de figura das especificações abertas; nenhum .pub real estava disponível.
    pub fn exemplo() -> Vec<u8> {
        let png = k::de_b64("iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAIAAAD91JpzAAAAEElEQVR4nGP4z8AARAwQCgAf7gP9i18U1AAAAABJRU5ErkJggg==").unwrap(); let mut blip = vec![0u8; 17]; blip.extend(&png); let mut e = vec![7u8; 5]; e.extend(0x6E00u16.to_le_bytes()); e.extend(0xF01Eu16.to_le_bytes()); e.extend((blip.len() as u32).to_le_bytes()); e.extend(&blip);
        let u = |s: &str| s.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<_>>(); let mut q = b"CHNKINK \x01\0\x02\0".to_vec(); q.extend(u("Times New Roman")); q.extend([1, 0, 2, 0]); q.extend(u("Promoção de verão\rTudo pela metade do preço até sexta-feira.\rRua das Flores, 10")); q.extend([3, 0, 0, 0]);
        let mut c = cfb::CompoundFile::create(Cursor::new(vec![])).unwrap(); c.create_storage("/Escher").unwrap(); c.create_storage("/Quill").unwrap(); c.create_storage("/Quill/QuillSub").unwrap(); c.create_stream("/Escher/EscherDelayStm").unwrap().write_all(&e).unwrap(); c.create_stream("/Quill/QuillSub/CONTENTS").unwrap().write_all(&q).unwrap(); c.flush().unwrap(); c.into_inner().into_inner()
    }
    #[test] fn pub_antigo_traz_texto_e_figuras() {
        let d = exemplo(); if let Ok(p) = std::env::var("SO_GRAVA_PUB") { std::fs::write(p, &d).unwrap() }
        let m = le("Verao.pub", &d).unwrap(); let o = &m["paginas"][0]["objs"][0]; assert!(o.to_string().contains("Promoção de verão") && o.to_string().contains("sexta-feira") && !m.to_string().contains("Times New Roman"), "{o}"); assert_eq!(m["paginas"][1]["objs"][0]["tipo"], "imagem"); assert!(m["avisos"][0].as_str().unwrap().contains("1 figura"));
        assert!(le("x.pub", b"nada").is_err()); let mut c = cfb::CompoundFile::create(Cursor::new(vec![])).unwrap(); c.create_stream("/WordDocument").unwrap(); c.flush().unwrap(); assert!(le("x.pub", &c.into_inner().into_inner()).is_err());
    }
}
