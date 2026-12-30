//! Mede quais permissões do handle cada operação exige no Windows e confere com a nossa tabela.

use basculante_comum::acessos::{Operacao, OPERACOES};
use std::ffi::c_void;

type H = *mut c_void;

#[allow(clashing_extern_declarations)]
#[link(name = "kernel32")]
extern "system" {
    fn CreateEventW(a: *const c_void, manual: i32, sinal: i32, nome: *const u16) -> H;
    fn CreateMutexW(a: *const c_void, dono: i32, nome: *const u16) -> H;
    fn CreateSemaphoreW(a: *const c_void, atual: i32, maximo: i32, nome: *const u16) -> H;
    fn CreateJobObjectW(a: *const c_void, nome: *const u16) -> H;
    fn DuplicateHandle(p: H, h: H, q: H, r: *mut H, acesso: u32, herda: i32, opcoes: u32) -> i32;
    fn GetCurrentProcess() -> H;
    fn CloseHandle(h: H) -> i32;
    fn GetLastError() -> u32;
    fn SetLastError(e: u32);
    fn WaitForSingleObject(h: H, t: u32) -> u32;
    fn SetEvent(h: H) -> i32;
    fn ResetEvent(h: H) -> i32;
    fn PulseEvent(h: H) -> i32;
    fn ReleaseMutex(h: H) -> i32;
    fn ReleaseSemaphore(h: H, n: i32, antes: *mut i32) -> i32;
    fn CreateWaitableTimerW(a: *const c_void, manual: i32, nome: *const u16) -> H;
    fn SetWaitableTimer(h: H, quando: *const i64, periodo: i32, f: *const c_void, x: *const c_void, acordar: i32) -> i32;
    fn CancelWaitableTimer(h: H) -> i32;
    fn TerminateProcess(h: H, c: u32) -> i32;
    fn GetExitCodeProcess(h: H, c: *mut u32) -> i32;
    fn GetPriorityClass(h: H) -> u32;
    fn SetPriorityClass(h: H, c: u32) -> i32;
    fn GetProcessAffinityMask(h: H, a: *mut usize, b: *mut usize) -> i32;
    fn SetProcessAffinityMask(h: H, a: usize) -> i32;
    fn GetProcessPriorityBoost(h: H, a: *mut i32) -> i32;
    fn SetProcessPriorityBoost(h: H, a: i32) -> i32;
    fn TerminateThread(h: H, c: u32) -> i32;
    fn GetExitCodeThread(h: H, c: *mut u32) -> i32;
    fn SuspendThread(h: H) -> u32;
    fn ResumeThread(h: H) -> u32;
    fn GetThreadPriority(h: H) -> i32;
    fn SetThreadPriority(h: H, n: i32) -> i32;
    fn SetThreadAffinityMask(h: H, a: usize) -> usize;
    fn GetThreadPriorityBoost(h: H, a: *mut i32) -> i32;
    fn SetThreadPriorityBoost(h: H, a: i32) -> i32;
    fn CreateThread(a: *const c_void, p: usize, f: extern "system" fn(H) -> u32, x: H, o: u32, id: *mut u32) -> H;
    fn AssignProcessToJobObject(j: H, p: H) -> i32;
    fn TerminateJobObject(j: H, c: u32) -> i32;
    fn IsProcessInJob(p: H, j: H, r: *mut i32) -> i32;
    fn SetInformationJobObject(j: H, c: u32, d: *const c_void, n: u32) -> i32;
    fn QueryInformationJobObject(j: H, c: u32, d: *mut c_void, n: u32, r: *mut u32) -> i32;
}

extern "system" fn nada(_: H) -> u32 {
    0
}

struct Alvo {
    objeto: H,
    /// Processo suspenso criado só para esta medida.
    processo: Option<std::process::Child>,
}

fn alvo(op: Operacao) -> Alvo {
    use Operacao::*;
    use std::os::windows::{io::AsRawHandle, process::CommandExt};
    let so = |objeto| Alvo { objeto, processo: None };
    let filho = || {
        std::process::Command::new(std::env::current_exe().expect("próprio caminho"))
            .creation_flags(4)
            .spawn()
            .expect("processo suspenso")
    };
    // SAFETY: cria objetos novos, sem nome.
    unsafe {
        match op {
            Esperar | MudarEvento | PulsarEvento | LimparEvento => so(CreateEventW(std::ptr::null(), 1, 1, std::ptr::null())),
            SoltarMutex => so(CreateMutexW(std::ptr::null(), 1, std::ptr::null())),
            SoltarSemaforo => so(CreateSemaphoreW(std::ptr::null(), 0, 9, std::ptr::null())),
            ArmarTemporizador | CancelarTemporizador => so(CreateWaitableTimerW(std::ptr::null(), 0, std::ptr::null())),
            TerminarJob | MudarLimites | ConsultarJob | AssociarJob | JobTemProcesso => {
                so(CreateJobObjectW(std::ptr::null(), std::ptr::null()))
            }
            EncerrarThread | CodigoThread | Suspender | Retomar | LerNivel | MudarNivel
            | AfinidadeThread | LerAumentoThread | MudarAumentoThread => {
                so(CreateThread(std::ptr::null(), 0, nada, std::ptr::null_mut(), 4, std::ptr::null_mut()))
            }
            _ => {
                let f = filho();
                Alvo { objeto: f.as_raw_handle(), processo: Some(f) }
            }
        }
    }
}

/// Zero, ou o erro do Windows.
fn fazer(op: Operacao, h: H) -> u32 {
    use Operacao::*;
    let (mut a, mut b, mut c) = (0usize, 0usize, 0u32);
    // SAFETY: `h` é um handle nosso e os ponteiros são de variáveis locais.
    let certo = unsafe {
        SetLastError(0);
        match op {
            Esperar => WaitForSingleObject(h, 0) == 0,
            MudarEvento => SetEvent(h) != 0,
            LimparEvento => ResetEvent(h) != 0,
            PulsarEvento => PulseEvent(h) != 0,
            SoltarMutex => ReleaseMutex(h) != 0,
            SoltarSemaforo => ReleaseSemaphore(h, 1, std::ptr::null_mut()) != 0,
            ArmarTemporizador => SetWaitableTimer(h, &-10_000_000, 0, std::ptr::null(), std::ptr::null(), 0) != 0,
            CancelarTemporizador => CancelWaitableTimer(h) != 0,
            EncerrarProcesso => TerminateProcess(h, 1) != 0,
            CodigoProcesso => GetExitCodeProcess(h, &mut c) != 0,
            LerClasse => GetPriorityClass(h) != 0,
            MudarClasse => SetPriorityClass(h, 0x20) != 0,
            LerAfinidade => GetProcessAffinityMask(h, &mut a, &mut b) != 0,
            MudarAfinidade => SetProcessAffinityMask(h, 1) != 0,
            LerAumentoProcesso => GetProcessPriorityBoost(h, (&raw mut c).cast()) != 0,
            MudarAumentoProcesso => SetProcessPriorityBoost(h, 0) != 0,
            EncerrarThread => TerminateThread(h, 1) != 0,
            CodigoThread => GetExitCodeThread(h, &mut c) != 0,
            Suspender => SuspendThread(h) != u32::MAX,
            Retomar => ResumeThread(h) != u32::MAX,
            LerNivel => GetThreadPriority(h) != i32::MAX,
            MudarNivel => SetThreadPriority(h, 0) != 0,
            AfinidadeThread => SetThreadAffinityMask(h, 1) != 0,
            LerAumentoThread => GetThreadPriorityBoost(h, (&raw mut c).cast()) != 0,
            MudarAumentoThread => SetThreadPriorityBoost(h, 0) != 0,
            AssociarProcesso => {
                let j = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                let r = AssignProcessToJobObject(j, h) != 0;
                let e = GetLastError();
                CloseHandle(j);
                SetLastError(e);
                r
            }
            AssociarJob => {
                let mut f = alvo(EncerrarProcesso);
                let r = AssignProcessToJobObject(h, f.objeto) != 0;
                let e = GetLastError();
                acabar(&mut f);
                SetLastError(e);
                r
            }
            ProcessoNoJob => IsProcessInJob(h, std::ptr::null_mut(), (&raw mut c).cast()) != 0,
            JobTemProcesso => IsProcessInJob(GetCurrentProcess(), h, (&raw mut c).cast()) != 0,
            TerminarJob => TerminateJobObject(h, 1) != 0,
            MudarLimites => {
                let d = [0u64; 8];
                SetInformationJobObject(h, 2, d.as_ptr().cast(), 64) != 0
            }
            ConsultarJob => {
                let mut d = [0u64; 6];
                QueryInformationJobObject(h, 1, d.as_mut_ptr().cast(), 48, std::ptr::null_mut()) != 0
            }
        }
    };
    // SAFETY: só lê o erro da chamada acima.
    if certo { 0 } else { unsafe { GetLastError() } }
}

fn acabar(a: &mut Alvo) {
    if let Some(f) = &mut a.processo {
        _ = f.kill();
        _ = f.wait();
    }
}

/// Tenta a operação com um handle que só tem as permissões dadas.
fn tentar(op: Operacao, acesso: u32) -> u32 {
    let mut a = alvo(op);
    let mut h = std::ptr::null_mut();
    // SAFETY: duplica para este processo e fecha em seguida.
    let r = unsafe {
        let eu = GetCurrentProcess();
        assert!(DuplicateHandle(eu, a.objeto, eu, &mut h, acesso, 0, 0) != 0);
        let r = fazer(op, h);
        CloseHandle(h);
        r
    };
    acabar(&mut a);
    if a.processo.is_none() {
        // SAFETY: criado em `alvo`; o do processo pertence ao `Child`.
        unsafe { CloseHandle(a.objeto) };
    }
    r
}

/// `so` limita às operações com esse trecho no nome.
pub fn rodar(so: &str) -> bool {
    let bits = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 16, 17, 18, 19, 20];
    let mut certo = true;
    for op in OPERACOES.into_iter().filter(|o| format!("{o:?}").contains(so)) {
        let sozinhos: Vec<(u32, u32)> = bits.iter().map(|b| (1 << b, tentar(op, 1 << b))).collect();
        let bons: Vec<u32> = sozinhos.iter().filter(|x| x.1 == 0).map(|x| x.0).collect();
        let mut pares = Vec::new();
        if bons.is_empty() {
            for (i, a) in bits.iter().enumerate() {
                for b in &bits[i + 1..] {
                    if tentar(op, 1 << a | 1 << b) == 0 {
                        pares.push(1 << a | 1 << b);
                    }
                }
            }
        }
        let erros: std::collections::BTreeSet<u32> = sozinhos.iter().map(|x| x.1).filter(|e| *e != 0).collect();
        let todos = [bons, pares].concat();
        let nossos: Vec<u32> = todos_possiveis(&bits).into_iter().filter(|a| op.permite(*a)).collect();
        // Um par só conta quando nenhuma das partes basta.
        let nossos: Vec<u32> = nossos.iter().copied().filter(|a| a.is_power_of_two() || nossos.iter().all(|b| b == a || a & b != *b)).collect();
        let igual = todos == nossos;
        certo &= igual;
        println!("{op:?}: Windows {todos:x?} erros {erros:?}{}", if igual { String::new() } else { format!("  <<< nosso {nossos:x?}") });
    }
    println!("{}", if certo { "PERMISSÕES IGUAIS AO WINDOWS" } else { "PERMISSÕES DIFERENTES" });
    certo
}

fn todos_possiveis(bits: &[u32]) -> Vec<u32> {
    let mut v: Vec<u32> = bits.iter().map(|b| 1 << b).collect();
    for (i, a) in bits.iter().enumerate() {
        v.extend(bits[i + 1..].iter().map(|b| 1 << a | 1 << b));
    }
    v
}
