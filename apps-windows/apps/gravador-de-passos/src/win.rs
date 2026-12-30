//! As janelas do próprio app: o aviso que não some, ficar fora das fotos e a escolha do arquivo.

use crate::passo::Ret;
use crate::prefs::Formato;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::path::PathBuf;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn hwnd(w: &slint::Window) -> Option<HWND> {
    match w.window_handle().window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

/// A janela não sai em nenhuma foto da tela (nem nas deste app). `false` devolve ao normal.
pub fn fora_das_fotos(h: HWND, sim: bool) {
    // O palco fotografa a janela para conferir o visual.
    if !crate::protegido() {
        unsafe {
            let _ = SetWindowDisplayAffinity(h, if sim { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE });
        }
    }
}

/// O aviso não tira o foco de onde a pessoa está trabalhando nem aparece no Alt+Tab.
pub fn veste_aviso(h: HWND) {
    unsafe {
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        let novo = (ex | (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST).0) & !WS_EX_APPWINDOW.0;
        SetWindowLongPtrW(h, GWL_EXSTYLE, novo as isize);
    }
}

/// Põe o aviso de volta à vista se algo o escondeu. `false`: não deu, e então não se grava.
pub fn a_vista(h: HWND) -> bool {
    unsafe {
        if !IsWindow(Some(h)).as_bool() {
            return false;
        }
        if IsIconic(h).as_bool() || !IsWindowVisible(h).as_bool() {
            let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
        }
        let mut r = RECT::default();
        let _ = GetWindowRect(h, &mut r);
        let meio = POINT { x: r.left / 2 + r.right / 2, y: r.top / 2 + r.bottom / 2 };
        // Um monitor foi desligado, ou alguém empurrou a janela para fora.
        if MonitorFromPoint(meio, MONITOR_DEFAULTTONULL).is_invalid() {
            let (u, _) = tela_de(h);
            let _ = SetWindowPos(h, None, u.x + (u.w - (r.right - r.left)) / 2, u.y + 8, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
        let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        IsWindowVisible(h).as_bool() && !IsIconic(h).as_bool()
    }
}

/// Área livre (sem a barra de tarefas) e escala do monitor da janela.
pub fn tela_de(h: HWND) -> (Ret, f32) {
    unsafe {
        let m = MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST);
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let (mut x, mut y) = (96, 96);
        let _ = GetMonitorInfoW(m, &mut i);
        let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        let r = i.rcWork;
        (Ret { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top }, (y.max(48) as f32) / 96.)
    }
}

/// Onde salvar, e se a pessoa já disse no diálogo que pode trocar o que existe lá.
pub fn escolhe_salvar(w: &slint::Window, sugestao: &str, f: Formato) -> Option<(PathBuf, bool)> {
    let completa = |p: PathBuf| {
        if p.extension().is_some_and(|e| e.eq_ignore_ascii_case(f.extensao())) {
            return p;
        }
        let mut s = p.into_os_string();
        s.push(".");
        s.push(f.extensao());
        s.into()
    };
    if crate::protegido() {
        return std::env::var_os("PASSOS_TESTE_SALVAR").map(|p| (completa(p.into()), true));
    }
    let p = rfd::FileDialog::new().set_parent(&w.window_handle()).set_title("Salvar os passos").add_filter(f.nome(), &[f.extensao()]).set_file_name(sugestao).save_file()?;
    let q = completa(p.clone());
    // O Windows só perguntou sobre o nome digitado: se ele mudou, ninguém autorizou a troca.
    let vale = q == p;
    Some((q, vale))
}
