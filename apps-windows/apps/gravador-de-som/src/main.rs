#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Gravador de Som no visual Maktub. O microfone só abre por ação da pessoa (o botão Gravar ou
//! Ctrl+R com a janela em foco), nunca sozinho.

mod ajustes;
mod biblioteca;
mod dsp;
mod editar;
mod estado;
mod fonte;
mod formato;
mod gravador;
mod mf;
mod mic;
mod onda;
mod sistema;
mod tocador;
mod wav;

use estado::{com, entrega};

slint::include_modules!();

/// Ligado no `palco` e nos testes automáticos: nenhum aparelho, diálogo ou Lixeira de verdade.
pub fn em_teste() -> bool {
    cfg!(test) || fluent::em_teste()
}

#[cfg(test)]
pub fn pasta_teste(nome: &str) -> std::path::PathBuf {
    let d = fluent::data_dir("gravador-de-som").join(format!("testes-{}", std::process::id())).join(nome);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("pasta de teste");
    d
}

fn main() -> Result<(), slint::PlatformError> {
    // Uma cópia só: duas não podem disputar as gravações em andamento.
    if !fluent::single_instance("gravador-de-som", |_| {
        entrega(|e| {
            if let Some(ui) = e.ui.upgrade() {
                fluent::bring_to_front(slint::ComponentHandle::window(&ui));
            }
        })
    }) {
        return Ok(());
    }
    let ui = App::new()?;
    fluent::maktub!(ui);
    estado::iniciar(&ui);

    let s = ui.global::<S>();
    s.on_faz(|a| estado::faz(&a));
    s.on_buscar(|| entrega(|e| e.filtrar()));
    s.on_escolher(|i| {
        entrega(move |e| e.escolher_linha(i));
        estado::focar();
    });
    s.on_menu(|i| entrega(move |e| e.escolher_linha(i)));
    s.on_ajustou(|| entrega(|e| e.ajustou()));
    s.on_mediu(|w, h| entrega(move |e| e.mediu(w, h)));
    s.on_apertou(|x| {
        entrega(move |e| e.apertou(x));
        estado::focar();
    });
    s.on_arrastou(|x| entrega(move |e| e.arrastou(x)));
    s.on_soltou(|| entrega(|e| e.soltou()));
    s.on_rodou(|x, d, lado| entrega(move |e| e.rodou(x, d, lado)));
    s.on_ir(|v| entrega(move |e| e.ir(v as f64 * e.dur)));
    s.on_mudou_volume(|v| entrega(move |e| e.volume(v)));
    s.on_guardou_volume(|| entrega(|e| e.aj.gravar()));
    s.on_mudou_velocidade(|| entrega(|e| e.velocidade()));
    s.on_mudou_repetir(|| entrega(|e| e.repetir()));
    s.on_ir_marca(|i| entrega(move |e| e.ir_marca(i)));
    s.on_tirar_marca(|i| entrega(move |e| e.tirar_marca(i)));
    s.on_corte_mudou(|| entrega(|e| e.mostrar_corte()));
    s.on_exp_mudou(|| entrega(|e| e.exp_mudou()));
    s.on_confirmou(estado::confirmou);
    s.on_cancelou(|| entrega(|e| e.fechar_dialogo()));

    ui.window().on_close_requested(|| {
        if com(|e| e.pode_sair()).unwrap_or(false) { slint::CloseRequestResponse::HideWindow } else { slint::CloseRequestResponse::KeepWindowShown }
    });
    fluent::when_native(&ui, |ui| {
        sistema::aceita_arquivos(ui.window(), |v| entrega(move |e| e.importar(v)));
    });
    let r = fluent::run(&ui, fluent::Backdrop::Mica);
    estado::acabar();
    r
}
