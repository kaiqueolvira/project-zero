#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! WordPad: o editor de texto rico do Windows com a cara do Maktub.

slint::include_modules!();

mod arq;
mod docx;
mod janela;
mod medida;
mod modelo;
mod odt;
mod rico;
mod rtf;
mod sistema;
mod xml;

use slint::ComponentHandle;
use std::path::PathBuf;

fn main() -> Result<(), slint::PlatformError> {
    let pedido = std::env::args_os().skip(1).map(PathBuf::from).find(|p| !p.to_string_lossy().starts_with('-'));
    let ui = App::new()?;
    fluent::maktub!(ui);
    let j = match janela::Janela::nova(&ui) {
        Ok(j) => j,
        Err(e) => {
            // Sem o editor do Windows não há o que mostrar além do motivo.
            ui.set_p_titulo("O WordPad não abriu".into());
            ui.set_p_texto(e.into());
            ui.set_p_sim("Fechar".into());
            ui.set_p_nao("".into());
            ui.set_dialogo("pergunta".into());
            let w = ui.as_weak();
            ui.on_resposta(move |_| {
                if let Some(ui) = w.upgrade() {
                    let _ = ui.hide();
                }
            });
            return fluent::run(&ui, fluent::Backdrop::Mica);
        }
    };
    let k = j.clone();
    fluent::when_native(&ui, move |ui| {
        k.arruma();
        if let Some(p) = pedido.clone() {
            k.abre(p);
        }
        let k = k.clone();
        sistema::aceita_arquivos(ui.window(), move |p| k.pede_abrir(p));
    });
    fluent::run(&ui, fluent::Backdrop::Mica)?;
    j.ao_sair();
    Ok(())
}
