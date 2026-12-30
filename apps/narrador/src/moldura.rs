//! O contorno em volta do item lido: uma janela vazada, que não recebe clique nem foco.

use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

/// Cor principal do tema, 0xBBGGRR.
pub static COR: AtomicU32 = AtomicU32::new(0);
const CLASSE: PCWSTR = w!("AppsLimpos.MolduraDoNarrador");
const G: i32 = 3;

unsafe extern "system" fn procedimento(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    unsafe {
        if m == WM_ERASEBKGND {
            let mut r = RECT::default();
            let _ = GetClientRect(h, &mut r);
            let p = CreateSolidBrush(COLORREF(COR.load(SeqCst)));
            FillRect(HDC(a.0 as *mut _), &r, p);
            let _ = DeleteObject(p.into());
            return LRESULT(1);
        }
        DefWindowProcW(h, m, a, b)
    }
}

#[derive(Default)]
pub struct Moldura(Option<HWND>);

/// Retângulo da janela em volta do item, já com a espessura.
fn volta(r: (i32, i32, i32, i32)) -> Option<(i32, i32, i32, i32)> {
    (r.2 > 0 && r.3 > 0 && r.2 < 20_000 && r.3 < 20_000).then_some((r.0 - G, r.1 - G, r.2 + 2 * G, r.3 + 2 * G))
}

impl Moldura {
    pub fn por(&mut self, r: Option<(i32, i32, i32, i32)>) {
        if crate::travado() {
            return;
        }
        let Some((x, y, l, a)) = r.and_then(volta) else {
            if let Some(h) = self.0 {
                unsafe {
                    let _ = ShowWindow(h, SW_HIDE);
                }
            }
            return;
        };
        unsafe {
            if self.0.is_none() {
                self.0 = criar();
            }
            let Some(h) = self.0 else { return };
            let forma = CreateRectRgn(0, 0, l, a);
            let dentro = CreateRectRgn(G, G, l - G, a - G);
            CombineRgn(Some(forma), Some(forma), Some(dentro), RGN_DIFF);
            let _ = DeleteObject(dentro.into());
            // A janela passa a ser dona da região.
            SetWindowRgn(h, Some(forma), true);
            let _ = SetWindowPos(h, Some(HWND_TOPMOST), x, y, l, a, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            let _ = InvalidateRect(Some(h), None, true);
        }
    }
}

fn criar() -> Option<HWND> {
    unsafe {
        let i = GetModuleHandleW(None).ok()?;
        let c = WNDCLASSW { lpfnWndProc: Some(procedimento), hInstance: i.into(), lpszClassName: CLASSE, ..Default::default() };
        RegisterClassW(&c);
        let ex = WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let h = CreateWindowExW(ex, CLASSE, w!("Moldura do Narrador"), WS_POPUP, 0, 0, 10, 10, None, None, Some(i.into()), None).ok()?;
        let _ = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA);
        Some(h)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_em_volta_de_item_visivel() {
        assert_eq!(volta((10, 20, 100, 30)), Some((7, 17, 106, 36)));
        assert_eq!(volta((0, 0, 0, 0)), None);
        Moldura::default().por(Some((0, 0, 10, 10)));
    }
}
