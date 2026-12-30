//! Preenchimento com tolerância (por trechos de linha).

use crate::img::{diferenca, sobre};
use crate::{Img, Px, Ret};

/// Pinta a área ligada a (x, y) cuja cor difere no máximo `tol` da cor clicada.
/// Com `opac` < 255 a cor é misturada por cima. Devolve a área tocada.
pub fn preenche(img: &mut Img, x: i32, y: i32, cor: Px, tol: u8, opac: u8) -> Ret {
    if !img.ret().contem(x, y) || opac == 0 {
        return Ret::VAZIO;
    }
    let alvo = img.em(x, y);
    let (w, h) = (img.w, img.h);
    let mut visto = vec![false; img.px.len()];
    let mut pilha = vec![(x, y)];
    let mut area = Ret::VAZIO;
    while let Some((sx, sy)) = pilha.pop() {
        let base = sy as usize * w as usize;
        let serve = |visto: &[bool], px: &[Px], x: i32| {
            let i = base + x as usize;
            !visto[i] && diferenca(px[i], alvo) <= tol
        };
        if !serve(&visto, &img.px, sx) {
            continue;
        }
        let (mut a, mut b) = (sx, sx + 1);
        while a > 0 && serve(&visto, &img.px, a - 1) {
            a -= 1;
        }
        while b < w && serve(&visto, &img.px, b) {
            b += 1;
        }
        visto[base + a as usize..base + b as usize].fill(true);
        for p in img.linha_mut(sy, a, b) {
            *p = sobre(*p, cor, opac);
        }
        area = area.une(Ret { x0: a, y0: sy, x1: b, y1: sy + 1 });
        for ny in [sy - 1, sy + 1] {
            if ny < 0 || ny >= h {
                continue;
            }
            let nb = ny as usize * w as usize;
            let mut dentro = false;
            for nx in a..b {
                let i = nb + nx as usize;
                let ok = !visto[i] && diferenca(img.px[i], alvo) <= tol;
                if ok && !dentro {
                    pilha.push((nx, ny));
                }
                dentro = ok;
            }
        }
    }
    area
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::img::{BRANCO, PRETO};

    #[test]
    fn para_na_borda() {
        let mut i = Img::nova(20, 20, BRANCO);
        for k in 5..15 {
            for (x, y) in [(k, 5), (k, 14), (5, k), (14, k)] {
                i.poe(x, y, PRETO);
            }
        }
        let v = [255, 0, 0, 255];
        let r = preenche(&mut i, 10, 10, v, 0, 255);
        assert_eq!(r, Ret::novo(6, 6, 8, 8));
        assert_eq!(i.em(6, 6), v);
        assert_eq!(i.em(5, 5), PRETO);
        assert_eq!(i.em(0, 0), BRANCO);
        // a mesma cor de novo não entra em laço
        preenche(&mut i, 10, 10, v, 0, 255);
        // cor com alfa parcial também termina e pinta cada pixel uma vez só
        preenche(&mut i, 10, 10, PRETO, 0, 128);
        assert!((i.em(8, 8)[0] as i32 - 127).abs() <= 1);
    }

    #[test]
    fn tolerancia() {
        let mut i = Img::nova(10, 1, BRANCO);
        for x in 0..10 {
            i.poe(x, 0, [255 - x as u8 * 10, 255, 255, 255]);
        }
        let mut j = i.clone();
        assert_eq!(preenche(&mut i, 0, 0, PRETO, 0, 255).w(), 1);
        assert_eq!(preenche(&mut j, 0, 0, PRETO, 45, 255).w(), 5);
        assert!(preenche(&mut j, -1, 0, PRETO, 0, 255).vazio());
    }

    #[test]
    fn labirinto() {
        // Caminho em zigue-zague: só chega ao fim quem segue todos os trechos.
        let mut i = Img::nova(21, 21, BRANCO);
        for y in (1..21).step_by(2) {
            for x in 0..21 {
                i.poe(x, y, PRETO);
            }
            i.poe(if y % 4 == 1 { 20 } else { 0 }, y, BRANCO);
        }
        preenche(&mut i, 0, 0, [0, 0, 255, 255], 0, 255);
        assert!(i.px.iter().all(|p| *p != BRANCO));
    }
}
