//! Testes automáticos do kernel, vistos de dentro de um programa.
#![no_std]
#![no_main]

use basculante_comum::falhas::CASOS;
use basculante_usuario::*;
use core::sync::atomic::{AtomicI64, AtomicU64, Ordering::SeqCst};

static MUTEX: AtomicI64 = AtomicI64::new(0);
static SEMAFORO: AtomicI64 = AtomicI64::new(0);
static SOMA: AtomicU64 = AtomicU64::new(0);
static GIROS: [AtomicU64; 16] = [const { AtomicU64::new(0) }; 16];
static PARAR: AtomicU64 = AtomicU64::new(0);

fn terminar(h: i64) -> i64 {
    assert_eq!(esperar_um(h, 60_000), 0, "não terminou");
    let c = codigo(h);
    assert_eq!(fechar(h), 0);
    c
}

fn rodar(nome: &str, argumento: u64) -> i64 {
    let h = criar_processo(nome, argumento);
    assert!(h > 0, "não criou {nome}: {h}");
    terminar(h)
}

/// Cada ação proibida mata só quem a fez, com o mesmo código que o Windows dá.
fn proibidos() {
    let mut sem_aviso = 0;
    for (caso, (nome, esperado)) in CASOS.iter().enumerate() {
        let c = rodar("invalido", caso as u64);
        // O processador imitado pelo QEMU não tem os avisos de erro do SSE; os de verdade têm.
        if c == 0 && nome.starts_with("SSE: ") {
            sem_aviso += 1;
            continue;
        }
        assert_eq!(c, i64::from(*esperado), "{nome}: {c:#x} em vez de {esperado:#x}");
    }
    assert_eq!(rodar("invalido", 99), 0);
    assert!(sem_aviso == 0 || sem_aviso == 5, "avisos do SSE pela metade");
    let n = CASOS.len() - sem_aviso;
    diga!("[geral] {n} ações proibidas com o código do Windows, {sem_aviso} sem aviso do processador");
}

/// Chamadas com argumentos ruins devolvem erro e não matam ninguém.
fn argumentos_ruins() {
    const MEMORIA: i64 = -6;
    for e in [0, 0xffff_8000_0000_0000, 0x7fff_fffe_ffff, u64::MAX - 1, 0x8000_0000_0000] {
        assert_eq!(chamar(1, e, 4, 0, 0), MEMORIA, "escrever de {e:#x}");
        assert_eq!(chamar(11, e, 1, 0, 0), MEMORIA, "esperar em {e:#x}");
    }
    assert_eq!(chamar(1, inicio as *const () as u64, 1 << 40, 0, 0), -3);
    // O kernel não grava por nós em página só de leitura.
    assert_eq!(chamar(26, 0, inicio as *const () as u64, 0, 0), MEMORIA);
    assert_eq!(chamar(26, 0, 0xffff_ffff_8000_0000, 0, 0), MEMORIA);
    for h in [0, 1, 3, 4000, 1 << 32 | 4] {
        assert_eq!(chamar(12, h, 0, 0, 0), -1);
    }
    assert_eq!((fechar(ESTE_PROCESSO), fechar(ESTA_THREAD)), (0, 0));
    assert_eq!(criar_processo("nada", 0), -8);
    assert_eq!(chamar(13, 0xffff_8000_0000_0000, 0, 0, 0), -3);
    assert_eq!(chamar(13, 0x40_0000, 0, u64::MAX, 0), -3);
    assert_eq!(chamar(3, SEM_LIMITE, 0, 0, 0), -3);
    assert_eq!(chamar(47, 0x1000, 0, 0, 0), MEMORIA);
    assert_eq!((mudar_nivel(ESTA_THREAD, 5), propriedade(ESTA_THREAD, 0)), (-3, -2));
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
    // Devolve quantos havia, e outra thread pode ter acabado antes.
    assert!((0..4).contains(&soltar_semaforo(SEMAFORO.load(SeqCst), 1)));
    sair_da_thread(7)
}

extern "C" fn abandonar(_: u64) -> ! {
    esperar_um(MUTEX.load(SeqCst), SEM_LIMITE);
    sair_da_thread(0)
}

fn objetos() {
    MUTEX.store(criar_mutex("", false), SeqCst);
    let s = criar_semaforo("", 0, 4);
    SEMAFORO.store(s, SeqCst);
    let t: [i64; 4] = core::array::from_fn(|i| criar_thread(somar, i as u64));
    for _ in 0..4 {
        assert_eq!(esperar_um(s, 60_000), 0);
    }
    assert_eq!(esperar(&t, true, 20_000), 0);
    assert_eq!(SOMA.load(SeqCst), 2000);
    for h in t {
        assert_eq!((codigo(h), fechar(h)), (7, 0));
    }

    let m = MUTEX.load(SeqCst);
    let t = criar_thread(abandonar, 0);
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
    assert_eq!(criar_mutex("sinal", false), -2);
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

/// Mais threads ocupadas do que processadores: dividem o tempo, e a de prioridade baixa avança.
fn carga() {
    let n = sistema(5) as usize;
    PARAR.store(0, SeqCst);
    let mut t = [0; 16];
    // Todas em um processador só; o outro teste usa todos.
    for (i, nivel) in [(0, 1), (1, 1), (2, -2)] {
        t[i] = criar_suspensa(queimar, i as u64, 0);
        assert_eq!((mudar_nivel(t[i], nivel), mudar_propriedade(t[i], 3, 1)), (0, (1 << n) - 1));
    }
    assert_eq!((mudar_nivel(ESTA_THREAD, 2), mudar_propriedade(ESTA_THREAD, 3, 1)), (0, (1 << n) - 1));
    t[..3].iter().for_each(|h| assert_eq!(retomar(*h), 1));
    let antes = agora();
    dormir(6000);
    let atraso = agora() - antes - 6000;
    let g = [0, 1, 2].map(|i: usize| GIROS[i].load(SeqCst));
    PARAR.store(1, SeqCst);
    assert_eq!(esperar(&t[..3], true, 20_000), 0);
    t[..3].iter().for_each(|h| assert_eq!(fechar(*h), 0));
    diga!("[geral] giros {g:?}, atraso {atraso} ms");
    assert!(g[2] > 0, "a prioridade baixa passou fome");
    assert!(g[2] < g[0] / 4 && g[2] < g[1] / 4, "a prioridade não foi respeitada");
    assert!(g[0] < g[1] * 2 && g[1] < g[0] * 2, "divisão desigual");
    assert!(atraso <= 100, "a prioridade alta esperou demais");
    assert_eq!(mudar_propriedade(ESTA_THREAD, 3, (1 << n) - 1), 1);
    mudar_nivel(ESTA_THREAD, 0);
}

/// Contador do processador, para medir mais fino do que a hora do kernel.
fn contador() -> u64 {
    // SAFETY: só lê o contador, que o kernel deixa aberto aos programas.
    unsafe { core::arch::x86_64::_rdtsc() }
}

/// Uma espera nunca encurta e atrasa menos de um pulso, como medimos no Windows.
fn esperas() {
    let virada = || {
        let h = agora();
        while agora() == h {}
        (agora(), contador())
    };
    let (h0, c0) = virada();
    dormir(500);
    let (h1, c1) = virada();
    let por_ms = (c1 - c0) / (h1 - h0);
    // Um computador ocupado atrasa o processador imitado de vez em quando; um erro nosso, sempre.
    let mut chances = 3;
    let mut lista = [1, 16, 20, 50].into_iter().peekable();
    while let Some(&ms) = lista.peek() {
        // Começa em pontos diferentes do pulso.
        let mut v: [u64; 15] = core::array::from_fn(|i| {
            let c = contador();
            while contador() - c < por_ms * i as u64 {}
            let c = contador();
            dormir(ms);
            (contador() - c) * 10 / por_ms
        });
        v.sort_unstable();
        // A folga de 2% é do ajuste entre os dois relógios.
        diga!("[geral] espera de {ms} ms: de {} a {} décimos, metade até {}", v[0], v[14], v[7]);
        assert!(v[0] * 102 >= ms * 1000, "a espera encurtou");
        // Pela metade, porque o computador ocupado pode atrasar uma ou outra.
        if v[7] <= ms * 10 + 160 {
            lista.next();
        } else {
            chances -= 1;
            assert!(chances > 0, "a espera passou de um pulso");
        }
    }
}

static ONDE: AtomicU64 = AtomicU64::new(0);

/// Conta em quais processadores já rodou.
extern "C" fn passear(_: u64) -> ! {
    while PARAR.load(SeqCst) == 0 {
        ONDE.fetch_or(1 << sistema(6), SeqCst);
    }
    sair_da_thread(0)
}

/// Uma thread por processador, ao mesmo tempo, e a memória de um vista pelos outros.
fn processadores() {
    let n = sistema(5) as usize;
    PARAR.store(0, SeqCst);
    let mut t = [0; 16];
    t[..n].iter_mut().for_each(|h| *h = criar_thread(passear, 0));
    dormir(500);
    // Tirar o acesso de uma página vale na hora em todos os processadores.
    let p = alocar(4096) as u64;
    for _ in 0..200 {
        // SAFETY: página nossa, gravável neste momento.
        unsafe { (p as *mut u64).write_volatile(1) };
        assert_eq!((proteger(p, 4096, 2), proteger(p, 4096, 4)), (4, 2));
    }
    PARAR.store(1, SeqCst);
    assert_eq!(esperar(&t[..n], true, 20_000), 0);
    t[..n].iter().for_each(|h| assert_eq!(fechar(*h), 0));
    assert_eq!(ONDE.load(SeqCst), (1 << n) - 1, "algum processador ficou parado");
    // Presa a um, só roda nele.
    for i in 0..n {
        assert!(mudar_propriedade(ESTA_THREAD, 3, 1 << i) > 0);
        ceder();
        assert_eq!(sistema(6), i as i64);
    }
    assert!(mudar_propriedade(ESTA_THREAD, 3, (1 << n) - 1) > 0);
    assert_eq!(mudar_propriedade(ESTA_THREAD, 3, 1 << n), -3);
    diga!("[geral] {n} processadores usados ao mesmo tempo");
}

extern "C" fn descer(n: u64) -> ! {
    #[inline(never)]
    fn mais(n: u64) -> u64 {
        let b = core::hint::black_box([n as u8; 1000]);
        if n == 0 { b[1].into() } else { mais(n - 1) + u64::from(core::hint::black_box(b)[0]) }
    }
    mais(n);
    sair_da_thread(3)
}

static SOBROU: AtomicU64 = AtomicU64::new(0);

/// Usa cerca de 3 KiB da pilha em cada volta.
#[inline(never)]
fn gastar(n: u64) {
    let mut b = [0u8; 3000];
    core::hint::black_box(&mut b);
    if n > 0 {
        gastar(n - 1);
    }
    core::hint::black_box(&mut b);
}

/// O tratador recebe o estouro na própria pilha e ainda tem nela o que a thread pediu.
extern "C" fn no_estouro(f: &mut Falha) -> ! {
    assert_eq!(f.codigo, 0xc000_00fd);
    gastar(18);
    SOBROU.fetch_add(1, SeqCst);
    sair_da_thread(9)
}

extern "C" fn com_garantia(n: u64) -> ! {
    // Mais do que cabe acima da guarda não vale e nada muda.
    assert_eq!((garantir_pilha(0), garantir_pilha(1 << 20), garantir_pilha(0)), (0, -3, 0));
    assert_eq!((garantir_pilha(1), garantir_pilha(n), garantir_pilha(0)), (0, 8192, n as i64));
    descer(5000)
}

/// Controle de threads e processos: suspensão, fim forçado, pilhas, heranças e jobs.
fn controle() {
    tratar_falhas(no_estouro);
    let t = criar_thread(com_garantia, 65536);
    assert_eq!((esperar_um(t, 10_000), codigo(t), fechar(t), SOBROU.load(SeqCst)), (0, 9, 0, 1));
    chamar(46, 0, 0, 0, 0);
    // Pilha que cresce sozinha até perto do fim da reserva.
    let t = criar_thread(descer, 450);
    assert_eq!((esperar_um(t, 10_000), codigo(t), fechar(t)), (0, 3, 0));

    PARAR.store(0, SeqCst);
    let t = criar_suspensa(queimar, 5, 0);
    dormir(50);
    assert_eq!((GIROS[5].load(SeqCst), codigo(t)), (0, RODANDO));
    assert_eq!((suspender(t), retomar(t), retomar(t), retomar(t)), (1, 2, 1, 0));
    while GIROS[5].load(SeqCst) == 0 {
        ceder();
    }
    assert_eq!(suspender(t), 0);
    let parado = GIROS[5].load(SeqCst);
    dormir(50);
    assert_eq!(GIROS[5].load(SeqCst), parado, "andou suspensa");
    assert_eq!((encerrar_thread(t, 77), esperar_um(t, 1000), codigo(t)), (0, 0, 77));
    assert_eq!((suspender(t), fechar(t)), (-11, 0));

    // Um processo com a thread principal parada só começa quando deixam.
    let (p, t) = criar_processo_com("invalido", 99, SUSPENSO).expect("suspenso");
    assert_eq!((esperar_um(p, 50), codigo(p)), (TEMPO_ESGOTADO, RODANDO));
    assert_eq!((retomar(t), fechar(t), terminar(p)), (1, 0, 0));

    let job = |a, b, c| chamar(a, b, c, 0, 0);
    let j = chamar(39, 0, 0, 0, 0);
    assert!(j > 0);
    let j = j as u64;
    // No máximo dois ativos; fechar o job encerra todos.
    assert_eq!(job(42, j, 1 << 33 | 1 << 32 | 2), 0);
    let novo = || criar_processo_com("alterna", b'X'.into(), SUSPENSO).expect("processo do job");
    let v = [novo(), novo(), novo()];
    assert_eq!(v.map(|(p, _)| job(40, j, p as u64)), [0, 0, -12]);
    assert_eq!((job(43, j, 0), job(44, v[0].0 as u64, j), job(44, v[2].0 as u64, j)), (2 << 32 | 2 << 16, 1, 0));
    assert_eq!(fechar(j as i64), 0);
    assert_eq!(esperar(&[v[0].0, v[1].0], true, 5000), 0);
    assert_eq!((codigo(v[0].0), codigo(v[2].0)), (0, RODANDO));
    encerrar(v[2].0, 5);
    assert_eq!(terminar(v[2].0), 5);
    [v[0].0, v[1].0, v[0].1, v[1].1, v[2].1].iter().for_each(|h| assert_eq!(fechar(*h), 0));
    diga!("[geral] pilhas, suspensão, fim forçado e jobs certos");
}

/// Filho que recebe handles herdados e divide uma seção com o pai.
fn herdeiro(herdado: i64, outro: i64) -> ! {
    assert_eq!((mudar_evento(herdado, true), mudar_evento(outro, true)), (0, -1));
    // Quem abriu a seção pelo nome efetiva duas páginas, com a proteção que quiser para si.
    let r = mapear(abrir("reservada", 4, 6), 6, 0, 0, 0) as u64;
    assert_eq!(alocar_em(r + 5 * 4096, 8192, 0x1000, 4), (r + 5 * 4096) as i64);
    // SAFETY: página nossa, recém-efetivada.
    unsafe { ((r + 5 * 4096) as *mut u64).write_volatile(42) };
    assert_eq!(proteger(r + 5 * 4096, 4096, 2), 4);
    let s = abrir("dividida", 4, 6);
    let (copia, igual) = (mapear(s, 1, 0, 0, 0) as *mut u64, mapear(s, 6, 0, 0, 0) as *mut u64);
    // SAFETY: duas visões nossas da mesma seção: uma só copia ao gravar, a outra é a de todos.
    unsafe {
        assert_eq!((copia.read_volatile(), igual.read_volatile()), (7, 7));
        copia.write_volatile(8);
        igual.add(512).write_volatile(9);
        assert_eq!((copia.read_volatile(), igual.read_volatile()), (8, 7));
        assert_eq!(copia.add(512).read_volatile(), 9);
    }
    sair(0)
}

fn heranca() {
    let herdado = chamar(5, 0, 0, 0x101, 0);
    let outro = criar_evento("", true, false);
    let s = criar_secao("dividida", 8192, 4);
    let v = mapear(s, 6, 0, 0, 0) as *mut u64;
    // SAFETY: visão nossa, gravável.
    unsafe { v.write_volatile(7) };
    // Uma seção que só reserva não promete memória: esta é maior do que tudo o que há.
    let livres = sistema(1);
    let reservada = criar_secao("reservada", 1 << 32, 4 | 0x400_0000);
    let r = mapear(reservada, 6, 0, 0, 0) as u64;
    assert_eq!((sistema(1), consultar(r).map(|c| (c[3], c[4], c[5]))), (livres, Ok((1 << 32, 0x2000, 0))));
    let argumento = 2 | (herdado as u64) << 8 | (outro as u64) << 32;
    let (p, t) = criar_processo_com("geral", argumento, HERDAR).expect("herdeiro");
    assert_eq!((fechar(t), terminar(p)), (0, 0));
    assert_eq!((esperar_um(herdado, 0), esperar_um(outro, 0)), (0, TEMPO_ESGOTADO));
    // SAFETY: como acima.
    unsafe { assert_eq!((v.read_volatile(), v.add(512).read_volatile()), (7, 9)) };
    dormir(50);
    // As páginas que o outro efetivou valem aqui, com a proteção desta visão, e continuam sem ele.
    let c = [0, 5, 6, 7].map(|i| consultar(r + i * 4096).map(|c| (c[4], c[5])));
    assert_eq!(c, [Ok((0x2000, 0)), Ok((0x1000, 4)), Ok((0x1000, 4)), Ok((0x2000, 0))]);
    // SAFETY: páginas efetivadas da visão.
    unsafe { assert_eq!((((r + 5 * 4096) as *const u64).read_volatile(), ((r + 6 * 4096) as *const u64).read_volatile()), (42, 0)) };
    let outra = mapear(reservada, 4, 0, 0x8000, 0) as u64;
    // SAFETY: como acima, em uma visão nova.
    unsafe { assert_eq!(((outra + 5 * 4096) as *const u64).read_volatile(), 42) };
    assert_eq!(sistema(1), livres - 2);
    assert_eq!((desmapear(r), desmapear(outra), fechar(reservada), sistema(1)), (0, 0, 0, livres));
    assert_eq!(desmapear(v as u64), 0);
    [herdado, outro, s].iter().for_each(|h| assert_eq!(fechar(*h), 0));
    diga!("[geral] herança de handles, seção dividida e cópia ao gravar certas");
}

/// Criar e destruir processos muitas vezes não consome memória.
fn vazamento() {
    // A primeira rodada enche as listas internas do kernel.
    (0..6).for_each(|_| { rodar("invalido", 0); });
    dormir(50);
    let antes = (sistema(0), sistema(1));
    for i in 0..40 {
        rodar("invalido", if i % 2 == 0 { 0 } else { 99 });
    }
    // Encerrado por outro no meio do trabalho.
    let h = criar_processo("alterna", b'X'.into());
    dormir(50);
    assert_eq!((encerrar(h, 0xffff_fff9), esperar_um(h, 5000), codigo(h)), (0, 0, 0xffff_fff9));
    fechar(h);
    dormir(50);
    let depois = (sistema(0), sistema(1));
    assert!(depois.0 >= antes.0 - 2 && depois.1 == antes.1, "sumiu memória: {antes:?} {depois:?}");
    diga!("[geral] 41 processos criados e destruídos sem perder memória");
}

/// Gastar toda a memória dá erro, e ela volta quando o processo termina.
fn esgotar() {
    let antes = sistema(0);
    let mut total = 0u64;
    let erro = loop {
        let r = alocar(8 << 20);
        if r < 0 {
            break r;
        }
        // Usa de verdade: a promessa precisa ser cumprida.
        for i in (0..8 << 20).step_by(4096) {
            // SAFETY: memória recém-recebida.
            unsafe { ((r as u64 + i) as *mut u64).write_volatile(i) };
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
    if argumento & 0xff == 2 {
        herdeiro((argumento >> 8 & 0xff_ffff) as i64, (argumento >> 32) as i64);
    }
    proibidos();
    argumentos_ruins();
    objetos();
    processadores();
    esperas();
    carga();
    controle();
    heranca();
    vazamento();
    // A primeira vez enche as listas internas do kernel, que ficam para reuso.
    assert_eq!(rodar("geral", 1), 0);
    dormir(50);
    let antes = sistema(0);
    assert_eq!(rodar("geral", 1), 0);
    dormir(50);
    let depois = sistema(0);
    assert!(depois >= antes - 2, "a memória não voltou: {antes} quadros, depois {depois}");
    assert_eq!(rodar("invalido", 99), 0);
    diga!("[geral] tudo certo");
    sair(0)
}
