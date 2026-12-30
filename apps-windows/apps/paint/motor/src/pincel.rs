//! Pincéis. Cada traço acumula uma máscara de cobertura (0–255) e é misturado sobre a imagem
//! original, então passar duas vezes no mesmo lugar não escurece um traço transparente.

use crate::img::{apaga, diferenca, mistura, sobre};
use crate::{Img, Px, Ret, por_linha_area};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pincel {
    Pincel,
    Caligrafia1,
    Caligrafia2,
    Spray,
    Oleo,
    Giz,
    Marcador,
    LapisNatural,
    Aquarela,
}

impl Pincel {
    pub const TODOS: [Pincel; 9] = [
        Pincel::Pincel,
        Pincel::Caligrafia1,
        Pincel::Caligrafia2,
        Pincel::Spray,
        Pincel::Oleo,
        Pincel::Giz,
        Pincel::Marcador,
        Pincel::LapisNatural,
        Pincel::Aquarela,
    ];
    pub fn nome(self) -> &'static str {
        match self {
            Pincel::Pincel => "Pincel",
            Pincel::Caligrafia1 => "Pincel de caligrafia",
            Pincel::Caligrafia2 => "Caneta de caligrafia",
            Pincel::Spray => "Spray",
            Pincel::Oleo => "Pincel a óleo",
            Pincel::Giz => "Giz de cera",
            Pincel::Marcador => "Marcador",
            Pincel::LapisNatural => "Lápis natural",
            Pincel::Aquarela => "Pincel de aquarela",
        }
    }
}

/// O que o traço faz com a imagem.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ponta {
    /// Lápis: borda seca, sem antisserrilhado.
    Lapis,
    Pincel(Pincel),
    /// Borracha: deixa a camada transparente.
    Borracha,
    /// Borracha que pinta com uma cor (Paint clássico).
    BorrachaCor,
    /// Borracha com o botão direito: só troca a cor dada pela cor do traço.
    Troca(Px),
}

// ------------------------------------------------------------ textura

fn acaso(x: i32, y: i32, s: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ s.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2545_F491);
    h ^= h >> 13;
    h = h.wrapping_mul(0x9E37_79B1);
    h ^ (h >> 16)
}

/// Ruído suave de 0 a 1.
fn ruido(x: f32, y: f32, s: u32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (ix, iy) = (fx as i32, fy as i32);
    let k = |t: f32| t * t * (3. - 2. * t);
    let (tx, ty) = (k(x - fx), k(y - fy));
    let v = |dx, dy| (acaso(ix + dx, iy + dy, s) & 0xFFFF) as f32 / 65535.;
    let a = v(0, 0) + (v(1, 0) - v(0, 0)) * tx;
    let b = v(0, 1) + (v(1, 1) - v(0, 1)) * tx;
    a + (b - a) * ty
}

fn degrau(a: f32, b: f32, v: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Material presa ao papel: o mesmo ponto da imagem tem sempre o mesmo grão. 0 a 1.
pub fn material(p: Pincel, x: i32, y: i32) -> f32 {
    let (fx, fy) = (x as f32, y as f32);
    match p {
        Pincel::Giz => {
            let g = ruido(fx / 1.7, fy / 1.7, 1) * 0.65 + ruido(fx / 4.5, fy / 4.5, 2) * 0.35;
            degrau(0.30, 0.52, g)
        }
        Pincel::Marcador => 0.62,
        Pincel::Oleo => {
            let (u, v) = (fx * 0.94 + fy * 0.34, fy * 0.94 - fx * 0.34);
            0.62 + 0.38 * ruido(u / 34., v / 2.2, 3)
        }
        Pincel::LapisNatural => 0.18 + 0.72 * ruido(fx / 1.25, fy / 1.25, 4),
        Pincel::Aquarela => 0.34 + 0.26 * ruido(fx / 26., fy / 26., 5) + 0.06 * ruido(fx / 3., fy / 3., 6),
        _ => 1.,
    }
}

// ------------------------------------------------------------ traço

/// Cópia da imagem original, feita por pedaços só onde o traço passa.
struct Base {
    px: Vec<Px>,
    tem: Vec<bool>,
    nx: i32,
}
const TB: i32 = 64;

pub struct Traco {
    pub ponta: Ponta,
    cor: Px,
    raio: f32,
    opac: u8,
    w: i32,
    h: i32,
    mask: Vec<u8>,
    base: Base,
    /// Último ponto recebido e último ponto desenhado (o traço é suavizado entre pontos médios).
    ult: Option<(f32, f32)>,
    fim: (f32, f32),
    semente: u32,
    cerdas: Vec<(f32, f32, f32, f32)>,
}

impl Traco {
    pub fn novo(ponta: Ponta, cor: Px, tam: f32, opac: u8, w: i32, h: i32, semente: u32) -> Traco {
        let n = w as usize * h as usize;
        let nx = (w + TB - 1) / TB;
        let raio = (tam / 2.).max(0.5);
        let mut t = Traco {
            ponta,
            cor,
            raio,
            opac,
            w,
            h,
            mask: vec![0; n],
            base: Base { px: vec![[0; 4]; n], tem: vec![false; (nx * ((h + TB - 1) / TB)) as usize], nx },
            ult: None,
            fim: (0., 0.),
            semente: semente | 1,
            cerdas: Vec::new(),
        };
        if ponta == Ponta::Pincel(Pincel::Oleo) {
            // Cerdas espalhadas no disco: posição, grossura e carga de tinta de cada uma.
            let q = (raio * raio * 0.35).clamp(5., 90.) as i32;
            for i in 0..q {
                let r = ((i as f32 + 0.5) / q as f32).sqrt() * raio * 0.88;
                let a = i as f32 * 2.399_963;
                let g = (raio * 0.16).max(0.7) * (0.7 + t.sorte() * 0.6);
                let carga = 0.45 + t.sorte() * 0.55;
                t.cerdas.push((r * a.cos(), r * a.sin(), g, carga));
            }
        }
        t
    }

    fn sorte(&mut self) -> f32 {
        let s = &mut self.semente;
        *s ^= *s << 13;
        *s ^= *s >> 17;
        *s ^= *s << 5;
        (*s >> 8) as f32 / (1 << 24) as f32
    }

    fn garante_base(&mut self, img: &Img, r: Ret) {
        for ty in r.y0 / TB..(r.y1 + TB - 1) / TB {
            for tx in r.x0 / TB..(r.x1 + TB - 1) / TB {
                let i = (ty * self.base.nx + tx) as usize;
                if std::mem::replace(&mut self.base.tem[i], true) {
                    continue;
                }
                let t = Ret::novo(tx * TB, ty * TB, TB, TB).corta(img.ret());
                for y in t.y0..t.y1 {
                    let a = img.i(t.x0, y);
                    let b = a + t.w() as usize;
                    self.base.px[a..b].copy_from_slice(&img.px[a..b]);
                }
            }
        }
    }

    /// Soma na máscara (pelo máximo) uma forma alongada de `a` até `b`. `cob(dx, dy, x, y)` recebe
    /// o vetor do ponto mais perto do eixo até o centro do pixel.
    fn varre(&mut self, a: (f32, f32), b: (f32, f32), alcance: f32, cob: impl Fn(f32, f32, i32, i32) -> f32 + Sync) -> Ret {
        let r = Ret::de_pontos([a, b], alcance + 1.).corta(Ret::novo(0, 0, self.w, self.h));
        if r.vazio() {
            return r;
        }
        let (vx, vy) = (b.0 - a.0, b.1 - a.1);
        let q = vx * vx + vy * vy;
        let w = self.w as usize;
        por_linha_area(&mut self.mask[r.y0 as usize * w..r.y1 as usize * w], w, r.area(), |dy, l| {
            let y = r.y0 + dy as i32;
            let py = y as f32 + 0.5;
            // Trecho do eixo que alcança esta linha, para não varrer a caixa inteira na diagonal.
            let al = alcance + 1.;
            let (t0, t1) = if vy.abs() < 1e-3 {
                (0., 1.)
            } else {
                let (u, v) = ((py - al - a.1) / vy, (py + al - a.1) / vy);
                (u.min(v).clamp(0., 1.), u.max(v).clamp(0., 1.))
            };
            let (xa, xb) = (a.0 + vx * t0, a.0 + vx * t1);
            let x0 = ((xa.min(xb) - al).floor() as i32).max(r.x0);
            let x1 = ((xa.max(xb) + al).ceil() as i32).min(r.x1);
            for x in x0..x1 {
                let px = x as f32 + 0.5;
                let t = if q > 0. { (((px - a.0) * vx + (py - a.1) * vy) / q).clamp(0., 1.) } else { 0. };
                let c = cob(px - a.0 - vx * t, py - a.1 - vy * t, x, y);
                if c > 0. {
                    let m = &mut l[x as usize];
                    *m = (*m).max((c * 255. + 0.5) as u8);
                }
            }
        });
        r
    }

    fn segmento(&mut self, a: (f32, f32), b: (f32, f32)) -> Ret {
        let r = self.raio;
        let duro = |dx: f32, dy: f32| (r + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0., 1.);
        match self.ponta {
            Ponta::Lapis | Ponta::Borracha | Ponta::BorrachaCor | Ponta::Troca(_) => {
                if self.ponta == Ponta::Lapis && r <= 0.75 {
                    return self.pixel_a_pixel(a, b);
                }
                if self.ponta == Ponta::Lapis {
                    self.varre(a, b, r, |dx, dy, _, _| if dx * dx + dy * dy <= r * r { 1. } else { 0. })
                } else {
                    // Borracha quadrada, como a do Paint: varre um quadrado ao longo do traço.
                    let n = (a.0 - b.0).abs().max((a.1 - b.1).abs()).ceil().max(1.) as i32;
                    let mut tudo = Ret::VAZIO;
                    for i in 0..=n {
                        let t = i as f32 / n as f32;
                        let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                        let lado = (r * 2.).round().max(1.) as i32;
                        let q = Ret::novo((x - r).round() as i32, (y - r).round() as i32, lado, lado).corta(Ret::novo(0, 0, self.w, self.h));
                        for ly in q.y0..q.y1 {
                            let k = (ly * self.w) as usize;
                            self.mask[k + q.x0 as usize..k + q.x1 as usize].fill(255);
                        }
                        tudo = tudo.une(q);
                    }
                    tudo
                }
            }
            Ponta::Pincel(p) => match p {
                Pincel::Pincel => self.varre(a, b, r, |dx, dy, _, _| duro(dx, dy)),
                Pincel::Marcador | Pincel::Giz => self.varre(a, b, r, |dx, dy, x, y| duro(dx, dy) * material(p, x, y)),
                Pincel::LapisNatural => self.varre(a, b, r, |dx, dy, x, y| {
                    let d = (dx * dx + dy * dy).sqrt() / (r + 0.5);
                    (1. - degrau(0.55, 1., d)) * material(p, x, y)
                }),
                Pincel::Aquarela => self.varre(a, b, r, |dx, dy, x, y| {
                    // Borda macia e irregular, com o pigmento acumulado perto dela.
                    let d = (dx * dx + dy * dy).sqrt() / (r + 0.5) + (ruido(x as f32 / 7., y as f32 / 7., 9) - 0.5) * 0.16;
                    let corpo = 1. - degrau(0.86, 1., d);
                    corpo * (material(p, x, y) + 0.12 * degrau(0.6, 0.88, d))
                }),
                Pincel::Caligrafia1 | Pincel::Caligrafia2 => {
                    // Ponta chata a 45° (1: "/", 2: "\"): pontos a até `fino` do paralelogramo varrido.
                    let s = if p == Pincel::Caligrafia1 { -1. } else { 1. };
                    let fino = (r * 0.14).max(0.6);
                    let n = ((r - fino).max(0.) * std::f32::consts::FRAC_1_SQRT_2, s * (r - fino).max(0.) * std::f32::consts::FRAC_1_SQRT_2);
                    self.varre_chato(a, b, n, fino)
                }
                Pincel::Oleo => {
                    let mut t = Ret::VAZIO;
                    for (ox, oy, g, carga) in self.cerdas.clone() {
                        let (a, b) = ((a.0 + ox, a.1 + oy), (b.0 + ox, b.1 + oy));
                        t = t.une(self.varre(a, b, g, |dx, dy, x, y| {
                            (g + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0., 1.) * carga * (0.8 + 0.2 * material(Pincel::Oleo, x, y))
                        }));
                    }
                    t
                }
                Pincel::Spray => self.borrifa(b),
            },
        }
    }

    fn varre_chato(&mut self, a: (f32, f32), b: (f32, f32), n: (f32, f32), fino: f32) -> Ret {
        let q = [(a.0 - n.0, a.1 - n.1), (a.0 + n.0, a.1 + n.1), (b.0 + n.0, b.1 + n.1), (b.0 - n.0, b.1 - n.1)];
        let r = Ret::de_pontos(q, fino + 1.).corta(Ret::novo(0, 0, self.w, self.h));
        let w = self.w as usize;
        if r.vazio() {
            return r;
        }
        por_linha_area(&mut self.mask[r.y0 as usize * w..r.y1 as usize * w], w, r.area(), |dy, l| {
            let py = (r.y0 + dy as i32) as f32 + 0.5;
            for x in r.x0..r.x1 {
                let d = dist_poligono(x as f32 + 0.5, py, &q);
                let c = (fino + 0.5 - d).clamp(0., 1.);
                let m = &mut l[x as usize];
                *m = (*m).max((c * 255. + 0.5) as u8);
            }
        });
        r
    }

    /// Uma rajada de gotas em volta do ponto.
    fn borrifa(&mut self, p: (f32, f32)) -> Ret {
        let raio = self.raio.max(2.);
        let n = (raio * 1.6).clamp(6., 400.) as i32;
        let mut t = Ret::VAZIO;
        for _ in 0..n {
            let (r, a) = (self.sorte().sqrt() * raio, self.sorte() * std::f32::consts::TAU);
            let (x, y) = ((p.0 + r * a.cos()).floor() as i32, (p.1 + r * a.sin()).floor() as i32);
            if x >= 0 && y >= 0 && x < self.w && y < self.h {
                self.mask[(y * self.w + x) as usize] = 255;
                t = t.une(Ret::novo(x, y, 1, 1));
            }
        }
        t
    }

    /// Lápis de 1 px: Bresenham.
    fn pixel_a_pixel(&mut self, a: (f32, f32), b: (f32, f32)) -> Ret {
        let (mut x, mut y) = (a.0.floor() as i32, a.1.floor() as i32);
        let (x1, y1) = (b.0.floor() as i32, b.1.floor() as i32);
        let (dx, dy) = ((x1 - x).abs(), -(y1 - y).abs());
        let (sx, sy) = ((x1 - x).signum(), (y1 - y).signum());
        let mut e = dx + dy;
        let mut r = Ret::VAZIO;
        loop {
            if x >= 0 && y >= 0 && x < self.w && y < self.h {
                self.mask[y as usize * self.w as usize + x as usize] = 255;
                r = r.une(Ret::novo(x, y, 1, 1));
            }
            if x == x1 && y == y1 {
                return r;
            }
            let e2 = 2 * e;
            if e2 >= dy {
                e += dy;
                x += sx;
            }
            if e2 <= dx {
                e += dx;
                y += sy;
            }
        }
    }

    fn aplica(&mut self, img: &mut Img, r: Ret) -> Ret {
        if r.vazio() {
            return r;
        }
        self.garante_base(img, r);
        let w = self.w as usize;
        let (mask, base, cor, ponta) = (&self.mask, &self.base.px, self.cor, self.ponta);
        // Força do traço: tabela pequena no lugar de uma conta por pixel.
        let forca: Vec<u8> = (0..256u32).map(|m| crate::img::mul(m, self.opac as u32) as u8).collect();
        let ini = r.y0 as usize * w;
        por_linha_area(&mut img.px[ini..r.y1 as usize * w], w, r.area(), |dy, l| {
            for x in r.x0 as usize..r.x1 as usize {
                let i = ini + dy * w + x;
                if mask[i] == 0 {
                    continue;
                }
                let f = forca[mask[i] as usize];
                l[x] = match ponta {
                    Ponta::Borracha => apaga(base[i], f),
                    Ponta::BorrachaCor => mistura(base[i], cor, f),
                    Ponta::Troca(de) => {
                        if diferenca(base[i], de) <= 8 { mistura(base[i], cor, f) } else { base[i] }
                    }
                    _ => sobre(base[i], cor, f),
                };
            }
        });
        r
    }

    fn suave(&self) -> bool {
        matches!(self.ponta, Ponta::Pincel(p) if p != Pincel::Spray)
    }

    /// Novo ponto do ponteiro (coordenadas da imagem). Devolve a área alterada.
    pub fn ponto(&mut self, img: &mut Img, x: f32, y: f32) -> Ret {
        let p = (x, y);
        let r = match self.ult {
            None => {
                self.fim = p;
                self.segmento(p, p)
            }
            Some(u) if u == p => Ret::VAZIO,
            Some(u) if self.suave() => {
                // Curva do último ponto médio até o próximo, puxada pelo ponto do meio.
                let m = ((u.0 + x) / 2., (u.1 + y) / 2.);
                let de = self.fim;
                self.fim = m;
                self.curva(de, u, m)
            }
            Some(u) => {
                self.fim = p;
                self.segmento(u, p)
            }
        };
        self.ult = Some(p);
        self.aplica(img, r)
    }

    fn curva(&mut self, a: (f32, f32), c: (f32, f32), b: (f32, f32)) -> Ret {
        let comp = (c.0 - a.0).hypot(c.1 - a.1) + (b.0 - c.0).hypot(b.1 - c.1);
        let n = (comp / 3.).ceil().clamp(1., 24.) as i32;
        let mut ant = a;
        let mut r = Ret::VAZIO;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let u = 1. - t;
            let p = (u * u * a.0 + 2. * u * t * c.0 + t * t * b.0, u * u * a.1 + 2. * u * t * c.1 + t * t * b.1);
            r = r.une(self.segmento(ant, p));
            ant = p;
        }
        r
    }

    /// Fecha o traço no último ponto recebido.
    pub fn termina(&mut self, img: &mut Img) -> Ret {
        match self.ult {
            Some(u) if self.suave() && u != self.fim => {
                let r = self.segmento(self.fim, u);
                self.fim = u;
                self.aplica(img, r)
            }
            _ => Ret::VAZIO,
        }
    }

    /// O spray continua saindo com o botão apertado e o ponteiro parado.
    pub fn e_spray(&self) -> bool {
        self.ponta == Ponta::Pincel(Pincel::Spray)
    }
    pub fn jato(&mut self, img: &mut Img) -> Ret {
        let Some(p) = self.ult else { return Ret::VAZIO };
        let r = self.borrifa(p);
        self.aplica(img, r)
    }
}

/// Distância de um ponto a um quadrilátero convexo (0 por dentro).
fn dist_poligono(x: f32, y: f32, q: &[(f32, f32); 4]) -> f32 {
    let (mut pos, mut neg, mut d2) = (false, false, f32::MAX);
    let mut j = 3;
    for i in 0..4 {
        let (a, b) = (q[j], q[i]);
        let (vx, vy) = (b.0 - a.0, b.1 - a.1);
        let c = vx * (y - a.1) - vy * (x - a.0);
        pos |= c > 0.;
        neg |= c < 0.;
        let n = vx * vx + vy * vy;
        let t = if n > 0. { (((x - a.0) * vx + (y - a.1) * vy) / n).clamp(0., 1.) } else { 0. };
        let (ex, ey) = (x - a.0 - vx * t, y - a.1 - vy * t);
        d2 = d2.min(ex * ex + ey * ey);
        j = i;
    }
    // Quadrilátero degenerado (parado, ou andando na direção da ponta) não tem lado de dentro.
    if pos != neg { 0. } else { d2.sqrt() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::img::{BRANCO, NADA, PRETO};

    fn risca(ponta: Ponta, tam: f32, opac: u8, pts: &[(f32, f32)]) -> (Img, Ret) {
        let mut i = Img::nova(100, 100, BRANCO);
        let mut t = Traco::novo(ponta, PRETO, tam, opac, 100, 100, 42);
        let mut r = Ret::VAZIO;
        for p in pts {
            r = r.une(t.ponto(&mut i, p.0, p.1));
        }
        r = r.une(t.termina(&mut i));
        (i, r)
    }

    #[test]
    fn lapis_de_um_pixel() {
        let (i, r) = risca(Ponta::Lapis, 1., 255, &[(10.5, 20.5), (30.5, 20.5)]);
        assert_eq!(r, Ret::novo(10, 20, 21, 1));
        assert_eq!(i.px.iter().filter(|p| **p == PRETO).count(), 21);
        assert_eq!(i.px.iter().filter(|p| **p == BRANCO).count(), 10000 - 21);
    }

    #[test]
    fn pincel_tem_borda_suave_e_centro_cheio() {
        let (i, r) = risca(Ponta::Pincel(Pincel::Pincel), 10., 255, &[(20., 50.), (50., 53.), (80., 50.)]);
        assert_eq!(i.em(50, 51), PRETO);
        assert_eq!(i.em(20, 50), PRETO);
        assert_eq!(i.em(79, 50), PRETO);
        assert!(i.px.iter().any(|p| p[0] > 20 && p[0] < 235));
        assert_eq!(i.em(50, 30), BRANCO);
        // nada fora da área informada
        for y in 0..100 {
            for x in 0..100 {
                assert!(r.contem(x, y) || i.em(x, y) == BRANCO);
            }
        }
        // sem emendas escuras/claras no eixo
        assert!((25..75).all(|x| i.em(x, 51) == PRETO));
    }

    #[test]
    fn opacidade_nao_acumula_no_mesmo_traco() {
        let (i, _) = risca(Ponta::Pincel(Pincel::Pincel), 10., 128, &[(20., 50.), (80., 50.), (20., 50.), (80., 50.)]);
        assert!((i.em(50, 50)[0] as i32 - 127).abs() <= 1);
    }

    #[test]
    fn todos_os_pinceis_desenham() {
        for p in Pincel::TODOS {
            for tam in [1., 5., 40.] {
                let (i, r) = risca(Ponta::Pincel(p), tam, 255, &[(20., 30.), (40., 60.), (80., 50.)]);
                let n = i.px.iter().filter(|p| **p != BRANCO).count();
                assert!(n > 5, "{p:?} {tam}: {n}");
                for y in 0..100 {
                    for x in 0..100 {
                        assert!(r.contem(x, y) || i.em(x, y) == BRANCO, "{p:?} fora da área");
                    }
                }
            }
        }
    }

    #[test]
    fn caligrafia_e_fina_num_sentido_e_grossa_no_outro() {
        let conta = |p, a, b| risca(Ponta::Pincel(p), 20., 255, &[a, b]).0.px.iter().map(|p| 255 - p[0] as u32).sum::<u32>();
        // "/" andando na própria direção da ponta é fino; atravessado é grosso
        let (subindo, descendo) = (((30., 70.), (70., 30.)), ((30., 30.), (70., 70.)));
        assert!(conta(Pincel::Caligrafia1, descendo.0, descendo.1) > 3 * conta(Pincel::Caligrafia1, subindo.0, subindo.1));
        assert!(conta(Pincel::Caligrafia2, subindo.0, subindo.1) > 3 * conta(Pincel::Caligrafia2, descendo.0, descendo.1));
    }

    #[test]
    fn borrachas() {
        let mut i = Img::nova(20, 20, PRETO);
        let mut t = Traco::novo(Ponta::Borracha, BRANCO, 4., 255, 20, 20, 1);
        assert_eq!(t.ponto(&mut i, 10., 10.), Ret::novo(8, 8, 4, 4));
        assert_eq!(i.em(9, 9), NADA);
        assert_eq!(i.em(7, 9), PRETO);
        let mut i = Img::nova(20, 20, PRETO);
        i.preenche(Ret::novo(10, 0, 10, 20), [255, 0, 0, 255]);
        let mut t = Traco::novo(Ponta::Troca([255, 0, 0, 255]), BRANCO, 8., 255, 20, 20, 1);
        t.ponto(&mut i, 10., 10.);
        assert_eq!(i.em(9, 10), PRETO);
        assert_eq!(i.em(11, 10), BRANCO);
        let mut t = Traco::novo(Ponta::BorrachaCor, [0, 0, 255, 255], 8., 255, 20, 20, 1);
        t.ponto(&mut i, 2., 2.);
        assert_eq!(i.em(0, 0), [0, 0, 255, 255]);
    }

    #[test]
    fn spray_continua_parado() {
        let mut i = Img::nova(60, 60, BRANCO);
        let mut t = Traco::novo(Ponta::Pincel(Pincel::Spray), PRETO, 20., 255, 60, 60, 5);
        t.ponto(&mut i, 30., 30.);
        let n = |i: &Img| i.px.iter().filter(|p| **p == PRETO).count();
        let a = n(&i);
        for _ in 0..10 {
            t.jato(&mut i);
        }
        assert!(n(&i) > a * 3);
        for y in 0..60 {
            for x in 0..60i32 {
                if i.em(x, y) == PRETO {
                    assert!(((x - 30).pow(2) + (y - 30).pow(2)) <= 122);
                }
            }
        }
    }

    #[test]
    fn fora_da_tela_nao_quebra() {
        for p in Pincel::TODOS {
            risca(Ponta::Pincel(p), 30., 255, &[(-500., -500.), (5., 5.), (1500., 200.), (50., -900.)]);
        }
        risca(Ponta::Lapis, 1., 255, &[(-50., -50.), (150., 120.)]);
        risca(Ponta::Borracha, 9., 255, &[(-50., -50.), (150., 120.)]);
    }
}
