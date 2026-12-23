//! `qsort`, `bsearch` e parentes.

use crate::base::*;
use alloc::vec::Vec;
use core::ptr::null_mut;

type Compara = unsafe extern "C-unwind" fn(*const u8, *const u8) -> i32;

/// Troca dois itens de `t` bytes.
unsafe fn trocar(a: *mut u8, b: *mut u8, t: usize) {
    if a != b {
        core::ptr::swap_nonoverlapping(a, b, t)
    }
}

/// Ordenação rápida com inserção nos trechos pequenos. A pilha é explícita e nunca passa de 64.
unsafe fn ordenar(v: *mut u8, n: usize, t: usize, c: &dyn Fn(*const u8, *const u8) -> i32) {
    let mut pilha: Vec<(usize, usize)> = Vec::with_capacity(64);
    if n > 1 {
        pilha.push((0, n))
    }
    let item = |i: usize| v.add(i * t);
    while let Some((mut a, mut b)) = pilha.pop() {
        while b - a > 8 {
            let meio = a + (b - a) / 2;
            // Mediana de três vai para a primeira posição.
            if c(item(a), item(meio)) > 0 {
                trocar(item(a), item(meio), t)
            }
            if c(item(a), item(b - 1)) > 0 {
                trocar(item(a), item(b - 1), t)
            }
            if c(item(meio), item(b - 1)) > 0 {
                trocar(item(meio), item(b - 1), t)
            }
            trocar(item(a), item(meio), t);
            let (mut i, mut j) = (a, b);
            loop {
                loop {
                    i += 1;
                    if i >= b || c(item(i), item(a)) >= 0 {
                        break;
                    }
                }
                loop {
                    j -= 1;
                    if j <= a || c(item(j), item(a)) <= 0 {
                        break;
                    }
                }
                if i >= j {
                    break;
                }
                trocar(item(i), item(j), t);
            }
            trocar(item(a), item(j), t);
            // O trecho maior espera; o menor continua, e a pilha fica curta.
            if j - a > b - j - 1 {
                pilha.push((a, j));
                a = j + 1
            } else {
                pilha.push((j + 1, b));
                b = j
            }
        }
        for i in a + 1..b {
            let mut j = i;
            while j > a && c(item(j - 1), item(j)) > 0 {
                trocar(item(j - 1), item(j), t);
                j -= 1
            }
        }
    }
}
unsafe fn procurar(
    k: *const u8,
    v: *const u8,
    n: usize,
    t: usize,
    c: &dyn Fn(*const u8, *const u8) -> i32,
) -> *const u8 {
    let (mut a, mut b) = (0, n);
    while a < b {
        let m = a + (b - a) / 2;
        let p = v.add(m * t);
        match c(k, p) {
            0 => return p,
            r if r < 0 => b = m,
            _ => a = m + 1,
        }
    }
    core::ptr::null()
}
unsafe fn em_linha(
    k: *const u8,
    v: *mut u8,
    n: *mut u32,
    t: u32,
    poe: bool,
    c: &dyn Fn(*const u8, *const u8) -> i32,
) -> *mut u8 {
    for i in 0..*n as usize {
        let p = v.add(i * t as usize);
        if c(k, p) == 0 {
            return p;
        }
    }
    if !poe {
        return null_mut();
    }
    let p = v.add(*n as usize * t as usize);
    core::ptr::copy_nonoverlapping(k, p, t as usize);
    *n += 1;
    p
}
type ComparaS = unsafe extern "C-unwind" fn(usize, *const u8, *const u8) -> i32;

api! {
    fn qsort(v: *mut u8, n: usize, t: usize, c: Option<Compara>) {
        exigir!(!v.is_null() || n == 0, ());
        exigir!(t > 0, ());
        let Some(c) = c else { invalido(EINVAL); return };
        ordenar(v, n, t, &|a, b| c(a, b))
    }
    fn qsort_s(v: *mut u8, n: usize, t: usize, c: Option<ComparaS>, x: usize) {
        exigir!(!v.is_null() || n == 0, ());
        exigir!(t > 0, ());
        let Some(c) = c else { invalido(EINVAL); return };
        ordenar(v, n, t, &|a, b| c(x, a, b))
    }
    fn bsearch(k: *const u8, v: *const u8, n: usize, t: usize, c: Option<Compara>) -> *const u8 {
        exigir!(!v.is_null() || n == 0, null_mut());
        exigir!(t > 0, null_mut());
        let Some(c) = c else { invalido(EINVAL); return null_mut() };
        procurar(k, v, n, t, &|a, b| c(a, b))
    }
    fn bsearch_s(k: *const u8, v: *const u8, n: usize, t: usize, c: Option<ComparaS>, x: usize) -> *const u8 {
        exigir!(!v.is_null() || n == 0, null_mut());
        exigir!(t > 0, null_mut());
        let Some(c) = c else { invalido(EINVAL); return null_mut() };
        procurar(k, v, n, t, &|a, b| c(x, a, b))
    }
    fn _lfind(k: *const u8, v: *mut u8, n: *mut u32, t: u32, c: Compara) -> *mut u8 { em_linha(k, v, n, t, false, &|a, b| c(a, b)) }
    fn _lsearch(k: *const u8, v: *mut u8, n: *mut u32, t: u32, c: Compara) -> *mut u8 { em_linha(k, v, n, t, true, &|a, b| c(a, b)) }
    fn _lfind_s(k: *const u8, v: *mut u8, n: *mut u32, t: usize, c: ComparaS, x: usize) -> *mut u8 { em_linha(k, v, n, t as u32, false, &|a, b| c(x, a, b)) }
    fn _lsearch_s(k: *const u8, v: *mut u8, n: *mut u32, t: usize, c: ComparaS, x: usize) -> *mut u8 { em_linha(k, v, n, t as u32, true, &|a, b| c(x, a, b)) }
}
