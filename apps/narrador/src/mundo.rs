//! O que o Narrador precisa da tela, sem dizer de onde vem: programas de verdade (`uia`) ou a
//! tela inventada dos testes (`demo`).

use crate::comandos::{Alvo, Unidade};
use crate::fala::*;

pub struct Celula {
    pub linha: i32,
    pub coluna: i32,
    pub linhas: i32,
    pub colunas: i32,
}

pub trait Texto {
    /// Anda `n` unidades; `false` se já estava na ponta.
    fn andar(&mut self, u: Unidade, n: i32) -> bool;
    /// O texto da unidade onde está.
    fn ler(&self, u: Unidade) -> String;
    fn ponta(&mut self, fim: bool);
    /// Do começo até aqui.
    fn ate_aqui(&self) -> String;
    fn formato(&self) -> String;
}

pub trait Mundo {
    type E: Clone;
    fn foco(&self) -> Option<Self::E>;
    /// Janela em uso.
    fn janela(&self) -> Option<Self::E>;
    fn no_ponto(&self, x: i32, y: i32) -> Option<Self::E>;
    fn info(&self, e: &Self::E) -> Item;
    fn pai(&self, e: &Self::E) -> Option<Self::E>;
    fn filho(&self, e: &Self::E, ultimo: bool) -> Option<Self::E>;
    fn irmao(&self, e: &Self::E, n: i32) -> Option<Self::E>;
    fn igual(&self, a: &Self::E, b: &Self::E) -> bool;
    /// Faz a ação principal e diz qual foi.
    fn agir(&self, e: &Self::E) -> Result<String, String>;
    fn acoes(&self, e: &Self::E) -> Vec<&'static str>;
    fn focar(&self, e: &Self::E) -> Result<(), String>;
    /// Texto que dá para percorrer. `no_cursor`: começa no cursor de texto, se houver.
    fn texto(&self, e: &Self::E, no_cursor: bool) -> Option<Box<dyn Texto>>;
    fn selecao(&self, e: &Self::E) -> String;
    fn celula(&self, e: &Self::E) -> Option<Celula>;
    fn celula_em(&self, e: &Self::E, linha: i32, coluna: i32) -> Option<Self::E>;
    /// Nome do cabeçalho da linha ou da coluna.
    fn cabecalho(&self, e: &Self::E, da_linha: bool) -> Option<String>;
    fn ligado(&self, e: &Self::E) -> Option<Self::E>;
    /// Comentário ou outra anotação do item.
    fn anotacao(&self, e: &Self::E) -> Option<Self::E>;
    /// (coluna, valor) de uma mensagem na lista do Outlook; vazio em qualquer outro item.
    fn colunas(&self, e: &Self::E) -> Vec<(String, String)>;
    /// Nome e lugar de tudo que a janela conta, para o modo de desenvolvedor.
    fn mapa(&self, raiz: &Self::E) -> Vec<(String, (i32, i32, i32, i32))>;
    /// Todos os itens de dentro que combinam, na ordem da página. Mais rápido que andar um a um.
    fn todos(&self, raiz: &Self::E, alvo: Alvo) -> Vec<Self::E>;
}

pub fn combina(i: &Item, a: Alvo) -> bool {
    match a {
        Alvo::Titulo(n) => i.titulo > 0 && (n == 0 || i.titulo == n),
        Alvo::Link => i.tipo == LINK,
        Alvo::Marco => !i.marco.is_empty(),
        Alvo::Tabela => matches!(i.tipo, TABELA | GRADE),
        Alvo::Botao => matches!(i.tipo, BOTAO | 50031),
        Alvo::Campo => matches!(i.tipo, BOTAO | CAIXA | COMBO | EDICAO | RADIO | 50015 | 50016 | 50031),
        Alvo::Edicao => i.tipo == EDICAO,
        Alvo::Combo => i.tipo == COMBO,
        Alvo::Caixa => i.tipo == CAIXA,
        Alvo::Opcao => i.tipo == RADIO,
        Alvo::Lista => i.tipo == LISTA,
        Alvo::ItemLista => i.tipo == ITEM_LISTA,
        Alvo::Imagem => i.tipo == IMAGEM,
        Alvo::Paragrafo => i.tipo == TEXTO && i.titulo == 0 && !i.nome.trim().is_empty(),
        Alvo::NaoLink => i.tipo != LINK && i.interessa(),
    }
}

/// Um passo na ordem de leitura, sem sair da janela `raiz`.
fn passo<M: Mundo>(m: &M, e: &M::E, raiz: &M::E, frente: bool) -> Option<M::E> {
    if frente {
        if let Some(f) = m.filho(e, false) {
            return Some(f);
        }
        let mut a = e.clone();
        loop {
            if m.igual(&a, raiz) {
                return None;
            }
            if let Some(i) = m.irmao(&a, 1) {
                return Some(i);
            }
            a = m.pai(&a)?;
        }
    }
    if m.igual(e, raiz) {
        return None;
    }
    let Some(mut a) = m.irmao(e, -1) else { return m.pai(e) };
    while let Some(f) = m.filho(&a, true) {
        a = f;
    }
    Some(a)
}

/// Procura o próximo item que serve. O limite evita ficar preso em janela sem fim.
pub fn andar<M: Mundo>(m: &M, e: &M::E, raiz: &M::E, frente: bool, serve: impl Fn(&Item) -> bool) -> Option<(M::E, Item)> {
    let mut a = e.clone();
    for _ in 0..4000 {
        a = passo(m, &a, raiz, frente)?;
        let i = m.info(&a);
        if serve(&i) {
            // Um texto com o mesmo nome do botão que o contém seria dito duas vezes.
            if i.tipo == TEXTO && i.titulo == 0 && m.pai(&a).map(|p| m.info(&p)).is_some_and(|p| p.nome == i.nome && p.tipo != TEXTO && p.interessa()) {
                continue;
            }
            return Some((a, i));
        }
    }
    None
}

/// Percorre um texto comum: serve aos nomes de itens que não têm texto próprio.
pub struct Solto {
    letras: Vec<char>,
    em: usize,
}

impl Solto {
    pub fn novo(t: &str) -> Solto {
        Solto { letras: t.chars().collect(), em: 0 }
    }

    /// Começo de cada unidade.
    fn cortes(&self, u: Unidade) -> Vec<usize> {
        let c = &self.letras;
        let quebra = |i: usize| match u {
            Unidade::Letra => true,
            Unidade::Palavra => !c[i].is_whitespace() && c[i - 1].is_whitespace(),
            Unidade::Linha | Unidade::Paragrafo => c[i - 1] == '\n',
            Unidade::Frase => {
                let antes = c[..i].iter().rev().find(|x| !x.is_whitespace());
                !c[i].is_whitespace() && c[i - 1].is_whitespace() && antes.is_some_and(|x| matches!(x, '.' | '!' | '?' | '…')) || c[i - 1] == '\n'
            }
            Unidade::Pagina => false,
        };
        std::iter::once(0).chain((1..c.len()).filter(|i| quebra(*i))).collect()
    }
}

impl Texto for Solto {
    fn andar(&mut self, u: Unidade, n: i32) -> bool {
        let v = self.cortes(u);
        let aqui = v.iter().rposition(|x| *x <= self.em).unwrap_or(0) as i32;
        let vai = (aqui + n).clamp(0, v.len() as i32 - 1);
        self.em = v[vai as usize];
        vai != aqui
    }
    fn ler(&self, u: Unidade) -> String {
        let v = self.cortes(u);
        let i = v.iter().rposition(|x| *x <= self.em).unwrap_or(0);
        self.letras[v[i].min(self.letras.len())..v.get(i + 1).copied().unwrap_or(self.letras.len())].iter().collect()
    }
    fn ponta(&mut self, fim: bool) {
        self.em = if fim { self.letras.len().saturating_sub(1) } else { 0 };
    }
    fn ate_aqui(&self) -> String {
        self.letras[..self.em].iter().collect()
    }
    fn formato(&self) -> String {
        String::new()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::demo::Demo;

    #[test]
    fn anda_na_ordem_e_volta_igual() {
        let m = Demo::default();
        let raiz = m.janela().unwrap();
        let mut nomes = vec![];
        let mut e = raiz;
        while let Some((x, i)) = andar(&m, &e, &raiz, true, |i| i.interessa()) {
            nomes.push(i.nome);
            e = x;
        }
        assert!(nomes.len() > 8, "{nomes:?}");
        assert_eq!(nomes.iter().filter(|n| *n == "Enviar").count(), 1, "o texto de dentro do botão não repete");
        let mut volta = vec![nomes.last().unwrap().clone()];
        while let Some((x, i)) = andar(&m, &e, &raiz, false, |i| i.interessa()) {
            volta.push(i.nome);
            e = x;
        }
        volta.reverse();
        assert_eq!(volta[volta.len() - nomes.len()..], nomes[..]);
    }

    #[test]
    fn texto_solto_por_unidade() {
        let mut t = Solto::novo("Bom dia. Tudo bem?\nSim.");
        assert_eq!(t.ler(Unidade::Palavra), "Bom ");
        assert!(t.andar(Unidade::Palavra, 1));
        assert_eq!((t.ler(Unidade::Palavra), t.ler(Unidade::Letra)), ("dia. ".into(), "d".into()));
        assert!(t.andar(Unidade::Frase, 1));
        assert_eq!(t.ler(Unidade::Frase), "Tudo bem?\n");
        assert_eq!(t.ate_aqui(), "Bom dia. ");
        assert!(t.andar(Unidade::Linha, 1) && !t.andar(Unidade::Linha, 1));
        assert_eq!(t.ler(Unidade::Linha), "Sim.");
        let mut v = Solto::novo("");
        assert!(!v.andar(Unidade::Letra, 1));
        assert_eq!(v.ler(Unidade::Linha), "");
    }
}
