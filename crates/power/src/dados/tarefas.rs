//! Tarefas do app Dados: exclusão em massa, retenção de longo prazo e busca de repetidos, na hora ou com repetição, com
//! acompanhamento, pausa e retomada. O que foi retido fica num arquivo só de leitura, fora das tabelas.
use super::banco::{agora, lista, norm, passa, Bd, Def};
use crate::{novo_id, txt};
use anyhow::{anyhow, bail, Result};
use chrono::{Months, NaiveDateTime, TimeDelta};
use rusqlite::{params, OptionalExtension};
use serde_json::{json, Value};
use so_core::{s, Ctx};
use std::{collections::HashSet, path::Path};

pub const TABELAS: &str = "CREATE TABLE IF NOT EXISTS _tarefas(id TEXT PRIMARY KEY, def TEXT NOT NULL); CREATE TABLE IF NOT EXISTS _execucoes(id INTEGER PRIMARY KEY AUTOINCREMENT, tarefa TEXT, nome TEXT, tipo TEXT, tabela TEXT, estado TEXT, prevista TEXT, inicio TEXT, fim TEXT, total INTEGER DEFAULT 0, feitos INTEGER DEFAULT 0, falhas INTEGER DEFAULT 0, dados TEXT NOT NULL DEFAULT '{}', vivo TEXT); CREATE INDEX IF NOT EXISTS _exec_i ON _execucoes(estado); CREATE TABLE IF NOT EXISTS _retidos(tabela TEXT, registro TEXT, quando TEXT, titulo TEXT, dados TEXT NOT NULL, execucao INTEGER, PRIMARY KEY(tabela, registro));";
const FREQ: &[(&str, &str)] = &[("uma", "Uma vez"), ("dia", "Todo dia"), ("semana", "Toda semana"), ("mes", "Todo mês"), ("ano", "Todo ano"), ("dias", "A cada tantos dias")];
/// Registros por lote; entre um lote e outro a tarefa confere se foi pausada ou cancelada.
const LOTE: usize = 200;
/// Abaixo disto a tarefa termina antes de dar tempo de pausar, então pausar não é aceito.
pub const PAUSA_MIN: i64 = 1000;

fn quando(t: &str) -> Result<NaiveDateTime> { let t = t.trim().replace(' ', "T"); ["%Y-%m-%dT%H:%M:%S", "%Y-%m-%dT%H:%M"].iter().find_map(|f| NaiveDateTime::parse_from_str(&t, f).ok()).or_else(|| chrono::NaiveDate::parse_from_str(&t, "%Y-%m-%d").ok().and_then(|d| d.and_hms_opt(0, 0, 0))).ok_or_else(|| anyhow!("data e hora inválidas: '{t}'")) }
fn iso(t: NaiveDateTime) -> String { t.format("%Y-%m-%dT%H:%M:%S").to_string() }
/// A k-ésima repetição a partir do início. Contar sempre do início mantém o dia 31 nos meses que têm dia 31.
fn repeticao(ini: NaiveDateTime, freq: &str, dias: i64, k: u32) -> Option<NaiveDateTime> { match freq { "dia" => ini.checked_add_signed(TimeDelta::days(k.into())), "dias" => ini.checked_add_signed(TimeDelta::days(dias * i64::from(k))), "semana" => ini.checked_add_signed(TimeDelta::weeks(k.into())), "mes" => ini.checked_add_months(Months::new(k)), "ano" => ini.checked_add_months(Months::new(k * 12)), _ => None } }
/// Primeira repetição depois de `t`: vezes perdidas com o app fechado não se acumulam.
fn proxima(x: &Value, t: NaiveDateTime) -> Result<Option<String>> { let ini = quando(txt(x, "inicio"))?; let f = txt(x, "freq"); if f == "uma" { return Ok(None) } let dias = x["dias"].as_i64().unwrap_or(1).max(1); for k in 1..200_000 { match repeticao(ini, f, dias, k) { Some(p) if p > t => return Ok(Some(iso(p))), Some(_) => {} None => break } } Ok(None) }

fn todas(b: &Bd) -> Result<Vec<Value>> { let mut q = b.c.prepare("SELECT def FROM _tarefas ORDER BY rowid")?; let v = q.query_map([], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?; Ok(v.iter().filter_map(|s| serde_json::from_str(s).ok()).collect()) }
fn acha(b: &Bd, id: &str) -> Result<Value> { todas(b)?.into_iter().find(|x| txt(x, "id") == id).ok_or_else(|| anyhow!("tarefa não encontrada: {id}")) }
fn poe(b: &Bd, x: &Value) -> Result<()> { b.c.execute("INSERT INTO _tarefas VALUES(?1, ?2) ON CONFLICT(id) DO UPDATE SET def = ?2", params![txt(x, "id"), x.to_string()])?; Ok(()) }
fn pedido(b: &Bd, x: &Value) -> Result<(Def, Value)> { let d = b.def(txt(x, "tabela"))?; let p = super::pedido(&d, x)?; Ok((d, p)) }

/// Cria ou altera uma tarefa. Sem repetição e sem início, roda logo.
pub fn salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let mut x = if txt(a, "id").is_empty() { json!({"ativa": true, "freq": "uma", "inicio": agora()}) } else { acha(&b, txt(a, "id"))? }; for k in ["tipo", "nome", "tabela", "exibicao", "filtro", "inativos", "inicio", "freq", "dias", "permanente", "ativa"] { if !a[k].is_null() { x[k] = a[k].clone() } }
    if x["nome"].as_str().is_none_or(|n| n.trim().is_empty()) { bail!("dê um nome à tarefa") } let d = b.def(txt(&x, "tabela"))?; x["tabela"] = d["nome"].clone();
    match txt(&x, "tipo") { "exclusao" => {} "retencao" => if d["retencao"] != true { bail!("ligue antes a retenção de longo prazo em {}", txt(&d, "plural")) }, "duplicados" => if !lista(&d, "duplicidades").iter().any(|r| r["ativa"] != false) { bail!("crie ou ligue uma regra de duplicidade antes") }, t => bail!("o tipo é exclusao, retencao ou duplicados, não '{t}'") }
    if txt(&x, "exibicao").is_empty() && lista(&x["filtro"], "condicoes").is_empty() && txt(&x, "tipo") != "duplicados" { bail!("escolha uma exibição ou um critério: sem isso a tarefa pegaria a tabela inteira") }
    if !FREQ.iter().any(|f| f.0 == txt(&x, "freq")) { bail!("repetição desconhecida: {}", txt(&x, "freq")) } if txt(&x, "freq") == "dias" && !(1..=365).contains(&x["dias"].as_i64().unwrap_or(0)) { bail!("diga de quantos em quantos dias, de 1 a 365") }
    let ini = quando(txt(&x, "inicio"))?; x["inicio"] = json!(iso(ini)); let (d, mut p) = pedido(&b, &x)?; p["n"] = json!(1); b.consultar(&d, &p)?;
    let nova = txt(&x, "id").is_empty(); if nova { x["id"] = json!(novo_id("k")); x["criada"] = json!(agora()) } if nova || !a["inicio"].is_null() || !a["freq"].is_null() || !a["dias"].is_null() { let ag = quando(&agora())?; x["proxima"] = if ini >= ag || nova { x["inicio"].clone() } else { json!(proxima(&x, ag)?) } }
    poe(&b, &x)?; b.avisa(); drop(b); super::trabalhos::acorda(c); Ok(x)
}
pub fn excluir(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let id = s(a, "id")?; acha(&b, id)?; if b.c.query_row("SELECT 1 FROM _execucoes WHERE tarefa = ? AND estado IN ('rodando', 'pausada')", [id], |_| Ok(())).optional()?.is_some() { bail!("a tarefa está em andamento; cancele a execução antes") } b.c.execute("DELETE FROM _tarefas WHERE id = ?", [id])?; b.c.execute("DELETE FROM _execucoes WHERE tarefa = ?", [id])?; b.avisa(); Ok(json!({"excluida": id})) }
const CAMPOS: &str = "id, tarefa, nome, tipo, tabela, estado, prevista, inicio, fim, total, feitos, falhas, dados";
fn linha(r: &rusqlite::Row) -> rusqlite::Result<Value> { let d: Value = serde_json::from_str(&r.get::<_, String>(12)?).unwrap_or_default(); Ok(json!({"id": r.get::<_, i64>(0)?, "tarefa": r.get::<_, Option<String>>(1)?, "nome": r.get::<_, String>(2)?, "tipo": r.get::<_, String>(3)?, "tabela": r.get::<_, String>(4)?, "estado": r.get::<_, String>(5)?, "prevista": r.get::<_, Option<String>>(6)?, "inicio": r.get::<_, Option<String>>(7)?, "fim": r.get::<_, Option<String>>(8)?, "total": r.get::<_, i64>(9)?, "feitos": r.get::<_, i64>(10)?, "falhas": r.get::<_, i64>(11)?, "erros": d["erros"], "mensagem": d["mensagem"], "grupos": d["grupos"], "permanente": d["permanente"]})) }
/// Tarefas e execuções, das mais novas para as mais velhas.
pub fn listar(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let mut q = b.c.prepare(&format!("SELECT {CAMPOS} FROM _execucoes WHERE (?1 = '' OR tarefa = ?1) AND (?2 = '' OR tipo = ?2) ORDER BY id DESC LIMIT 200"))?; let e = q.query_map([txt(a, "id"), txt(a, "tipo")], linha)?.collect::<rusqlite::Result<Vec<_>>>()?;
    let t: Vec<Value> = todas(&b)?.into_iter().filter(|x| (txt(a, "id").is_empty() || a["id"] == x["id"]) && (txt(a, "tipo").is_empty() || a["tipo"] == x["tipo"])).map(|mut x| { x["tabela_rotulo"] = b.def(txt(&x, "tabela")).map(|d| d["plural"].clone()).unwrap_or(Value::Null); x }).collect();
    Ok(json!({"tarefas": t, "execucoes": e, "repeticoes": FREQ.iter().map(|f| json!({"valor": f.0, "rotulo": f.1})).collect::<Vec<_>>()}))
}
/// Quantos registros a tarefa pegaria agora, com os primeiros títulos.
pub fn previa(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let (d, mut p) = pedido(&b, a)?; p["n"] = json!(5); let r = b.consultar(&d, &p)?; let k = txt(&d, "principal"); Ok(json!({"total": r.total, "exemplos": r.linhas.iter().map(|m| m["_texto"][k].clone()).collect::<Vec<_>>()})) }
/// Pausa, retoma, cancela ou adia.
pub fn controlar(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let faz = s(a, "faz")?;
    if faz == "adiar" { let mut x = acha(&b, txt(a, "tarefa"))?; if x["proxima"].is_null() { bail!("esta tarefa não tem próxima execução") } let t = quando(s(a, "para")?)?; if t <= quando(&agora())? { bail!("adie para um momento futuro") } x["proxima"] = json!(iso(t)); poe(&b, &x)?; b.avisa(); return Ok(x) }
    if faz == "rodar" { let mut x = acha(&b, txt(a, "tarefa"))?; x["proxima"] = json!(agora()); x["ativa"] = json!(true); poe(&b, &x)?; b.avisa(); drop(b); super::trabalhos::acorda(c); return Ok(x) }
    let id = a["execucao"].as_i64().ok_or_else(|| anyhow!("informe a execução"))?; let (e, n): (String, i64) = b.c.query_row("SELECT estado, total FROM _execucoes WHERE id = ?", [id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?.ok_or_else(|| anyhow!("execução não encontrada: {id}"))?;
    let (de, para): (&[&str], &str) = match faz { "pausar" => { if n < PAUSA_MIN { bail!("só dá para pausar tarefas com {PAUSA_MIN} registros ou mais") } (&["espera", "rodando"], "pausada") } "retomar" => (&["pausada"], "espera"), "cancelar" => (&["espera", "rodando", "pausada"], "cancelada"), _ => bail!("faz é pausar, retomar, cancelar, adiar ou rodar") }; if !de.contains(&&*e) { bail!("a execução está {}, não dá para {faz}", nome_estado(&e)) }
    b.c.execute("UPDATE _execucoes SET estado = ?2, fim = CASE WHEN ?2 = 'cancelada' THEN ?3 END WHERE id = ?1", params![id, para, agora()])?; b.avisa(); drop(b); if faz == "retomar" { super::trabalhos::acorda(c) } Ok(json!({"execucao": id, "estado": para}))
}
fn nome_estado(e: &str) -> &str { match e { "espera" => "na fila", "rodando" => "em andamento", "concluida" => "concluída", x => x } }

/// Liga ou desliga a retenção da tabela; ligar leva junto todas as filhas.
pub fn retencao(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let d = b.def(s(a, "tabela")?)?; let liga = a["ligar"] != false; let r = b.tudo(|b| { let mut fila = vec![txt(&d, "nome").to_owned()]; let mut feitas: Vec<String> = vec![]; while let Some(t) = fila.pop() { if feitas.contains(&t) { continue } let mut x = b.def(&t)?; x["retencao"] = json!(liga); b.grava_def(&x)?; if liga { for f in b.defs()?.iter() { if lista(f, "colunas").iter().any(|c| txt(c, "tipo") == "pesquisa" && txt(c, "tabela") == t) { fila.push(txt(f, "nome").to_owned()) } } } feitas.push(t) } Ok(feitas) })?;
    if !liga && todas(&b)?.iter().any(|x| x["tipo"] == "retencao" && x["tabela"] == d["nome"] && x["ativa"] != false) { let mut v = todas(&b)?; for x in v.iter_mut().filter(|x| x["tipo"] == "retencao" && x["tabela"] == d["nome"]) { x["ativa"] = json!(false); poe(&b, x)? } } b.avisa(); Ok(json!({"tabelas": r, "ligada": liga}))
}
/// Registros retidos de uma tabela, com busca e o mesmo filtro das grades. Só leitura.
pub fn retidos(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let d = b.def(s(a, "tabela")?)?; let mut q = b.c.prepare("SELECT dados, quando FROM _retidos WHERE tabela = ? ORDER BY quando DESC, rowid DESC")?; let k = norm(txt(a, "busca")); let mut o = vec![]; for l in q.query_map([txt(&d, "nome")], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? { let (m, t) = l?; let mut m: Value = serde_json::from_str(&m)?; if !k.is_empty() && !m["_texto"].as_object().is_some_and(|x| x.values().any(|v| v.as_str().is_some_and(|v| norm(v).contains(&k)))) { continue } if a["filtro"].is_object() && !passa(&d, &m, &a["filtro"])? { continue } m["_retido"] = json!(t); o.push(m) }
    let n = o.len(); let (de, q) = (a["de"].as_u64().unwrap_or(0) as usize, a["n"].as_u64().unwrap_or(100).min(5000) as usize); Ok(json!({"total": n, "registros": o.into_iter().skip(de).take(q).collect::<Vec<_>>()}))
}
/// Desfaz uma exclusão em massa: volta tudo o que ela apagou e a auditoria ainda guarda.
pub fn restaurar(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let id = a["execucao"].as_i64().ok_or_else(|| anyhow!("informe a execução"))?; let (t, d): (String, String) = b.c.query_row("SELECT tipo, dados FROM _execucoes WHERE id = ?", [id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?.ok_or_else(|| anyhow!("execução não encontrada: {id}"))?; if t != "exclusao" { bail!("só exclusões em massa podem ser desfeitas") } if serde_json::from_str::<Value>(&d)?["permanente"] == true { bail!("a exclusão foi permanente: não há o que restaurar") }
    let mut q = b.c.prepare("SELECT id FROM _auditoria WHERE origem = ? AND acao = 'excluir' ORDER BY id DESC")?; let l = q.query_map([format!("massa:{id}")], |r| r.get::<_, i64>(0))?.collect::<rusqlite::Result<Vec<_>>>()?; drop(q); let (mut n, mut f) = (0, vec![]); for i in l { match super::restaurar_registro(c, &json!({"auditoria": i})) { Ok(_) => n += 1, Err(e) => f.push(format!("{e:#}")) } } b.avisa(); Ok(json!({"restaurados": n, "falhas": f}))
}

/// Guarda o registro e as filhas dele no arquivo de retidos e tira da tabela.
fn retem(b: &Bd, d: &Def, id: &str, ex: i64, vi: &mut HashSet<String>) -> Result<()> {
    if !vi.insert(id.to_owned()) { return Ok(()) } let t = txt(d, "nome"); for f in b.defs()?.iter() { for c in lista(f, "colunas").iter().filter(|c| txt(c, "tipo") == "pesquisa" && txt(c, "tabela") == t) { let mut q = b.c.prepare(&format!("SELECT id FROM t_{} WHERE c_{} = ?", txt(f, "nome"), txt(c, "nome")))?; for i in q.query_map([id], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()? { if !vi.contains(&i) { retem(b, f, &i, ex, vi)? } } } }
    let r = b.ler(d, id)?; b.c.execute("INSERT OR REPLACE INTO _retidos VALUES(?,?,?,?,?,?)", params![t, id, agora(), r["_texto"][txt(d, "principal")].as_str().unwrap_or(""), Value::Object(r.clone()).to_string(), ex])?; b.excluir(d, &[id.to_owned()], &format!("retencao:{ex}"))?; Ok(())
}
/// Começa o que venceu, roda o que está na fila e devolve quando é a próxima.
pub fn anda(dir: &Path) -> Result<Option<String>> {
    let b = Bd::em(dir.to_path_buf())?; let ag = agora(); retoma(&b)?;
    for mut x in todas(&b)? { if x["ativa"] == false || x["proxima"].as_str().is_none_or(|p| p > &*ag) { continue } let p = x["proxima"].clone(); x["proxima"] = json!(proxima(&x, quando(&ag)?)?); let ocupada = b.c.query_row("SELECT 1 FROM _execucoes WHERE tarefa = ? AND estado IN ('espera', 'rodando', 'pausada')", [txt(&x, "id")], |_| Ok(())).optional()?.is_some(); b.tudo(|b| { poe(b, &x)?; if !ocupada { b.c.execute("INSERT INTO _execucoes(tarefa, nome, tipo, tabela, estado, prevista, dados) VALUES(?,?,?,?,'espera',?,?)", params![txt(&x, "id"), txt(&x, "nome"), txt(&x, "tipo"), txt(&x, "tabela"), p.as_str(), json!({"permanente": x["permanente"] == true, "def": x}).to_string()])?; } Ok(()) })? }
    while let Some(id) = b.c.query_row("SELECT id FROM _execucoes WHERE estado = 'espera' ORDER BY id LIMIT 1", [], |r| r.get::<_, i64>(0)).optional()? { if b.c.execute("UPDATE _execucoes SET estado = 'rodando', inicio = COALESCE(inicio, ?1), vivo = ?1 WHERE id = ?2 AND estado = 'espera'", params![agora(), id])? == 0 { continue } if let Err(e) = roda(&b, id, &mut || {}) { fim(&b, id, "falha", |d| d["mensagem"] = json!(format!("{e:#}")))? } b.avisa() }
    Ok(todas(&b)?.iter().filter(|x| x["ativa"] != false).filter_map(|x| x["proxima"].as_str().map(str::to_owned)).min())
}
fn fim(b: &Bd, id: i64, e: &str, f: impl FnOnce(&mut Value)) -> Result<()> { let t: String = b.c.query_row("SELECT dados FROM _execucoes WHERE id = ?", [id], |r| r.get(0))?; let mut d: Value = serde_json::from_str(&t)?; f(&mut d); b.c.execute("UPDATE _execucoes SET estado = ?, fim = ?, dados = ? WHERE id = ?", params![e, agora(), d.to_string(), id])?; Ok(()) }
/// Uma execução, em lotes. `entre` é chamado depois de cada lote (os testes pausam por ele).
pub fn roda(b: &Bd, id: i64, entre: &mut dyn FnMut()) -> Result<()> {
    let t: String = b.c.query_row("SELECT dados FROM _execucoes WHERE id = ?", [id], |r| r.get(0))?; let st: Value = serde_json::from_str(&t)?; let x = &st["def"]; let (d, mut p) = pedido(b, x)?; let tipo = txt(x, "tipo");
    if tipo == "duplicados" { p["n"] = json!(50_000); let r = super::duplicatas::varrer(b, &d, &p, "")?; let g = lista(&r, "grupos"); b.c.execute("UPDATE _execucoes SET total = ?, feitos = ? WHERE id = ?", params![r["olhados"].as_i64(), g.len() as i64, id])?; return fim(b, id, "concluida", |z| z["grupos"] = json!(g)) }
    // a lista é fixada no começo: o que nascer durante a tarefa fica para a próxima
    let mut resta: Vec<String> = match st["resta"].as_array() { Some(l) => l.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect(), None => { p["n"] = json!(1_000_000); let l: Vec<String> = b.consultar(&d, &p)?.linhas.iter().filter_map(|m| m["_id"].as_str().map(str::to_owned)).collect(); b.c.execute("UPDATE _execucoes SET total = ? WHERE id = ?", params![l.len() as i64, id])?; l } };
    let perm = tipo == "exclusao" && x["permanente"] == true; let mut erros: Vec<Value> = lista(&st, "erros").to_vec(); let org = if tipo == "retencao" { format!("retencao:{id}") } else { format!("massa:{id}") };
    while !resta.is_empty() {
        let lote: Vec<String> = resta.drain(..resta.len().min(LOTE)).collect(); let (mut n, mut f) = (0i64, 0i64);
        b.tudo(|b| { for i in &lote { if b.c.query_row(&format!("SELECT 1 FROM t_{} WHERE id = ?", txt(&d, "nome")), [i], |_| Ok(())).optional()?.is_none() { n += 1; continue } let r = b.tudo(|b| { if tipo == "retencao" { retem(b, &d, i, id, &mut HashSet::new()) } else { b.excluir(&d, &[i.clone()], &org).map(|_| ()) } }); match r { Ok(()) => n += 1, Err(e) => { f += 1; if erros.len() < 100 { erros.push(json!({"registro": i, "erro": format!("{e:#}")})) } } } }
            if perm { b.c.execute("DELETE FROM _auditoria WHERE origem = ?", [&org])?; } let mut z = st.clone(); z["resta"] = json!(resta); z["erros"] = json!(erros); b.c.execute("UPDATE _execucoes SET feitos = feitos + ?, falhas = falhas + ?, dados = ?, vivo = ? WHERE id = ?", params![n, f, z.to_string(), agora(), id])?; Ok(()) })?;
        entre(); let e: String = b.c.query_row("SELECT estado FROM _execucoes WHERE id = ?", [id], |r| r.get(0))?; if e == "cancelada" || e != "rodando" && !resta.is_empty() { return Ok(()) }
    }
    fim(b, id, "concluida", |z| { if let Some(m) = z.as_object_mut() { m.remove("resta"); } })
}
/// O que ficou no meio quando o app fechou (dez minutos sem dar sinal) volta para a fila e segue de onde parou.
fn retoma(b: &Bd) -> Result<()> { let l = iso(quando(&agora())? - TimeDelta::minutes(10)); b.c.execute("UPDATE _execucoes SET estado = 'espera' WHERE estado = 'rodando' AND COALESCE(vivo, '') < ?", [l])?; Ok(()) }
