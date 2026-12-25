//! Páginas de arquivo trazidas só quando usadas (spec K07, R14): um arquivo maior que a memória, uma
//! página que o disco não entrega e memória ainda ausente dada às chamadas do kernel.
#![no_std]
#![no_main]

use basculante_usuario::*;
use core::arch::asm;
use core::sync::atomic::{AtomicU64, Ordering::SeqCst};

const P: usize = 4096;
const TUDO: u32 = LEITURA | ESCRITA;
/// A página do GRANDE.BIN cujo setor o disco nunca lê.
const RUIM: usize = 99;
const PAGINA_NAO_VEIO: u32 = 0xc000_0006;

fn abrir(nome: &str, disposicao: u32) -> i64 {
    let h = abrir_arquivo(nome, TUDO, COMPARTILHA_TUDO, disposicao, 0);
    assert!(h > 0, "abrir {nome}: {h}");
    h & 0xffff_ffff
}

/// Handle da seção e a visão inteira dela.
fn mapa(h: i64, protecao: u32, n: usize) -> (i64, *mut u8) {
    let m = secao_de_arquivo(h, "", n as u64, protecao);
    assert!(m > 0, "seção: {m}");
    let m = m & 0xffff_ffff;
    let v = mapear(m, if protecao == 4 { 2 } else { 4 }, 0, 0, 0);
    assert!(v > 0, "visão: {v}");
    (m, v as *mut u8)
}

fn soltar(m: i64, v: *mut u8) {
    assert_eq!((desmapear(v as u64), fechar(m)), (0, 0));
}

/// O número no começo da página `i`.
fn ver(v: *mut u8, i: usize) -> u64 {
    // SAFETY: quem chama só passa páginas de dentro de uma visão.
    unsafe { v.add(i * P).cast::<u64>().read_volatile() }
}

/// Lê um byte com uma instrução de 2 bytes, que o tratador sabe pular.
fn ler_pulavel(e: *const u8) -> u8 {
    let mut b = 0xeeu8;
    // SAFETY: só lê; se a página não vier, o tratador segue depois da instrução.
    unsafe { asm!(".byte 0x8a, 0x07", in("rdi") e, inout("al") b, options(nostack, readonly)) };
    b
}

static FALHAS: AtomicU64 = AtomicU64::new(0);
static ONDE: AtomicU64 = AtomicU64::new(0);

extern "C" fn na_falha(f: &mut Falha) -> ! {
    assert_eq!((f.codigo, f.acesso, f.endereco), (PAGINA_NAO_VEIO, 0, ONDE.load(SeqCst)));
    assert!(f.motivo != 0, "sem o erro do disco");
    FALHAS.fetch_add(1, SeqCst);
    f.r[RIP] += 2;
    continuar(f)
}

/// Só o que se toca vem do disco, e só a página ruim falha.
fn disco_ruim() {
    let h = abrir("\\GRANDE.BIN", ABRIR_EXISTENTE);
    let (m, v) = mapa(h, 2, 0);
    assert_eq!((0..512).filter(|i| consultar(v as u64 + i * P as u64).unwrap()[5] == 2).count(), 512);
    // SAFETY: página da visão.
    let ruim = unsafe { v.add(RUIM * P) };
    ONDE.store(ruim as u64, SeqCst);
    tratar_falhas(na_falha);
    for vez in 1..=2 {
        assert_eq!((ler_pulavel(ruim), FALHAS.load(SeqCst)), (0xee, vez));
        // Vizinhas do mesmo pedaço, lidas sozinhas.
        assert_eq!((ver(v, RUIM - 2), ver(v, RUIM + 2)), (RUIM as u64 - 2, RUIM as u64 + 2));
    }
    chamar(46, 0, 0, 0, 0);
    // A mesma página como origem de uma gravação: erro, e nada gravado.
    let d = abrir("\\d.bin", CRIAR_SEMPRE);
    // SAFETY: trecho da visão, que só o kernel lê.
    let origem = |i: usize, n: usize| unsafe { core::slice::from_raw_parts(v.add(i * P), n * P) };
    assert_eq!((erro_de_arquivo(gravar_arquivo(d, origem(RUIM, 1), 0)), no_arquivo(d, 0, 0)), (999, 0));
    // Páginas que ninguém tocou, dos dois lados de uma cópia feita pelo kernel.
    assert_eq!(gravar_arquivo(d, origem(200, 300), 0), 300 * P as i64);
    let (md, vd) = mapa(d, 4, 0);
    // SAFETY: a visão inteira, que ninguém mais usa durante a leitura.
    let destino = unsafe { core::slice::from_raw_parts_mut(vd, 80 * P) };
    assert_eq!(ler_arquivo(h, destino, 0), 80 * P as i64);
    assert!((0..300).all(|i| ver(vd, i) == if i < 80 { i as u64 } else { i as u64 + 200 }));
    soltar(md, vd);
    // Depois de solta, o arquivo tem o que a leitura pôs na visão.
    let mut b = [0; 8];
    assert_eq!((ler_arquivo(d, &mut b, 79 * P as u64), u64::from_le_bytes(b)), (8, 79));
    // O nome de um arquivo e o resultado de um pedido também podem estar em páginas ausentes.
    assert_eq!((gravar_arquivo(d, b"\\GRANDE.BIN", 100 * P as u64), gravar_arquivo(d, &[0; P], 200 * P as u64)), (11, P as i64));
    let (md, vd) = mapa(d, 4, 0);
    // SAFETY: texto que acabou de ser gravado no arquivo.
    let nome = unsafe { core::str::from_utf8_unchecked(core::slice::from_raw_parts(vd.add(100 * P), 11)) };
    fechar(abrir(nome, ABRIR_EXISTENTE));
    let s = abrir_arquivo("\\GRANDE.BIN", LEITURA, COMPARTILHA_TUDO, ABRIR_EXISTENTE, SEM_ESPERAR) & 0xffff_ffff;
    // SAFETY: a página 200 está zerada e tem lugar para a estrutura, que vive até o pedido acabar.
    unsafe {
        let o = vd.add(200 * P).cast::<Sobreposto>();
        assert_eq!(ler_sem_esperar(s, vd.add(150 * P), P, o), PENDENTE);
        assert_eq!((esperar_um(s, 10_000), (*o).ver(), ver(vd, 150)), (0, (0, P as u64), 0));
    }
    soltar(md, vd);
    [s, d].iter().for_each(|h| assert_eq!(fechar(*h), 0));
    assert_eq!(no_caminho(0, "\\d.bin", 0), 0);

    // Sem tratador, o programa termina com o código da falha.
    let f = criar_processo("demanda", 1);
    assert_eq!((esperar_um(f, 20_000), codigo(f), fechar(f)), (0, PAGINA_NAO_VEIO.into(), 0));
    soltar(m, v);
    fechar(h);
    diga!("[demanda] só a página ruim falhou, {} vezes, e o kernel copiou de páginas ausentes", FALHAS.load(SeqCst));
}

/// Um arquivo um quarto maior que toda a memória, sem disco de troca, mudado e lido pela memória.
fn maior_que_a_memoria() {
    let livres = sistema(0) as usize;
    assert_eq!(sistema(4), 0, "sem troca");
    let n = livres + livres / 4;
    // Este pedido termina quando a página do resultado dele já saiu da memória.
    let d = abrir("\\d.bin", CRIAR_SEMPRE);
    assert_eq!(gravar_arquivo(d, &[0; P], 0), P as i64);
    let (md, vd) = mapa(d, 4, 0);
    let s = abrir_arquivo("\\d.bin", TUDO, COMPARTILHA_TUDO, ABRIR_EXISTENTE, SEM_ESPERAR) & 0xffff_ffff;
    let o = vd.cast::<Sobreposto>();
    assert_eq!(travar_parte(d, EXCLUSIVA, 0, 1), 0);
    // SAFETY: a página está zerada, e a estrutura vive até o pedido acabar.
    assert_eq!(unsafe { travar_sem_esperar(s, EXCLUSIVA, 1, o) }, PENDENTE);
    assert_eq!(guardar_visao(vd as u64, 0), 0);

    let g = abrir("\\g.bin", CRIAR_SEMPRE);
    let lidas = sistema(9);
    let (m, v) = mapa(g, 4, n * P);
    assert!(sistema(9) - lidas < 100, "a visão nova leu o arquivo");
    let valor = |i: usize| i as u64 * 0x1_0001 + 7;
    // SAFETY: páginas da visão, só desta thread.
    (0..n).for_each(|i| unsafe { v.add(i * P).cast::<u64>().write_volatile(valor(i)) });
    // Memória comum continua cabendo: as páginas do arquivo saem para dar lugar.
    let area = alocar(200 * P as u64);
    assert!(area > 0, "alocar: {area}");
    let area = area as *mut u8;
    // SAFETY: área nossa.
    (0..200).for_each(|i| unsafe { area.add(i * P).cast::<u64>().write_volatile(valor(i)) });
    assert!((0..n).all(|i| ver(v, i) == valor(i)), "o arquivo mudou");
    assert!((0..200).all(|i| ver(area, i) == valor(i)), "a memória comum mudou");
    soltar(m, v);
    assert_eq!((fechar(g), liberar(area as u64, 0, 0x8000)), (0, 0));

    assert_eq!((destravar_parte(d, 0, 1), esperar_um(s, 10_000)), (0, 0));
    // SAFETY: o pedido acabou.
    assert_eq!(unsafe { (*o).ver() }, (0, 0));
    soltar(md, vd);
    assert_eq!((fechar(s), fechar(d), no_caminho(0, "\\d.bin", 0)), (0, 0, 0));
    diga!("[demanda] arquivo de {} MiB com {} MiB de memória livre", n / 256, livres / 256);
}

#[no_mangle]
extern "C" fn inicio(argumento: u64) -> ! {
    if argumento == 1 {
        let (_, v) = mapa(abrir("\\GRANDE.BIN", ABRIR_EXISTENTE), 2, 0);
        ver(v, RUIM);
        sair(1);
    }
    let antes = sistema(1);
    disco_ruim();
    maior_que_a_memoria();
    let certo = (0..100).any(|_| {
        dormir(20);
        sistema(8) == 0 && sistema(1) == antes
    });
    assert!(certo, "sobrou: {} abertos, {antes} e {} páginas", sistema(8), sistema(1));
    assert_eq!(descarregar(), 0);
    sair(0)
}
