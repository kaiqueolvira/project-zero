//! Executa as operações com as funções públicas do Windows (Microsoft Learn, "Synchronization
//! Functions" e "Process and Thread Functions"), em threads de verdade.

use crate::operacoes::{Op, Resultado, THREADS};
use std::cell::UnsafeCell;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::time::{Duration, Instant};

type H = *mut c_void;
const SEMPRE: u32 = u32::MAX;
const TUDO: u32 = 0x1f_ffff;

#[allow(clashing_extern_declarations)]
#[link(name = "kernel32")]
extern "system" {
    fn CreateEventW(a: *const c_void, manual: i32, sinal: i32, nome: *const u16) -> H;
    fn CreateMutexW(a: *const c_void, dono: i32, nome: *const u16) -> H;
    fn CreateSemaphoreW(a: *const c_void, atual: i32, maximo: i32, nome: *const u16) -> H;
    fn OpenEventW(acesso: u32, herda: i32, nome: *const u16) -> H;
    fn OpenMutexW(acesso: u32, herda: i32, nome: *const u16) -> H;
    fn OpenSemaphoreW(acesso: u32, herda: i32, nome: *const u16) -> H;
    fn DuplicateHandle(p: H, h: H, para: H, r: *mut H, acesso: u32, herda: i32, opcoes: u32) -> i32;
    fn CloseHandle(h: H) -> i32;
    fn GetHandleInformation(h: H, r: *mut u32) -> i32;
    fn SetHandleInformation(h: H, mascara: u32, v: u32) -> i32;
    fn SetEvent(h: H) -> i32;
    fn ResetEvent(h: H) -> i32;
    fn PulseEvent(h: H) -> i32;
    fn ReleaseMutex(h: H) -> i32;
    fn ReleaseSemaphore(h: H, n: i32, antes: *mut i32) -> i32;
    fn WaitForSingleObject(h: H, ms: u32) -> u32;
    fn WaitForMultipleObjects(n: u32, h: *const H, todos: i32, ms: u32) -> u32;
    fn SignalObjectAndWait(a: H, b: H, ms: u32, alerta: i32) -> u32;
    fn CreateThread(a: *const c_void, pilha: usize, f: extern "system" fn(*mut c_void) -> u32, x: *mut c_void, opcoes: u32, id: *mut u32) -> H;
    fn SuspendThread(h: H) -> u32;
    fn ResumeThread(h: H) -> u32;
    fn ExitThread(codigo: u32) -> !;
    fn TerminateThread(h: H, codigo: u32) -> i32;
    fn GetExitCodeThread(h: H, codigo: *mut u32) -> i32;
    fn GetCurrentProcess() -> H;
    fn GetLastError() -> u32;
}

/// Pedido de uma thread. Os dois lados se revezam pelos eventos.
struct Posto {
    vai: H,
    pronto: AtomicU32,
    op: UnsafeCell<Option<Op>>,
    r: UnsafeCell<Resultado>,
    todos: *mut Mundo,
}

struct Mundo {
    postos: Vec<Posto>,
    handles: Vec<H>,
    prefixo: String,
}

pub struct Windows {
    m: *mut Mundo,
    /// Handles só nossos, que as operações não fecham.
    threads: Vec<H>,
}

fn largo(t: &str) -> Vec<u16> {
    t.encode_utf16().chain([0]).collect()
}

fn erro() -> u32 {
    // SAFETY: só lê o último erro desta thread.
    unsafe { GetLastError() }
}
fn sim(v: i32) -> Resultado {
    if v != 0 { Ok(0) } else { Err(erro()) }
}
fn contagem(v: u32) -> Resultado {
    if v != u32::MAX { Ok(v) } else { Err(erro()) }
}

extern "system" fn trabalhar(p: *mut c_void) -> u32 {
    // SAFETY: o posto vive mais que a thread, e `vai`/`pronto` dão a vez a um lado só.
    unsafe {
        let p = &*(p as *const Posto);
        p.pronto.store(1, SeqCst);
        loop {
            WaitForSingleObject(p.vai, SEMPRE);
            let op = (*p.op.get()).take().expect("pedido");
            // Só uma thread por vez executa algo que mexe na lista de handles.
            let r = executar(p.todos, &op);
            *p.r.get() = r;
            // Liberar memória depois de avisar arriscaria ser encerrada no meio disso.
            drop(op);
            p.pronto.store(1, SeqCst);
        }
    }
}

/// # Safety
/// `m` precisa ser válido, e só uma thread pode estar no início de uma operação.
// Sem o `&` à vista, o compilador avisa que a referência nasce escondida.
#[allow(clippy::needless_borrow)]
unsafe fn executar(m: *mut Mundo, op: &Op) -> Resultado {
    // SAFETY: garantido por quem chama; os handles podem ser inválidos, e o Windows recusa.
    unsafe {
        let h = |i: usize| (&(*m).handles).get(i).copied().unwrap_or(null_mut());
        let limite = |sempre: bool| if sempre { SEMPRE } else { 0 };
        let nome = |n: u8| (n > 0).then(|| largo(&format!("{}{n}", (*m).prefixo)));
        let ptr = |n: &Option<Vec<u16>>| n.as_ref().map_or(null(), |n| n.as_ptr());
        let novo = |x: H| {
            let r = if x.is_null() { Err(erro()) } else { Ok(0) };
            (*m).handles.push(x);
            r
        };
        match op {
            Op::Evento { nome: n, manual, sinal } => novo(CreateEventW(null(), (*manual).into(), (*sinal).into(), ptr(&nome(*n)))),
            Op::Mutex { nome: n, dono } => novo(CreateMutexW(null(), (*dono).into(), ptr(&nome(*n)))),
            Op::Semaforo { nome: n, atual, maximo } => novo(CreateSemaphoreW(null(), *atual, *maximo, ptr(&nome(*n)))),
            Op::AbrirEvento(n) => novo(OpenEventW(0x1f_0003, 0, ptr(&nome(*n)))),
            Op::AbrirMutex(n) => novo(OpenMutexW(0x1f_0001, 0, ptr(&nome(*n)))),
            Op::AbrirSemaforo(n) => novo(OpenSemaphoreW(0x1f_0003, 0, ptr(&nome(*n)))),
            Op::Duplicar(o) => {
                let mut r = null_mut();
                DuplicateHandle(GetCurrentProcess(), h(*o), GetCurrentProcess(), &mut r, 0, 0, 2);
                novo(r)
            }
            Op::DuplicarCom(o, a) => {
                let mut r = null_mut();
                DuplicateHandle(GetCurrentProcess(), h(*o), GetCurrentProcess(), &mut r, *a, 0, 0);
                novo(r)
            }
            Op::Marcar(o, x, y) => {
                let bit = |v: &Option<bool>, b: u32| v.map_or((0, 0), |v| (b, if v { b } else { 0 }));
                let ((m1, v1), (m2, v2)) = (bit(x, 1), bit(y, 2));
                sim(SetHandleInformation(h(*o), m1 | m2, v1 | v2))
            }
            Op::LerMarca(o) => {
                let mut r = 0;
                sim(GetHandleInformation(h(*o), &mut r)).map(|_| r)
            }
            Op::Fechar(o) => {
                // Trocar por zero impede usar, por engano, um número que o Windows reaproveitou.
                let x = (&mut (*m).handles).get_mut(*o).map_or(null_mut(), |x| std::mem::replace(x, null_mut()));
                sim(CloseHandle(x))
            }
            Op::Ligar(o) => sim(SetEvent(h(*o))),
            Op::Desligar(o) => sim(ResetEvent(h(*o))),
            Op::Pulsar(o) => sim(PulseEvent(h(*o))),
            Op::SoltarMutex(o) => sim(ReleaseMutex(h(*o))),
            Op::SoltarSemaforo(o, n) => {
                let mut antes = 0;
                sim(ReleaseSemaphore(h(*o), *n, &mut antes)).map(|_| antes as u32)
            }
            Op::Esperar { em, todos, sempre } => {
                let v: Vec<H> = em.iter().map(|i| h(*i)).collect();
                contagem(WaitForMultipleObjects(v.len() as u32, v.as_ptr(), (*todos).into(), limite(*sempre)))
            }
            Op::SinalizarEEsperar { sinal, em, sempre } => contagem(SignalObjectAndWait(h(*sinal), h(*em), limite(*sempre), 0)),
            Op::Suspender(o) => contagem(SuspendThread(h(*o))),
            Op::Retomar(o) => contagem(ResumeThread(h(*o))),
            Op::Sair(c) => ExitThread(*c),
            Op::Encerrar(o, c) => sim(TerminateThread(h(*o), *c)),
            Op::Codigo(o) => {
                let mut c = 0;
                sim(GetExitCodeThread(h(*o), &mut c)).map(|_| c)
            }
        }
    }
}

impl Windows {
    pub fn novo() -> Self {
        static VEZ: AtomicU32 = AtomicU32::new(0);
        let prefixo = format!("Local\\basculante-{}-{}-", std::process::id(), VEZ.fetch_add(1, SeqCst));
        let m = Box::into_raw(Box::new(Mundo { postos: Vec::new(), handles: Vec::new(), prefixo }));
        // SAFETY: as threads só recebem ponteiros para postos que não mudam mais de lugar.
        unsafe {
            for _ in 0..THREADS {
                let vai = CreateEventW(null(), 0, 0, null());
                (*m).postos.push(Posto { vai, pronto: AtomicU32::new(0), op: UnsafeCell::new(None), r: UnsafeCell::new(Ok(0)), todos: m });
            }
            let mut threads = Vec::new();
            for i in 0..THREADS {
                let p = &(&(*m).postos)[i] as *const Posto as *mut c_void;
                let t = CreateThread(null(), 1 << 16, trabalhar, p, 1 << 16, null_mut());
                assert!(!t.is_null());
                threads.push(t);
                let mut d = null_mut();
                DuplicateHandle(GetCurrentProcess(), t, GetCurrentProcess(), &mut d, TUDO, 0, 0);
                (*m).handles.push(d);
            }
            // Encerrar uma thread que ainda está nascendo travaria as próximas.
            for p in &(*m).postos {
                while p.pronto.swap(0, SeqCst) == 0 {
                    std::thread::sleep(Duration::from_micros(50));
                }
            }
            Self { m, threads }
        }
    }

    pub fn executar(&mut self, quem: usize, op: &Op) {
        // SAFETY: a thread está livre, logo não olha o pedido até o evento.
        unsafe {
            let p = &(&(*self.m).postos)[quem];
            *p.op.get() = Some(op.clone());
            SetEvent(p.vai);
            // Sair não responde: o fim da thread é a resposta.
            if matches!(op, Op::Sair(_)) {
                WaitForSingleObject(self.threads[quem], 5000);
            }
        }
    }

    /// Espera o que se previu e um pouco mais, para flagrar quem acordou sem dever.
    pub fn colher(&mut self, esperado: &[Option<Resultado>; THREADS]) -> [Option<Resultado>; THREADS] {
        let fim = Instant::now() + Duration::from_secs(2);
        // SAFETY: os postos vivem até o fim da comparação.
        let postos = unsafe { &(*self.m).postos };
        while Instant::now() < fim
            && (0..THREADS).any(|t| esperado[t].is_some() && postos[t].pronto.load(SeqCst) == 0)
        {
            std::thread::sleep(Duration::from_micros(50));
        }
        std::thread::sleep(Duration::from_millis(2));
        std::array::from_fn(|t| {
            // SAFETY: `pronto` diz que a thread terminou de gravar.
            (postos[t].pronto.swap(0, SeqCst) == 1).then(|| unsafe { *postos[t].r.get() })
        })
    }
}

impl Drop for Windows {
    fn drop(&mut self) {
        // SAFETY: as threads estão paradas em esperas; o que elas usavam só é solto depois do fim.
        unsafe {
            for t in &self.threads {
                TerminateThread(*t, 0);
                WaitForSingleObject(*t, 5000);
                CloseHandle(*t);
            }
            let m = Box::from_raw(self.m);
            m.handles.iter().filter(|h| !h.is_null()).for_each(|h| _ = CloseHandle(*h));
            m.postos.iter().for_each(|p| _ = CloseHandle(p.vai));
        }
    }
}
