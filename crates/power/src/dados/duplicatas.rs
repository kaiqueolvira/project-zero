//! Regras de duplicidade, busca de repetidos e mesclagem de registros.
use super::banco::{agora, coluna, lista, norm, Bd, Def};
use crate::txt;
use anyhow::{bail, Result};
use rusqlite::{params, params_from_iter, types::Value as S};
use serde_json::{json, Map, Value};

const TEXTUAIS: &[&str] = &["texto", "email", "telefone", "url", "autonumeracao", "longo"];
/// Confere e completa uma regra: {id?, nome, descricao, com?, ativa, criterios:[{de, para?, modo, n}], sem_inativos, maiusculas, ignora_vazios}.
pub fn confere(b: &Bd, d: &Def, r: &Value) -> Result<Value> {
    if txt(r, "nome").trim().is_empty() { bail!("dê um nome à regra") } let com = if txt(r, "com").is_empty() { d.clone() } else { b.def(txt(r, "com"))? }; let mut cr = vec![]; if lista(r, "criterios").is_empty() { bail!("escolha ao menos uma coluna para comparar") } if lista(r, "criterios").len() > 10 { bail!("use até 10 critérios") }
    for k in lista(r, "criterios") {
        let de = coluna(d, txt(k, "de"))?; let para = if txt(k, "para").is_empty() { coluna(&com, txt(de, "nome"))? } else { coluna(&com, txt(k, "para"))? }; let modo = if txt(k, "modo").is_empty() { "igual" } else { txt(k, "modo") }; if !["igual", "inicio", "fim"].contains(&modo) { bail!("modo é igual, inicio ou fim") }
        for c in [de, para] { if matches!(txt(c, "tipo"), "formula" | "acumulada" | "arquivo" | "imagem" | "multipla") { bail!("'{}' não serve para comparar", txt(c, "rotulo")) } } let (ta, tb) = (TEXTUAIS.contains(&txt(de, "tipo")), TEXTUAIS.contains(&txt(para, "tipo"))); if ta != tb || (!ta && de["tipo"] != para["tipo"]) { bail!("'{}' e '{}' são de tipos diferentes", txt(de, "rotulo"), txt(para, "rotulo")) }
        let n = k["n"].as_u64().unwrap_or(0); if modo != "igual" { if !ta { bail!("comparar pelo começo ou pelo fim só vale para texto") } if !(1..=450).contains(&n) { bail!("diga quantos caracteres comparar, de 1 a 450") } } cr.push(json!({"de": de["nome"], "para": para["nome"], "modo": modo, "n": if modo == "igual" { Value::Null } else { json!(n) }}));
    }
    let id = txt(r, "id"); if r["ativa"] != false && lista(d, "duplicidades").iter().filter(|x| x["ativa"] != false && txt(x, "id") != id).count() >= 5 { bail!("a tabela já tem 5 regras ligadas; desligue uma antes") }
    let tam: u64 = cr.iter().map(|k| k["n"].as_u64().unwrap_or_else(|| coluna(d, txt(k, "de")).ok().map_or(100, |c| c["tamanho"].as_u64().unwrap_or(100)))).sum();
    Ok(json!({"tamanho": tam, "id": r["id"], "nome": txt(r, "nome").trim(), "descricao": txt(r, "descricao"), "com": com["nome"], "ativa": r["ativa"] != false, "criterios": cr, "sem_inativos": r["sem_inativos"] == true, "maiusculas": r["maiusculas"] == true, "ignora_vazios": r["ignora_vazios"] != false}))
}
/// Ids em `com` que combinam com os valores pela regra.
fn achar(b: &Bd, d: &Def, r: &Value, v: &Map<String, Value>, id: &str) -> Result<Vec<String>> {
    let com = b.def(txt(r, "com"))?; let cr = lista(r, "criterios"); let mut w = vec![]; let mut p: Vec<S> = vec![]; let exato = r["maiusculas"] == true;
    for k in cr {
        let (de, para) = (coluna(d, txt(k, "de"))?, coluna(&com, txt(k, "para"))?); let x = v.get(txt(de, "nome")).cloned().unwrap_or(Value::Null); let x = b.converte(de, &x).unwrap_or(S::Null); let c = format!("c_{}", txt(para, "nome")); let vazio = x == S::Null || matches!(&x, S::Text(s) if s.trim().is_empty());
        if vazio { if r["ignora_vazios"] == true || cr.len() == 1 { return Ok(vec![]) } w.push(format!("({c} IS NULL OR {c} = '')")); continue }
        match x { S::Text(s) => { let s: Vec<char> = if exato { s } else { norm(&s) }.chars().collect(); let e = if exato { c } else { format!("norm({c})") }; let n = k["n"].as_u64().unwrap_or(0) as usize; match txt(k, "modo") { "inicio" => { w.push(format!("substr({e}, 1, {n}) = ?")); p.push(S::Text(s.iter().take(n).collect())) } "fim" => { w.push(format!("substr({e}, -{n}) = ?")); p.push(S::Text(s[s.len().saturating_sub(n)..].iter().collect())) } _ => { w.push(format!("{e} = ?")); p.push(S::Text(s.into_iter().collect())) } } } x => { w.push(format!("{c} = ?")); p.push(x) } }
    }
    if r["sem_inativos"] == true { w.push("estado = 1".into()) } if com["nome"] == d["nome"] && !id.is_empty() { w.push("id <> ?".into()); p.push(S::Text(id.into())) }
    let mut q = b.c.prepare(&format!("SELECT id FROM t_{} WHERE {} ORDER BY modificado DESC LIMIT 50", txt(&com, "nome"), w.join(" AND ")))?; let l = q.query_map(params_from_iter(p), |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?; Ok(l)
}
fn mostra(b: &Bd, t: &str, ids: &[String]) -> Result<Vec<Value>> { let d = b.def(t)?; let n = b.rotulos(&d, ids)?; Ok(ids.iter().map(|i| json!({"tabela": d["nome"], "rotulo": d["rotulo"], "id": i, "titulo": n.get(i).cloned().unwrap_or_default()})).collect()) }
/// Registros parecidos com estes valores, pelas regras ligadas.
pub fn semelhantes(b: &Bd, d: &Def, v: &Map<String, Value>, id: &str) -> Result<Vec<Value>> { let mut o: Vec<Value> = vec![]; for r in lista(d, "duplicidades").iter().filter(|r| r["ativa"] != false) { for mut x in mostra(b, txt(r, "com"), &achar(b, d, r, v, id)?)? { if !o.iter().any(|y| y["id"] == x["id"]) { x["regra"] = r["nome"].clone(); o.push(x) } } } Ok(o) }
/// Procura repetidos na tabela inteira ou numa exibição.
pub fn varrer(b: &Bd, d: &Def, p: &Value, regra: &str) -> Result<Value> {
    let rs: Vec<&Value> = lista(d, "duplicidades").iter().filter(|r| if regra.is_empty() { r["ativa"] != false } else { txt(r, "id") == regra || txt(r, "nome") == regra }).collect(); if rs.is_empty() { bail!("crie ou ligue uma regra de duplicidade antes") }
    let l = b.consultar(d, p)?.linhas; let mut vistos = std::collections::HashSet::new(); let mut o = vec![]; let olhados = l.len();
    for m in l { let id = m["_id"].as_str().unwrap_or("").to_owned(); if vistos.contains(&id) { continue } let mut iguais: Vec<Value> = vec![]; for r in &rs { for mut x in mostra(b, txt(r, "com"), &achar(b, d, r, &m, &id)?)? { if !iguais.iter().any(|y| y["id"] == x["id"]) { x["regra"] = r["nome"].clone(); if x["tabela"] == d["nome"] { vistos.insert(txt(&x, "id").to_owned()); } iguais.push(x) } } } if !iguais.is_empty() { vistos.insert(id.clone()); o.push(json!({"id": id, "titulo": m["_texto"][txt(d, "principal")], "criado": m["_criado"], "iguais": iguais})); if o.len() >= 500 { break } } }
    Ok(json!({"olhados": olhados, "grupos": o}))
}
/// Junta `outros` em `principal`: filhas, associações e notas passam para ele, e os outros saem (dá para restaurar pela auditoria).
pub fn mesclar(b: &Bd, d: &Def, principal: &str, outros: &[String], v: &Map<String, Value>, origem: &str) -> Result<Value> {
    if outros.is_empty() { bail!("escolha os registros que entram no principal") } if outros.iter().any(|o| o == principal) { bail!("o principal não pode estar entre os outros") } if outros.len() > 20 { bail!("mescle até 20 por vez") } b.ler(d, principal)?; for o in outros { b.ler(d, o)?; } let t = txt(d, "nome");
    b.tudo(|b| { let mut n = 0; for o in outros {
        for f in b.defs()?.iter() { for c in lista(f, "colunas").iter().filter(|c| txt(c, "tipo") == "pesquisa" && txt(c, "tabela") == t) { let (ft, k) = (txt(f, "nome"), txt(c, "nome")); let mut q = b.c.prepare(&format!("SELECT id FROM t_{ft} WHERE c_{k} = ?"))?; for x in q.query_map([o], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()? { let novo = if ft == t && x == principal { None } else { Some(principal) }; b.c.execute(&format!("UPDATE t_{ft} SET c_{k} = ?, modificado = ? WHERE id = ?"), params![novo, agora(), x])?; b.registra(f, &x, "alterar", &json!({k: [o, novo]}), origem)?; n += 1 } } }
        for r in b.nns()? { let i = txt(&r, "id").to_owned(); for l in ["a", "b"] { if txt(&r, l) == t { b.c.execute(&format!("UPDATE OR IGNORE nn_{i} SET {l} = ? WHERE {l} = ?"), params![principal, o])?; } } }
        b.c.execute("UPDATE _notas SET registro = ? WHERE tabela = ? AND registro = ?", params![principal, t, o])?; super::atividades::muda(b, t, o, principal)?;
    } b.excluir(d, outros, origem)?; let r = if v.is_empty() { b.ler(d, principal)? } else { b.salvar(d, Some(principal), v, origem)? }; b.registra(d, principal, "mesclar", &json!({"_mesclados": outros}), origem)?; Ok(json!({"registro": r, "movidos": n})) })
}
