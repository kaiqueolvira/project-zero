//! Mandar teclas. [`mandar`] é o ÚNICO lugar do app que chama `SendInput`.

use crate::teclas::{Modif, PAUSE};
use std::cell::RefCell;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

/// Marca das teclas que saem daqui, para o gancho da varredura não reagir a elas.
pub const MARCA: usize = 0x4D41_4B54;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evento {
    Tecla { sc: u16, desce: bool },
    /// Texto pronto (previsão de palavras), sem depender do layout.
    Texto { u: u16, desce: bool },
}

pub fn toque(sc: u16) -> [Evento; 2] {
    [Evento::Tecla { sc, desce: true }, Evento::Tecla { sc, desce: false }]
}

pub fn texto(s: &str) -> Vec<Evento> {
    s.encode_utf16().flat_map(|u| [Evento::Texto { u, desce: true }, Evento::Texto { u, desce: false }]).collect()
}

pub fn sc_do_mod(m: Modif) -> u16 {
    match m {
        Modif::Shift => 0x2A,
        Modif::Ctrl => 0x1D,
        Modif::Alt => 0x38,
        Modif::AltGr => 0xE038,
        Modif::Win => 0xE05B,
    }
}

/// Modificadores que grudam: um clique segura, a próxima tecla (ou outro clique) solta.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Mods(Vec<Modif>);

impl Mods {
    pub fn tem(&self, m: Modif) -> bool {
        self.0.contains(&m)
    }
    #[cfg(test)]
    fn algum(&self) -> bool {
        !self.0.is_empty()
    }
    /// Ctrl, Alt ou Win apertados: a próxima tecla é atalho, não texto.
    pub fn atalho(&self) -> bool {
        [Modif::Ctrl, Modif::Alt, Modif::Win].iter().any(|m| self.tem(*m))
    }
    pub fn clicar(&mut self, m: Modif) -> Evento {
        let desce = !self.tem(m);
        if desce { self.0.push(m) } else { self.0.retain(|x| *x != m) }
        Evento::Tecla { sc: sc_do_mod(m), desce }
    }
    /// Solta na ordem contrária.
    pub fn soltar(&mut self) -> Vec<Evento> {
        self.0.drain(..).rev().map(|m| Evento::Tecla { sc: sc_do_mod(m), desce: false }).collect()
    }
}

fn input(e: &Evento) -> INPUT {
    let mut k = KEYBDINPUT { dwExtraInfo: MARCA, ..Default::default() };
    let desce = match *e {
        Evento::Texto { u, desce } => {
            k.wScan = u;
            k.dwFlags = KEYEVENTF_UNICODE;
            desce
        }
        Evento::Tecla { sc, desce } => {
            match sc {
                PAUSE => k.wVk = VK_PAUSE,
                // 0x45 é Num Lock e também o fim de Pause: pela tecla virtual não há dúvida.
                0x45 => {
                    k.wVk = VK_NUMLOCK;
                    k.wScan = 0x45;
                    k.dwFlags = KEYEVENTF_EXTENDEDKEY;
                }
                _ => {
                    k.wScan = sc & 0xFF;
                    k.dwFlags = KEYEVENTF_SCANCODE;
                    if sc >> 8 == 0xE0 {
                        k.dwFlags |= KEYEVENTF_EXTENDEDKEY;
                    }
                }
            }
            desce
        }
    };
    if !desce {
        k.dwFlags |= KEYEVENTF_KEYUP;
    }
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: k } }
}

thread_local! {
    /// Em teste as teclas ficam aqui, para mostrar na tela o que teria saído.
    static ENSAIO: RefCell<Vec<Evento>> = const { RefCell::new(Vec::new()) };
}

pub fn ensaio() -> Vec<Evento> {
    ENSAIO.with_borrow(|e| e.clone())
}

/// Manda ao Windows. `false` quando ele recusou (por exemplo, tela segura).
pub fn mandar(ev: &[Evento]) -> bool {
    if ev.is_empty() {
        return true;
    }
    if cfg!(test) || fluent::em_teste() {
        ENSAIO.with_borrow_mut(|e| e.extend_from_slice(ev));
        return true;
    }
    let v: Vec<INPUT> = ev.iter().map(input).collect();
    unsafe { SendInput(&v, size_of::<INPUT>() as i32) == v.len() as u32 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modificadores_grudam_e_soltam() {
        let mut m = Mods::default();
        assert_eq!(m.clicar(Modif::Ctrl), Evento::Tecla { sc: 0x1D, desce: true });
        m.clicar(Modif::Shift);
        assert!(m.atalho() && m.tem(Modif::Shift));
        assert_eq!(m.soltar(), [Evento::Tecla { sc: 0x2A, desce: false }, Evento::Tecla { sc: 0x1D, desce: false }]);
        assert!(!m.algum());
        m.clicar(Modif::Win);
        assert_eq!(m.clicar(Modif::Win), Evento::Tecla { sc: 0xE05B, desce: false });
        m.clicar(Modif::AltGr);
        assert!(!m.atalho());
    }

    #[test]
    fn scancodes_estendidos_e_especiais() {
        let k = |e| unsafe { input(&e).Anonymous.ki };
        let t = k(Evento::Tecla { sc: 0xE048, desce: true });
        assert_eq!((t.wScan, t.wVk.0), (0x48, 0));
        assert_eq!(t.dwFlags, KEYEVENTF_SCANCODE | KEYEVENTF_EXTENDEDKEY);
        assert_eq!(k(Evento::Tecla { sc: PAUSE, desce: false }).wVk, VK_PAUSE);
        assert_eq!(k(Evento::Tecla { sc: 0x45, desce: true }).wVk, VK_NUMLOCK);
        assert_eq!(texto("ç").len(), 2);
        assert_eq!(k(texto("ç")[1]).dwFlags, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP);
    }
}
