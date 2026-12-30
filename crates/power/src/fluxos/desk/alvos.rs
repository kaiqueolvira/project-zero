//! Elementos da interface com vários seletores: tenta o próximo quando um falha e, se a ação permitir, acha o elemento que mudou.
use super::{cat, dados::{sim, Fez}, edita, mais, motor::D, nav, pc, valor::{texto, R}};
use crate::{dados::banco::lista, loja::Loja, txt};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{s, Ctx};
use std::path::PathBuf;

/// Seletores ligados de um elemento, na ordem de uso.
pub fn seletores(e: &Value) -> Vec<String> { let l: Vec<String> = lista(e, "seletores").iter().filter(|x| x["off"] != true).map(|x| txt(x, "valor").to_owned()).filter(|x| !x.is_empty()).collect(); if l.is_empty() && !txt(e, "seletor").is_empty() { vec![txt(e, "seletor").into()] } else { l } }
fn params_el(t: &str) -> Vec<(String, bool)> { cat::acao(t).and_then(|c| c["params"].as_array()).into_iter().flatten().filter(|x| matches!(txt(x, "tipo"), "jan" | "elem" | "web")).map(|x| (txt(x, "nome").to_owned(), x["tipo"] == "web")).collect() }
pub fn elemento<'a>(d: &'a Value, n: &str) -> Option<&'a Value> { lista(&d["desk"], "elementos").iter().find(|e| crate::fx::igual(txt(e, "nome"), n.trim())) }
fn arq(c: &Ctx) -> PathBuf { c.dir.join("reparos.json") }
fn guardados(c: &Ctx) -> Value { std::fs::read(arq(c)).ok().and_then(|b| serde_json::from_slice(&b).ok()).filter(Value::is_object).unwrap_or(json!({})) }
fn grava(c: &Ctx, v: &Value) -> Result<()> { Ok(so_core::save(&arq(c), v.to_string().as_bytes())?) }

/// Os parâmetros da ação, uma vez para cada seletor a tentar. Seletor pode ter variáveis entre %.
pub fn variantes(d: &mut D<'_>, t: &str, p: &Value) -> R<Vec<Value>> {
    let mut o = vec![p.clone()]; for (n, _) in params_el(t) { let nome = texto(&p[&n]); let Some(e) = elemento(&d.def, &nome).cloned() else { continue }; let mut l = seletores(&e); let r = guardados(&d.e.n.c); let r = &r[&d.e.n.fluxo][txt(&e, "id")]; if r["usar"] == true { l.insert(0, txt(r, "para").to_owned()) } let mut v = vec![]; for x in l { let x = if x.contains('%') { texto(&d.resolve(&json!(x))?) } else { x }; if !v.contains(&x) { v.push(x) } } if v.is_empty() { continue }
        while o.len() < v.len() { let u = o.last().unwrap().clone(); o.push(u) } for (k, q) in o.iter_mut().enumerate() { q[&n] = json!(v[k.min(v.len() - 1)]) } }
    Ok(o)
}
/// Roda a ação com cada seletor; se nenhum servir e a ação permitir, tenta reparar.
pub fn tenta(d: &mut D<'_>, t: &str, a: &Value, p: &Value, faz: fn(&mut D<'_>, &str, &Value, &Value) -> R<Fez>) -> R<Fez> {
    let vs = variantes(d, t, p)?; let mut k = 0; let e = loop { match faz(d, t, a, &vs[k]) { Err(e) if matches!(e.cod.as_str(), "elemento" | "janela") => { k += 1; if k == vs.len() { break e } } r => { if k > 0 { let s = json!(k + 1); d.anota(|x| x["seletor_usado"] = s) } return r } } };
    if let Some(r) = super::imagens::pela_imagem(d, t, p)? { return Ok(r) } let modo = txt(a, "reparo"); if modo.is_empty() { return Err(e) } match repara(d, t, p, vs.last().unwrap(), modo)? { Some(q) => faz(d, t, a, &q), None => Err(e) }
}
/// Condições: basta um seletor achar; nas negativas, nenhum pode achar.
pub fn condicao(d: &mut D<'_>, t: &str, p: &Value) -> R<bool> { let nega = ["modo", "estado"].iter().any(|k| { let m = txt(p, k); m.starts_with("nao") || m.starts_with("sem") }); let vs = variantes(d, t, p)?; let n = vs.len(); for (k, q) in vs.iter().enumerate() { match super::condicao(d, t, q) { Ok(r) if r != nega || k + 1 == n => return Ok(r), Err(e) if k + 1 == n => return Err(e), _ => {} } } Ok(nega) }

fn pares(s: &str) -> Vec<(char, char)> { let c: Vec<char> = format!(" {} ", s.to_lowercase()).chars().collect(); c.windows(2).map(|w| (w[0], w[1])).collect() }
/// Semelhança de dois textos, de 0 a 1, por pares de letras.
pub fn parecido(a: &str, b: &str) -> f64 { if a.is_empty() || b.is_empty() { return 0.0 } if a.eq_ignore_ascii_case(b) { return 1.0 } let (x, mut y) = (pares(a), pares(b)); let n = x.len() + y.len(); let mut k = 0; for p in x { if let Some(i) = y.iter().position(|q| *q == p) { y.swap_remove(i); k += 1 } } 2.0 * k as f64 / n as f64 }
fn nota(foto: &Value, x: &Value) -> f64 { let (mut s, mut t) = (0.0, 0.0); for (k, w) in [("nome", 4.0), ("id", 3.0), ("tipo", 2.0), ("atr", 2.0), ("classe", 1.0), ("seletor", 1.5)] { let f = txt(foto, k); if !f.is_empty() { t += w; s += w * parecido(f, txt(x, k)) } } if t == 0.0 { 0.0 } else { s / t } }
/// O item mais parecido com a foto do elemento, se for claramente o melhor.
pub fn melhor<'a>(foto: &Value, l: &'a [Value]) -> Option<(&'a Value, f64)> { let mut v: Vec<(&Value, f64)> = l.iter().map(|x| (x, nota(foto, x))).collect(); v.sort_by(|a, b| b.1.total_cmp(&a.1)); let (x, n) = *v.first()?; let seg = v.get(1).map_or(0.0, |y| y.1); (n >= 0.45 && n - seg >= 0.05).then_some((x, n)) }
fn repara(d: &mut D<'_>, t: &str, p: &Value, q: &Value, modo: &str) -> R<Option<Value>> {
    let mut q = q.clone(); let mut mudou = false; for (n, web) in params_el(t) { let nome = texto(&p[&n]); let Some(e) = elemento(&d.def, &nome).cloned() else { continue }; if !e["foto"].is_object() { continue }
        let l = if web { nav::mapa_de(d, p)? } else if e["tipo"] == "elemento" { let j = txt(&q, &n).split(" > ").next().unwrap_or("").to_owned(); pc::pede(d, "jan_arvore", json!({"janela": j}))?.as_array().cloned().unwrap_or_default() } else { continue }; let Some((x, k)) = melhor(&e["foto"], &l) else { continue }; let (de, para) = (texto(&q[&n]), txt(x, "seletor").to_owned()); if de == para { continue }
        let mut usar = modo == "sempre"; if modo == "perguntar" { let v = json!({"tipo": "msg_mostra", "titulo": "Elemento não encontrado", "mensagem": format!("“{nome}” não está mais onde estava. O mais parecido na tela é “{}” ({:.0}% de semelhança). Usar este?", txt(x, "nome"), k * 100.0), "icone": "aviso", "foco": 1, "botoes": [{"value": "uma", "label": "Só desta vez"}, {"value": "sempre", "label": "Sempre"}, {"value": "nao", "label": "Não usar"}]}); match mais::pergunta(d, v, 0.0)? { Some(r) if r["botao"] != "nao" => usar = r["botao"] == "sempre", _ => return Ok(None) } }
        let c = Ctx { dir: d.e.n.c.dir.clone(), headless: d.e.n.c.headless }; let mut g = guardados(&c); g[&d.e.n.fluxo][txt(&e, "id")] = json!({"elemento": nome, "de": de, "para": para, "achou": x["nome"], "semelhanca": (k * 100.0).round(), "usar": usar, "quando": crate::dados::banco::agora(), "foto": x}); let _ = grava(&c, &g); d.anota(|y| y["reparo"] = json!({"de": de, "para": para, "semelhanca": (k * 100.0).round()})); q[&n] = json!(para); mudou = true }
    Ok(mudou.then_some(q))
}
/// Reparos que aconteceram; aceitar grava o seletor novo no elemento, na frente dos outros.
pub fn reparos(c: &Ctx, a: &Value) -> Result<Value> {
    let n = s(a, "fluxo")?; let mut g = guardados(c); let i = txt(a, "id"); if i.is_empty() { let m = g[n].as_object().cloned().unwrap_or_default(); return Ok(json!(m.into_iter().map(|(k, mut v)| { v["id"] = json!(k); v }).collect::<Vec<_>>())) }
    let r = g[n][i].clone(); if !r.is_object() { bail!("este reparo não existe mais") } if a["aceitar"] == true { let d = Loja::new(c).ler(n)?; let e = lista(&d["desk"], "elementos").iter().find(|x| txt(x, "id") == i).cloned().ok_or_else(|| anyhow!("o elemento foi excluído"))?; let mut l = lista(&e, "seletores").to_vec(); if l.is_empty() { l.push(json!({"nome": "Seletor 1", "valor": e["seletor"]})) } l.insert(0, json!({"nome": "Reparado", "valor": r["para"]})); edita::elemento(c, &json!({"fluxo": n, "id": i, "nome": e["nome"], "tipo": if e["tipo"] == "web" { "web" } else { "" }, "seletores": l, "foto": r["foto"]}))?; } g[n].as_object_mut().unwrap().remove(i); grava(c, &g)?; Ok(json!({"ok": true}))
}
/// Elementos (ou imagens) que nenhuma ação usa.
pub fn sem_uso(d: &Value) -> Vec<String> { let us = usados(d); lista(&d["desk"], "elementos").iter().map(|e| txt(e, "nome").to_owned()).filter(|n| !us.contains(&n.to_lowercase())).collect() }
/// Nomes, em minúsculas, que as ações citam como elemento.
pub fn usados(d: &Value) -> Vec<String> { let mut us = vec![]; for s in lista(&d["desk"], "subs") { for x in lista(s, "acoes") { for (p, _) in params_el(txt(x, "tipo")) { us.push(texto(&x["params"][&p]).trim().to_lowercase()) } } } us }
pub fn limpa(c: &Ctx, a: &Value) -> Result<Value> { let n = s(a, "fluxo")?; let d = Loja::new(c).ler(n)?; let l = sem_uso(&d); if a["contar"] == true { return Ok(json!({"elementos": l})) } for e in &l { edita::elemento(c, &json!({"fluxo": n, "nome": e, "excluir": true}))?; } Ok(json!({"excluidos": l.len()})) }
/// Confere se um seletor acha alguma coisa: na Web abre a página sem janela; no computador olha as janelas abertas.
pub fn testa(c: &Ctx, a: &Value) -> Result<Value> {
    let mut l: Vec<(String, String)> = vec![]; let mut web = a["web"] == true; if txt(a, "seletor").is_empty() { let d = Loja::new(c).ler(s(a, "fluxo")?)?; let e = elemento(&d, s(a, "nome")?).ok_or_else(|| anyhow!("elemento não encontrado"))?; web = e["tipo"] == "web"; if lista(e, "seletores").is_empty() { l.push(("Seletor 1".into(), txt(e, "seletor").into())) } else { l.extend(lista(e, "seletores").iter().filter(|x| x["off"] != true).map(|x| (txt(x, "nome").to_owned(), txt(x, "valor").to_owned()))) } } else { l.push((String::new(), txt(a, "seletor").into())) }
    let q: Vec<&str> = l.iter().map(|x| x.1.as_str()).collect(); let ns: Vec<Value> = if web { nav::conta(c, txt(a, "url"), &q)? } else { if crate::via_mcp() { bail!("olhar as janelas da pessoa só pela tela do SuperOffice") } if c.headless { return Ok(json!({"simulado": true, "seletores": []})) } q.iter().map(|x| pc::avulso(c, "el_conta", json!({"elemento": x})).unwrap_or_else(|e| json!({"erro": e.to_string()}))).collect() };
    Ok(json!({"seletores": l.iter().zip(ns).map(|((n, v), r)| if r.is_object() { json!({"nome": n, "seletor": v, "achou": 0, "erro": r["erro"]}) } else { json!({"nome": n, "seletor": v, "achou": r}) }).collect::<Vec<_>>()}))
}
/// Sim ou não do ajuste, para quem lê de fora.
pub fn ligado(a: &Value) -> bool { ["uma", "sempre", "perguntar"].contains(&txt(a, "reparo")) || sim(&a["reparo"]) }
