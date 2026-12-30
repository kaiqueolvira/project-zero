//! Leitor da linguagem M: texto → árvore. Nada é executado aqui.
use super::valor::{Ty, E, R};
use std::rc::Rc;

pub type Nome = Rc<str>;
#[derive(Debug)]
pub enum X {
    Nulo, Log(bool), Num(f64), Txt(Nome), Id(Nome), Let(Vec<(Nome, Rc<X>)>, Rc<X>), Se(Rc<X>, Rc<X>, Rc<X>),
    Fun(Rc<Assin>, Rc<X>), Cham(Rc<X>, Vec<Rc<X>>), Lista(Vec<(Rc<X>, Option<Rc<X>>)>), Reg(Vec<(Nome, Rc<X>)>),
    Campo(Rc<X>, Nome, bool), Proj(Rc<X>, Vec<Nome>, bool), Item(Rc<X>, Rc<X>, bool), Bin(&'static str, Rc<X>, Rc<X>), Un(&'static str, Rc<X>),
    Tenta(Rc<X>, Option<Rc<X>>, bool), Erro(Rc<X>), E(Rc<X>, Rc<Tx>), Como(Rc<X>, Rc<Tx>), Tipo(Rc<Tx>), Falta,
    /// Valor de um campo ou etapa que cita o próprio nome: ali o nome é o de fora (`[Fonte = Fonte]`). Com `@` é o próprio.
    Fora(Nome, Rc<X>),
}
/// Parâmetros de uma função: (nome, tipo, opcional).
#[derive(Debug)]
pub struct Assin { pub ps: Vec<(Nome, Option<Rc<Tx>>, bool)>, pub ret: Option<Rc<Tx>>, pub cada: bool }
/// Tipo escrito no código; `Expr` é um tipo que vem de um valor (Int64.Type).
#[derive(Debug)]
pub enum Tx { Fixo(Ty), Nulavel(Rc<Tx>), Lista(Rc<Tx>), Reg(Vec<(Nome, Rc<Tx>, bool)>, bool), Tab(Vec<(Nome, Rc<Tx>, bool)>, Option<Rc<X>>), Fun(Vec<(Nome, Rc<Tx>, bool)>, Rc<Tx>), Expr(Rc<X>) }
#[derive(Clone, Debug, PartialEq)]
enum T { Num(f64), Txt(String), Id(String), Asp(String), Op(&'static str), Outro(char), Fim }
struct Tk { t: T, de: usize, ate: usize }
const OPS: &[&str] = &["...", "=>", "<=", ">=", "<>", "??", "..", "+", "-", "*", "/", "&", "=", "<", ">", "(", ")", ",", ";", "{", "}", "[", "]", "?", "@", "!"];
const CHAVES: &[&str] = &["and", "as", "each", "else", "error", "false", "if", "in", "is", "let", "meta", "not", "null", "or", "otherwise", "section", "shared", "then", "true", "try", "type"];

fn onde(s: &[char], i: usize) -> String { let l = s[..i.min(s.len())].iter().filter(|c| **c == '\n').count() + 1; let c = s[..i.min(s.len())].iter().rev().take_while(|c| **c != '\n').count() + 1; format!("linha {l}, coluna {c}") }
fn letra(c: char) -> bool { c.is_alphabetic() || c == '_' }
fn texto(c: &[char], i: &mut usize) -> R<String> {
    let ini = *i; *i += 1; let mut o = String::new();
    loop { match c.get(*i) {
        None => return Err(E::novo("Expression.SyntaxError", format!("texto sem fechar aspas ({})", onde(c, ini)))),
        Some('"') if c.get(*i + 1) == Some(&'"') => { o.push('"'); *i += 2 } Some('"') => { *i += 1; return Ok(o) }
        Some('#') if c.get(*i + 1) == Some(&'(') => {
            let f = c[*i..].iter().position(|x| *x == ')').ok_or_else(|| E::novo("Expression.SyntaxError", format!("escape #( sem fechar ({})", onde(c, *i))))?; let k: String = c[*i + 2..*i + f].iter().collect();
            for p in k.split(',') { match p.trim() { "lf" => o.push('\n'), "cr" => o.push('\r'), "tab" => o.push('\t'), "#" => o.push('#'), h => o.push(u32::from_str_radix(h, 16).ok().filter(|_| h.len() == 4 || h.len() == 8).and_then(char::from_u32).ok_or_else(|| E::novo("Expression.SyntaxError", format!("escape desconhecido: #({h})")))?) } } *i += f + 1;
        }
        Some(x) => { o.push(*x); *i += 1 }
    } }
}
fn fatia(s: &str) -> R<(Vec<char>, Vec<Tk>)> {
    let c: Vec<char> = s.chars().collect(); let mut i = 0; let mut o = vec![];
    'a: while i < c.len() {
        let (x, n, de) = (c[i], c.get(i + 1).copied().unwrap_or(' '), i); if x.is_whitespace() || x == '\u{feff}' { i += 1; continue }
        if x == '/' && n == '/' { while i < c.len() && c[i] != '\n' { i += 1 } continue }
        if x == '/' && n == '*' { i += 2; loop { if i + 1 >= c.len() { return Err(E::novo("Expression.SyntaxError", format!("comentário sem fechar ({})", onde(&c, de)))) } if c[i] == '*' && c[i + 1] == '/' { break } i += 1 } i += 2; continue }
        let t = if x.is_ascii_digit() || x == '.' && n.is_ascii_digit() {
            if x == '0' && (n == 'x' || n == 'X') { i += 2; let a = i; while c.get(i).is_some_and(char::is_ascii_hexdigit) { i += 1 } T::Num(u64::from_str_radix(&c[a..i].iter().collect::<String>(), 16).map_err(|_| E::novo("Expression.SyntaxError", "número hexadecimal inválido"))? as f64) }
            else { while c.get(i).is_some_and(char::is_ascii_digit) { i += 1 } if c.get(i) == Some(&'.') && c.get(i + 1).is_some_and(char::is_ascii_digit) { i += 1; while c.get(i).is_some_and(char::is_ascii_digit) { i += 1 } }
                if matches!(c.get(i), Some('e' | 'E')) { let mut j = i + 1; if matches!(c.get(j), Some('+' | '-')) { j += 1 } if c.get(j).is_some_and(char::is_ascii_digit) { while c.get(j).is_some_and(char::is_ascii_digit) { j += 1 } i = j } }
                T::Num(c[de..i].iter().collect::<String>().parse().map_err(|_| E::novo("Expression.SyntaxError", "número inválido"))?) }
        } else if x == '"' { T::Txt(texto(&c, &mut i)?) } else if x == '#' && n == '"' { i += 1; T::Asp(texto(&c, &mut i)?) }
        else if letra(x) || x == '#' && letra(n) { i += 1; loop { while c.get(i).is_some_and(|x| letra(*x) || x.is_alphanumeric()) { i += 1 } if c.get(i) == Some(&'.') && c.get(i + 1).is_some_and(|x| letra(*x) || x.is_ascii_digit()) { i += 1 } else { break } } T::Id(c[de..i].iter().collect()) }
        else { for op in OPS { if op.chars().enumerate().all(|(k, q)| c.get(i + k) == Some(&q)) { i += op.len(); o.push(Tk { t: T::Op(op), de, ate: i }); continue 'a } } i += 1; T::Outro(x) };
        o.push(Tk { t, de, ate: i });
    }
    o.push(Tk { t: T::Fim, de: c.len(), ate: c.len() }); Ok((c, o))
}
struct P { c: Vec<char>, t: Vec<Tk>, i: usize, fundo: usize }
fn bin(o: &'static str, a: X, b: X) -> X { X::Bin(o, Rc::new(a), Rc::new(b)) }
impl P {
    fn v(&self) -> &T { &self.t[self.i].t } fn vv(&self, n: usize) -> &T { &self.t[(self.i + n).min(self.t.len() - 1)].t }
    fn op(&self, o: &str) -> bool { matches!(self.v(), T::Op(x) if *x == o) } fn kw(&self, k: &str) -> bool { matches!(self.v(), T::Id(x) if x == k) }
    fn pega(&mut self, o: &str) -> bool { let r = self.op(o); if r { self.i += 1 } r } fn pegak(&mut self, k: &str) -> bool { let r = self.kw(k); if r { self.i += 1 } r }
    fn erro<Z>(&self, m: &str) -> R<Z> { let q = match self.v() { T::Fim => "o fim do código".into(), T::Num(n) => n.to_string(), T::Txt(s) => format!("\"{s}\""), T::Id(s) | T::Asp(s) => s.clone(), T::Op(o) => (*o).into(), T::Outro(c) => c.to_string() }; Err(E::novo("Expression.SyntaxError", format!("{m}, veio {q} ({})", onde(&self.c, self.t[self.i].de)))) }
    fn quer(&mut self, o: &str) -> R<()> { if self.pega(o) { Ok(()) } else { self.erro(&format!("esperava '{o}'")) } } fn querk(&mut self, k: &str) -> R<()> { if self.pegak(k) { Ok(()) } else { self.erro(&format!("esperava '{k}'")) } }
    fn id(&mut self) -> R<Nome> { match self.v().clone() { T::Id(s) if !CHAVES.contains(&&*s) => { self.i += 1; Ok(s.into()) } T::Asp(s) => { self.i += 1; Ok(s.into()) } _ => self.erro("esperava um nome") } }
    /// Nome de campo entre colchetes: aceita espaços e palavras reservadas.
    fn nome_campo(&mut self) -> R<Nome> {
        if let T::Asp(s) = self.v().clone() { self.i += 1; return Ok(s.into()) } let (de, a) = (self.t[self.i].de, self.i);
        while !matches!(self.v(), T::Fim | T::Txt(_) | T::Op("=" | "," | "]" | "[" | "{" | "}" | ";")) { self.i += 1 } if self.i == a { return self.erro("esperava o nome de um campo") }
        Ok(self.c[de..self.t[self.i - 1].ate].iter().collect::<String>().trim().into())
    }
    fn expr(&mut self) -> R<X> {
        self.fundo += 1; if self.fundo > 250 { return self.erro("código aninhado demais") } let r = self.expr_(); self.fundo -= 1; r
    }
    fn expr_(&mut self) -> R<X> {
        if self.pegak("let") { let mut v: Vec<(Nome, Rc<X>)> = vec![]; loop { let n = self.id()?; if v.iter().any(|x| x.0 == n) { return self.erro(&format!("a etapa '{n}' aparece duas vezes")) } self.quer("=")?; let x = self.valor_de(&n)?; v.push((n, x)); if !self.pega(",") { break } if self.kw("in") { return self.erro("sobrou uma vírgula antes de 'in'") } } self.querk("in")?; return Ok(X::Let(v, Rc::new(self.expr()?))) }
        if self.pegak("if") { let a = self.expr()?; self.querk("then")?; let b = self.expr()?; self.querk("else")?; return Ok(X::Se(Rc::new(a), Rc::new(b), Rc::new(self.expr()?))) }
        if self.pegak("each") { let b = self.expr()?; return Ok(X::Fun(Rc::new(Assin { ps: vec![("_".into(), None, false)], ret: None, cada: true }), Rc::new(b))) }
        if self.pegak("error") { return Ok(X::Erro(Rc::new(self.expr()?))) }
        if self.pegak("try") { let a = Rc::new(self.expr()?); if self.pegak("otherwise") { return Ok(X::Tenta(a, Some(Rc::new(self.expr()?)), false)) } if self.pegak("catch") { return Ok(X::Tenta(a, Some(Rc::new(self.expr()?)), true)) } return Ok(X::Tenta(a, None, false)) }
        if self.op("(") && self.eh_fun() { return self.funcao() }
        let a = self.ou()?; if self.pega("??") { return Ok(bin("??", a, self.expr()?)) } Ok(a)
    }
    fn eh_fun(&self) -> bool { let (mut k, mut f) = (0, 0); loop { match self.vv(k) { T::Fim => return false, T::Op("(") => f += 1, T::Op(")") => { f -= 1; if f == 0 { break } } _ => {} } k += 1 } matches!(self.vv(k + 1), T::Op("=>")) || matches!(self.vv(k + 1), T::Id(s) if s == "as") && { let mut j = k + 2; let mut c = 0; loop { match self.vv(j) { T::Op("=>") if c == 0 => break true, T::Op("(" | "[" | "{") => c += 1, T::Op(")" | "]" | "}") => { c -= 1; if c < 0 { break false } } T::Fim | T::Op("," | "=" | ";") if c == 0 => break false, T::Fim => break false, T::Id(s) if c == 0 && CHAVES.contains(&&**s) && !matches!(&**s, "type" | "null") => break false, _ => {} } j += 1 } } }
    fn funcao(&mut self) -> R<X> {
        self.quer("(")?; let mut ps: Vec<(Nome, Option<Rc<Tx>>, bool)> = vec![];
        while !self.op(")") { let opc = self.kw("optional") && matches!(self.vv(1), T::Id(_) | T::Asp(_)) && { self.i += 1; true }; if !opc && ps.last().is_some_and(|p| p.2) { return self.erro("parâmetro obrigatório depois de um opcional") } let n = self.id()?; let t = if self.pegak("as") { Some(Rc::new(self.tipo_as()?)) } else { None }; ps.push((n, t, opc)); if !self.pega(",") { break } } self.quer(")")?;
        let ret = if self.pegak("as") { Some(Rc::new(self.tipo_as()?)) } else { None }; self.quer("=>")?; Ok(X::Fun(Rc::new(Assin { ps, ret, cada: false }), Rc::new(self.expr()?)))
    }
    fn ou(&mut self) -> R<X> { let mut a = self.e()?; while self.pegak("or") { a = bin("or", a, self.e()?) } Ok(a) }
    fn e(&mut self) -> R<X> { let mut a = self.testa()?; while self.pegak("and") { a = bin("and", a, self.testa()?) } Ok(a) }
    fn testa(&mut self) -> R<X> { let mut a = self.igual()?; loop { if self.pegak("is") { a = X::E(Rc::new(a), Rc::new(self.tipo_as()?)) } else if self.pegak("as") { a = X::Como(Rc::new(a), Rc::new(self.tipo_as()?)) } else { return Ok(a) } } }
    fn varios(&mut self, os: &[&'static str], f: fn(&mut P) -> R<X>) -> R<X> { let mut a = f(self)?; 'a: loop { for o in os { if self.pega(o) { a = bin(o, a, f(self)?); continue 'a } } return Ok(a) } }
    fn igual(&mut self) -> R<X> { self.varios(&["=", "<>"], |p| p.varios(&["<=", ">=", "<", ">"], |p| p.varios(&["+", "-", "&"], |p| p.varios(&["*", "/"], P::meta)))) }
    fn meta(&mut self) -> R<X> { let a = self.unario()?; if self.pegak("meta") { return Ok(bin("meta", a, self.unario()?)) } Ok(a) }
    fn unario(&mut self) -> R<X> { self.fundo += 1; if self.fundo > 250 { return self.erro("código aninhado demais") } let r = if self.pega("-") { X::Un("-", Rc::new(self.unario()?)) } else if self.pega("+") { X::Un("+", Rc::new(self.unario()?)) } else if self.pegak("not") { X::Un("not", Rc::new(self.unario()?)) } else { self.primario()? }; self.fundo -= 1; Ok(r) }
    fn primario(&mut self) -> R<X> {
        let mut a = self.atomo()?;
        loop {
            if self.pega("(") { let mut v = vec![]; while !self.op(")") { v.push(Rc::new(self.expr()?)); if !self.pega(",") { break } if self.op(")") { return self.erro("falta um argumento depois da vírgula") } } self.quer(")")?; a = X::Cham(Rc::new(a), v) }
            else if self.op("[") { self.i += 1; a = self.seletor(a)? }
            else if self.pega("{") { let k = self.expr()?; self.quer("}")?; let q = self.pega("?"); a = X::Item(Rc::new(a), Rc::new(k), q) }
            else { return Ok(a) }
        }
    }
    fn seletor(&mut self, a: X) -> R<X> {
        if self.op("[") { let mut v = vec![]; loop { self.quer("[")?; v.push(self.nome_campo()?); self.quer("]")?; if !self.pega(",") { break } } self.quer("]")?; let q = self.pega("?"); return Ok(X::Proj(Rc::new(a), v, q)) }
        let n = self.nome_campo()?; self.quer("]")?; let q = self.pega("?"); Ok(X::Campo(Rc::new(a), n, q))
    }
    fn valor_de(&mut self, n: &Nome) -> R<Rc<X>> { let de = self.i; let x = Rc::new(self.expr()?); let cita = (de..self.i).any(|k| matches!(&self.t[k].t, T::Id(s) | T::Asp(s) if s[..] == n[..]) && (k == 0 || self.t[k - 1].t != T::Op("@"))); Ok(if cita { Rc::new(X::Fora(n.clone(), x)) } else { x }) }
    fn registro(&mut self) -> R<X> { let mut v: Vec<(Nome, Rc<X>)> = vec![]; while !self.op("]") { let n = self.nome_campo()?; if v.iter().any(|x| x.0 == n) { return self.erro(&format!("o campo '{n}' aparece duas vezes")) } self.quer("=")?; let x = self.valor_de(&n)?; v.push((n, x)); if !self.pega(",") { break } } self.quer("]")?; Ok(X::Reg(v)) }
    fn atomo(&mut self) -> R<X> {
        match self.v().clone() {
            T::Num(n) => { self.i += 1; Ok(X::Num(n)) } T::Txt(s) => { self.i += 1; Ok(X::Txt(s.into())) } T::Asp(s) => { self.i += 1; Ok(X::Id(s.into())) }
            T::Op("...") => { self.i += 1; Ok(X::Falta) } T::Op("@") => { self.i += 1; Ok(X::Id(format!("@{}", self.id()?).into())) }
            T::Op("(") => { self.i += 1; let a = self.expr()?; self.quer(")")?; Ok(a) }
            T::Op("{") => { self.i += 1; let mut v = vec![]; while !self.op("}") { let a = self.expr()?; let z = if self.pega("..") { Some(Rc::new(self.expr()?)) } else { None }; v.push((Rc::new(a), z)); if !self.pega(",") { break } } self.quer("}")?; Ok(X::Lista(v)) }
            T::Op("[") => { self.i += 1; if self.op("]") { self.i += 1; return Ok(X::Reg(vec![])) } let k = self.i; if !self.op("[") { self.nome_campo()?; let r = self.op("="); self.i = k; if r { return self.registro() } } self.seletor(X::Id("_".into())) }
            T::Id(s) => match &*s {
                "null" => { self.i += 1; Ok(X::Nulo) } "true" | "false" => { self.i += 1; Ok(X::Log(s == "true")) } "#nan" => { self.i += 1; Ok(X::Num(f64::NAN)) } "#infinity" => { self.i += 1; Ok(X::Num(f64::INFINITY)) }
                "type" => { self.i += 1; Ok(X::Tipo(Rc::new(self.tipo()?))) } "let" | "if" | "each" | "error" | "try" => self.expr(),
                k if CHAVES.contains(&k) => self.erro("esperava uma expressão"), _ => { self.i += 1; Ok(X::Id(s.into())) }
            },
            _ => self.erro("esperava uma expressão"),
        }
    }
    fn basico(s: &str) -> Option<Ty> { Some(match s { "any" => Ty::Any, "anynonnull" => Ty::NaoNulo, "none" => Ty::Nada, "null" => Ty::Nulo, "logical" => Ty::Log, "number" => Ty::Num("Number.Type"), "text" => Ty::Txt, "date" => Ty::Data, "time" => Ty::Hora, "datetime" => Ty::DataHora, "datetimezone" => Ty::Fuso, "duration" => Ty::Dur, "binary" => Ty::Bin, "type" => Ty::Tipo, "function" => Ty::Fun, "list" => Ty::Lista(Rc::new(Ty::Any)), "record" => Ty::Reg(Rc::new(vec![]), true), "table" => Ty::Tab(Rc::new(vec![])), "action" => Ty::Any, _ => return None }) }
    /// Depois de `as`/`is`: tipo primitivo, com `nullable`.
    fn tipo_as(&mut self) -> R<Tx> { if self.pegak("nullable") { return Ok(Tx::Nulavel(Rc::new(self.tipo_as()?))) } if let T::Id(s) = self.v().clone() { if let Some(t) = P::basico(&s) { self.i += 1; return Ok(Tx::Fixo(t)) } } self.erro("esperava um tipo") }
    fn campos_t(&mut self, reg: bool) -> R<(Vec<(Nome, Rc<Tx>, bool)>, bool)> { self.quer("[")?; let mut v = vec![]; let mut aberto = false; while !self.op("]") { if reg && self.pega("...") { aberto = true; break } let mut n = self.nome_campo()?; let opc = reg && n.starts_with("optional "); if opc { n = n[9..].trim().into() } let t = if self.pega("=") { self.tipo()? } else { Tx::Fixo(Ty::Any) }; v.push((n, Rc::new(t), opc)); if !self.pega(",") { break } } self.quer("]")?; Ok((v, aberto)) }
    fn tipo(&mut self) -> R<Tx> {
        if self.pegak("nullable") { return Ok(Tx::Nulavel(Rc::new(self.tipo()?))) } if self.pega("{") { let t = self.tipo()?; self.quer("}")?; return Ok(Tx::Lista(Rc::new(t))) } if self.op("[") { let (v, a) = self.campos_t(true)?; return Ok(Tx::Reg(v, a)) }
        if self.kw("table") && matches!(self.vv(1), T::Op("[")) { self.i += 1; return Ok(Tx::Tab(self.campos_t(false)?.0, None)) } if self.kw("table") && matches!(self.vv(1), T::Id(_) | T::Asp(_) | T::Op("(")) && !matches!(self.vv(1), T::Id(s) if CHAVES.contains(&&**s)) { self.i += 1; return Ok(Tx::Tab(vec![], Some(Rc::new(self.primario()?)))) }
        if self.kw("function") && matches!(self.vv(1), T::Op("(")) { self.i += 2; let mut v = vec![]; while !self.op(")") { let o = self.kw("optional") && matches!(self.vv(1), T::Id(_) | T::Asp(_)) && { self.i += 1; true }; let n = self.id()?; self.querk("as")?; v.push((n, Rc::new(self.tipo()?), o)); if !self.pega(",") { break } } self.quer(")")?; self.querk("as")?; return Ok(Tx::Fun(v, Rc::new(self.tipo()?))) }
        if let T::Id(s) = self.v().clone() { if let Some(t) = P::basico(&s) { self.i += 1; return Ok(Tx::Fixo(t)) } } Ok(Tx::Expr(Rc::new(self.primario()?)))
    }
}
pub fn ler(s: &str) -> R<Rc<X>> { let (c, t) = fatia(s)?; let mut p = P { c, t, i: 0, fundo: 0 }; if p.v() == &T::Fim { return Err(E::novo("Expression.SyntaxError", "o código está vazio")) } let x = if p.kw("section") || p.op("[") && s.contains("section ") && p.secao_com_atributo() { p.secao()? } else { p.expr()? }; if p.v() != &T::Fim { return p.erro("sobrou código depois do fim") } Ok(Rc::new(x)) }
impl P {
    fn secao_com_atributo(&self) -> bool { let mut k = 0; let mut f = 0; loop { match self.vv(k) { T::Op("[") => f += 1, T::Op("]") => { f -= 1; if f == 0 { return matches!(self.vv(k + 1), T::Id(s) if s == "section") } } T::Fim => return false, _ => {} } k += 1 } }
    fn atributo(&mut self) -> R<()> { if self.pega("[") { self.registro()?; } Ok(()) }
    /// `section S; shared A = …; B = …;` vira um registro com os membros compartilhados.
    fn secao(&mut self) -> R<X> { self.atributo()?; self.querk("section")?; if !self.op(";") { self.id()?; } self.quer(";")?; let (mut v, mut com): (Vec<(Nome, Rc<X>)>, Vec<Nome>) = (vec![], vec![]); while self.v() != &T::Fim { self.atributo()?; let c = self.pegak("shared"); let n = self.id()?; if v.iter().any(|x| x.0 == n) { return self.erro(&format!("o membro '{n}' aparece duas vezes")) } self.quer("=")?; let x = self.valor_de(&n)?; v.push((n.clone(), x)); self.quer(";")?; if c { com.push(n) } } Ok(X::Let(v, Rc::new(X::Reg(com.into_iter().map(|n| (n.clone(), Rc::new(X::Fora(n.clone(), Rc::new(X::Id(n)))))).collect())))) }
}
/// Escreve um nome como aparece no código.
pub fn cita(n: &str) -> String { let c: Vec<char> = n.chars().collect(); let ok = !c.is_empty() && letra(c[0]) && !CHAVES.contains(&n) && n.split('.').all(|p| !p.is_empty() && p.chars().all(|x| letra(x) || x.is_alphanumeric())); if ok { n.into() } else { format!("#{}", texto_m(n)) } }
/// Texto entre aspas, com os escapes da linguagem.
pub fn texto_m(s: &str) -> String { let mut o = String::from("\""); let mut it = s.chars().peekable(); while let Some(c) = it.next() { match c { '"' => o += "\"\"", '\n' => o += "#(lf)", '\r' => o += "#(cr)", '\t' => o += "#(tab)", '#' if it.peek() == Some(&'(') => o += "#(#)", c => o.push(c) } } o + "\"" }

/// Nomes citados no código, com a posição (em caracteres). Nomes de campo entre colchetes não contam.
pub fn refs(s: &str) -> Vec<(String, usize, usize)> {
    let Ok((_, t)) = fatia(s) else { return vec![] }; let mut o = vec![]; let mut pilha: Vec<bool> = vec![];
    for i in 0..t.len() { let ant = i.checked_sub(1).map(|k| &t[k].t); let dep = t.get(i + 1).map(|k| &k.t); match &t[i].t {
        // Colchete depois de valor é acesso a campo; no começo de uma expressão, registro só se tiver `nome =`.
        T::Op("[") => { let mut f = 1; let mut k = i + 1; let mut reg = false; while k < t.len() && f > 0 { match &t[k].t { T::Op("[" | "{" | "(") => f += 1, T::Op("]" | "}" | ")") => f -= 1, T::Op("=") if f == 1 => { reg = true; break } _ => {} } k += 1 } pilha.push(!reg) }
        T::Op("]") => { pilha.pop(); } T::Op("{" | "(") => pilha.push(false), T::Op("}" | ")") => { pilha.pop(); }
        T::Id(n) if CHAVES.contains(&&**n) => {}
        T::Id(n) | T::Asp(n) => { let campo = pilha.last() == Some(&true) || dep == Some(&T::Op("=")) && matches!(ant, Some(T::Op("[" | ","))); if !campo { o.push((n.clone(), t[i].de, t[i].ate)) } } _ => {} } }
    o
}
/// Troca um nome citado por outro, sem mexer em textos, comentários nem campos.
pub fn troca(s: &str, de: &str, para: &str) -> String { let c: Vec<char> = s.chars().collect(); let mut o = String::new(); let mut i = 0; for (n, a, b) in refs(s) { if n == de { o.extend(&c[i..a]); o += &cita(para); i = b } } o.extend(&c[i..]); o }
const FONTES: &[&str] = &["File.Contents", "Folder.Files", "Folder.Contents", "Web.Contents", "Web.Headers", "Web.BrowserContents", "WebAction.Request", "OData.Feed", "Soda.Feed", "Sql.Database", "Sql.Databases", "Odbc.DataSource", "Odbc.Query", "OleDb.DataSource", "OleDb.Query", "MySQL.Database", "PostgreSQL.Database", "Oracle.Database", "DB2.Database", "Informix.Database", "Sybase.Database", "Teradata.Database", "SapHana.Database"];
/// Uma fonte escrita no código: função, primeiro argumento, segundo argumento e onde o primeiro está.
pub struct Fonte { pub funcao: String, pub valor: String, pub extra: String, de: usize, ate: usize }
pub fn fontes(s: &str) -> Vec<Fonte> { let Ok((_, t)) = fatia(s) else { return vec![] }; let g = |i: usize| t.get(i).map(|k| &k.t); let mut o = vec![]; for i in 0..t.len() { if let (T::Id(f), Some(T::Op("(")), Some(T::Txt(v))) = (&t[i].t, g(i + 1), g(i + 2)) { if FONTES.contains(&&**f) { let extra = match (g(i + 3), g(i + 4)) { (Some(T::Op(",")), Some(T::Txt(x))) => x.clone(), _ => String::new() }; o.push(Fonte { funcao: f.clone(), valor: v.clone(), extra, de: t[i + 2].de, ate: t[i + 2].ate }) } } } o }
/// Troca o caminho, endereço ou servidor só onde ele é argumento de uma fonte.
pub fn troca_fonte(s: &str, de: &str, para: &str) -> (String, usize) { let c: Vec<char> = s.chars().collect(); let (mut o, mut i, mut n) = (String::new(), 0, 0); for f in fontes(s) { if f.valor == de { o.extend(&c[i..f.de]); o += &texto_m(para); i = f.ate; n += 1 } } o.extend(&c[i..]); (o, n) }
pub struct Etapa { pub nome: String, pub antes: String, pub codigo: String }
/// Divide `let … in …` nas etapas, com o texto de cada uma como foi escrito.
pub fn dividir(s: &str) -> R<(Vec<Etapa>, String)> {
    ler(s)?; let (c, t) = fatia(s)?; let tx = |a: usize, b: usize| c[a..b].iter().collect::<String>(); let mut p = P { c: c.clone(), t, i: 0, fundo: 0 };
    if !p.pegak("let") { return Ok((vec![], s.trim().into())) } let mut o = vec![]; let mut fim = p.t[0].ate;
    loop { let de = p.t[p.i].de; let nome = p.id()?; p.quer("=")?; let a = p.t[p.i].de; p.expr()?; let b = p.t[p.i].de; o.push(Etapa { nome: nome.to_string(), antes: tx(fim, de).trim().into(), codigo: tx(a, b).trim_end().into() }); fim = p.t[p.i].ate; if !p.pega(",") { break } }
    let a = p.t[p.i].ate; if p.v() != &T::Id("in".into()) { return Ok((vec![], s.trim().into())) } p.i += 1; p.expr()?; if p.v() != &T::Fim { return Ok((vec![], s.trim().into())) } Ok((o, tx(a, c.len()).trim().into()))
}
