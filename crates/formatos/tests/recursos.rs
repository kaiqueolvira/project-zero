//! Testes da spec F03, com um executável montado aqui.

mod apoio;

use basculante_formatos::pe::Executavel;
use basculante_formatos::recursos::{listar, textos, versao, Identificador};

const AREA: usize = 0x200;

fn u16s(t: &str) -> Vec<u8> {
    t.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

fn por(d: &mut [u8], posicao: usize, valores: &[u32]) {
    for (i, v) in valores.iter().enumerate() {
        d[posicao + i * 4..][..4].copy_from_slice(&v.to_le_bytes());
    }
}

/// Executável de 64 bits com dois recursos: `AB`/7/1033 e 6/1/1046.
fn executavel() -> Vec<u8> {
    let mut d = vec![0; AREA + 0x200];
    d[..2].copy_from_slice(b"MZ");
    d[0x3C] = 0x40;
    d[0x40..0x44].copy_from_slice(b"PE\0\0");
    d[0x46] = 1;
    d[0x54] = 240;
    let o = 0x58;
    d[o..o + 2].copy_from_slice(&0x20Bu16.to_le_bytes());
    por(&mut d, o + 60, &[AREA as u32]);
    por(&mut d, o + 108, &[16, 0, 0, 0, 0, 0x1000, 0x200]);
    por(&mut d, o + 240 + 8, &[0x200, 0x1000, 0x200, AREA as u32]);
    let a = &mut d[AREA..];
    let sub = 1 << 31;
    por(
        a,
        0,
        &[0, 0, 0, 0x0001_0001, sub | 0xE0, sub | 0x20, 6, sub | 0x40],
    );
    por(a, 0x20, &[0, 0, 0, 0x0001_0000, 7, sub | 0x60]);
    por(a, 0x40, &[0, 0, 0, 0x0001_0000, 1, sub | 0x80]);
    por(a, 0x60, &[0, 0, 0, 0x0001_0000, 1033, 0xA0]);
    por(a, 0x80, &[0, 0, 0, 0x0001_0000, 1046, 0xB0]);
    por(a, 0xA0, &[0x1100, 3]);
    por(a, 0xB0, &[0x1110, 36]);
    a[0xE0..0xE6].copy_from_slice(&[2, 0, b'A', 0, b'B', 0]);
    a[0x100..0x103].copy_from_slice(b"xyz");
    a[0x112..0x116].copy_from_slice(&[1, 0, b'c', 0]);
    d
}

#[test]
fn r1_a_r4_arvore() {
    let d = executavel();
    let r = listar(&Executavel::ler(&d).unwrap()).unwrap();
    assert_eq!(r.len(), 2);
    assert_eq!(r[0].tipo, Identificador::Texto(vec![65, 66]));
    assert_eq!(
        (&r[0].nome, r[0].idioma, r[0].dados),
        (&Identificador::Numero(7), 1033, &b"xyz"[..])
    );
    assert_eq!((&r[1].tipo, r[1].idioma), (&Identificador::Numero(6), 1046));
    assert_eq!(textos(1, r[1].dados).unwrap(), [(1, vec![99])]);

    // Níveis a menos e a mais.
    for (posicao, valor) in [(0x34, 0xA0), (0x74, 1 << 31 | 0x20)] {
        let mut ruim = d.clone();
        por(&mut ruim, AREA + posicao, &[valor]);
        assert!(listar(&Executavel::ler(&ruim).unwrap()).is_err());
    }
}

#[test]
fn r5_numeros_dos_textos() {
    let mut d = vec![0; 32];
    d.splice(4..6, [2, 0, b'o', 0, b'i', 0]);
    assert_eq!(
        textos(3, &d).unwrap(),
        [(34, "oi".encode_utf16().collect())]
    );
    assert!(textos(3, &d[..20]).is_err());
}

/// Bloco de versão; `texto` faz o tamanho do valor contar caracteres.
fn bloco(chave: &str, texto: bool, valor: &[u8], filhos: &[Vec<u8>]) -> Vec<u8> {
    let alinhar = |d: &mut Vec<u8>| d.resize(d.len().next_multiple_of(4), 0);
    let mut d = vec![0; 6];
    d.extend(u16s(chave));
    d.extend([0, 0]);
    alinhar(&mut d);
    d.extend(valor);
    for f in filhos {
        alinhar(&mut d);
        d.extend(f);
    }
    let tamanho_valor = if texto { valor.len() / 2 } else { valor.len() };
    let total = d.len() as u16;
    d[..2].copy_from_slice(&total.to_le_bytes());
    d[2..4].copy_from_slice(&(tamanho_valor as u16).to_le_bytes());
    d[4] = texto.into();
    d
}

fn bloco_versao() -> Vec<u8> {
    let mut fixo = vec![0; 52];
    por(
        &mut fixo,
        8,
        &[0x0001_0002, 0x0003_0004, 0x0005_0006, 0x0007_0008],
    );
    let rotulos = [
        bloco("Nome", true, &u16s("Olá\0"), &[]),
        bloco("Vazio", true, &[], &[]),
        bloco("Fim", true, &u16s("x\0"), &[]),
    ];
    let tabela = bloco("041604B0", true, &[], &rotulos);
    let info = bloco("StringFileInfo", true, &[], &[tabela]);
    let var = bloco(
        "VarFileInfo",
        true,
        &[],
        &[bloco("Translation", false, &[0x16, 4, 0xB0, 4], &[])],
    );
    bloco("VS_VERSION_INFO", false, &fixo, &[var, info])
}

#[test]
fn r6_r7_versao() {
    let v = versao(&bloco_versao()).unwrap();
    assert_eq!((v.arquivo, v.produto), ([1, 2, 3, 4], [5, 6, 7, 8]));
    let s = |t: &[u16]| String::from_utf16_lossy(t);
    let rotulos: Vec<_> = v.textos.iter().map(|t| (s(&t.nome), s(&t.valor))).collect();
    let esperado = [("Nome", "Olá"), ("Vazio", ""), ("Fim", "x")];
    assert_eq!(
        rotulos,
        esperado.map(|(a, b)| (a.to_string(), b.to_string()))
    );
    assert_eq!(s(&v.textos[0].tabela), "041604B0");
}

#[test]
fn entrada_corrompida_nao_causa_panico() {
    apoio::corromper(&executavel(), AREA, |d| {
        if let Ok(e) = Executavel::ler(d) {
            for r in listar(&e).unwrap_or_default() {
                let _ = textos(1, r.dados);
            }
        }
    });
    apoio::corromper(&bloco_versao(), 0, |d| _ = versao(d));
}

#[test]
fn r8_teto_de_trabalho() {
    // Um diretório de nomes cheio de entradas para o mesmo galho, e cada galho cheio de idiomas para a
    // mesma folha: 60 KB de arquivo que valeriam mais de 9 milhões de recursos.
    let n = 3000usize;
    let mut d = executavel();
    d.resize(AREA + 0x20 + 2 * (16 + n * 8) + 16, 0);
    let tamanho = (d.len() - AREA) as u32;
    por(&mut d, 0x58 + 240 + 8, &[tamanho, 0x1000, tamanho]);
    let a = &mut d[AREA..];
    let sub = 1 << 31;
    let (nomes, idiomas) = (0x20, 0x20 + 16 + n * 8);
    let folha = idiomas + 16 + n * 8;
    por(a, 0, &[0, 0, 0, 0x0001_0000, 9, sub | nomes as u32]);
    por(a, nomes, &[0, 0, 0, (n as u32) << 16]);
    por(a, idiomas, &[0, 0, 0, (n as u32) << 16]);
    for i in 0..n {
        por(a, nomes + 16 + i * 8, &[i as u32, sub | idiomas as u32]);
        por(a, idiomas + 16 + i * 8, &[i as u32, folha as u32]);
    }
    por(a, folha, &[0x1000, 0]);
    let erro = listar(&Executavel::ler(&d).unwrap()).unwrap_err();
    assert_eq!(erro.motivo, "recursos demais");
}
