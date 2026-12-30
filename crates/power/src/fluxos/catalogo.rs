//! Gatilhos e ações disponíveis, com os campos que a tela desenha.
use crate::{dados::banco::lista, txt};
use serde_json::Value;
use std::sync::LazyLock;
pub static CAT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("catalogo.json")).expect("catalogo.json"));
pub fn tudo() -> &'static Value { &CAT }
/// Mexe no computador ou fala com a rede: pede autorização.
pub fn sensivel(x: &Value) -> bool { x["sensivel"] == true || x["rede"] == true || x["isolado"] == true }
pub fn acao(t: &str) -> Option<&'static Value> { lista(&CAT, "acoes").iter().find(|a| txt(a, "tipo") == t) }
pub fn gatilho(t: &str) -> Option<&'static Value> { lista(&CAT, "gatilhos").iter().find(|a| txt(a, "tipo") == t) }
