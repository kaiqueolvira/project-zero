//! Testes da spec F02, com um executável mínimo montado aqui.

use basculante_formatos::pe::{Destino, Executavel, Relocacao, Simbolo, Trecho};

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
fn r8_lista_e_fim_da_tabela() {
    let quantas = |campo: usize, valor: u32| {
        let mut d = montar(true);
        por(&mut d, SECAO + 0x100 + campo, &[valor]);
        let lista = Executavel::ler(&d).unwrap().importacoes().unwrap();
        lista.iter().map(|i| i.simbolos.len()).sum::<usize>()
    };
    // Lista zerada ou fora da imagem: vale a tabela de endereços.
    assert_eq!((quantas(0, 0), quantas(0, 0x9000)), (2, 2));
    // Descritor sem DLL ou sem tabela de endereços encerra.
    assert_eq!((quantas(12, 0), quantas(16, 0)), (0, 0));
}

#[test]
fn r10_tardias_com_endereco_absoluto() {
    // Bit 0 desligado: tudo soma a base. Só existe em 32 bits.
    let mut d = montar(false);
    let base = 0x1000_0000 + ENDERECO;
    let descritor = [0, base + 0x180, 0, base + 0x170, base + 0x150];
    por(&mut d, SECAO + 0x280, &descritor);
    let lista = Executavel::ler(&d).unwrap().importacoes_tardias().unwrap();
    assert_eq!(lista.len(), 1);
    assert_eq!(lista[0].dll, b"b.dll");
    assert_eq!(lista[0].enderecos, ENDERECO + 0x170);
    assert_eq!(lista[0].simbolos[1], Simbolo::Ordinal(9));
}

#[test]
fn r12_limites() {
    let motivo = |d: &[u8]| {
        let e = Executavel::ler(d).unwrap();
        (e.exportacoes().unwrap_err().motivo, e.importacoes())
    };
    // Um a mais que o limite é recusado; no limite, o erro já é a tabela que não cabe.
    for (posicao, limite) in [(20, 0x1_0000), (24, 0x10_0000)] {
        let mut d = montar(true);
        por(&mut d, SECAO + posicao, &[limite + 1]);
        assert_eq!(motivo(&d).0, "exportações demais");
        por(&mut d, SECAO + posicao, &[limite]);
        assert_ne!(motivo(&d).0, "exportações demais");
    }

    // Texto de 4095 letras serve; de 4096, não. Aqui ele é o nome da DLL.
    let mut d = montar(true);
    let s = INICIO + 24 + 240;
    por(&mut d, s + 8, &[0x3000, ENDERECO, 0x3000]);
    d.resize(SECAO + 0x3000, 0);
    por(&mut d, SECAO + 0x100 + 12, &[ENDERECO + 0x1000]);
    d[SECAO + 0x1000..][..4095].fill(b'x');
    let ler = |d: &[u8]| Executavel::ler(d).unwrap().importacoes();
    assert_eq!(ler(&d).unwrap()[0].dll.len(), 4095);
    d[SECAO + 0x1000 + 4095] = b'x';
    assert_eq!(ler(&d).unwrap_err().motivo, "texto sem fim");
}

#[test]
fn r12_importacoes_demais() {
    // 1.048.576 ordinais em 32 bits, e depois um a mais.
    let total = 0x10_0000;
    let mut d = montar(false);
    let tamanho = 0x2000 + total as usize * 4;
    let s = INICIO + 24 + 224;
    por(&mut d, s + 8, &[tamanho as u32, ENDERECO, tamanho as u32]);
    por(&mut d, INICIO + 24 + 56, &[ENDERECO + tamanho as u32]);
    d.resize(SECAO + tamanho, 0);
    por(&mut d, SECAO + 0x100, &[ENDERECO + 0x1000]);
    d[SECAO + 0x1000..][..total as usize * 4].fill(0x80);
    let ler = |d: &[u8]| Executavel::ler(d).unwrap().importacoes();
    assert_eq!(ler(&d).unwrap()[0].simbolos.len(), total as usize);
    por(&mut d, SECAO + 0x1000 + total as usize * 4, &[0x8000_0001]);
    assert_eq!(ler(&d).unwrap_err().motivo, "importações demais");
}

/// Posições dos campos no cabeçalho de `montar`.
const OPCIONAL: usize = INICIO + 24;

#[test]
fn r13_o_que_vai_para_a_memoria() {
    let trecho = |endereco, posicao, tamanho| Trecho {
        endereco,
        posicao,
        tamanho,
    };
    let cabecalhos = trecho(0, 0, SECAO as u32);
    let mapa = |secao: [u32; 4], arquivo| {
        let mut d = montar(true);
        d.resize(0x2000, 0);
        por(&mut d, OPCIONAL + 36, &[arquivo]);
        por(&mut d, OPCIONAL + 240 + 8, &secao);
        let e = Executavel::ler(&d).unwrap();
        e.mapa().map(|t| t[1..].to_vec())
    };
    let d = montar(true);
    let e = Executavel::ler(&d).unwrap();
    assert_eq!(
        e.mapa().unwrap(),
        [cabecalhos, trecho(0x1000, 0x200, 0x400)]
    );
    // Começo arredondado para baixo e fim para cima.
    assert_eq!(
        mapa([9, 0x1000, 0x201, 0x3FF], 0x200).unwrap(),
        [trecho(0x1000, 0x200, 0x400)]
    );
    assert_eq!(
        mapa([9, 0x1000, 0x100, 0x200], 0x1000).unwrap(),
        [trecho(0x1000, 0x200, 0xE00)]
    );
    // Só até a última página da seção; tamanho zero na memória quer dizer o do arquivo.
    assert_eq!(
        mapa([9, 0x1000, 0x1200, 0x200], 0x200).unwrap(),
        [trecho(0x1000, 0x200, 0x1000)]
    );
    assert_eq!(
        mapa([0, 0x1000, 0x200, 0x200], 0x200).unwrap(),
        [trecho(0x1000, 0x200, 0x200)]
    );
    // Sem posição ou sem tamanho no arquivo, tudo é zero.
    assert_eq!(mapa([9, 0x1000, 0x200, 0], 0x200).unwrap(), []);
    assert_eq!(mapa([9, 0x1000, 0, 0x9000], 0x200).unwrap(), []);
    assert_eq!(mapa([9, 0x1000, 0, u32::MAX], 0x200).unwrap(), []);
}

#[test]
fn r14_alinhamento_pequeno() {
    let mut d = montar(true);
    por(&mut d, OPCIONAL + 32, &[0x20, 0x20]);
    por(&mut d, OPCIONAL + 56, &[0x500]);
    assert!(Executavel::ler(&d).unwrap().mapa().is_err());
    por(&mut d, OPCIONAL + 240 + 8, &[0x400, 0x200, 0x400, 0x200]);
    let mapa = Executavel::ler(&d).unwrap().mapa().unwrap();
    assert_eq!((mapa.len(), mapa[0].tamanho), (1, 0x600));
    d[INICIO + 4..][..2].copy_from_slice(&[0x64, 0xAA]);
    assert!(Executavel::ler(&d).unwrap().mapa().is_err());
}

#[test]
fn r15_recusados_pelo_windows() {
    let secao = OPCIONAL + 240;
    let casos = [
        ("máquina", INICIO + 4, 0x0001_014C),
        ("não executável", INICIO + 20, 0x2020_00F0),
        ("base", OPCIONAL + 24, 0x1000_1000),
        ("alinhamento na memória", OPCIONAL + 32, 0x1001),
        ("alinhamento no arquivo", OPCIONAL + 36, 0x100),
        ("alinhamento no arquivo maior", OPCIONAL + 36, 0x2000),
        ("imagem", OPCIONAL + 56, 0x1000),
        ("cabeçalhos", OPCIONAL + 60, 0),
        ("cabeçalhos maiores", OPCIONAL + 60, 0x2000),
        ("seção maior que a imagem", secao + 8, 0x1001),
        ("buraco", secao + 12, 0x2000),
        ("fim do arquivo", secao + 16, 0x401),
    ];
    for (nome, posicao, valor) in casos {
        let mut d = montar(true);
        por(&mut d, posicao, &[valor]);
        assert!(Executavel::ler(&d).unwrap().mapa().is_err(), "{nome}");
    }
}

#[test]
fn r3_cabecalho_opcional_curto() {
    // As seções começam onde o tamanho declarado manda; os campos continuam no lugar.
    let mut d = montar(true);
    let secao = d[OPCIONAL + 240..][..40].to_vec();
    d[OPCIONAL + 208..][..40].copy_from_slice(&secao);
    d[INICIO + 20] = 208;
    let e = Executavel::ler(&d).unwrap();
    assert_eq!(e.secoes[0].endereco, ENDERECO);
    assert!(e.mapa().is_ok());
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
                e.mapa(),
            );
        }
    }
}
