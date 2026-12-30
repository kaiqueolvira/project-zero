//! Sites sugeridos. Todos responderam em 24/12/2026. Só os marcados com `true` começam ligados.

pub const CATEGORIAS: [&str; 9] = ["Geral", "Brasil", "Mundo", "Economia", "Tecnologia", "Ciência e saúde", "Esportes", "Cultura", "Outros"];

pub struct Sugestao {
    pub nome: &'static str,
    pub url: &'static str,
    pub categoria: &'static str,
    pub ligado: bool,
}

const fn s(nome: &'static str, categoria: &'static str, ligado: bool, url: &'static str) -> Sugestao {
    Sugestao { nome, url, categoria, ligado }
}

pub static SUGESTOES: &[Sugestao] = &[
    s("Agência Brasil", "Geral", true, "https://agenciabrasil.ebc.com.br/rss/ultimasnoticias/feed.xml"),
    s("g1", "Geral", true, "https://g1.globo.com/rss/g1/"),
    s("Folha: em cima da hora", "Geral", true, "https://feeds.folha.uol.com.br/emcimadahora/rss091.xml"),
    s("UOL Notícias", "Geral", false, "https://rss.uol.com.br/feed/noticias.xml"),
    s("CNN Brasil", "Geral", false, "https://www.cnnbrasil.com.br/feed/"),
    s("Metrópoles", "Geral", false, "https://www.metropoles.com/feed"),
    s("Nexo Jornal", "Geral", false, "https://www.nexojornal.com.br/rss.xml"),
    s("Poder360", "Brasil", false, "https://www.poder360.com.br/feed/"),
    s("Gazeta do Povo: República", "Brasil", false, "https://www.gazetadopovo.com.br/feed/rss/republica.xml"),
    s("CartaCapital", "Brasil", false, "https://www.cartacapital.com.br/feed/"),
    s("Intercept Brasil", "Brasil", false, "https://theintercept.com.br/feed/"),
    s("Câmara dos Deputados", "Brasil", false, "https://www.camara.leg.br/noticias/rss/ultimas-noticias"),
    s("Senado Federal", "Brasil", false, "https://www12.senado.leg.br/noticias/feed/todasnoticias/RSS"),
    s("BBC News Brasil", "Mundo", true, "https://feeds.bbci.co.uk/portuguese/rss.xml"),
    s("g1 Mundo", "Mundo", false, "https://g1.globo.com/rss/g1/mundo/"),
    s("Folha: Mundo", "Mundo", false, "https://feeds.folha.uol.com.br/mundo/rss091.xml"),
    s("InfoMoney", "Economia", true, "https://www.infomoney.com.br/feed/"),
    s("g1 Economia", "Economia", false, "https://g1.globo.com/rss/g1/economia/"),
    s("Agência Brasil: Economia", "Economia", false, "https://agenciabrasil.ebc.com.br/rss/economia/feed.xml"),
    s("Folha: Mercado", "Economia", false, "https://feeds.folha.uol.com.br/mercado/rss091.xml"),
    s("Tecnoblog", "Tecnologia", true, "https://tecnoblog.net/feed/"),
    s("Canaltech", "Tecnologia", false, "https://canaltech.com.br/rss/"),
    s("Olhar Digital", "Tecnologia", false, "https://olhardigital.com.br/feed/"),
    s("g1 Tecnologia", "Tecnologia", false, "https://g1.globo.com/rss/g1/tecnologia/"),
    s("Jornal da USP", "Ciência e saúde", true, "https://jornal.usp.br/feed/"),
    s("g1 Ciência e Saúde", "Ciência e saúde", false, "https://g1.globo.com/rss/g1/ciencia-e-saude/"),
    s("Agência Brasil: Saúde", "Ciência e saúde", false, "https://agenciabrasil.ebc.com.br/rss/saude/feed.xml"),
    s("ge", "Esportes", true, "https://ge.globo.com/rss/ge/"),
    s("Agência Brasil: Esportes", "Esportes", false, "https://agenciabrasil.ebc.com.br/rss/esportes/feed.xml"),
    s("Folha: Esporte", "Esportes", false, "https://feeds.folha.uol.com.br/esporte/rss091.xml"),
    s("g1 Pop & Arte", "Cultura", false, "https://g1.globo.com/rss/g1/pop-arte/"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sugestoes_em_ordem() {
        let mut v = std::collections::HashSet::new();
        for s in SUGESTOES {
            assert!(rede::endereco_ok(s.url), "{}", s.url);
            assert!(CATEGORIAS.contains(&s.categoria) && v.insert(s.url), "{}", s.nome);
        }
        assert_eq!(SUGESTOES.iter().filter(|s| s.ligado).count(), 8);
    }

    /// Usa a internet de verdade: só à mão, com `--ignored` e sem `APPS_TESTE`.
    #[test]
    #[ignore = "usa a internet"]
    fn sugestoes_respondem_de_verdade() {
        let mut ruins = vec![];
        for s in SUGESTOES {
            match crate::pegar(s.url) {
                Ok(f) => {
                    let (n, l) = (f.itens.len(), f.itens.iter().filter(|i| !i.link.is_empty()).count());
                    let (d, r) = (f.itens.iter().filter(|i| i.data.is_some()).count(), f.itens.iter().filter(|i| !i.resumo.is_empty()).count());
                    println!("{:<28} {n:>3} itens, {l} com link, {d} com data, {r} com resumo", s.nome);
                    if n == 0 || l < n || d < n {
                        ruins.push(s.nome);
                    }
                }
                Err(m) => {
                    println!("{:<28} {m}", s.nome);
                    ruins.push(s.nome);
                }
            }
        }
        assert!(ruins.is_empty(), "{ruins:?}");
    }
}
