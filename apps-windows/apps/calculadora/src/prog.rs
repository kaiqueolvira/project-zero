//! Modo Programador: inteiros de 64 bits em complemento de dois, com tamanho de
//! palavra (QWORD/DWORD/WORD/BYTE), bases HEX/DEC/OCT/BIN, operações bit a bit
//! e deslocamentos, com precedência e parênteses.

use crate::expr::{self, Operator, Tok};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Width {
    #[default]
    Qword,
    Dword,
    Word,
    Byte,
}

impl Width {
    pub fn bits(self) -> u32 {
        match self {
            Width::Qword => 64,
            Width::Dword => 32,
            Width::Word => 16,
            Width::Byte => 8,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Width::Qword => "QWORD",
            Width::Dword => "DWORD",
            Width::Word => "WORD",
            Width::Byte => "BYTE",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Width::Qword => Width::Dword,
            Width::Dword => Width::Word,
            Width::Word => Width::Byte,
            Width::Byte => Width::Qword,
        }
    }
    pub fn mask(self) -> u64 {
        if self.bits() == 64 { u64::MAX } else { (1u64 << self.bits()) - 1 }
    }
    /// Corta para a largura e estende o sinal.
    pub fn norm(self, v: i64) -> i64 {
        match self {
            Width::Qword => v,
            Width::Dword => v as i32 as i64,
            Width::Word => v as i16 as i64,
            Width::Byte => v as i8 as i64,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Base {
    Hex,
    #[default]
    Dec,
    Oct,
    Bin,
}

impl Base {
    pub fn radix(self) -> u32 {
        match self {
            Base::Hex => 16,
            Base::Dec => 10,
            Base::Oct => 8,
            Base::Bin => 2,
        }
    }
    pub fn from_index(i: i32) -> Self {
        match i {
            0 => Base::Hex,
            2 => Base::Oct,
            3 => Base::Bin,
            _ => Base::Dec,
        }
    }
    pub fn index(self) -> i32 {
        match self {
            Base::Hex => 0,
            Base::Dec => 1,
            Base::Oct => 2,
            Base::Bin => 3,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum ShiftMode {
    #[default]
    Arithmetic,
    Logical,
    Rotate,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum POp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    And,
    Or,
    Xor,
    Nand,
    Nor,
    Lsh,
    Rsh,
    /// Deslocamento lógico à direita (preenche com zeros).
    Rshl,
}

impl Operator for POp {
    type V = i64;
    type Ctx = Width;
    fn prec(self) -> u8 {
        // Mesma tabela da Calculadora do Windows.
        match self {
            POp::Or | POp::Xor => 0,
            POp::And | POp::Nand | POp::Nor => 1,
            POp::Add | POp::Sub => 2,
            POp::Lsh | POp::Rsh | POp::Rshl | POp::Mod | POp::Div | POp::Mul => 3,
        }
    }
    fn apply(self, a: i64, b: i64, w: &Width) -> Result<i64, &'static str> {
        let w = *w;
        let bits = w.bits() as i64;
        let r = match self {
            POp::Add => a.wrapping_add(b),
            POp::Sub => a.wrapping_sub(b),
            POp::Mul => a.wrapping_mul(b),
            POp::Div => {
                if b == 0 {
                    return Err("Não é possível dividir por zero");
                }
                a.wrapping_div(b)
            }
            POp::Mod => {
                if b == 0 {
                    return Err("Não é possível dividir por zero");
                }
                a.wrapping_rem(b)
            }
            POp::And => a & b,
            POp::Or => a | b,
            POp::Xor => a ^ b,
            POp::Nand => !(a & b),
            POp::Nor => !(a | b),
            POp::Lsh => {
                if b < 0 || b >= bits { 0 } else { ((a as u64) << b) as i64 }
            }
            POp::Rsh => {
                // Aritmético: o valor já vem com o sinal estendido.
                if b < 0 { a } else { a >> b.min(63) }
            }
            POp::Rshl => {
                let u = a as u64 & w.mask();
                if b < 0 || b >= bits { 0 } else { (u >> b) as i64 }
            }
        };
        Ok(w.norm(r))
    }
    fn symbol(self) -> &'static str {
        match self {
            POp::Add => "+",
            POp::Sub => "−",
            POp::Mul => "×",
            POp::Div => "÷",
            POp::Mod => "%",
            POp::And => "AND",
            POp::Or => "OR",
            POp::Xor => "XOR",
            POp::Nand => "NAND",
            POp::Nor => "NOR",
            POp::Lsh => "Lsh",
            POp::Rsh => "Rsh",
            POp::Rshl => "Rsh",
        }
    }
}

/// Texto do valor numa base, em complemento de dois na largura, agrupado
/// como no Windows (HEX/BIN em grupos de 4, OCT de 3, DEC com milhar).
pub fn format_in(v: i64, base: Base, w: Width) -> String {
    let u = v as u64 & w.mask();
    match base {
        Base::Dec => crate::engine::group(&w.norm(v).to_string()),
        Base::Hex => chunk(&format!("{u:X}"), 4, ' '),
        Base::Oct => chunk(&format!("{u:o}"), 3, ' '),
        Base::Bin => chunk(&format!("{u:b}"), 4, ' '),
    }
}

fn chunk(s: &str, n: usize, sep: char) -> String {
    let mut out = String::new();
    let len = s.len();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (len - i) % n == 0 {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

pub struct Prog {
    toks: Vec<Tok<POp>>,
    /// Número sendo digitado (bits crus) na base atual.
    entry: Option<u64>,
    cur: i64,
    cur_label: Option<String>,
    pending: bool,
    done: bool,
    shown: String,
    last: Option<(POp, i64)>,
    pub base: Base,
    pub width: Width,
    pub shift: ShiftMode,
    pub error: Option<&'static str>,
    pub memory: Vec<i64>,
}

impl Default for Prog {
    fn default() -> Self {
        Self::new()
    }
}

impl Prog {
    pub fn new() -> Self {
        Prog {
            toks: Vec::new(),
            entry: None,
            cur: 0,
            cur_label: None,
            pending: false,
            done: false,
            shown: String::new(),
            last: None,
            base: Base::Dec,
            width: Width::Qword,
            shift: ShiftMode::Arithmetic,
            error: None,
            memory: Vec::new(),
        }
    }

    pub fn current(&self) -> i64 {
        match self.entry {
            Some(raw) => self.width.norm(raw as i64),
            None => self.cur,
        }
    }

    /// Depois de MS, M+ e M-, o próximo dígito começa um número novo, como no original.
    pub fn congelar(&mut self) {
        if self.entry.is_some() {
            self.cur = self.current();
            self.cur_label = None;
            self.entry = None;
        }
    }

    pub fn display(&self) -> String {
        match self.error {
            Some(e) => e.to_string(),
            None => format_in(self.current(), self.base, self.width),
        }
    }

    /// O valor nas quatro bases (vazio se houver erro).
    pub fn in_base(&self, b: Base) -> String {
        if self.error.is_some() { String::new() } else { format_in(self.current(), b, self.width) }
    }

    pub fn bit(&self, i: u32) -> bool {
        self.error.is_none() && i < self.width.bits() && (self.current() as u64 >> i) & 1 == 1
    }

    pub fn expression(&self) -> String {
        if self.done || self.error.is_some() {
            return self.shown.clone();
        }
        let (b, w) = (self.base, self.width);
        let mut s = expr::text(&self.toks, |v| format_in(v, b, w));
        if self.pending && self.entry.is_none() {
            if let Some(l) = &self.cur_label {
                if !s.is_empty() && !s.ends_with('(') {
                    s.push(' ');
                }
                s.push_str(l);
            }
        }
        s
    }

    pub fn open_parens(&self) -> i32 {
        expr::depth(&self.toks)
    }

    /// Dígito válido na base atual?
    pub fn digit_enabled(&self, d: u32) -> bool {
        d < self.base.radix()
    }

    fn reset_keep(&mut self) {
        *self = Prog { base: self.base, width: self.width, shift: self.shift, memory: std::mem::take(&mut self.memory), ..Prog::new() };
    }

    fn leave_done(&mut self) {
        if self.done {
            self.done = false;
            self.toks.clear();
            self.shown.clear();
        }
    }

    /// A expressão termina num operando (")" ou função aplicada a um grupo).
    fn last_is_close(&self) -> bool {
        matches!(self.toks.last(), Some(Tok::Close) | Some(Tok::Num(..)))
    }

    fn current_tok(&self) -> Tok<POp> {
        match self.entry {
            Some(_) => Tok::Num(self.current(), None),
            None => Tok::Num(self.cur, self.cur_label.clone()),
        }
    }

    pub fn set_base(&mut self, b: Base) {
        if self.entry.is_some() {
            self.cur = self.current();
            self.entry = None;
        }
        self.base = b;
    }

    pub fn set_width(&mut self, w: Width) {
        self.width = w;
        if let Some(raw) = self.entry {
            self.entry = Some(raw & w.mask());
        }
        self.cur = w.norm(self.cur);
        for t in self.toks.iter_mut() {
            if let Tok::Num(v, _) = t {
                *v = w.norm(*v);
            }
        }
    }

    pub fn toggle_bit(&mut self, i: u32) {
        if self.error.is_some() || i >= self.width.bits() {
            return;
        }
        let v = self.width.norm(self.current() ^ (1i64 << i));
        self.leave_done();
        if self.last_is_close() {
            return;
        }
        self.entry = None;
        self.cur = v;
        self.cur_label = None;
        self.pending = true;
    }

    pub fn press(&mut self, key: &str) {
        if self.error.is_some() {
            match key {
                "clear" | "CE" | "back" | "=" => return self.reset_keep(),
                k if k.len() == 1 && k.chars().all(|c| c.is_ascii_hexdigit()) => self.reset_keep(),
                _ => return,
            }
        }
        if key.len() == 1 {
            if let Some(d) = key.chars().next().and_then(|c| c.to_digit(16)) {
                if key.chars().all(|c| c.is_ascii_digit() || c.is_ascii_uppercase()) {
                    return self.digit(d);
                }
            }
        }
        match key {
            "+" => self.operator(POp::Add),
            "-" => self.operator(POp::Sub),
            "*" => self.operator(POp::Mul),
            "/" => self.operator(POp::Div),
            "%" => self.operator(POp::Mod),
            "and" => self.operator(POp::And),
            "or" => self.operator(POp::Or),
            "xor" => self.operator(POp::Xor),
            "nand" => self.operator(POp::Nand),
            "nor" => self.operator(POp::Nor),
            "lsh" => match self.shift {
                ShiftMode::Rotate => self.unary("rol"),
                _ => self.operator(POp::Lsh),
            },
            "rsh" => match self.shift {
                ShiftMode::Arithmetic => self.operator(POp::Rsh),
                ShiftMode::Logical => self.operator(POp::Rshl),
                ShiftMode::Rotate => self.unary("ror"),
            },
            "not" | "neg" | "rol" | "ror" => self.unary(key),
            "(" => self.open(),
            ")" => self.close(),
            "=" => self.equals(),
            "back" => {
                if self.done {
                    self.leave_done();
                } else if let Some(raw) = self.entry {
                    let r = raw / self.base.radix() as u64;
                    if r == 0 {
                        self.entry = None;
                        self.cur = 0;
                        self.cur_label = None;
                    } else {
                        self.entry = Some(r);
                    }
                }
            }
            "CE" => {
                self.entry = None;
                self.cur = 0;
                self.cur_label = None;
                self.pending = false;
                self.leave_done();
            }
            "clear" => self.reset_keep(),
            "MC" => self.memory.clear(),
            "MR" => self.recall_memory(0),
            "MS" => {
                let v = self.current();
                self.memory.insert(0, v);
                self.congelar();
            }
            "M+" | "M-" => {
                let v = self.current();
                self.mem_soma(0, if key == "M+" { v } else { v.wrapping_neg() });
                self.congelar();
            }
            _ => {}
        }
    }

    pub fn recall_memory(&mut self, i: usize) {
        let Some(m) = self.memory.get(i).copied() else { return };
        if self.error.is_some() {
            self.reset_keep();
        }
        self.leave_done();
        if !self.last_is_close() {
            self.entry = None;
            self.cur = self.width.norm(m);
            self.cur_label = None;
            self.pending = true;
        }
    }

    pub fn mem_soma(&mut self, i: usize, v: i64) {
        match self.memory.get_mut(i) {
            Some(x) => *x = x.wrapping_add(v),
            None => self.memory.insert(0, v),
        }
    }

    fn digit(&mut self, d: u32) {
        if !self.digit_enabled(d) {
            return;
        }
        self.leave_done();
        if self.last_is_close() {
            return;
        }
        let raw = self.entry.unwrap_or(0) as u128;
        let next = raw * self.base.radix() as u128 + d as u128;
        // Não deixa passar da largura: em DEC, até o maior positivo; nas outras, todos os bits.
        let limit = match self.base {
            Base::Dec => (self.width.mask() >> 1) as u128,
            _ => self.width.mask() as u128,
        };
        if next > limit {
            return;
        }
        self.entry = Some(next as u64);
        self.cur_label = None;
        self.pending = true;
    }

    fn unary(&mut self, name: &str) {
        let w = self.width;
        let bits = w.bits();
        let f = |x: i64| -> i64 {
            let u = x as u64 & w.mask();
            let r = match name {
                "not" => !x,
                "neg" => x.wrapping_neg(),
                "rol" => ((u << 1) | (u >> (bits - 1))) as i64,
                "ror" => ((u >> 1) | ((u & 1) << (bits - 1))) as i64,
                _ => x,
            };
            w.norm(r)
        };
        let label = match name {
            "not" => "NOT",
            "neg" => "negate",
            "rol" => "RoL",
            _ => "RoR",
        };
        let (b, wd) = (self.base, self.width);
        if !self.pending && !self.done {
            if let Some(Tok::Num(v, l)) = self.toks.last().cloned() {
                // Função sobre o resultado de outra função de grupo: volta a ser o operando atual.
                self.toks.pop();
                self.cur = v;
                self.cur_label = l;
                self.pending = true;
            }
        }
        if matches!(self.toks.last(), Some(Tok::Close)) && !self.done {
            let close = self.toks.len() - 1;
            let Some(start) = expr::group_start(&self.toks, close) else { return };
            let inner = &self.toks[start..=close];
            let v = match expr::evaluate(inner, &w) {
                Ok(v) => v,
                Err(e) => return self.fail(e),
            };
            let text = expr::text(inner, |v| format_in(v, b, wd));
            let r = f(v);
            self.toks.truncate(start);
            self.toks.push(Tok::Num(r, Some(format!("{label}{text}"))));
            self.cur = r;
            self.cur_label = None;
            self.entry = None;
            self.pending = false;
            return;
        }
        let x = self.current();
        let inner = match (&self.cur_label, self.entry, self.done) {
            (Some(l), None, false) => l.clone(),
            _ => format_in(x, b, wd),
        };
        self.leave_done();
        self.entry = None;
        self.cur = f(x);
        self.cur_label = Some(format!("{label}({inner})"));
        self.pending = true;
    }

    fn operator(&mut self, op: POp) {
        if self.done {
            let v = self.cur;
            self.done = false;
            self.shown.clear();
            self.toks = vec![Tok::Num(v, None)];
        } else if self.pending {
            let t = self.current_tok();
            self.toks.push(t);
        } else {
            match self.toks.last() {
                Some(Tok::Op(_)) => {
                    self.toks.pop();
                }
                Some(Tok::Close) | Some(Tok::Num(..)) => {}
                _ => {
                    let v = self.cur;
                    self.toks.push(Tok::Num(v, None));
                }
            }
        }
        self.toks.push(Tok::Op(op));
        self.entry = None;
        self.cur_label = None;
        self.pending = false;
        self.show_partial();
    }

    fn show_partial(&mut self) {
        match expr::partial(&self.toks, &self.width) {
            Ok(Some(v)) => self.cur = v,
            Ok(None) => {}
            Err(e) => self.fail(e),
        }
    }

    fn open(&mut self) {
        self.leave_done();
        if self.pending || self.last_is_close() {
            if self.pending {
                let t = self.current_tok();
                self.toks.push(t);
            }
            self.toks.push(Tok::Op(POp::Mul));
        }
        self.toks.push(Tok::Open);
        self.entry = None;
        self.cur_label = None;
        self.pending = false;
        self.cur = 0;
    }

    fn close(&mut self) {
        if self.done || expr::depth(&self.toks) <= 0 {
            return;
        }
        if self.pending {
            let t = self.current_tok();
            self.toks.push(t);
        } else if matches!(self.toks.last(), Some(Tok::Op(_)) | Some(Tok::Open)) {
            let v = self.cur;
            self.toks.push(Tok::Num(v, None));
        }
        self.toks.push(Tok::Close);
        self.entry = None;
        self.cur_label = None;
        self.pending = false;
        self.show_partial();
    }

    fn equals(&mut self) {
        if self.done {
            match self.last {
                Some((op, b)) => self.toks = vec![Tok::Num(self.cur, None), Tok::Op(op), Tok::Num(b, None)],
                None => return,
            }
        } else if self.pending {
            let t = self.current_tok();
            self.toks.push(t);
        } else if matches!(self.toks.last(), Some(Tok::Op(_)) | Some(Tok::Open) | None) {
            let v = self.cur;
            self.toks.push(Tok::Num(v, None));
        }
        while expr::depth(&self.toks) > 0 {
            self.toks.push(Tok::Close);
        }
        let n = self.toks.len();
        self.last = match (n >= 2).then(|| (&self.toks[n - 2], &self.toks[n - 1])) {
            Some((Tok::Op(op), Tok::Num(b, _))) => Some((*op, *b)),
            _ => None,
        };
        let (b, w) = (self.base, self.width);
        let text = format!("{} =", expr::text(&self.toks, |v| format_in(v, b, w)));
        match expr::evaluate(&self.toks, &self.width) {
            Ok(r) => {
                self.shown = text;
                self.done = true;
                self.cur = r;
                self.cur_label = None;
                self.entry = None;
                self.pending = false;
            }
            Err(e) => {
                self.shown = text;
                self.fail(e);
            }
        }
    }

    fn fail(&mut self, e: &'static str) {
        self.error = Some(e);
        self.toks.clear();
        self.entry = None;
        self.pending = false;
        self.done = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calc(base: Base, width: Width, keys: &[&str]) -> Prog {
        let mut p = Prog::new();
        p.set_width(width);
        p.set_base(base);
        for k in keys {
            p.press(k);
        }
        p
    }

    #[test]
    fn bases_ao_mesmo_tempo() {
        let p = calc(Base::Dec, Width::Qword, &["2", "5", "5"]);
        assert_eq!(p.in_base(Base::Hex), "FF");
        assert_eq!(p.in_base(Base::Dec), "255");
        assert_eq!(p.in_base(Base::Oct), "377");
        assert_eq!(p.in_base(Base::Bin), "1111 1111");
        let p = calc(Base::Hex, Width::Qword, &["F", "F", "F", "F", "F"]);
        assert_eq!(p.in_base(Base::Hex), "F FFFF");
        assert_eq!(p.in_base(Base::Dec), "1.048.575");
    }

    #[test]
    fn digitos_invalidos_por_base() {
        let p = calc(Base::Bin, Width::Qword, &["1", "2", "0", "1"]);
        assert_eq!(p.in_base(Base::Bin), "101");
        let p = calc(Base::Oct, Width::Qword, &["7", "8", "9"]);
        assert_eq!(p.in_base(Base::Oct), "7");
        let p = calc(Base::Dec, Width::Qword, &["1", "A"]);
        assert_eq!(p.display(), "1");
    }

    #[test]
    fn larguras_sinal_e_estouro() {
        // BYTE: 127 + 1 = -128 (complemento de dois)
        let p = calc(Base::Dec, Width::Byte, &["1", "2", "7", "+", "1", "="]);
        assert_eq!(p.display(), "-128");
        assert_eq!(p.in_base(Base::Hex), "80");
        // Em DEC não se digita além do maior positivo da largura.
        let p = calc(Base::Dec, Width::Byte, &["1", "2", "8"]);
        assert_eq!(p.display(), "12");
        // Em HEX pode usar todos os bits: FF em BYTE = -1.
        let p = calc(Base::Hex, Width::Byte, &["F", "F", "F"]);
        assert_eq!(p.in_base(Base::Dec), "-1");
        assert_eq!(p.in_base(Base::Hex), "FF");
        // Trocar a largura corta o valor.
        let mut p = calc(Base::Dec, Width::Qword, &["3", "0", "0"]);
        p.set_width(Width::Byte);
        assert_eq!(p.display(), "44");
        let p = calc(Base::Dec, Width::Word, &["1", "neg"]);
        assert_eq!(p.in_base(Base::Hex), "FFFF");
        let p = calc(Base::Dec, Width::Qword, &["1", "neg"]);
        assert_eq!(p.in_base(Base::Hex), "FFFF FFFF FFFF FFFF");
        assert_eq!(p.in_base(Base::Dec), "-1");
        let p = calc(Base::Dec, Width::Dword, &["2", "1", "4", "7", "4", "8", "3", "6", "4", "7", "*", "2", "="]);
        assert_eq!(p.display(), "-2");
    }

    #[test]
    fn bit_a_bit() {
        assert_eq!(calc(Base::Dec, Width::Qword, &["1", "2", "and", "1", "0", "="]).display(), "8");
        assert_eq!(calc(Base::Dec, Width::Qword, &["1", "2", "or", "3", "="]).display(), "15");
        assert_eq!(calc(Base::Dec, Width::Qword, &["1", "2", "xor", "1", "0", "="]).display(), "6");
        assert_eq!(calc(Base::Dec, Width::Byte, &["0", "not"]).display(), "-1");
        assert_eq!(calc(Base::Hex, Width::Byte, &["F", "nand", "3", "="]).in_base(Base::Hex), "FC");
        assert_eq!(calc(Base::Hex, Width::Byte, &["F", "nor", "3", "0", "="]).in_base(Base::Hex), "C0");
        // Precedência: AND antes de OR, soma antes de AND.
        assert_eq!(calc(Base::Dec, Width::Qword, &["1", "or", "6", "and", "3", "="]).display(), "3");
        assert_eq!(calc(Base::Dec, Width::Qword, &["4", "and", "1", "+", "3", "="]).display(), "4");
    }

    #[test]
    fn deslocamentos() {
        assert_eq!(calc(Base::Dec, Width::Qword, &["1", "lsh", "4", "="]).display(), "16");
        assert_eq!(calc(Base::Dec, Width::Byte, &["1", "lsh", "7", "="]).display(), "-128");
        // Aritmético preserva o sinal; lógico preenche com zeros.
        assert_eq!(calc(Base::Dec, Width::Byte, &["1", "6", "neg", "rsh", "2", "="]).display(), "-4");
        let mut p = Prog::new();
        p.set_width(Width::Byte);
        p.shift = ShiftMode::Logical;
        for k in ["1", "6", "neg", "rsh", "2", "="] {
            p.press(k);
        }
        assert_eq!(p.display(), "60");
        // Rotação circular de 1 bit.
        let mut p = Prog::new();
        p.set_width(Width::Byte);
        p.set_base(Base::Hex);
        p.shift = ShiftMode::Rotate;
        for k in ["8", "1", "lsh"] {
            p.press(k);
        }
        assert_eq!(p.display(), "3");
        p.press("rsh");
        p.press("rsh");
        assert_eq!(p.display(), "C0");
    }

    #[test]
    fn mod_div_e_bits() {
        assert_eq!(calc(Base::Dec, Width::Qword, &["1", "7", "%", "5", "="]).display(), "2");
        assert_eq!(calc(Base::Dec, Width::Qword, &["1", "7", "/", "5", "="]).display(), "3");
        assert_eq!(calc(Base::Dec, Width::Qword, &["1", "/", "0", "="]).display(), "Não é possível dividir por zero");
        let mut p = Prog::new();
        p.toggle_bit(3);
        p.toggle_bit(0);
        assert_eq!(p.display(), "9");
        p.set_width(Width::Byte);
        p.toggle_bit(7);
        assert_eq!(p.display(), "-119");
        assert!(p.bit(7) && p.bit(3) && !p.bit(1));
    }

    #[test]
    fn parenteses_programador() {
        assert_eq!(calc(Base::Dec, Width::Qword, &["(", "2", "+", "3", ")", "*", "4", "="]).display(), "20");
        let p = calc(Base::Hex, Width::Qword, &["A", "+", "5", "="]);
        assert_eq!(p.expression(), "A + 5 =");
        assert_eq!(p.display(), "F");
    }
}
