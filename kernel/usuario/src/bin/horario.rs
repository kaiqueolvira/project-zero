//! Temporizadores (spec K04), do lado do programa.
#![no_std]
#![no_main]

use basculante_usuario::*;
use core::sync::atomic::{AtomicU64, Ordering::SeqCst};

/// Um milissegundo, em unidades de 100 ns.
const MS: i64 = 10_000;
/// Atraso aceito além de um pulso, para computador ocupado.
const FOLGA: u64 = 400;

static ACORDADAS: AtomicU64 = AtomicU64::new(0);

/// A hora avança em pulsos de 15,625 ms, arredondada para baixo.
fn durou(desde: u64, ms: u64) {
    let d = agora() - desde;
    assert!(d + 1 >= ms && d < ms + FOLGA, "durou {d} ms em vez de {ms}");
}

extern "C" fn acordar(h: u64) -> ! {
    assert_eq!(esperar_um(h as i64, 10_000), 0);
    ACORDADAS.fetch_add(1, SeqCst);
    sair_da_thread(0)
}

#[no_mangle]
extern "C" fn inicio(papel: u64) -> ! {
    if papel == 1 {
        // Outro processo: abre pelo nome e arma para quem o criou.
        let h = abrir_temporizador("despertador", 0x10_0002);
        assert!(h > 0, "abrir: {h}");
        assert_eq!(armar(h, -50 * MS, 0), 0);
        // O handle fecha com o processo; o temporizador continua armado.
        sair(0)
    }

    // Um sinal, para uma espera só.
    let auto = criar_temporizador("", false);
    assert_eq!(esperar_um(auto, 0), TEMPO_ESGOTADO);
    let antes = agora();
    assert_eq!(armar(auto, -200 * MS, 0), 0);
    assert_eq!(esperar_um(auto, 50), TEMPO_ESGOTADO);
    assert_eq!(esperar_um(auto, 10_000), 0);
    durou(antes, 200);
    assert_eq!(esperar_um(auto, 100), TEMPO_ESGOTADO);

    // Por período: o décimo sinal não acumula atraso.
    let antes = agora();
    assert_eq!(armar(auto, -70 * MS, 70), 0);
    (0..10).for_each(|_| assert_eq!(esperar_um(auto, 10_000), 0));
    durou(antes, 700);
    assert_eq!(cancelar_temporizador(auto), 0);
    _ = esperar_um(auto, 0);
    assert_eq!(esperar_um(auto, 200), TEMPO_ESGOTADO);
    diga!("[horario] um sinal e dez por período, na hora");

    // Manual: acorda todas. Hora do relógio, à frente e no passado.
    let manual = criar_temporizador("", true);
    let threads = [0; 4].map(|_: i32| criar_thread(acordar, manual as u64));
    dormir(50);
    let (antes, relogio) = (agora(), hora());
    // Entre 2020 e 2100.
    assert!((132_223_104_000_000_000..157_469_184_000_000_000).contains(&relogio), "hora {relogio}");
    assert_eq!(armar(manual, relogio + 150 * MS, 0), 0);
    assert_eq!(ACORDADAS.load(SeqCst), 0);
    assert_eq!(esperar(&threads, true, 10_000), 0);
    durou(antes, 150);
    assert_eq!(ACORDADAS.load(SeqCst), 4);
    assert_eq!(armar(manual, i64::MAX, 0), 0);
    assert_eq!(esperar_um(manual, 50), TEMPO_ESGOTADO);
    assert_eq!(armar(manual, i64::MIN, 0), 0);
    assert_eq!(esperar_um(manual, 50), TEMPO_ESGOTADO);
    assert_eq!(armar(manual, 1, 0), 0);
    assert_eq!(esperar_um(manual, 0), 0);
    diga!("[horario] quatro threads acordadas por hora marcada");

    // Entre processos, pelo nome.
    let nomeado = criar_temporizador("despertador", false);
    let p = criar_processo("horario", 1);
    assert_eq!(esperar_um(p, 10_000), 0);
    assert_eq!(codigo(p), 0);
    assert_eq!(esperar_um(nomeado, 10_000), 0);
    diga!("[horario] armado por outro processo, que já terminou");

    // Pedidos ruins.
    let evento = criar_evento("", false, false);
    assert_eq!(armar(auto, -1, 1 << 31), -3);
    assert_eq!(armar(0x4000, -1, u32::MAX), -3);
    assert_eq!(armar(0x4000, -1, 0), -1);
    assert_eq!(armar(evento, -1, 0), -2);
    assert_eq!(cancelar_temporizador(evento), -2);
    let fraco = duplicar(auto, Some(0x10_0000));
    assert_eq!(armar(fraco, -1, 0), -13);
    assert_eq!(cancelar_temporizador(fraco), -13);
    assert_eq!(abrir_temporizador("nenhum", 2), -8);
    assert_eq!(chamar(121, auto as u64, -MS as u64, 1 << 32, 0), -3);
    assert!(chamar(120, 0xffff_8000_0000_0000, 4, 0, 0) < 0);

    // Muitos, armados e largados, não custam memória ao kernel.
    let gastar = || (0..5000).for_each(|i| {
        let h = criar_temporizador("", i % 2 == 0);
        assert!(h > 0 && armar(h, -(i % 40) * MS, (i % 3) as u32) == 0);
        assert_eq!(fechar(h), 0);
    });
    gastar();
    let livres = sistema(0);
    gastar();
    assert!(sistema(0) >= livres - 4, "{livres} páginas livres viraram {}", sistema(0));
    diga!("[horario] pedidos ruins recusados e nada perdido");
    sair(0)
}
