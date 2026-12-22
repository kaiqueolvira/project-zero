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

/// Esquece a tradução guardada de um endereço.
pub fn esquecer_pagina(e: u64) {
    // SAFETY: só limpa o cache de tradução.
    unsafe { asm!("invlpg [{}]", in(reg) e, options(nostack)) }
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
