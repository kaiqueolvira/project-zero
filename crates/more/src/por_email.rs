//! Qualquer app do grupo prepara uma mensagem na Agenda, com o conteúdo no corpo e arquivos anexados. Sair do computador é sempre com a Agenda: aqui só nasce o rascunho, ou a fila de saída quando a pessoa pede.
use crate::base::*;
use anyhow::{bail, Result};
use serde_json::{json, Value};
use so_core::{cmd, Cmd, Ctx};

/// Cria o rascunho na Agenda. `anexos`: [{nome, base64}].
pub fn preparar(c: &Ctx, a: &Value) -> Result<Value> {
    let lista = |k: &str| linhas(a, k).iter().filter_map(Value::as_str).map(str::trim).filter(|x| !x.is_empty()).map(str::to_owned).collect::<Vec<_>>();
    let mut an = vec![]; if linhas(a, "anexos").len() > 50 { bail!("no máximo 50 anexos por mensagem") }
    for x in linhas(a, "anexos") { let r = em_outro(c, "agenda", "anexo_enviar", &json!({"nome":x["nome"],"base64":x["base64"]}))?; an.push(json!({"id":r["id"],"nome":r["nome"],"tam":txt(x, "base64").len() / 4 * 3})) }
    let r = em_outro(c, "agenda", "rascunho_gravar", &json!({"para":lista("para"),"cc":lista("cc"),"assunto":txt(a, "assunto"),"html":txt(a, "html"),"anexos":an}))?;
    if sim(a, "enviar") { if lista("para").is_empty() { bail!("diga para quem vai") } em_outro(c, "agenda", "enviar", &json!({"id":r["id"]}))?; }
    Ok(json!({"id":r["id"],"enviada":sim(a, "enviar")}))
}
pub fn comandos() -> Vec<Cmd> { vec![
    cmd("email_preparar", "Prepara na Agenda uma mensagem com este conteúdo e anexos. Fica nos rascunhos; com enviar=true, vai para a Caixa de Saída", json!({"assunto":t(),"html":t(),"para":{"type":"array","items":t()},"cc":{"type":"array","items":t()},"anexos":{"type":"array","items":{"type":"object","properties":{"nome":t(),"base64":t()}}},"enviar":{"type":"boolean"}}), &["assunto"], true, preparar),
    cmd("email_contatos", "Contatos da Agenda com e-mail, para escolher a quem mandar", json!({}), &[], false, |c, _| Ok(json!(em_outro(c, "agenda", "contatos", &json!({}))?.as_array().into_iter().flatten().filter(|x| x["emails"][0].is_string()).map(|x| json!({"nome":x["nome"],"email":x["emails"][0]})).collect::<Vec<_>>()))),
] }
