//! Abrir outros programas: `_spawn*`, `_exec*` e `_cwait`.

use crate::base::*;
use crate::descritores::{abrir_heranca, caminho, Inicio};
use crate::sistema::{_exit, variavel};
use crate::texto::*;
use alloc::vec::Vec;
use core::arch::global_asm;
use core::ptr::null;

#[repr(C)]
struct Criado {
    processo: Handle,
    thread: Handle,
    id: u32,
    id_da_thread: u32,
}
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn CreateProcessW(
        n: *const u16,
        l: *mut u16,
        p: usize,
        t: usize,
        herda: i32,
        op: u32,
        amb: *const u16,
        pasta: *const u16,
        i: *const Inicio,
        c: *mut Criado,
    ) -> i32;
    fn WaitForSingleObject(h: Handle, ms: u32) -> u32;
    fn GetExitCodeProcess(h: Handle, c: *mut u32) -> i32;
    fn CloseHandle(h: Handle) -> i32;
    fn GetFileAttributesW(n: *const u16) -> u32;
    fn GetEnvironmentStringsW() -> *const u16;
    fn FreeEnvironmentStringsW(p: *const u16) -> i32;
}

const ESPERA: i32 = 0;
const TROCA: i32 = 2;
const SOLTO: i32 = 4;
/// Ordem documentada em que as terminações são tentadas.
const TERMINACOES: [&str; 4] = [".com", ".exe", ".bat", ".cmd"];

/// Texto de qualquer dos dois tamanhos, com o zero final.
unsafe fn largo<T: Letra>(p: *const T) -> Vec<u16> {
    if size_of::<T>() == 1 {
        return caminho(p.cast());
    }
    let mut v: Vec<u16> = fatia(p).iter().map(|c| c.n()).collect();
    v.push(0);
    v
}

/// Acha o programa: com ponto no nome, vale como está; sem ponto, tenta as terminações.
unsafe fn achar(nome: &[u16]) -> Option<Vec<u16>> {
    let ultimo = nome
        .rsplit(|c| matches!(*c, 47 | 92 | 58))
        .next()
        .unwrap_or(nome);
    let existe = |v: &Vec<u16>| GetFileAttributesW(v.as_ptr()) != u32::MAX;
    if ultimo.contains(&46) {
        let mut v = nome.to_vec();
        v.push(0);
        return Some(v).filter(existe);
    }
    TERMINACOES
        .iter()
        .map(|t| {
            nome.iter()
                .copied()
                .chain(t.encode_utf16())
                .chain([0])
                .collect()
        })
        .find(existe)
}

/// Ambiente do filho: as pastas ocultas de cada unidade, o que foi pedido e `SystemRoot`.
unsafe fn ambiente<T: Letra>(v: *const *const T) -> Vec<u16> {
    let mut a = Vec::new();
    let b = GetEnvironmentStringsW();
    let mut p = b;
    while !p.is_null() && *p != 0 {
        let n = tamanho(p) + 1;
        if *p == 61 {
            a.extend_from_slice(core::slice::from_raw_parts(p, n));
        }
        p = p.add(n);
    }
    FreeEnvironmentStringsW(b);
    let mut raiz = false;
    let mut i = 0;
    while !(*v.add(i)).is_null() {
        let t = largo(*v.add(i));
        raiz |= t.len() > 11
            && t.iter()
                .zip("systemroot=".encode_utf16())
                .all(|(c, d)| crate::letras::minuscula(*c) == d);
        a.extend_from_slice(&t);
        i += 1;
    }
    if let (false, Some(r)) = (raiz, variavel("SystemRoot")) {
        a.extend("SystemRoot=".encode_utf16());
        a.extend_from_slice(&r);
        a.push(0);
    }
    a.resize((a.len() + 1).max(2), 0);
    a
}

/// O trabalho comum a todas. `busca` também procura nas pastas de `PATH`.
unsafe fn abrir<T: Letra>(
    modo: i32,
    nome: *const T,
    args: *const *const T,
    amb: *const *const T,
    busca: bool,
) -> isize {
    exigir!(!nome.is_null() && (*nome).n() != 0, -1);
    exigir!(
        !args.is_null() && !(*args).is_null() && (**args).n() != 0,
        -1
    );
    exigir!((0..=SOLTO).contains(&modo), -1);
    let mut nome = largo(nome);
    nome.pop();
    let mut achado = achar(&nome);
    if achado.is_none() && busca && !nome.iter().any(|c| matches!(*c, 47 | 92 | 58)) {
        for p in variavel("PATH")
            .unwrap_or_default()
            .split(|c| *c == 59)
            .filter(|p| !p.is_empty())
        {
            let mut t = p.to_vec();
            if !matches!(t.last(), Some(92 | 47)) {
                t.push(92)
            }
            t.extend_from_slice(&nome);
            achado = achar(&t);
            if achado.is_some() {
                break;
            }
        }
    }
    let Some(programa) = achado else {
        anotar(ENOENT);
        return -1;
    };
    // Os argumentos só são juntados com espaços: as aspas ficam por conta de quem chama.
    let mut linha: Vec<u16> = Vec::new();
    let mut i = 0;
    while !(*args.add(i)).is_null() {
        if i > 0 {
            linha.push(32)
        }
        linha.extend_from_slice(&largo(*args.add(i)));
        linha.pop();
        i += 1;
    }
    linha.push(0);
    let amb = if amb.is_null() {
        None
    } else {
        Some(ambiente(amb))
    };
    let (bloco, inicio) = abrir_heranca();
    let mut c = Criado {
        processo: 0,
        thread: 0,
        id: 0,
        id_da_thread: 0,
    };
    let opcoes = 0x400 | if modo == SOLTO { 8 } else { 0 };
    let certo = CreateProcessW(
        programa.as_ptr(),
        linha.as_mut_ptr(),
        0,
        0,
        1,
        opcoes,
        amb.as_ref().map_or(null(), |a| a.as_ptr()),
        null(),
        &inicio,
        &mut c,
    );
    if certo == 0 {
        anotar_sistema();
    }
    drop(bloco);
    if certo == 0 {
        return -1;
    }
    CloseHandle(c.thread);
    match modo {
        TROCA => {
            _exit(0);
            0
        }
        ESPERA => {
            let mut r = 0;
            WaitForSingleObject(c.processo, u32::MAX);
            GetExitCodeProcess(c.processo, &mut r);
            CloseHandle(c.processo);
            r as i32 as isize
        }
        SOLTO => {
            CloseHandle(c.processo);
            0
        }
        _ => c.processo as isize,
    }
}

/// O ambiente das versões `le` vem logo depois do fim da lista.
unsafe extern "C-unwind" fn depois<T>(args: *const *const T) -> *const *const T {
    let mut i = 0;
    while !(*args.add(i)).is_null() {
        i += 1;
    }
    (*args.add(i + 1)).cast()
}

macro_rules! familia {
    ($($t:ty: $sv:ident $sve:ident $svp:ident $svpe:ident $ev:ident $eve:ident $evp:ident $evpe:ident
        $sl:ident $sle:ident $slp:ident $slpe:ident $el:ident $ele:ident $elp:ident $elpe:ident;)*) => { $(
        api! {
            fn $sv(m: i32, n: *const $t, a: *const *const $t) -> isize { abrir(m, n, a, null(), false) }
            fn $sve(m: i32, n: *const $t, a: *const *const $t, e: *const *const $t) -> isize { abrir(m, n, a, e, false) }
            fn $svp(m: i32, n: *const $t, a: *const *const $t) -> isize { abrir(m, n, a, null(), true) }
            fn $svpe(m: i32, n: *const $t, a: *const *const $t, e: *const *const $t) -> isize { abrir(m, n, a, e, true) }
            fn $ev(n: *const $t, a: *const *const $t) -> isize { abrir(TROCA, n, a, null(), false) }
            fn $eve(n: *const $t, a: *const *const $t, e: *const *const $t) -> isize { abrir(TROCA, n, a, e, false) }
            fn $evp(n: *const $t, a: *const *const $t) -> isize { abrir(TROCA, n, a, null(), true) }
            fn $evpe(n: *const $t, a: *const *const $t, e: *const *const $t) -> isize { abrir(TROCA, n, a, e, true) }
        }
        listas! { $t, $sl spawn false false; $sle spawn false true; $slp spawn true false; $slpe spawn true true;
            $el exec false false; $ele exec false true; $elp exec true false; $elpe exec true true; }
    )* };
}
/// Versões com os argumentos soltos: guardam os que vieram em registradores ao lado dos que vieram
/// na pilha, e a lista fica pronta na memória.
macro_rules! listas {
    ($t:ty, $($n:ident $tipo:ident $busca:literal $amb:literal;)*) => { $( mod $n {
        use super::*;
        unsafe extern "C-unwind" fn corpo(m: i32, n: *const $t, a: *const *const $t) -> isize {
            abrir(if stringify!($tipo).len() == 4 { TROCA } else { m }, n, a, if $amb { depois(a) } else { null() }, $busca)
        }
        global_asm!(
            concat!(".globl ", stringify!($n)), concat!(".seh_proc ", stringify!($n)), concat!(stringify!($n), ":"),
            listas!(@ $tipo),
            "call {corpo}", "nop", "add rsp, 40", "ret", ".seh_endproc",
            concat!(".section .drectve,\"yn\""), concat!(".ascii \" -export:", stringify!($n), "\""), ".text",
            corpo = sym corpo,
        );
    } )* };
    // (modo, nome, primeiro, ...)
    (@ spawn) => { "sub rsp, 40\n.seh_stackalloc 40\n.seh_endprologue\nmov [rsp+64], r8\nmov [rsp+72], r9\nlea r8, [rsp+64]" };
    // (nome, primeiro, ...)
    (@ exec) => { "sub rsp, 40\n.seh_stackalloc 40\n.seh_endprologue\nmov [rsp+56], rdx\nmov [rsp+64], r8\nmov [rsp+72], r9\nmov rdx, rcx\nlea r8, [rsp+56]" };
}
familia! {
    u8: _spawnv _spawnve _spawnvp _spawnvpe _execv _execve _execvp _execvpe
        _spawnl _spawnle _spawnlp _spawnlpe _execl _execle _execlp _execlpe;
    u16: _wspawnv _wspawnve _wspawnvp _wspawnvpe _wexecv _wexecve _wexecvp _wexecvpe
        _wspawnl _wspawnle _wspawnlp _wspawnlpe _wexecl _wexecle _wexeclp _wexeclpe;
}

api! {
    /// Espera um filho e devolve o próprio objeto, que deixa de valer.
    fn _cwait(estado: *mut i32, h: isize, _acao: i32) -> isize {
        let mut c = 0;
        let certo = h != -1 && h != -2 && h != 0 && WaitForSingleObject(h as Handle, u32::MAX) == 0 && GetExitCodeProcess(h as Handle, &mut c) != 0;
        if !estado.is_null() { *estado = if certo { c as i32 } else { -1 } }
        if !certo { (*eu()).doserrno = GetLastError(); anotar(10); return -1; }
        CloseHandle(h as Handle);
        h
    }
}
