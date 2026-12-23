//! Travas leves: seção crítica, trava de leitura e escrita, condição, espera por endereço e
//! início único. Nenhuma usa handles. Requisitos em `specs/A02/SPEC.md`.

use crate::objetos::prazo;
use crate::*;
use basculante_plataforma::espera::{acordar, esperar};
use basculante_plataforma::id_da_thread;
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering::*};
use std::sync::Mutex;
use std::time::Instant;

/// Posições observadas no Windows: trava em 8, recursão em 12 e dono em 16.
#[repr(C)]
pub struct Secao {
    reservado: usize,
    trava: AtomicU32,
    recursao: AtomicU32,
    dono: AtomicUsize,
    semaforo: usize,
    voltas: usize,
}
const LIVRE: u32 = u32::MAX;
const TOMADA: u32 = 0;
/// Tomada, e pode haver alguém dormindo.
const DISPUTADA: u32 = 1;

/// # Safety
/// `s` precisa apontar para 40 bytes graváveis.
pub unsafe extern "win64" fn initialize_critical_section(s: *mut Secao, voltas: u32) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        s.write(Secao {
            reservado: 0,
            trava: AtomicU32::new(LIVRE),
            recursao: AtomicU32::new(0),
            dono: AtomicUsize::new(0),
            semaforo: 0,
            voltas: voltas as usize & 0xff_ffff,
        });
    }
    VERDADEIRO
}

pub extern "win64" fn try_enter_critical_section(s: &Secao) -> i32 {
    let eu = id_da_thread() as usize;
    if s.dono.load(Relaxed) != eu {
        let r = s.trava.compare_exchange(LIVRE, TOMADA, Acquire, Relaxed);
        if r.is_err() {
            return FALSO;
        }
        s.dono.store(eu, Relaxed);
    }
    s.recursao.fetch_add(1, Relaxed);
    VERDADEIRO
}

pub extern "win64" fn enter_critical_section(s: &Secao) {
    if try_enter_critical_section(s) != 0 {
        return;
    }
    while s.trava.swap(DISPUTADA, Acquire) != LIVRE {
        esperar(&s.trava, DISPUTADA, None);
    }
    s.dono.store(id_da_thread() as usize, Relaxed);
    s.recursao.fetch_add(1, Relaxed);
}

pub extern "win64" fn leave_critical_section(s: &Secao) {
    if s.recursao.fetch_sub(1, Relaxed) == 1 {
        s.dono.store(0, Relaxed);
        let trava = &raw const s.trava;
        // Depois de solta, outra thread já pode ter destruído a seção: só o endereço é usado.
        if s.trava.swap(LIVRE, Release) == DISPUTADA {
            acordar(trava, 1);
        }
    }
}

pub extern "win64" fn delete_critical_section(_: &Secao) {}

/// Trava de leitura e escrita. Zero é livre, como no Windows; só a primeira metade é usada.
type Trava = AtomicU32;
const ESCRITA: u32 = 0x3fff_ffff;
const HA_ESPERA: u32 = 0x4000_0000;

/// Tenta uma vez. No erro, devolve o valor visto.
fn tentar_srw(t: &Trava, exclusiva: bool) -> Result<(), u32> {
    let mut v = t.load(Relaxed);
    loop {
        let quantos = v & ESCRITA;
        let novo = match (exclusiva, quantos) {
            (true, 0) => v | ESCRITA,
            // Quem já espera para escrever passa na frente de novos leitores.
            (false, n) if n < ESCRITA - 1 && v & HA_ESPERA == 0 => v + 1,
            _ => return Err(v),
        };
        match t.compare_exchange_weak(v, novo, Acquire, Relaxed) {
            Ok(_) => return Ok(()),
            Err(outro) => v = outro,
        }
    }
}

fn tomar_srw(t: &Trava, exclusiva: bool) {
    while let Err(v) = tentar_srw(t, exclusiva) {
        let marcado = v | HA_ESPERA;
        if v == marcado || t.compare_exchange(v, marcado, Relaxed, Relaxed).is_ok() {
            esperar(t, marcado, None);
        }
    }
}

fn soltar_srw(t: &Trava, exclusiva: bool) {
    let sai = if exclusiva { ESCRITA } else { 1 };
    let mut v = t.load(Relaxed);
    loop {
        let resto = v.wrapping_sub(sai);
        // O último a sair acorda todos, que disputam de novo.
        let novo = if resto & ESCRITA == 0 { 0 } else { resto };
        match t.compare_exchange_weak(v, novo, Release, Relaxed) {
            Ok(_) => {
                if novo == 0 && v & HA_ESPERA != 0 {
                    acordar(t, i32::MAX);
                }
                return;
            }
            Err(outro) => v = outro,
        }
    }
}

/// Prepara uma trava, condição ou início único: tudo zero.
///
/// # Safety
/// `t` precisa apontar para 8 bytes graváveis.
pub unsafe extern "win64" fn initialize_srw_lock(t: *mut u64) {
    // SAFETY: garantido por quem chama.
    unsafe { t.write(0) };
}
pub extern "win64" fn acquire_srw_lock_exclusive(t: &Trava) {
    tomar_srw(t, true);
}
pub extern "win64" fn acquire_srw_lock_shared(t: &Trava) {
    tomar_srw(t, false);
}
pub extern "win64" fn release_srw_lock_exclusive(t: &Trava) {
    soltar_srw(t, true);
}
pub extern "win64" fn release_srw_lock_shared(t: &Trava) {
    soltar_srw(t, false);
}
pub extern "win64" fn try_acquire_srw_lock_exclusive(t: &Trava) -> u8 {
    tentar_srw(t, true).is_ok().into()
}
pub extern "win64" fn try_acquire_srw_lock_shared(t: &Trava) -> u8 {
    tentar_srw(t, false).is_ok().into()
}

/// Condição: um contador de avisos. Quem dorme anota o valor antes de soltar a trava.
fn dormir(c: &AtomicU32, ms: u32, soltar: impl FnOnce(), tomar: impl FnOnce()) -> i32 {
    let visto = c.load(SeqCst);
    soltar();
    let acordou = esperar(c, visto, prazo(ms)) || c.load(SeqCst) != visto;
    tomar();
    if acordou {
        VERDADEIRO
    } else {
        falhar(ERRO_PRAZO_ACABOU, FALSO)
    }
}

pub extern "win64" fn sleep_condition_variable_cs(c: &AtomicU32, s: &Secao, ms: u32) -> i32 {
    let sair = || leave_critical_section(s);
    dormir(c, ms, sair, || enter_critical_section(s))
}

pub extern "win64" fn sleep_condition_variable_srw(
    c: &AtomicU32,
    t: &Trava,
    ms: u32,
    opcoes: u32,
) -> i32 {
    let exclusiva = opcoes & 1 == 0;
    let sair = || soltar_srw(t, exclusiva);
    dormir(c, ms, sair, || tomar_srw(t, exclusiva))
}

pub extern "win64" fn wake_condition_variable(c: &AtomicU32) {
    c.fetch_add(1, SeqCst);
    acordar(c, 1);
}

pub extern "win64" fn wake_all_condition_variable(c: &AtomicU32) {
    c.fetch_add(1, SeqCst);
    acordar(c, i32::MAX);
}

/// Contadores de avisos da espera por endereço. Endereços diferentes podem dividir um contador:
/// isso só causa despertares à toa, que a função permite.
static FILAS: [AtomicU32; 64] = [const { AtomicU32::new(0) }; 64];

fn fila(onde: usize) -> &'static AtomicU32 {
    &FILAS[(onde >> 3 ^ onde >> 9) % FILAS.len()]
}

/// # Safety
/// Os dois endereços precisam ter `n` bytes legíveis.
pub unsafe extern "win64" fn wait_on_address(
    onde: *const u8,
    compara: *const u8,
    n: usize,
    ms: u32,
) -> i32 {
    // SAFETY: garantido por quem chama. As leituras são inteiras, como as gravações do programa.
    let igual = || unsafe {
        Some(match n {
            1 => onde.read_volatile() == compara.read(),
            2 => onde.cast::<u16>().read_volatile() == compara.cast::<u16>().read_unaligned(),
            4 => onde.cast::<u32>().read_volatile() == compara.cast::<u32>().read_unaligned(),
            8 => onde.cast::<u64>().read_volatile() == compara.cast::<u64>().read_unaligned(),
            _ => return None,
        })
    };
    if !matches!(n, 1 | 2 | 4 | 8) || !(onde as usize).is_multiple_of(n) {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    let fila = fila(onde as usize);
    let limite = prazo(ms).map(|p| Instant::now() + p);
    let inicio = fila.load(SeqCst);
    while igual() == Some(true) {
        // Um aviso para outro endereço não pode encurtar o prazo.
        let falta = limite.map(|l| l.saturating_duration_since(Instant::now()));
        if falta.is_some_and(|f| f.is_zero()) {
            return falhar(ERRO_PRAZO_ACABOU, FALSO);
        }
        let visto = fila.load(SeqCst);
        if visto != inicio {
            break;
        }
        esperar(fila, visto, falta);
    }
    VERDADEIRO
}

pub extern "win64" fn wake_by_address(onde: usize) {
    let fila = fila(onde);
    fila.fetch_add(1, SeqCst);
    acordar(fila, i32::MAX);
}

/// Início único: zero, em andamento (1 ou 3) ou pronto (2, com o valor nos outros bits).
type Unico = AtomicU64;
const EM_ANDAMENTO: u64 = 1;
const PRONTO: u64 = 2;
const EM_PARALELO: u64 = 3;

fn comecar(o: &Unico, paralelo: bool) -> Option<u64> {
    let andamento = if paralelo { EM_PARALELO } else { EM_ANDAMENTO };
    loop {
        let fila = fila(o as *const _ as usize);
        let aviso = fila.load(SeqCst);
        match o.compare_exchange(0, andamento, SeqCst, SeqCst) {
            Ok(_) => return None,
            Err(v) if v & 3 == PRONTO => return Some(v & !3),
            Err(EM_PARALELO) if paralelo => return None,
            Err(_) => esperar(fila, aviso, None),
        };
    }
}

/// # Safety
/// `pendente` precisa ser gravável; `valor`, nulo ou gravável.
pub unsafe extern "win64" fn init_once_begin_initialize(
    o: &Unico,
    opcoes: u32,
    pendente: *mut i32,
    valor: *mut u64,
) -> i32 {
    const SO_CONFERIR: u32 = 1;
    const PARALELO: u32 = 2;
    if opcoes > PARALELO {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    let v = o.load(SeqCst);
    if opcoes == SO_CONFERIR && v & 3 != PRONTO {
        return falhar(ERRO_FALHA_GERAL, FALSO);
    }
    let pronto = comecar(o, opcoes == PARALELO);
    // SAFETY: garantido por quem chama.
    unsafe {
        pendente.write(pronto.is_none().into());
        if let (Some(v), false) = (pronto, valor.is_null()) {
            valor.write(v);
        }
    }
    VERDADEIRO
}

pub extern "win64" fn init_once_complete(o: &Unico, opcoes: u32, valor: u64) -> i32 {
    const PARALELO: u32 = 2;
    const FALHOU: u32 = 4;
    let falhou = opcoes & FALHOU != 0;
    if opcoes & !(PARALELO | FALHOU) != 0 || opcoes == PARALELO | FALHOU || valor & 3 != 0 {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    let andamento = if opcoes & PARALELO != 0 {
        EM_PARALELO
    } else {
        EM_ANDAMENTO
    };
    let novo = if falhou { 0 } else { valor | PRONTO };
    if o.compare_exchange(andamento, novo, SeqCst, SeqCst).is_err() {
        return falhar(ERRO_FALHA_GERAL, FALSO);
    }
    wake_by_address(o as *const _ as usize);
    VERDADEIRO
}

/// # Safety
/// `f` precisa ser a função documentada; `valor`, nulo ou gravável.
pub unsafe extern "win64" fn init_once_execute_once(
    o: &Unico,
    f: usize,
    dado: usize,
    valor: *mut u64,
) -> i32 {
    let v = match comecar(o, false) {
        Some(v) => v,
        None => {
            let mut novo = 0u64;
            let args = [o as *const _ as usize, dado, &raw mut novo as usize];
            // SAFETY: garantido por quem chama.
            if unsafe { excecoes::chamar(f, args) } as i32 == FALSO {
                init_once_complete(o, 4, 0);
                return FALSO;
            }
            if init_once_complete(o, 0, novo) == FALSO {
                return FALSO;
            }
            novo
        }
    };
    if !valor.is_null() {
        // SAFETY: não é nulo, e quem chama garante que é gravável.
        unsafe { valor.write(v) };
    }
    VERDADEIRO
}

/// Lista encadeada: 16 bits de quantidade e 48 de sequência, depois o primeiro item.
type Lista = [u64; 2];
/// Todas as operações passam por aqui, então uma trava só basta.
static LISTAS: Mutex<()> = Mutex::new(());

/// Troca o primeiro item e ajusta a quantidade. Devolve o primeiro item anterior.
///
/// # Safety
/// `lista` precisa ser uma lista válida, e os itens dela, legíveis e graváveis.
unsafe fn mudar_lista(lista: *mut Lista, f: impl Fn(u64, u16) -> (u64, u16)) -> u64 {
    let _trava = LISTAS.lock().unwrap_or_else(|e| e.into_inner());
    // SAFETY: garantido por quem chama; a trava impede outro acesso.
    unsafe {
        let [estado, primeiro] = *lista;
        let (novo, quantos) = f(primeiro, estado as u16);
        *lista = [
            (estado & !0xffff).wrapping_add(1 << 16) | u64::from(quantos),
            novo,
        ];
        primeiro
    }
}

/// # Safety
/// `lista` precisa ser válida, e `item`, ter 8 bytes graváveis.
pub unsafe extern "win64" fn push_entry_slist(lista: *mut Lista, item: *mut u64) -> u64 {
    // SAFETY: garantido por quem chama.
    unsafe {
        mudar_lista(lista, |primeiro, n| {
            *item = primeiro;
            (item as u64, n.wrapping_add(1))
        })
    }
}

/// # Safety
/// `lista` precisa ser válida.
pub unsafe extern "win64" fn pop_entry_slist(lista: *mut Lista) -> u64 {
    // SAFETY: garantido por quem chama.
    unsafe {
        mudar_lista(lista, |primeiro, n| match primeiro {
            0 => (0, 0),
            p => (*(p as *const u64), n.wrapping_sub(1)),
        })
    }
}

/// # Safety
/// `lista` precisa ser válida.
pub unsafe extern "win64" fn flush_slist(lista: *mut Lista) -> u64 {
    // SAFETY: garantido por quem chama.
    unsafe { mudar_lista(lista, |_, _| (0, 0)) }
}

/// # Safety
/// `lista` precisa ser válida.
pub unsafe extern "win64" fn query_depth_slist(lista: *const Lista) -> u16 {
    // SAFETY: garantido por quem chama.
    unsafe { (*lista)[0] as u16 }
}

/// # Safety
/// `lista` precisa apontar para 16 bytes graváveis.
pub unsafe extern "win64" fn initialize_slist_head(lista: *mut [u64; 2]) {
    // SAFETY: garantido por quem chama.
    unsafe { lista.write([0; 2]) };
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn lista_encadeada() {
        let mut lista: Lista = [0; 2];
        let mut itens = [0u64; 3];
        let l = &raw mut lista;
        // SAFETY: a lista e os itens vivem até o fim do teste.
        unsafe {
            assert_eq!(pop_entry_slist(l), 0);
            let p: Vec<u64> = itens.iter_mut().map(|i| &raw mut *i as u64).collect();
            assert_eq!(push_entry_slist(l, p[0] as *mut u64), 0);
            assert_eq!(push_entry_slist(l, p[1] as *mut u64), p[0]);
            assert_eq!(push_entry_slist(l, p[2] as *mut u64), p[1]);
            assert_eq!(query_depth_slist(l), 3);
            assert_eq!(pop_entry_slist(l), p[2]);
            assert_eq!(flush_slist(l), p[1]);
            assert_eq!((query_depth_slist(l), pop_entry_slist(l)), (0, 0));
        }
    }
}
