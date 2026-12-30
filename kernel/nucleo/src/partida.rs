//! Liga os outros processadores (spec K01).
//!
//! Cada um acorda em modo de 16 bits, em uma página abaixo de 1 MiB, e passa direto ao de 64.

use crate::interrupcoes::{self, DADOS_KERNEL};
use crate::memoria::{self, espelho};
use crate::{cpu, diga, processos, relogio};
use basculante_comum::acpi::Controladores;
use basculante_comum::entrega::{Entrega, MAXIMO_REGIOES, REGIAO_LIVRE};
use basculante_comum::paginas::{desmapear, mapear, GRAVAVEL};
use basculante_comum::PAGINA;
use core::arch::global_asm;
use core::sync::atomic::{AtomicU64, Ordering::*};

// O fim da página guarda os dados que o código lê, em posições fixas a partir de 0xf00.
global_asm!(
    ".section .text",
    ".code16",
    ".globl partida_inicio",
    "partida_inicio:",
    "cli",
    "cld",
    "mov ax, cs",
    "mov ds, ax",
    "movzx ebx, ax",
    "shl ebx, 4",
    "lgdt [0xf40]",
    // Páginas de 8 bytes e SSE.
    "mov eax, cr4",
    "or eax, 0x620",
    "mov cr4, eax",
    "mov eax, [0xf08]",
    "mov cr3, eax",
    // Modo longo e páginas não executáveis.
    "mov ecx, 0xc0000080",
    "rdmsr",
    "or eax, 0x900",
    "wrmsr",
    // Modo protegido, páginas, respeito a páginas só de leitura e cache ligado.
    "mov eax, 0x80010033",
    "mov cr0, eax",
    // Salto distante de 32 bits pelo endereço guardado em 0xf30.
    ".byte 0x66, 0xff, 0x2e, 0x30, 0x0f",
    ".code64",
    ".globl partida_64",
    "partida_64:",
    "mov ax, {dados}",
    "mov ds, ax",
    "mov es, ax",
    "mov ss, ax",
    "mov rsp, [rbx + 0xf10]",
    "mov rdi, [rbx + 0xf20]",
    "mov rax, [rbx + 0xf18]",
    "xor ebp, ebp",
    "call rax",
    "ud2",
    ".globl partida_fim",
    "partida_fim:",
    dados = const DADOS_KERNEL,
);

extern "C" {
    static partida_inicio: u8;
    static partida_64: u8;
    static partida_fim: u8;
}

/// Número que estamos ligando. Quem chega o troca por zero; se o limite vencer antes, nós o
/// trocamos, e o atrasado percebe e para.
static ESPERADO: AtomicU64 = AtomicU64::new(0);
static RAIZ: AtomicU64 = AtomicU64::new(0);

/// Primeira vez em Rust de um processador novo, ainda sem poder usar nada que peça a trava.
extern "C" fn chegada(n: u64) -> ! {
    // SAFETY: o número é só deste processador, e a tabela do kernel mapeia tudo, inclusive esta
    // pilha.
    unsafe {
        interrupcoes::carregar(n as usize);
        cpu::trocar_tabela(RAIZ.load(Relaxed));
    }
    cpu::proteger_do_usuario();
    if ESPERADO.compare_exchange(n, 0, AcqRel, Relaxed).is_err() {
        cpu::parar();
    }
    relogio::iniciar_local();
    processos::ocioso()
}

/// Liga todos os que a ACPI listou e devolve quantos estão no ar.
pub fn ligar_outros(e: &Entrega, c: &Controladores) -> usize {
    let regioes = &e.regioes[..(e.total_regioes as usize).min(MAXIMO_REGIOES)];
    // A página zero fica de fora: é onde ficam restos do BIOS.
    let pagina = regioes.iter().filter(|r| r.tipo == REGIAO_LIVRE).find_map(|r| {
        let i = r.inicio.max(PAGINA).next_multiple_of(PAGINA);
        (i + PAGINA <= (r.inicio + r.paginas * PAGINA).min(0xa_0000)).then_some(i)
    });
    let eu = relogio::identidade();
    let total = (c.processadores as usize).min(c.locais.len());
    let outros = c.locais[..total].iter().filter(|l| **l != eu);
    let Some(pagina) = pagina else {
        diga!("processadores: sem memória baixa para ligar os outros");
        return 1;
    };
    interrupcoes::permitir_varios();
    let kernel = memoria::com(|g| g.raiz);
    RAIZ.store(kernel, Relaxed);
    let tabela = memoria::com(|g| {
        let t = g.novo_espaco()?;
        // O modo de 16 bits só carrega endereços de 32.
        mapear(g, t, pagina, pagina, GRAVAVEL).ok()?;
        (t < 1 << 32).then_some(t)
    });
    let Some(tabela) = tabela else { return 1 };
    let mut ligados = 1;
    for &local in outros {
        if local > 254 && !relogio::em_x2() {
            diga!("processadores: o de número {local} precisa do modo x2APIC");
            continue;
        }
        if !preparar(ligados, pagina, tabela) {
            diga!("processadores: faltou memória");
            break;
        }
        ESPERADO.store(ligados as u64, Release);
        relogio::acordar(ligados, local, (pagina / PAGINA) as u8);
        let chegou = relogio::aguardar(500, || ESPERADO.load(Acquire) == 0);
        if !chegou && ESPERADO.compare_exchange(ligados as u64, 0, AcqRel, Acquire).is_ok() {
            diga!("processadores: o de número {local} não respondeu");
            // Ele ainda pode acordar atrasado e ler a página, então nada mais muda nela.
            return ligados;
        }
        ligados += 1;
    }
    memoria::com(|g| {
        _ = desmapear(g, tabela, pagina);
        g.liberar_tabelas(tabela);
    });
    ligados
}

/// Copia o código para a página baixa e preenche o que ele lê.
fn preparar(n: usize, pagina: u64, tabela: u64) -> bool {
    if !interrupcoes::preparar_emergencia(n) {
        return false;
    }
    let Some(pilha) = processos::com(|x| x.preparar_processador()) else { return false };
    let (inicio, fim) = (&raw const partida_inicio, &raw const partida_fim);
    let tamanho = fim as usize - inicio as usize;
    assert!(tamanho < 0xf00);
    let em_64 = pagina + (&raw const partida_64 as u64 - inicio as u64);
    let p = espelho(pagina);
    let por = |pos: usize, v: u64| {
        // SAFETY: página livre, no espelho, que só a partida usa; `pos` está dentro dela.
        unsafe { p.add(pos).cast::<u64>().write_volatile(v) }
    };
    // SAFETY: como acima; o código cabe antes dos dados.
    unsafe { core::ptr::copy_nonoverlapping(inicio, p, tamanho) };
    por(0xf08, tabela);
    por(0xf10, pilha);
    por(0xf18, chegada as *const () as u64);
    por(0xf20, n as u64);
    // Endereço de 32 bits e seletor.
    por(0xf30, em_64 | 8 << 32);
    // Tabela de segmentos própria: limite e base, e em seguida nulo, código e dados.
    por(0xf40, 23 | (pagina + 0xf48) << 16);
    por(0xf48, 0);
    por(0xf50, 0x00af_9b00_0000_ffff);
    por(0xf58, 0x00cf_9300_0000_ffff);
    true
}
