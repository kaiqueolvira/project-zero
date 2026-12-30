#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Fotos: galeria por pastas escolhidas, visualizador e editor. Tudo no computador: sem rede,
//! sem telemetria e sem IA.

slint::include_modules!();

mod arq;
mod biblioteca;
mod carrega;
mod edicao;
mod exif;
mod galeria;
mod icones;
mod janela;
mod minis;
mod prefs;
mod receita;
mod salvar;
mod sistema;
mod visor;

use janela::Janela;
use slint::ComponentHandle;
use std::path::PathBuf;

fn arquivo_pedido(args: impl IntoIterator<Item = PathBuf>) -> Option<PathBuf> {
    args.into_iter().find(|a| !a.to_string_lossy().starts_with('-'))
}

fn main() -> Result<(), slint::PlatformError> {
    let pedido = arquivo_pedido(std::env::args_os().skip(1).map(PathBuf::from));
    let primeira = fluent::single_instance("fotos", |args| {
        let Some(j) = Janela::aberta() else { return };
        if let Some(ui) = j.ui() {
            fluent::bring_to_front(ui.window());
        }
        if let Some(p) = arquivo_pedido(args.into_iter().map(PathBuf::from)) {
            j.pede_abrir(p);
        }
    });
    if !primeira {
        return Ok(());
    }
    let ui = App::new()?;
    fluent::maktub!(ui);
    let j = Janela::nova(&ui);
    if let Some(p) = pedido {
        j.pede_abrir(p);
    }
    let k = j.clone();
    fluent::when_native(&ui, move |ui| {
        let k = k.clone();
        sistema::aceita_arquivos(ui.window(), move |p| k.pede_abrir(p));
    });
    fluent::run(&ui, fluent::Backdrop::Mica)?;
    j.ao_sair();
    Ok(())
}

#[cfg(test)]
mod teste {
    use paint_motor::Img;
    use std::path::PathBuf;

    /// Pasta nova e vazia para um teste, dentro da temporária.
    pub fn pasta(n: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("fotos-teste-{}", std::process::id())).join(n);
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }
    /// Imagem inventada: degradê com um pouco de variação.
    pub fn foto(w: i32, h: i32, semente: i32) -> Img {
        let mut i = Img::nova(w, h, [0, 0, 0, 255]);
        for y in 0..h {
            for x in 0..w {
                i.poe(x, y, [(x * 255 / w) as u8, (y * 255 / h) as u8, ((x / 9 + y / 7 + semente * 37) * 23 % 256) as u8, 255]);
            }
        }
        i
    }
}
