//! Fluxos de dados: consultas de um relatório do Power Query carregadas em tabelas (ou guardadas só para análise), na hora
//! ou por agenda, com histórico. A edição das etapas é a do app de relatórios; aqui ficam destino, de-para, chave e agenda.
use super::{banco::{agora, coluna, lista, slug, Bd}, fusos, trazer};
use crate::{bi, novo_id, txt};
use anyhow::{anyhow, bail, Result};
use chrono::{Datelike, NaiveDateTime, TimeDelta, TimeZone};
use rusqlite::{params, OptionalExtension};
use serde_json::{json, Value};
use so_core::{s, Ctx};
use std::path::{Path, PathBuf};

pub const TABELAS: &str = "CREATE TABLE IF NOT EXISTS _cargas(id TEXT PRIMARY KEY, def TEXT NOT NULL); CREATE TABLE IF NOT EXISTS _cargas_hist(id INTEGER PRIMARY KEY AUTOINCREMENT, carga TEXT, inicio TEXT, fim TEXT, estado TEXT, origem TEXT, dados TEXT NOT NULL DEFAULT '{}');";
const F: &str = "%Y-%m-%dT%H:%M:%S";
/// Passo mínimo da atualização por frequência, em minutos.
const PASSO: i64 = 30;

fn hora(t: &str) -> Result<NaiveDateTime> { let t = t.trim().replace(' ', "T"); let t = t.trim_end_matches('Z'); [F, "%Y-%m-%dT%H:%M"].iter().find_map(|f| NaiveDateTime::parse_from_str(t, f).ok()).ok_or_else(|| anyhow!("data e hora inválidas: '{t}'")) }
fn todas(b: &Bd) -> Result<Vec<Value>> { let mut q = b.c.prepare("SELECT def FROM _cargas ORDER BY rowid")?; let v = q.query_map([], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?; Ok(v.iter().filter_map(|s| serde_json::from_str(s).ok()).collect()) }
fn acha(b: &Bd, id: &str) -> Result<Value> { todas(b)?.into_iter().find(|x| txt(x, "id") == id || crate::fx::igual(txt(x, "nome"), id)).ok_or_else(|| anyhow!("fluxo de dados não encontrado: {id}")) }
fn poe(b: &Bd, x: &Value) -> Result<()> { b.c.execute("INSERT INTO _cargas VALUES(?1, ?2) ON CONFLICT(id) DO UPDATE SET def = ?2", params![txt(x, "id"), x.to_string()])?; Ok(()) }
/// O app de relatórios, na mesma pasta de documentos.
fn no_bi(dir: &Path) -> Result<Ctx> { Ok(Ctx { dir: dir.parent().ok_or_else(|| anyhow!("pasta de dados inválida"))?.join("bi"), headless: true }) }
fn loja(dir: &Path) -> Result<crate::loja::Loja> { let c = no_bi(dir)?; std::fs::create_dir_all(&c.dir)?; Ok(crate::loja::Loja::new(&c)) }
fn doc(dir: &Path, rel: &str) -> Result<Value> { loja(dir)?.ler(rel).map_err(|_| anyhow!("o relatório '{rel}', onde ficam as consultas, não existe mais")) }
/// Lê o resultado de uma consulta, com pilha grande: código M é recursivo.
fn avalia(dir: &Path, d: &Value, q: &str) -> Result<bi::tabela::Tab> { let p = no_bi(dir)?.dir; std::thread::scope(|s| std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(s, || bi::modelo::avaliar(d, q, usize::MAX, &p).map(|t| (*t).clone()))?.join().map_err(|_| anyhow!("erro interno ao calcular a consulta"))?) }

/// Agenda: {tipo: manual} | {tipo: frequencia, minutos, inicio (UTC)} | {tipo: horarios, dias: [0 = domingo..6], horas: ["08:00"], fuso}.
fn agenda(a: &Value) -> Result<Value> {
    Ok(match txt(a, "tipo") {
        "" | "manual" => json!({"tipo": "manual"}),
        "frequencia" => { let m = a["minutos"].as_i64().unwrap_or(0); if m < PASSO || m % PASSO != 0 { bail!("a frequência vai em passos de {PASSO} minutos") } if m > 60 * 24 * 365 { bail!("a frequência vai até um ano") } let i = if txt(a, "inicio").is_empty() { chrono::Utc::now().naive_utc() } else { hora(txt(a, "inicio"))? }; json!({"tipo": "frequencia", "minutos": m, "inicio": format!("{}Z", i.format(F))}) }
        "horarios" => { let mut ds: Vec<i64> = lista(a, "dias").iter().filter_map(|d| d.as_i64().or_else(|| d.as_str()?.parse().ok())).collect(); ds.sort(); ds.dedup(); if ds.is_empty() { ds = (0..7).collect() } if ds.iter().any(|d| !(0..=6).contains(d)) { bail!("os dias vão de 0 (domingo) a 6 (sábado)") } let mut hs = vec![]; for h in lista(a, "horas") { let h = h.as_str().unwrap_or("").trim(); let t = chrono::NaiveTime::parse_from_str(h, "%H:%M").map_err(|_| anyhow!("horário inválido: '{h}'"))?; let t = t.format("%H:%M").to_string(); if !hs.contains(&t) { hs.push(t) } } if hs.is_empty() { bail!("diga ao menos um horário") } if hs.len() > 48 { bail!("use até 48 horários por dia") } hs.sort(); let f = a["fuso"].as_i64().or_else(|| a["fuso"].as_str().and_then(|x| x.parse().ok())); if let Some(f) = f { fusos::acha(f)?; } json!({"tipo": "horarios", "dias": ds, "horas": hs, "fuso": f}) }
        t => bail!("a agenda é manual, frequencia ou horarios, não '{t}'"),
    })
}
/// Próxima vez depois de `t` (UTC). Horário que não existe na virada do horário de verão passa para o próximo.
fn proxima(g: &Value, t: NaiveDateTime) -> Result<Option<NaiveDateTime>> {
    match txt(g, "tipo") {
        "frequencia" => { let (i, m) = (hora(txt(g, "inicio"))?, g["minutos"].as_i64().unwrap_or(PASSO).max(1)); if i > t { return Ok(Some(i)) } let k = (t - i).num_minutes() / m + 1; Ok(Some(i + TimeDelta::minutes(k * m))) }
        "horarios" => { let z = g["fuso"].as_i64().map(fusos::acha).transpose()?; let local = |u: NaiveDateTime| match z { Some(z) => z.from_utc_datetime(&u).naive_local(), None => chrono::Local.from_utc_datetime(&u).naive_local() }; let utc = |l: NaiveDateTime| match z { Some(z) => z.from_local_datetime(&l).earliest().map(|x| x.naive_utc()), None => chrono::Local.from_local_datetime(&l).earliest().map(|x| x.naive_utc()) }; let hoje = local(t).date();
            for n in 0..9 { let d = hoje + TimeDelta::days(n); if !lista(g, "dias").iter().any(|x| x.as_i64() == Some(d.weekday().num_days_from_sunday().into())) { continue } for h in lista(g, "horas") { let Ok(h) = chrono::NaiveTime::parse_from_str(h.as_str().unwrap_or(""), "%H:%M") else { continue }; if let Some(u) = utc(d.and_time(h)).filter(|u| *u > t) { return Ok(Some(u)) } } } Ok(None) }
        _ => Ok(None),
    }
}
/// UTC para a hora do computador, que é a que o vigia usa.
fn aqui(u: NaiveDateTime) -> String { chrono::Local.from_utc_datetime(&u).format(F).to_string() }
fn marca(x: &mut Value) -> Result<()> { x["proxima"] = if x["ativa"] == false { Value::Null } else { json!(proxima(&x["agenda"], chrono::Utc::now().naive_utc())?.map(aqui)) }; Ok(()) }

/// Fluxos de dados com a última carga de cada um.
pub fn listar(c: &Ctx, _: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let mut o = todas(&b)?; for x in &mut o { let u = b.c.query_row("SELECT id, inicio, fim, estado, dados FROM _cargas_hist WHERE carga = ? ORDER BY id DESC LIMIT 1", [txt(x, "id")], linha).optional()?; x["ultima"] = json!(u) } o.sort_by_key(|x| txt(x, "nome").to_lowercase()); Ok(json!(o)) }
fn linha(r: &rusqlite::Row) -> rusqlite::Result<Value> { Ok(json!({"id": r.get::<_, i64>(0)?, "inicio": r.get::<_, String>(1)?, "fim": r.get::<_, Option<String>>(2)?, "estado": r.get::<_, String>(3)?, "itens": serde_json::from_str::<Value>(&r.get::<_, String>(4)?).unwrap_or(Value::Null)["itens"], "erro": serde_json::from_str::<Value>(&r.get::<_, String>(4)?).unwrap_or(Value::Null)["erro"]})) }
/// Cria ou altera. Sem relatório, cria um para as consultas.
pub fn salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let nova = txt(a, "id").is_empty(); let mut x = if nova { json!({"ativa": true, "destino": "tabela", "descricao": "", "itens": [], "agenda": {"tipo": "manual"}}) } else { acha(&b, txt(a, "id"))? };
    for k in ["nome", "descricao", "ativa", "relatorio"] { if !a[k].is_null() { x[k] = a[k].clone() } } let n = txt(&x, "nome").trim().to_owned(); if n.is_empty() { bail!("dê um nome ao fluxo de dados") } x["nome"] = json!(n); if todas(&b)?.iter().any(|y| y["id"] != x["id"] && crate::fx::igual(txt(y, "nome"), &n)) { bail!("já existe o fluxo de dados '{n}'") }
    if !txt(a, "destino").is_empty() { if !["tabela", "analise"].contains(&txt(a, "destino")) { bail!("o destino é tabela ou analise") } if !nova && a["destino"] != x["destino"] { bail!("o destino não muda depois de criado") } x["destino"] = a["destino"].clone() }
    if a["agenda"].is_object() { x["agenda"] = agenda(&a["agenda"])? }
    if txt(&x, "relatorio").is_empty() { let l = loja(&c.dir)?; let base = format!("Fluxo de dados {}", n.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], " ")); let r = l.livre(&base); bi::criar_em(&no_bi(&c.dir)?, &r)?; x["relatorio"] = json!(r) } let d = doc(&c.dir, txt(&x, "relatorio"))?;
    if let Some(l) = a["itens"].as_array() { let mut o = vec![]; for i in l { let q = bi::modelo::consulta(&d, s(i, "consulta")?)?; let mut z = json!({"consulta": q["nome"], "chave": txt(i, "chave"), "tirar_ausentes": i["tirar_ausentes"] == true});
        if x["destino"] == "tabela" { if i["nova"].is_object() { if txt(&i["nova"], "rotulo").trim().is_empty() { bail!("dê um nome à tabela nova") } z["nova"] = i["nova"].clone() } else { let t = b.def(s(i, "tabela")?)?; z["tabela"] = t["nome"].clone(); if let Some(m) = i["mapa"].as_object() { for v in m.values() { let v = v.as_str().unwrap_or(""); if !v.is_empty() && v != "_id" { coluna(&t, v)?; } } z["mapa"] = i["mapa"].clone() } if z["tirar_ausentes"] == true && txt(i, "chave").is_empty() { bail!("para tirar os registros que saíram da origem, escolha a chave") } } } o.push(z) } x["itens"] = json!(o) }
    if nova { x["id"] = json!(novo_id("fd")); x["criado"] = json!(agora()) } marca(&mut x)?; poe(&b, &x)?; b.avisa(); drop(b); super::trabalhos::acorda(c); Ok(x)
}
/// Exclui o fluxo e o histórico. As consultas (relatório) e os dados já carregados ficam, salvo se pedir as consultas também.
pub fn excluir(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let x = acha(&b, s(a, "id")?)?; let id = txt(&x, "id"); b.c.execute("DELETE FROM _cargas WHERE id = ?", [id])?; b.c.execute("DELETE FROM _cargas_hist WHERE carga = ?", [id])?; if a["consultas"] == true && !todas(&b)?.iter().any(|y| y["relatorio"] == x["relatorio"]) { let _ = loja(&c.dir)?.excluir(txt(&x, "relatorio")); } b.avisa(); Ok(json!({"excluido": id})) }
/// Consultas do fluxo com colunas, amostra e o de-para sugerido para a tabela dada.
pub fn ver(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let x = acha(&b, s(a, "id")?)?; let d = doc(&c.dir, txt(&x, "relatorio"))?; let mut o = vec![]; for q in lista(&d, "consultas") { let n = txt(q, "nome"); if !txt(a, "consulta").is_empty() && txt(a, "consulta") != n { continue } if q["fonte"]["tipo"] == "parametro" { continue }
        let mut j = match avalia(&c.dir, &d, n) { Ok(t) => { let mut j = t.json(0, 10); let ja = lista(&x, "itens").iter().find(|i| txt(i, "consulta") == n); let alvo = if txt(a, "tabela").is_empty() { ja.map(|i| txt(i, "tabela")).unwrap_or("") } else { txt(a, "tabela") }; if !alvo.is_empty() { if let Ok(t2) = b.def(alvo) { j["tabela"] = t2["nome"].clone(); j["mapa"] = match ja.filter(|i| i["tabela"] == t2["nome"] && i["mapa"].is_object()) { Some(i) => i["mapa"].clone(), None => json!(trazer::sugere(&t2, &t).0) } } } j } Err(e) => json!({"erro": format!("{e:#}"), "colunas": []}) }; j["nome"] = json!(n); o.push(j) } Ok(json!({"fluxo": x, "consultas": o}))
}
/// Uma carga de cada vez por fluxo. Cada consulta entra por inteiro ou não entra.
pub fn rodar(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let x = acha(&b, s(a, "id")?)?; carrega(&c.dir, &b, &x, "pessoa") }
fn carrega(dir: &Path, b: &Bd, x: &Value, origem: &str) -> Result<Value> {
    let id = txt(x, "id"); b.c.execute("UPDATE _cargas_hist SET estado = 'falhou', fim = ?1, dados = ?2 WHERE estado = 'rodando' AND inicio < ?3", params![agora(), json!({"erro": "o app fechou no meio da carga", "itens": []}).to_string(), (chrono::Local::now().naive_local() - TimeDelta::hours(6)).format(F).to_string()])?;
    if b.c.query_row("SELECT 1 FROM _cargas_hist WHERE carga = ? AND estado = 'rodando'", [id], |_| Ok(())).optional()?.is_some() { bail!("este fluxo de dados já está atualizando") } b.c.execute("INSERT INTO _cargas_hist(carga, inicio, estado, origem) VALUES(?,?,'rodando',?)", params![id, agora(), origem])?; let h = b.c.last_insert_rowid(); b.avisa();
    let mut its = vec![]; let mut falhou = 0; let r = (|| -> Result<()> {
        let rel = txt(x, "relatorio"); let _ = bi::reler(&no_bi(dir)?, rel); let d = doc(dir, rel)?; if lista(x, "itens").is_empty() { bail!("escolha para onde vai cada consulta antes de atualizar") } let mut novo = x.clone();
        for (i, it) in lista(x, "itens").iter().enumerate() { let q = txt(it, "consulta"); let t0 = std::time::Instant::now(); let mut o = json!({"consulta": q}); let r = (|| -> Result<Value> { let t = avalia(dir, &d, q)?; let n = t.rows.len(); if x["destino"] == "analise" { return guarda(dir, x, q, &t) } b.tudo(|b| { let mut it = it.clone(); if it["nova"].is_object() { it["mapa"] = Value::Null } let (rs, tab, mapa) = trazer::carga(b, &it, q, t)?; novo["itens"][i]["tabela"] = json!(tab); if novo["itens"][i]["nova"].is_object() { novo["itens"][i]["mapa"] = mapa; if let Some(m) = novo["itens"][i].as_object_mut() { m.shift_remove("nova"); } } let mut rs = rs; rs["linhas"] = json!(n); Ok(rs) }) })();
            match r { Ok(v) => { for (k, v) in v.as_object().into_iter().flatten() { o[k.as_str()] = v.clone() } } Err(e) => { falhou += 1; o["erro"] = json!(format!("{e:#}")) } } o["ms"] = json!(t0.elapsed().as_millis() as u64); its.push(o) }
        if novo != *x { let mut z = acha(b, id)?; z["itens"] = novo["itens"].clone(); poe(b, &z)? } Ok(())
    })();
    let mut dd = json!({"itens": its}); let est = match &r { Err(e) => { dd["erro"] = json!(format!("{e:#}")); "falhou" } Ok(()) if falhou == 0 => "concluida", Ok(()) if falhou < its.len() => "parcial", _ => "falhou" };
    b.c.execute("UPDATE _cargas_hist SET estado = ?2, fim = ?3, dados = ?4 WHERE id = ?1", params![h, est, agora(), dd.to_string()])?; b.c.execute("DELETE FROM _cargas_hist WHERE carga = ?1 AND id NOT IN (SELECT id FROM _cargas_hist WHERE carga = ?1 ORDER BY id DESC LIMIT 200)", [id])?; b.avisa(); dd["estado"] = json!(est); dd["execucao"] = json!(h); Ok(dd)
}
/// Só análise: um CSV por consulta e a descrição das colunas, numa pasta que outros programas também leem.
fn guarda(dir: &Path, x: &Value, q: &str, t: &bi::tabela::Tab) -> Result<Value> {
    let p: PathBuf = dir.join("analise").join(slug(txt(x, "nome"))); std::fs::create_dir_all(&p)?; let nome = format!("{}.csv", slug(q)); let tmp = p.join(format!("{nome}.tmp")); std::fs::write(&tmp, bi::csv_de(t)?)?; std::fs::rename(&tmp, p.join(&nome))?;
    let m = p.join("model.json"); let mut d: Value = std::fs::read(&m).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_else(|| json!({"name": x["nome"], "version": "1.0", "entities": []})); let l = super::arr(&mut d, "entities"); l.retain(|e| txt(e, "name") != q); let ats: Vec<Value> = t.cols.iter().zip(&t.tipos).map(|(c, tp)| json!({"name": c, "dataType": match tp.as_str() { "inteiro" => "int64", "decimal" | "percentual" => "double", "moeda" => "decimal", "data" => "date", "datahora" => "dateTime", "logico" => "boolean", _ => "string" }})).collect(); l.push(json!({"$type": "LocalEntity", "name": q, "attributes": ats, "partitions": [{"name": "Parte", "location": nome}]})); d["modifiedTime"] = json!(fusos::agora_utc()); std::fs::write(&m, serde_json::to_vec_pretty(&d)?)?;
    Ok(json!({"linhas": t.rows.len(), "arquivo": p.join(&nome).to_string_lossy()}))
}
/// Histórico das cargas; com formato csv, o arquivo para baixar.
pub fn historico(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let x = acha(&b, s(a, "id")?)?; let mut q = b.c.prepare("SELECT id, inicio, fim, estado, dados FROM _cargas_hist WHERE carga = ? ORDER BY id DESC LIMIT 200")?; let l = q.query_map([txt(&x, "id")], linha)?.collect::<rusqlite::Result<Vec<_>>>()?; if txt(a, "formato") != "csv" { return Ok(json!(l)) }
    let mut w = csv::WriterBuilder::new().delimiter(b';').from_writer(vec![0xEF, 0xBB, 0xBF]); w.write_record(["Fluxo de dados", "Início", "Fim", "Situação", "Consulta", "Tabela", "Linhas", "Criados", "Atualizados", "Excluídos", "Falhas", "Duração (ms)", "Erro"])?; let n = |v: &Value| if v.is_null() { String::new() } else { v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string()) };
    for h in &l { let vazio = [json!({})]; let its = h["itens"].as_array().map(Vec::as_slice).filter(|l| !l.is_empty()).unwrap_or(&vazio); for i in its { w.write_record([txt(&x, "nome"), txt(h, "inicio"), txt(h, "fim"), nome_estado(txt(h, "estado")), txt(i, "consulta"), txt(i, "tabela"), &n(&i["linhas"]), &n(&i["criados"]), &n(&i["atualizados"]), &n(&i["excluidos"]), &n(&i["falhas"]), &n(&i["ms"]), if h["erro"].is_null() { txt(i, "erro") } else { txt(h, "erro") }])? } }
    crate::saida(a, &format!("{} - histórico.csv", txt(&x, "nome")), "text/csv", &w.into_inner().map_err(|e| anyhow!("{e}"))?)
}
fn nome_estado(e: &str) -> &str { match e { "concluida" => "Concluída", "parcial" => "Concluída em parte", "falhou" => "Falhou", _ => "Em andamento" } }
/// Roda o que venceu e devolve quando é o próximo.
pub fn anda(dir: &Path) -> Result<Option<String>> {
    let b = Bd::em(dir.to_path_buf())?; let ag = agora(); for mut x in todas(&b)? { if x["ativa"] == false || x["proxima"].as_str().is_none_or(|p| p > &*ag) { continue } marca(&mut x)?; poe(&b, &x)?; if let Err(e) = carrega(dir, &b, &x, "agenda") { eprintln!("fluxo de dados: {e:#}") } }
    Ok(todas(&b)?.iter().filter(|x| x["ativa"] != false).filter_map(|x| x["proxima"].as_str().map(str::to_owned)).min())
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn agenda_da_carga() {
        let t = |s: &str| hora(s).unwrap(); let p = |g: &Value, s: &str| proxima(g, t(s)).unwrap().map(|x| x.format("%Y-%m-%dT%H:%M").to_string()).unwrap_or_default();
        let g = agenda(&json!({"tipo": "frequencia", "minutos": 90, "inicio": "2026-01-01T00:15"})).unwrap(); assert_eq!(p(&g, "2025-12-31T00:00"), "2026-01-01T00:15"); assert_eq!(p(&g, "2026-01-01T00:15"), "2026-01-01T01:45"); assert_eq!(p(&g, "2026-01-01T04:00"), "2026-01-01T04:45");
        for m in [0, 15, 45] { assert!(agenda(&json!({"tipo": "frequencia", "minutos": m})).is_err()) }
        // 65 é Brasília (UTC-3); 02/01/2026 é sexta (5)
        let g = agenda(&json!({"tipo": "horarios", "dias": [5], "horas": ["18:30", "08:00", "08:00"], "fuso": 65})).unwrap(); assert_eq!(g["horas"], json!(["08:00", "18:30"])); assert_eq!(p(&g, "2026-01-01T12:00"), "2026-01-02T11:00"); assert_eq!(p(&g, "2026-01-02T11:00"), "2026-01-02T21:30"); assert_eq!(p(&g, "2026-01-02T21:30"), "2026-01-09T11:00");
        let g = agenda(&json!({"tipo": "horarios", "horas": ["23:30"], "fuso": 65})).unwrap(); assert_eq!(p(&g, "2026-01-01T12:00"), "2026-01-02T02:30"); assert!(agenda(&json!({"tipo": "horarios", "horas": []})).is_err() && agenda(&json!({"tipo": "horarios", "horas": ["25:00"]})).is_err() && agenda(&json!({"tipo": "horarios", "dias": [7], "horas": ["08:00"]})).is_err());
    }
}
