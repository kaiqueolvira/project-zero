//! A ordem das línguas em que um programa procura textos e recursos. Requisitos em `specs/A06/SPEC.md`.

use super::idiomas::{idiomas, Idioma, Tela, SEM_CODIGO};

/// Quantas línguas um programa pode pedir.
const MAIS: usize = 5;
pub const INGLES: &str = "en-US";
const SEM_IDIOMA: u32 = 0x7f;

/// Medido: as que não são de letras latinas, ou não têm página antiga, e que mesmo assim não são complexas.
const NAO_COMPLEXAS: [&str; 32] = [
    "az-Cyrl-AZ",
    "ba-RU",
    "be-BY",
    "bg-BG",
    "bs-Cyrl-BA",
    "el-GR",
    "hy-AM",
    "ja-JP",
    "ka-GE",
    "kk-KZ",
    "ko-KR",
    "ky-KG",
    "mi-NZ",
    "mk-MK",
    "mn-MN",
    "mn-Mong-CN",
    "mn-Mong-MN",
    "mt-MT",
    "ru-RU",
    "sah-RU",
    "sr-Cyrl-BA",
    "sr-Cyrl-ME",
    "sr-Cyrl-RS",
    "tg-Cyrl-TJ",
    "tt-RU",
    "uk-UA",
    "uz-Cyrl-UZ",
    "zh-CN",
    "zh-HK",
    "zh-MO",
    "zh-SG",
    "zh-TW",
];

/// Que línguas o terminal não sabe mostrar.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum Tirar {
    #[default]
    Nenhuma,
    Todas,
    /// Só as de escrita complexa, como o árabe.
    Complexas,
}

/// Troca por outras as línguas que o terminal não sabe mostrar.
#[derive(Clone, Copy, PartialEq, Default)]
pub struct Filtro {
    pub tirar: Tirar,
    /// A página do terminal; a língua que entra tem de servir nela, ou entra o inglês. Sem página, qualquer uma serve.
    pub pagina: Option<u32>,
}

/// Que línguas uma lista junta.
#[derive(Clone, Copy, Default)]
pub struct Quais {
    pub so_da_thread: bool,
    /// Põe depois de cada uma a língua sem lugar.
    pub com_as_de_cima: bool,
    pub com_a_do_sistema: bool,
}

/// Uma língua que serve para textos. Nada, se o nome é desconhecido; vazio, se é o sem idioma.
pub fn do_nome(nome: &str) -> Option<&'static str> {
    let idioma = idiomas().procurar(nome).filter(|i| !i.inventado())?;
    // As ordens alternativas são a mesma língua.
    let codigo = idioma.codigo(true);
    if codigo > 0xffff {
        do_codigo(codigo as u16)
    } else {
        Some(idioma.nome_da_base())
    }
}

pub fn do_codigo(codigo: u16) -> Option<&'static str> {
    if u32::from(codigo) == SEM_IDIOMA {
        return Some("");
    }
    let idioma = idiomas().do_codigo(u32::from(codigo), true)?;
    Some(idioma.nome_da_base())
}

pub fn codigo(lingua: &str) -> u16 {
    idiomas().do_nome(lingua).codigo(true) as u16
}

/// Junta os pedidos bons: os cinco primeiros, sem repetir.
pub fn arrumar(pedidas: impl Iterator<Item = &'static str>) -> Vec<&'static str> {
    sem_repetir(pedidas.take(MAIS))
}

fn sem_repetir(linguas: impl Iterator<Item = &'static str>) -> Vec<&'static str> {
    let mut todas = Vec::new();
    for l in linguas {
        if !todas.contains(&l) {
            todas.push(l);
        }
    }
    todas
}

fn de_cima(lingua: &'static str) -> Vec<&'static str> {
    const NOME_DE_CIMA: u32 = 0x6d;
    let mut idioma = idiomas().do_nome(lingua);
    let mut achadas = Vec::new();
    // Medido: uma língua sem código entra, mas não traz a de cima.
    while idioma.codigo(true) != SEM_CODIGO {
        let acima = idioma.dado(NOME_DE_CIMA, false, Tela::Ingles);
        let acima = String::from_utf16_lossy(&acima.unwrap_or_default());
        if acima.is_empty() {
            break;
        }
        idioma = idiomas().do_nome(&acima);
        achadas.push(idioma.nome_da_base());
    }
    achadas
}

fn usa_a_pagina(idioma: &Idioma, pagina: u32) -> bool {
    const PAGINA_DO_SISTEMA: u32 = 0x1004;
    let suas = [PAGINA_ANTIGA, PAGINA_DO_SISTEMA];
    suas.iter().any(|t| idioma.numero(*t) == Some(pagina))
}

const PAGINA_ANTIGA: u32 = 0xb;

/// Medido: só letras latinas (e o javanês), e com página de código antiga que não seja a do vietnamita.
fn serve_no_terminal(idioma: &Idioma) -> bool {
    const ESCRITAS: u32 = 0x6c;
    let escritas = idioma.dado(ESCRITAS, false, Tela::Ingles);
    let escritas = String::from_utf16_lossy(&escritas.unwrap_or_default());
    let mostra = matches!(escritas.as_str(), "Latn;" | "Java;");
    mostra && !matches!(idioma.numero(PAGINA_ANTIGA), Some(1 | 1258))
}

impl Filtro {
    /// A língua que entra no lugar desta, se ela não servir.
    fn trocar(self, lingua: &'static str) -> Option<&'static str> {
        const DO_TERMINAL: u32 = 0x6e;
        let idioma = idiomas().do_nome(lingua);
        let serve = self.tirar == Tirar::Nenhuma
            || serve_no_terminal(&idioma)
            || self.tirar == Tirar::Complexas && NAO_COMPLEXAS.contains(&lingua);
        if serve {
            return None;
        }
        let outra = idioma.dado(DO_TERMINAL, false, Tela::Ingles);
        let outra = String::from_utf16_lossy(&outra.unwrap_or_default());
        let outra = idiomas().do_nome(&outra);
        let vale = outra.nome_da_base() != "en" && serve_no_terminal(&outra);
        let vale = vale && self.pagina.is_none_or(|p| usa_a_pagina(&outra, p));
        Some(if vale { outra.nome_da_base() } else { INGLES })
    }
}

/// As línguas pedidas pela thread e pelo processo, e a da pessoa.
#[derive(Clone, Copy)]
pub struct Linguas<'a> {
    pub thread: &'a [&'static str],
    pub processo: &'a [&'static str],
    pub pessoa: &'static str,
    pub filtro: Filtro,
}

impl Linguas<'_> {
    /// Medido: primeiro o que a thread e o processo pediram, depois a da pessoa e a do sistema, e por último as que
    /// entraram no lugar de outras. A da pessoa traz sempre junto as de cima, onde quer que apareça.
    pub fn lista(&self, quais: Quais) -> Vec<&'static str> {
        let processo = if quais.so_da_thread {
            &[]
        } else {
            self.processo
        };
        let pedidas = || self.thread.iter().chain(processo).copied();
        let boas = pedidas().filter(|l| !l.is_empty() && self.filtro.trocar(l).is_none());
        let trocas = pedidas().filter(|l| !l.is_empty());
        let trocas = trocas.filter_map(|l| self.filtro.trocar(l));
        let mut todas: Vec<&str> = boas.collect();
        if !quais.so_da_thread {
            todas.push(self.pessoa);
            todas.extend(quais.com_a_do_sistema.then_some(INGLES));
        }
        todas.extend(trocas);
        sem_repetir(todas.into_iter().flat_map(|l| {
            let abre = quais.com_as_de_cima || l == self.pessoa && !quais.so_da_thread;
            let acima = if abre { de_cima(l) } else { Vec::new() };
            std::iter::once(l).chain(acima)
        }))
    }

    /// A língua dos nossos textos: a primeira da lista que tivermos. Só há português do Brasil e inglês dos Estados
    /// Unidos, mas a pessoa que usa outro português também recebe o nosso.
    pub fn tela(&self) -> Tela {
        let quais = Quais {
            com_as_de_cima: true,
            com_a_do_sistema: true,
            ..Quais::default()
        };
        let da_pessoa = |l: &str| l == self.pessoa && l.split('-').next() == Some("pt");
        for l in self.lista(quais) {
            if l == "pt-BR" || da_pessoa(l) {
                return Tela::Portugues;
            }
            if l == INGLES {
                return Tela::Ingles;
            }
        }
        Tela::Ingles
    }
}

/// As línguas instaladas: a da pessoa e o inglês.
pub fn instaladas(pessoa: &'static str) -> Vec<&'static str> {
    sem_repetir([pessoa, INGLES].into_iter())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn listas() {
        let lista = |thread: &[&'static str], processo: &[&'static str], tirar, quais| {
            let filtro = Filtro {
                tirar,
                pagina: None,
            };
            Linguas {
                thread,
                processo,
                pessoa: "pt-BR",
                filtro,
            }
            .lista(quais)
            .join(" ")
        };
        let tudo = Quais {
            com_as_de_cima: true,
            com_a_do_sistema: true,
            ..Quais::default()
        };
        let sistema = Quais {
            com_a_do_sistema: true,
            ..Quais::default()
        };
        assert_eq!(
            lista(&["zh-TW"], &[], Tirar::Nenhuma, tudo),
            "zh-TW zh-Hant zh pt-BR pt en-US en"
        );
        assert_eq!(
            lista(&["en-US", "pt-BR"], &["fr-FR"], Tirar::Nenhuma, sistema),
            "en-US pt-BR pt fr-FR"
        );
        assert_eq!(
            lista(&["ja-JP", "ar-DZ"], &["fr-FR"], Tirar::Todas, sistema),
            "fr-FR pt-BR pt en-US fr"
        );
        assert_eq!(
            lista(&["ja-JP", "ar-SA"], &[], Tirar::Complexas, sistema),
            "ja-JP pt-BR pt en-US"
        );
    }

    #[test]
    fn nomes() {
        assert_eq!(do_nome("ja-JP_radstr"), Some("ja-JP"));
        assert_eq!(do_nome("es-ES_tradnl"), Some("es-ES_tradnl"));
        assert_eq!(do_nome("prs"), Some("fa"));
        assert_eq!(do_nome("xx-XX"), None);
        assert!(NAO_COMPLEXAS.iter().all(|n| do_nome(n) == Some(*n)));
    }
}
