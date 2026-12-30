#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Gravador de Passos: a cada clique, uma imagem da tela e a descrição do que foi clicado. Só
//! grava depois de Iniciar e com o aviso à vista; não olha o teclado nem o conteúdo dos campos.
//! Tudo no computador: sem rede e sem telemetria.

slint::include_modules!();

mod arq;
mod cofre;
mod exporta;
mod gancho;
mod gesto;
mod imagem;
mod janela;
mod mentira;
mod motor;
mod mundo;
mod passo;
mod prefs;
mod uia;
mod win;

/// Em teste (palco ou `cargo test`) não há gancho, foto da tela nem pergunta a outro programa.
pub fn protegido() -> bool {
    cfg!(test) || fluent::em_teste()
}

fn main() -> Result<(), slint::PlatformError> {
    let primeira = fluent::single_instance("gravador-de-passos", |_| janela::com(|e| e.para_frente()));
    if !primeira {
        return Ok(());
    }
    let ui = App::new()?;
    fluent::maktub!(ui);
    janela::liga(&ui);
    let r = fluent::run(&ui, fluent::Backdrop::Mica);
    janela::desliga();
    r
}

#[cfg(test)]
mod teste {
    /// Pasta nova e vazia para um teste, dentro da temporária.
    pub fn pasta(n: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("passos-teste-{}", std::process::id())).join(n);
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }
}
