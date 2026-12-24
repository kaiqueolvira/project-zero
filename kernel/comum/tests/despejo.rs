//! Relatório de falha e anel de acontecimentos (spec K12).

use basculante_comum::despejo::{self, *};
use basculante_comum::rastro::{self, Evento, Rastro};

fn falha<'a>(pilha: &'a [u8], texto: [&'a [u8]; 2]) -> Falha<'a> {
    let r = Registradores { gerais: core::array::from_fn(|i| i as u64 + 1), rip: 0x1234, indicadores: 2, cs: 8, ss: 16 };
    Falha {
        codigo: 0xc000_0005, acesso: Some((1, 0x99)), registradores: r, thread: 7, processadores: 4,
        hora: 1000, modulo: ("núcleo", 0x1000, 0x5000), pilha: (0x8000, pilha), texto,
    }
}

fn n32(b: &[u8], i: usize) -> usize {
    u32::from_le_bytes(b[i..i + 4].try_into().unwrap()) as usize
}

fn parte(b: &[u8], tipo: u32) -> &[u8] {
    let n = n32(b, 8);
    let i = (0..n).map(|i| 32 + i * 12).find(|i| n32(b, *i) == tipo as usize).unwrap();
    &b[n32(b, i + 8)..][..n32(b, i + 4)]
}

#[test]
fn relatorio() {
    let mut b = vec![0xaa; 8192];
    // O texto começa no meio de uma letra, como no anel.
    let f = falha(&[1, 2, 3, 4], [&"é".as_bytes()[1..], "ação".as_bytes()]);
    let n = escrever(&mut b, &f, |b| {
        b[..32].fill(3);
        32
    }).unwrap();
    let b = &b[..n];
    assert_eq!(&b[..4], b"MDMP");
    let t = parte(b, 3);
    assert_eq!((t.len(), n32(t, 4), n32(t, 28)), (52, 7, 0x8000));
    assert_eq!(&b[n32(t, 40)..][..n32(t, 36)], &[1, 2, 3, 4]);
    let e = parte(b, 6);
    assert_eq!((e.len(), n32(e, 8), n32(e, 24), n32(e, 32), n32(e, 40), n32(e, 48)), (168, 0xc000_0005, 0x1234, 2, 1, 0x99));
    let c = &b[n32(e, 164)..][..n32(e, 160)];
    assert_eq!((c.len(), n32(c, 0x78), n32(c, 0x98), n32(c, 0xf0), n32(c, 0xf8)), (1232, 1, 5, 16, 0x1234));
    assert_eq!((parte(b, 4).len(), parte(b, 5).len(), parte(b, 7).len()), (112, 20, 56));
    let letras: Vec<u16> = parte(b, 11).as_chunks::<2>().0.iter().map(|l| u16::from_le_bytes(*l)).collect();
    assert_eq!(String::from_utf16(&letras).unwrap(), "ação\0");
    assert_eq!(parte(b, EVENTOS), &[3; 32]);
    // Em memória pequena demais, nada em vez de um pedaço, e sem parar o kernel.
    let mut pouco = vec![0; n];
    for tamanho in 0..n - 32 {
        assert_eq!(escrever(&mut pouco[..tamanho], &f, |_| 0), None, "{tamanho}");
    }
}

#[test]
fn cabeca_confere() {
    let b = [5; 100];
    let c = cabeca(&b);
    assert_eq!(ler_cabeca(&c, 100), Some((100, despejo::soma(&b))));
    assert_eq!(ler_cabeca(&c, 99), None);
    assert_eq!(ler_cabeca(&[0; 32], 99), None);
}

#[test]
fn anel() {
    let mut r = Rastro::<4>::novo();
    let e = |a| Evento { a, tipo: rastro::NOTA, ..Default::default() };
    assert_eq!(r.desde(0).1.len(), 0);
    (0..3).for_each(|a| r.anotar(e(a)));
    let ver = |r: &Rastro<4>, n| {
        let (de, i) = r.desde(n);
        (de, i.map(|e| e.a).collect::<Vec<_>>())
    };
    assert_eq!(ver(&r, 1), (1, vec![1, 2]));
    (3..10).for_each(|a| r.anotar(e(a)));
    assert_eq!(ver(&r, 0), (6, vec![6, 7, 8, 9]));
    assert_eq!(ver(&r, 9), (9, vec![9]));
    assert_eq!(ver(&r, 99), (10, vec![]));
    assert!(r.quer(rastro::NOTA) && !r.quer(rastro::CHAMADA));
    assert_eq!(e(3).bytes()[16], 3);
}
