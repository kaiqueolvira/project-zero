//! Comandos do editor de consultas: código M, parâmetros, funções, etapas, grupos, dependências e diagnóstico.
use super::{arr, consulta::lista, gera, m::{ler, nativas}, modelo::{self, igual}, nome_livre, passos::{self, Falha}, rel};
use crate::{loja::Loja, txt};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{s, Ctx};

fn ix(d: &Value, n: &str) -> Result<usize> { lista(d, "consultas").iter().position(|q| txt(q, "nome") == n).or_else(|| lista(d, "consultas").iter().position(|q| igual(txt(q, "nome"), n))).ok_or_else(|| anyhow!("consulta não encontrada: {n}")) }
/// Muda uma consulta. O resultado é conferido, mas erro nos dados não impede gravar: a tela mostra onde foi.
fn muda(c: &Ctx, a: &Value, f: impl FnOnce(&mut Value, usize) -> Result<Value>) -> Result<Value> {
    let n = s(a, "consulta")?; Loja::new(c).editar(rel(a)?, |d| { let i = ix(d, n)?; let mut r = f(d, i)?; let q = &d["consultas"][i]; let nome = txt(q, "nome").to_owned(); r["nome"] = json!(nome); match modelo::avaliar(d, &nome, usize::MAX, &c.dir) { Ok(t) => { r["colunas"] = json!(t.cols); r["tipos"] = json!(t.tipos); r["linhas"] = json!(t.rows.len()); r["forma"] = json!(t.forma) } Err(e) => r["erro"] = erro_js(&e) } Ok(r) })
}
pub fn erro_js(e: &anyhow::Error) -> Value { match e.downcast_ref::<Falha>() { Some(f) => json!({"razao": f.razao, "mensagem": f.msg, "detalhe": f.det, "etapa": f.etapa, "nome": f.nome, "caminho": if f.razao == "DataSource.Permission" { json!(f.det) } else { Value::Null }}), None => json!({"razao": "", "mensagem": format!("{e:#}")}) } }

pub fn codigo_m(c: &Ctx, a: &Value) -> Result<Value> {
    if let Some(k) = a["conferir"].as_str() { return Ok(match passos::confere(k) { Ok(()) => json!({"ok": true}), Err(e) => json!({"ok": false, "erro": e.to_string()}) }) }
    let d = super::doc(c, a)?; let q = &d["consultas"][ix(&d, s(a, "consulta")?)?]; let ate = a["ate"].as_u64().map_or(usize::MAX, |x| x as usize); Ok(json!({"consulta": q["nome"], "codigo": passos::codigo(&d, q, ate, &c.dir, true)?, "etapas": gera::nomes(q)}))
}
pub fn salvar_codigo_m(c: &Ctx, a: &Value) -> Result<Value> {
    let k = s(a, "codigo")?; passos::confere(k)?; muda(c, a, |d, i| { let q = &d["consultas"][i]; let (f, e) = passos::ler_codigo(d, q, k, &c.dir)?; let q = &mut d["consultas"][i]; q["fonte"] = f; q["etapas"] = json!(e); Ok(json!({})) })
}
pub fn consulta_nova(c: &Ctx, a: &Value) -> Result<Value> {
    let k = a["codigo"].as_str().unwrap_or("").trim(); let k = if k.is_empty() { "\"\"" } else { k }; passos::confere(k)?;
    let r = Loja::new(c).editar(rel(a)?, |d| { let n = nome_livre(d, if txt(a, "nome").is_empty() { "Consulta1" } else { txt(a, "nome") }); let mut q = json!({"nome": n, "fonte": {"tipo": "m", "codigo": k}, "etapas": [], "carregar": a["carregar"] != false}); if !txt(a, "grupo").is_empty() { q["grupo"] = a["grupo"].clone() } let (f, e) = passos::ler_codigo(d, &q, k, &c.dir)?; q["fonte"] = f; q["etapas"] = json!(e); arr(d, "consultas").push(q); Ok(n) })?;
    muda(c, &json!({"relatorio": a["relatorio"], "consulta": r}), |d, i| { let n = txt(&d["consultas"][i], "nome").to_owned(); if modelo::avaliar(d, &n, usize::MAX, &c.dir).is_ok_and(|t| t.forma == "funcao") { d["consultas"][i]["carregar"] = json!(false) } Ok(json!({})) })
}
/// Barra de fórmulas: troca a expressão de uma etapa (0 é a fonte).
pub fn formula_etapa(c: &Ctx, a: &Value) -> Result<Value> {
    let k = s(a, "codigo")?.trim().trim_start_matches('=').trim(); passos::confere(k)?; let n = a["etapa"].as_u64().ok_or_else(|| anyhow!("informe a etapa"))? as usize;
    muda(c, a, |d, i| { let q = &mut d["consultas"][i]; let nn = gera::nomes(q); if n >= nn.len() { bail!("a consulta tem {} etapas", nn.len() - 1) } if n == 0 { let mut f = json!({"tipo": "m", "codigo": k, "passo": q["fonte"]["passo"]}); if !q["fonte"]["nome_etapa"].is_null() { f["nome_etapa"] = q["fonte"]["nome_etapa"].clone() } q["fonte"] = f } else { let ant = if n == 1 && !txt(&q["fonte"], "nome_etapa").is_empty() { txt(&q["fonte"], "nome_etapa").to_owned() } else { nn[n - 1].clone() }; let desc = q["etapas"][n - 1]["descricao"].clone(); q["etapas"][n - 1] = json!({"tipo": "m", "nome": nn[n], "codigo": k, "ant": ant}); if !desc.is_null() { q["etapas"][n - 1]["descricao"] = desc } } Ok(json!({})) })
}
pub fn etapa_renomear(c: &Ctx, a: &Value) -> Result<Value> {
    let n = a["etapa"].as_u64().ok_or_else(|| anyhow!("informe a etapa"))? as usize; muda(c, a, |d, i| {
        let q = &mut d["consultas"][i]; let et = lista(q, "etapas").to_vec(); passos::arruma(q, &et); let mut nn = gera::nomes(q); if !txt(&q["fonte"], "nome_etapa").is_empty() { nn[0] = txt(&q["fonte"], "nome_etapa").into() } if n >= nn.len() { bail!("etapa inexistente") }
        if let Some(nv) = a["novo"].as_str().map(str::trim).filter(|x| !x.is_empty() && *x != nn[n]) { if nn.iter().any(|x| x == nv) { bail!("já existe a etapa '{nv}'") } if n == 0 { q["fonte"]["nome_etapa"] = json!(nv); q["fonte"]["passo"] = json!("sim") } else { q["etapas"][n - 1]["nome"] = json!(nv) } for e in arr(q, "etapas").iter_mut().skip(n) { for k in ["codigo", "formula"] { if let Some(x) = e[k].as_str() { if txt(e, "tipo") == "m" || txt(e, "tipo") == "coluna_m" { e[k] = json!(ler::troca(x, &nn[n], nv)) } } } if e["ant"] == json!(nn[n]) { e["ant"] = json!(nv) } } }
        if let Some(x) = a["descricao"].as_str() { let alvo = if n == 0 { &mut q["fonte"] } else { &mut q["etapas"][n - 1] }; alvo["descricao"] = json!(x) } Ok(json!({}))
    })
}
/// As etapas de cima viram outra consulta, e esta passa a partir dela.
pub fn extrair_anteriores(c: &Ctx, a: &Value) -> Result<Value> {
    let n = a["etapa"].as_u64().filter(|x| *x > 0).ok_or_else(|| anyhow!("escolha uma etapa depois da fonte"))? as usize; muda(c, a, |d, i| { let nv = nome_livre(d, s(a, "novo")?); let q = &mut d["consultas"][i]; let et = lista(q, "etapas").to_vec(); if n > et.len() { bail!("etapa inexistente") } let mut p = q.clone(); p["nome"] = json!(nv); p["etapas"] = json!(et[..n - 1]); p["carregar"] = json!(false); q["fonte"] = json!({"tipo": "consulta", "nome": nv}); q["etapas"] = json!([]); passos::arruma(q, &et[n - 1..]); let v = arr(d, "consultas"); v.insert(i, p); let q = v.remove(i + 1); v.push(q); let k = v.len() - 1; v.swap(i + 1, k); v[i + 1..].rotate_right(0); Ok(json!({"nova": nv})) })
}
pub fn parametro_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let n = s(a, "nome")?.trim(); if n.is_empty() { bail!("informe o nome") } let tp = a["tipo_dado"].as_str().unwrap_or("qualquer"); if !super::tb::TIPOS.contains(&tp) { bail!("tipo desconhecido: {tp}") } let ob = a["obrigatorio"] != false; let v = &a["valor"]; if ob && (v.is_null() || v == "") { bail!("o parâmetro obrigatório precisa de valor") }
    if tp != "qualquer" && tp != "texto" { if let Some(x) = v.as_str().filter(|x| !x.is_empty()) { if gera::lit(v, tp).starts_with('"') { bail!("'{x}' não é um valor do tipo {tp}") } } }
    let l = lista(a, "lista"); if !l.is_empty() && !l.contains(v) { bail!("o valor atual precisa estar na lista") } let f = json!({"tipo": "parametro", "tipo_dado": tp, "valor": if v == "" { Value::Null } else { v.clone() }, "obrigatorio": ob, "lista": l, "consulta_lista": txt(a, "consulta_lista")});
    Loja::new(c).editar(rel(a)?, |d| { let de = txt(a, "atual"); let nn; if de.is_empty() { nn = nome_livre(d, n); if nn != n { bail!("já existe '{n}'") } let mut q = json!({"nome": n, "fonte": f, "etapas": [], "carregar": false}); if !txt(a, "descricao").is_empty() { q["descricao"] = a["descricao"].clone() } arr(d, "consultas").push(q) } else { let i = ix(d, de)?; if txt(&d["consultas"][i]["fonte"], "tipo") != "parametro" { bail!("'{de}' não é um parâmetro") } d["consultas"][i]["fonte"] = f; if a["descricao"].is_string() { d["consultas"][i]["descricao"] = a["descricao"].clone() } nn = txt(&d["consultas"][i], "nome").to_owned(); if nn != n { if nome_livre(d, n) != n && !igual(n, &nn) { bail!("já existe '{n}'") } d["consultas"][i]["nome"] = json!(n); super::renomeia_tabela(d, &nn, n) } }
        let t = modelo::avaliar(d, n, usize::MAX, &c.dir)?; Ok(json!({"nome": n, "valor": t.rows.first().map(|r| r[0].js())})) })
}
/// Valor simples vira parâmetro; parâmetro vira consulta com o valor.
pub fn converter_parametro(c: &Ctx, a: &Value) -> Result<Value> {
    muda(c, a, |d, i| { let n = txt(&d["consultas"][i], "nome").to_owned(); if txt(&d["consultas"][i]["fonte"], "tipo") == "parametro" { let k = passos::codigo(d, &d["consultas"][i], usize::MAX, &c.dir, true)?; let k = k.split(" meta [").next().unwrap_or("").to_owned(); d["consultas"][i]["fonte"] = json!({"tipo": "m", "codigo": k}); return Ok(json!({"para": "consulta"})) }
        let t = modelo::avaliar(d, &n, usize::MAX, &c.dir)?; if t.forma != "valor" { bail!("só uma consulta que devolve um valor simples vira parâmetro") } let q = &mut d["consultas"][i]; q["fonte"] = json!({"tipo": "parametro", "tipo_dado": if super::tb::TIPOS.contains(&&*t.tipos[0]) { &t.tipos[0] } else { "qualquer" }, "valor": t.rows[0][0].js(), "obrigatorio": true, "lista": []}); q["etapas"] = json!([]); q["carregar"] = json!(false); Ok(json!({"para": "parametro"})) })
}
/// Função que acompanha a consulta: os parâmetros que ela usa viram argumentos.
pub fn criar_funcao(c: &Ctx, a: &Value) -> Result<Value> {
    let n = s(a, "consulta")?; let r = Loja::new(c).editar(rel(a)?, |d| { let q = d["consultas"][ix(d, n)?].clone(); let ps: Vec<String> = passos::parametros_usados(d, &q); let nv = nome_livre(d, s(a, "nome")?); arr(d, "consultas").push(json!({"nome": nv, "fonte": {"tipo": "funcao_de", "consulta": q["nome"], "parametros": ps}, "etapas": [], "carregar": false})); let t = modelo::avaliar(d, &nv, usize::MAX, &c.dir)?; if t.forma != "funcao" { bail!("não consegui montar a função") } Ok(json!({"nome": nv, "parametros": ps})) })?; Ok(r)
}
/// Chama a função com os valores dados e guarda o resultado numa consulta nova.
pub fn invocar_funcao(c: &Ctx, a: &Value) -> Result<Value> {
    let f = s(a, "funcao")?; let d = super::doc(c, a)?; let t = modelo::avaliar(&d, f, usize::MAX, &c.dir)?; if t.forma != "funcao" { bail!("'{f}' não é uma função") } let v = lista(a, "argumentos"); let mut l: Vec<String> = t.rows.iter().zip(v.iter().chain(std::iter::repeat(&Value::Null))).map(|(p, x)| gera::lit(x, &p[1].txt())).collect(); while l.last().is_some_and(|x| x == "null") && t.rows.get(l.len() - 1).is_some_and(|p| p[2] == super::V::Bool(true)) { l.pop(); }
    consulta_nova(c, &json!({"relatorio": a["relatorio"], "nome": if txt(a, "nome").is_empty() { "Função Invocada" } else { txt(a, "nome") }, "codigo": format!("let\n    Fonte = {}({})\nin\n    Fonte", ler::cita(txt(&d["consultas"][ix(&d, f)?], "nome")), l.join(", "))}))
}
/// Guarda usuário e senha de um banco ou endereço. A senha nunca volta para a tela.
pub fn credencial(c: &Ctx, a: &Value) -> Result<Value> { let f = s(a, "fonte")?; if !f.starts_with("banco:") && !f.starts_with("web:") { bail!("só bancos e endereços da web usam usuário e senha") } let mut m = passos::segredos(&c.dir); if a["tirar"] == true { m.remove(f); } else { m.insert(f.into(), (a["usuario"].as_str().unwrap_or("").into(), a["senha"].as_str().unwrap_or("").into())); } passos::guarda_segredos(&c.dir, &m)?; let mut l: Vec<Value> = m.iter().map(|(k, v)| json!({"fonte": k, "usuario": v.0})).collect(); l.sort_by_key(|x| x["fonte"].to_string()); Ok(json!({"credenciais": l})) }
pub fn permitir_acesso(c: &Ctx, a: &Value) -> Result<Value> {
    if txt(a, "caminho").starts_with("script:") && a["tirar"] != true && crate::via_mcp() { bail!("só a pessoa pode liberar um script, na tela do relatório") }
    let mut l = passos::acessos(&c.dir); if let Some(p) = a["caminho"].as_str().filter(|x| passos::EXTERNOS.iter().any(|k| x.starts_with(k.0))) { l.retain(|x| x != p); if a["tirar"] == true { let mut m = passos::segredos(&c.dir); if m.remove(p).is_some() { passos::guarda_segredos(&c.dir, &m)? } } else { l.push(p.into()) } passos::guarda_acessos(&c.dir, &l)? } else if let Some(p) = a["caminho"].as_str().filter(|x| !x.is_empty()) { let q = std::fs::canonicalize(p).map_or_else(|_| p.to_owned(), |x| x.to_string_lossy().trim_start_matches(r"\\?\").to_owned()); if a["tirar"] == true { l.retain(|x| !x.eq_ignore_ascii_case(&q) && !x.eq_ignore_ascii_case(p)) } else { if !std::path::Path::new(&q).exists() { bail!("não achei {p}") } if !l.iter().any(|x| x.eq_ignore_ascii_case(&q)) { l.push(q) } } passos::guarda_acessos(&c.dir, &l)? } Ok(json!({"liberados": l}))
}
pub fn funcoes_m(_: &Ctx, a: &Value) -> Result<Value> {
    let b = txt(a, "busca").to_lowercase(); let de: Value = serde_json::from_str(include_str!("../../ui/bi/funcoes_m.json"))?; let l: Vec<Value> = nativas::todas().into_iter().filter(|k| !k.starts_with("SuperOffice") && (b.is_empty() || k.to_lowercase().contains(&b) || txt(&de, k).to_lowercase().contains(&b))).map(|k| { let g = nativas::acha(k); json!({"nome": k, "grupo": k.trim_start_matches('#').split('.').next(), "descricao": txt(&de, k), "min": g.map(|g| g.min), "max": g.map(|g| g.max)}) }).collect(); Ok(json!({"funcoes": l}))
}
pub fn dependencias(c: &Ctx, a: &Value) -> Result<Value> {
    let d = super::doc(c, a)?; let mut nos = vec![]; let mut lig = vec![]; let mut fo: Vec<String> = vec![];
    for q in lista(&d, "consultas") { let f = &q["fonte"]; let n = txt(q, "nome"); nos.push(json!({"nome": n, "tipo": if txt(f, "tipo") == "parametro" { "parametro" } else if modelo::avaliar(&d, n, usize::MAX, &c.dir).is_ok_and(|t| t.forma == "funcao") { "funcao" } else { "consulta" }, "carregar": q["carregar"] != false})); for x in passos::citadas(&d, q, usize::MAX) { lig.push(json!([x, n])) }
        let r = match txt(f, "tipo") { "csv" | "xlsx" | "json" => if txt(f, "caminho").is_empty() { txt(f, "arquivo").to_owned() } else { txt(f, "caminho").to_owned() }, "dados" => format!("Dados: {}", txt(f, "tabela")), "tabela" => format!("Dados digitados ({n})"), _ => String::new() }; if !r.is_empty() { if !fo.contains(&r) { nos.push(json!({"nome": r, "tipo": "fonte"})); fo.push(r.clone()) } lig.push(json!([r, n])) } }
    Ok(json!({"nos": nos, "ligacoes": lig}))
}
/// Tempo e tamanho de cada etapa, e qual motor a calcula.
pub fn diagnostico(c: &Ctx, a: &Value) -> Result<Value> {
    let d = super::doc(c, a)?; let q = &d["consultas"][ix(&d, s(a, "consulta")?)?]; let nn = gera::nomes(q); modelo::vira_epoca(); modelo::esquece(); let mut l = vec![]; let mut antes = 0.0;
    for (i, n) in nn.iter().enumerate() { let t0 = std::time::Instant::now(); let m = passos::usa_m(&d, q, i, 0); let r = modelo::avaliar(&d, txt(q, "nome"), i, &c.dir); let ms = t0.elapsed().as_secs_f64() * 1000.0; let mut x = json!({"etapa": n, "ms": if m { (ms - antes).max(0.0) } else { ms }, "motor": if m { "linguagem M" } else { "rápido" }}); antes = if m { ms } else { 0.0 }; match r { Ok(t) => { x["linhas"] = json!(t.rows.len()); x["colunas"] = json!(t.cols.len()) } Err(e) => { x["erro"] = json!(format!("{e:#}")); l.push(x); break } } l.push(x) } Ok(json!({"etapas": l}))
}
/// Texto que leva a consulta e tudo de que ela depende para outro relatório.
pub fn copiar_consulta(c: &Ctx, a: &Value) -> Result<Value> {
    use base64::Engine; let d = super::doc(c, a)?; let mut fila = vec![txt(&d["consultas"][ix(&d, s(a, "consulta")?)?], "nome").to_owned()]; let mut v: Vec<String> = vec![]; while let Some(n) = fila.pop() { if v.contains(&n) { continue } let q = modelo::consulta(&d, &n)?; fila.extend(passos::citadas(&d, q, usize::MAX)); v.push(n) }
    let qs: Vec<&Value> = lista(&d, "consultas").iter().filter(|q| v.iter().any(|n| n == txt(q, "nome"))).collect(); let mut f = serde_json::Map::new(); for q in &qs { let id = txt(&q["fonte"], "id"); if !id.is_empty() { f.insert(id.into(), json!(base64::engine::general_purpose::STANDARD.encode(std::fs::read(c.dir.join("fontes").join(so_core::safe_name(id)?))?))); } } Ok(json!({"texto": json!({"superoffice_consultas": 1, "consultas": qs, "fontes": f}).to_string(), "consultas": v}))
}
pub fn colar_consulta(c: &Ctx, a: &Value) -> Result<Value> {
    use base64::Engine; let t = s(a, "texto")?.trim(); let v: Value = match serde_json::from_str::<Value>(t) { Ok(v) if v["superoffice_consultas"] == 1 => v, _ => return consulta_nova(c, &json!({"relatorio": a["relatorio"], "codigo": t})) };
    let mut ids = vec![]; for (id, x) in v["fontes"].as_object().into_iter().flatten() { let b = base64::engine::general_purpose::STANDARD.decode(x.as_str().unwrap_or("")).map_err(|_| anyhow!("fonte corrompida"))?; ids.push((id.clone(), super::guarda_fonte(c, &b)?)) }
    Loja::new(c).editar(rel(a)?, |d| { let mut qs = lista(&v, "consultas").to_vec(); let mut nn = vec![]; for q in &mut qs { if let Some((_, n)) = ids.iter().find(|x| x.0 == txt(&q["fonte"], "id")) { q["fonte"]["id"] = json!(n) } nn.push((txt(q, "nome").to_owned(), nome_livre(d, txt(q, "nome")))) } for q in &mut qs { for (de, pa) in nn.iter().filter(|x| x.0 != x.1) { passos::renomeia(q, de, pa) } let n = nn.iter().find(|x| x.0 == txt(q, "nome")).map(|x| x.1.clone()); q["nome"] = json!(n); arr(d, "consultas").push(q.clone()) } let nv: Vec<String> = nn.into_iter().map(|x| x.1).collect(); for n in &nv { modelo::avaliar(d, n, usize::MAX, &c.dir)?; } Ok(json!({"nomes": nv})) })
}
pub fn operacoes_coluna(_: &Ctx, _: &Value) -> Result<Value> { Ok(json!({"operacoes": gera::operacoes()})) }

// ---------- prévia: valores para filtrar, células aninhadas e estimativa ----------
fn ate(a: &Value) -> usize { a["ate"].as_u64().map_or(usize::MAX, |x| x as usize) }
/// Valores distintos de uma coluna para o menu do filtro.
pub fn valores(c: &Ctx, a: &Value) -> Result<Value> {
    let d = super::doc(c, a)?; let t = modelo::avaliar(&d, s(a, "consulta")?, ate(a), &c.dir)?; let k = t.col(s(a, "coluna")?)?; let b = txt(a, "busca").to_lowercase(); let n = a["n"].as_u64().unwrap_or(1000).min(20000) as usize; let mut h: std::collections::HashMap<String, (super::V, usize)> = Default::default();
    for r in &t.rows { if matches!(r[k], super::V::Err(_)) { continue } let x = r[k].txt(); if !b.is_empty() && !x.to_lowercase().contains(&b) { continue } h.entry(format!("{}{x}", r[k].vazio())).or_insert((r[k].clone(), 0)).1 += 1 }
    let mut l: Vec<(super::V, usize)> = h.into_values().collect(); l.sort_by(|a, b| super::tb::ord(&a.0, &b.0)); let mais = l.len() > n; l.truncate(n); Ok(json!({"valores": l.iter().map(|(v, n)| json!([v.js(), n])).collect::<Vec<_>>(), "mais": mais, "tipo": t.tipos[k]}))
}
/// Campos de uma coluna com tabelas, listas ou registros, ou o conteúdo de uma célula dela.
pub fn celula(c: &Ctx, a: &Value) -> Result<Value> {
    use super::m::valor::M; let d = super::doc(c, a)?; let q = &d["consultas"][ix(&d, s(a, "consulta")?)?]; let col = s(a, "coluna")?.to_owned(); let lin = a["linha"].as_u64(); let cod = passos::codigo(&d, q, ate(a), &c.dir, false)?;
    passos::rodar(&d, &c.dir, 30, &cod, move |cx, m| {
        let t = m.tab()?; let k = super::m::aval::col(&t, &col)?;
        if let Some(l) = lin { let r = t.rows.get(l as usize).ok_or_else(|| super::m::valor::E::novo("Expression.Error", "essa linha não existe"))?; let v = cx.f(&r[k])?; let mut j = passos::para_tab(cx, &v)?.json(0, 100); if let M::Txt(x) = v.nu() { j["texto"] = json!(&**x) } return Ok(j) }
        let mut campos: Vec<String> = vec![]; let mut modo = ""; for r in t.rows.iter().take(1000) { let Ok(v) = cx.f(&r[k]) else { continue }; match v.nu() { M::Tab(x) => { modo = "tabela"; for c in x.cols.iter() { if !campos.iter().any(|y| **y == **c) { campos.push(c.to_string()) } } } M::Reg(x) => { modo = "registro"; for (c, _) in x.iter() { if !campos.iter().any(|y| **y == **c) { campos.push(c.to_string()) } } } M::Lista(_) if modo.is_empty() => modo = "lista", _ => {} } }
        Ok(json!({"modo": modo, "campos": campos}))
    }).map_err(Into::into)
}
/// Quantas linhas de cada lado têm par, antes de mesclar.
pub fn estimar(c: &Ctx, a: &Value) -> Result<Value> {
    let d = super::doc(c, a)?; let (x, y) = (modelo::avaliar(&d, s(a, "consulta")?, ate(a), &c.dir)?, modelo::avaliar(&d, s(a, "outra")?, usize::MAX, &c.dir)?);
    let ks = |t: &super::Tab, k: &str| -> Result<Vec<Option<String>>> { let i = lista(a, k).iter().map(|c| t.col(c.as_str().unwrap_or(""))).collect::<Result<Vec<_>>>()?; if i.is_empty() { bail!("escolha as colunas") } Ok(t.rows.iter().map(|r| if i.iter().all(|&i| r[i].vazio()) { None } else { Some(i.iter().map(|&i| r[i].txt()).collect::<Vec<_>>().join("\u{1}")) }).collect()) };
    let (p, q) = (ks(&x, "chaves_esq")?, ks(&y, "chaves_dir")?); let hp: std::collections::HashSet<_> = p.iter().flatten().collect(); let hq: std::collections::HashSet<_> = q.iter().flatten().collect(); Ok(json!({"esquerda": p.iter().flatten().filter(|k| hq.contains(k)).count(), "total_esquerda": p.len(), "direita": q.iter().flatten().filter(|k| hp.contains(k)).count(), "total_direita": q.len()}))
}
/// Dedução de fórmula a partir de exemplos.
pub fn exemplos(c: &Ctx, a: &Value) -> Result<Value> {
    let d = super::doc(c, a)?; let t = modelo::avaliar(&d, s(a, "consulta")?, ate(a), &c.dir)?; let mut ex: Vec<(usize, String)> = lista(a, "exemplos").iter().filter_map(|x| Some((x["linha"].as_u64()? as usize, x["valor"].as_str()?.to_owned()))).filter(|x| x.0 < t.rows.len()).collect(); ex.sort(); if ex.is_empty() { bail!("digite pelo menos um exemplo") }
    let so: Vec<String> = lista(a, "colunas").iter().filter_map(|x| x.as_str().map(str::to_owned)).collect(); let Some((f, tp)) = super::exemplos::deduz(&t, &so, &ex) else { bail!("não encontrei uma regra que dê esses resultados. Digite mais um exemplo ou confira os que já digitou") };
    let mut d2 = d.clone(); let i = ix(&d2, s(a, "consulta")?)?; let n = ate(a).min(lista(&d2["consultas"][i], "etapas").len()); let q = &mut d2["consultas"][i]; let mut et = lista(q, "etapas")[..n].to_vec(); let nome = { let mut k = "Personalizado".to_owned(); while t.cols.contains(&k) { k += "1" } k }; et.push(json!({"tipo": "coluna_m", "novo": nome, "formula": f, "tipo_dado": tp})); q["etapas"] = json!(et);
    let r = passos::avaliar(&d2, &d2["consultas"][i], usize::MAX, &c.dir)?; let k = r.cols.len() - 1; Ok(json!({"formula": f, "tipo_dado": tp, "novo": nome, "valores": r.rows.iter().take(100).map(|r| r[k].txt()).collect::<Vec<_>>()}))
}

// ---------- plano e privacidade ----------
/// Onde cada etapa roda: na leitura da fonte, no motor rápido ou na linguagem M.
pub fn plano(c: &Ctx, a: &Value) -> Result<Value> {
    let d = super::doc(c, a)?; let q = &d["consultas"][ix(&d, s(a, "consulta")?)?]; let f = &q["fonte"]; let nn = gera::nomes(q); let sql = (txt(f, "tipo") == "dados").then(|| format!("SELECT * FROM \"{}\"", txt(f, "tabela"))); let m = passos::usa_m(&d, q, usize::MAX, 0);
    let mut l = vec![json!({"etapa": nn[0], "onde": match txt(f, "tipo") { "dados" => "Na fonte (Dados)", "csv" | "xlsx" | "json" => "Leitura do arquivo", "consulta" => "Outra consulta", "parametro" => "Parâmetro", "m" | "funcao_de" => "Local, linguagem M", _ => "Dados guardados no relatório" }, "sql": sql})];
    // Etapas sobre banco: o que dobra roda lá, e o SQL aparece sem ler as linhas.
    let mut sq: Vec<Option<(String, bool)>> = vec![]; if m { let cod = passos::codigo(&d, q, usize::MAX, &c.dir, false)?; if cod.contains(".Database(") || cod.contains("Odbc.") || cod.contains("OleDb.") || cod.contains("AdoDotNet.") { sq = passos::rodar(&d, &c.dir, 60, "null", |cx, _| Ok(super::m::dobra::etapas(cx, &super::m::ler::ler(&cod)?).into_iter().map(|x| x.1).collect())).unwrap_or_default() } }
    if let Some(Some((t, _))) = sq.first() { l[0]["onde"] = json!("No banco"); l[0]["sql"] = json!(t) }
    for (i, n) in nn[1..].iter().enumerate() { let (onde, sql) = match sq.get(i + 1) { Some(Some((t, true))) => ("No banco", Some(t)), Some(Some((t, false))) => ("No banco, conferido aqui", Some(t)), _ if m => ("Local, linguagem M", None), _ => ("Local, motor rápido", None) }; l.push(json!({"etapa": n, "onde": onde, "sql": sql})) } Ok(json!({"etapas": l}))
}
/// Fontes que a consulta acessa direto, sem passar por outra consulta.
pub fn fontes_de(q: &Value) -> Vec<String> {
    let f = &q["fonte"]; let mut o = vec![]; match txt(f, "tipo") { "dados" => o.push(format!("Dados: {}", txt(f, "tabela"))), "csv" | "xlsx" | "json" => o.push(if txt(f, "caminho").is_empty() { txt(f, "arquivo") } else { txt(f, "caminho") }.to_owned()), "tabela" => o.push(format!("Dados digitados ({})", txt(q, "nome"))), _ => {} }
    for c in std::iter::once(txt(f, "codigo")).chain(lista(q, "etapas").iter().map(|e| txt(e, "codigo"))) { for (n, k) in [("File.Contents", "Arquivos lidos pelo código M"), ("Folder.", "Arquivos lidos pelo código M"), ("Web.", "Web, pelo código M"), ("OData.Feed", "Web, pelo código M"), ("Soda.Feed", "Web, pelo código M"), (".Database", "Bancos, pelo código M"), ("Odbc.", "Bancos, pelo código M"), ("OleDb.", "Bancos, pelo código M"), ("AdoDotNet.", "Bancos, pelo código M"), ("CommonDataService", "Dados, pelo código M"), ("Dados.Tabela", "Dados, pelo código M")] { if c.contains(n) && !o.iter().any(|x| x == k) { o.push(k.into()) } } } o
}
pub fn privacidade(c: &Ctx, a: &Value) -> Result<Value> {
    Loja::new(c).editar(rel(a)?, |d| {
        if let Some(b) = a["ignorar"].as_bool() { d["privacidade"]["ignorar"] = json!(b) } for (k, v) in a["niveis"].as_object().into_iter().flatten() { let v = v.as_str().unwrap_or(""); if !["nenhum", "particular", "organizacional", "publico"].contains(&v) { bail!("nível desconhecido: {v}") } d["privacidade"]["niveis"][k] = json!(v) } modelo::vira_epoca(); modelo::esquece();
        let mut fs: Vec<String> = vec![]; for q in lista(d, "consultas") { for f in fontes_de(q) { if !fs.contains(&f) { fs.push(f) } } } Ok(json!({"ignorar": d["privacidade"]["ignorar"] == true, "fontes": fs.iter().map(|f| json!({"fonte": f, "nivel": d["privacidade"]["niveis"][f].as_str().unwrap_or("nenhum")})).collect::<Vec<_>>()}))
    })
}
/// Dado particular não pode chegar a uma consulta que também acessa outra fonte por conta própria.
pub fn barreira(d: &Value, q: &Value) -> Result<(), String> {
    if d["privacidade"]["ignorar"] == true || d["privacidade"]["niveis"].is_null() { return Ok(()) } let minhas = fontes_de(q); if minhas.is_empty() { return Ok(()) }
    let mut fila = passos::citadas(d, q, usize::MAX); let mut v: Vec<String> = vec![]; while let Some(n) = fila.pop() { if v.contains(&n) { continue } let Ok(x) = modelo::consulta(d, &n) else { continue }; for f in fontes_de(x) { if !minhas.contains(&f) && d["privacidade"]["niveis"][&f] == "particular" { return Err(format!("a consulta '{}' usa '{n}', que tem dados particulares ({f}), e também acessa outra fonte. Mude os níveis de privacidade ou separe as consultas", txt(q, "nome"))) } } fila.extend(passos::citadas(d, x, usize::MAX)); v.push(n) } Ok(())
}
