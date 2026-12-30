//! Equações: TeX ou UnicodeMath -> árvore -> MathML (tela), OMML (.docx), SVG (PDF), TeX e forma linear.
use crate::comum::{at, desc, esc, filho, filhos, fonte, No};

#[derive(Debug, Clone, PartialEq)]
pub enum Eq { Seq(Vec<Eq>), Sim(String), Frac(Box<Eq>, Box<Eq>), Raiz(Option<Box<Eq>>, Box<Eq>), Idx(Box<Eq>, Option<Box<Eq>>, Option<Box<Eq>>), Txt(String),
    /// abre, conteúdo, fecha (`""` = nada)
    Del(String, Box<Eq>, String), Mat(Vec<Vec<Eq>>),
    /// acento sobre (ou sob) o conteúdo: comando do TeX
    Ace(&'static str, Box<Eq>) }
const NOMES: &[(&str, &str)] = &[("alpha","α"),("beta","β"),("gamma","γ"),("delta","δ"),("epsilon","ε"),("zeta","ζ"),("eta","η"),("theta","θ"),("iota","ι"),("kappa","κ"),("lambda","λ"),("mu","μ"),("nu","ν"),("xi","ξ"),("pi","π"),("rho","ρ"),("sigma","σ"),("tau","τ"),("upsilon","υ"),("phi","φ"),("chi","χ"),("psi","ψ"),("omega","ω"),("vartheta","ϑ"),("varphi","ϕ"),("varepsilon","ϵ"),
("Gamma","Γ"),("Delta","Δ"),("Theta","Θ"),("Lambda","Λ"),("Xi","Ξ"),("Pi","Π"),("Sigma","Σ"),("Upsilon","Υ"),("Phi","Φ"),("Psi","Ψ"),("Omega","Ω"),
("sum","∑"),("prod","∏"),("coprod","∐"),("int","∫"),("iint","∬"),("iiint","∭"),("oint","∮"),("bigcup","⋃"),("bigcap","⋂"),("bigvee","⋁"),("bigwedge","⋀"),
("infty","∞"),("partial","∂"),("nabla","∇"),("pm","±"),("mp","∓"),("times","×"),("div","÷"),("cdot","·"),("ast","∗"),("star","⋆"),("circ","∘"),("bullet","∙"),("oplus","⊕"),("ominus","⊖"),("otimes","⊗"),("odot","⊙"),
("leq","≤"),("le","≤"),("geq","≥"),("ge","≥"),("neq","≠"),("ne","≠"),("approx","≈"),("equiv","≡"),("cong","≅"),("sim","∼"),("simeq","≃"),("propto","∝"),("ll","≪"),("gg","≫"),
("leftarrow","←"),("to","→"),("rightarrow","→"),("uparrow","↑"),("downarrow","↓"),("leftrightarrow","↔"),("Leftarrow","⇐"),("Rightarrow","⇒"),("Leftrightarrow","⇔"),("mapsto","↦"),
("in","∈"),("notin","∉"),("ni","∋"),("subset","⊂"),("supset","⊃"),("subseteq","⊆"),("supseteq","⊇"),("cup","∪"),("cap","∩"),("setminus","∖"),("emptyset","∅"),("forall","∀"),("exists","∃"),("neg","¬"),("wedge","∧"),("vee","∨"),("therefore","∴"),("because","∵"),
("perp","⊥"),("parallel","∥"),("angle","∠"),("aleph","ℵ"),("hbar","ℏ"),("ell","ℓ"),("Re","ℜ"),("Im","ℑ"),("wp","℘"),("degree","°"),("prime","′"),("ldots","…"),("cdots","⋯"),("vdots","⋮"),("ddots","⋱"),("quad","\u{2003}")];
const FUNCS: &[&str] = &["arcsin", "arccos", "arctan", "sinh", "cosh", "tanh", "coth", "sin", "cos", "tan", "sec", "csc", "cot", "log", "ln", "exp", "lim", "max", "min", "sup", "inf", "det", "dim", "ker", "gcd", "sen", "tg"];
/// (comando, sinal sobreposto no OMML, sinal desenhado, fica embaixo, estica)
const ACENTOS: &[(&str, char, &str, bool, bool)] = &[("hat", '\u{302}', "^", false, false), ("widehat", '\u{302}', "^", false, true), ("check", '\u{30C}', "ˇ", false, false), ("tilde", '\u{303}', "~", false, false), ("acute", '\u{301}', "´", false, false), ("grave", '\u{300}', "`", false, false), ("breve", '\u{306}', "˘", false, false), ("dot", '\u{307}', "˙", false, false), ("ddot", '\u{308}', "¨", false, false), ("dddot", '\u{20DB}', "⃛", false, false), ("bar", '\u{305}', "¯", false, true), ("overline", '¯', "¯", false, true), ("underline", '_', "_", true, true), ("vec", '\u{20D7}', "→", false, true), ("overbrace", '⏞', "⏞", false, true), ("underbrace", '⏟', "⏟", true, true), ("boxed", '▭', "", false, true)];
const DELS: &[(&str, &str)] = &[("langle", "⟨"), ("rangle", "⟩"), ("lfloor", "⌊"), ("rfloor", "⌋"), ("lceil", "⌈"), ("rceil", "⌉"), ("lvert", "|"), ("rvert", "|"), ("lVert", "‖"), ("rVert", "‖"), ("{", "{"), ("}", "}"), ("|", "‖")];
const GRANDES: &str = "∑∏∐∫∬∭∮⋃⋂⋁⋀";
const AMBIENTES: &[(&str, &str, &str)] = &[("matrix", "", ""), ("pmatrix", "(", ")"), ("bmatrix", "[", "]"), ("Bmatrix", "{", "}"), ("vmatrix", "|", "|"), ("Vmatrix", "‖", "‖"), ("cases", "{", ""), ("aligned", "", "")];
fn seqm(mut v: Vec<Eq>) -> Eq { if v.len() == 1 { v.remove(0) } else { Eq::Seq(v) } }
fn bx(e: Eq) -> Box<Eq> { Box::new(e) }
/// Letra em outro alfabeto matemático (negrito, caligráfico, duplo, fraktur).
fn alfabeto(c: char, k: &str) -> char {
    match (k, c) { ("mathbb", 'C') => 'ℂ', ("mathbb", 'H') => 'ℍ', ("mathbb", 'N') => 'ℕ', ("mathbb", 'P') => 'ℙ', ("mathbb", 'Q') => 'ℚ', ("mathbb", 'R') => 'ℝ', ("mathbb", 'Z') => 'ℤ', ("mathcal", 'B') => 'ℬ', ("mathcal", 'E') => 'ℰ', ("mathcal", 'F') => 'ℱ', ("mathcal", 'H') => 'ℋ', ("mathcal", 'I') => 'ℐ', ("mathcal", 'L') => 'ℒ', ("mathcal", 'M') => 'ℳ', ("mathcal", 'R') => 'ℛ', ("mathcal", 'e') => 'ℯ', ("mathcal", 'g') => 'ℊ', ("mathcal", 'o') => 'ℴ', ("mathfrak", 'C') => 'ℭ', ("mathfrak", 'H') => 'ℌ', ("mathfrak", 'I') => 'ℑ', ("mathfrak", 'R') => 'ℜ', ("mathfrak", 'Z') => 'ℨ',
        _ => { let (ma, mi, di) = match k { "mathbf" => (0x1D400, 0x1D41A, 0x1D7CE), "mathbb" => (0x1D538, 0x1D552, 0x1D7D8), "mathcal" => (0x1D49C, 0x1D4B6, 0), "mathfrak" => (0x1D504, 0x1D51E, 0), _ => return c }; let q = match c { 'A'..='Z' => ma + c as u32 - 'A' as u32, 'a'..='z' => mi + c as u32 - 'a' as u32, '0'..='9' if di > 0 => di + c as u32 - '0' as u32, _ => return c }; char::from_u32(q).unwrap_or(c) } }
}

// ---------- TeX ----------
struct P { c: Vec<char>, i: usize, prof: usize }
pub fn ler(s: &str) -> Eq { P { c: s.chars().take(4000).collect(), i: 0, prof: 0 }.seq(0) }
impl P {
    fn vem(&self, s: &str) -> bool { let mut k = self.i; for c in s.chars() { if self.c.get(k) != Some(&c) { return false } k += 1 } !s.ends_with(|c: char| c.is_ascii_alphabetic()) || !self.c.get(k).is_some_and(|c| c.is_ascii_alphabetic()) }
    /// modo: 0 solto, 1 entre chaves, 2 célula de matriz, 3 depois de \left
    fn seq(&mut self, modo: u8) -> Eq {
        let mut v = vec![]; self.prof += 1;
        while let Some(&c) = self.c.get(self.i) {
            if modo == 2 && (c == '&' || self.vem("\\\\") || self.vem("\\end")) || modo == 3 && self.vem("\\right") { break }
            if c == '}' { self.i += 1; if modo == 1 { break } continue } if c.is_whitespace() || c == '&' { self.i += 1; continue }
            if c == '^' || c == '_' {
                self.i += 1; let a = self.atomo(); let b = v.pop().unwrap_or(Eq::Seq(vec![])); let up = c == '^';
                v.push(match b { Eq::Idx(b, None, s) if !up => Eq::Idx(b, Some(bx(a)), s), Eq::Idx(b, s, None) if up => Eq::Idx(b, s, Some(bx(a))), b if up => Eq::Idx(bx(b), None, Some(bx(a))), b => Eq::Idx(bx(b), Some(bx(a)), None) }); continue
            }
            if c == '\'' { self.i += 1; let b = v.pop().unwrap_or(Eq::Seq(vec![])); v.push(Eq::Idx(bx(b), None, Some(bx(Eq::Sim("′".into()))))); continue }
            let a = self.atomo(); v.push(a);
        }
        self.prof -= 1; seqm(v)
    }
    fn nome(&mut self) -> String { let i = self.i; while self.c.get(self.i).is_some_and(|c| c.is_ascii_alphabetic()) { self.i += 1 } if i == self.i { self.i = (self.i + 1).min(self.c.len()) } self.c[i..self.i].iter().collect() }
    fn chaves(&mut self) -> String { while self.c.get(self.i) == Some(&' ') { self.i += 1 } let mut s = String::new(); if self.c.get(self.i) == Some(&'{') { self.i += 1; let mut n = 1; while let Some(&c) = self.c.get(self.i) { self.i += 1; if c == '{' { n += 1 } if c == '}' { n -= 1; if n == 0 { break } } s.push(c) } } s }
    fn delim(&mut self) -> String { while self.c.get(self.i) == Some(&' ') { self.i += 1 } let Some(&c) = self.c.get(self.i) else { return String::new() }; self.i += 1; if c == '.' { return String::new() } if c != '\\' { return c.into() } let n = self.nome(); DELS.iter().find(|d| d.0 == n).map(|d| d.1.to_owned()).unwrap_or(n) }
    fn atomo(&mut self) -> Eq {
        while self.c.get(self.i) == Some(&' ') { self.i += 1 }
        let Some(&c) = self.c.get(self.i) else { return Eq::Seq(vec![]) }; self.i += 1;
        if self.prof > 40 { return Eq::Sim(c.into()) }
        match c {
            '{' => self.seq(1),
            '\\' => {
                let n = self.nome();
                match n.as_str() {
                    "frac" | "dfrac" | "tfrac" => { let a = self.atomo(); let b = self.atomo(); Eq::Frac(bx(a), bx(b)) }
                    "binom" => { let a = self.atomo(); let b = self.atomo(); Eq::Del("(".into(), bx(Eq::Mat(vec![vec![a], vec![b]])), ")".into()) }
                    "sqrt" => { let mut g = None; if self.c.get(self.i) == Some(&'[') { let f = self.c[self.i..].iter().position(|c| *c == ']').unwrap_or(0); let s: String = self.c[self.i + 1..self.i + f.max(1)].iter().collect(); self.i += f + 1; g = Some(bx(P { c: s.chars().collect(), i: 0, prof: self.prof }.seq(0))) } let a = self.atomo(); Eq::Raiz(g, bx(a)) }
                    "text" | "mathrm" | "operatorname" => Eq::Txt(self.chaves()), "mathbf" | "mathbb" | "mathcal" | "mathfrak" | "boldsymbol" => { let s = self.chaves(); let k = if n == "boldsymbol" { "mathbf" } else { &n }; seqm(s.chars().filter(|c| *c != ' ').map(|c| Eq::Sim(alfabeto(c, k).into())).collect()) }
                    "left" => { let a = self.delim(); let e = self.seq(3); let f = if self.vem("\\right") { self.i += 6; self.delim() } else { String::new() }; Eq::Del(a, bx(e), f) } "right" => { self.delim(); Eq::Seq(vec![]) }
                    "begin" => { let env = self.chaves(); let mut m = vec![vec![]]; loop { let ini = self.i; let e = self.seq(2); if let Some(l) = m.last_mut() { l.push(e) } if self.c.get(self.i) == Some(&'&') { self.i += 1 } else if self.vem("\\\\") { self.i += 2; m.push(vec![]) } else { if self.vem("\\end") { self.i += 4; self.chaves(); } break } if self.i == ini || m.len() > 60 { break } }
                        if m.len() > 1 && m.last().is_some_and(|l| l.len() == 1 && l[0] == Eq::Seq(vec![])) { m.pop(); } let q = m.iter().map(Vec::len).max().unwrap_or(1); m.iter_mut().for_each(|l| l.resize(q, Eq::Seq(vec![]))); let (a, f) = AMBIENTES.iter().find(|x| x.0 == env).map(|x| (x.1, x.2)).unwrap_or(("", "")); if a.is_empty() && f.is_empty() { Eq::Mat(m) } else { Eq::Del(a.into(), bx(Eq::Mat(m)), f.into()) } }
                    "end" => { self.chaves(); Eq::Seq(vec![]) } "," | ":" | ";" => Eq::Sim("\u{2009}".into()), "!" => Eq::Seq(vec![]), " " => Eq::Sim("\u{2003}".into()), "displaystyle" | "limits" | "nolimits" => Eq::Seq(vec![]),
                    x => { if let Some(a) = ACENTOS.iter().find(|a| a.0 == x) { let e = self.atomo(); return Eq::Ace(a.0, bx(e)) } if FUNCS.contains(&x) { return Eq::Txt(x.into()) } if let Some(d) = DELS.iter().find(|d| d.0 == x) { return Eq::Sim(d.1.into()) }
                        match NOMES.iter().find(|k| k.0 == x) { Some((_, s)) => Eq::Sim((*s).into()), None if x.chars().all(|c| c.is_ascii_alphabetic()) => Eq::Txt(x.into()), None => Eq::Sim(x.into()) } }
                }
            }
            c if c.is_ascii_digit() => { let mut s = String::from(c); while let Some(c) = self.c.get(self.i).filter(|c| c.is_ascii_digit() || (**c == '.' || **c == ',') && self.c.get(self.i + 1).is_some_and(|d| d.is_ascii_digit())) { s.push(*c); self.i += 1 } Eq::Sim(s) }
            '-' => Eq::Sim("−".into()), c => Eq::Sim(c.into()),
        }
    }
}

// ---------- UnicodeMath (forma linear do Word) ----------
struct L { c: Vec<char>, i: usize, prof: usize }
/// `a/b`, `√(3&x)`, `x_i^2`, `∑_(i=1)^n▒x`, `(■(a&b@c&d))`, `\alpha`, `"texto"`.
pub fn ler_linear(s: &str) -> Eq {
    // Primeiro os comandos viram sinais.
    let v: Vec<char> = s.chars().take(4000).collect(); let mut o = vec![]; let mut i = 0; let ex = [("sqrt", "√"), ("cbrt", "∛"), ("matrix", "■"), ("pmatrix", "⒨"), ("eqarray", "█"), ("cases", "Ⓒ"), ("over", "/"), ("of", "▒"), ("hat", "\u{302}"), ("bar", "\u{305}"), ("vec", "\u{20D7}"), ("dot", "\u{307}"), ("ddot", "\u{308}"), ("tilde", "\u{303}"), ("overbar", "¯"), ("overbrace", "⏞"), ("underbrace", "⏟"), ("open", "├"), ("close", "┤")];
    while i < v.len() { if v[i] == '\\' { let mut j = i + 1; while j < v.len() && v[j].is_ascii_alphabetic() { j += 1 } let n: String = v[i + 1..j].iter().collect(); let r = ex.iter().find(|x| x.0 == n).map(|x| x.1).or_else(|| NOMES.iter().find(|x| x.0 == n).map(|x| x.1)); if let Some(r) = r { o.extend(r.chars()); i = j; if v.get(i) == Some(&' ') { i += 1 } continue } } o.push(v[i]); i += 1 }
    L { c: o, i: 0, prof: 0 }.expr(&[])
}
impl L {
    fn expr(&mut self, para: &[char]) -> Eq { let mut v: Vec<Eq> = vec![]; self.prof += 1; while let Some(&c) = self.c.get(self.i) { if para.contains(&c) || self.prof > 40 { break } if c == ' ' { self.i += 1; continue } if c == '/' { self.i += 1; let a = v.pop().unwrap_or(Eq::Seq(vec![])); let b = self.escrito(para); v.push(Eq::Frac(bx(solta(a)), bx(solta(b)))); continue } if c == '▒' { self.i += 1; continue } let i = self.i; let e = self.escrito(para); if self.i == i { self.i += 1 } v.push(e) } self.prof -= 1; seqm(v) }
    /// Operando com índices e acentos.
    fn escrito(&mut self, para: &[char]) -> Eq { let mut b = self.op(para); loop { match self.c.get(self.i) { Some(&k) if k == '^' || k == '_' => { self.i += 1; let a = bx(solta(self.op(para))); let up = k == '^'; b = match b { Eq::Idx(b, None, s) if !up && s.is_some() => Eq::Idx(b, Some(a), s), Eq::Idx(b, s, None) if up => Eq::Idx(b, s, Some(a)), b if up => Eq::Idx(bx(b), None, Some(a)), b => Eq::Idx(bx(b), Some(a), None) } } Some(&k) => { if let Some(a) = ACENTOS.iter().find(|a| a.1 == k && k as u32 >= 0x300 && !"¯_⏞⏟▭".contains(k)) { self.i += 1; b = Eq::Ace(a.0, bx(solta(b))) } else { return b } } None => return b } } }
    fn grupo(&mut self) -> Eq { if self.c.get(self.i) == Some(&'(') { self.i += 1; let e = self.expr(&[')']); if self.i < self.c.len() { self.i += 1 } e } else { self.op(&[]) } }
    fn matriz(&mut self) -> Vec<Vec<Eq>> { let mut m = vec![vec![]]; if self.c.get(self.i) != Some(&'(') { return vec![vec![self.op(&[])]] } self.i += 1; loop { let e = self.expr(&['&', '@', ')']); if let Some(l) = m.last_mut() { l.push(e) } let k = self.c.get(self.i).copied(); self.i += 1; match k { Some('&') => {} Some('@') if m.len() < 60 => m.push(vec![]), _ => break } } let q = m.iter().map(Vec::len).max().unwrap_or(1); m.iter_mut().for_each(|l| l.resize(q, Eq::Seq(vec![]))); m }
    fn op(&mut self, para: &[char]) -> Eq {
        while self.c.get(self.i) == Some(&' ') { self.i += 1 } let Some(&c) = self.c.get(self.i) else { return Eq::Seq(vec![]) }; if para.contains(&c) || self.prof > 40 { return Eq::Seq(vec![]) } self.i += 1;
        match c {
            '√' => { if self.c.get(self.i) == Some(&'(') { self.i += 1; let a = self.expr(&['&', ')']); if self.c.get(self.i) == Some(&'&') { self.i += 1; let b = self.expr(&[')']); self.i += 1; return Eq::Raiz(Some(bx(a)), bx(b)) } self.i += 1; return Eq::Raiz(None, bx(a)) } let a = self.op(para); Eq::Raiz(None, bx(a)) }
            '∛' | '∜' => { let a = self.grupo(); Eq::Raiz(Some(bx(Eq::Sim(if c == '∛' { "3" } else { "4" }.into()))), bx(a)) } '■' | '█' => Eq::Mat(self.matriz()), '⒨' => Eq::Del("(".into(), bx(Eq::Mat(self.matriz())), ")".into()), 'Ⓒ' => Eq::Del("{".into(), bx(Eq::Mat(self.matriz())), "".into()),
            '¯' | '⏞' | '⏟' | '▭' => { let e = self.grupo(); Eq::Ace(ACENTOS.iter().find(|a| a.1 == c).map(|a| a.0).unwrap_or("overline"), bx(e)) }
            '"' => { let mut s = String::new(); while let Some(&k) = self.c.get(self.i) { self.i += 1; if k == '"' { break } s.push(k) } Eq::Txt(s) }
            '(' | '[' | '{' | '⟨' | '⌊' | '⌈' | '├' => { let f = match c { '(' => ')', '[' => ']', '{' => '}', '⟨' => '⟩', '⌊' => '⌋', '⌈' => '⌉', _ => '┤' }; let e = self.expr(&[f, '┤']); let q = self.c.get(self.i).copied(); if q.is_some() { self.i += 1 } let z = |c: char| if "├┤".contains(c) { String::new() } else { c.to_string() }; Eq::Del(z(c), bx(e), q.map(z).unwrap_or_default()) }
            '|' if !para.contains(&'|') => { let i0 = self.i; let e = self.expr(&['|', ')']); if self.c.get(self.i) == Some(&'|') { self.i += 1; Eq::Del("|".into(), bx(e), "|".into()) } else { self.i = i0; Eq::Sim("|".into()) } }
            '\'' => Eq::Sim("′".into()), '-' => Eq::Sim("−".into()), '*' => Eq::Sim("∗".into()),
            c if c.is_ascii_digit() => { let mut s = String::from(c); while let Some(c) = self.c.get(self.i).filter(|c| c.is_ascii_digit() || (**c == '.' || **c == ',') && self.c.get(self.i + 1).is_some_and(|d| d.is_ascii_digit())) { s.push(*c); self.i += 1 } Eq::Sim(s) }
            c if c.is_ascii_alphabetic() => { let resto: String = self.c[self.i - 1..].iter().take(8).collect(); if let Some(f) = FUNCS.iter().find(|f| resto.starts_with(**f) && !resto[f.len()..].starts_with(|c: char| c.is_ascii_alphabetic())) { self.i += f.len() - 1; return Eq::Txt((*f).into()) } Eq::Sim(c.into()) } c => Eq::Sim(c.into()),
        }
    }
}
/// Parênteses que só agrupam somem dentro de fração, raiz e índice.
fn solta(e: Eq) -> Eq { match e { Eq::Del(a, e, f) if a == "(" && f == ")" => *e, e => e } }
pub fn para_tex(e: &Eq) -> String {
    let g = |e: &Eq| format!("{{{}}}", para_tex(e)); let del = |s: &str| if s.is_empty() { ".".to_owned() } else { DELS.iter().find(|d| d.1 == s).map(|d| format!("\\{}{}", d.0, if d.0.len() > 1 { " " } else { "" })).unwrap_or(s.into()) };
    match e { Eq::Seq(v) => v.iter().map(para_tex).collect(), Eq::Txt(s) => if FUNCS.contains(&s.trim()) { format!("\\{} ", s.trim()) } else { format!("\\text{{{s}}}") }, Eq::Sim(s) => match s.as_str() { "−" => "-".into(), "{" | "}" => format!("\\{s}"), "\u{2009}" => "\\,".into(), "′" => "\\prime ".into(), s => NOMES.iter().find(|z| z.1 == s).map(|z| format!("\\{} ", z.0)).unwrap_or(s.into()) },
        Eq::Frac(a, b) => format!("\\frac{}{}", g(a), g(b)), Eq::Raiz(None, a) => format!("\\sqrt{}", g(a)), Eq::Raiz(Some(n), a) => format!("\\sqrt[{}]{}", para_tex(n), g(a)), Eq::Idx(b, s, p) => { let b0 = para_tex(b); let b = if matches!(&**b, Eq::Sim(_) | Eq::Txt(_) | Eq::Del(..) | Eq::Ace(..)) { b0.trim_end().to_owned() } else { format!("{{{b0}}}") }; format!("{b}{}{}", s.as_ref().map(|s| format!("_{}", g(s))).unwrap_or_default(), p.as_ref().map(|p| format!("^{}", g(p))).unwrap_or_default()) }
        Eq::Ace(k, a) => format!("\\{k}{}", g(a)), Eq::Del(a, e, f) => { if let Eq::Mat(m) = &**e { if let Some(x) = AMBIENTES.iter().find(|x| x.1 == a && x.2 == f) { return tex_mat(x.0, m) } } format!("\\left{}{}\\right{}", del(a), para_tex(e), del(f)) } Eq::Mat(m) => tex_mat("matrix", m) }
}
fn tex_mat(env: &str, m: &[Vec<Eq>]) -> String { format!("\\begin{{{env}}}{}\\end{{{env}}}", m.iter().map(|l| l.iter().map(para_tex).collect::<Vec<_>>().join("&")).collect::<Vec<_>>().join("\\\\")) }
pub fn para_linear(e: &Eq) -> String {
    fn g(e: &Eq) -> String { match e { Eq::Sim(_) => para_linear(e), Eq::Seq(v) if v.is_empty() => "()".into(), _ => format!("({})", para_linear(e)) } } fn mat(m: &[Vec<Eq>]) -> String { format!("■({})", m.iter().map(|l| l.iter().map(para_linear).collect::<Vec<_>>().join("&")).collect::<Vec<_>>().join("@")) }
    match e { Eq::Seq(v) => v.iter().map(para_linear).collect(), Eq::Sim(s) => if s == "−" { "-".into() } else { s.clone() }, Eq::Txt(s) => if FUNCS.contains(&s.trim()) { format!("{} ", s.trim()) } else { format!("\"{s}\"") }, Eq::Frac(a, b) => format!("{}/{} ", g(a), g(b)), Eq::Raiz(None, a) => format!("√{}", g(a)), Eq::Raiz(Some(n), a) => format!("√({}&{})", para_linear(n), para_linear(a)),
        Eq::Idx(b, s, p) => { let gr = matches!(&**b, Eq::Sim(x) if GRANDES.contains(x.as_str())); format!("{}{}{}{}", if matches!(&**b, Eq::Sim(_) | Eq::Del(..)) { para_linear(b) } else if matches!(&**b, Eq::Txt(_)) { para_linear(b).trim_end().into() } else { g(b) }, s.as_ref().map(|s| format!("_{}", g(s))).unwrap_or_default(), p.as_ref().map(|p| format!("^{}", g(p))).unwrap_or_default(), if gr { "▒" } else { " " }) }
        Eq::Ace(k, a) => { let c = ACENTOS.iter().find(|x| x.0 == *k).map(|x| x.1).unwrap_or('¯'); if "¯_⏞⏟▭".contains(c) { format!("{}{}", if c == '_' { '▁' } else { c }, g(a)) } else { format!("{}{c}", g(a)) } } Eq::Del(a, e, f) => format!("{}{}{}", if a.is_empty() { "├" } else { a }, para_linear(e), if f.is_empty() { "┤" } else { f }), Eq::Mat(m) => mat(m) }
}

// ---------- MathML ----------
fn letra(s: &str) -> bool { s.chars().all(char::is_alphabetic) }
fn grande(e: &Eq) -> bool { matches!(e, Eq::Sim(x) if GRANDES.contains(x.as_str())) }
fn sob(e: &Eq, ex: bool) -> bool { ex && matches!(e, Eq::Sim(x) if GRANDES.contains(x.as_str()) && !"∫∬∭∮".contains(x.as_str())) || matches!(e, Eq::Txt(x) if ["lim", "max", "min", "sup", "inf"].contains(&x.trim())) || matches!(e, Eq::Ace("overbrace" | "underbrace", _)) }
pub fn mathml(tex: &str, ex: bool) -> String {
    fn f(e: &Eq, ex: bool) -> String { let q = |e: &Eq| f(e, ex); match e {
        Eq::Seq(v) => format!("<mrow>{}</mrow>", v.iter().map(q).collect::<String>()), Eq::Txt(s) => if FUNCS.contains(&s.trim()) { format!("<mi mathvariant=\"normal\">{}</mi><mspace width=\".17em\"/>", s.trim()) } else { format!("<mtext>{}</mtext>", esc(s)) },
        Eq::Sim(s) => { let t = if letra(s) { "mi" } else if s.starts_with(|c: char| c.is_ascii_digit()) { "mn" } else { "mo" }; format!("<{t}{}>{}</{t}>", if "()[]{}|".contains(s.as_str()) { " stretchy=\"false\"" } else { "" }, esc(s)) }
        Eq::Frac(a, b) => format!("<mfrac>{}{}</mfrac>", q(a), q(b)), Eq::Raiz(None, a) => format!("<msqrt>{}</msqrt>", q(a)), Eq::Raiz(Some(g), a) => format!("<mroot>{}{}</mroot>", q(a), q(g)),
        Eq::Idx(b, s, p) => { let g = sob(b, ex); let b = if let Eq::Txt(s) = &**b { format!("<mi mathvariant=\"normal\">{}</mi>", esc(s.trim())) } else { q(b) }; match (s, p) { (Some(s), Some(p)) => { let t = if g { "munderover" } else { "msubsup" }; format!("<{t}>{b}{}{}</{t}>", q(s), q(p)) } (Some(s), None) => { let t = if g { "munder" } else { "msub" }; format!("<{t}>{b}{}</{t}>", q(s)) } (None, Some(p)) => { let t = if g { "mover" } else { "msup" }; format!("<{t}>{b}{}</{t}>", q(p)) } _ => b } }
        Eq::Del(a, e, z) => format!("<mrow>{}{}{}</mrow>", if a.is_empty() { String::new() } else { format!("<mo stretchy=\"true\" fence=\"true\">{}</mo>", esc(a)) }, q(e), if z.is_empty() { String::new() } else { format!("<mo stretchy=\"true\" fence=\"true\">{}</mo>", esc(z)) }),
        Eq::Mat(m) => format!("<mtable>{}</mtable>", m.iter().map(|l| format!("<mtr>{}</mtr>", l.iter().map(|c| format!("<mtd>{}</mtd>", q(c))).collect::<String>())).collect::<String>()),
        Eq::Ace("boxed", a) => format!("<mrow style=\"border:1px solid;padding:.15em\">{}</mrow>", q(a)), Eq::Ace(k, a) => { let x = ACENTOS.iter().find(|x| x.0 == *k).copied().unwrap_or(ACENTOS[0]); let t = if x.3 { "munder" } else { "mover" }; format!("<{t} accent=\"true\">{}<mo stretchy=\"{}\">{}</mo></{t}>", q(a), x.4, if x.2 == "_" { "¯" } else { x.2 }) }
    } }
    format!("<math xmlns=\"http://www.w3.org/1998/Math/MathML\"{}>{}</math>", if ex { " display=\"block\"" } else { "" }, f(&ler(tex), ex))
}

// ---------- OMML ----------
pub fn omml(tex: &str) -> String { let e = ler(tex); om(&e) }
fn om_r(s: &str, nor: bool) -> String { format!("<m:r>{}<w:rPr><w:rFonts w:ascii=\"Cambria Math\" w:hAnsi=\"Cambria Math\"/></w:rPr><m:t xml:space=\"preserve\">{}</m:t></m:r>", if nor { "<m:rPr><m:nor/></m:rPr>" } else { "" }, esc(s)) }
fn om_seq(v: &[Eq]) -> String { let mut o = String::new(); for (i, e) in v.iter().enumerate() {
    // Operador grande leva o resto da expressão como argumento, como no Word.
    let (b, s, p) = match e { Eq::Idx(b, s, p) if grande(b) => (&**b, s.as_deref(), p.as_deref()), e if grande(e) => (e, None, None), e => { o += &om(e); continue } }; let Eq::Sim(c) = b else { continue }; let lim = if "∫∬∭∮".contains(c.as_str()) { "subSup" } else { "undOvr" };
    o += &format!("<m:nary><m:naryPr><m:chr m:val=\"{c}\"/><m:limLoc m:val=\"{lim}\"/>{}{}</m:naryPr><m:sub>{}</m:sub><m:sup>{}</m:sup><m:e>{}</m:e></m:nary>", if s.is_none() { "<m:subHide m:val=\"1\"/>" } else { "" }, if p.is_none() { "<m:supHide m:val=\"1\"/>" } else { "" }, s.map(om).unwrap_or_default(), p.map(om).unwrap_or_default(), om_seq(&v[i + 1..])); break } o }
fn om(e: &Eq) -> String { match e {
    Eq::Seq(v) => om_seq(v), Eq::Sim(s) if grande(e) => { let _ = s; om_seq(std::slice::from_ref(e)) } Eq::Sim(s) => om_r(s, false), Eq::Txt(s) => om_r(s, true), Eq::Idx(b, ..) if grande(b) => om_seq(std::slice::from_ref(e)),
    Eq::Frac(a, b) => format!("<m:f><m:num>{}</m:num><m:den>{}</m:den></m:f>", om(a), om(b)), Eq::Raiz(g, a) => format!("<m:rad>{}<m:deg>{}</m:deg><m:e>{}</m:e></m:rad>", if g.is_none() { "<m:radPr><m:degHide m:val=\"1\"/></m:radPr>" } else { "" }, g.as_ref().map(|g| om(g)).unwrap_or_default(), om(a)),
    Eq::Idx(b, s, p) if sob(b, false) => { let mut r = om(b); if let Some(s) = s { r = format!("<m:limLow><m:e>{r}</m:e><m:lim>{}</m:lim></m:limLow>", om(s)) } if let Some(p) = p { r = format!("<m:limUpp><m:e>{r}</m:e><m:lim>{}</m:lim></m:limUpp>", om(p)) } r }
    Eq::Idx(b, Some(s), Some(p)) => format!("<m:sSubSup><m:e>{}</m:e><m:sub>{}</m:sub><m:sup>{}</m:sup></m:sSubSup>", om(b), om(s), om(p)), Eq::Idx(b, Some(s), None) => format!("<m:sSub><m:e>{}</m:e><m:sub>{}</m:sub></m:sSub>", om(b), om(s)), Eq::Idx(b, None, Some(p)) => format!("<m:sSup><m:e>{}</m:e><m:sup>{}</m:sup></m:sSup>", om(b), om(p)), Eq::Idx(b, ..) => om(b),
    Eq::Del(a, e, f) => format!("<m:d><m:dPr><m:begChr m:val=\"{}\"/><m:endChr m:val=\"{}\"/></m:dPr><m:e>{}</m:e></m:d>", esc(a), esc(f), om(e)),
    Eq::Mat(m) => format!("<m:m><m:mPr><m:mcs><m:mc><m:mcPr><m:count m:val=\"{}\"/><m:mcJc m:val=\"center\"/></m:mcPr></m:mc></m:mcs></m:mPr>{}</m:m>", m.first().map(Vec::len).unwrap_or(1), m.iter().map(|l| format!("<m:mr>{}</m:mr>", l.iter().map(|c| format!("<m:e>{}</m:e>", om(c))).collect::<String>())).collect::<String>()),
    Eq::Ace("overline" | "bar", a) => format!("<m:bar><m:barPr><m:pos m:val=\"top\"/></m:barPr><m:e>{}</m:e></m:bar>", om(a)), Eq::Ace("underline", a) => format!("<m:bar><m:barPr><m:pos m:val=\"bot\"/></m:barPr><m:e>{}</m:e></m:bar>", om(a)), Eq::Ace("boxed", a) => format!("<m:borderBox><m:e>{}</m:e></m:borderBox>", om(a)),
    Eq::Ace(k @ ("overbrace" | "underbrace"), a) => format!("<m:groupChr><m:groupChrPr><m:chr m:val=\"{}\"/>{}</m:groupChrPr><m:e>{}</m:e></m:groupChr>", if *k == "overbrace" { "⏞" } else { "⏟" }, if *k == "overbrace" { "<m:pos m:val=\"top\"/><m:vertJc m:val=\"bot\"/>" } else { "" }, om(a)), Eq::Ace(k, a) => format!("<m:acc><m:accPr><m:chr m:val=\"{}\"/></m:accPr><m:e>{}</m:e></m:acc>", ACENTOS.iter().find(|x| x.0 == *k).map(|x| x.1).unwrap_or('\u{302}'), om(a)),
} }
/// OMML -> TeX.
pub fn de_omml(x: No) -> String {
    x.children().filter(|c| c.is_element()).map(|c| {
        let g = |k: &str| filho(c, k).map(de_omml).unwrap_or_default(); let chr = |pr: &str, k: &str| filho(c, pr).and_then(|p| filho(p, k)).and_then(|k| at(k, "val")); let oculto = |k: &str| filho(c, &format!("{}Pr", c.tag_name().name())).and_then(|p| filho(p, k)).is_some_and(|h| at(h, "val") != Some("0") && at(h, "val") != Some("off"));
        match c.tag_name().name() {
            "r" => { let s: String = filhos(c, "t").filter_map(|t| t.text()).collect(); if desc(c, "nor").is_some() || FUNCS.contains(&s.trim()) { return para_tex(&Eq::Txt(s)) } s.chars().map(|k| para_tex(&Eq::Sim(k.into()))).collect() }
            "f" => format!("\\frac{{{}}}{{{}}}", g("num"), g("den")), "func" => format!("{}{}", g("fName"), g("e")), "limLow" => format!("{}_{{{}}}", g("e").trim_end(), g("lim")), "limUpp" => format!("{}^{{{}}}", g("e").trim_end(), g("lim")),
            "rad" => { let d = g("deg"); if d.is_empty() || oculto("degHide") { format!("\\sqrt{{{}}}", g("e")) } else { format!("\\sqrt[{d}]{{{}}}", g("e")) } }
            "sSup" => format!("{{{}}}^{{{}}}", g("e"), g("sup")), "sSub" => format!("{{{}}}_{{{}}}", g("e"), g("sub")), "sSubSup" => format!("{{{}}}_{{{}}}^{{{}}}", g("e"), g("sub"), g("sup")), "sPre" => format!("{{}}_{{{}}}^{{{}}}{}", g("sub"), g("sup"), g("e")),
            "nary" => { let k = chr("naryPr", "chr").unwrap_or("∫"); let n = NOMES.iter().find(|z| z.1 == k).map(|z| format!("\\{}", z.0)).unwrap_or(k.into()); format!("{n}{}{} {}", if oculto("subHide") || g("sub").is_empty() { String::new() } else { format!("_{{{}}}", g("sub")) }, if oculto("supHide") || g("sup").is_empty() { String::new() } else { format!("^{{{}}}", g("sup")) }, g("e")) }
            "d" => { let (a, f) = (chr("dPr", "begChr").unwrap_or("("), chr("dPr", "endChr").unwrap_or(")")); let v: Vec<No> = filhos(c, "e").collect(); if let (1, Some(m)) = (v.len(), v.first().and_then(|e| e.children().find(|x| x.is_element()).filter(|x| x.tag_name().name() == "m" && e.children().filter(|x| x.is_element()).count() == 1))) { if let Some(x) = AMBIENTES.iter().find(|x| x.1 == a && x.2 == f) { return matriz(m, "mr", x.0) } } let del = |s: &str| if s.is_empty() { ".".to_owned() } else { DELS.iter().find(|d| d.1 == s).map(|d| format!("\\{}{}", d.0, if d.0.len() > 1 { " " } else { "" })).unwrap_or(s.into()) }; format!("\\left{}{}\\right{}", del(a), v.into_iter().map(de_omml).collect::<Vec<_>>().join(chr("dPr", "sepChr").unwrap_or("|")), del(f)) }
            "m" => matriz(c, "mr", "matrix"), "eqArr" => format!("\\begin{{matrix}}{}\\end{{matrix}}", filhos(c, "e").map(de_omml).collect::<Vec<_>>().join("\\\\")), "bar" => format!("\\{}{{{}}}", if chr("barPr", "pos") == Some("top") { "overline" } else { "underline" }, g("e")), "borderBox" | "box" => if c.tag_name().name() == "box" { g("e") } else { format!("\\boxed{{{}}}", g("e")) },
            "acc" => { let k = chr("accPr", "chr").and_then(|s| s.chars().next()).unwrap_or('\u{302}'); format!("\\{}{{{}}}", ACENTOS.iter().find(|a| a.1 == k).map(|a| a.0).unwrap_or("hat"), g("e")) } "groupChr" => format!("\\{}{{{}}}", if chr("groupChrPr", "pos") == Some("top") || chr("groupChrPr", "chr") == Some("⏞") { "overbrace" } else { "underbrace" }, g("e")),
            n if n.ends_with("Pr") => String::new(), _ => de_omml(c),
        }
    }).collect::<String>().trim().to_owned()
}
fn matriz(c: No, mr: &str, env: &str) -> String { format!("\\begin{{{env}}}{}\\end{{{env}}}", filhos(c, mr).map(|l| filhos(l, "e").map(de_omml).collect::<Vec<_>>().join("&")).collect::<Vec<_>>().join("\\\\")) }

// ---------- SVG ----------
type Cx = (String, f32, f32, f32);
/// Desenha em SVG com a linha de base em y=0. Devolve (svg, largura, sobe, desce).
pub fn svg(tex: &str, tam: f32, cor: &str) -> Cx { svg_ex(tex, tam, cor, true) }
/// `ex`: exibida (limites em cima e embaixo do somatório) ou no meio do texto.
pub fn svg_ex(tex: &str, tam: f32, cor: &str, ex: bool) -> Cx {
    fn tx(s: &str, z: f32, ita: bool, cor: &str) -> Cx { let f = fonte("Cambria Math", false, false); (format!("<text font-family=\"Cambria Math\" font-size=\"{z}\" fill=\"{cor}\"{} xml:space=\"preserve\">{}</text>", if ita { " font-style=\"italic\"" } else { "" }, esc(s)), f.largura(s, z), z * 0.75, z * 0.22) }
    fn mv(s: &str, x: f32, y: f32) -> String { format!("<g transform=\"translate({x:.2},{y:.2})\">{s}</g>") }
    fn tr(d: String, cor: &str, l: f32) -> String { format!("<path d=\"{d}\" fill=\"none\" stroke=\"{cor}\" stroke-width=\"{l:.2}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>") }
    /// Delimitador desenhado na altura pedida (de -a até d).
    fn de(k: &str, a: f32, d: f32, z: f32, cor: &str) -> (String, f32) { let (h, l) = (a + d, z * 0.05); let w = z * 0.3; let (e, r) = (w * 0.2, w * 0.8); let (t, b) = (-a, d); let m = (t + b) / 2.; let p = match k { "(" => format!("M{r:.2} {t:.2}C{:.2} {:.2} {:.2} {:.2} {r:.2} {b:.2}", e - w * 0.1, t + h * 0.25, e - w * 0.1, b - h * 0.25), ")" => format!("M{e:.2} {t:.2}C{:.2} {:.2} {:.2} {:.2} {e:.2} {b:.2}", r + w * 0.1, t + h * 0.25, r + w * 0.1, b - h * 0.25), "[" => format!("M{r:.2} {t:.2}H{e:.2}V{b:.2}H{r:.2}"), "]" => format!("M{e:.2} {t:.2}H{r:.2}V{b:.2}H{e:.2}"), "⌊" => format!("M{e:.2} {t:.2}V{b:.2}H{r:.2}"), "⌋" => format!("M{r:.2} {t:.2}V{b:.2}H{e:.2}"), "⌈" => format!("M{r:.2} {t:.2}H{e:.2}V{b:.2}"), "⌉" => format!("M{e:.2} {t:.2}H{r:.2}V{b:.2}"), "|" => format!("M{:.2} {t:.2}V{b:.2}", w / 2.), "‖" => format!("M{:.2} {t:.2}V{b:.2}M{:.2} {t:.2}V{b:.2}", w * 0.3, w * 0.7), "⟨" => format!("M{r:.2} {t:.2}L{e:.2} {m:.2}L{r:.2} {b:.2}"), "⟩" => format!("M{e:.2} {t:.2}L{r:.2} {m:.2}L{e:.2} {b:.2}"),
        "{" => format!("M{r:.2} {t:.2}Q{:.2} {t:.2} {:.2} {:.2}V{:.2}Q{:.2} {m:.2} {e:.2} {m:.2}Q{:.2} {m:.2} {:.2} {:.2}V{:.2}Q{:.2} {b:.2} {r:.2} {b:.2}", w / 2., w / 2., t + w * 0.4, m - w * 0.4, w / 2., w / 2., w / 2., m + w * 0.4, b - w * 0.4, w / 2.), "}" => format!("M{e:.2} {t:.2}Q{:.2} {t:.2} {:.2} {:.2}V{:.2}Q{:.2} {m:.2} {r:.2} {m:.2}Q{:.2} {m:.2} {:.2} {:.2}V{:.2}Q{:.2} {b:.2} {e:.2} {b:.2}", w / 2., w / 2., t + w * 0.4, m - w * 0.4, w / 2., w / 2., w / 2., m + w * 0.4, b - w * 0.4, w / 2.), _ => { let r = tx(k, z, false, cor); return (r.0, r.1) } }; (tr(p, cor, l), w) }
    fn f(e: &Eq, z: f32, cor: &str, ex: bool) -> Cx { let q = |e: &Eq, z: f32| f(e, z, cor, ex); match e {
        Eq::Seq(v) => { let (mut o, mut w, mut a, mut d) = (String::new(), 0., z * 0.7, z * 0.2); for k in v { let r = q(k, z); o += &mv(&r.0, w, 0.); w += r.1; a = r.2.max(a); d = r.3.max(d) } (o, w, a, d) }
        Eq::Sim(s) if grande(e) => { let g = if ex { z * 1.5 } else { z * 1.1 }; let r = tx(s, g, false, cor); let y = (g - z) * 0.3; (mv(&r.0, z * 0.05, y), r.1 + z * 0.15, r.2 - y, r.3 + y) }
        Eq::Sim(s) => { let op = !letra(s) && s.chars().all(|c| "+−=<>≤≥≠≈≡×÷→←↔⇒⇐⇔±∓∈∉∪∩⊂⊃⊆⊇∼≅≃∝≪≫∧∨⊕⊗".contains(c)); let r = tx(s, z, letra(s) && s.chars().all(|c| (c as u32) < 0x2100), cor); if op { (mv(&r.0, z * 0.2, 0.), r.1 + z * 0.4, r.2, r.3) } else { r } }
        Eq::Txt(s) => { let r = tx(s, z, false, cor); if FUNCS.contains(&s.trim()) { (r.0, r.1 + z * 0.15, r.2, r.3) } else { r } }
        Eq::Frac(a, b) => { let (a, b) = (q(a, z * 0.85), q(b, z * 0.85)); let w = a.1.max(b.1) + z * 0.2; let m = -z * 0.28; let (ya, yb) = (m - z * 0.12 - a.3, m + z * 0.12 + b.2);
            (format!("{}{}<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{cor}\"/>", mv(&a.0, (w - a.1) / 2., ya), mv(&b.0, (w - b.1) / 2., yb), z * 0.05, m - z * 0.025, w - z * 0.1, z * 0.05), w, a.2 - ya, yb + b.3) }
        Eq::Raiz(g, a) => { let a = q(a, z); let gw = g.as_ref().map(|g| q(g, z * 0.55)); let x0 = gw.as_ref().map(|g| (g.1 - z * 0.25).max(0.)).unwrap_or(0.); let top = -a.2 - z * 0.12;
            (format!("{}{}{}", mv(&a.0, x0 + z * 0.6, 0.), tr(format!("M{x0:.2} {:.2}L{:.2} {:.2}L{:.2} {:.2}L{:.2} {top:.2}H{:.2}", -z * 0.25, x0 + z * 0.12, -z * 0.33, x0 + z * 0.3, a.3, x0 + z * 0.5, x0 + z * 0.65 + a.1), cor, z * 0.05), gw.map(|g| mv(&g.0, 0., -z * 0.45)).unwrap_or_default()), x0 + a.1 + z * 0.7, a.2 + z * 0.2, a.3) }
        Eq::Idx(b, s, p) if sob(b, ex) => { let b = q(b, z); let (s, p) = (s.as_ref().map(|s| q(s, z * 0.65)), p.as_ref().map(|p| q(p, z * 0.65))); let w = b.1.max(s.as_ref().map(|s| s.1).unwrap_or(0.)).max(p.as_ref().map(|p| p.1).unwrap_or(0.)); let mut o = mv(&b.0, (w - b.1) / 2., 0.); let (mut a, mut d) = (b.2, b.3); if let Some(s) = s { let y = b.3 + s.2; o += &mv(&s.0, (w - s.1) / 2., y); d = y + s.3 } if let Some(p) = p { let y = -b.2 - p.3; o += &mv(&p.0, (w - p.1) / 2., y); a = p.2 - y } (o, w + z * 0.08, a, d) }
        Eq::Idx(b, s, p) => { let b = q(b, z); let (mut o, mut w, mut a, mut d) = (b.0.clone(), b.1, b.2, b.3); if let Some(s) = s { let s = q(s, z * 0.65); let y = z * 0.22 + (b.3 - z * 0.22).max(0.); o += &mv(&s.0, b.1, y); w = w.max(b.1 + s.1); d = d.max(y + s.3) } if let Some(p) = p { let p = q(p, z * 0.65); let y = -(b.2 - z * 0.34).max(z * 0.35); o += &mv(&p.0, b.1, y); w = w.max(b.1 + p.1); a = a.max(p.2 - y) } (o, w + z * 0.04, a, d) }
        Eq::Del(x, e, y) => { let e = q(e, z); let (a, d) = (e.2 + z * 0.04, e.3 + z * 0.04); let mut o = String::new(); let mut w = 0.; if !x.is_empty() { let k = de(x, a, d, z, cor); o += &k.0; w += k.1 } o += &mv(&e.0, w, 0.); w += e.1; if !y.is_empty() { let k = de(y, a, d, z, cor); o += &mv(&k.0, w, 0.); w += k.1 } (o, w, a, d) }
        Eq::Mat(m) => { let cs: Vec<Vec<Cx>> = m.iter().map(|l| l.iter().map(|c| q(c, z)).collect()).collect(); let nc = cs.iter().map(Vec::len).max().unwrap_or(0); let lg: Vec<f32> = (0..nc).map(|j| cs.iter().filter_map(|l| l.get(j)).map(|c| c.1).fold(0., f32::max)).collect(); let al: Vec<(f32, f32)> = cs.iter().map(|l| l.iter().fold((z * 0.7, z * 0.25), |a, c| (a.0.max(c.2), a.1.max(c.3)))).collect(); let gap = z * 0.2; let h: f32 = al.iter().map(|a| a.0 + a.1).sum::<f32>() + gap * (al.len().max(1) - 1) as f32; let topo = -h / 2. - z * 0.25; let mut y = topo; let mut o = String::new(); for (l, a) in cs.iter().zip(&al) { let mut x = 0.; for (j, c) in l.iter().enumerate() { o += &mv(&c.0, x + (lg[j] - c.1) / 2., y + a.0); x += lg[j] + z * 0.7 } y += a.0 + a.1 + gap } (o, lg.iter().sum::<f32>() + z * 0.7 * (nc.max(1) - 1) as f32, -topo, h + topo) }
        Eq::Ace("boxed", a) => { let a = q(a, z); let g = z * 0.15; (format!("{}<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"none\" stroke=\"{cor}\" stroke-width=\"{:.2}\"/>", mv(&a.0, g, 0.), z * 0.03, -a.2 - g, a.1 + 2. * g - z * 0.06, a.2 + a.3 + 2. * g, z * 0.05), a.1 + 2. * g, a.2 + g * 1.2, a.3 + g * 1.2) }
        Eq::Ace(k, a) => { let a = q(a, z); let (w, l) = (a.1, z * 0.05); let y = -a.2 - z * 0.06; let b = a.3 + z * 0.08; let c = w / 2.; let u = z * 0.12; let ch = |y: f32, s: f32| format!("M0 {y:.2}Q0 {:.2} {:.2} {:.2}H{:.2}Q{c:.2} {:.2} {c:.2} {:.2}Q{c:.2} {:.2} {:.2} {:.2}H{:.2}Q{w:.2} {:.2} {w:.2} {y:.2}", y + s, u.min(c / 2.), y + s, c - u.min(c / 2.), y + s, y + s * 2., y + s, c + u.min(c / 2.), y + s, w - u.min(c / 2.), y + s); let ponto = |x: f32| format!("<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"{:.2}\" fill=\"{cor}\"/>", z * 0.045);
            let (d, sobe, desce) = match *k { "bar" | "overline" => (tr(format!("M0 {y:.2}H{w:.2}"), cor, l), z * 0.1, 0.), "underline" => (tr(format!("M0 {b:.2}H{w:.2}"), cor, l), 0., z * 0.14), "vec" => (tr(format!("M0 {y:.2}H{w:.2}M{:.2} {:.2}L{w:.2} {y:.2}L{:.2} {:.2}", w - u, y - u * 0.7, w - u, y + u * 0.7), cor, l), z * 0.2, 0.), "overbrace" => (tr(ch(y, -z * 0.12), cor, l), z * 0.36, 0.), "underbrace" => (tr(ch(b, z * 0.12), cor, l), 0., z * 0.38), "dot" => (ponto(c), z * 0.12, 0.), "ddot" => (ponto(c - u) + &ponto(c + u), z * 0.12, 0.), "dddot" => (ponto(c - u * 1.5) + &ponto(c) + &ponto(c + u * 1.5), z * 0.12, 0.), "hat" => (tr(format!("M{:.2} {y:.2}L{c:.2} {:.2}L{:.2} {y:.2}", c - u, y - u, c + u), cor, l), z * 0.2, 0.), "widehat" => (tr(format!("M0 {y:.2}L{c:.2} {:.2}L{w:.2} {y:.2}", y - u), cor, l), z * 0.2, 0.), "check" | "breve" => (tr(format!("M{:.2} {:.2}L{c:.2} {y:.2}L{:.2} {:.2}", c - u, y - u, c + u, y - u), cor, l), z * 0.2, 0.), "acute" => (tr(format!("M{:.2} {y:.2}L{:.2} {:.2}", c - u * 0.3, c + u * 0.6, y - u), cor, l), z * 0.2, 0.), "grave" => (tr(format!("M{:.2} {y:.2}L{:.2} {:.2}", c + u * 0.3, c - u * 0.6, y - u), cor, l), z * 0.2, 0.), _ => (tr(format!("M{:.2} {y:.2}q{:.2} {:.2} {:.2} 0t{:.2} 0", c - u * 1.2, u * 0.6, -u * 0.9, u * 1.2, u * 1.2), cor, l), z * 0.2, 0.) }; (a.0 + &d, w + z * 0.04, a.2 + sobe, a.3 + desce) }
    } }
    f(&ler(tex), tam, cor, ex)
}
#[cfg(test)]
mod testes { use super::*;
    #[test] fn ida_e_volta() { for t in ["\\frac{a}{b}", "\\sqrt[3]{x}", "\\left(\\frac{1}{2}\\right)", "\\begin{pmatrix}a&b\\\\c&d\\end{pmatrix}", "\\overline{x+1}", "\\hat{y}", "\\sum_{i=1}^{n}x"] { let e = ler(t); assert_eq!(ler(&para_tex(&e)), e, "{t}"); let x = format!("<r xmlns:m=\"m\" xmlns:w=\"w\">{}</r>", omml(t)); let d = roxmltree::Document::parse(&x).unwrap(); let v = de_omml(d.root_element()); assert_eq!(para_tex(&ler(&v)), para_tex(&e), "{t} -> {v}"); let s = svg(t, 12., "#000"); assert!(s.1 > 0. && s.2 > 0., "{t}"); roxmltree::Document::parse(&format!("<g>{}</g>", s.0)).unwrap(); } }
    #[test] fn linear() { for (a, z) in [("a/b", "\\frac{a}{b}"), ("(a+b)/(c+d)", "\\frac{a+b}{c+d}"), ("√(3&x)", "\\sqrt[3]{x}"), ("x_i^2", "x_{i}^{2}"), ("∑_(i=1)^n▒x", "\\sum_{i=1}^{n}x"), ("(■(a&b@c&d))", "\\begin{pmatrix}a&b\\\\c&d\\end{pmatrix}"), ("\\alpha+\\beta", "\\alpha +\\beta "), ("sin x", "\\sin x")] { let e = ler_linear(a); assert_eq!(para_tex(&e), z, "{a}"); assert_eq!(para_tex(&ler_linear(&para_linear(&e))), z, "volta {a}: {}", para_linear(&e)); } }
}
