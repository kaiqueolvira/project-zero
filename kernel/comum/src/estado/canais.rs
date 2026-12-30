//! Mensagens entre processos (spec K10): uma porta com nome recebe ligações, e cada ligação é um
//! canal com duas pontas.

use super::*;

/// Direitos sobre uma porta.
pub const LIGAR: u32 = 1;
pub const ATENDER: u32 = 2;
/// Direitos sobre uma ponta de canal.
pub const ENVIAR: u32 = 1;
pub const RECEBER: u32 = 2;

pub const MAXIMO_MENSAGEM: usize = 16 << 10;
pub const MAXIMO_ANEXOS: usize = 8;
/// Ligações que esperam ser atendidas em uma porta.
pub const MAXIMO_LIGACOES: u32 = 64;
/// O que um processo pode ter a caminho, em bytes, somando todos os canais.
pub const MAXIMO_A_CAMINHO: usize = 256 << 10;
/// Quanto cada mensagem conta além do conteúdo.
const PESO: usize = 256;

/// O que quem se liga deixa o outro lado saber e fazer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Confianca {
    Anonimo,
    Identificar,
    Representar,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Porta {
    /// Pontas do lado de quem atende, por ordem de chegada. A porta segura cada uma.
    ligacoes: VecDeque<Id>,
    maximo: u32,
    /// Quem criou.
    processo: Id,
    ficha: Option<Ficha>,
    fechada: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Canal {
    /// A outra ponta; nada depois que ela fecha.
    outro: Option<Id>,
    chegou: VecDeque<Mensagem>,
    /// Quem está do outro lado, como era ao se ligar.
    processo: Id,
    ficha: Option<Ficha>,
    confianca: Confianca,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Mensagem {
    dados: Vec<u8>,
    /// Objetos, com os direitos que vão com eles. Contam como handles abertos.
    anexos: Vec<(Id, u32)>,
    de: Id,
}

impl Mensagem {
    fn peso(&self) -> usize {
        self.dados.len() + PESO
    }
}

impl Porta {
    pub(super) fn pronta(&self) -> bool {
        self.fechada || !self.ligacoes.is_empty()
    }
}

impl Canal {
    pub(super) fn pronto(&self) -> bool {
        self.outro.is_none() || !self.chegou.is_empty()
    }
}

impl Estado {
    fn porta(&mut self, id: Id) -> Result<&mut Porta, Erro> {
        match self.objetos.get_mut(&id).map(|o| &mut o.tipo) {
            Some(Tipo::Porta(p)) => Ok(p),
            _ => Err(Erro::TipoErrado),
        }
    }

    fn canal(&mut self, id: Id) -> Result<&mut Canal, Erro> {
        match self.objetos.get_mut(&id).map(|o| &mut o.tipo) {
            Some(Tipo::Canal(c)) => Ok(c),
            _ => Err(Erro::TipoErrado),
        }
    }

    /// Objeto de um handle que tem o direito dado.
    fn com_direito(&self, processo: Id, handle: u32, direito: u32) -> Result<Id, Erro> {
        let h = self.handle(processo, handle)?;
        if !matches!(self.tipo(h.objeto), Some(Tipo::Porta(_) | Tipo::Canal(_))) {
            return Err(Erro::TipoErrado);
        }
        if h.acesso & direito == direito { Ok(h.objeto) } else { Err(Erro::AcessoNegado) }
    }

    /// Porta nova. Um nome já em uso é erro: ninguém pode atender no lugar de quem chegou antes.
    pub fn criar_porta(&mut self, processo: Id, nome: String, maximo: u32, guarda: Option<&Descritor>) -> Result<u32, Erro> {
        if !(1..=MAXIMO_LIGACOES).contains(&maximo) {
            return Err(Erro::Parametro);
        }
        if self.nomes.contains_key(&self.lugar_do_nome(processo, &nome)) {
            return Err(Erro::Ocupado);
        }
        let ficha = self.ficha_em_uso(processo).and_then(|f| self.ficha(f).ok()).cloned();
        let tipo = Tipo::Porta(Box::new(Porta { maximo, processo, ficha, ..Default::default() }));
        let tudo = tipo.mapa().tudo;
        self.criar_guardado(processo, Some(nome), tipo, tudo, false, guarda).map(|r| r.0)
    }

    /// Liga-se à porta com este nome. O canal já aceita mensagens antes de ser atendido.
    pub fn ligar(&mut self, processo: Id, nome: &str, confianca: Confianca) -> Result<u32, Erro> {
        let id = *self.nomes.get(&self.lugar_do_nome(processo, nome)).ok_or(Erro::NaoEncontrado)?;
        self.porta(id)?;
        self.acesso_permitido(processo, id, LIGAR)?;
        let minha = self.ficha_em_uso(processo).and_then(|f| self.ficha(f).ok()).cloned();
        let p = self.porta(id)?;
        if p.ligacoes.len() >= p.maximo as usize {
            return Err(Erro::Ocupado);
        }
        let (dono, dele) = (p.processo, p.ficha.clone());
        // Quem se liga sempre pode saber quem atende, mas nunca agir como ele.
        let ponta = |processo, ficha, confianca| {
            Tipo::Canal(Box::new(Canal { outro: None, chegou: VecDeque::new(), processo, ficha, confianca }))
        };
        let cliente = self.criar_solto(ponta(dono, dele, Confianca::Identificar));
        let tudo = self.objetos[&cliente].tipo.mapa().tudo;
        let h = self.abrir(processo, cliente, tudo, false);
        self.soltar(cliente);
        let h = h?;
        let minha = minha.filter(|_| confianca != Confianca::Anonimo);
        let processo = if confianca == Confianca::Anonimo { 0 } else { processo };
        let servidor = self.criar_solto(ponta(processo, minha, confianca));
        self.canal(cliente)?.outro = Some(servidor);
        self.canal(servidor)?.outro = Some(cliente);
        self.porta(id)?.ligacoes.push_back(servidor);
        self.despertar(id);
        self.concluir();
        Ok(h)
    }

    /// Fica com a ligação mais antiga à espera. Sem nenhuma, `NaoTerminou`.
    pub fn atender(&mut self, processo: Id, handle: u32) -> Result<u32, Erro> {
        let id = self.com_direito(processo, handle, ATENDER)?;
        let c = *self.porta(id)?.ligacoes.front().ok_or(Erro::NaoTerminou)?;
        let tudo = self.objetos[&c].tipo.mapa().tudo;
        let h = self.abrir(processo, c, tudo, false)?;
        self.porta(id)?.ligacoes.pop_front();
        self.soltar(c);
        Ok(h)
    }

    /// Manda uma mensagem sem esperar. Cada anexo leva no máximo os direitos do handle; `None`
    /// leva todos.
    pub fn enviar(&mut self, processo: Id, handle: u32, dados: Vec<u8>, anexos: &[(u32, Option<u32>)]) -> Result<(), Erro> {
        let id = self.com_direito(processo, handle, ENVIAR)?;
        let outro = self.canal(id)?.outro.ok_or(Erro::Terminou)?;
        if dados.len() > MAXIMO_MENSAGEM || anexos.len() > MAXIMO_ANEXOS {
            return Err(Erro::Parametro);
        }
        let mut vao = Vec::new();
        for &(h, acesso) in anexos {
            let h = self.handle(processo, h)?;
            // Um canal dentro de outro poderia ficar preso em um círculo que ninguém alcança.
            if matches!(self.tipo(h.objeto), Some(Tipo::Porta(_) | Tipo::Canal(_))) {
                return Err(Erro::NaoSuportado);
            }
            let acesso = acesso.unwrap_or(h.acesso);
            if acesso & !h.acesso != 0 {
                return Err(Erro::AcessoNegado);
            }
            vao.push((h.objeto, acesso));
        }
        let m = Mensagem { dados, anexos: vao, de: processo };
        let p = self.processos.get_mut(&processo).ok_or(Erro::NaoEncontrado)?;
        if p.a_caminho + m.peso() > MAXIMO_A_CAMINHO {
            return Err(Erro::Ocupado);
        }
        p.a_caminho += m.peso();
        for (o, _) in &m.anexos {
            let o = self.objetos.get_mut(o).expect("handle aberto");
            o.referencias += 1;
            o.handles += 1;
        }
        self.canal(outro)?.chegou.push_back(m);
        self.despertar(outro);
        self.concluir();
        Ok(())
    }

    /// Se uma mensagem com este conteúdo cabe agora na conta do processo.
    pub fn cabe_enviar(&self, processo: Id, bytes: usize) -> bool {
        self.processos.get(&processo).is_none_or(|p| p.a_caminho.saturating_add(bytes).saturating_add(PESO) <= MAXIMO_A_CAMINHO)
    }

    /// Evento que liga quando a conta de mensagens do processo diminui ou algum canal fecha. Quem
    /// encontrou a conta cheia espera por ele e tenta de novo.
    pub fn espaco_para_enviar(&mut self, processo: Id) -> Result<Id, Erro> {
        let o = match self.processos.get(&processo).ok_or(Erro::NaoEncontrado)?.espaco {
            Some(o) => o,
            None => self.criar_solto(Tipo::Evento { sinal: false, manual: true }),
        };
        self.processos.get_mut(&processo).expect("conferido").espaco = Some(o);
        self.por_evento(o, false)?;
        Ok(o)
    }

    /// Conteúdo e número de anexos da próxima mensagem, sem tirá-la. Sem nenhuma, `NaoTerminou`,
    /// ou `Terminou` se o outro lado já fechou.
    pub fn proxima_mensagem(&self, processo: Id, handle: u32) -> Result<(&[u8], usize), Erro> {
        let id = self.com_direito(processo, handle, RECEBER)?;
        let Some(Tipo::Canal(c)) = self.tipo(id) else { return Err(Erro::TipoErrado) };
        match c.chegou.front() {
            Some(m) => Ok((&m.dados, m.anexos.len())),
            None if c.outro.is_none() => Err(Erro::Terminou),
            None => Err(Erro::NaoTerminou),
        }
    }

    /// Tira a próxima mensagem e abre os anexos em `processo`. Se não cabem todos, ela continua lá.
    pub fn tirar_mensagem(&mut self, processo: Id, handle: u32) -> Result<Vec<u32>, Erro> {
        self.proxima_mensagem(processo, handle)?;
        let id = self.objeto(processo, handle)?;
        let anexos = self.canal(id)?.chegou[0].anexos.clone();
        let mut abertos = Vec::new();
        for (o, acesso) in anexos {
            match self.abrir(processo, o, acesso, false) {
                Ok(h) => abertos.push(h),
                Err(e) => {
                    for h in abertos {
                        self.fechar(processo, h)?;
                    }
                    return Err(e);
                }
            }
        }
        let m = self.canal(id)?.chegou.pop_front().expect("conferida");
        self.desfazer(m);
        Ok(abertos)
    }

    fn desfazer(&mut self, m: Mensagem) {
        if let Some(p) = self.processos.get_mut(&m.de) {
            p.a_caminho -= m.peso();
            p.espaco.into_iter().for_each(|o| _ = self.por_evento(o, true));
        }
        m.anexos.into_iter().for_each(|(o, _)| self.soltar_handle(o));
    }

    /// Processo e ficha de quem está do outro lado, se ele deixou saber.
    pub fn outro_lado(&self, processo: Id, handle: u32) -> Result<(Id, Option<&Ficha>), Erro> {
        let h = self.handle(processo, handle)?;
        match self.tipo(h.objeto) {
            Some(Tipo::Canal(c)) if c.confianca == Confianca::Anonimo => Err(Erro::AcessoNegado),
            Some(Tipo::Canal(c)) => Ok((c.processo, c.ficha.as_ref())),
            _ => Err(Erro::TipoErrado),
        }
    }

    /// A thread passa a agir como quem se ligou, se ele deixou e se quem atende pode.
    pub fn agir_como_outro(&mut self, thread: Id, processo: Id, handle: u32) -> Result<(), Erro> {
        let ficha = self.outro_lado(processo, handle)?.1.cloned();
        let id = self.objeto(processo, handle)?;
        if self.canal(id)?.confianca != Confianca::Representar {
            return Err(Erro::AcessoNegado);
        }
        self.agir_com(thread, processo, &ficha.ok_or(Erro::NaoEncontrado)?)
    }

    /// Última referência de handle a uma porta ou a uma ponta: solta tudo o que ela segurava e
    /// avisa o outro lado.
    pub(super) fn fechar_ligacoes(&mut self, id: Id) {
        if let Ok(p) = self.porta(id) {
            p.fechada = true;
            for c in core::mem::take(&mut p.ligacoes) {
                self.fechar_ponta(c);
                self.soltar(c);
            }
            self.despertar(id);
        } else {
            self.fechar_ponta(id);
        }
    }

    fn fechar_ponta(&mut self, id: Id) {
        let Ok(c) = self.canal(id) else { return };
        let (outro, chegou) = (c.outro.take(), core::mem::take(&mut c.chegou));
        // Um anexo nunca é porta nem canal, então isto não volta para cá.
        chegou.into_iter().for_each(|m| self.desfazer(m));
        if let Some(o) = outro {
            if let Ok(c) = self.canal(o) {
                c.outro = None;
            }
            self.despertar(o);
        }
        self.despertar(id);
        // Quem esperava espaço para enviar por aqui precisa saber que acabou.
        let esperam: Vec<Id> = self.processos.values().filter_map(|p| p.espaco).collect();
        esperam.into_iter().for_each(|o| _ = self.por_evento(o, true));
    }
}
