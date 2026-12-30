//! Cálculos visuais: fórmulas guardadas no visual, feitas sobre os números que ele já mostra, com eixos, níveis e reinício.
use super::{consulta::{agrupar, lista, Dim, Valor}, dax::{self, Cx, Ev}, modelo::igual, tabela::{agrega, ord, V}};
use crate::{lang::{parse, Ast, Lang}, txt};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use std::{cell::RefCell, collections::HashMap};

/// Tudo que o visual mostra, com os subtotais: chaves das linhas e das colunas em ordem natural e os valores de cada cruzamento.
pub struct Malha { lin: Vec<Vec<u32>>, col: Vec<Vec<u32>>, rl: Vec<Vec<V>>, rc: Vec<Vec<V>>, nl: Vec<String>, nc: Vec<String>, campos: Vec<String>, v: HashMap<(usize, usize, usize), V>, calc: Vec<(String, std::result::Result<Ast, String>)>, il: HashMap<Vec<u32>, usize>, ic: HashMap<Vec<u32>, usize>, feito: RefCell<HashMap<(usize, usize, usize), std::result::Result<V, String>>>, pilha: RefCell<Vec<(usize, usize, usize)>> }
pub struct Calculo { pub nome: String, pub fmt: String, pub oculto: bool }
pub fn calculos(v: &Value) -> Vec<Calculo> { lista(v, "calculos").iter().map(|c| Calculo { nome: txt(c, "nome").into(), fmt: txt(c, "formato").into(), oculto: c["oculto"] == true }).collect() }

/// Só a escrita; o resultado depende do visual.
pub fn confere(f: &str) -> Result<()> { if f.trim().is_empty() { bail!("escreva a fórmula") } parse(&eixos_juntos(f), Lang::Dax).map(|_| ()) }
/// "ROWS COLUMNS" são dois eixos juntos: vira um nome só antes de ler a fórmula.
fn eixos_juntos(f: &str) -> String {
    let (mut o, mut fora) = (String::new(), true); let mut pal: Vec<&str> = vec![]; let mut i = 0; let b = f.as_bytes();
    while i < f.len() { let c = f[i..].chars().next().unwrap_or(' '); if c == '"' { fora = !fora } if fora && (c.is_alphabetic() || c == '_') { let mut j = i; while j < f.len() && f[j..].chars().next().is_some_and(|c| c.is_alphanumeric() || c == '_') { j += f[j..].chars().next().map_or(1, char::len_utf8) } let w = &f[i..j]; let u = w.to_uppercase(); if (u == "ROWS" || u == "COLUMNS") && pal.last().is_some_and(|p| *p != u && (*p == "ROWS" || *p == "COLUMNS")) { while o.ends_with(char::is_whitespace) { o.pop(); } o += &u; pal.clear() } else { o += w; pal = match u.as_str() { "ROWS" => vec!["ROWS"], "COLUMNS" => vec!["COLUMNS"], _ => vec![] } } i = j } else { if !c.is_whitespace() { pal.clear() } o.push(c); i += c.len_utf8() } }
    let _ = b; o
}

type Cel = (usize, usize);
#[derive(Clone, Copy, PartialEq)]
enum Eixo { L, C, LC, CL }
fn eixo_de(n: &str) -> Option<Result<Eixo>> { Some(Ok(match n.to_uppercase().as_str() { "ROWS" => Eixo::L, "COLUMNS" => Eixo::C, "ROWSCOLUMNS" => Eixo::LC, "COLUMNSROWS" => Eixo::CL, x if x.contains("ROWPAGES") => return Some(Err(anyhow!("ROWPAGES precisa de múltiplos pequenos, que este visual não tem"))), _ => return None })) }
/// Opções comuns das funções de eixo: eixo, ordem, vazios e reinício, em qualquer posição.
struct Op<'a> { eixo: Eixo, ordem: Vec<(&'a Ast, bool)>, vazios: u8, reini: i64, nums: Vec<i64>, logico: Option<bool> }

impl Malha {
    #[allow(clippy::too_many_arguments)]
    pub fn nova(ev: &Ev, cx: &Cx, visual: &Value, ld: &[Dim], cd: &[Dim], vals: &[Valor], pos: &[Value]) -> Result<Malha> {
        let mut m = Malha { lin: vec![], col: vec![], rl: vec![], rc: vec![], nl: ld.iter().map(|d| d.nome.clone()).collect(), nc: cd.iter().map(|d| d.nome.clone()).collect(), campos: vals.iter().map(|v| v.nome.clone()).collect(), v: HashMap::new(), calc: lista(visual, "calculos").iter().map(|c| (txt(c, "nome").to_owned(), parse(&eixos_juntos(txt(c, "formula")), Lang::Dax).map_err(|e| format!("{e:#}")))).collect(), il: HashMap::new(), ic: HashMap::new(), feito: Default::default(), pilha: Default::default() };
        let nada = json!({}); let chaves = |ev: &Ev, ds: &[Dim]| -> Result<Vec<Vec<u32>>> { let mut o = vec![vec![]]; for d in 1..=ds.len() { o.extend(agrupar(ev, cx, &ds[..d], vals, if d == ds.len() { pos } else { &[] }, &nada, 200_000)?.into_iter().map(|l| l.k)) } Ok(o) };
        m.lin = chaves(ev, ld)?; m.col = chaves(ev, cd)?; let rot = |ds: &[Dim], ks: &[Vec<u32>]| ks.iter().map(|k| k.iter().zip(ds).map(|(k, d)| ev.dv(d, *k).clone()).collect()).collect(); m.rl = rot(ld, &m.lin); m.rc = rot(cd, &m.col);
        m.il = m.lin.iter().cloned().enumerate().map(|(i, k)| (k, i)).collect(); m.ic = m.col.iter().cloned().enumerate().map(|(i, k)| (k, i)).collect();
        for a in 0..=ld.len() { for b in 0..=cd.len() { let ds: Vec<Dim> = ld[..a].iter().chain(&cd[..b]).cloned().collect(); for l in agrupar(ev, cx, &ds, vals, &[], &nada, 400_000)? { if let (Some(&r), Some(&c)) = (m.il.get(&l.k[..a]), m.ic.get(&l.k[a..])) { for (i, x) in l.v.into_iter().enumerate() { m.v.insert((r, c, i), x); } } } } }
        Ok(m)
    }
    /// Valor do cálculo `i` no cruzamento das chaves; vazio quando o cruzamento não existe.
    pub fn em(&self, ev: &Ev, l: &[u32], c: &[u32], i: usize) -> Result<V> { match (self.il.get(l), self.ic.get(c)) { (Some(&r), Some(&c)) => self.valor(ev, (r, c), self.campos.len() + i), _ => Ok(V::Null) } }
    fn valor(&self, ev: &Ev, (r, c): Cel, f: usize) -> Result<V> {
        let nb = self.campos.len(); if f < nb { return Ok(self.v.get(&(r, c, f)).cloned().unwrap_or(V::Null)) }
        let k = (r, c, f); if let Some(x) = self.feito.borrow().get(&k) { return x.clone().map_err(|e| anyhow!("{e}")) }
        let (n, a) = &self.calc[f - nb]; let a = a.as_ref().map_err(|e| anyhow!("cálculo {n}: {e}"))?; if self.pilha.borrow().contains(&k) { bail!("o cálculo {n} depende dele mesmo") } if self.pilha.borrow().len() > 300 { bail!("cálculos encadeados demais") }
        self.pilha.borrow_mut().push(k); let x = self.avalia(ev, a, &[(r, c)], (r, c)); self.pilha.borrow_mut().pop(); let x = x.map_err(|e| format!("cálculo {n}: {e:#}")); self.feito.borrow_mut().insert(k, x.clone()); x.map_err(|e| anyhow!("{e}"))
    }
    fn campo(&self, n: &str) -> Option<usize> { self.campos.iter().position(|x| igual(x, n)).or_else(|| self.calc.iter().position(|x| igual(&x.0, n)).map(|i| i + self.campos.len())) }
    /// (na linha?, posição) da coluna que agrupa.
    fn dim(&self, a: &Ast) -> Option<(bool, usize)> { let Ast::Col(_, n) = a else { return None }; self.nl.iter().position(|x| igual(x, n)).map(|i| (true, i)).or_else(|| self.nc.iter().position(|x| igual(x, n)).map(|i| (false, i))) }
    fn avalia(&self, ev: &Ev, a: &Ast, set: &[Cel], cur: Cel) -> Result<V> { match a { Ast::Num(n) => return Ok(V::Num(*n)), Ast::Str(s) => return Ok(V::Str(s.as_str().into())), _ => {} } dax::constante(ev, &self.reduz(ev, a, set, cur)?) }
    /// Troca tudo que depende do visual por constantes; o que sobra é DAX comum.
    fn reduz(&self, ev: &Ev, a: &Ast, set: &[Cel], cur: Cel) -> Result<Ast> {
        let l = |v: &[Ast]| v.iter().map(|x| self.reduz(ev, x, set, cur)).collect::<Result<Vec<_>>>();
        Ok(match a {
            Ast::Col(_, n) => {
                if let Some(f) = self.campo(n) { return Ok(cte(&match set { [] => V::Null, [c] => self.valor(ev, *c, f)?, _ => bail!("[{n}] tem vários valores aqui; use SUM, MAX ou outra agregação") })) }
                if let Some((lin, i)) = self.dim(a) { let mut o: Option<V> = None; for (r, c) in set { let x = if lin { self.rl[*r].get(i) } else { self.rc[*c].get(i) }.cloned().unwrap_or(V::Null); if o.as_ref().is_some_and(|y| *y != x) { bail!("[{n}] tem vários valores aqui") } o = Some(x) } return Ok(cte(&o.unwrap_or(V::Null))) }
                bail!("[{n}] não está no visual; um cálculo visual só enxerga os campos do próprio visual")
            }
            Ast::Call(f, v) => { if let Some(x) = self.chama(ev, &f.to_uppercase(), v, set, cur)? { cte(&x) } else { Ast::Call(f.clone(), l(v)?) } }
            Ast::List(v) => Ast::List(l(v)?), Ast::Un(o, x) => Ast::Un(o, Box::new(self.reduz(ev, x, set, cur)?)), Ast::Bin(o, x, y) => Ast::Bin(o, Box::new(self.reduz(ev, x, set, cur)?), Box::new(self.reduz(ev, y, set, cur)?)),
            // variável é calculada uma vez, no ponto em que foi escrita
            Ast::Var(vs, r) => { let mut m: Vec<(String, Ast)> = vec![]; for (n, x) in vs { let x = cte(&self.avalia(ev, &poe(x, &m), set, cur)?); m.push((n.clone(), x)) } self.reduz(ev, &poe(r, &m), set, cur)? }
            _ => a.clone(),
        })
    }
    fn nivel(&self, c: Cel, lin: bool) -> usize { if lin { self.lin[c.0].len() } else { self.col[c.1].len() } }
    fn opcoes<'a>(&self, f: &str, v: &'a [Ast]) -> Result<Op<'a>> {
        let mut o = Op { eixo: Eixo::L, ordem: vec![], vazios: 0, reini: 0, nums: vec![], logico: None }; let mut eixo = false;
        for x in v { match x {
            Ast::Id(n) if n.eq_ignore_ascii_case("blank") => {} Ast::Id(n) if n.eq_ignore_ascii_case("true") => o.logico = Some(true), Ast::Id(n) if n.eq_ignore_ascii_case("false") => o.logico = Some(false),
            Ast::Id(n) => match n.to_uppercase().as_str() { "NONE" => o.reini = 0, "LOWESTPARENT" => o.reini = -1, "HIGHESTPARENT" => o.reini = 1, "DEFAULT" => o.vazios = 0, "FIRST" => o.vazios = 1, "LAST" => o.vazios = 2, _ => match eixo_de(n) { Some(e) => { if eixo { bail!("{f}: há dois eixos; escreva ROWS COLUMNS sem vírgula") } o.eixo = e?; eixo = true } None => bail!("{f}: não reconheço '{n}'") } },
            Ast::Num(n) => if eixo { o.reini = *n as i64 } else { o.nums.push(*n as i64) }, Ast::Un("-", n) => if let Ast::Num(n) = &**n { if eixo { o.reini = -*n as i64 } else { o.nums.push(-*n as i64) } } else { bail!("{f}: esperava um número constante") },
            Ast::Call(n, l) if n.eq_ignore_ascii_case("orderby") => { let mut i = 0; while i < l.len() { let d = matches!(l.get(i + 1), Some(Ast::Id(x)) if x.eq_ignore_ascii_case("desc")); let tem = d || matches!(l.get(i + 1), Some(Ast::Id(x)) if x.eq_ignore_ascii_case("asc")); o.ordem.push((&l[i], d)); i += 1 + tem as usize } }
            Ast::Call(n, l) if n.eq_ignore_ascii_case("true") && l.is_empty() => o.logico = Some(true), Ast::Call(n, l) if n.eq_ignore_ascii_case("false") && l.is_empty() => o.logico = Some(false),
            Ast::Col(..) => { let (_, i) = self.dim(x).ok_or_else(|| anyhow!("{f}: o reinício precisa ser uma coluna do visual"))?; o.reini = i as i64 + 1 }
            _ => bail!("{f}: argumento inesperado"),
        } }
        Ok(o)
    }
    /// Células do mesmo nível ao longo do eixo, já na ordem, e a posição da atual.
    fn fila(&self, ev: &Ev, o: &Op, cur: Cel) -> Result<(Vec<Cel>, usize)> {
        let irmas = |lin: bool| -> Vec<usize> { let (ks, eu) = if lin { (&self.lin, cur.0) } else { (&self.col, cur.1) }; let d = ks[eu].len(); if o.reini > 0 && d as i64 <= o.reini { return vec![eu] } let p = if o.reini > 0 { o.reini as usize } else if o.reini < 0 { (d as i64 + o.reini).max(0) as usize } else { 0 }; (0..ks.len()).filter(|&i| ks[i].len() == d && ks[i][..p] == ks[eu][..p]).collect() };
        let mut v: Vec<Cel> = match o.eixo { Eixo::L => irmas(true).into_iter().map(|r| (r, cur.1)).collect(), Eixo::C => irmas(false).into_iter().map(|c| (cur.0, c)).collect(), Eixo::LC => { let l = irmas(true); irmas(false).into_iter().flat_map(|c| l.iter().map(move |r| (*r, c)).collect::<Vec<_>>()).collect() } Eixo::CL => { let l = irmas(false); irmas(true).into_iter().flat_map(|r| l.iter().map(move |c| (r, *c)).collect::<Vec<_>>()).collect() } };
        if !o.ordem.is_empty() { let mut k = vec![]; for c in v { k.push((o.ordem.iter().map(|(x, _)| self.avalia(ev, x, &[c], c)).collect::<Result<Vec<_>>>()?, c)) } let vz = o.vazios; k.sort_by(|a, b| a.0.iter().zip(&b.0).zip(&o.ordem).map(|((x, y), (_, d))| { let (nx, ny) = (matches!(x, V::Null), matches!(y, V::Null)); if vz > 0 && nx != ny { return if nx == (vz == 1) { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater } } let r = zero(x, y); if *d { r.reverse() } else { r } }).find(|r| r.is_ne()).unwrap_or(std::cmp::Ordering::Equal)); v = k.into_iter().map(|x| x.1).collect() }
        let i = v.iter().position(|x| *x == cur).unwrap_or(0); Ok((v, i))
    }
    /// Sobe ou desce de nível a partir da célula atual.
    fn navega(&self, f: &str, v: &[Ast], cur: Cel) -> Result<Vec<Cel>> {
        let desce = f.starts_with("EXPAND"); let tudo = f.ends_with("ALL"); let mut alvo: Vec<(bool, usize)> = vec![]; // (linha?, nível de chegada)
        match v.first() {
            Some(Ast::Id(n)) => { let e = eixo_de(n).ok_or_else(|| anyhow!("{f}: esperava ROWS, COLUMNS ou colunas do visual"))??; let k = match v.get(1) { Some(Ast::Num(x)) if !tudo && *x >= 1.0 => *x as usize, None => 1, _ => bail!("{f}: o número de níveis precisa ser uma constante maior que zero") };
                for lin in match e { Eixo::L => vec![true], Eixo::C => vec![false], _ => vec![true, false] } { let d = self.nivel(cur, lin); let mx = if lin { self.nl.len() } else { self.nc.len() }; alvo.push((lin, match (desce, tudo) { (true, true) => mx, (true, _) => (d + k).min(mx), (_, true) => 0, _ => d.saturating_sub(k) })) } }
            Some(Ast::Col(..)) if !tudo => for x in v { let (lin, i) = self.dim(x).ok_or_else(|| anyhow!("{f}: a coluna precisa estar no visual"))?; let d = alvo.iter().find(|a| a.0 == lin).map_or(self.nivel(cur, lin), |a| a.1); let n = if desce { d.max(i + 1) } else { d.min(i) }; alvo.retain(|a| a.0 != lin); alvo.push((lin, n)) },
            _ => bail!("{f}: informe ROWS, COLUMNS ou colunas do visual"),
        }
        let anda = |lin: bool| -> Vec<usize> { let (ks, eu) = if lin { (&self.lin, cur.0) } else { (&self.col, cur.1) }; let Some((_, n)) = alvo.iter().find(|a| a.0 == lin) else { return vec![eu] }; let k = &ks[eu]; if *n <= k.len() { let ix = if lin { &self.il } else { &self.ic }; ix.get(&k[..*n]).copied().into_iter().collect() } else { (0..ks.len()).filter(|&i| ks[i].len() == *n && ks[i][..k.len()] == k[..]).collect() } };
        let cs = anda(false); Ok(anda(true).into_iter().flat_map(|r| cs.iter().map(move |c| (r, *c)).collect::<Vec<_>>()).filter(|c| desce && self.v_tem(*c) || !desce).collect())
    }
    fn v_tem(&self, (r, c): Cel) -> bool { self.campos.is_empty() || (0..self.campos.len()).any(|i| self.v.get(&(r, c, i)).is_some_and(|x| !matches!(x, V::Null))) }
    /// Células devolvidas por uma função de janela ou de navegação, para CALCULATE e as funções terminadas em X.
    fn celulas(&self, ev: &Ev, a: &Ast, cur: Cel) -> Result<Vec<Cel>> {
        let (f, v) = match a { Ast::Id(n) if eixo_de(n).is_some() => ("RANGE*".to_owned(), std::slice::from_ref(a)), Ast::Call(f, v) => (f.to_uppercase(), &v[..]), _ => bail!("esperava uma janela, como RANGE, WINDOW, OFFSET, INDEX ou um eixo") };
        if f.starts_with("COLLAPSE") || f.starts_with("EXPAND") { return self.navega(&f, v, cur) }
        let abs = |i: usize| matches!(v.get(i), Some(Ast::Id(x)) if x.eq_ignore_ascii_case("abs")); let rel = |i: usize| matches!(v.get(i), Some(Ast::Id(x)) if x.eq_ignore_ascii_case("rel")); let cn = |i: usize| match v.get(i) { Some(Ast::Num(n)) => Ok(*n as i64), Some(Ast::Un("-", n)) if matches!(**n, Ast::Num(_)) => { let Ast::Num(n) = **n else { unreachable!() }; Ok(-n as i64) } _ => Err(anyhow!("{f}: esperava um número constante")) };
        Ok(match &*f {
            "RANGE*" => self.fila(ev, &self.opcoes("eixo", v)?, cur)?.0,
            "RANGE" => { let n = cn(0)?; let o = self.opcoes(&f, &v[1..])?; let (l, i) = self.fila(ev, &o, cur)?; let i = i as i64; let k = (!o.logico.unwrap_or(true)) as i64; let (a, b) = if n < 0 { (i + n, i - k) } else { (i + k, i + n) }; pega(&l, a, b) }
            "OFFSET" => { let n = cn(0)?; let (l, i) = self.fila(ev, &self.opcoes(&f, &v[1..])?, cur)?; let p = i as i64 + n; pega(&l, p, p) }
            "INDEX" => { let n = cn(0)?; let (l, _) = self.fila(ev, &self.opcoes(&f, &v[1..])?, cur)?; let p = if n > 0 { n - 1 } else { l.len() as i64 + n }; pega(&l, p, p) }
            "WINDOW" => { let a = cn(0)?; let i1 = 1 + (abs(1) || rel(1)) as usize; let b = cn(i1)?; let i2 = i1 + 1 + (abs(i1 + 1) || rel(i1 + 1)) as usize; let (l, i) = self.fila(ev, &self.opcoes(&f, v.get(i2..).unwrap_or(&[]))?, cur)?; let p = |n: i64, ab: bool| if ab { if n > 0 { n - 1 } else { l.len() as i64 + n } } else { i as i64 + n }; pega(&l, p(a, abs(1)), p(b, abs(i1 + 1))) }
            _ => bail!("{f} não devolve uma janela do visual"),
        })
    }
    fn agrega(&self, ev: &Ev, op: &str, x: &Ast, cs: &[Cel]) -> Result<V> { let v = cs.iter().map(|c| self.avalia(ev, x, &[*c], *c)).collect::<Result<Vec<_>>>()?; let r = agrega(op, v.iter())?; Ok(if op == "contagem" && matches!(r, V::Num(0.0)) { V::Null } else { r }) }
    fn chama(&self, ev: &Ev, f: &str, v: &[Ast], set: &[Cel], cur: Cel) -> Result<Option<V>> {
        let arg = |i: usize| v.get(i).ok_or_else(|| anyhow!("{f}: faltam argumentos")); let um = |set: &[Cel]| set.first().copied().unwrap_or(cur);
        const OPS: &[(&str, &str)] = &[("SUM", "soma"), ("AVERAGE", "media"), ("MIN", "minimo"), ("MAX", "maximo"), ("COUNT", "contagem"), ("COUNTA", "contagem"), ("MEDIAN", "mediana"), ("DISTINCTCOUNT", "distintos")];
        if v.len() == 1 { if let Some((_, op)) = OPS.iter().find(|x| x.0 == f) { return Ok(Some(self.agrega(ev, op, &v[0], set)?)) } }
        if let Some((_, op)) = f.strip_suffix('X').and_then(|n| OPS.iter().find(|x| x.0 == n)) { let cs = self.celulas(ev, arg(0)?, um(set))?; return Ok(Some(self.agrega(ev, op, arg(1)?, &cs)?)) }
        let cur = um(set);
        Ok(Some(match f {
            "COUNTROWS" => match v.first() { None => V::Num(set.len() as f64), Some(x) => V::Num(self.celulas(ev, x, cur)?.len() as f64) },
            "RUNNINGSUM" => { let (l, i) = self.fila(ev, &self.opcoes(f, &v[1.min(v.len())..])?, cur)?; self.agrega(ev, "soma", arg(0)?, &l[..=i])? }
            "MOVINGAVERAGE" => { let o = self.opcoes(f, &v[1.min(v.len())..])?; let n = *o.nums.first().ok_or_else(|| anyhow!("MOVINGAVERAGE: informe quantas linhas entram na média"))?; if n < 1 { bail!("MOVINGAVERAGE: a janela precisa ter pelo menos uma linha") } let (l, i) = self.fila(ev, &o, cur)?; let k = (!o.logico.unwrap_or(true)) as i64; let i = i as i64; self.agrega(ev, "media", arg(0)?, &pega(&l, i - n + 1 - k, i - k))? }
            "PREVIOUS" | "NEXT" => { let o = self.opcoes(f, &v[1.min(v.len())..])?; let n = o.nums.first().copied().unwrap_or(1); let (l, i) = self.fila(ev, &o, cur)?; let p = i as i64 + if f == "NEXT" { n } else { -n }; match pega(&l, p, p)[..] { [c] => self.avalia(ev, arg(0)?, &[c], c)?, _ => V::Null } }
            "FIRST" | "LAST" => { let (l, _) = self.fila(ev, &self.opcoes(f, &v[1.min(v.len())..])?, cur)?; let c = if f == "FIRST" { l[0] } else { l[l.len() - 1] }; self.avalia(ev, arg(0)?, &[c], c)? }
            "COLLAPSE" | "COLLAPSEALL" | "EXPAND" | "EXPANDALL" => { let cs = self.navega(f, &v[1.min(v.len())..], cur)?; if cs.is_empty() { V::Null } else { self.avalia(ev, arg(0)?, &cs, cs[0])? } }
            "CALCULATE" => { let mut cs = vec![cur]; for x in &v[1.min(v.len())..] { let mut n = vec![]; for c in cs { for k in self.celulas(ev, x, c)? { if !n.contains(&k) { n.push(k) } } } cs = n } if cs.is_empty() { V::Null } else { self.avalia(ev, arg(0)?, &cs, cs[0])? } }
            "ISATLEVEL" => { let (lin, i) = self.dim(arg(0)?).ok_or_else(|| anyhow!("ISATLEVEL espera uma coluna do visual"))?; V::Bool(self.nivel(cur, lin) > i) }
            "LOOKUP" | "LOOKUPWITHTOTALS" => {
                let (mut infere, mut fim) = (false, v.len()); if let Some(Ast::Id(x)) = v.last() { if f == "LOOKUP" && x.eq_ignore_ascii_case("inferred") { infere = true; fim -= 1 } else if x.eq_ignore_ascii_case("explicit") { fim -= 1 } }
                let mut pede: Vec<(bool, usize, V)> = vec![]; let mut i = 1; while i + 1 < fim { let (lin, k) = self.dim(&v[i]).ok_or_else(|| anyhow!("{f}: a coluna precisa estar no visual"))?; pede.push((lin, k, self.avalia(ev, &v[i + 1], set, cur)?)); i += 2 } if i != fim || pede.is_empty() { bail!("{f}: os argumentos vêm em pares de coluna e valor") }
                let acha = |lin: bool| -> Vec<usize> { let (rs, eu) = if lin { (&self.rl, cur.0) } else { (&self.rc, cur.1) }; let p: Vec<_> = pede.iter().filter(|x| x.0 == lin).collect(); if p.is_empty() { return if f == "LOOKUP" { vec![eu] } else { vec![0] } }
                    let fundo = p.iter().map(|x| x.1 + 1).max().unwrap_or(0); let d = if f == "LOOKUP" && !infere { fundo.max(rs[eu].len()) } else { fundo };
                    (0..rs.len()).filter(|&i| rs[i].len() == d && p.iter().all(|(_, k, x)| dax::iguais(&rs[i][*k], x)) && (f != "LOOKUP" || infere || (0..d).all(|k| p.iter().any(|x| x.1 == k) || rs[eu].get(k) == Some(&rs[i][k])))).collect() };
                let (l, c) = (acha(true), acha(false)); match (&l[..], &c[..]) { ([a], [b]) => self.avalia(ev, arg(0)?, &[(*a, *b)], (*a, *b))?, ([], _) | (_, []) => V::Null, _ => bail!("{f}: mais de um item corresponde ao pedido") }
            }
            "RANGE" | "WINDOW" | "OFFSET" | "INDEX" => bail!("{f} devolve uma janela; use dentro de CALCULATE ou SUMX"),
            _ => return Ok(None),
        }))
    }
}
/// Vazio fica entre zero e os negativos, como no original.
fn zero(a: &V, b: &V) -> std::cmp::Ordering { let k = |x: &V, y: &V| matches!((x, y), (V::Null, V::Num(_))); if k(a, b) { let V::Num(n) = b else { unreachable!() }; if *n < 0.0 { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Less } } else if k(b, a) { zero(b, a).reverse() } else { ord(a, b) } }
fn pega(l: &[Cel], a: i64, b: i64) -> Vec<Cel> { let n = l.len() as i64; let (a, b) = (a.max(0), b.min(n - 1)); if a > b { vec![] } else { l[a as usize..=b as usize].to_vec() } }
fn cte(v: &V) -> Ast { match v { V::Num(n) => Ast::Num(*n), V::Bool(b) => Ast::Id(if *b { "TRUE" } else { "FALSE" }.into()), V::Date(d) => { use chrono::Datelike; let x = super::tabela::date(*d); let c = Ast::Call("DATE".into(), vec![Ast::Num(x.year() as f64), Ast::Num(x.month() as f64), Ast::Num(x.day() as f64)]); if d.fract() == 0.0 { c } else { Ast::Bin("+", Box::new(c), Box::new(Ast::Num(d.fract()))) } } V::Null => Ast::Id("BLANK".into()), v => Ast::Str(v.txt()) } }
fn poe(a: &Ast, m: &[(String, Ast)]) -> Ast {
    let l = |v: &[Ast]| v.iter().map(|x| poe(x, m)).collect::<Vec<_>>(); let b = |x: &Ast| Box::new(poe(x, m));
    match a { Ast::Id(n) => m.iter().rev().find(|x| igual(&x.0, n)).map_or_else(|| a.clone(), |x| x.1.clone()), Ast::Call(f, v) => Ast::Call(f.clone(), l(v)), Ast::List(v) => Ast::List(l(v)), Ast::Un(o, x) => Ast::Un(o, b(x)), Ast::Bin(o, x, y) => Ast::Bin(o, b(x), b(y)), Ast::Var(vs, r) => Ast::Var(vs.iter().map(|(n, x)| (n.clone(), poe(x, m))).collect(), b(r)), _ => a.clone() }
}
