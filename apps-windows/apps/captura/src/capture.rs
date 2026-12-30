//! Captura de tela via GDI (BitBlt), sem nenhuma dependência externa além da API
//! do Windows. Coordenadas sempre em pixels físicos (o processo é "per-monitor
//! DPI aware v2").

use image::RgbaImage;

/// Retângulo em pixels físicos da área de trabalho virtual.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && py >= self.y && px < self.x + self.w && py < self.y + self.h
    }

    pub fn intersect(&self, o: &Rect) -> Option<Rect> {
        let x0 = self.x.max(o.x);
        let y0 = self.y.max(o.y);
        let x1 = (self.x + self.w).min(o.x + o.w);
        let y1 = (self.y + self.h).min(o.y + o.h);
        (x1 > x0 && y1 > y0).then(|| Rect { x: x0, y: y0, w: x1 - x0, h: y1 - y0 })
    }
}

/// Um monitor: retângulo completo e área de trabalho (sem a barra de tarefas).
#[derive(Clone, Copy, Debug)]
pub struct Monitor {
    pub rect: Rect,
    pub work: Rect,
}

/// Uma janela que pode ser escolhida: identificação e retângulo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Janela {
    pub hwnd: isize,
    pub r: Rect,
}

/// "Tela" inventada para os testes: nunca a de verdade.
fn tela_de_ensaio(r: Rect) -> RgbaImage {
    let mut img = RgbaImage::from_fn(r.w as u32, r.h as u32, |x, y| {
        if (x / 80 + y / 80) % 2 == 0 { image::Rgba([232, 238, 250, 255]) } else { image::Rgba([222, 230, 246, 255]) }
    });
    for y in 120..640.min(img.height()) {
        for x in 100..900.min(img.width()) {
            img.put_pixel(x, y, image::Rgba([255, 255, 255, 255]));
        }
    }
    let t = |img: &mut RgbaImage, x: f32, y: f32, s: &str| crate::text::draw(img, x, y, s, [30, 30, 40, 255], 26.0);
    t(&mut img, 140.0, 150.0, "Ficha do cliente (dados inventados)");
    t(&mut img, 140.0, 210.0, "E-mail: maria@exemplo.com.br");
    t(&mut img, 140.0, 250.0, "Telefone: (11) 98765-4321");
    for (i, l) in [["Produto", "Preço", "Quantidade"], ["Tela", "120,00", "3"], ["Bateria", "80,50", "12"]].iter().enumerate() {
        for (j, c) in l.iter().enumerate() {
            t(&mut img, 140.0 + j as f32 * 240.0, 330.0 + i as f32 * 45.0, c);
        }
    }
    for y in 480..600.min(img.height()) {
        for x in 140..860.min(img.width()) {
            img.put_pixel(x, y, image::Rgba([(x / 4) as u8, 90, 200, 255]));
        }
    }
    img
}

#[cfg(windows)]
mod imp {
    use super::*;
    use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
    use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, CreateCompatibleBitmap, CreateCompatibleDC,
        DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST,
        MONITORINFO, MonitorFromPoint, MonitorFromWindow, ReleaseDC, SRCCOPY, SelectObject,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GWL_EXSTYLE, GetClassNameW, GetCursorPos, GetSystemMetrics, GetWindowLongW,
        GetWindowThreadProcessId, IsIconic, IsWindowVisible, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
        SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, WS_EX_TRANSPARENT,
    };
    use windows::core::BOOL;

    fn rect_from(r: RECT) -> Rect {
        Rect { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top }
    }

    /// Liga o modo "per-monitor DPI aware v2" (o winit costuma fazer isso também;
    /// chamar duas vezes é inofensivo).
    pub fn enable_dpi_awareness() {
        use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
    }

    /// Tela pequena e fixa dos ensaios.
    const ENSAIO: Rect = Rect { x: 0, y: 0, w: 1100, h: 760 };

    pub fn cursor_pos() -> (i32, i32) {
        if crate::sistema::em_teste() {
            return (300, 300);
        }
        let mut p = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut p);
        }
        (p.x, p.y)
    }

    fn monitor_info(h: windows::Win32::Graphics::Gdi::HMONITOR) -> Monitor {
        if crate::sistema::em_teste() {
            return Monitor { rect: ENSAIO, work: ENSAIO };
        }
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        unsafe {
            let _ = GetMonitorInfoW(h, &mut mi);
        }
        Monitor { rect: rect_from(mi.rcMonitor), work: rect_from(mi.rcWork) }
    }

    pub fn monitor_under_cursor() -> Monitor {
        let (x, y) = cursor_pos();
        monitor_info(unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) })
    }

    pub fn monitor_at(x: i32, y: i32) -> Monitor {
        monitor_info(unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) })
    }

    /// Cantos arredondados do Windows 11 numa janela sem moldura.
    pub fn round_corners(hwnd: isize) {
        use windows::Win32::Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute};
        let pref = DWMWCP_ROUND;
        unsafe {
            let _ = DwmSetWindowAttribute(HWND(hwnd as *mut _), DWMWA_WINDOW_CORNER_PREFERENCE, &pref as *const _ as *const _, 4);
        }
    }

    pub fn monitor_of_window(hwnd: isize) -> Monitor {
        monitor_info(unsafe { MonitorFromWindow(HWND(hwnd as *mut _), MONITOR_DEFAULTTONEAREST) })
    }

    pub fn virtual_screen() -> Rect {
        if crate::sistema::em_teste() {
            return ENSAIO;
        }
        unsafe {
            Rect {
                x: GetSystemMetrics(SM_XVIRTUALSCREEN),
                y: GetSystemMetrics(SM_YVIRTUALSCREEN),
                w: GetSystemMetrics(SM_CXVIRTUALSCREEN),
                h: GetSystemMetrics(SM_CYVIRTUALSCREEN),
            }
        }
    }

    /// Copia uma região da tela para um buffer RGBA.
    pub fn capture_rect(r: Rect) -> Option<RgbaImage> {
        if r.w <= 0 || r.h <= 0 {
            return None;
        }
        if crate::sistema::em_teste() {
            return Some(tela_de_ensaio(r));
        }
        unsafe {
            let screen = GetDC(None);
            if screen.is_invalid() {
                return None;
            }
            let mem = CreateCompatibleDC(Some(screen));
            let bmp = CreateCompatibleBitmap(screen, r.w, r.h);
            let old = SelectObject(mem, bmp.into());
            let ok = BitBlt(mem, 0, 0, r.w, r.h, Some(screen), r.x, r.y, SRCCOPY | CAPTUREBLT).is_ok();

            let mut info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: r.w,
                    biHeight: -r.h, // de cima para baixo
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut buf = vec![0u8; (r.w as usize) * (r.h as usize) * 4];
            SelectObject(mem, old);
            let lines = if ok {
                GetDIBits(mem, bmp, 0, r.h as u32, Some(buf.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS)
            } else {
                0
            };
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(mem);
            ReleaseDC(None, screen);
            if lines == 0 {
                return None;
            }
            // BGRA → RGBA, alfa opaco.
            for px in buf.chunks_exact_mut(4) {
                px.swap(0, 2);
                px[3] = 255;
            }
            RgbaImage::from_raw(r.w as u32, r.h as u32, buf)
        }
    }

    /// Janelas visíveis de nível superior, da frente para trás, com o retângulo
    /// real (sem a sombra invisível do Windows 11). Ignora as do próprio processo.
    pub fn list_windows() -> Vec<Janela> {
        if crate::sistema::em_teste() {
            let r = Rect { x: 100, y: 120, w: 800, h: 520 };
            return vec![janela_de_ensaio().unwrap_or(Janela { hwnd: 0, r })];
        }
        unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
            unsafe {
                let out = &mut *(lparam.0 as *mut Vec<Janela>);
                if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
                    return BOOL(1);
                }
                let mut pid = 0u32;
                GetWindowThreadProcessId(hwnd, Some(&mut pid));
                if pid == std::process::id() {
                    return BOOL(1);
                }
                let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
                if ex & WS_EX_TRANSPARENT.0 != 0 {
                    return BOOL(1);
                }
                let mut cloaked: u32 = 0;
                let _ = DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, &mut cloaked as *mut u32 as *mut _, 4);
                if cloaked != 0 {
                    return BOOL(1);
                }
                let mut class = [0u16; 64];
                let n = GetClassNameW(hwnd, &mut class) as usize;
                let class = String::from_utf16_lossy(&class[..n]);
                if class == "Progman" || class == "WorkerW" {
                    return BOOL(1);
                }
                if let Some(r) = window_rect(hwnd.0 as isize).filter(|r| r.w > 1 && r.h > 1) {
                    out.push(Janela { hwnd: hwnd.0 as isize, r });
                }
                BOOL(1)
            }
        }
        let mut out: Vec<Janela> = Vec::new();
        unsafe {
            let _ = EnumWindows(Some(cb), LPARAM(&mut out as *mut Vec<Janela> as isize));
        }
        out
    }

    /// Retângulo visível de uma janela (sem a sombra). `None` = ela não existe mais.
    pub fn window_rect(hwnd: isize) -> Option<Rect> {
        let h = HWND(hwnd as *mut _);
        let mut r = RECT::default();
        unsafe {
            let n = std::mem::size_of::<RECT>() as u32;
            if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut RECT as *mut _, n).is_err() {
                windows::Win32::UI::WindowsAndMessaging::GetWindowRect(h, &mut r).ok()?;
            }
        }
        Some(rect_from(r))
    }

    /// Só em teste: uma janela pintada por aqui, que anda sozinha, para ensaiar a gravação que
    /// segue uma janela. Vive na área de trabalho escondida do `palco`.
    fn janela_de_ensaio() -> Option<Janela> {
        use windows::Win32::Foundation::{COLORREF, LRESULT, WPARAM};
        use windows::Win32::Graphics::Gdi::{BeginPaint, CreateSolidBrush, EndPaint, FillRect, PAINTSTRUCT};
        use windows::Win32::UI::WindowsAndMessaging::*;
        use windows::core::w;
        if std::env::var_os("CAPTURA_TESTE_JANELA").is_none() || !fluent::em_teste() {
            return None;
        }
        unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
            unsafe {
                match m {
                    WM_PAINT => {
                        let mut ps = PAINTSTRUCT::default();
                        let dc = BeginPaint(h, &mut ps);
                        // Metade vermelha, metade verde: dá para ver se o quadro ficou torto.
                        for (i, c) in [0x002020e0u32, 0x0020c020].into_iter().enumerate() {
                            let b = CreateSolidBrush(COLORREF(c));
                            let x = i as i32 * 200;
                            FillRect(dc, &RECT { left: x, top: 0, right: x + 200, bottom: 300 }, b);
                            let _ = DeleteObject(b.into());
                        }
                        let _ = EndPaint(h, &ps);
                        LRESULT(0)
                    }
                    _ => DefWindowProcW(h, m, wp, l),
                }
            }
        }
        unsafe {
            let wc = WNDCLASSW { lpfnWndProc: Some(proc), lpszClassName: w!("CapturaEnsaio"), ..Default::default() };
            RegisterClassW(&wc);
            let h = CreateWindowExW(WS_EX_NOACTIVATE, w!("CapturaEnsaio"), w!("Ensaio"), WS_POPUP | WS_VISIBLE, 100, 120, 400, 300, None, None, None, None).ok()?;
            let alvo = h.0 as isize;
            std::thread::spawn(move || {
                let h = HWND(alvo as *mut _);
                let mut r = RECT::default();
                while GetWindowRect(h, &mut r).is_ok() && r.left < 600 {
                    let _ = SetWindowPos(h, None, r.left + 6, r.top + 3, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
                    std::thread::sleep(std::time::Duration::from_millis(150));
                }
            });
            Some(Janela { hwnd: h.0 as isize, r: window_rect(h.0 as isize)? })
        }
    }

    /// Esconde/mostra uma janela nativa sem o Slint saber (assim o loop de eventos
    /// não termina enquanto a janela principal some para a captura).
    pub fn set_visible(hwnd: isize, visible: bool) {
        use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOW, SetForegroundWindow, ShowWindow};
        let h = HWND(hwnd as *mut _);
        unsafe {
            let _ = ShowWindow(h, if visible { SW_SHOW } else { SW_HIDE });
            if visible {
                let _ = SetForegroundWindow(h);
            }
        }
    }

    /// Coloca a janela acima de todas (inclusive da barra de tarefas) e dá o foco.
    pub fn bring_to_top(hwnd: isize) {
        use windows::Win32::UI::WindowsAndMessaging::{
            BringWindowToTop, HWND_TOPMOST, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SetForegroundWindow,
            SetWindowPos,
        };
        let h = HWND(hwnd as *mut _);
        unsafe {
            let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);
            let _ = BringWindowToTop(h);
            let _ = SetForegroundWindow(h);
        }
    }

    /// Deixa a janela fora de qualquer captura de tela (DXGI, GDI, WGC):
    /// a barra de gravação e a moldura não aparecem no vídeo.
    pub fn exclude_from_capture(hwnd: isize) -> bool {
        use windows::Win32::UI::WindowsAndMessaging::{SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE};
        unsafe { SetWindowDisplayAffinity(HWND(hwnd as *mut _), WDA_EXCLUDEFROMCAPTURE).is_ok() }
    }

    /// Posiciona uma janela (pixels físicos) acima das outras, sem roubar o foco.
    pub fn place_topmost(hwnd: isize, x: i32, y: i32) {
        use windows::Win32::UI::WindowsAndMessaging::{HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOSIZE, SWP_SHOWWINDOW, SetWindowPos};
        unsafe {
            let _ = SetWindowPos(HWND(hwnd as *mut _), Some(HWND_TOPMOST), x, y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
        }
    }

    /// Moldura vermelha em volta da região gravada: janela nativa vazada (só a
    /// borda existe), que não recebe cliques e fica fora da captura.
    pub struct FrameWindow(HWND);

    /// Cor da moldura em COLORREF (0x00BBGGRR): o vermelho de erro do tema em uso.
    static FRAME_COLOR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x0024_12e8);

    impl FrameWindow {
        /// `rgb` é a cor da moldura (o `err` da paleta do Maktub).
        pub fn show(region: Rect, thickness: i32, rgb: (u8, u8, u8)) -> Option<FrameWindow> {
            use windows::Win32::Foundation::{COLORREF, LRESULT, RECT, WPARAM};
            use windows::Win32::Graphics::Gdi::{
                CombineRgn, CreateRectRgn, CreateSolidBrush, DeleteObject, FillRect, HDC, RGN_DIFF, SetWindowRgn,
            };
            use windows::Win32::System::LibraryLoader::GetModuleHandleW;
            use windows::Win32::UI::WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, LWA_ALPHA, RegisterClassW, SW_SHOWNOACTIVATE, SetLayeredWindowAttributes,
                ShowWindow, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
                WS_EX_TRANSPARENT, WS_POPUP,
            };
            use windows::core::w;

            unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
                const WM_ERASEBKGND: u32 = 0x0014;
                if m == WM_ERASEBKGND {
                    unsafe {
                        let mut rc = RECT::default();
                        let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(h, &mut rc);
                        let brush = CreateSolidBrush(COLORREF(FRAME_COLOR.load(std::sync::atomic::Ordering::Relaxed)));
                        FillRect(HDC(w.0 as *mut _), &rc, brush);
                        let _ = DeleteObject(brush.into());
                    }
                    return LRESULT(1);
                }
                unsafe { DefWindowProcW(h, m, w, l) }
            }
            FRAME_COLOR.store(
                (rgb.0 as u32) | ((rgb.1 as u32) << 8) | ((rgb.2 as u32) << 16),
                std::sync::atomic::Ordering::Relaxed,
            );
            static REGISTER: std::sync::Once = std::sync::Once::new();
            unsafe {
                let hinst = GetModuleHandleW(None).ok()?;
                REGISTER.call_once(|| {
                    let wc = WNDCLASSW {
                        lpfnWndProc: Some(proc),
                        hInstance: hinst.into(),
                        lpszClassName: w!("CapturaMolduraGravacao"),
                        // O fundo é pintado no WM_ERASEBKGND com a cor do tema (FRAME_COLOR).
                        hbrBackground: CreateSolidBrush(COLORREF(0x0024_12e8)),
                        ..Default::default()
                    };
                    RegisterClassW(&wc);
                });
                let t = thickness;
                let (w, h) = (region.w + 2 * t, region.h + 2 * t);
                let hwnd = CreateWindowExW(
                    WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_LAYERED,
                    w!("CapturaMolduraGravacao"),
                    w!(""),
                    WS_POPUP,
                    region.x - t,
                    region.y - t,
                    w,
                    h,
                    None,
                    None,
                    Some(hinst.into()),
                    None,
                )
                .ok()?;
                let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
                let outer = CreateRectRgn(0, 0, w, h);
                let inner = CreateRectRgn(t, t, w - t, h - t);
                CombineRgn(Some(outer), Some(outer), Some(inner), RGN_DIFF);
                let _ = DeleteObject(inner.into());
                SetWindowRgn(hwnd, Some(outer), true); // o sistema passa a ser dono da região
                exclude_from_capture(hwnd.0 as isize);
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                Some(FrameWindow(hwnd))
            }
        }
    }

    impl FrameWindow {
        /// Acompanha a região (a janela gravada andou ou mudou de tamanho).
        pub fn mover(&self, region: Rect, t: i32) {
            use windows::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, RGN_DIFF, SetWindowRgn};
            use windows::Win32::UI::WindowsAndMessaging::{SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos};
            let (w, h) = (region.w + 2 * t, region.h + 2 * t);
            unsafe {
                let _ = SetWindowPos(self.0, None, region.x - t, region.y - t, w, h, SWP_NOACTIVATE | SWP_NOZORDER);
                let outer = CreateRectRgn(0, 0, w, h);
                let inner = CreateRectRgn(t, t, w - t, h - t);
                CombineRgn(Some(outer), Some(outer), Some(inner), RGN_DIFF);
                let _ = DeleteObject(inner.into());
                SetWindowRgn(self.0, Some(outer), true);
            }
        }
    }

    impl Drop for FrameWindow {
        fn drop(&mut self) {
            unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::DestroyWindow(self.0);
            }
        }
    }

    /// Abre um arquivo no programa padrão do sistema (ex.: o player de vídeo).
    pub fn shell_open(path: &std::path::Path) -> bool {
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        use windows::core::{HSTRING, PCWSTR, w};
        let r = unsafe {
            ShellExecuteW(None, w!("open"), &HSTRING::from(path.as_os_str()), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL)
        };
        r.0 as isize > 32
    }

    /// Pasta "Imagens" do usuário (respeita redirecionamento para o OneDrive).
    pub fn pictures_dir() -> Option<std::path::PathBuf> {
        use windows::Win32::System::Com::CoTaskMemFree;
        use windows::Win32::UI::Shell::{FOLDERID_Pictures, KNOWN_FOLDER_FLAG, SHGetKnownFolderPath};
        unsafe {
            let p = SHGetKnownFolderPath(&FOLDERID_Pictures, KNOWN_FOLDER_FLAG(0), None).ok()?;
            let s = p.to_string().ok();
            CoTaskMemFree(Some(p.0 as *const _));
            s.map(std::path::PathBuf::from)
        }
    }
}

#[cfg(windows)]
pub use imp::*;

/// HWND (como inteiro) da janela nativa de um componente Slint.
pub fn hwnd_of(window: &slint::Window) -> Option<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let handle = window.window_handle();
    let raw = handle.window_handle().ok()?;
    match raw.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}

/// Primeira janela (da frente para trás) que contém o ponto.
pub fn window_at(windows: &[Janela], px: i32, py: i32) -> Option<Janela> {
    windows.iter().copied().find(|j| j.r.contains(px, py))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topmost_window_wins() {
        let wins = [
            Janela { hwnd: 1, r: Rect { x: 100, y: 100, w: 200, h: 200 } },
            Janela { hwnd: 2, r: Rect { x: 0, y: 0, w: 1000, h: 800 } },
        ];
        assert_eq!(window_at(&wins, 150, 150), Some(wins[0]));
        assert_eq!(window_at(&wins, 50, 50), Some(wins[1]));
        assert_eq!(window_at(&wins, 1000, 10), None);
    }

    #[test]
    fn intersect_clips_to_monitor() {
        let mon = Rect { x: 1920, y: 0, w: 2560, h: 1440 };
        let win = Rect { x: 1800, y: -10, w: 400, h: 300 };
        assert_eq!(win.intersect(&mon), Some(Rect { x: 1920, y: 0, w: 280, h: 290 }));
    }

    /// Nos testes a "tela" é inventada: a de verdade nunca é lida.
    #[test]
    fn em_teste_a_tela_e_inventada() {
        let img = capture_rect(Rect { x: 0, y: 0, w: 64, h: 48 }).unwrap();
        assert_eq!(img.dimensions(), (64, 48));
        assert_eq!(img.get_pixel(3, 3).0, [232, 238, 250, 255]);
        assert_eq!(list_windows().len(), 1);
    }
}
