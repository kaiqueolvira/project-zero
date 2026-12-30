//! Repete operações de memória gravadas no Windows e exige as mesmas respostas.
//!
//! O arquivo é feito por `basculante-diferencial <sorteios> <semente> gravar-memoria <arquivo>`.
#![no_std]
#![no_main]

use basculante_usuario::*;
#[path = "../programas.rs"]
mod programas;
use core::arch::{asm, global_asm};
use core::sync::atomic::{AtomicU32, Ordering::SeqCst};

static DADOS: &[u8] = include_bytes!("../rastro.bin");
/// Os mesmos endereços usados no Windows.
const AQUI: u64 = 0x2000_0000_0000;
const FIM: u64 = AQUI + 0x100_0000;

// Toca em um endereço (rdi). Se der falha, o tratador continua em `toque_fim`.
global_asm!(
    ".globl toque_ler", "toque_ler:", "mov al, [rdi]", "ret",
    ".globl toque_gravar", "toque_gravar:", "mov byte ptr [rdi], 0", "ret",
    ".globl toque_executar", "toque_executar:",
    "lea rax, [rip + toque_dado]", "pushfq", "or qword ptr [rsp], 0x100", "popfq", "jmp rdi",
    ".globl toque_fim", "toque_fim:", "ret",
    ".data", "toque_dado: .quad 0", ".text",
);
extern "C" {
    fn toque_ler();
    fn toque_gravar();
    fn toque_executar();
    fn toque_fim();
}
static VISTO: AtomicU32 = AtomicU32::new(0);
static PASSOS: AtomicU32 = AtomicU32::new(0);

extern "C" fn tratar(f: &mut Falha) -> ! {
    let rip = f.r[RIP];
    let nosso = (toque_ler as *const () as u64..=toque_fim as *const () as u64).contains(&rip)
        || (AQUI..FIM).contains(&rip);
    assert!(nosso, "falha {:#x} em {rip:#x}", f.codigo);
    // O primeiro aviso de passo vem depois de `jmp`; o segundo, depois da instrução de destino.
    if f.codigo == 0x8000_0004 && PASSOS.fetch_add(1, SeqCst) == 0 {
        f.r[INDICADORES] |= 0x100;
        continuar(f)
    }
    if f.codigo != 0x8000_0004 {
        VISTO.store(f.codigo, SeqCst);
    }
    f.r[INDICADORES] &= !0x100;
    f.r[RIP] = toque_fim as *const () as u64;
    continuar(f)
}

fn tocar(e: u64, como: u64) -> u64 {
    VISTO.store(0, SeqCst);
    PASSOS.store(0, SeqCst);
    let f = [toque_ler, toque_gravar, toque_executar][como as usize] as *const ();
    // SAFETY: o tratador desvia de qualquer falha; a gravação só cai na área deste teste.
    unsafe { asm!("call {}", in(reg) f, in("rdi") e, clobber_abi("sysv64")) };
    VISTO.load(SeqCst).into()
}

/// Número do erro no Windows.
fn erro(e: i64) -> u64 {
    match e {
        -1 => 6,
        -3 => 87,
        -7 => 1455,
        -13 => 5,
        -14 => 487,
        -15 => 50,
        -16 => 170,
        -17 => 1132,
        ..=-1000 => (-e - 1000) as u64,
        e => panic!("erro inesperado {e}"),
    }
}

/// Arquivos dos programas de uma sequência: número do programa e handle, ou zero.
type Abertos = [(u64, i64); 16];

fn limpar(secoes: &mut [i64], n: &mut usize, abertos: &mut Abertos) {
    let mut e = AQUI;
    while e < FIM {
        let v = consultar(e).unwrap();
        if v[4] == 0x1_0000 {
            e = v[0] + v[3];
            continue;
        }
        let r = if matches!(v[6], 0x4_0000 | 0x100_0000) { desmapear(v[1]) } else { liberar(v[1], 0, 0x8000) };
        assert_eq!(r, 0);
    }
    secoes[..*n].iter().filter(|h| **h > 0).for_each(|h| assert_eq!(fechar(*h), 0));
    *n = 0;
    for (p, h) in abertos.iter_mut().filter(|a| a.1 != 0) {
        assert_eq!(fechar(*h), 0);
        *h = 0;
        // Enquanto o programa está na memória, abrir para gravar dá 32. A sequência seguinte precisa
        // dele de novo como está no arquivo.
        let nome = nome_do_programa(*p);
        let solto = (0..1000).any(|_| {
            let h = abrir_arquivo(core::str::from_utf8(&nome).unwrap(), 0x4000_0000, COMPARTILHA_TUDO, ABRIR_EXISTENTE, 0);
            if h > 0 {
                fechar(h & 0xffff_ffff);
                return true;
            }
            assert_eq!(h, -1032);
            dormir(1);
            false
        });
        assert!(solto, "o programa {p} não saiu da memória");
    }
}

fn nome_do_programa(n: u64) -> [u8; 9] {
    let mut nome = *b"\\p0000000";
    let mut v = n;
    nome[2..].iter_mut().rev().for_each(|b| {
        *b = b'0' + (v % 10) as u8;
        v /= 10;
    });
    assert!(v == 0);
    nome
}

/// Arquivo do programa inventado `n`, que vai para o volume na primeira vez.
fn arquivo_do_programa(n: u64) -> i64 {
    static mut BYTES: [u8; programas::MAIOR] = [0; programas::MAIOR];
    let nome = nome_do_programa(n);
    let nome = core::str::from_utf8(&nome).unwrap();
    // Como no comparador: só os pares ficam abertos também para gravar.
    let acesso = if n % 2 == 0 { 0xe000_0000 } else { 0xa000_0000 };
    let mut h = abrir_arquivo(nome, acesso, COMPARTILHA_TUDO, ABRIR_EXISTENTE, 0);
    if h < 0 {
        // SAFETY: este programa tem uma thread só, e ninguém mais usa esta memória.
        let b = unsafe { &mut *(&raw mut BYTES) };
        b.fill(0);
        let k = programas::programa(n, false, b);
        h = abrir_arquivo(nome, 0xe000_0000, COMPARTILHA_TUDO, CRIAR_SEMPRE, 0);
        assert!(h > 0, "criar {nome}: {h}");
        let novo = h & 0xffff_ffff;
        assert!(k == 0 || gravar_arquivo(novo, &b[..k], 0) == k as i64);
        fechar(novo);
        h = abrir_arquivo(nome, acesso, COMPARTILHA_TUDO, ABRIR_EXISTENTE, 0);
    }
    assert!(h > 0, "abrir {nome}: {h}");
    h & 0xffff_ffff
}

/// Seção do programa inventado `n`. Como no comparador, o arquivo fica aberto até o fim da sequência.
fn secao_de_programa(protecao: u32, tamanho: u64, n: u64, abertos: &mut Abertos) -> i64 {
    let a = abertos.iter_mut().find(|a| a.1 == 0 || a.0 == n).expect("programas demais em uma sequência");
    if a.1 == 0 {
        *a = (n, arquivo_do_programa(n));
    }
    let s = secao_de_arquivo(a.1, "", tamanho, protecao);
    if s < 0 { s } else { s & 0xffff_ffff }
}

#[no_mangle]
extern "C" fn inicio(_: u64) -> ! {
    tratar_falhas(tratar);
    let i = core::cell::Cell::new(0);
    let ler = || {
        let (mut v, mut d) = (0, 0);
        loop {
            let b = DADOS[i.get()];
            i.set(i.get() + 1);
            v |= u64::from(b & 127) << d;
            d += 7;
            if b < 128 {
                return (v, i.get() == DADOS.len());
            }
        }
    };
    let (mut secoes, mut quantas) = ([0i64; 300], 0);
    let mut abertos: Abertos = [(0, 0); 16];
    let (mut sequencia, mut ops) = (0, 0);
    // Na primeira volta os programas vão para o volume, e parte da memória fica com o cache do disco.
    // A segunda repete tudo sem criar arquivo: o que faltar no fim dela sumiu.
    let mut antes = None;
    loop {
        let tipo = ler().0;
        if tipo == 255 {
            limpar(&mut secoes, &mut quantas, &mut abertos);
            sequencia += 1;
            continue;
        }
        let a: [u64; 5] = core::array::from_fn(|_| ler().0);
        let e = AQUI.wrapping_add(a[0]);
        let mut achadas = [0u64; 6];
        let r = match tipo {
            0 => alocar_em(e, a[1], a[2] as u32, a[3] as u32),
            1 => liberar(e, a[1], a[2] as u32),
            2 => proteger(e, a[1], a[2] as u32),
            3 => 0,
            4 => tocar(e, a[1]) as i64,
            5 => {
                let h = criar_secao("", a[1], a[0] as u32);
                secoes[quantas] = h.max(0);
                quantas += 1;
                h.min(0)
            }
            6 => {
                let h = secoes[..quantas].get(a[0] as usize).copied().unwrap_or(0);
                mapear(h, a[1] as u32, a[2], a[3], AQUI.wrapping_add(a[4]))
            }
            7 => desmapear(e),
            10 => {
                let h = secao_de_programa(a[0] as u32, a[1], a[2], &mut abertos);
                secoes[quantas] = h.max(0);
                quantas += 1;
                h.min(0)
            }
            8 => {
                let mut l = [0u64; 512];
                let r = gravadas(e, a[1], &mut l[..a[2] as usize], a[3] != 0);
                if r >= 0 {
                    achadas = l[..r as usize].iter().fold([0; 6], |mut m, p| {
                        let i = (p - AQUI) / 0x1000;
                        assert!(p % 0x1000 == 0);
                        m[(i / 64) as usize] |= 1 << (i % 64);
                        m
                    });
                }
                r
            }
            9 => esquecer_gravadas(e, a[1]),
            _ => panic!("arquivo estragado"),
        };
        let mut nosso = [0u64; 8];
        if r < 0 {
            nosso[0] = erro(r);
        } else if tipo == 3 {
            let mut v = consultar(e).unwrap();
            // O espaço livre termina onde a área do teste termina.
            v[3] = (v[0] + v[3]).min(FIM) - v[0];
            nosso[1..].copy_from_slice(&v);
        } else {
            nosso[1] = r as u64;
            nosso[2..].copy_from_slice(&achadas);
        }
        let mut dele = [0u64; 8];
        let (codigo, mut fim) = ler();
        dele[0] = codigo;
        if codigo == 0 {
            dele[1..].iter_mut().for_each(|x| (*x, fim) = ler());
        }
        ops += 1;
        assert!(
            nosso == dele,
            "sequência {sequencia}, operação {ops}: {tipo} {a:x?}\n  nosso:   {nosso:x?}\n  Windows: {dele:x?}"
        );
        if fim {
            limpar(&mut secoes, &mut quantas, &mut abertos);
            dormir(50);
            if antes.is_some() {
                break;
            }
            antes = Some((sistema(0), sistema(1)));
            i.set(0);
            (sequencia, ops) = (0, 0);
        }
    }
    let (antes, depois) = (antes.unwrap(), (sistema(0), sistema(1)));
    assert!(antes.1 == depois.1 && depois.0 + 200 >= antes.0, "sumiu memória: {antes:?} {depois:?}");
    diga!("[rastro] {ops} respostas iguais às do Windows, em {sequencia} sequências, duas vezes; páginas livres {} -> {}", antes.0, depois.0);
    sair(0)
}
