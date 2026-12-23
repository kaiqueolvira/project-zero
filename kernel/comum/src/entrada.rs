//! Teclado (conjunto 1) e mouse PS/2 (spec D08).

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
}

#[derive(Default)]
pub struct Mouse {
    pacote: [u8; 3],
    n: usize,
}

impl Mouse {
    pub fn byte(&mut self, b: u8) -> Option<Movimento> {
        // O primeiro byte sempre tem o bit 3; sem ele, estamos fora de passo.
        if self.n == 0 && b & 8 == 0 {
            return None;
        }
        self.pacote[self.n] = b;
        self.n = (self.n + 1) % 3;
        if self.n != 0 {
            return None;
        }
        let [s, x, y] = self.pacote;
        // Estouro: o valor não presta, mas os botões sim.
        let eixo = |v: u8, sinal: u8, estouro: u8| match s & estouro {
            0 => i32::from(v) - if s & sinal != 0 { 256 } else { 0 },
            _ => 0,
        };
        Some(Movimento { x: eixo(x, 0x10, 0x40), y: -eixo(y, 0x20, 0x80), botoes: s & 7 })
    }
}

/// Posição do ponteiro, sempre dentro da tela.
#[derive(Default)]
pub struct Ponteiro {
    pub x: u32,
    pub y: u32,
    pub botoes: u8,
}

impl Ponteiro {
    pub fn mover(&mut self, m: Movimento, largura: u32, altura: u32) {
        let dentro = |v: u32, d: i32, max: u32| {
            v.saturating_add_signed(d).min(max.saturating_sub(1))
        };
        self.x = dentro(self.x, m.x, largura);
        self.y = dentro(self.y, m.y, altura);
        self.botoes = m.botoes;
    }
}
