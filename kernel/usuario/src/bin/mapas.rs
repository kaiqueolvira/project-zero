//! Seções ligadas a arquivos: as respostas são as medidas no Windows (spec K03, R12 a R15).
#![no_std]
#![no_main]

use basculante_usuario::*;

const TUDO: u32 = LEITURA | ESCRITA;
const EXECUTAR: u32 = 0x2000_0000;
const NOME: &str = "\\x.bin";

/// Código do Windows, também para as falhas de memória.
fn erro(r: i64) -> u32 {
    match r {
        -14 => 487,
        -17 => 1132,
        r => erro_de_arquivo(r),
    }
}

fn abrir(acesso: u32, disposicao: u32) -> i64 {
    let h = abrir_arquivo(NOME, acesso, COMPARTILHA_TUDO, disposicao, 0);
    if h < 0 { h } else { h & 0xffff_ffff }
}

fn novo(n: usize) -> i64 {
    let h = abrir(TUDO, CRIAR_SEMPRE);
    assert!(h > 0, "criar: {}", erro(h));
    let mut b = [0; 5000];
    b.iter_mut().enumerate().for_each(|(i, b)| *b = (i % 251) as u8);
    assert_eq!(gravar_arquivo(h, &b[..n], 0), n as i64);
    h
}

fn secao(h: i64, protecao: u32, n: u64) -> i64 {
    let r = secao_de_arquivo(h, "", n, protecao);
    if r < 0 { r } else { r & 0xffff_ffff }
}

fn visao(m: i64, acesso: u32) -> *mut u8 {
    let v = mapear(m, acesso, 0, 0, 0);
    assert!(v > 0, "visão: {v}");
    v as *mut u8
}

fn ler(v: *mut u8, i: usize) -> u8 {
    // SAFETY: quem chama só passa posições dentro de uma visão que pode ler.
    unsafe { v.add(i).read_volatile() }
}
fn por(v: *mut u8, i: usize, b: u8) {
    // SAFETY: como acima, em visão que pode gravar.
    unsafe { v.add(i).write_volatile(b) }
}
fn no_disco(h: i64, pos: u64) -> Option<u8> {
    let mut b = [0];
    (ler_arquivo(h, &mut b, pos) == 1).then_some(b[0])
}
fn tamanho(h: i64) -> i64 {
    no_arquivo(h, 0, 0)
}
fn mudar_tamanho(h: i64, n: u64) -> u32 {
    erro(no_arquivo(h, 1, n))
}

/// Que proteção cada acesso ao arquivo permite, e o que acontece com o tamanho.
fn acessos() {
    let mut n = 0;
    for acesso in [0, 1, 2, 3, LEITURA, ESCRITA, TUDO, EXECUTAR, LEITURA | EXECUTAR, TUDO | EXECUTAR] {
        for p in [2u32, 4, 8, 0x20, 0x40, 0x80] {
            let le = acesso & 1 != 0 || acesso & LEITURA != 0;
            let grava = acesso & 2 != 0 || acesso & ESCRITA != 0;
            let pode = le && (p & 0x44 == 0 || grava) && (p < 0x10 || acesso & EXECUTAR != 0);
            for t in [0, 4000, 9000] {
                fechar(novo(5000));
                let h = abrir(acesso, ABRIR_EXISTENTE);
                let r = secao(h, p, t);
                let certo = if !pode { 5 } else if t == 9000 && p & 0x44 == 0 { 8 } else { 0 };
                assert_eq!(erro(r), certo, "acesso {acesso:#x}, proteção {p:#x}, tamanho {t}");
                assert_eq!(tamanho(h), if certo == 0 && t == 9000 { 9000 } else { 5000 });
                if r > 0 {
                    for a in [4u32, 2, 1, 0x24, 0x26] {
                        let serve = (a & 2 == 0 || p & 0x44 != 0) && (a & 0x20 == 0 || p >= 0x10);
                        let v = mapear(r, a, 0, 0, 0);
                        assert_eq!(erro(v), if serve { 0 } else { 5 }, "seção {p:#x}, visão {a:#x}");
                        if v > 0 {
                            assert_eq!(ler(v as *mut u8, 100), 100);
                            assert_eq!(desmapear(v as u64), 0);
                        }
                    }
                    fechar(r);
                }
                fechar(h);
                n += 1;
            }
        }
    }
    let h = novo(0);
    assert_eq!([(2, 0), (4, 0), (2, 1), (4, 1)].map(|(p, t)| {
        let r = secao(h, p, t);
        if r > 0 {
            fechar(r);
        }
        erro(r)
    }), [1006, 1006, 8, 0]);
    assert_eq!((tamanho(h), fechar(h)), (1, 0));
    assert_eq!(erro(secao(0x1234, 4, 10)), 6);
    diga!("[mapas] {n} combinações de acesso e proteção certas");
}

/// Visão, leitura comum e gravação comum mostram sempre o mesmo.
fn coerencia() {
    let h = novo(5000);
    let m = secao(h, 4, 0);
    let v = visao(m, 6);
    assert_eq!((ler(v, 5000), ler(v, 8191), consultar(v as u64).unwrap()[3]), (0, 0, 0x2000));
    [(10, 200), (4999, 201), (5000, 202), (6000, 203)].iter().for_each(|(i, b)| por(v, *i, *b));
    assert_eq!((no_disco(h, 10), no_disco(h, 4999), no_disco(h, 5000), tamanho(h)), (Some(200), Some(201), None, 5000));
    // Depois de guardada, uma nova mudança ainda é percebida.
    por(v, 10, 199);
    assert_eq!(no_disco(h, 10), Some(199));
    assert_eq!(gravar_arquivo(h, &[77, 78], 20), 2);
    assert_eq!((ler(v, 20), ler(v, 21), ler(v, 10)), (77, 78, 199));
    // O que estava depois do fim aparece quando o arquivo cresce.
    assert_eq!((gravar_arquivo(h, &[9], 5500), tamanho(h)), (1, 5501));
    assert_eq!((ler(v, 5000), ler(v, 5500), ler(v, 6000)), (202, 9, 203));
    assert_eq!((no_disco(h, 5000), no_disco(h, 5499), no_disco(h, 5500)), (Some(202), Some(0), Some(9)));
    assert_eq!((mudar_tamanho(h, 20_000), no_disco(h, 6000)), (0, Some(203)));
    for n in [19_999, 8192, 5000, 100, 0] {
        assert_eq!((mudar_tamanho(h, n), tamanho(h)), (1224, 20_000));
    }
    let e = v as u64;
    assert_eq!([(e, 0), (e, 10_000), (e + 5, 1), (e + 0x10_0000, 1)].map(|(e, n)| erro(guardar_visao(e, n))), [0, 487, 0, 487]);
    let meu = 0u8;
    assert_eq!(erro(guardar_visao(&raw const meu as u64, 1)), 487);
    assert_eq!((erro(abrir(TUDO, CRIAR_SEMPRE)), erro(abrir(TUDO, 5))), (1224, 1224));
    // Outro nome e nenhum nome não atrapalham.
    assert_eq!((mover(NOME, "\\y.bin", true), no_caminho(0, "\\y.bin", 0)), (0, 0));
    assert_eq!(erro(mover("\\y.bin", NOME, true)), 2);
    fechar(m);
    assert_eq!(mudar_tamanho(h, 100), 1224);
    por(v, 30, 99);
    assert_eq!((no_disco(h, 30), desmapear(e), fechar(h)), (Some(99), 0, 0));

    // Só a seção, sem visão.
    let h = novo(5000);
    let m = secao(h, 2, 0);
    assert_eq!([100, 9000, 6000].map(|n| mudar_tamanho(h, n)), [1224, 0, 1224]);
    assert_eq!((fechar(m), mudar_tamanho(h, 100), fechar(h)), (0, 0, 0));
}

/// Cópia ao gravar, seção menor que o arquivo e duas seções do mesmo arquivo.
fn variantes() {
    let h = novo(5000);
    let m = secao(h, 8, 0);
    let v = visao(m, 1);
    assert_eq!(ler(v, 1), 1);
    por(v, 0, 250);
    assert_eq!(no_disco(h, 0), Some(0));
    gravar_arquivo(h, &[60], 0);
    gravar_arquivo(h, &[61], 4096);
    assert_eq!((ler(v, 0), ler(v, 4096), guardar_visao(v as u64, 0), no_disco(h, 0)), (250, 61, 0, Some(60)));
    assert_eq!((desmapear(v as u64), fechar(m)), (0, 0));

    let m = secao(h, 4, 100);
    let v = visao(m, 2);
    assert_eq!((ler(v, 200), ler(v, 4095)), (200, 79));
    por(v, 200, 123);
    assert_eq!((no_disco(h, 200), mudar_tamanho(h, 4096), desmapear(v as u64), fechar(m)), (Some(123), 1224, 0, 0));

    let (a, b) = (secao(h, 4, 0), secao(h, 4, 20_000));
    assert_eq!(tamanho(h), 20_000);
    let (x, y) = (visao(a, 2), visao(b, 2));
    por(x, 7, 170);
    por(y, 19_999, 1);
    assert_eq!((ler(y, 7), no_disco(h, 19_999)), (170, Some(1)));
    assert_eq!(erro(mapear(a, 4, 0, 9000, 0)), 5);
    // Uma leitura comum pode ter como destino a visão do próprio arquivo.
    // SAFETY: vinte bytes dentro da visão `y`, que pode ser gravada.
    let destino = unsafe { core::slice::from_raw_parts_mut(y.add(8192), 20) };
    assert_eq!((ler_arquivo(h, destino, 0), ler(x, 1), ler(y, 8192 + 7), no_disco(h, 8192 + 7)), (20, 1, 170, Some(170)));
    [x, y].iter().for_each(|v| assert_eq!(desmapear(*v as u64), 0));
    [a, b, h].iter().for_each(|h| assert_eq!(fechar(*h), 0));
}

/// Quem pode gravar pela memória conta como quem grava, mesmo sem handle do arquivo (spec K07, R13).
fn divisao() {
    let tentar = |acesso: u32, divide: u32| {
        let h = abrir_arquivo(NOME, acesso, divide, ABRIR_EXISTENTE, 0);
        if h > 0 {
            fechar(h);
        }
        erro(h)
    };
    // Proteção da seção, acesso da visão (zero: só a seção aberta) e se isso ainda pode gravar.
    for (protecao, acesso, grava) in [(4, 6, true), (4, 2, true), (4, 0, true), (4, 4, false), (4, 1, false), (2, 4, false), (2, 0, false), (8, 1, false)] {
        let h = novo(5000);
        let m = secao(h, protecao, 0);
        assert!(m > 0);
        let v = if acesso != 0 { visao(m, acesso) as u64 } else { 0 };
        fechar(h);
        if v != 0 {
            fechar(m);
        }
        for a in [LEITURA, ESCRITA, TUDO, 0x1_0000] {
            let caso = (protecao, acesso, a);
            assert_eq!([0, 1, 4, 5].map(|d| tentar(a, d)), [if grava { 32 } else { 0 }; 4], "{caso:?}");
            assert_eq!([2, 3, 7].map(|d| tentar(a, d)), [0; 3], "{caso:?}");
        }
        assert_eq!((tentar(0, 0), tentar(0x80, 0)), (0, 0), "só atributos");
        assert_eq!(if v != 0 { desmapear(v) } else { fechar(m) }, 0);
        assert_eq!(tentar(TUDO, 0), 0, "nada mais grava");
    }
}

/// Gravar pela memória não avisa quem acompanha a pasta (spec K07, R15).
fn avisos_da_pasta() {
    let h = novo(5000);
    let m = secao(h, 4, 0);
    let v = visao(m, 6);
    let pasta = abrir_arquivo("\\", LEITURA, COMPARTILHA_TUDO, ABRIR_EXISTENTE, SEM_ESPERAR | 0x0200_0000) & 0xffff_ffff;
    let mut o = Sobreposto { evento: criar_evento("", true, false), ..Default::default() };
    let o = &raw mut o;
    let mut b = [0u8; 512];
    let b = &raw mut b;
    // SAFETY: os dois vivem até o fim da função, e o pedido termina antes.
    assert_eq!(unsafe { avisos_sem_esperar(pasta, b.cast(), 512, true, 0x17f, o) }, PENDENTE);
    por(v, 10, 200);
    assert_eq!((guardar_visao(v as u64, 0), no_disco(h, 10)), (0, Some(200)));
    por(v, 11, 201);
    assert_eq!((desmapear(v as u64), fechar(m), fechar(h)), (0, 0, 0));
    dormir(1500);
    // SAFETY: como acima.
    let (s, evento) = unsafe { ((*o).ver(), (*o).evento) };
    assert_eq!(s, (PENDENTE, 0), "a gravação pela memória avisou");
    // O primeiro aviso é o do que vem depois.
    assert_eq!((no_caminho(2, "\\av", 0), esperar_um(evento, 5000)), (0, 0));
    // SAFETY: o pedido terminou.
    let (s, b) = unsafe { ((*o).ver(), *b) };
    assert_eq!((s, b[4], &b[12..16]), ((0, 16), 1, &b"a\0v\0"[..]));
    assert_eq!((fechar(pasta), fechar(evento), no_caminho(1, "\\av", 0)), (0, 0, 0));
}

const COMBINADO: &str = "mapa-dividido";

/// Outro processo muda o arquivo pela visão e termina sem desfazer nada.
fn filho() -> ! {
    let m = basculante_usuario::abrir(COMBINADO, 4, 6);
    assert!(m > 0, "abrir: {m}");
    let v = visao(m, 2);
    assert_eq!(ler(v, 1), 55);
    for i in 0..5000 {
        por(v, i, (i * 3) as u8);
    }
    sair(7)
}

fn entre_processos() {
    let h = novo(5000);
    let r = secao_de_arquivo(h, COMBINADO, 0, 4);
    assert!(r > 0 && r >> 32 == 0);
    let v = visao(r, 2);
    por(v, 1, 55);
    assert_eq!((desmapear(v as u64), fechar(h)), (0, 0));
    let f = criar_processo("mapas", 1);
    assert_eq!((esperar_um(f, 20_000), codigo(f), fechar(f), fechar(r)), (0, 7, 0, 0));
    // Ninguém mais o tem aberto: o conteúdo já é só o do arquivo.
    let h = abrir(LEITURA, ABRIR_EXISTENTE);
    let mut b = [0; 5000];
    assert_eq!(ler_arquivo(h, &mut b, 0), 5000);
    assert!(b.iter().enumerate().all(|(i, b)| *b == (i * 3) as u8));
    fechar(h);
}

#[no_mangle]
extern "C" fn inicio(argumento: u64) -> ! {
    if argumento == 1 {
        filho();
    }
    acessos();
    coerencia();
    variantes();
    divisao();
    avisos_da_pasta();
    entre_processos();
    // O kernel devolve tudo: nada aberto e nenhuma memória prometida a mais.
    let antes = sistema(1);
    for _ in 0..50 {
        variantes();
        entre_processos();
    }
    let certo = (0..100).any(|_| {
        dormir(20);
        sistema(8) == 0 && sistema(1) == antes
    });
    assert!(certo, "sobrou: {} abertos, {antes} e {} páginas", sistema(8), sistema(1));
    assert_eq!(descarregar(), 0);
    diga!("[mapas] coerência, cópia, divisão, avisos, dois processos e fim certos");
    sair(0)
}
