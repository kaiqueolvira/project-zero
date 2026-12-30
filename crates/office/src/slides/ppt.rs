//! Leitura do .ppt/.pps binário (PowerPoint 97-2003): slides, títulos, textos, anotações e figuras. Animações, desenhos e formatação fina ficam de fora.
use super::{cria_slide, padrao};
use crate::comum::{lista, n, para_b64};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use std::io::{Cursor, Read};

fn u16_(d: &[u8], i: usize) -> usize { d.get(i..i + 2).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]) as usize) }
fn u32_(d: &[u8], i: usize) -> usize { d.get(i..i + 4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize) }
fn i32_(d: &[u8], i: usize) -> f64 { u32_(d, i) as u32 as i32 as f64 }
/// Registro: versão+instância, tipo e conteúdo.
#[derive(Clone, Copy)]
struct Reg<'a> { vi: usize, tp: usize, d: &'a [u8] }
fn regs(d: &[u8]) -> Vec<Reg<'_>> { let mut i = 0; let mut o = vec![]; while i + 8 <= d.len() { let l = u32_(d, i + 4); let f = (i + 8).saturating_add(l).min(d.len()); o.push(Reg { vi: u16_(d, i), tp: u16_(d, i + 2), d: &d[i + 8..f] }); if f <= i { break } i = f } o }
impl<'a> Reg<'a> { fn filhos(&self) -> Vec<Reg<'a>> { if self.vi & 0xF == 0xF { regs(self.d) } else { vec![] } } }
fn em(d: &[u8], p: usize) -> Option<Reg<'_>> { let l = u32_(d, p + 4); Some(Reg { vi: u16_(d, p), tp: u16_(d, p + 2), d: d.get(p + 8..(p + 8).checked_add(l)?)? }) }
fn acha<'a>(r: &Reg<'a>, tp: usize, prof: usize) -> Option<Reg<'a>> { if prof > 40 { return None } r.filhos().into_iter().find_map(|x| if x.tp == tp { Some(x) } else { acha(&x, tp, prof + 1) }) }
fn limpa(s: String) -> String { s.replace('\r', "\n").replace('\u{b}', "\n").chars().filter(|c| *c == '\n' || *c == '\t' || !c.is_control()).collect::<String>().trim_end().to_string() }
fn texto(r: &Reg) -> Option<String> { match r.tp { 0x0FA0 => Some(limpa(String::from_utf16_lossy(&r.d.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect::<Vec<_>>()))), 0x0FA8 => Some(limpa(r.d.iter().map(|b| *b as char).collect())), _ => None } }
/// (tipo do texto, texto): 0 título, 1 corpo, 2 anotações, 4 outro, 5 subtítulo, 6 título central, 7/8 meia página.
fn textos(v: &[Reg]) -> Vec<(usize, String)> { let mut o = vec![]; let mut tp = 4; for r in v { if r.tp == 0x0F9F { tp = u32_(r.d, 0) } else if let Some(t) = texto(r) { o.push((tp, t)) } } o }

/// Figuras do fluxo Pictures: começo no fluxo → data URI (só PNG, JPG e BMP).
fn figuras(p: &[u8]) -> Vec<(usize, Option<String>)> { let mut i = 0; let mut o = vec![]; while i + 8 <= p.len() { let (vi, tp, l) = (u16_(p, i), u16_(p, i + 2), u32_(p, i + 4)); let Some(d) = p.get(i + 8..(i + 8).saturating_add(l)) else { break }; let ins = vi >> 4; let uri = match tp { 0xF01E => d.get(if ins == 0x6E1 { 33 } else { 17 }..).map(|b| format!("data:image/png;base64,{}", para_b64(b))), 0xF01D | 0xF02A => d.get(if matches!(ins, 0x46B | 0x6E3) { 33 } else { 17 }..).map(|b| format!("data:image/jpeg;base64,{}", para_b64(b))), _ => None }; o.push((i, uri)); i += 8 + l } o }
struct Caixa { x: f64, y: f64, w: f64, h: f64, pib: usize, txt: Vec<(usize, String)>, ph: bool }
/// Formas de um desenho, com a posição (unidades mestras de 1/576 pol. → pontos) já fora dos grupos.
fn formas(r: &Reg, f: &dyn Fn(f64, f64) -> (f64, f64), topo: bool, prof: usize, o: &mut Vec<Caixa>) {
    if prof > 30 { return } for s in r.filhos() { match s.tp {
        0xF003 => { let fs = s.filhos(); let base = fs.first().filter(|c| c.tp == 0xF004).map(|c| c.filhos()).unwrap_or_default(); let de = base.iter().find(|x| x.tp == 0xF009).map(|x| [i32_(x.d, 0), i32_(x.d, 4), i32_(x.d, 8), i32_(x.d, 12)]); let para = ancora(&base);
            if topo || prof == 0 { formas(&s, f, false, prof + 1, o) } else if let (Some(a), Some(b)) = (de, para) { let (kx, ky) = ((b[2] - b[0]) / (a[2] - a[0]).abs().max(1.), (b[3] - b[1]) / (a[3] - a[1]).abs().max(1.)); let g = move |x: f64, y: f64| f(b[0] + (x - a[0]) * kx, b[1] + (y - a[1]) * ky); formas(&s, &g, false, prof + 1, o) } else { formas(&s, f, false, prof + 1, o) } }
        0xF004 => { let v = s.filhos(); if v.iter().any(|x| x.tp == 0xF009) { continue } let Some(a) = ancora(&v) else { continue }; let ((x0, y0), (x1, y1)) = (f(a[0], a[1]), f(a[2], a[3])); let pib = v.iter().filter(|x| x.tp == 0xF00B).flat_map(|x| (0..x.vi >> 4).map(|i| (u16_(x.d, i * 6), u32_(x.d, i * 6 + 2)))).find(|p| p.0 & 0x3FFF == 0x104).map_or(0, |p| p.1); let txt = v.iter().filter(|x| x.tp == 0xF00D).flat_map(|x| textos(&regs(x.d))).collect(); let ph = v.iter().filter(|x| x.tp == 0xF011).any(|x| regs(x.d).iter().any(|q| q.tp == 0x0BC3)); o.push(Caixa { x: x0, y: y0, w: (x1 - x0).abs(), h: (y1 - y0).abs(), pib, txt, ph }) }
        _ => formas(&s, f, topo, prof + 1, o),
    } }
}
/// Esquerda, topo, direita e base da âncora.
fn ancora(v: &[Reg]) -> Option<[f64; 4]> { v.iter().find_map(|x| match x.tp { 0xF010 if x.d.len() >= 16 => { Some([i32_(x.d, 4), i32_(x.d, 0), i32_(x.d, 8), i32_(x.d, 12)]) } 0xF010 if x.d.len() >= 8 => { let g = |i| u16_(x.d, i) as u16 as i16 as f64; Some([g(2), g(0), g(4), g(6)]) } 0xF00F if x.d.len() >= 16 => Some([i32_(x.d, 0), i32_(x.d, 4), i32_(x.d, 8), i32_(x.d, 12)]), _ => None }) }

pub fn le(d: &[u8]) -> Result<Value> {
    let mut c = cfb::CompoundFile::open(Cursor::new(d)).map_err(|_| anyhow!("não é um .ppt válido"))?; let mut fl = |nm: &str| -> Vec<u8> { let mut v = vec![]; if let Ok(mut s) = c.open_stream(nm) { let _ = s.read_to_end(&mut v); } v }; let doc = fl("/PowerPoint Document"); let usr = fl("/Current User"); let pics = fl("/Pictures");
    if doc.is_empty() { bail!("este arquivo não tem uma apresentação do PowerPoint 97-2003") } if u32_(&usr, 12) == 0xF3D1_C4DF { bail!("este .ppt antigo tem senha: a cifra do PowerPoint 97-2003 não é lida") }
    // Diretório de objetos: da edição mais nova para a mais velha, vale a primeira posição vista.
    let mut pos = std::collections::HashMap::new(); let mut ed = u32_(&usr, 16); let mut raiz = 0; for _ in 0..1000 { let Some(r) = em(&doc, ed).filter(|r| r.tp == 0x0FF5) else { break }; if raiz == 0 { raiz = u32_(r.d, 16) } if let Some(q) = em(&doc, u32_(r.d, 12)).filter(|q| q.tp == 0x1772) { let mut i = 0; while i + 4 <= q.d.len() { let v = u32_(q.d, i); let (id, k) = (v & 0xF_FFFF, v >> 20); i += 4; for j in 0..k { if i + 4 > q.d.len() { break } pos.entry(id + j).or_insert(u32_(q.d, i)); i += 4 } } } let ant = u32_(r.d, 8); if ant == 0 || ant == ed { break } ed = ant }
    let dc = pos.get(&raiz).and_then(|p| em(&doc, *p)).filter(|r| r.tp == 0x03E8).or_else(|| regs(&doc).into_iter().rev().find(|r| r.tp == 0x03E8)).ok_or_else(|| anyhow!("o .ppt está danificado"))?; let fs = dc.filhos();
    let at = fs.iter().find(|x| x.tp == 0x03E9); let pt = |v: f64| v * 72. / 576.; let (w, h) = at.map(|a| (pt(i32_(a.d, 0)), pt(i32_(a.d, 4)))).filter(|q| q.0 > 50. && q.1 > 50. && q.0 < 5000. && q.1 < 5000.).unwrap_or((720., 540.));
    let figs = figuras(&pics); let bse: Vec<Option<String>> = fs.iter().find(|x| x.tp == 0x040B).and_then(|g| acha(g, 0xF001, 0)).map(|b| b.filhos().iter().map(|e| { if e.tp != 0xF007 { return None } let de = u32_(e.d, 28); figs.iter().find(|x| x.0 == de).and_then(|x| x.1.clone()) }).collect()).unwrap_or_default();
    // Listas: instância 0 = slides, 2 = anotações. O texto dos espaços fica aqui, depois de cada SlidePersistAtom.
    struct S<'a> { r: usize, id: usize, tx: Vec<Reg<'a>> } let lst = |ins: usize| -> Vec<S<'_>> { let mut o: Vec<S> = vec![]; for l in fs.iter().filter(|x| x.tp == 0x0FF0 && x.vi >> 4 == ins) { for r in l.filhos() { if r.tp == 0x03F3 { o.push(S { r: u32_(r.d, 0), id: u32_(r.d, 12), tx: vec![] }) } else if let Some(u) = o.last_mut() { u.tx.push(r) } } } o }; let sl = lst(0); let nt = lst(2); if sl.is_empty() { bail!("a apresentação não tem slides") }
    let mut m = padrao::base(w, h); m["props"]["titulo"] = json!("");
    for s in &sl {
        let cont = pos.get(&s.r).and_then(|p| em(&doc, *p)); let mut cx = vec![]; if let Some(c) = &cont { for g in c.filhos().iter().filter(|x| x.tp == 0x040C) { for q in g.filhos().iter().filter(|x| x.tp == 0xF002) { formas(q, &|x, y| (pt(x), pt(y)), true, 0, &mut cx) } } }
        let mut tx = textos(&s.tx); let mut titulo = String::new(); let mut corpo: Vec<String> = vec![]; let mut soltos = vec![]; for k in cx.iter_mut() { for (tp, t) in std::mem::take(&mut k.txt) { if t.trim().is_empty() { continue } if k.ph || matches!(tp, 0 | 1 | 5 | 6 | 7 | 8) { tx.push((tp, t)) } else { soltos.push((k.x, k.y, k.w, k.h, t)) } } }
        for (tp, t) in tx { if t.trim().is_empty() { continue } if matches!(tp, 0 | 6) && titulo.is_empty() { titulo = t.replace('\n', " ") } else { corpo.push(t) } } let nota = acha_atomo(cont.as_ref(), 0x03EF).map(|a| u32_(a.d, 16)).filter(|i| *i != 0).and_then(|i| nt.iter().find(|x| x.id == i)).map(|x| { let mut v: Vec<String> = textos(&x.tx).into_iter().filter(|t| t.0 == 2).map(|t| t.1).collect(); if let Some(c) = pos.get(&x.r).and_then(|p| em(&doc, *p)) { let mut q = vec![]; for g in c.filhos().iter().filter(|x| x.tp == 0x040C) { formas(g, &|x, y| (x, y), true, 0, &mut q) } v.extend(q.into_iter().flat_map(|k| k.txt).filter(|t| t.0 == 2).map(|t| t.1)) } v.join("\n") }).unwrap_or_default();
        let mut objs = vec![]; for (x, y, w, h, t) in soltos { objs.push(json!({"tipo":"texto","x":x,"y":y,"w":w.max(20.),"h":h.max(14.),"texto":{"ps":t.split('\n').map(|l| json!({"rs":[{"t":l}]})).collect::<Vec<_>>()}})) } for k in cx.iter().filter(|k| k.pib > 0) { if let Some(Some(u)) = bse.get(k.pib - 1) { objs.push(json!({"tipo":"imagem","x":k.x,"y":k.y,"w":k.w.max(4.),"h":k.h.max(4.),"src":u})) } }
        let primeiro = lista(&m["slides"]).is_empty() && corpo.len() <= 1 && corpo.first().is_none_or(|c| c.lines().count() <= 3); let ly = if titulo.is_empty() && corpo.is_empty() { "l7" } else if primeiro { "l1" } else if corpo.is_empty() { "l6" } else { "l2" }; let id = cria_slide(&mut m, &json!({"layout":ly,"preenche":[titulo, corpo.join("\n")],"notas":nota,"objs":objs}), None).or_else(|_| cria_slide(&mut m, &json!({"layout":ly,"preenche":[titulo, corpo.join("\n")],"notas":nota}), None))?; let oculto = acha_atomo(cont.as_ref(), 0x03F9).is_some_and(|a| u16_(a.d, 10) & 4 != 0); if oculto { if let Some(x) = m["slides"].as_array_mut().and_then(|v| v.iter_mut().find(|x| x["id"] == id.as_str())) { x["oculto"] = json!(true) } }
    }
    debug_assert!(n(&m, "w").is_some()); Ok(m)
}
fn acha_atomo<'a>(c: Option<&Reg<'a>>, tp: usize) -> Option<Reg<'a>> { c?.filhos().into_iter().find(|x| x.tp == tp) }
#[cfg(test)]
mod testes {
    use super::*; use std::io::Write;
    fn r(vi: u16, tp: u16, d: Vec<u8>) -> Vec<u8> { let mut o = vi.to_le_bytes().to_vec(); o.extend(tp.to_le_bytes()); o.extend((d.len() as u32).to_le_bytes()); o.extend(d); o }
    fn u(v: &[u32]) -> Vec<u8> { v.iter().flat_map(|x| x.to_le_bytes()).collect() }
    fn t16(s: &str) -> Vec<u8> { s.encode_utf16().flat_map(|x| x.to_le_bytes()).collect() }
    /// Um .ppt mínimo montado à mão, na forma do [MS-PPT]: dois slides, texto na lista, caixa solta e figura.
    #[test]
    fn ppt_minimo() {
        let png = crate::comum::de_b64("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==").unwrap(); let mut b = vec![0u8; 17]; b.extend(&png); let pics = r(0x6E00, 0xF01E, b); let mut fbse = vec![0u8; 36]; fbse[28..32].copy_from_slice(&0u32.to_le_bytes());
        let dg = r(0xF, 0x040B, r(0xF, 0xF000, r(0x1F, 0xF001, r(0x62, 0xF007, fbse)))); let anc = |t: i16, l: i16, di: i16, ba: i16| r(0, 0xF010, [t, l, di, ba].iter().flat_map(|x| x.to_le_bytes()).collect()); let sp = |v: Vec<Vec<u8>>| r(0xF, 0xF004, v.concat());
        let caixa = sp(vec![r(2, 0xF00A, u(&[2, 0])), anc(576, 576, 2880, 1152), r(0xF, 0xF00D, [r(0, 0x0F9F, u(&[4])), r(0, 0x0FA0, t16("Caixa çã"))].concat())]); let mut op = 0x4104u16.to_le_bytes().to_vec(); op.extend(1u32.to_le_bytes()); let fig = sp(vec![r(2, 0xF00A, u(&[3, 0])), r(0x13, 0xF00B, op), anc(1152, 0, 576, 1728)]); let pai = sp(vec![r(1, 0xF009, u(&[0, 0, 0, 0])), r(2, 0xF00A, u(&[1, 5]))]);
        let slide = |nota: u32, extra: Vec<u8>| r(0xF, 0x03EE, [r(2, 0x03EF, u(&[0, 0, 0, 0, nota, 0])), r(0xF, 0x040C, r(0xF, 0xF002, r(0xF, 0xF003, [pai.clone(), extra].concat())))].concat());
        let lista0 = [r(0, 0x03F3, u(&[2, 0, 0, 256, 0])), r(0, 0x0F9F, u(&[6])), r(0, 0x0FA8, b"Abertura".to_vec()), r(0, 0x03F3, u(&[3, 0, 0, 257, 0])), r(0, 0x0F9F, u(&[0])), r(0, 0x0FA8, b"Segundo".to_vec()), r(0, 0x0F9F, u(&[1])), r(0, 0x0FA0, t16("um\rdois\rtrês\rquatro"))].concat();
        let dc = r(0xF, 0x03E8, [r(1, 0x03E9, u(&[5760, 4320, 0, 0, 0, 0, 0, 0, 0, 0])), dg, r(0x0F, 0x0FF0, lista0)].concat());
        let (s1, s2) = (slide(0, vec![]), slide(0, [caixa, fig].concat())); let mut d = vec![]; let mut p = vec![]; for x in [&dc, &s1, &s2] { p.push(d.len() as u32); d.extend(x.iter()) } let dir = d.len() as u32; d.extend(r(0, 0x1772, [u(&[3 << 20 | 1]), u(&p)].concat())); let ed = d.len() as u32; d.extend(r(0, 0x0FF5, u(&[256, 0, 0, dir, 1, 4, 0])));
        let mut c = cfb::CompoundFile::create(Cursor::new(vec![])).unwrap(); c.create_stream("/PowerPoint Document").unwrap().write_all(&d).unwrap(); c.create_stream("/Pictures").unwrap().write_all(&pics).unwrap(); let mut cu = r(0, 0x0FF6, [u(&[0x14, 0xE391_C05F, ed]), vec![0; 8]].concat()); cu.push(0); c.create_stream("/Current User").unwrap().write_all(&cu).unwrap(); let arq = c.into_inner().into_inner();
        let am = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/office/dados"); if std::fs::create_dir_all(&am).is_ok() { let _ = std::fs::write(am.join("antigo.ppt"), &arq); }
        let m = le(&arq).unwrap(); let sl = lista(&m["slides"]); assert_eq!(sl.len(), 2); assert_eq!(super::super::titulo_de(&sl[0]), "Abertura"); assert_eq!(super::super::titulo_de(&sl[1]), "Segundo"); assert_eq!(m["w"], 720.0); let s = sl[1].to_string(); for x in ["três", "Caixa çã"] { assert!(s.contains(x), "{x}: {s}") } let im = lista(&sl[1]["objs"]).iter().find(|o| o["tipo"] == "imagem").expect("figura"); assert_eq!((im["x"].as_f64(), im["y"].as_f64(), im["w"].as_f64(), im["h"].as_f64()), (Some(0.), Some(144.), Some(72.), Some(72.)));
    }
}
