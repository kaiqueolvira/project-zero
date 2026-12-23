//! Eventos de teclado do console: o que o terminal manda vira tecla, e tecla vira texto.

use crate::tela::Tela;

const SHIFT: u32 = 0x10;
const CTRL: u32 = 0x08;
const ALT: u32 = 0x02;
const ESTENDIDA: u32 = 0x100;
pub const TECLA: u16 = 1;
pub const JANELA: u16 = 4;

/// `INPUT_RECORD`.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Evento {
    pub tipo: u16,
    folga: u16,
    pub dados: [u32; 4],
}

impl Evento {
    pub fn tecla(baixo: bool, vk: u16, scan: u16, c: u16, ctrl: u32) -> Self {
        Self {
            tipo: TECLA,
            folga: 0,
            dados: [
                baixo.into(),
                1 | u32::from(vk) << 16,
                u32::from(scan) | u32::from(c) << 16,
                ctrl,
            ],
        }
    }

    pub fn janela(largura: usize, altura: usize) -> Self {
        let mut e = Self {
            tipo: JANELA,
            ..Self::default()
        };
        e.dados[0] = largura as u32 & 0xffff | (altura as u32) << 16;
        e
    }

    pub fn baixo(&self) -> bool {
        self.dados[0] != 0
    }

    pub fn vk(&self) -> u16 {
        (self.dados[1] >> 16) as u16
    }

    pub fn vezes(&self) -> u32 {
        self.dados[1] & 0xffff
    }

    pub fn c(&self) -> u16 {
        (self.dados[2] >> 16) as u16
    }

    pub fn com_c(mut self, c: u16) -> Self {
        self.dados[2] = self.dados[2] & 0xffff | u32::from(c) << 16;
        self
    }

    /// Caractere que o evento produz: tecla que desce, ou Alt que sobe trazendo um.
    fn letra(&self) -> Option<u16> {
        const VK_ALT: u16 = 0x12;
        let produz = self.baixo() || self.vk() == VK_ALT;
        (self.tipo == TECLA && produz && self.c() != 0).then_some(self.c())
    }
}

/// Tecla virtual e número físico de cada tecla de caractere no teclado americano; o terceiro e o
/// quarto são o caractere sem e com Shift.
#[rustfmt::skip]
const TECLAS: &[(u16, u16, u8, u8)] = &[
    (0x31, 2, b'1', b'!'), (0x32, 3, b'2', b'@'), (0x33, 4, b'3', b'#'), (0x34, 5, b'4', b'$'),
    (0x35, 6, b'5', b'%'), (0x36, 7, b'6', b'^'), (0x37, 8, b'7', b'&'), (0x38, 9, b'8', b'*'),
    (0x39, 10, b'9', b'('), (0x30, 11, b'0', b')'), (0xbd, 12, b'-', b'_'), (0xbb, 13, b'=', b'+'),
    (0xdb, 0x1a, b'[', b'{'), (0xdd, 0x1b, b']', b'}'), (0xba, 0x27, b';', b':'),
    (0xde, 0x28, b'\'', b'"'), (0xc0, 0x29, b'`', b'~'), (0xdc, 0x2b, b'\\', b'|'),
    (0xbc, 0x33, b',', b'<'), (0xbe, 0x34, b'.', b'>'), (0xbf, 0x35, b'/', b'?'),
    (0x20, 0x39, b' ', b' '),
];
/// Número físico de A a Z.
#[rustfmt::skip]
const LETRAS: [u16; 26] = [
    0x1e, 0x30, 0x2e, 0x20, 0x12, 0x21, 0x22, 0x23, 0x17, 0x24, 0x25, 0x26, 0x32, 0x31, 0x18, 0x19,
    0x10, 0x13, 0x1f, 0x14, 0x16, 0x2f, 0x11, 0x2d, 0x15, 0x2c,
];

/// Tecla virtual, número físico, caractere que ela produz e modificadores.
fn tecla_de(c: u8) -> (u16, u16, u16, u32) {
    let letra = |i: u8| (u16::from(b'A' + i), LETRAS[usize::from(i)]);
    let n = u16::from(c);
    match c {
        0 => (0x32, 3, 0, SHIFT | CTRL),
        8 => (8, 0x0e, 0x7f, CTRL),
        9 => (9, 0x0f, 9, 0),
        10 => (0x0d, 0x1c, 10, CTRL),
        13 => (0x0d, 0x1c, 13, 0),
        27 => (0x1b, 1, 27, 0),
        1..=26 => (letra(c - 1).0, letra(c - 1).1, n, CTRL),
        0x1c => (0xdc, 0x2b, n, CTRL),
        0x1d => (0xdd, 0x1b, n, CTRL),
        0x1e => (0x36, 7, n, SHIFT | CTRL),
        0x1f => (0xbd, 12, n, SHIFT | CTRL),
        0x7f => (8, 0x0e, 8, 0),
        b'a'..=b'z' => (letra(c - b'a').0, letra(c - b'a').1, n, 0),
        b'A'..=b'Z' => (letra(c - b'A').0, letra(c - b'A').1, n, SHIFT),
        _ => {
            let t = TECLAS.iter().find(|t| t.2 == c || t.3 == c);
            t.map_or((0, 0, n, 0), |t| {
                (t.0, t.1, n, if t.2 == c { 0 } else { SHIFT })
            })
        }
    }
}

/// Lê o que o terminal mandou. O que ficar incompleto continua em `bytes`.
pub fn ler_terminal(
    bytes: &mut Vec<u8>,
    sequencias: bool,
    aplicacao: bool,
    para: &mut Vec<Evento>,
) {
    let dados = std::mem::take(bytes);
    let mut resto = &dados[..];
    while let Some(b) = resto.first().copied() {
        if b == 27 && resto.len() > 1 {
            let n = match tamanho_da_sequencia(resto) {
                Some(n) => n,
                None => {
                    bytes.extend(resto);
                    return;
                }
            };
            let (s, depois) = resto.split_at(n);
            resto = depois;
            if sequencias {
                let seta = aplicacao && n == 3 && matches!(s[2], b'A'..=b'D' | b'F' | b'H');
                let letra = |(i, b): (usize, &u8)| if i == 1 && seta { b'O' } else { *b }.into();
                let desce = |c| Evento::tecla(true, 0, 0, c, 0);
                para.extend(s.iter().enumerate().map(letra).map(desce));
            } else {
                traduzir(s, para);
            }
            continue;
        }
        if b == 3 {
            // Ctrl+C chega sem os modificadores em volta.
            para.extend([true, false].map(|baixo| Evento::tecla(baixo, 0x43, 0, 3, CTRL)));
            resto = &resto[1..];
            continue;
        }
        if b < 0x80 {
            let (vk, scan, c, com) = tecla_de(b);
            bater(vk, scan, c, com, 0, sequencias.then_some(b.into()), para);
            resto = &resto[1..];
            continue;
        }
        let n = match b {
            0xc2..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf4 => 4,
            _ => 1,
        };
        if resto.len() < n {
            bytes.extend(resto);
            return;
        }
        let (s, depois) = resto.split_at(n);
        resto = depois;
        let mut par = [0; 2];
        match String::from_utf8_lossy(s)
            .chars()
            .next()
            .unwrap_or(' ')
            .encode_utf16(&mut par)
        {
            [c] => para.extend([true, false].map(|baixo| Evento::tecla(baixo, 0, 0, *c, 0))),
            par => {
                for c in par {
                    para.push(Evento::tecla(true, 0x12, 0x38, 0, ALT));
                    para.push(Evento::tecla(false, 0x12, 0x38, *c, 0));
                }
            }
        }
    }
}

/// Bytes da sequência que começa em ESC. `None` se ainda faltar parte dela.
fn tamanho_da_sequencia(s: &[u8]) -> Option<usize> {
    match s[1] {
        b'[' if s.len() == 2 => Some(2),
        b'[' => s[2..]
            .iter()
            .position(|b| (0x40..0x7f).contains(b))
            .map(|i| i + 3),
        b'O' => Some(s.len().min(3)),
        _ => Some(2),
    }
}

/// Sequência de tecla especial. As desconhecidas somem.
fn traduzir(s: &[u8], para: &mut Vec<Evento>) {
    if s.len() == 2 {
        let (vk, scan, c, com) = tecla_de(s[1]);
        return bater(vk, scan, c, com | ALT, 0, None, para);
    }
    let fim = s[s.len() - 1];
    let miolo = std::str::from_utf8(&s[2..s.len() - 1]).unwrap_or("");
    let mut numeros = miolo.split(';').map(|n| n.parse::<u32>().unwrap_or(1));
    let qual = numeros.next().unwrap_or(1);
    let mais = numeros.next().unwrap_or(1).max(1) - 1;
    let com = [(1, SHIFT), (2, ALT), (4, CTRL)];
    let com = com
        .iter()
        .filter(|(b, _)| mais & b != 0)
        .fold(0, |v, (_, m)| v | m);
    let grupo = if s[1] == b'[' { ESTENDIDA } else { 0 };
    let (vk, scan, mais) = match (fim, qual) {
        (b'A', _) => (0x26, 0x48, grupo),
        (b'B', _) => (0x28, 0x50, grupo),
        (b'C', _) => (0x27, 0x4d, grupo),
        (b'D', _) => (0x25, 0x4b, grupo),
        (b'H', _) => (0x24, 0x47, grupo),
        (b'F', _) => (0x23, 0x4f, grupo),
        (b'P'..=b'S', _) => (
            0x70 + u16::from(fim - b'P'),
            0x3b + u16::from(fim - b'P'),
            0,
        ),
        (b'Z', _) => return bater(9, 0x0f, 9, com | SHIFT, 0, None, para),
        (b'~', 1) => (0x24, 0x47, ESTENDIDA),
        (b'~', 2) => (0x2d, 0x52, ESTENDIDA),
        (b'~', 3) => (0x2e, 0x53, ESTENDIDA),
        (b'~', 4) => (0x23, 0x4f, ESTENDIDA),
        (b'~', 5) => (0x21, 0x49, ESTENDIDA),
        (b'~', 6) => (0x22, 0x51, ESTENDIDA),
        (b'~', 11..=15) => (0x70 + qual as u16 - 11, 0x3b + qual as u16 - 11, 0),
        (b'~', 17..=21) => (0x75 + qual as u16 - 17, 0x40 + qual as u16 - 17, 0),
        (b'~', 23..=24) => (0x7a + qual as u16 - 23, 0x57 + qual as u16 - 23, 0),
        _ => return,
    };
    bater(vk, scan, 0, com, mais, None, para);
}

/// Descer e subir uma tecla, com os modificadores em volta. `cru` é o byte que o programa pediu
/// para receber no lugar da tecla que desce.
fn bater(
    vk: u16,
    scan: u16,
    c: u16,
    com: u32,
    mais: u32,
    cru: Option<u16>,
    para: &mut Vec<Evento>,
) {
    const EM_VOLTA: [(u32, u16, u16); 3] =
        [(SHIFT, 0x10, 0x2a), (CTRL, 0x11, 0x1d), (ALT, 0x12, 0x38)];
    let mut vale = 0;
    let usados = || EM_VOLTA.iter().filter(|(m, ..)| com & m != 0);
    for (m, vk, scan) in usados() {
        vale |= m;
        para.push(Evento::tecla(true, *vk, *scan, 0, vale));
    }
    para.push(match cru {
        Some(0) => Evento::tecla(true, vk, 0, 0, vale),
        Some(b) => Evento::tecla(true, 0, 0, b, 0),
        None => Evento::tecla(true, vk, scan, c, vale | mais),
    });
    para.push(Evento::tecla(false, vk, scan, c, vale | mais));
    for (m, vk, scan) in usados().collect::<Vec<_>>().into_iter().rev() {
        vale &= !m;
        para.push(Evento::tecla(false, *vk, *scan, 0, vale));
    }
}

/// Texto que o evento dá a quem lê sem edição de linha.
pub fn texto_de(e: &Evento, sequencias: bool, aplicacao: bool) -> Vec<u16> {
    let uma = match e.letra() {
        Some(8) if sequencias => vec![0x7f],
        Some(0x7f) if sequencias => vec![8],
        Some(c) => vec![c],
        None if sequencias && e.tipo == TECLA && e.baixo() => sequencia_de(e, aplicacao),
        None => vec![],
    };
    uma.repeat(e.vezes().max(1) as usize)
}

fn sequencia_de(e: &Evento, aplicacao: bool) -> Vec<u16> {
    let ctrl = e.dados[3];
    let com = u32::from(ctrl & SHIFT != 0)
        + if ctrl & 3 != 0 { 2 } else { 0 }
        + if ctrl & 0xc != 0 { 4 } else { 0 };
    let letra = |l: char, inicio: char| match com {
        0 => format!("\x1b{inicio}{l}"),
        n => format!("\x1b[1;{}{l}", n + 1),
    };
    let numero = |k: u16| match com {
        0 => format!("\x1b[{k}~"),
        n => format!("\x1b[{k};{}~", n + 1),
    };
    let seta = if aplicacao { 'O' } else { '[' };
    let texto = match e.vk() {
        0x26 => letra('A', seta),
        0x28 => letra('B', seta),
        0x27 => letra('C', seta),
        0x25 => letra('D', seta),
        0x24 => letra('H', seta),
        0x23 => letra('F', seta),
        0x2d => numero(2),
        0x2e => numero(3),
        0x21 => numero(5),
        0x22 => numero(6),
        k @ 0x70..=0x73 => letra(char::from(b'P' + (k - 0x70) as u8), 'O'),
        0x74 => numero(15),
        k @ 0x75..=0x79 => numero(k - 0x75 + 17),
        k @ 0x7a..=0x7b => numero(k - 0x7a + 23),
        _ => String::new(),
    };
    texto.encode_utf16().collect()
}

/// Linhas já digitadas, da mais antiga para a mais nova.
#[derive(Default)]
pub struct Historia(Vec<Vec<u16>>);

impl Historia {
    fn guardar(&mut self, linha: &[u16]) {
        const MAXIMO: usize = 50;
        if !linha.is_empty() && self.0.last().is_none_or(|u| u != linha) {
            if self.0.len() == MAXIMO {
                self.0.remove(0);
            }
            self.0.push(linha.to_vec());
        }
    }
}

/// Linha que está sendo digitada.
pub struct Editor {
    texto: Vec<u16>,
    cursor: usize,
    inserir: bool,
    /// Tratar Backspace, Esc e Enter, em vez de pôr no texto.
    processar: bool,
    eco: bool,
    inicio: (usize, usize),
    colunas: usize,
    na_historia: usize,
}

impl Editor {
    pub fn novo(modo: u32, historia: &Historia, tela: &mut Tela) -> Self {
        Self {
            texto: Vec::new(),
            cursor: 0,
            inserir: modo & 0x20 != 0,
            processar: modo & 1 != 0,
            eco: modo & 4 != 0,
            inicio: tela.comecar_linha(),
            colunas: 0,
            na_historia: historia.0.len(),
        }
    }

    fn trocar(&mut self, texto: Vec<u16>) {
        self.cursor = texto.len();
        self.texto = texto;
    }

    fn palavra_antes(&self) -> usize {
        let t = &self.texto[..self.cursor];
        let fim = t.iter().rposition(|c| *c != 32).map_or(0, |i| i + 1);
        t[..fim].iter().rposition(|c| *c == 32).map_or(0, |i| i + 1)
    }

    fn palavra_depois(&self) -> usize {
        let t = &self.texto[self.cursor..];
        let espaco = t.iter().position(|c| *c == 32).unwrap_or(t.len());
        let depois = t[espaco..].iter().position(|c| *c != 32);
        self.cursor + depois.map_or(t.len(), |i| espaco + i)
    }

    /// Verdadeiro quando a linha acabou; `texto` já vem com o fim de linha.
    pub fn usar(
        &mut self,
        e: &Evento,
        historia: &mut Historia,
        tela: &mut Tela,
    ) -> Option<Vec<u16>> {
        if e.tipo != TECLA {
            return None;
        }
        let ctrl = e.dados[3] & 0xc != 0;
        match e.letra() {
            Some(13) => return Some(self.terminar(historia, tela)),
            Some(8) if self.processar => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                    self.texto.remove(self.cursor);
                }
            }
            Some(0x7f) if self.processar => {
                let de = self.palavra_antes();
                self.texto.drain(de..self.cursor);
                self.cursor = de;
            }
            Some(27) if self.processar => self.trocar(Vec::new()),
            Some(10) if self.processar => return None,
            Some(c) => {
                for _ in 0..e.vezes().max(1) {
                    if !self.inserir && self.cursor < self.texto.len() {
                        self.texto[self.cursor] = c;
                    } else {
                        self.texto.insert(self.cursor, c);
                    }
                    self.cursor += 1;
                }
            }
            None if e.baixo() => self.comando(e.vk(), ctrl, historia)?,
            None => return None,
        }
        self.desenhar(tela);
        None
    }

    fn comando(&mut self, vk: u16, ctrl: bool, historia: &Historia) -> Option<()> {
        let h = &historia.0;
        match (vk, ctrl) {
            (0x25, false) => self.cursor = self.cursor.saturating_sub(1),
            (0x27, false) if self.cursor < self.texto.len() => self.cursor += 1,
            (0x25, true) => self.cursor = self.palavra_antes(),
            (0x27, true) => self.cursor = self.palavra_depois(),
            (0x24, false) => self.cursor = 0,
            (0x23, false) => self.cursor = self.texto.len(),
            (0x24, true) => {
                self.texto.drain(..self.cursor);
                self.cursor = 0;
            }
            (0x23, true) => self.texto.truncate(self.cursor),
            (0x2e, _) if self.cursor < self.texto.len() => {
                self.texto.remove(self.cursor);
            }
            (0x2d, _) => self.inserir = !self.inserir,
            (0x26, _) if self.na_historia > 0 => {
                self.na_historia -= 1;
                self.trocar(h[self.na_historia].clone());
            }
            (0x28, _) if self.na_historia + 1 < h.len() => {
                self.na_historia += 1;
                self.trocar(h[self.na_historia].clone());
            }
            (0x21, _) if !h.is_empty() => {
                self.na_historia = 0;
                self.trocar(h[0].clone());
            }
            (0x22, _) if !h.is_empty() => {
                self.na_historia = h.len() - 1;
                self.trocar(h[self.na_historia].clone());
            }
            // F1 copia um caractere da última linha; F3, o resto dela.
            (0x70 | 0x72, _) => {
                let resto = h.last()?.get(self.texto.len()..)?;
                let n = if vk == 0x70 { 1 } else { resto.len() };
                self.texto.extend(resto.iter().take(n));
                self.cursor = self.texto.len();
            }
            // F8 procura para trás a linha que começa como esta até o cursor.
            (0x77, _) => {
                let comeco = &self.texto[..self.cursor];
                let i = h[..self.na_historia]
                    .iter()
                    .rposition(|l| l.starts_with(comeco))?;
                self.na_historia = i;
                self.texto = h[i].clone();
            }
            _ => return None,
        }
        Some(())
    }

    fn desenhar(&mut self, tela: &mut Tela) {
        if self.eco {
            (self.inicio, self.colunas) =
                tela.desenhar_linha(self.inicio, &self.texto, self.cursor, self.colunas);
        }
    }

    fn terminar(&mut self, historia: &mut Historia, tela: &mut Tela) -> Vec<u16> {
        self.cursor = self.texto.len();
        self.desenhar(tela);
        historia.guardar(&self.texto);
        let mut texto = std::mem::take(&mut self.texto);
        texto.push(13);
        if self.processar {
            texto.push(10);
        }
        tela.fim_de_linha(self.processar);
        texto
    }
}
