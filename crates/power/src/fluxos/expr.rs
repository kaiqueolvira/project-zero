//! Expressões dos fluxos, no estilo Workflow Definition Language: `@{variables('x')}` no meio do texto ou `@expressão` sozinha.
use super::funcs;
use crate::{bi::tabela::{date, ler_data, ler_num, num_txt, serial}, dados::banco::iso, fx::guid, lang::{self, Ast, Lang}};
use anyhow::{anyhow, bail, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Map, Value};

/// O que a expressão enxerga: variáveis, saídas das ações, gatilho e laços.
pub trait Amb { fn chama(&mut self, f: &str, a: &[Value]) -> Result<Option<Value>>; }
pub struct Nada; impl Amb for Nada { fn chama(&mut self, _: &str, _: &[Value]) -> Result<Option<Value>> { Ok(None) } }
pub fn texto(v: &Value) -> String { match v { Value::Null => String::new(), Value::String(s) => s.clone(), Value::Bool(b) => if *b { "true" } else { "false" }.into(), Value::Number(n) => n.as_i64().map(|i| i.to_string()).unwrap_or_else(|| num_txt(n.as_f64().unwrap_or(0.0)).replace(',', ".")), v => v.to_string() } }
pub fn num(v: &Value) -> Result<f64> { match v { Value::Number(n) => Ok(n.as_f64().unwrap_or(0.0)), Value::String(s) => s.trim().parse().ok().or_else(|| ler_num(s, true)).ok_or_else(|| anyhow!("'{s}' não é um número")), Value::Bool(b) => Ok(*b as u8 as f64), Value::Null => bail!("valor vazio onde era esperado um número"), _ => bail!("era esperado um número") } }
pub fn n(x: f64) -> Result<Value> { if !x.is_finite() { bail!("resultado numérico inválido") } Ok(if x.fract() == 0.0 && x.abs() < 9e15 { json!(x as i64) } else { json!((x * 1e12).round() / 1e12) }) }
pub fn bool_(v: &Value) -> Result<bool> { match v { Value::Bool(b) => Ok(*b), Value::Null => Ok(false), Value::Number(n) => Ok(n.as_f64() != Some(0.0)), Value::String(s) => match s.to_lowercase().as_str() { "true" | "sim" | "1" => Ok(true), "false" | "não" | "nao" | "0" | "" => Ok(false), _ => bail!("'{s}' não é verdadeiro nem falso") }, _ => bail!("era esperado verdadeiro ou falso") } }
/// Data do valor. Fuso escrito no texto (-03:00) vira UTC; sem fuso, vale como está.
pub fn data(v: &Value) -> Result<f64> {
    let s = texto(v); let nao = || anyhow!("'{s}' não é uma data"); let x = s.trim(); let i = match x.char_indices().find(|(i, c)| *i >= 8 && matches!(c, 'T' | ' ')) { Some((i, _)) => i, None => return ler_data(x.trim_end_matches('Z')).ok_or_else(nao) };
    let mut h = x[i + 1..].trim().trim_end_matches('Z'); let mut o = 0.0; if let Some(k) = h.rfind(['+', '-']) { let (a, b) = h[k + 1..].split_once(':').unwrap_or((h.get(k + 1..k + 3).unwrap_or("x"), h.get(k + 3..).unwrap_or(""))); if let (Ok(a), Ok(b)) = (a.parse::<f64>(), b.parse::<f64>()) { o = (a * 60.0 + b) / 1440.0 * if h[k..].starts_with('-') { 1.0 } else { -1.0 }; h = &h[..k] } }
    let (h, f) = h.split_once('.').unwrap_or((h, "")); let f = if f.is_empty() { 0.0 } else { format!("0.{f}").parse::<f64>().map_err(|_| nao())? }; match ler_data(&format!("{}T{h}", &x[..i])) { Some(d) => Ok(d + f / 86400.0 + o), None => chrono::DateTime::parse_from_rfc2822(x).map(|d| serial(d.naive_utc())).map_err(|_| nao()) }
}
/// A mesma data na hora deste computador: o que termina em Z ou traz fuso está em UTC.
pub fn data_local(v: &Value) -> Result<f64> { use chrono::TimeZone; let s = texto(v); let s = s.trim(); let d = data(v)?; let com = s.ends_with('Z') || s.len() > 19 && s.get(16..).is_some_and(|r| r.contains(['+', '-'])); Ok(if com { serial(chrono::Local.from_utc_datetime(&date(d)).naive_local()) } else { d }) }
pub fn vazio(v: &Value) -> bool { match v { Value::Null => true, Value::String(s) => s.is_empty(), Value::Array(l) => l.is_empty(), Value::Object(m) => m.is_empty(), _ => false } }
pub fn igual(a: &Value, b: &Value) -> bool { match (a, b) { (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(), (Value::Number(_), Value::String(_)) | (Value::String(_), Value::Number(_)) => matches!((num(a), num(b)), (Ok(x), Ok(y)) if x == y), (Value::Bool(_), Value::String(_)) | (Value::String(_), Value::Bool(_)) => texto(a).eq_ignore_ascii_case(&texto(b)), (Value::Null, Value::String(s)) | (Value::String(s), Value::Null) => s.is_empty(), _ => a == b } }
pub fn compara(a: &Value, b: &Value) -> Result<std::cmp::Ordering> { if let (Ok(x), Ok(y)) = (num(a), num(b)) { return Ok(x.total_cmp(&y)) } if let (Ok(x), Ok(y)) = (data(a), data(b)) { return Ok(x.total_cmp(&y)) } if a.is_string() && b.is_string() { return Ok(texto(a).to_lowercase().cmp(&texto(b).to_lowercase())) } bail!("não dá para comparar '{}' com '{}'", texto(a), texto(b)) }
/// Acesso por chave ou índice. `a/b` desce um nível por barra, como nas saídas dos conectores.
pub fn acesso(v: &Value, k: &Value) -> Value { match (v, k) { (Value::Array(l), Value::Number(i)) => i.as_i64().and_then(|i| if i < 0 { None } else { l.get(i as usize) }).cloned().unwrap_or(Value::Null), (Value::Object(m), k) => { let k = texto(k); if let Some(x) = m.get(&k) { return x.clone() } match k.split_once('/') { Some((a, b)) => m.get(a).map(|x| acesso(x, &json!(b))).unwrap_or(Value::Null), None => Value::Null } } (Value::Array(l), Value::String(s)) => s.parse::<usize>().ok().and_then(|i| l.get(i)).cloned().unwrap_or(Value::Null), _ => Value::Null } }
pub fn agora() -> f64 { serial(chrono::Local::now().naive_local()) }
pub fn passo(d: f64, q: f64, u: &str) -> Result<f64> { use chrono::Months; let m = |k: f64| -> Result<f64> { let x = date(d); let k = k as i64; let r = if k >= 0 { x.checked_add_months(Months::new(k.min(120_000) as u32)) } else { x.checked_sub_months(Months::new((-k).min(120_000) as u32)) }; Ok(serial(r.ok_or_else(|| anyhow!("data fora do intervalo"))?)) }; Ok(match u.to_lowercase().trim_end_matches('s') { "second" | "segundo" => d + q / 86400.0, "minute" | "minuto" => d + q / 1440.0, "hour" | "hora" => d + q / 24.0, "day" | "dia" => d + q, "week" | "semana" => d + q * 7.0, "month" | "mê" | "mese" => m(q)?, "year" | "ano" => m(q * 12.0)?, x => bail!("unidade de tempo desconhecida: {x}") }) }
fn lista(v: &Value) -> Result<&Vec<Value>> { v.as_array().ok_or_else(|| anyhow!("era esperada uma lista")) }
fn obj(v: &Value) -> Result<Map<String, Value>> { v.as_object().cloned().ok_or_else(|| anyhow!("era esperado um objeto")) }
const LIM: usize = 20 << 20;

pub fn ev(a: &Ast, m: &mut dyn Amb) -> Result<Value> {
    Ok(match a {
        Ast::Num(x) => n(*x)?, Ast::Str(s) => json!(s), Ast::Id(k) => match k.as_str() { "true" => json!(true), "false" => json!(false), "null" => Value::Null, k => bail!("nome não reconhecido: {k}. Texto vai entre aspas simples") },
        Ast::Member(e, k) => { let v = ev(e, m)?; acesso(&v, &json!(k)) } Ast::Index(e, k) => { let v = ev(e, m)?; let k = ev(k, m)?; acesso(&v, &k) } Ast::Un("-", x) => n(-num(&ev(x, m)?)?)?,
        Ast::Call(f, l) => {
            // só avalia o lado que interessa
            match f.as_str() { "if" => { if l.len() != 3 { bail!("if precisa de 3 argumentos") } return if bool_(&ev(&l[0], m)?)? { ev(&l[1], m) } else { ev(&l[2], m) } } "and" => { for x in l { if !bool_(&ev(x, m)?)? { return Ok(json!(false)) } } return Ok(json!(true)) } "or" => { for x in l { if bool_(&ev(x, m)?)? { return Ok(json!(true)) } } return Ok(json!(false)) } "coalesce" => { for x in l { let v = ev(x, m)?; if !v.is_null() { return Ok(v) } } return Ok(Value::Null) } _ => {} }
            let v = l.iter().map(|x| ev(x, m)).collect::<Result<Vec<_>>>()?; if let Some(r) = m.chama(f, &v)? { return Ok(r) } funcao(f, &v)?
        }
        _ => bail!("expressão não aceita: use funções, como equals(a, b) no lugar de a = b"),
    })
}
fn funcao(f: &str, a: &[Value]) -> Result<Value> {
    if let Some(r) = funcs::chama(f, a)? { return Ok(r) }
    let g = |i: usize| a.get(i).ok_or_else(|| anyhow!("{f}: faltou o argumento {}", i + 1)); let t = |i: usize| g(i).map(texto); let x = |i: usize| num(g(i)?).map_err(|e| anyhow!("{f}: {e}")); let ix = |v: f64| v.max(0.0) as usize;
    Ok(match f {
        "concat" => if a.iter().any(Value::is_array) { let mut o = vec![]; for y in a { o.extend(lista(y)?.iter().cloned()) } json!(o) } else { json!(a.iter().map(texto).collect::<String>()) },
        "substring" => { let c: Vec<char> = t(0)?.chars().collect(); let i = ix(x(1)?); if i > c.len() || a.len() > 2 && i.saturating_add(ix(x(2)?)) > c.len() { bail!("substring: o trecho passa do fim do texto, que tem {} letras", c.len()) } let k = if a.len() > 2 { ix(x(2)?) } else { c.len() }; json!(c[i..(i.saturating_add(k)).min(c.len())].iter().collect::<String>()) }
        "slice" => { let c: Vec<char> = t(0)?.chars().collect(); let p = |v: f64| if v < 0.0 { (c.len() as f64 + v).max(0.0) as usize } else { (v as usize).min(c.len()) }; let i = p(x(1)?); let z = if a.len() > 2 { p(x(2)?) } else { c.len() }; json!(if i < z { c[i..z].iter().collect::<String>() } else { String::new() }) }
        "replace" => { let (s, p, q) = (t(0)?, t(1)?, t(2)?); if p.is_empty() { bail!("replace: o texto procurado está vazio") } let r = s.replace(&p, &q); if r.len() > LIM { bail!("texto grande demais") } json!(r) } "toLower" => json!(t(0)?.to_lowercase()), "toUpper" => json!(t(0)?.to_uppercase()), "trim" => json!(t(0)?.trim()),
        "length" => json!(match g(0)? { Value::Array(l) => l.len(), Value::Object(m) => m.len(), v => texto(v).chars().count() }), "split" => { let (s, p) = (t(0)?, t(1)?); json!(if p.is_empty() { s.chars().map(String::from).collect::<Vec<_>>() } else { s.split(&p).map(str::to_owned).collect() }) } "join" => json!(lista(g(0)?)?.iter().map(texto).collect::<Vec<_>>().join(&t(1)?)),
        "contains" => json!(match g(0)? { Value::Array(l) => l.iter().any(|y| igual(y, &a[a.len() - 1])), Value::Object(m) => m.contains_key(&t(1)?), v => texto(v).contains(&t(1)?) }), "startsWith" => json!(t(0)?.to_lowercase().starts_with(&t(1)?.to_lowercase())), "endsWith" => json!(t(0)?.to_lowercase().ends_with(&t(1)?.to_lowercase())),
        "indexOf" | "lastIndexOf" => { let (s, p) = (t(0)?.to_lowercase(), t(1)?.to_lowercase()); let r = if f == "indexOf" { s.find(&p) } else { s.rfind(&p) }; json!(r.map(|k| s[..k].chars().count() as i64).unwrap_or(-1)) } "nthIndexOf" => { let (s, p) = (t(0)?, t(1)?); let k = ix(x(2)?).max(1); json!(s.match_indices(&p).nth(k - 1).map(|q| s[..q.0].chars().count() as i64).unwrap_or(-1)) }
        "guid" => json!(guid()), "uriComponent" => json!(t(0)?.bytes().map(|c| if c.is_ascii_alphanumeric() || b"-_.~".contains(&c) { (c as char).to_string() } else { format!("%{c:02X}") }).collect::<String>()), "uriComponentToString" => { let b = t(0)?.into_bytes(); let mut o = vec![]; let mut i = 0; while i < b.len() { if b[i] == b'%' && i + 2 < b.len() { if let Some(v) = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) { o.push(v); i += 3; continue } } o.push(b[i]); i += 1 } json!(String::from_utf8_lossy(&o)) }
        "equals" => json!(match (g(0)?, g(1)?) { (Value::Bool(b), Value::Number(q)) | (Value::Number(q), Value::Bool(b)) => q.as_f64() == Some(*b as u8 as f64), (p, q) => igual(p, q) }), "not" => json!(!bool_(g(0)?)?), "greater" => json!(compara(g(0)?, g(1)?)?.is_gt()), "greaterOrEquals" => json!(compara(g(0)?, g(1)?)?.is_ge()), "less" => json!(compara(g(0)?, g(1)?)?.is_lt()), "lessOrEquals" => json!(compara(g(0)?, g(1)?)?.is_le()), "empty" => json!(vazio(g(0)?)),
        "add" => n(x(0)? + x(1)?)?, "sub" => n(x(0)? - x(1)?)?, "mul" => n(x(0)? * x(1)?)?, "div" => { let (p, q) = (g(0)?, x(1)?); if q == 0.0 { bail!("divisão por zero") } let r = x(0)? / q; if p.is_i64() && a[1].is_i64() { n(r.trunc())? } else { n(r)? } } "mod" => { let q = x(1)?; if q == 0.0 { bail!("divisão por zero") } n(x(0)? % q)? } "round" => { let k = 10f64.powi(if a.len() > 1 { x(1)?.clamp(0.0, 12.0) as i32 } else { 0 }); n((x(0)? * k).round() / k)? }
        "min" | "max" => { let l: Vec<Value> = if a.len() == 1 { lista(g(0)?)?.clone() } else { a.to_vec() }; let v = l.iter().map(num).collect::<Result<Vec<_>>>()?; let r = if f == "min" { v.into_iter().reduce(f64::min) } else { v.into_iter().reduce(f64::max) }; n(r.ok_or_else(|| anyhow!("{f}: lista vazia"))?)? }
        "rand" => { let (p, q) = (x(0)?, x(1)?); if q <= p { bail!("rand: o máximo precisa ser maior que o mínimo") } let mut b = [0u8; 8]; let _ = getrandom::fill(&mut b); n((p + (u64::from_le_bytes(b) >> 11) as f64 / (1u64 << 53) as f64 * (q - p)).floor())? } "range" => { let k = x(1)?; if !(0.0..=100_000.0).contains(&k) { bail!("range: de 0 a 100.000 itens") } let p = x(0)?; json!((0..k as i64).map(|i| p as i64 + i).collect::<Vec<_>>()) }
        "dayOfWeek" => { use chrono::Datelike; json!(date(data(g(0)?)?).weekday().num_days_from_sunday()) } "dayOfMonth" => { use chrono::Datelike; json!(date(data(g(0)?)?).day()) } "dayOfYear" => { use chrono::Datelike; json!(date(data(g(0)?)?).ordinal()) }
        "dateDifference" => { let s = ((data(g(1)?)? - data(g(0)?)?) * 86400.0).round() as i64; let u = s.unsigned_abs(); let (d, h, m, q) = (u / 86400, u / 3600 % 24, u / 60 % 60, u % 60); json!(format!("{}{}{h:02}:{m:02}:{q:02}", if s < 0 { "-" } else { "" }, if d > 0 { format!("{d}.") } else { String::new() })) } "ticks" => json!(((data(g(0)?)? + 693_593.0) * 864e9).round() as i64),
        "first" | "last" => match g(0)? { Value::String(s) => json!(if f == "first" { s.chars().next() } else { s.chars().last() }.map(String::from)), v => { let l = lista(v)?; if f == "first" { l.first() } else { l.last() }.cloned().unwrap_or(Value::Null) } }, "skip" => json!(lista(g(0)?)?.iter().skip(ix(x(1)?)).collect::<Vec<_>>()), "take" => match g(0)? { Value::String(s) => json!(s.chars().take(ix(x(1)?)).collect::<String>()), v => json!(lista(v)?.iter().take(ix(x(1)?)).collect::<Vec<_>>()) },
        "union" => if a.iter().all(Value::is_object) { let mut m = Map::new(); for y in a { m.extend(obj(y)?) } Value::Object(m) } else { let mut o: Vec<Value> = vec![]; for y in a { for z in lista(y)? { if !o.contains(z) { o.push(z.clone()) } } } json!(o) }, "intersection" => { let mut o: Vec<Value> = vec![]; for z in lista(g(0)?)? { let mut em = true; for y in &a[1..] { em &= lista(y)?.contains(z) } if em && !o.contains(z) { o.push(z.clone()) } } json!(o) } "createArray" => json!(a), "reverse" => json!(lista(g(0)?)?.iter().rev().collect::<Vec<_>>()), "chunk" => { let k = ix(x(1)?); if k == 0 { bail!("chunk: o tamanho precisa ser maior que zero") } json!(lista(g(0)?)?.chunks(k).collect::<Vec<_>>()) }
        "sort" => { let mut l = lista(g(0)?)?.clone(); let k = a.get(1).cloned(); let c = |v: &Value| k.as_ref().map(|k| acesso(v, k)).unwrap_or_else(|| v.clone()); l.sort_by(|p, q| compara(&c(p), &c(q)).unwrap_or(std::cmp::Ordering::Equal)); json!(l) }
        "bool" => json!(bool_(g(0)?)?), "array" => json!([g(0)?]), "base64ToString" | "decodeBase64" => json!(String::from_utf8_lossy(&B64.decode(t(0)?.trim()).map_err(|_| anyhow!("base64 inválido"))?)), 
        "setProperty" | "addProperty" => { let mut m = obj(g(0)?)?; let k = t(1)?; if f == "addProperty" && m.contains_key(&k) { bail!("addProperty: '{k}' já existe") } m.insert(k, g(2)?.clone()); Value::Object(m) } "removeProperty" => { let mut m = obj(g(0)?)?; m.remove(&t(1)?); Value::Object(m) }
        _ => bail!("função desconhecida: {f}"),
    })
}
/// Partes de um texto com expressões: (é expressão, conteúdo). `@@` é um @ literal.
pub fn partes(s: &str) -> Result<Vec<(bool, String)>> {
    if let Some(r) = s.strip_prefix('@') { if !r.starts_with('{') && !r.starts_with('@') && r.starts_with(|c: char| c.is_ascii_alphabetic()) && r.trim_end().ends_with([')', ']']) { return Ok(vec![(true, r.to_owned())]) } }
    let c: Vec<char> = s.chars().collect(); let mut o = vec![]; let mut t = String::new(); let mut i = 0;
    while i < c.len() { if c[i] == '@' && c.get(i + 1) == Some(&'@') { t.push('@'); i += 2 } else if c[i] == '@' && c.get(i + 1) == Some(&'{') { let (mut k, mut n, mut asp) = (i + 2, 1, false); while k < c.len() { match c[k] { '\'' => asp = !asp, '{' if !asp => n += 1, '}' if !asp => { n -= 1; if n == 0 { break } } _ => {} } k += 1 } if k >= c.len() { bail!("faltou fechar }} em uma expressão") } if !t.is_empty() { o.push((false, std::mem::take(&mut t))) } o.push((true, c[i + 2..k].iter().collect())); i = k + 1 } else { t.push(c[i]); i += 1 } } if !t.is_empty() || o.is_empty() { o.push((false, t)) } Ok(o)
}
fn le(s: &str) -> Result<Ast> { if s.chars().count() > 8192 { bail!("a expressão passou de 8.192 letras: divida em partes com Compor") } lang::parse(s, Lang::Wdl) }
/// Resolve um parâmetro: texto com expressões, objeto ou lista (por dentro).
pub fn resolve(v: &Value, m: &mut dyn Amb) -> Result<Value> { Ok(match v {
    Value::String(s) => { let p = partes(s)?; if p.len() == 1 && p[0].0 { return ev(&le(&p[0].1)?, m) } let mut o = String::new(); for (e, x) in &p { if *e { o += &texto(&ev(&le(x)?, m)?) } else { o += x } if o.len() > LIM { bail!("texto grande demais") } } json!(o) }
    Value::Array(l) => json!(l.iter().map(|x| resolve(x, m)).collect::<Result<Vec<_>>>()?), Value::Object(o) => { let mut r = Map::new(); for (k, x) in o { r.insert(k.clone(), resolve(x, m)?); } Value::Object(r) } v => v.clone() }) }
/// Funções e referências usadas, para validar sem executar: (função, primeiro argumento fixo).
pub fn usos(v: &Value, o: &mut Vec<(String, Option<String>)>) -> Result<()> {
    fn anda(a: &Ast, o: &mut Vec<(String, Option<String>)>) { match a { Ast::Call(f, l) => { o.push((f.clone(), match l.first() { Some(Ast::Str(s)) => Some(s.clone()), _ => None })); l.iter().for_each(|x| anda(x, o)) } Ast::Member(e, _) | Ast::Un(_, e) => anda(e, o), Ast::Index(a, b) | Ast::Bin(_, a, b) => { anda(a, o); anda(b, o) } _ => {} } }
    match v { Value::String(s) => for (e, x) in partes(s)? { if e { anda(&le(&x)?, o) } }, Value::Array(l) => for x in l { usos(x, o)? }, Value::Object(m) => for x in m.values() { usos(x, o)? }, _ => {} } Ok(())
}
pub use funcs::existe;
pub fn iso_agora() -> String { iso(agora()) }
#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn expressoes() {
        let r = |s: &str| resolve(&json!(s), &mut Nada).unwrap();
        for (s, v) in [("@add(1, 2)", json!(3)), ("@{add(1,2)} itens", json!("3 itens")), ("a@@b.com", json!("a@b.com")), ("fulano@exemplo.com", json!("fulano@exemplo.com")), ("@concat('a', 'b''c')", json!("ab'c")), ("@json('{\"a\":{\"b\":[1,2]}}')?['a/b'][1]", json!(2)), ("@if(greater(2,1),'s','n')", json!("s")), ("@div(7,2)", json!(3)), ("@div(7.0,2)", json!(3.5)), ("@formatDateTime('2026-03-05','dd/MM/yyyy')", json!("05/03/2026")), ("@addDays('2026-02-27', 2, 'yyyy-MM-dd')", json!("2026-03-01")), ("@addToTime('2026-01-31', 1, 'Month', 'yyyy-MM-dd')", json!("2026-02-28")), ("@formatNumber(1234.5,'N2')", json!("1.234,50")), ("@length(createArray(1,2,3))", json!(3)), ("@join(sort(createArray('b','a')),',')", json!("a,b")), ("@{'}'}", json!("}")), ("@dateDifference('2026-01-01','2026-01-02T01:00:00')", json!("1.01:00:00"))] { assert_eq!(r(s), v, "{s}") }
        assert!(resolve(&json!("@div(1,0)"), &mut Nada).is_err()); assert!(resolve(&json!("@foo(1)"), &mut Nada).is_err()); assert!(resolve(&json!("@{add(1"), &mut Nada).is_err());
    }
}
