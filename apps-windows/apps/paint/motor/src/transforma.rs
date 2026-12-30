//! Girar, espelhar, redimensionar, inclinar e ajustes de cor da imagem inteira.

use crate::img::NADA;
use crate::{Img, Px, Ret, por_linha};

pub fn espelha_h(i: &Img) -> Img {
    let mut n = i.clone();
    por_linha(&mut n.px, i.w as usize, |_, l| l.reverse());
    n
}

pub fn espelha_v(i: &Img) -> Img {
    let mut n = Img::nova(i.w, i.h, NADA);
    por_linha(&mut n.px, i.w as usize, |y, l| l.copy_from_slice(i.linha(i.h - 1 - y as i32, 0, i.w)));
    n
}

/// 90° no sentido horário.
pub fn gira90(i: &Img) -> Img {
    let mut n = Img::nova(i.h, i.w, NADA);
    por_linha(&mut n.px, i.h as usize, |y, l| {
        for (x, p) in l.iter_mut().enumerate() {
            *p = i.px[i.i(y as i32, i.h - 1 - x as i32)];
        }
    });
    n
}

pub fn gira180(i: &Img) -> Img {
    let mut n = i.clone();
    n.px.reverse();
    n
}

pub fn gira270(i: &Img) -> Img {
    let mut n = Img::nova(i.h, i.w, NADA);
    por_linha(&mut n.px, i.h as usize, |y, l| {
        for (x, p) in l.iter_mut().enumerate() {
            *p = i.px[i.i(i.w - 1 - y as i32, x as i32)];
        }
    });
    n
}

/// Pesos do filtro triangular para levar `de` amostras a `para` amostras.
fn pesos(de: i32, para: i32) -> Vec<(usize, Vec<f32>)> {
    let esc = de as f32 / para as f32;
    let raio = esc.max(1.);
    (0..para)
        .map(|i| {
            let c = (i as f32 + 0.5) * esc;
            let a = ((c - raio).floor() as i32).max(0);
            let b = ((c + raio).ceil() as i32).min(de);
            let mut p: Vec<f32> = (a..b).map(|k| (1. - ((k as f32 + 0.5 - c) / raio).abs()).max(0.)).collect();
            let s: f32 = p.iter().sum();
            if s <= 0. {
                return ((c as i32).clamp(0, de - 1) as usize, vec![1.]);
            }
            p.iter_mut().for_each(|v| *v /= s);
            (a as usize, p)
        })
        .collect()
}

/// Redimensiona. `suave` usa filtro com antisserrilhado (média ao reduzir, linear ao ampliar);
/// sem ele, vizinho mais próximo (bom para pixel art).
pub fn redimensiona(i: &Img, w: i32, h: i32, suave: bool) -> Img {
    let (w, h) = (w.max(1), h.max(1));
    if (w, h) == (i.w, i.h) {
        return i.clone();
    }
    let mut n = Img::nova(w, h, NADA);
    if !suave {
        let xs: Vec<usize> = (0..w as i64).map(|x| ((2 * x + 1) * i.w as i64 / (2 * w as i64)) as usize).collect();
        por_linha(&mut n.px, w as usize, |y, l| {
            let sy = ((2 * y as i64 + 1) * i.h as i64 / (2 * h as i64)) as i32;
            let de = i.linha(sy, 0, i.w);
            for (p, sx) in l.iter_mut().zip(&xs) {
                *p = de[*sx];
            }
        });
        return n;
    }
    // Primeiro na horizontal (alfa multiplicado, em ponto flutuante), depois na vertical.
    let px = pesos(i.w, w);
    let py = pesos(i.h, h);
    let mut meio = vec![[0f32; 4]; w as usize * i.h as usize];
    por_linha(&mut meio, w as usize, |y, l| {
        let de = i.linha(y as i32, 0, i.w);
        for (o, (a, p)) in l.iter_mut().zip(&px) {
            for (s, k) in de[*a..].iter().zip(p) {
                let al = s[3] as f32 * k;
                o[0] += s[0] as f32 * al;
                o[1] += s[1] as f32 * al;
                o[2] += s[2] as f32 * al;
                o[3] += al;
            }
        }
    });
    por_linha(&mut n.px, w as usize, |y, l| {
        let (a, p) = &py[y];
        let mut ac = vec![[0f32; 4]; w as usize];
        for (j, k) in p.iter().enumerate() {
            let b = (a + j) * w as usize;
            for (o, s) in ac.iter_mut().zip(&meio[b..b + w as usize]) {
                for c in 0..4 {
                    o[c] += s[c] * k;
                }
            }
        }
        for (o, s) in l.iter_mut().zip(&ac) {
            *o = desmult(*s);
        }
    });
    n
}

fn desmult(s: [f32; 4]) -> Px {
    if s[3] < 0.5 {
        return NADA;
    }
    let c = |v: f32| (v / s[3]).round().clamp(0., 255.) as u8;
    [c(s[0]), c(s[1]), c(s[2]), s[3].round().min(255.) as u8]
}

/// Amostra bilinear; (x, y) em coordenadas de pixel (centro em .5). Fora é transparente.
pub fn amostra(i: &Img, x: f32, y: f32) -> Px {
    let (x, y) = (x - 0.5, y - 0.5);
    let (fx, fy) = (x.floor(), y.floor());
    let (ix, iy) = (fx as i32, fy as i32);
    let (tx, ty) = (x - fx, y - fy);
    let mut s = [0f32; 4];
    for (dx, dy, k) in [(0, 0, (1. - tx) * (1. - ty)), (1, 0, tx * (1. - ty)), (0, 1, (1. - tx) * ty), (1, 1, tx * ty)] {
        let p = i.em(ix + dx, iy + dy);
        let a = p[3] as f32 * k;
        s[0] += p[0] as f32 * a;
        s[1] += p[1] as f32 * a;
        s[2] += p[2] as f32 * a;
        s[3] += a;
    }
    desmult(s)
}

/// Aplica a matriz `m` (origem = m × destino, a partir dos centros das duas imagens).
fn afim(i: &Img, w: i32, h: i32, m: [f32; 4]) -> Img {
    let mut n = Img::nova(w, h, NADA);
    let (cx, cy) = (i.w as f32 / 2., i.h as f32 / 2.);
    por_linha(&mut n.px, w as usize, |y, l| {
        let dy = y as f32 + 0.5 - h as f32 / 2.;
        for (x, p) in l.iter_mut().enumerate() {
            let dx = x as f32 + 0.5 - w as f32 / 2.;
            let (sx, sy) = (cx + dx * m[0] + dy * m[1], cy + dx * m[2] + dy * m[3]);
            if sx > -1. && sy > -1. && sx < i.w as f32 + 1. && sy < i.h as f32 + 1. {
                *p = amostra(i, sx, sy);
            }
        }
    });
    n
}

/// Tamanho que a imagem ocupa depois de girada.
pub fn tamanho_girado(w: i32, h: i32, ang: f32) -> (i32, i32) {
    let (s, c) = (ang.sin().abs(), ang.cos().abs());
    let t = |v: f32| ((v - 0.01).ceil() as i32).max(1);
    (t(w as f32 * c + h as f32 * s), t(w as f32 * s + h as f32 * c))
}

/// Gira um ângulo qualquer (radianos, sentido horário); a imagem cresce para caber.
pub fn gira(i: &Img, ang: f32) -> Img {
    let (w, h) = tamanho_girado(i.w, i.h, ang);
    let (s, c) = ang.sin_cos();
    afim(i, w, h, [c, s, -s, c])
}

/// Inclina na horizontal e na vertical (graus, de -89 a 89), como no Paint.
pub fn tamanho_inclinado(w: i32, h: i32, gh: f32, gv: f32) -> (i64, i64) {
    let (th, tv) = (tan(gh), tan(gv));
    let w2 = w as f64 + (th.abs() as f64 * h as f64).round();
    let h2 = h as f64 + (tv.abs() as f64 * w2).round();
    (w2 as i64, h2 as i64)
}

fn tan(g: f32) -> f32 {
    g.clamp(-89., 89.).to_radians().tan()
}

pub fn inclina(i: &Img, gh: f32, gv: f32) -> Img {
    let (w2, h2) = tamanho_inclinado(i.w, i.h, gh, gv);
    let mut n = i.clone();
    if gh != 0. {
        n = afim(&n, w2 as i32, i.h, [1., tan(gh), 0., 1.]);
    }
    if gv != 0. {
        n = afim(&n, w2 as i32, h2 as i32, [1., 0., tan(gv), 1.]);
    }
    n
}

pub fn inverte_cores(i: &mut Img, r: Ret) {
    let c = r.corta(i.ret());
    for y in c.y0..c.y1 {
        for p in i.linha_mut(y, c.x0, c.x1) {
            *p = [255 - p[0], 255 - p[1], 255 - p[2], p[3]];
        }
    }
}

pub fn luz(p: Px) -> u32 {
    (p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114) / 1000
}

pub fn preto_e_branco(i: &mut Img) {
    i.mapeia(|p| {
        let v = if luz(p) >= 128 { 255 } else { 0 };
        [v, v, v, p[3]]
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::img::{BRANCO, PRETO};

    fn exemplo() -> Img {
        let mut i = Img::nova(7, 4, BRANCO);
        for (k, p) in i.px.iter_mut().enumerate() {
            *p = [k as u8 * 9, 255 - k as u8 * 5, k as u8, 255];
        }
        i
    }

    #[test]
    fn giros_fecham_a_volta() {
        let e = exemplo();
        let g = gira90(&e);
        assert_eq!((g.w, g.h), (4, 7));
        assert_eq!(g.em(3, 0), e.em(0, 0));
        assert_eq!(gira90(&gira90(&e)), gira180(&e));
        assert_eq!(gira90(&gira180(&e)), gira270(&e));
        assert_eq!(gira270(&g), e);
        assert_eq!(espelha_h(&espelha_h(&e)), e);
        assert_eq!(espelha_v(&espelha_v(&e)), e);
        assert_eq!(espelha_h(&espelha_v(&e)), gira180(&e));
    }

    #[test]
    fn redimensiona_uniforme_continua_uniforme() {
        let c = [10, 200, 90, 255];
        for (w, h) in [(3, 50), (100, 7), (1, 1), (33, 33)] {
            for s in [true, false] {
                assert!(redimensiona(&Img::nova(17, 23, c), w, h, s).px.iter().all(|p| *p == c));
            }
        }
    }

    #[test]
    fn reduzir_faz_media_e_transparente_nao_mancha() {
        let mut i = Img::nova(2, 2, BRANCO);
        i.poe(0, 0, PRETO);
        i.poe(1, 1, PRETO);
        let p = redimensiona(&i, 1, 1, true).em(0, 0);
        assert!((p[0] as i32 - 128).abs() <= 1, "{p:?}");
        // vermelho transparente ao lado de azul opaco: a mistura é azul, com menos alfa
        let mut i = Img::nova(2, 1, [255, 0, 0, 0]);
        i.poe(1, 0, [0, 0, 255, 255]);
        let p = redimensiona(&i, 1, 1, true).em(0, 0);
        assert_eq!(&p[..3], &[0, 0, 255]);
        assert!((p[3] as i32 - 128).abs() <= 1);
    }

    #[test]
    fn vizinho_mais_proximo_duplica() {
        let e = exemplo();
        let g = redimensiona(&e, 14, 8, false);
        for y in 0..8 {
            for x in 0..14 {
                assert_eq!(g.em(x, y), e.em(x / 2, y / 2));
            }
        }
        assert_eq!(redimensiona(&g, 7, 4, false), e);
    }

    #[test]
    fn giro_livre_bate_com_o_de_90() {
        let e = exemplo();
        assert_eq!(gira(&e, std::f32::consts::FRAC_PI_2), gira90(&e));
        let q = gira(&Img::nova(10, 10, PRETO), std::f32::consts::FRAC_PI_4);
        assert_eq!((q.w, q.h), (15, 15));
        assert_eq!(q.em(7, 7), PRETO);
        assert_eq!(q.em(0, 0), NADA);
    }

    #[test]
    fn inclinar_45_graus() {
        let q = inclina(&Img::nova(10, 10, PRETO), 45., 0.);
        assert_eq!((q.w, q.h), (20, 10));
        // embaixo fica à esquerda, em cima vai para a direita
        assert!(q.em(1, 9)[3] > 200 && q.em(1, 0)[3] == 0);
        assert!(q.em(18, 0)[3] > 200 && q.em(18, 9)[3] == 0);
    }

    #[test]
    fn cores() {
        let mut e = exemplo();
        let o = e.clone();
        let r = e.ret();
        inverte_cores(&mut e, r);
        inverte_cores(&mut e, r);
        assert_eq!(e, o);
        preto_e_branco(&mut e);
        assert!(e.px.iter().all(|p| *p == BRANCO || *p == PRETO));
    }
}
