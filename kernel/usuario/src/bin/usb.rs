//! Teclado, mouse e disco USB, ligados e retirados com tudo rodando (specs D04 e K11).
#![no_std]
#![no_main]

use basculante_usuario::*;

const LETRAS: u64 = 15;
const D: i64 = 1 << 3;

fn erro(r: i64) -> u32 {
    if r >= 0 { 0 } else { erro_de_arquivo(r) }
}

fn esperar_letra(tem: bool) {
    let fim = agora() + 60_000;
    while (sistema(LETRAS) & D != 0) != tem {
        assert!(agora() < fim, "o D: não {}", if tem { "apareceu" } else { "sumiu" });
        dormir(20);
    }
}

fn abrir_d(nome: &str, disposicao: u32) -> i64 {
    let h = abrir_arquivo(nome, LEITURA | ESCRITA, COMPARTILHA_TUDO, disposicao, 0);
    assert!(h >= 0, "{nome}: erro {}", erro(h));
    h & 0xffff_ffff
}

fn memoria(n: usize) -> &'static mut [u8] {
    let e = alocar(n as u64);
    assert!(e > 0, "sem memória");
    // SAFETY: memória nova, só nossa e já zerada.
    unsafe { core::slice::from_raw_parts_mut(e as *mut u8, n) }
}

fn conferir(nome: &str, certo: &[u8]) {
    let h = abrir_d(nome, ABRIR_EXISTENTE);
    let b = memoria(certo.len() + 10);
    assert_eq!(ler_arquivo(h, b, 0), certo.len() as i64, "{nome}");
    assert!(b[..certo.len()] == *certo, "{nome} mudou");
    liberar(b.as_ptr() as u64, 0, 0x8000);
    fechar(h);
}

/// O disco falha uma leitura e uma gravação; o resto continua valendo.
fn com_erros() -> ! {
    esperar_letra(true);
    let h = abrir_d("D:\\GRANDE.BIN", ABRIR_EXISTENTE);
    let b = memoria(1 << 20);
    let falhas = (0..256u64)
        .filter(|i| {
            let p = &mut b[(i * 4096) as usize..][..4096];
            let r = ler_arquivo(h, p, i * 4096);
            if r == 4096 {
                assert!(p.as_chunks::<8>().0.iter().all(|x| u64::from_le_bytes(*x) == *i), "bloco {i} errado");
            } else {
                assert_eq!(erro(r), 1117, "bloco {i}");
            }
            r != 4096
        })
        .count();
    assert_eq!(falhas, 1);
    fechar(h);
    // A posição do dedo na mesa: um quarto da largura e metade da altura.
    diga!("[usb] aponte");
    let fim = agora() + 30_000;
    while !matches!(ponteiro(), (318..=322, 398..=402, 0, 0)) {
        assert!(agora() < fim, "ponteiro em {:?}", ponteiro());
        dormir(20);
    }
    diga!("[usb] erros e mesa certos");
    sair(0)
}

#[no_mangle]
extern "C" fn inicio(_: u64) -> ! {
    diga!("[usb] digite");
    let primeira = ler_letra(30_000);
    if primeira == Some('x') {
        com_erros();
    }
    assert_eq!(primeira, Some('a'));
    for certa in "B1b".chars() {
        assert_eq!(ler_letra(30_000), Some(certa));
    }
    // Segurar uma tecla repete, depois de meio segundo.
    diga!("[usb] segure");
    assert_eq!(ler_letra(30_000), Some('z'));
    let antes = agora();
    assert_eq!(ler_letra(5000), Some('z'));
    let espera = agora() - antes;
    (0..5).for_each(|_| assert_eq!(ler_letra(5000), Some('z')));
    assert!(espera >= 400, "repetiu cedo: {espera} ms");
    diga!("[usb] solte");
    while ler_letra(1000).is_some() {}

    diga!("[usb] mexa o mouse");
    let fim = agora() + 30_000;
    while ponteiro() != (40, 25, 1, 2) {
        assert!(agora() < fim, "ponteiro em {:?}", ponteiro());
        dormir(20);
    }

    assert_eq!(erro(abrir_arquivo("D:\\OLA.TXT", LEITURA, COMPARTILHA_TUDO, ABRIR_EXISTENTE, 0)), 3);
    diga!("[usb] ligue o disco");
    esperar_letra(true);
    conferir("D:\\OLA.TXT", b"ola do pendrive");
    let dados = memoria(300_001);
    dados.iter_mut().enumerate().for_each(|(i, d)| *d = (i as u32).wrapping_mul(77).to_le_bytes()[1]);
    let dados = &*dados;
    let h = abrir_d("d:\\Novo.bin", CRIAR_NOVO);
    assert_eq!(gravar_arquivo(h, dados, 0), dados.len() as i64);
    // Com um arquivo aberto, o disco não pode ser retirado com segurança.
    assert_eq!(erro(no_caminho(7, "D:", 0)), 32);
    fechar(h);
    conferir("D:\\NOVO.BIN", dados);
    assert!(no_caminho(2, "D:/pasta", 0) >= 0);
    assert!(mover("D:\\Novo.bin", "D:\\pasta\\outro.bin", false) >= 0);
    assert_eq!(erro(mover("D:\\pasta\\outro.bin", "C:\\outro.bin", false)), 17);
    let mut n = 0;
    assert!(listar("D:", &mut [0; 1024], |_, _, _| n += 1) >= 0);
    assert_eq!(n, 2);
    for c in ["E:\\x", "Z:\\"] {
        assert_eq!(erro(no_caminho(3, c, 0)), 3, "{c}");
    }

    // Retirado sem aviso, com um arquivo aberto.
    let h = abrir_d("D:\\OLA.TXT", ABRIR_EXISTENTE);
    diga!("[usb] retire o disco");
    esperar_letra(false);
    assert_eq!(erro(ler_arquivo(h, &mut [0; 8], 0)), 1167);
    assert_eq!(erro(gravar_arquivo(h, b"nada", 0)), 1167);
    assert_eq!(erro(no_caminho(3, "D:\\OLA.TXT", 0)), 3);
    diga!("[usb] ligue de novo");
    esperar_letra(true);
    // O arquivo aberto era do disco que saiu, mesmo que este seja igual.
    assert_eq!(erro(ler_arquivo(h, &mut [0; 8], 0)), 1167);
    fechar(h);
    conferir("D:\\pasta\\outro.bin", dados);

    // Retirado com segurança: nada mais o acha, e ele continua ligado.
    assert!(no_caminho(7, "D:\\", 0) >= 0);
    assert_eq!(sistema(LETRAS) & D, 0);
    assert_eq!(erro(no_caminho(7, "D:", 0)), 3);

    // Muitas trocas não gastam memória do kernel.
    let mut livre = 0;
    for i in 0..6 {
        diga!("[usb] troca {i}");
        esperar_letra(true);
        conferir("D:\\OLA.TXT", b"ola do pendrive");
        diga!("[usb] tire {i}");
        esperar_letra(false);
        dormir(200);
        if i == 1 {
            livre = sistema(0);
        }
    }
    let falta = livre - sistema(0);
    assert!(falta <= 2, "{falta} páginas não voltaram");
    diga!("[usb] teclado, mouse e disco certos");
    sair(0)
}
