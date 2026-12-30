//! Quem é cada programa e o que ele pode abrir (spec K09).

use super::*;
use crate::acessos::SINCRONIZAR;
use crate::seguranca::*;

/// Tentativas guardadas até alguém ler; as mais velhas saem primeiro.
const MAXIMO_AVISOS: usize = 256;

/// Uma abertura que o descritor do objeto mandou anotar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aviso {
    pub processo: Id,
    pub pedido: u32,
    pub permitido: bool,
    pub usuario: Sid,
}

impl From<Recusa> for Erro {
    fn from(r: Recusa) -> Self {
        match r {
            Recusa::Negado => Erro::AcessoNegado,
            Recusa::DescritorInvalido => Erro::DescritorInvalido,
            Recusa::GenericoSemMapa => Erro::Parametro,
            Recusa::FaltaPrivilegio => Erro::FaltaPrivilegio,
            Recusa::SoIdentifica => Erro::SoIdentifica,
            Recusa::DonoInvalido => Erro::DonoInvalido,
            Recusa::RotuloInvalido => Erro::RotuloInvalido,
        }
    }
}

impl Tipo {
    pub fn mapa(&self) -> &'static Mapa {
        match self {
            Tipo::Evento { .. } | Tipo::Arquivo { .. } | Tipo::Soquete(_) | Tipo::Maquina(_) | Tipo::Dispositivo(_) => &DE_EVENTO,
            Tipo::Mutex { .. } => &DE_MUTEX,
            Tipo::Semaforo { .. } => &DE_SEMAFORO,
            Tipo::Temporizador { .. } | Tipo::Conclusao(_) => &DE_TEMPORIZADOR,
            Tipo::Processo { .. } => &DE_PROCESSO,
            Tipo::Thread { .. } => &DE_THREAD,
            Tipo::Job(_) => &DE_JOB,
            Tipo::Secao(_) => &DE_SECAO,
            Tipo::Ficha(_) => &DE_FICHA,
            Tipo::Porta(_) | Tipo::Canal(_) => &DE_PORTA,
            Tipo::Chave { .. } => &DE_CHAVE,
            Tipo::Transacao(_) => &DE_TRANSACAO,
        }
    }

    fn brindes(&self) -> &'static [(u32, u32)] {
        match self {
            Tipo::Processo { .. } => BRINDES_PROCESSO,
            Tipo::Thread { .. } => BRINDES_THREAD,
            _ => &[],
        }
    }

    /// O que este tipo sempre proíbe a quem tem integridade menor.
    fn rotulo(&self) -> Option<u32> {
        match self {
            Tipo::Job(_) => Some(NAO_GRAVAR_ACIMA),
            Tipo::Processo { .. } | Tipo::Thread { .. } => Some(NAO_GRAVAR_ACIMA | NAO_LER_ACIMA),
            _ => None,
        }
    }
}

impl Estado {
    /// Regras que os objetos com nome ganham quando quem cria não diz nenhuma.
    pub fn mudar_herdadas(&mut self, regras: Option<Vec<Regra>>) {
        self.herdadas = regras;
    }

    pub fn ficha(&self, objeto: Id) -> Result<&Ficha, Erro> {
        match self.tipo(objeto) {
            Some(Tipo::Ficha(f)) => Ok(f),
            _ => Err(Erro::TipoErrado),
        }
    }

    pub fn ficha_mut(&mut self, objeto: Id) -> Result<&mut Ficha, Erro> {
        match self.objetos.get_mut(&objeto).map(|o| &mut o.tipo) {
            Some(Tipo::Ficha(f)) => Ok(f),
            _ => Err(Erro::TipoErrado),
        }
    }

    pub fn ficha_do_processo(&self, processo: Id) -> Option<Id> {
        self.processos.get(&processo)?.ficha
    }
    pub fn ficha_da_thread(&self, thread: Id) -> Option<Id> {
        self.threads.get(&thread)?.representa
    }

    /// A ficha que vale agora: a emprestada à thread atual, se ela é deste processo, ou a dele.
    pub fn ficha_em_uso(&self, processo: Id) -> Option<Id> {
        let emprestada = self.atual().and_then(|t| self.threads.get(&t)).filter(|t| t.processo == processo);
        emprestada.and_then(|t| t.representa).or(self.processos.get(&processo)?.ficha)
    }
    pub fn valendo(&self, processo: Id) -> Option<&Ficha> {
        self.ficha_em_uso(processo).and_then(|f| self.ficha(f).ok())
    }

    pub fn tem_privilegio(&self, processo: Id, qual: u32) -> Result<(), Erro> {
        if self.valendo(processo).is_none_or(|f| f.tem(qual)) { Ok(()) } else { Err(Erro::FaltaPrivilegio) }
    }

    /// Se quem pede pode pôr um processo nesta classe. Só a de tempo real exige privilégio, porque
    /// quem está nela pode parar o computador.
    pub fn pode_a_classe(&self, processo: Id, classe: Classe) -> Result<(), Erro> {
        if classe == Classe::TempoReal { self.tem_privilegio(processo, PRIVILEGIO_PRIORIDADE) } else { Ok(()) }
    }

    /// Dá ao processo uma cópia só dele da ficha, e protege o processo com ela.
    pub fn dar_ficha(&mut self, processo: Id, ficha: Ficha) -> Result<(), Erro> {
        let guarda = ficha.novo_descritor(None, None, &DE_FICHA, None)?;
        let f = self.criar_solto(Tipo::Ficha(Box::new(ficha)));
        self.objetos.get_mut(&f).expect("recém-criado").descritor = Some(guarda);
        let Some(p) = self.processos.get_mut(&processo) else {
            self.soltar(f);
            return Err(Erro::NaoEncontrado);
        };
        let objeto = p.objeto;
        if let Some(velha) = p.ficha.replace(f) {
            self.soltar(velha);
        }
        self.proteger(processo, objeto)
    }

    /// Descritor de um processo ou de uma thread, pela ficha do processo.
    pub fn proteger(&mut self, processo: Id, objeto: Id) -> Result<(), Erro> {
        let Some(ficha) = self.ficha_do_processo(processo).and_then(|f| self.ficha(f).ok()) else { return Ok(()) };
        let tipo = &self.objetos.get(&objeto).ok_or(Erro::NaoEncontrado)?.tipo;
        let d = ficha.novo_descritor(None, None, tipo.mapa(), tipo.rotulo())?;
        self.objetos.get_mut(&objeto).expect("conferido").descritor = Some(d);
        Ok(())
    }

    /// A thread passa a agir com outra ficha, ou volta à do processo.
    pub fn emprestar(&mut self, thread: Id, ficha: Option<Id>) -> Result<(), Erro> {
        if let Some(f) = ficha {
            self.ficha(f)?;
        }
        let t = self.threads.get_mut(&thread).ok_or(Erro::Terminou)?;
        let velha = core::mem::replace(&mut t.representa, ficha);
        ficha.into_iter().for_each(|f| self.segurar(f));
        velha.into_iter().for_each(|f| self.soltar(f));
        Ok(())
    }

    pub(super) fn descritor_novo(
        &self, processo: Id, tipo: &Tipo, com_nome: bool, dado: Option<&Descritor>,
    ) -> Result<Option<Descritor>, Erro> {
        let Some(f) = self.valendo(processo) else { return Ok(dado.cloned()) };
        // Sem nome e sem descritor não há o que guardar: só chega ao objeto quem recebe o handle.
        if !com_nome && dado.is_none() && !matches!(tipo, Tipo::Ficha(_)) {
            return Ok(None);
        }
        let herdadas = self.herdadas.as_deref().filter(|_| com_nome);
        Ok(Some(f.novo_descritor(dado, herdadas, tipo.mapa(), tipo.rotulo())?))
    }

    /// Confere e anota um pedido de abertura. Devolve os direitos do handle novo.
    pub fn acesso_permitido(&mut self, processo: Id, objeto: Id, pedido: u32) -> Result<u32, Erro> {
        let o = self.objetos.get(&objeto).ok_or(Erro::NaoEncontrado)?;
        let Some(f) = self.valendo(processo) else { return Ok(pedido) };
        let m = o.tipo.mapa();
        let depura = matches!(o.tipo, Tipo::Processo { .. } | Tipo::Thread { .. }) && f.tem(PRIVILEGIO_DEPURAR);
        let r = match &o.descritor {
            Some(d) if !depura => f.abrir(d, pedido, m),
            _ => {
                let a = m.traduzir(pedido) | if pedido & O_MAXIMO != 0 { m.tudo } else { 0 };
                Ok(a & m.tudo)
            }
        };
        let anota = o.descritor.as_ref().is_some_and(|d| f.audita(d, m.traduzir(pedido), r.ok()));
        let r = r.map(|a| com_brindes(a, o.tipo.brindes()));
        if anota {
            let aviso = Aviso { processo, pedido, permitido: r.is_ok(), usuario: f.usuario.clone() };
            if self.anotadas.len() == MAXIMO_AVISOS {
                self.anotadas.pop_front();
            }
            self.anotadas.push_back(aviso);
        }
        Ok(r?)
    }

    /// Só confere o que passa dos direitos que o handle de origem já tem.
    pub(super) fn acesso_alem(&mut self, processo: Id, objeto: Id, pedido: u32, tem: u32) -> Result<u32, Erro> {
        let m = self.objetos.get(&objeto).ok_or(Erro::NaoEncontrado)?.tipo.mapa();
        if self.valendo(processo).is_none() {
            return Ok(pedido);
        }
        // Ao duplicar, direitos que o tipo não tem somem antes da conferência, e pedir o máximo não
        // quer dizer nada.
        let pedido = m.traduzir(pedido) & (m.tudo | LISTA_DE_AUDITORIA);
        if pedido & !tem == 0 {
            return Ok(pedido);
        }
        self.acesso_permitido(processo, objeto, pedido)
    }

    /// Se quem chama pode dar esta ficha a um filho: por privilégio ou porque ela serve à sua.
    pub fn pode_usar(&self, processo: Id, ficha: Id, privilegio: u32) -> Result<(), Erro> {
        let nova = self.ficha(ficha)?;
        if nova.so_identifica {
            return Err(Erro::SoIdentifica);
        }
        let minha = self.ficha_do_processo(processo).and_then(|f| self.ficha(f).ok());
        if minha.is_none_or(|m| m.tem(privilegio) || nova.serve_a_filho_de(m)) { Ok(()) } else { Err(Erro::FaltaPrivilegio) }
    }

    /// A thread passa a agir com uma cópia da ficha. Se quem chama não pode usá-la por inteiro, ela
    /// só diz quem é: como no Windows, o pedido dá certo e o que vier depois é recusado.
    pub fn agir_com(&mut self, thread: Id, processo: Id, ficha: &Ficha) -> Result<(), Erro> {
        let minha = self.ficha_do_processo(processo).and_then(|f| self.ficha(f).ok());
        let inteira = minha.is_none_or(|m| m.tem(crate::seguranca::PRIVILEGIO_REPRESENTAR) || ficha.serve_a(m));
        let mut copia = ficha.clone();
        copia.so_identifica |= !inteira;
        // Uma cópia, para que mudar a original depois não mude a thread.
        let f = self.criar_solto(Tipo::Ficha(Box::new(copia)));
        let r = self.emprestar(thread, Some(f));
        self.soltar(f);
        r.map(|_| ())
    }

    /// Handle para um processo ou thread, conferido pelo descritor.
    pub fn abrir_conferido(&mut self, processo: Id, objeto: Id, pedido: u32, herda: bool) -> Result<u32, Erro> {
        let acesso = self.acesso_permitido(processo, objeto, pedido)?;
        self.abrir(processo, objeto, acesso, herda)
    }

    /// Objeto e direitos de um handle de ficha.
    pub fn para_ficha(&self, processo: Id, handle: u32, acesso: u32) -> Result<Id, Erro> {
        let h = self.handle(processo, handle)?;
        self.ficha(h.objeto)?;
        if h.acesso & acesso == acesso { Ok(h.objeto) } else { Err(Erro::AcessoNegado) }
    }

    /// Partes do descritor de um objeto. A lista de auditoria exige um direito à parte.
    pub fn descritor(&self, processo: Id, handle: u32, quais: u32) -> Result<Descritor, Erro> {
        let h = self.handle(processo, handle)?;
        self.descritor_de(processo, handle, quais, self.objetos[&h.objeto].descritor.as_ref())
    }

    /// O mesmo, quando o descritor mora em outro lugar.
    pub fn descritor_de(&self, processo: Id, handle: u32, quais: u32, atual: Option<&Descritor>) -> Result<Descritor, Erro> {
        let h = self.handle(processo, handle)?;
        let comum = quais & !AUDITORIA != 0 && h.acesso & LER_CONTROLE == 0;
        if comum || quais & AUDITORIA != 0 && h.acesso & LISTA_DE_AUDITORIA == 0 {
            return Err(Erro::AcessoNegado);
        }
        Ok(atual.map_or_else(Descritor::default, |d| d.partes(quais)))
    }

    pub fn mudar_descritor(&mut self, processo: Id, handle: u32, quais: u32, novo: &Descritor) -> Result<(), Erro> {
        let o = self.handle(processo, handle)?.objeto;
        let d = self.trocar_descritor(processo, handle, quais, novo, self.objetos[&o].descritor.as_ref())?;
        self.objetos.get_mut(&o).expect("conferido").descritor = Some(d);
        Ok(())
    }

    /// Se o handle permite trocar estas partes.
    pub fn pode_trocar(&self, processo: Id, handle: u32, quais: u32) -> Result<Id, Erro> {
        let h = self.handle(processo, handle)?;
        let mut falta = 0;
        for (parte, direito) in [
            (DONO | GRUPO | ROTULO_DO_OBJETO, MUDAR_DONO), (PERMISSOES, MUDAR_PERMISSOES), (AUDITORIA, LISTA_DE_AUDITORIA),
        ] {
            if quais & parte != 0 {
                falta |= direito & !h.acesso;
            }
        }
        if falta != 0 { Err(Erro::AcessoNegado) } else { Ok(h.objeto) }
    }

    /// Como fica o descritor `atual` depois da troca, se o handle a permite.
    pub fn trocar_descritor(
        &self, processo: Id, handle: u32, quais: u32, novo: &Descritor, atual: Option<&Descritor>,
    ) -> Result<Descritor, Erro> {
        let objeto = self.pode_trocar(processo, handle, quais)?;
        Ok(match self.valendo(processo) {
            Some(f) => f.trocar_partes(atual.unwrap_or(&Descritor::default()), novo, quais, self.objetos[&objeto].tipo.mapa())?,
            None => novo.clone(),
        })
    }

    /// A tentativa anotada mais velha. Exige o privilégio de auditoria.
    pub fn ler_aviso(&mut self, processo: Id) -> Result<Option<Aviso>, Erro> {
        self.tem_privilegio(processo, PRIVILEGIO_AUDITORIA)?;
        Ok(self.anotadas.pop_front())
    }
}

const _: () = assert!(SINCRONIZAR == ESPERAR);
