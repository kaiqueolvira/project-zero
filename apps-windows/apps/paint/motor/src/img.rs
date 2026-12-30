//! Imagem RGBA de 8 bits (alfa direto, não multiplicado) e as contas de mistura.

use crate::{Ret, por_linha};

pub type Px = [u8; 4];
pub const NADA: Px = [0, 0, 0, 0];
pub const BRANCO: Px = [255, 255, 255, 255];
pub const PRETO: Px = [0, 0, 0, 255];

#[derive(Clone, PartialEq, Debug)]
pub struct Img {
    pub w: i32,
    pub h: i32,
    pub px: Vec<Px>,
}

/// a × b / 255, arredondado.
#[inline(always)]
pub fn mul(a: u32, b: u32) -> u32 {
    let t = a * b + 128;
    (t + (t >> 8)) >> 8
}

/// `cima` por cima de `baixo` (Porter-Duff "over" com alfa direto); `forca` multiplica o alfa.
#[inline(always)]
pub fn sobre(baixo: Px, cima: Px, forca: u8) -> Px {
    let sa = mul(cima[3] as u32, forca as u32);
    if sa == 0 {
        return baixo;
    }
    if sa == 255 {
        return [cima[0], cima[1], cima[2], 255];
    }
    let da = baixo[3] as u32;
    if da == 0 {
        return [cima[0], cima[1], cima[2], sa as u8];
    }
    let inv = 255 - sa;
    if da == 255 {
        let m = |s: u8, d: u8| {
            let t = s as u32 * sa + d as u32 * inv + 128;
            ((t + (t >> 8)) >> 8) as u8
        };
        return [m(cima[0], baixo[0]), m(cima[1], baixo[1]), m(cima[2], baixo[2]), 255];
    }
    let (ps, pd) = (sa * 255, da * inv);
    let soma = ps + pd; // alfa final × 255
    let m = |s: u8, d: u8| ((s as u32 * ps + d as u32 * pd + soma / 2) / soma) as u8;
    [m(cima[0], baixo[0]), m(cima[1], baixo[1]), m(cima[2], baixo[2]), ((soma + 127) / 255) as u8]
}

/// Tira `forca` do alfa (borracha).
#[inline(always)]
pub fn apaga(p: Px, forca: u8) -> Px {
    let a = mul(p[3] as u32, 255 - forca as u32) as u8;
    if a == 0 { NADA } else { [p[0], p[1], p[2], a] }
}

/// Mistura de `a` para `b` (inclusive o alfa), pesada pelo alfa de cada um.
#[inline(always)]
pub fn mistura(a: Px, b: Px, t: u8) -> Px {
    match t {
        0 => return a,
        255 => return b,
        _ => {}
    }
    let (t, u) = (t as u32, 255 - t as u32);
    let (pa, pb) = (a[3] as u32 * u, b[3] as u32 * t);
    let soma = pa + pb;
    if soma == 0 {
        return NADA;
    }
    let m = |x: u8, y: u8| ((x as u32 * pa + y as u32 * pb + soma / 2) / soma) as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2]), ((soma + 127) / 255) as u8]
}

/// Maior diferença entre canais, com a cor pesada pelo alfa (dois transparentes são iguais).
#[inline(always)]
pub fn diferenca(a: Px, b: Px) -> u8 {
    if a == b {
        return 0;
    }
    let p = |c: Px, i: usize| mul(c[i] as u32, c[3] as u32) as i32;
    let mut d = (a[3] as i32 - b[3] as i32).abs();
    for i in 0..3 {
        d = d.max((p(a, i) - p(b, i)).abs());
    }
    d as u8
}

impl Img {
    pub fn nova(w: i32, h: i32, cor: Px) -> Img {
        let (w, h) = (w.max(1), h.max(1));
        Img { w, h, px: vec![cor; w as usize * h as usize] }
    }
    pub fn de_bytes(w: i32, h: i32, b: &[u8]) -> Option<Img> {
        if w < 1 || h < 1 || b.len() != w as usize * h as usize * 4 {
            return None;
        }
        Some(Img { w, h, px: b.as_chunks::<4>().0.to_vec() })
    }
    pub fn bytes(&self) -> &[u8] {
        self.px.as_flattened()
    }
    pub fn ret(&self) -> Ret {
        Ret::novo(0, 0, self.w, self.h)
    }
    #[inline(always)]
    pub fn i(&self, x: i32, y: i32) -> usize {
        y as usize * self.w as usize + x as usize
    }
    #[inline(always)]
    pub fn em(&self, x: i32, y: i32) -> Px {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { NADA } else { self.px[self.i(x, y)] }
    }
    pub fn poe(&mut self, x: i32, y: i32, c: Px) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let i = self.i(x, y);
            self.px[i] = c;
        }
    }
    pub fn linha(&self, y: i32, x0: i32, x1: i32) -> &[Px] {
        &self.px[self.i(x0, y)..self.i(x0, y) + (x1 - x0) as usize]
    }
    pub fn linha_mut(&mut self, y: i32, x0: i32, x1: i32) -> &mut [Px] {
        let i = self.i(x0, y);
        &mut self.px[i..i + (x1 - x0) as usize]
    }
    /// Cópia de uma região; o que cai fora da imagem sai transparente.
    pub fn recorte(&self, r: Ret) -> Img {
        self.recorte_com(r, NADA)
    }
    pub fn recorte_com(&self, r: Ret, fora: Px) -> Img {
        let mut n = Img::nova(r.w(), r.h(), fora);
        let c = r.corta(self.ret());
        for y in c.y0..c.y1 {
            n.linha_mut(y - r.y0, c.x0 - r.x0, c.x1 - r.x0).copy_from_slice(self.linha(y, c.x0, c.x1));
        }
        n
    }
    /// Desenha `o` por cima, com o canto em (x, y). Devolve a área tocada.
    pub fn sobrepoe(&mut self, o: &Img, x: i32, y: i32, forca: u8) -> Ret {
        let c = Ret::novo(x, y, o.w, o.h).corta(self.ret());
        for ly in c.y0..c.y1 {
            let de = o.linha(ly - y, c.x0 - x, c.x1 - x);
            for (d, s) in self.linha_mut(ly, c.x0, c.x1).iter_mut().zip(de) {
                *d = sobre(*d, *s, forca);
            }
        }
        c
    }
    pub fn preenche(&mut self, r: Ret, cor: Px) {
        let c = r.corta(self.ret());
        for y in c.y0..c.y1 {
            self.linha_mut(y, c.x0, c.x1).fill(cor);
        }
    }
    pub fn tem_transparencia(&self) -> bool {
        self.px.iter().any(|p| p[3] != 255)
    }
    pub fn mapeia(&mut self, f: impl Fn(Px) -> Px + Sync) {
        let w = self.w as usize;
        por_linha(&mut self.px, w, |_, l| l.iter_mut().for_each(|p| *p = f(*p)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opaco_sobre_qualquer_coisa() {
        assert_eq!(sobre([1, 2, 3, 4], [9, 8, 7, 255], 255), [9, 8, 7, 255]);
        assert_eq!(sobre([1, 2, 3, 4], [9, 8, 7, 0], 255), [1, 2, 3, 4]);
        assert_eq!(sobre(NADA, [9, 8, 7, 100], 255), [9, 8, 7, 100]);
    }

    #[test]
    fn meio_a_meio() {
        // 50% de preto sobre branco opaco
        let p = sobre(BRANCO, PRETO, 128);
        assert!((p[0] as i32 - 127).abs() <= 1 && p[3] == 255, "{p:?}");
        // dois 50% dão 75% de alfa
        let p = sobre([255, 0, 0, 128], [0, 0, 255, 128], 255);
        assert!((p[3] as i32 - 192).abs() <= 1, "{p:?}");
        // peso do de cima = 0,5/0,75 = 2/3
        assert!((p[2] as i32 - 170).abs() <= 2 && (p[0] as i32 - 85).abs() <= 2, "{p:?}");
    }

    #[test]
    fn confere_com_a_conta_em_ponto_flutuante() {
        for da in [0u8, 1, 40, 128, 200, 254, 255] {
            for sa in [0u8, 1, 40, 128, 200, 254, 255] {
                let (b, c) = ([200, 30, 90, da], [10, 240, 120, sa]);
                let (fd, fs) = (da as f64 / 255., sa as f64 / 255.);
                let oa = fs + fd * (1. - fs);
                let p = sobre(b, c, 255);
                assert!((p[3] as f64 - oa * 255.).abs() <= 1.0);
                if oa > 0.05 {
                    for i in 0..3 {
                        let e = (c[i] as f64 * fs + b[i] as f64 * fd * (1. - fs)) / oa;
                        assert!((p[i] as f64 - e).abs() <= 1.5, "da={da} sa={sa} {p:?} {e}");
                    }
                }
            }
        }
    }

    #[test]
    fn diferenca_ignora_cor_do_transparente() {
        assert_eq!(diferenca([255, 0, 0, 0], [0, 255, 0, 0]), 0);
        assert_eq!(diferenca(BRANCO, PRETO), 255);
        assert_eq!(diferenca(BRANCO, NADA), 255);
    }

    #[test]
    fn recorte_e_colagem_fora_da_borda() {
        let mut a = Img::nova(4, 4, BRANCO);
        a.poe(3, 3, PRETO);
        let r = a.recorte(Ret::novo(2, 2, 4, 4));
        assert_eq!(r.em(1, 1), PRETO);
        assert_eq!(r.em(2, 2), NADA);
        let toque = a.sobrepoe(&Img::nova(3, 3, [255, 0, 0, 255]), -2, -2, 255);
        assert_eq!(toque, Ret::novo(0, 0, 1, 1));
        assert_eq!(a.em(0, 0), [255, 0, 0, 255]);
        assert_eq!(a.em(1, 1), BRANCO);
    }
}
