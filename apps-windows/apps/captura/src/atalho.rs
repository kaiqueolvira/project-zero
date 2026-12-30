//! Atalhos globais: Win+Shift+S (foto), Win+Shift+R (gravação) e, se a pessoa quiser, PrtSc.
//! O Win+Shift+S é do Windows, então só um gancho de teclado de baixo nível consegue
//! atendê-lo. Mesmo desenho do app Executar: linha de execução própria, só olha para essas
//! teclas, todo o resto passa direto e nada é guardado. Desligado até a pessoa ligar.

use std::cell::RefCell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::HSTRING;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Pedido {
    Foto,
    Video,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Acao {
    Passa,
    Engole,
    Abre(Pedido),
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Mods {
    pub win: bool,
    pub shift: bool,
    /// Ctrl ou Alt.
    pub outros: bool,
}

/// Quais atalhos estão ligados.
#[derive(Debug, Default, Clone, Copy)]
pub struct Ligados {
    pub win_shift: bool,
    pub prtsc: bool,
}

/// Decide o que fazer com cada tecla. Win+R, Alt+PrtSc, Win+PrtSc etc. continuam do Windows.
#[derive(Default)]
pub struct Maquina {
    segurando: Option<u32>,
}

pub fn interessa(vk: u32) -> bool {
    [VK_S.0, VK_R.0, VK_SNAPSHOT.0].iter().any(|v| *v as u32 == vk)
}

impl Maquina {
    pub fn tecla(&mut self, vk: u32, desce: bool, m: Mods, l: Ligados) -> Acao {
        if self.segurando == Some(vk) {
            // Repetição da tecla segurada, ou a subida dela (mesmo que o Win já tenha soltado).
            if !desce {
                self.segurando = None;
            }
            return Acao::Engole;
        }
        let win_shift = l.win_shift && m.win && m.shift && !m.outros;
        let p = match VIRTUAL_KEY(vk as u16) {
            VK_S if win_shift => Pedido::Foto,
            VK_R if win_shift => Pedido::Video,
            VK_SNAPSHOT if l.prtsc && !m.win && !m.shift && !m.outros => Pedido::Foto,
            _ => return Acao::Passa,
        };
        if desce {
            self.segurando = Some(vk);
            Acao::Abre(p)
        } else if vk == VK_SNAPSHOT.0 as u32 {
            // Alguns teclados só mandam a subida do PrtSc.
            Acao::Abre(p)
        } else {
            Acao::Passa
        }
    }
}

thread_local! {
    static MAQUINA: RefCell<Maquina> = RefCell::default();
}
static FIO: AtomicU32 = AtomicU32::new(0);
static PEDIR: OnceLock<fn(Pedido)> = OnceLock::new();
static WIN_SHIFT: AtomicBool = AtomicBool::new(false);
static PRTSC: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn gancho(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if n == HC_ACTION as i32 {
            let k = &*(l.0 as *const KBDLLHOOKSTRUCT);
            if interessa(k.vkCode) {
                let ap = |v: VIRTUAL_KEY| GetAsyncKeyState(v.0 as i32) < 0;
                let m = Mods { win: ap(VK_LWIN) || ap(VK_RWIN), shift: ap(VK_SHIFT), outros: ap(VK_CONTROL) || ap(VK_MENU) };
                let desce = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
                let li = Ligados { win_shift: WIN_SHIFT.load(Ordering::Relaxed), prtsc: PRTSC.load(Ordering::Relaxed) };
                match MAQUINA.with_borrow_mut(|q| q.tecla(k.vkCode, desce, m, li)) {
                    Acao::Passa => {}
                    Acao::Engole => return LRESULT(1),
                    Acao::Abre(p) => {
                        if m.win {
                            disfarcar_win();
                        }
                        if let Some(f) = PEDIR.get() {
                            f(p);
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
    if crate::sistema::em_teste() {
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

/// Liga, muda ou desliga os atalhos. `pedir` roda na linha do gancho: tem de só avisar e voltar.
pub fn ajustar(l: Ligados, pedir: fn(Pedido)) -> Result<(), String> {
    WIN_SHIFT.store(l.win_shift, Ordering::Relaxed);
    PRTSC.store(l.prtsc, Ordering::Relaxed);
    if !l.win_shift && !l.prtsc {
        desligar();
        return Ok(());
    }
    if crate::sistema::em_teste() || FIO.load(Ordering::SeqCst) != 0 {
        return Ok(());
    }
    let _ = PEDIR.set(pedir);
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
    let id = FIO.swap(0, Ordering::SeqCst);
    if id != 0 {
        unsafe {
            let _ = PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALOR_RUN: &str = "AppsLimpos Captura";

/// Liga ou desliga a abertura (sem janela) ao entrar no Windows. Só a pedido da pessoa.
pub fn definir_autoinicio(ligar: bool) -> Result<(), String> {
    if crate::sistema::em_teste() {
        return Ok(());
    }
    let (chave, valor) = (HSTRING::from(RUN), HSTRING::from(VALOR_RUN));
    unsafe {
        if ligar {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let linha: Vec<u16> = format!("\"{}\" --residente", exe.display()).encode_utf16().chain([0]).collect();
            RegSetKeyValueW(HKEY_CURRENT_USER, &chave, &valor, REG_SZ.0, Some(linha.as_ptr() as *const _), (linha.len() * 2) as u32)
                .ok()
                .map_err(|e| e.message())
        } else {
            let e = RegDeleteKeyValueW(HKEY_CURRENT_USER, &chave, &valor);
            // Já não existir é o que se queria.
            if e == windows::Win32::Foundation::ERROR_FILE_NOT_FOUND { Ok(()) } else { e.ok().map_err(|e| e.message()) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const S: u32 = 0x53;
    const R: u32 = 0x52;
    const PRT: u32 = 0x2C;
    const WS: Mods = Mods { win: true, shift: true, outros: false };
    const NADA: Mods = Mods { win: false, shift: false, outros: false };
    const TUDO: Ligados = Ligados { win_shift: true, prtsc: true };

    #[test]
    fn foto_e_video() {
        let mut q = Maquina::default();
        assert_eq!(q.tecla(S, true, WS, TUDO), Acao::Abre(Pedido::Foto));
        assert_eq!(q.tecla(S, true, WS, TUDO), Acao::Engole, "segurar não abre duas vezes");
        assert_eq!(q.tecla(S, false, NADA, TUDO), Acao::Engole);
        assert_eq!(q.tecla(S, true, NADA, TUDO), Acao::Passa, "digitar s continua normal");
        assert_eq!(q.tecla(R, true, WS, TUDO), Acao::Abre(Pedido::Video));
        assert_eq!(q.tecla(R, false, WS, TUDO), Acao::Engole);
    }

    #[test]
    fn o_resto_e_do_windows() {
        let mut q = Maquina::default();
        assert_eq!(q.tecla(R, true, Mods { win: true, ..NADA }, TUDO), Acao::Passa, "Win+R");
        assert_eq!(q.tecla(S, true, Mods { win: true, ..NADA }, TUDO), Acao::Passa, "Win+S");
        assert_eq!(q.tecla(S, true, Mods { outros: true, ..WS }, TUDO), Acao::Passa);
        assert_eq!(q.tecla(PRT, true, Mods { win: true, ..NADA }, TUDO), Acao::Passa, "Win+PrtSc");
        assert_eq!(q.tecla(PRT, true, Mods { outros: true, ..NADA }, TUDO), Acao::Passa, "Alt+PrtSc");
        assert!(!interessa(0x41));
    }

    #[test]
    fn prtsc_e_opcional() {
        let mut q = Maquina::default();
        let so_win = Ligados { win_shift: true, prtsc: false };
        assert_eq!(q.tecla(PRT, true, NADA, so_win), Acao::Passa);
        assert_eq!(q.tecla(PRT, true, NADA, TUDO), Acao::Abre(Pedido::Foto));
        assert_eq!(q.tecla(PRT, false, NADA, TUDO), Acao::Engole);
        assert_eq!(q.tecla(PRT, false, NADA, TUDO), Acao::Abre(Pedido::Foto), "teclado que só manda a subida");
        assert_eq!(q.tecla(S, true, WS, Ligados { win_shift: false, prtsc: true }), Acao::Passa);
    }

    #[test]
    fn em_teste_nada_e_instalado() {
        assert!(ajustar(TUDO, |_| {}).is_ok());
        assert_eq!(FIO.load(Ordering::SeqCst), 0);
        assert!(definir_autoinicio(true).is_ok());
        assert!(ajustar(Ligados::default(), |_| {}).is_ok());
    }
}
