//! Blocos de memória e cópias.

use crate::base::*;
use core::arch::asm;
use core::ffi::c_void;
use core::ptr::null_mut;

const ZERADA: u32 = 8;
const MAXIMO: usize = usize::MAX - 32;

pub unsafe fn pegar(n: usize, op: u32) -> *mut u8 {
    let p = if n <= MAXIMO {
        HeapAlloc(GetProcessHeap(), op, n.max(1))
    } else {
        null_mut()
    };
    if p.is_null() {
        anotar(ENOMEM);
    }
    p
}

type AoFaltar = unsafe extern "C-unwind" fn(usize) -> i32;
static AO_FALTAR: Global<Option<AoFaltar>> = Global::new(None);
static MODO_NOVO: Global<i32> = Global::new(0);

api! {
    fn malloc(n: usize) -> *mut u8 { pegar(n, 0) }
    fn _malloc_base(n: usize) -> *mut u8 { pegar(n, 0) }
    fn calloc(n: usize, t: usize) -> *mut u8 {
        match n.checked_mul(t) { Some(n) => pegar(n, ZERADA), None => { anotar(ENOMEM); null_mut() } }
    }
    fn _calloc_base(n: usize, t: usize) -> *mut u8 { calloc(n, t) }
    fn free(p: *mut u8) { if !p.is_null() && HeapFree(GetProcessHeap(), 0, p) == 0 { anotar_sistema() } }
    fn _free_base(p: *mut u8) { free(p) }
    fn realloc(p: *mut u8, n: usize) -> *mut u8 {
        if p.is_null() { return pegar(n, 0); }
        if n == 0 { free(p); return null_mut(); }
        let q = if n <= MAXIMO { HeapReAlloc(GetProcessHeap(), 0, p, n) } else { null_mut() };
        if q.is_null() { anotar(ENOMEM) }
        q
    }
    fn _realloc_base(p: *mut u8, n: usize) -> *mut u8 { realloc(p, n) }
    fn _recalloc(p: *mut u8, n: usize, t: usize) -> *mut u8 {
        let Some(novo) = n.checked_mul(t) else { anotar(ENOMEM); return null_mut() };
        let velho = if p.is_null() { 0 } else { _msize(p) };
        let q = realloc(p, novo);
        if !q.is_null() && novo > velho { q.add(velho).write_bytes(0, novo - velho) }
        q
    }
    fn _msize(p: *const u8) -> usize {
        exigir!(!p.is_null(), usize::MAX); HeapSize(GetProcessHeap(), 0, p)
    }
    fn _expand(p: *mut u8, n: usize) -> *mut u8 {
        const NO_LUGAR: u32 = 16;
        exigir!(!p.is_null(), null_mut());
        let q = HeapReAlloc(GetProcessHeap(), NO_LUGAR, p, n.max(1));
        if q.is_null() { anotar(ENOMEM) }
        q
    }
    fn _get_heap_handle() -> usize { GetProcessHeap() }
    fn _heapchk() -> i32 { -2 }
    fn _heapmin() -> i32 { 0 }
    fn _set_new_mode(m: i32) -> i32 {
        exigir!(m == 0 || m == 1, -1); MODO_NOVO.p().replace(m)
    }
    fn _query_new_mode() -> i32 { MODO_NOVO.ler() }
    fn _set_new_handler(f: Option<AoFaltar>) -> Option<AoFaltar> { AO_FALTAR.p().replace(f) }
    fn _query_new_handler() -> Option<AoFaltar> { AO_FALTAR.ler() }
    fn _callnewh(n: usize) -> i32 {
        match AO_FALTAR.ler() { Some(f) => (f(n) != 0) as i32, None => 0 }
    }

    // O bloco alinhado guarda, logo antes dele, o endereço do bloco de verdade.
    fn _aligned_offset_malloc(n: usize, alinha: usize, desvio: usize) -> *mut u8 {
        exigir!(alinha.is_power_of_two() && (desvio == 0 || desvio < n), null_mut());
        let alinha = alinha.max(8);
        let Some(total) = n.checked_add(alinha + 16) else { anotar(ENOMEM); return null_mut() };
        let bruto = pegar(total, 0);
        if bruto.is_null() { return bruto; }
        let p = (bruto as usize + 8 + desvio).next_multiple_of(alinha) - desvio;
        ((p - 8) as *mut usize).write_unaligned(bruto as usize);
        p as *mut u8
    }
    fn _aligned_malloc(n: usize, alinha: usize) -> *mut u8 { _aligned_offset_malloc(n, alinha, 0) }
    fn _aligned_free(p: *mut u8) {
        if !p.is_null() { free(p.sub(8).cast::<*mut u8>().read_unaligned()) }
    }
    fn _aligned_msize(p: *mut u8, _alinha: usize, _desvio: usize) -> usize {
        exigir!(!p.is_null(), usize::MAX);
        let bruto = p.sub(8).cast::<*mut u8>().read_unaligned();
        _msize(bruto) - _alinha.max(8) - 16
    }
    fn _aligned_offset_realloc(p: *mut u8, n: usize, alinha: usize, desvio: usize) -> *mut u8 {
        if p.is_null() { return _aligned_offset_malloc(n, alinha, desvio); }
        if n == 0 { _aligned_free(p); return null_mut(); }
        let bruto = p.sub(8).cast::<*mut u8>().read_unaligned();
        let cabia = _msize(bruto) - (p as usize - bruto as usize);
        let q = _aligned_offset_malloc(n, alinha, desvio);
        if !q.is_null() { memcpy(q.cast(), p.cast(), n.min(cabia)); _aligned_free(p) }
        q
    }
    fn _aligned_realloc(p: *mut u8, n: usize, alinha: usize) -> *mut u8 {
        _aligned_offset_realloc(p, n, alinha, 0)
    }

    fn memcpy_s(d: *mut c_void, cabe: usize, s: *const c_void, n: usize) -> i32 {
        if n == 0 { return 0; }
        exigir!(!d.is_null(), EINVAL);
        if s.is_null() || n > cabe {
            memset(d, 0, cabe);
            let e = if s.is_null() { EINVAL } else { ERANGE };
            invalido(e);
            return e;
        }
        memcpy(d, s, n); 0
    }
    fn memmove_s(d: *mut c_void, cabe: usize, s: *const c_void, n: usize) -> i32 {
        if n == 0 { return 0; }
        exigir!(!d.is_null() && !s.is_null(), EINVAL);
        exigir!(n <= cabe, ERANGE, ERANGE);
        memmove(d, s, n); 0
    }
    fn wmemcpy_s(d: *mut u16, cabe: usize, s: *const u16, n: usize) -> i32 {
        memcpy_s(d.cast(), cabe.saturating_mul(2), s.cast(), n.saturating_mul(2))
    }
    fn wmemmove_s(d: *mut u16, cabe: usize, s: *const u16, n: usize) -> i32 {
        memmove_s(d.cast(), cabe.saturating_mul(2), s.cast(), n.saturating_mul(2))
    }
    fn memchr(p: *const u8, c: i32, n: usize) -> *const u8 {
        for i in 0..n { if *p.add(i) == c as u8 { return p.add(i); } }
        core::ptr::null()
    }
    fn _memccpy(d: *mut u8, s: *const u8, c: i32, n: usize) -> *mut u8 {
        for i in 0..n { *d.add(i) = *s.add(i); if *s.add(i) == c as u8 { return d.add(i + 1); } }
        null_mut()
    }
    fn _memicmp(a: *const u8, b: *const u8, n: usize) -> i32 {
        for i in 0..n {
            let (x, y) = (crate::letras::minuscula_curta(*a.add(i) as u16), crate::letras::minuscula_curta(*b.add(i) as u16));
            if x != y { return x as i32 - y as i32; }
        }
        0
    }
    fn _swab(a: *const u8, b: *mut u8, n: i32) {
        exigir!(!a.is_null() && !b.is_null() && n >= 0, ());
        for i in (0..n as usize / 2 * 2).step_by(2) {
            let (x, y) = (*a.add(i), *a.add(i + 1)); *b.add(i) = y; *b.add(i + 1) = x;
        }
    }
}

// Em assembly, para o compilador não trocar o corpo por uma chamada à própria função.
#[no_mangle]
pub unsafe extern "C" fn memcpy(d: *mut c_void, s: *const c_void, n: usize) -> *mut c_void {
    memmove(d, s, n)
}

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

#[no_mangle]
pub unsafe extern "C" fn memset(d: *mut c_void, c: i32, n: usize) -> *mut c_void {
    asm!("rep stosb", inout("rcx") n => _, inout("rdi") d => _, in("al") c as u8,
        options(nostack, preserves_flags));
    d
}

#[no_mangle]
pub unsafe extern "C" fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> i32 {
    let (a, b) = (a.cast::<u8>(), b.cast::<u8>());
    let mut i = 0;
    while i < n {
        // A leitura volátil impede o compilador de trocar o laço por `memcmp`.
        let (x, y) = (a.add(i).read_volatile(), b.add(i).read_volatile());
        if x != y {
            return if x < y { -1 } else { 1 };
        }
        i += 1;
    }
    0
}
