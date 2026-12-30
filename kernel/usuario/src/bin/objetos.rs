//! Repete operações com objetos gravadas no Windows, com quatro threads, e exige as mesmas
//! respostas nas mesmas threads.
//!
//! O arquivo é feito por `basculante-diferencial <sorteios> <semente> gravar-objetos <arquivo>`.
#![no_std]
#![no_main]

use basculante_usuario::*;
use core::sync::atomic::{AtomicI64, AtomicU32, AtomicUsize, Ordering::SeqCst};

static DADOS: &[u8] = include_bytes!("../objetos.bin");
const THREADS: usize = 4;
const MAXIMO: usize = 100;
/// Todos os direitos de evento, mutex e semáforo. O Windows recusa bits que o tipo não tem.
const TODOS_OS_DIREITOS: [u32; 3] = [0x1f_0003, 0x1f_0001, 0x1f_0003];

static HANDLES: [AtomicI64; MAXIMO] = [const { AtomicI64::new(0) }; MAXIMO];
static QUANTOS: AtomicUsize = AtomicUsize::new(0);
/// Onde está o pedido de cada thread, o evento que a chama e a resposta: 0 é nenhuma, 1 é certo e
/// 2 é erro.
static PEDIDO: [AtomicUsize; THREADS] = [const { AtomicUsize::new(0) }; THREADS];
static VAI: [AtomicI64; THREADS] = [const { AtomicI64::new(0) }; THREADS];
static RESPOSTA: [[AtomicU32; 2]; THREADS] = [const { [const { AtomicU32::new(0) }; 2] }; THREADS];

fn ler(i: &mut usize) -> u32 {
    let (mut v, mut d) = (0, 0);
    loop {
        let b = DADOS[*i];
        *i += 1;
        v |= u32::from(b & 127) << d;
        d += 7;
        if b < 128 {
            return v;
        }
    }
}

/// Número do erro no Windows.
fn erro(e: i64) -> u32 {
    match e {
        -1 | -2 => 6,
        -3 => 87,
        -5 => 288,
        -8 => 2,
        -11 | -13 => 5,
        -4 => 298,
        e => panic!("erro inesperado {e}"),
    }
}

/// Lê uma operação: tipo, três argumentos e, em esperas, a lista de objetos.
fn pedido(i: &mut usize) -> (u32, [u32; 3], [usize; 8]) {
    let (tipo, a) = (ler(i), [ler(i), ler(i), ler(i)]);
    let mut lista = [0; 8];
    if tipo == 18 {
        lista[..a[0] as usize].iter_mut().for_each(|x| *x = ler(i) as usize);
    }
    (tipo, a, lista)
}

fn executar(onde: usize) -> i64 {
    let (tipo, [a, b, c], lista) = pedido(&mut { onde });
    let h = |i: usize| HANDLES.get(i).map_or(0, |h| h.load(SeqCst));
    let o = h(a as usize);
    let novo = |r: i64| {
        HANDLES[QUANTOS.fetch_add(1, SeqCst)].store(r.max(0) & 0xffff_ffff, SeqCst);
        r.min(0)
    };
    let nome = ["", "n1", "n2", "n3"][if tipo <= 3 { a as usize } else { 0 }];
    let com_sinal = |v: u32| v as i32 as u64;
    let limite = |sempre: u32| if sempre != 0 { SEM_LIMITE } else { 0 };
    match tipo {
        0 => novo(criar_evento(nome, b != 0, c != 0)),
        1 => novo(criar_mutex(nome, b != 0)),
        2 => novo(criar_semaforo(nome, com_sinal(b), com_sinal(c))),
        3 => novo(abrir(nome, b.into(), TODOS_OS_DIREITOS[b as usize].into())),
        4 => novo(duplicar(o, None)),
        5 => novo(duplicar(o, Some(b))),
        6 => {
            let (m, v) = [(b, 1), (c, 2)].iter().fold((0, 0), |(m, v), (x, bit)| match x {
                2 => (m, v),
                x => (m | bit, v | (bit * u64::from(*x))),
            });
            chamar(32, o as u64, m, v, 0)
        }
        7 => chamar(33, o as u64, 0, 0, 0),
        8 => {
            if let Some(x) = HANDLES.get(a as usize) {
                x.store(0, SeqCst);
            }
            fechar(o)
        }
        9 => chamar(8, o as u64, b.into(), 0, 0),
        10 => soltar_mutex(o),
        11 => soltar_semaforo(o, com_sinal(b)),
        12 => chamar(34, o as u64, h(b as usize) as u64, limite(c), 0),
        13 => suspender(o),
        14 => retomar(o),
        15 => sair_da_thread(a),
        16 => encerrar_thread(o, b),
        17 => codigo(o),
        18 => esperar(&lista.map(h)[..a as usize], b != 0, limite(c)),
        _ => panic!("arquivo estragado"),
    }
}

extern "C" fn trabalhar(eu: u64) -> ! {
    let eu = eu as usize;
    loop {
        assert_eq!(esperar_um(VAI[eu].load(SeqCst), SEM_LIMITE), 0);
        let r = executar(PEDIDO[eu].load(SeqCst));
        let (tipo, v) = if r < 0 { (2, erro(r)) } else { (1, r as u32) };
        RESPOSTA[eu][1].store(v, SeqCst);
        RESPOSTA[eu][0].store(tipo, SeqCst);
    }
}

type Respostas = [(u32, u32); THREADS];

/// Repete uma sequência. Diz onde ela termina e a primeira diferença.
fn sequencia(mut i: usize, ops: &mut u32) -> (usize, Option<(usize, Respostas, Respostas)>) {
    let mut threads = [0; THREADS];
    QUANTOS.store(THREADS, SeqCst);
    for t in 0..THREADS {
        VAI[t].store(criar_evento("", false, false), SeqCst);
        RESPOSTA[t][0].store(0, SeqCst);
        threads[t] = criar_thread(trabalhar, t as u64);
        HANDLES[t].store(duplicar(threads[t], None), SeqCst);
    }
    // Todas paradas: esperando o pedido, bloqueadas, suspensas ou encerradas.
    let assentar = || {
        for t in &threads {
            while propriedade(*t, 6) == 0 {
                ceder();
            }
        }
    };
    assentar();
    let mut diferenca = None;
    while i < DADOS.len() && DADOS[i] != 255 {
        let quem = ler(&mut i) as usize;
        let onde = i;
        pedido(&mut i);
        let dele: Respostas = core::array::from_fn(|_| match ler(&mut i) {
            0 => (0, 0),
            tipo => (tipo, ler(&mut i)),
        });
        if diferenca.is_some() {
            continue;
        }
        *ops += 1;
        PEDIDO[quem].store(onde, SeqCst);
        assert_eq!(mudar_evento(VAI[quem].load(SeqCst), true), 0);
        assentar();
        let nosso = core::array::from_fn(|t| match RESPOSTA[t][0].swap(0, SeqCst) {
            0 => (0, 0),
            tipo => (tipo, RESPOSTA[t][1].load(SeqCst)),
        });
        if nosso != dele {
            diferenca = Some((onde, nosso, dele));
        }
    }
    for t in 0..THREADS {
        encerrar_thread(threads[t], 0);
        assert_eq!((esperar_um(threads[t], 5000), fechar(threads[t])), (0, 0));
        fechar(VAI[t].load(SeqCst));
    }
    for h in &HANDLES[..QUANTOS.load(SeqCst)] {
        let h = h.swap(0, SeqCst);
        if h != 0 {
            chamar(32, h as u64, 2, 0, 0);
            assert_eq!(fechar(h), 0);
        }
    }
    (i, diferenca)
}

#[no_mangle]
extern "C" fn inicio(_: u64) -> ! {
    // A thread que controla passa na frente das outras só depois que elas param.
    mudar_nivel(ESTA_THREAD, -1);
    let (mut i, mut n, mut ops, mut variam) = (0, 0, 0, 0);
    while i < DADOS.len() {
        assert_eq!(ler(&mut i), 255);
        n += 1;
        // Como no Windows, threads que disputam o mesmo objeto podem ganhar em outra ordem.
        for vez in 1.. {
            let mut feitas = 0;
            let (fim, d) = sequencia(i, &mut feitas);
            let Some((onde, nosso, dele)) = d else {
                ops += feitas;
                variam += u32::from(vez > 1);
                i = fim;
                break;
            };
            if vez == 12 {
                let p = pedido(&mut { onde });
                panic!("sequência {n}, operação {feitas}: {p:?}\n  nosso:   {nosso:?}\n  Windows: {dele:?}");
            }
        }
    }
    diga!("[objetos] {ops} respostas iguais às do Windows, em {n} sequências, {variam} com ordem variável");
    sair(0)
}
