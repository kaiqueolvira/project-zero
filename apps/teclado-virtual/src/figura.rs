//! Emojis coloridos (mesmo desenho da Ferramenta de Captura): a fonte "Segoe UI Emoji" do
//! Windows é lida e os desenhos coloridos (tabela COLR) são pintados numa imagem.

use std::sync::OnceLock;
use tiny_skia::{FillRule, Mask, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Point, Rect, Shader, SpreadMode, Transform};
use ttf_parser::colr::{self, CompositeMode};
use ttf_parser::{Face, GlyphId, OutlineBuilder, RgbaColor};

fn fonte() -> Option<&'static [u8]> {
    static F: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    F.get_or_init(|| {
        let win = std::env::var_os("WINDIR").unwrap_or_else(|| r"C:\Windows".into());
        std::fs::read(std::path::PathBuf::from(win).join("Fonts").join("seguiemj.ttf")).ok()
    })
    .as_deref()
}

struct Contorno(PathBuilder);

impl OutlineBuilder for Contorno {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, y);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.0.quad_to(x1, y1, x, y);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.0.cubic_to(x1, y1, x2, y2, x, y);
    }
    fn close(&mut self) {
        self.0.close();
    }
}

/// Recebe as ordens de pintura da fonte. Os caminhos já são guardados em pixels da imagem.
struct Pintor<'a> {
    face: &'a Face<'a>,
    camadas: Vec<(Pixmap, tiny_skia::BlendMode)>,
    recortes: Vec<Mask>,
    transf: Vec<Transform>,
    contorno: Option<Path>,
}

fn cor(c: RgbaColor) -> tiny_skia::Color {
    tiny_skia::Color::from_rgba8(c.red, c.green, c.blue, c.alpha)
}

fn estende(e: colr::GradientExtend) -> SpreadMode {
    match e {
        colr::GradientExtend::Pad => SpreadMode::Pad,
        colr::GradientExtend::Repeat => SpreadMode::Repeat,
        colr::GradientExtend::Reflect => SpreadMode::Reflect,
    }
}

fn paradas(it: impl Iterator<Item = colr::ColorStop>) -> Vec<tiny_skia::GradientStop> {
    it.map(|s| tiny_skia::GradientStop::new(s.stop_offset, cor(s.color))).collect()
}

impl Pintor<'_> {
    fn atual(&self) -> Transform {
        *self.transf.last().unwrap()
    }

    fn recorta(&mut self, p: Option<Path>) {
        let (w, h) = (self.camadas[0].0.width(), self.camadas[0].0.height());
        let mut m = Mask::new(w, h).unwrap();
        if let Some(p) = p {
            m.fill_path(&p, FillRule::Winding, true, Transform::identity());
        }
        if let Some(antes) = self.recortes.last() {
            for (a, b) in m.data_mut().iter_mut().zip(antes.data()) {
                *a = (*a as u16 * *b as u16 / 255) as u8;
            }
        }
        self.recortes.push(m);
    }
}

impl<'a> colr::Painter<'a> for Pintor<'a> {
    fn outline_glyph(&mut self, id: GlyphId) {
        let mut b = Contorno(PathBuilder::new());
        self.contorno = self.face.outline_glyph(id, &mut b).and_then(|_| b.0.finish()).and_then(|p| p.transform(self.atual()));
    }

    fn paint(&mut self, paint: colr::Paint<'a>) {
        let t = self.atual();
        let c = self.face.variation_coordinates();
        let p = |x, y| Point::from_xy(x, y);
        let sh = match paint {
            colr::Paint::Solid(k) => Some(Shader::SolidColor(cor(k))),
            colr::Paint::LinearGradient(g) => {
                // Três pontos: a direção real é perpendicular à linha p0–p2.
                let (nx, ny) = (-(g.y2 - g.y0), g.x2 - g.x0);
                let n2 = nx * nx + ny * ny;
                let (x1, y1) = if n2 > 0.0 {
                    let k = ((g.x1 - g.x0) * nx + (g.y1 - g.y0) * ny) / n2;
                    (g.x0 + nx * k, g.y0 + ny * k)
                } else {
                    (g.x1, g.y1)
                };
                tiny_skia::LinearGradient::new(p(g.x0, g.y0), p(x1, y1), paradas(g.stops(0, c)), estende(g.extend), t)
            }
            colr::Paint::RadialGradient(g) => tiny_skia::RadialGradient::new(
                p(g.x0, g.y0),
                g.r0,
                p(g.x1, g.y1),
                g.r1,
                paradas(g.stops(0, self.face.variation_coordinates())),
                estende(g.extend),
                t,
            ),
            colr::Paint::SweepGradient(g) => tiny_skia::SweepGradient::new(
                p(g.center_x, g.center_y),
                g.start_angle * 180.0,
                g.end_angle * 180.0,
                paradas(g.stops(0, self.face.variation_coordinates())),
                estende(g.extend),
                t,
            ),
        };
        let (Some(shader), Some(path)) = (sh, &self.contorno) else { return };
        let tinta = Paint { shader, anti_alias: true, ..Default::default() };
        if let Some((px, _)) = self.camadas.last_mut() {
            px.fill_path(path, &tinta, FillRule::Winding, Transform::identity(), self.recortes.last());
        }
    }

    fn push_clip(&mut self) {
        let p = self.contorno.clone();
        self.recorta(p);
    }

    fn push_clip_box(&mut self, b: colr::ClipBox) {
        let p = Rect::from_ltrb(b.x_min, b.y_min, b.x_max, b.y_max).map(PathBuilder::from_rect).and_then(|p| p.transform(self.atual()));
        self.recorta(p);
    }

    fn pop_clip(&mut self) {
        self.recortes.pop();
    }

    fn push_layer(&mut self, mode: CompositeMode) {
        use tiny_skia::BlendMode as B;
        let m = match mode {
            CompositeMode::Clear => B::Clear,
            CompositeMode::Source => B::Source,
            CompositeMode::Destination => B::Destination,
            CompositeMode::SourceOver => B::SourceOver,
            CompositeMode::DestinationOver => B::DestinationOver,
            CompositeMode::SourceIn => B::SourceIn,
            CompositeMode::DestinationIn => B::DestinationIn,
            CompositeMode::SourceOut => B::SourceOut,
            CompositeMode::DestinationOut => B::DestinationOut,
            CompositeMode::SourceAtop => B::SourceAtop,
            CompositeMode::DestinationAtop => B::DestinationAtop,
            CompositeMode::Xor => B::Xor,
            CompositeMode::Plus => B::Plus,
            CompositeMode::Screen => B::Screen,
            CompositeMode::Overlay => B::Overlay,
            CompositeMode::Darken => B::Darken,
            CompositeMode::Lighten => B::Lighten,
            CompositeMode::ColorDodge => B::ColorDodge,
            CompositeMode::ColorBurn => B::ColorBurn,
            CompositeMode::HardLight => B::HardLight,
            CompositeMode::SoftLight => B::SoftLight,
            CompositeMode::Difference => B::Difference,
            CompositeMode::Exclusion => B::Exclusion,
            CompositeMode::Multiply => B::Multiply,
            CompositeMode::Hue => B::Hue,
            CompositeMode::Saturation => B::Saturation,
            CompositeMode::Color => B::Color,
            CompositeMode::Luminosity => B::Luminosity,
        };
        let (w, h) = (self.camadas[0].0.width(), self.camadas[0].0.height());
        self.camadas.push((Pixmap::new(w, h).unwrap(), m));
    }

    fn pop_layer(&mut self) {
        if self.camadas.len() < 2 {
            return;
        }
        let Some((cima, modo)) = self.camadas.pop() else { return };
        if let Some((baixo, _)) = self.camadas.last_mut() {
            let p = PixmapPaint { blend_mode: modo, ..Default::default() };
            baixo.draw_pixmap(0, 0, cima.as_ref(), &p, Transform::identity(), self.recortes.last());
        }
    }

    fn push_transform(&mut self, t: ttf_parser::Transform) {
        self.transf.push(self.atual().pre_concat(Transform::from_row(t.a, t.b, t.c, t.d, t.e, t.f)));
    }

    fn pop_transform(&mut self) {
        if self.transf.len() > 1 {
            self.transf.pop();
        }
    }
}

/// Pinta o desenho com a escala e o deslocamento dados (fonte tem o Y para cima).
fn pinta(face: &Face, id: GlyphId, lado: u32, k: f32, ox: f32, oy: f32) -> Option<Pixmap> {
    let mut p = Pintor {
        face,
        camadas: vec![(Pixmap::new(lado, lado)?, tiny_skia::BlendMode::SourceOver)],
        recortes: Vec::new(),
        transf: vec![Transform::from_row(k, 0.0, 0.0, -k, ox, oy)],
        contorno: None,
    };
    face.paint_color_glyph(id, 0, RgbaColor::new(0, 0, 0, 255), &mut p)?;
    Some(p.camadas.swap_remove(0).0)
}

/// Caixa do que foi pintado, em pixels.
fn limites(px: &Pixmap) -> Option<(u32, u32, u32, u32)> {
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for (i, p) in px.pixels().iter().enumerate() {
        if p.alpha() > 8 {
            let (x, y) = (i as u32 % px.width(), i as u32 / px.width());
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
        }
    }
    (x1 > x0 && y1 > y0).then_some((x0, y0, x1, y1))
}

/// O emoji num quadrado de `lado` pixels, em RGBA com o alfa já multiplicado.
pub fn imagem(ch: char, lado: u32) -> Option<Vec<u8>> {
    let face = Face::parse(fonte()?, 0).ok()?;
    let id = face.glyph_index(ch)?;
    // Primeira passada pequena, só para saber onde o desenho cai; a segunda ocupa o quadrado.
    let k = 64.0 / (face.units_per_em() as f32 * 2.0);
    let (ox, oy) = (16.0, 48.0);
    let (x0, y0, x1, y1) = limites(&pinta(&face, id, 64, k, ox, oy)?)?;
    let z = (lado as f32 - 1.0) / (x1 - x0).max(y1 - y0) as f32;
    let (cx, cy) = ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0);
    let meio = lado as f32 / 2.0;
    Some(pinta(&face, id, lado, k * z, (ox - cx) * z + meio, (oy - cy) * z + meio)?.take())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn um_em_cada_doze_tem_desenho() {
        desenha(12);
    }

    /// Todos os 519: mais de um minuto sem otimização.
    #[test]
    #[ignore]
    fn todos_tem_desenho() {
        desenha(1);
    }

    fn desenha(passo: usize) {
        for e in crate::emojis::todos().iter().step_by(passo) {
            let i = imagem(e.c, 24).unwrap_or_else(|| panic!("{} não desenhou", e.c));
            assert!(i.chunks(4).filter(|p| p[3] > 150).count() > 12, "{} quase vazio", e.c);
        }
    }
}
