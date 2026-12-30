//! Pedidos de entrada e saída em arquivos (specs K06 e K07).
//!
//! Uma thread do kernel é a única dona do volume. Os programas põem pedidos em uma fila; enquanto
//! o disco trabalha, a dona dorme e os outros rodam. Um pedido que sai da lista foi cancelado: a
//! dona percebe antes de tocar na memória do programa.
//!
//! O volume do sistema é o C:. Cada disco USB ganha a primeira letra livre a partir de D: (spec K11).

use crate::celula::Celula;
use crate::processos::{self, com, Exec};
use crate::disco::{self, Disco, Pedido as AoDisco};
use crate::espaco::Falta;
use crate::{despejo, diga, energia, mapeados, memoria, rastro, relogio, trava, usb};
use alloc::boxed::Box;
use alloc::collections::{BTreeMap, VecDeque};
use alloc::string::String;
use alloc::vec::Vec;
use basculante_comum::arquivos::{Arquivos, Disposicao, NO_FIM};
use basculante_comum::cache::{self, FalhaDeDisco};
use basculante_comum::estado::{Erro, Id, Tipo, TEMPO_ESGOTADO};
use basculante_comum::rastro::FALHA_DE_DISCO;
use basculante_comum::seguranca::{Descritor, Ficha};
use basculante_comum::registro::disco::Guarda;
use basculante_comum::registro::Registro;
use basculante_comum::regioes::Acesso;
use basculante_comum::volume::{Falha, Formato, Volume};

/// Leituras e gravações andam aos pedaços, para o cancelamento valer logo.
const PEDACO: usize = 64 << 10;
/// Uma mudança vai ao disco no máximo este tempo depois.
const ESPERA_PARA_GRAVAR: u64 = 1000;
/// Quanto se lê adiante quando a leitura segue em ordem.
const ADIANTE: u64 = 256 << 10;
const MAXIMO_PEDIDOS: usize = 4096;

/// Usa e avança a posição guardada no arquivo.
pub const NA_POSICAO: u64 = u64::MAX - 1;

// Códigos de erro públicos do Windows.
const SEM_ACESSO_A_MEMORIA: u32 = 998;
/// `ERROR_SWAPERROR`: o disco não entregou uma página da memória do programa.
const PAGINA_NAO_VEIO: u32 = 999;
const CABE_POUCO: u32 = 122;
pub const CANCELADO: u32 = 995;
pub const PENDENTE: u32 = 997;
const CAMINHO_INEXISTENTE: u32 = 3;
const OUTRO_DISCO: u32 = 17;
const EM_USO: u32 = 32;
const NAO_TRAVADA: u32 = 158;
/// Interno: o pedido fica para quando algo mudar.
const ESPERAR: u32 = u32::MAX;
/// Quanto se junta, no máximo, entre dois pedidos de avisos.
const MAXIMO_AVISOS: u64 = 1 << 20;
const DESLIGADO: u32 = 1167;
pub const NADA_A_CANCELAR: u32 = 1168;

/// Falha de arquivo, como o programa a recebe: um número negativo com o código do Windows.
pub fn falha(codigo: u32) -> u64 {
    -(1000 + i64::from(codigo)) as u64
}

/// A ficha de quem pede, copiada na hora do pedido, e as permissões que quer no que criar.
#[derive(Default, Clone)]
pub struct DeQuem {
    pub ficha: Option<Ficha>,
    pub dado: Option<Descritor>,
}

impl DeQuem {
    pub fn agora(dado: Option<Descritor>) -> Self {
        DeQuem { ficha: com(|x| { let (_, p) = x.quem(); x.estado.valendo(p).cloned() }), dado }
    }
}

pub enum Op {
    Abrir { caminho: String, acesso: u32, compartilha: u32, disposicao: Disposicao, opcoes: u32, herda: bool, de: DeQuem },
    Ler,
    Gravar,
    /// Trava `n` bytes a partir de `pos`.
    Travar { exclusiva: bool, espera: bool },
    Destravar,
    /// O que mudou em uma pasta, agora ou quando mudar.
    Avisos { arvore: bool, filtro: u32 },
    /// Tamanho, posição e outras coisas de um arquivo aberto.
    NoAberto { qual: u64, valor: u64 },
    /// Lê as três datas, ou troca pelas dadas.
    Datas(Option<[u64; 3]>),
    NoCaminho { qual: u64, a: String, b: String, valor: u64, de: DeQuem },
    /// Ler ou trocar partes das permissões de um arquivo aberto.
    Permissoes { quais: u32 },
    Proteger { quais: u32, novo: Descritor, automatica: bool, de: DeQuem },
    Fechar,
    /// O processo acabou; o que ele travou fica livre.
    FimDoProcesso(Id),
    /// O processo fechou o último handle deste arquivo, que outro ainda usa.
    Largou(Id),
    Descarregar,
    /// Seções ligadas a arquivos.
    Mapa(mapeados::Op),
    /// Entregar um resultado cujo lugar é uma página de arquivo que não está na memória.
    Entregar(Box<Pedido>, u32, u64),
    /// Falta memória: o cache deve encolher.
    Aperto,
    /// Um disco USB ficou pronto, ou saiu o que tinha este número de série.
    Chegou,
    Saiu(u32),
    /// O registro tem o que guardar.
    Registro,
    /// Guardar tudo e então desligar, reiniciar ou suspender.
    Energia(energia::Modo),
    /// O programa inicial terminou com este código.
    Desligar(u32),
}

pub struct Pedido {
    pub op: Op,
    pub objeto: Id,
    pub aberto: u32,
    /// Memória do programa.
    pub onde: u64,
    pub n: u64,
    pub pos: u64,
    /// Estrutura do programa que recebe o resultado; zero se a thread espera por ele.
    pub sobreposto: u64,
    /// O que sinalizar no fim.
    pub evento: Id,
    pub thread: Id,
    pub processo: Id,
    pub resultado: Option<u64>,
}

impl Op {
    /// Só para as operações em um arquivo já aberto.
    fn copiar(&self) -> Op {
        match self {
            Op::Ler => Op::Ler,
            Op::Gravar => Op::Gravar,
            Op::Fechar => Op::Fechar,
            Op::Travar { exclusiva, espera } => Op::Travar { exclusiva: *exclusiva, espera: *espera },
            Op::Destravar => Op::Destravar,
            Op::Largou(p) => Op::Largou(*p),
            Op::Avisos { arvore, filtro } => Op::Avisos { arvore: *arvore, filtro: *filtro },
            Op::NoAberto { qual, valor } => Op::NoAberto { qual: *qual, valor: *valor },
            Op::Datas(d) => Op::Datas(*d),
            Op::Permissoes { quais } => Op::Permissoes { quais: *quais },
            Op::Proteger { quais, novo, automatica, de } => {
                Op::Proteger { quais: *quais, novo: novo.clone(), automatica: *automatica, de: de.clone() }
            }
            _ => unreachable!("não é de um arquivo aberto"),
        }
    }
}

impl Pedido {
    pub fn novo(op: Op) -> Self {
        Pedido {
            op, objeto: 0, aberto: 0, onde: 0, n: 0, pos: 0, sobreposto: 0, evento: 0, thread: 0, processo: 0,
            resultado: None,
        }
    }
}

/// Pedidos feitos e ainda não terminados.
#[derive(Default)]
pub struct Fila {
    pedidos: BTreeMap<u64, Pedido>,
    ordem: VecDeque<u64>,
    proximo: u64,
    /// Conta os pedidos em `ordem`.
    chegou: Id,
    /// A interrupção do disco liga.
    pub disco: Id,
    /// Abertos, leituras e gravações no disco e blocos no cache, para os testes.
    pub contas: [u64; 4],
    /// Já se pediu para o cache encolher.
    aperto: bool,
    /// Volumes que existem; o bit 0 é o A:.
    pub letras: u32,
}

impl Fila {
    pub fn total(&self) -> usize {
        self.pedidos.len()
    }
}

impl Exec {
    fn enfileirar(&mut self, p: Pedido) -> Result<u64, Erro> {
        let f = self.arquivos.as_mut().ok_or(Erro::NaoSuportado)?;
        if f.pedidos.len() >= MAXIMO_PEDIDOS && p.thread != 0 {
            return Err(Erro::Limite);
        }
        f.proximo += 1;
        f.pedidos.insert(f.proximo, p);
        f.ordem.push_back(f.proximo);
        let (id, chegou) = (f.proximo, f.chegou);
        self.estado.soltar_semaforo(chegou, 1)?;
        Ok(id)
    }

    /// Pedido sem ninguém à espera.
    pub fn mandar(&mut self, op: Op, aberto: u32) {
        let r = self.enfileirar(Pedido { aberto, ..Pedido::novo(op) });
        assert!(r.is_ok(), "pedido interno recusado");
    }

    /// Falta memória. Se o cache tem o que devolver, pede que devolva.
    pub fn apertar_cache(&mut self) {
        if self.arquivos.as_mut().is_some_and(|f| f.contas[3] > 128 && !core::mem::replace(&mut f.aperto, true)) {
            self.mandar(Op::Aperto, 0);
        }
    }

    pub fn desligar(&mut self, codigo: u32) {
        self.mandar(Op::Desligar(codigo), 0);
    }

    /// Objeto, número da abertura e se é assíncrono. O handle precisa ter algum dos acessos.
    pub fn arquivo(&self, p: Id, h: u32, acesso: u32) -> Result<(Id, u32, bool), Erro> {
        let h = self.estado.handle(p, h)?;
        let Some(&Tipo::Arquivo { aberto, assincrono, .. }) = self.estado.tipo(h.objeto) else {
            return Err(Erro::TipoErrado);
        };
        if acesso != 0 && h.acesso & acesso == 0 {
            return Err(Erro::AcessoNegado);
        }
        Ok((h.objeto, aberto, assincrono))
    }

    /// Entrega o resultado ao programa e esquece o pedido.
    fn entregar(&mut self, p: Pedido, codigo: u32, n: u64) {
        if self.por_resultado(&p, codigo, n).is_some() {
            // Só a dona dos volumes pode trazer o lugar dele.
            self.mandar(Op::Entregar(Box::new(p), codigo, n), 0);
        } else {
            self.concluir(p);
        }
    }

    /// Põe o resultado na memória do programa, ou diz o que falta para isso.
    fn por_resultado(&mut self, p: &Pedido, codigo: u32, n: u64) -> Option<Falta> {
        // O programa pode ter acabado ou liberado a memória; nesse caso ninguém vai olhar.
        let mut b = [0; 16];
        b[..8].copy_from_slice(&u64::from(codigo).to_le_bytes());
        b[8..].copy_from_slice(&n.to_le_bytes());
        // Pode correr no meio de uma chamada de outra thread: a falta dela fica como estava.
        let dela = self.tirar_falta();
        let r = self.copiar_ao_usuario(p.processo, p.sobreposto, &b).err().and_then(|_| self.tirar_falta());
        if let (Some(f), Some(t)) = (dela, self.estado.atual()) {
            self.faltas.insert(t, f);
        }
        r
    }

    fn concluir(&mut self, p: Pedido) {
        let _ = self.estado.mudar_evento(if p.evento != 0 { p.evento } else { p.objeto }, true);
        self.largar(p);
    }

    fn largar(&mut self, p: Pedido) {
        for o in [p.evento, p.objeto] {
            if o != 0 {
                self.estado.soltar(o);
            }
        }
    }

    fn fila(&mut self) -> &mut Fila {
        self.arquivos.as_mut().expect("há volume")
    }

    pub fn vivo(&mut self, id: u64) -> bool {
        self.fila().pedidos.get(&id).is_some_and(|p| p.resultado.is_none())
    }

    fn terminar(&mut self, id: u64, r: Result<u64, u32>) {
        if !self.vivo(id) {
            return;
        }
        let f = self.fila();
        let p = f.pedidos.get_mut(&id).expect("vivo");
        if p.sobreposto == 0 {
            p.resultado = Some(r.unwrap_or_else(falha));
            let (e, sozinho) = (p.evento, p.thread == 0);
            if sozinho {
                f.pedidos.remove(&id);
            } else {
                let _ = self.estado.mudar_evento(e, true);
            }
            return;
        }
        let p = f.pedidos.remove(&id).expect("vivo");
        match r {
            Ok(n) => self.entregar(p, 0, n),
            Err(c) => self.entregar(p, c, 0),
        }
    }

    /// Cancela os pedidos escolhidos e diz quantos eram. Quando volta, a memória do programa não
    /// é mais tocada por eles.
    fn cancelar(&mut self, quais: impl Fn(&Pedido) -> bool) -> usize {
        self.interromper(quais, |_| Err(CANCELADO))
    }

    /// Como `cancelar`, com outra resposta.
    fn interromper(&mut self, quais: impl Fn(&Pedido) -> bool, resposta: impl Fn(&Pedido) -> Result<u64, u32>) -> usize {
        let Some(f) = &self.arquivos else { return 0 };
        let lista: Vec<_> =
            f.pedidos.iter().filter(|(_, p)| p.resultado.is_none() && p.thread != 0 && quais(p)).map(|(id, p)| (*id, resposta(p))).collect();
        lista.iter().for_each(|(id, r)| self.terminar(*id, *r));
        lista.len()
    }

    /// Cancela pedidos assíncronos deste processo no arquivo.
    pub fn cancelar_do_arquivo(&mut self, processo: Id, objeto: Id, sobreposto: u64, thread: Option<Id>) -> usize {
        self.cancelar(|p| {
            p.processo == processo
                && p.objeto == objeto
                && p.sobreposto != 0
                && (sobreposto == 0 || p.sobreposto == sobreposto)
                && thread.is_none_or(|t| p.thread == t)
        })
    }

    /// Interrompe a leitura, a gravação ou a trava pela qual a thread espera.
    pub fn cancelar_espera(&mut self, thread: Id) -> usize {
        self.cancelar(|p| p.thread == thread && p.sobreposto == 0 && matches!(p.op, Op::Ler | Op::Gravar | Op::Travar { .. } | Op::Avisos { .. }))
    }

    /// Uma thread que acabou leva junto o que pediu.
    pub fn cancelar_da_thread(&mut self, thread: Id) {
        self.cancelar(|p| p.thread == thread);
        let Some(f) = &mut self.arquivos else { return };
        let restos: Vec<u64> = f.pedidos.iter().filter(|p| p.1.thread == thread).map(|p| *p.0).collect();
        for id in restos {
            let p = self.fila().pedidos.remove(&id).expect("listado");
            self.largar(p);
        }
    }

    /// Fecha no volume os arquivos cujo último handle se foi.
    pub fn recolher_arquivos(&mut self) {
        for (objeto, aberto) in self.estado.recolher_arquivos() {
            // Cada tipo de pedido acaba de um jeito (medido).
            self.interromper(|p| p.objeto == objeto, |p| match p.op {
                Op::Travar { .. } => Err(NAO_TRAVADA),
                Op::Avisos { .. } => Ok(0),
                _ => Err(CANCELADO),
            });
            self.mandar(Op::Fechar, aberto);
        }
    }
}

/// Faz o pedido e espera a resposta. Não pode haver memória alocada na pilha de quem chama.
pub fn pedir(p: Pedido) -> Result<u64, Erro> {
    let (id, evento) = com(|x| {
        let (thread, processo) = x.quem();
        let evento = x.estado.criar_solto(Tipo::Evento { sinal: false, manual: true });
        if p.objeto != 0 {
            x.estado.segurar(p.objeto);
        }
        let objeto = p.objeto;
        let r = x.enfileirar(Pedido { thread, processo, evento, sobreposto: 0, ..p });
        if r.is_err() {
            x.estado.soltar(evento);
            x.estado.soltar(objeto);
        }
        r.map(|id| (id, evento))
    })?;
    processos::dormir(evento, None);
    com(|x| {
        let p = x.fila().pedidos.remove(&id).expect("pedido sem resposta");
        let r = p.resultado.expect("acordou antes da resposta");
        x.largar(p);
        Ok(r)
    })
}

/// Faz o pedido e volta logo. A estrutura do programa tem situação, bytes, posição e evento.
pub fn pedir_sem_esperar(mut p: Pedido) -> Result<u64, Erro> {
    com(|x| {
        let (thread, processo) = x.quem();
        let mut b = [0; 32];
        x.copiar_do_usuario(processo, p.sobreposto, &mut b)?;
        let campo = |i: usize| u64::from_le_bytes(b[i * 8..][..8].try_into().expect("oito bytes"));
        p.pos = campo(2);
        // Só o bit 0 pode sobrar: o Windows o usa para outra coisa.
        let h = campo(3) & !1;
        if h != 0 {
            p.evento = x.estado.para(processo, processos::handle(h)?, basculante_comum::acessos::Operacao::MudarEvento)?;
        }
        b[..8].copy_from_slice(&u64::from(PENDENTE).to_le_bytes());
        b[8..16].fill(0);
        x.copiar_ao_usuario(processo, p.sobreposto, &b[..16])?;
        let (evento, objeto) = (p.evento, p.objeto);
        x.estado.mudar_evento(if evento != 0 { evento } else { objeto }, false)?;
        for o in [evento, objeto] {
            if o != 0 {
                x.estado.segurar(o);
            }
        }
        if let Err(e) = x.enfileirar(Pedido { thread, processo, ..p }) {
            x.estado.soltar(objeto);
            if evento != 0 {
                x.estado.soltar(evento);
            }
            return Err(e);
        }
        Ok(falha(PENDENTE))
    })
}

/// O disco visto pelo volume. Só a dona do volume o usa, porque dorme durante os pedidos.
pub struct DoVolume {
    d: Disco,
    sinal: Id,
}

impl DoVolume {
    fn pedir(&mut self, p: AoDisco) -> Result<(), FalhaDeDisco> {
        self.d.pedir_dormindo(p, self.sinal).map_err(|m| {
            diga!("[kernel] arquivos: {m} em {p:?}");
            let setor = if let AoDisco::Ler { setor, .. } | AoDisco::Gravar { setor, .. } = p { setor } else { 0 };
            rastro::anotar(FALHA_DE_DISCO, 0, setor, matches!(p, AoDisco::Gravar { .. }).into());
            FalhaDeDisco
        })
    }

    /// Vários trechos de uma vez, seguidos na memória a partir de `onde`.
    fn varios(&mut self, trechos: &[(u64, usize)], mut onde: u64, qual: fn(u64, u64, u32) -> AoDisco) -> Result<(), FalhaDeDisco> {
        if let [(setor, n)] = *trechos {
            return self.pedir(qual(setor, onde, n as u32));
        }
        let pedidos = trechos.iter().map(|(setor, n)| {
            let p = qual(*setor, onde, *n as u32);
            onde += *n as u64;
            p
        });
        self.d.varios_dormindo(pedidos, self.sinal).map_err(|m| {
            let grava = matches!(qual(0, 0, 0), AoDisco::Gravar { .. });
            diga!("[kernel] arquivos: {m} em um de {} pedidos", trechos.len());
            rastro::anotar(FALHA_DE_DISCO, 0, trechos[0].0, grava.into());
            FalhaDeDisco
        })
    }
}

impl cache::Disco for DoVolume {
    fn ler(&mut self, setor: u64, b: &mut [u8]) -> Result<(), FalhaDeDisco> {
        // O disco só alcança o que está no espelho; uma pilha passa por uma cópia.
        if !memoria::no_espelho(b.as_ptr()) {
            let mut copia = alloc::vec![0; b.len()];
            self.ler(setor, &mut copia)?;
            b.copy_from_slice(&copia);
            return Ok(());
        }
        self.pedir(AoDisco::Ler { setor, onde: memoria::fisico(b.as_mut_ptr()), bytes: b.len() as u32 })
    }
    fn gravar(&mut self, setor: u64, b: &[u8]) -> Result<(), FalhaDeDisco> {
        if !memoria::no_espelho(b.as_ptr()) {
            return self.gravar(setor, &b.to_vec());
        }
        self.pedir(AoDisco::Gravar { setor, onde: memoria::fisico(b.as_ptr()), bytes: b.len() as u32 })
    }
    fn ler_varios(&mut self, trechos: &[(u64, usize)], b: &mut [u8]) -> Result<(), FalhaDeDisco> {
        if !memoria::no_espelho(b.as_ptr()) {
            let mut copia = alloc::vec![0; b.len()];
            self.ler_varios(trechos, &mut copia)?;
            b.copy_from_slice(&copia);
            return Ok(());
        }
        self.varios(trechos, memoria::fisico(b.as_mut_ptr()), |setor, onde, bytes| AoDisco::Ler { setor, onde, bytes })
    }
    fn gravar_varios(&mut self, trechos: &[(u64, usize)], b: &[u8]) -> Result<(), FalhaDeDisco> {
        if !memoria::no_espelho(b.as_ptr()) {
            return self.gravar_varios(trechos, &b.to_vec());
        }
        self.varios(trechos, memoria::fisico(b.as_ptr()), |setor, onde, bytes| AoDisco::Gravar { setor, onde, bytes })
    }
    fn barreira(&mut self) -> Result<(), FalhaDeDisco> {
        // Sem este recurso, o que o disco confirma já está guardado.
        if self.d.adia { self.pedir(AoDisco::Guardar) } else { Ok(()) }
    }
    fn setores(&self) -> u64 {
        self.d.setores
    }
}

pub type Arq = Arquivos<DoVolume>;

/// Se há um disco com volume, cria a fila e a thread dona dele.
pub fn iniciar() {
    if !disco::ha_volume() {
        com(|x| x.registro.entregar(&mut x.estado, Registro::sem_disco()));
        if !usb::ha_controlador() {
            return;
        }
    }
    com(|x| {
        let chegou = x.estado.criar_solto(Tipo::Semaforo { atual: 0, maximo: u32::MAX });
        let disco = x.estado.criar_solto(Tipo::Evento { sinal: false, manual: false });
        x.arquivos = Some(Fila { chegou, disco, ..Fila::default() });
        x.criar_thread_do_kernel(trabalhar).expect("thread dos arquivos");
    });
}

/// Discos USB prontos, à espera da dona dos volumes.
static NOVOS: Celula<Vec<(Disco, usb::Chave)>> = Celula::nova(Vec::new());

pub fn chegou_disco(d: Disco, k: usb::Chave) {
    NOVOS.com(|n| n.push((d, k)));
    com(|x| x.mandar(Op::Chegou, 0));
}
pub fn saiu_disco(k: usb::Chave) {
    com(|x| x.mandar(Op::Saiu(k.serie), 0));
}

struct Removivel {
    a: Arq,
    serie: u32,
    /// Já se avisou que ele não aceita gravações.
    falhou: bool,
}

/// Marca os números de arquivos abertos que não são do volume do sistema.
const DE_FORA: u32 = 1 << 31;

/// O que a dona dos volumes usa enquanto atende um pedido.
struct Trabalho {
    buf: Vec<u8>,
    /// Começo e quanto já foi de uma leitura ou gravação que parou para trazer uma página.
    andamento: Option<(u64, u64)>,
}

struct Volumes {
    /// O C: e o registro, ou o erro de quem tentar usá-lo.
    sistema: Result<(Arq, Option<Guarda>), u32>,
    /// Pela posição da letra no alfabeto.
    outros: BTreeMap<u8, Removivel>,
    /// Arquivos abertos nos outros volumes: número de série do disco e o número lá dentro.
    de_fora: BTreeMap<u32, (u32, u32)>,
    proximo: u32,
}

/// Separa a letra, se o caminho começa com uma: `D:\\x` vira 3 e `\\x`.
fn separar(caminho: &str) -> (u8, &str) {
    match caminho.as_bytes() {
        [l, b':', resto @ ..] if l.is_ascii_alphabetic() && matches!(resto, [] | [b'\\' | b'/', ..]) => {
            (l.to_ascii_uppercase() - b'A', if resto.is_empty() { "\\" } else { &caminho[2..] })
        }
        _ => (SISTEMA, caminho),
    }
}
const SISTEMA: u8 = 2;

impl Volumes {
    fn anotar_letras(&self) {
        let c = u32::from(self.sistema.is_ok()) << SISTEMA;
        let letras = self.outros.keys().fold(c, |v, l| v | 1 << l);
        com(|x| x.fila().letras = letras);
    }

    fn montar(&mut self, sinal: Id) {
        while let Some((mut d, k)) = NOVOS.com(|n| (!n.is_empty()).then(|| n.remove(0))) {
            let letra = (3..26).find(|l| !self.outros.contains_key(l));
            let achou = d.achar_volume(sinal);
            let Some(letra) = letra.filter(|_| achou == Ok(true)) else {
                diga!("arquivos: disco USB sem volume que saibamos ler ({achou:?})");
                continue;
            };
            let blocos = memoria::com(|g| g.livres() / 64).min(512) as usize;
            match Volume::montar(DoVolume { d, sinal }, blocos) {
                Ok(v) => {
                    let nome = v.formato().nome();
                    diga!("arquivos: volume {nome} em {}:", char::from(b'A' + letra));
                    let mut a = Arquivos::novo(v);
                    a.marca = k.serie;
                    self.outros.insert(letra, Removivel { a, serie: k.serie, falhou: false });
                }
                Err((e, _)) => diga!("arquivos: volume do disco USB recusado: {e:?}"),
            }
        }
        self.anotar_letras();
    }

    /// Esquece o volume. O que não foi gravado se perde.
    fn largar(&mut self, serie: u32, retirado: bool) {
        let Some((&l, _)) = self.outros.iter().find(|(_, o)| o.serie == serie) else { return };
        let o = self.outros.remove(&l).expect("achado acima");
        let faltava = retirado && o.a.v.pendente();
        diga!("arquivos: {}: saiu{}", char::from(b'A' + l), if faltava { " com gravações pela metade" } else { "" });
        o.a.v.largar().d.devolver();
        self.anotar_letras();
    }

    /// Um pedido sobre o conteúdo mapeado de um arquivo. O arquivo já pode estar fechado.
    fn no_mapa(&mut self, id: u64, p: &Pedido, op: &mapeados::Op) -> Result<u64, u32> {
        if let mapeados::Op::Aliviar = op {
            return mapeados::aliviar(|| {
                if let Ok((a, _)) = &mut self.sistema {
                    _ = mapeados::igualar_todos(a);
                }
                self.outros.values_mut().for_each(|o| _ = mapeados::igualar_todos(&mut o.a));
            });
        }
        let (marca, aberto) = if p.aberto & DE_FORA != 0 {
            *self.de_fora.get(&p.aberto).ok_or(DESLIGADO)?
        } else if p.aberto != 0 {
            (0, p.aberto)
        } else {
            match mapeados::volume(op) {
                Some(m) => (m, 0),
                None => return mapeados::sem_conteudo(op),
            }
        };
        let a = match &mut self.sistema {
            Ok((a, _)) if marca == 0 => Some(a),
            _ => self.outros.values_mut().map(|o| &mut o.a).find(|a| a.marca == marca),
        };
        match a {
            Some(a) => mapeados::atender(a, id, &Pedido { op: Op::Descarregar, aberto, ..*p }, op),
            None => mapeados::perdido(op),
        }
    }

    /// Traz uma página que faltou à própria dona dos volumes.
    fn buscar(&mut self, id: u64, f: Falta) -> Result<(), u32> {
        self.no_mapa(id, &Pedido::novo(Op::Descarregar), &mapeados::para(f)).map(|_| ())
    }

    /// Entrega um resultado que esperava pelo lugar dele.
    fn entregar(&mut self, p: Pedido, codigo: u32, n: u64) {
        while let Some(f) = com(|x| x.por_resultado(&p, codigo, n)) {
            if self.buscar(0, f).is_err() {
                break;
            }
        }
        com(|x| x.concluir(p));
    }

    /// A memória do programa pode ser uma visão com páginas por trazer: o pedido segue de onde parou.
    fn atender(&mut self, id: u64, p: &Pedido, t: &mut Trabalho) -> Result<u64, u32> {
        // Um pedaço cabe em bem menos voltas; mais que isso, as páginas saem tão rápido quanto vêm.
        const VOLTAS: u32 = 64;
        t.andamento = None;
        let mut voltas = 0;
        loop {
            let antes = t.andamento;
            let r = self.tentar(id, p, t);
            let Some(f) = com(|x| x.tirar_falta()).filter(|_| r.is_err()) else { return r };
            self.buscar(id, f).map_err(|e| if matches!(e, CANCELADO | mapeados::FALTA_COMPROMISSO) { e } else { PAGINA_NAO_VEIO })?;
            voltas = if t.andamento == antes { voltas + 1 } else { 0 };
            if voltas > VOLTAS {
                return Err(mapeados::FALTA_COMPROMISSO);
            }
            processos::respirar();
        }
    }

    fn tentar(&mut self, id: u64, p: &Pedido, t: &mut Trabalho) -> Result<u64, u32> {
        if let Op::Mapa(m) = &p.op {
            return self.no_mapa(id, p, m);
        }
        let letra = match &p.op {
            Op::Abrir { caminho, .. } => Some(separar(caminho).0),
            Op::NoCaminho { qual, a, b, .. } => {
                let l = separar(a).0;
                // Só um caminho inteiro muda de disco.
                if *qual == 5 && separar(b).0 != l {
                    return Err(OUTRO_DISCO);
                }
                Some(l)
            }
            _ => None,
        };
        if let Some(l) = letra.filter(|l| *l != SISTEMA) {
            let o = self.outros.get_mut(&l).ok_or(CAMINHO_INEXISTENTE)?;
            if let Op::NoCaminho { qual: 7, .. } = p.op {
                return self.retirar(l);
            }
            let (serie, proximo, de_fora) = (o.serie, &mut self.proximo, &mut self.de_fora);
            let mut novo = None;
            let r = atender(&mut o.a, &mut None, id, p, t, &mut |n| {
                *proximo = proximo.wrapping_add(1) | DE_FORA;
                de_fora.insert(*proximo, (serie, n));
                novo = Some(*proximo);
                *proximo
            });
            if let (Err(_), Some(n)) = (r, novo) {
                de_fora.remove(&n);
            }
            return r;
        }
        if p.aberto & DE_FORA != 0 {
            let (serie, aberto) = *self.de_fora.get(&p.aberto).ok_or(DESLIGADO)?;
            if let Op::Fechar = p.op {
                self.de_fora.remove(&p.aberto);
            }
            let o = self.outros.values_mut().find(|o| o.serie == serie).ok_or(DESLIGADO)?;
            let p = Pedido { op: p.op.copiar(), aberto, ..*p };
            return atender(&mut o.a, &mut None, id, &p, t, &mut |n| n);
        }
        match (&mut self.sistema, &p.op) {
            (_, Op::NoCaminho { qual: 7, .. }) => Err(EM_USO),
            (Ok((a, g)), op) => {
                if let Op::Desligar(_) = op {
                    self.outros.values_mut().for_each(|o| _ = mapeados::igualar_todos(&mut o.a).and(o.a.v.descarregar()));
                }
                atender(a, g, id, p, t, &mut |n| n)
            }
            (Err(_), Op::Desligar(c)) => {
                let certo = self
                    .outros
                    .values_mut()
                    .all(|o| mapeados::igualar_todos(&mut o.a).and(o.a.v.descarregar()).is_ok());
                crate::encerrar(*c == 0 && certo)
            }
            (Err(e), _) => Err(*e),
        }
    }

    /// Prepara o disco para ser retirado. Com algo aberto nele, não.
    fn retirar(&mut self, letra: u8) -> Result<u64, u32> {
        let o = self.outros.get_mut(&letra).expect("conferido por quem chama");
        if o.a.abertos() > 0 || o.a.tem_mapeados() {
            return Err(EM_USO);
        }
        o.a.v.descarregar().map_err(Falha::codigo)?;
        let serie = o.serie;
        self.largar(serie, false);
        Ok(0)
    }

    /// Discos que podem sair a qualquer hora não ficam com gravações à espera.
    fn guardar_removiveis(&mut self) {
        for (l, o) in &mut self.outros {
            if o.a.v.pendente() {
                let falhou = o.a.v.descarregar().is_err();
                if falhou && !o.falhou {
                    diga!("arquivos: {}: não aceitou a gravação", char::from(b'A' + l));
                }
                o.falhou = falhou;
            }
        }
    }
}

extern "C" fn trabalhar() -> ! {
    processos::recolher();
    let (chegou, sinal) = com(|x| (x.fila().chegou, x.fila().disco));
    let mut volumes = Volumes {
        sistema: match disco::tomar_volume() {
            Some(d) => montar_sistema(d, sinal),
            None => Err(CAMINHO_INEXISTENTE),
        },
        outros: BTreeMap::new(),
        de_fora: BTreeMap::new(),
        proximo: 0,
    };
    volumes.anotar_letras();
    let mut trabalho = Trabalho { buf: alloc::vec![0; PEDACO], andamento: None };
    let mut suja_desde = None;
    // Onde terminou a última leitura de cada arquivo.
    let mut leituras: BTreeMap<u32, u64> = BTreeMap::new();
    // Quem espera uma parte travada ou um aviso, na ordem em que pediu.
    let mut esperas: Vec<(u64, Pedido)> = Vec::new();
    loop {
        let agora = com(|x| x.estado.agora());
        let prazo = relogio::pulsos_ate(ESPERA_PARA_GRAVAR);
        let limite = suja_desde.map(|s: u64| (s + prazo).saturating_sub(agora));
        if processos::dormir(chegou, limite) == TEMPO_ESGOTADO || limite == Some(0) {
            if let Ok((a, g)) = &mut volumes.sistema {
                // Se falhar, tudo continua à espera e a próxima vez tenta de novo.
                let certo = descarregar(a, g).is_ok();
                suja_desde = (!certo).then(|| com(|x| x.estado.agora()));
            }
            if limite != Some(0) {
                continue;
            }
        }
        let Some(id) = com(|x| x.fila().ordem.pop_front()) else { continue };
        // O pedido continua na lista, para poder ser cancelado.
        let achado = com(|x| {
            let vivo = x.vivo(id);
            let p = x.fila().pedidos.get_mut(&id).filter(|_| vivo)?;
            let op = core::mem::replace(&mut p.op, Op::Descarregar);
            // O cancelamento de leitura e gravação olha a operação.
            match op {
                Op::Ler => p.op = Op::Ler,
                Op::Gravar => p.op = Op::Gravar,
                Op::Travar { exclusiva, espera } => p.op = Op::Travar { exclusiva, espera },
                Op::Avisos { arvore, filtro } => p.op = Op::Avisos { arvore, filtro },
                _ => {}
            }
            Some((Pedido { op, ..*p }, id))
        });
        let Some((p, id)) = achado else { continue };
        let p = match p {
            Pedido { op: Op::Entregar(q, codigo, n), .. } => {
                volumes.entregar(*q, codigo, n);
                com(|x| x.terminar(id, Ok(0)));
                continue;
            }
            p => p,
        };
        let agora = relogio::hora();
        if let Ok((a, _)) = &mut volumes.sistema {
            a.v.agora = agora;
        }
        volumes.outros.values_mut().for_each(|o| o.a.v.agora = agora);
        let r = match p.op {
            // Falta memória aos programas: do cache fica só o que ainda vai ao disco e um mínimo.
            Op::Aperto => {
                if let Ok((a, _)) = &mut volumes.sistema {
                    a.v.mudar_cache(0);
                }
                Ok(0)
            }
            Op::Chegou => {
                volumes.montar(sinal);
                Ok(0)
            }
            Op::Saiu(serie) => {
                // Pode nem ter sido montado ainda.
                NOVOS.com(|n| n.retain(|(_, k)| k.serie != serie));
                volumes.largar(serie, true);
                Ok(0)
            }
            Op::Energia(m) => {
                volumes.outros.values_mut().for_each(|o| _ = mapeados::igualar_todos(&mut o.a));
                volumes.guardar_removiveis();
                if let Ok((a, g)) = &mut volumes.sistema {
                    if descarregar(a, g).is_err() {
                        diga!("arquivos: nem tudo foi guardado");
                    }
                }
                energia::fazer(m);
                Ok(0)
            }
            Op::FimDoProcesso(quem) => {
                if let Ok((a, _)) = &mut volumes.sistema {
                    a.soltar_do_processo(quem);
                }
                volumes.outros.values_mut().for_each(|o| o.a.soltar_do_processo(quem));
                Ok(0)
            }
            _ => volumes.atender(id, &p, &mut trabalho),
        };
        if !matches!(p.op, Op::Aperto) {
            if let Ok((a, _)) = &mut volumes.sistema {
                a.v.mudar_cache(para_o_cache(a.v.blocos()));
            }
        }
        if r == Err(ESPERAR) {
            // Os cancelados saem aqui, para a lista não crescer sem fim.
            esperas.retain(|(id, _)| com(|x| x.vivo(*id)));
            esperas.push((id, p));
            continue;
        }
        let soltou = matches!(p.op, Op::Destravar | Op::Fechar | Op::FimDoProcesso(_) | Op::Largou(_) | Op::Saiu(_));
        if soltou || !esperas.is_empty() {
            // Quem não pode ainda não segura quem vem depois.
            esperas.retain(|(id, p)| {
                // Qualquer pedido pode ter mudado uma pasta; travas, só estes.
                if !soltou && matches!(p.op, Op::Travar { .. }) {
                    return true;
                }
                if !com(|x| x.vivo(*id)) {
                    return false;
                }
                let r = volumes.atender(*id, p, &mut trabalho);
                let continua = r == Err(ESPERAR);
                if !continua {
                    com(|x| x.terminar(*id, r));
                }
                continua
            });
        }
        if com(|x| x.fila().ordem.is_empty()) {
            volumes.guardar_removiveis();
        }
        if let Ok((a, _)) = &volumes.sistema {
            let c = a.v.contas();
            let contas = [a.abertos() as u64, c.leituras, c.escritas, a.v.blocos() as u64];
            com(|x| {
                x.fila().contas = contas;
                x.fila().aperto &= !matches!(p.op, Op::Aperto);
            });
        }
        com(|x| x.terminar(id, r));
        let Ok((a, g)) = &mut volumes.sistema else { continue };
        if !a.v.pendente() && !(g.is_some() && com(|x| x.registro.falta_guardar())) {
            suja_desde = None;
        } else if suja_desde.is_none() {
            suja_desde = Some(com(|x| x.estado.agora()));
        }
        // Quem lê em ordem provavelmente vai querer o que vem depois.
        if let (Op::Ler, Ok(n), 0) = (&p.op, r, p.aberto & DE_FORA) {
            if let Ok(fim) = a.posicao(p.aberto).map(|f| if p.pos == NA_POSICAO { f } else { p.pos + n }) {
                let seguida = leituras.insert(p.aberto, fim) == Some(fim - n);
                if seguida && n > 0 && com(|x| x.fila().ordem.is_empty()) {
                    let _ = a.adiantar(p.aberto, fim, ADIANTE);
                }
            }
        } else if let Op::Fechar = p.op {
            leituras.remove(&p.aberto);
        }
        processos::respirar();
    }
}

/// Quantos blocos o cache pode ter, se já tem `tem`: 1/32 da memória que estaria livre sem ele.
fn para_o_cache(tem: usize) -> usize {
    (memoria::com(|g| g.livres()) as usize + tem) / 32
}

fn montar_sistema(d: Disco, sinal: Id) -> Result<(Arq, Option<Guarda>), u32> {
    let blocos = para_o_cache(0);
    match Volume::montar(DoVolume { d, sinal }, blocos) {
        Ok(v) => {
            let nome = v.formato().nome();
            let (livres, total) = v.espaco();
            diga!("arquivos: volume {nome}, {} de {} KiB livres", livres / 1024, total / 1024);
            let c = v.conserto;
            if c.feito {
                diga!(
                    "arquivos: volume consertado: {} grupos soltos, {} itens e {} tamanhos",
                    c.grupos_soltos, c.itens_ruins, c.tamanhos
                );
            }
            let mut a = Arquivos::novo(v);
            despejo::recolher(&mut a);
            let g = carregar_registro(&mut a);
            Ok((a, g))
        }
        Err((e, _)) => {
            diga!("arquivos: volume recusado: {e:?}");
            com(|x| x.registro.entregar(&mut x.estado, Registro::sem_disco()));
            Err(e.codigo())
        }
    }
}

/// Lê o registro do volume. Sem conseguir, ele começa vazio e nada é gravado por cima.
fn carregar_registro(a: &mut Arq) -> Option<Guarda> {
    let (g, r) = match Guarda::abrir(a) {
        Ok((g, r, estragado)) => {
            if estragado {
                diga!("registro: a foto não se lê; ficou em registro.rui e um novo começou");
            }
            (Some(g), r)
        }
        Err(e) => {
            diga!("registro: não foi lido ({e:?}); o que mudar agora não será guardado");
            (None, Registro::sem_disco())
        }
    };
    com(|x| x.registro.entregar(&mut x.estado, r));
    g
}

/// Leva ao disco o registro e tudo o que os arquivos têm à espera.
fn descarregar(a: &mut Arq, g: &mut Option<Guarda>) -> Result<(), Falha> {
    let mut r = mapeados::igualar_todos(a);
    if let Some(g) = g {
        let quer = g.quer_foto();
        let t = com(|x| x.registro.trabalho(quer));
        let salvou = g.salvar(a, &t);
        if salvou.is_err() {
            com(|x| x.registro.devolver(t));
        }
        r = r.and(salvou);
    }
    a.v.descarregar().and(r)
}

/// `numerar` dá ao arquivo aberto o número que o programa vai usar.
fn atender(
    a: &mut Arq, g: &mut Option<Guarda>, id: u64, p: &Pedido, t: &mut Trabalho, numerar: &mut dyn FnMut(u32) -> u32,
) -> Result<u64, u32> {
    let codigo = Falha::codigo;
    a.quem = p.processo;
    // Os pedidos do próprio kernel, como os do registro, não têm ficha.
    let de = match &p.op {
        Op::Abrir { de, .. } | Op::NoCaminho { de, .. } | Op::Proteger { de, .. } => de.clone(),
        _ => DeQuem::default(),
    };
    (a.ficha, a.dado) = (de.ficha, de.dado);
    let r = fazer(a, g, id, p, t, numerar, codigo);
    (a.ficha, a.dado) = (None, None);
    r
}

fn fazer(
    a: &mut Arq, g: &mut Option<Guarda>, id: u64, p: &Pedido, t: &mut Trabalho, numerar: &mut dyn FnMut(u32) -> u32,
    codigo: fn(Falha) -> u32,
) -> Result<u64, u32> {
    match &p.op {
        Op::Abrir { caminho, acesso, compartilha, disposicao, opcoes, herda, .. } => {
            mapeados::acertar_divisao(a);
            let (aberto, existia) = a.abrir(separar(caminho).1, *acesso, *compartilha, *disposicao, *opcoes).map_err(codigo)?;
            // Pode ser mais do que o pedido: excluir ao fechar já dá direito de excluir.
            let acesso = a.acesso(aberto).map_err(codigo)?;
            let publico = numerar(aberto);
            let h = com(|x| {
                if !x.vivo(id) {
                    return Err(CANCELADO);
                }
                let assincrono = opcoes & 0x4000_0000 != 0;
                let o = x.estado.criar_solto(Tipo::Arquivo { sinal: true, aberto: publico, assincrono });
                let h = x.estado.abrir(p.processo, o, acesso, *herda);
                x.estado.soltar(o);
                // 1816: não cabe mais nada no processo.
                h.map_err(|_| 1816)
            });
            match h {
                Ok(h) => Ok(u64::from(h) | u64::from(existia) << 32),
                Err(e) => {
                    let _ = a.fechar(aberto);
                    Err(e)
                }
            }
        }
        Op::Ler => ler(a, id, p, t),
        Op::Gravar => gravar(a, id, p, t),
        // Travar e responder são um passo só: um pedido cancelado não deixa trava para trás.
        Op::Travar { exclusiva, espera } => com(|x| {
            if !x.vivo(id) {
                return Err(CANCELADO);
            }
            match a.travar(p.aberto, p.pos, p.n, *exclusiva) {
                Err(Falha::ParteTravada) if *espera => Err(ESPERAR),
                Err(e) => Err(e.codigo()),
                Ok(()) => {
                    x.terminar(id, Ok(0));
                    Ok(0)
                }
            }
        }),
        // Colher, copiar e responder também: o que foi colhido não pode se perder em um cancelamento.
        Op::Avisos { arvore, filtro } => {
            a.vigiar(p.aberto, p.n.min(MAXIMO_AVISOS) as usize, *filtro, *arvore).map_err(codigo)?;
            com(|x| {
                if !x.vivo(id) {
                    return Err(CANCELADO);
                }
                // Com o lugar já pronto, o que for colhido chega.
                let n = a.avisos_prontos(p.aberto, p.n as usize);
                x.preparar(p.processo, p.onde, n, Acesso::Gravar).map_err(|_| SEM_ACESSO_A_MEMORIA)?;
                let b = a.colher_avisos(p.aberto, p.n as usize).map_err(codigo)?.ok_or(ESPERAR)?;
                x.copiar_ao_usuario(p.processo, p.onde, &b).map_err(|_| SEM_ACESSO_A_MEMORIA)?;
                x.terminar(id, Ok(b.len() as u64));
                Ok(b.len() as u64)
            })
        }
        Op::Largou(quem) => {
            a.soltar_da_abertura(p.aberto, *quem);
            Ok(0)
        }
        Op::Destravar => a.destravar(p.aberto, p.pos, p.n).map(|_| 0).map_err(codigo),
        Op::NoAberto { qual, valor } => {
            let (o, v) = (p.aberto, *valor);
            match qual {
                0 => a.tamanho(o),
                1 => a.tamanho(o).and_then(|antes| {
                    a.definir_tamanho(o, v)?;
                    mapeados::cresceu(a, o, antes);
                    Ok(0)
                }),
                2 => mapeados::igualar(a, o, 0, u64::MAX).and_then(|_| a.descarregar(o)).map(|_| 0),
                3 => a.condenar(o, v != 0).map(|_| 0),
                4 => a.posicao(o),
                5 => a.mudar_posicao(o, v).map(|_| v),
                _ => a.item(o).map(|i| i.atributos.into()),
            }
            .map_err(codigo)
        }
        Op::Datas(Some(novas)) => a.mudar_datas(p.aberto, *novas).map(|_| 0).map_err(codigo),
        Op::Datas(None) => {
            let b: Vec<u8> = a.datas(p.aberto).map_err(codigo)?.iter().flat_map(|t| t.to_le_bytes()).collect();
            com(|x| {
                if !x.vivo(id) {
                    return Err(CANCELADO);
                }
                x.copiar_ao_usuario(p.processo, p.onde, &b).map(|_| 0).map_err(|_| SEM_ACESSO_A_MEMORIA)
            })
        }
        Op::Permissoes { quais } => {
            let b = a.seguranca(p.aberto).map_err(codigo)?.partes(*quais).gravar();
            entregar(id, p, &b)
        }
        Op::Proteger { quais, novo, automatica, .. } => a.proteger(p.aberto, novo, *automatica, *quais).map(|_| 0).map_err(codigo),
        Op::NoCaminho { qual, a: c, b, valor, .. } => {
            // O rótulo não é um caminho, e pode até parecer ter letra de disco.
            let (c, b) = (separar(c).1, if *qual == 9 { b } else { separar(b).1 });
            match qual {
            0 => a.excluir(c, false).map(|_| 0),
            1 => a.excluir(c, true).map(|_| 0),
            2 => a.criar_pasta(c).map(|_| 0),
            3 => a.atributos(c).map(u64::from),
            4 => a.mudar_atributos(c, *valor as u16).map(|_| 0),
            5 => a.mover(c, b, *valor != 0).map(|_| 0),
            8 => return volume(a, id, p),
            9 => a.v.mudar_rotulo(&b.encode_utf16().collect::<Vec<_>>()).map(|_| 0),
            _ => return listar(a, id, p, c),
        }
        .map_err(codigo)
        }
        Op::Fechar => a.fechar(p.aberto).map(|_| 0).map_err(codigo),
        Op::Descarregar => descarregar(a, g).map(|_| 0).map_err(codigo),
        // Vai junto com o resto, daqui a pouco.
        Op::Entregar(..) | Op::Aperto | Op::Registro | Op::Chegou | Op::Saiu(_) | Op::Energia(_) | Op::FimDoProcesso(_) | Op::Mapa(_) => Ok(0),
        Op::Desligar(c) => {
            let certo = descarregar(a, g).is_ok();
            let n = a.v.contas();
            diga!("arquivos: {} leituras e {} gravações no disco", n.leituras, n.escritas);
            crate::encerrar(*c == 0 && certo)
        }
    }
}

fn ler(a: &mut Arq, id: u64, p: &Pedido, t: &mut Trabalho) -> Result<u64, u32> {
    let na_posicao = p.pos == NA_POSICAO;
    let (pos, mut feito) = match t.andamento {
        Some(v) => v,
        None => (if na_posicao { a.posicao(p.aberto).map_err(Falha::codigo)? } else { p.pos }, 0),
    };
    a.alinhado(p.aberto, pos, p.n).map_err(Falha::codigo)?;
    a.conferir_partes(p.aberto, pos, p.n, false).map_err(Falha::codigo)?;
    mapeados::igualar(a, p.aberto, pos, p.n).map_err(Falha::codigo)?;
    let buf = &mut t.buf;
    loop {
        t.andamento = Some((pos, feito));
        let m = (p.n - feito).min(PEDACO as u64) as usize;
        let k = match a.ler(p.aberto, pos.saturating_add(feito), &mut buf[..m]) {
            Ok(k) => k,
            // Sem posição própria, o fim do arquivo é uma leitura de zero bytes.
            Err(Falha::Fim) if feito > 0 || na_posicao => 0,
            Err(e) => return Err(e.codigo()),
        };
        com(|x| {
            if !x.vivo(id) {
                return Err(CANCELADO);
            }
            x.copiar_ao_usuario(p.processo, p.onde + feito, &buf[..k]).map_err(|_| SEM_ACESSO_A_MEMORIA)
        })?;
        feito += k as u64;
        if k < m || feito == p.n {
            break;
        }
        processos::respirar();
    }
    a.mudar_posicao(p.aberto, pos + feito).map_err(Falha::codigo)?;
    Ok(feito)
}

fn gravar(a: &mut Arq, id: u64, p: &Pedido, t: &mut Trabalho) -> Result<u64, u32> {
    let (pos, mut feito) = match t.andamento {
        Some(v) => v,
        None => {
            let pedida = if p.pos == NA_POSICAO { a.posicao(p.aberto).map_err(Falha::codigo)? } else { p.pos };
            (a.onde_gravar(p.aberto, pedida).map_err(Falha::codigo)?, 0)
        }
    };
    a.alinhado(p.aberto, pos, p.n).map_err(Falha::codigo)?;
    // Uma parte travada recusa a gravação inteira, não só o pedaço que ela toca.
    a.conferir_partes(p.aberto, pos, p.n, true).map_err(Falha::codigo)?;
    a.caber(p.aberto, pos.saturating_add(p.n)).map_err(Falha::codigo)?;
    mapeados::igualar(a, p.aberto, pos, p.n).map_err(Falha::codigo)?;
    let buf = &mut t.buf;
    loop {
        t.andamento = Some((pos, feito));
        let m = (p.n - feito).min(PEDACO as u64) as usize;
        com(|x| {
            if !x.vivo(id) {
                return Err(CANCELADO);
            }
            x.copiar_do_usuario(p.processo, p.onde + feito, &mut buf[..m]).map_err(|_| SEM_ACESSO_A_MEMORIA)
        })?;
        let antes = a.tamanho(p.aberto).map_err(Falha::codigo)?;
        a.gravar(p.aberto, pos + feito, &buf[..m]).map_err(Falha::codigo)?;
        mapeados::gravou(a, p.aberto, pos + feito, &buf[..m]);
        mapeados::cresceu(a, p.aberto, antes);
        feito += m as u64;
        if feito == p.n {
            break;
        }
        processos::respirar();
    }
    a.mudar_posicao(p.aberto, pos + feito).map_err(Falha::codigo)?;
    a.gravou(p.aberto).map_err(Falha::codigo)?;
    Ok(feito)
}

/// Formato (32 FAT32, 64 exFAT, 1 NTFS) e número de série, 4 bytes cada; total e livres, 8 cada; e o
/// rótulo em UTF-8.
fn volume(a: &mut Arq, id: u64, p: &Pedido) -> Result<u64, u32> {
    let formato = match a.v.formato() {
        Formato::Fat32 => 32u32,
        Formato::ExFat => 64,
        Formato::Ntfs => 1,
    };
    let rotulo = match a.v.rotulo() {
        // Ainda não sabemos ler o de um NTFS.
        Err(Falha::SoLeitura) => Vec::new(),
        r => r.map_err(Falha::codigo)?,
    };
    let (livres, total) = a.v.espaco();
    let mut b = formato.to_le_bytes().to_vec();
    b.extend(a.v.serie().map_err(Falha::codigo)?.to_le_bytes());
    b.extend(total.to_le_bytes());
    b.extend(livres.to_le_bytes());
    b.extend(String::from_utf16_lossy(&rotulo).as_bytes());
    if b.len() as u64 > p.n {
        return Err(CABE_POUCO);
    }
    com(|x| {
        if !x.vivo(id) {
            return Err(CANCELADO);
        }
        x.copiar_ao_usuario(p.processo, p.onde, &b).map_err(|_| SEM_ACESSO_A_MEMORIA)
    })?;
    Ok(b.len() as u64)
}

/// Cada item: tamanho do nome (2 bytes), atributos (2), data (4), tamanho (8) e o nome em UTF-8.
fn listar(a: &mut Arq, id: u64, p: &Pedido, caminho: &str) -> Result<u64, u32> {
    let mut b = Vec::new();
    for i in a.listar(caminho).map_err(Falha::codigo)? {
        let nome = i.texto();
        b.extend((nome.len() as u16).to_le_bytes());
        b.extend(i.atributos.to_le_bytes());
        b.extend(i.mudado().to_le_bytes());
        b.extend(if i.pasta() { 0 } else { i.tamanho }.to_le_bytes());
        b.extend(nome.as_bytes());
    }
    entregar(id, p, &b)
}

fn entregar(id: u64, p: &Pedido, b: &[u8]) -> Result<u64, u32> {
    if b.len() as u64 > p.n {
        return Err(CABE_POUCO);
    }
    com(|x| {
        if !x.vivo(id) {
            return Err(CANCELADO);
        }
        x.copiar_ao_usuario(p.processo, p.onde, b).map_err(|_| SEM_ACESSO_A_MEMORIA)
    })?;
    Ok(b.len() as u64)
}

/// Posição válida para um pedido: um lugar no arquivo, o fim dele ou a posição guardada.
pub fn posicao_certa(pos: u64) -> bool {
    pos <= i64::MAX as u64 || pos == NO_FIM || pos == NA_POSICAO
}

/// A interrupção do disco acorda a dona do volume.
pub fn disco_respondeu() {
    assert!(trava::minha());
    processos::tentar(|x| {
        if let Some(d) = x.arquivos.as_ref().map(|f| f.disco) {
            let _ = x.estado.mudar_evento(d, true);
        }
    });
}
