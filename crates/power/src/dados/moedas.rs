//! Moedas: cadastro com câmbio, moeda por registro e o valor na moeda base.
use super::banco::{coluna, lista, Bd, Def};
use crate::{fmt, bi::tabela::de_js, txt};
use anyhow::{anyhow, bail, Result};
use rusqlite::types::Value as S;
use serde_json::{json, Map, Value};
use so_core::Ctx;

/// {moedas:[{codigo,nome,simbolo,casas,taxa,ativa}], base, minha, casas_geral}
pub fn todas(b: &Bd) -> Result<Value> { Ok(b.config("moedas")?.unwrap_or_else(|| json!({"moedas": [{"codigo": "BRL", "nome": "Real", "simbolo": "R$", "casas": 2, "taxa": 1.0, "ativa": true}], "base": "BRL", "minha": "", "casas_geral": 2}))) }
pub fn opcoes(b: &Bd) -> Result<Vec<Value>> { Ok(lista(&todas(b)?, "moedas").iter().map(|m| { let mut o = json!({"valor": m["codigo"], "rotulo": m["nome"], "simbolo": m["simbolo"]}); if m["ativa"] == false { o["oculta"] = json!(true) } o }).collect()) }
fn acha<'a>(t: &'a Value, c: &str) -> Option<&'a Value> { lista(t, "moedas").iter().find(|m| txt(m, "codigo") == c) }
fn casas(t: &Value, c: &Value, m: &Value) -> i64 { match txt(c, "precisao") { "moeda" => m["casas"].as_i64().unwrap_or(2), "geral" => t["casas_geral"].as_i64().unwrap_or(2), _ => c["casas"].as_i64().unwrap_or(2) } }
fn arred(v: f64, n: i64) -> f64 { let k = 10f64.powi(n as i32); (v * k * (1.0 + f64::EPSILON)).round() / k }
fn da_linha(d: &Def) -> Option<&str> { lista(d, "colunas").iter().find(|c| txt(c, "conjunto") == "moedas").map(|c| txt(c, "nome")) }
/// Texto de uma coluna de moeda com o símbolo e as casas certos; None deixa o formato comum.
pub fn texto(t: &Value, d: &Def, c: &Value, r: &Map<String, Value>) -> Option<String> {
    if txt(c, "tipo") != "moeda" || !txt(c, "formato").is_empty() { return None } let base = acha(t, txt(t, "base"))?; let m = if c["moedas"] == true { da_linha(d).and_then(|n| r.get(n)).and_then(Value::as_str).and_then(|k| acha(t, k)).unwrap_or(base) } else { base };
    let n = casas(t, c, m); Some(super::ajustes::moeda(txt(m, "simbolo"), txt(m, "codigo"), fmt::formatar(&de_js(r.get(txt(c, "nome"))?, false), &format!("#,##0{}{}", if n > 0 { "." } else { "" }, "0".repeat(n as usize)))))
}
/// A primeira coluna com câmbio traz a moeda e a taxa do registro; cada uma traz o valor na moeda base.
pub fn prepara(b: &Bd, d: &mut Def, c: &Value) -> Result<()> {
    if c["moedas"] != true { return Ok(()) } let mut novas = vec![]; let tem = |d: &Def, n: &str| lista(d, "colunas").iter().any(|c| txt(c, "nome") == n);
    if da_linha(d).is_none() { let n = if tem(d, "moeda") { "moeda_registro" } else { "moeda" }; novas.push(json!({"nome": n, "rotulo": "Moeda", "tipo": "escolha", "conjunto": "moedas", "opcoes": null})) }
    if !tem(d, "taxa_cambio") { novas.push(json!({"nome": "taxa_cambio", "rotulo": "Taxa de câmbio", "tipo": "decimal", "casas": 10, "formato": "#,##0.##########", "auto": true})) }
    let nb = format!("{}_base", txt(c, "nome")); if !tem(d, &nb) { novas.push(json!({"nome": nb, "rotulo": format!("{} (moeda base)", txt(c, "rotulo")), "tipo": "moeda", "casas": 4, "auto": true, "precisao": "geral"})) }
    let t = txt(d, "nome").to_owned(); for n in novas { if tem(d, txt(&n, "nome")) { bail!("a tabela já tem a coluna '{}'", txt(&n, "nome")) } b.cria_coluna_sql(&t, &n)?; super::arr(d, "colunas").push(n) }
    // quem já tinha valor passa a valer na moeda base
    let base = txt(&todas(b)?, "base").to_owned(); if let Some(n) = da_linha(d) { b.c.execute(&format!("UPDATE t_{t} SET c_{n} = COALESCE(c_{n}, ?), c_taxa_cambio = COALESCE(c_taxa_cambio, 1), c_{nb} = COALESCE(c_{nb}, c_{} / COALESCE(c_taxa_cambio, 1))", txt(c, "nome")), [base])?; } Ok(())
}
/// Na gravação: moeda do registro, taxa do dia e valores na base (valor ÷ taxa).
pub fn aplica(b: &Bd, d: &Def, velho: bool, novo: &mut Map<String, Value>, mexeu: &mut Vec<String>) -> Result<()> {
    let cs: Vec<&Value> = lista(d, "colunas").iter().filter(|c| c["moedas"] == true).collect(); let Some(n) = da_linha(d).filter(|_| !cs.is_empty()) else { return Ok(()) };
    if velho && !mexeu.iter().any(|m| m == n || cs.iter().any(|c| txt(c, "nome") == m)) { return Ok(()) }
    let t = todas(b)?; let cod = match b.converte(coluna(d, n)?, novo.get(n).unwrap_or(&Value::Null))? { S::Text(c) => c, _ => { let m = txt(&t, "minha"); if m.is_empty() { txt(&t, "base") } else { m }.to_owned() } }; let m = acha(&t, &cod).ok_or_else(|| anyhow!("moeda desconhecida: {cod}"))?; let taxa = m["taxa"].as_f64().filter(|x| *x > 0.0).unwrap_or(1.0);
    let mut poe = |k: &str, v: Value| { novo.insert(k.into(), v); if !mexeu.iter().any(|x| x == k) { mexeu.push(k.into()) } }; poe(n, json!(cod)); poe("taxa_cambio", json!(taxa));
    let vals: Vec<(String, Option<f64>, i64)> = cs.iter().map(|c| { let k = txt(c, "nome"); let v = match b.converte(c, novo.get(k).unwrap_or(&Value::Null))? { S::Real(x) => Some(novo.get(k).and_then(Value::as_f64).unwrap_or(x)), S::Integer(i) => Some(i as f64), _ => None }; Ok((k.to_owned(), v, casas(&t, c, m))) }).collect::<Result<_>>()?;
    let mut poe = |k: &str, v: Value| { novo.insert(k.into(), v); if !mexeu.iter().any(|x| x == k) { mexeu.push(k.into()) } }; for (k, v, n) in vals { poe(&k, json!(v.map(|v| arred(v, n)))); poe(&format!("{k}_base"), json!(v.map(|v| arred(arred(v, n) / taxa, 4)))) } Ok(())
}
pub fn salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let velho = todas(&b)?; let mut l: Vec<Value> = vec![]; let base = { let x = txt(a, "base"); if x.is_empty() { txt(&velho, "base") } else { x } }.trim().to_uppercase();
    for m in lista(a, "moedas") { let cod = txt(m, "codigo").trim().to_uppercase(); if cod.len() != 3 || !cod.chars().all(|c| c.is_ascii_alphabetic()) { bail!("o código da moeda tem 3 letras: '{cod}'") } if l.iter().any(|x| txt(x, "codigo") == cod) { bail!("moeda repetida: {cod}") } let nome = txt(m, "nome").trim(); if nome.is_empty() { bail!("{cod}: falta o nome") } let ca = m["casas"].as_i64().unwrap_or(2); if !(0..=4).contains(&ca) { bail!("{cod}: a precisão vai de 0 a 4 casas") }
        let tx = if cod == base { 1.0 } else { m["taxa"].as_f64().unwrap_or(0.0) }; if tx <= 0.0 || tx > 1e11 { bail!("{cod}: a taxa precisa ser maior que zero") } let s = txt(m, "simbolo").trim(); l.push(json!({"codigo": cod, "nome": nome, "simbolo": if s.is_empty() { cod.as_str() } else { s }, "casas": ca, "taxa": tx, "ativa": m["ativa"] != false})) }
    if !l.iter().any(|m| m["codigo"] == base && m["ativa"] == true) { bail!("a moeda base precisa estar na lista e ativa") } let minha = txt(a, "minha").to_uppercase(); if !minha.is_empty() && !l.iter().any(|m| m["codigo"] == minha && m["ativa"] == true) { bail!("a sua moeda precisa estar na lista e ativa") } let g = a["casas_geral"].as_i64().unwrap_or(2); if !(0..=4).contains(&g) { bail!("a precisão geral vai de 0 a 4 casas") }
    let defs = b.defs()?; for d in defs.iter() { if let Some(n) = da_linha(d) { if base != txt(&velho, "base") { bail!("a moeda base não muda depois que uma tabela usa câmbio ({})", txt(d, "plural")) } let mut q = b.c.prepare(&format!("SELECT DISTINCT c_{n} FROM t_{} WHERE c_{n} IS NOT NULL", txt(d, "nome")))?; for u in q.query_map([], |r| r.get::<_, String>(0))? { let u = u?; if !l.iter().any(|m| m["codigo"] == u) { bail!("{u} está em uso em {}; desative em vez de tirar", txt(d, "plural")) } } } }
    let o = json!({"moedas": l, "base": base, "minha": minha, "casas_geral": g}); b.grava_config("moedas", &o)?; Ok(o)
}
