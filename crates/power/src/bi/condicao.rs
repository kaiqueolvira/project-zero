//! Formato por medida ("fx"): cada opção pode receber o valor de um campo no contexto do visual.
use super::{consulta::{self, lista}, dax::{Cx, Ev}, grafico::{mistura, Tema}, tabela::V};
use crate::txt;
use anyhow::Result;
use serde_json::{Value, json};
use std::{borrow::Cow, rc::Rc};

const NOMES: &[(&str, &str)] = &[("preto", "#000000"), ("black", "#000000"), ("branco", "#ffffff"), ("white", "#ffffff"), ("vermelho", "#ff0000"), ("red", "#ff0000"), ("verde", "#008000"), ("green", "#008000"), ("azul", "#0000ff"), ("blue", "#0000ff"), ("amarelo", "#ffff00"), ("yellow", "#ffff00"), ("laranja", "#ffa500"), ("orange", "#ffa500"), ("roxo", "#800080"), ("purple", "#800080"), ("cinza", "#808080"), ("gray", "#808080"), ("grey", "#808080"), ("rosa", "#ffc0cb"), ("pink", "#ffc0cb"), ("marrom", "#a52a2a"), ("brown", "#a52a2a"), ("ciano", "#00ffff"), ("cyan", "#00ffff"), ("dourado", "#ffd700"), ("gold", "#ffd700"), ("limegreen", "#32cd32"), ("lime", "#00ff00"), ("navy", "#000080"), ("teal", "#008080"), ("magenta", "#ff00ff"), ("silver", "#c0c0c0"), ("maroon", "#800000"), ("olive", "#808000"), ("tomato", "#ff6347"), ("coral", "#ff7f50"), ("skyblue", "#87ceeb"), ("darkgreen", "#006400"), ("darkred", "#8b0000"), ("darkblue", "#00008b"), ("lightgray", "#d3d3d3"), ("lightgreen", "#90ee90"), ("lightblue", "#add8e6")];
fn hex(r: f64, g: f64, b: f64) -> String { let c = |x: f64| x.round().clamp(0.0, 255.0) as u8; format!("#{:02x}{:02x}{:02x}", c(r), c(g), c(b)) }
/// Cor escrita como hexadecimal, rgb(), hsl(), nome ou nome do tema ("tema 1", "texto", "fundo").
pub fn cor_de(s: &str, t: &Tema) -> Option<String> {
    let s = s.trim().to_lowercase();
    if s.starts_with('#') { let h = &s[1..]; if !h.bytes().all(|b| b.is_ascii_hexdigit()) { return None } return match h.len() { 3 | 4 => Some(format!("#{}", h.chars().take(3).flat_map(|c| [c, c]).collect::<String>())), 6 | 8 => Some(format!("#{}", &h[..6])), _ => None } }
    if let Some((f, r)) = s.split_once('(') {
        let n: Vec<f64> = r.trim_end_matches(')').split([',', '/', ' ']).filter(|x| !x.is_empty()).filter_map(|x| if let Some(p) = x.strip_suffix('%') { p.parse::<f64>().ok().map(|p| p / 100.0 * if f.starts_with("rgb") { 255.0 } else { 1.0 }) } else { x.trim_end_matches("deg").parse().ok() }).collect(); if n.len() < 3 || n.iter().any(|x| !x.is_finite()) { return None }
        if f.starts_with("rgb") { return Some(hex(n[0], n[1], n[2])) }
        if f.starts_with("hsl") { let (h, s, l) = (n[0].rem_euclid(360.0), n[1].clamp(0.0, 1.0), n[2].clamp(0.0, 1.0)); let a = s * l.min(1.0 - l); let g = |k: f64| { let k = (k + h / 30.0) % 12.0; (l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)) * 255.0 }; return Some(hex(g(0.0), g(8.0), g(4.0))) }
        return None;
    }
    match &*s { "texto" | "foreground" => return Some(t.texto.clone()), "fundo" | "background" => return Some(t.fundo.clone()), "sub" => return Some(t.sub.clone()), "good" | "bom" | "maximum" => return Some(t.sent[0].clone().unwrap_or_else(|| "#0aac23".into())), "bad" | "ruim" | "minimum" => return Some(t.sent[1].clone().unwrap_or_else(|| "#dc3c3d".into())), "neutral" | "neutro" | "center" => return Some(t.sent[2].clone().unwrap_or_else(|| "#d9b300".into())), _ => {} }
    if let Some(i) = s.strip_prefix("tema").or(s.strip_prefix("theme")).or(s.strip_prefix("cor")).and_then(|x| x.trim_matches([' ', '-', '_']).parse::<usize>().ok()) { return (i > 0).then(|| t.cores[(i - 1) % t.cores.len()].clone()) }
    NOMES.iter().find(|x| x.0 == s).map(|x| x.1.into())
}
/// Faixa da regra em que o número cai. Percentual conta do menor ao maior valor do conjunto.
pub fn faixa<'a>(r: &'a Value, x: f64, lo: f64, hi: f64) -> Option<&'a Value> {
    lista(r, "faixas").iter().find(|f| { let g = |k: &str| f[k].as_f64().map(|v| if f["pct"] == true { lo + (hi - lo) * v / 100.0 } else { v }); g("de").is_none_or(|d| if f["de_fora"] == true { x > d } else { x >= d }) && g("ate").is_none_or(|a| if f["ate_dentro"] == true { x <= a } else { x < a }) })
}
/// Uma cor por valor. Tipos: "gradiente" (mínimo, centro e máximo), "regras" (faixas) e "campo" (o próprio valor é a cor).
pub fn cores(r: &Value, v: &[V], t: Option<&Tema>) -> Vec<Option<String>> {
    let pad = Tema::de(&json!({})); let t = t.unwrap_or(&pad); let n: Vec<f64> = v.iter().filter_map(V::num).collect(); let (lo, hi) = n.iter().fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(*x), b.max(*x))); let c = |k: &Value, d: &str| cor_de(txt(k, "cor"), t).unwrap_or(d.into()); let vazio = txt(r, "vazio");
    v.iter().map(|x| {
        let x = if matches!(x, V::Null) { match vazio { "zero" => 0.0, "" if txt(r, "tipo") != "regras" && t.div[3].is_some() => return t.div[3].clone(), "" | "nada" => return None, k => return cor_de(k, t) } } else if txt(r, "tipo") == "campo" { return cor_de(&x.txt(), t) } else { x.num()? };
        match txt(r, "tipo") { "regras" => faixa(r, x, lo, hi).and_then(|f| cor_de(txt(f, "cor"), t)), "campo" => None, _ => { let (mi, ma) = (r["min"]["valor"].as_f64().unwrap_or(lo), r["max"]["valor"].as_f64().unwrap_or(hi)); let (ca, cb) = (c(&r["min"], t.div[0].as_deref().unwrap_or("#ffffff")), c(&r["max"], t.div[2].as_deref().unwrap_or(&t.cores[0]))); if r["centro"].is_object() { let me = r["centro"]["valor"].as_f64().unwrap_or((mi + ma) / 2.0); let cc = c(&r["centro"], t.div[1].as_deref().unwrap_or("#d9b300")); Some(if x <= me { mistura(&ca, &cc, (x - mi) / (me - mi).max(1e-12)) } else { mistura(&cc, &cb, (x - me) / (ma - me).max(1e-12)) }) } else { Some(mistura(&ca, &cb, if ma > mi { (x - mi) / (ma - mi) } else { 1.0 })) } } }
    }).collect()
}
pub fn e_cor(k: &str) -> bool { k == "cor" || k == "fundo" || k.ends_with("_cor") || k.ends_with("_fundo") || k == "cor_texto" }
/// Troca `formato.fx` pelos valores calculados. Erro num campo não derruba o visual: a opção fica no padrão e vai para `fx_erros`.
pub fn com_fx<'a>(ev: &Ev, v: &'a Value, fora: &[&[Value]], t: &Tema) -> Result<Cow<'a, Value>> {
    let vz = serde_json::Map::new(); let fx = v["formato"]["fx"].as_object().unwrap_or(&vz); let com_ref = lista(&v["formato"], "referencias").iter().any(|r| r["campo"].is_object()); if fx.is_empty() && !com_ref { return Ok(Cow::Borrowed(v)) }
    let mut fs = fora.to_vec(); fs.push(lista(v, "filtros")); let cx = Rc::new(consulta::contexto(ev, &Cx::default(), &fs)?.0); let mut n = v.clone(); let (mut er, mut feito) = (vec![], json!({}));
    for (k, campo) in fx {
        match consulta::valor(ev.m, campo).and_then(|q| ev.calc(&q.q, &cx)) {
            Ok(V::Null) => {} Ok(V::Err(e)) => er.push(json!({"opcao": k, "erro": &*e})),
            Ok(x) => { let y = if e_cor(k) { match cor_de(&x.txt(), t) { Some(c) => json!(c), None => { er.push(json!({"opcao": k, "erro": format!("'{}' não é uma cor", x.txt())})); continue } } } else { x.js() }; if k == "titulo_texto" { n["titulo"] = json!(x.txt()) } else { n["formato"][k] = y.clone() } feito[k] = y }
            Err(e) => er.push(json!({"opcao": k, "erro": e.to_string()})),
        }
    }
    if com_ref { for (i, r) in lista(&v["formato"], "referencias").iter().enumerate() { if r["campo"].is_object() { match consulta::valor(ev.m, &r["campo"]).and_then(|q| ev.calc(&q.q, &cx)) { Ok(V::Err(e)) => er.push(json!({"opcao": "referencia", "erro": &*e})), Ok(x) => n["formato"]["referencias"][i]["valor"] = x.num().map_or_else(|| x.js(), |k| json!(k)), Err(e) => er.push(json!({"opcao": "referencia", "erro": e.to_string()})) } } } }
    if let Some(f) = n["formato"].as_object_mut() { f.remove("fx"); } n["_fx"] = feito; n["_fx_erros"] = json!(er); Ok(Cow::Owned(n))
}
#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn regras_de_cor() {
        let v: Vec<V> = [0.0, 50.0, 100.0].map(V::Num).into(); let c = |r: Value, v: &[V]| cores(&r, v, None).into_iter().map(|x| x.unwrap_or_default()).collect::<Vec<_>>();
        assert_eq!(c(json!({"min": {"cor": "#000000"}, "max": {"cor": "#ffffff"}}), &v), ["#000000", "#808080", "#ffffff"]); assert_eq!(c(json!({"min": {"cor": "#000000", "valor": 50}, "max": {"cor": "#ffffff"}}), &v)[1], "#000000"); assert_eq!(c(json!({"min": {"cor": "red"}, "centro": {"cor": "yellow"}, "max": {"cor": "green"}}), &v), ["#ff0000", "#ffff00", "#008000"]);
        let r = json!({"tipo": "regras", "faixas": [{"de": 0, "ate": 50, "pct": true, "cor": "red"}, {"de": 50, "ate": 100, "ate_dentro": true, "pct": true, "cor": "blue"}]}); assert_eq!(c(r.clone(), &[V::Num(10.0), V::Num(20.0), V::Num(30.0)]), ["#ff0000", "#0000ff", "#0000ff"]); let mut r2 = r; r2["faixas"][1]["de_fora"] = json!(true); assert_eq!(c(r2, &[V::Num(10.0), V::Num(20.0), V::Num(30.0)])[1], "");
        assert_eq!(c(json!({"tipo": "campo"}), &[V::Str("hsl(120,100%,25%)".into()), V::Str("nada".into()), V::Null]), ["#008000", "", ""]); assert_eq!(c(json!({"vazio": "zero", "min": {"cor": "#000000"}, "max": {"cor": "#ffffff"}}), &[V::Null, V::Num(10.0), V::Num(0.0)])[0], "#000000"); assert_eq!(c(json!({"vazio": "gray"}), &[V::Null, V::Num(1.0)])[0], "#808080");
    }
    #[test]
    fn cores_por_texto() { let t = Tema::de(&json!({})); let c = |s: &str| cor_de(s, &t); assert_eq!(c("#abc").unwrap(), "#aabbcc"); assert_eq!(c("#11223344").unwrap(), "#112233"); assert_eq!(c("rgb(255, 0, 128)").unwrap(), "#ff0080"); assert_eq!(c("rgba(100% 0% 0% / 50%)").unwrap(), "#ff0000"); assert_eq!(c("hsl(120, 100%, 25%)").unwrap(), "#008000"); assert_eq!(c("hsl(240deg 100% 50%)").unwrap(), "#0000ff"); assert_eq!(c("Vermelho").unwrap(), "#ff0000"); assert_eq!(c("tema 2").unwrap(), t.cores[1]); assert_eq!(c("texto").unwrap(), t.texto); for x in ["", "#12", "url(x)", "nada", "tema 0", "rgb(1,2)", "\"><script>"] { assert!(c(x).is_none(), "{x}") } }
}
