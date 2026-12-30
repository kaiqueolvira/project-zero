//! Testes da spec F06, com um arquivo composto montado aqui.

mod apoio;

use basculante_formatos::composto::{gravar, Composto, Novo, Tipo, Versao};

const FIM: u32 = 0xFFFF_FFFE;
const NADA: u32 = 0xFFFF_FFFF;

fn por(d: &mut [u8], posicao: usize, valores: &[u32]) {
    for (i, v) in valores.iter().enumerate() {
        d[posicao + i * 4..][..4].copy_from_slice(&v.to_le_bytes());
    }
}

/// `arvore`: esquerda, direita e filha.
fn entrada(
    d: &mut [u8],
    n: usize,
    nome: &str,
    tipo: u8,
    arvore: [u32; 3],
    inicio: u32,
    tamanho: u32,
) {
    let e = &mut d[1024 + n * 128..][..128];
    for (i, u) in nome.encode_utf16().enumerate() {
        e[i * 2..][..2].copy_from_slice(&u.to_le_bytes());
    }
    e[64] = (nome.len() * 2 + 2) as u8;
    e[66] = tipo;
    por(e, 68, &arvore);
    e[80] = n as u8;
    por(e, 116, &[inicio, tamanho]);
}

/// Setores: 0 tabela, 1 entradas, 2 minitabela, 3 fluxo da raiz, 4 a 12 fluxo grande.
fn arquivo() -> Vec<u8> {
    let mut d = vec![0; 512 * 14];
    d[..8].copy_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
    d[0x18..0x22].copy_from_slice(&[0x3E, 0, 3, 0, 0xFE, 0xFF, 9, 0, 6, 0]);
    por(&mut d, 0x2C, &[1, 1, 0, 4096, 2, 1, FIM, 0, 0]);
    por(&mut d, 0x50, &[NADA; 108]);
    por(&mut d, 512, &[NADA; 128]);
    por(
        &mut d,
        512,
        &[0xFFFF_FFFD, FIM, FIM, FIM, 5, 6, 7, 8, 9, 10, 11, 12, FIM],
    );
    entrada(&mut d, 0, "Raiz", 5, [NADA, NADA, 1], 3, 128);
    entrada(&mut d, 1, "pasta", 1, [NADA, 2, 3], 0, 0);
    entrada(&mut d, 2, "grande", 2, [NADA; 3], 4, 4500);
    entrada(&mut d, 3, "p", 2, [NADA; 3], 0, 70);
    por(&mut d, 1536, &[1, FIM]);
    d[2048..2048 + 70].fill(7);
    d[2560..2560 + 4500].fill(9);
    d
}

#[test]
fn r1_a_r6_arvore_e_conteudo() {
    let d = arquivo();
    let c = Composto::ler(&d).unwrap();
    let achar = |partes: &[&str]| {
        let caminho: Vec<Vec<u16>> = partes.iter().map(|p| p.encode_utf16().collect()).collect();
        c.itens().iter().find(|i| i.caminho == caminho).unwrap()
    };
    assert_eq!(c.itens().len(), 3);
    assert_eq!(
        (achar(&["pasta"]).tipo, achar(&["pasta"]).classe[0]),
        (Tipo::Pasta, 1)
    );
    assert_eq!(c.conteudo(achar(&["grande"])).unwrap(), [9; 4500]);
    assert_eq!(c.conteudo(achar(&["pasta", "p"])).unwrap(), [7; 70]);
}

/// O arquivo de teste com alguns números trocados.
fn com(trocas: &[(usize, u32)]) -> Vec<u8> {
    let mut d = arquivo();
    for (posicao, valor) in trocas {
        por(&mut d, *posicao, &[*valor]);
    }
    d
}

/// Um item por linha, com o tamanho lido ou `erro`; depois, as pastas interrompidas.
fn resumo(d: &[u8]) -> Vec<String> {
    let c = Composto::ler(d).unwrap();
    let nome = |partes: &[Vec<u16>]| {
        let partes: Vec<_> = partes.iter().map(|p| String::from_utf16_lossy(p)).collect();
        partes.join("/")
    };
    let item = |i| {
        let lido = c.conteudo(i).map_or("erro".into(), |b| b.len().to_string());
        format!("{} {lido}", nome(&i.caminho))
    };
    let itens = c.itens().iter().map(item);
    let falhas = c.falhas().iter().map(|f| format!("{}!", nome(&f.pasta)));
    itens.chain(falhas).collect()
}

const TUDO: [&str; 3] = ["pasta 0", "pasta/p 70", "grande 4500"];
/// Posição da tabela, das entradas e dos campos de uma entrada.
const TABELA: usize = 512;
const PASTA: usize = 1024 + 128;
const GRANDE: usize = PASTA + 128;
const P: usize = GRANDE + 128;
const ESQUERDA: usize = 68;
const DIREITA: usize = 72;
const FILHA: usize = 76;

#[test]
fn r1_r18_r19_cabecalho_recusado() {
    let n = 13;
    for (posicao, valor) in [
        (0, 0),
        (0x18, 0x0005_003E),
        (0x1C, 0x000A_FFFE),
        (0x20, 7),
        (0x28, 1),
        (0x2C, 0),
        (0x2C, n + 1),
        (0x2C, 2),
        (0x30, n),
        (0x3C, n),
        (0x3C, FIM),
        (0x40, 0),
        (0x40, n + 1),
        (0x44, 3),
        (0x48, 1),
        (0x4C, n),
        (0x50, 3),
    ] {
        assert!(
            Composto::ler(&com(&[(posicao, valor)])).is_err(),
            "{posicao:X} {valor:X}"
        );
    }
    assert!(Composto::ler(&arquivo()[..511]).is_err());
    // Lista de entradas em ciclo ou que sai da tabela.
    for valor in [1, 128, NADA] {
        assert!(Composto::ler(&com(&[(TABELA + 4, valor)])).is_err());
    }
}

#[test]
fn r1_r18_campos_ignorados() {
    for (posicao, valor) in [
        (8, 5),
        (0x18, 0),
        (0x18, 0x0004_0000),
        (0x1C, 0x0009_0000),
        (0x24, 9),
        (0x34, 9),
        (0x38, 0),
        (0x44, NADA),
    ] {
        assert_eq!(resumo(&com(&[(posicao, valor)])), TUDO, "{posicao:X}");
    }
}

#[test]
fn r8_r20_cadeia_quebrada_so_afeta_o_fluxo() {
    let quebrado = ["pasta 0", "pasta/p 70", "grande erro"];
    for valor in [NADA, 128, 0xFFFF_FFFD] {
        assert_eq!(resumo(&com(&[(TABELA + 5 * 4, valor)])), quebrado);
    }
    // A marca de fim antes da hora continua no setor seguinte.
    assert_eq!(resumo(&com(&[(TABELA + 5 * 4, FIM)])), TUDO);
    // O arquivo acaba antes do fluxo.
    let curto = ["pasta 0", "pasta/p 70", "grande 4096"];
    assert_eq!(
        resumo(&com(&[(TABELA + 11 * 4, 50), (TABELA + 50 * 4, FIM)])),
        curto
    );
    // O setor que falta no meio é pulado.
    let d = com(&[(TABELA + 5 * 4, 50), (TABELA + 50 * 4, 7)]);
    assert_eq!(resumo(&d), ["pasta 0", "pasta/p 70", "grande 3988"]);
    // Minissetor fora da minitabela, e fluxo da raiz menor que o necessário.
    assert_eq!(resumo(&com(&[(1536, 128)]))[1], "pasta/p erro");
    assert_eq!(resumo(&com(&[(1024 + 120, 64)]))[1], "pasta/p 64");
}

#[test]
fn r21_marca_de_fim_esquecida() {
    // Setores alternados, um por trecho, com a marca de fim logo no começo.
    let ler = |quantos: u32| {
        let itens = [fluxo(&["a"], &vec![1; quantos as usize * 512])];
        let mut d = gravar(Versao::Tres, &[0; 16], 0, &itens).unwrap();
        let campo = |d: &[u8], p: usize| u32::from_le_bytes(d[p..p + 4].try_into().unwrap());
        let tabela = (campo(&d, 0x4C) as usize + 1) * 512;
        let inicio = campo(&d, (campo(&d, 0x30) as usize + 1) * 512 + 128 + 116);
        // 0, 1, 3, 5, …, e na volta 2, 4, 6, …
        let pares = (2..quantos).step_by(2);
        let ordem: Vec<u32> = [0]
            .into_iter()
            .chain((1..quantos).step_by(2))
            .chain(pares)
            .collect();
        for par in ordem.windows(2) {
            por(
                &mut d,
                tabela + (inicio + par[0]) as usize * 4,
                &[inicio + par[1]],
            );
        }
        let ultimo = ordem[ordem.len() - 1];
        por(&mut d, tabela + (inicio + ultimo) as usize * 4, &[FIM]);
        por(&mut d, tabela + inicio as usize * 4, &[FIM]);
        let c = Composto::ler(&d).unwrap();
        c.conteudo(&c.itens()[0]).map(|b| b.len())
    };
    // O primeiro trecho tem dois setores: 33 setores são 32 trechos.
    assert_eq!(ler(33), Ok(33 * 512));
    assert!(ler(34).is_err());
}

#[test]
fn r22_trecho_conferido_ate_o_fim() {
    let mut trocas: Vec<(usize, u32)> = (12..128).map(|x| (TABELA + x * 4, x as u32 + 1)).collect();
    assert_eq!(resumo(&com(&trocas))[2], "grande erro");
    trocas[115].1 = FIM;
    assert_eq!(resumo(&com(&trocas)), TUDO);
    // Um salto encerra a conferência, qualquer que seja o destino.
    assert_eq!(resumo(&com(&[(TABELA + 12 * 4, 999)])), TUDO);
}

#[test]
fn r24_lista_interrompida() {
    // Direita inexistente: `pasta` e `p` já tinham vindo.
    assert_eq!(
        resumo(&com(&[(PASTA + DIREITA, 9)])),
        ["pasta 0", "pasta/p 70", "!"]
    );
    // Irmã fora de ordem, ciclo e entrada sem nome.
    assert_eq!(resumo(&com(&[(PASTA + ESQUERDA, 2)])), ["!"]);
    assert_eq!(
        resumo(&com(&[(PASTA + DIREITA, 1)])),
        ["pasta 0", "pasta/p 70", "!"]
    );
    let mut d = arquivo();
    d[GRANDE + 64] = 0;
    assert_eq!(resumo(&d), ["pasta 0", "pasta/p 70", "!"]);
    // Tipo e nome inválidos só contam quando chega a vez da entrada.
    for (campo, valor) in [(66, 5), (64, 13), (64, 12)] {
        let mut d = arquivo();
        d[P + campo] = valor;
        assert_eq!(resumo(&d), ["pasta 0", "grande 4500", "pasta!"]);
    }
    // Cor, irmãs da raiz e filha de fluxo não importam.
    let mut d = com(&[(1024 + ESQUERDA, 77), (GRANDE + FILHA, 77)]);
    d[PASTA + 67] = 9;
    assert_eq!(resumo(&d), TUDO);
}

#[test]
fn r25_abrir_pelo_nome() {
    let mut d = arquivo();
    d[GRANDE] = b'/';
    assert_eq!(resumo(&d).last().unwrap(), "/rande erro");
    // Filha que é a própria pasta: aparece uma vez dentro dela, e não abre.
    let d = com(&[(PASTA + FILHA, 1), (PASTA + DIREITA, NADA)]);
    assert_eq!(resumo(&d), ["pasta 0", "pasta/pasta erro"]);
}

#[test]
fn r9_pasta_dentro_dela_mesma() {
    // `q` contém `p`, que tem `q`… por outro caminho.
    let mut d = com(&[
        (P + ESQUERDA, NADA),
        (P + DIREITA, 1),
        (GRANDE + ESQUERDA, NADA),
    ]);
    d[P + 66] = 1;
    let c = Composto::ler(&d).unwrap();
    assert!(!c.falhas().is_empty());
    assert!(c.itens().len() <= 4 + 256);
    assert!(c.itens().iter().all(|i| i.caminho.len() <= 256));
    let (itens, falhas) = c.listar(2, 1000);
    assert!(itens.iter().all(|i| i.caminho.len() <= 2) && !falhas.is_empty());
}

#[test]
fn r2_extensao_do_indice() {
    // O fluxo grande termina no setor 13952, o primeiro que só a 110ª parte da tabela descreve.
    let longe = 109 * 128;
    let mut d = arquivo();
    d.resize((longe + 2) * 512, 0);
    por(&mut d, 0x2C, &[110]);
    por(&mut d, 0x44, &[14, 1]);
    por(&mut d, 0x50, &[13; 108]);
    por(&mut d, 512 * 14, &[NADA; 128]);
    por(&mut d, 512 * 15, &[15]);
    por(&mut d, 512 * 15 + 127 * 4, &[FIM]);
    por(&mut d, 512 * 16, &[FIM]);
    por(&mut d, 512 + 11 * 4, &[longe as u32]);
    d[(longe + 1) * 512..].fill(8);
    let c = Composto::ler(&d).unwrap();
    let grande = c.itens().iter().find(|i| i.tamanho == 4500).unwrap();
    let conteudo = c.conteudo(grande).unwrap();
    assert_eq!(conteudo[..4096], [9; 4096]);
    assert_eq!(conteudo[4096..], [8; 404]);
}

#[test]
fn r7_parte_alta_do_tamanho() {
    let mut d = arquivo();
    por(&mut d, 1024 + 2 * 128 + 124, &[0xDEAD]);
    let c = Composto::ler(&d).unwrap();
    assert!(c.itens().iter().any(|i| i.tamanho == 4500));

    let mut d = gravar(Versao::Quatro, &[0; 16], 0, &[fluxo(&["a"], &[1; 9])]).unwrap();
    let entradas = (u32::from_le_bytes(d[0x30..0x34].try_into().unwrap()) as usize + 1) * 4096;
    por(&mut d, entradas + 128 + 124, &[1]);
    let c = Composto::ler(&d).unwrap();
    assert_eq!(c.itens()[0].tamanho, (1 << 32) + 9);
    assert!(c.conteudo(&c.itens()[0]).is_err());
}

fn fluxo(caminho: &[&str], conteudo: &[u8]) -> Novo {
    Novo {
        caminho: caminho.iter().map(|p| p.encode_utf16().collect()).collect(),
        tipo: Tipo::Fluxo,
        classe: [0; 16],
        estado: 0,
        criacao: 0,
        alteracao: 0,
        conteudo: conteudo.to_vec(),
    }
}

fn pasta(caminho: &[&str], marca: u8) -> Novo {
    Novo {
        tipo: Tipo::Pasta,
        classe: [marca; 16],
        estado: u32::from(marca) << 20,
        criacao: u64::from(marca) << 50,
        alteracao: u64::from(marca) << 40,
        ..fluxo(caminho, &[])
    }
}

/// O que se lê do arquivo gravado, na ordem dos caminhos.
fn reler(versao: Versao, itens: &[Novo]) -> Vec<Novo> {
    let d = gravar(versao, &[5; 16], 77, itens).unwrap();
    let c = Composto::ler(&d).unwrap();
    assert_eq!((c.classe_raiz, c.estado_raiz), ([5; 16], 77));
    let lido = |i: &basculante_formatos::composto::Item| Novo {
        caminho: i.caminho.clone(),
        tipo: i.tipo,
        classe: i.classe,
        estado: i.estado,
        criacao: i.criacao,
        alteracao: i.alteracao,
        conteudo: c.conteudo(i).unwrap(),
    };
    let mut lidos: Vec<Novo> = c.itens().iter().map(lido).collect();
    lidos.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    lidos
}

#[test]
fn r10_r14_r15_ida_e_volta() {
    let tamanhos = [
        0, 1, 63, 64, 65, 511, 512, 513, 4095, 4096, 4097, 70_000, 9_000_000,
    ];
    // A pasta pode vir depois do que ela contém.
    let mut itens = vec![fluxo(&["pasta", "dentro", "z"], b"fundo")];
    itens.push(pasta(&["pasta"], 1));
    itens.push(pasta(&["pasta", "dentro"], 2));
    itens.push(pasta(&["vazia"], 3));
    for t in tamanhos {
        let conteudo: Vec<u8> = (0..t).map(|i| (i % 251) as u8).collect();
        itens.push(fluxo(&["pasta", &t.to_string()], &conteudo));
    }
    let mut esperado = itens.clone();
    esperado.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    for versao in [Versao::Tres, Versao::Quatro] {
        assert!(reler(versao, &itens) == esperado, "{versao:?}");
        assert!(reler(versao, &[]).is_empty());
    }
}

#[test]
fn r10_cabecalho() {
    let u16_em = |d: &[u8], p: usize| u16::from_le_bytes([d[p], d[p + 1]]);
    for (versao, numero, setor) in [(Versao::Tres, 3, 512), (Versao::Quatro, 4, 4096)] {
        let d = gravar(versao, &[0; 16], 0, &[fluxo(&["a"], b"abc")]).unwrap();
        assert_eq!(d[8..24], [0; 16]);
        assert_eq!((u16_em(&d, 0x18), u16_em(&d, 0x1A)), (0x3E, numero));
        // Só a versão 4 conta os setores de entradas.
        assert_eq!(d[0x28..0x2C], [u8::from(numero == 4), 0, 0, 0]);
        // Cabeçalho, fluxo da raiz, minitabela, entradas e tabela.
        assert_eq!(d.len(), setor * 5);
        assert!(d[512..setor].iter().all(|b| *b == 0));
    }
}

#[test]
fn r11_nomes_e_caminhos_recusados() {
    let longo = "x".repeat(32);
    for nome in ["", "a/b", "a\\b", "a:b", "a!b", "a\0b", &longo] {
        assert!(gravar(Versao::Tres, &[0; 16], 0, &[fluxo(&[nome], &[])]).is_err());
    }
    let certos = [fluxo(&["\u{5}Resumo"], &[]), fluxo(&[&longo[1..]], &[])];
    assert!(gravar(Versao::Tres, &[0; 16], 0, &certos).is_ok());
    let recusado = |itens: &[Novo]| {
        gravar(Versao::Tres, &[0; 16], 0, itens)
            .unwrap_err()
            .posicao
    };
    let a = fluxo(&["a"], &[]);
    assert_eq!(recusado(&[a.clone(), fluxo(&[], &[])]), 1);
    assert_eq!(recusado(&[a.clone(), fluxo(&["falta", "b"], &[])]), 1);
    assert_eq!(recusado(&[a.clone(), fluxo(&["a", "b"], &[])]), 1);
    let fundo: Vec<Novo> = (1..=257).map(|n| pasta(&vec!["p"; n], 0)).collect();
    assert_eq!(recusado(&fundo), 256);
    assert!(gravar(Versao::Tres, &[0; 16], 0, &fundo[..256]).is_ok());
}

#[test]
fn r12_ordem_e_repeticao_de_nomes() {
    let iguais = |a, b| {
        gravar(
            Versao::Tres,
            &[0; 16],
            0,
            &[fluxo(&[a], &[]), fluxo(&[b], &[])],
        )
    };
    for (a, b) in [("abc", "ABC"), ("é", "É"), ("ς", "Σ"), ("ÿ", "Ÿ")] {
        assert_eq!(iguais(a, b).unwrap_err().motivo, "nome repetido");
    }
    // Pares que só tabelas mais novas juntam.
    for (a, b) in [
        ("\u{a641}", "\u{a640}"),
        ("\u{250}", "\u{2c6f}"),
        ("ı", "I"),
        ("ß", "ss"),
    ] {
        assert!(iguais(a, b).is_ok(), "{a} {b}");
    }
}

#[test]
fn r13_arvore_equilibrada_e_em_ordem() {
    for quantos in 1..70 {
        let nomes: Vec<String> = (0..quantos)
            .map(|i| format!("{:b}", i * 37 % 101))
            .collect();
        let itens: Vec<Novo> = nomes.iter().map(|n| fluxo(&[n], &[])).collect();
        let d = gravar(Versao::Tres, &[0; 16], 0, &itens).unwrap();
        let campo = |p: usize| u32::from_le_bytes(d[p..p + 4].try_into().unwrap());
        let entradas = (campo(0x30) as usize + 1) * 512;
        let filha = campo(entradas + 76);
        let mut ordem = Vec::new();
        conferir(
            &|n, p| campo(entradas + n as usize * 128 + p),
            filha,
            &mut ordem,
        );
        let mut esperado: Vec<u32> = (0..quantos as u32).collect();
        esperado.sort_by_key(|i| (nomes[*i as usize].len(), &nomes[*i as usize]));
        assert_eq!(ordem, esperado.iter().map(|i| i + 1).collect::<Vec<u32>>());
    }
}

/// Devolve quantas pretas há até o fim, que tem de ser igual pelos dois lados.
fn conferir(campo: &dyn Fn(u32, usize) -> u32, n: u32, ordem: &mut Vec<u32>) -> u32 {
    if n == NADA {
        return 0;
    }
    let preta = |n: u32| n == NADA || campo(n, 64) >> 24 == 1;
    let (esquerda, direita) = (campo(n, 68), campo(n, 72));
    assert!(preta(n) || preta(esquerda) && preta(direita));
    let antes = conferir(campo, esquerda, ordem);
    ordem.push(n);
    assert_eq!(antes, conferir(campo, direita, ordem));
    antes + u32::from(preta(n))
}

#[test]
fn r16_sobras_zeradas() {
    // Classe, estado e datas de um fluxo não são gravados, e sobra de setor é zero.
    let sujo = Novo {
        tipo: Tipo::Fluxo,
        conteudo: vec![0xAA; 5000],
        ..pasta(&["a"], 9)
    };
    let d = gravar(Versao::Tres, &[0; 16], 0, &[sujo]).unwrap();
    assert_eq!(d.iter().filter(|b| **b == 0xAA).count(), 5000);
    let c = Composto::ler(&d).unwrap();
    let i = &c.itens()[0];
    assert_eq!(
        (i.classe, i.estado, i.criacao, i.alteracao),
        ([0; 16], 0, 0, 0)
    );
}

#[test]
#[ignore = "reserva 2 GB de memória virtual"]
fn r17_maior_que_2_gb() {
    let itens = [Novo {
        conteudo: vec![0; 0x7FFF_FF00],
        ..fluxo(&["a"], &[])
    }];
    assert!(gravar(Versao::Quatro, &[0; 16], 0, &itens).is_err());
}

#[test]
fn entrada_corrompida_nao_causa_panico() {
    apoio::corromper(&arquivo(), 0x1A, |d| {
        if let Ok(c) = Composto::ler(d) {
            for i in c.itens() {
                let _ = c.conteudo(i);
            }
        }
    });
}
