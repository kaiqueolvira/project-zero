//! Grupo "power": bi, dados, apps, fluxos, agentes.
use anyhow::{anyhow, bail, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Value};
use so_core::{App, Ctx};
use std::borrow::Cow;

pub mod odbc;
pub mod rede;
pub mod ia;
pub mod html;
pub mod leitor;
pub mod pdf;
pub mod apps;
pub mod bi;
pub mod dados;
pub mod desenho;
pub mod agentes;
pub mod fluxos;
pub mod fmt;
pub mod fx;
pub mod lang;
pub mod loja;
pub mod xml;

#[derive(rust_embed::RustEmbed)]
#[folder = "ui/"]
pub struct Ui;

/// `<app>/x` cai em `comum/x` quando o app não tem o próprio: é como a biblioteca do grupo é dividida.
pub fn assets(p: &str) -> Option<Cow<'static, [u8]>> {
    Ui::get(p).or_else(|| p.split_once('/').and_then(|(_, r)| Ui::get(&format!("comum/{r}")))).map(|f| f.data)
}

/// Um módulo por app; registre cada um aqui.
pub fn apps() -> Vec<App> {
    vec![bi::app(), dados::app(), apps::app(), fluxos::app(), agentes::app()]
}

/// Interpretadores são recursivos: rodam numa pilha grande, para expressão funda virar erro e não derrubar o servidor.
pub fn pesado(c: &Ctx, a: &Value, f: so_core::Run) -> Result<Value> {
    let t = so_core::tarefa_atual(); // a tarefa é da thread que chamou: sem repassar, a IA aos poucos e o Parar se perdem
    std::thread::scope(|s| std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(s, || so_core::com_tarefa(t, || f(c, a)))?.join().map_err(|_| anyhow!("erro interno"))?)
}
/// (nome, descrição, propriedades, obrigatórios, altera dados, função)
#[macro_export]
macro_rules! cmds {
    ($(($n:literal, $d:expr, $p:tt, [$($r:literal),*], $m:literal, $f:path)),* $(,)?) => {
        vec![$(so_core::cmd($n, $d, serde_json::json!($p), &[$($r),*], $m, |c, a| $crate::pesado(c, a, $f))),*]
    };
}

/// Sem janela: teste (`serve`) ou MCP. Nesses modos nada pode aparecer na tela.
pub fn sem_tela() -> bool { matches!(std::env::args().nth(1).as_deref(), Some("serve" | "mcp")) }
/// Verdadeiro quando o processo é o servidor MCP: quem chama é o Claude, não a pessoa na tela.
pub fn via_mcp() -> bool { std::env::args().nth(1).as_deref() == Some("mcp") }

pub fn txt<'a>(a: &'a Value, k: &str) -> &'a str { a[k].as_str().unwrap_or("") }
pub fn novo_id(p: &str) -> String {
    let mut b = [0u8; 5];
    let _ = getrandom::fill(&mut b);
    b.iter().fold(p.to_owned(), |s, x| format!("{s}{x:02x}"))
}
/// Arquivo de entrada: `conteudo_base64` (tela) ou `caminho` (MCP). Devolve (nome, bytes).
pub fn entrada(a: &Value) -> Result<(String, Vec<u8>)> {
    const MAX: u64 = 300 << 20;
    if let Some(b) = a["conteudo_base64"].as_str() {
        return Ok((txt(a, "arquivo").to_owned(), B64.decode(b.trim()).map_err(|_| anyhow!("conteudo_base64 inválido"))?));
    }
    let p = std::path::Path::new(a["caminho"].as_str().ok_or_else(|| anyhow!("informe 'caminho' ou 'conteudo_base64'"))?);
    let m = std::fs::metadata(p).map_err(|e| anyhow!("não consegui abrir {}: {e}", p.display()))?;
    if !m.is_file() { bail!("{} não é um arquivo", p.display()) }
    if m.len() > MAX { bail!("arquivo maior que 300 MB") }
    Ok((p.file_name().unwrap_or_default().to_string_lossy().into_owned(), std::fs::read(p)?))
}
/// Avisa a tela de que os dados de um app mudaram fora de um comando (gatilho, outro app). A versão é o mesmo número
/// crescente que a base usa: outro formato faria a tela achar que tudo muda o tempo todo e recarregar sem parar.
pub fn avisa_tela(dir: &std::path::Path) {
    let grava = || -> anyhow::Result<()> {
        std::fs::create_dir_all(dir)?; let t = std::fs::File::options().create(true).truncate(false).write(true).open(dir.join(".rev.lock"))?; t.lock()?;
        let p = dir.join(".rev"); let antes = std::fs::read_to_string(&p).ok().and_then(|x| x.trim().parse::<u128>().ok()).unwrap_or(0);
        let ja = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        so_core::save(&p, ja.max(antes + 1).to_string().as_bytes())?; t.unlock()?; Ok(())
    };
    if let Err(e) = grava() { eprintln!("aviso de mudança: {e:#}") }
}
#[cfg(test)]
mod prova_aviso { #[test] fn a_versao_e_um_numero_que_so_cresce() {
    let d = std::env::temp_dir().join(format!("so-aviso-{}", std::process::id())); let le = || std::fs::read_to_string(d.join(".rev")).unwrap().parse::<u128>().unwrap();
    super::avisa_tela(&d); let a = le(); super::avisa_tela(&d); let b = le(); assert!(b > a && a.to_string().len() == b.to_string().len());
    std::fs::write(d.join(".rev"), "2026122915572167202ba").unwrap(); super::avisa_tela(&d); assert!(le() >= b); let _ = std::fs::remove_dir_all(&d);
} }

/// Arquivo de saída: grava em `caminho` se vier, senão devolve em base64 para a tela baixar.
pub fn saida(a: &Value, nome: &str, tipo: &str, b: &[u8]) -> Result<Value> {
    match a["caminho"].as_str() {
        Some(p) => {
            let p = std::path::Path::new(p);
            if !p.is_absolute() { bail!("use um caminho absoluto") }
            if p.exists() && a["sobrescrever"].as_bool() != Some(true) { bail!("{} já existe; use sobrescrever=true", p.display()) }
            so_core::save(p, b)?;
            Ok(json!({"caminho": p.to_string_lossy(), "bytes": b.len()}))
        }
        None => Ok(json!({"arquivo": nome, "tipo": tipo, "base64": B64.encode(b)})),
    }
}
