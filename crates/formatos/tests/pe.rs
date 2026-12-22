//! Testes da spec F02, com um executável mínimo montado aqui.

use basculante_formatos::pe::{Destino, Executavel, Relocacao, Simbolo};

const INICIO: usize = 0x40;
const SECAO: usize = 0x200;
const ENDERECO: u32 = 0x1000;

fn por(d: &mut [u8], posicao: usize, valores: &[u32]) {
    for (i, v) in valores.iter().enumerate() {
        d[posicao + i * 4..][..4].copy_from_slice(&v.to_le_bytes());
    }
}

/// DLL com uma seção em 0x1000 contendo todas as tabelas.
fn montar(largo: bool) -> Vec<u8> {
    let mut d = vec![0; SECAO + 0x400];
    d[..2].copy_from_slice(b"MZ");
    por(&mut d, 0x3C, &[INICIO as u32]);
    d[INICIO..][..4].copy_from_slice(b"PE\0\0");
    let (maquina, tamanho): (u16, u16) = if largo { (0x8664, 240) } else { (0x14C, 224) };
    d[INICIO + 4..][..2].copy_from_slice(&maquina.to_le_bytes());
    d[INICIO + 6] = 1;
    d[INICIO + 20..][..2].copy_from_slice(&tamanho.to_le_bytes());
    d[INICIO + 22..][..2].copy_from_slice(&0x2022u16.to_le_bytes());

    let o = INICIO + 24;
    d[o..][..2].copy_from_slice(&if largo { 0x20Bu16 } else { 0x10B }.to_le_bytes());
    por(&mut d, o + 16, &[0x1234]);
    por(&mut d, o + if largo { 24 } else { 28 }, &[0x1000_0000]);
    por(&mut d, o + 32, &[0x1000, 0x200]);
    por(&mut d, o + 56, &[0x2000, SECAO as u32]);
    por(&mut d, o + 68, &[0x0160_0003]);
    let t = o + if largo { 108 } else { 92 };
    por(&mut d, t, &[16, ENDERECO, 0x80, ENDERECO + 0x100, 40]);
    por(&mut d, t + 4 + 5 * 8, &[ENDERECO + 0x200, 12]);
    por(&mut d, t + 4 + 13 * 8, &[ENDERECO + 0x280, 64]);

    let s = o + usize::from(tamanho);
    d[s..][..5].copy_from_slice(b".dado");
    por(&mut d, s + 8, &[0x500, ENDERECO, 0x400, SECAO as u32]);
    por(&mut d, s + 36, &[0x4000_0040]);

    let v = &mut d[SECAO..];
    // Exportações: ordinais 5 a 8; o 6 não existe e o 8 não tem nome.
    por(
        v,
        16,
        &[5, 4, 3, ENDERECO + 0x28, ENDERECO + 0x38, ENDERECO + 0x44],
    );
    por(v, 0x28, &[0x1500, 0, ENDERECO + 0x60, 0x1600]);
    por(
        v,
        0x38,
        &[ENDERECO + 0x50, ENDERECO + 0x54, ENDERECO + 0x58],
    );
    v[0x44..0x4A].copy_from_slice(&[0, 0, 0, 0, 2, 0]);
    v[0x50..0x5A].copy_from_slice(b"um\0\0uma\0en");
    v[0x60..0x68].copy_from_slice(b"OUTRA.x\0");

    // A mesma lista serve às importações comuns e às tardias.
    por(
        v,
        0x100,
        &[ENDERECO + 0x150, 0, 0, ENDERECO + 0x180, ENDERECO + 0x150],
    );
    por(
        v,
        0x280,
        &[1, ENDERECO + 0x180, 0, ENDERECO + 0x170, ENDERECO + 0x150],
    );
    if largo {
        por(v, 0x150, &[ENDERECO + 0x190, 0, 9, 0x8000_0000]);
    } else {
        por(v, 0x150, &[ENDERECO + 0x190, 0x8000_0009]);
    }
    v[0x180..0x186].copy_from_slice(b"b.dll\0");
    v[0x192..0x197].copy_from_slice(b"soma\0");

    por(v, 0x200, &[0x3000, 12]);
    v[0x208..0x20C].copy_from_slice(&[0x10, 0xA0, 0, 0]);
    d
}

#[test]
fn r1_a_r4_cabecalhos() {
    for largo in [false, true] {
        let d = montar(largo);
        let e = Executavel::ler(&d).unwrap();
        assert_eq!((e.largo, e.entrada, e.base), (largo, 0x1234, 0x1000_0000));
        assert_eq!(
            (e.tamanho_imagem, e.tamanho_cabecalhos),
            (0x2000, SECAO as u32)
        );
        assert_eq!(
            (e.subsistema, e.opcoes_dll, e.caracteristicas),
            (3, 0x160, 0x2022)
        );
        assert_eq!((e.diretorios.len(), e.secoes.len()), (16, 1));
        assert_eq!(
            (&e.secoes[0].nome, e.secoes[0].tamanho_memoria),
            (b".dado\0\0\0", 0x500)
        );
        for posicao in [0, INICIO, INICIO + 24] {
            let mut ruim = d.clone();
            ruim[posicao] ^= 0xFF;
            assert!(Executavel::ler(&ruim).is_err());
        }
    }
}

#[test]
fn r6_r7_exportacoes() {
    let d = montar(true);
    let e = Executavel::ler(&d).unwrap().exportacoes().unwrap();
    let nomes: Vec<_> = e.iter().map(|x| (x.ordinal, x.nome.as_deref())).collect();
    let esperado: [(u32, Option<&[u8]>); 4] = [
        (5, Some(b"um")),
        (5, Some(b"uma")),
        (7, Some(b"en")),
        (8, None),
    ];
    assert_eq!(nomes, esperado);
    assert_eq!(e[0].destino, Destino::Endereco(0x1500));
    assert_eq!(e[2].destino, Destino::Encaminhada(b"OUTRA.x".to_vec()));
}

#[test]
fn r8_a_r10_importacoes() {
    for largo in [false, true] {
        let d = montar(largo);
        let e = Executavel::ler(&d).unwrap();
        for (lista, enderecos) in [
            (e.importacoes().unwrap(), 0x150),
            (e.importacoes_tardias().unwrap(), 0x170),
        ] {
            assert_eq!(lista.len(), 1);
            assert_eq!(lista[0].dll, b"b.dll");
            assert_eq!(lista[0].enderecos, ENDERECO + enderecos);
            assert_eq!(
                lista[0].simbolos,
                [Simbolo::Nome(b"soma".to_vec()), Simbolo::Ordinal(9)]
            );
        }
    }
}

#[test]
fn r5_r11_relocacoes_e_enderecos_invalidos() {
    let mut d = montar(true);
    let r = Executavel::ler(&d).unwrap().relocacoes().unwrap();
    assert_eq!(
        r,
        [Relocacao {
            endereco: 0x3010,
            tipo: 10
        }]
    );
    // Diretório de exportações na parte da seção que não existe no arquivo.
    por(&mut d, INICIO + 24 + 112, &[ENDERECO + 0x480]);
    assert!(Executavel::ler(&d).unwrap().exportacoes().is_err());
}

#[test]
fn entrada_corrompida_nao_causa_panico() {
    let bases = [montar(false), montar(true)];
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    let mut sorteio = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x as usize
    };
    let rodadas = std::env::var("RODADAS")
        .ok()
        .and_then(|r| r.parse().ok())
        .unwrap_or(20_000);
    for n in 0..rodadas {
        let mut d = bases[n % 2].clone();
        for _ in 0..1 + sorteio() % 6 {
            let i = INICIO + sorteio() % (d.len() - INICIO);
            d[i] = if sorteio() % 3 == 0 {
                0xFF
            } else {
                sorteio() as u8
            };
        }
        d.truncate(d.len() - sorteio() % 0x100);
        if let Ok(e) = Executavel::ler(&d) {
            let _ = (
                e.exportacoes(),
                e.importacoes(),
                e.importacoes_tardias(),
                e.relocacoes(),
            );
        }
    }
}
