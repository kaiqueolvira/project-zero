//! Teclado (conjunto 1), mouse PS/2 e tela de toque (spec D08).

use alloc::collections::VecDeque;

/// Uma mudança de tecla.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tecla {
    /// Código da tecla no conjunto 1; 0x80 a mais nas estendidas.
    pub codigo: u8,
    pub solta: bool,
    /// Acento que veio antes e não se juntou a esta letra.
    pub acento: Option<char>,
    pub letra: Option<char>,
}

impl Tecla {
    /// Como vai para os programas: letra, se cabe em 8 bits, código, 0x10000 quando solta, acento
    /// solto a partir do bit 24 e a letra inteira a partir do 32.
    pub fn numero(self) -> u64 {
        let letra = self.letra.map_or(0, u32::from);
        u64::from(u8::try_from(letra).unwrap_or(0))
            | u64::from(self.codigo) << 8
            | u64::from(self.solta) << 16
            // Todos os acentos cabem em 8 bits.
            | u64::from(self.acento.map_or(0, u32::from) & 0xff) << 24
            | u64::from(letra) << 32
    }
}

/// O que está impresso nas teclas.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Disposicao {
    #[default]
    Americana,
    /// ABNT2.
    Brasileira,
}

#[derive(Default)]
pub struct Teclado {
    pub disposicao: Disposicao,
    /// AltGr, o Alt da direita, está apertado.
    altgr: bool,
    /// Acento à espera da letra.
    morto: Option<char>,
    estendida: bool,
    /// Bytes a ignorar da tecla Pause, que manda uma sequência só dela.
    ignorar: u8,
    maiusculas: [bool; 2],
    travas: Travas,
    /// Teclas de trava apertadas: a repetição delas não conta.
    presas: [bool; 3],
}

/// As três travas, que são também as luzes do teclado.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Travas {
    pub rolagem: bool,
    pub numerica: bool,
    pub maiusculas: bool,
}

impl Travas {
    /// Como vão ao teclado PS/2 e aos programas.
    pub fn bits(self) -> u8 {
        u8::from(self.rolagem) | u8::from(self.numerica) << 1 | u8::from(self.maiusculas) << 2
    }

    /// Como vão ao teclado USB.
    pub fn bits_usb(self) -> u8 {
        u8::from(self.numerica) | u8::from(self.maiusculas) << 1 | u8::from(self.rolagem) << 2
    }
}

/// Conversa que acende as luzes de um teclado PS/2: o comando, a confirmação, as luzes e outra
/// confirmação. Nada aqui espera: cada resposta diz o próximo byte a mandar.
#[derive(Default)]
pub struct Luzes {
    acesas: u8,
    passo: Passo,
    repetidas: u8,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Passo {
    #[default]
    Parado,
    Comando,
    Valor(u8),
}

impl Luzes {
    const COMANDO: u8 = 0xed;

    /// Pede as luzes `quer`. Devolve o byte a mandar, se a conversa pode começar agora.
    pub fn acertar(&mut self, quer: Travas) -> Option<u8> {
        if self.passo != Passo::Parado || quer.bits() == self.acesas {
            return None;
        }
        self.passo = Passo::Comando;
        self.repetidas = 0;
        Some(Self::COMANDO)
    }

    /// Trata um byte do teclado. Devolve o próximo byte a mandar.
    pub fn resposta(&mut self, b: u8, quer: Travas) -> Option<u8> {
        match (b, self.passo) {
            (_, Passo::Parado) => None,
            (0xfa, Passo::Comando) => {
                self.passo = Passo::Valor(quer.bits());
                Some(quer.bits())
            }
            (0xfa, Passo::Valor(v)) => {
                (self.acesas, self.passo) = (v, Passo::Parado);
                // As travas podem ter mudado no meio da conversa.
                self.acertar(quer)
            }
            // O teclado pede para repetir. Se insiste, não tem luzes.
            (0xfe, passo) => {
                self.repetidas += 1;
                if self.repetidas > 3 {
                    (self.acesas, self.passo) = (quer.bits(), Passo::Parado);
                    return None;
                }
                Some(if let Passo::Valor(v) = passo { v } else { Self::COMANDO })
            }
            _ => None,
        }
    }
}

// Disposição americana, a partir do código 0. Zero = sem letra.
const NORMAL: &[u8; 58] = b"\0\x1b1234567890-=\x08\tqwertyuiop[]\n\0asdfghjkl;'`\0\\zxcvbnm,./\0*\0 ";
const COM_SHIFT: &[u8; 58] = b"\0\x1b!@#$%^&*()_+\x08\tQWERTYUIOP{}\n\0ASDFGHJKL:\"~\0|ZXCVBNM<>?\0*\0 ";

/// Letra da tecla, e se é um acento que espera a próxima. Medido no Windows.
fn letra(d: Disposicao, codigo: u8, shift: bool, travas: Travas, altgr: bool) -> Option<(char, bool)> {
    let trava = travas.maiusculas;
    let brasileira = d == Disposicao::Brasileira;
    // Na americana, o Alt da direita é um Alt comum.
    if altgr && brasileira {
        // Shift com AltGr não dá letra.
        let c = match codigo {
            _ if shift => return None,
            0x02 => '¹',
            0x03 => '²',
            0x04 => '³',
            0x05 => '£',
            0x06 => '¢',
            0x07 => '¬',
            0x0d => '§',
            0x10 => '/',
            0x11 => '?',
            0x12 | 0x73 => '°',
            0x1b => 'ª',
            0x2b => 'º',
            0x2e => '₢',
            _ => return None,
        };
        return Some((c, false));
    }
    let par = |a, b| if shift { b } else { a };
    let c = match codigo {
        // Teclado numérico: com a trava, números; sem ela ou com Shift, setas e companhia.
        0x47..=0x53 if !matches!(codigo, 0x4a | 0x4e) => {
            if shift || !travas.numerica {
                return None;
            }
            match codigo {
                0x53 if brasileira => ',',
                _ => b"789-456+1230."[usize::from(codigo - 0x47)].into(),
            }
        }
        // Iguais nas duas: o teclado numérico e a tecla ao lado do Shift esquerdo.
        0x4a => '-',
        0x4e => '+',
        0x56 => par('\\', '|'),
        0x07 if brasileira && shift => return Some(('¨', true)),
        0x1a if brasileira => return Some((par('´', '`'), true)),
        0x28 if brasileira => return Some((par('~', '^'), true)),
        0x1b if brasileira => par('[', '{'),
        0x27 if brasileira => if shift != trava { 'Ç' } else { 'ç' },
        0x29 if brasileira => par('\'', '"'),
        0x2b if brasileira => par(']', '}'),
        0x35 if brasileira => par(';', ':'),
        0x73 if brasileira => par('/', '?'),
        0x7e if brasileira => '.',
        _ => {
            let i = usize::from(codigo);
            let simples = *NORMAL.get(i)?;
            let alta = shift != (trava && simples.is_ascii_lowercase());
            match if alta { COM_SHIFT[i] } else { simples } {
                0 => return None,
                c => c.into(),
            }
        }
    };
    Some((c, false))
}

/// Junta um acento a uma letra, se a combinação existe.
fn acentuar(acento: char, letra: char) -> Option<char> {
    const JUNTAS: [(char, &str, &str); 5] = [
        ('´', "aeiouyAEIOUY ", "áéíóúýÁÉÍÓÚÝ´"),
        ('`', "aeiouAEIOU ", "àèìòùÀÈÌÒÙ`"),
        ('~', "aonAON ", "ãõñÃÕÑ~"),
        ('^', "aeiouAEIOU ", "âêîôûÂÊÎÔÛ^"),
        ('¨', "aeiouyAEIOU ", "äëïöüÿÄËÏÖÜ¨"),
    ];
    let (_, de, para) = JUNTAS.iter().find(|j| j.0 == acento)?;
    para.chars().nth(de.chars().position(|c| c == letra)?)
}

impl Teclado {
    /// Muda a disposição e devolve a anterior. Um acento à espera se perde.
    pub fn mudar_disposicao(&mut self, nova: Disposicao) -> Disposicao {
        self.morto = None;
        core::mem::replace(&mut self.disposicao, nova)
    }

    /// Troca o acento à espera pelo desta tecla. Devolve o acento que ficou solto e a letra.
    fn compor(&mut self, (c, morto): (char, bool)) -> (Option<char>, Option<char>) {
        match self.morto.take() {
            None if morto => {
                self.morto = Some(c);
                (None, None)
            }
            None => (None, Some(c)),
            // Dois acentos seguidos aparecem os dois.
            Some(a) => match acentuar(a, c) {
                Some(junta) if !morto => (None, Some(junta)),
                _ => (Some(a), Some(c)),
            },
        }
    }

    pub fn travas(&self) -> Travas {
        self.travas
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
            // Com AltGr, nem Enter nem a barra do teclado numérico dão letra.
            let sem_letra = self.altgr && self.disposicao == Disposicao::Brasileira;
            let letra = match base {
                0x1c | 0x35 if sem_letra => None,
                0x1c => Some('\n'),
                0x35 => Some('/'),
                0x38 => {
                    self.altgr = !solta;
                    None
                }
                _ => None,
            };
            return Some(self.pronta(base | 0x80, solta, letra.map(|l| (l, false))));
        }
        match base {
            0x2a => self.maiusculas[0] = !solta,
            0x36 => self.maiusculas[1] = !solta,
            _ => {}
        }
        self.travar(base, solta);
        let shift = self.maiusculas[0] || self.maiusculas[1];
        let l = letra(self.disposicao, base, shift, self.travas, self.altgr);
        Some(self.pronta(base, solta, l))
    }

    fn travar(&mut self, codigo: u8, solta: bool) {
        let t = &mut self.travas;
        let (i, trava) = match codigo {
            0x3a => (0, &mut t.maiusculas),
            0x45 => (1, &mut t.numerica),
            0x46 => (2, &mut t.rolagem),
            _ => return,
        };
        // Segurar a tecla a repete; só o primeiro aperto conta.
        if !core::mem::replace(&mut self.presas[i], !solta) && !solta {
            *trava = !*trava;
        }
    }

    /// Só tecla apertada mexe no acento à espera.
    fn pronta(&mut self, codigo: u8, solta: bool, l: Option<(char, bool)>) -> Tecla {
        let (acento, letra) = match l {
            Some(l) if !solta => self.compor(l),
            Some((c, false)) => (None, Some(c)),
            _ => (None, None),
        };
        Tecla { codigo, solta, acento, letra }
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

/// Toques que os programas ainda não leram.
#[derive(Default)]
pub struct FilaDeToques {
    fila: VecDeque<Toque>,
    /// Dedos que baixaram sem haver lugar: o resto do que fazem também se perde.
    perdidos: [bool; DEDOS],
}

impl FilaDeToques {
    pub const CABEM: usize = 256;

    /// Guarda um aviso. Falso se a fila não cresceu.
    ///
    /// Os últimos lugares são só para dedos que sobem, um para cada, então quem viu um dedo
    /// baixar sempre o vê subir.
    pub fn por(&mut self, t: Toque) -> bool {
        let Some(perdido) = self.perdidos.get_mut(usize::from(t.dedo)) else { return false };
        let ha_lugar = self.fila.len() < Self::CABEM - DEDOS;
        match t.fase {
            Fase::Baixou => *perdido = !ha_lugar,
            _ if *perdido => return false,
            Fase::Moveu => {
                // Movimento ainda não lido do mesmo dedo é trocado pelo novo.
                let ultimo = self.fila.iter_mut().rev().find(|u| u.dedo == t.dedo);
                if let Some(u) = ultimo.filter(|u| u.fase == Fase::Moveu) {
                    *u = t;
                    return false;
                }
            }
            Fase::Subiu => {}
        }
        let entra = ha_lugar || t.fase == Fase::Subiu;
        if entra {
            self.fila.push_back(t);
        }
        entra
    }

    pub fn tirar(&mut self) -> Option<Toque> {
        self.fila.pop_front()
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
