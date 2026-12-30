//! Barra encaixada em cima ou embaixo da tela (AppBar): o Windows reserva o espaço e as janelas
//! maximizadas não ficam por baixo, como na barra de tarefas. Em teste só posiciona a janela.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Monitor da janela: (tela inteira, área útil).
pub fn monitor(h: HWND) -> Option<(RECT, RECT)> {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut i) }.as_bool().then_some((i.rcMonitor, i.rcWork))
}

pub fn posicionar(h: HWND, r: RECT) {
    unsafe {
        let _ = SetWindowPos(h, Some(HWND_TOPMOST), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE);
    }
}

#[derive(Default)]
pub struct Encaixe {
    registrada: bool,
    ultimo: Option<(bool, RECT, i32)>,
}

impl Encaixe {
    fn dados(h: HWND) -> APPBARDATA {
        APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: h, uCallbackMessage: WM_APP + 77, ..Default::default() }
    }

    /// Encaixa com `alt` px de altura. Barato quando nada mudou: pode ser chamado sempre, e
    /// assim acompanha troca de resolução e de monitor.
    pub fn por(&mut self, h: HWND, em_cima: bool, alt: i32) {
        let Some((tela, _)) = monitor(h) else { return };
        if self.ultimo == Some((em_cima, tela, alt)) {
            return;
        }
        let corta = |r: &mut RECT| if em_cima { r.bottom = r.top + alt } else { r.top = r.bottom - alt };
        let mut r = tela;
        corta(&mut r);
        if !crate::audio::em_teste() {
            unsafe {
                let mut d = Self::dados(h);
                self.registrada = self.registrada || SHAppBarMessage(ABM_NEW, &mut d) != 0;
                if self.registrada {
                    d.uEdge = if em_cima { ABE_TOP } else { ABE_BOTTOM };
                    d.rc = r;
                    // O Windows devolve a borda livre (a barra de tarefas conta).
                    SHAppBarMessage(ABM_QUERYPOS, &mut d);
                    corta(&mut d.rc);
                    SHAppBarMessage(ABM_SETPOS, &mut d);
                    r = d.rc;
                }
            }
        }
        posicionar(h, r);
        self.ultimo = Some((em_cima, tela, alt));
    }

    /// Devolve o espaço reservado. Chame ao soltar, esconder e fechar.
    pub fn soltar(&mut self, h: HWND) {
        if self.registrada {
            unsafe { SHAppBarMessage(ABM_REMOVE, &mut Self::dados(h)) };
            self.registrada = false;
        }
        self.ultimo = None;
    }
}
