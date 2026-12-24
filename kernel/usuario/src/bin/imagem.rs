//! Seções de programa: conteúdo, lugar sorteado, partes compartilhadas e o arquivo enquanto o
//! programa está na memória. As respostas são as medidas no Windows (spec K03, R17 a R20).
#![no_std]
#![no_main]

use basculante_usuario::*;
#[path = "../programas.rs"]
mod programas;

const LER_E_EXECUTAR: u32 = 0xa000_0000;
const TUDO: u32 = 0xe000_0000;
const NOME: &str = "\\p.dll";
const PROGRAMA: u32 = 0x100_0002;
const SO_DADOS: u32 = 0x1100_0002;
static mut BYTES: [u8; programas::MAIOR] = [0; programas::MAIOR];

fn abrir(acesso: u32, compartilha: u32, disposicao: u32, opcoes: u32) -> i64 {
    let h = abrir_arquivo(NOME, acesso, compartilha, disposicao, opcoes);
    if h < 0 { h } else { h & 0xffff_ffff }
}
fn erro_ao_abrir(acesso: u32, compartilha: u32, disposicao: u32, opcoes: u32) -> u32 {
    let h = abrir(acesso, compartilha, disposicao, opcoes);
    if h > 0 {
        fechar(h);
    }
    erro_de_arquivo(h)
}
/// O programa inventado `n`, em um arquivo novo.
fn novo(n: u64) -> (i64, &'static [u8]) {
    // SAFETY: uma thread só, e quem chama não usa mais os bytes do programa anterior.
    let b = unsafe { &mut *(&raw mut BYTES) };
    b.fill(0);
    let k = programas::programa(n, true, b);
    let h = abrir(TUDO | 0x1_0000, COMPARTILHA_TUDO, CRIAR_SEMPRE, 0);
    assert!(h > 0, "criar: {h}");
    assert_eq!(gravar_arquivo(h, &b[..k], 0), k as i64);
    (h, &b[..k])
}
fn secao(h: i64, protecao: u32) -> i64 {
    let r = secao_de_arquivo(h, "", 0, protecao);
    if r < 0 { r } else { r & 0xffff_ffff }
}
fn ver(s: i64) -> u64 {
    let v = mapear(s, 4, 0, 0, 0);
    assert!(v > 0, "visão: {v}");
    v as u64
}
fn ler<T: Copy>(e: u64) -> T {
    // SAFETY: quem chama só passa endereços efetivados que se pode ler.
    unsafe { (e as *const T).read_unaligned() }
}
fn por(e: u64, b: u8) {
    // SAFETY: como acima, em página que se pode gravar.
    unsafe { (e as *mut u8).write_volatile(b) }
}

/// O que cada página tem, com e sem relocações.
fn conteudo() -> u64 {
    let (h, b) = novo(0);
    let s = secao(h, PROGRAMA);
    let v = ver(s);
    let base: u64 = ler(v + 0x70);
    // A primeira visão fica no lugar para o qual o conteúdo foi acertado; a outra, em qualquer um.
    let w = ver(s);
    assert!(base == v && v % 0x1_0000 == 0 && v != 0x1_8000_0000 && w != v, "{v:#x} {w:#x} {base:#x}");
    let mudanca = base.wrapping_sub(0x1_8000_0000);
    // Primeira seção: um acerto em 0x1010 e outro em 0x1020 ou atravessando a página.
    let cabecalho = 0x400;
    let mut mudaram = 0;
    for i in (0..0x400).step_by(8) {
        let no_arquivo = u64::from_le_bytes(b[cabecalho + i..cabecalho + i + 8].try_into().unwrap());
        for x in [v, w] {
            let na_memoria: u64 = ler(x + 0x1000 + i as u64);
            if na_memoria != no_arquivo {
                assert_eq!(na_memoria, no_arquivo.wrapping_add(mudanca), "em {i:#x}");
                mudaram += 1;
            }
        }
    }
    assert!((2..=4).contains(&mudaram), "{mudaram} acertos");
    assert_eq!(consultar(v).unwrap(), [v, v, 0x80, 0x1000, 0x1000, 2, 0x100_0000]);
    // Gravar copia só para esta visão, menos na seção compartilhada.
    let (comum, dividida) = (0x3000, 0x9000);
    let antes: u8 = ler(w + comum);
    por(v + comum, antes ^ 0xff);
    por(v + dividida, 99);
    assert_eq!((ler::<u8>(v + comum), ler::<u8>(w + comum), ler::<u8>(w + dividida)), (antes ^ 0xff, antes, 99));
    // Outra seção do mesmo arquivo, mesmo só de dados, vê o mesmo conteúdo.
    let d = secao(h, SO_DADOS);
    let u = ver(d);
    assert_eq!((ler::<u8>(u + dividida), ler::<u64>(u + 0x70), consultar(u).unwrap()[3]), (99, base, 0xe000));
    assert_eq!(erro_de_arquivo(mapear(d, 1, 0, 0, 0)), 87);
    [v, w, u].iter().for_each(|x| assert_eq!(desmapear(*x), 0));
    // Outro processo encontra a seção pelo nome, no mesmo lugar e com a mesma parte compartilhada.
    let nomeada = secao_de_arquivo(h, "programa", 0, PROGRAMA) & 0xffff_ffff;
    let p = criar_processo("imagem", base);
    assert_eq!((esperar_um(p, 30_000), codigo(p)), (0, 0));
    let v = ver(s);
    assert_eq!((v, ler::<u8>(v + dividida), ler::<u8>(v + comum)), (base, 100, antes));
    assert_eq!(desmapear(v), 0);
    [p, nomeada, s, d, h].iter().for_each(|x| assert_eq!(fechar(*x), 0));
    base
}

fn filho(base: u64) -> ! {
    let s = abrir_pelo_nome("programa");
    let v = ver(s);
    assert_eq!((v, ler::<u8>(v + 0x9000)), (base, 99));
    por(v + 0x9000, 100);
    por(v + 0x3000, 7);
    sair(0)
}

fn abrir_pelo_nome(nome: &str) -> i64 {
    let s = basculante_usuario::abrir(nome, 4, 4);
    assert!(s > 0, "abrir a seção: {s}");
    s
}

/// O arquivo de um programa em uso não pode ser gravado nem excluído.
fn arquivo() {
    let (h, _) = novo(0);
    assert_eq!(erro_de_arquivo(secao_de_arquivo(h, "", 0x1_0000, PROGRAMA)), 14);
    let s = secao(h, PROGRAMA);
    let trancado = |quando| {
        for (acesso, certo) in [(0x4000_0000, 32), (2, 32), (4, 0), (0x100, 0), (0x1_0000, 0), (0x8000_0000, 0), (LER_E_EXECUTAR, 0)] {
            assert_eq!(erro_ao_abrir(acesso, COMPARTILHA_TUDO, ABRIR_EXISTENTE, 0), certo, "{quando}: {acesso:#x}");
        }
        assert_eq!(erro_ao_abrir(0x4000_0000, COMPARTILHA_TUDO, 5, 0), 32);
        assert_eq!(erro_ao_abrir(0x8000_0000, COMPARTILHA_TUDO, CRIAR_SEMPRE, 0), 32);
        assert_eq!(erro_ao_abrir(0x1_0000, COMPARTILHA_TUDO, ABRIR_EXISTENTE, 0x400_0000), 32);
    };
    trancado("com a seção");
    // Quem já o tinha aberto grava, mas o programa na memória não muda; encolher não pode.
    let v = ver(s);
    let antes: u8 = ler(v + 0x1000);
    assert_eq!(gravar_arquivo(h, &[antes ^ 0xff], 0x400), 1);
    assert_eq!((ler::<u8>(v + 0x1000), erro_de_arquivo(no_arquivo(h, 1, 100))), (antes, 1224));
    assert_eq!(erro_de_arquivo(no_caminho(0, NOME, 0)), 5);
    assert_eq!((fechar(s), fechar(h)), (0, 0));
    trancado("só com a visão");
    assert_eq!((erro_ao_abrir(0x8000_0000, 1, ABRIR_EXISTENTE, 0), erro_ao_abrir(0x8000_0000, 0, ABRIR_EXISTENTE, 0)), (0, 32));
    assert_eq!(desmapear(v), 0);
    dormir(50);
    // Solto, volta a ser um arquivo comum, e o programa novo tem o que foi gravado.
    let h = abrir(TUDO, COMPARTILHA_TUDO, ABRIR_EXISTENTE, 0);
    assert!(h > 0, "ainda preso: {h}");
    let s = secao(h, PROGRAMA);
    let v = ver(s);
    assert_eq!((ler::<u8>(v + 0x1000), ler::<u8>(v + 0x9000)), (antes ^ 0xff, 1 + (5 * 31) as u8));
    assert_eq!((desmapear(v), fechar(s), fechar(h)), (0, 0, 0));
}

fn acessos() {
    let (h, _) = novo(0);
    fechar(h);
    for (acesso, certo) in [
        (0x8000_0000, [0, 5, 0, 5, 5, 5, 87]), (0x2000_0000, [5, 5, 5, 5, 5, 5, 87]), (LER_E_EXECUTAR, [0, 5, 0, 0, 5, 0, 87]),
        (0xc000_0000, [0, 0, 0, 5, 5, 5, 87]), (TUDO, [0, 0, 0, 0, 0, 0, 87]),
    ] {
        let h = abrir(acesso, COMPARTILHA_TUDO, ABRIR_EXISTENTE, 0);
        let r = [2, 4, 8, 0x20, 0x40, 0x80, 0x10].map(|p| {
            let s = secao(h, p | 0x100_0000);
            if s > 0 {
                fechar(s);
            }
            erro_de_arquivo(s)
        });
        assert_eq!(r, certo, "acesso {acesso:#x}");
        fechar(h);
        dormir(20);
    }
    let h = abrir(TUDO, COMPARTILHA_TUDO, CRIAR_SEMPRE, 0);
    assert_eq!(erro_de_arquivo(secao(h, PROGRAMA)), 193);
    assert_eq!((gravar_arquivo(h, b"MZ", 0), erro_de_arquivo(secao(h, PROGRAMA)), fechar(h)), (2, 193, 0));
}

#[no_mangle]
extern "C" fn inicio(a: u64) -> ! {
    if a > 0 {
        filho(a);
    }
    acessos();
    let mut bases = [conteudo(), conteudo(), conteudo(), 0];
    arquivo();
    dormir(50);
    let antes = (sistema(0), sistema(1));
    for _ in 0..20 {
        bases[3] = conteudo();
    }
    dormir(50);
    let depois = (sistema(0), sistema(1));
    assert!(antes.1 == depois.1 && depois.0 + 100 >= antes.0, "sumiu memória: {antes:?} {depois:?}");
    assert!(bases[1..].iter().any(|b| *b != bases[0]), "o lugar não é sorteado");
    diga!("[imagem] conteúdo, relocações, partes compartilhadas, acessos e trancas do arquivo certos");
    sair(0)
}
