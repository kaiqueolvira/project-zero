//! O que cada tecla faz: decisão pura, sem gancho nenhum.

use crate::comandos::{Cmd, VARREDURA, VARREDURA_SETAS, layout};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Mods {
    pub narr: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decisao {
    /// Segue para o programa.
    Passa,
    /// Some, sem fazer nada.
    Engole,
    Faz(Cmd),
}

pub struct Mapa {
    fixo: HashMap<(Mods, u32), Cmd>,
    varredura: HashMap<(Mods, u32), Cmd>,
}

fn nome_vk(n: &str, letra: &impl Fn(char) -> Option<u32>) -> Option<u32> {
    Some(match n {
        "Esc" => 0x1B,
        "Enter" => 0x0D,
        "Space" => 0x20,
        "Tab" => 0x09,
        "Back" => 0x08,
        "PgUp" => 0x21,
        "PgDn" => 0x22,
        "End" => 0x23,
        "Home" => 0x24,
        "Left" => 0x25,
        "Up" => 0x26,
        "Right" => 0x27,
        "Down" => 0x28,
        "Add" => 0x6B,
        "Sub" => 0x6D,
        "Num" => 0x90,
        "Ins" => 0x2D,
        _ if n.len() > 1 && n.starts_with('F') => 0x6F + n[1..].parse::<u32>().ok()?,
        _ => {
            let c = n.chars().next().filter(|_| n.chars().count() == 1)?;
            if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() as u32 } else { letra(c)? }
        }
    })
}

/// "Narr+Ctrl+=" → modificadores e tecla. `letra` acha o sinal no teclado em uso.
pub fn separar(t: &str, letra: &impl Fn(char) -> Option<u32>) -> Option<(Mods, u32)> {
    let i = t.rfind('+').filter(|i| *i > 0);
    let (inicio, ultima) = i.map_or(("", t), |i| (&t[..i], &t[i + 1..]));
    let mut m = Mods::default();
    for k in inicio.split('+').filter(|k| !k.is_empty()) {
        match k {
            "Narr" => m.narr = true,
            "Ctrl" => m.ctrl = true,
            "Alt" => m.alt = true,
            "Shift" => m.shift = true,
            _ => return None,
        }
    }
    Some((m, nome_vk(ultima, letra)?))
}

impl Mapa {
    pub fn novo(antigo: bool, letra: impl Fn(char) -> Option<u32>) -> Mapa {
        let mut fixo = HashMap::new();
        for l in layout(antigo).iter().filter(|l| l.0 != Cmd::Parar) {
            for t in l.1.split(' ') {
                if let Some(k) = separar(t, &letra) {
                    fixo.entry(k).or_insert(l.0);
                }
            }
        }
        let mut varredura = HashMap::new();
        for (t, alvo, _) in VARREDURA {
            if let Some((m, vk)) = separar(t, &letra) {
                varredura.insert((m, vk), Cmd::Ir(alvo, 1));
                varredura.insert((Mods { shift: true, ..m }, vk), Cmd::Ir(alvo, -1));
            }
        }
        for (t, c, _) in VARREDURA_SETAS {
            if let Some(k) = separar(t, &letra) {
                varredura.insert(k, c);
            }
        }
        Mapa { fixo, varredura }
    }

    pub fn decidir(&self, m: Mods, vk: u32, travada: bool, varredura: bool) -> Decisao {
        let com = Mods { narr: m.narr || travada, ..m };
        if let Some(c) = self.fixo.get(&(com, vk)) {
            return Decisao::Faz(*c);
        }
        // Tecla travada não pode impedir a pessoa de usar o resto do teclado com Ctrl ou Alt.
        if m.narr {
            return Decisao::Engole;
        }
        if let Some(c) = self.fixo.get(&(m, vk)) {
            return Decisao::Faz(*c);
        }
        if varredura && let Some(c) = self.varredura.get(&(m, vk)) {
            return Decisao::Faz(*c);
        }
        Decisao::Passa
    }
}

/// Teclas de texto: o que dizer depois que o programa mover o cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cursor {
    Letra,
    Palavra,
    Linha,
}

pub fn cursor(m: Mods, vk: u32) -> Option<Cursor> {
    if m.alt || m.narr {
        return None;
    }
    match (vk, m.ctrl) {
        (0x25 | 0x27, false) | (0x23 | 0x24, false) => Some(Cursor::Letra),
        (0x25 | 0x27, true) => Some(Cursor::Palavra),
        (0x26 | 0x28 | 0x21 | 0x22, _) | (0x23 | 0x24, true) => Some(Cursor::Linha),
        _ => None,
    }
}

pub fn nome(vk: u32) -> Option<String> {
    Some(
        match vk {
            0x08 => "backspace",
            0x09 => "tab",
            0x0D => "enter",
            0x14 => "caps lock",
            0x1B => "escape",
            0x20 => "espaço",
            0x21 => "página acima",
            0x22 => "página abaixo",
            0x23 => "end",
            0x24 => "home",
            0x25 => "seta esquerda",
            0x26 => "seta acima",
            0x27 => "seta direita",
            0x28 => "seta abaixo",
            0x2C => "print screen",
            0x2D => "insert",
            0x2E => "delete",
            0x5B | 0x5C => "windows",
            0x5D => "aplicativos",
            0x90 => "num lock",
            0x10 | 0xA0 | 0xA1 => "shift",
            0x11 | 0xA2 | 0xA3 => "control",
            0x12 | 0xA4 | 0xA5 => "alt",
            0x70..=0x87 => return Some(format!("F{}", vk - 0x6F)),
            0x30..=0x39 | 0x41..=0x5A => return char::from_u32(vk).map(|c| c.to_lowercase().collect()),
            0x60..=0x69 => return Some(format!("{} do teclado numérico", vk - 0x60)),
            _ => return None,
        }
        .into(),
    )
}

#[cfg(test)]
pub mod testes {
    use super::*;
    use crate::comandos::{Alvo, Unidade};

    /// Teclado ABNT2.
    pub fn abnt(c: char) -> Option<u32> {
        Some(match c {
            '=' => 0xBB,
            '-' => 0xBD,
            '[' => 0xDD,
            ']' => 0xDC,
            '/' => 0xC1,
            '\\' => 0xE2,
            '\'' => 0xC0,
            '~' => 0xDE,
            ',' => 0xBC,
            '.' => 0xBE,
            _ => return None,
        })
    }

    const N: Mods = Mods { narr: true, ctrl: false, alt: false, shift: false };

    #[test]
    fn toda_tecla_da_lista_existe_e_nao_se_repete() {
        for antigo in [false, true] {
            let mut vistas = HashMap::new();
            for l in layout(antigo).iter().filter(|l| l.0 != Cmd::Parar) {
                assert!(!l.2.is_empty(), "{} sem nome", l.1);
                for t in l.1.split(' ') {
                    let k = separar(t, &abnt).unwrap_or_else(|| panic!("tecla {t}"));
                    assert_eq!(vistas.insert(k, t), None, "{t} repetida");
                }
            }
        }
    }

    #[test]
    fn layout_antigo_troca_as_teclas() {
        let (n, v) = (Mapa::novo(false, abnt), Mapa::novo(true, abnt));
        assert_eq!(n.decidir(N, b'U' as u32, false, false), Decisao::Faz(Cmd::Texto(Unidade::Linha, -1)));
        assert_eq!(v.decidir(N, b'U' as u32, false, false), Decisao::Faz(Cmd::Texto(Unidade::Pagina, 1)));
        assert_eq!(v.decidir(N, 0x72, false, false), Decisao::Faz(Cmd::Celula(0, 1)));
        assert_eq!(v.decidir(N, 0x90, false, false), Decisao::Faz(Cmd::Mouse));
    }

    #[test]
    fn comandos_e_passagem() {
        let m = Mapa::novo(false, abnt);
        assert_eq!(m.decidir(N, 0x27, false, false), Decisao::Faz(Cmd::Proximo));
        assert_eq!(m.decidir(N, b'K' as u32, false, false), Decisao::Faz(Cmd::Texto(Unidade::Palavra, 0)));
        assert_eq!(m.decidir(N, 0x5D, false, false), Decisao::Engole);
        assert_eq!(m.decidir(Mods::default(), b'K' as u32, false, false), Decisao::Passa);
        // Travada: a tecla sozinha vale como Narrador; Ctrl+C comum continua do programa.
        assert_eq!(m.decidir(Mods::default(), b'K' as u32, true, false), Decisao::Faz(Cmd::Texto(Unidade::Palavra, 0)));
        assert_eq!(m.decidir(Mods { ctrl: true, ..Default::default() }, b'V' as u32, true, false), Decisao::Passa);
    }

    #[test]
    fn varredura_so_quando_ligada() {
        let m = Mapa::novo(false, abnt);
        let s = Mods { shift: true, ..Default::default() };
        assert_eq!(m.decidir(s, b'H' as u32, false, true), Decisao::Faz(Cmd::Ir(Alvo::Titulo(0), -1)));
        assert_eq!(m.decidir(Mods::default(), b'2' as u32, false, true), Decisao::Faz(Cmd::Ir(Alvo::Titulo(2), 1)));
        assert_eq!(m.decidir(Mods::default(), b'H' as u32, false, false), Decisao::Passa);
        assert_eq!(m.decidir(Mods { ctrl: true, ..Default::default() }, b'C' as u32, false, true), Decisao::Passa);
    }

    #[test]
    fn cursor_e_nomes() {
        assert_eq!(cursor(Mods { ctrl: true, ..Default::default() }, 0x27), Some(Cursor::Palavra));
        assert_eq!(cursor(Mods::default(), 0x26), Some(Cursor::Linha));
        assert_eq!((nome(0x71).unwrap(), nome(0x41).unwrap()), ("F2".into(), "a".into()));
    }
}
