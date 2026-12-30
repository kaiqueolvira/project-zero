//! Lugar e tamanho da janela: canto de baixo, à esquerda, como a original.

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint, MonitorFromWindow};
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn hwnd(w: &slint::Window) -> Option<HWND> {
    let h = w.window_handle();
    match h.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

fn trabalho(m: windows::Win32::Graphics::Gdi::HMONITOR) -> RECT {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe {
        let _ = GetMonitorInfoW(m, &mut i);
    }
    i.rcWork
}

/// Nova posição de cima: mantém o topo se couber; senão sobe só o necessário.
/// Devolve (y, cresceu para cima).
pub fn encaixar_y(y: i32, alt: i32, topo: i32, base: i32) -> (i32, bool) {
    if y + alt <= base { (y, false) } else { ((base - alt).max(topo), true) }
}

/// Põe no canto de baixo à esquerda do monitor onde está o mouse.
pub fn no_canto(w: &slint::Window) {
    let Some(h) = hwnd(w) else { return };
    unsafe {
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let t = trabalho(MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST));
        let mut r = RECT::default();
        let _ = GetWindowRect(h, &mut r);
        let vao = (12.0 * w.scale_factor()) as i32;
        let y = (t.bottom - vao - (r.bottom - r.top)).max(t.top);
        let _ = SetWindowPos(h, None, t.left + vao, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

/// Lugar provável antes de a janela nativa existir, para não piscar noutro canto.
pub fn canto_previsto(altura: f32) -> slint::PhysicalPosition {
    unsafe {
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let m = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let t = trabalho(m);
        let (mut x, mut y) = (96, 96);
        let _ = windows::Win32::UI::HiDpi::GetDpiForMonitor(m, windows::Win32::UI::HiDpi::MDT_EFFECTIVE_DPI, &mut x, &mut y);
        let e = y as f32 / 96.0;
        slint::PhysicalPosition::new(t.left + (12.0 * e) as i32, (t.bottom - ((altura + 32.0 + 20.0) * e) as i32).max(t.top))
    }
}

/// Cabe crescer `alt` (altura lógica do conteúdo) para baixo sem sair da tela?
pub fn cabe_embaixo(w: &slint::Window, alt: f32) -> bool {
    let Some(h) = hwnd(w) else { return true };
    let (r, nova, t) = medir(w, h, alt);
    r.top + nova <= t.bottom
}

fn medir(w: &slint::Window, h: HWND, alt: f32) -> (RECT, i32, RECT) {
    unsafe {
        let mut r = RECT::default();
        let _ = GetWindowRect(h, &mut r);
        let mut c = RECT::default();
        let _ = GetClientRect(h, &mut c);
        let nova = (alt * w.scale_factor()).round() as i32 + (r.bottom - r.top) - c.bottom;
        (r, nova, trabalho(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST)))
    }
}

/// Muda a altura do conteúdo de uma vez só (tamanho e posição juntos).
/// `base_fixa`: a borda de baixo fica parada (a janela cresce e encolhe por cima).
pub fn altura(w: &slint::Window, alt: f32, base_fixa: bool) {
    let Some(h) = hwnd(w) else { return };
    let (r, nova, t) = medir(w, h, alt);
    let y = if base_fixa { (r.bottom - nova).max(t.top) } else { encaixar_y(r.top, nova, t.top, t.bottom).0 };
    unsafe {
        let _ = SetWindowPos(h, None, r.left, y, r.right - r.left, nova, SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

/// Traz para a frente. O Windows às vezes recusa quando o atalho veio de outro app; aí a fila
/// de entrada é emprestada só pelo tempo da troca (o mesmo que lançadores fazem).
pub fn para_frente(w: &slint::Window) {
    if fluent::em_teste() {
        return;
    }
    use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    let Some(h) = hwnd(w) else { return };
    unsafe {
        if SetForegroundWindow(h).as_bool() && GetForegroundWindow() == h {
            return;
        }
        let outro = GetWindowThreadProcessId(GetForegroundWindow(), None);
        let eu = GetCurrentThreadId();
        if outro != 0 && outro != eu && AttachThreadInput(eu, outro, true).as_bool() {
            let _ = BringWindowToTop(h);
            let _ = SetForegroundWindow(h);
            let _ = AttachThreadInput(eu, outro, false);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn cresce_para_cima_so_quando_precisa() {
        assert_eq!(super::encaixar_y(100, 300, 0, 1000), (100, false));
        assert_eq!(super::encaixar_y(800, 400, 0, 1000), (600, true));
        assert_eq!(super::encaixar_y(800, 2000, 40, 1000), (40, true));
    }
}
