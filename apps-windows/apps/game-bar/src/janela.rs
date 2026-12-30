//! As janelas por cima do jogo: monitores, estilos, foco e a parte escura de trás.

use crate::lugar::Ret;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, w};

pub fn hwnd(w: &slint::Window) -> Option<HWND> {
    let h = w.window_handle();
    match h.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Tela {
    pub id: isize,
    /// Sem a barra de tarefas.
    pub util: Ret,
    pub toda: Ret,
    pub escala: f32,
}

fn ret(r: RECT) -> Ret {
    Ret { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top }
}

fn tela(m: HMONITOR) -> Tela {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let (mut x, mut y) = (96, 96);
    unsafe {
        let _ = GetMonitorInfoW(m, &mut i);
        let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
    }
    Tela { id: m.0 as isize, util: ret(i.rcWork), toda: ret(i.rcMonitor), escala: y as f32 / 96.0 }
}

/// A tela onde está a janela; sem janela, a do mouse.
pub fn tela_de(janela: isize) -> Tela {
    unsafe {
        if janela != 0 {
            return tela(MonitorFromWindow(HWND(janela as *mut _), MONITOR_DEFAULTTONEAREST));
        }
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        tela(MonitorFromPoint(p, MONITOR_DEFAULTTOPRIMARY))
    }
}

pub fn telas() -> Vec<Ret> {
    unsafe extern "system" fn junta(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
        let v = unsafe { &mut *(l.0 as *mut Vec<Ret>) };
        v.push(tela(m).util);
        BOOL(1)
    }
    let mut v: Vec<Ret> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(junta), LPARAM(&mut v as *mut _ as isize));
    }
    v
}

pub fn retangulo(h: HWND) -> Ret {
    let mut r = RECT::default();
    unsafe {
        let _ = GetWindowRect(h, &mut r);
    }
    ret(r)
}

pub fn mover(h: HWND, x: i32, y: i32) {
    unsafe {
        let _ = SetWindowPos(h, Some(HWND_TOPMOST), x, y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Modo {
    /// Não pega o foco do jogo.
    pub quieta: bool,
    /// O clique passa para o que está atrás.
    pub passa: bool,
    /// Opacidade em %.
    pub opaco: f32,
}

pub const ABERTA: Modo = Modo { quieta: false, passa: false, opaco: 100.0 };

/// Estilo estendido para cada modo.
fn estilo(ex: u32, m: Modo) -> u32 {
    let camada = m.passa || m.opaco < 100.0;
    let por = |ex: u32, bit: WINDOW_EX_STYLE, sim: bool| if sim { ex | bit.0 } else { ex & !bit.0 };
    let ex = por(ex, WS_EX_TOOLWINDOW | WS_EX_TOPMOST, true);
    let ex = por(ex, WS_EX_APPWINDOW, false);
    por(por(por(ex, WS_EX_NOACTIVATE, m.quieta), WS_EX_TRANSPARENT, m.passa), WS_EX_LAYERED, camada)
}

pub fn modo(h: HWND, m: Modo) {
    unsafe {
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
        let novo = estilo(ex, m);
        if ex & WS_EX_LAYERED.0 != 0 && novo & WS_EX_LAYERED.0 == 0 {
            let _ = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA);
        }
        if novo != ex {
            SetWindowLongPtrW(h, GWL_EXSTYLE, novo as isize);
        }
        if novo & WS_EX_LAYERED.0 != 0 {
            let a = (m.opaco.clamp(30.0, 100.0) * 2.55).round() as u8;
            let _ = SetLayeredWindowAttributes(h, COLORREF(0), a, LWA_ALPHA);
        }
        let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED);
    }
}

/// A janela não sai em fotos nem em gravações (deste ou de outro programa).
pub fn fora_das_capturas(h: HWND) {
    // O palco fotografa a janela para conferir o visual.
    if !fluent::em_teste() {
        unsafe {
            let _ = SetWindowDisplayAffinity(h, WDA_EXCLUDEFROMCAPTURE);
        }
    }
}

/// Janela da frente, se não for deste programa nem a área de trabalho.
pub fn frente() -> Option<isize> {
    unsafe {
        let h = GetForegroundWindow();
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        if h.is_invalid() || pid == 0 || pid == std::process::id() {
            return None;
        }
        let mut c = [0u16; 32];
        let n = GetClassNameW(h, &mut c).max(0) as usize;
        let c = String::from_utf16_lossy(&c[..n]);
        (!["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"].contains(&c.as_str())).then_some(h.0 as isize)
    }
}

/// O jogo: a janela da frente ou, se ela é nossa, a primeira de verdade logo atrás.
pub fn candidata() -> Option<isize> {
    if crate::sistema::em_teste() {
        return None;
    }
    use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
    frente().or_else(|| unsafe {
        let mut h = GetTopWindow(None).ok()?;
        // Muito mais janelas do que qualquer área de trabalho tem; evita girar se a ordem mudar.
        for _ in 0..2000 {
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
            let mut oculta = 0u32;
            let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut oculta as *mut u32 as *mut _, 4);
            let area = retangulo(h);
            if pid != std::process::id()
                && IsWindowVisible(h).as_bool()
                && !IsIconic(h).as_bool()
                && oculta == 0
                && ex & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) == 0
                && area.w > 100
                && area.h > 100
                && !titulo(h.0 as isize).is_empty()
                && titulo(h.0 as isize) != "Program Manager"
            {
                return Some(h.0 as isize);
            }
            h = GetWindow(h, GW_HWNDNEXT).ok()?;
        }
        None
    })
}

/// Mostra sem tirar o foco do jogo, ou esconde.
pub fn mostrar(h: HWND, sim: bool) {
    unsafe {
        let _ = ShowWindow(h, if sim { SW_SHOWNOACTIVATE } else { SW_HIDE });
    }
}

pub fn existe(h: isize) -> bool {
    h != 0 && unsafe { IsWindow(Some(HWND(h as *mut _))).as_bool() }
}

pub fn titulo(h: isize) -> String {
    let mut b = [0u16; 200];
    let n = unsafe { GetWindowTextW(HWND(h as *mut _), &mut b) }.max(0) as usize;
    String::from_utf16_lossy(&b[..n]).trim().to_string()
}

/// Pede o foco para a barra. O Windows costuma deixar, porque o atalho acabou de passar por aqui;
/// se recusar, a barra aparece do mesmo jeito e basta clicar. De propósito, a fila de entrada do
/// jogo nunca é emprestada para forçar a troca.
pub fn para_frente(h: HWND) {
    if !crate::sistema::em_teste() {
        unsafe {
            let _ = BringWindowToTop(h);
            let _ = SetForegroundWindow(h);
        }
    }
}

pub fn devolver_foco(h: isize) {
    if !crate::sistema::em_teste() && existe(h) {
        unsafe {
            let _ = SetForegroundWindow(HWND(h as *mut _));
        }
    }
}

/// A parte escura atrás da barra. Clicar nela fecha a barra.
pub struct Veu(HWND);

unsafe extern "system" fn proc_veu(h: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_LBUTTONUP | WM_RBUTTONUP => {
            crate::pedir(crate::Acao::Faz(crate::Faz::FecharBarra, 0));
            LRESULT(0)
        }
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => unsafe { DefWindowProcW(h, m, wp, l) },
    }
}

impl Veu {
    pub fn novo(r: Ret) -> Option<Veu> {
        unsafe {
            let inst = GetModuleHandleW(None).ok()?;
            static UMA: std::sync::Once = std::sync::Once::new();
            UMA.call_once(|| {
                let c = WNDCLASSW {
                    lpfnWndProc: Some(proc_veu),
                    hInstance: inst.into(),
                    lpszClassName: w!("AppsLimposGameBarVeu"),
                    hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    ..Default::default()
                };
                RegisterClassW(&c);
            });
            let ex = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            let h = CreateWindowExW(ex, w!("AppsLimposGameBarVeu"), w!("Fundo escuro"), WS_POPUP, r.x, r.y, r.w, r.h, None, None, Some(inst.into()), None).ok()?;
            let _ = SetLayeredWindowAttributes(h, COLORREF(0), 110, LWA_ALPHA);
            fora_das_capturas(h);
            let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
            Some(Veu(h))
        }
    }
}

impl Drop for Veu {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estilos_de_cada_modo() {
        let tem = |e: u32, b: WINDOW_EX_STYLE| e & b.0 != 0;
        let a = estilo(WS_EX_APPWINDOW.0, ABERTA);
        assert!(tem(a, WS_EX_TOOLWINDOW) && tem(a, WS_EX_TOPMOST) && !tem(a, WS_EX_APPWINDOW));
        assert!(!tem(a, WS_EX_NOACTIVATE) && !tem(a, WS_EX_LAYERED) && !tem(a, WS_EX_TRANSPARENT));
        let f = estilo(a, Modo { quieta: true, passa: true, opaco: 100.0 });
        assert!(tem(f, WS_EX_NOACTIVATE) && tem(f, WS_EX_LAYERED) && tem(f, WS_EX_TRANSPARENT));
        // Abrir a barra de novo devolve o clique ao widget.
        assert_eq!(estilo(f, ABERTA), a);
        assert!(tem(estilo(a, Modo { quieta: true, passa: false, opaco: 60.0 }), WS_EX_LAYERED));
    }
}
