//! Banco com senha: no disco fica o arquivo cifrado (.dbs, AES-256 com verificação); a cópia de trabalho (.db) só existe com o banco aberto.
use crate::{cena::senha, comum::titulo}; use anyhow::{bail, Result}; use serde_json::{json, Value};
use std::{collections::HashMap, io::Write, path::{Path, PathBuf}, sync::{LazyLock, Mutex}};
static CHAVES: LazyLock<Mutex<HashMap<PathBuf, String>>> = LazyLock::new(Default::default);
pub fn cofre(p: &Path) -> PathBuf { p.with_extension("dbs") }
/// Barra qualquer comando em banco com senha que ainda não foi aberto nesta execução.
pub fn guarda(p: &Path) -> Result<()> { if cofre(p).exists() && !CHAVES.lock().unwrap().contains_key(p) { bail!("CIFRADO: \"{}\" pede senha para abrir", titulo(p)) } Ok(()) }
/// Zera e apaga a cópia de trabalho.
fn apaga(p: &Path) -> Result<()> { let t = p.to_string_lossy(); for x in [t.to_string(), format!("{t}-wal"), format!("{t}-shm"), format!("{t}-journal")] { let x = PathBuf::from(x); if !x.exists() { continue } if let (Ok(m), Ok(mut f)) = (x.metadata(), std::fs::OpenOptions::new().write(true).open(&x)) { let z = vec![0u8; 1 << 16]; let mut n = m.len(); while n > 0 { let k = n.min(z.len() as u64) as usize; if f.write_all(&z[..k]).is_err() { break } n -= k as u64 } let _ = f.sync_all(); } std::fs::remove_file(&x)? } Ok(()) }
fn tranca(p: &Path, s: &str) -> Result<()> { { let q = super::base::abre(p, true)?; let _ = q.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(())); } let d = senha::tranca(&std::fs::read(p)?, s)?; let t = p.with_extension("dbs.tmp"); std::fs::write(&t, d)?; std::fs::rename(&t, cofre(p))?; Ok(()) }
/// Ações: por (cifra), abrir, fechar (cifra de novo e apaga a cópia aberta), tirar.
pub fn executa(p: &Path, acao: &str, s: &str) -> Result<Value> {
    let c = cofre(p); let confere = || -> Result<Vec<u8>> { senha::destranca(&std::fs::read(&c)?, s).map_err(|_| anyhow::anyhow!("senha incorreta")) };
    match acao {
        "estado" => return Ok(json!({"cifrado":c.exists()})),
        "por" => { guarda(p)?; if !p.exists() { bail!("banco não encontrado: {}", titulo(p)) } if s.chars().count() < 4 { bail!("use uma senha de 4 letras ou mais") } tranca(p, s)?; CHAVES.lock().unwrap().insert(p.into(), s.into()); }
        "abrir" => { if !c.exists() { return Ok(json!({"cifrado":false})) } let d = confere()?; if !d.starts_with(b"SQLite format 3\0") { bail!("senha incorreta") } if !p.exists() { std::fs::write(p, d)? } CHAVES.lock().unwrap().insert(p.into(), s.into()); }
        "fechar" => { let k = CHAVES.lock().unwrap().get(p).cloned(); let Some(k) = k else { return Ok(json!({"cifrado":c.exists()})) }; if p.exists() { tranca(p, &k)?; apaga(p)? } CHAVES.lock().unwrap().remove(p); }
        "tirar" => { if !c.exists() { bail!("este banco não tem senha") } let d = confere()?; if !p.exists() { std::fs::write(p, d)? } std::fs::remove_file(&c)?; CHAVES.lock().unwrap().remove(p); return Ok(json!({"cifrado":false})) }
        x => bail!("ação desconhecida: {x}")
    } Ok(json!({"cifrado":true}))
}
