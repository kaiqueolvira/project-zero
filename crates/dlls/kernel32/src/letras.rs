//! Tipos de letra, trocas de letra e normalização, uma unidade ou um par de cada vez.

use crate::texto::{entrada, entregar};
use crate::*;
use basculante_formatos::nls::{self, Troca, SUMIU};
use std::ffi::c_void;

const TIRAR_ACENTOS: u32 = 0x02;
const TIRAR_SIMBOLOS: u32 = 0x04;
const MINUSCULA: u32 = 0x100;
const MAIUSCULA: u32 = 0x200;
const INVERTER_BYTES: u32 = 0x800;
const RESUMO: u32 = 0x4_0000;
const HIRAGANA: u32 = 0x10_0000;
const KATAKANA: u32 = 0x20_0000;
const MEIA_LARGURA: u32 = 0x40_0000;
const LARGURA_CHEIA: u32 = 0x80_0000;
const DO_IDIOMA: u32 = 0x100_0000;
const SIMPLIFICADO: u32 = 0x200_0000;
const TRADICIONAL: u32 = 0x400_0000;
const ALCA_DE_ORDEM: u32 = 0x2000_0000;

const CAIXA: u32 = MINUSCULA | MAIUSCULA;
const KANA: u32 = HIRAGANA | KATAKANA;
const LARGURA: u32 = MEIA_LARGURA | LARGURA_CHEIA;
const CHINES: u32 = SIMPLIFICADO | TRADICIONAL;

/// # Safety
/// `de` com `n` letras, ou terminado em zero se `n` for negativo; `para` com espaço para todas.
pub unsafe extern "win64" fn get_string_type_w(
    qual: u32,
    de: *const u16,
    n: i32,
    para: *mut u16,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let texto = unsafe { entrada(de, n) };
    let Some(texto) = texto.filter(|_| !para.is_null() && de != para) else {
        return falhar(ERRO_PARAMETRO_INVALIDO, FALSO);
    };
    let qual = match qual {
        1 => 0,
        2 => 1,
        4 => 2,
        _ => return falhar(ERRO_OPCOES_INVALIDAS, FALSO),
    };
    let letras = nls::letras();
    for (i, letra) in texto.iter().enumerate() {
        // SAFETY: garantido por quem chama.
        unsafe { para.add(i).write_unaligned(letras.tipo(qual, *letra)) };
    }
    VERDADEIRO
}

/// O idioma não muda nada.
///
/// # Safety
/// O mesmo de `get_string_type_w`.
pub unsafe extern "win64" fn get_string_type_ex_w(
    _idioma: u32,
    qual: u32,
    de: *const u16,
    n: i32,
    para: *mut u16,
) -> i32 {
    // SAFETY: repassado a quem chama.
    unsafe { get_string_type_w(qual, de, n, para) }
}

/// Uma letra do texto e quantas unidades ela ocupa. Metade solta de par vale por ela mesma.
fn proxima(texto: &[u16]) -> Option<(u32, usize)> {
    match *texto {
        [a @ 0xd800..0xdc00, b @ 0xdc00..0xe000, ..] => {
            let (a, b) = (u32::from(a) & 0x3ff, u32::from(b) & 0x3ff);
            Some((0x10000 + (a << 10 | b), 2))
        }
        [a, ..] => Some((a.into(), 1)),
        [] => None,
    }
}

fn trocar(troca: Troca, letra: u32) -> u32 {
    let letras = nls::letras();
    match u16::try_from(letra) {
        Ok(l) => letras.trocar(troca, l).into(),
        Err(_) => letras.trocar_alta(troca, letra),
    }
}

fn por(saida: &mut Vec<u16>, letra: u32) {
    match u16::try_from(letra) {
        Ok(l) => saida.push(l),
        Err(_) => {
            let resto = letra - 0x10000;
            saida.extend([
                0xd800 | (resto >> 10) as u16,
                0xdc00 | (resto & 0x3ff) as u16,
            ]);
        }
    }
}

/// Largura, kana e chinês, que podem mudar o tamanho do texto.
fn formas(opcoes: u32, texto: &[u16]) -> Vec<u16> {
    let letras = nls::letras();
    let tem = |o: u32| opcoes & o != 0;
    let mut saida = Vec::with_capacity(texto.len());
    let mut i = 0;
    while let Some((mut letra, n)) = proxima(&texto[i..]) {
        i += n;
        if tem(LARGURA_CHEIA) {
            let junta = |l: u32, i: usize| nls::compor(l.try_into().ok()?, *texto.get(i)?);
            while let Some(j) = junta(letra, i) {
                letra = j.into();
                i += 1;
            }
            letra = trocar(Troca::LarguraCheia, letra);
        }
        for (opcao, troca) in [
            (HIRAGANA, Troca::Hiragana),
            (KATAKANA, Troca::Katakana),
            (SIMPLIFICADO, Troca::Simplificado),
            (TRADICIONAL, Troca::Tradicional),
        ] {
            if tem(opcao) {
                letra = trocar(troca, letra);
            }
        }
        if tem(MEIA_LARGURA) {
            if let Some(partes) = u16::try_from(letra).ok().and_then(|l| letras.meia(l)) {
                saida.extend(partes);
                continue;
            }
            letra = trocar(Troca::MeiaLargura, letra);
        }
        por(&mut saida, letra);
    }
    saida
}

/// Tira acentos e símbolos.
fn tirar(opcoes: u32, texto: &[u16]) -> Vec<u16> {
    let mut saida = Vec::with_capacity(texto.len());
    'letras: for &lida in texto {
        let mut letra = lida;
        for (opcao, troca) in [
            (TIRAR_ACENTOS, Troca::SemAcento),
            (TIRAR_SIMBOLOS, Troca::SemSimbolo),
        ] {
            if opcoes & opcao != 0 && letra != SUMIU {
                letra = nls::letras().trocar(troca, letra);
                if letra == SUMIU {
                    continue 'letras;
                }
            }
        }
        saida.push(letra);
    }
    saida
}

/// Maiúsculas e minúsculas. Com `idioma`, `turco` diz se o par de "i" é "İ".
struct Caixa {
    idioma: bool,
    turco: bool,
}

impl Caixa {
    fn baixar(&self, letra: u32) -> u32 {
        match letra {
            0x49 if self.idioma && self.turco => 0x131,
            _ if self.idioma => trocar(Troca::MinusculaDoIdioma, letra),
            _ => trocar(Troca::Minuscula, letra),
        }
    }

    fn subir(&self, letra: u32) -> u32 {
        match letra {
            0x69 if self.idioma && self.turco => 0x130,
            _ if self.idioma => trocar(Troca::MaiusculaDoIdioma, letra),
            _ => trocar(Troca::Maiuscula, letra),
        }
    }

    /// Começo de palavra. O segundo valor diz se a letra conta como minúscula.
    fn comecar(&self, letra: u32) -> (u32, bool) {
        let mut nova = trocar(Troca::PrimeiraMaiuscula, letra);
        let mut baixa = nova != letra;
        if self.idioma && !baixa || self.turco && letra == 0x69 {
            let alta = self.subir(letra);
            baixa = alta != letra;
            // "ǅ" já é a forma do começo de palavra, mesmo tendo outra maiúscula.
            if self.baixar(letra) == letra {
                nova = alta;
            }
        }
        (nova, baixa)
    }
}

fn cada_letra(texto: &mut [u16], mut f: impl FnMut(u32) -> u32) {
    let mut i = 0;
    let mut nova = Vec::with_capacity(2);
    while let Some((letra, n)) = proxima(&texto[i..]) {
        nova.clear();
        por(&mut nova, f(letra));
        texto[i..i + n].copy_from_slice(&nova);
        i += n;
    }
}

/// Maiúscula só no começo de cada palavra. Uma palavra sem nenhuma minúscula fica como está.
fn titulo(caixa: &Caixa, texto: &mut [u16]) {
    let letras = nls::letras();
    let mut resto = 0; // onde começa o que baixa, se a palavra tiver minúscula
    let mut dentro = false;
    let mut tem_baixa = false;
    let mut i = 0;
    while let Some((letra, n)) = proxima(&texto[i..]) {
        // Acima de U+FFFF, a letra continua uma palavra, mas não começa outra.
        let curta = u16::try_from(letra).ok();
        let segue = curta.map_or(dentro, |l| letras.na_palavra(dentro, l));
        if dentro {
            tem_baixa |= curta.is_some_and(|l| letras.baixa(l))
                && (!caixa.idioma || caixa.baixar(letra) == letra);
        } else {
            let (nova, baixa) = caixa.comecar(letra);
            cada_letra(&mut texto[i..i + n], |_| nova);
            tem_baixa = segue && baixa;
            resto = i + n;
        }
        i += n;
        if (dentro && !segue || i == texto.len()) && tem_baixa {
            // "Ǆ" só vira "ǅ" numa palavra com minúscula.
            if let Some(nova) = (resto > 0)
                .then(|| texto[resto - 1])
                .filter(|l| matches!(l, 0x1c4 | 0x1c7 | 0x1ca | 0x1f1))
            {
                texto[resto - 1] = nova + 1;
            }
            cada_letra(&mut texto[resto..i], |l| caixa.baixar(l));
        }
        dentro = segue;
    }
}

fn inverter(texto: &mut [u16]) {
    for l in texto {
        *l = l.swap_bytes();
    }
}

fn opcoes_aceitas(opcoes: u32) -> bool {
    let varias = |o: u32| opcoes & o == o;
    if opcoes & (TIRAR_ACENTOS | TIRAR_SIMBOLOS) != 0 {
        return opcoes & !(TIRAR_ACENTOS | TIRAR_SIMBOLOS | INVERTER_BYTES) == 0;
    }
    let conhecidas = CAIXA | INVERTER_BYTES | KANA | LARGURA | DO_IDIOMA | CHINES;
    opcoes != 0
        && opcoes & !conhecidas == 0
        && !varias(KANA)
        && !varias(LARGURA)
        && !varias(CHINES)
        && (opcoes & CHINES == 0 || opcoes & (KANA | LARGURA) == 0)
        && (opcoes & DO_IDIOMA == 0 || opcoes & (CAIXA | KANA | LARGURA | CHINES) != 0)
}

/// # Safety
/// `de` com `n` letras, ou terminado em zero se `n` for negativo; `para` com `cabe` letras.
unsafe fn lc_map(
    turco: bool,
    opcoes: u32,
    de: *const u16,
    n: i32,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let texto = unsafe { entrada(de, n) }.filter(|_| cabe >= 0 && (cabe == 0 || !para.is_null()));
    let Some(texto) = texto else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    // Resumo e alça de ordenação ficam para a etapa da ordenação.
    // No mesmo lugar, só maiúsculas e minúsculas, com os bytes invertidos ou não.
    let no_lugar = cabe != 0 && de.addr() == para.addr();
    let so_caixa = opcoes & CAIXA != 0 && opcoes & !(CAIXA | DO_IDIOMA | INVERTER_BYTES) == 0;
    if opcoes & (RESUMO | ALCA_DE_ORDEM) != 0 || no_lugar && !so_caixa {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    }
    if !opcoes_aceitas(opcoes) {
        return falhar(ERRO_OPCOES_INVALIDAS, 0);
    }
    let tira = opcoes & (TIRAR_ACENTOS | TIRAR_SIMBOLOS) != 0;
    let mut novo = if tira {
        tirar(opcoes, texto)
    } else {
        formas(opcoes, texto)
    };
    if cabe != 0 && novo.len() > cabe as usize {
        // Só as trocas que podem mudar o tamanho gravam o que coube, antes das outras.
        if tira || opcoes & LARGURA != 0 {
            // SAFETY: garantido por quem chama.
            return unsafe { entregar(&novo, para, cabe) };
        }
        return falhar(ERRO_BUFFER_PEQUENO, 0);
    }
    let idioma = opcoes & DO_IDIOMA != 0;
    let caixa = Caixa { idioma, turco };
    match opcoes & CAIXA {
        0 => {}
        CAIXA => titulo(&caixa, &mut novo),
        MINUSCULA => cada_letra(&mut novo, |l| caixa.baixar(l)),
        _ => cada_letra(&mut novo, |l| caixa.subir(l)),
    }
    // Idioma sem maiúscula nem minúscula falha antes de inverter.
    let sem_caixa = idioma && opcoes & CAIXA == 0;
    if opcoes & INVERTER_BYTES != 0 && !sem_caixa {
        inverter(&mut novo);
    }
    // SAFETY: garantido por quem chama.
    let total = unsafe { entregar(&novo, para, cabe) };
    if cabe != 0 && sem_caixa {
        // Falta dizer se é maiúscula ou minúscula, mas o Windows só nota no fim.
        return falhar(ERRO_OPCOES_INVALIDAS, 0);
    }
    total
}

/// Se o nome tem jeito de nome de idioma, e se é de um idioma com o "i" turco.
fn idioma_do_nome(nome: &[u16]) -> Option<bool> {
    let nome = String::from_utf16(nome).ok()?.to_ascii_lowercase();
    if nome.is_empty() || nome == "!x-sys-default-locale" {
        return Some(false);
    }
    let mut partes = nome.split(['-', '_']);
    let primeira = partes.next()?;
    let certa =
        |p: &str| (1..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric());
    let certo = (2..=8).contains(&primeira.len())
        && primeira.bytes().all(|b| b.is_ascii_lowercase())
        && partes.all(certa);
    certo.then(|| primeira == "tr" || primeira == "az" && !nome.contains("cyrl"))
}

/// # Safety
/// `nome` nulo ou terminado em zero; o resto como em `lc_map`.
pub unsafe extern "win64" fn lc_map_string_ex(
    nome: *const u16,
    opcoes: u32,
    de: *const u16,
    n: i32,
    para: *mut u16,
    cabe: i32,
    _versao: *const c_void,
    _reservado: *const c_void,
    _alca: isize,
) -> i32 {
    let turco = if nome.is_null() {
        Some(false)
    } else {
        // SAFETY: garantido por quem chama.
        idioma_do_nome(unsafe { std::slice::from_raw_parts(nome, texto::tamanho(nome)) })
    };
    match turco {
        // SAFETY: repassado a quem chama.
        Some(turco) => unsafe { lc_map(turco, opcoes, de, n, para, cabe) },
        None => falhar(ERRO_PARAMETRO_INVALIDO, 0),
    }
}

/// # Safety
/// O mesmo de `lc_map`.
pub unsafe extern "win64" fn lc_map_string_w(
    idioma: u32,
    opcoes: u32,
    de: *const u16,
    n: i32,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    // Turco e azeri em letras latinas; os bits de cima são a ordenação.
    let turco = matches!(idioma & 0xffff, 0x1f | 0x41f | 0x2c | 0x42c);
    // SAFETY: repassado a quem chama.
    unsafe { lc_map(turco, opcoes, de, n, para, cabe) }
}

const COMPATIVEL: u32 = 0x10;
const JUNTAR: u32 = 0x20;
const SEPARAR: u32 = 0x40;
const DIGITOS: u32 = 0x80;
const LIGADURAS: u32 = 0x2000;

/// # Safety
/// `de` com `n` letras, ou terminado em zero se `n` for negativo; `para` com `cabe` letras.
pub unsafe extern "win64" fn fold_string_w(
    opcoes: u32,
    de: *const u16,
    n: i32,
    para: *mut u16,
    cabe: i32,
) -> i32 {
    // SAFETY: garantido por quem chama.
    let texto = unsafe { entrada(de, n) }
        .filter(|_| cabe >= 0 && (cabe == 0 || !para.is_null() && de.addr() != para.addr()));
    let Some(texto) = texto else {
        return falhar(ERRO_PARAMETRO_INVALIDO, 0);
    };
    let tem = |o: u32| opcoes & o != 0;
    if opcoes == 0
        || tem(!(COMPATIVEL | JUNTAR | SEPARAR | DIGITOS | LIGADURAS))
        || tem(SEPARAR) && tem(JUNTAR | LIGADURAS)
        || tem(JUNTAR) && tem(LIGADURAS)
    {
        return falhar(ERRO_OPCOES_INVALIDAS, 0);
    }
    let mut novo = Vec::with_capacity(texto.len());
    for &letra in texto {
        match nls::letras().ligadura(letra).filter(|_| tem(LIGADURAS)) {
            Some(partes) => novo.extend(partes),
            None => novo.push(letra),
        }
    }
    // Com as três juntas, o Windows normaliza num espaço do tamanho do texto mais um, e só depois
    // troca os algarismos.
    let normaliza = tem(COMPATIVEL | JUNTAR | SEPARAR);
    let tres = normaliza && tem(DIGITOS) && tem(LIGADURAS);
    let algarismos = |t: &mut Vec<u16>| {
        let mut trocado = Vec::with_capacity(t.len());
        let mut i = 0;
        while let Some((letra, n)) = proxima(&t[i..]) {
            por(&mut trocado, trocar(Troca::Digito, letra));
            i += n;
        }
        *t = trocado;
    };
    if tem(DIGITOS) && !tres {
        algarismos(&mut novo);
    }
    if normaliza {
        let limite = if tres {
            novo.len() + 1
        } else if cabe == 0 {
            usize::MAX
        } else {
            cabe as usize
        };
        match nls::normalizar(&novo, tem(COMPATIVEL), !tem(SEPARAR)) {
            // Se o espaço acaba antes do trecho inválido, é ele que conta.
            Ok(n) | Err(n) if n.len() > limite => return falhar(ERRO_BUFFER_PEQUENO, 0),
            Ok(n) => novo = n,
            Err(_) => return falhar(ERRO_TEXTO_INVALIDO, 0),
        }
        if tres {
            algarismos(&mut novo);
        }
    } else if cabe != 0 && novo.len() > cabe as usize {
        return falhar(ERRO_BUFFER_PEQUENO, 0);
    }
    // SAFETY: garantido por quem chama.
    unsafe { entregar(&novo, para, cabe) }
}
