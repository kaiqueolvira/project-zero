//! Atualização incremental: a tabela é guardada em partes por data. A cada atualização só as partes recentes são lidas de novo; as antigas ficam e as que passam do prazo saem.
use super::*;
use chrono::{Datelike, Months, NaiveDate as D};

pub const INI: &str = "RangeStart"; pub const FIM: &str = "RangeEnd";
const UN: [&str; 4] = ["ano", "trimestre", "mes", "dia"];
fn chao(d: D, u: &str) -> D { let m = match u { "ano" => 1, "trimestre" => (d.month0() / 3) * 3 + 1, "mes" => d.month(), _ => return d }; D::from_ymd_opt(d.year(), m, 1).unwrap_or(d) }
fn soma(d: D, n: i64, u: &str) -> D { let k = match u { "ano" => 12, "trimestre" => 3, "mes" => 1, _ => return d + chrono::Duration::days(n) }; let m = Months::new((n * k).unsigned_abs() as u32); (if n < 0 { d.checked_sub_months(m) } else { d.checked_add_months(m) }).unwrap_or(d) }
fn dia(x: &Value) -> Option<D> { D::parse_from_str(x.as_str()?.get(..10)?, "%Y-%m-%d").ok() }
/// Períodos da política em `hoje`: (de, até, entra na atualização). A parte antiga usa os maiores blocos que cabem.
pub fn periodos(p: &Value, hoje: D) -> Vec<(D, D, bool)> {
    let (ug, ua) = (txt(p, "guardar_unidade"), txt(p, "atualizar_unidade")); let (ng, na) = (p["guardar"].as_i64().unwrap_or(1).max(1), p["atualizar"].as_i64().unwrap_or(1).max(1));
    let fim = if p["so_completos"] == true { chao(hoje, ua) } else { soma(chao(hoje, ua), 1, ua) }; let corte = soma(fim, -na, ua); let ini = soma(chao(hoje, ug), -ng, ug).min(corte);
    let maior = UN.iter().position(|u| *u == ug).unwrap_or(0); let (mut o, mut x) = (vec![], ini);
    while x < corte { let Some(ate) = UN[maior..].iter().map(|u| (chao(x, u), soma(x, 1, u))).find(|(c, a)| *c == x && *a <= corte).map(|y| y.1) else { break }; o.push((x, ate, false)); x = ate }
    while x < fim { let a = soma(x, 1, ua); o.push((x, a, true)); x = a } o
}
/// Relatório com os dois parâmetros na faixa pedida.
fn na_faixa(doc: &Value, de: D, ate: Option<D>) -> Value {
    let mut d = doc.clone(); for q in arr(&mut d, "consultas") { let Some(v) = (match txt(q, "nome") { INI => Some(de), FIM => Some(ate.unwrap_or(D::from_ymd_opt(9999, 12, 31).unwrap_or(de))), _ => None }) else { continue };
        q["fonte"]["valor"] = if txt(&q["fonte"], "tipo_dado") == "inteiro" { json!(v.year() as i64 * 10000 + v.month() as i64 * 100 + v.day() as i64) } else if txt(&q["fonte"], "tipo_dado") == "data" { json!(v.to_string()) } else { json!(format!("{v}T00:00:00")) } } d
}
/// Muda quando a consulta muda: as partes guardadas de uma consulta diferente não servem.
fn marca(q: &Value) -> String { use std::hash::{Hash, Hasher}; let mut f = q["fonte"].clone(); if let Some(o) = f.as_object_mut() { o.remove("id"); } let mut h = std::collections::hash_map::DefaultHasher::new(); format!("{f}{}", q["etapas"]).hash(&mut h); format!("{:x}", h.finish()) }
fn le(dir: &std::path::Path, id: &str) -> Result<Tab> { tb::reler(&serde_json::from_slice(&std::fs::read(dir.join("fontes").join(so_core::safe_name(id)?)).context("uma parte da tabela não está mais guardada")?)?) }
fn junta(mut a: Tab, b: Tab) -> Result<Tab> { if a.cols != b.cols { bail!("as partes têm colunas diferentes; atualize a tabela inteira") } a.rows.extend(b.rows); Ok(a) }
/// Tabela montada das partes guardadas, mais a parte ao vivo quando pedida. None: sem política ou ainda sem partes.
pub fn tabela(doc: &Value, q: &Value, dir: &std::path::Path) -> Option<Result<Tab>> {
    let p = &doc["config_tabelas"][txt(q, "nome")]["incremental"]; let ps = p["partes"].as_array().filter(|l| !l.is_empty())?; if txt(p, "marca") != marca(q) { return None }
    let roda = || -> Result<Tab> { let mut t: Option<Tab> = None; for x in ps { let y = le(dir, txt(x, "id"))?; t = Some(match t { Some(t) => junta(t, y)?, None => y }) }
        let mut t = t.ok_or_else(|| anyhow!("sem partes"))?; if p["tempo_real"] == true { if let Some(f) = ps.last().and_then(|x| dia(&x["ate"])) { t = junta(t, (*modelo::avaliar(&na_faixa(doc, f, None), txt(q, "nome"), usize::MAX, dir)?).clone())? } } Ok(t) }; Some(roda())
}
fn maximo(t: &Tab, c: &str) -> Result<Value> { let k = t.col(c)?; Ok(t.rows.iter().map(|r| &r[k]).filter(|v| !v.vazio()).max_by(|a, b| tb::ord(a, b)).map_or(Value::Null, |v| v.js())) }
/// Aplica a política a uma tabela. Devolve o que foi lido, mantido, juntado e descartado.
pub fn aplica(c: &Ctx, d: &mut Value, nome: &str, hoje: D, tudo: bool) -> Result<Value> {
    let q = modelo::consulta(d, nome)?.clone(); let p = d["config_tabelas"][nome]["incremental"].clone(); let mk = marca(&q); let det = txt(&p, "detectar"); let velhas: Vec<Value> = if tudo || txt(&p, "marca") != mk { vec![] } else { lista(&p, "partes").to_vec() };
    let faixa = |x: &Value| dia(&x["de"]).zip(dia(&x["ate"])); let agora = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(); let (mut o, mut lidas, mut iguais, mut juntas, mut usadas) = (vec![], 0, 0, 0, std::collections::HashSet::new());
    let grava = |t: &Tab, de: D, ate: D| -> Result<Value> { let m = if det.is_empty() { Value::Null } else { maximo(t, det)? }; Ok(json!({"de": de.to_string(), "ate": ate.to_string(), "id": guarda_fonte(c, tb::guardar(t).to_string().as_bytes())?, "linhas": t.rows.len(), "quando": agora, "maximo": m})) };
    for (de, ate, dentro) in periodos(&p, hoje) {
        let igual_ = velhas.iter().find(|x| faixa(x) == Some((de, ate)));
        if !dentro { if let Some(x) = igual_ { usadas.insert(txt(x, "id").to_owned()); o.push(x.clone()); continue }
            // partes menores que cobrem o período inteiro viram uma só, sem ir à fonte
            let mut l: Vec<&Value> = velhas.iter().filter(|x| faixa(x).is_some_and(|f| f.0 >= de && f.1 <= ate)).collect(); l.sort_by_key(|x| faixa(x)); let mut x = de; for y in &l { if let Some(f) = faixa(y) { if f.0 == x { x = f.1 } } }
            if !l.is_empty() && x == ate { let mut t = le(&c.dir, txt(l[0], "id"))?; for y in &l[1..] { t = junta(t, le(&c.dir, txt(y, "id"))?)? } for y in &l { usadas.insert(txt(y, "id").to_owned()); } juntas += l.len(); o.push(grava(&t, de, ate)?); continue } }
        let t = modelo::avaliar(&na_faixa(d, de, Some(ate)), nome, usize::MAX, &c.dir)?;
        if let Some(x) = igual_.filter(|_| !det.is_empty()) { usadas.insert(txt(x, "id").to_owned()); if x["maximo"] == maximo(&t, det)? { iguais += 1; o.push(x.clone()); continue } } else if let Some(x) = igual_ { usadas.insert(txt(x, "id").to_owned()); }
        lidas += 1; o.push(grava(&t, de, ate)?)
    }
    let fora = velhas.iter().filter(|x| !usadas.contains(txt(x, "id"))).count(); let n: u64 = o.iter().filter_map(|x| x["linhas"].as_u64()).sum(); let x = &mut d["config_tabelas"][nome]["incremental"]; x["partes"] = json!(o); x["marca"] = json!(mk);
    Ok(json!({"tabela": nome, "partes": o.len(), "lidas": lidas, "sem_mudanca": iguais, "juntadas": juntas, "descartadas": fora, "linhas": n}))
}
/// Chamada pela atualização: todas as tabelas com política, ou só as pedidas.
pub fn todas(c: &Ctx, d: &mut Value, so: &[Value]) -> (Vec<Value>, Vec<Value>) {
    let ns: Vec<String> = lista(d, "consultas").iter().filter(|q| if so.is_empty() { q["atualizar"] != false } else { so.contains(&q["nome"]) }).map(|q| txt(q, "nome").to_owned()).filter(|n| d["config_tabelas"][n]["incremental"].is_object()).collect(); let (mut ok, mut er) = (vec![], vec![]);
    for n in ns { match aplica(c, d, &n, chrono::Local::now().date_naive(), false) { Ok(v) => ok.push(v), Err(e) => er.push(json!({"onde": n, "erro": format!("{e:#}")})) } } (ok, er)
}
pub fn salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let t = s(a, "tabela")?; Loja::new(c).editar(rel(a)?, |d| {
        let q = modelo::consulta(d, t).map_err(|_| anyhow!("só tabelas que vêm de uma consulta podem ter atualização incremental"))?.clone(); let t = txt(&q, "nome").to_owned(); if a["excluir"] == true { if let Some(o) = d["config_tabelas"][&t].as_object_mut() { o.remove("incremental"); } return Ok(json!({"ok": true})) }
        for k in ["guardar_unidade", "atualizar_unidade"] { if !UN.contains(&txt(a, k)) { bail!("{k}: use dia, mes, trimestre ou ano") } } let n = |k: &str| a[k].as_i64().filter(|n| (1..=36500).contains(n)).ok_or_else(|| anyhow!("{k}: informe um número a partir de 1")); let (g, r) = (n("guardar")?, n("atualizar")?);
        let hoje = chrono::Local::now().date_naive(); if soma(hoje, -g, txt(a, "guardar_unidade")) > soma(hoje, -r, txt(a, "atualizar_unidade")) { bail!("o período guardado precisa ser maior que o período atualizado") }
        let antes = modelo::avaliar(d, &t, usize::MAX, &c.dir)?; let col = |k: &str| -> Result<(String, String)> { let i = antes.col(txt(a, k))?; if !antes.tipos[i].starts_with("data") { bail!("{} não é uma coluna de data", txt(a, k)) } Ok((antes.cols[i].clone(), antes.tipos[i].clone())) }; let det = if txt(a, "detectar").is_empty() { String::new() } else { col("detectar")?.0 };
        // parâmetros e filtro são criados quando a consulta ainda não os usa
        let us = passos::parametros_usados(d, &q); let tem = |n: &str| us.iter().any(|x| x == n);
        if !tem(INI) || !tem(FIM) { if txt(a, "coluna").is_empty() { bail!("a consulta não usa {INI} e {FIM}: escolha a coluna de data para criar o filtro") } let (cn, tp) = col("coluna")?; let tp = if tp == "data" { "data" } else { "datahora" }; let v = |x: D| if tp == "data" { json!(x.to_string()) } else { json!(format!("{x}T00:00:00")) };
            for (nm, x) in [(INI, soma(chao(hoje, txt(a, "guardar_unidade")), -g, txt(a, "guardar_unidade"))), (FIM, soma(hoje, 1, "dia"))] { match modelo::consulta(d, nm) { Ok(p) if txt(&p["fonte"], "tipo") == "parametro" => {} Ok(_) => bail!("'{nm}' já existe e não é um parâmetro"), Err(_) => arr(d, "consultas").push(json!({"nome": nm, "fonte": {"tipo": "parametro", "tipo_dado": tp, "valor": v(x), "obrigatorio": true, "lista": []}, "etapas": [], "carregar": false, "descricao": "Limite usado pela atualização incremental"})) } }
            for x in arr(d, "consultas") { if txt(x, "nome") == t { let mut e = lista(x, "etapas").to_vec(); e.push(json!({"tipo": "filtrar", "regras": [{"coluna": cn, "op": ">=", "valor_nome": INI}, {"coluna": cn, "op": "<", "valor_nome": FIM, "liga": "e"}]})); passos::arruma(x, &e) } } modelo::avaliar(d, &t, usize::MAX, &c.dir)?; }
        if !d["config_tabelas"][&t].is_object() { d["config_tabelas"][&t] = json!({}) } let x = &mut d["config_tabelas"][&t]["incremental"]; let mut v = json!({"guardar": g, "guardar_unidade": a["guardar_unidade"], "atualizar": r, "atualizar_unidade": a["atualizar_unidade"], "so_completos": a["so_completos"] == true, "tempo_real": a["tempo_real"] == true && a["so_completos"] != true, "detectar": det}); for k in ["partes", "marca"] { if !x[k].is_null() { v[k] = x[k].clone() } } *x = v;
        aplica(c, d, &t, hoje, a["tudo"] == true)
    })
}
pub fn ver(c: &Ctx, a: &Value) -> Result<Value> {
    let d = doc(c, a)?; let t = s(a, "tabela")?; let q = modelo::consulta(&d, t)?; let mut p = d["config_tabelas"][txt(q, "nome")]["incremental"].clone(); let us = passos::parametros_usados(&d, q); let pronta = [INI, FIM].iter().all(|n| us.iter().any(|x| x == n)); let velha = p.is_object() && txt(&p, "marca") != marca(q); if let Some(o) = p.as_object_mut() { o.remove("marca"); }
    let t = modelo::avaliar(&d, txt(q, "nome"), usize::MAX, &c.dir)?; Ok(json!({"politica": p, "filtro_pronto": pronta, "consulta_mudou": velha, "datas": t.cols.iter().zip(&t.tipos).filter(|x| x.1.starts_with("data")).map(|x| x.0).collect::<Vec<_>>()}))
}
