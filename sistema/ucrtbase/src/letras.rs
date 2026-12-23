//! Classes de caracteres, maiúsculas e o idioma em uso.

use crate::base::*;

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

/// Os programas leem esta tabela direto, de -1 (fim de arquivo) a 255.
static CLASSES: [u16; 257 + 128] = {
    let mut t = [0; 257 + 128];
    let mut i = 0;
    while i < 128 {
        // No idioma "C" a letra só tem a marca de maiúscula ou de minúscula.
        t[i + 1 + 128] = classe_ascii(i as u8) & !LETRA;
        i += 1;
    }
    t
};

/// Classe de um caractere largo.
pub fn classe_larga(c: u16) -> u16 {
    if c < 128 {
        return classe_ascii(c as u8);
    }
    match c {
        0xaa | 0xb5 | 0xba => return PONTO | MINUSCULA | LETRA,
        0xb2 | 0xb3 | 0xb9 => return PONTO | DIGITO,
        0xad => return PONTO | CONTROLE,
        0xa1..=0xbf | 0xd7 | 0xf7 => return PONTO,
        _ => {}
    }
    let Some(l) = char::from_u32(c as u32) else {
        return 0;
    };
    let mut k = 0;
    if l.is_uppercase() {
        k |= MAIUSCULA | LETRA
    }
    if l.is_lowercase() {
        k |= MINUSCULA | LETRA
    }
    if l.is_alphabetic() {
        k |= LETRA
    }
    if l.is_whitespace() {
        k |= ESPACO
    }
    if l.is_control() {
        k |= CONTROLE
    }
    if k == 0 && !l.is_alphanumeric() {
        k = PONTO
    }
    k
}

pub fn espaco(c: u16) -> bool {
    classe_larga(c) & ESPACO != 0
}

pub fn maiuscula(c: u16) -> u16 {
    if c < 128 {
        return (c as u8).to_ascii_uppercase() as u16;
    }
    let Some(l) = char::from_u32(c as u32) else {
        return c;
    };
    let mut m = l.to_uppercase();
    match (m.next(), m.next()) {
        (Some(u), None) if (u as u32) < 0x10000 => u as u16,
        _ => c,
    }
}

pub fn minuscula(c: u16) -> u16 {
    if c < 128 {
        return (c as u8).to_ascii_lowercase() as u16;
    }
    let Some(l) = char::from_u32(c as u32) else {
        return c;
    };
    let mut m = l.to_lowercase();
    match (m.next(), m.next()) {
        (Some(u), None) if (u as u32) < 0x10000 => u as u16,
        _ => c,
    }
}

unsafe fn e_da_classe(c: i32, k: i32) -> i32 {
    if !(-1..=255).contains(&c) {
        return 0;
    }
    (CLASSES[(c + 129) as usize] as i32) & k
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
    fn __pctype_func() -> *const u16 { CLASSES.as_ptr().add(129) }
    fn _isctype(c: i32, k: i32) -> i32 { e_da_classe(c, k) }
    fn _isctype_l(c: i32, k: i32, _i: usize) -> i32 { e_da_classe(c, k) }
    fn isprint(c: i32) -> i32 { e_da_classe(c, IMPRIME) & !(BRANCO as i32) | (c == 32) as i32 * BRANCO as i32 }
    fn _isprint_l(c: i32, _i: usize) -> i32 { isprint(c) }
    fn iswprint(c: u16) -> i32 { iswctype(c, if c == 9 { VISIVEL } else { IMPRIME }) }
    fn _iswprint_l(c: u16, _i: usize) -> i32 { iswprint(c) }
    fn isblank(c: i32) -> i32 { if c == 9 { BRANCO as i32 } else { e_da_classe(c, BRANCO as i32) } }
    fn _isblank_l(c: i32, _i: usize) -> i32 { isblank(c) }
    fn iswblank(c: u16) -> i32 { iswctype(c, BRANCO as i32) }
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
    fn __iscsym(c: i32) -> i32 { (isalnum(c) != 0 || c == b'_' as i32) as i32 }
    fn __iswcsymf(c: u16) -> i32 { (iswalpha(c) != 0 || c == b'_' as u16) as i32 }
    fn __iswcsym(c: u16) -> i32 { (iswalnum(c) != 0 || c == b'_' as u16) as i32 }
    fn toupper(c: i32) -> i32 { if (97..=122).contains(&c) { c - 32 } else { c } }
    fn tolower(c: i32) -> i32 { if (65..=90).contains(&c) { c + 32 } else { c } }
    fn _toupper(c: i32) -> i32 { c - 32 }
    fn _tolower(c: i32) -> i32 { c + 32 }
    fn _toupper_l(c: i32, _i: usize) -> i32 { toupper(c) }
    fn _tolower_l(c: i32, _i: usize) -> i32 { tolower(c) }
    fn towupper(c: u16) -> u16 { if IDIOMA.ler() == 0 { maiuscula_c(c) } else { maiuscula(c) } }
    fn towlower(c: u16) -> u16 { if IDIOMA.ler() == 0 { minuscula_c(c) } else { minuscula(c) } }
    fn _towupper_l(c: u16, _i: usize) -> u16 { towupper(c) }
    fn _towlower_l(c: u16, _i: usize) -> u16 { towlower(c) }
    fn ___lc_collate_cp_func() -> u32 { IDIOMA.ler() }
}

pub const UTF8: u32 = 65001;
/// Página de código do texto curto; zero é o idioma "C".
pub static IDIOMA: Global<u32> = Global::new(0);

fn maiuscula_c(c: u16) -> u16 {
    if c < 128 {
        maiuscula(c)
    } else {
        c
    }
}
fn minuscula_c(c: u16) -> u16 {
    if c < 128 {
        minuscula(c)
    } else {
        c
    }
}

/// Converte um caractere largo no idioma em uso. `None` se não houver equivalente.
pub fn curto(c: u32, para: &mut [u8; 4]) -> Option<usize> {
    if IDIOMA.ler() != UTF8 {
        para[0] = c as u8;
        return (c < 256).then_some(1);
    }
    Some(char::from_u32(c)?.encode_utf8(para).len())
}
