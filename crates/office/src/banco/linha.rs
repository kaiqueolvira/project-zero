//! Argumentos da linha de comando do Access: banco /ro /excl /x Macro /cmd texto /pwd senha /compact [destino] /repair /convert destino /nostartup /runtime.
use anyhow::Result;
use serde_json::{json, Value};
use so_core::Ctx;

/// Lê os argumentos depois do nome do app. O que não existe aqui (grupo de trabalho, usuário) volta em `ignorados`.
pub fn le(v: &[String]) -> Value {
    let mut o = json!({}); let mut ig: Vec<String> = vec![]; let mut i = 0; let valor = |i: &mut usize| -> String { if v.get(*i + 1).is_some_and(|x| !x.starts_with('/')) { *i += 1; v[*i].trim_matches('"').to_string() } else { String::new() } };
    while i < v.len() { let a = &v[i]; if a.starts_with("--") { if !matches!(a.as_str(), "--topo") { i += 1 } i += 1; continue }
        let Some(op) = a.strip_prefix('/') else { if o["arquivo"].is_null() { o["arquivo"] = json!(a.trim_matches('"')) } i += 1; continue };
        match op.to_lowercase().as_str() { "ro" => o["leitura"] = json!(true), "excl" => o["exclusivo"] = json!(true), "nostartup" => o["semInicio"] = json!(true), "runtime" => o["execucao"] = json!(true), "repair" => o["reparar"] = json!(true), "x" => { let m = valor(&mut i); if m.is_empty() { ig.push("/x sem o nome da macro".into()) } else { o["macro"] = json!(m) } }
            "compact" => o["compactar"] = json!(valor(&mut i)), "convert" => { let d = valor(&mut i); if d.is_empty() { ig.push("/convert sem o destino".into()) } else { o["converter"] = json!(d) } }
            // o valor pode ter espaço e barra: leva tudo o que sobrar, como no Access
            "cmd" => { o["texto"] = json!(v[i + 1..].join(" ")); break }
            "pwd" => { i += 1; if let Some(s) = v.get(i) { o["senha"] = json!(s) } } "user" | "wrkgrp" | "profile" => { ig.push(format!("/{op}")); valor(&mut i); } _ => ig.push(a.clone()) } i += 1 }
    if !ig.is_empty() { o["ignorados"] = json!(ig) } o
}
/// Vale uma vez por janela aberta. Sem tela, os testes passam a linha pela variável SO_LINHA (uma por linha, ou @arquivo).
pub fn da_janela(c: &Ctx) -> Result<Value> { if c.headless { let l = std::env::var("SO_LINHA").unwrap_or_default(); let l = match l.strip_prefix('@') { Some(p) => std::fs::read_to_string(p).unwrap_or_default(), None => l }; return Ok(le(&l.split('\n').filter(|x| !x.is_empty()).map(String::from).collect::<Vec<_>>())) } let v: Vec<String> = std::env::args().skip(1).collect(); if v.first().map(String::as_str) != Some("banco") { return Ok(json!({})) } Ok(le(&v[1..])) }

#[cfg(test)]
mod testes { use super::*;
    #[test] fn linha_de_comando() { let f = |s: &str| le(&s.split('|').map(String::from).collect::<Vec<_>>()); assert_eq!(f("C:\\a b.accdb|/RO|/x|Fecha mês|/pwd|/s3|/cmd|mes=5|/a"), json!({"arquivo":"C:\\a b.accdb","leitura":true,"macro":"Fecha mês","senha":"/s3","texto":"mes=5 /a"})); assert_eq!(f("--abrir|C:\\x.db|/compact|/nostartup"), json!({"compactar":"","semInicio":true})); assert_eq!(f("x.db|/compact|D:\\y.db|/wrkgrp|z.mdw"), json!({"arquivo":"x.db","compactar":"D:\\y.db","ignorados":["/wrkgrp"]})); }
}
