//! Ligação com a `kernel32`, erros, valores por thread e o que o compilador exige.

use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::ffi::c_void;

/// Declara funções exportadas com a convenção de C.
macro_rules! api {
    ($($(#[$m:meta])* fn $n:ident($($a:ident : $t:ty),* $(,)?) $(-> $r:ty)? $b:block)*) => {
        $($(#[$m])* #[no_mangle] pub unsafe extern "C-unwind" fn $n($($a: $t),*) $(-> $r)? $b)*
    };
}

/// Variável global. Quem usa garante a trava, quando ela é necessária.
pub struct Global<T>(UnsafeCell<T>);
// SAFETY: o acesso é sempre por ponteiro, sob responsabilidade de quem usa.
unsafe impl<T> Sync for Global<T> {}
impl<T> Global<T> {
    pub const fn new(v: T) -> Self {
        Self(UnsafeCell::new(v))
    }
    pub const fn p(&self) -> *mut T {
        self.0.get()
    }
}
impl<T: Copy> Global<T> {
    pub fn ler(&self) -> T {
        // SAFETY: a posição é sempre válida; valores pequenos são lidos de uma vez.
        unsafe { self.p().read_volatile() }
    }
    pub fn por(&self, v: T) {
        // SAFETY: como em `ler`.
        unsafe { self.p().write_volatile(v) }
    }
}

pub type Handle = usize;
pub const INVALIDO: Handle = usize::MAX;

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    pub fn GetProcessHeap() -> Handle;
    pub fn HeapAlloc(h: Handle, op: u32, n: usize) -> *mut u8;
    pub fn HeapReAlloc(h: Handle, op: u32, p: *mut u8, n: usize) -> *mut u8;
    pub fn HeapFree(h: Handle, op: u32, p: *mut u8) -> i32;
    pub fn HeapSize(h: Handle, op: u32, p: *const u8) -> usize;
    pub fn GetLastError() -> u32;
    pub fn SetLastError(e: u32);
    pub fn FlsAlloc(f: Option<unsafe extern "system" fn(*mut c_void)>) -> u32;
    pub fn FlsGetValue(i: u32) -> *mut c_void;
    pub fn FlsSetValue(i: u32, v: *mut c_void) -> i32;
    pub fn TerminateProcess(p: Handle, codigo: u32) -> i32;
    pub fn AcquireSRWLockExclusive(t: *mut usize);
    pub fn ReleaseSRWLockExclusive(t: *mut usize);
}

pub const ENOENT: i32 = 2;
pub const EBADF: i32 = 9;
pub const ENOMEM: i32 = 12;
pub const EACCES: i32 = 13;
pub const EEXIST: i32 = 17;
pub const EINVAL: i32 = 22;
pub const EMFILE: i32 = 24;
pub const ENOSPC: i32 = 28;
pub const ERANGE: i32 = 34;
pub const EILSEQ: i32 = 42;
pub const STRUNCATE: i32 = 80;

/// Trava simples, não recursiva.
pub struct Trava(Global<usize>);
pub struct Presa<'a>(&'a Trava);
impl Trava {
    pub const fn new() -> Self {
        Self(Global::new(0))
    }
    pub fn prender(&self) -> Presa<'_> {
        // SAFETY: a posição é estática e só estas funções a usam.
        unsafe { AcquireSRWLockExclusive(self.0.p()) };
        Presa(self)
    }
}
impl Drop for Presa<'_> {
    fn drop(&mut self) {
        // SAFETY: foi presa em `prender`.
        unsafe { ReleaseSRWLockExclusive(self.0 .0.p()) };
    }
}

pub struct Alocador;
// SAFETY: a memória da `kernel32` é alinhada a 16 bytes, o bastante para os tipos usados aqui.
unsafe impl GlobalAlloc for Alocador {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        HeapAlloc(GetProcessHeap(), 0, l.size())
    }
    unsafe fn dealloc(&self, p: *mut u8, _: Layout) {
        HeapFree(GetProcessHeap(), 0, p);
    }
    unsafe fn realloc(&self, p: *mut u8, _: Layout, n: usize) -> *mut u8 {
        HeapReAlloc(GetProcessHeap(), 0, p, n)
    }
}
#[global_allocator]
static ALOCADOR: Alocador = Alocador;

#[panic_handler]
fn panico(_: &core::panic::PanicInfo) -> ! {
    fim_rapido()
}

/// Encerra na hora com o código de defeito grave.
pub fn fim_rapido() -> ! {
    loop {
        // SAFETY: `-1` é o próprio processo.
        unsafe { TerminateProcess(INVALIDO, 0xc000_0409) };
    }
}

pub type TrataInvalido =
    unsafe extern "C-unwind" fn(*const u16, *const u16, *const u16, u32, usize);

/// O que cada thread guarda.
#[repr(C)]
pub struct DaThread {
    pub errno: i32,
    pub doserrno: u32,
    pub sorte: u32,
    pub palavra: *mut u8,
    pub palavra_larga: *mut u16,
    pub invalido: Option<TrataInvalido>,
    pub texto: [u8; 256],
    pub texto_largo: [u16; 256],
    pub data: [i32; 9],
    /// Exceção em tratamento e o contexto dela.
    pub excecao: [usize; 2],
    pub livre: [usize; 8],
}

const SEM_FLS: u32 = u32::MAX;
static FLS: Global<u32> = Global::new(SEM_FLS);

unsafe extern "system" fn soltar_thread(p: *mut c_void) {
    HeapFree(GetProcessHeap(), 0, p.cast());
}

pub fn eu() -> *mut DaThread {
    // SAFETY: o bloco é zerado, grande o bastante e só desta thread; o último erro é preservado.
    unsafe {
        let erro = GetLastError();
        let mut p = FlsGetValue(FLS.ler()).cast::<DaThread>();
        if p.is_null() {
            const ZERADA: u32 = 8;
            p = HeapAlloc(GetProcessHeap(), ZERADA, size_of::<DaThread>()).cast();
            if p.is_null() {
                fim_rapido();
            }
            (*p).sorte = 1;
            FlsSetValue(FLS.ler(), p.cast());
        }
        SetLastError(erro);
        p
    }
}

pub fn anotar(e: i32) {
    // SAFETY: bloco desta thread.
    unsafe { (*eu()).errno = e };
}

/// Número de C para um erro da `kernel32`.
pub fn traduzir(e: u32) -> i32 {
    match e {
        2 | 3 | 15 | 18 | 53 | 67 | 123 | 161 | 206 => ENOENT,
        1 | 87 | 131 | 12 | 13 => EINVAL,
        4 => EMFILE,
        5 | 16 | 19..=36 | 65 | 82 | 83 | 108 | 132 | 158 | 167 => EACCES,
        6 | 114 | 130 => EBADF,
        7..=9 | 1816 => ENOMEM,
        10 => 7,
        11 | 188..=202 => 8,
        17 => 18,
        80 | 183 => EEXIST,
        89 | 164 | 215 => 11,
        109 => 32,
        112 => ENOSPC,
        128 | 129 => 10,
        145 => 41,
        _ => EINVAL,
    }
}

/// Anota o último erro da `kernel32`.
pub fn anotar_sistema() {
    // SAFETY: sem ponteiros; bloco desta thread.
    unsafe {
        let e = GetLastError();
        (*eu()).doserrno = e;
        anotar(traduzir(e));
    }
}

static INVALIDO_GERAL: Global<Option<TrataInvalido>> = Global::new(None);

/// Parâmetro proibido: anota, chama o tratador do programa e, sem ele, encerra.
pub fn invalido(e: i32) {
    anotar(e);
    invalido_sem_erro();
}

pub fn invalido_sem_erro() {
    // SAFETY: o tratador foi registrado pelo programa para receber estes argumentos.
    unsafe {
        match (*eu()).invalido.or(INVALIDO_GERAL.ler()) {
            Some(f) => {
                let nada = core::ptr::null();
                f(nada, nada, nada, 0, 0)
            }
            None => fim_rapido(),
        }
    }
}

macro_rules! exigir {
    ($c:expr, $r:expr) => {
        exigir!($c, $crate::base::EINVAL, $r)
    };
    ($c:expr, $e:expr, $r:expr) => {
        if !($c) {
            $crate::base::invalido($e);
            return $r;
        }
    };
}

api! {
    fn _errno() -> *mut i32 { &raw mut (*eu()).errno }
    fn __doserrno() -> *mut u32 { &raw mut (*eu()).doserrno }
    fn _set_errno(e: i32) -> i32 { anotar(e); 0 }
    fn _get_errno(p: *mut i32) -> i32 { exigir!(!p.is_null(), EINVAL); *p = (*eu()).errno; 0 }
    fn _set_doserrno(e: u32) -> i32 { (*eu()).doserrno = e; 0 }
    fn _get_doserrno(p: *mut u32) -> i32 {
        exigir!(!p.is_null(), EINVAL); *p = (*eu()).doserrno; 0
    }
    fn _invalid_parameter_noinfo() { invalido_sem_erro() }
    fn _invalid_parameter_noinfo_noreturn() { invalido_sem_erro(); fim_rapido() }
    fn _invoke_watson(_a: usize, _b: usize, _c: usize, _d: u32, _e: usize) { fim_rapido() }
    fn _set_invalid_parameter_handler(f: Option<TrataInvalido>) -> Option<TrataInvalido> {
        INVALIDO_GERAL.p().replace(f)
    }
    fn _get_invalid_parameter_handler() -> Option<TrataInvalido> { INVALIDO_GERAL.ler() }
    fn _set_thread_local_invalid_parameter_handler(f: Option<TrataInvalido>) -> Option<TrataInvalido> {
        core::mem::replace(&mut (*eu()).invalido, f)
    }
    fn _get_thread_local_invalid_parameter_handler() -> Option<TrataInvalido> { (*eu()).invalido }
}

/// O compilador procura este nome quando há números reais.
#[no_mangle]
static _fltused: i32 = 0;

// Quadros grandes tocam cada página da pilha, para ela crescer. O tamanho chega em RAX, e nenhum
// registrador pode mudar.
core::arch::global_asm!(
    ".globl __chkstk",
    "__chkstk:",
    "push rcx",
    "push rax",
    "cmp rax, 0x1000",
    "lea rcx, [rsp + 24]",
    "jb 2f",
    "3:",
    "sub rcx, 0x1000",
    "test [rcx], rcx",
    "sub rax, 0x1000",
    "cmp rax, 0x1000",
    "ja 3b",
    "2:",
    "sub rcx, rax",
    "test [rcx], rcx",
    "pop rax",
    "pop rcx",
    "ret",
);

/// Entrada da DLL.
#[no_mangle]
pub unsafe extern "system" fn entrada(_modulo: usize, motivo: u32, _fixo: usize) -> i32 {
    if motivo == 0 {
        // Até `ExitProcess` direto grava o que os fluxos ainda guardam.
        crate::fluxos::terminar();
    }
    if motivo == 1 {
        let i = FlsAlloc(Some(soltar_thread));
        if i == SEM_FLS {
            return 0;
        }
        FLS.por(i);
        crate::descritores::iniciar();
        crate::fluxos::iniciar();
        crate::tempo::iniciar();
    }
    1
}

extern "C" {
    /// Começo desta DLL na memória; quem liga o arquivo define o símbolo.
    static __ImageBase: u8;
}
/// Provisório: o tratamento de exceções de C++ ainda não existe, e um programa que dependa dele é
/// encerrado. O compilador também põe este tratador nas funções daqui; nelas a exceção só passa.
#[no_mangle]
pub unsafe extern "C" fn __CxxFrameHandler3(
    _r: usize,
    _quadro: usize,
    _c: usize,
    d: *const usize,
) -> i32 {
    // O segundo campo do despacho é a base do módulo da função.
    if *d.add(1) == &raw const __ImageBase as usize {
        return 1;
    }
    fim_rapido()
}
