//! YAML do editor de código: escreve e lê o tópico como texto. Cobre blocos, listas, aspas, texto em várias linhas (| e >) e coleções em uma linha; sem âncoras nem etiquetas.
use anyhow::{anyhow, bail, Result};
use serde_json::{Map, Number, Value};

fn simples(s: &str) -> bool { !s.is_empty() && s.trim() == s && !s.contains(['\n', '\t', '#', '"', '\\']) && !s.contains(": ") && !s.ends_with(':') && !s.starts_with(|c: char| "-?:,[]{}&*!|>'%@`=".contains(c)) && !matches!(s.to_ascii_lowercase().as_str(), "true" | "false" | "null" | "yes" | "no" | "on" | "off" | "~") && s.parse::<f64>().is_err() }
fn texto(s: &str) -> String { if simples(s) { s.to_owned() } else { Value::String(s.to_owned()).to_string() } }
/// Escreve em blocos, com dois espaços por nível.
pub fn escreve(v: &Value) -> String { let mut o = String::new(); bloco(v, 0, &mut o); o }
fn bloco(v: &Value, n: usize, o: &mut String) {
    let p = "  ".repeat(n);
    match v {
        Value::Object(m) if !m.is_empty() => for (k, x) in m { o.push_str(&p); o.push_str(&texto(k)); o.push(':'); valor(x, n, o) },
        Value::Array(l) if !l.is_empty() => for x in l { let mut b = String::new(); match x { Value::Object(m) if !m.is_empty() => { bloco(x, n + 1, &mut b); o.push_str(&p); o.push_str("- "); o.push_str(b.trim_start_matches(' ')) } _ => { o.push_str(&p); o.push('-'); valor(x, n, o) } } },
        x => { o.push_str(&p); o.push_str(&solto(x)); o.push('\n') }
    }
}
fn solto(v: &Value) -> String { match v { Value::String(s) => texto(s), Value::Object(_) => "{}".into(), Value::Array(_) => "[]".into(), v => v.to_string() } }
fn valor(x: &Value, n: usize, o: &mut String) { match x { Value::Object(m) if !m.is_empty() => { o.push('\n'); bloco(x, n + 1, o) } Value::Array(l) if !l.is_empty() => { o.push('\n'); bloco(x, n + 1, o) } Value::String(s) if s.contains('\n') && !s.starts_with([' ', '\n']) && !s.contains(['\r', '\t']) && !s.lines().any(|l| l.ends_with(' ')) => { let fim = s.len() - s.trim_end_matches('\n').len(); o.push_str(match fim { 0 => " |-\n", 1 => " |\n", _ => " |+\n" }); let p = "  ".repeat(n + 1); for l in s.strip_suffix('\n').unwrap_or(s).split('\n') { if !l.is_empty() { o.push_str(&p); o.push_str(l) } o.push('\n') } } x => { o.push(' '); o.push_str(&solto(x)); o.push('\n') } } }

struct L<'a> { n: usize, ind: usize, t: &'a str }
struct Le<'a> { l: Vec<L<'a>>, crua: Vec<&'a str>, i: usize }
/// Tira o comentário do fim da linha, respeitando aspas.
fn sem_coment(s: &str) -> &str { let b = s.as_bytes(); let (mut a, mut i) = (0u8, 0); while i < b.len() { match b[i] { b'\\' if a == b'"' => i += 1, c @ (b'"' | b'\'') if a == 0 && (i == 0 || b" [{,:".contains(&b[i - 1])) => a = c, c if a != 0 && c == a => a = 0, b'#' if a == 0 && (i == 0 || b[i - 1] == b' ') => return s[..i].trim_end(), _ => {} } i += 1 } s.trim_end() }
pub fn ler(s: &str) -> Result<Value> {
    if s.len() > 4 << 20 { bail!("texto grande demais") } let crua: Vec<&str> = s.lines().collect(); let mut l = vec![]; for (n, c) in crua.iter().enumerate() { let t = c.trim_start_matches(' '); if t.starts_with('\t') { bail!("linha {}: use espaços, não tabulação, no começo da linha", n + 1) } let u = sem_coment(t); if u.is_empty() || u == "---" || u == "..." { continue } l.push(L { n, ind: c.len() - t.len(), t: u }) }
    if l.is_empty() { return Ok(Value::Null) } let mut e = Le { l, crua, i: 0 }; let ind = e.l[0].ind; let v = e.no(ind, 0)?; if let Some(x) = e.l.get(e.i) { bail!("linha {}: recuo ou texto inesperado", x.n + 1) } Ok(v)
}
/// Chave e resto de "chave: valor".
fn chave(t: &str) -> Option<(String, &str)> { if t.starts_with(['"', '\'']) { let q = t.as_bytes()[0] as char; let mut i = 1; let b = t.as_bytes(); while i < b.len() { if b[i] == b'\\' && q == '"' { i += 2; continue } if b[i] as char == q { break } i += 1 } let r = t.get(i + 1..)?.trim_start().strip_prefix(':')?; if !r.is_empty() && !r.starts_with(' ') { return None } let k = escalar(&t[..=i]).ok()?; return Some((k.as_str()?.to_owned(), r.trim())) } if t.starts_with(['[', '{']) { return None } if let Some(k) = t.strip_suffix(':') { if !k.contains(": ") { return Some((k.trim().to_owned(), "")) } } t.split_once(": ").map(|(k, v)| (k.trim().to_owned(), v.trim())) }
impl Le<'_> {
    fn no(&mut self, ind: usize, prof: usize) -> Result<Value> {
        if prof > 80 { bail!("níveis demais no texto") } let x = &self.l[self.i]; let (t, n) = (x.t, x.n + 1); if t == "-" || t.starts_with("- ") { return self.lista(ind, prof) } if chave(t).is_some() { return self.mapa(ind, prof) } self.i += 1; self.valor(t, n, ind, prof)
    }
    fn lista(&mut self, ind: usize, prof: usize) -> Result<Value> {
        let mut o = vec![]; while let Some(x) = self.l.get(self.i) { if x.ind != ind || !(x.t == "-" || x.t.starts_with("- ")) { if x.ind > ind { bail!("linha {}: recuo inesperado", x.n + 1) } break } let r = x.t[1..].trim_start(); let n = x.n + 1; if r.is_empty() { self.i += 1; o.push(self.dentro(ind, prof, false)?); continue } let novo = ind + (x.t.len() - r.len()); if chave(r).is_some() || r.starts_with("- ") { self.l[self.i].ind = novo; self.l[self.i].t = r; o.push(self.no(novo, prof + 1)?) } else { self.i += 1; o.push(self.valor(r, n, ind, prof)?) } } Ok(Value::Array(o))
    }
    fn mapa(&mut self, ind: usize, prof: usize) -> Result<Value> {
        let mut o = Map::new(); while let Some(x) = self.l.get(self.i) { if x.ind != ind { if x.ind > ind { bail!("linha {}: recuo inesperado", x.n + 1) } break } if x.t.starts_with("- ") || x.t == "-" { break } let (t, n) = (x.t, x.n + 1); let (k, v) = chave(t).ok_or_else(|| anyhow!("linha {n}: esperava 'chave: valor'"))?; if o.contains_key(&k) { bail!("linha {n}: a chave '{k}' está repetida") } self.i += 1; let v = if v.is_empty() { self.dentro(ind, prof, true)? } else { self.valor(v, n, ind, prof)? }; o.insert(k, v); } Ok(Value::Object(o))
    }
    /// Bloco com recuo maior; lista no mesmo recuo da chave também vale.
    fn dentro(&mut self, ind: usize, prof: usize, chave_: bool) -> Result<Value> { match self.l.get(self.i) { Some(x) if x.ind > ind || chave_ && x.ind == ind && (x.t == "-" || x.t.starts_with("- ")) => { let i = x.ind; self.no(i, prof + 1) } _ => Ok(Value::Null) } }
    fn valor(&mut self, t: &str, n: usize, ind: usize, prof: usize) -> Result<Value> {
        if matches!(t.as_bytes()[0], b'|' | b'>') && t.len() <= 3 && t[1..].bytes().all(|c| c == b'-' || c == b'+' || c.is_ascii_digit()) {
            let mut ls: Vec<&str> = vec![]; let mut rec = None; let mut k = n; while k < self.crua.len() { let c = self.crua[k]; let r = c.len() - c.trim_start_matches(' ').len(); if c.trim().is_empty() { ls.push(""); k += 1; continue } let m = *rec.get_or_insert(r); if r <= ind && !(ind == 0 && prof == 0 && r > 0) || r < m { break } ls.push(&c[m..]); k += 1 } while self.l.get(self.i).is_some_and(|x| x.n < k) { self.i += 1 }
            let vz = ls.iter().rev().take_while(|x| x.is_empty()).count(); let corpo = &ls[..ls.len() - vz]; let mut s = if t.starts_with('|') { corpo.join("\n") } else { let mut s = String::new(); for (i, x) in corpo.iter().enumerate() { if i > 0 { s.push(if x.is_empty() || corpo[i - 1].is_empty() { '\n' } else { ' ' }) } s.push_str(x) } s }; if t.contains('+') { s.push_str(&"\n".repeat(vz + 1)) } else if !t.contains('-') && !s.is_empty() { s.push('\n') } return Ok(Value::String(s))
        }
        let mut t = t.to_owned(); if t.starts_with(['[', '{']) { while !fechado(&t) { let Some(x) = self.l.get(self.i) else { bail!("linha {n}: falta fechar a lista ou o registro") }; t.push(' '); t.push_str(x.t); self.i += 1 } let c: Vec<char> = t.chars().collect(); let mut i = 0; let v = fluxo(&c, &mut i, 0).map_err(|e| anyhow!("linha {n}: {e}"))?; pula(&c, &mut i); if i < c.len() { bail!("linha {n}: sobrou texto depois do valor") } return Ok(v) }
        if !t.starts_with(['"', '\'']) { while let Some(x) = self.l.get(self.i).filter(|x| x.ind > ind) { if chave(x.t).is_some() { bail!("linha {}: recuo inesperado", x.n + 1) } t.push(' '); t.push_str(x.t); self.i += 1 } } escalar(&t).map_err(|e| anyhow!("linha {n}: {e}"))
    }
}
fn fechado(t: &str) -> bool { let (mut n, mut a) = (0i32, ' '); let mut v = t.chars(); while let Some(c) = v.next() { match c { '\\' if a == '"' => { v.next(); } '"' | '\'' if a == ' ' => a = c, c if c == a => a = ' ', '[' | '{' if a == ' ' => n += 1, ']' | '}' if a == ' ' => n -= 1, _ => {} } } n <= 0 }
fn pula(c: &[char], i: &mut usize) { while c.get(*i).is_some_and(|x| x.is_whitespace()) { *i += 1 } }
fn fluxo(c: &[char], i: &mut usize, prof: usize) -> Result<Value> {
    if prof > 80 { bail!("níveis demais") } pula(c, i); match c.get(*i) {
        Some('[') => { *i += 1; let mut o = vec![]; loop { pula(c, i); match c.get(*i) { Some(']') => { *i += 1; return Ok(Value::Array(o)) } Some(',') => *i += 1, None => bail!("falta ']'"), _ => o.push(fluxo(c, i, prof + 1)?) } } }
        Some('{') => { *i += 1; let mut o = Map::new(); loop { pula(c, i); match c.get(*i) { Some('}') => { *i += 1; return Ok(Value::Object(o)) } Some(',') => *i += 1, None => bail!("falta '}}'"), _ => { let k = pedaco(c, i, ":")?; let k = escalar(&k)?; pula(c, i); if c.get(*i) != Some(&':') { bail!("falta ':' depois de uma chave") } *i += 1; pula(c, i); let v = if matches!(c.get(*i), Some(',' | '}')) { Value::Null } else { fluxo(c, i, prof + 1)? }; o.insert(match k { Value::String(s) => s, k => k.to_string() }, v); } } } }
        Some(_) => escalar(&pedaco(c, i, "")?), None => bail!("falta um valor") }
}
fn pedaco(c: &[char], i: &mut usize, para: &str) -> Result<String> { let a = *i; if let Some(q @ ('"' | '\'')) = c.get(a).copied() { *i += 1; while let Some(x) = c.get(*i) { if *x == '\\' && q == '"' { *i += 2; continue } *i += 1; if *x == q { if q == '\'' && c.get(*i) == Some(&'\'') { *i += 1; continue } return Ok(c[a..*i].iter().collect()) } } bail!("faltou fechar as aspas") } while let Some(x) = c.get(*i) { if ",]}".contains(*x) || para.contains(*x) { break } *i += 1 } Ok(c[a..*i].iter().collect::<String>().trim().to_owned()) }
fn escalar(t: &str) -> Result<Value> {
    let t = t.trim(); if t.starts_with('"') { return serde_json::from_str::<String>(&t.replace('\t', "\\t")).map(Value::String).map_err(|_| anyhow!("texto entre aspas mal formado")) } if t.starts_with('\'') { return t.strip_prefix('\'').and_then(|x| x.strip_suffix('\'')).filter(|_| t.len() > 1).map(|x| Value::String(x.replace("''", "'"))).ok_or_else(|| anyhow!("faltou fechar as aspas")) } if t.starts_with(['&', '*', '!']) { bail!("âncoras e etiquetas do YAML não são aceitas") }
    Ok(match t { "" | "~" | "null" => Value::Null, "true" => Value::Bool(true), "false" => Value::Bool(false), _ => if let Ok(i) = t.parse::<i64>() { Value::from(i) } else if t.starts_with(|c: char| c.is_ascii_digit() || c == '-') { t.parse::<f64>().ok().and_then(Number::from_f64).map(Value::Number).unwrap_or_else(|| Value::String(t.into())) } else { Value::String(t.into()) } })
}

#[cfg(test)]
mod t {
    use super::*;
    use serde_json::json;
    #[test]
    fn vai_e_volta() {
        let v = json!({"nome": "Troca: de produto", "ativo": true, "n": 1.5, "vazio": null, "l": [], "m": {}, "gatilho": {"tipo": "frases", "frases": ["quero trocar", "- traço", "sim", "true", "12", "a # b", "é: isto"]}, "nos": [{"tipo": "mensagem", "params": {"texto": "Olá {nome}\n  recuo\n\nfim", "x": "termina\n", "y": "=If(a = 1, \"b\", \"c\")"}}, {"ramos": [{"acoes": [1, [2, 3], "z"]}]}]});
        let s = escreve(&v); assert_eq!(ler(&s).unwrap(), v, "{s}"); assert_eq!(ler("a: 1 # nota\nb:\n- x\n- y: 2\n  z: 'it''s'\nc: [1, {k: v}, \"a,b\"]\nd: >-\n  um\n  dois\ne: texto\n  seguido").unwrap(), json!({"a": 1, "b": ["x", {"y": 2, "z": "it's"}], "c": [1, {"k": "v"}, "a,b"], "d": "um dois", "e": "texto seguido"}));
        for (s, m) in [("a: 1\n  b: 2", "recuo"), ("a: 1\na: 2", "repetida"), ("a: [1, 2", "fechar"), ("a: \"x", "aspas"), ("a:\n\tb: 1", "tabulação"), ("a: &x 1", "âncoras"), ("a:\n  - 1\n b: 2", "linha 3")] { let e = ler(s).unwrap_err().to_string(); assert!(e.contains(m), "{s}: {e}") }
    }
}
