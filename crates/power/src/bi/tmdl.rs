//! Modelo como texto (TMDL): gera, confere, compara e aplica. Cobre tabelas, colunas, medidas, hierarquias, relações, funções, papéis e grupos de cálculo.
use super::*;

#[derive(Debug, Clone, Default, PartialEq)]
struct No { tipo: String, nome: String, expr: Option<String>, props: Vec<(String, String, usize)>, filhos: Vec<No>, desc: String, linha: usize, refe: bool }
impl No { fn p(&self, k: &str) -> Option<&str> { self.props.iter().find(|x| x.0.eq_ignore_ascii_case(k)).map(|x| &*x.1) } fn liga(&self, k: &str) -> bool { self.p(k).is_some_and(|v| v.is_empty() || v.eq_ignore_ascii_case("true")) } fn de<'a>(&'a self, t: &'a str) -> impl Iterator<Item = &'a No> + 'a { self.filhos.iter().filter(move |f| f.tipo == t) } }
const OBJ: &[&str] = &["createOrReplace", "table", "measure", "column", "hierarchy", "level", "partition", "calculationGroup", "calculationItem", "relationship", "role", "tablePermission", "columnPermission", "function", "model", "database", "noSelectionExpression", "multipleOrEmptySelectionExpression"];
const TIPOS: &[(&str, &str)] = &[("inteiro", "int64"), ("decimal", "double"), ("moeda", "decimal"), ("percentual", "double"), ("data", "dateTime"), ("datahora", "dateTime"), ("logico", "boolean"), ("texto", "string")];
const RESUMO: &[(&str, &str)] = &[("soma", "sum"), ("media", "average"), ("minimo", "min"), ("maximo", "max"), ("contagem", "count"), ("distintos", "distinctCount"), ("nenhuma", "none")];
fn nm(n: &str) -> String { if !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '_') { n.into() } else { format!("'{}'", n.replace('\'', "''")) } }

// ---------- gerar ----------
struct Sai { o: String }
impl Sai {
    fn l(&mut self, n: usize, s: &str) { if !s.is_empty() { self.o += &"\t".repeat(n); self.o += s } self.o.push('\n') }
    fn desc(&mut self, n: usize, d: &str) { for l in d.lines() { self.l(n, &format!("/// {l}")) } }
    fn expr(&mut self, n: usize, cab: &str, f: &str) { let f = f.trim(); if f.contains('\n') { self.l(n, &format!("{cab} =")); for l in f.lines() { self.l(n + 2, l.trim_end()) } } else { self.l(n, &format!("{cab} = {f}")) } }
    fn p(&mut self, n: usize, k: &str, v: &str) { if !v.is_empty() { self.l(n, &format!("{k}: {v}")) } }
}
fn medida(s: &mut Sai, n: usize, x: &Value) { s.desc(n, txt(x, "descricao")); s.expr(n, &format!("measure {}", nm(txt(x, "nome"))), txt(x, "formula")); s.p(n + 1, "formatString", txt(x, "formato")); s.p(n + 1, "displayFolder", txt(x, "pasta")); s.p(n + 1, "dataCategory", txt(x, "categoria")); if x["oculta"] == true { s.l(n + 1, "isHidden") } for (k, c) in [("formatStringDefinition", "formato_dax"), ("detailRowsDefinition", "detalhe")] { if !txt(x, c).trim().is_empty() { s.expr(n + 1, k, txt(x, c)) } } s.l(0, "") }
fn tabela(s: &mut Sai, n: usize, d: &Value, t: &modelo::Tabela) {
    let ct = &d["config_tabelas"][&t.nome]; s.desc(n, txt(ct, "descricao")); s.l(n, &format!("table {}", nm(&t.nome))); if t.oculta { s.l(n + 1, "isHidden") } if t.datas.is_some() { s.l(n + 1, "dataCategory: Time") } s.l(0, "");
    let gr = lista(d, "grupos_calculo").iter().find(|g| igual(txt(g, "nome"), &t.nome));
    if let Some(g) = gr { s.l(n + 1, "calculationGroup"); s.l(n + 2, &format!("precedence: {}", g["precedencia"].as_i64().unwrap_or(0))); s.l(0, ""); let it = |s: &mut Sai, cab: &str, i: &Value| { s.desc(n + 2, txt(i, "descricao")); s.expr(n + 2, cab, txt(i, "formula")); if !txt(i, "formato").trim().is_empty() { s.expr(n + 3, "formatStringDefinition", txt(i, "formato")) } s.l(0, "") }; for i in lista(g, "itens") { it(s, &format!("calculationItem {}", nm(txt(i, "nome"))), i) } for (k, c) in [("noSelectionExpression", "sem_selecao"), ("multipleOrEmptySelectionExpression", "varias_selecoes")] { if !txt(&g[c], "formula").trim().is_empty() { it(s, k, &g[c]) } } }
    for x in lista(d, "medidas").iter().filter(|x| igual(txt(x, "tabela"), &t.nome)) { medida(s, n + 1, x) }
    for (ci, c) in t.cols.iter().enumerate().filter(|c| c.1.auto_de.is_none() && !(gr.is_some() && c.1.nome == "Ordinal")) {
        let cf = &d["config"][&t.nome][&c.nome]; s.desc(n + 1, txt(cf, "descricao")); let f = lista(d, "colunas").iter().find(|x| igual(txt(x, "tabela"), &t.nome) && igual(txt(x, "nome"), &c.nome)); match f { Some(f) => s.expr(n + 1, &format!("column {}", nm(&c.nome)), txt(f, "formula")), None => s.l(n + 1, &format!("column {}", nm(&c.nome))) }
        s.p(n + 2, "dataType", TIPOS.iter().find(|x| x.0 == c.tipo).map_or("string", |x| x.1)); if t.datas == Some(ci) { s.l(n + 2, "isKey") } if c.oculta { s.l(n + 2, "isHidden") } s.p(n + 2, "formatString", &c.formato); s.p(n + 2, "summarizeBy", RESUMO.iter().find(|x| x.0 == match txt(cf, "agregacao") { "" => if c.numerica() && gr.is_none() { "soma" } else { "nenhuma" }, a => a }).map_or("none", |x| x.1)); if gr.is_none() { s.p(n + 2, "sortByColumn", &c.ordem.map_or(String::new(), |o| nm(&t.cols[o].nome))) } s.p(n + 2, "displayFolder", txt(cf, "pasta")); s.p(n + 2, "dataCategory", txt(cf, "categoria")); if f.is_none() && gr.is_none() { s.p(n + 2, "sourceColumn", &c.nome) } s.l(0, "");
    }
    for h in lista(d, "hierarquias").iter().filter(|h| igual(txt(h, "tabela"), &t.nome)) { s.l(n + 1, &format!("hierarchy {}", nm(txt(h, "nome")))); s.l(0, ""); for v in lista(h, "niveis").iter().filter_map(Value::as_str) { s.l(n + 2, &format!("level {}", nm(v))); s.l(n + 3, &format!("column: {}", nm(v))); s.l(0, "") } }
    if let Some(x) = lista(d, "tabelas").iter().find(|x| igual(txt(x, "nome"), &t.nome)) { s.l(n + 1, &format!("partition {} = calculated", nm(&t.nome))); s.l(n + 2, "mode: import"); s.expr(n + 2, "source", txt(x, "formula")); s.l(0, "") } else if gr.is_none() { s.l(n + 1, &format!("partition {} = m", nm(&t.nome))); s.l(n + 2, "mode: import"); s.l(0, "") }
}
fn relacoes(s: &mut Sai, d: &Value) { for r in lista(d, "relacoes") { let co = |x: &Value| format!("{}.{}", nm(txt(x, "tabela")), nm(txt(x, "coluna"))); s.l(1, &format!("relationship {}", nm(txt(r, "id")))); if r["ativa"] == false { s.l(2, "isActive: false") } if txt(r, "cardinalidade") == "*:*" { s.l(2, "toCardinality: many") } if txt(r, "cardinalidade") == "1:1" { s.l(2, "fromCardinality: one") } if txt(r, "direcao") == "ambas" { s.l(2, "crossFilteringBehavior: bothDirections") } if r["seguranca"] == true { s.l(2, "securityFilteringBehavior: bothDirections") } s.p(2, "fromColumn", &co(&r["de"])); s.p(2, "toColumn", &co(&r["para"])); s.l(0, "") } }
fn papel(s: &mut Sai, p: &Value) { s.l(1, &format!("role {}", nm(txt(p, "nome")))); s.l(2, "modelPermission: read"); s.l(0, ""); let ob = p["objetos"].as_object().cloned().unwrap_or_default(); let mut ts: Vec<String> = p["tabelas"].as_object().into_iter().flatten().map(|x| x.0.clone()).collect(); for k in ob.keys() { let t = k.split('[').next().unwrap_or(k).to_owned(); if !ts.iter().any(|x| igual(x, &t)) { ts.push(t) } } for t in ts { match txt(&p["tabelas"], &t) { "" => s.l(2, &format!("tablePermission {}", nm(&t))), f => s.expr(2, &format!("tablePermission {}", nm(&t)), f) } if ob.contains_key(&t) { s.l(3, "metadataPermission: none") } for k in ob.keys() { if let Some((a, b)) = k.split_once('[') { if igual(a, &t) { s.l(3, &format!("columnPermission {} = none", nm(b.trim_end_matches(']')))) } } } s.l(0, "") } }
/// Texto do modelo inteiro ou só dos objetos pedidos ("tabela:X", "medida:X", "funcao:X", "papel:X", "relacoes").
pub fn gerar(c: &Ctx, a: &Value) -> Result<Value> {
    let (d, m) = com_modelo(c, a)?; let q: Vec<&str> = lista(a, "objetos").iter().filter_map(Value::as_str).collect(); let quer = |k: &str, n: &str| q.is_empty() || q.iter().any(|x| x.split_once(':').is_some_and(|(a, b)| a == k && (b == "*" || igual(b, n))) || *x == k);
    let mut s = Sai { o: String::new() }; s.l(0, "createOrReplace"); s.l(0, "");
    for t in m.tabs.iter().filter(|t| quer("tabela", &t.nome)) { tabela(&mut s, 1, &d, t) }
    if !q.is_empty() { for x in lista(&d, "medidas").iter().filter(|x| quer("medida", txt(x, "nome"))) { s.l(1, &format!("ref table {}", nm(txt(x, "tabela")))); medida(&mut s, 2, x) } }
    let mut x = d.clone(); for (k, q) in [("funcoes", "funcao"), ("papeis", "papel")] { arr(&mut x, k).retain(|y| quer(q, txt(y, "nome"))) } if !quer("relacoes", "") { x["relacoes"] = json!([]) } partes(&mut s, &x);
    Ok(json!({"texto": s.o.trim_end().to_owned() + "\n"}))
}

// ---------- ler ----------
fn erro(l: usize, m: impl std::fmt::Display) -> anyhow::Error { anyhow!("linha {l}: {m}") }
/// Nome simples ou entre aspas no começo do texto, e o que sobra.
fn le_nome(s: &str) -> Option<(String, &str)> { let s = s.trim_start(); if let Some(r) = s.strip_prefix('\'') { let mut o = String::new(); let mut it = r.char_indices().peekable(); while let Some((i, c)) = it.next() { if c == '\'' { if it.peek().is_some_and(|x| x.1 == '\'') { o.push('\''); it.next(); } else { return Some((o, &r[i + 1..])) } } else { o.push(c) } } None } else { let f = s.find(|c: char| c.is_whitespace() || c == '=').unwrap_or(s.len()); Some((s[..f].to_owned(), &s[f..])) } }
fn ler(t: &str) -> Result<Vec<No>> {
    struct L<'a> { n: usize, ind: usize, s: &'a str }
    let ls: Vec<L> = t.lines().enumerate().map(|(i, l)| { let ws: String = l.chars().take_while(|c| *c == ' ' || *c == '\t').collect(); L { n: i + 1, ind: ws.chars().map(|c| if c == '\t' { 4 } else { 1 }).sum::<usize>() / 4, s: l.trim() } }).collect();
    fn bloco(ls: &[L], i: &mut usize, nivel: usize, dono: Option<&mut No>) -> Result<Vec<No>> {
        let mut o: Vec<No> = vec![]; let mut desc: Vec<&str> = vec![]; let mut dono = dono;
        while *i < ls.len() {
            let l = &ls[*i]; if l.s.is_empty() || l.s.starts_with("//") && !l.s.starts_with("///") { *i += 1; continue } if l.ind < nivel { break } if l.ind > nivel { return Err(erro(l.n, "recuo maior que o esperado")) }
            if let Some(d) = l.s.strip_prefix("///") { desc.push(d.trim()); *i += 1; continue }
            let (refe, s) = match l.s.strip_prefix("ref ") { Some(r) => (true, r), None => (false, l.s) }; let f = s.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(s.len()); let (pal, resto) = s.split_at(f); let ob = OBJ.iter().find(|x| x.eq_ignore_ascii_case(pal)); *i += 1;
            // texto depois de "=": na mesma linha ou nas de baixo, com recuo maior que o das propriedades
            let texto = |r: &str, i: &mut usize| -> String { let r = r.trim(); if !r.is_empty() && r != "```" { return r.to_owned() } let cerca = r == "```"; let mut v: Vec<(usize, &str, usize)> = vec![]; while *i < ls.len() { let k = &ls[*i]; if cerca { *i += 1; if k.s == "```" { break } v.push((k.ind, k.s, k.n)); continue } if !k.s.is_empty() && k.ind < nivel + 2 { break } v.push((k.ind, k.s, k.n)); *i += 1 } while v.last().is_some_and(|x| x.1.is_empty()) { v.pop(); } let b = v.iter().filter(|x| !x.1.is_empty()).map(|x| x.0).min().unwrap_or(0); v.iter().map(|x| if x.1.is_empty() { String::new() } else { "    ".repeat(x.0 - b) + x.1 }).collect::<Vec<_>>().join("\n") };
            match ob {
                Some(k) if !(resto.trim_start().starts_with(':')) => {
                    let mut n = No { tipo: (*k).to_owned(), desc: std::mem::take(&mut desc).join("\n"), linha: l.n, refe, ..Default::default() }; let mut r = resto;
                    if !["createOrReplace", "calculationGroup", "noSelectionExpression", "multipleOrEmptySelectionExpression"].contains(k) { let (nome, sobra) = le_nome(resto).ok_or_else(|| erro(l.n, "aspas sem fechar no nome"))?; if nome.is_empty() { return Err(erro(l.n, format!("faltou o nome depois de {k}"))) } n.nome = nome; r = sobra }
                    let r = r.trim(); if let Some(x) = r.strip_prefix('=') { let e = texto(x, i); if e.trim().is_empty() { return Err(erro(l.n, format!("faltou a expressão de {}", n.nome))) } n.expr = Some(e) } else if !r.is_empty() { return Err(erro(l.n, format!("não entendi '{r}'"))) }
                    let fs = bloco(ls, i, nivel + 1, Some(&mut n))?; n.filhos = fs; o.push(n);
                }
                _ => {
                    let Some(d) = dono.as_deref_mut() else { return Err(erro(l.n, format!("não reconheço '{pal}'; esperava um objeto como table, measure ou relationship"))) }; if pal.is_empty() { return Err(erro(l.n, format!("não entendi '{}'", l.s))) }
                    let r = resto.trim(); let v = if let Some(x) = r.strip_prefix(':') { x.trim().to_owned() } else if let Some(x) = r.strip_prefix('=') { texto(x, i) } else if r.is_empty() { String::new() } else if pal == "annotation" || pal == "extendedProperty" { r.to_owned() } else { return Err(erro(l.n, format!("não entendi '{}'", l.s))) }; if d.props.iter().any(|x| x.0.eq_ignore_ascii_case(pal)) && pal != "annotation" { return Err(erro(l.n, format!("propriedade repetida: {pal}"))) } d.props.push((pal.to_owned(), v, l.n)); desc.clear();
                }
            }
        }
        Ok(o)
    }
    let mut i = 0; let mut o = vec![]; for n in bloco(&ls, &mut i, 0, None)? { if n.tipo == "createOrReplace" { o.extend(n.filhos) } else { o.push(n) } } Ok(o)
}
/// Só estas propriedades têm efeito; as outras do formato são aceitas e avisadas.
const PROPS: &[&str] = &["formatString", "displayFolder", "dataCategory", "isHidden", "formatStringDefinition", "detailRowsDefinition", "dataType", "isKey", "summarizeBy", "sortByColumn", "sourceColumn", "precedence", "column", "mode", "source", "isActive", "toCardinality", "fromCardinality", "crossFilteringBehavior", "securityFilteringBehavior", "fromColumn", "toColumn", "modelPermission", "metadataPermission"];
fn avisa(n: &[No], o: &mut Vec<Value>) { for x in n { for (k, _, l) in &x.props { if !PROPS.iter().any(|p| p.eq_ignore_ascii_case(k)) && !["lineageTag", "annotation", "ordinal"].contains(&&**k) { o.push(json!({"linha": l, "tipo": "aviso", "texto": format!("'{k}' não tem efeito aqui")})) } } avisa(&x.filhos, o) } }

fn poe(x: &mut Value, k: &str, v: Option<&str>) { match v { Some(v) if !v.is_empty() => x[k] = json!(v), _ => if let Some(o) = x.as_object_mut() { o.remove(k); } } }
fn aplica_medida(d: &mut Value, t: &str, n: &No) -> Result<()> {
    let f = n.expr.as_deref().ok_or_else(|| erro(n.linha, format!("a medida {} não tem fórmula", n.nome)))?; crate::lang::parse(f, crate::lang::Lang::Dax).map_err(|e| erro(n.linha, format!("medida {}: {e}", n.nome)))?;
    let l = arr(d, "medidas"); let i = l.iter().position(|x| igual(txt(x, "nome"), &n.nome)); if let Some(i) = i { if !igual(txt(&l[i], "tabela"), t) { return Err(erro(n.linha, format!("já existe a medida {} em {}", n.nome, txt(&l[i], "tabela")))) } }
    let mut x = i.map_or(json!({}), |i| l[i].clone()); x["tabela"] = json!(t); x["nome"] = json!(n.nome); x["formula"] = json!(f); poe(&mut x, "descricao", Some(&n.desc)); poe(&mut x, "formato", n.p("formatString")); poe(&mut x, "pasta", n.p("displayFolder")); poe(&mut x, "categoria", n.p("dataCategory")); poe(&mut x, "formato_dax", n.p("formatStringDefinition")); poe(&mut x, "detalhe", n.p("detailRowsDefinition")); x["oculta"] = json!(n.liga("isHidden")); match i { Some(i) => l[i] = x, None => l.push(x) } Ok(())
}
fn aplica_coluna(d: &mut Value, m: &Modelo, t: &str, n: &No) -> Result<()> {
    let ti = m.tab(t); let ja = ti.and_then(|i| m.tabs[i].col(&n.nome)); let l = arr(d, "colunas"); let i = l.iter().position(|x| igual(txt(x, "tabela"), t) && igual(txt(x, "nome"), &n.nome));
    match (&n.expr, i, ja) { (Some(f), Some(i), _) => { if txt(&l[i], "formula") != f { l[i] = json!({"tabela": t, "nome": n.nome, "formula": f}) } } (Some(f), None, None) => l.push(json!({"tabela": t, "nome": n.nome, "formula": f})), (Some(_), None, Some(_)) => return Err(erro(n.linha, format!("{} já é uma coluna de dados", n.nome))), (None, Some(i), _) => { l.remove(i); return Err(erro(n.linha, format!("a coluna calculada {} ficou sem fórmula", n.nome))) } (None, None, None) if ti.is_some() => return Err(erro(n.linha, format!("a coluna {t}[{}] não existe; colunas de dados vêm da consulta", n.nome))), _ => {} }
    if let (Some(q), Some(k)) = (n.p("dataType"), ti.and_then(|i| ja.map(|k| &m.tabs[i].cols[k]))) { let tem = TIPOS.iter().find(|x| x.0 == k.tipo).map_or("string", |x| x.1); if !q.eq_ignore_ascii_case(tem) && n.expr.is_none() { return Err(erro(n.linha, format!("o tipo de {} vem da consulta ({tem}); mude no editor de consultas", n.nome))) } }
    let c = &mut d["config"][t][&n.nome]; if !c.is_object() { *c = json!({}) } poe(c, "descricao", Some(&n.desc)); poe(c, "formato", n.p("formatString")); poe(c, "pasta", n.p("displayFolder")); poe(c, "categoria", n.p("dataCategory")); c["oculta"] = json!(n.liga("isHidden")); poe(c, "ordenar_por", n.p("sortByColumn").and_then(le_nome).as_ref().map(|x| &*x.0)); if let Some(s) = n.p("summarizeBy") { c["agregacao"] = json!(RESUMO.iter().find(|x| x.1.eq_ignore_ascii_case(s)).ok_or_else(|| erro(n.linha, format!("summarizeBy desconhecido: {s}")))?.0) } Ok(())
}
fn aplica_tabela(d: &mut Value, m: &Modelo, n: &No) -> Result<()> {
    let ex = m.tab(&n.nome).map(|i| m.tabs[i].nome.clone()); let t = ex.clone().unwrap_or_else(|| n.nome.clone()); if n.refe && ex.is_none() { return Err(erro(n.linha, format!("tabela não encontrada: {}", n.nome))) }
    let grupo = n.de("calculationGroup").next();
    if let Some(g) = grupo { let it = |x: &No| json!({"nome": x.nome, "formula": x.expr.clone().unwrap_or_default(), "formato": x.p("formatStringDefinition").unwrap_or(""), "descricao": x.desc}); let co = n.de("column").find(|c| !igual(&c.nome, "Ordinal")).map_or("Item de cálculo", |c| &*c.nome); let x = json!({"nome": t, "coluna": co, "precedencia": g.p("precedence").and_then(|p| p.parse::<i64>().ok()).unwrap_or(0), "descricao": n.desc, "itens": g.de("calculationItem").map(it).collect::<Vec<_>>(), "sem_selecao": g.de("noSelectionExpression").next().map(it), "varias_selecoes": g.de("multipleOrEmptySelectionExpression").next().map(it)}); for i in g.de("calculationItem") { if i.expr.is_none() { return Err(erro(i.linha, format!("o item {} não tem fórmula", i.nome))) } } let l = arr(d, "grupos_calculo"); match l.iter().position(|y| igual(txt(y, "nome"), &t)) { Some(i) => l[i] = x, None => { if ex.is_some() { return Err(erro(n.linha, format!("{t} já é uma tabela de dados"))) } l.push(x) } } }
    if let Some(p) = n.de("partition").find(|p| p.expr.as_deref() == Some("calculated")) { let f = p.p("source").filter(|f| !f.trim().is_empty()).ok_or_else(|| erro(p.linha, "a tabela calculada precisa de source"))?; let l = arr(d, "tabelas"); match l.iter().position(|y| igual(txt(y, "nome"), &t)) { Some(i) => l[i]["formula"] = json!(f), None => { if ex.is_some() { return Err(erro(p.linha, format!("{t} vem de uma consulta, não de uma fórmula"))) } l.push(json!({"nome": t, "formula": f})) } } } else if ex.is_none() && grupo.is_none() { return Err(erro(n.linha, format!("a tabela {} não existe; crie pela consulta ou com uma partição calculated", n.nome))) }
    if !n.refe {
        let tem = |k: &str, x: &str| n.de(k).any(|y| igual(&y.nome, x)); arr(d, "medidas").retain(|x| !igual(txt(x, "tabela"), &t) || tem("measure", txt(x, "nome"))); arr(d, "colunas").retain(|x| !igual(txt(x, "tabela"), &t) || tem("column", txt(x, "nome"))); arr(d, "hierarquias").retain(|x| !igual(txt(x, "tabela"), &t) || tem("hierarchy", txt(x, "nome")));
        let c = &mut d["config_tabelas"][&t]; if !c.is_object() { *c = json!({}) } poe(c, "descricao", Some(&n.desc)); c["oculta"] = json!(n.liga("isHidden")); poe(c, "tabela_de_datas", n.p("dataCategory").filter(|x| x.eq_ignore_ascii_case("time")).and_then(|_| n.de("column").find(|c| c.liga("isKey"))).map(|c| &*c.nome));
    }
    for c in n.de("measure") { aplica_medida(d, &t, c)? } if grupo.is_none() { for c in n.de("column") { aplica_coluna(d, m, &t, c)? } }
    for h in n.de("hierarchy") { let nv: Vec<String> = h.de("level").map(|l| l.p("column").and_then(le_nome).map_or_else(|| l.nome.clone(), |x| x.0)).collect(); if nv.is_empty() { return Err(erro(h.linha, format!("a hierarquia {} não tem níveis", h.nome))) } let x = json!({"nome": h.nome, "tabela": t, "niveis": nv}); let l = arr(d, "hierarquias"); match l.iter().position(|y| igual(txt(y, "tabela"), &t) && igual(txt(y, "nome"), &h.nome)) { Some(i) => l[i] = x, None => l.push(x) } }
    Ok(())
}
fn ponto(s: &str, l: usize) -> Result<Value> { let (t, r) = if s.trim_start().starts_with('\'') { le_nome(s).ok_or_else(|| erro(l, "aspas sem fechar"))? } else { s.trim().split_once('.').map(|(a, _)| (a.to_owned(), &s.trim()[a.len()..])).ok_or_else(|| erro(l, format!("esperava Tabela.Coluna e veio '{s}'")))? }; let c = r.trim_start().strip_prefix('.').and_then(le_nome).ok_or_else(|| erro(l, format!("esperava Tabela.Coluna e veio '{s}'")))?; Ok(json!({"tabela": t, "coluna": c.0})) }
fn aplicar_em(d: &mut Value, c: &Ctx, ns: &[No]) -> Result<()> {
    let m = modelo::carregar(d, &c.dir)?; let rot = |x: &No| match &*x.tipo { "table" => 0, "function" => 1, "relationship" => 2, _ => 3 }; let mut o: Vec<&No> = ns.iter().collect(); o.sort_by_key(|x| rot(x));
    for n in o { match &*n.tipo {
        "table" => aplica_tabela(d, &m, n)?,
        "function" => { let f = n.expr.as_deref().ok_or_else(|| erro(n.linha, "a função não tem corpo"))?; crate::lang::funcao_dax(f).map_err(|e| erro(n.linha, format!("função {}: {e}", n.nome)))?; let l = arr(d, "funcoes"); let i = l.iter().position(|x| igual(txt(x, "nome"), &n.nome)); let mut x = json!({"nome": n.nome, "formula": f}); if !n.desc.is_empty() { x["descricao"] = json!(n.desc) } match i { Some(i) => l[i] = x, None => l.push(x) } }
        "relationship" => { let g = |k: &str| ponto(n.p(k).ok_or_else(|| erro(n.linha, format!("faltou {k}")))?, n.linha); let amb = |k: &str| n.p(k).is_some_and(|x| x.eq_ignore_ascii_case("bothDirections")); let x = json!({"id": n.nome, "de": g("fromColumn")?, "para": g("toColumn")?, "cardinalidade": if n.p("toCardinality").is_some_and(|x| x.eq_ignore_ascii_case("many")) { "*:*" } else if n.p("fromCardinality").is_some_and(|x| x.eq_ignore_ascii_case("one")) { "1:1" } else { "*:1" }, "direcao": if amb("crossFilteringBehavior") { "ambas" } else { "unica" }, "seguranca": amb("securityFilteringBehavior"), "ativa": !n.p("isActive").is_some_and(|x| x.eq_ignore_ascii_case("false"))}); let l = arr(d, "relacoes"); match l.iter().position(|y| txt(y, "id") == n.nome) { Some(i) => l[i] = x, None => l.push(x) } }
        "role" => { let (mut ts, mut ob) = (serde_json::Map::new(), serde_json::Map::new()); for t in n.de("tablePermission") { if let Some(f) = &t.expr { ts.insert(t.nome.clone(), json!(f)); } if t.p("metadataPermission").is_some_and(|x| x.eq_ignore_ascii_case("none")) { ob.insert(t.nome.clone(), json!("nenhum")); } for k in t.de("columnPermission") { if k.expr.as_deref().is_some_and(|x| x.eq_ignore_ascii_case("none")) { ob.insert(format!("{}[{}]", t.nome, k.nome), json!("nenhum")); } } } let l = arr(d, "papeis"); let x = json!({"nome": n.nome, "tabelas": ts, "objetos": ob}); match l.iter().position(|y| igual(txt(y, "nome"), &n.nome)) { Some(i) => l[i] = x, None => l.push(x) } }
        "model" | "database" => {} t => return Err(erro(n.linha, format!("'{t}' precisa ficar dentro de uma tabela"))),
    } }
    let antes: Vec<&Value> = m.erros.iter().collect(); let n = modelo::carregar(d, &c.dir)?; let novos: Vec<String> = n.erros.iter().filter(|e| !antes.contains(e)).map(|e| format!("{}: {}", txt(e, "onde"), txt(e, "erro"))).collect(); if !novos.is_empty() { bail!("{}", novos.join("\n")) }
    let ev = dax::Ev::new(&n); for x in ns.iter().filter(|x| x.tipo == "table").flat_map(|t| t.de("measure")) { let i = n.med(&x.nome).ok_or_else(|| erro(x.linha, "medida não gravada"))?; ev.medida(i, &Default::default()).map_err(|e| erro(x.linha, format!("{e:#}")))?; }
    for p in lista(d, "papeis") { modelo::carregar_como(d, &c.dir, &json!({"papeis": [p["nome"]]}))?; } Ok(())
}
fn problema(e: &anyhow::Error) -> Value { let t = format!("{e:#}"); let l = t.strip_prefix("linha ").and_then(|x| x.split(':').next()).and_then(|x| x.parse::<u64>().ok()); json!({"linha": l, "tipo": "erro", "texto": t}) }
/// Confere sem gravar: problemas com a linha e o modelo antes e depois.
pub fn conferir(c: &Ctx, a: &Value) -> Result<Value> {
    let mut pr = vec![]; let t = s(a, "texto")?; let antes = gerar(c, &json!({"relatorio": a["relatorio"]}))?["texto"].clone(); let mut depois = Value::Null;
    match ler(t) { Err(e) => pr.push(problema(&e)), Ok(ns) => { avisa(&ns, &mut pr); let mut d = doc(c, a)?; match aplicar_em(&mut d, c, &ns) { Err(e) => pr.push(problema(&e)), Ok(()) => { let m = modelo::carregar(&d, &c.dir)?; depois = json!(texto_de(&d, &m)) } } } }
    let ok = !pr.iter().any(|p| p["tipo"] == "erro"); Ok(json!({"ok": ok, "problemas": pr, "antes": antes, "depois": depois, "diferenca": depois.as_str().map(|x| diferenca(antes.as_str().unwrap_or(""), x))}))
}
fn texto_de(d: &Value, m: &Modelo) -> String { let mut s = Sai { o: String::new() }; s.l(0, "createOrReplace"); s.l(0, ""); for t in &m.tabs { tabela(&mut s, 1, d, t) } partes(&mut s, d); s.o.trim_end().to_owned() + "\n" }
fn partes(s: &mut Sai, d: &Value) { for f in lista(d, "funcoes") { s.desc(1, txt(f, "descricao")); s.expr(1, &format!("function {}", nm(txt(f, "nome"))), txt(f, "formula")); s.l(0, "") } relacoes(s, d); for p in lista(d, "papeis") { papel(s, p) } }
/// Linhas iguais, tiradas (-) e postas (+), pela maior sequência comum.
fn diferenca(a: &str, b: &str) -> Vec<Value> {
    let (x, y): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect()); let ini = x.iter().zip(&y).take_while(|(a, b)| a == b).count(); let fim = x[ini..].iter().rev().zip(y[ini..].iter().rev()).take_while(|(a, b)| a == b).count(); let (p, q) = (&x[ini..x.len() - fim], &y[ini..y.len() - fim]);
    let mut o: Vec<Value> = x[..ini].iter().map(|l| json!(["=", l])).collect();
    if p.len() * q.len() > 4_000_000 { o.extend(p.iter().map(|l| json!(["-", l]))); o.extend(q.iter().map(|l| json!(["+", l]))) } else {
        let w = q.len() + 1; let mut t = vec![0u32; (p.len() + 1) * w]; for i in (0..p.len()).rev() { for j in (0..q.len()).rev() { t[i * w + j] = if p[i] == q[j] { t[(i + 1) * w + j + 1] + 1 } else { t[(i + 1) * w + j].max(t[i * w + j + 1]) } } }
        let (mut i, mut j) = (0, 0); while i < p.len() || j < q.len() { if i < p.len() && j < q.len() && p[i] == q[j] { o.push(json!(["=", p[i]])); i += 1; j += 1 } else if i < p.len() && (j == q.len() || t[(i + 1) * w + j] >= t[i * w + j + 1]) { o.push(json!(["-", p[i]])); i += 1 } else { o.push(json!(["+", q[j]])); j += 1 } }
    }
    o.extend(x[x.len() - fim..].iter().map(|l| json!(["=", l]))); o
}
pub fn aplicar(c: &Ctx, a: &Value) -> Result<Value> { let ns = ler(s(a, "texto")?)?; if ns.is_empty() { bail!("o código não declara nenhum objeto") } Loja::new(c).editar(rel(a)?, |d| aplicar_em(d, c, &ns))?; Ok(json!({"objetos": ns.iter().map(|n| format!("{} {}", n.tipo, n.nome)).collect::<Vec<_>>()})) }
