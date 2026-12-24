//! Compara o crescimento e a garantia da pilha de uma thread (spec K03, R7).
//!
//! A thread faz as operações sem chamar mais nada; quem olha a pilha dela é a principal, para a
//! consulta não gastar a pilha que está sendo medida.

use crate::memoria::{tocar, tratar, AddVectoredExceptionHandler, Info, VirtualQuery};
use crate::operacoes::Sorte;
use basculante_comum::regioes::*;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};

type H = *mut c_void;
const PAGINA: u64 = 0x1000;
const PAGINAS: u64 = 256;
/// Páginas abaixo da thread que ela mesma pode precisar.
const FOLGA: u64 = 8;
/// Sequências que pararam porque a guarda encostou na thread; o último mapa delas não é comparado.
static JUNTO: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy)]
enum Op {
    Garantir(u32),
    /// Página, contada do começo da pilha.
    Tocar(u64),
}
use Op::*;

#[link(name = "kernel32")]
extern "system" {
    fn CreateThread(a: *const c_void, n: usize, f: extern "system" fn(H) -> u32, p: H, indicadores: u32, id: *mut u32) -> H;
    fn WaitForSingleObject(h: H, ms: u32) -> u32;
    fn CloseHandle(h: H) -> i32;
    fn SetThreadStackGuarantee(n: *mut u32) -> i32;
    fn GetLastError() -> u32;
}

/// Pedido à thread: 0 nada, 1 garantir, 2 tocar, 3 acabar. `VALOR` leva o pedido e traz a resposta.
static PEDIDO: AtomicU64 = AtomicU64::new(0);
static VALOR: AtomicU64 = AtomicU64::new(0);
static ONDE: AtomicU64 = AtomicU64::new(0);

/// Garantia que não coube.
const NAO_COUBE: u64 = 87 << 32;

#[inline(never)]
fn meia_pagina_abaixo() {
    let mut b = [0u8; PAGINA as usize / 2];
    std::hint::black_box(&mut b);
    obedecer(0);
    std::hint::black_box(&mut b);
}

#[inline(never)]
fn obedecer(resta: u64) {
    let mut b = [0u8; PAGINA as usize];
    std::hint::black_box(&mut b);
    if resta > 0 {
        obedecer(resta - 1);
        std::hint::black_box(&mut b);
        return;
    }
    let aqui = b.as_ptr() as u64;
    if aqui % PAGINA < 1536 {
        // Perto da borda, o próprio pedido ao Windows desceria para a página de baixo.
        return meia_pagina_abaixo();
    }
    for i in 1..=FOLGA {
        // SAFETY: a pilha cresce sozinha até aqui, uma página por vez.
        unsafe { ((aqui - i * PAGINA) as *const u8).read_volatile() };
    }
    ONDE.store(aqui, SeqCst);
    loop {
        let pedido = PEDIDO.load(SeqCst);
        if pedido == 0 {
            std::hint::spin_loop();
            continue;
        }
        let v = VALOR.load(SeqCst);
        let r = match pedido {
            1 => {
                let mut n = v as u32;
                // SAFETY: só muda a pilha desta thread.
                unsafe {
                    if SetThreadStackGuarantee(&mut n) != 0 { n.into() } else { u64::from(GetLastError()) << 32 }
                }
            }
            2 => tocar(v, Acesso::Ler),
            _ => return,
        };
        VALOR.store(r, SeqCst);
        PEDIDO.store(0, SeqCst);
    }
}

extern "system" fn thread(fundo: H) -> u32 {
    let fundo = fundo as u64;
    obedecer(fundo);
    0
}

fn pedir(qual: u64, v: u64) -> u64 {
    VALOR.store(v, SeqCst);
    PEDIDO.store(qual, SeqCst);
    while PEDIDO.load(SeqCst) != 0 {
        std::thread::yield_now();
    }
    VALOR.load(SeqCst)
}

type Mapa = Vec<(u64, u32)>;

fn mapa_do_windows(base: u64) -> Mapa {
    let (mut e, mut v) = (base, Vec::new());
    while e < base + PAGINAS * PAGINA {
        let mut i = Info::default();
        // SAFETY: só consulta.
        unsafe { VirtualQuery(e, &mut i, size_of::<Info>()) };
        v.push(((e - base) / PAGINA, if i.situacao == EFETIVAR { i.protecao } else { 0 }));
        e = i.inicio + i.tamanho;
    }
    v
}

fn mapa_nosso(m: &Regioes, base: u64) -> Mapa {
    let (mut e, mut v) = (base, Vec::new());
    while e < base + PAGINAS * PAGINA {
        let c = m.consultar(e).unwrap();
        v.push(((e - base) / PAGINA, c.protecao));
        e = c.inicio + c.tamanho;
    }
    v
}

fn comparar(nome: &str, fundo: u64, ops: &[Op]) -> bool {
    ONDE.store(0, SeqCst);
    // SAFETY: a thread só mexe na própria pilha; o tamanho é o da reserva.
    let h = unsafe { CreateThread(null(), (PAGINAS * PAGINA) as usize, thread, fundo as H, 0x1_0000, null_mut()) };
    while ONDE.load(SeqCst) == 0 {
        std::thread::yield_now();
    }
    let onde = ONDE.load(SeqCst);
    let mut i = Info::default();
    // SAFETY: só consulta.
    unsafe { VirtualQuery(onde, &mut i, size_of::<Info>()) };
    let base = i.reserva;
    let mut m = Regioes::nova(base, base + (1 << 30));
    let pilha = m.nova_pilha(PAGINAS * PAGINA).unwrap();
    assert_eq!(pilha.0, base);
    let toque = |m: &mut Regioes, e: u64| match m.tocar(e, Acesso::Ler, |_| false) {
        Toque::Violacao => 0xc000_0005,
        Toque::Guarda if !m.descer_pilha(base, e / PAGINA * PAGINA) => 0xc000_00fd,
        _ => 0,
    };
    let aqui = (onde - base) / PAGINA;
    for p in (aqui - FOLGA..PAGINAS).rev() {
        toque(&mut m, base + p * PAGINA);
    }
    let mut historia = format!("  em {aqui}: {:x?}\n", mapa_do_windows(base));
    let mut certo = mapa_do_windows(base) == mapa_nosso(&m, base);
    if !certo {
        println!("DIFERENÇA em {nome}, no começo\n{historia}  nosso: {:x?}", mapa_nosso(&m, base));
    }
    for &op in ops {
        if !certo {
            break;
        }
        let (n, w) = match op {
            Garantir(v) => (
                m.garantir_pilha(base, onde, v.into()).map_or(NAO_COUBE, |r| r.0),
                pedir(1, v.into()),
            ),
            Tocar(p) => (toque(&mut m, base + p * PAGINA), pedir(2, base + p * PAGINA)),
        };
        let (mn, mw) = (mapa_nosso(&m, base), mapa_do_windows(base));
        // Com a guarda encostada na thread, qualquer chamada gasta a guarda sozinha.
        let perto = mw.iter().rev().find(|x| x.1 != ESCRITA).is_some_and(|x| {
            mw.iter().find(|y| y.0 > x.0).map_or(PAGINAS, |y| y.0) > aqui - FOLGA
        });
        if perto && n == w {
            JUNTO.fetch_add(1, SeqCst);
            break;
        }
        certo = (n, &mn) == (w, &mw);
        if !certo {
            println!("DIFERENÇA em {nome}\n{historia}  {op:?}\n  nosso:   {n:#x} {mn:x?}\n  Windows: {w:#x} {mw:x?}");
        }
        historia += &format!("  {op:?} -> {w:#x} {mw:x?}\n");
        if perto {
            break;
        }
    }
    PEDIDO.store(3, SeqCst);
    // SAFETY: handle desta função, usado até aqui.
    unsafe {
        assert_eq!(WaitForSingleObject(h, 10_000), 0);
        CloseHandle(h);
    }
    PEDIDO.store(0, SeqCst);
    certo
}

pub fn rodar(total: u64, semente: u64) -> bool {
    let f: extern "system" fn(_) -> i32 = tratar;
    // SAFETY: o tratador só age sobre os toques desta comparação.
    let t: *mut c_void = unsafe { AddVectoredExceptionHandler(1, f) };
    assert!(!t.is_null());
    let mut ruins = 0;
    for v in [0, 1, 4096, 8192, 8193, 12288, 65536, 500_000, 900_000, 1_036_288, 1_040_000, 1 << 20, u32::MAX] {
        for fundo in [0, 40, 200] {
            let ops = [Garantir(v), Garantir(0), Garantir(8192), Garantir(20480), Garantir(4096), Tocar(100), Tocar(1), Tocar(0)];
            ruins += u32::from(!comparar(&format!("garantia {v} em {fundo}"), fundo, &ops));
        }
    }
    let mut desce: Vec<Op> = vec![Garantir(65536)];
    desce.extend((0..240).rev().map(Tocar));
    desce.extend([Garantir(0), Garantir(20480), Garantir(100_000), Tocar(5), Tocar(1)]);
    ruins += u32::from(!comparar("até o fim", 0, &desce));
    for i in 0..total {
        if ruins > 10 {
            break;
        }
        let mut s = Sorte(semente * 1_000_003 + i);
        let fundo = s.ate(230) as u64;
        let limite = PAGINAS as usize - fundo as usize - 12;
        let ops: Vec<Op> = (0..30)
            .map(|_| match s.ate(5) {
                0 => Garantir([s.ate(1 << 20), s.ate(100_000), s.ate(30_000)][s.ate(3)] as u32),
                1 | 2 => Tocar(s.ate(limite) as u64),
                // Perto da guarda, que é onde as regras aparecem.
                _ => Tocar((limite.saturating_sub(s.ate(12))) as u64),
            })
            .collect();
        ruins += u32::from(!comparar(&format!("sorteio {i}"), fundo, &ops));
    }
    println!("{} sequências pararam com a guarda encostada na thread", JUNTO.load(SeqCst));
    ruins == 0
}
