//! Avaliação preguiçosa da linguagem M: ambientes, chamadas, operadores e tipos.
use super::{ler::{self, Nome, Tx, X}, nativas, valor::*};
use chrono::{Duration, NaiveDateTime};
use std::{cell::{Cell, RefCell}, collections::HashMap, rc::{Rc, Weak}, time::Instant};

/// Dá o valor de um nome que não é da linguagem (outra consulta, parâmetro).
pub type Fora<'a> = dyn Fn(&Cx, &str) -> Option<R<M>> + 'a;
/// Diz se o código pode ler este caminho. Sem permissão, a leitura vira erro.
pub type Acesso<'a> = dyn Fn(&std::path::Path) -> R<()> + 'a;
fn nega(p: &std::path::Path) -> R<()> { Err(E::det("DataSource.Permission", format!("falta permissão para ler {}", p.display()), t(p.to_string_lossy()))) }
pub struct Cx<'a> { pub fora: &'a Fora<'a>, pub cul: &'static Cul, pub agora: NaiveDateTime, pub fuso: i32, pub dir: Option<std::path::PathBuf>, pub acesso: &'a Acesso<'a>, pub dados: &'a dyn Fn(Option<&str>) -> R<M>, pub segredo: &'a dyn Fn(&str) -> Option<(String, String)>, fundo: Cell<usize>, passos: Cell<u64>, fim: Instant, escs: RefCell<Vec<Weak<Esc>>>, prel: RefCell<HashMap<Nome, M>>, pub semente: Cell<u64>, pub dobra: Cell<bool>, pub(super) bancos: RefCell<HashMap<String, (M, Rc<super::extra::Aberto>)>>, pub(super) esquemas: RefCell<HashMap<String, Option<super::dobra::Esquema>>>, raiz: Env }
impl Drop for Cx<'_> { fn drop(&mut self) { for e in self.escs.borrow_mut().drain(..) { if let Some(e) = e.upgrade() { let v = std::mem::take(&mut *e.nomes.borrow_mut()); drop(v) } } } }

pub(super) fn busca(e: &Env, n: &str) -> Option<P> { let (n, eu) = n.strip_prefix('@').map_or((n, false), |n| (n, true)); let mut e = Some(e); let mut pula = false; while let Some(x) = e { if let Some(s) = &x.sem { pula = !eu && &**s == n; } else if !std::mem::take(&mut pula) { if let Some(p) = x.nomes.borrow().iter().find(|k| &*k.0 == n) { return Some(p.1.clone()) } } e = x.pai.as_ref() } None }
pub fn esc(pai: &Env, v: Vec<(Nome, P)>) -> Env { Rc::new(Esc { nomes: RefCell::new(v), pai: Some(pai.clone()), sem: None }) }
impl<'a> Cx<'a> {
    pub fn novo(fora: &'a Fora<'a>, seg: u64) -> Cx<'a> { let l = chrono::Local::now(); Cx { fora, cul: cul("pt-BR"), agora: l.naive_local(), fuso: l.offset().local_minus_utc() / 60, dir: None, acesso: &nega, segredo: &|_| None, dados: &|_| expr("o app Dados não está disponível aqui"), fundo: Cell::new(0), passos: Cell::new(0), fim: Instant::now() + std::time::Duration::from_secs(seg), escs: Default::default(), prel: Default::default(), semente: Cell::new(l.timestamp_nanos_opt().unwrap_or(1) as u64 | 1), dobra: Cell::new(true), bancos: Default::default(), esquemas: Default::default(), raiz: Rc::new(Esc { nomes: Default::default(), pai: None, sem: None }) } }
    /// Ambiente com os nomes de um `let`, para olhar etapa por etapa sem rodar.
    pub fn ambiente(&self, v: &[(Nome, Rc<X>)]) -> Env { let n = esc(&self.raiz, vec![]); self.escs.borrow_mut().push(Rc::downgrade(&n)); let ps = v.iter().map(|(k, x)| (k.clone(), self.adia(x, &n))).collect(); *n.nomes.borrow_mut() = ps; n }
    pub fn raiz(&self) -> Env { self.raiz.clone() }
    /// Avalia num ambiente só com os nomes dados.
    pub fn isolado(&self, x: &Rc<X>, v: Campos) -> R<M> { let e = esc(&self.raiz, v); self.val(x, &e) }
    pub fn roda(&self, x: &Rc<X>) -> R<M> { let e = self.raiz.clone(); self.val(x, &e) }
    /// Valor pronto (com metadados, se tiver).
    pub fn forca(&self, p: &P) -> R<M> {
        match &*p.0.borrow() { Es::Pronto(m) => return Ok(m.clone()), Es::Erro(e) => return Err(e.clone()), Es::Rodando => return expr("referência cíclica: o valor depende dele mesmo"), _ => {} }
        let e = p.0.replace(Es::Rodando); let r = match e { Es::Adiado(x, env) => self.val(&x, &env), Es::Cham(f, a) => self.chama(&f, a), _ => unreachable!() };
        *p.0.borrow_mut() = match &r { Ok(m) => Es::Pronto(m.clone()), Err(e) => Es::Erro(e.clone()) }; r
    }
    /// Valor sem metadados.
    pub fn f(&self, p: &P) -> R<M> { let m = self.forca(p)?; Ok(match &m { M::Meta(_) => m.nu().clone(), _ => m }) }
    pub fn todos(&self, l: &[P]) -> R<Vec<M>> { l.iter().map(|p| self.f(p)).collect() }
    pub fn conta(&self, k: u64) -> R<()> { let n = self.passos.get() + k; self.passos.set(n); if n % 1024 < k && Instant::now() > self.fim { return Err(E::novo("Expression.Error", "a consulta passou do tempo limite")) } Ok(()) }
    fn adia(&self, x: &Rc<X>, e: &Env) -> P { P::novo(match &**x { X::Nulo => Es::Pronto(M::Nulo), X::Log(b) => Es::Pronto(M::Log(*b)), X::Num(k) => Es::Pronto(M::Num(*k)), X::Txt(s) => Es::Pronto(M::Txt(s.clone())), _ => Es::Adiado(x.clone(), e.clone()) }) }
    /// Nome da linguagem: função do motor ou escrita na própria linguagem.
    pub fn global(&self, k: &str) -> Option<R<M>> {
        if let Some(m) = self.prel.borrow().get(k) { return Some(Ok(m.clone())) }
        let r = if let Some(m) = nativas::constante(k, self) { Ok(m) } else if let Some(f) = nativas::acha(k) { Ok(M::Fun(Rc::new(F { c: Corpo::Nat(f), tipo: None }))) } else if let Some(s) = nativas::em_m(k) { ler::ler(&s).and_then(|x| self.val(&x, &self.raiz.clone())) } else { return None };
        if let Ok(m) = &r { self.prel.borrow_mut().insert(k.into(), m.clone()); } Some(r)
    }
    pub fn nome(&self, k: &str, e: &Env) -> R<M> { if let Some(p) = busca(e, k) { return self.forca(&p) } let k = k.strip_prefix('@').unwrap_or(k); if let Some(r) = self.global(k) { return r } if let Some(r) = (self.fora)(self, k) { return r } if k == "_" { return expr("não há linha atual aqui: use 'each'") } expr(format!("o nome '{k}' não foi reconhecido. Confira maiúsculas e a grafia")) }
    pub fn v(&self, x: &Rc<X>, e: &Env) -> R<M> { let m = self.val(x, e)?; Ok(match &m { M::Meta(_) => m.nu().clone(), _ => m }) }
    pub fn val(&self, x: &Rc<X>, e: &Env) -> R<M> {
        self.conta(1)?; let k = self.fundo.get(); if k > 3000 { return expr("a avaliação ficou funda demais (recursão sem fim?)") } self.fundo.set(k + 1); let r = self.val_(x, e); self.fundo.set(k); r
    }
    fn val_(&self, x: &Rc<X>, e: &Env) -> R<M> {
        Ok(match &**x {
            X::Nulo => M::Nulo, X::Log(b) => M::Log(*b), X::Num(k) => M::Num(*k), X::Txt(s) => M::Txt(s.clone()), X::Id(k) => return self.nome(k, e),
            X::Let(v, f) => { let n = esc(e, vec![]); self.escs.borrow_mut().push(Rc::downgrade(&n)); let ps = v.iter().map(|(k, x)| (k.clone(), self.adia(x, &n))).collect(); *n.nomes.borrow_mut() = ps; return self.val(f, &n) }
            X::Se(a, b, c) => { let q = self.v(a, e)?; return match q { M::Log(true) => self.val(b, e), M::Log(false) => self.val(c, e), m => m.nao("lógico (na condição do if)") } }
            X::Fun(a, b) => M::Fun(Rc::new(F { c: Corpo::Fecha(a.clone(), b.clone(), e.clone()), tipo: None })),
            X::Cham(f, a) => { if let X::Id(n) = &**f { if let Some(r) = super::dobra::tenta(self, x, n, e) { return r } } let g = self.v(f, e)?; let a: Vec<P> = a.iter().map(|x| self.adia(x, e)).collect(); let g = match &g { M::Fun(g) => g.clone(), M::Tipo(_) => return expr("um tipo não pode ser chamado como função"), m => return m.nao("função") }; return self.chama(&g, a) }
            X::Lista(v) => { let mut o = vec![]; for (a, z) in v { match z { None => o.push(self.adia(a, e)), Some(z) => { let (a, z) = (self.v(a, e)?, self.v(z, e)?); match (&a, &z) { (M::Txt(p), M::Txt(q)) if p.chars().count() == 1 && q.chars().count() == 1 => for c in p.chars().next().unwrap_or(' ')..=q.chars().next().unwrap_or(' ') { o.push(P::ok(t(c.to_string()))) }, _ => { let (a, z) = (a.int()?, z.int()?); if z - a > 5_000_000 { return expr("o intervalo passa de 5 milhões de itens") } for i in a..=z { o.push(P::ok(M::Num(i as f64))) } } } } } } M::Lista(Rc::new(o)) }
            X::Reg(v) => { let n = esc(e, vec![]); self.escs.borrow_mut().push(Rc::downgrade(&n)); let ps: Campos = v.iter().map(|(k, x)| (k.clone(), self.adia(x, &n))).collect(); *n.nomes.borrow_mut() = ps.clone(); M::Reg(Rc::new(ps)) }
            X::Campo(a, k, q) => { let m = self.v(a, e)?; return self.campo(&m, k, *q) }
            X::Proj(a, ks, q) => match self.v(a, e)? { M::Reg(r) => { let mut o: Campos = vec![]; for k in ks { o.push((k.clone(), match r.iter().find(|c| c.0 == *k) { Some(c) => c.1.clone(), None if *q => P::ok(M::Nulo), None => return Err(E::det("Expression.Error", format!("o registro não tem o campo '{k}'"), M::Reg(r.clone()))) })) } M::Reg(Rc::new(o)) } M::Tab(t) => nativas::escolhe_cols(&t, ks, if *q { 2 } else { 0 })?, M::Nulo if *q => M::Nulo, m => return m.nao("registro ou tabela") },
            X::Item(a, i, q) => { let m = self.v(a, e)?; let i = self.v(i, e)?; return self.item(&m, &i, *q) }
            X::Un(o, a) => match (*o, self.v(a, e)?) { (_, M::Nulo) => M::Nulo, ("-", M::Num(k)) => M::Num(-k), ("-", M::Dur(d)) => M::Dur(-d), ("+", m @ (M::Num(_) | M::Dur(_))) => m, ("not", M::Log(b)) => M::Log(!b), (o, m) => return m.nao(if o == "not" { "lógico" } else { "número" }) },
            X::Bin(o, a, b) => match *o {
                "and" => match self.v(a, e)? { M::Log(false) => M::Log(false), a @ (M::Log(_) | M::Nulo) => match (a, self.v(b, e)?) { (_, M::Log(false)) => M::Log(false), (M::Nulo, M::Log(_) | M::Nulo) | (_, M::Nulo) => M::Nulo, (_, M::Log(b)) => M::Log(b), (_, m) => return m.nao("lógico") }, m => return m.nao("lógico") },
                "or" => match self.v(a, e)? { M::Log(true) => M::Log(true), a @ (M::Log(_) | M::Nulo) => match (a, self.v(b, e)?) { (_, M::Log(true)) => M::Log(true), (M::Nulo, M::Log(_) | M::Nulo) | (_, M::Nulo) => M::Nulo, (_, M::Log(b)) => M::Log(b), (_, m) => return m.nao("lógico") }, m => return m.nao("lógico") },
                "??" => match self.val(a, e)? { m if m.nulo() => return self.val(b, e), m => m },
                "meta" => { let (a, b) = (self.val(a, e)?, self.v(b, e)?); b.reg()?; let velho = nativas::meta_de(&a); let novo = self.junta(&velho, &b)?; M::Meta(Rc::new((a.nu().clone(), novo))) }
                o => { let (a, b) = (self.v(a, e)?, self.v(b, e)?); return self.bin(o, &a, &b) }
            },
            X::Tenta(a, b, pega) => match (self.val(a, e), b) {
                (Ok(m), Some(_)) => m, (Ok(m), None) => reg(vec![("HasError", M::Log(false)), ("Value", m)]), (Err(_), Some(b)) if !pega => return self.val(b, e),
                (Err(k), Some(b)) => { let f = self.v(b, e)?.fun()?; let n = match &f.c { Corpo::Fecha(a, ..) => a.ps.len(), _ => 1 }; return self.chama(&f, if n == 0 { vec![] } else { vec![P::ok(erro_reg(&k))] }) } (Err(k), None) => reg(vec![("HasError", M::Log(true)), ("Error", erro_reg(&k))]),
            },
            X::Erro(a) => { let m = self.v(a, e)?; return Err(self.vira_erro(&m)?) } X::Fora(k, x) => { let n = Rc::new(Esc { nomes: RefCell::new(vec![]), pai: Some(e.clone()), sem: Some(k.clone()) }); return self.val(x, &n) } X::Falta => return expr("valor não informado (...)"),
            X::E(a, t) => { let m = self.v(a, e)?; M::Log(self.tipo(t, e)?.aceita(&m)) } X::Como(a, t) => { let m = self.val(a, e)?; let t = self.tipo(t, e)?; if !t.aceita(&m) { return Err(E::det("Expression.Error", format!("não dá para converter um valor do tipo {} para {}", m.nome_t(), t.nome()), m)) } m }
            X::Tipo(t) => M::Tipo(self.tipo(t, e)?),
        })
    }
    pub fn vira_erro(&self, m: &M) -> R<Box<E>> { Ok(match m { M::Txt(s) => E::novo("Expression.Error", &**s), M::Nulo => E::novo("Expression.Error", "erro"), M::Reg(r) => { let g = |k: &str| -> R<M> { r.iter().find(|c| &*c.0 == k).map(|c| self.f(&c.1)).unwrap_or(Ok(M::Nulo)) }; let mut msg = g("Message")?.txt().map(|s| s.to_string()).unwrap_or_default(); if let (M::Txt(f), M::Lista(l)) = (g("Message.Format")?, g("Message.Parameters")?) { msg = f.to_string(); for (i, x) in self.todos(&l)?.iter().enumerate() { msg = msg.replace(&format!("#{{{i}}}"), &nativas::texto_de(x, self.cul)) } } Box::new(E { razao: g("Reason")?.txt().unwrap_or_else(|_| "Expression.Error".into()), msg, det: g("Detail")? }) } m => return m.nao("texto ou registro de erro") }) }
    pub fn campo(&self, m: &M, k: &str, q: bool) -> R<M> {
        match m.nu() { M::Reg(r) => match r.iter().find(|c| &*c.0 == k) { Some(c) => self.forca(&c.1), None if q => Ok(M::Nulo), None => Err(E::det("Expression.Error", format!("o registro não tem o campo '{k}'"), m.clone())) }, M::Tab(t) => match t.cols.iter().position(|c| &**c == k) { Some(i) => Ok(M::Lista(Rc::new(t.rows.iter().map(|r| r[i].clone()).collect()))), None if q => Ok(M::Nulo), None => expr(format!("a tabela não tem a coluna '{k}'")) }, M::Nulo if q => Ok(M::Nulo), m => m.nao(&format!("registro ou tabela (campo '{k}')")) }
    }
    pub fn item(&self, m: &M, i: &M, q: bool) -> R<M> {
        match (m.nu(), i.nu()) {
            (M::Nulo, _) if q => Ok(M::Nulo), (M::Lista(l), M::Num(_)) => match l.get(i.pos()?) { Some(p) => self.forca(p), None if q => Ok(M::Nulo), None => expr("a lista não tem itens suficientes") },
            (M::Tab(t), M::Num(_)) => match t.rows.get(i.pos()?) { Some(r) => Ok(linha(t, r)), None if q => Ok(M::Nulo), None => expr("a tabela não tem linhas suficientes") },
            (M::Tab(t), M::Reg(k)) => { let ix = k.iter().map(|c| col(t, &c.0)).collect::<R<Vec<_>>>()?; let vs = k.iter().map(|c| self.f(&c.1)).collect::<R<Vec<_>>>()?; let mut a = None; for r in t.rows.iter() { let mut ok = true; for (i, v) in ix.iter().zip(&vs) { if !self.igual(&self.f(&r[*i])?, v)? { ok = false; break } } if ok { if a.is_some() { return expr("a chave achou mais de uma linha na tabela") } a = Some(linha(t, r)) } } match a { Some(m) => Ok(m), None if q => Ok(M::Nulo), None => expr("a chave não achou nenhuma linha na tabela") } }
            (M::Lista(_) | M::Tab(_), i) => i.nao("número (posição)"), (m, _) => m.nao("lista ou tabela"),
        }
    }
    pub fn chama(&self, f: &Rc<F>, a: Vec<P>) -> R<M> {
        self.conta(1)?; if self.fundo.get() > 3000 { return expr("a avaliação ficou funda demais (recursão sem fim?)") }
        match &f.c {
            Corpo::Nat(g) => self.nat(g, &[], &a), Corpo::Par(g, pre) => self.nat(g, pre, &a),
            Corpo::Fecha(s, x, e) => {
                let min = s.ps.iter().filter(|p| !p.2).count(); if a.len() < min || a.len() > s.ps.len() { return expr(format!("a função recebe {} argumentos, veio {}", if min == s.ps.len() { min.to_string() } else { format!("de {min} a {}", s.ps.len()) }, a.len())) }
                let mut v: Vec<(Nome, P)> = Vec::with_capacity(s.ps.len()); let mut it = a.into_iter(); for (n, tp, opc) in &s.ps { let p = it.next().unwrap_or_else(|| P::ok(M::Nulo)); if !s.cada { let m = self.forca(&p)?; if let Some(tp) = tp { let tp = self.tipo(tp, e)?; if !tp.aceita(&m) && !(*opc && m.nulo()) { return Err(E::det("Expression.Error", format!("o parâmetro '{n}' espera {}, veio {}", tp.nome(), m.nome_t()), m)) } } } v.push((n.clone(), p)) }
                let r = self.val(x, &esc(e, v))?; if let Some(tp) = &s.ret { let tp = self.tipo(tp, e)?; if !tp.aceita(&r) { return Err(E::det("Expression.Error", format!("a função devolveu {} e prometia {}", r.nome_t(), tp.nome()), r)) } } Ok(r)
            }
        }
    }
    fn nat(&self, g: &'static nativas::Nat, pre: &[M], a: &[P]) -> R<M> {
        let (min, max) = (g.min.saturating_sub(pre.len()), g.max - pre.len()); if a.len() < min || a.len() > max { return expr(format!("{} recebe {} argumentos, veio {}", g.nome, if min == max { min.to_string() } else if max > 90 { format!("{min} ou mais") } else { format!("de {min} a {max}") }, a.len())) }
        let mut v = pre.to_vec(); for p in a { v.push(if g.modo == 'c' { self.forca(p)? } else { self.f(p)? }) } if g.modo == 'n' && v.first().is_some_and(M::nulo) { return Ok(M::Nulo) }
        let k = self.fundo.get(); self.fundo.set(k + 1); let r = (g.f)(self, &v); self.fundo.set(k); r
    }
    /// Quantos argumentos a função exige (serve para saber se é chave ou comparação).
    /// Nome, tipo e se é opcional, para montar o formulário de chamada.
    pub fn parametros(&self, f: &F) -> Vec<(Nome, Ty, bool)> { if let Some(Ty::FunT(t)) = &f.tipo { return t.0.clone() } match &f.c { Corpo::Fecha(s, ..) => s.ps.iter().map(|(n, t, o)| (n.clone(), t.as_ref().and_then(|t| self.tipo(t, &self.raiz).ok()).unwrap_or(Ty::Any), *o)).collect(), Corpo::Nat(g) | Corpo::Par(g, _) => (0..g.max.min(8)).map(|i| (format!("arg{}", i + 1).into(), Ty::Any, i >= g.min)).collect() } }
    pub fn aridade(&self, f: &Rc<F>) -> usize { match &f.c { Corpo::Fecha(s, ..) => s.ps.len(), Corpo::Nat(g) => g.min, Corpo::Par(g, p) => g.min.saturating_sub(p.len()) } }
    /// Chama com valores prontos e devolve sem metadados.
    pub fn ch(&self, f: &Rc<F>, a: &[M]) -> R<M> { let n = match &f.c { Corpo::Fecha(s, ..) => s.ps.len().max(1), Corpo::Nat(g) => g.max, Corpo::Par(g, p) => g.max - p.len() }; let r = self.chama(f, a.iter().take(n).cloned().map(P::ok).collect())?; Ok(match &r { M::Meta(_) => r.nu().clone(), _ => r }) }
    pub fn sim(&self, f: &Rc<F>, a: M) -> R<bool> { match self.ch(f, &[a])? { M::Log(b) => Ok(b), M::Nulo => Ok(false), m => m.nao("lógico") } }
    pub fn tipo(&self, x: &Rc<Tx>, e: &Env) -> R<Ty> {
        Ok(match &**x { Tx::Fixo(t) => t.clone(), Tx::Nulavel(t) => match self.tipo(t, e)? { t @ (Ty::Nul(_) | Ty::Any | Ty::Nulo) => t, t => Ty::Nul(Rc::new(t)) }, Tx::Lista(t) => Ty::Lista(Rc::new(self.tipo(t, e)?)), Tx::Reg(v, a) => Ty::Reg(Rc::new(v.iter().map(|(n, t, o)| Ok((n.clone(), self.tipo(t, e)?, *o))).collect::<R<_>>()?), *a), Tx::Tab(v, None) => Ty::Tab(Rc::new(v.iter().map(|(n, t, _)| Ok((n.clone(), self.tipo(t, e)?))).collect::<R<_>>()?)), Tx::Tab(_, Some(x)) => match self.v(x, e)?.tip()? { Ty::Reg(r, _) => Ty::Tab(Rc::new(r.iter().map(|c| (c.0.clone(), c.1.clone())).collect())), t => return expr(format!("o tipo de linha precisa ser um registro, veio {}", t.nome())) }, Tx::Fun(v, r) => Ty::FunT(Rc::new((v.iter().map(|(n, t, o)| Ok((n.clone(), self.tipo(t, e)?, *o))).collect::<R<_>>()?, self.tipo(r, e)?))), Tx::Expr(x) => self.v(x, e)?.tip()? })
    }
    pub fn junta(&self, a: &M, b: &M) -> R<M> { let (a, b) = (a.reg()?, b.reg()?); let mut o: Campos = (*a).clone(); for (k, v) in b.iter() { match o.iter_mut().find(|c| c.0 == *k) { Some(c) => c.1 = v.clone(), None => o.push((k.clone(), v.clone())) } } Ok(M::Reg(Rc::new(o))) }
    pub fn igual(&self, a: &M, b: &M) -> R<bool> {
        self.conta(1)?; Ok(match (a.nu(), b.nu()) {
            (M::Nulo, M::Nulo) => true, (M::Lista(a), M::Lista(b)) => { if a.len() != b.len() { return Ok(false) } for (x, y) in a.iter().zip(b.iter()) { if !self.igual(&self.f(x)?, &self.f(y)?)? { return Ok(false) } } true }
            (M::Reg(a), M::Reg(b)) => { if a.len() != b.len() { return Ok(false) } for (k, x) in a.iter() { let Some(y) = b.iter().find(|c| c.0 == *k) else { return Ok(false) }; if !self.igual(&self.f(x)?, &self.f(&y.1)?)? { return Ok(false) } } true }
            (M::Tab(a), M::Tab(b)) => { if a.cols.len() != b.cols.len() || a.rows.len() != b.rows.len() { return Ok(false) } let mut ix = vec![]; for c in a.cols.iter() { match b.cols.iter().position(|d| d == c) { Some(i) => ix.push(i), None => return Ok(false) } } for (r, s) in a.rows.iter().zip(b.rows.iter()) { for (x, i) in r.iter().zip(&ix) { if !self.igual(&self.f(x)?, &self.f(&s[*i])?)? { return Ok(false) } } } true }
            (M::Fun(a), M::Fun(b)) => Rc::ptr_eq(a, b), (M::Tipo(a), M::Tipo(b)) => a == b, (a, b) => mesma(a, b).is_some_and(|o| o.is_eq()),
        })
    }
    pub fn bin(&self, o: &str, a: &M, b: &M) -> R<M> {
        let nao = || -> R<M> { Err(E::det("Expression.Error", format!("não dá para aplicar o operador {o} aos tipos {} e {}", a.nome_t(), b.nome_t()), reg(vec![("Operator", t(o)), ("Left", a.clone()), ("Right", b.clone())]))) };
        match o { "=" => return Ok(M::Log(self.igual(a, b)?)), "<>" => return Ok(M::Log(!self.igual(a, b)?)), _ => {} } if a.nulo() || b.nulo() { return if o == "&" { Ok(match (a, b) { (M::Lista(_) | M::Reg(_) | M::Tab(_), _) | (_, M::Lista(_) | M::Reg(_) | M::Tab(_)) => return nao(), _ => M::Nulo }) } else { Ok(M::Nulo) } }
        if let "<" | ">" | "<=" | ">=" = o { let (M::Log(_) | M::Num(_) | M::Txt(_) | M::Data(_) | M::Hora(_) | M::DataHora(_) | M::Fuso(..) | M::Dur(_) | M::Bin(_)) = a else { return nao() }; return match mesma(a, b) { Some(k) => Ok(M::Log(match o { "<" => k.is_lt(), ">" => k.is_gt(), "<=" => k.is_le(), _ => k.is_ge() })), None if matches!((a, b), (M::Num(_), M::Num(_))) => Ok(M::Log(false)), None => nao() } }
        let dv = |x: f64| -> R<Duration> { if !x.is_finite() || x.abs() > 9e14 { return expr("duração fora do limite") } Ok(Duration::microseconds((x * 1e6).round() as i64)) }; let seg = |d: &Duration| d.num_microseconds().unwrap_or(i64::MAX) as f64 / 1e6; let fora = || E::novo("Expression.Error", "a data ficou fora do limite");
        Ok(match (o, a, b) {
            ("+", M::Num(a), M::Num(b)) => M::Num(a + b), ("-", M::Num(a), M::Num(b)) => M::Num(a - b), ("*", M::Num(a), M::Num(b)) => M::Num(a * b), ("/", M::Num(a), M::Num(b)) => M::Num(a / b),
            ("+", M::Dur(a), M::Dur(b)) => M::Dur(*a + *b), ("-", M::Dur(a), M::Dur(b)) => M::Dur(*a - *b), ("*", M::Dur(d), M::Num(k)) | ("*", M::Num(k), M::Dur(d)) => M::Dur(dv(seg(d) * k)?), ("/", M::Dur(d), M::Num(k)) => M::Dur(dv(seg(d) / k)?), ("/", M::Dur(a), M::Dur(b)) => M::Num(seg(a) / seg(b)),
            ("+" | "-", M::Data(_) | M::DataHora(_) | M::Fuso(..) | M::Hora(_), M::Dur(d)) => { let d = if o == "-" { -*d } else { *d }; match a { M::Data(x) => M::Data(meia(*x).checked_add_signed(d).ok_or_else(fora)?.date()), M::DataHora(x) => M::DataHora(x.checked_add_signed(d).ok_or_else(fora)?), M::Fuso(x, z) => M::Fuso(x.checked_add_signed(d).ok_or_else(fora)?, *z), M::Hora(x) => M::Hora(x.overflowing_add_signed(d).0), _ => unreachable!() } } ("+", M::Dur(_), M::Data(_) | M::DataHora(_) | M::Fuso(..) | M::Hora(_)) => return self.bin(o, b, a),
            ("-", M::Data(a), M::Data(b)) => M::Dur(*a - *b), ("-", M::DataHora(a), M::DataHora(b)) => M::Dur(*a - *b), ("-", M::Hora(a), M::Hora(b)) => M::Dur(*a - *b), ("-", M::Fuso(a, x), M::Fuso(b, y)) => M::Dur((*a - Duration::minutes(*x as i64)) - (*b - Duration::minutes(*y as i64))),
            ("&", M::Txt(a), M::Txt(b)) => M::Txt(format!("{a}{b}").into()), ("&", M::Data(d), M::Hora(h)) => M::DataHora(d.and_time(*h)), ("&", M::Lista(a), M::Lista(b)) => M::Lista(Rc::new(a.iter().chain(b.iter()).cloned().collect())), ("&", M::Reg(_), M::Reg(_)) => self.junta(a, b)?, ("&", M::Tab(a), M::Tab(b)) => nativas::empilha(&[a.clone(), b.clone()], None)?, ("&", M::Bin(a), M::Bin(b)) => M::Bin(Rc::new([a.as_slice(), b.as_slice()].concat())),
            _ => return nao(),
        })
    }
}
pub fn erro_reg(e: &E) -> M { reg(vec![("Reason", M::Txt(e.razao.clone())), ("Message", t(&e.msg)), ("Detail", e.det.clone())]) }
pub fn linha(t: &Tb, r: &Linha) -> M { M::Reg(Rc::new(t.cols.iter().cloned().zip(r.iter().cloned()).collect())) }
pub fn col(t: &Tb, n: &str) -> R<usize> { t.cols.iter().position(|c| &**c == n).ok_or_else(|| E::det("Expression.Error", format!("a tabela não tem a coluna '{n}'"), M::Txt(n.into()))) }
