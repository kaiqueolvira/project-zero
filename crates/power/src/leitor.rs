//! Texto de documentos em formatos fechados ou antigos: PDF, DOC, PPT, RTF, ODF, EPUB e os da Apple.
use anyhow::{anyhow, bail, Result};
use std::{collections::HashMap, io::Read};

fn u16_(b: &[u8], i: usize) -> Option<usize> { b.get(i..i + 2).map(|x| u16::from_le_bytes([x[0], x[1]]) as usize) }
fn u32_(b: &[u8], i: usize) -> Option<usize> { b.get(i..i + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize) }
fn utf16(b: &[u8]) -> String { String::from_utf16_lossy(&b.chunks_exact(2).map(|x| u16::from_le_bytes([x[0], x[1]])).collect::<Vec<_>>()) }
/// Letra da página 1252, a dos arquivos antigos do Windows.
fn cp1252(b: u8) -> char { const X: [char; 32] = ['€', ' ', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', ' ', 'Ž', ' ', ' ', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', ' ', 'ž', 'Ÿ']; if (0x80..0xA0).contains(&b) { X[b as usize - 0x80] } else { b as char } }

pub fn e_ole(b: &[u8]) -> bool { b.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) }
/// Partes de um arquivo composto (o formato de DOC, XLS e PPT antigos), pelo nome.
pub fn ole(b: &[u8]) -> Result<HashMap<String, Vec<u8>>> {
    const FIM: usize = 0xFFFF_FFFA; let ruim = || anyhow!("arquivo danificado"); if !e_ole(b) { return Err(ruim()) } let ss = 1usize << u16_(b, 30).filter(|x| *x == 9 || *x == 12).ok_or_else(ruim)?; let ms = 1usize << u16_(b, 32).filter(|x| *x == 6).ok_or_else(ruim)?; let setor = |n: usize| (n + 1).checked_mul(ss).and_then(|i| b.get(i..(i + ss).min(b.len())));
    let mut difat: Vec<usize> = (0..109).filter_map(|i| u32_(b, 76 + i * 4)).filter(|x| *x < FIM).collect(); let mut n = u32_(b, 68).unwrap_or(FIM); let mut v = 0; while n < FIM && v < 10_000 { let s = setor(n).ok_or_else(ruim)?; for i in 0..ss / 4 - 1 { if let Some(x) = u32_(s, i * 4).filter(|x| *x < FIM) { difat.push(x) } } n = u32_(s, ss - 4).unwrap_or(FIM); v += 1 }
    let mut fat = vec![]; for d in difat { let s = setor(d).ok_or_else(ruim)?; fat.extend((0..ss / 4).map(|i| u32_(s, i * 4).unwrap_or(FIM))) }
    let cadeia = |mut n: usize| -> Result<Vec<u8>> { let mut o = vec![]; let mut v = 0; while n < FIM { o.extend_from_slice(setor(n).ok_or_else(ruim)?); n = *fat.get(n).ok_or_else(ruim)?; v += 1; if v > fat.len() { return Err(ruim()) } } Ok(o) };
    let dir = cadeia(u32_(b, 48).ok_or_else(ruim)?)?; let mf = cadeia(u32_(b, 60).unwrap_or(FIM)).unwrap_or_default(); let corte = u32_(b, 56).unwrap_or(4096); let raiz = dir.get(..128).ok_or_else(ruim)?; let mini = cadeia(u32_(raiz, 116).unwrap_or(FIM)).unwrap_or_default(); let mut o = HashMap::new();
    for e in dir.chunks_exact(128) { if e[66] != 2 { continue } let l = u16_(e, 64).unwrap_or(0).clamp(2, 64); let nome = utf16(&e[..l - 2]); let (ini, tam) = (u32_(e, 116).unwrap_or(FIM), u32_(e, 120).unwrap_or(0)); let mut d = if tam < corte { let (mut x, mut n, mut v) = (vec![], ini, 0); while n < FIM { x.extend_from_slice(mini.get(n * ms..((n + 1) * ms).min(mini.len())).ok_or_else(ruim)?); n = u32_(&mf, n * 4).ok_or_else(ruim)?; v += 1; if v > mf.len() { return Err(ruim()) } } x } else { cadeia(ini)? }; d.truncate(tam); o.insert(nome, d); }
    Ok(o)
}
/// Word 97-2003: o texto fica em pedaços apontados pela tabela.
pub fn doc(b: &[u8]) -> Result<String> {
    let p = ole(b)?; let w = p.get("WordDocument").ok_or_else(|| anyhow!("não é um documento do Word"))?; let ruim = || anyhow!("documento danificado"); let f = u16_(w, 10).ok_or_else(ruim)?; if f & 0x100 != 0 { bail!("o arquivo está protegido por senha") } let t = p.get(if f & 0x200 != 0 { "1Table" } else { "0Table" }).ok_or_else(ruim)?;
    let (ini, tam) = (u32_(w, 0x1A2).ok_or_else(ruim)?, u32_(w, 0x1A6).ok_or_else(ruim)?); let c = t.get(ini..ini + tam).ok_or_else(ruim)?; let mut i = 0; while c.get(i) == Some(&1) { i += 3 + u16_(c, i + 1).ok_or_else(ruim)? } if c.get(i) != Some(&2) { return Err(ruim()) } let l = u32_(c, i + 1).ok_or_else(ruim)?; let pl = c.get(i + 5..i + 5 + l).ok_or_else(ruim)?; let n = l.saturating_sub(4) / 12; let max = u32_(w, 0x4C).unwrap_or(usize::MAX);
    let mut s = String::new(); for k in 0..n { let (a, z) = (u32_(pl, k * 4).ok_or_else(ruim)?, u32_(pl, k * 4 + 4).ok_or_else(ruim)?.min(max)); if z <= a { continue } let fc = u32_(pl, (n + 1) * 4 + k * 8 + 2).ok_or_else(ruim)?; if fc & 0x4000_0000 != 0 { let q = (fc & 0x3FFF_FFFF) / 2; s.extend(w.get(q..q + z - a).ok_or_else(ruim)?.iter().map(|x| cp1252(*x))) } else { s.push_str(&utf16(w.get(fc..fc + (z - a) * 2).ok_or_else(ruim)?)) } }
    // 19 começa um campo, 20 separa o código do resultado, 21 termina
    let (mut o, mut cod) = (String::new(), vec![]); for x in s.chars() { match x as u32 { 19 => cod.push(true), 20 => if let Some(u) = cod.last_mut() { *u = false }, 21 => { cod.pop(); } _ if cod.contains(&true) => {} 13 | 11 | 12 => o.push('\n'), 7 => o.push_str("; "), y if y < 32 && y != 9 => {} _ => o.push(x) } } Ok(o)
}
/// PowerPoint 97-2003: registros aninhados com os textos dos slides.
pub fn ppt(b: &[u8]) -> Result<String> {
    let p = ole(b)?; if p.contains_key("EncryptedSummary") { bail!("o arquivo está protegido por senha") } let d = p.get("PowerPoint Document").ok_or_else(|| anyhow!("não é uma apresentação do PowerPoint"))?; let mut o = String::new();
    fn anda(d: &[u8], o: &mut String, f: u32) { let mut i = 0; while let (Some(v), Some(t), Some(l)) = (u16_(d, i), u16_(d, i + 2), u32_(d, i + 4)) { let Some(c) = d.get(i + 8..(i + 8).saturating_add(l).min(d.len())) else { return }; match t { 0x0FA0 => { o.push_str(&utf16(c).replace(['\r', '\u{b}'], "\n")); o.push('\n') } 0x0FA8 => { o.extend(c.iter().map(|x| match *x { 13 | 11 => '\n', x => cp1252(x) })); o.push('\n') } 0x03EE => { o.push_str("\n\n"); if f < 20 { anda(c, o, f + 1) } } _ if v & 15 == 15 && f < 20 => anda(c, o, f + 1), _ => {} } i += 8 + l } }
    anda(d, &mut o, 0); Ok(o)
}
pub fn rtf(b: &[u8]) -> Result<String> {
    if !b.starts_with(b"{\\rtf") { bail!("não é um arquivo RTF") } let mut o = String::new(); let mut pilha: Vec<(bool, usize)> = vec![(false, 1)]; let (mut i, mut pula) = (0, 0usize); let mut alto = None;
    while i < b.len() { let c = b[i]; i += 1; let (fora, uc) = *pilha.last().unwrap_or(&(false, 1)); match c {
        b'{' => { if pilha.len() > 500 { bail!("arquivo RTF com grupos demais") } pilha.push((fora, uc)); pula = 0 } b'}' => { if pilha.len() > 1 { pilha.pop(); } pula = 0 } b'\r' | b'\n' => {}
        b'\\' => { let Some(&n) = b.get(i) else { break }; if n.is_ascii_alphabetic() { let a = i; while b.get(i).is_some_and(u8::is_ascii_alphabetic) { i += 1 } let w = std::str::from_utf8(&b[a..i]).unwrap_or(""); let a = i; if b.get(i) == Some(&b'-') { i += 1 } while b.get(i).is_some_and(u8::is_ascii_digit) { i += 1 } let v: Option<i32> = std::str::from_utf8(&b[a..i]).ok().and_then(|x| x.parse().ok()); if b.get(i) == Some(&b' ') { i += 1 }
                match w { "bin" => i = i.saturating_add(v.unwrap_or(0).max(0) as usize), "uc" => if let Some(u) = pilha.last_mut() { u.1 = v.unwrap_or(1).max(0) as usize }, "fonttbl" | "colortbl" | "stylesheet" | "info" | "pict" | "header" | "footer" | "headerl" | "headerr" | "headerf" | "footerl" | "footerr" | "footerf" | "object" | "themedata" | "listtable" | "listoverridetable" => if let Some(u) = pilha.last_mut() { u.0 = true }, _ if fora => {}
                    "par" | "line" | "row" | "sect" | "page" => o.push('\n'), "tab" => o.push('\t'), "cell" => o.push_str("; "), "emdash" => o.push('—'), "endash" => o.push('–'), "bullet" => o.push('•'), "lquote" => o.push('‘'), "rquote" => o.push('’'), "ldblquote" => o.push('“'), "rdblquote" => o.push('”'),
                    "u" => { let x = (v.unwrap_or(63) & 0xFFFF) as u16; pula = uc; match (alto.take(), x) { (_, 0xD800..=0xDBFF) => alto = Some(x), (Some(h), 0xDC00..=0xDFFF) => o.push_str(&String::from_utf16_lossy(&[h, x])), (_, x) => o.push(char::from_u32(x as u32).unwrap_or('?')) } } _ => {} } }
            else { i += 1; match n { b'\'' => { let h = b.get(i..i + 2).and_then(|x| std::str::from_utf8(x).ok()).and_then(|x| u8::from_str_radix(x, 16).ok()); i += 2; if pula > 0 { pula -= 1 } else if let (Some(h), false) = (h, fora) { o.push(cp1252(h)) } } b'*' => if let Some(u) = pilha.last_mut() { u.0 = true }, _ if fora => {} b'~' => o.push(' '), b'\\' | b'{' | b'}' => o.push(n as char), b'\n' | b'\r' => o.push('\n'), _ => {} } } }
        _ => if pula > 0 { pula -= 1 } else if !fora { o.push(cp1252(c)) } } } Ok(o)
}
pub fn pdf(b: &[u8]) -> Result<String> { let l = crate::pdf::le(b, 1, None).map_err(|e| anyhow!("{e}"))?; let mut o = String::new(); for (n, p) in l { o.push_str(&format!("\n# Página {n}\n")); for x in p.linhas { let x: Vec<String> = x.into_iter().flatten().collect(); if !x.is_empty() { o.push_str(&x.join(if x.len() > 2 { "; " } else { " " })); o.push('\n') } } if o.len() > 6 << 20 { break } } if o.lines().all(|l| l.is_empty() || l.starts_with('#')) { bail!("o PDF não tem texto: parece feito só de imagens") } Ok(o) }

type Zip<'a> = zip::ZipArchive<std::io::Cursor<&'a [u8]>>;
fn abre(b: &[u8]) -> Result<Zip<'_>> { if e_ole(b) { bail!("o arquivo está protegido por senha") } zip::ZipArchive::new(std::io::Cursor::new(b)).map_err(|_| anyhow!("arquivo danificado")) }
fn parte(z: &mut Zip, n: &str) -> Result<Vec<u8>> { let mut o = vec![]; z.by_name(n).map_err(|_| anyhow!("falta '{n}' no arquivo"))?.take(40 << 20).read_to_end(&mut o)?; Ok(o) }
/// Conteúdo de um ODT ou ODP, com os títulos marcados para o leitor de marcação.
pub fn odf(b: &[u8]) -> Result<String> { let mut z = abre(b)?; if parte(&mut z, "META-INF/manifest.xml").is_ok_and(|m| String::from_utf8_lossy(&m).contains("encryption-data")) { bail!("o arquivo está protegido por senha") } let s = String::from_utf8_lossy(&parte(&mut z, "content.xml")?).into_owned(); let s = s.find("<office:body").map(|i| s[i..].to_owned()).unwrap_or(s); Ok(s.replace("<text:h ", "\n# <h ").replace("<text:h>", "\n# ").replace("</text:h>", "</p>").replace("</text:p>", "</p>").replace("<text:s/>", " ").replace("<text:tab/>", " ").replace("<text:line-break/>", "<br/>").replace("</table:table-cell>", "; ").replace("<draw:page ", "\n\n<div ")) }
/// Capítulos de um EPUB, na ordem de leitura.
pub fn epub(b: &[u8]) -> Result<String> {
    use std::sync::LazyLock; use regex::Regex; static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<(?:\w+:)?(rootfile|item|itemref)\b([^>]*)>").expect("re")); static AT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"([\w-]+)\s*=\s*["']([^"']*)["']"#).expect("re"));
    fn tags(s: &str) -> Vec<(String, HashMap<String, String>)> { TAG.captures_iter(s).map(|c| (c[1].to_owned(), AT.captures_iter(&c[2]).map(|a| (a[1].to_owned(), a[2].replace("&amp;", "&").replace("%20", " "))).collect())).collect() }
    let mut z = abre(b)?; let c = String::from_utf8_lossy(&parte(&mut z, "META-INF/container.xml")?).into_owned(); let opf = tags(&c).into_iter().find(|t| t.0 == "rootfile").and_then(|t| t.1.get("full-path").cloned()).ok_or_else(|| anyhow!("livro sem índice"))?; let pasta = opf.rfind('/').map(|i| opf[..=i].to_owned()).unwrap_or_default(); let t = tags(&String::from_utf8_lossy(&parte(&mut z, &opf)?)); let m: HashMap<&str, &str> = t.iter().filter(|x| x.0 == "item").filter_map(|x| Some((x.1.get("id")?.as_str(), x.1.get("href")?.as_str()))).collect();
    let mut o = String::new(); for i in t.iter().filter(|x| x.0 == "itemref") { if let Some(h) = i.1.get("idref").and_then(|i| m.get(i.as_str())) { if let Ok(x) = parte(&mut z, &format!("{pasta}{}", h.split('#').next().unwrap_or(h))) { let x = String::from_utf8_lossy(&x).into_owned(); let k = x.find("<body").unwrap_or(0); o.push_str(&x[k..]); o.push_str("</p>\n") } } if o.len() > 20 << 20 { break } } if o.is_empty() { bail!("o livro não tem capítulos") } Ok(o)
}
/// Descompacta um bloco Snappy sem moldura.
pub fn snappy(b: &[u8]) -> Result<Vec<u8>> {
    let ruim = || anyhow!("bloco compactado danificado"); let (mut i, mut n, mut s) = (0, 0usize, 0); loop { let x = *b.get(i).ok_or_else(ruim)?; i += 1; n |= ((x & 127) as usize) << s; if x < 128 { break } s += 7; if s > 28 { return Err(ruim()) } } if n > 300 << 20 { return Err(ruim()) } let mut o: Vec<u8> = Vec::with_capacity(n.min(1 << 20));
    while i < b.len() { let t = b[i] as usize; i += 1; let (l, d) = match t & 3 { 0 => { let mut l = t >> 2; if l >= 60 { let k = l - 59; let x = b.get(i..i + k).ok_or_else(ruim)?; l = x.iter().rev().fold(0, |a, y| a << 8 | *y as usize); i += k } l += 1; o.extend_from_slice(b.get(i..i + l).ok_or_else(ruim)?); i += l; if o.len() > n { return Err(ruim()) } continue } 1 => { let x = *b.get(i).ok_or_else(ruim)? as usize; i += 1; ((t >> 2 & 7) + 4, (t >> 5) << 8 | x) } 2 => { let x = u16_(b, i).ok_or_else(ruim)?; i += 2; ((t >> 2) + 1, x) } _ => { let x = u32_(b, i).ok_or_else(ruim)?; i += 4; ((t >> 2) + 1, x) } }; if d == 0 || d > o.len() || o.len() + l > n { return Err(ruim()) } let a = o.len() - d; for k in 0..l { o.push(o[a + k]) } }
    if o.len() != n { return Err(ruim()) } Ok(o)
}
/// Campos de uma mensagem protobuf: (número, valor). Texto e submensagem vêm como bytes.
enum Pb<'a> { N(u64), B(&'a [u8]) }
fn pb(b: &[u8]) -> Vec<(u64, Pb<'_>)> { fn var(b: &[u8], i: &mut usize) -> Option<u64> { let (mut n, mut s) = (0u64, 0); loop { let x = *b.get(*i)?; *i += 1; n |= ((x & 127) as u64) << s; if x < 128 { return Some(n) } s += 7; if s > 63 { return None } } } let (mut o, mut i) = (vec![], 0); while i < b.len() { let Some(k) = var(b, &mut i) else { break }; match k & 7 { 0 => match var(b, &mut i) { Some(n) => o.push((k >> 3, Pb::N(n))), None => break }, 2 => { let Some(l) = var(b, &mut i).map(|l| l as usize) else { break }; let Some(x) = i.checked_add(l).and_then(|z| b.get(i..z)) else { break }; o.push((k >> 3, Pb::B(x))); i += l } 1 => i += 8, 5 => i += 4, _ => break } } o }
/// Pages, Keynote e Numbers: blocos de objetos compactados; os textos ficam nos tipos 2001 e 2005, e as células de texto no 6005.
pub fn iwork(b: &[u8]) -> Result<String> {
    let mut z = abre(b)?; if z.by_name(".iwpv2").is_ok() { bail!("o arquivo está protegido por senha") } let dentro = parte(&mut z, "Index.zip").ok(); let mut z = match &dentro { Some(d) => abre(d)?, None => z }; let mut ns: Vec<String> = z.file_names().filter_map(|n| n.ok()).map(|n| n.into_owned()).filter(|n| n.ends_with(".iwa")).collect(); ns.sort(); if ns.is_empty() { bail!("versão de arquivo sem leitor. Exporte como PDF") } let mut o = String::new();
    for n in ns { let c = parte(&mut z, &n)?; let (mut i, mut d) = (0, vec![]); while let Some(x) = c.get(i..i + 4) { let l = x[1] as usize | (x[2] as usize) << 8 | (x[3] as usize) << 16; let Some(y) = c.get(i + 4..i + 4 + l) else { break }; match snappy(y) { Ok(y) => d.extend(y), Err(_) => break } i += 4 + l }
        let mut i = 0; while i < d.len() { let (mut l, mut s) = (0usize, 0); while let Some(x) = d.get(i) { i += 1; l |= ((x & 127) as usize) << s; s += 7; if *x < 128 || s > 28 { break } } let Some(cab) = d.get(i..i + l).filter(|x| !x.is_empty()) else { break }; i += l;
            for (k, m) in pb(cab) { let (2, Pb::B(m)) = (k, m) else { continue }; let (mut tipo, mut tam) = (0, 0usize); for (k, v) in pb(m) { if let Pb::N(v) = v { match k { 1 => tipo = v, 3 => tam = v as usize, _ => {} } } } let Some(x) = i.checked_add(tam).and_then(|z| d.get(i..z)) else { return Ok(o) }; i += tam;
                let mut poe = |t: &[u8]| { let t = String::from_utf8_lossy(t); let t = t.trim_matches(|c: char| c.is_whitespace() || c == '\u{fffc}'); if !t.is_empty() { o.push_str(&t.replace(['\u{2028}', '\u{2029}'], "\n").replace('\u{fffc}', " ")); o.push('\n') } }; match tipo { 2001 | 2005 => for (k, v) in pb(x) { if let (3, Pb::B(t)) = (k, v) { poe(t) } }, 6005 => for (k, v) in pb(x) { if let (3, Pb::B(e)) = (k, v) { for (k, v) in pb(e) { if let (3, Pb::B(t)) = (k, v) { poe(t) } } } }, _ => {} } } } if o.len() > 6 << 20 { break } }
    Ok(o)
}

#[cfg(test)]
mod testes {
    use super::*; use std::io::Write;
    fn zipa(l: &[(&str, &[u8])]) -> Vec<u8> { let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![])); for (n, d) in l { z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(d).unwrap() } z.finish().unwrap().into_inner() }
    /// Arquivo composto mínimo com partes grandes o bastante para não irem ao mini.
    fn compoe(l: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let p = |v: &mut Vec<u8>, x: u32| v.extend(x.to_le_bytes()); let mut fat: Vec<u32> = vec![0xFFFF_FFFD, 0xFFFF_FFFE]; let mut dados = vec![]; let mut dir = vec![]; let ent = |nome: &str, t: u8, ini: u32, tam: u32| { let mut e = vec![0u8; 128]; let n: Vec<u8> = nome.encode_utf16().chain([0]).flat_map(|x| x.to_le_bytes()).collect(); e[..n.len()].copy_from_slice(&n); e[64..66].copy_from_slice(&(n.len() as u16).to_le_bytes()); e[66] = t; e[116..120].copy_from_slice(&ini.to_le_bytes()); e[120..124].copy_from_slice(&tam.to_le_bytes()); e };
        dir.extend(ent("Root Entry", 5, 0xFFFF_FFFE, 0)); for (n, d) in l { let mut d = d.clone(); d.resize(d.len().max(4096).div_ceil(512) * 512, 0); let k = d.len() / 512; let ini = fat.len() as u32; for i in 0..k { fat.push(if i + 1 == k { 0xFFFF_FFFE } else { ini + i as u32 + 1 }) } dir.extend(ent(n, 2, ini, d.len() as u32)); dados.extend(d) } dir.resize(512, 0); assert!(fat.len() <= 128); fat.resize(128, 0xFFFF_FFFF);
        let mut b = vec![0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]; b.resize(512, 0); b[30] = 9; b[32] = 6; for (i, x) in [(44, 1u32), (48, 1), (56, 4096), (60, 0xFFFF_FFFE), (68, 0xFFFF_FFFE), (76, 0)] { b[i..i + 4].copy_from_slice(&x.to_le_bytes()) } for i in 1..109 { b[76 + i * 4..80 + i * 4].copy_from_slice(&[255; 4]) } for x in fat { p(&mut b, x) } b.extend(dir); b.extend(dados); b }
    #[test]
    fn word_antigo() {
        let mut w = vec![0u8; 1024]; w[10..12].copy_from_slice(&0x200u16.to_le_bytes()); let t1 = b"Ol\xE1 \x13HYPERLINK x\x14mundo\x15\r"; let t2: Vec<u8> = "ação".encode_utf16().flat_map(|x| x.to_le_bytes()).collect(); w[0x4C..0x50].copy_from_slice(&((t1.len() + 4) as u32).to_le_bytes()); w.extend(t1); w.resize(1100, 0); w.extend(&t2); let mut pl = vec![]; for x in [0u32, t1.len() as u32, t1.len() as u32 + 4] { pl.extend(x.to_le_bytes()) } for fc in [0x4000_0000u32 | 2048, 1100] { pl.extend([0, 0]); pl.extend(fc.to_le_bytes()); pl.extend([0, 0]) } let mut c = vec![2u8]; c.extend((pl.len() as u32).to_le_bytes()); c.extend(pl); w[0x1A6..0x1AA].copy_from_slice(&(c.len() as u32).to_le_bytes());
        assert_eq!(doc(&compoe(&[("WordDocument", w.clone()), ("1Table", c.clone())])).unwrap(), "Olá mundo\nação"); w[11] |= 1; assert!(doc(&compoe(&[("WordDocument", w), ("1Table", c)])).unwrap_err().to_string().contains("senha")); assert!(doc(b"x").is_err());
    }
    #[test]
    fn powerpoint_antigo() { let r = |v: u16, t: u16, d: &[u8]| { let mut o = v.to_le_bytes().to_vec(); o.extend(t.to_le_bytes()); o.extend((d.len() as u32).to_le_bytes()); o.extend(d); o }; let mut s = r(0, 0x0FA8, b"T\xEDtulo\rDois"); s.extend(r(0, 0x0FA0, &"é".encode_utf16().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())); assert_eq!(ppt(&compoe(&[("PowerPoint Document", r(15, 0x03EE, &s))])).unwrap().trim(), "Título\nDois\né"); }
    #[test]
    fn rtf_com_acentos() { assert_eq!(rtf(b"{\\rtf1\\ansi{\\fonttbl{\\f0 Arial;}}{\\*\\gen x;}Pre\\'e7o \\b 10\\b0\\par A\\u231?\\u227?o \\{x\\}}").unwrap(), "Preço 10\nAção {x}"); assert!(rtf(b"oi").is_err()); }
    #[test]
    fn odt_epub_e_senha() {
        let o = odf(&zipa(&[("content.xml", "<office:document><office:body><text:h text:level=\"1\">Um</text:h><text:p>dois<text:s/>três</text:p></office:body></office:document>".as_bytes())])).unwrap(); assert!(o.contains("\n# <h") && o.contains("dois três</p>"), "{o}"); assert!(odf(&compoe(&[])).unwrap_err().to_string().contains("senha"));
        let e = epub(&zipa(&[("META-INF/container.xml", b"<container><rootfiles><rootfile full-path=\"O/c.opf\"/></rootfiles></container>"), ("O/c.opf", b"<package><manifest><item id=\"b\" href=\"b.xhtml\"/><item href=\"a.xhtml\" id=\"a\"/></manifest><spine><itemref idref=\"a\"/><itemref idref=\"b\"/></spine></package>"), ("O/a.xhtml", b"<html><head><title>x</title></head><body><p>primeiro</p></body></html>"), ("O/b.xhtml", b"<body><p>segundo</p></body>")])).unwrap(); assert!(e.find("primeiro") < e.find("segundo") && !e.contains("title"), "{e}");
    }
    #[test]
    fn snappy_e_apple() {
        assert_eq!(snappy(&[10, 8, b'a', b'b', b'c', 0b00001101, 3]).unwrap(), b"abcabcabca"); assert!(snappy(&[5, 0, b'a']).is_err()); let campo = |n: u8, d: &[u8]| { let mut o = vec![n << 3 | 2, d.len() as u8]; o.extend(d); o }; let msg = campo(3, "Olá Pages".as_bytes()); let mi = vec![1 << 3, 0xD1, 0x0F, 3 << 3, msg.len() as u8]; let mut ai = vec![1 << 3, 1]; ai.extend(campo(2, &mi)); let mut d = vec![ai.len() as u8]; d.extend(ai); d.extend(msg); let mut c = vec![d.len() as u8, ((d.len() - 1) << 2) as u8]; c.extend(&d); let mut f = vec![0, c.len() as u8, 0, 0]; f.extend(c); assert_eq!(iwork(&zipa(&[("Index/Document.iwa", &f)])).unwrap().trim(), "Olá Pages");
    }
    #[test]
    fn pdf_por_linhas() { let t = pdf(&crate::pdf::exemplo(&[["Item", "Qtd", "Valor"], ["Tela", "2", "90"]])).unwrap(); assert!(t.contains("# Página 1") && t.contains("Tela; 2; 90"), "{t}"); assert!(pdf(b"x").is_err()); }
}
