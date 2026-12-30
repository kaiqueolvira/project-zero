//! Bibliotecas de script e eventos de formulário. O código só roda na tela, num quadro isolado; aqui ele é guardado e conferido.
use super::banco::{coluna, lista, slug, Bd, Def};
use crate::txt;
use anyhow::{bail, Result};
use serde_json::{json, Value};
use so_core::{s, Ctx};

const EVENTOS: [&str; 5] = ["abrir", "salvar", "aba", "coluna", "iframe"];
const LIMITE: usize = 50;

pub fn libs(b: &Bd) -> Result<Vec<Value>> { Ok(b.config("bibliotecas")?.and_then(|v| v.as_array().cloned()).unwrap_or_default()) }
/// Nomes das funções que a biblioteca declara no nível de cima, para sugerir na tela. É só leitura de texto.
fn funcoes(codigo: &str) -> Vec<String> {
    let Ok(r) = regex::Regex::new(r"(?m)^\s*(?:async\s+)?function\s+([A-Za-z_$][\w$]*)\s*\(|^\s*(?:this|window|globalThis)?\.?([A-Za-z_$][\w$]*(?:\.[A-Za-z_$][\w$]*)*)\s*=\s*(?:async\s*)?(?:function\b|\([^)]*\)\s*=>|[A-Za-z_$][\w$]*\s*=>)") else { return vec![] };
    let mut o: Vec<String> = vec![]; for c in r.captures_iter(codigo) { let n = c.get(1).or(c.get(2)).map(|m| m.as_str().to_owned()).unwrap_or_default(); if !n.is_empty() && !o.contains(&n) { o.push(n) } } o
}
pub fn existe(b: &Bd, lib: &str, f: &str) -> Result<bool> { Ok(libs(b)?.iter().any(|l| txt(l, "nome") == lib && funcoes(txt(l, "codigo")).iter().any(|x| x == f))) }
fn usos(b: &Bd, nome: &str) -> Result<Vec<String>> { let mut o = vec![]; for d in b.defs()?.iter() { if txt(&d["grade"], "personalizar").split('|').next() == Some(nome) { o.push(format!("{}: grade", txt(d, "rotulo"))) } for f in lista(d, "formularios") { if lista(f, "bibliotecas").iter().any(|x| x == nome) || lista(f, "eventos").iter().any(|e| txt(e, "biblioteca") == nome) { o.push(format!("{}: {}", txt(d, "rotulo"), txt(f, "nome"))) } } } Ok(o) }
pub fn bibliotecas(c: &Ctx, _: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let mut o = vec![]; for mut l in libs(&b)? { l["funcoes"] = json!(funcoes(txt(&l, "codigo"))); l["usos"] = json!(usos(&b, txt(&l, "nome"))?); o.push(l) } Ok(json!({"bibliotecas": o})) }
pub fn salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let nome = slug(s(a, "nome")?); if nome.is_empty() { bail!("dê um nome à biblioteca") } let cod = s(a, "codigo")?; if cod.len() > 5_000_000 { bail!("a biblioteca passa de 5 MB") }
    b.tudo(|b| { let mut l = libs(b)?; let x = json!({"nome": nome, "rotulo": if txt(a, "rotulo").is_empty() { nome.as_str() } else { txt(a, "rotulo") }, "descricao": txt(a, "descricao"), "codigo": cod}); match l.iter_mut().find(|y| txt(y, "nome") == nome) { Some(y) => *y = x, None => l.push(x) } b.grava_config("bibliotecas", &json!(l))?; Ok(json!({"nome": nome, "funcoes": funcoes(cod)})) })
}
pub fn excluir(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; b.tudo(|b| { let n = s(a, "nome")?; let u = usos(b, n)?; if !u.is_empty() { bail!("a biblioteca é usada em {}", u.join(", ")) } let mut l = libs(b)?; let q = l.len(); l.retain(|x| txt(x, "nome") != n); if l.len() == q { bail!("não encontrada: {n}") } b.grava_config("bibliotecas", &json!(l))?; Ok(json!({"ok": true})) }) }

/// Confere eventos, parâmetros e dependências de um formulário.
pub fn confere(b: &Bd, d: &Def, x: &Value) -> Result<()> {
    let ls = libs(b)?; for n in lista(x, "bibliotecas").iter().filter_map(Value::as_str) { if !ls.iter().any(|l| txt(l, "nome") == n) { bail!("a biblioteca '{n}' não existe") } }
    let mut conta = std::collections::HashMap::<String, usize>::new();
    for e in lista(x, "eventos") {
        let ev = txt(e, "evento"); if !EVENTOS.contains(&ev) { bail!("evento desconhecido: {ev}") } let f = txt(e, "funcao"); if f.is_empty() || !f.split('.').all(|p| !p.is_empty() && !p.starts_with(|c: char| c.is_ascii_digit()) && p.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '$')) { bail!("nome de função inválido: '{f}'") }
        if !ls.iter().any(|l| txt(l, "nome") == txt(e, "biblioteca")) { bail!("a biblioteca '{}' não existe", txt(e, "biblioteca")) } let alvo = e["alvo"].as_str().map(str::to_owned).unwrap_or_else(|| if e["alvo"].is_null() { String::new() } else { e["alvo"].to_string() });
        match ev { "coluna" => { coluna(d, &alvo)?; } "aba" if !alvo.is_empty() => if alvo.parse::<usize>().ok().is_none_or(|i| i >= lista(x, "abas").len()) { bail!("a aba do evento não existe") }, _ => {} }
        if !e["parametros"].is_null() && !e["parametros"].is_array() { bail!("os parâmetros de '{f}' precisam ser uma lista") } let k = format!("{ev}|{alvo}"); let n = conta.entry(k).or_default(); *n += 1; if *n > LIMITE { bail!("cada elemento aceita até {LIMITE} funções por evento") }
    }
    let mut vistos = std::collections::HashSet::new(); for p in lista(x, "parametros") { let n = txt(p, "nome"); if n.is_empty() || !n.contains('_') || n.starts_with('_') || !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { bail!("o parâmetro '{n}' precisa de letras, números e um sublinhado no meio, como 'origem_campanha'") } if !["texto", "inteiro", "decimal", "logico", "data", "datahora", "registro"].contains(&txt(p, "tipo")) { bail!("tipo de parâmetro desconhecido: {}", txt(p, "tipo")) } if !vistos.insert(n.to_lowercase()) { bail!("o parâmetro '{n}' aparece duas vezes") } }
    for n in lista(x, "dependentes") { let n = n.as_str().unwrap_or(""); coluna(d, n)?; if !no_desenho(x, n) { bail!("a coluna '{n}' é usada pelos scripts e precisa estar no formulário") } } Ok(())
}
fn no_desenho(x: &Value, n: &str) -> bool { lista(x, "abas").iter().flat_map(|a| lista(a, "secoes")).flat_map(|s| lista(s, "campos")).any(|f| txt(f, "nome") == n) || lista(x, "cabecalho").iter().any(|k| k == n) }
/// Formulário que impede excluir a coluna: ela é usada por um script.
pub fn prende(d: &Value, n: &str) -> Option<String> { lista(d, "formularios").iter().find(|f| lista(f, "dependentes").iter().any(|x| x == n) || lista(f, "eventos").iter().any(|e| txt(e, "evento") == "coluna" && txt(e, "alvo") == n)).map(|f| format!("script do formulário '{}'", txt(f, "nome"))) }
/// Valores vindos do endereço: só parâmetros declarados e colunas da tabela; o resto é recusado.
pub fn parametros(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let d = b.def(s(a, "tabela")?)?; let f = lista(&d, "formularios").iter().find(|f| txt(f, "id") == txt(a, "formulario")).or(lista(&d, "formularios").first()).cloned().unwrap_or_default(); let (mut ps, mut vs) = (json!({}), json!({}));
    for (k, v) in a["valores"].as_object().into_iter().flatten() { if let Some(p) = lista(&f, "parametros").iter().find(|p| txt(p, "nome") == k) { let t = v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string()); ps[k] = match txt(p, "tipo") { "inteiro" => json!(t.parse::<i64>().map_err(|_| anyhow::anyhow!("'{k}' precisa ser um número inteiro"))?), "decimal" => json!(t.replace(',', ".").parse::<f64>().map_err(|_| anyhow::anyhow!("'{k}' precisa ser um número"))?), "logico" => match t.as_str() { "true" | "1" => json!(true), "false" | "0" => json!(false), _ => bail!("'{k}' precisa ser true ou false") }, _ => json!(t) } } else if let Ok(c) = coluna(&d, k) { vs[txt(c, "nome")] = v.clone() } else { bail!("o parâmetro '{k}' não foi declarado neste formulário") } }
    Ok(json!({"parametros": ps, "valores": vs}))
}
