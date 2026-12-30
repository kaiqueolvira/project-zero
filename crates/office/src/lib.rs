//! Grupo office: texto, planilha, slides, banco, publicador e diagramas.
#![recursion_limit = "512"] // json! de esquemas grandes
pub mod acervo;
pub mod banco;
pub mod cena;
pub mod comum;
pub mod diagramas;
pub mod email; pub mod fora; pub mod scanner;
pub mod guarda;
pub mod janelas;
pub mod planilha;
pub mod publicador;
pub mod slides;
pub mod texto;
use so_core::App;

#[derive(rust_embed::RustEmbed)]
#[folder = "ui/"]
pub struct Ui;

pub fn apps() -> Vec<App> {
    vec![texto::app(), planilha::app(), slides::app(), banco::app(), publicador::app(), diagramas::app()]
}
