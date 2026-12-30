//! As 23 formas do Paint: geometria, estilos de contorno/preenchimento e rasterização.

use crate::caixa::Caixa;
use crate::img::{NADA, sobre};
use crate::pincel::{Pincel, material};
use crate::{Img, Px, Ret, por_linha};
use serde::{Deserialize, Serialize};
use tiny_skia::{FillRule, LineCap, LineJoin, Mask, Path, PathBuilder, Stroke, Transform};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Forma {
    Linha,
    Curva,
    Oval,
    Retangulo,
    Arredondado,
    Poligono,
    Triangulo,
    TrianguloRetangulo,
    Losango,
    Pentagono,
    Hexagono,
    SetaDireita,
    SetaEsquerda,
    SetaCima,
    SetaBaixo,
    Estrela4,
    Estrela5,
    Estrela6,
    BalaoRetangular,
    BalaoOval,
    BalaoNuvem,
    Coracao,
    Raio,
}

use Forma::*;

impl Forma {
    pub const TODAS: [Forma; 23] = [
        Linha, Curva, Oval, Retangulo, Arredondado, Poligono, Triangulo, TrianguloRetangulo, Losango, Pentagono, Hexagono, SetaDireita,
        SetaEsquerda, SetaCima, SetaBaixo, Estrela4, Estrela5, Estrela6, BalaoRetangular, BalaoOval, BalaoNuvem, Coracao, Raio,
    ];
    pub fn nome(self) -> &'static str {
        match self {
            Linha => "Linha",
            Curva => "Curva",
            Oval => "Oval",
            Retangulo => "Retângulo",
            Arredondado => "Retângulo arredondado",
            Poligono => "Polígono",
            Triangulo => "Triângulo",
            TrianguloRetangulo => "Triângulo retângulo",
            Losango => "Losango",
            Pentagono => "Pentágono",
            Hexagono => "Hexágono",
            SetaDireita => "Seta para a direita",
            SetaEsquerda => "Seta para a esquerda",
            SetaCima => "Seta para cima",
            SetaBaixo => "Seta para baixo",
            Estrela4 => "Estrela de quatro pontas",
            Estrela5 => "Estrela de cinco pontas",
            Estrela6 => "Estrela de seis pontas",
            BalaoRetangular => "Balão retangular",
            BalaoOval => "Balão oval",
            BalaoNuvem => "Balão de nuvem",
            Coracao => "Coração",
            Raio => "Raio",
        }
    }
    /// Formas presas a pontos, sem interior: não têm preenchimento.
    pub fn aberta(self) -> bool {
        matches!(self, Linha | Curva)
    }
}

/// Material do contorno ou do preenchimento.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Estilo {
    Nenhum,
    Solido,
    Giz,
    Marcador,
    Oleo,
    LapisNatural,
    Aquarela,
}

impl Estilo {
    pub const TODOS: [Estilo; 7] =
        [Estilo::Nenhum, Estilo::Solido, Estilo::Giz, Estilo::Marcador, Estilo::Oleo, Estilo::LapisNatural, Estilo::Aquarela];
    pub fn nome(self) -> &'static str {
        match self {
            Estilo::Nenhum => "Nenhum",
            Estilo::Solido => "Cor sólida",
            Estilo::Giz => "Giz de cera",
            Estilo::Marcador => "Marcador",
            Estilo::Oleo => "Óleo",
            Estilo::LapisNatural => "Lápis natural",
            Estilo::Aquarela => "Aquarela",
        }
    }
    fn pincel(self) -> Pincel {
        match self {
            Estilo::Giz => Pincel::Giz,
            Estilo::Marcador => Pincel::Marcador,
            Estilo::Oleo => Pincel::Oleo,
            Estilo::LapisNatural => Pincel::LapisNatural,
            Estilo::Aquarela => Pincel::Aquarela,
            _ => Pincel::Pincel,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Cmd {
    M(f32, f32),
    L(f32, f32),
    C(f32, f32, f32, f32, f32, f32),
    Z,
}

fn reta(pts: &[(f32, f32)]) -> Vec<Cmd> {
    let mut v: Vec<Cmd> = pts.iter().enumerate().map(|(i, p)| if i == 0 { Cmd::M(p.0, p.1) } else { Cmd::L(p.0, p.1) }).collect();
    v.push(Cmd::Z);
    v
}

fn elipse(cx: f32, cy: f32, rx: f32, ry: f32) -> Vec<Cmd> {
    let (kx, ky) = (rx * 0.552_285, ry * 0.552_285);
    vec![
        Cmd::M(cx, cy - ry),
        Cmd::C(cx + kx, cy - ry, cx + rx, cy - ky, cx + rx, cy),
        Cmd::C(cx + rx, cy + ky, cx + kx, cy + ry, cx, cy + ry),
        Cmd::C(cx - kx, cy + ry, cx - rx, cy + ky, cx - rx, cy),
        Cmd::C(cx - rx, cy - ky, cx - kx, cy - ry, cx, cy - ry),
        Cmd::Z,
    ]
}

/// Arco de elipse em curvas de até 45°, a partir de onde o caminho está.
fn arco(v: &mut Vec<Cmd>, cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32) {
    let n = ((a1 - a0).abs() / 0.8).ceil().max(1.) as i32;
    let p = (a1 - a0) / n as f32;
    let k = 4. / 3. * (p / 4.).tan();
    for i in 0..n {
        let (a, b) = (a0 + p * i as f32, a0 + p * (i + 1) as f32);
        let ((sa, ca), (sb, cb)) = (a.sin_cos(), b.sin_cos());
        v.push(Cmd::C(
            cx + rx * (ca - k * sa),
            cy + ry * (sa + k * ca),
            cx + rx * (cb + k * sb),
            cy + ry * (sb - k * cb),
            cx + rx * cb,
            cy + ry * sb,
        ));
    }
}

/// Retângulo arredondado de (x0,y0) a (x1,y1) em unidades da caixa; `rabo` abre a base para o bico.
fn arredondado(x1: f32, y1: f32, rx: f32, ry: f32, rabo: Option<[(f32, f32); 3]>) -> Vec<Cmd> {
    let (kx, ky) = (rx * 0.447_715, ry * 0.447_715);
    let mut v = vec![
        Cmd::M(rx, 0.),
        Cmd::L(x1 - rx, 0.),
        Cmd::C(x1 - kx, 0., x1, ky, x1, ry),
        Cmd::L(x1, y1 - ry),
        Cmd::C(x1, y1 - ky, x1 - kx, y1, x1 - rx, y1),
    ];
    if let Some(r) = rabo {
        v.extend(r.map(|p| Cmd::L(p.0, p.1)));
    }
    v.extend([Cmd::L(rx, y1), Cmd::C(kx, y1, 0., y1 - ky, 0., y1 - ry), Cmd::L(0., ry), Cmd::C(0., ky, kx, 0., rx, 0.), Cmd::Z]);
    v
}

/// Polígono regular ou estrela inscrito, esticado para ocupar a caixa toda.
fn regular(n: usize, dentro: Option<f32>) -> Vec<Cmd> {
    let k = if dentro.is_some() { 2 * n } else { n };
    let mut p: Vec<(f32, f32)> = (0..k)
        .map(|i| {
            let a = i as f32 / k as f32 * std::f32::consts::TAU;
            let r = if i % 2 == 1 { dentro.unwrap_or(1.) } else { 1. };
            (r * a.sin(), -r * a.cos())
        })
        .collect();
    let f = |g: fn(f32, f32) -> f32, i: f32, e: fn(&(f32, f32)) -> f32, p: &[(f32, f32)]| p.iter().map(e).fold(i, g);
    let (x0, x1) = (f(f32::min, 9., |p| p.0, &p), f(f32::max, -9., |p| p.0, &p));
    let (y0, y1) = (f(f32::min, 9., |p| p.1, &p), f(f32::max, -9., |p| p.1, &p));
    for q in &mut p {
        *q = ((q.0 - x0) / (x1 - x0), (q.1 - y0) / (y1 - y0));
    }
    reta(&p)
}

/// Contorno da forma numa caixa de 1 × 1. `w`/`h` são o tamanho real (raio dos cantos).
fn unidade(f: Forma, w: f32, h: f32, pts: &[(f32, f32)]) -> Vec<Cmd> {
    let gira = |p: &[(f32, f32)], v: i32| {
        reta(&p.iter().map(|&(x, y)| match v { 0 => (x, y), 1 => (1. - x, y), 2 => (y, 1. - x), _ => (y, x) }).collect::<Vec<_>>())
    };
    const SETA: [(f32, f32); 7] = [(0., 0.25), (0.5, 0.25), (0.5, 0.), (1., 0.5), (0.5, 1.), (0.5, 0.75), (0., 0.75)];
    match f {
        Linha | Curva => vec![],
        Poligono => reta(pts),
        Oval => elipse(0.5, 0.5, 0.5, 0.5),
        Retangulo => reta(&[(0., 0.), (1., 0.), (1., 1.), (0., 1.)]),
        Arredondado => {
            let r = (w.min(h) * 0.18).min(40.);
            arredondado(1., 1., r / w, r / h, None)
        }
        Triangulo => reta(&[(0.5, 0.), (1., 1.), (0., 1.)]),
        TrianguloRetangulo => reta(&[(0., 0.), (1., 1.), (0., 1.)]),
        Losango => reta(&[(0.5, 0.), (1., 0.5), (0.5, 1.), (0., 0.5)]),
        Pentagono => regular(5, None),
        Hexagono => reta(&[(0.5, 0.), (1., 0.25), (1., 0.75), (0.5, 1.), (0., 0.75), (0., 0.25)]),
        SetaDireita => gira(&SETA, 0),
        SetaEsquerda => gira(&SETA, 1),
        SetaCima => gira(&SETA, 2),
        SetaBaixo => gira(&SETA, 3),
        Estrela4 => regular(4, Some(0.38)),
        Estrela5 => regular(5, Some(0.382)),
        Estrela6 => regular(6, Some(0.577)),
        BalaoRetangular => {
            let r = (w.min(h) * 0.14).min(30.);
            arredondado(1., 0.76, r / w, r / h, Some([(0.42, 0.76), (0.2, 1.), (0.22, 0.76)]))
        }
        BalaoOval => {
            // Elipse com um corte embaixo à esquerda, de onde sai o bico.
            let (a0, a1) = (1.75f32, 2.2f32);
            let (cx, cy, rx, ry) = (0.5, 0.4, 0.5, 0.4);
            let mut v = vec![Cmd::M(cx + rx * a1.cos(), cy + ry * a1.sin())];
            arco(&mut v, cx, cy, rx, ry, a1, a0 + std::f32::consts::TAU);
            v.push(Cmd::L(0.18, 1.));
            v.push(Cmd::Z);
            v
        }
        BalaoNuvem => {
            // Gomos em volta de uma elipse e duas bolhas saindo.
            let n = 9;
            let ponto = |i: i32| {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                (0.5 + 0.41 * a.cos(), 0.39 + 0.30 * a.sin())
            };
            let p = ponto(0);
            let mut v = vec![Cmd::M(p.0, p.1)];
            for i in 0..n {
                let (a, b) = (ponto(i), ponto(i + 1));
                let m = ((i as f32 + 0.5) / n as f32 * std::f32::consts::TAU).sin_cos();
                let (ox, oy) = (0.125 * m.1, 0.13 * m.0);
                v.push(Cmd::C(a.0 + ox, a.1 + oy, b.0 + ox, b.1 + oy, b.0, b.1));
            }
            v.push(Cmd::Z);
            v.extend(elipse(0.27, 0.86, 0.07, 0.05));
            v.extend(elipse(0.13, 0.965, 0.04, 0.035));
            v
        }
        Coracao => vec![
            Cmd::M(0.5, 1.),
            Cmd::C(0.36, 0.84, 0., 0.62, 0., 0.3),
            Cmd::C(0., 0.12, 0.12, 0., 0.27, 0.),
            Cmd::C(0.37, 0., 0.46, 0.06, 0.5, 0.17),
            Cmd::C(0.54, 0.06, 0.63, 0., 0.73, 0.),
            Cmd::C(0.88, 0., 1., 0.12, 1., 0.3),
            Cmd::C(1., 0.62, 0.64, 0.84, 0.5, 1.),
            Cmd::Z,
        ],
        Raio => reta(&[
            (0.39, 0.),
            (0.6, 0.29),
            (0.52, 0.33),
            (0.77, 0.56),
            (0.69, 0.6),
            (1., 1.),
            (0.46, 0.71),
            (0.56, 0.66),
            (0.23, 0.45),
            (0.35, 0.4),
            (0., 0.18),
        ]),
    }
}

/// Uma forma ainda solta: dá para mover, esticar, girar e trocar cor e estilo.
#[derive(Clone, Debug)]
pub struct Desenho {
    pub forma: Forma,
    pub caixa: Caixa,
    /// Linha: 2 pontos; curva: 4 (início, 2 controles, fim); polígono: vértices. Em coordenadas
    /// da imagem, menos no polígono já fechado, em que são frações da caixa.
    pub pts: Vec<(f32, f32)>,
    pub fechado: bool,
    /// Desenhado com o botão direito: contorno na cor 2 e preenchimento na cor 1.
    pub trocado: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Tinta {
    pub contorno: Estilo,
    pub interior: Estilo,
    pub cor1: Px,
    pub cor2: Px,
    pub tam: f32,
    pub opac: u8,
}

impl Desenho {
    pub fn por_pontos(&self) -> bool {
        self.forma.aberta() || (self.forma == Poligono && !self.fechado)
    }
    /// Fecha o polígono: os vértices passam a ser frações da caixa que os contém.
    pub fn fecha_poligono(&mut self) {
        let f = |v: &mut dyn Iterator<Item = f32>| v.fold((f32::MAX, f32::MIN), |a, x| (a.0.min(x), a.1.max(x)));
        let (x0, x1) = f(&mut self.pts.iter().map(|p| p.0));
        let (y0, y1) = f(&mut self.pts.iter().map(|p| p.1));
        self.caixa = Caixa::de_cantos((x0, y0), (x1.max(x0 + 1.), y1.max(y0 + 1.)));
        let (w, h) = (self.caixa.w, self.caixa.h);
        self.pts.iter_mut().for_each(|p| *p = ((p.0 - x0) / w, (p.1 - y0) / h));
        self.fechado = true;
    }
    fn comandos(&self) -> Vec<Cmd> {
        let p = &self.pts;
        if self.por_pontos() {
            let mut v = vec![Cmd::M(p[0].0, p[0].1)];
            if self.forma == Curva {
                v.push(Cmd::C(p[1].0, p[1].1, p[2].0, p[2].1, p[3].0, p[3].1));
            } else {
                v.extend(p[1..].iter().map(|q| Cmd::L(q.0, q.1)));
            }
            return v;
        }
        let c = &self.caixa;
        let t = |x: f32, y: f32| c.fora((x - 0.5) * c.w, (y - 0.5) * c.h);
        unidade(self.forma, c.w, c.h, p)
            .into_iter()
            .map(|k| match k {
                Cmd::M(x, y) => t(x, y).pipe(|p| Cmd::M(p.0, p.1)),
                Cmd::L(x, y) => t(x, y).pipe(|p| Cmd::L(p.0, p.1)),
                Cmd::C(a, b, d, e, x, y) => {
                    let (p, q, r) = (t(a, b), t(d, e), t(x, y));
                    Cmd::C(p.0, p.1, q.0, q.1, r.0, r.1)
                }
                Cmd::Z => Cmd::Z,
            })
            .collect()
    }
    fn caminho(&self) -> Option<Path> {
        let mut b = PathBuilder::new();
        for c in self.comandos() {
            match c {
                Cmd::M(x, y) => b.move_to(x, y),
                Cmd::L(x, y) => b.line_to(x, y),
                Cmd::C(a, c, d, e, x, y) => b.cubic_to(a, c, d, e, x, y),
                Cmd::Z => b.close(),
            }
        }
        b.finish()
    }
    /// Desenha a forma numa imagem do tamanho dela (cortada em `tela`). Devolve imagem e canto.
    pub fn rasteriza(&self, t: &Tinta, tela: Ret) -> Option<(Img, i32, i32)> {
        let caminho = self.caminho()?;
        let contorno = if t.contorno == Estilo::Nenhum && !self.forma.aberta() && (self.fechado || self.forma != Poligono) {
            None
        } else {
            let e = if t.contorno == Estilo::Nenhum { Estilo::Solido } else { t.contorno };
            let s = Stroke {
                width: t.tam.max(1.),
                line_cap: LineCap::Round,
                line_join: if matches!(self.forma, Retangulo | BalaoRetangular | Arredondado) { LineJoin::Miter } else { LineJoin::Round },
                ..Default::default()
            };
            Some((caminho.stroke(&s, 1.)?, e))
        };
        let interior = (t.interior != Estilo::Nenhum && !self.por_pontos()).then_some((&caminho, t.interior));
        // Contorno de espessura ímpar com caixa em pixels inteiros cairia no meio de dois pixels.
        let meio = if t.tam.round() as i32 % 2 == 1 && self.caixa.ang == 0. && contorno.is_some() && !self.por_pontos() { 0.5 } else { 0. };
        let mut area = Ret::VAZIO;
        for p in [contorno.as_ref().map(|c| &c.0), interior.map(|i| i.0)].into_iter().flatten() {
            let b = p.bounds();
            area = area.une(Ret::de_pontos([(b.left() + meio, b.top() + meio), (b.right() + meio, b.bottom() + meio)], 1.));
        }
        let area = area.corta(tela);
        if area.vazio() {
            return None;
        }
        let mut img = Img::nova(area.w(), area.h(), NADA);
        let (cc, ci) = if self.trocado { (t.cor2, t.cor1) } else { (t.cor1, t.cor2) };
        let mut pinta = |p: &Path, e: Estilo, cor: Px| -> Option<()> {
            let mut m = Mask::new(area.w() as u32, area.h() as u32)?;
            m.fill_path(p, FillRule::Winding, true, Transform::from_translate(meio - area.x0 as f32, meio - area.y0 as f32));
            let (d, w, pin) = (m.data(), area.w() as usize, e.pincel());
            por_linha(&mut img.px, w, |y, l| {
                for (x, o) in l.iter_mut().enumerate() {
                    let c = d[y * w + x];
                    if c == 0 {
                        continue;
                    }
                    let f = if e == Estilo::Solido { c } else { (c as f32 * material(pin, area.x0 + x as i32, area.y0 + y as i32)) as u8 };
                    *o = sobre(*o, cor, f);
                }
            });
            Some(())
        };
        if let Some((p, e)) = interior {
            pinta(p, e, ci)?;
        }
        if let Some((p, e)) = &contorno {
            pinta(p, *e, cc)?;
        }
        if t.opac < 255 {
            img.mapeia(|p| [p[0], p[1], p[2], crate::img::mul(p[3] as u32, t.opac as u32) as u8]);
        }
        Some((img, area.x0, area.y0))
    }
}

trait Pipe: Sized {
    fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R {
        f(self)
    }
}
impl Pipe for (f32, f32) {}

/// Caminho no formato SVG para o ícone da forma, numa caixa de `lado` com margem de 2.
pub fn icone(f: Forma, lado: f32) -> String {
    use std::fmt::Write;
    let (a, b) = (2., lado - 2.);
    let mut d = Desenho { forma: f, caixa: Caixa::de_cantos((a, a), (b, b)), pts: vec![], fechado: true, trocado: false };
    match f {
        Linha => d.pts = vec![(a, a), (b, b)],
        Curva => d.pts = vec![(a, b), (a, -b * 0.4), (b, b * 1.6), (b, a)],
        Poligono => d.pts = vec![(0.1, 0.25), (0.6, 0.), (1., 0.45), (0.75, 1.), (0.45, 0.65), (0., 0.85)],
        Retangulo | Arredondado | Oval => d.caixa = Caixa::de_cantos((a, a + 2.5), (b, b - 2.5)),
        _ => {}
    }
    let mut s = String::new();
    for c in d.comandos() {
        let _ = match c {
            Cmd::M(x, y) => write!(s, "M {x:.2} {y:.2} "),
            Cmd::L(x, y) => write!(s, "L {x:.2} {y:.2} "),
            Cmd::C(a, b, c, d, x, y) => write!(s, "C {a:.2} {b:.2} {c:.2} {d:.2} {x:.2} {y:.2} "),
            Cmd::Z => write!(s, "Z "),
        };
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::img::PRETO;

    const AZUL: Px = [0, 0, 255, 255];

    fn desenho(f: Forma) -> Desenho {
        let mut d = Desenho { forma: f, caixa: Caixa::de_cantos((20., 20.), (80., 70.)), pts: vec![], fechado: true, trocado: false };
        match f {
            Linha => d.pts = vec![(20., 20.), (80., 70.)],
            Curva => d.pts = vec![(20., 20.), (40., 90.), (60., 0.), (80., 70.)],
            Poligono => {
                d.pts = vec![(20., 20.), (80., 30.), (50., 70.)];
                d.fecha_poligono();
            }
            _ => {}
        }
        d
    }
    fn tinta(c: Estilo, i: Estilo, tam: f32) -> Tinta {
        Tinta { contorno: c, interior: i, cor1: PRETO, cor2: AZUL, tam, opac: 255 }
    }
    const TELA: Ret = Ret { x0: 0, y0: 0, x1: 100, y1: 100 };

    #[test]
    fn todas_as_formas_em_todos_os_estilos() {
        for f in Forma::TODAS {
            for e in Estilo::TODOS {
                let (img, x, y) = desenho(f).rasteriza(&tinta(Estilo::Solido, e, 3.), TELA).unwrap_or_else(|| panic!("{f:?}"));
                let tem = |c: Px| img.px.iter().any(|p| p[..3] == c[..3] && p[3] > 40);
                assert!(tem(PRETO), "{f:?} sem contorno");
                assert_eq!(tem(AZUL), e != Estilo::Nenhum && !f.aberta(), "{f:?} {e:?}");
                assert!(x >= 14 && y >= 14 && x + img.w <= 86 && y + img.h <= 76, "{f:?} {x},{y} {}x{}", img.w, img.h);
            }
            assert!(icone(f, 24.).starts_with("M "));
        }
    }

    #[test]
    fn retangulo_de_1_px_e_nitido() {
        let (img, x, y) = desenho(Retangulo).rasteriza(&tinta(Estilo::Solido, Estilo::Nenhum, 1.), TELA).unwrap();
        assert!(img.px.iter().all(|p| p[3] == 0 || *p == PRETO), "contorno borrado");
        assert_eq!(img.em(20 - x, 20 - y), PRETO);
        assert_eq!(img.em(50 - x, 40 - y), NADA);
        assert_eq!(img.px.iter().filter(|p| **p == PRETO).count(), 2 * (61 + 51) - 4);
    }

    #[test]
    fn botao_direito_troca_as_cores() {
        let mut d = desenho(Retangulo);
        d.trocado = true;
        let (img, x, y) = d.rasteriza(&tinta(Estilo::Solido, Estilo::Solido, 4.), TELA).unwrap();
        assert_eq!(img.em(50 - x, 40 - y), PRETO);
        assert_eq!(img.em(20 - x, 40 - y), AZUL);
    }

    #[test]
    fn cortada_na_tela_e_sem_estilo_nenhum() {
        let mut d = desenho(Oval);
        d.caixa = Caixa::de_cantos((-500., -500.), (600., 600.));
        let (img, x, y) = d.rasteriza(&tinta(Estilo::Nenhum, Estilo::Solido, 1.), TELA).unwrap();
        assert_eq!((x, y, img.w, img.h), (0, 0, 100, 100));
        assert!(d.rasteriza(&tinta(Estilo::Nenhum, Estilo::Nenhum, 1.), TELA).is_none());
        d.caixa = Caixa::de_cantos((500., 500.), (600., 600.));
        assert!(d.rasteriza(&tinta(Estilo::Solido, Estilo::Solido, 1.), TELA).is_none());
    }
}
