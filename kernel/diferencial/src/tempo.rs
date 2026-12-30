//! Mede como o Windows divide o tempo de um núcleo: fatia, socorro a quem passa fome e aumento de
//! prioridade ao acordar. Só mede; os números escolhidos ficam em `comum`.

use std::ffi::c_void;
use std::ptr::null;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type H = *mut c_void;
#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentThread() -> H;
    fn GetCurrentProcess() -> H;
    fn SetPriorityClass(p: H, c: u32) -> i32;
    fn SetThreadAffinityMask(h: H, m: usize) -> usize;
    fn SetThreadPriority(h: H, n: i32) -> i32;
    fn SetThreadPriorityBoost(h: H, desliga: i32) -> i32;
    fn CreateEventW(a: *const c_void, manual: i32, sinal: i32, nome: *const u16) -> H;
    fn CreateMutexW(a: *const c_void, dono: i32, nome: *const u16) -> H;
    fn CreateSemaphoreW(a: *const c_void, atual: i32, maximo: i32, nome: *const u16) -> H;
    fn SetEvent(h: H) -> i32;
    fn ReleaseMutex(h: H) -> i32;
    fn ReleaseSemaphore(h: H, n: i32, antes: *mut i32) -> i32;
    fn WaitForSingleObject(h: H, ms: u32) -> u32;
}

fn preparar(nucleo: usize, nivel: i32) {
    // SAFETY: muda só a thread atual.
    unsafe {
        assert!(SetThreadAffinityMask(GetCurrentThread(), 1 << nucleo) != 0);
        assert!(SetThreadPriority(GetCurrentThread(), nivel) != 0);
    }
}

/// Gira por `t` e devolve os trechos em que esteve no processador: início e duração em ms.
fn trechos(nucleo: usize, nivel: i32, inicio: Instant, t: Duration) -> Vec<(f64, f64)> {
    preparar(nucleo, nivel);
    let mut v = Vec::new();
    let mut de = Instant::now();
    let mut antes = de;
    while antes - inicio < t {
        let a = Instant::now();
        if a - antes > Duration::from_micros(3000) {
            v.push(((de - inicio).as_secs_f64() * 1e3, (antes - de).as_secs_f64() * 1e3));
            de = a;
        }
        antes = a;
    }
    v.push(((de - inicio).as_secs_f64() * 1e3, (antes - de).as_secs_f64() * 1e3));
    v
}

fn juntas(nucleo: usize, niveis: &[i32], s: u64) -> Vec<Vec<(f64, f64)>> {
    let inicio = Instant::now();
    let t: Vec<_> = niveis
        .iter()
        .map(|&n| std::thread::spawn(move || trechos(nucleo, n, inicio, Duration::from_secs(s))))
        .collect();
    t.into_iter().map(|t| t.join().unwrap()).collect()
}

fn mostrar(nome: &str, v: &[Vec<(f64, f64)>]) {
    println!("{nome}");
    for t in v {
        let total: f64 = t.iter().map(|x| x.1).sum();
        let mut d: Vec<f64> = t.iter().map(|x| x.1).collect();
        d.sort_by(f64::total_cmp);
        let q = |p: usize| d[(d.len() - 1) * p / 100];
        let primeiros: Vec<String> = t.iter().take(12).map(|x| format!("{:.0}+{:.1}", x.0, x.1)).collect();
        println!("  {} trechos, {total:.0} ms no total; duração 10/50/90%: {:.1} {:.1} {:.1}; {}", t.len(), q(10), q(50), q(90), primeiros.join(" "));
    }
}

/// Tempo mediano, em ms, até a thread acordada rodar, com outra girando `diferenca` níveis acima.
fn acordar(nucleo: usize, qual: usize, diferenca: i32, sem_aumento: bool) -> f64 {
    // SAFETY: objetos sem nome, usados só aqui; os números servem em qualquer thread.
    unsafe {
        let h = match qual {
            0 => CreateEventW(null(), 0, 0, null()),
            1 => CreateSemaphoreW(null(), 0, 9, null()),
            _ => CreateMutexW(null(), 1, null()),
        } as usize;
        let fim = Arc::new(AtomicBool::new(false));
        let visto = Arc::new(AtomicU64::new(0));
        let base = Instant::now();
        let medidas = Arc::new(Mutex::new(Vec::new()));
        let (f, v) = (fim.clone(), visto.clone());
        let a = std::thread::spawn(move || {
            preparar(nucleo, -2);
            SetThreadPriorityBoost(GetCurrentThread(), sem_aumento.into());
            loop {
                WaitForSingleObject(h as H, u32::MAX);
                v.store(base.elapsed().as_micros() as u64, SeqCst);
                if qual == 2 {
                    ReleaseMutex(h as H);
                    // Dá tempo ao principal de tomar o mutex de volta.
                    while v.load(SeqCst) != 0 && !f.load(SeqCst) {
                        std::thread::sleep(Duration::from_millis(1));
                    }
                }
                if f.load(SeqCst) {
                    return;
                }
            }
        });
        let f = fim.clone();
        let b = std::thread::spawn(move || {
            preparar(nucleo, -2 + diferenca);
            while !f.load(SeqCst) {}
        });
        std::thread::sleep(Duration::from_millis(100));
        for _ in 0..9 {
            // Fora de compasso com o relógio do sistema.
            let espera = Instant::now();
            while espera.elapsed() < Duration::from_micros(43_700) {}
            visto.store(0, SeqCst);
            let t = base.elapsed().as_micros() as u64;
            match qual {
                0 => _ = SetEvent(h as H),
                1 => _ = ReleaseSemaphore(h as H, 1, std::ptr::null_mut()),
                _ => _ = ReleaseMutex(h as H),
            }
            let limite = Instant::now();
            while visto.load(SeqCst) == 0 && limite.elapsed() < Duration::from_millis(150) {
                std::hint::spin_loop();
            }
            let r = visto.load(SeqCst);
            medidas.lock().unwrap().push(if r == 0 { 150.0 } else { (r - t) as f64 / 1e3 });
            if qual == 2 {
                WaitForSingleObject(h as H, 3000);
                visto.store(0, SeqCst);
            }
        }
        fim.store(true, SeqCst);
        b.join().unwrap();
        SetEvent(h as H);
        ReleaseSemaphore(h as H, 1, std::ptr::null_mut());
        ReleaseMutex(h as H);
        a.join().unwrap();
        let mut m = medidas.lock().unwrap().clone();
        if std::env::var_os("MOSTRAR").is_some() {
            println!("    {m:.1?}");
        }
        m.sort_by(f64::total_cmp);
        m[m.len() / 2]
    }
}

pub fn rodar(nucleo: usize) {
    // SAFETY: tira o principal do núcleo medido e o deixa acima do resto.
    unsafe {
        SetThreadAffinityMask(GetCurrentThread(), 1 << (nucleo - 2));
        SetThreadPriority(GetCurrentThread(), 2);
    }
    if std::env::var_os("SO_ACORDAR").is_none() {
    mostrar("duas iguais, 3 s", &juntas(nucleo, &[0, 0], 3));
    mostrar("três iguais, 3 s", &juntas(nucleo, &[0, 0, 0], 3));
    mostrar("alta e baixa, 14 s", &juntas(nucleo, &[1, -1], 14));
    mostrar("duas altas e duas baixas, 14 s", &juntas(nucleo, &[1, 1, -1, -2], 14));
    }
    // Classe alta: os outros programas do computador não entram na conta.
    // SAFETY: muda só este processo.
    unsafe { assert!(SetPriorityClass(GetCurrentProcess(), 0x80) != 0) };
    for (q, nome) in ["evento", "semáforo", "mutex"].iter().enumerate() {
        for sem in [false, true] {
            let v: Vec<String> = (0..4).map(|d| format!("{:.2}", acordar(nucleo, q, d, sem))).collect();
            println!("{nome}, aumento {}: ms até rodar com outra 0, 1, 2 e 3 níveis acima: {}", if sem { "desligado" } else { "ligado" }, v.join(" "));
        }
    }
}
