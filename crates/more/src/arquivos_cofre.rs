//! Cofre: arquivos cifrados (AES-256-GCM) com chave tirada da senha (Argon2id). Sem a senha não há como recuperar.
use crate::base::*;
use aes_gcm::{aead::{rand_core::RngCore, Aead, KeyInit}, Aes256Gcm, Nonce};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{save, Ctx};
use std::{path::PathBuf, sync::Mutex, time::{Duration, Instant}};

/// Fecha sozinho depois deste tempo sem uso.
pub const MINUTOS: u64 = 20; const MAX: u64 = 500 << 20;
struct Aberto { dir: PathBuf, chave: [u8; 32], uso: Instant }
static ABERTO: Mutex<Vec<Aberto>> = Mutex::new(vec![]);
fn dir(c: &Ctx) -> PathBuf { c.dir.join("cofre") }
fn prazo() -> Duration { std::env::var("SO_COFRE_SEG").ok().and_then(|x| x.parse().ok()).map(Duration::from_secs).unwrap_or(Duration::from_secs(MINUTOS * 60)) }
pub fn deriva(senha: &str, sal: &[u8]) -> Result<[u8; 32]> { let mut k = [0u8; 32]; argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, argon2::Params::new(if cfg!(debug_assertions) { 8 * 1024 } else { 64 * 1024 }, 3, 1, Some(32)).map_err(|e| anyhow!("{e}"))?).hash_password_into(senha.as_bytes(), sal, &mut k).map_err(|e| anyhow!("{e}"))?; Ok(k) }
pub fn aleatorio<const N: usize>() -> [u8; N] { let mut b = [0u8; N]; aes_gcm::aead::OsRng.fill_bytes(&mut b); b }
pub fn cifra(k: &[u8; 32], b: &[u8], nome: &str) -> Result<Vec<u8>> { let n: [u8; 12] = aleatorio(); let c = Aes256Gcm::new(k.into()).encrypt(Nonce::from_slice(&n), aes_gcm::aead::Payload { msg: b, aad: nome.as_bytes() }).map_err(|_| anyhow!("não consegui cifrar"))?; Ok([n.as_slice(), &c].concat()) }
pub fn decifra(k: &[u8; 32], b: &[u8], nome: &str) -> Result<Vec<u8>> { if b.len() < 28 { bail!("arquivo do cofre danificado") } Aes256Gcm::new(k.into()).decrypt(Nonce::from_slice(&b[..12]), aes_gcm::aead::Payload { msg: &b[12..], aad: nome.as_bytes() }).map_err(|_| anyhow!("senha errada ou arquivo danificado")) }
fn conf(c: &Ctx) -> Option<Value> { serde_json::from_slice(&std::fs::read(dir(c).join("cofre.json")).ok()?).ok() }
fn chave(c: &Ctx) -> Result<[u8; 32]> { let mut l = ABERTO.lock().unwrap_or_else(|e| e.into_inner()); l.retain(|x| x.uso.elapsed() < prazo()); let d = dir(c); let x = l.iter_mut().find(|x| x.dir == d).ok_or_else(|| anyhow!("o cofre está trancado"))?; x.uso = Instant::now(); Ok(x.chave) }
pub fn estado(c: &Ctx) -> Value { let mut l = ABERTO.lock().unwrap_or_else(|e| e.into_inner()); l.retain(|x| x.uso.elapsed() < prazo()); let d = dir(c); let a = l.iter().find(|x| x.dir == d); json!({"criado":conf(c).is_some(),"aberto":a.is_some(),"fecha_em":a.map(|x| (prazo() - x.uso.elapsed().min(prazo())).as_secs()),"minutos":MINUTOS}) }
fn senha_ok(s: &str) -> Result<()> { if s.chars().count() < 6 { bail!("a senha do cofre precisa de ao menos 6 letras ou números") } Ok(()) }
fn destranca(c: &Ctx, k: [u8; 32]) { let mut l = ABERTO.lock().unwrap_or_else(|e| e.into_inner()); let d = dir(c); l.retain(|x| x.dir != d); l.push(Aberto { dir: d, chave: k, uso: Instant::now() }) }
/// A chave dos arquivos é sorteada; a senha só abre essa chave, então trocar a senha não refaz o cofre.
pub fn criar(c: &Ctx, senha: &str) -> Result<()> { senha_ok(senha)?; if conf(c).is_some() { bail!("o cofre já existe") } let k: [u8; 32] = aleatorio(); fecha_chave(c, senha, &k)?; destranca(c, k); lista_grava(c, &k, &json!([])) }
fn fecha_chave(c: &Ctx, senha: &str, k: &[u8; 32]) -> Result<()> { let sal: [u8; 16] = aleatorio(); let x = cifra(&deriva(senha, &sal)?, k, "chave")?; save(&dir(c).join("cofre.json"), json!({"versao":1,"sal":b64(&sal),"chave":b64(&x)}).to_string().as_bytes()) }
fn chave_da_senha(c: &Ctx, senha: &str) -> Result<[u8; 32]> { let x = conf(c).ok_or_else(|| anyhow!("crie o cofre primeiro"))?; let k = decifra(&deriva(senha, &de_b64(txt(&x, "sal"))?)?, &de_b64(txt(&x, "chave"))?, "chave").map_err(|_| anyhow!("senha errada"))?; k.try_into().map_err(|_| anyhow!("cofre danificado")) }
pub fn abrir(c: &Ctx, senha: &str) -> Result<()> { let k = chave_da_senha(c, senha)?; destranca(c, k); Ok(()) }
pub fn trancar(c: &Ctx) { let d = dir(c); ABERTO.lock().unwrap_or_else(|e| e.into_inner()).retain(|x| x.dir != d) }
pub fn trocar(c: &Ctx, velha: &str, nova: &str) -> Result<()> { senha_ok(nova)?; let k = chave_da_senha(c, velha)?; fecha_chave(c, nova, &k)?; destranca(c, k); Ok(()) }
fn lista_le(c: &Ctx, k: &[u8; 32]) -> Result<Vec<Value>> { Ok(serde_json::from_slice(&decifra(k, &std::fs::read(dir(c).join("lista"))?, "lista")?)?) }
fn lista_grava(c: &Ctx, k: &[u8; 32], v: &Value) -> Result<()> { save(&dir(c).join("lista"), &cifra(k, v.to_string().as_bytes(), "lista")?) }
pub fn listar(c: &Ctx) -> Result<Vec<Value>> { lista_le(c, &chave(c)?) }
/// Guarda e confere lendo de volta, antes de o original ser apagado.
pub fn guardar(c: &Ctx, nome: &str, de: &str, b: &[u8]) -> Result<String> { if b.len() as u64 > MAX { bail!("o cofre aceita arquivos de até 500 MB") } let k = chave(c)?; let i = id(); let p = dir(c).join(&i); save(&p, &cifra(&k, b, &i)?)?; if decifra(&k, &std::fs::read(&p)?, &i)? != b { let _ = std::fs::remove_file(p); bail!("não consegui conferir {nome} no cofre") } let mut l = lista_le(c, &k)?; l.push(json!({"id":i,"nome":nome,"de":de,"tam":b.len(),"tipo":tipo(nome),"quando":agora()})); lista_grava(c, &k, &json!(l))?; Ok(i) }
pub fn ler_um(c: &Ctx, i: &str) -> Result<(Value, Vec<u8>)> { let k = chave(c)?; let x = lista_le(c, &k)?.into_iter().find(|x| x["id"] == i).ok_or_else(|| anyhow!("não está no cofre: {i}"))?; let b = decifra(&k, &std::fs::read(dir(c).join(so_core::safe_name(i)?))?, i)?; Ok((x, b)) }
pub fn tirar_um(c: &Ctx, i: &str) -> Result<()> { let k = chave(c)?; let mut l = lista_le(c, &k)?; l.retain(|x| x["id"] != i); lista_grava(c, &k, &json!(l))?; let _ = std::fs::remove_file(dir(c).join(so_core::safe_name(i)?)); Ok(()) }

#[cfg(test)]
mod testes { use super::*;
    #[test] fn cofre_fecha_de_verdade() { let c = Ctx { dir: std::env::temp_dir().join(format!("so-cofre-{}", id())), headless: true }; std::fs::create_dir_all(&c.dir).unwrap(); assert!(criar(&c, "123").is_err()); criar(&c, "segredo1").unwrap(); let i = guardar(&c, "a.txt", "x/a.txt", b"conteudo secreto").unwrap();
        for e in std::fs::read_dir(dir(&c)).unwrap().flatten() { let b = std::fs::read(e.path()).unwrap(); assert!(!b.windows(8).any(|w| w == b"conteudo") && !b.windows(5).any(|w| w == b"a.txt")) }
        trancar(&c); assert!(listar(&c).is_err() && ler_um(&c, &i).is_err() && abrir(&c, "segredo2").is_err()); abrir(&c, "segredo1").unwrap(); assert_eq!(ler_um(&c, &i).unwrap().1, b"conteudo secreto"); trocar(&c, "segredo1", "outrasenha").unwrap(); trancar(&c); assert!(abrir(&c, "segredo1").is_err()); abrir(&c, "outrasenha").unwrap(); assert_eq!(listar(&c).unwrap()[0]["nome"], "a.txt"); tirar_um(&c, &i).unwrap(); assert!(listar(&c).unwrap().is_empty()); std::fs::remove_dir_all(&c.dir).unwrap(); } }
