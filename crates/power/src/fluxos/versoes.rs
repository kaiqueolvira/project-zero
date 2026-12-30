//! Rascunho, publicação e histórico de versões. Sem o modo rascunho, o que está salvo é o que roda.
use super::{ler, motor::dir_exec};
use crate::{dados::banco::agora, loja::Loja, txt};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{s, save, Ctx};
use std::path::PathBuf;
fn dir(c: &Ctx, n: &str) -> Result<PathBuf> { Ok(c.dir.join("versoes").join(so_core::safe_name(n)?)) }
fn so_def(d: &Value) -> Value { let mut d = d.clone(); if let Some(m) = d.as_object_mut() { m.remove("rascunho"); } d }
fn todas(c: &Ctx, n: &str) -> Result<Vec<(String, Value)>> { let mut l: Vec<(String, Value)> = std::fs::read_dir(dir(c, n)?).into_iter().flatten().flatten().filter_map(|e| Some((e.file_name().to_string_lossy().strip_suffix(".json")?.to_owned(), ler(&e.path())?))).collect(); l.sort_by(|a, b| b.0.cmp(&a.0)); Ok(l) }
/// Definição que os gatilhos e as execuções usam: a última publicada, ou a atual quando não há rascunho.
pub fn em_uso(c: &Ctx, n: &str) -> Result<Value> { let d = Loja::new(c).ler(n)?; if d["desk"]["ajustes"]["modelo"] == true { bail!("{n} é um modelo: crie um fluxo a partir dele para rodar") } if d["rascunho"] != true { return Ok(d) } todas(c, n)?.into_iter().find(|v| v.1["publicada"] == true).map(|v| v.1["def"].clone()).ok_or_else(|| anyhow!("o fluxo ainda é um rascunho. Publique para poder rodar")) }
/// Guarda uma versão; rascunhos valem 6 meses e publicadas 12.
pub fn guarda(c: &Ctx, n: &str, publicada: bool) -> Result<bool> {
    let d = so_def(&Loja::new(c).ler(n)?); let l = todas(c, n)?; if l.first().is_some_and(|v| v.1["def"] == d && (v.1["publicada"] == true || !publicada)) { return Ok(false) } let id = chrono::Local::now().format("%Y%m%d%H%M%S%3f").to_string(); save(&dir(c, n)?.join(format!("{id}.json")), json!({"quando": agora(), "publicada": publicada, "def": d}).to_string().as_bytes())?;
    let lim = |m: u32| chrono::Local::now().checked_sub_months(chrono::Months::new(m)).map(|x| x.format("%Y%m%d").to_string()).unwrap_or_default(); let (a, b) = (lim(6), lim(12)); let mut viva = true; for (i, v) in &l { let p = v["publicada"] == true; let fica = p && std::mem::take(&mut viva) && !publicada; if !fica && i.as_str() < if p { b.as_str() } else { a.as_str() } { let _ = std::fs::remove_file(dir(c, n)?.join(format!("{i}.json"))); } } Ok(true)
}
pub fn versoes(c: &Ctx, a: &Value) -> Result<Value> { let n = s(a, "fluxo")?; let d = Loja::new(c).ler(n)?; let l = todas(c, n)?; let mut pub_ = true; let at = so_def(&d); let ls: Vec<Value> = l.iter().enumerate().map(|(i, (id, v))| { let p = v["publicada"] == true; let selo = if p && std::mem::take(&mut pub_) { "publicada" } else if p { "ja_publicada" } else { "" }; let mut n = 0; let mut o = vec![]; super::motor::todas(crate::dados::banco::lista(&v["def"], "acoes"), &mut o); n += o.len(); json!({"id": id, "quando": v["quando"], "selo": selo, "ultima": i == 0, "atual": v["def"] == at, "acoes": n}) }).collect(); Ok(json!({"rascunho": d["rascunho"] == true, "publicado": l.iter().any(|v| v.1["publicada"] == true), "mudou": d["rascunho"] == true && l.iter().find(|v| v.1["publicada"] == true).is_none_or(|v| v.1["def"] != at), "versoes": ls})) }
fn uma(c: &Ctx, n: &str, id: &str) -> Result<Value> { if !id.bytes().all(|b| b.is_ascii_digit()) || id.is_empty() { bail!("versão inválida") } ler(&dir(c, n)?.join(format!("{id}.json"))).ok_or_else(|| anyhow!("versão não encontrada")) }
pub fn ver(c: &Ctx, a: &Value) -> Result<Value> { let v = uma(c, s(a, "fluxo")?, s(a, "id")?)?; Ok(v["def"].clone()) }
pub fn restaurar(c: &Ctx, a: &Value) -> Result<Value> { let n = s(a, "fluxo")?; let v = uma(c, n, s(a, "id")?)?; guarda(c, n, false)?; Loja::new(c).editar(n, |d| { let r = d["rascunho"].clone(); *d = v["def"].clone(); if !r.is_null() { d["rascunho"] = r } Ok(()) })?; Ok(json!({"ok": true})) }
pub fn salvar(c: &Ctx, a: &Value) -> Result<Value> { Ok(json!({"nova": guarda(c, s(a, "fluxo")?, false)?})) }
pub fn publicar(c: &Ctx, a: &Value) -> Result<Value> { let n = s(a, "fluxo")?; let d = Loja::new(c).ler(n)?; if let Some(p) = super::problemas(c, n, &d).iter().find(|p| txt(p, "nivel") == "erro") { bail!("{}: {}", txt(p, "acao"), txt(p, "mensagem")) } guarda(c, n, true)?; super::religa(c, n)?; Ok(json!({"ok": true})) }
/// Liga ou desliga o modo rascunho. Ao ligar, o que existe agora vira a versão publicada.
pub fn rascunho(c: &Ctx, a: &Value) -> Result<Value> { let n = s(a, "fluxo")?; let v = a["usar"].as_bool().unwrap_or(true); if v { guarda(c, n, true)?; } Loja::new(c).editar(n, |d| { d["rascunho"] = json!(v); Ok(()) })?; if !v { super::religa(c, n)?; } Ok(json!({"rascunho": v})) }
pub fn renomeia(c: &Ctx, de: &str, para: &str) { if let (Ok(a), Ok(b)) = (dir(c, de), dir(c, para)) { let _ = std::fs::rename(a, b); } let _ = dir_exec(c, para); }
