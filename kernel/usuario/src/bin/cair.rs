//! Derruba o kernel do jeito que a tecla pedir (spec K12). `n` só confere que ele voltou bem.
#![no_std]
#![no_main]

use basculante_usuario::*;

#[no_mangle]
extern "C" fn inicio(_: u64) -> ! {
    anotar(0x1234, 0x5678);
    diga!("[cair] esperando tecla");
    let c = ler_letra(u64::MAX).expect("tecla");
    if let Some(n) = c.to_digit(10) {
        derrubar(n.into());
        unreachable!("o kernel não caiu");
    }
    sair(0)
}
