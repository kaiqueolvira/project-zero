//! Avaliação das fórmulas: conversões, operadores com matrizes, referências e critérios.
use super::{fmt, formula::*, funcoes::{self, X}, livro::Livro};
use std::{cmp::Ordering, sync::Arc};
pub type R = Result<V, E>;
pub struct Amb<'a> { pub liv: &'a Livro, pub aba: usize, pub pos: P, pub esc: Vec<(String, V)>, pub prof: u32 }

pub fn num(v: &V) -> Result<f64, E> { match v { V::Vazio => Ok(0.), V::N(n) => Ok(*n), V::B(b) => Ok(*b as u8 as f64), V::T(t) => fmt::numero_txt(t).ok_or(E::Valor), V::E(e) => Err(*e), V::A(m) => num(&m.d[0]), _ => Err(E::Valor) } }
pub fn txt(v: &V) -> Result<String, E> { match v { V::Vazio => Ok(String::new()), V::N(n) => Ok(fmt::geral(*n)), V::B(b) => Ok(if *b { "VERDADEIRO" } else { "FALSO" }.into()), V::T(t) => Ok(t.to_string()), V::E(e) => Err(*e), V::A(m) => txt(&m.d[0]), _ => Err(E::Valor) } }
pub fn logico(v: &V) -> Result<bool, E> { match v { V::B(b) => Ok(*b), V::Vazio => Ok(false), V::N(n) => Ok(*n != 0.), V::T(t) => match t.to_uppercase().as_str() { "TRUE" | "VERDADEIRO" => Ok(true), "FALSE" | "FALSO" => Ok(false), _ => Err(E::Valor) }, V::E(e) => Err(*e), V::A(m) => logico(&m.d[0]), _ => Err(E::Valor) } }
fn ordem(v: &V) -> u8 { match v { V::N(_) => 0, V::T(_) => 1, V::B(_) => 2, V::E(_) => 3, V::Vazio => 4, _ => 5 } }
/// Ordem do Excel: números, textos, lógicos, erros, vazios por último.
pub fn compara(a: &V, b: &V) -> Ordering { match (a, b) { (V::N(x), V::N(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal), (V::T(x), V::T(y)) => fmt::chave_txt(x).cmp(&fmt::chave_txt(y)), (V::B(x), V::B(y)) => x.cmp(y), _ => ordem(a).cmp(&ordem(b)) } }
/// Comparação dos operadores: vazio vale 0, "" ou FALSO conforme o outro lado.
pub fn cmp_op(a: &V, b: &V) -> Ordering { let z = |o: &V| match o { V::T(_) => tx(""), V::B(_) => V::B(false), _ => V::N(0.) }; match (a, b) { (V::Vazio, V::Vazio) => Ordering::Equal, (V::Vazio, _) => compara(&z(b), b), (_, V::Vazio) => compara(a, &z(a)), (V::T(x), V::T(y)) => x.to_lowercase().cmp(&y.to_lowercase()), _ => compara(a, b) } }
pub fn bin(op: &str, a: &V, b: &V) -> R {
    if let V::E(e) = a { return Err(*e) } if let V::E(e) = b { return Err(*e) }
    let r = match op {
        "&" => return Ok(tx(txt(a)? + &txt(b)?)), "=" => return Ok(V::B(cmp_op(a, b).is_eq())), "<>" => return Ok(V::B(cmp_op(a, b).is_ne())), "<" => return Ok(V::B(cmp_op(a, b).is_lt())), ">" => return Ok(V::B(cmp_op(a, b).is_gt())), "<=" => return Ok(V::B(cmp_op(a, b).is_le())), ">=" => return Ok(V::B(cmp_op(a, b).is_ge())),
        "+" => num(a)? + num(b)?, "-" => { let (x, y) = (num(a)?, num(b)?); let r = x - y; if r != 0. && r.abs() < x.abs().max(y.abs()) * 1e-15 { 0. } else { r } } "*" => num(a)? * num(b)?, "/" => { let d = num(b)?; let n = num(a)?; if d == 0. { return Err(E::Div0) } n / d } "^" => return pot(num(a)?, num(b)?), _ => return Err(E::Valor),
    }; fin(r)
}
pub fn pot(a: f64, b: f64) -> R { if a == 0. && b == 0. { return Err(E::Num) } if a == 0. && b < 0. { return Err(E::Div0) } fin(a.powf(b)) }
pub fn fin(n: f64) -> R { if n.is_finite() { Ok(V::N(if n == 0. { 0. } else { n })) } else { Err(E::Num) } }
pub fn ou(r: R) -> V { r.unwrap_or_else(V::E) }
/// Aplica a cada elemento, repetindo o que for escalar, linha ou coluna.
pub fn difunde(a: &[V], f: impl Fn(&[V]) -> R) -> V {
    let (mut l, mut c) = (1, 1); for v in a { if let V::A(m) = v { l = l.max(m.l); c = c.max(m.c) } } if l * c > 5_000_000 { return V::E(E::Num) }
    if l == 1 && c == 1 { return ou(f(a)) } let mut b = a.to_vec(); Mat::novo(l, c, |i, j| { for (k, v) in a.iter().enumerate() { if let V::A(m) = v { b[k] = m.em(i, j) } } ou(f(&b)) }).v()
}

pub struct Crit { op: &'static str, v: V, re: Option<regex::Regex>, vazio: bool }
pub fn curinga(t: &str, inteiro: bool) -> Option<regex::Regex> { if !t.contains(['*', '?', '~']) { return None } let mut s = String::from(if inteiro { "(?is)^" } else { "(?is)" }); let mut i = t.chars().peekable(); while let Some(c) = i.next() { match c { '*' => s += ".*?", '?' => s += ".", '~' if matches!(i.peek(), Some('*' | '?' | '~')) => s += &regex::escape(&i.next().unwrap().to_string()), c => s += &regex::escape(&c.to_string()) } } if inteiro { s = s.replace(".*?", ".*"); s += "$" } regex::Regex::new(&s).ok() }
impl Crit {
    pub fn novo(v: &V) -> Crit {
        let V::T(t) = v else { return Crit { op: "=", v: if matches!(v, V::Vazio) { V::N(0.) } else { v.clone() }, re: None, vazio: false } };
        let op = ["<=", ">=", "<>", "<", ">", "="].into_iter().find(|o| t.starts_with(o)); let r = &t[op.map_or(0, str::len)..]; let vz = r.is_empty(); let up = r.to_uppercase();
        let v = if vz { V::Vazio } else if let Some(n) = fmt::entrada_num(r) { V::N(n) } else if up == "VERDADEIRO" || up == "TRUE" { V::B(true) } else if up == "FALSO" || up == "FALSE" { V::B(false) } else if let Some(e) = E::de(r) { V::E(e) } else { tx(r) };
        let re = if matches!(v, V::T(_)) && matches!(op, None | Some("=" | "<>")) { curinga(r, true) } else { None }; Crit { op: op.unwrap_or("="), v, re, vazio: vz }
    }
    pub fn ok(&self, x: &V) -> bool {
        let ig = || match (&self.v, x) { (V::Vazio, y) => matches!(y, V::Vazio) || (matches!(y, V::T(t) if t.is_empty()) && self.op == "="), (V::N(a), V::N(b)) => a == b, (V::N(a), V::T(t)) => fmt::entrada_num(t) == Some(*a), (V::T(a), V::T(b)) => match &self.re { Some(r) => r.is_match(b), None => a.to_lowercase() == b.to_lowercase() }, (V::B(a), V::B(b)) => a == b, (V::E(a), V::E(b)) => a == b, _ => false };
        match self.op { "=" => ig(), "<>" => !ig(), op => { if self.vazio || std::mem::discriminant(&self.v) != std::mem::discriminant(x) { return false } let c = compara(x, &self.v); match op { "<" => c.is_lt(), ">" => c.is_gt(), "<=" => c.is_le(), _ => c.is_ge() } } }
    }
}

impl<'a> Amb<'a> {
    pub fn novo(liv: &'a Livro, aba: usize, pos: P) -> Self { Amb { liv, aba, pos, esc: vec![], prof: 0 } }
    pub fn cel(&self, aba: usize, p: P) -> V { self.liv.abas.get(aba).map_or(V::E(E::Ref), |a| a.valor(p)) }
    /// Área de uma referência; aba inexistente = #REF!.
    pub fn area(&self, r: &Ref) -> Result<Area, E> { let aba = match &r.aba { None => self.aba, Some(n) => self.liv.idx(n).ok_or(E::Ref)? }; Ok(Area { aba, a: r.a, b: r.b }) }
    /// Área cortada no que está em uso (evita percorrer um milhão de linhas vazias).
    pub fn corta(&self, a: Area) -> Area { let (ul, uc) = self.liv.abas[a.aba].usado(); let mut b = a; if a.b.0 == ML - 1 { b.b.0 = ul.max(a.a.0) } if a.b.1 == MC - 1 { b.b.1 = uc.max(a.a.1) } b }
    pub fn mat_area(&self, a: Area) -> Result<Mat, E> { let a = self.corta(a); let (l, c) = ((a.b.0 - a.a.0 + 1) as usize, (a.b.1 - a.a.1 + 1) as usize); if l * c > 5_000_000 { return Err(E::Num) } let mut d = vec![V::Vazio; l * c]; for (p, x) in self.liv.abas[a.aba].faixa(a.a, a.b) { d[(p.0 - a.a.0) as usize * c + (p.1 - a.a.1) as usize] = x.v.clone() } Ok(Mat { l, c, d }) }
    pub fn de(&self, v: V) -> V { match v { V::R(a) if a.a == a.b => self.cel(a.aba, a.a), V::R(a) => match self.mat_area(a) { Ok(m) => V::A(Arc::new(m)), Err(e) => V::E(e) }, v => v } }
    pub fn val(&mut self, e: &Ex) -> V { let v = self.ev(e); self.de(v) }
    pub fn mat(&mut self, e: &Ex) -> Result<Mat, E> { let v = self.val(e); self.mat_v(v) }
    pub fn mat_v(&self, v: V) -> Result<Mat, E> { match self.de(v) { V::A(m) => Ok(Arc::try_unwrap(m).unwrap_or_else(|m| (*m).clone())), V::E(e) => Err(e), v => Ok(Mat { l: 1, c: 1, d: vec![v] }) } }
    /// Escalar de um argumento; a omissão dá o padrão.
    pub fn n(&mut self, x: &[Ex], i: usize, d: f64) -> Result<f64, E> { match x.get(i) { None | Some(Ex::Vazio) => Ok(d), Some(e) => { let v = self.val(e); num(&v) } } }
    pub fn t(&mut self, x: &[Ex], i: usize, d: &str) -> Result<String, E> { match x.get(i) { None | Some(Ex::Vazio) => Ok(d.into()), Some(e) => { let v = self.val(e); txt(&v) } } }
    pub fn lg(&mut self, x: &[Ex], i: usize, d: bool) -> Result<bool, E> { match x.get(i) { None | Some(Ex::Vazio) => Ok(d), Some(e) => { let v = self.val(e); logico(&v) } } }
    /// Números dos argumentos: em intervalos só números contam; digitados direto, lógicos e textos numéricos também.
    pub fn nums(&mut self, x: &[Ex]) -> Result<Vec<f64>, E> {
        let mut o = vec![]; for e in x { let v = self.ev(e); self.junta(v, matches!(e, Ex::R(_)), &mut o)? } Ok(o)
    }
    fn junta(&self, v: V, _r: bool, o: &mut Vec<f64>) -> Result<(), E> { match v { V::R(a) => { let a = self.corta(a); for (_, c) in self.liv.abas[a.aba].faixa(a.a, a.b) { match &c.v { V::N(n) => o.push(*n), V::E(e) => return Err(*e), _ => {} } } } V::A(m) => for x in &m.d { match x { V::N(n) => o.push(*n), V::E(e) => return Err(*e), _ => {} } }, V::Vazio => o.push(0.), v => o.push(num(&v)?) } Ok(()) }
    pub fn lambda(&mut self, l: &Lamb, args: Vec<V>) -> V {
        self.prof += 1; if self.prof > 60 { self.prof -= 1; return V::E(E::Num) } if args.len() > l.pars.len() { self.prof -= 1; return V::E(E::Valor) }
        let velho = std::mem::replace(&mut self.esc, l.esc.clone()); let mut a = args.into_iter(); for p in &l.pars { self.esc.push((p.to_lowercase(), a.next().unwrap_or(V::Vazio))) } let r = self.ev(&l.corpo); self.esc = velho; self.prof -= 1; r
    }
    pub fn ev(&mut self, e: &Ex) -> V {
        match e {
            Ex::N(n) => V::N(*n), Ex::T(t) => tx(t), Ex::B(b) => V::B(*b), Ex::E(e) => V::E(*e), Ex::Vazio => V::Vazio, Ex::Par(a) => self.ev(a), Ex::R(r) => if super::externo::especial(r) { super::externo::valor(self.liv, r) } else { self.area(r).map_or_else(V::E, V::R) },
            Ex::Nome(n) => { let k = n.to_lowercase(); if let Some((_, v)) = self.esc.iter().rev().find(|x| x.0 == k) { return v.clone() } if let Some(t) = self.liv.tabela(&k) { let (i, t) = t; return V::R(Area { aba: i, a: (t.a.0 + 1, t.a.1), b: t.b }) }
                match self.liv.nome_em(self.aba, &k) { Some(x) => { self.prof += 1; if self.prof > 60 { self.prof -= 1; return V::E(E::Nome) } let x = x.ex.clone(); let r = self.ev(&x); self.prof -= 1; r } None => super::f_novas::eta(&k).unwrap_or(V::E(E::Nome)) } }
            Ex::Fn(f, x) => match f.x { X::G(g) => ou(g(self, x)), X::E(g) => { let v: Vec<V> = x.iter().map(|e| self.val(e)).collect(); difunde(&v, g) } }, Ex::Desc(n, x) => { let k = n.to_lowercase(); let v = self.ev(&Ex::Nome(k)); match v { V::L(l) => { let a = x.iter().map(|e| self.ev(e)).collect(); self.lambda(&l, a) } _ => V::E(E::Nome) } }
            Ex::Chama(f, x) => match self.ev(f) { V::L(l) => { let a = x.iter().map(|e| self.ev(e)).collect(); self.lambda(&l, a) } V::E(e) => V::E(e), _ => V::E(E::Ref) },
            Ex::Bin(op, a, b) => { let v = [self.val(a), self.val(b)]; difunde(&v, |x| bin(op, &x[0], &x[1])) }
            Ex::Un('@', a) => { let v = self.ev(a); match v { V::R(r) => { let p = if r.a == r.b { r.a } else if r.a.1 == r.b.1 && (r.a.0..=r.b.0).contains(&self.pos.0) { (self.pos.0, r.a.1) } else if r.a.0 == r.b.0 && (r.a.1..=r.b.1).contains(&self.pos.1) { (r.a.0, self.pos.1) } else { return V::E(E::Valor) }; self.cel(r.aba, p) } V::A(m) => m.d[0].clone(), v => v } }
            Ex::Un(c, a) => { let v = [self.val(a)]; let g = *c == '-'; if !g { return v.into_iter().next().unwrap() } difunde(&v, |x| fin(-num(&x[0])?)) } Ex::Pct(a) => { let v = [self.val(a)]; difunde(&v, |x| fin(num(&x[0])? / 100.)) }
            Ex::Arr(m) => { let c = m[0].len(); let d = m.iter().flatten().map(|x| self.ev(x)).collect(); Mat { l: m.len(), c, d }.v() }
            Ex::Derr(a) => match self.ev(a) { V::R(r) => match self.liv.abas[r.aba].cel.get(&(r.a.1, r.a.0)) { Some(c) => { let (l, k) = c.der.unwrap_or((1, 1)); V::R(Area { aba: r.aba, a: r.a, b: (r.a.0 + l - 1, r.a.1 + k - 1) }) } None => V::E(E::Ref) }, V::E(e) => V::E(e), _ => V::E(E::Ref) },
            Ex::Faixa(a, b) => match (self.ev(a), self.ev(b)) { (V::R(x), V::R(y)) if x.aba == y.aba => V::R(Area { aba: x.aba, a: (x.a.0.min(y.a.0), x.a.1.min(y.a.1)), b: (x.b.0.max(y.b.0), x.b.1.max(y.b.1)) }), (V::E(e), _) | (_, V::E(e)) => V::E(e), _ => V::E(E::Valor) },
            Ex::Uniao(v) => { let mut d = vec![]; for x in v { match self.mat(x) { Ok(m) => d.extend(m.d), Err(e) => return V::E(e) } } Mat { l: d.len(), c: 1, d }.v() }
            Ex::Tab { t, esp, c1, c2 } => ou(self.tab(t, esp, c1.as_deref(), c2.as_deref())),
        }
    }
    pub fn tab(&mut self, t: &str, esp: &[String], c1: Option<&str>, c2: Option<&str>) -> R {
        let (i, tb) = if t.is_empty() { self.liv.abas[self.aba].tabelas.iter().find(|x| x.a.0 <= self.pos.0 && self.pos.0 <= x.b.0 + 1 && x.a.1 <= self.pos.1 && self.pos.1 <= x.b.1).map(|x| (self.aba, x)).ok_or(E::Ref)? } else { self.liv.tabela(&t.to_lowercase()).ok_or(E::Ref)? };
        let col = |n: &str| tb.cols.iter().position(|c| c.to_lowercase() == n.to_lowercase()).map(|x| tb.a.1 + x as u32).ok_or(E::Ref); let (x, y) = match (c1, c2) { (None, _) => (tb.a.1, tb.b.1), (Some(a), None) => (col(a)?, col(a)?), (Some(a), Some(b)) => (col(a)?, col(b)?) };
        let tem = |e: &str| esp.iter().any(|x| x == e); let fd = tb.b.0 - tb.totais as u32; let (l0, l1) = if tem("#This Row") { if self.pos.0 <= tb.a.0 || self.pos.0 > fd { return Err(E::Valor) } (self.pos.0, self.pos.0) } else if tem("#All") { (tb.a.0, tb.b.0) } else { match (tem("#Headers"), tem("#Data") || esp.is_empty(), tem("#Totals")) { (true, false, _) => (tb.a.0, tb.a.0), (true, true, _) => (tb.a.0, fd), (_, true, true) => (tb.a.0 + 1, tb.b.0), (_, _, true) => { if !tb.totais { return Err(E::Ref) } (tb.b.0, tb.b.0) } _ => (tb.a.0 + 1, fd) } }; Ok(V::R(Area { aba: i, a: (l0, x), b: (l1, y) }))
    }
}
/// Uso: fórmula avaliada solta, fora de uma célula (validação, condicional, atingir meta).
pub fn solta(liv: &Livro, aba: usize, pos: P, e: &Ex) -> V { let mut a = Amb::novo(liv, aba, pos); let v = a.ev(e); a.de(v) }
#[allow(dead_code)] fn _usa() { let _ = funcoes::acha; }
