//! Testes da spec F04. Os resultados esperados foram observados no `reg import`.

use basculante_formatos::reg::{gravar, ler, Operacao, PaginaCodigo, PaginaWindows};

struct Latin1;
impl PaginaCodigo for Latin1 {
    fn ler(&self, b: &[u8]) -> String {
        b.iter().map(|b| char::from(*b)).collect()
    }
    fn gravar(&self, t: &[u16]) -> Vec<u8> {
        t.iter().map(|u| u8::try_from(*u).unwrap_or(b'?')).collect()
    }
}

const V5: &str = "Windows Registry Editor Version 5.00";

fn utf16(t: &str) -> Vec<u8> {
    [0xFEFF]
        .into_iter()
        .chain(t.encode_utf16())
        .flat_map(u16::to_le_bytes)
        .collect()
}

/// Resume as operações em texto: `+chave`, `-chave`, `nome:tipo:hex`, `-nome`.
fn resumo(bytes: &[u8]) -> Vec<String> {
    let s = |t: Vec<u16>| String::from_utf16_lossy(&t);
    ler(bytes, &Latin1)
        .unwrap()
        .into_iter()
        .map(|o| match o {
            Operacao::AbrirChave(c) => format!("+{}", s(c)),
            Operacao::ApagarChave(c) => format!("-{}", s(c)),
            Operacao::ApagarValor(n) => format!("-{}", s(n)),
            Operacao::Gravar { nome, tipo, dados } => {
                let hex: String = dados.iter().map(|b| format!("{b:02x}")).collect();
                format!("{}:{tipo}:{hex}", s(nome))
            }
        })
        .collect()
}

fn valores_em(cabecalho: &str, corpo: &str) -> Vec<String> {
    let t = format!("{cabecalho}\r\n\r\n[HKEY_CURRENT_USER\\T]\r\n{corpo}\r\n");
    resumo(&utf16(&t)).split_off(1)
}

fn valores(corpo: &str) -> Vec<String> {
    valores_em(V5, corpo)
}

fn chaves(linhas: &str) -> Vec<String> {
    resumo(&utf16(&format!("{V5}\r\n{linhas}\r\n")))
}

#[test]
fn r1_codificacao() {
    let t = format!("{V5}\r\n[HKEY_CURRENT_USER\\T]\r\n\"é\"=-");
    assert_eq!(resumo(&utf16(&t))[1], "-é");
    let ansi: Vec<u8> = t.chars().map(|c| c as u8).collect();
    assert_eq!(resumo(&ansi)[1], "-é");
    assert!(ler(format!("\u{FEFF}{t}").as_bytes(), &Latin1).is_err());
}

#[test]
fn r2_cabecalho() {
    let aceita = |c: &str| ler(c.as_bytes(), &Latin1).is_ok();
    for c in [
        V5,
        "  Windows Registry Editor Version 5.00x",
        "REGEDIT4",
        "\tREGEDIT4 ",
    ] {
        assert!(aceita(c), "{c}");
    }
    for c in [
        "",
        "\r\nREGEDIT4",
        "regedit4",
        "Windows Registry Editor Version 5.0",
    ] {
        assert!(!aceita(c), "{c}");
    }
    assert!(resumo(b"REGEDIT5\r\n[HKEY_CURRENT_USER\\T]").is_empty());
}

#[test]
fn r3_r4_linhas() {
    assert_eq!(
        valores("lixo\r\"a\"=dword:1\n\"b\"\r\n\"c\"="),
        ["a:4:01000000"]
    );
}

#[test]
fn r5_a_r8_chaves() {
    assert_eq!(
        chaves("[HKEY_CURRENT_USER\\a]b] x"),
        ["+HKEY_CURRENT_USER\\a]b"]
    );
    assert_eq!(chaves("[hkey_users\\\\\\a\\]"), ["+hkey_users\\a"]);
    assert_eq!(chaves("[HKEY_USERS\\a\0b]"), ["+HKEY_USERS\\a"]);
    assert!(chaves("[HKCU\\a]\r\n\"x\"=-").is_empty());
    assert_eq!(
        chaves("[-HKEY_USERS\\a]\r\n\"x\"=hex:\\\r\n[HKEY_USERS\\b]"),
        ["-HKEY_USERS\\a", "+HKEY_USERS\\b"]
    );
}

#[test]
fn r9_r10_nomes_e_escapes() {
    assert_eq!(valores("@ = \"x\""), [":1:78000000"]);
    assert_eq!(valores(r#""a\\\"b"=-"#), [r#"-a\"b"#]);
    assert_eq!(valores("\"a\0b\"=-"), ["-a"]);
    assert!(valores(r#""a"="1\n""#).is_empty());
}

#[test]
fn r11_aspas_sem_fim() {
    assert_eq!(valores("\"a\"=\"x\r\n\"b\"=-"), ["-b"]);
    assert_eq!(valores("\"a\"=\"x\n\"b\"=-\n\"c\"=-"), ["-c"]);
}

#[test]
fn r12_r13_tipos() {
    assert_eq!(valores("\"a\"=dword:FfAa"), ["a:4:aaff0000"]);
    assert_eq!(valores("\"a\"=hex:1, 02 ,3,"), ["a:3:010203"]);
    assert_eq!(valores("\"a\"=hex(ffff0001):aa"), ["a:4294901761:aa"]);
    for ruim in [
        "dword:",
        "dword:123456789",
        "dword:1x",
        "DWORD:1",
        "HEX:01",
        "hex:0102",
        "hex:1,,2",
        "hex:zz",
    ] {
        assert!(valores(&format!("\"a\"={ruim}")).is_empty(), "{ruim}");
    }
}

#[test]
fn r14_r15_continuacao_e_comentario() {
    assert_eq!(
        valores("\"a\"=hex:01,\\\r\n\r\n ; nota\r\n  02 ; fim"),
        ["a:3:0102"]
    );
    assert!(valores("\"a\"=hex:01,\\\r\n  \\\r\n  02").is_empty());
    assert_eq!(valores("\"a\"=- ; ok\r\n\"b\"=- x"), ["-a"]);
}

#[test]
fn r16_terminador() {
    for (entrada, saida) in [
        ("hex(1):41,00", "1:41000000"),
        ("hex(7):41,00", "7:41000000"),
        ("hex(2):41,00,00,00", "2:41000000"),
        ("hex(2):41,00,42", "2:410042"),
        ("hex(1):", "1:"),
        ("hex(b):41,00", "11:4100"),
    ] {
        assert_eq!(valores(&format!("\"a\"={entrada}")), [format!("a:{saida}")]);
    }
}

#[test]
fn r17_formato_antigo() {
    let antigo = |c| valores_em("REGEDIT4", c);
    assert_eq!(antigo("\"a\"=hex(2):41,e9"), ["a:2:4100e9000000"]);
    assert_eq!(antigo("\"a\"=hex(1):41,42"), ["a:1:41420000"]);
    assert_eq!(antigo("\"あ\"=hex(7):41"), ["?:7:41000000"]);
    assert_eq!(antigo("\"あ\"=hex:41"), ["あ:3:41"]);
}

#[test]
fn r17_outras_paginas() {
    let ver = |pagina, corpo: &str| {
        let t = format!("REGEDIT4\r\n[HKEY_USERS\\T]\r\n{corpo}");
        let mut ops = ler(&utf16(&t), &PaginaWindows::nova(pagina).unwrap()).unwrap();
        match ops.pop() {
            Some(Operacao::Gravar { nome, dados, .. }) => {
                let dados: Vec<u16> = dados
                    .as_chunks()
                    .0
                    .iter()
                    .map(|b| u16::from_le_bytes(*b))
                    .collect();
                (
                    String::from_utf16_lossy(&nome),
                    String::from_utf16_lossy(&dados),
                )
            }
            outra => panic!("{outra:?}"),
        }
    };
    let par = |a: &str, b: &str| (a.to_string(), b.to_string());
    // Letra que a página não tem vira a mais parecida, se houver.
    assert_eq!(ver(1252, "\"Āあ\"=hex(2):80"), par("A?", "€\0"));
    // Sequência dupla, e uma cortada pelo zero.
    assert_eq!(
        ver(932, "\"あé\"=hex(2):82,a0,41,82,00"),
        par("あe", "あA・\0")
    );
    assert_eq!(ver(1251, "\"é\"=hex(7):c6"), par("e", "Ж\0"));
    assert!(PaginaWindows::nova(12345).is_none() && PaginaWindows::nova(65001).is_none());
    // O arquivo sem marca também é lido pela página.
    let ops = ler(
        b"REGEDIT4\n[HKEY_USERS\\\x82\xa0]",
        &PaginaWindows::nova(932).unwrap(),
    );
    let chave = "HKEY_USERS\\あ".encode_utf16().collect();
    assert_eq!(ops.unwrap(), [Operacao::AbrirChave(chave)]);
}

fn u(t: &str) -> Vec<u16> {
    t.encode_utf16().collect()
}

fn valor(nome: &str, tipo: u32, dados: &[u8]) -> Operacao {
    Operacao::Gravar {
        nome: u(nome),
        tipo,
        dados: dados.to_vec(),
    }
}

fn largo(t: &str) -> Vec<u8> {
    t.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

/// O texto gravado, sem o cabeçalho.
fn gravado(ops: &[Operacao]) -> String {
    let b = gravar(ops);
    let t: Vec<u16> = b
        .as_chunks()
        .0
        .iter()
        .map(|b| u16::from_le_bytes(*b))
        .collect();
    let t = String::from_utf16_lossy(&t);
    t.strip_prefix(&format!("\u{FEFF}{V5}\r\n"))
        .unwrap()
        .to_string()
}

/// Saída observada no `reg export`.
#[test]
fn r18_r19_estrutura_e_valores() {
    let ops = [
        Operacao::AbrirChave(u("HKEY_USERS\\a")),
        valor("", 1, &largo("x\0")),
        valor("q\"\\", 1, &largo("a\nb\0c")),
        valor("i", 1, b"a\0b"),
        valor("d", 4, &[0x2A, 0, 0, 0]),
        valor("d2", 4, &[0x2A, 0]),
        valor("b", 3, &[]),
        valor("t", 0xFFFF_0001, &[1, 2]),
        Operacao::ApagarValor(u("v")),
        Operacao::AbrirChave(u("HKEY_USERS\\b")),
        Operacao::ApagarChave(u("HKEY_USERS\\c")),
    ];
    let esperado = [
        "",
        "[HKEY_USERS\\a]",
        "@=\"x\"",
        r#""q\"\\"="a"#,
        "b\"",
        "\"i\"=\"ab\"",
        "\"d\"=dword:0000002a",
        "\"d2\"=hex(4):2a,00",
        "\"b\"=hex:",
        "\"t\"=hex(ffff0001):01,02",
        "\"v\"=-",
        "",
        "[HKEY_USERS\\b]",
        "",
        "[-HKEY_USERS\\c]",
        "",
        "",
    ];
    assert_eq!(gravado(&ops), esperado.join("\r\n"));
}

#[test]
fn r20_quebra_de_linha() {
    let bytes_na_primeira = |nome: &str| {
        let t = gravado(&[valor(nome, 3, &[0; 60])]);
        let (linha, resto) = t.split_once("\\\r\n").unwrap();
        // Nas seguintes cabem sempre 25.
        assert_eq!(
            resto.split("\\\r\n").next().unwrap(),
            format!("  {}", "00,".repeat(25))
        );
        linha.matches("00,").count()
    };
    for (nome, n) in [
        ("x".to_string(), 23),
        ("x".repeat(10), 20),
        ("x".repeat(60), 4),
        ("x".repeat(90), 1),
        ("\"".repeat(20), 10),
        ("\n".repeat(20), 24),
    ] {
        assert_eq!(bytes_na_primeira(&nome), n, "{nome:?}");
    }
    // O último byte nunca deixa a barra sobrando.
    assert!(!gravado(&[valor("x", 3, &[0; 23])]).contains("\\"));
}

#[test]
fn r21_ler_o_que_gravou() {
    let ops = vec![
        Operacao::AbrirChave(u("HKEY_USERS\\a]b")),
        valor("q\"\\日", 1, &largo("é\"\\;\0")),
        valor("", 7, &largo("a\0b\0\0")),
        valor("n", 3, &[7; 200]),
        valor("d", 4, &[1, 2, 3, 4]),
        Operacao::ApagarValor(u("v")),
        Operacao::ApagarChave(u("HKEY_USERS\\c")),
    ];
    assert_eq!(ler(&gravar(&ops), &Latin1).unwrap(), ops);
}

#[test]
fn entrada_corrompida_nao_causa_panico() {
    let base = utf16(&format!(
        "{V5}\r\n[HKEY_CURRENT_USER\\T]\r\n\"a\"=\"x\\\\\"\r\n\"b\"=hex(2):41,00,\\\r\n  42,00\r\n@=dword:1\n[-HKEY_USERS\\x]"
    ));
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    let mut sorteio = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x as usize
    };
    let interessantes = b"\"\\[]=-@;:,()\r\n\0 0aghx\xFF";
    let rodadas = std::env::var("RODADAS")
        .ok()
        .and_then(|r| r.parse().ok())
        .unwrap_or(20_000);
    for _ in 0..rodadas {
        let mut d = base.clone();
        for _ in 0..1 + sorteio() % 6 {
            // Preserva o cabeçalho, senão quase tudo pararia no R2.
            let i = 76 + sorteio() % (d.len() - 76);
            d[i] = interessantes[sorteio() % interessantes.len()];
        }
        d.truncate(d.len() - sorteio() % 40);
        let _ = ler(&d, &Latin1);
    }
}
