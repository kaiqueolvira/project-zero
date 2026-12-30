//! Contorno do texto em volta das figuras: a silhueta sai do próprio desenho (transparência incluída) ou dos pontos que a pessoa editou.
use super::*;
use crate::{cena::desenho, comum::{self as k, lista, n, t}};
use serde_json::{json, Value};
use std::{collections::HashMap, sync::Mutex};

type Lin = Vec<(f64, f64)>;
/// Trechos ocupados em cada linha da silhueta, de 0 a 1 na largura do objeto já girado.
fn silhueta(d: &Value, o: &Value) -> Option<Vec<Lin>> {
    static G: Mutex<Option<HashMap<u64, Vec<Lin>>>> = Mutex::new(None);
    let mut q = o.clone(); let m = q.as_object_mut()?; for c in ["sombra", "brilho", "reflexo", "suave", "texto", "contorno", "acao", "x", "y", "id", "nome", "desvios"] { m.remove(c); }
    let ch = { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); q.to_string().hash(&mut h); t(&d["midia"], t(o, "src").trim_start_matches("m:")).len().hash(&mut h); h.finish() };
    if let Some(v) = G.lock().ok()?.get_or_insert_default().get(&ch) { return Some(v.clone()) }
    let (x0, y0) = (n(o, "x").unwrap_or(0.), n(o, "y").unwrap_or(0.)); let e = desenho::envolve(o); let (w, h) = (e.2.max(1.), e.3.max(1.)); let esc = (120. / h).min(400. / w).clamp(0.02, 4.);
    if let Some(m) = q.as_object_mut() { m.insert("x".into(), json!(x0)); m.insert("y".into(), json!(y0)); } let c = pagina::cena_de(d, None, None, "vt");
    let s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{w}\" height=\"{h}\" viewBox=\"{} {} {w} {h}\">{}</svg>", e.0, e.1, c.objeto(&q).svg); let i = image::load_from_memory(&k::png(&s, esc as f32).ok()?).ok()?.to_rgba8(); let lw = i.width() as f64;
    let v: Vec<Lin> = i.rows().map(|r| { let mut l: Lin = vec![]; let mut ini = None; for (x, p) in r.enumerate() { if p[3] > 40 { ini.get_or_insert(x); } else if let Some(a) = ini.take() { l.push((a as f64 / lw, x as f64 / lw)) } } if let Some(a) = ini { l.push((a as f64 / lw, 1.)) } l }).collect();
    if v.iter().all(|l| l.is_empty()) { return None } let mut g = G.lock().ok()?; let g = g.get_or_insert_default(); if g.len() > 300 { g.clear() } g.insert(ch, v.clone()); Some(v)
}
fn poligono(p: &[Value]) -> Vec<Lin> {
    let v: Vec<(f64, f64)> = p.iter().filter_map(|q| Some((q[0].as_f64()?, q[1].as_f64()?))).collect(); let nl = 120;
    (0..nl).map(|i| { let y = (i as f64 + 0.5) / nl as f64; let mut xs: Vec<f64> = (0..v.len()).filter_map(|j| { let (a, z) = (v[j], v[(j + 1) % v.len()]); ((a.1 > y) != (z.1 > y)).then(|| a.0 + (y - a.1) / (z.1 - a.1) * (z.0 - a.0)) }).collect(); xs.sort_by(f64::total_cmp); xs.chunks(2).filter(|c| c.len() == 2).map(|c| (c[0], c[1])).collect() }).collect()
}
/// Faixas (x0, y0, x1, y1) tomadas do texto. `atraves` deixa o texto entrar nos vãos da figura.
pub fn faixas(d: &Value, o: &Value, atraves: bool, g: f64) -> Option<Vec<[f64; 4]>> {
    let e = desenho::envolve(o); let ps = lista(&o["contorno"]); let v = if ps.len() > 2 { poligono(ps) } else { silhueta(d, o)? }; let (h, nl) = (e.3 + 2. * g, v.len()); let q = ((h / 4.).ceil() as usize).clamp(4, 120); let ph = h / q as f64; let mut out = vec![];
    for i in 0..q { let y = e.1 - g + i as f64 * ph; let l = |y: f64| ((y - e.1) / e.3.max(1.) * nl as f64).floor(); let (a, z) = (l(y - g).max(0.) as usize, l(y + ph + g)); if z < 0. { continue }
        let mut r: Lin = v.iter().take(z as usize + 1).skip(a).flatten().map(|q| (e.0 + q.0 * e.2 - g, e.0 + q.1 * e.2 + g)).collect(); r.sort_by(|a, b| a.0.total_cmp(&b.0)); let mut u: Lin = vec![]; for (a, z) in r { match u.last_mut() { Some(x) if !atraves || a < x.1 + 10. => x.1 = x.1.max(z), _ => u.push((a, z)) } } out.extend(u.into_iter().map(|(a, z)| [a, y, z, y + ph])) } Some(out)
}
/// Pontos para começar a editar o contorno: a silhueta de fora, simplificada.
pub fn pontos(d: &Value, o: &Value) -> Vec<Value> {
    let ps = lista(&o["contorno"]); if ps.len() > 2 { return ps.to_vec() } let Some(v) = silhueta(d, o) else { return vec![json!([0, 0]), json!([1, 0]), json!([1, 1]), json!([0, 1])] }; let nl = v.len() as f64; let l: Vec<(f64, f64, f64)> = v.iter().enumerate().filter(|(_, l)| !l.is_empty()).map(|(i, l)| (i as f64, l[0].0, l.last().unwrap().1)).collect();
    let (p, u) = (l[0].0, l.last().unwrap().0); let y = |i: f64| (i - p) / (u - p).max(1.) * ((u + 1.) / nl - p / nl) + p / nl; let mut c: Vec<(f64, f64)> = l.iter().map(|q| (q.2, y(q.0))).collect(); c.extend(l.iter().rev().map(|q| (q.1, y(q.0)))); let mut tol = 0.01; loop { let r = simples(&c, tol); if r.len() <= 24 || tol > 0.2 { return r.into_iter().map(|q| json!([(q.0 * 1e4).round() / 1e4, (q.1 * 1e4).round() / 1e4])).collect() } tol *= 1.4 }
}
fn simples(c: &[(f64, f64)], tol: f64) -> Vec<(f64, f64)> { if c.len() < 3 { return c.to_vec() } let (a, z) = (c[0], c[c.len() - 1]); let m = (z.0 - a.0).hypot(z.1 - a.1); let dist = |p: (f64, f64)| if m < 1e-9 { (p.0 - a.0).hypot(p.1 - a.1) } else { ((z.0 - a.0) * (a.1 - p.1) - (a.0 - p.0) * (z.1 - a.1)).abs() / m }; let (i, dm) = c.iter().enumerate().skip(1).take(c.len() - 2).map(|(i, p)| (i, dist(*p))).fold((0, 0.), |m, x| if x.1 > m.1 { x } else { m }); if dm < tol { return vec![a, z] } let mut v = simples(&c[..=i], tol); v.pop(); v.extend(simples(&c[i..], tol)); v }
/// Figuras em linha com o texto: qual lado fica livre. `lado`: ambos (padrão), esq, dir ou maior.
pub fn lado(o: &Value, r: &mut [f64; 4], cx: (f64, f64, f64, f64)) { let (e, dd) = (r[0] - cx.0, cx.0 + cx.2 - r[2]); match t(o, "lado") { "esq" => r[2] = 1e5, "dir" => r[0] = -1e5, "maior" => if e >= dd { r[2] = 1e5 } else { r[0] = -1e5 }, _ => {} } }

#[cfg(test)] mod testes {
    use super::*;
    #[test] fn volta_figura() {
        let d = json!({"tema":{"cores":{},"fontes":{"t":"Arial","c":"Arial"}},"w":400,"h":300}); let o = |geo: &str| json!({"tipo":"forma","geo":geo,"x":100,"y":100,"w":100,"h":100,"fundo":{"t":"cor","c":"#ff0000"}});
        let em = |v: &[[f64; 4]], y: f64| v.iter().filter(|r| r[1] <= y && r[3] > y).map(|r| (r[0], r[2])).collect::<Vec<_>>();
        let v = faixas(&d, &o("ellipse"), false, 0.).unwrap(); let (a, m) = (em(&v, 103.)[0], em(&v, 150.)[0]); assert!(m.1 - m.0 > 98. && a.1 - a.0 < 60., "{a:?} {m:?}");
        assert_eq!(em(&faixas(&d, &o("donut"), false, 0.).unwrap(), 150.).len(), 1); assert_eq!(em(&faixas(&d, &o("donut"), true, 0.).unwrap(), 150.).len(), 2);
        let p = pontos(&d, &o("diamond")); assert!((4..=24).contains(&p.len()), "{p:?}"); let mut q = o("rect"); q["contorno"] = json!([[0, 0], [0.5, 0], [0.5, 1], [0, 1]]); let v = faixas(&d, &q, false, 0.).unwrap(); let r = em(&v, 150.)[0]; assert!((r.1 - 150.).abs() < 1., "{r:?}");
        let v = faixas(&d, &o("rect"), false, 10.).unwrap(); let r = em(&v, 150.)[0]; assert!((r.0 - 90.).abs() < 1.5 && (r.1 - 210.).abs() < 1.5);
    }
}
