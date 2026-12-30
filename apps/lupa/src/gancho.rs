//! Escuta o teclado e o mouse para os atalhos globais. ÚNICO ponto com ganchos e com a tecla
//! "neutra" que evita abrir o menu Iniciar. Em teste nunca é ligado.

use crate::atalhos::{Acao, Contexto, Teclas, decidir};
use crate::config::{Modificador, Modo};
use std::cell::Cell;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

static CONTEXTO: Mutex<Contexto> =
    Mutex::new(Contexto { ligada: false, modo: Modo::TelaCheia, modificador: Modificador::CtrlAlt });
pub static LENDO: AtomicBool = AtomicBool::new(false);
/// Ctrl+Alt+R: o próximo clique termina de mudar o tamanho da lente.
pub static MEDINDO: AtomicBool = AtomicBool::new(false);

pub fn contexto(c: Contexto) {
    if let Ok(mut g) = CONTEXTO.lock() {
        *g = c;
    }
}

thread_local! {
    /// Caps Lock / Insert segurados como modificador da leitura.
    static SEGURO: Cell<bool> = const { Cell::new(false) };
    static SOLTOU: Cell<u32> = const { Cell::new(0) };
    static ENGOLIR_CLIQUE: Cell<bool> = const { Cell::new(false) };
}

fn baixa(k: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(k.0 as i32) < 0 }
}

fn agir(a: Acao) {
    let _ = slint::invoke_from_event_loop(move || crate::acao(a));
}

/// Com Win apertada e a outra tecla engolida, soltar Win abriria o Iniciar. Uma tecla sem função
/// no meio evita isso (0xE8 não é usada por nenhum teclado).
fn neutra() {
    if fluent::em_teste() {
        return;
    }
    let t = |f| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0xE8), dwFlags: f, ..Default::default() } },
    };
    unsafe {
        SendInput(&[t(KEYBD_EVENT_FLAGS(0)), t(KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32);
    }
}

fn modificador_puro(k: u32) -> bool {
    matches!(k, 0x10..=0x12 | 0x14 | 0x2D | 0x5B | 0x5C | 0xA0..=0xA5 | 0xE8)
}

unsafe extern "system" fn teclado(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if n != HC_ACTION as i32 {
            return CallNextHookEx(None, n, w, l);
        }
        let k = &*(l.0 as *const KBDLLHOOKSTRUCT);
        let c = CONTEXTO.lock().map(|c| *c).ok();
        let (Some(c), false) = (c, k.flags.contains(LLKHF_INJECTED) && k.vkCode == 0xE8) else {
            return CallNextHookEx(None, n, w, l);
        };
        let desce = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        // Caps Lock ou Insert como modificador: engole, mas dois toques rápidos passam.
        let especial = match c.modificador {
            Modificador::CapsLock => 0x14,
            Modificador::Insert => 0x2D,
            Modificador::CtrlAlt => 0,
        };
        if c.ligada && especial != 0 && k.vkCode == especial && !k.flags.contains(LLKHF_INJECTED) {
            if desce {
                if SEGURO.get() {
                    return LRESULT(1);
                }
                if k.time.wrapping_sub(SOLTOU.get()) < 500 {
                    SOLTOU.set(0);
                    return CallNextHookEx(None, n, w, l);
                }
                SEGURO.set(true);
                return LRESULT(1);
            }
            if SEGURO.replace(false) {
                SOLTOU.set(k.time);
                return LRESULT(1);
            }
            return CallNextHookEx(None, n, w, l);
        }
        if desce {
            let t = Teclas {
                ctrl: baixa(VK_CONTROL),
                alt: baixa(VK_MENU),
                shift: baixa(VK_SHIFT),
                win: baixa(VK_LWIN) || baixa(VK_RWIN),
                caps: SEGURO.get() && especial == 0x14,
                insert: SEGURO.get() && especial == 0x2D,
            };
            if let Some(a) = decidir(t, k.vkCode, c) {
                if t.win {
                    neutra();
                }
                agir(a);
                return LRESULT(1);
            }
            if LENDO.load(SeqCst) && !modificador_puro(k.vkCode) {
                agir(Acao::PararLeitura);
            }
        }
        CallNextHookEx(None, n, w, l)
    }
}

unsafe extern "system" fn mouse(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if n != HC_ACTION as i32 || w.0 as u32 == WM_MOUSEMOVE {
            return CallNextHookEx(None, n, w, l);
        }
        let m = &*(l.0 as *const MSLLHOOKSTRUCT);
        let Some(c) = CONTEXTO.lock().map(|c| *c).ok().filter(|c| c.ligada) else {
            return CallNextHookEx(None, n, w, l);
        };
        let ca = baixa(VK_CONTROL) && baixa(VK_MENU) && !baixa(VK_SHIFT);
        match w.0 as u32 {
            WM_MOUSEWHEEL if ca => {
                let d = (m.mouseData >> 16) as i16;
                agir(if d > 0 { Acao::Mais } else { Acao::Menos });
                return LRESULT(1);
            }
            WM_LBUTTONDOWN => {
                if MEDINDO.swap(false, SeqCst) {
                    ENGOLIR_CLIQUE.set(true);
                    agir(Acao::LenteMouse);
                    return LRESULT(1);
                }
                let ler = if c.modificador == Modificador::CtrlAlt { ca } else { SEGURO.get() };
                if ler {
                    ENGOLIR_CLIQUE.set(true);
                    agir(Acao::LerDe(m.pt.x, m.pt.y));
                    return LRESULT(1);
                }
            }
            WM_LBUTTONUP if ENGOLIR_CLIQUE.replace(false) => return LRESULT(1),
            _ => {}
        }
        CallNextHookEx(None, n, w, l)
    }
}

pub struct Ganchos(Vec<HHOOK>);

/// Liga os dois ganchos na thread atual, que precisa ter um laço de mensagens.
pub fn ligar() -> Result<Ganchos, String> {
    if fluent::em_teste() || cfg!(test) {
        return Ok(Ganchos(Vec::new()));
    }
    unsafe {
        let h = GetModuleHandleW(None).ok().map(|m| m.into());
        let a = SetWindowsHookExW(WH_KEYBOARD_LL, Some(teclado), h, 0).map_err(|e| format!("atalhos do teclado: {}", e.message()))?;
        let mut g = Ganchos(vec![a]);
        g.0.push(SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), h, 0).map_err(|e| format!("atalhos do mouse: {}", e.message()))?);
        Ok(g)
    }
}

impl Drop for Ganchos {
    fn drop(&mut self) {
        for h in &self.0 {
            unsafe {
                let _ = UnhookWindowsHookEx(*h);
            }
        }
    }
}
