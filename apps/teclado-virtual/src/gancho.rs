//! Tecla física que dispara a varredura. O gancho só existe com esse modo ligado, só engole a
//! tecla escolhida e ignora as teclas mandadas por programas (inclusive as deste teclado).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::*;

static TECLA: AtomicU32 = AtomicU32::new(0);
static FIO: AtomicU32 = AtomicU32::new(0);
static APERTADA: AtomicBool = AtomicBool::new(false);
static AVISAR: OnceLock<fn()> = OnceLock::new();

unsafe extern "system" fn gancho(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if n == HC_ACTION as i32 {
            let k = &*(l.0 as *const KBDLLHOOKSTRUCT);
            let nossa = k.vkCode == TECLA.load(SeqCst) && !k.flags.contains(LLKHF_INJECTED);
            if nossa {
                let desce = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
                // Segurar não dispara de novo.
                if desce && !APERTADA.swap(true, SeqCst) {
                    if let Some(f) = AVISAR.get() {
                        f();
                    }
                } else if !desce {
                    APERTADA.store(false, SeqCst);
                }
                return LRESULT(1);
            }
        }
        CallNextHookEx(None, n, w, l)
    }
}

/// Liga (ou só troca a tecla, se já estiver ligado).
pub fn ligar(vk: u32, avisar: fn()) -> Result<(), String> {
    TECLA.store(vk, SeqCst);
    if cfg!(test) || fluent::em_teste() || FIO.load(SeqCst) != 0 {
        return Ok(());
    }
    let _ = AVISAR.set(avisar);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || unsafe {
        let h = GetModuleHandleW(None).ok().map(|m| m.into());
        match SetWindowsHookExW(WH_KEYBOARD_LL, Some(gancho), h, 0) {
            Ok(g) => {
                FIO.store(GetCurrentThreadId(), SeqCst);
                let _ = tx.send(Ok(()));
                let mut m = MSG::default();
                while GetMessageW(&mut m, None, 0, 0).0 > 0 {}
                let _ = UnhookWindowsHookEx(g);
            }
            Err(e) => {
                let _ = tx.send(Err(e.message()));
            }
        }
    });
    rx.recv().unwrap_or_else(|_| Err("o gancho não respondeu".into()))
}

pub fn desligar() {
    let id = FIO.swap(0, SeqCst);
    APERTADA.store(false, SeqCst);
    if id != 0 {
        unsafe {
            let _ = PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}
