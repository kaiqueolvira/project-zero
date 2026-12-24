//! Objetos em que se pode esperar: threads, eventos, mutex, semáforos e temporizadores.
//! Requisitos em `specs/A02/SPEC.md` e `specs/N05/SPEC.md`.
//!
//! Uma trava só protege o estado de todos. Quem muda um objeto entrega o resultado direto a quem
//! esperava há mais tempo, então ninguém fura a fila.

use crate::caminhos::ler_nome;
use crate::canais::{objeto, para_esperar, por_na_tabela, Coisa};
use crate::*;
use basculante_plataforma::{id_da_thread, processos::Filho};
use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Once, OnceLock, Weak};
use std::time::{Duration, Instant};

#[derive(Debug)]
pub enum Estado {
    Evento {
        manual: bool,
        aceso: bool,
    },
    Mutex {
        dono: u32,
        vezes: u32,
        abandonado: bool,
    },
    Semaforo {
        quantos: i32,
        maximo: i32,
    },
    Temporizador {
        manual: bool,
        aceso: bool,
    },
    /// Código de saída, depois que termina.
    Thread {
        codigo: Option<u32>,
    },
    Processo {
        codigo: Option<u32>,
    },
    /// Memória com nome ou arquivo mapeado. Não serve para esperar.
    Mapa,
}

/// Permissão de esperar.
pub const ESPERAR: u32 = 0x10_0000;
/// Permissão de mudar o estado.
const MUDAR: u32 = 2;
/// Tudo o que o tipo tiver.
const TOTAL: u32 = 0x1000_0000;

impl Estado {
    /// Permissões que existem para este tipo, se a etapa N05 as mediu.
    fn permissoes(&self) -> Option<u32> {
        match self {
            Self::Mutex { .. } => Some(0x1f_0001),
            Self::Evento { .. } | Self::Semaforo { .. } | Self::Temporizador { .. } => {
                Some(0x1f_0003)
            }
            _ => None,
        }
    }
}

/// O que um pedido de acesso dá, entre as permissões que o tipo tem.
fn dar_acesso(tem: u32, pedido: u32) -> u32 {
    const LER_REGRAS: u32 = 0x2_0000;
    const TUDO: u32 = 0x1200_0000;
    let gerais = [
        (TUDO, tem),
        (0x8000_0000, LER_REGRAS | 1),
        (0x4000_0000, LER_REGRAS | 2),
        (0x2000_0000, LER_REGRAS | ESPERAR),
    ];
    let gerais = gerais.iter().filter(|(bit, _)| pedido & bit != 0);
    gerais.fold(pedido, |a, (_, da)| a | da) & tem
}

/// Como `dar_acesso`, para um objeto que já existe: recusa pedido vazio ou com o que ele não tem.
fn pedir_acesso(tem: u32, pedido: u32) -> Result<u32, u32> {
    const REGRAS_DE_AUDITORIA: u32 = 0x100_0000;
    const GERAIS: u32 = 0xf200_0000;
    if pedido & REGRAS_DE_AUDITORIA != 0 {
        return Err(ERRO_SEM_PRIVILEGIO);
    }
    match dar_acesso(tem, pedido) {
        a if a != 0 && pedido & !(tem | GERAIS) == 0 => Ok(a),
        _ => Err(ERRO_NEGADO),
    }
}

pub type Tipo = std::mem::Discriminant<Estado>;

pub struct Objeto {
    estado: Mutex<Estado>,
    /// Dados que só as threads têm.
    pub thread: Option<thread::Dados>,
    /// Outro processo, ou o dono da thread, se ela for de outro.
    pub filho: OnceLock<Arc<Filho>>,
    pub mapa: OnceLock<Arc<mapas::Mapa>>,
    /// Quando a thread ou o processo começou, depois que alguém perguntou.
    pub criado: OnceLock<u64>,
    /// Tempos da thread ou do processo, depois que termina.
    pub fim: OnceLock<tempo::Tempos>,
}

struct Esperador {
    objetos: Vec<Arc<Objeto>>,
    todos: bool,
    thread: u32,
    /// Também acorda quando chega uma chamada para a thread.
    alerta: bool,
    resultado: Mutex<Option<u32>>,
    aviso: Condvar,
}

struct Nucleo {
    fila: Vec<Arc<Esperador>>,
    /// Mutex tomados e por qual thread, para soltar os que ela abandonar.
    tomados: Vec<(u32, Arc<Objeto>)>,
    nomes: Option<HashMap<String, Weak<Objeto>>>,
    /// Funções que as threads vão executar na próxima espera com alerta, em ordem de chegada.
    chamadas: Vec<Chamada>,
    marcados: Vec<Marcado>,
}

#[derive(Clone, Copy)]
struct Chamada {
    thread: u32,
    funcao: usize,
    args: [usize; 3],
    /// Endereço do temporizador que a criou, ou zero.
    de: usize,
}

/// Temporizador com hora marcada.
struct Marcado {
    objeto: Weak<Objeto>,
    quando: Instant,
    periodo: Duration,
    /// Quem pediu para ser chamado, a função e o dado dela.
    avisar: Option<(Arc<Objeto>, usize, usize)>,
}
/// Avisa quem cuida dos temporizadores que a lista de marcados mudou.
static REMARCADO: Condvar = Condvar::new();
static NUCLEO: Mutex<Nucleo> = Mutex::new(Nucleo {
    fila: Vec::new(),
    tomados: Vec::new(),
    nomes: None,
    chamadas: Vec::new(),
    marcados: Vec::new(),
});

const EXECUTANDO: u32 = 259;
const PRAZO: u32 = 0x102;
const ABANDONADO: u32 = 0x80;
const CHAMADA: u32 = 0xc0;
const FALHOU: u32 = u32::MAX;
const SEM_PRAZO: u32 = u32::MAX;

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Objeto {
    pub fn novo(estado: Estado, thread: Option<thread::Dados>) -> Arc<Self> {
        Arc::new(Self {
            estado: Mutex::new(estado),
            thread,
            filho: OnceLock::new(),
            mapa: OnceLock::new(),
            criado: OnceLock::new(),
            fim: OnceLock::new(),
        })
    }

    /// Acesso de uma cópia de handle, para os tipos medidos. `Err` se o pedido for recusado.
    pub fn acesso_da_copia(&self, pedido: u32) -> Option<Result<u32, u32>> {
        const SEM_USO: u32 = 0x0ce0_0000;
        const O_MAXIMO: u32 = 0x200_0000;
        let tem = travar(&self.estado).permissoes()?;
        Some(match pedido & SEM_USO {
            0 => Ok(dar_acesso(tem, pedido & !O_MAXIMO)),
            _ => Err(ERRO_NEGADO),
        })
    }

    /// 259 enquanto a thread executa. `None` se não for thread.
    pub fn codigo_de_saida(&self) -> Option<u32> {
        match *travar(&self.estado) {
            Estado::Thread { codigo } => Some(codigo.unwrap_or(EXECUTANDO)),
            _ => None,
        }
    }

    /// 259 enquanto o processo executa. `None` se não for processo.
    pub fn codigo_do_processo(&self) -> Option<u32> {
        match *travar(&self.estado) {
            Estado::Processo { codigo } => Some(codigo.unwrap_or(EXECUTANDO)),
            _ => None,
        }
    }

    fn pronto(&self, eu: u32) -> bool {
        match *travar(&self.estado) {
            Estado::Evento { aceso, .. } | Estado::Temporizador { aceso, .. } => aceso,
            Estado::Mutex { dono, .. } => dono == 0 || dono == eu,
            Estado::Semaforo { quantos, .. } => quantos > 0,
            Estado::Thread { codigo } | Estado::Processo { codigo } => codigo.is_some(),
            Estado::Mapa => false,
        }
    }
}

impl Nucleo {
    /// Aplica o efeito da espera. Verdadeiro se era um mutex abandonado.
    fn consumir(&mut self, o: &Arc<Objeto>, eu: u32) -> bool {
        match &mut *travar(&o.estado) {
            Estado::Evento { manual, aceso } | Estado::Temporizador { manual, aceso } => {
                *aceso = *manual
            }
            Estado::Semaforo { quantos, .. } => *quantos -= 1,
            Estado::Thread { .. } | Estado::Processo { .. } | Estado::Mapa => {}
            Estado::Mutex {
                dono,
                vezes,
                abandonado,
            } => {
                if *dono == 0 {
                    self.tomados.push((eu, o.clone()));
                }
                *dono = eu;
                *vezes += 1;
                return std::mem::take(abandonado);
            }
        }
        false
    }

    /// Resultado da espera, se já puder terminar.
    fn tentar(&mut self, objetos: &[Arc<Objeto>], todos: bool, eu: u32) -> Option<u32> {
        if todos {
            if !objetos.iter().all(|o| o.pronto(eu)) {
                return None;
            }
            let abandonados = objetos.iter().filter(|o| self.consumir(o, eu)).count();
            return Some(if abandonados > 0 { ABANDONADO } else { 0 });
        }
        let i = objetos.iter().position(|o| o.pronto(eu))?;
        let abandonado = self.consumir(&objetos[i], eu);
        Some(i as u32 + if abandonado { ABANDONADO } else { 0 })
    }

    /// Entrega um objeto que mudou a quem esperava por ele.
    fn avisar(&mut self, o: &Arc<Objeto>) {
        let mut i = 0;
        while i < self.fila.len() {
            let e = self.fila[i].clone();
            let interessa = e.objetos.iter().any(|x| Arc::ptr_eq(x, o));
            match interessa.then(|| self.tentar(&e.objetos, e.todos, e.thread)) {
                Some(Some(r)) => {
                    self.fila.remove(i);
                    *travar(&e.resultado) = Some(r);
                    e.aviso.notify_one();
                }
                _ => i += 1,
            }
        }
    }

    /// Guarda a chamada e acorda a thread, se ela estiver numa espera com alerta.
    fn chamar(&mut self, c: Chamada) {
        self.chamadas.push(c);
        let espera = |e: &Arc<Esperador>| e.alerta && e.thread == c.thread;
        if let Some(i) = self.fila.iter().position(espera) {
            let e = self.fila.remove(i);
            *travar(&e.resultado) = Some(CHAMADA);
            e.aviso.notify_one();
        }
    }

    /// Esquece a hora marcada e a chamada ainda não atendida de um temporizador.
    fn desmarcar(&mut self, o: &Arc<Objeto>) {
        self.marcados
            .retain(|m| m.objeto.as_ptr() != Arc::as_ptr(o));
        self.chamadas.retain(|c| c.de != Arc::as_ptr(o) as usize);
    }

    /// Dispara, do mais antigo para o mais novo, os temporizadores que já chegaram na hora.
    fn disparar(&mut self) {
        loop {
            let agora = Instant::now();
            let vencidos = self.marcados.iter().enumerate();
            let vencidos = vencidos.filter(|(_, m)| m.quando <= agora);
            let Some((i, _)) = vencidos.min_by_key(|(_, m)| m.quando) else {
                return;
            };
            let mut m = self.marcados.remove(i);
            let Some(o) = m.objeto.upgrade() else {
                continue;
            };
            // Quem pediu a chamada já terminou: o pedido vai junto.
            let quem = m.avisar.as_ref();
            if quem.is_some_and(|(t, ..)| t.codigo_de_saida() != Some(EXECUTANDO)) {
                continue;
            }
            if let Estado::Temporizador { aceso, .. } = &mut *travar(&o.estado) {
                *aceso = true;
            }
            self.avisar(&o);
            let de = Arc::as_ptr(&o) as usize;
            if let Some((t, funcao, dado)) = quem {
                if !self.chamadas.iter().any(|c| c.de == de) {
                    let hora = tempo::agora() as usize;
                    self.chamar(Chamada {
                        thread: thread::numero(t),
                        funcao: *funcao,
                        args: [*dado, hora & 0xffff_ffff, hora >> 32],
                        de,
                    });
                }
            }
            if !m.periodo.is_zero() {
                // Depois de um atraso, não dispara as vezes perdidas.
                m.quando = (m.quando + m.periodo).max(agora);
                self.marcados.push(m);
            }
        }
    }
}

/// Dispara os temporizadores na hora, enquanto o processo existir.
fn cuidar_dos_temporizadores() {
    let mut n = travar(&NUCLEO);
    loop {
        n.disparar();
        n = match n.marcados.iter().map(|m| m.quando).min() {
            None => REMARCADO.wait(n).unwrap_or_else(|p| p.into_inner()),
            Some(q) => {
                let falta = q.saturating_duration_since(Instant::now());
                let r = REMARCADO.wait_timeout(n, falta);
                r.unwrap_or_else(|p| p.into_inner()).0
            }
        };
    }
}

/// Executa as chamadas que esperam por esta thread, inclusive as que chegarem no meio.
pub fn atender_chamadas() {
    let eu = id_da_thread();
    loop {
        let c = {
            let mut n = travar(&NUCLEO);
            let Some(i) = n.chamadas.iter().position(|c| c.thread == eu) else {
                return;
            };
            n.chamadas.remove(i)
        };
        // SAFETY: quem pediu a chamada garante que a função existe e aceita estes argumentos.
        unsafe { excecoes::chamar(c.funcao, c.args) };
    }
}

/// `SleepEx` com alerta.
pub fn dormir_com_alerta(ms: u32) -> u32 {
    match esperar(Vec::new(), false, ms, None, true) {
        PRAZO => 0,
        r => r,
    }
}

pub extern "win64" fn queue_user_apc(funcao: usize, handle: usize, dado: usize) -> u32 {
    let r = thread::identificar(handle).and_then(|(o, id, daqui)| {
        let mut n = travar(&NUCLEO);
        if !daqui {
            return Err(ERRO_SEM_SUPORTE);
        }
        if o.codigo_de_saida() != Some(EXECUTANDO) {
            return Err(ERRO_FALHA_GERAL);
        }
        n.chamar(Chamada {
            thread: id,
            funcao,
            args: [dado, 0, 0],
            de: 0,
        });
        Ok(())
    });
    verdade(r) as u32
}

pub fn prazo(ms: u32) -> Option<Duration> {
    (ms != SEM_PRAZO).then(|| Duration::from_millis(ms.into()))
}

fn esperar(
    objetos: Vec<Arc<Objeto>>,
    todos: bool,
    ms: u32,
    sinal: Option<&Arc<Objeto>>,
    alerta: bool,
) -> u32 {
    let r = esperar_sem_atender(objetos, todos, ms, sinal, alerta);
    if r == CHAMADA {
        atender_chamadas();
    }
    r
}

fn esperar_sem_atender(
    objetos: Vec<Arc<Objeto>>,
    todos: bool,
    ms: u32,
    sinal: Option<&Arc<Objeto>>,
    alerta: bool,
) -> u32 {
    const FATIA: u32 = 5;
    let limite = prazo(ms).map(|p| Instant::now() + p);
    let mut sinal = sinal;
    // Esperar pelo teclado é ir buscar as teclas de tempos em tempos.
    while console::buscar_teclas(&objetos) {
        let falta = limite.map(|l| l.saturating_duration_since(Instant::now()));
        let falta = falta.map_or(FATIA, |f| f.as_millis().min(FATIA.into()) as u32);
        let r = esperar_uma_vez(objetos.clone(), todos, falta, sinal.take(), alerta);
        if r != PRAZO || limite.is_some_and(|l| Instant::now() >= l) {
            return r;
        }
    }
    esperar_uma_vez(objetos, todos, ms, sinal, alerta)
}

fn esperar_uma_vez(
    objetos: Vec<Arc<Objeto>>,
    todos: bool,
    ms: u32,
    sinal: Option<&Arc<Objeto>>,
    alerta: bool,
) -> u32 {
    let eu = id_da_thread();
    let limite = prazo(ms).map(|p| Instant::now() + p);
    let mut n = travar(&NUCLEO);
    if let Some(s) = sinal {
        if let Err(e) = sinalizar(&mut n, s) {
            return falhar(e, FALHOU);
        }
    }
    // As chamadas passam na frente dos objetos, mesmo prontos.
    if alerta && n.chamadas.iter().any(|c| c.thread == eu) {
        return CHAMADA;
    }
    if let Some(r) = n.tentar(&objetos, todos, eu) {
        return r;
    }
    if ms == 0 {
        return PRAZO;
    }
    let e = Arc::new(Esperador {
        objetos,
        todos,
        thread: eu,
        alerta,
        resultado: Mutex::new(None),
        aviso: Condvar::new(),
    });
    n.fila.push(e.clone());
    drop(n);
    let mut r = travar(&e.resultado);
    loop {
        if let Some(r) = *r {
            return r;
        }
        r = match limite {
            None => e.aviso.wait(r).unwrap_or_else(|p| p.into_inner()),
            Some(l) => {
                let falta = l.saturating_duration_since(Instant::now());
                if falta.is_zero() {
                    break;
                }
                let r = e.aviso.wait_timeout(r, falta);
                r.unwrap_or_else(|p| p.into_inner()).0
            }
        };
    }
    drop(r);
    // Alguém pode ter entregado o resultado no último instante.
    let mut n = travar(&NUCLEO);
    n.fila.retain(|x| !Arc::ptr_eq(x, &e));
    let r = *travar(&e.resultado);
    r.unwrap_or(PRAZO)
}

/// Acende o evento, solta o mutex ou soma um ao semáforo.
fn sinalizar(n: &mut Nucleo, o: &Arc<Objeto>) -> Result<(), u32> {
    let eu = id_da_thread();
    match &mut *travar(&o.estado) {
        Estado::Evento { aceso, .. } => *aceso = true,
        Estado::Semaforo { quantos, maximo } if *quantos < *maximo => *quantos += 1,
        Estado::Semaforo { .. } => return Err(ERRO_SEMAFORO_CHEIO),
        Estado::Mutex { dono, .. } if *dono != eu => return Err(ERRO_NAO_E_O_DONO),
        Estado::Mutex { dono, vezes, .. } => {
            *vezes -= 1;
            if *vezes > 0 {
                return Ok(());
            }
            *dono = 0;
            n.tomados.retain(|(_, m)| !Arc::ptr_eq(m, o));
        }
        Estado::Temporizador { .. }
        | Estado::Thread { .. }
        | Estado::Processo { .. }
        | Estado::Mapa => return Err(ERRO_HANDLE_INVALIDO),
    }
    n.avisar(o);
    Ok(())
}

/// Marca a thread ou o processo como terminado e abandona os mutex que quem chama não soltou.
pub fn terminou(o: &Arc<Objeto>, codigo: u32) {
    let eu = id_da_thread();
    let mut n = travar(&NUCLEO);
    let tomados = std::mem::take(&mut n.tomados);
    let (meus, outros): (Vec<_>, Vec<_>) = tomados.into_iter().partition(|(t, _)| *t == eu);
    n.tomados = outros;
    n.chamadas.retain(|c| c.thread != eu);
    for (_, m) in meus {
        *travar(&m.estado) = Estado::Mutex {
            dono: 0,
            vezes: 0,
            abandonado: true,
        };
        n.avisar(&m);
    }
    match &mut *travar(&o.estado) {
        Estado::Thread { codigo: c } | Estado::Processo { codigo: c } => *c = Some(codigo),
        _ => {}
    }
    n.avisar(o);
}

/// Evento sem nome, apagado, que volta a apagar sozinho.
pub fn evento_solto() -> Arc<Objeto> {
    Objeto::novo(evento(false, false), None)
}

/// Muda um evento de fora das funções do programa.
pub fn acender(o: &Arc<Objeto>, sim: bool) {
    let mut n = travar(&NUCLEO);
    if let Estado::Evento { aceso, .. } = &mut *travar(&o.estado) {
        *aceso = sim;
    }
    n.avisar(o);
}

pub extern "win64" fn wait_for_single_object(handle: usize, ms: u32) -> u32 {
    wait_for_single_object_ex(handle, ms, FALSO)
}

pub extern "win64" fn wait_for_single_object_ex(handle: usize, ms: u32, alerta: i32) -> u32 {
    match para_esperar(handle) {
        Ok(o) => esperar(vec![o], false, ms, None, alerta != 0),
        Err(e) => falhar(e, FALHOU),
    }
}

/// # Safety
/// `handles` precisa ter `n` itens.
pub unsafe extern "win64" fn wait_for_multiple_objects(
    n: u32,
    handles: *const usize,
    todos: i32,
    ms: u32,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe { wait_for_multiple_objects_ex(n, handles, todos, ms, FALSO) }
}

/// # Safety
/// `handles` precisa ter `n` itens.
pub unsafe extern "win64" fn wait_for_multiple_objects_ex(
    n: u32,
    handles: *const usize,
    todos: i32,
    ms: u32,
    alerta: i32,
) -> u32 {
    const MAXIMO: u32 = 64;
    if !(1..=MAXIMO).contains(&n) {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALHOU);
    }
    // Os que querem dizer "esta thread" e "este processo" só valem nas esperas de um objeto.
    let real = |h: usize| match h as isize {
        -2 | -1 => Err(ERRO_HANDLE_INVALIDO),
        _ => para_esperar(h),
    };
    // SAFETY: garantido por quem chama.
    let handles = (0..n as usize).map(|i| unsafe { handles.add(i).read_unaligned() });
    let objetos = match handles.map(real).collect::<Result<Vec<_>, _>>() {
        Ok(o) => o,
        Err(e) => return falhar(e, FALHOU),
    };
    let repete = |i: usize| objetos[..i].iter().any(|o| Arc::ptr_eq(o, &objetos[i]));
    if todos != 0 && (0..objetos.len()).any(repete) {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALHOU);
    }
    esperar(objetos, todos != 0, ms, None, alerta != 0)
}

pub extern "win64" fn signal_object_and_wait(
    sinal: usize,
    espera: usize,
    ms: u32,
    alerta: i32,
) -> u32 {
    match objeto(sinal).and_then(|s| {
        let mutex = matches!(*travar(&s.estado), Estado::Mutex { .. });
        if !mutex && canais::permitido(sinal) & MUDAR == 0 {
            return Err(ERRO_NEGADO);
        }
        Ok((s, para_esperar(espera)?))
    }) {
        Ok((s, o)) => esperar(vec![o], false, ms, Some(&s), alerta != 0),
        Err(e) => falhar(e, FALHOU),
    }
}

/// Cria ou, se o nome já existir, abre. O nome só vale dentro deste processo. Devolve também se
/// já existia.
pub fn criar_com_nome(
    nome: Option<String>,
    tipo: Tipo,
    novo: impl FnOnce() -> Result<Arc<Objeto>, u32>,
) -> Result<(Arc<Objeto>, bool), u32> {
    let Some(nome) = nome.filter(|n| !n.is_empty()) else {
        return Ok((novo()?, false));
    };
    let nome = chave(&nome)?;
    let mut n = travar(&NUCLEO);
    let nomes = n.nomes.get_or_insert_default();
    if let Some(o) = nomes.get(&nome).and_then(Weak::upgrade) {
        if std::mem::discriminant(&*travar(&o.estado)) != tipo {
            return Err(ERRO_HANDLE_INVALIDO);
        }
        return Ok((o, true));
    }
    let o = novo()?;
    nomes.retain(|_, o| o.strong_count() > 0);
    nomes.insert(nome, Arc::downgrade(&o));
    Ok((o, false))
}

fn criar(seguranca: *const Seguranca, nome: Option<String>, estado: Estado, acesso: u32) -> usize {
    let tem = estado.permissoes().unwrap_or(canais::TUDO);
    // Mutex que já nasce tomado.
    let eu = id_da_thread();
    let meu = matches!(estado, Estado::Mutex { dono, .. } if dono == eu);
    let tipo = std::mem::discriminant(&estado);
    let achado = criar_com_nome(nome, tipo, || Ok(Objeto::novo(estado, None)));
    let achado = achado.and_then(|(o, existia)| {
        let acesso = match existia {
            true => pedir_acesso(tem, acesso)?,
            false => dar_acesso(tem, acesso),
        };
        Ok((o, existia, acesso))
    });
    let (o, existia, acesso) = match achado {
        Ok(r) => r,
        Err(e) => return falhar(e, 0),
    };
    if meu && !existia {
        travar(&NUCLEO).tomados.push((eu, o.clone()));
    }
    // SAFETY: as funções públicas exigem que seja nulo ou legível.
    let herda = unsafe { herdavel(seguranca) };
    let aviso = if existia { ERRO_JA_EXISTE } else { 0 };
    falhar(aviso, por_na_tabela(Coisa::Objeto(o, acesso), herda))
}

fn chave(nome: &str) -> Result<String, u32> {
    let sem_prefixo = nome
        .strip_prefix("Local\\")
        .or_else(|| nome.strip_prefix("Global\\"))
        .unwrap_or(nome);
    if sem_prefixo.contains('\\') {
        return Err(ERRO_CAMINHO_NAO_ACHADO);
    }
    Ok(sem_prefixo.into())
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
unsafe fn abrir(acesso: u32, herda: i32, nome: *const u16, serve: fn(&Estado) -> bool) -> usize {
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(nome) };
    let achado = match nome.as_deref() {
        None => Err(ERRO_PARAMETRO_INVALIDO),
        // O nome vazio é o da pasta em que ficam os objetos.
        Some("") => Err(ERRO_HANDLE_INVALIDO),
        Some(nome) => achar_nome(nome, serve),
    };
    let achado = achado.and_then(|o| {
        let tem = travar(&o.estado).permissoes().unwrap_or(canais::TUDO);
        Ok((o, pedir_acesso(tem, acesso)?))
    });
    match achado {
        Ok((o, acesso)) => por_na_tabela(Coisa::Objeto(o, acesso), herda != 0),
        Err(e) => falhar(e, 0),
    }
}

/// Objeto vivo com este nome, se for do tipo esperado.
pub fn achar_nome(nome: &str, serve: fn(&Estado) -> bool) -> Result<Arc<Objeto>, u32> {
    let nome = chave(nome)?;
    let n = travar(&NUCLEO);
    let o = n.nomes.as_ref().and_then(|m| m.get(&nome)?.upgrade());
    let o = o.ok_or(ERRO_ARQUIVO_NAO_ACHADO)?;
    let certo = serve(&travar(&o.estado));
    certo.then_some(o).ok_or(ERRO_HANDLE_INVALIDO)
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe fn ler_nome_curto(nome: *const u8) -> Option<String> {
    if nome.is_null() {
        return None;
    }
    // SAFETY: garantido por quem chama.
    let nome = unsafe { std::slice::from_raw_parts(nome, texto::tamanho(nome)) };
    Some(String::from_utf8_lossy(nome).into_owned())
}

fn evento(manual: bool, aceso: bool) -> Estado {
    Estado::Evento { manual, aceso }
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_event_w(
    seguranca: *const Seguranca,
    manual: i32,
    aceso: i32,
    nome: *const u16,
) -> usize {
    // SAFETY: garantido por quem chama.
    criar(
        seguranca,
        unsafe { ler_nome(nome) },
        evento(manual != 0, aceso != 0),
        TOTAL,
    )
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_event_a(
    seguranca: *const Seguranca,
    manual: i32,
    aceso: i32,
    nome: *const u8,
) -> usize {
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome_curto(nome) };
    criar(seguranca, nome, evento(manual != 0, aceso != 0), TOTAL)
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_event_ex_w(
    seguranca: *const Seguranca,
    nome: *const u16,
    opcoes: u32,
    acesso: u32,
) -> usize {
    if opcoes > 3 {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(nome) };
    criar(
        seguranca,
        nome,
        evento(opcoes & 1 != 0, opcoes & 2 != 0),
        acesso,
    )
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn open_event_w(acesso: u32, herda: i32, nome: *const u16) -> usize {
    // SAFETY: garantido por quem chama.
    unsafe { abrir(acesso, herda, nome, |e| matches!(e, Estado::Evento { .. })) }
}

/// Executa `f` sob a trava geral, se o objeto for do tipo certo e o handle der a permissão.
fn mudar(
    handle: usize,
    permissao: u32,
    serve: fn(&Estado) -> bool,
    f: impl FnOnce(&mut Nucleo, &Arc<Objeto>) -> Result<(), u32>,
) -> i32 {
    let achado = objeto(handle).and_then(|o| {
        let mut n = travar(&NUCLEO);
        if !serve(&travar(&o.estado)) {
            return Err(ERRO_HANDLE_INVALIDO);
        }
        if canais::permitido(handle) & permissao != permissao {
            return Err(ERRO_NEGADO);
        }
        f(&mut n, &o)
    });
    verdade(achado)
}
fn e_evento(e: &Estado) -> bool {
    matches!(e, Estado::Evento { .. })
}
fn e_temporizador(e: &Estado) -> bool {
    matches!(e, Estado::Temporizador { .. })
}

pub extern "win64" fn set_event(handle: usize) -> i32 {
    mudar(handle, MUDAR, e_evento, sinalizar)
}

pub extern "win64" fn reset_event(handle: usize) -> i32 {
    mudar(handle, MUDAR, e_evento, |_, o| {
        if let Estado::Evento { aceso, .. } = &mut *travar(&o.estado) {
            *aceso = false;
        }
        Ok(())
    })
}

/// Solta quem já espera e deixa o evento apagado.
pub extern "win64" fn pulse_event(handle: usize) -> i32 {
    mudar(handle, MUDAR, e_evento, |n, o| {
        sinalizar(n, o)?;
        if let Estado::Evento { aceso, .. } = &mut *travar(&o.estado) {
            *aceso = false;
        }
        Ok(())
    })
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_waitable_timer_w(
    seguranca: *const Seguranca,
    manual: i32,
    nome: *const u16,
) -> usize {
    // SAFETY: garantido por quem chama.
    unsafe { create_waitable_timer_ex_w(seguranca, nome, (manual != 0).into(), TOTAL) }
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_waitable_timer_ex_w(
    seguranca: *const Seguranca,
    nome: *const u16,
    opcoes: u32,
    acesso: u32,
) -> usize {
    const MANUAL: u32 = 1;
    /// Todos já são precisos.
    const PRECISO: u32 = 2;
    if opcoes & !(MANUAL | PRECISO) != 0 {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    let estado = Estado::Temporizador {
        manual: opcoes & MANUAL != 0,
        aceso: false,
    };
    // SAFETY: garantido por quem chama.
    criar(seguranca, unsafe { ler_nome(nome) }, estado, acesso)
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn open_waitable_timer_w(
    acesso: u32,
    herda: i32,
    nome: *const u16,
) -> usize {
    // SAFETY: garantido por quem chama.
    unsafe {
        abrir(acesso, herda, nome, |e| {
            matches!(e, Estado::Temporizador { .. })
        })
    }
}

/// # Safety
/// `quando` precisa ser legível, e `funcao`, nula ou a função documentada.
pub unsafe extern "win64" fn set_waitable_timer(
    handle: usize,
    quando: *const i64,
    periodo: i32,
    funcao: usize,
    dado: usize,
    _acorda_o_computador: i32,
) -> i32 {
    static CUIDADOR: Once = Once::new();
    let Ok(periodo) = u64::try_from(periodo) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    // SAFETY: garantido por quem chama. Negativo é a partir de agora; positivo, uma data.
    let falta = match unsafe { quando.read_unaligned() } {
        q if q <= 0 => q.unsigned_abs(),
        q => (q as u64).saturating_sub(tempo::agora()),
    };
    let falta = Duration::from_micros(falta / 10) + Duration::from_nanos(falta % 10 * 100);
    let avisar = (funcao != 0).then(|| (thread::atual(), funcao, dado));
    let r = mudar(handle, MUDAR, e_temporizador, |n, o| {
        if let Estado::Temporizador { aceso, .. } = &mut *travar(&o.estado) {
            *aceso = false;
        }
        n.desmarcar(o);
        // Uma hora que o relógio nem alcança nunca chega.
        if let Some(quando) = Instant::now().checked_add(falta) {
            n.marcados.push(Marcado {
                objeto: Arc::downgrade(o),
                quando,
                periodo: Duration::from_millis(periodo),
                avisar,
            });
            n.disparar();
        }
        REMARCADO.notify_one();
        Ok(())
    });
    if r == FALSO {
        return r;
    }
    CUIDADOR.call_once(|| {
        std::thread::spawn(cuidar_dos_temporizadores);
    });
    falhar(0, r)
}

/// # Safety
/// Como em `set_waitable_timer`.
pub unsafe extern "win64" fn set_waitable_timer_ex(
    handle: usize,
    quando: *const i64,
    periodo: i32,
    funcao: usize,
    dado: usize,
    _motivo: usize,
    _tolerancia: u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { set_waitable_timer(handle, quando, periodo, funcao, dado, FALSO) }
}

/// Não apaga um temporizador que já disparou.
pub extern "win64" fn cancel_waitable_timer(handle: usize) -> i32 {
    mudar(handle, MUDAR, e_temporizador, |n, o| {
        n.desmarcar(o);
        Ok(())
    })
}

fn mutex(tomado: bool) -> Estado {
    Estado::Mutex {
        dono: if tomado { id_da_thread() } else { 0 },
        vezes: tomado.into(),
        abandonado: false,
    }
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_mutex_w(
    seguranca: *const Seguranca,
    tomado: i32,
    nome: *const u16,
) -> usize {
    // SAFETY: garantido por quem chama.
    criar(
        seguranca,
        unsafe { ler_nome(nome) },
        mutex(tomado != 0),
        TOTAL,
    )
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_mutex_a(
    seguranca: *const Seguranca,
    tomado: i32,
    nome: *const u8,
) -> usize {
    // SAFETY: garantido por quem chama.
    criar(
        seguranca,
        unsafe { ler_nome_curto(nome) },
        mutex(tomado != 0),
        TOTAL,
    )
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_mutex_ex_w(
    seguranca: *const Seguranca,
    nome: *const u16,
    opcoes: u32,
    acesso: u32,
) -> usize {
    if opcoes > 1 {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    // SAFETY: garantido por quem chama.
    criar(
        seguranca,
        unsafe { ler_nome(nome) },
        mutex(opcoes & 1 != 0),
        acesso,
    )
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn open_mutex_w(acesso: u32, herda: i32, nome: *const u16) -> usize {
    // SAFETY: garantido por quem chama.
    unsafe { abrir(acesso, herda, nome, |e| matches!(e, Estado::Mutex { .. })) }
}

pub extern "win64" fn release_mutex(handle: usize) -> i32 {
    // Quem tem o mutex sempre pode soltar.
    let serve = |e: &Estado| matches!(e, Estado::Mutex { .. });
    mudar(handle, 0, serve, sinalizar)
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_semaphore_w(
    seguranca: *const Seguranca,
    quantos: i32,
    maximo: i32,
    nome: *const u16,
) -> usize {
    // SAFETY: garantido por quem chama.
    unsafe { create_semaphore_ex_w(seguranca, quantos, maximo, nome, 0, TOTAL) }
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_semaphore_ex_w(
    seguranca: *const Seguranca,
    quantos: i32,
    maximo: i32,
    nome: *const u16,
    opcoes: u32,
    acesso: u32,
) -> usize {
    if opcoes != 0 || maximo <= 0 || !(0..=maximo).contains(&quantos) {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(nome) };
    criar(
        seguranca,
        nome,
        Estado::Semaforo { quantos, maximo },
        acesso,
    )
}

/// # Safety
/// `antes` precisa ser nulo ou gravável.
pub unsafe extern "win64" fn release_semaphore(handle: usize, soma: i32, antes: *mut i32) -> i32 {
    let serve = |e: &Estado| matches!(e, Estado::Semaforo { .. });
    mudar(handle, MUDAR, serve, |n, o| {
        if soma <= 0 {
            return Err(ERRO_PARAMETRO_INVALIDO);
        }
        match &mut *travar(&o.estado) {
            Estado::Semaforo { quantos, maximo } => {
                let novo = quantos.checked_add(soma).filter(|n| n <= maximo);
                let novo = novo.ok_or(ERRO_SEMAFORO_CHEIO)?;
                if !antes.is_null() {
                    // SAFETY: não é nulo, e quem chama garante que é gravável.
                    unsafe { antes.write_unaligned(*quantos) };
                }
                *quantos = novo;
            }
            _ => return Err(ERRO_HANDLE_INVALIDO),
        }
        n.avisar(o);
        Ok(())
    })
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_waitable_timer_ex_a(
    seguranca: *const Seguranca,
    nome: *const u8,
    opcoes: u32,
    acesso: u32,
) -> usize {
    // A outra versão também aceita 2.
    if opcoes > 1 {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome_curto(nome) };
    let estado = Estado::Temporizador {
        manual: opcoes != 0,
        aceso: false,
    };
    criar(seguranca, nome, estado, acesso)
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn open_semaphore_w(acesso: u32, herda: i32, nome: *const u16) -> usize {
    // SAFETY: garantido por quem chama.
    unsafe {
        abrir(acesso, herda, nome, |e| {
            matches!(e, Estado::Semaforo { .. })
        })
    }
}

/// Versões com nome de um byte por letra: convertem e chamam as outras.
macro_rules! com_nome_curto {
    ($($curta:ident => $longa:ident($($antes:ident: $a:ty),*; nome $(, $depois:ident: $d:ty)*);)*) => {$(
        /// # Safety
        /// `nome` precisa ser nulo ou terminar em zero.
        pub unsafe extern "win64" fn $curta($($antes: $a,)* nome: *const u8 $(, $depois: $d)*) -> usize {
            // SAFETY: garantido por quem chama.
            let nome = unsafe { ler_nome_curto(nome) };
            let nome = nome.map(|n| n.encode_utf16().chain([0]).collect::<Vec<u16>>());
            let nome = nome.as_ref().map_or(std::ptr::null(), |n| n.as_ptr());
            // SAFETY: garantido por quem chama; o nome vive até a volta.
            unsafe { $longa($($antes,)* nome $(, $depois)*) }
        }
    )*};
}
com_nome_curto! {
    create_event_ex_a => create_event_ex_w(s: *const Seguranca; nome, opcoes: u32, acesso: u32);
    open_event_a => open_event_w(acesso: u32, herda: i32; nome);
    create_mutex_ex_a => create_mutex_ex_w(s: *const Seguranca; nome, opcoes: u32, acesso: u32);
    open_mutex_a => open_mutex_w(acesso: u32, herda: i32; nome);
    create_semaphore_a => create_semaphore_w(s: *const Seguranca, n: i32, maximo: i32; nome);
    create_semaphore_ex_a => create_semaphore_ex_w(s: *const Seguranca, n: i32, maximo: i32; nome, opcoes: u32, acesso: u32);
    open_semaphore_a => open_semaphore_w(acesso: u32, herda: i32; nome);
    create_waitable_timer_a => create_waitable_timer_w(s: *const Seguranca, manual: i32; nome);
    open_waitable_timer_a => open_waitable_timer_w(acesso: u32, herda: i32; nome);
}
