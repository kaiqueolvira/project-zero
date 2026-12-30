//! Reparo de banco danificado: um arquivo novo recebe a estrutura e todos os registros que ainda dão para ler.
use super::base::{id, objeto};
use anyhow::{bail, Context, Result};
use rusqlite::{types::Value as V, Connection, OpenFlags};
use serde_json::{json, Value};
use std::path::Path;

/// Colunas que podem ser gravadas (as geradas são calculadas de novo).
fn colunas(c: &Connection, tb: &str) -> Result<Vec<String>> { Ok(c.prepare("SELECT name FROM pragma_table_xinfo(?) WHERE hidden=0")?.query_map([tb], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?) }

/// Copia os registros pelo número interno. Num trecho ilegível, procura o próximo que abre e segue dali.
fn copia(de: &Connection, para: &Connection, tb: &str) -> Result<(usize, bool)> {
    let cs = colunas(de, tb)?; if cs.is_empty() { return Ok((0, false)) } let ls = cs.iter().map(|x| id(x)).collect::<Vec<_>>().join(","); let nt = id(tb);
    let com = de.prepare(&format!("SELECT rowid FROM {nt} LIMIT 0")).is_ok(); let alias = cs.iter().any(|x| x.eq_ignore_ascii_case("rowid"));
    let mut poe = para.prepare(&format!("INSERT OR IGNORE INTO {nt}({}{ls}) VALUES({})", if com && !alias { "rowid," } else { "" }, vec!["?"; cs.len() + usize::from(com && !alias)].join(",")))?; let (mut n, mut falhou) = (0, false);
    let mut grava = |r: &rusqlite::Row, i0: usize| -> rusqlite::Result<usize> { let v: Vec<V> = (i0..cs.len() + 1).map(|i| r.get(i)).collect::<rusqlite::Result<_>>()?; poe.execute(rusqlite::params_from_iter(v)) };
    if !com { let mut s = de.prepare(&format!("SELECT 0,{ls} FROM {nt}"))?; let mut q = s.query([])?; loop { match q.next() { Ok(Some(r)) => n += grava(r, 1)?, Ok(None) => break, Err(_) => { falhou = true; break } } } return Ok((n, falhou)) }
    let i0 = usize::from(alias); let volta_de = format!("SELECT rowid,{ls} FROM {nt} WHERE rowid<?1 ORDER BY rowid DESC"); let maior: i64 = de.query_row(&format!("SELECT rowid FROM {nt} ORDER BY rowid DESC LIMIT 1"), [], |r| r.get(0)).unwrap_or(i64::MAX);
    let mut s = de.prepare(&format!("SELECT rowid,{ls} FROM {nt} WHERE rowid>?1 ORDER BY rowid"))?; let mut ult = i64::MIN; let mut salto: i64 = 0;
    // `ult` é o último número visitado; depois de uma falha o ponto de partida avança em passos que dobram até reencontrar registros.
    loop {
        let mut q = s.query([ult])?; let mut leu = false; let mut achou = None;
        let fim = loop { match q.next() { Ok(Some(r)) => { let k: i64 = r.get(0)?; match grava(r, i0) { Ok(x) => n += x, Err(_) => falhou = true } if !leu && salto > 1 { achou = Some(k) } ult = k; leu = true; } Ok(None) => break true, Err(_) => { falhou = true; break false } } };
        drop(q); if let Some(k) = achou { let mut s = de.prepare(&volta_de)?; let mut q = s.query([k])?; while let Ok(Some(r)) = q.next() { if let Ok(x) = grava(r, i0) { if x == 0 { break } n += x } } }
        if fim { break } if leu { salto = 1 } else { salto = (salto * 2).max(1) } if ult == i64::MIN { ult = 0 } ult = ult.saturating_add(salto); if ult >= maior || salto > 1 << 40 { break }
    }
    // O que ficou depois do último trecho ilegível vem de trás para a frente.
    if falhou { let mut s = de.prepare(&volta_de)?; let mut q = s.query([i64::MAX])?; while let Ok(Some(r)) = q.next() { if let Ok(x) = grava(r, i0) { if x == 0 { break } n += x } } }
    Ok((n, falhou))
}

/// Reconstrói `p` em `novo`. Devolve o que voltou por tabela e o que não deu para trazer.
pub fn refaz(p: &Path, novo: &Path) -> Result<Value> {
    let de = Connection::open_with_flags(p, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX)?; let _ = de.execute_batch("PRAGMA cell_size_check=ON;"); super::funcoes::registra(&de)?;
    let mut itens: Vec<(String, String, String)> = vec![]; { let mut s = de.prepare("SELECT type,name,sql FROM sqlite_master WHERE sql IS NOT NULL AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\'").context("a lista de objetos do arquivo está ilegível: não há como reparar")?; let mut q = s.query([])?; while let Ok(Some(r)) = q.next() { if let (Ok(a), Ok(b), Ok(c)) = (r.get(0), r.get(1), r.get(2)) { itens.push((a, b, c)) } } }
    if !itens.iter().any(|x| x.0 == "table") { bail!("não há nenhuma tabela legível neste arquivo") }
    let para = Connection::open(novo)?; super::funcoes::registra(&para)?; if let Some((_, o)) = objeto(&de, "meta", "opcoes").ok().flatten() { for c in [&de, &para] { super::funcoes::ordem(c, o["ordemTexto"].as_str().unwrap_or(""))? } } for k in ["user_version", "application_id"] { if let Ok(v) = de.query_row(&format!("PRAGMA {k}"), [], |r| r.get::<_, i64>(0)) { let _ = para.execute_batch(&format!("PRAGMA {k}={v}")); } }
    let (mut tabelas, mut perdidos, mut com_falha, mut total) = (vec![], vec![], vec![], 0); para.execute_batch("PRAGMA foreign_keys=OFF; BEGIN")?;
    for (_, nome, sql) in itens.iter().filter(|x| x.0 == "table") { if let Err(e) = para.execute_batch(sql) { perdidos.push(format!("tabela {nome}: {e}")); continue } let (n, f) = copia(&de, &para, nome).unwrap_or((0, true)); total += n; if f { com_falha.push(nome.clone()) } if !nome.starts_with('_') { tabelas.push(json!({"tabela":nome,"registros":n,"danificada":f})) } }
    if let Ok(mut s) = de.prepare("SELECT name,seq FROM sqlite_sequence") { if let Ok(q) = s.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))) { for (n, v) in q.flatten() { let _ = para.execute("DELETE FROM sqlite_sequence WHERE name=?", [&n]); let _ = para.execute("INSERT INTO sqlite_sequence(name,seq) VALUES(?,?)", rusqlite::params![n, v]); } } }
    for ty in ["index", "view", "trigger"] { for (_, nome, sql) in itens.iter().filter(|x| x.0 == ty) { if let Err(e) = para.execute_batch(sql) { perdidos.push(format!("{nome}: {e}")) } } }
    para.execute_batch("COMMIT")?; let ok: String = para.query_row("PRAGMA integrity_check(1)", [], |r| r.get(0))?; if ok != "ok" { bail!("o arquivo refeito não passou na conferência: {ok}") }
    Ok(json!({"registros":total,"tabelas":tabelas,"danificadas":com_falha,"perdidos":perdidos}))
}

#[cfg(test)]
mod testes {
    use super::*; use std::io::{Seek, SeekFrom, Write};
    #[test]
    fn recupera_o_que_da_para_ler() {
        let dir = std::env::temp_dir().join(format!("so-reparo-{}", std::process::id())); std::fs::create_dir_all(&dir).unwrap(); let (p, d) = (dir.join("a.db"), dir.join("b.db"));
        { let c = Connection::open(&p).unwrap(); c.execute_batch("PRAGMA page_size=4096; CREATE TABLE T(ID INTEGER PRIMARY KEY AUTOINCREMENT, Nome TEXT, Dobro INTEGER AS (ID*2)); CREATE INDEX inome ON T(Nome); CREATE VIEW V AS SELECT Nome FROM T; BEGIN;").unwrap(); for i in 1..=2000 { c.execute("INSERT INTO T(Nome) VALUES(?)", [format!("registro {i} {}", "x".repeat(60))]).unwrap(); } c.execute_batch("COMMIT;").unwrap(); }
        // Estraga uma folha da tabela no meio do arquivo.
        let pg: i64 = { let c = Connection::open(&p).unwrap(); let r: i64 = c.query_row("PRAGMA page_count", [], |r| r.get(0)).unwrap(); r }; let mut f = std::fs::OpenOptions::new().write(true).open(&p).unwrap(); f.seek(SeekFrom::Start((pg as u64 / 2) * 4096)).unwrap(); f.write_all(&[0xA5; 4096]).unwrap(); drop(f);
        let r = refaz(&p, &d).unwrap(); let n = r["registros"].as_i64().unwrap(); assert!(n > 1500 && n <= 2000, "{r}"); let c = Connection::open(&d).unwrap(); let (q, m): (i64, i64) = c.query_row("SELECT COUNT(*),MAX(Dobro) FROM T", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap(); assert_eq!((q, m), (n, 4000)); assert_eq!(c.query_row("SELECT COUNT(*) FROM V", [], |r| r.get::<_, i64>(0)).unwrap(), n); drop(c); let _ = std::fs::remove_dir_all(&dir);
    }
}
