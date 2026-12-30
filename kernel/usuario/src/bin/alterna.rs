//! Roda em dois processos ao mesmo tempo. Sem ceder a vez, cada um confere que a memória e os
//! registradores são só dele; depois, os dois leem o teclado.
#![no_std]
#![no_main]

use basculante_usuario::*;
use core::arch::asm;
use core::sync::atomic::{AtomicU64, Ordering::SeqCst};

/// Mesmo endereço nos dois processos, com valores diferentes.
static VALOR: AtomicU64 = AtomicU64::new(0);

/// Gira guardando um valor em um registrador de SSE, para as trocas acontecerem no meio.
fn girar(valor: u64) -> u64 {
    let r: u64;
    // SAFETY: só usa registradores; este programa é compilado sem SSE, então XMM7 está livre.
    unsafe {
        asm!(
            "movq xmm7, {v}",
            "2:",
            "dec {n}",
            "jnz 2b",
            "movq {r}, xmm7",
            v = in(reg) valor,
            n = inout(reg) 300_000u64 => _,
            r = out(reg) r,
            options(nomem, nostack)
        )
    }
    r
}

#[no_mangle]
extern "C" fn inicio(letra: u64) -> ! {
    let eu = char::from(letra as u8);
    VALOR.store(letra, SeqCst);
    diga!("[{eu}] variável em {:p}", &VALOR);
    for volta in 1..=12 {
        let fim = agora() + 30;
        while agora() < fim {
            if girar(letra * 0x0101_0101) != letra * 0x0101_0101 || VALOR.load(SeqCst) != letra {
                diga!("[{eu}] ERRO: o outro processo mexeu aqui");
                sair(1);
            }
        }
        diga!("[{eu}] volta {volta}");
    }
    for _ in 0..3 {
        diga!("[{eu}] esperando tecla");
        match ler_letra(60_000) {
            Some(c) => diga!("[{eu}] leu {c}"),
            None => sair(2),
        }
        // Dá tempo ao outro de entrar na fila do teclado.
        dormir(20);
    }
    sair(0)
}
