//! Controlador de interrupções do processador e seu relógio (spec K01).

use crate::cpu::*;
use crate::interrupcoes::{VETOR_ESPURIO, VETOR_RELOGIO};
use crate::memoria;
use basculante_comum::acpi::{Cronometro, CRONOMETRO_HZ};
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

pub const PULSOS_POR_SEGUNDO: u64 = 100;

static PULSOS: AtomicU64 = AtomicU64::new(0);
static LOCAL: AtomicU64 = AtomicU64::new(0);

// Posições dos registradores (manual da Intel, volume 3, capítulo do APIC).
const FIM: u64 = 0xb0;
const ESPURIO: u64 = 0xf0;
const TEMPORIZADOR: u64 = 0x320;
const LINHA_0: u64 = 0x350;
const LINHA_1: u64 = 0x360;
const INICIAL: u64 = 0x380;
const ATUAL: u64 = 0x390;
const DIVISOR: u64 = 0x3e0;
const MASCARADO: u32 = 1 << 16;
const PERIODICO: u32 = 1 << 17;

fn gravar(r: u64, v: u32) {
    // SAFETY: `LOCAL` aponta para a página do controlador, mapeada em `iniciar`.
    unsafe { ((LOCAL.load(Relaxed) + r) as *mut u32).write_volatile(v) }
}
fn ler(r: u64) -> u32 {
    // SAFETY: como em `gravar`.
    unsafe { ((LOCAL.load(Relaxed) + r) as *const u32).read_volatile() }
}

/// Avisa o controlador que a interrupção foi tratada.
pub fn confirmar() {
    gravar(FIM, 0);
}

/// Número deste processador, para os outros controladores mandarem interrupções a ele.
pub fn identidade() -> u8 {
    (ler(0x20) >> 24) as u8
}

pub fn pulso() {
    PULSOS.fetch_add(1, Relaxed);
    confirmar();
}

pub fn pulsos() -> u64 {
    PULSOS.load(Relaxed)
}

/// Desliga o par antigo de controladores, já com os números longe das exceções.
fn desligar_antigos() {
    // SAFETY: sequência de início do 8259 seguida da máscara de todas as linhas.
    unsafe {
        for (porta, v) in [
            (0x20, 0x11), (0xa0, 0x11), (0x21, 0x20), (0xa1, 0x28), (0x21, 4), (0xa1, 2),
            (0x21, 1), (0xa1, 1), (0x21, 0xff), (0xa1, 0xff),
        ] {
            sair8(porta, v);
        }
    }
}

/// Espera 10 ms contados pelo temporizador antigo (1.193.182 Hz), canal 2, sem som.
fn esperar_10_ms() -> bool {
    const CONTAGEM: u16 = 11932;
    // SAFETY: a porta 0x61 liga o canal 2 e desliga o alto-falante; o modo 0 conta uma vez e
    // sobe o bit 5 ao terminar.
    unsafe {
        let antes = entrar8(0x61) & 0xfc;
        sair8(0x61, antes);
        sair8(0x43, 0xb0);
        sair8(0x42, CONTAGEM as u8);
        sair8(0x42, (CONTAGEM >> 8) as u8);
        sair8(0x61, antes | 1);
        let ok = (0..50_000_000u32).any(|_| entrar8(0x61) & 0x20 != 0);
        sair8(0x61, antes);
        ok
    }
}

/// Liga o relógio periódico. As interrupções ainda precisam ser permitidas.
pub fn iniciar(endereco: u64) -> Result<(), &'static str> {
    desligar_antigos();
    // SAFETY: o registrador 0x1b existe em todo x86-64.
    let base = unsafe { ler_msr(0x1b) };
    if base & (1 << 10) != 0 {
        return Err("controlador local em modo x2APIC, ainda sem suporte");
    }
    // SAFETY: liga o controlador (bit 11) sem mudar o endereço.
    unsafe { gravar_msr(0x1b, base | 1 << 11) };
    let v = memoria::mapear_dispositivo(endereco, 4096)
        .map_err(|_| "não mapeou o controlador local")?;
    LOCAL.store(v, Relaxed);

    gravar(LINHA_0, MASCARADO);
    gravar(LINHA_1, MASCARADO);
    gravar(TEMPORIZADOR, MASCARADO);
    gravar(ESPURIO, 1 << 8 | u32::from(VETOR_ESPURIO));
    gravar(DIVISOR, 3); // divide por 16
    // Qualquer atraso nosso só aumenta a contagem, então a menor medida é a mais certa.
    let mut em_10_ms = u32::MAX;
    for _ in 0..8 {
        gravar(INICIAL, u32::MAX);
        if !esperar_10_ms() {
            return Err("o temporizador de referência não respondeu");
        }
        em_10_ms = em_10_ms.min(u32::MAX - ler(ATUAL));
    }
    if em_10_ms == 0 {
        return Err("o relógio local não anda");
    }
    gravar(TEMPORIZADOR, PERIODICO | u32::from(VETOR_RELOGIO));
    // A referência dura 10 ms, justamente um pulso.
    gravar(INICIAL, em_10_ms);
    Ok(())
}

/// Milissegundos que `n` pulsos levam e o maior intervalo entre dois deles, em microssegundos,
/// medidos por um relógio independente.
pub fn medir(c: Cronometro, n: u64) -> (u64, u64) {
    // SAFETY: a ACPI informou esta porta, e ler não tem efeito.
    let agora = || u64::from(unsafe { entrar32(c.porta) });
    let mascara = if c.de_32_bits { 0xffff_ffff } else { 0xff_ffff };
    let mudar = || {
        let p = pulsos();
        while pulsos() == p {
            esperar_interrupcao();
        }
    };
    mudar();
    let (mut anterior, mut total, mut maior) = (agora(), 0, 0);
    for _ in 0..n {
        mudar();
        // Somar trecho a trecho evita perder a volta do contador de 24 bits.
        let a = agora();
        let intervalo = a.wrapping_sub(anterior) & mascara;
        total += intervalo;
        maior = maior.max(intervalo);
        anterior = a;
    }
    (total * 1000 / CRONOMETRO_HZ, maior * 1_000_000 / CRONOMETRO_HZ)
}
