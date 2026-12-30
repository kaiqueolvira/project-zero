//! O que o app sabe de uma página além do desenho, igual para PDF e XPS: letras com caixa, links
//! e sumário. Aqui também ficam a seleção com o mouse e a busca. Só contas, sem janela.

use std::collections::HashMap;
use std::sync::OnceLock;

/// Retângulo em fração da página: x0, y0, x1, y1, de cima para baixo.
pub type Ret = [f32; 4];

#[derive(Clone, Debug, PartialEq)]
pub enum Alvo {
    /// Página e altura dentro dela (0 = topo).
    Pagina(usize, f32),
    Endereco(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub caixa: Ret,
    pub alvo: Alvo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ItemSumario {
    pub nivel: usize,
    pub titulo: String,
    pub alvo: Option<Alvo>,
    pub aberto: bool,
}

/// Endereço que pode ser oferecido à pessoa: só http, https e mailto, sem nada que engane a
/// leitura (controles, letras que parecem outras). O que não é ASCII vira `%XX`.
pub fn endereco_aceito(s: &str) -> Option<String> {
    let s = s.trim();
    if s.len() > 2000 || s.chars().any(|c| c.is_control() || c == ' ' || c == '"' || c == '\\') {
        return None;
    }
    let mut v = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_ascii() {
            v.push(c);
        } else {
            v.extend(c.encode_utf8(&mut [0; 4]).bytes().map(|b| format!("%{b:02X}")));
        }
    }
    let min = v.to_ascii_lowercase();
    let resto = |p: &str| min.strip_prefix(p).is_some_and(|r| !r.is_empty() && !r.starts_with('/'));
    // `attach` num mailto poderia anexar um arquivo do computador em algum programa de e-mail.
    (resto("http://") || resto("https://") || (resto("mailto:") && !min.contains("attach"))).then_some(v)
}

/// As letras de uma página, na ordem do arquivo. Espaços e quebras que o arquivo não tem, mas que
/// se veem na página, entram com caixa vazia.
#[derive(Clone, Debug, Default)]
pub struct Texto {
    pub letras: Vec<char>,
    pub caixas: Vec<Ret>,
    /// Letras desenhadas que o arquivo não diz quais são.
    pub sem_mapa: usize,
    /// Tamanho da página, para medir distâncias nas duas direções.
    w: f32,
    h: f32,
}

const VAZIA: Ret = [0.; 4];

impl Texto {
    pub fn novo(w: f32, h: f32) -> Texto {
        Texto { w: w.max(1.), h: h.max(1.), ..Default::default() }
    }
    pub fn poe(&mut self, c: char, r: Ret) {
        self.letras.push(c);
        self.caixas.push(r);
    }
    /// Espaço ou quebra que a página mostra e o arquivo não escreve.
    pub fn quebra(&mut self, c: char) {
        match self.letras.last() {
            None | Some('\n') => {}
            Some(' ') if c == ' ' => {}
            Some(' ') if self.caixas.last() == Some(&VAZIA) => {
                if let Some(u) = self.letras.last_mut() {
                    *u = c;
                }
            }
            _ => self.poe(c, VAZIA),
        }
    }
    pub fn tem_letras(&self) -> bool {
        self.letras.iter().any(|c| !c.is_whitespace())
    }
    fn caixa(&self, i: usize) -> Option<&Ret> {
        self.caixas.get(i).filter(|r| r[2] > r[0] || r[3] > r[1])
    }

    /// Entre quais letras está o ponto (0 = antes da primeira). `None` sem texto nenhum.
    pub fn posicao(&self, x: f32, y: f32) -> Option<usize> {
        let (i, _) = self.perto(x, y)?;
        let r = self.caixa(i)?;
        // Numa letra em pé, a metade decide; numa linha vertical, a altura.
        let depois = if self.deitada(i) { x > (r[0] + r[2]) / 2. } else { y > (r[1] + r[3]) / 2. };
        Some(i + depois as usize)
    }
    /// A letra mais próxima e a distância até ela, em pontos. A linha pesa mais que a coluna.
    fn perto(&self, x: f32, y: f32) -> Option<(usize, f32)> {
        let mut m: Option<(usize, f32, f32)> = None;
        for i in 0..self.letras.len() {
            let Some(r) = self.caixa(i) else { continue };
            let d = |v: f32, a: f32, b: f32, t: f32| (a - v).max(v - b).max(0.) * t;
            let (dx, dy) = (d(x, r[0], r[2], self.w), d(y, r[1], r[3], self.h));
            let peso = dx + dy * 6.;
            if m.is_none_or(|m| peso < m.1) {
                m = Some((i, peso, dx.hypot(dy)));
            }
        }
        m.map(|m| (m.0, m.2))
    }
    /// O ponto está em cima de texto (para o cursor em I).
    pub fn sobre(&self, x: f32, y: f32) -> bool {
        self.perto(x, y).is_some_and(|(_, d)| d < 3.)
    }
    /// A linha desta letra corre na horizontal da tela.
    fn deitada(&self, i: usize) -> bool {
        let viz = [i.checked_sub(1), i.checked_add(1)];
        let (Some(a), Some(b)) = (self.caixa(i), viz.into_iter().flatten().find_map(|j| self.caixa(j))) else { return true };
        (a[0] - b[0]).abs() * self.w >= (a[1] - b[1]).abs() * self.h
    }

    /// A palavra (ou o sinal) em volta de uma posição.
    pub fn palavra(&self, x: f32, y: f32) -> Option<(usize, usize)> {
        let (i, _) = self.perto(x, y)?;
        let classe = |c: char| if c.is_alphanumeric() || c == '_' { 0 } else if c.is_whitespace() { 1 } else { 2 };
        let k = classe(*self.letras.get(i)?);
        let igual = |j: usize| self.letras.get(j).is_some_and(|c| classe(*c) == k && *c != '\n');
        let (mut a, mut b) = (i, i + 1);
        while a > 0 && igual(a - 1) && k != 2 {
            a -= 1;
        }
        while igual(b) && k != 2 {
            b += 1;
        }
        Some((a, b))
    }
    pub fn linha(&self, x: f32, y: f32) -> Option<(usize, usize)> {
        let (i, _) = self.perto(x, y)?;
        let a = self.letras.get(..i)?.iter().rposition(|c| *c == '\n').map_or(0, |p| p + 1);
        let b = self.letras.get(i..)?.iter().position(|c| *c == '\n').map_or(self.letras.len(), |p| i + p);
        Some((a, b))
    }

    pub fn trecho(&self, a: usize, b: usize) -> String {
        let b = b.min(self.letras.len());
        self.letras.get(a.min(b)..b).unwrap_or(&[]).iter().collect()
    }

    /// Os retângulos que cobrem um trecho: letras vizinhas da mesma linha viram um só.
    pub fn retangulos(&self, a: usize, b: usize) -> Vec<Ret> {
        let mut v: Vec<Ret> = vec![];
        let mut nova = true;
        for i in a..b.min(self.letras.len()) {
            if self.letras.get(i) == Some(&'\n') {
                nova = true;
                continue;
            }
            let Some(r) = self.caixa(i) else { continue };
            let junta = |u: &Ret| {
                // Mesma faixa numa das direções e perto na outra.
                let faixa = |p: usize| (u[p + 2].min(r[p + 2]) - u[p].max(r[p])) > 0.5 * (r[p + 2] - r[p]).min(u[p + 2] - u[p]);
                let vao = |p: usize| r[p].max(u[p]) - r[p + 2].min(u[p + 2]);
                (faixa(1) && vao(0) * self.w < 6. * (r[3] - r[1]) * self.h) || (faixa(0) && vao(1) * self.h < 1.)
            };
            match v.last_mut() {
                Some(u) if !nova && junta(u) => *u = [u[0].min(r[0]), u[1].min(r[1]), u[2].max(r[2]), u[3].max(r[3])],
                _ => v.push(*r),
            }
            nova = false;
        }
        v
    }
}

// ------------------------------------------------------------ busca

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Opcoes {
    /// Maiúsculas e acentos têm de ser iguais aos digitados.
    pub exata: bool,
    pub inteira: bool,
}

/// Letra sem acento, minúscula e separada (`ﬁ` vira `f` + `i`), com as tabelas do Windows.
fn dobra(c: char, saida: &mut impl FnMut(char)) {
    if c.is_ascii() {
        saida(c.to_ascii_lowercase());
        return;
    }
    static T: OnceLock<HashMap<char, Vec<char>>> = OnceLock::new();
    let t = T.get_or_init(|| {
        use windows::Win32::Globalization::{NormalizationKD, NormalizeString};
        // Latim com acentos, ligaduras, formas largas, grego e cirílico com acento.
        let faixas = [0xA0..=0x24F, 0x370..=0x45F, 0x1E00..=0x1FFF, 0x2000..=0x206F, 0xFB00..=0xFB06, 0xFF01..=0xFF5E];
        let mut t = HashMap::new();
        for k in faixas.into_iter().flatten() {
            let Some(c) = char::from_u32(k) else { continue };
            let mut u = [0u16; 2];
            let mut s = [0u16; 32];
            let n = unsafe { NormalizeString(NormalizationKD, c.encode_utf16(&mut u), Some(&mut s)) };
            let d = String::from_utf16_lossy(s.get(..n.clamp(0, 32) as usize).unwrap_or(&[]));
            let d = if d.is_empty() { c.to_string() } else { d };
            let v: Vec<char> = d.chars().filter(|c| !(0x300..=0x36F).contains(&(*c as u32))).flat_map(char::to_lowercase).collect();
            if v != [c] {
                t.insert(c, v);
            }
        }
        // Traços e aspas do editor de texto valem pelos do teclado.
        for (a, b) in [('‐', '-'), ('‑', '-'), ('–', '-'), ('—', '-'), ('‘', '\''), ('’', '\''), ('“', '"'), ('”', '"')] {
            t.insert(a, vec![b]);
        }
        t
    });
    match t.get(&c) {
        Some(v) => v.iter().for_each(|c| saida(*c)),
        None if (0x300..=0x36F).contains(&(c as u32)) || c == '\u{AD}' || c == '\u{200B}' => {}
        None => c.to_lowercase().for_each(saida),
    }
}

/// O texto preparado para comparar e, para cada letra dele, de qual letra original veio.
fn prepara(s: impl Iterator<Item = char>, exata: bool) -> (Vec<char>, Vec<usize>) {
    let (mut v, mut de) = (vec![], vec![]);
    for (i, c) in s.enumerate() {
        if c.is_whitespace() {
            if v.last() != Some(&' ') {
                v.push(' ');
                de.push(i);
            }
        } else if exata {
            v.push(c);
            de.push(i);
        } else {
            dobra(c, &mut |d| {
                v.push(if d.is_whitespace() { ' ' } else { d });
                de.push(i);
            });
        }
    }
    (v, de)
}

/// O que a pessoa digitou, pronto para comparar.
#[derive(Clone, Debug)]
pub struct Procura {
    alvo: Vec<char>,
    op: Opcoes,
}

impl Procura {
    pub fn nova(s: &str, op: Opcoes) -> Option<Procura> {
        let (alvo, _) = prepara(s.trim().chars().take(500), op.exata);
        (!alvo.is_empty()).then_some(Procura { alvo, op })
    }
    /// Trechos achados numa página, em ordem, sem se sobrepor.
    pub fn acha(&self, t: &Texto) -> Vec<(usize, usize)> {
        let (v, de) = prepara(t.letras.iter().copied(), self.op.exata);
        let n = self.alvo.len();
        let mut r = vec![];
        let mut i = 0;
        while i + n <= v.len() {
            let letra = |j: usize| v.get(j).is_some_and(|c| c.is_alphanumeric());
            let serve = v[i] == self.alvo[0]
                && v[i..i + n] == self.alvo[..]
                && (!self.op.inteira || !((i > 0 && letra(i - 1) && letra(i)) || (letra(i + n) && letra(i + n - 1))));
            if serve {
                r.push((de[i], de[i + n - 1] + 1));
                i += n;
            } else {
                i += 1;
            }
        }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Texto inventado: cada letra tem 10 × 20 pt numa página de 1000 × 1000.
    fn pagina(s: &str) -> Texto {
        let mut t = Texto::novo(1000., 1000.);
        let (mut x, mut y) = (0., 0.);
        for c in s.chars() {
            if c == '\n' {
                t.quebra('\n');
                (x, y) = (0., y + 0.03);
            } else {
                t.poe(c, [x, y, x + 0.01, y + 0.02]);
                x += 0.01;
            }
        }
        t
    }
    fn busca(t: &str, q: &str, op: Opcoes) -> Vec<String> {
        let t = pagina(t);
        Procura::nova(q, op).map(|p| p.acha(&t).iter().map(|(a, b)| t.trecho(*a, *b)).collect()).unwrap_or_default()
    }

    #[test]
    fn busca_ignora_acento_maiuscula_e_quebra() {
        let n = Opcoes::default();
        assert_eq!(busca("Ação e AÇÃO, acao.", "acao", n), ["Ação", "AÇÃO", "acao"]);
        assert_eq!(busca("uma of\u{FB01}cina", "OFFICINA", n), ["of\u{FB01}cina"]);
        assert_eq!(busca("duas\npalavras", "duas palavras", n), ["duas\npalavras"]);
        assert_eq!(busca("a\u{301}gua", "água", n), ["a\u{301}gua"]);
        assert_eq!(busca("aaaa", "aa", n).len(), 2);
        assert_eq!(busca("um “dito” – aqui", "\"dito\" - a", n).len(), 1);
        assert!(busca("abc", "   ", n).is_empty() && busca("", "a", n).is_empty());
    }
    #[test]
    fn opcoes_da_busca() {
        let t = "Casa casa casarão";
        assert_eq!(busca(t, "casa", Opcoes { exata: true, inteira: false }).len(), 2);
        assert_eq!(busca(t, "casa", Opcoes { exata: false, inteira: true }), ["Casa", "casa"]);
        assert_eq!(busca(t, "casa", Opcoes::default()).len(), 3);
    }

    #[test]
    fn mouse_no_texto() {
        let t = pagina("Olá mundo\nfim aqui");
        assert_eq!(t.posicao(0.001, 0.01), Some(0));
        assert_eq!(t.posicao(0.009, 0.01), Some(1));
        assert_eq!(t.posicao(0.9, 0.01), Some(9)); // depois do fim da linha
        assert_eq!(t.posicao(0.5, 0.9), Some(18)); // abaixo de tudo
        let (a, b) = t.palavra(0.055, 0.01).unwrap();
        assert_eq!(t.trecho(a, b), "mundo");
        let (a, b) = t.linha(0.0, 0.04).unwrap();
        assert_eq!(t.trecho(a, b), "fim aqui");
        assert!(t.sobre(0.02, 0.01) && !t.sobre(0.5, 0.01));
        assert_eq!(pagina("").posicao(0., 0.), None);
    }
    #[test]
    fn realce_por_linha() {
        let t = pagina("ab cd\nef");
        let r = t.retangulos(0, t.letras.len());
        assert_eq!(r.len(), 2);
        assert!((r[0][2] - 0.05).abs() < 1e-5 && (r[1][2] - 0.02).abs() < 1e-5);
        assert_eq!(t.retangulos(1, 4).len(), 1);
        assert!(t.retangulos(5, 5).is_empty() && t.retangulos(50, 90).is_empty());
    }

    #[test]
    fn enderecos() {
        let e = |s: &str| endereco_aceito(s);
        assert_eq!(e(" https://exemplo.org/a?b=1 ").as_deref(), Some("https://exemplo.org/a?b=1"));
        assert_eq!(e("http://exemplо.org").as_deref(), Some("http://exempl%D0%BE.org"));
        assert!(e("mailto:a@b.c").is_some() && e("mailto:a@b.c?attach=C:/x").is_none());
        for ruim in ["javascript:alert(1)", "file:///C:/x", "\\\\pc\\x", "http://", "http:///x", "calc.exe", "ms-settings:", "http://a\u{202E}b c", "https://a\nb", ""] {
            assert!(e(ruim).is_none(), "{ruim}");
        }
    }
}
