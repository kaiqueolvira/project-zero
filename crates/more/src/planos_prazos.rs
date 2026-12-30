//! Planos: dias úteis, dependências, subtarefas, caminho crítico e carga por pessoa.
use crate::base::*;
use anyhow::{bail, Result};
use chrono::{Datelike, Duration, NaiveDate};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

/// Dias de trabalho: da semana (0 = domingo) menos as folgas.
#[derive(Clone)] pub struct Cal { dias: [bool; 7], folgas: HashSet<NaiveDate> }
impl Cal {
    fn de(v: &Value) -> Cal { let mut dias = [false; 7]; let l = linhas(v, "dias"); if l.is_empty() { dias[1..6].fill(true) } for d in l { if let Some(d) = d.as_u64().filter(|d| *d < 7) { dias[d as usize] = true } } Cal { dias, folgas: linhas(v, "folgas").iter().filter_map(|d| data(d.as_str()?).ok()).collect() } }
    pub fn util(&self, d: NaiveDate) -> bool { self.dias[d.weekday().num_days_from_sunday() as usize] && !self.folgas.contains(&d) }
    /// O próprio dia, se for de trabalho, ou o seguinte (ou anterior, com `tras`).
    pub fn acha(&self, mut d: NaiveDate, tras: bool) -> NaiveDate { for _ in 0..800 { if self.util(d) { break } d += Duration::days(if tras { -1 } else { 1 }) } d }
    /// Anda `n` dias de trabalho a partir de `d`.
    pub fn anda(&self, d: NaiveDate, n: i64) -> NaiveDate { let mut d = self.acha(d, n < 0); for _ in 0..n.abs() { d = self.acha(d + Duration::days(n.signum()), n < 0) } d }
    /// Quantos dias de trabalho há entre os dois, contando as pontas.
    pub fn conta(&self, a: NaiveDate, b: NaiveDate) -> i64 { let mut n = 0; let mut d = a; while d <= b && n < 20000 { if self.util(d) { n += 1 } d += Duration::days(1) } n }
}
pub fn cal_plano(p: &Value) -> Cal { Cal::de(&p["calendario"]) }
/// Com calendário de pessoas, um dia vale se ao menos um responsável trabalha nele.
pub fn cal_de(v: &Value, p: &Value, x: &Value) -> Cal {
    let mut c = cal_plano(p); if x["cal_pessoas"] == false { return c }
    let ps: Vec<Cal> = linhas(x, "pessoas").iter().filter_map(|n| v["agendas"].get(n.as_str()?)).map(Cal::de).collect(); if ps.is_empty() || ps.len() < linhas(x, "pessoas").len() { return c }
    for d in 0..7 { c.dias[d] &= ps.iter().any(|q| q.dias[d]) } let f: Vec<NaiveDate> = ps[0].folgas.iter().filter(|d| ps.iter().all(|q| q.folgas.contains(d) || !q.dias[d.weekday().num_days_from_sunday() as usize])).copied().collect(); c.folgas.extend(f); c
}
pub fn dia(x: &Value, k: &str) -> Option<NaiveDate> { x[k].as_str().and_then(|d| data(d).ok()) }
/// Fim usado nos cálculos: o término previsto ou, sem ele, o vencimento.
pub fn fim(x: &Value) -> Option<NaiveDate> { dia(x, "fim").or_else(|| dia(x, "vence")) }
pub fn com_filhas(cs: &[&Value]) -> HashSet<String> { let ids: HashSet<&str> = cs.iter().map(|x| txt(x, "id")).collect(); cs.iter().filter_map(|x| x["pai"].as_str()).filter(|p| ids.contains(p)).map(str::to_owned).collect() }
/// Ordem da grade: cada tarefa seguida das filhas. Devolve (id, nível).
pub fn ordem(cs: &[&Value]) -> Vec<(String, usize)> {
    let ids: HashSet<&str> = cs.iter().map(|x| txt(x, "id")).collect(); let mut f: HashMap<&str, Vec<&str>> = HashMap::new(); for x in cs { let p = x["pai"].as_str().filter(|p| ids.contains(p)).unwrap_or(""); f.entry(p).or_default().push(txt(x, "id")) }
    let mut o = vec![]; let mut pilha: Vec<(&str, usize)> = f.get("").into_iter().flatten().rev().map(|i| (*i, 0)).collect(); while let Some((i, n)) = pilha.pop() { o.push((i.to_owned(), n)); if n < 50 { pilha.extend(f.get(i).into_iter().flatten().rev().map(|k| (*k, n + 1))) } } o
}
fn ancestrais<'a>(m: &HashMap<&'a str, &'a Value>, i: &'a str) -> Vec<&'a str> { let mut o = vec![i]; let mut p = m.get(i).and_then(|x| x["pai"].as_str()); while let Some(q) = p { if o.contains(&q) || !m.contains_key(q) { break } o.push(q); p = m[q]["pai"].as_str() } o }

/// Recalcula o plano: sucessoras andam com as antecessoras e a tarefa-resumo soma as filhas.
pub fn agendar(v: &mut Value, pid: &str) -> Result<()> {
    let p = ver(v, "planos", pid)?.clone(); let foto: Vec<Value> = linhas(v, "cartoes").iter().filter(|x| x["plano"] == pid).cloned().collect(); let refs: Vec<&Value> = foto.iter().collect(); let pais = com_filhas(&refs);
    if pais.is_empty() && foto.iter().all(|x| linhas(x, "depende").is_empty() && x["duracao"].is_null()) { return Ok(()) }
    let m: HashMap<&str, &Value> = foto.iter().map(|x| (txt(x, "id"), x)).collect(); let mut entra: HashMap<&str, usize> = m.keys().map(|k| (*k, 0)).collect(); let mut sai: HashMap<&str, Vec<&str>> = HashMap::new(); let mut deps: HashMap<&str, Vec<&Value>> = HashMap::new();
    for x in &foto { let i = txt(x, "id"); if let Some(q) = x["pai"].as_str().and_then(|q| m.get_key_value(q)).map(|k| *k.0) { sai.entry(i).or_default().push(q); *entra.get_mut(q).unwrap() += 1 }
        // O que vale para o resumo vale para as filhas dele.
        for a in ancestrais(&m, i) { for d in linhas(m[a], "depende") { if let Some((k, _)) = m.get_key_value(txt(d, "id")) { sai.entry(k).or_default().push(i); *entra.get_mut(i).unwrap() += 1; deps.entry(i).or_default().push(d) } } } }
    let mut fila: VecDeque<&str> = foto.iter().map(|x| txt(x, "id")).filter(|i| entra[i] == 0).collect(); let mut novo: HashMap<String, Value> = HashMap::new(); let mut n = 0;
    while let Some(i) = fila.pop_front() { n += 1; let mut x = m[i].clone();
        if pais.contains(i) { let fs: Vec<&Value> = foto.iter().filter(|y| y["pai"] == i).map(|y| &novo[txt(y, "id")]).collect(); let c = cal_plano(&p); let a = fs.iter().filter_map(|y| dia(y, "inicio").or_else(|| fim(y))).min(); let b = fs.iter().filter_map(|y| fim(y).or_else(|| dia(y, "inicio"))).max();
            x["inicio"] = a.map(|d| json!(d.to_string())).unwrap_or(Value::Null); x["fim"] = b.map(|d| json!(d.to_string())).unwrap_or(Value::Null); x["duracao"] = match (a, b) { (Some(a), Some(b)) => json!(c.conta(a, b)), _ => Value::Null }; x["marco"] = json!(false); x["minimo"] = Value::Null;
            let e: f64 = fs.iter().map(|y| num(y, "esforco", 0.)).sum(); x["esforco"] = if e > 0. { json!(e) } else { Value::Null };
            let peso = |y: &Value| num(y, "duracao", 1.).max(1.); let t: f64 = fs.iter().map(|y| peso(y)).sum(); let pc = (fs.iter().map(|y| peso(y) * num(y, "pct", 0.)).sum::<f64>() / t).round(); x["pct"] = json!(pc as i64); let pr = if pc >= 100. { "feito" } else if pc > 0. { "andamento" } else { "nao" }; if x["progresso"] != pr { x["progresso"] = json!(pr); x["feito_em"] = if pr == "feito" { json!(agora()) } else { Value::Null } }
        } else { let c = cal_de(v, &p, &x); let marco = sim(&x, "marco"); let mut dur = if marco { 0 } else { x["duracao"].as_f64().map(|d| d as i64).unwrap_or(-1) };
            let mut ini: Option<NaiveDate> = None; let mut preso = false;
            for d in deps.get(i).into_iter().flatten() { let q = &novo[txt(d, "id")]; let (qi, qf) = (dia(q, "inicio").or_else(|| fim(q)), fim(q).or_else(|| dia(q, "inicio"))); let (Some(qi), Some(qf)) = (qi, qf) else { continue }; let at = d["atraso"].as_i64().unwrap_or(0); if dur < 0 { dur = match (dia(&x, "inicio"), fim(&x)) { (Some(a), Some(b)) if b >= a => c.conta(a, b).max(1), _ => 1 } } let volta = (dur - 1).max(0);
                let s = match txt(d, "tipo") { "II" => c.anda(qi, at), "TT" => c.anda(c.anda(qf, at), -volta), "IT" => c.anda(c.anda(qi, at), -volta), _ => { let q0 = c.acha(qf, true); let k = at + i64::from(!marco); if k == 0 { q0 } else { c.anda(q0, k) } } }; ini = Some(ini.map_or(s, |i| i.max(s))); preso = true }
            if preso { if let Some(mn) = dia(&x, "minimo") { ini = ini.map(|i| i.max(mn)) } } else { ini = dia(&x, "inicio") }
            if let (Some(i0), true) = (ini, dur >= 0) { let a = c.acha(i0, false); let b = if dur <= 1 { a } else { c.anda(a, dur - 1) }; x["inicio"] = json!(a.to_string()); x["fim"] = json!(b.to_string()); x["duracao"] = json!(dur); } }
        for q in sai.get(i).into_iter().flatten() { let e = entra.get_mut(q).unwrap(); *e -= 1; if *e == 0 { fila.push_back(q) } } novo.insert(i.to_owned(), x); }
    if n < foto.len() { bail!("isso faria as tarefas dependerem umas das outras em círculo") }
    for x in tab(v, "cartoes") { if let Some(y) = novo.remove(txt(x, "id")) { *x = y } } Ok(())
}

/// Folga de cada tarefa em dias de trabalho. Zero = caminho crítico.
pub fn folgas(p: &Value, cs: &[&Value]) -> HashMap<String, i64> {
    let pais = com_filhas(cs); let m: HashMap<&str, &Value> = cs.iter().map(|x| (txt(x, "id"), *x)).collect(); let c = cal_plano(p); let fl: Vec<&Value> = cs.iter().copied().filter(|x| !pais.contains(txt(x, "id")) && dia(x, "inicio").is_some() && fim(x).is_some()).collect(); if fl.is_empty() { return HashMap::new() }
    let base = fl.iter().filter_map(|x| dia(x, "inicio")).min().unwrap(); let pos = |x: &Value| { let a = c.conta(base, dia(x, "inicio").unwrap()) - 1; let d = if sim(x, "marco") { 0 } else { c.conta(dia(x, "inicio").unwrap(), fim(x).unwrap()).max(1) }; if d == 0 { (a + 1, 0) } else { (a, d) } };
    let t: HashMap<&str, (i64, i64)> = fl.iter().map(|x| (txt(x, "id"), pos(x))).collect(); let ult = t.values().map(|(a, d)| a + d).max().unwrap(); let folhas_de = |i: &str| -> Vec<&str> { fl.iter().map(|x| txt(x, "id")).filter(|k| ancestrais(&m, k).contains(&i)).collect() };
    let mut arestas: Vec<(&str, &str, String, i64)> = vec![]; for x in cs { for d in linhas(x, "depende") { for a in folhas_de(txt(d, "id")) { for b in folhas_de(txt(x, "id")) { arestas.push((a, b, txt(d, "tipo").to_owned(), d["atraso"].as_i64().unwrap_or(0))) } } } }
    let mut tarde: HashMap<&str, i64> = t.keys().map(|k| (*k, ult)).collect();
    for _ in 0..=fl.len() { let mut mudou = false; for (a, b, tp, at) in &arestas { let (da, db, lb) = (t[a].1, t[b].1, tarde[b]); let l = match tp.as_str() { "II" => lb - db - at + da, "TT" => lb - at, "IT" => lb - at + da, _ => lb - db - at }; if l < tarde[a] { tarde.insert(a, l); mudou = true } } if !mudou { break } }
    t.iter().map(|(k, (a, d))| ((*k).to_owned(), (tarde[k] - a - d).max(0))).collect()
}

/// "3TI+2d; 5" (ou FS, SS, FF, SF) em dependências, pelo número da linha na grade.
pub fn ler_depende(t: &str, ord: &[(String, usize)]) -> Result<Value> {
    let mut o = vec![]; for p in t.split([';', ',']).map(str::trim).filter(|p| !p.is_empty()) { let ruim = || anyhow::anyhow!("não entendi '{p}'. Use o número da linha, como 3 ou 3TI+2d"); let q: String = p.to_uppercase().split_whitespace().collect(); let k = q.find(|c: char| !c.is_ascii_digit()).unwrap_or(q.len()); let n: usize = q[..k].parse().map_err(|_| ruim())?; let r = &q[k..];
        let (tp, r) = if r.is_empty() || r.starts_with(['+', '-']) { ("TI", r) } else { let s = r.get(..2).ok_or_else(ruim)?; (match s { "TI" | "FS" => "TI", "II" | "SS" => "II", "TT" | "FF" => "TT", "IT" | "SF" => "IT", _ => return Err(ruim()) }, &r[2..]) };
        let at: i64 = if r.is_empty() { 0 } else { r.trim_end_matches('D').parse().map_err(|_| ruim())? }; if at.abs() > 3650 { return Err(ruim()) } let i = ord.get(n.wrapping_sub(1)).ok_or_else(|| anyhow::anyhow!("não há linha {n}"))?; o.push(json!({"id":i.0,"tipo":tp,"atraso":at})) } Ok(json!(o))
}

/// Horas por pessoa e dia. Sem ajuste manual, o esforço se divide por igual.
pub fn carga(v: &Value, p: &Value, x: &Value) -> BTreeMap<String, BTreeMap<String, f64>> {
    let ps: Vec<&str> = linhas(x, "pessoas").iter().filter_map(Value::as_str).collect(); let mut o = BTreeMap::new(); let (Some(a), Some(b)) = (dia(x, "inicio").or_else(|| fim(x)), fim(x).or_else(|| dia(x, "inicio"))) else { return o };
    let c = cal_de(v, p, x); let mut ds: Vec<NaiveDate> = vec![]; let mut d = a; while d <= b && ds.len() < 2000 { if c.util(d) { ds.push(d) } d += Duration::days(1) } if ds.is_empty() { ds.push(b) } if ps.is_empty() { return o }
    let hd = num(&p["calendario"], "horas", 8.); let total = x["esforco"].as_f64().unwrap_or(if sim(x, "marco") { 0. } else { hd * ds.len() as f64 }); let cada = total / ps.len() as f64 / ds.len() as f64;
    for n in ps { o.insert(n.to_owned(), match x["atrib"].get(n).and_then(Value::as_object) { Some(m) => m.iter().filter_map(|(d, h)| Some((d.clone(), h.as_f64()?))).collect(), None => ds.iter().map(|d| (d.to_string(), cada)).collect() }); } o
}
pub fn horas(m: &BTreeMap<String, BTreeMap<String, f64>>) -> f64 { m.values().flat_map(|d| d.values()).sum() }

#[cfg(test)]
mod testes { use super::*;
    fn t(i: &str, ini: &str, dur: i64, dep: Value) -> Value { json!({"id":i,"plano":"p","titulo":i,"inicio":if ini.is_empty() { Value::Null } else { json!(ini) },"duracao":dur,"depende":dep,"pessoas":[],"progresso":"nao","pct":0}) }
    fn g(cs: Value) -> Value { let mut v = json!({"planos":[{"id":"p"}],"cartoes":cs}); agendar(&mut v, "p").unwrap(); v }
    fn d<'a>(v: &'a Value, i: usize) -> (&'a str, &'a str) { (txt(&v["cartoes"][i], "inicio"), txt(&v["cartoes"][i], "fim")) }
    // 2030-01-04 é uma sexta.
    #[test] fn dependencias() {
        let v = g(json!([t("a", "2030-01-04", 2, json!([])), t("ti", "", 3, json!([{"id":"a","tipo":"TI","atraso":0}])), t("ti2", "", 1, json!([{"id":"a","tipo":"TI","atraso":2}])), t("ii", "", 2, json!([{"id":"a","tipo":"II","atraso":1}])), t("tt", "", 2, json!([{"id":"a","tipo":"TT","atraso":0}])), t("it", "", 2, json!([{"id":"ti","tipo":"IT","atraso":0}])), t("ad", "", 1, json!([{"id":"a","tipo":"TI","atraso":-1}]))]));
        assert_eq!(d(&v, 0), ("2030-01-04", "2030-01-07")); assert_eq!(d(&v, 1), ("2030-01-08", "2030-01-10")); assert_eq!(d(&v, 2), ("2030-01-10", "2030-01-10")); assert_eq!(d(&v, 3), ("2030-01-07", "2030-01-08")); assert_eq!(d(&v, 4), ("2030-01-04", "2030-01-07")); assert_eq!(d(&v, 5), ("2030-01-07", "2030-01-08")); assert_eq!(d(&v, 6), ("2030-01-07", "2030-01-07"));
        let mut c = json!({"planos":[{"id":"p"}],"cartoes":[t("a", "2030-01-04", 1, json!([{"id":"b","tipo":"TI","atraso":0}])), t("b", "", 1, json!([{"id":"a","tipo":"TI","atraso":0}]))]}); assert!(agendar(&mut c, "p").is_err());
    }
    #[test] fn resumo_e_critico() {
        let mut b = t("b", "2030-01-07", 5, json!([])); b["pai"] = json!("r"); b["pct"] = json!(100); b["esforco"] = json!(10); let mut c = t("c", "2030-01-07", 5, json!([])); c["pai"] = json!("r"); c["esforco"] = json!(6); let v = g(json!([t("r", "", 1, json!([])), b, c, t("z", "", 2, json!([{"id":"r","tipo":"TI","atraso":0}])), t("solta", "2030-01-07", 1, json!([]))]));
        assert_eq!(d(&v, 0), ("2030-01-07", "2030-01-11")); assert_eq!(v["cartoes"][0]["pct"], 50); assert_eq!(v["cartoes"][0]["esforco"], 16.); assert_eq!(d(&v, 3).0, "2030-01-14"); let l: Vec<&Value> = linhas(&v, "cartoes").iter().collect(); let f = folgas(&v["planos"][0], &l); assert_eq!((f["b"], f["z"], f["solta"]), (0, 0, 6));
        assert_eq!(ordem(&l).iter().map(|x| x.1).collect::<Vec<_>>(), [0, 1, 1, 0, 0]); assert_eq!(ler_depende("2; 3fs+10d; 1II-1", &ordem(&l)).unwrap(), json!([{"id":"b","tipo":"TI","atraso":0},{"id":"c","tipo":"TI","atraso":10},{"id":"r","tipo":"II","atraso":-1}])); assert!(ler_depende("99", &ordem(&l)).is_err() && ler_depende("2XX", &ordem(&l)).is_err());
    }
    #[test] fn calendarios() {
        let mut x = t("a", "2030-01-04", 2, json!([])); x["pessoas"] = json!(["Ana"]); let mut v = json!({"planos":[{"id":"p","calendario":{"dias":[1,2,3,4,5,6],"horas":8}}],"agendas":{"Ana":{"dias":[1,2,3,4,5],"folgas":["2030-01-07"]}},"cartoes":[x]}); agendar(&mut v, "p").unwrap(); assert_eq!(d(&v, 0).1, "2030-01-08"); v["cartoes"][0]["cal_pessoas"] = json!(false); agendar(&mut v, "p").unwrap(); assert_eq!(d(&v, 0).1, "2030-01-05");
        let c = carga(&v, &v["planos"][0], &v["cartoes"][0]); assert_eq!(horas(&c), 16.); assert_eq!(c["Ana"].len(), 2);
    }
}
