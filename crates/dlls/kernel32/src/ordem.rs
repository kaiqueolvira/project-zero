//! Ordem dos textos: chave de ordenação, comparação, busca e versões das tabelas.

use crate::texto::{alargar_na_pagina, entrada, tamanho};
use crate::*;
use basculante_formatos::maiusculas::maiuscula;
use basculante_formatos::nls::ordem::{self, Onde, Ordem};
use std::ffi::c_void;

/// O idioma da pessoa, enquanto não houver onde escolher: inglês dos Estados Unidos.
const IDIOMA_DA_PESSOA: u32 = 0x409;
/// Versão das tabelas: a que o Windows 11 informa, já que os pesos são os mesmos.
const VERSAO: u32 = 0x6_0502;
/// Quantas ordens o Windows numera.
const MAIOR_ORDEM: u8 = 75;
/// Final comum do identificador de todas as ordens; o primeiro byte diz qual é.
const IDENTIFICADOR: [u8; 12] = [
    0xee, 0x57, 0x5c, 0x1e, 0, 0xb4, 0xd0, 0, 0x0b, 0xb1, 0xe1, 0x1e,
];

const CHAVE: u32 = 0x400;
const INVERTER_BYTES: u32 = 0x800;
const RESUMO: u32 = 0x4_0000;
const LETRAS_DO_IDIOMA: u32 = 0x800_0000;
/// Aceita e sem efeito aqui: usar a página de código do sistema.
const PAGINA_DO_SISTEMA: u32 = 0x4000_0000;
const DA_BUSCA: u32 = ordem::IGNORAR_CAIXA
    | ordem::IGNORAR_ACENTOS
    | ordem::IGNORAR_SIMBOLOS
    | ordem::IGNORAR_CAIXA_DO_IDIOMA
    | ordem::IGNORAR_ACENTOS_DO_IDIOMA
    | ordem::IGNORAR_KANA
    | ordem::IGNORAR_LARGURA
    | LETRAS_DO_IDIOMA;
const DA_COMPARACAO: u32 = DA_BUSCA
    | ordem::DIGITOS_COMO_NUMEROS
    | ordem::PONTUACAO_COMO_SIMBOLO
    | ordem::PARAR_NO_ZERO
    | PAGINA_DO_SISTEMA;

const NO_COMECO: u32 = 0x10_0000;
const NO_FIM: u32 = 0x20_0000;
const DO_COMECO: u32 = 0x40_0000;
const DO_FIM: u32 = 0x80_0000;
const NAO_ACHOU: i32 = -1;

/// Um idioma, já resolvido.
pub struct Idioma {
    pub ordem: &'static Ordem,
    codigo: u32,
    pagina: u16,
    /// Se o par de "i" é "İ".
    pub turco: bool,
}

pub fn do_codigo(codigo: u32) -> Option<Idioma> {
    let codigo = match codigo {
        0 | 0x400 | 0x800 | 0xc00 => IDIOMA_DA_PESSOA,
        c => c,
    };
    let (ordem, efetivo, pagina) = ordem::ordens().do_codigo(codigo)?;
    Some(Idioma {
        ordem,
        codigo: efetivo,
        pagina,
        // Turco e azeri em letras latinas.
        turco: matches!(efetivo, 0x41f | 0x42c),
    })
}

/// Idioma, escrita, lugar e o que vier depois, separados por hífen ou sublinhado.
fn nome_certo(nome: &str) -> bool {
    let letras = |p: &str| p.bytes().all(|b| b.is_ascii_alphabetic());
    let mut partes = nome.split('-').peekable();
    let primeira = partes.next().unwrap_or_default();
    let solto = matches!(primeira, "x" | "i");
    if solto {
        if partes.peek().is_none() {
            return false;
        }
    } else if !matches!(primeira.len(), 2 | 3) || !letras(primeira) {
        return false;
    }
    if !solto {
        partes.next_if(|p| p.len() == 4 && letras(p));
        let numero = |p: &str| p.len() == 3 && p.bytes().all(|b| b.is_ascii_digit());
        let lugar = partes.next_if(|p| p.len() == 2 && letras(p) || numero(p));
        // Sem lugar, só pode vir um pedaço de uma letra, que abre o que é particular.
        if lugar.is_none() && partes.peek().is_some() {
            let abre = partes.next().is_some_and(|p| p.len() == 1 && letras(p));
            if !abre || partes.peek().is_none() {
                return false;
            }
        }
    }
    partes.all(|p| (1..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// Nulo é o idioma da pessoa; vazio, o de quem não tem idioma.
///
/// # Safety
/// `nome` nulo ou terminado em zero.
pub unsafe fn do_nome(nome: *const u16) -> Option<Idioma> {
    if nome.is_null() {
        return do_codigo(IDIOMA_DA_PESSOA);
    }
    // SAFETY: garantido por quem chama.
    let nome = unsafe { std::slice::from_raw_parts(nome, tamanho(nome)) };
    let nome = String::from_utf16(nome).ok()?.to_ascii_lowercase();
    if nome == "!x-sys-default-locale" {
        return do_codigo(IDIOMA_DA_PESSOA);
    }
    let nome = nome.replace('_', "-");
    if !nome.is_empty() && !nome_certo(&nome) {
        return None;
    }
    let (ordem, codigo) = ordem::ordens().do_nome(&nome);
    Some(Idioma {
        ordem,
        codigo,
        pagina: 0,
        turco: nome.split('-').next() == Some("tr")
            || nome.starts_with("az") && !nome.contains("cyrl"),
    })
}

/// Chave ou resumo, a parte de `LCMapString` que ordena. Devolve o que a função devolve.
///
/// # Safety
/// `para` com `cabe` bytes graváveis.
pub unsafe fn mapear(idioma: &Idioma, opcoes: u32, texto: &[u16], para: *mut u8, cabe: i32) -> i32 {
    // Com a chave, o resumo é opção inválida; sozinho, confere o espaço antes das opções.
    if opcoes & (CHAVE | RESUMO) == RESUMO && cabe != 4 {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    let resto = opcoes & !(CHAVE | RESUMO | INVERTER_BYTES);
    let duas_vezes = |a: u32, b: u32| opcoes & (a | b) == a | b;
    if resto & !DA_COMPARACAO != 0
        || duas_vezes(ordem::IGNORAR_CAIXA, ordem::IGNORAR_CAIXA_DO_IDIOMA)
        || duas_vezes(ordem::IGNORAR_ACENTOS, ordem::IGNORAR_ACENTOS_DO_IDIOMA)
        || duas_vezes(CHAVE, RESUMO)
        || duas_vezes(RESUMO, INVERTER_BYTES)
    {
        return falhar(ERRO_OPCOES_INVALIDAS, 0);
    }
    let partes = ordem::chave(idioma.ordem, texto, resto);
    if opcoes & RESUMO != 0 {
        // O cálculo do Windows não é documentado; este é o FNV-1a. O que vale é que textos iguais
        // para a comparação tenham o mesmo resumo.
        let bytes = partes.iter().flat_map(|p| &p.0);
        let resumo = bytes.fold(0x811c_9dc5_u32, |r, b| {
            (r ^ u32::from(*b)).wrapping_mul(0x0100_0193)
        });
        // SAFETY: há espaço para os quatro bytes.
        unsafe { para.cast::<u32>().write_unaligned(resumo) };
        return resumo as i32;
    }
    let total: usize = partes.iter().map(|p| p.0.len()).sum();
    let Ok(devolver) = i32::try_from(total) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    if cabe == 0 {
        return devolver;
    }
    let cabe = cabe as usize;
    let mut gravados = 0;
    for (parte, depois) in partes {
        if gravados + parte.len() + depois > cabe {
            return falhar(ERRO_BUFFER_PEQUENO, 0);
        }
        // SAFETY: não passa de `cabe`.
        unsafe {
            para.add(gravados)
                .copy_from_nonoverlapping(parte.as_ptr(), parte.len());
        }
        gravados += parte.len();
    }
    if opcoes & INVERTER_BYTES != 0 {
        // Chave de tamanho ímpar troca o último byte com o que vem depois dele, se houver espaço.
        for i in (0..total).step_by(2) {
            // SAFETY: os dois índices são conferidos contra `cabe`.
            unsafe {
                let segundo = if i + 1 < cabe {
                    para.add(i + 1).read()
                } else {
                    0
                };
                let primeiro = para.add(i).replace(segundo);
                if i + 1 < cabe {
                    para.add(i + 1).write(primeiro);
                }
            }
        }
    }
    devolver
}

/// Texto a comparar: diferente das outras funções, pode ter tamanho zero, e o zero final não conta.
///
/// # Safety
/// `de` nulo, com `n` itens ou terminado em zero.
unsafe fn a_comparar<'a, T: Copy + PartialEq + Default>(de: *const T, n: i32) -> Option<&'a [T]> {
    if de.is_null() {
        return None;
    }
    // SAFETY: garantido por quem chama.
    unsafe {
        let n = usize::try_from(n).unwrap_or_else(|_| tamanho(de));
        Some(std::slice::from_raw_parts(de, n))
    }
}

/// CSTR_LESS_THAN, CSTR_EQUAL ou CSTR_GREATER_THAN.
fn resposta(o: std::cmp::Ordering) -> i32 {
    2 + o as i32
}

fn comparar(idioma: Option<Idioma>, opcoes: u32, a: Option<&[u16]>, b: Option<&[u16]>) -> i32 {
    let (Some(idioma), Some(a), Some(b)) = (idioma, a, b) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    let duas = |a: u32, b: u32| opcoes & (a | b) == a | b;
    if opcoes & !DA_COMPARACAO != 0
        || duas(ordem::IGNORAR_CAIXA, ordem::IGNORAR_CAIXA_DO_IDIOMA)
        || duas(ordem::IGNORAR_ACENTOS, ordem::IGNORAR_ACENTOS_DO_IDIOMA)
    {
        return falhar(ERRO_OPCOES_INVALIDAS, 0);
    }
    resposta(ordem::comparar(idioma.ordem, a, b, opcoes))
}

/// # Safety
/// `nome` nulo ou terminado em zero; os textos com os tamanhos dados ou terminados em zero.
pub unsafe extern "win64" fn compare_string_ex(
    nome: *const u16,
    opcoes: u32,
    a: *const u16,
    na: i32,
    b: *const u16,
    nb: i32,
    _versao: *const c_void,
    _reservado: *const c_void,
    _alca: isize,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { comparar(do_nome(nome), opcoes, a_comparar(a, na), a_comparar(b, nb)) }
}

/// # Safety
/// O mesmo de `compare_string_ex`.
pub unsafe extern "win64" fn compare_string_w(
    codigo: u32,
    opcoes: u32,
    a: *const u16,
    na: i32,
    b: *const u16,
    nb: i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe {
        comparar(
            do_codigo(codigo),
            opcoes,
            a_comparar(a, na),
            a_comparar(b, nb),
        )
    }
}

/// Os textos estão na página de código do idioma, ou na do sistema se ele não tiver uma.
///
/// # Safety
/// O mesmo de `compare_string_ex`.
pub unsafe extern "win64" fn compare_string_a(
    codigo: u32,
    opcoes: u32,
    a: *const u8,
    na: i32,
    b: *const u8,
    nb: i32,
) -> i32 {
    let idioma = do_codigo(codigo);
    let pagina = match &idioma {
        Some(i) if opcoes & PAGINA_DO_SISTEMA == 0 => i.pagina,
        _ => 0,
    };
    // SAFETY: garantido por quem chama.
    let largo = |de, n| unsafe { a_comparar(de, n) }.map(|t| alargar_na_pagina(pagina.into(), t));
    comparar(
        idioma,
        opcoes,
        largo(a, na).as_deref(),
        largo(b, nb).as_deref(),
    )
}

/// -1, 0 ou 1. Texto nulo vem antes de qualquer outro.
fn comparar_simples<T>(
    a: Option<T>,
    b: Option<T>,
    opcoes: u32,
    largo: impl Fn(T) -> Vec<u16>,
) -> i32 {
    match (a, b) {
        (Some(a), Some(b)) => {
            let (a, b) = (largo(a), largo(b));
            comparar(do_codigo(0), opcoes, Some(&a), Some(&b)) - 2
        }
        (a, b) => i32::from(a.is_some()) - i32::from(b.is_some()),
    }
}

/// # Safety
/// Textos nulos ou terminados em zero.
pub unsafe extern "win64" fn lstrcmp_w(a: *const u16, b: *const u16) -> i32 {
    // SAFETY: garantido por quem chama.
    let (a, b) = unsafe { (a_comparar(a, -1), a_comparar(b, -1)) };
    comparar_simples(a, b, 0, <[u16]>::to_vec)
}

/// # Safety
/// Textos nulos ou terminados em zero.
pub unsafe extern "win64" fn lstrcmpi_w(a: *const u16, b: *const u16) -> i32 {
    // SAFETY: garantido por quem chama.
    let (a, b) = unsafe { (a_comparar(a, -1), a_comparar(b, -1)) };
    comparar_simples(a, b, ordem::IGNORAR_CAIXA, <[u16]>::to_vec)
}

/// # Safety
/// Textos nulos ou terminados em zero.
pub unsafe extern "win64" fn lstrcmp_a(a: *const u8, b: *const u8) -> i32 {
    // SAFETY: garantido por quem chama.
    let (a, b) = unsafe { (a_comparar(a, -1), a_comparar(b, -1)) };
    comparar_simples(a, b, 0, |t| alargar_na_pagina(0, t))
}

/// # Safety
/// Textos nulos ou terminados em zero.
pub unsafe extern "win64" fn lstrcmpi_a(a: *const u8, b: *const u8) -> i32 {
    // SAFETY: garantido por quem chama.
    let (a, b) = unsafe { (a_comparar(a, -1), a_comparar(b, -1)) };
    comparar_simples(a, b, ordem::IGNORAR_CAIXA, |t| alargar_na_pagina(0, t))
}

/// Compara pelos números das letras, sem idioma.
///
/// # Safety
/// O mesmo de `compare_string_ex`.
pub unsafe extern "win64" fn compare_string_ordinal(
    a: *const u16,
    na: i32,
    b: *const u16,
    nb: i32,
    ignorar_caixa: i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let (a, b) = unsafe { (a_comparar(a, na), a_comparar(b, nb)) };
    let (Some(a), Some(b), 0 | 1, -1.., -1..) = (a, b, ignorar_caixa, na, nb) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    let nome = |t: &[u16]| t.iter().map(|l| maiuscula(*l)).collect::<Vec<_>>();
    resposta(if ignorar_caixa == 0 {
        a.cmp(b)
    } else {
        nome(a).cmp(&nome(b))
    })
}

fn onde(opcoes: u32) -> Option<Onde> {
    match opcoes & (NO_COMECO | NO_FIM | DO_COMECO | DO_FIM) {
        0 | DO_COMECO => Some(Onde::DoComeco),
        DO_FIM => Some(Onde::DoFim),
        NO_COMECO => Some(Onde::NoComeco),
        NO_FIM => Some(Onde::NoFim),
        _ => None,
    }
}

/// # Safety
/// Textos com os tamanhos dados ou terminados em zero; `achados` nulo ou gravável.
unsafe fn procurar(
    idioma: Option<Idioma>,
    opcoes: u32,
    (texto, nt): (*const u16, i32),
    (valor, nv): (*const u16, i32),
    achados: *mut i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let (texto, valor) = unsafe { (a_comparar(texto, nt), a_comparar(valor, nv)) };
    let (Some(idioma), Some(texto), Some(valor), -1.., -1..) = (idioma, texto, valor, nt, nv)
    else {
        return falhar(ERRO_PARAMETRO_INVALIDO, NAO_ACHOU);
    };
    let resto = opcoes & !(NO_COMECO | NO_FIM | DO_COMECO | DO_FIM);
    let duas = |a: u32, b: u32| opcoes & (a | b) == a | b;
    let certas = resto & !DA_BUSCA == 0
        && !duas(ordem::IGNORAR_CAIXA, ordem::IGNORAR_CAIXA_DO_IDIOMA)
        && !duas(ordem::IGNORAR_ACENTOS, ordem::IGNORAR_ACENTOS_DO_IDIOMA);
    let Some(onde) = onde(opcoes).filter(|_| certas) else {
        return falhar(ERRO_OPCOES_INVALIDAS, NAO_ACHOU);
    };
    match ordem::achar(idioma.ordem, texto, valor, resto, onde) {
        Some((i, n)) => {
            if !achados.is_null() {
                // SAFETY: garantido por quem chama.
                unsafe { achados.write_unaligned(n as i32) };
            }
            i as i32
        }
        None => NAO_ACHOU,
    }
}

/// # Safety
/// `nome` nulo ou terminado em zero; o resto como em `procurar`.
pub unsafe extern "win64" fn find_nls_string_ex(
    nome: *const u16,
    opcoes: u32,
    texto: *const u16,
    nt: i32,
    valor: *const u16,
    nv: i32,
    achados: *mut i32,
    _versao: *const c_void,
    _reservado: *const c_void,
    _alca: isize,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { procurar(do_nome(nome), opcoes, (texto, nt), (valor, nv), achados) }
}

/// # Safety
/// O mesmo de `procurar`.
pub unsafe extern "win64" fn find_nls_string(
    codigo: u32,
    opcoes: u32,
    texto: *const u16,
    nt: i32,
    valor: *const u16,
    nv: i32,
    achados: *mut i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { procurar(do_codigo(codigo), opcoes, (texto, nt), (valor, nv), achados) }
}

/// Procura letra por letra, sem idioma.
///
/// # Safety
/// Textos com os tamanhos dados ou terminados em zero.
pub unsafe extern "win64" fn find_string_ordinal(
    opcoes: u32,
    texto: *const u16,
    nt: i32,
    valor: *const u16,
    nv: i32,
    ignorar_caixa: i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let (texto, valor) = unsafe { (a_comparar(texto, nt), a_comparar(valor, nv)) };
    let (Some(texto), Some(valor), 0 | 1, -1.., -1..) = (texto, valor, ignorar_caixa, nt, nv)
    else {
        return falhar(ERRO_PARAMETRO_INVALIDO, NAO_ACHOU);
    };
    let resto = opcoes & !(NO_COMECO | NO_FIM | DO_COMECO | DO_FIM);
    let Some(onde) = onde(opcoes).filter(|_| resto == 0) else {
        return falhar(ERRO_OPCOES_INVALIDAS, NAO_ACHOU);
    };
    let igual = |i: &usize| {
        let trecho = &texto[*i..][..valor.len()];
        trecho
            .iter()
            .zip(valor)
            .all(|(a, b)| a == b || ignorar_caixa != 0 && maiuscula(*a) == maiuscula(*b))
    };
    let Some(ultimo) = texto.len().checked_sub(valor.len()) else {
        return NAO_ACHOU;
    };
    let achado = match onde {
        Onde::DoComeco => (0..=ultimo).find(igual),
        Onde::DoFim => (0..=ultimo).rev().find(igual),
        Onde::NoComeco => Some(0).filter(igual),
        Onde::NoFim => Some(ultimo).filter(igual),
    };
    achado.map_or(NAO_ACHOU, |i| i as i32)
}

/// NLSVERSIONINFOEX; a forma antiga só tem os três primeiros campos.
#[repr(C)]
pub struct Versao {
    tamanho: u32,
    versao: u32,
    definida: u32,
    efetivo: u32,
    identificador: [u8; 16],
}

const TAMANHO_ANTIGO: u32 = 12;
const TAMANHO: u32 = size_of::<Versao>() as u32;

impl Versao {
    fn identificar(ordem: &Ordem) -> [u8; 16] {
        let mut id = [0; 16];
        id[0] = ordem.numero;
        id[4..].copy_from_slice(&IDENTIFICADOR);
        id
    }
}

/// # Safety
/// `info` nulo ou com o tamanho que ele mesmo informa.
unsafe fn versao(idioma: Option<Idioma>, funcao: u32, info: *mut Versao) -> i32 {
    // SAFETY: garantido por quem chama; o tamanho é o primeiro campo.
    let tamanho =
        (!info.is_null()).then(|| unsafe { (&raw const (*info).tamanho).read_unaligned() });
    let (Some(idioma), Some(tamanho)) = (idioma, tamanho) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    if !matches!(tamanho, TAMANHO | TAMANHO_ANTIGO) {
        return falhar(ERRO_BUFFER_PEQUENO, FALSO);
    }
    if funcao != 1 {
        return falhar(ERRO_OPCOES_INVALIDAS, FALSO);
    }
    let nova = Versao {
        tamanho,
        versao: VERSAO,
        definida: VERSAO,
        efetivo: idioma.codigo,
        identificador: Versao::identificar(idioma.ordem),
    };
    // SAFETY: grava só o tamanho informado.
    unsafe {
        info.cast::<u8>()
            .copy_from_nonoverlapping((&raw const nova).cast(), tamanho as usize);
    }
    VERDADEIRO
}

/// # Safety
/// `nome` nulo ou terminado em zero; `info` como em `versao`.
pub unsafe extern "win64" fn get_nls_version_ex(
    funcao: u32,
    nome: *const u16,
    info: *mut Versao,
) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { versao(do_nome(nome), funcao, info) }
}

/// # Safety
/// `info` como em `versao`.
pub unsafe extern "win64" fn get_nls_version(funcao: u32, codigo: u32, info: *mut Versao) -> i32 {
    // SAFETY: garantido por quem chama.
    unsafe { versao(do_codigo(codigo), funcao, info) }
}

/// A versão conhecida que serve no lugar da pedida.
fn versao_aceita(pedida: u32) -> Option<u32> {
    Some(match pedida >> 8 {
        0 if pedida == 0 => VERSAO,
        1 => 0x100,
        0x601 => 0x6_0102,
        0x602 => 0x6_020f,
        0x603 => 0x6_0305,
        0x604 => 0x6_0403,
        0x605 => VERSAO,
        _ => return None,
    })
}

/// # Safety
/// `info` nulo ou com o tamanho que ele mesmo informa.
unsafe fn ler_versao(info: *const Versao) -> Option<Versao> {
    if info.is_null() {
        return None;
    }
    let mut lida = Versao {
        tamanho: 0,
        versao: 0,
        definida: 0,
        efetivo: 0,
        identificador: [0; 16],
    };
    // SAFETY: garantido por quem chama; só lê o tamanho informado, que é um dos dois conhecidos.
    unsafe {
        let tamanho = (&raw const (*info).tamanho).read_unaligned();
        if !matches!(tamanho, TAMANHO | TAMANHO_ANTIGO) {
            return None;
        }
        (&raw mut lida)
            .cast::<u8>()
            .copy_from_nonoverlapping(info.cast(), tamanho as usize);
    }
    Some(lida)
}

/// # Safety
/// `nome` nulo ou terminado em zero; `info` como em `ler_versao`.
pub unsafe extern "win64" fn is_valid_nls_version(
    funcao: u32,
    nome: *const u16,
    info: *const Versao,
) -> u32 {
    // SAFETY: garantido por quem chama.
    let (idioma, lida) = unsafe { (do_nome(nome), ler_versao(info)) };
    let (1, Some(_), Some(lida)) = (funcao, idioma, lida) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    let id = lida.identificador;
    let conhecido = id == [0; 16]
        || (1..=MAIOR_ORDEM).contains(&id[0]) && id[1..4] == [0; 3] && id[4..] == IDENTIFICADOR;
    versao_aceita(lida.versao)
        .filter(|_| conhecido)
        .unwrap_or(0)
}

/// # Safety
/// `info` como em `ler_versao`; `texto` com `n` letras ou terminado em zero.
pub unsafe extern "win64" fn is_nls_defined_string(
    funcao: u32,
    opcoes: u32,
    info: *const Versao,
    texto: *const u16,
    n: i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let (texto, lida) = unsafe { (entrada(texto, n), ler_versao(info)) };
    if funcao != 1 || opcoes != 0 {
        return falhar(ERRO_OPCOES_INVALIDAS, FALSO);
    }
    let aceita = lida.and_then(|v| versao_aceita(v.versao));
    let (Some(texto), Some(_)) = (texto, aceita) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    i32::from(ordem::ordens().definidas(texto))
}
