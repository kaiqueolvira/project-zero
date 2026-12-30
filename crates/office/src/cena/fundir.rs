//! Mesclar formas: união, combinação, fragmento, interseção e subtração sobre os contornos reais.
use super::{desenho, geo};
use crate::comum::{b, n, t};
use anyhow::{bail, Result};
use i_overlay::{core::{fill_rule::FillRule, overlay_rule::OverlayRule}, float::single::SingleFloatOverlay};
use resvg::{tiny_skia::PathSegment, usvg};
use serde_json::{json, Value};
use std::fmt::Write;

type Pt = [f64; 2];
type Area = Vec<Vec<Vec<Pt>>>;

/// Contornos do caminho SVG, com curvas divididas em segmentos curtos.
fn achata(d: &str) -> Result<Vec<Vec<Pt>>> {
    let x = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"9000\" height=\"9000\"><path d=\"{}\"/></svg>", d.replace(['"', '<', '&'], "")); let arv = usvg::Tree::from_str(&x, &usvg::Options::default())?; let mut o: Vec<Vec<Pt>> = vec![]; let mut at: Vec<Pt> = vec![];
    fn anda(g: &usvg::Group, f: &mut dyn FnMut(PathSegment)) { for q in g.children() { match q { usvg::Node::Path(p) => p.data().segments().for_each(&mut *f), usvg::Node::Group(g) => anda(g, f), _ => {} } } }
    let p = |q: resvg::tiny_skia::Point| [q.x as f64, q.y as f64]; let passos = |v: &[Pt]| { let c: f64 = v.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum(); ((c / 3.).ceil() as usize).clamp(4, 48) };
    anda(arv.root(), &mut |s| match s {
        PathSegment::MoveTo(a) => { if at.len() > 2 { o.push(std::mem::take(&mut at)) } at = vec![p(a)] } PathSegment::LineTo(a) => at.push(p(a)),
        PathSegment::QuadTo(a, z) => { let (i, a, z) = (at[at.len() - 1], p(a), p(z)); let k = passos(&[i, a, z]); for j in 1..=k { let u = j as f64 / k as f64; let v = 1. - u; at.push([0, 1].map(|e| v * v * i[e] + 2. * v * u * a[e] + u * u * z[e])) } }
        PathSegment::CubicTo(a, c, z) => { let (i, a, c, z) = (at[at.len() - 1], p(a), p(c), p(z)); let k = passos(&[i, a, c, z]); for j in 1..=k { let u = j as f64 / k as f64; let v = 1. - u; at.push([0, 1].map(|e| v * v * v * i[e] + 3. * v * v * u * a[e] + 3. * v * u * u * c[e] + u * u * u * z[e])) } }
        PathSegment::Close => if at.len() > 2 { o.push(std::mem::take(&mut at)) },
    }); if at.len() > 2 { o.push(at) } Ok(o)
}
/// Contorno da forma já na posição, inversão e giro em que aparece na página.
fn contorno(o: &Value) -> Result<Area> {
    if !o["x1"].is_null() || !["forma", "texto"].contains(&t(o, "tipo")) || b(o, "aberto") { bail!("só formas fechadas podem ser mescladas") }
    let (x, y, w, h) = desenho::caixa(o); let d = match o["caminho"].as_str() { Some(c) => desenho::escala_caminho(c, w / n(o, "cw").unwrap_or(w).max(0.01), h / n(o, "ch").unwrap_or(h).max(0.01)), None => { let v = geo::pecas(if t(o, "geo").is_empty() { "rect" } else { t(o, "geo") }, &o["aj"], w, h); v.iter().find(|p| p.tom == 1).or_else(|| v.iter().find(|p| p.tom != 0)).map(|p| p.d.clone()).unwrap_or_default() } };
    let mut v = achata(&d)?; if v.is_empty() { bail!("a forma \"{}\" não tem área para mesclar", t(o, "nome")) } let (s, c) = n(o, "rot").unwrap_or(0.).to_radians().sin_cos();
    for q in v.iter_mut().flatten() { if b(o, "fh") { q[0] = w - q[0] } if b(o, "fv") { q[1] = h - q[1] } let (a, z) = (q[0] - w / 2., q[1] - h / 2.); *q = [x + w / 2. + a * c - z * s, y + h / 2. + a * s + z * c] }
    let nada: Vec<Vec<Pt>> = vec![]; Ok(v.overlay(&nada, OverlayRule::Subject, FillRule::EvenOdd))
}
fn faz(a: &Area, z: &Area, r: OverlayRule) -> Area { a.overlay(z, r, FillRule::NonZero) }
/// Forma livre com a aparência de `m` e os contornos de `a`.
fn forma(m: &Value, a: &Area) -> Option<Value> {
    let v: Vec<Pt> = a.iter().flatten().flatten().copied().collect(); if v.is_empty() { return None } let (x0, y0, x1, y1) = v.iter().fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |q, p| (q.0.min(p[0]), q.1.min(p[1]), q.2.max(p[0]), q.3.max(p[1]))); let (w, h) = (x1 - x0, y1 - y0); if w < 0.2 || h < 0.2 { return None }
    let mut d = String::new(); for c in a.iter().flatten() { for (i, p) in c.iter().enumerate() { let _ = write!(d, "{}{:.2} {:.2}", if i == 0 { 'M' } else { 'L' }, p[0] - x0, p[1] - y0); } d.push('Z') } let r = |v: f64| (v * 100.).round() / 100.;
    let mut o = m.clone(); let k = o.as_object_mut()?; for q in ["rot", "fh", "fv", "aj", "pontos", "id", "ph"] { k.remove(q); } for (q, v) in [("tipo", json!("forma")), ("geo", json!("livre")), ("x", json!(r(x0))), ("y", json!(r(y0))), ("w", json!(r(w))), ("h", json!(r(h))), ("cw", json!(r(w))), ("ch", json!(r(h))), ("caminho", json!(d))] { k.insert(q.into(), v); } Some(o)
}
/// Junta as formas na ordem recebida. A primeira dá a aparência e é a base da subtração.
pub fn funde(v: &[Value], modo: &str) -> Result<Vec<Value>> {
    if v.len() < 2 { bail!("escolha 2 ou mais formas") } if v.len() > 40 { bail!("no máximo 40 formas por vez") } let c = v.iter().map(contorno).collect::<Result<Vec<_>>>()?; let junta = |r: OverlayRule| c[1..].iter().fold(c[0].clone(), |a, z| faz(&a, z, r));
    let r: Vec<Value> = match modo {
        "uniao" => vec![junta(OverlayRule::Union)], "combinar" => vec![junta(OverlayRule::Xor)], "intersecao" => vec![junta(OverlayRule::Intersect)], "subtrair" => vec![junta(OverlayRule::Difference)],
        "fragmento" => { let mut p: Vec<Area> = vec![]; for z in &c { let mut resto = z.clone(); let mut novo = vec![]; for a in p { let i = faz(&a, z, OverlayRule::Intersect); let f = faz(&a, z, OverlayRule::Difference); resto = faz(&resto, &a, OverlayRule::Difference); novo.extend(i.into_iter().chain(f).map(|s| vec![s])) } novo.extend(resto.into_iter().map(|s| vec![s])); p = novo; if p.len() > 500 { bail!("pedaços demais") } } p }
        x => bail!("modo desconhecido: {x} (use uniao, combinar, fragmento, intersecao ou subtrair)"),
    }.iter().enumerate().filter_map(|(i, a)| { let mut o = forma(&v[0], a)?; if i > 0 { o.as_object_mut()?.remove("texto"); o["texto"] = json!({"ps":[{"rs":[]}],"v":"meio"}) } Some(o) }).collect();
    if r.is_empty() { bail!("o resultado ficou vazio: as formas não se sobrepõem") } Ok(r)
}
/// Comando da tela: recebe os objetos e devolve as formas novas.
pub fn cmd_fundir(_: &so_core::Ctx, a: &Value) -> Result<Value> { Ok(json!({"objs":funde(crate::comum::lista(&a["objs"]), t(a, "modo"))?})) }

#[cfg(test)]
mod testes {
    use super::*;
    fn q(x: f64, y: f64, w: f64, h: f64) -> Value { json!({"tipo":"forma","geo":"rect","x":x,"y":y,"w":w,"h":h}) }
    fn area(o: &Value) -> f64 { achata(t(o, "caminho")).unwrap().iter().map(|c| { let n = c.len(); (0..n).map(|i| c[i][0] * c[(i + 1) % n][1] - c[(i + 1) % n][0] * c[i][1]).sum::<f64>() / 2. }).sum::<f64>().abs() }
    #[test] fn areas() {
        let v = [q(0., 0., 100., 100.), q(50., 50., 100., 100.)]; for (m, a, k) in [("uniao", 17500., 1), ("intersecao", 2500., 1), ("subtrair", 7500., 1), ("combinar", 15000., 1), ("fragmento", 17500., 3)] { let r = funde(&v, m).unwrap(); assert_eq!(r.len(), k, "{m}"); let s: f64 = r.iter().map(area).sum(); assert!((s - a).abs() < 5., "{m}: {s}") }
        let r = funde(&[json!({"tipo":"forma","geo":"ellipse","x":0,"y":0,"w":100,"h":100}), q(200., 0., 10., 10.)], "uniao").unwrap(); assert!((area(&r[0]) - 7853.98 - 100.).abs() < 40., "{}", area(&r[0]));
        let mut g = q(0., 0., 100., 20.); g["rot"] = json!(90); let r = funde(&[g, q(45., -30., 10., 80.)], "uniao").unwrap(); assert!((n(&r[0], "w").unwrap() - 20.).abs() < 0.1 && (n(&r[0], "h").unwrap() - 100.).abs() < 0.1); assert!(funde(&[q(0., 0., 9., 9.), q(50., 0., 9., 9.)], "intersecao").is_err());
    }
}
