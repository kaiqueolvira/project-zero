//! Testes da spec F03 para ícones, cursores, diálogos, menus e teclas. Os modelos são montados aqui.
//! As regras que a documentação não traz foram observadas por `testes/diferencial/telas_windows.py`.

mod apoio;

use basculante_formatos::recursos::{aceleradores, dialogo, icone, menu, Identificador};

fn u16s(valores: &[u16]) -> Vec<u8> {
    valores.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn u32s(valores: &[u32]) -> Vec<u8> {
    valores.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn texto(t: &str) -> Vec<u8> {
    t.encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect()
}

fn alinhar(d: &mut Vec<u8>) {
    d.resize(d.len().next_multiple_of(4), 0);
}

fn s(t: &[u16]) -> String {
    String::from_utf16_lossy(t)
}

#[test]
fn r9_grupos_de_icones_e_cursores() {
    let mut d = u16s(&[0, 1, 2]);
    d.extend([0, 48, 16, 0]);
    d.extend(u16s(&[1, 4, 1000, 0, 7]));
    d.extend(u16s(&[0x2020, 0, 1, 32, 5, 0, 8]));
    let g = icone::grupo(&d).unwrap();
    assert!(!g.cursor);
    let o = g.opcoes[0];
    assert_eq!((o.largura, o.altura, o.cores), (256, 48, 16));
    assert_eq!((o.planos, o.bits, o.tamanho, o.numero), (1, 4, 1000, 7));
    assert_eq!((g.opcoes[1].largura, g.opcoes[1].numero), (32, 8));
    // Quantidade maior que os dados: ficam as entradas inteiras.
    d.truncate(d.len() - 1);
    assert_eq!(icone::grupo(&d).unwrap().opcoes.len(), 1);

    let cursor = u16s(&[0, 2, 1, 32, 64, 1, 1, 308, 0, 3]);
    let g = icone::grupo(&cursor).unwrap();
    assert!(g.cursor);
    assert_eq!((g.opcoes[0].largura, g.opcoes[0].altura), (32, 64));
    assert!(icone::grupo(&u16s(&[0, 3, 0])).is_err());
    assert!(icone::grupo(&[0; 5]).is_err());
}

/// Imagem com cabeçalho de 40 bytes; a altura é só a da figura.
fn mapa(largura: u32, altura: u32, bits: u32, usadas: u32, resto: &[u8]) -> Vec<u8> {
    let mut d = u32s(&[
        40,
        largura,
        altura * 2,
        bits << 16 | 1,
        0,
        0,
        0,
        0,
        usadas,
        0,
    ]);
    d.extend(resto);
    d
}

#[test]
fn r10_imagens_de_cada_profundidade() {
    // Duas linhas, guardadas de baixo para cima; a máscara cobre o primeiro ponto da linha de cima.
    let mascara = [0, 0, 0, 0, 0x80, 0, 0, 0];
    let casos: [(u32, Vec<u8>, [u32; 2]); 5] = [
        (
            1,
            [&u32s(&[0x11, 0x22])[..], &[0, 0, 0, 0, 0x40, 0, 0, 0]].concat(),
            [0x11, 0x22],
        ),
        (
            4,
            [&u32s(&[0x11; 16])[..], &[0, 0, 0, 0, 0x10, 0, 0, 0]].concat(),
            [0x11, 0x11],
        ),
        (
            16,
            u16s(&[0, 0, 0x7C00, 0x001F]),
            [0x00FF_0000, 0x0000_00FF],
        ),
        (
            24,
            vec![0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 0, 0],
            [0x0003_0201, 0x0006_0504],
        ),
        (32, u32s(&[0, 0, 0x8001_0203, 7]), [0x8001_0203, 7]),
    ];
    for (bits, dados, esperado) in casos {
        let d = mapa(2, 2, bits, 0, &[&dados[..], &mascara].concat());
        let i = icone::imagem(&d, false).unwrap();
        assert_eq!((i.largura, i.altura, i.bits), (2, 2, bits as u16));
        assert_eq!(i.pontos[..2], esperado, "{bits} bits");
        assert_eq!(i.mascara, [true, false, false, false], "{bits} bits");
        // Sem a máscara, tudo é opaco.
        let i = icone::imagem(&d[..d.len() - 8], false).unwrap();
        assert_eq!(i.mascara, [false; 4]);
        assert!(icone::imagem(&d[..d.len() - 9], false).is_err());
    }
}

#[test]
fn r10_paleta_curta_e_cursor() {
    let pontos = [0x01, 0, 0, 0, 0xC0, 0, 0, 0];
    let d = mapa(2, 1, 4, 1, &[&u32s(&[0xAA_BBCC])[..], &pontos].concat());
    let i = icone::imagem(&d, false).unwrap();
    // Índice fora da paleta é preto, e com uma cor só a máscara não vale.
    assert_eq!(
        (&i.pontos[..], &i.mascara[..]),
        (&[0xAA_BBCC, 0][..], &[false; 2][..])
    );
    assert!(icone::imagem(&mapa(2, 1, 4, 17, &[0; 200]), false).is_err());

    let cursor = [&u16s(&[3, 0xFFFF])[..], &d].concat();
    let i = icone::imagem(&cursor, true).unwrap();
    assert_eq!((i.foco, i.largura), (Some((3, -1)), 2));

    for (posicao, valor) in [(0, 12), (4, 0), (4, 1 << 20), (14, 5), (16, 1)] {
        let mut ruim = d.clone();
        ruim[posicao..posicao + 2].copy_from_slice(&(valor as u16).to_le_bytes());
        if valor > 0xFFFF {
            ruim[posicao + 2] = (valor >> 16) as u8;
        }
        assert!(icone::imagem(&ruim, false).is_err(), "posição {posicao}");
    }
}

/// PNG com os dados sem compactação. As somas ficam zeradas: não são conferidas.
fn png(
    largura: u8,
    altura: u8,
    formato: [u8; 5],
    extras: &[(&[u8; 4], &[u8])],
    linhas: &[u8],
) -> Vec<u8> {
    let mut d = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
    let mut bloco = |tipo: &[u8; 4], dados: &[u8]| {
        d.extend((dados.len() as u32).to_be_bytes());
        d.extend(tipo);
        d.extend(dados);
        d.extend([0; 4]);
    };
    let mut cabecalho = vec![0, 0, 0, largura, 0, 0, 0, altura];
    cabecalho.extend(formato);
    bloco(b"IHDR", &cabecalho);
    for (tipo, dados) in extras {
        bloco(tipo, dados);
    }
    let tamanho = linhas.len() as u16;
    let mut z = vec![0x78, 1, 1];
    z.extend(tamanho.to_le_bytes());
    z.extend((!tamanho).to_le_bytes());
    z.extend(linhas);
    let (a, b) = z.split_at(5);
    bloco(b"IDAT", a);
    bloco(b"IDAT", b);
    bloco(b"IEND", &[]);
    d
}

fn pontos(d: &[u8]) -> Vec<u32> {
    icone::imagem(d, false).unwrap().pontos
}

#[test]
fn r11_png_cores_e_filtros() {
    let rgba = [8, 6, 0, 0, 0];
    // Uma linha para cada filtro; todas valem o mesmo depois de desfeitas.
    let d = png(
        2,
        5,
        rgba,
        &[],
        &[
            0, 8, 6, 4, 9, 8, 6, 4, 9, //
            1, 8, 6, 4, 9, 0, 0, 0, 0, //
            2, 0, 0, 0, 0, 0, 0, 0, 0, //
            3, 4, 3, 2, 5, 0, 0, 0, 0, //
            4, 0, 0, 0, 0, 0, 0, 0, 0,
        ],
    );
    assert_eq!(pontos(&d), [0x0908_0604; 10]);

    let paleta: [(&[u8; 4], &[u8]); 2] = [(b"PLTE", &[1, 2, 3, 4, 5, 6]), (b"tRNS", &[0])];
    let i = icone::imagem(
        &png(3, 1, [1, 3, 0, 0, 0], &paleta, &[0, 0b0100_0000]),
        false,
    )
    .unwrap();
    assert_eq!(i.pontos, [0x0001_0203, 0xFF04_0506, 0x0001_0203]);
    assert_eq!(i.mascara, [true, false, true]);

    let cinza = png(
        4,
        1,
        [2, 0, 0, 0, 0],
        &[(b"tRNS", &[0, 2])],
        &[0, 0b0001_1011],
    );
    assert_eq!(pontos(&cinza), [0xFF00_0000, 0xFF55_5555, 0, 0xFFFF_FFFF]);
    let cinza_alfa = png(1, 1, [8, 4, 0, 0, 0], &[], &[0, 7, 9]);
    assert_eq!(pontos(&cinza_alfa), [0x0907_0707]);
    let rgb16 = png(1, 1, [16, 2, 0, 0, 0], &[], &[0, 1, 255, 2, 255, 3, 255]);
    assert_eq!(pontos(&rgb16), [0xFF01_0203]);
}

#[test]
fn r11_png_entrelacado() {
    // 3 × 3: passadas 1, 4, 5, 6 e 7 têm pontos; as outras duas são vazias.
    let d = png(
        3,
        3,
        [8, 0, 0, 0, 1],
        &[],
        &[0, 1, 0, 3, 0, 7, 9, 0, 2, 0, 8, 0, 4, 5, 6],
    );
    let tons: Vec<_> = pontos(&d).iter().map(|p| p & 0xFF).collect();
    assert_eq!(tons, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
}

#[test]
fn r11_png_compactado() {
    // Dados feitos pelo zlib do Python, um com o código fixo e outro com código próprio.
    let montar = |z: &[u8], lado: u8| {
        let mut d = png(lado, lado, [8, 0, 0, 0, 0], &[], &[]);
        d.truncate(8 + 25);
        d.extend((z.len() as u32).to_be_bytes());
        d.extend(b"IDAT");
        d.extend(z);
        d
    };
    let fixo = [0x78, 1, 0x63, 0x60, 0xA0, 0x0E, 0, 0, 0, 0x48, 0, 1];
    assert_eq!(pontos(&montar(&fixo, 8)), [0xFF00_0000; 64]);
    assert!(icone::imagem(&montar(&fixo[..4], 8), false).is_err());
    assert!(icone::imagem(&montar(&[0x78, 0x9C, 7], 8), false).is_err());

    let proprio = "78da258f010ec030080241feffe7c2754b16c1439d1c9fef2e670ac5a9c2b613abe2eb159e51\
        ae8d362b5b699fb5f70e11683200b2c44f7fb3333a87e984da5310c133c6eee8632235ca9bb547f83490\
        bba6b2b580cb98a4fefa0098d3ff7a2edb264df21b1fb907175a020b";
    let z: Vec<u8> = (0..proprio.len() / 2)
        .map(|i| u8::from_str_radix(&proprio[i * 2..][..2], 16).unwrap())
        .collect();
    let soma: u32 = pontos(&montar(&z, 16)).iter().map(|p| p & 0xFF).sum();
    assert_eq!(soma, 522);
}

fn item_comum(opcoes: u16, numero: Option<u16>, t: &str) -> Vec<u8> {
    let mut d = u16s(&[opcoes]);
    d.extend(numero.iter().flat_map(|n| n.to_le_bytes()));
    d.extend(texto(t));
    d
}

#[test]
fn r12_menu_comum() {
    let d = [
        // O segundo campo diz quantos bytes pular.
        u16s(&[0, 2, 0xBEEF]),
        item_comum(0x10, None, "&Arquivo"),
        item_comum(8, Some(10), "Abrir\tCtrl+A"),
        item_comum(0, Some(0), ""),
        item_comum(0x81, Some(11), "Sair"),
        item_comum(0x80 | 0x4000, Some(12), "Ajuda"),
    ]
    .concat();
    let m = menu::ler(&d).unwrap();
    assert_eq!(m.itens.len(), 2);
    let sub = &m.itens[0].submenu.as_ref().unwrap().itens;
    let resumo: Vec<_> = sub.iter().map(|i| (i.tipo, i.estado, i.numero)).collect();
    assert_eq!(
        resumo,
        [(0, 8, 10), (menu::TIPO_SEPARADOR, 3, 0), (0, 1, 11)]
    );
    assert_eq!(s(&sub[0].texto), "Abrir\tCtrl+A");
    assert_eq!((m.itens[1].tipo, m.itens[1].numero), (0x4000, 12));
    assert!(m.itens[1].submenu.is_none());
    // Falta o item que encerra a lista de cima.
    assert!(menu::ler(&d[..d.len() - 16]).is_err());
    assert!(menu::ler(&u16s(&[2, 0])).is_err());
}

fn estendido(itens: &[(u32, u32, u32, u16, &str)]) -> Vec<u8> {
    let mut d = u16s(&[1, 4, 77, 0]);
    for (tipo, estado, numero, opcoes, t) in itens {
        alinhar(&mut d);
        d.extend(u32s(&[*tipo, *estado, *numero]));
        d.extend(u16s(&[*opcoes]));
        d.extend(texto(t));
        if opcoes & 1 != 0 {
            alinhar(&mut d);
            d.extend(u32s(&[55]));
        }
    }
    d
}

#[test]
fn r13_menu_estendido() {
    let m = menu::ler(&estendido(&[
        (0, 0x1000, 1 << 20, 1, "a"),
        (0x200, 8, 6, 0x80, "bc"),
        (0x800, 0, 7, 0x80, ""),
    ]))
    .unwrap();
    assert_eq!((m.ajuda, m.itens.len()), (77, 2));
    let i = &m.itens[0];
    assert_eq!(
        (i.numero, i.estado, s(&i.texto)),
        (1 << 20, 0x1000, "a".into())
    );
    let sub = i.submenu.as_ref().unwrap();
    assert_eq!(
        (sub.ajuda, sub.itens[0].tipo, sub.itens[0].numero),
        (55, 0x200, 6)
    );

    // O que o Windows recusa: tipo, estado e opções desconhecidos, e dois itens padrão juntos.
    for ruim in [
        (1, 0, 1, 0x80, "a"),
        (0, 4, 1, 0x80, "a"),
        (0, 0, 1, 0x90, "a"),
    ] {
        assert!(menu::ler(&estendido(&[ruim])).is_err());
    }
    let padrao = |opcoes| (0, 0x1000, 1, opcoes, "a");
    assert!(menu::ler(&estendido(&[padrao(0), padrao(0x80)])).is_err());
    assert!(menu::ler(&estendido(&[padrao(0x81), padrao(0x80)])).is_ok());
}

#[test]
fn r14_ajustes_do_tipo_de_item() {
    let tipos =
        |d: &[u8]| -> Vec<u32> { menu::ler(d).unwrap().itens.iter().map(|i| i.tipo).collect() };
    let e = |tipo, opcoes, t| (tipo, 0, 1, opcoes, t);
    assert_eq!(
        tipos(&estendido(&[
            e(4, 0, "a"),
            e(0x100, 0, ""),
            e(0x200, 0, ""),
            e(0xA00, 0x80, "")
        ])),
        [0x4000, 0x100, 0x800, 0xA00]
    );
    // Da direita para a esquerda: no estendido alcança o menu todo; no comum, só o próprio item.
    assert_eq!(
        tipos(&estendido(&[
            e(0, 0, "a"),
            e(0x2000, 0, "b"),
            e(0, 0x80, "c")
        ])),
        [0x2000, 0x6000, 0x6000]
    );
    let comum = [
        u16s(&[0, 0]),
        item_comum(0x2010, None, "a"),
        item_comum(0x80, Some(1), "b"),
        item_comum(0x80, Some(2), "c"),
    ]
    .concat();
    assert_eq!(tipos(&comum), [0x6000, 0]);
    let m = menu::ler(&comum).unwrap();
    assert_eq!(m.itens[0].submenu.as_ref().unwrap().itens[0].tipo, 0x6000);
}

#[test]
fn r13_menu_fundo_demais_e_erro() {
    let mut d = u16s(&[0, 0]);
    for _ in 0..100_000 {
        d.extend(item_comum(0x90, None, "a"));
    }
    assert!(menu::ler(&d).is_err());
}

#[test]
fn r15_teclas() {
    let d = u16s(&[1 | 8, 0x70, 100, 0, 0x80 | 0x10, 0x61, 101, 0, 5]);
    let t = aceleradores::ler(&d).unwrap();
    assert_eq!(t.len(), 2);
    assert_eq!((t[0].opcoes, t[0].tecla, t[0].comando), (9, 0x70, 100));
    assert_eq!((t[1].opcoes, t[1].tecla, t[1].comando), (0x10, 0x61, 101));
    assert!(aceleradores::ler(&[]).unwrap().is_empty());
}

fn dialogo_comum() -> Vec<u8> {
    let mut d = u32s(&[0x80C0_0040, 1]);
    d.extend(u16s(&[2, 1, 0xFFFF, 200, 100]));
    d.extend(u16s(&[0xFFFF, 5]));
    d.extend(texto("Classe"));
    d.extend(texto("Título"));
    d.extend(u16s(&[8]));
    d.extend(texto("Fonte"));
    alinhar(&mut d);
    d.extend(u32s(&[0x5000_0000, 0]));
    d.extend(u16s(&[7, 8, 50, 14, 1, 0xFFFF, 0x80]));
    d.extend(texto("OK"));
    // Três bytes de dados: o próximo controle começa no múltiplo de quatro seguinte.
    d.extend([3, 0, 0xA, 0xB, 0xC]);
    alinhar(&mut d);
    d.extend(u32s(&[0x5000_0003, 0]));
    d.extend(u16s(&[1, 2, 3, 4, 0xFFFF]));
    d.extend(texto("Outra"));
    d.extend(u16s(&[0xFFFF, 32512, 0]));
    d
}

#[test]
fn r16_dialogo_comum() {
    let d = dialogo::ler(&dialogo_comum()).unwrap();
    assert!(!d.estendido);
    assert_eq!((d.estilo, d.estilo_estendido, d.ajuda), (0x80C0_0040, 1, 0));
    let a = d.area;
    assert_eq!((a.x, a.y, a.largura, a.altura), (1, -1, 200, 100));
    assert_eq!(d.menu, Some(Identificador::Numero(5)));
    assert_eq!(
        d.classe,
        Some(Identificador::Texto("Classe".encode_utf16().collect()))
    );
    assert_eq!(s(&d.titulo), "Título");
    let f = d.fonte.unwrap();
    assert_eq!(
        (f.pontos, f.detalhes, s(&f.nome)),
        (8, None, "Fonte".into())
    );
    let [um, dois] = &d.controles[..] else {
        panic!()
    };
    assert_eq!(
        (um.numero, &um.classe, &um.dados[..]),
        (1, &Identificador::Numero(0x80), &[10, 11, 12][..])
    );
    assert_eq!(
        um.titulo,
        Identificador::Texto("OK".encode_utf16().collect())
    );
    assert_eq!(
        (dois.numero, &dois.titulo),
        (0xFFFF, &Identificador::Numero(32512))
    );
}

#[test]
fn r17_dialogo_estendido() {
    let mut m = u16s(&[1, 0xFFFF]);
    m.extend(u32s(&[9, 0x100, 0x48]));
    m.extend(u16s(&[1, 0, 0, 10, 20, 0, 0, 0, 9, 700]));
    m.extend([1, 128]);
    m.extend(texto("F"));
    alinhar(&mut m);
    m.extend(u32s(&[4, 0x200, 0x5000_0000]));
    m.extend(u16s(&[1, 2, 3, 4]));
    m.extend(u32s(&[0xFFFF_FFFF]));
    m.extend(u16s(&[0xFFFF, 0x82, 0, 2, 0x0102]));
    let d = dialogo::ler(&m).unwrap();
    assert!(d.estendido);
    assert_eq!((d.ajuda, d.estilo_estendido, d.estilo), (9, 0x100, 0x48));
    assert_eq!((d.menu, d.classe, d.titulo.len()), (None, None, 0));
    let f = d.fonte.unwrap();
    assert_eq!((f.pontos, f.detalhes), (9, Some((700, 1, 128))));
    let c = &d.controles[0];
    assert_eq!(
        (c.ajuda, c.estilo_estendido, c.estilo),
        (4, 0x200, 0x5000_0000)
    );
    assert_eq!((c.numero, &c.dados[..]), (u32::MAX, &[2, 1][..]));
    m[0] = 2;
    assert!(dialogo::ler(&m).is_err());
}

#[test]
fn entrada_corrompida_nao_causa_panico() {
    let icone_4 = mapa(3, 3, 4, 0, &[0x5A; 100]);
    let foto = png(
        3,
        3,
        [8, 0, 0, 0, 1],
        &[],
        &[0, 1, 0, 3, 0, 7, 9, 0, 2, 0, 8, 0, 4, 5, 6],
    );
    for base in [icone_4, foto] {
        apoio::corromper(&base, 0, |d| {
            let _ = (
                icone::imagem(d, false),
                icone::imagem(d, true),
                icone::grupo(d),
            );
        });
    }
    let m = estendido(&[
        (0, 0, 1, 1, "a"),
        (0, 0, 6, 0x80, "bc"),
        (0x800, 0, 7, 0x80, ""),
    ]);
    apoio::corromper(&m, 0, |d| _ = menu::ler(d));
    apoio::corromper(&dialogo_comum(), 0, |d| {
        let _ = (dialogo::ler(d), aceleradores::ler(d));
    });
}
