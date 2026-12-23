//! Exceções estruturadas: despacho, desenrolar até um quadro e faltas do processador.
//! Requisitos em `specs/N04/SPEC.md`.
//!
//! Tratadores do programa podem saltar por cima dos quadros daqui sem voltar. Por isso nenhum
//! trecho que os chama pode segurar travas ou memória reservada.

use crate::desenrolar::{direta, sair, Funcao, Lugares};
use crate::*;
use basculante_plataforma::faltas::{Estado, Falta};
use basculante_plataforma::{proteger, Permissao};
use std::arch::naked_asm;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::Mutex;

/// Registradores de uma thread, no formato público de 1232 bytes.
#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct Contexto {
    casa: [u64; 6],
    opcoes: u32,
    mxcsr: u32,
    segmentos: [u16; 6],
    bandeiras: u32,
    depuracao: [u64; 6],
    /// rax, rcx, rdx, rbx, rsp, rbp, rsi, rdi, r8 a r15.
    pub gerais: [u64; 16],
    pub rip: u64,
    flutuante: [u64; 20],
    pub xmm: [[u64; 2]; 16],
    resto: [u64; 12],
    vetores: [u64; 58],
}
const _: () = assert!(size_of::<Contexto>() == 1232);
const RAX: usize = 0;
const RSP: usize = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registro {
    codigo: u32,
    opcoes: u32,
    anterior: *const Registro,
    endereco: u64,
    quantos: u32,
    info: [u64; 15],
}
const _: () = assert!(size_of::<Registro>() == 152);

#[repr(C)]
pub struct Ponteiros {
    registro: *mut Registro,
    contexto: *mut Contexto,
}

/// O que o tratador do programa recebe sobre o quadro.
#[repr(C)]
#[derive(Clone, Copy)]
struct Despacho {
    rip: u64,
    base: u64,
    funcao: *const Funcao,
    quadro: u64,
    destino: u64,
    contexto: *mut Contexto,
    tratador: u64,
    dados: u64,
    historico: u64,
    escopo: u32,
    folga: u32,
}

const NAO_CONTINUAVEL: u32 = 1;
const DESENROLANDO: u32 = 2;
const SAINDO: u32 = 4;
const PILHA_INVALIDA: u32 = 8;
const ANINHADA: u32 = 0x10;
const NO_ALVO: u32 = 0x20;
const COLIDIU: u32 = 0x40;
const POR_PROGRAMA: u32 = 0x80;

const ACESSO: u32 = 0xc000_0005;
const NAO_PODE_CONTINUAR: u32 = 0xc000_0025;
const RESPOSTA_INVALIDA: u32 = 0xc000_0026;
const DESENROLAR: u32 = 0xc000_0027;
const ALVO_INVALIDO: u32 = 0xc000_0029;
const ESTOURO_DA_PILHA: u32 = 0xc000_00fd;
const FALHA_RAPIDA: u32 = 0xc000_0409;
const SALTO: u32 = 0x8000_0026;
const CONSOLIDAR: u32 = 0x8000_0029;

/// Diz como continuar a caminhada quando ela chega a uma chamada feita daqui para o programa.
#[repr(C, u32)]
enum Marca {
    /// Começo da pilha do programa.
    Fim,
    /// Chamada feita ao procurar quem trata uma exceção: segue de onde ela ocorreu.
    Busca {
        contexto: *const Contexto,
        quadro: u64,
    },
    /// Chamada feita ao desenrolar: os quadros já desenrolados não contam mais.
    Colisao {
        contexto: *const Contexto,
        despacho: *const Despacho,
    },
    /// Bloco `catch`: segue do quadro onde ele está escrito.
    Bloco(*const Contexto),
}

/// Chama código do programa deixando uma marca na pilha, para a caminhada saber passar por aqui.
#[unsafe(naked)]
unsafe extern "win64" fn chamar_marcado(
    a: u64,
    b: u64,
    c: u64,
    d: u64,
    funcao: u64,
    marca: *const Marca,
) -> u64 {
    naked_asm!(
        "sub rsp, 0x38",
        "mov rax, [rsp + 0x68]",
        "mov [rsp + 0x28], rax",
        "call qword ptr [rsp + 0x60]",
        ".globl basculante_volta_marcada",
        "basculante_volta_marcada:",
        "add rsp, 0x38",
        "ret",
    )
}
extern "C" {
    static basculante_volta_marcada: u8;
}

/// Chama uma função do programa a partir do começo da pilha dele, sem nada nosso acima.
///
/// # Safety
/// `funcao` precisa ser código do programa que aceite estes argumentos.
pub unsafe fn chamar(funcao: usize, args: [usize; 3]) -> u64 {
    let [a, b, c] = args.map(|a| a as u64);
    // SAFETY: garantido por quem chama.
    unsafe { chamar_marcado(a, b, c, 0, funcao as u64, &Marca::Fim) }
}

/// Executa a função principal de uma thread. Guarda em `salvo` o ponto usado por `sair_para`.
///
/// # Safety
/// `funcao` precisa ser código do programa; `salvo`, gravável enquanto ela executar.
pub unsafe fn entrar(funcao: usize, dado: usize, salvo: *mut u64) -> u32 {
    #[unsafe(naked)]
    unsafe extern "win64" fn f(
        funcao: u64,
        dado: u64,
        marca: *const Marca,
        salvo: *mut u64,
    ) -> u32 {
        naked_asm!(
            "push rbx",
            "push rbp",
            "push rdi",
            "push rsi",
            "push r12",
            "push r13",
            "push r14",
            "push r15",
            "sub rsp, 0xd8",
            "movaps [rsp + 0x30], xmm6",
            "movaps [rsp + 0x40], xmm7",
            "movaps [rsp + 0x50], xmm8",
            "movaps [rsp + 0x60], xmm9",
            "movaps [rsp + 0x70], xmm10",
            "movaps [rsp + 0x80], xmm11",
            "movaps [rsp + 0x90], xmm12",
            "movaps [rsp + 0xa0], xmm13",
            "movaps [rsp + 0xb0], xmm14",
            "movaps [rsp + 0xc0], xmm15",
            "mov [r9], rsp",
            "mov [rsp + 0x20], rcx",
            "mov [rsp + 0x28], r8",
            "mov rcx, rdx",
            "xor edx, edx",
            "xor r8d, r8d",
            "xor r9d, r9d",
            "call {chamar}",
            ".globl basculante_saida",
            "basculante_saida:",
            "cld",
            "movaps xmm6, [rsp + 0x30]",
            "movaps xmm7, [rsp + 0x40]",
            "movaps xmm8, [rsp + 0x50]",
            "movaps xmm9, [rsp + 0x60]",
            "movaps xmm10, [rsp + 0x70]",
            "movaps xmm11, [rsp + 0x80]",
            "movaps xmm12, [rsp + 0x90]",
            "movaps xmm13, [rsp + 0xa0]",
            "movaps xmm14, [rsp + 0xb0]",
            "movaps xmm15, [rsp + 0xc0]",
            "add rsp, 0xd8",
            "pop r15",
            "pop r14",
            "pop r13",
            "pop r12",
            "pop rsi",
            "pop rdi",
            "pop rbp",
            "pop rbx",
            "ret",
            chamar = sym chamar_marcado,
        )
    }
    // SAFETY: garantido por quem chama.
    unsafe { f(funcao as u64, dado as u64, &Marca::Fim, salvo) }
}

/// Abandona a função principal da thread, como se ela tivesse devolvido `codigo`.
///
/// # Safety
/// `ponto` precisa ter vindo de `entrar` nesta thread, ainda em execução, e nenhum trecho nosso
/// entre lá e aqui pode ter travas ou memória a soltar.
#[unsafe(naked)]
pub unsafe extern "win64" fn sair_para(ponto: u64, codigo: u32) -> ! {
    naked_asm!("mov eax, edx", "mov rsp, rcx", "jmp basculante_saida")
}

/// Guarda os registradores de quem chamou. Não altera nenhum.
///
/// # Safety
/// `c` precisa ser gravável e alinhado a 16.
#[unsafe(naked)]
pub unsafe extern "win64" fn capture_context(c: *mut Contexto) {
    naked_asm!(
        "mov [rcx + 0x78], rax",
        "mov [rcx + 0x80], rcx",
        "mov [rcx + 0x88], rdx",
        "mov [rcx + 0x90], rbx",
        "mov [rcx + 0xa0], rbp",
        "mov [rcx + 0xa8], rsi",
        "mov [rcx + 0xb0], rdi",
        "mov [rcx + 0xb8], r8",
        "mov [rcx + 0xc0], r9",
        "mov [rcx + 0xc8], r10",
        "mov [rcx + 0xd0], r11",
        "mov [rcx + 0xd8], r12",
        "mov [rcx + 0xe0], r13",
        "mov [rcx + 0xe8], r14",
        "mov [rcx + 0xf0], r15",
        "pushfq",
        "pop rax",
        "mov [rcx + 0x44], eax",
        "lea rax, [rsp + 8]",
        "mov [rcx + 0x98], rax",
        "mov rax, [rsp]",
        "mov [rcx + 0xf8], rax",
        "mov word ptr [rcx + 0x38], cs",
        "mov word ptr [rcx + 0x3a], ds",
        "mov word ptr [rcx + 0x3c], es",
        "mov word ptr [rcx + 0x3e], fs",
        "mov word ptr [rcx + 0x40], gs",
        "mov word ptr [rcx + 0x42], ss",
        "stmxcsr [rcx + 0x34]",
        "mov dword ptr [rcx + 0x30], 0x10000f",
        "fxsave64 [rcx + 0x100]",
        "mov rax, [rcx + 0x78]",
        "ret",
    )
}

/// Troca todos os registradores e continua no endereço do contexto.
#[unsafe(naked)]
unsafe extern "win64" fn restaurar(c: *const Contexto) -> ! {
    naked_asm!(
        "fxrstor64 [rcx + 0x100]",
        "ldmxcsr [rcx + 0x34]",
        "and rsp, -16",
        "sub rsp, 8",
        "mov eax, ss",
        "push rax",
        "push qword ptr [rcx + 0x98]",
        "mov eax, [rcx + 0x44]",
        "push rax",
        "mov eax, cs",
        "push rax",
        "push qword ptr [rcx + 0xf8]",
        "mov rax, [rcx + 0x78]",
        "mov rdx, [rcx + 0x88]",
        "mov rbx, [rcx + 0x90]",
        "mov rbp, [rcx + 0xa0]",
        "mov rsi, [rcx + 0xa8]",
        "mov rdi, [rcx + 0xb0]",
        "mov r8, [rcx + 0xb8]",
        "mov r9, [rcx + 0xc0]",
        "mov r10, [rcx + 0xc8]",
        "mov r11, [rcx + 0xd0]",
        "mov r12, [rcx + 0xd8]",
        "mov r13, [rcx + 0xe0]",
        "mov r14, [rcx + 0xe8]",
        "mov r15, [rcx + 0xf0]",
        "mov rcx, [rcx + 0x80]",
        "iretq",
    )
}

/// Cria uma função do programa que recebe o contexto de quem a chamou e a lista de argumentos.
macro_rules! com_contexto {
    ($(#[$doc:meta])* $nome:ident => $destino:path) => {
        $(#[$doc])*
        #[unsafe(naked)]
        pub unsafe extern "win64" fn $nome() {
            naked_asm!(
                "mov [rsp + 8], rcx",
                "mov [rsp + 16], rdx",
                "mov [rsp + 24], r8",
                "mov [rsp + 32], r9",
                "sub rsp, 0x4f8",
                "lea rcx, [rsp + 0x20]",
                "call {capturar}",
                "lea rcx, [rsp + 0x20]",
                "lea rdx, [rsp + 0x500]",
                "mov [rcx + 0x98], rdx",
                "mov rax, [rsp + 0x4f8]",
                "mov [rcx + 0xf8], rax",
                "call {destino}",
                "add rsp, 0x4f8",
                "ret",
                capturar = sym capture_context,
                destino = sym $destino,
            )
        }
    };
}

com_contexto! {
    /// # Safety
    /// Argumentos como na documentação: código, opções, quantidade e lista.
    raise_exception => lancar
}
com_contexto! {
    /// # Safety
    /// Argumentos como na documentação: quadro, destino, registro, retorno e contexto.
    rtl_unwind_ex => pedir_desenrolar
}
com_contexto! {
    /// # Safety
    /// Argumentos como na documentação: quadro, destino, registro e retorno.
    rtl_unwind => pedir_desenrolar_simples
}

fn novo_registro(codigo: u32, opcoes: u32, endereco: u64) -> Registro {
    Registro {
        codigo,
        opcoes,
        anterior: std::ptr::null(),
        endereco,
        quantos: 0,
        info: [0; 15],
    }
}

unsafe extern "win64" fn lancar(c: &mut Contexto, args: *const u64) -> ! {
    // SAFETY: os quatro argumentos foram guardados logo antes da chamada.
    let [codigo, opcoes, quantos, lista] = unsafe { *args.cast::<[u64; 4]>() };
    let opcoes = opcoes as u32 & NAO_CONTINUAVEL | POR_PROGRAMA;
    let mut r = novo_registro(codigo as u32, opcoes, raise_exception as *const () as u64);
    if lista != 0 {
        r.quantos = (quantos as u32).min(15);
        for i in 0..r.quantos as usize {
            // SAFETY: a lista é do programa, com o tamanho que ele informou.
            r.info[i] = unsafe { (lista as *const u64).add(i).read_unaligned() };
        }
    }
    despachar(&mut r, c)
}

/// Exceção que uma função nossa pede para lançar em quem a chamou.
#[repr(C)]
#[derive(Default)]
pub struct Pedido {
    codigo: u32,
    quantos: u32,
    info: [u64; 2],
}
impl Pedido {
    /// Leitura de um endereço que não existe.
    pub fn acesso(endereco: usize) -> Self {
        Self {
            codigo: ACESSO,
            quantos: 2,
            info: [0, endereco as u64],
        }
    }
    pub fn sem_memoria(pedida: usize) -> Self {
        Self {
            codigo: SEM_MEMORIA,
            quantos: 1,
            info: [pedida as u64, 0],
        }
    }
    pub fn heap_estragado(bloco: usize) -> Self {
        Self {
            codigo: HEAP_ESTRAGADO,
            quantos: 1,
            info: [bloco as u64, 0],
        }
    }
}
const SEM_MEMORIA: u32 = 0xc000_0017;
const PAGINA_DE_GUARDA: u32 = 0x8000_0001;
const HEAP_ESTRAGADO: u32 = 0xc000_0374;

com_contexto! {
    /// # Safety
    /// Só para `com_excecao`: código com a quantidade na metade alta, e as duas informações.
    lancar_em_quem_chamou => lancar_pedido
}
unsafe extern "win64" fn lancar_pedido(c: &mut Contexto, args: *const u64) -> ! {
    // SAFETY: os argumentos foram guardados logo antes da chamada.
    let [cabeca, a, b] = unsafe { *args.cast::<[u64; 3]>() };
    let mut r = novo_registro(cabeca as u32, 0, c.rip);
    r.quantos = (cabeca >> 32) as u32;
    r.info[..2].copy_from_slice(&[a, b]);
    match r.codigo {
        SEM_MEMORIA => r.opcoes = POR_PROGRAMA,
        HEAP_ESTRAGADO => {
            // Medido: só os tratadores vetorados são ouvidos, e um deles pode mandar seguir.
            r.opcoes = POR_PROGRAMA | NAO_CONTINUAVEL;
            if percorrer(&VETORES, &mut r, c) {
                continuar(&mut r, c)
            }
            basculante_plataforma::encerrar(HEAP_ESTRAGADO)
        }
        _ => {}
    }
    despachar(&mut r, c)
}

/// Cria a função do programa a partir de uma nossa com até quatro argumentos e um `Pedido` no
/// quinto. Se ele voltar preenchido, a exceção nasce em quem chamou; se alguém mandar seguir, a
/// função devolve zero.
macro_rules! com_excecao {
    ($($nome:ident => $destino:path,)*) => { $(
        /// # Safety
        /// Argumentos como na documentação da função.
        #[unsafe(naked)]
        pub unsafe extern "win64" fn $nome() {
            std::arch::naked_asm!(
                "sub rsp, 0x58",
                "mov dword ptr [rsp + 0x28], 0",
                "lea rax, [rsp + 0x28]",
                "mov [rsp + 0x20], rax",
                "call {destino}",
                "cmp dword ptr [rsp + 0x28], 0",
                "jne 2f",
                "add rsp, 0x58",
                "ret",
                "2:",
                "mov rcx, [rsp + 0x28]",
                "mov rdx, [rsp + 0x30]",
                "mov r8, [rsp + 0x38]",
                "xor eax, eax",
                "add rsp, 0x58",
                "jmp {lancar}",
                destino = sym $destino,
                lancar = sym $crate::excecoes::lancar_em_quem_chamou,
            )
        }
    )* };
}
pub(crate) use com_excecao;

type Lista = Mutex<Vec<(usize, usize)>>;
static VETORES: Lista = Mutex::new(Vec::new());
static CONTINUACOES: Lista = Mutex::new(Vec::new());
static PROXIMO_VETOR: AtomicUsize = AtomicUsize::new(0x7000_0000);

fn travar(l: &Lista) -> std::sync::MutexGuard<'_, Vec<(usize, usize)>> {
    l.lock().unwrap_or_else(|e| e.into_inner())
}

fn incluir(l: &Lista, primeiro: u32, f: usize) -> usize {
    let id = PROXIMO_VETOR.fetch_add(16, SeqCst);
    let mut l = travar(l);
    let onde = if primeiro != 0 { 0 } else { l.len() };
    l.insert(onde, (id, f));
    id
}

fn retirar(l: &Lista, id: usize) -> u32 {
    let mut l = travar(l);
    let achado = l.iter().position(|(i, _)| *i == id);
    achado.map_or(0, |i| {
        l.remove(i);
        1
    })
}

pub extern "win64" fn add_vectored_exception_handler(primeiro: u32, f: usize) -> usize {
    incluir(&VETORES, primeiro, f)
}
pub extern "win64" fn remove_vectored_exception_handler(id: usize) -> u32 {
    retirar(&VETORES, id)
}
pub extern "win64" fn add_vectored_continue_handler(primeiro: u32, f: usize) -> usize {
    incluir(&CONTINUACOES, primeiro, f)
}
pub extern "win64" fn remove_vectored_continue_handler(id: usize) -> u32 {
    retirar(&CONTINUACOES, id)
}

const CONTINUAR: i32 = -1;
const TRATAR: i32 = 1;

/// Chama cada função da lista até uma pedir para continuar.
fn percorrer(l: &Lista, r: &mut Registro, c: &mut Contexto) -> bool {
    let copia = *c;
    let marca = Marca::Busca {
        contexto: &copia,
        quadro: 0,
    };
    let p = Ponteiros {
        registro: r,
        contexto: c,
    };
    let mut i = 0;
    loop {
        // A trava é solta antes da chamada.
        let Some((_, f)) = travar(l).get(i).copied() else {
            return false;
        };
        i += 1;
        // SAFETY: função registrada pelo programa para receber estes ponteiros.
        let v = unsafe { chamar_marcado(&raw const p as u64, 0, 0, 0, f as u64, &marca) };
        if v as i32 == CONTINUAR {
            return true;
        }
    }
}

fn continuar(r: &mut Registro, c: &mut Contexto) -> ! {
    percorrer(&CONTINUACOES, r, c);
    // SAFETY: o programa pediu para continuar neste contexto.
    unsafe { restaurar(c) }
}

/// Um passo da caminhada pela pilha.
enum Passo {
    /// Quadro com função que trata exceções ou finalizações.
    Quadro(Despacho),
    /// Quadro sem nada a fazer.
    Vazio(u64),
    /// A caminhada passou por uma exceção em andamento, vinda de fora de `quadro`.
    Aninhada(u64),
    /// Retoma um desenrolar interrompido: chamar de novo o tratador, de onde ele parou.
    Colisao(Despacho),
    Fim,
    Invalida,
}

/// Sai do quadro atual. `antes` recebe o contexto dentro do quadro devolvido.
fn passo(tipo: u32, c: &mut Contexto, antes: &mut Contexto) -> Passo {
    let (baixo, alto) = thread::pilha();
    let valido = |p: u64| p.is_multiple_of(8) && p >= baixo && p < alto;
    let rsp = c.gerais[RSP];
    if !valido(rsp) {
        return Passo::Invalida;
    }
    *antes = *c;
    if c.rip == &raw const basculante_volta_marcada as u64 {
        // SAFETY: neste endereço de retorno, a posição guarda a marca posta por `chamar_marcado`.
        let marca = unsafe { &**((rsp + 0x28) as *const *const Marca) };
        // SAFETY: as marcas apontam para dados de chamadas que ainda estão na pilha.
        unsafe {
            match marca {
                Marca::Fim => return Passo::Fim,
                Marca::Busca { contexto, quadro } => {
                    *c = **contexto;
                    return Passo::Aninhada(*quadro);
                }
                Marca::Bloco(contexto) => {
                    *c = **contexto;
                    return passo(tipo, c, antes);
                }
                Marca::Colisao { contexto, despacho } => {
                    *antes = **contexto;
                    *c = *antes;
                    let d = **despacho;
                    sair(0, d.base, d.rip, *d.funcao, c, &mut [0; 32]);
                    return Passo::Colisao(d);
                }
            }
        }
    }
    let rip = c.rip;
    let Some((base, funcao)) = modulos::funcao_em(rip) else {
        // Função sem tabela não mexe na pilha: o topo é o endereço de retorno.
        // SAFETY: a pilha foi conferida.
        c.rip = unsafe { *(rsp as *const u64) };
        c.gerais[RSP] = rsp + 8;
        return Passo::Vazio(rsp);
    };
    // SAFETY: a função descreve o código em `rip`, e a pilha é desta thread.
    let saida = unsafe { sair(tipo, base, rip, *funcao, c, &mut [0; 32]) };
    if !valido(saida.quadro) {
        return Passo::Invalida;
    }
    match saida.tratador {
        None => Passo::Vazio(saida.quadro),
        Some((tratador, dados)) => Passo::Quadro(Despacho {
            rip,
            base,
            funcao,
            quadro: saida.quadro,
            destino: 0,
            contexto: std::ptr::null_mut(),
            tratador,
            dados,
            historico: 0,
            escopo: 0,
            folga: 0,
        }),
    }
}

/// Procura quem trata a exceção: vetores, quadros da pilha e, por último, o filtro do processo.
fn despachar(r: &mut Registro, c: &mut Contexto) -> ! {
    loop {
        if percorrer(&VETORES, r, c) {
            continuar(r, c);
        }
        let Some(codigo) = procurar_quadro(r, c) else {
            continuar(r, c);
        };
        *r = novo_registro(codigo, NAO_CONTINUAVEL | POR_PROGRAMA, r.endereco);
    }
}

/// `None` se um quadro pediu para continuar; senão, o código de uma nova exceção a lançar.
fn procurar_quadro(r: &mut Registro, original: &mut Contexto) -> Option<u32> {
    let partida = *original;
    let mut atual = partida;
    let mut dentro = partida;
    let mut aninhada = 0;
    loop {
        let (quadro, mut d) = match passo(1, &mut atual, &mut dentro) {
            Passo::Quadro(d) | Passo::Colisao(d) => (d.quadro, d),
            Passo::Vazio(quadro) => {
                if quadro == aninhada {
                    r.opcoes &= !ANINHADA;
                }
                continue;
            }
            Passo::Aninhada(quadro) => {
                if quadro > aninhada {
                    aninhada = quadro;
                    r.opcoes |= ANINHADA;
                }
                continue;
            }
            Passo::Invalida => {
                r.opcoes |= PILHA_INVALIDA;
                break;
            }
            Passo::Fim => break,
        };
        let mut rascunho = atual;
        d.contexto = &mut rascunho;
        d.destino = 0;
        let marca = Marca::Busca {
            contexto: &partida,
            quadro,
        };
        match chamar_tratador(r, quadro, original, &mut d, &marca) {
            0 if r.opcoes & NAO_CONTINUAVEL != 0 => return Some(NAO_PODE_CONTINUAR),
            0 => return None,
            1 => {}
            _ => return Some(RESPOSTA_INVALIDA),
        }
        if quadro == aninhada {
            r.opcoes &= !ANINHADA;
        }
    }
    let p = Ponteiros {
        registro: r,
        contexto: original,
    };
    // SAFETY: os ponteiros são de variáveis vivas.
    match unsafe { unhandled_exception_filter(&p) } {
        CONTINUAR if r.opcoes & NAO_CONTINUAVEL != 0 => Some(NAO_PODE_CONTINUAR),
        CONTINUAR => None,
        _ => {
            let codigo = r.codigo;
            // As finalizações ainda rodam antes de o processo cair.
            if r.opcoes & PILHA_INVALIDA == 0 {
                desenrolar(None, 0, r, 0, &partida, original);
            }
            basculante_plataforma::encerrar(codigo)
        }
    }
}

fn chamar_tratador(
    r: &mut Registro,
    quadro: u64,
    c: &mut Contexto,
    d: &mut Despacho,
    marca: &Marca,
) -> u32 {
    let (r, c, tratador) = (&raw mut *r as u64, &raw mut *c as u64, d.tratador);
    // SAFETY: o endereço vem das tabelas da imagem, e os argumentos são os documentados.
    unsafe { chamar_marcado(r, quadro, c, &raw mut *d as u64, tratador, marca) as u32 }
}

/// Executa as finalizações até o quadro `alvo` e devolve o contexto dentro dele em `saida`.
/// Sem alvo, vai até o começo da pilha.
fn desenrolar(
    alvo: Option<u64>,
    destino: u64,
    r: &mut Registro,
    retorno: u64,
    partida: &Contexto,
    saida: &mut Contexto,
) {
    let mut atual = *partida;
    let mut dentro = atual;
    r.opcoes |= DESENROLANDO;
    loop {
        let (quadro, d) = match passo(2, &mut atual, &mut dentro) {
            Passo::Quadro(d) => (d.quadro, Some(d)),
            Passo::Colisao(d) => {
                r.opcoes |= COLIDIU;
                (d.quadro, Some(d))
            }
            Passo::Vazio(quadro) => (quadro, None),
            Passo::Aninhada(_) => continue,
            Passo::Fim if alvo.is_none() => return,
            Passo::Fim | Passo::Invalida => {
                let mut novo = novo_registro(ALVO_INVALIDO, NAO_CONTINUAVEL, r.endereco);
                let mut c = *partida;
                despachar(&mut novo, &mut c)
            }
        };
        if alvo == Some(quadro) {
            r.opcoes |= NO_ALVO;
        }
        if let Some(mut d) = d {
            let mut rascunho = dentro;
            d.contexto = &mut rascunho;
            d.destino = destino;
            let copia_do_despacho = &raw mut d;
            let marca = Marca::Colisao {
                contexto: &dentro,
                despacho: copia_do_despacho,
            };
            let mut c = dentro;
            // SAFETY: `d` está vivo. O tratador atualiza o escopo nele, e uma exceção dentro do
            // tratador lê esse valor pela marca.
            chamar_tratador(
                r,
                quadro,
                &mut c,
                unsafe { &mut *copia_do_despacho },
                &marca,
            );
            r.opcoes &= !COLIDIU;
        }
        if alvo == Some(quadro) {
            *saida = dentro;
            saida.gerais[RAX] = retorno;
            saida.rip = destino;
            return;
        }
    }
}

unsafe extern "win64" fn pedir_desenrolar(c: &mut Contexto, args: *const u64) -> ! {
    // SAFETY: a pilha de quem chamou tem pelo menos estes cinco argumentos.
    let [alvo, destino, registro, retorno, saida] = unsafe { *args.cast::<[u64; 5]>() };
    let partida = *c;
    // SAFETY: quem chama passa um contexto gravável, que dura até o salto final.
    let saida = unsafe { &mut *(saida as *mut Contexto) };
    let mut proprio = novo_registro(DESENROLAR, 0, partida.rip);
    let r = if registro != 0 {
        // SAFETY: registro do programa, em uso por esta chamada.
        unsafe { &mut *(registro as *mut Registro) }
    } else {
        &mut proprio
    };
    if alvo == 0 {
        r.opcoes |= SAINDO;
    }
    let alvo = (alvo != 0).then_some(alvo);
    desenrolar(alvo, destino, r, retorno, &partida, saida);
    if alvo.is_none() {
        basculante_plataforma::encerrar(r.codigo);
    }
    // SAFETY: o contexto acabou de ser preenchido para o quadro pedido.
    unsafe { restore_context(saida, r) }
}

unsafe extern "win64" fn pedir_desenrolar_simples(c: &mut Contexto, args: *const u64) -> ! {
    // SAFETY: os quatro argumentos foram guardados logo antes da chamada.
    let [alvo, destino, registro, retorno] = unsafe { *args.cast::<[u64; 4]>() };
    let mut saida = *c;
    let args = [alvo, destino, registro, retorno, &raw mut saida as u64];
    // SAFETY: mesmos argumentos, com um contexto nosso.
    unsafe { pedir_desenrolar(c, args.as_ptr()) }
}

/// Continua a execução no contexto dado. Dois códigos de registro têm tratamento próprio: o salto
/// da biblioteca C e o fim de um bloco `catch`.
///
/// # Safety
/// `c` precisa ser um contexto válido; `r`, nulo ou um registro válido.
pub unsafe extern "win64" fn restore_context(c: *mut Contexto, r: *mut Registro) -> ! {
    // SAFETY: garantido por quem chama.
    unsafe {
        if let Some(registro) = r.as_ref() {
            if registro.codigo == SALTO && registro.quantos >= 1 {
                // Estrutura pública de `setjmp`: quadro, rbx, rsp, rbp, rsi, rdi, r12 a r15, rip,
                // controles e xmm6 a xmm15.
                let salvo = &*(registro.info[0] as *const [u64; 32]);
                for (i, r) in [3, 4, 5, 6, 7, 12, 13, 14, 15].into_iter().enumerate() {
                    (*c).gerais[r] = salvo[1 + i];
                }
                (*c).rip = salvo[10];
                (*c).mxcsr = salvo[11] as u32;
                for i in 0..10 {
                    (*c).xmm[6 + i] = [salvo[12 + i * 2], salvo[13 + i * 2]];
                }
            } else if registro.codigo == CONSOLIDAR && registro.quantos >= 1 {
                let copia = *c;
                let marca = Marca::Bloco(&copia);
                (*c).rip = chamar_marcado(r as u64, 0, 0, 0, registro.info[0], &marca);
            }
        }
        restaurar(c)
    }
}

/// # Safety
/// `base` precisa ser gravável.
pub unsafe extern "win64" fn lookup_function_entry(
    rip: u64,
    base: *mut u64,
    _historico: usize,
) -> *const Funcao {
    match modulos::funcao_em(rip) {
        Some((b, f)) => {
            // SAFETY: garantido por quem chama.
            unsafe { base.write(b) };
            f
        }
        None => {
            // SAFETY: garantido por quem chama.
            unsafe { base.write(modulos::imagem_em(rip as usize).unwrap_or(0) as u64) };
            std::ptr::null()
        }
    }
}

/// # Safety
/// Ponteiros como na documentação da função.
pub unsafe extern "win64" fn virtual_unwind(
    tipo: u32,
    base: u64,
    rip: u64,
    funcao: *const Funcao,
    contexto: *mut Contexto,
    dados: *mut u64,
    quadro: *mut u64,
    lugares: *mut Lugares,
) -> u64 {
    let mut proprios = [0; 32];
    // SAFETY: garantido por quem chama.
    unsafe {
        let lugares = lugares.as_mut().unwrap_or(&mut proprios);
        let s = sair(tipo, base, rip, *funcao, &mut *contexto, lugares);
        *quadro = s.quadro;
        s.tratador.map_or(0, |(t, d)| {
            *dados = d;
            t
        })
    }
}

/// # Safety
/// `base` precisa ser gravável.
pub unsafe extern "win64" fn pc_to_file_header(rip: usize, base: *mut usize) -> usize {
    let achada = modulos::imagem_em(rip).unwrap_or(0);
    // SAFETY: garantido por quem chama.
    unsafe { base.write(achada) };
    achada
}

static FILTRO: AtomicUsize = AtomicUsize::new(0);

pub extern "win64" fn set_unhandled_exception_filter(filtro: usize) -> usize {
    FILTRO.swap(filtro, SeqCst)
}

/// Última chance: o filtro do programa decide; sem ele, o processo cai.
///
/// # Safety
/// `p` precisa apontar para ponteiros válidos.
pub unsafe extern "win64" fn unhandled_exception_filter(p: *const Ponteiros) -> i32 {
    let filtro = FILTRO.load(SeqCst);
    if filtro != 0 {
        // SAFETY: garantido por quem chama.
        let copia = unsafe { *(*p).contexto };
        let marca = Marca::Busca {
            contexto: &copia,
            quadro: 0,
        };
        // SAFETY: função registrada pelo programa para receber estes ponteiros.
        let v = unsafe { chamar_marcado(p as u64, 0, 0, 0, filtro as u64, &marca) } as i32;
        if v != 0 {
            return v;
        }
    }
    TRATAR
}

/// Espaço que sobra para tratar o estouro da pilha.
pub const RESERVA_DA_PILHA: usize = 64 << 10;

/// Chamada dentro do sinal: monta o registro na pilha do programa e desvia para `tratar_falta`.
pub fn receber_falta(f: &Falta, e: &Estado) -> [u64; 4] {
    /// Mensagem sem reservar memória.
    fn cair(texto: &str, codigo: u32) -> ! {
        use std::io::Write;
        let _ = std::io::stderr().write_all(texto.as_bytes());
        basculante_plataforma::encerrar(codigo)
    }
    if f.nossa {
        cair(
            "basculante: acesso inválido dentro de uma função do sistema\n",
            ACESSO,
        );
    }
    let mut r = novo_registro(0, 0, e.rip);
    let mut rip = e.rip;
    // SAFETY: nestas faltas o processador chegou a ler a instrução.
    let codigo = |i: u64| unsafe { *((e.rip + i) as *const u8) };
    r.codigo = match f.vetor {
        // SAFETY: a instrução de divisão foi executada, então ela e o operando são legíveis.
        0 if unsafe { divisor(e) } == 0 => 0xc000_0094,
        0 => 0xc000_0095,
        1 => 0x8000_0004,
        3 => {
            // O processador já passou da instrução de um byte.
            rip -= 1;
            r.endereco = rip;
            r.quantos = 1;
            0x8000_0003
        }
        6 => 0xc000_001d,
        13 if codigo(0) == 0xcd && codigo(1) == 0x29 => {
            // Parada rápida: nenhum tratador é chamado.
            basculante_plataforma::encerrar(FALHA_RAPIDA)
        }
        13 if privilegiada([0, 1, 2].map(codigo)) => 0xc000_0096,
        14 => {
            let modo = match f.detalhe {
                d if d & 16 != 0 => 8,
                d => d >> 1 & 1,
            };
            r.quantos = 2;
            r.info[..2].copy_from_slice(&[modo, f.endereco]);
            if thread::abrir_reserva(f.endereco) {
                ESTOURO_DA_PILHA
            } else {
                ACESSO
            }
        }
        16 | 19 => {
            r.quantos = 2;
            let mxcsr = u32::from_le_bytes([24, 25, 26, 27].map(|i| e.flutuante[i]));
            r.info[1] = mxcsr.into();
            // Primeira causa que ocorreu e não está mascarada.
            match (mxcsr & !(mxcsr >> 7) & 0x3f).trailing_zeros() {
                0 => 0xc000_0090,
                1 => 0xc000_008d,
                2 => 0xc000_008e,
                3 => 0xc000_0091,
                4 => 0xc000_0093,
                _ => 0xc000_008f,
            }
        }
        _ => {
            r.quantos = 2;
            r.info[1] = u64::MAX;
            ACESSO
        }
    };
    let mxcsr = u32::from_le_bytes([24, 25, 26, 27].map(|i| e.flutuante[i]));
    let palavra = |i: usize| {
        let mut b = [0; 8];
        b.copy_from_slice(&e.flutuante[i * 8..i * 8 + 8]);
        u64::from_le_bytes(b)
    };
    let c = Contexto {
        casa: [0; 6],
        opcoes: 0x10_001f,
        mxcsr,
        segmentos: [0x33, 0x2b, 0x2b, 0x53, 0x2b, 0x2b],
        bandeiras: e.bandeiras & !0x100,
        depuracao: [0; 6],
        gerais: e.gerais,
        rip,
        flutuante: std::array::from_fn(palavra),
        xmm: std::array::from_fn(|i| [palavra(20 + i * 2), palavra(21 + i * 2)]),
        resto: [0; 12],
        vetores: [0; 58],
    };
    // Abaixo da pilha usada: contexto, registro e o espaço de uma chamada.
    let topo = (e.gerais[RSP] - 128) & !15;
    let onde_c = topo - size_of::<Contexto>() as u64;
    let onde_r = onde_c - size_of::<Registro>().next_multiple_of(16) as u64;
    // SAFETY: é a pilha do programa, abaixo da parte em uso. Se ela não prestar, a gravação falha
    // de novo e cai no caso de falta nossa.
    unsafe {
        (onde_c as *mut Contexto).write(c);
        (onde_r as *mut Registro).write(r);
    }
    [
        tratar_falta as *const () as u64,
        onde_r - 0x28,
        onde_r,
        onde_c,
    ]
}

/// Já fora do sinal, na pilha do programa: aqui se pode travar.
unsafe extern "win64" fn tratar_falta(r: &mut Registro, c: &mut Contexto) -> ! {
    thread_local! {
        /// Onde e em que instrução um acesso foi repetido por último.
        static REPETIDO: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
    }
    if r.codigo == ACESSO && r.info[1] != u64::MAX {
        let este = (c.rip, r.info[1]);
        match memoria::recusada(r.info[1] as usize, r.info[0]) {
            memoria::Recusa::Guarda => r.codigo = PAGINA_DE_GUARDA,
            // Duas vezes seguidas no mesmo lugar não é corrida: a falha é de verdade.
            memoria::Recusa::Liberada if REPETIDO.replace(este) != este => {
                // SAFETY: volta ao ponto em que a falta aconteceu.
                unsafe { restaurar(c) }
            }
            _ => {}
        }
    }
    despachar(r, c)
}

fn privilegiada(b: [u8; 3]) -> bool {
    match b[0] {
        0xf4 | 0xfa | 0xfb | 0xe4..=0xe7 | 0xec..=0xef | 0x6c..=0x6f => true,
        0x0f => matches!(b[1], 0x06 | 0x08 | 0x09 | 0x20..=0x23 | 0x30 | 0x32 | 0x33),
        _ => false,
    }
}

/// Valor pelo qual a instrução em `rip` tentou dividir.
///
/// # Safety
/// `rip` precisa apontar para uma instrução de divisão com operando legível.
unsafe fn divisor(e: &Estado) -> u64 {
    // SAFETY: garantido por quem chama.
    let byte = |p: u64| unsafe { *(p as *const u8) };
    let mut p = e.rip;
    let (mut curto, mut rex, mut segmento) = (false, 0, false);
    loop {
        match byte(p) {
            0x66 => curto = true,
            0x64 | 0x65 => segmento = true,
            0x26 | 0x2e | 0x36 | 0x3e | 0xf2 | 0xf3 | 0x67 => {}
            _ => break,
        }
        p += 1;
    }
    if byte(p) & 0xf0 == 0x40 {
        rex = byte(p);
        p += 1;
    }
    let de_um = byte(p) == 0xf6;
    let m = byte(p + 1);
    p += 2;
    let tamanho = match (de_um, rex & 8 != 0, curto) {
        (true, _, _) => 1,
        (_, true, _) => 8,
        (_, _, true) => 2,
        _ => 4,
    };
    let mascara = u64::MAX >> (64 - tamanho * 8);
    let extra = |bit: u8| u64::from(rex >> bit & 1) << 3;
    let base = u64::from(m & 7) | extra(0);
    if m >> 6 == 3 {
        // Observado: para ah, ch, dh e bh, o Windows olha o registrador inteiro de mesmo número.
        return e.gerais[base as usize] & mascara;
    }
    if segmento {
        return 0;
    }
    // SAFETY: garantido por quem chama.
    let inteiro = |p: u64| i64::from(unsafe { (p as *const i32).read_unaligned() });
    let mut endereco;
    if m & 7 == 4 {
        let s = byte(p);
        p += 1;
        let (b, i) = (
            u64::from(s & 7) | extra(0),
            u64::from(s >> 3 & 7) | extra(1),
        );
        if s & 7 == 5 && m >> 6 == 0 {
            endereco = inteiro(p) as u64;
        } else {
            endereco = e.gerais[b as usize];
        }
        if i != 4 {
            endereco = endereco.wrapping_add(e.gerais[i as usize] << (s >> 6));
        }
    } else if m & 7 == 5 && m >> 6 == 0 {
        endereco = (p + 4).wrapping_add_signed(inteiro(p));
    } else {
        endereco = e.gerais[base as usize];
    }
    match m >> 6 {
        1 => endereco = endereco.wrapping_add_signed((byte(p) as i8).into()),
        2 => endereco = endereco.wrapping_add_signed(inteiro(p)),
        _ => {}
    }
    (0..tamanho).fold(0, |v, i| v | u64::from(byte(endereco + i)) << (i * 8))
}

/// Tranca a parte mais baixa da pilha, aberta de novo quando a pilha estourar.
pub fn trancar_reserva(inicio: usize, trancar: bool) -> bool {
    let p = Permissao {
        ler: !trancar,
        gravar: !trancar,
        executar: false,
    };
    // SAFETY: o trecho é da pilha desta thread e está abaixo de tudo o que ela usa.
    unsafe { proteger(inicio, RESERVA_DA_PILHA, p).is_ok() }
}

/// Procura numa tabela ordenada a função que contém a posição.
pub fn na_tabela(tabela: &[Funcao], base: u64, posicao: u32) -> Option<&Funcao> {
    let i = tabela.partition_point(|f| f.inicio <= posicao);
    let f = &tabela[i.checked_sub(1)?];
    // SAFETY: a entrada é da tabela da imagem.
    (posicao < f.fim || f.dados & 1 != 0 && posicao < unsafe { direta(base, *f) }.fim).then_some(f)
}
