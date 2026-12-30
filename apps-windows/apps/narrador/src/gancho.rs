//! Escuta o teclado para os comandos. ÚNICO ponto com gancho e com a tecla "neutra" que evita
//! abrir o menu Iniciar. Em teste nunca é ligado.

use crate::comandos::Cmd;
use crate::motor::{Msg, enviar};
use crate::teclas::{self, Decisao, Mapa, Mods};
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub static LIGADO: AtomicBool = AtomicBool::new(false);
pub static VARREDURA: AtomicBool = AtomicBool::new(false);
pub static APRENDER: AtomicBool = AtomicBool::new(false);
/// A próxima tecla vai direto para o programa.
pub static PASSAR: AtomicBool = AtomicBool::new(false);
/// Opções em bits: 0-1 tecla, 2 travada, 3 função, 4 navegação, 5 modificadores, 6 layout antigo.
static OPCOES: AtomicU32 = AtomicU32::new(0);

pub fn opcoes(c: &crate::config::Config) {
    let b = |v: bool, n: u32| (v as u32) << n;
    OPCOES.store(c.tecla as u32 | b(c.travada, 2) | b(c.eco_funcao, 3) | b(c.eco_navegacao, 4) | b(c.eco_modificadores, 5) | b(c.layout == 1, 6), SeqCst);
}

thread_local! {
    static SEGURA: Cell<u32> = const { Cell::new(0) };
    static SOLTOU: Cell<u32> = const { Cell::new(0) };
    static MORTA: Cell<char> = const { Cell::new('\0') };
    /// Teclas engolidas ao descer: o programa também não pode ver a subida.
    static ENGOLIDAS: RefCell<[bool; 256]> = const { RefCell::new([false; 256]) };
    /// Layout padrão e antigo.
    static MAPA: RefCell<Option<[Mapa; 2]>> = const { RefCell::new(None) };
}

fn baixa(k: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(k.0 as i32) < 0 }
}

/// Com Win apertada e a outra tecla engolida, soltar Win abriria o Iniciar. 0xE8 não faz nada.
fn neutra() {
    if crate::travado() {
        return;
    }
    let t = |f| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0xE8), dwFlags: f, ..Default::default() } } };
    unsafe {
        SendInput(&[t(KEYBD_EVENT_FLAGS(0)), t(KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32);
    }
}

pub fn modificador(k: u32) -> bool {
    matches!(k, 0x10..=0x12 | 0x14 | 0x5B | 0x5C | 0xA0..=0xA5)
}

fn narrador(vk: u32, tecla: u32) -> bool {
    match tecla {
        1 => vk == 0x14,
        2 => vk == 0x2D,
        _ => vk == 0x14 || vk == 0x2D,
    }
}

/// Acento apertado antes da letra: "´" e "a" viram "á".
pub fn compor(morta: char, c: char) -> char {
    const T: [(char, &str, &str); 5] =
        [('´', "aeiouycAEIOUYC", "áéíóúýçÁÉÍÓÚÝÇ"), ('`', "aeiouAEIOU", "àèìòùÀÈÌÒÙ"), ('^', "aeiouAEIOU", "âêîôûÂÊÎÔÛ"), ('~', "aonAON", "ãõñÃÕÑ"), ('¨', "aeiouAEIOU", "äëïöüÄËÏÖÜ")];
    T.iter().find(|x| x.0 == morta || morta == '\'' && x.0 == '´').and_then(|x| x.1.chars().position(|y| y == c).and_then(|i| x.2.chars().nth(i))).unwrap_or(c)
}

/// O caractere que a tecla escreve, sem mexer no estado dos acentos do Windows.
fn letra(k: &KBDLLHOOKSTRUCT) -> Option<char> {
    unsafe {
        let mut e = [0u8; 256];
        for v in [VK_SHIFT, VK_CONTROL, VK_MENU] {
            e[v.0 as usize] = if baixa(v) { 0x80 } else { 0 };
        }
        e[VK_CAPITAL.0 as usize] = (GetKeyState(VK_CAPITAL.0 as i32) & 1) as u8;
        e[VK_NUMLOCK.0 as usize] = (GetKeyState(VK_NUMLOCK.0 as i32) & 1) as u8;
        let t = GetWindowThreadProcessId(GetForegroundWindow(), None);
        let mut b = [0u16; 8];
        let n = ToUnicodeEx(k.vkCode, k.scanCode, &e, &mut b, 4, Some(GetKeyboardLayout(t)));
        let c = char::from_u32(b[0] as u32)?;
        if n < 0 {
            MORTA.set(c);
            return None;
        }
        (n > 0).then(|| compor(MORTA.replace('\0'), c))
    }
}

unsafe extern "system" fn teclado(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if n != HC_ACTION as i32 {
            return CallNextHookEx(None, n, w, l);
        }
        let k = &*(l.0 as *const KBDLLHOOKSTRUCT);
        if tratar(k, matches!(w.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN)) {
            return LRESULT(1);
        }
        CallNextHookEx(None, n, w, l)
    }
}

/// `true` quando o programa não deve ver a tecla.
fn tratar(k: &KBDLLHOOKSTRUCT, desce: bool) -> bool {
    let (vk, o) = (k.vkCode, OPCOES.load(SeqCst));
    if vk == 0xE8 {
        return false;
    }
    let i = (vk & 255) as usize;
    if !desce && !narrador(vk, o & 3) {
        return ENGOLIDAS.with_borrow_mut(|e| std::mem::replace(&mut e[i], false));
    }
    let engolir = || {
        ENGOLIDAS.with_borrow_mut(|e| e[i] = true);
        true
    };
    let ligado = LIGADO.load(SeqCst);
    if desce && vk == 0x0D && baixa(VK_CONTROL) && (baixa(VK_LWIN) || baixa(VK_RWIN)) {
        neutra();
        let _ = slint::invoke_from_event_loop(|| crate::ligar(None));
        return engolir();
    }
    if !ligado {
        return false;
    }
    // Tecla Narrador: engolida, mas dois toques rápidos passam (Caps Lock e Insert continuam úteis).
    if narrador(vk, o & 3) && !k.flags.contains(LLKHF_INJECTED) {
        if desce {
            if SEGURA.get() == vk {
                return true;
            }
            if k.time.wrapping_sub(SOLTOU.get()) < 400 {
                SOLTOU.set(0);
                return false;
            }
            SEGURA.set(vk);
            return true;
        }
        if SEGURA.get() == vk {
            SEGURA.set(0);
            SOLTOU.set(k.time);
            return true;
        }
        return false;
    }
    if !desce {
        return false;
    }
    let m = Mods { narr: SEGURA.get() != 0, ctrl: baixa(VK_CONTROL), alt: baixa(VK_MENU), shift: baixa(VK_SHIFT) };
    // Tecla Narrador usada em combinação: o próximo toque nela não conta como duplo.
    SOLTOU.set(0);
    if modificador(vk) {
        if matches!(vk, 0x11 | 0xA2 | 0xA3) && !m.narr {
            enviar(Msg::Cmd(Cmd::Parar));
        }
        if o & 32 != 0 && !m.narr && let Some(t) = teclas::nome(vk) {
            enviar(Msg::Tecla(t));
        }
        return false;
    }
    if PASSAR.swap(false, SeqCst) || baixa(VK_LWIN) || baixa(VK_RWIN) {
        return false;
    }
    let d = MAPA.with_borrow(|x| x.as_ref().map_or(Decisao::Passa, |x| x[(o >> 6 & 1) as usize].decidir(m, vk, o & 4 != 0, VARREDURA.load(SeqCst))));
    if APRENDER.load(SeqCst) {
        let sair = matches!(d, Decisao::Faz(Cmd::Aprender | Cmd::Sair));
        enviar(if sair { Msg::Cmd(Cmd::Aprender) } else { Msg::Aprender(descrever(m, vk), if let Decisao::Faz(c) = d { Some(c) } else { None }) });
        return engolir();
    }
    match d {
        Decisao::Faz(c) => {
            enviar(Msg::Cmd(c));
            engolir()
        }
        Decisao::Engole => engolir(),
        Decisao::Passa => {
            eco(k, m, o);
            false
        }
    }
}

fn eco(k: &KBDLLHOOKSTRUCT, m: Mods, o: u32) {
    let vk = k.vkCode;
    if let Some(c) = teclas::cursor(m, vk) {
        if o & 16 != 0 && let Some(t) = teclas::nome(vk) {
            enviar(Msg::Tecla(t));
        }
        return enviar(Msg::Cursor(c));
    }
    let funcao = matches!(vk, 0x70..=0x87 | 0x1B | 0x09 | 0x0D | 0x2E);
    if funcao && o & 8 != 0 && let Some(t) = teclas::nome(vk) {
        return enviar(Msg::Tecla(t));
    }
    // Ctrl ou Alt sozinhos são atalhos; os dois juntos são AltGr, que escreve.
    if m.ctrl == m.alt && let Some(c) = letra(k) {
        enviar(Msg::Digitou(c));
    }
}

fn descrever(m: Mods, vk: u32) -> String {
    let mut v = Vec::new();
    for (x, t) in [(m.narr, "Narrador"), (m.ctrl, "Control"), (m.alt, "Alt"), (m.shift, "Shift")] {
        if x {
            v.push(t.to_string());
        }
    }
    let nome = teclas::nome(vk).unwrap_or_else(|| {
        let c = unsafe { MapVirtualKeyW(vk, MAPVK_VK_TO_CHAR) } & 0x7FFF;
        char::from_u32(c).filter(|c| *c > ' ').map_or("tecla sem nome".into(), |c| crate::fala::letra(c, 0))
    });
    v.push(nome);
    v.join(" ")
}

/// Onde o sinal fica no teclado em uso, sem Shift.
fn no_teclado(c: char) -> Option<u32> {
    let mut b = [0u16; 2];
    let r = unsafe { VkKeyScanW(c.encode_utf16(&mut b)[0]) };
    (r != -1 && r >> 8 == 0).then_some((r & 255) as u32).or(match c {
        // Em teclados onde o sinal pede Shift, vale a posição do teclado americano.
        '=' => Some(0xBB),
        '-' => Some(0xBD),
        '[' => Some(0xDB),
        ']' => Some(0xDD),
        '/' => Some(0xBF),
        '\\' => Some(0xDC),
        '\'' => Some(0xDE),
        '~' => Some(0xC0),
        ',' => Some(0xBC),
        '.' => Some(0xBE),
        _ => None,
    })
}

/// Liga o gancho em uma thread só dele, para que nada atrase o teclado da pessoa.
pub fn comecar() {
    if crate::travado() {
        return;
    }
    std::thread::spawn(|| unsafe {
        MAPA.set(Some([Mapa::novo(false, no_teclado), Mapa::novo(true, no_teclado)]));
        let h = GetModuleHandleW(None).ok().map(|m| m.into());
        let g = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(teclado), h, 0) {
            Ok(g) => g,
            Err(e) => return crate::falhou(format!("Os comandos do teclado não funcionam: {}", e.message())),
        };
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            DispatchMessageW(&m);
        }
        let _ = UnhookWindowsHookEx(g);
    });
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acentos() {
        assert_eq!((compor('´', 'a'), compor('~', 'O'), compor('^', 'x'), compor('\0', 'e')), ('á', 'Õ', 'x', 'e'));
    }

    #[test]
    fn tecla_narrador() {
        assert!(narrador(0x14, 0) && narrador(0x2D, 0) && !narrador(0x2D, 1) && !narrador(0x14, 2));
        assert_eq!(descrever(Mods { narr: true, ctrl: true, ..Default::default() }, 0x26), "Narrador Control seta acima");
    }
}
