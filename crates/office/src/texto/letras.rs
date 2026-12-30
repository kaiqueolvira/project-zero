//! Desenho de um trecho de texto com tudo que o SVG não faz sozinho: escala, efeitos, OpenType, sublinhados e bordas.
use crate::comum::*;
use serde_json::{json, Value};
use std::{fmt::Write, sync::atomic::{AtomicUsize, Ordering}};

fn nid() -> usize { static N: AtomicUsize = AtomicUsize::new(0); N.fetch_add(1, Ordering::Relaxed) }
fn f2(x: f32) -> String { format!("{x:.2}") }
struct Tra(String, f32, f32, f32);
impl rustybuzz::ttf_parser::OutlineBuilder for Tra {
    fn move_to(&mut self, x: f32, y: f32) { let _ = write!(self.0, "M{:.2} {:.2}", self.2 + x * self.1, self.3 - y * self.1); }
    fn line_to(&mut self, x: f32, y: f32) { let _ = write!(self.0, "L{:.2} {:.2}", self.2 + x * self.1, self.3 - y * self.1); }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) { let _ = write!(self.0, "Q{:.2} {:.2} {:.2} {:.2}", self.2 + a * self.1, self.3 - b * self.1, self.2 + x * self.1, self.3 - y * self.1); }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) { let _ = write!(self.0, "C{:.2} {:.2} {:.2} {:.2} {:.2} {:.2}", self.2 + a * self.1, self.3 - b * self.1, self.2 + c * self.1, self.3 - d * self.1, self.2 + x * self.1, self.3 - y * self.1); }
    fn close(&mut self) { self.0.push('Z') }
}
/// Traçado do texto com os recursos OpenType escolhidos: (caminho SVG com a linha de base em 0, largura).
pub fn opentype(s: &str, c: &Value, z: f32, ws: f32) -> Option<(String, f32)> {
    let o = &c["ot"]; let db = fontes(); let id = acha_face(&db, &[c["fonte"].as_str().unwrap_or("Calibri")], if b(c, "neg") { 700 } else { 400 }, b(c, "ita"))?;
    db.with_face_data(id, |d, i| {
        let face = rustybuzz::Face::from_slice(d, i)?; let k = z / face.units_per_em() as f32; let mut fs = vec![]; let mut liga = |t: &[u8; 4], v: u32| fs.push(rustybuzz::Feature::new(rustybuzz::ttf_parser::Tag::from_bytes(t), v, ..));
        match t(o, "lig") { "nenhuma" => { liga(b"liga", 0); liga(b"clig", 0) } "contextuais" => { liga(b"liga", 1); liga(b"calt", 1) } "historicas" => { liga(b"liga", 1); liga(b"hlig", 1); liga(b"dlig", 1) } "todas" => for x in [b"liga", b"calt", b"hlig", b"dlig"] { liga(x, 1) }, _ => {} }
        match t(o, "num") { "antigo" => liga(b"onum", 1), "alinhado" => liga(b"lnum", 1), _ => {} } match t(o, "esp") { "tabular" => liga(b"tnum", 1), "proporcional" => liga(b"pnum", 1), _ => {} }
        if let Some(v) = n(o, "conj").filter(|v| (1. ..=20.).contains(v)) { let q = format!("ss{:02}", v as u32); if let Ok(q) = <&[u8; 4]>::try_from(q.as_bytes()) { liga(q, 1) } } if b(o, "alt") { liga(b"calt", 1) }
        let mut buf = rustybuzz::UnicodeBuffer::new(); buf.push_str(s); let g = rustybuzz::shape(&face, &fs, buf); let mut x = 0f32; let mut tr = Tra(String::new(), k, 0., 0.); let esp = n(c, "esp").unwrap_or(0.) as f32;
        for (i, p) in g.glyph_infos().iter().zip(g.glyph_positions()) { tr.2 = x + p.x_offset as f32 * k; tr.3 = -(p.y_offset as f32) * k; face.outline_glyph(rustybuzz::ttf_parser::GlyphId(i.glyph_id as u16), &mut tr); x += p.x_advance as f32 * k + esp; if s[i.cluster as usize..].starts_with(' ') { x += ws } }
        Some((tr.0, x))
    }).flatten()
}
/// Largura do texto com escala e OpenType.
pub fn largura(s: &str, c: &Value, z: f32) -> f32 {
    let esp = n(c, "esp").unwrap_or(0.) as f32; let w = if c["ot"].is_object() { opentype(s, c, z, 0.).map(|x| x.1) } else { None }.unwrap_or_else(|| fonte(c["fonte"].as_str().unwrap_or("Calibri"), b(c, "neg"), b(c, "ita")).largura(s, z) + s.chars().count() as f32 * esp);
    w * n(c, "escala").unwrap_or(100.) as f32 / 100.
}
/// Desenha o trecho na linha de base (x, y). `ws` é o que cada espaço ganhou ao justificar e `w` a largura final.
#[allow(clippy::too_many_arguments)]
pub fn desenha(s: &str, x: f32, y: f32, c: &Value, ws: f32, w: f32, z: f32, base: &dyn Fn(&str, f32, f32, &Value, f32) -> String) -> String {
    let k = n(c, "escala").unwrap_or(100.).clamp(1., 600.) as f32 / 100.; let e = &c["efe"]; let cor = c["cor"].as_str().and_then(cor6).map(|c| format!("#{c}")).unwrap_or("#000000".into());
    if k == 1. && !e.is_object() && !c["ot"].is_object() { return base(s, x, y, c, ws) }
    let pec = if c["ot"].is_object() { opentype(s, c, z, ws / k).map(|(d, _)| format!("<path d=\"{d}\" fill=\"{cor}\"/>")) } else { None }.unwrap_or_else(|| base(s, 0., 0., c, ws / k));
    let pinta = |fill: &str, extra: &str| pec.replacen(&format!("fill=\"{cor}\""), &format!("fill=\"{fill}\"{extra}"), 1); let wl = w / k; let mut o = String::new(); let q = |v: &Value, d: &str| v.as_str().and_then(cor6).map(|c| format!("#{c}")).unwrap_or(d.into());
    if e["bril"].is_object() { let r = n(&e["bril"], "r").unwrap_or(5.) as f32; let cb = q(&e["bril"]["c"], "#FFC000"); for i in (1..=5).rev() { o += &pinta(&cb, &format!(" fill-opacity=\"0.13\" stroke=\"{cb}\" stroke-opacity=\"0.13\" stroke-linejoin=\"round\" stroke-width=\"{}\"", f2(r * 2. * i as f32 / 5.))) } }
    if e["somb"].is_object() { let sb = &e["somb"]; let (dx, dy, bl) = (n(sb, "x").unwrap_or(2.) as f32, n(sb, "y").unwrap_or(2.) as f32, n(sb, "b").unwrap_or(3.) as f32); let cs = q(&sb["c"], "#000000"); for i in 0..3 { o += &format!("<g transform=\"translate({},{})\">{}</g>", f2(dx), f2(dy), pinta(&cs, &format!(" fill-opacity=\"0.16\" stroke=\"{cs}\" stroke-opacity=\"0.10\" stroke-width=\"{}\"", f2(bl * i as f32 / 3.)))) } }
    if e["refl"].is_object() { let i = nid(); let (op, tam) = (n(&e["refl"], "op").unwrap_or(0.5) as f32, n(&e["refl"], "tam").unwrap_or(0.5) as f32); o += &format!("<defs><linearGradient id=\"r{i}\" gradientUnits=\"userSpaceOnUse\" x1=\"0\" x2=\"0\" y1=\"0\" y2=\"{}\"><stop offset=\"0\" stop-color=\"{cor}\" stop-opacity=\"{op}\"/><stop offset=\"1\" stop-color=\"{cor}\" stop-opacity=\"0\"/></linearGradient></defs><g transform=\"translate(0,{}) scale(1,-1)\">{}</g>", f2(-z * tam.max(0.05)), f2(z * 0.12), pinta(&format!("url(#r{i})"), "")) }
    if b(e, "sombc") { o += &format!("<g transform=\"translate({0},{0})\">{1}</g>", f2(z * 0.05), pinta("#A0A0A0", "")) }
    if b(e, "rel") || b(e, "baixo") { let d = z * 0.04 * if b(e, "rel") { 1. } else { -1. }; o += &format!("<g transform=\"translate({0},{0})\">{1}</g><g transform=\"translate({2},{2})\">{3}</g>", f2(d), pinta("#808080", ""), f2(-d), pinta("#FFFFFF", "")) }
    let mut fill = cor.clone(); let mut ex = String::new();
    if let Some(cs) = e["grad"]["cs"].as_array().filter(|v| v.len() > 1) { let i = nid(); let a = (n(&e["grad"], "ang").unwrap_or(90.) as f32).to_radians(); let (mx, my, h) = (wl / 2., -z * 0.35, z * 0.55); let (dx, dy) = (a.cos() * wl / 2., a.sin() * h); fill = format!("url(#t{i})");
        o += &format!("<defs><linearGradient id=\"t{i}\" gradientUnits=\"userSpaceOnUse\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\">{}</linearGradient></defs>", f2(mx - dx), f2(my - dy), f2(mx + dx), f2(my + dy), cs.iter().map(|c| format!("<stop offset=\"{}\" stop-color=\"{}\"/>", c[0].as_f64().unwrap_or(0.) / 100., q(&c[1], "#000000"))).collect::<String>()) }
    if e["cont"].is_object() { ex = format!(" stroke=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"round\"", q(&e["cont"]["c"], "#000000"), f2(n(&e["cont"], "l").unwrap_or(0.75) as f32)) } if b(e, "contc") { fill = "#FFFFFF".into(); ex = format!(" stroke=\"{cor}\" stroke-width=\"{}\"", f2(z * 0.03)) }
    if (b(e, "rel") || b(e, "baixo")) && cor == "#000000" { fill = "#E8E8E8".into() }
    o += &pinta(&fill, &ex); format!("<g transform=\"translate({},{}) scale({k},1)\">{o}</g>", f2(x), f2(y))
}
/// Linha de um dos tipos de sublinhado do Word, a partir de (x, y).
pub fn sublinha(tipo: &str, x: f32, y: f32, w: f32, z: f32, cor: &str) -> String {
    let g = (z * 0.05).max(0.4); let pes = tipo.contains("eavy") || tipo == "thick"; let e = if pes { g * 2. } else { g };
    let ln = |y: f32, tr: &str| format!("<path d=\"M{} {}h{}\" fill=\"none\" stroke=\"{cor}\" stroke-width=\"{}\"{}/>", f2(x), f2(y), f2(w), f2(e), if tr.is_empty() { String::new() } else { format!(" stroke-dasharray=\"{tr}\"") });
    let onda = |y: f32| { let p = z * 0.12; let a = z * 0.06; let mut d = format!("M{} {}", f2(x), f2(y)); let q = (w / p).ceil().max(1.) as usize; for i in 0..q { let s = if i % 2 == 0 { -a } else { a }; let l = p.min(w - i as f32 * p); d += &format!("q{} {} {} 0", f2(l / 2.), f2(s * 2.), f2(l)) } format!("<path d=\"{d}\" fill=\"none\" stroke=\"{cor}\" stroke-width=\"{}\"/>", f2(e * 0.8)) };
    let u = |v: &[f32]| v.iter().map(|k| f2(k * z * 0.05)).collect::<Vec<_>>().join(" ");
    match tipo { "double" => ln(y - z * 0.03, "") + &ln(y + z * 0.06, ""), "dotted" | "dottedHeavy" => ln(y, &u(&[1.5, 1.5])), "dash" | "dashedHeavy" => ln(y, &u(&[4., 2.5])), "dashLong" | "dashLongHeavy" => ln(y, &u(&[9., 3.])), "dotDash" | "dashDotHeavy" => ln(y, &u(&[5., 2., 1.5, 2.])), "dotDotDash" | "dashDotDotHeavy" => ln(y, &u(&[5., 2., 1.5, 2., 1.5, 2.])), "wave" | "wavyHeavy" => onda(y), "wavyDouble" => onda(y - z * 0.05) + &onda(y + z * 0.08), _ => ln(y, "") }
}
/// Traço de uma borda do Word entre dois pontos (horizontal ou vertical).
pub fn traco(d: &Value, x: f32, y: f32, w: f32, h: f32) -> String {
    let e = d["e"].as_str().unwrap_or("single"); if e == "nenhuma" { return String::new() } let l = n(d, "l").unwrap_or(0.5).max(0.25) as f32; let cor = d["c"].as_str().and_then(cor6).unwrap_or("000000".into()); let hz = w >= h;
    let ln = |o: f32, g: f32, tr: &str| { let (dx, dy) = if hz { (0., o) } else { (o, 0.) }; format!("<path d=\"M{} {}{}\" fill=\"none\" stroke=\"#{cor}\" stroke-width=\"{}\"{}/>", f2(x + dx), f2(y + dy), if hz { format!("h{}", f2(w)) } else { format!("v{}", f2(h)) }, f2(g), if tr.is_empty() { String::new() } else { format!(" stroke-dasharray=\"{tr}\"") }) };
    let u = |v: &[f32]| v.iter().map(|k| f2(k * l.max(0.5))).collect::<Vec<_>>().join(" ");
    match e { "double" => ln(-l, l * 0.75, "") + &ln(l, l * 0.75, ""), "triple" => ln(-l * 1.6, l * 0.7, "") + &ln(0., l * 0.7, "") + &ln(l * 1.6, l * 0.7, ""), "thinThickSmallGap" => ln(-l * 0.8, l * 0.4, "") + &ln(l * 0.3, l, ""), "thickThinSmallGap" => ln(-l * 0.3, l, "") + &ln(l * 0.8, l * 0.4, ""), "dotted" => ln(0., l, &u(&[1., 1.])), "dashed" => ln(0., l, &u(&[4., 3.])), "dashSmallGap" => ln(0., l, &u(&[4., 1.5])), "dotDash" => ln(0., l, &u(&[4., 2., 1., 2.])), "dotDotDash" => ln(0., l, &u(&[4., 2., 1., 2., 1., 2.])),
        "wave" | "doubleWave" => { let c = format!("#{cor}"); if hz { let o = |y: f32| sublinha("wave", x, y, w, (l * 12.).max(8.), &c); if e == "wave" { o(y) } else { o(y - 1.2) + &o(y + 1.2) } } else { ln(0., l, "") } } "thick" => ln(0., l.max(1.5), ""), _ => ln(0., l, "") }
}
/// Cor de fundo do parágrafo com o padrão de sombreamento já misturado.
pub fn fundo(p: &Value) -> Option<String> {
    let f = p["fundo"].as_str().and_then(cor6); let d = &p["padrao"]; if !d.is_object() { return f }
    let q = match t(d, "t") { "solid" => 1., s if s.starts_with("pct") => s[3..].parse::<f64>().unwrap_or(0.) / 100., s if s.starts_with("thin") => 0.25, "clear" | "nil" | "" => 0., _ => 0.5 }; let (a, c) = (f.unwrap_or("FFFFFF".into()), d["c"].as_str().and_then(cor6).unwrap_or("000000".into())); let h = |s: &str, i: usize| i64::from_str_radix(&s[i..i + 2], 16).unwrap_or(0) as f64;
    Some([0, 2, 4].map(|i| format!("{:02X}", (h(&a, i) * (1. - q) + h(&c, i) * q).round() as i64)).concat())
}
/// Bordas do parágrafo lado a lado, venham do botão pronto ou do diálogo.
pub fn bordas(p: &Value) -> Value {
    if p["bordas"].is_object() { return p["bordas"].clone() } let Some(k) = p["borda"].as_str().filter(|k| *k != "nenhuma") else { return Value::Null };
    let mut o = json!({}); for l in ["cima", "esq", "baixo", "dir"] { if k == "caixa" || k.contains(l) { o[l] = json!({"e":"single","l":0.75,"c":"#404040"}) } } o
}
