//! Avaliador DAX: contexto de linha, contexto de filtro com propagação pelas relações e transição de contexto.
use super::{modelo::{igual, Coluna, Modelo}, tabela::{self as tb, agrega, date, ler_data, ler_num, ord, serial, st, ymd, Tab, V}};
use crate::{fmt::formatar, lang::{parse, Ast, Lang}};
use anyhow::{anyhow, bail, Result};
use chrono::{Datelike, Timelike};
use std::{cell::{Cell, RefCell}, collections::{BTreeMap, HashMap, HashSet}, rc::Rc, sync::Arc};

#[path = "dax_mais.rs"] mod mais;
#[path = "dax_def.rs"] mod def;
#[path = "dax_info.rs"] pub mod info;
#[path = "caminhos.rs"] pub mod caminhos;
pub use def::{confere_funcao, consultar_todos, finge, passa, visiveis, Funcao, Grupo, Item};
pub use mais::registro;

pub type C = (usize, usize);
/// Expressão já resolvida contra o modelo.
#[derive(Clone, Debug)]
enum X { K(V), Col(C), Nome(String), Med(usize), Tab(usize), Var(String), Id(String), Call(String, Vec<X>), Bin(&'static str, Box<X>, Box<X>), Un(&'static str, Box<X>), Vars(Vec<(String, X)>, Box<X>), Lista(Vec<X>) }

#[derive(Clone, Debug)]
pub enum F { Um(u32), Cj(u64, Arc<Vec<bool>>) }
impl F { fn tem(&self, c: u32) -> bool { match self { F::Um(x) => *x == c, F::Cj(_, m) => m[c as usize] } } }
/// Contexto de filtro.
#[derive(Clone, Default, Debug)]
pub struct Cx { pub f: BTreeMap<C, F>, pub lin: BTreeMap<usize, (u64, Arc<Vec<bool>>)>, usa: Vec<usize>, cruza: Vec<(usize, u8)>, pub escopo: Vec<C>, /** Medida que um item de cálculo está embrulhando. */ sel: Option<usize>, sem: Vec<usize> }

#[derive(Clone, Debug)]
pub struct Cr { pub nome: String, pub org: Option<C> }
#[derive(Clone, Debug)]
pub enum Tb { Base(usize, Rc<Vec<u32>>), Virt { cols: Rc<Vec<Cr>>, rows: Vec<Vec<V>>, tempo: bool } }
#[derive(Clone, Debug)]
pub enum Val { S(V), T(Rc<Tb>) }
#[derive(Clone)]
enum Linha { Base(usize, u32), Virt(Rc<Vec<Cr>>, Rc<Vec<V>>) }
struct No<T> { v: T, prox: Option<Rc<No<T>>> }
#[derive(Clone)]
struct Env { cx: Rc<Cx>, rc: Option<Rc<No<Linha>>>, vars: Option<Rc<No<(String, Val)>>> }
impl Env {
    fn linha(&self, l: Linha) -> Env { Env { rc: Some(Rc::new(No { v: l, prox: self.rc.clone() })), ..self.clone() } }
}
pub struct Ev<'a> {
    pub m: &'a Modelo, memo: RefCell<HashMap<(usize, u64, Vec<u64>), Rc<Vec<u32>>>>, meds: RefCell<HashMap<usize, Rc<X>>>, id: Cell<u64>, prof: Cell<usize>, sub: RefCell<Vec<C>>, itens: RefCell<HashMap<usize, Rc<X>>>, pais: RefCell<HashMap<(C, C), Rc<HashMap<V, V>>>>, volta: bool, cams: RefCell<HashMap<(usize, Vec<usize>, Vec<usize>, Vec<(usize, u8)>), u64>>,
    /// Contexto de fora do visual, usado por ALLSELECTED.
    pub externo: RefCell<Rc<Cx>>, /// Tema do relatório, para nomes de cor vindos de medida.
    pub tema: Option<super::grafico::Tema>,
}

fn e_tab(f: &str) -> bool { FN_TAB.contains(&f) || f.starts_with("INFO.") }
const FN_TAB: &[&str] = &["DETAILROWS", "STARTOFMONTH", "STARTOFQUARTER", "STARTOFYEAR", "ENDOFMONTH", "ENDOFQUARTER", "ENDOFYEAR", "ALLCROSSFILTERED", "FILTERS", "FIRSTNONBLANK", "LASTNONBLANK", "INDEX", "OFFSET", "WINDOW", "LINEST", "LINESTX", "SAMPLE", "SAMPLECARTESIANPOINTSBYCOVER", "COLUMNSTATISTICS", "TABLEOF", "GROUPBY", "CURRENTGROUP", "GENERATEALL", "NATURALINNERJOIN", "NATURALLEFTOUTERJOIN", "ADDMISSINGITEMS", "SUBSTITUTEWITHINDEX", "DATESWTD", "PREVIOUSWEEK", "NEXTWEEK", "STARTOFWEEK", "ENDOFWEEK", "ALL", "ALLNOBLANKROW", "REMOVEFILTERS", "ALLEXCEPT", "ALLSELECTED", "FILTER", "VALUES", "DISTINCT", "CALCULATETABLE", "RELATEDTABLE", "SUMMARIZE", "SUMMARIZECOLUMNS", "ADDCOLUMNS", "SELECTCOLUMNS", "TOPN", "CROSSJOIN", "UNION", "INTERSECT", "EXCEPT", "ROW", "DATATABLE", "GENERATESERIES", "CALENDAR", "CALENDARAUTO", "GENERATE", "TREATAS", "DATESYTD", "DATESQTD", "DATESMTD", "SAMEPERIODLASTYEAR", "DATEADD", "PARALLELPERIOD", "PREVIOUSDAY", "PREVIOUSMONTH", "PREVIOUSQUARTER", "PREVIOUSYEAR", "NEXTDAY", "NEXTMONTH", "NEXTQUARTER", "NEXTYEAR", "DATESBETWEEN", "DATESINPERIOD", "KEEPFILTERS"];
const FN_AGG: &[&str] = &["SELECTEDMEASURE", "SELECTEDMEASURENAME", "SELECTEDMEASUREFORMATSTRING", "ISSELECTEDMEASURE", "APPROXIMATEDISTINCTCOUNT", "AVERAGEA", "MAXA", "MINA", "GEOMEAN", "FIRSTNONBLANKVALUE", "LASTNONBLANKVALUE", "RANK", "ROWNUMBER", "NAMEOF", "TOCSV", "TOJSON", "CONTAINS", "CONTAINSROW", "TOTALWTD", "SUM", "AVERAGE", "COUNT", "COUNTA", "COUNTBLANK", "DISTINCTCOUNT", "DISTINCTCOUNTNOBLANK", "MEDIAN", "PRODUCT", "STDEV.P", "STDEV.S", "VAR.P", "VAR.S", "PERCENTILE.INC", "PERCENTILE.EXC", "COUNTROWS", "SELECTEDVALUE", "HASONEVALUE", "HASONEFILTER", "ISFILTERED", "ISCROSSFILTERED", "ISINSCOPE", "CALCULATE", "FIRSTDATE", "LASTDATE", "LOOKUPVALUE", "TOTALYTD", "TOTALQTD", "TOTALMTD"];
/// Lista mostrada no editor de fórmulas e no MCP.
pub const FUNCOES: &[(&str, &str)] = &[
    ("Agregação", "SUM AVERAGE MIN MAX COUNT COUNTA COUNTBLANK COUNTROWS DISTINCTCOUNT DISTINCTCOUNTNOBLANK MEDIAN PRODUCT STDEV.P STDEV.S VAR.P VAR.S PERCENTILE.INC PERCENTILE.EXC APPROXIMATEDISTINCTCOUNT AVERAGEA MAXA MINA GEOMEAN RANK.EQ"),
    ("Iteração", "SUMX AVERAGEX MINX MAXX COUNTX COUNTAX MEDIANX PRODUCTX STDEVX.P STDEVX.S CONCATENATEX RANKX VARX.P VARX.S GEOMEANX PERCENTILEX.INC PERCENTILEX.EXC LINESTX"),
    ("Filtro", "CALCULATE CALCULATETABLE FILTER ALL ALLNOBLANKROW ALLEXCEPT ALLSELECTED REMOVEFILTERS KEEPFILTERS VALUES DISTINCT RELATED RELATEDTABLE USERELATIONSHIP CROSSFILTER TREATAS SELECTEDVALUE HASONEVALUE HASONEFILTER ISFILTERED ISCROSSFILTERED ISINSCOPE LOOKUPVALUE EARLIER EARLIEST ALLCROSSFILTERED FILTERS FIRSTNONBLANK FIRSTNONBLANKVALUE LASTNONBLANK LASTNONBLANKVALUE INDEX OFFSET WINDOW RANK ROWNUMBER ORDERBY PARTITIONBY MATCHBY"),
    ("Tabela", "SUMMARIZE SUMMARIZECOLUMNS ADDCOLUMNS SELECTCOLUMNS TOPN CROSSJOIN UNION INTERSECT EXCEPT ROW DATATABLE GENERATESERIES GENERATE CALENDAR CALENDARAUTO GENERATEALL GROUPBY CURRENTGROUP NATURALINNERJOIN NATURALLEFTOUTERJOIN ADDMISSINGITEMS SUBSTITUTEWITHINDEX ROLLUP ROLLUPGROUP ROLLUPADDISSUBTOTAL ROLLUPISSUBTOTAL ISSUBTOTAL IGNORE NONVISUAL SAMPLE SAMPLECARTESIANPOINTSBYCOVER TABLEOF"),
    ("Inteligência de tempo", "TOTALYTD TOTALQTD TOTALMTD DATESYTD DATESQTD DATESMTD SAMEPERIODLASTYEAR DATEADD PARALLELPERIOD PREVIOUSDAY PREVIOUSMONTH PREVIOUSQUARTER PREVIOUSYEAR NEXTDAY NEXTMONTH NEXTQUARTER NEXTYEAR DATESBETWEEN DATESINPERIOD FIRSTDATE LASTDATE STARTOFMONTH ENDOFMONTH STARTOFQUARTER ENDOFQUARTER STARTOFYEAR ENDOFYEAR TOTALWTD DATESWTD PREVIOUSWEEK NEXTWEEK STARTOFWEEK ENDOFWEEK CLOSINGBALANCEWEEK CLOSINGBALANCEMONTH CLOSINGBALANCEQUARTER CLOSINGBALANCEYEAR OPENINGBALANCEWEEK OPENINGBALANCEMONTH OPENINGBALANCEQUARTER OPENINGBALANCEYEAR"),
    ("Lógica", "IF SWITCH AND OR NOT TRUE FALSE IFERROR COALESCE BLANK ISBLANK ISERROR ISNUMBER ISTEXT ISEMPTY ERROR IF.EAGER BITAND BITOR BITXOR BITLSHIFT BITRSHIFT"),
    ("Matemática", "DIVIDE ABS ROUND ROUNDUP ROUNDDOWN INT TRUNC CEILING FLOOR MOD POWER SQRT EXP LN LOG LOG10 SIGN PI QUOTIENT RAND RANDBETWEEN ACOS ACOSH ACOT ACOTH ASIN ASINH ATAN ATANH COS COSH COT COTH SIN SINH TAN TANH DEGREES RADIANS SQRTPI CONVERT CURRENCY EVEN ODD FACT GCD LCM MROUND ISO.CEILING"),
    ("Texto", "CONCATENATE LEFT RIGHT MID LEN UPPER LOWER TRIM SUBSTITUTE REPLACE SEARCH FIND CONTAINSSTRING EXACT FORMAT VALUE FIXED REPT UNICHAR UNICODE COMBINEVALUES CONTAINSSTRINGEXACT TEXTCONTAINS TEXTSIMILARITY PATH PATHCONTAINS PATHITEM PATHITEMREVERSE PATHLENGTH TOCSV TOJSON"),
    ("Data", "DATE TIME YEAR QUARTER MONTH DAY HOUR MINUTE SECOND WEEKDAY WEEKNUM TODAY NOW EDATE EOMONTH DATEDIFF DATEVALUE TIMEVALUE UTCNOW UTCTODAY YEARFRAC NETWORKDAYS"),
    ("Informação", "COLUMNSTATISTICS CONTAINS CONTAINSROW CUSTOMDATA USERCULTURE USERNAME USERPRINCIPALNAME ISAFTER ISONORAFTER ISBOOLEAN ISLOGICAL ISDATETIME ISSTRING ISNONTEXT ISNUMERIC ISINT64 ISINTEGER ISDOUBLE ISDECIMAL ISCURRENCY ISEVEN ISODD NAMEOF EVALUATEANDLOG DETAILROWS"),
    ("Cálculo visual", "RUNNINGSUM MOVINGAVERAGE PREVIOUS NEXT FIRST LAST RANGE COLLAPSE COLLAPSEALL EXPAND EXPANDALL ISATLEVEL LOOKUP LOOKUPWITHTOTALS"),
    ("Grupo de cálculo", "SELECTEDMEASURE SELECTEDMEASURENAME SELECTEDMEASUREFORMATSTRING ISSELECTEDMEASURE"),
    ("Financeira", "ACCRINT ACCRINTM AMORDEGRC AMORLINC COUPDAYBS COUPDAYS COUPDAYSNC COUPNCD COUPNUM COUPPCD CUMIPMT CUMPRINC DB DDB DISC DOLLARDE DOLLARFR DURATION EFFECT FV INTRATE IPMT ISPMT MDURATION NOMINAL NPER ODDFPRICE ODDFYIELD ODDLPRICE ODDLYIELD PDURATION PMT PPMT PRICE PRICEDISC PRICEMAT PV RATE RECEIVED RRI SLN SYD TBILLEQ TBILLPRICE TBILLYIELD VDB XIRR XNPV YIELD YIELDDISC YIELDMAT"),
    ("Estatística", "BETA.DIST BETA.INV CHISQ.DIST CHISQ.DIST.RT CHISQ.INV CHISQ.INV.RT COMBIN COMBINA CONFIDENCE.NORM CONFIDENCE.T EXPON.DIST LINEST NORM.DIST NORM.INV NORM.S.DIST NORM.S.INV PERMUT POISSON.DIST T.DIST T.DIST.2T T.DIST.RT T.INV T.INV.2T"),
];

fn n(v: &V) -> Result<f64> { match v { V::Null => Ok(0.0), V::Str(s) => ler_num(s, true).or_else(|| ler_num(s, false)).ok_or_else(|| anyhow!("não consigo usar o texto '{s}' como número")), v => v.num().ok_or_else(|| anyhow!("valor inválido em conta")) } }
fn dt(v: &V) -> Result<Option<f64>> { Ok(match v { V::Null => None, V::Str(s) => Some(ler_data(s).ok_or_else(|| anyhow!("'{s}' não é data"))?), v => v.num() }) }
fn b(v: &V) -> Result<bool> { match v { V::Bool(x) => Ok(*x), V::Null => Ok(false), V::Num(n) => Ok(*n != 0.0), v => bail!("esperava verdadeiro/falso e veio '{}'", v.txt()) } }
fn comp(a: &V, c: &V) -> Result<std::cmp::Ordering> {
    let z = |o: &V| match o { V::Str(_) => st(""), V::Bool(_) => V::Bool(false), _ => V::Num(0.0) };
    let (a, c) = match (a, c) { (V::Null, V::Null) => (V::Null, V::Null), (V::Null, o) => (z(o), o.clone()), (o, V::Null) => (o.clone(), z(o)), (V::Str(s), V::Date(_)) => (ler_data(s).map(V::Date).ok_or_else(|| anyhow!("'{s}' não é data"))?, c.clone()), (V::Date(_), V::Str(s)) => (a.clone(), ler_data(s).map(V::Date).ok_or_else(|| anyhow!("'{s}' não é data"))?), _ => (a.clone(), c.clone()) };
    match (&a, &c) {
        (V::Str(x), V::Str(y)) => Ok(x.to_lowercase().cmp(&y.to_lowercase())),
        (V::Str(_), o) | (o, V::Str(_)) if !matches!(o, V::Null) => bail!("não dá para comparar texto com {}; use VALUE ou FORMAT", if matches!(o, V::Bool(_)) { "verdadeiro/falso" } else { "número" }),
        _ => Ok(ord(&a, &c)),
    }
}
pub fn conta(o: &str, a: &V, c: &V) -> Result<V> {
    let num = |x: f64| V::Num(if x.abs() < 1e15 { (x * 1e11).round() / 1e11 } else { x });
    Ok(match o {
        "+" | "-" => { if let (V::Null, V::Null) = (a, c) { return Ok(V::Null) } let r = if o == "+" { n(a)? + n(c)? } else { n(a)? - n(c)? }; match (a, c) { (V::Date(_), V::Date(_)) => num(r), (V::Date(_), _) => V::Date(r), (_, V::Date(_)) if o == "+" => V::Date(r), _ => num(r) } }
        "*" => if matches!(a, V::Null) || matches!(c, V::Null) { V::Null } else { V::Num(n(a)? * n(c)?) },
        "/" => { if matches!(a, V::Null) { return Ok(V::Null) } let d = n(c)?; if d == 0.0 { bail!("divisão por zero; use DIVIDE") } V::Num(n(a)? / d) }
        "^" => V::Num(n(a)?.powf(n(c)?)), "&" => st(a.txt() + &c.txt()),
        "==" => V::Bool(matches!(a, V::Null) == matches!(c, V::Null) && comp(a, c)?.is_eq()), "=" => V::Bool(comp(a, c)?.is_eq()), "<>" => V::Bool(comp(a, c)?.is_ne()), "<" => V::Bool(comp(a, c)?.is_lt()), "<=" => V::Bool(comp(a, c)?.is_le()), ">" => V::Bool(comp(a, c)?.is_gt()), ">=" => V::Bool(comp(a, c)?.is_ge()),
        o => bail!("operador desconhecido: {o}"),
    })
}
fn compilar(m: &Modelo, a: &Ast, vars: &mut Vec<String>) -> Result<X> {
    if let Ast::Call(f, l) = a { if let Some(r) = def::chama_usuario(m, f, l, vars) { return r } }
    let mut v = |l: &[Ast]| l.iter().map(|x| compilar(m, x, vars)).collect::<Result<Vec<_>>>();
    Ok(match a {
        Ast::Num(n) => X::K(V::Num(*n)), Ast::Str(s) => X::K(st(s)),
        Ast::Col(Some(t), c) => match m.tab(t) { Some(i) => match m.tabs[i].col(c) { Some(k) => X::Col((i, k)), None => match m.med(c) { Some(k) => X::Med(k), None => bail!("coluna não encontrada: {t}[{c}]") } }, None => if vars.iter().any(|x| igual(x, t)) { X::Nome(c.clone()) } else { bail!("tabela não encontrada: {t}") } },
        Ast::Col(None, c) => match m.med(c) { Some(k) => X::Med(k), None => X::Nome(c.clone()) },
        Ast::Id(i) => if vars.iter().any(|x| igual(x, i)) { X::Var(i.to_lowercase()) } else { match i.to_ascii_uppercase().as_str() { "BLANK" => X::K(V::Null), "TRUE" => X::K(V::Bool(true)), "FALSE" => X::K(V::Bool(false)), u => match m.tab(i) { Some(t) => X::Tab(t), None => X::Id(u.to_owned()) } } },
        Ast::Call(f, l) => { let f = f.to_uppercase(); if info::colunas(&f).is_none() && !FUNCOES.iter().any(|(_, x)| x.split(' ').any(|y| y == f)) { bail!("função não disponível: {f}") } X::Call(f, v(l)?) }
        Ast::List(l) => X::Lista(v(l)?), Ast::Un(o, x) => X::Un(o, Box::new(compilar(m, x, vars)?)),
        Ast::Bin(o, x, y) => X::Bin(o, Box::new(compilar(m, x, vars)?), Box::new(compilar(m, y, vars)?)),
        Ast::Var(vs, r) => { let k = vars.len(); let mut o = vec![]; for (n, x) in vs { o.push((n.to_lowercase(), compilar(m, x, vars)?)); vars.push(n.clone()) } let r = compilar(m, r, vars)?; vars.truncate(k); X::Vars(o, Box::new(r)) }
        _ => bail!("isto não faz parte da linguagem DAX"),
    })
}
fn preparar(m: &Modelo, f: &str) -> Result<X> { let f = f.trim(); compilar(m, &parse(f, Lang::Dax)?, &mut vec![]) }

impl<'a> Ev<'a> {
    pub fn new(m: &'a Modelo) -> Ev<'a> { Ev { m, memo: Default::default(), meds: Default::default(), id: Cell::new(1), prof: Cell::new(0), sub: Default::default(), itens: Default::default(), pais: Default::default(), volta: Ev::tem_volta(m), cams: Default::default(), externo: Default::default(), tema: None } }
    pub fn novo_cj(&self, v: Vec<bool>) -> F { self.id.set(self.id.get() + 1); F::Cj(self.id.get(), Arc::new(v)) }
    fn col(&self, c: C) -> &'a Coluna { &self.m.tabs[c.0].cols[c.1] }

    // ---------- contexto de filtro ----------
    fn assinatura(cx: &Cx) -> Vec<u64> {
        let mut s = vec![];
        for ((t, c), f) in &cx.f { s.push((*t as u64) << 32 | *c as u64); s.push(match f { F::Um(x) => *x as u64, F::Cj(i, _) => 1 << 40 | i }) }
        for (t, (i, _)) in &cx.lin { s.push(1 << 63 | *t as u64); s.push(*i) }
        for u in &cx.usa { s.push(1 << 62 | *u as u64) }
        for (r, d) in &cx.cruza { s.push(1 << 61 | (*r as u64) << 8 | *d as u64) }
        s
    }
    fn ativa(&self, r: usize, cx: &Cx) -> bool {
        if cx.cruza.iter().any(|x| *x == (r, 0)) { return false }
        if cx.usa.contains(&r) { return true }
        let p = |i: usize| { let x = &self.m.rels[i]; (x.de.0.min(x.para.0), x.de.0.max(x.para.0)) };
        self.m.rels[r].ativa && !cx.usa.iter().any(|&u| p(u) == p(r))
    }
    fn ambas(&self, r: usize, cx: &Cx) -> bool { cx.cruza.iter().rev().find(|x| x.0 == r).map(|x| x.1 == 2).unwrap_or(self.m.rels[r].ambas) }
    fn afetada(&self, t: usize, cx: &Cx, vis: u64) -> bool {
        cx.f.keys().any(|k| k.0 == t) || cx.lin.contains_key(&t) || self.vizinhas(t, cx, vis).any(|(r, o, _)| self.afetada(o, cx, vis | 1 << r))
    }
    /// Relações por onde um filtro chega até `t`: (relação, tabela vizinha, `t` é o lado muitos).
    fn vizinhas<'b>(&'b self, t: usize, cx: &'b Cx, vis: u64) -> impl Iterator<Item = (usize, usize, bool)> + 'b {
        self.m.rels.iter().enumerate().take(64).filter(move |(i, _)| vis & (1 << i) == 0 && self.ativa(*i, cx)).filter_map(move |(i, r)| if r.de.0 == t { Some((i, r.para.0, true)) } else if r.para.0 == t && self.ambas(i, cx) { Some((i, r.de.0, false)) } else { None })
    }
    pub fn linhas(&self, t: usize, cx: &Cx) -> Rc<Vec<u32>> { self.linhas_v(t, cx, self.fora_do_caminho(t, cx)) }
    fn linhas_v(&self, t: usize, cx: &Cx, vis: u64) -> Rc<Vec<u32>> {
        let k = (t, vis, Self::assinatura(cx));
        if let Some(r) = self.memo.borrow().get(&k) { return r.clone() }
        let tab = &self.m.tabs[t];
        let mut fs: Vec<(usize, F)> = cx.f.range((t, 0)..(t + 1, 0)).map(|((_, c), f)| (*c, f.clone())).collect();
        for (r, o, muitos) in self.vizinhas(t, cx, vis) {
            if !self.afetada(o, cx, vis | 1 << r) { continue }
            let rel = &self.m.rels[r];
            let (ca, cb) = if muitos { (rel.de, rel.para) } else { (rel.para, rel.de) };
            let cb = self.col(cb);
            let mut ok = vec![false; cb.dict.len()];
            for &l in self.linhas_v(o, cx, vis | 1 << r).iter() { ok[cb.cod[l as usize] as usize] = true }
            let mapa = if muitos { &rel.mapa } else { &rel.volta };
            // sem par (ou nulo) pertence à linha em branco do outro lado
            let m = if muitos { mapa.iter().map(|x| match x { Some(c) => ok[*c as usize], None => ok[0] && !rel.nn() }).collect() } else {
                let mut m = vec![false; self.col(ca).dict.len()];
                for (i, x) in rel.mapa.iter().enumerate() { if ok[i] { match x { Some(c) => m[*c as usize] = true, None => m[0] = true } } }
                m
            };
            fs.push((ca.1, F::Cj(0, Arc::new(m))));
        }
        let tot = tab.total();
        // começa pelo filtro mais seletivo, usando o índice da coluna
        let custo = |(c, f): &(usize, F)| { let p = tab.cols[*c].post(); match f { F::Um(x) => p.get(*x as usize).map_or(0, Vec::len), F::Cj(_, m) => m.iter().zip(p).filter(|(m, _)| **m).map(|(_, p)| p.len()).sum() } };
        let melhor = fs.iter().enumerate().map(|(i, f)| (custo(f), i)).min().filter(|x| x.0 < tot / 2 + 1);
        let mut v: Vec<u32> = match melhor {
            Some((_, i)) => { let (c, f) = fs.swap_remove(i); let p = tab.cols[c].post(); let mut v = match f { F::Um(x) => p.get(x as usize).cloned().unwrap_or_default(), F::Cj(_, m) => m.iter().zip(p).filter(|(m, _)| **m).flat_map(|(_, p)| p.iter().copied()).collect() }; v.sort_unstable(); if !tab.branco && v.last() == Some(&(tab.n as u32)) { v.pop(); } v }
            None => (0..tot as u32).collect(),
        };
        for (c, f) in &fs { let cod = &tab.cols[*c].cod; v.retain(|&l| f.tem(cod[l as usize])) }
        if let Some((_, m)) = cx.lin.get(&t) { v.retain(|&l| m[l as usize]) }
        let v = Rc::new(v);
        let mut g = self.memo.borrow_mut();
        if g.len() > 20_000 { g.clear() }
        g.insert(k, v.clone());
        v
    }
    /// Sem a linha em branco virtual.
    fn reais(&self, t: usize, cx: &Cx) -> Rc<Vec<u32>> { let v = self.linhas(t, cx); if v.last() == Some(&(self.m.tabs[t].n as u32)) { Rc::new(v[..v.len() - 1].to_vec()) } else { v } }
    /// Caminho muitos→um entre tabelas.
    pub fn caminho(&self, de: usize, para: usize, cx: &Cx) -> Option<Vec<usize>> {
        fn go(e: &Ev, a: usize, z: usize, cx: &Cx, vis: &mut Vec<usize>) -> Option<Vec<usize>> {
            if a == z { return Some(vec![]) }
            for (i, r) in e.m.rels.iter().enumerate() { if r.de.0 == a && !r.nn() && !vis.contains(&r.para.0) && e.ativa(i, cx) { vis.push(r.para.0); if let Some(mut p) = go(e, r.para.0, z, cx, vis) { p.insert(0, i); return Some(p) } } }
            None
        }
        go(self, de, para, cx, &mut vec![de])
    }
    /// Segue as relações a partir de uma linha até a linha correspondente da outra tabela.
    fn seguir(&self, l: u32, cam: &[usize]) -> u32 {
        cam.iter().fold(l, |l, &r| { let r = &self.m.rels[r]; let a = &self.m.tabs[r.de.0].cols[r.de.1]; let z = &self.m.tabs[r.para.0]; r.mapa[a.cod[l as usize] as usize].and_then(|c| z.cols[r.para.1].post()[c as usize].first().copied()).unwrap_or(z.n as u32) })
    }
    fn expandida(&self, t: usize, cx: &Cx) -> Vec<usize> { (0..self.m.tabs.len()).filter(|&o| self.caminho(t, o, cx).is_some()).collect() }
    fn limpa(cx: &mut Cx, ts: &[usize]) { cx.f.retain(|k, _| !ts.contains(&k.0)); cx.lin.retain(|k, _| !ts.contains(k)) }
    pub fn intersecta(&self, cx: &mut Cx, c: C, f: F) {
        let nf = match (cx.f.get(&c), &f) { (None, _) => f, (Some(F::Um(x)), y) => if y.tem(*x) { F::Um(*x) } else { self.novo_cj(vec![false; self.col(c).dict.len()]) }, (Some(y), F::Um(x)) => if y.tem(*x) { F::Um(*x) } else { self.novo_cj(vec![false; self.col(c).dict.len()]) }, (Some(F::Cj(_, p)), F::Cj(_, q)) => self.novo_cj(p.iter().zip(q.iter()).map(|(a, b)| *a && *b).collect()) };
        cx.f.insert(c, nf);
    }
    pub fn por_linhas(&self, cx: &mut Cx, t: usize, m: Vec<bool>) {
        let m = match cx.lin.get(&t) { Some((_, v)) => v.iter().zip(&m).map(|(a, b)| *a && *b).collect(), None => m };
        self.id.set(self.id.get() + 1); cx.lin.insert(t, (self.id.get(), Arc::new(m)));
    }
    /// Combinações de colunas de tabelas diferentes: valem nas linhas das tabelas que chegam a todas elas.
    pub fn tuplas(&self, cx: &mut Cx, cs: &[C], vs: &[Vec<u32>], fora: bool) {
        // combinações completas vão por tabela de espalhamento; só as incompletas (hierarquia) são comparadas uma a uma
        let (cheias, curtas): (Vec<&Vec<u32>>, Vec<&Vec<u32>>) = vs.iter().partition(|v| v.len() >= cs.len()); let cheias: std::collections::HashSet<&[u32]> = cheias.into_iter().map(|v| &v[..cs.len()]).collect();
        for f in 0..self.m.tabs.len() {
            let Some(cam) = cs.iter().map(|c| self.caminho(f, c.0, cx)).collect::<Option<Vec<_>>>() else { continue };
            let m = (0..=self.m.tabs[f].n as u32).map(|l| { let k: Vec<u32> = cs.iter().zip(&cam).map(|(c, p)| if l as usize == self.m.tabs[f].n { 0 } else { self.col(*c).cod[self.seguir(l, p) as usize] }).collect(); (cheias.contains(&k[..]) || curtas.iter().any(|v| v.iter().zip(&k).all(|(a, b)| a == b))) != fora }).collect(); self.por_linhas(cx, f, m);
        }
    }
    /// Combinações existentes das colunas no contexto (códigos), incluindo colunas de tabelas ligadas.
    pub fn combos(&self, cols: &[C], cx: &Cx) -> Result<Vec<Vec<u32>>> {
        if cols.is_empty() { return Ok(vec![vec![]]) }
        let mut ts: Vec<usize> = cols.iter().map(|c| c.0).collect(); ts.sort_unstable(); ts.dedup();
        let base: Vec<usize> = if ts.len() == 1 { ts.clone() } else { (0..self.m.tabs.len()).filter(|&f| ts.iter().all(|&t| self.caminho(f, t, cx).is_some())).collect() };
        let (mut vis, mut out) = (HashSet::new(), vec![]);
        for f in base {
            let cam: Vec<Vec<usize>> = cols.iter().map(|c| self.caminho(f, c.0, cx).unwrap_or_default()).collect();
            for &l in self.linhas(f, cx).iter() {
                if ts.len() > 1 && l as usize == self.m.tabs[f].n { continue }
                let k: Vec<u32> = cols.iter().zip(&cam).map(|(c, p)| self.col(*c).cod[self.seguir(l, p) as usize]).collect();
                if vis.insert(k.clone()) { out.push(k) }
            }
        }
        if ts.len() > 1 && out.is_empty() && !(0..self.m.tabs.len()).any(|f| ts.iter().all(|&t| self.caminho(f, t, cx).is_some())) {
            out = vec![vec![]];
            for c in cols { let v = self.valores(*c, cx); if out.len() * v.len() > 100_000 { bail!("estas colunas não têm relação entre si e geram combinações demais") } out = out.into_iter().flat_map(|o| v.iter().map(move |x| { let mut o = o.clone(); o.push(*x); o })).collect() }
        }
        Ok(out)
    }
    pub fn valores(&self, c: C, cx: &Cx) -> Vec<u32> {
        let k = self.col(c); let mut ok = vec![false; k.dict.len()]; let mut v = vec![];
        for &l in self.linhas(c.0, cx).iter() { let x = k.cod[l as usize]; if !ok[x as usize] { ok[x as usize] = true; v.push(x) } }
        v
    }
    pub fn com(&self, cx: &Cx, cols: &[C], k: &[u32]) -> Cx { let mut n = cx.clone(); for (c, x) in cols.iter().zip(k) { n.f.insert(*c, F::Um(*x)); n.escopo.push(*c) } n }

    // ---------- avaliação ----------
    pub fn medida(&self, i: usize, cx: &Rc<Cx>) -> Result<V> { let r = self.med(i, cx).and_then(|v| self.escalar(v)); if r.is_err() { self.prof.set(0) } r }
    fn med(&self, i: usize, cx: &Rc<Cx>) -> Result<Val> {
        if let Some(v) = self.embrulha(i, cx)? { return Ok(v) } let cx = &if cx.sel.is_some() { let mut c = (**cx).clone(); c.sel = None; Rc::new(c) } else { cx.clone() };
        let g = self.meds.borrow().get(&i).cloned();
        let x = match g { Some(x) => x, None => { let m = &self.m.meds[i]; let x = Rc::new(compilar(self.m, m.ast.as_ref().map_err(|e| anyhow!("medida [{}]: {e}", m.nome))?, &mut vec![])?); self.meds.borrow_mut().insert(i, x.clone()); x } };
        self.ev(&x, &Env { cx: cx.clone(), rc: None, vars: None })
    }
    fn escalar(&self, v: Val) -> Result<V> { match v { Val::S(V::Err(e)) => bail!("{e}"), Val::S(v) => Ok(v), Val::T(t) => match (self.tam(&t), self.cols(&t).len()) { (0, _) => Ok(V::Null), (1, 1) => Ok(self.val(&t, 0, 0)), (1, _) => bail!("a tabela tem várias colunas onde era esperado um valor"), _ => bail!("a tabela tem vários valores onde era esperado um só") } } }
    fn s(&self, x: &X, e: &Env) -> Result<V> { let v = self.ev(x, e)?; self.escalar(v) }
    fn tam(&self, t: &Tb) -> usize { match t { Tb::Base(_, r) => r.len(), Tb::Virt { rows, .. } => rows.len() } }
    fn cols(&self, t: &Tb) -> Vec<Cr> { match t { Tb::Base(t, _) => self.m.tabs[*t].cols.iter().enumerate().filter(|(_, c)| c.auto_de.is_none()).map(|(i, c)| Cr { nome: c.nome.clone(), org: Some((*t, i)) }).collect(), Tb::Virt { cols, .. } => cols.to_vec() } }
    fn val(&self, t: &Tb, l: usize, c: usize) -> V { match t { Tb::Base(b, r) => { let k = self.m.tabs[*b].cols.iter().enumerate().filter(|(_, c)| c.auto_de.is_none()).nth(c).map_or(0, |x| x.0); self.m.tabs[*b].cols[k].v(r[l] as usize).clone() } Tb::Virt { rows, .. } => rows[l][c].clone() } }
    fn linhas_de(&self, t: &Tb) -> Vec<Vec<V>> { match t { Tb::Base(b, r) => { let cs: Vec<&Coluna> = self.m.tabs[*b].cols.iter().filter(|c| c.auto_de.is_none()).collect(); r.iter().map(|&l| cs.iter().map(|c| c.v(l as usize).clone()).collect()).collect() } Tb::Virt { rows, .. } => rows.clone() } }
    fn cada(&self, t: &Tb, e: &Env, mut f: impl FnMut(&Env) -> Result<()>) -> Result<()> {
        match t { Tb::Base(b, r) => for &l in r.iter() { f(&e.linha(Linha::Base(*b, l)))? }, Tb::Virt { cols, rows, .. } => for r in rows { f(&e.linha(Linha::Virt(cols.clone(), Rc::new(r.clone()))))? } }
        Ok(())
    }
    fn mapa(&self, t: &Tb, x: &X, e: &Env) -> Result<Vec<V>> { let mut v = Vec::with_capacity(self.tam(t)); self.cada(t, e, |e| { v.push(self.s(x, e)?); Ok(()) })?; Ok(v) }
    fn t(&self, x: &X, e: &Env) -> Result<Rc<Tb>> { match self.ev(x, e)? { Val::T(t) => Ok(t), Val::S(v) => bail!("esperava uma tabela e veio '{}'", v.txt()) } }
    fn virt(cols: Vec<Cr>, rows: Vec<Vec<V>>) -> Val { Val::T(Rc::new(Tb::Virt { cols: Rc::new(cols), rows, tempo: false })) }
    fn c_de(&self, x: Option<&X>, f: &str) -> Result<C> { match x { Some(X::Col(c)) => Ok(*c), _ => bail!("{f} espera uma coluna, como Tabela[Coluna]") } }
    fn cr(&self, c: C) -> Cr { Cr { nome: self.col(c).nome.clone(), org: Some(c) } }
    fn cod(&self, c: C, v: &V) -> Option<u32> { let d = self.col(c); let r = d.dict.iter().position(|x| x == v).or_else(|| if let V::Str(s) = v { d.dict.iter().position(|x| matches!(x, V::Str(y) if igual(y, s))) } else { None }); r.map(|x| x as u32) }
    fn transicao(&self, e: &Env) -> Cx {
        let mut cx = (*e.cx).clone();
        let (mut ls, mut p) = (vec![], &e.rc);
        while let Some(x) = p { ls.push(&x.v); p = &x.prox }
        for l in ls.into_iter().rev() { match l {
            Linha::Base(t, r) => for (i, c) in self.m.tabs[*t].cols.iter().enumerate() { if c.auto_de.is_none() { cx.f.insert((*t, i), F::Um(c.cod[*r as usize])); } },
            Linha::Virt(cs, vs) => for (c, v) in cs.iter().zip(vs.iter()) { if let Some(o) = c.org { let f = self.cod(o, v).map(F::Um).unwrap_or_else(|| self.novo_cj(vec![false; self.col(o).dict.len()])); cx.f.insert(o, f); } },
        } }
        cx
    }
    fn e_tabela(x: &X) -> bool { matches!(x, X::Tab(_) | X::Lista(_)) || matches!(x, X::Call(f, _) if e_tab(f)) }
    fn livres(x: &X, o: &mut Vec<C>) { match x { X::Col(c) => if !o.contains(c) { o.push(*c) }, X::Call(f, a) => if !FN_AGG.contains(&&**f) && !(a.len() == 1 && (f == "MIN" || f == "MAX")) && !e_tab(f) { a.iter().for_each(|x| Self::livres(x, o)) }, X::Bin(_, a, c) => { Self::livres(a, o); Self::livres(c, o) } X::Un(_, a) => Self::livres(a, o), X::Lista(l) => l.iter().for_each(|x| Self::livres(x, o)), X::Vars(v, r) => { v.iter().for_each(|x| Self::livres(&x.1, o)); Self::livres(r, o) } _ => {} } }
    /// Aplica uma tabela como filtro.
    fn filtra_tab(&self, cx: &mut Cx, t: &Tb, mantem: bool) -> Result<()> {
        match t {
            Tb::Base(b, r) => { let mut m = vec![false; self.m.tabs[*b].n + 1]; for &l in r.iter() { m[l as usize] = true } if !mantem { let x = self.expandida(*b, cx); Self::limpa(cx, &x) } self.por_linhas(cx, *b, m) }
            Tb::Virt { cols, rows, tempo } => {
                let mut por: BTreeMap<usize, Vec<(usize, C)>> = BTreeMap::new();
                for (i, c) in cols.iter().enumerate() { if let Some(o) = c.org { por.entry(o.0).or_default().push((i, o)) } }
                for (t, cs) in por {
                    let c0 = cs[0].1;
                    if *tempo || (cs.len() == 1 && self.col(c0).e_data() && (self.m.tabs[t].datas == Some(c0.1) || self.m.rels.iter().any(|r| r.para == c0))) { if !mantem { Self::limpa(cx, &[t]) } }
                    if let [(i, c)] = cs[..] {
                        let ix: HashMap<&V, usize> = self.col(c).dict.iter().enumerate().map(|(i, v)| (v, i)).collect();
                        let mut m = vec![false; ix.len()];
                        for r in rows { if let Some(k) = ix.get(&r[i]) { m[*k] = true } else if let Some(k) = self.cod(c, &r[i]) { m[k as usize] = true } }
                        let f = self.novo_cj(m);
                        if mantem { self.intersecta(cx, c, f) } else { cx.f.insert(c, f); }
                    } else {
                        let set: HashSet<Vec<&V>> = rows.iter().map(|r| cs.iter().map(|(i, _)| &r[*i]).collect()).collect();
                        let tab = &self.m.tabs[t];
                        let m = (0..=tab.n).map(|l| set.contains(&cs.iter().map(|(_, c)| tab.cols[c.1].v(l)).collect::<Vec<_>>())).collect();
                        if !mantem { for (_, c) in &cs { cx.f.remove(c); } }
                        self.por_linhas(cx, t, m);
                    }
                }
            }
        }
        Ok(())
    }
    fn calcula(&self, x: &X, fs: &[X], e: &Env) -> Result<Val> {
        let mut cx = self.transicao(e);
        let mut apl: Vec<(bool, Rc<Tb>)> = vec![];
        for f in fs {
            let (f, mantem) = match f { X::Call(n, a) if n == "KEEPFILTERS" && a.len() == 1 => (&a[0], true), f => (f, false) };
            match f {
                X::Call(n, a) if !mantem && matches!(&**n, "ALL" | "REMOVEFILTERS" | "ALLNOBLANKROW" | "ALLEXCEPT" | "ALLSELECTED" | "ALLCROSSFILTERED" | "USERELATIONSHIP" | "CROSSFILTER") => self.modifica(n, a, &mut cx, e)?,
                f if Self::e_tabela(f) || matches!(f, X::Var(_)) => apl.push((mantem, self.t(f, e)?)),
                f => {
                    let mut cs = vec![]; Self::livres(f, &mut cs);
                    let Some(&c0) = cs.first() else { if b(&self.s(f, e)?)? { continue } bail!("o filtro do CALCULATE precisa citar uma coluna") };
                    if cs.iter().any(|c| c.0 != c0.0) { bail!("um filtro do CALCULATE só pode usar colunas de uma tabela; use FILTER") }
                    let crs: Rc<Vec<Cr>> = Rc::new(cs.iter().map(|c| self.cr(*c)).collect());
                    let lin: Vec<Vec<V>> = if cs.len() == 1 { self.col(c0).dict.iter().map(|v| vec![v.clone()]).collect() } else { let t = &self.m.tabs[c0.0]; let mut h = HashSet::new(); (0..=t.n).filter_map(|l| { let k: Vec<u32> = cs.iter().map(|c| t.cols[c.1].cod[l]).collect(); h.insert(k).then(|| cs.iter().map(|c| t.cols[c.1].v(l).clone()).collect()) }).collect() };
                    let mut rows = vec![];
                    for l in lin { if b(&self.s(f, &e.linha(Linha::Virt(crs.clone(), Rc::new(l.clone()))))?)? { rows.push(l) } }
                    apl.push((mantem, Rc::new(Tb::Virt { cols: crs, rows, tempo: false })));
                }
            }
        }
        // filtros sobre a mesma coluna dentro de um CALCULATE se somam (interseção)
        let mut feitos: HashSet<C> = HashSet::new();
        for (k, t) in apl {
            let cs: Vec<C> = match &*t { Tb::Virt { cols, .. } => cols.iter().filter_map(|c| c.org).collect(), _ => vec![] };
            let rep = !cs.is_empty() && cs.iter().all(|c| feitos.contains(c));
            self.filtra_tab(&mut cx, &t, k || rep)?; feitos.extend(cs);
        }
        self.ev(x, &Env { cx: Rc::new(cx), rc: None, vars: e.vars.clone() })
    }
    fn modifica(&self, f: &str, a: &[X], cx: &mut Cx, _e: &Env) -> Result<()> {
        match f {
            "USERELATIONSHIP" | "CROSSFILTER" => {
                let (p, q) = (self.c_de(a.first(), f)?, self.c_de(a.get(1), f)?);
                let r = self.m.rels.iter().position(|r| (r.de == p && r.para == q) || (r.de == q && r.para == p)).ok_or_else(|| anyhow!("{f}: não existe relação entre estas colunas"))?;
                if f == "USERELATIONSHIP" { cx.usa.push(r) } else { let d = match a.get(2) { Some(X::Id(s)) if s == "BOTH" => 2, Some(X::Id(s)) if s == "NONE" => 0, _ => 1 }; cx.cruza.push((r, d)) }
            }
            "ALLSELECTED" => {
                let ex = self.externo.borrow().clone();
                if a.is_empty() { cx.f = ex.f.clone(); cx.lin = ex.lin.clone(); }
                for x in a { match x {
                    X::Col(c) => { match ex.f.get(c) { Some(f) => { cx.f.insert(*c, f.clone()); } None => { cx.f.remove(c); } } }
                    X::Tab(t) => { let ts = self.expandida(*t, cx); Self::limpa(cx, &ts); cx.f.extend(ex.f.iter().filter(|(k, _)| ts.contains(&k.0)).map(|(k, v)| (*k, v.clone()))); cx.lin.extend(ex.lin.iter().filter(|(k, _)| ts.contains(k)).map(|(k, v)| (*k, v.clone()))) }
                    _ => bail!("ALLSELECTED espera tabela ou colunas") } }
            }
            "ALLEXCEPT" => {
                let Some(X::Tab(t)) = a.first() else { bail!("ALLEXCEPT espera uma tabela") };
                let fica = a[1..].iter().map(|x| self.c_de(Some(x), f)).collect::<Result<Vec<_>>>()?;
                let ts = self.expandida(*t, cx);
                let g: Vec<_> = cx.f.iter().filter(|(k, _)| fica.contains(k) || fica.iter().any(|c| c.0 == k.0 && self.col(**k).auto_de == Some(c.1))).map(|(k, v)| (*k, v.clone())).collect();
                Self::limpa(cx, &ts); cx.f.extend(g);
            }
            "ALLCROSSFILTERED" => { let Some(X::Tab(t)) = a.first() else { bail!("ALLCROSSFILTERED espera uma tabela") }; let ts: Vec<usize> = (0..self.m.tabs.len()).filter(|&o| self.caminho(*t, o, cx).is_some() || self.caminho(o, *t, cx).is_some()).collect(); Self::limpa(cx, &ts) }
            _ => { if a.is_empty() { cx.f.clear(); cx.lin.clear() } for x in a { match x { X::Tab(t) => { let ts = self.expandida(*t, cx); Self::limpa(cx, &ts) } X::Col(c) => { cx.f.remove(c); let au: Vec<C> = cx.f.keys().filter(|k| k.0 == c.0 && self.col(**k).auto_de == Some(c.1)).copied().collect(); for k in au { cx.f.remove(&k); } } _ => bail!("{f} espera tabela ou colunas") } } }
        }
        Ok(())
    }
    fn ev(&self, x: &X, e: &Env) -> Result<Val> {
        self.prof.set(self.prof.get() + 1);
        if self.prof.get() > 1200 { bail!("referência circular ou fórmula funda demais") }
        let r = self.ev_(x, e);
        if r.is_ok() { self.prof.set(self.prof.get() - 1) } else { self.prof.set(self.prof.get().saturating_sub(1)) }
        r
    }
    fn ev_(&self, x: &X, e: &Env) -> Result<Val> {
        Ok(match x {
            X::K(v) => Val::S(v.clone()),
            X::Col(c) => Val::S(self.da_linha(*c, e, 0)?),
            X::Nome(nm) => {
                let mut p = &e.rc;
                while let Some(l) = p {
                    match &l.v { Linha::Virt(cs, vs) => if let Some(i) = cs.iter().position(|c| igual(&c.nome, nm)) { return Ok(Val::S(vs[i].clone())) }, Linha::Base(t, r) => if let Some(i) = self.m.tabs[*t].col(nm) { return Ok(Val::S(self.m.tabs[*t].cols[i].v(*r as usize).clone())) } }
                    p = &l.prox;
                }
                bail!("não encontrei a medida ou coluna [{nm}]")
            }
            X::Med(i) => { let cx = if e.rc.is_some() { Rc::new(self.transicao(e)) } else { e.cx.clone() }; self.med(*i, &cx)? }
            X::Tab(t) => Val::T(Rc::new(Tb::Base(*t, self.reais(*t, &e.cx)))),
            X::Var(nm) => { let mut p = &e.vars; while let Some(v) = p { if v.v.0 == *nm { return Ok(v.v.1.clone()) } p = &v.prox } bail!("variável não definida: {nm}") }
            X::Id(i) => bail!("não reconheço '{i}'"),
            X::Un("-", a) => Val::S(match self.s(a, e)? { V::Null => V::Null, v => V::Num(-n(&v)?) }),
            X::Un(_, a) => Val::S(V::Bool(!b(&self.s(a, e)?)?)),
            X::Bin("&&", p, q) => Val::S(V::Bool(b(&self.s(p, e)?)? && b(&self.s(q, e)?)?)),
            X::Bin("||", p, q) => Val::S(V::Bool(b(&self.s(p, e)?)? || b(&self.s(q, e)?)?)),
            X::Bin("in", p, q) => {
                let k: Vec<V> = match &**p { X::Lista(l) => l.iter().map(|x| self.s(x, e)).collect::<Result<_>>()?, p => vec![self.s(p, e)?] };
                let t = self.t(q, e)?;
                let mut ok = false;
                for r in self.linhas_de(&t) { if r.len() != k.len() { bail!("IN compara o mesmo número de colunas dos dois lados") } let mut i = true; for (a, c) in r.iter().zip(&k) { i &= comp(a, c)?.is_eq() } if i { ok = true; break } }
                Val::S(V::Bool(ok))
            }
            X::Bin(o, p, q) => Val::S(conta(o, &self.s(p, e)?, &self.s(q, e)?)?),
            X::Vars(vs, r) => { let mut e = e.clone(); for (nm, x) in vs { let v = self.ev(x, &e)?; e.vars = Some(Rc::new(No { v: (nm.clone(), v), prox: e.vars.clone() })) } self.ev(r, &e)? }
            X::Lista(l) => { let mut rows = vec![]; for x in l { rows.push(match x { X::Lista(t) => t.iter().map(|x| self.s(x, e)).collect::<Result<Vec<_>>>()?, x => vec![self.s(x, e)?] }) } let w = rows.first().map_or(1, Vec::len); if rows.iter().any(|r| r.len() != w) { bail!("todas as linhas da lista precisam do mesmo número de valores") } Self::virt((1..=w).map(|i| Cr { nome: if w == 1 { "Value".into() } else { format!("Value{i}") }, org: None }).collect(), rows) }
            X::Call(f, a) => self.chama(f, a, e)?,
        })
    }
    fn da_linha(&self, c: C, e: &Env, mut pula: usize) -> Result<V> {
        let mut p = &e.rc;
        while let Some(l) = p {
            let v = match &l.v { Linha::Base(t, r) if *t == c.0 => Some(self.col(c).v(*r as usize).clone()), Linha::Virt(cs, vs) => cs.iter().position(|x| x.org == Some(c)).map(|i| vs[i].clone()), _ => None };
            if let Some(v) = v { if pula == 0 { return Ok(v) } pula -= 1 }
            p = &l.prox;
        }
        let t = &self.m.tabs[c.0].nome;
        bail!("{t}[{}] tem vários valores aqui; use uma agregação (SUM, MAX, SELECTEDVALUE...) ou, dentro de uma linha, RELATED", self.col(c).nome)
    }
    /// Datas da coluna no contexto atual e o calendário completo, em ordem.
    fn datas(&self, x: Option<&X>, f: &str, e: &Env) -> Result<(C, Vec<f64>, Vec<f64>)> {
        let (c, v) = match x { Some(X::Col(c)) => (*c, self.valores(*c, &if e.rc.is_some() { self.transicao(e) } else { (*e.cx).clone() }).into_iter().map(|k| self.col(*c).dict[k as usize].clone()).collect::<Vec<_>>()), Some(x) => { let t = self.t(x, e)?; let cs = self.cols(&t); (cs.first().and_then(|c| c.org).ok_or_else(|| anyhow!("{f} espera uma coluna de data"))?, self.linhas_de(&t).into_iter().map(|mut r| r.swap_remove(0)).collect()) } None => bail!("{f} espera uma coluna de data") };
        if !self.col(c).e_data() { bail!("{f} espera uma coluna de data; {} não é", self.col(c).nome) }
        let o = |i: Vec<V>| { let mut v: Vec<f64> = i.iter().filter_map(|v| if let V::Date(d) = v { Some(*d) } else { None }).collect(); v.sort_by(f64::total_cmp); v };
        Ok((c, o(v), o(self.col(c).dict.clone())))
    }
    fn tempo(&self, c: C, v: impl Iterator<Item = f64>) -> Val { Val::T(Rc::new(Tb::Virt { cols: Rc::new(vec![self.cr(c)]), rows: v.map(|d| vec![V::Date(d)]).collect(), tempo: true })) }
    fn tempo_fn(&self, f: &str, a: &[X], e: &Env) -> Result<Val> {
        let (c, sel, cal) = self.datas(a.first(), f, e)?;
        let (Some(&mi), Some(&ma)) = (sel.first(), sel.last()) else { return Ok(self.tempo(c, std::iter::empty())) };
        let iv = |i: usize| -> Result<&str> { match a.get(i) { Some(X::Id(s)) if matches!(&**s, "DAY" | "MONTH" | "QUARTER" | "YEAR") => Ok(s), _ => bail!("{f}: informe DAY, MONTH, QUARTER ou YEAR") } };
        // início do período `u` deslocado em k períodos
        let ini = |d: f64, u: &str, k: i32| { let x = date(d); match u { "DAY" => d.floor() + k as f64, "WEEK" => ((d.floor() - 1.0) / 7.0).floor() * 7.0 + 1.0 + 7.0 * k as f64, "MONTH" => ymd(x.year(), x.month() as i32 + k, 1), "QUARTER" => ymd(x.year(), x.month0() as i32 / 3 * 3 + 1 + 3 * k, 1), _ => ymd(x.year() + k, 1, 1) } };
        let entre = |a: f64, b: f64| self.tempo(c, cal.iter().copied().filter(move |d| *d >= a && *d < b).collect::<Vec<_>>().into_iter());
        let un = |f: &str| if f.ends_with("YEAR") || f.ends_with("YTD") { "YEAR" } else if f.ends_with("QUARTER") || f.ends_with("QTD") { "QUARTER" } else if f.ends_with("MONTH") || f.ends_with("MTD") { "MONTH" } else if f.ends_with("WEEK") || f.ends_with("WTD") { "WEEK" } else { "DAY" };
        Ok(match f {
            "DATESYTD" if a.len() > 1 => {
                // fim do ano fiscal como texto "30/06" ou "6-30"
                let s = self.s(&a[1], e)?.txt(); let p: Vec<i32> = s.split(['/', '-']).filter_map(|x| x.trim().parse().ok()).collect(); if p.len() < 2 { bail!("fim do ano fiscal inválido: {s}") }
                let (dd, mm) = if p[0] > 12 || s.contains('/') { (p[0], p[1]) } else { (p[1], p[0]) };
                let y = date(ma).year(); let fim = ymd(y, mm, dd); entre(if ma > fim { fim + 1.0 } else { ymd(y - 1, mm, dd) + 1.0 }, ma.floor() + 1.0)
            }
            "DATESYTD" | "DATESQTD" | "DATESMTD" | "DATESWTD" => entre(ini(ma, un(f), 0), ma.floor() + 1.0),
            "SAMEPERIODLASTYEAR" | "DATEADD" => {
                let (k, u) = if f == "DATEADD" { (n(&self.s(a.get(1).ok_or_else(|| anyhow!("DATEADD espera o número de intervalos"))?, e)?)? as i32, iv(2)?) } else { (-1, "YEAR") };
                let set: HashSet<i64> = sel.iter().map(|d| d.floor() as i64).collect(); let mut alvo: HashSet<i64> = HashSet::new();
                let mm = match u { "MONTH" => k, "QUARTER" => 3 * k, _ => 12 * k };
                for d in &sel {
                    if u == "DAY" { alvo.insert(d.floor() as i64 + k as i64); continue }
                    let x = date(*d); let i0 = ymd(x.year(), x.month() as i32, 1); let f0 = ymd(x.year(), x.month() as i32 + 1, 1) - 1.0;
                    let (i1, f1) = (ymd(x.year(), x.month() as i32 + mm, 1), ymd(x.year(), x.month() as i32 + mm + 1, 1) - 1.0);
                    alvo.insert((i1 + d.floor() - i0).min(f1) as i64);
                    // mês inteiro selecionado vira mês inteiro no destino
                    if d.floor() == f0 && set.contains(&(i0 as i64)) { alvo.extend((i1 + d.floor() - i0) as i64..=f1 as i64) }
                }
                self.tempo(c, cal.iter().copied().filter(|d| alvo.contains(&(d.floor() as i64))).collect::<Vec<_>>().into_iter())
            }
            "PARALLELPERIOD" => { let k = n(&self.s(a.get(1).ok_or_else(|| anyhow!("PARALLELPERIOD espera o número de intervalos"))?, e)?)? as i32; let u = iv(2)?; entre(ini(mi, u, k), ini(ma, u, k + 1)) }
            f if f.starts_with("PREVIOUS") => entre(ini(mi, un(f), -1), ini(mi, un(f), 0)), f if f.starts_with("NEXT") => entre(ini(ma, un(f), 1), ini(ma, un(f), 2)),
            "FIRSTDATE" => self.tempo(c, [mi].into_iter()), "LASTDATE" => self.tempo(c, [ma].into_iter()),
            f if f.starts_with("STARTOF") => { let i = ini(mi, un(f), 0); self.tempo(c, cal.iter().copied().find(|d| *d >= i).into_iter()) } f if f.starts_with("ENDOF") => { let i = ini(ma, un(f), 1); self.tempo(c, cal.iter().rev().copied().find(|d| *d < i).into_iter()) }
            "DATESBETWEEN" => { let g = |i: usize| -> Result<Option<f64>> { match a.get(i) { Some(x) => dt(&self.s(x, e)?), None => Ok(None) } }; entre(g(1)?.unwrap_or(f64::MIN), g(2)?.map_or(f64::MAX, |d| d.floor() + 1.0)) }
            "DATESINPERIOD" => { let (Some(p), Some(k)) = (a.get(1), a.get(2)) else { bail!("DATESINPERIOD(datas, início, quantidade, intervalo)") }; let Some(s) = dt(&self.s(p, e)?)? else { return Ok(self.tempo(c, std::iter::empty())) }; let k = n(&self.s(k, e)?)? as i32; let u = iv(3)?; let x = date(s); let z = match u { "DAY" => s + k as f64, u => { let m = x.month() as i32 + k * match u { "MONTH" => 1, "QUARTER" => 3, _ => 12 }; (ymd(x.year(), m, 1) + x.day() as f64 - 1.0).min(ymd(x.year(), m + 1, 1) - 1.0) } }; if k < 0 { entre(z + 1.0, s + 1.0) } else { entre(s, z) } }
            _ => bail!("função não disponível: {f}"),
        })
    }
    fn agrega_col(&self, op: &str, a: &[X], e: &Env, f: &str) -> Result<V> {
        let c = self.c_de(a.first(), f)?; let k = self.col(c); let r = self.reais(c.0, &e.cx);
        if matches!(op, "soma" | "media" | "mediana" | "desvio" | "variancia") && !k.numerica() && !(k.e_data() && op != "soma") && k.dict.iter().any(|v| matches!(v, V::Str(_))) { bail!("{f}: a coluna {} é de texto; mude o tipo para número", k.nome) }
        // com muitas linhas e poucos valores distintos, conta por código
        agrega(op, r.iter().map(|&l| k.v(l as usize)))
    }
    fn chama(&self, f: &str, a: &[X], e: &Env) -> Result<Val> {
        super::celular::no_prazo()?;
        let arg = |i: usize| a.get(i).ok_or_else(|| anyhow!("{f}: faltou o argumento {}", i + 1));
        let s = |i: usize| self.s(arg(i)?, e); let num = |i: usize| n(&s(i)?); let tx = |i: usize| s(i).map(|v| v.txt());
        let ou = |i: usize, d: f64| if a.len() > i { num(i) } else { Ok(d) };
        let v = match f {
            // agregação
            "SUM" => self.agrega_col("soma", a, e, f)?, "AVERAGE" => self.agrega_col("media", a, e, f)?, "MEDIAN" => self.agrega_col("mediana", a, e, f)?, "STDEV.P" => self.agrega_col("desvio", a, e, f)?, "VAR.P" => self.agrega_col("variancia", a, e, f)?,
            "COUNT" | "COUNTA" => self.agrega_col("contagem", a, e, f)?,
            "MIN" | "MAX" if a.len() == 2 => { let (p, q) = (s(0)?, s(1)?); if (comp(&p, &q)?.is_lt()) == (f == "MIN") { p } else { q } }
            "MIN" => self.agrega_col("minimo", a, e, f)?, "MAX" => self.agrega_col("maximo", a, e, f)?,
            "COUNTBLANK" => { let c = self.c_de(a.first(), f)?; V::Num(self.reais(c.0, &e.cx).iter().filter(|&&l| self.col(c).v(l as usize).vazio()).count() as f64) }
            "DISTINCTCOUNT" | "DISTINCTCOUNTNOBLANK" => { let c = self.c_de(a.first(), f)?; let k = self.valores(c, &e.cx); let k = k.iter().filter(|x| f == "DISTINCTCOUNT" || **x != 0).count(); if k == 0 { V::Null } else { V::Num(k as f64) } }
            "COUNTROWS" => { let k = self.tam(&*self.t(arg(0)?, e)?); if k == 0 { V::Null } else { V::Num(k as f64) } }
            "STDEV.S" | "VAR.S" | "PERCENTILE.INC" | "PERCENTILE.EXC" | "PRODUCT" => { let c = self.c_de(a.first(), f)?; let v: Vec<f64> = self.reais(c.0, &e.cx).iter().filter_map(|&l| self.col(c).v(l as usize).num()).collect(); estat(f, v, if f.starts_with("PERC") { num(1)? } else { 0.0 })? }
            "SUMX" | "AVERAGEX" | "MINX" | "MAXX" | "COUNTX" | "COUNTAX" | "MEDIANX" | "PRODUCTX" | "STDEVX.P" | "STDEVX.S" => {
                let v = self.mapa(&*self.t(arg(0)?, e)?, arg(1)?, e)?;
                match f { "PRODUCTX" | "STDEVX.S" => estat(if f == "PRODUCTX" { "PRODUCT" } else { "STDEV.S" }, v.iter().filter_map(V::num).collect(), 0.0)?, _ => { if matches!(f, "SUMX" | "AVERAGEX") { if let Some(V::Str(t)) = v.iter().find(|x| matches!(x, V::Str(_))) { bail!("{f}: a expressão devolveu o texto '{t}'") } } agrega(match f { "SUMX" => "soma", "AVERAGEX" => "media", "MINX" => "minimo", "MAXX" => "maximo", "MEDIANX" => "mediana", "STDEVX.P" => "desvio", _ => "contagem" }, v.iter())? } }
            }
            "CONCATENATEX" => {
                let t = self.t(arg(0)?, e)?; let v = self.mapa(&t, arg(1)?, e)?; let sep = if a.len() > 2 { tx(2)? } else { String::new() };
                let mut o: Vec<usize> = (0..v.len()).collect();
                if a.len() > 3 { let k = self.mapa(&t, &a[3], e)?; let d = matches!(a.get(4), Some(X::Id(x)) if x == "DESC"); o.sort_by(|x, y| { let r = ord(&k[*x], &k[*y]); if d { r.reverse() } else { r } }) }
                st(o.iter().map(|&i| v[i].txt()).collect::<Vec<_>>().join(&sep))
            }
            "RANKX" => {
                let t = self.t(arg(0)?, e)?; let mut v = self.mapa(&t, arg(1)?, e)?;
                let k = if a.len() > 2 && !matches!(a[2], X::K(V::Null)) { s(2)? } else { s(1)? };
                let asc = matches!(a.get(3), Some(X::Id(x)) if x == "ASC"); let denso = matches!(a.get(4), Some(X::Id(x)) if x == "DENSE");
                v.retain(|x| { let o = comp(x, &k).unwrap_or(std::cmp::Ordering::Equal); if asc { o.is_lt() } else { o.is_gt() } });
                if denso { let h: HashSet<V> = v.into_iter().collect(); V::Num(h.len() as f64 + 1.0) } else { V::Num(v.len() as f64 + 1.0) }
            }
            // filtro
            "CALCULATE" | "CALCULATETABLE" => return self.calcula(arg(0)?, &a[1..], e),
            "KEEPFILTERS" => return self.ev(arg(0)?, e),
            "FILTER" => {
                let t = self.t(arg(0)?, e)?; let c = arg(1)?;
                return Ok(Val::T(Rc::new(match &*t {
                    Tb::Base(k, r) => { let mut o = vec![]; for &l in r.iter() { if b(&self.s(c, &e.linha(Linha::Base(*k, l)))?)? { o.push(l) } } Tb::Base(*k, Rc::new(o)) }
                    Tb::Virt { cols, rows, tempo } => { let mut o = vec![]; for r in rows { if b(&self.s(c, &e.linha(Linha::Virt(cols.clone(), Rc::new(r.clone()))))?)? { o.push(r.clone()) } } Tb::Virt { cols: cols.clone(), rows: o, tempo: *tempo } }
                })))
            }
            "ALL" | "ALLNOBLANKROW" | "REMOVEFILTERS" | "ALLSELECTED" | "ALLEXCEPT" => {
                let mut cx = if f == "ALLSELECTED" { (*e.cx).clone() } else { Cx { usa: e.cx.usa.clone(), cruza: e.cx.cruza.clone(), ..Default::default() } };
                match a.first() {
                    Some(X::Tab(t)) => { if f == "ALLSELECTED" { self.modifica(f, a, &mut cx, e)? } if f == "ALLEXCEPT" { let fora: Vec<C> = a[1..].iter().map(|x| self.c_de(Some(x), f)).collect::<Result<_>>()?; let cs: Vec<C> = (0..self.m.tabs[*t].cols.len()).map(|i| (*t, i)).filter(|c| !fora.contains(c) && self.col(*c).auto_de.is_none()).collect(); return self.distintas(&cs, &cx) } return Ok(Val::T(Rc::new(Tb::Base(*t, if f == "ALLNOBLANKROW" { self.reais(*t, &cx) } else { self.linhas(*t, &cx) })))) }
                    Some(X::Col(_)) => { let cs = a.iter().map(|x| self.c_de(Some(x), f)).collect::<Result<Vec<_>>>()?; if f == "ALLSELECTED" { self.modifica(f, a, &mut cx, e)? } if f == "ALLNOBLANKROW" && cs.iter().all(|c| c.0 == cs[0].0) { let mut h = HashSet::new(); let r = self.reais(cs[0].0, &cx).iter().map(|&l| cs.iter().map(|c| self.col(*c).v(l as usize).clone()).collect::<Vec<V>>()).filter(|r| h.insert(r.clone())).collect(); return Ok(Self::virt(cs.iter().map(|c| self.cr(*c)).collect(), r)) } return self.distintas(&cs, &cx) }
                    _ => bail!("{f} espera tabela ou colunas"),
                }
            }
            "VALUES" | "DISTINCT" => return match arg(0)? { X::Col(c) => self.distintas(&[*c], &e.cx), X::Tab(t) if f == "VALUES" => Ok(Val::T(Rc::new(Tb::Base(*t, self.linhas(*t, &e.cx))))), x => { let t = self.t(x, e)?; let mut h = HashSet::new(); let mut r = self.linhas_de(&t); r.retain(|x| h.insert(x.clone())); Ok(Self::virt(self.cols(&t), r)) } },
            "RELATED" => { let c = self.c_de(a.first(), f)?; let mut p = &e.rc; while let Some(l) = p { if let Linha::Base(t, r) = &l.v { if let Some(k) = self.caminho(*t, c.0, &e.cx) { return Ok(Val::S(self.col(c).v(self.seguir(*r, &k) as usize).clone())) } } p = &l.prox } bail!("RELATED: não há relação ativa até {}", self.m.tabs[c.0].nome) }
            "RELATEDTABLE" => return self.calcula(arg(0)?, &[], e),
            "SELECTEDVALUE" => { let c = self.c_de(a.first(), f)?; let v = self.valores(c, &e.cx); if v.len() == 1 { self.col(c).dict[v[0] as usize].clone() } else if a.len() > 1 { s(1)? } else { V::Null } }
            "HASONEVALUE" => V::Bool(self.valores(self.c_de(a.first(), f)?, &e.cx).len() == 1),
            "HASONEFILTER" => { let c = self.c_de(a.first(), f)?; V::Bool(match e.cx.f.get(&c) { Some(F::Um(_)) => true, Some(F::Cj(_, m)) => m.iter().filter(|x| **x).count() == 1, None => false }) }
            "ISFILTERED" => V::Bool(match arg(0)? { X::Tab(t) => e.cx.f.keys().any(|k| k.0 == *t) || e.cx.lin.contains_key(t), x => e.cx.f.contains_key(&self.c_de(Some(x), f)?) }),
            "ISCROSSFILTERED" => { let t = match arg(0)? { X::Tab(t) => *t, x => self.c_de(Some(x), f)?.0 }; V::Bool(self.afetada(t, &e.cx, 0)) }
            "ISINSCOPE" => V::Bool(e.cx.escopo.contains(&self.c_de(a.first(), f)?)),
            "EARLIER" => { let c = self.c_de(a.first(), f)?; self.da_linha(c, e, ou(1, 1.0)? as usize)? }
            "LOOKUPVALUE" => {
                let c = self.c_de(a.first(), f)?; let mut k = vec![]; let mut i = 1; while i + 1 < a.len() { k.push((self.c_de(a.get(i), f)?, s(i + 1)?)); i += 2 }
                if k.is_empty() || k.iter().any(|x| x.0 .0 != c.0) { bail!("LOOKUPVALUE(resultado, coluna, valor, ...) com colunas da mesma tabela") }
                let t = &self.m.tabs[c.0]; let mut r: Option<V> = None;
                for l in 0..t.n { let mut ok = true; for (c, v) in &k { ok &= comp(t.cols[c.1].v(l), v).is_ok_and(|o| o.is_eq()) } if ok { let v = t.cols[c.1].v(l); if r.as_ref().is_some_and(|x| x != v) { bail!("LOOKUPVALUE encontrou mais de um valor") } r = Some(v.clone()) } }
                match r { Some(v) => v, None => if i < a.len() { s(i)? } else { V::Null } }
            }
            "TREATAS" => { let t = self.t(arg(0)?, e)?; let cs = a[1..].iter().map(|x| self.c_de(Some(x), f)).collect::<Result<Vec<_>>>()?; if cs.len() != self.cols(&t).len() { bail!("TREATAS: o número de colunas não bate") } return Ok(Self::virt(cs.iter().map(|c| self.cr(*c)).collect(), self.linhas_de(&t))) }
            // tabelas
            "SUMMARIZE" | "SUMMARIZECOLUMNS" if a.iter().any(|x| matches!(x, X::Call(g, _) if matches!(&**g, "ROLLUP" | "ROLLUPADDISSUBTOTAL" | "IGNORE" | "NONVISUAL"))) => return self.mais(f, a, e),
            "SUMMARIZE" | "SUMMARIZECOLUMNS" => {
                let (mut cs, mut ex, mut fl, mut i) = (vec![], vec![], vec![], (f == "SUMMARIZE") as usize);
                while i < a.len() { match &a[i] { X::Col(c) => cs.push(*c), X::K(V::Str(nm)) => { ex.push((nm.to_string(), arg(i + 1)?)); i += 1 } x if f == "SUMMARIZECOLUMNS" => fl.push(self.t(x, e)?), _ => bail!("{f}: argumento {} inesperado", i + 1) } i += 1 }
                let mut cx = if e.rc.is_some() { self.transicao(e) } else { (*e.cx).clone() };
                for t in &fl { self.filtra_tab(&mut cx, t, true)? }
                let ks = if f == "SUMMARIZE" {
                    let t = self.t(arg(0)?, e)?; self.filtra_tab(&mut cx, &t, true)?;
                    if let Tb::Base(k, r) = &*t { let cam = cs.iter().map(|c| self.caminho(*k, c.0, &cx).ok_or_else(|| anyhow!("SUMMARIZE: {} não tem relação com {}", self.m.tabs[c.0].nome, self.m.tabs[*k].nome))).collect::<Result<Vec<_>>>()?; let mut h = HashSet::new(); r.iter().map(|&l| cs.iter().zip(&cam).map(|(c, p)| self.col(*c).cod[self.seguir(l, p) as usize]).collect::<Vec<_>>()).filter(|x| h.insert(x.clone())).collect() } else { self.combos(&cs, &cx)? }
                } else { self.combos(&cs, &cx)? };
                let mut rows = vec![];
                for k in ks { let mut r: Vec<V> = cs.iter().zip(&k).map(|(c, x)| self.col(*c).dict[*x as usize].clone()).collect(); let e2 = Env { cx: Rc::new(self.com(&cx, &cs, &k)), rc: None, vars: e.vars.clone() }; for (_, x) in &ex { r.push(self.s(x, &e2)?) } if f == "SUMMARIZE" || ex.is_empty() || r[cs.len()..].iter().any(|v| !matches!(v, V::Null)) { rows.push(r) } }
                return Ok(Self::virt(cs.iter().map(|c| self.cr(*c)).chain(ex.iter().map(|(n, _)| Cr { nome: n.clone(), org: None })).collect(), rows))
            }
            "ADDCOLUMNS" | "SELECTCOLUMNS" => {
                let t = self.t(arg(0)?, e)?; let mut cs = if f == "ADDCOLUMNS" { self.cols(&t) } else { vec![] }; let mut rows = if f == "ADDCOLUMNS" { self.linhas_de(&t) } else { vec![vec![]; self.tam(&t)] };
                let mut i = 1;
                while i < a.len() { let (nm, x) = if let X::K(V::Str(nm)) = &a[i] { i += 1; (nm.to_string(), arg(i)?) } else if let X::Col(c) = &a[i] { (self.col(*c).nome.clone(), &a[i]) } else { bail!("{f}: esperava o nome da coluna entre aspas") }; for (r, v) in rows.iter_mut().zip(self.mapa(&t, x, e)?) { r.push(v) } cs.push(Cr { nome: nm, org: if let X::Col(c) = x { Some(*c) } else { None } }); i += 1 }
                return Ok(Self::virt(cs, rows))
            }
            "TOPN" => {
                let k = num(0)?.max(0.0) as usize; let t = self.t(arg(1)?, e)?; let mut ch: Vec<(Vec<V>, bool)> = vec![]; let mut i = 2;
                while i < a.len() { let v = self.mapa(&t, &a[i], e)?; let asc = matches!(a.get(i + 1), Some(X::Id(x)) if x == "ASC"); i += 1 + matches!(a.get(i + 1), Some(X::Id(_))) as usize; ch.push((v, asc)) }
                let cmp = |x: usize, y: usize| ch.iter().map(|(v, asc)| { let o = ord(&v[x], &v[y]); if *asc { o } else { o.reverse() } }).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal);
                let mut o: Vec<usize> = (0..self.tam(&t)).collect(); o.sort_by(|x, y| cmp(*x, *y));
                // empates no último lugar entram, como no original
                let fim = if k > 0 && k < o.len() { let u = o[k - 1]; k + o[k..].iter().take_while(|&&x| !ch.is_empty() && cmp(x, u).is_eq()).count() } else { k.min(o.len()) }; o.truncate(fim);
                return Ok(match &*t { Tb::Base(b, r) => { o.sort_unstable(); Val::T(Rc::new(Tb::Base(*b, Rc::new(o.iter().map(|&i| r[i]).collect())))) } t => { let r = self.linhas_de(t); Self::virt(self.cols(t), o.iter().map(|&i| r[i].clone()).collect()) } })
            }
            "CROSSJOIN" | "GENERATE" => {
                let t = self.t(arg(0)?, e)?; let mut cs = self.cols(&t); let mut rows = self.linhas_de(&t);
                if f == "GENERATE" { let (mut o, mut k, mut c2) = (vec![], 0, None); self.cada(&t, e, |e2| { let u = self.t(arg(1)?, e2)?; c2.get_or_insert_with(|| self.cols(&u)); for r in self.linhas_de(&u) { let mut l = rows[k].clone(); l.extend(r); o.push(l) } k += 1; Ok(()) })?; cs.extend(c2.unwrap_or_default()); return Ok(Self::virt(cs, o)) }
                for x in &a[1..] { let u = self.t(x, e)?; cs.extend(self.cols(&u)); let r2 = self.linhas_de(&u); if rows.len() * r2.len() > tb::MAX_LINHAS { bail!("CROSSJOIN passou do limite de linhas") } rows = rows.iter().flat_map(|l| r2.iter().map(move |r| l.iter().chain(r).cloned().collect::<Vec<V>>())).collect() }
                return Ok(Self::virt(cs, rows))
            }
            "UNION" | "INTERSECT" | "EXCEPT" => {
                let t = self.t(arg(0)?, e)?; let cs = self.cols(&t); let mut rows = self.linhas_de(&t);
                for x in &a[1..] { let u = self.t(x, e)?; if self.cols(&u).len() != cs.len() { bail!("{f}: as tabelas têm números de colunas diferentes") } let r = self.linhas_de(&u); if f == "UNION" { rows.extend(r) } else { let h: HashSet<Vec<V>> = r.into_iter().collect(); rows.retain(|x| h.contains(x) == (f == "INTERSECT")) } }
                return Ok(Self::virt(cs, rows))
            }
            _ if f.starts_with("INFO.") => {
                if a.len() % 2 == 1 { bail!("{f}: as restrições vão em pares, nome e valor") } let mut fi = vec![]; for i in (0..a.len()).step_by(2) { fi.push((s(i)?.txt(), s(i + 1)?)) }
                let (cs, rows) = info::tabela(self.m, f, &fi)?; return Ok(Self::virt(cs.into_iter().map(|c| Cr { nome: c.into(), org: None }).collect(), rows))
            }
            "ROW" => { let (mut cs, mut r) = (vec![], vec![]); for p in a.chunks(2) { let [X::K(V::Str(nm)), x] = p else { bail!("ROW(\"nome\", valor, ...)") }; cs.push(Cr { nome: nm.to_string(), org: None }); r.push(self.s(x, e)?) } return Ok(Self::virt(cs, vec![r])) }
            "DATATABLE" => {
                let mut cs = vec![]; let mut tps = vec![]; let mut i = 0;
                while let (Some(X::K(V::Str(nm))), Some(X::Id(tp))) = (a.get(i), a.get(i + 1)) { cs.push(Cr { nome: nm.to_string(), org: None }); tps.push(tp.clone()); i += 2 }
                let Some(X::Lista(ls)) = a.get(i) else { bail!("DATATABLE(\"nome\", TIPO, ..., {{{{valores}}, ...}})") };
                let mut rows = vec![];
                for l in ls { let X::Lista(l) = l else { bail!("DATATABLE: cada linha vai entre chaves") }; if l.len() != cs.len() { bail!("DATATABLE: linha com número de valores diferente das colunas") } rows.push(l.iter().zip(&tps).map(|(x, t)| Ok(tb::converter(&self.s(x, e)?, match &**t { "INTEGER" => "inteiro", "DOUBLE" | "CURRENCY" => "decimal", "DATETIME" => "datahora", "BOOLEAN" => "logico", _ => "texto" }, true))).collect::<Result<Vec<_>>>()?) }
                return Ok(Self::virt(cs, rows))
            }
            "GENERATESERIES" => { let (i, z, p) = (s(0)?, num(1)?, ou(2, 1.0)?); let i0 = n(&i)?; if p <= 0.0 { bail!("GENERATESERIES: o passo precisa ser positivo") } if (z - i0) / p > 1e6 { bail!("GENERATESERIES: valores demais") } let k = ((z - i0) / p + 1e-9).floor(); let rows = (0..=k.max(-1.0) as i64).map(|x| { let v = i0 + x as f64 * p; vec![if matches!(i, V::Date(_)) { V::Date(v) } else { V::Num((v * 1e10).round() / 1e10) }] }).collect::<Vec<_>>(); return Ok(Self::virt(vec![Cr { nome: "Value".into(), org: None }], if k < 0.0 { vec![] } else { rows })) }
            "CALENDAR" | "CALENDARAUTO" => {
                let (i, z) = if f == "CALENDAR" { (dt(&s(0)?)?.unwrap_or(0.0), dt(&s(1)?)?.unwrap_or(0.0)) } else {
                    let d: Vec<f64> = self.m.tabs.iter().filter(|t| !t.calc).flat_map(|t| t.cols.iter()).filter(|c| c.e_data() && c.auto_de.is_none()).flat_map(|c| c.dict.iter().filter_map(V::num)).collect();
                    if d.is_empty() { bail!("CALENDARAUTO: o modelo não tem colunas de data") }
                    let (a, z) = d.iter().fold((f64::MAX, f64::MIN), |(a, z), x| (a.min(*x), z.max(*x))); (ymd(date(a).year(), 1, 1), ymd(date(z).year(), 12, 31))
                };
                if z < i { bail!("{f}: a data final vem antes da inicial") } if z - i > 200_000.0 { bail!("{f}: intervalo grande demais") }
                return Ok(Self::virt(vec![Cr { nome: "Date".into(), org: None }], (i.floor() as i64..=z.floor() as i64).map(|d| vec![V::Date(d as f64)]).collect()))
            }
            // tempo
            "CLOSINGBALANCEWEEK" | "CLOSINGBALANCEMONTH" | "CLOSINGBALANCEQUARTER" | "CLOSINGBALANCEYEAR" | "OPENINGBALANCEWEEK" | "OPENINGBALANCEMONTH" | "OPENINGBALANCEQUARTER" | "OPENINGBALANCEYEAR" => return self.mais(f, a, e),
            "TOTALYTD" | "TOTALQTD" | "TOTALMTD" | "TOTALWTD" => { let g = X::Call(format!("DATES{}", &f[5..]), std::iter::once(arg(1)?.clone()).chain(a[2..].iter().filter(|x| matches!(x, X::K(_))).cloned()).collect()); let fs: Vec<X> = std::iter::once(g).chain(a[2..].iter().filter(|x| !matches!(x, X::K(_))).cloned()).collect(); return self.calcula(arg(0)?, &fs, e) }
            _ if FUNCOES[4].1.split(' ').any(|x| x == f) => return self.tempo_fn(f, a, e),
            // lógica
            "IF" => return if b(&s(0)?)? { self.ev(arg(1)?, e) } else if a.len() > 2 { self.ev(&a[2], e) } else { Ok(Val::S(V::Null)) },
            "SWITCH" => { let k = s(0)?; let mut i = 1; while i + 1 < a.len() { if comp(&k, &s(i)?)?.is_eq() { return self.ev(&a[i + 1], e) } i += 2 } return if i < a.len() { self.ev(&a[i], e) } else { Ok(Val::S(V::Null)) } }
            "AND" => V::Bool(b(&s(0)?)? && b(&s(1)?)?), "OR" => V::Bool(b(&s(0)?)? || b(&s(1)?)?), "NOT" => V::Bool(!b(&s(0)?)?), "TRUE" => V::Bool(true), "FALSE" => V::Bool(false), "BLANK" => V::Null,
            "IFERROR" => { let p = self.prof.get(); match s(0) { Ok(v) => v, Err(_) => { self.prof.set(p); s(1)? } } } "ISERROR" => { let p = self.prof.get(); let r = s(0).is_err(); self.prof.set(p); V::Bool(r) }
            "COALESCE" => { for i in 0..a.len() { let v = s(i)?; if !matches!(v, V::Null) { return Ok(Val::S(v)) } } V::Null }
            "ISBLANK" => V::Bool(matches!(s(0)?, V::Null)), "ISNUMBER" => V::Bool(matches!(s(0)?, V::Num(_) | V::Date(_))), "ISTEXT" => V::Bool(matches!(s(0)?, V::Str(_))), "ISEMPTY" => V::Bool(self.tam(&*self.t(arg(0)?, e)?) == 0), "ERROR" => bail!("{}", tx(0)?),
            // matemática
            "DIVIDE" => { let (p, d) = (s(0)?, num(1)?); if d == 0.0 { if a.len() > 2 { s(2)? } else { V::Null } } else if matches!(p, V::Null) { V::Null } else { V::Num(n(&p)? / d) } }
            "ABS" => V::Num(num(0)?.abs()), "INT" => V::Num(num(0)?.floor()), "SQRT" => { let x = num(0)?; if x < 0.0 { bail!("SQRT de número negativo") } V::Num(x.sqrt()) } "EXP" => V::Num(num(0)?.exp()), "SIGN" => { let x = num(0)?; V::Num(if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { 0.0 }) } "PI" => V::Num(std::f64::consts::PI),
            "LN" | "LOG10" | "LOG" => { let x = num(0)?; if x <= 0.0 { bail!("{f} de número não positivo") } V::Num(match f { "LN" => x.ln(), "LOG10" => x.log10(), _ => x.log(ou(1, 10.0)?) }) }
            "ROUND" | "ROUNDUP" | "ROUNDDOWN" | "TRUNC" => { let v = s(0)?; if matches!(v, V::Null) { return Ok(Val::S(V::Null)) } let (x, k) = (n(&v)?, 10f64.powi(ou(1, 0.0)? as i32)); let y = (x * k * (1.0 + f64::EPSILON)).abs(); V::Num(x.signum() * match f { "ROUND" => y.round(), "ROUNDUP" => (y - 1e-9).ceil(), _ => (y + 1e-9).floor() } / k) }
            "CEILING" | "FLOOR" => { let (x, k) = (num(0)?, ou(1, 1.0)?); if k == 0.0 { V::Num(0.0) } else { V::Num(if f == "CEILING" { (x / k).ceil() } else { (x / k).floor() } * k) } }
            "MOD" => { let (x, k) = (num(0)?, num(1)?); if k == 0.0 { bail!("MOD por zero") } V::Num(x - k * (x / k).floor()) } "QUOTIENT" => { let k = num(1)?; if k == 0.0 { bail!("QUOTIENT por zero") } V::Num((num(0)? / k).trunc()) } "POWER" => V::Num(num(0)?.powf(num(1)?)),
            "RAND" | "RANDBETWEEN" => { let mut g = [0u8; 8]; let _ = getrandom::fill(&mut g); let r = (u64::from_le_bytes(g) >> 11) as f64 / (1u64 << 53) as f64; if f == "RAND" { V::Num(r) } else { let (i, z) = (num(0)?.ceil(), num(1)?.floor()); V::Num(i + (r * (z - i + 1.0)).floor()) } }
            // texto
            "CONCATENATE" => st(tx(0)? + &tx(1)?), "UPPER" => st(tx(0)?.to_uppercase()), "LOWER" => st(tx(0)?.to_lowercase()), "TRIM" => st(tx(0)?.split_whitespace().collect::<Vec<_>>().join(" ")), "LEN" => V::Num(tx(0)?.chars().count() as f64), "EXACT" => V::Bool(tx(0)? == tx(1)?),
            "LEFT" => st(tx(0)?.chars().take(ou(1, 1.0)?.max(0.0) as usize).collect::<String>()), "RIGHT" => { let c: Vec<char> = tx(0)?.chars().collect(); st(c[c.len().saturating_sub(ou(1, 1.0)?.max(0.0) as usize)..].iter().collect::<String>()) }
            "MID" => st(tx(0)?.chars().skip((num(1)? - 1.0).max(0.0) as usize).take(num(2)?.max(0.0) as usize).collect::<String>()),
            "SUBSTITUTE" => { let (t, d, p) = (tx(0)?, tx(1)?, tx(2)?); if d.is_empty() { st(t) } else if a.len() > 3 { let k = num(3)? as usize; let mut i = 0; st(t.split(&*d).enumerate().fold(String::new(), |mut o, (j, x)| { if j > 0 { i += 1; o += if i == k { &p } else { &d } } o + x })) } else { st(t.replace(&*d, &p)) } }
            "REPLACE" => { let c: Vec<char> = tx(0)?.chars().collect(); let i = ((num(1)? - 1.0).max(0.0) as usize).min(c.len()); let k = (i + num(2)?.max(0.0) as usize).min(c.len()); st(c[..i].iter().collect::<String>() + &tx(3)? + &c[k..].iter().collect::<String>()) }
            "SEARCH" | "FIND" => { let (p, t) = (tx(0)?, tx(1)?); let (p, t) = if f == "SEARCH" { (p.to_lowercase(), t.to_lowercase()) } else { (p, t) }; let i0 = (ou(2, 1.0)? - 1.0).max(0.0) as usize; let c: Vec<char> = t.chars().collect(); let r: String = c.iter().skip(i0).collect(); match r.find(&p) { Some(i) => V::Num((i0 + r[..i].chars().count() + 1) as f64), None => if a.len() > 3 { s(3)? } else { bail!("{f}: '{p}' não foi encontrado") } } }
            "CONTAINSSTRING" => V::Bool(tx(0)?.to_lowercase().contains(&tx(1)?.to_lowercase())), "FORMAT" => { let v = s(0)?; let v = if let V::Str(x) = &v { ler_data(x).map(V::Date).or_else(|| ler_num(x, true).map(V::Num)).unwrap_or(v) } else { v }; st(formatar(&v, &tx(1)?)) } "VALUE" => { let v = s(0)?; V::Num(n(&v)?) } "FIXED" => st(crate::fmt::numero(num(0)?, ou(1, 2.0)?.max(0.0) as usize, true)),
            "REPT" => { let k = num(1)?.max(0.0) as usize; let t = tx(0)?; if k * t.len() > 100_000 { bail!("REPT: texto grande demais") } st(t.repeat(k)) } "UNICHAR" => st(char::from_u32(num(0)? as u32).ok_or_else(|| anyhow!("UNICHAR: código inválido"))?.to_string()),
            // data
            "DATE" => V::Date(ymd(num(0)? as i32, num(1)? as i32, num(2)? as i32)), "TIME" => V::Date((num(0)? * 3600.0 + num(1)? * 60.0 + num(2)?) / 86400.0),
            "TODAY" => V::Date(serial(chrono::Local::now().naive_local()).floor()), "NOW" => V::Date(serial(chrono::Local::now().naive_local())), "DATEVALUE" => dt(&s(0)?)?.map_or(V::Null, V::Date),
            "YEAR" | "QUARTER" | "MONTH" | "DAY" | "HOUR" | "MINUTE" | "SECOND" | "WEEKDAY" | "WEEKNUM" => { let Some(d) = dt(&s(0)?)? else { return Ok(Val::S(V::Null)) }; let x = date(d); V::Num(match f { "YEAR" => x.year() as f64, "QUARTER" => (x.month0() / 3 + 1) as f64, "MONTH" => x.month() as f64, "DAY" => x.day() as f64, "HOUR" => x.hour() as f64, "MINUTE" => x.minute() as f64, "SECOND" => x.second() as f64, "WEEKDAY" => { let w = x.weekday(); match ou(1, 1.0)? as i32 { 2 => w.number_from_monday() as f64, 3 => w.num_days_from_monday() as f64, _ => w.number_from_sunday() as f64 } } _ => { let j = date(ymd(x.year(), 1, 1)).weekday(); let k = if ou(1, 1.0)? as i32 == 2 { j.num_days_from_monday() } else { j.num_days_from_sunday() }; ((x.ordinal0() + k) / 7 + 1) as f64 } }) }
            "EDATE" | "EOMONTH" => { let Some(d) = dt(&s(0)?)? else { return Ok(Val::S(V::Null)) }; let x = date(d); let m = x.month() as i32 + num(1)? as i32; let u = ymd(x.year(), m + 1, 1) - 1.0; V::Date(if f == "EOMONTH" { u } else { (ymd(x.year(), m, 1) + x.day() as f64 - 1.0).min(u) }) }
            "DATEDIFF" => { let (Some(i), Some(z)) = (dt(&s(0)?)?, dt(&s(1)?)?) else { return Ok(Val::S(V::Null)) }; let Some(X::Id(u)) = a.get(2) else { bail!("DATEDIFF: informe DAY, MONTH, YEAR...") }; let (p, q) = (date(i), date(z)); let m = |d: chrono::NaiveDateTime| d.year() * 12 + d.month0() as i32; V::Num(match &**u { "DAY" => z.floor() - i.floor(), "WEEK" => ((z.floor() - 1.0) / 7.0).floor() - ((i.floor() - 1.0) / 7.0).floor(), "MONTH" => (m(q) - m(p)) as f64, "QUARTER" => (m(q) / 3 - m(p) / 3) as f64, "YEAR" => (q.year() - p.year()) as f64, "HOUR" => ((z * 24.0 + 1e-9).floor()) - (i * 24.0 + 1e-9).floor(), "MINUTE" => (z * 1440.0 + 1e-7).floor() - (i * 1440.0 + 1e-7).floor(), "SECOND" => ((z - i) * 86400.0).round(), u => bail!("DATEDIFF: intervalo desconhecido {u}") }) }
            _ => return match self.def(f, a, e)? { Some(v) => Ok(v), None => self.mais(f, a, e) },
        };
        Ok(Val::S(v))
    }
    fn distintas(&self, cs: &[C], cx: &Cx) -> Result<Val> { Ok(Self::virt(cs.iter().map(|c| self.cr(*c)).collect(), self.combos(cs, cx)?.into_iter().map(|k| cs.iter().zip(k).map(|(c, x)| self.col(*c).dict[x as usize].clone()).collect()).collect())) }
}
fn estat(f: &str, mut v: Vec<f64>, p: f64) -> Result<V> {
    let k = v.len() as f64;
    if v.is_empty() { return Ok(V::Null) }
    Ok(V::Num(match f {
        "PRODUCT" => v.iter().product(),
        "PERCENTILE.INC" | "PERCENTILE.EXC" => { v.sort_by(f64::total_cmp); let x = if f.ends_with("INC") { p * (k - 1.0) } else { p * (k + 1.0) - 1.0 }; if !(0.0..=1.0).contains(&p) || x < 0.0 || x > k - 1.0 { bail!("{f}: percentil fora do intervalo") } let i = x.floor() as usize; v[i] + (v[(i + 1).min(v.len() - 1)] - v[i]) * x.fract() }
        _ => { if v.len() < 2 { bail!("{f} precisa de pelo menos dois valores") } let m = v.iter().sum::<f64>() / k; let s = v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (k - 1.0); if f.starts_with("STDEV") { s.sqrt() } else { s } }
    }))
}
fn env0() -> Env { Env { cx: Rc::new(Cx::default()), rc: None, vars: None } }
/// Fórmula por linha sobre uma tabela solta (coluna personalizada do editor de consultas). Erro de linha vira célula com erro.
pub fn coluna(t: &Tab, f: &str) -> Result<Vec<V>> {
    let m = Modelo::default(); let ev = Ev::new(&m); let x = preparar(&m, f)?;
    let cs: Rc<Vec<Cr>> = Rc::new(t.cols.iter().map(|c| Cr { nome: c.clone(), org: None }).collect());
    let nulos = Rc::new(vec![V::Null; t.cols.len()]);
    if let Err(e) = ev.s(&x, &env0().linha(Linha::Virt(cs.clone(), nulos))) { if e.to_string().contains("não encontrei") { return Err(e) } }
    Ok(t.rows.iter().map(|r| { ev.prof.set(0); ev.s(&x, &env0().linha(Linha::Virt(cs.clone(), Rc::new(r.clone())))).unwrap_or_else(|e| V::Err(Arc::from(e.to_string()))) }).collect())
}
pub fn coluna_calculada(m: &Modelo, t: usize, f: &str) -> Result<Vec<V>> { let ev = Ev::new(m); let x = preparar(m, f)?; let e = env0(); (0..m.tabs[t].n as u32).map(|l| ev.s(&x, &e.linha(Linha::Base(t, l)))).collect() }
fn para_tab(ev: &Ev, v: Val) -> Tab {
    match v {
        Val::S(v) => Tab { cols: vec!["Valor".into()], tipos: vec![tb::tipo_de(std::slice::from_ref(&v)).into()], rows: vec![vec![v]], forma: String::new() },
        Val::T(t) => { let cs = ev.cols(&t); let rows = ev.linhas_de(&t); let mut nomes: Vec<String> = vec![]; for c in &cs { let mut k = c.nome.clone(); let mut i = 1; while nomes.iter().any(|x| igual(x, &k)) { k = format!("{}_{i}", c.nome); i += 1 } nomes.push(k) }
            Tab { tipos: cs.iter().enumerate().map(|(i, c)| match c.org { Some(o) => ev.col(o).tipo.clone(), None => tb::tipo_de(&rows.iter().map(|r| r[i].clone()).collect::<Vec<_>>()).into() }).collect(), cols: nomes, rows, forma: String::new() } }
    }
}
pub fn tabela(m: &Modelo, f: &str) -> Result<Tab> { let ev = Ev::new(m); let x = preparar(m, f)?; match ev.ev(&x, &env0())? { v @ Val::T(_) => Ok(para_tab(&ev, v)), _ => bail!("a fórmula precisa devolver uma tabela") } }
/// Avalia uma expressão que já não depende de contexto (usada pelos cálculos visuais).
pub fn constante(ev: &Ev, a: &Ast) -> Result<V> { ev.s(&compilar(ev.m, a, &mut vec![])?, &env0()) }
pub fn iguais(a: &V, b: &V) -> bool { comp(a, b).is_ok_and(|o| o.is_eq()) }
/// Primeiro resultado da consulta.
pub fn consultar(m: &Modelo, f: &str) -> Result<Tab> { Ok(consultar_todos(m, f)?.swap_remove(0)) }
/// Confere se a medida compila e não se chama em círculo.
pub fn conferir(m: &Modelo, i: usize) -> Result<()> {
    fn anda(m: &Modelo, i: usize, p: &mut Vec<usize>) -> Result<()> {
        if p.contains(&i) { bail!("dependência circular em [{}]", m.meds[i].nome) }
        p.push(i);
        let x = compilar(m, m.meds[i].ast.as_ref().map_err(|e| anyhow!("{e}"))?, &mut vec![])?;
        fn meds(x: &X, o: &mut Vec<usize>) { match x { X::Med(i) => o.push(*i), X::Call(_, a) | X::Lista(a) => a.iter().for_each(|x| meds(x, o)), X::Bin(_, a, b) => { meds(a, o); meds(b, o) } X::Un(_, a) => meds(a, o), X::Vars(v, r) => { v.iter().for_each(|x| meds(&x.1, o)); meds(r, o) } _ => {} } }
        let mut o = vec![]; meds(&x, &mut o); o.sort_unstable(); o.dedup();
        for k in o { anda(m, k, p)? }
        p.pop(); Ok(())
    }
    anda(m, i, &mut vec![])
}
