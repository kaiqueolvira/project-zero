//! Onde cada página fica na tela: zoom, giro, uma ou duas páginas, rolagem. Só contas.
//! A rolagem é em f64, então um documento de milhares de páginas a 500% não perde precisão.

use crate::folha::Ret;

pub const ZOOM_MIN: f32 = 0.1;
pub const ZOOM_MAX: f32 = 5.;
const VAO: f64 = 12.;
const DEGRAUS: [f32; 17] = [0.1, 0.25, 0.33, 0.5, 0.67, 0.75, 0.8, 0.9, 1., 1.1, 1.25, 1.5, 1.75, 2., 3., 4., 5.];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ajuste {
    Largura,
    Pagina,
    Livre,
}

pub struct Vista {
    /// Tamanho de cada página a 100%, sem o giro da visualização.
    pub tam: Vec<(f32, f32)>,
    /// Quartos de volta no sentido do relógio.
    pub giro: i32,
    pub dupla: bool,
    /// Em duas páginas, a primeira fica sozinha.
    pub capa: bool,
    pub ajuste: Ajuste,
    pub zoom: f32,
    /// Área visível.
    pub larg: f64,
    pub alt: f64,
    pub x: f64,
    pub y: f64,
    /// Canto e tamanho de cada página no documento todo.
    pub lugar: Vec<[f64; 4]>,
    pub tot_w: f64,
    pub tot_h: f64,
}

impl Default for Vista {
    fn default() -> Self {
        Vista { tam: vec![], giro: 0, dupla: false, capa: false, ajuste: Ajuste::Largura, zoom: 1., larg: 0., alt: 0., x: 0., y: 0., lugar: vec![], tot_w: 0., tot_h: 0. }
    }
}

impl Vista {
    fn girada(&self, i: usize) -> (f64, f64) {
        let (w, h) = self.tam.get(i).copied().unwrap_or((816., 1056.));
        if self.giro % 2 == 0 { (w as f64, h as f64) } else { (h as f64, w as f64) }
    }
    /// As páginas de cada fileira.
    fn fileira_de(&self, i: usize) -> (usize, usize) {
        if !self.dupla {
            return (i, i + 1);
        }
        let n = self.tam.len();
        let c = self.capa as usize;
        if i < c {
            return (0, 1);
        }
        let a = (i - c) / 2 * 2 + c;
        (a, (a + 2).min(n))
    }
    fn acerta_zoom(&mut self) {
        if self.ajuste == Ajuste::Livre || self.larg < 1. || self.alt < 1. || self.tam.is_empty() {
            return;
        }
        let (a, b) = self.fileira_de(self.atual());
        let (mut w, mut h) = (0f64, 0f64);
        for i in a..b {
            let t = self.girada(i);
            w += t.0;
            h = h.max(t.1);
        }
        // Numa fileira que falta o par, conta como se ele estivesse lá: o zoom não pula.
        if self.dupla && b - a == 1 {
            w *= 2.;
        }
        let vaos = VAO * (2 + self.dupla as i32) as f64;
        let kw = (self.larg - vaos).max(20.) / w.max(1.);
        let k = if self.ajuste == Ajuste::Largura { kw } else { kw.min((self.alt - 2. * VAO).max(20.) / h.max(1.)) };
        self.zoom = (k as f32).clamp(ZOOM_MIN, ZOOM_MAX);
    }

    /// Refaz os lugares, mantendo na tela o que já estava.
    pub fn refaz(&mut self) {
        let ancora = self.ancora(self.larg / 2., 0.);
        self.acerta_zoom();
        self.monta();
        match ancora {
            Some(a) => self.leva(a, self.larg / 2., 0.),
            None => self.limita(),
        }
    }
    fn monta(&mut self) {
        let z = self.zoom as f64;
        let n = self.tam.len();
        self.lugar = Vec::with_capacity(n);
        let (mut y, mut i) = (VAO, 0);
        let mut larg = 0f64;
        // Largura total primeiro: cada fileira fica no meio.
        while i < n {
            let (a, b) = self.fileira_de(i);
            let w: f64 = (a..b).map(|k| self.girada(k).0 * z).sum::<f64>() + VAO * (b - a + 1) as f64;
            larg = larg.max(w);
            i = b;
        }
        self.tot_w = larg.max(self.larg);
        i = 0;
        while i < n {
            let (a, b) = self.fileira_de(i);
            let h = (a..b).map(|k| self.girada(k).1 * z).fold(0., f64::max);
            let w: f64 = (a..b).map(|k| self.girada(k).0 * z).sum::<f64>() + VAO * (b - a - 1) as f64;
            let mut x = (self.tot_w - w) / 2.;
            for k in a..b {
                let t = self.girada(k);
                self.lugar.push([x, y + (h - t.1 * z) / 2., t.0 * z, t.1 * z]);
                x += t.0 * z + VAO;
            }
            y += h + VAO;
            i = b;
        }
        self.tot_h = y;
    }
    fn limita(&mut self) {
        self.x = self.x.clamp(0., (self.tot_w - self.larg).max(0.));
        self.y = self.y.clamp(0., (self.tot_h - self.alt).max(0.));
    }

    /// Ponto do documento embaixo de um ponto da tela: página e fração dela (pode passar de 0 a 1).
    fn ancora(&self, x: f64, y: f64) -> Option<(usize, f64, f64)> {
        let (dx, dy) = (self.x + x, self.y + y);
        let i = self.primeira_em(dy);
        let mut m = i;
        // Em duas páginas, a da mesma fileira que está embaixo do ponto.
        for k in i..(i + 2).min(self.lugar.len()) {
            let p = self.lugar.get(k)?;
            if dx >= p[0] && dy >= p[1] - VAO && dy <= p[1] + p[3] + VAO {
                m = k;
            }
        }
        let p = self.lugar.get(m)?;
        Some((m, (dx - p[0]) / p[2].max(1e-6), (dy - p[1]) / p[3].max(1e-6)))
    }
    fn leva(&mut self, a: (usize, f64, f64), x: f64, y: f64) {
        if let Some(p) = self.lugar.get(a.0) {
            // Os vãos entre as páginas não crescem com o zoom: fora da folha a fração não vale.
            let dentro = |f: f64, t: f64| if f < 0. { (f * t).max(-VAO) } else if f > 1. { t + ((f - 1.) * t).min(VAO) } else { f * t };
            self.x = p[0] + dentro(a.1, p[2]) - x;
            self.y = p[1] + dentro(a.2, p[3]) - y;
        }
        self.limita();
    }

    /// Primeira página que ainda não acabou nesta altura.
    fn primeira_em(&self, y: f64) -> usize {
        // Dentro de uma fileira as alturas podem diferir: anda uma para trás para garantir.
        let i = self.lugar.partition_point(|p| p[1] + p[3] < y);
        let i = if i > 0 && self.lugar.get(i - 1).is_some_and(|p| p[1] + p[3] >= y) { i - 1 } else { i };
        i.min(self.lugar.len().saturating_sub(1))
    }

    pub fn redimensiona(&mut self, w: f64, h: f64) {
        (self.larg, self.alt) = (w, h);
        self.refaz();
    }
    pub fn poe_zoom(&mut self, z: f32, x: f64, y: f64) {
        let a = self.ancora(x, y);
        self.ajuste = Ajuste::Livre;
        self.zoom = if z.is_finite() { z.clamp(ZOOM_MIN, ZOOM_MAX) } else { 1. };
        self.monta();
        if let Some(a) = a {
            self.leva(a, x, y);
        }
    }
    pub fn degrau(&self, mais: bool) -> f32 {
        if mais {
            DEGRAUS.into_iter().find(|d| *d > self.zoom * 1.01).unwrap_or(ZOOM_MAX)
        } else {
            DEGRAUS.into_iter().rev().find(|d| *d < self.zoom * 0.99).unwrap_or(ZOOM_MIN)
        }
    }
    pub fn ajusta(&mut self, a: Ajuste) {
        self.ajuste = a;
        self.refaz();
    }
    pub fn rola(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
        self.limita();
    }

    /// A página que ocupa o alto da tela (a que aparece no contador).
    pub fn atual(&self) -> usize {
        // Um terço da tela para baixo: ao passar de página o contador muda na hora certa.
        let i = self.primeira_em(self.y + (self.alt / 3.).min(200.));
        // No fim do documento vale a última que aparece.
        if self.y + self.alt >= self.tot_h - 1. && self.y > 0. { self.visiveis().last().map_or(i, |u| self.fileira_de(u).0.max(i)) } else { i }
    }
    /// Leva o começo da página (ou uma altura dela) para o alto da tela.
    pub fn vai(&mut self, i: usize, f: f32) {
        if let Some(p) = self.lugar.get(i.min(self.lugar.len().saturating_sub(1))) {
            let f = if self.giro == 0 { f as f64 } else { 0. };
            self.y = p[1] - VAO + f * p[3];
            if self.larg > 0. && self.tot_w > self.larg {
                self.x = self.x.clamp((p[0] + p[2] - self.larg + VAO).min(p[0] - VAO), (p[0] - VAO).max(0.));
            }
            self.limita();
        }
    }
    /// Página para onde Page Down e as setas vão: a próxima fileira.
    pub fn vizinha(&self, i: usize, d: i32) -> usize {
        let (a, b) = self.fileira_de(i);
        if d > 0 { b.min(self.tam.len().saturating_sub(1)) } else { self.fileira_de(a.saturating_sub(1)).0 }
    }
    /// Rola o mínimo para mostrar um pedaço da página.
    pub fn mostra(&mut self, i: usize, r: Ret) {
        let Some(q) = self.na_tela(i, r) else { return };
        let (margem_x, margem_y) = ((self.larg / 8.).min(60.), (self.alt / 4.).min(140.));
        if q[1] < margem_y.min(40.) || q[3] > self.alt - 40. {
            self.y += q[1] - margem_y;
        }
        if q[0] < 0. || q[2] > self.larg {
            self.x += q[0] - margem_x;
        }
        self.limita();
    }

    pub fn visiveis(&self) -> std::ops::Range<usize> {
        self.entre(self.y, self.y + self.alt)
    }
    fn entre(&self, a: f64, b: f64) -> std::ops::Range<usize> {
        let i = self.primeira_em(a);
        let f = self.lugar.partition_point(|p| p[1] < b);
        i.min(f)..f
    }
    /// x, y, largura e altura de uma página na tela.
    pub fn onde(&self, i: usize) -> Option<[f64; 4]> {
        self.lugar.get(i).map(|p| [p[0] - self.x, p[1] - self.y, p[2], p[3]])
    }
    /// Um pedaço (em fração da página, sem o giro da visualização) na tela: x0, y0, x1, y1.
    pub fn na_tela(&self, i: usize, r: Ret) -> Option<[f64; 4]> {
        let p = self.onde(i)?;
        let g = gira(r, self.giro);
        Some([p[0] + g[0] as f64 * p[2], p[1] + g[1] as f64 * p[3], p[0] + g[2] as f64 * p[2], p[1] + g[3] as f64 * p[3]])
    }
    /// A página embaixo de um ponto da tela e o lugar nela, em fração sem giro. `perto`: vale
    /// também fora da folha, na página mais próxima.
    pub fn no_papel(&self, x: f64, y: f64, perto: bool) -> Option<(usize, f32, f32)> {
        let mut m: Option<(f64, usize, [f64; 4])> = None;
        for i in self.visiveis() {
            let p = self.onde(i)?;
            let d = (p[0] - x).max(x - p[0] - p[2]).max(0.) + (p[1] - y).max(y - p[1] - p[3]).max(0.) * 4.;
            if (d == 0. || perto) && m.is_none_or(|m| d < m.0) {
                m = Some((d, i, p));
            }
        }
        let (_, i, p) = m?;
        let (fx, fy) = (((x - p[0]) / p[2].max(1e-6)) as f32, ((y - p[1]) / p[3].max(1e-6)) as f32);
        let r = gira([fx, fy, fx, fy], 4 - self.giro);
        Some((i, r[0], r[1]))
    }
    /// A parte visível de uma página, com folga, em fração sem giro.
    pub fn pedaco(&self, i: usize, folga: f64) -> Option<Ret> {
        let p = self.onde(i)?;
        let (fx, fy) = (self.larg * folga, self.alt * folga);
        let c = |v: f64| v.clamp(0., 1.) as f32;
        let r = [c((-fx - p[0]) / p[2]), c((-fy - p[1]) / p[3]), c((self.larg + fx - p[0]) / p[2]), c((self.alt + fy - p[1]) / p[3])];
        (r[2] > r[0] && r[3] > r[1]).then(|| gira(r, 4 - self.giro))
    }
}

/// Gira um retângulo em fração da página, em quartos de volta no sentido do relógio.
pub fn gira(r: Ret, q: i32) -> Ret {
    match q.rem_euclid(4) {
        1 => [1. - r[3], r[0], 1. - r[1], r[2]],
        2 => [1. - r[2], 1. - r[3], 1. - r[0], 1. - r[1]],
        3 => [r[1], 1. - r[2], r[3], 1. - r[0]],
        _ => r,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nova(n: usize) -> Vista {
        let mut v = Vista { tam: vec![(800., 1000.); n], ..Default::default() };
        v.redimensiona(824., 600.);
        v
    }

    #[test]
    fn ajustes_e_rolagem() {
        let mut v = nova(10);
        assert_eq!(v.zoom, 1.);
        assert_eq!(v.onde(0).unwrap(), [12., 12., 800., 1000.]);
        assert_eq!(v.tot_h, 12. + 10. * 1012.);
        assert_eq!((v.visiveis(), v.atual()), (0..1, 0));
        v.rola(0., 900.);
        assert_eq!((v.visiveis(), v.atual()), (0..2, 1));
        v.rola(0., 1e9);
        assert_eq!((v.y, v.atual()), (v.tot_h - 600., 9));
        v.vai(4, 0.);
        assert_eq!((v.onde(4).unwrap()[1], v.atual()), (12., 4));
        v.ajusta(Ajuste::Pagina);
        assert!((v.zoom - 0.576).abs() < 1e-3);
        assert_eq!(v.atual(), 4);
        v.redimensiona(424., 600.);
        assert!((v.zoom - 0.5).abs() < 1e-3);
    }

    #[test]
    fn zoom_segura_o_ponto_do_mouse() {
        let mut v = nova(50);
        v.rola(0., 20_300.);
        let a = v.no_papel(300., 200., false).unwrap();
        for z in [2., 5., 0.7, 1.3] {
            v.poe_zoom(z, 300., 200.);
            let b = v.no_papel(300., 200., false).unwrap();
            assert!(a.0 == b.0 && (a.2 - b.2).abs() < 1e-3, "{z}: {a:?} {b:?}");
        }
        assert_eq!((v.degrau(true), v.degrau(false)), (1.5, 1.25));
        v.poe_zoom(f32::NAN, 0., 0.);
        assert_eq!(v.zoom, 1.);
        v.poe_zoom(99., 0., 0.);
        assert_eq!((v.zoom, v.degrau(true)), (5., 5.));
    }

    #[test]
    fn duas_paginas_e_capa() {
        let mut v = nova(5);
        v.dupla = true;
        v.refaz();
        assert!((v.zoom - 788. / 1600.).abs() < 1e-3);
        let (a, b) = (v.onde(0).unwrap(), v.onde(1).unwrap());
        assert!(a[1] == b[1] && b[0] > a[0] + a[2]);
        assert_eq!((v.vizinha(0, 1), v.vizinha(3, -1), v.vizinha(4, 1)), (2, 0, 4));
        v.capa = true;
        v.refaz();
        assert!(v.onde(1).unwrap()[1] > v.onde(0).unwrap()[1] + 100.);
        assert_eq!((v.vizinha(0, 1), v.vizinha(1, 1), v.vizinha(1, -1)), (1, 3, 0));
    }

    #[test]
    fn giro_e_pedacos() {
        let mut v = nova(3);
        for q in 0..4 {
            v.giro = q;
            v.refaz();
            let r = [0.1, 0.2, 0.3, 0.4];
            let t = v.na_tela(0, r).unwrap();
            let p = v.no_papel((t[0] + t[2]) / 2., (t[1] + t[3]) / 2., false).unwrap();
            assert!((p.1 - 0.2).abs() < 1e-4 && (p.2 - 0.3).abs() < 1e-4, "giro {q}: {p:?}");
            let volta = gira(gira(r, q), 4 - q);
            assert!(volta.iter().zip(r).all(|(a, b)| (a - b).abs() < 1e-6));
        }
        v.giro = 0;
        v.vai(0, 0.);
        v.poe_zoom(5., 0., 0.);
        let p = v.pedaco(0, 0.).unwrap();
        assert!(p[2] < 0.25 && p[3] < 0.2);
        assert_eq!(v.pedaco(2, 0.), None);
        v.mostra(2, [0.5, 0.5, 0.6, 0.52]);
        let t = v.na_tela(2, [0.5, 0.5, 0.6, 0.52]).unwrap();
        assert!(t[0] >= 0. && t[1] >= 0. && t[3] <= 600., "{t:?}");
    }

    #[test]
    fn sem_paginas_nao_quebra() {
        let mut v = Vista::default();
        v.redimensiona(100., 100.);
        v.rola(5., 5.);
        v.vai(3, 0.5);
        v.poe_zoom(2., 1., 1.);
        assert_eq!((v.atual(), v.visiveis(), v.vizinha(0, 1)), (0, 0..0, 0));
        assert!(v.no_papel(1., 1., true).is_none());
    }
}
