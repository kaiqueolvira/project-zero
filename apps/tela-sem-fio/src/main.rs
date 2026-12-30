#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Tela sem Fio: mostra aqui a tela de um celular ou PC por Miracast.
//! Desligado ao abrir; liga só no clique, sempre com PIN, e desliga ao fechar.

slint::include_modules!();

mod receptor;
mod video;

use receptor::{Aviso, Ordem};
use slint::{ComponentHandle, Image, Rgb8Pixel, SharedPixelBuffer};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use video::Quadro;
use windows::Win32::System::Power::{ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState};

/// No teste o Miracast de verdade nunca é chamado.
pub fn falso() -> bool {
    cfg!(test) || fluent::em_teste()
}

/// Segura a tela acesa enquanto chega imagem.
fn acordado(v: bool) {
    if !falso() {
        unsafe { SetThreadExecutionState(if v { ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED } else { ES_CONTINUOUS }) };
    }
}

/// "48213059" vira "4821 3059", para ler de longe.
fn pin_legivel(p: &str) -> String {
    let c: Vec<char> = p.chars().collect();
    c.chunks(if c.len() % 4 == 0 { 4 } else { 3 }).map(|c| c.iter().collect::<String>()).collect::<Vec<_>>().join(" ")
}

fn mostra(ui: &App, a: Aviso) {
    let erro = |t: &str| {
        ui.set_erro(t.into());
        fluent::tema::evento(fluent::tema::Evento::Erro);
    };
    let recebia = ui.get_etapa() == Etapa::Recebendo;
    match a {
        Aviso::Suporte(Ok(())) => ui.set_suporta(true),
        Aviso::Suporte(Err(e)) => {
            ui.set_suporta(false);
            ui.set_erro(e.into());
        }
        Aviso::Preparando => {
            ui.set_erro("".into());
            ui.set_etapa(Etapa::Preparando);
        }
        Aviso::Esperando(n) => {
            ui.set_nome_pc(n.into());
            ui.set_etapa(Etapa::Esperando);
        }
        Aviso::Pedido { nome, pin } => {
            ui.set_erro("".into());
            ui.set_aparelho(nome.into());
            ui.set_pin(pin_legivel(&pin).into());
            ui.set_etapa(Etapa::Pedido);
            fluent::bring_to_front(ui.window());
        }
        Aviso::Recebendo { nome } => {
            ui.set_aparelho(nome.into());
            ui.set_pin("".into());
            ui.set_etapa(Etapa::Recebendo);
        }
        Aviso::Saiu(t) => {
            ui.set_pin("".into());
            ui.set_etapa(Etapa::Esperando);
            erro(&t);
        }
        Aviso::Desligado => {
            ui.set_pin("".into());
            ui.set_etapa(Etapa::Desligado);
        }
        Aviso::Erro(t) => {
            ui.set_etapa(Etapa::Desligado);
            erro(&t);
        }
    }
    let recebe = ui.get_etapa() == Etapa::Recebendo;
    if recebe != recebia {
        acordado(recebe);
        ui.set_quadro(Image::default());
        if !recebe {
            ui.window().set_fullscreen(false);
            ui.set_cheia(false);
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    if !fluent::single_instance("tela-sem-fio", |_| {
        if let Some(ui) = ABERTA.with(|a| a.borrow().clone()).and_then(|w| w.upgrade()) {
            fluent::bring_to_front(ui.window());
        }
    }) {
        return Ok(());
    }
    let ui = App::new()?;
    fluent::maktub!(ui);
    ABERTA.with(|a| *a.borrow_mut() = Some(ui.as_weak()));

    let w = ui.as_weak();
    let avisa = move |a: Aviso| {
        let _ = w.upgrade_in_event_loop(move |ui| mostra(&ui, a));
    };
    // Só o quadro mais novo importa: um aviso por vez para a interface.
    let ultimo: Arc<Mutex<Option<Quadro>>> = Arc::default();
    let pedido = Arc::new(AtomicBool::new(false));
    let w = ui.as_weak();
    let quadro = move |q: Quadro| {
        if let Ok(mut u) = ultimo.lock() {
            *u = Some(q);
        }
        if !pedido.swap(true, Ordering::AcqRel) {
            let (ultimo, pedido) = (ultimo.clone(), pedido.clone());
            let _ = w.upgrade_in_event_loop(move |ui| {
                pedido.store(false, Ordering::Release);
                let q = ultimo.lock().ok().and_then(|mut u| u.take());
                if let Some(q) = q.filter(|_| ui.get_etapa() == Etapa::Recebendo) {
                    ui.set_quadro(Image::from_rgb8(SharedPixelBuffer::<Rgb8Pixel>::clone_from_slice(&q.rgb, q.w, q.h)));
                }
            });
        }
    };
    let ordens = receptor::comeca(avisa, quadro);

    let o = ordens.clone();
    ui.on_ligar(move || drop(o.send(Ordem::Liga)));
    let o = ordens.clone();
    ui.on_desligar(move || drop(o.send(Ordem::Desliga)));
    let o = ordens.clone();
    ui.on_volume(move |v| drop(o.send(Ordem::Som(v as f64 / 100.))));
    let w = ui.as_weak();
    ui.on_tela_cheia(move || {
        if let Some(ui) = w.upgrade() {
            let v = !ui.window().is_fullscreen();
            ui.window().set_fullscreen(v);
            ui.set_cheia(v);
        }
    });

    fluent::run(&ui, fluent::Backdrop::Mica)?;
    acordado(false);
    // Fechou a janela, acabou a recepção: espera o Windows desligar, sem travar para sempre.
    let _ = ordens.send(Ordem::Fim);
    receptor::espera_fim();
    Ok(())
}

thread_local! {
    static ABERTA: std::cell::RefCell<Option<slint::Weak<App>>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
mod tests {
    #[test]
    fn pin_em_grupos() {
        assert_eq!(super::pin_legivel("48213059"), "4821 3059");
        assert_eq!(super::pin_legivel("123456"), "123 456");
        assert_eq!(super::pin_legivel("1234"), "1234");
    }
}
