//! GIF animado da apresentação: a transição de um slide para o outro e os objetos que entram e saem a cada clique.
use super::{lista, n, svg, t, timing};
use crate::cena::vetor;
use anyhow::{bail, Result};
use image::{codecs::gif::{GifEncoder, Repeat}, RgbaImage};
use serde_json::{json, Value};
use std::{collections::HashSet, time::Duration};

/// Estados do slide: quais objetos estão escondidos antes do primeiro clique e depois de cada grupo de animações.
pub fn estados(sl: &Value) -> Vec<HashSet<String>> {
    let classe = |a: &Value| match t(a, "cl") { "ent" => "ent", "sai" => "sai", "" => timing::EFEITOS.iter().find(|x| x.0 == t(a, "e")).map(|x| x.2).unwrap_or("ent"), _ => "" }; let an: Vec<&Value> = lista(&sl["anim"]).iter().filter(|a| a["gat"].is_null()).collect();
    let mut some = HashSet::new(); let mut vistos = HashSet::new(); for a in &an { let o = t(a, "obj").to_string(); if vistos.insert(o.clone()) && classe(a) == "ent" { some.insert(o); } }
    let mut v = vec![some.clone()]; for (i, a) in an.iter().enumerate() { let o = t(a, "obj"); let mudou = match classe(a) { "ent" => some.remove(o), "sai" => some.insert(o.into()), _ => false }; let novo = t(a, "ini") == "clique" || i == 0; if mudou { if novo || v.len() == 1 { v.push(some.clone()) } else if let Some(u) = v.last_mut() { *u = some.clone() } } } v
}
/// Quadro `f` (0 a 1) da passagem de `a` para `b`.
pub fn mistura(a: &RgbaImage, b: &RgbaImage, tipo: &str, dir: &str, f: f32) -> RgbaImage {
    let (w, h) = a.dimensions(); let (wf, hf) = (w as f32, h as f32); let (dx, dy) = match dir { "dir" => (-1., 0.), "cima" => (0., 1.), "baixo" => (0., -1.), "ec" => (1., 1.), "dc" => (-1., 1.), "eb" => (1., -1.), "db" => (-1., -1.), _ => (1f32, 0f32) };
    let de = |i: &RgbaImage, x: f32, y: f32| if x >= 0. && y >= 0. && x < wf && y < hf { Some(*i.get_pixel(x as u32, y as u32)) } else { None }; let q = 1. - f;
    RgbaImage::from_fn(w, h, |x, y| { let (xf, yf) = (x as f32, y as f32); let (pa, pb) = (*a.get_pixel(x, y), *b.get_pixel(x, y)); let (u, v) = (xf / wf, yf / hf); let corte = |s: bool| if s { pb } else { pa };
        match tipo {
            "empurrar" | "panoramica" => de(b, xf - dx * q * wf, yf - dy * q * hf).or_else(|| de(a, xf + dx * f * wf, yf + dy * f * hf)).unwrap_or(pb),
            "cobrir" => de(b, xf - dx * q * wf, yf - dy * q * hf).unwrap_or(pa), "descobrir" => de(a, xf + dx * f * wf, yf + dy * f * hf).unwrap_or(pb),
            "revelar" => corte(if dx > 0. { u >= q } else if dx < 0. { u <= f } else if dy > 0. { v >= q } else { v <= f }),
            "dividir" | "portas" => corte((u - 0.5).abs() <= f / 2.), "circulo" => corte(((xf - wf / 2.).hypot(yf - hf / 2.)) <= f * wf.hypot(hf) / 2.), "losango" => corte((u - 0.5).abs() + (v - 0.5).abs() <= f), "mais" => corte((u - 0.5).abs() <= f / 2. || (v - 0.5).abs() <= f / 2.),
            "relogio" => { let g = (xf - wf / 2.).atan2(hf / 2. - yf) / std::f32::consts::TAU; corte((if g < 0. { g + 1. } else { g }) <= f) } "persianas" => corte((u * 6.).fract() <= f), "xadrez" => { let lin = (v * 6.) as u32; corte((u * 8. + if lin % 2 == 0 { 0. } else { 0.5 }).fract() <= f) }
            "dissolver" => { let r = ((x / 6).wrapping_mul(73856093) ^ (y / 6).wrapping_mul(19349663)) % 997; corte(r as f32 / 997. < f) }
            "zoom" => { let e = f.max(0.01); de(b, wf / 2. + (xf - wf / 2.) / e, hf / 2. + (yf - hf / 2.) / e).unwrap_or(pa) }
            _ => image::Rgba([0, 1, 2, 3].map(|j| (pa[j] as f32 * q + pb[j] as f32 * f).round() as u8)) } })
}
pub fn animado(d: &Value, quais: &[usize], esc: f32, a: &Value) -> Result<Vec<u8>> {
    let w = n(d, "w").unwrap_or(960.) as f32; let esc = esc.min(1280. / w); let seg = n(a, "segundos").unwrap_or(2.).clamp(0.05, 60.); let mut o = vec![]; let mut total = 0usize;
    { let mut g = GifEncoder::new_with_speed(&mut o, 10); if a["repetir"] != false { g.set_repeat(Repeat::Infinite)? }
        let mut poe = |i: &RgbaImage, s: f64| -> Result<()> { total += 1; if total > 3000 { bail!("o GIF ficaria longo demais: escolha menos slides") } let q = image::DynamicImage::ImageRgb8(vetor::opaca(i)).to_rgba8(); g.encode_frame(image::Frame::from_parts(q, 0, 0, image::Delay::from_saturating_duration(Duration::from_millis((s * 1000.) as u64))))?; Ok(()) };
        let mut antes: Option<RgbaImage> = None; const N: usize = 8;
        for i in quais { let sl = &d["slides"][*i]; let es = estados(sl); let cada = (seg / es.len() as f64).max(0.05); for (j, some) in es.iter().enumerate() {
            let img = if some.is_empty() { vetor::quadro(&svg(d, *i, "p")?.svg, esc, &a["imagem"])? } else { let mut q = d.clone(); if let Some(v) = q["slides"][*i]["objs"].as_array_mut() { for o in v { if some.contains(t(o, "id")) { o["oculto"] = json!(true) } } } vetor::quadro(&svg(&q, *i, "p")?.svg, esc, &a["imagem"])? };
            let (tipo, dir, dur) = if j == 0 { (t(&sl["trans"], "t"), t(&sl["trans"], "dir"), n(&sl["trans"], "dur").unwrap_or(0.7)) } else { ("esmaecer", "", 0.4) }; if let Some(x) = &antes { if !matches!(tipo, "" | "nenhuma" | "recortar") && x.dimensions() == img.dimensions() { let dur = dur.clamp(0.1, 5.); for k in 1..N { poe(&mistura(x, &img, tipo, dir, k as f32 / N as f32), dur / N as f64)? } } }
            poe(&img, cada)?; antes = Some(img) } } }
    Ok(o)
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn transicoes_do_gif() {
        let a = RgbaImage::from_pixel(80, 40, image::Rgba([255, 0, 0, 255])); let b = RgbaImage::from_pixel(80, 40, image::Rgba([0, 0, 255, 255])); let azul = |i: &RgbaImage| i.pixels().filter(|p| p[2] > 200 && p[0] < 60).count() as f32 / 3200.;
        for tp in ["empurrar", "cobrir", "descobrir", "revelar", "dividir", "circulo", "losango", "relogio", "persianas", "xadrez", "dissolver", "zoom"] { for d in ["esq", "dir", "cima", "baixo"] { let v: Vec<f32> = [0.1, 0.5, 0.95].iter().map(|f| azul(&mistura(&a, &b, tp, d, *f))).collect(); assert!(v[0] < 0.35 && v[0] < v[1] && v[1] < v[2] && v[2] > 0.8, "{tp} {d}: {v:?}") } }
        let m = mistura(&a, &b, "empurrar", "esq", 0.25); assert!(m.get_pixel(79, 5)[2] > 200 && m.get_pixel(2, 5)[0] > 200, "empurrar para a esquerda entra pela direita");
        let s = json!({"anim":[{"obj":"o1","e":"surgir","ini":"clique"},{"obj":"o2","cl":"ent","e":"surgir","ini":"com"},{"obj":"o1","cl":"sai","e":"surgir","ini":"clique"}]}); let e = estados(&s); assert_eq!(e.iter().map(|x| x.len()).collect::<Vec<_>>(), vec![2, 0, 1], "{e:?}");
    }
}
