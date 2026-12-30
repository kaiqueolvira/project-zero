//! Tinta (traços à mão) entre os objetos da cena e o InkML que o Office guarda. Cada traço é uma forma livre com `tinta:{k, pts:[[x, y, pressão 0..1, ms]]}`, em pontos dentro da caixa `cw`×`ch`.
use crate::comum::{lista, n, t};
use serde_json::{json, Value};
use std::fmt::Write;

const HIM: f64 = 1000. * 2.54 / 72.; // pontos → milésimos de cm
pub fn eh(objs: &[Value]) -> bool { !objs.is_empty() && objs.iter().all(|o| lista(&o["tinta"]["pts"]).len() > 0 && o["caminho"].is_string()) }
fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;") }
/// Caminho suave que passa pelo meio de cada par de pontos (o mesmo de ui/comum/tinta.js).
pub fn caminho(p: &[(f64, f64)]) -> String {
    let Some(a) = p.first() else { return String::new() }; let mut s = format!("M{:.2} {:.2}", a.0, a.1); if p.len() < 3 { let b = p.last().unwrap(); write!(s, "L{:.2} {:.2}", b.0 + if p.len() == 1 { 0.01 } else { 0. }, b.1).ok(); return s }
    for i in 1..p.len() - 1 { let m = if i + 2 == p.len() { p[i + 1] } else { ((p[i].0 + p[i + 1].0) / 2., (p[i].1 + p[i + 1].1) / 2.) }; write!(s, "Q{:.2} {:.2} {:.2} {:.2}", p[i].0, p[i].1, m.0, m.1).ok(); } s
}
/// InkML dos traços; `cor` resolve uma cor do tema para RRGGBB.
pub fn inkml(objs: &[Value], cor: &dyn Fn(&str) -> String) -> String {
    let (mut br, mut tr) = (String::new(), String::new()); let canal = |c: &str| format!("<inkml:channel name=\"{c}\" type=\"integer\" min=\"-2.14748E9\" max=\"2.14748E9\" units=\"{}\"/>", if c == "X" || c == "Y" { "cm" } else { "dev" }); let prop = |c: &str, v: &str, u: &str| format!("<inkml:channelProperty channel=\"{c}\" name=\"resolution\" value=\"{v}\" units=\"{u}\"/>");
    for (i, o) in objs.iter().enumerate() {
        let k = t(&o["tinta"], "k"); let l = n(&o["linha"], "l").unwrap_or(1.) * 2.54 / 72.; let a = n(&o["linha"], "a").unwrap_or(1.); write!(br, "<inkml:brush xml:id=\"br{i}\"><inkml:brushProperty name=\"width\" value=\"{l:.4}\" units=\"cm\"/><inkml:brushProperty name=\"height\" value=\"{l:.4}\" units=\"cm\"/><inkml:brushProperty name=\"color\" value=\"#{}\"/>{}{}</inkml:brush>", esc(cor(t(&o["linha"], "c")).trim_start_matches('#')), if a < 1. { format!("<inkml:brushProperty name=\"transparency\" value=\"{:.0}\"/>", (1. - a) * 255.) } else { String::new() }, match k { "marca" => "<inkml:brushProperty name=\"tip\" value=\"rectangle\"/><inkml:brushProperty name=\"rasterOp\" value=\"maskPen\"/>", "lapis" => "<inkml:brushProperty name=\"inkEffects\" value=\"pencil\"/>", _ => "" }).ok();
        let (x, y) = (n(o, "x").unwrap_or(0.), n(o, "y").unwrap_or(0.)); let (fx, fy) = (n(o, "w").unwrap_or(1.) / n(o, "cw").unwrap_or(1.).max(0.01), n(o, "h").unwrap_or(1.) / n(o, "ch").unwrap_or(1.).max(0.01));
        let ps: Vec<String> = lista(&o["tinta"]["pts"]).iter().map(|p| { let g = |i: usize, d: f64| p[i].as_f64().unwrap_or(d); format!("{:.0} {:.0} {:.0} {:.0}", (x + g(0, 0.) * fx) * HIM, (y + g(1, 0.) * fy) * HIM, g(2, 0.5).clamp(0., 1.) * 32767., g(3, 0.)) }).collect(); write!(tr, "<inkml:trace contextRef=\"#ctx0\" brushRef=\"#br{i}\">{}</inkml:trace>", ps.join(",")).ok();
    }
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<inkml:ink xmlns:inkml=\"http://www.w3.org/2003/InkML\"><inkml:definitions><inkml:context xml:id=\"ctx0\"><inkml:inkSource xml:id=\"inkSrc0\"><inkml:traceFormat>{}{}{}{}</inkml:traceFormat><inkml:channelProperties>{}{}{}{}</inkml:channelProperties></inkml:inkSource></inkml:context>{br}</inkml:definitions>{tr}</inkml:ink>", canal("X"), canal("Y"), canal("F"), canal("T"), prop("X", "1000", "1/cm"), prop("Y", "1000", "1/cm"), prop("F", "0", "1/dev"), prop("T", "1", "1/dev"))
}
/// Pontos de um `trace`: aceita valor cheio (`!` ou nada), diferença (`'`) e diferença da diferença (`"`).
fn pontos(s: &str, canais: usize) -> Vec<Vec<f64>> {
    let (mut modo, mut v, mut d) = (vec!['!'; canais], vec![0f64; canais], vec![0f64; canais]); let mut r = vec![];
    for p in s.split(',') { let c: Vec<char> = p.chars().collect(); let (mut i, mut k) = (0, 0); while i < c.len() && k < canais { match c[i] { '!' | '\'' | '"' => { modo[k..].fill(c[i]); i += 1 } '*' => { k += 1; i += 1 } x if x == '-' || x == '.' || x.is_ascii_digit() => { let a = i; i += 1; while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.') { i += 1 } let q: f64 = c[a..i].iter().collect::<String>().parse().unwrap_or(0.); match modo[k] { '\'' => { d[k] = q; v[k] += q } '"' => { d[k] += q; v[k] += d[k] } _ => { d[k] = q - v[k]; v[k] = q } } k += 1 } _ => i += 1 } } if k > 1 { r.push(v.clone()); } if r.len() > 200_000 { break } }
    r
}
/// Lê o InkML para objetos da cena, com o canto em (0, 0). Devolve também largura e altura em pontos.
pub fn de_inkml(s: &str) -> Option<(Vec<Value>, f64, f64)> {
    let d = roxmltree::Document::parse(s).ok()?; let nome = |x: &roxmltree::Node| x.tag_name().name().to_owned(); let todos = |k: &'static str| d.descendants().filter(move |x| x.is_element() && x.tag_name().name() == k); let idx = |x: roxmltree::Node| x.attribute(("http://www.w3.org/XML/1998/namespace", "id")).unwrap_or("").to_owned();
    let mut canais: Vec<String> = d.descendants().find(|x| nome(x) == "traceFormat").map(|f| f.children().filter(|x| nome(x) == "channel").map(|x| x.attribute("name").unwrap_or("").to_owned()).collect()).unwrap_or_default(); if canais.len() < 2 { canais = vec!["X".into(), "Y".into()] }
    let res = |c: &str| todos("channelProperty").find(|x| x.attribute("channel") == Some(c) && x.attribute("name") == Some("resolution")).map(|x| { let v = x.attribute("value").and_then(|v| v.parse::<f64>().ok()).unwrap_or(1000.); match x.attribute("units") { Some("1/in") => v / 2.54, Some("1/mm") => v * 10., _ => v } }).filter(|v| *v > 0.).unwrap_or(1000.); let (rx, ry) = (72. / 2.54 / res("X"), 72. / 2.54 / res("Y")); let pos = |c: &str| canais.iter().position(|x| x == c); let (ix, iy, jf, jt) = (pos("X")?, pos("Y")?, pos("F"), pos("T"));
    let mut v: Vec<(Vec<[f64; 4]>, Value, String)> = vec![]; let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for tr in todos("trace") {
        let ps: Vec<[f64; 4]> = pontos(tr.text().unwrap_or(""), canais.len()).iter().enumerate().map(|(i, p)| [p[ix] * rx, p[iy] * ry, jf.map(|k| (p[k] / 32767.).clamp(0., 1.)).unwrap_or(0.5), jt.map(|k| p[k]).unwrap_or(i as f64 * 8.)]).collect(); if ps.is_empty() { continue } let t0 = ps[0][3]; let ps: Vec<[f64; 4]> = ps.into_iter().map(|p| [p[0], p[1], p[2], (p[3] - t0).max(0.)]).collect();
        let b = todos("brush").find(|b| Some(idx(*b).as_str()) == tr.attribute("brushRef").map(|r| r.trim_start_matches('#'))); let g = |k: &str| b.and_then(|b| b.children().find(|x| x.attribute("name") == Some(k))).and_then(|x| x.attribute("value")); let un = b.and_then(|b| b.children().find(|x| x.attribute("name") == Some("width"))).and_then(|x| x.attribute("units")); let l = g("width").and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.035) * match un { Some("in") => 72., Some("mm") => 7.2 / 2.54, _ => 72. / 2.54 };
        let c = g("color").filter(|c| c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|x| x.is_ascii_hexdigit())).unwrap_or("#000000"); let a = 1. - g("transparency").and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.) / 255.; let k = if g("tip") == Some("rectangle") || g("rasterOp") == Some("maskPen") { "marca" } else if g("inkEffects") == Some("pencil") { "lapis" } else { "caneta" }; let a = if k == "marca" && a >= 1. { 0.4 } else { a.clamp(0.05, 1.) };
        for p in &ps { x0 = x0.min(p[0]); y0 = y0.min(p[1]); x1 = x1.max(p[0]); y1 = y1.max(p[1]); } v.push((ps, json!({"c":c,"l":(l * 100.).round() / 100.,"a":a}), k.into()));
    }
    if v.is_empty() { return None } let r = |v: f64| (v * 100.).round() / 100.;
    let objs = v.into_iter().enumerate().map(|(i, (ps, li, k))| { let (a, b) = ps.iter().fold((f64::MAX, f64::MAX), |m, p| (m.0.min(p[0]), m.1.min(p[1]))); let (c, d) = ps.iter().fold((f64::MIN, f64::MIN), |m, p| (m.0.max(p[0]), m.1.max(p[1]))); let (w, h) = ((c - a).max(0.1), (d - b).max(0.1)); let pt: Vec<(f64, f64)> = ps.iter().map(|p| (p[0] - a, p[1] - b)).collect(); json!({"id":format!("t{}", i + 1),"tipo":"forma","geo":"livre","x":r(a - x0),"y":r(b - y0),"w":r(w),"h":r(h),"cw":r(w),"ch":r(h),"caminho":caminho(&pt),"linha":li,"tinta":{"k":k,"pts":ps.iter().zip(&pt).map(|(p, q)| json!([r(q.0), r(q.1), r(p[2]), p[3].round()])).collect::<Vec<_>>()}}) }).collect();
    Some((objs, r((x1 - x0).max(0.1)), r((y1 - y0).max(0.1))))
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn tinta_vai_e_volta() {
        let o = json!([{"x":10.0,"y":5.0,"w":40.0,"h":20.0,"cw":40.0,"ch":20.0,"caminho":"M0 0","linha":{"c":"#ff0000","l":2.0,"a":0.4},"tinta":{"k":"marca","pts":[[0.0,0.0,0.5,0],[20.0,20.0,1.0,16],[40.0,0.0,0.2,32]]}}]); let (v, w, h) = de_inkml(&inkml(o.as_array().unwrap(), &|c| c.to_owned())).unwrap(); assert!((w - 40.).abs() < 0.1 && (h - 20.).abs() < 0.1); assert_eq!(v[0]["tinta"]["k"], "marca"); assert_eq!(v[0]["linha"]["c"], "#ff0000"); assert_eq!(v[0]["tinta"]["pts"].as_array().unwrap().len(), 3); assert_eq!(v[0]["tinta"]["pts"][1][3], 16.0);
        assert_eq!(pontos("10 20,'1-2,\"1 1,!5 5", 2), vec![vec![10., 20.], vec![11., 18.], vec![13., 17.], vec![5., 5.]]);
    }
}
