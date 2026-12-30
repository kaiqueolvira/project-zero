//! Tirar o fundo pela cor (sem IA): acha a cor mais comum na borda da imagem e apaga o que se
//! parece com ela, a partir das bordas ou na imagem toda.

use crate::img::{NADA, diferenca};
use crate::{Img, Px};

/// Quase invisível: conta como fundo já tirado.
const FURO: u8 = 8;

/// Cor mais comum na borda; `None` se a borda toda já é transparente.
pub fn cor_da_borda(i: &Img) -> Option<Px> {
    let mut soma = std::collections::HashMap::<[u8; 3], (u32, [u32; 3])>::new();
    let mut conta = |p: Px| {
        if p[3] >= FURO {
            let s = soma.entry([p[0] >> 4, p[1] >> 4, p[2] >> 4]).or_default();
            s.0 += 1;
            (0..3).for_each(|c| s.1[c] += p[c] as u32);
        }
    };
    for x in 0..i.w {
        conta(i.em(x, 0));
        conta(i.em(x, i.h - 1));
    }
    for y in 0..i.h {
        conta(i.em(0, y));
        conta(i.em(i.w - 1, y));
    }
    // O desempate pela cor deixa o resultado sempre igual.
    let (n, s) = soma.into_iter().max_by_key(|(k, v)| (v.0, *k))?.1;
    Some([(s[0] / n) as u8, (s[1] / n) as u8, (s[2] / n) as u8, 255])
}

/// Apaga o fundo. `tol` de 0 a 100 %; `ligada`: só o que se liga à borda; `suave`: contorno
/// com transparência parcial, sem a sobra da cor do fundo. Devolve quantos pixels saíram.
pub fn remove(i: &mut Img, tol: i32, ligada: bool, suave: bool) -> usize {
    let Some(cor) = cor_da_borda(i) else { return 0 };
    let lim = (tol.clamp(0, 100) * 255 / 100) as u8;
    let (w, h) = (i.w, i.h);
    let mut fora = vec![false; i.px.len()];
    let serve = |p: Px| p[3] < FURO || diferenca([p[0], p[1], p[2], 255], cor) <= lim;
    if ligada {
        let mut pilha: Vec<(i32, i32)> = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)])).collect();
        while let Some((x, y)) = pilha.pop() {
            let k = i.i(x, y);
            if fora[k] || !serve(i.px[k]) {
                continue;
            }
            fora[k] = true;
            for (x, y) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if x >= 0 && y >= 0 && x < w && y < h && !fora[i.i(x, y)] {
                    pilha.push((x, y));
                }
            }
        }
    } else {
        fora.iter_mut().zip(&i.px).for_each(|(f, p)| *f = serve(*p));
    }
    if suave {
        let faixa = lim.max(32) as f32;
        for y in 0..h {
            for x in 0..w {
                let k = i.i(x, y);
                let toca = |dx: i32, dy: i32| {
                    let (x, y) = (x + dx, y + dy);
                    x >= 0 && y >= 0 && x < w && y < h && fora[(y as usize) * w as usize + x as usize]
                };
                if fora[k] || !(toca(-1, 0) || toca(1, 0) || toca(0, -1) || toca(0, 1)) {
                    continue;
                }
                let p = i.px[k];
                // Quanto do pixel é da figura; o resto é a cor do fundo misturada.
                let t = (diferenca([p[0], p[1], p[2], 255], cor).saturating_sub(lim) as f32 / faixa).clamp(0.1, 1.);
                let c = |n: usize| ((p[n] as f32 - cor[n] as f32 * (1. - t)) / t).round().clamp(0., 255.) as u8;
                i.px[k] = [c(0), c(1), c(2), (p[3] as f32 * t).round() as u8];
            }
        }
    }
    let mut n = 0;
    for (p, _) in i.px.iter_mut().zip(&fora).filter(|(_, f)| **f) {
        n += (p[3] != 0) as usize;
        *p = NADA;
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ret;

    /// Fundo azul-claro, anel vermelho e miolo da cor do fundo.
    fn anel() -> Img {
        let mut i = Img::nova(40, 40, [200, 220, 255, 255]);
        i.preenche(Ret::novo(10, 10, 20, 20), [220, 20, 20, 255]);
        i.preenche(Ret::novo(15, 15, 10, 10), [200, 220, 255, 255]);
        i
    }

    #[test]
    fn so_o_que_liga_na_borda() {
        let mut i = anel();
        assert_eq!(cor_da_borda(&i), Some([200, 220, 255, 255]));
        assert_eq!(remove(&mut i, 5, true, false), 40 * 40 - 20 * 20);
        assert_eq!((i.em(0, 0), i.em(12, 12), i.em(20, 20)), (NADA, [220, 20, 20, 255], [200, 220, 255, 255]));
        let mut i = anel();
        remove(&mut i, 5, false, false);
        assert_eq!((i.em(20, 20), i.em(12, 12)), (NADA, [220, 20, 20, 255]));
    }

    #[test]
    fn tolerancia_e_contorno_suave() {
        let mut i = Img::nova(30, 1, [255, 255, 255, 255]);
        i.preenche(Ret::novo(15, 0, 15, 1), [0, 0, 0, 255]);
        i.poe(14, 0, [128, 128, 128, 255]);
        i.poe(29, 0, [255, 255, 255, 255]);
        let mut j = i.clone();
        remove(&mut j, 10, true, false);
        assert_eq!(j.em(14, 0), [128, 128, 128, 255]);
        // Pouco parecido com o fundo: fica parcial e mais escuro que antes.
        i.poe(14, 0, [220, 220, 220, 255]);
        remove(&mut i, 10, true, true);
        let p = i.em(14, 0);
        assert!(p[3] > 0 && p[3] < 128 && p[0] < 220, "{p:?}");
        assert_eq!(i.em(20, 0), [0, 0, 0, 255]);
    }

    #[test]
    fn borda_transparente_nao_tira_nada() {
        let mut i = Img::nova(10, 10, NADA);
        i.preenche(Ret::novo(3, 3, 4, 4), [1, 2, 3, 255]);
        assert_eq!(remove(&mut i, 50, true, true), 0);
        assert_eq!(i.em(4, 4), [1, 2, 3, 255]);
    }
}
