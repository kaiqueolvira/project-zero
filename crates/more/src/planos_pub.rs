//! Planos: publica uma lista de tarefas para vários planos (um por equipe) e acompanha a conclusão em cada um.
//! A cópia sabe de onde veio: a equipe conclui, comenta e atribui, mas não muda o que foi pedido.
use crate::{base::*, planos::*};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{cmd, s, Cmd};

/// O que pertence a quem publicou.
const PEDIDO: &[&str] = &["titulo", "nota", "nota_html", "prioridade", "inicio", "vence", "fim", "duracao", "anexos"];
/// Recusa mudança no que foi pedido numa tarefa publicada.
pub(crate) fn guarda(x: &Value, a: &Value) -> Result<()> { if x["publicada"].is_object() && a.as_object().is_some_and(|a| a.iter().any(|(k, n)| PEDIDO.contains(&k.as_str()) && *n != x[k])) { bail!("esta tarefa foi publicada para a equipe: título, anotações, datas e prioridade só mudam na lista de origem") } Ok(()) }
fn copia(v: &mut Value, pb: &str, nome: &str, x: &Value, destino: &str) -> Result<Value> {
    let bal = ver(v, "planos", txt(x, "plano")).ok().and_then(|p| linhas(p, "baldes").iter().find(|b| b["id"] == x["balde"]).map(|b| b["nome"].clone())).unwrap_or(json!("A fazer")); let mut n = copiar(std::slice::from_ref(x), &|k| ["datas", "checklist", "nota", "anexos"].contains(&k)).remove(0); para_plano(v, &mut n, Some(destino))?;
    let p = achar(v, "planos", destino)?; let bs = tab(p, "baldes"); let b = match bs.iter().find(|b| plano(txt(b, "nome")) == plano(bal.as_str().unwrap_or(""))) { Some(b) => b["id"].clone(), None => { let b = json!(id()); bs.push(json!({"id":b,"nome":bal})); b } };
    n["balde"] = b; n["publicada"] = json!({"id":pb,"nome":nome,"de":x["id"]}); let i = n["id"].clone(); tab(v, "cartoes").push(n); Ok(i)
}
fn relatorio(v: &Value, p: &Value) -> Value {
    let hj = hoje().to_string(); let conta = |ids: &mut dyn Iterator<Item = &Value>| { let (mut t, mut f, mut a, mut at, mut s) = (0, 0, 0, 0, 0); for i in ids { t += 1; match i.as_str().and_then(|i| ver(v, "cartoes", i).ok()) { None => s += 1, Some(x) => { if x["progresso"] == "feito" { f += 1 } else { if x["progresso"] == "andamento" { a += 1 } if x["vence"].as_str().is_some_and(|d| d < hj.as_str()) { at += 1 } } } } } json!({"total":t,"feitas":f,"andamento":a,"atrasadas":at,"sumiram":s,"pct":if t == 0 { 0 } else { f * 100 / t }}) };
    let ds = linhas(p, "destinos"); let mut o = p.clone(); o["destinos"] = ds.iter().map(|d| { let mut r = conta(&mut d["copias"].as_object().into_iter().flat_map(|m| m.values())); r["plano"] = d["plano"].clone(); r["existe"] = json!(ver(v, "planos", txt(d, "plano")).is_ok()); r["nome"] = ver(v, "planos", txt(d, "plano")).map(|q| q["nome"].clone()).unwrap_or(d["nome"].clone()); r }).collect();
    o["tarefas"] = linhas(p, "tarefas").iter().map(|t| { let mut r = conta(&mut ds.iter().filter_map(|d| d["copias"].get(t.as_str()?))); r["id"] = t.clone(); r["titulo"] = t.as_str().and_then(|i| ver(v, "cartoes", i).ok()).map(|x| x["titulo"].clone()).unwrap_or(json!("(apagada na origem)")); r["em"] = ds.iter().map(|d| { let x = t.as_str().and_then(|t| d["copias"][t].as_str()).and_then(|i| ver(v, "cartoes", i).ok()); json!({"plano":d["plano"],"cartao":x.map(|x| x["id"].clone()),"progresso":x.map(|x| x["progresso"].clone()),"pessoas":x.map(|x| x["pessoas"].clone())}) }).collect(); r }).collect();
    let mut tudo = conta(&mut ds.iter().flat_map(|d| d["copias"].as_object().into_iter().flat_map(|m| m.values()))); tudo["equipes"] = json!(ds.len()); o["resumo"] = tudo; o
}
pub fn comandos() -> Vec<Cmd> {
    let l = || json!({"type":"array","items":{"type":"string"}});
    vec![
        cmd("publicar", "Publica tarefas de um plano para outros planos, um por equipe. Cada equipe recebe a sua cópia; quem publicou acompanha em 'publicacoes'", json!({"plano":t(),"ids":l(),"destinos":l(),"nome":t()}), &["plano", "destinos"], true, |c, a| muda(c, "", &[], |v| {
            let de = s(a, "plano")?; let on = ver(v, "planos", de)?["nome"].clone(); let ds: Vec<String> = linhas(a, "destinos").iter().filter_map(Value::as_str).map(str::to_owned).collect(); if ds.is_empty() { bail!("escolha ao menos um plano para receber") } if ds.len() > 200 { bail!("são planos demais (máximo 200)") } for d in &ds { if d == de { bail!("o plano de origem não pode receber a própria lista") } ver(v, "planos", d)?; }
            let q = linhas(a, "ids").to_vec(); let cs: Vec<Value> = do_plano(v, de).into_iter().filter(|x| q.is_empty() || q.contains(&x["id"])).cloned().collect(); if cs.is_empty() { bail!("não há tarefas para publicar") } if cs.iter().any(|x| x["publicada"].is_object()) { bail!("uma tarefa que veio publicada não pode ser publicada de novo") }
            let pb = id(); let nome = a["nome"].as_str().map(str::trim).filter(|x| !x.is_empty()).map(str::to_owned).unwrap_or_else(|| on.as_str().unwrap_or("Lista").to_owned()); let mut dd = vec![];
            for d in &ds { let mut m = serde_json::Map::new(); for x in &cs { m.insert(txt(x, "id").into(), copia(v, &pb, &nome, x, d)?); } dd.push(json!({"plano":d,"nome":ver(v, "planos", d)?["nome"],"copias":m})) }
            let p = json!({"id":pb,"nome":nome,"plano":de,"quando":agora(),"tarefas":cs.iter().map(|x| x["id"].clone()).collect::<Vec<_>>(),"destinos":dd}); tab(v, "publicacoes").push(p.clone()); Ok(relatorio(v, &p)) })),
        cmd("publicacoes", "Listas publicadas, com a conclusão por equipe e por tarefa", json!({"id":t(),"plano":t()}), &[], false, |c, a| { let v = le(c)?; if let Some(i) = a["id"].as_str() { return Ok(relatorio(&v, ver(&v, "publicacoes", i)?)) } Ok(linhas(&v, "publicacoes").iter().filter(|p| a["plano"].is_null() || p["plano"] == a["plano"]).map(|p| relatorio(&v, p)).collect()) }),
        cmd("publicacao_atualizar", "Leva às equipes o que mudou na origem (título, anotações, datas, prioridade) sem mexer no andamento delas. 'novas' publica também as tarefas criadas depois", json!({"id":t(),"novas":{"type":"boolean"}}), &["id"], true, |c, a| muda(c, "", &[], |v| {
            let mut p = ver(v, "publicacoes", s(a, "id")?)?.clone(); let mut n = 0; if sim(a, "novas") { let l: Vec<Value> = do_plano(v, txt(&p, "plano")).iter().map(|x| x["id"].clone()).filter(|i| !linhas(&p, "tarefas").contains(i)).collect(); tab(&mut p, "tarefas").extend(l) }
            let (pb, nome) = (txt(&p, "id").to_owned(), txt(&p, "nome").to_owned()); let ts = linhas(&p, "tarefas").to_vec();
            for d in tab(&mut p, "destinos") { if ver(v, "planos", txt(d, "plano")).is_err() { continue } for t in ts.iter().filter_map(Value::as_str) { let Ok(o) = ver(v, "cartoes", t).cloned() else { continue }; match d["copias"][t].as_str().map(str::to_owned) { Some(i) => { let Ok(x) = achar(v, "cartoes", &i) else { continue }; let mut mudou = false; for k in PEDIDO { if x[*k] != o[*k] { x[*k] = o[*k].clone(); mudou = true } } n += mudou as i32 } None => { let e = txt(d, "plano").to_owned(); d["copias"][t] = copia(v, &pb, &nome, &o, &e)?; n += 1 } } } }
            p["atualizada"] = json!(agora()); *achar(v, "publicacoes", &pb)? = p.clone(); let mut r = relatorio(v, &p); r["mudadas"] = json!(n); Ok(r) })),
        cmd("publicacao_recolher", "Recolhe a publicação: tira das equipes as tarefas ainda não concluídas e deixa as prontas como tarefas comuns", json!({"id":t()}), &["id"], true, |c, a| muda(c, "", &[], |v| {
            let i = s(a, "id")?.to_owned(); let p = ver(v, "publicacoes", &i).map_err(|_| anyhow!("publicação não encontrada"))?.clone(); let l: Vec<String> = linhas(&p, "destinos").iter().flat_map(|d| d["copias"].as_object().into_iter().flat_map(|m| m.values())).filter_map(Value::as_str).map(str::to_owned).collect();
            let (mut fora, mut ficam) = (vec![], 0); for k in l { if let Ok(x) = achar(v, "cartoes", &k) { if x["progresso"] == "feito" { x.as_object_mut().unwrap().remove("publicada"); ficam += 1 } else { fora.push(k) } } } apagar(v, &fora); tirar(v, "publicacoes", &i)?; Ok(json!({"ok":true,"tiradas":fora.len(),"ficaram":ficam})) })),
    ]
}
