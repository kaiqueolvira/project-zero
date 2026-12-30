//! Desenha na janela o pedaço visível da imagem, com zoom, grade e marcações (contorno
//! tracejado, alças, cursor de texto). Redesenha só a região pedida.

use crate::img::sobre;
use crate::{Img, Px, Ret, por_linha_area};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vista {
    /// Pixels da janela por pixel da imagem.
    pub zoom: f32,
    /// Posição da janela dentro da imagem ampliada (negativo centra imagem pequena).
    pub ox: i32,
    pub oy: i32,
    pub w: i32,
    pub h: i32,
}

pub const ZOOM_MIN: f32 = 0.10;
pub const ZOOM_MAX: f32 = 8.0;
/// Paradas do zoom, como no Paint.
pub const PASSOS: [f32; 16] = [0.10, 0.125, 0.25, 0.50, 0.75, 1., 1.5, 2., 2.5, 3., 4., 5., 6., 7., 7.5, 8.];

impl Vista {
    pub fn para_img(&self, x: f32, y: f32) -> (f32, f32) {
        ((x + self.ox as f32) / self.zoom, (y + self.oy as f32) / self.zoom)
    }
    pub fn para_tela(&self, p: (f32, f32)) -> (f32, f32) {
        (p.0 * self.zoom - self.ox as f32, p.1 * self.zoom - self.oy as f32)
    }
    /// Região da janela que cobre uma região da imagem.
    pub fn ret(&self, r: Ret) -> Ret {
        if r.vazio() {
            return r;
        }
        let a = self.para_tela((r.x0 as f32, r.y0 as f32));
        let b = self.para_tela((r.x1 as f32, r.y1 as f32));
        Ret::de_pontos([a, b], 1.).corta(Ret::novo(0, 0, self.w, self.h))
    }
    /// Limita a rolagem: a imagem pode sair até deixar `folga` de borda livre; menor que a
    /// janela, fica no centro.
    pub fn limita(&mut self, iw: i32, ih: i32, folga: i32) {
        let f = |o: i32, img: i32, v: i32| {
            let t = (img as f32 * self.zoom).round() as i32;
            if t + 2 * folga <= v { (t - v) / 2 } else { o.clamp(-folga, t + folga - v) }
        };
        (self.ox, self.oy) = (f(self.ox, iw, self.w), f(self.oy, ih, self.h));
    }
    /// Troca o zoom segurando o ponto (x, y) da janela no lugar.
    pub fn com_zoom(&self, z: f32, x: f32, y: f32) -> Vista {
        let z = z.clamp(ZOOM_MIN, ZOOM_MAX);
        let p = self.para_img(x, y);
        Vista { zoom: z, ox: (p.0 * z - x).round() as i32, oy: (p.1 * z - y).round() as i32, ..*self }
    }
    pub fn passo(zoom: f32, d: i32) -> f32 {
        if d > 0 {
            PASSOS.into_iter().find(|z| *z > zoom * 1.001).unwrap_or(ZOOM_MAX)
        } else {
            PASSOS.into_iter().rev().find(|z| *z < zoom * 0.999).unwrap_or(ZOOM_MIN)
        }
    }

    /// Redesenha a região `r` da janela em `saida` (w × h, alfa multiplicado). Fora da imagem
    /// fica transparente. `grade`: linhas entre os pixels, a partir de 400 %.
    pub fn desenha(&self, img: &Img, saida: &mut [Px], r: Ret, grade: bool) {
        let r = r.corta(Ret::novo(0, 0, self.w, self.h));
        if r.vazio() || saida.len() != self.w as usize * self.h as usize {
            return;
        }
        let w = self.w as usize;
        let grade = grade && self.zoom >= 4.;
        // Trecho da imagem [a, b) que cai em cada coluna/linha da janela.
        let faixa = |v: i32, o: i32, lim: i32| -> (i32, i32) {
            let a = ((v + o) as f32 / self.zoom + 1e-3).floor() as i32;
            let b = if self.zoom >= 1. { a + 1 } else { ((((v + 1 + o) as f32) / self.zoom) - 1e-3).ceil() as i32 };
            if a < 0 || a >= lim { (0, 0) } else { (a, b.clamp(a + 1, lim)) }
        };
        let xs: Vec<(i32, i32)> = (r.x0..r.x1).map(|x| faixa(x, self.ox, img.w)).collect();
        por_linha_area(&mut saida[r.y0 as usize * w..r.y1 as usize * w], w, r.area(), |dy, l| {
            let y = r.y0 + dy as i32;
            let (ya, yb) = faixa(y, self.oy, img.h);
            let l = &mut l[r.x0 as usize..r.x1 as usize];
            if yb == 0 {
                l.fill([0; 4]);
                return;
            }
            let borda_y = grade && faixa(y - 1, self.oy, img.h).0 != ya;
            let mut ant = if r.x0 > 0 { faixa(r.x0 - 1, self.ox, img.w).0 } else { -1 };
            for (k, (o, &(xa, xb))) in l.iter_mut().zip(&xs).enumerate() {
                if xb == 0 {
                    *o = [0; 4];
                    continue;
                }
                let p = if self.zoom >= 1. { img.px[img.i(xa, ya)] } else { media(img, xa, xb, ya, yb) };
                let mut c = if p[3] == 255 {
                    p
                } else {
                    // Xadrez de transparência, preso à janela para não piscar ao rolar.
                    let claro = ((r.x0 + k as i32 + self.ox).div_euclid(8) + (y + self.oy).div_euclid(8)) & 1 == 0;
                    sobre(if claro { [255, 255, 255, 255] } else { [204, 204, 204, 255] }, p, 255)
                };
                if grade && (borda_y || ant != xa) {
                    c = sobre(c, [128, 128, 128, 110], 255);
                }
                ant = xa;
                *o = c;
            }
        });
    }
}

/// Média de uma área da imagem (até 4 × 4 amostras espalhadas).
#[inline]
fn media(img: &Img, xa: i32, xb: i32, ya: i32, yb: i32) -> Px {
    let (nx, ny) = ((xb - xa).min(4), (yb - ya).min(4));
    let mut s = [0u32; 4];
    for j in 0..ny {
        let y = ya + (yb - ya) * j / ny;
        let base = img.i(0, y);
        for i in 0..nx {
            let p = img.px[base + (xa + (xb - xa) * i / nx) as usize];
            let a = p[3] as u32;
            s[0] += p[0] as u32 * a;
            s[1] += p[1] as u32 * a;
            s[2] += p[2] as u32 * a;
            s[3] += a;
        }
    }
    if s[3] == 0 {
        return [0; 4];
    }
    let m = |v: u32| ((v + s[3] / 2) / s[3]) as u8;
    [m(s[0]), m(s[1]), m(s[2]), (s[3] / (nx * ny) as u32) as u8]
}

// ------------------------------------------------------------ marcações por cima

/// Quadro da janela em que as marcações são pintadas.
pub struct Quadro<'a> {
    pub px: &'a mut [Px],
    pub w: i32,
    pub h: i32,
}

impl Quadro<'_> {
    pub fn ponto(&mut self, x: i32, y: i32, c: Px) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let i = (y * self.w + x) as usize;
            // O quadro tem alfa multiplicado e pode ser transparente fora da imagem.
            let d = self.px[i];
            let a = c[3] as u32;
            self.px[i] = std::array::from_fn(|k| (crate::img::mul(if k == 3 { 255 } else { c[k] as u32 }, a) + crate::img::mul(d[k] as u32, 255 - a)) as u8);
        }
    }
    pub fn cheio(&mut self, r: Ret, c: Px) {
        let r = r.corta(Ret::novo(0, 0, self.w, self.h));
        for y in r.y0..r.y1 {
            for x in r.x0..r.x1 {
                self.ponto(x, y, c);
            }
        }
    }
    /// Tracejado preto e branco (aparece sobre qualquer cor); `fase` faz ele andar.
    pub fn tracejado(&mut self, pts: &[(f32, f32)], fecha: bool, fase: i32) {
        let mut k = 0;
        let n = pts.len();
        for i in 0..if fecha { n } else { n.saturating_sub(1) } {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            let passos = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().clamp(1., 200_000.) as i32;
            for s in 0..passos {
                let t = s as f32 / passos as f32;
                let c = if (k + fase).rem_euclid(8) < 4 { [0, 0, 0, 255] } else { [255, 255, 255, 255] };
                self.ponto((a.0 + (b.0 - a.0) * t).round() as i32, (a.1 + (b.1 - a.1) * t).round() as i32, c);
                k += 1;
            }
        }
    }
    /// Contorno tracejado de uma máscara qualquer.
    pub fn contorno(&mut self, v: &Vista, r: Ret, dentro: impl Fn(i32, i32) -> bool, fase: i32) {
        let area = Ret::de_pontos([v.para_tela((r.x0 as f32, r.y0 as f32)), v.para_tela((r.x1 as f32, r.y1 as f32))], 1.)
            .corta(Ret::novo(0, 0, self.w, self.h));
        let em = |x: i32, y: i32| {
            let p = v.para_img(x as f32 + 0.5, y as f32 + 0.5);
            dentro(p.0.floor() as i32, p.1.floor() as i32)
        };
        for y in area.y0..area.y1 {
            let mut antes = em(area.x0 - 1, y);
            for x in area.x0..area.x1 {
                let agora = em(x, y);
                if agora != antes || (agora != em(x, y - 1)) {
                    self.ponto(x, y, if (x + y + fase).rem_euclid(8) < 4 { [0, 0, 0, 255] } else { [255, 255, 255, 255] });
                }
                antes = agora;
            }
        }
    }
    pub fn alca(&mut self, p: (f32, f32), lado: i32, borda: Px) {
        let (x, y) = (p.0.round() as i32 - lado / 2, p.1.round() as i32 - lado / 2);
        self.cheio(Ret::novo(x - 1, y - 1, lado + 2, lado + 2), [255, 255, 255, 255]);
        self.cheio(Ret::novo(x, y, lado, lado), borda);
        self.cheio(Ret::novo(x + 2, y + 2, lado - 4, lado - 4), [255, 255, 255, 255]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::img::{BRANCO, NADA, PRETO};

    fn xadrez() -> Img {
        let mut i = Img::nova(40, 30, BRANCO);
        for y in 0..30 {
            for x in 0..40 {
                if (x + y) % 2 == 0 {
                    i.poe(x, y, PRETO);
                }
            }
        }
        i
    }

    #[test]
    fn parte_por_parte_igual_a_tudo_de_uma_vez() {
        let i = xadrez();
        for zoom in [0.3, 0.5, 1., 1.5, 4., 8.] {
            let v = Vista { zoom, ox: 7, oy: -5, w: 90, h: 70 };
            let mut a = vec![[1; 4]; 90 * 70];
            v.desenha(&i, &mut a, Ret::novo(0, 0, 90, 70), true);
            let mut b = vec![[2; 4]; 90 * 70];
            for y in (0..70).step_by(13) {
                for x in (0..90).step_by(17) {
                    v.desenha(&i, &mut b, Ret::novo(x, y, 17, 13), true);
                }
            }
            assert!(a == b, "zoom {zoom}");
        }
    }

    #[test]
    fn um_para_um_e_ampliado() {
        let i = xadrez();
        let v = Vista { zoom: 1., ox: 0, oy: 0, w: 40, h: 30 };
        let mut s = vec![[0; 4]; 1200];
        v.desenha(&i, &mut s, Ret::novo(0, 0, 40, 30), false);
        assert!(s == i.px);
        let v = Vista { zoom: 3., ox: 30, oy: 0, w: 60, h: 60 };
        let mut s = vec![[0; 4]; 3600];
        v.desenha(&i, &mut s, Ret::novo(0, 0, 60, 60), false);
        assert_eq!(s[0], i.em(10, 0));
        assert_eq!(s[59 * 60 + 59], i.em(29, 19));
        // reduzido vira cinza
        let v = Vista { zoom: 0.25, ox: 0, oy: 0, w: 10, h: 7 };
        let mut s = vec![[0; 4]; 70];
        v.desenha(&i, &mut s, Ret::novo(0, 0, 10, 7), false);
        assert!((s[33][0] as i32 - 127).abs() < 3);
    }

    #[test]
    fn transparente_mostra_xadrez() {
        let i = Img::nova(20, 20, NADA);
        let v = Vista { zoom: 1., ox: 0, oy: 0, w: 20, h: 20 };
        let mut s = vec![[0; 4]; 400];
        v.desenha(&i, &mut s, Ret::novo(0, 0, 20, 20), false);
        assert_eq!((s[0], s[8]), (BRANCO, [204, 204, 204, 255]));
    }

    #[test]
    fn zoom_segura_o_ponto_e_limites() {
        let v = Vista { zoom: 1., ox: 100, oy: 50, w: 200, h: 200 };
        let p = v.para_img(60., 80.);
        let n = v.com_zoom(4., 60., 80.);
        let q = n.para_img(60., 80.);
        assert!((p.0 - q.0).abs() < 0.2 && (p.1 - q.1).abs() < 0.2);
        assert_eq!(v.com_zoom(99., 0., 0.).zoom, 8.);
        let mut n = Vista { zoom: 1., ox: 999, oy: -999, w: 200, h: 200 };
        n.limita(1000, 50, 20);
        assert_eq!((n.ox, n.oy), (820, -75));
        assert_eq!(Vista::passo(1., 1), 1.5);
        assert_eq!(Vista::passo(1.2, -1), 1.);
        assert_eq!(Vista::passo(8., 1), 8.);
    }
}
