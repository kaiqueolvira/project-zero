//! Pedaços de UI Automation que a Lupa usa: retângulos de texto e o cursor de texto.

use crate::motor::Ret;
use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, SAFEARRAY};
use windows::Win32::System::Ole::{SafeArrayAccessData, SafeArrayDestroy, SafeArrayGetLBound, SafeArrayGetUBound, SafeArrayUnaccessData};
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::{GUITHREADINFO, GetGUIThreadInfo};
use windows::core::Result;

/// Lê e libera a lista de números (x, y, largura, altura...) que o UIA devolve.
unsafe fn numeros(a: *mut SAFEARRAY) -> Vec<f64> {
    if a.is_null() {
        return Vec::new();
    }
    unsafe {
        let mut v = Vec::new();
        if let (Ok(b), Ok(c)) = (SafeArrayGetLBound(a, 1), SafeArrayGetUBound(a, 1)) {
            let mut p = std::ptr::null_mut();
            if c >= b && SafeArrayAccessData(a, &mut p).is_ok() {
                v = std::slice::from_raw_parts(p as *const f64, (c - b + 1) as usize).to_vec();
                let _ = SafeArrayUnaccessData(a);
            }
        }
        let _ = SafeArrayDestroy(a);
        v
    }
}

pub fn retangulos(r: &IUIAutomationTextRange) -> Vec<Ret> {
    let Ok(a) = (unsafe { r.GetBoundingRectangles() }) else { return Vec::new() };
    unsafe { numeros(a) }
        .chunks_exact(4)
        .map(|c| Ret::novo(c[0] as i32, c[1] as i32, c[2] as i32, c[3] as i32))
        .filter(|r| r.w > 0 && r.h > 0)
        .collect()
}

pub fn ret(r: RECT) -> Ret {
    Ret::novo(r.left, r.top, r.right - r.left, r.bottom - r.top)
}

pub fn nova() -> Result<IUIAutomation> {
    unsafe { CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER).or_else(|_| CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)) }
}

/// Faixa vazia no cursor de texto do controle com foco.
pub fn faixa_do_cursor(a: &IUIAutomation) -> Option<(IUIAutomationTextPattern, IUIAutomationTextRange)> {
    unsafe {
        let e = a.GetFocusedElement().ok()?;
        let p: IUIAutomationTextPattern = e.GetCurrentPatternAs(UIA_TextPatternId).ok()?;
        if let Ok(p2) = e.GetCurrentPatternAs::<IUIAutomationTextPattern2>(UIA_TextPattern2Id) {
            let mut ativo = Default::default();
            if let Ok(r) = p2.GetCaretRange(&mut ativo) {
                return Some((p, r));
            }
        }
        let s = p.GetSelection().ok()?;
        (s.Length().ok()? > 0).then(|| s.GetElement(0).ok()).flatten().map(|r| (p, r))
    }
}

/// Onde está o cursor de texto na tela: pelo Windows clássico ou, se o programa não o usa, por UIA.
pub fn cursor(a: &IUIAutomation) -> Option<Ret> {
    unsafe {
        let mut g = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        if GetGUIThreadInfo(0, &mut g).is_ok() && !g.hwndCaret.is_invalid() && g.rcCaret.bottom > g.rcCaret.top {
            let mut p = POINT { x: g.rcCaret.left, y: g.rcCaret.top };
            let _ = ClientToScreen(g.hwndCaret, &mut p);
            return Some(Ret::novo(p.x, p.y, (g.rcCaret.right - g.rcCaret.left).max(1), g.rcCaret.bottom - g.rcCaret.top));
        }
        let (_, r) = faixa_do_cursor(a)?;
        if let Some(r) = retangulos(&r).first() {
            return Some(*r);
        }
        // Faixa vazia não tem retângulo em muitos programas: usa a letra ao lado.
        let r = r.Clone().ok()?;
        r.ExpandToEnclosingUnit(TextUnit_Character).ok()?;
        retangulos(&r).first().map(|r| Ret { w: 1, ..*r })
    }
}
