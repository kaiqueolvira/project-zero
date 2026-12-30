//! Modo de desenvolvedor: cobre a tela e mostra só o que os programas contam ao Narrador.
//! A cobertura não recebe clique nem foco; some junto com o Narrador.

use std::sync::Mutex;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

pub type Ret = (i32, i32, i32, i32);

/// Nome de cada item e onde ele está, com a origem da cobertura.
static ITENS: Mutex<(i32, i32, Vec<(String, Ret)>)> = Mutex::new((0, 0, Vec::new()));
const CLASSE: PCWSTR = w!("AppsLimpos.ModoDesenvolvedorDoNarrador");
const FUNDO: COLORREF = COLORREF(0);
const TEXTO: COLORREF = COLORREF(0xFFFFFF);
const SEM_NOME: COLORREF = COLORREF(0x5050FF);

fn pintar(dc: HDC, area: RECT, origem: (i32, i32), itens: &[(String, Ret)]) {
    unsafe {
        let preto = CreateSolidBrush(FUNDO);
        FillRect(dc, &area, preto);
        let _ = DeleteObject(preto.into());
        SetBkMode(dc, TRANSPARENT);
        let letra = SelectObject(dc, GetStockObject(DEFAULT_GUI_FONT));
        let (branco, vermelho) = (CreateSolidBrush(TEXTO), CreateSolidBrush(SEM_NOME));
        for (nome, r) in itens {
            let mut c = RECT { left: r.0 - origem.0, top: r.1 - origem.1, right: r.0 - origem.0 + r.2, bottom: r.1 - origem.1 + r.3 };
            let vazio = nome.trim().is_empty();
            // Item sem nome fica em vermelho: é o defeito que o modo existe para achar.
            FrameRect(dc, &c, if vazio { vermelho } else { branco });
            SetTextColor(dc, if vazio { SEM_NOME } else { TEXTO });
            c.left += 3;
            let mut t: Vec<u16> = if vazio { "sem nome" } else { nome }.encode_utf16().take(400).collect();
            DrawTextW(dc, &mut t, &mut c, DT_NOPREFIX | DT_WORDBREAK | DT_END_ELLIPSIS);
        }
        let _ = DeleteObject(branco.into());
        let _ = DeleteObject(vermelho.into());
        SelectObject(dc, letra);
    }
}

unsafe extern "system" fn procedimento(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_ERASEBKGND => return LRESULT(1),
            WM_PAINT => {
                let mut p = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut p);
                let mut r = RECT::default();
                let _ = GetClientRect(h, &mut r);
                // Desenha fora da tela e copia de uma vez, para não piscar.
                let mem = CreateCompatibleDC(Some(dc));
                let bmp = CreateCompatibleBitmap(dc, r.right, r.bottom);
                let antes = SelectObject(mem, bmp.into());
                {
                    let g = ITENS.lock().unwrap_or_else(|e| e.into_inner());
                    pintar(mem, r, (g.0, g.1), &g.2);
                }
                let _ = BitBlt(dc, 0, 0, r.right, r.bottom, Some(mem), 0, 0, SRCCOPY);
                SelectObject(mem, antes);
                let _ = DeleteObject(bmp.into());
                let _ = DeleteDC(mem);
                let _ = EndPaint(h, &p);
                return LRESULT(0);
            }
            _ => {}
        }
        DefWindowProcW(h, m, a, b)
    }
}

/// Destruída com a thread que a criou, a mesma da voz.
#[derive(Default)]
pub struct Cobertura(Option<HWND>);

impl Cobertura {
    pub fn mostrar(&mut self, itens: Vec<(String, Ret)>) {
        if crate::travado() {
            return;
        }
        unsafe {
            let (x, y) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN));
            let (l, a) = (GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN));
            {
                let mut g = ITENS.lock().unwrap_or_else(|e| e.into_inner());
                if self.0.is_some() && g.2 == itens {
                    return;
                }
                *g = (x, y, itens);
            }
            if self.0.is_none() {
                self.0 = criar();
                if let Some(h) = self.0 {
                    let _ = SetWindowPos(h, Some(HWND_TOPMOST), x, y, l, a, SWP_NOACTIVATE | SWP_SHOWWINDOW);
                }
            }
            if let Some(h) = self.0 {
                let _ = InvalidateRect(Some(h), None, false);
            }
        }
    }

    pub fn tirar(&mut self) {
        if let Some(h) = self.0.take() {
            let _ = unsafe { DestroyWindow(h) };
        }
    }
}

impl Drop for Cobertura {
    fn drop(&mut self) {
        self.tirar();
    }
}

fn criar() -> Option<HWND> {
    unsafe {
        let i = GetModuleHandleW(None).ok()?;
        let c = WNDCLASSW { lpfnWndProc: Some(procedimento), hInstance: i.into(), lpszClassName: CLASSE, ..Default::default() };
        RegisterClassW(&c);
        let ex = WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let h = CreateWindowExW(ex, CLASSE, w!("Modo de desenvolvedor do Narrador"), WS_POPUP, 0, 0, 10, 10, None, None, Some(i.into()), None).ok()?;
        let _ = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA);
        Some(h)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Pinta em uma imagem na memória, sem janela.
    #[test]
    fn pinta_so_o_que_foi_contado() {
        unsafe {
            let dc = CreateCompatibleDC(None);
            let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: 200, biHeight: -100, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
            let mut bits = std::ptr::null_mut();
            let bmp = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0).unwrap();
            let antes = SelectObject(dc, bmp.into());
            // Monitor à esquerda: a origem é negativa.
            pintar(dc, RECT { left: 0, top: 0, right: 200, bottom: 100 }, (-500, 0), &[("Salvar".into(), (-490, 10, 80, 30)), (String::new(), (-400, 50, 60, 30))]);
            let _ = GdiFlush();
            let px = std::slice::from_raw_parts(bits as *const u32, 200 * 100);
            let em = |x: usize, y: usize| px[y * 200 + x] & 0xFF_FFFF;
            assert_eq!((em(10, 10), em(0, 0), em(100, 50)), (0xFF_FFFF, 0, 0xFF_5050));
            assert!((14..60).any(|x| (12..38).any(|y| em(x, y) == 0xFF_FFFF)), "o nome aparece");
            SelectObject(dc, antes);
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(dc);
        }
    }

    #[test]
    fn em_teste_nao_cobre_a_tela() {
        let mut c = Cobertura::default();
        c.mostrar(vec![("x".into(), (0, 0, 9, 9))]);
        assert!(c.0.is_none());
    }
}
