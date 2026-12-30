//! Filtros dos streams. Um dado estragado devolve o que deu para ler até ali.

use super::obj::{Obj, branco, hexa};
use std::io::Read;

/// Tamanho máximo de um stream aberto.
pub const LIMITE: usize = 128 << 20;

/// Parâmetros de `DecodeParms` que interessam.
#[derive(Clone, Copy, Debug)]
pub struct Params {
    pub predictor: i64,
    pub cores: i64,
    pub bits: i64,
    pub colunas: i64,
    pub cedo: i64,
}
impl Default for Params {
    fn default() -> Self {
        Params { predictor: 1, cores: 1, bits: 8, colunas: 1, cedo: 1 }
    }
}
impl Params {
    pub fn de(f: impl Fn(&[u8]) -> Obj) -> Params {
        let d = Params::default();
        let n = |k: &[u8], v: i64| f(k).int().unwrap_or(v);
        Params { predictor: n(b"Predictor", d.predictor), cores: n(b"Colors", 1), bits: n(b"BitsPerComponent", 8), colunas: n(b"Columns", 1), cedo: n(b"EarlyChange", 1) }
    }
}

/// `None` = filtro de imagem ou desconhecido: não é texto.
pub fn aplica(nome: &[u8], b: Vec<u8>, p: &Params) -> Option<Vec<u8>> {
    Some(match nome {
        b"FlateDecode" | b"Fl" => preditor(flate(&b), p)?,
        b"LZWDecode" | b"LZW" => preditor(lzw(&b, p.cedo != 0), p)?,
        b"ASCII85Decode" | b"A85" => a85(&b),
        b"ASCIIHexDecode" | b"AHx" => ahx(&b),
        b"RunLengthDecode" | b"RL" => rl(&b),
        b"Crypt" => b,
        _ => return None,
    })
}

fn le_ate(mut r: impl Read) -> Vec<u8> {
    let mut v = vec![];
    let mut t = [0u8; 16 << 10];
    while v.len() < LIMITE {
        match r.read(&mut t) {
            Ok(0) | Err(_) => break,
            Ok(n) => v.extend(t.iter().take(n)),
        }
    }
    v
}

fn flate(b: &[u8]) -> Vec<u8> {
    let v = le_ate(flate2::read::ZlibDecoder::new(b));
    if !v.is_empty() || b.len() < 3 {
        return v;
    }
    // Cabeçalho do zlib estragado ou ausente: tenta o miolo.
    let v = le_ate(flate2::read::DeflateDecoder::new(b.get(2..).unwrap_or(&[])));
    if v.is_empty() { le_ate(flate2::read::DeflateDecoder::new(b)) } else { v }
}

fn lzw(mut b: &[u8], cedo: bool) -> Vec<u8> {
    use weezl::{BitOrder, LzwStatus, decode::Decoder};
    let mut d = if cedo { Decoder::with_tiff_size_switch(BitOrder::Msb, 8) } else { Decoder::new(BitOrder::Msb, 8) };
    let mut v = vec![];
    let mut t = [0u8; 16 << 10];
    while v.len() < LIMITE {
        let r = d.decode_bytes(b, &mut t);
        v.extend(t.iter().take(r.consumed_out));
        b = b.get(r.consumed_in..).unwrap_or(&[]);
        match r.status {
            Ok(LzwStatus::Ok) if r.consumed_in > 0 || r.consumed_out > 0 => {}
            _ => break,
        }
    }
    v
}

fn a85(b: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(b.len() / 5 * 4);
    let (mut g, mut n) = (0u32, 0usize);
    let b = b.strip_prefix(b"<~").unwrap_or(b);
    for &c in b {
        match c {
            b'~' => break,
            b'z' if n == 0 => v.extend([0; 4]),
            b'!'..=b'u' => {
                g = g.wrapping_mul(85).wrapping_add((c - b'!') as u32);
                n += 1;
                if n == 5 {
                    v.extend(g.to_be_bytes());
                    (g, n) = (0, 0);
                }
            }
            _ => {}
        }
    }
    if n > 1 {
        for _ in n..5 {
            g = g.wrapping_mul(85).wrapping_add(84);
        }
        v.extend(g.to_be_bytes().iter().take(n - 1));
    }
    v
}

fn ahx(b: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(b.len() / 2);
    let mut alto = None;
    for &c in b {
        if c == b'>' {
            break;
        }
        if branco(c) {
            continue;
        }
        let Some(d) = hexa(c) else { continue };
        alto = match alto {
            None => Some(d),
            Some(a) => {
                v.push(a * 16 + d);
                None
            }
        };
    }
    if let Some(a) = alto {
        v.push(a * 16);
    }
    v
}

fn rl(b: &[u8]) -> Vec<u8> {
    let mut v = vec![];
    let mut i = 0;
    while let Some(&n) = b.get(i) {
        if n == 128 || v.len() >= LIMITE {
            break;
        }
        if n < 128 {
            let f = i + 2 + n as usize;
            v.extend(b.get(i + 1..f.min(b.len())).unwrap_or(&[]));
            i = f;
        } else {
            let Some(&c) = b.get(i + 1) else { break };
            v.resize(v.len() + 257 - n as usize, c);
            i += 2;
        }
    }
    v
}

fn preditor(mut b: Vec<u8>, p: &Params) -> Option<Vec<u8>> {
    if p.predictor <= 1 {
        return Some(b);
    }
    if !(1..=64).contains(&p.cores) || !matches!(p.bits, 1 | 2 | 4 | 8 | 16) || !(1..=1 << 24).contains(&p.colunas) {
        return None;
    }
    let bits = (p.cores * p.bits) as usize;
    // Uma linha maior que o dado inteiro não pede memória à toa.
    let linha = (bits * p.colunas as usize).div_ceil(8).min(b.len().max(1));
    let bpp = bits.div_ceil(8);
    if p.predictor == 2 {
        // TIFF: só o caso de 8 bits aparece de verdade em dados que não são imagem.
        if p.bits == 8 {
            for l in b.chunks_mut(linha) {
                for i in bpp..l.len() {
                    l[i] = l[i].wrapping_add(l[i - bpp]);
                }
            }
        }
        return Some(b);
    }
    let mut v = Vec::with_capacity(b.len());
    let mut antes = vec![0u8; linha];
    for l in b.chunks_mut(linha + 1) {
        let Some((tipo, l)) = l.split_first_mut() else { break };
        for i in 0..l.len() {
            let a = if i >= bpp { l[i - bpp] } else { 0 };
            let c = if i >= bpp { antes[i - bpp] } else { 0 };
            let u = antes[i];
            let soma = match *tipo {
                1 => a,
                2 => u,
                3 => ((a as u16 + u as u16) / 2) as u8,
                4 => {
                    let (x, y, z) = (a as i32, u as i32, c as i32);
                    let e = x + y - z;
                    let (da, db, dc) = ((e - x).abs(), (e - y).abs(), (e - z).abs());
                    if da <= db && da <= dc {
                        a
                    } else if db <= dc {
                        u
                    } else {
                        c
                    }
                }
                _ => 0,
            };
            l[i] = l[i].wrapping_add(soma);
        }
        v.extend_from_slice(l);
        antes[..l.len()].copy_from_slice(l);
    }
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn f(n: &str, b: &[u8]) -> Vec<u8> {
        aplica(n.as_bytes(), b.to_vec(), &Params::default()).unwrap()
    }

    #[test]
    fn simples() {
        assert_eq!(f("ASCIIHexDecode", b"48 65 6c 6C 6f7>resto"), b"Hellop");
        assert_eq!(f("ASCII85Decode", b"<~87cURD]i,\"Ebo80~>"), b"Hello World!");
        assert_eq!(f("ASCII85Decode", b"z87~>"), b"\0\0\0\0H");
        assert_eq!(f("RunLengthDecode", &[2, b'a', b'b', b'c', 254, b'x', 128, 9]), b"abcxxx");
        assert_eq!(f("RunLengthDecode", &[200]), b"");
        assert!(aplica(b"DCTDecode", vec![], &Params::default()).is_none());
    }

    #[test]
    fn flate_inteiro_e_cortado() {
        let t: Vec<u8> = (0..20_000u32).flat_map(|i| (i % 251).to_string().into_bytes()).collect();
        let mut e = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::default());
        e.write_all(&t).unwrap();
        let z = e.finish().unwrap();
        assert_eq!(f("FlateDecode", &z), t);
        let m = f("Fl", &z[..z.len() / 2]);
        assert!(!m.is_empty() && t.starts_with(&m));
        assert_eq!(f("Fl", &z[2..]), t);
    }

    #[test]
    fn lzw_da_norma() {
        // Exemplo da especificação do PDF (7.4.4.2).
        assert_eq!(f("LZWDecode", &[0x80, 0x0B, 0x60, 0x50, 0x22, 0x0C, 0x0C, 0x85, 0x01]), [45, 45, 45, 45, 45, 65, 45, 45, 45, 66]);
        let t: Vec<u8> = (0..50_000u32).map(|i| (i * i % 97) as u8).collect();
        let z = weezl::encode::Encoder::with_tiff_size_switch(weezl::BitOrder::Msb, 8).encode(&t).unwrap();
        assert_eq!(f("LZW", &z), t);
    }

    #[test]
    fn preditores() {
        let p = Params { predictor: 12, colunas: 3, ..Default::default() };
        assert_eq!(preditor(vec![2, 1, 2, 3, 2, 1, 1, 1, 1, 5, 1, 1], &p).unwrap(), [1, 2, 3, 2, 3, 4, 5, 6, 7]);
        assert_eq!(preditor(vec![4, 1, 1, 1, 3, 2, 2, 2], &p).unwrap(), [1, 2, 3, 2, 4, 5]);
        let t = Params { predictor: 2, colunas: 3, ..Default::default() };
        assert_eq!(preditor(vec![1, 1, 1, 5, 1, 1], &t).unwrap(), [1, 2, 3, 5, 6, 7]);
        assert!(preditor(vec![0; 9], &Params { predictor: 12, colunas: i64::MAX, ..Default::default() }).is_none());
        assert!(preditor(vec![0; 9], &Params { predictor: 12, cores: -1, ..Default::default() }).is_none());
    }
}
