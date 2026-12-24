//! Comandos e descrições dos discos NVMe e SATA (spec D03).

use basculante_comum::discos::*;

#[test]
fn limites() {
    let l = |setor, onde, bytes| Pedido::Ler { setor, onde, bytes }.cabe(100);
    assert!(l(0, 0x1000, 512) && l(99, 4, 512) && l(0, 0, 51200));
    assert!(!l(100, 0, 512) && !l(99, 0, 1024) && !l(u64::MAX, 0, 512));
    assert!(!l(0, 2, 512) && !l(0, 0, 0) && !l(0, 0, 100));
    assert!(Pedido::Guardar.cabe(0));
}

#[test]
fn paginas_do_nvme() {
    let feito = |onde, bytes| {
        let mut l = Vec::new();
        let c = nvme::pedir(7, 1, Pedido::Ler { setor: 5 << 32 | 9, onde, bytes }, 0x9000, |i, e| {
            assert_eq!(i, l.len());
            l.push(e);
        });
        assert_eq!((c[0], c[1], c[6], c[7]), (0x7_0002, 1, onde as u32, (onde >> 32) as u32));
        assert_eq!((c[10], c[11], c[12]), (9, 5, bytes / 512 - 1));
        (c[8], l)
    };
    assert_eq!(feito(0x1_0000_1000, 4096), (0, vec![]));
    assert_eq!(feito(0x1200, 0xe00), (0, vec![]));
    assert_eq!(feito(0x1200, 4096), (0x2000, vec![]));
    assert_eq!(feito(0x1000, 8192), (0x2000, vec![]));
    assert_eq!(feito(0x1200, 8192), (0x9000, vec![0x2000, 0x3000]));
    assert_eq!(feito(0x10000, 65536).1.len(), 15);
    // O maior pedido possível cabe na lista mesmo sem começar em uma página.
    assert_eq!(feito(0x1200, nvme::NA_LISTA as u32 * 4096).1.len(), nvme::NA_LISTA);
}

#[test]
fn descricoes() {
    let mut b = [0u8; 4096];
    assert_eq!(nvme::controlador(&b).maior, 2 << 20);
    (b[77], b[525]) = (5, 1);
    assert_eq!(nvme::controlador(&b), nvme::Controlador { maior: 128 << 10, adia: true });
    b[77] = 255;
    assert_eq!(nvme::controlador(&b).maior, 2 << 20);
    let mut b = [0u8; 4096];
    assert_eq!(nvme::espaco(&b), None);
    (b[1], b[26], b[134]) = (8, 1, 9);
    assert_eq!(nvme::espaco(&b), Some(2048));
    b[132] = 8;
    assert_eq!(nvme::espaco(&b), None, "com dados extras");
    (b[132], b[134]) = (0, 12);
    assert_eq!(nvme::espaco(&b), None, "setor de 4096");

    let mut b = [0u8; 512];
    assert_eq!(sata::descricao(&b), None);
    (b[167], b[170], b[201]) = (0x44, 0x20, 8);
    assert_eq!(sata::descricao(&b), Some(sata::Descricao { setores: 2048, adia: true }));
    b[213] = 0x50;
    assert_eq!(sata::descricao(&b), None, "setor maior");
}

#[test]
fn comandos_sata() {
    let c = sata::pedir(Pedido::Gravar { setor: 0x0605_0403_0201, onde: 0, bytes: 65536 });
    assert_eq!(c, [0x35_8027, 0x4003_0201, 0x0006_0504, 128, 0]);
    assert_eq!(sata::identificar()[0], 0xec_8027);
    assert_eq!(sata::pedir(Pedido::Guardar)[0], 0xea_8027);
}
