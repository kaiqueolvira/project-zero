//! Prova das máquinas virtuais (K13): uma máquina mínima parte do modo de 16 bits, chega ao de 64,
//! escreve, recebe interrupções e não alcança nada que não seja dela.
#![no_std]
#![no_main]

use basculante_usuario::*;
use core::arch::global_asm;
use core::sync::atomic::{AtomicU64, Ordering::SeqCst};

/// Onde o código fica na máquina. O fim da página tem o que ele lê, como na partida do kernel.
const CODIGO: usize = 0x1000;
const PAGINAS: usize = 0x4000;
const INTERRUPCOES: usize = 0x7000;
/// Contas que a máquina deixa para conferir.
const CONTAS: usize = 0x9000;
const MEMORIA: usize = 0x1_0000;
const SO_LEITURA: u64 = 0x1_0000;
const LONGE: u64 = 0x20_0000;
const PORTA_TEXTO: u64 = 0xe9;
const PORTA_PASSO: u64 = 0x10;

global_asm!(
    ".section .text",
    ".code16",
    "maq_inicio:",
    "cli",
    "mov ax, cs",
    "mov ds, ax",
    "lgdt [0xf40]",
    "mov eax, cr4",
    "or eax, 0x620",
    "mov cr4, eax",
    "mov eax, [0xf08]",
    "mov cr3, eax",
    "mov ecx, 0xc0000080",
    "rdmsr",
    "or eax, 0x900",
    "wrmsr",
    "mov eax, 0x80010033",
    "mov cr0, eax",
    ".byte 0x66, 0xff, 0x2e, 0x30, 0x0f",
    ".code64",
    "maq_64:",
    "mov ax, 0x10",
    "mov ds, ax", "mov es, ax", "mov ss, ax",
    "mov esp, 0x8ff0",
    "lidt [0x1f70]",
    "lea rsi, [rip + maq_texto]",
    "2:",
    "lodsb",
    "test al, al",
    "jz 3f",
    "out 0xe9, al",
    "jmp 2b",
    "3:",
    // Quem é o processador, segundo quem o imita.
    "mov eax, 0x40000000",
    "cpuid",
    "mov [0x9000], ebx", "mov [0x9004], ecx", "mov [0x9008], edx",
    "mov eax, 1",
    "cpuid",
    "mov [0x900c], ecx",
    "mov al, 1", "out 0x10, al",
    // Três interrupções, dormindo entre elas.
    "4:",
    "sti",
    "hlt",
    "cmp dword ptr [0x9020], 3",
    "jb 4b",
    "cli",
    "mov al, 2", "out 0x10, al",
    // O que ela não pode fazer vira falha dela.
    "xor eax, eax",
    "lea rbx, [rip + 5f]", "vmrun rax", "5:",
    "lea rbx, [rip + 5f]", "clgi", "5:",
    "lea rbx, [rip + 5f]", "rdtscp", "5:",
    "lea rbx, [rip + 5f]",
    "mov ecx, 0xc0000080", "rdmsr", "or eax, 0x1000", "wrmsr", "5:",
    "mov al, 3", "out 0x10, al",
    // Memória que ainda não existe, e que deixa de existir.
    "mov edi, 0x200000",
    "mov rax, [rdi]",
    "mov [0x9038], rax",
    "mov al, 4", "out 0x10, al",
    "mov rax, [rdi]",
    "mov al, 5", "out 0x10, al",
    // Só leitura.
    "mov edi, 0x10000",
    "mov rax, [rdi]",
    "mov [0x9048], rax",
    "mov [rdi], rax",
    // Os registradores de SSE são dela.
    "mov rax, 0x1122334455667788",
    "movq xmm5, rax",
    "mov al, 6", "out 0x10, al",
    "movq rax, xmm5",
    "mov [0x9050], rax",
    "mov al, 7", "out 0x10, al",
    "maq_laco:",
    "lock inc qword ptr [0x9040]",
    "jmp maq_laco",
    "maq_interrupcao:",
    "inc dword ptr [0x9020]",
    "iretq",
    "maq_protecao:",
    "add rsp, 8",
    "inc dword ptr [0x9030]",
    "jmp 6f",
    "maq_invalida:",
    "inc dword ptr [0x9028]",
    "6:",
    "mov [rsp], rbx",
    "iretq",
    "maq_texto:",
    ".asciz \"ola de dentro da maquina\"",
    "maq_fim:",
);

extern "C" {
    static maq_inicio: u8;
    static maq_64: u8;
    static maq_interrupcao: u8;
    static maq_protecao: u8;
    static maq_invalida: u8;
    static maq_fim: u8;
}

#[derive(Default, Debug, Clone, Copy)]
#[repr(C)]
struct Saida {
    motivo: u64,
    acesso: u64,
    onde: u64,
    tamanho: u64,
    valor: u64,
    rip: u64,
    seguinte: u64,
}
const MEMORIA_FALTA: u64 = 1;
const PORTA: u64 = 2;
const PERDIDA: u64 = 4;
const INVALIDA: u64 = 5;
const DORMIU: u64 = 8;
const CANCELADA: u64 = 0x2001;

type Registradores = [u64; 56];
const RIP_M: usize = 16;
const CR0: usize = 18;
const SEGMENTOS: usize = 23;

fn criar_maquina() -> i64 {
    chamar(140, 0, 0, 0, 0)
}
fn dar_memoria(h: i64, onde: u64, tamanho: u64, de: u64, acesso: u64) -> i64 {
    chamar5(141, [h as u64, onde, tamanho, de, acesso])
}
fn criar_virtual(h: i64, i: u64) -> i64 {
    chamar(142, h as u64, i, 0, 0)
}
fn rodar(h: i64, i: u64) -> Result<Saida, i64> {
    let mut s = Saida::default();
    let r = chamar(143, h as u64, i, &raw mut s as u64, 0);
    // SAFETY: variável nossa, que o kernel acabou de preencher.
    let s = unsafe { (&raw const s).read_volatile() };
    if r < 0 { Err(r) } else { Ok(s) }
}
fn registradores(h: i64, i: u64) -> Registradores {
    let mut r = [0; 56];
    assert_eq!(chamar(144, h as u64, i, r.as_mut_ptr() as u64, 0), 0);
    core::hint::black_box(r)
}
fn mudar(h: i64, i: u64, r: &Registradores) -> i64 {
    chamar(144, h as u64, i, r.as_ptr() as u64, 1)
}
fn seguir_em(h: i64, i: u64, rip: u64) {
    let mut r = registradores(h, i);
    r[RIP_M] = rip;
    assert_eq!(mudar(h, i, &r), 0);
}
fn interromper(h: i64, i: u64, vetor: u64) -> i64 {
    chamar(145, h as u64, i, vetor, 0)
}
fn cancelar(h: i64, i: u64) -> i64 {
    chamar(146, h as u64, i, 0, 0)
}

struct Memoria(u64);

impl Memoria {
    fn por(&self, onde: usize, v: u64) {
        assert!(onde + 8 <= MEMORIA);
        // SAFETY: dentro da memória que alocamos, que a máquina também usa.
        unsafe { ((self.0 as usize + onde) as *mut u64).write_volatile(v) }
    }
    fn ver(&self, onde: usize) -> u64 {
        assert!(onde + 8 <= MEMORIA);
        // SAFETY: como em `por`.
        unsafe { ((self.0 as usize + onde) as *const u64).read_volatile() }
    }
}

fn lugar(de: *const u8) -> u64 {
    de as u64 - (&raw const maq_inicio) as u64
}

/// Uma máquina pronta para partir, com um processador.
fn montar() -> (i64, Memoria) {
    let m = Memoria(alocar(MEMORIA as u64) as u64);
    let tamanho = lugar(&raw const maq_fim) as usize;
    assert!(tamanho < 0xf00);
    // SAFETY: o código é nosso, só lido, e cabe na página.
    unsafe { core::ptr::copy_nonoverlapping(&raw const maq_inicio, (m.0 as usize + CODIGO) as *mut u8, tamanho) };
    m.por(CODIGO + 0xf08, PAGINAS as u64);
    m.por(CODIGO + 0xf30, (CODIGO as u64 + lugar(&raw const maq_64)) | 8 << 32);
    m.por(CODIGO + 0xf40, 23 | (CODIGO as u64 + 0xf48) << 16);
    m.por(CODIGO + 0xf50, 0x00af_9b00_0000_ffff);
    m.por(CODIGO + 0xf58, 0x00cf_9300_0000_ffff);
    // Os primeiros 8 MiB da máquina, em páginas grandes.
    m.por(PAGINAS, PAGINAS as u64 + 0x1003);
    m.por(PAGINAS + 0x1000, PAGINAS as u64 + 0x2003);
    for i in 0..4 {
        m.por(PAGINAS + 0x2000 + i * 8, (i as u64) << 21 | 0x83);
    }
    m.por(CODIGO + 0xf70, 0x20f | (INTERRUPCOES as u64) << 16);
    for (vetor, onde) in [(6, &raw const maq_invalida), (13, &raw const maq_protecao), (0x20, &raw const maq_interrupcao)] {
        let e = CODIGO as u64 + lugar(onde);
        m.por(INTERRUPCOES + vetor * 16, e & 0xffff | 8 << 16 | 0x8e << 40 | (e >> 16) << 48);
    }
    let h = criar_maquina();
    assert!(h > 0, "criar: {h}");
    assert_eq!(dar_memoria(h, 0, MEMORIA as u64, m.0, 7), 0);
    assert_eq!(criar_virtual(h, 0), 0);
    let mut r = registradores(h, 0);
    // CS na página do código, com o seletor que o modo de 16 bits usaria.
    r[SEGMENTOS + 2] = r[SEGMENTOS + 2] & !0xffff | (CODIGO as u64 >> 4);
    r[SEGMENTOS + 3] = CODIGO as u64;
    r[RIP_M] = 0;
    assert_eq!(mudar(h, 0, &r), 0);
    (h, m)
}

/// Roda até a máquina dizer que terminou um passo.
fn ate_passo(h: i64, passo: u64) {
    let s = rodar(h, 0).expect("rodar");
    assert_eq!((s.motivo, s.onde, s.acesso, s.tamanho), (PORTA, PORTA_PASSO, 1, 1), "passo {passo}: {s:x?}");
    assert_eq!(s.valor & 0xff, passo);
    seguir_em(h, 0, s.seguinte);
}

fn faltou(h: i64, onde: u64, acesso: u64) -> Saida {
    let s = rodar(h, 0).expect("rodar");
    assert_eq!((s.motivo, s.onde, s.acesso), (MEMORIA_FALTA, onde, acesso), "{s:x?}");
    s
}

static MAQUINA: AtomicU64 = AtomicU64::new(0);

extern "C" fn cancelar_depois(i: u64) -> ! {
    dormir(200);
    assert_eq!(cancelar(MAQUINA.load(SeqCst) as i64, i), 0);
    sair_da_thread(0)
}

extern "C" fn rodar_o_segundo(_: u64) -> ! {
    let s = rodar(MAQUINA.load(SeqCst) as i64, 1).expect("rodar o segundo");
    assert_eq!(s.motivo, CANCELADA, "{s:x?}");
    sair_da_thread(7)
}

fn partir_e_conferir() -> (i64, Memoria) {
    let (h, m) = montar();
    let mut texto = [0u8; 64];
    let mut n = 0;
    loop {
        let s = rodar(h, 0).expect("rodar");
        assert_eq!(s.motivo, PORTA, "{s:x?}");
        if s.onde == PORTA_PASSO {
            assert_eq!(s.valor & 0xff, 1);
            seguir_em(h, 0, s.seguinte);
            break;
        }
        assert_eq!((s.onde, s.acesso, s.tamanho), (PORTA_TEXTO, 1, 1));
        texto[n] = s.valor as u8;
        n += 1;
        seguir_em(h, 0, s.seguinte);
    }
    diga!("[virtual] a máquina escreveu: {}", core::str::from_utf8(&texto[..n]).expect("texto"));
    let r = registradores(h, 0);
    assert_eq!(r[22] & 0x500, 0x500, "modo longo");
    assert_eq!(m.ver(CONTAS), u64::from_le_bytes(*b"Basculan"));
    assert_eq!(m.ver(CONTAS + 8) as u32, u32::from_le_bytes(*b"teVM"));
    assert_ne!(m.ver(CONTAS + 8) >> 63, 0, "ela sabe que é uma máquina virtual");
    // Dorme três vezes, e uma interrupção a acorda de cada vez.
    for i in 0..3 {
        let s = rodar(h, 0).expect("rodar");
        assert_eq!(s.motivo, DORMIU, "{i}: {s:x?}");
        assert_eq!(interromper(h, 0, 0x20), 0);
        assert_eq!(interromper(h, 0, 0x20), -16, "só cabe uma à espera");
    }
    ate_passo(h, 2);
    assert_eq!(m.ver(CONTAS + 0x20), 3, "interrupções");
    ate_passo(h, 3);
    assert_eq!((m.ver(CONTAS + 0x28), m.ver(CONTAS + 0x30)), (3, 1), "instruções proibidas e proteção");
    // Memória dada com a máquina já em uso, e tirada depois.
    faltou(h, LONGE, 0);
    let outra = alocar(4096) as u64;
    // SAFETY: página recém-alocada.
    unsafe { (outra as *mut u64).write_volatile(0xfeed_beef) };
    assert_eq!(dar_memoria(h, LONGE, 4096, outra, 1), 0);
    assert_eq!(dar_memoria(h, LONGE, 4096, outra, 1), -16, "o lugar já está ocupado");
    ate_passo(h, 4);
    assert_eq!(m.ver(CONTAS + 0x38), 0xfeed_beef);
    // O programa devolve a página; a máquina não pode continuar vendo o quadro antigo.
    assert_eq!(liberar(outra, 0, 0x8000), 0);
    let s = faltou(h, LONGE, 0);
    assert_eq!(dar_memoria(h, LONGE, 4096, 0, 0), 0);
    faltou(h, LONGE, 0);
    seguir_em(h, 0, s.rip + 3);
    ate_passo(h, 5);
    let fixa = alocar(4096) as u64;
    // SAFETY: página recém-alocada.
    unsafe { (fixa as *mut u64).write_volatile(77) };
    assert_eq!(dar_memoria(h, SO_LEITURA, 4096, fixa, 1), 0);
    let s = faltou(h, SO_LEITURA, 1);
    assert_eq!(m.ver(CONTAS + 0x48), 77);
    seguir_em(h, 0, s.rip + 3);
    ate_passo(h, 6);
    // SAFETY: só troca o conteúdo de um registrador que o compilador sabe que muda.
    unsafe { core::arch::asm!("movq xmm5, {}", in(reg) 0x99u64, out("xmm5") _) };
    ate_passo(h, 7);
    assert_eq!(m.ver(CONTAS + 0x50), 0x1122_3344_5566_7788, "SSE da máquina");
    diga!("[virtual] interrupções, falhas e memória certas; nada fora dela ao alcance");
    (h, m)
}

/// Dois processadores virtuais no mesmo laço, enquanto a memória muda e até alguém os parar.
fn laco_sem_fim(h: i64, m: &Memoria) {
    MAQUINA.store(h as u64, SeqCst);
    assert_eq!(criar_virtual(h, 1), 0);
    assert_eq!(mudar(h, 1, &registradores(h, 0)), 0);
    let antes = agora();
    let segundo = criar_thread(rodar_o_segundo, 0);
    let outra = alocar(4096) as u64;
    let quem = criar_thread(cancelar_depois, 0);
    let s = rodar(h, 0).expect("rodar");
    assert_eq!(s.motivo, CANCELADA, "{s:x?}");
    let (levou, voltas) = (agora() - antes, m.ver(CONTAS + 0x40));
    assert!((150..5000).contains(&levou) && voltas > 1000, "{levou} ms, {voltas} voltas");
    // O segundo continua. Mudar a memória o interrompe, e ele segue certo.
    for i in 0..50 {
        let v = m.ver(CONTAS + 0x40);
        assert_eq!(dar_memoria(h, LONGE, 4096, outra, 3), 0, "{i}");
        assert_eq!(dar_memoria(h, LONGE, 4096, 0, 0), 0, "{i}");
        while m.ver(CONTAS + 0x40) == v {
            core::hint::spin_loop();
        }
    }
    assert_eq!(rodar(h, 1).unwrap_err(), -16, "já está rodando");
    assert_eq!(cancelar(h, 1), 0);
    assert_eq!(esperar_um(segundo, 10_000), 0);
    assert_eq!(codigo(segundo), 7);
    assert_eq!(esperar_um(quem, 10_000), 0);
    diga!("[virtual] laço sem fim parado a pedido: {voltas} voltas em {levou} ms");
}

fn estragada(h: i64) {
    // Sem tabela de interrupções, a primeira falha acaba com ela, e só com ela.
    let mut r = registradores(h, 0);
    r[SEGMENTOS + 16] = 0;
    r[RIP_M] = 0x30_0000;
    assert_eq!(mudar(h, 0, &r), 0);
    let s = faltou(h, 0x30_0000, 2);
    assert_eq!(s.rip, 0x30_0000);
    r[RIP_M] = 0x1_0000_0000;
    assert_eq!(mudar(h, 0, &r), 0);
    let s = rodar(h, 0).expect("rodar");
    assert_eq!(s.motivo, PERDIDA, "{s:x?}");
    // Paginação sem modo protegido não existe.
    r[CR0] = 0x8000_0010;
    assert_eq!(mudar(h, 0, &r), 0);
    assert_eq!(rodar(h, 0).expect("rodar").motivo, INVALIDA);
}

#[no_mangle]
extern "C" fn inicio(argumento: u64) -> ! {
    if argumento == 1 {
        // Fica preso na máquina até ser encerrado.
        let (h, _m) = partir_e_conferir();
        let pronto = abrir("preso", 0, 0x1f_0003);
        assert_eq!(mudar_evento(pronto, true), 0);
        let _ = rodar(h, 0);
        panic!("a máquina parou sozinha");
    }
    assert_eq!(chamar(141, 99, 0, 0, 0), -1);
    let h = criar_maquina();
    if h == -15 {
        diga!("[virtual] este processador não tem o recurso");
        sair(0);
    }
    assert_eq!(dar_memoria(h, 1, 4096, 0x1_0000, 1), -3);
    assert_eq!(rodar(h, 0).unwrap_err(), -8, "sem processador");
    fechar(h);
    let (h, m) = partir_e_conferir();
    laco_sem_fim(h, &m);
    estragada(h);
    assert_eq!(fechar(h), 0);
    assert_eq!(rodar(h, 0).unwrap_err(), -1);
    let pronto = criar_evento("preso", true, false);
    let mut livres = 0;
    for i in 0..6 {
        assert_eq!(mudar_evento(pronto, false), 0);
        let p = criar_processo("virtuais", 1);
        assert!(p > 0, "{p}");
        assert_eq!(esperar_um(pronto, 60_000), 0);
        dormir(30);
        assert_eq!(encerrar(p, 5), 0);
        assert_eq!(esperar_um(p, 10_000), 0);
        fechar(p);
        let agora = sistema(0);
        if i == 1 {
            livres = agora;
        }
        assert!(i < 2 || agora >= livres, "faltam {} quadros", livres - agora);
    }
    diga!("[virtual] encerrar um programa preso na máquina dele devolve tudo");
    sair(0)
}
