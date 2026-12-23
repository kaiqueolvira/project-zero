//! Desenha no terminal o que mudou na tela do console.

use crate::tela::*;
use std::fmt::Write;

type Sombra = Vec<Vec<Option<Celula>>>;

/// O que se sabe do terminal de verdade.
pub struct Vidro {
    largura: usize,
    altura: usize,
    /// `None` é o que já estava lá e não conhecemos.
    sombra: Sombra,
    /// Enquanto o terminal mostra a outra tela: o que ele tinha na principal, e o que o console
    /// achava que ela tinha.
    guardada: Option<(Sombra, Sombra)>,
    lugar: Option<(usize, usize)>,
    tinta: Option<Tinta>,
    visivel: bool,
    saida: String,
}

impl Vidro {
    pub fn novo((largura, altura): (usize, usize)) -> Self {
        Self {
            largura,
            altura,
            sombra: vec![vec![None; largura]; altura],
            guardada: None,
            lugar: None,
            tinta: None,
            visivel: true,
            saida: String::new(),
        }
    }

    pub fn tamanho(&self) -> (usize, usize) {
        (self.largura, self.altura)
    }

    /// A janela mudou, e o terminal pode ter arrumado o texto de outro jeito.
    pub fn redimensionar(&mut self, tamanho: (usize, usize)) {
        let fora = self.guardada.take().map(|_| Default::default());
        let visivel = self.visivel;
        *self = Self::novo(tamanho);
        (self.guardada, self.visivel) = (fora, visivel);
    }

    /// Passa para a tela alternativa do terminal, ou volta: assim o que já estava nele não se
    /// perde. `principal` são as linhas da tela principal do console.
    pub fn trocar(&mut self, fora: bool, principal: &[Linha]) {
        match self.guardada.take() {
            None if fora => {
                self.saida.push_str("\x1b[?1049h");
                let em_dia = |l: &Linha, x| l.suja.is_none_or(|(de, ate)| x < de || x >= ate);
                let celulas = |l: &Linha| {
                    let c = l.celulas.iter().enumerate();
                    c.map(|(x, c)| em_dia(l, x).then_some(*c)).collect()
                };
                let modelo = principal.iter().map(celulas).collect();
                self.guardada = Some((std::mem::take(&mut self.sombra), modelo));
                self.sombra = vec![vec![None; self.largura]; self.altura];
            }
            Some((sombra, modelo)) if !fora => {
                self.saida.push_str("\x1b[?1049l");
                if !sombra.is_empty() {
                    self.sombra = sombra;
                } else {
                    self.esquecer();
                }
                // O que o programa não mudou continua como o terminal deixou.
                for ((s, m), l) in self.sombra.iter_mut().zip(modelo).zip(principal) {
                    for ((s, m), c) in s.iter_mut().zip(m).zip(&l.celulas) {
                        if s.is_none() && m == Some(*c) {
                            *s = m;
                        }
                    }
                }
            }
            igual => {
                self.guardada = igual;
                return;
            }
        }
        (self.lugar, self.tinta) = (None, None);
    }

    /// Deixa o terminal como estava antes do programa.
    pub fn encerrar(&mut self) -> &'static str {
        match self.guardada.take() {
            Some(_) => "\x1b[?1049l\x1b[0m\x1b[?25h",
            None => "\x1b[0m\x1b[?25h",
        }
    }

    /// Outro programa pode ter escrito no terminal.
    pub fn esquecer(&mut self) {
        self.sombra.iter_mut().for_each(|l| l.fill(None));
        self.lugar = None;
        self.tinta = None;
    }

    fn pedir(&mut self, p: std::fmt::Arguments) {
        // Gravar em texto nunca falha.
        let _ = self.saida.write_fmt(p);
    }

    pub fn titulo(&mut self, titulo: &[u16]) {
        let t = String::from_utf16_lossy(titulo);
        let t: String = t.chars().filter(|c| !c.is_control()).collect();
        self.pedir(format_args!("\x1b]0;{t}\x07"));
    }

    pub fn pedir_tamanho(&mut self, (l, a): (usize, usize)) {
        self.pedir(format_args!("\x1b[8;{a};{l}t"));
    }

    /// O que gravar no terminal para ele ficar igual à tela.
    pub fn pintar(&mut self, t: &mut Tela) -> String {
        let mesma = t.janela == (self.largura, self.altura);
        let topo = t.topo;
        let mut linhas: Vec<Linha> = std::mem::take(&mut t.sairam);
        let sairam = if mesma { linhas.len() } else { 0 };
        if !mesma {
            linhas.clear();
        }
        let altura = self.altura.min(t.altura() - topo);
        // As linhas que ainda vão subir passam primeiro pela tela, para ficarem no histórico.
        for (y, l) in linhas.iter().take(altura).enumerate() {
            self.pintar_linha(y, l);
        }
        for y in sairam..altura {
            self.pintar_linha(y, &t.linhas[topo + y - sairam]);
        }
        for i in 0..sairam {
            self.tingir(Tinta::default());
            self.ir_para(0, self.altura - 1);
            self.saida.push('\n');
            self.sombra.remove(0);
            let vazia = Some(Celula::vazia(Tinta::default()));
            self.sombra.push(vec![vazia; self.largura]);
            let nova = i + self.altura;
            let l = linhas
                .get(nova)
                .unwrap_or_else(|| &t.linhas[topo + nova - sairam]);
            self.pintar_linha(self.altura - 1, l);
        }
        t.linhas.iter_mut().for_each(|l| l.suja = None);
        if t.visivel != self.visivel {
            self.visivel = t.visivel;
            self.saida
                .push_str(if t.visivel { "\x1b[?25h" } else { "\x1b[?25l" });
        }
        let y = t.y.saturating_sub(topo);
        self.ir_para(t.x.min(self.largura - 1), y.min(self.altura - 1));
        std::mem::take(&mut self.saida)
    }

    fn pintar_linha(&mut self, y: usize, l: &Linha) {
        let Some((de, ate)) = l.suja else { return };
        let ate = ate.min(self.largura).min(l.celulas.len());
        // Fim da linha todo vazio: um pedido só.
        let cauda = l
            .celulas
            .iter()
            .rposition(|c| *c != Celula::vazia(c.tinta) || c.tinta.marcas != 0);
        let cauda = cauda.map_or(0, |i| i + 1);
        let mut x = de;
        while x < ate {
            let c = l.celulas[x];
            if self.sombra[y][x] == Some(c) {
                x += 1;
                continue;
            }
            let igual = l.celulas[x..].iter().all(|o| *o == c);
            if x >= cauda && igual && ate == self.largura && l.celulas.len() == ate {
                self.ir_para(x, y);
                self.tingir(c.tinta);
                self.saida.push_str("\x1b[K");
                self.sombra[y][x..].fill(Some(c));
                return;
            }
            let par = c.meia == ESQUERDA && l.celulas.get(x + 1).is_some_and(|d| d.meia == DIREITA);
            let par = par && x + 1 < self.largura;
            let n = 1 + usize::from(par);
            self.ir_para(x, y);
            self.tingir(c.tinta);
            self.saida
                .push(if c.meia == 0 || par { figura(c.c) } else { ' ' });
            self.sombra[y][x..x + n].copy_from_slice(
                &l.celulas[x..x + n]
                    .iter()
                    .map(|c| Some(*c))
                    .collect::<Vec<_>>(),
            );
            x += n;
            // Terminais discordam da largura de muitos caracteres: só confia nos mais simples.
            let certo = c.c < 0x300 || (0x2500..0x25a0).contains(&c.c);
            self.lugar = (certo && x < self.largura).then_some((x, y));
        }
    }

    fn ir_para(&mut self, x: usize, y: usize) {
        if self.lugar != Some((x, y)) {
            self.pedir(format_args!("\x1b[{};{}H", y + 1, x + 1));
            self.lugar = Some((x, y));
        }
    }

    fn tingir(&mut self, t: Tinta) {
        if self.tinta == Some(t) {
            return;
        }
        self.tinta = Some(t);
        self.saida.push_str("\x1b[0");
        let marcas = [
            (NEGRITO, 1),
            (FRACO, 2),
            (ITALICO, 3),
            (SUBLINHADO | SUBLINHA_ANTIGA, 4),
            (PISCA, 5),
            (INVERSO, 7),
            (RISCADO, 9),
            (SOBRELINHA, 53),
        ];
        for (_, n) in marcas.iter().filter(|(m, _)| t.marcas & m != 0) {
            self.pedir(format_args!(";{n}"));
        }
        for (tom, base) in [(t.frente, 30), (t.fundo, 40)] {
            let n = tom & 0xff;
            match tom >> 24 {
                1 => {
                    let n = n & 0b1010 | (n & 1) << 2 | (n & 4) >> 2;
                    let n = if n < 8 { base + n } else { base + 52 + n };
                    self.pedir(format_args!(";{n}"));
                }
                2 => self.pedir(format_args!(";{};5;{n}", base + 8)),
                3 => {
                    let (r, g) = (tom >> 16 & 0xff, tom >> 8 & 0xff);
                    self.pedir(format_args!(";{};2;{r};{g};{n}", base + 8));
                }
                _ => {}
            }
        }
        self.saida.push('m');
    }
}

/// O que mostrar para cada caractere. Os de controle aparecem com as figuras da página 437.
fn figura(c: u32) -> char {
    const FIGURAS: &str = " ☺☻♥♦♣♠•◘○◙♂♀♪♫☼►◄↕‼¶§▬↨↑↓→←∟↔▲▼";
    match c {
        0..=31 => FIGURAS.chars().nth(c as usize).unwrap_or(' '),
        0x7f => '⌂',
        0x80..=0x9f => ' ',
        // Largura zero: ocupa uma coluna na tela, então precisa de um espaço no lugar.
        0x300..=0x36f | 0x200b..=0x200f | 0xfe00..=0xfe0f => ' ',
        _ => char::from_u32(c).unwrap_or(char::REPLACEMENT_CHARACTER),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Metade solta de um caractere largo só pode ser mostrada como espaço.
    fn visivel(t: &Tela, y: usize) -> Vec<Celula> {
        let l = &t.linhas[y].celulas;
        let inteira = |i: usize| match l[i].meia {
            ESQUERDA => l.get(i + 1).is_some_and(|d| d.meia == DIREITA),
            DIREITA => i > 0 && l[i - 1].meia == ESQUERDA,
            _ => true,
        };
        let celula = |i: usize| match inteira(i) {
            true => l[i],
            false => Celula {
                c: 32,
                meia: 0,
                ..l[i]
            },
        };
        (0..l.len()).map(celula).collect()
    }

    /// O que se manda ao terminal, lido por outra tela, dá a mesma tela.
    #[test]
    fn o_desenho_refaz_a_tela() {
        let (mut a, mut b) = (Tela::nova(20, 6), Tela::nova(20, 6));
        a.guardar_saida = true;
        let mut v = Vidro::novo((20, 6));
        a.sujar_tudo();
        let mut semente = 7u32;
        for _ in 0..3000 {
            semente = semente.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let n = semente >> 16;
            let p = n % 17 + 1;
            let texto = match n % 13 {
                0 => format!("\x1b[{};{}H", n % 6 + 1, p),
                1 => format!(
                    "\x1b[{}m",
                    [0, 1, 7, 31, 44, 92, 103, 53][n as usize / 13 % 8]
                ),
                2 => format!("\x1b[38;5;{};48;2;{p};9;{}m", n % 256, n % 200),
                3 => format!("\x1b[{}K", n % 3),
                4 => format!("\x1b[{p}P\x1b[2@"),
                5 => "\r\n".into(),
                6 => "中文ç─".into(),
                7 => format!("\x1b[{}L", n % 3),
                8 => format!("\x1b[{};6r\x1b[2S\x1b[r", n % 4 + 1),
                9 => "linha um\r\nlinha dois\r\ntrês\r\n".into(),
                10 => format!("\x1b[{}J", n % 40 / 13),
                _ => "abcdefghijklmnop"[..p as usize % 16].into(),
            };
            a.escrever(&texto.encode_utf16().collect::<Vec<_>>());
            let desenho: Vec<u16> = v.pintar(&mut a).encode_utf16().collect();
            b.escrever(&desenho);
            assert_eq!((a.x, a.y), (b.x, b.y), "{texto:?}");
            for y in 0..6 {
                assert_eq!(visivel(&a, y), visivel(&b, y), "{texto:?}, linha {y}");
            }
        }
    }
}
