//! Testes da spec F06, com um arquivo composto montado aqui.

mod apoio;

use basculante_formatos::composto::{Composto, Tipo};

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
    entrada(&mut d, 1, "pasta", 1, [2, NADA, 3], 0, 0);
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

#[test]
fn r1_r3_r5_arquivos_invalidos() {
    // Assinatura, versão, ciclo na tabela e entrada que é irmã de si mesma.
    for (posicao, valor) in [(0, 0), (0x18, 0x0009_003E), (516, 1), (1024 + 128 + 68, 1)] {
        let mut d = arquivo();
        por(&mut d, posicao, &[valor]);
        assert!(Composto::ler(&d).is_err(), "posição {posicao}");
    }
}

#[test]
fn r8_fluxo_curto_nao_afeta_os_outros() {
    let mut d = arquivo();
    por(&mut d, 512 + 5 * 4, &[FIM]);
    let c = Composto::ler(&d).unwrap();
    let certos = c.itens().iter().filter(|i| c.conteudo(i).is_ok()).count();
    assert_eq!(certos, c.itens().len() - 1);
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
