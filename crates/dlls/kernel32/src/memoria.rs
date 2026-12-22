//! Proteção das páginas do programa. A memória virtual completa fica para a parte A03.

use crate::*;
use basculante_plataforma::{proteger, Permissao, PAGINA};
use std::sync::Mutex;

const ERRO_ENDERECO_INVALIDO: u32 = 487;
const SEM_ACESSO: u32 = 1;

struct Paginas {
    base: usize,
    /// Proteção atual de cada página da imagem, com os números do Windows.
    protecoes: Vec<u32>,
}
static PAGINAS: Mutex<Paginas> = Mutex::new(Paginas {
    base: 0,
    protecoes: Vec::new(),
});

pub fn iniciar(base: usize, protecoes: Vec<u32>) {
    *PAGINAS.lock().unwrap_or_else(|e| e.into_inner()) = Paginas { base, protecoes };
}

/// 1 nada, 2 ler, 4 gravar, 8 gravar em cópia; de 0x10 a 0x80, o mesmo com execução.
fn permissao(protecao: u32) -> Option<Permissao> {
    let nivel = match protecao {
        1 | 2 | 4 | 8 => protecao,
        0x10 | 0x20 | 0x40 | 0x80 => protecao >> 4,
        _ => return None,
    };
    Some(Permissao {
        ler: nivel > 1,
        gravar: nivel > 2,
        executar: protecao >= 0x10,
    })
}

/// # Safety
/// `antiga` precisa ser nulo ou gravável. O programa responde pelo efeito nas próprias páginas.
pub unsafe extern "win64" fn virtual_protect(
    endereco: usize,
    tamanho: usize,
    nova: u32,
    antiga: *mut u32,
) -> i32 {
    if antiga.is_null() {
        return falhar(ERRO_ACESSO_A_MEMORIA, FALSO);
    }
    let Some(p) = permissao(nova).filter(|_| tamanho > 0) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    let mut paginas = PAGINAS.lock().unwrap_or_else(|e| e.into_inner());
    let base = paginas.base;
    let faixa = endereco
        .checked_sub(base)
        .and_then(|inicio| Some(inicio / PAGINA..inicio.checked_add(tamanho)?.div_ceil(PAGINA)));
    let Some(alvo) = faixa.clone().and_then(|f| paginas.protecoes.get_mut(f)) else {
        // SAFETY: não é nulo, e quem chama garante que é gravável.
        unsafe { antiga.write_unaligned(SEM_ACESSO) };
        return falhar(ERRO_ENDERECO_INVALIDO, FALSO);
    };
    let velha = alvo[0];
    let inicio = base + faixa.map_or(0, |f| f.start) * PAGINA;
    // SAFETY: a faixa está dentro da imagem, que é do programa e dura até o fim do processo.
    if unsafe { proteger(inicio, alvo.len() * PAGINA, p) }.is_err() {
        return falhar(ERRO_ACESSO_A_MEMORIA, FALSO);
    }
    alvo.fill(nova);
    // SAFETY: não é nulo, e quem chama garante que é gravável.
    unsafe { antiga.write_unaligned(velha) };
    VERDADEIRO
}
