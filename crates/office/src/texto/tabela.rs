//! Formato final de cada célula: estilo da tabela, regiões (cabeçalho, totais, faixas), bordas da tabela e da célula.
//! A mesma conta existe em `ui/texto/tabela.js` (`formata`).
use super::{docx::Grade, estilos::cadeia}; use crate::comum::{b, lista, n, t}; use serde_json::{Map, Value, json};

/// Regiões na ordem em que valem: a de baixo ganha. (chave no modelo, nome no Word, opção que liga)
pub const REGIOES: &[(&str, &str, &str)] = &[("c1", "band1Vert", "fc"), ("c2", "band2Vert", "fc"), ("l1", "band1Horz", "fl"), ("l2", "band2Horz", "fl"), ("ult", "lastCol", "ult"), ("pri", "firstCol", "pri"), ("tot", "lastRow", "tot"), ("cab", "firstRow", "cab")];
pub const LADOS: [(&str, &str); 6] = [("cima", "top"), ("esq", "left"), ("baixo", "bottom"), ("dir", "right"), ("ih", "insideH"), ("iv", "insideV")];
#[derive(Default, Clone)]
pub struct Fmt { pub fundo: Option<String>, pub bd: Map<String, Value>, pub c: Value, pub mar: [f32; 4] }

/// Bordas dos botões prontos (todas, externas, horizontais, nenhuma).
pub fn prontas(a: &Value) -> Map<String, Value> {
    let v = a["bordas"].as_str().unwrap_or("todas"); let l = json!({"e":"single","l":0.5,"c":a["corBorda"].as_str().unwrap_or("#000000")});
    let k: &[&str] = match v { "nenhuma" | "estilo" => &[], "externas" => &["cima", "esq", "baixo", "dir"], "horizontais" => &["cima", "baixo", "ih"], _ => &["cima", "esq", "baixo", "dir", "ih", "iv"] };
    k.iter().map(|x| (x.to_string(), l.clone())).collect()
}
/// Junta `t`, `c` e `cond` de um estilo de tabela com os do estilo em que se baseia.
pub fn estilo(est: &Value, id: &str) -> Value {
    let t0 = Value::Object(cadeia(est, id, "t")); let c = Value::Object(cadeia(est, id, "c")); let mut cond = Map::new();
    let mut fila = vec![]; let mut k = id.to_owned(); while est[&k].is_object() && fila.len() < 20 { fila.push(k.clone()); k = t(&est[&k], "base").to_owned(); }
    for k in fila.iter().rev() { for (r, v) in est[k]["cond"].as_object().into_iter().flatten() { let d = cond.entry(r.clone()).or_insert(json!({})); for (x, y) in v.as_object().into_iter().flatten() { d[x] = y.clone() } } }
    json!({"t":t0,"c":c,"cond":cond})
}
pub fn margens(tb: &Value, es: &Value) -> [f32; 4] { let m = if tb["attrs"]["mar"].is_array() { &tb["attrs"]["mar"] } else { &es["t"]["mar"] }; let g = |i: usize, d: f64| m[i].as_f64().unwrap_or(d) as f32; [g(0, 0.), g(1, 5.4), g(2, 0.), g(3, 5.4)] } // cima, direita, baixo, esquerda

pub fn formata(est: &Value, tb: &Value, g: &Grade) -> Vec<Vec<Fmt>> {
    let a = &tb["attrs"]; let es = estilo(est, t(a, "est")); let op = if a["op"].is_object() { a["op"].clone() } else { json!({"cab":true,"pri":true,"fl":true}) }; let (nl, nc) = (g.cel.len(), g.larg.len()); let do_estilo = a["bordas"] == "estilo";
    let base: Map<String, Value> = if let Some(b) = a["bd"].as_object() { b.clone() } else if do_estilo { es["t"]["bd"].as_object().cloned().unwrap_or_default() } else { prontas(a) }; let mar = margens(tb, &es);
    let ncab = if b(&op, "cab") { 1 } else { 0 }; let npri = if b(&op, "pri") { 1 } else { 0 };
    g.cel.iter().map(|l| l.iter().enumerate().map(|(c, x)| { let Some((l0, c0, cel)) = x else { return Fmt::default() }; if *c0 != c { return Fmt::default() }
        let ca = &cel["attrs"]; let (cs, rs) = (n(ca, "colspan").unwrap_or(1.) as usize, n(ca, "rowspan").unwrap_or(1.) as usize); let (fl, fc) = ((l0 + rs).min(nl), (c0 + cs).min(nc)); let i = *l0;
        let mut f = Fmt { c: es["c"].clone(), mar, fundo: es["t"]["fundo"].as_str().map(Into::into), ..Default::default() }; if !f.c.is_object() { f.c = json!({}) }
        let mut lado = |k: &str, v: &Value| if v.is_object() { f.bd.insert(k.into(), v.clone()); };
        lado("cima", base.get(if i == 0 { "cima" } else { "ih" }).unwrap_or(&Value::Null)); lado("baixo", base.get(if fl == nl { "baixo" } else { "ih" }).unwrap_or(&Value::Null)); lado("esq", base.get(if *c0 == 0 { "esq" } else { "iv" }).unwrap_or(&Value::Null)); lado("dir", base.get(if fc == nc { "dir" } else { "iv" }).unwrap_or(&Value::Null));
        for (r, _, o) in REGIOES { if !b(&op, o) { continue } let z = &es["cond"][*r]; if !z.is_object() { continue }
            let (li, lf, ci, cf) = match *r { "cab" if i == 0 => (0, 1, 0, nc), "tot" if fl == nl && nl > 1 => (nl - 1, nl, 0, nc), "pri" if *c0 == 0 => (0, nl, 0, 1), "ult" if fc == nc => (0, nl, nc - 1, nc), "l1" | "l2" if i >= ncab && (i - ncab) % 2 == (*r == "l2") as usize => (i, fl, 0, nc), "c1" | "c2" if *c0 >= npri && (c0 - npri) % 2 == (*r == "c2") as usize => (0, nl, *c0, fc), _ => continue };
            if let Some(x) = z["fundo"].as_str() { f.fundo = Some(x.into()) } for (k, v) in z["c"].as_object().into_iter().flatten() { f.c[k] = v.clone() }
            if a["bd"].is_object() || !do_estilo { continue } let bd = &z["bd"]; let mut lado = |k: &str, v: &Value| if v.is_object() { f.bd.insert(k.into(), v.clone()); };
            lado("cima", &bd[if i <= li { "cima" } else { "ih" }]); lado("baixo", &bd[if fl >= lf { "baixo" } else { "ih" }]); lado("esq", &bd[if *c0 <= ci { "esq" } else { "iv" }]); lado("dir", &bd[if fc >= cf { "dir" } else { "iv" }]); }
        if let Some(x) = ca["fundo"].as_str() { f.fundo = Some(x.into()) } for (k, v) in ca["bd"].as_object().into_iter().flatten() { if v.is_object() { f.bd.insert(k.clone(), v.clone()); } }
        if ca["mar"].is_array() { for (i, m) in f.mar.iter_mut().enumerate() { if let Some(v) = ca["mar"][i].as_f64() { *m = v as f32 } } }
        f }).collect()).collect()
}
/// Quantas linhas do começo se repetem em cada página.
pub fn linhas_cab(tb: &Value) -> usize { let ls = lista(&tb["content"]); let k = ls.iter().take_while(|l| lista(&l["content"]).first().is_some_and(|c| t(c, "type") == "table_header")).count(); if k == ls.len() { 0 } else { k } }
