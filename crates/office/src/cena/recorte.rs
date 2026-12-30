//! Tratamento de imagem que não depende de modelo: tirar o plano de fundo e compactar.
use crate::comum::{data_uri, lista, medida_img, n, para_uri, t};
use anyhow::{Result, anyhow, bail};
use image::{DynamicImage, ImageFormat, RgbaImage, imageops};
use serde_json::{Value, json};
use std::collections::VecDeque;

type C3 = [f32; 3];
/// sRGB -> Lab, para a distância entre cores combinar com o olho.
fn lab(p: [u8; 3]) -> C3 {
    let l = p.map(|c| { let c = c as f32 / 255.; if c > 0.04045 { ((c + 0.055) / 1.055).powf(2.4) } else { c / 12.92 } }); let f = |v: f32| if v > 0.008856 { v.cbrt() } else { 7.787 * v + 16. / 116. };
    let (x, y, z) = (f((0.4124 * l[0] + 0.3576 * l[1] + 0.1805 * l[2]) / 0.95047), f(0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2]), f((0.0193 * l[0] + 0.1192 * l[1] + 0.9505 * l[2]) / 1.08883)); [116. * y - 16., 500. * (x - y), 200. * (y - z)]
}
fn dist(a: &C3, b: &C3) -> f32 { ((a[0] - b[0]).powi(2) * 0.6 + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt() }
/// Agrupa as cores em até `k` centros (k-médias com começo pelo mais distante).
fn centros(v: &[C3], k: usize) -> Vec<C3> {
    let Some(p) = v.first() else { return vec![] }; let mut c = vec![*p]; while c.len() < k { let perto = |x: &C3| c.iter().map(|q| dist(q, x)).fold(f32::MAX, f32::min); let Some(m) = v.iter().max_by(|a, b| perto(a).total_cmp(&perto(b))) else { break }; if perto(m) < 4. { break } c.push(*m) }
    for _ in 0..8 { let mut s = vec![([0f32; 3], 0f32); c.len()]; for x in v { let i = (0..c.len()).min_by(|a, b| dist(&c[*a], x).total_cmp(&dist(&c[*b], x))).unwrap_or(0); for z in 0..3 { s[i].0[z] += x[z] } s[i].1 += 1. } for (q, s) in c.iter_mut().zip(&s) { if s.1 > 0. { *q = s.0.map(|z| z / s.1) } } } c
}
/// Máscara (true = fundo) a partir da borda da imagem e das marcas do usuário (frações de 0 a 1).
fn mascara(im: &RgbaImage, tol: f32, manter: &[(f32, f32)], tirar: &[(f32, f32)]) -> Vec<bool> {
    let (w, h) = (im.width() as usize, im.height() as usize); let px: Vec<C3> = im.pixels().map(|p| lab([p.0[0], p.0[1], p.0[2]])).collect(); let borda = |x: usize, y: usize| x == 0 || y == 0 || x + 1 == w || y + 1 == h;
    let raio = (w.min(h) / 60).max(2); let pinta = |ms: &[(f32, f32)]| { let mut m = vec![false; w * h]; for (fx, fy) in ms { let (cx, cy) = ((fx * w as f32) as isize, (fy * h as f32) as isize); let r = raio as isize; for y in cy - r..=cy + r { for x in cx - r..=cx + r { if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h && (x - cx).pow(2) + (y - cy).pow(2) <= r * r { m[y as usize * w + x as usize] = true } } } } m }; let (mk, mt) = (pinta(manter), pinta(tirar));
    let mut amostra: Vec<C3> = vec![]; for y in 0..h { for x in 0..w { let i = y * w + x; if (borda(x, y) || mt[i]) && !mk[i] && im.as_raw()[i * 4 + 3] > 20 { amostra.push(px[i]) } } } let passo = (amostra.len() / 4000).max(1); let amostra: Vec<C3> = amostra.into_iter().step_by(passo).collect(); let cs = centros(&amostra, 6);
    // Cores do que o usuário mandou manter afastam o fundo.
    let cm = centros(&(0..w * h).filter(|i| mk[*i]).step_by(3).map(|i| px[i]).collect::<Vec<_>>(), 4); let perto = |c: &[C3], x: &C3| c.iter().map(|q| dist(q, x)).fold(f32::MAX, f32::min);
    let mut f = vec![false; w * h]; let mut q = VecDeque::new(); for i in 0..w * h { let (x, y) = (i % w, i / w); if !mk[i] && (mt[i] || im.as_raw()[i * 4 + 3] <= 20 || borda(x, y) && perto(&cs, &px[i]) < tol) { f[i] = true; q.push_back(i) } }
    while let Some(i) = q.pop_front() { let (x, y) = (i % w, i / w); let mut v = |j: usize| { if f[j] || mk[j] { return } let d = perto(&cs, &px[j]); let viz = dist(&px[i], &px[j]); if (d < tol || d < tol * 1.8 && viz < tol * 0.22) && d < perto(&cm, &px[j]) { f[j] = true; q.push_back(j) } }; if x > 0 { v(i - 1) } if x + 1 < w { v(i + 1) } if y > 0 { v(i - w) } if y + 1 < h { v(i + w) } }
    // Ilhas pequenas trocam de lado: sujeira no fundo e furos no assunto.
    let mut visto = vec![false; w * h]; let min = (w * h / 400).max(12); for i in 0..w * h { if visto[i] { continue } let lado = f[i]; let mut g = vec![i]; visto[i] = true; let mut k = 0; let mut preso = false; while k < g.len() { let j = g[k]; k += 1; preso |= mk[j] || mt[j]; let (x, y) = (j % w, j / w); for z in [(x > 0).then(|| j - 1), (x + 1 < w).then(|| j + 1), (y > 0).then(|| j - w), (y + 1 < h).then(|| j + w)].into_iter().flatten() { if !visto[z] && f[z] == lado { visto[z] = true; g.push(z) } } } if g.len() < min && !preso { for j in g { f[j] = !lado } } }
    f
}
/// Devolve {src, w, h, parte}: `parte` é a fração da imagem que saiu.
pub fn tira_fundo(src: &str, a: &Value) -> Result<Value> {
    let im = abre(src)?.to_rgba8(); let (w, h) = im.dimensions(); let k = (700. / w.max(h) as f32).min(1.); let mini = if k < 1. { imageops::resize(&im, ((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1), imageops::FilterType::Triangle) } else { im.clone() };
    let marcas = |k: &str| -> Vec<(f32, f32)> { crate::comum::lista(&a[k]).iter().filter_map(|p| Some((p[0].as_f64()?.clamp(0., 1.) as f32, p[1].as_f64()?.clamp(0., 1.) as f32))).take(400).collect() };
    let tol = n(a, "tolerancia").unwrap_or(25.).clamp(1., 100.) as f32 * 0.6; let m = mascara(&mini, tol, &marcas("manter"), &marcas("tirar")); let parte = m.iter().filter(|x| **x).count() as f64 / m.len().max(1) as f64;
    let g = image::GrayImage::from_fn(mini.width(), mini.height(), |x, y| image::Luma([if m[(y * mini.width() + x) as usize] { 0 } else { 255 }])); let g = imageops::blur(&g, 0.7); let g = if k < 1. { imageops::resize(&g, w, h, imageops::FilterType::Triangle) } else { g };
    let mut o = im; for (p, g) in o.pixels_mut().zip(g.pixels()) { let v = ((g.0[0] as f32 - 90.) / 130.).clamp(0., 1.); p.0[3] = (p.0[3] as f32 * v).round() as u8 } Ok(json!({"src":guarda(&DynamicImage::ImageRgba8(o), ImageFormat::Png)?,"w":w,"h":h,"parte":(parte * 1000.).round() / 1000.}))
}
fn abre(src: &str) -> Result<DynamicImage> {
    let (ext, d) = data_uri(src).ok_or_else(|| anyhow!("a imagem precisa vir como data URI"))?; if ext == "svg" { let (w, h) = medida_img(src).unwrap_or((400., 300.)); let s = String::from_utf8(d)?; return Ok(image::load_from_memory(&crate::comum::png(&s, (1600. / w.max(h)).clamp(1., 4.) as f32)?)?) }
    let mut l = image::ImageReader::new(std::io::Cursor::new(d)).with_guessed_format()?; let mut lim = image::Limits::default(); lim.max_image_width = Some(20000); lim.max_image_height = Some(20000); l.limits(lim); Ok(l.decode()?)
}
fn guarda(im: &DynamicImage, f: ImageFormat) -> Result<String> { let mut o = std::io::Cursor::new(vec![]); im.write_to(&mut o, f)?; para_uri(if f == ImageFormat::Png { "a.png" } else { "a.jpg" }, &o.into_inner()).ok_or_else(|| anyhow!("não deu para gravar a imagem")) }
/// Reduz a imagem ao tamanho em que aparece. a: {w, h (pontos), ppp, corte?: [l,t,r,b], qualidade?}. Nunca devolve maior que a original.
pub fn compacta(src: &str, a: &Value) -> Result<Value> {
    let igual = |src: &str, c: Value| { let (w, h) = medida_img(src).unwrap_or((1., 1.)); json!({"src":src,"w":w,"h":h,"corte":c,"antes":src.len() * 3 / 4,"depois":src.len() * 3 / 4}) }; if src.starts_with("data:image/svg") { return Ok(igual(src, a["corte"].clone())) }
    let mut im = abre(src)?; let ct: Vec<f64> = (0..4).map(|i| a["corte"][i].as_f64().unwrap_or(0.).clamp(0., 0.98)).collect(); let tira = a["tirar_corte"] != false && ct.iter().any(|c| *c > 0.); let (w0, h0) = (im.width() as f64, im.height() as f64);
    if tira { let (x, y) = ((w0 * ct[0]) as u32, (h0 * ct[1]) as u32); im = im.crop_imm(x, y, ((w0 * (1. - ct[0] - ct[2])).round() as u32).max(1), ((h0 * (1. - ct[1] - ct[3])).round() as u32).max(1)) }
    let ppp = n(a, "ppp").unwrap_or(150.); if !(30. ..=600.).contains(&ppp) { bail!("resolução inválida: use de 30 a 600 ppp") } let (vw, vh) = (n(a, "w").unwrap_or(im.width() as f64 * 0.75), n(a, "h").unwrap_or(im.height() as f64 * 0.75)); let (cw, ch) = if tira { (1., 1.) } else { (1. - ct[0] - ct[2], 1. - ct[1] - ct[3]) }; let k = (vw / cw.max(0.02) / 72. * ppp / im.width() as f64).max(vh / ch.max(0.02) / 72. * ppp / im.height() as f64);
    if k < 0.98 { im = im.resize_exact(((im.width() as f64 * k).round() as u32).max(1), ((im.height() as f64 * k).round() as u32).max(1), imageops::FilterType::Lanczos3) }
    let transp = im.color().has_alpha() && im.to_rgba8().pixels().any(|p| p.0[3] < 250); let png = guarda(&im, ImageFormat::Png)?; let novo = if transp { png } else { let mut o = vec![]; image::codecs::jpeg::JpegEncoder::new_with_quality(&mut o, n(a, "qualidade").unwrap_or(85.).clamp(20., 100.) as u8).encode_image(&DynamicImage::ImageRgb8(im.to_rgb8()))?; let j = para_uri("a.jpg", &o).ok_or_else(|| anyhow!("não deu para gravar a imagem"))?; if j.len() < png.len() { j } else { png } };
    if novo.len() >= src.len() && !tira { return Ok(igual(src, a["corte"].clone())) } Ok(json!({"src":novo,"w":im.width(),"h":im.height(),"corte":if tira { Value::Null } else { a["corte"].clone() },"antes":src.len() * 3 / 4,"depois":novo.len() * 3 / 4}))
}
/// Troca cada imagem cortada pelo pedaço que aparece. Devolve quantas trocou. Corte para fora (margem) e SVG ficam como estão.
pub fn sem_cortes(d: &mut Value, ppp: f64) -> Result<usize> {
    fn anda(v: &mut Value, ms: &Value, novas: &mut Vec<String>, ppp: f64, base: usize) -> Result<()> { match v { Value::Object(_) => { let c: Vec<f64> = lista(&v["corte"]).iter().filter_map(Value::as_f64).collect(); if v["tipo"] == "imagem" && c.iter().any(|x| *x > 0.) && c.iter().all(|x| *x >= 0.) { let s = v["src"].as_str().unwrap_or(""); let u = if let Some(q) = s.strip_prefix("m:") { ms[q].as_str().unwrap_or("") } else { s }; if u.starts_with("data:image/") && !u.starts_with("data:image/svg") { let r = compacta(u, &json!({"corte":v["corte"],"w":v["w"],"h":v["h"],"ppp":ppp,"qualidade":95}))?; v["src"] = json!(format!("m:_c{}", base + novas.len())); novas.push(r["src"].as_str().unwrap_or("").into()); v.as_object_mut().unwrap().remove("corte"); } } for (k_, x) in v.as_object_mut().unwrap() { if k_ != "midia" { anda(x, ms, novas, ppp, base)? } } } Value::Array(a) => for x in a { anda(x, ms, novas, ppp, base)? }, _ => {} } Ok(()) }
    let mut ms = d["midia"].take(); if !ms.is_object() { ms = json!({}) } let mut novas = vec![]; let base = ms.as_object().unwrap().len(); let r = anda(d, &ms, &mut novas, ppp.clamp(30., 600.), base); let q = novas.len(); for (i, u) in novas.into_iter().enumerate() { ms[format!("_c{}", base + i)] = json!(u) } d["midia"] = ms; r.map(|_| q)
}
/// Comando único para as telas: acao fundo | compactar.
pub fn trata(a: &Value) -> Result<Value> { let u = match a["src"].as_str() { Some(s) => s.to_owned(), None => crate::comum::imagem_de(a["caminho"].as_str().ok_or_else(|| anyhow!("mande 'src' ou 'caminho'"))?)?.0 }; match t(a, "acao") { "fundo" => tira_fundo(&u, a), "compactar" => compacta(&u, a), x => bail!("ação desconhecida: '{x}'; use fundo ou compactar") } }
pub fn comando() -> so_core::Cmd { so_core::cmd("imagem_tratar", "Trata uma imagem ('src' em data URI ou 'caminho'). acao 'fundo' tira o plano de fundo (tolerancia 1 a 100; 'manter' e 'tirar' são pontos [x,y] de 0 a 1); acao 'compactar' reduz para o tamanho em que aparece (w, h em pontos, ppp, corte)", json!({"acao":{"type":"string","enum":["fundo","compactar"]},"src":{"type":"string"},"caminho":{"type":"string"},"tolerancia":{"type":"number"},"manter":{"type":"array"},"tirar":{"type":"array"},"w":{"type":"number"},"h":{"type":"number"},"ppp":{"type":"number"},"corte":{"type":"array"},"tirar_corte":{"type":"boolean"},"qualidade":{"type":"number"}}), &["acao"], false, |_, a| trata(a)) }
#[cfg(test)]
mod testes { use super::*;
    fn disco() -> String { let im = RgbaImage::from_fn(200, 160, |x, y| { let d = (x as f32 - 100.).hypot(y as f32 - 80.); if d < 50. { image::Rgba([200, 40, 40, 255]) } else { image::Rgba([200 + (x / 20) as u8, 220, 240 - (y / 16) as u8, 255]) } }); guarda(&DynamicImage::ImageRgba8(im), ImageFormat::Png).unwrap() }
    #[test] fn tira_o_ceu_e_deixa_o_disco() { let r = tira_fundo(&disco(), &json!({})).unwrap(); let im = abre(t(&r, "src")).unwrap().to_rgba8(); assert_eq!(im.get_pixel(5, 5).0[3], 0); assert_eq!(im.get_pixel(100, 80).0[3], 255); assert!((n(&r, "parte").unwrap() - 0.755).abs() < 0.03, "{r}"); }
    #[test] fn imagem_cortada_perde_a_sobra() { let mut d = json!({"midia":{"a":disco()},"paginas":[{"objs":[{"tipo":"imagem","src":"m:a","w":50,"h":40,"corte":[0.25,0,0.25,0]},{"tipo":"imagem","src":"m:a","w":50,"h":40}]}]}); let q = sem_cortes(&mut d, 600.).unwrap(); let o = &d["paginas"][0]["objs"]; assert_eq!(q, 1); assert!(o[0]["corte"].is_null() && o[0]["src"] == "m:_c1" && o[1]["src"] == "m:a"); let (w, _) = medida_img(d["midia"]["_c1"].as_str().unwrap()).unwrap(); let (w0, _) = medida_img(d["midia"]["a"].as_str().unwrap()).unwrap(); assert!((w - w0 / 2.).abs() <= 1., "{w} {w0}") }
    #[test] fn compacta_reduz_e_tira_o_corte() { let r = compacta(&disco(), &json!({"w":50,"h":40,"ppp":96,"corte":[0.25, 0., 0.25, 0.]})).unwrap(); assert_eq!((n(&r, "w"), r["corte"].is_null()), (Some(67.), true), "{} {}", r["w"], r["h"]); }
}
