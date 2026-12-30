//! Processos, threads, objetos e esperas (specs K02, K04 e K05).
//!
//! Só decide; quem troca registradores e tabelas de páginas é o kernel.

use crate::acessos::{Operacao, TUDO};
use crate::escala::Escala;
use crate::prioridade::{ajustar_nivel, base, Classe, NIVEL_CRITICO};
use crate::regioes::Secao;
use crate::seguranca::{Descritor, Ficha, Regra};
use alloc::boxed::Box;
use alloc::collections::{BTreeMap, VecDeque};
use alloc::string::String;
use alloc::vec::Vec;

mod canais;
mod conclusao;
mod guarda;
mod limites;
mod sessoes;
mod temporizador;
pub use canais::*;
pub use conclusao::*;
pub use guarda::Aviso;
pub use limites::*;

pub type Id = u32;

/// Partes de 1/1024 s que uma thread roda antes de dar a vez a outra de mesma prioridade. No
/// Windows, medimos 32 ms: dois pulsos comuns.
pub const FATIA: u64 = 2 * crate::pulso::COMUM;
pub const MAXIMO_CPUS: usize = 16;
/// Maior prioridade que não é de tempo real; o aumento por acordar não passa dela.
const MAIOR_COMUM: u8 = 15;
/// Suspensões que uma thread acumula.
pub const MAXIMO_SUSPENSAO: u32 = 127;
pub const MAXIMO_ESPERA: usize = 64;
pub const MAXIMO_HANDLES: usize = 1024;
pub const MAXIMO_THREADS: usize = 64;
pub const MAXIMO_PROCESSOS: usize = 64;

/// Resultados de espera; os demais são o índice do objeto.
pub const ABANDONADO: u64 = 0x80;
pub const TEMPO_ESGOTADO: u64 = 0x102;

/// Códigos de erro das chamadas ao kernel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum Erro {
    HandleInvalido = -1,
    TipoErrado = -2,
    Parametro = -3,
    Limite = -4,
    NaoEDono = -5,
    MemoriaInvalida = -6,
    SemMemoria = -7,
    NaoEncontrado = -8,
    ChamadaInvalida = -9,
    NaoTerminou = -10,
    /// A thread ou o processo já acabou.
    Terminou = -11,
    /// Passaria de um limite do job.
    Cota = -12,
    AcessoNegado = -13,
    /// Endereço livre onde não podia, ou ocupado onde precisava estar livre.
    Endereco = -14,
    NaoSuportado = -15,
    Ocupado = -16,
    Alinhamento = -17,
    /// Falta um privilégio; no Windows, 1314.
    FaltaPrivilegio = -18,
    /// O descritor dá o objeto a quem não pode ser dono; 1307.
    DonoInvalido = -19,
    /// Falta dono ou grupo, ou o descritor não se lê; 1338.
    DescritorInvalido = -20,
    /// Rótulo de integridade acima do permitido; 1299.
    RotuloInvalido = -21,
    /// A ficha com que a thread age só diz quem é; 1346.
    SoIdentifica = -40,
    /// O conteúdo é de um arquivo na memória; no Windows, 1224.
    Mapeado = -2224,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tipo {
    /// Manual fica sinalizado até alguém limpar; o outro libera uma espera por sinal.
    Evento { sinal: bool, manual: bool },
    Mutex { dono: Option<Id>, vezes: u32, abandonado: bool },
    Semaforo { atual: u32, maximo: u32 },
    /// `vence` é a hora do próximo sinal, em unidades de 100 ns; `periodo`, em milissegundos.
    Temporizador { sinal: bool, manual: bool, vence: Option<u64>, periodo: u32 },
    Processo { id: Id, codigo: Option<u32>, classe: Classe },
    Thread {
        id: Id,
        codigo: Option<u32>,
        base: u8,
        /// Nível fixo de quem pediu um extremo; ele não depende da classe.
        extremo: Option<i32>,
        /// Objeto do processo, que esta thread mantém vivo.
        processo: Id,
    },
    Job(Job),
    Secao(Secao),
    /// Quem um programa é (spec K09).
    Ficha(Box<Ficha>),
    /// Onde outros processos se ligam (spec K10).
    Porta(Box<Porta>),
    /// Uma das duas pontas de uma ligação.
    Canal(Box<Canal>),
    /// `aberto` é o número da abertura no volume. O sinal diz se não há pedido em andamento.
    Arquivo { sinal: bool, aberto: u32, assincrono: bool },
    /// Chave do registro aberta, com o número da abertura (spec K08).
    Chave { aberta: u32 },
    /// Mudanças do registro que valem juntas.
    Transacao(u32),
    /// Porta de conclusão.
    Conclusao(Box<Conclusoes>),
    /// Ponto de conversa da rede, com o número dele na pilha (spec R01).
    Soquete(u32),
    /// Máquina virtual, pelo número dela (spec K13).
    Maquina(u32),
    /// Abertura de um dispositivo de driver (spec D09).
    Dispositivo(u32),
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Limites {
    pub ativos: Option<u32>,
    /// Fechar o último handle encerra os processos.
    pub matar_ao_fechar: bool,
    /// Processo novo pode pedir para ficar fora do job.
    pub pode_sair: bool,
    /// Processo novo sempre fica fora do job.
    pub sempre_sai: bool,
    /// Páginas efetivadas de cada processo e do job inteiro.
    pub memoria_do_processo: Option<u64>,
    pub memoria_do_job: Option<u64>,
    /// Tempo no código do programa, em 1/1024 s: de cada processo e, a partir de quando o limite
    /// foi dado, do job inteiro.
    pub tempo_do_processo: Option<u64>,
    pub tempo_do_job: Option<u64>,
    /// No fim do tempo do job, só avisa, em vez de encerrar os processos.
    pub avisar_no_fim: bool,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Job {
    /// Job de fora, se este está dentro de outro.
    pub pai: Option<Id>,
    pub ativos: u32,
    pub total: u32,
    /// Encerrados por passar de um limite.
    pub terminados: u32,
    pub limites: Limites,
    /// Porta que recebe os avisos, com a chave deste job.
    porta: Option<(Id, u64)>,
    /// Se o aviso de vazio ainda está na porta, e se outro se juntou a ele.
    vazio: (bool, bool),
    /// Tempo que os processos já gastaram, em 1/1024 s.
    pub tempo: u64,
    pub acaba_em: Option<u64>,
    /// Maior uso de páginas de um processo e do job inteiro.
    pub picos: [u64; 2],
}

/// Threads, com o processo de cada uma, e processos, com o código de saída.
pub type Encerrados = (Vec<(Id, Id)>, Vec<(Id, u32)>);

impl Tipo {
    fn mesmo(&self, o: &Tipo) -> bool {
        core::mem::discriminant(self) == core::mem::discriminant(o)
    }

    /// Se a operação é para esta espécie de objeto.
    fn aceita(&self, op: Operacao) -> bool {
        use Operacao::*;
        match op {
            // Os avisos de uma porta de conclusão só saem por `esperar_conclusoes`.
            Esperar => !matches!(self, Tipo::Conclusao(_)),
            MudarEvento | LimparEvento | PulsarEvento => matches!(self, Tipo::Evento { .. }),
            SoltarMutex => matches!(self, Tipo::Mutex { .. }),
            SoltarSemaforo => matches!(self, Tipo::Semaforo { .. }),
            ArmarTemporizador | CancelarTemporizador => matches!(self, Tipo::Temporizador { .. }),
            EncerrarProcesso | CodigoProcesso | LerClasse | MudarClasse | LerAfinidade
            | MudarAfinidade | LerAumentoProcesso | MudarAumentoProcesso | AssociarProcesso
            | ProcessoNoJob => matches!(self, Tipo::Processo { .. }),
            EncerrarThread | CodigoThread | Suspender | Retomar | LerNivel | MudarNivel
            | AfinidadeThread | LerAumentoThread | MudarAumentoThread => {
                matches!(self, Tipo::Thread { .. })
            }
            AssociarJob | JobTemProcesso | TerminarJob | MudarLimites | ConsultarJob => {
                matches!(self, Tipo::Job(_))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handle {
    pub objeto: Id,
    pub acesso: u32,
    /// Processos filhos podem receber uma cópia.
    pub herda: bool,
    /// Fechar é recusado.
    pub protegido: bool,
}

struct Objeto {
    tipo: Tipo,
    referencias: u32,
    /// Referências que vêm de handles. Sem nenhuma, o nome já fica livre.
    handles: u32,
    nome: Option<(u16, String)>,
    /// Sem ele, abrir é livre.
    descritor: Option<Descritor>,
    /// Ordem de chegada.
    fila: VecDeque<Id>,
}

struct Espera {
    objetos: Vec<Id>,
    todos: bool,
    ate: Option<u64>,
}

struct Thread {
    processo: Id,
    objeto: Id,
    prioridade: u8,
    /// Enquanto a thread está suspensa, a espera fica guardada, mas fora das filas.
    espera: Option<Espera>,
    resultado: u64,
    suspensa: u32,
    /// Quanto de `prioridade` é aumento passageiro por ter acordado.
    aumento: u8,
    sem_aumento: bool,
    /// Processadores em que pode rodar, um por bit.
    afinidade: u64,
    /// Ficha emprestada, que vale no lugar da do processo.
    representa: Option<Id>,
    /// Porta de conclusão de onde veio o que ela faz agora.
    porta: Option<Id>,
    /// Quantos avisos ela aceita de uma vez e os que recebeu.
    quer: usize,
    conclusoes: Vec<Conclusao>,
    /// Pulsos já gastos da vez, quando foi interrompida no meio dela.
    gastos: u64,
}

impl Thread {
    fn perder_aumento(&mut self, n: u64) {
        let n = n.min(self.aumento.into()) as u8;
        self.aumento -= n;
        self.prioridade -= n;
    }
}

#[derive(Default, Clone, Copy)]
struct Cpu {
    atual: Option<Id>,
    /// Quem tem os registradores aqui. Difere de `atual` quando outro processador a encerra.
    fisica: Option<Id>,
    inicio: u64,
}

struct Processo {
    objeto: Id,
    handles: Vec<Option<Handle>>,
    threads: u32,
    codigo: Option<u32>,
    /// Job mais interno.
    job: Option<Id>,
    /// Sem ficha, nada é conferido.
    ficha: Option<Id>,
    /// Bytes de mensagens dele que ninguém recebeu.
    a_caminho: usize,
    /// Evento ligado quando a conta acima diminui. Só existe se alguém já esperou por isso.
    espaco: Option<Id>,
    afinidade: u64,
    sem_aumento: bool,
    /// Páginas efetivadas e tempo gasto no código do programa, em 1/1024 s.
    paginas: u64,
    tempo: u64,
    /// Já se avisou que faltou memória a ele por um limite de job.
    avisou: bool,
    /// O job inteiro foi encerrado: a saída deste não é avisada.
    calado: bool,
}

#[derive(Default)]
pub struct Estado {
    agora: u64,
    proximo_id: Id,
    objetos: BTreeMap<Id, Objeto>,
    /// Pela sessão e pelo nome dentro dela.
    nomes: BTreeMap<(u16, String), Id>,
    ultima_sessao: u16,
    processos: BTreeMap<Id, Processo>,
    threads: BTreeMap<Id, Thread>,
    escala: Escala,
    cpus: [Cpu; MAXIMO_CPUS],
    ativas: usize,
    /// Processador que está falando.
    vez: usize,
    /// Objetos sinalizados que quem espera por todos ainda precisa rever.
    rever: Vec<Id>,
    /// Thread e o processo dela.
    threads_mortas: Vec<(Id, Id)>,
    processos_mortos: Vec<(Id, u32)>,
    secoes_mortas: Vec<Id>,
    /// Jobs que perderam o último handle e encerram os processos ao fechar.
    jobs_a_terminar: Vec<Id>,
    terminando: bool,
    /// Objeto e abertura dos arquivos que perderam o último handle.
    arquivos_fechados: Vec<(Id, u32)>,
    /// Chaves, transações e soquetes que perderam o último handle.
    chaves_fechadas: Vec<Tipo>,
    /// Regras que os objetos com nome ganham quando ninguém diz outras.
    herdadas: Option<Vec<Regra>>,
    /// Tentativas que alguma regra mandou anotar.
    anotadas: VecDeque<Aviso>,
    /// Temporizadores com hora marcada.
    armados: Vec<Id>,
}

impl Estado {
    fn novo_id(&mut self) -> Id {
        self.proximo_id += 1;
        self.proximo_id
    }

    // --- objetos e handles ---

    /// Objeto que já nasce com uma referência, de quem chamou.
    pub fn criar_solto(&mut self, tipo: Tipo) -> Id {
        let id = self.novo_id();
        self.objetos
            .insert(id, Objeto { tipo, referencias: 1, handles: 0, nome: None, descritor: None, fila: VecDeque::new() });
        id
    }

    /// Mantém o objeto vivo mesmo sem handles, até `soltar`.
    pub fn segurar(&mut self, id: Id) {
        self.objetos.get_mut(&id).expect("objeto vivo").referencias += 1;
    }

    pub fn soltar(&mut self, id: Id) {
        let Some(o) = self.objetos.get_mut(&id) else { return };
        o.referencias -= 1;
        if o.referencias == 0 {
            match self.objetos.remove(&id).map(|o| o.tipo) {
                Some(Tipo::Thread { processo, .. }) => self.soltar(processo),
                Some(Tipo::Job(j)) => {
                    j.pai.into_iter().chain(j.porta.map(|p| p.0)).for_each(|o| self.soltar(o));
                }
                Some(Tipo::Secao(_)) => self.secoes_mortas.push(id),
                Some(Tipo::Temporizador { .. }) => self.armados.retain(|a| *a != id),
                _ => {}
            }
        }
    }

    /// Desfaz o efeito de um handle.
    fn soltar_handle(&mut self, id: Id) {
        let Some(o) = self.objetos.get_mut(&id) else { return };
        o.handles -= 1;
        if o.handles == 0 {
            if let Some(n) = o.nome.take() {
                self.nomes.remove(&n);
            }
            if let Some(&Tipo::Arquivo { aberto, .. }) = self.tipo(id) {
                self.arquivos_fechados.push((id, aberto));
            }
            if let Some(
                t @ (Tipo::Chave { .. } | Tipo::Transacao(_) | Tipo::Soquete(_) | Tipo::Maquina(_) | Tipo::Dispositivo(_)),
            ) = self.tipo(id)
            {
                let t = t.clone();
                self.chaves_fechadas.push(t);
            }
            if matches!(self.tipo(id), Some(Tipo::Job(j)) if j.limites.matar_ao_fechar) {
                // Fica para depois: cada processo encerrado pode segurar outro job, e a pilha do
                // kernel é curta.
                self.segurar(id);
                self.jobs_a_terminar.push(id);
            }
            if matches!(self.tipo(id), Some(Tipo::Porta(_) | Tipo::Canal(_))) {
                self.fechar_ligacoes(id);
            }
            if matches!(self.tipo(id), Some(Tipo::Conclusao(_))) {
                self.fechar_conclusoes(id);
            }
        }
        self.soltar(id);
    }

    pub fn abrir(&mut self, processo: Id, objeto: Id, acesso: u32, herda: bool) -> Result<u32, Erro> {
        let p = self.processos.get_mut(&processo).ok_or(Erro::NaoEncontrado)?;
        let o = self.objetos.get_mut(&objeto).ok_or(Erro::NaoEncontrado)?;
        let i = match p.handles.iter().position(Option::is_none) {
            Some(i) => i,
            None if p.handles.len() < MAXIMO_HANDLES => {
                p.handles.push(None);
                p.handles.len() - 1
            }
            None => return Err(Erro::Limite),
        };
        p.handles[i] = Some(Handle { objeto, acesso, herda, protegido: false });
        o.referencias += 1;
        o.handles += 1;
        Ok((i as u32 + 1) * 4)
    }

    /// Handle para uma thread que está rodando ou suspensa.
    pub fn abrir_thread(&mut self, para: Id, thread: Id) -> Result<u32, Erro> {
        let o = self.threads.get(&thread).ok_or(Erro::NaoEncontrado)?.objeto;
        self.abrir(para, o, TUDO, false)
    }

    /// Cria um objeto ou, se o nome já existe com o mesmo tipo, abre o existente.
    /// O segundo valor diz se já existia.
    pub fn criar(
        &mut self,
        processo: Id,
        nome: Option<String>,
        tipo: Tipo,
        acesso: u32,
        herda: bool,
    ) -> Result<(u32, bool), Erro> {
        self.criar_guardado(processo, nome, tipo, acesso, herda, None)
    }

    /// O mesmo, com o descritor de segurança escolhido.
    pub fn criar_guardado(
        &mut self,
        processo: Id,
        nome: Option<String>,
        tipo: Tipo,
        acesso: u32,
        herda: bool,
        descritor: Option<&Descritor>,
    ) -> Result<(u32, bool), Erro> {
        let nome = nome.map(|n| self.lugar_do_nome(processo, &n));
        if matches!(tipo, Tipo::Semaforo { atual, maximo } if maximo == 0 || atual > maximo) {
            return Err(Erro::Parametro);
        }
        if let Some(&id) = nome.as_ref().and_then(|n| self.nomes.get(n)) {
            if !self.objetos[&id].tipo.mesmo(&tipo) {
                return Err(Erro::TipoErrado);
            }
            let acesso = self.acesso_permitido(processo, id, acesso)?;
            return Ok((self.abrir(processo, id, acesso, herda)?, true));
        }
        self.pode_nomear(processo, &tipo, nome.as_ref())?;
        let descritor = self.descritor_novo(processo, &tipo, nome.is_some(), descritor)?;
        let id = self.criar_solto(tipo);
        self.objetos.get_mut(&id).expect("recém-criado").descritor = descritor;
        let h = self.abrir(processo, id, acesso, herda);
        if let (Ok(_), Some(n)) = (&h, nome) {
            self.nomes.insert(n.clone(), id);
            self.objetos.get_mut(&id).expect("recém-criado").nome = Some(n);
        }
        self.soltar(id);
        Ok((h?, false))
    }

    /// Abre um objeto existente pelo nome. `tipo` só diz qual é a espécie procurada.
    pub fn abrir_nome(
        &mut self,
        processo: Id,
        nome: &str,
        tipo: &Tipo,
        acesso: u32,
        herda: bool,
    ) -> Result<u32, Erro> {
        let id = *self.nomes.get(&self.lugar_do_nome(processo, nome)).ok_or(Erro::NaoEncontrado)?;
        if !self.objetos[&id].tipo.mesmo(tipo) {
            return Err(Erro::TipoErrado);
        }
        if acesso == 0 {
            return Err(Erro::AcessoNegado);
        }
        let acesso = self.acesso_permitido(processo, id, acesso)?;
        self.abrir(processo, id, acesso, herda)
    }

    /// Outro handle, talvez em outro processo, para o mesmo objeto. Sem `acesso`, com as mesmas
    /// permissões.
    pub fn duplicar(
        &mut self,
        de: Id,
        handle: u32,
        para: Id,
        acesso: Option<u32>,
        herda: bool,
    ) -> Result<u32, Erro> {
        let h = self.handle(de, handle)?;
        let acesso = match acesso {
            None => h.acesso,
            // Direitos que o handle já tem não são conferidos de novo.
            Some(a) => {
                let quem = self.atual().and_then(|t| self.processo_da(t)).unwrap_or(de);
                self.acesso_alem(quem, h.objeto, a, h.acesso)?
            }
        };
        self.abrir(para, h.objeto, acesso, herda)
    }

    /// Dá a um processo novo cópias, com os mesmos números, dos handles que podem ser herdados.
    pub fn herdar_handles(&mut self, de: Id, para: Id) -> Result<(), Erro> {
        let lista: Vec<Option<Handle>> = self.processos.get(&de).ok_or(Erro::NaoEncontrado)?
            .handles.iter().map(|h| h.filter(|h| h.herda)).collect();
        for h in lista.iter().flatten() {
            let o = self.objetos.get_mut(&h.objeto).expect("handle aberto");
            o.referencias += 1;
            o.handles += 1;
        }
        self.processos.get_mut(&para).ok_or(Erro::NaoEncontrado)?.handles = lista;
        Ok(())
    }

    pub fn objeto(&self, processo: Id, handle: u32) -> Result<Id, Erro> {
        self.handle(processo, handle).map(|h| h.objeto)
    }

    /// Objeto do handle, se ele é da espécie certa e tem permissão para a operação.
    pub fn para(&self, processo: Id, handle: u32, op: Operacao) -> Result<Id, Erro> {
        let h = self.handle(processo, handle)?;
        self.conferir(h.objeto, h.acesso, op)
    }

    /// O mesmo, para um objeto alcançado sem handle, com as permissões dadas.
    pub fn conferir(&self, objeto: Id, acesso: u32, op: Operacao) -> Result<Id, Erro> {
        // Nos temporizadores, o Windows confere a permissão antes da espécie (medido).
        if matches!(op, Operacao::ArmarTemporizador | Operacao::CancelarTemporizador) && !op.permite(acesso) {
            return Err(Erro::AcessoNegado);
        }
        if !self.tipo(objeto).is_some_and(|t| t.aceita(op)) {
            return Err(Erro::TipoErrado);
        }
        if !op.permite(acesso) {
            return Err(Erro::AcessoNegado);
        }
        Ok(objeto)
    }

    /// Objeto que pode ser sinalizado por `sinalizar_e_esperar`.
    pub fn para_sinalizar(&self, processo: Id, handle: u32) -> Result<Id, Erro> {
        let op = match self.tipo(self.objeto(processo, handle)?) {
            Some(Tipo::Mutex { .. }) => Operacao::SoltarMutex,
            Some(Tipo::Semaforo { .. }) => Operacao::SoltarSemaforo,
            _ => Operacao::MudarEvento,
        };
        self.para(processo, handle, op)
    }

    /// `None` deixa como está.
    pub fn marcar_handle(&mut self, processo: Id, handle: u32, herda: Option<bool>, protegido: Option<bool>) -> Result<(), Erro> {
        self.handle(processo, handle)?;
        let p = self.processos.get_mut(&processo).ok_or(Erro::NaoEncontrado)?;
        let h = p.handles[handle as usize / 4 - 1].as_mut().expect("conferido");
        h.herda = herda.unwrap_or(h.herda);
        h.protegido = protegido.unwrap_or(h.protegido);
        Ok(())
    }

    pub fn handle(&self, processo: Id, handle: u32) -> Result<Handle, Erro> {
        let i = (handle as usize / 4).checked_sub(1).filter(|_| handle.is_multiple_of(4));
        let p = self.processos.get(&processo).ok_or(Erro::NaoEncontrado)?;
        i.and_then(|i| *p.handles.get(i)?).ok_or(Erro::HandleInvalido)
    }

    pub fn fechar(&mut self, processo: Id, handle: u32) -> Result<(), Erro> {
        let h = self.handle(processo, handle)?;
        if h.protegido {
            return Err(Erro::HandleInvalido);
        }
        let p = self.processos.get_mut(&processo).ok_or(Erro::NaoEncontrado)?;
        p.handles[handle as usize / 4 - 1] = None;
        self.soltar_handle(h.objeto);
        // Fechar uma ligação pode liberar quem esperava.
        self.concluir();
        Ok(())
    }

    /// Se o processo ainda tem algum handle deste objeto.
    pub fn tem_handle(&self, processo: Id, objeto: Id) -> bool {
        self.processos.get(&processo).is_some_and(|p| p.handles.iter().flatten().any(|h| h.objeto == objeto))
    }

    /// Quantos objetos existem, para os testes acharem vazamentos.
    pub fn objetos_vivos(&self) -> usize {
        self.objetos.len()
    }

    pub fn tipo(&self, objeto: Id) -> Option<&Tipo> {
        self.objetos.get(&objeto).map(|o| &o.tipo)
    }

    pub fn mudar_evento(&mut self, objeto: Id, ligado: bool) -> Result<(), Erro> {
        self.por_evento(objeto, ligado)?;
        self.concluir();
        Ok(())
    }

    fn por_evento(&mut self, objeto: Id, ligado: bool) -> Result<(), Erro> {
        match self.objetos.get_mut(&objeto).map(|o| &mut o.tipo) {
            Some(Tipo::Evento { sinal, .. } | Tipo::Arquivo { sinal, .. }) => *sinal = ligado,
            _ => return Err(Erro::TipoErrado),
        }
        self.despertar(objeto);
        Ok(())
    }

    /// Libera quem espera agora e deixa o evento desligado. Quem espera por todos só confere os
    /// objetos depois, com o evento já desligado; o Windows faz igual.
    pub fn pulsar_evento(&mut self, objeto: Id) -> Result<(), Erro> {
        self.por_evento(objeto, true)?;
        self.por_evento(objeto, false)?;
        self.concluir();
        Ok(())
    }

    /// Devolve o valor anterior. Passar do máximo é erro e não muda nada.
    pub fn soltar_semaforo(&mut self, objeto: Id, n: u32) -> Result<u32, Erro> {
        let r = self.por_semaforo(objeto, n);
        self.concluir();
        r
    }

    fn por_semaforo(&mut self, objeto: Id, n: u32) -> Result<u32, Erro> {
        if n == 0 {
            return Err(Erro::Parametro);
        }
        let antes = match self.objetos.get_mut(&objeto).map(|o| &mut o.tipo) {
            Some(Tipo::Semaforo { atual, maximo }) => {
                let novo = atual.checked_add(n).filter(|v| v <= maximo);
                core::mem::replace(atual, novo.ok_or(Erro::Limite)?)
            }
            _ => return Err(Erro::TipoErrado),
        };
        self.despertar(objeto);
        Ok(antes)
    }

    pub fn soltar_mutex(&mut self, thread: Id, objeto: Id) -> Result<(), Erro> {
        let r = self.por_mutex(thread, objeto);
        self.concluir();
        r.map(|_| ())
    }

    /// Diz se o mutex estava abandonado e sem dono; nesse caso, nada muda.
    fn por_mutex(&mut self, thread: Id, objeto: Id) -> Result<bool, Erro> {
        match self.objetos.get_mut(&objeto).map(|o| &mut o.tipo) {
            // O Windows aceita que qualquer thread solte um mutex abandonado.
            Some(Tipo::Mutex { dono: None, abandonado: true, .. }) => return Ok(true),
            Some(Tipo::Mutex { dono, vezes, .. }) => {
                if *dono != Some(thread) {
                    return Err(Erro::NaoEDono);
                }
                *vezes -= 1;
                if *vezes == 0 {
                    *dono = None;
                }
            }
            _ => return Err(Erro::TipoErrado),
        }
        self.despertar(objeto);
        Ok(false)
    }

    // --- esperas ---

    fn pronto(&self, objeto: Id, thread: Id) -> bool {
        match &self.objetos[&objeto].tipo {
            Tipo::Evento { sinal, .. } | Tipo::Arquivo { sinal, .. } | Tipo::Temporizador { sinal, .. } => *sinal,
            Tipo::Mutex { dono, .. } => dono.is_none_or(|d| d == thread),
            Tipo::Semaforo { atual, .. } => *atual > 0,
            Tipo::Processo { codigo, .. } | Tipo::Thread { codigo, .. } => codigo.is_some(),
            Tipo::Porta(p) => p.pronta(),
            Tipo::Canal(c) => c.pronto(),
            Tipo::Conclusao(f) => self.porta_pronta(objeto, f, thread),
            Tipo::Job(_) | Tipo::Secao(_) | Tipo::Ficha(_) | Tipo::Chave { .. } | Tipo::Transacao(_) | Tipo::Soquete(_) => false,
            Tipo::Maquina(_) | Tipo::Dispositivo(_) => false,
        }
    }

    /// Fica com o objeto. Diz se era um mutex abandonado.
    fn tomar(&mut self, objeto: Id, thread: Id) -> bool {
        match &mut self.objetos.get_mut(&objeto).expect("em espera").tipo {
            Tipo::Evento { sinal, manual } | Tipo::Temporizador { sinal, manual, .. } => *sinal &= *manual,
            Tipo::Semaforo { atual, .. } => *atual -= 1,
            Tipo::Mutex { dono, vezes, abandonado } => {
                *dono = Some(thread);
                *vezes += 1;
                return core::mem::take(abandonado);
            }
            Tipo::Conclusao(_) => self.tomar_conclusoes(objeto, thread),
            // Uma porta ou um canal continua pronto até alguém atender ou receber.
            _ => {}
        }
        false
    }

    /// Tenta satisfazer a espera inteira de uma vez.
    fn tentar(&mut self, thread: Id, objetos: &[Id], todos: bool) -> Option<u64> {
        if objetos.is_empty() {
            return None;
        }
        if todos {
            if !objetos.iter().all(|&o| self.pronto(o, thread)) {
                return None;
            }
            let mut abandonado = false;
            for &o in objetos {
                abandonado |= self.tomar(o, thread);
            }
            return Some(if abandonado { ABANDONADO } else { 0 });
        }
        let i = objetos.iter().position(|&o| self.pronto(o, thread))?;
        Some(i as u64 | if self.tomar(objetos[i], thread) { ABANDONADO } else { 0 })
    }

    /// Resultado imediato, ou `None` se a thread atual foi bloqueada. Nesse caso o kernel troca
    /// de thread e, na volta, lê `resultado`. `limite` é em pulsos; `None` espera sem fim.
    /// Lista vazia só espera o tempo passar.
    pub fn esperar(
        &mut self,
        objetos: Vec<Id>,
        todos: bool,
        limite: Option<u64>,
    ) -> Result<Option<u64>, Erro> {
        let thread = self.atual().ok_or(Erro::Parametro)?;
        // Todos de um só é o mesmo que qualquer um.
        let todos = todos && objetos.len() > 1;
        let repetido = todos && (1..objetos.len()).any(|i| objetos[..i].contains(&objetos[i]));
        if objetos.len() > MAXIMO_ESPERA || repetido || (objetos.is_empty() && limite.is_none()) {
            return Err(Erro::Parametro);
        }
        if objetos.iter().any(|o| !self.objetos.contains_key(o)) {
            return Err(Erro::HandleInvalido);
        }
        if let Some(r) = self.tentar(thread, &objetos, todos) {
            return Ok(Some(r));
        }
        if limite == Some(0) {
            return Ok(Some(TEMPO_ESGOTADO));
        }
        for o in &objetos {
            let o = self.objetos.get_mut(o).expect("conferido acima");
            // Fechar o handle durante a espera não pode destruir o objeto.
            o.referencias += 1;
        }
        objetos.iter().for_each(|o| self.por_na_fila(*o, thread));
        let ate = limite.map(|l| self.agora.saturating_add(l));
        let t = self.threads.get_mut(&thread).expect("atual");
        t.espera = Some(Espera { objetos, todos, ate });
        let porta = t.porta;
        self.vagar_porta(porta);
        Ok(None)
    }

    /// Sinaliza um objeto e espera outro, sem ninguém no meio.
    pub fn sinalizar_e_esperar(
        &mut self,
        sinalizar: Id,
        objeto: Id,
        limite: Option<u64>,
    ) -> Result<Option<u64>, Erro> {
        let thread = self.atual().ok_or(Erro::Parametro)?;
        match self.tipo(sinalizar) {
            Some(Tipo::Evento { .. }) => self.por_evento(sinalizar, true)?,
            Some(Tipo::Mutex { .. }) => {
                // Como no Windows, o aviso de abandono toma o lugar da espera.
                if self.por_mutex(thread, sinalizar)? {
                    return Ok(Some(ABANDONADO));
                }
            }
            Some(Tipo::Semaforo { .. }) => _ = self.por_semaforo(sinalizar, 1)?,
            _ => return Err(Erro::TipoErrado),
        }
        let r = self.esperar([objeto].into(), false, limite);
        self.concluir();
        r
    }

    /// Impede a thread de rodar até ser retomada o mesmo número de vezes. Devolve a contagem
    /// anterior. Se ela esperava, sai das filas e volta ao fim delas quando for retomada.
    pub fn suspender(&mut self, thread: Id) -> Result<u32, Erro> {
        let t = self.threads.get_mut(&thread).ok_or(Erro::Terminou)?;
        if t.suspensa >= MAXIMO_SUSPENSAO {
            return Err(Erro::Limite);
        }
        t.suspensa += 1;
        self.escala.novas = true;
        if t.suspensa == 1 {
            self.escala.tirar(thread);
            for o in t.espera.iter().flat_map(|e| &e.objetos) {
                self.objetos.get_mut(o).expect("em espera").fila.retain(|&x| x != thread);
            }
        }
        Ok(t.suspensa - 1)
    }

    /// Devolve a contagem anterior; zero quer dizer que não estava suspensa.
    pub fn retomar(&mut self, thread: Id) -> Result<u32, Erro> {
        let Some(t) = self.threads.get_mut(&thread) else { return Ok(0) };
        let antes = t.suspensa;
        t.suspensa = antes.saturating_sub(1);
        if antes != 1 {
            return Ok(antes);
        }
        let Some(e) = &t.espera else {
            self.enfileirar(thread);
            return Ok(antes);
        };
        let (objetos, todos, ate) = (e.objetos.clone(), e.todos, e.ate);
        if let Some(r) = self.tentar(thread, &objetos, todos) {
            self.acordar(thread, r);
        } else if ate.is_some_and(|a| a <= self.agora) {
            self.acordar(thread, TEMPO_ESGOTADO);
        } else {
            objetos.iter().for_each(|o| self.por_na_fila(*o, thread));
        }
        Ok(antes)
    }

    pub fn resultado(&self, thread: Id) -> u64 {
        self.threads.get(&thread).map_or(0, |t| t.resultado)
    }

    pub fn esperando(&self, thread: Id) -> bool {
        self.threads.get(&thread).is_some_and(|t| t.espera.is_some())
    }

    /// Tira a thread de todas as filas de espera.
    fn largar_espera(&mut self, thread: Id) -> bool {
        let Some(e) = self.threads.get_mut(&thread).and_then(|t| t.espera.take()) else {
            return false;
        };
        for o in e.objetos {
            if let Some(x) = self.objetos.get_mut(&o) {
                x.fila.retain(|&t| t != thread);
            }
            self.soltar(o);
        }
        true
    }

    fn acordar(&mut self, thread: Id, resultado: u64) {
        if self.largar_espera(thread) {
            let t = self.threads.get_mut(&thread).expect("tinha espera");
            t.resultado = resultado;
            // Só quem recebeu o que esperava ganha o aumento, de um nível.
            if resultado != TEMPO_ESGOTADO && !t.sem_aumento && t.aumento == 0 && t.prioridade < MAIOR_COMUM {
                t.aumento = 1;
                t.prioridade += 1;
            }
            t.gastos = 0;
            self.enfileirar(thread);
        }
    }

    /// Entrega um objeto que mudou a quem o espera, por ordem de chegada.
    fn despertar(&mut self, objeto: Id) {
        let mut i = 0;
        while let Some(&t) = self.objetos.get(&objeto).and_then(|o| o.fila.get(i)) {
            let e = self.threads[&t].espera.as_ref().expect("está na fila");
            // Quem espera vários ao mesmo tempo só confere depois que os outros foram atendidos.
            if e.todos {
                i += 1;
                continue;
            }
            let objetos = e.objetos.clone();
            match self.tentar(t, &objetos, false) {
                // Sai da fila, então a próxima ocupa a mesma posição.
                Some(r) => self.acordar(t, r),
                None => i += 1,
            }
        }
        self.rever.push(objeto);
    }

    /// Fim de uma operação: quem espera por todos confere os objetos que mudaram.
    fn concluir(&mut self) {
        for objeto in core::mem::take(&mut self.rever) {
            let fila: Vec<Id> = self.objetos.get(&objeto).map_or(Vec::new(), |o| o.fila.iter().copied().collect());
            for t in fila {
                let Some(e) = self.threads[&t].espera.as_ref().filter(|e| e.todos) else { continue };
                let objetos = e.objetos.clone();
                if let Some(r) = self.tentar(t, &objetos, true) {
                    self.acordar(t, r);
                }
            }
        }
        if !core::mem::replace(&mut self.terminando, true) {
            while let Some(j) = self.jobs_a_terminar.pop() {
                _ = self.terminar_job(j, 0);
                self.soltar(j);
            }
            self.terminando = false;
        }
    }

    // --- processos e threads ---

    /// Processo sem threads; o handle dele vai para `dono`, se houver.
    pub fn criar_processo(&mut self, dono: Option<Id>) -> Result<(Id, u32), Erro> {
        if self.processos.len() >= MAXIMO_PROCESSOS {
            return Err(Erro::Limite);
        }
        let id = self.novo_id();
        let objeto = self.criar_solto(Tipo::Processo { id, codigo: None, classe: Classe::Normal });
        let h = match dono.map(|d| self.abrir(d, objeto, TUDO, false)).transpose() {
            Ok(h) => h.unwrap_or(0),
            Err(e) => {
                self.soltar(objeto);
                return Err(e);
            }
        };
        let pai = dono.and_then(|d| self.processos.get(&d));
        let afinidade = pai.map_or(u64::MAX, |p| p.afinidade);
        self.processos.insert(
            id,
            Processo {
                objeto, handles: Vec::new(), threads: 0, codigo: None, job: None, ficha: None, a_caminho: 0, espaco: None, afinidade, sem_aumento: false, paginas: 0,
                tempo: 0, avisou: false, calado: false,
            },
        );
        // O filho é quem o pai é, sem o que a thread do pai tenha emprestado.
        if let Some(f) = dono.and_then(|d| self.ficha_do_processo(d)).and_then(|f| self.ficha(f).ok()).cloned() {
            self.dar_ficha(id, f)?;
        }
        Ok((id, h))
    }

    /// Thread pronta para rodar; o handle vai para o próprio processo se `com_handle`.
    pub fn criar_thread(
        &mut self,
        processo: Id,
        nivel: i32,
        com_handle: bool,
    ) -> Result<(Id, u32), Erro> {
        let p = self.processos.get(&processo).ok_or(Erro::NaoEncontrado)?;
        if p.threads as usize >= MAXIMO_THREADS || p.codigo.is_some() {
            return Err(Erro::Limite);
        }
        let dono = p.objeto;
        let classe = self.classe(dono)?;
        let nivel = ajustar_nivel(classe, nivel).ok_or(Erro::Parametro)?;
        let prioridade = base(classe, nivel);
        let id = self.novo_id();
        let objeto = self.criar_solto(Tipo::Thread {
            id,
            codigo: None,
            base: prioridade,
            extremo: (nivel.abs() == NIVEL_CRITICO).then_some(nivel),
            processo: dono,
        });
        self.objetos.get_mut(&dono).expect("processo vivo").referencias += 1;
        let h = if com_handle {
            match self.abrir(processo, objeto, TUDO, false) {
                Ok(h) => h,
                Err(e) => {
                    self.soltar(objeto);
                    return Err(e);
                }
            }
        } else {
            0
        };
        let p = self.processos.get_mut(&processo).expect("conferido");
        p.threads += 1;
        let (afinidade, sem_aumento) = (p.afinidade, p.sem_aumento);
        self.threads.insert(
            id,
            Thread {
                processo, objeto, prioridade, espera: None, resultado: 0, suspensa: 0, aumento: 0,
                sem_aumento, afinidade, gastos: 0, representa: None, porta: None, quer: 0, conclusoes: Vec::new(),
            },
        );
        self.escala.por(id, prioridade, self.agora);
        self.proteger(processo, objeto)?;
        Ok((id, h))
    }

    /// Encerra a thread. Se era a última, o processo acaba com o mesmo código.
    pub fn encerrar_thread(&mut self, thread: Id, codigo: u32) {
        if !self.threads.contains_key(&thread) {
            return;
        }
        self.largar_espera(thread);
        self.escala.tirar(thread);
        let t = self.threads.remove(&thread).expect("conferida");
        t.representa.into_iter().for_each(|f| self.soltar(f));
        for c in self.cpus.iter_mut().filter(|c| c.atual == Some(thread)) {
            c.atual = None;
        }
        self.escala.novas = true;
        self.threads_mortas.push((thread, t.processo));
        self.vagar_porta(t.porta);
        let abandonados: Vec<Id> = self
            .objetos
            .iter_mut()
            .filter_map(|(id, o)| match &mut o.tipo {
                Tipo::Mutex { dono, vezes, abandonado } if *dono == Some(thread) => {
                    (*dono, *vezes, *abandonado) = (None, 0, true);
                    Some(*id)
                }
                _ => None,
            })
            .collect();
        abandonados.into_iter().for_each(|o| self.despertar(o));
        self.terminar_objeto(t.objeto, codigo);
        let p = self.processos.get_mut(&t.processo).expect("a thread tinha processo");
        p.threads -= 1;
        if p.threads == 0 {
            let codigo = p.codigo.unwrap_or(codigo);
            let p = self.processos.remove(&t.processo).expect("conferido");
            self.sair_do_job(p.job, t.processo, codigo, p.calado);
            p.ficha.into_iter().chain(p.espaco).for_each(|o| self.soltar(o));
            p.handles.into_iter().flatten().for_each(|h| self.soltar_handle(h.objeto));
            self.terminar_objeto(p.objeto, codigo);
            self.processos_mortos.push((t.processo, codigo));
        }
        self.concluir();
    }

    fn terminar_objeto(&mut self, objeto: Id, c: u32) {
        if let Some(Tipo::Processo { codigo, .. } | Tipo::Thread { codigo, .. }) =
            self.objetos.get_mut(&objeto).map(|o| &mut o.tipo)
        {
            *codigo = Some(c);
        }
        self.despertar(objeto);
        self.soltar(objeto);
    }

    /// Encerra todas as threads. O primeiro código dado é o que vale.
    pub fn encerrar_processo(&mut self, processo: Id, codigo: u32) {
        let Some(p) = self.processos.get_mut(&processo) else { return };
        p.codigo.get_or_insert(codigo);
        if p.threads == 0 {
            // Ainda em construção: não há thread cuja saída o encerre.
            let p = self.processos.remove(&processo).expect("conferido");
            self.sair_do_job(p.job, processo, codigo, p.calado);
            p.ficha.into_iter().chain(p.espaco).for_each(|o| self.soltar(o));
            p.handles.into_iter().flatten().for_each(|h| self.soltar_handle(h.objeto));
            self.terminar_objeto(p.objeto, codigo);
            self.processos_mortos.push((processo, codigo));
            self.concluir();
            return;
        }
        self.threads_do(processo).into_iter().for_each(|t| self.encerrar_thread(t, codigo));
    }

    pub fn processos_vivos(&self) -> usize {
        self.processos.len()
    }

    /// Se o processo ainda tem ou pode ter threads.
    pub fn vivo(&self, processo: Id) -> bool {
        self.processos.contains_key(&processo)
    }

    pub fn processo_da(&self, thread: Id) -> Option<Id> {
        self.threads.get(&thread).map(|t| t.processo)
    }

    // Classe e nível ficam no objeto e continuam valendo depois do fim, como no Windows.

    pub fn classe(&self, objeto: Id) -> Result<Classe, Erro> {
        match self.tipo(objeto) {
            Some(Tipo::Processo { classe, .. }) => Ok(*classe),
            _ => Err(Erro::TipoErrado),
        }
    }

    /// Diferença entre a prioridade da thread e a classe atual do processo.
    pub fn nivel(&self, objeto: Id) -> Result<i32, Erro> {
        match self.tipo(objeto) {
            Some(Tipo::Thread { extremo: Some(e), .. }) => Ok(*e),
            Some(Tipo::Thread { base, processo, .. }) => {
                Ok(i32::from(*base) - self.classe(*processo)? as i32)
            }
            _ => Err(Erro::TipoErrado),
        }
    }

    pub fn mudar_classe(&mut self, objeto: Id, nova: Classe) -> Result<(), Erro> {
        let Some(&Tipo::Processo { id, .. }) = self.tipo(objeto) else {
            return Err(Erro::TipoErrado);
        };
        // Só as threads vivas acompanham a classe.
        let niveis: Vec<(Id, i32)> = self
            .threads_do(id)
            .into_iter()
            .filter_map(|t| self.objeto_da_thread(t))
            .map(|o| (o, self.nivel(o).expect("thread")))
            .collect();
        if let Some(Tipo::Processo { classe, .. }) = self.objetos.get_mut(&objeto).map(|o| &mut o.tipo) {
            *classe = nova;
        }
        niveis.into_iter().for_each(|(o, n)| self.por_nivel(o, n));
        Ok(())
    }

    /// Muda a prioridade da thread em relação à classe do processo.
    pub fn mudar_nivel(&mut self, objeto: Id, novo: i32) -> Result<(), Erro> {
        let Some(&Tipo::Thread { processo, .. }) = self.tipo(objeto) else {
            return Err(Erro::TipoErrado);
        };
        let novo = ajustar_nivel(self.classe(processo)?, novo).ok_or(Erro::Parametro)?;
        self.por_nivel(objeto, novo);
        Ok(())
    }

    fn por_nivel(&mut self, objeto: Id, nivel: i32) {
        let Some(&Tipo::Thread { id, processo, .. }) = self.tipo(objeto) else { return };
        let nova = base(self.classe(processo).expect("a thread mantém o processo"), nivel);
        if let Some(Tipo::Thread { base, extremo, .. }) = self.objetos.get_mut(&objeto).map(|o| &mut o.tipo) {
            *base = nova;
            *extremo = (nivel.abs() == NIVEL_CRITICO).then_some(nivel);
        }
        if let Some(t) = self.threads.get_mut(&id) {
            t.prioridade = nova;
            t.aumento = 0;
            self.escala.mudar(id, nova, self.agora);
        }
    }

    /// Prioridade base de uma thread viva.
    pub fn prioridade(&self, thread: Id) -> Option<u8> {
        self.threads.get(&thread).map(|t| t.prioridade - t.aumento)
    }

    pub fn objeto_do_processo(&self, processo: Id) -> Option<Id> {
        self.processos.get(&processo).map(|p| p.objeto)
    }

    pub fn objeto_da_thread(&self, thread: Id) -> Option<Id> {
        self.threads.get(&thread).map(|t| t.objeto)
    }

    pub fn threads_do(&self, processo: Id) -> Vec<Id> {
        self.threads.iter().filter(|(_, t)| t.processo == processo).map(|(i, _)| *i).collect()
    }

    // --- jobs ---

    pub fn job(&self, objeto: Id) -> Result<&Job, Erro> {
        match self.tipo(objeto) {
            Some(Tipo::Job(j)) => Ok(j),
            _ => Err(Erro::TipoErrado),
        }
    }

    fn job_mut(&mut self, objeto: Id) -> &mut Job {
        match self.objetos.get_mut(&objeto).map(|o| &mut o.tipo) {
            Some(Tipo::Job(j)) => j,
            _ => unreachable!("conferido antes"),
        }
    }

    /// O job e todos os de fora dele.
    fn cadeia(&self, de: Option<Id>) -> Vec<Id> {
        core::iter::successors(de, |j| self.job(*j).ok()?.pai).collect()
    }

    /// Se o processo está no job, direto ou por um de dentro. Sem job, se está em algum.
    pub fn no_job(&self, processo: Id, job: Option<Id>) -> bool {
        let dele = self.processos.get(&processo).and_then(|p| p.job);
        match job {
            Some(j) => self.cadeia(dele).contains(&j),
            None => dele.is_some(),
        }
    }

    pub fn processos_do_job(&self, job: Id) -> Vec<Id> {
        self.processos.keys().copied().filter(|p| self.no_job(*p, Some(job))).collect()
    }

    /// Põe o processo no job. Se ele já está em outro, o novo precisa ficar por dentro dele.
    pub fn associar(&mut self, job: Id, processo: Id) -> Result<(), Erro> {
        self.job(job)?;
        let p = self.processos.get(&processo).ok_or(Erro::Terminou)?;
        let atual = p.job;
        if self.no_job(processo, Some(job)) {
            return Ok(());
        }
        let mut novo_pai = None;
        if let Some(fora) = atual {
            let j = self.job(job)?;
            if !self.cadeia(Some(job)).contains(&fora) {
                // Só um job que nunca foi usado pode ganhar um pai.
                if j.pai.is_some() || j.total > 0 {
                    return Err(Erro::Terminou);
                }
                self.job_mut(job).pai = Some(fora);
                self.objetos.get_mut(&fora).expect("em uso").referencias += 1;
                novo_pai = Some(fora);
            }
        }
        let r = self.entrar(job, processo, atual);
        // Uma recusa não deixa rastro.
        if let (Err(_), Some(fora)) = (r, novo_pai) {
            self.job_mut(job).pai = None;
            self.soltar(fora);
        }
        r
    }

    /// Conta o processo no job e nos de fora que ainda não o contavam.
    fn entrar(&mut self, job: Id, processo: Id, antes: Option<Id>) -> Result<(), Erro> {
        let ja = self.cadeia(antes);
        let novos: Vec<Id> = self.cadeia(Some(job)).into_iter().filter(|j| !ja.contains(j)).collect();
        for &j in &novos {
            let x = self.job(j)?;
            if x.limites.ativos.is_some_and(|m| x.ativos >= m) {
                self.avisar_do_job(j, aviso::ATIVOS_DEMAIS, 0);
                return Err(Erro::Cota);
            }
            // O tempo dele já acabou.
            if x.acaba_em.is_some_and(|a| x.tempo >= a) {
                return Err(Erro::Cota);
            }
        }
        for &j in &novos {
            let x = self.job_mut(j);
            x.ativos += 1;
            x.total += 1;
        }
        self.objetos.get_mut(&job).expect("conferido").referencias += 1;
        let p = self.processos.get_mut(&processo).expect("conferido");
        p.job = Some(job);
        let paginas = p.paginas;
        self.anotar_picos(Some(job), paginas);
        novos.iter().for_each(|j| self.avisar_do_job(*j, aviso::ENTROU, processo));
        self.avisar_se_nao_cabe(&novos, processo);
        if let Some(a) = antes {
            self.soltar(a);
        }
        Ok(())
    }

    /// Processo recém-criado herda o job do criador, salvo se o job deixar sair.
    pub fn herdar_job(&mut self, processo: Id, criador: Id, quer_sair: bool) -> Result<(), Erro> {
        let mut destino = self.processos.get(&criador).ok_or(Erro::Terminou)?.job;
        let deixa = |l: Limites| l.sempre_sai || (quer_sair && l.pode_sair);
        // Basta o mais interno deixar; o processo fica no primeiro que não deixa.
        if quer_sair && destino.is_some_and(|j| self.job(j).is_ok_and(|j| !deixa(j.limites))) {
            return Err(Erro::Terminou);
        }
        while let Some(j) = destino.filter(|j| self.job(*j).is_ok_and(|j| deixa(j.limites))) {
            destino = self.job(j)?.pai;
        }
        match destino {
            Some(j) => self.entrar(j, processo, None),
            None => Ok(()),
        }
    }

    pub fn terminar_job(&mut self, job: Id, codigo: u32) -> Result<(), Erro> {
        self.job(job)?;
        for p in self.processos_do_job(job) {
            self.processos.get_mut(&p).expect("listado").calado = true;
            self.encerrar_processo(p, codigo);
        }
        Ok(())
    }

    /// Threads (com o processo) e processos (com o código) encerrados, para o kernel liberar a memória. Quem ainda
    /// está em algum processador fica para depois.
    pub fn recolher(&mut self) -> Encerrados {
        let presas: Vec<Id> = self.cpus.iter().filter_map(|c| c.fisica).collect();
        let (ficam, saem): (Vec<_>, Vec<_>) =
            core::mem::take(&mut self.threads_mortas).into_iter().partition(|t| presas.contains(&t.0));
        let (esperam, fim) = core::mem::take(&mut self.processos_mortos)
            .into_iter()
            .partition(|p| ficam.iter().any(|t| t.1 == p.0));
        (self.threads_mortas, self.processos_mortos) = (ficam, esperam);
        (saem, fim)
    }

    /// Objeto e abertura dos arquivos a fechar.
    pub fn recolher_arquivos(&mut self) -> Vec<(Id, u32)> {
        core::mem::take(&mut self.arquivos_fechados)
    }

    /// Chaves e transações a fechar no registro, e soquetes a fechar na rede.
    pub fn recolher_chaves(&mut self) -> Vec<Tipo> {
        core::mem::take(&mut self.chaves_fechadas)
    }

    /// Seções que ninguém mais usa, para o kernel devolver as páginas.
    pub fn recolher_secoes(&mut self) -> Vec<Id> {
        core::mem::take(&mut self.secoes_mortas)
    }

    // --- tempo, processadores e troca ---

    pub fn agora(&self) -> u64 {
        self.agora
    }

    /// Quantos processadores rodam threads.
    pub fn ligar_processadores(&mut self, n: usize) {
        self.ativas = n.min(MAXIMO_CPUS);
    }

    pub fn processadores(&self) -> usize {
        self.ativas.max(1)
    }

    /// Diz qual processador fala nas próximas chamadas.
    pub fn no_processador(&mut self, n: usize) {
        self.vez = n;
    }

    /// Thread do processador que fala.
    pub fn atual(&self) -> Option<Id> {
        self.cpus[self.vez].atual
    }

    /// Thread cujos registradores estão neste processador, mesmo que já não possa rodar.
    pub fn fisica(&self) -> Option<Id> {
        self.cpus[self.vez].fisica
    }

    /// Falso se outro processador encerrou ou suspendeu a thread que está aqui.
    pub fn pode_seguir(&self) -> bool {
        self.atual().is_some_and(|t| self.rodavel(t))
    }

    /// Se a thread existe, não está suspensa e não espera nada.
    pub fn rodavel(&self, thread: Id) -> bool {
        self.threads.get(&thread).is_some_and(|t| t.espera.is_none() && t.suspensa == 0)
    }

    /// Põe na fila, salvo se a thread ainda está em um processador: ele mesmo cuida dela.
    fn enfileirar(&mut self, thread: Id) {
        if self.cpus.iter().all(|c| c.atual != Some(thread)) {
            self.escala.por(thread, self.threads[&thread].prioridade, self.agora);
        }
    }

    /// Avança o relógio em 1/1024 s. Verdadeiro se convém trocar de thread.
    pub fn pulso(&mut self) -> bool {
        self.avancar(1);
        self.convem_trocar()
    }

    /// Avança o relógio e acorda quem cansou de esperar.
    pub fn avancar(&mut self, pulsos: u64) {
        self.agora += pulsos;
        // Antes das esperas: quem recebe o sinal no último instante não esgotou o tempo.
        self.vencer_todos();
        let vencidas: Vec<Id> = self
            .threads
            .iter()
            .filter(|(_, t)| {
                t.suspensa == 0 && t.espera.as_ref().and_then(|e| e.ate).is_some_and(|a| a <= self.agora)
            })
            .map(|(i, _)| *i)
            .collect();
        vencidas.into_iter().for_each(|t| self.acordar(t, TEMPO_ESGOTADO));
    }

    /// Se a thread pronta pode ser escolhida pelo processador `n`.
    fn cabe(threads: &BTreeMap<Id, Thread>, cpus: &[Cpu], n: usize, t: Id) -> bool {
        // Os registradores de quem ainda está em outro processador não foram guardados.
        threads[&t].afinidade & 1 << n != 0
            && cpus.iter().enumerate().all(|(i, c)| i == n || c.fisica != Some(t))
    }

    /// Pulsos que a thread atual já gastou da sua vez.
    fn gastos(&self) -> u64 {
        let c = &self.cpus[self.vez];
        c.atual.map_or(0, |t| self.threads[&t].gastos) + self.agora - c.inicio
    }

    pub fn convem_trocar(&self) -> bool {
        let c = &self.cpus[self.vez];
        if c.fisica.is_some() && !self.pode_seguir() {
            return true;
        }
        let Some(maior) = self.escala.maior(|t| Self::cabe(&self.threads, &self.cpus, self.vez, t)) else {
            return c.atual.is_some_and(|t| self.threads[&t].afinidade & 1 << self.vez == 0);
        };
        let Some(t) = c.atual.and_then(|t| self.threads.get(&t)) else { return true };
        maior > t.prioridade || t.afinidade & 1 << self.vez == 0 || self.gastos() >= FATIA
    }

    /// Escolhe quem roda agora neste processador. `None` quer dizer que não há nada a fazer.
    pub fn trocar(&mut self) -> Option<Id> {
        let gastos = self.gastos();
        let (vez, agora) = (self.vez, self.agora);
        let antes = self.cpus[vez].fisica.take();
        if let Some(a) = self.cpus[vez].atual.take().filter(|a| self.threads.contains_key(a)) {
            let maior = self.escala.maior(|t| Self::cabe(&self.threads, &self.cpus, vez, t));
            let roda = self.rodavel(a);
            let t = self.threads.get_mut(&a).expect("conferida");
            // O aumento por ter acordado some um nível a cada fatia.
            t.perder_aumento(gastos / FATIA);
            if roda && gastos < FATIA && maior.is_some_and(|m| m > t.prioridade) {
                // Foi interrompida por alguém mais importante: volta à frente, com o que restava.
                t.gastos = gastos;
                self.escala.devolver(a, t.prioridade, agora);
            } else {
                t.gastos = 0;
                if roda {
                    self.escala.por(a, t.prioridade, agora);
                }
            }
        }
        let nova = self.escala.proxima(agora, |t| Self::cabe(&self.threads, &self.cpus, vez, t));
        self.cpus[vez] = Cpu { atual: nova, fisica: nova, inicio: agora };
        // Quem saiu daqui pode servir a outro processador.
        self.escala.novas |= antes != nova;
        nova
    }

    /// Processadores que precisam ser avisados para trocar de thread, um por bit.
    pub fn avisos(&mut self) -> u64 {
        if !core::mem::take(&mut self.escala.novas) {
            return 0;
        }
        let n = self.processadores();
        let mut avisar = 0u64;
        // Prioridade do que cada um roda; -1 é livre.
        let mut rodam: Vec<i32> = Vec::new();
        for (i, c) in self.cpus[..n].iter().enumerate() {
            let segue = c.atual.filter(|t| self.rodavel(*t) && self.threads[t].afinidade & 1 << i != 0);
            if c.fisica.is_some() && segue.is_none() {
                avisar |= 1 << i;
            }
            rodam.push(segue.map_or(-1, |t| self.threads[&t].prioridade.into()));
        }
        for (t, p) in self.escala.prontas() {
            let melhor = (0..n)
                .filter(|&i| rodam[i] < p.into() && Self::cabe(&self.threads, &self.cpus, i, t))
                // Entre iguais, este processador, que não precisa de aviso.
                .min_by_key(|&i| (rodam[i], i != self.vez));
            if let Some(i) = melhor {
                rodam[i] = p.into();
                avisar |= 1 << i;
            } else if rodam.iter().all(|r| *r >= p.into()) {
                break;
            }
        }
        avisar & !(1 << self.vez)
    }

    // --- afinidade e aumento ---

    fn todos(&self) -> u64 {
        (1 << self.processadores()) - 1
    }

    /// Processadores em que o processo pode rodar e os que existem.
    pub fn afinidade(&self, processo: Id) -> Result<(u64, u64), Erro> {
        let p = self.processos.get(&processo).ok_or(Erro::Terminou)?;
        Ok((p.afinidade & self.todos(), self.todos()))
    }

    pub fn mudar_afinidade(&mut self, processo: Id, mascara: u64) -> Result<(), Erro> {
        if mascara == 0 || mascara & !self.todos() != 0 {
            return Err(Erro::Parametro);
        }
        self.processos.get_mut(&processo).ok_or(Erro::Terminou)?.afinidade = mascara;
        for t in self.threads.values_mut().filter(|t| t.processo == processo) {
            t.afinidade = mascara;
        }
        self.escala.novas = true;
        Ok(())
    }

    /// Devolve a anterior.
    pub fn mudar_afinidade_da_thread(&mut self, thread: Id, mascara: u64) -> Result<u64, Erro> {
        let todos = self.todos();
        let t = self.threads.get_mut(&thread).ok_or(Erro::Terminou)?;
        if mascara == 0 || mascara & !(self.processos[&t.processo].afinidade & todos) != 0 {
            return Err(Erro::Parametro);
        }
        self.escala.novas = true;
        Ok(core::mem::replace(&mut t.afinidade, mascara) & todos)
    }

    /// Se o aumento por ter acordado está desligado na thread.
    pub fn sem_aumento(&self, thread: Id) -> Result<bool, Erro> {
        self.threads.get(&thread).map(|t| t.sem_aumento).ok_or(Erro::Terminou)
    }

    pub fn mudar_aumento(&mut self, thread: Id, sem: bool) -> Result<(), Erro> {
        self.threads.get_mut(&thread).ok_or(Erro::Terminou)?.sem_aumento = sem;
        Ok(())
    }

    pub fn processo_sem_aumento(&self, processo: Id) -> Result<bool, Erro> {
        self.processos.get(&processo).map(|p| p.sem_aumento).ok_or(Erro::Terminou)
    }

    pub fn mudar_aumento_do_processo(&mut self, processo: Id, sem: bool) -> Result<(), Erro> {
        self.processos.get_mut(&processo).ok_or(Erro::Terminou)?.sem_aumento = sem;
        for t in self.threads.values_mut().filter(|t| t.processo == processo) {
            t.sem_aumento = sem;
        }
        Ok(())
    }
}
