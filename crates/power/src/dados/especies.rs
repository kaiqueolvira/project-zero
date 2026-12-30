//! Formatos especiais de coluna: duração, fuso, idioma, inteiro grande, ponto flutuante e área de texto.
use super::banco::norm;
use crate::{bi::tabela::ler_num, txt};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use std::sync::LazyLock;

/// A mesma lista que a tela usa.
static LISTAS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../ui/comum/especies.json")).expect("especies.json"));
/// (espécie, tipo de base).
pub const ESPECIES: &[(&str, &str)] = &[("duracao", "inteiro"), ("fuso", "inteiro"), ("idioma", "inteiro"), ("grande", "inteiro"), ("flutuante", "decimal"), ("area", "texto"), ("json", "longo")];
/// Duração escrita → minutos. Aceita "90", "1,5 h", "2 dias", "1 hora e 30 minutos".
pub fn minutos(s: &str) -> Option<i64> {
    let s = norm(s.trim()); if let Some(n) = ler_num(&s, true) { return Some(n.round() as i64) } let mut t = 0.0; let mut n = String::new(); let mut p = String::new(); let mut achou = false;
    let mut fecha = |n: &mut String, p: &mut String| -> Option<()> { if n.is_empty() && p.is_empty() { return Some(()) } let k = match p.as_str() { "m" | "min" | "mins" | "minuto" | "minutos" => 1.0, "h" | "hr" | "hrs" | "hora" | "horas" => 60.0, "d" | "dia" | "dias" => 1440.0, "sem" | "semana" | "semanas" => 10080.0, _ => return None }; t += n.replace(',', ".").parse::<f64>().ok()? * k; achou = true; n.clear(); p.clear(); Some(()) };
    for c in s.split(" e ").collect::<Vec<_>>().join(" ").chars() { if c.is_ascii_digit() || c == ',' || c == '.' { if !p.is_empty() { fecha(&mut n, &mut p)? } n.push(c) } else if c.is_alphabetic() { p.push(c) } else if !c.is_whitespace() { return None } }
    fecha(&mut n, &mut p)?; achou.then(|| t.round() as i64)
}
/// Minutos por extenso, na maior unidade que não estica as casas.
pub fn por_extenso(m: i64) -> String { let f = |x: f64, a: &str| { let t = format!("{:.2}", x); let t = t.trim_end_matches('0').trim_end_matches('.').replace('.', ","); format!("{t} {a}{}", if x == 1.0 { "" } else { "s" }) }; let a = m.abs(); if a >= 1440 && a % 144 == 0 { f(m as f64 / 1440.0, "dia") } else if a >= 60 && a % 6 == 0 { f(m as f64 / 60.0, "hora") } else { f(m as f64, "minuto") } }
/// Valor recebido → valor no tipo de base.
pub fn le(c: &Value, v: &Value) -> Result<Value> {
    let r = txt(c, "rotulo"); let s = v.as_str().map(str::trim); Ok(match txt(c, "especie") {
        "duracao" => { let n = match s { Some(s) => minutos(s).ok_or_else(|| anyhow!("{r}: '{s}' não é uma duração. Ex.: 30 minutos, 1,5 horas, 2 dias"))?, None => return Ok(v.clone()) }; json!(n) }
        "grande" => match s { Some(s) => json!(s.replace('.', "").parse::<i64>().map_err(|_| anyhow!("{r}: '{s}' não é um inteiro de até 9.223.372.036.854.775.807"))?), None => match v.as_i64() { Some(_) => v.clone(), None => bail!("{r}: {v} não é um inteiro de até 9.223.372.036.854.775.807") } },
        e @ ("fuso" | "idioma") => { let l = LISTAS[e].as_array().map(Vec::as_slice).unwrap_or(&[]); let cod = v.as_i64().or_else(|| s.and_then(|s| s.parse().ok())); l.iter().find(|x| match cod { Some(k) => x[0] == k, None => s.is_some_and(|s| norm(s) == norm(x[1].as_str().unwrap_or(""))) }).map(|x| x[0].clone()).ok_or_else(|| anyhow!("{r}: {} desconhecido: {v}", if e == "fuso" { "fuso horário" } else { "idioma" }))? }
        "json" => { let j: Value = match s { Some(s) => serde_json::from_str(s).map_err(|e| anyhow!("{r}: não é um JSON válido ({e})"))?, None => v.clone() }; if !j.is_object() && !j.is_array() { bail!("{r}: o JSON precisa ser um objeto ou uma lista") } json!(j.to_string()) }
        _ => v.clone(),
    })
}
/// Texto do valor; None quando a espécie não muda a exibição.
pub fn texto(c: &Value, x: &Value) -> Option<String> { let n = x.as_i64()?; match txt(c, "especie") { "duracao" => Some(por_extenso(n)), "grande" => Some(n.to_string()), e @ ("fuso" | "idioma") => LISTAS[e].as_array()?.iter().find(|x| x[0] == n).and_then(|x| x[1].as_str()).map(str::to_owned), _ => None } }
/// Confere a espécie de uma coluna nova ou alterada.
pub fn confere(o: &Value, velha: Option<&Value>) -> Result<()> {
    let e = txt(o, "especie"); if let Some(v) = velha { if txt(v, "especie") != e && !(txt(o, "tipo") == "texto") { bail!("o formato de '{}' não muda depois de criada", txt(o, "rotulo")) } } if e.is_empty() { return Ok(()) }
    let b = ESPECIES.iter().find(|x| x.0 == e).ok_or_else(|| anyhow!("formato desconhecido: {e}. Use {}", ESPECIES.iter().map(|x| x.0).collect::<Vec<_>>().join(", ")))?.1; if b != txt(o, "tipo") { bail!("o formato '{e}' é do tipo {b}") }
    if e == "flutuante" && o["casas"].as_i64().unwrap_or(2) > 5 { bail!("ponto flutuante aceita até 5 casas") } if matches!(e, "fuso" | "idioma") && (!o["min"].is_null() || !o["max"].is_null()) { bail!("fuso e idioma não têm mínimo nem máximo") } Ok(())
}

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn duracao() { for (s, m) in [("90", 90), ("1,5 h", 90), ("1.5 horas", 90), ("2 dias", 2880), ("1 hora e 30 minutos", 90), ("30min", 30), ("1h30m", 90)] { assert_eq!(minutos(s), Some(m), "{s}") } for s in ["abc", "2 luas", ""] { assert_eq!(minutos(s), None, "{s}") } assert_eq!(por_extenso(1), "1 minuto"); assert_eq!(por_extenso(90), "1,5 horas"); assert_eq!(por_extenso(1440), "1 dia"); assert_eq!(por_extenso(47), "47 minutos"); assert_eq!(por_extenso(2160), "1,5 dias"); }
}
