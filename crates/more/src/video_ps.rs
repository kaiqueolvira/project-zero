//! Troca a embalagem de vídeos MPEG (.vob e .mpg) para TS, que o Windows abre. O conteúdo comprimido não muda.
use anyhow::{bail, Result};

const VID: u16 = 0x101;
const SOM: u16 = 0x102;
fn crc(d: &[u8]) -> [u8; 4] { let mut c = u32::MAX; for x in d { c ^= (*x as u32) << 24; for _ in 0..8 { c = if c >> 31 == 1 { c << 1 ^ 0x04c1_1db7 } else { c << 1 } } } c.to_be_bytes() }
#[derive(Default)] struct Ts { o: Vec<u8>, cc: std::collections::HashMap<u16, u8> }
impl Ts {
    fn conta(&mut self, pid: u16) -> u8 { let c = self.cc.entry(pid).or_insert(15); *c = (*c + 1) & 15; *c }
    fn tabela(&mut self, pid: u16, id: u8, corpo: &[u8]) { let mut d = vec![id, 0xb0, corpo.len() as u8 + 9, 0, 1, 0xc1, 0, 0]; d.extend(corpo); let k = crc(&d); d.extend(k); let c = self.conta(pid); let n = self.o.len() + 188; self.o.extend([0x47, 0x40 | (pid >> 8) as u8, pid as u8, 0x10 | c, 0]); self.o.extend(&d); self.o.resize(n, 255) }
    fn pes(&mut self, pid: u16, d: &[u8], pcr: Option<u64>) {
        let (mut p, mut ini) = (0, true);
        while p < d.len() {
            let mut af = match pcr { Some(t) if ini => { let h = (t / 2) as u32; let mut a = vec![7, 0x50]; a.extend(h.to_be_bytes()); a.extend([((t & 1) as u8) << 7 | 0x7e, 0]); a } _ => vec![] };
            let n = (184 - af.len()).min(d.len() - p); let falta = 184 - af.len() - n;
            if falta > 0 { if af.is_empty() { af = vec![255; falta]; af[0] = falta as u8 - 1; if falta > 1 { af[1] = 0 } } else { af[0] += falta as u8; af.resize(af.len() + falta, 255) } }
            let c = self.conta(pid); self.o.extend([0x47, if ini { 0x40 } else { 0 } | (pid >> 8) as u8, pid as u8, if af.is_empty() { 0x10 } else { 0x30 } | c]); self.o.extend(&af); self.o.extend(&d[p..p + n]); p += n; ini = false
        }
    }
}
fn hora(b: &[u8]) -> Option<u64> { let g = |i: usize| b.get(i).map(|v| *v as u64); Some((g(0)? >> 1 & 7) << 30 | g(1)? << 22 | (g(2)? >> 1) << 15 | g(3)? << 7 | g(4)? >> 1) }
fn grava_hora(pre: u8, t: u64) -> [u8; 5] { [pre << 4 | (t >> 29) as u8 & 14 | 1, (t >> 22) as u8, (t >> 14) as u8 | 1, (t >> 7) as u8, (t << 1) as u8 | 1] }
/// Um pacote: (pts, dts, conteúdo). Aceita o cabeçalho do MPEG-1 e o do MPEG-2.
fn pacote(p: &[u8]) -> Option<(Option<u64>, Option<u64>, &[u8])> {
    if p.first()? >> 6 == 2 { let f = *p.get(1)?; let h = 3 + *p.get(2)? as usize; return Some((if f & 0x80 != 0 { hora(p.get(3..)?) } else { None }, if f & 0xc0 == 0xc0 { hora(p.get(8..)?) } else { None }, p.get(h..)?)) }
    let mut i = p.iter().position(|v| *v != 255)?; if p[i] >> 6 == 1 { i += 2 }
    match p.get(i)? >> 4 { 2 => Some((hora(&p[i..]), None, p.get(i + 5..)?)), 3 => Some((hora(&p[i..]), hora(p.get(i + 5..)?), p.get(i + 10..)?)), _ => Some((None, None, p.get(i + 1..)?)) }
}
/// O arquivo é um fluxo de programa MPEG?
pub fn eh_ps(b: &[u8]) -> bool { b.starts_with(&[0, 0, 1, 0xba]) }
/// Devolve o vídeo em TS e se ficou algum som de fora (o PCM de alguns DVDs não tem lugar no TS).
pub fn em_ts(b: &[u8]) -> Result<(Vec<u8>, bool)> {
    let (mut l, mut i, mut fora) = (vec![], 0, false);
    while i + 6 < b.len() {
        if b[i..i + 3] != [0, 0, 1] { i += 1; continue }
        let c = b[i + 3];
        if c == 0xba { i += if b[i + 4] >> 6 == 1 { 14 + (*b.get(i + 13).unwrap_or(&0) & 7) as usize } else { 12 }; continue }
        if c < 0xbb { i += if c == 0xb9 { 4 } else { 1 }; continue }
        let n = u16::from_be_bytes([b[i + 4], b[i + 5]]) as usize; let f = (i + 6 + n).min(b.len()); let p = &b[i + 6..f]; i = f;
        let (som, tipo) = match c { 0xe0..=0xef => (false, 2), 0xc0..=0xdf => (true, 4), 0xbd => (true, 0x81), _ => continue };
        let Some((pts, dts, mut d)) = pacote(p) else { continue };
        if c == 0xbd { match d.first() { Some(0x80..=0x87) => d = d.get(4..).unwrap_or(&[]), Some(_) => { fora = true; continue } None => continue } }
        l.push((som, c, tipo, pts, dts, d));
    }
    let Some(v) = l.iter().find(|x| !x.0).map(|x| x.1) else { bail!("não achei vídeo neste arquivo MPEG; DVD protegido contra cópia não abre") };
    let s = l.iter().find(|x| x.0).map(|x| (x.1, x.2)); let mut t = Ts::default(); let mut k = 0;
    let mut mapa = vec![0xe1, 1, 0xf0, 0, 2, 0xe1, 1, 0xf0, 0]; match s { Some((_, 0x81)) => mapa.extend([0x81, 0xe1, 2, 0xf0, 6, 5, 4, b'A', b'C', b'-', b'3']), Some((_, x)) => mapa.extend([x, 0xe1, 2, 0xf0, 0]), None => {} }
    for (som, c, _, pts, dts, d) in l {
        if d.is_empty() || (if som { s.map(|x| x.0) != Some(c) } else { c != v }) { continue }
        if k % 40 == 0 { t.tabela(0, 0, &[0, 1, 0xe1, 0]); t.tabela(0x100, 2, &mapa) } k += 1;
        let h = match (pts, dts) { (Some(p), Some(q)) => { let mut h = grava_hora(3, p).to_vec(); h.extend(grava_hora(1, q)); h } (Some(p), None) => grava_hora(2, p).to_vec(), _ => vec![] };
        let n = d.len() + h.len() + 3; let n = if som && n < 65536 { n as u16 } else { 0 };
        let mut q = vec![0, 0, 1, if !som { 0xe0 } else if c == 0xbd { 0xbd } else { 0xc0 }, (n >> 8) as u8, n as u8, 0x80, match h.len() { 0 => 0, 5 => 0x80, _ => 0xc0 }, h.len() as u8]; q.extend(&h); q.extend(d);
        t.pes(if som { SOM } else { VID }, &q, if som { None } else { dts.or(pts).map(|x| x.saturating_sub(18000)) })
    }
    Ok((t.o, fora))
}

#[cfg(test)] mod testes {
    use super::*;
    #[test] fn hora_vai_e_volta() { for t in [0, 90_000, 0x1_ffff_ffff, 123_456_789] { assert_eq!(hora(&grava_hora(2, t)), Some(t)) } }
    #[test] fn troca_a_embalagem() { let mut b = vec![0, 0, 1, 0xba, 0x44, 0, 4, 0, 4, 1, 1, 0x89, 0xc3, 0xf8]; for (c, x) in [(0xe0u8, 7u8), (0xc0, 9)] { let mut p = vec![0x81, 0x80, 5]; p.extend(grava_hora(2, 90_000)); p.extend(vec![x; 400]); b.extend([0, 0, 1, c, (p.len() >> 8) as u8, p.len() as u8]); b.extend(p) } b.extend([0, 0, 1, 0xb9]); let (t, fora) = em_ts(&b).unwrap(); assert!(!fora && t.len() % 188 == 0 && t.chunks(188).all(|p| p[0] == 0x47)); assert_eq!((t.iter().filter(|v| **v == 7).count() >= 400, t.iter().filter(|v| **v == 9).count() >= 400), (true, true)); assert!(em_ts(&[0, 0, 1, 0xba, 0x44, 0, 4, 0, 4, 1, 1, 0x89, 0xc3, 0xf8]).is_err()) }
}
