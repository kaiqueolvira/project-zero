//! Teclado (conjunto 1), mouse PS/2 e tela de toque (spec D08).

/// Uma mudança de tecla.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tecla {
    /// Código da tecla no conjunto 1; 0x80 a mais nas estendidas.
    pub codigo: u8,
    pub solta: bool,
    pub letra: Option<u8>,
}

impl Tecla {
    /// Como vai para os programas: letra, código e 0x10000 quando solta.
    pub fn numero(self) -> u64 {
        u64::from(self.letra.unwrap_or(0))
            | u64::from(self.codigo) << 8
            | u64::from(self.solta) << 16
    }
}

#[derive(Default)]
pub struct Teclado {
    estendida: bool,
    /// Bytes a ignorar da tecla Pause, que manda uma sequência só dela.
    ignorar: u8,
    maiusculas: [bool; 2],
    trava: bool,
}

// Disposição americana, a partir do código 0. Zero = sem letra.
const NORMAL: &[u8; 58] = b"\0\x1b1234567890-=\x08\tqwertyuiop[]\n\0asdfghjkl;'`\0\\zxcvbnm,./\0*\0 ";
const COM_SHIFT: &[u8; 58] = b"\0\x1b!@#$%^&*()_+\x08\tQWERTYUIOP{}\n\0ASDFGHJKL:\"~\0|ZXCVBNM<>?\0*\0 ";

impl Teclado {
    /// A trava de maiúsculas está ligada.
    pub fn trava(&self) -> bool {
        self.trava
    }

    pub fn byte(&mut self, b: u8) -> Option<Tecla> {
        if self.ignorar > 0 {
            self.ignorar -= 1;
            return None;
        }
        match b {
            0xe0 => {
                self.estendida = true;
                return None;
            }
            0xe1 => {
                self.ignorar = 5;
                return None;
            }
            // Respostas e erros do teclado, não teclas.
            0x00 | 0xfa | 0xfe | 0xff => return None,
            _ => {}
        }
        let estendida = core::mem::take(&mut self.estendida);
        let (base, solta) = (b & 0x7f, b & 0x80 != 0);
        if estendida {
            // Shift falso que algumas teclas estendidas mandam junto.
            if base == 0x2a || base == 0x36 {
                return None;
            }
            let letra = match base {
                0x1c => Some(b'\n'),
                0x35 => Some(b'/'),
                _ => None,
            };
            return Some(Tecla { codigo: base | 0x80, solta, letra });
        }
        match base {
            0x2a => self.maiusculas[0] = !solta,
            0x36 => self.maiusculas[1] = !solta,
            0x3a if !solta => self.trava = !self.trava,
            _ => {}
        }
        let shift = self.maiusculas[0] || self.maiusculas[1];
        let i = usize::from(base);
        let simples = NORMAL.get(i).copied().unwrap_or(0);
        let usar_alta = shift != (self.trava && simples.is_ascii_lowercase());
        let l = if usar_alta { COM_SHIFT.get(i).copied().unwrap_or(0) } else { simples };
        Some(Tecla { codigo: base, solta, letra: (l != 0).then_some(l) })
    }
}

/// Movimento do mouse. `y` cresce para baixo, como na tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Movimento {
    pub x: i32,
    pub y: i32,
    pub botoes: u8,
    /// Passos da roda; positivo é para longe da pessoa.
    pub roda: i32,
}

#[derive(Default)]
pub struct Mouse {
    pacote: [u8; 4],
    n: usize,
    com_roda: bool,
}

impl Mouse {
    /// `com_roda`: o mouse aceitou mandar um quarto byte, com a roda.
    pub fn novo(com_roda: bool) -> Self {
        Mouse { com_roda, ..Mouse::default() }
    }

    pub fn byte(&mut self, b: u8) -> Option<Movimento> {
        // O primeiro byte sempre tem o bit 3; sem ele, estamos fora de passo.
        if self.n == 0 && b & 8 == 0 {
            return None;
        }
        self.pacote[self.n] = b;
        self.n = (self.n + 1) % if self.com_roda { 4 } else { 3 };
        if self.n != 0 {
            return None;
        }
        let [s, x, y, r] = self.pacote;
        // Estouro: o valor não presta, mas os botões sim.
        let eixo = |v: u8, sinal: u8, estouro: u8| match s & estouro {
            0 => i32::from(v) - if s & sinal != 0 { 256 } else { 0 },
            _ => 0,
        };
        Some(Movimento {
            x: eixo(x, 0x10, 0x40),
            y: -eixo(y, 0x20, 0x80),
            botoes: s & 7,
            roda: if self.com_roda { -i32::from(r as i8) } else { 0 },
        })
    }
}

/// Posição do ponteiro, sempre dentro da tela.
#[derive(Default)]
pub struct Ponteiro {
    pub x: u32,
    pub y: u32,
    pub botoes: u8,
    /// Soma dos passos da roda. Dá a volta no limite; o que importa é a diferença.
    pub roda: i16,
}

impl Ponteiro {
    /// Lugar de 0 a 65535 em cada eixo.
    pub fn por(&mut self, x: u32, y: u32, largura: u32, altura: u32) {
        let pixel = |v: u32, n: u32| ((u64::from(v) * u64::from(n.max(1))) >> 16).min(u64::from(n.max(1) - 1)) as u32;
        (self.x, self.y) = (pixel(x, largura), pixel(y, altura));
    }

    pub fn mover(&mut self, m: Movimento, largura: u32, altura: u32) {
        let dentro = |v: u32, d: i32, max: u32| {
            v.saturating_add_signed(d).min(max.saturating_sub(1))
        };
        self.x = dentro(self.x, m.x, largura);
        self.y = dentro(self.y, m.y, altura);
        self.botoes = m.botoes;
        self.roda = self.roda.wrapping_add(m.roda as i16);
    }
}

pub const DEDOS: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fase {
    Baixou,
    Moveu,
    Subiu,
}

/// Mudança de um dedo, com a posição em pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Toque {
    pub dedo: u8,
    pub fase: Fase,
    pub x: u32,
    pub y: u32,
}

impl Toque {
    /// Como vai para os programas: x, y, dedo e fase.
    pub fn numero(self) -> u64 {
        u64::from(self.x) | u64::from(self.y) << 16 | u64::from(self.dedo) << 32 | (self.fase as u64) << 40
    }
}

#[derive(Clone, Copy, Default)]
struct Dedo {
    /// Número que o aparelho deu a este contato, se há contato.
    contato: Option<u32>,
    /// O contato que os programas já conhecem.
    avisado: Option<u32>,
    x: i32,
    y: i32,
    moveu: bool,
}

/// Junta os avisos do aparelho (protocolo de vários toques com posições) em mudanças por dedo.
pub struct TelaDeToque {
    dedos: [Dedo; DEDOS],
    /// Posição de que falam os próximos avisos; as que não acompanhamos são ignoradas.
    atual: usize,
    /// Menor e maior valor de cada eixo.
    faixa: [(i32, i32); 2],
    tela: (u32, u32),
}

impl TelaDeToque {
    pub fn nova(faixa: [(i32, i32); 2], largura: u32, altura: u32) -> Self {
        TelaDeToque { dedos: [Dedo::default(); DEDOS], atual: 0, faixa, tela: (largura, altura) }
    }

    /// Recebe um aviso. As mudanças só saem quando o aparelho diz que o conjunto está completo.
    pub fn aviso(&mut self, tipo: u16, codigo: u16, valor: u32, mut sai: impl FnMut(Toque)) {
        match (tipo, codigo) {
            (0, 0) => self.concluir(&mut sai),
            (3, 0x2f) => self.atual = valor as usize,
            (3, _) => {
                let Some(d) = self.dedos.get_mut(self.atual) else { return };
                match codigo {
                    0x39 => d.contato = (valor != u32::MAX).then_some(valor),
                    0x35 => (d.x, d.moveu) = (valor as i32, true),
                    0x36 => (d.y, d.moveu) = (valor as i32, true),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn concluir(&mut self, sai: &mut impl FnMut(Toque)) {
        let (faixa, tela) = (self.faixa, self.tela);
        let pixel = |v: i32, (menor, maior): (i32, i32), n: u32| {
            let (v, menor, maior) = (i64::from(v), i64::from(menor), i64::from(maior));
            let total = (maior - menor + 1).max(1);
            ((v - menor) * i64::from(n) / total).clamp(0, i64::from(n.max(1)) - 1) as u32
        };
        for (i, d) in self.dedos.iter_mut().enumerate() {
            let mut diga = |fase| {
                let (x, y) = (pixel(d.x, faixa[0], tela.0), pixel(d.y, faixa[1], tela.1));
                sai(Toque { dedo: i as u8, fase, x, y });
            };
            match (d.avisado, d.contato) {
                (None, None) => {}
                (Some(a), Some(c)) if a == c => {
                    if d.moveu {
                        diga(Fase::Moveu);
                    }
                }
                (antes, agora) => {
                    // Contato novo no lugar de outro: o antigo subiu.
                    if antes.is_some() {
                        diga(Fase::Subiu);
                    }
                    if agora.is_some() {
                        diga(Fase::Baixou);
                    }
                }
            }
            (d.avisado, d.moveu) = (d.contato, false);
        }
    }
}
