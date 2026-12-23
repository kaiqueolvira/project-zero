// Ações proibidas. Este arquivo é incluído no programa `invalido`, que roda no nosso kernel, e no
// comparador, que roda no Windows: os dois fazem exatamente o mesmo.

/// Gasta a pilha até o fim.
#[inline(never)]
#[allow(unconditional_recursion)]
fn afundar(n: u64) -> u64 {
    let b = [n; 64];
    core::hint::black_box(&b);
    afundar(n + 1) + core::hint::black_box(b)[1]
}

static LEITURA: u64 = 5;

/// Os números seguem `basculante_comum::falhas::CASOS`. Fora deles, não faz nada.
fn fazer(caso: u64) {
    use core::arch::asm;
    // SAFETY: nenhuma destas é válida, de propósito: o processador deve impedir todas, e o
    // programa morre na hora.
    unsafe {
        match caso {
            0 => asm!("mov al, [{}]", in(reg) 8u64, out("al") _),
            1 => asm!("mov al, [{}]", in(reg) 0xffff_ffff_8000_0000u64, out("al") _),
            2 => asm!("mov byte ptr [{}], 1", in(reg) 0xffff_8000_0010_0000u64),
            3 => asm!("mov byte ptr [{}], 0x90", in(reg) fazer as *const ()),
            4 => asm!("mov byte ptr [{}], 6", in(reg) &raw const LEITURA),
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
            12 => asm!("mov al, [{}]", in(reg) 0x8000_0000_0000_0000u64, out("al") _),
            13 => asm!("mov cr3, {}", in(reg) 0u64),
            // Passo a passo: a armadilha pertence só ao programa.
            14 => asm!("pushfq", "or qword ptr [rsp], 0x100", "popfq", "nop"),
            15 => asm!("int3"),
            16 => asm!("div {z:e}", z = in(reg) 1, inout("eax") 1 => _, inout("edx") 1 => _),
            17 => asm!("movaps xmm0, [{}]", in(reg) (&raw const LEITURA as u64 & !15) + 1, out("xmm0") _),
            18 => asm!("hlt"),
            19 => asm!(".byte 0xf0, 0x90"),
            20 => asm!("rdmsr", in("ecx") 0x1b, out("eax") _, out("edx") _),
            21 => asm!("mov rsp, {}", "push 0", in(reg) 0x8000_0000_0000_0000u64),
            22 => asm!("mov ds, {:x}", in(reg) 0x58u16),
            23 => asm!("jmp {}", in(reg) 0x8000_0000_0000_0000u64),
            _ => {}
        }
    }
}
