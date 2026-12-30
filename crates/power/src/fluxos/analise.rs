//! Números das execuções, regras de economia e recomendações.
use super::{estado_arq, expr, ler, le_exec, problemas, resumos, versoes};
use crate::{dados::banco::{agora, iso, lista}, loja::Loja, txt};
use anyhow::{bail, Result};
use serde_json::{json, Value};
use so_core::{s, save, Ctx};
use std::collections::BTreeMap;

const VIVO: [&str; 3] = ["executando", "aguardando", "na_fila"];
fn nomes(c: &Ctx, f: &str) -> Vec<String> { if f.is_empty() { Loja::new(c).listar().iter().map(|x| txt(x, "nome").to_owned()).collect() } else { vec![f.to_owned()] } }
/// Troca números e textos entre aspas por um sinal, para juntar erros iguais.
fn molde(m: &str) -> String { static R: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r#"'[^']*'|"[^"]*"|\d+"#).unwrap()); R.replace_all(m, "…").chars().take(200).collect() }
/// Uma regra de economia vale para cada execução com êxito: minutos poupados, valor por hora ou valor por execução.
fn economia(d: &Value, ok: usize) -> Value { let e = &d["economia"]; let m = e["minutos"].as_f64().unwrap_or(0.0) * ok as f64; let v = match txt(e, "tipo") { "hora" => m / 60.0 * e["valor"].as_f64().unwrap_or(0.0), "execucao" => ok as f64 * e["valor"].as_f64().unwrap_or(0.0), _ => 0.0 }; json!({"minutos": m, "valor": v}) }

pub fn analise(c: &Ctx, a: &Value) -> Result<Value> {
    let f = txt(a, "fluxo"); let n = a["dias"].as_u64().unwrap_or(7).clamp(1, 365); let lj = Loja::new(c); if !f.is_empty() { lj.ler(f)?; } let hoje = expr::data(&json!(&agora()[..10]))?; let corte = hoje - (n - 1) as f64; let dia = |s: f64| iso(s).chars().take(10).collect::<String>();
    let mut dias: BTreeMap<String, (usize, usize, usize, usize, f64)> = (0..n).map(|i| (dia(corte + i as f64), Default::default())).collect(); let mut er: BTreeMap<String, (usize, String, String, String)> = BTreeMap::new(); let mut ac: BTreeMap<String, (usize, usize, f64)> = BTreeMap::new(); let mut fl = vec![]; let (mut t, mut ok, mut fa, mut tot, mut eco) = (0, 0, 0, 0.0, (0.0, 0.0)); let mut fila = vec![]; let mut hier = vec![];
    for nm in nomes(c, f) {
        let d = lj.ler(&nm)?; let (mut t1, mut ok1, mut fa1, mut ms1) = (0, 0, 0, 0.0); for r in resumos(c, &nm, 2000) {
            let es = txt(&r, "estado").to_owned(); if VIVO.contains(&es.as_str()) { fila.push(r.clone()) } let Ok(i) = expr::data(&r["inicio"]) else { continue }; if i < corte { break } let ms = r["ms"].as_f64().unwrap_or(0.0); t1 += 1; let x = dias.entry(txt(&r, "inicio")[..10].to_owned()).or_default(); match es.as_str() { "ok" => { ok1 += 1; ms1 += ms; x.0 += 1 } "falha" => { fa1 += 1; x.1 += 1; let m = txt(&r, "mensagem"); let e = er.entry(molde(m)).or_insert((0, m.to_owned(), nm.clone(), txt(&r, "id").to_owned())); e.0 += 1 } _ => x.2 += 1 } x.3 += r["passos"].as_u64().unwrap_or(0) as usize; if es == "ok" { x.4 += economia(&d, 1)["minutos"].as_f64().unwrap_or(0.0) }
            if hier.len() < 200 && (!f.is_empty() || hier.len() < 100) { let v = le_exec(c, &nm, txt(&r, "id"))?; if !f.is_empty() { for p in lista(&v, "passos") { let q = ac.entry(txt(p, "nome").to_owned()).or_default(); q.0 += 1; q.1 += (p["estado"] == "falha") as usize; q.2 += p["ms"].as_f64().unwrap_or(0.0) } } hier.push(json!({"id": r["id"], "fluxo": nm, "estado": es, "inicio": r["inicio"], "ms": ms, "pai": if r["origem"]["tipo"] == "pai" { r["origem"].clone() } else { Value::Null }})) }
        }
        let e = economia(&d, ok1); eco.0 += e["minutos"].as_f64().unwrap_or(0.0); eco.1 += e["valor"].as_f64().unwrap_or(0.0); if t1 > 0 { fl.push(json!({"fluxo": nm, "total": t1, "ok": ok1, "falha": fa1, "media_ms": if ok1 > 0 { ms1 / ok1 as f64 } else { 0.0 }, "economia": e})) } t += t1; ok += ok1; fa += fa1; tot += ms1;
    }
    fl.sort_by(|a, b| b["total"].as_u64().cmp(&a["total"].as_u64())); let mut er: Vec<_> = er.into_values().collect(); er.sort_by(|a, b| b.0.cmp(&a.0)); let mut ac: Vec<_> = ac.into_iter().collect(); ac.sort_by(|a, b| b.1.0.cmp(&a.1.0)); let ids: std::collections::HashSet<String> = hier.iter().map(|h| txt(h, "id").to_owned()).collect(); for h in &mut hier { let p = txt(&h["pai"], "execucao").to_owned(); h["pai"] = if ids.contains(&p) { json!(p) } else { Value::Null } } hier.sort_by(|a, b| txt(b, "id").cmp(txt(a, "id")));
    Ok(json!({"dias": n, "total": t, "ok": ok, "falha": fa, "taxa_erro": if t > 0 { fa as f64 * 100.0 / t as f64 } else { 0.0 }, "media_ms": if ok > 0 { tot / ok as f64 } else { 0.0 }, "por_dia": dias.into_iter().map(|(k, x)| json!({"dia": k, "ok": x.0, "falha": x.1, "outras": x.2, "acoes": x.3, "minutos": x.4})).collect::<Vec<_>>(), "fluxos": fl, "erros": er.iter().take(20).map(|e| json!({"n": e.0, "mensagem": e.1, "fluxo": e.2, "id": e.3})).collect::<Vec<_>>(), "acoes": ac.iter().take(50).map(|(k, x)| json!({"nome": k, "n": x.0, "falhas": x.1, "media_ms": x.2 / x.0.max(1) as f64})).collect::<Vec<_>>(), "economia": {"minutos": eco.0, "valor": eco.1}, "agora": fila, "execucoes": hier}))
}
/// Grava ou tira a regra de economia. Não muda a definição que roda, então a autorização continua valendo.
pub fn economia_salvar(c: &Ctx, a: &Value) -> Result<Value> { let m = a["minutos"].as_f64().unwrap_or(0.0); let t = txt(a, "tipo"); let v = a["valor"].as_f64().unwrap_or(0.0); if !(0.0..=100_000.0).contains(&m) || !(0.0..=1e9).contains(&v) { bail!("use números de zero para cima") } if !["", "hora", "execucao"].contains(&t) { bail!("tipo é hora ou execucao") } Loja::new(c).editar(s(a, "fluxo")?, |d| { d["economia"] = if m == 0.0 && v == 0.0 { Value::Null } else { json!({"minutos": m, "tipo": t, "valor": v}) }; Ok(json!({"ok": true})) }) }

fn arq(c: &Ctx) -> std::path::PathBuf { c.dir.join("recomendacoes.json") }
/// Recomendações por tipo (erro, aviso, informacao) e categoria. As dispensadas ficam no histórico.
pub fn recomendacoes(c: &Ctx, _: &Value) -> Result<Value> {
    let fora = ler(&arq(c)).unwrap_or(json!({})); let lj = Loja::new(c); let mut o = vec![]; let hoje = expr::data(&json!(agora()))?; let mut poe = |nivel: &str, cat: &str, f: &str, tx: String, corrige: &str| { let id = format!("{cat}:{f}:{}", molde(&tx)); o.push(json!({"nivel": nivel, "categoria": cat, "fluxo": f, "texto": tx, "corrige": corrige, "dispensada": fora[&id], "id": id})) };
    for x in lj.listar() {
        let n = txt(&x, "nome"); let Ok(d) = lj.ler(n) else { continue }; let r = resumos(c, n, 20); let fim: Vec<&Value> = r.iter().filter(|r| !VIVO.contains(&txt(r, "estado"))).collect(); let fa = fim.iter().filter(|r| r["estado"] == "falha").count(); let e = ler(&estado_arq(c, n)).unwrap_or(Value::Null);
        if fim.len() >= 3 && fa * 2 >= fim.len() { poe("erro", "Confiabilidade", n, format!("Falhou em {fa} das últimas {} execuções: {}", fim.len(), txt(fim.iter().find(|r| r["estado"] == "falha").unwrap(), "mensagem")), "historico") }
        for p in problemas(c, n, &d) { match txt(&p, "nivel") { "erro" => poe("erro", "Montagem", n, txt(&p, "mensagem").to_owned(), "verificar"), "autorizar" => poe("aviso", "Segurança", n, "Espera a sua autorização para rodar".into(), "autorizar"), _ => {} } }
        if d["rascunho"] == true && versoes::em_uso(c, n).is_ok_and(|u| super::hash(&u) != super::hash(&d)) { poe("informacao", "Publicação", n, "Tem mudanças no rascunho que ainda não foram publicadas".into(), "publicar") }
        if e["ativo"] == true { if let Some(u) = r.first().and_then(|r| expr::data(&r["inicio"]).ok()).or_else(|| expr::data(&e["desde"]).ok()) { let q = (hoje - u) as i64; if q >= 60 { poe("aviso", "Uso", n, format!("Ligado e sem rodar há {q} dias. Com 90 dias, o app desliga"), "abrir") } } }
        let mut l = vec![]; super::motor::todas(lista(&d, "acoes"), &mut l); let rede = l.iter().any(|a| super::catalogo::acao(txt(a, "tipo")).is_some_and(|t| t["rede"] == true)); let trata = l.iter().any(|a| lista(a, "apos").iter().any(|x| x == "falha" || x == "tempo")); if rede && !trata { poe("informacao", "Confiabilidade", n, "Usa a rede e não tem uma ação para quando algo falhar".into(), "abrir") }
        if e["ativo"] == true && txt(&d["gatilho"], "tipo") == "recorrencia" && txt(&d["gatilho"]["params"], "unidade") == "segundo" { poe("informacao", "Desempenho", n, "Roda mais de uma vez por minuto. Um gatilho por evento gasta menos".into(), "abrir") }
        if !d["economia"].is_object() && fim.iter().filter(|r| r["estado"] == "ok").count() >= 10 { poe("informacao", "Economia", n, "Roda bastante. Diga quanto tempo ele poupa para ver a economia".into(), "economia") }
    }
    for x in super::web::conexoes(c, &json!({}))?.as_array().into_iter().flatten().filter(|x| x["estado"] == "erro") { poe("aviso", "Conexões", "", format!("A conexão “{}” precisa de atenção: {}", txt(x, "nome"), txt(x, "erro")), "conexoes") }
    let p = |x: &Value| match txt(x, "nivel") { "erro" => 0, "aviso" => 1, _ => 2 }; o.sort_by_key(|x| (!x["dispensada"].is_null(), p(x))); Ok(json!(o))
}
pub fn recomendacao_dispensar(c: &Ctx, a: &Value) -> Result<Value> { let mut v = ler(&arq(c)).filter(Value::is_object).unwrap_or(json!({})); let id = s(a, "id")?; if a["voltar"] == true { v.as_object_mut().unwrap().remove(id); } else { v[id] = json!(agora()) } save(&arq(c), v.to_string().as_bytes())?; Ok(json!({"ok": true})) }
