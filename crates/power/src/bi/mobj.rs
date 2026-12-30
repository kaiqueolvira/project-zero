//! Objetos do modelo que não são tabelas nem medidas: calendários, perspectivas, traduções e indicadores (KPI) de medida.
use super::*;
use dax::cal::{valida, Cal, NIVEIS, UNIDADES};

fn igual_em(l: &[Value], n: &str) -> bool { l.iter().any(|x| x.as_str().is_some_and(|x| igual(x, n))) }
/// Troca nomes nos objetos daqui quando algo do modelo é renomeado. `tipo`: tabela, coluna ou medida.
pub(super) fn renomeia(d: &mut Value, tipo: &str, t: &str, de: &str, para: &str) {
    let troca = |x: &mut Value| if x.as_str().is_some_and(|x| igual(x, de)) { *x = json!(para) };
    if tipo == "coluna" { for c in arr(&mut d["config_tabelas"][t], "calendarios") { for g in arr(c, "categorias") { troca(&mut g["coluna"]); arr(g, "associadas").iter_mut().for_each(troca) } } if d["config_tabelas"][t]["calendarios"] == json!([]) { if let Some(o) = d["config_tabelas"][t].as_object_mut() { o.remove("calendarios"); } } if d["config_tabelas"][t] == json!({}) { if let Some(o) = d["config_tabelas"].as_object_mut() { o.remove(t); } } }
    for p in arr(d, "perspectivas") { if tipo == "tabela" { objetos::troca_chave(&mut p["tabelas"], de, para) } else { let k = if tipo == "coluna" { "colunas" } else { "medidas" }; if let Some(o) = p["tabelas"].as_object_mut().and_then(|o| o.iter_mut().find(|x| igual(x.0, t))) { arr(o.1, k).iter_mut().for_each(troca) } } }
    for c in arr(d, "culturas") { for x in arr(c, "traducoes") { if tipo == "tabela" { troca(&mut x["tabela"]) } if txt(x, "tipo") == tipo && (tipo != "coluna" || igual(txt(x, "tabela"), t)) { troca(&mut x["nome"]) } } }
}

// ---------- calendários ----------
/// Cria, altera, exclui ou só confere um calendário. As regras do nome e das categorias impedem gravar; o resto vira aviso.
pub fn calendario_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let n = nome_campo(s(a, "nome")?)?.to_owned(); let ant = if txt(a, "nome_antigo").is_empty() { n.clone() } else { txt(a, "nome_antigo").to_owned() }; let so = a["so_conferir"] == true;
    let grava = |d: &mut Value| -> Result<Value> {
        let m = modelo::carregar(d, &c.dir)?; let ti = m.tab(s(a, "tabela")?).ok_or_else(|| anyhow!("tabela não encontrada: {}", txt(a, "tabela")))?; let t = m.tabs[ti].nome.clone();
        let i = lista(&d["config_tabelas"][&t], "calendarios").iter().position(|x| igual(txt(x, "nome"), &ant));
        if a["excluir"] == true { let i = i.ok_or_else(|| anyhow!("calendário não encontrado: {ant}"))?; arr(&mut d["config_tabelas"][&t], "calendarios").remove(i); return Ok(json!({"ok": true})) }
        if i.is_none() && !txt(a, "nome_antigo").is_empty() { bail!("calendário não encontrado: {ant}") }
        if m.tab(&n).is_some() || dax::cal::todos(&m).iter().any(|k| igual(&k.nome, &n) && !(k.tab == ti && igual(&k.nome, &ant))) { bail!("já existe '{n}' no modelo; cada calendário precisa de um nome só seu") }
        let mut x = i.map_or(json!({}), |i| d["config_tabelas"][&t]["calendarios"][i].clone()); x["nome"] = json!(n); if !a["descricao"].is_null() { x["descricao"] = a["descricao"].clone() }
        if !a["categorias"].is_null() {
            let mut cs: Vec<Value> = vec![]; let mut usadas: Vec<(usize, String)> = vec![];
            for g in lista(a, "categorias") {
                let u = txt(g, "unidade"); if u != "relacionadas" && !UNIDADES.iter().any(|x| x.0 == u) { bail!("categoria desconhecida: {u}") } if u != "relacionadas" && cs.iter().any(|x| txt(x, "unidade") == u) { bail!("a categoria {u} aparece duas vezes") }
                let mut nomes = vec![]; for y in std::iter::once(&g["coluna"]).chain(lista(g, "associadas")).filter_map(Value::as_str).filter(|x| !x.is_empty()) { let (_, k) = m.campo(&t, y)?; if let Some(z) = usadas.iter().find(|z| z.0 == k) { bail!("a coluna {} já está na categoria {}", m.tabs[ti].cols[k].nome, z.1) } usadas.push((k, u.into())); nomes.push(m.tabs[ti].cols[k].nome.clone()) }
                if nomes.is_empty() || u != "relacionadas" && txt(g, "coluna").is_empty() { bail!("escolha a coluna principal da categoria {u}") } cs.push(json!({"unidade": u, "coluna": nomes[0], "associadas": nomes[1..]}))
            }
            for k in dax::cal::todos(&m).iter().filter(|k| k.tab == ti && !igual(&k.nome, &ant)) { for (cn, u) in &usadas { let la = k.cats.iter().find(|x| x.1 == *cn || x.2.contains(cn)).map(|x| x.0.as_str()).or_else(|| k.rel.contains(cn).then_some("relacionadas")); if la.is_some_and(|l| l != u) { bail!("a coluna {} é da categoria {} no calendário {}; use a mesma aqui", m.tabs[ti].cols[*cn].nome, la.unwrap_or(""), k.nome) } } }
            x["categorias"] = json!(cs);
        }
        if !lista(&x, "categorias").iter().any(|g| txt(g, "unidade") != "relacionadas") { bail!("ligue pelo menos uma coluna a uma categoria") }
        let k = Cal::de(&m, ti, &x); let av = valida(&m, ti, &x, a["conferir_dados"] == true); let nv: Vec<&str> = NIVEIS.iter().copied().filter(|u| k.caminho(u).is_some()).collect();
        if i.is_some() && !igual(&n, &ant) { objetos::formulas(d, &|f, _| troca_tabela(f, &ant, &n)) }
        let l = arr(&mut d["config_tabelas"][&t], "calendarios"); match i { Some(i) => l[i] = x, None => l.push(x) } Ok(json!({"nome": n, "tabela": t, "avisos": av, "niveis": nv}))
    };
    if so { let mut d = doc(c, a)?; return grava(&mut d) } Loja::new(c).editar(rel(a)?, grava)
}
/// Sugere categorias pelas colunas da tabela, para quem está começando.
pub fn calendario_sugerir(c: &Ctx, a: &Value) -> Result<Value> {
    let (_, m) = com_modelo(c, a)?; let ti = m.tab(s(a, "tabela")?).ok_or_else(|| anyhow!("tabela não encontrada: {}", txt(a, "tabela")))?; let t = &m.tabs[ti]; let mut o: Vec<Value> = vec![]; let mut poe = |u: &str, n: &str| if !o.iter().any(|x| x["unidade"] == u || x["coluna"] == n) { o.push(json!({"unidade": u, "coluna": n, "associadas": []})) };
    for k in t.cols.iter().filter(|k| k.auto_de.is_none()) { let n = crate::dados::banco::norm(&k.nome); let dist = k.dict.len() - 1; let tem = |l: &[&str]| l.iter().any(|x| n.contains(x));
        if k.e_data() && dist == t.n { poe("data", &k.nome) } else if tem(&["ano", "year"]) && !tem(&["mes", "tri", "sem", "month", "quarter", "week", "dia"]) { poe("ano", &k.nome) } else if tem(&["tri", "quarter"]) { poe(if dist <= 4 { "trimestre_do_ano" } else { "trimestre" }, &k.nome) } else if tem(&["mes", "month", "periodo"]) { poe(if dist <= 13 { "mes_do_ano" } else { "mes" }, &k.nome) } else if tem(&["dia da semana", "weekday"]) { poe("dia_da_semana", &k.nome) } else if tem(&["semana", "week"]) { poe(if dist <= 54 { "semana_do_ano" } else { "semana" }, &k.nome) } }
    Ok(json!({"categorias": o, "colunas": t.cols.iter().filter(|k| k.auto_de.is_none()).map(|k| &k.nome).collect::<Vec<_>>()}))
}

// ---------- perspectivas ----------
/// Cria, altera ou exclui uma perspectiva: {tabelas: {Tabela: {tudo: true} ou {colunas, medidas, hierarquias}}}.
pub fn perspectiva_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let n = nome_campo(s(a, "nome")?)?.to_owned(); let ant = if txt(a, "nome_antigo").is_empty() { n.clone() } else { txt(a, "nome_antigo").to_owned() };
    Loja::new(c).editar(rel(a)?, |d| {
        let m = modelo::carregar(d, &c.dir)?; let hi: Vec<Value> = lista(d, "hierarquias").to_vec(); let l = arr(d, "perspectivas"); let i = l.iter().position(|x| igual(txt(x, "nome"), &ant));
        if a["excluir"] == true { l.remove(i.ok_or_else(|| anyhow!("perspectiva não encontrada: {ant}"))?); return Ok(json!({"ok": true})) }
        if i.is_none() && !txt(a, "nome_antigo").is_empty() { bail!("perspectiva não encontrada: {ant}") } if !igual(&n, &ant) && l.iter().any(|x| igual(txt(x, "nome"), &n)) || i.is_none() && l.iter().any(|x| igual(txt(x, "nome"), &n)) { bail!("já existe a perspectiva '{n}'") }
        let mut x = i.map_or(json!({"tabelas": {}}), |i| l[i].clone()); x["nome"] = json!(n); if !a["descricao"].is_null() { x["descricao"] = a["descricao"].clone() }
        if let Some(ts) = a["tabelas"].as_object() { let mut o = serde_json::Map::new(); for (t, v) in ts { let ti = m.tab(t).ok_or_else(|| anyhow!("tabela não encontrada: {t}"))?; let tn = &m.tabs[ti].nome; if v["tudo"] == true { o.insert(tn.clone(), json!({"tudo": true})); continue }
            for y in lista(v, "colunas").iter().filter_map(Value::as_str) { m.campo(tn, y)?; } for y in lista(v, "medidas").iter().filter_map(Value::as_str) { if !m.med(y).is_some_and(|k| igual(&m.meds[k].tabela, tn)) { bail!("medida não encontrada em {tn}: {y}") } } for y in lista(v, "hierarquias").iter().filter_map(Value::as_str) { if !hi.iter().any(|h| igual(txt(h, "tabela"), tn) && igual(txt(h, "nome"), y)) { bail!("hierarquia não encontrada em {tn}: {y}") } }
            if ["colunas", "medidas", "hierarquias"].iter().any(|k| !lista(v, k).is_empty()) { o.insert(tn.clone(), json!({"colunas": v["colunas"], "medidas": v["medidas"], "hierarquias": v["hierarquias"]})); } } x["tabelas"] = Value::Object(o) }
        match i { Some(i) => l[i] = x, None => l.push(x) } Ok(json!({"nome": n}))
    })
}
/// O campo faz parte da perspectiva?
pub fn na_perspectiva(p: &Value, t: &str, lista_: &str, n: &str) -> bool { p["tabelas"].as_object().into_iter().flatten().find(|x| igual(x.0, t)).is_some_and(|x| x.1["tudo"] == true || igual_em(lista(x.1, lista_), n)) }

// ---------- traduções ----------
/// Nome e jeito de escrever de um idioma, como pt-BR ou en-US.
fn locale(n: &str) -> Result<()> { let p: Vec<&str> = n.split('-').collect(); if p.len() <= 3 && (2..=3).contains(&p[0].len()) && p.iter().all(|x| !x.is_empty() && x.len() <= 8 && x.chars().all(|c| c.is_ascii_alphanumeric())) { Ok(()) } else { bail!("idioma inválido: {n}; use um código como en-US") } }
/// Cria, altera ou exclui um idioma do modelo. `traducoes` acrescenta ou troca; valor vazio apaga.
pub fn traducao_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let n = s(a, "nome")?.trim().to_owned(); locale(&n)?;
    Loja::new(c).editar(rel(a)?, |d| {
        let m = modelo::carregar(d, &c.dir)?; let hi: Vec<Value> = lista(d, "hierarquias").to_vec(); let l = arr(d, "culturas"); let i = l.iter().position(|x| igual(txt(x, "nome"), &n)); if a["excluir"] == true { l.remove(i.ok_or_else(|| anyhow!("idioma não encontrado: {n}"))?); return Ok(json!({"ok": true})) }
        let mut x = i.map_or(json!({"nome": n, "traducoes": []}), |i| l[i].clone()); if !a["linguistica"].is_null() { x["linguistica"] = a["linguistica"].clone() }
        for t in lista(a, "traducoes") {
            let (tp, tb, nm, pr) = (txt(t, "tipo"), txt(t, "tabela"), txt(t, "nome"), if txt(t, "propriedade").is_empty() { "nome" } else { txt(t, "propriedade") }); if !["nome", "descricao", "pasta"].contains(&pr) { bail!("propriedade desconhecida: {pr}") }
            let (tb, nm) = match tp { "tabela" => (String::new(), m.tab(nm).map(|i| m.tabs[i].nome.clone()).ok_or_else(|| anyhow!("tabela não encontrada: {nm}"))?), "coluna" => { let (i, j) = m.campo(tb, nm)?; (m.tabs[i].nome.clone(), m.tabs[i].cols[j].nome.clone()) } "medida" => { let k = m.med(nm).ok_or_else(|| anyhow!("medida não encontrada: {nm}"))?; (m.meds[k].tabela.clone(), m.meds[k].nome.clone()) } "hierarquia" => { let h = hi.iter().find(|h| igual(txt(h, "tabela"), tb) && igual(txt(h, "nome"), nm)).ok_or_else(|| anyhow!("hierarquia não encontrada: {nm}"))?; (txt(h, "tabela").into(), txt(h, "nome").into()) } "modelo" => (String::new(), String::new()), _ => bail!("tipo desconhecido: {tp}") };
            let v = arr(&mut x, "traducoes"); v.retain(|y| !(txt(y, "tipo") == tp && igual(txt(y, "tabela"), &tb) && igual(txt(y, "nome"), &nm) && txt(y, "propriedade") == pr)); if !txt(t, "valor").trim().is_empty() { v.push(json!({"tipo": tp, "tabela": tb, "nome": nm, "propriedade": pr, "valor": txt(t, "valor").trim()})) }
        }
        let k = lista(&x, "traducoes").len(); match i { Some(i) => l[i] = x, None => l.push(x) } Ok(json!({"nome": n, "traducoes": k}))
    })
}
pub fn traduzido<'a>(d: &'a Value, idioma: &str, tipo: &str, t: &str, n: &str) -> Option<&'a str> { lista(d, "culturas").iter().find(|c| igual(txt(c, "nome"), idioma)).into_iter().flat_map(|c| lista(c, "traducoes")).find(|x| txt(x, "tipo") == tipo && txt(x, "propriedade") == "nome" && igual(txt(x, "nome"), n) && (tipo != "coluna" && tipo != "hierarquia" || igual(txt(x, "tabela"), t))).map(|x| txt(x, "valor")) }
/// Dá aos campos do visual o nome no idioma de quem lê; nome trocado à mão continua valendo.
pub fn traduz_visual(d: &Value, idioma: &str, v: &mut Value) {
    let Some(ps) = v["campos"].as_object_mut() else { return }; for f in ps.values_mut().filter_map(Value::as_array_mut).flatten() { if !txt(f, "nome").is_empty() { continue }
        let x = if !txt(f, "medida").is_empty() { traduzido(d, idioma, "medida", "", txt(f, "medida")) } else { traduzido(d, idioma, "coluna", txt(f, "tabela"), txt(f, "coluna")) }; if let Some(x) = x { f["nome"] = json!(x) } }
}

// ---------- indicadores (KPI) ----------
pub const GRAFICOS: &[(&str, [&str; 3])] = &[("Three Circles Colored", ["●", "●", "●"]), ("Traffic Light", ["◼", "◼", "◼"]), ("Three Symbols UnCircled Colored", ["✘", "!", "✔"]), ("Standard Arrow", ["▼", "►", "▲"]), ("Three Flags Colored", ["⚑", "⚑", "⚑"]), ("Three Stars Colored", ["☆", "⯪", "★"])];
/// Medidas que nascem do indicador de uma medida: meta, situação (-1, 0 ou 1) e tendência.
pub fn do_kpi(x: &Value) -> Vec<Value> {
    let k = &x["kpi"]; if !k.is_object() { return vec![] } let n = txt(x, "nome"); let mut o = vec![];
    for (p, r) in [("meta", "Meta"), ("situacao", "Situação"), ("tendencia", "Tendência")] { let f = txt(k, p); if f.trim().is_empty() { continue }
        let g = GRAFICOS.iter().find(|g| g.0 == txt(k, if p == "situacao" { "grafico_situacao" } else { "grafico_tendencia" })).map_or(GRAFICOS[if p == "tendencia" { 3 } else { 0 }].1, |g| g.1);
        let mut y = json!({"tabela": x["tabela"], "nome": format!("{n} {r}"), "formula": f, "oculta": x["oculta"], "kpi_de": n, "parte": p}); if p == "meta" { y["formato"] = if txt(k, "formato_meta").is_empty() { x["formato"].clone() } else { k["formato_meta"].clone() } } else { y["formato"] = json!(format!("\"{}\";\"{}\";\"{}\"", g[2], g[0], g[1])) } o.push(y) } o
}
/// Liga, altera ou tira (`kpi` nulo) o indicador de uma medida.
pub fn kpi_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let n = s(a, "medida")?;
    Loja::new(c).editar(rel(a)?, |d| {
        let i = lista(d, "medidas").iter().position(|x| igual(txt(x, "nome"), n)).ok_or_else(|| anyhow!("medida não encontrada: {n}"))?; let x = &mut arr(d, "medidas")[i]; if !a["kpi"].is_object() { if let Some(o) = x.as_object_mut() { o.remove("kpi"); } return Ok(json!({"ok": true})) }
        let mut k = json!({}); for q in ["meta", "situacao", "tendencia", "formato_meta", "grafico_situacao", "grafico_tendencia", "descricao", "descricao_meta", "descricao_situacao", "descricao_tendencia"] { if !txt(&a["kpi"], q).trim().is_empty() { k[q] = json!(txt(&a["kpi"], q).trim()) } }
        for q in ["meta", "situacao", "tendencia"] { if !txt(&k, q).is_empty() { crate::lang::parse(txt(&k, q), crate::lang::Lang::Dax).map_err(|e| anyhow!("{q}: {e}"))?; } } for q in ["grafico_situacao", "grafico_tendencia"] { if !txt(&k, q).is_empty() && !GRAFICOS.iter().any(|g| g.0 == txt(&k, q)) { bail!("gráfico desconhecido: {}", txt(&k, q)) } }
        if txt(&k, "meta").is_empty() && txt(&k, "situacao").is_empty() { bail!("informe a meta ou a situação") } x["kpi"] = k; let novas: Vec<String> = do_kpi(x).iter().map(|y| txt(y, "nome").to_owned()).collect(); for y in &novas { if lista(d, "medidas").iter().any(|x| igual(txt(x, "nome"), y)) { bail!("já existe a medida '{y}'") } }
        let m = modelo::carregar(d, &c.dir)?; let ev = dax::Ev::new(&m); let mut r = json!({"medidas": novas}); for y in &novas { let i = m.med(y).ok_or_else(|| anyhow!("medida não criada: {y}"))?; if let Err(e) = &m.meds[i].ast { bail!("{y}: {e}") } r["valores"][y] = ev.medida(i, &Default::default()).map_err(|e| anyhow!("{y}: {e:#}"))?.js() } Ok(r)
    })
}
