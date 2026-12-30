//! Emojis do painel: grupos, nomes em português e a busca. A lista fica dentro do programa.

use crate::previsao::chao;
use std::sync::OnceLock;

pub struct Emoji {
    pub c: char,
    pub nome: &'static str,
    grupo: usize,
    /// Nome sem acento, para a busca.
    chao: String,
}

struct Tabela {
    grupos: Vec<&'static str>,
    itens: Vec<Emoji>,
}

fn tabela() -> &'static Tabela {
    static T: OnceLock<Tabela> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = Tabela { grupos: vec![], itens: vec![] };
        for l in include_str!("emojis.txt").lines() {
            if let Some(g) = l.strip_prefix('#') {
                t.grupos.push(g);
            } else if let Some((c, nome)) = l.split_once(' ')
                && let Some(c) = c.chars().next()
            {
                t.itens.push(Emoji { c, nome, grupo: t.grupos.len().saturating_sub(1), chao: chao(nome) });
            }
        }
        t
    })
}

pub fn todos() -> &'static [Emoji] {
    &tabela().itens
}
pub fn grupos() -> &'static [&'static str] {
    &tabela().grupos
}

/// Posições dos emojis de um grupo ou, com busca, dos que têm todas as palavras escritas
/// (primeiro os que começam por elas).
pub fn achar(busca: &str, grupo: usize) -> Vec<usize> {
    let b = chao(busca);
    let ps: Vec<&str> = b.split_whitespace().collect();
    if ps.is_empty() {
        return (0..todos().len()).filter(|i| todos()[*i].grupo == grupo).collect();
    }
    let comeca = |e: &Emoji, p: &str| e.chao.split(' ').any(|n| n.starts_with(p));
    let mut v: Vec<(usize, usize)> = todos()
        .iter()
        .enumerate()
        .filter(|(_, e)| ps.iter().all(|p| comeca(e, p) || (p.len() > 2 && e.chao.contains(p))))
        .map(|(i, e)| (if e.chao.starts_with(ps[0]) { 0 } else if comeca(e, ps[0]) { 1 } else { 2 }, i))
        .collect();
    v.sort();
    v.into_iter().map(|(_, i)| i).collect()
}

/// O que vai para o programa: os desenhos que têm versão em preto pedem a colorida.
pub fn escrito(c: char) -> String {
    const PEDEM: &str = "👁🕷🌶🏎🏍🗺🏖🏝🏕🖥🖨🖱🕯🛏🗑🌧";
    if (c as u32) < 0x1F000 || PEDEM.contains(c) { format!("{c}\u{FE0F}") } else { c.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn busca_em_portugues() {
        assert_eq!(grupos().len(), 7);
        assert!(todos().len() > 480);
        let nomes = |b: &str| achar(b, 0).into_iter().map(|i| todos()[i].c).collect::<String>();
        assert!(nomes("coração").starts_with('❤') && nomes("coracao") == nomes("Coração"));
        assert_eq!(nomes("coração azul"), "💙");
        assert!(nomes("cafe").starts_with('☕'));
        assert!(nomes("obrig").contains('🙏'));
        assert_eq!(nomes("xyzw"), "");
        // Sem busca vale o grupo, e nenhum fica vazio.
        assert!((0..grupos().len()).all(|g| achar(" ", g).len() > 30));
        assert_eq!(escrito('❤'), "❤\u{FE0F}");
        assert_eq!(escrito('😀'), "😀");
    }

    #[test]
    fn sem_repetido() {
        let mut v: Vec<char> = todos().iter().map(|e| e.c).collect();
        let n = v.len();
        v.sort();
        v.dedup();
        assert_eq!(v.len(), n);
    }
}
