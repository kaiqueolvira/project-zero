//! Notas: exporta páginas como seção do OneNote (.one), pela especificação aberta da Microsoft ([MS-ONESTORE] e [MS-ONE]).
//! O arquivo sai com uma revisão só por página: cabeçalho, registro de transações, listas de nós e os objetos.
use crate::{base::*, notas::ordem};
use anyhow::{bail, Result};
use serde_json::Value;
use so_core::Ctx;
use std::collections::BTreeMap;

type G = [u8; 16];
fn novo() -> G { let x = u128::from_str_radix(&(id() + &id() + &id() + &id())[..32], 16).unwrap_or(7); uuid::Builder::from_random_bytes(x.to_le_bytes()).into_uuid().to_bytes_le() }
fn g(t: &str) -> G { uuid::Uuid::parse_str(t).map(|u| u.to_bytes_le()).unwrap_or_default() }
fn crc32(b: &[u8], mut c: u32) -> u32 { c = !c; for x in b { c ^= *x as u32; for _ in 0..8 { c = if c & 1 == 1 { c >> 1 ^ 0xEDB88320 } else { c >> 1 } } } !c }
fn md5(d: &[u8]) -> G {
    const R: [u32; 16] = [7, 12, 17, 22, 5, 9, 14, 20, 4, 11, 16, 23, 6, 10, 15, 21]; let mut h = [0x67452301u32, 0xefcdab89, 0x98badcfe, 0x10325476]; let mut m = d.to_vec(); m.push(0x80); while m.len() % 64 != 56 { m.push(0) } m.extend((d.len() as u64 * 8).to_le_bytes());
    for q in m.chunks(64) { let w: Vec<u32> = q.chunks(4).map(|x| u32::from_le_bytes(x.try_into().unwrap())).collect(); let [mut a, mut b, mut c, mut e] = h;
        for i in 0..64usize { let (f, k) = match i / 16 { 0 => (b & c | !b & e, i), 1 => (e & b | !e & c, (5 * i + 1) % 16), 2 => (b ^ c ^ e, (3 * i + 5) % 16), _ => (c ^ (b | !e), 7 * i % 16) }; let t = e; e = c; c = b; let kk = (((i + 1) as f64).sin().abs() * 4294967296.) as u32; b = b.wrapping_add(a.wrapping_add(f).wrapping_add(kk).wrapping_add(w[k]).rotate_left(R[i / 16 * 4 + i % 4])); a = t; }
        h[0] = h[0].wrapping_add(a); h[1] = h[1].wrapping_add(b); h[2] = h[2].wrapping_add(c); h[3] = h[3].wrapping_add(e); }
    let mut o = [0; 16]; for (i, x) in h.iter().enumerate() { o[i * 4..i * 4 + 4].copy_from_slice(&x.to_le_bytes()) } o
}

// ---------- propriedades e objetos ----------
#[derive(Clone)]
enum V { B(bool), U8(u8), U16(u16), U32(u32), F(f32), U64(u64), D(Vec<u8>), O(usize), Os(Vec<usize>), Sp(usize), Sets(u32, Vec<Vec<(u32, V)>>) }
fn w(t: &str) -> V { V::D(t.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()) }
#[derive(Default)]
struct Obj { jcid: u32, p: Vec<(u32, V)>, arq: Option<(G, String)>, refs: u32 }
/// Um espaço de objetos: a seção, ou uma página. Os papéis dizem qual objeto é a raiz de quê.
struct Esp { gid: G, base: Vec<G>, o: Vec<Obj>, papeis: Vec<(usize, u32)>, outros: Vec<G> }
impl Esp {
    fn novo() -> Self { Esp { gid: novo(), base: vec![], o: vec![], papeis: vec![], outros: vec![] } }
    fn poe(&mut self, jcid: u32, p: Vec<(u32, V)>) -> usize { self.o.push(Obj { jcid, p, ..Default::default() }); self.o.len() - 1 }
    /// Cada GUID da tabela serve a 200 objetos: o número curto só vai até 255.
    fn curto(&self, i: usize) -> u32 { ((i / 200) as u32) << 8 | (i % 200 + 1) as u32 }
    fn longo(&self, i: usize) -> Vec<u8> { let mut b = self.base[i / 200].to_vec(); b.extend((i as u32 % 200 + 1).to_le_bytes()); b }
}
fn junta(p: &[(u32, V)], e: &Esp, oids: &mut Vec<u32>, os: &mut Vec<u32>) -> Vec<u8> {
    let mut o = (p.len() as u16).to_le_bytes().to_vec(); for (k, v) in p { o.extend((if let V::B(true) = v { k | 0x8000_0000 } else { *k }).to_le_bytes()) }
    for (_, v) in p { match v { V::B(_) => {} V::U8(x) => o.push(*x), V::U16(x) => o.extend(x.to_le_bytes()), V::U32(x) => o.extend(x.to_le_bytes()), V::F(x) => o.extend(x.to_le_bytes()), V::U64(x) => o.extend(x.to_le_bytes()), V::D(b) => { o.extend((b.len() as u32).to_le_bytes()); o.extend(b) }
        V::O(i) => oids.push(e.curto(*i)), V::Os(l) => { o.extend((l.len() as u32).to_le_bytes()); oids.extend(l.iter().map(|i| e.curto(*i))) } V::Sp(i) => { o.extend(1u32.to_le_bytes()); os.push(((e.base.len() + i) as u32) << 8 | 1) }
        V::Sets(k, l) => { o.extend((l.len() as u32).to_le_bytes()); if !l.is_empty() { o.extend(k.to_le_bytes()) } for x in l { let b = junta(x, e, oids, os); o.extend(b) } } } } o
}
fn conta(p: &[(u32, V)], r: &mut [u32]) { for (_, v) in p { match v { V::O(i) => r[*i] += 1, V::Os(l) => for i in l { r[*i] += 1 }, V::Sets(_, l) => for x in l { conta(x, r) }, _ => {} } } }

// ---------- o arquivo ----------
#[derive(Default)]
struct Arq { b: Vec<u8>, listas: Vec<(u32, u32)>, n: u32, somas: BTreeMap<G, (u32, u32)> }
enum No { S(u16, Vec<u8>), R(u16, u32, (u32, u32), Vec<u8>) }
impl Arq {
    fn bloco(&mut self, d: &[u8]) -> (u32, u32) { while self.b.len() % 8 != 0 { self.b.push(0) } let i = self.b.len() as u32; self.b.extend(d); while self.b.len() % 8 != 0 { self.b.push(0) } (i, self.b.len() as u32 - i) }
    fn lista(&mut self, nos: Vec<No>) -> (u32, u32) {
        let i = 0x10 + self.n; self.n += 1; self.listas.push((i, nos.len() as u32)); let mut d = 0xA456_7AB1_F5F7_F4C4u64.to_le_bytes().to_vec(); d.extend(i.to_le_bytes()); d.extend(0u32.to_le_bytes());
        for x in nos { let (k, base, corpo) = match x { No::S(k, c) => (k, 0, c), No::R(k, base, r, c) => { let mut b = r.0.to_le_bytes().to_vec(); b.extend(r.1.to_le_bytes()); b.extend(c); (k, base, b) } }; d.extend((k as u32 | ((corpo.len() as u32 + 4) << 10) | 1 << 23 | base << 27 | 1 << 31).to_le_bytes()); d.extend(corpo) }
        while (d.len() + 20) % 8 != 0 { d.push(0) } d.extend(u64::MAX.to_le_bytes()); d.extend(0u32.to_le_bytes()); d.extend(0x8BC2_15C3_8233_BA4Bu64.to_le_bytes()); self.bloco(&d)
    }
    fn espaco(&mut self, e: &Esp) -> (u32, u32) {
        let mut refs = vec![0u32; e.o.len()]; for x in &e.o { conta(&x.p, &mut refs) } for (i, _) in &e.papeis { refs[*i] += 1 }
        let eg = |g: &G, n: u32| { let mut b = g.to_vec(); b.extend(n.to_le_bytes()); b }; let grupo = novo(); let mut l = vec![No::S(0xB4, eg(&grupo, 1)), No::S(0x22, vec![])];
        for (i, x) in e.base.iter().chain(&e.outros).enumerate() { let mut b = (i as u32).to_le_bytes().to_vec(); b.extend(x); l.push(No::S(0x24, b)) } l.push(No::S(0x28, vec![])); l.push(No::S(0x8C, eg(&novo(), 1))); let mut crc = 0;
        for (i, x) in e.o.iter().enumerate() { let r = refs[i].max(1); crc = crc32(&r.to_le_bytes(), crc); let cr = if r < 256 { vec![r as u8] } else { r.to_le_bytes().to_vec() }; let mais = (r > 255) as u16;
            if let Some((q, ext)) = &x.arq { let mut b = e.curto(i).to_le_bytes().to_vec(); b.extend(x.jcid.to_le_bytes()); b.extend(cr); for t in [format!("<ifndf>{{{}}}", uuid::Uuid::from_bytes_le(*q).to_string().to_uppercase()), ext.clone()] { let u: Vec<u16> = t.encode_utf16().collect(); b.extend((u.len() as u32).to_le_bytes()); b.extend(u.iter().flat_map(|c| c.to_le_bytes())) } l.push(No::S(0x72 + mais, b)); continue }
            let (mut a, mut s) = (vec![], vec![]); let ps = junta(&x.p, e, &mut a, &mut s); let mut d = (a.len() as u32 | if s.is_empty() { 1 << 31 } else { 0 }).to_le_bytes().to_vec(); for q in &a { d.extend(q.to_le_bytes()) } if !s.is_empty() { d.extend((s.len() as u32).to_le_bytes()); for q in &s { d.extend(q.to_le_bytes()) } } d.extend(ps); while d.len() % 8 != 0 { d.push(0) }
            let lugar = self.bloco(&d); let mut b = e.curto(i).to_le_bytes().to_vec(); b.extend(x.jcid.to_le_bytes()); b.push(!a.is_empty() as u8 | (!s.is_empty() as u8) << 1); b.extend(cr);
            // Estilos e autores são só de leitura: levam a soma MD5 do conteúdo.
            if x.jcid >> 20 & 1 == 1 { let m = md5(&d); self.somas.entry(m).or_insert(lugar); b.extend(m); l.push(No::R(0xC4 + mais, 1, lugar, b)) } else { l.push(No::R(0xA4 + mais, 1, lugar, b)) } }
        l.push(No::S(0xB8, vec![])); let gl = self.lista(l);
        let mut r = vec![No::S(0x14, [eg(&e.gid, 1), vec![0; 4]].concat()), No::S(0x1E, [eg(&novo(), 1), vec![0; 20], 1u32.to_le_bytes().to_vec(), vec![0; 2]].concat()), No::R(0xB0, 2, gl, eg(&grupo, 1)), No::R(0x84, 1, (u32::MAX, 0), [vec![0; 8], crc.to_le_bytes().to_vec()].concat())];
        for (i, p) in &e.papeis { r.push(No::S(0x5A, [e.longo(*i), p.to_le_bytes().to_vec()].concat())) } r.push(No::S(0x1C, vec![])); let rl = self.lista(r); self.lista(vec![No::S(0xC, eg(&e.gid, 1)), No::R(0x10, 2, rl, vec![])])
    }
}

// ---------- o HTML da nota vira parágrafos ----------
#[derive(Clone, PartialEq, Default)]
struct Fmt { b: bool, i: bool, u: bool, s: bool, sup: bool, sub: bool, cor: Option<u32>, realce: Option<u32>, fonte: String, tam: u16, link: String }
enum Bl { P { t: Vec<(String, Fmt)>, nivel: u8, lista: Option<bool>, marcas: Vec<(String, bool)>, titulo: u8 }, T(Vec<Vec<Vec<Bl>>>), I(Vec<u8>, f32, String), F(String, Vec<u8>) }
pub(crate) fn sem_ent(t: &str) -> String { let mut o = String::new(); let mut r = t; while let Some(i) = r.find('&') { o.push_str(&r[..i]); r = &r[i..]; let Some(f) = r[..r.len().min(12)].find(';') else { o.push('&'); r = &r[1..]; continue }; let e = &r[1..f]; let c = match e { "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'), "apos" => Some('\''), "nbsp" => Some('\u{a0}'), _ => e.strip_prefix("#x").or(e.strip_prefix("#X")).and_then(|h| u32::from_str_radix(h, 16).ok()).or_else(|| e.strip_prefix('#').and_then(|d| d.parse().ok())).and_then(char::from_u32) }; match c { Some(c) => { o.push(c); r = &r[f + 1..] } None => { o.push('&'); r = &r[1..] } } } o + r }
fn atr(t: &str, k: &str) -> Option<String> { let mut r = t; while let Some(i) = r.find(k) { let ok = r[..i].ends_with(|c: char| c.is_whitespace()); r = &r[i + k.len()..]; if !ok { continue } if let Some(q) = r.strip_prefix("=\"") { return Some(sem_ent(&q[..q.find('"')?])) } } None }
fn cor(t: &str) -> Option<u32> { let t = t.trim(); let (r, g, b) = if let Some(h) = t.strip_prefix('#') { let h = if h.len() == 3 { h.chars().flat_map(|c| [c, c]).collect() } else { h.to_owned() }; let n = u32::from_str_radix(h.get(..6)?, 16).ok()?; (n >> 16, n >> 8 & 255, n & 255) } else { let q = t.strip_prefix("rgb")?.trim_start_matches('a').trim_start_matches('(').trim_end_matches(')'); let v: Vec<f32> = q.split(',').filter_map(|x| x.trim().parse().ok()).collect(); if v.len() < 3 || v.get(3) == Some(&0.) { return None } (v[0] as u32, v[1] as u32, v[2] as u32) }; Some(b.min(255) << 16 | g.min(255) << 8 | r.min(255)) }
fn estilo(f: &mut Fmt, st: &str) { for d in st.split(';') { let Some((k, v)) = d.split_once(':') else { continue }; let v = v.trim(); match k.trim() { "color" => f.cor = cor(v).or(f.cor), "background-color" | "background" => f.realce = cor(v).or(f.realce), "font-weight" => f.b = v == "bold" || v.parse::<u32>().is_ok_and(|n| n >= 600), "font-style" => f.i = v == "italic", "text-decoration" | "text-decoration-line" => { f.u |= v.contains("underline"); f.s |= v.contains("line-through") } "font-family" => f.fonte = v.split(',').next().unwrap_or("").trim_matches(['"', '\'', ' ']).chars().take(31).collect(), "font-size" => if let Some(p) = v.strip_suffix("px").and_then(|x| x.trim().parse::<f32>().ok()).map(|x| x * 0.75).or_else(|| v.strip_suffix("pt").and_then(|x| x.trim().parse().ok())) { f.tam = (p * 2.).round().clamp(12., 288.) as u16 }, _ => {} } } }
struct Leitor<'a> { r: &'a str, c: &'a Ctx }
enum Tk<'a> { Txt(&'a str), Tag(String, &'a str, bool) }
impl<'a> Leitor<'a> {
    fn prox(&mut self) -> Option<Tk<'a>> { if self.r.is_empty() { return None } if let Some(q) = self.r.strip_prefix('<') { if let Some(q) = q.strip_prefix("!--") { self.r = q.find("-->").map_or("", |i| &q[i + 3..]); return self.prox() } let f = q.find('>')?; let t = &q[..f]; self.r = &q[f + 1..]; let fecha = t.starts_with('/'); let n = t.trim_start_matches('/').split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or("").to_ascii_lowercase(); Some(Tk::Tag(n, t, fecha)) } else { let f = self.r.find('<').unwrap_or(self.r.len()); let t = &self.r[..f]; self.r = &self.r[f..]; Some(Tk::Txt(t)) } }
    /// Lê até a etiqueta que fecha `ate` (vazio = até o fim).
    fn blocos(&mut self, ate: &[&str]) -> Vec<Bl> {
        let mut o = vec![]; let mut fs = vec![(String::new(), Fmt::default())]; let mut listas: Vec<bool> = vec![]; let mut t: Vec<(String, Fmt)> = vec![]; let mut item = None; let mut marcas: Vec<(String, bool)> = vec![]; let mut tit = 0u8;
        macro_rules! fecha { () => { if t.iter().any(|x| !x.0.trim().is_empty()) || !marcas.is_empty() { if let Some(x) = t.last_mut() { x.0 = x.0.trim_end_matches([' ', '\n']).to_owned() } o.push(Bl::P { t: std::mem::take(&mut t), nivel: listas.len().clamp(1, 9) as u8, lista: item.take(), marcas: std::mem::take(&mut marcas), titulo: tit }) } else { t.clear() } } }
        while let Some(k) = self.prox() { match k {
            Tk::Txt(x) => { let x = sem_ent(&x.replace(['\n', '\r', '\t'], " ")); let x = if t.is_empty() { x.trim_start_matches(' ').to_owned() } else { x }; if x.is_empty() { continue } let f = fs.last().unwrap().1.clone(); match t.last_mut() { Some(u) if u.1 == f => u.0.push_str(&x), _ => t.push((x, f)) } }
            Tk::Tag(n, a, false) => {
                let mut f = fs.last().unwrap().1.clone(); if let Some(s) = atr(a, "style") { estilo(&mut f, &s) }
                if let Some(m) = atr(a, "data-marca") { fecha!(); let ok = atr(a, "data-feita").as_deref() == Some("1"); marcas = m.split(' ').filter(|x| !x.is_empty()).map(|x| (x.to_owned(), ok)).collect() }
                match n.as_str() {
                    "br" => { let f = fs.last().unwrap().1.clone(); t.push(("\u{b}".into(), f)); continue } "hr" => { fecha!(); continue }
                    "img" => { let src = atr(a, "src").unwrap_or_default(); let b = src.split_once(";base64,").and_then(|x| de_b64(x.1).ok()).or_else(|| anexo(self.c, src.rsplit('/').next()?).ok().and_then(|p| std::fs::read(p).ok())); if let Some(b) = b { fecha!(); let l = atr(a, "width").and_then(|w| w.trim_end_matches("px").parse().ok()).unwrap_or(0.); o.push(Bl::I(b, l, atr(a, "alt").unwrap_or_default())) } continue }
                    "table" => { fecha!(); let mut ls: Vec<Vec<Vec<Bl>>> = vec![]; while let Some(k) = self.prox() { match k { Tk::Tag(n, _, true) if n == "table" => break, Tk::Tag(n, _, false) if n == "tr" => ls.push(vec![]), Tk::Tag(n, _, false) if n == "td" || n == "th" => { let b = self.blocos(&["td", "th"]); if ls.is_empty() { ls.push(vec![]) } ls.last_mut().unwrap().push(b) } _ => {} } } if ls.iter().any(|l| !l.is_empty()) { o.push(Bl::T(ls)) } continue }
                    "script" | "style" | "svg" | "video" | "audio" => { let f = format!("</{n}>"); if let Some(i) = self.r.find(&f) { self.r = &self.r[i + f.len()..] } continue }
                    "ul" | "ol" => { fecha!(); listas.push(n == "ol") } "li" => { fecha!(); item = listas.last().copied() }
                    "p" | "div" | "blockquote" | "pre" | "section" | "article" | "details" | "summary" => if t.iter().any(|x| !x.0.trim().is_empty()) { fecha!() }, "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => { fecha!(); tit = n.as_bytes()[1] - b'0' }
                    "b" | "strong" => f.b = true, "i" | "em" => f.i = true, "u" => f.u = true, "s" | "strike" | "del" => f.s = true, "sup" => f.sup = true, "sub" => f.sub = true, "mark" => f.realce = f.realce.or(Some(0x00ffff)), "font" => { if let Some(c) = atr(a, "color") { f.cor = cor(&c) } if let Some(x) = atr(a, "face") { f.fonte = x.chars().take(31).collect() } }
                    "a" => f.link = atr(a, "href").filter(|h| ["http://", "https://", "mailto:", "tel:"].iter().any(|p| h.to_ascii_lowercase().starts_with(p))).map(|h| h.replace('"', "%22")).unwrap_or_default(), "input" | "col" | "wbr" | "source" => continue, _ => {} }
                if !a.ends_with('/') { fs.push((n, f)) }
            }
            Tk::Tag(n, _, true) => { if ate.contains(&n.as_str()) { break } match n.as_str() { "ul" | "ol" => { fecha!(); listas.pop(); } "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => { fecha!(); tit = 0 } "p" | "div" | "li" | "blockquote" | "pre" | "section" | "article" | "details" | "summary" => fecha!(), _ => {} } if let Some(i) = fs.iter().rposition(|x| x.0 == n) { fs.truncate(i.max(1)) } }
        } }
        fecha!(); o
    }
}

// ---------- a página ----------
struct Pagina<'a> { e: Esp, arqs: &'a mut Vec<(G, Vec<u8>)>, estilos: BTreeMap<String, usize>, marcas: BTreeMap<String, usize>, autor: usize, t: u32, v: &'a Value, normal: usize }
const DIST: [u8; 20] = [4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0x3f, 0, 0, 0x40, 0x3f];
impl Pagina<'_> {
    fn estilo(&mut self, f: &Fmt, oculto: bool) -> usize {
        let k = format!("{}{}{}{}{}{}{:?}{:?}{}|{}|{}{oculto}", f.b, f.i, f.u, f.s, f.sup, f.sub, f.cor, f.realce, f.fonte, f.tam, f.link.is_empty()); if let Some(i) = self.estilos.get(&k) { return *i }
        let l = !f.link.is_empty(); let mut p = vec![]; if f.b { p.push((0x08001C04, V::B(true))) } if f.i { p.push((0x08001C05, V::B(true))) } if f.u { p.push((0x08001C06, V::B(true))) } if f.s { p.push((0x08001C07, V::B(true))) } if f.sup { p.push((0x08001C08, V::B(true))) } if f.sub { p.push((0x08001C09, V::B(true))) }
        if !f.fonte.is_empty() { p.push((0x1C001C0A, w(&f.fonte))) } if f.tam > 0 { p.push((0x10001C0B, V::U16(f.tam))) } if let Some(c) = f.cor { p.push((0x14001C0C, V::U32(c))) } if let Some(c) = f.realce { p.push((0x14001C0D, V::U32(c))) }
        p.extend([(0x08001E16, V::B(oculto)), (0x08001E14, V::B(l)), (0x08001E19, V::B(false)), (0x14001C3B, V::U32(0x416)), (0x0C001D01, V::U8(0)), (0x08003401, V::B(false))]); let i = self.e.poe(0x12004D, p); self.estilos.insert(k, i); i
    }
    fn marca(&mut self, m: &str) -> usize {
        if let Some(i) = self.marcas.get(m) { return *i } let minha = linhas(self.v, "marcas").iter().find(|x| x["id"] == m); let nome = minha.map(|x| txt(x, "nome").to_owned()).filter(|n| !n.is_empty()).unwrap_or_else(|| match m { "definicao" => "Definição".into(), "endereco" => "Endereço".into(), "critico" => "Crítico".into(), "reuniao" => "Reunião".into(), "musica" => "Música".into(), "email" => "E-mail".into(), "prioridade1" => "Prioridade 1".into(), "prioridade2" => "Prioridade 2".into(), m => m[..1].to_uppercase() + &m[1..] });
        let forma = match m { "tarefa" => 3, "importante" => 13, "pergunta" => 15, "ideia" => 21, "critico" => 17, "contato" => 18, "telefone" => 23, "endereco" => 24, "senha" => 26, _ => if minha.is_some_and(|x| sim(x, "tarefa")) { 3 } else { 0 } };
        let n = self.marcas.len() as u16; let i = self.e.poe(0x120043, vec![(0x10003463, V::U16(n)), (0x10003464, V::U16(forma)), (0x14003465, V::U32(u32::MAX)), (0x14003466, V::U32(u32::MAX)), (0x14003467, V::U32(1)), (0x1C003468, w(&nome)), (0x0C003473, V::U8(1))]); self.marcas.insert(m.into(), i); i
    }
    fn texto(&mut self, t: &[(String, Fmt)], estilo_p: usize, extra: Vec<(u32, V)>, marcas: &[(String, bool)]) -> usize {
        let (mut s, mut fim, mut es) = (String::new(), vec![], vec![]); let mut n = 0u32; let mut dentro = String::new();
        for (x, f) in t { if f.link != dentro { dentro = f.link.clone(); if !dentro.is_empty() { let c = format!("\u{fddf}HYPERLINK \"{dentro}\""); n += c.encode_utf16().count() as u32; s += &c; fim.push(n); let e = self.estilo(&Fmt { link: dentro.clone(), ..Default::default() }, true); es.push(e) } } s += x; n += x.encode_utf16().count() as u32; fim.push(n); let e = self.estilo(f, false); es.push(e) }
        if es.is_empty() { es.push(self.estilo(&Fmt::default(), false)) } fim.pop(); let mut p = vec![(0x14001D7A, V::U32(self.t)), (0x2000342C, V::O(estilo_p)), (0x10001CFE, V::U16(0x416)), (0x1C001C22, w(&s))]; if !fim.is_empty() { p.push((0x1C001E12, V::D(fim.iter().flat_map(|x| x.to_le_bytes()).collect()))) } p.push((0x24001E13, V::Os(es)));
        if !marcas.is_empty() { let l = marcas.iter().map(|(m, ok)| { let d = self.marca(m); let mut q = vec![(0x20003488, V::O(d)), (0x1400346E, V::U32(self.t)), (0x10003470, V::U16(if *ok { 1 } else { 0 }))]; if *ok { q.push((0x1400346F, V::U32(self.t))) } q }).collect(); p.push((0x40003489, V::Sets(0x44000811, l))) }
        p.extend(extra); self.e.poe(0x6000E, p)
    }
    fn elemento(&mut self, conteudo: usize, nivel: u8, extra: Vec<(u32, V)>) -> usize { let mut p = vec![(0x14001D7A, V::U32(self.t)), (0x20001D79, V::O(self.autor)), (0x20001D78, V::O(self.autor)), (0x14001D09, V::U32(self.t)), (0x0C001C03, V::U8(nivel)), (0x24001C1F, V::Os(vec![conteudo]))]; p.extend(extra); self.e.poe(0x6000D, p) }
    fn guarda(&mut self, jcid: u32, b: Vec<u8>, ext: &str) -> usize { let k = novo(); self.arqs.push((k, b)); let i = self.e.poe(jcid, vec![]); self.e.o[i].arq = Some((k, ext.into())); i }
    fn imagem(&mut self, b: Vec<u8>, larg: f32, alt: &str) -> Option<usize> {
        let ext = match b.get(..4)? { [0x89, b'P', b'N', b'G'] => ".png", [0xff, 0xd8, ..] => ".jpg", b"GIF8" => ".gif", _ => return None }; let (l, a) = match ext { ".gif" => (u16::from_le_bytes([b[6], *b.get(7)?]) as f32, u16::from_le_bytes([*b.get(8)?, *b.get(9)?]) as f32), _ => image::ImageReader::new(std::io::Cursor::new(&b)).with_guessed_format().ok()?.into_dimensions().ok().map(|(x, y)| (x as f32, y as f32))? };
        let r = if larg > 0. { larg / l } else { 1. } / 48.; let q = self.guarda(0x80039, b, ext); let mut p = vec![(0x14001D7A, V::U32(self.t)), (0x1C001DD7, w(&format!("imagem{ext}"))), (0x20001C3F, V::O(q)), (0x140034CD, V::F(l * r)), (0x140034CE, V::F(a * r)), (0x14001C1B, V::F(l * r)), (0x14001C1C, V::F(a * r)), (0x08001CBD, V::B(true)), (0x14001C3E, V::U32(1)), (0x14001C84, V::U32(9))]; if !alt.is_empty() { p.push((0x1C001E58, w(alt))) } Some(self.e.poe(0x60011, p))
    }
    fn elementos(&mut self, l: Vec<Bl>) -> Vec<usize> {
        let mut o: Vec<usize> = vec![]; let mut pilha: Vec<(u8, usize)> = vec![];
        for b in l { let (i, nv) = match b {
            Bl::P { t, nivel, lista, marcas, titulo } => { let t: Vec<_> = t.into_iter().map(|(x, mut f)| { if titulo > 0 { f.b = true; if f.tam == 0 { f.tam = [32, 28, 24, 22, 22, 22][titulo as usize - 1] } } (x, f) }).collect(); let c = self.texto(&t, self.normal, vec![], &marcas); let mut x = vec![];
                if let Some(num) = lista { let f: Vec<u16> = if num { vec![3, 0xFFFD, 0, '.' as u16, 0] } else { vec![1, 0x2022, 0] }; let n = self.e.poe(0x60012, vec![(0x14001D7A, V::U32(self.t)), (0x1C001C1A, V::D(f.iter().flat_map(|x| x.to_le_bytes()).collect())), (0x10001D0E, V::U16(if num { 0 } else { 2 }))]); x.push((0x24001C26, V::Os(vec![n]))) } (self.elemento(c, 1, x), if lista.is_some() { nivel } else { 1 }) }
            Bl::I(b, la, alt) => match self.imagem(b, la, &alt) { Some(c) => (self.elemento(c, 1, vec![]), 1), None => continue },
            Bl::F(nome, b) => { let ext = nome.rsplit_once('.').map(|x| format!(".{}", x.1)).unwrap_or_default(); let q = self.guarda(0x80036, b, &ext); let c = self.e.poe(0x60035, vec![(0x14001D7A, V::U32(self.t)), (0x20001D9B, V::O(q)), (0x1C001D9C, w(&nome)), (0x14001C1B, V::F(4.)), (0x14001C1C, V::F(2.))]); (self.elemento(c, 1, vec![]), 1) }
            Bl::T(ls) => { let nc = ls.iter().map(Vec::len).max().unwrap_or(1).clamp(1, 255); let nl = ls.len(); let lc = (13. / nc as f32).clamp(1.5, 6.); let mut rs = vec![];
                for mut l in ls { l.truncate(nc); while l.len() < nc { l.push(vec![]) } let cs = l.into_iter().map(|c| { let mut f = self.elementos(c); if f.is_empty() { let t = self.texto(&[], self.normal, vec![], &[]); f.push(self.elemento(t, 1, vec![])) } self.e.poe(0x60024, vec![(0x14001D7A, V::U32(self.t)), (0x24001C20, V::Os(f)), (0x1C001C12, V::D(DIST.to_vec())), (0x14001C1B, V::F(lc))]) }).collect(); rs.push(self.e.poe(0x60023, vec![(0x14001D7A, V::U32(self.t)), (0x24001C20, V::Os(cs))])) }
                let mut la = vec![nc as u8]; for _ in 0..nc { la.extend(lc.to_le_bytes()) } let c = self.e.poe(0x60022, vec![(0x14001D7A, V::U32(self.t)), (0x24001C20, V::Os(rs)), (0x14001D57, V::U32(nl as u32)), (0x14001D58, V::U32(nc as u32)), (0x1C001D66, V::D(la)), (0x1C001D7D, V::D([vec![nc as u8], vec![0; nc.div_ceil(8)]].concat())), (0x08001D5E, V::B(true))]); (self.elemento(c, 1, vec![]), 1) }
        };
            // Item de dentro vira filho do elemento de fora mais perto.
            while pilha.last().is_some_and(|p| p.0 >= nv) { pilha.pop(); } match pilha.last() { Some(&(_, pai)) if nv > 1 => { self.e.o[i].p[4].1 = V::U8(1); match self.e.o[pai].p.iter_mut().find(|x| x.0 == 0x24001C20) { Some((_, V::Os(l))) => l.push(i), _ => self.e.o[pai].p.push((0x24001C20, V::Os(vec![i]))) } } _ => o.push(i) } pilha.push((nv, i)); }
        o
    }
}
fn pagina(c: &Ctx, v: &Value, p: &Value, tinta: Option<(Vec<u8>, f32)>, arqs: &mut Vec<(G, Vec<u8>)>, autor: &str) -> Result<(Esp, u32, u64)> {
    let d = datahora(txt(p, "criada")).unwrap_or_else(|_| chrono::Local::now().naive_local()); let unix = d.and_local_timezone(chrono::Local).earliest().map(|x| x.timestamp()).unwrap_or(d.and_utc().timestamp()); let t = (unix - 315_532_800).clamp(0, u32::MAX as i64) as u32; let ft = ((unix + 11_644_473_600).max(0) as u64) * 10_000_000;
    let mut e = Esp::novo(); let manif = e.poe(0x60037, vec![]); let au = e.poe(0x120001, vec![(0x1C001D75, w(autor))]); let st = |n: &str, cor: u32, fonte: &str, tam: u16| vec![(0x1C00345A, w(n)), (0x08001C04, V::B(false)), (0x08001C05, V::B(false)), (0x08001C06, V::B(false)), (0x14001C0C, V::U32(cor)), (0x1400342E, V::F(0.)), (0x1400342F, V::F(0.)), (0x14003430, V::F(0.)), (0x08001C07, V::B(false)), (0x14001C0D, V::U32(0xff00_0000)), (0x08001C09, V::B(false)), (0x08001C08, V::B(false)), (0x1C001C0A, w(fonte)), (0x10001C0B, V::U16(tam))];
    let normal = e.poe(0x12004D, st("p", 0xff00_0000, "Calibri", 22)); let s_tit = e.poe(0x12004D, st("PageTitle", 0xff00_0000, "Calibri Light", 40)); let s_dat = e.poe(0x12004D, st("PageDateTime", 0x767676, "Calibri", 20));
    let mut k = Pagina { e, arqs, estilos: BTreeMap::new(), marcas: BTreeMap::new(), autor: au, t, v, normal }; let titulo = txt(p, "titulo").trim().to_owned();
    // Título, com data e hora, no formato que o OneNote espera.
    let r = k.texto(&[(titulo.clone(), Fmt::default())], s_tit, vec![(0x08001CB4, V::B(true))], &[]); let et = k.elemento(r, 1, vec![(0x08001CB2, V::B(true)), (0x08001CB4, V::B(true))]);
    let o1 = k.e.poe(0x6000C, vec![(0x14001D7A, V::U32(t)), (0x24001C20, V::Os(vec![et])), (0x1C001C12, V::D(DIST.to_vec())), (0x0C001C03, V::U8(1)), (0x14001C1C, V::F(0.6)), (0x08001CF9, V::B(true)), (0x08001CB2, V::B(true)), (0x08001CB4, V::B(true)), (0x08001C91, V::B(true)), (0x14001CEC, V::F(4.5)), (0x08001CFF, V::B(true)), (0x14001C3E, V::U32(0)), (0x14001C84, V::U32(12))]);
    const DIA: [&str; 7] = ["segunda-feira", "terça-feira", "quarta-feira", "quinta-feira", "sexta-feira", "sábado", "domingo"]; const MES: [&str; 12] = ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"]; use chrono::{Datelike, Timelike};
    let mut ds = vec![]; for (x, marca) in [(format!("{}, {} de {} de {}", DIA[d.weekday().num_days_from_monday() as usize], d.day(), MES[d.month0() as usize], d.year()), 0x08001CB5u32), (format!("{:02}:{:02}", d.hour(), d.minute()), 0x08001C87)] { let r = k.texto(&[(x, Fmt::default())], s_dat, vec![(0x08001CDE, V::B(true)), (0x14001C3E, V::U32(1)), (0x14001C84, V::U32(12)), (0x08001C00, V::B(true)), (0x08001C88, V::B(true)), (0x08001D0C, V::B(true)), (marca, V::B(true))], &[]); ds.push(k.elemento(r, 1, vec![(0x08001CB2, V::B(true)), (0x08001D0C, V::B(true)), (0x08001C34, V::B(false))])) }
    let o2 = k.e.poe(0x6000C, vec![(0x14001D7A, V::U32(t)), (0x24001C20, V::Os(ds)), (0x1C001C12, V::D(DIST.to_vec())), (0x0C001C03, V::U8(1)), (0x14001C1C, V::F(0.6)), (0x08001CB5, V::B(true)), (0x08001C00, V::B(true)), (0x08001CB2, V::B(true)), (0x08001CDE, V::B(true)), (0x08001D0C, V::B(true)), (0x14001C3E, V::U32(0)), (0x14001C84, V::U32(12))]);
    let tn = k.e.poe(0x6002C, vec![(0x14001D7A, V::U32(t)), (0x14001C14, V::F(0.)), (0x14001C15, V::F(0.)), (0x14001C3E, V::U32(0x9000C)), (0x14001C84, V::U32(0)), (0x14001CF1, V::U32(0)), (0x24001C20, V::Os(vec![o1, o2]))]); let mut fl = vec![]; let lugar = |x: f64, y: f64| (V::F((x.max(0.) / 48.) as f32 + 0.75), V::F((y.max(0.) / 48.) as f32 + 1.8));
    if let Some((b, l)) = tinta { if let Some(i) = k.imagem(b, l, "Tinta") { let (x, y) = lugar(0., 0.); k.e.o[i].p.extend([(0x14001C14, x), (0x14001C15, y)]); fl.push(i) } }
    for x in ordem(p) { let l = match txt(x, "tipo") { "texto" => { let h = embutir(c, txt(x, "html")); Leitor { r: &h, c }.blocos(&[]) } "imagem" => match anexo(c, txt(x, "anexo")).ok().and_then(|q| std::fs::read(q).ok()) { Some(b) => vec![Bl::I(b, num(x, "l", 480.) as f32, txt(x, "alt").into())], None => continue }, _ => match anexo(c, txt(x, "anexo")).ok().and_then(|q| std::fs::read(q).ok()) { Some(b) => vec![Bl::F(txt(x, "nome").chars().take(120).collect(), b)], None => continue } };
        let f = k.elementos(l); if f.is_empty() { continue } let (hx, vy) = lugar(num(x, "x", 0.), num(x, "y", 0.)); fl.push(k.e.poe(0x6000C, vec![(0x14001D7A, V::U32(t)), (0x24001C20, V::Os(f)), (0x1C001C12, V::D(DIST.to_vec())), (0x0C001C03, V::U8(1)), (0x14001C14, hx), (0x14001C15, vy), (0x14001C1B, V::F((num(x, "l", 480.) / 48.) as f32)), (0x08001CBD, V::B(true))])) }
    let mut pp = vec![(0x14001D7A, V::U32(t)), (0x24001D5F, V::Os(vec![tn])), (0x24001C20, V::Os(fl)), (0x1C001D3C, w(&titulo)), (0x08001CDC, V::B(true)), (0x08001C8E, V::B(true)), (0x14001C4C, V::F(1.)), (0x14001C4D, V::F(1.)), (0x14001C4E, V::F(2.)), (0x14001C4F, V::F(2.)), (0x1C001D75, w(autor)), (0x08001C92, V::B(false)), (0x14001D0F, V::F(1.)), (0x14001D10, V::F(0.4))]; if titulo.is_empty() { pp.retain(|x| x.0 != 0x1C001D3C) }
    let pg = k.e.poe(0x6000B, pp); k.e.o[manif].p = vec![(0x24001C1F, V::Os(vec![pg]))]; let me = k.e.poe(0x20030, vec![]); let rv = k.e.poe(0x20044, vec![(0x20001D79, V::O(au)), (0x18001D77, V::U64(ft))]); k.e.papeis = vec![(manif, 1), (me, 2), (rv, 4)]; let mut e = k.e; for _ in 0..e.o.len().div_ceil(200) { e.base.push(novo()) } Ok((e, me as u32, ft))
}
/// `tinta` devolve o desenho à mão da página já como imagem.
pub fn fazer(c: &Ctx, v: &Value, ps: &[&Value], nome: &str, autor: &str, tinta: impl Fn(&Value) -> Option<(Vec<u8>, f32)>) -> Result<Vec<u8>> {
    if ps.len() > 2000 { bail!("são {} páginas; o limite de uma seção é 2000", ps.len()) } let mut arqs = vec![]; let mut es = vec![]; let mut sec = Esp::novo(); let sn = sec.poe(0x60007, vec![]); let sm = sec.poe(0x20031, vec![(0x14001D82, V::U32(0x28)), (0x1400348B, V::U32(0x28)), (0x14001CBE, V::U32(0xE4A88A))]); let mut series = vec![]; let mut antes = u64::MAX;
    for (i, p) in ps.iter().enumerate() { let (mut e, me, ft) = pagina(c, v, p, tinta(p), &mut arqs, autor)?; antes = antes.min(ft); let gp = novo().to_vec(); let ficha = vec![(0x1C001CF3, w(txt(p, "titulo"))), (0x1C001C30, V::D(gp)), (0x14001DFF, V::U32(num(p, "nivel", 0.) as u32 + 1)), (0x14001D82, V::U32(0x28)), (0x1400348B, V::U32(0x28)), (0x18001C65, V::U64(ft))]; e.o[me as usize].p = ficha.clone(); let m = sec.poe(0x20030, ficha); series.push(sec.poe(0x60008, vec![(0x2C001D63, V::Sp(i)), (0x1C001C30, V::D(novo().to_vec())), (0x18001C65, V::U64(ft)), (0x24003442, V::Os(vec![m]))])); sec.outros.push(e.gid); es.push(e) }
    sec.o[sn].p = vec![(0x1C001C30, V::D(novo().to_vec())), (0x18001C65, V::U64(antes)), (0x24001C20, V::Os(series))]; sec.papeis = vec![(sn, 1), (sm, 2)]; for _ in 0..sec.o.len().div_ceil(200) { sec.base.push(novo()) }
    let mut a = Arq { b: vec![0; 1024], ..Default::default() }; let eg = |g: &G| { let mut b = g.to_vec(); b.extend(1u32.to_le_bytes()); b }; let mut raiz = vec![];
    if !arqs.is_empty() { let mut l = vec![]; for (k, b) in &arqs { let mut d = g("BDE316E7-2665-4511-A4C4-8D4D0B7A9EAC").to_vec(); d.extend((b.len() as u64).to_le_bytes()); d.extend([0; 12]); d.extend(b); while (d.len() + 16) % 8 != 0 { d.push(0) } d.extend(g("71FBA722-0F79-4A0B-BB13-899256426B24")); let r = a.bloco(&d); l.push(No::R(0x94, 1, r, k.to_vec())) } let r = a.lista(l); raiz.push(No::R(0x90, 2, r, vec![])) }
    let r = a.espaco(&sec); raiz.push(No::R(0x8, 2, r, eg(&sec.gid))); raiz.push(No::S(0x4, eg(&sec.gid))); for e in &es { let r = a.espaco(e); raiz.push(No::R(0x8, 2, r, eg(&e.gid))) } let raiz = a.lista(raiz); let sm = std::mem::take(&mut a.somas).into_iter().map(|(m, r)| No::R(0xC2, 1, r, m.to_vec())).collect(); let somas = a.lista(sm);
    let mut lg = vec![]; let mut l = a.listas.clone(); l.sort(); for (i, n) in l { lg.extend(i.to_le_bytes()); lg.extend(n.to_le_bytes()) } let crc = crc32(&lg, 0); lg.extend(1u32.to_le_bytes()); lg.extend(crc.to_le_bytes()); lg.extend(u64::MAX.to_le_bytes()); lg.extend([0; 4]); let log = a.bloco(&lg);
    if a.b.len() as u64 > u32::MAX as u64 { bail!("a seção ficou grande demais para um arquivo .one") } let mut h = vec![]; for x in [g("7B5C52E4-D88C-4DA7-AEB1-5378D02996D3"), novo(), [0; 16], g("109ADD3F-911B-49F5-A5D0-1791EDC8AED8")] { h.extend(x) } for _ in 0..4 { h.extend(0x2Au32.to_le_bytes()) } h.extend([0; 8]); h.extend([0xff, 0xff, 0xff, 0xff, 0, 0, 0, 0]); h.extend(1u32.to_le_bytes()); h.extend([0; 12]); h.extend([0xff, 0xff, 0xff, 0xff, 0, 0, 0, 0]); h.extend([0; 8]); h.extend([0; 16]); h.extend(crc32(&format!("{nome}.one\0").encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<_>>(), 0).to_le_bytes());
    for r in [somas, log, raiz] { h.extend((r.0 as u64).to_le_bytes()); h.extend(r.1.to_le_bytes()) } h.extend(u64::MAX.to_le_bytes()); h.extend([0; 4]); h.extend((a.b.len() as u64).to_le_bytes()); h.extend([0; 8]); h.extend(novo()); h.extend(1u64.to_le_bytes()); h.extend([0; 16]); a.b[..h.len()].copy_from_slice(&h); Ok(a.b)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn somas() { assert_eq!(crc32(&[1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0], 0), 0xad60f150); assert_eq!(md5(b"abc")[..4], [0x90, 0x01, 0x50, 0x98]); assert_eq!(cor("rgb(1, 2, 3)"), Some(0x030201)); assert_eq!(sem_ent("a &amp;&lt; &#233; &x"), "a &< é &x") }
}
