//! Quais notícias aparecem e com que texto (sem interface, para os testes).

use crate::dados::{Acervo, Noticia, Sites};
use chrono::{Local, TimeZone};

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Filtro {
    #[default]
    Todas,
    Salvas,
    Categoria(String),
    /// Endereço do feed.
    Site(String),
}

/// Sem maiúsculas nem acentos.
pub fn chao(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

fn passa(n: &Noticia, s: &Sites, f: &Filtro) -> bool {
    let site = s.lista.iter().find(|x| x.url == n.site);
    match f {
        Filtro::Salvas => n.salva,
        // Site desligado: só as salvas continuam aparecendo, em Salvas.
        _ if !site.is_some_and(|x| x.ligado) => false,
        Filtro::Todas => true,
        Filtro::Categoria(c) => site.is_some_and(|x| x.categoria == *c),
        Filtro::Site(u) => n.site == *u,
    }
}

/// Posições no acervo, da mais nova para a mais velha.
pub fn escolher(a: &Acervo, s: &Sites, f: &Filtro, busca: &str, nao_lidas: bool) -> Vec<usize> {
    let ps: Vec<String> = chao(busca).split_whitespace().map(String::from).collect();
    let mut v: Vec<usize> = (0..a.noticias.len())
        .filter(|&i| {
            let n = &a.noticias[i];
            if !passa(n, s, f) || (nao_lidas && n.lida) {
                return false;
            }
            if ps.is_empty() {
                return true;
            }
            let t = chao(&format!("{} {} {}", n.titulo, n.resumo, nome_do_site(s, &n.site)));
            ps.iter().all(|p| t.contains(p.as_str()))
        })
        .collect();
    // A mesma notícia em dois feeds (geral e o da editoria) aparece uma vez.
    if !matches!(f, Filtro::Site(_)) {
        let mut ja = std::collections::HashSet::new();
        v.retain(|&i| a.noticias[i].link.is_empty() || ja.insert(a.noticias[i].link.as_str()));
    }
    v
}

pub fn nao_lidas(a: &Acervo, s: &Sites, f: &Filtro) -> usize {
    escolher(a, s, f, "", true).len()
}

pub fn nome_do_site(s: &Sites, url: &str) -> String {
    let casa = || url.trim_start_matches("https://").split('/').next().unwrap_or_default().trim_start_matches("www.").to_string();
    s.lista.iter().find(|x| x.url == url).map_or_else(casa, |x| x.nome.clone())
}

/// "agora", "há 5 min", "hoje 09:30", "ontem 18:00", "20/12 07:15".
pub fn quando<T: TimeZone>(data: i64, agora: i64, fuso: &T) -> String
where
    T::Offset: std::fmt::Display,
{
    let m = (agora - data).max(0) / 60;
    if m < 1 {
        return "agora".into();
    }
    if m < 60 {
        return format!("há {m} min");
    }
    let (Some(d), Some(h)) = (fuso.timestamp_opt(data, 0).single(), fuso.timestamp_opt(agora, 0).single()) else { return String::new() };
    match (h.date_naive() - d.date_naive()).num_days() {
        0 => d.format("hoje %H:%M").to_string(),
        1 => d.format("ontem %H:%M").to_string(),
        _ => d.format("%d/%m %H:%M").to_string(),
    }
}

pub fn quando_aqui(data: i64, agora: i64) -> String {
    quando(data, agora, &Local)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dados::Site;

    fn base() -> (Acervo, Sites) {
        let site = |n: &str, c: &str, l| Site { nome: n.into(), url: format!("https://{n}.com/f"), categoria: c.into(), ligado: l };
        let n = |s: &str, t: &str, l: &str, lida, salva| Noticia { site: format!("https://{s}.com/f"), titulo: t.into(), link: l.into(), lida, salva, ..Default::default() };
        let a = Acervo {
            noticias: vec![n("a", "Eleição em São Paulo", "https://x/1", false, false), n("b", "Eleição em São Paulo", "https://x/1", false, false), n("b", "Bolsa sobe", "", true, false), n("c", "Guardada", "", true, true)],
            quando: 0,
        };
        (a, Sites { lista: vec![site("a", "Geral", true), site("b", "Economia", true), site("c", "Geral", false)], letra: 100, comecou: true })
    }

    #[test]
    fn filtros_e_busca() {
        let (a, s) = base();
        let f = |f: Filtro, b: &str, n| escolher(&a, &s, &f, b, n);
        assert_eq!(f(Filtro::Todas, "", false), [0, 2]);
        assert_eq!(f(Filtro::Todas, "sao ELEICAO", false), [0]);
        assert_eq!(f(Filtro::Todas, "", true), [0]);
        assert_eq!(f(Filtro::Salvas, "", false), [3]);
        assert_eq!(f(Filtro::Categoria("Economia".into()), "", false), [1, 2]);
        assert_eq!(f(Filtro::Site("https://b.com/f".into()), "bolsa", false), [2]);
        assert_eq!(nao_lidas(&a, &s, &Filtro::Todas), 1);
        assert_eq!(nome_do_site(&s, "https://www.sumiu.com.br/feed"), "sumiu.com.br");
    }

    #[test]
    fn tempo_em_palavras() {
        let br = chrono::FixedOffset::west_opt(3 * 3600).unwrap();
        let agora = 1_798_115_400; // 24/12/2026 09h30
        let q = |s| quando(agora - s, agora, &br);
        assert_eq!((q(0), q(-50), q(300), q(7200)), ("agora".into(), "agora".into(), "há 5 min".into(), "hoje 07:30".into()));
        assert_eq!((q(12 * 3600), q(5 * 86400)), ("ontem 21:30".into(), "19/12 09:30".into()));
    }
}
