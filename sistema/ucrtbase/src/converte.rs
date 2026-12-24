//! Números para texto, texto para números, e texto curto para largo.

use crate::base::*;
use crate::costumes::ponto;
use crate::letras::*;
use crate::texto::*;
use alloc::string::String;
use core::ptr::null_mut;

/// Quem fornece letras a um leitor. `None` é o fim.
pub trait Fonte {
    fn ver(&mut self) -> Option<u16>;
    fn andar(&mut self);
}

fn digito(c: u16) -> u32 {
    match c {
        65..=90 => c as u32 - 55,
        97..=122 => c as u32 - 87,
        _ => algarismo(c).unwrap_or(99),
    }
}

/// Lê um inteiro. Devolve sinal, valor, se estourou 64 bits e onde parou (nulo se não havia número).
unsafe fn inteiro<T: Letra>(s: *const T, base: i32) -> (bool, u64, bool, *const T) {
    let mut p = s;
    while espaco_em::<T>((*p).n()) {
        p = p.add(1)
    }
    let menos = (*p).n() == b'-' as u16;
    if menos || (*p).n() == b'+' as u16 {
        p = p.add(1)
    }
    let mut base = base as u32;
    let mut leu = false;
    if digito((*p).n()) == 0 && matches!(base, 0 | 16) {
        if (*p.add(1)).n() | 32 == b'x' as u16 {
            p = p.add(2);
            base = 16;
        } else if base == 0 {
            base = 8
        }
    } else if base == 0 {
        base = 10
    }
    let (mut v, mut passou) = (0u64, false);
    loop {
        let d = digito((*p).n());
        if d >= base {
            break;
        }
        leu = true;
        match v
            .checked_mul(base as u64)
            .and_then(|v| v.checked_add(d as u64))
        {
            Some(n) => v = n,
            None => passou = true,
        }
        p = p.add(1);
    }
    (menos, v, passou, if leu { p } else { core::ptr::null() })
}

/// `bits` é 32 ou 64. O resultado já vem com sinal aplicado.
unsafe fn para_inteiro<T: Letra>(
    s: *const T,
    fim: *mut *const T,
    base: i32,
    bits: u32,
    com_sinal: bool,
) -> u64 {
    if !fim.is_null() {
        *fim = s
    }
    exigir!(!s.is_null() && (base == 0 || (2..=36).contains(&base)), 0);
    let (menos, v, passou, parou) = inteiro(s, base);
    if parou.is_null() {
        return 0;
    }
    if !fim.is_null() {
        *fim = parou
    }
    let topo = u64::MAX >> (64 - bits);
    if com_sinal {
        let max = topo >> 1;
        let limite = if menos { max + 1 } else { max };
        if passou || v > limite {
            anotar(ERANGE);
            return if menos { (max + 1).wrapping_neg() } else { max };
        }
    } else if passou || v > topo {
        anotar(ERANGE);
        return topo;
    }
    if menos {
        v.wrapping_neg()
    } else {
        v
    }
}

/// Lê um número real em texto, em base dez ou dezesseis. Devolve quantas letras valeram.
/// `ver(i)` dá a letra na posição `i`, ou zero.
pub fn real(ver: &mut dyn FnMut(usize) -> u16, de_32: bool) -> (f64, usize, bool) {
    let mut i = 0;
    let menos = ver(0) == b'-' as u16;
    if menos || ver(0) == b'+' as u16 {
        i = 1
    }
    let com_sinal = |v: f64| if menos { -v } else { v };
    let letra = |c: u16| {
        if c < 128 {
            (c as u8).to_ascii_lowercase()
        } else {
            0
        }
    };
    let mut palavra =
        |de: usize, p: &[u8]| p.iter().enumerate().all(|(k, l)| letra(ver(de + k)) == *l);
    if palavra(i, b"inf") {
        let n = if palavra(i, b"infinity") { 8 } else { 3 };
        return (com_sinal(f64::INFINITY), i + n, false);
    }
    if palavra(i, b"nan") {
        let mut f = i + 3;
        let mut n = f64::from_bits(u64::MAX >> 1);
        if ver(f) == b'(' as u16 {
            let mut k = f + 1;
            let mut t = [0u8; 9];
            while letra(ver(k)).is_ascii_alphanumeric() || ver(k) == b'_' as u16 {
                if k - f <= 9 {
                    t[k - f - 1] = letra(ver(k))
                }
                k += 1;
            }
            if ver(k) == b')' as u16 {
                match (&t, k - f - 1) {
                    (b"snan\0\0\0\0\0", 4) => n = f64::from_bits(0x7ff0_0000_0000_0001),
                    (b"ind\0\0\0\0\0\0", 3) => n = f64::from_bits(0xfff8_0000_0000_0000),
                    _ => {}
                }
                f = k + 1;
            }
        }
        let bits = n.to_bits() | (menos as u64) << 63;
        return (f64::from_bits(bits), f, false);
    }
    if ver(i) == b'0' as u16 && letra(ver(i + 1)) == b'x' {
        if let Some((v, f, e)) = hexadecimal(ver, i + 2, de_32) {
            return (com_sinal(v), f, e);
        }
    }
    let mut t = String::new();
    let mut digitos = 0;
    let mut zero = true;
    for parte in 0..2 {
        while let Some(d) = algarismo(ver(i)) {
            zero &= d == 0;
            t.push((b'0' + d as u8) as char);
            digitos += 1;
            i += 1;
        }
        if parte == 0 {
            if ver(i) != ponto() {
                break;
            }
            // Um ponto só vale perto de um dígito.
            if digitos == 0 && algarismo(ver(i + 1)).is_none() {
                break;
            }
            t.push('.');
            i += 1;
        }
    }
    if digitos == 0 {
        return (0.0, 0, false);
    }
    if letra(ver(i)) == b'e' {
        let mut k = i + 1;
        let neg = ver(k) == b'-' as u16;
        if neg || ver(k) == b'+' as u16 {
            k += 1
        }
        if algarismo(ver(k)).is_some() {
            let mut e = 0i32;
            while let Some(d) = algarismo(ver(k)) {
                e = (e * 10 + d as i32).min(99_999_999);
                k += 1
            }
            t.push_str(if neg { "e-" } else { "e" });
            let mut d = [0u8; 9];
            let mut n = 9;
            loop {
                n -= 1;
                d[n] = b'0' + (e % 10) as u8;
                e /= 10;
                if e == 0 {
                    break;
                }
            }
            for c in &d[n..] {
                t.push(*c as char)
            }
            i = k;
        }
    }
    let v = if de_32 {
        t.parse::<f32>().map_or(0.0, f64::from)
    } else {
        t.parse().unwrap_or(0.0)
    };
    (com_sinal(v), i, v.is_infinite() || !zero && v == 0.0)
}

fn hexadecimal(
    ver: &mut dyn FnMut(usize) -> u16,
    mut i: usize,
    de_32: bool,
) -> Option<(f64, usize, bool)> {
    let (mut m, mut e, mut algum, mut resto) = (0u64, 0i64, false, false);
    let mut depois = false;
    loop {
        let c = ver(i);
        if c == ponto() && !depois {
            depois = true;
            i += 1;
            continue;
        }
        let d = digito(c);
        if d >= 16 {
            break;
        }
        algum = true;
        if m >> 60 == 0 {
            m = m << 4 | d as u64;
            if depois {
                e -= 4
            }
        } else {
            resto |= d != 0;
            if !depois {
                e += 4
            }
        }
        i += 1;
    }
    if !algum {
        return None;
    }
    if ver(i) | 32 == b'p' as u16 {
        let mut k = i + 1;
        let neg = ver(k) == b'-' as u16;
        if neg || ver(k) == b'+' as u16 {
            k += 1
        }
        if algarismo(ver(k)).is_some() {
            let mut x = 0i64;
            while let Some(d) = algarismo(ver(k)) {
                x = (x * 10 + d as i64).min(99_999_999);
                k += 1
            }
            e += if neg { -x } else { x };
            i = k;
        }
    }
    if m == 0 {
        return Some((0.0, i, false));
    }
    let (precisao, menor, maior) = if de_32 {
        (24, -149, 127)
    } else {
        (53, -1074, 1023)
    };
    let topo = 64 - m.leading_zeros() as i64;
    let mut fora = (topo - precisao).max(menor - e);
    if fora > 0 {
        let perde = if fora > 64 {
            u64::MAX
        } else {
            u64::MAX >> (64 - fora)
        };
        let meio = if fora > 64 { 0 } else { 1u64 << (fora - 1) };
        let r = m & perde;
        let impar = fora < 64 && m >> fora & 1 == 1;
        let sobe = meio != 0 && (r > meio || r == meio && (resto || impar));
        m = if fora >= 64 { 0 } else { m >> fora };
        m += sobe as u64;
    } else {
        fora = 0
    }
    e += fora;
    if m == 0 {
        return Some((0.0, i, true));
    }
    let topo = 64 - m.leading_zeros() as i64;
    if e + topo - 1 > maior {
        return Some((f64::INFINITY, i, true));
    }
    // Exato: `m` já cabe na precisão. Duas etapas, para as potências caberem no expoente.
    let meia = e / 2;
    let p = |x: i64| f64::from_bits(((x + 1023) as u64) << 52);
    Some((m as f64 * p(meia) * p(e - meia), i, false))
}

/// Para 32 bits, sem trocar a espécie de "nan".
pub fn em_32(v: f64) -> f32 {
    let b = v.to_bits();
    if v.is_nan() {
        f32::from_bits(
            (b >> 32) as u32 & 0x8000_0000
                | 0x7f80_0000
                | (b >> 29) as u32 & 0x7f_ffff
                | (b & 0x1fff_ffff == 1) as u32,
        )
    } else {
        v as f32
    }
}
unsafe fn para_real<T: Letra>(s: *const T, fim: *mut *const T, de_32: bool) -> f64 {
    if !fim.is_null() {
        *fim = s
    }
    exigir!(!s.is_null(), 0.0);
    let mut p = s;
    while espaco_em::<T>((*p).n()) {
        p = p.add(1)
    }
    // Nunca lê depois do zero final: cada posição só é vista se as anteriores valeram.
    let (v, n, erro) = real(&mut |i| (*p.add(i)).n(), de_32);
    if erro {
        anotar(ERANGE)
    }
    if n > 0 && !fim.is_null() {
        *fim = p.add(n)
    }
    v
}

/// Escreve um inteiro. `None` se não couber em `cabe`, contando o zero final.
unsafe fn escrever<T: Letra>(v: u64, menos: bool, base: u32, p: *mut T, cabe: usize) -> Option<()> {
    let mut t = [0u8; 66];
    let mut i = 66;
    let mut v = v;
    loop {
        i -= 1;
        let d = (v % base as u64) as u8;
        t[i] = if d < 10 { 48 + d } else { 87 + d };
        v /= base as u64;
        if v == 0 {
            break;
        }
    }
    if menos {
        i -= 1;
        t[i] = b'-'
    }
    if 66 - i >= cabe {
        // Os dígitos são gerados do último para o primeiro, até encher.
        for k in 1..cabe {
            *p.add(k) = T::de(t[65 + menos as usize - k] as u16)
        }
        *p = T::de(0);
        return None;
    }
    for (k, c) in t[i..].iter().enumerate() {
        *p.add(k) = T::de(*c as u16)
    }
    *p.add(66 - i) = T::de(0);
    Some(())
}
unsafe fn escrever_seguro<T: Letra>(v: u64, menos: bool, p: *mut T, cabe: usize, base: i32) -> i32 {
    exigir!(!p.is_null() && cabe > 0, EINVAL);
    *p = T::de(0);
    exigir!(cabe > 1 + menos as usize, ERANGE, ERANGE);
    exigir!((2..=36).contains(&base), EINVAL);
    if escrever(v, menos, base as u32, p, cabe).is_none() {
        invalido(ERANGE);
        return ERANGE;
    }
    0
}

macro_rules! numeros {
    ($T:ty; $tol:ident $toul:ident $toll:ident $toull:ident $toi64:ident $toui64:ident $toi64l:ident $toui64l:ident $toim:ident $toum:ident
     $tod:ident $tof:ident $told:ident $todl:ident $ai:ident $al:ident $all:ident $ai64:ident $af:ident
     $itoa:ident $ltoa:ident $ultoa:ident $i64toa:ident $ui64toa:ident $itoas:ident $ltoas:ident $ultoas:ident $i64toas:ident $ui64toas:ident) => { api! {
        fn $tol(s: *const $T, f: *mut *const $T, b: i32) -> i32 { para_inteiro(s, f, b, 32, true) as i32 }
        fn $toul(s: *const $T, f: *mut *const $T, b: i32) -> u32 { para_inteiro(s, f, b, 32, false) as u32 }
        fn $toll(s: *const $T, f: *mut *const $T, b: i32) -> i64 { para_inteiro(s, f, b, 64, true) as i64 }
        fn $toull(s: *const $T, f: *mut *const $T, b: i32) -> u64 { para_inteiro(s, f, b, 64, false) }
        fn $toi64(s: *const $T, f: *mut *const $T, b: i32) -> i64 { $toll(s, f, b) }
        fn $toui64(s: *const $T, f: *mut *const $T, b: i32) -> u64 { $toull(s, f, b) }
        fn $toi64l(s: *const $T, f: *mut *const $T, b: i32, _i: usize) -> i64 { $toll(s, f, b) }
        fn $toui64l(s: *const $T, f: *mut *const $T, b: i32, _i: usize) -> u64 { $toull(s, f, b) }
        fn $toim(s: *const $T, f: *mut *const $T, b: i32) -> i64 { $toll(s, f, b) }
        fn $toum(s: *const $T, f: *mut *const $T, b: i32) -> u64 { $toull(s, f, b) }
        fn $tod(s: *const $T, f: *mut *const $T) -> f64 { para_real(s, f, false) }
        fn $tof(s: *const $T, f: *mut *const $T) -> f32 { em_32(para_real(s, f, true)) }
        fn $told(s: *const $T, f: *mut *const $T) -> f64 { para_real(s, f, false) }
        fn $todl(s: *const $T, f: *mut *const $T, _i: usize) -> f64 { para_real(s, f, false) }
        fn $ai(s: *const $T) -> i32 { $tol(s, null_mut(), 10) }
        fn $al(s: *const $T) -> i32 { $tol(s, null_mut(), 10) }
        fn $all(s: *const $T) -> i64 { $toll(s, null_mut(), 10) }
        fn $ai64(s: *const $T) -> i64 { $toll(s, null_mut(), 10) }
        fn $af(s: *const $T) -> f64 { $tod(s, null_mut()) }
        fn $itoa(v: i32, p: *mut $T, b: i32) -> *mut $T { $ltoa(v, p, b) }
        fn $ltoa(v: i32, p: *mut $T, b: i32) -> *mut $T {
            let m = b == 10 && v < 0;
            escrever_seguro(if m { v.unsigned_abs() } else { v as u32 } as u64, m, p, usize::MAX, b); p
        }
        fn $ultoa(v: u32, p: *mut $T, b: i32) -> *mut $T { escrever_seguro(v as u64, false, p, usize::MAX, b); p }
        fn $i64toa(v: i64, p: *mut $T, b: i32) -> *mut $T {
            let m = b == 10 && v < 0;
            escrever_seguro(if m { v.unsigned_abs() } else { v as u64 }, m, p, usize::MAX, b); p
        }
        fn $ui64toa(v: u64, p: *mut $T, b: i32) -> *mut $T { escrever_seguro(v, false, p, usize::MAX, b); p }
        fn $itoas(v: i32, p: *mut $T, n: usize, b: i32) -> i32 { $ltoas(v, p, n, b) }
        fn $ltoas(v: i32, p: *mut $T, n: usize, b: i32) -> i32 {
            let m = b == 10 && v < 0;
            escrever_seguro(if m { v.unsigned_abs() } else { v as u32 } as u64, m, p, n, b)
        }
        fn $ultoas(v: u32, p: *mut $T, n: usize, b: i32) -> i32 { escrever_seguro(v as u64, false, p, n, b) }
        fn $i64toas(v: i64, p: *mut $T, n: usize, b: i32) -> i32 {
            let m = b == 10 && v < 0;
            escrever_seguro(if m { v.unsigned_abs() } else { v as u64 }, m, p, n, b)
        }
        fn $ui64toas(v: u64, p: *mut $T, n: usize, b: i32) -> i32 { escrever_seguro(v, false, p, n, b) }
    } };
}
numeros!(u8; strtol strtoul strtoll strtoull _strtoi64 _strtoui64 _strtoi64_l _strtoui64_l strtoimax strtoumax
    strtod strtof strtold _strtod_l atoi atol atoll _atoi64 atof
    _itoa _ltoa _ultoa _i64toa _ui64toa _itoa_s _ltoa_s _ultoa_s _i64toa_s _ui64toa_s);
numeros!(u16; wcstol wcstoul wcstoll wcstoull _wcstoi64 _wcstoui64 _wcstoi64_l _wcstoui64_l wcstoimax wcstoumax
    wcstod wcstof wcstold _wcstod_l _wtoi _wtol _wtoll _wtoi64 _wtof
    _itow _ltow _ultow _i64tow _ui64tow _itow_s _ltow_s _ultow_s _i64tow_s _ui64tow_s);

/// Lê um caractere do texto curto. `Ok(tamanho, valor)`; `Err(true)` se só falta o resto.
pub unsafe fn largo(s: *const u8, n: usize) -> Result<(usize, u32), bool> {
    if n == 0 {
        return Err(true);
    }
    let c = *s;
    if IDIOMA.ler() != UTF8 || c < 128 {
        if sem_letra(c) {
            return Err(false);
        }
        if comeca(c) {
            if n < 2 {
                return Err(true);
            }
            let b = [c, *s.add(1)];
            return par(b, true).map(|l| (2, l as u32)).ok_or(false);
        }
        return Ok((1, larga(c) as u32));
    }
    let quer = match c {
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => return Err(false),
    };
    let b = core::slice::from_raw_parts(s, quer.min(n));
    match core::str::from_utf8(b) {
        Ok(t) => t.chars().next().map(|l| (quer, l as u32)).ok_or(false),
        Err(e) => Err(e.error_len().is_none()),
    }
}

/// Como `largo`, mas o par de bytes que não é letra vira a de substituição, sem erro.
pub unsafe fn largo_solto(s: *const u8, n: usize) -> Result<(usize, u32), bool> {
    if n > 1 && IDIOMA.ler() != UTF8 && comeca(*s) && *s.add(1) != 0 {
        return Ok((2, par([*s, *s.add(1)], false).unwrap_or(0) as u32));
    }
    largo(s, n)
}

/// Começo de uma letra UTF-8 que chegou partida.
#[derive(Clone, Copy, Default)]
pub struct Partida {
    b: [u8; 4],
    n: usize,
}
/// `mbtowc` guarda a letra partida de uma chamada para a outra; `mblen`, não.
pub static PARTIDA: Global<Partida> = Global::new(Partida { b: [0; 4], n: 0 });
pub unsafe fn um_largo(g: &mut Partida, d: *mut u16, s: *const u8, n: usize) -> i32 {
    if s.is_null() || n == 0 {
        *g = Partida::default();
        return 0;
    }
    let por = |c: u16| {
        if !d.is_null() {
            *d = c
        }
    };
    if *s == 0 {
        por(0);
        return 0;
    }
    if IDIOMA.ler() != UTF8 || g.n == 0 && *s < 128 {
        if comeca(*s) {
            // Página de dois bytes: o segundo tem de estar aqui. Observado: se o par não é uma letra,
            // vem a de substituição, sem erro.
            if n < 2 || *s.add(1) == 0 {
                anotar(EILSEQ);
                return -1;
            }
            por(par([*s, *s.add(1)], false).unwrap_or(0));
            return 2;
        }
        por(larga(*s));
        if sem_letra(*s) {
            anotar(EILSEQ);
            return -1;
        }
        return 1;
    }
    let falha = |g: &mut Partida| {
        *g = Partida::default();
        anotar(EILSEQ);
        -1
    };
    let mut t = *g;
    let mut usados = 0;
    loop {
        let quer = match t.b[0] {
            _ if t.n == 0 => 1,
            0xc0..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf7 => 4,
            _ => return falha(g),
        };
        if t.n == quer {
            break;
        }
        // Falta um pedaço: não é erro, e a próxima chamada continua daqui.
        if usados == n {
            *g = t;
            return -1;
        }
        let c = *s.add(usados);
        if t.n > 0 && c & 0xc0 != 0x80 {
            return falha(g);
        }
        t.b[t.n] = c;
        t.n += 1;
        usados += 1;
    }
    let Ok(l) = core::str::from_utf8(&t.b[..t.n]) else {
        return falha(g);
    };
    *g = Partida::default();
    // Fora do plano básico não cabe numa unidade só: fica a letra de substituição.
    por(l
        .chars()
        .next()
        .and_then(|l| u16::try_from(l as u32).ok())
        .unwrap_or(0xfffd));
    usados as i32
}

pub unsafe fn curtos_para_largos(d: *mut u16, s: *const u8, max: usize) -> Option<usize> {
    let (mut i, mut n) = (0, 0);
    while d.is_null() || n < max {
        if *s.add(i) == 0 {
            if !d.is_null() {
                *d.add(n) = 0
            }
            break;
        }
        let Ok((k, c)) = largo(s.add(i), tamanho_ate(s.add(i), 4)) else {
            anotar(EILSEQ);
            // Observado: a página simples escreve até a letra ruim e então apaga a primeira.
            if !d.is_null() && simples() {
                let c = *s.add(i);
                if !comeca(c) {
                    *d.add(n) = larga(c)
                } else if *s.add(i + 1) != 0 {
                    *d.add(n) = par([c, *s.add(i + 1)], false).unwrap_or(0)
                }
                *d = 0
            } else if !d.is_null() && n == 0 {
                *d = 0
            }
            return None;
        };
        i += k;
        let mut p = [0; 2];
        let quantos = if c < 0x10000 {
            p[0] = c as u16;
            1
        } else {
            char::from_u32(c)?.encode_utf16(&mut p).len()
        };
        if !d.is_null() && n + quantos > max {
            break;
        }
        for u in &p[..quantos] {
            if !d.is_null() {
                *d.add(n) = *u
            }
            n += 1
        }
    }
    Some(n)
}
/// Uma página de um byte por letra, fora o idioma "C".
fn simples() -> bool {
    !matches!(IDIOMA.ler(), 0 | UTF8)
}
pub unsafe fn largos_para_curtos(d: *mut u8, s: *const u16, max: usize) -> Option<usize> {
    let (mut i, mut n) = (0, 0);
    // Observado: numa página simples o texto vai até o fim, com `?` no que faltou, e só então falha.
    let mut faltou = false;
    let fim = |n, faltou| {
        if faltou {
            anotar(EILSEQ)
        }
        (!faltou).then_some(n)
    };
    loop {
        let mut c = *s.add(i) as u32;
        i += 1;
        if !d.is_null() && n >= max {
            return fim(n, faltou);
        }
        if c == 0 {
            if !d.is_null() {
                *d.add(n) = 0
            }
            return fim(n, faltou);
        }
        if IDIOMA.ler() == UTF8
            && (0xd800..0xdc00).contains(&c)
            && (0xdc00..0xe000).contains(&(*s.add(i) as u32))
        {
            c = 0x10000 + ((c - 0xd800) << 10) + *s.add(i) as u32 - 0xdc00;
            i += 1;
        }
        let mut t = [0; 4];
        let k = match curto(c, &mut t) {
            Some(k) => k,
            None if simples() => {
                faltou = true;
                t[0] = b'?';
                1
            }
            None => {
                anotar(EILSEQ);
                return None;
            }
        };
        if !d.is_null() {
            if n + k > max {
                return fim(n, faltou);
            }
            for j in 0..k {
                *d.add(n + j) = t[j]
            }
        }
        n += k;
    }
}

api! {
    fn mblen(s: *const u8, n: usize) -> i32 {
        if IDIOMA.ler() != UTF8 && !s.is_null() && n > 0 && *s != 0 {
            // Observado: nas páginas simples ela valida o par e não mexe no `errno`.
            return largo(s, n).map_or(-1, |x| x.0 as i32);
        }
        um_largo(&mut Partida::default(), null_mut(), s, n)
    }
    fn mbtowc(d: *mut u16, s: *const u8, n: usize) -> i32 { um_largo(&mut *PARTIDA.p(), d, s, n) }
    fn mbstowcs(d: *mut u16, s: *const u8, n: usize) -> usize {
        if !d.is_null() && n == 0 { return 0; }
        exigir!(!s.is_null(), usize::MAX); curtos_para_largos(d, s, n).unwrap_or(usize::MAX)
    }
    fn wcstombs(d: *mut u8, s: *const u16, n: usize) -> usize {
        if !d.is_null() && n == 0 { return 0; }
        exigir!(!s.is_null(), usize::MAX); largos_para_curtos(d, s, n).unwrap_or(usize::MAX)
    }
    fn mbstowcs_s(quantos: *mut usize, d: *mut u16, cabe: usize, s: *const u8, max: usize) -> i32 {
        exigir!(d.is_null() == (cabe == 0), EINVAL);
        if !d.is_null() { *d = 0 }
        if !quantos.is_null() { *quantos = 0 }
        exigir!(!s.is_null(), EINVAL);
        let Some(n) = curtos_para_largos(null_mut(), s, 0) else { return EILSEQ };
        if d.is_null() { if !quantos.is_null() { *quantos = n + 1 } return 0; }
        let leva = n.min(max);
        let (leva, r) = if leva < cabe { (leva, 0) } else if max == usize::MAX { (cabe - 1, STRUNCATE) } else {
            curtos_para_largos(d, s, cabe); *d = 0;
            invalido(ERANGE); return ERANGE;
        };
        curtos_para_largos(d, s, leva);
        *d.add(leva) = 0;
        if !quantos.is_null() { *quantos = leva + 1 }
        r
    }
    fn wcstombs_s(quantos: *mut usize, d: *mut u8, cabe: usize, s: *const u16, max: usize) -> i32 {
        exigir!(d.is_null() == (cabe == 0), EINVAL);
        if !d.is_null() { *d = 0 }
        if !quantos.is_null() { *quantos = 0 }
        exigir!(!s.is_null(), EINVAL);
        if d.is_null() {
            let Some(n) = largos_para_curtos(null_mut(), s, 0) else { return EILSEQ };
            if !quantos.is_null() { *quantos = n + 1 }
            return 0;
        }
        let limite = max.min(cabe);
        let Some(leva) = largos_para_curtos(d, s, limite) else { *d = 0; return EILSEQ };
        if leva == cabe {
            if max != usize::MAX { *d = 0; invalido(ERANGE); return ERANGE; }
            *d.add(cabe - 1) = 0;
            if !quantos.is_null() { *quantos = cabe }
            return STRUNCATE;
        }
        *d.add(leva) = 0;
        if !quantos.is_null() { *quantos = leva + 1 }
        0
    }
    fn wctomb(d: *mut u8, c: u16) -> i32 {
        if d.is_null() { return 0; }
        let mut t = [0; 4];
        match curto(c as u32, &mut t) {
            Some(k) => { for (j, b) in t[..k].iter().enumerate() { *d.add(j) = *b } k as i32 }
            None => { match IDIOMA.ler() { 0 => *d = 0, UTF8 => {} _ => *d = b'?' } anotar(EILSEQ); -1 }
        }
    }
    fn wctomb_s(quantos: *mut i32, d: *mut u8, cabe: usize, c: u16) -> i32 {
        if d.is_null() && cabe > 0 { if !quantos.is_null() { *quantos = 0 } return 0; }
        if !quantos.is_null() { *quantos = -1 }
        let mut t = [0; 4];
        let Some(k) = curto(c as u32, &mut t) else {
            anotar(EILSEQ);
            match IDIOMA.ler() {
                // Observado: metade de um par falha só no tamanho.
                UTF8 => return 0,
                0 => d.write_bytes(0, cabe),
                _ if cabe > 0 => *d = b'?',
                _ => {}
            }
            return EILSEQ;
        };
        exigir!(k <= cabe, ERANGE, ERANGE);
        for (j, b) in t[..k].iter().enumerate() { *d.add(j) = *b }
        if !quantos.is_null() { *quantos = k as i32 }
        0
    }
    fn btowc(c: i32) -> u16 { if c == -1 || c as u8 >= 128 && IDIOMA.ler() == UTF8 || comeca(c as u8) || sem_letra(c as u8) { 0xffff } else { larga(c as u8) } }
    fn wctob(c: u16) -> i32 {
        if c == 0xffff { return -1; }
        let mut t = [0; 4];
        match curto(c as u32, &mut t) {
            Some(1) => t[0] as i8 as i32,
            Some(_) => -1,
            None => { anotar(EILSEQ); -1 }
        }
    }
    fn abs(v: i32) -> i32 { v.wrapping_abs() }
    fn labs(v: i32) -> i32 { v.wrapping_abs() }
    fn llabs(v: i64) -> i64 { v.wrapping_abs() }
    fn _abs64(v: i64) -> i64 { v.wrapping_abs() }
    fn imaxabs(v: i64) -> i64 { v.wrapping_abs() }
    fn div(a: i32, b: i32) -> u64 { (a % b) as u32 as u64 * (1 << 32) + (a / b) as u32 as u64 }
    fn ldiv(a: i32, b: i32) -> u64 { div(a, b) }
    fn lldiv(r: *mut [i64; 2], a: i64, b: i64) -> *mut [i64; 2] { *r = [a / b, a % b]; r }
    fn imaxdiv(r: *mut [i64; 2], a: i64, b: i64) -> *mut [i64; 2] { lldiv(r, a, b) }
    fn _byteswap_ushort(v: u16) -> u16 { v.swap_bytes() }
    fn _byteswap_ulong(v: u32) -> u32 { v.swap_bytes() }
    fn _byteswap_uint64(v: u64) -> u64 { v.swap_bytes() }
    fn _rotl(v: u32, n: i32) -> u32 { v.rotate_left(n as u32 & 31) }
    fn _rotr(v: u32, n: i32) -> u32 { v.rotate_right(n as u32 & 31) }
    fn _lrotl(v: u32, n: i32) -> u32 { v.rotate_left(n as u32 & 31) }
    fn _lrotr(v: u32, n: i32) -> u32 { v.rotate_right(n as u32 & 31) }
    fn _rotl64(v: u64, n: i32) -> u64 { v.rotate_left(n as u32 & 63) }
    fn _rotr64(v: u64, n: i32) -> u64 { v.rotate_right(n as u32 & 63) }
    fn srand(s: u32) { (*eu()).sorte = s }
    fn rand() -> i32 {
        let t = eu();
        (*t).sorte = (*t).sorte.wrapping_mul(214013).wrapping_add(2531011);
        ((*t).sorte >> 16 & 0x7fff) as i32
    }
}
