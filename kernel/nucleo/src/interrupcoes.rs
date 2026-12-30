//! Segmentos, tabela de interrupções e entrada comum (spec K01).

use crate::celula::Celula;
use crate::{arquivos, chamadas, cpu, despejo, diga, energia, entrada, excecoes, memoria, processos, rede, relogio, trava, disco, usb, virtio};
use basculante_comum::estado::MAXIMO_CPUS;
use core::arch::{asm, global_asm};
use core::mem::size_of;
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

pub const CODIGO_KERNEL: u16 = 0x08;
pub const DADOS_KERNEL: u16 = 0x10;
pub const DADOS_USUARIO: u16 = 0x18 | 3;
pub const CODIGO_USUARIO: u16 = 0x20 | 3;
const TAREFA: u16 = 0x28;

/// Interrupções de dispositivos começam aqui; abaixo ficam as exceções.
pub const VETOR_RELOGIO: u8 = 0x40;
pub const VETOR_TECLADO: u8 = 0x41;
pub const VETOR_MOUSE: u8 = 0x42;
pub const VETOR_DISCO: u8 = 0x43;
pub const VETOR_TOQUE: u8 = 0x45;
pub const VETOR_USB: u8 = 0x46;
pub const VETOR_ENERGIA: u8 = 0x47;
pub const VETOR_REDE: u8 = 0x48;
/// Outro processador pede para trocar de thread ou esquecer traduções.
pub const VETOR_AVISO: u8 = 0x44;
/// O programa pede para ser encerrado na hora.
pub const VETOR_PARADA: u8 = 0x29;
/// Por aqui os programas chamam o kernel.
const VETOR_CHAMADA: u8 = 0x80;
pub const VETOR_ESPURIO: u8 = 0xff;

/// Registradores na ordem em que a entrada comum os empilha.
#[repr(C)]
#[derive(Clone, Copy)]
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
    "saida_comum:",
    "pop r15", "pop r14", "pop r13", "pop r12", "pop r11", "pop r10", "pop r9", "pop r8",
    "pop rbp", "pop rdi", "pop rsi", "pop rdx", "pop rcx", "pop rbx", "pop rax",
    "add rsp, 16",
    "iretq",
    // Primeira vez de uma thread: a pilha já tem o quadro com que ela começa.
    ".globl partida_thread",
    "partida_thread:",
    "call {comecar}",
    "jmp saida_comum",
    tratar = sym tratar,
    comecar = sym processos::comecar,
);

extern "C" {
    static entradas_interrupcao: u8;
}

impl Quadro {
    /// Estado inicial de uma thread de programa.
    pub fn de_usuario(entrada: u64, argumento: u64, pilha: u64) -> Self {
        // SAFETY: só há números, e zero vale para todos.
        let mut q: Quadro = unsafe { core::mem::zeroed() };
        q.rip = entrada;
        q.rdi = argumento;
        // Como se alguém tivesse chamado a função: alinhada a 16, menos o endereço de volta.
        q.rsp = (pilha & !15) - 8;
        q.cs = CODIGO_USUARIO.into();
        q.ss = DADOS_USUARIO.into();
        q.indicadores = 0x202; // interrupções ligadas
        q
    }

    pub fn de_programa(&self) -> bool {
        self.cs & 3 == 3
    }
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

const PRIMEIRA_TAREFA: usize = 5;
const PAGINAS_EMERGENCIA: u64 = 4;

struct Tabelas {
    /// Nulo, código e dados do kernel, dados e código de usuário, e uma tarefa (2 posições) por
    /// processador.
    segmentos: [u64; PRIMEIRA_TAREFA + 2 * MAXIMO_CPUS],
    tarefas: [Tarefa; MAXIMO_CPUS],
    portas: [[u64; 2]; 256],
}

const TAREFA_VAZIA: Tarefa = Tarefa {
    _r0: 0,
    pilhas: [0; 3],
    _r1: 0,
    emergencia: [0; 7],
    _r2: 0,
    _r3: 0,
    mapa_portas: size_of::<Tarefa>() as u16,
};

static TABELAS: Celula<Tabelas> = Celula::nova(Tabelas {
    segmentos: {
        let mut s = [0; PRIMEIRA_TAREFA + 2 * MAXIMO_CPUS];
        s[1] = 0x00af_9b00_0000_ffff;
        s[2] = 0x00cf_9300_0000_ffff;
        s[3] = 0x00cf_f300_0000_ffff;
        s[4] = 0x00af_fb00_0000_ffff;
        s
    },
    tarefas: [TAREFA_VAZIA; MAXIMO_CPUS],
    portas: [[0; 2]; 256],
});

/// Verdadeiro depois que todo processador ligado tem a sua tarefa carregada.
static VARIOS: AtomicBool = AtomicBool::new(false);

/// Número deste processador, contado a partir de zero.
pub fn indice() -> usize {
    if !VARIOS.load(Relaxed) {
        return 0;
    }
    let t: u64;
    // SAFETY: só lê qual é a tarefa carregada.
    unsafe { asm!("str {}", out(reg) t, options(nomem, nostack, preserves_flags)) };
    (t as usize - usize::from(TAREFA)) / 16
}

#[repr(C, packed)]
struct Registro {
    limite: u16,
    base: u64,
}

/// Monta as tabelas e as carrega no primeiro processador.
pub fn iniciar() {
    TABELAS.com(|t| {
        for n in 0..MAXIMO_CPUS {
            let base = &raw const t.tarefas[n] as u64;
            let limite = size_of::<Tarefa>() as u64 - 1;
            // Descritor de tarefa de 64 bits livre (tipo 9), com a base espalhada.
            t.segmentos[PRIMEIRA_TAREFA + 2 * n] = limite & 0xffff
                | (base & 0xff_ffff) << 16
                | 0x89 << 40
                | (base >> 24 & 0xff) << 56;
            t.segmentos[PRIMEIRA_TAREFA + 2 * n + 1] = base >> 32;
        }
        let inicio = &raw const entradas_interrupcao as u64;
        for (v, p) in t.portas.iter_mut().enumerate() {
            let e = inicio + v as u64 * 16;
            // Falha dupla e NMI usam pilha própria.
            let pilha = match v {
                8 => 1,
                2 => 2,
                _ => 0,
            };
            // Só estas podem ser pedidas por um programa.
            let livre = v == 3 || v == usize::from(VETOR_CHAMADA) || v == usize::from(VETOR_PARADA);
            p[0] = e & 0xffff
                | u64::from(CODIGO_KERNEL) << 16
                | pilha << 32
                | (if livre { 0xee } else { 0x8e }) << 40
                | (e >> 16 & 0xffff) << 48;
            p[1] = e >> 32;
        }
    });
    // SAFETY: tabelas estáticas e completas; este é o processador 0.
    unsafe { carregar(0) };
}

/// Pilhas para falhas em que a pilha atual pode estar ruim. Antes delas, uma falha dupla no
/// início do kernel apenas reinicia a máquina.
pub fn preparar_emergencia(n: usize) -> bool {
    let Some(e) = memoria::com(|g| g.seguidos(PAGINAS_EMERGENCIA * 2)) else { return false };
    let base = memoria::espelho(e) as u64;
    TABELAS.com(|t| {
        let meia = PAGINAS_EMERGENCIA * basculante_comum::PAGINA;
        t.tarefas[n].emergencia[0] = base + meia;
        t.tarefas[n].emergencia[1] = base + 2 * meia;
    });
    true
}

pub fn permitir_varios() {
    VARIOS.store(true, Relaxed);
}

/// # Safety
/// `iniciar` já montou as tabelas e nenhum outro processador usa o número `n`. Não pega a trava:
/// antes disto o processador nem sabe quem é.
pub unsafe fn carregar(n: usize) {
    let t = TABELAS.lugar();
    // SAFETY: as tabelas são estáticas; só pegamos os endereços delas.
    let (seg, int) = unsafe { (&raw const (*t).segmentos, &raw const (*t).portas) };
    let segmentos = Registro {
        limite: size_of::<[u64; PRIMEIRA_TAREFA + 2 * MAXIMO_CPUS]>() as u16 - 1,
        base: seg as u64,
    };
    let portas = Registro { limite: size_of::<[[u64; 2]; 256]>() as u16 - 1, base: int as u64 };
    // SAFETY: recarrega o segmento de código com um retorno distante para a linha seguinte e
    // depois os de dados e a tarefa, que só este processador usa.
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
            tarefa = in(reg) u32::from(TAREFA) + 16 * n as u32,
            tmp = out(reg) _,
        );
    }
}

/// Pilha que este processador usa ao sair de um programa para o kernel.
pub fn definir_pilha(topo: u64) {
    TABELAS.com(|t| t.tarefas[indice()].pilhas[0] = topo);
}

const EXCECOES: [&str; 22] = [
    "divisão", "depuração", "NMI", "ponto de parada", "estouro", "limite", "instrução inválida",
    "sem coprocessador", "falha dupla", "9", "tarefa inválida", "segmento ausente", "pilha",
    "proteção geral", "falha de página", "15", "ponto flutuante", "alinhamento",
    "erro de máquina", "vetorial", "virtualização", "controle de fluxo",
];

extern "C" fn tratar(q: &mut Quadro) {
    let vetor = q.vetor as u8;
    if vetor == VETOR_AVISO {
        processos::atender_limpeza();
    }
    // Durante o início, e só nele, interrupções chegam com a trava já na mão.
    let ja_tinha = trava::minha();
    if !ja_tinha {
        trava::pegar();
    }
    let de_programa = q.de_programa();
    // Outro processador pode ter encerrado ou suspendido esta thread antes de pegarmos a trava.
    if de_programa && (vetor < 32 || matches!(vetor, VETOR_CHAMADA | VETOR_PARADA)) {
        processos::seguir_se_pode();
    }
    match vetor {
        // NMI, falha dupla e erro de máquina não são culpa do programa.
        0..=31 | VETOR_PARADA if de_programa && !matches!(vetor, 2 | 8 | 18) => excecoes::tratar(q),
        v @ 0..=31 => {
            let nome = EXCECOES.get(usize::from(v)).unwrap_or(&"reservada");
            diga!("FALHA no kernel: {nome} (vetor {v}, erro {:#x})", q.erro);
            diga!("  processador {}, instrução {:#x}, pilha {:#x}", indice(), q.rip, q.rsp);
            let acesso = (v == 14).then(|| {
                let tipo = if q.erro & 16 != 0 { 8 } else { q.erro >> 1 & 1 };
                (tipo, cpu::endereco_da_falha())
            });
            if let Some((_, e)) = acesso {
                diga!("  endereço {e:#x}");
            }
            // Os códigos que o Windows dá às mesmas falhas em um programa.
            let codigo = match v {
                0 => 0xc000_0094,
                6 => 0xc000_001d,
                8 => 0xc000_00fd,
                _ => 0xc000_0005,
            };
            despejo::falhar(Some(codigo), q, acesso)
        }
        VETOR_RELOGIO => {
            // O pulso inteiro é de quem ele interrompeu.
            let gasto = if de_programa { relogio::programado() } else { 0 };
            processos::avancar(relogio::pulso(), gasto);
        }
        VETOR_TECLADO | VETOR_MOUSE => {
            entrada::atender();
            relogio::confirmar();
        }
        VETOR_TOQUE => {
            virtio::atender_toque();
            relogio::confirmar();
        }
        VETOR_DISCO => {
            disco::interrupcao();
            arquivos::disco_respondeu();
            relogio::confirmar();
        }
        VETOR_ENERGIA => {
            energia::atender();
            relogio::confirmar();
        }
        VETOR_USB => {
            usb::atender();
            // Pode ser a resposta de um disco.
            arquivos::disco_respondeu();
            relogio::confirmar();
        }
        VETOR_REDE => {
            rede::atender();
            relogio::confirmar();
        }
        VETOR_CHAMADA => chamadas::tratar(q),
        // O espúrio não recebe confirmação; os demais só acordam o processador.
        VETOR_ESPURIO => {}
        _ => relogio::confirmar(),
    }
    // O kernel não é interrompido no meio: só troca de thread ao voltar para um programa.
    if de_programa {
        processos::trocar_se_convem();
    }
    if !ja_tinha {
        processos::avisar_e_soltar();
    }
}
