//! Exemplo de referência: copie este formato.
use anyhow::Result;
use serde_json::{json, Value};
use so_core::{cmd, s, save, App, Ctx};

#[derive(rust_embed::RustEmbed)]
#[folder = "ui/"]
pub struct Ui;

pub fn apps() -> Vec<App> {
    vec![App { id: "demo", name: "Demo", desc: "Exemplo", color: "#0f6cbd", icon: "note", assets: |p| Ui::get(p).map(|f| f.data), cmds: vec![
        cmd("ler", "Lê a nota", json!({}), &[], false, ler),
        cmd("gravar", "Grava a nota", json!({"texto":{"type":"string"}}), &["texto"], true, gravar),
        cmd("resumir", "Resume a nota com IA local", json!({"pedido":{"type":"string"}}), &["pedido"], false, |c, a| Ok(json!({"texto": c.ai_com("Resuma.", s(a, "pedido")?, &[b"img"])?}))),
        cmd("via_outro", "Lê a nota passando por outro_app", json!({}), &[], false, |_, _| so_core::outro_app("demo", "ler", &json!({}))),
    ] }]
}
fn ler(c: &Ctx, _: &Value) -> Result<Value> { Ok(json!({"texto": std::fs::read_to_string(c.dir.join("nota.txt")).unwrap_or_default()})) }
fn gravar(c: &Ctx, a: &Value) -> Result<Value> { save(&c.dir.join("nota.txt"), s(a, "texto")?.as_bytes())?; Ok(json!({"ok":true})) }
