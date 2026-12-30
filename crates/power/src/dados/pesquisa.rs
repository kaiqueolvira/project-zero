//! Pesquisa em todas as tabelas: palavras, frase entre aspas, um erro de digitação, relevância, facetas e conteúdo de anexos.
use super::banco::{lista, norm, Bd, Def};
use crate::txt;
use anyhow::{bail, Result};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

const TEXTOS: &[&str] = &["texto", "longo", "email", "url", "telefone", "escolha", "multipla", "pesquisa", "autonumeracao"];
const MAX_ANEXO: u64 = 2 << 20;

/// Frases (entre aspas) e palavras do que foi digitado.
pub fn termos(q: &str) -> Vec<(String, bool)> {
    let (mut o, mut r) = (vec![], q); while let Some(i) = r.find('"') { let Some(f) = r[i + 1..].find('"') else { break }; o.extend(r[..i].split_whitespace().map(|w| (norm(w), false))); let x = norm(r[i + 1..i + 1 + f].trim()); if !x.is_empty() { o.push((x, true)) } r = &r[i + f + 2..]; }
    o.extend(r.replace('"', " ").split_whitespace().map(|w| (norm(w), false))); o
}
/// Distância de até um caractere (troca, falta ou sobra).
pub fn quase(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect()); if a.len() < 4 || a.len().abs_diff(b.len()) > 1 { return false }
    let i = a.iter().zip(&b).take_while(|(x, y)| x == y).count(); let (ra, rb) = (&a[i..], &b[i..]);
    if ra.is_empty() || rb.is_empty() { return true } if a.len() == b.len() { ra[1..] == rb[1..] || (ra.len() > 1 && ra[0] == rb[1] && ra[1] == rb[0] && ra[2..] == rb[2..]) } else if a.len() > b.len() { ra[1..] == *rb } else { *ra == rb[1..] }
}
/// Quanto o termo combina com o texto já normalizado: frase ou palavra inteira 3, começo 2, um erro 1.
fn combina(t: &(String, bool), n: &str) -> u32 {
    if t.1 { return if n.contains(&t.0) { 3 } else { 0 } } if t.0.contains('*') { let p = t.0.trim_matches('*'); return if !p.is_empty() && n.contains(p) { 2 } else { 0 } }
    n.split(|c: char| !c.is_alphanumeric() && !matches!(c, '-' | '@' | '.' | '_')).chain(n.split(|c: char| !c.is_alphanumeric())).filter(|w| !w.is_empty()).map(|w| if w == t.0 { 3 } else if w.starts_with(&t.0) { 2 } else if quase(&t.0, w) { 1 } else { 0 }).max().unwrap_or(0)
}
/// Trecho em volta do primeiro termo que aparece.
fn trecho(s: &str, ts: &[(String, bool)]) -> String {
    let s: Vec<char> = s.split_whitespace().collect::<Vec<_>>().join(" ").chars().collect(); let n: Vec<char> = s.iter().map(|c| norm(&c.to_string()).chars().next().unwrap_or(*c)).collect();
    let i = ts.iter().filter_map(|t| { let p: Vec<char> = t.0.trim_matches('*').chars().take(4).collect(); if p.is_empty() { return None } n.windows(p.len()).position(|w| w == p) }).min().unwrap_or(0);
    let (a, z) = (i.saturating_sub(40), (i + 100).min(s.len())); format!("{}{}{}", if a > 0 { "…" } else { "" }, s[a..z].iter().collect::<String>(), if z < s.len() { "…" } else { "" })
}
fn anexo(b: &Bd, v: &Value) -> Option<String> {
    let l = lista(&json!({"l": v}), "l").to_vec(); let itens = if l.is_empty() { vec![v.clone()] } else { l };
    let t: Vec<String> = itens.iter().filter_map(|x| { let p = b.arquivo(txt(x, "arquivo")).ok()?; if p.metadata().ok()?.len() > MAX_ANEXO { return None } dentro(txt(x, "nome"), &std::fs::read(p).ok()?, 0) }).collect(); if t.is_empty() { None } else { Some(t.join("\n")) }
}
pub fn faceta_ok(c: &Value) -> bool { matches!(txt(c, "tipo"), "escolha" | "multipla" | "logico" | "pesquisa") && c["pesquisavel"] != false }
/// As facetas que a pessoa escolheu para a tabela; sem escolha, as quatro primeiras possíveis.
fn facetaveis<'a>(d: &'a Def, minhas: &Value) -> Vec<&'a Value> { let m = lista(minhas, txt(d, "nome")); if !m.is_empty() { return m.iter().filter_map(|n| lista(d, "colunas").iter().find(|c| c["nome"] == *n && faceta_ok(c))).collect() } lista(d, "colunas").iter().filter(|c| faceta_ok(c)).take(4).collect() }
/// Sigla: "sp" acha "São Paulo" e "rh" acha "Recursos Humanos" (de duas a cinco letras).
fn sigla(t: &str, n: &str) -> bool { let k = t.chars().count(); if !(2..=5).contains(&k) || !t.chars().all(char::is_alphabetic) { return false } let i: String = n.split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().count() > 1 && !matches!(*w, "de" | "da" | "do" | "das" | "dos" | "e")).filter_map(|w| w.chars().next()).collect(); i.contains(t) }
/// Pesquisa por categorias: até 10 tabelas e 80 registros de cada, pelo começo do texto (ou com * no começo), nas colunas da busca rápida.
pub fn categorias(b: &Bd, a: &Value) -> Result<Value> {
    let q = txt(a, "texto").trim(); if q.is_empty() { bail!("digite o que procurar") } let so = super::ajustes::busca_em(b)?; let mut o = vec![]; let mut total = 0;
    for d in b.defs()?.iter().filter(|d| d["pesquisavel"] != false && so.as_ref().is_none_or(|l| l.iter().any(|x| x == txt(d, "nome")))).take(10) { let r = b.consultar(d, &json!({"busca": q, "pelo_comeco": true, "n": 80}))?; if r.total == 0 { continue } total += r.linhas.len(); o.push(json!({"tabela": d["nome"], "plural": d["plural"], "rotulo": d["rotulo"], "total": r.total, "registros": r.linhas.iter().map(|m| json!({"id": m["_id"], "titulo": m["_texto"][txt(d, "principal")], "modificado": m["_modificado"]})).collect::<Vec<_>>()})) }
    Ok(json!({"total": total, "categorias": o}))
}
/// Valores de uma faceta no registro.
fn valores(c: &Value, m: &Map<String, Value>) -> Vec<String> { let t = m["_texto"][txt(c, "nome")].as_str().unwrap_or(""); if txt(c, "tipo") == "multipla" { t.split([',', ';']).map(|x| x.trim().to_owned()).filter(|x| !x.is_empty()).collect() } else if t.is_empty() { vec![] } else { vec![t.to_owned()] } }

pub fn pesquisar(b: &Bd, a: &Value) -> Result<Value> {
    if txt(a, "modo") == "categorias" { return categorias(b, a) } let minhas = super::ajustes::pessoal(b)?["facetas"].clone();
    let q = txt(a, "texto").trim(); let ts = termos(q); if ts.is_empty() { bail!("digite o que procurar") } if ts.len() > 12 { bail!("use até 12 palavras") }
    let so = txt(a, "tabela"); let n = a["n"].as_u64().unwrap_or(20).clamp(1, 200) as usize; let anexos = a["anexos"] != false; let mut achados: Vec<(u32, Value)> = vec![]; let mut tabelas = vec![]; let mut facetas = json!([]);
    let sin = super::assistente::sinonimos(b)?; let filtros = a["facetas"].as_object().cloned().unwrap_or_default(); let faixa = |m: &Map<String, Value>| ["_criado", "_modificado"].iter().all(|k| { let v = m.get(*k).and_then(Value::as_str).unwrap_or(""); let f = &a["periodo"][&k[1..]]; let (de, ate) = (txt(f, "de"), txt(f, "ate")); (de.is_empty() || v >= de) && (ate.is_empty() || v.get(..10).unwrap_or(v) <= ate) });
    let alvo = if so.is_empty() { None } else { Some(b.def(so)?) };
    let so_estas = if so.is_empty() { super::ajustes::busca_em(b)? } else { None };
    for d in b.defs()?.iter() {
        if d["pesquisavel"] == false || so_estas.as_ref().is_some_and(|l| !l.iter().any(|x| x == txt(d, "nome"))) { continue } let nome = txt(d, "nome"); let cs: Vec<&Value> = lista(d, "colunas").iter().filter(|c| TEXTOS.contains(&txt(c, "tipo")) && c["pesquisavel"] != false).collect(); let arqs: Vec<&Value> = lista(d, "colunas").iter().filter(|c| anexos && txt(c, "tipo") == "arquivo" && c["pesquisavel"] != false).collect();
        let este = alvo.as_ref().is_some_and(|x| x["nome"] == d["nome"]); let fs = facetaveis(d, &minhas); let mut cont: Vec<BTreeMap<String, usize>> = vec![BTreeMap::new(); fs.len()]; let mut total = 0;
        for m in b.consultar(d, &json!({"n": 1_000_000}))?.linhas {
            let (mut soma, mut motivo, mut resta) = (0, Value::Null, vec![0u32; ts.len()]);
            let mut olha = |resta: &mut [u32], rot: &str, s: &str, peso: u32| { let nn = norm(s); let mut p = 0; for (i, t) in ts.iter().enumerate() { let k = combina(t, &nn).max(sin.get(&t.0).into_iter().flatten().map(|x| combina(&(x.clone(), x.contains(' ')), &nn).min(2)).max().unwrap_or(0)).max(u32::from(!t.1 && sigla(&t.0, &nn))) * peso; p += k; if k > resta[i] { resta[i] = k } } if p > soma { soma = p; motivo = json!({"coluna": rot, "trecho": trecho(s, &ts)}); } };
            for c in &cs { let s = m["_texto"][txt(c, "nome")].as_str().unwrap_or(""); if !s.is_empty() { olha(&mut resta, txt(c, "rotulo"), s, if c["nome"] == d["principal"] { 3 } else { 1 }) } }
            if resta.contains(&0) { for c in &arqs { if let Some(v) = m.get(txt(c, "nome")).filter(|v| !v.is_null()) { if let Some(s) = anexo(b, v) { olha(&mut resta, txt(c, "rotulo"), &s, 1) } } } }
            if resta.contains(&0) || !faixa(&m) { continue } let vs: Vec<Vec<String>> = fs.iter().map(|c| valores(c, &m)).collect();
            if este { for (i, l) in vs.iter().enumerate() { for v in l { *cont[i].entry(v.clone()).or_default() += 1 } } if !fs.iter().zip(&vs).all(|(c, l)| filtros.get(txt(c, "nome")).and_then(Value::as_array).is_none_or(|f| f.is_empty() || f.iter().any(|x| l.iter().any(|y| x == y)))) { continue } }
            total += 1; if alvo.is_some() && !este { continue } let t = m["_texto"][txt(d, "principal")].as_str().unwrap_or("").to_owned();
            achados.push((resta.iter().sum(), json!({"tabela": nome, "rotulo": d["rotulo"], "id": m["_id"], "titulo": t, "motivo": motivo, "criado": m["_criado"], "modificado": m["_modificado"]})));
        }
        if total > 0 { tabelas.push(json!({"tabela": nome, "plural": d["plural"], "total": total})) }
        if este { facetas = json!(fs.iter().zip(cont).filter(|(_, m)| !m.is_empty()).map(|(c, m)| { let mut l: Vec<_> = m.into_iter().collect(); l.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(&y.0))); json!({"coluna": c["nome"], "rotulo": c["rotulo"], "valores": l.into_iter().take(15).map(|(v, n)| json!({"valor": v, "n": n})).collect::<Vec<_>>()}) }).collect::<Vec<_>>()) }
    }
    achados.sort_by(|x, y| y.0.cmp(&x.0).then_with(|| txt(&y.1, "modificado").cmp(txt(&x.1, "modificado")))); let total = achados.len(); tabelas.sort_by(|x, y| y["total"].as_u64().cmp(&x["total"].as_u64()));
    Ok(json!({"total": total, "resultados": achados.into_iter().take(n).map(|(p, mut v)| { v["relevancia"] = json!(p); v }).collect::<Vec<_>>(), "tabelas": tabelas, "facetas": facetas}))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn palavras_frases_e_erros() {
        assert_eq!(termos("tela \"iphone 12\" Preço"), [("tela".to_owned(), false), ("iphone 12".into(), true), ("preco".into(), false)]);
        assert!(quase("bateria", "batería") || quase("bateria", "bateira")); assert!(quase("samsung", "samsumg") && quase("tela", "telas") && quase("telas", "tela")); assert!(!quase("tela", "cabo") && !quase("abc", "abd"));
        assert_eq!(combina(&("rec".into(), false), "bairro recife"), 2); assert_eq!(combina(&("*cif*".into(), false), "recife"), 2); assert_eq!(combina(&("cif".into(), false), "recife"), 0); assert!(trecho(&format!("{} bateria nova", "x ".repeat(80)), &termos("bateria")).starts_with('…'));
    }
}
/// Texto de um anexo. Entra em .zip e .eml, até três níveis e 200 arquivos; o que não tem leitor é pulado.
fn dentro(nome: &str, b: &[u8], fundo: u32) -> Option<String> {
    let e = nome.rsplit('.').next().unwrap_or("").to_lowercase(); if !matches!(&*e, "zip" | "eml") { return crate::agentes::saber::texto_de(nome, b).ok() } if fundo > 2 { return None } let mut o = vec![];
    if e == "eml" { let m = crate::fluxos::desk::mail::le_mime(b); for (k, v) in &m.cab { if matches!(k.as_str(), "subject" | "from" | "to") { o.push(crate::fluxos::desk::mail::cabec(v)) } } o.extend(m.texto.or_else(|| m.html.map(|h| crate::fluxos::desk::mail::sem_html(&h)))); for (n, x) in &m.anexos { o.extend(dentro(n, x, fundo + 1)) } }
    else { use std::io::Read; let mut z = zip::ZipArchive::new(std::io::Cursor::new(b)).ok()?; let mut resta = 20u64 << 20; for i in 0..z.len().min(200) { let Ok(f) = z.by_index(i) else { continue }; let Ok(n) = f.name().map(|n| n.into_owned()) else { continue }; if !f.is_file() || resta == 0 { continue } o.push(n.clone()); let mut x = vec![]; if f.take(resta.min(MAX_ANEXO)).read_to_end(&mut x).is_err() { continue } resta -= x.len() as u64; o.extend(dentro(&n, &x, fundo + 1)) } }
    Some(o.join("\n"))
}
