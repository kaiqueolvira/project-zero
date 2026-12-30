//! Alterações controladas: listar, aceitar ou rejeitar (todas ou por tipo e autor), juntar revisões de várias pessoas e versão jurídica.
use super::docx::junta;
use crate::comum::*;
use serde_json::{json, Map, Value};

/// Filtro vindo da tela ou do MCP: {tipos?: [ins, del, fmt, par], autores?: [nome]}.
fn passa(f: &Value, tipo: &str, autor: &str) -> bool { let ok = |k: &str, v: &str| f[k].as_array().is_none_or(|l| l.iter().any(|x| x == v)); ok("tipos", tipo) && ok("autores", autor) }
fn marca_de<'a>(x: &'a Value, k: &str) -> Option<&'a Value> { lista(&x["marks"]).iter().find(|m| t(m, "type") == k) }
fn sem(x: &mut Value, k: &str) { if let Some(m) = x["marks"].as_array_mut() { m.retain(|m| t(m, "type") != k); if m.is_empty() { if let Some(o) = x.as_object_mut() { o.remove("marks"); } } } }
/// Marcas que não são de aparência: ficam de fora do controle de formatação.
const FIXAS: [&str; 5] = ["ins", "del", "fmt", "com", "link"];
/// Aplica o aceite (ou a rejeição) no que passa pelo filtro. Devolve quantas alterações resolveu.
pub fn resolve(m: &Value, aceita: bool, f: &Value) -> (Value, usize) {
    /// O parágrafo que perdeu o texto e a marca, sem outro depois para se juntar.
    fn tira_vazio(o: &mut Vec<Value>) { if o.len() > 1 && o.last().is_some_and(|u| t(u, "type") == "paragraph" && u["content"].is_null() && !u["attrs"]["secao"].is_object()) { o.pop(); } }
    fn blocos(v: &[Value], ac: bool, f: &Value, q: &mut usize) -> Vec<Value> {
        let mut o: Vec<Value> = vec![]; let mut grudar = false;
        for x in v {
            if grudar && t(x, "type") != "paragraph" { grudar = false; tira_vazio(&mut o) } let mut y = x.clone();
            if t(x, "type") == "paragraph" {
                let mut c = vec![]; let mut ant = String::new();
                for k in lista(&x["content"]) {
                    let x0 = k; let mut k = k.clone(); let mut fora = false; for tp in ["ins", "del"] { let Some(au) = marca_de(&k, tp).map(|z| t(&z["attrs"], "autor").to_owned()) else { continue }; if !passa(f, tp, &au) { continue } let id = format!("{tp}{au}"); if ant != id { *q += 1; ant = id } if (tp == "ins") == ac { sem(&mut k, tp) } else { fora = true } } if fora { continue } if marca_de(&k, "ins").is_none() && marca_de(&k, "del").is_none() && marca_de(x0, "ins").is_none() && marca_de(x0, "del").is_none() { ant.clear() }
                    if let Some(z) = marca_de(&k, "fmt").filter(|z| passa(f, "fmt", t(&z["attrs"], "autor"))).cloned() { *q += 1; sem(&mut k, "fmt"); if !ac { let velhas: Vec<Value> = serde_json::from_str(t(&z["attrs"], "ant")).unwrap_or_default(); let mut n: Vec<Value> = lista(&k["marks"]).iter().filter(|m| FIXAS.contains(&t(m, "type"))).cloned().collect(); n.extend(velhas); if n.is_empty() { if let Some(o) = k.as_object_mut() { o.remove("marks"); } } else { k["marks"] = json!(n) } } }
                    c.push(k);
                }
                let c = junta(c); if let Some(o) = y.as_object_mut() { if c.is_empty() { o.remove("content"); } else { o.insert("content".into(), json!(c)); } }
                let ap = x["attrs"]["altp"].clone(); if ap.is_object() && passa(f, "par", t(&ap, "autor")) { *q += 1; if ac { y["attrs"]["altp"] = Value::Null } else { let mut a = ap["ant"].as_object().cloned().unwrap_or_default(); for k in ["quebra", "secao"] { a.insert(k.into(), x["attrs"][k].clone()); } a.insert("altp".into(), Value::Null); y["attrs"] = Value::Object(a) } }
                let qb = x["attrs"]["quebra"].clone(); let tq = t(&qb, "t").to_owned(); let mut cai = false; if qb.is_object() && passa(f, &tq, t(&qb, "autor")) { *q += 1; y["attrs"]["quebra"] = Value::Null; cai = (tq == "ins") != ac }
                if grudar { grudar = false; if let Some(u) = o.last_mut().filter(|u| t(u, "type") == "paragraph") { let mut c = lista(&u["content"]).to_vec(); if c.is_empty() { let mut z = y.clone(); if u["attrs"]["secao"].is_object() && z["attrs"]["secao"].is_null() { z["attrs"]["secao"] = u["attrs"]["secao"].clone() } *u = z } else { c.extend(lista(&y["content"]).iter().cloned()); u["content"] = json!(junta(c)); u["attrs"]["quebra"] = y["attrs"]["quebra"].clone() } grudar = cai; continue } }
                grudar = cai;
            } else if y["content"].is_array() { let antes = lista(&x["content"]).len(); if t(x, "type") == "table_row" { let au = &x["attrs"]["alt"]; let tq = t(au, "t").to_owned(); if au.is_object() && passa(f, &tq, t(au, "autor")) { *q += 1; if (tq == "ins") != ac { continue } y["attrs"]["alt"] = Value::Null } } let c = blocos(lista(&x["content"]), ac, f, q); if c.is_empty() && antes > 0 { if matches!(t(x, "type"), "table_cell" | "table_header") { y["content"] = json!([{"type":"paragraph","attrs":{"estilo":"Normal"}}]) } else { continue } } else { y["content"] = json!(c) } }
            o.push(y);
        } if grudar { tira_vazio(&mut o) } o
    }
    let mut r = m.clone(); let mut q = 0; let mut c = blocos(lista(&m["content"]), aceita, f, &mut q); if c.is_empty() { c.push(json!({"type":"paragraph","attrs":{"estilo":"Normal"}})) } r["content"] = json!(c);
    for z in ["cab", "rod"] { if let Some(o) = m["attrs"][z].as_object() { let mut n = Map::new(); for (k, v) in o { n.insert(k.clone(), if v["content"].is_array() { let mut v = v.clone(); let c = blocos(lista(&v["content"]), aceita, f, &mut q); v["content"] = if c.is_empty() { json!([{"type":"paragraph","attrs":{"estilo":"Normal"}}]) } else { json!(c) }; v } else { v.clone() }); } r["attrs"][z] = Value::Object(n) } } (r, q)
}
/// Lista com tipo, autor, data e texto de cada alteração, na ordem do documento.
pub fn listar(m: &Value) -> Vec<Value> {
    fn anda(v: &Value, o: &mut Vec<Value>, i: &mut usize) { if t(v, "type") == "paragraph" { let n = *i; *i += 1; let mut ult = String::new(); for k in lista(&v["content"]) { let mut achou = false; for tp in ["ins", "del", "fmt"] { let Some(z) = marca_de(k, tp) else { continue }; achou = true; let a = &z["attrs"]; let tx = if t(k, "type") == "text" { t(k, "text").to_owned() } else { format!("[{}]", t(k, "type")) }; let id = format!("{tp}{}{}", t(a, "autor"), t(a, "data")); if id == ult { if let Some(u) = o.last_mut() { u["texto"] = json!(format!("{}{tx}", t(u, "texto"))) } } else { o.push(json!({"tipo":tp,"autor":a["autor"],"data":a["data"],"texto":tx,"indice":n})) } ult = id } if !achou { ult.clear() } } let a = &v["attrs"]; if a["altp"].is_object() { o.push(json!({"tipo":"par","autor":a["altp"]["autor"],"data":a["altp"]["data"],"texto":"formatação do parágrafo","indice":n})) } if a["quebra"].is_object() { o.push(json!({"tipo":a["quebra"]["t"],"autor":a["quebra"]["autor"],"data":a["quebra"]["data"],"texto":"¶","indice":n})) } } else { for c in lista(&v["content"]) { anda(c, o, i) } } }
    let mut o = vec![]; anda(m, &mut o, &mut 0); o
}
/// Um caractere (ou objeto) com as marcas dele.
fn unidades(p: &Value) -> Vec<Value> { let mut o = vec![]; for x in lista(&p["content"]) { if t(x, "type") == "text" { for c in t(x, "text").chars() { let mut y = json!({"type":"text","text":c.to_string()}); if x["marks"].is_array() { y["marks"] = x["marks"].clone() } o.push(y) } } else { o.push(x.clone()) } } o }
fn novo(p: &Value) -> bool { let c = lista(&p["content"]); if t(p, "type") == "paragraph" { !c.is_empty() && c.iter().all(|x| marca_de(x, "ins").is_some()) } else { !c.is_empty() && c.iter().all(novo) } }
fn igual(a: &Value, b: &Value) -> bool { if t(a, "type") != t(b, "type") { return false } if t(a, "type") == "text" { t(a, "text") == t(b, "text") } else { a["attrs"] == b["attrs"] } }
fn funde_par(a: &Value, b: &Value) -> Option<Value> {
    let (x, y) = (unidades(a), unidades(b)); let (mut i, mut j) = (0, 0); let mut o = vec![]; let ins = |v: &Value| marca_de(v, "ins").is_some();
    while i < x.len() || j < y.len() { if i < x.len() && ins(&x[i]) { // As duas pessoas puseram o mesmo trecho: entra uma vez só.
            let n = x[i..].iter().take_while(|v| ins(v)).count(); let m = y[j..].iter().take_while(|v| ins(v)).count(); o.extend(x[i..i + n].iter().cloned()); if n == m && x[i..i + n].iter().zip(&y[j..j + m]).all(|(p, q)| igual(p, q)) { j += m } i += n; continue }
        if j < y.len() && ins(&y[j]) { o.push(y[j].clone()); j += 1; continue } let (p, q) = (x.get(i)?, y.get(j)?); if !igual(p, q) { return None }
        let mut z = p.clone(); for k in ["del", "fmt"] { if let Some(d) = marca_de(q, k).filter(|_| marca_de(p, k).is_none()) { let mut m = lista(&z["marks"]).to_vec(); if k == "fmt" { m.retain(|w| FIXAS.contains(&t(w, "type"))); m.extend(lista(&q["marks"]).iter().filter(|w| !FIXAS.contains(&t(w, "type"))).cloned()) } m.push(d.clone()); z["marks"] = json!(m) } } o.push(z); i += 1; j += 1 }
    let mut r = a.clone(); if r["attrs"]["altp"].is_null() && b["attrs"]["altp"].is_object() { r["attrs"] = b["attrs"].clone() } if o.is_empty() { if let Some(m) = r.as_object_mut() { m.remove("content"); } } else { r["content"] = json!(junta(o)) } Some(r)
}
/// Junta duas revisões do mesmo original (já com as alterações marcadas).
pub fn funde(a: &Value, b: &Value) -> Value {
    fn vai(a: &[Value], b: &[Value], autor: &str) -> Vec<Value> { let (mut i, mut j) = (0, 0); let mut o = vec![]; while i < a.len() || j < b.len() { if i < a.len() && novo(&a[i]) { if j < b.len() && novo(&b[j]) && super::pagina::texto_par(&a[i]) == super::pagina::texto_par(&b[j]) { j += 1 } o.push(a[i].clone()); i += 1; continue } if j < b.len() && novo(&b[j]) { o.push(b[j].clone()); j += 1; continue }
            match (a.get(i), b.get(j)) { (Some(x), Some(y)) if t(x, "type") == "paragraph" && t(y, "type") == "paragraph" => { match funde_par(x, y) { Some(z) => o.push(z), None => { let f = json!({"content":[x]}); let fa = resolve(&f, true, &Value::Null).0; let fb = resolve(&json!({"content":[y]}), true, &Value::Null).0; o.extend(lista(&super::juntar::comparar(&fa, &fb, autor)["content"]).iter().cloned()) } } i += 1; j += 1 }
                (Some(x), Some(y)) if t(x, "type") == t(y, "type") && lista(&x["content"]).len() == lista(&y["content"]).len() => { let mut z = x.clone(); if x["content"].is_array() { z["content"] = json!(vai(lista(&x["content"]), lista(&y["content"]), autor)) } o.push(z); i += 1; j += 1 } (Some(x), _) => { o.push(x.clone()); i += 1; if j < b.len() { j += 1 } } (None, Some(y)) => { o.push(y.clone()); j += 1 } _ => break } } o }
    let mut r = a.clone(); r["content"] = json!(vai(lista(&a["content"]), lista(&b["content"]), "Combinação")); r
}
/// Cada revisão vira "com marcas" (as dela, ou as achadas na comparação) e todas se juntam sobre o original.
pub fn combinar(orig: &Value, revs: &[(String, Value)]) -> Value {
    let base = resolve(orig, false, &Value::Null).0; let mut r: Option<Value> = None; for (nome, m) in revs { let q = if listar(m).is_empty() { super::juntar::comparar(&base, m, nome) } else { m.clone() }; r = Some(match r { Some(a) => funde(&a, &q), None => q }) } r.unwrap_or_else(|| orig.clone())
}
#[cfg(test)]
mod testes { use super::*;
    fn p(v: &[(&str, &str, &str)]) -> Value { json!({"type":"paragraph","attrs":{"estilo":"Normal"},"content":v.iter().map(|(x, k, a)| if k.is_empty() { json!({"type":"text","text":x}) } else { json!({"type":"text","text":x,"marks":[{"type":k,"attrs":{"autor":a,"data":"2026-01-01T00:00:00"}}]}) }).collect::<Vec<_>>()}) }
    fn d(v: Vec<Value>) -> Value { json!({"type":"doc","attrs":{},"content":v}) } fn tx(m: &Value) -> Vec<String> { lista(&m["content"]).iter().map(super::super::pagina::texto_par).collect() }
    #[test] fn aceita_e_rejeita_por_autor() { let m = d(vec![p(&[("casa ", "", ""), ("azul", "del", "Ana"), ("verde", "ins", "Rui")])]); assert_eq!(tx(&resolve(&m, true, &Value::Null).0), ["casa verde"]); assert_eq!(tx(&resolve(&m, false, &Value::Null).0), ["casa azul"]); let (r, q) = resolve(&m, false, &json!({"autores":["Rui"]})); assert_eq!((listar(&r).len(), q), (1, 1)); }
    #[test] fn quebra_controlada_junta() { let mut a = p(&[("um ", "", "")]); a["attrs"]["quebra"] = json!({"t":"ins","autor":"Ana"}); let m = d(vec![a, p(&[("dois", "", "")])]); assert_eq!(tx(&resolve(&m, false, &Value::Null).0), ["um dois"]); assert_eq!(tx(&resolve(&m, true, &Value::Null).0), ["um ", "dois"]); }
    #[test] fn formatacao_volta() { let m = d(vec![json!({"type":"paragraph","attrs":{"alin":"centro","altp":{"autor":"Ana","ant":{"estilo":"Normal"}}},"content":[{"type":"text","text":"x","marks":[{"type":"neg","attrs":{"v":true}},{"type":"fmt","attrs":{"autor":"Ana","ant":"[]"}}]}]})]); let r = resolve(&m, false, &Value::Null).0; assert!(r["content"][0]["content"][0]["marks"].is_null() && r["content"][0]["attrs"]["alin"].is_null()); }
    #[test] fn junta_duas_pessoas() { let o = d(vec![p(&[("o barco azul saiu", "", "")]), p(&[("fim", "", "")])]); let a = d(vec![p(&[("o barco verde saiu", "", "")]), p(&[("fim", "", "")])]); let b = d(vec![p(&[("o barco azul saiu cedo", "", "")]), p(&[("extra", "", "")]), p(&[("fim", "", "")])]); let r = combinar(&o, &[("Ana".into(), a), ("Rui".into(), b)]); assert_eq!(tx(&resolve(&r, true, &Value::Null).0), ["o barco verde saiu cedo", "extra", "fim"]); assert_eq!(tx(&resolve(&r, false, &Value::Null).0), ["o barco azul saiu", "fim"]); let v = listar(&r); assert!(v.iter().any(|x| x["autor"] == "Ana") && v.iter().any(|x| x["autor"] == "Rui")); }
}
