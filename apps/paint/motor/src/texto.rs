//! Caixa de texto: edição (cursor, seleção, teclas) e quebra de linha. Medir e desenhar as
//! letras fica com quem implementa `Tipografia` (GDI no app, uma fonte falsa nos testes).

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fonte {
    pub familia: String,
    /// Tamanho em pontos (96 pontos por polegada na tela: 12 pt = 16 px).
    pub pt: f32,
    pub negrito: bool,
    pub italico: bool,
    pub sublinhado: bool,
    pub tachado: bool,
}

impl Fonte {
    pub fn px(&self) -> f32 {
        self.pt * 96. / 72.
    }
}

pub trait Tipografia {
    fn altura(&self, f: &Fonte) -> i32;
    /// Distância acumulada depois de cada caractere (mesma quantidade de `s`).
    fn avancos(&self, f: &Fonte, s: &[char]) -> Vec<i32>;
    /// Cobertura (0–255) das linhas `(texto, x, y do topo)` numa imagem w × h.
    fn mascara(&self, f: &Fonte, linhas: &[(String, i32, i32)], w: i32, h: i32) -> Vec<u8>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Alinha {
    Esquerda,
    Centro,
    Direita,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Linha {
    pub ini: usize,
    /// Fim sem o "\n".
    pub fim: usize,
    pub x: i32,
    /// Posição de cada caractere em relação a `x`, com o fim da linha incluído.
    pub xs: Vec<i32>,
}

/// Quebra o texto em linhas que cabem em `larg`, de preferência nos espaços.
pub fn quebra(t: &[char], larg: i32, al: Alinha, medir: impl Fn(&[char]) -> Vec<i32>) -> Vec<Linha> {
    let mut v = Vec::new();
    let mut p = 0;
    loop {
        let fim = t[p..].iter().position(|c| *c == '\n').map_or(t.len(), |k| p + k);
        let mut a = p;
        loop {
            let m = medir(&t[a..fim]);
            let cabe = m.iter().take_while(|x| **x <= larg).count();
            let mut b = fim;
            if a + cabe < fim {
                // Espaços podem passar da borda; senão, volta até depois do último espaço.
                let mut k = a + cabe;
                if t[k] == ' ' {
                    while k < fim && t[k] == ' ' {
                        k += 1;
                    }
                    b = k;
                } else {
                    b = t[a..k].iter().rposition(|c| *c == ' ').map_or(k.max(a + 1), |s| a + s + 1);
                }
            }
            let mut xs = vec![0];
            xs.extend(&m[..b - a]);
            let visiveis = t[a..b].iter().rposition(|c| *c != ' ').map_or(0, |k| k + 1);
            let sobra = larg - xs[visiveis];
            let x = match al {
                Alinha::Esquerda => 0,
                Alinha::Centro => sobra / 2,
                Alinha::Direita => sobra,
            };
            v.push(Linha { ini: a, fim: b, x, xs });
            a = b;
            if a >= fim {
                break;
            }
        }
        if fim == t.len() {
            return v;
        }
        p = fim + 1;
    }
}

#[derive(Clone, Debug, Default)]
pub struct Editor {
    pub texto: Vec<char>,
    pub cursor: usize,
    /// Outra ponta da seleção (igual ao cursor quando não há seleção).
    pub ancora: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tecla {
    Esquerda,
    Direita,
    Cima,
    Baixo,
    Inicio,
    Fim,
    Apaga,
    Deleta,
}

impl Editor {
    pub fn selecao(&self) -> (usize, usize) {
        (self.cursor.min(self.ancora), self.cursor.max(self.ancora))
    }
    pub fn selecionado(&self) -> String {
        let (a, b) = self.selecao();
        self.texto[a..b].iter().collect()
    }
    pub fn seleciona_tudo(&mut self) {
        self.ancora = 0;
        self.cursor = self.texto.len();
    }
    pub fn insere(&mut self, s: &str) {
        let (a, b) = self.selecao();
        let novo: Vec<char> = s.replace("\r\n", "\n").chars().map(|c| if c == '\r' { '\n' } else { c }).filter(|c| *c == '\n' || !c.is_control()).collect();
        let n = novo.len();
        self.texto.splice(a..b, novo);
        self.cursor = a + n;
        self.ancora = self.cursor;
    }
    fn palavra(&self, frente: bool) -> usize {
        let mut i = self.cursor;
        let t = &self.texto;
        if frente {
            while i < t.len() && !t[i].is_whitespace() {
                i += 1;
            }
            while i < t.len() && t[i].is_whitespace() {
                i += 1;
            }
        } else {
            while i > 0 && t[i - 1].is_whitespace() {
                i -= 1;
            }
            while i > 0 && !t[i - 1].is_whitespace() {
                i -= 1;
            }
        }
        i
    }
    /// Linha em que o cursor aparece.
    pub fn linha(&self, linhas: &[Linha]) -> usize {
        linhas.iter().rposition(|l| l.ini <= self.cursor).unwrap_or(0)
    }
    /// Caractere mais perto de `x` numa linha.
    pub fn em_x(linhas: &[Linha], n: usize, x: i32, texto: &[char]) -> usize {
        let l = &linhas[n];
        let mut k = (0..l.xs.len()).min_by_key(|k| (l.x + l.xs[*k] - x).abs()).unwrap_or(0);
        // No fim de uma linha quebrada o cursor cairia na de baixo.
        if n + 1 < linhas.len() && linhas[n + 1].ini == l.fim && l.ini + k == l.fim && k > 0 && texto.get(l.fim) != Some(&'\n') {
            k -= 1;
        }
        l.ini + k
    }
    pub fn tecla(&mut self, k: Tecla, shift: bool, ctrl: bool, linhas: &[Linha]) {
        let (a, b) = self.selecao();
        let l = self.linha(linhas);
        let vertical = |d: i32| -> usize {
            let n = l as i32 + d;
            if n < 0 {
                return 0;
            }
            if n as usize >= linhas.len() {
                return self.texto.len();
            }
            let x = linhas[l].x + linhas[l].xs[(self.cursor - linhas[l].ini).min(linhas[l].xs.len() - 1)];
            Editor::em_x(linhas, n as usize, x, &self.texto)
        };
        let novo = match k {
            Tecla::Apaga | Tecla::Deleta => {
                if a == b {
                    self.ancora = match (k, ctrl) {
                        (Tecla::Apaga, true) => self.palavra(false),
                        (Tecla::Apaga, false) => a.saturating_sub(1),
                        (_, true) => self.palavra(true),
                        _ => (a + 1).min(self.texto.len()),
                    };
                }
                self.insere("");
                return;
            }
            Tecla::Esquerda if !shift && a != b => a,
            Tecla::Direita if !shift && a != b => b,
            Tecla::Esquerda if ctrl => self.palavra(false),
            Tecla::Direita if ctrl => self.palavra(true),
            Tecla::Esquerda => self.cursor.saturating_sub(1),
            Tecla::Direita => (self.cursor + 1).min(self.texto.len()),
            Tecla::Cima => vertical(-1),
            Tecla::Baixo => vertical(1),
            Tecla::Inicio => if ctrl { 0 } else { linhas[l].ini },
            Tecla::Fim => {
                if ctrl {
                    self.texto.len()
                } else {
                    let f = &linhas[l];
                    let quebrada = l + 1 < linhas.len() && linhas[l + 1].ini == f.fim && f.fim > f.ini;
                    if quebrada { f.fim - 1 } else { f.fim }
                }
            }
        };
        self.cursor = novo;
        if !shift {
            self.ancora = novo;
        }
    }
}

#[cfg(test)]
pub mod falsa {
    use super::*;

    /// Fonte de teste: cada letra é um bloco cheio de `pt/2` × `pt`.
    pub struct Blocos;
    impl Tipografia for Blocos {
        fn altura(&self, f: &Fonte) -> i32 {
            f.pt as i32
        }
        fn avancos(&self, f: &Fonte, s: &[char]) -> Vec<i32> {
            (1..=s.len() as i32).map(|i| i * f.pt as i32 / 2).collect()
        }
        fn mascara(&self, f: &Fonte, linhas: &[(String, i32, i32)], w: i32, h: i32) -> Vec<u8> {
            let mut m = vec![0; (w * h) as usize];
            for (s, x, y) in linhas {
                for (i, _) in s.chars().enumerate().filter(|c| c.1 != ' ') {
                    for dy in 0..f.pt as i32 {
                        for dx in 0..f.pt as i32 / 2 {
                            let (px, py) = (x + i as i32 * f.pt as i32 / 2 + dx, y + dy);
                            if px >= 0 && px < w && py >= 0 && py < h {
                                m[(py * w + px) as usize] = 255;
                            }
                        }
                    }
                }
            }
            m
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(s: &str, w: i32, a: Alinha) -> (Vec<char>, Vec<Linha>) {
        let t: Vec<char> = s.chars().collect();
        let l = quebra(&t, w, a, |c| (1..=c.len() as i32).map(|i| i * 10).collect());
        (t, l)
    }
    fn textos(s: &str, w: i32) -> Vec<String> {
        let (t, l) = q(s, w, Alinha::Esquerda);
        l.iter().map(|l| t[l.ini..l.fim].iter().collect()).collect()
    }

    #[test]
    fn quebra_nos_espacos() {
        assert_eq!(textos("abc def ghi", 70), ["abc def ", "ghi"]);
        assert_eq!(textos("abc def ghi", 60), ["abc ", "def ", "ghi"]);
        assert_eq!(textos("abcdefgh", 30), ["abc", "def", "gh"]);
        assert_eq!(textos("a\n\nb", 30), ["a", "", "b"]);
        assert_eq!(textos("", 30), [""]);
        assert_eq!(textos("a\n", 30), ["a", ""]);
        assert_eq!(textos("ab", 1), ["a", "b"]);
    }

    #[test]
    fn alinhamento() {
        assert_eq!(q("ab ", 100, Alinha::Direita).1[0].x, 80);
        assert_eq!(q("ab", 100, Alinha::Centro).1[0].x, 40);
    }

    #[test]
    fn edicao() {
        let mut e = Editor::default();
        e.insere("olá mundo\r\nfim");
        assert_eq!(e.cursor, 13);
        let l = |e: &Editor| quebra(&e.texto, 1000, Alinha::Esquerda, |c| (1..=c.len() as i32).map(|i| i * 10).collect());
        let ls = l(&e);
        e.tecla(Tecla::Cima, false, false, &ls);
        assert_eq!(e.cursor, 3);
        e.tecla(Tecla::Fim, false, false, &ls);
        assert_eq!(e.cursor, 9);
        e.tecla(Tecla::Esquerda, true, true, &ls);
        assert_eq!(e.selecionado(), "mundo");
        e.insere("vó");
        assert_eq!(e.texto.iter().collect::<String>(), "olá vó\nfim");
        e.tecla(Tecla::Apaga, false, true, &ls);
        assert_eq!(e.texto.iter().collect::<String>(), "olá \nfim");
        e.seleciona_tudo();
        e.tecla(Tecla::Deleta, false, false, &ls);
        assert!(e.texto.is_empty());
        e.tecla(Tecla::Apaga, false, false, &l(&e));
        e.tecla(Tecla::Deleta, false, false, &l(&e));
        assert_eq!((e.cursor, e.ancora), (0, 0));
    }

    #[test]
    fn clique_no_fim_de_linha_quebrada_fica_na_linha() {
        let (t, l) = q("abc def", 40, Alinha::Esquerda);
        assert_eq!(l.len(), 2);
        assert_eq!(Editor::em_x(&l, 0, 999, &t), 3);
        assert_eq!(Editor::em_x(&l, 1, 999, &t), 7);
        assert_eq!(Editor::em_x(&l, 1, 0, &t), 4);
    }
}
