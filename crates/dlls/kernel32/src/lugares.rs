//! Lugares do mundo e o nome das línguas nas informações de versão. Requisitos em `specs/A06/SPEC.md`.

use crate::idiomas::{da_pessoa, do_codigo, entregar_em_bytes};
use crate::linguas::tela;
use crate::moldes::Letra;
use crate::texto::tamanho;
use crate::*;
use basculante_formatos::nls::idiomas::{idiomas, Tela};
use basculante_formatos::nls::lugares::{self, Lugar, Tipo};

const TODOS: u32 = 0;
const REGIOES: u32 = 14;
const NACOES: u32 = 16;
const MUNDO: u32 = 39070;

/// O lugar em que a pessoa vive: o do idioma dela.
fn da_pessoa_agora() -> u32 {
    const LUGAR: u32 = 0x5b;
    let numero = idiomas().do_nome(da_pessoa()).numero(LUGAR);
    numero.unwrap_or(MUNDO)
}

fn da_classe(classe: u32) -> Option<fn(Tipo) -> bool> {
    Some(match classe {
        TODOS => |_| true,
        REGIOES => |t| t == Tipo::Regiao,
        NACOES => |t| t == Tipo::Nacao,
        _ => return None,
    })
}

/// Medido: a versão de bytes só estranha um tamanho negativo na hora de escrever.
fn ha_lugar<T: Letra>(para: *mut T, cabe: i32) -> bool {
    cabe == 0 || !para.is_null() && (cabe > 0 || T::EM_BYTES)
}

/// # Safety
/// `para` com `cabe` letras.
unsafe fn informar<T: Letra>(
    lugar: Option<&Lugar>,
    tipo: u32,
    para: *mut T,
    cabe: i32,
    dado: impl FnOnce(&Lugar) -> Option<Vec<u16>>,
) -> i32 {
    let Some(lugar) = lugar.filter(|_| ha_lugar(para, cabe)) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    // Medido: aqui a resposta é zero, mas não há erro.
    let calado = matches!(tipo, lugares::FUSOS | lugares::LINGUAS_OFICIAIS)
        || tipo == lugares::NUMERO && lugar.tipo == Tipo::Regiao;
    if calado {
        return 0;
    }
    let Some(mut texto) = dado(lugar) else {
        return falhar(ERRO_OPCOES_INVALIDAS, 0);
    };
    texto.push(0);
    if cabe < 0 {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    // SAFETY: garantido por quem chama.
    unsafe { T::dar(&texto, 0, para, cabe) }
}

/// # Safety
/// `para` com `cabe` letras.
unsafe fn do_numero<T: Letra>(numero: i32, tipo: u32, para: *mut T, cabe: i32, lingua: u16) -> i32 {
    const SIGLA_DA_LINGUA: u32 = 0x59;
    let codigo = match lingua {
        0 => idiomas::codigo_da_pessoa(),
        1..0x400 => u32::from(lingua) | 0x400,
        _ => u32::from(lingua),
    };
    let idioma = do_codigo(u32::from(lingua), true);
    // Medido: o lugar -1 é o de quem não escolheu nenhum. Não tem dados, mas não é erro.
    if numero == -1 && idioma.is_some() && ha_lugar(para, cabe) {
        return 0;
    }
    let lugar = lugares::do_numero(numero as u32).filter(|_| idioma.is_some());
    let dado = |l: &Lugar| match tipo {
        lugares::IDIOMA_COM_LUGAR => {
            let mut texto = idioma?.dado(SIGLA_DA_LINGUA, false, Tela::Ingles)?;
            let sigla = String::from_utf16_lossy(&l.dado(4, Tela::Ingles)?);
            texto.extend(format!("-{}", sigla.to_ascii_lowercase()).encode_utf16());
            Some(texto)
        }
        lugares::CODIGO_DO_IDIOMA => Some(format!("{codigo:08X}").encode_utf16().collect()),
        _ => l.dado(tipo, tela()),
    };
    // SAFETY: garantido por quem chama.
    unsafe { informar(lugar, tipo, para, cabe, dado) }
}

/// # Safety
/// `para` com `cabe` letras.
pub unsafe extern "win64" fn get_geo_info_w(
    numero: i32,
    tipo: u32,
    para: *mut u16,
    cabe: i32,
    lingua: u16,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { do_numero(numero, tipo, para, cabe, lingua) }
}

/// # Safety
/// `para` com `cabe` bytes.
pub unsafe extern "win64" fn get_geo_info_a(
    numero: i32,
    tipo: u32,
    para: *mut u8,
    cabe: i32,
    lingua: u16,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { do_numero(numero, tipo, para, cabe, lingua) }
}

/// # Safety
/// `nome` nulo ou terminado em zero; `para` com `cabe` letras.
pub unsafe extern "win64" fn get_geo_info_ex(
    nome: *const u16,
    tipo: u32,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    let lugar = if nome.is_null() {
        None
    } else {
        // SAFETY: garantido por quem chama.
        let nome = unsafe { std::slice::from_raw_parts(nome, tamanho(nome)) };
        lugares::do_nome(&String::from_utf16_lossy(nome))
    };
    let dado = |l: &Lugar| match tipo {
        lugares::NUMERO => None,
        lugares::PAI => l.nome_do_pai(),
        _ => l.dado(tipo, tela()),
    };
    if tipo == lugares::NUMERO && lugar.is_some() && ha_lugar(para, cabe) {
        return falhar(ERRO_OPCOES_INVALIDAS, 0);
    }
    // SAFETY: garantido por quem chama.
    unsafe { informar(lugar, tipo, para, cabe, dado) }
}

/// # Safety
/// `aviso` nulo ou como documentado.
pub unsafe extern "win64" fn enum_system_geo_id(
    classe: u32,
    pai: i32,
    aviso: Option<unsafe extern "win64" fn(i32) -> i32>,
) -> i32 {
    let Some(aviso) = aviso else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    let Some(serve) = da_classe(classe) else {
        return falhar(ERRO_OPCOES_INVALIDAS, FALSO);
    };
    let seus = lugares::listados().filter(|l| serve(l.tipo));
    for l in seus.filter(|l| pai == 0 || l.e_filho_de(pai as u32)) {
        // SAFETY: a função é garantida por quem chama.
        if unsafe { aviso(l.numero as i32) } == FALSO {
            break;
        }
    }
    VERDADEIRO
}

/// # Safety
/// `aviso` nulo ou como documentado.
pub unsafe extern "win64" fn enum_system_geo_names(
    classe: u32,
    aviso: Option<unsafe extern "win64" fn(*const u16, isize) -> i32>,
    extra: isize,
) -> i32 {
    let Some(aviso) = aviso else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    let Some(serve) = da_classe(classe) else {
        return falhar(ERRO_OPCOES_INVALIDAS, FALSO);
    };
    for nome in lugares::nomes(serve) {
        let nome: Vec<u16> = nome.encode_utf16().chain([0]).collect();
        // SAFETY: a função é garantida por quem chama.
        if unsafe { aviso(nome.as_ptr(), extra) } == FALSO {
            break;
        }
    }
    VERDADEIRO
}

pub extern "win64" fn get_user_geo_id(classe: u32) -> i32 {
    match classe {
        NACOES => da_pessoa_agora() as i32,
        REGIOES => MUNDO as i32,
        _ => -1,
    }
}

/// # Safety
/// `para` com `cabe` letras.
pub unsafe extern "win64" fn get_user_default_geo_name(para: *mut u16, cabe: i32) -> i32 {
    let lugar = lugares::do_numero(da_pessoa_agora());
    let dado = |l: &Lugar| l.dado(lugares::NOME, Tela::Ingles);
    // SAFETY: garantido por quem chama.
    unsafe { informar(lugar, lugares::NOME, para, cabe, dado) }
}

/// O nome de uma língua, sem o zero.
fn nome_da_lingua(codigo: u32) -> Vec<u16> {
    const DA_PESSOA: u16 = 0x400;
    const NOME_NATIVO: u32 = 0x73;
    let codigo = codigo as u16;
    let largo = u32::from(codigo);
    if codigo != DA_PESSOA && codigo != 0 && (idiomas::e_da_pessoa(largo) || codigo == 0x1000) {
        let idioma = idiomas().do_nome(da_pessoa());
        return idioma
            .dado(NOME_NATIVO, false, Tela::Ingles)
            .unwrap_or_default();
    }
    lugares::lingua(codigo, tela())
}

/// Entrega o que couber, com o zero. Devolve o tamanho entregue, sem ele, e não falha.
///
/// # Safety
/// `para` nulo ou com `cabe` letras.
pub unsafe extern "win64" fn ver_language_name_w(codigo: u32, para: *mut u16, cabe: u32) -> u32 {
    let mut nome = nome_da_lingua(codigo);
    // Medido: com lugar só para o zero, nada é gravado.
    if para.is_null() || cabe < 2 {
        return 0;
    }
    nome.truncate(cabe as usize - 1);
    let n = nome.len();
    nome.push(0);
    // SAFETY: garantido por quem chama; não passa de `cabe`.
    unsafe { para.copy_from_nonoverlapping(nome.as_ptr(), n + 1) };
    n as u32
}

/// # Safety
/// `para` nulo ou com `cabe` bytes.
pub unsafe extern "win64" fn ver_language_name_a(codigo: u32, para: *mut u8, cabe: u32) -> u32 {
    if para.is_null() || cabe == 0 {
        return 0;
    }
    let nome = nome_da_lingua(codigo);
    let mut bytes = vec![0; nome.len() * 3];
    // SAFETY: cada letra dá no máximo três bytes.
    let n = unsafe { entregar_em_bytes(0, &nome, bytes.as_mut_ptr(), bytes.len() as i32) };
    bytes.truncate((n as usize).min(cabe as usize - 1));
    let n = bytes.len();
    bytes.push(0);
    // SAFETY: garantido por quem chama; não passa de `cabe`.
    unsafe { para.copy_from_nonoverlapping(bytes.as_ptr(), n + 1) };
    n as u32
}
