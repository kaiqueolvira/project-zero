//! `setlocale` e o que depende dele. Por enquanto todo idioma usa as regras do "C", e só a página de
//! código muda.

use crate::base::*;
use crate::letras::{IDIOMA, UTF8};
use crate::texto::*;
use alloc::string::String;
use alloc::vec::Vec;
use core::ptr::{null, null_mut};

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetACP() -> u32;
    fn GetOEMCP() -> u32;
}

const PARTES: [&str; 5] = [
    "LC_COLLATE",
    "LC_CTYPE",
    "LC_MONETARY",
    "LC_NUMERIC",
    "LC_TIME",
];
/// Nome do idioma de cada parte. Vazio é "C".
static NOMES: Global<[String; 5]> = Global::new([const { String::new() }; 5]);
static RESPOSTA: Global<Vec<u8>> = Global::new(Vec::new());
static RESPOSTA_LARGA: Global<Vec<u16>> = Global::new(Vec::new());
const DAQUI: &str = "English_United States";

/// Página de código e nome completo de um idioma pedido.
unsafe fn entender(n: &str) -> Option<(String, u32)> {
    if n == "C" {
        return Some((String::new(), 0));
    }
    let (nome, pagina) = n.split_once('.').map_or((n, None), |(a, b)| (a, Some(b)));
    if nome == "C" || nome == "POSIX" {
        return None;
    }
    let abreviado = nome.contains(['-', '_']) && nome.len() <= 5 || nome.len() == 2;
    let cp = match pagina {
        None => {
            if abreviado {
                1252
            } else {
                GetACP()
            }
        }
        Some(p)
            if p.eq_ignore_ascii_case("utf8")
                || p.eq_ignore_ascii_case("utf-8")
                || p == "65001" =>
        {
            UTF8
        }
        Some(p) if p.eq_ignore_ascii_case("ACP") => GetACP(),
        Some(p) if p.eq_ignore_ascii_case("OCP") => GetOEMCP(),
        Some(p) => p.parse().ok()?,
    };
    if abreviado {
        return Some((n.into(), cp));
    }
    let nome = if nome.is_empty()
        || nome.eq_ignore_ascii_case("english")
        || nome.eq_ignore_ascii_case("american")
    {
        DAQUI
    } else if nome.contains('_') {
        nome
    } else {
        return None;
    };
    Some((
        if cp == UTF8 {
            alloc::format!("{nome}.utf8")
        } else {
            alloc::format!("{nome}.{cp}")
        },
        cp,
    ))
}
unsafe fn trocar(parte: i32, n: &str) -> Option<()> {
    let nomes = &mut *NOMES.p();
    let mut novos: [Option<(String, u32)>; 5] = [const { None }; 5];
    if parte == 0 && n.starts_with("LC_") {
        for p in n.split(';') {
            let (a, b) = p.split_once('=')?;
            let i = PARTES.iter().position(|x| *x == a)?;
            novos[i] = Some(entender(b)?);
        }
    } else {
        let v = entender(n)?;
        for (i, x) in novos.iter_mut().enumerate() {
            if parte == 0 || parte as usize == i + 1 {
                *x = Some(v.clone())
            }
        }
    }
    for (i, x) in novos.into_iter().enumerate() {
        if let Some((nome, cp)) = x {
            nomes[i] = nome;
            if i == 1 {
                IDIOMA.por(cp)
            }
        }
    }
    Some(())
}
unsafe fn atual(parte: i32) -> String {
    let nome = |i: usize| -> &str {
        let n: &str = &(&(*NOMES.p()))[i];
        if n.is_empty() {
            "C"
        } else {
            n
        }
    };
    if parte != 0 {
        return nome(parte as usize - 1).into();
    }
    if (1..5).all(|i| nome(i) == nome(0)) {
        return nome(0).into();
    }
    let mut t = String::new();
    for (i, p) in PARTES.iter().enumerate() {
        if i > 0 {
            t.push(';')
        }
        t += p;
        t.push('=');
        t += nome(i)
    }
    t
}
static TRAVA: Trava = Trava::new();
unsafe fn mudar(parte: i32, n: Option<String>) -> Option<String> {
    let _p = TRAVA.prender();
    if let Some(n) = n {
        trocar(parte, &n)?
    }
    Some(atual(parte))
}
/// Textos e limites do idioma "C", na ordem de `struct lconv`.
#[repr(C)]
pub struct Convencao {
    curtos: [*const u8; 10],
    limites: [u8; 8],
    largos: [*const u16; 8],
}
static CONVENCAO: Global<Convencao> = Global::new(Convencao {
    curtos: {
        let v = c"".as_ptr().cast();
        [c".".as_ptr().cast(), v, v, v, v, v, v, v, v, v]
    },
    limites: [127; 8],
    largos: {
        const V: &[u16; 1] = &[0];
        [
            [46u16, 0].as_ptr(),
            V.as_ptr(),
            V.as_ptr(),
            V.as_ptr(),
            V.as_ptr(),
            V.as_ptr(),
            V.as_ptr(),
            V.as_ptr(),
        ]
    },
});
#[repr(C)]
pub struct Local([usize; 2]);
static LOCAL: Global<Local> = Global::new(Local([0; 2]));

api! {
    fn setlocale(p: i32, n: *const u8) -> *const u8 {
        exigir!((0..=5).contains(&p), null());
        let n = if n.is_null() { None } else { Some(String::from_utf8_lossy(fatia(n)).into_owned()) };
        let Some(t) = mudar(p, n) else { return null() };
        let r = &mut *RESPOSTA.p();
        *r = t.into_bytes();
        r.push(0);
        r.as_ptr()
    }
    fn _wsetlocale(p: i32, n: *const u16) -> *const u16 {
        exigir!((0..=5).contains(&p), null());
        let n = if n.is_null() { None } else { Some(String::from_utf16_lossy(fatia(n))) };
        let Some(t) = mudar(p, n) else { return null() };
        let r = &mut *RESPOSTA_LARGA.p();
        *r = t.encode_utf16().collect();
        r.push(0);
        r.as_ptr()
    }
    fn localeconv() -> *mut Convencao { CONVENCAO.p() }
    fn _configthreadlocale(m: i32) -> i32 { exigir!((-1..=2).contains(&m), -1); 2 }
    fn ___lc_codepage_func() -> u32 { IDIOMA.ler() }
    fn ___mb_cur_max_func() -> i32 { if IDIOMA.ler() == UTF8 { 4 } else { 1 } }
    fn ___mb_cur_max_l_func(_i: usize) -> i32 { ___mb_cur_max_func() }
    fn __p___mb_cur_max() -> *mut i32 { static N: Global<i32> = Global::new(1); N.por(___mb_cur_max_func()); N.p() }
    fn _create_locale(p: i32, n: *const u8) -> *mut Local { if n.is_null() || !(0..=5).contains(&p) { null_mut() } else { LOCAL.p() } }
    fn _wcreate_locale(p: i32, n: *const u16) -> *mut Local { if n.is_null() || !(0..=5).contains(&p) { null_mut() } else { LOCAL.p() } }
    fn _get_current_locale() -> *mut Local { LOCAL.p() }
    fn _free_locale(_l: *mut Local) {}
    fn _lock_locales() {}
    fn _unlock_locales() {}
}
