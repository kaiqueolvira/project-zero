//! `setjmp`, `longjmp` e o tratador de `__try` em C.

use crate::base::*;
use core::arch::global_asm;

#[repr(C)]
pub struct Registro {
    pub codigo: u32,
    pub marcas: u32,
    pub anterior: *mut Registro,
    pub endereco: usize,
    pub quantos: u32,
    pub dados: [usize; 15],
}
#[repr(C)]
pub struct Despacho {
    pc: usize,
    base: usize,
    funcao: usize,
    pub quadro: usize,
    alvo: usize,
    contexto: usize,
    tratador: usize,
    dados: *const u32,
    historia: usize,
    escopo: u32,
}
#[repr(C)]
struct Ponteiros {
    registro: *mut Registro,
    contexto: usize,
}
#[repr(C, align(16))]
struct Contexto([u8; 1232]);

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system-unwind" {
    fn RtlUnwindEx(quadro: usize, alvo: usize, r: *mut Registro, volta: usize, c: usize, h: usize);
}
const DESFAZENDO: u32 = 0x66;
const NO_ALVO: u32 = 0x20;
const SEGUE: i32 = 0;
const PROCURA: i32 = 1;

type Filtro = unsafe extern "C-unwind" fn(*const Ponteiros, usize) -> i32;
type Final = unsafe extern "C-unwind" fn(u8, usize);

api! {
    fn __C_specific_handler(r: *mut Registro, quadro: usize, c: usize, d: *mut Despacho) -> i32 {
        let d = &mut *d;
        let pc = (d.pc - d.base) as u32;
        let n = *d.dados;
        let trechos = core::slice::from_raw_parts(d.dados.add(1).cast::<[u32; 4]>(), n as usize);
        let desfazendo = (*r).marcas & DESFAZENDO != 0;
        for i in d.escopo..n {
            let [de, ate, trata, pula] = trechos[i as usize];
            if pc < de || pc >= ate { continue; }
            if !desfazendo {
                if pula == 0 { continue; }
                let p = Ponteiros { registro: r, contexto: c };
                let v = if trata == 1 { 1 } else { core::mem::transmute::<usize, Filtro>(d.base + trata as usize)(&p, quadro) };
                if v < 0 { return SEGUE; }
                if v > 0 { RtlUnwindEx(quadro, d.base + pula as usize, r, (*r).codigo as usize, d.contexto, d.historia); }
                continue;
            }
            let alvo = d.alvo.wrapping_sub(d.base) as u32;
            if (*r).marcas & NO_ALVO != 0 {
                // O destino está dentro deste mesmo trecho: nada mais a desfazer aqui.
                if alvo >= de && alvo < ate && trechos.iter().any(|t| t[0] == de && t[1] == ate) { return PROCURA; }
                if pula != 0 && alvo == pula { return PROCURA; }
            }
            if pula == 0 {
                d.escopo = i + 1;
                core::mem::transmute::<usize, Final>(d.base + trata as usize)(1, quadro);
            }
        }
        PROCURA
    }
    fn __current_exception() -> *mut usize { &raw mut (*eu()).excecao[0] }
    fn __current_exception_context() -> *mut usize { &raw mut (*eu()).excecao[1] }
    fn longjmp(b: *const [usize; 32], v: i32) {
        const SALTO_LONGO: u32 = 0x8000_0026;
        let v = if v == 0 { 1 } else { v };
        if (*b)[0] == 0 { voltar(b, v) }
        let mut r: Registro = core::mem::zeroed();
        r.codigo = SALTO_LONGO;
        r.quantos = 1;
        r.dados[0] = b as usize;
        let mut c = Contexto([0; 1232]);
        RtlUnwindEx((*b)[0], (*b)[10], &mut r, v as u32 as usize, (&raw mut c) as usize, 0);
    }
}
extern "C" {
    fn voltar(b: *const [usize; 32], v: i32) -> !;
}

// Registradores preservados, na ordem pública de `_JUMP_BUFFER`.
global_asm!(
    ".globl __intrinsic_setjmp",
    ".globl __intrinsic_setjmpex",
    ".globl voltar",
    "__intrinsic_setjmp:",
    "__intrinsic_setjmpex:",
    "mov [rcx], rdx",
    "mov [rcx+8], rbx",
    "lea rax, [rsp+8]",
    "mov [rcx+16], rax",
    "mov [rcx+24], rbp",
    "mov [rcx+32], rsi",
    "mov [rcx+40], rdi",
    "mov [rcx+48], r12",
    "mov [rcx+56], r13",
    "mov [rcx+64], r14",
    "mov [rcx+72], r15",
    "mov rax, [rsp]",
    "mov [rcx+80], rax",
    "stmxcsr [rcx+88]",
    "fnstcw [rcx+92]",
    "movdqa [rcx+96], xmm6",
    "movdqa [rcx+112], xmm7",
    "movdqa [rcx+128], xmm8",
    "movdqa [rcx+144], xmm9",
    "movdqa [rcx+160], xmm10",
    "movdqa [rcx+176], xmm11",
    "movdqa [rcx+192], xmm12",
    "movdqa [rcx+208], xmm13",
    "movdqa [rcx+224], xmm14",
    "movdqa [rcx+240], xmm15",
    "xor eax, eax",
    "ret",
    "voltar:",
    "mov eax, edx",
    "mov rbx, [rcx+8]",
    "mov rsp, [rcx+16]",
    "mov rbp, [rcx+24]",
    "mov rsi, [rcx+32]",
    "mov rdi, [rcx+40]",
    "mov r12, [rcx+48]",
    "mov r13, [rcx+56]",
    "mov r14, [rcx+64]",
    "mov r15, [rcx+72]",
    "ldmxcsr [rcx+88]",
    "fldcw [rcx+92]",
    "movdqa xmm6, [rcx+96]",
    "movdqa xmm7, [rcx+112]",
    "movdqa xmm8, [rcx+128]",
    "movdqa xmm9, [rcx+144]",
    "movdqa xmm10, [rcx+160]",
    "movdqa xmm11, [rcx+176]",
    "movdqa xmm12, [rcx+192]",
    "movdqa xmm13, [rcx+208]",
    "movdqa xmm14, [rcx+224]",
    "movdqa xmm15, [rcx+240]",
    "jmp [rcx+80]",
    ".section .drectve,\"yn\"",
    ".ascii \" -export:__intrinsic_setjmp -export:__intrinsic_setjmpex\"",
    ".text",
);
