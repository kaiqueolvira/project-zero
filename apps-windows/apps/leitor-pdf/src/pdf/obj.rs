//! Objetos do PDF e o leitor de símbolos.

use std::collections::HashMap;
use std::rc::Rc;

/// Aninhamento máximo de listas e dicionários.
const FUNDO: usize = 48;

pub type Dic = HashMap<Vec<u8>, Obj>;

#[derive(Clone, Debug, Default)]
pub enum Obj {
    #[default]
    Nulo,
    Bool(bool),
    Int(i64),
    Real(f64),
    Str(Rc<[u8]>),
    Nome(Rc<[u8]>),
    Arr(Rc<Vec<Obj>>),
    Dic(Rc<Dic>),
    Fluxo(Rc<Fluxo>),
    /// Número e geração (a geração só é lida; quem vale é a tabela).
    Ref(u32, #[allow(dead_code)] u16),
}

/// Um stream: o dicionário e onde estão os bytes, ainda como no arquivo.
#[derive(Debug)]
pub struct Fluxo {
    pub dic: Dic,
    pub ini: usize,
    pub fim: usize,
    pub id: (u32, u16),
}

impl Obj {
    pub fn num(&self) -> Option<f64> {
        match self {
            Obj::Int(i) => Some(*i as f64),
            Obj::Real(r) if r.is_finite() => Some(*r),
            _ => None,
        }
    }
    pub fn int(&self) -> Option<i64> {
        match self {
            Obj::Int(i) => Some(*i),
            Obj::Real(r) if r.is_finite() => Some(*r as i64),
            _ => None,
        }
    }
    pub fn nome(&self) -> Option<&[u8]> {
        if let Obj::Nome(n) = self { Some(n) } else { None }
    }
    pub fn texto(&self) -> Option<&Rc<[u8]>> {
        if let Obj::Str(s) = self { Some(s) } else { None }
    }
    pub fn arr(&self) -> Option<&Rc<Vec<Obj>>> {
        if let Obj::Arr(a) = self { Some(a) } else { None }
    }
    /// O dicionário, seja ele solto ou o de um stream.
    pub fn dic(&self) -> Option<&Dic> {
        match self {
            Obj::Dic(d) => Some(d),
            Obj::Fluxo(f) => Some(&f.dic),
            _ => None,
        }
    }
    pub fn fluxo(&self) -> Option<&Rc<Fluxo>> {
        if let Obj::Fluxo(f) = self { Some(f) } else { None }
    }
}

pub fn branco(c: u8) -> bool {
    matches!(c, 0 | 9 | 10 | 12 | 13 | 32)
}
pub fn delimita(c: u8) -> bool {
    matches!(c, b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%')
}

#[derive(Debug)]
pub enum Tok<'a> {
    Fim,
    /// Número, texto, nome.
    Valor(Obj),
    AbreArr,
    FechaArr,
    AbreDic,
    FechaDic,
    Palavra(&'a [u8]),
}

pub struct Lex<'a> {
    pub b: &'a [u8],
    pub p: usize,
}

impl<'a> Lex<'a> {
    pub fn novo(b: &'a [u8], p: usize) -> Lex<'a> {
        Lex { b, p: p.min(b.len()) }
    }
    fn c(&self, d: usize) -> Option<u8> {
        self.b.get(self.p.checked_add(d)?).copied()
    }
    pub fn pula(&mut self) {
        while let Some(c) = self.c(0) {
            if branco(c) {
                self.p += 1;
            } else if c == b'%' {
                while self.c(0).is_some_and(|c| c != 10 && c != 13) {
                    self.p += 1;
                }
            } else {
                break;
            }
        }
    }

    pub fn tok(&mut self) -> Tok<'a> {
        self.pula();
        let Some(c) = self.c(0) else { return Tok::Fim };
        match c {
            b'[' => self.um(Tok::AbreArr),
            b']' => self.um(Tok::FechaArr),
            b'<' if self.c(1) == Some(b'<') => {
                self.p += 2;
                Tok::AbreDic
            }
            b'>' if self.c(1) == Some(b'>') => {
                self.p += 2;
                Tok::FechaDic
            }
            b'<' => Tok::Valor(self.hexa()),
            b'(' => Tok::Valor(self.literal()),
            b'/' => Tok::Valor(self.nome()),
            b'>' | b')' | b'{' | b'}' => {
                self.p += 1;
                Tok::Palavra(self.b.get(self.p - 1..self.p).unwrap_or(&[]))
            }
            _ => {
                let i = self.p;
                while self.c(0).is_some_and(|c| !branco(c) && !delimita(c)) {
                    self.p += 1;
                }
                let s = self.b.get(i..self.p).unwrap_or(&[]);
                match numero(s) {
                    Some(n) => Tok::Valor(n),
                    None => Tok::Palavra(s),
                }
            }
        }
    }
    fn um(&mut self, t: Tok<'a>) -> Tok<'a> {
        self.p += 1;
        t
    }

    fn nome(&mut self) -> Obj {
        self.p += 1;
        let mut v = vec![];
        while let Some(c) = self.c(0) {
            if branco(c) || delimita(c) {
                break;
            }
            if c == b'#'
                && let (Some(a), Some(b)) = (self.c(1).and_then(hexa), self.c(2).and_then(hexa))
            {
                v.push(a * 16 + b);
                self.p += 3;
                continue;
            }
            v.push(c);
            self.p += 1;
        }
        Obj::Nome(v.into())
    }

    fn hexa(&mut self) -> Obj {
        self.p += 1;
        let (mut v, mut alto) = (vec![], None);
        while let Some(c) = self.c(0) {
            self.p += 1;
            if c == b'>' {
                break;
            }
            if let Some(d) = hexa(c) {
                alto = match alto {
                    None => Some(d),
                    Some(a) => {
                        v.push(a * 16 + d);
                        None
                    }
                };
            }
        }
        if let Some(a) = alto {
            v.push(a * 16);
        }
        Obj::Str(v.into())
    }

    fn literal(&mut self) -> Obj {
        self.p += 1;
        let mut v = vec![];
        let mut n = 1usize;
        while let Some(c) = self.c(0) {
            self.p += 1;
            match c {
                b'(' => {
                    n += 1;
                    v.push(c);
                }
                b')' => {
                    n -= 1;
                    if n == 0 {
                        break;
                    }
                    v.push(c);
                }
                b'\\' => {
                    let Some(d) = self.c(0) else { break };
                    self.p += 1;
                    match d {
                        b'n' => v.push(10),
                        b'r' => v.push(13),
                        b't' => v.push(9),
                        b'b' => v.push(8),
                        b'f' => v.push(12),
                        b'0'..=b'7' => {
                            let mut o = (d - b'0') as u32;
                            for _ in 0..2 {
                                match self.c(0) {
                                    Some(e @ b'0'..=b'7') => {
                                        o = o * 8 + (e - b'0') as u32;
                                        self.p += 1;
                                    }
                                    _ => break,
                                }
                            }
                            v.push(o as u8);
                        }
                        13 => {
                            if self.c(0) == Some(10) {
                                self.p += 1;
                            }
                        }
                        10 => {}
                        _ => v.push(d),
                    }
                }
                _ => v.push(c),
            }
        }
        Obj::Str(v.into())
    }

    /// Um objeto inteiro. `refs`: aceita `12 0 R` (num conteúdo de página isso não existe).
    pub fn obj(&mut self, refs: bool) -> Option<Obj> {
        let t = self.tok();
        self.obj_de(t, refs, 0)
    }

    pub fn obj_de(&mut self, t: Tok<'a>, refs: bool, fundo: usize) -> Option<Obj> {
        if fundo > FUNDO {
            return None;
        }
        Some(match t {
            Tok::Valor(Obj::Int(n)) if refs && (0..=u32::MAX as i64).contains(&n) => {
                let volta = self.p;
                if let Tok::Valor(Obj::Int(g)) = self.tok()
                    && (0..=65535).contains(&g)
                    && let Tok::Palavra(b"R") = self.tok()
                {
                    return Some(Obj::Ref(n as u32, g as u16));
                }
                self.p = volta;
                Obj::Int(n)
            }
            Tok::Valor(o) => o,
            Tok::AbreArr => {
                let mut v = vec![];
                loop {
                    match self.tok() {
                        Tok::FechaArr | Tok::Fim => break,
                        t @ (Tok::FechaDic | Tok::Palavra(b"endobj" | b"endstream" | b"stream")) => {
                            // Faltou o `]`: devolve o que veio e deixa o resto para quem chamou.
                            let _ = t;
                            break;
                        }
                        t => match self.obj_de(t, refs, fundo + 1) {
                            Some(o) => v.push(o),
                            None if fundo + 1 > FUNDO => return None,
                            None => {}
                        },
                    }
                }
                Obj::Arr(v.into())
            }
            Tok::AbreDic => {
                let mut d = Dic::new();
                loop {
                    match self.tok() {
                        Tok::FechaDic | Tok::Fim => break,
                        Tok::Valor(Obj::Nome(k)) => {
                            let volta = self.p;
                            match self.tok() {
                                Tok::FechaDic | Tok::Fim => break,
                                t => match self.obj_de(t, refs, fundo + 1) {
                                    Some(o) => {
                                        d.insert(k.to_vec(), o);
                                    }
                                    None if fundo + 1 > FUNDO => return None,
                                    None => {
                                        if matches!(self.b.get(volta..self.p), Some(s) if s.ends_with(b"endobj") || s.ends_with(b"stream")) {
                                            self.p = volta;
                                            break;
                                        }
                                    }
                                },
                            }
                        }
                        Tok::Palavra(w @ (b"endobj" | b"stream" | b"endstream")) => {
                            self.p -= w.len().min(self.p);
                            break;
                        }
                        _ => {}
                    }
                }
                Obj::Dic(d.into())
            }
            Tok::Palavra(b"true") => Obj::Bool(true),
            Tok::Palavra(b"false") => Obj::Bool(false),
            Tok::Palavra(b"null") => Obj::Nulo,
            _ => return None,
        })
    }
}

pub fn hexa(c: u8) -> Option<u8> {
    (c as char).to_digit(16).map(|d| d as u8)
}

/// Número do PDF, tolerante como os outros leitores ("--5", "1.2.3", "4-5").
fn numero(s: &[u8]) -> Option<Obj> {
    let mut i = 0;
    let mut neg = false;
    while let Some(c @ (b'+' | b'-')) = s.get(i) {
        neg |= *c == b'-';
        i += 1;
    }
    let r = s.get(i..)?;
    if r.is_empty() || !(r[0].is_ascii_digit() || r[0] == b'.') {
        return None;
    }
    let (mut int, mut frac, mut esc, mut ponto, mut digitos, mut exato) = (0i64, 0f64, 1f64, false, 0usize, true);
    let mut grande = 0f64;
    for &c in r {
        match c {
            b'0'..=b'9' => {
                digitos += 1;
                let d = (c - b'0') as i64;
                if ponto {
                    if esc > 1e-12 {
                        esc /= 10.;
                        frac += d as f64 * esc;
                    }
                } else {
                    grande = grande * 10. + d as f64;
                    match int.checked_mul(10).and_then(|v| v.checked_add(d)) {
                        Some(v) => int = v,
                        None => exato = false,
                    }
                }
            }
            b'.' if !ponto => ponto = true,
            b'.' | b'-' => break,
            _ => return None,
        }
    }
    if digitos == 0 && !ponto {
        return None;
    }
    Some(if ponto || !exato {
        let v = grande.min(1e30) + frac;
        Obj::Real(if neg { -v } else { v })
    } else {
        Obj::Int(if neg { -int } else { int })
    })
}

/// Onde `x` aparece em `b`, a partir de `de`.
pub fn acha(b: &[u8], x: &[u8], de: usize) -> Option<usize> {
    let (p, resto) = (x.first()?, b.get(de..)?);
    let mut i = 0;
    while let Some(k) = resto.get(i..)?.iter().position(|c| c == p) {
        i += k;
        if resto.get(i..)?.starts_with(x) {
            return Some(de + i);
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn le(s: &str) -> Obj {
        Lex::novo(s.as_bytes(), 0).obj(true).unwrap()
    }

    #[test]
    fn numeros() {
        let n = |s: &str| le(s).num().unwrap();
        assert_eq!((n("12"), n("-7"), n("+3."), n("-.5"), n("--5")), (12., -7., 3., -0.5, -5.));
        assert_eq!((n("1.2.3"), n("4-5")), (1.2, 4.));
        assert!((n("0.123456789") - 0.123456789).abs() < 1e-9);
        assert!(n("99999999999999999999999") > 9e22);
        assert!(Lex::novo(b"-", 0).obj(true).is_none());
    }

    #[test]
    fn textos_e_nomes() {
        assert_eq!(&le(r"(a\(b\)(c)\101\n\\)").texto().unwrap()[..], b"a(b)(c)A\n\\");
        assert_eq!(&le("<48 65 6C6>").texto().unwrap()[..], b"Hel`");
        assert_eq!(le("/A#20B#zz").nome().unwrap(), b"A B#zz");
        assert_eq!(&le("(sem fim").texto().unwrap()[..], b"sem fim");
    }

    #[test]
    fn estruturas() {
        let d = le("<< /A [1 2 0 R (x)] /B << /C true >> /D null % fim\n /E 3 >>");
        let d = d.dic().unwrap();
        let a = d[&b"A"[..]].arr().unwrap().clone();
        assert!(matches!(a[1], Obj::Ref(2, 0)) && a.len() == 3);
        assert_eq!(d[&b"E"[..]].int(), Some(3));
        // faltando fecho
        assert_eq!(le("<< /A 1 /B [1 2").dic().unwrap().len(), 2);
        assert_eq!(le("<< /A 1 endobj").dic().unwrap().len(), 1);
    }

    #[test]
    fn aninhado_demais_nao_estoura() {
        let s = "[".repeat(200_000);
        // Passou do fundo: o que sobra é jogado fora, sem estourar a pilha nem ficar preso.
        fn fundo(o: &Obj) -> usize {
            match o {
                Obj::Arr(a) => 1 + a.iter().map(fundo).max().unwrap_or(0),
                Obj::Dic(d) => 1 + d.values().map(fundo).max().unwrap_or(0),
                _ => 0,
            }
        }
        assert!(Lex::novo(s.as_bytes(), 0).obj(true).is_none_or(|o| fundo(&o) <= FUNDO + 1));
        let s = "<</A".repeat(100_000);
        assert!(Lex::novo(s.as_bytes(), 0).obj(true).is_none_or(|o| fundo(&o) <= FUNDO + 1));
    }

    #[test]
    fn procura() {
        assert_eq!(acha(b"aabaabc", b"abc", 0), Some(4));
        assert_eq!(acha(b"abc", b"abc", 1), None);
        assert_eq!(acha(b"abc", b"x", 99), None);
    }
}
