//! Memória dinâmica sobre o alocador do hospedeiro, com um cabeçalho antes de cada bloco.

use crate::*;
use std::alloc::{alloc, alloc_zeroed, dealloc, Layout};

const ZERAR: u32 = 0x08;
const SO_NO_LUGAR: u32 = 0x10;
const MARCA: usize = 0x6261_7363_756c_6121;

/// Mantém o bloco do programa alinhado a 16 bytes.
#[repr(C, align(16))]
struct Cabecalho {
    tamanho: usize,
    capacidade: usize,
    marca: usize,
}
const EXTRA: usize = size_of::<Cabecalho>();

fn formato(capacidade: usize) -> Option<Layout> {
    Layout::from_size_align(capacidade.checked_add(EXTRA)?, 16).ok()
}

/// # Safety
/// `bloco` precisa ser nulo ou ter vindo de `alocar`.
unsafe fn cabecalho<'a>(bloco: *mut u8) -> Option<&'a mut Cabecalho> {
    if bloco.is_null() || !(bloco as usize).is_multiple_of(16) {
        return None;
    }
    // SAFETY: todo bloco nosso tem um cabeçalho logo antes.
    let c = unsafe { &mut *bloco.sub(EXTRA).cast::<Cabecalho>() };
    (c.marca == MARCA).then_some(c)
}

pub fn alocar(tamanho: usize, zerar: bool) -> *mut u8 {
    let Some(f) = formato(tamanho) else {
        return falhar(ERRO_SEM_MEMORIA, std::ptr::null_mut());
    };
    // SAFETY: o formato nunca tem tamanho zero, por causa do cabeçalho.
    let inicio = unsafe {
        if zerar {
            alloc_zeroed(f)
        } else {
            alloc(f)
        }
    };
    if inicio.is_null() {
        return falhar(ERRO_SEM_MEMORIA, inicio);
    }
    // SAFETY: há `EXTRA` bytes livres e alinhados no começo da região.
    unsafe {
        inicio.cast::<Cabecalho>().write(Cabecalho {
            tamanho,
            capacidade: tamanho,
            marca: MARCA,
        });
        inicio.add(EXTRA)
    }
}

/// # Safety
/// `bloco` precisa ser nulo ou ter vindo de `alocar`.
pub unsafe fn liberar(bloco: *mut u8) -> i32 {
    if bloco.is_null() {
        return VERDADEIRO;
    }
    // SAFETY: garantido por quem chama.
    let Some(c) = (unsafe { cabecalho(bloco) }) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    c.marca = 0;
    if let Some(f) = formato(c.capacidade) {
        // SAFETY: mesmo início e formato usados em `alocar`.
        unsafe { dealloc(bloco.sub(EXTRA), f) };
    }
    VERDADEIRO
}

/// Só existe um heap; o valor não significa nada para o programa.
pub extern "win64" fn get_process_heap() -> usize {
    0x10000
}

pub extern "win64" fn heap_alloc(_: usize, opcoes: u32, tamanho: usize) -> *mut u8 {
    alocar(tamanho, opcoes & ZERAR != 0)
}

/// # Safety
/// `bloco` precisa ser nulo ou ter vindo de `HeapAlloc`.
pub unsafe extern "win64" fn heap_free(_: usize, _: u32, bloco: *mut u8) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { liberar(bloco) }
}

/// # Safety
/// `bloco` precisa ter vindo de `HeapAlloc`.
pub unsafe extern "win64" fn heap_size(_: usize, _: u32, bloco: *mut u8) -> usize {
    // SAFETY: garantido por quem chama.
    match unsafe { cabecalho(bloco) } {
        Some(c) => c.tamanho,
        None => usize::MAX,
    }
}

/// # Safety
/// `bloco` precisa ser nulo ou ter vindo de `HeapAlloc`.
pub unsafe extern "win64" fn heap_realloc(
    _: usize,
    opcoes: u32,
    bloco: *mut u8,
    tamanho: usize,
) -> *mut u8 {
    // SAFETY: garantido por quem chama.
    let Some(c) = (unsafe { cabecalho(bloco) }) else {
        return falhar(0, std::ptr::null_mut());
    };
    let antigo = c.tamanho;
    let zerar = opcoes & ZERAR != 0;
    if tamanho <= c.capacidade {
        c.tamanho = tamanho;
        if zerar && tamanho > antigo {
            // SAFETY: o trecho fica dentro da capacidade do bloco.
            unsafe { bloco.add(antigo).write_bytes(0, tamanho - antigo) };
        }
        return bloco;
    }
    if opcoes & SO_NO_LUGAR != 0 {
        return falhar(ERRO_SEM_MEMORIA, std::ptr::null_mut());
    }
    let novo = alocar(tamanho, zerar);
    if !novo.is_null() {
        // SAFETY: os blocos são distintos e ambos têm pelo menos `antigo` bytes.
        unsafe {
            novo.copy_from_nonoverlapping(bloco, antigo);
            liberar(bloco);
        }
    }
    novo
}
