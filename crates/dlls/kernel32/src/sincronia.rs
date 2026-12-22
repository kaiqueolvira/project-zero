//! Seção crítica mínima. A espera é ativa; a versão completa fica para a parte N05.

use crate::*;
use basculante_plataforma::id_da_thread;
use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering::*};

/// Posições observadas no Windows: recursão em 12 e dono em 16.
#[repr(C)]
pub struct Secao {
    reservado: usize,
    trava: AtomicI32,
    recursao: AtomicI32,
    dono: AtomicUsize,
    semaforo: usize,
    voltas: usize,
}
const LIVRE: i32 = -1;

/// # Safety
/// `s` precisa apontar para 40 bytes graváveis.
pub unsafe extern "win64" fn initialize_critical_section(s: *mut Secao, voltas: u32) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        s.write(Secao {
            reservado: 0,
            trava: AtomicI32::new(LIVRE),
            recursao: AtomicI32::new(0),
            dono: AtomicUsize::new(0),
            semaforo: 0,
            voltas: voltas as usize & 0xff_ffff,
        });
    }
    VERDADEIRO
}

pub extern "win64" fn enter_critical_section(s: &Secao) {
    let eu = id_da_thread() as usize;
    if s.dono.load(Relaxed) != eu {
        while s
            .trava
            .compare_exchange(LIVRE, 0, Acquire, Relaxed)
            .is_err()
        {
            std::thread::yield_now();
        }
        s.dono.store(eu, Relaxed);
    }
    s.recursao.fetch_add(1, Relaxed);
}

pub extern "win64" fn leave_critical_section(s: &Secao) {
    if s.recursao.fetch_sub(1, Relaxed) == 1 {
        s.dono.store(0, Relaxed);
        s.trava.store(LIVRE, Release);
    }
}

pub extern "win64" fn delete_critical_section(_: &Secao) {}

/// # Safety
/// `lista` precisa apontar para 16 bytes graváveis.
pub unsafe extern "win64" fn initialize_slist_head(lista: *mut [u64; 2]) {
    // SAFETY: garantido por quem chama.
    unsafe { lista.write([0; 2]) };
}
