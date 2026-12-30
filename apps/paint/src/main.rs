#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Paint: a janela. Toda a edição está em `paint_motor::estudio`; aqui ficam a vista (zoom e
//! rolagem), os diálogos, os arquivos e a ligação com o Slint.

slint::include_modules!();

mod ajustes;
mod janela;
mod letras;
mod sistema;
mod telas;

use janela::Janela;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::path::PathBuf;

thread_local! {
    /// Para a segunda abertura do app achar a janela que já existe.
    static ABERTA: RefCell<Option<Janela>> = const { RefCell::new(None) };
}

fn arquivo_pedido(args: impl IntoIterator<Item = String>) -> Option<PathBuf> {
    args.into_iter().find(|a| !a.starts_with('-')).map(PathBuf::from)
}

fn main() -> Result<(), slint::PlatformError> {
    let arq = arquivo_pedido(std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()));
    let primeira = fluent::single_instance("paint", |args| {
        ABERTA.with_borrow(|j| {
            let Some(j) = j else { return };
            if let Some(ui) = j.ui() {
                fluent::bring_to_front(ui.window());
            }
            if let Some(p) = arquivo_pedido(args) {
                j.pede_abrir(p);
            }
        });
    });
    if !primeira {
        return Ok(());
    }
    let ui = App::new()?;
    fluent::maktub!(ui);
    let j = Janela::nova(&ui);
    ABERTA.set(Some(j.clone()));
    if let Some(a) = arq {
        j.abre(&a);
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
mod tests {
    use super::*;
    use paint_motor::estudio::{Botao, Ferramenta, Mods};
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    use slint::platform::{Key, Platform, PlatformError, WindowAdapter, WindowEvent, update_timers_and_animations};
    use std::rc::Rc;

    /// Janela só na memória: nada aparece na tela e nenhuma tecla do Windows é usada.
    struct Memoria(Rc<MinimalSoftwareWindow>);
    impl Platform for Memoria {
        fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
            Ok(self.0.clone())
        }
    }

    #[test]
    fn teclado_na_caixa_de_texto() {
        let pasta = std::env::temp_dir().join(format!("paint-teclado-{}", std::process::id()));
        // Antes de qualquer leitura: nada dos dados do dono é lido nem gravado.
        unsafe {
            std::env::set_var("APPDATA", &pasta);
            std::env::set_var("APPS_TESTE", "1");
        }
        let w = MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);
        slint::platform::set_platform(Box::new(Memoria(w.clone()))).unwrap();
        let ui = App::new().unwrap();
        fluent::maktub!(ui);
        let j = Janela::nova(&ui);
        w.set_size(slint::PhysicalSize::new(1240, 800));
        ui.show().unwrap();
        w.dispatch_event(WindowEvent::WindowActiveChanged(true));
        let bate = || {
            for _ in 0..4 {
                std::thread::sleep(std::time::Duration::from_millis(8));
                update_timers_and_animations();
                w.request_redraw();
            }
        };
        let aperta = |t: slint::SharedString| w.dispatch_event(WindowEvent::KeyPressed { text: t });
        let solta = |t: slint::SharedString| w.dispatch_event(WindowEvent::KeyReleased { text: t });
        let tecla = |t: &str| {
            aperta(t.into());
            solta(t.into());
        };
        let texto = || {
            j.faz(|s| s.e.seleciona_tudo());
            j.st.borrow().e.texto_marcado()
        };
        bate();
        j.faz(|s| {
            s.e.escolhe(Ferramenta::Texto);
            s.e.aperta((40., 40.), Botao::Esq, Mods::default());
            s.e.solta((400., 200.), Mods::default());
        });
        bate();
        assert!(ui.global::<Est>().get_editando());
        assert!(ui.global::<Est>().get_ime_x() > 0. && ui.global::<Est>().get_ime_h() > 8.);

        // Minúsculas, acento pronto da tecla morta, maiúscula com Shift e AltGr.
        "ação ".chars().for_each(|c| tecla(&c.to_string()));
        aperta(Key::Shift.into());
        tecla("Á");
        tecla("?");
        solta(Key::Shift.into());
        aperta(Key::Control.into());
        aperta(Key::Alt.into());
        tecla("€");
        solta(Key::Alt.into());
        solta(Key::Control.into());
        // Shift + seta marca, e a tecla seguinte troca o que está marcado.
        aperta(Key::Shift.into());
        tecla(&slint::SharedString::from(Key::LeftArrow));
        solta(Key::Shift.into());
        assert_eq!(j.st.borrow().e.texto_marcado().as_deref(), Some("€"));
        tecla("ñ");
        bate();
        assert_eq!(texto().as_deref(), Some("ação Á?ñ"));

        // O que o campo escondido recebe sem passar pelas teclas (é assim que a composição chega).
        tecla(&slint::SharedString::from(Key::End));
        let k = j.clone();
        ui.global::<Est>().on_tecla(|_, _, _, _| false);
        tecla("漢字");
        tecla("か");
        ui.global::<Est>().on_tecla(move |t, s, c, a| k.tecla(&t, s, c, a));
        bate();
        assert_eq!(texto().as_deref(), Some("ação Á?ñ漢字か"));

        // Fechada a caixa, as letras voltam a ser atalhos.
        tecla(&slint::SharedString::from(Key::Escape));
        bate();
        assert!(!ui.global::<Est>().get_editando());
        tecla("b");
        bate();
        assert_eq!(j.st.borrow().e.ferramenta(), Ferramenta::Pincel);
        let _ = std::fs::remove_dir_all(&pasta);
    }
}
