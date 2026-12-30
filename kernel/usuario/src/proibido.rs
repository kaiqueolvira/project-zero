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

/// Divide com um dos avisos de erro do SSE ligado.
fn sse(aviso: u32, a: f32, b: f32) {
    let controle = 0x1f80 & !aviso;
    // SAFETY: muda só o controle do SSE desta thread, que vai ser encerrada.
    unsafe {
        core::arch::asm!(
            "ldmxcsr [{c}]", "movd xmm0, {a:e}", "movd xmm1, {b:e}", "divss xmm0, xmm1",
            c = in(reg) &controle, a = in(reg) a.to_bits(), b = in(reg) b.to_bits(),
            out("xmm0") _, out("xmm1") _,
        )
    }
}

/// O mesmo no coprocessador antigo: 1/0, ou 0/0 se `zeros`.
fn x87(aviso: u16, zeros: u32) {
    let controle = 0x37fu16 & !aviso;
    // SAFETY: como em `sse`.
    unsafe {
        core::arch::asm!(
            "fldcw [{c}]", "fld1", "fldz", "test {z:e}, {z:e}", "jz 2f", "fst st(1)", "2:",
            "fdivp st(1), st", "fwait",
            c = in(reg) &controle, z = in(reg) zeros,
        )
    }
}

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
            // Contas com vírgula, com o aviso de cada erro ligado.
            24 => sse(1 << 9, 1.0, 0.0),
            25 => sse(1 << 7, 0.0, 0.0),
            26 => sse(1 << 10, f32::MAX, f32::MIN_POSITIVE),
            27 => sse(1 << 11, f32::MIN_POSITIVE, f32::MAX),
            28 => sse(1 << 12, 1.0, 3.0),
            29 => x87(1 << 2, 0),
            30 => x87(1 << 0, 1),
            // Parada pedida pelo próprio programa.
            31 => asm!("int 0x29", in("ecx") 7),
            32 => asm!("div byte ptr [{}]", in(reg) &0u8, inout("ax") 1u16 => _),
            33 => asm!("div byte ptr [{}]", in(reg) &1u8, inout("ax") 0x100u16 => _),
            34 => asm!("mov dr7, {}", in(reg) 0u64),
            35 => asm!("sgdt [{}]", "lgdt [{}]", in(reg) &mut [0u64; 2], in(reg) &[0u64; 2]),
            _ => {}
        }
    }
}
