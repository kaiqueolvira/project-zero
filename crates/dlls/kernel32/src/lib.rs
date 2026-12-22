//! Nossa implementação de `kernel32`, pelo comportamento documentado e observado.
//! Requisitos R8 a R11 em `specs/N01/SPEC.md`.
#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use basculante_plataforma::{gravar, Falha, Padrao};
use std::cell::Cell;

const VERDADEIRO: i32 = 1;
const FALSO: i32 = 0;
const HANDLE_INVALIDO: usize = usize::MAX;

const ERRO_HANDLE_INVALIDO: u32 = 6;
const ERRO_FALHA_GERAL: u32 = 31;
const ERRO_PARAMETRO_INVALIDO: u32 = 87;
const ERRO_DISCO_CHEIO: u32 = 112;
const ERRO_CANAL_FECHANDO: u32 = 232;
const ERRO_ACESSO_A_MEMORIA: u32 = 998;

thread_local! {
    static ULTIMO_ERRO: Cell<u32> = const { Cell::new(0) };
}

/// Valores nossos, sem significado para o programa. Zero nunca é usado.
const PADROES: [(u32, usize, Padrao); 3] = [
    (-10i32 as u32, 0x10, Padrao::Entrada),
    (-11i32 as u32, 0x14, Padrao::Saida),
    (-12i32 as u32, 0x18, Padrao::Erro),
];

/// Endereço da função com este nome, se já existir.
pub fn procurar(nome: &[u8]) -> Option<usize> {
    Some(match nome {
        b"ExitProcess" => exit_process as *const () as usize,
        b"GetLastError" => get_last_error as *const () as usize,
        b"GetStdHandle" => get_std_handle as *const () as usize,
        b"SetLastError" => set_last_error as *const () as usize,
        b"WriteFile" => write_file as *const () as usize,
        _ => return None,
    })
}

extern "win64" fn exit_process(codigo: u32) -> ! {
    std::process::exit(codigo as i32)
}

extern "win64" fn get_last_error() -> u32 {
    ULTIMO_ERRO.get()
}

extern "win64" fn set_last_error(erro: u32) {
    ULTIMO_ERRO.set(erro);
}

extern "win64" fn get_std_handle(qual: u32) -> usize {
    match PADROES.iter().find(|p| p.0 == qual) {
        Some(p) => p.1,
        None => {
            set_last_error(ERRO_HANDLE_INVALIDO);
            HANDLE_INVALIDO
        }
    }
}

/// # Safety
/// `gravados` precisa ser nulo ou apontar para 4 bytes graváveis, como no Windows.
unsafe extern "win64" fn write_file(
    handle: usize,
    dados: *const u8,
    tamanho: u32,
    gravados: *mut u32,
    sobreposto: usize,
) -> i32 {
    let informar = |n: usize| {
        if !gravados.is_null() {
            // SAFETY: não é nulo, e quem chama garante que é gravável.
            unsafe { gravados.write_unaligned(n as u32) };
        }
    };
    informar(0);
    let resultado = match PADROES.iter().find(|p| p.1 == handle) {
        _ if sobreposto != 0 => Err((0, ERRO_PARAMETRO_INVALIDO)),
        None => Err((0, ERRO_HANDLE_INVALIDO)),
        Some(p) => gravar(p.2, dados, tamanho as usize).map_err(|(n, f)| (n, traduzir(f))),
    };
    match resultado {
        Ok(()) => {
            informar(tamanho as usize);
            VERDADEIRO
        }
        Err((feito, erro)) => {
            informar(feito);
            set_last_error(erro);
            FALSO
        }
    }
}

fn traduzir(falha: Falha) -> u32 {
    match falha {
        Falha::DescritorInvalido => ERRO_HANDLE_INVALIDO,
        Falha::MemoriaInvalida => ERRO_ACESSO_A_MEMORIA,
        Falha::SemEspaco => ERRO_DISCO_CHEIO,
        Falha::CanalFechado => ERRO_CANAL_FECHANDO,
        Falha::Outra => ERRO_FALHA_GERAL,
    }
}
