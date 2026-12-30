//! AutoCorreção de nome: quem usa um objeto ou campo renomeado passa a usar o nome novo. E as datas dos objetos.
use super::base::{self, id};
use crate::comum::t;
use anyhow::Result;
use rusqlite::Connection;
use serde_json::{json, Value};

/// Textos para gente ler: nunca mudam com a troca de nome.
const HUMANOS: &[&str] = &["txt", "titulo", "legenda", "descricao", "tipo", "id", "codigo", "subtitulo", "tag", "marca", "html"];
/// Textos com expressão ou SQL.
const EXPRESSOES: &[&str] = &["sql", "texto", "expr", "se", "filtro", "onde", "padrao", "pad", "regra", "crit", "criterios", "ordenar", "a", "b"];
/// Troca [Antigo], "Antigo" e a palavra solta, pulando o que está entre aspas simples.
pub fn troca_texto(s: &str, de: &str, para: &str) -> String {
    let e = regex::escape(de); let solta = de.chars().all(|c| c.is_alphanumeric() || c == '_') && !de.chars().next().is_some_and(|c| c.is_ascii_digit());
    let re = regex::RegexBuilder::new(&format!("'(?:[^']|'')*'|(?P<c>\\[{e}\\])|(?P<a>\"{e}\"){}", if solta { format!("|(?P<p>\\b{e}\\b)") } else { String::new() })).case_insensitive(true).build(); let Ok(re) = re else { return s.into() };
    let simples = para.chars().all(|c| c.is_alphanumeric() || c == '_'); let mut o = String::with_capacity(s.len()); let mut ult = 0; for m in re.captures_iter(s) { let z = m.get(0).unwrap(); o += &s[ult..z.start()]; ult = z.end(); if m.name("c").is_some() { o += &format!("[{para}]") } else if m.name("a").is_some() { o += &id(para) } else if m.name("p").is_some() && !s[z.end()..].trim_start().starts_with('(') { if simples { o += para } else { o += &format!("[{para}]") } } else { o += z.as_str() } } o + &s[ult..]
}
fn anda(v: &mut Value, chave: &str, campo: bool, tabs: bool, de: &str, para: &str, conta: &mut usize) { match v {
    Value::String(s) => { if HUMANOS.contains(&chave) { return } if s.eq_ignore_ascii_case(de) { let vale = if campo { !matches!(chave, "fonte" | "tabela" | "form" | "relatorio" | "objeto" | "nome") } else { !matches!(chave, "campo" | "chave" | "mostra" | "cat" | "leg" | "val") && (chave != "nome" || tabs) }; if vale { *s = para.into(); *conta += 1 } return } if s.starts_with('=') || EXPRESSOES.contains(&chave) || (chave == "campo" && s.contains(['(', '.', '['])) || chave == "fonte" && base::eh_select(s) { let n = troca_texto(s, de, para); if n != *s { *s = n; *conta += 1 } } else if campo && matches!(chave, "pai" | "filho") && s.contains(';') { let n = s.split(';').map(|x| if x.trim().eq_ignore_ascii_case(de) { para } else { x.trim() }).collect::<Vec<_>>().join(";"); if n != *s { *s = n; *conta += 1 } } }
    Value::Array(a) => for x in a { anda(x, chave, campo, tabs || chave == "tabelas", de, para, conta) },
    Value::Object(m) => { if campo { for k in ["props", "folha"] { if let Some(Value::Object(z)) = m.get_mut(k) { for w in ["w", "al"] { if let Some(Value::Object(q)) = z.get_mut(w) { if let Some(x) = q.remove(de) { q.insert(para.into(), x); } } } } } } let ch = chave == "tabelas"; for (k, x) in m.iter_mut() { anda(x, k, campo, ch || tabs && k == "nome", de, para, conta) } }
    _ => {} } }
fn cita(v: &Value, nm: &str) -> bool { let mut z = v.clone(); let mut n = 0; anda(&mut z, "", false, false, nm, "\u{1}", &mut n); n > 0 }
/// Propaga a troca de nome. `campo`: Some(tabela) quando o que mudou foi um campo dela. Devolve os objetos mudados.
pub fn propaga(c: &Connection, tipo: &str, campo: Option<&str>, de: &str, para: &str) -> Result<Vec<String>> {
    let op = base::objeto(c, "meta", "opcoes")?.map(|x| x.1).unwrap_or(json!({})); if de == para || para.is_empty() || op["rastreiaNome"] == false || op["corrigeNome"] == false { return Ok(vec![]) }
    // Quem depende da tabela, direto ou por meio de uma consulta.
    let mut alvo: Vec<String> = campo.iter().map(|x| x.to_string()).collect(); let cons = base::objetos(c, "consulta")?; if campo.is_some() { loop { let antes = alvo.len(); for (n, d) in &cons { if !alvo.iter().any(|a| a.eq_ignore_ascii_case(n)) && alvo.iter().any(|a| cita(d, a)) { alvo.push(n.clone()) } } if alvo.len() == antes { break } } }
    let mut o = vec![]; for tp in ["consulta", "formulario", "relatorio", "macro", "tabela", "meta"] { for (n, mut d) in base::objetos(c, tp)? { if let Some(tb) = campo { let dele = tp == "tabela" && n.eq_ignore_ascii_case(tb); if !dele && !alvo.iter().any(|a| cita(&d, a)) { continue } } let mut m = 0; if tp == "meta" { if n == "opcoes" && campo.is_none() { let i = format!("{tipo}:"); if t(&d, "inicial").strip_prefix(&i).is_some_and(|x| x.eq_ignore_ascii_case(de)) { d["inicial"] = json!(format!("{tipo}:{para}")); m = 1 } for k in ["ocultos"] { for x in d[k].as_array_mut().into_iter().flatten() { if x.as_str().is_some_and(|x| x.eq_ignore_ascii_case(&format!("{tipo}:{de}"))) { *x = json!(format!("{tipo}:{para}")); m = 1 } } } } } else { anda(&mut d, "", campo.is_some(), false, de, para, &mut m) } if m > 0 { base::poe_objeto(c, tp, &n, &d)?; o.push(format!("{tp}:{n}")); if op["registraNome"] == true && tp != "meta" { c.execute_batch("CREATE TABLE IF NOT EXISTS \"Log de AutoCorreção de Nome\"(Tipo TEXT, Objeto TEXT, Antigo TEXT, Novo TEXT, Mudanças INTEGER, Quando TEXT)")?; c.execute("INSERT INTO \"Log de AutoCorreção de Nome\" VALUES(?,?,?,?,?,datetime('now','localtime'))", rusqlite::params![tp, n, de, para, m as i64])?; } } } }
    if o.iter().any(|x| x.starts_with("consulta:")) || tipo == "tabela" { let _ = base::visoes(c); } Ok(o)
}
/// Quando cada objeto foi criado e mudado: "tipo:nome" → (criado, mudado).
pub fn datas(c: &Connection) -> std::collections::HashMap<String, (Value, Value)> { let le = |s: &str| -> rusqlite::Result<Vec<(String, (Value, Value))>> { c.prepare(s)?.query_map([], |r| Ok((format!("{}:{}", r.get::<_, String>(0)?, r.get::<_, String>(1)?), (json!(r.get::<_, Option<String>>(2)?), json!(r.get::<_, Option<String>>(3)?)))))?.collect() }; le("SELECT tipo, nome, criado, mudado FROM _so_objetos").or_else(|_| le("SELECT tipo, nome, mudado, mudado FROM _so_objetos")).unwrap_or_default().into_iter().collect() }

#[cfg(test)]
mod testes { use super::*;
    #[test] fn texto() { assert_eq!(troca_texto("SELECT Nome, 'Nome' FROM [Nome] WHERE \"nome\" = NomeCompleto", "Nome", "Nome todo"), "SELECT [Nome todo], 'Nome' FROM [Nome todo] WHERE \"Nome todo\" = NomeCompleto"); }
}
