//! Compara afinidade e aumento de prioridade com o Windows.

use crate::operacoes::Sorte;
use basculante_comum::estado::{Erro, Estado, Id};
use std::ffi::c_void;
use std::ptr::{null, null_mut};

type H = *mut c_void;
#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> H;
    fn CreateThread(a: *const c_void, pilha: usize, f: extern "system" fn(*mut c_void) -> u32, x: *mut c_void, opcoes: u32, id: *mut u32) -> H;
    fn TerminateThread(h: H, codigo: u32) -> i32;
    fn SetThreadAffinityMask(h: H, m: usize) -> usize;
    fn SetProcessAffinityMask(h: H, m: usize) -> i32;
    fn GetProcessAffinityMask(h: H, p: *mut usize, s: *mut usize) -> i32;
    fn SetThreadPriorityBoost(h: H, sem: i32) -> i32;
    fn GetThreadPriorityBoost(h: H, sem: *mut i32) -> i32;
    fn SetProcessPriorityBoost(h: H, sem: i32) -> i32;
    fn GetProcessPriorityBoost(h: H, sem: *mut i32) -> i32;
    fn GetLastError() -> u32;
}
extern "system" fn dormir(_: *mut c_void) -> u32 {
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1000));
    }
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Nova,
    Processo(u64),
    Thread(usize, u64),
    LerProcesso,
    Aumento(usize, bool),
    AumentoDoProcesso(bool),
    LerAumento(usize),
    LerAumentoDoProcesso,
}

pub fn rodar(total: u64, semente: u64) -> bool {
    let mut e = Estado::default();
    e.ligar_processadores(std::thread::available_parallelism().map_or(1, usize::from));
    let (p, _) = e.criar_processo(None).unwrap();
    let mut nossas: Vec<Id> = Vec::new();
    let mut deles: Vec<H> = Vec::new();
    let mut s = Sorte(semente);
    let mut ops = vec![Op::Nova, Op::LerProcesso, Op::LerAumentoDoProcesso, Op::Nova, Op::LerAumento(0)];
    for _ in 0..total {
        let t = s.ate(6);
        let m = match s.ate(8) {
            0 => 0,
            1 => 1 << s.ate(20),
            2 => 0xffff,
            _ => s.ate(64) as u64,
        };
        ops.push(match s.ate(14) {
            0 if deles.len() < 6 => Op::Nova,
            0..=2 => Op::Processo(m),
            3..=7 => Op::Thread(t, m),
            8 => Op::LerProcesso,
            9 => Op::Aumento(t, s.ate(2) == 0),
            10 => Op::AumentoDoProcesso(s.ate(2) == 0),
            11 | 12 => Op::LerAumento(t),
            _ => Op::LerAumentoDoProcesso,
        });
    }
    let mut certo = true;
    for (i, op) in ops.iter().enumerate() {
        if matches!(op, Op::Nova) && deles.len() >= 6 {
            continue;
        }
        let t = |t: usize| nossas.get(t).copied().unwrap_or(0);
        let n = match *op {
            Op::Nova => {
                nossas.push(e.criar_thread(p, 0, false).unwrap().0);
                Ok(0)
            }
            Op::Processo(m) => e.mudar_afinidade(p, m).map(|_| 0),
            Op::Thread(x, m) => e.mudar_afinidade_da_thread(t(x), m),
            Op::LerProcesso => e.afinidade(p).map(|(a, b)| a | b << 32),
            Op::Aumento(x, v) => e.mudar_aumento(t(x), v).map(|_| 0),
            Op::AumentoDoProcesso(v) => e.mudar_aumento_do_processo(p, v).map(|_| 0),
            Op::LerAumento(x) => e.sem_aumento(t(x)).map(u64::from),
            Op::LerAumentoDoProcesso => e.processo_sem_aumento(p).map(u64::from),
        }
        .map_err(|x| if x == Erro::Parametro { 87 } else { 6 });
        let h = |t: usize| deles.get(t).copied().unwrap_or(null_mut());
        // SAFETY: threads deste processo, que só dormem.
        let w = unsafe {
            let eu = GetCurrentProcess();
            let (mut a, mut b, mut c) = (0usize, 0usize, 0i32);
            let (ok, v) = match *op {
                Op::Nova => {
                    let x = CreateThread(null(), 1 << 16, dormir, null_mut(), 1 << 16, null_mut());
                    deles.push(x);
                    (1, 0)
                }
                Op::Processo(m) => (SetProcessAffinityMask(eu, m as usize), 0),
                Op::Thread(x, m) => {
                    let r = SetThreadAffinityMask(h(x), m as usize);
                    ((r != 0).into(), r as u64)
                }
                Op::LerProcesso => {
                    let r = GetProcessAffinityMask(eu, &mut a, &mut b);
                    (r, a as u64 | (b as u64) << 32)
                }
                Op::Aumento(x, v) => (SetThreadPriorityBoost(h(x), v.into()), 0),
                Op::AumentoDoProcesso(v) => (SetProcessPriorityBoost(eu, v.into()), 0),
                Op::LerAumento(x) => { let r = GetThreadPriorityBoost(h(x), &mut c); (r, c as u64) },
                Op::LerAumentoDoProcesso => { let r = GetProcessPriorityBoost(eu, &mut c); (r, c as u64) },
            };
            if ok != 0 { Ok(v) } else { Err(GetLastError()) }
        };
        if n != w {
            println!("DIFERENÇA na operação {i}\n  {:?}\n  nosso:   {n:x?}\n  Windows: {w:x?}", &ops[i.saturating_sub(8)..=i]);
            certo = false;
            break;
        }
    }
    // SAFETY: só estas threads, que não guardam nada.
    deles.iter().for_each(|t| unsafe { _ = TerminateThread(*t, 0) });
    certo
}
