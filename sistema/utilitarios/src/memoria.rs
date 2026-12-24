//! Memória do programa e as funções que o compilador exige.

use crate::{sair, Handle};
use core::alloc::{GlobalAlloc, Layout};
use core::arch::asm;
use core::ffi::{c_char, c_void};

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetProcessHeap() -> Handle;
    fn HeapAlloc(h: Handle, op: u32, n: usize) -> *mut u8;
    fn HeapReAlloc(h: Handle, op: u32, p: *mut u8, n: usize) -> *mut u8;
    fn HeapFree(h: Handle, op: u32, p: *mut u8) -> i32;
}

struct Alocador;
// SAFETY: o heap do processo alinha em 16, e nada aqui pede mais que isso.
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
    sair(3)
}

/// # Safety
/// Como em C.
#[no_mangle]
pub unsafe extern "C" fn memcpy(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void {
    memmove(d, s, n)
}
/// # Safety
/// Como em C.
#[no_mangle]
pub unsafe extern "C" fn memmove(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void {
    if (d as usize).wrapping_sub(s as usize) >= n {
        asm!("rep movsb", inout("rcx") n => _, inout("rdi") d => _, inout("rsi") s => _,
            options(nostack, preserves_flags));
    } else {
        asm!("std", "rep movsb", "cld", inout("rcx") n => _,
            inout("rdi") d.cast::<u8>().wrapping_add(n).wrapping_sub(1) => _,
            inout("rsi") s.cast::<u8>().wrapping_add(n).wrapping_sub(1) => _, options(nostack));
    }
    d
}
/// # Safety
/// Como em C.
#[no_mangle]
pub unsafe extern "C" fn memset(d: *mut c_void, c: i32, n: usize) -> *mut c_void {
    asm!("rep stosb", inout("rcx") n => _, inout("rdi") d => _, in("al") c as u8,
        options(nostack, preserves_flags));
    d
}
/// # Safety
/// Como em C.
#[no_mangle]
pub unsafe extern "C" fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> i32 {
    let (a, b) = (a.cast::<u8>(), b.cast::<u8>());
    for i in 0..n {
        // A leitura volátil impede o compilador de trocar o laço por `memcmp`.
        let (x, y) = (a.add(i).read_volatile(), b.add(i).read_volatile());
        if x != y {
            return if x < y { -1 } else { 1 };
        }
    }
    0
}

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

/// O compilador procura este nome quando há números reais.
#[no_mangle]
static _fltused: i32 = 0;

/// Aqui não há exceções a tratar: `1` manda procurar o próximo tratador.
#[no_mangle]
extern "C" fn __CxxFrameHandler3(_r: usize, _quadro: usize, _c: usize, _d: usize) -> i32 {
    1
}

/// # Safety
/// Como em C.
#[no_mangle]
pub unsafe extern "C" fn strlen(s: *const c_char) -> usize {
    let mut n = 0;
    while s.add(n).read_volatile() != 0 {
        n += 1
    }
    n
}
