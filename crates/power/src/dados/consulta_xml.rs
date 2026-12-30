//! Executa uma consulta FetchXML: atributos, filtros, junções, ordem, páginas, distintos e agregação.
use super::*;
use crate::xml::{Doc, Tipo};
use super::super::fetchxml;

/// Uma tabela da consulta: apelido no SQL, nome de fora e definição (vazia na tabela de ligação N:N).
#[derive(Clone)] struct Ent { al: String, nome: String, d: Option<Def>, tab: String }
/// Coluna pedida: de que entidade, atributo, nome na saída e o elemento, para a agregação.
struct Attr { ent: usize, c: String, saida: String, no: usize }
struct Consulta<'a> { b: &'a Bd, x: &'a Doc, ents: Vec<Ent>, attrs: Vec<Attr>, joins: String, onde: Vec<String>, p: Vec<S>, n: usize, agrega: bool }

fn nome_local(n: &str) -> String { match n { "id" => "_id", "createdon" | "criado" => "_criado", "modifiedon" | "modificado" => "_modificado", "statecode" | "estado" => "_ativo", n => n }.to_owned() }
fn sim(v: &str) -> bool { matches!(v, "true" | "1") }
fn tirando(s: &str) -> String { s.replace('\'', "''") }

impl Consulta<'_> {
    fn at(&self, i: usize, k: &str) -> &str { self.x.nos[i].attrs.iter().find(|a| a.0 == k).map(|a| a.1.as_str()).unwrap_or("") }
    fn filhos(&self, i: usize) -> Vec<usize> { self.x.nos[i].filhos.iter().copied().filter(|f| self.x.nos[*f].tipo == Tipo::Elem).collect() }
    fn tag(&self, i: usize) -> &str { &self.x.nos[i].nome }
    fn novo(&mut self, p: &str) -> String { self.n += 1; format!("{p}{}", self.n) }
    /// Troca os `?` do trecho por parâmetros numerados, para o trecho poder ir em qualquer lugar do SQL.
    fn num(&mut self, t: &str, p: Vec<S>) -> String { let mut o = String::new(); let mut i = self.p.len(); for c in t.chars() { if c == '?' { i += 1; o += &format!("?{i}") } else { o.push(c) } } self.p.extend(p); o }
    fn alvo(&self, n: &str) -> Result<Ent> {
        if let Some(n) = self.b.nns()?.into_iter().find(|x| format!("nn_{}", txt(x, "id")) == n || (!txt(x, "nome").is_empty() && txt(x, "nome") == n)) { return Ok(Ent { al: String::new(), nome: String::new(), d: None, tab: format!("nn_{}", txt(&n, "id")) }) }
        let d = self.b.def(n)?; Ok(Ent { al: String::new(), nome: String::new(), tab: format!("t_{}", txt(&d, "nome")), d: Some(d) })
    }
    /// Coluna crua para ligar duas tabelas.
    fn crua(&self, e: &Ent, c: &str) -> Result<String> { let Some(d) = &e.d else { return match c { "a" | "b" => Ok(format!("{}.{c}", e.al)), _ => bail!("a tabela de ligação só tem as colunas a e b") } }; let c = nome_local(c); if c == "_id" { return Ok(format!("{}.id", e.al)) } let k = coluna(d, &c)?; if matches!(txt(k, "tipo"), "formula" | "acumulada") { bail!("não dá para ligar tabelas por uma coluna calculada") } Ok(format!("{}.c_{}", e.al, txt(k, "nome"))) }
    fn ent(&self, n: &str) -> Result<usize> { if n.is_empty() { return Ok(0) } self.ents.iter().position(|e| e.nome == n).ok_or_else(|| anyhow!("entityname desconhecido: {n}")) }

    // ---------- filtros ----------
    fn valor(&self, d: &Def, c: &str, v: &str) -> Value { if c == "_ativo" { return json!(if v == "0" { 1 } else { 0 }) } if let Ok(k) = coluna(d, c) { match txt(k, "tipo") { "inteiro" | "decimal" | "moeda" | "percentual" | "escolha" => if let Ok(n) = v.parse::<f64>() { return if n.fract() == 0.0 { json!(n as i64) } else { json!(n) } }, "logico" => return json!(sim(v)), _ => {} } } json!(v) }
    fn cond(&mut self, i: usize, padrao: &Ent) -> Result<String> {
        let e = if self.at(i, "entityname").is_empty() { padrao.clone() } else { self.ents[self.ent(self.at(i, "entityname"))?].clone() }; let (c, op) = (nome_local(self.at(i, "attribute")), self.at(i, "operator").to_owned()); let vs: Vec<String> = { let l: Vec<String> = self.filhos(i).into_iter().filter(|f| self.tag(*f) == "value").map(|f| self.x.texto(f)).collect(); if l.is_empty() && self.x.nos[i].attrs.iter().any(|a| a.0 == "value") { vec![self.at(i, "value").to_owned()] } else { l } };
        // um computador, uma pessoa: tudo pertence a quem está usando
        match op.as_str() { "eq-userid" | "eq-useroruserteams" | "eq-userteams" | "eq-useroruserhierarchy" => return Ok("1".into()), "ne-userid" => return Ok("0".into()), _ => {} }
        let Some(d) = &e.d else { let k = self.crua(&e, &c)?; if op != "eq" { bail!("na tabela de ligação só vale o operador eq") } return Ok(self.num(&format!("{k} = ?"), vec![S::Text(vs.first().cloned().unwrap_or_default())])) };
        let v = |s: &str| self.valor(d, &c, s); let um = vs.first().map(|s| v(s)).unwrap_or(Value::Null); let r = vs.first().cloned().unwrap_or_default(); let outra = self.at(i, "valueof").to_owned();
        let k = match op.as_str() {
            _ if !outra.is_empty() => json!({"coluna": c, "op": match op.as_str() { "eq" => "=", "ne" => "<>", "gt" => ">", "ge" => ">=", "lt" => "<", "le" => "<=", _ => bail!("com valueof use eq, ne, gt, ge, lt ou le") }, "tipo_valor": "coluna", "valor": nome_local(&outra)}),
            "eq-userlanguage" | "ne-userlanguage" => json!({"coluna": c, "op": if op.starts_with("eq") { "=" } else { "<>" }, "valor": 1046}),
            "neq" => json!({"coluna": c, "op": "<>", "valor": um}), "last-seven-days" => json!({"coluna": c, "op": "ultimos_dias", "valor": 7}), "next-seven-days" => json!({"coluna": c, "op": "proximos_dias", "valor": 7}),
            "contain-values" | "not-contain-values" => json!({"coluna": c, "op": if op.starts_with("not") { "nao_contem" } else { "contem" }, "valor": vs.iter().map(|s| s.parse::<i64>().map(|n| json!(n)).unwrap_or_else(|_| json!(s))).collect::<Vec<_>>()}),
            "like" | "not-like" => { let nao = op.starts_with("not"); let (a, z) = (r.starts_with('%'), r.ends_with('%') && r.len() > 1); let m = r.trim_matches('%'); if !m.contains(['%', '_', '[']) { let p = match (a, z) { (true, true) => ("contem", "nao_contem"), (false, true) => ("comeca", "nao_comeca"), (true, false) => ("termina", "nao_termina"), _ => ("=", "<>") }; json!({"coluna": c, "op": if nao { p.1 } else { p.0 }, "valor": m}) } else {
                if r.contains('[') { bail!("like com intervalo entre colchetes não é aceito") } let mut q = Sql { joins: String::new(), js: HashMap::new(), p: vec![], aliases: 0 }; let (x, _) = self.b.expr(&mut q, d, "z", &c)?; q.p.push(S::Text(norm(&r))); let t = format!("{}.id IN (SELECT z.id FROM {} z WHERE COALESCE(norm({x}), '') {}LIKE ?)", e.al, e.tab, if nao { "NOT " } else { "" }); return Ok(self.num(&t, q.p)) } }
            o => { let Some(l) = fetchxml::local(o) else { bail!("operador desconhecido: {o}") }; let lista = matches!(l, "em" | "nao_em" | "entre" | "nao_entre"); json!({"coluna": c, "op": l, "valor": if lista { json!(vs.iter().map(|s| v(s)).collect::<Vec<_>>()) } else if vs.len() == 2 { json!([vs[0], vs[1]]) } else { um }}) }
        };
        let mut q = Sql { joins: String::new(), js: HashMap::new(), p: vec![], aliases: 0 }; let w = self.b.cond(&mut q, d, "z", &k)?; if w.is_empty() { return Ok("1".into()) }
        // na junção externa a linha pode não existir: o vazio precisa valer para ela também
        let t = format!("({}.id IN (SELECT z.id FROM {} z{} WHERE {w}){})", e.al, e.tab, q.joins, if op == "null" { format!(" OR {}.id IS NULL", e.al) } else { String::new() }); Ok(self.num(&t, q.p))
    }
    fn filtro(&mut self, i: usize, e: &Ent) -> Result<String> {
        let ou = match self.at(i, "type") { "or" => true, "" | "and" => false, t => bail!("filter type desconhecido: {t}") }; let mut v = vec![];
        for f in self.filhos(i) { let s = match self.tag(f) { "condition" => self.cond(f, e)?, "filter" => self.filtro(f, e)?, "link-entity" => self.existe(f, e)?, t => bail!("elemento inesperado no filtro: {t}") }; if !s.is_empty() { v.push(s) } }
        Ok(if v.is_empty() { String::new() } else { format!("({})", v.join(if ou { " OR " } else { " AND " })) })
    }
    fn chaves(&self, i: usize, e: &Ent, pai: &Ent) -> Result<(String, String)> { let (mut de, mut para) = (self.at(i, "from").to_owned(), self.at(i, "to").to_owned()); if de.is_empty() && para.is_empty() { if let (Some(d), Some(p)) = (&e.d, &pai.d) { if let Some(c) = lista(p, "colunas").iter().find(|c| txt(c, "tipo") == "pesquisa" && c["tabela"] == d["nome"]) { (de, para) = ("id".into(), txt(c, "nome").into()) } else if let Some(c) = lista(d, "colunas").iter().find(|c| txt(c, "tipo") == "pesquisa" && c["tabela"] == p["nome"]) { (de, para) = (txt(c, "nome").into(), "id".into()) } } } if de.is_empty() || para.is_empty() { bail!("link-entity precisa de from e to") } Ok((self.crua(e, &de)?, self.crua(pai, &para)?)) }
    /// Junção que só testa a existência: any, not any, all, not all, exists, in.
    fn existe(&mut self, i: usize, pai: &Ent) -> Result<String> {
        let mut e = self.alvo(self.at(i, "name"))?; e.al = self.novo("x"); let tipo = self.at(i, "link-type").to_owned(); let (a, b) = self.chaves(i, &e, pai)?; let mut w = vec![];
        for f in self.filhos(i) { match self.tag(f) { "filter" => { let s = self.filtro(f, &e)?; if !s.is_empty() { w.push(s) } } "link-entity" => { let s = self.existe(f, &e)?; w.push(s) } "attribute" | "all-attributes" | "order" => {} t => bail!("elemento inesperado: {t}") } }
        let base = format!("SELECT 1 FROM {} {} WHERE {a} = {b}", e.tab, e.al); let com = if w.is_empty() { base.clone() } else { format!("{base} AND {}", w.join(" AND ")) };
        Ok(match tipo.as_str() { "" | "inner" | "outer" | "any" | "not all" | "exists" | "in" | "matchfirstrowusingcrossapply" => format!("EXISTS ({com})"), "not any" => format!("NOT EXISTS ({com})"),
            // all: há registros ligados, mas nenhum atende às condições
            "all" => format!("(EXISTS ({base}) AND NOT EXISTS ({com}))"), t => bail!("link-type desconhecido: {t}") })
    }
    // ---------- entidades ----------
    fn corpo(&mut self, i: usize, eu: usize) -> Result<()> {
        // os filtros ficam por último: podem citar o apelido de uma junção escrita depois deles
        let mut fs = self.filhos(i); fs.sort_by_key(|f| self.tag(*f) == "filter"); for f in fs { match self.tag(f) {
            "attribute" => { let c = nome_local(self.at(f, "name")); if c.is_empty() { bail!("attribute sem name") } if let Some(d) = &self.ents[eu].d { if !c.starts_with('_') { coluna(d, &c)?; } } let a = self.at(f, "alias"); if self.agrega && a.is_empty() { bail!("na agregação cada attribute precisa de alias") } let s = if !a.is_empty() { a.to_owned() } else if eu == 0 { c.clone() } else { format!("{}.{c}", self.ents[eu].nome) }; if self.attrs.iter().any(|x| x.saida == s) { bail!("nome repetido na saída: {s}") } self.attrs.push(Attr { ent: eu, c, saida: s, no: f }) }
            "all-attributes" => { if self.agrega { bail!("all-attributes não vale na agregação") } let d = self.ents[eu].d.clone().unwrap_or_default(); for c in ["_criado", "_modificado", "_ativo"].into_iter().map(str::to_owned).chain(lista(&d, "colunas").iter().map(|c| txt(c, "nome").to_owned())) { let s = if eu == 0 { c.clone() } else { format!("{}.{c}", self.ents[eu].nome) }; if !self.attrs.iter().any(|x| x.saida == s) { self.attrs.push(Attr { ent: eu, c, saida: s, no: f }) } } }
            "order" => {} "filter" => if eu == 0 { let e = self.ents[0].clone(); let s = self.filtro(f, &e)?; if !s.is_empty() { self.onde.push(s) } },
            "link-entity" => self.liga(f, eu)?, t => bail!("elemento inesperado: {t}") } } Ok(())
    }
    fn liga(&mut self, i: usize, pai: usize) -> Result<()> {
        let tipo = self.at(i, "link-type").to_owned(); let p = self.ents[pai].clone(); if matches!(tipo.as_str(), "any" | "not any" | "all" | "not all" | "exists" | "in") { if pai != 0 && self.joins.contains(&format!("LEFT JOIN {} {} ", p.tab, p.al)) { bail!("'{tipo}' dentro de uma junção externa não é aceito") } let s = self.existe(i, &p)?; self.onde.push(s); return Ok(()) }
        if self.ents.len() > 15 { bail!("a consulta aceita até 15 tabelas ligadas") } let mut e = self.alvo(self.at(i, "name"))?; e.al = self.novo("l"); e.nome = if self.at(i, "alias").is_empty() { format!("{}{}", self.at(i, "name"), self.n) } else { self.at(i, "alias").to_owned() }; if self.ents.iter().any(|x| x.nome == e.nome) { bail!("alias repetido: {}", e.nome) } let (a, b) = self.chaves(i, &e, &p)?; let mut on = format!("{a} = {b}");
        for f in self.filhos(i) { if self.tag(f) == "filter" { let s = self.filtro(f, &e)?; if !s.is_empty() { on += &format!(" AND {s}") } } }
        let j = match tipo.as_str() { "" | "inner" | "natural" => "JOIN", "outer" => "LEFT JOIN", "matchfirstrowusingcrossapply" => { let Some(_) = &e.d else { bail!("esta junção precisa de uma tabela") }; let y = self.novo("m"); let a2 = a.replacen(&format!("{}.", e.al), &format!("{y}."), 1); on += &format!(" AND {}.id = (SELECT {y}.id FROM {} {y} WHERE {a2} = {b} ORDER BY {y}.rowid LIMIT 1)", e.al, e.tab); "JOIN" } t => bail!("link-type desconhecido: {t}") };
        let k = self.ents.len(); self.joins += &format!(" {j} {} {} ON {on}", e.tab, e.al); self.ents.push(e); self.corpo(i, k)
    }
    fn expr(&mut self, eu: usize, c: &str) -> Result<(String, Value)> { let e = self.ents[eu].clone(); let Some(d) = &e.d else { return Ok((self.crua(&e, c)?, json!({"tipo": "texto"}))) }; if coluna(d, c).is_ok_and(|k| txt(k, "tipo") == "formula") { bail!("a coluna de fórmula '{c}' só pode ser mostrada, não ordenada nem agregada") } let mut q = Sql { joins: String::new(), js: HashMap::new(), p: vec![], aliases: 900 + self.n }; let (x, k) = self.b.expr(&mut q, d, &e.al, c)?; let x = self.num(&x, q.p); self.n += 1; Ok((x, k)) }
    /// Rótulo da opção ou nome do registro ligado, para ordenar como aparece na tela.
    fn mostrado(&mut self, eu: usize, c: &str, por_valor: bool) -> Result<String> {
        let (x, k) = self.expr(eu, c)?; Ok(match txt(&k, "tipo") { "escolha" if por_valor => format!("CAST({x} AS INTEGER)"), "escolha" => { let o = self.b.opcoes(&k)?; if o.is_empty() { x } else { format!("norm(CASE CAST({x} AS TEXT) {} END)", o.iter().map(|o| format!("WHEN '{}' THEN '{}'", tirando(&crate::fluxos::expr::texto(&o["valor"])), tirando(txt(o, "rotulo")))).collect::<Vec<_>>().join(" ")) } }
            "pesquisa" => { let t = self.b.def(txt(&k, "tabela"))?; format!("norm((SELECT o.c_{} FROM t_{} o WHERE o.id = {x}))", txt(&t, "principal"), txt(&t, "nome")) } _ => format!("norm({x})") })
    }
    fn ordens(&self, i: usize, eu: usize, o: &mut Vec<(usize, usize)>) -> Result<()> { for f in self.filhos(i) { if self.tag(f) == "order" { let e = if self.at(f, "entityname").is_empty() { eu } else { self.ent(self.at(f, "entityname"))? }; o.push((f, e)) } } for f in self.filhos(i) { if self.tag(f) == "link-entity" { let t = self.at(f, "link-type"); if matches!(t, "any" | "not any" | "all" | "not all" | "exists" | "in") { continue } if let Some(k) = self.ents.iter().position(|e| !self.at(f, "alias").is_empty() && e.nome == self.at(f, "alias")) { self.ordens(f, k, o)? } } } Ok(()) }
}

/// `{xml}` → `{tabela, registros, mais, total?, pagina}`.
pub fn executa(b: &Bd, xml: &str) -> Result<Value> {
    if xml.len() > 200_000 { bail!("a consulta é grande demais") } let x = Doc::ler(xml).context("a consulta não é um XML válido")?; let r = x.raiz().filter(|r| x.nos[*r].nome == "fetch").ok_or_else(|| anyhow!("a consulta começa com <fetch>"))?;
    let mut q = Consulta { b, x: &x, ents: vec![], attrs: vec![], joins: String::new(), onde: vec![], p: vec![], n: 0, agrega: false }; let at = |k: &str| q.at(r, k).to_owned();
    for a in &x.nos[r].attrs { if !matches!(a.0.as_str(), "top" | "count" | "page" | "paging-cookie" | "returntotalrecordcount" | "distinct" | "aggregate" | "aggregatelimit" | "useraworderby" | "latematerialize" | "options" | "no-lock" | "version" | "mapping" | "output-format" | "savedqueryid") { bail!("fetch não aceita '{}'", a.0) } }
    // conselhos ao servidor de banco: conferidos, sem efeito aqui (o plano é do SQLite)
    for o in at("options").split(',').map(str::trim).filter(|o| !o.is_empty()) { let k = o.split(' ').next().unwrap_or(""); if !["OptimizeForUnknown", "ForceOrder", "DisableRowGoal", "EnableOptimizerHotfixes", "LoopJoin", "MergeJoin", "HashJoin", "NO_PERFORMANCE_SPOOL", "ENABLE_HIST_AMENDMENT_FOR_ASC_KEYS"].iter().any(|x| x.eq_ignore_ascii_case(k)) { bail!("opção de consulta desconhecida: {o}") } }
    let num = |k: &str, max: usize| -> Result<Option<usize>> { let v = at(k); if v.is_empty() { return Ok(None) } match v.parse::<usize>() { Ok(n) if (1..=max).contains(&n) => Ok(Some(n)), _ => bail!("{k} vai de 1 a {max}") } }; let (top, count, page) = (num("top", 5000)?, num("count", 5000)?, num("page", 1_000_000)?); let pede_total = sim(&at("returntotalrecordcount")); if top.is_some() && (count.is_some() || page.is_some() || pede_total) { bail!("top não combina com page, count nem returntotalrecordcount") }
    let (agrega, distinto, cru) = (sim(&at("aggregate")), sim(&at("distinct")), sim(&at("useraworderby"))); let lim = num("aggregatelimit", 50_000)?; if lim.is_some() && !agrega { bail!("aggregatelimit só vale com aggregate") }
    let es: Vec<usize> = q.filhos(r); let [e0] = es[..] else { bail!("a consulta precisa de uma única entity") }; if q.tag(e0) != "entity" { bail!("esperava <entity>") } q.agrega = agrega; let mut e = q.alvo(q.at(e0, "name"))?; if e.d.is_none() { bail!("comece por uma tabela, não por uma ligação") } e.al = "a".into(); let d0 = e.d.clone().unwrap_or_default(); q.ents.push(e); q.corpo(e0, 0)?;
    let mut os = vec![]; q.ordens(e0, 0, &mut os)?; let onde = |q: &Consulta| if q.onde.is_empty() { String::new() } else { format!(" WHERE {}", q.onde.join(" AND ")) };
    if agrega { return agregada(q, e0, os, lim.unwrap_or(50_000), top, count, page, &onde) }
    let mut ob = vec![]; for (f, eu) in os { if !q.at(f, "alias").is_empty() { bail!("order por alias só vale na agregação") } let c = nome_local(q.at(f, "attribute")); let s = q.mostrado(eu, &c, cru)?; ob.push(format!("{s} {}", if sim(q.at(f, "descending")) { "DESC" } else { "ASC" })) } ob.push("a.criado".into()); ob.push("a.rowid".into());
    // primeiro os ids de cada tabela; os valores saem da leitura normal, com textos, moedas e fórmulas
    let tem: Vec<usize> = q.ents.iter().enumerate().filter(|(_, e)| e.d.is_some()).map(|x| x.0).collect(); let sel = tem.iter().map(|i| format!("{}.id", q.ents[*i].al)).collect::<Vec<_>>().join(", "); let de = format!("FROM {} a{}{}", q.ents[0].tab, q.joins, onde(&q));
    let n = top.or(count).unwrap_or(5000); let ini = (page.unwrap_or(1) - 1) * n; let sql = format!("SELECT {sel} {de} ORDER BY {} LIMIT {} OFFSET {}", ob.join(", "), if distinto { 50_001 } else { n + 1 }, if distinto { 0 } else { ini });
    let mut st = b.c.prepare(&sql)?; let mut rs = st.query(params_from_iter(q.p.iter()))?; let mut ls: Vec<Vec<Option<String>>> = vec![]; while let Some(r) = rs.next()? { ls.push((0..tem.len()).map(|i| r.get(i)).collect::<rusqlite::Result<_>>()?) } drop(rs); drop(st); if distinto && ls.len() > 50_000 { bail!("distinct aceita até 50.000 linhas; filtre antes") }
    let mut mais = !distinto && ls.len() > n; if !distinto { ls.truncate(n) } let mut regs: Vec<HashMap<String, Map<String, Value>>> = vec![];
    for (k, i) in tem.iter().enumerate() { let mut m = HashMap::new(); if q.attrs.iter().any(|a| a.ent == *i) { let ids: Vec<&String> = ls.iter().filter_map(|l| l[k].as_ref()).collect::<HashSet<_>>().into_iter().collect(); let d = q.ents[*i].d.clone().unwrap_or_default(); for p in ids.chunks(500) { for r in b.consultar(&d, &json!({"ids": p, "n": 500, "inativos": true}))?.linhas { m.insert(r["_id"].as_str().unwrap_or("").to_owned(), r); } } } regs.push(m) }
    let mut o = vec![]; let mut vistos = HashSet::new(); for l in &ls { let mut m = Map::new(); let mut t = Map::new(); if !distinto { m.insert("_id".into(), json!(l[0])); } for a in &q.attrs { let Some(k) = tem.iter().position(|i| *i == a.ent) else { bail!("a tabela de ligação não tem colunas para mostrar") }; let Some(r) = l[k].as_ref().and_then(|i| regs[k].get(i)) else { continue }; let v = r.get(&a.c).cloned().unwrap_or(Value::Null); if v.is_null() { continue } if let Some(x) = r["_texto"].get(&a.c) { t.insert(a.saida.clone(), x.clone()); } m.insert(a.saida.clone(), v); } m.insert("_texto".into(), Value::Object(t)); let v = Value::Object(m); if !distinto || vistos.insert(v.to_string()) { o.push(v) } }
    if distinto { mais = o.len() > ini + n; o = o.into_iter().skip(ini).take(n).collect() } let mut res = json!({"tabela": d0["nome"], "registros": o, "mais": mais, "pagina": page.unwrap_or(1), "colunas": q.attrs.iter().map(|a| json!(a.saida)).collect::<Vec<_>>()});
    if pede_total { let k: i64 = if distinto { vistos.len() as i64 } else { b.c.query_row(&format!("SELECT COUNT(*) FROM (SELECT 1 {de} LIMIT 5001)"), params_from_iter(usados(&de, &q.p).iter()), |r| r.get(0))? }; res["total"] = json!(k.min(5000)); res["passou_do_limite"] = json!(k > 5000) } Ok(res)
}
/// Parâmetros até o maior número citado no trecho: o SQLite recusa parâmetros a mais.
fn usados(sql: &str, p: &[S]) -> Vec<S> { let m = sql.split('?').skip(1).filter_map(|x| x.chars().take_while(char::is_ascii_digit).collect::<String>().parse::<usize>().ok()).max().unwrap_or(0); p[..m].to_vec() }

#[allow(clippy::too_many_arguments)]
fn agregada(mut q: Consulta, e0: usize, os: Vec<(usize, usize)>, lim: usize, top: Option<usize>, count: Option<usize>, page: Option<usize>, onde: &dyn Fn(&Consulta) -> String) -> Result<Value> {
    let _ = e0; let attrs = std::mem::take(&mut q.attrs); if attrs.is_empty() { bail!("a agregação precisa de ao menos um attribute") } let (mut sel, mut grupo, mut info) = (vec![], vec![], vec![]);
    for a in &attrs {
        let (f, dg, linha) = (q.at(a.no, "aggregate").to_owned(), q.at(a.no, "dategrouping").to_owned(), q.at(a.no, "rowaggregate").to_owned()); let g = sim(q.at(a.no, "groupby")); if g && !f.is_empty() { bail!("'{}' agrupa ou agrega, não os dois", a.saida) }
        if !linha.is_empty() { if linha != "CountChildren" { bail!("rowaggregate aceita só CountChildren") } let e = q.ents[a.ent].clone(); let d = e.d.clone().unwrap_or_default(); let p = lista(&d, "colunas").iter().find(|c| c["hierarquia"] == true && txt(c, "tipo") == "pesquisa").ok_or_else(|| anyhow!("CountChildren precisa de uma tabela com hierarquia"))?; let x = format!("(SELECT COUNT(*) FROM {} h WHERE h.c_{} = {}.id)", e.tab, txt(p, "nome"), e.al); sel.push(x.clone()); grupo.push(x); info.push((a.saida.clone(), json!({"tipo": "inteiro"}))); continue }
        let (mut x, k) = q.expr(a.ent, &a.c)?; let data = matches!(txt(&k, "tipo"), "data" | "datahora"); if q.at(a.no, "usertimezone") == "false" && txt(&k, "tipo") == "datahora" { x = x.replacen("loc(", "(", 1) }
        if g { let mut k = k; if !dg.is_empty() { if !data { bail!("dategrouping só vale em data") } x = match dg.as_str() { "day" => format!("CAST(strftime('%d', {x}) AS INTEGER)"), "week" => format!("(CAST(strftime('%j', {x}) AS INTEGER) + CAST(strftime('%w', substr({x}, 1, 4) || '-01-01') AS INTEGER) - 1) / 7 + 1"), "month" => format!("CAST(strftime('%m', {x}) AS INTEGER)"), "quarter" => format!("(CAST(strftime('%m', {x}) AS INTEGER) + 2) / 3"), "year" => format!("CAST(strftime('%Y', {x}) AS INTEGER)"), "fiscal-year" => format!("pfiscal({x}) / 100"), "fiscal-period" => format!("pfiscal({x})"), t => bail!("dategrouping desconhecido: {t}") }; k = json!({"tipo": "inteiro"}) } else if data && txt(&k, "tipo") == "datahora" { x = format!("substr({x}, 1, 10)") } sel.push(x.clone()); grupo.push(x); info.push((a.saida.clone(), k)); continue }
        let dist = if sim(q.at(a.no, "distinct")) { "DISTINCT " } else { "" }; let num = matches!(txt(&k, "tipo"), "inteiro" | "decimal" | "moeda" | "percentual"); let (s, k) = match f.as_str() { "count" => ("COUNT(*)".to_owned(), json!({"tipo": "inteiro"})), "countcolumn" => (format!("COUNT({dist}{x})"), json!({"tipo": "inteiro"})), "sum" | "avg" if !num => bail!("'{f}' só vale em coluna de número"), "sum" => (format!("SUM({dist}{x})"), k), "avg" => (format!("AVG({dist}{x})"), json!({"tipo": "decimal", "casas": k["casas"].as_i64().unwrap_or(2)})), "min" => (format!("MIN({x})"), k), "max" => (format!("MAX({x})"), k), "" => bail!("'{}' precisa de aggregate ou groupby", a.saida), t => bail!("aggregate desconhecido: {t}") }; sel.push(s); info.push((a.saida.clone(), k))
    }
    let de = format!("FROM {} a{}{}", q.ents[0].tab, q.joins, onde(&q)); let us = usados(&de, &q.p); let k: i64 = q.b.c.query_row(&format!("SELECT COUNT(*) FROM (SELECT 1 {de} LIMIT {})", lim + 1), params_from_iter(us.iter()), |r| r.get(0))?; if k as usize > lim { bail!("a consulta passou de {lim} registros para agregar; filtre antes") }
    let mut ob = vec![]; for (f, eu) in os { let al = q.at(f, "alias").to_owned(); let i = if al.is_empty() { let c = nome_local(q.at(f, "attribute")); attrs.iter().position(|a| a.ent == eu && a.c == c).ok_or_else(|| anyhow!("na agregação a ordem usa um alias"))? } else { attrs.iter().position(|a| a.saida == al).ok_or_else(|| anyhow!("alias desconhecido na ordem: {al}"))? }; ob.push((i, sim(q.at(f, "descending")))) }
    let sql = format!("SELECT {} {de}{}", sel.join(", "), if grupo.is_empty() { String::new() } else { format!(" GROUP BY {}", grupo.join(", ")) }); let us = usados(&sql, &q.p); let mut st = q.b.c.prepare(&sql)?; let mut rs = st.query(params_from_iter(us.iter()))?; let mut ls: Vec<Vec<Value>> = vec![]; while let Some(r) = rs.next()? { ls.push((0..sel.len()).map(|i| r.get(i).map(sql_v)).collect::<rusqlite::Result<_>>()?) } drop(rs); drop(st);
    // textos: rótulo das opções, nome do registro ligado e número formatado
    let mut nomes: Vec<Option<HashMap<String, String>>> = vec![]; let mut ops = vec![]; for (i, (_, k)) in info.iter().enumerate() { nomes.push(if txt(k, "tipo") == "pesquisa" { Some(q.b.rotulos(&q.b.def(txt(k, "tabela"))?, &ls.iter().filter_map(|l| l[i].as_str().map(str::to_owned)).collect::<Vec<_>>())?) } else { None }); ops.push(if txt(k, "tipo") == "escolha" { q.b.opcoes(k)? } else { vec![] }) }
    let tx = |i: usize, v: &Value| if v.is_null() { String::new() } else { texto(&info[i].1, v, &ops[i], nomes[i].as_ref()) };
    ls.sort_by(|a, b| { for (i, desc) in &ob { let n = matches!(txt(&info[*i].1, "tipo"), "escolha" | "pesquisa"); let g = |l: &Vec<Value>| if n { V::Str(norm(&tx(*i, &l[*i])).into()) } else { de_js(&l[*i], true) }; let z = ord(&g(a), &g(b)); if z.is_ne() { return if *desc { z.reverse() } else { z } } } std::cmp::Ordering::Equal });
    let n = top.or(count).unwrap_or(5000); let ini = (page.unwrap_or(1) - 1) * n; let mais = ls.len() > ini + n; let o: Vec<Value> = ls.iter().skip(ini).take(n).map(|l| { let mut m = Map::new(); let mut t = Map::new(); for (i, (s, _)) in info.iter().enumerate() { m.insert(s.clone(), l[i].clone()); if !l[i].is_null() { t.insert(s.clone(), json!(tx(i, &l[i]))); } } m.insert("_texto".into(), Value::Object(t)); Value::Object(m) }).collect();
    Ok(json!({"tabela": q.ents[0].d.as_ref().map(|d| d["nome"].clone()), "registros": o, "mais": mais, "pagina": page.unwrap_or(1), "agregada": true, "colunas": info.iter().map(|x| json!(x.0)).collect::<Vec<_>>()}))
}
