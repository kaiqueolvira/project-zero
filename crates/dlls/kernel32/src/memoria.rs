//! Proteção das páginas do programa. A memória virtual completa fica para a parte A03.

use crate::*;
use basculante_plataforma::{proteger, Permissao, PAGINA};
use std::sync::{Mutex, MutexGuard};

const ERRO_ENDERECO_INVALIDO: u32 = 487;
const SEM_ACESSO: u32 = 1;

struct Paginas {
    base: usize,
    /// Proteção atual de cada página da imagem, com os números do Windows.
    protecoes: Vec<u32>,
}
/// Uma por módulo.
static PAGINAS: Mutex<Vec<Paginas>> = Mutex::new(Vec::new());

fn todas() -> MutexGuard<'static, Vec<Paginas>> {
    PAGINAS.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn incluir(base: usize, protecoes: Vec<u32>) {
    todas().push(Paginas { base, protecoes });
}

pub fn retirar(base: usize) {
    todas().retain(|p| p.base != base);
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
    let mut modulos = todas();
    let achado = modulos.iter_mut().find_map(|p| {
        let inicio = endereco.checked_sub(p.base)?;
        let faixa = inicio / PAGINA..inicio.checked_add(tamanho)?.div_ceil(PAGINA);
        let primeira = p.base + faixa.start * PAGINA;
        Some((primeira, p.protecoes.get_mut(faixa)?))
    });
    let Some((inicio, alvo)) = achado else {
        // SAFETY: não é nulo, e quem chama garante que é gravável.
        unsafe { antiga.write_unaligned(SEM_ACESSO) };
        return falhar(ERRO_ENDERECO_INVALIDO, FALSO);
    };
    let velha = alvo[0];
    // SAFETY: a faixa está dentro de uma imagem do programa, que só sai depois de `retirar`.
    if unsafe { proteger(inicio, alvo.len() * PAGINA, p) }.is_err() {
        return falhar(ERRO_ACESSO_A_MEMORIA, FALSO);
    }
    alvo.fill(nova);
    // SAFETY: não é nulo, e quem chama garante que é gravável.
    unsafe { antiga.write_unaligned(velha) };
    VERDADEIRO
}

/// Resposta de `VirtualQuery`, no formato documentado.
#[repr(C)]
#[derive(Default)]
pub struct Informacao {
    inicio: usize,
    dono: usize,
    protecao_original: u32,
    parte: u16,
    tamanho: usize,
    estado: u32,
    protecao: u32,
    tipo: u32,
}

const MENOR_ENDERECO: usize = 0x1_0000;
const MAIOR_ENDERECO: usize = 0x7fff_fffe_ffff;

fn consultar(endereco: usize) -> Option<Informacao> {
    const EM_USO: u32 = 0x1000;
    const LIVRE: u32 = 0x1_0000;
    const DE_IMAGEM: u32 = 0x100_0000;
    const PRIVADA: u32 = 0x2_0000;
    const ORIGINAL_DE_IMAGEM: u32 = 0x80;
    let inicio = endereco / PAGINA * PAGINA;
    let de_modulo = todas().iter().find_map(|m| {
        let resto = m
            .protecoes
            .get(endereco.checked_sub(m.base)? / PAGINA..)
            .filter(|r| !r.is_empty())?;
        let iguais = resto.iter().take_while(|p| **p == resto[0]).count();
        Some(Informacao {
            inicio,
            dono: m.base,
            protecao_original: ORIGINAL_DE_IMAGEM,
            tamanho: iguais * PAGINA,
            estado: EM_USO,
            protecao: resto[0],
            tipo: DE_IMAGEM,
            ..Default::default()
        })
    });
    if de_modulo.is_some() {
        return de_modulo;
    }
    // Provisório até a parte A03: fora dos módulos, vale o que o hospedeiro informa.
    let r = basculante_plataforma::regiao(endereco)?;
    let tamanho = r.fim.min(MAIOR_ENDERECO + 1).saturating_sub(inicio);
    let Some(p) = r.permissao else {
        return Some(Informacao {
            inicio,
            tamanho,
            estado: LIVRE,
            protecao: SEM_ACESSO,
            ..Default::default()
        });
    };
    let nivel = match (p.ler, p.gravar) {
        (_, true) => 4,
        (true, _) => 2,
        _ => 1,
    };
    let protecao = if p.executar { nivel << 4 } else { nivel };
    Some(Informacao {
        inicio,
        dono: r.inicio,
        protecao_original: protecao,
        tamanho,
        estado: EM_USO,
        protecao,
        tipo: PRIVADA,
        ..Default::default()
    })
}

/// # Safety
/// `saida` precisa ser nulo ou ter `cabe` bytes graváveis.
pub unsafe extern "win64" fn virtual_query(
    endereco: usize,
    saida: *mut Informacao,
    cabe: usize,
) -> usize {
    let tamanho = size_of::<Informacao>();
    if cabe < tamanho {
        return falhar(ERRO_TAMANHO_ERRADO, 0);
    }
    if endereco > MAIOR_ENDERECO {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    if saida.is_null() {
        return falhar(ERRO_ACESSO_A_MEMORIA, 0);
    }
    let Some(i) = consultar(endereco) else {
        return falhar(ERRO_FALHA_GERAL, 0);
    };
    // SAFETY: não é nulo, cabe, e quem chama garante que é gravável.
    unsafe { saida.write_unaligned(i) };
    tamanho
}

/// Resposta de `GetSystemInfo`, no formato documentado.
#[repr(C)]
pub struct Maquina {
    tipo: u16,
    reservado: u16,
    pagina: u32,
    menor: usize,
    maior: usize,
    mascara: u64,
    quantos: u32,
    modelo: u32,
    passo: u32,
    nivel: u16,
    revisao: u16,
}

/// Família do processador e modelo com revisão, da assinatura que a instrução `cpuid` devolve.
fn processador(assinatura: u32) -> (u16, u16) {
    let campo = |onde: u32, bits: u32| assinatura >> onde & ((1 << bits) - 1);
    let base = campo(8, 4);
    let familia = if base == 15 {
        base + campo(20, 8)
    } else {
        base
    };
    let mut modelo = campo(4, 4);
    if matches!(base, 6 | 15) {
        modelo |= campo(16, 4) << 4;
    }
    (familia as u16, (modelo << 8 | campo(0, 4)) as u16)
}

/// # Safety
/// `saida` precisa ser gravável.
pub unsafe extern "win64" fn get_system_info(saida: *mut Maquina) {
    const X86_64: u16 = 9;
    const MODELO_X86_64: u32 = 8664;
    // Um grupo de processadores tem no máximo 64.
    let quantos = basculante_plataforma::processadores().clamp(1, 64) as u32;
    let (nivel, revisao) = processador(std::arch::x86_64::__cpuid(1).eax);
    let m = Maquina {
        tipo: X86_64,
        reservado: 0,
        pagina: PAGINA as u32,
        menor: MENOR_ENDERECO,
        maior: MAIOR_ENDERECO,
        mascara: u64::MAX >> (64 - quantos),
        quantos,
        modelo: MODELO_X86_64,
        passo: 0x1_0000,
        nivel,
        revisao,
    };
    // SAFETY: garantido por quem chama.
    unsafe { saida.write_unaligned(m) };
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn familia_e_modelo() {
        assert_eq!(processador(0x000b_06a2), (6, 0xba02));
        assert_eq!(processador(0x00a2_0f12), (25, 0x2102));
        assert_eq!(size_of::<Informacao>(), 48);
        assert_eq!(size_of::<Maquina>(), 48);
    }
}
