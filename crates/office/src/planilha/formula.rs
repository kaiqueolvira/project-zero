//! Fórmulas: valores, léxico, árvore, escrita em português/inglês/arquivo e ajuste de referências.
use super::funcoes::{self, F};
use std::sync::Arc;
pub const ML: u32 = 1_048_576;
pub const MC: u32 = 16_384;
/// (linha, coluna), começando em 0.
pub type P = (u32, u32);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum E { Nulo, Div0, Valor, Ref, Nome, Num, ND, Despejar, Calc }
impl E {
    pub const T: [(E, &'static str, &'static str); 9] = [(E::Nulo, "#NULL!", "#NULO!"), (E::Div0, "#DIV/0!", "#DIV/0!"), (E::Valor, "#VALUE!", "#VALOR!"), (E::Ref, "#REF!", "#REF!"), (E::Nome, "#NAME?", "#NOME?"), (E::Num, "#NUM!", "#NÚM!"), (E::ND, "#N/A", "#N/D"), (E::Despejar, "#SPILL!", "#DESPEJAR!"), (E::Calc, "#CALC!", "#CALC!")];
    pub fn pt(self) -> &'static str { E::T.iter().find(|x| x.0 == self).unwrap().2 }
    pub fn en(self) -> &'static str { E::T.iter().find(|x| x.0 == self).unwrap().1 }
    pub fn de(t: &str) -> Option<E> { E::T.iter().find(|x| x.1.eq_ignore_ascii_case(t) || x.2.to_lowercase() == t.to_lowercase()).map(|x| x.0) }
}
#[derive(Clone, Debug)]
pub enum V { Vazio, N(f64), T(Arc<str>), B(bool), E(E), A(Arc<Mat>), R(Area), L(Arc<Lamb>) }
impl PartialEq for V { fn eq(&self, o: &V) -> bool { match (self, o) { (V::Vazio, V::Vazio) => true, (V::N(a), V::N(b)) => a == b, (V::T(a), V::T(b)) => a == b, (V::B(a), V::B(b)) => a == b, (V::E(a), V::E(b)) => a == b, (V::R(a), V::R(b)) => a == b, (V::A(a), V::A(b)) => a.l == b.l && a.c == b.c && a.d == b.d, _ => false } } }
#[derive(Clone, Debug)]
pub struct Mat { pub l: usize, pub c: usize, pub d: Vec<V> }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area { pub aba: usize, pub a: P, pub b: P }
#[derive(Debug)]
pub struct Lamb { pub pars: Vec<String>, pub corpo: Ex, pub esc: Vec<(String, V)> }
pub fn tx(s: impl AsRef<str>) -> V { V::T(s.as_ref().into()) }
impl Mat {
    pub fn em(&self, l: usize, c: usize) -> V { let l = if self.l == 1 { 0 } else { l }; let c = if self.c == 1 { 0 } else { c }; if l < self.l && c < self.c { self.d[l * self.c + c].clone() } else { V::E(E::ND) } }
    pub fn novo(l: usize, c: usize, mut f: impl FnMut(usize, usize) -> V) -> Mat { let mut d = Vec::with_capacity(l * c); for i in 0..l { for j in 0..c { d.push(f(i, j)) } } Mat { l, c, d } }
    /// Devolve como valor: 1x1 vira escalar.
    pub fn v(self) -> V { if self.d.is_empty() { V::E(E::Calc) } else if self.d.len() == 1 { self.d.into_iter().next().unwrap() } else { V::A(Arc::new(self)) } }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum K { Cel, Area, Col, Lin }
#[derive(Clone, PartialEq, Debug)]
pub struct Ref { pub aba: Option<Arc<str>>, pub a: P, pub b: P, pub fx: [bool; 4], pub k: K }
#[derive(Clone, Debug)]
pub enum Ex { N(f64), T(String), B(bool), E(E), R(Ref), Nome(String), Fn(&'static F, Vec<Ex>), Desc(String, Vec<Ex>), Bin(&'static str, Box<Ex>, Box<Ex>), Un(char, Box<Ex>), Pct(Box<Ex>), Par(Box<Ex>), Arr(Vec<Vec<Ex>>), Vazio, Derr(Box<Ex>), Faixa(Box<Ex>, Box<Ex>), Uniao(Vec<Ex>), Tab { t: String, esp: Vec<String>, c1: Option<String>, c2: Option<String> }, Chama(Box<Ex>, Vec<Ex>) }

pub fn col_txt(mut c: u32) -> String { let mut s = vec![]; loop { s.push(b'A' + (c % 26) as u8); if c < 26 { break } c = c / 26 - 1 } s.reverse(); String::from_utf8(s).unwrap() }
pub fn a1(p: P) -> String { format!("{}{}", col_txt(p.1), p.0 + 1) }
pub fn area_txt(a: P, b: P) -> String { if a == b { a1(a) } else { format!("{}:{}", a1(a), a1(b)) } }
/// "$A$1" → ((0,0), fixo linha, fixo coluna)
fn le_cel(s: &str) -> Option<(P, bool, bool)> {
    let b = s.as_bytes(); let mut i = 0; let fc = b.first() == Some(&b'$'); if fc { i += 1 } let mut c = 0u32; let i0 = i;
    while i < b.len() && b[i].is_ascii_alphabetic() && i - i0 < 3 { c = c * 26 + (b[i].to_ascii_uppercase() - b'A') as u32 + 1; i += 1 } if i == i0 || c > MC { return None }
    let fl = b.get(i) == Some(&b'$'); if fl { i += 1 } let r = &s[i..]; if r.is_empty() || r.len() > 7 || !r.bytes().all(|x| x.is_ascii_digit()) || r.starts_with('0') { return None } let l: u32 = r.parse().ok()?; if l > ML { return None } Some(((l - 1, c - 1), fl, fc))
}
fn le_col(s: &str) -> Option<(u32, bool)> { let f = s.starts_with('$'); let s = s.trim_start_matches('$'); if s.is_empty() || s.len() > 3 || !s.bytes().all(|b| b.is_ascii_alphabetic()) { return None } let c = s.bytes().fold(0, |c, b| c * 26 + (b.to_ascii_uppercase() - b'A') as u32 + 1); if c > MC { None } else { Some((c - 1, f)) } }
fn le_lin(s: &str) -> Option<(u32, bool)> { let f = s.starts_with('$'); let s = s.trim_start_matches('$'); if s.is_empty() || s.len() > 7 || !s.bytes().all(|b| b.is_ascii_digit()) { return None } let l: u32 = s.parse().ok()?; if l == 0 || l > ML { None } else { Some((l - 1, f)) } }
/// Referência sem aba: A1, $A$1:B2, A:C, 1:3.
pub fn le_ref(s: &str) -> Option<Ref> {
    match s.split_once(':') {
        None => { let (p, l, c) = le_cel(s)?; Some(Ref { aba: None, a: p, b: p, fx: [l, c, l, c], k: K::Cel }) }
        Some((x, y)) => {
            if let (Some((p, l, c)), Some((q, m, d))) = (le_cel(x), le_cel(y)) { let mut r = Ref { aba: None, a: p, b: q, fx: [l, c, m, d], k: K::Area }; ordena(&mut r); return Some(r) }
            if let (Some((p, f)), Some((q, g))) = (le_col(x), le_col(y)) { let mut r = Ref { aba: None, a: (0, p), b: (ML - 1, q), fx: [true, f, true, g], k: K::Col }; ordena(&mut r); return Some(r) }
            if let (Some((p, f)), Some((q, g))) = (le_lin(x), le_lin(y)) { let mut r = Ref { aba: None, a: (p, 0), b: (q, MC - 1), fx: [f, true, g, true], k: K::Lin }; ordena(&mut r); return Some(r) } None
        }
    }
}
/// Intervalo com aba opcional: 'Minha aba'!A1:B2.
pub fn le_ref_aba(s: &str) -> Option<Ref> { let s = s.trim().trim_start_matches('='); match s.rfind('!') { Some(i) => { let a = s[..i].trim_matches('\'').replace("''", "'"); let mut r = le_ref(&s[i + 1..])?; r.aba = Some(a.into()); Some(r) } None => le_ref(s) } }
fn ordena(r: &mut Ref) { if r.a.0 > r.b.0 { std::mem::swap(&mut r.a.0, &mut r.b.0); r.fx.swap(0, 2) } if r.a.1 > r.b.1 { std::mem::swap(&mut r.a.1, &mut r.b.1); r.fx.swap(1, 3) } }
pub fn aba_txt(a: &str) -> String { if !a.is_empty() && a.chars().all(|c| c.is_alphanumeric() || c == '_') && !a.starts_with(|c: char| c.is_ascii_digit()) && le_cel(a).is_none() && le_col(a).is_none() { a.into() } else { format!("'{}'", a.replace('\'', "''")) } }
impl Ref {
    pub fn txt(&self) -> String {
        let d = |b: bool| if b { "$" } else { "" }; let cel = |p: P, l: bool, c: bool| format!("{}{}{}{}", d(c), col_txt(p.1), d(l), p.0 + 1); let f = self.fx;
        let r = match self.k { K::Cel => cel(self.a, f[0], f[1]), K::Area => format!("{}:{}", cel(self.a, f[0], f[1]), cel(self.b, f[2], f[3])), K::Col => format!("{}{}:{}{}", d(f[1]), col_txt(self.a.1), d(f[3]), col_txt(self.b.1)), K::Lin => format!("{}{}:{}{}", d(f[0]), self.a.0 + 1, d(f[2]), self.b.0 + 1) };
        match &self.aba { Some(a) => format!("{}!{r}", aba_txt(a)), None => r }
    }
}

// ---------- análise ----------
struct L<'a> { s: Vec<char>, i: usize, pt: bool, prof: u32, orig: &'a str }
/// Interpreta uma fórmula sem o "=". pt: separador ";" e decimal ",".
pub fn analisa(t: &str, pt: bool) -> Result<Ex, String> {
    let mut l = L { s: t.chars().collect(), i: 0, pt, prof: 0, orig: t }; let e = l.cmp()?; l.esp(); if l.i < l.s.len() { return Err(format!("não entendi \"{}\"", l.s[l.i..].iter().take(20).collect::<String>())) } Ok(e)
}
/// Texto digitado por uma pessoa ou pelo Claude: aceita os dois idiomas e os dois separadores.
pub fn analisa_usuario(t: &str) -> Result<Ex, String> {
    let mut fora = String::new(); let mut q = false; for c in t.chars() { if c == '"' { q = !q } if !q { fora.push(c) } }
    let en = !fora.contains(';') && (fora.contains(',') || fora.contains('.')) && { static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new(); let r = R.get_or_init(|| regex::Regex::new(r"([\p{L}_][\p{L}\d_.]*)\s*\(").unwrap()); let v: Vec<_> = r.captures_iter(&fora).filter_map(|c| funcoes::acha(&c[1]).map(|f| (f, c[1].to_uppercase()))).collect(); let dif = v.iter().filter(|(f, _)| f.en != f.pt); let (mut e, mut p) = (0, 0); for (f, n) in dif { if *n == f.en { e += 1 } else { p += 1 } } (e > 0 && p == 0) || (v.is_empty() && fora.contains('.') && !fora.contains(',')) || (p == 0 && fora.contains(", ")) };
    if en { analisa(t, false).or_else(|_| analisa(t, true)) } else { analisa(t, true).or_else(|e| analisa(t, false).map_err(|_| e)) }
}
type Rs<T> = Result<T, String>;
impl L<'_> {
    fn c(&self) -> char { self.s.get(self.i).copied().unwrap_or('\0') }
    fn n(&self, k: usize) -> char { self.s.get(self.i + k).copied().unwrap_or('\0') }
    fn esp(&mut self) { while self.c().is_whitespace() { self.i += 1 } }
    fn come(&mut self, x: char) -> bool { self.esp(); if self.c() == x { self.i += 1; true } else { false } }
    fn sep(&mut self) -> bool { self.esp(); if self.c() == ';' || self.c() == ',' { self.i += 1; true } else { false } }
    fn cmp(&mut self) -> Rs<Ex> {
        self.prof += 1; if self.prof > 90 { return Err("fórmula com aninhamento demais".into()) }
        let mut a = self.conc()?; loop { self.esp(); let o = match (self.c(), self.n(1)) { ('<', '=') => "<=", ('>', '=') => ">=", ('<', '>') => "<>", ('<', _) => "<", ('>', _) => ">", ('=', _) => "=", _ => break }; self.i += o.len(); a = Ex::Bin(o, a.into(), self.conc()?.into()) } self.prof -= 1; Ok(a)
    }
    fn conc(&mut self) -> Rs<Ex> { let mut a = self.som()?; while self.come('&') { a = Ex::Bin("&", a.into(), self.som()?.into()) } Ok(a) }
    fn som(&mut self) -> Rs<Ex> { let mut a = self.mul()?; loop { self.esp(); let o = match self.c() { '+' => "+", '-' => "-", _ => break }; self.i += 1; a = Ex::Bin(o, a.into(), self.mul()?.into()) } Ok(a) }
    fn mul(&mut self) -> Rs<Ex> { let mut a = self.pot()?; loop { self.esp(); let o = match self.c() { '*' => "*", '/' => "/", _ => break }; self.i += 1; a = Ex::Bin(o, a.into(), self.pot()?.into()) } Ok(a) }
    fn pot(&mut self) -> Rs<Ex> { let mut a = self.un()?; while self.come('^') { a = Ex::Bin("^", a.into(), self.un()?.into()) } Ok(a) }
    fn un(&mut self) -> Rs<Ex> { self.esp(); match self.c() { c @ ('-' | '+' | '@') => { self.i += 1; self.prof += 1; if self.prof > 90 { return Err("fórmula com aninhamento demais".into()) } let e = self.un()?; self.prof -= 1; Ok(Ex::Un(c, e.into())) } _ => self.pos() } }
    fn pos(&mut self) -> Rs<Ex> {
        let mut a = self.prim()?;
        loop { match self.c() { '%' => { self.i += 1; a = Ex::Pct(a.into()) } '#' => { self.i += 1; a = Ex::Derr(a.into()) } ':' => { self.i += 1; a = Ex::Faixa(a.into(), self.prim()?.into()) } '(' if matches!(a, Ex::Fn(..) | Ex::Chama(..) | Ex::Par(_)) => { let v = self.args()?; a = Ex::Chama(a.into(), v) } c if c.is_whitespace() => { let i = self.i; self.esp(); if self.c() != '%' { self.i = i; break } } _ => break } } Ok(a)
    }
    fn args(&mut self) -> Rs<Vec<Ex>> {
        self.i += 1; let mut v = vec![]; if self.come(')') { return Ok(v) }
        loop { self.esp(); if matches!(self.c(), ';' | ',' | ')') { v.push(Ex::Vazio) } else { v.push(self.cmp()?) } if self.come(')') { return Ok(v) } if !self.sep() { return Err(if self.i >= self.s.len() { "faltou fechar um parêntese".into() } else { format!("esperava separador perto de \"{}\"", self.s[self.i..].iter().take(12).collect::<String>()) }) } }
    }
    fn num(&mut self) -> Rs<f64> {
        let mut s = String::new(); let dec = if self.pt { ',' } else { '.' };
        while self.c().is_ascii_digit() { s.push(self.c()); self.i += 1 } if (self.c() == dec && (self.n(1).is_ascii_digit() || !self.pt)) || (self.pt && self.c() == '.' && self.n(1).is_ascii_digit()) { s.push('.'); self.i += 1; while self.c().is_ascii_digit() { s.push(self.c()); self.i += 1 } }
        if matches!(self.c(), 'e' | 'E') && (self.n(1).is_ascii_digit() || (matches!(self.n(1), '+' | '-') && self.n(2).is_ascii_digit())) { s.push('e'); self.i += 1; if !self.c().is_ascii_digit() { s.push(self.c()); self.i += 1 } while self.c().is_ascii_digit() { s.push(self.c()); self.i += 1 } } s.parse().map_err(|_| "número inválido".into())
    }
    fn texto(&mut self, q: char) -> Rs<String> { self.i += 1; let mut s = String::new(); loop { match self.c() { '\0' if self.i >= self.s.len() => return Err("faltou fechar aspas".into()), c if c == q => { if self.n(1) == q { s.push(q); self.i += 2 } else { self.i += 1; return Ok(s) } } c => { s.push(c); self.i += 1 } } } }
    fn prim(&mut self) -> Rs<Ex> {
        self.esp(); let c = self.c();
        match c {
            '(' => { self.i += 1; let e = self.cmp()?; if self.come(')') { return Ok(Ex::Par(e.into())) } let mut v = vec![e]; while self.sep() { v.push(self.cmp()?) } if self.come(')') { Ok(Ex::Uniao(v)) } else { Err("faltou fechar um parêntese".into()) } }
            '"' => Ok(Ex::T(self.texto('"')?)),
            '{' => { self.i += 1; let mut v = vec![vec![]]; loop { let e = self.un()?; v.last_mut().unwrap().push(e); self.esp(); match self.c() { '}' => { self.i += 1; break } ';' => { self.i += 1; v.push(vec![]) } '\\' | ',' => self.i += 1, _ => return Err("matriz inválida: use {1\\2;3\\4}".into()) } } let n = v[0].len(); if v.iter().any(|l| l.len() != n) { return Err("matriz com linhas de tamanhos diferentes".into()) } Ok(Ex::Arr(v)) }
            '#' => { let r: String = self.s[self.i..].iter().take_while(|c| !matches!(c, ')' | ';' | ',' | ' ' | '&' | '+' | '*' | '=')).collect(); let r2 = r.to_uppercase(); for x in E::T { for n in [x.1, x.2] { if r2.starts_with(n) { self.i += n.chars().count(); return Ok(Ex::E(x.0)) } } } Err(format!("erro desconhecido {r}")) }
            '\'' => { let a = self.texto('\'')?; if self.c() != '!' { return Err("esperava ! depois do nome da aba".into()) } self.i += 1; self.refe(Some(a)) }
            '$' => self.refe(None),
            '[' if { let f = self.s[self.i..].iter().position(|c| *c == ']').map(|j| self.i + j); f.is_some_and(|j| self.s[self.i..j].iter().collect::<String>().to_lowercase().contains(".xls") && self.s[j..].contains(&'!')) } => { let j = self.i + self.s[self.i..].iter().position(|c| *c == '!').unwrap(); let a: String = self.s[self.i..j].iter().collect(); self.i = j + 1; self.refe(Some(a)) }
            '[' => self.tab(String::new()),
            '.' if self.n(1).is_ascii_digit() => Ok(Ex::N(self.num()?)),
            c if c.is_ascii_digit() => { let i = self.i; while self.c().is_ascii_digit() { self.i += 1 } if self.c() == ':' && (self.n(1).is_ascii_digit() || self.n(1) == '$') { self.i = i; return self.refe(None) } self.i = i; Ok(Ex::N(self.num()?)) }
            c if c.is_alphabetic() || c == '_' || c == '\\' => {
                let i = self.i; while self.c().is_alphanumeric() || matches!(self.c(), '_' | '.' | '?' | '\\') { self.i += 1 } let id: String = self.s[i..self.i].iter().collect();
                if self.c() == '!' { self.i += 1; return self.refe(Some(id)) } if self.c() == ':' { let mut j = self.i + 1; while self.s.get(j).is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '.')) { j += 1 } if j > self.i + 1 && self.s.get(j) == Some(&'!') { let z: String = self.s[self.i + 1..j].iter().collect(); self.i = j + 1; return self.refe(Some(format!("{id}:{z}"))) } }
                if self.c() == '(' { let nome = id.trim_start_matches("_xlfn.").trim_start_matches("_xlws.").trim_start_matches("_xludf."); let v = self.args()?; return match funcoes::acha(nome) { Some(f) => { if v.len() < f.min as usize { Err(format!("{} precisa de pelo menos {} argumento(s)", f.pt, f.min)) } else if v.len() > f.max as usize { Err(format!("{} aceita no máximo {} argumento(s)", f.pt, f.max)) } else { Ok(Ex::Fn(f, v)) } } None => Ok(Ex::Desc(nome.to_string(), v)) } }
                if self.c() == '[' { return self.tab(id) }
                let up = id.to_uppercase(); if up == "TRUE" || up == "VERDADEIRO" { return Ok(Ex::B(true)) } if up == "FALSE" || up == "FALSO" { return Ok(Ex::B(false)) }
                self.i = i; if self.parece_ref() { return self.refe(None) } self.i = i + id.chars().count(); Ok(Ex::Nome(match id.strip_prefix("_xleta.") { Some(k) => funcoes::acha(k).map_or(k, |f| f.pt).to_string(), None => id.trim_start_matches("_xlpm.").to_string() }))
            }
            '\0' => Err(format!("fórmula incompleta: {}", self.orig)), c => Err(format!("caractere inesperado \"{c}\"")),
        }
    }
    fn peda(&self) -> String { let mut j = self.i; let mut s = String::new(); while let Some(&c) = self.s.get(j) { if c.is_ascii_alphanumeric() || c == '$' { s.push(c); j += 1 } else { break } } if self.s.get(j).is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '.')) { return String::new() } s }
    fn parece_ref(&mut self) -> bool { let i = self.i; let x = self.peda(); if le_cel(&x).is_some() { return true } let ok = le_col(&x).is_some() && { self.i += x.len(); let r = self.c() == ':' && { self.i += 1; le_col(&self.peda()).is_some() }; r }; self.i = i; ok }
    fn refe(&mut self, aba: Option<String>) -> Rs<Ex> {
        if self.c() == '#' { return self.prim() }
        let x = self.peda(); if x.is_empty() { if aba.is_some() { return self.prim() } return Err("referência inválida".into()) } let i = self.i; self.i += x.len();
        let mut r = None; if self.c() == ':' { let j = self.i; self.i += 1; let y = self.peda(); if !y.is_empty() { if let Some(q) = le_ref(&format!("{x}:{y}")) { self.i += y.len(); r = Some(q) } } if r.is_none() { self.i = j } }
        match r.or_else(|| le_ref(&x)) { Some(mut r) => { r.aba = aba.map(Into::into); Ok(Ex::R(r)) } None if aba.is_some() => { self.i = i; self.prim() } None => Err(format!("referência inválida: {x}")) }
    }
    fn tab(&mut self, t: String) -> Rs<Ex> {
        let mut prof = 0; let mut s = String::new(); loop { let c = self.c(); if self.i >= self.s.len() { return Err("faltou fechar ]".into()) } self.i += 1; match c { '[' => { prof += 1; if prof == 1 { continue } } ']' => { prof -= 1; if prof == 0 { break } } '\'' => { s.push(self.c()); self.i += 1; continue } _ => {} } s.push(c) }
        let (mut esp, mut cs) = (vec![], vec![]); let mut r = s.trim().to_string(); if let Some(x) = r.strip_prefix('@') { esp.push("#This Row".into()); r = x.trim().to_string() }
        let itens: Vec<String> = if r.contains('[') { r.split(['[', ']']).map(|x| x.trim().to_string()).filter(|x| !x.is_empty() && !matches!(x.as_str(), "," | ";" | ":")).collect() } else if r.is_empty() { vec![] } else { vec![r] };
        for x in itens { let y = x.trim_matches(|c| c == ',' || c == ';' || c == ' '); if y.starts_with('#') { let e = match y.to_lowercase().as_str() { "#all" | "#tudo" => "#All", "#data" | "#dados" => "#Data", "#headers" | "#cabeçalhos" => "#Headers", "#totals" | "#totais" => "#Totals", _ => "#This Row" }; esp.push(e.to_string()) } else { cs.push(y.to_string()) } }
        let mut i = cs.into_iter(); Ok(Ex::Tab { t, esp, c1: i.next(), c2: i.next() })
    }
}

// ---------- escrita ----------
#[derive(Clone, Copy, PartialEq)]
pub enum Id { Pt, En, Arq }
pub fn num_txt(n: f64, pt: bool) -> String { let s = if n != 0. && (n.abs() >= 1e21 || n.abs() < 1e-9) { format!("{n:E}").replace("E", "E+").replace("E+-", "E-") } else { format!("{n}") }; if pt { s.replace('.', ",") } else { s } }
impl Ex {
    pub fn txt(&self, id: Id) -> String { let mut o = String::new(); self.esc(&mut o, id, &mut vec![]); o }
    fn esc(&self, o: &mut String, id: Id, lp: &mut Vec<String>) {
        let sep = if id == Id::Pt { ";" } else { "," }; let lst = |o: &mut String, v: &[Ex], lp: &mut Vec<String>| for (i, x) in v.iter().enumerate() { if i > 0 { o.push_str(sep) } x.esc(o, id, lp) };
        match self {
            Ex::N(n) => o.push_str(&num_txt(*n, id == Id::Pt)), Ex::T(t) => { o.push('"'); o.push_str(&t.replace('"', "\"\"")); o.push('"') } Ex::B(b) => o.push_str(match (b, id) { (true, Id::Pt) => "VERDADEIRO", (false, Id::Pt) => "FALSO", (true, _) => "TRUE", _ => "FALSE" }), Ex::E(e) => o.push_str(if id == Id::Pt { e.pt() } else { e.en() }), Ex::R(r) => o.push_str(&r.txt()), Ex::Vazio => {}
            Ex::Nome(n) => { if id == Id::Arq && lp.iter().any(|x| x.eq_ignore_ascii_case(n)) { o.push_str("_xlpm.") } o.push_str(n) }
            Ex::Fn(f, v) => {
                let k = lp.len(); if id == Id::Arq { if f.novo { o.push_str(if matches!(f.en, "FILTER" | "SORT" | "PY") { "_xlfn._xlws." } else { "_xlfn." }) } match f.en { "LET" => lp.extend(v[..v.len() - 1].iter().step_by(2).filter_map(|x| if let Ex::Nome(n) = x { Some(n.clone()) } else { None })), "LAMBDA" => lp.extend(v[..v.len() - 1].iter().filter_map(|x| if let Ex::Nome(n) = x { Some(n.clone()) } else { None })), _ => {} } }
                o.push_str(if id == Id::Pt { f.pt } else { f.en }); o.push('('); let ie = match f.en { "GROUPBY" | "REDUCE" | "SCAN" => 2, "PIVOTBY" => 3, "BYROW" | "BYCOL" => 1, "MAP" => v.len() - 1, _ => usize::MAX }; if id == Id::Arq && ie < v.len() { let eta = |x: &Ex| match x { Ex::Nome(n) if !lp.iter().any(|p| p.eq_ignore_ascii_case(n)) => funcoes::acha(n).map(|f| Ex::Nome(format!("_xleta.{}", f.en))), _ => None }; let mut w = v.clone(); if let Some(x) = eta(&w[ie]) { w[ie] = x } else if let Ex::Fn(_, d) = &mut w[ie] { for q in d { if let Some(x) = eta(q) { *q = x } } } lst(o, &w, lp) } else { lst(o, v, lp) } o.push(')'); lp.truncate(k)
            }
            Ex::Desc(n, v) => { o.push_str(n); o.push('('); lst(o, v, lp); o.push(')') } Ex::Bin(op, a, b) => { a.esc(o, id, lp); o.push_str(op); b.esc(o, id, lp) } Ex::Un(c, a) => { if !(*c == '@' && id == Id::Arq) { o.push(*c) } a.esc(o, id, lp) } Ex::Pct(a) => { a.esc(o, id, lp); o.push('%') } Ex::Par(a) => { o.push('('); a.esc(o, id, lp); o.push(')') }
            Ex::Arr(v) => { o.push('{'); for (i, l) in v.iter().enumerate() { if i > 0 { o.push(';') } for (j, x) in l.iter().enumerate() { if j > 0 { o.push(if id == Id::Pt { '\\' } else { ',' }) } x.esc(o, id, lp) } } o.push('}') }
            Ex::Derr(a) => if id == Id::Arq { o.push_str("_xlfn.ANCHORARRAY("); a.esc(o, id, lp); o.push(')') } else { a.esc(o, id, lp); o.push('#') }, Ex::Faixa(a, b) => { a.esc(o, id, lp); o.push(':'); b.esc(o, id, lp) } Ex::Uniao(v) => { o.push('('); lst(o, v, lp); o.push(')') } Ex::Chama(f, v) => { f.esc(o, id, lp); o.push('('); lst(o, v, lp); o.push(')') }
            Ex::Tab { t, esp, c1, c2 } => { o.push_str(t); let cq = |c: &str| { let mut s = String::new(); for x in c.chars() { if matches!(x, '[' | ']' | '#' | '\'') { s.push('\'') } s.push(x) } s }; let e2 = |e: &str| -> String { if id == Id::Pt { match e { "#All" => "#Tudo", "#Data" => "#Dados", "#Headers" => "#Cabeçalhos", "#Totals" => "#Totais", x => x }.into() } else { e.into() } }; let linha = esp.len() == 1 && esp[0] == "#This Row";
                if linha && id != Id::Arq { match (c1, c2) { (Some(c), None) => o.push_str(&if c.chars().all(|x| x.is_alphanumeric()) { format!("[@{c}]") } else { format!("[@[{}]]", cq(c)) }), (Some(a), Some(b)) => o.push_str(&format!("[@[{}]:[{}]]", cq(a), cq(b))), _ => o.push_str("[@]") } } else { let mut p: Vec<String> = esp.iter().map(|e| format!("[{}]", e2(e))).collect(); match (c1, c2) { (Some(c), None) => p.push(format!("[{}]", cq(c))), (Some(a), Some(b)) => p.push(format!("[{}]:[{}]", cq(a), cq(b))), _ => {} } if p.len() == 1 && c2.is_none() { o.push_str(&p[0]) } else { o.push_str(&format!("[{}]", p.join(sep))) } } }
        }
    }
    /// Percorre as referências; devolver false troca por #REF!.
    pub fn refs_mut(&mut self, f: &mut dyn FnMut(&mut Ref) -> bool) {
        match self { Ex::R(r) => if !f(r) { *self = Ex::E(E::Ref) }, Ex::Fn(_, v) | Ex::Desc(_, v) | Ex::Uniao(v) => v.iter_mut().for_each(|x| x.refs_mut(f)), Ex::Bin(_, a, b) | Ex::Faixa(a, b) => { a.refs_mut(f); b.refs_mut(f) } Ex::Un(_, a) | Ex::Pct(a) | Ex::Par(a) | Ex::Derr(a) => a.refs_mut(f), Ex::Chama(a, v) => { a.refs_mut(f); v.iter_mut().for_each(|x| x.refs_mut(f)) } _ => {} }
    }
    pub fn visita(&self, f: &mut dyn FnMut(&Ex)) {
        f(self); match self { Ex::Fn(_, v) | Ex::Desc(_, v) | Ex::Uniao(v) => v.iter().for_each(|x| x.visita(f)), Ex::Bin(_, a, b) | Ex::Faixa(a, b) => { a.visita(f); b.visita(f) } Ex::Un(_, a) | Ex::Pct(a) | Ex::Par(a) | Ex::Derr(a) => a.visita(f), Ex::Chama(a, v) => { a.visita(f); v.iter().for_each(|x| x.visita(f)) } _ => {} }
    }
    /// Copiar uma fórmula de lugar: as partes sem $ andam.
    pub fn desloca(&mut self, dl: i64, dc: i64) {
        self.refs_mut(&mut |r| { let mv = |x: &mut u32, d: i64, m: u32| { let y = *x as i64 + d; if y < 0 || y >= m as i64 { return false } *x = y as u32; true };
            let mut ok = true; if r.k != K::Col { if !r.fx[0] { ok &= mv(&mut r.a.0, dl, ML) } if !r.fx[2] { ok &= mv(&mut r.b.0, dl, ML) } } if r.k != K::Lin { if !r.fx[1] { ok &= mv(&mut r.a.1, dc, MC) } if !r.fx[3] { ok &= mv(&mut r.b.1, dc, MC) } } if ok { ordena(r) } ok });
    }
}
/// Inserir (n>0) ou excluir (n<0) linhas/colunas a partir de i. false = sumiu.
pub fn ajusta(a: &mut u32, b: &mut u32, i: u32, n: i64, max: u32) -> bool {
    if n > 0 { let n = n as u32; if *a >= i { *a = (*a + n).min(max - 1) } if *b >= i { *b = (*b + n).min(max - 1) } true }
    else { let f = i + (-n) as u32; if *a >= i && *b < f { return false } let q = (-n) as u32; if *a >= f { *a -= q } else if *a >= i { *a = i } if *b >= f { *b -= q } else if *b >= i { *b = i.saturating_sub(1) } true }
}
pub fn ajusta_ref(r: &mut Ref, lin: bool, i: u32, n: i64) -> bool {
    match (lin, r.k) { (true, K::Col) | (false, K::Lin) => true, (true, _) => { let mut b = r.b.0; let ok = ajusta(&mut r.a.0, &mut b, i, n, ML); r.b.0 = b; ok } (false, _) => { let mut b = r.b.1; let ok = ajusta(&mut r.a.1, &mut b, i, n, MC); r.b.1 = b; ok } }
}
