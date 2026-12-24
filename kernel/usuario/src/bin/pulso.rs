//! Prova do pulso ajustável (K01): quem pede acorda na hora certa, e ninguém mais muda.
#![no_std]
#![no_main]

use basculante_usuario::*;
use core::sync::atomic::{AtomicU64, Ordering::SeqCst};

const COMUM: i64 = 156_250;
const CURTO: i64 = 9765;

/// Contador do processador, para medir mais fino do que a hora do kernel.
fn contador() -> u64 {
    // SAFETY: só lê o contador, que o kernel deixa aberto aos programas.
    unsafe { core::arch::x86_64::_rdtsc() }
}

/// Passos do contador em um milissegundo, medidos pela hora do kernel.
fn ajustar() -> u64 {
    let virada = || {
        let h = agora();
        while agora() == h {}
        (agora(), contador())
    };
    let (h0, c0) = virada();
    dormir(500);
    let (h1, c1) = virada();
    (c1 - c0) / (h1 - h0)
}

/// Menor, mediana e maior espera de `ms`, em décimos de milissegundo.
fn medir(ms: u64, por_ms: u64) -> [u64; 3] {
    let mut v: [u64; 15] = core::array::from_fn(|i| {
        // Começa em pontos diferentes do pulso.
        let c = contador();
        while contador() - c < por_ms * i as u64 {}
        let c = contador();
        dormir(ms);
        (contador() - c) * 10 / por_ms
    });
    v.sort_unstable();
    // A folga de 2% é do ajuste entre os dois relógios.
    assert!(v[0] * 102 >= ms * 1000, "a espera encurtou: {v:?}");
    [v[0], v[7], v[14]]
}

fn filho(acao: u64) -> ! {
    if acao == 1 {
        // Não pediu nada: continua no pulso comum, embora o do sistema esteja curto.
        assert_eq!(pulso_atual(), CURTO);
        let m = medir(1, ajustar());
        diga!("[pulso] outro programa, espera de 1 ms: {m:?} décimos");
        assert!(m[1] >= 40, "o pedido de um programa mudou o outro");
    } else {
        // Sai sem desistir.
        assert_eq!((pedir_pulso(1), pulso_atual()), (0, CURTO));
    }
    sair(0)
}

fn rodar_filho(acao: u64) {
    let h = criar_processo("pulso", acao);
    assert!(h > 0);
    assert_eq!((esperar(&[h], true, SEM_LIMITE), codigo(h)), (0, 0));
    assert_eq!(fechar(h), 0);
}

static PARAR: AtomicU64 = AtomicU64::new(0);
static GIROS: AtomicU64 = AtomicU64::new(0);

/// Muda o pulso sem parar, o que não pode atrasar o fim da vez desta thread.
extern "C" fn mexer(_: u64) -> ! {
    while PARAR.load(SeqCst) == 0 {
        assert_eq!((pedir_pulso(1), desistir_do_pulso(1)), (0, 0));
    }
    sair_da_thread(0)
}

extern "C" fn girar(_: u64) -> ! {
    while PARAR.load(SeqCst) == 0 {
        GIROS.fetch_add(1, SeqCst);
    }
    sair_da_thread(0)
}

#[no_mangle]
extern "C" fn inicio(acao: u64) -> ! {
    if acao != 0 {
        filho(acao);
    }
    let por_ms = ajustar();
    assert_eq!(pulso_atual(), COMUM);
    let antes = medir(1, por_ms);
    diga!("[pulso] comum, espera de 1 ms: {antes:?} décimos");
    assert!(antes[1] >= 40);

    // Pedidos ruins, sem par e repetidos.
    assert!(pedir_pulso(0) < 0 && desistir_do_pulso(1) < 0 && pedir_pulso(1 << 32) < 0);
    assert_eq!((pedir_pulso(5), pulso_atual()), (0, 5 * 10_000_000 / 1024));
    assert!(desistir_do_pulso(6) < 0);
    assert_eq!((pedir_pulso(1), pedir_pulso(1), desistir_do_pulso(1), desistir_do_pulso(5)), (0, 0, 0, 0));
    assert_eq!(pulso_atual(), CURTO);

    for ms in [1, 5, 20] {
        let m = medir(ms, por_ms);
        diga!("[pulso] curto, espera de {ms} ms: {m:?} décimos");
        assert!(m[1] <= ms * 10 + 25, "a espera passou do pulso curto");
    }
    // A hora anda igual com o pulso curto.
    let outro = ajustar();
    assert!(outro.abs_diff(por_ms) * 50 <= por_ms, "a hora mudou de passo: {por_ms} e {outro}");
    rodar_filho(1);

    assert_eq!((desistir_do_pulso(1), pulso_atual()), (0, COMUM));
    assert!(desistir_do_pulso(1) < 0);
    let depois = medir(1, por_ms);
    diga!("[pulso] comum de novo: {depois:?} décimos");
    assert!(depois[1] >= 40, "o pulso não voltou");
    rodar_filho(2);
    assert_eq!(pulso_atual(), COMUM, "o pedido sobreviveu ao programa");

    let t = [mexer as extern "C" fn(u64) -> !, girar].map(|f| {
        let t = criar_suspensa(f, 0, 0);
        assert!(mudar_propriedade(t, 3, 2) > 0);
        assert_eq!(retomar(t), 1);
        t
    });
    dormir(1000);
    let giros = GIROS.load(SeqCst);
    PARAR.store(1, SeqCst);
    assert_eq!(esperar(&t, true, 20_000), 0);
    diga!("[pulso] {giros} giros ao lado de quem muda o pulso sem parar");
    assert!(giros > 0, "quem muda o pulso ficou com o processador");
    diga!("[pulso] tudo certo");
    sair(0)
}
