//! Mostra cada toque até três dedos subirem.
#![no_std]
#![no_main]

use basculante_usuario::*;

#[no_mangle]
extern "C" fn inicio(_: u64) -> ! {
    diga!("[toque] toque a tela");
    let mut faltam = 3;
    while faltam > 0 {
        let Some((dedo, fase, x, y)) = ler_toque(60_000) else { sair(1) };
        let nome = ["baixou", "moveu", "subiu"][usize::from(fase)];
        diga!("[toque] dedo {dedo} {nome} em {x}, {y}");
        faltam -= u32::from(fase == 2);
    }
    sair(0)
}
