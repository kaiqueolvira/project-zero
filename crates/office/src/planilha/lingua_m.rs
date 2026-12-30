//! Linguagem M das consultas (editor avançado): leitor e avaliador próprios, com avaliação preguiçosa do `let`.
use super::{consulta::{self, texto, T}, fmt, formula::*, livro::*};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use std::{cell::{Cell, RefCell}, cmp::Ordering, collections::HashMap, rc::Rc, sync::Arc};

// ---------- leitura ----------
#[derive(Clone, Debug, PartialEq)]
enum Tk { Num(f64), Txt(String), Id(String), Pal(&'static str), Op(&'static str), Fim }
const PAL: [&str; 21] = ["and", "as", "each", "else", "error", "false", "if", "in", "is", "let", "meta", "not", "null", "or", "otherwise", "then", "true", "try", "type", "section", "shared"];
const OPS: [&str; 26] = ["...", "..", "=>", "<=", ">=", "<>", "??", "=", "<", ">", "+", "-", "*", "/", "&", "(", ")", "[", "]", "{", "}", ",", "?", "@", ";", "."];
#[derive(Debug)]
pub enum X { V(M), Id(String), Let(Vec<(String, Rc<X>)>, Rc<X>), Se(Rc<X>, Rc<X>, Rc<X>), Fun(Rc<Vec<String>>, usize, Rc<X>), Bin(&'static str, Rc<X>, Rc<X>), Neg(Rc<X>), Nao(Rc<X>), Chama(Rc<X>, Vec<Rc<X>>), Campo(Rc<X>, String, bool), Item(Rc<X>, Rc<X>, bool), Proj(Rc<X>, Vec<String>, bool), Reg(Vec<(String, Rc<X>)>), Lis(Vec<(Rc<X>, Option<Rc<X>>)>), Tenta(Rc<X>, Option<Rc<X>>), Erro(Rc<X>), Eh(Rc<X>, String), Como(Rc<X>, String) }
struct Le { c: Vec<char>, k: Vec<(Tk, usize, usize)>, i: usize, pr: usize }
fn escapes(s: &str) -> String { let mut o = String::new(); let mut r = s; while let Some(i) = r.find("#(") { o += &r[..i]; let Some(j) = r[i..].find(')') else { break }; for e in r[i + 2..i + j].split(',') { match e.trim() { "lf" => o.push('\n'), "cr" => o.push('\r'), "tab" => o.push('\t'), "#" => o.push('#'), h => if let Some(c) = u32::from_str_radix(h, 16).ok().and_then(char::from_u32) { o.push(c) } } } r = &r[i + j + 1..]; } o + r }
fn fichas(s: &str) -> Result<(Vec<char>, Vec<(Tk, usize, usize)>)> {
    let c: Vec<char> = s.chars().collect(); let mut k = vec![]; let mut i = 0;
    let onde = |i: usize| { let l = c[..i.min(c.len())].iter().filter(|x| **x == '\n').count() + 1; format!("linha {l}") };
    let aspas = |i: &mut usize| -> Result<String> { let ini = *i; *i += 1; let mut s = String::new(); loop { match c.get(*i) { None => bail!("falta fechar as aspas ({})", onde(ini)), Some('"') if c.get(*i + 1) == Some(&'"') => { s.push('"'); *i += 2 } Some('"') => { *i += 1; return Ok(escapes(&s)) } Some(x) => { s.push(*x); *i += 1 } } } };
    while i < c.len() {
        let x = c[i]; let ini = i;
        if x.is_whitespace() || x == '\u{feff}' { i += 1; continue }
        if x == '/' && c.get(i + 1) == Some(&'/') { while i < c.len() && c[i] != '\n' { i += 1 } continue }
        if x == '/' && c.get(i + 1) == Some(&'*') { i += 2; while i + 1 < c.len() && !(c[i] == '*' && c[i + 1] == '/') { i += 1 } i += 2; continue }
        let t = if x == '"' { Tk::Txt(aspas(&mut i)?) }
        else if x == '#' && c.get(i + 1) == Some(&'"') { i += 1; Tk::Id(aspas(&mut i)?) }
        else if x.is_ascii_digit() || x == '.' && c.get(i + 1).is_some_and(char::is_ascii_digit) {
            if x == '0' && matches!(c.get(i + 1), Some('x' | 'X')) { i += 2; while i < c.len() && c[i].is_ascii_hexdigit() { i += 1 } Tk::Num(u64::from_str_radix(&c[ini + 2..i].iter().collect::<String>(), 16)? as f64) }
            else { while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.' && c.get(i + 1).is_some_and(char::is_ascii_digit) || matches!(c[i], 'e' | 'E') && c.get(i + 1).is_some_and(|q| q.is_ascii_digit() || matches!(q, '+' | '-')) || matches!(c[i], '+' | '-') && matches!(c[i - 1], 'e' | 'E')) { i += 1 } let s: String = c[ini..i].iter().collect(); Tk::Num(s.parse().map_err(|_| anyhow!("número inválido: {s}"))?) } }
        else if x.is_alphabetic() || x == '_' || x == '#' { i += 1; while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_' || c[i] == '.' && c.get(i + 1).is_some_and(|q| q.is_alphanumeric() || *q == '_')) { i += 1 } let s: String = c[ini..i].iter().collect(); match PAL.iter().find(|p| **p == s) { Some(p) => Tk::Pal(p), None => Tk::Id(s) } }
        else { let r: String = c[i..(i + 3).min(c.len())].iter().collect(); let o = OPS.iter().find(|o| r.starts_with(**o)).ok_or_else(|| anyhow!("não entendi '{x}' ({})", onde(i)))?; i += o.len(); Tk::Op(o) };
        k.push((t, ini, i));
    }
    k.push((Tk::Fim, c.len(), c.len())); Ok((c, k))
}
type R<T> = Result<T>;
fn rx(x: X) -> Rc<X> { Rc::new(x) }
impl Le {
    fn t(&self) -> &Tk { &self.k[self.i.min(self.k.len() - 1)].0 }
    fn tn(&self, n: usize) -> &Tk { &self.k[(self.i + n).min(self.k.len() - 1)].0 }
    fn op(&mut self, o: &str) -> bool { if matches!(self.t(), Tk::Op(x) if *x == o) { self.i += 1; true } else { false } }
    fn pal(&mut self, o: &str) -> bool { if matches!(self.t(), Tk::Pal(x) if *x == o) { self.i += 1; true } else { false } }
    fn onde(&self) -> String { let p = self.k[self.i.min(self.k.len() - 1)].1; let l = self.c[..p.min(self.c.len())].iter().filter(|x| **x == '\n').count() + 1; match self.t() { Tk::Fim => format!("fim do texto, linha {l}"), _ => { let q = &self.k[self.i]; format!("'{}', linha {l}", self.c[q.1..q.2].iter().take(30).collect::<String>()) } } }
    fn quer(&mut self, o: &str) -> R<()> { if self.op(o) { Ok(()) } else { bail!("esperava '{o}' em {}", self.onde()) } }
    fn querp(&mut self, o: &str) -> R<()> { if self.pal(o) { Ok(()) } else { bail!("esperava '{o}' em {}", self.onde()) } }
    fn id(&mut self) -> R<String> { if let Tk::Id(s) = self.t().clone() { self.i += 1; Ok(s) } else { bail!("esperava um nome em {}", self.onde()) } }
    /// Nome de campo dentro de colchetes: pode ter espaços e palavras reservadas.
    fn nome(&mut self, fins: &[&str]) -> R<String> { if let (Tk::Id(s), Tk::Op(o)) = (self.t().clone(), self.tn(1).clone()) { if fins.contains(&o) { self.i += 1; return Ok(s) } } let a = self.i; while !matches!(self.t(), Tk::Fim) && !matches!(self.t(), Tk::Op(o) if fins.contains(o)) { self.i += 1 } if a == self.i || matches!(self.t(), Tk::Fim) { bail!("esperava um nome de campo em {}", self.onde()) } Ok(self.c[self.k[a].1..self.k[self.i - 1].2].iter().collect::<String>().trim().to_string()) }
    fn expr(&mut self) -> R<Rc<X>> { self.pr += 1; if self.pr > 300 { bail!("o texto M está aninhado demais") } let r = self.expr2(); self.pr -= 1; r }
    fn expr2(&mut self) -> R<Rc<X>> {
        if self.pal("let") { let mut v = vec![]; loop { let n = self.id()?; if self.pal("as") { self.tipo()?; } self.quer("=")?; v.push((n, self.expr()?)); if !self.op(",") { break } } self.querp("in")?; return Ok(rx(X::Let(v, self.expr()?))) }
        if self.pal("if") { let c = self.expr()?; self.querp("then")?; let a = self.expr()?; self.querp("else")?; return Ok(rx(X::Se(c, a, self.expr()?))) }
        if self.pal("each") { return Ok(rx(X::Fun(Rc::new(vec!["_".into()]), 0, self.expr()?))) }
        if self.pal("error") { return Ok(rx(X::Erro(self.expr()?))) }
        if self.pal("try") { let a = self.expr()?; let b = if self.pal("otherwise") { Some(self.expr()?) } else { None }; return Ok(rx(X::Tenta(a, b))) }
        if self.eh_funcao() { self.quer("(")?; let mut ps = vec![]; let mut ob = 0; while !self.op(")") { let op = matches!(self.t(), Tk::Id(s) if s == "optional") && matches!(self.tn(1), Tk::Id(_)); if op { self.i += 1 } ps.push(self.id()?); if !op { ob = ps.len() } if self.pal("as") { self.tipo()?; } if !self.op(",") { self.quer(")")?; break } } if self.pal("as") { self.tipo()?; } self.quer("=>")?; return Ok(rx(X::Fun(Rc::new(ps), ob, self.expr()?))) }
        self.binario(0)
    }
    fn eh_funcao(&self) -> bool { if !matches!(self.t(), Tk::Op("(")) { return false } let mut p = 0; let mut j = self.i; loop { match &self.k[j].0 { Tk::Op("(") => p += 1, Tk::Op(")") => { p -= 1; if p == 0 { break } } Tk::Fim => return false, _ => {} } j += 1 } matches!(self.k[j + 1].0, Tk::Op("=>")) || matches!(self.k[j + 1].0, Tk::Pal("as")) && self.k[j + 1..].iter().take(6).any(|x| x.0 == Tk::Op("=>")) }
    fn binario(&mut self, n: usize) -> R<Rc<X>> {
        const N: [&[&str]; 6] = [&["??"], &["=", "<>"], &["<", ">", "<=", ">="], &["+", "-", "&"], &["*", "/"], &[]];
        // ordem: ?? < or < and < is/as < comparação < soma < produto
        match n { 1 | 2 => { let p = if n == 1 { "or" } else { "and" }; let mut a = self.binario(n + 1)?; while self.pal(p) { a = rx(X::Bin(if n == 1 { "or" } else { "and" }, a, self.binario(n + 1)?)) } return Ok(a) }
            3 => { let mut a = self.binario(4)?; loop { if self.pal("is") { a = rx(X::Eh(a, self.tipo()?)) } else if self.pal("as") { a = rx(X::Como(a, self.tipo()?)) } else { return Ok(a) } } } 8 => return self.unario(), _ => {} }
        let ops = N[if n == 0 { 0 } else { n - 3 }]; let mut a = self.binario(n + 1)?;
        while let Tk::Op(o) = self.t().clone() { if !ops.contains(&o) { break } self.i += 1; a = rx(X::Bin(o, a, self.binario(n + 1)?)) } Ok(a)
    }
    fn unario(&mut self) -> R<Rc<X>> { if self.op("-") { return Ok(rx(X::Neg(self.unario()?))) } if self.op("+") { return self.unario() } if self.pal("not") { return Ok(rx(X::Nao(self.unario()?))) } if self.pal("type") { return Ok(rx(X::V(M::Tipo(self.tipo()?.into())))) } let a = self.primario()?; if self.pal("meta") { self.unario()?; } Ok(a) }
    fn tipo(&mut self) -> R<String> { let nu = matches!(self.t(), Tk::Id(s) if s == "nullable"); if nu { self.i += 1; } let s = match self.t().clone() { Tk::Id(s) => { self.i += 1; if s == "function" && matches!(self.t(), Tk::Op("(")) { self.pula()?; if self.pal("as") { self.tipo()?; } } else if s == "table" && matches!(self.t(), Tk::Op("[")) { self.pula()? } s } Tk::Pal("null") => { self.i += 1; "null".into() } Tk::Pal("type") => { self.i += 1; "type".into() } Tk::Op("{") => { self.pula()?; "list".into() } Tk::Op("[") => { self.pula()?; "record".into() } _ => bail!("tipo não reconhecido em {}", self.onde()) }; Ok(tipo_nome(&s, nu)) }
    fn pula(&mut self) -> R<()> { let mut p = 0; loop { match self.t() { Tk::Op("(" | "[" | "{") => p += 1, Tk::Op(")" | "]" | "}") => p -= 1, Tk::Fim => bail!("falta fechar em {}", self.onde()), _ => {} } self.i += 1; if p == 0 { return Ok(()) } } }
    fn primario(&mut self) -> R<Rc<X>> {
        let mut a = match self.t().clone() {
            Tk::Num(n) => { self.i += 1; rx(X::V(M::N(n))) } Tk::Txt(s) => { self.i += 1; rx(X::V(M::T(s.as_str().into()))) } Tk::Pal("true") => { self.i += 1; rx(X::V(M::B(true))) } Tk::Pal("false") => { self.i += 1; rx(X::V(M::B(false))) } Tk::Pal("null") => { self.i += 1; rx(X::V(M::Nulo)) }
            Tk::Id(s) => { self.i += 1; rx(X::Id(s)) } Tk::Op("@") => { self.i += 1; rx(X::Id(self.id()?)) } Tk::Op("...") => { self.i += 1; rx(X::Erro(rx(X::V(M::T("valor não informado (...)".into()))))) }
            Tk::Op("(") => { self.i += 1; let e = self.expr()?; self.quer(")")?; e }
            Tk::Op("{") => { self.i += 1; let mut v = vec![]; while !self.op("}") { let a = self.expr()?; let b = if self.op("..") { Some(self.expr()?) } else { None }; v.push((a, b)); if !self.op(",") { self.quer("}")?; break } } rx(X::Lis(v)) }
            Tk::Op("[") => { let mut j = self.i + 1; let reg = loop { match &self.k[j].0 { Tk::Op("=") => break true, Tk::Op("]") => break j == self.i + 1, Tk::Op("[") | Tk::Fim => break false, _ => j += 1 } }; if reg { self.i += 1; let mut v = vec![]; while !self.op("]") { let n = self.nome(&["=", "]"])?; self.quer("=")?; v.push((n, self.expr()?)); if !self.op(",") { self.quer("]")?; break } } rx(X::Reg(v)) } else { rx(X::Id("_".into())) } }
            Tk::Pal(p @ ("if" | "let" | "each" | "try" | "error")) => bail!("ponha parênteses em volta de '{p}' em {}", self.onde()), _ => bail!("não esperava {}", self.onde()) };
        loop {
            if self.op("(") { let mut v = vec![]; while !self.op(")") { v.push(self.expr()?); if !self.op(",") { self.quer(")")?; break } } a = rx(X::Chama(a, v)) }
            else if self.op("{") { let i = self.expr()?; self.quer("}")?; let q = self.op("?"); a = rx(X::Item(a, i, q)) }
            else if self.op("[") { if self.op("[") { let mut v = vec![]; loop { v.push(self.nome(&["]"])?); self.quer("]")?; if !self.op(",") { break } self.quer("[")? } self.quer("]")?; let q = self.op("?"); a = rx(X::Proj(a, v, q)) } else { let n = self.nome(&["]"])?; self.quer("]")?; let q = self.op("?"); a = rx(X::Campo(a, n, q)) } }
            else { return Ok(a) } }
    }
}
fn tipo_nome(s: &str, nu: bool) -> String { let s = match s { "Int64.Type" | "Int32.Type" | "Int16.Type" | "Int8.Type" => "inteiro", "Currency.Type" | "Decimal.Type" => "moeda", "Percentage.Type" => "porcentagem", "Double.Type" | "Single.Type" => "number", "Text.Type" => "text", "Date.Type" => "date", "DateTime.Type" => "datetime", "Time.Type" => "time", "Logical.Type" => "logical", "Any.Type" => "any", x => x }; if nu { format!("?{s}") } else { s.into() } }
fn analisa(s: &str) -> Result<Rc<X>> { let (c, k) = fichas(s)?; let mut l = Le { c, k, i: 0, pr: 0 }; let e = l.expr()?; if !matches!(l.t(), Tk::Fim) { bail!("sobrou texto a partir de {}", l.onde()) } Ok(e) }

// ---------- valores ----------
#[derive(Clone, Debug)]
pub struct Tb { pub cols: Vec<String>, pub lin: Vec<Vec<M>>, pub tp: Vec<String> }
#[derive(Clone, Debug)]
pub enum M { Nulo, N(f64), D(f64, char), T(Arc<str>), B(bool), Li(Arc<Vec<M>>), Reg(Arc<Vec<(String, M)>>), Tab(Arc<Tb>), Fun(Rc<Vec<String>>, usize, Rc<X>, Rc<Esc>), Nat(&'static str, Arc<Vec<M>>), Tipo(Arc<str>), Bin(Arc<Value>), Erro(Arc<str>) }
#[derive(Debug)] enum Slot { Pend(Rc<X>), Feito(M), Andando }
#[derive(Debug, Default)] pub struct Esc { pai: Option<Rc<Esc>>, it: RefCell<HashMap<String, Slot>> }
fn txt(s: &str) -> M { M::T(s.into()) }
fn li(v: Vec<M>) -> M { M::Li(Arc::new(v)) }
fn tab(t: Tb) -> M { M::Tab(Arc::new(t)) }
fn data(a: i64, m: i64, d: i64) -> f64 { let (a, m) = (a + (m - 1).div_euclid(12), (m - 1).rem_euclid(12) + 1); fmt::serial(a, m, 1) + d as f64 - 1. }
fn dias_mes(a: i64, m: i64) -> i64 { (data(a, m + 1, 1) - data(a, m, 1)) as i64 }
fn data_txt(d: f64, k: char, f: &str) -> String { let p = if !f.is_empty() { f.replace('M', "m") } else { match k { 'd' => "dd/mm/yyyy".into(), 'h' => "hh:mm:ss".into(), 'u' => return { let s = (d.abs() * 86400.).round() as i64; format!("{}{}.{:02}:{:02}:{:02}", if d < 0. { "-" } else { "" }, s / 86400, s / 3600 % 24, s / 60 % 60, s % 60) }, _ => "dd/mm/yyyy hh:mm:ss".into() } }; fmt::formata(&V::N(d), &p).0.unwrap_or_default() }
impl M {
    fn t(&self) -> String { match self { M::Nulo => String::new(), M::N(_) | M::B(_) => texto(&self.v()), M::T(s) => s.to_string(), M::D(d, k) => data_txt(*d, *k, ""), M::Erro(e) => e.to_string(), M::Tipo(t) => t.to_string(), M::Li(_) => "[List]".into(), M::Reg(_) => "[Record]".into(), M::Tab(_) => "[Table]".into(), M::Bin(_) => "[Binary]".into(), _ => "[Function]".into() } }
    fn v(&self) -> V { match self { M::Nulo => V::Vazio, M::N(n) => if n.is_finite() { V::N(*n) } else { V::E(E::Num) }, M::D(n, _) => V::N(*n), M::B(b) => V::B(*b), M::Erro(_) => V::E(E::Valor), M::T(s) if s.is_empty() => V::Vazio, M::T(s) => V::T(s.clone()), x => V::T(x.t().as_str().into()) } }
    fn tipo(&self) -> &str { match self { M::Nulo => "null", M::N(_) => "number", M::D(_, 'd') => "date", M::D(_, 'h') => "time", M::D(_, 'u') => "duration", M::D(..) => "datetime", M::T(_) => "text", M::B(_) => "logical", M::Li(_) => "list", M::Reg(_) => "record", M::Tab(_) => "table", M::Tipo(_) => "type", M::Bin(_) => "binary", M::Erro(_) => "error", _ => "function" } }
}
fn cmp(a: &M, b: &M) -> Ordering { let o = |m: &M| match m { M::Nulo => 0, M::N(_) => 1, M::D(..) => 2, M::T(_) => 4, M::B(_) => 3, _ => 5 }; match (a, b) { (M::N(x) | M::D(x, _), M::N(y) | M::D(y, _)) if o(a) == o(b) => x.total_cmp(y), (M::T(x), M::T(y)) => x.cmp(y), (M::B(x), M::B(y)) => x.cmp(y), (M::Li(x), M::Li(y)) => x.iter().zip(y.iter()).map(|(p, q)| cmp(p, q)).find(|o| o.is_ne()).unwrap_or(x.len().cmp(&y.len())), (M::Reg(x), M::Reg(y)) => { if x.len() != y.len() { return x.len().cmp(&y.len()) } for (n, p) in x.iter() { match y.iter().find(|q| q.0 == *n) { Some(q) => { let r = cmp(p, &q.1); if r.is_ne() { return r } } None => return Ordering::Less } } Ordering::Equal } (M::Tab(x), M::Tab(y)) => if x.cols == y.cols && x.lin.len() == y.lin.len() && x.lin.iter().zip(&y.lin).all(|(p, q)| p.iter().zip(q).all(|(a, b)| cmp(a, b).is_eq())) { Ordering::Equal } else { Ordering::Less }, (M::Tipo(x), M::Tipo(y)) => x.cmp(y), (M::Nat(x, _), M::Nat(y, _)) => x.cmp(y), _ => o(a).cmp(&o(b)) } }
fn igual(a: &M, b: &M) -> bool { a.tipo() == b.tipo() && cmp(a, b).is_eq() }
fn chave(m: &M) -> String { match m { M::Nulo => "~".into(), M::N(n) => format!("n{}", n + 0.), M::D(n, k) => format!("{k}{n}"), M::T(s) => format!("t{s}"), M::B(b) => format!("b{b}"), M::Li(v) => format!("({})", v.iter().map(chave).collect::<Vec<_>>().join("\u{1}")), M::Reg(v) => format!("[{}]", v.iter().map(|x| format!("{}={}", x.0, chave(&x.1))).collect::<Vec<_>>().join("\u{1}")), x => x.t() } }
impl Tb {
    fn novo(cols: Vec<String>, lin: Vec<Vec<M>>) -> Tb { let q = cols.len(); let mut lin = lin; for l in &mut lin { l.resize(q, M::Nulo) } Tb { tp: vec!["any".into(); q], cols, lin } }
    fn c(&self, s: &str) -> Result<usize> { self.cols.iter().position(|c| c == s).ok_or_else(|| anyhow!("a coluna '{s}' não foi encontrada na tabela (há: {})", self.cols.iter().take(12).cloned().collect::<Vec<_>>().join(", "))) }
    fn reg(&self, i: usize) -> M { M::Reg(Arc::new(self.cols.iter().cloned().zip(self.lin[i].iter().cloned()).collect())) }
    fn escolhe(&self, v: &[usize]) -> Tb { Tb { cols: v.iter().map(|i| self.cols[*i].clone()).collect(), tp: v.iter().map(|i| self.tp[*i].clone()).collect(), lin: self.lin.iter().map(|l| v.iter().map(|i| l[*i].clone()).collect()).collect() } }
    fn com(&self, lin: Vec<Vec<M>>) -> Tb { Tb { cols: self.cols.clone(), tp: self.tp.clone(), lin } }
    fn junta(mut self, n: &str, tp: &str, v: Vec<M>) -> Result<Tb> { if self.cols.iter().any(|c| c == n) { bail!("já existe a coluna '{n}'") } self.cols.push(n.into()); self.tp.push(tp.into()); for (l, x) in self.lin.iter_mut().zip(v) { l.push(x) } Ok(self) }
    fn cab(mut self) -> Tb { if self.lin.is_empty() { return self } let l = self.lin.remove(0); let mut o: Vec<String> = vec![]; for (i, x) in l.iter().enumerate() { let b = if matches!(x, M::Nulo) { format!("Column{}", i + 1) } else { x.t() }; let mut n = b.clone(); let mut k = 1; while o.contains(&n) { n = format!("{b}_{k}"); k += 1 } o.push(n) } self.cols = o; self }
}
/// Tabela das consultas -> tabela da linguagem, com as colunas de data marcadas.
fn da_t(t: T) -> Tb { let k: Vec<Option<char>> = t.fmt.iter().map(|f| if !f.is_empty() && fmt::eh_data(f) { Some(match (f.contains('y') || f.contains("dd"), f.contains('h')) { (true, true) => 't', (false, true) => 'h', _ => 'd' }) } else { None }).collect(); let tp = k.iter().map(|k| match k { Some('d') => "date", Some('h') => "time", Some(_) => "datetime", None => "any" }.to_string()).collect(); Tb { tp, cols: t.cols, lin: t.lin.into_iter().map(|l| l.into_iter().enumerate().map(|(i, v)| match v { V::Vazio => M::Nulo, V::N(n) => k.get(i).copied().flatten().map_or(M::N(n), |k| M::D(n, k)), V::T(s) => M::T(s), V::B(b) => M::B(b), V::E(e) => M::Erro(e.pt().into()), x => txt(&texto(&x)) }).collect()).collect() } }
fn para_t(m: M) -> Result<T> { let t = match m { M::Tab(t) => Arc::unwrap_or_clone(t), M::Li(v) => Tb::novo(vec!["List".into()], v.iter().map(|x| vec![x.clone()]).collect()), M::Reg(r) => Tb::novo(vec!["Name".into(), "Value".into()], r.iter().map(|(n, x)| vec![txt(n), x.clone()]).collect()), M::Erro(e) => bail!("{e}"), M::Fun(..) | M::Nat(..) => bail!("o resultado é uma função, não uma tabela"), x => Tb::novo(vec!["Valor".into()], vec![vec![x]]) };
    let f = (0..t.cols.len()).map(|c| match t.tp[c].trim_start_matches('?') { "moeda" => "R$ #,##0.00".to_string(), "porcentagem" => "0.00%".into(), "inteiro" => "0".into(), _ => match t.lin.iter().take(200).find_map(|l| if matches!(l[c], M::Nulo) { None } else { Some(&l[c]) }) { Some(M::D(_, 'd')) => "dd/mm/yyyy".into(), Some(M::D(_, 'h')) => "hh:mm:ss".into(), Some(M::D(_, 'u')) => "[h]:mm:ss".into(), Some(M::D(..)) => "dd/mm/yyyy hh:mm".into(), _ => String::new() } }).collect();
    let mut o = T { cols: t.cols, lin: t.lin.into_iter().map(|l| l.iter().map(M::v).collect()).collect(), fmt: f }; let mut u: Vec<String> = vec![]; for c in &o.cols { let mut n = if c.trim().is_empty() { "Coluna".to_string() } else { c.clone() }; let b = n.clone(); let mut k = 1; while u.iter().any(|x| x.to_lowercase() == n.to_lowercase()) { n = format!("{b}.{k}"); k += 1 } u.push(n) } o.cols = u; Ok(o) }

// ---------- avaliação ----------
struct Av<'a> { l: &'a Livro, base: &'a Value, pr: usize, novo: bool, passos: Cell<u64>, fundo: Cell<usize>, ini: std::time::Instant }
fn lg(m: &M) -> Result<bool> { match m { M::B(b) => Ok(*b), x => bail!("esperava verdadeiro ou falso e veio {}", x.tipo()) } }
fn nu(m: &M) -> Result<f64> { match m { M::N(n) => Ok(*n), M::D(n, _) => Ok(*n), x => bail!("não dá para converter {} em número", x.tipo()) } }
fn tt(m: &M) -> Result<Arc<str>> { match m { M::T(s) => Ok(s.clone()), x => bail!("esperava texto e veio {}", x.tipo()) } }
fn lista(m: &M) -> Result<Arc<Vec<M>>> { match m { M::Li(v) => Ok(v.clone()), x => bail!("esperava uma lista e veio {}", x.tipo()) } }
fn tabela(m: &M) -> Result<Arc<Tb>> { match m { M::Tab(v) => Ok(v.clone()), x => bail!("esperava uma tabela e veio {}", x.tipo()) } }
fn registro(m: &M) -> Result<Arc<Vec<(String, M)>>> { match m { M::Reg(v) => Ok(v.clone()), x => bail!("esperava um registro e veio {}", x.tipo()) } }
fn nomes(m: &M) -> Result<Vec<String>> { match m { M::T(s) => Ok(vec![s.to_string()]), M::Li(v) => v.iter().map(|x| Ok(tt(x)?.to_string())).collect(), x => bail!("esperava um nome ou uma lista de nomes e veio {}", x.tipo()) } }
/// {{"a", x}, {"b", y}} ou {"a", x} -> pares.
fn pares(m: &M) -> Result<Vec<Vec<M>>> { let v = lista(m)?; if v.is_empty() { return Ok(vec![]) } if matches!(v[0], M::Li(_)) { v.iter().map(|x| Ok(lista(x)?.to_vec())).collect() } else { Ok(vec![v.to_vec()]) } }
fn converte(m: &M, tp: &str, us: bool) -> Result<M> {
    let tp = tp.trim_start_matches('?'); if matches!(m, M::Nulo | M::Erro(_)) { return Ok(m.clone()) } let nao = || anyhow!("não dá para converter '{}' em {}", m.t(), match tp { "number" | "inteiro" | "moeda" | "porcentagem" => "número", "date" => "data", "datetime" => "data e hora", "logical" => "verdadeiro/falso", "time" => "hora", _ => tp });
    let dt = || -> Result<f64> { match m { M::D(d, _) | M::N(d) => Ok(*d), M::T(s) => { let s = s.trim(); if us { let p: Vec<&str> = s.splitn(2, ' ').collect(); let q: Vec<i64> = p[0].split(['/', '-']).filter_map(|x| x.parse().ok()).collect(); if q.len() == 3 && q[0] <= 12 && q[1] <= 31 { let h = p.get(1).and_then(|h| fmt::data_txt(h)).map_or(0., |x| x.0.fract()); return Ok(data(if q[2] < 100 { q[2] + 2000 } else { q[2] }, q[0], q[1]) + h) } } let s = s.trim_end_matches('Z').replace('T', " "); fmt::data_txt(s.split('.').next().unwrap_or(&s)).map(|x| x.0).ok_or_else(nao) } _ => Err(nao()) } };
    Ok(match tp { "any" | "anynonnull" => m.clone(), "text" => match m { M::Li(_) | M::Reg(_) | M::Tab(_) | M::Fun(..) | M::Nat(..) | M::Bin(_) => return Err(nao()), M::B(b) => txt(if *b { "true" } else { "false" }), x => txt(&x.t()) },
        "number" | "inteiro" | "moeda" | "porcentagem" => { let n = match m { M::N(n) | M::D(n, _) => *n, M::B(b) => *b as i32 as f64, M::T(s) => { let s = s.trim(); if us { s.replace(',', "").trim_start_matches('$').parse().ok() } else { fmt::entrada_num(s) }.ok_or_else(nao)? } _ => return Err(nao()) }; M::N(match tp { "inteiro" => par(n), "moeda" => par(n * 1e4) / 1e4, _ => n }) }
        "date" => M::D(dt()?.floor(), 'd'), "datetime" | "datetimezone" => M::D(dt()?, 't'), "time" => M::D(match m { M::T(s) => fmt::data_txt(s).ok_or_else(nao)?.0, _ => dt()? }.rem_euclid(1.), 'h'), "duration" => M::D(match m { M::T(s) => { let (d, h) = s.split_once('.').filter(|x| x.1.contains(':')).unwrap_or(("0", s)); let q: Vec<f64> = h.split(':').filter_map(|x| x.parse().ok()).collect(); if q.len() < 2 { return Err(nao()) } d.parse::<f64>().map_err(|_| nao())? + q[0] / 24. + q[1] / 1440. + q.get(2).unwrap_or(&0.) / 86400. } _ => dt()? }, 'u'),
        "logical" => match m { M::B(_) => m.clone(), M::N(n) => M::B(*n != 0.), M::T(s) => match s.trim().to_lowercase().as_str() { "true" | "verdadeiro" => M::B(true), "false" | "falso" => M::B(false), _ => return Err(nao()) }, _ => return Err(nao()) }, _ => m.clone() })
}
/// Arredonda com empate para o par, como o Number.Round.
fn par(n: f64) -> f64 { n.round_ties_even() }
fn eh(m: &M, tp: &str) -> bool { let (nl, tp) = tp.strip_prefix('?').map_or((false, tp), |t| (true, t)); if matches!(m, M::Nulo) { return nl || matches!(tp, "any" | "null") } match tp { "any" | "anynonnull" => true, "inteiro" | "moeda" | "porcentagem" => matches!(m, M::N(_)), t => m.tipo() == t } }
fn do_json(v: &Value) -> M { match v { Value::Null => M::Nulo, Value::Bool(b) => M::B(*b), Value::Number(n) => M::N(n.as_f64().unwrap_or(0.)), Value::String(s) => txt(s), Value::Array(a) => li(a.iter().map(do_json).collect()), Value::Object(o) => M::Reg(Arc::new(o.iter().map(|(k, x)| (k.clone(), do_json(x))).collect())) } }
fn em_json(m: &M) -> Value { match m { M::Nulo => Value::Null, M::B(b) => json!(b), M::N(n) => if n.fract() == 0. && n.abs() < 9e15 { json!(*n as i64) } else { json!(n) }, M::Li(v) => json!(v.iter().map(em_json).collect::<Vec<_>>()), M::Reg(v) => Value::Object(v.iter().map(|(k, x)| (k.clone(), em_json(x))).collect()), M::Tab(t) => json!((0..t.lin.len()).map(|i| em_json(&t.reg(i))).collect::<Vec<_>>()), M::D(d, k) => json!(data_txt(*d, *k, match k { 'd' => "yyyy-mm-dd", 'h' => "hh:mm:ss", 'u' => "", _ => "yyyy-mm-ddThh:mm:ss" })), x => json!(x.t()) } }
fn cs(s: &str) -> Vec<char> { s.chars().collect() }
fn st(c: &[char]) -> M { M::T(c.iter().collect::<String>().as_str().into()) }

impl<'a> Av<'a> {
    fn ev(&self, x: &Rc<X>, e: &Rc<Esc>) -> Result<M> {
        self.passos.set(self.passos.get() + 1); if self.passos.get() % 4096 == 0 && self.ini.elapsed().as_secs() > 60 { bail!("a consulta M passou de 60 segundos") } if self.fundo.get() > 220 { bail!("chamadas aninhadas demais na consulta M") }
        self.fundo.set(self.fundo.get() + 1); let r = self.ev2(x, e); self.fundo.set(self.fundo.get() - 1); r }
    fn ev2(&self, x: &Rc<X>, e: &Rc<Esc>) -> Result<M> { Ok(match &**x {
        X::V(m) => m.clone(), X::Id(s) => return self.nome(s, e),
        X::Let(v, r) => { let n = Rc::new(Esc { pai: Some(e.clone()), it: RefCell::new(v.iter().map(|(n, x)| (n.clone(), Slot::Pend(x.clone()))).collect()) }); let r = self.ev(r, &n); solta(&n, &r); r? }
        X::Se(c, a, b) => if lg(&self.ev(c, e)?)? { self.ev(a, e)? } else { self.ev(b, e)? }, X::Fun(p, o, c) => M::Fun(p.clone(), *o, c.clone(), e.clone()),
        X::Bin("and", a, b) => match self.ev(a, e)? { M::B(false) => M::B(false), M::Nulo => match self.ev(b, e)? { M::B(false) => M::B(false), _ => M::Nulo }, x => { lg(&x)?; self.ev(b, e)? } }, X::Bin("or", a, b) => match self.ev(a, e)? { M::B(true) => M::B(true), M::Nulo => match self.ev(b, e)? { M::B(true) => M::B(true), _ => M::Nulo }, x => { lg(&x)?; self.ev(b, e)? } },
        X::Bin("??", a, b) => match self.ev(a, e)? { M::Nulo => self.ev(b, e)?, x => x }, X::Bin(o, a, b) => conta(o, self.ev(a, e)?, self.ev(b, e)?)?,
        X::Neg(a) => match self.ev(a, e)? { M::N(n) => M::N(-n), M::D(n, 'u') => M::D(-n, 'u'), M::Nulo => M::Nulo, x => bail!("não dá para trocar o sinal de {}", x.tipo()) }, X::Nao(a) => match self.ev(a, e)? { M::Nulo => M::Nulo, x => M::B(!lg(&x)?) },
        X::Chama(f, a) => { let f = if let X::Id(n) = &**f { self.nome(n, e)? } else { self.ev(f, e)? }; let a = a.iter().map(|x| self.ev(x, e)).collect::<Result<Vec<_>>>()?; self.chama(&f, a)? }
        X::Campo(a, n, q) => campo(&self.ev(a, e)?, n, *q)?, X::Proj(a, v, q) => match self.ev(a, e)? { M::Tab(t) => { let mut o = vec![]; for n in v { match t.c(n) { Ok(i) => o.push(i), Err(_) if *q => {} Err(e) => return Err(e) } } tab(t.escolhe(&o)) } r => { let r = registro(&r)?; M::Reg(Arc::new(v.iter().filter_map(|n| match r.iter().find(|x| x.0 == *n) { Some(x) => Some(Ok(x.clone())), None if *q => Some(Ok((n.clone(), M::Nulo))), None => Some(Err(anyhow!("o campo '{n}' não existe no registro"))) }).collect::<Result<_>>()?)) } },
        X::Item(a, i, q) => { let (a, i) = (self.ev(a, e)?, self.ev(i, e)?); match (&a, &i) { (M::Li(v), M::N(n)) => match v.get(*n as usize).filter(|_| *n >= 0.) { Some(x) => x.clone(), None if *q => M::Nulo, None => bail!("a lista não tem o item {n}") }, (M::Tab(t), M::N(n)) => if *n >= 0. && (*n as usize) < t.lin.len() { t.reg(*n as usize) } else if *q { M::Nulo } else { bail!("a tabela não tem a linha {n}") }, (M::Tab(t), M::Reg(r)) => { let cs = r.iter().map(|x| Ok((t.c(&x.0)?, &x.1))).collect::<Result<Vec<_>>>()?; let v: Vec<usize> = (0..t.lin.len()).filter(|i| cs.iter().all(|(c, x)| igual(&t.lin[*i][*c], x))).collect(); match v.len() { 1 => t.reg(v[0]), 0 if *q => M::Nulo, 0 => bail!("nenhuma linha da tabela atende à chave {}", r.iter().map(|x| format!("{}={}", x.0, x.1.t())).collect::<Vec<_>>().join(", ")), _ => bail!("a chave achou mais de uma linha na tabela") } } _ => bail!("não dá para pegar um item de {}", a.tipo()) } }
        X::Reg(v) => { let n = Rc::new(Esc { pai: Some(e.clone()), it: RefCell::new(v.iter().map(|(n, x)| (n.clone(), Slot::Pend(x.clone()))).collect()) }); let r = v.iter().map(|(k, _)| Ok((k.clone(), self.nome(k, &n)?))).collect::<Result<Vec<_>>>(); let r = r.map(|r| M::Reg(Arc::new(r))); solta(&n, &r); r? }
        X::Lis(v) => { let mut o = vec![]; for (a, b) in v { let a = self.ev(a, e)?; match b { None => o.push(a), Some(b) => match (a, self.ev(b, e)?) { (M::N(a), M::N(b)) => { if b - a > 2e6 { bail!("a lista passa de dois milhões de itens") } let mut x = a; while x <= b { o.push(M::N(x)); x += 1. } } (M::T(a), M::T(b)) if a.chars().count() == 1 && b.chars().count() == 1 => for c in a.chars().next().unwrap()..=b.chars().next().unwrap() { o.push(txt(&c.to_string())) }, _ => bail!("a faixa {{a..b}} aceita números ou letras") } } } li(o) }
        X::Tenta(a, b) => { let r = match self.ev(a, e) { Ok(M::Erro(m)) => Err(anyhow!("{m}")), r => r }; match (r, b) { (Ok(x), Some(_)) => x, (Err(_), Some(b)) => self.ev(b, e)?, (Ok(x), None) => M::Reg(Arc::new(vec![("HasError".into(), M::B(false)), ("Value".into(), x)])), (Err(m), None) => M::Reg(Arc::new(vec![("HasError".into(), M::B(true)), ("Error".into(), M::Reg(Arc::new(vec![("Reason".into(), txt("Expression.Error")), ("Message".into(), txt(&m.to_string())), ("Detail".into(), M::Nulo)])))])) } }
        X::Erro(a) => match self.ev(a, e)? { M::Reg(r) => bail!("{}", r.iter().find(|x| x.0 == "Message").map(|x| x.1.t()).unwrap_or_else(|| "erro na consulta".into())), x => bail!("{}", x.t()) },
        X::Eh(a, t) => M::B(eh(&self.ev(a, e)?, t)), X::Como(a, t) => { let v = self.ev(a, e)?; if !eh(&v, t) { bail!("o valor é {} e deveria ser {t}", v.tipo()) } v } }) }
    fn nome(&self, s: &str, e: &Rc<Esc>) -> Result<M> {
        let mut p = Some(e); while let Some(q) = p { let est = q.it.borrow_mut().get_mut(s).map(|x| match x { Slot::Feito(m) => Ok(m.clone()), Slot::Andando => Err(None), Slot::Pend(_) => { let Slot::Pend(k) = std::mem::replace(x, Slot::Andando) else { unreachable!() }; Err(Some(k)) } });
            match est { Some(Ok(m)) => return Ok(m), Some(Err(None)) => bail!("'{s}' depende dele mesmo"), Some(Err(Some(k))) => { let r = self.ev(&k, q); q.it.borrow_mut().insert(s.into(), match &r { Ok(m) => Slot::Feito(m.clone()), Err(_) => Slot::Pend(k) }); return r.map_err(|e| if e.to_string().starts_with("em '") || s == "_" { e } else { anyhow!("em '{s}': {e}") }) } None => p = q.pai.as_ref() } }
        if let Some(m) = constante(s) { return Ok(m) } if let Some(f) = FUNCOES.iter().find(|f| **f == s) { return Ok(M::Nat(f, Default::default())) }
        if self.pr < 12 { if let Ok(q) = consulta::acha(self.l, s) { return Ok(tab(da_t(consulta::resolve(self.l, &q, None, self.pr + 1, self.novo)?))) } }
        if s == "_" { bail!("[coluna] só funciona dentro de 'each'") } if s.contains('.') { bail!("a função M '{s}' não está disponível") } bail!("não existe '{s}' nesta consulta nem na pasta") }
    fn chama(&self, f: &M, a: Vec<M>) -> Result<M> { match f { M::Fun(p, ob, c, e) => { if a.len() < *ob || a.len() > p.len() { bail!("a função recebe {} argumento(s) e vieram {}", p.len(), a.len()) } let mut it = HashMap::new(); let mut a = a.into_iter(); for n in p.iter() { it.insert(n.clone(), Slot::Feito(a.next().unwrap_or(M::Nulo))); } self.ev(c, &Rc::new(Esc { pai: Some(e.clone()), it: RefCell::new(it) })) }
        M::Nat(n, pre) => self.nat(n, pre.iter().cloned().chain(a).collect()).map_err(|e| if n.starts_with('§') || e.to_string().starts_with("em '") { e } else { anyhow!("{n}: {e}") }), x => bail!("{} não é uma função", x.tipo()) } }
    fn c1(&self, f: &M, x: &M) -> Result<M> { self.chama(f, vec![x.clone()]) }
}
/// Desfaz o laço entre um escopo e as funções guardadas nele, quando o resultado não precisa mais dele.
fn solta(e: &Rc<Esc>, r: &Result<M>) { fn tem(m: &M, p: usize) -> bool { match m { M::Fun(..) => true, M::Nat(_, v) | M::Li(v) => p > 3 || v.iter().take(50).any(|x| tem(x, p + 1)), M::Reg(v) => v.iter().any(|x| tem(&x.1, p + 1)), M::Tab(t) => t.lin.iter().take(20).any(|l| l.iter().any(|x| matches!(x, M::Fun(..)))), _ => false } } if r.as_ref().map_or(true, |m| !tem(m, 0)) && Rc::strong_count(e) > 1 { e.it.borrow_mut().clear() } }
fn campo(a: &M, n: &str, q: bool) -> Result<M> { match a { M::Reg(r) => match r.iter().find(|x| x.0 == n) { Some(x) => match &x.1 { M::Erro(e) => bail!("{e}"), v => Ok(v.clone()) }, None if q => Ok(M::Nulo), None => bail!("o campo '{n}' não foi encontrado no registro") }, M::Tab(t) => match t.c(n) { Ok(i) => Ok(li(t.lin.iter().map(|l| l[i].clone()).collect())), Err(_) if q => Ok(M::Nulo), Err(e) => Err(e) }, M::Nulo if q => Ok(M::Nulo), x => bail!("não dá para pegar o campo '{n}' de {}", x.tipo()) } }
fn conta(o: &str, a: M, b: M) -> Result<M> {
    match o { "=" => return Ok(M::B(igual(&a, &b))), "<>" => return Ok(M::B(!igual(&a, &b))), "<" | ">" | "<=" | ">=" => { if matches!(a, M::Nulo) || matches!(b, M::Nulo) { return Ok(M::Nulo) } if a.tipo() != b.tipo() || !matches!(a, M::N(_) | M::T(_) | M::D(..) | M::B(_)) { bail!("não dá para comparar {} com {}", a.tipo(), b.tipo()) } let c = cmp(&a, &b); return Ok(M::B(match o { "<" => c.is_lt(), ">" => c.is_gt(), "<=" => c.is_le(), _ => c.is_ge() })) } _ => {} }
    Ok(match (o, a, b) { ("&", M::Li(a), M::Li(b)) => li(a.iter().chain(b.iter()).cloned().collect()), ("&", M::Reg(a), M::Reg(b)) => { let mut o = a.to_vec(); for (n, x) in b.iter() { match o.iter_mut().find(|q| q.0 == *n) { Some(q) => q.1 = x.clone(), None => o.push((n.clone(), x.clone())) } } M::Reg(Arc::new(o)) } ("&", M::Tab(a), M::Tab(b)) => tab(empilha(&[a, b])), ("&", M::D(d, 'd'), M::D(h, 'h')) => M::D(d + h, 't'),
        (_, M::Nulo, _) | (_, _, M::Nulo) => M::Nulo, ("&", M::T(a), M::T(b)) => txt(&format!("{a}{b}")), ("&", a, b) => bail!("o & junta textos: converta com Text.From ({} & {})", a.tipo(), b.tipo()),
        ("+", M::N(a), M::N(b)) => M::N(a + b), ("-", M::N(a), M::N(b)) => M::N(a - b), ("*", M::N(a), M::N(b)) => M::N(a * b), ("/", M::N(a), M::N(b)) => M::N(a / b), ("+", M::D(a, 'u'), M::D(b, k)) | ("+", M::D(a, k), M::D(b, 'u')) => M::D(a + b, if k == 'd' && (a + b).fract() != 0. { 't' } else { k }), ("-", M::D(a, k), M::D(b, 'u')) => M::D(a - b, k), ("-", M::D(a, _), M::D(b, _)) => M::D(a - b, 'u'), ("*", M::D(a, 'u'), M::N(b)) | ("*", M::N(b), M::D(a, 'u')) => M::D(a * b, 'u'), ("/", M::D(a, 'u'), M::N(b)) => M::D(a / b, 'u'), ("/", M::D(a, 'u'), M::D(b, 'u')) => M::N(a / b),
        (o, a, b) => bail!("não dá para fazer {} {o} {}", a.tipo(), b.tipo()) })
}
fn empilha(v: &[Arc<Tb>]) -> Tb { let mut o = Tb::novo(vec![], vec![]); for t in v { let ix: Vec<usize> = t.cols.iter().enumerate().map(|(i, c)| o.cols.iter().position(|x| x == c).unwrap_or_else(|| { o.cols.push(c.clone()); o.tp.push(t.tp[i].clone()); o.cols.len() - 1 })).collect(); let q = o.cols.len(); for l in &mut o.lin { l.resize(q, M::Nulo) } for l in &t.lin { let mut n = vec![M::Nulo; q]; for (i, x) in ix.iter().zip(l) { n[*i] = x.clone() } o.lin.push(n) } } o }
fn constante(s: &str) -> Option<M> { Some(match s { "Order.Ascending" | "Occurrence.First" | "JoinKind.Inner" | "Day.Sunday" | "ExtraValues.List" | "MissingField.Error" | "RoundingMode.Up" | "GroupKind.Local" | "QuoteStyle.None" | "JoinSide.Left" => M::N(0.), "Order.Descending" | "Occurrence.Last" | "JoinKind.LeftOuter" | "Day.Monday" | "ExtraValues.Error" | "MissingField.Ignore" | "RoundingMode.Down" | "GroupKind.Global" | "QuoteStyle.Csv" | "JoinSide.Right" => M::N(1.), "Occurrence.All" | "JoinKind.RightOuter" | "Day.Tuesday" | "ExtraValues.Ignore" | "MissingField.UseNull" | "RoundingMode.AwayFromZero" => M::N(2.), "JoinKind.FullOuter" | "Day.Wednesday" | "RoundingMode.TowardZero" => M::N(3.), "JoinKind.LeftAnti" | "Day.Thursday" | "RoundingMode.ToEven" => M::N(4.), "JoinKind.RightAnti" | "Day.Friday" => M::N(5.), "Day.Saturday" => M::N(6.), "Number.PI" => M::N(std::f64::consts::PI), "Number.E" => M::N(std::f64::consts::E), "Number.NaN" | "#nan" => M::N(f64::NAN), "Number.PositiveInfinity" | "#infinity" => M::N(f64::INFINITY), "Number.NegativeInfinity" => M::N(f64::NEG_INFINITY), "TextEncoding.Utf8" => M::N(65001.), "TextEncoding.Windows" => M::N(1252.), "TextEncoding.Unicode" | "TextEncoding.Utf16" => M::N(1200.), x if x.ends_with(".Type") => M::Tipo(tipo_nome(x, false).into()), _ => return None }) }
pub(super) fn avalia(l: &Livro, s: &str, base: &Value, pr: usize, novo: bool) -> Result<T> { pilha(|| avalia_ja(l, s, base, pr, novo)) }
/// Roda numa pilha grande: uma função que chama a si mesma sem fim vira erro, não derruba o programa.
pub(super) fn pilha<R>(f: impl FnOnce() -> Result<R>) -> Result<R> {
    struct Passa<T>(T);
    // SAFETY: quem chama fica parado no `join` até a outra terminar; nunca há dois acessos ao mesmo tempo.
    unsafe impl<T> Send for Passa<T> {}
    let p = Passa(f); let r = std::thread::scope(|s| { let h = std::thread::Builder::new().stack_size(512 << 20).spawn_scoped(s, move || { let p = p; Passa((p.0)()) }); match h { Ok(h) => h.join().unwrap_or_else(|_| Passa(Err(anyhow!("o cálculo falhou por dentro")))), Err(e) => Passa(Err(anyhow!("sem memória para o cálculo: {e}"))) } }); r.0 }
fn avalia_ja(l: &Livro, s: &str, base: &Value, pr: usize, novo: bool) -> Result<T> { let x = analisa(s)?; let a = Av { l, base, pr, novo, passos: Cell::new(0), fundo: Cell::new(0), ini: std::time::Instant::now() }; let e = Rc::new(Esc::default()); para_t(a.ev(&x, &e)?) }
/// Nomes dos passos do `let` de fora, para mostrar no editor.
pub(super) fn etapas(s: &str) -> Result<Vec<String>> { pilha(|| Ok(match &*analisa(s)? { X::Let(v, _) => v.iter().map(|x| x.0.clone()).collect(), _ => vec![] })) }
/// O mesmo texto, parando num passo do `let` de fora.
pub(super) fn ate(s: &str, n: &str) -> Result<String> { let (c, k) = fichas(s)?; let mut p = 0; let mut u = None; for (i, x) in k.iter().enumerate() { match &x.0 { Tk::Pal("let") => p += 1, Tk::Pal("in") => { p -= 1; if p == 0 { u = Some(i) } } _ => {} } } let u = u.ok_or_else(|| anyhow!("o texto não tem passos"))?; if !etapas(s)?.iter().any(|x| x == n) { bail!("o passo '{n}' não existe") } Ok(format!("{} #\"{}\"", c[..k[u].2].iter().collect::<String>(), n.replace('"', "\"\""))) }
/// Endereços que o texto lê, para a pessoa autorizar.
pub(super) fn origens(s: &str) -> String { const F: [&str; 14] = ["File.Contents", "Folder.Files", "Folder.Contents", "Web.Contents", "Web.Page", "Web.BrowserContents", "OData.Feed", "Odbc.Query", "Odbc.DataSource", "Access.Database", "Sql.Database", "Json.Document", "Csv.Document", "Excel.Workbook"]; let Ok((_, k)) = fichas(s) else { return String::new() }; let mut o: Vec<String> = vec![]; for (i, x) in k.iter().enumerate() { if let Tk::Id(n) = &x.0 { if !F.contains(&n.as_str()) { continue } let d = match k.get(i + 2).map(|x| &x.0) { Some(Tk::Txt(t)) => consulta::sem_segredo(t), _ if F[..11].contains(&n.as_str()) => format!("{n} com endereço calculado"), _ => continue }; if !o.contains(&d) { o.push(d) } } } o.join("; ") }
include!("lingua_m_f.rs");
#[cfg(test)] mod prova { use super::*;
    fn r(s: &str) -> String { match avalia(&Livro::novo(), s, &Value::Null, 0, false) { Ok(t) => format!("{}|{}", t.cols.join(","), t.lin.iter().map(|l| l.iter().map(texto).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join("|")), Err(e) => format!("!{e}") } }
    #[test] fn linguagem_m() {
        assert_eq!(r("let a = 2, b = a * 3 + 1 in b"), "Valor|7"); assert_eq!(r("1 + 2 * 3 = 7 and not false"), "Valor|VERDADEIRO");
        assert_eq!(r("let f = (n) => if n <= 1 then 1 else n * @f(n - 1) in f(10)"), "Valor|3628800");
        assert_eq!(r("let f = (n as number, optional m as nullable number) as number => n + (m ?? 5) in {f(1), f(1, 2)}"), "List|6|3");
        assert_eq!(r("try 1 + \"a\" otherwise \"ruim\""), "Valor|ruim"); assert!(r("let a = b, b = a in a").contains("depende dele mesmo")); assert!(r("let a = in 2").starts_with('!'));
        let t = "let T = #table({\"Nome\", \"Valor Total\"}, {{\"Ana\", 10}, {\"Bia\", 25}, {\"Ana\", 5}})";
        assert_eq!(r(&format!("{t}, F = Table.SelectRows(T, each [Valor Total] > 7), A = Table.AddColumn(F, \"Dobro\", each [Valor Total] * 2, type number) in A")), "Nome,Valor Total,Dobro|Ana,10,20|Bia,25,50");
        assert_eq!(r(&format!("{t}, G = Table.Group(T, {{\"Nome\"}}, {{{{\"Soma\", each List.Sum([Valor Total]), type number}}, {{\"Q\", each Table.RowCount(_)}}}}) in Table.Sort(G, {{{{\"Soma\", Order.Descending}}}})")), "Nome,Soma,Q|Bia,25,1|Ana,15,2");
        assert_eq!(r(&format!("{t}, P = Table.Pivot(Table.AddIndexColumn(T, \"i\"), List.Distinct(T[Nome]), \"Nome\", \"Valor Total\", List.Sum) in P")), "i,Ana,Bia|0,10,|1,,25|2,5,");
        assert_eq!(r(&format!("{t}, U = #table({{\"N\", \"Cidade\"}}, {{{{\"Ana\", \"Recife\"}}}}), J = Table.NestedJoin(T, \"Nome\", U, \"N\", \"u\", JoinKind.LeftOuter) in Table.ExpandTableColumn(J, \"u\", {{\"Cidade\"}})")), "Nome,Valor Total,Cidade|Ana,10,Recife|Bia,25,|Ana,5,Recife");
        assert_eq!(r("let T = #table({\"a\"}, {{\"x;y\"}, {\"z\"}}) in Table.SplitColumn(T, \"a\", Splitter.SplitTextByDelimiter(\";\"), {\"a.1\", \"a.2\"})"), "a.1,a.2|x,y|z,");
        assert_eq!(r("Date.ToText(Date.EndOfMonth(#date(2024, 2, 5)), \"dd/MM/yyyy\")"), "Valor|29/02/2024"); assert_eq!(r("Duration.Days(#date(2024, 3, 1) - #date(2024, 2, 1))"), "Valor|29");
        assert_eq!(r("List.Accumulate({1..5}, 0, (s, x) => s + x)"), "Valor|15"); assert_eq!(r("List.Generate(() => 1, each _ < 20, each _ * 3)"), "List|1|3|9"); assert_eq!(r("Text.Combine(List.Transform({\"a\", \"b\"}, Text.Upper), \"-\")"), "Valor|A-B");
        assert_eq!(r("[a = 1, b = a + 1][b]"), "Valor|2"); assert_eq!(r("Json.Document(\"{\"\"x\"\":[1,2]}\")[x]"), "List|1|2");
        assert_eq!(r("Table.TransformColumnTypes(#table({\"d\", \"n\"}, {{\"31/12/2023\", \"1,5\"}}), {{\"d\", type date}, {\"n\", type number}})").split('|').nth(1).unwrap().split(',').next_back(), Some("5"));
        assert_eq!(etapas(t.to_string().as_str()).unwrap_or_default().len(), 0); assert_eq!(etapas(&format!("{t}, B = T in B")).unwrap(), ["T", "B"]); assert!(ate(&format!("{t}, B = T in B"), "T").unwrap().ends_with("in #\"T\""));
        assert_eq!(origens("let a = File.Contents(\"C:\\x.csv\"), b = Web.Contents(u) in a"), "C:\\x.csv; Web.Contents com endereço calculado"); for f in FUNCOES { assert!(!f.is_empty()) }
    } }
