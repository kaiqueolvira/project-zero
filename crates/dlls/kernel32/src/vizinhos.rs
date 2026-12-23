//! Ler e gravar memória com conferência, e quanta memória há. Requisitos em `specs/A03/SPEC.md`.

use crate::excecoes::{com_excecao, Pedido};
use crate::memoria::{
    entregar, gravar_por_cima, proprio, ruim, CONSULTAR, GRAVAR, LER, MAIOR_ENDERECO, MEXER,
};
use crate::*;
use basculante_plataforma::{paginas, PAGINA};

/// Se o trecho passa do que um programa pode usar.
fn passa_do_fim(endereco: usize, tamanho: usize) -> bool {
    endereco
        .checked_add(tamanho)
        .is_none_or(|f| f > MAIOR_ENDERECO + 1)
}

/// # Safety
/// `lidos` precisa ser nulo ou gravável. O programa responde pelo efeito no destino.
pub unsafe extern "win64" fn read_process_memory(
    processo: usize,
    de: usize,
    para: usize,
    tamanho: usize,
    lidos: *mut usize,
) -> i32 {
    let r = if passa_do_fim(de, tamanho) || passa_do_fim(para, tamanho) {
        Err(ERRO_ACESSO_A_MEMORIA)
    } else {
        proprio(processo, LER).and_then(|()| {
            // SAFETY: garantido por quem chama; o sistema confere os endereços.
            let copiou = unsafe { paginas::copiar(de, para, tamanho) };
            copiou.then_some(()).ok_or(ERRO_COPIA_PARCIAL)
        })
    };
    if !lidos.is_null() {
        // SAFETY: não é nulo, e quem chama garante que é gravável.
        unsafe { lidos.write_unaligned(if r.is_ok() { tamanho } else { 0 }) };
    }
    verdade(r)
}

/// # Safety
/// `gravados` precisa ser nulo ou gravável. O programa responde pelo efeito no destino.
pub unsafe extern "win64" fn write_process_memory(
    processo: usize,
    para: usize,
    de: usize,
    tamanho: usize,
    gravados: *mut usize,
) -> i32 {
    let r = proprio(processo, MEXER | GRAVAR);
    // Medido: quem pode mexer e consultar fica sabendo que a página não aceita, mesmo sem poder gravar.
    if let Err(e) = r.or_else(|_| proprio(processo, MEXER | CONSULTAR)) {
        return falhar(e, FALSO);
    }
    if passa_do_fim(para, tamanho) || tamanho > 0 && ruim(para, 1, false) && ruim(para, 1, true) {
        return falhar(ERRO_ACESSO_A_MEMORIA, FALSO);
    }
    if let Err(e) = r {
        let e = if ruim(para, 1, true) {
            ERRO_ACESSO_A_MEMORIA
        } else {
            e
        };
        return falhar(e, FALSO);
    }
    // SAFETY: garantido por quem chama.
    let feito = unsafe { gravar_por_cima(para, de, tamanho) };
    if feito == 0 && tamanho > 0 && !ruim(de, 1, false) {
        return falhar(ERRO_ACESSO_A_MEMORIA, FALSO);
    }
    if !gravados.is_null() {
        // SAFETY: não é nulo, e quem chama garante que é gravável.
        unsafe { gravados.write_unaligned(feito) };
    }
    verdade((feito == tamanho).then_some(()).ok_or(ERRO_COPIA_PARCIAL))
}

pub extern "win64" fn is_bad_read_ptr(endereco: usize, tamanho: usize) -> i32 {
    ruim(endereco, tamanho, false).into()
}

pub extern "win64" fn is_bad_write_ptr(endereco: usize, tamanho: usize) -> i32 {
    ruim(endereco, tamanho, true).into()
}

pub extern "win64" fn is_bad_code_ptr(endereco: usize) -> i32 {
    ruim(endereco, 1, false).into()
}

/// Anda até o fim do texto ou até `maximo` letras de `letra` bytes.
fn texto_ruim(endereco: usize, maximo: usize, letra: usize) -> bool {
    let mut onde = endereco;
    for _ in 0..maximo {
        // Conferir uma vez por página basta.
        let nova = onde == endereco || onde % PAGINA < letra;
        if nova && ruim(onde, letra, false) {
            return true;
        }
        // SAFETY: o trecho acabou de ser conferido.
        let zero = (0..letra).all(|i| unsafe { *((onde + i) as *const u8) } == 0);
        if zero {
            return false;
        }
        onde = onde.wrapping_add(letra);
    }
    false
}

pub extern "win64" fn is_bad_string_ptr_a(texto: usize, maximo: usize) -> i32 {
    texto_ruim(texto, maximo, 1).into()
}

pub extern "win64" fn is_bad_string_ptr_w(texto: usize, maximo: usize) -> i32 {
    texto_ruim(texto, maximo, 2).into()
}

/// `MEMORYSTATUSEX`, no formato documentado.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Situacao {
    tamanho: u32,
    uso: u32,
    total: u64,
    livre: u64,
    total_com_troca: u64,
    livre_com_troca: u64,
    total_do_processo: u64,
    livre_do_processo: u64,
    livre_estendida: u64,
}

com_excecao! { global_memory_status_ex => situacao, }

/// # Safety
/// `s` precisa ser o endereço que o programa passou.
unsafe extern "win64" fn situacao(
    s: *mut Situacao,
    _: usize,
    _: usize,
    _: usize,
    pedido: &mut Pedido,
) -> i32 {
    let mut tamanho = 0u32;
    // SAFETY: o sistema confere o endereço de origem.
    if !unsafe { paginas::copiar(s as usize, &raw mut tamanho as usize, 4) } {
        *pedido = Pedido::acesso(s as usize);
        return FALSO;
    }
    if tamanho as usize != size_of::<Situacao>() {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    let q = paginas::quantidades();
    let total_do_processo = (MAIOR_ENDERECO + 1 - 0x1_0000) as u64;
    let nova = Situacao {
        tamanho,
        uso: ((q.total - q.livre) * 100 / q.total.max(1)) as u32,
        total: q.total,
        livre: q.livre,
        total_com_troca: q.total + q.troca,
        livre_com_troca: q.livre + q.troca_livre,
        total_do_processo,
        livre_do_processo: total_do_processo.saturating_sub(paginas::espaco_usado()),
        livre_estendida: 0,
    };
    // SAFETY: o endereço é do programa e o sistema o confere.
    if !unsafe { entregar(s, &nova) } {
        return falhar(ERRO_ACESSO_A_MEMORIA, FALSO);
    }
    VERDADEIRO
}

pub extern "win64" fn get_large_page_minimum() -> usize {
    0x20_0000
}

/// O hospedeiro só conta o que sobra depois da parte dele: arredonda para o gigabyte seguinte.
///
/// # Safety
/// `kb` precisa ser nulo ou gravável.
pub unsafe extern "win64" fn get_physically_installed_memory(kb: *mut u64) -> i32 {
    const GIGA: u64 = 1 << 30;
    if kb.is_null() {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    }
    let total = paginas::quantidades().total.next_multiple_of(GIGA);
    // SAFETY: não é nulo, e quem chama garante que é gravável.
    unsafe { kb.write_unaligned(total / 1024) };
    // Medido: anota erro zero.
    falhar(0, VERDADEIRO)
}
