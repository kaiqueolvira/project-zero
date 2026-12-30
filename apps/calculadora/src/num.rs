//! Número decimal de alta precisão (56 dígitos), para a Padrão e a Científica se comportarem
//! como a Calculadora do Windows: 0,1 + 0,2 − 0,3 = 0, 200! existe, 1e300 × 1e300 também.
//! O visor mostra 16 (Padrão) ou 32 (Científica) dígitos; o resto é folga para arredondar.

use std::cmp::Ordering;
use std::sync::OnceLock;

const P: usize = 56;
/// Dígitos confiáveis: resultados de função são arredondados aqui, e uma subtração que sobra
/// menos que isso é só ruído (1 ÷ 3 × 3 − 1 = 0).
const BOM: usize = 46;
/// Maior expoente aceito, como no original.
pub const EXP_MAX: i32 = 9999;

/// `d[0],d[1]d[2]... × 10^exp`; `d[0]` só é zero no número zero.
#[derive(Clone, Copy, PartialEq)]
pub struct Num {
    neg: bool,
    exp: i32,
    d: [u8; P],
}

impl std::fmt::Debug for Num {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&Num::fmt(*self, 32))
    }
}

impl Default for Num {
    fn default() -> Self {
        Num::ZERO
    }
}

impl From<i64> for Num {
    fn from(v: i64) -> Self {
        let s = v.unsigned_abs().to_string();
        let dig: Vec<u8> = s.bytes().map(|b| b - b'0').collect();
        Num::de_digitos(v < 0, &dig, dig.len() as i32 - 1)
    }
}

impl From<f64> for Num {
    fn from(v: f64) -> Self {
        if v.is_finite() { Num::ler(&format!("{v:e}")).unwrap_or(Num::ZERO) } else { Num::ZERO }
    }
}

impl std::ops::Neg for Num {
    type Output = Num;
    fn neg(mut self) -> Num {
        self.neg = !self.neg && !self.zero();
        self
    }
}

impl std::ops::Add for Num {
    type Output = Num;
    fn add(self, o: Num) -> Num {
        if self.zero() {
            return o;
        }
        if o.zero() {
            return self;
        }
        let (a, b) = if self.cmp_abs(&o) == Ordering::Less { (o, self) } else { (self, o) };
        let desl = (a.exp - b.exp) as usize;
        if desl > P + 1 {
            return a;
        }
        // posição 0 = "vai um"; a última é guarda para arredondar.
        let mut buf = [0i16; P + 2];
        for i in 0..P {
            buf[i + 1] = a.d[i] as i16;
        }
        let sinal = if a.neg == b.neg { 1 } else { -1 };
        for i in 0..P {
            if i + desl + 1 < P + 2 {
                buf[i + desl + 1] += sinal * b.d[i] as i16;
            }
        }
        for i in (1..P + 2).rev() {
            if buf[i] < 0 {
                buf[i] += 10;
                buf[i - 1] -= 1;
            } else if buf[i] > 9 {
                buf[i] -= 10;
                buf[i - 1] += 1;
            }
        }
        let dig: Vec<u8> = buf.iter().map(|v| *v as u8).collect();
        let r = Num::de_digitos(a.neg, &dig, a.exp + 1);
        if sinal < 0 && !r.zero() && r.exp < a.exp - BOM as i32 { Num::ZERO } else { r }
    }
}

impl std::ops::Sub for Num {
    type Output = Num;
    fn sub(self, o: Num) -> Num {
        self + (-o)
    }
}

impl std::ops::Mul for Num {
    type Output = Num;
    fn mul(self, o: Num) -> Num {
        if self.zero() || o.zero() {
            return Num::ZERO;
        }
        let mut acc = [0u32; 2 * P];
        for i in 0..P {
            let a = self.d[i] as u32;
            if a != 0 {
                for j in 0..P {
                    acc[i + j + 1] += a * o.d[j] as u32;
                }
            }
        }
        for i in (1..2 * P).rev() {
            acc[i - 1] += acc[i] / 10;
            acc[i] %= 10;
        }
        let dig: Vec<u8> = acc.iter().map(|v| *v as u8).collect();
        Num::de_digitos(self.neg != o.neg, &dig, self.exp.saturating_add(o.exp).saturating_add(1))
    }
}

impl std::ops::Div for Num {
    type Output = Num;
    /// Quem chama confere o divisor zero antes; aqui ele devolve zero em vez de travar.
    fn div(self, o: Num) -> Num {
        if self.zero() || o.zero() {
            return Num::ZERO;
        }
        let mut resto = [0i16; P + 1];
        for i in 0..P {
            resto[i + 1] = self.d[i] as i16;
        }
        let mut dig = [0u8; P + 2];
        for q in dig.iter_mut() {
            loop {
                // resto >= divisor?
                let maior = resto[0] > 0 || {
                    let mut m = true;
                    for i in 0..P {
                        if resto[i + 1] != o.d[i] as i16 {
                            m = resto[i + 1] > o.d[i] as i16;
                            break;
                        }
                    }
                    m
                };
                if !maior {
                    break;
                }
                for i in (0..P).rev() {
                    resto[i + 1] -= o.d[i] as i16;
                    if resto[i + 1] < 0 {
                        resto[i + 1] += 10;
                        resto[i] -= 1;
                    }
                }
                *q += 1;
            }
            resto.copy_within(1.., 0);
            resto[P] = 0;
        }
        Num::de_digitos(self.neg != o.neg, &dig, self.exp.saturating_sub(o.exp))
    }
}

impl PartialOrd for Num {
    fn partial_cmp(&self, o: &Num) -> Option<Ordering> {
        Some(match (self.neg, o.neg) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => self.cmp_abs(o),
            (true, true) => o.cmp_abs(self),
        })
    }
}

fn n(v: i64) -> Num {
    Num::from(v)
}

impl Num {
    pub const ZERO: Num = Num { neg: false, exp: 0, d: [0; P] };

    pub fn pi() -> Num {
        static V: OnceLock<Num> = OnceLock::new();
        *V.get_or_init(|| Num::ler("3.14159265358979323846264338327950288419716939937510582097494459230781640628620899").unwrap_or_default())
    }
    pub fn e() -> Num {
        static V: OnceLock<Num> = OnceLock::new();
        *V.get_or_init(|| Num::ler("2.71828182845904523536028747135266249775724709369995957496696762772407663").unwrap_or_default())
    }
    fn ln10() -> Num {
        static V: OnceLock<Num> = OnceLock::new();
        *V.get_or_init(|| Num::ler("2.30258509299404568401799145468436420760110148862877297603332790096757260967735248").unwrap_or_default())
    }

    /// Monta a partir de dígitos (o primeiro vale 10^exp), arredondando para P dígitos.
    fn de_digitos(neg: bool, dig: &[u8], mut exp: i32) -> Num {
        let Some(ini) = dig.iter().position(|d| *d != 0) else { return Num::ZERO };
        exp -= ini as i32;
        let dig = &dig[ini..];
        let mut d = [0u8; P];
        for (a, b) in d.iter_mut().zip(dig) {
            *a = *b;
        }
        let mut r = Num { neg, exp, d };
        if dig.get(P).is_some_and(|g| *g >= 5) {
            r.sobe(P - 1);
        }
        if r.exp < -EXP_MAX * 2 { Num::ZERO } else { r }
    }

    /// Soma 1 na posição `i`.
    fn sobe(&mut self, i: usize) {
        for k in (0..=i).rev() {
            if self.d[k] < 9 {
                self.d[k] += 1;
                return;
            }
            self.d[k] = 0;
        }
        self.d = [0; P];
        self.d[0] = 1;
        self.exp += 1;
    }

    /// Lê "123.45", "-1.5e+30".
    pub fn ler(s: &str) -> Option<Num> {
        let s = s.trim();
        let (neg, s) = match s.strip_prefix('-') {
            Some(r) => (true, r),
            None => (false, s),
        };
        let (m, e) = s.split_once(['e', 'E']).unwrap_or((s, "0"));
        let e: i32 = e.parse().ok()?;
        let (i, f) = m.split_once('.').unwrap_or((m, ""));
        if i.is_empty() && f.is_empty() || !i.bytes().chain(f.bytes()).all(|b| b.is_ascii_digit()) {
            return None;
        }
        let dig: Vec<u8> = i.bytes().chain(f.bytes()).map(|b| b - b'0').collect();
        Some(Num::de_digitos(neg, &dig, i.len() as i32 - 1 + e.clamp(-99_999, 99_999)))
    }

    pub fn f64(self) -> f64 {
        let mut s = String::with_capacity(P + 10);
        if self.neg {
            s.push('-');
        }
        s.push((b'0' + self.d[0]) as char);
        s.push('.');
        s.extend(self.d[1..].iter().map(|d| (b'0' + d) as char));
        s.push_str(&format!("e{}", self.exp));
        s.parse().unwrap_or(0.0)
    }

    pub fn zero(self) -> bool {
        self.d[0] == 0
    }
    pub fn negativo(self) -> bool {
        self.neg
    }
    pub fn estourou(self) -> bool {
        self.exp > EXP_MAX
    }
    pub fn abs(mut self) -> Num {
        self.neg = false;
        self
    }
    fn cmp_abs(&self, o: &Num) -> Ordering {
        match (self.zero(), o.zero()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            _ => self.exp.cmp(&o.exp).then_with(|| self.d.cmp(&o.d)),
        }
    }

    /// Arredonda para `k` dígitos significativos.
    pub fn arred(mut self, k: usize) -> Num {
        if k == 0 || k >= P || self.zero() {
            return self;
        }
        let sobe = self.d[k] >= 5;
        self.d[k..].fill(0);
        if sobe {
            self.sobe(k - 1);
        }
        self
    }
    /// Tira o ruído dos últimos dígitos (raiz de 9 = 3 exato).
    fn limpo(self) -> Num {
        self.arred(BOM)
    }

    pub fn trunc(mut self) -> Num {
        self = self.limpo();
        if self.exp < 0 {
            return Num::ZERO;
        }
        let k = self.exp as usize + 1;
        if k < P {
            self.d[k..].fill(0);
        }
        self
    }
    pub fn inteiro(self) -> bool {
        self.limpo() == self.trunc()
    }
    pub fn floor(self) -> Num {
        let t = self.trunc();
        if self.neg && !self.inteiro() { t - n(1) } else { t }
    }
    pub fn ceil(self) -> Num {
        -((-self).floor())
    }
    /// Inteiro pequeno, se couber.
    pub fn i64(self) -> Option<i64> {
        if !self.inteiro() || self.exp > 17 {
            return None;
        }
        let t = self.trunc();
        let mut v = 0i64;
        for i in 0..=t.exp.max(0) as usize {
            v = v * 10 + t.d[i] as i64;
        }
        Some(if t.neg { -v } else { v })
    }
    pub fn impar(self) -> bool {
        self.inteiro() && !(self * n(5)).trunc().digito_unidade_zero()
    }
    fn digito_unidade_zero(self) -> bool {
        self.zero() || self.exp as usize >= P || self.d[self.exp as usize] == 0
    }

    fn div_peq(self, k: u32) -> Num {
        let mut dig = [0u8; P + 12];
        let mut r = 0u64;
        for (i, q) in dig.iter_mut().enumerate() {
            r = r * 10 + self.d.get(i).copied().unwrap_or(0) as u64;
            *q = (r / k as u64) as u8;
            r %= k as u64;
        }
        Num::de_digitos(self.neg, &dig, self.exp)
    }

    /// Resto com o sinal do divisor.
    pub fn modulo(self, b: Num) -> Num {
        let r = self - b * (self / b).floor();
        if r.abs().cmp_abs(&b.abs()) != Ordering::Less { Num::ZERO } else { r }
    }

    pub fn raiz(self) -> Num {
        if self.zero() {
            return self;
        }
        let par = self.exp.div_euclid(2) * 2;
        let m = Num { exp: self.exp - par, ..self };
        let mut y = Num::from(m.f64().sqrt());
        for _ in 0..3 {
            y = (y + m / y).div_peq(2);
        }
        y.exp += par / 2;
        y.limpo()
    }

    pub fn potencia_int(self, e: i64) -> Num {
        let mut k = e.unsigned_abs();
        let (mut base, mut r) = (self, n(1));
        while k > 0 {
            if k & 1 == 1 {
                r = r * base;
            }
            k >>= 1;
            if k > 0 {
                base = base * base;
            }
            if base.exp.abs() > 4 * EXP_MAX || r.exp.abs() > 4 * EXP_MAX {
                break;
            }
        }
        if e < 0 { n(1) / r } else { r }
    }

    /// a^b para a > 0 (ou b inteiro).
    pub fn potencia(self, b: Num) -> Num {
        match b.i64() {
            Some(e) if e.abs() <= 100_000 => self.potencia_int(e),
            _ => (b * self.ln()).exp(),
        }
    }

    pub fn exp(self) -> Num {
        if self.zero() {
            return n(1);
        }
        let k = (self / Num::ln10()).f64().round();
        if k > 30_000.0 {
            return Num { neg: false, exp: 30_000, d: n(1).d };
        }
        if k < -30_000.0 {
            return Num::ZERO;
        }
        let r = (self - Num::ln10() * Num::from(k)).div_peq(256);
        let (mut soma, mut termo) = (n(1), n(1));
        for i in 1..60 {
            termo = (termo * r).div_peq(i);
            if termo.zero() || termo.exp < -(P as i32) - 2 {
                break;
            }
            soma = soma + termo;
        }
        for _ in 0..8 {
            soma = soma * soma;
        }
        soma.exp += k as i32;
        soma.limpo()
    }

    /// Logaritmo natural (só para positivos).
    pub fn ln(self) -> Num {
        if self.zero() || self.neg {
            return Num::ZERO;
        }
        let m = Num { exp: 0, ..self };
        let mut y = Num::from(m.f64().ln());
        for _ in 0..2 {
            // `exp` limpa os últimos dígitos; aqui basta, o erro fica abaixo do visor.
            let ey = y.exp();
            let d = (m - ey) / (m + ey);
            y = y + d + d;
        }
        (y + Num::ln10() * n(self.exp as i64)).limpo()
    }
    pub fn log10(self) -> Num {
        if self.arred(BOM).d[1..].iter().all(|d| *d == 0) && self.d[0] == 1 {
            return n(self.exp as i64);
        }
        (self.ln() / Num::ln10()).limpo()
    }

    /// Seno e cosseno em radianos.
    pub fn sen_cos(self) -> (Num, Num) {
        let meio = Num::pi().div_peq(2);
        let q = (self / meio + Num::ler("0.5").unwrap_or_default()).floor();
        let t = self - meio * q;
        let t2 = t * t;
        let (mut s, mut ts, mut c, mut tc) = (t, t, n(1), n(1));
        for i in 1..40u32 {
            tc = -(tc * t2).div_peq((2 * i - 1) * (2 * i));
            ts = -(ts * t2).div_peq(2 * i * (2 * i + 1));
            c = c + tc;
            s = s + ts;
            if tc.zero() || tc.exp < -(P as i32) - 2 {
                break;
            }
        }
        let zera = |v: Num| if v.exp < -(BOM as i32) + 2 { Num::ZERO } else { v.arred(BOM - 1) };
        let (s, c) = (zera(s), zera(c));
        match q.modulo(n(4)).i64().unwrap_or(0) {
            0 => (s, c),
            1 => (c, -s),
            2 => (-s, -c),
            _ => (-c, s),
        }
    }

    pub fn atan(self) -> Num {
        if self.zero() {
            return self;
        }
        if self.abs() > n(1) {
            let r = Num::pi().div_peq(2) - (n(1) / self.abs()).atan();
            return if self.neg { -r } else { r };
        }
        let mut y = Num::from(self.f64().atan());
        for _ in 0..3 {
            let (s, c) = y.sen_cos();
            y = y + (self * c - s) / (c + self * s);
        }
        y.arred(BOM - 1)
    }
    /// |x| ≤ 1.
    pub fn asin(self) -> Num {
        let c2 = (n(1) - self) * (n(1) + self);
        if c2.zero() {
            let r = Num::pi().div_peq(2);
            return if self.neg { -r } else { r };
        }
        (self / c2.raiz()).atan()
    }
    pub fn acos(self) -> Num {
        (Num::pi().div_peq(2) - self.asin()).arred(BOM - 1)
    }
    pub fn sinh(self) -> Num {
        if self.exp < -3 {
            // Série: evita perder dígitos na subtração.
            let x2 = self * self;
            let (mut s, mut t) = (self, self);
            for i in 1..20u32 {
                t = (t * x2).div_peq(2 * i * (2 * i + 1));
                s = s + t;
            }
            return s.limpo();
        }
        let e = self.exp();
        (e - n(1) / e).div_peq(2).limpo()
    }
    pub fn cosh(self) -> Num {
        let e = self.exp();
        (e + n(1) / e).div_peq(2).limpo()
    }
    pub fn tanh(self) -> Num {
        if self.abs() > n(200) { if self.neg { n(-1) } else { n(1) } } else { (self.sinh() / self.cosh()).limpo() }
    }
    pub fn asinh(self) -> Num {
        let a = self.abs();
        let r = (a + (a * a + n(1)).raiz()).ln();
        if self.neg { -r } else { r }
    }
    pub fn acosh(self) -> Num {
        (self + (self * self - n(1)).raiz()).ln()
    }
    pub fn atanh(self) -> Num {
        ((n(1) + self) / (n(1) - self)).ln().div_peq(2)
    }

    /// x! (inteiros por produto; o resto pela função gama).
    pub fn fatorial(self) -> Result<Num, &'static str> {
        const LIMITE: i64 = 3248;
        if self > n(LIMITE + 1) {
            return Err("Estouro");
        }
        if let Some(k) = self.i64() {
            if k < 0 {
                return Err("Entrada inválida");
            }
            let r = (2..=k).fold(n(1), |a, i| a * n(i));
            return if r.estourou() { Err("Estouro") } else { Ok(r) };
        }
        if self < n(-1000) {
            return Err("Entrada inválida");
        }
        // Γ(z) com z = x + 1: sobe até z ≥ 60 e usa Stirling com 14 termos de Bernoulli.
        const B: [(i64, i64); 14] = [
            (1, 6),
            (-1, 30),
            (1, 42),
            (-1, 30),
            (5, 66),
            (-691, 2730),
            (7, 6),
            (-3617, 510),
            (43867, 798),
            (-174_611, 330),
            (854_513, 138),
            (-236_364_091, 2730),
            (8_553_103, 6),
            (-23_749_461_029, 870),
        ];
        let mut z = self + n(1);
        let mut desce = n(1);
        while z < n(60) {
            desce = desce * z;
            z = z + n(1);
        }
        let meio = n(1).div_peq(2);
        let mut l = (z - meio) * z.ln() - z + (Num::pi() + Num::pi()).ln().div_peq(2);
        let z2 = z * z;
        let mut pz = z;
        for (i, (a, b)) in B.iter().enumerate() {
            let k = 2 * (i as i64 + 1);
            l = l + n(*a) / (n(*b) * n(k * (k - 1)) * pz);
            pz = pz * z2;
        }
        let r = (l.exp() / desce).arred(40);
        if r.estourou() { Err("Estouro") } else { Ok(r) }
    }

    // ---------- texto ----------

    fn significativos(self) -> usize {
        self.d.iter().rposition(|d| *d != 0).map_or(0, |i| i + 1)
    }

    /// Texto cru, com '.' decimal e sem milhar ("1234.5", "1.5e+30").
    pub fn cru(self, prec: usize) -> String {
        if self.zero() {
            return "0".into();
        }
        let r = self.arred(prec);
        let (sig, exp) = (r.significativos(), r.exp);
        let zeros = (-exp - 1).max(0) as usize;
        if exp >= prec as i32 || (exp < 0 && zeros + sig > prec && zeros > 2) {
            return r.cientifico(prec);
        }
        let r = if exp < 0 && zeros + sig > prec { self.arred(prec - zeros) } else { r };
        let (sig, exp) = (r.significativos(), r.exp);
        let mut s = String::new();
        if r.neg {
            s.push('-');
        }
        if exp < 0 {
            s.push_str("0.");
            s.extend(std::iter::repeat_n('0', (-exp - 1) as usize));
            s.extend(r.d[..sig].iter().map(|d| (b'0' + d) as char));
        } else {
            let k = exp as usize + 1;
            s.extend(r.d[..k].iter().map(|d| (b'0' + d) as char));
            if sig > k {
                s.push('.');
                s.extend(r.d[k..sig].iter().map(|d| (b'0' + d) as char));
            }
        }
        s
    }

    fn cientifico(self, prec: usize) -> String {
        let r = self.arred(prec);
        let sig = r.significativos().max(1);
        let mut s = String::new();
        if r.neg {
            s.push('-');
        }
        s.push((b'0' + r.d[0]) as char);
        if sig > 1 {
            s.push('.');
            s.extend(r.d[1..sig].iter().map(|d| (b'0' + d) as char));
        }
        s.push_str(&format!("e{}{}", if r.exp < 0 { '-' } else { '+' }, r.exp.abs()));
        s
    }

    /// Visor em pt-BR: 1.234.567,89 (ou 1,5e+30 quando não cabe).
    pub fn fmt(self, prec: usize) -> String {
        let s = self.cru(prec);
        if s.contains('e') { s.replace('.', ",") } else { crate::engine::group(&s) }
    }
    /// Sempre em notação científica (tecla F-E).
    pub fn fmt_fe(self, prec: usize) -> String {
        self.cientifico(prec).replace('.', ",")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(s: &str) -> Num {
        Num::ler(s).unwrap()
    }

    #[test]
    fn conta_exata() {
        assert!((l("0.1") + l("0.2") - l("0.3")).zero());
        assert!((n(1) / n(3) * n(3) - n(1)).zero());
        assert_eq!((n(1) / n(3)).fmt(16), "0,3333333333333333");
        assert_eq!((n(2) / n(3)).fmt(32), "0,66666666666666666666666666666667");
        assert_eq!((n(1) / n(300)).fmt(16), "0,0033333333333333");
        assert_eq!((n(1) / n(3000)).fmt(16), "3,333333333333333e-4");
        assert_eq!(l("0.0001").fmt(16), "0,0001");
        assert_eq!((l("9999999999999999") + n(1)).fmt(16), "1e+16");
        assert_eq!((l("9999999999999999") * l("9999999999999999")).fmt(32), "99.999.999.999.999.980.000.000.000.000.001");
        assert_eq!((-l("1234567.891")).fmt(16), "-1.234.567,891");
        assert_eq!((l("5") - l("7")).fmt(16), "-2");
        assert_eq!((l("1e300") * l("1e300")).fmt(16), "1e+600");
        assert!((l("9e9999") * n(10)).estourou());
    }

    #[test]
    fn funcoes_com_32_digitos() {
        assert_eq!(n(2).raiz().fmt(32), "1,4142135623730950488016887242097");
        assert_eq!(n(1).exp().fmt(32), "2,7182818284590452353602874713527");
        assert_eq!(n(2).ln().fmt(32), "0,69314718055994530941723212145818");
        assert_eq!(n(1).sen_cos().0.fmt(32), "0,8414709848078965066525023216303");
        assert_eq!((n(1).atan() * n(4)).fmt(32), Num::pi().fmt(32));
        assert_eq!(n(9).raiz(), n(3));
        assert_eq!(n(1000).log10(), n(3));
        assert_eq!(l("-0.5").floor(), n(-1));
        assert_eq!(l("2.5").ceil(), n(3));
        assert_eq!(n(-5).modulo(n(3)), n(1));
        assert!(n(7).impar() && !n(8).impar() && n(-3).impar());
        assert_eq!(l("0.5").fatorial().unwrap().fmt(32), "0,88622692545275801364908374167057");
        assert_eq!(n(200).fatorial().unwrap().fmt(16), "7,886578673647905e+374");
        assert_eq!(n(3249).fatorial(), Err("Estouro"));
    }
}
