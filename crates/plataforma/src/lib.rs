//! Única camada que fala com o sistema hospedeiro. Hoje, Linux; depois, o nosso kernel.
//!
//! Nada acima daqui pode chamar o hospedeiro direto.
#![cfg(target_os = "linux")]

pub mod arquivos;
pub mod espera;
pub mod faltas;
pub mod processos;

use std::ffi::{c_int, c_long, c_void};

pub const PAGINA: usize = 4096;

extern "C" {
    fn mmap(
        onde: *mut c_void,
        tamanho: usize,
        prot: c_int,
        opcoes: c_int,
        fd: c_int,
        pos: c_long,
    ) -> *mut c_void;
    fn mprotect(onde: *mut c_void, tamanho: usize, prot: c_int) -> c_int;
    fn munmap(onde: *mut c_void, tamanho: usize) -> c_int;
    fn syscall(numero: c_long, ...) -> c_long;
    fn pthread_self() -> *mut c_void;
    fn pthread_getattr_np(thread: *mut c_void, atributos: *mut c_void) -> c_int;
    fn pthread_attr_getstack(
        atributos: *const c_void,
        inicio: *mut *mut c_void,
        tamanho: *mut usize,
    ) -> c_int;
    fn pthread_attr_destroy(atributos: *mut c_void) -> c_int;
}

/// Falhas do hospedeiro, sem expor os números dele.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Falha {
    DescritorInvalido,
    MemoriaInvalida,
    SemEspaco,
    CanalFechado,
    NaoAchado,
    JaExiste,
    Negado,
    NaoEPasta,
    EPasta,
    NaoVazia,
    OutroVolume,
    NomeLongo,
    Invalido,
    Outra,
}

fn ultima_falha() -> Falha {
    std::io::Error::last_os_error().into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Permissao {
    pub ler: bool,
    pub gravar: bool,
    pub executar: bool,
}

/// Região de memória zerada, devolvida ao sistema quando descartada.
#[derive(Debug)]
pub struct Memoria {
    inicio: *mut u8,
    tamanho: usize,
}

impl Memoria {
    /// Reserva para leitura e gravação. Só fica em `onde` se o lugar estiver livre.
    pub fn reservar(onde: Option<usize>, tamanho: usize) -> Option<Self> {
        const LER_GRAVAR: c_int = 1 | 2;
        const PRIVADA_ANONIMA: c_int = 0x02 | 0x20;
        const EXATA_SEM_SUBSTITUIR: c_int = 0x10_0000;
        let opcoes = PRIVADA_ANONIMA
            | if onde.is_some() {
                EXATA_SEM_SUBSTITUIR
            } else {
                0
            };
        let pedido = onde.unwrap_or(0) as *mut c_void;
        // SAFETY: pede páginas novas; a opção usada nunca substitui um mapeamento existente.
        let inicio = unsafe { mmap(pedido, tamanho, LER_GRAVAR, opcoes, -1, 0) };
        if inicio as isize == -1 {
            return None;
        }
        let memoria = Self {
            inicio: inicio.cast(),
            tamanho,
        };
        // Sistemas antigos tratam o endereço só como sugestão.
        (onde.is_none() || onde == Some(memoria.endereco())).then_some(memoria)
    }

    pub fn endereco(&self) -> usize {
        self.inicio as usize
    }

    /// Conteúdo gravável. Não usar depois de `proteger`.
    pub fn bytes(&mut self) -> &mut [u8] {
        // SAFETY: a região é nossa, zerada, do tamanho dado, e `&mut self` garante acesso único.
        unsafe { std::slice::from_raw_parts_mut(self.inicio, self.tamanho) }
    }

    /// Troca a permissão das páginas inteiras que cobrem o trecho.
    pub fn proteger(&self, posicao: usize, tamanho: usize, p: Permissao) -> Result<(), Falha> {
        let fim = posicao.checked_add(tamanho).filter(|f| *f <= self.tamanho);
        if fim.is_none() || !posicao.is_multiple_of(PAGINA) {
            return Err(Falha::MemoriaInvalida);
        }
        // SAFETY: o trecho foi conferido e está todo dentro da nossa região.
        unsafe { proteger(self.endereco() + posicao, tamanho, p) }
    }
}

impl Drop for Memoria {
    fn drop(&mut self) {
        // SAFETY: a região veio de `mmap` com este tamanho e ninguém mais a possui.
        unsafe { munmap(self.inicio.cast(), self.tamanho) };
    }
}

/// Entrada, saída e erro do processo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Padrao {
    Entrada = 0,
    Saida = 1,
    Erro = 2,
}

/// Troca a permissão das páginas inteiras que cobrem o trecho.
///
/// # Safety
/// O trecho precisa ser de quem chama, e nenhuma referência ativa pode depender da permissão antiga.
pub unsafe fn proteger(endereco: usize, tamanho: usize, p: Permissao) -> Result<(), Falha> {
    let prot = c_int::from(p.ler) | c_int::from(p.gravar) << 1 | c_int::from(p.executar) << 2;
    // SAFETY: garantido por quem chama.
    if unsafe { mprotect(endereco as *mut c_void, tamanho, prot) } == 0 {
        Ok(())
    } else {
        Err(ultima_falha())
    }
}

/// Encerra o processo na hora, com todas as threads.
pub fn encerrar(codigo: u32) -> ! {
    processos::anotar_fim(codigo);
    extern "C" {
        fn _exit(codigo: c_int) -> !;
    }
    // SAFETY: não devolve o controle; nada mais é executado.
    unsafe { _exit(codigo as c_int) }
}

pub fn id_da_thread() -> u32 {
    const GETTID: c_long = 186;
    // SAFETY: a chamada não recebe nada e nunca falha.
    unsafe { syscall(GETTID) as u32 }
}

/// Aponta o registrador GS desta thread, que programas Win64 usam para achar seus dados.
///
/// # Safety
/// `endereco` precisa continuar válido até o fim da thread.
pub unsafe fn definir_gs(endereco: usize) -> Result<(), Falha> {
    const ARCH_PRCTL: c_long = 158;
    const DEFINIR_GS: c_long = 0x1001;
    // SAFETY: no Linux x86-64 nada além do programa carregado usa o GS.
    if unsafe { syscall(ARCH_PRCTL, DEFINIR_GS, endereco) } == 0 {
        Ok(())
    } else {
        Err(ultima_falha())
    }
}

/// Menor endereço e fim da pilha desta thread.
pub fn limites_da_pilha() -> Option<(usize, usize)> {
    // Maior que o `pthread_attr_t` de 56 bytes do x86-64.
    let mut atributos = [0u64; 16];
    let a = atributos.as_mut_ptr().cast();
    let (mut inicio, mut tamanho) = (std::ptr::null_mut(), 0usize);
    // SAFETY: os três ponteiros são de variáveis locais; os atributos só são lidos se preenchidos.
    unsafe {
        if pthread_getattr_np(pthread_self(), a) != 0 {
            return None;
        }
        let r = pthread_attr_getstack(a, &mut inicio, &mut tamanho);
        pthread_attr_destroy(a);
        (r == 0).then_some((inicio as usize, inicio as usize + tamanho))
    }
}
