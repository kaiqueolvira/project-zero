//! Modo Científica: expressão com precedência e parênteses, funções
//! (trigonometria em graus/radianos/grados, logaritmos, potências, fatorial...)
//! e notação científica (F-E), no comportamento da Calculadora do Windows.

use crate::engine::{group, mem_soma, History};
use crate::expr::{self, Operator, Tok};
use crate::num::Num;

/// Dígitos no visor da Científica, como no original.
pub const DIGITOS: usize = 32;

fn txt(v: Num) -> String {
    v.fmt(DIGITOS)
}
fn n(v: i64) -> Num {
    Num::from(v)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Root,
    LogBase,
}

impl Operator for SOp {
    type V = Num;
    type Ctx = ();
    fn prec(self) -> u8 {
        match self {
            SOp::Add | SOp::Sub => 1,
            SOp::Mul | SOp::Div | SOp::Mod => 2,
            SOp::Pow | SOp::Root | SOp::LogBase => 3,
        }
    }
    fn right_assoc(self) -> bool {
        matches!(self, SOp::Pow | SOp::Root)
    }
    fn apply(self, a: Num, b: Num, _: &()) -> Result<Num, &'static str> {
        let r = match self {
            SOp::Add => a + b,
            SOp::Sub => a - b,
            SOp::Mul => a * b,
            SOp::Div => {
                if b.zero() {
                    return Err(if a.zero() { "Resultado indefinido" } else { "Não é possível dividir por zero" });
                }
                a / b
            }
            SOp::Mod => {
                if b.zero() {
                    return Err("Não é possível dividir por zero");
                }
                // Resto com o sinal do divisor, como a Calculadora do Windows.
                a.modulo(b)
            }
            SOp::Pow => {
                if a.zero() {
                    if b.negativo() {
                        return Err("Não é possível dividir por zero");
                    }
                    if b.zero() { n(1) } else { Num::ZERO }
                } else if a.negativo() && !b.inteiro() {
                    // Raiz ímpar de negativo: (-8)^(1/3) = -2.
                    let inv = (n(1) / b).arred(30);
                    if inv.impar() { -(-a).potencia(b) } else { return Err("Entrada inválida") }
                } else {
                    a.potencia(b)
                }
            }
            SOp::Root => {
                if b.zero() {
                    return Err("Entrada inválida");
                }
                if a.zero() {
                    Num::ZERO
                } else if a.negativo() {
                    if b.impar() { -raiz_n(-a, b) } else { return Err("Entrada inválida") }
                } else {
                    raiz_n(a, b)
                }
            }
            SOp::LogBase => {
                if a <= Num::ZERO || b <= Num::ZERO || b == n(1) {
                    return Err("Entrada inválida");
                }
                (a.ln() / b.ln()).arred(40)
            }
        };
        if r.estourou() { Err("Estouro") } else { Ok(r) }
    }
    fn symbol(self) -> &'static str {
        match self {
            SOp::Add => "+",
            SOp::Sub => "−",
            SOp::Mul => "×",
            SOp::Div => "÷",
            SOp::Mod => "mod",
            SOp::Pow => "^",
            SOp::Root => "yroot",
            SOp::LogBase => "log base",
        }
    }
}

/// a^(1/b), com a > 0.
fn raiz_n(a: Num, b: Num) -> Num {
    (a.ln() / b).exp().arred(40)
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Angle {
    #[default]
    Deg,
    Rad,
    Grad,
}

impl Angle {
    pub fn label(self) -> &'static str {
        match self {
            Angle::Deg => "DEG",
            Angle::Rad => "RAD",
            Angle::Grad => "GRAD",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Angle::Deg => Angle::Rad,
            Angle::Rad => Angle::Grad,
            Angle::Grad => Angle::Deg,
        }
    }
    fn to_rad(self, x: Num) -> Num {
        match self {
            Angle::Rad => x,
            _ => x * Num::pi() * n(2) / self.turn(),
        }
    }
    fn from_rad(self, r: Num) -> Num {
        match self {
            Angle::Rad => r,
            _ => (r * self.turn() / (Num::pi() * n(2))).arred(40),
        }
    }
    /// Volta inteira na unidade (360°, 2π, 400 grad).
    fn turn(self) -> Num {
        match self {
            Angle::Deg => n(360),
            Angle::Rad => Num::pi() * n(2),
            Angle::Grad => n(400),
        }
    }
}

const INVALID: &str = "Entrada inválida";

/// Seno e cosseno; fora do radiano, reduz primeiro (exato nos múltiplos de 90°).
fn sin_cos(x: Num, a: Angle) -> (Num, Num) {
    if a == Angle::Rad { x.sen_cos() } else { a.to_rad(x.modulo(a.turn())).sen_cos() }
}

/// Aplica uma função de um argumento. Devolve o resultado e o nome para a expressão.
pub fn function(name: &str, x: Num, angle: Angle) -> Result<(Num, &'static str), &'static str> {
    let inv = |v: Num| if v.zero() { Err(INVALID) } else { Ok(n(1) / v) };
    let ang = |r: Num| Ok(angle.from_rad(r));
    let (r, label): (Result<Num, &'static str>, &'static str) = match name {
        "sqr" => (Ok(x * x), "sqr"),
        "cube" => (Ok(x * x * x), "cube"),
        "sqrt" => (if x.negativo() { Err(INVALID) } else { Ok(x.raiz()) }, "√"),
        "cbrt" => (Ok(if x.zero() { x } else if x.negativo() { -raiz_n(-x, n(3)) } else { raiz_n(x, n(3)) }), "cuberoot"),
        "inv" => (if x.zero() { Err("Não é possível dividir por zero") } else { Ok(n(1) / x) }, "1/"),
        "abs" => (Ok(x.abs()), "abs"),
        "floor" => (Ok(x.floor()), "floor"),
        "ceil" => (Ok(x.ceil()), "ceil"),
        "exp10" => (Ok(n(10).potencia(x)), "10^"),
        "exp2" => (Ok(n(2).potencia(x)), "2^"),
        "expe" => (Ok(x.exp()), "e^"),
        "log" => (if x <= Num::ZERO { Err(INVALID) } else { Ok(x.log10()) }, "log"),
        "ln" => (if x <= Num::ZERO { Err(INVALID) } else { Ok(x.ln()) }, "ln"),
        "fact" => (x.fatorial(), "fact"),
        "neg" => (Ok(-x), "negate"),
        // Graus decimais <-> graus,minutos segundos (1,5 <-> 1,30).
        "dms" => (Ok(sexagesimal(x, 60, 100)), "dms"),
        "deg" => (Ok(sexagesimal(x, 100, 60)), "degrees"),
        "sin" => (Ok(sin_cos(x, angle).0), "sin"),
        "cos" => (Ok(sin_cos(x, angle).1), "cos"),
        "tan" => {
            let (s, c) = sin_cos(x, angle);
            (if c.zero() { Err(INVALID) } else { Ok(s / c) }, "tan")
        }
        "sec" => (inv(sin_cos(x, angle).1), "sec"),
        "csc" => (inv(sin_cos(x, angle).0), "csc"),
        "cot" => {
            let (s, c) = sin_cos(x, angle);
            (if s.zero() { Err(INVALID) } else { Ok(c / s) }, "cot")
        }
        "asin" => (if x.abs() > n(1) { Err(INVALID) } else { ang(x.asin()) }, "sin⁻¹"),
        "acos" => (if x.abs() > n(1) { Err(INVALID) } else { ang(x.acos()) }, "cos⁻¹"),
        "atan" => (ang(x.atan()), "tan⁻¹"),
        "asec" => (if x.abs() < n(1) { Err(INVALID) } else { ang((n(1) / x).acos()) }, "sec⁻¹"),
        "acsc" => (if x.abs() < n(1) { Err(INVALID) } else { ang((n(1) / x).asin()) }, "csc⁻¹"),
        "acot" => (if x.zero() { ang(Num::pi() / n(2)) } else { ang((n(1) / x).atan()) }, "cot⁻¹"),
        "sinh" => (Ok(x.sinh()), "sinh"),
        "cosh" => (Ok(x.cosh()), "cosh"),
        "tanh" => (Ok(x.tanh()), "tanh"),
        "sech" => (inv(x.cosh()), "sech"),
        "csch" => (inv(x.sinh()), "csch"),
        "coth" => (inv(x.tanh()), "coth"),
        "asinh" => (Ok(x.asinh()), "sinh⁻¹"),
        "acosh" => (if x < n(1) { Err(INVALID) } else { Ok(x.acosh()) }, "cosh⁻¹"),
        "atanh" => (if x.abs() >= n(1) { Err(INVALID) } else { Ok(x.atanh()) }, "tanh⁻¹"),
        "asech" => (if x <= Num::ZERO || x > n(1) { Err(INVALID) } else { Ok((n(1) / x).acosh()) }, "sech⁻¹"),
        "acsch" => (if x.zero() { Err(INVALID) } else { Ok((n(1) / x).asinh()) }, "csch⁻¹"),
        "acoth" => (if x.abs() <= n(1) { Err(INVALID) } else { Ok((n(1) / x).atanh()) }, "coth⁻¹"),
        _ => return Err(INVALID),
    };
    let r = r?;
    if r.estourou() { Err("Estouro") } else { Ok((r, label)) }
}

fn sexagesimal(x: Num, de: i64, para: i64) -> Num {
    let a = x.abs().arred(40);
    let g = a.trunc();
    let mf = (a - g) * n(de);
    let m = mf.trunc();
    let s = (mf - m) * n(de);
    let r = g + m / n(para) + s / n(para * para);
    if x.negativo() { -r } else { r }
}

pub struct Sci {
    toks: Vec<Tok<SOp>>,
    /// Número sendo digitado ('.' decimal, pode ter "e+3").
    entry: String,
    /// Operando atual quando não há digitação (resultado de função, constante...).
    cur: Num,
    cur_label: Option<String>,
    /// Existe um operando atual (digitado ou calculado) ainda fora da expressão.
    pending: bool,
    /// Depois de "=": a expressão fica visível até a próxima ação.
    done: bool,
    shown: String,
    last: Option<(SOp, Num)>,
    pub angle: Angle,
    pub second: bool,
    pub trig_second: bool,
    pub hyp: bool,
    pub fe: bool,
    pub error: Option<&'static str>,
    pub memory: Vec<Num>,
    pub history: Vec<History>,
    seed: u64,
}

impl Default for Sci {
    fn default() -> Self {
        Self::new()
    }
}

impl Sci {
    pub fn new() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15)
            | 1;
        Sci {
            toks: Vec::new(),
            entry: String::new(),
            cur: Num::ZERO,
            cur_label: None,
            pending: false,
            done: false,
            shown: String::new(),
            last: None,
            angle: Angle::Deg,
            second: false,
            trig_second: false,
            hyp: false,
            fe: false,
            error: None,
            memory: Vec::new(),
            history: Vec::new(),
            seed,
        }
    }

    fn typing(&self) -> bool {
        !self.entry.is_empty()
    }

    /// Valor do operando atual (o que está no visor).
    pub fn current(&self) -> Num {
        if self.typing() { parse_entry(&self.entry) } else { self.cur }
    }

    /// Depois de MS, M+ e M-, o próximo dígito começa um número novo, como no original.
    pub fn congelar(&mut self) {
        if self.typing() {
            self.cur = self.current();
            self.cur_label = None;
            self.entry.clear();
        }
    }

    pub fn display(&self) -> String {
        if let Some(e) = self.error {
            return e.to_string();
        }
        if self.typing() {
            return format_entry(&self.entry);
        }
        if self.fe { self.cur.fmt_fe(DIGITOS) } else { txt(self.cur) }
    }

    pub fn expression(&self) -> String {
        if self.done || self.error.is_some() {
            return self.shown.clone();
        }
        let mut s = expr::text(&self.toks, txt);
        if self.pending && !self.typing() {
            if let Some(l) = &self.cur_label {
                if !s.is_empty() && !s.ends_with('(') {
                    s.push(' ');
                }
                s.push_str(l);
            }
        }
        s
    }

    /// Parênteses abertos (o Windows mostra a contagem no botão "(").
    pub fn open_parens(&self) -> i32 {
        expr::depth(&self.toks)
    }

    fn reset_keep(&mut self) {
        let keep = Sci {
            angle: self.angle,
            fe: self.fe,
            memory: std::mem::take(&mut self.memory),
            history: std::mem::take(&mut self.history),
            seed: self.seed,
            ..Sci::new()
        };
        *self = keep;
    }

    /// Começa uma expressão nova depois de "=" (o resultado continua no visor).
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

    fn current_tok(&self) -> Tok<SOp> {
        if self.typing() {
            Tok::Num(parse_entry(&self.entry), None)
        } else {
            Tok::Num(self.cur, self.cur_label.clone())
        }
    }

    pub fn press(&mut self, key: &str) {
        if self.error.is_some() {
            match key {
                "C" | "CE" | "back" | "=" => return self.reset_keep(),
                k if k.len() == 1 && k.chars().all(|c| c.is_ascii_digit()) => self.reset_keep(),
                _ => return,
            }
        }
        match key {
            "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => self.digit(key),
            "," | "." => self.decimal(),
            "+" => self.operator(SOp::Add),
            "-" => self.operator(SOp::Sub),
            "*" => self.operator(SOp::Mul),
            "/" => self.operator(SOp::Div),
            "mod" => self.operator(SOp::Mod),
            "pow" => self.operator(SOp::Pow),
            "root" => self.operator(SOp::Root),
            "logy" => self.operator(SOp::LogBase),
            "(" => self.open(),
            ")" => self.close(),
            "=" => self.equals(),
            "back" => self.backspace(),
            "CE" => {
                self.entry.clear();
                self.cur = Num::ZERO;
                self.cur_label = None;
                self.pending = false;
                if self.done {
                    self.done = false;
                    self.toks.clear();
                    self.shown.clear();
                }
            }
            "C" => self.reset_keep(),
            "exp" => self.exp(),
            "pi" => self.constant(Num::pi(), "π"),
            "e" => self.constant(Num::e(), "e"),
            "rand" => {
                self.seed ^= self.seed << 13;
                self.seed ^= self.seed >> 7;
                self.seed ^= self.seed << 17;
                let v = (self.seed >> 11) as f64 / (1u64 << 53) as f64;
                self.constant(Num::from(v), "");
            }
            "neg" => self.negate(),
            "2nd" => self.second = !self.second,
            "trig2nd" => self.trig_second = !self.trig_second,
            "hyp" => self.hyp = !self.hyp,
            "fe" => self.fe = !self.fe,
            "angle" => self.angle = self.angle.next(),
            "MC" => self.memory.clear(),
            "MR" => self.recall_memory(0),
            "MS" => {
                let v = self.current();
                self.memory.insert(0, v);
                self.congelar();
            }
            "M+" | "M-" => {
                let v = self.current();
                mem_soma(&mut self.memory, 0, if key == "M+" { v } else { -v });
                self.congelar();
            }
            f => self.unary(f),
        }
    }

    pub fn recall_memory(&mut self, i: usize) {
        if let Some(m) = self.memory.get(i).copied() {
            if self.error.is_some() {
                self.reset_keep();
            }
            self.constant(m, "");
        }
    }

    pub fn set_angle(&mut self, a: Angle) {
        self.angle = a;
    }

    fn digit(&mut self, d: &str) {
        self.leave_done();
        if self.last_is_close() {
            return;
        }
        if !self.typing() {
            self.entry.clear();
            self.cur_label = None;
        }
        if let Some((_, exp)) = self.entry.split_once('e') {
            let digits = exp.trim_start_matches(['+', '-']);
            if digits.len() >= 4 {
                return;
            }
            if digits == "0" {
                self.entry.pop();
            }
            self.entry.push_str(d);
        } else {
            let digits = self.entry.chars().filter(|c| c.is_ascii_digit()).count();
            if digits >= DIGITOS {
                return;
            }
            if self.entry == "0" {
                self.entry.clear();
            }
            if self.entry == "-0" {
                self.entry = "-".into();
            }
            self.entry.push_str(d);
        }
        self.pending = true;
    }

    fn decimal(&mut self) {
        self.leave_done();
        if self.last_is_close() {
            return;
        }
        if !self.typing() {
            self.entry = "0".into();
            self.cur_label = None;
        }
        if !self.entry.contains('.') && !self.entry.contains('e') {
            self.entry.push('.');
        }
        self.pending = true;
    }

    fn exp(&mut self) {
        self.leave_done();
        if self.last_is_close() {
            return;
        }
        if !self.typing() {
            let t = self.cur.cru(DIGITOS);
            self.entry = if t.contains('e') { "0".into() } else { t };
            self.cur_label = None;
        }
        if !self.entry.contains('e') {
            self.entry.push_str("e+");
        }
        self.pending = true;
    }

    fn constant(&mut self, v: Num, label: &str) {
        self.leave_done();
        if self.last_is_close() {
            return;
        }
        self.entry.clear();
        self.cur = v;
        self.cur_label = if label.is_empty() { None } else { Some(label.into()) };
        self.pending = true;
    }

    fn backspace(&mut self) {
        if self.done {
            self.done = false;
            self.toks.clear();
            self.shown.clear();
            return;
        }
        if !self.typing() {
            return;
        }
        if self.entry.ends_with("e+") || self.entry.ends_with("e-") {
            self.entry.truncate(self.entry.len() - 2);
        } else {
            self.entry.pop();
        }
        if self.entry == "-" || self.entry.is_empty() {
            self.entry.clear();
            self.cur = Num::ZERO;
            self.cur_label = None;
        }
    }

    fn negate(&mut self) {
        if self.typing() {
            if let Some(i) = self.entry.find('e') {
                // No expoente, troca o sinal dele.
                let sign = if self.entry[i + 1..].starts_with('-') { "+" } else { "-" };
                self.entry.replace_range(i + 1..i + 2, sign);
            } else if let Some(rest) = self.entry.strip_prefix('-') {
                self.entry = rest.to_string();
            } else {
                self.entry.insert(0, '-');
            }
            return;
        }
        self.unary("neg");
    }

    /// Função de um argumento: sobre o operando atual, o grupo entre parênteses
    /// recém-fechado ou o valor do visor.
    fn unary(&mut self, name: &str) {
        let angle = self.angle;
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
            let v = match expr::evaluate(inner, &()) {
                Ok(v) => v,
                Err(e) => return self.fail(e),
            };
            let label = expr::text(inner, txt);
            match function(name, v, angle) {
                Ok((r, f)) => {
                    self.toks.truncate(start);
                    self.toks.push(Tok::Num(r, Some(format!("{f}{label}"))));
                    self.cur = r;
                    self.cur_label = None;
                    self.entry.clear();
                    self.pending = false;
                }
                Err(e) => self.fail(e),
            }
            return;
        }
        let x = self.current();
        let inner = if self.typing() || self.cur_label.is_none() || self.done {
            txt(x)
        } else {
            self.cur_label.clone().unwrap_or_default()
        };
        self.leave_done();
        match function(name, x, angle) {
            Ok((r, f)) => {
                self.entry.clear();
                self.cur = r;
                self.cur_label = Some(format!("{f}({inner})"));
                self.pending = true;
            }
            Err(e) => {
                self.shown = format!("{} {}", expr::text(&self.toks, txt), format!("{}({inner})", fname(name))).trim().to_string();
                self.fail(e);
            }
        }
    }

    fn operator(&mut self, op: SOp) {
        if self.done {
            let v = self.cur;
            self.done = false;
            self.shown.clear();
            self.toks = vec![Tok::Num(v, None)];
            self.pending = false;
        } else if self.pending {
            let t = self.current_tok();
            self.toks.push(t);
        } else {
            match self.toks.last() {
                Some(Tok::Op(_)) => {
                    // Troca de operador.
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
        self.entry.clear();
        self.cur_label = None;
        self.pending = false;
        self.show_partial();
    }

    fn show_partial(&mut self) {
        let mut t = self.toks.clone();
        // O operador no fim só serve para forçar as reduções de maior precedência.
        if let Some(Tok::Op(_)) = t.last() {
            let op = t.pop();
            match expr::partial(&t, &()) {
                Ok(_) => {}
                Err(e) => return self.fail(e),
            }
            t.push(op.unwrap());
        }
        match expr::partial(&t, &()) {
            Ok(Some(v)) => self.cur = v,
            Ok(None) => {}
            Err(e) => self.fail(e),
        }
    }

    fn open(&mut self) {
        self.leave_done();
        if self.pending || self.last_is_close() {
            // "2(" vira "2 × (".
            if self.pending {
                let t = self.current_tok();
                self.toks.push(t);
            }
            self.toks.push(Tok::Op(SOp::Mul));
        }
        self.toks.push(Tok::Open);
        self.entry.clear();
        self.cur_label = None;
        self.pending = false;
        self.cur = Num::ZERO;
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
        self.entry.clear();
        self.cur_label = None;
        self.pending = false;
        self.show_partial();
    }

    fn equals(&mut self) {
        if self.done {
            match self.last {
                Some((op, b)) => {
                    self.toks = vec![Tok::Num(self.cur, None), Tok::Op(op), Tok::Num(b, None)];
                }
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
        let text = format!("{} =", expr::text(&self.toks, txt));
        match expr::evaluate(&self.toks, &()) {
            Ok(r) => {
                self.history.insert(0, History { expression: text.clone(), result: txt(r), value: r });
                self.history.truncate(100);
                self.shown = text;
                self.done = true;
                self.cur = r;
                self.cur_label = None;
                self.entry.clear();
                self.pending = false;
            }
            Err(e) => {
                self.shown = text;
                self.fail(e);
            }
        }
    }

    fn fail(&mut self, e: &'static str) {
        if self.shown.is_empty() {
            self.shown = expr::text(&self.toks, txt);
        }
        self.error = Some(e);
        self.toks.clear();
        self.entry.clear();
        self.pending = false;
        self.done = false;
    }

    /// Recupera um item do histórico (resultado no visor, expressão acima).
    pub fn recall(&mut self, h: &History) {
        let v = h.value;
        self.reset_keep();
        self.shown = h.expression.clone();
        self.done = true;
        self.cur = v;
    }
}

fn fname(name: &str) -> &str {
    function(name, n(1), Angle::Deg).map(|(_, l)| l).unwrap_or(name)
}

fn parse_entry(e: &str) -> Num {
    let mut s = e.to_string();
    if s.ends_with('e') || s.ends_with("e+") || s.ends_with("e-") {
        s.push('0');
    }
    Num::ler(&s).unwrap_or_default()
}

fn format_entry(e: &str) -> String {
    match e.split_once('e') {
        Some((m, x)) => {
            let digits = x.trim_start_matches(['+', '-']);
            let sign = if x.starts_with('-') { "-" } else { "+" };
            format!("{}e{}{}", group(m), sign, if digits.is_empty() { "0" } else { digits })
        }
        None => group(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(keys: &[&str]) -> String {
        let mut c = Sci::new();
        for k in keys {
            c.press(k);
        }
        c.display()
    }

    fn run_angle(a: Angle, keys: &[&str]) -> String {
        let mut c = Sci::new();
        c.set_angle(a);
        for k in keys {
            c.press(k);
        }
        c.display()
    }

    #[test]
    fn precedencia() {
        assert_eq!(run(&["2", "+", "3", "*", "4", "="]), "14");
        assert_eq!(run(&["2", "*", "3", "+", "4", "="]), "10");
        assert_eq!(run(&["2", "+", "3", "*", "4", "pow", "2", "="]), "50");
        assert_eq!(run(&["1", "0", "-", "4", "-", "3", "="]), "3");
        assert_eq!(run(&["2", "pow", "3", "pow", "2", "="]), "512"); // associa à direita
        assert_eq!(run(&["7", "mod", "3", "+", "1", "="]), "2");
    }

    #[test]
    fn parcial_no_visor() {
        assert_eq!(run(&["2", "+", "3", "*"]), "3");
        assert_eq!(run(&["2", "*", "3", "+"]), "6");
        assert_eq!(run(&["2", "+", "3", "*", "4", "+"]), "14");
    }

    #[test]
    fn parenteses() {
        assert_eq!(run(&["(", "2", "+", "3", ")", "*", "4", "="]), "20");
        assert_eq!(run(&["2", "*", "(", "3", "+", "4"]), "4");
        assert_eq!(run(&["2", "*", "(", "3", "+", "4", ")"]), "7");
        assert_eq!(run(&["2", "*", "(", "3", "+", "4", "="]), "14"); // fecha sozinho
        assert_eq!(run(&["2", "(", "3", ")", "="]), "6"); // multiplicação implícita
        assert_eq!(run(&["(", "1", "+", "3", ")", "sqrt", "="]), "2");
        let mut c = Sci::new();
        for k in ["(", "1", "+", "3", ")", "sqrt", "+", "1", "="] {
            c.press(k);
        }
        assert_eq!(c.display(), "3");
        assert_eq!(c.expression(), "√(1 + 3) + 1 =");
    }

    #[test]
    fn trigonometria_graus() {
        assert_eq!(run_angle(Angle::Deg, &["3", "0", "sin"]), "0,5");
        assert_eq!(run_angle(Angle::Deg, &["1", "8", "0", "sin"]), "0");
        assert_eq!(run_angle(Angle::Deg, &["9", "0", "cos"]), "0");
        assert_eq!(run_angle(Angle::Deg, &["6", "0", "cos"]), "0,5");
        assert_eq!(run_angle(Angle::Deg, &["4", "5", "tan"]), "1");
        assert_eq!(run_angle(Angle::Deg, &["9", "0", "tan"]), "Entrada inválida");
        assert_eq!(run_angle(Angle::Deg, &["1", "asin"]), "90");
        assert_eq!(run_angle(Angle::Deg, &["0", ",", "5", "acos"]), "60");
        assert_eq!(run_angle(Angle::Deg, &["2", "asin"]), "Entrada inválida");
    }

    #[test]
    fn trigonometria_radianos() {
        assert_eq!(run_angle(Angle::Rad, &["pi", "sin"]), "0");
        assert_eq!(run_angle(Angle::Rad, &["pi", "cos"]), "-1");
        assert_eq!(run_angle(Angle::Rad, &["1", "atan", "*", "4", "="]), Num::pi().fmt(DIGITOS));
        assert_eq!(run_angle(Angle::Rad, &["pi", "/", "6", "=", "sin"]), "0,5");
    }

    #[test]
    fn trigonometria_grados() {
        assert_eq!(run_angle(Angle::Grad, &["1", "0", "0", "sin"]), "1");
        assert_eq!(run_angle(Angle::Grad, &["2", "0", "0", "cos"]), "-1");
        assert_eq!(run_angle(Angle::Grad, &["5", "0", "tan"]), "1");
        assert_eq!(run_angle(Angle::Grad, &["1", "asin"]), "100");
    }

    #[test]
    fn hiperbolicas() {
        assert_eq!(run(&["0", "sinh"]), "0");
        assert_eq!(run(&["0", "cosh"]), "1");
        assert_eq!(run(&["1", "sinh", "asinh"]), "1");
        assert_eq!(run(&["1", "atanh"]), "Entrada inválida");
    }

    #[test]
    fn funcoes() {
        assert_eq!(run(&["5", "fact"]), "120");
        assert_eq!(run(&["0", "fact"]), "1");
        assert!(run(&["0", ",", "5", "fact"]).starts_with("0,88622692545275"));
        assert_eq!(run(&["1", "0", "0", "0", "log"]), "3");
        assert_eq!(run(&["e", "ln"]), "1");
        assert_eq!(run(&["3", "exp10"]), "1.000");
        assert_eq!(run(&["2", "7", "cbrt"]), "3");
        assert_eq!(run(&["8", "root", "3", "="]), "2");
        assert_eq!(run(&["8", "logy", "2", "="]), "3");
        assert_eq!(run(&["5", "neg", "abs"]), "5");
        assert_eq!(run(&["4", "inv"]), "0,25");
        assert_eq!(run(&["2", "pow", "1", "0", "="]), "1.024");
        assert_eq!(run(&["8", "neg", "root", "3", "="]), "-2");
        assert_eq!(run(&["5", "neg", "mod", "3", "="]), "1");
        assert_eq!(run(&["1", ",", "5", "dms"]), "1,3");
        assert_eq!(run(&["1", ",", "3", "deg"]), "1,5");
    }

    #[test]
    fn notacao_cientifica() {
        assert_eq!(run(&["2", "exp", "3"]), "2e+3");
        assert_eq!(run(&["2", "exp", "3", "+", "1", "="]), "2.001");
        assert_eq!(run(&["2", "exp", "3", "neg", "="]), "0,002");
        let mut c = Sci::new();
        for k in ["1", "2", "3", "4", "fe"] {
            c.press(k);
        }
        c.press("=");
        assert_eq!(c.display(), "1,234e+3");
    }

    #[test]
    fn expressao_e_igual_repetido() {
        let mut c = Sci::new();
        for k in ["2", "sqr", "+", "3", "="] {
            c.press(k);
        }
        assert_eq!(c.expression(), "sqr(2) + 3 =");
        assert_eq!(c.display(), "7");
        c.press("=");
        assert_eq!(c.display(), "10");
        assert_eq!(c.history.len(), 2);
    }

    #[test]
    fn precisao_de_32_digitos() {
        assert_eq!(run(&["1", "/", "3", "="]), "0,33333333333333333333333333333333");
        assert_eq!(run(&["1", "/", "3", "*", "3", "-", "1", "="]), "0");
        assert_eq!(run(&["2", "0", "0", "fact"]), "7,8865786736479050355236321393219e+374");
        assert_eq!(run(&["1", "exp", "9", "9", "9", "9", "*", "1", "0", "="]), "Estouro");
        assert_eq!(run(&["2", "sqrt", "sqr"]), "2");
        assert_eq!(run_angle(Angle::Deg, &["3", "6", "0", "0", "0", "0", "0", "0", "3", "0", "sin"]), "0,5");
    }

    #[test]
    fn erros() {
        assert_eq!(run(&["5", "/", "0", "="]), "Não é possível dividir por zero");
        assert_eq!(run(&["5", "/", "0", "=", "C", "2"]), "2");
        assert_eq!(run(&["1", "neg", "log"]), "Entrada inválida");
    }
}
