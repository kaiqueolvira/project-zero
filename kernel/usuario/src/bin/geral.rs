//! Testes automáticos do kernel, vistos de dentro de um programa.
#![no_std]
#![no_main]

use basculante_usuario::*;
use core::sync::atomic::{AtomicI64, AtomicU64, Ordering::SeqCst};

const PROIBIDOS: u64 = 15;
const FALHA: i64 = -1000;

static MUTEX: AtomicI64 = AtomicI64::new(0);
static SEMAFORO: AtomicI64 = AtomicI64::new(0);
static SOMA: AtomicU64 = AtomicU64::new(0);
static GIROS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];
static PARAR: AtomicU64 = AtomicU64::new(0);

fn rodar(nome: &str, argumento: u64) -> i64 {
    let h = criar_processo(nome, argumento);
    assert!(h > 0, "não criou {nome}: {h}");
    assert_eq!(esperar_um(h, 20_000), 0, "{nome} {argumento} não terminou");
    let c = codigo(h).expect("código de quem terminou");
    assert_eq!(fechar(h), 0);
    c
}

/// Cada ação proibida mata só quem a fez.
fn proibidos() {
    for caso in 0..PROIBIDOS {
        assert_eq!(rodar("invalido", caso), FALHA, "o caso {caso} não foi impedido");
    }
    assert_eq!(rodar("invalido", 99), 0);
    diga!("[geral] {PROIBIDOS} ações proibidas, todas impedidas");
}

/// Chamadas com argumentos ruins devolvem erro e não matam ninguém.
fn argumentos_ruins() {
    const MEMORIA: i64 = -6;
    for e in [0, 0xffff_8000_0000_0000, 0x7fff_ffff_efff, u64::MAX - 1, 0x8000_0000_0000] {
        assert_eq!(chamar(1, e, 4, 0, 0), MEMORIA, "escrever de {e:#x}");
        assert_eq!(chamar(11, e, 1, 0, 0), MEMORIA, "esperar em {e:#x}");
    }
    assert_eq!(chamar(1, inicio as *const () as u64, 1 << 40, 0, 0), -3);
    // O kernel não grava por nós em página só de leitura.
    let h = criar_processo("invalido", 99);
    esperar_um(h, SEM_LIMITE);
    assert_eq!(chamar(15, h as u64, inicio as *const () as u64, 0, 0), MEMORIA);
    assert_eq!(chamar(15, h as u64, 0xffff_ffff_8000_0000, 0, 0), MEMORIA);
    fechar(h);
    for h in [0, 1, 3, 4000, u64::MAX, 1 << 32 | 4] {
        assert_eq!(chamar(12, h, 0, 0, 0), -1);
    }
    assert_eq!(criar_processo("nada", 0), -8);
    assert_eq!(chamar(13, 0xffff_8000_0000_0000, 0, 0x5000, 8), -3);
    assert_eq!(chamar(13, 0x40_0000, 0, 0xffff_8000_0000_0000, 8), -3);
    assert_eq!(chamar(13, 0x40_0000, 0, 0x5000, 32), -3);
    assert_eq!(chamar(3, SEM_LIMITE, 0, 0, 0), -3);
    assert_eq!(alocar(0), -3);
    assert_eq!(chamar(999, 0, 0, 0, 0), -9);
    diga!("[geral] argumentos ruins recusados");
}

extern "C" fn somar(_: u64) -> ! {
    let m = MUTEX.load(SeqCst);
    for i in 0..500 {
        assert_eq!(esperar_um(m, SEM_LIMITE), 0);
        // Ler e gravar separados: só o mutex impede de perder somas.
        let v = SOMA.load(SeqCst);
        if i % 50 == 0 {
            ceder();
        }
        SOMA.store(v + 1, SeqCst);
        assert_eq!(soltar_mutex(m), 0);
    }
    assert_eq!(soltar_semaforo(SEMAFORO.load(SeqCst), 1), 0);
    sair_da_thread(7)
}

extern "C" fn abandonar(_: u64) -> ! {
    esperar_um(MUTEX.load(SeqCst), SEM_LIMITE);
    sair_da_thread(0)
}

fn objetos() {
    MUTEX.store(criar_mutex(""), SeqCst);
    let s = criar_semaforo("", 0, 4);
    SEMAFORO.store(s, SeqCst);
    let t: [i64; 4] = core::array::from_fn(|i| criar_thread(somar, i as u64, 8));
    for _ in 0..4 {
        assert_eq!(esperar_um(s, 20_000), 0);
    }
    assert_eq!(esperar(&t, true, 20_000), 0);
    assert_eq!(SOMA.load(SeqCst), 2000);
    for h in t {
        assert_eq!((codigo(h), fechar(h)), (Some(7), 0));
    }

    let m = MUTEX.load(SeqCst);
    let t = criar_thread(abandonar, 0, 8);
    assert_eq!(esperar_um(t, 5000), 0);
    fechar(t);
    assert_eq!(esperar_um(m, 0), ABANDONADO);
    assert_eq!((soltar_mutex(m), soltar_mutex(m)), (0, -5));

    let e = criar_evento("", false, true);
    assert_eq!((esperar_um(e, 0), esperar_um(e, 0)), (0, TEMPO_ESGOTADO));
    let antes = agora();
    assert_eq!(esperar_um(e, 100), TEMPO_ESGOTADO);
    let durou = agora() - antes;
    assert!((100..=200).contains(&durou), "esperou {durou} ms em vez de 100");
    let n = criar_evento("sinal", true, true);
    let o = criar_evento("sinal", true, false);
    assert!(n >> 32 == 0 && o >> 32 == 1, "o nome não abriu o mesmo evento");
    // A parte alta é só o aviso de que já existia.
    let o = o & 0xffff_ffff;
    assert_ne!(n, o);
    assert_eq!(esperar(&[e, o], false, 0), 1);
    assert_eq!(mudar_evento(n, false), 0);
    assert_eq!(esperar_um(o, 0), TEMPO_ESGOTADO);
    assert_eq!(criar_mutex("sinal"), -2);
    for h in [m, s, e, n, o] {
        assert_eq!(fechar(h), 0);
    }
    diga!("[geral] mutex, semáforo, eventos e threads certos");
}

extern "C" fn queimar(i: u64) -> ! {
    while PARAR.load(SeqCst) == 0 {
        GIROS[i as usize].fetch_add(1, SeqCst);
    }
    sair_da_thread(0)
}

/// Duas threads ocupadas dividem o tempo; a de prioridade baixa avança mesmo assim.
fn carga() {
    assert_eq!(mudar_prioridade(20), 0);
    let t = [(0, 12), (1, 12), (2, 4)].map(|(i, p)| criar_thread(queimar, i, p));
    let antes = agora();
    dormir(3000);
    let atraso = agora() - antes - 3000;
    let g = [0, 1, 2].map(|i: usize| GIROS[i].load(SeqCst));
    PARAR.store(1, SeqCst);
    assert_eq!(esperar(&t, true, 10_000), 0);
    t.into_iter().for_each(|h| assert_eq!(fechar(h), 0));
    diga!("[geral] giros {g:?}, atraso {atraso} ms");
    assert!(g[2] > 0, "a prioridade baixa passou fome");
    assert!(g[2] < g[0] && g[2] < g[1], "a prioridade não foi respeitada");
    assert!(g[0] < g[1] * 2 && g[1] < g[0] * 2, "divisão desigual");
    assert!(atraso <= 100, "a prioridade alta esperou demais");
    mudar_prioridade(8);
}

/// Criar e destruir processos muitas vezes não consome memória.
fn vazamento() {
    // A primeira rodada enche as listas internas do kernel.
    (0..3).for_each(|_| { rodar("invalido", 0); });
    let antes = quadros_livres();
    for i in 0..40 {
        rodar("invalido", if i % 2 == 0 { 0 } else { 99 });
    }
    // Encerrado por outro no meio do trabalho.
    let h = criar_processo("alterna", b'X'.into());
    dormir(50);
    assert_eq!((encerrar(h, -7), esperar_um(h, 5000), codigo(h)), (0, 0, Some(-7)));
    fechar(h);
    let sobra = antes - quadros_livres();
    assert!(sobra <= 0, "sumiram {sobra} quadros");
    diga!("[geral] 41 processos criados e destruídos sem perder memória");
}

/// Gastar toda a memória dá erro, e ela volta quando o processo termina.
fn esgotar() {
    let antes = quadros_livres();
    let mut total = 0u64;
    let erro = loop {
        let r = alocar(8 << 20);
        if r < 0 {
            break r;
        }
        total += 8;
    };
    assert_eq!(erro, -7);
    assert!(total >= 8);
    // Sem memória, criar processo falha sem derrubar nada.
    let h = criar_processo("invalido", 99);
    assert!(h == -7 || h > 0);
    diga!("[geral] memória esgotada depois de {total} MiB, de {antes} quadros");
}

#[no_mangle]
extern "C" fn inicio(argumento: u64) -> ! {
    if argumento == 1 {
        esgotar();
        sair(0);
    }
    proibidos();
    argumentos_ruins();
    objetos();
    carga();
    vazamento();
    let antes = quadros_livres();
    assert_eq!(rodar("geral", 1), 0);
    assert!(quadros_livres() >= antes, "a memória do processo não voltou");
    assert_eq!(rodar("invalido", 99), 0);
    diga!("[geral] tudo certo");
    sair(0)
}
