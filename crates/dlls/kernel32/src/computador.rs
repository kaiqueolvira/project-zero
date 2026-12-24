//! Nome do computador. Requisitos em `specs/U06/SPEC.md`, R39 a R41.

use crate::ambiente::entregar;
use crate::*;

const ERRO_NAO_COUBE: u32 = 111;
const ERRO_HA_MAIS: u32 = 234;

/// Nome e domínio, como o hospedeiro os conhece.
fn nome_e_dominio() -> (String, String) {
    let nome = basculante_plataforma::nome_do_computador();
    match nome.split_once('.') {
        Some((n, d)) => (n.into(), d.into()),
        None => (nome, String::new()),
    }
}

/// O nome antigo: até 15 letras, em maiúsculas.
fn antigo() -> String {
    let nome = nome_e_dominio().0.to_uppercase();
    nome.chars().take(15).collect()
}

/// # Safety
/// `cabe` precisa apontar para um número; `para`, ser nulo ou ter esse tanto de itens graváveis.
unsafe fn copiar<T: Copy + Default>(texto: Vec<T>, para: *mut T, cabe: *mut u32, erro: u32) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        let n = cabe.read_unaligned();
        if texto.len() > n as usize {
            cabe.write_unaligned(texto.len() as u32);
            return falhar(erro, FALSO);
        }
        cabe.write_unaligned(entregar(&texto, para, n))
    }
    VERDADEIRO
}

fn largo(t: &str) -> Vec<u16> {
    t.encode_utf16().chain([0]).collect()
}
fn curto(t: &str) -> Vec<u8> {
    [t.as_bytes(), &[0]].concat()
}

/// # Safety
/// `cabe` precisa apontar para um número; `para`, ser nulo ou ter esse tanto de itens graváveis.
pub unsafe extern "win64" fn get_computer_name_w(para: *mut u16, cabe: *mut u32) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { copiar(largo(&antigo()), para, cabe, ERRO_NAO_COUBE) }
}

/// # Safety
/// `cabe` precisa apontar para um número; `para`, ser nulo ou ter esse tanto de itens graváveis.
pub unsafe extern "win64" fn get_computer_name_a(para: *mut u8, cabe: *mut u32) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { copiar(curto(&antigo()), para, cabe, ERRO_NAO_COUBE) }
}

const COMPLETO: u32 = 3;

/// O nome pedido. Os quatro últimos tipos são os da máquina, que aqui são os mesmos.
///
/// # Safety
/// `cabe` precisa ser nulo ou apontar para um número.
unsafe fn escolher(tipo: u32, sem_destino: bool, cabe: *mut u32) -> Option<String> {
    // SAFETY: garantido por quem chama.
    if tipo > 7 || cabe.is_null() || sem_destino && unsafe { cabe.read_unaligned() } > 0 {
        return None;
    }
    let (nome, dominio) = nome_e_dominio();
    Some(match tipo % 4 {
        0 => antigo(),
        1 => nome,
        2 => dominio,
        _ if dominio.is_empty() => nome,
        _ => format!("{nome}.{dominio}"),
    })
}

/// # Safety
/// `cabe` precisa ser nulo ou apontar para um número; `para`, ser nulo ou ter esse tanto de itens
/// graváveis.
pub unsafe extern "win64" fn get_computer_name_ex_w(
    tipo: u32,
    para: *mut u16,
    cabe: *mut u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        let Some(nome) = escolher(tipo, para.is_null(), cabe) else {
            // Observado: um tipo negativo apaga o destino, e um grande demais não.
            if tipo as i32 <= -1 && !cabe.is_null() && cabe.read_unaligned() > 0 && !para.is_null()
            {
                para.write_unaligned(0)
            }
            return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
        };
        let n = cabe.read_unaligned();
        // Observado: o nome completo pede lugar para o ponto mesmo sem domínio.
        let sobra = (tipo % 4 == COMPLETO && !nome.contains('.')) as u32;
        let texto = largo(&nome);
        let precisa = texto.len() as u32 + sobra;
        if n < precisa {
            if n + 1 == precisa && sobra == 1 {
                // Observado: o nome e o ponto ficam, sem o zero.
                let com_ponto = largo(&format!("{nome}."));
                para.copy_from_nonoverlapping(com_ponto.as_ptr(), n as usize)
            } else if n > 0 && !tipo.is_multiple_of(4) {
                para.write_unaligned(0)
            }
            cabe.write_unaligned(precisa);
            return falhar(ERRO_HA_MAIS, FALSO);
        }
        copiar(texto, para, cabe, ERRO_HA_MAIS)
    }
}

/// # Safety
/// `cabe` precisa ser nulo ou apontar para um número; `para`, ser nulo ou ter esse tanto de itens
/// graváveis.
pub unsafe extern "win64" fn get_computer_name_ex_a(
    tipo: u32,
    para: *mut u8,
    cabe: *mut u32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    match unsafe { escolher(tipo, para.is_null(), cabe) } {
        // SAFETY: garantido por quem chama.
        Some(nome) => unsafe { copiar(curto(&nome), para, cabe, ERRO_HA_MAIS) },
        None => falhar(ERRO_PARAMETRO_INVALIDO, FALSO),
    }
}
