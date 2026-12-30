//! Prova da K2: inicia dois processos iguais, espera os dois e confere o mouse.
#![no_std]
#![no_main]

use basculante_usuario::*;

#[no_mangle]
extern "C" fn inicio(_: u64) -> ! {
    let h = b"AB".map(|l| criar_processo("alterna", l.into()));
    assert!(h.iter().all(|h| *h > 0), "não criou os processos: {h:?}");
    assert_eq!(esperar(&h, true, SEM_LIMITE), 0);
    let c = h.map(codigo);
    diga!("[duplas] códigos {c:?}");
    assert_eq!(c, [0; 2]);
    diga!("[duplas] mexa o mouse");
    let fim = agora() + 60_000;
    loop {
        let (x, y, b, r) = ponteiro();
        if b != 0 {
            diga!("[duplas] ponteiro em {x}, {y}, botões {b}, roda {r}");
            sair(0);
        }
        if agora() > fim {
            sair(1);
        }
        dormir(20);
    }
}
