//! Layout de celular: posição e formato próprios, sem mexer na página do computador. E o texto DAX de um visual.
use super::{consulta::{self, lista}, modelo::Modelo, Loja};
use crate::txt;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{s, Ctx};

pub const LARG: f64 = 324.0;
/// Página como o celular mostra: só o que foi posto lá, com o formato próprio por cima do original.
pub fn pagina(p: &Value) -> Value {
    let cel = &p["celular"]; let mut o = p.clone(); let mut l: Vec<(f64, Value)> = vec![]; let mut alt = 200.0f64;
    for (i, v) in lista(p, "visuais").iter().enumerate() { let q = &cel["visuais"][txt(v, "id")]; if !q.is_object() || v["oculto"] == true { continue } let mut v = v.clone(); for k in ["x", "y", "w", "h"] { v[k] = q[k].clone() } if q["formato"].is_object() { if !v["formato"].is_object() { v["formato"] = json!({}) } super::mescla(&mut v["formato"], &q["formato"]) } alt = alt.max(q["y"].as_f64().unwrap_or(0.0) + q["h"].as_f64().unwrap_or(0.0) + 8.0); l.push((q["z"].as_f64().unwrap_or(i as f64), v)) }
    l.sort_by(|a, b| a.0.total_cmp(&b.0)); o["visuais"] = json!(l.into_iter().map(|x| x.1).collect::<Vec<_>>()); o["largura"] = json!(LARG); o["altura"] = json!(alt); if cel["fundo"].is_string() { o["fundo"] = cel["fundo"].clone() } o
}
fn altura(t: &str) -> f64 { match t { "cartao" | "cartao_classico" | "kpi" | "indicador" => 120.0, "texto" | "botao" | "nav_paginas" | "nav_marcadores" => 48.0, "tabela" | "matriz" => 260.0, "segmentacao" => 110.0, _ => 220.0 } }
/// automatico, por {id,x,y,w,h}, tirar {ids}, limpar, formato {id, formato}, herdar {id, opcao?}, camada {id, para: frente|tras|cima|baixo}, fundo.
pub fn acao(c: &Ctx, a: &Value) -> Result<Value> {
    let ac = s(a, "acao")?; Loja::new(c).editar(super::rel(a)?, |d| {
        let pid = txt(super::pag_ref(d, s(a, "pagina")?)?, "id").to_owned(); let p = super::pag(d, &pid)?; let vs: Vec<Value> = lista(p, "visuais").to_vec(); if !p["celular"]["visuais"].is_object() { p["celular"] = json!({"visuais": {}, "fundo": p["celular"]["fundo"]}) } let l = p["celular"]["visuais"].as_object_mut().unwrap();
        let existe = |id: &str| vs.iter().find(|v| txt(v, "id") == id).ok_or_else(|| anyhow!("visual não encontrado: {id}")); let n = |v: &Value, k: &str, d: f64| v[k].as_f64().unwrap_or(d);
        match ac {
            "automatico" => { let antes = std::mem::take(l); let mut o: Vec<&Value> = vs.iter().filter(|v| v["oculto"] != true).collect(); o.sort_by(|a, b| ((n(a, "y", 0.0) / 60.0).floor(), n(a, "x", 0.0)).partial_cmp(&((n(b, "y", 0.0) / 60.0).floor(), n(b, "x", 0.0))).unwrap_or(std::cmp::Ordering::Equal)); let (mut y, mut meio) = (8.0, None::<f64>); let inteiro = LARG - 16.0; let metade = (inteiro - 8.0) / 2.0;
                for (i, v) in o.iter().enumerate() { let t = txt(v, "tipo"); let h = altura(t); let par = |t: &str| ["cartao", "cartao_classico", "kpi", "indicador"].contains(&t) && n(v, "w", 400.0) < 420.0; let (x, w) = if par(t) { match meio.take() { Some(_) => (16.0 + metade, metade), None if o.get(i + 1).is_some_and(|q| par(txt(q, "tipo"))) => { meio = Some(h); (8.0, metade) } None => (8.0, inteiro) } } else { (8.0, inteiro) }; let mut q = json!({"x": x, "y": y, "w": w, "h": h, "z": i}); if let Some(f) = antes.get(txt(v, "id")).map(|x| &x["formato"]).filter(|f| f.is_object()) { q["formato"] = f.clone() } l.insert(txt(v, "id").into(), q); if meio.is_none() { y += h + 8.0 } } }
            "por" => for x in if a["itens"].is_array() { lista(a, "itens").to_vec() } else { vec![a.clone()] } { let id = s(&x, "id")?; let v = existe(id)?; let topo = l.len() as f64; let fundo = l.values().map(|q| n(q, "y", 0.0) + n(q, "h", 0.0)).fold(0.0, f64::max); let q = l.entry(id.to_owned()).or_insert_with(|| json!({"x": 8.0, "y": fundo + 8.0, "w": LARG - 16.0, "h": altura(txt(v, "tipo")), "z": topo})); for k in ["x", "y", "w", "h"] { if let Some(k2) = x[k].as_f64() { q[k] = json!(k2) } } let w = n(q, "w", 100.0).clamp(24.0, LARG); q["w"] = json!(w); q["h"] = json!(n(q, "h", 100.0).clamp(20.0, 4000.0)); q["x"] = json!(n(q, "x", 0.0).clamp(0.0, LARG - w)); q["y"] = json!(n(q, "y", 0.0).clamp(0.0, 20000.0)) },
            "tirar" => for i in lista(a, "ids") { if l.remove(i.as_str().unwrap_or("")).is_none() { bail!("o visual não está no celular") } },
            "limpar" => l.clear(),
            "formato" | "herdar" => { let id = s(a, "id")?; let q = l.get_mut(id).ok_or_else(|| anyhow!("ponha o visual no celular primeiro"))?; if ac == "formato" { if !a["formato"].is_object() { bail!("'formato' é um objeto") } if !q["formato"].is_object() { q["formato"] = json!({}) } super::mescla(&mut q["formato"], &a["formato"]) } else if let Some(k) = a["opcao"].as_str() { if let Some(o) = q["formato"].as_object_mut() { o.remove(k); } } else if let Some(o) = q.as_object_mut() { o.remove("formato"); } }
            "camada" => { let id = s(a, "id")?; if !l.contains_key(id) { bail!("o visual não está no celular") } let mut o: Vec<(f64, String)> = l.iter().map(|(k, q)| (n(q, "z", 0.0), k.clone())).collect(); o.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))); let i = o.iter().position(|x| x.1 == id).unwrap_or(0); let x = o.remove(i); let j = match txt(a, "para") { "frente" => o.len(), "tras" => 0, "cima" => (i + 1).min(o.len()), "baixo" => i.saturating_sub(1), _ => bail!("'para' é frente, tras, cima ou baixo") }; o.insert(j, x); for (z, (_, k)) in o.into_iter().enumerate() { l[&k]["z"] = json!(z) } }
            "fundo" => p["celular"]["fundo"] = a["fundo"].clone(),
            x => bail!("ação desconhecida: {x}"),
        }
        Ok(json!({"visuais": super::pag_ref(d, &pid)?["celular"]["visuais"]}))
    })
}

// ---------- DAX do visual ----------
fn tex(v: &Value) -> String { match v { Value::String(s) => { if s.len() >= 10 { if let Ok(d) = chrono::NaiveDate::parse_from_str(&s[..10], "%Y-%m-%d") { use chrono::Datelike; return format!("DATE({}, {}, {})", d.year(), d.month(), d.day()) } } format!("\"{}\"", s.replace('"', "\"\"")) } Value::Bool(b) => if *b { "TRUE()".into() } else { "FALSE()".into() }, Value::Null => "BLANK()".into(), v => v.to_string() } }
fn filtro_dax(f: &Value) -> Option<String> {
    let c = format!("'{}'[{}]", txt(f, "tabela").replace('\'', "''"), txt(f, "coluna").replace(']', "]]")); if txt(f, "coluna").is_empty() { return None } let v = &f["valor"]; let r = match txt(f, "op") { "em" | "" => { let l = v.as_array()?; if l.is_empty() { return None } return Some(format!("TREATAS({{{}}}, {c})", l.iter().map(tex).collect::<Vec<_>>().join(", "))) } "nao_em" => format!("NOT({c} IN {{{}}})", v.as_array()?.iter().map(tex).collect::<Vec<_>>().join(", ")), o @ ("=" | ">" | "<" | ">=" | "<=" | "<>") => format!("{c} {o} {}", tex(v)), "contem" => format!("SEARCH({}, {c}, 1, 0) >= 1", tex(v)), "nao_contem" => format!("SEARCH({}, {c}, 1, 0) = 0", tex(v)), "comeca" => format!("LEFT({c}, {}) = {}", v.as_str()?.chars().count(), tex(v)), "termina" => format!("RIGHT({c}, {}) = {}", v.as_str()?.chars().count(), tex(v)), "vazio" => format!("ISBLANK({c})"), "nao_vazio" => format!("NOT(ISBLANK({c}))"),
        "entre" => { let l = v.as_array()?; let mut p = vec![]; if !l.first()?.is_null() { p.push(format!("{c} >= {}", tex(&l[0]))) } if l.get(1).is_some_and(|x| !x.is_null()) { p.push(format!("{c} <= {}", tex(&l[1]))) } if p.is_empty() { return None } p.join(" && ") } _ => return None }; Some(format!("FILTER(ALL({c}), {r})"))
}
/// A consulta que o visual faz, para copiar e rodar na exibição DAX. O que não tem escrita direta fica em `fora`.
pub fn dax_do_visual(m: &Modelo, v: &Value, fs: &[Value]) -> Result<(String, Vec<String>)> {
    let c = &v["campos"]; let mut fora = vec![]; let mut dims = vec![]; for k in ["eixo", "legenda", "linhas", "colunas", "categorias", "detalhes"] { for f in lista(c, k) { let q = format!("'{}'[{}]", txt(f, "tabela").replace('\'', "''"), txt(f, "coluna").replace(']', "]]")); if !txt(f, "coluna").is_empty() && !dims.contains(&q) { dims.push(q) } } }
    let mut vals = vec![]; for k in ["valores", "linhas2", "x", "y", "tamanho", "dicas"] { for f in lista(c, k) { if let Some(n) = f["medida"].as_str() { vals.push((n.to_owned(), format!("[{}]", n.replace(']', "]]")))) } else if !txt(f, "coluna").is_empty() { let q = format!("'{}'[{}]", txt(f, "tabela").replace('\'', "''"), txt(f, "coluna").replace(']', "]]")); let g = match txt(f, "op") { "media" => "AVERAGE", "minimo" => "MIN", "maximo" => "MAX", "contagem" => "COUNTA", "distintos" => "DISTINCTCOUNT", "mediana" => "MEDIAN", "desvio" => "STDEV.S", "variancia" => "VAR.S", "nenhuma" => { if !dims.contains(&q) { dims.push(q) } continue } _ => "SUM" }; let nm = consulta::valor(m, f).map(|x| x.nome).unwrap_or_else(|_| txt(f, "coluna").into()); vals.push((nm, format!("{g}({q})"))) } } }
    if dims.is_empty() && vals.is_empty() { bail!("este visual não consulta o modelo") } let ft: Vec<String> = fs.iter().filter(|f| f["valor"] != Value::Null || ["vazio", "nao_vazio"].contains(&txt(f, "op"))).filter_map(|f| { let x = filtro_dax(f); if x.is_none() && !txt(f, "op").is_empty() { fora.push(super::filtro::resumo(f)) } x }).collect();
    let mut a: Vec<String> = dims.clone(); a.extend(ft); a.extend(vals.iter().map(|(n, e)| format!("\"{}\", {e}", n.replace('"', "\"\"")))); let t = if dims.is_empty() { let f = a.iter().take(a.len() - vals.len()).cloned().collect::<Vec<_>>(); let r = format!("ROW({})", vals.iter().map(|(n, e)| format!("\"{}\", {e}", n.replace('"', "\"\""))).collect::<Vec<_>>().join(", ")); if f.is_empty() { r } else { format!("CALCULATETABLE(\n    {r},\n    {}\n)", f.join(",\n    ")) } } else { format!("SUMMARIZECOLUMNS(\n    {}\n)", a.join(",\n    ")) };
    Ok((format!("EVALUATE\n{t}{}", if dims.is_empty() { String::new() } else { format!("\nORDER BY {}", dims.join(", ")) }), fora))
}
/// Tempo de cada parte do visual, medido sem a memória de resultados.
pub fn medir(c: &Ctx, a: &Value) -> Result<Value> {
    use std::time::Instant; let t0 = Instant::now(); let (d, m) = super::com_modelo(c, a)?; let prep = t0.elapsed(); let p = super::pag_ref(&d, s(a, "pagina")?)?; let id = s(a, "id")?; let v = lista(p, "visuais").iter().find(|v| txt(v, "id") == id).ok_or_else(|| anyhow!("visual não encontrado"))?; let mut f = super::filtros_de(&d, p, id); f.extend(lista(a, "selecao").iter().cloned()); let (w, h) = (v["w"].as_f64().unwrap_or(400.0), v["h"].as_f64().unwrap_or(280.0));
    let t1 = Instant::now(); let r = super::calcular(&d, &m, v, &f, &[], &json!({"sem_svg": true, "pagina": p["id"]}), w, h, true); let cons = t1.elapsed(); let t2 = Instant::now(); let _ = super::calcular(&d, &m, v, &f, &[], &json!({"pagina": p["id"]}), w, h, true); let des = t2.elapsed().saturating_sub(cons); let ms = |x: std::time::Duration| (x.as_secs_f64() * 10_000.0).round() / 10.0; f.extend(lista(v, "filtros").iter().cloned()); let q = dax_do_visual(&m, v, &f).ok();
    Ok(json!({"id": id, "visual": super::titulo(v, &m), "tipo": v["tipo"], "preparo": ms(prep), "consulta": ms(cons), "desenho": ms(des), "dax": q.as_ref().map(|x| &x.0), "fora": q.map(|x| x.1), "erro": r.err().map(|e| e.to_string())}))
}

// ---------- limites e opções de consulta ----------
/// Tempo e linhas do ambiente simulado, em (segundos, linhas).
thread_local! { static PRAZO: std::cell::Cell<Option<(std::time::Instant, f64)>> = const { std::cell::Cell::new(None) }; static CONTA: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }
/// Roda a consulta com o limite de tempo do relatório.
pub fn com_prazo<T>(d: &Value, f: impl FnOnce() -> Result<T>) -> Result<T> { let Some((s, _)) = limites(d) else { return f() }; let de = PRAZO.with(|p| p.replace(Some((std::time::Instant::now() + std::time::Duration::from_secs_f64(s), s)))); let r = f(); let fim = PRAZO.with(|p| p.replace(de)); if let (Ok(_), Some((q, s))) = (&r, fim) { if std::time::Instant::now() > q { return Err(estourou(s)) } } r }
fn estourou(s: f64) -> anyhow::Error { anyhow!("O visual passou do limite de {} s por consulta", format!("{s}").replace('.', ",")) }
/// Chamado pelo cálculo; olha o relógio de vez em quando.
pub fn no_prazo() -> Result<()> { let Some((q, s)) = PRAZO.with(|p| p.get()) else { return Ok(()) }; let n = CONTA.with(|c| { let n = c.get().wrapping_add(1); c.set(n); n }); if n % 64 == 0 && std::time::Instant::now() > q { return Err(estourou(s)) } Ok(()) }
/// Limite de linhas devolvidas por um visual.
pub fn confere_linhas(d: &Value, dados: &Value) -> Result<()> { let Some((_, m)) = limites(d) else { return Ok(()) }; let n = lista(dados, "linhas").len().max(dados["total"].as_u64().unwrap_or(0) as usize).max(lista(dados, "categorias").len() * lista(dados, "series").len().max(1)); if n > m { bail!("O visual tem {n} linhas e passou do limite de {m}") } Ok(()) }
pub fn limites(d: &Value) -> Option<(f64, usize)> { let l = &d["opcoes"]["limites"]; Some(match txt(l, "tipo") { "" | "nenhum" => return None, "compartilhada" => (225.0, 1_000_000), "premium" => (225.0, 10_000_000), "analysis" => (600.0, 100_000_000), _ => (l["segundos"].as_f64().unwrap_or(225.0).clamp(0.001, 3600.0), l["linhas"].as_u64().unwrap_or(1_000_000).max(1) as usize) }) }
