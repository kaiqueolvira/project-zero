//! Compara as variáveis por thread com as do Windows: pedir, soltar, ler e pôr, em várias threads.

use crate::operacoes::Sorte;
use basculante_comum::variaveis::{Bloco, Lugares, LUGARES};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

#[link(name = "kernel32")]
extern "system" {
    fn TlsAlloc() -> u32;
    fn TlsFree(n: u32) -> i32;
    fn TlsGetValue(n: u32) -> usize;
    fn TlsSetValue(n: u32, v: usize) -> i32;
    fn SetLastError(n: u32);
    fn GetLastError() -> u32;
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Pegar,
    Soltar(usize),
    Ler(usize),
    Por(usize, u64),
}
use Op::*;

/// Valor ou código de erro.
type Visto = Result<u64, u32>;

fn deles(op: Op) -> Visto {
    // SAFETY: só mexe em lugares que ninguém mais usa; `rodar` separou os dos outros.
    unsafe {
        SetLastError(0);
        let certo = |v: i32| if v != 0 { Ok(0) } else { Err(GetLastError()) };
        match op {
            Pegar => match TlsAlloc() {
                u32::MAX => Err(GetLastError()),
                n => Ok(n.into()),
            },
            Soltar(n) => certo(TlsFree(n as u32)),
            Ler(n) => {
                let v = TlsGetValue(n as u32);
                match GetLastError() {
                    0 => Ok(v as u64),
                    e => Err(e),
                }
            }
            Por(n, v) => certo(TlsSetValue(n as u32, v as usize)),
        }
    }
}

fn nosso(l: &mut Lugares, b: &mut Bloco, op: Op) -> Visto {
    match op {
        Pegar => l.pegar().inspect(|n| b.zerar(*n)).map(|n| n as u64).ok_or(8),
        Soltar(n) => if l.soltar(n) { Ok(0) } else { Err(87) },
        Ler(n) => b.ler(l, n).ok_or(87),
        Por(n, v) => if b.por(l, n, v) { Ok(0) } else { Err(87) },
    }
}

type Ponta = (Sender<Op>, Receiver<Visto>);

fn nova_thread() -> Ponta {
    let ((vai, recebe), (manda, volta)) = (channel(), channel());
    std::thread::spawn(move || recebe.into_iter().for_each(|op| _ = manda.send(deles(op))));
    (vai, volta)
}

pub fn rodar(segundos: u64, semente: u64) -> bool {
    // Os lugares que se consegue pegar são os livres; os outros são do programa e ficam de fora.
    let mut livres = Vec::new();
    while let Ok(n) = deles(Pegar) {
        livres.push(n as usize);
    }
    livres.iter().for_each(|n| assert_eq!(deles(Soltar(*n)), Ok(0)));
    livres.sort_unstable();
    let ocupados: Vec<usize> = (0..LUGARES).filter(|n| !livres.contains(n)).collect();
    println!("{} lugares livres e {} do próprio programa", livres.len(), ocupados.len());
    let fim = Instant::now() + Duration::from_secs(segundos);
    let (mut total, mut rodada) = (0, 0);
    loop {
        let mut s = Sorte(semente.wrapping_mul(1000) + rodada + 1);
        let mut l = Lugares::novo();
        // Os que não são nossos ficam em uso no modelo também.
        (0..LUGARES).for_each(|_| _ = l.pegar());
        livres.iter().for_each(|n| _ = l.soltar(*n));
        let mut threads: Vec<(Ponta, Box<Bloco>)> = (0..3).map(|_| (nova_thread(), Box::new(Bloco::novo()))).collect();
        // Uma rodada em cada quatro começa quase cheia, para passar do fim.
        let mut usados: Vec<usize> = Vec::new();
        let cheio = rodada % 4 == 3;
        for i in 0..3000 {
            let quem = s.ate(3);
            // Lugares fora da conta, livres ou em uso, nunca os do próprio programa.
            let n = match s.ate(8) {
                0 => LUGARES + s.ate(3),
                1 => livres[s.ate(livres.len())],
                _ if !usados.is_empty() => usados[s.ate(usados.len())],
                _ => livres[0],
            };
            let op = match s.ate(10) {
                _ if cheio && i < 1200 => Pegar,
                0 | 1 => Pegar,
                2 => Soltar(n),
                3..=6 => Ler(n),
                _ => Por(n, s.ate(1 << 40) as u64),
            };
            let ((vai, volta), b) = &mut threads[quem];
            vai.send(op).expect("thread viva");
            let (w, m) = (volta.recv().expect("resposta"), nosso(&mut l, b, op));
            total += 1;
            if w != m {
                println!("DIFERENÇA na rodada {rodada}, passo {i}, {op:?}: nosso {m:?}, Windows {w:?}");
                return false;
            }
            match (op, w) {
                (Pegar, Ok(n)) => usados.push(n as usize),
                (Soltar(n), Ok(_)) => usados.retain(|u| *u != n),
                _ => {}
            }
        }
        // Uma thread que nasce depois vê tudo zerado.
        let mut nova = (nova_thread(), Box::new(Bloco::novo()));
        for n in usados.iter().copied().take(20) {
            nova.0 .0.send(Ler(n)).expect("thread viva");
            let (w, m) = (nova.0 .1.recv().expect("resposta"), nosso(&mut l, &mut nova.1, Ler(n)));
            if w != m {
                println!("DIFERENÇA em thread nova, lugar {n}: nosso {m:?}, Windows {w:?}");
                return false;
            }
        }
        usados.into_iter().for_each(|n| assert_eq!(deles(Soltar(n)), Ok(0)));
        rodada += 1;
        if Instant::now() >= fim {
            break;
        }
    }
    println!("{total} operações em {rodada} rodadas, todas iguais");
    true
}
