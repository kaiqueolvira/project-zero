//! A edição como uma receita: nada é aplicado na foto até salvar. A mesma receita serve para a
//! prévia (imagem reduzida) e para o resultado em tamanho cheio.

use paint_motor::img::sobre;
use paint_motor::transforma::{amostra, espelha_h, gira90, gira180, gira270, luz};
use paint_motor::{Img, Px, Ret};
use std::sync::Arc;

// ------------------------------------------------------------ dados

pub const AJUSTES: [&str; 10] = ["Brilho", "Exposição", "Contraste", "Realces", "Sombras", "Vinheta", "Saturação", "Calor", "Matiz", "Nitidez"];
const BRILHO: usize = 0;
const EXPOSICAO: usize = 1;
const CONTRASTE: usize = 2;
const REALCES: usize = 3;
const SOMBRAS: usize = 4;
const VINHETA: usize = 5;
const SATURACAO: usize = 6;
const CALOR: usize = 7;
const MATIZ: usize = 8;
pub const NITIDEZ: usize = 9;

#[derive(Clone, Debug, PartialEq)]
pub struct Risco {
    pub marcador: bool,
    pub cor: [u8; 3],
    /// Fração do maior lado da foto.
    pub espessura: f32,
    /// Pontos na foto original, de 0 a 1.
    pub pontos: Vec<[f32; 2]>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Receita {
    /// Voltas de 90° no sentido horário, depois de espelhar.
    pub quartos: u8,
    pub espelhada: bool,
    /// Graus, de -45 a 45, no sentido horário.
    pub angulo: f32,
    /// x0, y0, x1, y1 de 0 a 1 no quadro já girado e endireitado.
    pub corte: [f32; 4],
    /// De -100 a 100.
    pub ajustes: [f32; 10],
    pub filtro: usize,
    pub forca: f32,
    pub riscos: Arc<Vec<Risco>>,
}

impl Default for Receita {
    fn default() -> Self {
        Receita { quartos: 0, espelhada: false, angulo: 0., corte: TUDO, ajustes: [0.; 10], filtro: 0, forca: 100., riscos: Arc::default() }
    }
}
pub const TUDO: [f32; 4] = [0., 0., 1., 1.];

/// Transformação afim: (x, y) → (a·x + b·y + e, c·x + d·y + f).
#[derive(Clone, Copy, Debug)]
pub struct Afim([f32; 6]);
impl Afim {
    pub fn em(&self, x: f32, y: f32) -> (f32, f32) {
        let [a, b, c, d, e, f] = self.0;
        (a * x + b * y + e, c * x + d * y + f)
    }
    fn inversa(&self) -> Afim {
        let [a, b, c, d, e, f] = self.0;
        let k = 1. / (a * d - b * c);
        let (a, b, c, d) = (d * k, -b * k, -c * k, a * k);
        Afim([a, b, c, d, -(a * e + b * f), -(c * e + d * f)])
    }
}

impl Receita {
    pub fn girar(&mut self) {
        self.quartos = (self.quartos + 1) % 4;
        let [x0, y0, x1, y1] = self.corte;
        self.corte = [1. - y1, x0, 1. - y0, x1];
    }
    pub fn girar_esquerda(&mut self) {
        (0..3).for_each(|_| self.girar());
    }
    /// Espelha o que se vê, da esquerda para a direita ou de cima para baixo.
    pub fn espelhar(&mut self, vertical: bool) {
        self.espelhada = !self.espelhada;
        self.quartos = (if vertical { 6 - self.quartos } else { 4 - self.quartos }) % 4;
        self.angulo = -self.angulo;
        let [x0, y0, x1, y1] = self.corte;
        self.corte = if vertical { [x0, 1. - y1, x1, 1. - y0] } else { [1. - x1, y0, 1. - x0, y1] };
    }
    /// Tamanho do quadro antes do corte. Ao endireitar, ele encolhe para não sobrar canto vazio.
    pub fn quadro(&self, w: i32, h: i32) -> (f32, f32) {
        let (w, h) = if self.quartos % 2 == 1 { (h as f32, w as f32) } else { (w as f32, h as f32) };
        let (s, c) = self.angulo.to_radians().sin_cos();
        let (s, c) = (s.abs(), c.abs());
        let k = ((w * c + h * s) / w).max((w * s + h * c) / h).max(1.);
        (w / k, h / k)
    }
    /// Tamanho em px do resultado.
    pub fn saida(&self, w: i32, h: i32) -> (i32, i32) {
        let (qw, qh) = self.quadro(w, h);
        let [x0, y0, x1, y1] = self.corte;
        (((qw * (x1 - x0)).round() as i32).max(1), ((qh * (y1 - y0)).round() as i32).max(1))
    }
    /// Do resultado (px) para a foto original (px).
    pub fn mapa(&self, w: i32, h: i32, recorta: bool) -> Afim {
        let (qw, qh) = self.quadro(w, h);
        let c = if recorta { self.corte } else { TUDO };
        let (s, k) = self.angulo.to_radians().sin_cos();
        let (w, h) = (w as f32, h as f32);
        let g = |x: f32, y: f32| {
            // centro do quadro na origem, desfaz o endireitar, depois os quartos e o espelho
            let (x, y) = (x + c[0] * qw - qw / 2., y + c[1] * qh - qh / 2.);
            let (x, y) = (k * x + s * y, -s * x + k * y);
            let (x, y) = match self.quartos % 4 {
                0 => (x, y),
                1 => (y, -x),
                2 => (-x, -y),
                _ => (-y, x),
            };
            (if self.espelhada { -x } else { x } + w / 2., y + h / 2.)
        };
        let (o, x, y) = (g(0., 0.), g(1., 0.), g(0., 1.));
        Afim([x.0 - o.0, y.0 - o.0, x.1 - o.1, y.1 - o.1, o.0, o.1])
    }
    /// Muda a cor? (Se não, a conta por pixel nem roda.)
    fn mexe_na_cor(&self) -> bool {
        self.ajustes.iter().any(|a| *a != 0.) || (self.filtro > 0 && self.forca > 0.)
    }
    pub fn so_girou(&self) -> bool {
        !self.espelhada && *self == Receita { quartos: self.quartos, ..Default::default() }
    }
}

// ------------------------------------------------------------ filtros

struct Filtro {
    nome: &'static str,
    satura: f32,
    contraste: f32,
    /// Multiplicador de cada canal.
    ganho: [f32; 3],
    /// Cor somada nas sombras e nas luzes.
    sombra: [f32; 3],
    luz: [f32; 3],
}
const fn f(nome: &'static str, satura: f32, contraste: f32, ganho: [f32; 3], sombra: [f32; 3], luz: [f32; 3]) -> Filtro {
    Filtro { nome, satura, contraste, ganho, sombra, luz }
}
const N3: [f32; 3] = [0.; 3];
const U3: [f32; 3] = [1.; 3];
static FILTROS: [Filtro; 13] = [
    f("Original", 1., 0., U3, N3, N3),
    f("Vívido", 1.45, 0.22, U3, N3, N3),
    f("Quente", 1.12, 0.05, [1.10, 1.02, 0.84], N3, [0.03, 0.01, 0.]),
    f("Frio", 1.02, 0.05, [0.88, 1.0, 1.14], [0., 0.01, 0.04], N3),
    f("Suave", 0.86, -0.18, [1.03, 1.0, 1.0], [0.06, 0.05, 0.06], N3),
    f("Filme", 0.90, 0.12, [1.04, 1.0, 0.94], [0.02, 0.05, 0.07], [0.02, 0., -0.05]),
    f("Desbotado", 0.70, -0.25, [1.02, 1.0, 0.95], [0.12, 0.11, 0.13], [-0.03, -0.03, -0.06]),
    f("Dourado", 1.05, 0.08, [1.12, 1.03, 0.72], [0.04, 0.02, 0.], [0.03, 0.02, -0.04]),
    f("Crepúsculo", 1.08, 0.12, [1.08, 0.92, 1.10], [0.04, 0., 0.10], [0.03, 0., 0.]),
    f("Sépia", 0., 0.02, [1.08, 0.95, 0.76], [0.05, 0.03, 0.], [0., 0., -0.02]),
    f("Preto e branco", 0., 0.05, U3, N3, N3),
    f("Noir", 0., 0.55, U3, N3, N3),
    f("Prata", 0., -0.12, [0.99, 1.0, 1.03], [0.07, 0.07, 0.08], N3),
];
pub fn filtros() -> impl Iterator<Item = &'static str> {
    FILTROS.iter().map(|f| f.nome)
}

fn luma(p: [f32; 3]) -> f32 {
    0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2]
}
fn curva(v: f32, c: f32) -> f32 {
    if c >= 0. { v + c * 2.6 * (v - 0.5) * v * (1. - v) * 2. } else { 0.5 + (v - 0.5) * (1. + c * 0.7) }
}
fn filtra(p: [f32; 3], f: &Filtro) -> [f32; 3] {
    let l = luma(p);
    std::array::from_fn(|c| {
        let v = (l + (p[c] - l) * f.satura) * f.ganho[c];
        let v = curva(v.clamp(0., 1.), f.contraste);
        v + f.sombra[c] * (1. - l) + f.luz[c] * l
    })
}

fn degrau(a: f32, b: f32, v: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// ------------------------------------------------------------ conta

/// Divide as linhas entre as threads quando compensa.
fn por_linha(px: &mut [Px], w: usize, f: impl Fn(usize, &mut [Px]) + Sync) {
    if w == 0 || px.is_empty() {
        return;
    }
    let n = if px.len() < 60_000 { 1 } else { std::thread::available_parallelism().map_or(1, |n| n.get()).min(8) };
    let faixa = (px.len() / w).div_ceil(n).max(1);
    std::thread::scope(|s| {
        for (k, pedaco) in px.chunks_mut(faixa * w).enumerate() {
            let f = &f;
            let mut faz = move || pedaco.chunks_mut(w).enumerate().for_each(|(y, l)| f(k * faixa + y, l));
            if n == 1 { faz() } else { drop(s.spawn(faz)) }
        }
    });
}

fn geometria(b: &Img, r: &Receita, recorta: bool) -> Img {
    if r.angulo.abs() < 0.01 {
        let mut i = match (r.quartos % 4, r.espelhada) {
            (0, false) => None,
            (q, e) => {
                let m;
                let b = if e {
                    m = espelha_h(b);
                    &m
                } else {
                    b
                };
                Some(match q {
                    1 => gira90(b),
                    2 => gira180(b),
                    3 => gira270(b),
                    _ => b.clone(),
                })
            }
        };
        if recorta && r.corte != TUDO {
            let i = i.as_ref().unwrap_or(b);
            let (w, h) = r.saida(b.w, b.h);
            let x = ((r.corte[0] * i.w as f32).round() as i32).clamp(0, (i.w - w).max(0));
            let y = ((r.corte[1] * i.h as f32).round() as i32).clamp(0, (i.h - h).max(0));
            return i.recorte(Ret::novo(x, y, w.min(i.w), h.min(i.h)));
        }
        return i.take().unwrap_or_else(|| b.clone());
    }
    let (w, h) = if recorta { r.saida(b.w, b.h) } else { Receita { corte: TUDO, ..r.clone() }.saida(b.w, b.h) };
    let m = r.mapa(b.w, b.h, recorta);
    let mut n = Img::nova(w, h, [0; 4]);
    let (mx, my) = (b.w as f32 - 0.5, b.h as f32 - 0.5);
    por_linha(&mut n.px, w as usize, |y, l| {
        for (x, p) in l.iter_mut().enumerate() {
            let (sx, sy) = m.em(x as f32 + 0.5, y as f32 + 0.5);
            *p = amostra(b, sx.clamp(0.5, mx), sy.clamp(0.5, my));
        }
    });
    n
}

fn afia(i: &mut Img, forca: f32) {
    let (w, h) = (i.w, i.h);
    let o: Vec<u8> = i.px.iter().map(|p| luz(*p) as u8).collect();
    let em = |x: i32, y: i32| o[(y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize] as i32;
    por_linha(&mut i.px, w as usize, |y, l| {
        let y = y as i32;
        for (x, p) in l.iter_mut().enumerate() {
            let x = x as i32;
            let mut s = 0;
            for (dy, k) in [(-1, 1), (0, 2), (1, 1)] {
                s += k * (em(x - 1, y + dy) + 2 * em(x, y + dy) + em(x + 1, y + dy));
            }
            let d = (em(x, y) as f32 - s as f32 / 16.) * forca;
            for c in &mut p[..3] {
                *c = (*c as f32 + d).round().clamp(0., 255.) as u8;
            }
        }
    });
}

fn cores(i: &mut Img, r: &Receita) {
    let a = r.ajustes.map(|v| (v / 100.).clamp(-1., 1.));
    let ganho = 2f32.powf(a[EXPOSICAO] * 0.9);
    let gama = 2f32.powf(-a[BRILHO]);
    let (t, m) = (a[CALOR], a[MATIZ]);
    let canal = [1. + 0.18 * t + 0.07 * m, 1. + 0.02 * t - 0.14 * m, 1. - 0.22 * t + 0.07 * m];
    // O que só depende do valor do canal cabe numa tabela.
    let tab: [[f32; 256]; 3] = std::array::from_fn(|c| {
        std::array::from_fn(|v| {
            let v = (v as f32 / 255. * canal[c] * ganho).clamp(0., 1.);
            curva(v.powf(gama), a[CONTRASTE])
        })
    });
    let (hi, so, sat, vin) = (a[REALCES], a[SOMBRAS], 1. + a[SATURACAO], a[VINHETA]);
    let (fil, forca) = (&FILTROS[r.filtro.min(FILTROS.len() - 1)], if r.filtro == 0 { 0. } else { (r.forca / 100.).clamp(0., 1.) });
    let (w, h) = (i.w as f32, i.h as f32);
    por_linha(&mut i.px, i.w as usize, |y, l| {
        let dy = (y as f32 + 0.5) / h * 2. - 1.;
        for (x, p) in l.iter_mut().enumerate() {
            let mut v: [f32; 3] = std::array::from_fn(|c| tab[c][p[c] as usize]);
            let lu = luma(v).clamp(0., 1.);
            if hi != 0. || so != 0. {
                let k = (1. + hi * 0.45 * lu * lu * lu) * (1. + so * 0.9 * (1. - lu).powi(3));
                v = v.map(|c| c * k);
            }
            if sat != 1. {
                let lu = luma(v);
                v = v.map(|c| lu + (c - lu) * sat);
            }
            if forca > 0. {
                let q = filtra(v.map(|c| c.clamp(0., 1.)), fil);
                v = std::array::from_fn(|c| v[c] + (q[c] - v[c]) * forca);
            }
            if vin != 0. {
                let dx = (x as f32 + 0.5) / w * 2. - 1.;
                let q = degrau(0.45, 1.45, (dx * dx + dy * dy).sqrt()) * vin.abs() * 0.9;
                v = v.map(|c| if vin > 0. { c * (1. - q) } else { c + (1. - c) * q });
            }
            for c in 0..3 {
                p[c] = (v[c] * 255.).round().clamp(0., 255.) as u8;
            }
        }
    });
}

/// Desenha um risco por cima. A máscara é única, então o marcador não escurece onde se cruza.
fn risca(i: &mut Img, r: &Risco, pts: &[(f32, f32)], raio: f32) {
    let raio = raio.max(0.5);
    let lim = |v: f32, m: i32| (v.clamp(-1e6, 1e6) as i32).clamp(0, m);
    let (x0, x1) = pts.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.0), b.max(p.0)));
    let (y0, y1) = pts.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
    let (x0, x1) = (lim(x0 - raio - 1., i.w), lim(x1 + raio + 2., i.w));
    let (y0, y1) = (lim(y0 - raio - 1., i.h), lim(y1 + raio + 2., i.h));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let w = (x1 - x0) as usize;
    let mut m = vec![0u8; w * (y1 - y0) as usize];
    let um = [pts[0], pts[0]];
    let segs: Vec<&[(f32, f32)]> = if pts.len() == 1 { vec![&um[..]] } else { pts.windows(2).collect() };
    for s in segs {
        let ((ax, ay), (bx, by)) = (s[0], s[1]);
        let (dx, dy) = (bx - ax, by - ay);
        let q = dx * dx + dy * dy;
        let (u0, u1) = (lim(ax.min(bx) - raio - 1., i.w).max(x0), lim(ax.max(bx) + raio + 2., i.w).min(x1));
        let (v0, v1) = (lim(ay.min(by) - raio - 1., i.h).max(y0), lim(ay.max(by) + raio + 2., i.h).min(y1));
        for y in v0..v1 {
            for x in u0..u1 {
                let (px, py) = (x as f32 + 0.5 - ax, y as f32 + 0.5 - ay);
                let t = if q > 0. { ((px * dx + py * dy) / q).clamp(0., 1.) } else { 0. };
                let d = ((px - t * dx).powi(2) + (py - t * dy).powi(2)).sqrt();
                let c = ((raio + 0.5 - d).clamp(0., 1.) * 255.) as u8;
                let k = &mut m[(y - y0) as usize * w + (x - x0) as usize];
                *k = (*k).max(c);
            }
        }
    }
    let forca = if r.marcador { 110 } else { 255 };
    let cor = [r.cor[0], r.cor[1], r.cor[2], 255];
    for (y, l) in m.chunks(w).enumerate() {
        for (p, c) in i.linha_mut(y0 + y as i32, x0, x1).iter_mut().zip(l) {
            if *c > 0 {
                *p = sobre(*p, cor, (*c as u32 * forca / 255) as u8);
            }
        }
    }
}

/// Aplica a receita. `recorta: false` mostra o quadro inteiro, para mexer no corte.
pub fn rende(b: &Img, r: &Receita, recorta: bool) -> Img {
    let mut i = geometria(b, r, recorta);
    if r.ajustes[NITIDEZ] != 0. {
        afia(&mut i, r.ajustes[NITIDEZ] / 100. * 2.);
    }
    if r.mexe_na_cor() {
        cores(&mut i, r);
    }
    if !r.riscos.is_empty() {
        let m = r.mapa(b.w, b.h, recorta).inversa();
        for k in r.riscos.iter().filter(|k| !k.pontos.is_empty()) {
            let pts: Vec<(f32, f32)> = k.pontos.iter().map(|p| m.em(p[0] * b.w as f32, p[1] * b.h as f32)).collect();
            risca(&mut i, k, &pts, k.espessura * b.w.max(b.h) as f32 / 2.);
        }
    }
    i
}

/// Risco que passa pelo ponto (0 a 1 na foto), do mais novo para o mais antigo.
pub fn risco_em(r: &Receita, p: [f32; 2], w: i32, h: i32) -> Option<usize> {
    let m = w.max(h) as f32;
    let e = |q: [f32; 2]| (q[0] * w as f32 / m, q[1] * h as f32 / m);
    let (px, py) = e(p);
    r.riscos.iter().enumerate().rev().find_map(|(i, k)| {
        let folga = k.espessura / 2. + 0.006;
        let toca = |a: [f32; 2], b: [f32; 2]| {
            let ((ax, ay), (bx, by)) = (e(a), e(b));
            let (dx, dy) = (bx - ax, by - ay);
            let q = dx * dx + dy * dy;
            let t = if q > 0. { (((px - ax) * dx + (py - ay) * dy) / q).clamp(0., 1.) } else { 0. };
            (px - ax - t * dx).hypot(py - ay - t * dy) <= folga
        };
        let v = &k.pontos;
        (v.len() == 1 && toca(v[0], v[0]) || v.windows(2).any(|s| toca(s[0], s[1]))).then_some(i)
    })
}

/// Ajuste automático pela distribuição de luz da foto. É só estatística: nada de IA.
pub fn automatico(i: &Img) -> [f32; 10] {
    let mut hist = [0u64; 256];
    i.px.iter().filter(|p| p[3] > 0).for_each(|p| hist[luz(*p) as usize & 255] += 1);
    let n: u64 = hist.iter().sum();
    let mut a = [0.; 10];
    if n == 0 {
        return a;
    }
    let corte = |f: f64| {
        let mut s = 0;
        hist.iter().position(|c| {
            s += c;
            s as f64 >= n as f64 * f
        })
    };
    let (lo, hi) = (corte(0.01).unwrap_or(0) as f32 / 255., corte(0.99).unwrap_or(255) as f32 / 255.);
    let media = (hist.iter().enumerate().map(|(v, c)| v as u64 * c).sum::<u64>() as f32 / n as f32 / 255.).clamp(0.02, 0.98);
    // Quase uma cor só (desenho, papel): mexer estraga.
    if hi - lo < 0.08 {
        return a;
    }
    let gama = 0.47f32.ln() / media.ln();
    a[BRILHO] = (-gama.log2() * 60.).clamp(-45., 45.).round();
    a[CONTRASTE] = ((1. - (hi - lo)) * 70.).clamp(0., 45.).round();
    a[SOMBRAS] = ((0.35 - media).max(0.) * 90.).round().min(30.);
    a[REALCES] = -((media - 0.6).max(0.) * 90.).round().min(30.);
    a[SATURACAO] = 8.;
    a
}

// ------------------------------------------------------------ corte

/// Largura ÷ altura de cada opção: livre, original, 1:1, 4:3, 3:2, 16:9, 9:16.
pub fn proporcao(k: i32, r: &Receita, w: i32, h: i32) -> Option<f32> {
    match k {
        1 => {
            let (w, h) = if r.quartos % 2 == 1 { (h, w) } else { (w, h) };
            Some(w as f32 / h as f32)
        }
        2 => Some(1.),
        3 => Some(4. / 3.),
        4 => Some(1.5),
        5 => Some(16. / 9.),
        6 => Some(9. / 16.),
        _ => None,
    }
}

/// O maior corte com a proporção `p` (já dividida pela do quadro), perto do centro do atual.
pub fn corte_com(c: [f32; 4], p: f32) -> [f32; 4] {
    let p = p.clamp(0.001, 1000.);
    let (w, h) = if p >= 1. { (1., 1. / p) } else { (p, 1.) };
    let (cx, cy) = ((c[0] + c[2]) / 2., (c[1] + c[3]) / 2.);
    let (x, y) = ((cx - w / 2.).clamp(0., 1. - w), (cy - h / 2.).clamp(0., 1. - h));
    [x, y, x + w, y + h]
}

/// Move uma alça. `hx`/`hy`: -1 começo, 0 nada, 1 fim; os dois em 0 movem o corte inteiro.
/// `prop` como em `corte_com`. `min` é o menor lado aceito (fração do quadro).
pub fn arrasta(c: [f32; 4], (hx, hy): (i32, i32), (dx, dy): (f32, f32), prop: Option<f32>, min: (f32, f32)) -> [f32; 4] {
    let [mut x0, mut y0, mut x1, mut y1] = c;
    let min = (min.0.clamp(0.001, 1.), min.1.clamp(0.001, 1.));
    if hx == 0 && hy == 0 {
        let (w, h) = (x1 - x0, y1 - y0);
        x0 = (x0 + dx).clamp(0., (1. - w).max(0.));
        y0 = (y0 + dy).clamp(0., (1. - h).max(0.));
        return [x0, y0, (x0 + w).min(1.), (y0 + h).min(1.)];
    }
    if hx < 0 { x0 = (x0 + dx).clamp(0., (x1 - min.0).max(0.)) }
    if hx > 0 { x1 = (x1 + dx).clamp((x0 + min.0).min(1.), 1.) }
    if hy < 0 { y0 = (y0 + dy).clamp(0., (y1 - min.1).max(0.)) }
    if hy > 0 { y1 = (y1 + dy).clamp((y0 + min.1).min(1.), 1.) }
    let Some(p) = prop else { return [x0, y0, x1, y1] };
    // Com proporção, o lado oposto (ou o meio, nas alças do meio) fica parado.
    let ancora = |h: i32, a: f32, b: f32| if h < 0 { b } else if h > 0 { a } else { (a + b) / 2. };
    let espaco = |h: i32, a: f32| if h < 0 { a } else if h > 0 { 1. - a } else { 2. * a.min(1. - a) };
    let (ax, ay) = (ancora(hx, c[0], c[2]), ancora(hy, c[1], c[3]));
    let pedida = if hx == 0 { (y1 - y0) * p } else if hy == 0 { x1 - x0 } else { (x1 - x0).max((y1 - y0) * p) };
    let w = pedida.max(min.0).max(min.1 * p).min(espaco(hx, ax)).min(espaco(hy, ay) * p);
    let h = w / p;
    let poe = |k: i32, a: f32, t: f32| if k < 0 { (a - t, a) } else if k > 0 { (a, a + t) } else { (a - t / 2., a + t / 2.) };
    let ((x0, x1), (y0, y1)) = (poe(hx, ax, w), poe(hy, ay, h));
    [x0.max(0.), y0.max(0.), x1.min(1.), y1.min(1.)]
}

// ------------------------------------------------------------ desfazer

pub struct Historico {
    passos: Vec<Receita>,
    pos: usize,
    pub atual: Receita,
}
impl Default for Historico {
    fn default() -> Self {
        Historico { passos: vec![Receita::default()], pos: 0, atual: Receita::default() }
    }
}
impl Historico {
    /// Guarda o estado atual como um passo, se mudou.
    pub fn marca(&mut self) -> bool {
        if self.atual == self.passos[self.pos] {
            return false;
        }
        self.passos.truncate(self.pos + 1);
        self.passos.push(self.atual.clone());
        if self.passos.len() > 300 {
            self.passos.remove(1);
        }
        self.pos = self.passos.len() - 1;
        true
    }
    pub fn pode(&self) -> (bool, bool) {
        (self.pos > 0, self.pos + 1 < self.passos.len())
    }
    pub fn anda(&mut self, frente: bool) -> bool {
        let (d, r) = self.pode();
        if !(if frente { r } else { d }) {
            return false;
        }
        if frente { self.pos += 1 } else { self.pos -= 1 }
        self.atual = self.passos[self.pos].clone();
        true
    }
    pub fn mudou(&self) -> bool {
        self.atual != Receita::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::teste::foto;

    fn com(f: impl FnOnce(&mut Receita)) -> Receita {
        let mut r = Receita::default();
        f(&mut r);
        r
    }

    #[test]
    fn receita_vazia_nao_muda_nada() {
        let i = foto(50, 30, 1);
        assert_eq!(rende(&i, &Receita::default(), true), i);
        assert!(Receita::default().so_girou());
    }

    #[test]
    fn girar_e_espelhar_o_que_se_ve() {
        use paint_motor::transforma::espelha_v;
        let i = foto(50, 30, 1);
        // qualquer sequência bate com fazer passo a passo na imagem
        for seq in 0..256 {
            let (mut r, mut e) = (Receita::default(), i.clone());
            for k in 0..4 {
                match (seq >> (2 * k)) & 3 {
                    0 => {
                        r.girar();
                        e = gira90(&e);
                    }
                    1 => {
                        r.girar_esquerda();
                        e = gira270(&e);
                    }
                    2 => {
                        r.espelhar(false);
                        e = espelha_h(&e);
                    }
                    _ => {
                        r.espelhar(true);
                        e = espelha_v(&e);
                    }
                }
            }
            assert_eq!(rende(&i, &r, true), e, "{seq:#x}");
            // e o mapa aponta para o mesmo pixel
            let m = r.mapa(i.w, i.h, true);
            for (x, y) in [(0, 0), (7, 3), (e.w - 1, e.h - 1)] {
                let (sx, sy) = m.em(x as f32 + 0.5, y as f32 + 0.5);
                assert_eq!(i.em(sx as i32, sy as i32), e.em(x, y), "{seq:#x} {x} {y}");
            }
        }
    }

    #[test]
    fn corte_acompanha_o_giro() {
        let i = foto(100, 60, 1);
        let mut r = com(|r| r.corte = [0.1, 0.2, 0.5, 0.7]);
        let a = rende(&i, &r, true);
        assert_eq!((a.w, a.h), (40, 30));
        assert_eq!(a.em(0, 0), i.em(10, 12));
        r.girar();
        assert_eq!(rende(&i, &r, true), gira90(&a));
        r.espelhar(false);
        assert_eq!(rende(&i, &r, true), espelha_h(&gira90(&a)));
        assert_eq!(rende(&i, &r, false).w, 60, "sem recortar, o quadro inteiro");
    }

    #[test]
    fn endireitar_nao_deixa_canto_vazio() {
        let i = Img::nova(200, 120, [80, 90, 100, 255]);
        for a in [-45., -12., 0.5, 7., 45.] {
            for q in 0..4 {
                let r = com(|r| (r.angulo, r.quartos) = (a, q));
                let s = rende(&i, &r, true);
                assert_eq!((s.w, s.h), r.saida(200, 120));
                assert!(s.w < 201 && s.h < 201 && s.w > 40);
                assert!(s.px.iter().all(|p| *p == [80, 90, 100, 255]), "{a} {q}");
                // todos os cantos do quadro caem dentro da foto
                let m = r.mapa(200, 120, true);
                for (x, y) in [(0., 0.), (s.w as f32, 0.), (0., s.h as f32)] {
                    let (sx, sy) = m.em(x, y);
                    assert!(sx > -1. && sy > -1. && sx < 201. && sy < 121., "{a} {q} {sx} {sy}");
                }
            }
        }
        // sentido horário: um ponto à direita do centro desce
        let mut i = Img::nova(200, 200, [0, 0, 0, 255]);
        i.preenche(Ret::novo(150, 95, 10, 10), [255, 0, 0, 255]);
        let s = rende(&i, &com(|r| r.angulo = 20.), false);
        let y = (0..s.px.len()).filter(|k| s.px[*k][0] > 128).map(|k| k as i32 / s.w).min().unwrap();
        assert!(y > s.h / 2, "{y}");
    }

    #[test]
    fn previa_e_final_dao_o_mesmo_quadro() {
        let i = foto(400, 300, 2);
        let p = paint_motor::transforma::redimensiona(&i, 200, 150, true);
        let mut r = com(|r| {
            r.angulo = 8.;
            r.corte = [0.2, 0.1, 0.9, 0.8];
            r.ajustes[BRILHO] = 30.;
            r.filtro = 5;
        });
        r.riscos = Arc::new(vec![Risco { marcador: false, cor: [255, 0, 0], espessura: 0.05, pontos: vec![[0.4, 0.4], [0.6, 0.6]] }]);
        let (a, b) = (rende(&i, &r, true), rende(&p, &r, true));
        assert!((a.w - 2 * b.w).abs() <= 2 && (a.h - 2 * b.h).abs() <= 2);
        let media = |i: &Img| i.px.iter().map(|p| p[0] as f64 + p[1] as f64).sum::<f64>() / i.px.len() as f64;
        assert!((media(&a) - media(&b)).abs() < 3.);
        // o risco cai no mesmo lugar nas duas
        let vermelho = |i: &Img| i.px.iter().filter(|p| **p == [255, 0, 0, 255]).count() as f64 / i.px.len() as f64;
        assert!(vermelho(&a) > 0.01 && (vermelho(&a) - vermelho(&b)).abs() < 0.006, "{} {}", vermelho(&a), vermelho(&b));
    }

    #[test]
    fn cada_ajuste_faz_o_que_diz() {
        let mut i = Img::nova(90, 90, [128, 128, 128, 255]);
        i.preenche(Ret::novo(0, 0, 45, 90), [60, 40, 30, 255]);
        i.preenche(Ret::novo(60, 0, 30, 90), [220, 210, 200, 200]);
        let (escuro, claro) = ((20, 45), (75, 45));
        let l = |r: &Receita, (x, y): (i32, i32)| luz(rende(&i, r, true).em(x, y)) as i32;
        let v = |k: usize, v: f32| com(|r| r.ajustes[k] = v);
        let z = Receita::default();
        for k in [BRILHO, EXPOSICAO] {
            assert!(l(&v(k, 50.), escuro) > l(&z, escuro) && l(&v(k, -50.), claro) < l(&z, claro), "{k}");
        }
        assert!(l(&v(CONTRASTE, 60.), claro) > l(&z, claro) && l(&v(CONTRASTE, 60.), escuro) < l(&z, escuro));
        assert!(l(&v(CONTRASTE, -60.), claro) < l(&z, claro) && l(&v(CONTRASTE, -60.), escuro) > l(&z, escuro));
        // realces mexem mais no claro; sombras, no escuro
        let d = |r: &Receita, p| (l(r, p) - l(&z, p)).abs();
        assert!(d(&v(REALCES, -80.), claro) > 3 * d(&v(REALCES, -80.), escuro).max(1));
        assert!(d(&v(SOMBRAS, 80.), escuro) > 2 * d(&v(SOMBRAS, 80.), claro));
        // vinheta: a borda muda, o centro não
        let s = rende(&i, &v(VINHETA, 100.), true);
        assert!(luz(s.em(0, 0)) + 5 < luz(i.em(0, 0)) && s.em(46, 45) == i.em(46, 45));
        // sem saturação, cinza; calor puxa para o vermelho; matiz tira verde
        let p = rende(&i, &v(SATURACAO, -100.), true).em(20, 45);
        assert!(p[0].abs_diff(p[2]) <= 1);
        let p = rende(&i, &v(CALOR, 80.), true).em(50, 45);
        assert!(p[0] > 135 && p[2] < 120, "{p:?}");
        assert!(rende(&i, &v(MATIZ, 80.), true).em(50, 45)[1] < 120);
        // nitidez só mexe perto das bordas
        let s = rende(&i, &v(NITIDEZ, 100.), true);
        assert_eq!(s.em(10, 45), i.em(10, 45));
        assert!(luz(s.em(44, 45)) < luz(i.em(44, 45)));
        // a transparência nunca muda
        assert!(rende(&i, &v(BRILHO, 90.), true).px.iter().zip(&i.px).all(|(a, b)| a[3] == b[3]));
    }

    #[test]
    fn filtros_tem_intensidade() {
        let i = foto(40, 40, 4);
        for k in 1..FILTROS.len() {
            let cheio = rende(&i, &com(|r| r.filtro = k), true);
            assert_ne!(cheio, i, "{}", FILTROS[k].nome);
            assert_eq!(rende(&i, &com(|r| (r.filtro, r.forca) = (k, 0.)), true), i);
            let dif = |a: &Img| a.px.iter().zip(&i.px).map(|(a, b)| (0..3).map(|c| a[c].abs_diff(b[c]) as u64).sum::<u64>()).sum::<u64>();
            assert!(dif(&rende(&i, &com(|r| (r.filtro, r.forca) = (k, 50.)), true)) < dif(&cheio));
        }
        let p = rende(&i, &com(|r| r.filtro = 10), true);
        assert!(p.px.iter().all(|p| p[0].abs_diff(p[1]) <= 1 && p[1].abs_diff(p[2]) <= 1));
        // índice fora da lista não derruba
        rende(&i, &com(|r| r.filtro = 999), true);
    }

    #[test]
    fn automatico_clareia_foto_escura() {
        let mut i = foto(60, 60, 1);
        i.mapeia(|p| [p[0] / 4, p[1] / 4, p[2] / 4, 255]);
        let a = automatico(&i);
        assert!(a[BRILHO] > 10. && a[CONTRASTE] > 0.);
        assert_eq!(automatico(&Img::nova(9, 9, [200, 200, 200, 255])), [0.; 10], "cor lisa fica como está");
    }

    #[test]
    fn marcador_e_borracha() {
        let i = Img::nova(200, 100, [255, 255, 255, 255]);
        let risco = |marcador, y: f32| Risco { marcador, cor: [250, 220, 0], espessura: 0.1, pontos: vec![[0.1, y], [0.9, y], [0.1, y]] };
        let r = com(|r| r.riscos = Arc::new(vec![risco(false, 0.3), risco(true, 0.7)]));
        let s = rende(&i, &r, true);
        assert_eq!(s.em(100, 30), [250, 220, 0, 255]);
        let p = s.em(100, 70);
        assert!(p[2] > 120 && p[2] < 170, "transparente e sem dobrar na volta: {p:?}");
        assert_eq!(s.em(100, 50), [255, 255, 255, 255]);
        assert_eq!(risco_em(&r, [0.5, 0.7], 200, 100), Some(1));
        assert_eq!(risco_em(&r, [0.5, 0.3], 200, 100), Some(0));
        assert_eq!(risco_em(&r, [0.5, 0.5], 200, 100), None);
        // um toque só vira um ponto; fora da foto não derruba
        let r = com(|r| {
            r.riscos = Arc::new(vec![
                Risco { pontos: vec![[0.5, 0.5]], ..risco(false, 0.) },
                Risco { pontos: vec![[-9., 5.], [9., -5.], [f32::NAN, 0.]], ..risco(true, 0.) },
            ])
        });
        assert_eq!(rende(&i, &r, true).em(96, 44)[2] == 255, false);
    }

    #[test]
    fn alcas_do_corte() {
        let m = (0.05, 0.05);
        let perto = |a: [f32; 4], b: [f32; 4]| assert!(a.iter().zip(&b).all(|(a, b)| (a - b).abs() < 1e-4), "{a:?} {b:?}");
        perto(arrasta(TUDO, (-1, -1), (0.2, 0.1), None, m), [0.2, 0.1, 1., 1.]);
        perto(arrasta([0.2, 0.2, 0.6, 0.6], (0, 0), (0.9, -0.9), None, m), [0.6, 0., 1., 0.4]);
        perto(arrasta([0.2, 0.2, 0.6, 0.6], (1, 0), (-0.9, 0.5), None, m), [0.2, 0.2, 0.25, 0.6]);
        // com proporção: nunca sai do quadro nem perde a proporção
        for h in [(-1, -1), (1, 1), (1, -1), (-1, 1), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            for p in [0.3f32, 1., 2.5] {
                for d in [(0.5, 0.5), (-0.5, 0.2), (0.01, -0.9), (3., 3.)] {
                    let c = arrasta(corte_com(TUDO, p), h, d, Some(p), m);
                    let (w, a) = (c[2] - c[0], c[3] - c[1]);
                    assert!(c.iter().all(|v| (-1e-4..=1.0001).contains(v)), "{c:?}");
                    assert!((w / a / p - 1.).abs() < 0.01 && w > 0.01, "{h:?} {p} {d:?} {c:?}");
                }
            }
        }
        let c = corte_com([0.8, 0.8, 1., 1.], 0.5);
        perto(c, [0.5, 0., 1., 1.]);
        let r = com(|r| r.quartos = 1);
        assert_eq!(proporcao(1, &r, 400, 300), Some(0.75));
        assert_eq!(proporcao(0, &r, 400, 300), None);
    }

    #[test]
    fn desfazer_e_refazer() {
        let mut h = Historico::default();
        assert!(!h.marca() && h.pode() == (false, false));
        h.atual.girar();
        assert!(h.marca());
        h.atual.ajustes[0] = 20.;
        h.atual.ajustes[0] = 40.;
        h.marca();
        assert!(h.anda(false) && h.atual.ajustes[0] == 0. && h.atual.quartos == 1);
        assert!(h.anda(true) && h.atual.ajustes[0] == 40.);
        assert!(!h.anda(true));
        h.anda(false);
        h.atual.filtro = 3;
        h.marca();
        assert_eq!(h.pode(), (true, false), "um passo novo descarta o que foi desfeito");
        h.anda(false);
        h.anda(false);
        assert!(!h.mudou());
    }
}
