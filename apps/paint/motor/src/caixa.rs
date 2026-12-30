//! Caixa com alças: mover, redimensionar e girar seleção, forma e texto.

use crate::Ret;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caixa {
    pub cx: f32,
    pub cy: f32,
    pub w: f32,
    pub h: f32,
    /// Ângulo em radianos, sentido horário na tela.
    pub ang: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alca {
    /// Direção da alça: -1, 0 ou 1 em cada eixo.
    Borda(i8, i8),
    Gira,
    Dentro,
}

const ALCAS: [(i8, i8); 8] = [(-1, -1), (0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0)];

impl Caixa {
    pub fn de_ret(r: Ret) -> Caixa {
        Caixa::de_cantos((r.x0 as f32, r.y0 as f32), (r.x1 as f32, r.y1 as f32))
    }
    pub fn de_cantos(a: (f32, f32), b: (f32, f32)) -> Caixa {
        Caixa { cx: (a.0 + b.0) / 2., cy: (a.1 + b.1) / 2., w: (b.0 - a.0).abs(), h: (b.1 - a.1).abs(), ang: 0. }
    }
    /// Do espaço da caixa (centro na origem, sem giro) para o da imagem.
    pub fn fora(&self, x: f32, y: f32) -> (f32, f32) {
        let (s, c) = self.ang.sin_cos();
        (self.cx + x * c - y * s, self.cy + x * s + y * c)
    }
    pub fn dentro(&self, p: (f32, f32)) -> (f32, f32) {
        let (s, c) = self.ang.sin_cos();
        let (dx, dy) = (p.0 - self.cx, p.1 - self.cy);
        (dx * c + dy * s, dy * c - dx * s)
    }
    pub fn cantos(&self) -> [(f32, f32); 4] {
        let (w, h) = (self.w / 2., self.h / 2.);
        [self.fora(-w, -h), self.fora(w, -h), self.fora(w, h), self.fora(-w, h)]
    }
    /// Área em pixels que cobre a caixa (já girada).
    pub fn ret(&self) -> Ret {
        Ret::de_pontos(self.cantos(), -0.01)
    }
    pub fn canto(&self) -> (f32, f32) {
        (self.cx - self.w / 2., self.cy - self.h / 2.)
    }
    /// Posição das 8 alças e, se `gira`, da alça de giro (`braco` acima do topo).
    pub fn alcas(&self, gira: Option<f32>) -> Vec<(Alca, (f32, f32))> {
        let mut v: Vec<_> = ALCAS
            .iter()
            .map(|&(x, y)| (Alca::Borda(x, y), self.fora(x as f32 * self.w / 2., y as f32 * self.h / 2.)))
            .collect();
        if let Some(b) = gira {
            v.push((Alca::Gira, self.fora(0., -self.h / 2. - b)));
        }
        v
    }
    pub fn pega(&self, p: (f32, f32), tol: f32, gira: Option<f32>) -> Option<Alca> {
        let perto = |q: (f32, f32)| (q.0 - p.0).abs().max((q.1 - p.1).abs()) <= tol;
        let mut achou = self.alcas(gira).into_iter().rev().filter(|a| perto(a.1)).map(|a| a.0);
        if let Some(a) = achou.next() {
            return Some(a);
        }
        let (x, y) = self.dentro(p);
        (x.abs() <= self.w / 2. && y.abs() <= self.h / 2.).then_some(Alca::Dentro)
    }
    /// Caixa depois de arrastar a alça de `de` até `ate`. O lado oposto fica parado.
    /// `prop` mantém a proporção (nos cantos) ou trava o giro em 15°.
    pub fn arrasta(&self, alca: Alca, de: (f32, f32), ate: (f32, f32), prop: bool) -> Caixa {
        let mut n = *self;
        match alca {
            Alca::Dentro => {
                n.cx += ate.0 - de.0;
                n.cy += ate.1 - de.1;
            }
            Alca::Gira => {
                let a = (ate.0 - self.cx).atan2(self.cy - ate.1);
                let passo = 15f32.to_radians();
                n.ang = if prop { (a / passo).round() * passo } else { a };
            }
            Alca::Borda(sx, sy) => {
                let (a, b) = (self.dentro(de), self.dentro(ate));
                let (sx, sy) = (sx as f32, sy as f32);
                n.w = (self.w + (b.0 - a.0) * sx).max(1.);
                n.h = (self.h + (b.1 - a.1) * sy).max(1.);
                if prop && sx != 0. && sy != 0. {
                    let k = (n.w / self.w).max(n.h / self.h);
                    n.w = (self.w * k).max(1.);
                    n.h = (self.h * k).max(1.);
                }
                let c = self.fora((n.w - self.w) / 2. * sx, (n.h - self.h) / 2. * sy);
                n.cx = c.0;
                n.cy = c.1;
            }
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn perto(a: (f32, f32), b: (f32, f32)) {
        assert!((a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01, "{a:?} {b:?}");
    }

    #[test]
    fn redimensionar_segura_o_lado_oposto() {
        for ang in [0f32, 0.4, 1.7] {
            let c = Caixa { cx: 50., cy: 40., w: 20., h: 10., ang };
            let oposto = c.cantos()[0];
            let alca = c.fora(10., 5.);
            let n = c.arrasta(Alca::Borda(1, 1), alca, (alca.0 + 7., alca.1 + 9.), false);
            perto(n.cantos()[0], oposto);
            perto(n.cantos()[2], (alca.0 + 7., alca.1 + 9.));
        }
    }

    #[test]
    fn proporcao_e_minimo() {
        let c = Caixa::de_ret(Ret::novo(0, 0, 20, 10));
        let n = c.arrasta(Alca::Borda(1, 1), (20., 10.), (40., 11.), true);
        assert_eq!((n.w, n.h), (40., 20.));
        let n = c.arrasta(Alca::Borda(1, 0), (20., 5.), (-90., 5.), false);
        assert_eq!((n.w, n.h), (1., 10.));
        assert_eq!(n.canto().0, 0.);
    }

    #[test]
    fn acerta_alca_e_miolo() {
        let c = Caixa::de_ret(Ret::novo(10, 10, 100, 50));
        assert_eq!(c.pega((10., 10.), 3., None), Some(Alca::Borda(-1, -1)));
        assert_eq!(c.pega((60., 30.), 3., None), Some(Alca::Dentro));
        assert_eq!(c.pega((60., -10.), 3., Some(20.)), Some(Alca::Gira));
        assert_eq!(c.pega((60., -10.), 3., None), None);
        assert_eq!(c.ret(), Ret::novo(10, 10, 100, 50));
        let g = c.arrasta(Alca::Gira, (60., -10.), (200., 35.), true);
        assert!((g.ang - std::f32::consts::FRAC_PI_2).abs() < 0.01);
    }
}
