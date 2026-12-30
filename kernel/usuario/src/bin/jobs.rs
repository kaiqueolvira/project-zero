//! Prova da K05: portas de conclusão, avisos e limites de job, e variáveis por thread.
#![no_std]
#![no_main]

use basculante_usuario::*;
use core::sync::atomic::{AtomicU64, Ordering::SeqCst};

const PAGINA: u64 = 4096;
const MEGA: u64 = 1 << 20;

// O que o filho faz, no número baixo do argumento; o resto é o parâmetro.
const SAIR: u64 = 1;
const QUEBRAR: u64 = 2;
const GASTAR: u64 = 3;
const ALOCAR: u64 = 4;
const DORMIR: u64 = 5;

fn filho(faz: u64, n: u64) -> ! {
    match faz {
        // SAFETY: nenhuma: a falha é o que se quer.
        QUEBRAR => unsafe { core::ptr::without_provenance_mut::<u32>(8).write_volatile(1) },
        GASTAR => loop {
            core::hint::spin_loop();
        },
        ALOCAR => {
            // Pega de 64 em 64 KiB até ser recusado e conta quantos vieram.
            let mut vieram = 0;
            while vieram < 4096 {
                let r = alocar(64 << 10);
                if r < 0 {
                    assert_eq!(r, -7);
                    // Insistir não gera outro aviso.
                    assert_eq!(alocar(64 << 10), -7);
                    break;
                }
                vieram += 1;
            }
            sair(vieram)
        }
        DORMIR => dormir(n),
        _ => {}
    }
    sair(n as u32)
}

fn criar(faz: u64, n: u64) -> (i64, i64) {
    criar_processo_com("jobs", faz | n << 8, SUSPENSO).expect("filho")
}

fn numero(p: i64) -> u64 {
    propriedade(p, 7) as u64
}

/// Os próximos `n` avisos, como mensagem e processo.
fn avisos<const N: usize>(porta: i64) -> [(u64, u64); N] {
    let mut v = [(0, 0); N];
    for x in &mut v {
        let mut c = [Conclusao::default()];
        assert_eq!(tirar_conclusoes(porta, &mut c, 20_000), 1, "faltou aviso");
        assert_eq!(c[0].chave, 77);
        *x = (c[0].bytes, c[0].onde);
    }
    v
}
fn mais_nada(porta: i64) {
    assert_eq!(tirar_conclusoes(porta, &mut [Conclusao::default()], 100), 0, "aviso a mais");
}

fn novo_job() -> (i64, i64) {
    let (j, porta) = (criar_job(), criar_porta_de_conclusao(0));
    assert_eq!((ligar_porta(j, porta, 77), ligar_porta(j, porta, 77)), (0, -3));
    (j, porta)
}

/// Põe o filho no job e o solta.
fn entrar(j: i64, (p, t): (i64, i64)) -> i64 {
    assert_eq!((associar(j, p), retomar(t)), (0, 1));
    fechar(t);
    p
}

static PORTA: AtomicU64 = AtomicU64::new(0);
static ATENDIDOS: AtomicU64 = AtomicU64::new(0);

extern "C" fn atendente(eu: u64) -> ! {
    let mut feitos = 0;
    loop {
        let mut c = [Conclusao::default(); 3];
        match tirar_conclusoes(PORTA.load(SeqCst) as i64, &mut c, SEM_LIMITE) {
            // A porta fechou.
            -11 => sair_da_thread(feitos),
            n => {
                assert!(n > 0, "atendente {eu}: {n}");
                for a in &c[..n as usize] {
                    assert_eq!((a.chave, a.bytes, a.erro), (a.onde * 2, a.onde * 3, a.onde % 7));
                    ATENDIDOS.fetch_add(a.onde, SeqCst);
                    feitos += 1;
                }
            }
        }
    }
}

fn portas() {
    let p = criar_porta_de_conclusao(2);
    let mut c = [Conclusao::default(); 4];
    assert_eq!((tirar_conclusoes(p, &mut c, 0), tirar_conclusoes(p, &mut c, 30)), (0, 0));
    let a = |n: u64| Conclusao { chave: n * 2, bytes: n * 3, erro: n % 7, onde: n };
    assert_eq!((postar(p, a(1)), postar(p, a(2)), postar(p, a(3))), (0, 0, 0));
    assert_eq!((tirar_conclusoes(p, &mut c[..2], 0), c[0], c[1]), (2, a(1), a(2)));
    assert_eq!((tirar_conclusoes(p, &mut c, 0), c[0]), (1, a(3)));
    // Não é um objeto que se espere como os outros, e as outras coisas não são portas.
    let e = criar_evento("", true, true);
    assert_eq!((esperar_um(p, 0), postar(e, a(1))), (-2, -2));
    PORTA.store(p as u64, SeqCst);
    let t: [i64; 4] = core::array::from_fn(|i| criar_thread(atendente, i as u64));
    const N: u64 = 2000;
    for n in 1..=N {
        assert_eq!(postar(p, a(n)), 0);
        if n % 100 == 0 {
            dormir(1);
        }
    }
    while ATENDIDOS.load(SeqCst) != N * (N + 1) / 2 {
        dormir(5);
    }
    dormir(50);
    fechar(p);
    assert_eq!(esperar(&t, true, 10_000), 0);
    let feitos: [i64; 4] = t.map(codigo);
    assert_eq!(feitos.iter().sum::<i64>(), N as i64);
    diga!("[jobs] porta: {N} avisos entregues uma vez cada, por {} threads", feitos.iter().filter(|f| **f > 0).count());
}

static LUGAR: AtomicU64 = AtomicU64::new(0);
static PRONTAS: AtomicU64 = AtomicU64::new(0);
static SOLTOU: AtomicU64 = AtomicU64::new(0);

extern "C" fn com_variavel(eu: u64) -> ! {
    let n = LUGAR.load(SeqCst) as usize;
    assert_eq!(ler_lugar(n), Some(0), "thread nova começa com zero");
    assert!(por_lugar(n, 1000 + eu));
    let bloco = bloco_por_gs();
    // Trocas de thread e de processador não podem misturar os blocos.
    for i in 0..3000 {
        assert_eq!(bloco_por_gs(), bloco);
        assert_eq!(ler_lugar(n), Some(1000 + eu));
        if i % 16 == eu {
            dormir(1);
        } else {
            ceder();
        }
    }
    PRONTAS.fetch_add(1, SeqCst);
    while SOLTOU.load(SeqCst) == 0 {
        dormir(1);
    }
    assert_eq!(ler_lugar(n), Some(0), "o lugar foi solto e pedido de novo");
    sair_da_thread(0)
}

fn variaveis() {
    let n = pegar_lugar().expect("lugar");
    LUGAR.store(n as u64, SeqCst);
    assert!(por_lugar(n, 5));
    let t: [i64; 6] = core::array::from_fn(|i| criar_thread(com_variavel, i as u64));
    while PRONTAS.load(SeqCst) < 6 {
        assert_eq!(ler_lugar(n), Some(5));
        dormir(5);
    }
    assert!(soltar_lugar(n) && !soltar_lugar(n));
    assert_eq!(pegar_lugar(), Some(n));
    SOLTOU.store(1, SeqCst);
    assert_eq!(esperar(&t, true, 10_000), 0);
    assert_eq!(t.map(codigo), [0; 6]);
    assert_eq!((ler_lugar(1088), por_lugar(1088, 0)), (None, false));
    // O bloco precisa ser um endereço de programa.
    assert_eq!(chamar(128, 1, 1 << 47, 0, 0), -3);
    diga!("[jobs] variáveis: 6 threads, cada uma com a sua");
}

fn avisos_comuns() {
    let (j, porta) = novo_job();
    let (a, b) = (criar(SAIR, 5), criar(QUEBRAR, 0));
    let (na, nb) = (numero(a.0), numero(b.0));
    let a = entrar(j, a);
    assert_eq!(avisos(porta), [(6, na), (7, na), (4, 0)]);
    let b = entrar(j, b);
    assert_eq!(avisos(porta), [(6, nb), (8, nb), (4, 0)]);
    assert_eq!((codigo(a), codigo(b)), (5, 0xc000_0005));
    // Encerrar o job inteiro só avisa que ele ficou vazio.
    let c = criar(DORMIR, 60_000);
    let nc = numero(c.0);
    let c = entrar(j, c);
    assert_eq!(chamar(41, j as u64, 9, 0, 0), 0);
    assert_eq!((avisos(porta), codigo(c)), ([(6, nc), (4, 0)], 9));
    mais_nada(porta);
    diga!("[jobs] avisos: entrou, saiu, falhou e ficou vazio");
}

fn memoria() {
    let (j, porta) = novo_job();
    assert_eq!(limitar_job(j, MEMORIA_DO_PROCESSO, [0; 4]), -3);
    assert_eq!(limitar_job(j, MEMORIA_DO_PROCESSO, [4 * MEGA, 0, 0, 0]), 0);
    let p = criar(ALOCAR, 0);
    let n = numero(p.0);
    let p = entrar(j, p);
    assert_eq!(avisos(porta), [(6, n), (9, n), (7, n), (4, 0)]);
    let vieram = codigo(p) as u64;
    let [.., do_processo, do_job] = contas_do_job(j);
    assert!((40..64).contains(&vieram), "{vieram} blocos em 4 MiB");
    assert!(do_processo <= 4 * MEGA && do_processo > 4 * MEGA - (64 << 10), "{do_processo}");
    assert_eq!(do_job, do_processo);
    // No job inteiro, dois processos dividem o limite.
    let (j, porta) = novo_job();
    assert_eq!(limitar_job(j, MEMORIA_DO_JOB, [0, 6 * MEGA, 0, 0]), 0);
    let fica = entrar(j, criar(DORMIR, 60_000));
    let p = criar(ALOCAR, 0);
    let n = numero(p.0);
    let p = entrar(j, p);
    assert_eq!(avisos(porta), [(6, numero(fica)), (6, n), (10, n), (7, n)]);
    let [_, ativos, _, _, _, do_job] = contas_do_job(j);
    assert!(do_job <= 6 * MEGA && do_job > 6 * MEGA - (64 << 10), "{do_job}");
    assert_eq!(ativos, 1);
    encerrar(fica, 0);
    diga!("[jobs] memória: {vieram} blocos em 4 MiB, {} em 6 MiB para dois; {} páginas no pico", codigo(p), do_processo / PAGINA);
}

fn tempo() {
    const MS: u64 = 10_000;
    let (j, porta) = novo_job();
    assert_eq!(limitar_job(j, TEMPO_DO_PROCESSO, [0, 0, 200 * MS, 0]), 0);
    let (p, dorme) = (criar(GASTAR, 0), criar(DORMIR, 1000));
    let (n, d) = (numero(p.0), numero(dorme.0));
    let p = entrar(j, p);
    // Quem dorme não gasta: sai por conta própria.
    let dorme = entrar(j, dorme);
    assert_eq!(esperar_um(p, 30_000), 0);
    assert_eq!(codigo(p), 0xc000_0044);
    assert_eq!(esperar_um(dorme, 30_000), 0);
    assert_eq!(codigo(dorme), 1000);
    assert_eq!(avisos(porta), [(6, n), (6, d), (2, n), (7, d), (4, 0)]);
    let [total, ativos, terminados, gasto, ..] = contas_do_job(j);
    assert_eq!((total, ativos, terminados), (2, 0, 1));
    // Conta em pulsos: passa do limite menos de um, e quem dormiu quase não gastou.
    assert!((200 * MS..300 * MS).contains(&gasto), "{gasto}");

    // Dois processos somam o tempo do job; no fim dele, todos acabam.
    let (j, porta) = novo_job();
    let p = [criar(GASTAR, 0), criar(GASTAR, 0)].map(|p| entrar(j, p));
    assert_eq!(limitar_job(j, TEMPO_DO_JOB, [0, 0, 0, 300 * MS]), 0);
    assert_eq!(esperar(&p, true, 30_000), 0);
    assert_eq!(p.map(codigo), [0xc000_0044; 2]);
    assert_eq!(contas_do_job(j)[..3], [2, 0, 2]);
    let [.., fim, vazio] = avisos::<4>(porta);
    assert_eq!((fim, vazio), ((1, 0), (4, 0)));
    // Sem tempo, ele não aceita mais ninguém.
    let (outro, t) = criar(SAIR, 0);
    assert_eq!(associar(j, outro), -12);
    assert_eq!((encerrar(outro, 0), fechar(t)), (0, 0));
    mais_nada(porta);

    // Ou o job só avisa, uma vez, e segue.
    let (j, porta) = novo_job();
    assert_eq!(limitar_job(j, TEMPO_DO_JOB | SO_AVISAR, [0, 0, 0, 100 * MS]), 0);
    let p = criar(GASTAR, 0);
    let n = numero(p.0);
    let p = entrar(j, p);
    assert_eq!(avisos(porta), [(6, n), (1, 0)]);
    dormir(300);
    mais_nada(porta);
    assert_eq!((codigo(p), encerrar(p, 0)), (RODANDO, 0));
    diga!("[jobs] tempo: encerrado com {} ms de 200", gasto / MS);
}

#[no_mangle]
extern "C" fn inicio(a: u64) -> ! {
    if a != 0 {
        filho(a & 255, a >> 8);
    }
    portas();
    variaveis();
    avisos_comuns();
    memoria();
    tempo();
    diga!("[jobs] tudo certo");
    sair(0)
}
