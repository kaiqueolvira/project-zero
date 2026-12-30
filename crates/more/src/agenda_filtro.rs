//! Condições sobre mensagens. O mesmo avaliador serve à busca, às pastas de pesquisa, às regras, às visões e à cor por regra.
use crate::{agenda::*, base::*};
use anyhow::{anyhow, bail, Result};
use chrono::{Datelike, Duration, NaiveDate};
use serde_json::{json, Value};
use so_core::Ctx;

/// Texto inteiro da mensagem: o banco guarda só o começo das longas.
pub fn texto_todo(c: &Ctx, e: &Value) -> String { let t = txt(e, "texto"); if t.chars().count() < 4000 { return t.to_owned() } html_de(c, e).map(|h| texto(&h)).unwrap_or_else(|_| t.to_owned()) }
/// Cabeçalho original, como veio. Em rascunho e item criado aqui não existe.
pub fn cabecalho(c: &Ctx, e: &Value) -> String {
    let Some(b) = e["original"].as_str().filter(|o| o.ends_with(".eml")).and_then(|o| anexo(c, o).ok()).and_then(|p| std::fs::read(p).ok()) else { return txt(e, "cabecalho").to_owned() };
    let f = b.windows(4).position(|w| w == b"\r\n\r\n").or_else(|| b.windows(2).position(|w| w == b"\n\n")).unwrap_or(b.len()); para_texto(&b[..f])
}
pub fn eu(v: &Value) -> String { so_end(txt(&v["config"], "assinante")) }
fn tem_eu(v: &Value, e: &Value, k: &str) -> bool { let m = eu(v); !m.is_empty() && linhas(e, k).iter().any(|x| so_end(x.as_str().unwrap_or("")) == m) }
pub fn tamanho(e: &Value) -> u64 { e["tam"].as_u64().unwrap_or_else(|| txt(e, "html").len() as u64 + linhas(e, "anexos").iter().filter_map(|a| a["tam"].as_u64()).sum::<u64>()) }
fn dia_de(e: &Value) -> Option<NaiveDate> { data(txt(e, "data")).ok() }

pub const CHAVES: &str = "Condições (todas precisam bater; em lista, basta uma): de, para, cc, pessoa, assunto, corpo, texto, cabecalho, anexo (listas de texto); com_anexo, lido, sinalizado, respondido, mencionado, eu_para, eu_cc, so_eu, conhecido (sim/não); categorias (ids, ou '*' para qualquer); importancia (alta, normal, baixa); sensibilidade (normal, pessoal, privada, confidencial); tam_min e tam_max em bytes; desde e ate (AAAA-MM-DD); dias_mais e dias_menos (idade em dias); ou (lista de condições, basta uma)";
/// Uma condição. Erro só se a chave não existir ou o valor for do tipo errado.
fn uma(c: &Ctx, v: &Value, k: &str, x: &Value, e: &Value) -> Result<bool> {
    let lista = |t: &str| -> Result<bool> { let l: Vec<&str> = match x { Value::String(s) => vec![s], Value::Array(a) => a.iter().filter_map(Value::as_str).collect(), _ => bail!("'{k}' deve ser texto ou lista de textos") }; Ok(l.iter().any(|q| !q.trim().is_empty() && casa(t, q))) };
    let b = |r: bool| x.as_bool().map(|q| q == r).ok_or_else(|| anyhow!("'{k}' deve ser verdadeiro ou falso")); let n = || x.as_f64().ok_or_else(|| anyhow!("'{k}' deve ser número"));
    Ok(match k {
        "de" => lista(txt(e, "de"))?, "para" => lista(&ends(e, "para"))?, "cc" => lista(&ends(e, "cc"))?, "cco" => lista(&ends(e, "cco"))?, "pessoa" => lista(&format!("{} {} {}", txt(e, "de"), ends(e, "para"), ends(e, "cc")))?,
        "assunto" => lista(txt(e, "assunto"))?, "corpo" => lista(&texto_todo(c, e))?, "texto" => lista(txt(e, "assunto"))? || lista(&texto_todo(c, e))?, "cabecalho" => lista(&cabecalho(c, e))?, "anexo" => lista(&linhas(e, "anexos").iter().map(|a| txt(a, "nome")).collect::<Vec<_>>().join("\n"))?,
        "com_anexo" => b(!linhas(e, "anexos").is_empty())?, "lido" => b(sim(e, "lido"))?, "sinalizado" => b(sim(e, "sinalizado"))?, "respondido" => b(sim(e, "respondido"))?, "fixado" => b(sim(e, "fixado"))?,
        "mencionado" => { let nome = txt(&v["config"], "assinante").split('<').next().unwrap_or("").trim().to_owned(); let t = plano(&texto_todo(c, e)); b(!nome.is_empty() && t.contains(&format!("@{}", plano(&nome))) || { let m = eu(v); !m.is_empty() && t.contains(&format!("@{m}")) })? }
        "eu_para" => b(tem_eu(v, e, "para"))?, "eu_cc" => b(tem_eu(v, e, "cc"))?, "so_eu" => b(tem_eu(v, e, "para") && linhas(e, "para").len() == 1 && linhas(e, "cc").is_empty())?,
        "conhecido" => { let d = so_end(txt(e, "de")); b(linhas(v, "contatos").iter().any(|p| linhas(p, "emails").iter().any(|m| m.as_str().is_some_and(|m| m.to_lowercase() == d))))? }
        "categorias" => { let l = x.as_array().ok_or_else(|| anyhow!("'categorias' deve ser lista"))?; linhas(e, "categorias").iter().any(|i| l.contains(i) || l.iter().any(|q| q == "*")) }
        "importancia" => { let i = txt(e, "importancia"); x == if i.is_empty() { "normal" } else { i } } "sensibilidade" => { let i = txt(e, "sensibilidade"); x == if i.is_empty() { "normal" } else { i } }
        "tam_min" => tamanho(e) as f64 >= n()?, "tam_max" => tamanho(e) as f64 <= n()?,
        "desde" => dia_de(e) >= Some(data(x.as_str().unwrap_or(""))?), "ate" => dia_de(e).is_some_and(|d| data(x.as_str().unwrap_or("")).is_ok_and(|a| d <= a)),
        "dias_mais" => { let l = hoje() - Duration::days(n()? as i64); dia_de(e).is_some_and(|d| d < l) } "dias_menos" => { let l = hoje() - Duration::days(n()? as i64); dia_de(e).is_some_and(|d| d >= l) }
        "ou" => { let l = x.as_array().ok_or_else(|| anyhow!("'ou' deve ser lista de condições"))?; let mut r = false; for q in l { if !q.is_object() || vazia(q) { bail!("cada item de 'ou' deve ser uma condição") } r = todas(c, v, q, e)? || r } r }
        _ => bail!("condição desconhecida: '{k}'. {CHAVES}"),
    })
}
fn valendo(x: &Value) -> bool { !(x.is_null() || x == "" || x.as_array().is_some_and(|l| l.iter().all(|i| i == ""))) }
pub fn vazia(q: &Value) -> bool { q.as_object().is_none_or(|o| !o.values().any(valendo)) }
pub fn todas(c: &Ctx, v: &Value, q: &Value, e: &Value) -> Result<bool> { for (k, x) in q.as_object().into_iter().flatten().filter(|p| valendo(p.1)) { if !uma(c, v, k, x, e)? { return Ok(false) } } Ok(true) }
pub fn alguma(c: &Ctx, v: &Value, q: &Value, e: &Value) -> Result<bool> { for (k, x) in q.as_object().into_iter().flatten().filter(|p| valendo(p.1)) { if uma(c, v, k, x, e)? { return Ok(true) } } Ok(false) }
/// Confere uma condição digitada antes de guardar.
pub fn valida(c: &Ctx, v: &Value, q: &Value) -> Result<()> { if !q.is_null() && !q.is_object() { bail!("a condição deve ser um objeto. {CHAVES}") } let e = json!({"data":agora()}); for (k, x) in q.as_object().into_iter().flatten().filter(|p| valendo(p.1)) { uma(c, v, k, x, &e)?; if k == "desde" || k == "ate" { data(x.as_str().unwrap_or(""))?; } } for i in linhas(q, "categorias") { if i != "*" { ver(v, "categorias", i.as_str().unwrap_or(""))?; } } Ok(()) }

// ---------- busca escrita ----------
#[derive(Debug)]
pub enum No { E(Vec<No>), Ou(Vec<No>), Nao(Box<No>), Op(String, String), Livre(String) }
fn pecas(t: &str) -> Vec<String> {
    let (mut o, mut a, mut asp) = (vec![], String::new(), false);
    for ch in t.chars() { match ch { '"' | '“' | '”' => { asp = !asp; a.push('"') } '(' | ')' if !asp => { if !a.is_empty() { o.push(std::mem::take(&mut a)) } o.push(ch.to_string()) } ch if ch.is_whitespace() && !asp => if !a.is_empty() { o.push(std::mem::take(&mut a)) }, ch => a.push(ch) } } if !a.is_empty() { o.push(a) } o
}
/// `de:ana (assunto:proposta OU anexo:pdf) NÃO "sem efeito"`. Palavras soltas valem todas.
pub fn ler_busca(t: &str) -> No { let p = pecas(t); let mut i = 0; let mut v = vec![]; while i < p.len() { v.push(ou(&p, &mut i)); if i < p.len() && p[i] == ")" { i += 1 } } No::E(v) }
fn ou(p: &[String], i: &mut usize) -> No { let mut v = vec![e(p, i)]; while *i < p.len() && ["OU", "OR"].contains(&p[*i].as_str()) { *i += 1; v.push(e(p, i)) } if v.len() == 1 { v.pop().unwrap() } else { No::Ou(v) } }
fn e(p: &[String], i: &mut usize) -> No { let mut v = vec![]; while *i < p.len() && p[*i] != ")" && !["OU", "OR"].contains(&p[*i].as_str()) { if ["E", "AND"].contains(&p[*i].as_str()) { *i += 1; continue } v.push(nao(p, i)) } No::E(v) }
fn nao(p: &[String], i: &mut usize) -> No {
    let x = &p[*i]; *i += 1; if ["NÃO", "NAO", "NOT"].contains(&x.as_str()) { return if *i < p.len() && p[*i] != ")" { No::Nao(Box::new(nao(p, i))) } else { No::E(vec![]) } } if x == "(" { let n = ou(p, i); if *i < p.len() { *i += 1 } return n }
    if let Some(r) = x.strip_prefix('-').filter(|r| r.len() > 1 && !r.starts_with(|c: char| c.is_ascii_digit())) { return No::Nao(Box::new(folha(r))) } folha(x)
}
fn folha(x: &str) -> No { if let Some((k, z)) = x.split_once(':') { let k = plano(k); if let Some(k) = nome_op(&k) { let z = z.replace('"', ""); return if z.is_empty() { No::E(vec![]) } else { No::Op(k.into(), z) } } } No::Livre(x.to_owned()) }
fn nome_op(k: &str) -> Option<&'static str> { Some(match k { "de" | "from" => "de", "para" | "to" => "para", "cc" => "cc", "cco" | "bcc" => "cco", "assunto" | "subject" => "assunto", "corpo" | "body" => "corpo", "categoria" | "category" => "categoria", "recebido" | "received" | "data" | "enviado" | "sent" => "data", "tamanho" | "size" => "tamanho", "temanexo" | "hasattachment" | "hasattachments" => "temanexo", "anexo" | "attachment" | "attachments" => "anexo", "lido" | "read" => "lido", "sinalizado" | "flagged" | "hasflag" => "sinalizado", "importancia" | "importance" => "importancia", "pasta" | "folder" => "pasta", _ => return None }) }
fn afirma(z: &str) -> bool { ["sim", "s", "yes", "true", "verdadeiro", "1"].contains(&plano(z).as_str()) }
/// Intervalo de datas dito em palavras ou números: hoje, ontem, semana, mespassado, 2026, 25/12/2026, >=2026-01-01, 01/01/2026..31/01/2026.
pub fn periodo(z: &str) -> Option<(NaiveDate, NaiveDate)> {
    let (h, z) = (hoje(), plano(z.trim())); let (lon, fim) = (NaiveDate::from_ymd_opt(1900, 1, 1)?, NaiveDate::from_ymd_opt(9999, 1, 1)?); if let Some((a, b)) = z.split_once("..") { return Some((periodo(a)?.0, periodo(b)?.1)) }
    for (p, f) in [(">=", 0), ("<=", 1), (">", 2), ("<", 3)] { if let Some(r) = z.strip_prefix(p) { let (a, b) = periodo(r)?; return Some(match f { 0 => (a, fim), 1 => (lon, b), 2 => (b.succ_opt()?, fim), _ => (lon, a.pred_opt()?) }) } }
    let seg = h - Duration::days(h.weekday().num_days_from_sunday() as i64); let mes = |d: NaiveDate| { let i = d.with_day(1).unwrap(); (i, i.checked_add_months(chrono::Months::new(1)).unwrap().pred_opt().unwrap()) };
    let ano = |a: i32| Some((NaiveDate::from_ymd_opt(a, 1, 1)?, NaiveDate::from_ymd_opt(a, 12, 31)?));
    Some(match z.replace([' ', '_', '-'], "").as_str() { "hoje" | "today" => (h, h), "ontem" | "yesterday" => (h.pred_opt()?, h.pred_opt()?), "semana" | "estasemana" | "thisweek" => (seg, seg + Duration::days(6)), "semanapassada" | "lastweek" => (seg - Duration::days(7), seg - Duration::days(1)), "mes" | "estemes" | "thismonth" => mes(h), "mespassado" | "lastmonth" => mes(h.with_day(1)?.pred_opt()?), "ano" | "esteano" | "thisyear" => ano(h.year())?, "anopassado" | "lastyear" => ano(h.year() - 1)?, a if a.len() == 4 && a.bytes().all(|c| c.is_ascii_digit()) => ano(a.parse().ok()?)?, _ => { let d = data_livre(&z)?; (d, d) } })
}
fn bytes(t: &str) -> Option<f64> { let t = plano(t.trim()); let i = t.find(|c: char| c.is_alphabetic()).unwrap_or(t.len()); let n: f64 = t[..i].trim().replace(',', ".").parse().ok()?; Some(n * match t[i..].trim() { "" | "b" => 1., "k" | "kb" => 1024., "m" | "mb" => 1048576., "g" | "gb" => 1073741824., _ => return None }) }
pub fn faixa_tam(z: &str) -> Option<(f64, f64)> { let m = 1048576.; let z = plano(z.trim()); if let Some((a, b)) = z.split_once("..") { return Some((bytes(a)?, bytes(b)?)) } for (p, i) in [(">=", 0), ("<=", 1), (">", 0), ("<", 1)] { if let Some(r) = z.strip_prefix(p) { let n = bytes(r)?; return Some(if i == 0 { (n, f64::MAX) } else { (0., n) }) } } Some(match z.as_str() { "minusculo" | "tiny" => (0., 10240.), "pequeno" | "small" => (10240., 25600.), "medio" | "medium" => (25600., 102400.), "grande" | "large" => (102400., 512000.), "muitogrande" | "verylarge" => (512000., m), "enorme" | "enormous" | "huge" => (m, f64::MAX), _ => { let n = bytes(&z)?; (n * 0.95, n * 1.05) } }) }
fn frase(t: &str, q: &str) -> bool { if q.contains('"') { plano(t).contains(&plano(&q.replace('"', ""))) } else { casa(t, q) } }
pub fn achou(c: &Ctx, v: &Value, n: &No, e: &Value) -> Result<bool> {
    Ok(match n { No::E(l) => { for x in l { if !achou(c, v, x, e)? { return Ok(false) } } true } No::Ou(l) => { for x in l { if achou(c, v, x, e)? { return Ok(true) } } false } No::Nao(x) => !achou(c, v, x, e)?,
        No::Livre(q) => { let t = format!("{} {} {} {} {}", txt(e, "de"), ends(e, "para"), ends(e, "cc"), txt(e, "assunto"), linhas(e, "anexos").iter().map(|x| txt(x, "nome")).collect::<Vec<_>>().join(" ")); frase(&t, q) || frase(&texto_todo(c, e), q) }
        No::Op(k, z) => match k.as_str() { "de" | "assunto" => casa(txt(e, k), z), "para" | "cc" | "cco" => casa(&ends(e, k), z), "corpo" => casa(&texto_todo(c, e), z), "categoria" => linhas(e, "categorias").iter().any(|i| ver(v, "categorias", i.as_str().unwrap_or("")).is_ok_and(|c| casa(txt(c, "nome"), z))),
            "data" => { let (a, b) = periodo(z).ok_or_else(|| anyhow!("não entendi a data '{z}'. Ex.: hoje, semanapassada, 25/12/2026, >=01/01/2026, 01/01/2026..31/01/2026"))?; dia_de(e).is_some_and(|d| a <= d && d <= b) }
            "tamanho" => { let (a, b) = faixa_tam(z).ok_or_else(|| anyhow!("não entendi o tamanho '{z}'. Ex.: >5mb, 100kb..1mb, grande"))?; let t = tamanho(e) as f64; a <= t && t <= b }
            "temanexo" => linhas(e, "anexos").is_empty() != afirma(z), "anexo" => casa(&linhas(e, "anexos").iter().map(|x| txt(x, "nome")).collect::<Vec<_>>().join(" "), z), "lido" => sim(e, "lido") == afirma(z), "sinalizado" => sim(e, "sinalizado") == afirma(z), "pasta" => ver(v, "pastas", txt(e, "pasta")).is_ok_and(|p| casa(txt(p, "nome"), z)),
            _ => { let i = txt(e, "importancia"); let q = match plano(z).as_str() { "high" => "alta".into(), "low" => "baixa".into(), q => q.to_owned() }; plano(if i.is_empty() { "normal" } else { i }) == q } } })
}
#[cfg(test)]
mod testes { use super::*;
    #[test] fn busca() { let c = Ctx { dir: std::env::temp_dir().join("so-filtro"), headless: true }; let v = json!({"config":{"assinante":"Ana <ana@x.com>"},"categorias":[{"id":"a","nome":"Obra"}],"pastas":[],"contatos":[]}); let e = json!({"de":"Beto <beto@y.com>","para":["Ana <ana@x.com>"],"cc":[],"assunto":"Proposta final","texto":"segue o valor total, @ana","categorias":["a"],"anexos":[{"nome":"planta.pdf","tam":2000000}],"lido":false,"data":agora(),"tam":2000100});
        for (q, r) in [("proposta valor", true), ("de:beto assunto:proposta", true), ("NÃO proposta", false), ("-proposta", false), ("xis OU valor", true), ("(xis OU ype) valor", false), ("\"valor total\"", true), ("\"total valor\"", false), ("tamanho:>1mb recebido:hoje", true), ("recebido:<hoje", false), ("temanexo:sim anexo:pdf categoria:obra lido:não", true), ("temanexo:não", false), ("valor E NÃO (de:beto)", false)] { assert_eq!(achou(&c, &v, &ler_busca(q), &e).unwrap(), r, "{q}"); }
        assert!(todas(&c, &v, &json!({"so_eu":true,"mencionado":true,"tam_min":100,"de":["zé","beto"],"dias_menos":1}), &e).unwrap()); assert!(alguma(&c, &v, &json!({"de":"zé","com_anexo":true}), &e).unwrap()); assert!(valida(&c, &v, &json!({"nada":1})).is_err()); assert!(achou(&c, &v, &ler_busca("recebido:xyz"), &e).is_err()); }
}
