//! Dobramento de consulta: etapas simples sobre uma tabela de banco viram SQL e rodam no próprio banco.
//! O que não dá para provar que é igual (texto com maiúsculas, por exemplo) o banco só adianta, e o motor local confere.
use super::{aval::{esc, linha, Cx}, extra::{abre, roda_sql}, ler::{Assin, Nome, X}, valor::*};
use std::rc::Rc;

/// Funções que podem ir para o banco.
const DOBRAM: &[&str] = &["Table.SelectColumns", "Table.RemoveColumns", "Table.RenameColumns", "Table.ReorderColumns", "Table.FirstN", "Table.Sort", "Table.SelectRows", "Table.Group", "Table.RowCount", "Table.TransformColumnTypes"];
#[derive(Clone)]
struct C { nome: Nome, sql: String, base: String, ty: Ty }
#[derive(Clone)]
struct Q { a: Vec<M>, dial: char, de: String, cols: Vec<C>, onde: Vec<String>, tendo: Vec<String>, grupo: Vec<String>, ordem: Vec<(String, bool)>, topo: Option<usize>, conta: bool, resto: Option<Rc<F>> }
/// O que se sabe de uma tabela do banco sem ler as linhas.
#[derive(Clone)]
pub struct Esquema { de: String, dial: char, aspas: String, cols: Vec<(Nome, Ty)> }

fn base(t: &Ty) -> &Ty { match t { Ty::Nul(t) => t, t => t } }
fn cita(aspas: &str, n: &str) -> String { match aspas.split_once('\u{1}') { Some((a, z)) if !z.is_empty() => format!("{a}{}{z}", n.replace(z, &format!("{z}{z}"))), _ => n.into() } }
fn esquema(c: &Cx, a: &[M]) -> Option<Esquema> {
    let s = |i: usize| a[i].txt().ok().map(|x| x.to_string()); let origem = match a[1].nu() { M::Bin(b) => format!("{:p}{}", Rc::as_ptr(b), b.len()), M::Txt(t) => t.to_string(), _ => return None };
    let k = format!("{}|{origem}|{}|{}|{}|{}", s(0)?, s(2)?, s(3)?, s(4)?, s(5)?); if let Some(e) = c.esquemas.borrow().get(&k) { return e.clone() }
    let faz = || -> Option<Esquema> {
        let p = s(0)?; let x = abre(c, &p, &a[1], &s(2)?).ok()?; let prod = x.con.produto().to_lowercase(); let dial = if p == "access" || ["access", "text", "excel", "dbase"].iter().any(|x| prod.contains(x)) { 'a' } else if prod.contains("microsoft sql server") { 's' } else if prod.contains("mysql") || prod.contains("maria") { 'm' } else if prod.contains("postgres") { 'p' } else if prod.contains("oracle") { 'o' } else { return None };
        let de = super::extra::nome_sql(&x, &p, &s(3)?, &s(4)?, &s(5)?); let M::Tab(t) = roda_sql(c, &x, &format!("SELECT * FROM {de} WHERE 1 = 0"), &[]).ok()? else { return None };
        Some(Esquema { de, dial, aspas: x.con.aspas("\u{1}"), cols: t.cols.iter().cloned().zip(t.tipos.iter().cloned()).collect() }) };
    let e = faz(); c.esquemas.borrow_mut().insert(k, e.clone()); e
}
fn data(d: char, m: &M) -> Option<String> { Some(match (m, d) { (M::Data(x), 'a') => x.format("#%Y-%m-%d#").to_string(), (M::Data(x), 's') => x.format("CONVERT(date, '%Y%m%d', 112)").to_string(), (M::Data(x), _) => x.format("DATE '%Y-%m-%d'").to_string(), (M::DataHora(x), 'a') if x.and_utc().timestamp_subsec_nanos() == 0 => x.format("#%Y-%m-%d %H:%M:%S#").to_string(), (M::DataHora(x), 's') => x.format("CONVERT(datetime2, '%Y-%m-%dT%H:%M:%S%.6f', 126)").to_string(), (M::DataHora(x), 'm' | 'p' | 'o') => x.format("TIMESTAMP '%Y-%m-%d %H:%M:%S%.6f'").to_string(), _ => return None }) }
/// Valor escrito em SQL, só quando a coluna tem o mesmo tipo. O segundo diz se é texto, que o banco compara sem ligar para maiúsculas.
fn valor(d: char, m: &M, t: &Ty) -> Option<(String, bool)> { match (m, base(t)) { (M::Num(x), Ty::Num(_)) if x.is_finite() && x.abs() < 1e15 => Some((format!("{x}"), false)), (M::Txt(s), Ty::Txt) if !s.contains(['\0', '\\']) => Some((format!("{}'{}'", if d == 's' { "N" } else { "" }, s.replace('\'', "''")), true)), (M::Data(_), Ty::Data) | (M::DataHora(_), Ty::DataHora) => Some((data(d, m)?, false)), _ => None } }
fn limpo(s: &str) -> bool { !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == ' ') }

impl Q {
    fn acha(&self, n: &str) -> Option<&C> { self.cols.iter().find(|c| &*c.nome == n) }
    fn exata(&self) -> bool { ['p', 'o'].contains(&self.dial) }
    /// Condição em SQL e se ela é exata. A que não é exata traz linhas a mais, nunca a menos.
    fn cond(&self, c: &Cx, x: &Rc<X>, e: &Env) -> Option<(String, bool)> {
        let colu = |x: &X| -> Option<C> { match x { X::Campo(a, n, false) if matches!(&**a, X::Id(k) if &**k == "_") => self.acha(n).cloned(), _ => None } };
        // O outro lado precisa valer o mesmo em todas as linhas: aqui `_` dá erro de propósito.
        let lit = |x: &Rc<X>| -> Option<M> { let e = esc(e, vec![("_".into(), P::novo(Es::Erro(E::novo("Expression.Error", "linha"))))]); c.v(x, &e).ok() };
        Some(match &**x {
            X::Log(b) => (if *b { "1 = 1" } else { "1 = 0" }.into(), true),
            X::Bin(o @ ("and" | "or"), a, b) => { let ((a, p), (b, q)) = (self.cond(c, a, e)?, self.cond(c, b, e)?); (format!("({a} {} {b})", o.to_uppercase()), p && q) }
            X::Un("not", a) => { let (a, true) = self.cond(c, a, e)? else { return None }; (format!("NOT ({a})"), true) }
            X::Bin(o @ ("=" | "<>" | "<" | ">" | "<=" | ">="), a, b) => {
                let (k, v, o) = if let Some(k) = colu(a) { (k, lit(b)?, *o) } else { (colu(b)?, lit(a)?, match *o { "<" => ">", ">" => "<", "<=" => ">=", ">=" => "<=", o => o }) }; let s = &k.sql;
                if v.nulo() { return match o { "=" => Some((format!("{s} IS NULL"), true)), "<>" => Some((format!("{s} IS NOT NULL"), true)), _ => None } } let (l, txt) = valor(self.dial, &v, &k.ty)?; if self.dial == 'o' && l == "''" { return None }
                match o { "=" => (format!("({s} = {l} AND {s} IS NOT NULL)"), !txt || self.exata()), "<>" if !txt || self.exata() => (format!("({s} <> {l} OR {s} IS NULL)"), true), o if !txt => (format!("{s} {o} {l}"), true), _ => return None }
            }
            X::Cham(f, a) => { let X::Id(f) = &**f else { return None }; match (&**f, &a[..]) {
                ("Text.StartsWith" | "Text.EndsWith" | "Text.Contains", [k, v]) => { let k = colu(k)?; let M::Txt(v) = lit(v)? else { return None }; if base(&k.ty) != &Ty::Txt || !limpo(&v) { return None } let (a, z) = match &**f { "Text.StartsWith" => ("", "%"), "Text.EndsWith" => ("%", ""), _ => ("%", "%") }; (format!("{} LIKE '{a}{v}{z}'", k.sql), false) }
                ("List.Contains", [l, k]) => { let k = colu(k)?; let M::Lista(l) = lit(l)? else { return None }; let l = c.todos(&l).ok()?; if l.is_empty() || l.len() > 500 { return None } let v = l.iter().map(|m| valor(self.dial, m, &k.ty)).collect::<Option<Vec<_>>>()?; let txt = v[0].1; (format!("({s} IN ({}) AND {s} IS NOT NULL)", v.into_iter().map(|x| x.0).collect::<Vec<_>>().join(", "), s = k.sql), !txt || self.exata()) }
                _ => return None } }
            _ => return None,
        })
    }
    fn agrega(&self, f: &Rc<F>) -> Option<String> {
        let (a, x) = match &f.c { Corpo::Fecha(a, x, _) => (a, x), Corpo::Nat(g) if g.nome == "Table.RowCount" => return Some("COUNT(*)".into()), _ => return None }; let a: &Assin = a; let X::Cham(g, v) = &**x else { return None }; let (X::Id(g), [v]) = (&**g, &v[..]) else { return None }; let n = &*a.ps.first()?.0;
        if &**g == "Table.RowCount" { return matches!(&**v, X::Id(k) if &**k == n).then(|| "COUNT(*)".into()) } let X::Campo(t, k, false) = &**v else { return None }; if !matches!(&**t, X::Id(k) if &**k == n) { return None } let k = self.acha(k)?; let num = matches!(base(&k.ty), Ty::Num(_)); let s = &k.sql;
        Some(match &**g { "List.Sum" if num => format!("SUM({s})"), "List.Average" if num => if self.dial == 's' { format!("AVG(CAST({s} AS float))") } else { format!("AVG({s})") }, "List.Min" if num || matches!(base(&k.ty), Ty::Data | Ty::DataHora) => format!("MIN({s})"), "List.Max" if num || matches!(base(&k.ty), Ty::Data | Ty::DataHora) => format!("MAX({s})"), "List.NonNullCount" => format!("COUNT({s})"), "List.Count" => "COUNT(*)".into(), _ => return None })
    }
    /// SQL completo, na forma de cada banco.
    fn sql(&self) -> String {
        let asp = |c: &C| if c.sql == c.base { c.sql.clone() } else { format!("{} AS {}", c.sql, c.base) }; let cols: Vec<String> = self.cols.iter().map(asp).collect(); let mut s = String::from("SELECT ");
        if let (Some(n), 'a' | 's') = (self.topo, self.dial) { s += &format!("TOP {n} ") } s += &cols.join(", "); s += &format!(" FROM {}", self.de); let mut p = |k: &str, l: &[String], j: &str| if !l.is_empty() { s += &format!(" {k} {}", l.join(j)) }; p("WHERE", &self.onde, " AND "); p("GROUP BY", &self.grupo, ", "); p("HAVING", &self.tendo, " AND ");
        let o: Vec<String> = self.ordem.iter().map(|(c, d)| format!("{c}{}{}", if *d { " DESC" } else { "" }, if !self.exata() { "" } else if *d { " NULLS LAST" } else { " NULLS FIRST" })).collect(); if !self.conta { p("ORDER BY", &o, ", ") }
        if let Some(n) = self.topo { match self.dial { 'm' | 'p' => s += &format!(" LIMIT {n}"), 'o' => s += &format!(" FETCH FIRST {n} ROWS ONLY"), _ => {} } } if self.conta { format!("SELECT COUNT(*) AS n FROM ({s}){}", if self.dial == 'o' { " t" } else { " AS t" }) } else { s }
    }
}
/// Segue as etapas para trás até a tabela do banco. `None` quando alguma parte não dobra.
fn anda(c: &Cx, x: &Rc<X>, e: &Env, prof: usize) -> Option<Q> {
    if prof > 200 { return None }
    match &**x {
        X::Fora(k, x) => anda(c, x, &Rc::new(Esc { nomes: Default::default(), pai: Some(e.clone()), sem: Some(k.clone()) }), prof + 1),
        X::Id(n) => { let p = super::aval::busca(e, n)?; let (x, e) = match &*p.0.borrow() { Es::Adiado(x, e) => (x.clone(), e.clone()), _ => return None }; anda(c, &x, &e, prof + 1) }
        X::Campo(a, n, _) if &**n == "Data" => {
            // Só interessa se a linha vem de um banco: a leitura da lista de tabelas é a mesma que a etapa faria.
            let M::Reg(r) = c.v(a, e).ok()? else { return None }; let p = r.iter().find(|k| &*k.0 == "Data")?.1.clone(); let a = match &*p.0.borrow() { Es::Cham(f, _) => match &f.c { Corpo::Par(g, v) if g.nome == "#BancoTabela" => v.clone(), _ => return None }, _ => return None };
            let q = esquema(c, &a)?; let cols = q.cols.iter().map(|(n, t)| { let b = cita(&q.aspas, n); C { nome: n.clone(), sql: b.clone(), base: b, ty: t.clone() } }).collect(); Some(Q { a, dial: q.dial, de: q.de.clone(), cols, onde: vec![], tendo: vec![], grupo: vec![], ordem: vec![], topo: None, conta: false, resto: None })
        }
        X::Cham(f, a) => { let X::Id(f) = &**f else { return None }; if !DOBRAM.contains(&&**f) || super::aval::busca(e, f).is_some() { return None } passo(c, f, a, e, prof) }
        _ => None,
    }
}
fn nomes(c: &Cx, m: &M) -> Option<Vec<Nome>> { match m { M::Txt(t) => Some(vec![t.clone()]), M::Lista(l) => c.todos(l).ok()?.iter().map(|m| m.txt().ok()).collect(), _ => None } }
fn passo(c: &Cx, f: &str, a: &[Rc<X>], e: &Env, prof: usize) -> Option<Q> {
    let mut q = anda(c, a.first()?, e, prof + 1)?; if q.resto.is_some() || q.conta { return None } let aspas = { let k = esquema(c, &q.a)?; k.aspas }; let v = |i: usize| -> Option<M> { c.v(a.get(i)?, e).ok() }; let lista = |m: &M| -> Option<Vec<M>> { match m { M::Lista(l) => c.todos(l).ok(), _ => None } };
    match (f, a.len()) {
        ("Table.RowCount", 1) => { q.conta = true; if q.topo.is_none() { q.ordem.clear() } }
        ("Table.SelectColumns", 2) => { let n = nomes(c, &v(1)?)?; let mut o: Vec<C> = vec![]; for k in &n { if o.iter().any(|x| x.nome == *k) { return None } o.push(q.acha(k)?.clone()) } if o.is_empty() { return None } q.cols = o }
        ("Table.RemoveColumns", 2) => { let n = nomes(c, &v(1)?)?; for k in &n { q.acha(k)?; } q.cols.retain(|x| !n.contains(&x.nome)); if q.cols.is_empty() { return None } }
        ("Table.ReorderColumns", 2) => { let n = nomes(c, &v(1)?)?; for (i, k) in n.iter().enumerate() { q.acha(k)?; if n[..i].contains(k) { return None } } let velhas = q.cols.clone(); let mut it = n.iter(); for x in q.cols.iter_mut() { if n.contains(&x.nome) { let k = it.next()?; *x = velhas.iter().find(|y| y.nome == *k)?.clone() } } }
        ("Table.RenameColumns", 2) => { let l = lista(&v(1)?)?; let ps: Vec<Vec<M>> = if matches!(l.first(), Some(M::Txt(_))) { vec![l] } else { l.iter().map(lista).collect::<Option<_>>()? }; for p in ps { let [M::Txt(de), M::Txt(para)] = &p[..] else { return None }; if de != para && q.acha(para).is_some() { return None } let n = cita(&aspas, para); let k = q.cols.iter_mut().find(|x| x.nome == *de)?; k.nome = para.clone(); k.base = n } }
        ("Table.TransformColumnTypes", 2 | 3) => { let l = lista(&v(1)?)?; let ps: Vec<Vec<M>> = if matches!(l.first(), Some(M::Txt(_))) { vec![l] } else { l.iter().map(lista).collect::<Option<_>>()? }; for p in ps { let [M::Txt(n), M::Tipo(t)] = &p[..] else { return None }; let k = q.cols.iter_mut().find(|x| x.nome == *n)?; match (base(&k.ty), base(t)) { (a, b) if a == b => {} (Ty::Num("Int64.Type"), Ty::Num("Number.Type")) => {} _ => return None } k.ty = t.clone() } }
        ("Table.FirstN", 2) => { let M::Num(n) = v(1)? else { return None }; if n < 1.0 || n.fract() != 0.0 || n > 1e9 { return None } q.topo = Some(q.topo.map_or(n as usize, |t| t.min(n as usize))) }
        ("Table.Sort", 2) if q.topo.is_none() => { let m = v(1)?; let l = match &m { M::Txt(_) => vec![m.clone()], m => lista(m)? }; let um = l.len() == 2 && matches!(l[1], M::Num(_)); let cs: Vec<(M, bool)> = if um { vec![(l[0].clone(), l[1].num().ok()? == 1.0)] } else { l.iter().map(|x| match x { M::Txt(_) => Some((x.clone(), false)), x => { let y = lista(x)?; Some((y.first()?.clone(), match y.get(1) { None => false, Some(M::Num(k)) => *k == 1.0, _ => return None })) } }).collect::<Option<_>>()? };
            let mut o = vec![]; for (k, d) in cs { let k = q.acha(&k.txt().ok()?)?; if !matches!(base(&k.ty), Ty::Num(_) | Ty::Data | Ty::DataHora) { return None } if !o.iter().any(|x: &(String, bool)| x.0 == k.sql) { o.push((k.sql.clone(), d)) } } for x in std::mem::take(&mut q.ordem) { if !o.iter().any(|y| y.0 == x.0) { o.push(x) } } q.ordem = o }
        ("Table.SelectRows", 2) if q.topo.is_none() => { let g = c.v(&a[1], e).ok()?.fun().ok()?; let Corpo::Fecha(s, x, e) = &g.c else { return None }; if !s.cada { return None } let (k, ex) = q.cond(c, x, e)?; if q.grupo.is_empty() { q.onde.push(k) } else { q.tendo.push(k) } if !ex { q.resto = Some(g.clone()) } }
        ("Table.Group", 3) if q.topo.is_none() && q.grupo.is_empty() => {
            let ks = nomes(c, &v(1)?)?; if ks.is_empty() { return None } let mut o = vec![]; for k in &ks { let k = q.acha(k)?; if !(q.exata() && base(&k.ty) == &Ty::Txt || matches!(base(&k.ty), Ty::Num(_) | Ty::Data | Ty::DataHora)) { return None } o.push(k.clone()) } let g: Vec<String> = o.iter().map(|x| x.sql.clone()).collect();
            let l = lista(&v(2)?)?; let l: Vec<Vec<M>> = if matches!(l.first(), Some(M::Txt(_))) { vec![l] } else { l.iter().map(lista).collect::<Option<_>>()? }; for p in l { let (M::Txt(n), M::Fun(f)) = (p.first()?, p.get(1)?) else { return None }; if o.iter().any(|x| x.nome == *n) { return None } let t = match p.get(2) { Some(M::Tipo(t)) => t.clone(), None => Ty::Any, _ => return None }; o.push(C { nome: n.clone(), sql: q.agrega(f)?, base: cita(&aspas, n), ty: t }) } q.cols = o; q.grupo = g; q.ordem.clear()
        }
        _ => return None,
    }
    Some(q)
}
/// Tenta rodar a chamada no banco. `None` devolve o trabalho para o motor local, com o mesmo resultado.
pub fn tenta(c: &Cx, x: &Rc<X>, f: &str, e: &Env) -> Option<R<M>> {
    if !DOBRAM.contains(&f) || !c.dobra.get() { return None } let q = anda(c, x, e, 0)?; let a = &q.a; let con = abre(c, &a[0].txt().ok()?, &a[1], &a[2].txt().ok()?).ok()?; let M::Tab(t) = roda_sql(c, &con, &q.sql(), &[]).ok()? else { return None };
    if q.conta { return Some(c.f(t.rows.first()?.first()?)) } if t.cols.len() != q.cols.len() { return None }
    // O Access devolve os empates do último lugar junto; o corte aqui iguala.
    let mut l: Vec<Linha> = (*t.rows).clone(); if let Some(n) = q.topo { l.truncate(n) } let mut r = Tb::novo(q.cols.iter().map(|x| x.nome.clone()).collect(), q.cols.iter().map(|x| x.ty.clone()).collect(), l);
    if let Some(f) = &q.resto { let mut o = vec![]; for l in r.rows.iter() { match c.sim(f, linha(&r, l)) { Ok(true) => o.push(l.clone()), Ok(false) => {} Err(e) => return Some(Err(e)) } } r.rows = Rc::new(o) } Some(Ok(M::Tab(Rc::new(r))))
}
/// SQL de cada etapa de um `let`: o texto e se ela roda inteira no banco. Etapa que não dobra vem sem texto.
pub fn etapas(c: &Cx, x: &Rc<X>) -> Vec<(Nome, Option<(String, bool)>)> {
    let X::Let(v, _) = &**x else { return vec![("Fonte".into(), anda(c, x, &c.raiz(), 0).map(|q| (q.sql(), q.resto.is_none())))] };
    let e = c.ambiente(v); v.iter().map(|(n, x)| { (n.clone(), anda(c, x, &e, 0).map(|q| (q.sql(), q.resto.is_none()))) }).collect()
}
