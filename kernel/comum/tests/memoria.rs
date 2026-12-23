//! Memória dos programas e códigos de falha. O grosso é conferido pelo comparador com o Windows;
//! aqui fica o que só o kernel usa e o que roda em qualquer sistema.
#![cfg(feature = "kernel")]

use basculante_comum::falhas::*;
use basculante_comum::regioes::*;

const BASE: u64 = 0x1_0000;

#[test]
fn contas_de_memoria() {
    let mut m = Regioes::nova(BASE, BASE + 0x100_0000);
    assert_eq!(m.novas(None, 0x2001, EFETIVAR), 3);
    assert_eq!(m.novas(None, 0x2001, RESERVAR), 0);
    let (a, _) = m.alocar(None, 0x1_0000, RESERVAR, ESCRITA).unwrap();
    assert_eq!(a, BASE);
    m.alocar(Some(a + 0x1000), 0x2000, EFETIVAR, ESCRITA).unwrap();
    assert_eq!(m.novas(Some(a), 0x4000, EFETIVAR), 2);
    assert_eq!(m.cobradas(a, a + 0x1_0000), 2);
    assert_eq!(m.novas(Some(0), 1, EFETIVAR), 0);
}

#[test]
fn paginas_de_secao() {
    let mut m = Regioes::nova(BASE, BASE + 0x100_0000);
    let a = m.mapear(None, Visao { secao: 7, de: 0 }, 0x2_0000, COPIA).unwrap();
    let b = m.mapear(None, Visao { secao: 7, de: 0x1_0000 }, 0x1_0000, ESCRITA).unwrap();
    assert_eq!(m.onde(7, 0x1_1000), [a + 0x1_1000, b + 0x1000]);
    assert_eq!(m.onde(7, 0x1000), [a + 0x1000]);
    assert!(m.onde(8, 0).is_empty() && m.onde(7, 0x2_0000).is_empty());
    assert_eq!(m.tocar(a + 0x1_1008, Acesso::Gravar, |_| false), Toque::Copia);
    assert_eq!(m.onde(7, 0x1_1000), [b + 0x1000]);
    assert_eq!(m.compartilhada(a + 0x1_1000), None);
    assert_eq!(m.compartilhada(b + 0x1fff), Some(Visao { secao: 7, de: 0x1_1000 }));
    assert_eq!((m.cobradas(a, a + 0x2_0000), m.cobradas(b, b + 0x1_0000)), (32, 0));
    assert_eq!(m.desmapear(a + 5).unwrap().0, a);
    assert_eq!(m.reservas().len(), 1);
}

/// Sequência medida no Windows com uma pilha de 1 MiB, tocando fora de ordem.
#[test]
fn pilha_que_cresce() {
    let mut m = Regioes::nova(BASE, 1 << 40);
    let (base, topo) = m.nova_pilha(0).unwrap();
    assert_eq!((base, topo - base), (BASE, 0x10_0000));
    let mapa = |m: &Regioes| {
        let (mut e, mut v) = (base, Vec::new());
        while e < topo {
            let c = m.consultar(e).unwrap();
            v.push(((e - base) >> 12, c.protecao));
            e += c.tamanho;
        }
        v
    };
    assert_eq!(mapa(&m), [(0, 0), (0xfb, 0x104), (0xfe, 4)]);
    let mut tocar = |n: u64| {
        let p = topo - (n + 1) * 0x1000;
        assert_eq!(m.tocar(p, Acesso::Ler, |_| false), Toque::Guarda);
        let r = m.descer_pilha(base, p);
        (r, mapa(&m))
    };
    assert_eq!(tocar(4), (true, vec![(0, 0), (0xf8, 0x104), (0xfb, 4), (0xfc, 0x104), (0xfe, 4)]));
    assert_eq!(tocar(3), (true, vec![(0, 0), (0xf8, 0x104), (0xfc, 4), (0xfd, 0x104), (0xfe, 4)]));
    assert_eq!(tocar(2), (true, vec![(0, 0), (0xf8, 0x104), (0xfd, 4)]));
    assert_eq!(tocar(7).1, [(0, 0), (0xf5, 0x104), (0xf8, 4), (0xf9, 0x104), (0xfd, 4)]);
    for n in 8..=0xfb {
        assert!(tocar(n).0, "{n:#x}");
    }
    let (coube, m2) = tocar(0xfc);
    assert!(!coube);
    assert_eq!(m2[..2], [(0, 0), (1, 4)]);
    for (pedido, real) in [(1, 0x10_0000), (0x1000, 0x10_0000), (0x1001, 0x1_0000), (0x1_4000, 0x2_0000), (0x20_0001, 0x21_0000)] {
        let (b, t) = m.nova_pilha(pedido).unwrap();
        assert_eq!(t - b, real, "{pedido:#x}");
    }
}

/// Linhas medidas no Windows: que pedidos de visão cada handle aceita.
#[test]
fn permissoes_de_secao() {
    const PEDIDOS: [u32; 14] =
        [0, 1, 2, 3, 4, 5, 6, 0x20, 0x21, 0x22, 0x24, 0x26, 0xf_001f, 0xf_003f];
    let s = Secao::nova(EXECUCAO_ESCRITA, 0x3000).unwrap();
    let linha = |acesso| {
        PEDIDOS.map(|p| if s.visao(acesso, p, 0, 0).is_ok() { 'x' } else { '.' }).iter().collect::<String>()
    };
    let criado = |p| linha(Secao::nova(p, 1).unwrap().acesso());
    for (p, esperado) in [
        (LEITURA, "xx..xx.x......"),
        (ESCRITA, "xxxxxxxx....x."),
        (COPIA, "xx..xx.x......"),
        (EXECUCAO_LEITURA, "xx..xx.xx.x..."),
        (EXECUCAO_ESCRITA, "xxxxxxxxxxxxxx"),
        (EXECUCAO_COPIA, "xx..xx.xx.x..."),
    ] {
        assert_eq!(criado(p), esperado, "criado com {p:#x}");
    }
    for (a, esperado) in [
        (1, "xx..xx.x......"),
        (2, "..xx..x.....x."),
        (4, "xx..xx.x......"),
        (6, "xxxxxxxx....x."),
        (0x20, ".............."),
        (0x24, "xx..xx.xx.x..."),
        (0x26, "xxxxxxxxxxxxxx"),
        (0xf_001f, "xxxxxxxxxxxxxx"),
    ] {
        assert_eq!(linha(acesso_aberto(a)), esperado, "aberto com {a:#x}");
    }
}

#[test]
fn codigos_de_excecao() {
    let mut r = Registradores { gerais: [0; 16], rip: 0x1000 };
    r.gerais[1] = 5;
    r.gerais[9] = 0x100;
    let cod = |v, b: &[u8]| {
        da_excecao(v, b, &r, |e, n| Some(if (e, n) == (0x105, 4) || e == 0x1016 { 3 } else { 0 }), 4, 1)
    };
    // div ecx; div edx; div r9b (só o byte baixo, que é zero); div r9; div ch.
    assert_eq!(cod(0, &[0xf7, 0xf1]), ESTOURO);
    assert_eq!(cod(0, &[0xf7, 0xf2]), DIVISAO);
    assert_eq!(cod(0, &[0x41, 0xf6, 0xf1]), DIVISAO);
    assert_eq!(cod(0, &[0x49, 0xf7, 0xf1]), ESTOURO);
    assert_eq!(cod(0, &[0xf6, 0xf5]), DIVISAO);
    // div dword [r9+5]; div dword [r9+rcx]; div dword [rip+0x10]; div dword [r9].
    assert_eq!(cod(0, &[0x41, 0xf7, 0x71, 5]), ESTOURO);
    assert_eq!(cod(0, &[0x41, 0xf7, 0x34, 0x09]), ESTOURO);
    assert_eq!(cod(0, &[0xf7, 0x35, 0x10, 0, 0, 0]), ESTOURO);
    assert_eq!(cod(0, &[0x41, 0xf7, 0x31]), DIVISAO);
    assert_eq!(cod(0, &[0xf7]), DIVISAO);
    for b in [&[0xfau8] as &[u8], &[0xf4], &[0xee], &[0x0f, 0x22, 0xd8], &[0x0f, 0x32], &[0x48, 0x0f, 0x01, 0x10]] {
        assert_eq!(cod(13, b), PRIVILEGIADA, "{b:x?}");
    }
    for b in [&[0xcdu8, 0x40] as &[u8], &[0x0f, 0x28, 0], &[0x8e, 0xd8], &[0x0f, 0x01, 0x00], &[]] {
        assert_eq!(cod(13, b), ACESSO, "{b:x?}");
    }
    assert_eq!([1, 3, 6, 12, 16, 19].map(|v| cod(v, &[])), [PASSO, PARADA, INSTRUCAO, ACESSO, VIRGULA_INVALIDA, VIRGULA_DIVISAO]);
}
