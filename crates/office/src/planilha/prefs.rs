//! Preferências do app, num JSON ao lado da biblioteca do dono.
use anyhow::{bail, Result};
use serde_json::{json, Value};
use so_core::Ctx;
use std::{path::PathBuf, sync::Mutex};
static T: Mutex<()> = Mutex::new(());
fn arq(c: &Ctx) -> PathBuf { c.dir.join(".planilha-preferencias.json") }
fn tudo(c: &Ctx) -> Value { std::fs::read(arq(c)).ok().and_then(|d| serde_json::from_slice(&d).ok()).filter(Value::is_object).unwrap_or(json!({})) }
pub fn le(c: &Ctx, k: &str) -> Value { tudo(c)[k].clone() }
pub fn grava(c: &Ctx, k: &str, v: &Value) -> Result<()> { let _g = T.lock().unwrap_or_else(|e| e.into_inner()); let mut o = tudo(c); if v.is_null() { o.as_object_mut().unwrap().remove(k); } else { o[k] = v.clone() } let d = serde_json::to_vec(&o)?; if d.len() > 8 << 20 { bail!("preferências grandes demais") } let p = arq(c); let tmp = p.with_extension("tmp"); std::fs::write(&tmp, d)?; std::fs::rename(tmp, p)?; Ok(()) }
