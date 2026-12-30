//! DAX além da fórmula solta: consultas com DEFINE, funções do usuário, grupos de cálculo e segurança.
use super::*;
use crate::lang::{consulta_dax, ConsultaDax, FnDax};

#[derive(Debug, Clone)]
pub struct Funcao { pub nome: String, pub formula: String, pub f: std::result::Result<FnDax, String> }
#[derive(Debug, Clone)]
pub struct Item { pub nome: String, pub ast: std::result::Result<Ast, String>, pub formato: Option<Ast> }
/// Grupo de cálculo: uma tabela cuja coluna escolhe a fórmula que embrulha a medida.
#[derive(Debug, Clone)]
pub struct Grupo { pub col: C, pub prec: i64, pub itens: Vec<Item>, pub sem: Option<Item>, pub varias: Option<Item> }

thread_local! { static FUNDO: Cell<usize> = const { Cell::new(0) }; static CONTA: Cell<u64> = const { Cell::new(0) }; static USUARIO: RefCell<Option<String>> = const { RefCell::new(None) }; }
/// Pessoa simulada em "Exibir como"; vale até a próxima chamada nesta thread.
pub fn finge(u: Option<String>) { USUARIO.with(|x| *x.borrow_mut() = u) }
pub(super) fn fingido() -> Option<String> { USUARIO.with(|x| x.borrow().clone()) }

/// Troca nomes por expressões dentro do corpo de uma função; variáveis do corpo ganham nome próprio para não capturar as de quem chama.
fn troca(a: &Ast, m: &[(String, Ast)], k: u64) -> Ast {
    let ach = |n: &str| m.iter().rev().find(|x| igual(&x.0, n)).map(|x| &x.1); let l = |v: &[Ast]| v.iter().map(|x| troca(x, m, k)).collect::<Vec<_>>(); let b = |x: &Ast| Box::new(troca(x, m, k));
    match a {
        Ast::Id(i) => ach(i).cloned().unwrap_or_else(|| a.clone()),
        Ast::Col(Some(t), c) => match ach(t) { Some(Ast::Id(n)) => Ast::Col(Some(n.clone()), c.clone()), _ => a.clone() },
        Ast::Call(f, v) => Ast::Call(f.clone(), l(v)), Ast::List(v) => Ast::List(l(v)), Ast::Un(o, x) => Ast::Un(o, b(x)), Ast::Bin(o, x, y) => Ast::Bin(o, b(x), b(y)),
        Ast::Var(vs, r) => { let mut m2 = m.to_vec(); let mut o = vec![]; for (n, x) in vs { let x = troca(x, &m2, k); let nv = format!("{n}#{k}"); m2.push((n.clone(), Ast::Id(nv.clone()))); o.push((nv, x)) } Ast::Var(o, Box::new(troca(r, &m2, k))) }
        _ => a.clone(),
    }
}
/// Chamada de função do usuário vira a fórmula do corpo com os argumentos no lugar.
fn expande(f: &Funcao, args: &[Ast]) -> Result<Ast> {
    let d = f.f.as_ref().map_err(|e| anyhow!("função {}: {e}", f.nome))?; let args = if d.ps.is_empty() && args.len() == 1 && args[0] == Ast::Id("Blank".into()) { &[] } else { args };
    if args.len() != d.ps.len() { bail!("{} espera {} argumento(s) e recebeu {}", f.nome, d.ps.len(), args.len()) }
    let k = CONTA.with(|c| { c.set(c.get() + 1); c.get() }); let (mut m, mut vs) = (vec![], vec![]);
    for (p, a) in d.ps.iter().zip(args) {
        let ok = match &*p.tipo { "COLUMNREF" => matches!(a, Ast::Col(Some(_), _)), "MEASUREREF" => matches!(a, Ast::Col(_, _)), "TABLEREF" | "CALENDARREF" => matches!(a, Ast::Id(_)), "ANYREF" => matches!(a, Ast::Id(_) | Ast::Col(_, _)), _ => true };
        if !ok { bail!("{}: o parâmetro '{}' espera uma referência de {}", f.nome, p.nome, match &*p.tipo { "COLUMNREF" => "coluna", "MEASUREREF" => "medida", "TABLEREF" => "tabela", "CALENDARREF" => "calendário", _ => "tabela, coluna ou medida" }) }
        let conv = match &*p.sub { "INT64" => "INTEGER", "DECIMAL" => "CURRENCY", "DOUBLE" => "DOUBLE", "STRING" => "STRING", "DATETIME" => "DATETIME", "BOOLEAN" => "BOOLEAN", _ => "" };
        let a = if conv.is_empty() { a.clone() } else { Ast::Call("CONVERT".into(), vec![a.clone(), Ast::Id(conv.into())]) };
        if p.expr { m.push((p.nome.clone(), a)) } else { let n = format!("{}#{k}", p.nome); vs.push((n.clone(), a)); m.push((p.nome.clone(), Ast::Id(n))) }
    }
    let c = troca(&d.corpo, &m, k); Ok(if vs.is_empty() { c } else { Ast::Var(vs, Box::new(c)) })
}
pub(super) fn chama_usuario(m: &Modelo, f: &str, args: &[Ast], vars: &mut Vec<String>) -> Option<Result<X>> {
    let fu = m.funcs.iter().find(|x| igual(&x.nome, f))?;
    if FUNDO.with(|x| x.get()) > 40 { return Some(Err(anyhow!("a função {} se chama em círculo", fu.nome))) }
    FUNDO.with(|x| x.set(x.get() + 1)); let r = expande(fu, args).and_then(|a| compilar(m, &a, vars)); FUNDO.with(|x| x.set(x.get() - 1)); Some(r)
}
/// Confere uma função: compila o corpo quando dá para saber os argumentos; recursão sempre aparece.
pub fn confere_funcao(m: &Modelo, i: usize) -> Result<()> {
    let f = &m.funcs[i]; let d = f.f.as_ref().map_err(|e| anyhow!("{e}"))?;
    fn chamadas(a: &Ast, o: &mut Vec<String>) { match a { Ast::Call(f, v) => { o.push(f.clone()); v.iter().for_each(|x| chamadas(x, o)) } Ast::List(v) => v.iter().for_each(|x| chamadas(x, o)), Ast::Un(_, x) => chamadas(x, o), Ast::Bin(_, x, y) => { chamadas(x, o); chamadas(y, o) } Ast::Var(v, r) => { v.iter().for_each(|x| chamadas(&x.1, o)); chamadas(r, o) } _ => {} } }
    let (mut fila, mut vis): (Vec<String>, Vec<String>) = (vec![], vec![]); chamadas(&d.corpo, &mut fila);
    while let Some(n) = fila.pop() {
        if igual(&n, &f.nome) { bail!("a função {} se chama em círculo", f.nome) }
        if vis.iter().any(|x| igual(x, &n)) { continue }
        match m.funcs.iter().find(|x| igual(&x.nome, &n)) { Some(g) => { if let Ok(d) = &g.f { chamadas(&d.corpo, &mut fila) } } None => { let u = n.to_uppercase(); if !FUNCOES.iter().any(|(_, x)| x.split(' ').any(|y| y == u)) { bail!("função não disponível: {n}") } } } vis.push(n);
    }
    Ok(())
}

impl Ev<'_> {
    fn pronto(&self, a: &Ast) -> Result<Rc<X>> { let k = a as *const Ast as usize; if let Some(x) = self.itens.borrow().get(&k) { return Ok(x.clone()) } let x = Rc::new(compilar(self.m, a, &mut vec![])?); self.itens.borrow_mut().insert(k, x.clone()); Ok(x) }
    /// Próximo grupo de cálculo a aplicar, do maior para o menor, e o contexto já sem ele.
    fn proximo(&self, cx: &Cx) -> Result<Option<(&Item, Cx)>> {
        for (gi, g) in self.m.grupos.iter().enumerate() {
            let t = g.col.0; let filtrado = cx.lin.contains_key(&t) || cx.f.keys().any(|k| k.0 == t);
            if !filtrado { if let Some(i) = &g.sem { if !cx.sem.contains(&gi) { let mut c = cx.clone(); c.sem.push(gi); return Ok(Some((i, c))) } } continue }
            let v: Vec<u32> = self.valores(g.col, cx).into_iter().filter(|&k| k != 0).collect(); let mut c = cx.clone(); Self::limpa(&mut c, &[t]); if !c.sem.contains(&gi) { c.sem.push(gi) }
            if let [k] = v[..] { let n = self.col(g.col).dict[k as usize].txt(); if let Some(i) = g.itens.iter().find(|i| igual(&i.nome, &n)) { return Ok(Some((i, c))) } }
            if let Some(i) = &g.varias { return Ok(Some((i, c))) }
        }
        Ok(None)
    }
    /// Medida embrulhada pelo item de cálculo escolhido, se houver.
    pub(super) fn embrulha(&self, i: usize, cx: &Rc<Cx>) -> Result<Option<Val>> {
        if self.m.grupos.is_empty() { return Ok(None) }
        let Some((it, mut c)) = self.proximo(cx)? else { return Ok(None) }; c.sel = Some(i);
        let x = self.pronto(it.ast.as_ref().map_err(|e| anyhow!("item de cálculo {}: {e}", it.nome))?)?; Ok(Some(self.ev(&x, &Env { cx: Rc::new(c), rc: None, vars: None })?))
    }
    /// Máscara calculada: a do item de cálculo ou a da própria medida. `None` mantém a fixa.
    pub fn mascara(&self, i: usize, cx: &Rc<Cx>) -> Option<String> {
        let me = &self.m.meds[i]; if self.m.grupos.is_empty() && me.formato_dax.is_none() { return None }
        let calc = |a: &Ast, cx: Rc<Cx>| self.pronto(a).and_then(|x| self.s(&x, &Env { cx, rc: None, vars: None })).ok().map(|v| v.txt()).filter(|s| !s.is_empty());
        match self.proximo(cx).ok()? { Some((it, mut c)) => { c.sel = Some(i); let c = Rc::new(c); match &it.formato { Some(f) => calc(f, c), None => self.mascara(i, &c) } } None => me.formato_dax.as_ref().and_then(|f| calc(f, cx.clone())) }
    }
    pub(super) fn def(&self, f: &str, a: &[X], e: &Env) -> Result<Option<Val>> {
        let sel = || e.cx.sel.ok_or_else(|| anyhow!("{f} só funciona dentro de um item de cálculo"));
        Ok(Some(match f {
            "SELECTEDMEASURE" => { let i = sel()?; let cx = if e.rc.is_some() { Rc::new(self.transicao(e)) } else { e.cx.clone() }; self.med(i, &cx)? }
            "SELECTEDMEASURENAME" => Val::S(st(&self.m.meds[sel()?].nome)),
            "SELECTEDMEASUREFORMATSTRING" => { let i = sel()?; Val::S(st(self.mascara(i, &e.cx).unwrap_or_else(|| self.m.meds[i].formato.clone()))) }
            "ISSELECTEDMEASURE" => { let i = sel()?; let mut r = false; for x in a { match x { X::Med(k) => r |= *k == i, _ => bail!("ISSELECTEDMEASURE espera medidas") } } Val::S(V::Bool(r)) }
            "DETAILROWS" => { let Some(X::Med(i)) = a.first() else { bail!("DETAILROWS espera uma medida") }; let cx = if e.rc.is_some() { Rc::new(self.transicao(e)) } else { e.cx.clone() }; let env = Env { cx, rc: None, vars: None }; match &self.m.meds[*i].detalhe { Some(d) => self.ev(&*self.pronto(d)?, &env)?, None => { let t = self.m.tab(&self.m.meds[*i].tabela).ok_or_else(|| anyhow!("a medida não tem linhas de detalhe"))?; self.ev(&X::Tab(t), &env)? } } }
            "RUNNINGSUM" | "MOVINGAVERAGE" | "PREVIOUS" | "NEXT" | "FIRST" | "LAST" | "RANGE" | "COLLAPSE" | "COLLAPSEALL" | "EXPAND" | "EXPANDALL" | "ISATLEVEL" | "LOOKUP" | "LOOKUPWITHTOTALS" => bail!("{f} só funciona em cálculo visual"),
            _ => return Ok(None),
        }))
    }
}

/// Linhas da tabela que passam no filtro de segurança.
pub fn passa(m: &Modelo, t: usize, f: &str) -> Result<Vec<bool>> { let ev = Ev::new(m); let x = preparar(m, f)?; let e = env0(); let mut v = (0..m.tabs[t].n as u32).map(|l| b(&ev.s(&x, &e.linha(Linha::Base(t, l)))?)).collect::<Result<Vec<_>>>()?; v.push(false); Ok(v) }
/// Linhas visíveis de cada tabela com as máscaras aplicadas e espalhadas pelas relações.
pub fn visiveis(m: &Modelo, mk: &[(usize, Vec<bool>)]) -> Vec<Vec<u32>> {
    let ev = Ev::new(m); let mut cx = Cx::default(); for (i, r) in m.rels.iter().enumerate() { if r.ambas && !r.seg { cx.cruza.push((i, 1)) } }
    for (t, v) in mk { ev.por_linhas(&mut cx, *t, v.clone()) }
    (0..m.tabs.len()).map(|t| { let n = m.tabs[t].n as u32; ev.linhas(t, &cx).iter().copied().filter(|&l| l < n).collect() }).collect()
}

/// Modelo com as definições de DEFINE valendo por cima das salvas.
fn com_defs(m: &Modelo, q: &ConsultaDax) -> Result<Modelo> {
    let mut m = m.clone();
    for d in &q.defs { if let Some(f) = &d.func { m.funcs.retain(|x| !igual(&x.nome, &d.nome)); m.funcs.push(Funcao { nome: d.nome.clone(), formula: d.texto.clone(), f: Ok(f.clone()) }) } }
    for i in 0..m.funcs.len() { if q.defs.iter().any(|d| d.func.is_some() && igual(&d.nome, &m.funcs[i].nome)) { confere_funcao(&m, i)? } }
    for d in q.defs.iter().filter(|d| d.tipo == "MEASURE") { let a = Ok(d.ast.clone().unwrap_or(Ast::Id("BLANK".into()))); match m.med(&d.nome) { Some(i) => { m.meds[i].ast = a; m.meds[i].formula = d.texto.clone() } None => m.meds.push(super::super::modelo::Medida { tabela: d.tabela.clone().unwrap_or_default(), nome: d.nome.clone(), formula: d.texto.clone(), ast: a, ..Default::default() }) } }
    for d in &q.defs { let Some(a) = &d.ast else { continue }; match &*d.tipo {
        "TABLE" => { let t = { let ev = Ev::new(&m); let x = compilar(&m, a, &mut vec![])?; para_tab(&ev, ev.ev(&x, &env0())?) }; m.poe_tabela(&d.nome, &t) }
        "COLUMN" => { let tn = d.tabela.as_deref().unwrap_or(""); let t = m.tab(tn).ok_or_else(|| anyhow!("tabela não encontrada: {tn}"))?; let v = { let ev = Ev::new(&m); let x = compilar(&m, a, &mut vec![])?; let e = env0(); (0..m.tabs[t].n as u32).map(|l| ev.s(&x, &e.linha(Linha::Base(t, l)))).collect::<Result<Vec<_>>>()? }; m.poe_coluna(t, &d.nome, v) }
        _ => {}
    } }
    for d in q.defs.iter().filter(|d| d.tipo == "MEASURE") { if let Some(i) = m.med(&d.nome) { conferir(&m, i).map_err(|e| e.context(format!("medida [{}]", d.nome)))? } }
    Ok(m)
}
/// Todos os resultados da consulta: `DEFINE ... EVALUATE ... ORDER BY ... START AT ...`, repetidos, ou uma expressão solta.
pub fn consultar_todos(m: &Modelo, f: &str) -> Result<Vec<Tab>> {
    let q = consulta_dax(f)?; if q.avals.is_empty() { bail!("falta EVALUATE depois de DEFINE") }
    let novo; let m = if q.defs.iter().any(|d| d.tipo != "VAR") { novo = com_defs(m, &q)?; &novo } else { m };
    let vs: Vec<(String, Ast)> = q.defs.iter().filter(|d| d.tipo == "VAR").filter_map(|d| Some((d.nome.clone(), d.ast.clone()?))).collect();
    let env = |a: &Ast| if vs.is_empty() { a.clone() } else { Ast::Var(vs.clone(), Box::new(a.clone())) };
    let ev = Ev::new(m); let mut o = vec![];
    for a in &q.avals {
        let v = ev.ev(&compilar(m, &env(&a.ast), &mut vec![])?, &env0())?;
        if a.ordem.is_empty() { o.push(para_tab(&ev, v)); continue }
        let Val::T(t) = v else { bail!("ORDER BY precisa de uma tabela") }; let cs = Rc::new(ev.cols(&t)); let mut ks = vec![];
        for (x, d) in &a.ordem { let x = match x { Ast::Col(_, c) if cs.iter().any(|k| igual(&k.nome, c)) => X::Nome(c.clone()), x => compilar(m, &env(x), &mut vec![])? }; ks.push((x, *d)) }
        let mut rs = vec![]; for r in ev.linhas_de(&t) { let e = env0().linha(Linha::Virt(cs.clone(), Rc::new(r.clone()))); let k = ks.iter().map(|(x, _)| ev.s(x, &e)).collect::<Result<Vec<V>>>().map_err(|e| e.context("ORDER BY"))?; rs.push((k, r)) }
        let cmp = |a: &[V], b: &[V]| a.iter().zip(b).zip(&ks).map(|((a, b), (_, d))| { let r = ord(a, b); if *d { r.reverse() } else { r } }).find(|r| r.is_ne()).unwrap_or(std::cmp::Ordering::Equal);
        rs.sort_by(|a, b| cmp(&a.0, &b.0));
        if a.de.len() > ks.len() { bail!("START AT tem mais valores que o ORDER BY") }
        if !a.de.is_empty() { let k = a.de.iter().map(|x| ev.s(&compilar(m, &env(x), &mut vec![])?, &env0())).collect::<Result<Vec<V>>>()?; rs.retain(|r| cmp(&r.0, &k).is_ge()) }
        let mut t = para_tab(&ev, Val::T(t)); t.rows = rs.into_iter().map(|r| r.1).collect(); o.push(t);
    }
    Ok(o)
}
