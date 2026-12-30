//! Botão de um controle de jogo (XInput) como disparo da varredura. Só existe leitura, e só com
//! a varredura ligada e um botão escolhido.

use windows::Win32::UI::Input::XboxController::{XINPUT_STATE, XInputGetState};

/// (nome, bits do botão). A posição é o que fica guardado nas opções.
pub const BOTOES: [(&str, u32); 10] = [
    ("Nenhum", 0),
    ("Qualquer botão", 0xF3F3FF),
    ("A", 0x1000),
    ("B", 0x2000),
    ("X", 0x4000),
    ("Y", 0x8000),
    ("LB", 0x0100),
    ("RB", 0x0200),
    ("Start", 0x0010),
    ("Gatilhos LT e RT", 0x30000),
];
const LT: u32 = 0x10000;
const RT: u32 = 0x20000;
/// Passo do gatilho a partir do qual conta como apertado (folga recomendada pela Microsoft: 30).
const FOLGA: u8 = 60;
/// De quantas em quantas leituras procuro controles novos: perguntar por um que não está lá é lento.
const PROCURA: u32 = 60;

fn bits(botoes: u16, lt: u8, rt: u8) -> u32 {
    botoes as u32 | if lt > FOLGA { LT } else { 0 } | if rt > FOLGA { RT } else { 0 }
}

#[derive(Default)]
pub struct Controle {
    antes: [Option<u32>; 4],
    vez: u32,
}

impl Controle {
    /// Compara com a leitura anterior: `true` quando um botão da máscara acabou de descer.
    /// Um controle recém-ligado só conta a partir da segunda leitura.
    fn mudou(&mut self, n: usize, agora: Option<u32>, mascara: u32) -> bool {
        let antes = std::mem::replace(&mut self.antes[n], agora);
        matches!((antes, agora), (Some(a), Some(b)) if b & !a & mascara != 0)
    }

    /// Lê os quatro controles possíveis. Em teste nada é lido.
    pub fn disparou(&mut self, botao: usize) -> bool {
        let mascara = BOTOES.get(botao).map_or(0, |b| b.1);
        if mascara == 0 || cfg!(test) || fluent::em_teste() {
            return false;
        }
        let procura = self.vez.is_multiple_of(PROCURA);
        self.vez = self.vez.wrapping_add(1);
        let mut sim = false;
        for n in 0..4 {
            if self.antes[n].is_none() && !procura {
                continue;
            }
            let mut e = XINPUT_STATE::default();
            let ok = unsafe { XInputGetState(n as u32, &mut e) } == 0;
            let g = e.Gamepad;
            sim |= self.mudou(n, ok.then(|| bits(g.wButtons.0, g.bLeftTrigger, g.bRightTrigger)), mascara);
        }
        sim
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_na_descida_do_botao_escolhido() {
        let mut c = Controle::default();
        let a = BOTOES[2].1;
        assert!(!c.mudou(0, Some(a), a)); // já estava apertado quando foi ligado
        assert!(!c.mudou(0, Some(0), a));
        assert!(!c.mudou(0, Some(BOTOES[3].1), a)); // outro botão
        assert!(c.mudou(0, Some(a | BOTOES[3].1), a));
        assert!(!c.mudou(0, Some(a), a)); // segurar não repete
        assert!(!c.mudou(0, None, a)); // desligou
        assert!(!c.mudou(0, Some(a), a));
        assert!(!c.disparou(2)); // em teste nenhum controle é lido
    }

    #[test]
    fn gatilhos_e_qualquer_botao() {
        assert_eq!(bits(0, 10, 200), RT);
        for b in &BOTOES[2..] {
            assert_eq!(b.1 & !BOTOES[1].1, 0, "{}", b.0);
        }
    }
}
