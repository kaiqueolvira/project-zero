//! Comandos próprios da barra: botões que aparecem na lista ou no registro e rodam uma fórmula sobre o que está escolhido.
//! Também cria um aplicativo a partir da tabela.
use super::{atual, banco::{arr, lista, Bd, Def}, funcoes, guarda, solucoes, tab, tira};
use crate::{fx, txt};
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};
use so_core::{s, Ctx};

/// Mais que isso é trabalho para um fluxo.
const MAX: usize = 1000;
fn ids(a: &Value) -> Result<Vec<String>> { let l: Vec<String> = lista(a, "ids").iter().filter_map(|x| x.as_str().map(str::to_owned)).collect(); if l.len() > MAX { bail!("um comando age em até {MAX} registros de cada vez") } Ok(l) }

pub fn comando_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; b.tudo(|b| {
        let mut d = tab(b, a)?; let mut x = atual(&d, "comandos", &a["comando"]); let n = txt(&x, "nome").trim().to_owned(); x["nome"] = json!(n); if n.chars().count() > 60 { bail!("o nome do comando tem até 60 letras") }
        if txt(&x, "formula").trim().is_empty() { bail!("escreva a fórmula do comando") } fx::ler(txt(&x, "formula")).context("fórmula")?; if txt(&x, "icone").is_empty() { x["icone"] = json!("flash") }
        let l: Vec<Value> = ["lista", "registro"].iter().filter(|k| lista(&x, "onde").iter().any(|o| o == *k)).map(|k| json!(k)).collect(); if l.is_empty() { bail!("escolha onde o comando aparece: lista ou registro") } x["onde"] = json!(l);
        match txt(&x, "mostrar") { "" => x["mostrar"] = json!("sempre"), "sempre" | "um" | "varios" => {} "formula" => { fx::ler(txt(&x, "visivel")).context("condição para aparecer")?; } o => bail!("mostrar é sempre, um, varios ou formula, não '{o}'") }
        if lista(&d, "comandos").len() >= 50 && txt(&x, "id").is_empty() { bail!("cada tabela aceita até 50 comandos próprios") } if lista(&d, "comandos").iter().any(|y| y["id"] != x["id"] && fx::igual(txt(y, "nome"), &n)) { bail!("já existe um comando '{n}' nesta tabela") }
        guarda(b, &mut d, "comandos", x, "c")
    })
}
pub fn comando_excluir(c: &Ctx, a: &Value) -> Result<Value> { tira(c, a, "comandos", 0) }
/// Nova ordem dos comandos e quais botões prontos ficam escondidos.
pub fn comandos_barra(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; b.tudo(|b| { let mut d = tab(b, a)?;
        if a["ordem"].is_array() { let o: Vec<&str> = lista(a, "ordem").iter().filter_map(Value::as_str).collect(); let l = arr(&mut d, "comandos"); if let Some(x) = o.iter().find(|o| !l.iter().any(|c| txt(c, "id") == **o)) { bail!("comando não encontrado: {x}") } l.sort_by_key(|c| o.iter().position(|o| *o == txt(c, "id")).unwrap_or(usize::MAX)); }
        if a["ocultos"].is_array() { d["comandos_ocultos"] = json!(lista(a, "ocultos").iter().filter_map(Value::as_str).filter(|x| x.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')).collect::<Vec<_>>()) }
        b.grava_def(&d)?; Ok(json!({"comandos": d["comandos"], "ocultos": d["comandos_ocultos"]})) })
}
fn aparece(b: &Bd, d: &Def, x: &Value, ids: &[String]) -> Result<bool> { Ok(match txt(x, "mostrar") { "um" => ids.len() == 1, "varios" => !ids.is_empty(), "formula" => funcoes::de_comando(b, d, txt(x, "visivel"), ids, &[])?.0.bool()?, _ => true }) }
/// Quais comandos aparecem para o que está escolhido. Condição com erro esconde o botão e diz por quê.
pub fn comandos_visiveis(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let d = tab(&b, a)?; let l = ids(a)?; let onde = txt(a, "onde");
    Ok(json!(lista(&d, "comandos").iter().filter(|x| onde.is_empty() || lista(x, "onde").iter().any(|o| o == onde)).map(|x| { let r = aparece(&b, &d, x, &l); json!({"id": x["id"], "nome": x["nome"], "visivel": matches!(r, Ok(true)), "erro": r.err().map(|e| format!("{e:#}"))}) }).collect::<Vec<_>>()))
}
/// Roda um comando sobre os registros escolhidos. Confirm() sem resposta devolve a pergunta e não grava nada.
pub fn comando_rodar(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let d = tab(&b, a)?; let k = s(a, "comando")?; let x = lista(&d, "comandos").iter().find(|x| txt(x, "id") == k || fx::igual(txt(x, "nome"), k)).ok_or_else(|| anyhow!("comando não encontrado: {k}"))?; let l = ids(a)?;
    if !aparece(&b, &d, x, &l)? { bail!("'{}' não vale para o que está escolhido", txt(x, "nome")) } let resp: Vec<bool> = lista(a, "respostas").iter().map(|r| r == true).collect();
    let (r, ef, perg) = funcoes::de_comando(&b, &d, txt(x, "formula"), &l, &resp).with_context(|| format!("comando “{}”", txt(x, "nome")))?; if perg.is_none() { b.avisa() } Ok(json!({"resultado": r.js(), "efeitos": ef, "pergunta": perg}))
}
/// Aplicativo novo com as telas desta tabela.
pub fn tabela_app(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let d = tab(&b, a)?; let t = if txt(a, "tipo") == "canvas" { "canvas" } else { "modelo" }; let base = match txt(a, "nome").trim() { "" => txt(&d, "plural"), n => n }.to_owned();
    let tem = solucoes::chama(c, "apps", "listar", json!({}))?; let usados: Vec<String> = tem.as_array().into_iter().flatten().map(|x| txt(x, "nome").to_lowercase()).collect(); let nome = (1..).map(|i| if i == 1 { base.clone() } else { format!("{base} {i}") }).find(|n| !usados.contains(&n.to_lowercase())).unwrap_or(base);
    solucoes::chama(c, "apps", "criar", json!({"nome": nome, "tipo": t, "tabela": d["nome"], "tabelas": [d["nome"]]}))
}
