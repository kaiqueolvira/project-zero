#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Scanner: digitaliza pelo WIA do Windows, arruma as páginas e salva em PDF, TIFF, PNG ou JPEG.
//! Tudo no computador: sem rede, sem telemetria e sem IA.

slint::include_modules!();

mod aparelho;
mod arq;
mod doc;
mod folha;
mod janela;
mod prefs;
mod salvar;
mod simulado;
mod sistema;
mod tiff;
mod wia;

fn main() -> Result<(), slint::PlatformError> {
    // Uma cópia só: as páginas pendentes têm um dono.
    let primeira = fluent::single_instance("scanner", |_| {
        if let Some(ui) = janela::Janela::aberta().and_then(|j| j.ui()) {
            use slint::ComponentHandle;
            fluent::bring_to_front(ui.window());
        }
    });
    if !primeira {
        return Ok(());
    }
    let ui = App::new()?;
    fluent::maktub!(ui);
    let j = janela::Janela::nova(&ui);
    fluent::run(&ui, fluent::Backdrop::Mica)?;
    j.ao_sair();
    Ok(())
}

#[cfg(test)]
mod teste {
    use crate::doc::Pagina;
    use crate::folha::{Cor, Folha};
    use std::path::{Path, PathBuf};

    /// Pasta nova e vazia para um teste, dentro da temporária.
    pub fn pasta(n: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("scanner-teste-{}", std::process::id())).join(n);
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }
    /// Imagem inventada: degradê com um pouco de variação.
    pub fn folha(w: u32, h: u32, cor: Cor) -> Folha {
        let mut px = vec![];
        for y in 0..h {
            for x in 0..w {
                let v = (x * 7 + y * 13 + (x * y) % 5) as u8;
                match cor {
                    Cor::Cores => px.extend([v, v.wrapping_add(90), (x * 3) as u8]),
                    Cor::Cinza => px.push(v),
                    Cor::Pb => px.push(if v > 127 { 255 } else { 0 }),
                }
            }
        }
        Folha { w, h, cor, px }
    }
    /// A imagem guardada na pasta, como o app faz ao receber uma folha.
    pub fn pagina(pasta: &Path, id: u64, f: &Folha, dpi: f32) -> Pagina {
        let p = Pagina { id, w: f.w, h: f.h, cor: f.cor, dpi: (dpi, dpi), giro: 0, recorte: None };
        std::fs::write(p.arquivo(pasta), f.png().unwrap()).unwrap();
        p
    }
}
