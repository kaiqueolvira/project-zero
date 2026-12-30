//! Espera por partes travadas de um arquivo (Microsoft Learn, `LockFileEx` e `UnlockFileEx`), em um
//! arquivo temporário nosso. `usuario/src/bin/cancelar.rs` exige o mesmo do nosso kernel.

use std::ffi::c_void;
use std::ptr::{null, null_mut};

type H = usize;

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
    fn CreateFileW(n: *const u16, acesso: u32, comp: u32, s: *const c_void, d: u32, f: u32, m: H) -> H;
    fn CloseHandle(h: H) -> i32;
    fn LockFileEx(h: H, modo: u32, r: u32, n: u32, n_alto: u32, o: *mut Sobreposto) -> i32;
    fn UnlockFileEx(h: H, r: u32, n: u32, n_alto: u32, o: *mut Sobreposto) -> i32;
    fn ReadFile(h: H, b: *mut u8, n: u32, feitos: *mut u32, o: *mut Sobreposto) -> i32;
    fn CancelIoEx(h: H, o: *mut Sobreposto) -> i32;
    fn CancelSynchronousIo(t: H) -> i32;
    fn GetOverlappedResult(h: H, o: *mut Sobreposto, n: *mut u32, espera: i32) -> i32;
    fn CreateEventW(a: *const c_void, manual: i32, sinal: i32, nome: *const u16) -> H;
    fn WaitForSingleObject(h: H, ms: u32) -> u32;
    fn SetHandleInformation(h: H, mascara: u32, v: u32) -> i32;
    fn DuplicateHandle(p: H, h: H, para: H, r: *mut H, acesso: u32, herda: i32, opcoes: u32) -> i32;
    fn GetLastError() -> u32;
}

const EXCLUSIVA: u32 = 2;
const JA: u32 = 1;

fn codigo(ok: i32) -> u32 {
    // SAFETY: só lê o último erro desta thread.
    if ok != 0 { 0 } else { unsafe { GetLastError() } }
}

/// O outro processo, com uma cópia herdada do handle. Sai com o que viu, em base 256.
pub fn filho(h: H, qual: u64) -> ! {
    if qual == 2 {
        // Só segura o handle até o pai mandar sair.
        _ = std::io::stdin().read_line(&mut String::new());
        std::process::exit(0);
    }
    let mut o = Sobreposto::default();
    let mut b = [0u8; 8];
    // SAFETY: handle herdado e síncrono; as estruturas vivem até o fim de cada chamada.
    let v = unsafe {
        [
            codigo(ReadFile(h, b.as_mut_ptr(), 8, &mut 0, &mut o)),
            codigo(UnlockFileEx(h, 0, 100, 0, &mut o)),
            codigo(LockFileEx(h, JA | EXCLUSIVA, 0, 100, 0, &mut Sobreposto { pos: 1000, ..o })),
        ]
    };
    std::process::exit((v[0] | v[1] << 8 | v[2] << 16) as i32)
}

/// O que se observa e o valor medido no Windows 11.
const REGRAS: [(&str, u32); 51] = [
    ("travar", 0),
    ("travar o que é de outro fica pendente", 997),
    ("o evento é desligado ao pedir", 258),
    ("sem esperar, falha", 33),
    ("quem espera não trava nada ainda", 0),
    ("soltar o teste", 0),
    ("cancelar a espera", 0),
    ("resultado do cancelado", 995),
    ("soltar", 0),
    ("quem esperava é avisado", 0),
    ("e recebe a trava", 0),
    ("que barra os outros", 33),
    ("soltar com dois à espera", 0),
    ("o primeiro da fila recebe", 0),
    ("o segundo continua", 996),
    ("fechar o arquivo solta para o segundo", 0),
    ("ele tem mesmo a trava", 0),
    ("e a solta", 0),
    ("primeiro trecho", 0),
    ("segundo trecho", 0),
    ("quem quer os dois espera", 997),
    ("quem quer o segundo espera", 997),
    ("soltar o segundo trecho", 0),
    ("quem já pode passa na frente", 0),
    ("e o da frente continua", 996),
    ("soltar o primeiro trecho", 0),
    ("soltar o de quem passou", 0),
    ("tudo livre, o da frente é avisado", 0),
    ("e recebe", 0),
    ("e solta", 0),
    ("dividida", 0),
    ("exclusiva espera a dividida", 997),
    ("uma dividida nova passa por quem espera", 0),
    ("soltar a primeira dividida", 0),
    ("exclusiva espera todas as divididas", 258),
    ("soltar a segunda", 0),
    ("e então vale", 0),
    ("de verdade", 0),
    ("travar de novo o que é meu fica pendente", 997),
    ("fechar com a própria espera no ar", 3221225598),
    ("a cópia do handle é o mesmo dono", 0),
    ("outra abertura do mesmo processo não é", 33),
    ("outro processo com o handle herdado: ler", 33),
    ("soltar a do outro", 158),
    ("travar para si", 0),
    ("a dele some quando ele acaba", 0),
    ("e a minha fica", 33),
    ("fechar uma cópia não solta", 33),
    ("fechar o último handle deste processo, com outro usando", 0),
    ("travar para a espera comum", 0),
    ("espera comum cancelada por outra thread", 995),
];

pub fn rodar() -> bool {
    let caminho = std::env::temp_dir().join(format!("basculante-partes-{}", std::process::id()));
    std::fs::write(&caminho, [7; 4096]).expect("arquivo temporário");
    let nome: Vec<u16> = caminho.to_str().expect("caminho comum").encode_utf16().chain([0]).collect();
    let mut visto: Vec<(&str, u32)> = Vec::new();
    // SAFETY: as estruturas vivem até o fim da função, e todo pedido termina antes.
    unsafe {
        let abrir = |sem_esperar: bool| {
            let h = CreateFileW(nome.as_ptr(), 0xc000_0000, 7, null(), 3, if sem_esperar { 0x4000_0000 } else { 0 }, 0);
            assert!(h != usize::MAX);
            h
        };
        let mut o: [Sobreposto; 6] = std::array::from_fn(|_| Sobreposto { evento: CreateEventW(null(), 1, 1, null()), ..Default::default() });
        let o = o.as_mut_ptr();
        let travar = |h: H, i: usize, modo: u32, pos: u64, n: u32| {
            (*o.add(i)).pos = pos;
            codigo(LockFileEx(h, modo, 0, n, 0, o.add(i)))
        };
        let soltar = |h: H, pos: u64, n: u32| codigo(UnlockFileEx(h, 0, n, 0, &mut Sobreposto { pos, ..Default::default() }));
        let resultado = |h: H, i: usize| codigo(GetOverlappedResult(h, o.add(i), &mut 0, 0));
        // Dá tempo ao que vai terminar.
        let logo = |i: usize| WaitForSingleObject((*o.add(i)).evento, 200);
        let mut ver = |n, v| visto.push((n, v));

        let (a, b, c) = (abrir(true), abrir(true), abrir(true));
        ver("travar", travar(a, 0, EXCLUSIVA, 0, 100));
        ver("travar o que é de outro fica pendente", travar(b, 1, EXCLUSIVA, 50, 100));
        ver("o evento é desligado ao pedir", WaitForSingleObject((*o.add(1)).evento, 0));
        ver("sem esperar, falha", travar(c, 2, EXCLUSIVA | JA, 50, 10));
        ver("quem espera não trava nada ainda", travar(c, 2, EXCLUSIVA | JA, 120, 10));
        ver("soltar o teste", soltar(c, 120, 10));
        ver("cancelar a espera", codigo(CancelIoEx(b, o.add(1))));
        logo(1);
        ver("resultado do cancelado", resultado(b, 1));
        travar(b, 1, EXCLUSIVA, 0, 100);
        ver("soltar", soltar(a, 0, 100));
        ver("quem esperava é avisado", logo(1));
        ver("e recebe a trava", resultado(b, 1));
        ver("que barra os outros", travar(a, 0, JA, 0, 1));

        // Dois à espera do mesmo trecho.
        travar(a, 0, EXCLUSIVA, 0, 100);
        travar(c, 2, EXCLUSIVA, 0, 100);
        ver("soltar com dois à espera", soltar(b, 0, 100));
        ver("o primeiro da fila recebe", logo(0));
        ver("o segundo continua", resultado(c, 2));
        CloseHandle(a);
        ver("fechar o arquivo solta para o segundo", logo(2));
        ver("ele tem mesmo a trava", resultado(c, 2));
        ver("e a solta", soltar(c, 0, 100));

        // A fila não para em quem ainda não pode.
        let a = abrir(true);
        ver("primeiro trecho", travar(a, 0, EXCLUSIVA, 0, 100));
        ver("segundo trecho", travar(a, 3, EXCLUSIVA, 200, 100));
        ver("quem quer os dois espera", travar(b, 1, EXCLUSIVA, 0, 300));
        ver("quem quer o segundo espera", travar(c, 2, EXCLUSIVA, 200, 100));
        ver("soltar o segundo trecho", soltar(a, 200, 100));
        ver("quem já pode passa na frente", logo(2));
        ver("e o da frente continua", resultado(b, 1));
        ver("soltar o primeiro trecho", soltar(a, 0, 100));
        ver("soltar o de quem passou", soltar(c, 200, 100));
        ver("tudo livre, o da frente é avisado", logo(1));
        ver("e recebe", resultado(b, 1));
        ver("e solta", soltar(b, 0, 300));

        // Dividida por uns, pedida só para si por outro.
        ver("dividida", travar(a, 0, 0, 0, 100));
        ver("exclusiva espera a dividida", travar(b, 1, EXCLUSIVA, 0, 100));
        ver("uma dividida nova passa por quem espera", travar(c, 2, JA, 0, 100));
        ver("soltar a primeira dividida", soltar(a, 0, 100));
        ver("exclusiva espera todas as divididas", logo(1));
        ver("soltar a segunda", soltar(c, 0, 100));
        ver("e então vale", logo(1));
        ver("de verdade", resultado(b, 1));
        // O dono espera por si mesmo.
        ver("travar de novo o que é meu fica pendente", travar(b, 3, EXCLUSIVA, 0, 100));
        CloseHandle(b);
        logo(3);
        // 0xc000007e, o que o Windows deixa na estrutura: intervalo não travado.
        ver("fechar com a própria espera no ar", (*o.add(3)).situacao as u32);

        // Outra abertura e uma cópia do handle.
        let (d, e) = (abrir(false), abrir(false));
        travar(d, 4, EXCLUSIVA, 0, 100);
        let mut copia = 0;
        DuplicateHandle(usize::MAX, d, usize::MAX, &mut copia, 0, 1, 2);
        let mut b8 = [0u8; 8];
        let mut ler = |h: H| codigo(ReadFile(h, b8.as_mut_ptr(), 8, &mut 0, &mut Sobreposto::default()));
        ver("a cópia do handle é o mesmo dono", ler(copia));
        ver("outra abertura do mesmo processo não é", ler(e));
        SetHandleInformation(d, 1, 1);
        let eu = std::env::current_exe().expect("próprio caminho");
        let s = std::process::Command::new(eu).args([d.to_string(), "1".into(), "partes-filho".into()]).status().expect("filho");
        let s = s.code().expect("código") as u32;
        ver("outro processo com o handle herdado: ler", s & 255);
        ver("soltar a do outro", s >> 8 & 255);
        ver("travar para si", s >> 16 & 255);
        ver("a dele some quando ele acaba", travar(e, 5, EXCLUSIVA | JA, 1000, 100));
        ver("e a minha fica", ler(e));
        CloseHandle(copia);
        ver("fechar uma cópia não solta", ler(e));

        // O filho fica com o arquivo aberto depois que fechamos os nossos.
        let mut filho = std::process::Command::new(std::env::current_exe().expect("próprio caminho"))
            .args([d.to_string(), "2".into(), "partes-filho".into()]).stdin(std::process::Stdio::piped()).spawn().expect("filho");
        CloseHandle(d);
        ver("fechar o último handle deste processo, com outro usando", ler(e));
        drop(filho.stdin.take());
        filho.wait().expect("filho");

        // Os extremos: começo, tamanho, travar e soltar.
        let max = u64::MAX;
        for (i, n) in [(max, 1), (max, 2), (max, 0), (max - 1, 1), (max - 1, 2), (max - 1, 3), (0, max), (1, max), (2, max),
            (1 << 63, 1 << 63), (1 << 63, (1 << 63) - 1), (1 << 63, (1 << 63) + 1), (i64::MAX as u64, 1), (i64::MAX as u64 + 1, 0)] {
            let mut p = Sobreposto { pos: i, ..Default::default() };
            let t = codigo(LockFileEx(e, JA | EXCLUSIVA, 0, n as u32, (n >> 32) as u32, &mut p));
            let s = codigo(UnlockFileEx(e, 0, n as u32, (n >> 32) as u32, &mut p));
            println!("limite {i:#x} + {n:#x}: {t} {s}");
        }

        // Espera comum, em outra thread.
        let dona = abrir(false);
        ver("travar para a espera comum", codigo(LockFileEx(dona, JA | EXCLUSIVA, 0, 100, 0, &mut Sobreposto::default())));
        let t = std::thread::spawn(move || codigo(LockFileEx(e, EXCLUSIVA, 0, 10, 0, &mut Sobreposto::default())));
        use std::os::windows::io::AsRawHandle;
        while CancelSynchronousIo(t.as_raw_handle() as H) == 0 {
            std::thread::yield_now();
        }
        ver("espera comum cancelada por outra thread", t.join().expect("thread"));
        for h in [a, c, e, dona] {
            CloseHandle(h);
        }
        _ = null_mut::<u8>();
    }
    _ = std::fs::remove_file(&caminho);
    let mut certo = REGRAS.len() == visto.len();
    for (i, (nome, v)) in visto.iter().enumerate() {
        let igual = REGRAS.get(i) == Some(&(nome, *v));
        println!("{} (\"{nome}\", {v}),", if igual { "igual" } else { "DIFERENTE" });
        certo &= igual;
    }
    certo
}
