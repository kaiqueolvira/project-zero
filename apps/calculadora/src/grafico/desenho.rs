//! Desenho do gráfico num bitmap: grade, eixos, curvas, equações implícitas e inequações.
//! O mesmo bitmap vai para a tela, para a área de transferência e para o PNG.

use std::collections::HashMap;

use tiny_skia::{Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Rect, Stroke, StrokeDash, Transform};

use super::expr::{Ambiente, Equacao, Forma, No, Rel};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Vista {
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
}

impl Vista {
    /// −10 a 10 em x, com a mesma escala em y.
    pub fn padrao(w: f64, h: f64) -> Self {
        let m = 10.0 * h / w.max(1.0);
        Vista { x0: -10.0, x1: 10.0, y0: -m, y1: m }
    }
    pub fn valida(&self) -> bool {
        let ok = |a: f64, b: f64| a.is_finite() && b.is_finite() && b - a > 1e-10 && b - a < 1e12 && a.abs().max(b.abs()) < (b - a) * 1e8;
        ok(self.x0, self.x1) && ok(self.y0, self.y1)
    }
    pub fn px(&self, x: f64, w: f64) -> f64 {
        (x - self.x0) / (self.x1 - self.x0) * w
    }
    pub fn py(&self, y: f64, h: f64) -> f64 {
        (self.y1 - y) / (self.y1 - self.y0) * h
    }
    pub fn x(&self, px: f64, w: f64) -> f64 {
        self.x0 + px / w * (self.x1 - self.x0)
    }
    pub fn y(&self, py: f64, h: f64) -> f64 {
        self.y1 - py / h * (self.y1 - self.y0)
    }
    /// Aproxima (fator < 1) ou afasta mantendo o ponto (px, py) parado.
    pub fn zoom(&self, fator: f64, px: f64, py: f64, w: f64, h: f64) -> Vista {
        let (cx, cy) = (self.x(px, w), self.y(py, h));
        let v = Vista {
            x0: cx + (self.x0 - cx) * fator,
            x1: cx + (self.x1 - cx) * fator,
            y0: cy + (self.y0 - cy) * fator,
            y1: cy + (self.y1 - cy) * fator,
        };
        if v.valida() { v } else { *self }
    }
    pub fn mover(&self, dx: f64, dy: f64, w: f64, h: f64) -> Vista {
        let (mx, my) = (dx / w * (self.x1 - self.x0), dy / h * (self.y1 - self.y0));
        let v = Vista { x0: self.x0 - mx, x1: self.x1 - mx, y0: self.y0 + my, y1: self.y1 + my };
        if v.valida() { v } else { *self }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Estilo {
    Cheia,
    Tracejada,
    Pontilhada,
}

#[derive(Clone, Debug)]
pub struct Traco {
    pub eq: Equacao,
    pub cor: [u8; 3],
    pub estilo: Estilo,
}

#[derive(Clone, Debug)]
pub struct Cores {
    pub fundo: [u8; 3],
    pub texto: [u8; 3],
    pub suave: [u8; 3],
}

#[derive(Clone, Debug)]
pub struct Pedido {
    pub w: u32,
    pub h: u32,
    /// Pixels físicos por pixel lógico.
    pub escala: f32,
    pub vista: Vista,
    pub tracos: Vec<Traco>,
    pub amb: Ambiente,
    pub grade: bool,
    pub eixos: bool,
    /// Espessura das curvas, em pixels lógicos.
    pub espessura: f32,
    pub cores: Cores,
}

type Linha = Vec<(f64, f64)>;

/// Pontos da curva y = f(x) em pixels. Cada `Linha` é um ramo: nada é ligado por cima de uma
/// descontinuidade (tan x, 1/x, ⌊x⌋) nem fora do domínio.
pub fn curva(f: &dyn Fn(f64) -> f64, v: &Vista, w: f64, h: f64) -> Vec<Linha> {
    struct C<'a> {
        f: &'a dyn Fn(f64) -> f64,
        v: Vista,
        w: f64,
        h: f64,
        resta: u32,
        saida: Vec<Linha>,
    }
    type P = (f64, Option<f64>);
    impl C<'_> {
        fn ponto(&mut self, px: f64) -> P {
            self.resta = self.resta.saturating_sub(1);
            let y = (self.f)(self.v.x(px, self.w));
            // Longe da tela vira uma altura fixa: só importa o lado para onde a curva foi.
            let py = if y.is_nan() { None } else { Some(self.v.py(y, self.h).clamp(-3.0 * self.h, 4.0 * self.h)) };
            (px, py)
        }
        fn abre(&mut self, p: P) {
            if let Some(y) = p.1 {
                self.saida.push(vec![(p.0, y)]);
            }
        }
        fn vai(&mut self, p: P) {
            if let (Some(y), Some(l)) = (p.1, self.saida.last_mut()) {
                l.push((p.0, y));
            }
        }
        fn liga(&mut self, a: P, b: P, prof: u32) {
            match (a.1, b.1) {
                (None, None) => {}
                (Some(ya), Some(yb)) => {
                    if (ya - yb).abs() <= 3.0 || self.resta == 0 {
                        self.vai(b);
                    } else if prof == 0 {
                        self.abre(b);
                    } else {
                        let m = self.ponto((a.0 + b.0) / 2.0);
                        self.liga(a, m, prof - 1);
                        self.liga(m, b, prof - 1);
                    }
                }
                // Borda do domínio: leva a curva até ela.
                (Some(_), None) => {
                    let (mut dentro, mut fora) = (a, b);
                    for _ in 0..24 {
                        let m = self.ponto((dentro.0 + fora.0) / 2.0);
                        if m.1.is_some() { dentro = m } else { fora = m }
                    }
                    if dentro.0 > a.0 && prof > 0 {
                        self.liga(a, dentro, prof - 1);
                    }
                }
                (None, Some(_)) => {
                    let (mut dentro, mut fora) = (b, a);
                    for _ in 0..24 {
                        let m = self.ponto((dentro.0 + fora.0) / 2.0);
                        if m.1.is_some() { dentro = m } else { fora = m }
                    }
                    self.abre(dentro);
                    if dentro.0 < b.0 && prof > 0 {
                        self.liga(dentro, b, prof - 1);
                    }
                }
            }
        }
    }
    let mut c = C { f, v: *v, w, h, resta: 400_000, saida: vec![] };
    let n = (w * 2.0).ceil() as usize;
    let mut a = c.ponto(0.0);
    c.abre(a);
    for i in 1..=n {
        let b = c.ponto(i as f64 / n as f64 * w);
        c.liga(a, b, 18);
        a = b;
    }
    c.saida.retain(|l| l.len() > 1);
    c.saida
}

/// Contorno F(x, y) = 0 (marching squares), com os pedaços emendados em linhas.
pub fn contorno(f: &dyn Fn(f64, f64) -> f64, v: &Vista, w: f64, h: f64, passo: f64) -> Vec<Linha> {
    let (nx, ny) = ((w / passo).ceil() as usize + 1, (h / passo).ceil() as usize + 1);
    // Um pequeno desvio evita que a curva passe exatamente pelos nós (x = 3, por exemplo).
    let no = |i: usize| (i as f64 - 0.317) * passo;
    let val = |px: f64, py: f64| f(v.x(px, w), v.y(py, h));
    let g: Vec<f64> = (0..=ny).flat_map(|j| (0..=nx).map(move |i| (i, j))).map(|(i, j)| val(no(i), no(j))).collect();
    let em = |i: usize, j: usize| g[j * (nx + 1) + i];

    // Cruzamento em cada aresta: horizontal (i,j)-(i+1,j) = 2k; vertical (i,j)-(i,j+1) = 2k+1.
    let mut cruz: HashMap<usize, Option<(f64, f64)>> = HashMap::new();
    let mut acha = |i: usize, j: usize, vert: bool| -> Option<(f64, f64)> {
        let id = 2 * (j * (nx + 1) + i) + vert as usize;
        *cruz.entry(id).or_insert_with(|| {
            let (a, b) = (em(i, j), if vert { em(i, j + 1) } else { em(i + 1, j) });
            if !a.is_finite() || !b.is_finite() || (a < 0.0) == (b < 0.0) {
                return None;
            }
            let p = |t: f64| if vert { (no(i), no(j) + t * passo) } else { (no(i) + t * passo, no(j)) };
            let (mut lo, mut hi) = (0.0, 1.0);
            for _ in 0..10 {
                let m = (lo + hi) / 2.0;
                let q = p(m);
                if (val(q.0, q.1) < 0.0) == (a < 0.0) { lo = m } else { hi = m }
            }
            let q = p((lo + hi) / 2.0);
            // Num polo ou degrau o sinal troca, mas o valor não vai a zero.
            let r = val(q.0, q.1).abs();
            (r <= a.abs().max(b.abs()) * 0.1).then_some(q)
        })
    };
    let mut segs: Vec<[usize; 2]> = vec![];
    let mut pontos: HashMap<usize, (f64, f64)> = HashMap::new();
    for j in 0..ny {
        for i in 0..nx {
            let k = [
                (2 * (j * (nx + 1) + i), acha(i, j, false)),
                (2 * (j * (nx + 1) + i + 1) + 1, acha(i + 1, j, true)),
                (2 * ((j + 1) * (nx + 1) + i), acha(i, j + 1, false)),
                (2 * (j * (nx + 1) + i) + 1, acha(i, j, true)),
            ];
            let c: Vec<usize> = k.iter().filter(|(_, p)| p.is_some()).map(|(id, _)| *id).collect();
            for (id, p) in k {
                if let Some(p) = p {
                    pontos.insert(id, p);
                }
            }
            match c.len() {
                2 => segs.push([c[0], c[1]]),
                4 => {
                    // Sela: o valor no centro decide como ligar.
                    let centro = val(no(i) + passo / 2.0, no(j) + passo / 2.0);
                    if (centro < 0.0) == (em(i, j) < 0.0) {
                        segs.push([c[0], c[1]]);
                        segs.push([c[2], c[3]]);
                    } else {
                        segs.push([c[0], c[3]]);
                        segs.push([c[1], c[2]]);
                    }
                }
                _ => {}
            }
        }
    }
    let mut viz: HashMap<usize, Vec<usize>> = HashMap::new();
    for (n, s) in segs.iter().enumerate() {
        viz.entry(s[0]).or_default().push(n);
        viz.entry(s[1]).or_default().push(n);
    }
    let mut usado = vec![false; segs.len()];
    let mut saida = vec![];
    // Primeiro as linhas abertas (começam numa ponta), depois as fechadas.
    for so_pontas in [true, false] {
        for n in 0..segs.len() {
            if usado[n] {
                continue;
            }
            let Some(ini) = segs[n].iter().find(|e| !so_pontas || viz[e].len() == 1).copied() else { continue };
            let (mut aqui, mut linha) = (ini, vec![pontos[&ini]]);
            while let Some(s) = viz[&aqui].iter().find(|s| !usado[**s]).copied() {
                usado[s] = true;
                aqui = if segs[s][0] == aqui { segs[s][1] } else { segs[s][0] };
                linha.push(pontos[&aqui]);
            }
            saida.push(linha);
        }
    }
    saida
}

/// Passo "redondo" da grade (1, 2 ou 5 × 10ⁿ) com pelo menos `min_px` entre as linhas.
pub fn passo_grade(unid_por_px: f64, min_px: f64) -> f64 {
    let alvo = unid_por_px * min_px;
    let base = 10f64.powf(alvo.log10().floor());
    [1.0, 2.0, 5.0, 10.0].iter().map(|k| k * base).find(|p| *p >= alvo * 0.999).unwrap_or(10.0 * base)
}

pub fn rotulo(v: f64, passo: f64) -> String {
    let m = v.abs().max(passo);
    if m >= 1e6 || passo < 1e-5 {
        let s = format!("{v:.3e}");
        let (a, e) = s.split_once('e').unwrap_or((&s, "0"));
        let a = if a.contains('.') { a.trim_end_matches('0').trim_end_matches('.') } else { a };
        return format!("{a}e{e}").replace('.', ",").replace('-', "−");
    }
    let casas = (-passo.log10().floor()).max(0.0) as usize;
    let s = format!("{v:.casas$}");
    if s.trim_start_matches(['-', '0', '.']).is_empty() { "0".into() } else { s.replace('.', ",").replace('-', "−") }
}

static FONTE: &[u8] = include_bytes!("../../../../fluent/ui/fonts/UbuntuSans-Medium.ttf");

struct Contorno<'a>(&'a mut PathBuilder, f32, f32, f32);

impl ttf_parser::OutlineBuilder for Contorno<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(self.1 + x * self.3, self.2 - y * self.3);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(self.1 + x * self.3, self.2 - y * self.3);
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.0.quad_to(self.1 + a * self.3, self.2 - b * self.3, self.1 + x * self.3, self.2 - y * self.3);
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        let (ox, oy, k) = (self.1, self.2, self.3);
        self.0.cubic_to(ox + a * k, oy - b * k, ox + c * k, oy - d * k, ox + x * k, oy - y * k);
    }
    fn close(&mut self) {
        self.0.close();
    }
}

fn largura(face: &ttf_parser::Face, s: &str, tam: f32) -> f32 {
    let k = tam / face.units_per_em() as f32;
    s.chars().filter_map(|c| face.glyph_index(c)).filter_map(|g| face.glyph_hor_advance(g)).map(|a| a as f32 * k).sum()
}

/// Texto com a linha de base em `y`, com um halo da cor do fundo para ler por cima da grade.
fn texto(pm: &mut Pixmap, face: &ttf_parser::Face, s: &str, x: f32, y: f32, tam: f32, cor: Color, fundo: Color) {
    let k = tam / face.units_per_em() as f32;
    let mut pb = PathBuilder::new();
    let mut cx = x;
    for c in s.chars() {
        let Some(g) = face.glyph_index(c) else { continue };
        face.outline_glyph(g, &mut Contorno(&mut pb, cx, y, k));
        cx += face.glyph_hor_advance(g).unwrap_or(0) as f32 * k;
    }
    let Some(path) = pb.finish() else { return };
    let halo = Stroke { width: tam / 4.0, line_join: LineJoin::Round, ..Default::default() };
    pm.stroke_path(&path, &tinta(fundo), &halo, Transform::identity(), None);
    pm.fill_path(&path, &tinta(cor), FillRule::Winding, Transform::identity(), None);
}

fn tinta(c: Color) -> Paint<'static> {
    let mut p = Paint { anti_alias: true, ..Default::default() };
    p.set_color(c);
    p
}

fn cor(c: [u8; 3], a: f32) -> Color {
    Color::from_rgba8(c[0], c[1], c[2], (a * 255.0) as u8)
}

fn risca(pm: &mut Pixmap, linhas: &[Linha], c: Color, larg: f32, estilo: Estilo) {
    let mut pb = PathBuilder::new();
    for l in linhas {
        for (i, (x, y)) in l.iter().enumerate() {
            if i == 0 { pb.move_to(*x as f32, *y as f32) } else { pb.line_to(*x as f32, *y as f32) }
        }
    }
    let Some(path) = pb.finish() else { return };
    let dash = match estilo {
        Estilo::Cheia => None,
        Estilo::Tracejada => StrokeDash::new(vec![larg * 4.0, larg * 3.0], 0.0),
        Estilo::Pontilhada => StrokeDash::new(vec![0.01, larg * 2.4], 0.0),
    };
    let s = Stroke { width: larg, line_cap: if estilo == Estilo::Tracejada { LineCap::Butt } else { LineCap::Round }, line_join: LineJoin::Round, dash, ..Default::default() };
    pm.stroke_path(&path, &tinta(c), &s, Transform::identity(), None);
}

fn retangulo(pm: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, p: &Paint) {
    if let Some(r) = Rect::from_xywh(x, y, w, h) {
        pm.fill_rect(r, p, Transform::identity(), None);
    }
}

/// Desenha tudo. `None` só com tamanho impossível.
pub fn desenhar(p: &Pedido) -> Option<Pixmap> {
    let (w, h) = (p.w.clamp(8, 8192), p.h.clamp(8, 8192));
    let mut pm = Pixmap::new(w, h)?;
    let (wf, hf) = (w as f64, h as f64);
    let e = p.escala.clamp(0.5, 4.0);
    let v = &p.vista;
    let fundo = cor(p.cores.fundo, 1.0);
    pm.fill(fundo);
    if !v.valida() {
        return Some(pm);
    }
    let px_x = (v.x1 - v.x0) / wf;
    let px_y = (v.y1 - v.y0) / hf;
    let (sx, sy) = (passo_grade(px_x, 72.0 * e as f64), passo_grade(px_y, 56.0 * e as f64));
    let conta = |a: f64, b: f64, s: f64| ((a / s).ceil() as i64, (b / s).floor() as i64);

    if p.grade {
        let vertical = |pm: &mut Pixmap, x: f64, a: f32| retangulo(pm, v.px(x, wf).round() as f32, 0.0, e.round(), h as f32, &tinta(cor(p.cores.suave, a)));
        let horizontal = |pm: &mut Pixmap, y: f64, a: f32| retangulo(pm, 0.0, v.py(y, hf).round() as f32, w as f32, e.round(), &tinta(cor(p.cores.suave, a)));
        for (div, a) in [(5.0, 0.12), (1.0, 0.32)] {
            let (i0, i1) = conta(v.x0, v.x1, sx / div);
            (i0..=i1).for_each(|i| vertical(&mut pm, i as f64 * sx / div, a));
            let (i0, i1) = conta(v.y0, v.y1, sy / div);
            (i0..=i1).for_each(|i| horizontal(&mut pm, i as f64 * sy / div, a));
        }
    }
    // Inequações: sombra por baixo das curvas.
    for t in p.tracos.iter().filter(|t| t.eq.rel != Rel::Igual) {
        let mut c = tinta(cor(t.cor, 0.2));
        c.anti_alias = false;
        sombra(&mut pm, t, &p.amb, v, &c);
    }
    let (ox, oy) = (v.px(0.0, wf), v.py(0.0, hf));
    if p.eixos {
        let t = tinta(cor(p.cores.texto, 0.75));
        let g = (1.5 * e).round().max(1.0);
        if (0.0..=wf).contains(&ox) {
            retangulo(&mut pm, ox.round() as f32, 0.0, g, h as f32, &t);
        }
        if (0.0..=hf).contains(&oy) {
            retangulo(&mut pm, 0.0, oy.round() as f32, w as f32, g, &t);
        }
    }
    for t in &p.tracos {
        let linhas = linhas_de(&t.eq, &p.amb, v, wf, hf, e as f64);
        // A borda de y < f(x) não faz parte da região: sai tracejada, como no original.
        let estilo = if t.eq.rel.estrita() { Estilo::Tracejada } else { t.estilo };
        risca(&mut pm, &linhas, cor(t.cor, 1.0), p.espessura * e, estilo);
    }
    if p.eixos {
        if let Ok(face) = ttf_parser::Face::parse(FONTE, 0) {
            let tam = 12.0 * e;
            let c = cor(p.cores.texto, 0.9);
            let base = (oy as f32 + tam * 1.35).clamp(tam * 1.2, h as f32 - tam * 0.5);
            let (i0, i1) = conta(v.x0, v.x1, sx);
            for i in i0..=i1 {
                let s = rotulo(i as f64 * sx, sx);
                let l = largura(&face, &s, tam);
                let x = v.px(i as f64 * sx, wf) as f32;
                // O zero fica à esquerda do eixo y, para não ficar por cima dele.
                let x = if i == 0 { x - l - 4.0 * e } else { x - l / 2.0 };
                if x > 2.0 && x + l < w as f32 - 2.0 {
                    texto(&mut pm, &face, &s, x, base, tam, c, fundo);
                }
            }
            let (i0, i1) = conta(v.y0, v.y1, sy);
            for i in (i0..=i1).filter(|i| *i != 0) {
                let s = rotulo(i as f64 * sy, sy);
                let l = largura(&face, &s, tam);
                let x = (ox as f32 - l - 5.0 * e).clamp(4.0, (w as f32 - l - 4.0).max(4.0));
                let y = v.py(i as f64 * sy, hf) as f32 + tam * 0.35;
                if y > tam && y < h as f32 - 2.0 && (y - base).abs() > tam {
                    texto(&mut pm, &face, &s, x, y, tam, c, fundo);
                }
            }
        }
    }
    Some(pm)
}

pub fn linhas_de(eq: &Equacao, amb: &Ambiente, v: &Vista, w: f64, h: f64, escala: f64) -> Vec<Linha> {
    match &eq.forma {
        Forma::Explicita(n) => curva(&|x| n.valor(x, 0.0, amb), v, w, h),
        Forma::Implicita(n) => contorno(&|x, y| n.valor(x, y, amb), v, w, h, 3.0 * escala),
    }
}

fn sombra(pm: &mut Pixmap, t: &Traco, amb: &Ambiente, v: &Vista, c: &Paint) {
    let (w, h) = (pm.width() as f64, pm.height() as f64);
    match &t.eq.forma {
        Forma::Explicita(n) => {
            for i in 0..pm.width() {
                let y = n.valor(v.x(i as f64 + 0.5, w), 0.0, amb);
                if y.is_nan() {
                    continue;
                }
                let py = v.py(y, h).clamp(0.0, h).round() as f32;
                let (a, b) = if t.eq.rel.vale(-1.0) { (py, h as f32) } else { (0.0, py) };
                if b > a {
                    retangulo(pm, i as f32, a, 1.0, b - a, c);
                }
            }
        }
        Forma::Implicita(n) => {
            const Q: u32 = 2;
            for j in (0..pm.height()).step_by(Q as usize) {
                let y = v.y(j as f64 + 1.0, h);
                // Junta os blocos vizinhos numa faixa só.
                let mut ini = None;
                for i in (0..pm.width() + Q).step_by(Q as usize) {
                    let dentro = i < pm.width() && t.eq.rel.vale(valor_ou_nan(n, v.x(i as f64 + 1.0, w), y, amb));
                    match (dentro, ini) {
                        (true, None) => ini = Some(i),
                        (false, Some(a)) => {
                            retangulo(pm, a as f32, j as f32, (i - a) as f32, Q as f32, c);
                            ini = None;
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

fn valor_ou_nan(n: &No, x: f64, y: f64, a: &Ambiente) -> f64 {
    n.valor(x, y, a)
}

/// Altura que mostra bem as funções na faixa de x atual ("ajustar à tela").
pub fn ajustar(eqs: &[&Equacao], amb: &Ambiente, v: &Vista, w: f64, h: f64) -> Vista {
    let mut ys: Vec<f64> = vec![];
    for f in eqs.iter().filter_map(|e| e.funcao()) {
        ys.extend((0..=600).map(|i| f.valor(v.x(i as f64 / 600.0 * w, w), 0.0, amb)).filter(|y| y.is_finite()));
    }
    if ys.is_empty() {
        return Vista::padrao(w, h);
    }
    ys.sort_by(f64::total_cmp);
    let q = |p: f64| ys[((ys.len() - 1) as f64 * p) as usize];
    let (mut a, mut b) = (ys[0], ys[ys.len() - 1]);
    // Polos puxam os extremos para longe: nesse caso usa o miolo dos valores.
    let (qa, qb) = (q(0.1), q(0.9));
    if b - a > (qb - qa) * 20.0 && qb > qa {
        (a, b) = (qa - (qb - qa), qb + (qb - qa));
    }
    if b - a < 1e-9 {
        let m = a.abs().max(1.0);
        (a, b) = (a - m, b + m);
    }
    let folga = (b - a) * 0.1;
    let n = Vista { y0: a - folga, y1: b + folga, ..*v };
    if n.valida() { n } else { *v }
}

/// Curva mais perto do ponteiro: (índice, x, y), em unidades do gráfico.
pub fn rastrear(eqs: &[(usize, &Equacao)], amb: &Ambiente, v: &Vista, w: f64, h: f64, px: f64, py: f64) -> Option<(usize, f64, f64)> {
    let x = v.x(px, w);
    eqs.iter()
        .filter_map(|(i, e)| Some((*i, e.funcao()?.valor(x, 0.0, amb))))
        .filter(|(_, y)| y.is_finite())
        .min_by(|a, b| (v.py(a.1, h) - py).abs().total_cmp(&(v.py(b.1, h) - py).abs()))
        .map(|(i, y)| (i, x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    const V: Vista = Vista { x0: -10.0, x1: 10.0, y0: -10.0, y1: 10.0 };

    fn linhas(s: &str) -> Vec<Linha> {
        linhas_de(&Equacao::ler(s).unwrap(), &Ambiente::default(), &V, 400.0, 400.0, 1.0)
    }

    #[test]
    fn nao_liga_os_ramos() {
        // 1/x: dois ramos; nenhum salto de um lado ao outro.
        assert_eq!(linhas("1/x").len(), 2);
        // tan(x) em [-10, 10] tem 6 polos: 7 ramos.
        assert_eq!(linhas("tan(x)").len(), 7);
        for s in ["1/x", "tan(x)", "floor(x)", "1/(x-0.013)"] {
            for l in linhas(s) {
                for p in l.windows(2) {
                    assert!((p[0].1 - p[1].1).abs() < 60.0, "{s}: salto em {:?}", p);
                }
            }
        }
        // De −10 a 9; o degrau 10 é só o ponto da borda.
        assert_eq!(linhas("floor(x)").len(), 20);
        // Contínua e íngreme continua inteira.
        assert_eq!(linhas("x^3").len(), 1);
        assert_eq!(linhas("tanh(50x)").len(), 1);
    }

    #[test]
    fn chega_na_borda_do_dominio() {
        let l = linhas("sqrt(x)");
        assert_eq!(l.len(), 1);
        let (px, py) = l[0][0];
        assert!((px - 200.0).abs() < 0.01 && (py - 200.0).abs() < 0.5, "{px} {py}");
        assert!(linhas("sqrt(-x^2-1)").is_empty());
    }

    #[test]
    fn circulo_e_reta_vertical() {
        let l = linhas("x²+y²=25");
        assert_eq!(l.len(), 1);
        for (px, py) in &l[0] {
            let (x, y) = (V.x(*px, 400.0), V.y(*py, 400.0));
            assert!((x.hypot(y) - 5.0).abs() < 0.02, "{x} {y}");
        }
        assert!((l[0][0].0 - l[0][l[0].len() - 1].0).abs() < 4.0, "fechado");
        let r = linhas("x = 3");
        assert_eq!(r.len(), 1);
        assert!(r[0].iter().all(|p| (p.0 - 260.0).abs() < 0.05));
        // O polo de 1/x em "y·x = 1" não vira reta, e 1/(x−y)=0 não desenha nada.
        assert_eq!(linhas("xy = 1").len(), 2);
        assert!(linhas("1/(x-y) = 0").is_empty());
    }

    fn pedido(eqs: &[&str]) -> Pedido {
        Pedido {
            w: 200,
            h: 200,
            escala: 1.0,
            vista: V,
            tracos: eqs.iter().map(|s| Traco { eq: Equacao::ler(s).unwrap(), cor: [255, 0, 0], estilo: Estilo::Cheia }).collect(),
            amb: Ambiente::default(),
            grade: false,
            eixos: false,
            espessura: 2.0,
            cores: Cores { fundo: [0, 0, 0], texto: [255; 3], suave: [128; 3] },
        }
    }

    #[test]
    fn inequacoes_pintam_o_lado_certo() {
        let verm = |pm: &Pixmap, x: u32, y: u32| pm.pixel(x, y).unwrap().red();
        let pm = desenhar(&pedido(&["y < x"])).unwrap();
        assert!(verm(&pm, 150, 180) > 30 && verm(&pm, 50, 20) == 0);
        let pm = desenhar(&pedido(&["y ≥ x"])).unwrap();
        assert!(verm(&pm, 150, 180) == 0 && verm(&pm, 50, 20) > 30);
        let pm = desenhar(&pedido(&["x²+y² < 25"])).unwrap();
        assert!(verm(&pm, 100, 100) > 30 && verm(&pm, 10, 10) == 0);
    }

    #[test]
    fn grade_e_vista() {
        assert_eq!(passo_grade(0.05, 72.0), 5.0);
        assert_eq!(rotulo(-2.5, 0.5), "−2,5");
        assert_eq!(rotulo(0.30000000000000004, 0.1), "0,3");
        assert_eq!(rotulo(2e7, 1e7), "2e7");
        let z = V.zoom(0.5, 200.0, 200.0, 400.0, 400.0);
        assert_eq!(z, Vista { x0: -5.0, x1: 5.0, y0: -5.0, y1: 5.0 });
        let m = V.mover(20.0, 0.0, 400.0, 400.0);
        assert_eq!((m.x0, m.x1), (-11.0, 9.0));
        // Não passa do limite de zoom.
        let mut v = V;
        for _ in 0..200 {
            v = v.zoom(0.5, 10.0, 10.0, 400.0, 400.0);
        }
        assert!(v.valida());
        let e = Equacao::ler("x^2").unwrap();
        let a = ajustar(&[&e], &Ambiente::default(), &V, 400.0, 400.0);
        assert!(a.y1 >= 100.0 && a.y0 <= 0.0);
        let t = Equacao::ler("tan(x)").unwrap();
        let a = ajustar(&[&t], &Ambiente::default(), &V, 400.0, 400.0);
        assert!(a.y1 < 100.0, "{a:?}");
    }

    #[test]
    fn rastreio() {
        let (a, b) = (Equacao::ler("x").unwrap(), Equacao::ler("-x").unwrap());
        let r = rastrear(&[(0, &a), (1, &b)], &Ambiente::default(), &V, 400.0, 400.0, 300.0, 290.0).unwrap();
        assert_eq!(r, (1, 5.0, -5.0));
    }
}
