//! Trava única do kernel (spec K02): só um processador por vez roda código do kernel.
//!
//! É pega ao entrar no kernel e solta ao voltar para o programa ou dormir. Atravessa a troca de
//! thread: quem entra continua com ela.

use crate::{interrupcoes, processos};
use core::hint::spin_loop;
use core::sync::atomic::{AtomicUsize, Ordering::*};

const NINGUEM: usize = usize::MAX;
static DONO: AtomicUsize = AtomicUsize::new(NINGUEM);

/// Precisa de interrupções desligadas.
pub fn pegar() {
    let eu = interrupcoes::indice();
    assert!(DONO.load(Relaxed) != eu, "trava pega duas vezes");
    while DONO.compare_exchange_weak(NINGUEM, eu, Acquire, Relaxed).is_err() {
        // Quem está com a trava pode estar esperando esta resposta.
        processos::atender_limpeza();
        spin_loop();
    }
}

pub fn soltar() {
    assert!(minha(), "soltou a trava de outro");
    DONO.store(NINGUEM, Release);
}

pub fn minha() -> bool {
    DONO.load(Relaxed) == interrupcoes::indice()
}

/// Só para o kernel que já falhou conseguir avisar.
pub fn tomar() {
    DONO.store(interrupcoes::indice(), Relaxed);
}
