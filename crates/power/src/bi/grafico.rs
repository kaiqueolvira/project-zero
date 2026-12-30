//! Desenho dos visuais em SVG. O mesmo desenho serve à tela, ao MCP e à exportação em PNG/PDF.
use super::{consulta::{Dados, Serie}, tabela::V};
use crate::{fmt::{self, curto}, txt};
use serde_json::Value;
use std::fmt::Write;

pub struct Tema { pub cores: Vec<String>, pub texto: String, pub sub: String, pub grade: String, pub fundo: String, pub fonte: String, pub div: [Option<String>; 4], /// Cores de sentimento: bom, ruim e neutro.
    pub sent: [Option<String>; 3] }
pub const PALETA: [&str; 8] = ["#257de0", "#f47230", "#00b894", "#f2a600", "#ee7fac", "#008a17", "#6a4ce2", "#ec4647"];
/// Só aceita cor em hexadecimal: o texto vai para dentro de atributos do SVG.
pub fn cor_ok(s: &str) -> Option<&str> { (s.starts_with('#') && matches!(s.len(), 4 | 7 | 9) && s[1..].bytes().all(|b| b.is_ascii_hexdigit())).then_some(s) }
impl Tema {
    pub fn de(v: &Value) -> Tema {
        let c = |k: &str, d: &str| cor_ok(txt(v, k)).unwrap_or(d).to_owned();
        let mut cores: Vec<String> = v["cores"].as_array().into_iter().flatten().filter_map(|x| cor_ok(x.as_str()?).map(str::to_owned)).collect();
        let proprias = !cores.is_empty(); if cores.is_empty() { cores = PALETA.iter().map(|s| s.to_string()).collect() }
        if proprias && cores.len() < 24 { cores = super::tema::estende(&cores) }
        let f = txt(v, "fonte"); let f = if f.is_empty() || !f.chars().all(|c| c.is_alphanumeric() || c == ' ' || c == '-') { "Segoe UI" } else { f };
        let (texto, fundo) = (c("texto", "#191919"), c("fundo", "#ffffff")); // rótulos e grade saem da mistura de texto e fundo: servem ao tema claro e ao escuro
        let (sub, grade) = (c("sub", &mistura(&texto, &fundo, 0.34)), c("grade", &mistura(&texto, &fundo, 0.89)));
        Tema { cores, texto, sub, grade, fundo, fonte: f.into(), div: ["min", "centro", "max", "nulo"].map(|k| cor_ok(txt(&v["divergente"], k)).map(str::to_owned)), sent: ["bom", "ruim", "neutro"].map(|k| cor_ok(txt(&v["sentimento"], k)).map(str::to_owned)) }
    }
}
pub fn esc(s: &str) -> String { s.chars().filter(|c| !c.is_control() || *c == '\n').fold(String::with_capacity(s.len()), |mut o, c| { match c { '<' => o += "&lt;", '>' => o += "&gt;", '&' => o += "&amp;", '"' => o += "&quot;", c => o.push(c) } o }) }
/// Largura aproximada do texto em Segoe UI.
pub fn larg(s: &str, px: f64) -> f64 { s.chars().map(|c| match c { 'i' | 'l' | 'j' | '.' | ',' | ':' | ';' | '\'' | '|' | 'I' | '!' => 0.26, 'f' | 't' | 'r' | ' ' | '(' | ')' | '-' | '/' => 0.35, 'm' | 'w' | 'M' | 'W' | '%' => 0.87, c if c.is_uppercase() => 0.65, _ => 0.545 }).sum::<f64>() * px }
pub fn corta(s: &str, px: f64, max: f64) -> String { if larg(s, px) <= max { return s.into() } let mut o = String::new(); for c in s.chars() { o.push(c); if larg(&o, px) + 0.6 * px > max { o.pop(); break } } if o.is_empty() { o } else { o.trim_end().to_owned() + "…" } }
fn lum(h: &str) -> f64 { let p = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("80"), 16).unwrap_or(128) as f64 / 255.0; 0.299 * p(1) + 0.587 * p(3) + 0.114 * p(5) }
pub fn sobre(h: &str) -> &'static str { if h.len() == 7 && lum(h) < 0.62 { "#ffffff" } else { "#191919" } }
/// Mistura de duas cores (escala de cor, medidor).
pub fn mistura(a: &str, b: &str, t: f64) -> String { let p = |h: &str, i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("ff"), 16).unwrap_or(255) as f64; let m = |i| (p(a, i) + (p(b, i) - p(a, i)) * t.clamp(0.0, 1.0)).round() as u8; format!("#{:02x}{:02x}{:02x}", m(1), m(3), m(5)) }

pub struct Out { pub s: String }
impl Out {
    pub fn t(&mut self, x: f64, y: f64, s: &str, px: f64, cor: &str, anc: &str, extra: &str) { let _ = write!(self.s, r#"<text x="{x:.1}" y="{y:.1}" font-size="{px}" fill="{cor}" text-anchor="{anc}" {extra}>{}</text>"#, esc(s)); }
    pub fn r(&mut self, x: f64, y: f64, w: f64, h: f64, cor: &str, extra: &str) { let _ = write!(self.s, r#"<rect x="{x:.1}" y="{y:.1}" width="{:.1}" height="{:.1}" fill="{cor}" {extra}/>"#, w.max(0.0), h.max(0.0)); }
    pub fn l(&mut self, x: f64, y: f64, a: f64, b: f64, cor: &str, extra: &str) { let _ = write!(self.s, r#"<line x1="{x:.1}" y1="{y:.1}" x2="{a:.1}" y2="{b:.1}" stroke="{cor}" {extra}/>"#); }
    pub fn p(&mut self, d: &str, extra: &str) { let _ = write!(self.s, r#"<path d="{d}" {extra}/>"#); }
    /// Barra com a ponta arredondada e a base reta. `h`: horizontal.
    pub fn barra(&mut self, x: f64, y: f64, w: f64, h: f64, cor: &str, ponta: char, extra: &str) {
        let r = 4f64.min(w / 2.0).min(h / 2.0).max(0.0);
        if ponta == ' ' || r < 1.0 { return self.r(x, y, w, h, cor, extra) }
        let d = match ponta { 'c' => format!("M{x:.1} {:.1}v{:.1}q0 -{r} {r} -{r}h{:.1}q{r} 0 {r} {r}v{:.1}z", y + h, -(h - r), w - 2.0 * r, h - r), 'b' => format!("M{x:.1} {y:.1}v{:.1}q0 {r} {r} {r}h{:.1}q{r} 0 {r} -{r}v{:.1}z", h - r, w - 2.0 * r, -(h - r)), 'd' => format!("M{x:.1} {y:.1}h{:.1}q{r} 0 {r} {r}v{:.1}q0 {r} -{r} {r}h{:.1}z", w - r, h - 2.0 * r, -(w - r)), _ => format!("M{:.1} {y:.1}h{:.1}q-{r} 0 -{r} {r}v{:.1}q0 {r} {r} {r}h{:.1}z", x + w, -(w - r), h - 2.0 * r, w - r) };
        self.p(&d, &format!(r#"fill="{cor}" {extra}"#));
    }
}
/// Marcas redondas do eixo cobrindo [a, b].
pub fn marcas(a: f64, b: f64, n: usize) -> Vec<f64> {
    let (a, b) = if a == b { if a == 0.0 { (0.0, 1.0) } else { (a.min(0.0), b.max(0.0)) } } else { (a, b) };
    let p = (b - a) / n.max(1) as f64; let m = 10f64.powf(p.log10().floor()); let p = [1.0, 2.0, 2.5, 5.0, 10.0].iter().map(|k| k * m).find(|k| *k >= p * 0.999).unwrap_or(p);
    let (i, f) = ((a / p + 1e-9).floor() as i64, (b / p - 1e-9).ceil() as i64);
    (i..=f).map(|k| k as f64 * p).collect()
}
pub fn nf(n: f64, f: &str) -> String { if f.contains('%') { fmt::formatar(&V::Num(n), f) } else if n.abs() >= 10e3 { format!("{}{}", if f.contains("R$") { "R$ " } else { "" }, curto(n)) } else if f.is_empty() { curto(n) } else { fmt::formatar(&V::Num(n), f) } }
pub fn eixo_f(n: f64, passo: f64, f: &str) -> String { if f.contains('%') { fmt::formatar(&V::Num(n), if passo < 0.01 { "0.0%" } else { "0%" }) } else { curto((n * 1e9).round() / 1e9) } }

pub struct G<'a> { pub o: Out, pub f: &'a Value, pub t: &'a Tema, pub d: &'a Dados }
impl G<'_> {
    pub fn liga(&self, k: &str, d: bool) -> bool { self.f[k].as_bool().unwrap_or(d) }
    pub fn cor(&self, s: &Serie) -> String { if let Some(c) = cor_ok(txt(&self.f["cores"], &s.nome)) { return c.into() } if s.cor == 99 { return "#8a8a8a".into() } if self.d.series.len() == 1 && s.cor == 0 { if let Some(c) = cor_ok(txt(self.f, "cor")) { return c.into() } } self.cor_n(s.cor) }
    /// Cor de ordem `i`: depois da última do tema, repete mais clara e depois mais escura.
    pub fn cor_n(&self, i: usize) -> String { let n = self.t.cores.len(); let c = &self.t.cores[i % n]; match i / n { 0 => c.clone(), v => mistura(c, if v % 2 == 1 { "#ffffff" } else { "#000000" }, (0.25 + 0.12 * (v / 2) as f64).min(0.6)) } }
    pub fn marca(i: usize, s: usize) -> String { format!(r#"class="m" data-i="{i}" data-s="{s}""#) }
    /// Cor de um ponto: por categoria quando há uma série só, senão a da série.
    pub fn cor_ponto(&self, s: &Serie, i: usize) -> String { if let Some(Some(c)) = s.cores.get(i) { return c.clone() } if self.d.legenda.is_none() && self.d.series.iter().filter(|x| !x.linha).count() == 1 { if let Some(c) = cor_ok(txt(&self.f["cores"], &self.d.cats[i])) { return c.into() } } self.cor(s) }
    /// Legenda; devolve a área que sobrou (x, y, w, h).
    pub fn legenda(&mut self, it: &[(String, String, bool)], w: f64, h: f64) -> (f64, f64, f64, f64) {
        let pos = txt(self.f, "legenda").to_owned(); let titulo = txt(self.f, "legenda_titulo").to_owned();
        if it.len() < 2 || pos == "nao" { return (0.0, 0.0, w, h) }
        let px = self.f["legenda_tamanho"].as_f64().unwrap_or(12.0).clamp(6.0, 40.0); let sub = cor_ok(txt(self.f, "legenda_cor")).unwrap_or(&self.t.sub).to_owned(); let ah = px + 6.0; let est = txt(self.f, "legenda_estilo").to_owned(); let forma = txt(self.f, "marcador_forma").to_owned();
        let chave = |g: &mut Self, x: f64, y: f64, c: &str, l: bool| { let m = y - px * 0.34; if est.is_empty() && !l { return g.o.r(x, m - 5.0, 10.0, 10.0, c, r#"rx="2""#) } if est != "marcador" { g.o.l(x, m, x + 12.0, m, c, r#"class="lgl" stroke-width="2""#) } if matches!(est.as_str(), "marcador" | "ambos") { let t = super::eixos::marcador(&forma, x + 6.0, m, 4.0, c, r#"class="lgm""#); g.o.s += &t } };
        if pos == "direita" || pos == "esquerda" {
            let lw = it.iter().map(|x| &x.0).chain([&titulo]).map(|x| larg(x, px)).fold(0.0, f64::max).min(w * 0.3) + 24.0; let mut y = px + 2.0; let x0 = if pos == "direita" { w - lw + 4.0 } else { 2.0 };
            if !titulo.is_empty() { self.o.t(x0, y, &corta(&titulo, px, lw - 6.0), px, &sub, "start", r#"class="lgt" font-weight="600""#); y += ah }
            for (n, c, l) in it { if y > h - 4.0 { break } chave(self, x0, y, c, *l); self.o.t(x0 + 16.0, y, &corta(n, px, lw - 24.0), px, &sub, "start", ""); y += ah }
            return (if pos == "direita" { 0.0 } else { lw }, 0.0, w - lw, h);
        }
        let tl = if titulo.is_empty() { 0.0 } else { larg(&titulo, px) + 14.0 }; let mut linhas: Vec<(Vec<(usize, f64)>, f64)> = vec![(vec![], 0.0)]; let mut x = 4.0 + tl;
        for (i, (n, ..)) in it.iter().enumerate() { let k = larg(n, px).min(160.0) + 28.0; if x + k > w && x > 4.0 + tl { if linhas.len() == 2 { break } linhas.push((vec![], 0.0)); x = 4.0 } let l = linhas.last_mut().unwrap(); l.0.push((i, x)); x += k; l.1 = x }
        let baixo = pos.starts_with("baixo"); let lh = linhas.len() as f64 * ah; let y0 = if baixo { h - lh } else { 0.0 }; let mut tit = !titulo.is_empty();
        for (r, (l, fim)) in linhas.iter().enumerate() { let d = if pos.ends_with("_centro") { (w - fim) / 2.0 } else if pos.ends_with("_direita") { w - fim } else { 0.0 }.max(0.0); let y = y0 + px + 1.0 + r as f64 * ah; if tit { tit = false; self.o.t(4.0 + d, y, &titulo, px, &sub, "start", r#"class="lgt" font-weight="600""#) } for (i, x) in l { let (n, c, li) = &it[*i]; chave(self, *x + d, y, c, *li); self.o.t(x + d + 16.0, y, &corta(n, px, 160.0), px, &sub, "start", "") } }
        (0.0, if baixo { 0.0 } else { lh + 4.0 }, w, h - lh - 4.0)
    }
    pub fn series_leg(&self) -> Vec<(String, String, bool)> { self.d.series.iter().map(|s| (s.nome.clone(), self.cor(s), s.linha)).collect() }
    pub fn apagado(&self) -> &'static str { if self.d.series.iter().any(|s| s.dest.is_some()) { r#"opacity="0.3""# } else { "" } }

}
/// Altura/largura mínimas para não espremer categorias; a tela rola quando passa do quadro.
pub fn tamanho(tipo: &str, d: &Dados, w: f64, h: f64) -> (f64, f64) {
    let n = d.cats.len() as f64; let k = if tipo == "barras" || tipo == "colunas" { d.series.iter().filter(|s| !s.linha).count().max(1) as f64 } else { 1.0 };
    if tipo.starts_with("barras") { (w, h.max(n * (16.0 + 7.0 * (k - 1.0)) + 44.0)) } else if tipo.starts_with("colunas") || tipo.starts_with("combo") || tipo == "faixas" { (w.max(n * (12.0 + 5.0 * (k - 1.0)) + 60.0), h) } else if tipo == "funil" { (w, h.max(n * 16.0)) } else { (w, h) }
}
pub fn desenhar(tipo: &str, d: &Dados, f: &Value, w: f64, h: f64, t: &Tema) -> String {
    let mut g = G { o: Out { s: String::new() }, f, t, d };
    if d.series.iter().all(|s| s.val.iter().all(Option::is_none)) { g.o.t(w / 2.0, h / 2.0, "Sem dados para os filtros atuais", 12.0, &t.sub, "middle", "") } else {
        match tipo { "pizza" => g.pizza(false, w, h), "rosca" => g.pizza(true, w, h), "treemap" => g.treemap(w, h), "funil" => g.funil(w, h), "cascata" => g.cascata(w, h), "dispersao" => g.dispersao(w, h), x => g.com_eixos(x, w, h) }
    }
    g.o.s
}
pub fn cartao(it: &[(String, String)], w: f64, h: f64, t: &Tema, cor: Option<&str>) -> String {
    let mut o = Out { s: String::new() }; let n = it.len().max(1) as f64; let cw = w / n;
    for (i, (nome, v)) in it.iter().enumerate() { let cx = cw * (i as f64 + 0.5); let mut px = (h * 0.38).clamp(14.0, 45.0); while larg(v, px) > cw - 12.0 && px > 11.0 { px -= 1.0 } let y = h / 2.0 + px * 0.2; o.t(cx, y, &corta(v, px, cw - 6.0), px, cor.unwrap_or(&t.texto), "middle", r#"font-weight="600""#); o.t(cx, (y + 20.0).min(h - 4.0), &corta(nome, 12.0, cw - 8.0), 12.0, &t.sub, "middle", ""); if i > 0 { o.l(cw * i as f64, h * 0.2, cw * i as f64, h * 0.8, &t.grade, "") } }
    o.s
}
