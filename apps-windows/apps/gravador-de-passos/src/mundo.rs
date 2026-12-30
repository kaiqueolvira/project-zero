//! O Windows de verdade: que janela está no ponto, a foto da tela e as perguntas à
//! acessibilidade. Em teste, `mentira.rs` fica no lugar disto e nada aqui roda.

use crate::gesto::Medidas;
use crate::passo::{Dono, Resposta, Ret, uma_linha};
use crate::prefs::Area;
use crate::uia::{Atendente, classe};
use image::RgbaImage;
use std::sync::mpsc::Receiver;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, PWSTR};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Janela {
    /// É deste programa: o clique não conta.
    pub nossa: bool,
    pub titulo: String,
    pub programa: String,
    pub ret: Ret,
    /// A janela clicada, a dona dela e a da frente: é nelas que se procura campo de senha.
    pub conferir: Vec<isize>,
}

pub trait Mundo: Send {
    fn medidas(&self) -> Medidas;
    fn janela_em(&mut self, x: i32, y: i32) -> Option<Janela>;
    /// A janela de que a pessoa está falando ao comentar.
    fn janela_da_frente(&mut self) -> Option<Janela>;
    fn fotografa(&mut self, area: Area, ponto: (i32, i32), j: &Janela) -> Option<(RgbaImage, Ret)>;
    /// Nunca espera: a resposta chega (ou não) por aqui.
    fn pergunta(&mut self, ponto: Option<(i32, i32)>, j: &Janela) -> Receiver<Resposta>;
    fn abandona(&mut self) {}
    /// Tira o nome do dono e do PC, que também aparecem em nomes de itens.
    fn limpa(&self, s: &str) -> String {
        s.into()
    }
    /// Quanto esperar pela resposta.
    fn paciencia(&self) -> std::time::Duration {
        std::time::Duration::from_millis(3000)
    }
}

pub fn abre() -> Box<dyn Mundo> {
    if crate::protegido() { Box::new(crate::mentira::Teatro::novo()) } else { Box::new(Windows { atendente: Atendente::novo(), dono: Dono::deste_pc() }) }
}

struct Windows {
    atendente: Atendente,
    dono: Dono,
}

/// Janelas de navegador e de programas feitos com ele, pela classe.
pub fn navegador(classe: &str) -> bool {
    classe.starts_with("Chrome_WidgetWin") || classe == "MozillaWindowClass"
}

fn ret(r: RECT) -> Ret {
    Ret { x: r.left, y: r.top, w: r.right.saturating_sub(r.left), h: r.bottom.saturating_sub(r.top) }
}

fn retangulo(h: HWND) -> Ret {
    let mut r = RECT::default();
    unsafe {
        let n = size_of::<RECT>() as u32;
        if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut RECT as *mut _, n).is_err() {
            let _ = GetWindowRect(h, &mut r);
        }
    }
    ret(r)
}

fn processo(h: HWND) -> u32 {
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(h, Some(&mut pid));
    }
    pid
}

fn titulo(h: HWND) -> String {
    let mut b = [0u16; 300];
    let n = unsafe { GetWindowTextW(h, &mut b) }.clamp(0, 300) as usize;
    String::from_utf16_lossy(&b[..n])
}

/// Só o nome do arquivo do programa.
fn programa(pid: u32) -> String {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return String::new() };
        let mut b = [0u16; 1024];
        let mut n = b.len() as u32;
        let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok();
        let _ = CloseHandle(p);
        if ok { so_o_nome(&String::from_utf16_lossy(&b[..(n as usize).min(1024)])) } else { String::new() }
    }
}

pub fn so_o_nome(p: &str) -> String {
    p.rsplit(['\\', '/']).next().unwrap_or("").to_string()
}

impl Windows {
    fn descreve(&self, h: HWND) -> Janela {
        unsafe {
            let raiz = Some(GetAncestor(h, GA_ROOT)).filter(|r| !r.is_invalid()).unwrap_or(h);
            let dona = Some(GetAncestor(raiz, GA_ROOTOWNER)).filter(|r| !r.is_invalid()).unwrap_or(raiz);
            let frente = GetForegroundWindow();
            let (pid, eu) = (processo(raiz), std::process::id());
            let da_frente = !frente.is_invalid() && processo(frente) == pid;
            let c = classe(raiz);
            // Menus e listas que abrem não têm título: vale o da janela de que saíram.
            let solta = c == "#32768" || dona != raiz || GetWindowLongPtrW(raiz, GWL_STYLE) as u32 & WS_CAPTION.0 != WS_CAPTION.0;
            let mae = if dona != raiz { dona } else if da_frente { frente } else { raiz };
            let mut t = match c.as_str() {
                "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" => "Barra de tarefas".to_string(),
                "Progman" | "WorkerW" => "Área de trabalho".to_string(),
                _ => titulo(raiz),
            };
            if t.trim().is_empty() && solta {
                t = titulo(mae);
            }
            let mut r = retangulo(raiz);
            if solta && mae != raiz {
                r = r.une(&retangulo(mae));
            }
            let mut conferir = vec![];
            for j in [raiz, dona, frente] {
                // Um menu não tem campo de senha e some assim que é clicado.
                if !j.is_invalid() && processo(j) != eu && classe(j) != "#32768" && !conferir.contains(&(j.0 as isize)) {
                    conferir.push(j.0 as isize);
                }
            }
            Janela { nossa: pid == eu, titulo: uma_linha(&self.dono.tira(&t), 120), programa: programa(pid), ret: r, conferir }
        }
    }
}

fn tela_do_ponto(x: i32, y: i32) -> Ret {
    unsafe {
        let m = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(m, &mut i);
        ret(i.rcMonitor)
    }
}

fn telas_todas() -> Ret {
    unsafe {
        Ret {
            x: GetSystemMetrics(SM_XVIRTUALSCREEN),
            y: GetSystemMetrics(SM_YVIRTUALSCREEN),
            w: GetSystemMetrics(SM_CXVIRTUALSCREEN),
            h: GetSystemMetrics(SM_CYVIRTUALSCREEN),
        }
    }
}

/// Copia um pedaço da tela (BitBlt), em pontos de verdade. As janelas do próprio app não saem.
fn copia(r: Ret) -> Option<RgbaImage> {
    if crate::protegido() || r.w <= 0 || r.h <= 0 || r.w > 40_000 || r.h > 40_000 {
        return None;
    }
    unsafe {
        let tela = GetDC(None);
        if tela.is_invalid() {
            return None;
        }
        let mem = CreateCompatibleDC(Some(tela));
        let bmp = CreateCompatibleBitmap(tela, r.w, r.h);
        let velho = SelectObject(mem, bmp.into());
        let ok = BitBlt(mem, 0, 0, r.w, r.h, Some(tela), r.x, r.y, SRCCOPY | CAPTUREBLT).is_ok();
        SelectObject(mem, velho);
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: r.w,
                biHeight: -r.h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut b = vec![0u8; r.w as usize * r.h as usize * 4];
        let linhas = if ok { GetDIBits(mem, bmp, 0, r.h as u32, Some(b.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS) } else { 0 };
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
        ReleaseDC(None, tela);
        if linhas != r.h {
            return None;
        }
        for p in b.chunks_exact_mut(4) {
            p.swap(0, 2);
            p[3] = 255;
        }
        RgbaImage::from_raw(r.w as u32, r.h as u32, b)
    }
}

impl Mundo for Windows {
    fn medidas(&self) -> Medidas {
        unsafe {
            Medidas {
                duplo_ms: GetDoubleClickTime() as u64,
                duplo_x: GetSystemMetrics(SM_CXDOUBLECLK) / 2,
                duplo_y: GetSystemMetrics(SM_CYDOUBLECLK) / 2,
                arrasto: (GetSystemMetrics(SM_CXDRAG) * 2).max(8),
            }
        }
    }

    fn janela_em(&mut self, x: i32, y: i32) -> Option<Janela> {
        let h = unsafe { WindowFromPoint(POINT { x, y }) };
        (!h.is_invalid()).then(|| self.descreve(h))
    }

    fn janela_da_frente(&mut self) -> Option<Janela> {
        unsafe extern "system" fn acha(h: HWND, l: LPARAM) -> BOOL {
            unsafe {
                let mut oculta = 0u32;
                let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut oculta as *mut u32 as *mut _, 4);
                let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
                let r = retangulo(h);
                let serve = IsWindowVisible(h).as_bool()
                    && !IsIconic(h).as_bool()
                    && oculta == 0
                    && ex & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0 | WS_EX_TRANSPARENT.0) == 0
                    && r.w > 60
                    && r.h > 60
                    && processo(h) != std::process::id();
                if serve {
                    *(l.0 as *mut Option<isize>) = Some(h.0 as isize);
                }
                BOOL(!serve as i32)
            }
        }
        unsafe {
            let f = GetForegroundWindow();
            if !f.is_invalid() && processo(f) != std::process::id() {
                return Some(self.descreve(f));
            }
            // A da frente é nossa: vale a primeira de outro programa, logo atrás.
            let mut achou: Option<isize> = None;
            let _ = EnumWindows(Some(acha), LPARAM(&mut achou as *mut _ as isize));
            achou.map(|h| {
                let mut j = self.descreve(HWND(h as *mut _));
                j.conferir = vec![h];
                j
            })
        }
    }

    fn fotografa(&mut self, area: Area, (x, y): (i32, i32), j: &Janela) -> Option<(RgbaImage, Ret)> {
        let r = match area {
            Area::Tudo => telas_todas(),
            Area::Monitor => tela_do_ponto(x, y),
            Area::Janela => j.ret.cruza(&telas_todas())?,
        };
        copia(r).map(|i| (i, r))
    }

    fn pergunta(&mut self, ponto: Option<(i32, i32)>, j: &Janela) -> Receiver<Resposta> {
        self.atendente.pergunta(ponto, j.conferir.clone())
    }

    fn limpa(&self, s: &str) -> String {
        self.dono.tira(s)
    }

    fn abandona(&mut self) {
        self.atendente.abandona();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_o_nome_do_programa() {
        assert_eq!(so_o_nome(r"C:\Users\Fulana\AppData\x.exe"), "x.exe");
        assert_eq!((so_o_nome("a.exe").as_str(), so_o_nome("").as_str()), ("a.exe", ""));
    }

    #[test]
    fn em_teste_a_tela_nao_sai() {
        assert!(copia(Ret { x: 0, y: 0, w: 10, h: 10 }).is_none());
        assert!(navegador("Chrome_WidgetWin_1") && navegador("MozillaWindowClass") && !navegador("Notepad"));
    }
}
