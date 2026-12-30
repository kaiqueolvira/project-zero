//! Portas de conclusão (specs K05 e K06): uma fila onde chegam avisos de pedidos terminados e de
//! jobs, e de onde várias threads os tiram.

use super::*;

/// Avisos que uma porta guarda. Passando disso, os novos são recusados.
pub const MAXIMO_CONCLUSOES: usize = 4096;
/// Direito de pôr e tirar avisos.
pub const MUDAR_PORTA: u32 = 2;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Conclusao {
    /// Número escolhido por quem ligou o arquivo ou o job à porta.
    pub chave: u64,
    pub bytes: u32,
    /// Código do Windows; zero é sucesso.
    pub erro: u32,
    /// Endereço do pedido ou, nos avisos de job, o número do processo.
    pub onde: u64,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Conclusoes {
    /// Com o job, nos avisos de que ele ficou vazio.
    chegaram: VecDeque<(Conclusao, Option<Id>)>,
    /// Threads que podem rodar ao mesmo tempo com avisos desta porta; zero é uma por processador.
    maximo: u32,
}

impl Tipo {
    pub fn porta_de_conclusao(maximo: u32) -> Self {
        Tipo::Conclusao(Box::new(Conclusoes { chegaram: VecDeque::new(), maximo }))
    }
}

impl Estado {
    /// Objeto de um handle de porta que tem direito de mudá-la.
    pub fn para_porta(&self, processo: Id, handle: u32) -> Result<Id, Erro> {
        let h = self.handle(processo, handle)?;
        if !matches!(self.tipo(h.objeto), Some(Tipo::Conclusao(_))) {
            return Err(Erro::TipoErrado);
        }
        if h.acesso & MUDAR_PORTA == 0 { Err(Erro::AcessoNegado) } else { Ok(h.objeto) }
    }

    /// Põe um aviso no fim da fila.
    pub fn postar(&mut self, porta: Id, c: Conclusao) -> Result<(), Erro> {
        let r = self.por_conclusao(porta, c, None);
        self.concluir();
        r
    }

    pub(super) fn por_conclusao(&mut self, porta: Id, c: Conclusao, vazio: Option<Id>) -> Result<(), Erro> {
        let o = self.objetos.get_mut(&porta).ok_or(Erro::HandleInvalido)?;
        let Tipo::Conclusao(f) = &mut o.tipo else { return Err(Erro::TipoErrado) };
        // Sem handles, ninguém mais pode ler.
        if o.handles == 0 {
            return Err(Erro::HandleInvalido);
        }
        if f.chegaram.len() >= MAXIMO_CONCLUSOES {
            return Err(Erro::Limite);
        }
        f.chegaram.push_back((c, vazio));
        self.despertar(porta);
        Ok(())
    }

    /// Tira até `quantas` de uma vez, como `esperar`. Depois, a thread as pega com
    /// `pegar_conclusoes`. O resultado é zero, `TEMPO_ESGOTADO` ou, se a porta fechou no meio da
    /// espera, `ABANDONADO`.
    pub fn esperar_conclusoes(&mut self, porta: Id, quantas: usize, limite: Option<u64>) -> Result<Option<u64>, Erro> {
        if quantas == 0 {
            return Err(Erro::Parametro);
        }
        let thread = self.atual().ok_or(Erro::Parametro)?;
        let t = self.threads.get_mut(&thread).expect("atual");
        t.quer = quantas;
        t.conclusoes.clear();
        // Quem volta a pedir terminou o que fazia, talvez para outra porta.
        if let Some(antes) = t.porta.take().filter(|a| *a != porta) {
            self.despertar(antes);
        }
        let r = self.esperar([porta].into(), false, limite);
        self.concluir();
        r
    }

    pub fn pegar_conclusoes(&mut self, thread: Id) -> Vec<Conclusao> {
        self.threads.get_mut(&thread).map_or(Vec::new(), |t| core::mem::take(&mut t.conclusoes))
    }

    /// Se há aviso e ainda cabe mais uma thread trabalhando.
    pub(super) fn porta_pronta(&self, porta: Id, f: &Conclusoes, thread: Id) -> bool {
        let maximo = if f.maximo == 0 { self.processadores() } else { f.maximo as usize };
        let trabalham = || {
            self.threads.iter().filter(|(i, t)| **i != thread && t.porta == Some(porta) && t.espera.is_none()).count()
        };
        !f.chegaram.is_empty() && trabalham() < maximo
    }

    pub(super) fn tomar_conclusoes(&mut self, porta: Id, thread: Id) {
        let Some(Tipo::Conclusao(f)) = self.objetos.get_mut(&porta).map(|o| &mut o.tipo) else { return };
        let t = self.threads.get_mut(&thread).expect("em espera");
        let n = t.quer.min(f.chegaram.len());
        let tirados: Vec<_> = f.chegaram.drain(..n).collect();
        t.conclusoes = tirados.iter().map(|x| x.0).collect();
        t.porta = Some(porta);
        for (c, j) in tirados.into_iter().filter_map(|(c, j)| Some((c, j?))) {
            // O job pode já não existir.
            let Some(Tipo::Job(x)) = self.objetos.get_mut(&j).map(|o| &mut o.tipo) else { continue };
            x.vazio = (x.vazio.1, false);
            if let (true, Some(Tipo::Conclusao(f))) = (x.vazio.0, self.objetos.get_mut(&porta).map(|o| &mut o.tipo)) {
                f.chegaram.push_back((c, Some(j)));
            }
        }
    }

    /// A thread parou de trabalhar: outra pode ocupar o lugar dela.
    pub(super) fn vagar_porta(&mut self, porta: Option<Id>) {
        if let Some(p) = porta {
            self.despertar(p);
        }
    }

    /// O último handle fechou: ninguém mais será atendido.
    pub(super) fn fechar_conclusoes(&mut self, porta: Id) {
        let fila: Vec<Id> = self.objetos[&porta].fila.iter().copied().collect();
        fila.into_iter().for_each(|t| self.acordar(t, ABANDONADO));
    }

    /// Põe a thread na fila do objeto. Nas portas de conclusão, a última a chegar é a primeira a
    /// ser atendida; nos outros, a primeira.
    pub(super) fn por_na_fila(&mut self, objeto: Id, thread: Id) {
        let o = self.objetos.get_mut(&objeto).expect("em espera");
        if matches!(o.tipo, Tipo::Conclusao(_)) {
            o.fila.push_front(thread);
        } else {
            o.fila.push_back(thread);
        }
    }
}
