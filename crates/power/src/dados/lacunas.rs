//! Auditoria por conjunto de tabelas e regras prontas de repetidos.
use super::banco::{lista, Bd};
use crate::txt;
use anyhow::{bail, Result};
use serde_json::{json, Value};
use so_core::{s, Ctx};

/// Tabelas com a auditoria de cada uma e os conjuntos (atividades e cada solução); 'ligar' e 'desligar' aceitam tabelas ou conjuntos.
pub fn auditoria_tabelas(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let mut cj: Vec<(String, String, Vec<String>)> = vec![]; let at: Vec<String> = b.defs()?.iter().filter(|d| d["atividade"] == true).map(|d| txt(d, "nome").to_owned()).collect(); if !at.is_empty() { cj.push(("atividades".into(), "Atividades".into(), at)) }
    for x in lista(&json!({"l": super::solucoes::solucoes(c, &json!({})).unwrap_or(Value::Null)}), "l") { let Ok(v) = super::solucoes::sol_ver(c, &json!({"id": x["id"]})) else { continue }; let l: Vec<String> = lista(&v, "objetos").iter().filter(|k| k["tipo"] == "tabela").map(|k| { let i = if txt(k, "id").is_empty() { txt(k, "nome") } else { txt(k, "id") }; i.rsplit(':').next().unwrap_or(i).to_owned() }).filter(|t| b.def(t).is_ok()).collect(); if !l.is_empty() { cj.push((txt(x, "id").to_owned(), txt(x, "nome").to_owned(), l)) } }
    b.tudo(|b| { for (k, on) in [("ligar", true), ("desligar", false)] { for t in lista(a, k) { let t = t.as_str().unwrap_or(""); let l = cj.iter().find(|x| x.0 == t).map(|x| x.2.clone()).unwrap_or_else(|| vec![t.to_owned()]); for t in l { let mut d = b.def(&t)?; d["auditoria"] = json!(on); b.grava_def(&d)? } } } Ok(()) })?;
    Ok(json!({"ligada": super::ajustes::geral(&b)?["auditoria"]["ligada"] != false, "tabelas": b.defs()?.iter().map(|d| json!({"tabela": d["nome"], "plural": d["plural"], "auditoria": d["auditoria"] != false})).collect::<Vec<_>>(), "conjuntos": cj.iter().map(|x| json!({"id": x.0, "nome": x.1, "tabelas": x.2})).collect::<Vec<_>>()}))
}
/// Regras de repetidos usuais para as colunas que a tabela tem: e-mail, telefone e nome iguais.
pub fn duplicidade_prontas(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let d = b.def(s(a, "tabela")?)?; let mut o = vec![]; let (nome, plural) = (txt(&d, "principal"), txt(&d, "plural"));
    for k in lista(&d, "colunas") { let (n, r) = (txt(k, "nome"), txt(k, "rotulo")); let certo = matches!(txt(k, "tipo"), "email" | "telefone") || n == nome && k["tipo"] == "texto"; if !certo || lista(&d, "duplicidades").iter().any(|x| x["com"] == d["nome"] && lista(x, "criterios").len() == 1 && x["criterios"][0]["de"] == *n) { continue } o.push(json!({"nome": format!("{plural} com o mesmo {}", r.to_lowercase()), "descricao": "Regra pronta", "criterios": [{"de": n, "modo": "igual"}], "ativa": true})) }
    if o.is_empty() { bail!("não há regra pronta a criar: a tabela já tem as usuais ou não tem e-mail, telefone nem nome em texto") } let mut f = vec![]; for mut r in o { r["ativa"] = json!(true); let q = |r: &Value| super::duplicidade_salvar(c, &json!({"tabela": d["nome"], "regra": r})); match q(&r) { Ok(x) => f.push(x), Err(_) => { r["ativa"] = json!(false); f.push(q(&r)?) } } } Ok(json!({"criadas": f}))
}
