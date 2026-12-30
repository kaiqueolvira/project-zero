//! Onde fica cada tecla. As teclas de escrever guardam só o scancode (a posição física); o que
//! está escrito nelas vem do layout em uso, em `rotulos`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modif {
    Shift,
    Ctrl,
    Alt,
    AltGr,
    Win,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trava {
    Caps,
    Num,
    Scroll,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    Fn,
    Nav,
    Subir,
    Descer,
    Encaixar,
    Esmaecer,
    Numerico,
    Opcoes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Papel {
    /// Escreve um caractere do layout.
    Letra,
    /// Teclado numérico: dígito com Num Lock, navegação sem.
    Numerico(&'static str),
    /// Tecla com nome fixo.
    Fixa(&'static str),
    Mod(Modif),
    Trava(Trava),
    /// Ação do próprio teclado: não manda nada ao Windows.
    Acao(Acao),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tecla {
    /// Scancode set 1; teclas estendidas com 0xE0 na frente (0xE048). 0 nas ações.
    pub sc: u16,
    pub papel: Papel,
    pub x: f32,
    pub linha: u8,
    pub w: f32,
    pub h: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Formato {
    Ansi,
    Iso,
    Abnt2,
}

impl Formato {
    pub fn nome(self) -> &'static str {
        match self {
            Formato::Ansi => "ANSI",
            Formato::Iso => "ISO",
            Formato::Abnt2 => "ABNT2",
        }
    }
}

struct Monta(Vec<Tecla>, f32, u8);

impl Monta {
    fn linha(&mut self, l: u8, x: f32) -> &mut Self {
        self.1 = x;
        self.2 = l;
        self
    }
    fn alta(&mut self, sc: u16, w: f32, h: u8, papel: Papel) -> &mut Self {
        self.0.push(Tecla { sc, papel, x: self.1, linha: self.2, w, h });
        self.1 += w;
        self
    }
    fn t(&mut self, sc: u16, w: f32, papel: Papel) -> &mut Self {
        self.alta(sc, w, 1, papel)
    }
    fn fixa(&mut self, sc: u16, w: f32, nome: &'static str) -> &mut Self {
        self.t(sc, w, Papel::Fixa(nome))
    }
    fn letras(&mut self, de: u16, ate: u16) -> &mut Self {
        for sc in de..=ate {
            self.t(sc, 1.0, Papel::Letra);
        }
        self
    }
    fn acao(&mut self, a: Acao) -> &mut Self {
        self.t(0, 1.0, Papel::Acao(a))
    }
}

pub const LINHAS: u8 = 5;
/// Largura do bloco principal, em teclas.
const PRINCIPAL: f32 = 15.5;

/// Teclado completo. Devolve as teclas e a largura total (em teclas).
pub fn completo(f: Formato, numerico: bool, altgr: bool) -> (Vec<Tecla>, f32) {
    use Papel::{Fixa, Letra, Mod, Numerico};
    let mut m = Monta(Vec::with_capacity(110), 0.0, 0);
    let iso = f != Formato::Ansi;

    m.linha(0, 0.0).fixa(0x01, 1.0, "Esc").t(0x29, 1.0, Letra).letras(0x02, 0x0D).fixa(0x0E, 1.5, "Backspace");
    m.linha(1, 0.0);
    if iso {
        m.fixa(0x0F, 2.0, "Tab").letras(0x10, 0x1B).fixa(0xE053, 1.5, "Del");
        m.linha(2, 0.0).t(0x3A, 1.75, Papel::Trava(Trava::Caps)).letras(0x1E, 0x28).t(0x2B, 1.0, Letra).fixa(0x1C, 1.75, "Enter");
    } else {
        m.fixa(0x0F, 1.5, "Tab").letras(0x10, 0x1B).t(0x2B, 1.0, Letra).fixa(0xE053, 1.0, "Del");
        m.linha(2, 0.0).t(0x3A, 2.0, Papel::Trava(Trava::Caps)).letras(0x1E, 0x28).fixa(0x1C, 2.5, "Enter");
    }
    m.linha(3, 0.0).t(0x2A, if iso { 1.5 } else { 2.5 }, Mod(Modif::Shift));
    if iso {
        m.t(0x56, 1.0, Letra);
    }
    m.letras(0x2C, 0x35);
    if f == Formato::Abnt2 {
        m.t(0x73, 1.0, Letra);
    }
    m.fixa(0xE048, 1.0, "↑");
    let resto = PRINCIPAL - m.1;
    m.t(0x36, resto, Mod(Modif::Shift));

    let direita = if altgr { Modif::AltGr } else { Modif::Alt };
    m.linha(4, 0.0)
        .acao(Acao::Fn)
        .t(0x1D, 1.25, Mod(Modif::Ctrl))
        .t(0xE05B, 1.25, Mod(Modif::Win))
        .t(0x38, 1.25, Mod(Modif::Alt))
        .fixa(0x39, 4.5, "Espaço")
        .t(0xE038, 1.25, Mod(direita))
        .t(0xE01D, 1.0, Mod(Modif::Ctrl));
    // A seta para baixo fica sempre embaixo da seta para cima.
    if f == Formato::Abnt2 {
        m.fixa(0xE05D, 1.0, "Menu");
    }
    m.fixa(0xE04B, 1.0, "←").fixa(0xE050, 1.0, "↓").fixa(0xE04D, 1.0, "→");
    if f != Formato::Abnt2 {
        m.fixa(0xE05D, 1.0, "Menu");
    }

    let x = PRINCIPAL + 0.25;
    m.linha(0, x).fixa(0xE047, 1.0, "Home").fixa(0xE049, 1.0, "PgUp").acao(Acao::Nav);
    m.linha(1, x).fixa(0xE04F, 1.0, "End").fixa(0xE051, 1.0, "PgDn").acao(Acao::Subir);
    m.linha(2, x).fixa(0xE052, 1.0, "Ins").fixa(PAUSE, 1.0, "Pause").acao(Acao::Descer);
    m.linha(3, x).fixa(0xE037, 1.0, "PrtSc").t(0x46, 1.0, Papel::Trava(Trava::Scroll)).acao(Acao::Encaixar);
    m.linha(4, x).acao(Acao::Opcoes).acao(Acao::Numerico).acao(Acao::Esmaecer);
    let mut largura = x + 3.0;

    if numerico {
        let x = largura + 0.25;
        m.linha(0, x).t(0x45, 1.0, Papel::Trava(Trava::Num)).fixa(0xE035, 1.0, "/").fixa(0x37, 1.0, "*").fixa(0x4A, 1.0, "-");
        m.linha(1, x).t(0x47, 1.0, Numerico("Home")).t(0x48, 1.0, Numerico("↑")).t(0x49, 1.0, Numerico("PgUp")).alta(0x4E, 1.0, 2, Fixa("+"));
        m.linha(2, x).t(0x4B, 1.0, Numerico("←")).t(0x4C, 1.0, Numerico("")).t(0x4D, 1.0, Numerico("→"));
        m.linha(3, x).t(0x4F, 1.0, Numerico("End")).t(0x50, 1.0, Numerico("↓")).t(0x51, 1.0, Numerico("PgDn")).alta(0xE01C, 1.0, 2, Fixa("Enter"));
        m.linha(4, x).t(0x52, 2.0, Numerico("Ins")).t(0x53, 1.0, Numerico("Del"));
        largura = x + 4.0;
    }
    (m.0, largura)
}

/// Pause não tem scancode simples (é E1 1D 45): vai pela tecla virtual.
pub const PAUSE: u16 = 0xE11D;

/// O painel pequeno do botão Nav: só andar, apagar e confirmar.
pub fn navegacao() -> (Vec<Tecla>, f32) {
    let mut m = Monta(Vec::new(), 0.0, 0);
    m.linha(0, 0.0).fixa(0x01, 1.0, "Esc").fixa(0xE047, 1.0, "Home").fixa(0xE048, 1.0, "↑").fixa(0xE049, 1.0, "PgUp").fixa(0x0E, 1.0, "Backspace");
    m.acao(Acao::Subir).acao(Acao::Nav);
    m.linha(1, 0.0).fixa(0x0F, 1.0, "Tab").fixa(0xE04B, 1.0, "←").fixa(0x1C, 1.0, "Enter").fixa(0xE04D, 1.0, "→").fixa(0xE053, 1.0, "Del");
    m.acao(Acao::Descer).acao(Acao::Encaixar);
    m.linha(2, 0.0).t(0x2A, 1.0, Papel::Mod(Modif::Shift)).fixa(0xE04F, 1.0, "End").fixa(0xE050, 1.0, "↓").fixa(0xE051, 1.0, "PgDn").fixa(0x39, 1.0, "Espaço");
    m.fixa(0xE05D, 1.0, "Menu").acao(Acao::Esmaecer);
    (m.0, 7.0)
}

/// Espaço entre as duas metades do teclado dividido, em teclas.
const VAO: f32 = 5.0;

/// Teclado de toque: só o bloco principal, com teclas maiores. `dividido` separa as metades para
/// os polegares, com uma barra de espaço de cada lado.
pub fn toque(f: Formato, altgr: bool, dividido: bool) -> (Vec<Tecla>, f32) {
    let mut t: Vec<Tecla> = completo(f, false, altgr).0.into_iter().filter(|k| k.x < PRINCIPAL).collect();
    if !dividido {
        return (t, PRINCIPAL);
    }
    let meio = PRINCIPAL / 2.0;
    let mut outra = None;
    for k in &mut t {
        if k.sc == 0x39 {
            let (ini, fim) = (k.x, k.x + k.w);
            k.w = meio - ini;
            outra = Some(Tecla { x: meio + VAO, w: fim - meio, ..*k });
        } else if k.x + k.w / 2.0 >= meio {
            k.x += VAO;
        }
    }
    t.extend(outra);
    (t, PRINCIPAL + VAO)
}

/// Teclado de uma mão: estreito, 12 teclas de largura, sem as teclas de navegação.
pub fn uma_mao(f: Formato, altgr: bool) -> (Vec<Tecla>, f32) {
    use Papel::{Letra, Mod};
    let mut m = Monta(Vec::with_capacity(60), 0.0, 0);
    m.linha(0, 0.0).letras(0x02, 0x0B).fixa(0x0E, 2.0, "Backspace");
    m.linha(1, 0.0).letras(0x10, 0x1B);
    m.linha(2, 0.0).letras(0x1E, 0x28).t(0x2B, 1.0, Letra);
    m.linha(3, 0.0).t(0x2A, 1.0, Mod(Modif::Shift));
    if f == Formato::Iso {
        m.t(0x56, 1.0, Letra);
    }
    m.letras(0x2C, 0x35);
    match f {
        Formato::Abnt2 => m.t(0x73, 1.0, Letra),
        Formato::Ansi => m.fixa(0xE053, 1.0, "Del"),
        Formato::Iso => &mut m,
    };
    let direita = if altgr { Modif::AltGr } else { Modif::Alt };
    m.linha(4, 0.0).acao(Acao::Fn).t(0x1D, 1.5, Mod(Modif::Ctrl)).t(0xE038, 1.5, Mod(direita)).fixa(0x39, 4.0, "Espaço");
    m.fixa(0xE04B, 1.0, "←").fixa(0xE04D, 1.0, "→").fixa(0x1C, 2.0, "Enter");
    (m.0, 12.0)
}

/// Com Fn ligado, a fileira dos números vira F1 a F12: (scancode, nome).
pub fn com_fn(sc: u16) -> Option<(u16, &'static str)> {
    const F: [(u16, &str); 12] = [
        (0x3B, "F1"), (0x3C, "F2"), (0x3D, "F3"), (0x3E, "F4"), (0x3F, "F5"), (0x40, "F6"),
        (0x41, "F7"), (0x42, "F8"), (0x43, "F9"), (0x44, "F10"), (0x57, "F11"), (0x58, "F12"),
    ];
    (0x02..=0x0D).contains(&sc).then(|| F[(sc - 2) as usize])
}

/// Dígito do teclado numérico (o ponto depende do layout).
pub fn digito(sc: u16) -> Option<char> {
    Some(match sc {
        0x47 => '7',
        0x48 => '8',
        0x49 => '9',
        0x4B => '4',
        0x4C => '5',
        0x4D => '6',
        0x4F => '1',
        0x50 => '2',
        0x51 => '3',
        0x52 => '0',
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nada_se_sobrepoe_nem_sai() {
        let mut casos = vec![navegacao()];
        for f in [Formato::Ansi, Formato::Iso, Formato::Abnt2] {
            for n in [false, true] {
                casos.push(completo(f, n, true));
                casos.push(toque(f, n, false));
                casos.push(toque(f, n, true));
                casos.push(uma_mao(f, n));
            }
        }
        for (t, larg) in casos {
            for (i, a) in t.iter().enumerate() {
                assert!(a.x >= 0.0 && a.x + a.w <= larg + 0.001, "{a:?}");
                assert!(a.linha + a.h <= LINHAS);
                for b in &t[i + 1..] {
                    let na_linha = a.linha < b.linha + b.h && b.linha < a.linha + a.h;
                    assert!(!na_linha || a.x + a.w <= b.x + 0.001 || b.x + b.w <= a.x + 0.001, "{a:?} {b:?}");
                }
            }
        }
    }

    #[test]
    fn fileiras_fecham_na_mesma_largura_e_setas_alinham() {
        for f in [Formato::Ansi, Formato::Iso, Formato::Abnt2] {
            let (t, _) = completo(f, false, true);
            for l in 0..LINHAS {
                let fim = t.iter().filter(|k| k.linha == l && k.x < PRINCIPAL).map(|k| k.x + k.w).fold(0.0, f32::max);
                assert_eq!(fim, PRINCIPAL, "{f:?} linha {l}");
            }
            let x = |sc| t.iter().find(|k| k.sc == sc).unwrap().x;
            assert_eq!(x(0xE048), x(0xE050), "{f:?}");
        }
    }

    #[test]
    fn toque_dividido_e_uma_mao_tem_todas_as_letras() {
        for f in [Formato::Ansi, Formato::Iso, Formato::Abnt2] {
            for (t, larg) in [toque(f, true, false), toque(f, true, true), uma_mao(f, true)] {
                // As 26 letras, os 10 números, espaço, Enter, apagar e Shift.
                for sc in (0x02..=0x0B).chain(0x10..=0x19).chain(0x1E..=0x26).chain(0x2C..=0x32).chain([0x39, 0x1C, 0x0E, 0x2A]) {
                    assert!(t.iter().any(|k| k.sc == sc), "{f:?} {larg} {sc:x}");
                }
                for l in 0..LINHAS {
                    let fim = t.iter().filter(|k| k.linha == l).map(|k| k.x + k.w).fold(0.0, f32::max);
                    assert!((fim - larg).abs() < 0.001, "{f:?} {larg} linha {l}: {fim}");
                }
            }
            let (t, _) = toque(f, true, true);
            assert_eq!(t.iter().filter(|k| k.sc == 0x39).count(), 2);
            // O vão do meio fica livre em todas as linhas.
            assert!(!t.iter().any(|k| k.x < PRINCIPAL / 2.0 + 2.5 && k.x + k.w > PRINCIPAL / 2.0 + 2.5));
        }
    }

    #[test]
    fn sem_scancode_repetido() {
        let (t, _) = completo(Formato::Abnt2, true, true);
        let mut v: Vec<u16> = t.iter().map(|k| k.sc).filter(|s| *s != 0).collect();
        let n = v.len();
        v.sort();
        v.dedup();
        assert_eq!(v.len(), n);
        assert_eq!(com_fn(0x02), Some((0x3B, "F1")));
        assert_eq!(com_fn(0x0D), Some((0x58, "F12")));
        assert_eq!(com_fn(0x0E), None);
    }
}
