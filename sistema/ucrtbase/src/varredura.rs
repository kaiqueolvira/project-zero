//! `scanf` e parentes. O mesmo código lê texto curto e largo.

use crate::base::*;
use crate::converte::{largo_solto, real, Fonte};
use crate::costumes::ponto;
use crate::formata::Args;
use crate::letras::{algarismo, comeca, curto, espaco_em, IDIOMA, UTF8};
use crate::texto::*;
use alloc::vec::Vec;

const OP_SEGURO: u64 = 1;
const OP_LARGO_ANTIGO: u64 = 2;
/// No modo antigo, `%5c` aceita texto mais curto.
const OP_ANTIGO: u64 = 4;

/// Tira do texto até `max` unidades, contando o que passou.
/// O que a letra larga sem lugar na página deixa no destino; `false` na UTF-8, onde só falta a uma
/// metade de par.
fn falta_letra(t: &mut [u8; 4]) -> bool {
    t[0] = if IDIOMA.ler() == 0 { 0 } else { b'?' };
    IDIOMA.ler() != UTF8
}

struct Leitor<'a> {
    branco: fn(u16) -> bool,
    f: &'a mut dyn Fonte,
    lidos: i32,
    resta: usize,
}
impl Leitor<'_> {
    fn ver(&mut self) -> Option<u16> {
        if self.resta == 0 {
            None
        } else {
            self.f.ver()
        }
    }
    fn andar(&mut self) {
        self.f.andar();
        self.lidos += 1;
        self.resta -= 1
    }
    fn se(&mut self, f: impl Fn(u16) -> bool, v: &mut Vec<u16>) -> bool {
        match self.ver() {
            Some(c) if f(c) => {
                self.andar();
                v.push(c);
                true
            }
            _ => false,
        }
    }
    fn letra(&mut self, c: u8, v: &mut Vec<u16>) -> bool {
        self.se(|x| x < 128 && x as u8 | 32 == c, v)
    }
    fn palavra(&mut self, t: &str, v: &mut Vec<u16>) -> bool {
        t.bytes().all(|c| self.letra(c, v))
    }
    fn brancos(&mut self) {
        while self.f.ver().is_some_and(self.branco) {
            self.f.andar();
            self.lidos += 1
        }
    }

    /// Letras de um número real, enquanto ainda puderem formar um.
    fn real(&mut self, v: &mut Vec<u16>) -> bool {
        self.se(|c| c == 43 || c == 45, v);
        if self.letra(b'i', v) {
            if !self.palavra("nf", v) {
                return false;
            }
            return !self.letra(b'i', v) || self.palavra("nity", v);
        }
        if self.letra(b'n', v) {
            if !self.palavra("an", v) {
                return false;
            }
            if !self.se(|c| c == 40, v) {
                return true;
            }
            while self.se(
                |c| c == 95 || c < 128 && (c as u8).is_ascii_alphanumeric(),
                v,
            ) {}
            return self.se(|c| c == 41, v);
        }
        let mut hexa = false;
        let mut algum = false;
        if self.se(|c| c == 48, v) {
            algum = true;
            if self.letra(b'x', v) {
                hexa = true;
                algum = false
            }
        }
        let digito =
            |c: u16| algarismo(c).is_some() || hexa && c < 128 && (c as u8).is_ascii_hexdigit();
        while self.se(digito, v) {
            algum = true
        }
        if self.se(|c| c == ponto(), v) {
            while self.se(digito, v) {
                algum = true
            }
        }
        if !algum {
            return false;
        }
        if self.letra(if hexa { b'p' } else { b'e' }, v) {
            self.se(|c| c == 43 || c == 45, v);
            let mut n = 0;
            while self.se(|c| algarismo(c).is_some(), v) {
                n += 1
            }
            return n > 0;
        }
        true
    }
    /// Número inteiro: sinal e valor. `None` se não houver dígito.
    fn inteiro(&mut self, mut base: u64) -> Option<(bool, u64, bool)> {
        let mut v = Vec::new();
        let menos = self.se(|c| c == 45, &mut v) || {
            self.se(|c| c == 43, &mut v);
            false
        };
        let mut algum = false;
        if (base == 0 || base == 16) && self.se(|c| algarismo(c) == Some(0), &mut v) {
            algum = true;
            if self.letra(b'x', &mut v) {
                base = 16;
                algum = false
            } else if base == 0 {
                base = 8
            }
        }
        if base == 0 {
            base = 10
        }
        let mut n = 0u64;
        let mut estourou = false;
        while let Some(d) = self.ver().and_then(|c| match algarismo(c) {
            Some(d) => ((d as u64) < base).then_some(d),
            None => char::from_u32(c as u32)?.to_digit(base as u32),
        }) {
            self.andar();
            algum = true;
            match n.checked_mul(base).and_then(|n| n.checked_add(d as u64)) {
                Some(x) => n = x,
                None => estourou = true,
            }
        }
        algum.then_some((menos, n, estourou))
    }
}

unsafe fn conjunto<T: Letra>(p: &mut *const T) -> (bool, Vec<(u16, u16)>) {
    let fora = (**p).n() == b'^' as u16;
    if fora {
        *p = p.add(1)
    }
    let mut v = Vec::new();
    if (**p).n() == b']' as u16 {
        v.push((93, 93));
        *p = p.add(1)
    }
    loop {
        let c = (**p).n();
        if c == 0 || c == b']' as u16 {
            return (fora, v);
        }
        *p = p.add(1);
        let ate = (*p.add(1)).n();
        if (**p).n() == b'-' as u16 && ate != b']' as u16 && ate != 0 {
            v.push((c.min(ate), c.max(ate)));
            *p = p.add(2);
        } else {
            v.push((c, c))
        }
    }
}

pub unsafe fn varrer<T: Letra>(
    op: u64,
    f: &mut dyn Fonte,
    modelo: *const T,
    mut args: Args,
) -> i32 {
    let largo_aqui = size_of::<T>() == 2;
    let mut p = modelo;
    let branco = espaco_em::<T>;
    let mut l = Leitor {
        branco,
        f,
        lidos: 0,
        resta: usize::MAX,
    };
    let mut prontos = 0;
    let mut parou = true;
    let ruim = || {
        if op & OP_SEGURO != 0 {
            invalido(EINVAL)
        }
    };
    'fora: loop {
        let c = (*p).n();
        if c == 0 {
            parou = false;
            break;
        }
        l.resta = usize::MAX;
        if branco(c) {
            while branco((*p).n()) {
                p = p.add(1)
            }
            l.brancos();
            continue;
        }
        p = p.add(1);
        if c != b'%' as u16 || (*p).n() == b'%' as u16 {
            if c == b'%' as u16 {
                p = p.add(1)
            }
            match l.ver() {
                Some(x) if x == c => l.andar(),
                _ => break,
            }
            continue;
        }
        let mudo = (*p).n() == b'*' as u16;
        if mudo {
            p = p.add(1)
        }
        let mut largura = 0usize;
        let mut tem_largura = false;
        while let Some(d) = algarismo((*p).n()) {
            tem_largura = true;
            largura = largura.saturating_mul(10).saturating_add(d as usize);
            p = p.add(1)
        }
        if tem_largura && largura == 0 {
            ruim();
            break;
        }
        let mut bytes = 4;
        let mut texto_largo = None;
        let mut duplo = false;
        loop {
            match (*p).n() as u8 {
                b'h' => {
                    bytes = if bytes == 2 { 1 } else { 2 };
                    texto_largo = Some(false)
                }
                b'l' if (*p.add(1)).n() == b'l' as u16 => {
                    p = p.add(1);
                    bytes = 8
                }
                b'l' => {
                    duplo = true;
                    texto_largo = Some(true)
                }
                b'w' => texto_largo = Some(true),
                b'L' => duplo = true,
                b'j' | b'z' | b't' => bytes = 8,
                b'I' => {
                    bytes = 8;
                    if (*p.add(1)).n() == b'6' as u16 && (*p.add(2)).n() == b'4' as u16 {
                        p = p.add(2)
                    } else if (*p.add(1)).n() == b'3' as u16 && (*p.add(2)).n() == b'2' as u16 {
                        p = p.add(2);
                        bytes = 4
                    }
                }
                _ => break,
            }
            p = p.add(1);
        }
        let tipo = (*p).n() as u8;
        if tipo == 0 {
            ruim();
            break;
        }
        p = p.add(1);
        let mut lista = (false, Vec::new());
        if tipo == b'[' {
            if texto_largo == Some(false) {
                ruim();
                break;
            }
            lista = conjunto(&mut p);
            if (*p).n() == 0 {
                ruim();
                break;
            }
            p = p.add(1);
        } else if matches!(
            tipo,
            b'd' | b'i'
                | b'u'
                | b'o'
                | b'x'
                | b'X'
                | b'p'
                | b's'
                | b'S'
                | b'a'
                | b'A'
                | b'e'
                | b'E'
                | b'f'
                | b'F'
                | b'g'
                | b'G'
        ) {
            l.brancos()
        }
        if tem_largura {
            l.resta = largura
        }
        let destino = if mudo {
            core::ptr::null_mut()
        } else {
            args.pegar() as *mut u8
        };
        if !mudo && destino.is_null() {
            ruim();
            break;
        }
        match tipo {
            b'n' => {
                if !mudo {
                    por(destino, l.lidos as u64, bytes)
                }
                continue;
            }
            b'd' | b'i' | b'u' | b'o' | b'x' | b'X' | b'p' => {
                if l.ver().is_none() {
                    break;
                }
                let base = match tipo {
                    b'i' => 0,
                    b'o' => 8,
                    b'x' | b'X' | b'p' => 16,
                    _ => 10,
                };
                if tipo == b'p' {
                    bytes = 8
                }
                let Some((menos, mut n, estourou)) = l.inteiro(base) else {
                    break;
                };
                // A conta é sempre de 64 bits; tipos menores ficam com a parte baixa.
                let teto = i64::MAX as u64 + menos as u64;
                if estourou || matches!(tipo, b'd' | b'i') && n > teto {
                    anotar(ERANGE);
                    n = if matches!(tipo, b'd' | b'i') {
                        teto
                    } else {
                        u64::MAX
                    };
                } else if menos {
                    n = n.wrapping_neg()
                }
                if !mudo {
                    por(destino, n, bytes)
                }
            }
            b'e' | b'E' | b'f' | b'F' | b'g' | b'G' | b'a' | b'A' => {
                if l.ver().is_none() {
                    break;
                }
                let mut v = Vec::new();
                if !l.real(&mut v) {
                    break;
                }
                let (n, usados, _) = real(&mut |i| v.get(i).copied().unwrap_or(0), !duplo);
                if usados == 0 {
                    break;
                }
                if !mudo {
                    if duplo {
                        destino.cast::<f64>().write_unaligned(n)
                    } else {
                        destino
                            .cast::<f32>()
                            .write_unaligned(crate::converte::em_32(n))
                    }
                }
            }
            b's' | b'S' | b'c' | b'C' | b'[' => {
                let trocado = tipo.is_ascii_uppercase();
                let e_largo = texto_largo.unwrap_or(if largo_aqui {
                    op & OP_LARGO_ANTIGO != 0 && !trocado
                } else {
                    trocado
                });
                let solto = tipo | 32 == b'c';
                if solto && !tem_largura {
                    l.resta = 1
                }
                let cabe = if op & OP_SEGURO != 0 && !mudo {
                    args.pegar() as u32 as usize
                } else {
                    usize::MAX
                };
                let cada = if e_largo { 2 } else { 1 };
                if cabe == 0 {
                    anotar(ENOMEM);
                    break;
                }
                if l.ver().is_none() {
                    break;
                }
                let mut n = 0;
                let quer = l.resta;
                let mut tirados = 0;
                while let Some(c) = l.ver() {
                    let serve = match tipo {
                        // Observado: aqui só os espaços comuns param a leitura.
                        b's' | b'S' => c != 32 && !(9..=13).contains(&c),
                        b'[' => lista.1.iter().any(|(a, b)| (*a..=*b).contains(&c)) != lista.0,
                        _ => true,
                    };
                    if !serve {
                        break;
                    }
                    l.andar();
                    tirados += 1;
                    if mudo {
                        continue;
                    }
                    let mut t = [0u8; 4];
                    let quantos = if largo_aqui == e_largo {
                        t[..2].copy_from_slice(&c.to_le_bytes());
                        1
                    } else if e_largo {
                        // Observado: a letra larga é o byte com sinal, qualquer que seja a página; o que
                        // o idioma decide é se o byte seguinte some junto.
                        let c = c as u8;
                        t[..2].copy_from_slice(&(c as i8 as u16).to_le_bytes());
                        // O segundo byte não conta na largura.
                        l.resta = l.resta.saturating_add(comeca(c) as usize);
                        let seguinte = if comeca(c) { l.ver() } else { None };
                        if seguinte.is_some() {
                            l.andar()
                        }
                        let b = [c, seguinte.unwrap_or(0xff) as u8];
                        if largo_solto(b.as_ptr(), 2).is_err() {
                            anotar(EILSEQ)
                        }
                        1
                    } else {
                        match curto(c as u32, &mut t) {
                            Some(k) => k,
                            None => {
                                if !falta_letra(&mut t) {
                                    if solto {
                                        anotar(EILSEQ);
                                        continue;
                                    }
                                    anotar(ENOMEM);
                                    break 'fora;
                                }
                                anotar(EILSEQ);
                                let cabem =
                                    cabe.saturating_sub(n).min(if t[0] == 0 { 5 } else { 1 });
                                destino.add(n).write_bytes(t[0], cabem);
                                continue;
                            }
                        }
                    };
                    if n + quantos + !solto as usize > cabe {
                        // Não cabe: o texto vira vazio e a leitura termina.
                        por(destino, 0, cada);
                        anotar(ENOMEM);
                        break 'fora;
                    }
                    core::ptr::copy_nonoverlapping(
                        t.as_ptr(),
                        destino.add(n * cada),
                        quantos * cada,
                    );
                    n += quantos;
                }
                if tirados == 0 || solto && tem_largura && tirados < quer && op & OP_ANTIGO == 0 {
                    break;
                }
                if !mudo && !solto {
                    por(destino.add(n * cada), 0, cada)
                }
            }
            _ => {
                ruim();
                break;
            }
        }
        if !mudo {
            prontos += 1
        }
    }
    if parou && l.f.ver().is_none() && prontos == 0 {
        -1
    } else {
        prontos
    }
}
unsafe fn por(p: *mut u8, v: u64, bytes: usize) {
    core::ptr::copy_nonoverlapping(v.to_le_bytes().as_ptr(), p, bytes)
}

/// Texto com tamanho máximo.
struct Trecho<T>(*const T, usize);
impl<T: Letra> Fonte for Trecho<T> {
    fn ver(&mut self) -> Option<u16> {
        // SAFETY: a leitura para no zero ou no limite dado pelo programa.
        if self.1 == 0 {
            return None;
        }
        let c = unsafe { (*self.0).n() };
        (c != 0).then_some(c)
    }
    fn andar(&mut self) {
        self.0 = self.0.wrapping_add(1);
        self.1 -= 1
    }
}
unsafe fn de_texto<T: Letra>(op: u64, s: *const T, n: usize, m: *const T, a: Args) -> i32 {
    exigir!(!s.is_null() && !m.is_null(), -1);
    varrer(op, &mut Trecho(s, n), m, a)
}
api! {
    fn __stdio_common_vsscanf(op: u64, s: *const u8, n: usize, m: *const u8, _i: usize, a: *const u64) -> i32 { de_texto(op, s, n, m, Args(a)) }
    fn __stdio_common_vswscanf(op: u64, s: *const u16, n: usize, m: *const u16, _i: usize, a: *const u64) -> i32 { de_texto(op, s, n, m, Args(a)) }
}
