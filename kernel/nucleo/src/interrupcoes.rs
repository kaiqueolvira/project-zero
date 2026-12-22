//! Segmentos, tabela de interrupções e entrada comum (spec K01).

use crate::celula::Celula;
use crate::{cpu, diga, relogio};
use core::arch::{asm, global_asm};
use core::mem::size_of;

pub const CODIGO_KERNEL: u16 = 0x08;
pub const DADOS_KERNEL: u16 = 0x10;
const TAREFA: u16 = 0x28;

/// Interrupções de dispositivos começam aqui; abaixo ficam as exceções.
pub const VETOR_RELOGIO: u8 = 0x40;
pub const VETOR_ESPURIO: u8 = 0xff;

/// Registradores na ordem em que a entrada comum os empilha.
#[repr(C)]
pub struct Quadro {
    pub r15: u64,
    pub r14: u64,
    pub r13: u64,
    pub r12: u64,
    pub r11: u64,
    pub r10: u64,
    pub r9: u64,
    pub r8: u64,
    pub rbp: u64,
    pub rdi: u64,
    pub rsi: u64,
    pub rdx: u64,
    pub rcx: u64,
    pub rbx: u64,
    pub rax: u64,
    pub vetor: u64,
    pub erro: u64,
    pub rip: u64,
    pub cs: u64,
    pub indicadores: u64,
    pub rsp: u64,
    pub ss: u64,
}

// Cada entrada ocupa 16 bytes. Onde o processador não empilha código de erro, vai um zero.
global_asm!(
    ".section .text",
    ".balign 16",
    ".globl entradas_interrupcao",
    "entradas_interrupcao:",
    ".set vetor, 0",
    ".rept 256",
    ".balign 16",
    ".if !(vetor == 8 || (vetor >= 10 && vetor <= 14) || vetor == 17 || vetor == 21 || vetor == 29 || vetor == 30)",
    "push 0",
    ".endif",
    "push vetor",
    "jmp entrada_comum",
    ".set vetor, vetor + 1",
    ".endr",
    "entrada_comum:",
    "push rax", "push rbx", "push rcx", "push rdx", "push rsi", "push rdi", "push rbp",
    "push r8", "push r9", "push r10", "push r11", "push r12", "push r13", "push r14", "push r15",
    "cld",
    "mov rdi, rsp",
    // Aqui a pilha está alinhada a 16: o processador a alinha e empilhamos 22 valores.
    "call {tratar}",
    "pop r15", "pop r14", "pop r13", "pop r12", "pop r11", "pop r10", "pop r9", "pop r8",
    "pop rbp", "pop rdi", "pop rsi", "pop rdx", "pop rcx", "pop rbx", "pop rax",
    "add rsp, 16",
    "iretq",
    tratar = sym tratar,
);

extern "C" {
    static entradas_interrupcao: u8;
}

#[repr(C, packed)]
struct Tarefa {
    _r0: u32,
    pilhas: [u64; 3],
    _r1: u64,
    /// Pilhas separadas para falhas em que a pilha atual pode estar ruim.
    emergencia: [u64; 7],
    _r2: u64,
    _r3: u16,
    mapa_portas: u16,
}

#[repr(C, align(16))]
struct Pilha([u8; 16384]);

struct Tabelas {
    segmentos: [u64; 7],
    tarefa: Tarefa,
    portas: [[u64; 2]; 256],
    dupla: Pilha,
    nmi: Pilha,
}

static TABELAS: Celula<Tabelas> = Celula::nova(Tabelas {
    // Nulo, código e dados do kernel, dados e código de usuário, tarefa (2 posições).
    segmentos: [
        0,
        0x00af_9b00_0000_ffff,
        0x00cf_9300_0000_ffff,
        0x00cf_f300_0000_ffff,
        0x00af_fb00_0000_ffff,
        0,
        0,
    ],
    tarefa: Tarefa {
        _r0: 0,
        pilhas: [0; 3],
        _r1: 0,
        emergencia: [0; 7],
        _r2: 0,
        _r3: 0,
        mapa_portas: size_of::<Tarefa>() as u16,
    },
    portas: [[0; 2]; 256],
    dupla: Pilha([0; 16384]),
    nmi: Pilha([0; 16384]),
});

#[repr(C, packed)]
struct Registro {
    limite: u16,
    base: u64,
}

pub fn iniciar() {
    TABELAS.com(|t| {
        t.tarefa.emergencia[0] = &raw const t.dupla as u64 + size_of::<Pilha>() as u64;
        t.tarefa.emergencia[1] = &raw const t.nmi as u64 + size_of::<Pilha>() as u64;

        let base = &raw const t.tarefa as u64;
        let limite = size_of::<Tarefa>() as u64 - 1;
        // Descritor de tarefa de 64 bits livre (tipo 9), com a base espalhada.
        t.segmentos[5] = limite & 0xffff
            | (base & 0xff_ffff) << 16
            | 0x89 << 40
            | (base >> 24 & 0xff) << 56;
        t.segmentos[6] = base >> 32;

        let inicio = &raw const entradas_interrupcao as u64;
        for (v, p) in t.portas.iter_mut().enumerate() {
            let e = inicio + v as u64 * 16;
            // Falha dupla e NMI usam pilha própria.
            let pilha = match v {
                8 => 1,
                2 => 2,
                _ => 0,
            };
            p[0] = e & 0xffff
                | u64::from(CODIGO_KERNEL) << 16
                | pilha << 32
                | 0x8e << 40
                | (e >> 16 & 0xffff) << 48;
            p[1] = e >> 32;
        }

        let segmentos = Registro {
            limite: size_of::<[u64; 7]>() as u16 - 1,
            base: t.segmentos.as_ptr() as u64,
        };
        let portas = Registro {
            limite: size_of::<[[u64; 2]; 256]>() as u16 - 1,
            base: t.portas.as_ptr() as u64,
        };
        // SAFETY: as tabelas são estáticas e completas. Recarrega o segmento de código com um
        // retorno distante para a linha seguinte e depois os de dados e a tarefa.
        unsafe {
            asm!(
                "lgdt [{seg}]",
                "push {cod}",
                "lea {tmp}, [rip + 2f]",
                "push {tmp}",
                "retfq",
                "2:",
                "mov ds, {dados:x}",
                "mov es, {dados:x}",
                "mov ss, {dados:x}",
                "mov fs, {zero:x}",
                "mov gs, {zero:x}",
                "ltr {tarefa:x}",
                "lidt [{int}]",
                seg = in(reg) &segmentos,
                int = in(reg) &portas,
                cod = in(reg) u64::from(CODIGO_KERNEL),
                dados = in(reg) u32::from(DADOS_KERNEL),
                zero = in(reg) 0u32,
                tarefa = in(reg) u32::from(TAREFA),
                tmp = out(reg) _,
            );
        }
    });
}

const EXCECOES: [&str; 22] = [
    "divisão", "depuração", "NMI", "ponto de parada", "estouro", "limite", "instrução inválida",
    "sem coprocessador", "falha dupla", "9", "tarefa inválida", "segmento ausente", "pilha",
    "proteção geral", "falha de página", "15", "ponto flutuante", "alinhamento",
    "erro de máquina", "vetorial", "virtualização", "controle de fluxo",
];

extern "C" fn tratar(q: &mut Quadro) {
    match q.vetor as u8 {
        v @ 0..=31 => {
            let nome = EXCECOES.get(usize::from(v)).unwrap_or(&"reservada");
            diga!("FALHA no kernel: {nome} (vetor {v}, erro {:#x})", q.erro);
            diga!("  instrução {:#x}, pilha {:#x}", q.rip, q.rsp);
            if v == 14 {
                diga!("  endereço {:#x}", cpu::endereco_da_falha());
            }
            crate::encerrar(false)
        }
        VETOR_RELOGIO => relogio::pulso(),
        // O espúrio não recebe confirmação; os demais não têm quem os use ainda.
        VETOR_ESPURIO => {}
        _ => relogio::confirmar(),
    }
}
