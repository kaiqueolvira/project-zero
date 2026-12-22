//! Entrada, saída e erro padrão. Arquivos virão na parte A01 e o console na A04.

use crate::*;
use basculante_plataforma::{fechar, gravar, tipo, Falha, Padrao, Tipo};

const HANDLE_INVALIDO: usize = usize::MAX;

/// Valores nossos, sem significado para o programa. Zero nunca é usado.
const PADROES: [(u32, usize, Padrao); 3] = [
    (-10i32 as u32, 0x10, Padrao::Entrada),
    (-11i32 as u32, 0x14, Padrao::Saida),
    (-12i32 as u32, 0x18, Padrao::Erro),
];

fn canal(handle: usize) -> Option<Padrao> {
    PADROES.iter().find(|p| p.1 == handle).map(|p| p.2)
}

pub extern "win64" fn get_std_handle(qual: u32) -> usize {
    match PADROES.iter().find(|p| p.0 == qual) {
        Some(p) => p.1,
        None => falhar(ERRO_HANDLE_INVALIDO, HANDLE_INVALIDO),
    }
}

/// # Safety
/// `gravados` precisa ser nulo ou apontar para 4 bytes graváveis, como no Windows.
pub unsafe extern "win64" fn write_file(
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
    let resultado = match canal(handle) {
        _ if sobreposto != 0 => Err((0, ERRO_PARAMETRO_INVALIDO)),
        None => Err((0, ERRO_HANDLE_INVALIDO)),
        Some(p) => gravar(p, dados, tamanho as usize).map_err(|(n, f)| (n, traduzir(f))),
    };
    match resultado {
        Ok(()) => {
            informar(tamanho as usize);
            VERDADEIRO
        }
        Err((feito, erro)) => {
            informar(feito);
            falhar(erro, FALSO)
        }
    }
}

pub extern "win64" fn get_file_type(handle: usize) -> u32 {
    match canal(handle).map(tipo) {
        Some(Ok(Tipo::Arquivo)) => 1,
        Some(Ok(Tipo::Terminal)) => 2,
        Some(Ok(Tipo::Canal)) => 3,
        Some(Ok(Tipo::Outro)) => falhar(0, 0),
        Some(Err(f)) => falhar(traduzir(f), 0),
        None => falhar(ERRO_HANDLE_INVALIDO, 0),
    }
}

pub extern "win64" fn close_handle(handle: usize) -> i32 {
    match canal(handle).map(fechar) {
        Some(Ok(())) => VERDADEIRO,
        Some(Err(f)) => falhar(traduzir(f), FALSO),
        None => falhar(ERRO_HANDLE_INVALIDO, FALSO),
    }
}

/// Nenhum canal é console ainda: o programa cai no caminho de `WriteFile`.
pub extern "win64" fn get_console_mode(_: usize, _: *mut u32) -> i32 {
    falhar(ERRO_HANDLE_INVALIDO, FALSO)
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
