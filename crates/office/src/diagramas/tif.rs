//! TIFF com a compressão escolhida, como no Visio: nenhuma, PackBits, LZW, Huffman modificado, fax grupo 3 e fax grupo 4 (os três de fax em preto e branco).
use image::RgbaImage;
pub const MODOS: [&str; 6] = ["nenhuma", "packbits", "lzw", "huffman", "fax3", "fax4"];
/// Códigos de corrida da recomendação T.4: 0 a 63 e depois 64, 128, ... 1728.
const BRANCO: &str = "00110101,000111,0111,1000,1011,1100,1110,1111,10011,10100,00111,01000,001000,000011,110100,110101,101010,101011,0100111,0001100,0001000,0010111,0000011,0000100,0101000,0101011,0010011,0100100,0011000,00000010,00000011,00011010,00011011,00010010,00010011,00010100,00010101,00010110,00010111,00101000,00101001,00101010,00101011,00101100,00101101,00000100,00000101,00001010,00001011,01010010,01010011,01010100,01010101,00100100,00100101,01011000,01011001,01011010,01011011,01001010,01001011,00110010,00110011,00110100,11011,10010,010111,0110111,00110110,00110111,01100100,01100101,01101000,01100111,011001100,011001101,011010010,011010011,011010100,011010101,011010110,011010111,011011000,011011001,011011010,011011011,010011000,010011001,010011010,011000,010011011";
const PRETO: &str = "0000110111,010,11,10,011,0011,0010,00011,000101,000100,0000100,0000101,0000111,00000100,00000111,000011000,0000010111,0000011000,0000001000,00001100111,00001101000,00001101100,00000110111,00000101000,00000010111,00000011000,000011001010,000011001011,000011001100,000011001101,000001101000,000001101001,000001101010,000001101011,000011010010,000011010011,000011010100,000011010101,000011010110,000011010111,000001101100,000001101101,000011011010,000011011011,000001010100,000001010101,000001010110,000001010111,000001100100,000001100101,000001010010,000001010011,000000100100,000000110111,000000111000,000000100111,000000101000,000001011000,000001011001,000000101011,000000101100,000001011010,000001100110,000001100111,0000001111,000011001000,000011001001,000001011011,000000110011,000000110100,000000110101,0000001101100,0000001101101,0000001001010,0000001001011,0000001001100,0000001001101,0000001110010,0000001110011,0000001110100,0000001110101,0000001110110,0000001110111,0000001010010,0000001010011,0000001010100,0000001010101,0000001011010,0000001011011,0000001100100,0000001100101";
/// 1792 a 2560, iguais nas duas cores.
const LONGO: &str = "00000001000,00000001100,00000001101,000000010010,000000010011,000000010100,000000010101,000000010110,000000010111,000000011100,000000011101,000000011110,000000011111";
#[derive(Default)] struct Bits { o: Vec<u8>, a: u32, n: u32 }
impl Bits {
    fn poe(&mut self, v: u32, t: u32) { for i in (0..t).rev() { self.a = self.a << 1 | (v >> i & 1); self.n += 1; if self.n == 8 { self.o.push(self.a as u8); self.a = 0; self.n = 0 } } }
    fn cod(&mut self, t: &str) { for c in t.bytes() { self.poe((c - b'0') as u32, 1) } }
    fn fecha(&mut self) { while self.n > 0 { self.poe(0, 1) } }
}
struct Fax { cor: [Vec<&'static str>; 2], longo: Vec<&'static str> }
impl Fax {
    fn novo() -> Self { let v = |t: &'static str| t.split(',').collect::<Vec<_>>(); Fax { cor: [v(BRANCO), v(PRETO)], longo: v(LONGO) } }
    fn corrida(&self, b: &mut Bits, mut n: usize, preto: bool) { let t = &self.cor[preto as usize]; while n >= 2560 { b.cod(self.longo[12]); n -= 2560 } if n >= 1792 { b.cod(self.longo[(n - 1792) / 64]); n %= 64 } else if n >= 64 { b.cod(t[63 + n / 64]); n %= 64 } b.cod(t[n]) }
    fn linha(&self, b: &mut Bits, l: &[bool]) { let (mut i, mut c) = (0, false); while i < l.len() { let j = muda(l, i, c); self.corrida(b, j - i, c); i = j; c = !c } }
    /// Linha do grupo 4: só a diferença para a linha de cima.
    fn dif(&self, b: &mut Bits, l: &[bool], r: &[bool]) {
        let w = l.len(); let (mut a0, mut c, mut ini) = (0usize, false, true);
        while a0 < w || ini && w > 0 {
            let a1 = muda(l, a0, c); // próxima troca aqui
            // b1: primeira troca na linha de cima, à direita de a0, para a cor contrária à atual
            let mut b1 = if ini { 0 } else { a0 + 1 }; while b1 < w && !(r[b1] != c && (if b1 == 0 { false } else { r[b1 - 1] }) == c) { b1 += 1 } let b1 = b1.min(w); let b2 = muda(r, b1, !c);
            if b2 < a1 { b.cod("0001"); a0 = b2; ini = false; continue }
            match a1 as i64 - b1 as i64 { 0 => b.cod("1"), 1 => b.cod("011"), 2 => b.cod("000011"), 3 => b.cod("0000011"), -1 => b.cod("010"), -2 => b.cod("000010"), -3 => b.cod("0000010"), _ => { let a2 = muda(l, a1, !c); b.cod("001"); self.corrida(b, a1 - a0, c); self.corrida(b, a2 - a1, !c); a0 = a2; ini = false; continue } }
            a0 = a1; c = !c; ini = false
        }
    }
}
/// Posição, a partir de `i`, onde a cor deixa de ser `c`.
fn muda(l: &[bool], i: usize, c: bool) -> usize { l[i.min(l.len())..].iter().position(|x| *x != c).map_or(l.len(), |p| p + i) }
fn packbits(l: &[u8], o: &mut Vec<u8>) { let mut j = 0; while j < l.len() { let mut r = 1; while j + r < l.len() && r < 128 && l[j + r] == l[j] { r += 1 } if r > 2 { o.push((1 - r as i32) as i8 as u8); o.push(l[j]); j += r } else { let c = j; while j < l.len() && j - c < 128 && !(j + 2 < l.len() && l[j] == l[j + 1] && l[j] == l[j + 2]) { j += 1 } o.push((j - c - 1) as u8); o.extend(&l[c..j]) } } }
fn lzw(d: &[u8]) -> Vec<u8> {
    let mut b = Bits::default(); let mut m: std::collections::HashMap<(u32, u8), u32> = Default::default(); let (mut prox, mut t) = (258u32, 9u32); b.poe(256, 9); let mut at: Option<u32> = None;
    for &c in d { let Some(p) = at else { at = Some(c as u32); continue }; if let Some(q) = m.get(&(p, c)) { at = Some(*q); continue }
        b.poe(p, t); m.insert((p, c), prox); prox += 1; if prox == 4094 { b.poe(256, t); m.clear(); prox = 258; t = 9 } else if prox + 1 > 1 << t { t += 1 } at = Some(c as u32) }
    if let Some(p) = at { b.poe(p, t); prox += 1; if prox + 1 > 1 << t && t < 12 { t += 1 } } b.poe(257, t); b.fecha(); b.o
}
/// Uma ou várias páginas. `modo` desconhecido vale como PackBits.
pub fn grava(v: &[RgbaImage], dpi: f64, modo: &str) -> Vec<u8> {
    let mut o = b"II*\0\0\0\0\0".to_vec(); let mut lig = 4usize; let fax = matches!(modo, "huffman" | "fax3" | "fax4"); let cod = match modo { "nenhuma" => 1u32, "lzw" => 5, "huffman" => 2, "fax3" => 3, "fax4" => 4, _ => 32773 }; let f = Fax::novo();
    for (np, i) in v.iter().enumerate() {
        let i = crate::cena::vetor::opaca(i); let (w, h) = (i.width() as usize, i.height() as usize);
        // Faixas de 16 linhas nas cores; no fax a página é uma faixa só.
        let por = if fax { h.max(1) } else { 16 }; let mut tiras: Vec<(u32, u32)> = vec![];
        if fax { let ini = o.len(); let mut b = Bits::default(); let mut cima = vec![false; w];
            for l in i.as_raw().chunks(w * 3) { let l: Vec<bool> = l.chunks(3).map(|p| p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114 < 127_500).collect(); match modo { "fax4" => { f.dif(&mut b, &l, &cima); cima = l } "fax3" => { b.cod("000000000001"); f.linha(&mut b, &l) } _ => { f.linha(&mut b, &l); b.fecha() } } }
            if modo == "fax4" { b.cod("000000000001000000000001") } if modo == "fax3" { for _ in 0..6 { b.cod("000000000001") } } b.fecha(); o.extend(b.o); tiras.push((ini as u32, (o.len() - ini) as u32))
        } else { for g in i.as_raw().chunks(w * 3 * por) { let ini = o.len(); match modo { "nenhuma" => o.extend(g), "lzw" => o.extend(lzw(g)), _ => g.chunks(w * 3).for_each(|l| packbits(l, &mut o)) } tiras.push((ini as u32, (o.len() - ini) as u32)) } }
        if o.len() % 2 == 1 { o.push(0) }
        let po = |o: &mut Vec<u8>, v: &[u32]| { let p = o.len() as u32; v.iter().for_each(|x| o.extend(x.to_le_bytes())); p }; let nt = tiras.len() as u32; let bps = po(&mut o, &[8 | 8 << 16, 8]); let res = po(&mut o, &[(dpi * 100.).round() as u32, 100]);
        let (off, cnt) = if nt == 1 { tiras[0] } else { let (a, b): (Vec<u32>, Vec<u32>) = tiras.iter().copied().unzip(); (po(&mut o, &a), po(&mut o, &b)) }; let ifd = o.len() as u32; o[lig..lig + 4].copy_from_slice(&ifd.to_le_bytes());
        let mut e: Vec<(u16, u16, u32, u32)> = vec![(254, 4, 1, if v.len() > 1 { 2 } else { 0 }), (256, 4, 1, w as u32), (257, 4, 1, h as u32)]; e.push(if fax { (258, 3, 1, 1) } else { (258, 3, 3, bps) });
        e.extend([(259, 3, 1, cod), (262, 3, 1, if fax { 0 } else { 2 }), (273, 4, nt, off), (277, 3, 1, if fax { 1 } else { 3 }), (278, 4, 1, por as u32), (279, 4, nt, cnt), (282, 5, 1, res), (283, 5, 1, res)]); if modo == "fax3" { e.push((292, 4, 1, 0)) } if modo == "fax4" { e.push((293, 4, 1, 0)) } e.extend([(296, 3, 1, 2), (297, 3, 2, np as u32 | (v.len() as u32) << 16)]);
        o.extend((e.len() as u16).to_le_bytes()); for (a, b, c, d) in e { o.extend(a.to_le_bytes()); o.extend(b.to_le_bytes()); o.extend(c.to_le_bytes()); o.extend(d.to_le_bytes()) } lig = o.len(); o.extend([0; 4])
    }
    o
}
