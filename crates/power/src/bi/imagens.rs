//! Imagens dos visuais: de arquivo, SVG, campo ou endereço da web (só com o endereço liberado), com encaixe e efeitos.
use super::{passos, imagem_ok};
use crate::{rede, txt};
use anyhow::{anyhow, bail, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Value};
use so_core::Ctx;
use std::{collections::HashMap, sync::{Mutex, OnceLock}};

fn cache() -> &'static Mutex<HashMap<String, String>> { static C: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new(); C.get_or_init(Default::default) }
thread_local! { static PASTA: std::cell::RefCell<std::path::PathBuf> = const { std::cell::RefCell::new(std::path::PathBuf::new()) }; }
/// Pasta do app, onde ficam as imagens já baixadas; a exportação e o MCP rodam em outro processo e leem dali.
pub fn pasta(d: &std::path::Path) { PASTA.with(|p| if *p.borrow() != d { *p.borrow_mut() = d.to_owned() }) }
pub fn dir() -> std::path::PathBuf { PASTA.with(|p| p.borrow().clone()) }
fn arquivo(u: &str) -> Option<std::path::PathBuf> { let d = PASTA.with(|p| p.borrow().clone()); if d.as_os_str().is_empty() { return None } let h = u.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)); Some(d.join("imagens_web").join(format!("{h:016x}.txt"))) }
fn le(p: &std::path::Path, u: &str) -> Option<String> { let s = std::fs::read_to_string(p).ok()?; let (a, d) = s.split_once('\n')?; (a == u && d.starts_with("data:image/") && !d.contains(['"', '<', '>'])).then(|| d.to_owned()) }
/// Faz as cópias guardadas vencerem: na próxima vez que aparecerem na tela, são baixadas de novo.
pub fn renova(c: &Ctx) -> Result<()> { cache().lock().unwrap_or_else(|e| e.into_inner()).clear(); let d = c.dir.join("imagens_web"); if d.is_dir() { so_core::save(&d.join("vencidas"), b"")? } Ok(()) }
fn guardada(u: &str) -> Option<String> {
    if let Some(d) = cache().lock().unwrap_or_else(|e| e.into_inner()).get(u) { return Some(d.clone()) } let p = arquivo(u)?; let quando = |p: &std::path::Path| std::fs::metadata(p).and_then(|m| m.modified()).ok(); if quando(&p.with_file_name("vencidas")) > quando(&p) { return None } let d = le(&p, u)?;
    cache().lock().unwrap_or_else(|e| e.into_inner()).insert(u.into(), d.clone()); Some(d)
}
pub fn da_web(s: &str) -> bool { let l = s.trim().to_lowercase(); l.starts_with("http://") || l.starts_with("https://") }
fn sem_pct(s: &str) -> Vec<u8> { let b = s.as_bytes(); let mut o = vec![]; let mut i = 0; while i < b.len() { if b[i] == b'%' { if let Some(x) = s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) { o.push(x); i += 3; continue } } o.push(b[i]); i += 1 } o }
/// Um SVG só com `viewBox` não tem tamanho próprio, e "preencher" não funcionaria: usa as medidas do `viewBox`.
fn com_medida(b: &[u8]) -> Vec<u8> {
    let Ok(s) = std::str::from_utf8(b) else { return b.to_vec() }; let Some(i) = s.find("<svg") else { return b.to_vec() }; let Some(f) = s[i..].find('>') else { return b.to_vec() }; let tag = &s[i..i + f]; if tag.contains(" width=") || tag.contains(" height=") { return b.to_vec() }
    let Some(v) = tag.split_once("viewBox=").and_then(|x| { let q = x.1.chars().next().filter(|c| *c == '"' || *c == '\'')?; x.1[1..].split(q).next() }) else { return b.to_vec() }; let n: Vec<f64> = v.split([' ', ',']).filter_map(|x| x.parse().ok()).collect(); if n.len() != 4 || n[2] <= 0.0 || n[3] <= 0.0 { return b.to_vec() } format!("{} width=\"{}\" height=\"{}\"{}", &s[..i + 4], n[2], n[3], &s[i + 4..]).into_bytes()
}
/// Devolve uma imagem embutida segura para pôr num atributo, ou None.
pub fn embutida(s: &str) -> Option<String> {
    let s = s.trim(); if imagem_ok(s) { return Some(s.into()) } let svg = |b: &[u8]| Some(format!("data:image/svg+xml;base64,{}", B64.encode(com_medida(b))));
    if s.starts_with("<svg") { return svg(s.as_bytes()) }
    if let Some(r) = s.strip_prefix("data:image/svg+xml") { let (m, d) = r.split_once(',')?; if m.ends_with(";base64") { return svg(&B64.decode(d.trim()).ok()?) } return svg(&if d.contains('<') { d.as_bytes().to_vec() } else { sem_pct(d) }) }
    if da_web(s) { return guardada(s) } None
}
/// Imagem de uma célula marcada como imagem: embutida, ou o endereço para a tela buscar.
pub fn de_texto(t: &str) -> Option<String> { embutida(t).or_else(|| da_web(t).then(|| t.trim().to_owned())) }
/// Largura e altura gravadas no arquivo da imagem.
pub fn medidas(s: &str) -> Option<(f64, f64)> {
    let b = B64.decode(s.split_once(";base64,")?.1).ok()?; let be = |i: usize| b.get(i..i + 2).map(|x| (x[0] as f64) * 256.0 + x[1] as f64); let le = |i: usize| b.get(i..i + 2).map(|x| x[0] as f64 + x[1] as f64 * 256.0);
    if b.starts_with(b"\x89PNG") { return Some((be(16)? * 65536.0 + be(18)?, be(20)? * 65536.0 + be(22)?)) } if b.starts_with(b"GIF8") { return Some((le(6)?, le(8)?)) }
    if b.starts_with(b"RIFF") { return match b.get(12..16)? { b"VP8X" => { let t = |i: usize| Some(b[i] as f64 + *b.get(i + 1)? as f64 * 256.0 + *b.get(i + 2)? as f64 * 65536.0 + 1.0); Some((t(24)?, t(27)?)) } b"VP8 " => Some((le(26)? % 16384.0, le(28)? % 16384.0)), b"VP8L" => { let n = u32::from_le_bytes(b.get(21..25)?.try_into().ok()?); Some(((n & 0x3fff) as f64 + 1.0, (n >> 14 & 0x3fff) as f64 + 1.0)) } _ => None } }
    if b.starts_with(&[0xff, 0xd8]) { let mut i = 2; while i + 9 < b.len() { if b[i] != 0xff { i += 1; continue } let m = b[i + 1]; if (0xc0..=0xcf).contains(&m) && ![0xc4, 0xc8, 0xcc].contains(&m) { return Some((be(i + 7)?, be(i + 5)?)) } if m == 0xff || (0xd0..=0xd9).contains(&m) { i += if m == 0xff { 1 } else { 2 }; continue } i += 2 + be(i + 2)? as usize } } None
}
/// O navegador desenha o SVG do tamanho da caixa e obedece ao encaixe de dentro dele; então o modo vai também na raiz do arquivo.
fn encaixa(u: &str, p: &str) -> String {
    let Some(b) = u.strip_prefix("data:image/svg+xml;base64,").and_then(|b| B64.decode(b).ok()) else { return u.into() }; let Ok(s) = String::from_utf8(b) else { return u.into() }; let Some(i) = s.find("<svg") else { return u.into() }; let Some(f) = s[i..].find('>') else { return u.into() }; if s[i..i + f].contains("preserveAspectRatio") { return u.into() }
    format!("data:image/svg+xml;base64,{}", B64.encode(format!("{} preserveAspectRatio=\"{p}\"{}", &s[..i + 4], &s[i + 4..])))
}
pub struct Caixa { pub x: f64, pub y: f64, pub w: f64, pub h: f64 }
/// Desenha a imagem na caixa. Modos: ajustar (padrão), preencher, centralizar, esticar. Endereço ainda não baixado sai com `data-url`.
pub fn desenha(s: &str, c: Caixa, modo: &str, extra: &str) -> String {
    let em = embutida(s).map(|u| match modo { "esticar" => encaixa(&u, "none"), "preencher" => encaixa(&u, "xMidYMid slice"), _ => u }); let href = match &em { Some(u) => format!(r#"href="{u}""#), None if da_web(s) => format!(r#"data-url="{}""#, super::grafico::esc(s.trim())), _ => return String::new() }; let Caixa { x, y, w, h } = c;
    if modo == "centralizar" { if let Some((a, b)) = em.as_deref().and_then(medidas) { return format!(r#"<svg x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}"><image x="{:.1}" y="{:.1}" width="{a}" height="{b}" {extra} {href}/></svg>"#, (w - a) / 2.0, (h - b) / 2.0) } }
    let p = match modo { "esticar" => "none", "preencher" => "xMidYMid slice", _ => "xMidYMid meet" }; format!(r#"<svg x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}"><image width="{w:.1}" height="{h:.1}" preserveAspectRatio="{p}" {extra} {href}/></svg>"#)
}
/// Filtro com exposição, contraste, saturação (−100 a 100) e desfoque; devolve (definição, atributo).
pub fn efeitos(f: &Value, pre: &str, id: &str) -> (String, String) {
    let n = |k: &str| f[format!("{pre}{k}")].as_f64().unwrap_or(0.0).clamp(-100.0, 100.0) / 100.0; let (e, c, s, d) = (n("exposicao"), n("contraste"), n("saturacao"), f[format!("{pre}desfoque")].as_f64().unwrap_or(0.0).clamp(0.0, 100.0)); let t = 1.0 - f[format!("{pre}transp")].as_f64().unwrap_or(0.0).clamp(0.0, 100.0) / 100.0;
    let op = if t < 1.0 { format!(r#" opacity="{t}""#) } else { String::new() }; if e == 0.0 && c == 0.0 && s == 0.0 && d == 0.0 { return (String::new(), op) } let id: String = id.chars().filter(char::is_ascii_alphanumeric).collect(); let k = 2f64.powf(e * 2.0); let q = if c >= 0.0 { 1.0 + c * 3.0 } else { 1.0 + c }; let fun = |x: &str| format!(r#"<feFunc{x} type="linear" slope="{:.3}" intercept="{:.3}"/>"#, k * q, 0.5 - 0.5 * q);
    let mut o = format!(r#"<filter id="fx{id}" color-interpolation-filters="sRGB"><feComponentTransfer>{}{}{}</feComponentTransfer>"#, fun("R"), fun("G"), fun("B")); if s != 0.0 { o += &format!(r#"<feColorMatrix type="saturate" values="{:.3}"/>"#, if s > 0.0 { 1.0 + s * 2.0 } else { 1.0 + s }) } if d > 0.0 { o += &format!(r#"<feGaussianBlur stdDeviation="{}"/>"#, d / 5.0) } (o + "</filter>", format!(r#"{op} filter="url(#fx{id})""#))
}
/// Visual de imagem com os estados padrão, ao passar o mouse e pressionado.
pub fn visual(v: &Value, w: f64, h: f64) -> String {
    let f = &v["formato"]; let id = txt(v, "id"); let base = if txt(f, "imagem").is_empty() { txt(v, "imagem") } else { txt(f, "imagem") }; let modo = txt(f, "ajuste"); let mut o = String::new(); let es = &v["estados"]; let tem = |k: &str| !txt(&es[k], "imagem").is_empty() || es[k].as_object().is_some_and(|x| !x.is_empty());
    for (k, cl) in [("", "ei"), ("mouse", "ei eh"), ("clique", "ei ea")] { if !k.is_empty() && !tem(k) { continue } let e = if k.is_empty() { f } else { &es[k] }; let img = Some(txt(e, "imagem")).filter(|x| !x.is_empty() && !k.is_empty()).unwrap_or(base); let (def, at) = efeitos(e, "img_", &format!("{id}{k}")); o += &format!(r#"{def}<g class="{cl}"{}>{}</g>"#, if k.is_empty() { "" } else { r#" display="none""# }, desenha(img, Caixa { x: 0.0, y: 0.0, w, h }, if k.is_empty() || txt(e, "ajuste").is_empty() { modo } else { txt(e, "ajuste") }, &at)) } o
}
/// Baixa um arquivo se o endereço estiver liberado; senão devolve o caminho a liberar.
pub fn baixa(dir: &std::path::Path, u: &str, segundos: u64) -> Result<std::result::Result<Vec<u8>, String>> {
    if !da_web(u) || u.contains(char::is_whitespace) { bail!("o endereço precisa começar com http:// ou https:// e não ter espaços") } let falta = std::cell::RefCell::new(None); let r = rede::pede(rede::Pedido { metodo: "GET", url: u.into(), cab: vec![("User-Agent".into(), AGENTE.into()), ("Accept".into(), "*/*".into())], corpo: vec![], segundos }, &|o| { let k = format!("web:{o}"); if passos::acessos(dir).contains(&k) { Ok(()) } else { *falta.borrow_mut() = Some(k); Err(format!("libere {o}")) } });
    if let Some(k) = falta.into_inner() { return Ok(Err(k)) } let r = r.map_err(|e| anyhow!(e))?; if r.status != 200 { bail!("o endereço respondeu {}", r.status) } Ok(Ok(r.corpo))
}
/// Os servidores de blocos de mapa pedem que o programa diga quem é.
const AGENTE: &str = "SuperOffice/1.0";
/// Baixa uma imagem da web, se o endereço estiver liberado, e guarda na pasta do app. `de_novo` ignora a cópia.
pub fn imagem_web(c: &Ctx, a: &Value) -> Result<Value> {
    pasta(&c.dir); let u = txt(a, "url").trim().to_owned(); if !da_web(&u) { bail!("o endereço precisa começar com http:// ou https://") } if u.contains(char::is_whitespace) { bail!("o endereço não pode ter espaços") } if let Some(d) = embutida(&u).filter(|_| a["de_novo"] != true) { return Ok(json!({"imagem": d})) } let falta = std::cell::RefCell::new(None);
    let r = rede::pede(rede::Pedido { metodo: "GET", url: u.clone(), cab: vec![("User-Agent".into(), AGENTE.into()), ("Accept".into(), "image/*".into())], corpo: vec![], segundos: 20 }, &|o| { let k = format!("web:{o}"); if passos::acessos(&c.dir).contains(&k) { Ok(()) } else { *falta.borrow_mut() = Some(k.clone()); Err(format!("libere {o} para mostrar as imagens")) } });
    if let Some(k) = falta.into_inner() { return Ok(json!({"caminho": k})) } let r = match r { Ok(r) => r, Err(e) => return match arquivo(&u).and_then(|p| le(&p, &u)) { Some(d) => Ok(json!({"imagem": d, "aviso": e})), None => Err(anyhow!(e)) } }; if r.status != 200 { bail!("o endereço respondeu {}", r.status) } if r.corpo.len() > 5_000_000 { bail!("a imagem passa de 5 MB") }
    let t = if r.corpo.starts_with(b"\x89PNG") { "png" } else if r.corpo.starts_with(&[0xff, 0xd8]) { "jpeg" } else if r.corpo.starts_with(b"GIF8") { "gif" } else if r.corpo.starts_with(b"RIFF") && r.corpo.get(8..12) == Some(b"WEBP") { "webp" } else if String::from_utf8_lossy(&r.corpo[..r.corpo.len().min(1000)]).contains("<svg") { "svg+xml" } else { bail!("o endereço não devolveu uma imagem") }; let d = format!("data:image/{t};base64,{}", B64.encode(&r.corpo));
    if let Some(p) = arquivo(&u) { so_core::save(&p, format!("{u}\n{d}").as_bytes())? } let mut k = cache().lock().unwrap_or_else(|e| e.into_inner()); if k.len() > 300 { k.clear() } k.insert(u, d.clone()); Ok(json!({"imagem": d}))
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn copia_em_disco() {
        let d = std::env::temp_dir().join(super::super::novo_id("so-img-")); let c = Ctx { dir: d.clone(), headless: true }; pasta(&d); let u = format!("https://e.com/{}.png", super::super::novo_id("a")); let x = "data:image/png;base64,AA=="; assert!(guardada(&u).is_none());
        so_core::save(&arquivo(&u).unwrap(), format!("{u}\n{x}").as_bytes()).unwrap(); assert_eq!(guardada(&u).as_deref(), Some(x)); std::thread::sleep(std::time::Duration::from_millis(30)); renova(&c).unwrap(); assert!(guardada(&u).is_none());
        assert_eq!(imagem_web(&c, &json!({"url": u})).unwrap()["caminho"], "web:https://e.com");
    }
    #[test]
    fn imagens() {
        let png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=="; assert_eq!(medidas(png), Some((1.0, 1.0)));
        for s in ["<svg xmlns='x'/>", "data:image/svg+xml;utf8,<svg xmlns='x'/>", "data:image/svg+xml,%3Csvg%20xmlns='x'/%3E"] { assert_eq!(embutida(s).unwrap(), format!("data:image/svg+xml;base64,{}", B64.encode("<svg xmlns='x'/>"))) }
        assert_eq!(com_medida(b"<svg viewBox='0 0 8 4'></svg>"), b"<svg width=\"8\" height=\"4\" viewBox='0 0 8 4'></svg>");
        let dentro = |m: &str| { let d = desenha("<svg viewBox='0 0 8 8'/>", Caixa { x: 0.0, y: 0.0, w: 90.0, h: 9.0 }, m, ""); let b = d.split("base64,").nth(1).unwrap().split('"').next().unwrap(); String::from_utf8(B64.decode(b).unwrap()).unwrap() }; assert!(dentro("preencher").contains("slice") && dentro("esticar").contains("\"none\"") && !dentro("").contains("preserve"));
        assert!(embutida("https://exemplo.com/a.png").is_none() && embutida("javascript:x").is_none() && embutida("data:image/png;base64,\"x").is_none());
        let d = desenha("https://e.com/a\".png", Caixa { x: 0.0, y: 0.0, w: 9.0, h: 9.0 }, "", ""); assert!(d.contains("data-url") && !d.contains("a\".png"));
        assert!(efeitos(&json!({"img_exposicao": 50, "img_desfoque": 10, "img_transp": 20}), "img_", "v1").0.contains("feGaussianBlur") && efeitos(&json!({}), "img_", "v").0.is_empty());
    }
}
