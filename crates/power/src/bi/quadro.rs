//! Moldura do visual na exportação: fundo, borda, sombra, brilho, título, subtítulo e divisória.
//! A tela faz o mesmo em CSS (`ui/bi/formatar.js`), com as mesmas opções.
use super::grafico::{Out, Tema, cor_ok, corta, larg};
use crate::txt;
use serde_json::Value;

pub struct Quadro { pub svg: String, pub x: f64, pub y: f64, pub w: f64, pub h: f64 }
fn op(f: &Value, k: &str, d: f64) -> f64 { 1.0 - f[k].as_f64().unwrap_or(d).clamp(0.0, 100.0) / 100.0 }
/// Quebra em até `max` linhas; a última leva reticências.
pub fn quebra(s: &str, px: f64, w: f64, max: usize) -> Vec<String> {
    let mut o: Vec<String> = vec![]; let mut l = String::new(); let ps: Vec<&str> = s.split_whitespace().collect();
    for (i, p) in ps.iter().enumerate() { let t = if l.is_empty() { p.to_string() } else { format!("{l} {p}") }; if larg(&t, px) <= w || l.is_empty() { l = t; continue } if o.len() + 1 >= max { l = format!("{l} {}", ps[i..].join(" ")); break } o.push(std::mem::replace(&mut l, p.to_string())) }
    if !l.is_empty() { o.push(corta(&l, px, w)) } o
}
/// Atributo de fonte, só com nomes simples.
pub fn familia(s: &str) -> String { if !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == ' ' || c == '-') { format!(r#"font-family="{s}""#) } else { String::new() } }
pub fn quadro(v: &Value, titulo: &str, solto: bool, w: f64, h: f64, t: &Tema) -> Quadro {
    let f = &v["formato"]; let mut o = Out { s: String::new() }; let n = |k: &str, d: f64, a: f64, b: f64| f[k].as_f64().unwrap_or(d).clamp(a, b); let c = |k: &str, d: &str| cor_ok(txt(f, k)).unwrap_or(d).to_owned();
    let raio = n("borda_raio", if solto { 0.0 } else { 6.0 }, 0.0, 200.0).min(w / 2.0).min(h / 2.0); let id: String = txt(v, "id").chars().filter(char::is_ascii_alphanumeric).collect();
    let mut efeito = |nome: &str, cor: String, transp: f64, desf: f64, dx: f64, dy: f64, dentro: bool, cresce: f64| {
        if dentro { o.s += &format!(r#"<clipPath id="{nome}c{id}"><rect width="{w}" height="{h}" rx="{raio}"/></clipPath><filter id="{nome}{id}" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="{}"/></filter><g clip-path="url(#{nome}c{id})"><rect class="{nome}" x="{}" y="{}" width="{w}" height="{h}" rx="{raio}" fill="none" stroke="{cor}" stroke-opacity="{transp}" stroke-width="{}" filter="url(#{nome}{id})"/></g>"#, desf / 2.0, dx, dy, desf.max(2.0) + cresce) }
        else { o.s += &format!(r#"<filter id="{nome}{id}" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="{}"/></filter><rect class="{nome}" x="{}" y="{}" width="{}" height="{}" rx="{raio}" fill="{cor}" fill-opacity="{transp}" filter="url(#{nome}{id})"/>"#, desf / 2.0, dx - cresce, dy - cresce, w + 2.0 * cresce, h + 2.0 * cresce) }
    };
    let (d, a) = (n("sombra_distancia", 4.0, 0.0, 100.0), n("sombra_angulo", 45.0, 0.0, 360.0).to_radians()); let dentro = f["sombra_dentro"] == true;
    let sombra = |e: &mut dyn FnMut(&str, String, f64, f64, f64, f64, bool, f64)| if f["sombra"] == true { e("sombra", c("sombra_cor", "#000000"), op(f, "sombra_transp", 70.0), n("sombra_desfoque", 10.0, 0.0, 100.0), d * a.cos(), d * a.sin(), dentro, n("sombra_tamanho", 0.0, 0.0, 50.0)) };
    if !dentro { sombra(&mut efeito) } if f["brilho"] == true { efeito("brilho", c("brilho_cor", &t.cores[0]), op(f, "brilho_transp", 40.0), n("brilho_desfoque", 12.0, 0.0, 100.0), 0.0, 0.0, false, n("brilho_tamanho", 2.0, 0.0, 50.0)) }
    let fundo = cor_ok(txt(f, "fundo")).map(str::to_owned).or((!solto).then(|| t.fundo.clone())); let bl = n("borda_largura", 1.0, 0.0, 40.0); let borda = match f["borda"].as_bool() { Some(true) => Some(c("borda_cor", &t.sub)), Some(false) => None, None => (!solto).then(|| t.grade.clone()) };
    let k = if borda.is_some() { bl / 2.0 } else { 0.0 }; let mut meio = Out { s: String::new() };
    if fundo.is_some() || borda.is_some() { meio.r(k, k, w - 2.0 * k, h - 2.0 * k, fundo.as_deref().unwrap_or("none"), &format!(r#"class="quadro" rx="{raio}" fill-opacity="{}" {}"#, op(f, "fundo_transp", 0.0), borda.map(|b| format!(r#"stroke="{b}" stroke-width="{bl}""#)).unwrap_or_default())) }
    o.s += &meio.s; if dentro { let mut x = Out { s: String::new() }; let mut e2 = |nome: &str, cor: String, transp: f64, desf: f64, dx: f64, dy: f64, _: bool, cresce: f64| x.s += &format!(r#"<clipPath id="{nome}c{id}"><rect width="{w}" height="{h}" rx="{raio}"/></clipPath><filter id="{nome}{id}" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="{}"/></filter><g clip-path="url(#{nome}c{id})"><rect class="{nome}" x="{dx}" y="{dy}" width="{w}" height="{h}" rx="{raio}" fill="none" stroke="{cor}" stroke-opacity="{transp}" stroke-width="{}" filter="url(#{nome}{id})"/></g>"#, desf / 2.0, desf.max(2.0) + cresce); sombra(&mut e2); o.s += &x.s }
    // ---- espaço interno, título, subtítulo e divisória
    let b = if solto { 0.0 } else { 8.0 }; let (pe, pd, pc, pb) = (n("margem_e", b, 0.0, 200.0), n("margem_d", b, 0.0, 200.0), n("margem_c", b, 0.0, 200.0), n("margem_b", b, 0.0, 200.0)); let mut y = pc; let iw = (w - pe - pd).max(10.0); let vao = n("titulo_espaco", 4.0, 0.0, 60.0);
    let mut linha = |o: &mut Out, s: &str, p: &str, px0: f64, cor: &str, peso: &str| { let px = n(&format!("{p}_tamanho"), px0, 6.0, 72.0); let cor = c(&format!("{p}_cor"), cor); let ls = if f[&format!("{p}_quebra")] == true { quebra(s, px, iw - 4.0, 4) } else { vec![corta(s, px, iw - 4.0)] }; let (x, an) = match txt(f, &format!("{p}_alinhar")) { "centro" => (pe + iw / 2.0, "middle"), "direita" => (pe + iw - 2.0, "end"), _ => (pe + 2.0, "start") };
        if let Some(b) = cor_ok(txt(f, &format!("{p}_fundo"))) { o.r(pe, y, iw, ls.len() as f64 * px * 1.35, b, "") } let fonte = txt(f, &format!("{p}_fonte")); let ff = familia(fonte); let it = if f[&format!("{p}_italico")] == true { r#"font-style="italic""# } else { "" };
        for l in ls { o.t(x, y + px * 1.02, &l, px, &cor, an, &format!(r#"class="{p}" font-weight="{peso}" {ff} {it}"#)); y += px * 1.35 } y += vao };
    let tem = !solto && f["titulo"] != false && !titulo.is_empty(); if tem { linha(&mut o, titulo, "titulo", 14.0, &t.texto, if f["titulo_negrito"] == false { "400" } else { "600" }) }
    let sub = txt(f, "subtitulo"); if !solto && !sub.is_empty() { linha(&mut o, sub, "subtitulo", 12.0, &t.sub, if f["subtitulo_negrito"] == true { "600" } else { "400" }) }
    if !solto && f["divisoria"] == true && (tem || !sub.is_empty()) { let l = n("divisoria_largura", 1.0, 0.5, 20.0); let (x1, x2) = if f["divisoria_margem"] == false { (0.0, w) } else { (pe, pe + iw) }; let tr = match txt(f, "divisoria_estilo") { "tracejada" => r#"stroke-dasharray="6 4""#, "pontilhada" => r#"stroke-dasharray="2 3""#, _ => "" }; o.s += &format!(r#"<line class="divisoria" x1="{x1}" x2="{x2}" y1="{0}" y2="{0}" stroke="{1}" stroke-width="{l}" {tr}/>"#, y + l / 2.0, c("divisoria_cor", &t.grade)); y += l + vao }
    Quadro { svg: o.s, x: pe, y, w: iw, h: (h - y - pb).max(10.0) }
}
#[cfg(test)]
mod t {
    use super::*;
    use serde_json::json;
    #[test]
    fn moldura() {
        let t = Tema::de(&json!({})); let q = |f: Value| quadro(&json!({"id": "v1", "formato": f}), "Vendas por região do Brasil inteiro", false, 200.0, 150.0, &t);
        let a = q(json!({})); assert!(a.svg.contains(r#"class="titulo""#) && a.x == 8.0 && a.w == 184.0 && !a.svg.contains("sombra")); let b = q(json!({"titulo": false})); assert!(b.y == 8.0 && b.h == 134.0);
        let c = q(json!({"margem_e": 20, "margem_b": 30, "titulo_quebra": true, "titulo_tamanho": 18, "titulo_cor": "#ff0000", "titulo_alinhar": "centro", "subtitulo": "2025", "divisoria": true, "divisoria_margem": false, "divisoria_estilo": "tracejada"})); assert_eq!(c.x, 20.0); assert!(c.svg.matches(r#"class="titulo""#).count() >= 2 && c.svg.contains(r##"font-size="18" fill="#ff0000" text-anchor="middle""##) && c.svg.contains(">2025<") && c.svg.contains(r#"class="divisoria" x1="0" x2="200""#) && c.y > a.y, "{}", c.svg);
        let d = q(json!({"borda": true, "borda_cor": "#00ff00", "borda_largura": 4, "borda_raio": 20, "fundo": "#112233", "fundo_transp": 25, "sombra": true, "sombra_dentro": true, "brilho": true})); assert!(d.svg.contains(r##"fill="#112233" class="quadro" rx="20" fill-opacity="0.75" stroke="#00ff00" stroke-width="4""##) && d.svg.contains(r#"class="sombra""#) && d.svg.contains("clip-path") && d.svg.contains(r#"class="brilho""#), "{}", d.svg);
        assert!(!q(json!({"borda": false, "fundo_transp": 100})).svg.contains("stroke=")); assert_eq!(quebra("a bb ccc", 10.0, 15.0, 2).len(), 2);
    }
}
