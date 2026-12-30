//! Listas: valores das colunas. Conferência, conversão, texto mostrado, filtros e ordem.
use crate::{base::*, listas_formulas::*};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::Ctx;

pub(crate) const OPS: &[&str] = &["igual", "diferente", "contem", "nao_contem", "comeca", "maior", "menor", "maior_igual", "menor_igual", "um_de", "vazio", "preenchido"];
/// Colunas que nunca recebem valor digitado.
pub(crate) fn so_leitura(k: &Value) -> bool { ["calculada", "curtidas", "derivada", "sistema"].contains(&txt(k, "tipo")) }
/// Colunas que toda lista tem sem criar: servem para mostrar, filtrar, ordenar e agrupar.
const SISTEMA: &[(&str, &str, &str)] = &[("s_criado", "Criado em", "datahora"), ("s_alterado", "Modificado em", "datahora"), ("s_autor", "Criado por", "pessoa"), ("s_editor", "Modificado por", "pessoa"), ("s_anexos", "Anexos", "numero"), ("s_comentarios", "Comentários", "numero"), ("s_tipo", "Tipo de conteúdo", "texto"), ("s_versao", "Versão", "numero"), ("s_id", "Número", "numero")];
/// Colunas da lista, as que vêm da lista procurada e as do sistema.
pub(crate) fn todas(v: &Value, l: &Value) -> Vec<Value> {
    let mut o: Vec<Value> = vec![]; for k in linhas(l, "colunas") { o.push(k.clone()); if k["tipo"] == "procura" { if let Ok(m) = ver(v, "listas", txt(k, "lista")) { for e in linhas(k, "extras").iter().filter_map(Value::as_str) { if let Ok(q) = ver(m, "colunas", e) { o.push(json!({"id":format!("{}.{e}", txt(k, "id")),"nome":format!("{}: {}", txt(k, "nome"), txt(q, "nome")),"tipo":"derivada","mae":k["id"],"col":e,"como":q["tipo"],"formatos":[]})) } } } } }
    o.extend(SISTEMA.iter().map(|(i, n, c)| json!({"id":i,"nome":n,"tipo":"sistema","como":c,"formatos":[]}))); o
}
fn mostrada(m: &Value, k: &Value) -> Option<Value> { let c = linhas(m, "colunas"); c.iter().find(|x| x["id"] == k["campo"]).or(c.first()).cloned() }
/// Valor de uma coluna para um item, inclusive as do sistema e as trazidas de outra lista.
pub(crate) fn valor(v: &Value, l: &Value, x: &Value, k: &Value) -> Value {
    match txt(k, "tipo") {
        "calculada" => calculado(v, l, x, k), "curtidas" => json!(linhas(x, "curtidas").len()),
        "sistema" => match txt(k, "id") { "s_criado" => json!(txt(x, "criado").get(..16).unwrap_or("")), "s_alterado" => json!(txt(x, "alterado").get(..16).unwrap_or("")), "s_autor" => x["autor"].clone(), "s_editor" => x["editor"].clone(), "s_anexos" => json!(linhas(x, "anexos").len()), "s_comentarios" => json!(linhas(x, "comentarios").len()), "s_tipo" => json!(if sim(x, "pasta") { "Pasta" } else { ver(l, "tipos", txt(x, "tipo")).map(|t| txt(t, "nome")).unwrap_or("Item") }), "s_versao" => json!(x["versao"].as_u64().unwrap_or(1)), _ => x["num"].clone() },
        "derivada" => { let Ok(mae) = ver(l, "colunas", txt(k, "mae")) else { return Value::Null }; let Ok(m) = ver(v, "listas", txt(mae, "lista")) else { return Value::Null }; let Ok(q) = ver(m, "colunas", txt(k, "col")) else { return Value::Null }; let z = &x["vals"][txt(k, "mae")]; let ids: Vec<&str> = z.as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_else(|| z.as_str().into_iter().collect()); let r: Vec<Value> = ids.iter().filter_map(|i| ver(v, "itens", i).ok()).map(|i| valor(v, m, i, q)).collect(); if r.len() == 1 && !["link", "imagem", "procura", "local"].contains(&txt(q, "tipo")) { r[0].clone() } else if r.is_empty() { Value::Null } else { json!(r.iter().map(|z| mostra(v, q, z)).filter(|t| !t.is_empty()).collect::<Vec<_>>().join("; ")) } }
        _ => x["vals"][txt(k, "id")].clone(),
    }
}
fn calculado(v: &Value, l: &Value, x: &Value, k: &Value) -> Value {
    let r = calc(v, l, x, txt(k, "formula"), 0).and_then(|r| Ok(match txt(k, "resultado") { _ if r.is_null() => r, "numero" | "moeda" => json!(fnum(&r)?), "simnao" => json!(fbool(&r)), "data" => { let t = r.as_str().unwrap_or(""); json!(data_livre(t).ok_or_else(|| anyhow!("não é data"))?.to_string()) } "texto" if !r.is_string() => json!(mostra(v, &json!({"tipo":"texto"}), &r)), _ => r })); r.unwrap_or_else(|e| json!(format!("#ERRO: {e}")))
}
/// Confere e converte um valor para o tipo da coluna. Vazio vira null.
pub(crate) fn normal(c: &Ctx, v: &Value, k: &Value, x: &Value) -> Result<Value> {
    if x.is_null() || x.as_str().is_some_and(|t| t.trim().is_empty()) || x.as_array().is_some_and(Vec::is_empty) { return Ok(Value::Null) }
    let nome = txt(k, "nome"); let ruim = || anyhow!("valor inválido em '{nome}': {x}"); let texto_ = || match x { Value::String(t) => Ok(t.trim().to_owned()), Value::Number(n) => Ok(n.to_string().replace('.', ",")), Value::Bool(b) => Ok(if *b { "Sim".into() } else { "Não".into() }), _ => Err(ruim()) };
    let varios = || -> Result<Vec<String>> { Ok(match x { Value::Array(l) => l.iter().map(|t| t.as_str().map(|t| t.trim().to_owned()).ok_or_else(ruim)).collect::<Result<_>>()?, _ => texto_()?.split(';').map(|t| t.trim().to_owned()).collect::<Vec<_>>() }.into_iter().filter(|t| !t.is_empty()).fold(vec![], |mut o, t| { if !o.contains(&t) { o.push(t) } o })) };
    let op = |t: &str| linhas(k, "opcoes").iter().find(|o| plano(txt(o, "v")) == plano(t.trim())).map(|o| o["v"].clone()).or_else(|| sim(k, "livre").then(|| json!(t.trim()))).ok_or_else(|| anyhow!("'{t}' não é opção de '{nome}'. Opções: {}", linhas(k, "opcoes").iter().map(|o| txt(o, "v")).collect::<Vec<_>>().join(", ")));
    let proc_ = |t: &str| -> Result<Value> { let o = ver(v, "listas", txt(k, "lista"))?; let p = mostrada(o, k).unwrap_or_default(); linhas(v, "itens").iter().find(|i| i["lista"] == o["id"] && !sim(i, "pasta") && (i["id"] == t || plano(&mostra(v, &p, &valor(v, o, i, &p))) == plano(t))).map(|i| i["id"].clone()).ok_or_else(|| anyhow!("'{t}' não existe em {}", txt(o, "nome"))) };
    Ok(match txt(k, "tipo") {
        "texto" => { let t = texto_()?; let m = k["limite"].as_u64().unwrap_or(255).clamp(1, 255) as usize; if t.chars().count() > m { bail!("'{nome}' aceita até {m} letras") } json!(t) } "texto_longo" if sim(k, "rico") => { let h = sanear(&texto_()?); if texto(&h).trim().is_empty() && !h.contains("<img") { Value::Null } else { json!(h) } } "texto_longo" => json!(texto_()?),
        "pessoa" if sim(k, "varias") => json!(varios()?), "pessoa" => match x { Value::Array(l) => json!(l[0].as_str().ok_or_else(ruim)?.trim()), _ => json!(texto_()?) }, "escolha" => op(&texto_()?)?, "multipla" => json!(varios()?.iter().map(|t| op(t)).collect::<Result<Vec<_>>>()?),
        "termos" => { let ts = linhas(v, "termos").iter().find(|t| t["id"] == k["conjunto"]).map(|t| linhas(t, "termos").to_vec()).unwrap_or_default(); let um = |t: &str| ts.iter().find(|z| { let z = z.as_str().unwrap_or(""); plano(z) == plano(t) || plano(z.rsplit(" › ").next().unwrap_or(z)) == plano(t) }).cloned().ok_or_else(|| anyhow!("'{t}' não é um termo de '{nome}'")); let l = varios()?.iter().map(|t| um(t)).collect::<Result<Vec<_>>>()?; if sim(k, "varias") { json!(l) } else { l[0].clone() } }
        t @ ("numero" | "moeda" | "avaliacao") => { let n = x.as_f64().or_else(|| numero(x.as_str()?)).ok_or_else(ruim)?; if t == "avaliacao" && !(0. ..=5.).contains(&n) { bail!("a avaliação vai de 0 a 5") } if let Some(m) = k["min"].as_f64().filter(|m| n < *m) { bail!("'{nome}' não pode ser menor que {m}") } if let Some(m) = k["max"].as_f64().filter(|m| n > *m) { bail!("'{nome}' não pode ser maior que {m}") } json!(if t == "avaliacao" { n.round() } else { n }) }
        "data" => json!(data_livre(&texto_()?).ok_or_else(ruim)?.to_string()), "datahora" => { let t = texto_()?; let hm = |t: &str| t.get(10..).map(str::trim).and_then(|h| chrono::NaiveTime::parse_from_str(h, "%H:%M").ok()).unwrap_or_default(); json!(datahora(&t).ok().or_else(|| data_livre(&t).map(|d| d.and_time(hm(&t)))).ok_or_else(ruim)?.format("%Y-%m-%dT%H:%M").to_string()) }
        "simnao" => match x { Value::Bool(b) => json!(b), _ => match plano(&texto_()?).as_str() { "sim" | "true" | "1" | "verdadeiro" | "yes" => json!(true), "nao" | "false" | "0" | "falso" | "no" => json!(false), _ => return Err(ruim()) } },
        "link" => { let (u, t) = if x.is_object() { (txt(x, "url").trim().to_owned(), txt(x, "texto").to_owned()) } else { (texto_()?, String::new()) }; if u.is_empty() { return Ok(Value::Null) } if !["http://", "https://", "mailto:"].iter().any(|p| u.to_lowercase().starts_with(p)) { bail!("o link precisa começar com http(s):// ou mailto:") } json!({"url":u,"texto":t}) }
        "local" => crate::listas_mais::lugar(nome, x)?,
        "imagem" => { let i = texto_()?; if !tipo(&i).starts_with("image/") { bail!("envie uma imagem") } anexo(c, &i)?; json!(i) }
        "procura" if sim(k, "varias") => { let mut o: Vec<Value> = vec![]; for t in varios()? { let i = proc_(&t)?; if !o.contains(&i) { o.push(i) } } json!(o) } "procura" => proc_(match x { Value::Array(l) => l[0].as_str().ok_or_else(ruim)?.to_owned(), _ => texto_()? }.as_str())?,
        _ => bail!("'{nome}' é preenchida sozinha e não recebe valor"),
    })
}
pub(crate) const MOEDAS: &[(&str, &str)] = &[("BRL", "R$"), ("USD", "US$"), ("EUR", "€"), ("GBP", "£"), ("JPY", "¥"), ("ARS", "AR$"), ("CLP", "CLP$"), ("PYG", "₲"), ("UYU", "UYU$"), ("MXN", "MX$"), ("CAD", "CA$"), ("CHF", "CHF"), ("CNY", "CN¥"), ("INR", "₹")];
/// Valor como texto, para busca, filtro, CSV e IA.
pub(crate) fn mostra(v: &Value, k: &Value, x: &Value) -> String {
    let tp = match txt(k, "tipo") { "derivada" | "sistema" => txt(k, "como"), "calculada" => match txt(k, "resultado") { "" => "texto", r => r }, t => t };
    let um = |i: &Value| linhas(v, "itens").iter().find(|z| z["id"] == *i).and_then(|i| { let l = ver(v, "listas", txt(i, "lista")).ok()?; let q = mostrada(l, k)?; if q["tipo"] == "procura" { return Some(String::new()) } Some(mostra(v, &q, &valor(v, l, i, &q))) }).unwrap_or_default();
    match (tp, x) { (_, Value::Null) => String::new(), ("local", Value::Object(_)) => crate::listas_mais::lugar_txt(x), ("link", Value::Object(_)) => if txt(x, "texto").is_empty() { txt(x, "url").into() } else { txt(x, "texto").into() }, ("procura", Value::Array(l)) => l.iter().map(um).collect::<Vec<_>>().join("; "), ("procura", _) if k["tipo"] == "procura" => um(x), ("texto_longo", Value::String(t)) if sim(k, "rico") => texto(t), ("texto_longo", Value::String(t)) if t.starts_with('<') && k["tipo"] == "derivada" => texto(t),
        (_, Value::String(t)) => t.clone(), (_, Value::Bool(b)) => if *b { "Sim".into() } else { "Não".into() }, (_, Value::Array(l)) => l.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("; "),
        (_, Value::Number(n)) => { let mut f = n.as_f64().unwrap_or(0.); let pc = sim(k, "porcento"); if pc { f *= 100. } let t = match k["casas"].as_u64() { Some(c) => format!("{f:.*}", c.min(8) as usize), None if tp == "moeda" => format!("{f:.2}"), None => format!("{}", (f * 1e9).round() / 1e9) }.replace('.', ","); if pc { t + "%" } else { t } } _ => String::new() }
}
fn relativa(t: &str) -> Option<String> { let r = plano(t.trim()); let n = r.strip_prefix("[hoje]").or_else(|| r.strip_prefix("hoje"))?.replace(' ', ""); let n: i64 = if n.is_empty() { 0 } else { n.parse().ok().filter(|n: &i64| n.abs() < 1_000_000)? }; Some((hoje() + chrono::Duration::days(n)).to_string()) }
pub(crate) fn bate(v: &Value, k: &Value, x: &Value, op: &str, alvo: &str) -> bool {
    use std::cmp::Ordering::*; let vazio = x.is_null() || x == "" || (x == false && op == "vazio"); if op == "vazio" { return vazio } if op == "preenchido" { return !vazio }
    if op == "um_de" { return alvo.split('|').any(|a| if a.is_empty() { vazio } else { bate(v, k, x, "igual", a) }) } match op { "diferente" => return !bate(v, k, x, "igual", alvo), "nao_contem" => return !bate(v, k, x, "contem", alvo), "maior_igual" => return !vazio && !bate(v, k, x, "menor", alvo), "menor_igual" => return !vazio && !bate(v, k, x, "maior", alvo), _ => {} }
    let tp = match txt(k, "tipo") { "derivada" | "sistema" => txt(k, "como"), "calculada" => txt(k, "resultado"), t => t }; let t = mostra(v, k, x); let me = plano(alvo.trim()) == "[eu]"; let alvo = if me { eu(v) } else { relativa(alvo).unwrap_or_else(|| if ["data", "datahora"].contains(&tp) { data_livre(alvo).map_or(alvo.to_owned(), |d| if alvo.trim().len() > 10 { datahora(alvo).map_or(d.to_string(), |d| d.format("%Y-%m-%dT%H:%M").to_string()) } else { d.to_string() }) } else { alvo.to_owned() }) };
    if me && tp == "pessoa" && ["igual", "contem"].contains(&op) && t.split("; ").any(|g| crate::listas_mais::no_grupo(v, g, &alvo)) { return true }
    let t = if tp == "datahora" && alvo.len() == 10 { t.get(..10).unwrap_or("").to_owned() } else { t }; let ord = match (x.as_f64(), numero(&alvo)) { (Some(a), Some(b)) => a.partial_cmp(&b), _ if vazio => None, _ => Some(plano(&t).cmp(&plano(&alvo))) };
    match op { "contem" => plano(&t).contains(&plano(&alvo)), "comeca" => plano(&t).starts_with(&plano(&alvo)), "igual" => ord == Some(Equal) || x.is_array() && t.split("; ").any(|z| plano(z) == plano(&alvo)) || ((x == false || x.is_null() && tp == "simnao") && plano(&alvo) == "nao"), "maior" => ord == Some(Greater), "menor" => ord == Some(Less), _ => false }
}
/// Põe no item os valores das colunas calculadas, trazidas e do sistema, e o texto das procuras.
pub(crate) fn completar(v: &Value, l: &Value, x: &Value) -> Value {
    let mut y = x.clone(); y["txt"] = json!({}); for k in todas(v, l) { let i = txt(&k, "id"); let t = txt(&k, "tipo"); if ["calculada", "derivada", "sistema", "curtidas"].contains(&t) { y["vals"][i] = valor(v, l, x, &k) } if t == "procura" { let z = &x["vals"][i]; if !z.is_null() { y["txt"][i] = json!(mostra(v, &k, z)) } } } y
}
/// Uma condição só ou um grupo dela; 'e' exige todas, 'ou' basta uma.
pub(crate) fn passa(v: &Value, cs: &[Value], x: &Value, fs: &[Value], ou: bool) -> bool { let um = |f: &Value| cs.iter().find(|k| k["id"] == f["col"]).is_none_or(|k| bate(v, k, &x["vals"][txt(k, "id")], txt(f, "op"), &valor_txt(&f["valor"]))); if fs.is_empty() { true } else if ou { fs.iter().any(um) } else { fs.iter().all(um) } }
pub(crate) fn valor_txt(x: &Value) -> String { match x { Value::String(t) => t.clone(), Value::Bool(b) => if *b { "Sim".into() } else { "Não".into() }, Value::Number(n) => n.to_string().replace('.', ","), Value::Array(l) => l.iter().map(valor_txt).collect::<Vec<_>>().join("|"), _ => String::new() } }
/// Limites para quem não manda na lista: quem mexe e quem vê cada item.
pub(crate) fn pode_mexer(v: &Value, l: &Value, x: &Value) -> bool { txt(l, "itens_de").is_empty() || sim(x, "pasta") || { let e = eu(v); txt(x, "autor") == e || txt(l, "dono") == e } }
pub(crate) fn pode_ver(v: &Value, l: &Value, x: &Value) -> bool { let e = eu(v); sim(x, "pasta") || txt(x, "autor") == e || txt(l, "dono") == e || (txt(l, "itens_de") != "ver" && (txt(l, "rascunhos") != "autor" || x["aprovacao"]["estado"] == "aprovada" || x["aprovacao"]["quem"] == e.as_str())) }
pub(crate) fn filtrar(v: &Value, l: &Value, a: &Value) -> Result<Vec<Value>> {
    let cs = todas(v, l); let w = match a["vista"].as_str().filter(|x| !x.is_empty()) { Some(i) => ver(l, "vistas", i)?.clone(), None => json!({}) }; let extra = linhas(a, "filtros");
    let pasta = a["pasta"].as_str(); let com_pastas = sim(l, "pastas") && !sim(&w, "sem_pastas") && a["q"].as_str().is_none_or(str::is_empty) && a["pasta"].is_string();
    let mut o: Vec<Value> = linhas(v, "itens").iter().filter(|x| x["lista"] == l["id"] && pode_ver(v, l, x)).filter(|x| if com_pastas { txt(x, "dentro") == pasta.unwrap_or("") } else { !sim(x, "pasta") || sim(a, "pastas") }).map(|x| completar(v, l, x)).filter(|x| sim(x, "pasta") || passa(v, &cs, x, linhas(&w, "filtros"), sim(&w, "ou")) && passa(v, &cs, x, extra, false)).filter(|x| a["q"].as_str().is_none_or(|q| casa(&cs.iter().filter(|k| k["tipo"] != "sistema").map(|k| mostra(v, k, &x["vals"][txt(k, "id")])).collect::<Vec<_>>().join(" "), q))).collect();
    let ord = if linhas(a, "ordem").is_empty() { linhas(&w, "ordem") } else { linhas(a, "ordem") };
    for r in ord.iter().rev() { let Some(k) = cs.iter().find(|k| k["id"] == r["col"]) else { continue }; let i = txt(k, "id"); let pos = |x: &Value| linhas(k, "opcoes").iter().position(|p| p["v"] == x["vals"][i]).unwrap_or(999); o.sort_by(|x, y| { let (p, q) = (&x["vals"][i], &y["vals"][i]); let r0 = match (p.is_null(), q.is_null()) { (true, true) => return std::cmp::Ordering::Equal, (true, _) => return std::cmp::Ordering::Greater, (_, true) => return std::cmp::Ordering::Less, _ if txt(k, "tipo") == "escolha" => pos(x).cmp(&pos(y)), _ => match (p.as_f64(), q.as_f64()) { (Some(a), Some(b)) => a.total_cmp(&b), _ => plano(&mostra(v, k, p)).cmp(&plano(&mostra(v, k, q))) } }; if sim(r, "desc") { r0.reverse() } else { r0 } }) }
    o.sort_by_key(|x| !sim(x, "pasta")); Ok(o)
}
