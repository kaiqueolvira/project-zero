//! Faltas do processador: acesso inválido, divisão por zero, parada e parecidas.
//!
//! O sinal do hospedeiro vira uma chamada comum, feita na pilha do próprio programa.

use crate::{Memoria, PAGINA};
use std::ffi::{c_int, c_void};
use std::sync::OnceLock;

/// Registradores gerais na ordem de numeração do processador: rax, rcx, rdx, rbx, rsp, rbp...
#[derive(Debug, Clone, Copy)]
pub struct Estado {
    pub gerais: [u64; 16],
    pub rip: u64,
    pub bandeiras: u32,
    pub flutuante: [u8; 512],
}

#[derive(Debug, Clone, Copy)]
pub struct Falta {
    /// Número da exceção do processador.
    pub vetor: u64,
    pub detalhe: u64,
    /// Endereço acessado, válido nas faltas de página.
    pub endereco: u64,
    /// O código que falhou é nosso, não do programa.
    pub nossa: bool,
}

/// Recebe a falta dentro do sinal: não pode reservar memória nem travar nada. Devolve o destino
/// (função, pilha e dois argumentos no padrão Win64).
pub type Tratador = fn(&Falta, &Estado) -> [u64; 4];

static TRATADOR: OnceLock<Tratador> = OnceLock::new();

#[repr(C)]
pub(crate) struct Acao {
    pub tratador: usize,
    pub mascara: [u64; 16],
    pub opcoes: c_int,
    pub restaurador: usize,
}

#[repr(C)]
struct Pilha {
    inicio: *mut c_void,
    opcoes: c_int,
    tamanho: usize,
}

extern "C" {
    pub(crate) fn sigaction(sinal: c_int, nova: *const Acao, antiga: *mut Acao) -> c_int;
    fn sigaltstack(nova: *const Pilha, antiga: *mut Pilha) -> c_int;
    static __executable_start: u8;
    static etext: u8;
}

/// Posição dos registradores salvos no `ucontext_t` do Linux x86-64.
const SALVOS: usize = 5;
/// Onde cada registrador geral, na ordem do processador, está na lista do Linux.
const ORDEM: [usize; 16] = [13, 14, 12, 11, 15, 10, 9, 8, 0, 1, 2, 3, 4, 5, 6, 7];
const RIP: usize = 16;
const BANDEIRAS: usize = 17;
const ERRO: usize = 19;
const VETOR: usize = 20;
const CR2: usize = 22;
const PONTO_FLUTUANTE: usize = 23;

extern "C" fn sinal(_: c_int, _: *mut c_void, contexto: *mut c_void) {
    // SAFETY: o sistema entrega um `ucontext_t` válido, com os registradores nesta posição.
    let salvos = unsafe { std::slice::from_raw_parts_mut(contexto.cast::<u64>().add(SALVOS), 24) };
    let rip = salvos[RIP];
    let nosso = (&raw const __executable_start as u64)..(&raw const etext as u64);
    let falta = Falta {
        vetor: salvos[VETOR],
        detalhe: salvos[ERRO],
        endereco: salvos[CR2],
        nossa: nosso.contains(&rip),
    };
    // SAFETY: o ponteiro vem do sistema e aponta para a área do `fxsave`, de 512 bytes.
    let flutuante = unsafe { *(salvos[PONTO_FLUTUANTE] as *const [u8; 512]) };
    let estado = Estado {
        gerais: ORDEM.map(|i| salvos[i]),
        rip,
        bandeiras: salvos[BANDEIRAS] as u32,
        flutuante,
    };
    let Some(tratador) = TRATADOR.get() else {
        crate::encerrar(127);
    };
    let [funcao, pilha, a, b] = tratador(&falta, &estado);
    salvos[RIP] = funcao;
    salvos[ORDEM[4]] = pilha;
    salvos[ORDEM[1]] = a;
    salvos[ORDEM[2]] = b;
    // Sem passo a passo e com a direção de cópia normal, como manda o padrão de chamada.
    salvos[BANDEIRAS] &= !0x500;
}

/// Passa a receber as faltas de todas as threads.
pub fn capturar(tratador: Tratador) {
    const COM_DADOS: c_int = 4;
    const PILHA_PROPRIA: c_int = 0x0800_0000;
    const SEM_BLOQUEAR: c_int = 0x4000_0000;
    let _ = TRATADOR.set(tratador);
    let acao = Acao {
        tratador: sinal as *const () as usize,
        mascara: [0; 16],
        opcoes: COM_DADOS | PILHA_PROPRIA | SEM_BLOQUEAR,
        restaurador: 0,
    };
    // Instrução inválida, parada, barramento, aritmética e acesso à memória.
    for s in [4, 5, 7, 8, 11] {
        // SAFETY: a estrutura tem o formato da biblioteca C e o tratador dura para sempre.
        unsafe { sigaction(s, &acao, std::ptr::null_mut()) };
    }
}

/// Pilha separada para os sinais desta thread, para tratar o estouro da pilha normal.
/// Precisa durar tanto quanto a thread.
pub fn pilha_de_sinais() -> Option<Memoria> {
    let memoria = Memoria::reservar(None, 16 * PAGINA)?;
    let pilha = Pilha {
        inicio: memoria.endereco() as *mut c_void,
        opcoes: 0,
        tamanho: 16 * PAGINA,
    };
    // SAFETY: a região é nova e quem chama a mantém até o fim da thread.
    let r = unsafe { sigaltstack(&pilha, std::ptr::null_mut()) };
    (r == 0).then_some(memoria)
}

/// Solta a pilha de sinais desta thread, antes de devolver a memória dela.
pub fn soltar_pilha_de_sinais() {
    const DESLIGADA: c_int = 2;
    let pilha = Pilha {
        inicio: std::ptr::null_mut(),
        opcoes: DESLIGADA,
        tamanho: 0,
    };
    // SAFETY: só desliga; fora de um sinal isso sempre é permitido.
    unsafe { sigaltstack(&pilha, std::ptr::null_mut()) };
}
