//! Testes da spec F01. As amostras são montadas aqui, sem arquivos de terceiros.

use basculante_formatos::lnk::{ler, Atalho, Janela, Raiz};
use basculante_formatos::Erro;

const GUID: [u8; 16] = [1, 0x14, 2, 0, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46];

fn ansi(b: &[u8]) -> String {
    b.iter().map(|b| char::from(*b)).collect()
}

fn abrir(d: &[u8]) -> Result<Atalho, Erro> {
    ler(d, ansi)
}

fn cabecalho(opcoes: u32, janela: u32) -> Vec<u8> {
    let mut d = 0x4Cu32.to_le_bytes().to_vec();
    d.extend(GUID);
    d.extend(opcoes.to_le_bytes());
    d.extend(0x20u32.to_le_bytes());
    for data in [11u64, 22, 33] {
        d.extend(data.to_le_bytes());
    }
    d.extend(339_968u32.to_le_bytes());
    d.extend((-2i32).to_le_bytes());
    d.extend(janela.to_le_bytes());
    d.extend(0x064Bu16.to_le_bytes());
    d.extend([0; 10]);
    assert_eq!(d.len(), 0x4C);
    d
}

fn texto16(d: &mut Vec<u8>, t: &str) {
    let u: Vec<u16> = t.encode_utf16().collect();
    d.extend((u.len() as u16).to_le_bytes());
    d.extend(u.iter().flat_map(|c| c.to_le_bytes()));
}

fn local(base: &[u8], sufixo: &[u8]) -> Vec<u8> {
    let (b, s) = (0x1C, 0x1C + base.len() as u32 + 1);
    let total = s + sufixo.len() as u32 + 1;
    let mut d: Vec<u8> = [total, 0x1C, 1, 0, b, 0, s]
        .iter()
        .flat_map(|n| n.to_le_bytes())
        .collect();
    d.extend(base);
    d.push(0);
    d.extend(sufixo);
    d.push(0);
    d
}

/// Mesma forma do experimento E1: todos os campos presentes.
fn completo() -> Vec<u8> {
    let mut d = cabecalho(0xFF, 3);
    d.extend([3, 0, 9, 8, 7]);
    d.extend(local(b"C:\\pasta\\", b"app.exe"));
    for t in [
        "descrição",
        "..\\app.exe",
        "C:\\",
        "/k echo oi",
        "C:\\i.ico",
    ] {
        texto16(&mut d, t);
    }
    d.extend(12u32.to_le_bytes());
    d.extend(0xDEAD_BEEFu32.to_le_bytes());
    d.extend([1, 2, 3, 4]);
    d.extend([0; 4]);
    d
}

#[test]
fn r1_rejeita_o_que_nao_e_atalho() {
    assert!(abrir(b"").is_err());
    let bom = cabecalho(0, 1);
    assert!(abrir(&bom).is_ok());
    assert!(abrir(&bom[..0x4B]).is_err());
    for posicao in [0, 4] {
        let mut ruim = bom.clone();
        ruim[posicao] ^= 0xFF;
        assert_eq!(abrir(&ruim).unwrap_err().posicao, posicao);
    }
}

#[test]
fn cabecalho_e_modos_de_janela() {
    let a = abrir(&cabecalho(0, 7)).unwrap();
    assert_eq!((a.criacao, a.acesso, a.escrita), (11, 22, 33));
    assert_eq!(
        (a.atributos, a.tamanho_destino, a.indice_icone, a.tecla),
        (0x20, 339_968, -2, 0x064B)
    );
    assert_eq!(a.janela, Janela::Minimizada);
    assert_eq!(abrir(&cabecalho(0, 3)).unwrap().janela, Janela::Maximizada);
    assert_eq!(abrir(&cabecalho(0, 99)).unwrap().janela, Janela::Normal);
}

#[test]
fn r2_a_r7_atalho_completo() {
    let a = abrir(&completo()).unwrap();
    assert_eq!(a.lista_ids.as_deref(), Some(&[9, 8, 7][..]));
    assert_eq!(a.destino_local.as_deref(), Some("C:\\pasta\\app.exe"));
    assert_eq!(a.nome.as_deref(), Some("descrição"));
    assert_eq!(a.caminho_relativo.as_deref(), Some("..\\app.exe"));
    assert_eq!(a.pasta_trabalho.as_deref(), Some("C:\\"));
    assert_eq!(a.argumentos.as_deref(), Some("/k echo oi"));
    assert_eq!(a.local_icone.as_deref(), Some("C:\\i.ico"));
    assert_eq!(a.extras.len(), 1);
    assert_eq!(
        (a.extras[0].assinatura, &a.extras[0].dados[..]),
        (0xDEAD_BEEF, &[1, 2, 3, 4][..])
    );
}

#[test]
fn r4_so_os_textos_presentes() {
    let mut d = cabecalho(1 << 5 | 1 << 7, 1);
    texto16(&mut d, "x");
    let a = abrir(&d).unwrap();
    assert_eq!((a.nome, a.argumentos.as_deref()), (None, Some("x")));
}

#[test]
fn r5_texto_antigo_usa_conversor_de_quem_chama() {
    let mut d = cabecalho(1 << 2, 1);
    d.extend([2, 0, 0xE7, b'a']);
    assert_eq!(abrir(&d).unwrap().nome.as_deref(), Some("ça"));
}

#[test]
fn r8_todo_corte_e_seguro() {
    let d = completo();
    // Antes dos blocos extras (os 16 bytes finais), qualquer corte é erro.
    for n in 0..d.len() - 16 {
        assert!(abrir(&d[..n]).is_err(), "corte em {n}");
    }
    for n in d.len() - 16..d.len() {
        let _ = abrir(&d[..n]);
    }
}

#[test]
fn r8_mutacoes_nao_causam_panico() {
    let base = completo();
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
        .unwrap_or(200_000);
    for _ in 0..rodadas {
        let mut d = base.clone();
        for _ in 0..1 + sorteio() % 6 {
            // Preserva o identificador, senão quase tudo pararia no R1.
            let i = 0x14 + sorteio() % (d.len() - 0x14);
            d[i] = match sorteio() % 4 {
                0 => 0,
                1 => 0xFF,
                _ => sorteio() as u8,
            };
        }
        d.truncate(d.len() - sorteio() % 8);
        let _ = abrir(&d);
    }
}

/// Junta números de 32 bits e um corpo.
fn bloco(numeros: &[u32], corpo: &[u8]) -> Vec<u8> {
    let mut d: Vec<u8> = numeros.iter().flat_map(|n| n.to_le_bytes()).collect();
    d.extend(corpo);
    d
}

fn u16s(t: &str) -> Vec<u8> {
    t.encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect()
}

fn so_local(corpo: &[u8]) -> Atalho {
    let mut d = cabecalho(2, 1);
    d.extend(corpo);
    abrir(&d).unwrap()
}

#[test]
fn r9_destino_de_rede() {
    let rede = |sufixo: &[u8], parte: &[u8]| {
        let s = 0x1C + parte.len() as u32;
        let mut corpo = parte.to_vec();
        corpo.extend(sufixo);
        let total = 0x1C + corpo.len() as u32;
        so_local(&bloco(&[total, 0x1C, 2, 0, 0, 0x1C, s], &corpo))
    };
    // Com letra de unidade e tipo de provedor.
    let parte = bloco(&[0x1F, 3, 0x14, 0x1B, 0x2_0000], b"\\\\s\\p\0\0Z:\0\0");
    let a = rede(b"a\\b.txt\0", &parte);
    assert_eq!(a.destino_local, None);
    let r = a.destino_rede.unwrap();
    assert_eq!(r.compartilhamento, "\\\\s\\p");
    assert_eq!(r.destino, "\\\\s\\p\\a\\b.txt");
    assert_eq!(
        (r.unidade.as_deref(), r.provedor),
        (Some("Z:"), Some(0x2_0000))
    );
    // A barra não se repete; sem as opções, letra e provedor não valem.
    let parte = bloco(&[0x1B, 0, 0x14, 0, 9], b"\\\\s\\p\0\0");
    let r = rede(b"\\x\0", &parte).destino_rede.unwrap();
    assert_eq!(
        (r.destino.as_str(), r.unidade, r.provedor),
        ("\\\\s\\p\\x", None, None)
    );
    // Textos em UTF-16, no nome e no sufixo.
    let mut corpo = b"?\0".to_vec();
    corpo.extend(u16s("\\\\s\\日"));
    let mut corpo = bloco(&[0x1C + corpo.len() as u32, 0, 0x1C, 0, 0, 0x1E, 0], &corpo);
    let s = 0x24 + corpo.len() as u32;
    corpo.extend(b"?\0");
    corpo.extend(u16s("本.txt"));
    let total = 0x24 + corpo.len() as u32;
    let a = so_local(&bloco(&[total, 0x24, 2, 0, 0, 0x24, s, 0, s + 2], &corpo));
    assert_eq!(a.destino_rede.unwrap().destino, "\\\\s\\日\\本.txt");
}

#[test]
fn r9_bloco_de_rede_invalido() {
    let mut d = cabecalho(2, 1);
    d.extend(bloco(&[0x1E, 0x1C, 2, 0, 0, 0x1C, 0x1D], &[0, 0]));
    assert!(abrir(&d).is_err());
}

#[test]
fn r3_uma_barra_entre_base_e_sufixo() {
    for (base, sufixo) in [
        (&b"C:\\a"[..], &b"b"[..]),
        (b"C:\\a\\", b"b"),
        (b"C:\\a\\", b"\\b"),
    ] {
        assert_eq!(
            so_local(&local(base, sufixo)).destino_local.as_deref(),
            Some("C:\\a\\b")
        );
    }
    assert_eq!(
        so_local(&local(b"C:\\a", b"")).destino_local.as_deref(),
        Some("C:\\a")
    );
}

const COMPUTADOR: [u8; 20] = [
    20, 0, 0x1F, 0x50, 0xE0, 0x4F, 0xD0, 0x20, 0xEA, 0x3A, 0x69, 0x10, 0xA2, 0xD8, 8, 0, 0x2B,
    0x30, 0x30, 0x9D,
];

fn item(corpo: &[u8]) -> Vec<u8> {
    let mut d = (corpo.len() as u16 + 2).to_le_bytes().to_vec();
    d.extend(corpo);
    d
}

fn unidade(t: &[u8]) -> Vec<u8> {
    let mut c = vec![0x2F];
    c.extend(t);
    c.resize(23, 0);
    item(&c)
}

fn arquivo(tipo: u8, curto: &[u8], longo: Option<&str>) -> Vec<u8> {
    let mut c = vec![tipo, 0];
    c.extend([0; 10]);
    c.extend(curto);
    if let Some(longo) = longo {
        let onde = c.len() as u16 + 2;
        let nome = u16s(longo);
        c.extend((0x26 + nome.len() as u16 + 2).to_le_bytes());
        c.extend([7, 0, 4, 0, 0xEF, 0xBE]);
        c.extend([0; 8]);
        c.extend([0x26, 0]);
        c.extend([0; 0x14]);
        c.extend(nome);
        c.extend(onde.to_le_bytes());
    }
    item(&c)
}

fn com_ids(itens: &[&[u8]]) -> Atalho {
    let lista = itens.concat();
    let mut d = cabecalho(1, 1);
    d.extend((lista.len() as u16 + 2).to_le_bytes());
    d.extend(lista);
    d.extend([0, 0]);
    abrir(&d).unwrap()
}

fn caminho(itens: &[&[u8]]) -> Option<String> {
    let d = com_ids(itens).destino_ids?;
    assert_eq!(d.raiz, Raiz::Nenhuma);
    Some(d.caminho)
}

#[test]
fn r12_r13_lista_com_unidade() {
    let (c, pasta) = (
        unidade(b"C:\\"),
        arquivo(0x31, b"CURTO~1\0", Some("pasta comprida")),
    );
    let fim = arquivo(0x32, b"a.txt\0", None);
    assert_eq!(
        caminho(&[&COMPUTADOR, &c, &pasta, &fim]).as_deref(),
        Some("C:\\pasta comprida\\a.txt")
    );
    // Nome curto em UTF-16.
    let largo = arquivo(0x36, &u16s("ação"), None);
    assert_eq!(
        caminho(&[&COMPUTADOR, &c, &largo]).as_deref(),
        Some("C:\\ação")
    );
    // O último item não pode estar dentro de um arquivo; unidade sem computador, nome longo demais e tipo desconhecido.
    assert_eq!(com_ids(&[&COMPUTADOR, &c, &fim, &fim]).destino_ids, None);
    assert_eq!(com_ids(&[&c, &fim]).destino_ids, None);
    assert_eq!(
        com_ids(&[&COMPUTADOR, &unidade(b"C:\\x")]).destino_ids,
        None
    );
    assert_eq!(
        com_ids(&[&COMPUTADOR, &c, &item(&[0x71; 30])]).destino_ids,
        None
    );
}

#[test]
fn r11_r12_lista_de_rede() {
    let mut raiz = COMPUTADOR;
    raiz[4..].copy_from_slice(&[
        0x0D, 0x1A, 0x2C, 0xF0, 0x21, 0xBE, 0x50, 0x43, 0x88, 0xB0, 0x73, 0x67, 0xFC, 0x96, 0xEF,
        0x3C,
    ]);
    let servidor = item(&[0, 0, 2, 0, 0xBB, 0xAF, 0x93, 0x3B, 0, 0]);
    let simples = item(b"\xC3\0\x05\\\\s\\p\0\0\0");
    let fim = arquivo(0x32, b"a\0", None);
    assert_eq!(
        caminho(&[&raiz, &servidor, &simples, &fim]).as_deref(),
        Some("\\\\s\\p\\a")
    );
    let mut largo = b"\xC3\0\xD5\\\\s\\?\0desc\0com\0".to_vec();
    largo.extend(u16s("\\\\s\\日"));
    // Falta o fim das outras cópias.
    assert_eq!(
        com_ids(&[&raiz, &servidor, &item(&largo)]).destino_ids,
        None
    );
    largo.extend(u16s("desc"));
    largo.extend(u16s("com"));
    largo.extend([2, 0]);
    assert_eq!(
        caminho(&[&raiz, &servidor, &item(&largo)]).as_deref(),
        Some("\\\\s\\日")
    );
    assert_eq!(com_ids(&[&raiz, &servidor]).destino_ids, None);
    assert_eq!(com_ids(&[&raiz, &simples]).destino_ids, None);
}

#[test]
fn r11_r14_lista_que_parte_de_outra_pasta() {
    let mut raiz = COMPUTADOR;
    raiz[4..].fill(7);
    let mut c = b"\x74\0\x18\0CFSF\x12\0\x31\0".to_vec();
    c.extend([0; 10]);
    c.extend(b"abc\0\0\0");
    let guids = [
        0x74, 0x1A, 0x59, 0x5E, 0x96, 0xDF, 0xD3, 0x48, 0x8D, 0x67, 0x17, 0x33, 0xBC, 0xEE, 0x28,
        0xBA, 0xC5, 0xCD, 0xFA, 0xDF, 0x9F, 0x67, 0x56, 0x41, 0x89, 0x47, 0xC5, 0xC7, 0x6B, 0xC0,
        0xB6, 0x7F,
    ];
    c.extend(guids);
    c.extend([0, 0]);
    let a = com_ids(&[&raiz, &item(&c), &arquivo(0x32, b"x\0", None)]);
    let d = a.destino_ids.clone().unwrap();
    assert_eq!(
        (d.raiz, d.caminho.as_str()),
        (Raiz::Pasta([7; 16]), "abc\\x")
    );
    assert_eq!(
        a.destino(|r| (*r == Raiz::Pasta([7; 16])).then(|| "D:\\eu".into())),
        Some("D:\\eu\\abc\\x".into())
    );
    assert_eq!(a.destino(|_| None), None);
    let a = com_ids(&[&arquivo(0x32, b"x\0", None)]);
    assert_eq!(a.destino_ids.unwrap().raiz, Raiz::AreaDeTrabalho);
    let a = com_ids(&[&arquivo(0x3A, b"x\0", None)]);
    assert_eq!(a.destino_ids.unwrap().raiz, Raiz::AreaDeTrabalhoComum);
    // Ali cada pasta é conferida, até um item com o bit 0x80.
    let (ruim, fim) = (arquivo(0x31, b"a?\0", None), arquivo(0x32, b"x\0", None));
    let ligacao = arquivo(0xB1, b"b\0", None);
    assert_eq!(com_ids(&[&ruim, &fim]).destino_ids, None);
    assert!(com_ids(&[&ligacao, &ruim, &fim]).destino_ids.is_some());
}

#[test]
fn r13_nome_longo_invalido_usa_o_curto() {
    let longo = arquivo(0x31, b"curto\0", Some("longo"));
    let c = unidade(b"C:\\");
    let ver = |i: &[u8]| caminho(&[&COMPUTADOR, &c, i]).unwrap();
    assert_eq!(ver(&longo), "C:\\longo");
    // O bloco começa em 20: versão, assinatura, posição do nome e as outras duas posições.
    let bloco = usize::from(longo[longo.len() - 2]);
    for (onde, valor) in [(2, 2), (4, 5), (16, 0x24), (16, 0xFF), (18, 2), (36, 0xFF)] {
        let mut i = longo.clone();
        i[bloco + onde] = valor;
        assert_eq!(ver(&i), "C:\\curto", "byte {onde}");
    }
}

#[test]
fn r10_destino_com_variaveis() {
    let montar = |opcoes, sobra: usize| {
        let mut d = cabecalho(opcoes, 1);
        let mut corpo = b"C:\\outro".to_vec();
        corpo.resize(260, 0);
        corpo.extend(u16s("%windir%\\x"));
        corpo.resize(780 + sobra, 0);
        d.extend(bloco(&[788 + sobra as u32, 0xA000_0001], &corpo));
        d.extend([0; 4]);
        abrir(&d).unwrap()
    };
    let a = montar(1 << 9, 0);
    assert_eq!(a.destino_ambiente.as_deref(), Some("%windir%\\x"));
    assert_eq!(a.destino(|_| None).as_deref(), Some("%windir%\\x"));
    // Sem a opção ou com outro tamanho, o bloco não vale.
    assert_eq!(montar(0, 0).destino_ambiente, None);
    assert_eq!(montar(1 << 9, 8).destino_ambiente, None);
}
