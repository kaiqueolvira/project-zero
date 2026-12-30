//! Desligar, reiniciar, suspender e o botão de energia (spec K11). Uma tecla diz o que provar.
#![no_std]
#![no_main]

use basculante_usuario::*;
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

const DESLIGAR: u64 = 1 << 19;

static CONTA: AtomicU64 = AtomicU64::new(0);

fn energia(o_que: u64) -> i64 {
    chamar(95, o_que, 0, 0, 0)
}

/// Fica só no cache: quem desliga precisa levar ao disco.
fn gravar(nome: &str) {
    let h = abrir_arquivo(nome, LEITURA | ESCRITA, COMPARTILHA_TUDO, CRIAR_NOVO, 0);
    assert!(h >= 0);
    assert_eq!(gravar_arquivo(h & 0xffff_ffff, &[0x5a; 100_000], 0), 100_000);
}

/// Um roda sem parar e o outro a cada 10 ms.
extern "C" fn contar(espera: u64) -> ! {
    loop {
        CONTA.fetch_add(1, Relaxed);
        if espera > 0 {
            dormir(espera);
        }
    }
}

fn suspender_e_voltar() {
    assert!(criar_thread(contar, 0) >= 0);
    assert!(criar_thread(contar, 10) >= 0);
    dormir(100);
    for i in 0..3 {
        diga!("[botao] vai suspender {i}");
        let (h, c) = (agora(), CONTA.load(Relaxed));
        assert_eq!(energia(2), 0);
        // Acaba durante a suspensão, então volta logo depois dela.
        dormir(500);
        let passou = agora() - h;
        assert!(CONTA.load(Relaxed) > c);
        diga!("[botao] voltou {i} depois de {passou} ms");
        // A tecla que acordou não chega aqui.
        assert_eq!(ler_letra(300), None);
    }
    diga!("[botao] suspensão certa");
    sair(0)
}

#[no_mangle]
extern "C" fn inicio(_: u64) -> ! {
    let minha = abrir_ficha(-1, 0x28);
    assert!(minha >= 0);
    assert!(ajustar_ficha(minha, 1, DESLIGAR) >= 0);
    assert_eq!((energia(0), chamar(96, 0, 0, 0, 0)), (-18, -18), "sem o privilégio");
    assert!(ajustar_ficha(minha, 0, DESLIGAR) >= 0);
    assert!(energia(3) < 0);
    diga!("[botao] escolha");
    match ler_letra(60_000) {
        Some('d') => {
            gravar("C:\\d.bin");
            assert_eq!(energia(0), 0);
        }
        Some('r') => {
            gravar("C:\\r.bin");
            assert_eq!(energia(1), 0);
        }
        Some('s') => suspender_e_voltar(),
        // O botão sem ninguém para cuidar dele.
        Some('b') => {
            gravar("C:\\b.bin");
            diga!("[botao] aperte");
        }
        // O programa decide duas vezes; depois larga, e o botão volta a desligar.
        Some('p') => {
            let e = chamar(96, 0, 0, 0, 0);
            assert!(e > 0);
            for i in 0..2 {
                diga!("[botao] aperte {i}");
                assert_eq!(esperar_um(e, 30_000), 0);
            }
            fechar(e);
            diga!("[botao] aperte para desligar");
        }
        outra => panic!("tecla {outra:?}"),
    }
    dormir(60_000);
    sair(1)
}
