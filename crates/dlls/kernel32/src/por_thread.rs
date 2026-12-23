//! Valores por thread (`Tls*`) e por fibra (`Fls*`). Sem fibras, os dois são por thread.

use crate::*;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::*};
use std::sync::{Arc, Mutex, MutexGuard};

const TLS_MAXIMO: usize = 1088;
const FLS_MAXIMO: usize = 4080;
const SEM_INDICE: u32 = u32::MAX;

type Retorno = usize;
/// Valores de fibra de uma thread. Outra thread pode soltar o índice, então são compartilhados.
type Valores = [AtomicUsize; FLS_MAXIMO];

thread_local! {
    /// Valor e versão do índice em que foi gravado.
    static TLS: [Cell<(u32, usize)>; TLS_MAXIMO] =
        const { [const { Cell::new((0, 0)) }; TLS_MAXIMO] };
    static FLS: Arc<Valores> = {
        let novos = Arc::new([const { AtomicUsize::new(0) }; FLS_MAXIMO]);
        travar(&THREADS).push(novos.clone());
        novos
    };
}
static TLS_USADOS: Mutex<[bool; TLS_MAXIMO]> = Mutex::new([false; TLS_MAXIMO]);
/// Muda quando o índice é solto, o que zera os valores de todas as threads.
static TLS_VERSOES: [AtomicU32; TLS_MAXIMO] = [const { AtomicU32::new(0) }; TLS_MAXIMO];
/// Livre, ou usado com ou sem função de aviso.
static FLS_USADOS: Mutex<[Option<Option<Retorno>>; FLS_MAXIMO]> = Mutex::new([None; FLS_MAXIMO]);
static THREADS: Mutex<Vec<Arc<Valores>>> = Mutex::new(Vec::new());

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub extern "win64" fn tls_alloc() -> u32 {
    let mut usados = travar(&TLS_USADOS);
    let Some(i) = usados.iter().position(|u| !u) else {
        return falhar(ERRO_SEM_MEMORIA, SEM_INDICE);
    };
    usados[i] = true;
    i as u32
}

pub extern "win64" fn tls_free(i: u32) -> i32 {
    match travar(&TLS_USADOS).get_mut(i as usize) {
        Some(u) if *u => {
            *u = false;
            TLS_VERSOES[i as usize].fetch_add(1, SeqCst);
            VERDADEIRO
        }
        _ => falhar(ERRO_PARAMETRO_INVALIDO, FALSO),
    }
}

/// O sucesso também zera o último erro: zero é um valor possível.
pub extern "win64" fn tls_get_value(i: u32) -> usize {
    match TLS.with(|t| t.get(i as usize).map(Cell::get)) {
        Some((versao, v)) if versao == TLS_VERSOES[i as usize].load(SeqCst) => falhar(0, v),
        Some(_) => falhar(0, 0),
        None => falhar(ERRO_PARAMETRO_INVALIDO, 0),
    }
}

pub extern "win64" fn tls_set_value(i: u32, valor: usize) -> i32 {
    let Some(versao) = TLS_VERSOES.get(i as usize) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    TLS.with(|t| t[i as usize].set((versao.load(SeqCst), valor)));
    VERDADEIRO
}

pub extern "win64" fn fls_alloc(aviso: Retorno) -> u32 {
    let mut usados = travar(&FLS_USADOS);
    let Some(i) = usados.iter().position(Option::is_none) else {
        return falhar(ERRO_SEM_MEMORIA, SEM_INDICE);
    };
    usados[i] = Some((aviso != 0).then_some(aviso));
    i as u32
}

pub extern "win64" fn fls_free(i: u32) -> i32 {
    let i = i as usize;
    // A trava é solta antes do aviso, que pode chamar estas funções de novo.
    let Some(aviso) = travar(&FLS_USADOS).get_mut(i).and_then(Option::take) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    // Vale para os valores de todas as threads vivas.
    let mut n = 0;
    loop {
        let Some(valores) = travar(&THREADS).get(n).cloned() else {
            break;
        };
        n += 1;
        let valor = valores[i].swap(0, SeqCst);
        drop(valores);
        avisar(aviso, valor);
    }
    VERDADEIRO
}

fn avisar(aviso: Option<Retorno>, valor: usize) {
    if let (Some(f), true) = (aviso, valor != 0) {
        // SAFETY: função registrada pelo programa para receber o valor dele.
        unsafe { excecoes::chamar(f, [valor, 0, 0]) };
    }
}

/// Avisos de fim da thread, para os valores dela que não são zero.
pub fn encerrar() {
    for i in 0..FLS_MAXIMO {
        let aviso = travar(&FLS_USADOS)[i];
        if let Some(aviso) = aviso {
            avisar(aviso, FLS.with(|f| f[i].swap(0, SeqCst)));
        }
    }
    let meus = FLS.with(Arc::as_ptr);
    travar(&THREADS).retain(|v| Arc::as_ptr(v) != meus);
}

pub extern "win64" fn fls_get_value(i: u32) -> usize {
    match FLS.with(|t| Some(t.get(i as usize)?.load(SeqCst))) {
        Some(v) => falhar(0, v),
        None => falhar(ERRO_PARAMETRO_INVALIDO, 0),
    }
}

pub extern "win64" fn fls_set_value(i: u32, valor: usize) -> i32 {
    match FLS.with(|t| t.get(i as usize).map(|c| c.store(valor, SeqCst))) {
        Some(()) => VERDADEIRO,
        None => falhar(ERRO_PARAMETRO_INVALIDO, FALSO),
    }
}
