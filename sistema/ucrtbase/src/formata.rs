//! `printf` e parentes. O mesmo código escreve texto curto e largo.

use crate::base::*;
use crate::converte::{largo, largo_solto};
use crate::costumes::ponto;
use crate::letras::{curto, IDIOMA, UTF8};
use crate::texto::*;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

/// Lista de argumentos variáveis: na convenção x64, são posições de 8 bytes em seguida.
#[derive(Clone, Copy)]
pub struct Args(pub *const u64);
impl Args {
    pub unsafe fn pegar(&mut self) -> u64 {
        let v = self.0.read_unaligned();
        self.0 = self.0.add(1);
        v
    }
}

const OP_SEM_ZERO: u64 = 1;
const OP_PADRAO: u64 = 2;
const OP_LARGO_ANTIGO: u64 = 4;
const OP_TRES_DIGITOS: u64 = 16;
const OP_ARREDONDA_PAR: u64 = 32;

/// Marca nossa: as funções terminadas em `_s` recusam conversão desconhecida ou incompleta.
pub const OP_RIGOROSO: u64 = 1 << 40;

const ESQUERDA: u8 = 1;
const MAIS: u8 = 2;
const VAZIO: u8 = 4;
const ALTERNATIVA: u8 = 8;
const ZERO: u8 = 16;

/// Quem recebe as letras. Devolve falso se não conseguir.
pub type Saida<'a> = dyn FnMut(u16) -> bool + 'a;

/// Soma um na última casa de um número em texto, que pode ter um ponto.
fn somar(t: &mut Vec<u8>) {
    for d in t.iter_mut().rev().filter(|d| **d != b'.') {
        if *d != b'9' {
            *d += 1;
            return;
        }
        *d = b'0';
    }
    t.insert(0, b'1');
}

/// Corrige um empate exato: fora do modo padrão, ele arredonda para longe do zero.
/// `gerar(k)` dá o número com `k` casas, e o empate só existe se a casa seguinte for a última.
fn desempatar(casas: usize, gerar: impl Fn(usize) -> Vec<u8>) -> Option<Vec<u8>> {
    if gerar(casas + 1).last() != Some(&b'5') {
        return None;
    }
    let mut t = gerar(TODAS_AS_CASAS);
    let corte = t.len() - (TODAS_AS_CASAS - casas);
    if t[corte] != b'5' || t[corte + 1..].iter().any(|b| *b != b'0') {
        return None;
    }
    t.truncate(corte);
    somar(&mut t);
    Some(t)
}
/// Nenhum número de 64 bits tem mais casas decimais do que isso.
const TODAS_AS_CASAS: usize = 1100;

/// Dígitos decimais e expoente de `v`, com `n` casas depois do primeiro dígito.
fn digitos(v: f64, n: usize, par: bool) -> (Vec<u8>, i32) {
    let quer = n.min(TODAS_AS_CASAS);
    let gerar = |casas: usize| {
        let mut t = String::new();
        let _ = write!(t, "{v:.casas$e}");
        let i = t.rfind('e').unwrap_or(t.len());
        let e = t
            .get(i + 1..)
            .and_then(|e| e.parse::<i32>().ok())
            .unwrap_or(0);
        t.truncate(i);
        t.retain(|c| c != '.');
        (t.into_bytes(), e)
    };
    let (mut d, mut e) = gerar(quer);
    if !par && quer < TODAS_AS_CASAS {
        if let Some(t) = desempatar(quer, |k| gerar(k).0) {
            d = t;
            e = gerar(TODAS_AS_CASAS).1 + (d.len() > quer + 1) as i32;
        }
    }
    d.resize(n + 1, b'0');
    (d, e)
}

/// `v` com `casas` depois do ponto.
pub fn fixo(v: f64, casas: usize, par: bool) -> String {
    let quer = casas.min(TODAS_AS_CASAS);
    let gerar = |k: usize| alloc::format!("{v:.k$}").into_bytes();
    let mut t = None;
    if !par && quer < TODAS_AS_CASAS {
        t = desempatar(quer, gerar)
    }
    let mut t: String = t
        .unwrap_or_else(|| gerar(quer))
        .iter()
        .map(|b| *b as char)
        .collect();
    if t.ends_with('.') {
        t.pop();
    }
    t.push_str(&zeros(casas - quer));
    t
}
/// O ponto decimal vira o do idioma.
fn pontuar(b: u8) -> u16 {
    if b == b'.' {
        ponto()
    } else {
        b as u16
    }
}
fn zeros(n: usize) -> String {
    core::iter::repeat_n('0', n).collect()
}

fn expoente(t: &mut String, letra: char, e: i32, tres: bool) {
    let _ = write!(t, "{letra}{}", if e < 0 { '-' } else { '+' });
    let _ = if tres {
        write!(t, "{:03}", e.abs())
    } else {
        write!(t, "{:02}", e.abs())
    };
}

/// Texto de um número real sem sinal. `tipo` é a letra da conversão.
fn texto_real(v: f64, tipo: u8, casas: Option<usize>, alternativa: bool, op: u64) -> String {
    let maiuscula = tipo.is_ascii_uppercase();
    let par = op & OP_ARREDONDA_PAR != 0;
    let tres = op & OP_TRES_DIGITOS != 0;
    let letra = if maiuscula { 'E' } else { 'e' };
    let mut t = String::new();
    match tipo | 32 {
        b'f' => {
            let casas = casas.unwrap_or(6);
            t.push_str(&fixo(v, casas, par));
            if casas == 0 && alternativa {
                t.push('.')
            }
        }
        b'e' => {
            let casas = casas.unwrap_or(6);
            let (d, e) = if v == 0.0 {
                (alloc::vec![b'0'; casas + 1], 0)
            } else {
                digitos(v, casas, par)
            };
            t.push(d[0] as char);
            if casas > 0 || alternativa {
                t.push('.')
            }
            t.extend(d[1..].iter().map(|b| *b as char));
            expoente(&mut t, letra, e, tres);
        }
        b'g' => {
            let p = casas.unwrap_or(6).max(1);
            let (d, e) = if v == 0.0 {
                (alloc::vec![b'0'; p], 0)
            } else {
                digitos(v, p - 1, par)
            };
            let mut d: String = d.iter().map(|b| *b as char).collect();
            if !alternativa {
                let n = d.trim_end_matches('0').len().max(1);
                d.truncate(n);
            }
            if e < -4 || e >= p as i32 {
                t.push_str(&d[..1]);
                if d.len() > 1 || alternativa {
                    t.push('.')
                }
                t.push_str(&d[1..]);
                expoente(&mut t, letra, e, tres);
            } else if e < 0 {
                t.push_str("0.");
                t.push_str(&zeros((-e - 1) as usize));
                t.push_str(&d);
            } else {
                let i = e as usize + 1;
                while d.len() < i {
                    d.push('0')
                }
                t.push_str(&d[..i]);
                if d.len() > i || alternativa {
                    t.push('.')
                }
                t.push_str(&d[i..]);
            }
        }
        _ => {
            let bits = v.to_bits();
            let mut m = bits & ((1 << 52) - 1);
            let mut e = (bits >> 52 & 0x7ff) as i32 - 1023;
            if e == -1023 {
                if m == 0 {
                    e = 0
                } else {
                    e = -1022
                }
            } else {
                m |= 1 << 52
            }
            let casas = casas.unwrap_or(13);
            if casas < 13 {
                let fora = 52 - 4 * casas as u32;
                let (r, meio) = (m & ((1 << fora) - 1), 1u64 << (fora - 1));
                m >>= fora;
                if r > meio || r == meio && (!par || m & 1 == 1) {
                    m += 1
                }
                m <<= fora;
            }
            let _ = write!(t, "0x{}", m >> 52);
            if casas > 0 || alternativa {
                t.push('.')
            }
            let _ = write!(
                t,
                "{}",
                &alloc::format!("{:013x}", m & ((1 << 52) - 1))[..casas.min(13)]
            );
            t.push_str(&zeros(casas.saturating_sub(13)));
            let _ = write!(t, "p{}{}", if e < 0 { '-' } else { '+' }, e.abs());
            if maiuscula {
                t.make_ascii_uppercase()
            }
        }
    }
    t
}

fn especial(v: f64, maiuscula: bool) -> &'static str {
    const PARADO: u64 = 1 << 51;
    let m = v.to_bits() & ((1 << 52) - 1);
    match (m, maiuscula) {
        (0, false) => "inf",
        (0, true) => "INF",
        (PARADO, _) if v.is_sign_negative() => {
            if maiuscula {
                "NAN(IND)"
            } else {
                "nan(ind)"
            }
        }
        (m, false) if m & PARADO == 0 => "nan(snan)",
        (m, true) if m & PARADO == 0 => "NAN(SNAN)",
        (_, false) => "nan",
        (_, true) => "NAN",
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Tamanho {
    Nenhum,
    HH,
    H,
    L,
    LL,
    Largo,
}

/// Escreve o modelo já preenchido. Devolve quantas letras, ou `None` em erro.
pub unsafe fn formatar<T: Letra>(
    op: u64,
    modelo: *const T,
    mut args: Args,
    sai: &mut Saida,
) -> Option<i32> {
    let largo_aqui = size_of::<T>() == 2;
    let mut total: usize = 0;
    let mut p = modelo;
    macro_rules! solta {
        ($c:expr) => {{
            if !sai($c) {
                return None;
            }
            total += 1;
        }};
    }
    loop {
        let c = (*p).n();
        if c == 0 {
            break;
        }
        p = p.add(1);
        if c != b'%' as u16 {
            solta!(c);
            continue;
        }
        if (*p).n() == b'%' as u16 {
            solta!(c);
            p = p.add(1);
            continue;
        }
        let mut m = 0u8;
        loop {
            m |= match (*p).n() as u8 {
                b'-' => ESQUERDA,
                b'+' => MAIS,
                b' ' => VAZIO,
                b'#' => ALTERNATIVA,
                b'0' => ZERO,
                _ => break,
            };
            p = p.add(1);
        }
        let mut numero = |p: &mut *const T| -> Option<i32> {
            if (**p).n() == b'*' as u16 {
                *p = p.add(1);
                return Some(args.pegar() as i32);
            }
            let mut v = 0i32;
            while (48..=57).contains(&(**p).n()) {
                v = v.checked_mul(10)?.checked_add((**p).n() as i32 - 48)?;
                *p = p.add(1);
            }
            Some(v)
        };
        let Some(mut largura) = numero(&mut p) else {
            return None;
        };
        if largura < 0 {
            m |= ESQUERDA;
            largura = largura.wrapping_neg()
        }
        let mut casas = None;
        if (*p).n() == b'.' as u16 {
            p = p.add(1);
            let Some(v) = numero(&mut p) else { return None };
            casas = usize::try_from(v).ok();
        }
        let mut t = Tamanho::Nenhum;
        let ver = |i: usize| (*p.add(i)).n() as u8;
        let anda = match ver(0) {
            b'h' if ver(1) == b'h' => {
                t = Tamanho::HH;
                2
            }
            b'h' => {
                t = Tamanho::H;
                1
            }
            b'l' if ver(1) == b'l' => {
                t = Tamanho::LL;
                2
            }
            b'l' => {
                t = Tamanho::L;
                1
            }
            b'L' => {
                t = Tamanho::Nenhum;
                1
            }
            b'w' => {
                t = Tamanho::Largo;
                1
            }
            b'j' | b'z' | b't' => {
                t = Tamanho::LL;
                1
            }
            b'I' if ver(1) == b'6' && ver(2) == b'4' => {
                t = Tamanho::LL;
                3
            }
            b'I' if ver(1) == b'3' && ver(2) == b'2' => {
                t = Tamanho::Nenhum;
                3
            }
            b'I' => {
                t = Tamanho::LL;
                1
            }
            _ => 0,
        };
        p = p.add(anda);
        let tipo = (*p).n();
        if op & OP_RIGOROSO != 0
            && (tipo > 127 || !b"diuoxXpneEfFgGaAcCsSZ".contains(&(tipo as u8)))
        {
            invalido(EINVAL);
            return None;
        }
        if tipo == 0 {
            break;
        }
        p = p.add(1);
        // Conversão desconhecida: sai a própria letra.
        if tipo > 127 {
            solta!(tipo);
            continue;
        }
        let tipo = tipo as u8;

        let mut antes = String::new();
        let mut corpo: Vec<u16> = Vec::new();
        // Largura do corpo, quando não é o número de unidades escritas.
        let mut medida = None;
        let mut quebrou = false;
        let mut com_zeros = m & ZERO != 0 && m & ESQUERDA == 0;
        let sinal = |menos: bool| {
            if menos {
                "-"
            } else if m & MAIS != 0 {
                "+"
            } else if m & VAZIO != 0 {
                " "
            } else {
                ""
            }
        };
        match tipo {
            b'd' | b'i' | b'u' | b'o' | b'x' | b'X' | b'p' => {
                let bruto = args.pegar();
                let com_sinal = matches!(tipo, b'd' | b'i');
                if tipo == b'p' {
                    t = Tamanho::LL;
                    casas = Some(16)
                }
                let v = match (t, com_sinal) {
                    (Tamanho::LL, _) => bruto as i64,
                    (Tamanho::HH, true) => bruto as i8 as i64,
                    (Tamanho::HH, false) => bruto as u8 as i64,
                    (Tamanho::H, true) => bruto as i16 as i64,
                    (Tamanho::H, false) => bruto as u16 as i64,
                    (_, true) => bruto as i32 as i64,
                    (_, false) => bruto as u32 as i64,
                };
                let (menos, mut v) = if com_sinal {
                    (v < 0, v.unsigned_abs())
                } else {
                    (false, v as u64)
                };
                let base = match tipo {
                    b'o' => 8,
                    b'x' | b'X' | b'p' => 16,
                    _ => 10,
                };
                let nulo = v == 0;
                let mut d = Vec::new();
                while v > 0 {
                    let k = (v % base) as u8;
                    d.push(if k < 10 {
                        48 + k
                    } else if tipo == b'x' {
                        87 + k
                    } else {
                        55 + k
                    });
                    v /= base;
                }
                if casas.is_some() {
                    com_zeros = false
                }
                while d.len() < casas.unwrap_or(1) {
                    d.push(b'0')
                }
                if m & ALTERNATIVA != 0 {
                    if tipo == b'o' && d.last() != Some(&b'0') {
                        d.push(b'0')
                    }
                    if base == 16 && !nulo && tipo != b'p' {
                        antes.push_str(if tipo == b'x' { "0x" } else { "0X" })
                    }
                }
                if com_sinal {
                    antes.push_str(sinal(menos))
                }
                corpo.extend(d.iter().rev().map(|b| *b as u16));
            }
            b'e' | b'E' | b'f' | b'F' | b'g' | b'G' | b'a' | b'A' => {
                let v = f64::from_bits(args.pegar());
                antes.push_str(sinal(v.is_sign_negative()));
                if v.is_finite() {
                    let mut s = texto_real(
                        f64::from_bits(v.to_bits() & (u64::MAX >> 1)),
                        tipo,
                        casas,
                        m & ALTERNATIVA != 0,
                        op,
                    );
                    if tipo | 32 == b'a' {
                        antes.push_str(&s[..2]);
                        s.drain(..2);
                    }
                    corpo.extend(s.bytes().map(pontuar));
                } else {
                    let pontuado = casas == Some(0) && m & ALTERNATIVA != 0 && tipo | 32 != b'g';
                    com_zeros &= pontuado && v.is_sign_negative();
                    let mut s = String::from(especial(v, tipo.is_ascii_uppercase()));
                    // Manter o ponto com zero casas põe um ponto depois da primeira letra, até do sinal.
                    if pontuado {
                        s.insert(!v.is_sign_negative() as usize, '.');
                        if v.is_sign_negative() && tipo | 32 == b'a' {
                            antes.push_str(if tipo == b'a' { "0x" } else { "0X" });
                        }
                    }
                    corpo.extend(s.bytes().map(pontuar));
                }
            }
            b'c' | b'C' | b's' | b'S' | b'Z' => {
                let trocado = tipo.is_ascii_uppercase() && tipo != b'Z';
                let e_largo = match t {
                    Tamanho::L | Tamanho::Largo => true,
                    Tamanho::H | Tamanho::HH => false,
                    _ if op & OP_LARGO_ANTIGO != 0 && largo_aqui => !trocado,
                    _ => trocado,
                };
                if tipo | 32 == b'c' {
                    let c = args.pegar();
                    if e_largo && !largo_aqui {
                        let mut b = [0; 4];
                        match curto(c as u16 as u32, &mut b) {
                            Some(n) => corpo.extend(b[..n].iter().map(|b| *b as u16)),
                            None => {
                                anotar(EILSEQ);
                                continue;
                            }
                        }
                    } else if e_largo {
                        corpo.push(c as u16)
                    } else if largo_aqui {
                        let b = [c as u8, 0];
                        if let Ok((_, c)) = largo(b.as_ptr(), 1) {
                            corpo.push(c as u16)
                        } else {
                            anotar(EILSEQ);
                            continue;
                        }
                    } else {
                        corpo.push(c as u8 as u16)
                    }
                } else {
                    let limite = casas.unwrap_or(usize::MAX);
                    let mut s = args.pegar();
                    if tipo == b'Z' && s != 0 {
                        // Texto contado: tamanho em bytes, espaço e ponteiro.
                        let n = *(s as *const u16) as usize;
                        let q = *((s + 8) as *const u64);
                        if q == 0 {
                            corpo.extend("(null)".bytes().take(limite).map(u16::from))
                        } else if e_largo {
                            for i in 0..(n / 2).min(limite) {
                                corpo.push(*(q as *const u16).add(i))
                            }
                        } else {
                            for i in 0..n.min(limite) {
                                corpo.push(*(q as *const u8).add(i) as u16)
                            }
                        }
                    } else if s == 0 {
                        s = c"(null)".as_ptr() as u64;
                        corpo.extend(
                            core::slice::from_raw_parts(s as *const u8, 6.min(limite))
                                .iter()
                                .map(|b| *b as u16),
                        );
                    } else if e_largo {
                        let mut q = s as *const u16;
                        let fim = q.add(tamanho_ate(q, limite));
                        if !largo_aqui {
                            medida = Some(fim.offset_from(q) as usize)
                        }
                        while q < fim {
                            if largo_aqui {
                                corpo.push(*q);
                                q = q.add(1);
                                continue;
                            }
                            let mut c = *q as u32;
                            if IDIOMA.ler() == UTF8 && c & 0xfc00 == 0xd800 {
                                if q.add(1) == fim {
                                    break;
                                }
                                c = 0x10000 + ((c - 0xd800) << 10) + *q.add(1) as u32 - 0xdc00;
                                q = q.add(1);
                            }
                            let mut b = [0; 4];
                            let Some(n) = curto(c, &mut b) else {
                                anotar(EILSEQ);
                                quebrou = true;
                                break;
                            };
                            corpo.extend(b[..n].iter().map(|b| *b as u16));
                            q = q.add(1);
                        }
                    } else {
                        let mut q = s as *const u8;
                        let mut letras = 0;
                        while letras < limite && *q != 0 {
                            letras += 1;
                            if !largo_aqui {
                                corpo.push(*q as u16);
                                q = q.add(1);
                                continue;
                            }
                            let Ok((n, c)) = largo_solto(q, tamanho_ate(q, 4)) else {
                                anotar(EILSEQ);
                                return None;
                            };
                            let mut b = [0; 2];
                            match char::from_u32(c) {
                                Some(l) => corpo.extend(l.encode_utf16(&mut b).iter()),
                                None => corpo.push(c as u16),
                            }
                            q = q.add(n);
                        }
                    }
                }
            }
            _ => {
                solta!(tipo as u16);
                continue;
            }
        }
        let ocupa = antes.len() + medida.unwrap_or(corpo.len());
        let falta = (largura as usize).saturating_sub(ocupa);
        if m & ESQUERDA == 0 && !com_zeros {
            for _ in 0..falta {
                solta!(32)
            }
        }
        for b in antes.bytes() {
            solta!(b as u16)
        }
        if com_zeros {
            for _ in 0..falta {
                solta!(48)
            }
        }
        for c in corpo {
            solta!(c)
        }
        if quebrou {
            return None;
        }
        if m & ESQUERDA != 0 {
            for _ in 0..falta {
                solta!(32)
            }
        }
    }
    i32::try_from(total).ok()
}

unsafe fn em_texto<T: Letra>(op: u64, d: *mut T, cabe: usize, modelo: *const T, args: Args) -> i32 {
    exigir!(!modelo.is_null() && (cabe == 0 || !d.is_null()), -1);
    let mut n = 0;
    let r = formatar(op, modelo, args, &mut |c| {
        if n < cabe && !d.is_null() {
            *d.add(n) = T::de(c)
        }
        n += 1;
        // Só o modo padrão continua contando depois que o espaço acaba.
        n <= cabe || d.is_null() || op & OP_PADRAO != 0
    });
    if d.is_null() {
        return r.unwrap_or(-1);
    }
    if r.is_none() && op & OP_PADRAO != 0 {
        if cabe > 0 {
            *d = T::de(0)
        }
        return -1;
    }
    let r = r.unwrap_or(-1);
    if op & OP_SEM_ZERO != 0 {
        if n < cabe {
            *d.add(n) = T::de(0)
        }
        return r;
    }
    if op & OP_PADRAO != 0 {
        if cabe > 0 {
            *d.add(n.min(cabe - 1)) = T::de(0)
        }
        return r;
    }
    if cabe == 0 {
        return -1;
    }
    *d.add(n.min(cabe - 1)) = T::de(0);
    if n >= cabe {
        -2
    } else {
        r
    }
}
unsafe fn em_texto_seguro<T: Letra>(
    op: u64,
    d: *mut T,
    cabe: usize,
    modelo: *const T,
    args: Args,
) -> i32 {
    exigir!(!modelo.is_null() && !d.is_null() && cabe > 0, -1);
    let r = em_texto(op | OP_RIGOROSO, d, cabe, modelo, args);
    if r < 0 {
        *d = T::de(0)
    }
    exigir!(r != -2, ERANGE, -1);
    r
}
unsafe fn em_texto_cortado<T: Letra>(
    op: u64,
    d: *mut T,
    cabe: usize,
    max: usize,
    modelo: *const T,
    args: Args,
) -> i32 {
    exigir!(!modelo.is_null(), -1);
    if max == 0 && d.is_null() && cabe == 0 {
        return 0;
    }
    exigir!(!d.is_null() && cabe > 0, -1);
    let limite = if cabe > max { max + 1 } else { cabe };
    let r = em_texto(op | OP_RIGOROSO, d, limite, modelo, args);
    if max >= cabe {
        *d.add(cabe - 1) = T::de(0)
    }
    if r != -2 {
        if r < 0 {
            *d = T::de(0)
        }
        return r;
    }
    if max == usize::MAX || cabe > max {
        return -1;
    }
    *d = T::de(0);
    invalido(ERANGE);
    -1
}

api! {
    fn __stdio_common_vsprintf(op: u64, d: *mut u8, n: usize, f: *const u8, _i: usize, a: *const u64) -> i32 { em_texto(op, d, n, f, Args(a)) }
    fn __stdio_common_vswprintf(op: u64, d: *mut u16, n: usize, f: *const u16, _i: usize, a: *const u64) -> i32 { em_texto(op, d, n, f, Args(a)) }
    fn __stdio_common_vsprintf_s(op: u64, d: *mut u8, n: usize, f: *const u8, _i: usize, a: *const u64) -> i32 { em_texto_seguro(op, d, n, f, Args(a)) }
    fn __stdio_common_vswprintf_s(op: u64, d: *mut u16, n: usize, f: *const u16, _i: usize, a: *const u64) -> i32 { em_texto_seguro(op, d, n, f, Args(a)) }
    fn __stdio_common_vsnprintf_s(op: u64, d: *mut u8, n: usize, max: usize, f: *const u8, _i: usize, a: *const u64) -> i32 { em_texto_cortado(op, d, n, max, f, Args(a)) }
    fn __stdio_common_vsnwprintf_s(op: u64, d: *mut u16, n: usize, max: usize, f: *const u16, _i: usize, a: *const u64) -> i32 { em_texto_cortado(op, d, n, max, f, Args(a)) }
}
