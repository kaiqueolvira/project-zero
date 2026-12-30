//! O que cada combinação de teclas faz. Só decide; quem escuta o teclado é o `gancho`.

use crate::config::{Modificador, Modo};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acao {
    Mais,
    Menos,
    Desligar,
    Inverter,
    Vista(Modo),
    Ciclo,
    /// Mostra a tela inteira por uns segundos.
    Espiar,
    /// Alterna entre o zoom escolhido e 100%.
    Alternar,
    Mover(i32, i32),
    LenteTamanho(i32, i32),
    LenteMouse,
    Ajustes,
    LerPausar,
    LerAnterior,
    LerProxima,
    LerDe(i32, i32),
    PararLeitura,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Teclas {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    pub caps: bool,
    pub insert: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contexto {
    pub ligada: bool,
    pub modo: Modo,
    pub modificador: Modificador,
}

pub mod vk {
    pub const ENTER: u32 = 0x0D;
    pub const ESC: u32 = 0x1B;
    pub const ESPACO: u32 = 0x20;
    pub const ESQUERDA: u32 = 0x25;
    pub const CIMA: u32 = 0x26;
    pub const DIREITA: u32 = 0x27;
    pub const BAIXO: u32 = 0x28;
    pub const NUM_MAIS: u32 = 0x6B;
    pub const NUM_MENOS: u32 = 0x6D;
    pub const MAIS: u32 = 0xBB;
    pub const MENOS: u32 = 0xBD;
}

fn seta(k: u32) -> Option<(i32, i32)> {
    Some(match k {
        vk::ESQUERDA => (-1, 0),
        vk::DIREITA => (1, 0),
        vk::CIMA => (0, -1),
        vk::BAIXO => (0, 1),
        _ => return None,
    })
}

/// A combinação é nossa? `None` deixa a tecla seguir para o programa.
pub fn decidir(t: Teclas, k: u32, c: Contexto) -> Option<Acao> {
    // Win+... : os mesmos da Lupa do Windows.
    if t.win {
        return match k {
            vk::MAIS | vk::NUM_MAIS if !t.ctrl && !t.alt => Some(Acao::Mais),
            vk::MENOS | vk::NUM_MENOS if c.ligada && !t.ctrl && !t.alt => Some(Acao::Menos),
            vk::ESC if c.ligada && !t.ctrl && !t.alt && !t.shift => Some(Acao::Desligar),
            0x4D if t.ctrl && !t.alt => Some(Acao::Ajustes),
            _ => None,
        };
    }
    if !c.ligada {
        return None;
    }
    let ca = t.ctrl && t.alt && !t.shift;
    if ca {
        if let Some((x, y)) = seta(k) {
            return Some(Acao::Mover(x, y));
        }
        let a = match k {
            0x46 => Some(Acao::Vista(Modo::TelaCheia)),
            0x4C => Some(Acao::Vista(Modo::Lente)),
            0x44 => Some(Acao::Vista(Modo::Encaixada)),
            0x4D => Some(Acao::Ciclo),
            0x49 => Some(Acao::Inverter),
            0x52 if c.modo == Modo::Lente => Some(Acao::LenteMouse),
            vk::ESPACO => Some(Acao::Espiar),
            vk::MENOS | vk::NUM_MENOS => Some(Acao::Alternar),
            _ => None,
        };
        if a.is_some() {
            return a;
        }
    }
    if t.shift && t.alt && !t.ctrl && c.modo == Modo::Lente {
        return seta(k).map(|(x, y)| Acao::LenteTamanho(x, -y));
    }
    let leitura = match c.modificador {
        Modificador::CtrlAlt => ca,
        Modificador::CapsLock => t.caps,
        Modificador::Insert => t.insert,
    };
    if leitura {
        return match k {
            vk::ENTER => Some(Acao::LerPausar),
            0x48 => Some(Acao::LerAnterior),
            0x4B => Some(Acao::LerProxima),
            _ => None,
        };
    }
    None
}

/// Lista mostrada na página Atalhos.
pub fn lista(m: Modificador) -> Vec<(String, &'static str)> {
    let l = m.nome();
    let mut v: Vec<(String, &'static str)> = [
        ("Win +", "Ligar a Lupa e ampliar"),
        ("Win −", "Reduzir"),
        ("Win Esc", "Desligar a Lupa"),
        ("Win Ctrl M", "Abrir estes ajustes"),
        ("Ctrl Alt roda do mouse", "Ampliar e reduzir"),
        ("Ctrl Alt −", "Alternar entre o zoom escolhido e 100%"),
        ("Ctrl Alt F", "Tela cheia"),
        ("Ctrl Alt L", "Lente"),
        ("Ctrl Alt D", "Encaixada"),
        ("Ctrl Alt M", "Passar pelas três vistas"),
        ("Ctrl Alt I", "Inverter as cores"),
        ("Ctrl Alt Espaço", "Mostrar a tela inteira por uns segundos"),
        ("Ctrl Alt setas", "Mover a vista"),
        ("Ctrl Alt R", "Mudar o tamanho da lente com o mouse"),
        ("Shift Alt setas", "Mudar o tamanho da lente"),
    ]
    .map(|(a, b)| (a.to_string(), b))
    .to_vec();
    v.push((format!("{l} Enter"), "Ler, pausar e continuar"));
    v.push((format!("{l} clique"), "Ler a partir do ponto clicado"));
    v.push((format!("{l} H"), "Ler a frase anterior"));
    v.push((format!("{l} K"), "Ler a próxima frase"));
    v.push(("Qualquer tecla".into(), "Parar a leitura"));
    v
}

#[cfg(test)]
mod testes {
    use super::*;

    const LIGADA: Contexto = Contexto { ligada: true, modo: Modo::TelaCheia, modificador: Modificador::CtrlAlt };
    const CA: Teclas = Teclas { ctrl: true, alt: true, shift: false, win: false, caps: false, insert: false };
    const WIN: Teclas = Teclas { ctrl: false, alt: false, shift: false, win: true, caps: false, insert: false };

    #[test]
    fn desligada_so_ouve_win_mais_e_ajustes() {
        let d = Contexto { ligada: false, ..LIGADA };
        assert_eq!(decidir(WIN, vk::MAIS, d), Some(Acao::Mais));
        assert_eq!(decidir(WIN, vk::MENOS, d), None);
        assert_eq!(decidir(WIN, vk::ESC, d), None);
        assert_eq!(decidir(CA, 0x46, d), None);
        assert_eq!(decidir(Teclas { ctrl: true, ..WIN }, 0x4D, d), Some(Acao::Ajustes));
    }

    #[test]
    fn win_m_continua_do_windows() {
        assert_eq!(decidir(WIN, 0x4D, LIGADA), None);
        assert_eq!(decidir(WIN, 0x44, LIGADA), None);
    }

    #[test]
    fn vistas_e_leitura() {
        assert_eq!(decidir(CA, 0x4C, LIGADA), Some(Acao::Vista(Modo::Lente)));
        assert_eq!(decidir(CA, vk::ENTER, LIGADA), Some(Acao::LerPausar));
        assert_eq!(decidir(CA, 0x48, LIGADA), Some(Acao::LerAnterior));
        assert_eq!(decidir(CA, vk::BAIXO, LIGADA), Some(Acao::Mover(0, 1)));
        // Ctrl+Alt+Shift é de outros programas.
        assert_eq!(decidir(Teclas { shift: true, ..CA }, 0x46, LIGADA), None);
        assert_eq!(decidir(Teclas::default(), 0x46, LIGADA), None);
    }

    #[test]
    fn modificador_trocado() {
        let c = Contexto { modificador: Modificador::CapsLock, ..LIGADA };
        assert_eq!(decidir(CA, vk::ENTER, c), None);
        assert_eq!(decidir(Teclas { caps: true, ..Default::default() }, vk::ENTER, c), Some(Acao::LerPausar));
    }

    #[test]
    fn tamanho_da_lente_so_na_lente() {
        let sa = Teclas { shift: true, alt: true, ..Default::default() };
        assert_eq!(decidir(sa, vk::CIMA, LIGADA), None);
        let l = Contexto { modo: Modo::Lente, ..LIGADA };
        assert_eq!(decidir(sa, vk::CIMA, l), Some(Acao::LenteTamanho(0, 1)));
        assert_eq!(decidir(CA, 0x52, l), Some(Acao::LenteMouse));
        assert_eq!(decidir(CA, 0x52, LIGADA), None);
    }
}
