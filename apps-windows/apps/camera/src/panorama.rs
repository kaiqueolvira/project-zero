//! Panorama: enquanto a pessoa vira a câmera devagar, guarda um quadro a cada pedaço novo da
//! cena (medido por correlação) e depois cola todos numa foto larga. Alinhamento clássico, sem IA.

use crate::movimento::{Mov, estimar};
use crate::quadro::{Gray, Quadro};

struct Peca {
    q: Quadro,
    mini: Quadro,
    /// Posição do centro, em pontos da peça.
    x: f32,
    y: f32,
}

pub struct Panorama {
    pecas: Vec<Peca>,
    ultimo: Gray,
    /// Distância focal em larguras do quadro (`None` = sem curva).
    foco: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Passo {
    /// Ainda na mesma área.
    Igual,
    /// Entrou um pedaço novo.
    Novo,
    /// Não dá para reconhecer onde a câmera está (rápido demais ou cena lisa).
    Perdido,
    /// Limite de peças: hora de concluir.
    Cheio,
}

const MAX_PECAS: usize = 48;
/// Foco típico de webcam (perto de 60° de campo).
pub const FOCO: Option<f32> = Some(0.87);

/// Projeta num cilindro: sem isso, virar a câmera entorta as linhas nas emendas.
fn cilindro(q: &Quadro, foco: Option<f32>) -> Quadro {
    let Some(f) = foco.map(|f| f * q.w as f32) else { return q.clone() };
    let ang = (q.w as f32 / 2.0 / f).atan();
    let (w, h) = ((2.0 * ang * f) as usize & !1, (q.h as f32 * ang.cos()) as usize & !1);
    let mut o = Quadro::novo(w, h);
    let cols: Vec<(f32, f32)> = (0..w)
        .map(|x| {
            let t = (x as f32 + 0.5 - w as f32 / 2.0) / f;
            (t.tan() * f + q.w as f32 / 2.0 - 0.5, 1.0 / t.cos())
        })
        .collect();
    for y in 0..h {
        let yc = y as f32 + 0.5 - h as f32 / 2.0;
        for (x, (sx, e)) in cols.iter().enumerate() {
            let sx = sx.clamp(0.0, (q.w - 1) as f32);
            let sy = (yc * e + q.h as f32 / 2.0 - 0.5).clamp(0.0, (q.h - 1) as f32);
            let (xa, ya) = (sx as usize, sy as usize);
            let (xb, yb) = ((xa + 1).min(q.w - 1), (ya + 1).min(q.h - 1));
            let (fx, fy) = (((sx - xa as f32) * 256.0) as u32, ((sy - ya as f32) * 256.0) as u32);
            let (a, b, c, d) = (q.cor(xa, ya), q.cor(xb, ya), q.cor(xa, yb), q.cor(xb, yb));
            let mut p = [0u8; 3];
            for k in 0..3 {
                let cima = a[k] as u32 * (256 - fx) + b[k] as u32 * fx;
                let baixo = c[k] as u32 * (256 - fx) + d[k] as u32 * fx;
                p[k] = ((cima * (256 - fy) + baixo * fy) >> 16) as u8;
            }
            o.por(x, y, p);
        }
    }
    o
}

impl Panorama {
    pub fn novo(q: &Quadro, foco: Option<f32>) -> Self {
        let mut p = Panorama { pecas: Vec::new(), ultimo: Gray::default(), foco };
        let c = p.preparar(q);
        p.guardar(c, 0.0, 0.0);
        p
    }

    fn preparar(&self, q: &Quadro) -> Quadro {
        // 1280 de largura bastam e seguram a memória (até 48 peças).
        cilindro(&q.reduzido(1280, 1280), self.foco)
    }

    fn guardar(&mut self, q: Quadro, x: f32, y: f32) {
        self.ultimo = q.cinza(320);
        self.pecas.push(Peca { mini: q.reduzido(10_000, 96), q, x, y });
    }

    pub fn pecas(&self) -> usize {
        self.pecas.len()
    }

    pub fn alimentar(&mut self, q: &Quadro) -> Passo {
        if self.pecas.len() >= MAX_PECAS {
            return Passo::Cheio;
        }
        // Mede em imagem pequena; só prepara o quadro inteiro quando ele vai entrar.
        let g = cilindro(&q.reduzido(320, 320), self.foco).cinza(320);
        let Some(u) = self.pecas.last() else { return Passo::Perdido };
        let (px, py, pw) = (u.x, u.y, u.q.w);
        let ref_ = if (self.ultimo.width, self.ultimo.height) == (g.width, g.height) {
            self.ultimo.clone()
        } else {
            u.q.reduzido(g.width, g.height).cinza(g.width)
        };
        if (ref_.width, ref_.height) != (g.width, g.height) {
            // Arredondamento de um ponto entre os dois tamanhos: iguala cortando a sobra.
            let (w, h) = (ref_.width.min(g.width), ref_.height.min(g.height));
            let corta = |a: &Gray| Gray {
                width: w,
                height: h,
                data: (0..h).flat_map(|y| a.data[y * a.width..y * a.width + w].to_vec()).collect(),
            };
            return self.decidir(q, estimar(&corta(&ref_), &corta(&g), g.width / 2, g.height / 6), g.width, px, py, pw);
        }
        self.decidir(q, estimar(&ref_, &g, g.width / 2, g.height / 6), g.width, px, py, pw)
    }

    fn decidir(&mut self, q: &Quadro, m: Mov, gw: usize, px: f32, py: f32, pw: usize) -> Passo {
        if m.nota < 0.55 {
            return Passo::Perdido;
        }
        if m.dx.abs() < gw as f32 * 0.12 {
            return Passo::Igual;
        }
        let e = pw as f32 / gw as f32;
        // Refina na imagem maior antes de colar.
        let c = self.preparar(q);
        self.guardar(c, px - m.dx * e, py - m.dy * e);
        Passo::Novo
    }

    /// Prévia pequena do que já foi colado.
    pub fn previa(&self) -> Option<Quadro> {
        let e = self.pecas.first().map(|p| p.mini.w as f32 / p.q.w as f32)?;
        compor(self.pecas.iter().map(|p| (&p.mini, p.x * e, p.y * e)).collect())
    }

    /// Cola tudo. `None` quando a câmera nem chegou a andar.
    pub fn concluir(&self) -> Option<Quadro> {
        if self.pecas.len() < 2 {
            return None;
        }
        compor(self.pecas.iter().map(|p| (&p.q, p.x, p.y)).collect())
    }
}

/// Cada coluna vem da peça cujo centro está mais perto, com uma emenda suave entre vizinhas.
fn compor(mut ps: Vec<(&Quadro, f32, f32)>) -> Option<Quadro> {
    ps.sort_by(|a, b| a.1.total_cmp(&b.1));
    let (w, h) = ps.first().map(|p| (p.0.w as f32, p.0.h as f32))?;
    let x0 = ps.first()?.1 - w / 2.0;
    let total = (ps.last()?.1 + w / 2.0 - x0).round() as usize;
    // Só as linhas que existem em todas as peças.
    let topo = ps.iter().map(|p| p.2).fold(f32::MIN, f32::max).ceil();
    let base = (ps.iter().map(|p| p.2).fold(f32::MAX, f32::min) + h).floor();
    if base - topo < h * 0.3 || total == 0 {
        return None;
    }
    let mut out = Quadro::novo(total & !1, (base - topo) as usize & !1);
    let emenda = (w * 0.03).max(2.0);
    for x in 0..out.w {
        let gx = x as f32 + x0 + 0.5;
        // Primeira peça cujo limite direito (meio do caminho até a próxima) ainda não passou.
        let i = ps.windows(2).position(|p| gx < (p[0].1 + p[1].1) / 2.0).unwrap_or(ps.len() - 1);
        let mut outra = None;
        if i + 1 < ps.len() {
            let d = (ps[i].1 + ps[i + 1].1) / 2.0 - gx;
            if d < emenda {
                outra = Some((i + 1, 0.5 - d / emenda / 2.0));
            }
        }
        if i > 0 {
            let d = gx - (ps[i - 1].1 + ps[i].1) / 2.0;
            if d < emenda && outra.is_none_or(|(_, t)| 0.5 - d / emenda / 2.0 > t) {
                outra = Some((i - 1, 0.5 - d / emenda / 2.0));
            }
        }
        let le = |k: usize, y: usize| -> [u8; 3] {
            let (q, cx, cy) = ps[k];
            let sx = (gx - cx + w / 2.0) as isize;
            let sy = (y as f32 + topo - cy).round() as isize;
            q.cor(sx.clamp(0, q.w as isize - 1) as usize, sy.clamp(0, q.h as isize - 1) as usize)
        };
        for y in 0..out.h {
            let mut p = le(i, y);
            if let Some((k, t)) = outra {
                let r = le(k, y);
                for c in 0..3 {
                    p[c] = (p[c] as f32 * (1.0 - t) + r[c] as f32 * t).round() as u8;
                }
            }
            out.por(x, y, p);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quadro::{Recorte, recortar, testes::textura};

    fn vista(t: &Quadro, x: f32, y: f32) -> Quadro {
        let mut o = Quadro::novo(320, 180);
        recortar(t, &Recorte { x, y, w: 320.0, h: 180.0 }, &mut o);
        o
    }

    #[test]
    fn cola_a_cena_inteira() {
        let t = textura(1000, 220);
        for esquerda in [false, true] {
            let pos = |i: usize| if esquerda { 680.0 - i as f32 * 10.0 } else { i as f32 * 10.0 };
            let mut p = Panorama::novo(&vista(&t, pos(0), 20.0), None);
            for i in 1..=68 {
                let y = 20.0 + (i % 3) as f32;
                assert_ne!(p.alimentar(&vista(&t, pos(i), y)), Passo::Perdido, "{i}");
            }
            let r = p.concluir().unwrap();
            // A última peça pode ficar até 12% antes do fim.
            assert!((950..=1002).contains(&r.w), "{}", r.w);
            assert!(r.h >= 170);
            // Compara com a cena original (com a sobra de um ponto de alinhamento).
            let (desl, yo) = (if esquerda { 1000 - r.w } else { 0 }, 180 + 20 - r.h - 2);
            let melhor = (-3i32..=3)
                .flat_map(|dx| (-3i32..=3).map(move |dy| (dx, dy)))
                .map(|(dx, dy)| {
                    let mut s = 0f32;
                    for y in (10..r.h - 10).step_by(7) {
                        for x in (10..r.w - 10).step_by(5) {
                            let (a, b) = (r.cor(x, y), t.cor((x as i32 + desl as i32 + dx).clamp(0, 999) as usize, (y as i32 + yo as i32 + dy).max(0) as usize));
                            s += (a[1] as f32 - b[1] as f32).abs();
                        }
                    }
                    s / (r.h - 20).div_ceil(7) as f32 / (r.w - 20).div_ceil(5) as f32
                })
                .fold(f32::MAX, f32::min);
            assert!(melhor < 14.0, "erro médio {melhor}");
        }
    }

    #[test]
    fn parado_ou_perdido() {
        let t = textura(1200, 200);
        let mut p = Panorama::novo(&vista(&t, 0.0, 0.0), FOCO);
        assert_eq!(p.alimentar(&vista(&t, 3.0, 0.0)), Passo::Igual);
        assert_eq!(p.alimentar(&vista(&t, 800.0, 0.0)), Passo::Perdido);
        assert!(p.concluir().is_none());
        assert_eq!(p.alimentar(&vista(&t, 60.0, 0.0)), Passo::Novo);
        assert_eq!(p.pecas(), 2);
        assert!(p.concluir().unwrap().w > 320);
        assert!(p.previa().is_some());
    }
}
