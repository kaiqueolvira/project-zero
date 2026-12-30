//! Modo de armazenamento das tabelas: importar (cópia lida na atualização), direto (lê a fonte a cada consulta) e dual.
//! Também: parâmetro M ligado a uma coluna, limite de linhas do modo direto e tabelas de agregação.
use super::*;
use dax::agreg::{self, Fun};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

pub const MODOS: [&str; 3] = ["importar", "direto", "dual"];
pub const LIMITE: u64 = 1_000_000;
pub fn modo<'a>(d: &'a Value, t: &str) -> &'a str { match txt(&d["config_tabelas"][t], "modo") { "" => "importar", x => x } }
/// Último instante em que uma consulta direta foi à fonte. Quem não usa tabela direta aproveita o que ela trouxe.
static ULT: AtomicU64 = AtomicU64::new(0);
static LEITURAS: AtomicU64 = AtomicU64::new(0);
pub fn leituras() -> u64 { LEITURAS.load(Relaxed) }
/// Janela de dois segundos: os visuais da mesma página dividem uma leitura só.
fn agora() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_millis() as u64 / 2000) }
/// Parte da chave de cache de uma tabela direta. None: tabela importada.
pub fn carimbo(d: &Value, t: &str) -> Option<u64> { match modo(d, t) { "direto" => {} "dual" if d["_dual"] == true => {} _ => return None } Some(d["_direto"].as_u64().unwrap_or_else(|| ULT.load(Relaxed))) }
/// Recusa o que passa do limite e conta a leitura.
pub fn confere(d: &Value, t: &str, n: usize) -> Result<()> {
    if carimbo(d, t).is_none() { return Ok(()) } LEITURAS.fetch_add(1, Relaxed); let m = d["direto"]["limite"].as_u64().unwrap_or(LIMITE);
    if n as u64 > m { bail!("a consulta direta a '{t}' trouxe {n} linhas e passou do limite de {m}. Filtre na consulta, importe a tabela ou aumente o limite") } Ok(())
}
/// Fórmulas que o visual alcança pedem o detalhe fora das contas que o resumo sabe responder?
fn formula_pede(d: &Value, base: &str, t: &str) -> bool {
    let mut b = base.to_owned(); let mut ja = std::collections::HashSet::new(); let mut fs = String::new();
    loop { let mut mudou = false; for k in ["medidas", "funcoes"] { for (i, x) in lista(d, k).iter().enumerate() { if !ja.contains(&(k, i)) && b.contains(txt(x, "nome")) { ja.insert((k, i)); b += txt(x, "formula"); fs += txt(x, "formula"); fs.push('\n'); mudou = true } } } if !mudou { break } }
    let mut u = fs.to_lowercase().replace(['\'', ' ', '\n', '\t'], ""); let n = t.to_lowercase().replace(' ', "");
    for f in ["sum", "min", "max", "count", "average", "distinctcount", "countrows"] { for a in [format!("{f}({n}["), format!("{f}({n})")] { while let Some(i) = u.find(&a) { let z = u[i..].find(')').map_or(u.len(), |k| i + k + 1); u.replace_range(i..z, "0") } } } u.contains(&n)
}
/// Tabelas ligadas ao que vai ser calculado, seguindo medidas, colunas e tabelas calculadas.
fn usadas(d: &Value, base: String) -> Vec<String> {
    let mut b = base; let mut ja = std::collections::HashSet::new();
    loop { let mut mudou = false; for k in ["medidas", "colunas", "tabelas", "funcoes"] { for (i, x) in lista(d, k).iter().enumerate() { if !ja.contains(&(k, i)) && b.contains(txt(x, "nome")) { ja.insert((k, i)); b += txt(x, "formula"); b.push('\n'); mudou = true } } } if !mudou { break } }
    lista(d, "consultas").iter().map(|q| txt(q, "nome")).filter(|n| b.contains(n)).map(str::to_owned).collect()
}
fn valores_do(f: &Value, t: &str, c: &str) -> Option<Vec<Value>> {
    let e = |x: &Value| modelo::igual(txt(x, "tabela"), t) && modelo::igual(txt(x, "coluna"), c); if f["desligado"] == true { return None }
    if let Some(cs) = f["campos"].as_array() { let i = cs.iter().position(e)?; if f["excluir"] == true { return None } let mut o: Vec<Value> = vec![]; for v in lista(f, "valores") { if !o.contains(&v[i]) { o.push(v[i].clone()) } } return (!o.is_empty()).then_some(o) }
    if !e(f) { return None } let um = |x: &Value| match txt(x, "op") { "em" => x["valor"].as_array().filter(|l| !l.is_empty()).cloned(), "=" => Some(vec![x["valor"].clone()]), _ => None };
    match f["conds"].as_array() { Some(l) if l.len() == 1 => um(&l[0]), Some(_) => None, None => um(f) }
}
/// Ajusta o relatório para esta consulta: instante da leitura direta, dual, valores dos parâmetros ligados a colunas e tabelas só pela estrutura.
pub fn prepara(d: &mut Value, a: &Value) {
    let ligadas: Vec<(String, String, Value)> = d["config"].as_object().into_iter().flatten().flat_map(|(t, cs)| cs.as_object().into_iter().flatten().filter(|(_, x)| !txt(x, "parametro").is_empty()).map(move |(c, x)| (t.clone(), c.clone(), x.clone()))).collect();
    let direta = d["config_tabelas"].as_object().is_some_and(|o| o.values().any(|x| txt(x, "modo") == "direto")); if ligadas.is_empty() && !direta { return }
    let p = a["pagina"].as_str().and_then(|p| pag_ref(d, p).ok()).cloned().unwrap_or(Value::Null); let id = txt(a, "id"); let vis = if a["visual"].is_object() { a["visual"].clone() } else if id.is_empty() { Value::Null } else { lista(&p, "visuais").iter().find(|v| txt(v, "id") == id).cloned().unwrap_or(Value::Null) };
    let mut fs = filtros_de(d, &p, id); fs.extend(lista(a, "selecao").iter().cloned()); fs.extend(lista(&vis, "filtros").iter().cloned());
    for (t, c, x) in &ligadas {
        let nome = txt(x, "parametro"); let Some(vs) = fs.iter().rev().find_map(|f| valores_do(f, t, c)) else { continue };
        let varios = x["parametro_varios"] == true; let vs = if x["parametro_tudo"].is_null() { vs } else { vs.into_iter().filter(|v| *v != x["parametro_tudo"]).collect() };
        for q in arr(d, "consultas") { if !modelo::igual(txt(q, "nome"), nome) { continue }
            if varios { let l: Vec<String> = vs.iter().map(|v| passos::valor_parametro(&json!({"tipo_dado": q["fonte"]["tipo_dado"], "valor": v}))).collect(); q["fonte"] = json!({"tipo": "m", "codigo": format!("{{{}}}", l.join(", "))}) } else if let [v] = &vs[..] { q["fonte"]["valor"] = v.clone() } }
    }
    if !direta || !(vis.is_object() || p.is_object() || a["consulta"].is_string() || a["direto"] == true) { return }
    let mut base = if vis.is_object() { vis.to_string() } else { p.to_string() }; base += &json!(fs).to_string(); base += txt(a, "consulta"); if a["direto"] == true { base += &d["consultas"].as_array().map(|l| l.iter().map(|q| txt(q, "nome")).collect::<Vec<_>>().join(" ")).unwrap_or_default() }
    let us = usadas(d, base.clone()); if !us.iter().any(|t| modo(d, t) == "direto") { return }
    let k = agora(); ULT.fetch_max(k, Relaxed); d["_direto"] = json!(k); d["_dual"] = json!(true);
    // só a estrutura do detalhe, quando o resumo deve bastar
    if a["_casca"] == true && a["como"]["papeis"].as_array().is_none_or(|l| l.is_empty()) {
        let calc = ["tabelas", "colunas"].iter().flat_map(|k| lista(d, k)).map(|x| txt(x, "formula").to_owned() + txt(x, "tabela")).collect::<String>(); let direto = |x: &Value, t: &str| usa_coluna(x, t);
        let l: Vec<Value> = detalhes(d).into_iter().filter(|t| modo(d, t) == "direto" && !calc.contains(t.as_str()) && !formula_pede(d, &base, t) && !direto(&poços(&vis), t) && !fs.iter().any(|f| direto(f, t))).map(|t| json!(t)).collect(); if !l.is_empty() { d["_casca"] = json!(l) }
    }
}
/// Os poços do visual; os de valor somam por padrão, então não contam como pedido de linhas.
fn poços(v: &Value) -> Value { let mut v = v.clone(); let t = txt(&v, "tipo").to_owned(); if !["tabela", "matriz"].contains(&&*t) { if let Some(o) = v["campos"].as_object_mut() { for (k, l) in o.iter_mut() { if k.starts_with("valor") { for x in l.as_array_mut().into_iter().flatten() { if x.is_object() && txt(x, "op").is_empty() { x["op"] = json!("soma") } } } } } } v }
/// O visual ou filtro pede uma coluna do detalhe sem agregar: aí as linhas são necessárias.
fn usa_coluna(x: &Value, t: &str) -> bool { match x { Value::Object(o) => o.get("tabela").and_then(Value::as_str).is_some_and(|n| modelo::igual(n, t)) && o.get("coluna").and_then(Value::as_str).is_some_and(|c| !c.is_empty()) && matches!(o.get("op").and_then(Value::as_str).unwrap_or(""), "" | "nenhuma" | "=" | "em" | "primeiro" | "ultimo" | "mediana" | "desvio" | "variancia" | "relativo") || o.values().any(|v| usa_coluna(v, t)), Value::Array(l) => l.iter().any(|v| usa_coluna(v, t)), _ => false } }
fn detalhes(d: &Value) -> Vec<String> { let mut o: Vec<String> = vec![]; for x in d["config_tabelas"].as_object().into_iter().flatten().filter_map(|(_, x)| x["agregacoes"]["detalhe"].as_str()) { if !o.iter().any(|y| y == x) { o.push(x.into()) } } o }
pub fn casca(d: &Value, t: &str) -> bool { lista(d, "_casca").iter().any(|x| x == t) }

// ---------- agregações ----------
/// Lê as agregações do relatório para dentro do modelo. O que não vale mais fica de fora e vira aviso.
pub fn agregs(d: &Value, m: &Modelo) -> (Vec<agreg::Agreg>, Vec<(String, String)>) {
    let (mut o, mut er) = (vec![], vec![]);
    for (n, x) in d["config_tabelas"].as_object().into_iter().flatten() { let g = &x["agregacoes"]; if !g.is_object() { continue } match confere_agreg(d, m, n, g) { Ok(a) => o.push(a), Err(e) => er.push((format!("agregação {n}"), format!("{e:#}"))) } }
    o.sort_by_key(|a| (std::cmp::Reverse(a.prec), m.tabs[a.tab].n)); (o, er)
}
fn confere_agreg(d: &Value, m: &Modelo, n: &str, g: &Value) -> Result<agreg::Agreg> {
    let ti = |n: &str| m.tab(n).ok_or_else(|| anyhow!("tabela não encontrada: {n}")); let (tab, det) = (ti(n)?, ti(txt(g, "detalhe"))?); let dn = &m.tabs[det].nome; if tab == det { bail!("a tabela de resumo e a detalhada precisam ser diferentes") }
    if modo(d, dn) != "direto" { bail!("a tabela detalhada '{dn}' precisa estar no modo direto") }
    let cfg = |t: &str| &d["config_tabelas"][t]["agregacoes"]; if cfg(dn).is_object() { bail!("'{dn}' já é um resumo; não dá para encadear três tabelas") }
    if d["config_tabelas"].as_object().into_iter().flatten().any(|(_, x)| x["agregacoes"]["detalhe"].as_str().is_some_and(|y| modelo::igual(y, n))) { bail!("'{n}' já é a tabela detalhada de outro resumo; não dá para encadear três tabelas") }
    let mut itens: Vec<agreg::Item> = vec![];
    for i in lista(g, "itens") {
        let col = m.campo(n, txt(i, "coluna"))?.1; let fun = Fun::de(txt(i, "funcao")).ok_or_else(|| anyhow!("resumo desconhecido: {}. Use agrupar, soma, minimo, maximo, contagem ou linhas", txt(i, "funcao")))?; let org = if fun == Fun::Linhas { None } else { Some(m.campo(if txt(i, "de_tabela").is_empty() { dn } else { txt(i, "de_tabela") }, txt(i, "de_coluna"))?) };
        let c = &m.tabs[tab].cols[col]; let nome = |c: &modelo::Coluna, t: &str| format!("{t}[{}]", c.nome);
        if itens.iter().any(|x| x.col == col) { bail!("a coluna {} aparece duas vezes", nome(c, n)) } if itens.iter().any(|x| x.fun == fun && x.org == org) { bail!("o mesmo resumo da mesma coluna aparece duas vezes") }
        if let Some(q) = org { let k = &m.tabs[q.0].cols[q.1]; if fun != Fun::Grupo && q.0 != det { bail!("só o agrupamento pode vir de outra tabela que não '{dn}'") }
            let num = |c: &modelo::Coluna| if c.numerica() { "número".to_owned() } else if c.e_data() { "data".into() } else { c.tipo.clone() }; if matches!(fun, Fun::Conta) { if !c.numerica() { bail!("{} guarda contagem e precisa ser número", nome(c, n)) } } else if num(c) != num(k) && c.dict.len() > 1 && k.dict.len() > 1 { bail!("{} é {} e {} é {}; os tipos precisam ser iguais", nome(c, n), num(c), nome(k, &m.tabs[q.0].nome), num(k)) }
        } else if !c.numerica() { bail!("{} guarda contagem e precisa ser número", nome(c, n)) }
        itens.push(agreg::Item { col, fun, org })
    }
    if !itens.iter().any(|i| i.fun != Fun::Grupo) { bail!("escolha pelo menos uma coluna com soma, mínimo, máximo ou contagem") }
    Ok(agreg::Agreg { tab, det, prec: g["precedencia"].as_i64().unwrap_or(0), itens })
}
fn cfg<'a>(d: &'a mut Value, t: &str) -> &'a mut Value { if !d["config_tabelas"].is_object() { d["config_tabelas"] = json!({}) } let x = &mut d["config_tabelas"][t]; if !x.is_object() { *x = json!({}) } x }
/// Cada coluna do resumo diz de onde veio; é o que INFO.ALTERNATEOFDEFINITIONS e o TMDL leem.
fn espelha(d: &mut Value, t: &str) {
    let g = d["config_tabelas"][t]["agregacoes"].clone(); if let Some(o) = d["config"][t].as_object_mut() { for x in o.values_mut() { if let Some(x) = x.as_object_mut() { x.remove("alternativa"); } } }
    for i in lista(&g, "itens") { let linhas = txt(i, "funcao") == "linhas"; let a = if linhas { json!({"tabela": g["detalhe"], "coluna": "", "resumo": "contagem"}) } else { json!({"tabela": i["de_tabela"], "coluna": i["de_coluna"], "resumo": i["funcao"]}) }; if !d["config"].is_object() { d["config"] = json!({}) } if !d["config"][t].is_object() { d["config"][t] = json!({}) } let x = &mut d["config"][t][txt(i, "coluna")]; if !x.is_object() { *x = json!({}) } x["alternativa"] = a }
}
fn nome_certo(d: &Value, t: &str) -> Result<String> { Ok(txt(modelo::consulta(d, t).map_err(|_| anyhow!("só uma tabela que vem de consulta pode mudar aqui: {t}"))?, "nome").into()) }
/// A consulta, ou uma de que ela depende, vai a uma fonte de fora que pode ser lida de novo?
fn relê(d: &Value, q: &Value, p: usize) -> bool { let f = &q["fonte"]; txt(f, "tipo") == "dados" || editor::fontes_de(q).iter().any(|x| x.contains("pelo código M")) || p < 20 && passos::citadas(d, q, usize::MAX).iter().any(|n| modelo::consulta(d, n).is_ok_and(|x| relê(d, x, p + 1))) }
/// Origem usada para saber se uma relação cruza fontes diferentes.
pub fn grupo(d: &Value, t: &str) -> String { match modo(d, t) { "importar" => String::new(), "dual" => "*".into(), _ => { fn go(d: &Value, q: &Value, p: usize, o: &mut Vec<String>) { o.extend(editor::fontes_de(q)); if p < 20 { for n in passos::citadas(d, q, usize::MAX) { if let Ok(x) = modelo::consulta(d, &n) { if txt(&x["fonte"], "tipo") != "parametro" { go(d, x, p + 1, o) } } } } } let mut o = vec![]; if let Ok(q) = modelo::consulta(d, t) { go(d, q, 0, &mut o) } o.sort(); o.dedup(); format!("d:{}", o.join("|")) } } }
/// Relação entre fontes diferentes não garante o lado um: não cria linha em branco e RELATED não atravessa.
pub fn limitada(d: &Value, de: &str, para: &str) -> bool { let (a, b) = (grupo(d, de), grupo(d, para)); a != "*" && b != "*" && a != b }

pub fn modo_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let novo = s(a, "modo")?; if !MODOS.contains(&novo) { bail!("modo desconhecido: {novo}. Use importar, direto ou dual") }
    Loja::new(c).editar(rel(a)?, |d| {
        let mut o = vec![]; for t in lista(a, "tabelas").iter().filter_map(Value::as_str) {
            let t = nome_certo(d, t)?; if novo != "importar" && !relê(d, modelo::consulta(d, &t)?, 0) { bail!("'{t}' veio de uma cópia guardada no relatório; o modo direto precisa de uma consulta que vá à fonte, como banco, Dados, pasta ou arquivo lido pelo código M") }
            if novo == "direto" { if d["config_tabelas"][&t]["incremental"].is_object() { bail!("'{t}' usa atualização incremental; desligue antes, ou use a opção de dados em tempo real dela") } if d["config_tabelas"][&t]["agregacoes"].is_object() { bail!("'{t}' é uma tabela de resumo e precisa ficar importada") } }
            if novo != "direto" && detalhes(d).contains(&t) { bail!("'{t}' é a tabela detalhada de um resumo e precisa continuar no modo direto") }
            let x = cfg(d, &t); if novo == "importar" { if let Some(o) = x.as_object_mut() { o.remove("modo"); } } else { x["modo"] = json!(novo) } o.push(t)
        } if o.is_empty() { bail!("escolha uma tabela") }
        if novo == "importar" { modelo::vira_epoca() } let m = modelo::carregar(d, &c.dir)?; for t in &o { if m.tab(t).is_none() { bail!("{}", m.erros.iter().map(|e| txt(e, "erro")).collect::<Vec<_>>().join("; ")) } } Ok(json!({"modo": novo, "tabelas": o, "limitadas": m.rels.iter().filter(|r| r.limitada).map(|r| &r.id).collect::<Vec<_>>()}))
    })
}
pub fn opcoes(c: &Ctx, a: &Value) -> Result<Value> {
    Loja::new(c).editar(rel(a)?, |d| {
        if !a["limite"].is_null() { let n = a["limite"].as_u64().filter(|n| *n > 0).ok_or_else(|| anyhow!("o limite precisa ser um número a partir de 1"))?; if !d["direto"].is_object() { d["direto"] = json!({}) } d["direto"]["limite"] = json!(n) }
        if let Some(v) = a["filtro_valor"].as_str() { if !["automatico", "independente", "combinado"].contains(&v) { bail!("filtro de valor: use automatico, independente ou combinado") } d["filtro_valor"] = json!(v) }
        Ok(json!({"limite": d["direto"]["limite"].as_u64().unwrap_or(LIMITE), "filtro_valor": d["filtro_valor"].as_str().unwrap_or("automatico")}))
    })
}
pub fn parametro_coluna(c: &Ctx, a: &Value) -> Result<Value> {
    let (t, k, p) = (s(a, "tabela")?, s(a, "coluna")?, txt(a, "parametro"));
    Loja::new(c).editar(rel(a)?, |d| {
        let m = modelo::carregar(d, &c.dir)?; let (i, j) = m.campo(t, k)?; let (t, k) = (m.tabs[i].nome.clone(), m.tabs[i].cols[j].nome.clone());
        if !p.is_empty() {
            let q = modelo::consulta(d, p)?; if txt(&q["fonte"], "tipo") != "parametro" { bail!("'{p}' não é um parâmetro") }
            let us: Vec<&Value> = lista(d, "consultas").iter().filter(|q| passos::parametros_usados(d, q).iter().any(|x| modelo::igual(x, p))).collect(); if us.is_empty() { bail!("nenhuma consulta usa o parâmetro '{p}'") } if us.iter().any(|q| txt(q, "nome") == t) { bail!("a coluna precisa ser de uma tabela que não usa o parâmetro") }
            if let Some(q) = us.iter().find(|q| q["carregar"] != false && modo(d, txt(q, "nome")) == "importar") { bail!("a tabela '{}' usa o parâmetro e precisa estar no modo direto", txt(q, "nome")) }
            for (tt, cs) in d["config"].as_object().into_iter().flatten() { for (cc, x) in cs.as_object().into_iter().flatten() { if modelo::igual(txt(x, "parametro"), p) && (tt != &t || cc != &k) { bail!("o parâmetro '{p}' já está ligado a {tt}[{cc}]") } } }
        }
        if !d["config"].is_object() { d["config"] = json!({}) } if !d["config"][&t].is_object() { d["config"][&t] = json!({}) } let x = &mut d["config"][&t][&k]; if !x.is_object() { *x = json!({}) } let o = x.as_object_mut().unwrap(); for k in ["parametro", "parametro_varios", "parametro_tudo"] { o.remove(k); }
        if !p.is_empty() { o.insert("parametro".into(), json!(p)); if a["varios"] == true { o.insert("parametro_varios".into(), json!(true)); } if !a["tudo"].is_null() && a["tudo"] != "" { o.insert("parametro_tudo".into(), a["tudo"].clone()); } } Ok(json!({"tabela": t, "coluna": k, "parametro": p}))
    })
}
pub fn agregacoes_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    Loja::new(c).editar(rel(a)?, |d| {
        let t = nome_certo(d, s(a, "tabela")?)?; if a["excluir"] == true { if let Some(o) = cfg(d, &t).as_object_mut() { o.remove("agregacoes"); } espelha(d, &t); return Ok(json!({"ok": true})) }
        let det = nome_certo(d, s(a, "detalhe")?)?; if modo(d, &t) == "direto" { bail!("a tabela de resumo precisa estar no modo importar") }
        let g = json!({"detalhe": det, "precedencia": a["precedencia"].as_i64().unwrap_or(0), "itens": lista(a, "itens").iter().map(|i| { let mut o = json!({"coluna": i["coluna"], "funcao": i["funcao"]}); if txt(i, "funcao") != "linhas" { o["de_tabela"] = json!(if txt(i, "de_tabela").is_empty() { &det } else { txt(i, "de_tabela") }); o["de_coluna"] = i["de_coluna"].clone() } o }).collect::<Vec<_>>()});
        cfg(d, &t)["agregacoes"] = Value::Null; let m = modelo::carregar(d, &c.dir)?; if let Some(e) = m.erros.first().filter(|_| m.tab(&t).is_none() || m.tab(&det).is_none()) { bail!("{}", txt(e, "erro")) } confere_agreg(d, &m, &t, &g)?; let x = cfg(d, &t); x["agregacoes"] = g.clone(); x["oculta"] = json!(true); espelha(d, &t); Ok(g)
    })
}
/// Cria a tabela de resumo a partir do que os visuais do relatório pedem ao detalhe.
pub fn agregacoes_auto(c: &Ctx, a: &Value) -> Result<Value> { Loja::new(c).editar(rel(a)?, |d| { let t = nome_certo(d, s(a, "tabela")?)?; auto(d, &c.dir, &t) }) }
/// Refaz os resumos automáticos na atualização: o uso pode ter mudado.
pub fn renova(d: &mut Value, dir: &std::path::Path) -> Vec<Value> { let l: Vec<String> = d["config_tabelas"].as_object().into_iter().flatten().filter(|(_, x)| x["agregacoes"]["auto"] == true).filter_map(|(_, x)| x["agregacoes"]["detalhe"].as_str().map(str::to_owned)).collect(); l.into_iter().filter_map(|t| auto(d, dir, &t).err().map(|e| json!({"onde": format!("resumo de {t}"), "erro": format!("{e:#}")}))).collect() }
fn auto(d: &mut Value, dir: &std::path::Path, t: &str) -> Result<Value> {
    if modo(d, t) != "direto" { bail!("'{t}' precisa estar no modo direto") } let m = modelo::carregar(d, dir)?; let i = m.tab(t).ok_or_else(|| anyhow!("tabela não encontrada: {t}"))?; let tab = &m.tabs[i]; let real = |n: &str| tab.col(n).filter(|&k| tab.cols[k].auto_de.is_none() && !tab.cols[k].calc).map(|k| tab.cols[k].nome.clone());
    let (mut ks, mut vs): (Vec<String>, Vec<(String, &str)>) = (vec![], vec![]); let poe = |l: &mut Vec<String>, x: String| if !l.contains(&x) { l.push(x) };
    for r in lista(d, "relacoes") { if modelo::igual(txt(&r["de"], "tabela"), t) { if let Some(k) = real(txt(&r["de"], "coluna")) { poe(&mut ks, k) } } }
    fn campos(x: &Value, t: &str, o: &mut Vec<(String, String)>, fms: &mut Vec<String>) { match x { Value::Object(q) => { if q.get("tabela").and_then(Value::as_str).is_some_and(|n| modelo::igual(n, t)) { if let Some(c) = q.get("coluna").and_then(Value::as_str) { o.push((c.into(), q.get("op").and_then(Value::as_str).unwrap_or("").into())) } } if let Some(m) = q.get("medida").and_then(Value::as_str) { fms.push(m.into()) } for v in q.values() { campos(v, t, o, fms) } } Value::Array(l) => for v in l { campos(v, t, o, fms) }, _ => {} } }
    let (mut cs, mut ms) = (vec![], vec![]); campos(&d["paginas"], t, &mut cs, &mut ms); campos(&d["filtros"], t, &mut cs, &mut ms); const FS: [(&str, &str); 4] = [("soma", "SUM"), ("minimo", "MIN"), ("maximo", "MAX"), ("contagem", "COUNT")];
    let mut mais = |c: &str, f: &str| { if let Some(k) = real(c) { for g in match f { "media" => vec!["soma", "contagem"], x => FS.iter().filter(|y| y.0 == x).map(|y| y.0).collect() } { if !vs.iter().any(|v| v.0 == k && v.1 == g) { vs.push((k.clone(), g)) } } } };
    for (c, f) in &cs { if f.is_empty() || f == "nenhuma" || !["soma", "media", "minimo", "maximo", "contagem", "linhas"].contains(&&**f) { if let Some(k) = real(c) { if !tab.cols[tab.col(&k).unwrap_or(0)].numerica() { poe(&mut ks, k) } else { mais(&k, "soma") } } } else { mais(c, f) } }
    // fórmulas usadas, com as medidas citadas dentro delas
    let mut n = 0; while n < ms.len() { let f = lista(d, "medidas").iter().find(|m| modelo::igual(txt(m, "nome"), &ms[n])).map(|m| txt(m, "formula").to_owned()).unwrap_or_default(); n += 1; let u: String = f.chars().filter(|c| *c != '\'').collect(); for m in lista(d, "medidas") { let k = txt(m, "nome"); if u.contains(&format!("[{k}]")) && !ms.iter().any(|x| modelo::igual(x, k)) { ms.push(k.into()) } }
        for k in &tab.cols { let r = format!("{}[{}]", tab.nome, k.nome).to_lowercase(); let ul = u.to_lowercase().replace(' ', ""); let r = r.replace(' ', ""); for (g, q) in FS.iter().chain([&("media", "AVERAGE")]) { if ul.contains(&format!("{}({r})", q.to_lowercase())) { mais(&k.nome, g) } } } }
    if ks.is_empty() { bail!("nenhum visual agrupa '{t}' e não há relação saindo dela; não há o que resumir") }
    let nome = d["config_tabelas"].as_object().into_iter().flatten().find(|(_, x)| x["agregacoes"]["auto"] == true && x["agregacoes"]["detalhe"] == t).map(|(n, _)| n.clone()).unwrap_or_else(|| nome_livre(d, &format!("Resumo de {t}")));
    let mut ag: Vec<Value> = vs.iter().map(|(c, f)| json!({"novo": format!("{c} ({f})"), "op": f, "coluna": c})).collect(); ag.push(json!({"novo": "Linhas", "op": "linhas"}));
    let mut it: Vec<Value> = ks.iter().map(|k| json!({"coluna": k, "funcao": "agrupar", "de_tabela": t, "de_coluna": k})).collect(); it.extend(vs.iter().map(|(c, f)| json!({"coluna": format!("{c} ({f})"), "funcao": f, "de_tabela": t, "de_coluna": c}))); it.push(json!({"coluna": "Linhas", "funcao": "linhas"}));
    let q = json!({"nome": nome, "fonte": {"tipo": "consulta", "nome": t}, "etapas": [{"tipo": "agrupar", "chaves": ks, "agregacoes": ag}], "descricao": "Resumo criado a partir do uso dos visuais"}); let l = arr(d, "consultas"); match l.iter().position(|x| x["nome"] == json!(nome)) { Some(i) => l[i] = q, None => l.push(q) }
    let g = json!({"detalhe": t, "precedencia": 0, "auto": true, "itens": it}); let m = modelo::carregar(d, dir)?; confere_agreg(d, &m, &nome, &g)?; let x = cfg(d, &nome); x["agregacoes"] = g; x["oculta"] = json!(true); espelha(d, &nome); let linhas = m.tab(&nome).map_or(0, |i| m.tabs[i].n);
    Ok(json!({"tabela": nome, "agrupa": ks, "resume": vs.iter().map(|(c, f)| format!("{f} de {c}")).collect::<Vec<_>>(), "linhas": linhas, "detalhe": tab.n}))
}
