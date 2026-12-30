#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Leitor de PDF e XPS: o Windows desenha as páginas; o texto, o sumário e os links são lidos por
//! código próprio. Sem rede, sem telemetria e sem IA. Nada do documento é executado.

slint::include_modules!();

mod desenho;
mod folha;
mod guarda;
mod impressao;
mod janela;
mod leitura;
mod pdf;
mod sistema;
mod vista;
mod xps;

use janela::Janela;
use slint::ComponentHandle;
use std::path::PathBuf;

fn arquivo_pedido(args: impl IntoIterator<Item = PathBuf>) -> Option<PathBuf> {
    args.into_iter().find(|a| !a.to_string_lossy().starts_with('-'))
}

fn main() -> Result<(), slint::PlatformError> {
    let pedido = arquivo_pedido(std::env::args_os().skip(1).map(PathBuf::from));
    let primeira = fluent::single_instance("leitor-pdf", |args| {
        let Some(j) = Janela::aberta() else { return };
        if let Some(ui) = j.ui() {
            fluent::bring_to_front(ui.window());
        }
        if let Some(p) = arquivo_pedido(args.into_iter().map(PathBuf::from)) {
            j.abre(p);
        }
    });
    if !primeira {
        return Ok(());
    }
    let ui = App::new()?;
    fluent::maktub!(ui);
    let j = Janela::nova(&ui);
    if let Some(p) = pedido {
        j.abre(p);
    }
    let k = j.clone();
    fluent::when_native(&ui, move |ui| {
        let k = k.clone();
        sistema::aceita_arquivos(ui.window(), move |p| k.abre(p));
    });
    fluent::run(&ui, fluent::Backdrop::Mica)?;
    j.lembra();
    Ok(())
}
