//! Exemplos medidos no Windows 11 26300 por `testes/programas/texto.c` e `ferramentas/nls.py`.

use basculante_formatos::nls::{compor, letras, normalizar, paginas, Troca};

fn largo(texto: &str) -> Vec<u16> {
    texto.encode_utf16().collect()
}

#[test]
fn paginas_de_um_e_dois_bytes() {
    let t = paginas();
    let latina = t.pagina(1252).unwrap();
    assert_eq!((latina.maior, latina.letra(0x80)), (1, 0x20ac));
    assert_eq!(latina.volta(0x100), None);
    assert_eq!(latina.parecida(0x100), Some(u16::from(b'A')));
    let japonesa = t.pagina(932).unwrap();
    assert!(japonesa.guia(0x81) && !japonesa.guia(0xc1));
    assert_eq!(japonesa.dupla(0x82, 0xa0), 0x3042);
    // A letra padrão também existe de verdade, em outra sequência.
    assert_eq!(japonesa.volta(0x30fb), Some(0x8145));
    assert!(japonesa.invalida(0x30fb, &[0x81, 0x01]));
    assert!(!japonesa.invalida(0x30fb, &[0x81, 0x45]));
    assert!(t.pagina(12345).is_none() && t.pagina(0x1_0000 + 1252).is_none());
}

#[test]
fn todas_as_paginas_voltam_ao_mesmo_lugar() {
    for numero in 0..=0xffff {
        let Some(p) = paginas().pagina(numero) else {
            continue;
        };
        for b in (0..=255).filter(|b| !p.guia(*b)) {
            // Duas sequências podem dar a mesma letra, mas a volta, se existir, dá essa letra.
            let Some(v) = p.volta(p.letra(b)).map(u16::to_be_bytes) else {
                continue;
            };
            let letra = match v {
                [0, b] => p.letra(b),
                [g, b] => p.dupla(g, b),
            };
            if p.volta(letra) != Some(u16::from(p.padrao[0])) {
                assert_eq!(letra, p.letra(b), "{numero} {b:02x}");
            }
        }
    }
}

#[test]
fn trocas() {
    let l = letras();
    assert_eq!(l.trocar(Troca::Maiuscula, 0xe1), 0xc1);
    assert_eq!(l.trocar(Troca::PrimeiraMaiuscula, 0x1c6), 0x1c5);
    assert_eq!(l.trocar_alta(Troca::Maiuscula, 0x10428), 0x10400);
    assert_eq!(compor(0xff8a, 0xff9f), Some(0x30d1));
    assert_eq!(compor(0x3d, 0x338), Some(0x2260));
    assert_eq!(compor(0x61, 0x62), None);
    assert_eq!(l.tipo(0, u16::from(b'A')), 0x381);
    assert!(l.sinal(0x301) && !l.sinal(0xc1));
}

#[test]
fn normalizacao() {
    let nfc = |t: &str| normalizar(&largo(t), false, true).unwrap();
    let nfd = |t: &str| normalizar(&largo(t), false, false).unwrap();
    assert_eq!(nfc("a\u{302}\u{323}"), largo("\u{1ead}"));
    assert_eq!(nfd("a\u{302}\u{323}"), largo("a\u{323}\u{302}"));
    // O sinal do meio não se junta, mas não impede o seguinte.
    assert_eq!(nfc("a\u{334}\u{301}"), largo("\u{e1}\u{334}"));
    assert_eq!(nfd("각"), largo("\u{1100}\u{1161}\u{11a8}"));
    assert_eq!(nfc("\u{1100}\u{1161}\u{11a8}"), largo("각"));
    assert_eq!(normalizar(&largo("①"), true, true), Ok(largo("1")));
    let quebrado = [0x61, 0x301, 0xd800, 0x62];
    assert_eq!(normalizar(&quebrado, false, true), Err(vec![0xe1]));
    assert_eq!(normalizar(&[0xffff], false, true), Err(vec![]));
}
