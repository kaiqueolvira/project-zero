//! Uma tela inventada para os testes: nenhum programa de verdade é lido.

use crate::comandos::Alvo;
use crate::fala::*;
use crate::mundo::*;
use std::cell::Cell;

struct No {
    pai: usize,
    item: Item,
    cel: Option<(i32, i32)>,
}

pub struct Demo {
    nos: Vec<No>,
    foco: Cell<usize>,
}

impl Default for Demo {
    fn default() -> Self {
        let mut d = Demo { nos: vec![], foco: Cell::new(0) };
        let i = |nome: &str, tipo: i32| Item { nome: nome.into(), tipo, ligado: true, ..Default::default() };
        let j = d.por(0, i("Correio de exemplo", JANELA));
        let nav = d.por(j, Item { marco: "navegação".into(), ..i("Pastas", GRUPO) });
        let l = d.por(nav, i("Pastas", LISTA));
        for (k, n) in ["Entrada", "Enviados", "Rascunhos"].iter().enumerate() {
            d.por(l, Item { posicao: Some((k as i32 + 1, 3)), selecionavel: true, selecionado: k == 0, focavel: true, ..i(n, ITEM_LISTA) });
        }
        let doc = d.por(j, Item { marco: "principal".into(), focavel: true, ..i("Mensagem", DOCUMENTO) });
        d.por(doc, Item { titulo: 1, ..i("Reunião de quinta", TEXTO) });
        d.por(doc, i("A reunião mudou para as 15h. Traga o relatório.", TEXTO));
        d.por(doc, Item { focavel: true, ..i("Ver a agenda", LINK) });
        d.por(doc, Item { titulo: 2, ..i("Convidados", TEXTO) });
        let t = d.por(doc, i("Convidados", TABELA));
        for (n, linha) in [["Nome", "Resposta"], ["Ana", "Sim"], ["Bruno", "Talvez"]].iter().enumerate() {
            for (c, x) in linha.iter().enumerate() {
                let k = d.por(t, i(x, 50029));
                d.nos[k].cel = Some((n as i32, c as i32));
            }
        }
        d.por(doc, Item { valor: "Combinado, estarei lá.".into(), focavel: true, ..i("Resposta", EDICAO) });
        d.por(doc, Item { senha: true, valor: "••••".into(), focavel: true, ..i("Código", EDICAO) });
        d.por(doc, Item { marcado: Some(Marca::Nao), focavel: true, ..i("Avisar todos", CAIXA) });
        let b = d.por(doc, Item { focavel: true, atalho: "Ctrl+Enter".into(), descricao: "Manda a resposta".into(), ..i("Enviar", BOTAO) });
        d.por(b, i("Enviar", TEXTO));
        d.por(j, i("3 mensagens novas", BARRA_STATUS));
        d.foco.set(3);
        d
    }
}

impl Demo {
    fn por(&mut self, pai: usize, mut item: Item) -> usize {
        let n = self.nos.len();
        item.ret = (40, 40 + n as i32 * 30, 300, 28);
        self.nos.push(No { pai, item, cel: None });
        n
    }
    fn filhos(&self, e: usize) -> impl Iterator<Item = usize> + '_ {
        (1..self.nos.len()).filter(move |i| self.nos[*i].pai == e)
    }
}

impl Mundo for Demo {
    type E = usize;
    fn foco(&self) -> Option<usize> {
        Some(self.foco.get())
    }
    fn janela(&self) -> Option<usize> {
        Some(0)
    }
    fn no_ponto(&self, _: i32, y: i32) -> Option<usize> {
        usize::try_from((y - 40) / 30).ok().filter(|i| *i < self.nos.len())
    }
    fn info(&self, e: &usize) -> Item {
        self.nos[*e].item.clone()
    }
    fn pai(&self, e: &usize) -> Option<usize> {
        (*e > 0).then(|| self.nos[*e].pai)
    }
    fn filho(&self, e: &usize, ultimo: bool) -> Option<usize> {
        if ultimo { self.filhos(*e).last() } else { self.filhos(*e).next() }
    }
    fn irmao(&self, e: &usize, n: i32) -> Option<usize> {
        if *e == 0 {
            return None;
        }
        let v: Vec<usize> = self.filhos(self.nos[*e].pai).collect();
        let i = v.iter().position(|x| x == e)? as i32 + n;
        v.get(usize::try_from(i).ok()?).copied()
    }
    fn igual(&self, a: &usize, b: &usize) -> bool {
        a == b
    }
    fn agir(&self, e: &usize) -> Result<String, String> {
        if self.acoes(e).is_empty() { Err("Este item não tem ação".into()) } else { Ok("Pressionado".into()) }
    }
    fn acoes(&self, e: &usize) -> Vec<&'static str> {
        match self.nos[*e].item.tipo {
            BOTAO | LINK => vec!["pressionar"],
            CAIXA => vec!["marcar"],
            ITEM_LISTA => vec!["selecionar"],
            _ => vec![],
        }
    }
    fn focar(&self, e: &usize) -> Result<(), String> {
        if !self.nos[*e].item.focavel {
            return Err("Este item não recebe o foco".into());
        }
        self.foco.set(*e);
        Ok(())
    }
    fn texto(&self, e: &usize, _: bool) -> Option<Box<dyn Texto>> {
        let i = &self.nos[*e].item;
        // Como nos programas, o texto da senha nunca é entregue.
        (i.tipo == EDICAO && !i.senha).then(|| Box::new(Solto::novo(&i.valor)) as Box<dyn Texto>)
    }
    fn selecao(&self, e: &usize) -> String {
        if self.nos[*e].item.tipo == EDICAO && !self.nos[*e].item.senha { "Combinado".into() } else { String::new() }
    }
    fn celula(&self, e: &usize) -> Option<Celula> {
        self.nos[*e].cel.map(|(linha, coluna)| Celula { linha, coluna, linhas: 3, colunas: 2 })
    }
    fn celula_em(&self, e: &usize, l: i32, c: i32) -> Option<usize> {
        let t = self.nos[*e].pai;
        self.filhos(t).find(|x| self.nos[*x].cel == Some((l, c)))
    }
    fn cabecalho(&self, e: &usize, da_linha: bool) -> Option<String> {
        let (l, c) = self.nos[*e].cel?;
        self.celula_em(e, if da_linha { l } else { 0 }, if da_linha { 0 } else { c }).map(|x| self.nos[x].item.nome.clone())
    }
    fn ligado(&self, _: &usize) -> Option<usize> {
        None
    }
    fn anotacao(&self, e: &usize) -> Option<usize> {
        self.nos[*e].item.nome.starts_with("A reunião").then(|| self.todos(&0, Alvo::Link)[0])
    }
    fn colunas(&self, e: &usize) -> Vec<(String, String)> {
        let Some((l, _)) = self.nos[*e].cel.filter(|c| c.0 > 0 && c.1 == 0) else { return vec![] };
        let nome = |l, c| self.celula_em(e, l, c).map(|x| self.nos[x].item.nome.clone()).unwrap_or_default();
        (0..2).map(|c| (nome(0, c), nome(l, c))).collect()
    }
    fn mapa(&self, _: &usize) -> Vec<(String, (i32, i32, i32, i32))> {
        self.nos.iter().skip(1).map(|n| (n.item.nome.clone(), n.item.ret)).collect()
    }
    fn todos(&self, _: &usize, alvo: Alvo) -> Vec<usize> {
        (0..self.nos.len()).filter(|i| combina(&self.nos[*i].item, alvo)).collect()
    }
}
