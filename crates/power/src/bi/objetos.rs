//! Objetos do modelo além de tabelas e medidas: funções, grupos de cálculo, papéis, hierarquias, parâmetros e as ferramentas de consulta DAX.
use super::*;
use crate::lang::{consulta_dax, funcao_dax, parse, Lang};

/// Passa por toda fórmula guardada no relatório. `f` recebe a fórmula e a tabela dona, quando nomes sem tabela valem para ela.
pub(super) fn formulas(d: &mut Value, f: &dyn Fn(&str, Option<&str>) -> String) {
    let t = |v: &mut Value, dono: Option<&str>| { if let Some(x) = v.as_str() { if !x.is_empty() { *v = json!(f(x, dono)) } } };
    for k in ["tabelas", "funcoes"] { for x in arr(d, k) { t(&mut x["formula"], None) } }
    for x in arr(d, "colunas") { let dono = txt(x, "tabela").to_owned(); t(&mut x["formula"], Some(&dono)) }
    for x in arr(d, "medidas") { for k in ["formula", "formato_dax", "detalhe"] { if x[k].is_string() { t(&mut x[k], None) } } }
    for g in arr(d, "grupos_calculo") { for i in arr(g, "itens") { for k in ["formula", "formato"] { if i[k].is_string() { t(&mut i[k], None) } } } for s in ["sem_selecao", "varias_selecoes"] { if g[s].is_object() { for k in ["formula", "formato"] { if g[s][k].is_string() { t(&mut g[s][k], None) } } } } }
    for p in arr(d, "papeis") { for (n, v) in p["tabelas"].as_object_mut().into_iter().flatten() { let n = n.clone(); t(v, Some(&n)) } }
}
/// Troca a chave de um objeto sem mudar a ordem dos outros.
pub(super) fn troca_chave(m: &mut Value, de: &str, para: &str) { if let Some(o) = m.as_object_mut() { *o = std::mem::take(o).into_iter().map(|(k, v)| (if igual(&k, de) { para.to_owned() } else { k }, v)).collect() } }
/// Grava, altera ou exclui um item numa lista do documento pela chave `nome`.
fn grava(d: &mut Value, lista_: &str, a: &Value, rotulo: &str, novo: impl FnOnce(&mut Value) -> Result<()>) -> Result<Option<usize>> {
    let n = nome_campo(s(a, "nome")?)?.to_owned(); let ant = if txt(a, "nome_antigo").is_empty() { n.clone() } else { txt(a, "nome_antigo").to_owned() }; let dono = |x: &Value| lista_ != "hierarquias" || igual(txt(x, "tabela"), txt(a, "tabela"));
    let v = arr(d, lista_); let i = v.iter().position(|x| igual(txt(x, "nome"), &ant) && dono(x));
    if a["excluir"] == true { v.remove(i.ok_or_else(|| anyhow!("{rotulo} não encontrado: {ant}"))?); return Ok(None) }
    if !igual(&n, &ant) && v.iter().any(|x| igual(txt(x, "nome"), &n) && dono(x)) || i.is_none() && !txt(a, "nome_antigo").is_empty() { bail!("{}", if i.is_none() { format!("{rotulo} não encontrado: {ant}") } else { format!("já existe '{n}'") }) }
    let mut x = i.map_or(json!({}), |i| v[i].clone()); x["nome"] = json!(n); novo(&mut x)?; Ok(Some(match i { Some(i) => { v[i] = x; i } None => { v.push(x); v.len() - 1 } }))
}
fn erros_de(m: &Modelo, inicio: &str) -> Result<()> { let e: Vec<&str> = m.erros.iter().filter(|e| txt(e, "onde").to_lowercase().starts_with(&inicio.to_lowercase())).map(|e| txt(e, "erro")).collect(); if !e.is_empty() { bail!("{}", e.join("; ")) } Ok(()) }

pub fn funcao_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let n = s(a, "nome")?.trim().to_owned(); if a["excluir"] != true { if !n.chars().next().is_some_and(char::is_alphabetic) || !n.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.') || n.ends_with('.') { bail!("nome de função inválido: use letras, números, ponto e _") } if dax::FUNCOES.iter().any(|x| x.1.split(' ').any(|f| igual(f, &n))) { bail!("{n} já é uma função da linguagem") } }
    let ant = if txt(a, "nome_antigo").is_empty() { n.clone() } else { txt(a, "nome_antigo").to_owned() };
    Loja::new(c).editar(rel(a)?, |d| {
        let i = grava(d, "funcoes", a, "função", |x| { let f = if a["formula"].is_null() { txt(x, "formula") } else { txt(a, "formula") }.trim().to_owned(); funcao_dax(&f)?; x["formula"] = json!(f); if !a["descricao"].is_null() { x["descricao"] = a["descricao"].clone() } Ok(()) })?;
        if i.is_none() { return Ok(json!({"ok": true})) }
        if !igual(&n, &ant) { formulas(d, &|f, _| troca_funcao(f, &ant, &n)) }
        let m = modelo::carregar(d, &c.dir)?; erros_de(&m, &format!("função {n}"))?; Ok(json!({"nome": n}))
    })
}
/// Troca o nome de uma função chamada numa fórmula, sem mexer em textos, colunas nem tabelas.
fn troca_funcao(f: &str, de: &str, para: &str) -> String {
    let mut o = String::new(); let ts = pedacos(f); for (i, t) in ts.iter().enumerate() { let prox = ts[i + 1..].iter().find(|x| !x.trim().is_empty()); if igual(t, de) && prox.is_some_and(|x| x == "(") { o += para } else { o += t } } o
}
pub fn grupo_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    Loja::new(c).editar(rel(a)?, |d| {
        let n = nome_campo(s(a, "nome")?)?.to_owned(); let ant = if txt(a, "nome_antigo").is_empty() { n.clone() } else { txt(a, "nome_antigo").to_owned() };
        let era = lista(d, "grupos_calculo").iter().any(|x| igual(txt(x, "nome"), &ant)); if a["excluir"] != true && (!era || !igual(&n, &ant)) && (nome_livre(d, &n) != n || lista(d, "grupos_calculo").iter().any(|x| igual(txt(x, "nome"), &n))) { bail!("já existe a tabela '{n}'") }
        let i = grava(d, "grupos_calculo", a, "grupo de cálculo", |x| {
            for k in ["coluna", "precedencia", "descricao", "itens", "sem_selecao", "varias_selecoes"] { if !a[k].is_null() { x[k] = a[k].clone() } } if txt(x, "coluna").is_empty() { x["coluna"] = json!("Item de cálculo") } nome_campo(txt(x, "coluna"))?;
            let its = lista(x, "itens"); for (i, k) in its.iter().enumerate() { let n = nome_campo(txt(k, "nome")).map_err(|_| anyhow!("item {}: nome inválido", i + 1))?; if its[..i].iter().any(|y| igual(txt(y, "nome"), n)) { bail!("item repetido: {n}") } for (k, v) in [("fórmula", txt(k, "formula")), ("formato", txt(k, "formato"))] { if k == "fórmula" || !v.trim().is_empty() { parse(v, Lang::Dax).map_err(|e| anyhow!("item {n}, {k}: {e}"))?; } } } Ok(())
        })?;
        let Some(i) = i else { return Ok(json!({"ok": true})) }; if era && !igual(&n, &ant) { renomeia_tabela(d, &ant, &n) }
        // Medidas implícitas não passam pelo grupo: o original desliga a soma automática ao criar o primeiro.
        if !era { d["medidas_implicitas"] = json!(false) }
        let m = modelo::carregar(d, &c.dir)?; let ev = dax::Ev::new(&m); let mut av = vec![];
        if let Some(k) = (0..m.meds.len()).find(|&k| m.meds[k].ast.is_ok()) { if let Some(g) = m.grupos.iter().find(|g| igual(&m.tabs[g.col.0].nome, &n)) { for (j, it) in g.itens.iter().enumerate() { if let Err(e) = ev.medida(k, &std::rc::Rc::new(ev.com(&Default::default(), &[g.col], &[j as u32 + 1]))) { av.push(json!({"item": it.nome, "erro": format!("{e:#}")})) } } } }
        Ok(json!({"nome": n, "indice": i, "avisos": av}))
    })
}
pub fn papel_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    Loja::new(c).editar(rel(a)?, |d| {
        let i = grava(d, "papeis", a, "papel", |x| { for k in ["tabelas", "objetos"] { if !a[k].is_null() { x[k] = a[k].clone() } if x[k].is_null() { x[k] = json!({}) } } Ok(()) })?; if i.is_none() { return Ok(json!({"ok": true})) }
        let n = txt(a, "nome").trim(); let p = lista(d, "papeis").iter().find(|x| igual(txt(x, "nome"), n)).cloned().unwrap_or_default(); let m0 = modelo::carregar(d, &c.dir)?;
        for k in p["objetos"].as_object().into_iter().flatten().map(|x| x.0) { match k.split_once('[') { Some((t, c)) => { m0.campo(t, c.trim_end_matches(']'))?; } None => if m0.tab(k).is_none() { bail!("tabela não encontrada: {k}") } } }
        let m = modelo::carregar_como(d, &c.dir, &json!({"papeis": [n]}))?; Ok(json!({"nome": n, "linhas": m.tabs.iter().filter(|t| !t.nome.starts_with('\0')).map(|t| json!({"tabela": t.nome, "visiveis": t.n, "total": m0.tab(&t.nome).map(|i| m0.tabs[i].n)})).collect::<Vec<_>>()}))
    })
}
pub fn hierarquia_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    Loja::new(c).editar(rel(a)?, |d| {
        let m = modelo::carregar(d, &c.dir)?; let t = m.tab(s(a, "tabela")?).ok_or_else(|| anyhow!("tabela não encontrada: {}", txt(a, "tabela")))?; let mut nv = vec![];
        if a["excluir"] != true { for x in lista(a, "niveis") { let (_, k) = m.campo(&m.tabs[t].nome, x.as_str().unwrap_or(""))?; let n = m.tabs[t].cols[k].nome.clone(); if nv.contains(&n) { bail!("nível repetido: {n}") } nv.push(n) } if nv.is_empty() && !a["niveis"].is_null() { bail!("a hierarquia precisa de pelo menos um nível") } }
        let n = grava(d, "hierarquias", a, "hierarquia", |x| { x["tabela"] = json!(m.tabs[t].nome); if !nv.is_empty() { x["niveis"] = json!(nv) } if lista(x, "niveis").is_empty() { bail!("informe os níveis") } Ok(()) })?; Ok(json!({"ok": true, "indice": n}))
    })
}
fn dax_txt(x: &str) -> String { format!("\"{}\"", x.replace('"', "\"\"")) }
fn dax_tab(x: &str) -> String { format!("'{}'", x.replace('\'', "''")) }
fn dax_num(x: f64) -> String { if x.fract() == 0.0 && x.abs() < 1e15 { format!("{x:.0}") } else { x.to_string() } }
fn dax_val(v: &Value) -> String { match v { Value::Number(n) => dax_num(n.as_f64().unwrap_or(0.0)), Value::Bool(b) => if *b { "TRUE()".into() } else { "FALSE()".into() }, Value::Null => "BLANK()".into(), v => dax_txt(v.as_str().unwrap_or("")) } }
pub fn parametro_criar(c: &Ctx, a: &Value) -> Result<Value> {
    let n = nome_campo(s(a, "nome")?)?.to_owned(); let num = |k: &str, d: f64| a[k].as_f64().unwrap_or(d); let t = dax_tab(&n);
    let r = Loja::new(c).editar(rel(a)?, |d| {
        if nome_livre(d, &n) != n { bail!("já existe '{n}'") } let m = modelo::carregar(d, &c.dir)?; let mut med = Value::Null;
        if txt(a, "tipo") == "numero" {
            let (mi, ma, inc) = (num("minimo", 0.0), num("maximo", 20.0), num("incremento", 1.0)); if ma < mi { bail!("o máximo é menor que o mínimo") } if inc <= 0.0 { bail!("o incremento precisa ser maior que zero") } if (ma - mi) / inc > 100_000.0 { bail!("são valores demais; aumente o incremento") }
            let vm = format!("Valor de {n}"); if m.med(&vm).is_some() { bail!("já existe a medida '{vm}'") } arr(d, "tabelas").push(json!({"nome": n, "formula": format!("SELECTCOLUMNS(GENERATESERIES({}, {}, {}), {}, [Value])", dax_num(mi), dax_num(ma), dax_num(inc), dax_txt(&n)), "parametro": {"minimo": mi, "maximo": ma, "incremento": inc}}));
            let pd = a["padrao"].as_f64().map_or(String::new(), |x| format!(", {}", dax_num(x))); arr(d, "medidas").push(json!({"tabela": n, "nome": vm, "formula": format!("SELECTEDVALUE({t}[{n}]{pd})")})); med = json!(vm); d["config"][&n][&n]["agregacao"] = json!("nenhuma");
        } else {
            let l = lista(a, "campos"); if l.is_empty() { bail!("escolha pelo menos um campo") } let mut o = vec![];
            for (i, f) in l.iter().enumerate() { let (rf, pd) = if !txt(f, "medida").is_empty() { let k = m.med(txt(f, "medida")).ok_or_else(|| anyhow!("medida não encontrada: {}", txt(f, "medida")))?; (format!("{}[{}]", dax_tab(&m.meds[k].tabela), m.meds[k].nome), m.meds[k].nome.clone()) } else { let (x, y) = m.campo(txt(f, "tabela"), txt(f, "coluna"))?; (format!("{}[{}]", dax_tab(&m.tabs[x].nome), m.tabs[x].cols[y].nome), m.tabs[x].cols[y].nome.clone()) }; o.push(format!("    ({}, NAMEOF({rf}), {i})", dax_txt(if txt(f, "nome").is_empty() { &pd } else { txt(f, "nome") }))) }
            arr(d, "tabelas").push(json!({"nome": n, "parametro_campo": true, "formula": format!("SELECTCOLUMNS({{\n{}\n}}, {}, [Value1], {}, [Value2], {}, [Value3])", o.join(",\n"), dax_txt(&n), dax_txt(&format!("{n} Campos")), dax_txt(&format!("{n} Ordem")))}));
        }
        let m = modelo::carregar(d, &c.dir)?; erro_de(&m, &format!("tabela {n}"))?; Ok(json!({"tabela": n, "medida": med}))
    })?;
    let mut r = r; if !txt(a, "pagina").is_empty() { r["segmentacao"] = visual_salvar(c, &json!({"relatorio": a["relatorio"], "pagina": a["pagina"], "visuais": [{"tipo": "segmentacao", "w": 220, "h": 160, "titulo": n, "campos": {"eixo": [{"tabela": n, "coluna": n, "op": "nenhuma"}]}}]}))?["ids"][0].clone() } Ok(r)
}
pub fn grupo_valores(c: &Ctx, a: &Value) -> Result<Value> {
    let (_, m) = com_modelo(c, a)?; let (ti, ci) = m.campo(s(a, "tabela")?, s(a, "coluna")?)?; let (tab, col) = (&m.tabs[ti], &m.tabs[ti].cols[ci]); let r = format!("{}[{}]", dax_tab(&tab.nome), col.nome);
    let f = if let Some(gs) = a["grupos"].as_array().filter(|g| !g.is_empty()) {
        let mut o = vec![]; let mut us: Vec<&Value> = vec![]; for g in gs { let vs = lista(g, "valores"); let n = txt(g, "nome").trim(); if n.is_empty() || vs.is_empty() { bail!("cada grupo precisa de nome e de pelo menos um valor") } for v in vs { if us.contains(&v) { bail!("o valor {} está em dois grupos", dax_val(v)) } us.push(v) }
            let ls: Vec<String> = vs.iter().map(|v| if col.e_data() { match tb::de_js(v, true) { V::Date(d) => { let d = tb::date(d); use chrono::Datelike; format!("DATE({}, {}, {})", d.year(), d.month(), d.day()) } _ => "BLANK()".into() } } else { dax_val(v) }).collect(); o.push(format!("    {r} IN {{{}}}, {}", ls.join(", "), dax_txt(n))) }
        format!("SWITCH(\n    TRUE(),\n{},\n    {}\n)", o.join(",\n"), if txt(a, "outros").is_empty() { format!("\"\" & {r}") } else { dax_txt(txt(a, "outros")) })
    } else if let Some(t) = a["tamanho"].as_f64() {
        if t <= 0.0 { bail!("o tamanho da faixa precisa ser maior que zero") } let k = dax_num(t);
        if col.e_data() { let x = match txt(a, "unidade") { "ano" => format!("DATE(INT(YEAR({r}) / {k}) * {k}, 1, 1)"), "mes" => format!("VAR m = YEAR({r}) * 12 + MONTH({r}) - 1 VAR g = INT(m / {k}) * {k} RETURN DATE(INT(g / 12), MOD(g, 12) + 1, 1)"), _ => format!("VAR i = MIN({r}) RETURN i + INT(({r} - i) / {k}) * {k}") }; format!("IF(ISBLANK({r}), BLANK(), {x})") }
        else if col.numerica() { format!("IF(ISBLANK({r}), BLANK(), ROUND(INT({r} / {k}) * {k}, 10))") } else { bail!("faixas só valem para números e datas") }
    } else { let q = a["quantidade"].as_u64().unwrap_or(0); if q < 1 || q > 10_000 { bail!("informe grupos, o tamanho da faixa ou a quantidade de faixas") } if !col.numerica() && !col.e_data() { bail!("faixas só valem para números e datas") } format!("VAR mi = MIN({r}) VAR ma = MAX({r}) VAR w = DIVIDE(ma - mi, {q}) RETURN IF(ISBLANK({r}), BLANK(), IF(w = 0, mi, mi + MIN(INT(({r} - mi) / w), {}) * w))", q - 1) };
    let n = s(a, "nome")?; let x = coluna_salvar(c, &json!({"relatorio": a["relatorio"], "tabela": tab.nome, "nome": n, "nome_antigo": a["nome_antigo"], "formula": f}))?; let t = tab.nome.clone();
    Loja::new(c).editar(rel(a)?, |d| { let mut g = a.clone(); for k in ["relatorio", "nome", "nome_antigo", "tabela"] { if let Some(o) = g.as_object_mut() { o.remove(k); } } if let Some(y) = arr(d, "colunas").iter_mut().find(|y| igual(txt(y, "tabela"), &t) && igual(txt(y, "nome"), n)) { y["grupo"] = g } if a["grupos"].is_null() { d["config"][&t][n]["agregacao"] = json!("nenhuma") } Ok(()) })?; Ok(x)
}

pub fn modelo_config(c: &Ctx, a: &Value) -> Result<Value> { Loja::new(c).editar(rel(a)?, |d| { if let Some(b) = a["medidas_implicitas"].as_bool() { d["medidas_implicitas"] = json!(b) } Ok(json!({"medidas_implicitas": d["medidas_implicitas"] != false})) }) }
// ---------- consultas DAX ----------
pub fn definicoes_dax(c: &Ctx, a: &Value) -> Result<Value> {
    let (_, m) = com_modelo(c, a)?; let t = s(a, "consulta")?; let q = consulta_dax(t)?; let ch: Vec<char> = t.chars().collect(); let linha = |p: usize| ch[..p].iter().filter(|c| **c == '\n').count() + 1;
    Ok(json!({"definicoes": q.defs.iter().map(|d| { let ex = match &*d.tipo { "MEASURE" => m.med(&d.nome).map(|i| m.meds[i].formula.clone()), "FUNCTION" => m.funcs.iter().find(|f| igual(&f.nome, &d.nome)).map(|f| f.formula.clone()), _ => None }; json!({"tipo": d.tipo.to_lowercase(), "tabela": d.tabela, "nome": d.nome, "formula": d.texto, "descricao": d.desc, "linha": linha(d.pos.0), "existe": ex.is_some(), "igual": ex.as_deref().map(str::trim) == Some(d.texto.trim())}) }).collect::<Vec<_>>(), "consultas": q.avals.len()}))
}
pub fn aplicar_dax(c: &Ctx, a: &Value) -> Result<Value> {
    let q = consulta_dax(s(a, "consulta")?)?; let so = lista(a, "nomes"); let (mut novas, mut mudou) = (vec![], vec![]);
    Loja::new(c).editar(rel(a)?, |d| {
        let m = modelo::carregar(d, &c.dir)?;
        for x in q.defs.iter().filter(|x| (x.tipo == "MEASURE" || x.tipo == "FUNCTION") && (so.is_empty() || so.iter().any(|y| y.as_str().is_some_and(|y| igual(y, &x.nome))))) {
            let med = x.tipo == "MEASURE"; let l = arr(d, if med { "medidas" } else { "funcoes" }); let i = l.iter().position(|y| igual(txt(y, "nome"), &x.nome)); if i.is_some() { mudou.push(x.nome.clone()) } else { novas.push(x.nome.clone()) }
            let mut y = i.map_or(json!({"nome": x.nome}), |i| l[i].clone()); y["formula"] = json!(x.texto); if !x.desc.is_empty() { y["descricao"] = json!(x.desc) }
            if med && i.is_none() { let t = x.tabela.as_deref().unwrap_or(""); let ti = m.tab(t).ok_or_else(|| anyhow!("tabela não encontrada: {t}"))?; if m.tabs[ti].col(&x.nome).is_some() { bail!("a tabela {t} já tem uma coluna '{}'", x.nome) } y["tabela"] = json!(m.tabs[ti].nome) } if !med && i.is_none() { nome_campo(&x.nome)?; }
            match i { Some(i) => l[i] = y, None => l.push(y) }
        }
        if novas.is_empty() && mudou.is_empty() { bail!("a consulta não declara medidas nem funções em DEFINE") }
        let m = modelo::carregar(d, &c.dir)?; for n in novas.iter().chain(&mudou) { erros_de(&m, &format!("medida {n}"))?; erros_de(&m, &format!("função {n}"))? } Ok(())
    })?;
    Ok(json!({"criadas": novas, "alteradas": mudou}))
}
pub fn guias_dax(c: &Ctx, a: &Value) -> Result<Value> { let g: Vec<Value> = lista(a, "guias").iter().take(100).map(|g| json!({"nome": txt(g, "nome"), "texto": txt(g, "texto")})).collect(); Loja::new(c).editar(rel(a)?, |d| { d["consultas_dax"] = json!(g); Ok(json!({"ok": true})) }) }
/// Medidas de que a fórmula depende, de dentro para fora.
fn dependencias(m: &Modelo, i: usize, o: &mut Vec<usize>) { let ts = pedacos(&m.meds[i].formula); for (k, t) in ts.iter().enumerate() { if t.starts_with('[') { let n = t.trim_start_matches('[').trim_end_matches(']').replace("]]", "]"); let col = k > 0 && (ts[k - 1].starts_with('\'') || ts[k - 1].chars().all(|c| c.is_alphanumeric() || c == '_')) && m.campo(ts[k - 1].trim_matches('\''), &n).is_ok(); if col { continue } if let Some(j) = m.med(&n) { if j != i && !o.contains(&j) { dependencias(m, j, o); if !o.contains(&j) { o.push(j) } } } } } }
pub fn rapida(c: &Ctx, a: &Value) -> Result<Value> {
    let (_, m) = com_modelo(c, a)?; let tab = || m.tab(txt(a, "tabela")).ok_or_else(|| anyhow!("tabela não encontrada: {}", txt(a, "tabela"))); let med = || m.med(txt(a, "medida")).ok_or_else(|| anyhow!("medida não encontrada: {}", txt(a, "medida")));
    let def = |i: usize| { let x = &m.meds[i]; let d = txt(&x.extra, "descricao"); format!("{}    MEASURE {}[{}] =\n        {}\n", d.lines().map(|l| format!("    /// {l}\n")).collect::<String>(), dax_tab(&x.tabela), x.nome.replace(']', "]]"), x.formula.trim().replace('\n', "\n        ")) };
    let vis = |t: usize| m.tabs[t].cols.iter().filter(|c| c.auto_de.is_none() && !c.nome.starts_with('\0')).collect::<Vec<_>>(); let varias = |l: Vec<usize>| -> Result<String> { if l.is_empty() { bail!("não há medidas para definir") } Ok(format!("DEFINE\n{}\nEVALUATE\n    SUMMARIZECOLUMNS(\n{}\n    )\n", l.iter().map(|&i| def(i)).collect::<Vec<_>>().join("\n"), l.iter().map(|&i| format!("        {}, [{}]", dax_txt(&m.meds[i].nome), m.meds[i].nome)).collect::<Vec<_>>().join(",\n"))) };
    let (nome, t) = match s(a, "tipo")? {
        "linhas" => { let t = tab()?; let tn = dax_tab(&m.tabs[t].nome); let cs = vis(t); (format!("{} 100 linhas", m.tabs[t].nome), format!("DEFINE\n    VAR _linhas =\n        SELECTCOLUMNS(\n            {tn},\n{}\n        )\n\nEVALUATE\n    TOPN(100, _linhas)\nORDER BY\n    {}\n", cs.iter().map(|c| format!("            {}, {tn}[{}]", dax_txt(&c.nome), c.nome)).collect::<Vec<_>>().join(",\n"), cs.iter().take(1).map(|c| format!("[{}] ASC", c.nome)).collect::<String>())) }
        "previa" => { let (t, k) = m.campo(txt(a, "tabela"), txt(a, "coluna"))?; let r = format!("{}[{}]", dax_tab(&m.tabs[t].nome), m.tabs[t].cols[k].nome); (format!("{} prévia", m.tabs[t].cols[k].nome), format!("EVALUATE\n    DISTINCT({r})\nORDER BY\n    {r} ASC\n")) }
        "estatisticas" => { let (t, k) = m.campo(txt(a, "tabela"), txt(a, "coluna"))?; let c = &m.tabs[t].cols[k]; let tn = dax_tab(&m.tabs[t].nome); let r = format!("{tn}[{}]", c.nome); let mut l = vec![("Mínimo", format!("MIN({r})")), ("Máximo", format!("MAX({r})"))]; if c.numerica() { l.extend([("Média", format!("AVERAGE({r})")), ("Desvio padrão", format!("STDEV.P({r})")), ("Mediana", format!("MEDIAN({r})")), ("Soma", format!("SUM({r})"))]) } if c.tipo == "logico" { l.clear() } l.extend([("Distintos", format!("DISTINCTCOUNT({r})")), ("Vazios", format!("COUNTBLANK({r})")), ("Linhas", format!("COUNTROWS({tn})"))]); (format!("{} estatísticas", c.nome), format!("EVALUATE\n    ROW(\n{}\n    )\n", l.iter().map(|(n, f)| format!("        {}, {f}", dax_txt(n))).collect::<Vec<_>>().join(",\n"))) }
        "medidas" => ("Todas as medidas".into(), varias((0..m.meds.len()).collect())?), "medidas_tabela" => { let t = tab()?; (format!("Medidas de {}", m.tabs[t].nome), varias((0..m.meds.len()).filter(|&i| igual(&m.meds[i].tabela, &m.tabs[t].nome)).collect())?) }
        "avaliar" => { let i = med()?; let n = &m.meds[i].nome; (n.clone(), format!("EVALUATE\n    SUMMARIZECOLUMNS(\n        // colunas para agrupar, como 'Tabela'[Coluna],\n        {}, [{n}]\n    )\n", dax_txt(n))) }
        "definir" => { let i = med()?; (m.meds[i].nome.clone(), varias(vec![i])?) }
        "referencias" => { let i = med()?; let mut o = vec![]; dependencias(&m, i, &mut o); o.retain(|x| *x != i); o.push(i); let n = &m.meds[i].nome; (n.clone(), format!("DEFINE\n{}\nEVALUATE\n    SUMMARIZECOLUMNS(\n        {}, [{n}]\n    )\n", o.iter().map(|&i| def(i)).collect::<Vec<_>>().join("\n"), dax_txt(n))) }
        "nova_medida" => { let t = if txt(a, "tabela").is_empty() { 0 } else { tab()? }; let t = m.tabs.get(t).ok_or_else(|| anyhow!("o modelo não tem tabelas"))?; ("Nova medida".into(), format!("DEFINE\n    MEASURE {}[Nova medida] =\n        COUNTROWS({})\n\nEVALUATE\n    SUMMARIZECOLUMNS(\n        \"Nova medida\", [Nova medida]\n    )\n", dax_tab(&t.nome), dax_tab(&t.nome))) }
        x => bail!("tipo de consulta desconhecido: {x}"),
    };
    Ok(json!({"nome": nome, "texto": t}))
}

/// Pedaços do texto, na ordem e sem perder nada: palavras, textos, colchetes, comentários, espaços e sinais.
fn pedacos(f: &str) -> Vec<String> {
    let c: Vec<char> = f.chars().collect(); let (mut o, mut i) = (vec![], 0);
    while i < c.len() {
        let st = i; let x = c[i]; let nx = c.get(i + 1).copied().unwrap_or(' ');
        if x == '/' && nx == '/' || x == '-' && nx == '-' { while i < c.len() && c[i] != '\n' { i += 1 } }
        else if x == '/' && nx == '*' { i += 2; while i < c.len() && !(c[i] == '*' && c.get(i + 1) == Some(&'/')) { i += 1 } i = (i + 2).min(c.len()) }
        else if matches!(x, '"' | '\'' | '[') { let z = if x == '[' { ']' } else { x }; i += 1; while i < c.len() { if c[i] == z { if c.get(i + 1) == Some(&z) { i += 2; continue } break } i += 1 } i = (i + 1).min(c.len()) }
        else if x.is_alphanumeric() || x == '_' { while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_' || c[i] == '.' && c.get(i + 1).is_some_and(|y| y.is_alphanumeric())) { i += 1 } }
        else if x.is_whitespace() { while i < c.len() && c[i].is_whitespace() { i += 1 } }
        else { i += if ["&&", "||", "<>", "<=", ">=", "==", "=>"].contains(&&*c[i..(i + 2).min(c.len())].iter().collect::<String>()) { 2 } else { 1 } }
        o.push(c[st..i].iter().collect());
    }
    o
}
enum Nd { T(String), G(String, Vec<Vec<Nd>>, String) }
pub fn formata(f: &str) -> String {
    const PAL: &[&str] = &["VAR", "RETURN", "DEFINE", "EVALUATE", "MEASURE", "COLUMN", "TABLE", "FUNCTION", "ORDER", "BY", "START", "AT", "ASC", "DESC", "IN", "NOT"];
    let ts: Vec<String> = pedacos(f).into_iter().filter(|x| !x.trim().is_empty()).collect(); let mut i = 0;
    fn le(ts: &[String], i: &mut usize, fim: bool) -> Vec<Vec<Nd>> { let mut l = vec![vec![]]; while *i < ts.len() { let t = &ts[*i]; *i += 1; match &**t { "(" | "{" => { let g = le(ts, i, true); let z = ts.get(*i - 1).filter(|x| *x == ")" || *x == "}").cloned().unwrap_or_default(); l.last_mut().unwrap().push(Nd::G(t.clone(), g, z)) } ")" | "}" if fim => return l, "," | ";" if fim => l.push(vec![]), _ => { let prox = ts.get(*i).is_some_and(|x| x == "("); let u = t.to_uppercase(); let w = if prox && dax::FUNCOES.iter().any(|x| x.1.split(' ').any(|f| f == u)) || PAL.contains(&&*u) { u } else { t.clone() }; l.last_mut().unwrap().push(Nd::T(w)) } } } l }
    let arv = le(&ts, &mut i, false); let com = |t: &str| t.starts_with("//") || t.starts_with("--");
    fn plano(l: &[Nd]) -> Option<String> { let mut o = String::new(); let mut ant = ""; for n in l { let (t, g) = match n { Nd::T(t) => { if t.starts_with("//") || t.starts_with("--") || ["VAR", "RETURN", "DEFINE", "EVALUATE"].contains(&&**t) { return None } (t.clone(), false) } Nd::G(a, v, z) => (format!("{a}{}{z}", v.iter().map(|x| plano(x)).collect::<Option<Vec<_>>>()?.join(", ")), true) }; let palavra = |s: &str| s.chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_'); let cola = ant.is_empty() || g && t.starts_with('(') && palavra(ant) && !["IN", "NOT", "RETURN", "="].contains(&ant) || t.starts_with('[') && (palavra(ant) || ant.ends_with('\'')) && !["IN", "NOT", "BY", "RETURN"].contains(&ant) || (ant == "-" || ant == "+") && o.trim_end_matches(['-', '+']).trim_end().ends_with(['(', ',', '=', '*', '/', '<', '>', '&', '|']) || ant == "-" && o == "-" || t == ":" ; if !cola { o.push(' ') } o += &t; ant = match n { Nd::T(t) => t, Nd::G(_, _, z) => z } } Some(o) }
    fn escreve(l: &[Nd], ind: usize, o: &mut String, com: &dyn Fn(&str) -> bool) {
        let nl = |o: &mut String, i: usize| { while o.ends_with(' ') { o.pop(); } if !o.is_empty() && !o.ends_with('\n') { o.push('\n') } *o += &"    ".repeat(i) };
        if let Some(p) = plano(l) { if p.chars().count() + ind * 4 <= 80 { *o += &p; return } }
        let (mut ini, mut base) = (true, ind); let mut k = 0; let mut buf: Vec<&Nd> = vec![];
        let solta = |o: &mut String, buf: &mut Vec<&Nd>, ini: &mut bool| { for n in buf.drain(..) { match n { Nd::T(t) => { let pal = |s: &str| s.chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_'); let cola = *ini || t.starts_with('[') && (pal(o) || o.ends_with('\'')) && !o.ends_with(" IN") && !o.ends_with("NOT") || t == ":"; if !cola && !o.ends_with(' ') { o.push(' ') } *o += t } Nd::G(..) => {} } *ini = false } };
        while k < l.len() {
            match &l[k] {
                Nd::T(t) if com(t) => { solta(o, &mut buf, &mut ini); if !ini { nl(o, base) } *o += t; nl(o, base); ini = true }
                Nd::T(t) if ["VAR", "RETURN", "EVALUATE", "DEFINE", "MEASURE", "COLUMN", "TABLE", "FUNCTION", "ORDER"].contains(&&**t) => {
                    solta(o, &mut buf, &mut ini); let topo = ["DEFINE", "EVALUATE", "ORDER"].contains(&&**t); let def = ["MEASURE", "COLUMN", "TABLE", "FUNCTION"].contains(&&**t); if topo { base = ind } if def { base = ind + 1 } if !ini || topo || def { if topo && !o.is_empty() && t != "ORDER" { while o.ends_with([' ', '\n']) { o.pop(); } *o += "\n\n" } nl(o, base) } *o += t;
                    if t == "ORDER" { if let Some(Nd::T(b)) = l.get(k + 1) { *o += " "; *o += b; k += 1 } } if ["RETURN", "EVALUATE", "ORDER"].contains(&&**t) { base = if t == "RETURN" { base + 1 } else { ind + 1 }; nl(o, base); ini = true } else { ini = false }
                }
                Nd::T(t) if t == "&&" || t == "||" => { solta(o, &mut buf, &mut ini); nl(o, base + 1); *o += t; ini = false }
                Nd::T(_) => { buf.push(&l[k]); solta(o, &mut buf, &mut ini) }
                Nd::G(a, v, z) => {
                    let pl = plano(&l[k..=k]).filter(|p| p.len() + o.rsplit('\n').next().map_or(0, |x| x.chars().count()) <= 80); let pal = o.chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_'); if !(ini || a == "(" && pal && !o.ends_with(" IN") && !o.ends_with("NOT")) && !o.ends_with([' ', '\n']) { o.push(' ') }
                    match pl { Some(p) => *o += &p, None => { *o += a; let b2 = base + 1; for (j, x) in v.iter().enumerate() { nl(o, b2); escreve(x, b2, o, com); if j + 1 < v.len() { while o.ends_with([' ', '\n']) { o.pop(); } o.push(',') } } nl(o, base); *o += z } } ini = false;
                }
            }
            k += 1;
        }
    }
    let mut o = String::new(); for (j, l) in arv.iter().enumerate() { if j > 0 { o.push_str(", ") } escreve(l, 0, &mut o, &com) } o.lines().map(str::trim_end).collect::<Vec<_>>().join("\n").trim().to_owned()
}
pub fn formatar_dax(_: &Ctx, a: &Value) -> Result<Value> { let t = s(a, "texto")?; let f = formata(t); let k = |x: &str| pedacos(x).into_iter().filter(|x| !x.trim().is_empty()).map(|x| x.to_uppercase().replace(';', ",")).collect::<Vec<_>>(); if k(t) != k(&f) { bail!("não consegui formatar sem mudar a fórmula") } Ok(json!({"texto": f})) }
