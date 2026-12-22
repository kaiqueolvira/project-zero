//! Valores por thread (`Tls*`) e por fibra (`Fls*`). Sem fibras, os dois são por thread.

use crate::*;
use std::sync::{Mutex, MutexGuard};

const TLS_MAXIMO: usize = 1088;
const FLS_MAXIMO: usize = 4080;
const SEM_INDICE: u32 = u32::MAX;

type Retorno = extern "win64" fn(usize);

thread_local! {
    static TLS: [Cell<usize>; TLS_MAXIMO] = const { [const { Cell::new(0) }; TLS_MAXIMO] };
    static FLS: [Cell<usize>; FLS_MAXIMO] = const { [const { Cell::new(0) }; FLS_MAXIMO] };
}
static TLS_USADOS: Mutex<[bool; TLS_MAXIMO]> = Mutex::new([false; TLS_MAXIMO]);
/// Livre, ou usado com ou sem função de aviso.
static FLS_USADOS: Mutex<[Option<Option<Retorno>>; FLS_MAXIMO]> = Mutex::new([None; FLS_MAXIMO]);

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub extern "win64" fn tls_alloc() -> u32 {
    let mut usados = travar(&TLS_USADOS);
    let Some(i) = usados.iter().position(|u| !u) else {
        return falhar(ERRO_SEM_MEMORIA, SEM_INDICE);
    };
    usados[i] = true;
    TLS.with(|t| t[i].set(0));
    i as u32
}

pub extern "win64" fn tls_free(i: u32) -> i32 {
    match travar(&TLS_USADOS).get_mut(i as usize) {
        Some(u) if *u => {
            *u = false;
            VERDADEIRO
        }
        _ => falhar(ERRO_PARAMETRO_INVALIDO, FALSO),
    }
}

/// O sucesso também zera o último erro: zero é um valor possível.
pub extern "win64" fn tls_get_value(i: u32) -> usize {
    match TLS.with(|t| t.get(i as usize).map(Cell::get)) {
        Some(v) => falhar(0, v),
        None => falhar(ERRO_PARAMETRO_INVALIDO, 0),
    }
}

pub extern "win64" fn tls_set_value(i: u32, valor: usize) -> i32 {
    match TLS.with(|t| t.get(i as usize).map(|c| c.set(valor))) {
        Some(()) => VERDADEIRO,
        None => falhar(ERRO_PARAMETRO_INVALIDO, FALSO),
    }
}

pub extern "win64" fn fls_alloc(aviso: Option<Retorno>) -> u32 {
    let mut usados = travar(&FLS_USADOS);
    let Some(i) = usados.iter().position(Option::is_none) else {
        return falhar(ERRO_SEM_MEMORIA, SEM_INDICE);
    };
    usados[i] = Some(aviso);
    FLS.with(|t| t[i].set(0));
    i as u32
}

pub extern "win64" fn fls_free(i: u32) -> i32 {
    let i = i as usize;
    // A trava é solta antes do aviso, que pode chamar estas funções de novo.
    let Some(aviso) = travar(&FLS_USADOS).get_mut(i).and_then(Option::take) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    avisar(i, aviso);
    VERDADEIRO
}

fn avisar(i: usize, aviso: Option<Retorno>) {
    let valor = FLS.with(|t| t[i].replace(0));
    if let (Some(f), true) = (aviso, valor != 0) {
        f(valor);
    }
}

/// Avisos de fim do processo, para os valores que não são zero.
pub fn encerrar() {
    for i in 0..FLS_MAXIMO {
        let aviso = travar(&FLS_USADOS)[i].take();
        if let Some(aviso) = aviso {
            avisar(i, aviso);
        }
    }
}

pub extern "win64" fn fls_get_value(i: u32) -> usize {
    match FLS.with(|t| t.get(i as usize).map(Cell::get)) {
        Some(v) => falhar(0, v),
        None => falhar(ERRO_PARAMETRO_INVALIDO, 0),
    }
}

pub extern "win64" fn fls_set_value(i: u32, valor: usize) -> i32 {
    match FLS.with(|t| t.get(i as usize).map(|c| c.set(valor))) {
        Some(()) => VERDADEIRO,
        None => falhar(ERRO_PARAMETRO_INVALIDO, FALSO),
    }
}
