//! Atalhos globais, desligados até a pessoa ligar: Win+G e Win+Alt+(PrtSc, R, M, G).
//! O Win+G é do Windows, então só um gancho de teclado de baixo nível consegue atendê-lo. O
//! gancho roda aqui, numa linha própria: nada é posto dentro do jogo. Só olha para essas teclas,
//! todo o resto passa direto e nada é guardado. Mesmo desenho do app Captura.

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
    Barra,
    Foto,
    Gravar,
    Microfone,
    Guardar,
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
    pub alt: bool,
    /// Ctrl ou Shift.
    pub outros: bool,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Ligados {
    pub barra: bool,
    pub captura: bool,
}

#[derive(Default)]
pub struct Maquina {
    segurando: Option<u32>,
}

pub fn interessa(vk: u32) -> bool {
    [VK_G, VK_R, VK_M, VK_SNAPSHOT].iter().any(|v| v.0 as u32 == vk)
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
        if !m.win || m.outros {
            return Acao::Passa;
        }
        let p = match (VIRTUAL_KEY(vk as u16), m.alt) {
            (VK_G, false) if l.barra => Pedido::Barra,
            (VK_G, true) if l.captura => Pedido::Guardar,
            (VK_R, true) if l.captura => Pedido::Gravar,
            (VK_M, true) if l.captura => Pedido::Microfone,
            (VK_SNAPSHOT, true) if l.captura => Pedido::Foto,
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
static BARRA: AtomicBool = AtomicBool::new(false);
static CAPTURA: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn gancho(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if n == HC_ACTION as i32 {
            let k = &*(l.0 as *const KBDLLHOOKSTRUCT);
            if interessa(k.vkCode) {
                let ap = |v: VIRTUAL_KEY| GetAsyncKeyState(v.0 as i32) < 0;
                let m = Mods { win: ap(VK_LWIN) || ap(VK_RWIN), alt: ap(VK_MENU), outros: ap(VK_CONTROL) || ap(VK_SHIFT) };
                let desce = matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
                let li = Ligados { barra: BARRA.load(Ordering::Relaxed), captura: CAPTURA.load(Ordering::Relaxed) };
                match MAQUINA.with_borrow_mut(|q| q.tecla(k.vkCode, desce, m, li)) {
                    Acao::Passa => {}
                    Acao::Engole => return LRESULT(1),
                    Acao::Abre(p) => {
                        disfarcar_win();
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

/// Uma tecla sem função entre o apertar e o soltar: sem ela o Windows acha que o Win (ou o Alt)
/// foi apertado sozinho e abre um menu.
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
    BARRA.store(l.barra, Ordering::Relaxed);
    CAPTURA.store(l.captura, Ordering::Relaxed);
    if !l.barra && !l.captura {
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
    rx.recv().unwrap_or_else(|_| Err("o Windows não respondeu".into()))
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
const VALOR_RUN: &str = "AppsLimpos Game Bar";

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
    const G: u32 = 0x47;
    const R: u32 = 0x52;
    const M: u32 = 0x4D;
    const PRT: u32 = 0x2C;
    const NADA: Mods = Mods { win: false, alt: false, outros: false };
    const W: Mods = Mods { win: true, alt: false, outros: false };
    const WA: Mods = Mods { win: true, alt: true, outros: false };
    const TUDO: Ligados = Ligados { barra: true, captura: true };

    #[test]
    fn cada_atalho_pede_a_sua_coisa() {
        for (vk, m, p) in [(G, W, Pedido::Barra), (G, WA, Pedido::Guardar), (R, WA, Pedido::Gravar), (M, WA, Pedido::Microfone), (PRT, WA, Pedido::Foto)] {
            let mut q = Maquina::default();
            assert_eq!(q.tecla(vk, true, m, TUDO), Acao::Abre(p));
            assert_eq!(q.tecla(vk, true, m, TUDO), Acao::Engole, "segurar não repete");
            assert_eq!(q.tecla(vk, false, NADA, TUDO), Acao::Engole);
            assert_eq!(q.tecla(vk, true, NADA, TUDO), Acao::Passa, "sozinha é uma tecla comum");
        }
    }

    #[test]
    fn o_resto_e_do_windows() {
        let mut q = Maquina::default();
        assert_eq!(q.tecla(R, true, W, TUDO), Acao::Passa, "Win+R");
        assert_eq!(q.tecla(M, true, W, TUDO), Acao::Passa, "Win+M");
        assert_eq!(q.tecla(PRT, true, W, TUDO), Acao::Passa, "Win+PrtSc");
        assert_eq!(q.tecla(PRT, true, Mods { alt: true, ..NADA }, TUDO), Acao::Passa, "Alt+PrtSc");
        assert_eq!(q.tecla(G, true, Mods { outros: true, ..W }, TUDO), Acao::Passa, "Ctrl+Win+G");
        assert!(!interessa(0x41));
    }

    #[test]
    fn cada_grupo_liga_sozinho() {
        let mut q = Maquina::default();
        assert_eq!(q.tecla(G, true, W, Ligados { barra: false, captura: true }), Acao::Passa);
        assert_eq!(q.tecla(R, true, WA, Ligados { barra: true, captura: false }), Acao::Passa);
        assert_eq!(q.tecla(G, true, W, Ligados::default()), Acao::Passa);
    }

    #[test]
    fn teclado_que_so_manda_a_subida_do_prtsc() {
        assert_eq!(Maquina::default().tecla(PRT, false, WA, TUDO), Acao::Abre(Pedido::Foto));
    }

    #[test]
    fn em_teste_nada_e_instalado() {
        assert!(ajustar(TUDO, |_| {}).is_ok());
        assert_eq!(FIO.load(Ordering::SeqCst), 0);
        assert!(definir_autoinicio(true).is_ok());
        assert!(ajustar(Ligados::default(), |_| {}).is_ok());
    }
}
