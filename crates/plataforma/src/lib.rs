//! Única camada que fala com o sistema hospedeiro. Hoje, Linux; depois, o nosso kernel.
//!
//! Nada acima daqui pode chamar o hospedeiro direto.
#![cfg(target_os = "linux")]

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
    fn write(fd: c_int, dados: *const c_void, tamanho: usize) -> isize;
}

/// Falhas do hospedeiro, sem expor os números dele.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Falha {
    DescritorInvalido,
    MemoriaInvalida,
    SemEspaco,
    CanalFechado,
    Outra,
}

fn ultima_falha() -> Falha {
    match std::io::Error::last_os_error().raw_os_error() {
        Some(9) => Falha::DescritorInvalido,
        Some(14) => Falha::MemoriaInvalida,
        Some(28) => Falha::SemEspaco,
        Some(32) => Falha::CanalFechado,
        _ => Falha::Outra,
    }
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
        let prot = c_int::from(p.ler) | c_int::from(p.gravar) << 1 | c_int::from(p.executar) << 2;
        // SAFETY: o trecho foi conferido e está todo dentro da nossa região.
        let r = unsafe { mprotect(self.inicio.add(posicao).cast(), tamanho, prot) };
        if r == 0 {
            Ok(())
        } else {
            Err(ultima_falha())
        }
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

/// Grava tudo, ou devolve quanto gravou antes da falha.
///
/// O endereço vem do programa e pode ser inválido: nesse caso o sistema recusa a gravação.
pub fn gravar(destino: Padrao, dados: *const u8, tamanho: usize) -> Result<(), (usize, Falha)> {
    let mut feito = 0;
    while feito < tamanho {
        let resto = dados.wrapping_add(feito).cast();
        // SAFETY: o sistema confere o endereço e responde com erro; nada é lido por este código.
        let n = unsafe { write(destino as c_int, resto, tamanho - feito) };
        if n >= 0 {
            feito += n as usize;
        } else if std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted {
            return Err((feito, ultima_falha()));
        }
    }
    Ok(())
}
