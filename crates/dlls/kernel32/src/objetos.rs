//! Objetos em que se pode esperar: threads, eventos, mutex e semáforos.
//! Requisitos em `specs/A02/SPEC.md`.
//!
//! Uma trava só protege o estado de todos. Quem muda um objeto entrega o resultado direto a quem
//! esperava há mais tempo, então ninguém fura a fila.

use crate::caminhos::ler_nome;
use crate::canais::{objeto, para_esperar, por_na_tabela, Coisa};
use crate::*;
use basculante_plataforma::{id_da_thread, processos::Filho};
use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, Weak};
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
    resultado: Mutex<Option<u32>>,
    aviso: Condvar,
}

struct Nucleo {
    fila: Vec<Arc<Esperador>>,
    /// Mutex tomados e por qual thread, para soltar os que ela abandonar.
    tomados: Vec<(u32, Arc<Objeto>)>,
    nomes: Option<HashMap<String, Weak<Objeto>>>,
}
static NUCLEO: Mutex<Nucleo> = Mutex::new(Nucleo {
    fila: Vec::new(),
    tomados: Vec::new(),
    nomes: None,
});

const EXECUTANDO: u32 = 259;
const PRAZO: u32 = 0x102;
const ABANDONADO: u32 = 0x80;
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
            Estado::Evento { aceso, .. } => aceso,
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
            Estado::Evento { manual, aceso } => *aceso = *manual,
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
}

pub fn prazo(ms: u32) -> Option<Duration> {
    (ms != SEM_PRAZO).then(|| Duration::from_millis(ms.into()))
}

fn esperar(objetos: Vec<Arc<Objeto>>, todos: bool, ms: u32, sinal: Option<&Arc<Objeto>>) -> u32 {
    const FATIA: u32 = 5;
    let limite = prazo(ms).map(|p| Instant::now() + p);
    let mut sinal = sinal;
    // Esperar pelo teclado é ir buscar as teclas de tempos em tempos.
    while console::buscar_teclas(&objetos) {
        let falta = limite.map(|l| l.saturating_duration_since(Instant::now()));
        let falta = falta.map_or(FATIA, |f| f.as_millis().min(FATIA.into()) as u32);
        let r = esperar_uma_vez(objetos.clone(), todos, falta, sinal.take());
        if r != PRAZO || limite.is_some_and(|l| Instant::now() >= l) {
            return r;
        }
    }
    esperar_uma_vez(objetos, todos, ms, sinal)
}

fn esperar_uma_vez(
    objetos: Vec<Arc<Objeto>>,
    todos: bool,
    ms: u32,
    sinal: Option<&Arc<Objeto>>,
) -> u32 {
    let eu = id_da_thread();
    let limite = prazo(ms).map(|p| Instant::now() + p);
    let mut n = travar(&NUCLEO);
    if let Some(s) = sinal {
        if let Err(e) = sinalizar(&mut n, s) {
            return falhar(e, FALHOU);
        }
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
        Estado::Thread { .. } | Estado::Processo { .. } | Estado::Mapa => {
            return Err(ERRO_HANDLE_INVALIDO)
        }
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

/// Muda um evento de fora das funções do programa.
pub fn acender(o: &Arc<Objeto>, sim: bool) {
    let mut n = travar(&NUCLEO);
    if let Estado::Evento { aceso, .. } = &mut *travar(&o.estado) {
        *aceso = sim;
    }
    n.avisar(o);
}

pub extern "win64" fn wait_for_single_object(handle: usize, ms: u32) -> u32 {
    match para_esperar(handle) {
        Ok(o) => esperar(vec![o], false, ms, None),
        Err(e) => falhar(e, FALHOU),
    }
}

pub extern "win64" fn wait_for_single_object_ex(handle: usize, ms: u32, _alerta: i32) -> u32 {
    wait_for_single_object(handle, ms)
}

/// # Safety
/// `handles` precisa ter `n` itens.
pub unsafe extern "win64" fn wait_for_multiple_objects(
    n: u32,
    handles: *const usize,
    todos: i32,
    ms: u32,
) -> u32 {
    const MAXIMO: u32 = 64;
    if !(1..=MAXIMO).contains(&n) {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALHOU);
    }
    // SAFETY: garantido por quem chama.
    let handles = (0..n as usize).map(|i| unsafe { handles.add(i).read_unaligned() });
    let objetos = match handles.map(para_esperar).collect::<Result<Vec<_>, _>>() {
        Ok(o) => o,
        Err(e) => return falhar(e, FALHOU),
    };
    let repete = |i: usize| objetos[..i].iter().any(|o| Arc::ptr_eq(o, &objetos[i]));
    if todos != 0 && (0..objetos.len()).any(repete) {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALHOU);
    }
    esperar(objetos, todos != 0, ms, None)
}

/// # Safety
/// `handles` precisa ter `n` itens.
pub unsafe extern "win64" fn wait_for_multiple_objects_ex(
    n: u32,
    handles: *const usize,
    todos: i32,
    ms: u32,
    _alerta: i32,
) -> u32 {
    // SAFETY: garantido por quem chama.
    unsafe { wait_for_multiple_objects(n, handles, todos, ms) }
}

pub extern "win64" fn signal_object_and_wait(sinal: usize, espera: usize, ms: u32, _: i32) -> u32 {
    match objeto(sinal).and_then(|s| Ok((s, para_esperar(espera)?))) {
        Ok((s, o)) => esperar(vec![o], false, ms, Some(&s)),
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

fn criar(seguranca: *const Seguranca, nome: Option<String>, estado: Estado) -> usize {
    // Mutex que já nasce tomado.
    let eu = id_da_thread();
    let meu = matches!(estado, Estado::Mutex { dono, .. } if dono == eu);
    let tipo = std::mem::discriminant(&estado);
    let achado = criar_com_nome(nome, tipo, || Ok(Objeto::novo(estado, None)));
    let (o, existia) = match achado {
        Ok(r) => r,
        Err(e) => return falhar(e, 0),
    };
    if meu && !existia {
        travar(&NUCLEO).tomados.push((eu, o.clone()));
    }
    // SAFETY: as funções públicas exigem que seja nulo ou legível.
    let herda = unsafe { herdavel(seguranca) };
    let aviso = if existia { ERRO_JA_EXISTE } else { 0 };
    falhar(aviso, por_na_tabela(Coisa::Objeto(o, canais::TUDO), herda))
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
unsafe fn abrir(herda: i32, nome: *const u16, serve: fn(&Estado) -> bool) -> usize {
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(nome) }.unwrap_or_default();
    match achar_nome(&nome, serve) {
        Ok(o) => por_na_tabela(Coisa::Objeto(o, canais::TUDO), herda != 0),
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
    criar(seguranca, nome, evento(manual != 0, aceso != 0))
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_event_ex_w(
    seguranca: *const Seguranca,
    nome: *const u16,
    opcoes: u32,
    _acesso: u32,
) -> usize {
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(nome) };
    criar(seguranca, nome, evento(opcoes & 1 != 0, opcoes & 2 != 0))
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn open_event_w(_: u32, herda: i32, nome: *const u16) -> usize {
    // SAFETY: garantido por quem chama.
    unsafe { abrir(herda, nome, |e| matches!(e, Estado::Evento { .. })) }
}

/// Executa `f` com o estado do objeto, sob a trava geral.
fn mudar(handle: usize, f: impl FnOnce(&mut Nucleo, &Arc<Objeto>) -> Result<(), u32>) -> i32 {
    verdade(objeto(handle).and_then(|o| f(&mut travar(&NUCLEO), &o)))
}

pub extern "win64" fn set_event(handle: usize) -> i32 {
    mudar(handle, |n, o| {
        if !matches!(*travar(&o.estado), Estado::Evento { .. }) {
            return Err(ERRO_HANDLE_INVALIDO);
        }
        sinalizar(n, o)
    })
}

pub extern "win64" fn reset_event(handle: usize) -> i32 {
    mudar(handle, |_, o| match &mut *travar(&o.estado) {
        Estado::Evento { aceso, .. } => {
            *aceso = false;
            Ok(())
        }
        _ => Err(ERRO_HANDLE_INVALIDO),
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
    criar(seguranca, unsafe { ler_nome(nome) }, mutex(tomado != 0))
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
    )
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_mutex_ex_w(
    seguranca: *const Seguranca,
    nome: *const u16,
    opcoes: u32,
    _acesso: u32,
) -> usize {
    // SAFETY: garantido por quem chama.
    criar(seguranca, unsafe { ler_nome(nome) }, mutex(opcoes & 1 != 0))
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn open_mutex_w(_: u32, herda: i32, nome: *const u16) -> usize {
    // SAFETY: garantido por quem chama.
    unsafe { abrir(herda, nome, |e| matches!(e, Estado::Mutex { .. })) }
}

pub extern "win64" fn release_mutex(handle: usize) -> i32 {
    mudar(handle, |n, o| {
        if !matches!(*travar(&o.estado), Estado::Mutex { .. }) {
            return Err(ERRO_HANDLE_INVALIDO);
        }
        sinalizar(n, o)
    })
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_semaphore_w(
    seguranca: *const Seguranca,
    quantos: i32,
    maximo: i32,
    nome: *const u16,
) -> usize {
    if maximo <= 0 || !(0..=maximo).contains(&quantos) {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    // SAFETY: garantido por quem chama.
    let nome = unsafe { ler_nome(nome) };
    criar(seguranca, nome, Estado::Semaforo { quantos, maximo })
}

/// # Safety
/// `nome` precisa ser nulo ou terminar em zero.
pub unsafe extern "win64" fn create_semaphore_ex_w(
    seguranca: *const Seguranca,
    quantos: i32,
    maximo: i32,
    nome: *const u16,
    _opcoes: u32,
    _acesso: u32,
) -> usize {
    // SAFETY: garantido por quem chama.
    unsafe { create_semaphore_w(seguranca, quantos, maximo, nome) }
}

/// # Safety
/// `antes` precisa ser nulo ou gravável.
pub unsafe extern "win64" fn release_semaphore(handle: usize, soma: i32, antes: *mut i32) -> i32 {
    mudar(handle, |n, o| {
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
