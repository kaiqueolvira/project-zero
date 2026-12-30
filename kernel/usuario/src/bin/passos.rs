//! Muda o registro sem parar, para a energia ser cortada no meio (spec K08).
//!
//! Cada passo é uma transação que mexe em chaves e valores. Depois de cada pedido de guardar, o
//! passo tem de estar inteiro no disco; os que vieram depois podem sumir, mas nunca pela metade.
#![no_std]
#![no_main]

use basculante_usuario::*;

const GUARDADOS: u32 = 16;

fn nome(passo: u32, b: &mut [u8; 12]) -> &str {
    b[..2].copy_from_slice(b"P ");
    (0..8).for_each(|i| b[2 + i] = b'0' + (passo / 10u32.pow(7 - i as u32) % 10) as u8);
    core::str::from_utf8(&b[..10]).expect("nome")
}

fn tamanho(passo: u32) -> usize {
    (passo * 7919 % 6000) as usize + 1
}

fn conteudo(passo: u32, b: &mut [u8]) {
    b.iter_mut().enumerate().for_each(|(i, b)| *b = (passo as usize * 31 + i * 7) as u8);
}

fn numero(h: i64, nome: &str) -> u32 {
    let mut b = [0; 20];
    if ler_valor(h, nome, &mut b) != 0 {
        return 0;
    }
    u32::from_le_bytes([b[16], b[17], b[18], b[19]])
}

fn conferir(r: i64) -> u32 {
    let feito = numero(r, "Passo");
    assert_eq!(feito, numero(r, "Também"), "transação pela metade");
    let mut c = [0; 8];
    assert_eq!(resumo_da_chave(r, &mut c), 0);
    assert_eq!(c[0], feito.min(GUARDADOS), "chaves no passo {feito}");
    let (mut b, mut certo, mut n) = ([0u8; 6100], [0u8; 6001], [0; 12]);
    for p in (feito + 1).saturating_sub(GUARDADOS).max(1)..=feito {
        let h = abrir_chave(r, nome(p, &mut n), LER_CHAVE);
        assert!(h > 0, "sumiu o passo {p}, e o estado é {feito}");
        assert_eq!(ler_valor(h, "Dados", &mut b), 0);
        let t = tamanho(p);
        conteudo(p, &mut certo[..t]);
        assert!(b[4..8] == (t as u32).to_le_bytes() && b[16..16 + t] == certo[..t], "o passo {p} mudou");
        fechar(h);
    }
    assert!(abrir_chave(r, "Some", LER_CHAVE) < 0, "uma chave volátil sobreviveu");
    feito
}

#[no_mangle]
extern "C" fn inicio(_: u64) -> ! {
    let r = criar_chave(0, "Passos");
    assert!(r > 0, "abrir: {r}");
    let feito = conferir(r);
    diga!("[passos] continua do passo {feito}");
    assert!(chave_com(r, 0, "Some", TODA_CHAVE, CRIAR | VOLATIL, core::ptr::null()) > 0);
    assert_eq!(excluir_chave(r, "Some", 0), 0);
    let (mut b, mut n) = ([0u8; 6001], [0; 12]);
    for p in feito + 1.. {
        let t = transacao();
        let h = chave_com(r, t, "", TODA_CHAVE, 0, core::ptr::null()) & 0xffff_ffff;
        assert_eq!(por_valor(h, "Passo", 4, &p.to_le_bytes()), 0);
        // Nasce com outro nome e é renomeada na mesma transação.
        let f = criar_chave(h, "nova");
        conteudo(p, &mut b[..tamanho(p)]);
        assert_eq!(por_valor(f, "Dados", 3, &b[..tamanho(p)]), 0);
        assert_eq!(renomear_chave(h, "nova", nome(p, &mut n)), 0);
        if p > GUARDADOS {
            assert_eq!(excluir_chave(h, nome(p - GUARDADOS, &mut n), 1), 0);
        }
        assert_eq!(por_valor(h, "Também", 4, &p.to_le_bytes()), 0);
        assert_eq!(terminar_transacao(t, true), 0);
        [f, h, t].iter().for_each(|h| assert_eq!(fechar(*h), 0));
        // Um em cada três só vai ao disco sozinho ou com o seguinte.
        if p % 3 != 0 {
            assert_eq!(guardar_registro(r), 0);
            diga!("[passos] passo {p}");
        }
        if ler_letra(0) == Some('q') {
            diga!("[passos] parou no passo {p}");
            sair(0);
        }
    }
    sair(1)
}
