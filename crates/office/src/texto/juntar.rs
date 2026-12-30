//! Comparar dois documentos e mala direta.
use super::{docx::junta, pagina::texto_par};
use crate::comum::*;
use anyhow::{bail, Result};
use serde_json::{json, Value};

/// Maior subsequência comum: devolve os pares (i, j) iguais, em ordem.
fn comum<T>(a: &[T], b: &[T], igual: &dyn Fn(&T, &T) -> bool) -> Vec<(usize, usize)> {
    let ini = a.iter().zip(b).take_while(|(x, y)| igual(x, y)).count(); let fim = a[ini..].iter().rev().zip(b[ini..].iter().rev()).take_while(|(x, y)| igual(x, y)).count();
    let (m, q) = (a.len() - ini - fim, b.len() - ini - fim); let mut o: Vec<(usize, usize)> = (0..ini).map(|i| (i, i)).collect();
    if m > 0 && q > 0 && m * q <= 25_000_000 {
        let mut d = vec![0u32; (m + 1) * (q + 1)]; let l = q + 1;
        for i in (0..m).rev() { for j in (0..q).rev() { d[i * l + j] = if igual(&a[ini + i], &b[ini + j]) { d[(i + 1) * l + j + 1] + 1 } else { d[(i + 1) * l + j].max(d[i * l + j + 1]) } } }
        let (mut i, mut j) = (0, 0); while i < m && j < q { if igual(&a[ini + i], &b[ini + j]) { o.push((ini + i, ini + j)); i += 1; j += 1 } else if d[(i + 1) * l + j] >= d[i * l + j + 1] { i += 1 } else { j += 1 } }
    }
    o.extend((0..fim).rev().map(|k| (a.len() - 1 - k, b.len() - 1 - k))); o
}
fn marca(x: &Value, mk: &Value) -> Value { let mut x = x.clone(); let mut m: Vec<Value> = lista(&x["marks"]).iter().filter(|q| !matches!(t(q, "type"), "ins" | "del")).cloned().collect(); m.push(mk.clone()); x["marks"] = json!(m); x }
/// Marca tudo o que há dentro do bloco como inserido ou excluído.
fn marca_bloco(v: &Value, mk: &Value) -> Value {
    let mut o = v.clone(); let q = json!({"t":mk["type"],"autor":mk["attrs"]["autor"],"data":mk["attrs"]["data"]}); match t(v, "type") { "paragraph" => o["attrs"]["quebra"] = q, "table_row" => o["attrs"]["alt"] = q, _ => {} } let Some(c) = v["content"].as_array() else { return o };
    o["content"] = json!(c.iter().map(|x| if t(v, "type") == "paragraph" { marca(x, mk) } else { marca_bloco(x, mk) }).collect::<Vec<_>>()); o
}
/// Palavras, espaços e pontuação separados, cada um com a sua formatação.
fn partes(p: &Value) -> Vec<Value> {
    let mut o = vec![]; for x in lista(&p["content"]) { if t(x, "type") != "text" { o.push(x.clone()); continue }
        let mut at = String::new(); let mut tp = 0; for c in t(x, "text").chars() { let k = if c.is_alphanumeric() { 1 } else if c.is_whitespace() { 2 } else { 3 }; if k != tp || k == 3 { if !at.is_empty() { let mut y = x.clone(); y["text"] = json!(at); o.push(y); at = String::new() } tp = k } at.push(c) }
        if !at.is_empty() { let mut y = x.clone(); y["text"] = json!(at); o.push(y) } } o
}
fn par(a: &Value, b: &Value, del: &Value, ins: &Value) -> Value {
    let (x, y) = (partes(a), partes(b)); let ch = |v: &Value| if t(v, "type") == "text" { t(v, "text").to_owned() } else { v["attrs"].to_string() };
    let (cx, cy): (Vec<String>, Vec<String>) = (x.iter().map(ch).collect(), y.iter().map(ch).collect()); let mut o = vec![]; let (mut i, mut j) = (0, 0);
    let mut ps = comum(&cx, &cy, &|p, q| p == q); ps.push((x.len(), y.len()));
    for (p, q) in ps { o.extend(x[i..p].iter().map(|v| marca(v, del))); o.extend(y[j..q].iter().map(|v| marca(v, ins))); if q < y.len() { o.push(y[q].clone()) } i = p + 1; j = q + 1 }
    let mut r = b.clone(); if !o.is_empty() { r["content"] = json!(junta(o)) } r
}
/// Quanto dois parágrafos se parecem (0 a 1).
fn parecido(a: &Value, b: &Value) -> f64 { let f = |v| partes(v).iter().filter(|x| !t(x, "text").trim().is_empty()).map(|x| t(x, "text").to_owned()).collect::<Vec<_>>(); let (x, y) = (f(a), f(b)); if x.is_empty() || y.is_empty() { return 0. } 2. * comum(&x, &y, &|p, q| p == q).len() as f64 / (x.len() + y.len()) as f64 }
fn chave(v: &Value) -> String { if t(v, "type") == "paragraph" { format!("{}{}", lista(&v["content"]).iter().filter(|x| t(x, "type") != "text").map(|x| x["attrs"].to_string()).collect::<String>(), texto_par(v)) } else { let mut s = t(v, "type").to_owned(); for c in lista(&v["content"]) { s += "\u{1}"; s += &chave(c) } s } }
fn blocos(a: &[Value], b: &[Value], del: &Value, ins: &Value) -> Vec<Value> {
    let (ka, kb): (Vec<String>, Vec<String>) = (a.iter().map(chave).collect(), b.iter().map(chave).collect()); let mut ps = comum(&ka, &kb, &|x, y| x == y); ps.push((a.len(), b.len()));
    let (mut i, mut j, mut o) = (0, 0, vec![]);
    for (p, q) in ps {
        // Entre dois blocos iguais: casa os parecidos em ordem e marca o resto por inteiro.
        while i < p || j < q {
            if i < p && j < q {
                let (x, y) = (&a[i], &b[j]); let mesmo = t(x, "type") == t(y, "type");
                if mesmo && t(x, "type") == "paragraph" { let s = parecido(x, y); if s > 0.35 || (p - i == 1 && q - j == 1 && s > 0.15) { o.push(par(x, y, del, ins)); i += 1; j += 1; continue }
                    if a[i + 1..p].iter().any(|z| parecido(z, y) > 0.35) { o.push(marca_bloco(x, del)); i += 1; continue } o.push(marca_bloco(y, ins)); j += 1; continue }
                if mesmo && lista(&x["content"]).len() == lista(&y["content"]).len() && lista(&x["content"]).iter().zip(lista(&y["content"])).all(|(l, m)| lista(&l["content"]).len() == lista(&m["content"]).len()) { let mut r = y.clone(); for (li, l) in lista(&x["content"]).iter().enumerate() { for (ci, c) in lista(&l["content"]).iter().enumerate() { let v = blocos(lista(&c["content"]), lista(&y["content"][li]["content"][ci]["content"]), del, ins); r["content"][li]["content"][ci]["content"] = json!(v) } } o.push(r); i += 1; j += 1; continue }
                o.push(marca_bloco(x, del)); i += 1; continue
            }
            if i < p { o.push(marca_bloco(&a[i], del)); i += 1 } else { o.push(marca_bloco(&b[j], ins)); j += 1 }
        }
        if q < b.len() { o.push(b[q].clone()) } i = p + 1; j = q + 1;
    }
    o
}
/// Documento revisado com as diferenças em relação ao original como alterações controladas.
pub fn comparar(a: &Value, b: &Value, autor: &str) -> Value {
    let mk = |x: &str| json!({"type":x,"attrs":{"autor":autor,"data":agora()}}); let mut r = b.clone(); r["content"] = json!(blocos(lista(&a["content"]), lista(&b["content"]), &mk("del"), &mk("ins"))); r
}
pub fn conta(m: &Value) -> (usize, usize) {
    fn anda(v: &Value, c: &mut (usize, usize), u: &mut u8) { if t(v, "type") == "paragraph" { *u = 0 } let k = lista(&v["marks"]).iter().find_map(|m| match t(m, "type") { "ins" => Some(1), "del" => Some(2), _ => None }).unwrap_or(0); if v["type"] == "text" || k > 0 { if k != *u { if k == 1 { c.0 += 1 } else if k == 2 { c.1 += 1 } } *u = k } for x in lista(&v["content"]) { anda(x, c, u) } }
    let mut c = (0, 0); anda(m, &mut c, &mut 0); c
}
/// "1-3,5" vira a lista de páginas (a partir de 1), sem repetir e dentro do documento.
pub fn paginas(s: &str, total: usize) -> Result<Vec<usize>> {
    let mut v = vec![]; for p in s.split([',', ';']).map(str::trim).filter(|p| !p.is_empty()) { let (a, b) = match p.split_once('-') { Some((a, b)) => (a.trim(), if b.trim().is_empty() { total.to_string() } else { b.trim().to_owned() }), None => (p, p.to_owned()) }; let (Ok(a), Ok(b)) = (a.parse::<usize>(), b.parse::<usize>()) else { bail!("intervalo inválido: {p} (use 1-3,5)") }; if a < 1 || a > b { bail!("intervalo inválido: {p}") } for i in a..=b.min(total) { if !v.contains(&i) { v.push(i) } } }
    if v.is_empty() { bail!("nenhuma página no intervalo {s} (o documento tem {total})") } Ok(v)
}
