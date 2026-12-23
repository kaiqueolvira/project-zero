//! Faz uma coisa proibida, escolhida pelo argumento. Se sobreviver, sai com 0.
#![no_std]
#![no_main]

use basculante_usuario::*;
use core::arch::asm;

/// Gasta a pilha até o fim.
#[inline(never)]
#[allow(unconditional_recursion)]
fn afundar(n: u64) -> u64 {
    let b = [n; 64];
    core::hint::black_box(&b);
    afundar(n + 1) + core::hint::black_box(b)[1]
}

static LEITURA: u64 = 5;

#[no_mangle]
extern "C" fn inicio(caso: u64) -> ! {
    // SAFETY: nenhuma destas é válida, de propósito: o processador deve impedir todas, e o
    // programa morre na hora.
    unsafe {
        match caso {
            0 => _ = (core::ptr::without_provenance::<u8>(8)).read_volatile(),
            1 => _ = (0xffff_ffff_8000_0000 as *const u8).read_volatile(),
            2 => (0xffff_8000_0010_0000 as *mut u8).write_volatile(1),
            3 => (inicio as *const () as *mut u8).write_volatile(0x90),
            4 => (&raw const LEITURA as *mut u64).write_volatile(6),
            5 => {
                // Instrução "ret" gravada na pilha, que não é executável.
                let b = [0xc3u8; 16];
                asm!("call {}", in(reg) &b);
            }
            6 => asm!("cli"),
            7 => asm!("out dx, al", in("dx") 0x64u16, in("al") 0xfeu8),
            8 => _ = afundar(0),
            9 => asm!("int 0x40"),
            10 => asm!("ud2"),
            11 => asm!("div {z:e}", z = in(reg) 0, inout("eax") 1 => _, inout("edx") 0 => _),
            12 => _ = (0x8000_0000_0000_0000 as *const u8).read_volatile(),
            13 => asm!("mov cr3, {}", in(reg) 0u64),
            // Passo a passo: a armadilha pertence só ao programa.
            14 => asm!("pushfq", "or qword ptr [rsp], 0x100", "popfq", "nop"),
            _ => {}
        }
    }
    sair(0)
}
