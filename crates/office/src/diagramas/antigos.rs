//! Formatos binários antigos: desenho do Visio 2000 a 2010 (.vsd e .vst), lido como o XML do Visio.
use anyhow::{anyhow, bail, Result};
use serde_json::Value;
use std::fmt::Write;

pub fn eh_dwg(d: &[u8]) -> bool { d.len() > 6 && d.starts_with(b"AC10") && d[4..6].iter().all(u8::is_ascii_digit) }
/// Arquivo OLE com o fluxo do Visio dentro.
pub fn eh_vsd(d: &[u8]) -> bool { d.starts_with(&[0xd0, 0xcf, 0x11, 0xe0]) && d.windows(26).any(|w| w == b"V\0i\0s\0i\0o\0D\0o\0c\0u\0m\0e\0n\0t\0") }

/// Bibliotecas de formato fechado podem parar no meio de um arquivo estragado: aqui isso vira um erro comum.
fn protege<T>(o_que: &str, f: impl FnOnce() -> Result<T>) -> Result<T> { std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| Err(anyhow!("{o_que} está danificado ou usa algo que ainda não é lido"))) }

type P2 = (f64, f64);
fn n(v: &Value, c: &str) -> f64 { v[c].as_f64().filter(|x| x.is_finite()).unwrap_or(0.) }
fn vs(v: &Value) -> &[Value] { v.as_array().map_or(&[], |x| x) }
fn esc(s: &str) -> String { s.chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).collect::<String>().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }
/// Pontos de uma curva B racional. Nós que faltam são repetidos nas pontas, para a curva começar e terminar nos pontos dela.
fn curva(p: &[P2], w: &[f64], nos: &[f64], g: usize) -> Vec<P2> {
    let k = p.len(); let g = g.clamp(1, 9).min(k.saturating_sub(1)); if k < 2 || g < 1 { return p.to_vec() }
    let mut u: Vec<f64> = nos.iter().copied().filter(|x| x.is_finite()).collect(); if u.windows(2).any(|q| q[1] < q[0]) || u.len() < 2 || u.first() == u.last() { u = (0..=k - g).map(|i| i as f64).collect() } let falta = (k + g + 1).saturating_sub(u.len()); let (a, z) = (u[0], u[u.len() - 1]); let ini = u.iter().take_while(|x| **x == a).count(); let na = (g + 1).saturating_sub(ini).min(falta); u.splice(0..0, vec![a; na]); while u.len() < k + g + 1 { u.push(z) } u.truncate(k + g + 1);
    let (t0, t1) = (u[g], u[k]); if t1 <= t0 { return p.to_vec() } let nq = (k * 8).clamp(16, 400);
    (0..=nq).map(|i| { let t = t0 + (t1 - t0) * i as f64 / nq as f64; let mut s = g; while s + 1 < k && u[s + 1] <= t { s += 1 } let mut d: Vec<[f64; 3]> = (0..=g).map(|j| { let q = s + j - g; let w = w.get(q).copied().filter(|x| *x > 0.).unwrap_or(1.); [p[q].0 * w, p[q].1 * w, w] }).collect(); for r in 1..=g { for j in (r..=g).rev() { let e = j + s - g; let den = u[e + g + 1 - r] - u[e]; let f = if den == 0. { 0. } else { (t - u[e]) / den }; for c in 0..3 { d[j][c] = (1. - f) * d[j - 1][c] + f * d[j][c] } } } (d[g][0] / d[g][2], d[g][1] / d[g][2]) }).collect()
}
fn geometria(ge: &Value, ix: usize, w: f64, h: f64, s: &mut String) -> Result<()> {
    let b = |c: &str| u8::from(ge[c].as_bool().unwrap_or(false)); write!(s, "<Geom IX=\"{ix}\"><NoFill>{}</NoFill><NoLine>{}</NoLine><NoShow>{}</NoShow>", b("no_fill"), b("no_line"), b("no_show"))?;
    let mut i = 0; let mut at = (0., 0.); let mut lin = |s: &mut String, t: &str, c: &[(&str, f64)]| -> Result<()> { i += 1; write!(s, "<{t} IX=\"{i}\">")?; for (k, v) in c { write!(s, "<{k}>{v}</{k}>")? } write!(s, "</{t}>")?; Ok(()) };
    let v = vs(&ge["elements"]); let mut q = 0; while q < v.len() { let e = &v[q]; q += 1; let (x, y) = (n(e, "x"), n(e, "y")); let pts = |e: &Value| vs(&e["points"]).iter().map(|p| (p[0].as_f64().unwrap_or(0.), p[1].as_f64().unwrap_or(0.))).collect::<Vec<P2>>(); let nums = |c: &str| vs(&e[c]).iter().filter_map(Value::as_f64).collect::<Vec<_>>();
        match e["cmd"].as_str().unwrap_or("") {
            "move" => lin(s, "MoveTo", &[("X", x), ("Y", y)])?, "line" => lin(s, "LineTo", &[("X", x), ("Y", y)])?, "arc" => lin(s, "ArcTo", &[("X", x), ("Y", y), ("A", n(e, "bow"))])?,
            "ellipse" => lin(s, "Ellipse", &[("X", n(e, "cx")), ("Y", n(e, "cy")), ("A", n(e, "x_left")), ("B", n(e, "y_left")), ("C", n(e, "x_top")), ("D", n(e, "y_top"))])?,
            "ellipse-arc" => lin(s, "EllipticalArcTo", &[("X", x), ("Y", y), ("A", n(e, "x2")), ("B", n(e, "y2")), ("C", n(e, "angle")), ("D", n(e, "eccentricity"))])?,
            "infinite-line" => { lin(s, "MoveTo", &[("X", n(e, "x1")), ("Y", n(e, "y1"))])?; lin(s, "LineTo", &[("X", n(e, "x2")), ("Y", n(e, "y2"))])? }
            "polyline" => { for p in pts(e) { lin(s, "LineTo", &[("X", p.0), ("Y", p.1)])? } lin(s, "LineTo", &[("X", x), ("Y", y)])? }
            "nurbs" => { let k = |c: &str, m: f64| if n(e, c) == 0. { m } else { 1. }; let (kx, ky) = (k("x_type", w), k("y_type", h)); let mut p = vec![at]; p.extend(pts(e).iter().map(|q| (q.0 * kx, q.1 * ky))); p.push((x, y)); let mut pe = nums("weights"); if pe.len() + 2 == p.len() { pe.insert(0, 1.); pe.push(1.) } for z in curva(&p, &pe, &nums("knots"), n(e, "degree") as usize).iter().skip(1) { lin(s, "LineTo", &[("X", z.0), ("Y", z.1)])? } }
            "spline-start" => { let mut p = vec![at, (x, y)]; let mut nos = vec![n(e, "first_knot"), n(e, "second_knot")]; let ult = n(e, "last_knot"); let g = n(e, "degree") as usize; while q < v.len() && v[q]["cmd"] == "spline-knot" { p.push((n(&v[q], "x"), n(&v[q], "y"))); nos.push(n(&v[q], "knot")); q += 1 } nos.push(ult); for z in curva(&p, &[], &nos, g).iter().skip(1) { lin(s, "LineTo", &[("X", z.0), ("Y", z.1)])? } at = p[p.len() - 1]; continue }
            _ => continue }
        if e["cmd"] != "ellipse" { at = (x, y) } }
    s.push_str("</Geom>"); Ok(())
}
fn forma(f: &Value, s: &mut String, nivel: usize, fontes: &mut Vec<String>) -> Result<()> {
    if nivel > 30 { return Ok(()) } let x = &f["xform"]; let (w, h) = (n(x, "width"), n(x, "height")); let fg = &f["foreign"]; let b = |c: &str| u8::from(x[c].as_bool().unwrap_or(false));
    write!(s, "<Shape ID=\"{}\" Type=\"{}\"><XForm><PinX>{}</PinX><PinY>{}</PinY><Width>{w}</Width><Height>{h}</Height><LocPinX>{}</LocPinX><LocPinY>{}</LocPinY><Angle>{}</Angle><FlipX>{}</FlipX><FlipY>{}</FlipY></XForm>", f["id"], match f["type"].as_str() { Some("group") => "Group", Some("foreign") => "Foreign", _ => "Shape" }, n(x, "pin_x"), n(x, "pin_y"), n(x, "pin_loc_x"), n(x, "pin_loc_y"), n(x, "angle"), b("flip_x"), b("flip_y"))?;
    if let Some(l) = f.get("xform1d") { write!(s, "<XForm1D><BeginX>{}</BeginX><BeginY>{}</BeginY><EndX>{}</EndX><EndY>{}</EndY></XForm1D>", n(l, "begin_x"), n(l, "begin_y"), n(l, "end_x"), n(l, "end_y"))? }
    let l = &f["line"]; write!(s, "<Line><LineWeight>{}</LineWeight><LineColor>{}</LineColor><LinePattern>{}</LinePattern><Rounding>{}</Rounding><BeginArrow>{}</BeginArrow><EndArrow>{}</EndArrow><LineCap>{}</LineCap></Line>", if l.is_null() { 0.01 } else { n(l, "stroke_width") }, esc(l["colour"].as_str().unwrap_or("#000000")), if l.is_null() { 1. } else { n(l, "pattern") }, n(l, "rounding"), n(l, "begin_arrow"), n(l, "end_arrow"), n(l, "cap"))?;
    let q = &f["fill"]; write!(s, "<Fill><FillForegnd>{}</FillForegnd><FillBkgnd>{}</FillBkgnd><FillPattern>{}</FillPattern><ShdwPattern>{}</ShdwPattern><ShdwForegnd>{}</ShdwForegnd><ShapeShdwOffsetX>{}</ShapeShdwOffsetX><ShapeShdwOffsetY>{}</ShapeShdwOffsetY></Fill>", esc(q["foreground"].as_str().unwrap_or("#ffffff")), esc(q["background"].as_str().unwrap_or("#ffffff")), n(q, "pattern"), n(q, "shadow_pattern"), esc(q["shadow_colour"].as_str().unwrap_or("#808080")), n(q, "shadow_offset_x"), n(q, "shadow_offset_y"))?;
    let tb = &f["text_block"]; if !tb.is_null() { write!(s, "<TextBlock><LeftMargin>{}</LeftMargin><RightMargin>{}</RightMargin><TopMargin>{}</TopMargin><BottomMargin>{}</BottomMargin><VerticalAlign>{}</VerticalAlign></TextBlock>", n(tb, "left_margin"), n(tb, "right_margin"), n(tb, "top_margin"), n(tb, "bottom_margin"), n(tb, "vertical_align"))? }
    if let Some(t) = f.get("txt_xform") { write!(s, "<TextXForm><TxtPinX>{}</TxtPinX><TxtPinY>{}</TxtPinY><TxtWidth>{}</TxtWidth><TxtHeight>{}</TxtHeight><TxtLocPinX>{}</TxtLocPinX><TxtLocPinY>{}</TxtLocPinY><TxtAngle>{}</TxtAngle></TextXForm>", n(t, "pin_x"), n(t, "pin_y"), n(t, "width"), n(t, "height"), n(t, "pin_loc_x"), n(t, "pin_loc_y"), n(t, "angle"))? }
    let runs = vs(&f["runs"]); for (i, r) in runs.iter().enumerate() { let nm = r["font"].as_str().unwrap_or(""); let ft = if nm.is_empty() { None } else { Some(fontes.iter().position(|x| x == nm).unwrap_or_else(|| { fontes.push(nm.to_string()); fontes.len() - 1 })) }; let tam = n(r, "size"); write!(s, "<Char IX=\"{i}\">{}<Color>{}</Color><Style>{}</Style><Pos>{}</Pos><Strikethru>{}</Strikethru>{}</Char>", ft.map(|q| format!("<Font>{}</Font>", q + 1)).unwrap_or_default(), esc(r["colour"].as_str().unwrap_or("#000000")), n(r, "style"), n(r, "pos"), u8::from(r["strike"] == true), if (0.01..4.).contains(&tam) { format!("<Size>{tam}</Size>") } else { String::new() })? }
    if let Some(a) = f["align"].as_u64() { write!(s, "<Para IX=\"0\"><HorzAlign>{a}</HorzAlign></Para>")? }
    for (i, g) in vs(&f["geometry"]).iter().enumerate() { geometria(g, i, w, h, s)? } if let Some(tx) = f["text"].as_str().map(|t| t.trim_end_matches(['\n', '\0', '\u{1}'])).filter(|t| !t.trim_matches(|c: char| c.is_whitespace() || c == '\u{1}').is_empty()) { s.push_str("<Text>"); for (i, q) in tx.split('\u{1}').enumerate() { if i < runs.len() { write!(s, "<cp IX=\"{i}\"/>")? } if i == 0 && f["align"].is_u64() { s.push_str("<pp IX=\"0\"/>") } s.push_str(&esc(q)) } s.push_str("</Text>") }
    if let Some(d) = fg["data_b64"].as_str() { let bmp = n(fg, "type") == 1.; write!(s, "<ForeignData ForeignType=\"{}\"{}>{}</ForeignData>", if bmp { "Bitmap" } else { "EnhMetaFile" }, if bmp { format!(" CompressionType=\"{}\"", ["BMP", "JPEG", "GIF", "TIFF", "PNG"].get(n(fg, "format") as usize).unwrap_or(&"PNG")) } else { String::new() }, esc(d))? }
    let c = vs(&f["children"]); if !c.is_empty() { s.push_str("<Shapes>"); for q in c { forma(q, s, nivel + 1, fontes)? } s.push_str("</Shapes>") } s.push_str("</Shape>"); Ok(())
}
/// Pontas de linha que caem no meio de um lado (ou no centro) de uma forma ficam presas nela, como estavam no Visio.
fn presas(v: &[Value], s: &mut String) -> Result<()> {
    let q: Vec<(&Value, [P2; 5])> = v.iter().filter(|f| f.get("xform1d").is_none() && (f["line"].is_null() || n(&f["line"], "pattern") + n(&f["fill"], "pattern") > 0.)).map(|f| { let x = &f["xform"]; let (w, h, a) = (n(x, "width"), n(x, "height"), n(x, "angle")); let m = |lx: f64, ly: f64| { let (dx, dy) = (lx * w - n(x, "pin_loc_x"), ly * h - n(x, "pin_loc_y")); (n(x, "pin_x") + dx * a.cos() - dy * a.sin(), n(x, "pin_y") + dx * a.sin() + dy * a.cos()) }; (&f["id"], [m(0.5, 0.), m(0.5, 1.), m(0., 0.5), m(1., 0.5), m(0.5, 0.5)]) }).collect(); let mut o = String::new();
    for f in v { let Some(l) = f.get("xform1d") else { continue }; for (c, x, y) in [("BeginX", "begin_x", "begin_y"), ("EndX", "end_x", "end_y")] { if let Some(z) = q.iter().find(|z| z.1.iter().any(|p| (p.0 - n(l, x)).hypot(p.1 - n(l, y)) < 0.015)) { write!(o, "<Connect FromSheet=\"{}\" FromCell=\"{c}\" ToSheet=\"{}\" ToCell=\"PinX\"/>", f["id"], z.0)? } } }
    if !o.is_empty() { write!(s, "<Connects>{o}</Connects>")? } Ok(())
}
fn pagina(p: &Value, tag: &str, id: usize, s: &mut String, fontes: &mut Vec<String>) -> Result<()> {
    let nome = p["name"].as_str().filter(|x| !x.trim().is_empty()).map(esc).unwrap_or(format!("{} {id}", if tag == "Page" { "Página" } else { "Forma" })); let k = Some(n(p, "scale")).filter(|k| *k > 1e-6).unwrap_or(1.); let m = |c: &str| Some(n(p, c)).filter(|x| *x > 0.).unwrap_or(1.).clamp(0.1, 1e5);
    write!(s, "<{tag} ID=\"{}\" NameU=\"{nome}\" Name=\"{nome}\"{}{}><PageSheet><PageProps><PageWidth>{}</PageWidth><PageHeight>{}</PageHeight><PageScale>1</PageScale><DrawingScale>{}</DrawingScale></PageProps></PageSheet><Shapes>", p["id"], if p["background"] == true { " Background=\"1\"" } else { "" }, p["background_page_id"].as_i64().filter(|i| *i >= 0 && tag == "Page").map(|i| format!(" BackPage=\"{i}\"")).unwrap_or_default(), m("width_in"), m("height_in"), 1. / k)?;
    let v = vs(&p["shapes"]); for f in v { forma(f, s, 0, fontes)? } s.push_str("</Shapes>"); if tag == "Page" { presas(v, s)? } write!(s, "</{tag}>")?; Ok(())
}
pub fn vsd_em_xml(d: &[u8]) -> Result<Vec<u8>> {
    let j = protege("o arquivo do Visio", || super::vsd::le(d))?; let mut fontes = vec![]; let (mut pg, mut me) = (String::new(), String::new()); let (mut np, mut nm) = (0, 0);
    for (i, p) in vs(&j["pages"]).iter().enumerate() { np += vs(&p["shapes"]).len(); pagina(p, "Page", i + 1, &mut pg, &mut fontes)? } for (i, p) in vs(&j["masters"]).iter().enumerate() { let q = vs(&p["shapes"]).len(); if q > 0 { nm += q; pagina(p, "Master", i + 1, &mut me, &mut fontes)? } }
    if np + nm == 0 { bail!("não encontrei formas neste arquivo do Visio") } let ft: String = fontes.iter().enumerate().map(|(i, f)| format!("<FaceName ID=\"{}\" Name=\"{}\"/>", i + 1, esc(f))).collect();
    Ok(format!("<?xml version=\"1.0\" encoding=\"utf-8\"?><VisioDocument xmlns=\"http://schemas.microsoft.com/visio/2003/core\"><FaceNames>{ft}</FaceNames>{}<Pages>{pg}</Pages></VisioDocument>", if me.is_empty() { String::new() } else { format!("<Masters>{me}</Masters>") }).into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn diag_antigos_curva() { let p = curva(&[(0., 0.), (1., 2.), (3., 2.), (4., 0.)], &[], &[0., 0., 0., 0., 1., 1., 1., 1.], 3); assert_eq!((p[0], *p.last().unwrap()), ((0., 0.), (4., 0.))); let m = p[p.len() / 2]; assert!((m.0 - 2.).abs() < 1e-9 && (m.1 - 1.5).abs() < 1e-9, "{m:?}"); let q = curva(&[(0., 0.), (1., 2.), (3., 2.), (4., 0.)], &[], &[0., 1.], 3); assert_eq!(q[q.len() / 2], m); }
    #[test] fn diag_antigos_lixo() { for d in [&b"AC1027"[..], b"AC1015lixo lixo lixo", &[0xd0, 0xcf, 0x11, 0xe0, 1, 2]] { assert!(vsd_em_xml(d).is_err()) } }
}
