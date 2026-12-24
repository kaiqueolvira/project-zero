//! Páginas de código, maiúsculas e comparação, pela `kernel32`.

use alloc::vec::Vec;
use core::ptr::{null, null_mut};

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn MultiByteToWideChar(p: u32, op: u32, s: *const u8, n: i32, d: *mut u16, c: i32) -> i32;
    fn WideCharToMultiByte(
        p: u32,
        op: u32,
        s: *const u16,
        n: i32,
        d: *mut u8,
        c: i32,
        padrao: *const u8,
        usou: *mut i32,
    ) -> i32;
    fn LCMapStringW(lingua: u32, op: u32, s: *const u16, n: i32, d: *mut u16, c: i32) -> i32;
    fn CompareStringW(l: u32, op: u32, a: *const u16, n: i32, b: *const u16, m: i32) -> i32;
}

const DA_PESSOA: u32 = 0x400;

pub fn decodificar(pagina: u32, b: &[u8]) -> Vec<u16> {
    if b.is_empty() {
        return Vec::new();
    }
    // Nenhuma página dá mais letras que bytes.
    let mut v = alloc::vec![0u16; b.len()];
    // SAFETY: os tamanhos são os das duas fatias.
    let n = unsafe {
        MultiByteToWideChar(
            pagina,
            0,
            b.as_ptr(),
            b.len() as i32,
            v.as_mut_ptr(),
            v.len() as i32,
        )
    };
    v.truncate(n.max(0) as usize);
    v
}

/// Como os comparadores leem: em UTF-8 eles tomam cada byte por uma letra (observado).
pub fn byte_a_byte(pagina: u32, b: &[u8]) -> Vec<u16> {
    if pagina == 65001 {
        b.iter().map(|&c| c as u16).collect()
    } else {
        decodificar(pagina, b)
    }
}

pub fn codificar(pagina: u32, t: &[u16]) -> Vec<u8> {
    if t.is_empty() {
        return Vec::new();
    }
    let mut v = alloc::vec![0u8; t.len() * 4];
    // SAFETY: os tamanhos são os das duas fatias.
    let n = unsafe {
        WideCharToMultiByte(
            pagina,
            0,
            t.as_ptr(),
            t.len() as i32,
            v.as_mut_ptr(),
            v.len() as i32,
            null(),
            null_mut(),
        )
    };
    v.truncate(n.max(0) as usize);
    v
}

pub fn maiusculas(t: &[u16]) -> Vec<u16> {
    let mut v = t.to_vec();
    if !t.is_empty() {
        // SAFETY: trocar letra por letra não muda o tamanho.
        unsafe {
            LCMapStringW(
                DA_PESSOA,
                0x200,
                t.as_ptr(),
                t.len() as i32,
                v.as_mut_ptr(),
                v.len() as i32,
            )
        };
    }
    v
}

/// Compara na ordem do idioma da pessoa.
pub fn comparar(a: &[u16], b: &[u16], opcoes: u32) -> i32 {
    // SAFETY: os tamanhos são os das fatias; ponteiro de fatia nunca é nulo.
    let r = unsafe {
        CompareStringW(
            DA_PESSOA,
            opcoes,
            a.as_ptr(),
            a.len() as i32,
            b.as_ptr(),
            b.len() as i32,
        )
    };
    r - 2
}
