//! Mensagens .msg e modelos .oft: contêiner CFB com propriedades MAPI, lidos e gravados aqui mesmo.
use crate::{agenda::*, base::*};
use anyhow::{anyhow, Result};
use chrono::{Local, NaiveDateTime, TimeZone, Utc};
use serde_json::{json, Value};
use so_core::Ctx;
use std::io::{Cursor, Read, Write};

const IMP: [&str; 3] = ["baixa", "normal", "alta"];
const SENS: [&str; 4] = ["normal", "pessoal", "privada", "confidencial"];
type Cfb = cfb::CompoundFile<Cursor<Vec<u8>>>;
pub fn u32le(b: &[u8], i: usize) -> u32 { b.get(i..i + 4).map_or(0, |x| u32::from_le_bytes(x.try_into().unwrap())) }
const EPOCA: i64 = 11_644_473_600;
/// Data MAPI (100 ns desde 1601, UTC) para hora local.
pub fn de_filetime(n: u64) -> Option<String> { if n == 0 { return None } Some(Utc.timestamp_opt((n / 10_000_000) as i64 - EPOCA, 0).single()?.with_timezone(&Local).format("%Y-%m-%dT%H:%M:%S").to_string()) }
pub fn para_filetime(d: NaiveDateTime) -> u64 { Local.from_local_datetime(&d).earliest().map_or(0, |d| ((d.timestamp() + EPOCA) * 10_000_000) as u64) }
pub fn utf16(b: &[u8]) -> String { String::from_utf16_lossy(&b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()).trim_end_matches('\0').to_owned() }

// ---------- leitura ----------
struct Obj<'a> { f: &'a mut Cfb, dir: String, fixas: Vec<u8> }
impl<'a> Obj<'a> {
    fn novo(f: &'a mut Cfb, dir: &str, cab: usize) -> Obj<'a> { let mut b = vec![]; if let Ok(mut s) = f.open_stream(format!("{dir}/__properties_version1.0")) { let _ = s.read_to_end(&mut b); } let fixas = if b.len() > cab { b[cab..].to_vec() } else { vec![] }; Obj { f, dir: dir.into(), fixas } }
    fn bin(&mut self, id: u16, tipo: u16) -> Option<Vec<u8>> { let mut b = vec![]; self.f.open_stream(format!("{}/__substg1.0_{id:04X}{tipo:04X}", self.dir)).ok()?.take(1 << 30).read_to_end(&mut b).ok()?; Some(b) }
    fn texto(&mut self, id: u16) -> Option<String> { self.bin(id, 0x1F).map(|b| utf16(&b)).or_else(|| self.bin(id, 0x1E).map(|b| para_texto(&b).trim_end_matches('\0').to_owned())).filter(|t| !t.is_empty()) }
    fn fixa(&self, id: u16, tipo: u16) -> Option<u64> { self.fixas.chunks_exact(16).find(|c| u32le(c, 0) == (id as u32) << 16 | tipo as u32).map(|c| u64::from_le_bytes(c[8..16].try_into().unwrap())) }
}
/// Monta a mensagem da Agenda a partir das partes, venha ela de .msg ou de .pst.
#[allow(clippy::too_many_arguments)]
pub fn montar(c: &Ctx, de: String, resp: String, para: [Vec<String>; 3], assunto: String, data: Option<String>, mut html: String, anexos: Vec<(String, String, Vec<u8>)>, cab: String, imp: u64, sens: u64, msgid: Option<String>, classe: &str, lido: bool) -> Result<Value> {
    let mut an = vec![]; let mut total = html.len(); for (nome, cid, b) in anexos { total += b.len(); if !cid.is_empty() && html.contains(&format!("cid:{cid}")) { html = html.replace(&format!("cid:{cid}"), &format!("data:{};base64,{}", tipo(&nome), b64(&b))); continue } an.push(json!({"id":anexar(c, &nome, &b)?,"nome":nome,"tam":b.len()})) }
    let h = sanear_email(&html); let t = texto(&h); let [p, cc, cco] = para; let refs: Option<Vec<String>> = None;
    Ok(json!({"id":id(),"pasta":"entrada","de":de,"responder_a":resp,"para":p,"cc":cc,"cco":cco,"conversa":conversa(&assunto),"assunto":assunto,"data":data.unwrap_or_else(agora),"lido":lido,"sinalizado":false,"fixado":false,"categorias":[],"anexos":an,"tam":total,"importancia":IMP[imp.min(2) as usize],"sensibilidade":SENS[sens.min(3) as usize],
        "trecho":t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(140).collect::<String>(),"texto":t.chars().take(4000).collect::<String>(),"corpo":anexar(c, "corpo.html", h.as_bytes())?,"original":null,"cabecalho":cab,"msgid":msgid,"refs":refs,"classe":classe}))
}
pub fn com_nome(n: Option<String>, e: Option<String>) -> String { match (n.map(|n| n.trim().trim_matches('\'').to_owned()).filter(|n| !n.is_empty()), e.filter(|e| e.contains('@'))) { (Some(n), Some(e)) if n != e => format!("{n} <{e}>"), (_, Some(e)) => e, (Some(n), None) => n, _ => String::new() } }
pub fn corpo(html: Option<Vec<u8>>, rtf: Option<Vec<u8>>, txt: Option<String>, cp: u64) -> String {
    if let Some(h) = html.filter(|h| !h.is_empty()) { return if cp == 65001 || std::str::from_utf8(&h).is_ok() { String::from_utf8_lossy(&h).into_owned() } else { para_texto(&h) } }
    let t = txt.unwrap_or_default(); if let Some(h) = rtf.and_then(|r| descomprimir(&r)).map(|r| rtf_html(&r)).filter(|h| !texto(h).is_empty() || t.is_empty()) { return h }
    t.lines().map(|l| format!("<p>{}</p>", if l.trim().is_empty() { "<br>".into() } else { esc(l) })).collect()
}
pub fn ler_msg(c: &Ctx, b: &[u8]) -> Result<Value> { let mut f = cfb::CompoundFile::open(Cursor::new(b.to_vec())).map_err(|_| anyhow!("isto não é um arquivo .msg ou .oft"))?; if !f.exists("/__properties_version1.0") { return Err(anyhow!("isto não é um arquivo .msg ou .oft")) } ler_obj(c, &mut f, "", 32, 0) }
fn ler_obj(c: &Ctx, f: &mut Cfb, dir: &str, cab: usize, nivel: u8) -> Result<Value> {
    let mut subs: Vec<String> = f.read_storage(if dir.is_empty() { "/" } else { dir })?.filter(|e| e.is_storage()).map(|e| e.name().to_owned()).collect(); subs.sort(); let mut o = Obj::novo(f, dir, cab);
    let em = o.texto(0x5D01).or_else(|| o.texto(0x0C1F)).or_else(|| o.texto(0x0065)); let de = com_nome(o.texto(0x0C1A).or_else(|| o.texto(0x0042)), em); let (assunto, cabe, mid) = (o.texto(0x0037).unwrap_or_default(), o.texto(0x007D).unwrap_or_default(), o.texto(0x1035)); let classe = o.texto(0x001A).unwrap_or_default();
    let html = o.bin(0x1013, 0x102).or_else(|| o.texto(0x1013).map(String::into_bytes)); let (rtf, t) = (o.bin(0x1009, 0x102), o.texto(0x1000)); let cp = o.fixa(0x3FDE, 3).unwrap_or(0) & 0xFFFF_FFFF; let quando = o.fixa(0x0E06, 0x40).or_else(|| o.fixa(0x0039, 0x40)).and_then(de_filetime); let (imp, sens, fl) = (o.fixa(0x0017, 3).unwrap_or(1) & 0xFF, o.fixa(0x0036, 3).unwrap_or(0) & 0xFF, o.fixa(0x0E07, 3).unwrap_or(1));
    let mut ps: [Vec<String>; 3] = Default::default(); let mut an = vec![];
    for s in &subs { let d = format!("{dir}/{s}"); if s.starts_with("__recip_version1.0_") { let mut r = Obj::novo(f, &d, 8); let e = r.texto(0x39FE).or_else(|| r.texto(0x3003)); let n = com_nome(r.texto(0x3001), e); let k = r.fixa(0x0C15, 3).unwrap_or(1) & 0xF; if !n.is_empty() { ps[(k.clamp(1, 3) - 1) as usize].push(n) } }
        else if s.starts_with("__attach_version1.0_") { let mut r = Obj::novo(f, &d, 8); let nome = r.texto(0x3707).or_else(|| r.texto(0x3704)).or_else(|| r.texto(0x3001)).unwrap_or_else(|| "anexo.bin".into()); let cid = r.texto(0x3712).unwrap_or_default(); if let Some(b) = r.bin(0x3701, 0x102) { an.push((nome, cid, b)) }
            // Mensagem dentro da mensagem: vira um anexo .eml.
            else if nivel < 5 && f.exists(format!("{d}/__substg1.0_3701000D")) { let e = ler_obj(c, f, &format!("{d}/__substg1.0_3701000D"), 24, nivel + 1)?; an.push((format!("{}.eml", if txt(&e, "assunto").is_empty() { "mensagem" } else { txt(&e, "assunto") }), String::new(), montar_eml(c, &e)?)) } } }
    montar(c, de, String::new(), ps, assunto, quando, corpo(html, rtf, t, cp), an, cabe, imp, sens, mid, &classe, fl & 1 == 1)
}

// ---------- RTF ----------
const DIC: &[u8] = b"{\\rtf1\\ansi\\mac\\deff0\\deftab720{\\fonttbl;}{\\f0\\fnil \\froman \\fswiss \\fmodern \\fscript \\fdecor MS Sans SerifSymbolArialTimes New RomanCourier{\\colortbl\\red0\\green0\\blue0\r\n\\par \\pard\\plain\\f0\\fs20\\b\\i\\u\\tab\\tx";
/// RTF compactado das mensagens (LZFu).
pub fn descomprimir(b: &[u8]) -> Option<Vec<u8>> {
    let cru = u32le(b, 4) as usize; if b.len() < 16 || cru > 1 << 28 { return None } if u32le(b, 8) == 0x414C454D { return b.get(16..(16 + cru).min(b.len())).map(<[u8]>::to_vec) } if u32le(b, 8) != 0x75465A4C { return None }
    let mut d = [b' '; 4096]; d[..DIC.len()].copy_from_slice(DIC); let (mut w, mut i, mut o) = (DIC.len(), 16, Vec::with_capacity(cru)); while i < b.len() && o.len() < cru { let c = b[i]; i += 1; for k in 0..8 { if c >> k & 1 == 0 { let Some(&x) = b.get(i) else { return Some(o) }; i += 1; o.push(x); d[w] = x; w = (w + 1) % 4096 } else { let (Some(&h), Some(&l)) = (b.get(i), b.get(i + 1)) else { return Some(o) }; i += 2; let v = (h as usize) << 8 | l as usize; let (p, n) = (v >> 4, (v & 15) + 2); if p == w { o.truncate(cru); return Some(o) } for q in 0..n { let x = d[(p + q) % 4096]; o.push(x); d[w] = x; w = (w + 1) % 4096 } } } } o.truncate(cru); Some(o)
}
/// RTF para HTML. Se o RTF guarda um HTML dentro (\fromhtml), devolve esse HTML; senão, parágrafos com negrito, itálico e sublinhado.
pub fn rtf_html(b: &[u8]) -> String {
    let dentro = b.windows(9).take(4000).any(|w| w == b"\\fromhtml"); #[derive(Clone, Default)] struct E { fora: bool, tag: bool, rtf: bool, b: bool, i: bool, u: bool, uc: usize } let mut st = vec![]; let mut e = E { uc: 1, ..E::default() }; let mut o = String::new(); let mut i = 0; let mut pular = 0usize; let mut buf: Vec<u8> = vec![];
    const FORA: &[&str] = &["fonttbl", "colortbl", "stylesheet", "info", "pict", "header", "footer", "generator", "listtable", "listoverridetable", "themedata", "object", "xmlnstbl", "datastore", "latentstyles", "rsidtbl"];
    fn solta(o: &mut String, buf: &mut Vec<u8>, e: &E, dentro: bool) { if buf.is_empty() { return } let t = para_texto1252(buf); buf.clear(); if e.fora || e.rtf { return } if dentro { o.push_str(&if e.tag { t } else { esc(&t) }); return } let mut t = esc(&t); for (k, x) in [(e.b, "b"), (e.i, "i"), (e.u, "u")] { if k && !t.trim().is_empty() { t = format!("<{x}>{t}</{x}>") } } o.push_str(&t) }
    while i < b.len() { match b[i] {
        b'{' => { solta(&mut o, &mut buf, &e, dentro); st.push(e.clone()); i += 1; if b[i..].starts_with(b"\\*") { i += 2; if b[i..].starts_with(b"\\htmltag") { e.tag = true } else { e.fora = true } } }
        b'}' => { solta(&mut o, &mut buf, &e, dentro); if let Some(x) = st.pop() { e = x } i += 1 } b'\r' | b'\n' => i += 1,
        b'\\' => { i += 1; let Some(&c) = b.get(i) else { break }; if c == b'\'' { if let Some(x) = b.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok()) { if pular > 0 { pular -= 1 } else { buf.push(x) } } i += 3; continue } if !c.is_ascii_alphabetic() { match c { b'~' => buf.push(0xA0), b'\\' | b'{' | b'}' => buf.push(c), b'_' => buf.push(b'-'), _ => {} } i += 1; continue }
            let s = i; while b.get(i).is_some_and(u8::is_ascii_alphabetic) { i += 1 } let nome = std::str::from_utf8(&b[s..i]).unwrap_or(""); let s = i; if b.get(i) == Some(&b'-') { i += 1 } while b.get(i).is_some_and(u8::is_ascii_digit) { i += 1 } let n: Option<i32> = std::str::from_utf8(&b[s..i]).ok().and_then(|t| t.parse().ok()); if b.get(i) == Some(&b' ') { i += 1 } let lig = n != Some(0);
            match nome { "htmlrtf" => { solta(&mut o, &mut buf, &e, dentro); e.rtf = lig } "b" | "i" | "ul" | "ulnone" => { solta(&mut o, &mut buf, &e, dentro); match nome { "b" => e.b = lig, "i" => e.i = lig, "ul" => e.u = lig, _ => e.u = false } } "plain" => { solta(&mut o, &mut buf, &e, dentro); (e.b, e.i, e.u) = (false, false, false) } "uc" => e.uc = n.unwrap_or(1).max(0) as usize,
                "par" | "line" => { solta(&mut o, &mut buf, &e, dentro); if !e.fora && !e.rtf { o.push_str(if dentro { "\n" } else { "<br>" }) } } "tab" => buf.push(b'\t'),
                "u" => { solta(&mut o, &mut buf, &e, dentro); if !e.fora && !e.rtf { if let Some(c) = char::from_u32((n.unwrap_or(63) as i16) as u16 as u32) { o.push(c) } } pular = e.uc } "lquote" | "rquote" => buf.push(b'\''), "ldblquote" => buf.push(0x93), "rdblquote" => buf.push(0x94), "bullet" => buf.push(0x95), "endash" => buf.push(0x96), "emdash" => buf.push(0x97), "bin" => i += n.unwrap_or(0).max(0) as usize, x if FORA.contains(&x) => e.fora = true, _ => {} } }
        c => { if pular > 0 { pular -= 1 } else { buf.push(c) } i += 1 } } }
    solta(&mut o, &mut buf, &e, dentro); o
}
fn para_texto1252(b: &[u8]) -> String { b.iter().map(|&x| cp1252(x)).collect() }

// ---------- gravação ----------
#[derive(Default)] struct Prop { fixas: Vec<u8>, var: Vec<(String, Vec<u8>)> }
impl Prop {
    fn fixa(&mut self, id: u16, tipo: u16, v: u64) { self.fixas.extend(((id as u32) << 16 | tipo as u32).to_le_bytes()); self.fixas.extend(6u32.to_le_bytes()); self.fixas.extend(v.to_le_bytes()) }
    fn var(&mut self, id: u16, tipo: u16, b: Vec<u8>, extra: usize) { self.fixa(id, tipo, (b.len() + extra) as u64); self.var.push((format!("__substg1.0_{id:04X}{tipo:04X}"), b)) }
    fn txt(&mut self, id: u16, t: &str) { self.var(id, 0x1F, t.encode_utf16().flat_map(u16::to_le_bytes).collect(), 2) }
    fn gravar(self, f: &mut Cfb, dir: &str, cab: &[u8]) -> Result<()> { f.create_stream(format!("{dir}/__properties_version1.0"))?.write_all(&[cab, &self.fixas].concat())?; for (n, b) in self.var { f.create_stream(format!("{dir}/{n}"))?.write_all(&b)? } Ok(()) }
}
/// .msg (ou .oft, com `modelo`) que o Outlook abre: texto, HTML, destinatários, anexos, importância e sensibilidade.
pub fn gerar(c: &Ctx, e: &Value, html: &str, modelo: bool) -> Result<Vec<u8>> {
    let mut f = cfb::CompoundFile::create_with_version(cfb::Version::V3, Cursor::new(vec![]))?; f.set_storage_clsid("/", uuid(if modelo { "0006F046-0000-0000-C000-000000000046" } else { "00020D0B-0000-0000-C000-000000000046" }))?; f.create_storage("/__nameid_version1.0")?; for n in ["00020102", "00030102", "00040102"] { f.create_stream(format!("/__nameid_version1.0/__substg1.0_{n}"))?; }
    let par = |x: &str| match x.rsplit_once('<') { Some((n, _)) => (n.trim().trim_matches('"').to_owned(), so_end(x)), None => (x.trim().to_owned(), so_end(x)) }; let mut p = Prop::default(); let a = txt(e, "assunto"); p.txt(0x001A, "IPM.Note"); p.txt(0x0037, a); p.txt(0x0E1D, a); p.txt(0x0070, a); p.txt(0x1000, &texto(html)); p.var(0x1013, 0x102, format!("<html><head><meta charset=\"utf-8\"></head><body>{html}</body></html>").into_bytes(), 0);
    if !txt(e, "de").is_empty() { let (n, m) = par(txt(e, "de")); for (i, x) in [(0x0C1A, &n), (0x0042, &n), (0x0C1F, &m), (0x0065, &m), (0x5D01, &m), (0x5D02, &m)] { p.txt(i, x) } p.txt(0x0C1E, "SMTP"); p.txt(0x0064, "SMTP") } for (k, i) in [("para", 0x0E04), ("cc", 0x0E03), ("cco", 0x0E02)] { p.txt(i, &ends(e, k)) } if let Some(m) = e["msgid"].as_str() { p.txt(0x1035, m) } let cab = crate::agenda_filtro::cabecalho(c, e); if !cab.is_empty() { p.txt(0x007D, &cab) }
    let q = datahora(txt(e, "data")).map(para_filetime).unwrap_or(0); if q > 0 && !modelo { p.fixa(0x0039, 0x40, q); p.fixa(0x0E06, 0x40, q) } let ras = modelo || sim(e, "rascunho"); p.fixa(0x0E07, 3, if ras { 9 } else { sim(e, "lido") as u64 } | if linhas(e, "anexos").is_empty() { 0 } else { 16 }); p.fixa(0x340D, 3, 0x40000); p.fixa(0x3FDE, 3, 65001); p.fixa(0x0E1B, 0xB, !linhas(e, "anexos").is_empty() as u64); p.fixa(0x0017, 3, match txt(e, "importancia") { "alta" => 2, "baixa" => 0, _ => 1 }); p.fixa(0x0036, 3, match txt(e, "sensibilidade") { "pessoal" => 1, "privada" => 2, "confidencial" => 3, _ => 0 });
    let mut nr = 0u32; for (k, t) in [("para", 1u64), ("cc", 2), ("cco", 3)] { for x in linhas(e, k).iter().filter_map(Value::as_str) { let (n, m) = par(x); let d = format!("/__recip_version1.0_#{nr:08X}"); f.create_storage(&d)?; let mut r = Prop::default(); r.fixa(0x0C15, 3, t); r.fixa(0x3000, 3, nr as u64); r.fixa(0x0FFE, 3, 6); r.fixa(0x3900, 3, 0); r.txt(0x3001, &n); r.txt(0x3002, "SMTP"); r.txt(0x3003, &m); r.txt(0x39FE, &m); r.txt(0x5FF6, &n); r.gravar(&mut f, &d, &[0; 8])?; nr += 1 } }
    let mut na = 0u32; for x in linhas(e, "anexos") { let d = format!("/__attach_version1.0_#{na:08X}"); f.create_storage(&d)?; let nome = txt(x, "nome"); let mut r = Prop::default(); r.fixa(0x0E21, 3, na as u64); r.fixa(0x3705, 3, 1); r.fixa(0x370B, 3, 0xFFFF_FFFF); r.fixa(0x0FFE, 3, 7); r.txt(0x3707, nome); r.txt(0x3704, nome); r.txt(0x3001, nome); r.txt(0x3703, &nome.rsplit_once('.').map(|x| format!(".{}", x.1)).unwrap_or_default()); r.txt(0x370E, tipo(nome)); r.var(0x3701, 0x102, std::fs::read(anexo(c, txt(x, "id"))?)?, 0); r.gravar(&mut f, &d, &[0; 8])?; na += 1 }
    let mut cb = vec![0u8; 8]; for n in [nr, na, nr, na] { cb.extend(n.to_le_bytes()) } cb.extend([0; 8]); p.gravar(&mut f, "", &cb)?; f.flush()?; Ok(f.into_inner().into_inner())
}
fn uuid(t: &str) -> uuid::Uuid { t.parse().unwrap() }
#[cfg(test)]
mod testes { use super::*;
    #[test] fn ida_e_volta() { let d = std::env::temp_dir().join(format!("so-msg-{}", id())); let c = Ctx { dir: d.clone(), headless: true }; let a = anexar(&c, "x.txt", b"oi anexo").unwrap(); let e = json!({"assunto":"Olá ção","de":"Ana <ana@x.com>","para":["Beto <b@y.com>","so@z.com"],"cc":["C <c@z.com>"],"data":"2026-03-02T09:15:00","importancia":"alta","sensibilidade":"privada","anexos":[{"id":a,"nome":"x.txt"}],"lido":true});
        let b = gerar(&c, &e, "<p>Corpo <b>é</b></p>", false).unwrap(); let r = ler_msg(&c, &b).unwrap(); for k in ["assunto", "de", "para", "cc", "data", "importancia", "sensibilidade"] { assert_eq!(r[k], e[k], "{k}") } assert!(html_de(&c, &r).unwrap().contains("<b>é</b>")); assert_eq!(std::fs::read(anexo(&c, txt(&r["anexos"][0], "id")).unwrap()).unwrap(), b"oi anexo"); let _ = std::fs::remove_dir_all(d); }
    #[test] fn rtf() { let r = b"{\\rtf1\\ansi\\ansicpg1252\\fromhtml1 {\\*\\htmltag64 <p>}\\htmlrtf {\\htmlrtf0 Ol\\'e1 \\u8364?{\\*\\htmltag84 <b>}forte{\\*\\htmltag92 </b>}\\htmlrtf }\\htmlrtf0{\\*\\htmltag72 </p>}}"; assert_eq!(rtf_html(r), "<p>Olá €<b>forte</b></p>"); assert_eq!(rtf_html(b"{\\rtf1{\\fonttbl{\\f0 Arial;}}um \\b dois\\b0\\par tres}"), "um <b>dois</b><br>tres");
        // Exemplo da especificação MS-OXRTFCP.
        let z = [0x2d, 0, 0, 0, 0x2b, 0, 0, 0, 0x4c, 0x5a, 0x46, 0x75, 0xf1, 0xc5, 0xc7, 0xa7, 0x03, 0, 0x0a, 0, 0x72, 0x63, 0x70, 0x67, 0x31, 0x32, 0x35, 0x42, 0x32, 0x0a, 0xf3, 0x20, 0x68, 0x65, 0x6c, 0x09, 0, 0x20, 0x62, 0x77, 0x05, 0xb0, 0x6c, 0x64, 0x7d, 0x0a, 0x80, 0x0f, 0xa0]; assert_eq!(descomprimir(&z).unwrap(), b"{\\rtf1\\ansi\\ansicpg1252\\pard hello world}\r\n"); }
}
