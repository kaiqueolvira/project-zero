//! A janela que não rouba o foco: estilos, mover, esmaecer e encaixar na borda (AppBar).

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::cell::RefCell;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const AVISO: u32 = WM_APP + 0x31;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Borda {
    Cima,
    Baixo,
}

struct Encaixe {
    borda: Borda,
    /// Onde estava solta, para voltar.
    antes: RECT,
}

thread_local! {
    static ENCAIXE: RefCell<Option<Encaixe>> = const { RefCell::new(None) };
}

pub fn hwnd(w: &slint::Window) -> Option<HWND> {
    let h = w.window_handle();
    match h.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

/// Janela em primeiro plano, como número.
pub fn frente() -> isize {
    unsafe { GetForegroundWindow().0 as isize }
}

/// Aplica "não ativa" e "sempre por cima", e devolve o foco a quem estava com ele.
pub fn sem_foco(h: HWND, anterior: isize) {
    unsafe {
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
        let novo = ex | (WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_APPWINDOW).0 as isize;
        SetWindowLongPtrW(h, GWL_EXSTYLE, novo);
        let f = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED;
        let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, f);
        let _ = SetWindowSubclass(h, Some(procedimento), 1, 0);
        if !fluent::em_teste() && anterior != 0 && anterior != h.0 as isize {
            let _ = SetForegroundWindow(HWND(anterior as *mut _));
        }
    }
}

unsafe extern "system" fn procedimento(h: HWND, m: u32, w: WPARAM, l: LPARAM, _id: usize, _d: usize) -> LRESULT {
    unsafe {
        match m {
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            AVISO => {
                match w.0 as u32 {
                    ABN_POSCHANGED => reposicionar(h),
                    // Alguém entrou ou saiu da tela cheia.
                    ABN_FULLSCREENAPP => {
                        let z = if l.0 != 0 { HWND_BOTTOM } else { HWND_TOPMOST };
                        let _ = SetWindowPos(h, Some(z), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                    }
                    _ => {}
                }
                return LRESULT(0);
            }
            WM_EXITSIZEMOVE => reposicionar(h),
            WM_NCDESTROY => {
                desencaixar(h);
                let _ = RemoveWindowSubclass(h, Some(procedimento), 1);
            }
            _ => {}
        }
        DefSubclassProc(h, m, w, l)
    }
}

fn info(m: HMONITOR) -> MONITORINFO {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe {
        let _ = GetMonitorInfoW(m, &mut i);
    }
    i
}

fn retangulo(h: HWND) -> RECT {
    let mut r = RECT::default();
    unsafe {
        let _ = GetWindowRect(h, &mut r);
    }
    r
}

/// Onde a janela fica encostada numa borda de `area`, com a altura pedida (até metade).
pub fn faixa(area: RECT, borda: Borda, alt: i32) -> RECT {
    let alt = alt.min((area.bottom - area.top) / 2);
    match borda {
        Borda::Cima => RECT { bottom: area.top + alt, ..area },
        Borda::Baixo => RECT { top: area.bottom - alt, ..area },
    }
}

fn por(h: HWND, r: RECT) {
    unsafe {
        let _ = SetWindowPos(h, Some(HWND_TOPMOST), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE);
    }
}

pub fn encaixada() -> bool {
    ENCAIXE.with_borrow(|e| e.is_some())
}

fn dados(h: HWND) -> APPBARDATA {
    APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: h, uCallbackMessage: AVISO, ..Default::default() }
}

/// ÚNICO ponto que fala com a área de trabalho dos outros programas. Em teste, não fala.
fn appbar(msg: u32, d: &mut APPBARDATA) -> usize {
    if fluent::em_teste() {
        return 1;
    }
    unsafe { SHAppBarMessage(msg, d) }
}

fn reposicionar(h: HWND) {
    let Some(borda) = ENCAIXE.with_borrow(|e| e.as_ref().map(|e| e.borda)) else { return };
    let r = retangulo(h);
    let tela = info(unsafe { MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) });
    let alt = r.bottom - r.top;
    let mut d = dados(h);
    d.uEdge = if borda == Borda::Cima { ABE_TOP } else { ABE_BOTTOM };
    d.rc = faixa(if fluent::em_teste() { tela.rcWork } else { tela.rcMonitor }, borda, alt);
    let alt = d.rc.bottom - d.rc.top;
    // O Windows desvia da barra de tarefas e de outras barras.
    appbar(ABM_QUERYPOS, &mut d);
    match borda {
        Borda::Cima => d.rc.bottom = d.rc.top + alt,
        Borda::Baixo => d.rc.top = d.rc.bottom - alt,
    }
    appbar(ABM_SETPOS, &mut d);
    por(h, d.rc);
}

pub fn encaixar(h: HWND, borda: Borda) {
    if !encaixada() {
        if appbar(ABM_NEW, &mut dados(h)) == 0 {
            return;
        }
        ENCAIXE.set(Some(Encaixe { borda, antes: retangulo(h) }));
    }
    ENCAIXE.with_borrow_mut(|e| {
        if let Some(e) = e {
            e.borda = borda;
        }
    });
    reposicionar(h);
}

/// Devolve a área de trabalho e volta ao tamanho de antes.
pub fn desencaixar(h: HWND) {
    if let Some(e) = ENCAIXE.take() {
        appbar(ABM_REMOVE, &mut dados(h));
        por(h, e.antes);
    }
}

/// Mover para cima ou para baixo: encaixada, troca de borda; solta, encosta na área de trabalho.
pub fn mover(h: HWND, borda: Borda) {
    if encaixada() {
        encaixar(h, borda);
        return;
    }
    let r = retangulo(h);
    let t = info(unsafe { MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) }).rcWork;
    let f = faixa(t, borda, r.bottom - r.top);
    por(h, RECT { left: r.left, right: r.right, ..f });
}

/// Esmaecer: deixa ver e ler o que está atrás.
pub fn esmaecer(h: HWND, sim: bool) {
    unsafe {
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
        let l = WS_EX_LAYERED.0 as isize;
        if sim {
            SetWindowLongPtrW(h, GWL_EXSTYLE, ex | l);
            let _ = SetLayeredWindowAttributes(h, COLORREF(0), 90, LWA_ALPHA);
        } else {
            let _ = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA);
            SetWindowLongPtrW(h, GWL_EXSTYLE, ex & !l);
        }
    }
}

/// Tamanho pedido (em pixels) encostado embaixo: `lado` −1 esquerda, 0 centro, 1 direita.
/// Largura 0 = a área de trabalho toda.
pub fn caber(area: RECT, larg: i32, alt: i32, lado: i32) -> RECT {
    let (aw, ah) = (area.right - area.left, area.bottom - area.top);
    let larg = if larg == 0 { aw } else { larg.min(aw) };
    let alt = alt.min(ah * 2 / 3);
    let x = match lado {
        -1 => area.left,
        1 => area.right - larg,
        _ => area.left + (aw - larg) / 2,
    };
    RECT { left: x, top: area.bottom - alt, right: x + larg, bottom: area.bottom }
}

/// Muda tamanho e lugar da janela solta; encaixada, só a altura.
pub fn arrumar(h: HWND, larg: i32, alt: i32, lado: i32) {
    let t = info(unsafe { MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) }).rcWork;
    if encaixada() {
        let r = retangulo(h);
        por(h, RECT { top: r.bottom - alt.min((t.bottom - t.top) / 2), ..r });
        reposicionar(h);
        return;
    }
    por(h, caber(t, larg, alt, lado));
}

/// Primeiro lugar: centro, na parte de baixo da área de trabalho.
pub fn comeco(h: HWND) {
    let r = retangulo(h);
    let t = info(unsafe { MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) }).rcWork;
    let larg = (r.right - r.left).min(t.right - t.left);
    let alt = r.bottom - r.top;
    let x = t.left + (t.right - t.left - larg) / 2;
    por(h, RECT { left: x, top: (t.bottom - alt - 8).max(t.top), right: x + larg, bottom: t.bottom - 8 });
}

/// A janela da frente é de administrador e este teclado não? Aí o Windows descarta as teclas.
pub fn frente_bloqueada() -> bool {
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
    use windows::Win32::System::Threading::{OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION};
    if fluent::em_teste() || unsafe { IsUserAnAdmin().as_bool() } {
        return false;
    }
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
        if pid == 0 {
            return false;
        }
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return true };
        let mut t = HANDLE::default();
        let r = match OpenProcessToken(p, TOKEN_QUERY, &mut t) {
            Err(_) => true,
            Ok(()) => {
                let mut e = TOKEN_ELEVATION::default();
                let mut n = 0;
                let ok = GetTokenInformation(t, TokenElevation, Some(&mut e as *mut _ as *mut _), size_of_val(&e) as u32, &mut n).is_ok();
                let _ = CloseHandle(t);
                ok && e.TokenIsElevated != 0
            }
        };
        let _ = CloseHandle(p);
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tamanhos_do_teclado_de_toque() {
        let t = RECT { left: 100, top: 0, right: 2100, bottom: 1000 };
        assert_eq!(caber(t, 460, 300, -1), RECT { left: 100, top: 700, right: 560, bottom: 1000 });
        assert_eq!(caber(t, 460, 300, 1), RECT { left: 1640, top: 700, right: 2100, bottom: 1000 });
        assert_eq!(caber(t, 0, 300, 0), RECT { top: 700, ..t });
        let grande = caber(t, 9999, 9999, 0);
        assert_eq!((grande.left, grande.right, grande.top), (100, 2100, 334));
    }

    #[test]
    fn faixa_na_borda() {
        let t = RECT { left: 0, top: 40, right: 1000, bottom: 1040 };
        assert_eq!(faixa(t, Borda::Baixo, 300), RECT { top: 740, ..t });
        assert_eq!(faixa(t, Borda::Cima, 300), RECT { bottom: 340, ..t });
        // Nunca toma mais que metade da tela.
        assert_eq!(faixa(t, Borda::Baixo, 5000).top, 540);
    }
}
