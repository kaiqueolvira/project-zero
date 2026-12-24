//! Classes de caracteres, maiúsculas e o idioma em uso.

use crate::base::*;
use crate::descritores::{MultiByteToWideChar, WideCharToMultiByte};
use core::ptr::{null, null_mut};

pub const MAIUSCULA: u16 = 1;
pub const MINUSCULA: u16 = 2;
pub const DIGITO: u16 = 4;
pub const ESPACO: u16 = 8;
pub const PONTO: u16 = 0x10;
pub const CONTROLE: u16 = 0x20;
pub const BRANCO: u16 = 0x40;
pub const HEXA: u16 = 0x80;
pub const LETRA: u16 = 0x100;
const TEXTO_LETRA: i32 = 0x103;
const LETRA_OU_DIGITO: i32 = 0x107;
const VISIVEL: i32 = 0x117;
const IMPRIME: i32 = 0x157;

const fn classe_ascii(c: u8) -> u16 {
    match c {
        9 => CONTROLE | ESPACO | BRANCO,
        10..=13 => CONTROLE | ESPACO,
        0..=31 | 127 => CONTROLE,
        b' ' => ESPACO | BRANCO,
        b'0'..=b'9' => DIGITO | HEXA,
        b'A'..=b'F' => MAIUSCULA | HEXA | LETRA,
        b'G'..=b'Z' => MAIUSCULA | LETRA,
        b'a'..=b'f' => MINUSCULA | HEXA | LETRA,
        b'g'..=b'z' => MINUSCULA | LETRA,
        33..=126 => PONTO,
        _ => 0,
    }
}

/// O que muda com a página do idioma. Os programas leem `classes` direto, de -128 a 255.
struct Pagina {
    classes: [u16; 257 + 128],
    maiusculas: [u8; 256],
    minusculas: [u8; 256],
    largas: [u16; 256],
}
const DO_C: Pagina = {
    let mut p = Pagina {
        classes: [0; 257 + 128],
        maiusculas: [0; 256],
        minusculas: [0; 256],
        largas: [0; 256],
    };
    let mut i = 0;
    while i < 256 {
        if i < 128 {
            // No idioma "C" a letra só tem a marca de maiúscula ou de minúscula, e a tabulação não é "branco".
            p.classes[i + 129] = classe_ascii(i as u8) & !LETRA;
        }
        p.maiusculas[i] = (i as u8).to_ascii_uppercase();
        p.minusculas[i] = (i as u8).to_ascii_lowercase();
        p.largas[i] = i as u16;
        i += 1;
    }
    p.classes[129 + 9] &= !BRANCO;
    p
};
static PAGINA: Global<Pagina> = Global::new(DO_C);

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetStringTypeW(qual: u32, s: *const u16, n: i32, d: *mut u16) -> i32;
    pub fn LCMapStringEx(
        idioma: *const u16,
        op: u32,
        s: *const u16,
        n: i32,
        d: *mut u16,
        cabe: i32,
        versao: *const u8,
        r: *const u8,
        h: usize,
    ) -> i32;
    fn IsDBCSLeadByteEx(cp: u32, c: u8) -> i32;
}

/// Marca do byte que começa uma letra de vários.
const PRIMEIRO: u16 = 0x8000;
const SUBIR: u32 = 0x200;
const DESCER: u32 = 0x100;
const SO_VALIDAS: u32 = 8;

/// Se o byte começa uma letra de vários no idioma em uso.
pub fn comeca(c: u8) -> bool {
    // SAFETY: a tabela vai até 255.
    unsafe { (*PAGINA.p()).classes[c as usize + 129] & PRIMEIRO != 0 }
}
/// A letra de dois bytes numa página de um ou dois.
pub fn par(b: [u8; 2], valida: bool) -> Option<u16> {
    // SAFETY: dois bytes.
    unsafe { alargar(IDIOMA.ler(), if valida { SO_VALIDAS } else { 0 }, &b) }
}
/// Se a página não tem letra para o byte. Só as conversões reparam: as tabelas usam a de uso privado.
pub fn sem_letra(c: u8) -> bool {
    let cp = IDIOMA.ler();
    // SAFETY: um byte só.
    c >= 128
        && cp != 0
        && cp != UTF8
        && !comeca(c)
        && unsafe { alargar(cp, SO_VALIDAS, &[c]) }.is_none()
}

fn tipo(c: u16) -> u16 {
    let mut k = 0;
    // SAFETY: uma letra de cada lado.
    unsafe { GetStringTypeW(1, &c, 1, &mut k) };
    k
}
fn em_caixa(c: u16, op: u32) -> u16 {
    let mut d = c;
    // SAFETY: uma letra de cada lado; o idioma vazio não muda a caixa.
    let n = unsafe { LCMapStringEx(&0, op, &c, 1, &mut d, 1, null(), null(), 0) };
    if n == 1 {
        d
    } else {
        c
    }
}

pub unsafe fn primeiro(cp: u32, c: u8) -> bool {
    if cp == UTF8 {
        (0xc2..=0xf4).contains(&c)
    } else {
        IsDBCSLeadByteEx(cp, c) != 0
    }
}

/// Um ou dois bytes para a letra larga, na página `cp`.
unsafe fn alargar(cp: u32, op: u32, b: &[u8]) -> Option<u16> {
    let mut l = 0;
    let n = MultiByteToWideChar(cp, op, b.as_ptr(), b.len() as i32, &mut l, 1);
    (n == 1).then_some(l)
}
/// O contrário; `None` se a página não tem nem uma letra parecida.
unsafe fn estreitar(cp: u32, c: u16, para: &mut [u8; 4]) -> Option<usize> {
    let mut faltou = 0;
    let u = if cp == UTF8 {
        null_mut()
    } else {
        &raw mut faltou
    };
    let n = WideCharToMultiByte(cp, 0, &c, 1, para.as_mut_ptr(), 4, null(), u);
    (n > 0 && faltou == 0).then_some(n as usize)
}

/// Passa a usar a página `cp`; zero é o idioma "C".
pub unsafe fn mudar_pagina(cp: u32) {
    let p = &mut *PAGINA.p();
    *p = DO_C;
    if cp != 0 {
        for c in 0..=255u8 {
            let i = c as usize;
            let l = if primeiro(cp, c) {
                p.classes[i + 129] = PRIMEIRO;
                None
            } else {
                alargar(cp, if cp == UTF8 { SO_VALIDAS } else { 0 }, &[c])
            };
            let Some(l) = l else { continue };
            p.largas[i] = l;
            p.classes[i + 129] = tipo(l);
            let caixa = |op| {
                let mut t = [0; 4];
                match estreitar(cp, em_caixa(l, op), &mut t) {
                    Some(1) => t[0],
                    _ => c,
                }
            };
            p.maiusculas[i] = caixa(SUBIR);
            p.minusculas[i] = caixa(DESCER);
        }
        p.classes.copy_within(129 + 128.., 1);
        // O fim de arquivo não é de classe nenhuma.
        p.classes[128] = 0;
    }
    IDIOMA.por(cp)
}

/// Classe de um caractere largo. Observado: as 256 primeiras não têm a marca de "definida" nem, fora
/// do espaço comum, a de "branco".
pub fn classe_larga(c: u16) -> u16 {
    match c {
        0..=127 => classe_ascii(c as u8) & if c == 9 { !BRANCO } else { !0 },
        128..=255 => tipo(c) & 0x1bf,
        _ => tipo(c),
    }
}

pub fn espaco(c: u16) -> bool {
    classe_larga(c) & ESPACO != 0
}
/// O espaço de quem lê texto: o curto segue a página do idioma.
pub fn espaco_em<T>(c: u16) -> bool {
    if size_of::<T>() == 1 {
        // SAFETY: a tabela vai até 255.
        unsafe { (*PAGINA.p()).classes[(c as u8) as usize + 129] & ESPACO != 0 }
    } else {
        espaco(c)
    }
}

/// O zero de cada escrita cujos algarismos os leitores de números aceitam.
const ZEROS: [u16; 17] = [
    0x660, 0x6f0, 0x966, 0x9e6, 0xa66, 0xae6, 0xb66, 0xc66, 0xce6, 0xd66, 0xe50, 0xed0, 0xf20,
    0x1040, 0x17e0, 0x1810, 0xff10,
];
/// O valor de um algarismo, de qualquer dessas escritas.
pub fn algarismo(c: u16) -> Option<u32> {
    if c < 128 {
        return (c as u8 as char).to_digit(10);
    }
    let z = ZEROS.iter().find(|&&z| c >= z && c - z < 10)?;
    Some((c - z) as u32)
}

pub fn maiuscula(c: u16) -> u16 {
    if c < 128 {
        (c as u8).to_ascii_uppercase() as u16
    } else {
        em_caixa(c, SUBIR)
    }
}
pub fn minuscula(c: u16) -> u16 {
    if c < 128 {
        (c as u8).to_ascii_lowercase() as u16
    } else {
        em_caixa(c, DESCER)
    }
}
pub fn maiuscula_curta(c: u16) -> u16 {
    // SAFETY: a tabela tem os 256 valores.
    unsafe { (*PAGINA.p()).maiusculas[c as u8 as usize] as u16 }
}
pub fn minuscula_curta(c: u16) -> u16 {
    // SAFETY: a tabela tem os 256 valores.
    unsafe { (*PAGINA.p()).minusculas[c as u8 as usize] as u16 }
}

/// Fora de -1 a 255, `toupper` e parentes olham a página: um byte, ou dois se o primeiro puder.
unsafe fn fora_da_tabela(c: i32) -> Option<(u32, u16)> {
    let cp = IDIOMA.ler();
    let b = [(c >> 8) as u8, c as u8];
    let b = if cp != 0 && primeiro(cp, b[0]) {
        &b[..]
    } else {
        &b[1..]
    };
    Some((cp, alargar(cp, SO_VALIDAS, b)?))
}
unsafe fn caixa_curta(c: i32, op: u32) -> i32 {
    match c {
        -1 => c,
        0..=255 if op == SUBIR => maiuscula_curta(c as u16) as i32,
        0..=255 => minuscula_curta(c as u16) as i32,
        _ => {
            let mut t = [0; 4];
            let Some((cp, l)) = fora_da_tabela(c) else {
                return c;
            };
            match estreitar(cp, em_caixa(l, op), &mut t) {
                Some(1) => t[0] as i32,
                Some(2) => (t[0] as i32) << 8 | t[1] as i32,
                _ => c,
            }
        }
    }
}
/// `towupper` e `towlower`. Observado: até 255, uma página que não é a UTF-8 decide pelo byte.
pub fn caixa_larga(c: u16, sobe: bool) -> u16 {
    if IDIOMA.ler() == 0 || c < 128 {
        return if c >= 128 {
            c
        } else if sobe {
            maiuscula(c)
        } else {
            minuscula(c)
        };
    }
    if c > 255 || IDIOMA.ler() == UTF8 {
        return em_caixa(c, if sobe { SUBIR } else { DESCER });
    }
    match (sobe, classe_larga(c)) {
        (true, k) if k & MINUSCULA != 0 => maiuscula_curta(c),
        (false, k) if k & MAIUSCULA != 0 => minuscula_curta(c),
        _ => c,
    }
}

unsafe fn e_da_classe(c: i32, k: i32) -> i32 {
    if !(-1..=255).contains(&c) {
        return 0;
    }
    ((*PAGINA.p()).classes[(c + 129) as usize] as i32) & k
}

macro_rules! classes {
    ($($n:ident $l:ident $w:ident $wl:ident $k:expr;)*) => { api! { $(
        fn $n(c: i32) -> i32 { e_da_classe(c, $k) }
        fn $l(c: i32, _i: usize) -> i32 { e_da_classe(c, $k) }
        fn $w(c: u16) -> i32 { iswctype(c, $k) }
        fn $wl(c: u16, _i: usize) -> i32 { iswctype(c, $k) }
    )* } };
}
classes! {
    isalpha _isalpha_l iswalpha _iswalpha_l TEXTO_LETRA;
    isupper _isupper_l iswupper _iswupper_l MAIUSCULA as i32;
    islower _islower_l iswlower _iswlower_l MINUSCULA as i32;
    isdigit _isdigit_l iswdigit _iswdigit_l DIGITO as i32;
    isxdigit _isxdigit_l iswxdigit _iswxdigit_l HEXA as i32;
    isspace _isspace_l iswspace _iswspace_l ESPACO as i32;
    ispunct _ispunct_l iswpunct _iswpunct_l PONTO as i32;
    isalnum _isalnum_l iswalnum _iswalnum_l LETRA_OU_DIGITO;
    isgraph _isgraph_l iswgraph _iswgraph_l VISIVEL;
    iscntrl _iscntrl_l iswcntrl _iswcntrl_l CONTROLE as i32;
}

api! {
    fn __pctype_func() -> *const u16 { (&raw const (*PAGINA.p()).classes).cast::<u16>().add(129) }
    fn _isctype(c: i32, k: i32) -> i32 {
        if (-1..=255).contains(&c) { return e_da_classe(c, k); }
        fora_da_tabela(c).map_or(0, |(_, l)| tipo(l) as i32 & k)
    }
    fn _isctype_l(c: i32, k: i32, _i: usize) -> i32 { _isctype(c, k) }
    fn isleadbyte(c: i32) -> i32 { e_da_classe(c, PRIMEIRO as i32) }
    fn isprint(c: i32) -> i32 { e_da_classe(c, IMPRIME) }
    fn _isprint_l(c: i32, _i: usize) -> i32 { isprint(c) }
    fn iswprint(c: u16) -> i32 { iswctype(c, IMPRIME) }
    fn _iswprint_l(c: u16, _i: usize) -> i32 { iswprint(c) }
    fn isblank(c: i32) -> i32 { if c == 9 { BRANCO as i32 } else { e_da_classe(c, BRANCO as i32) } }
    fn _isblank_l(c: i32, _i: usize) -> i32 { isblank(c) }
    fn iswblank(c: u16) -> i32 { if c == 9 { BRANCO as i32 } else { iswctype(c, BRANCO as i32) } }
    fn _iswblank_l(c: u16, _i: usize) -> i32 { iswblank(c) }
    fn iswctype(c: u16, k: i32) -> i32 {
        if c == 0xffff { return 0; }
        classe_larga(c) as i32 & k & 0xffff
    }
    fn is_wctype(c: u16, k: i32) -> i32 { iswctype(c, k) }
    fn _iswctype_l(c: u16, k: i32, _i: usize) -> i32 { iswctype(c, k) }
    fn iswascii(c: u16) -> i32 { (c < 128) as i32 }
    fn __isascii(c: i32) -> i32 { ((c as u32) < 128) as i32 }
    fn __toascii(c: i32) -> i32 { c & 127 }
    fn __iscsymf(c: i32) -> i32 { (isalpha(c) != 0 || c == b'_' as i32) as i32 }
    fn __iscsym(c: i32) -> i32 { (isalnum(c as u8 as i32) != 0 || c == b'_' as i32) as i32 }
    fn __iswcsymf(c: u16) -> i32 { (iswalpha(c) != 0 || c == b'_' as u16) as i32 }
    fn __iswcsym(c: u16) -> i32 { (iswalnum(c) != 0 || c == b'_' as u16) as i32 }
    fn toupper(c: i32) -> i32 { caixa_curta(c, SUBIR) }
    fn tolower(c: i32) -> i32 { caixa_curta(c, DESCER) }
    fn _toupper(c: i32) -> i32 { c - 32 }
    fn _tolower(c: i32) -> i32 { c + 32 }
    fn _toupper_l(c: i32, _i: usize) -> i32 { toupper(c) }
    fn _tolower_l(c: i32, _i: usize) -> i32 { tolower(c) }
    fn towupper(c: u16) -> u16 { caixa_larga(c, true) }
    fn towlower(c: u16) -> u16 { caixa_larga(c, false) }
    fn _towupper_l(c: u16, _i: usize) -> u16 { towupper(c) }
    fn _towlower_l(c: u16, _i: usize) -> u16 { towlower(c) }
    fn ___lc_collate_cp_func() -> u32 { IDIOMA.ler() }
}

pub const UTF8: u32 = 65001;
/// Página de código do texto curto; zero é o idioma "C".
pub static IDIOMA: Global<u32> = Global::new(0);

/// A letra larga de um byte solto.
pub fn larga(c: u8) -> u16 {
    // SAFETY: a tabela tem os 256 valores.
    unsafe { (*PAGINA.p()).largas[c as usize] }
}

/// Converte um caractere largo no idioma em uso. `None` se não houver equivalente.
pub fn curto(c: u32, para: &mut [u8; 4]) -> Option<usize> {
    match IDIOMA.ler() {
        0 => {
            para[0] = c as u8;
            return (c < 256).then_some(1);
        }
        UTF8 => {}
        // SAFETY: `para` tem as quatro posições.
        cp => return unsafe { estreitar(cp, c as u16, para) },
    }
    Some(char::from_u32(c)?.encode_utf8(para).len())
}
