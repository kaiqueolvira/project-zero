//! Pedidos pendentes e cancelamento no Windows (Microsoft Learn, "Synchronous and Asynchronous
//! I/O" e "Canceling Pending I/O Operations"). A tabela `REGRAS` é a que o nosso kernel segue em
//! `usuario/src/bin/espera_disco.rs`. Um pipe vazio garante que a leitura fique pendente.

use std::ffi::c_void;
use std::ptr::{null, null_mut};

type H = usize;
const RUIM: H = usize::MAX;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Sobreposto {
    situacao: usize,
    feitos: usize,
    pos: u64,
    evento: H,
}

#[allow(clashing_extern_declarations, improper_ctypes)]
#[link(name = "kernel32")]
extern "system" {
    fn CreateNamedPipeW(n: *const u16, modo: u32, tipo: u32, max: u32, a: u32, b: u32, t: u32, s: *const c_void) -> H;
    fn CreateFileW(n: *const u16, acesso: u32, comp: u32, s: *const c_void, d: u32, f: u32, m: H) -> H;
    fn CloseHandle(h: H) -> i32;
    fn ReadFile(h: H, b: *mut u8, n: u32, feitos: *mut u32, o: *mut Sobreposto) -> i32;
    fn WriteFile(h: H, b: *const u8, n: u32, feitos: *mut u32, o: *mut Sobreposto) -> i32;
    fn CancelIoEx(h: H, o: *mut Sobreposto) -> i32;
    fn CancelIo(h: H) -> i32;
    fn CancelSynchronousIo(t: H) -> i32;
    fn GetOverlappedResult(h: H, o: *mut Sobreposto, n: *mut u32, espera: i32) -> i32;
    fn CreateEventW(a: *const c_void, manual: i32, sinal: i32, nome: *const u16) -> H;
    fn WaitForSingleObject(h: H, ms: u32) -> u32;
    fn CreateThread(a: *const c_void, pilha: usize, f: extern "system" fn(*mut Tarefa) -> u32, x: *mut Tarefa, o: u32, id: *mut u32) -> H;
    fn GetLastError() -> u32;
    fn SetLastError(e: u32);
    fn Sleep(ms: u32);
}

#[repr(C)]
struct Tarefa {
    h: H,
    o: Sobreposto,
    b: [u8; 64],
    r: (i32, u32),
    /// Sai logo depois de pedir.
    sincrona: bool,
}

extern "system" fn ler_na_thread(t: *mut Tarefa) -> u32 {
    // SAFETY: a tarefa vive até a thread acabar.
    unsafe {
        let t = &mut *t;
        let mut n = 0;
        let o = if t.sincrona { null_mut() } else { &raw mut t.o };
        t.r = (ReadFile(t.h, t.b.as_mut_ptr(), 64, &mut n, o), 0);
        t.r.1 = GetLastError();
    }
    0
}

/// O que se observa e o valor esperado, medido no Windows 11.
const REGRAS: [(&str, u32); 22] = [
    ("pedir devolve erro 'pendente'", 997),
    ("o evento é desligado ao pedir", 258),
    ("perguntar antes do fim", 996),
    ("cancelar outro pedido não acha nada", 1168),
    ("cancelar um pedido", 0),
    ("o evento liga ao cancelar", 0),
    ("resultado do cancelado", 995),
    ("bytes do cancelado", 0),
    ("cancelar de novo", 1168),
    ("os outros continuam pendentes", 996),
    ("cancelar tudo", 0),
    ("resultado de cada um", 995),
    ("CancelIo de outra thread não acha, mas não é erro", 0),
    ("e o pedido continua", 996),
    ("fim da thread cancela o que ela pediu", 995),
    // Um pipe sem ponta dá 109. Em arquivo não há como garantir a espera aqui; lá damos 995.
    ("fechar o último handle termina o pedido", 109),
    ("leitura que espera, cancelada por outra thread", 995),
    ("cancelar thread sem leitura", 1168),
    ("o arquivo começa sinalizado", 0),
    ("sem evento, o arquivo sinaliza no fim", 0),
    ("e é desligado no pedido seguinte", 258),
    ("fechar uma cópia do handle não cancela", 996),
];

pub fn rodar() -> bool {
    let mut visto: Vec<u32> = Vec::new();
    // SAFETY: os buffers e as estruturas vivem até o fim da função, e todo pedido termina antes.
    unsafe {
        let nome = |n: u32| -> Vec<u16> {
            format!("\\\\.\\pipe\\basculante-{}-{n}", std::process::id()).encode_utf16().chain([0]).collect()
        };
        let par = |n: u32, sobreposto: bool| {
            let modo = 3 | if sobreposto { 0x4000_0000 } else { 0 };
            let a = CreateNamedPipeW(nome(n).as_ptr(), modo, 0, 1, 4096, 4096, 0, null());
            let b = CreateFileW(nome(n).as_ptr(), 0xc000_0000, 0, null(), 3, 0, 0);
            assert!(a != RUIM && b != RUIM);
            (a, b)
        };
        let codigo = |ok: i32| if ok != 0 { 0 } else { GetLastError() };
        let (a, b) = par(1, true);
        let ev = |sinal| CreateEventW(null(), 1, sinal, null());
        let mut o = [Sobreposto::default(); 4];
        o.iter_mut().for_each(|o| o.evento = ev(1));
        let mut dados = [0u8; 64];
        let (p, mut n) = (dados.as_mut_ptr(), 0u32);
        SetLastError(0);
        let resultado = |h: H, o: *mut Sobreposto| {
            let mut n = 0;
            codigo(GetOverlappedResult(h, o, &mut n, 0))
        };

        visto.push(codigo(ReadFile(a, p, 64, null_mut(), &mut o[0])));
        visto.push(WaitForSingleObject(o[0].evento, 0));
        visto.push(resultado(a, &mut o[0]));
        ReadFile(a, p, 64, null_mut(), &mut o[1]);
        ReadFile(a, p, 64, null_mut(), &mut o[2]);
        visto.push(codigo(CancelIoEx(a, &mut o[3])));
        visto.push(codigo(CancelIoEx(a, &mut o[1])));
        visto.push(WaitForSingleObject(o[1].evento, 1000));
        visto.push(resultado(a, &mut o[1]));
        GetOverlappedResult(a, &mut o[1], &mut n, 0);
        visto.push(n);
        visto.push(codigo(CancelIoEx(a, &mut o[1])));
        visto.push(resultado(a, &mut o[2]));
        visto.push(codigo(CancelIoEx(a, null_mut())));
        WaitForSingleObject(o[0].evento, 1000);
        WaitForSingleObject(o[2].evento, 1000);
        assert_eq!(resultado(a, &mut o[0]), resultado(a, &mut o[2]));
        visto.push(resultado(a, &mut o[0]));

        // CancelIo só alcança os pedidos da própria thread.
        let mut t = Tarefa { h: a, o: Sobreposto { evento: ev(0), ..Default::default() }, b: [0; 64], r: (0, 0), sincrona: false };
        ReadFile(a, p, 64, null_mut(), &mut o[0]);
        let ha = a;
        let (r, continua) = std::thread::scope(|e| {
            let po = &raw mut o[0] as usize;
            e.spawn(move || (codigo(CancelIo(ha)), codigo(GetOverlappedResult(ha, po as *mut Sobreposto, &mut 0, 0)))).join().unwrap()
        });
        visto.push(r);
        visto.push(continua);
        CancelIoEx(a, null_mut());

        let th = CreateThread(null(), 0, ler_na_thread, &mut t, 0, null_mut());
        WaitForSingleObject(th, 5000);
        WaitForSingleObject(t.o.evento, 1000);
        visto.push(resultado(a, &mut t.o));

        // Fechar com um pedido no ar. A situação fica na estrutura.
        let (c, d) = par(2, true);
        ReadFile(c, p, 64, null_mut(), &mut o[0]);
        CloseHandle(c);
        WaitForSingleObject(o[0].evento, 1000);
        visto.push(resultado(a, &mut o[0]));
        CloseHandle(d);

        // Leitura comum, parada em outra thread.
        let (e, f) = par(3, false);
        let mut t = Tarefa { h: e, o: Sobreposto::default(), b: [0; 64], r: (0, 0), sincrona: true };
        let th = CreateThread(null(), 0, ler_na_thread, &mut t, 0, null_mut());
        while CancelSynchronousIo(th) == 0 {
            Sleep(1);
        }
        WaitForSingleObject(th, 5000);
        visto.push((&raw const t.r.1).read_volatile());
        visto.push(codigo(CancelSynchronousIo(usize::MAX - 1)));
        CloseHandle(e);
        CloseHandle(f);

        let (g, i) = par(4, true);
        visto.push(WaitForSingleObject(g, 0));
        o[0] = Sobreposto::default();
        ReadFile(g, p, 64, null_mut(), &mut o[0]);
        WriteFile(i, b"x".as_ptr(), 1, &mut n, null_mut());
        visto.push(WaitForSingleObject(g, 1000));
        ReadFile(g, p, 64, null_mut(), &mut o[0]);
        visto.push(WaitForSingleObject(g, 0));
        let mut copia = std::mem::zeroed();
        assert!(DuplicateHandle(RUIM, g, RUIM, &mut copia, 0, 0, 2) != 0);
        CloseHandle(copia);
        visto.push(resultado(g, &mut o[0]));
        for h in [g, i, a, b] {
            CloseHandle(h);
        }
        Sleep(20);
    }
    let mut certo = true;
    for ((nome, esperado), v) in REGRAS.iter().zip(&visto) {
        println!("{} {nome}: {v}{}", if esperado == v { "igual" } else { "DIFERENTE" }, if esperado == v { String::new() } else { format!(" (esperado {esperado})") });
        certo &= esperado == v;
    }
    certo && visto.len() == REGRAS.len()
}

#[allow(clashing_extern_declarations, improper_ctypes)]
#[link(name = "kernel32")]
extern "system" {
    fn DuplicateHandle(p: H, h: H, para: H, r: *mut H, acesso: u32, herda: i32, opcoes: u32) -> i32;
}
