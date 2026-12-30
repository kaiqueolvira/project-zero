//! Cartões adaptáveis: confere o JSON (formato aberto do Adaptive Cards) e lista as entradas que viram variáveis.
use crate::txt;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};

const ELEMENTOS: &[&str] = &["TextBlock", "RichTextBlock", "TextRun", "Image", "ImageSet", "Media", "Container", "ColumnSet", "Column", "FactSet", "Table", "TableRow", "TableCell", "ActionSet", "Input.Text", "Input.Number", "Input.Date", "Input.Time", "Input.Toggle", "Input.ChoiceSet", "Action.Submit", "Action.Execute", "Action.OpenUrl", "Action.ShowCard", "Action.ToggleVisibility", "AdaptiveCard"];
const FILHOS: &[&str] = &["body", "items", "columns", "images", "actions", "rows", "cells", "inlines", "card", "inlineAction", "selectAction"];

/// Anda por todos os elementos, na ordem em que aparecem.
fn anda(v: &Value, nivel: usize, f: &mut dyn FnMut(&Value) -> Result<()>) -> Result<()> {
    if nivel > 20 { bail!("o cartão tem elementos demais um dentro do outro") }
    match v { Value::Array(l) => for x in l { anda(x, nivel, f)? }, Value::Object(m) => { f(v)?; for k in FILHOS { if let Some(x) = m.get(*k) { anda(x, nivel + 1, f)? } } } _ => {} } Ok(())
}
/// Aceita o cartão como veio, completa o que falta na raiz e recusa o que a tela não saberia mostrar.
pub fn arruma(mut c: Value) -> Result<Value> {
    if !c.is_object() { bail!("o cartão precisa ser um registro com 'type' e 'body'") } if txt(&c, "type").is_empty() { c["type"] = json!("AdaptiveCard") } if txt(&c, "type") != "AdaptiveCard" { bail!("o cartão precisa ter type: AdaptiveCard; veio {}", txt(&c, "type")) } if c["body"].is_null() { c["body"] = json!([]) } if !c["body"].is_array() { bail!("'body' do cartão precisa ser uma lista") }
    if c.to_string().len() > 2 << 20 { bail!("o cartão passa de 2 MB") } let mut n = 0; let mut ids: Vec<String> = vec![];
    anda(&c, 0, &mut |e| { n += 1; if n > 2000 { bail!("o cartão tem elementos demais") } let t = txt(e, "type"); if !t.is_empty() && !ELEMENTOS.contains(&t) { bail!("elemento de cartão desconhecido: {t}") } if t.starts_with("Input.") { let i = txt(e, "id"); if i.is_empty() { bail!("a entrada {t} precisa de um 'id'") } if ids.iter().any(|x| x == i) { bail!("o id '{i}' aparece mais de uma vez no cartão") } ids.push(i.into()) } if t == "Action.OpenUrl" { let u = txt(e, "url").to_lowercase(); if !["http://", "https://", "mailto:", "tel:"].iter().any(|p| u.starts_with(p)) { bail!("endereço não aceito no botão '{}'", txt(e, "title")) } } Ok(()) })?;
    if n < 2 { bail!("o cartão está vazio") } Ok(c)
}
/// Entradas do cartão: [{id, rotulo, tipo, obrigatorio, erro}] e, no fim, os dados dos botões de envio.
pub fn entradas(c: &Value) -> Vec<Value> {
    let mut o: Vec<Value> = vec![]; let mut botoes: Vec<(String, &'static str)> = vec![];
    let _ = anda(c, 0, &mut |e| { let t = txt(e, "type"); if let Some(k) = t.strip_prefix("Input.") { let r = [txt(e, "label"), txt(e, "placeholder"), txt(e, "title"), txt(e, "id")].into_iter().find(|x| !x.is_empty()).unwrap_or(""); o.push(json!({"id": e["id"], "rotulo": r, "tipo": match k { "Number" => "numero", "Toggle" => "logico", "Date" => "data", _ => "texto" }, "obrigatorio": e["isRequired"] == true, "erro": txt(e, "errorMessage")})) }
        if matches!(t, "Action.Submit" | "Action.Execute") { for (k, v) in e["data"].as_object().into_iter().flatten() { if !botoes.iter().any(|x| x.0 == *k) { botoes.push((k.clone(), match v { Value::Bool(_) => "logico", Value::Number(_) => "numero", _ => "texto" })) } } if !txt(e, "id").is_empty() && !botoes.iter().any(|x| x.0 == "actionSubmitId") { botoes.push(("actionSubmitId".into(), "texto")) } } Ok(()) });
    for (k, t) in botoes { if !o.iter().any(|x| txt(x, "id") == k) { o.push(json!({"id": k, "rotulo": k, "tipo": t, "obrigatorio": false, "erro": ""})) } } o
}
/// Lê o cartão escrito na tela sem rodar fórmula.
pub fn ler(s: &str) -> Result<Value> { arruma(serde_json::from_str(s).map_err(|e| anyhow!("o cartão não é um JSON válido: {e}"))?) }

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn confere_e_lista() {
        let c = ler(r#"{"type":"AdaptiveCard","body":[{"type":"TextBlock","text":"Oi"},{"type":"ColumnSet","columns":[{"type":"Column","items":[{"type":"Input.Number","id":"qtd","label":"Quantidade","isRequired":true}]}]},{"type":"Input.Toggle","id":"ok","title":"Aceito"}],"actions":[{"type":"Action.Submit","title":"Ir","id":"ir","data":{"acao":"enviar"}},{"type":"Action.ShowCard","title":"Mais","card":{"type":"AdaptiveCard","body":[{"type":"Input.Date","id":"dia"}]}}]}"#).unwrap();
        let l: Vec<(String, String)> = entradas(&c).iter().map(|x| (txt(x, "id").to_owned(), txt(x, "tipo").to_owned())).collect(); assert_eq!(l, [("qtd", "numero"), ("ok", "logico"), ("dia", "data"), ("acao", "texto"), ("actionSubmitId", "texto")].map(|x| (x.0.to_owned(), x.1.to_owned())));
        for (s, m) in [("{", "JSON"), ("[]", "registro"), ("{}", "vazio"), (r#"{"body":[{"type":"Xis"}]}"#, "desconhecido"), (r#"{"body":[{"type":"Input.Text"}]}"#, "id"), (r#"{"body":[{"type":"Input.Text","id":"a"},{"type":"Input.Text","id":"a"}]}"#, "mais de uma"), (r#"{"body":[],"actions":[{"type":"Action.OpenUrl","title":"x","url":"javascript:alert(1)"}]}"#, "não aceito")] { let e = ler(s).unwrap_err().to_string(); assert!(e.contains(m), "{s}: {e}") }
    }
}
