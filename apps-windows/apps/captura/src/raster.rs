//! Anotações (caneta, marca-texto, formas e texto), recorte e conversão de coordenadas.
//!
//! Tudo é feito na CPU, direto no buffer RGBA: o que a interface mostra com `Path`
//! do Slint é "queimado" aqui na imagem exportada, com antisserrilhado. Cada forma
//! vira primitivas simples (traço com pontas redondas ou polígono preenchido), que
//! servem tanto para desenhar na tela quanto para rasterizar.

use image::RgbaImage;

/// Um traço livre, em coordenadas de pixel da imagem.
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    /// RGBA; o alfa define a transparência (marca-texto usa alfa parcial).
    pub color: [u8; 4],
    /// Espessura em pixels da imagem.
    pub width: f32,
    pub points: Vec<(f32, f32)>,
}

impl Stroke {
    /// Comandos SVG para o `Path` do Slint (viewbox = tamanho da imagem).
    pub fn svg_commands(&self) -> String {
        use std::fmt::Write;
        let mut s = String::with_capacity(self.points.len() * 14);
        let Some(&(x0, y0)) = self.points.first() else { return s };
        let _ = write!(s, "M {x0:.2} {y0:.2}");
        if self.points.len() == 1 {
            // Um clique só vira um ponto: um segmento minúsculo com ponta redonda.
            let _ = write!(s, " L {:.2} {y0:.2}", x0 + 0.05);
        }
        for &(x, y) in &self.points[1..] {
            let _ = write!(s, " L {x:.2} {y:.2}");
        }
        s
    }

    /// Distância do ponto ao traço (0 se o ponto estiver sobre o eixo do traço).
    pub fn distance_to(&self, px: f32, py: f32) -> f32 {
        match self.points.len() {
            0 => f32::INFINITY,
            1 => dist_point_segment(px, py, self.points[0], self.points[0]),
            _ => self
                .points
                .windows(2)
                .map(|w| dist_point_segment(px, py, w[0], w[1]))
                .fold(f32::INFINITY, f32::min),
        }
    }

    /// `true` se o ponto (com tolerância) encosta no traço: usado pela borracha.
    pub fn hit(&self, px: f32, py: f32, tolerance: f32) -> bool {
        self.distance_to(px, py) <= self.width / 2.0 + tolerance
    }

    pub fn translated(&self, dx: f32, dy: f32) -> Stroke {
        Stroke {
            color: self.color,
            width: self.width,
            points: self.points.iter().map(|&(x, y)| (x + dx, y + dy)).collect(),
        }
    }
}

/// Primitiva de desenho: traço (pontas e junções redondas) ou polígono cheio.
#[derive(Clone, Debug, PartialEq)]
pub enum Prim {
    Stroke(Stroke),
    Fill { color: [u8; 4], points: Vec<(f32, f32)> },
}

impl Prim {
    pub fn svg_commands(&self) -> String {
        match self {
            Prim::Stroke(s) => s.svg_commands(),
            Prim::Fill { points, .. } => {
                use std::fmt::Write;
                let mut s = String::new();
                for (i, &(x, y)) in points.iter().enumerate() {
                    let _ = write!(s, "{}{x:.2} {y:.2} ", if i == 0 { "M " } else { "L " });
                }
                s.push('Z');
                s
            }
        }
    }
}

/// Uma anotação do editor, em pixels da imagem.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// Caneta ou marca-texto (traço livre).
    Ink(Stroke),
    /// Linha reta, opcionalmente com ponta de seta em `b`.
    Line { a: (f32, f32), b: (f32, f32), color: [u8; 4], width: f32, arrow: bool },
    /// `width` 0 = sem contorno; `fill` = preenchimento.
    Rect { a: (f32, f32), b: (f32, f32), color: [u8; 4], width: f32, fill: Option<[u8; 4]> },
    Ellipse { a: (f32, f32), b: (f32, f32), color: [u8; 4], width: f32, fill: Option<[u8; 4]> },
    /// Texto com canto superior esquerdo em (x, y); `w`/`h` = caixa medida.
    Text { x: f32, y: f32, text: String, color: [u8; 4], size: f32, w: f32, h: f32 },
    /// Emoji num quadrado de lado `size`.
    Emoji { x: f32, y: f32, size: f32, ch: char },
    /// Tarja: apaga de vez o que está embaixo na imagem exportada (nunca é um borrão).
    Redact { a: (f32, f32), b: (f32, f32) },
}

/// Caixa (x, y, largura, altura). Largura ou altura negativa = virada.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caixa {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Caixa {
    pub fn de_pontos(a: (f32, f32), b: (f32, f32)) -> Caixa {
        Caixa { x: a.0.min(b.0), y: a.1.min(b.1), w: (a.0 - b.0).abs(), h: (a.1 - b.1).abs() }
    }

    pub fn contem(&self, x: f32, y: f32, folga: f32) -> bool {
        x >= self.x - folga && y >= self.y - folga && x <= self.x + self.w + folga && y <= self.y + self.h + folga
    }

    /// Leva um ponto desta caixa para a mesma posição relativa em `para`.
    fn leva(&self, p: (f32, f32), para: &Caixa) -> (f32, f32) {
        let eixo = |v: f32, o: f32, t: f32, no: f32, nt: f32| if t > 0.01 { no + (v - o) * nt / t } else { no };
        (eixo(p.0, self.x, self.w, para.x, para.w), eixo(p.1, self.y, self.h, para.y, para.h))
    }
}

/// Retângulo da tarja em pixels inteiros, sempre para fora: nenhuma beirada do dado escapa.
pub fn tarja_px(a: (f32, f32), b: (f32, f32), (iw, ih): (u32, u32)) -> (u32, u32, u32, u32) {
    let x0 = a.0.min(b.0).floor().clamp(0.0, iw as f32) as u32;
    let y0 = a.1.min(b.1).floor().clamp(0.0, ih as f32) as u32;
    let x1 = a.0.max(b.0).ceil().clamp(0.0, iw as f32) as u32;
    let y1 = a.1.max(b.1).ceil().clamp(0.0, ih as f32) as u32;
    (x0, y0, x1, y1)
}

/// Ponta de seta: (fim da haste, triângulo) para uma linha de `a` até `b`.
pub fn arrow_geometry(a: (f32, f32), b: (f32, f32), width: f32) -> ((f32, f32), [(f32, f32); 3]) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt().max(0.001);
    let (ux, uy) = (dx / len, dy / len);
    let head = (width * 3.0 + 8.0).min(len);
    let half = head * 0.6;
    let base = (b.0 - ux * head, b.1 - uy * head);
    let tri = [b, (base.0 - uy * half, base.1 + ux * half), (base.0 + uy * half, base.1 - ux * half)];
    // A haste para um pouco dentro do triângulo, para a ponta redonda não aparecer.
    let shaft_end = (b.0 - ux * head * 0.7, b.1 - uy * head * 0.7);
    (shaft_end, tri)
}

/// Pontos de uma elipse inscrita no retângulo `a`–`b` (polígono fechado).
pub fn ellipse_points(a: (f32, f32), b: (f32, f32)) -> Vec<(f32, f32)> {
    let (cx, cy) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let (rx, ry) = ((b.0 - a.0).abs() / 2.0, (b.1 - a.1).abs() / 2.0);
    let perimeter = std::f32::consts::TAU * ((rx * rx + ry * ry) / 2.0).sqrt();
    let n = ((perimeter / 4.0) as usize).clamp(24, 360);
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32 * std::f32::consts::TAU;
            (cx + rx * t.cos(), cy + ry * t.sin())
        })
        .collect()
}

impl Shape {
    /// Primitivas para desenhar (o texto é tratado à parte).
    pub fn prims(&self) -> Vec<Prim> {
        match self {
            Shape::Ink(s) => vec![Prim::Stroke(s.clone())],
            Shape::Line { a, b, color, width, arrow } => {
                if *arrow {
                    let (end, tri) = arrow_geometry(*a, *b, *width);
                    vec![
                        Prim::Stroke(Stroke { color: *color, width: *width, points: vec![*a, end] }),
                        Prim::Fill { color: *color, points: tri.to_vec() },
                    ]
                } else {
                    vec![Prim::Stroke(Stroke { color: *color, width: *width, points: vec![*a, *b] })]
                }
            }
            Shape::Rect { a, b, color, width, fill } => {
                fechada(vec![*a, (b.0, a.1), *b, (a.0, b.1), *a], *color, *width, *fill)
            }
            Shape::Ellipse { a, b, color, width, fill } => fechada(ellipse_points(*a, *b), *color, *width, *fill),
            Shape::Redact { a, b } => {
                vec![Prim::Fill { color: [0, 0, 0, 255], points: vec![*a, (b.0, a.1), *b, (a.0, b.1)] }]
            }
            Shape::Text { .. } | Shape::Emoji { .. } => Vec::new(),
        }
    }

    /// `true` se o ponto (com tolerância) encosta na forma: usado pela borracha.
    pub fn hit(&self, px: f32, py: f32, tol: f32) -> bool {
        if let Shape::Text { x, y, w, h, .. } = self {
            return px >= x - tol && px <= x + w + tol && py >= y - tol && py <= y + h + tol;
        }
        if let Shape::Emoji { .. } = self {
            return self.caixa().contem(px, py, tol);
        }
        self.prims().iter().any(|p| match p {
            Prim::Stroke(s) => s.hit(px, py, tol),
            Prim::Fill { points, .. } => point_in_polygon(px, py, points),
        })
    }

    pub fn translated(&self, dx: f32, dy: f32) -> Shape {
        let m = |p: &(f32, f32)| (p.0 + dx, p.1 + dy);
        match self {
            Shape::Ink(s) => Shape::Ink(s.translated(dx, dy)),
            Shape::Line { a, b, color, width, arrow } => {
                Shape::Line { a: m(a), b: m(b), color: *color, width: *width, arrow: *arrow }
            }
            Shape::Rect { a, b, color, width, fill } => {
                Shape::Rect { a: m(a), b: m(b), color: *color, width: *width, fill: *fill }
            }
            Shape::Ellipse { a, b, color, width, fill } => {
                Shape::Ellipse { a: m(a), b: m(b), color: *color, width: *width, fill: *fill }
            }
            Shape::Emoji { x, y, size, ch } => Shape::Emoji { x: x + dx, y: y + dy, size: *size, ch: *ch },
            Shape::Redact { a, b } => Shape::Redact { a: m(a), b: m(b) },
            Shape::Text { x, y, text, color, size, w, h } => {
                Shape::Text { x: x + dx, y: y + dy, text: text.clone(), color: *color, size: *size, w: *w, h: *h }
            }
        }
    }
}

impl Shape {
    /// Caixa da forma (sem contar a espessura do contorno).
    pub fn caixa(&self) -> Caixa {
        match self {
            Shape::Ink(s) => {
                let f = |g: fn(f32, f32) -> f32, i: f32, x: bool| s.points.iter().fold(i, |m, p| g(m, if x { p.0 } else { p.1 }));
                if s.points.is_empty() {
                    return Caixa { x: 0.0, y: 0.0, w: 0.0, h: 0.0 };
                }
                let (x0, y0) = (f(f32::min, f32::MAX, true), f(f32::min, f32::MAX, false));
                let (x1, y1) = (f(f32::max, f32::MIN, true), f(f32::max, f32::MIN, false));
                Caixa { x: x0, y: y0, w: x1 - x0, h: y1 - y0 }
            }
            Shape::Line { a, b, .. } | Shape::Rect { a, b, .. } | Shape::Ellipse { a, b, .. } | Shape::Redact { a, b } => {
                Caixa::de_pontos(*a, *b)
            }
            Shape::Text { x, y, w, h, .. } => Caixa { x: *x, y: *y, w: *w, h: *h },
            Shape::Emoji { x, y, size, .. } => Caixa { x: *x, y: *y, w: *size, h: *size },
        }
    }

    /// A mesma forma levada da caixa dela para `para` (mover e redimensionar pelas alças).
    pub fn na_caixa(&self, para: Caixa) -> Shape {
        let de = self.caixa();
        let mut s = self.clone();
        let reta = Caixa { x: para.x.min(para.x + para.w), y: para.y.min(para.y + para.h), w: para.w.abs(), h: para.h.abs() };
        match &mut s {
            Shape::Ink(t) => t.points.iter_mut().for_each(|p| *p = de.leva(*p, &para)),
            Shape::Line { a, b, .. } | Shape::Rect { a, b, .. } | Shape::Ellipse { a, b, .. } | Shape::Redact { a, b } => {
                *a = de.leva(*a, &para);
                *b = de.leva(*b, &para);
            }
            Shape::Text { x, y, size, w, h, .. } => {
                // O texto não estica: cresce por igual.
                let k = (reta.h / de.h.max(1.0)).max(reta.w / de.w.max(1.0)).clamp(4.0 / size.max(1.0), 40.0);
                (*x, *y) = (reta.x, reta.y);
                *size *= k;
                *w *= k;
                *h *= k;
            }
            Shape::Emoji { x, y, size, .. } => {
                (*x, *y) = (reta.x, reta.y);
                *size = reta.w.max(reta.h).max(8.0);
            }
        }
        s
    }
}

/// Preenchimento embaixo e contorno em cima.
fn fechada(pts: Vec<(f32, f32)>, color: [u8; 4], width: f32, fill: Option<[u8; 4]>) -> Vec<Prim> {
    let mut v = Vec::new();
    if let Some(c) = fill {
        v.push(Prim::Fill { color: c, points: pts.clone() });
    }
    if width > 0.0 {
        v.push(Prim::Stroke(Stroke { color, width, points: pts }));
    }
    v
}

/// Regra par-ímpar.
pub fn point_in_polygon(px: f32, py: f32, pts: &[(f32, f32)]) -> bool {
    let mut inside = false;
    let n = pts.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = pts[i];
        let (xj, yj) = pts[j];
        if (yi > py) != (yj > py) && px < (xj - xi) * (py - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Cobertura (0..255) de um polígono dentro da caixa que o envolve: (x0, y0, máscara).
fn mascara(pts: &[(f32, f32)], (iw, ih): (u32, u32)) -> Option<(u32, u32, tiny_skia::Mask)> {
    if pts.len() < 3 {
        return None;
    }
    let min = |f: fn(&(f32, f32)) -> f32| pts.iter().map(f).fold(f32::MAX, f32::min).floor().max(0.0) as u32;
    let max = |f: fn(&(f32, f32)) -> f32, l: u32| pts.iter().map(f).fold(f32::MIN, f32::max).ceil().clamp(0.0, l as f32) as u32;
    let (x0, y0, x1, y1) = (min(|p| p.0), min(|p| p.1), max(|p| p.0, iw), max(|p| p.1, ih));
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let mut pb = tiny_skia::PathBuilder::new();
    pb.move_to(pts[0].0 - x0 as f32, pts[0].1 - y0 as f32);
    for p in &pts[1..] {
        pb.line_to(p.0 - x0 as f32, p.1 - y0 as f32);
    }
    pb.close();
    let mut m = tiny_skia::Mask::new(x1 - x0, y1 - y0)?;
    m.fill_path(&pb.finish()?, tiny_skia::FillRule::EvenOdd, true, tiny_skia::Transform::identity());
    Some((x0, y0, m))
}

/// Preenche um polígono com antisserrilhado.
pub fn fill_polygon(img: &mut RgbaImage, color: [u8; 4], pts: &[(f32, f32)]) {
    if color[3] == 0 {
        return;
    }
    let Some((x0, y0, m)) = mascara(pts, img.dimensions()) else { return };
    let ca = color[3] as f32 / 255.0;
    for y in 0..m.height() {
        for x in 0..m.width() {
            let c = m.data()[(y * m.width() + x) as usize];
            if c > 0 {
                blend(img.get_pixel_mut(x0 + x, y0 + y), color, ca * c as f32 / 255.0);
            }
        }
    }
}

/// Recorte em forma livre: a caixa do traço, com tudo que está fora dele transparente.
pub fn recorte_livre(img: &RgbaImage, pts: &[(f32, f32)]) -> Option<(RgbaImage, Vec<(f32, f32)>)> {
    let (x0, y0, m) = mascara(pts, img.dimensions())?;
    if m.width() < 2 || m.height() < 2 || m.data().iter().all(|c| *c == 0) {
        return None;
    }
    let mut out = image::imageops::crop_imm(img, x0, y0, m.width(), m.height()).to_image();
    for (p, c) in out.pixels_mut().zip(m.data()) {
        p[3] = (p[3] as u32 * *c as u32 / 255) as u8;
        if p[3] == 0 {
            // Nada do que ficou de fora vai escondido no arquivo.
            *p = image::Rgba([0, 0, 0, 0]);
        }
    }
    Some((out, pts.iter().map(|p| (p.0 - x0 as f32, p.1 - y0 as f32)).collect()))
}

/// Encolhe a seleção até o conteúdo: tira das beiradas o que é da mesma cor do fundo.
pub fn ao_conteudo(img: &RgbaImage, r: PxRect) -> PxRect {
    let fundo = *img.get_pixel(r.x, r.y);
    let igual = |x: u32, y: u32| img.get_pixel(x, y).0.iter().zip(fundo.0).all(|(a, b)| a.abs_diff(b) <= 10);
    let (mut x0, mut y0, mut x1, mut y1) = (r.x, r.y, r.x + r.w, r.y + r.h);
    while y0 < y1 && (x0..x1).all(|x| igual(x, y0)) {
        y0 += 1;
    }
    if y0 == y1 {
        return r; // tudo de uma cor só: não há o que ajustar
    }
    while (x0..x1).all(|x| igual(x, y1 - 1)) {
        y1 -= 1;
    }
    while (y0..y1).all(|y| igual(x0, y)) {
        x0 += 1;
    }
    while (y0..y1).all(|y| igual(x1 - 1, y)) {
        x1 -= 1;
    }
    PxRect { x: x0, y: y0, w: x1 - x0, h: y1 - y0 }
}

/// Contorno da captura: por dentro da borda (ou ao longo do traço da forma livre).
pub fn contorno(img: &mut RgbaImage, traco: Option<&[(f32, f32)]>, color: [u8; 4], largura: u32) {
    let (w, h) = img.dimensions();
    match traco {
        Some(t) => {
            let mut points = t.to_vec();
            points.extend(t.first().copied());
            draw_stroke(img, &Stroke { color, width: largura as f32 * 2.0, points });
        }
        None => {
            for (x, y, p) in img.enumerate_pixels_mut() {
                if x < largura || y < largura || x + largura >= w || y + largura >= h {
                    *p = image::Rgba([color[0], color[1], color[2], 255]);
                }
            }
        }
    }
}

/// Sem transparência (JPEG, impressão): o fundo vira branco.
pub fn achatar(img: &mut RgbaImage) {
    for p in img.pixels_mut() {
        if p[3] < 255 {
            let a = p[3] as f32 / 255.0;
            for c in 0..3 {
                p[c] = (p[c] as f32 * a + 255.0 * (1.0 - a)).round() as u8;
            }
            p[3] = 255;
        }
    }
}

pub fn blend(p: &mut image::Rgba<u8>, color: [u8; 4], a: f32) {
    let da = p[3] as f32 / 255.0;
    let total = a + da * (1.0 - a);
    if total <= 0.0 {
        return;
    }
    // Sobre um pixel transparente (forma livre) a cor não pode escurecer.
    for c in 0..3 {
        p[c] = ((color[c] as f32 * a + p[c] as f32 * da * (1.0 - a)) / total).round() as u8;
    }
    p[3] = (total * 255.0).round() as u8;
}

fn dist_point_segment(px: f32, py: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (vx, vy) = (b.0 - a.0, b.1 - a.1);
    let (wx, wy) = (px - a.0, py - a.1);
    let len2 = vx * vx + vy * vy;
    let t = if len2 <= f32::EPSILON { 0.0 } else { ((wx * vx + wy * vy) / len2).clamp(0.0, 1.0) };
    let (cx, cy) = (a.0 + t * vx, a.1 + t * vy);
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}

/// Desenha um traço na imagem. A cobertura de cada pixel é o máximo entre os
/// segmentos (união), então o marca-texto não escurece onde o traço se cruza,
/// igual ao que o `Path` mostra na tela.
pub fn draw_stroke(img: &mut RgbaImage, stroke: &Stroke) {
    if stroke.points.is_empty() || stroke.color[3] == 0 {
        return;
    }
    let (iw, ih) = img.dimensions();
    let r = (stroke.width / 2.0).max(0.25);
    let pad = r + 1.0;
    let (mut minx, mut miny, mut maxx, mut maxy) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for &(x, y) in &stroke.points {
        minx = minx.min(x);
        miny = miny.min(y);
        maxx = maxx.max(x);
        maxy = maxy.max(y);
    }
    let bx0 = ((minx - pad).floor().max(0.0)) as i64;
    let by0 = ((miny - pad).floor().max(0.0)) as i64;
    let bx1 = ((maxx + pad).ceil().min(iw as f32)) as i64;
    let by1 = ((maxy + pad).ceil().min(ih as f32)) as i64;
    if bx1 <= bx0 || by1 <= by0 {
        return;
    }
    let bw = (bx1 - bx0) as usize;
    let bh = (by1 - by0) as usize;
    let mut mask = vec![0f32; bw * bh];

    let segs: Vec<((f32, f32), (f32, f32))> = if stroke.points.len() == 1 {
        vec![(stroke.points[0], stroke.points[0])]
    } else {
        stroke.points.windows(2).map(|w| (w[0], w[1])).collect()
    };
    for (a, b) in segs {
        let sx0 = ((a.0.min(b.0) - pad).floor() as i64).max(bx0);
        let sy0 = ((a.1.min(b.1) - pad).floor() as i64).max(by0);
        let sx1 = ((a.0.max(b.0) + pad).ceil() as i64).min(bx1);
        let sy1 = ((a.1.max(b.1) + pad).ceil() as i64).min(by1);
        for y in sy0..sy1 {
            let row = (y - by0) as usize * bw;
            for x in sx0..sx1 {
                let d = dist_point_segment(x as f32 + 0.5, y as f32 + 0.5, a, b);
                let cov = (r + 0.5 - d).clamp(0.0, 1.0);
                let m = &mut mask[row + (x - bx0) as usize];
                if cov > *m {
                    *m = cov;
                }
            }
        }
    }

    let ca = stroke.color[3] as f32 / 255.0;
    for y in 0..bh {
        for x in 0..bw {
            let cov = mask[y * bw + x];
            if cov <= 0.0 {
                continue;
            }
            blend(img.get_pixel_mut(bx0 as u32 + x as u32, by0 as u32 + y as u32), stroke.color, ca * cov);
        }
    }
}

/// Imagem final: a captura com todas as anotações aplicadas, na ordem. O texto é
/// desenhado por `text` (no Windows, com GDI e a mesma fonte da interface).
pub fn render(base: &RgbaImage, shapes: &[Shape], text: &dyn Fn(&mut RgbaImage, &Shape)) -> RgbaImage {
    let mut out = base.clone();
    for s in shapes {
        if matches!(s, Shape::Text { .. } | Shape::Emoji { .. }) {
            text(&mut out, s);
            continue;
        }
        if let Shape::Redact { a, b } = s {
            let (x0, y0, x1, y1) = tarja_px(*a, *b, out.dimensions());
            for y in y0..y1 {
                for x in x0..x1 {
                    out.put_pixel(x, y, image::Rgba([0, 0, 0, 255]));
                }
            }
            continue;
        }
        for p in s.prims() {
            match p {
                Prim::Stroke(st) => draw_stroke(&mut out, &st),
                Prim::Fill { color, points } => fill_polygon(&mut out, color, &points),
            }
        }
    }
    out
}

/// Retângulo em pixels inteiros (x, y, largura, altura).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PxRect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// Converte uma seleção feita em pixels lógicos do Slint, numa janela de tamanho
/// lógico `win_w` × `win_h` que mostra a imagem esticada inteira, para pixels
/// físicos da imagem (`img_w` × `img_h`). Normaliza larguras negativas e recorta
/// nas bordas. `None` se sobrar menos de 1 px.
pub fn logical_to_image_rect(
    (lx, ly, lw, lh): (f32, f32, f32, f32),
    (win_w, win_h): (f32, f32),
    (img_w, img_h): (u32, u32),
) -> Option<PxRect> {
    if win_w <= 0.0 || win_h <= 0.0 || img_w == 0 || img_h == 0 {
        return None;
    }
    let sx = img_w as f32 / win_w;
    let sy = img_h as f32 / win_h;
    let (x0, x1) = if lw < 0.0 { (lx + lw, lx) } else { (lx, lx + lw) };
    let (y0, y1) = if lh < 0.0 { (ly + lh, ly) } else { (ly, ly + lh) };
    let px0 = (x0 * sx).round().clamp(0.0, img_w as f32) as u32;
    let py0 = (y0 * sy).round().clamp(0.0, img_h as f32) as u32;
    let px1 = (x1 * sx).round().clamp(0.0, img_w as f32) as u32;
    let py1 = (y1 * sy).round().clamp(0.0, img_h as f32) as u32;
    (px1 > px0 && py1 > py0).then(|| PxRect { x: px0, y: py0, w: px1 - px0, h: py1 - py0 })
}

/// Ponto lógico → pixel da imagem (mesma escala de `logical_to_image_rect`).
pub fn logical_to_image_point(lx: f32, ly: f32, (win_w, win_h): (f32, f32), (img_w, img_h): (u32, u32)) -> (f32, f32) {
    (lx * img_w as f32 / win_w.max(1.0), ly * img_h as f32 / win_h.max(1.0))
}

/// Pixel da imagem → ponto lógico (inverso de `logical_to_image_point`).
pub fn image_to_logical(px: f32, py: f32, (win_w, win_h): (f32, f32), (img_w, img_h): (u32, u32)) -> (f32, f32) {
    (px * win_w / img_w.max(1) as f32, py * win_h / img_h.max(1) as f32)
}

/// Recorta a imagem e desloca as anotações para o novo canto.
pub fn crop(base: &RgbaImage, strokes: &[Shape], r: PxRect) -> (RgbaImage, Vec<Shape>) {
    let img = image::imageops::crop_imm(base, r.x, r.y, r.w, r.h).to_image();
    let strokes = strokes.iter().map(|s| s.translated(-(r.x as f32), -(r.y as f32))).collect();
    (img, strokes)
}

/// Normaliza um retângulo de recorte em pixels de imagem (pode ter vindo
/// "ao contrário" do arrasto) e o limita à imagem.
pub fn normalize_crop(x0: f32, y0: f32, x1: f32, y1: f32, (img_w, img_h): (u32, u32)) -> Option<PxRect> {
    let (ax, bx) = (x0.min(x1), x0.max(x1));
    let (ay, by) = (y0.min(y1), y0.max(y1));
    let ax = ax.round().clamp(0.0, img_w as f32) as u32;
    let bx = bx.round().clamp(0.0, img_w as f32) as u32;
    let ay = ay.round().clamp(0.0, img_h as f32) as u32;
    let by = by.round().clamp(0.0, img_h as f32) as u32;
    (bx > ax && by > ay).then(|| PxRect { x: ax, y: ay, w: bx - ax, h: by - ay })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn white(w: u32, h: u32) -> RgbaImage {
        RgbaImage::from_pixel(w, h, Rgba([255, 255, 255, 255]))
    }

    #[test]
    fn mapping_scale_150() {
        // Monitor 2880×1620 físicos a 150%: janela lógica 1920×1080.
        let r = logical_to_image_rect((100.0, 50.0, 200.0, 100.0), (1920.0, 1080.0), (2880, 1620)).unwrap();
        assert_eq!(r, PxRect { x: 150, y: 75, w: 300, h: 150 });
    }

    #[test]
    fn mapping_negative_and_clamped() {
        // Arrasto da direita para a esquerda e passando da borda.
        let r = logical_to_image_rect((300.0, 200.0, -400.0, -50.0), (1000.0, 500.0), (2000, 1000)).unwrap();
        assert_eq!(r, PxRect { x: 0, y: 300, w: 600, h: 100 });
        assert!(logical_to_image_rect((10.0, 10.0, 0.1, 50.0), (1000.0, 500.0), (1000, 500)).is_none());
    }

    #[test]
    fn mapping_roundtrip_point() {
        let (px, py) = logical_to_image_point(333.0, 111.0, (1280.0, 720.0), (2560, 1440));
        assert_eq!((px, py), (666.0, 222.0));
        assert_eq!(image_to_logical(px, py, (1280.0, 720.0), (2560, 1440)), (333.0, 111.0));
    }

    #[test]
    fn pen_stroke_is_burned_with_antialias() {
        let mut img = white(40, 20);
        let s = Stroke { color: [255, 0, 0, 255], width: 3.0, points: vec![(5.0, 10.0), (35.0, 10.0)] };
        draw_stroke(&mut img, &s);
        // Centro do traço: vermelho puro.
        assert_eq!(img.get_pixel(20, 9).0, [255, 0, 0, 255]);
        assert_eq!(img.get_pixel(20, 10).0, [255, 0, 0, 255]);
        // Longe do traço: intocado.
        assert_eq!(img.get_pixel(20, 2).0, [255, 255, 255, 255]);
        // Borda: valor intermediário (antisserrilhado). Centro do pixel y=11 está a 1,5 px do eixo.
        let edge = img.get_pixel(20, 11).0;
        assert!(edge[1] > 0 && edge[1] < 255, "borda sem suavização: {edge:?}");
    }

    #[test]
    fn highlighter_does_not_darken_on_overlap() {
        let mut img = white(30, 30);
        // Traço que volta sobre si mesmo.
        let s = Stroke {
            color: [255, 255, 0, 102],
            width: 6.0,
            points: vec![(5.0, 15.0), (25.0, 15.0), (5.0, 15.0)],
        };
        draw_stroke(&mut img, &s);
        let p = img.get_pixel(15, 15).0;
        // Uma camada só: 255*(1-0.4) = 153 no azul.
        assert_eq!(p[2], 153);
        assert_eq!(p[0], 255);
    }

    #[test]
    fn single_point_draws_a_dot() {
        let mut img = white(10, 10);
        draw_stroke(&mut img, &Stroke { color: [0, 0, 0, 255], width: 4.0, points: vec![(5.0, 5.0)] });
        assert_eq!(img.get_pixel(5, 5).0, [0, 0, 0, 255]);
        assert_eq!(img.get_pixel(0, 0).0, [255, 255, 255, 255]);
    }

    #[test]
    fn stroke_outside_image_is_safe() {
        let mut img = white(10, 10);
        draw_stroke(&mut img, &Stroke { color: [0, 0, 0, 255], width: 4.0, points: vec![(-50.0, -50.0), (-20.0, 80.0)] });
        assert!(img.pixels().all(|p| p.0 == [255, 255, 255, 255]));
    }

    #[test]
    fn eraser_hit_test() {
        let s = Stroke { color: [0, 0, 0, 255], width: 4.0, points: vec![(0.0, 0.0), (10.0, 0.0)] };
        assert!(s.hit(5.0, 3.0, 1.5));
        assert!(!s.hit(5.0, 6.0, 1.5));
    }

    #[test]
    fn crop_moves_strokes() {
        let base = white(100, 80);
        let s = Stroke { color: [0, 0, 0, 255], width: 2.0, points: vec![(20.0, 30.0), (40.0, 30.0)] };
        let (img, shapes) = crop(&base, &[Shape::Ink(s)], PxRect { x: 10, y: 20, w: 50, h: 40 });
        assert_eq!(img.dimensions(), (50, 40));
        let Shape::Ink(s) = &shapes[0] else { panic!() };
        assert_eq!(s.points, vec![(10.0, 10.0), (30.0, 10.0)]);
        assert_eq!(normalize_crop(60.0, 70.0, 10.0, -5.0, (100, 80)), Some(PxRect { x: 10, y: 0, w: 50, h: 70 }));
    }

    #[test]
    fn svg_commands_format() {
        let s = Stroke { color: [0, 0, 0, 255], width: 2.0, points: vec![(1.0, 2.0), (3.5, 4.25)] };
        assert_eq!(s.svg_commands(), "M 1.00 2.00 L 3.50 4.25");
    }

    #[test]
    fn rectangle_and_ellipse_are_burned() {
        let shapes = [
            Shape::Rect { a: (10.0, 10.0), b: (50.0, 40.0), color: [255, 0, 0, 255], width: 3.0, fill: None },
            Shape::Ellipse { a: (60.0, 10.0), b: (100.0, 50.0), color: [0, 0, 255, 255], width: 3.0, fill: None },
        ];
        let out = render(&white(110, 60), &shapes, &|_, _| {});
        assert_eq!(out.get_pixel(30, 10).0, [255, 0, 0, 255]); // borda de cima
        assert_eq!(out.get_pixel(30, 25).0, [255, 255, 255, 255]); // dentro: vazio
        assert_eq!(out.get_pixel(60, 30).0, [0, 0, 255, 255]); // lado esquerdo da elipse
        assert_eq!(out.get_pixel(80, 30).0, [255, 255, 255, 255]);
        assert_eq!(out.get_pixel(61, 11).0, [255, 255, 255, 255]); // canto fora da elipse
    }

    #[test]
    fn arrow_has_a_filled_head() {
        let arrow = Shape::Line { a: (5.0, 30.0), b: (95.0, 30.0), color: [0, 0, 0, 255], width: 4.0, arrow: true };
        let out = render(&white(100, 60), &[arrow.clone()], &|_, _| {});
        // Ponta larga perto de b, haste fina antes.
        assert_eq!(out.get_pixel(80, 24).0, [0, 0, 0, 255]);
        assert_eq!(out.get_pixel(40, 24).0, [255, 255, 255, 255]);
        assert_eq!(out.get_pixel(40, 30).0, [0, 0, 0, 255]);
        assert!(arrow.hit(82.0, 25.0, 0.0));
        assert!(!arrow.hit(40.0, 20.0, 1.0));
        let line = Shape::Line { a: (5.0, 30.0), b: (95.0, 30.0), color: [0, 0, 0, 255], width: 4.0, arrow: false };
        let out = render(&white(100, 60), &[line], &|_, _| {});
        assert_eq!(out.get_pixel(80, 24).0, [255, 255, 255, 255]);
    }

    #[test]
    fn text_uses_the_callback_in_order_and_hits_its_box() {
        let t = Shape::Text { x: 10.0, y: 10.0, text: "Oi".into(), color: [0, 0, 0, 255], size: 20.0, w: 30.0, h: 24.0 };
        let pen = Shape::Ink(Stroke { color: [255, 0, 0, 255], width: 4.0, points: vec![(0.0, 20.0), (60.0, 20.0)] });
        let out = render(&white(60, 40), &[t.clone(), pen], &|img, _| {
            for y in 10..34 {
                for x in 10..40 {
                    img.put_pixel(x, y, image::Rgba([0, 255, 0, 255]));
                }
            }
        });
        assert_eq!(out.get_pixel(20, 20).0, [255, 0, 0, 255]); // caneta por cima do texto
        assert_eq!(out.get_pixel(20, 30).0, [0, 255, 0, 255]);
        assert!(t.hit(25.0, 20.0, 0.0));
        assert!(!t.hit(50.0, 20.0, 2.0));
        assert_eq!(t.translated(-5.0, -5.0), Shape::Text { x: 5.0, y: 5.0, text: "Oi".into(), color: [0, 0, 0, 255], size: 20.0, w: 30.0, h: 24.0 });
    }

    #[test]
    fn fill_svg_is_closed() {
        let p = Prim::Fill { color: [0, 0, 0, 255], points: vec![(0.0, 0.0), (4.0, 0.0), (2.0, 3.0)] };
        assert_eq!(p.svg_commands(), "M 0.00 0.00 L 4.00 0.00 L 2.00 3.00 Z");
    }

    #[test]
    fn preenchimento_com_e_sem_contorno() {
        let so_dentro = Shape::Rect { a: (10.0, 10.0), b: (40.0, 40.0), color: [255, 0, 0, 255], width: 0.0, fill: Some([0, 0, 255, 128]) };
        let out = render(&white(50, 50), &[so_dentro.clone()], &|_, _| {});
        assert_eq!(out.get_pixel(25, 25).0, [127, 127, 255, 255]);
        assert_eq!(out.get_pixel(5, 25).0, [255, 255, 255, 255]);
        assert!(so_dentro.hit(25.0, 25.0, 0.0), "forma cheia é pega pelo meio");
        let so_borda = Shape::Rect { a: (10.0, 10.0), b: (40.0, 40.0), color: [255, 0, 0, 255], width: 4.0, fill: None };
        assert!(!so_borda.hit(25.0, 25.0, 1.0));
    }

    #[test]
    fn tarja_apaga_de_verdade() {
        let base = RgbaImage::from_fn(40, 20, |x, y| Rgba([x as u8 * 6, y as u8 * 12, 77, 255]));
        // Beiradas quebradas: arredonda para fora.
        let out = render(&base, &[Shape::Redact { a: (30.4, 12.6), b: (10.7, 4.2) }], &|_, _| {});
        for y in 4..13 {
            for x in 10..31 {
                assert_eq!(out.get_pixel(x, y).0, [0, 0, 0, 255], "{x},{y}");
            }
        }
        assert_eq!(out.get_pixel(9, 8), base.get_pixel(9, 8));
        assert_eq!(out.get_pixel(20, 13), base.get_pixel(20, 13));
    }

    #[test]
    fn forma_livre_fica_transparente_fora() {
        let base = RgbaImage::from_pixel(60, 60, Rgba([200, 10, 10, 255]));
        let tri = [(10.0, 10.0), (50.0, 10.0), (10.0, 50.0)];
        let (img, t) = recorte_livre(&base, &tri).unwrap();
        assert_eq!(img.dimensions(), (40, 40));
        assert_eq!(img.get_pixel(3, 3).0, [200, 10, 10, 255]);
        assert_eq!(img.get_pixel(38, 38).0, [0, 0, 0, 0], "fora do traço não sobra nem a cor");
        assert_eq!(t[0], (0.0, 0.0));
        assert!(recorte_livre(&base, &tri[..2]).is_none());
        assert!(recorte_livre(&base, &[(5.0, 5.0); 4]).is_none());
        let mut j = img.clone();
        achatar(&mut j);
        assert_eq!(j.get_pixel(38, 38).0, [255, 255, 255, 255]);
    }

    #[test]
    fn contorno_fica_por_dentro() {
        let mut img = white(20, 20);
        contorno(&mut img, None, [1, 2, 3, 255], 2);
        assert_eq!(img.get_pixel(1, 10).0, [1, 2, 3, 255]);
        assert_eq!(img.get_pixel(2, 10).0, [255, 255, 255, 255]);
        assert_eq!(img.get_pixel(18, 10).0, [1, 2, 3, 255]);
    }

    #[test]
    fn mover_e_redimensionar() {
        let l = Shape::Line { a: (30.0, 10.0), b: (10.0, 10.0), color: [0; 4], width: 2.0, arrow: true };
        let Shape::Line { a, b, .. } = l.na_caixa(Caixa { x: 0.0, y: 5.0, w: 40.0, h: 20.0 }) else { panic!() };
        assert_eq!((a, b), ((40.0, 5.0), (0.0, 5.0)), "linha reta não vira torta nem divide por zero");
        let i = Shape::Ink(Stroke { color: [0; 4], width: 1.0, points: vec![(0.0, 0.0), (10.0, 10.0)] });
        let Shape::Ink(s) = i.na_caixa(Caixa { x: 20.0, y: 0.0, w: -20.0, h: 5.0 }) else { panic!() };
        assert_eq!(s.points, vec![(20.0, 0.0), (0.0, 5.0)]);
        let e = Shape::Emoji { x: 0.0, y: 0.0, size: 10.0, ch: 'a' };
        assert_eq!(e.na_caixa(Caixa { x: 30.0, y: 30.0, w: -20.0, h: -20.0 }), Shape::Emoji { x: 10.0, y: 10.0, size: 20.0, ch: 'a' });
        let c = Caixa { x: 3.0, y: 4.0, w: 5.0, h: 6.0 };
        let r = Shape::Rect { a: (0.0, 0.0), b: (2.0, 2.0), color: [0; 4], width: 1.0, fill: None };
        assert_eq!(r.na_caixa(c).caixa(), c);
    }

    #[test]
    fn selecao_encolhe_ate_o_conteudo() {
        let mut img = RgbaImage::from_pixel(100, 80, image::Rgba([240, 240, 240, 255]));
        for y in 30..50 {
            for x in 20..70 {
                img.put_pixel(x, y, image::Rgba([20, 90, 200, 255]));
            }
        }
        let r = PxRect { x: 5, y: 5, w: 90, h: 70 };
        assert_eq!(ao_conteudo(&img, r), PxRect { x: 20, y: 30, w: 50, h: 20 });
        let liso = PxRect { x: 0, y: 0, w: 15, h: 15 };
        assert_eq!(ao_conteudo(&img, liso), liso);
    }
}
