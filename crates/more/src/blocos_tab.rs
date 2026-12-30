//! Tabela do Blocos: colunas com tipo, rótulos com cor, filtro, ordem, visão de tabela ou de quadro.
//! Tabela, votação, andamento, quadro de cartões e retrospectiva são a mesma coisa com começos diferentes.
use crate::base::*;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Map, Value};

pub const GRADES: &[&str] = &["tabela", "votacao", "progresso", "kanban", "retro"];
pub const TIPOS: &[&str] = &["texto", "numero", "data", "pessoa", "rotulo", "marcar", "voto"];
const RESUMOS: &[&str] = &["", "contar", "vazias", "soma", "media", "min", "max"];
const CONDS: &[&str] = &["contem", "nao_contem", "igual", "diferente", "maior", "menor", "vazio", "cheio"];

fn opc(l: &[(&str, &str, &str)]) -> Value { json!(l.iter().map(|x| json!({"id":x.0,"nome":x.1,"cor":x.2})).collect::<Vec<_>>()) }
fn prontos() -> Value { json!([
    {"id":"prioridade","nome":"Prioridade","opcoes":opc(&[("baixa", "Baixa", "#4b8b3b"), ("media", "Média", "#b8860b"), ("alta", "Alta", "#d1690e"), ("urgente", "Urgente", "#c4314b")])},
    {"id":"progresso","nome":"Progresso","opcoes":opc(&[("nao", "Não iniciado", "#5f6b76"), ("andando", "Em andamento", "#2f6fd0"), ("risco", "Em risco", "#d1690e"), ("feito", "Concluído", "#4b8b3b")])}]) }
fn col(i: &str, n: &str, t: &str) -> Value { json!({"id":i,"nome":n,"tipo":t}) }
fn rot(i: &str, n: &str, g: &str) -> Value { json!({"id":i,"nome":n,"tipo":"rotulo","grupo":g}) }
fn vazias(n: usize) -> Value { json!((0..n).map(|_| json!({"id":id(),"c":{}})).collect::<Vec<_>>()) }
fn montar(cols: Value, linhas: Value, grupos: Value, visao: &str, por: &str) -> Value { json!({"colunas":cols,"linhas":linhas,"grupos":grupos,"visao":visao,"por":por,"ordem":null,"filtros":[],"qualquer":false,"largo":false}) }
fn com_grupo(g: Value) -> Value { let mut p = prontos(); p.as_array_mut().unwrap().push(g); p }

pub fn novo(tp: &str) -> Value {
    match tp {
        "votacao" => montar(json!([col("a", "Opção", "texto"), col("b", "Prós", "texto"), col("c", "Contras", "texto"), col("v", "Votos", "voto")]), vazias(2), prontos(), "tabela", ""),
        "progresso" => montar(json!([col("a", "Item", "texto"), rot("s", "Situação", "progresso"), col("q", "Responsável", "pessoa"), col("p", "Prazo", "data")]), vazias(1), prontos(), "tabela", "s"),
        "kanban" => montar(json!([col("a", "Cartão", "texto"), rot("e", "Etapa", "etapa")]), json!([]), com_grupo(json!({"id":"etapa","nome":"Etapa","opcoes":opc(&[("e1", "A fazer", "#5f6b76"), ("e2", "Fazendo", "#2f6fd0"), ("e3", "Feito", "#4b8b3b")])})), "quadro", "e"),
        "retro" => montar(json!([col("a", "Assunto", "texto"), rot("e", "Coluna", "retro"), col("v", "Votos", "voto")]), json!([]), com_grupo(json!({"id":"retro","nome":"Retrospectiva","opcoes":opc(&[("e1", "O que foi bem", "#4b8b3b"), ("e2", "O que pode melhorar", "#d1690e"), ("e3", "O que vamos fazer", "#2f6fd0")])})), "quadro", "e"),
        _ => montar(json!([col("a", "Item", "texto"), col("b", "Detalhe", "texto"), col("q", "Responsável", "pessoa")]), vazias(2), prontos(), "tabela", ""),
    }
}

/// Formas simples (as de antes e as que o MCP pode mandar): {colunas:[nomes], linhas:[[textos]]} e {itens:[...]}.
fn traduz(tp: &str, d: &Value) -> Value {
    if d["itens"].is_array() {
        let mut n = novo(if GRADES.contains(&tp) { tp } else { "tabela" }); let its = linhas(d, "itens");
        if tp == "kanban" || tp == "retro" { let cs = linhas(d, "colunas"); if !cs.is_empty() { let cor = ["#5f6b76", "#2f6fd0", "#4b8b3b", "#d1690e", "#7552c4"]; let g = n["grupos"].as_array_mut().unwrap().last_mut().unwrap(); g["opcoes"] = json!(cs.iter().enumerate().map(|(i, c)| json!({"id":format!("e{}", i + 1),"nome":c,"cor":cor[i % 5]})).collect::<Vec<_>>()) } }
        n["linhas"] = json!(its.iter().map(|x| json!({"id":x["id"],"c":match tp {
            "votacao" => json!({"a":x["texto"],"v":{"favor":x["favor"],"contra":x["contra"],"meu":""}}),
            "progresso" => json!({"a":x["texto"],"s":x["situacao"],"q":x["quem"],"p":x["prazo"]}),
            _ => json!({"a":x["texto"],"e":format!("e{}", x["coluna"].as_u64().unwrap_or(0) + 1)}) }})).collect::<Vec<_>>());
        return n;
    }
    if linhas(d, "colunas").iter().any(Value::is_string) || linhas(d, "linhas").iter().any(Value::is_array) {
        let mut n = novo("tabela"); let cs: Vec<Value> = linhas(d, "colunas").iter().enumerate().map(|(i, c)| if c.is_string() { col(&format!("c{}", i + 1), c.as_str().unwrap(), "texto") } else { c.clone() }).collect();
        n["linhas"] = json!(linhas(d, "linhas").iter().map(|l| if let Some(v) = l.as_array() { json!({"id":id(),"c":cs.iter().zip(v).map(|(c, x)| (txt(c, "id").to_owned(), x.clone())).collect::<Map<_, _>>()}) } else { l.clone() }).collect::<Vec<_>>()); n["colunas"] = json!(cs); return n;
    }
    d.clone()
}
pub fn antigo(tp: &str, d: &Value) -> bool { GRADES.contains(&tp) && !d["visao"].is_string() }

fn curto(t: &str, n: usize) -> String { t.chars().take(n).collect() }
fn ident(x: &Value) -> String { let i = txt(x, "id"); if !i.is_empty() && i.len() <= 40 && i.bytes().all(|b| b.is_ascii_alphanumeric()) { i.to_owned() } else { id() } }
/// Confere e arruma o valor de uma célula conforme o tipo da coluna. Rótulo aceita id ou nome.
pub fn valor(c: &Value, gs: &[Value], x: &Value) -> Result<Value> {
    let n = txt(c, "nome"); if x.is_null() || x == "" { return Ok(Value::Null) }
    Ok(match txt(c, "tipo") {
        "numero" => { let v = x.as_f64().or_else(|| { let t = x.as_str()?.trim().replace(' ', ""); let t = if t.contains(',') { t.replace('.', "").replace(',', ".") } else { t }; t.parse().ok() }).filter(|v: &f64| v.is_finite()).ok_or_else(|| anyhow!("'{n}' aceita só número"))?; if v.fract() == 0. && v.abs() < 9e15 { json!(v as i64) } else { json!(v) } }
        "data" => json!(data(x.as_str().unwrap_or(""))?.to_string()),
        "marcar" => json!(x == true || x == "true" || x == "sim"),
        "rotulo" => { let t = x.as_str().unwrap_or(""); let g = gs.iter().find(|g| g["id"] == c["grupo"]).ok_or_else(|| anyhow!("a coluna '{n}' está sem grupo de rótulos"))?; let o = linhas(g, "opcoes"); o.iter().find(|o| o["id"] == t).or_else(|| o.iter().find(|o| plano(txt(o, "nome")) == plano(t))).map(|o| o["id"].clone()).ok_or_else(|| anyhow!("'{n}' não tem o rótulo '{t}'"))? }
        "voto" => { let m = txt(x, "meu"); json!({"favor":x["favor"].as_u64().unwrap_or(0).min(9999),"contra":x["contra"].as_u64().unwrap_or(0).min(9999),"meu":if ["favor", "contra"].contains(&m) { m } else { "" }}) }
        _ => json!(curto(&x.as_str().map(str::to_owned).unwrap_or_else(|| x.to_string()), 8000)),
    })
}
pub fn conferir(tp: &str, d: &Value) -> Result<Value> {
    let d = traduz(tp, d); let mut vis = std::collections::HashSet::new(); let mut unico = |x: &Value| { let i = ident(x); if vis.insert(i.clone()) { i } else { let n = id(); vis.insert(n.clone()); n } };
    let mut gs = vec![]; for g in linhas(&d, "grupos").iter().take(60) { let mut v = std::collections::HashSet::new(); let os: Vec<Value> = linhas(g, "opcoes").iter().take(100).map(|o| { let mut i = ident(o); if !v.insert(i.clone()) { i = id() } json!({"id":i,"nome":curto(txt(o, "nome"), 200),"cor":if cor_ok(txt(o, "cor")) { txt(o, "cor") } else { "#5f6b76" }}) }).collect(); gs.push(json!({"id":ident(g),"nome":curto(txt(g, "nome"), 100),"opcoes":os})) }
    if gs.is_empty() { gs = prontos().as_array().unwrap().clone() }
    let cs0 = linhas(&d, "colunas"); if cs0.is_empty() || cs0.len() > 60 { bail!("use de 1 a 60 colunas") } let mut cs = vec![];
    for c in cs0 { let t = if txt(c, "tipo").is_empty() { "texto" } else { txt(c, "tipo") }; if !TIPOS.contains(&t) { bail!("tipo de coluna inválido: use {}", TIPOS.join(", ")) } let mut o = json!({"id":unico(c),"nome":curto(txt(c, "nome"), 200),"tipo":t});
        if t == "rotulo" { let g = txt(c, "grupo"); if !gs.iter().any(|x| x["id"] == g) { bail!("grupo de rótulos inexistente: '{g}'") } o["grupo"] = json!(g) }
        if let Some(l) = c["larg"].as_f64() { o["larg"] = json!(l.clamp(50., 900.).round()) } if sim(c, "oculta") { o["oculta"] = json!(true) } let r = txt(c, "resumo"); if !r.is_empty() { if !RESUMOS.contains(&r) { bail!("resumo inválido: use {}", RESUMOS[1..].join(", ")) } o["resumo"] = json!(r) } cs.push(o) }
    if cs.iter().all(|c| sim(c, "oculta")) { bail!("ao menos uma coluna precisa aparecer") }
    let ls0 = linhas(&d, "linhas"); if ls0.len() > 5000 { bail!("no máximo 5.000 linhas") } let mut ls = vec![]; let mut vl = std::collections::HashSet::new();
    for l in ls0 { let mut m = Map::new(); for c in &cs { let v = valor(c, &gs, &l["c"][txt(c, "id")])?; if !v.is_null() { m.insert(txt(c, "id").into(), v); } } let mut i = ident(l); if !vl.insert(i.clone()) { i = id() } let mut o = json!({"id":i,"c":m}); if !txt(l, "nota").is_empty() { o["nota"] = json!(sanear(txt(l, "nota"))) } if let Some(h) = l["alt"].as_f64() { o["alt"] = json!(h.clamp(24., 600.).round()) } ls.push(o) }
    let tem = |i: &str| cs.iter().any(|c| c["id"] == i); let por = txt(&d, "por"); let mut fs = vec![];
    for f in linhas(&d, "filtros").iter().take(20) { if !tem(txt(f, "col")) { continue } if !CONDS.contains(&txt(f, "cond")) { bail!("condição inválida: use {}", CONDS.join(", ")) } fs.push(json!({"col":f["col"],"cond":f["cond"],"valor":curto(&f["valor"].as_str().map(str::to_owned).unwrap_or_default(), 300)})) }
    let f = &d["fonte"]; let mut r = json!({"colunas":cs,"linhas":ls,"grupos":gs,"visao":if d["visao"] == "quadro" { "quadro" } else { "tabela" },"por":if tem(por) { por } else { "" },"ordem":if tem(txt(&d["ordem"], "col")) { json!({"col":d["ordem"]["col"],"desc":sim(&d["ordem"], "desc")}) } else { Value::Null },"filtros":fs,"qualquer":sim(&d, "qualquer"),"largo":sim(&d, "largo")});
    if f.is_object() && txt(f, "url").starts_with("https://") { r["fonte"] = json!({"chave":sim(f, "chave")}); for k in ["id", "tipo", "url", "nome", "usuario", "em"] { r["fonte"][k] = json!(curto(txt(f, k), 500)) } } Ok(r)
}
/// Muda (ou cria) uma linha. `valores` usa o id ou o nome da coluna.
pub fn linha(d: &mut Value, i: Option<&str>, vs: &Value, extra: &Value) -> Result<Value> {
    let (cs, gs) = (linhas(d, "colunas").to_vec(), linhas(d, "grupos").to_vec()); let mut l = match i { Some(i) => ver(d, "linhas", i)?.clone(), None => json!({"id":id(),"c":{}}) };
    for (k, x) in vs.as_object().into_iter().flatten() { let c = cs.iter().find(|c| c["id"] == k.as_str()).or_else(|| cs.iter().find(|c| plano(txt(c, "nome")) == plano(k))).ok_or_else(|| anyhow!("coluna não existe: {k}"))?; let v = valor(c, &gs, x)?; let m = l["c"].as_object_mut().unwrap(); if v.is_null() { m.remove(txt(c, "id")); } else { m.insert(txt(c, "id").into(), v); } }
    if let Some(n) = extra["nota"].as_str() { l["nota"] = json!(sanear(n)) }
    let r = l.clone(); match i { Some(i) => *achar(d, "linhas", i)? = l, None => match extra["antes"].as_str() { Some(a) => { let n = linhas(d, "linhas").iter().position(|x| x["id"] == a).ok_or_else(|| anyhow!("linha não existe: {a}"))?; tab(d, "linhas").insert(n, l) } None => tab(d, "linhas").push(l) } } Ok(r)
}
/// O que a célula mostra, em texto.
pub fn escrito(d: &Value, c: &Value, l: &Value) -> String {
    let x = &l["c"][txt(c, "id")]; match txt(c, "tipo") {
        "rotulo" => linhas(d, "grupos").iter().find(|g| g["id"] == c["grupo"]).and_then(|g| linhas(g, "opcoes").iter().find(|o| &o["id"] == x)).map(|o| txt(o, "nome").to_owned()).unwrap_or_default(),
        "voto" => format!("{} a favor, {} contra", x["favor"].as_u64().unwrap_or(0), x["contra"].as_u64().unwrap_or(0)), "marcar" => if x == true { "Sim" } else { "Não" }.into(),
        "data" => x.as_str().and_then(|t| data(t).ok()).map(|d| d.format("%d/%m/%Y").to_string()).unwrap_or_default(), "numero" if x.is_number() => x.to_string().replace('.', ","), _ => x.as_str().unwrap_or("").to_owned() }
}
/// Cabeçalho e linhas como aparecem (sem as colunas ocultas). `so` limita e ordena pelas linhas informadas.
pub fn quadrada(d: &Value, so: Option<&[Value]>, cru: bool) -> (Vec<String>, Vec<Vec<String>>) {
    let cs: Vec<&Value> = linhas(d, "colunas").iter().filter(|c| !sim(c, "oculta")).collect(); let ls: Vec<&Value> = match so { Some(s) => s.iter().filter_map(|i| ver(d, "linhas", i.as_str()?).ok()).collect(), None => linhas(d, "linhas").iter().collect() };
    (cs.iter().map(|c| txt(c, "nome").to_owned()).collect(), ls.iter().map(|l| cs.iter().map(|c| if cru && c["tipo"] == "numero" && l["c"][txt(c, "id")].is_number() { l["c"][txt(c, "id")].to_string() } else { escrito(d, c, l) }).collect()).collect())
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn formas_antigas_viram_a_nova() {
        let d = conferir("tabela", &json!({"colunas":["A","B"],"linhas":[["1","2"],["3"]]})).unwrap(); assert_eq!(quadrada(&d, None, false), (vec!["A".into(), "B".into()], vec![vec!["1".into(), "2".into()], vec!["3".into(), String::new()]]));
        let d = conferir("kanban", &json!({"colunas":["X","Y"],"itens":[{"texto":"t","coluna":1}]})).unwrap(); assert_eq!(quadrada(&d, None, false).1, vec![vec!["t".to_owned(), "Y".into()]]);
        let d = conferir("progresso", &json!({"itens":[{"texto":"t","situacao":"Em risco","prazo":"2031-01-02","quem":""}]})).unwrap(); assert_eq!(quadrada(&d, None, false).1, vec![vec!["t".to_owned(), "Em risco".into(), String::new(), "02/01/2031".into()]]);
        assert!(conferir("progresso", &json!({"itens":[{"situacao":"qualquer"}]})).is_err());
    }
    #[test]
    fn celulas_por_tipo() {
        let c = |t: &str| json!({"id":"a","nome":"N","tipo":t,"grupo":"prioridade"}); let g = prontos(); let g = g.as_array().unwrap(); assert_eq!(valor(&c("numero"), g, &json!("1.234,5")).unwrap(), json!(1234.5)); assert_eq!(valor(&c("numero"), g, &json!("7")).unwrap(), json!(7)); assert!(valor(&c("numero"), g, &json!("abc")).is_err()); assert!(valor(&c("data"), g, &json!("99/99")).is_err()); assert_eq!(valor(&c("rotulo"), g, &json!("média")).unwrap(), json!("media"));
        let mut d = novo("progresso"); let l = linha(&mut d, None, &json!({"Item":"x","situação":"concluído"}), &Value::Null).unwrap(); assert_eq!(l["c"]["s"], "feito"); assert!(linha(&mut d, None, &json!({"Nada":1}), &Value::Null).is_err()); for t in GRADES { let n = novo(t); assert_eq!(conferir(t, &n).unwrap(), n) }
    }
}
