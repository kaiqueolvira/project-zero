//! Instruções do processador que o Rust não oferece.

use core::arch::asm;

pub fn ligar_interrupcoes() {
    // SAFETY: só é chamada depois de instalar a tabela de interrupções.
    unsafe { asm!("sti", options(nomem, nostack)) }
}

/// Desliga e diz se estavam ligadas.
pub fn desligar_interrupcoes() -> bool {
    let f: u64;
    // SAFETY: lê os indicadores e desliga interrupções; não toca em outra memória.
    unsafe { asm!("pushfq", "pop {}", "cli", out(reg) f) };
    f & (1 << 9) != 0
}

/// Dorme até a próxima interrupção.
pub fn esperar_interrupcao() {
    // SAFETY: `sti` só vale depois da instrução seguinte, então nenhuma interrupção se perde.
    unsafe { asm!("sti", "hlt", options(nomem, nostack)) }
}

pub fn parar() -> ! {
    loop {
        // SAFETY: fim da linha.
        unsafe { asm!("cli", "hlt", options(nomem, nostack)) }
    }
}

/// # Safety
/// A porta precisa ser de um dispositivo que aceite esta escrita.
pub unsafe fn sair8(porta: u16, v: u8) {
    // SAFETY: garantido por quem chama.
    unsafe { asm!("out dx, al", in("dx") porta, in("al") v, options(nomem, nostack)) }
}
/// # Safety
/// Como `sair8`.
pub unsafe fn sair32(porta: u16, v: u32) {
    // SAFETY: garantido por quem chama.
    unsafe { asm!("out dx, eax", in("dx") porta, in("eax") v, options(nomem, nostack)) }
}
/// # Safety
/// A leitura não pode ter efeito indesejado no dispositivo.
pub unsafe fn entrar8(porta: u16) -> u8 {
    let v;
    // SAFETY: garantido por quem chama.
    unsafe { asm!("in al, dx", in("dx") porta, out("al") v, options(nomem, nostack)) };
    v
}
/// # Safety
/// Como `entrar8`.
pub unsafe fn entrar32(porta: u16) -> u32 {
    let v;
    // SAFETY: garantido por quem chama.
    unsafe { asm!("in eax, dx", in("dx") porta, out("eax") v, options(nomem, nostack)) };
    v
}

/// # Safety
/// Como `sair8`.
pub unsafe fn sair16(porta: u16, v: u16) {
    // SAFETY: garantido por quem chama.
    unsafe { asm!("out dx, ax", in("dx") porta, in("ax") v, options(nomem, nostack)) }
}
/// # Safety
/// Como `entrar8`.
pub unsafe fn entrar16(porta: u16) -> u16 {
    let v;
    // SAFETY: garantido por quem chama.
    unsafe { asm!("in ax, dx", in("dx") porta, out("ax") v, options(nomem, nostack)) };
    v
}

/// # Safety
/// O registrador precisa existir neste processador.
pub unsafe fn ler_msr(n: u32) -> u64 {
    let (a, d): (u32, u32);
    // SAFETY: garantido por quem chama.
    unsafe { asm!("rdmsr", in("ecx") n, out("eax") a, out("edx") d, options(nomem, nostack)) };
    u64::from(d) << 32 | u64::from(a)
}
/// # Safety
/// O registrador precisa existir e o valor ser válido para ele.
pub unsafe fn gravar_msr(n: u32, v: u64) {
    // SAFETY: garantido por quem chama.
    unsafe {
        asm!("wrmsr", in("ecx") n, in("eax") v as u32, in("edx") (v >> 32) as u32, options(nostack))
    }
}

/// Endereço que causou a última falha de página.
pub fn endereco_da_falha() -> u64 {
    let v;
    // SAFETY: só leitura.
    unsafe { asm!("mov {}, cr2", out(reg) v, options(nomem, nostack)) };
    v
}

pub fn tabela_de_paginas() -> u64 {
    let v: u64;
    // SAFETY: só leitura.
    unsafe { asm!("mov {}, cr3", out(reg) v, options(nomem, nostack)) };
    v & 0x000f_ffff_ffff_f000
}

/// # Safety
/// A tabela precisa mapear o kernel inteiro e a pilha atual.
pub unsafe fn trocar_tabela(raiz: u64) {
    // SAFETY: garantido por quem chama.
    unsafe { asm!("mov cr3, {}", in(reg) raiz, options(nostack)) }
}

/// Erros de conta marcados e com aviso ligado: SSE e x87. Os do x87 são apagados, para não
/// aparecerem de novo.
pub fn erros_de_conta() -> (u32, u32) {
    let (mut sse, mut controle, mut estado) = (0u32, 0u16, 0u16);
    // SAFETY: grava nas três variáveis e só mexe no estado de ponto flutuante do programa, que o
    // kernel não usa.
    unsafe {
        asm!(
            "stmxcsr [{}]", "fnstcw [{}]", "fnstsw [{}]", "fnclex",
            in(reg) &mut sse, in(reg) &mut controle, in(reg) &mut estado,
        )
    }
    (sse & !(sse >> 7) & 0x3f, u32::from(estado & !controle) & 0x3f)
}

/// Esquece a tradução guardada de um endereço.
pub fn esquecer_pagina(e: u64) {
    // SAFETY: só limpa o cache de tradução.
    unsafe { asm!("invlpg [{}]", in(reg) e, options(nostack)) }
}

/// Impede o kernel de executar ou acessar por engano a memória dos programas, se o processador
/// souber, e permite o uso de SSE por eles. Devolve (execução, acesso).
pub fn proteger_do_usuario() -> (bool, bool) {
    use core::arch::x86_64::{__cpuid, __cpuid_count};
    let b = if __cpuid(0).eax >= 7 { __cpuid_count(7, 0).ebx } else { 0 };
    let (smep, smap) = (b & (1 << 7) != 0, b & (1 << 20) != 0);
    // SAFETY: liga só o que o processador informou ter. O kernel nunca usa endereço de programa.
    // Bits 9 e 10 permitem SSE; em CR0, tira a emulação (2), liga o acompanhamento (1) e faz os
    // erros de conta virarem exceção (5).
    unsafe {
        let (mut c4, mut c0): (u64, u64);
        asm!("mov {}, cr4", "mov {}, cr0", out(reg) c4, out(reg) c0, options(nomem, nostack));
        c4 |= 1 << 9 | 1 << 10 | u64::from(smep) << 20 | u64::from(smap) << 21;
        c0 = c0 & !(1 << 2 | 1 << 3) | 1 << 1 | 1 << 5;
        asm!("mov cr0, {}", "mov cr4, {}", in(reg) c0, in(reg) c4, options(nostack));
    }
    (smep, smap)
}

/// Faz o próprio kernel respeitar páginas só de leitura.
pub fn proteger_escrita() {
    // SAFETY: liga o bit 16 (WP) de CR0; os trechos graváveis do kernel estão marcados assim.
    unsafe {
        let mut v: u64;
        asm!("mov {}, cr0", out(reg) v, options(nomem, nostack));
        v |= 1 << 16;
        asm!("mov cr0, {}", in(reg) v, options(nostack));
    }
}

/// Um número difícil de adivinhar: o do gerador do processador, se houver, e o contador de
/// ciclos em momentos que dependem da memória e das interrupções.
pub fn sortear() -> u64 {
    use core::arch::x86_64::{__cpuid, _rdtsc};
    let mut s = 0x9e37_79b9_7f4a_7c15u64;
    let mut juntar = |v: u64| {
        s = (s ^ v).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        s ^= s >> 29;
    };
    for _ in 0..64 {
        // SAFETY: ler o contador não tem efeito.
        juntar(unsafe { _rdtsc() });
        // Esta instrução leva um tempo que varia de uma vez para outra.
        core::hint::black_box(__cpuid(0));
    }
    if __cpuid(1).ecx & 1 << 30 != 0 {
        for _ in 0..16 {
            let (v, certo): (u64, u8);
            // SAFETY: o processador disse que tem a instrução; ela só muda os dois registradores.
            unsafe { asm!("rdrand {v}", "setc {c}", v = out(reg) v, c = out(reg_byte) certo, options(nomem, nostack)) };
            if certo != 0 {
                juntar(v);
            }
        }
    }
    s
}
