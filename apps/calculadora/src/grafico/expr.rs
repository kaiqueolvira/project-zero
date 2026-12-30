//! Leitor das expressões do Gráfico: `y = 2x + 1`, `sen(x)`, `x² + y² = 1`, `y < a·x`.
//! Vírgula ou ponto são decimais; `;` separa argumentos: `log(x; 2)`.

use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Unidade {
    Rad,
    Grau,
    Grado,
}

impl Unidade {
    pub fn de_indice(i: i32) -> Self {
        [Unidade::Rad, Unidade::Grau, Unidade::Grado][i.clamp(0, 2) as usize]
    }
    fn fator(self) -> f64 {
        match self {
            Unidade::Rad => 1.0,
            Unidade::Grau => std::f64::consts::PI / 180.0,
            Unidade::Grado => std::f64::consts::PI / 200.0,
        }
    }
}

/// Valores de x, y, das letras a–z e a unidade de ângulo.
#[derive(Clone, PartialEq, Debug)]
pub struct Ambiente {
    pub letras: [f64; 26],
    pub unidade: Unidade,
}

impl Default for Ambiente {
    fn default() -> Self {
        Ambiente { letras: [1.0; 26], unidade: Unidade::Rad }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum No {
    Num(f64),
    X,
    Y,
    Letra(u8),
    Neg(Box<No>),
    Bin(char, Box<No>, Box<No>),
    Fun(&'static str, Vec<No>),
}

const FUNCOES: &[(&str, &str)] = &[
    // (como se escreve, nome interno); as mais longas ganham.
    ("arcsen", "asin"),
    ("arcsin", "asin"),
    ("arccos", "acos"),
    ("arctan", "atan"),
    ("arctg", "atan"),
    ("arcsec", "asec"),
    ("arccsc", "acsc"),
    ("arccot", "acot"),
    ("asinh", "asinh"),
    ("asenh", "asinh"),
    ("acosh", "acosh"),
    ("atanh", "atanh"),
    ("asech", "asech"),
    ("acsch", "acsch"),
    ("acoth", "acoth"),
    ("asin", "asin"),
    ("asen", "asin"),
    ("acos", "acos"),
    ("atan", "atan"),
    ("atg", "atan"),
    ("asec", "asec"),
    ("acsc", "acsc"),
    ("acot", "acot"),
    ("sinh", "sinh"),
    ("senh", "sinh"),
    ("cosh", "cosh"),
    ("tanh", "tanh"),
    ("tgh", "tanh"),
    ("sech", "sech"),
    ("csch", "csch"),
    ("coth", "coth"),
    ("sin", "sin"),
    ("sen", "sin"),
    ("cos", "cos"),
    ("tan", "tan"),
    ("tg", "tan"),
    ("sec", "sec"),
    ("csc", "csc"),
    ("cot", "cot"),
    ("sqrt", "sqrt"),
    ("raiz", "root"),
    ("root", "root"),
    ("cbrt", "cbrt"),
    ("log", "log"),
    ("ln", "ln"),
    ("exp", "exp"),
    ("abs", "abs"),
    ("floor", "floor"),
    ("piso", "floor"),
    ("ceil", "ceil"),
    ("teto", "ceil"),
    ("mod", "mod"),
    ("min", "min"),
    ("max", "max"),
    ("sinal", "sign"),
    ("sign", "sign"),
];

#[derive(Clone, Debug, PartialEq)]
enum T {
    N(f64),
    Id(u8),
    F(&'static str),
    Inv,
    S(char),
}

fn tokens(s: &str) -> Result<Vec<T>, String> {
    let c: Vec<char> = s.to_lowercase().chars().collect();
    let mut v = vec![];
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch.is_ascii_digit() || ((ch == '.' || ch == ',') && c.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            // "log(x,2)": aqui a vírgula não é decimal.
            if ch == ',' && matches!(v.last(), Some(T::N(_) | T::Id(_) | T::S(')'))) {
                return Err("Use ; para separar argumentos.".into());
            }
            let ini = i;
            let mut ponto = false;
            while i < c.len() && (c[i].is_ascii_digit() || (!ponto && (c[i] == '.' || c[i] == ',') && c.get(i + 1).is_some_and(|d| d.is_ascii_digit()))) {
                ponto |= !c[i].is_ascii_digit();
                i += 1;
            }
            let t: String = c[ini..i].iter().collect::<String>().replace(',', ".");
            v.push(T::N(t.parse().map_err(|_| "Número inválido.".to_string())?));
        } else if ch.is_ascii_alphabetic() {
            let resto: String = c[i..].iter().take(8).collect();
            if let Some((nome, f)) = FUNCOES.iter().find(|(n, _)| resto.starts_with(n)) {
                v.push(T::F(f));
                i += nome.len();
            } else if resto.starts_with("pi") {
                v.push(T::N(std::f64::consts::PI));
                i += 2;
            } else {
                v.push(T::Id(ch as u8));
                i += 1;
            }
        } else {
            match ch {
                'π' => v.push(T::N(std::f64::consts::PI)),
                '√' => v.push(T::F("sqrt")),
                '∛' => v.push(T::F("cbrt")),
                '×' | '·' | '*' | '⋅' => v.push(T::S('*')),
                '÷' | '/' => v.push(T::S('/')),
                '−' | '-' | '–' => v.push(T::S('-')),
                '+' | '^' | '(' | ')' | '|' | '!' | ';' | '%' => v.push(T::S(ch)),
                '²' => v.extend([T::S('^'), T::N(2.0)]),
                '³' => v.extend([T::S('^'), T::N(3.0)]),
                '⁻' if c.get(i + 1) == Some(&'¹') => {
                    // sin⁻¹(x) é a função inversa; x⁻¹ é potência.
                    if matches!(v.last(), Some(T::F(_))) { v.push(T::Inv) } else { v.extend([T::S('^'), T::S('-'), T::N(1.0)]) }
                    i += 1;
                }
                '⌊' => v.extend([T::F("floor"), T::S('(')]),
                '⌈' => v.extend([T::F("ceil"), T::S('(')]),
                '⌋' | '⌉' => v.push(T::S(')')),
                ',' => return Err("Use ; para separar argumentos.".into()),
                _ => return Err(format!("Não entendi \"{ch}\".")),
            }
            i += 1;
        }
    }
    Ok(v)
}

struct Leitor {
    t: Vec<T>,
    i: usize,
    prof: usize,
    /// Dentro de |...|: a próxima barra fecha.
    barras: usize,
}

type R = Result<No, String>;

fn bx(n: No) -> Box<No> {
    Box::new(n)
}

impl Leitor {
    fn ve(&self) -> Option<&T> {
        self.t.get(self.i)
    }
    fn come(&mut self, c: char) -> bool {
        let ok = self.ve() == Some(&T::S(c));
        self.i += ok as usize;
        ok
    }
    fn soma(&mut self) -> R {
        self.prof += 1;
        if self.prof > 60 {
            return Err("Expressão funda demais.".into());
        }
        let mut a = self.termo()?;
        loop {
            if self.come('+') {
                a = No::Bin('+', bx(a), bx(self.termo()?));
            } else if self.come('-') {
                a = No::Bin('-', bx(a), bx(self.termo()?));
            } else {
                self.prof -= 1;
                return Ok(a);
            }
        }
    }
    fn termo(&mut self) -> R {
        let mut a = self.sinal()?;
        loop {
            if self.come('*') {
                a = No::Bin('*', bx(a), bx(self.sinal()?));
            } else if self.come('/') {
                a = No::Bin('/', bx(a), bx(self.sinal()?));
            } else if self.come_mod() {
                a = No::Fun("mod", vec![a, self.sinal()?]);
            } else if self.comeca_fator() {
                // Multiplicação implícita: 2x, x(x+1), a sen(x).
                a = No::Bin('*', bx(a), bx(self.potencia()?));
            } else {
                return Ok(a);
            }
        }
    }
    fn come_mod(&mut self) -> bool {
        // "x mod 3" (infixo); "mod(x; 3)" é função e cai no fator.
        let infixo = self.ve() == Some(&T::F("mod")) && self.t.get(self.i + 1) != Some(&T::S('('));
        if infixo || self.ve() == Some(&T::S('%')) {
            self.i += 1;
            return true;
        }
        false
    }
    fn comeca_fator(&self) -> bool {
        match self.ve() {
            Some(T::N(_) | T::Id(_) | T::F(_) | T::S('(')) => true,
            Some(T::S('|')) => self.barras == 0,
            _ => false,
        }
    }
    fn sinal(&mut self) -> R {
        self.prof += 1;
        if self.prof > 60 {
            return Err("Expressão funda demais.".into());
        }
        let r = if self.come('-') {
            No::Neg(bx(self.sinal()?))
        } else if self.come('+') {
            self.sinal()?
        } else {
            self.potencia()?
        };
        self.prof -= 1;
        Ok(r)
    }
    fn potencia(&mut self) -> R {
        let mut a = self.fator()?;
        while self.come('!') {
            a = No::Fun("fact", vec![a]);
        }
        if self.come('^') {
            // Associa à direita e aceita expoente negativo: 2^-x^2.
            return Ok(No::Bin('^', bx(a), bx(self.sinal()?)));
        }
        Ok(a)
    }
    fn fator(&mut self) -> R {
        let t = self.ve().cloned().ok_or("Falta um valor no fim.")?;
        self.i += 1;
        self.prof += 1;
        if self.prof > 60 {
            return Err("Expressão funda demais.".into());
        }
        let r = self.fator_de(t)?;
        self.prof -= 1;
        Ok(r)
    }
    fn fator_de(&mut self, t: T) -> R {
        match t {
            T::N(v) => Ok(No::Num(v)),
            T::Id(b'x') => Ok(No::X),
            T::Id(b'y') => Ok(No::Y),
            T::Id(b'e') => Ok(No::Num(std::f64::consts::E)),
            T::Id(l) => Ok(No::Letra(l - b'a')),
            T::S('(') => {
                let barras = std::mem::take(&mut self.barras);
                let r = self.soma()?;
                self.barras = barras;
                // Parêntese esquecido no fim é fechado, como na Científica.
                if !self.come(')') && self.ve().is_some() {
                    return Err("Falta fechar um parêntese.".into());
                }
                Ok(r)
            }
            T::S('|') => {
                self.barras += 1;
                let r = self.soma()?;
                self.barras -= 1;
                if !self.come('|') {
                    return Err("Falta fechar o | do módulo.".into());
                }
                Ok(No::Fun("abs", vec![r]))
            }
            T::F(nome) => self.funcao(nome),
            T::S(c) => Err(format!("Não esperava \"{c}\" aqui.")),
            T::Inv => Err("Expressão inválida.".into()),
        }
    }
    fn funcao(&mut self, mut nome: &'static str) -> R {
        if self.ve() == Some(&T::Inv) {
            self.i += 1;
            nome = match nome {
                "sin" => "asin",
                "cos" => "acos",
                "tan" => "atan",
                "sec" => "asec",
                "csc" => "acsc",
                "cot" => "acot",
                "sinh" => "asinh",
                "cosh" => "acosh",
                "tanh" => "atanh",
                "sech" => "asech",
                "csch" => "acsch",
                "coth" => "acoth",
                _ => return Err("Essa função não tem inversa aqui.".into()),
            };
        }
        // sin^2(x) = (sin x)^2
        let mut expo = None;
        if self.ve() == Some(&T::S('^')) {
            if let Some(T::N(v)) = self.t.get(self.i + 1) {
                expo = Some(*v);
                self.i += 2;
            }
        }
        let mut args = vec![];
        if self.come('(') {
            let barras = std::mem::take(&mut self.barras);
            args.push(self.soma()?);
            while self.come(';') {
                args.push(self.soma()?);
            }
            self.barras = barras;
            if !self.come(')') && self.ve().is_some() {
                return Err("Falta fechar um parêntese.".into());
            }
        } else {
            // Sem parênteses: "sen 2x" pega o termo inteiro; "√x" só o fator.
            if self.ve().is_none() {
                return Err("Falta o argumento da função.".into());
            }
            let mut a = self.potencia()?;
            while !matches!(nome, "sqrt" | "cbrt") && matches!(self.ve(), Some(T::N(_) | T::Id(_))) {
                a = No::Bin('*', bx(a), bx(self.potencia()?));
            }
            args.push(a);
        }
        let qtd = match nome {
            "min" | "max" | "mod" => 2..=2,
            "log" | "root" => 1..=2,
            _ => 1..=1,
        };
        if !qtd.contains(&args.len()) {
            return Err(if args.len() > 1 { "Argumentos demais." } else { "Faltam argumentos (separe com ;)." }.into());
        }
        let f = No::Fun(nome, args);
        Ok(match expo {
            Some(v) => No::Bin('^', bx(f), bx(No::Num(v))),
            None => f,
        })
    }
}

fn ler_expr(s: &str) -> R {
    let t = tokens(s)?;
    if t.is_empty() {
        return Err("Falta um lado da equação.".into());
    }
    let mut l = Leitor { t, i: 0, prof: 0, barras: 0 };
    let r = l.soma()?;
    if l.i < l.t.len() {
        return Err(match &l.t[l.i] {
            T::S(')') => "Há um parêntese a mais.".into(),
            _ => "Expressão inválida.".to_string(),
        });
    }
    Ok(r)
}

fn potencia(a: f64, b: f64) -> f64 {
    if a < 0.0 && b.fract() != 0.0 {
        let inv = 1.0 / b;
        if (inv - inv.round()).abs() < 1e-9 && inv.round() as i64 % 2 != 0 {
            return -(-a).powf(b);
        }
    }
    a.powf(b)
}

impl No {
    pub fn valor(&self, x: f64, y: f64, a: &Ambiente) -> f64 {
        match self {
            No::Num(v) => *v,
            No::X => x,
            No::Y => y,
            No::Letra(l) => a.letras[*l as usize],
            No::Neg(n) => -n.valor(x, y, a),
            No::Bin(op, p, q) => {
                let (p, q) = (p.valor(x, y, a), q.valor(x, y, a));
                match op {
                    '+' => p + q,
                    '-' => p - q,
                    '*' => p * q,
                    '/' => p / q,
                    _ => potencia(p, q),
                }
            }
            No::Fun(f, args) => {
                let v = args[0].valor(x, y, a);
                let w = args.get(1).map(|n| n.valor(x, y, a));
                funcao(f, v, w, a.unidade.fator())
            }
        }
    }

    fn visita(&self, f: &mut impl FnMut(&No)) {
        f(self);
        match self {
            No::Neg(n) => n.visita(f),
            No::Bin(_, a, b) => {
                a.visita(f);
                b.visita(f);
            }
            No::Fun(_, args) => args.iter().for_each(|n| n.visita(f)),
            _ => {}
        }
    }

    pub fn usa_y(&self) -> bool {
        let mut r = false;
        self.visita(&mut |n| r |= *n == No::Y);
        r
    }
    pub fn usa_x(&self) -> bool {
        let mut r = false;
        self.visita(&mut |n| r |= *n == No::X);
        r
    }
}

fn funcao(f: &str, v: f64, w: Option<f64>, k: f64) -> f64 {
    // tan/sec... têm de sumir (NaN) exatamente no polo, não virar 1e16.
    let zero = |d: f64| if d.abs() < 1e-15 { f64::NAN } else { d };
    match f {
        "sin" => (v * k).sin(),
        "cos" => (v * k).cos(),
        "tan" => (v * k).sin() / zero((v * k).cos()),
        "sec" => 1.0 / zero((v * k).cos()),
        "csc" => 1.0 / zero((v * k).sin()),
        "cot" => (v * k).cos() / zero((v * k).sin()),
        "asin" => v.asin() / k,
        "acos" => v.acos() / k,
        "atan" => v.atan() / k,
        "asec" => (1.0 / v).acos() / k,
        "acsc" => (1.0 / v).asin() / k,
        "acot" => (std::f64::consts::FRAC_PI_2 - v.atan()) / k,
        "sinh" => v.sinh(),
        "cosh" => v.cosh(),
        "tanh" => v.tanh(),
        "sech" => 1.0 / v.cosh(),
        "csch" => 1.0 / zero(v.sinh()),
        "coth" => 1.0 / zero(v.tanh()),
        "asinh" => v.asinh(),
        "acosh" => v.acosh(),
        "atanh" => v.atanh(),
        "asech" => (1.0 / v).acosh(),
        "acsch" => (1.0 / v).asinh(),
        "acoth" => (1.0 / v).atanh(),
        "sqrt" => v.sqrt(),
        "cbrt" => v.cbrt(),
        "root" => match w {
            Some(n) => potencia(v, 1.0 / n),
            None => v.sqrt(),
        },
        "ln" => v.ln(),
        "log" => match w {
            Some(b) => v.ln() / b.ln(),
            None => v.log10(),
        },
        "exp" => v.exp(),
        "abs" => v.abs(),
        "floor" => v.floor(),
        "ceil" => v.ceil(),
        "sign" => if v == 0.0 { 0.0 } else { v.signum() },
        "min" => v.min(w.unwrap_or(v)),
        "max" => v.max(w.unwrap_or(v)),
        "mod" => {
            let b = w.unwrap_or(1.0);
            v - b * (v / b).floor()
        }
        "fact" => fatorial(v),
        _ => f64::NAN,
    }
}

fn fatorial(v: f64) -> f64 {
    if v < 0.0 && v.fract() == 0.0 {
        return f64::NAN;
    }
    if v > 170.0 {
        return f64::INFINITY;
    }
    if v.fract() == 0.0 {
        return (2..=v as u32).fold(1.0, |a, i| a * i as f64);
    }
    // Γ(v + 1) por Lanczos.
    fn gama(x: f64) -> f64 {
        const G: [f64; 9] = [
            0.999_999_999_999_809_9,
            676.520_368_121_885_1,
            -1_259.139_216_722_402_8,
            771.323_428_777_653_1,
            -176.615_029_162_140_6,
            12.507_343_278_686_905,
            -0.138_571_095_265_720_12,
            9.984_369_578_019_572e-6,
            1.505_632_735_149_311_6e-7,
        ];
        let pi = std::f64::consts::PI;
        if x < 0.5 {
            return pi / ((pi * x).sin() * gama(1.0 - x));
        }
        let x = x - 1.0;
        let t = x + 7.5;
        let a = G.iter().enumerate().skip(1).fold(G[0], |a, (i, g)| a + g / (x + i as f64));
        (2.0 * pi).sqrt() * t.powf(x + 0.5) * (-t).exp() * a
    }
    gama(v + 1.0)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rel {
    Igual,
    Menor,
    MenorIgual,
    Maior,
    MaiorIgual,
}

impl Rel {
    pub fn estrita(self) -> bool {
        matches!(self, Rel::Menor | Rel::Maior)
    }
    /// `lado` = esquerda − direita.
    pub fn vale(self, lado: f64) -> bool {
        match self {
            Rel::Igual => lado == 0.0,
            Rel::Menor => lado < 0.0,
            Rel::MenorIgual => lado <= 0.0,
            Rel::Maior => lado > 0.0,
            Rel::MaiorIgual => lado >= 0.0,
        }
    }
    fn invertida(self) -> Self {
        match self {
            Rel::Menor => Rel::Maior,
            Rel::MenorIgual => Rel::MaiorIgual,
            Rel::Maior => Rel::Menor,
            Rel::MaiorIgual => Rel::MenorIgual,
            Rel::Igual => Rel::Igual,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Forma {
    /// y (relação) f(x)
    Explicita(No),
    /// F(x, y) = esquerda − direita, comparada com zero.
    Implicita(No),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Equacao {
    pub forma: Forma,
    pub rel: Rel,
    /// Letras usadas (0 = a), para os controles deslizantes.
    pub letras: BTreeSet<u8>,
}

impl Equacao {
    pub fn ler(texto: &str) -> Result<Equacao, String> {
        if texto.chars().count() > 500 {
            return Err("Expressão longa demais.".into());
        }
        let t = texto.replace("<=", "≤").replace(">=", "≥").replace("=<", "≤").replace("=>", "≥");
        let rels: Vec<(usize, char)> = t.char_indices().filter(|(_, c)| "=<>≤≥".contains(*c)).collect();
        if rels.len() > 1 {
            return Err("Use só um sinal de =, < ou >.".into());
        }
        let (forma, rel) = match rels.first() {
            None => {
                let e = ler_expr(&t)?;
                if e.usa_y() {
                    return Err("Falta o = (por exemplo, x² + y² = 1).".into());
                }
                (Forma::Explicita(e), Rel::Igual)
            }
            Some((i, c)) => {
                let rel = match c {
                    '<' => Rel::Menor,
                    '≤' => Rel::MenorIgual,
                    '>' => Rel::Maior,
                    '≥' => Rel::MaiorIgual,
                    _ => Rel::Igual,
                };
                let esq_txt = t[..*i].trim().to_lowercase().replace(' ', "");
                let (esq, dir) = (if esq_txt == "f(x)" { No::Y } else { ler_expr(&t[..*i])? }, ler_expr(&t[i + c.len_utf8()..])?);
                if esq == No::Y && !dir.usa_y() {
                    (Forma::Explicita(dir), rel)
                } else if dir == No::Y && !esq.usa_y() {
                    (Forma::Explicita(esq), rel.invertida())
                } else {
                    (Forma::Implicita(No::Bin('-', bx(esq), bx(dir))), rel)
                }
            }
        };
        let mut letras = BTreeSet::new();
        let (Forma::Explicita(n) | Forma::Implicita(n)) = &forma;
        n.visita(&mut |n| {
            if let No::Letra(l) = n {
                letras.insert(*l);
            }
        });
        if matches!(&forma, Forma::Implicita(n) if !n.usa_x() && !n.usa_y()) {
            return Err("Falta x ou y na equação.".into());
        }
        Ok(Equacao { forma, rel, letras })
    }

    /// f de y = f(x), quando é uma função que dá para rastrear e analisar.
    pub fn funcao(&self) -> Option<&No> {
        match &self.forma {
            Forma::Explicita(n) => Some(n),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str, x: f64) -> f64 {
        let e = Equacao::ler(s).unwrap_or_else(|e| panic!("{s}: {e}"));
        e.funcao().unwrap().valor(x, 0.0, &Ambiente::default())
    }
    fn perto(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9, "{a} != {b}");
    }

    #[test]
    fn precedencia_e_implicita() {
        perto(v("2x + 1", 3.0), 7.0);
        perto(v("-x^2", 3.0), -9.0);
        perto(v("2^3^2", 0.0), 512.0);
        perto(v("2^-x", 1.0), 0.5);
        perto(v("x(x+1)", 2.0), 6.0);
        perto(v("1/2x", 4.0), 2.0);
        perto(v("1,5x", 2.0), 3.0);
        perto(v("|x-3|+1", 1.0), 3.0);
        perto(v("2|x|", -4.0), 8.0);
        perto(v("x²+x³", 2.0), 12.0);
        perto(v("5!", 0.0), 120.0);
        perto(v("xe", 1.0), std::f64::consts::E);
    }

    #[test]
    fn funcoes() {
        let pi = std::f64::consts::PI;
        perto(v("sen(x)", pi / 2.0), 1.0);
        perto(v("sin x", pi / 2.0), 1.0);
        perto(v("sin 2x", pi / 4.0), 1.0);
        perto(v("sin^2(x) + cos^2(x)", 0.7), 1.0);
        perto(v("sin⁻¹(x)", 1.0), pi / 2.0);
        perto(v("log(x)", 1000.0), 3.0);
        perto(v("log(x; 2)", 8.0), 3.0);
        perto(v("√x", 9.0), 3.0);
        perto(v("√(x+7)", 9.0), 4.0);
        perto(v("root(x;3)", -8.0), -2.0);
        perto(v("x^(1/3)", -8.0), -2.0);
        perto(v("⌊x⌋", 2.7), 2.0);
        perto(v("max(x; 2)", 1.0), 2.0);
        perto(v("x mod 3", 7.0), 1.0);
        perto(v("xsin(x)", pi / 2.0), pi / 2.0);
        assert!(v("ln(x)", -1.0).is_nan());
        let g = Ambiente { unidade: Unidade::Grau, ..Default::default() };
        perto(Equacao::ler("sin(x)").unwrap().funcao().unwrap().valor(30.0, 0.0, &g), 0.5);
        perto(Equacao::ler("atan(x)").unwrap().funcao().unwrap().valor(1.0, 0.0, &g), 45.0);
    }

    #[test]
    fn formas_e_relacoes() {
        let e = Equacao::ler("y < 2x").unwrap();
        assert!(e.funcao().is_some() && e.rel == Rel::Menor);
        assert_eq!(Equacao::ler("2x >= y").unwrap().rel, Rel::MenorIgual);
        assert!(Equacao::ler("x² + y² = 1").unwrap().funcao().is_none());
        assert!(Equacao::ler("f(x) = x^2").unwrap().funcao().is_some());
        assert!(Equacao::ler("x = 3").unwrap().funcao().is_none());
        let e = Equacao::ler("y = a x^2 + b x + c").unwrap();
        assert_eq!(e.letras.iter().copied().collect::<Vec<_>>(), [0, 1, 2]);
    }

    #[test]
    fn erros_em_portugues() {
        for s in ["", "2 +", "(x", "x)", "x = y = 1", "x + y", "log(x,2)", "log(x, 2)", "3 = 4", "x $ 2", "|x", "sin()", "min(x)"] {
            let r = Equacao::ler(s);
            if s == "(x" {
                continue; // o parêntese do fim é fechado sozinho
            }
            assert!(r.is_err(), "{s} devia dar erro");
        }
        // Não estoura a pilha com entrada maldosa.
        assert!(Equacao::ler(&"(".repeat(400)).is_err());
        assert!(Equacao::ler(&"-".repeat(400)).is_err());
        assert!(Equacao::ler(&"2^".repeat(200)).is_err());
    }
}
