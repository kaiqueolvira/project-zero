//! Tipos de campo mais finos: subtipos de número, GUID, data estendida, vários valores, texto formatado, máscara e anexos com vários arquivos.
use super::base::{data, lit, numero};
use crate::comum::{b, lista, n, t};
use anyhow::{anyhow, bail, Result};
use rusqlite::types::Value as Sq;
use serde_json::{json, Value};
use std::{io::{Read, Write}, sync::LazyLock};

/// Tamanhos de número: (id, nome, declaração, menor, maior).
pub const NUM: &[(&str, &str, &str, f64, f64)] = &[("byte", "Byte", "TINYINT", 0., 255.), ("curto", "Inteiro", "SMALLINT", -32768., 32767.), ("longo", "Inteiro longo", "INTEGER", -2147483648., 2147483647.), ("grande", "Número grande", "BIGINT", -9223372036854775808., 9223372036854775807.), ("simples", "Simples", "FLOAT", -3.402823e38, 3.402823e38), ("duplo", "Duplo", "REAL", f64::MIN, f64::MAX), ("preciso", "Decimal", "DECIMAL", f64::MIN, f64::MAX)];
fn num(c: &Value) -> Option<&'static (&'static str, &'static str, &'static str, f64, f64)> { NUM.iter().find(|x| x.0 == t(c, "num")) }
/// Declaração do campo no arquivo, quando o subtipo muda a do tipo.
pub fn declara(c: &Value) -> Option<String> { if t(c, "tipo") == "calculado" { let r = t(c, "resultado"); return super::base::TIPOS.iter().find(|z| z.0 == r && !r.is_empty()).map(|z| z.2.to_string()) } let x = num(c).filter(|_| matches!(t(c, "tipo"), "inteiro" | "decimal"))?; Some(if x.0 == "preciso" { format!("DECIMAL({},{})", n(c, "precisao").unwrap_or(18.), n(c, "escala").unwrap_or(2.)) } else { x.2.into() }) }
/// Limite gravado no próprio arquivo, para valer também em SQL.
pub fn limite(c: &Value, q: &str) -> Option<String> { let x = num(c)?; match t(c, "tipo") { "inteiro" if matches!(x.0, "byte" | "curto" | "longo") => Some(format!("CHECK({q} BETWEEN {} AND {})", x.3, x.4)), _ => None } }
pub fn inteiro(c: &Value, v: &Value, s: &str) -> Result<i64> {
    let nm = t(c, "nome"); let i = match v.as_i64().or_else(|| s.trim().parse::<i64>().ok()) { Some(i) => i, None => { let x = v.as_f64().or_else(|| numero(s)).ok_or_else(|| anyhow!("\"{s}\" não é um número em {nm}"))?; if x.fract() != 0. { bail!("\"{s}\" não é um número inteiro em {nm}") } if x.abs() >= 9.2233720368547e18 { bail!("{s} é grande demais para {nm}") } x as i64 } };
    if let Some(q) = num(c) { if (i as f64) < q.3 || (i as f64) > q.4 { bail!("{nm} é do tamanho {} e aceita de {} a {}", q.1, q.3, q.4) } } Ok(i)
}
pub fn decimal(c: &Value, x: f64) -> Result<f64> { let nm = t(c, "nome"); Ok(match t(c, "num") { "simples" => { if x.abs() > f32::MAX as f64 { bail!("valor grande demais para {nm}") } (x as f32).to_string().parse().unwrap_or(x) } "preciso" => { let (p, e) = (n(c, "precisao").unwrap_or(18.), n(c, "escala").unwrap_or(2.)); let k = 10f64.powf(e); let r = (x * k).round() / k; if r.abs() >= 10f64.powf(p - e) { bail!("{nm} aceita até {} algarismos antes da vírgula", p - e) } r } _ => x }) }
/// {XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}
pub fn guid(s: &str) -> Option<String> { let q: String = s.chars().filter(|c| !"{}- ".contains(*c)).collect::<String>().to_uppercase(); (q.len() == 32 && q.chars().all(|c| c.is_ascii_hexdigit())).then(|| format!("{{{}-{}-{}-{}-{}}}", &q[..8], &q[8..12], &q[12..16], &q[16..20], &q[20..])) }
pub const GUID_NOVO: &str = "('{'||upper(hex(randomblob(4)))||'-'||upper(hex(randomblob(2)))||'-4'||substr(upper(hex(randomblob(2))),2)||'-A'||substr(upper(hex(randomblob(2))),2)||'-'||upper(hex(randomblob(6)))||'}')";
/// Data/hora com até 7 casas de segundo, do ano 1 ao 9999.
pub fn data_ext(s: &str) -> Option<String> { let s = s.trim(); let (a, f) = s.rsplit_once('.').filter(|x| x.0.contains(':')).unwrap_or((s, "")); if !f.chars().all(|c| c.is_ascii_digit()) || f.len() > 7 { return None } let d = data(a)?; let d = if d.len() == 10 { d + " 00:00:00" } else { d }; Some(if f.is_empty() { d } else { format!("{d}.{f:0<7}") }) }
/// Vários valores: lista ou "a; b" → texto JSON, na ordem da lista do campo.
pub fn varios(c: &Value, v: &Value) -> Result<Sq> {
    let q: Vec<String> = match v { Value::Null => vec![], Value::Array(a) => a.iter().map(|x| x.as_str().map_or_else(|| x.to_string(), String::from)).collect(), Value::String(s) if s.trim_start().starts_with('[') => lista(&serde_json::from_str::<Value>(s)?).iter().map(|x| x.as_str().map_or_else(|| x.to_string(), String::from)).collect(), v => v.as_str().map_or_else(|| v.to_string(), String::from).split(';').map(|x| x.trim().to_string()).collect() }; let mut o: Vec<String> = vec![]; for x in q { if !x.is_empty() && !o.contains(&x) { o.push(x) } }
    let l: Vec<&str> = lista(&c["lista"]).iter().filter_map(Value::as_str).collect(); if !l.is_empty() { if c["soLista"] != false { if let Some(r) = o.iter().find(|x| !l.contains(&x.as_str())) { bail!("\"{r}\" não está na lista de {}", t(c, "nome")) } } o.sort_by_key(|x| l.iter().position(|y| y == x).unwrap_or(999)) } Ok(if o.is_empty() { Sq::Null } else { Sq::Text(if c["busca"].is_object() { json!(o.iter().map(|x| x.parse::<i64>().map_or_else(|_| json!(x), |i| json!(i))).collect::<Vec<_>>()) } else { json!(o) }.to_string()) })
}
/// Texto de um valor múltiplo para mostrar.
pub fn junta(s: &str) -> String { match serde_json::from_str::<Value>(s) { Ok(Value::Array(a)) => a.iter().map(|x| x.as_str().map_or_else(|| x.to_string(), String::from)).collect::<Vec<_>>().join("; "), _ => s.into() } }

// ---------- texto formatado ----------
static TAG: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?is)<!--.*?-->|<(script|style|iframe|object|head|title)\b.*?(</(script|style|iframe|object|head|title)\s*>|$)|<(/?)([a-z][a-z0-9]*)((?:[^>\x22']|\x22[^\x22]*\x22|'[^']*')*)>|<").unwrap());
static ATR: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r#"(?is)([a-z-]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))"#).unwrap());
/// Deixa só as marcas de texto rico conhecidas, sem eventos, scripts nem endereços perigosos.
pub fn limpa_html(s: &str) -> String {
    TAG.replace_all(s, |c: &regex::Captures| { let Some(nm) = c.get(5) else { return if &c[0] == "<" { "&lt;".into() } else { String::new() } }; let nm = nm.as_str().to_lowercase(); if !["b", "strong", "i", "em", "u", "s", "strike", "sub", "sup", "p", "div", "br", "span", "font", "ul", "ol", "li", "blockquote", "a"].contains(&nm.as_str()) { return String::new() } if &c[4] == "/" { return format!("</{nm}>") } let mut o = format!("<{nm}");
        for a in ATR.captures_iter(&c[6]) { let k = a[1].to_lowercase(); let v = (2..5).find_map(|i| a.get(i)).map_or("", |x| x.as_str()); let v = match k.as_str() { "style" => v.split(';').filter(|x| { let (p, q) = x.split_once(':').unwrap_or(("", "")); matches!(p.trim().to_lowercase().as_str(), "color" | "background-color" | "font-size" | "font-family" | "font-weight" | "font-style" | "text-align" | "text-decoration" | "text-decoration-line" | "margin-left") && !q.contains(['(', '\\']) || q.trim().starts_with("rgb") && !q.contains("url") && matches!(p.trim().to_lowercase().as_str(), "color" | "background-color") }).collect::<Vec<_>>().join(";"), "href" if v.starts_with("http://") || v.starts_with("https://") || v.starts_with("mailto:") => v.into(), "color" | "face" | "size" | "align" | "dir" => v.into(), _ => continue }; if !v.is_empty() { o += &format!(" {k}=\"{}\"", v.replace('"', "&quot;").replace('<', "&lt;")) } } o + ">" }).into_owned()
}
/// Só o texto de um HTML.
pub fn sem_html(s: &str) -> String { static B: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?i)</(p|div|li|blockquote|tr|h\d)>|<br\s*/?>").unwrap()); static T: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?s)<[^>]*>").unwrap()); static L: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?i)<li[^>]*>").unwrap()); let s = B.replace_all(s, "\n"); let s = L.replace_all(&s, "• "); T.replace_all(&s, "").replace("&nbsp;", " ").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&amp;", "&").trim_end().to_string() }

// ---------- máscara ----------
/// Confere um texto com a máscara: 0 9 # L ? A a & C, "texto" e \x; os separadores podem vir ou não.
pub fn mascara_ok(m: &str, s: &str) -> bool {
    let m = m.split(';').next().unwrap_or(""); if m.is_empty() || matches!(m.to_lowercase().as_str(), "senha" | "password") { return true } let mut r = String::from("^"); let mut c = m.chars(); let lt = |x: char, r: &mut String| { *r += &format!("(?:{})?", regex::escape(&x.to_string())) }; while let Some(x) = c.next() { match x { '0' => r += "[0-9]", '9' => r += "[0-9 ]?", '#' => r += "[0-9 +-]?", 'L' => r += r"\p{L}", '?' => r += r"\p{L}?", 'A' => r += r"[\p{L}0-9]", 'a' => r += r"[\p{L}0-9]?", '&' => r += ".", 'C' => r += ".?", '>' | '<' | '!' => {} '\\' => if let Some(y) = c.next() { lt(y, &mut r) }, '"' => for y in c.by_ref().take_while(|y| *y != '"') { lt(y, &mut r) }, x => lt(x, &mut r) } } r.push('$'); regex::Regex::new(&r).is_ok_and(|r| r.is_match(s))
}

// ---------- anexos com vários arquivos ----------
const MARCA: &[u8] = b"SOANEXO1";
/// Arquivos de um campo de anexo. Um valor antigo, com o arquivo direto, conta como um só.
pub fn arquivos(d: &[u8]) -> Vec<(String, Vec<u8>)> { if let Some(z) = d.strip_prefix(MARCA) { let Ok(mut z) = zip::ZipArchive::new(std::io::Cursor::new(z)) else { return vec![] }; (0..z.len()).filter_map(|i| { let mut f = z.by_index(i).ok()?; let mut v = vec![]; f.by_ref().take(200 << 20).read_to_end(&mut v).ok()?; Some((f.name().to_string(), v)) }).collect() } else if d.is_empty() { vec![] } else { vec![(format!("arquivo.{}", super::base::ext_de(d)), d.to_vec())] } }
pub fn empacota(v: &[(String, Vec<u8>)]) -> Result<Sq> { if v.is_empty() { return Ok(Sq::Null) } let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![])); for (n, d) in v { z.start_file(n.as_str(), zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated))?; z.write_all(d)?; } let d = z.finish()?.into_inner(); if d.len() > 100 << 20 { bail!("os anexos passam de 100 MB") } Ok(Sq::Blob([MARCA, &d].concat())) }
/// Resumo do campo de anexo para a tela: {anexo, ext, arquivos:[{nome, tam}]}.
pub fn resumo(d: &[u8]) -> Value { if d.starts_with(MARCA) { let v = arquivos(d); json!({"anexo":v.iter().map(|x| x.1.len()).sum::<usize>(),"ext":v.first().map_or("bin", |x| super::base::ext_de(&x.1)),"arquivos":v.iter().map(|x| json!({"nome":x.0,"tam":x.1.len()})).collect::<Vec<_>>()}) } else { json!({"anexo":d.len(),"ext":super::base::ext_de(d)}) } }
/// Junta um arquivo ao anexo; nome repetido ganha número.
pub fn anexa(d: Option<Vec<u8>>, nome: &str, novo: Vec<u8>) -> Result<Sq> { let mut v = d.map_or(vec![], |d| arquivos(&d)); let nome = nome.rsplit(['/', '\\']).next().unwrap_or("").trim(); if nome.is_empty() { bail!("o arquivo precisa de nome") } let (a, e) = nome.rsplit_once('.').map_or((nome, String::new()), |(a, e)| (a, format!(".{e}"))); let mut q = nome.to_string(); let mut i = 1; while v.iter().any(|x| x.0.eq_ignore_ascii_case(&q)) { i += 1; q = format!("{a} ({i}){e}") } v.push((q, novo)); empacota(&v) }

// ---------- formato personalizado ----------
/// Formato livre: seções separadas por ';' (positivo; negativo; zero; nulo), 0 # , . % "texto" para número, @ & > < para texto, letras de data.
pub fn livre(f: &str, v: &Value) -> Option<String> {
    if f.is_empty() || ["moeda", "porcento", "milhar", "fixo", "curta", "longa", "mesano", "hora", "maiusculas", "minusculas", "cientifico", "euro"].contains(&f) { return None } let mut sec = vec![String::new()]; let mut asp = false; for c in f.chars() { if c == '"' { asp = !asp } if c == ';' && !asp { sec.push(String::new()) } else { sec.last_mut().unwrap().push(c) } }
    match v { Value::Null => sec.get(3).filter(|x| !x.is_empty()).map(|x| literais(x)), Value::Number(x) => { let x = x.as_f64()?; let i = if x == 0. && sec.len() > 2 && !sec[2].is_empty() { 2 } else if x < 0. && sec.len() > 1 && !sec[1].is_empty() { 1 } else { 0 }; Some(numero_fmt(&sec[i], if i == 1 { -x } else { x })) }
        Value::String(s) => { if s.is_empty() { return sec.get(1).map(|x| literais(x)) } if super::base::data(s).is_some_and(|_| s.len() >= 10 && s.as_bytes()[4] == b'-') || s.len() >= 5 && s.as_bytes()[2] == b':' { return Some(super::funcoes::formato_data(s, f)) } Some(texto_fmt(&sec[0], s)) } _ => None }
}
fn literais(s: &str) -> String { let mut o = String::new(); let mut c = s.chars(); while let Some(x) = c.next() { match x { '"' => {} '\\' => o.extend(c.next()), x => o.push(x) } } o }
fn numero_fmt(f: &str, x: f64) -> String {
    let (mut ini, mut fim, mut mas) = (String::new(), String::new(), String::new()); let mut c = f.chars().peekable(); let mut pc = false; while let Some(x) = c.next() { let q = match x { '"' => { let mut q = String::new(); for y in c.by_ref() { if y == '"' { break } q.push(y) } q } '\\' => c.next().map_or(String::new(), String::from), '0' | '#' | ',' | '.' if fim.is_empty() => { mas.push(x); continue } '%' => { pc = true; "%".into() } x => x.to_string() }; if mas.is_empty() { ini += &q } else { fim += &q } } if mas.is_empty() { return ini + &fim } let x = if pc { x * 100. } else { x };
    // Aceita 0,00 (daqui) e 0.00 (do original): o último separador seguido de zeros ou # é o decimal.
    let p = mas.rfind([',', '.']).filter(|i| { let r = &mas[i + 1..]; mas.as_bytes()[*i] == b'.' && mas.contains(',') || r.len() != 3 || !mas.contains('#') || !mas[..*i].contains(['#']) }); let (int, dec) = p.map_or((mas.as_str(), ""), |i| (&mas[..i], &mas[i + 1..])); let casas = dec.chars().filter(|c| "0#".contains(*c)).count(); let mut s = format!("{:.casas$}", x.abs()); let obr = dec.chars().filter(|c| *c == '0').count(); if casas > obr { while s.ends_with('0') && s.len() - s.find('.').unwrap_or(0) - 1 > obr { s.pop(); } } let s = s.trim_end_matches('.'); let (i, d) = s.split_once('.').unwrap_or((s, "")); let z = int.chars().filter(|c| *c == '0').count(); let i = if i == "0" && z == 0 { String::new() } else { format!("{}{i}", "0".repeat(z.saturating_sub(i.len()))) }; let mil = int.contains([',', '.']); let mut g = String::new(); for (k, c) in i.chars().enumerate() { if mil && k > 0 && (i.len() - k) % 3 == 0 { g.push('.') } g.push(c) } format!("{}{ini}{g}{}{fim}", if x < 0. { "-" } else { "" }, if d.is_empty() { String::new() } else { format!(",{d}") })
}
fn texto_fmt(f: &str, s: &str) -> String { let (mai, min) = (f.contains('>'), f.contains('<')); let s = if mai { s.to_uppercase() } else if min { s.to_lowercase() } else { s.into() }; let f: String = f.chars().filter(|c| !"<>!".contains(*c)).collect(); if !f.contains(['@', '&']) { return if f.is_empty() { s } else { format!("{}{s}", literais(&f)) } } let v: Vec<char> = s.chars().collect(); let q = f.chars().filter(|c| "@&".contains(*c)).count(); let mut sobra = q.saturating_sub(v.len()); let mut i = 0; let mut o = String::new(); let mut c = f.chars(); while let Some(x) = c.next() { match x { '@' | '&' => if sobra > 0 { sobra -= 1; if x == '@' { o.push(' ') } } else if i < v.len() { o.push(v[i]); i += 1 }, '"' => for y in c.by_ref() { if y == '"' { break } o.push(y) }, '\\' => o.extend(c.next()), x => o.push(x) } } o.extend(&v[i.min(v.len())..]); o }
/// Regra do campo e limites como texto de SQL, para o CREATE TABLE.
pub fn padrao_auto(c: &Value) -> Option<String> { (t(c, "tipo") == "guid" && t(c, "novos") == "auto").then(|| GUID_NOVO.into()) }
pub fn aleatorio() -> i64 { use std::{collections::hash_map::RandomState, hash::{BuildHasher, Hasher}}; let x = RandomState::new().build_hasher().finish() as i32 as i64; if x == 0 { 1 } else { x } }
/// Condição sobre cada valor de um campo de vários valores.
pub fn cada_valor(campo: &str, cond: &str) -> String { format!("EXISTS(SELECT 1 FROM json_each(CASE WHEN json_valid({campo}) THEN {campo} END) AS _v WHERE {cond})") }
pub fn json_lit(v: &Value) -> String { lit(&v.to_string()) }
pub fn e_varios(c: &Value) -> bool { b(c, "varios") }
