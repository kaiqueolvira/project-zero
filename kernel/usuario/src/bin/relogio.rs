//! Confere o relógio sem parar, em todos os processadores. Quem encerra é o teste.
#![no_std]
#![no_main]

use basculante_usuario::*;
use core::sync::atomic::{AtomicU64, Ordering::SeqCst};

/// Maior hora já vista por qualquer processador.
static VISTA: AtomicU64 = AtomicU64::new(0);
static ATRASO: AtomicU64 = AtomicU64::new(0);
static SONOS: [AtomicU64; 16] = [const { AtomicU64::new(0) }; 16];

fn hora() -> u64 {
    let antes = VISTA.load(SeqCst);
    let h = agora();
    assert!(h >= antes, "o relógio voltou de {antes} para {h}");
    VISTA.fetch_max(h, SeqCst);
    h
}

extern "C" fn conferir(cpu: u64) -> ! {
    assert!(mudar_propriedade(ESTA_THREAD, 3, 1 << cpu) > 0);
    ceder();
    for i in 0u64.. {
        assert_eq!(sistema(6), cpu as i64);
        let ms = 20 + (i * 37 + cpu * 11) % 180;
        let antes = hora();
        dormir(ms);
        let durou = hora() - antes;
        assert!(durou >= ms, "dormiu {durou} ms em vez de {ms}");
        ATRASO.fetch_max(durou - ms, SeqCst);
        SONOS[cpu as usize].fetch_add(1, SeqCst);
    }
    unreachable!()
}

#[no_mangle]
extern "C" fn inicio(_: u64) -> ! {
    let n = sistema(5) as usize;
    (0..n).for_each(|i| assert!(criar_thread(conferir, i as u64) > 0));
    let mut proxima = hora() + 5000;
    loop {
        dormir(proxima.saturating_sub(hora()));
        let menor = SONOS[..n].iter().map(|s| s.swap(0, SeqCst)).min().unwrap_or(0);
        assert!(menor > 0, "um processador parou");
        let atraso = ATRASO.swap(0, SeqCst);
        diga!("[relogio] {} ms, {n} processadores, maior atraso {atraso} ms, sonos {menor}", hora());
        proxima += 5000;
    }
}
