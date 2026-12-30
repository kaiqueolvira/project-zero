//! Motor da calculadora padrão, no comportamento clássico do Windows:
//! operações encadeadas da esquerda para a direita, "=" repetido reaplica a
//! última operação, e % calcula a porcentagem do acumulador.

use crate::num::Num;

/// Dígitos no visor da Padrão, como no original.
pub const DIGITOS: usize = 16;

fn txt(v: Num) -> String {
    v.fmt(DIGITOS)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

impl Op {
    fn symbol(self) -> &'static str {
        match self {
            Op::Add => "+",
            Op::Sub => "−",
            Op::Mul => "×",
            Op::Div => "÷",
        }
    }
    fn apply(self, a: Num, b: Num) -> Result<Num, &'static str> {
        let r = match self {
            Op::Add => a + b,
            Op::Sub => a - b,
            Op::Mul => a * b,
            Op::Div => {
                if b.zero() {
                    return Err(if a.zero() { "Resultado indefinido" } else { "Não é possível dividir por zero" });
                }
                a / b
            }
        };
        if r.estourou() { Err("Estouro") } else { Ok(r) }
    }
}

#[derive(Clone)]
pub struct History {
    pub expression: String,
    pub result: String,
    /// O resultado com toda a precisão.
    pub value: Num,
}

#[derive(Default)]
pub struct Calc {
    /// Número sendo digitado (texto cru, com '.' como decimal).
    entry: String,
    /// Valor mostrado quando não há digitação em curso.
    value: Num,
    acc: Option<Num>,
    op: Option<Op>,
    /// Para "=" repetido: última operação e operando.
    last: Option<(Op, Num)>,
    /// Texto da expressão acima do visor.
    pub expression: String,
    /// Depois de "=" ou de uma função unária, o próximo dígito começa número novo.
    fresh: bool,
    /// Já existe um segundo operando (digitado ou calculado) desde o último operador.
    operand: bool,
    pub error: Option<&'static str>,
    /// Lista da memória: o mais novo primeiro.
    pub memory: Vec<Num>,
    pub history: Vec<History>,
}

impl Calc {
    pub fn new() -> Self {
        Self { fresh: true, ..Default::default() }
    }

    pub fn current(&self) -> Num {
        if self.entry.is_empty() { self.value } else { Num::ler(&self.entry).unwrap_or_default() }
    }

    fn set_value(&mut self, v: Num) {
        self.value = v;
        self.entry.clear();
        self.fresh = true;
    }

    /// Depois de MS, M+ e M-, o próximo dígito começa um número novo, como no original.
    pub fn congelar(&mut self) {
        if !self.entry.is_empty() {
            self.set_value(self.current());
        }
    }

    pub fn display(&self) -> String {
        if let Some(e) = self.error {
            return e.to_string();
        }
        if !self.entry.is_empty() {
            format_entry(&self.entry)
        } else {
            txt(self.value)
        }
    }

    pub fn press(&mut self, key: &str) {
        if self.error.is_some() {
            // Em erro, só limpar ou digitar recomeça.
            match key {
                "C" | "CE" | "back" | "=" => {
                    self.recomeca();
                    return;
                }
                k if k.len() == 1 && k.chars().all(|c| c.is_ascii_digit()) => {
                    self.recomeca();
                }
                _ => return,
            }
        }
        match key {
            "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => self.digit(key),
            "," | "." => self.decimal(),
            "+" => self.operator(Op::Add),
            "-" => self.operator(Op::Sub),
            "*" | "x" | "X" => self.operator(Op::Mul),
            "/" => self.operator(Op::Div),
            "=" => self.equals(),
            "back" => self.backspace(),
            "CE" => {
                self.entry.clear();
                self.value = Num::ZERO;
                if self.op.is_none() {
                    self.expression.clear();
                }
            }
            "C" => {
                self.recomeca();
            }
            "neg" => self.negate(),
            "%" => self.percent(),
            "inv" => self.unary("1/", |x| if x.zero() { Err("Não é possível dividir por zero") } else { Ok(Num::from(1i64) / x) }),
            "sqr" => self.unary("sqr", |x| Ok(x * x)),
            "sqrt" => self.unary("√", |x| if x.negativo() { Err("Entrada inválida") } else { Ok(x.raiz()) }),
            "MC" => self.memory.clear(),
            "MR" => self.recall_memory(0),
            "MS" => {
                let v = self.current();
                self.memory.insert(0, v);
                self.congelar();
            }
            "M+" => {
                let v = self.current();
                mem_soma(&mut self.memory, 0, v);
                self.congelar();
            }
            "M-" => {
                let v = self.current();
                mem_soma(&mut self.memory, 0, -v);
                self.congelar();
            }
            _ => {}
        }
    }

    /// Limpa tudo menos a memória e o histórico.
    fn recomeca(&mut self) {
        *self = Self { memory: std::mem::take(&mut self.memory), history: std::mem::take(&mut self.history), ..Self::new() };
    }

    pub fn recall_memory(&mut self, i: usize) {
        if let Some(m) = self.memory.get(i).copied() {
            if self.error.is_some() {
                self.recomeca();
            }
            if self.op.is_none() {
                self.expression.clear();
            }
            self.set_value(m);
            self.operand = true;
        }
    }

    fn digit(&mut self, d: &str) {
        if self.fresh {
            self.entry.clear();
            self.fresh = false;
            if self.op.is_none() {
                self.expression.clear();
                self.last = None;
            }
        }
        let digits = self.entry.chars().filter(|c| c.is_ascii_digit()).count();
        if digits >= 16 {
            return;
        }
        if self.entry == "0" {
            self.entry.clear();
        }
        if self.entry == "-0" {
            self.entry = "-".into();
        }
        self.entry.push_str(d);
        self.operand = true;
    }

    fn decimal(&mut self) {
        if self.fresh {
            self.entry = "0".into();
            self.fresh = false;
            if self.op.is_none() {
                self.expression.clear();
            }
        }
        if self.entry.is_empty() {
            self.entry = "0".into();
        }
        if !self.entry.contains('.') {
            self.entry.push('.');
        }
        self.operand = true;
    }

    fn backspace(&mut self) {
        if self.fresh {
            // Depois de "=", Apagar só limpa a expressão (como no Windows).
            if self.op.is_none() {
                self.expression.clear();
            }
            return;
        }
        self.entry.pop();
        if self.entry == "-" || self.entry.is_empty() {
            self.entry.clear();
            self.value = Num::ZERO;
        }
    }

    fn negate(&mut self) {
        if !self.entry.is_empty() && !self.fresh {
            if let Some(rest) = self.entry.strip_prefix('-') {
                self.entry = rest.to_string();
            } else {
                self.entry.insert(0, '-');
            }
        } else {
            let v = -self.current();
            self.value = v;
            self.entry.clear();
        }
        self.operand = true;
    }

    fn operator(&mut self, op: Op) {
        let cur = self.current();
        // Trocar o operador sem número novo digitado.
        if self.op.is_some() && !self.operand {
            self.op = Some(op);
            self.expression = format!("{} {}", txt(self.acc.unwrap_or(cur)), op.symbol());
            return;
        }
        let result = match (self.acc, self.op) {
            (Some(a), Some(prev)) => match prev.apply(a, cur) {
                Ok(r) => r,
                Err(e) => return self.fail(e),
            },
            _ => cur,
        };
        self.acc = Some(result);
        self.op = Some(op);
        self.last = None;
        self.expression = format!("{} {}", txt(result), op.symbol());
        self.set_value(result);
        self.operand = false;
    }

    fn equals(&mut self) {
        let cur = self.current();
        let (a, op, b) = match (self.acc, self.op) {
            (Some(a), Some(op)) => (a, op, cur),
            _ => match self.last {
                Some((op, b)) => (cur, op, b),
                None => {
                    self.expression = format!("{} =", txt(cur));
                    self.set_value(cur);
                    return;
                }
            },
        };
        let expr = format!("{} {} {} =", txt(a), op.symbol(), txt(b));
        match op.apply(a, b) {
            Ok(r) => {
                self.history.insert(0, History { expression: expr.clone(), result: txt(r), value: r });
                self.history.truncate(100);
                self.expression = expr;
                self.acc = None;
                self.op = None;
                self.last = Some((op, b));
                self.set_value(r);
            }
            Err(e) => {
                self.expression = expr;
                self.fail(e);
            }
        }
    }

    fn percent(&mut self) {
        let cur = self.current();
        let v = match (self.acc, self.op) {
            (Some(a), Some(Op::Add | Op::Sub)) => a * cur / Num::from(100i64),
            (Some(_), Some(_)) => cur / Num::from(100i64),
            _ => Num::ZERO,
        };
        match self.op {
            Some(op) => self.expression = format!("{} {} {}", txt(self.acc.unwrap_or_default()), op.symbol(), txt(v)),
            None => self.expression = txt(v),
        }
        self.set_value(v);
        self.operand = true;
    }

    fn unary(&mut self, name: &str, f: impl Fn(Num) -> Result<Num, &'static str>) {
        let cur = self.current();
        let label = format!("{}({})", name, txt(cur));
        match f(cur).and_then(|r| if r.estourou() { Err("Estouro") } else { Ok(r) }) {
            Ok(r) => {
                self.expression = match (self.acc, self.op) {
                    (Some(a), Some(op)) => format!("{} {} {}", txt(a), op.symbol(), label),
                    _ => label,
                };
                // O resultado vira o operando atual; o próximo dígito recomeça.
                self.set_value(r);
                self.operand = true;
            }
            Err(e) => {
                self.expression = label;
                self.fail(e);
            }
        }
    }

    fn fail(&mut self, e: &'static str) {
        self.error = Some(e);
        self.acc = None;
        self.op = None;
        self.entry.clear();
    }

    pub fn recall(&mut self, index: usize) {
        if let Some(h) = self.history.get(index) {
            let v = h.value;
            let expr = h.expression.clone();
            self.error = None;
            self.acc = None;
            self.op = None;
            self.expression = expr;
            self.set_value(v);
        }
    }
}


/// Soma `v` ao item `i` da memória (ou cria o primeiro, como no original).
pub fn mem_soma(m: &mut Vec<Num>, i: usize, v: Num) {
    match m.get_mut(i) {
        Some(x) => *x = *x + v,
        None => m.insert(0, v),
    }
}

/// Formata um número no padrão brasileiro: 1.234.567,89 (até 16 dígitos significativos).
pub fn format_number(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let abs = v.abs();
    if !(1e-15..1e16).contains(&abs) {
        let s = format!("{:.15e}", v);
        let (mant, exp) = s.split_once('e').unwrap_or((&s, "0"));
        let mant = mant.trim_end_matches('0').trim_end_matches('.');
        let exp: i32 = exp.parse().unwrap_or(0);
        let sign = if exp >= 0 { "+" } else { "-" };
        return format!("{}e{}{}", mant.replace('.', ","), sign, exp.abs());
    }
    let int_digits = abs.log10().floor() as i32 + 1;
    let decimals = (16 - int_digits.max(1)).clamp(0, 15) as usize;
    let trim = |s: String| if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    let s = trim(format!("{:.*}", decimals, v));
    // Ruído de ponto flutuante no 16º dígito (ex.: 60,00000000000001): com 15 dígitos
    // o número fica bem mais curto, então usa essa forma.
    let s15 = trim(format!("{:.*}", decimals.saturating_sub(1), v));
    let s = if s15.len() + 2 <= s.len() { s15 } else { s };
    if s == "-0" {
        return "0".into();
    }
    group(&s)
}

/// Formata o texto que está sendo digitado (mantém vírgula e zeros finais).
fn format_entry(entry: &str) -> String {
    group(entry)
}

pub fn group(s: &str) -> String {
    let (neg, s) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s),
    };
    let (int, frac) = match s.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (s, None),
    };
    let mut out = String::new();
    let len = int.len();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    if out.is_empty() {
        out.push('0');
    }
    if let Some(f) = frac {
        out.push(',');
        out.push_str(f);
    }
    if neg { format!("-{out}") } else { out }
}

pub fn parse_display(s: &str) -> f64 {
    s.replace('.', "").replace(',', ".").replace("e+", "e").parse().unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(keys: &[&str]) -> String {
        let mut c = Calc::new();
        for k in keys {
            c.press(k);
        }
        c.display()
    }

    #[test]
    fn basic() {
        assert_eq!(run(&["1", "2", "+", "3", "="]), "15");
        assert_eq!(run(&["1", "0", "/", "4", "="]), "2,5");
        assert_eq!(run(&["2", "+", "3", "*", "4", "="]), "20");
    }

    #[test]
    fn repeated_equals() {
        assert_eq!(run(&["2", "+", "3", "=", "="]), "8");
    }

    #[test]
    fn percent() {
        assert_eq!(run(&["2", "0", "0", "+", "1", "0", "%", "="]), "220");
    }

    #[test]
    fn grouping() {
        assert_eq!(format_number(1234567.5), "1.234.567,5");
        assert_eq!(format_number(0.1 + 0.2), "0,3");
        assert_eq!(run(&["1", ",", "0", "0"]), "1,00");
    }

    #[test]
    fn div_zero() {
        assert_eq!(run(&["5", "/", "0", "="]), "Não é possível dividir por zero");
        assert_eq!(run(&["5", "/", "0", "=", "C", "2"]), "2");
    }

    #[test]
    fn precisao_e_valores_enormes() {
        assert_eq!(run(&[",", "1", "+", ",", "2", "-", ",", "3", "="]), "0");
        let mut c = Calc::new();
        c.press("1");
        for _ in 0..40 {
            for k in ["*", "1", "0", "0", "0", "0", "0", "0", "0", "0", "0", "0"] {
                c.press(k);
            }
        }
        c.press("=");
        assert_eq!(c.display(), "1e+400");
    }

    #[test]
    fn lista_de_memoria() {
        let mut c = Calc::new();
        for k in ["5", "MS", "7", "MS", "2", "M+"] {
            c.press(k);
        }
        assert_eq!(c.memory, vec![Num::from(9i64), Num::from(5i64)]);
        c.recall_memory(1);
        assert_eq!(c.display(), "5");
        mem_soma(&mut c.memory, 1, Num::from(-6i64));
        assert_eq!(c.memory[1], Num::from(-1i64));
        c.press("MC");
        assert!(c.memory.is_empty());
        c.press("M-");
        assert_eq!(c.memory, vec![Num::from(-5i64)]);
    }

    #[test]
    fn unary() {
        assert_eq!(run(&["9", "sqrt"]), "3");
        assert_eq!(run(&["2", "+", "9", "sqrt", "="]), "5");
        assert_eq!(run(&["4", "inv"]), "0,25");
    }
}
