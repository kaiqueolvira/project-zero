//! Lugar da faixa na tela: encaixada em cima ou embaixo (o Windows reserva o espaço, como faz
//! com a barra de tarefas) ou solta. E o atalho global, que só existe se a pessoa ligar.
//!
//! Em teste nada disso acontece: a janela só muda de tamanho dentro da área escondida.

use crate::ajustes::Lugar;
use voz::encaixe::{Encaixe, monitor, posicionar};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{HOT_KEY_MODIFIERS, MOD_NOREPEAT, RegisterHotKey, ReleaseCapture, UnregisterHotKey};
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn hwnd(w: &slint::Window) -> Option<HWND> {
    let h = w.window_handle();
    match h.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

/// Retângulo (x, y, largura, altura).
pub type Ret = [i32; 4];

pub fn onde(h: HWND) -> Option<Ret> {
    let mut r = RECT::default();
    unsafe { GetWindowRect(h, &mut r).ok()? };
    Some([r.left, r.top, r.right - r.left, r.bottom - r.top])
}

/// Onde fica solta: a posição guardada, trazida para dentro do monitor, ou centralizada embaixo.
pub fn solta(area: RECT, guardada: Option<Ret>, escala: f32) -> Ret {
    let (aw, ah) = (area.right - area.left, area.bottom - area.top);
    let px = |v: f32| (v * escala) as i32;
    let [x, y, w, h] = guardada.unwrap_or_else(|| {
        let (w, h) = (px(900.0).min(aw), px(140.0));
        [area.left + (aw - w) / 2, area.bottom - h - px(48.0), w, h]
    });
    let (w, h) = (w.clamp(px(320.0).min(aw), aw), h.clamp(px(92.0).min(ah), ah));
    [x.clamp(area.left, area.right - w), y.clamp(area.top, area.bottom - h), w, h]
}

/// Altura encaixada: duas linhas de texto e as folgas.
pub fn altura(tamanho: f32, escala: f32) -> i32 {
    ((tamanho * 1.3 * 2.0 + 20.0).max(92.0) * escala) as i32
}

#[derive(Default)]
pub struct Faixa {
    encaixe: Encaixe,
    solta: bool,
}

impl Faixa {
    /// Põe a faixa no lugar. Barato quando nada mudou, então pode ser chamado sempre.
    pub fn por(&mut self, h: HWND, lugar: Lugar, tamanho: f32, escala: f32, guardada: Option<Ret>) {
        if lugar != Lugar::Solta {
            self.solta = false;
            return self.encaixe.por(h, lugar == Lugar::Topo, altura(tamanho, escala));
        }
        // Solta, só é posicionada uma vez: depois quem manda é a pessoa.
        if self.solta {
            return;
        }
        self.encaixe.soltar(h);
        let Some((_, util)) = monitor(h) else { return };
        let [x, y, w, a] = solta(util, guardada, escala);
        posicionar(h, RECT { left: x, top: y, right: x + w, bottom: y + a });
        self.solta = true;
    }

    /// Devolve o espaço reservado. Chamado ao esconder e fechar.
    pub fn soltar(&mut self, h: HWND) {
        self.encaixe.soltar(h);
        self.solta = false;
    }
}

/// Entrega o arrasto (mover ou mudar o tamanho) da própria janela ao Windows.
pub fn arrastar(h: HWND, tamanho: bool) {
    unsafe {
        let _ = ReleaseCapture();
        let onde = if tamanho { HTBOTTOMRIGHT } else { HTCAPTION };
        let _ = PostMessageW(Some(h), WM_NCLBUTTONDOWN, WPARAM(onde as usize), LPARAM(0));
    }
}

/// Atalho global ligado. Ao soltar, o atalho deixa de existir.
pub struct Atalho {
    thread: u32,
}

impl Atalho {
    pub fn ligar(mods: u32, tecla: u32, aviso: impl Fn() + Send + 'static) -> Result<Self, String> {
        if fluent::em_teste() {
            return Err("Modo de teste: atalho global desligado.".into());
        }
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || unsafe {
            if RegisterHotKey(None, 1, HOT_KEY_MODIFIERS(mods) | MOD_NOREPEAT, tecla).is_err() {
                let _ = tx.send(None);
                return;
            }
            // Cria a fila de mensagens antes de avisar que está pronto.
            let mut m = MSG::default();
            let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE);
            let _ = tx.send(Some(GetCurrentThreadId()));
            while GetMessageW(&mut m, None, 0, 0).0 > 0 {
                if m.message == WM_HOTKEY {
                    aviso();
                }
            }
            let _ = UnregisterHotKey(None, 1);
        });
        match rx.recv() {
            Ok(Some(thread)) => Ok(Self { thread }),
            _ => Err("Esse atalho já é usado por outro programa.".into()),
        }
    }
}

impl Drop for Atalho {
    fn drop(&mut self) {
        unsafe {
            let _ = PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const AREA: RECT = RECT { left: 0, top: 0, right: 1920, bottom: 1040 };

    #[test]
    fn solta_fica_sempre_dentro() {
        assert_eq!(solta(AREA, None, 1.0), [510, 852, 900, 140]);
        assert_eq!(solta(AREA, Some([5000, -300, 700, 120]), 1.0), [1220, 0, 700, 120]);
        // Guardada num monitor maior que não existe mais.
        assert_eq!(solta(AREA, Some([0, 0, 9000, 9000]), 1.0), [0, 0, 1920, 1040]);
        assert_eq!(solta(AREA, Some([0, 0, 1, 1]), 1.0), [0, 0, 320, 92]);
    }

    #[test]
    fn altura_cresce_com_o_texto_e_a_escala() {
        assert_eq!(altura(14.0, 1.0), 92);
        assert!(altura(64.0, 1.0) > 180);
        assert_eq!(altura(14.0, 2.0), 184);
    }
}
