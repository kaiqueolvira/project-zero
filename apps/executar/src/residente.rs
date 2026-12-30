//! Win+R: gancho de teclado de baixo nível numa linha de execução própria. Só olha para o R
//! com a tecla Windows apertada; todo o resto passa direto e nada é guardado.

use std::cell::RefCell;
use std::sync::atomic::{AtomicU32, Ordering};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Acao {
    Passa,
    Engole,
    Abre,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Mods {
    pub win: bool,
    pub outros: bool,
}

/// Decide o que fazer com cada tecla. Win+Shift+R, Ctrl+Win+R etc. continuam do Windows.
#[derive(Default)]
pub struct Maquina {
    segurando: bool,
}

impl Maquina {
    pub fn tecla(&mut self, vk: u32, desce: bool, m: Mods) -> Acao {
        if vk != VK_R.0 as u32 {
            return Acao::Passa;
        }
        match (desce, self.segurando) {
            (true, true) => Acao::Engole, // repetição do R segurado
            (true, false) if m.win && !m.outros => {
                self.segurando = true;
                Acao::Abre
            }
            (false, true) => {
                self.segurando = false;
                Acao::Engole
            }
            _ => Acao::Passa,
        }
    }
}

thread_local! {
    static MAQUINA: RefCell<Maquina> = RefCell::default();
}
static FIO: AtomicU32 = AtomicU32::new(0);
static ABRIR: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();

unsafe extern "system" fn gancho(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if n == HC_ACTION as i32 {
            let k = &*(l.0 as *const KBDLLHOOKSTRUCT);
            if k.vkCode == VK_R.0 as u32 {
                let ap = |v: VIRTUAL_KEY| GetAsyncKeyState(v.0 as i32) < 0;
                let m = Mods { win: ap(VK_LWIN) || ap(VK_RWIN), outros: ap(VK_CONTROL) || ap(VK_MENU) || ap(VK_SHIFT) };
                let desce = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
                match MAQUINA.with_borrow_mut(|q| q.tecla(k.vkCode, desce, m)) {
                    Acao::Passa => {}
                    Acao::Engole => return LRESULT(1),
                    Acao::Abre => {
                        disfarcar_win();
                        if let Some(f) = ABRIR.get() {
                            f();
                        }
                        return LRESULT(1);
                    }
                }
            }
        }
        CallNextHookEx(None, n, w, l)
    }
}

/// Uma tecla sem função entre o apertar e o soltar do Win: sem ela o Windows acha que o Win
/// foi apertado sozinho e abre o menu Iniciar.
fn disfarcar_win() {
    if fluent::em_teste() {
        return;
    }
    let t = |f: KEYBD_EVENT_FLAGS| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0xE8), dwFlags: f, ..Default::default() } },
    };
    unsafe {
        SendInput(&[t(KEYBD_EVENT_FLAGS(0)), t(KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32);
    }
}

/// Instala o gancho. `abrir` roda na linha do gancho: tem de só avisar a tela e voltar.
pub fn ligar(abrir: fn()) -> Result<(), String> {
    if fluent::em_teste() || FIO.load(Ordering::SeqCst) != 0 {
        return Ok(());
    }
    let _ = ABRIR.set(abrir);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || unsafe {
        let h = GetModuleHandleW(None).ok().map(|m| m.into());
        match SetWindowsHookExW(WH_KEYBOARD_LL, Some(gancho), h, 0) {
            Ok(g) => {
                FIO.store(GetCurrentThreadId(), Ordering::SeqCst);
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
    // Zera já: religar logo em seguida tem de instalar um gancho novo.
    let id = FIO.swap(0, Ordering::SeqCst);
    if id != 0 {
        unsafe {
            let _ = PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const R: u32 = 0x52;
    const WIN: Mods = Mods { win: true, outros: false };

    #[test]
    fn so_win_r() {
        let mut q = Maquina::default();
        assert_eq!(q.tecla(R, true, WIN), Acao::Abre);
        assert_eq!(q.tecla(R, true, WIN), Acao::Engole);
        // Soltou o Win antes do R: a subida do R também some.
        assert_eq!(q.tecla(R, false, Mods::default()), Acao::Engole);
        assert_eq!(q.tecla(R, true, Mods::default()), Acao::Passa);
        assert_eq!(q.tecla(R, false, Mods::default()), Acao::Passa);
    }

    #[test]
    fn o_resto_passa() {
        let mut q = Maquina::default();
        assert_eq!(q.tecla(R, true, Mods { win: true, outros: true }), Acao::Passa);
        for vk in [0x5B, 0x44, 0x45] {
            assert_eq!(q.tecla(vk, true, WIN), Acao::Passa);
        }
    }
}
