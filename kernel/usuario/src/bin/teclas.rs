//! Teclado brasileiro (spec D08), do lado do programa.
#![no_std]
#![no_main]

use basculante_usuario::*;

#[no_mangle]
extern "C" fn inicio(_: u64) -> ! {
    assert_eq!(mudar_teclado(2), -3);
    assert_eq!(mudar_teclado(1), 0);
    assert_eq!(mudar_teclado(1), 1);
    diga!("[teclas] digite");
    let mut texto = [' '; 64];
    let mut n = 0;
    loop {
        let (acento, letra) = ler_com_acento(60_000).expect("tecla");
        if letra == '\n' {
            break;
        }
        for c in acento.into_iter().chain([letra]) {
            texto[n] = c;
            n += 1;
        }
    }
    let mut b = [0u8; 256];
    let mut fim = 0;
    for c in &texto[..n] {
        fim += c.encode_utf8(&mut b[fim..]).len();
    }
    diga!("[teclas] leu <{}>", core::str::from_utf8(&b[..fim]).expect("texto"));
    // De volta à americana, a mesma tecla dá outra letra.
    assert_eq!(mudar_teclado(0), 1);
    diga!("[teclas] agora a americana");
    assert_eq!(ler_letra(60_000), Some(';'));
    // A trava numérica muda o que o teclado numérico dá.
    diga!("[teclas] agora as travas");
    let mut antes = 0;
    loop {
        let t = travas();
        if t != antes {
            diga!("[teclas] travas {t}");
            antes = t;
        }
        match ler_letra(100) {
            Some('\n') => break,
            Some(c) => diga!("[teclas] leu {c}"),
            None => {}
        }
    }
    sair(0)
}
