//! Coluna de exemplos: procura a expressão M mais simples que explica o que a pessoa digitou.
use super::{m::ler::{cita, texto_m}, tabela::{date, Tab, V}};
use chrono::{Datelike, Timelike};

type At = (String, Vec<String>, u32);
const MESES: [&str; 12] = ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"];
const DIAS: [&str; 7] = ["domingo", "segunda-feira", "terça-feira", "quarta-feira", "quinta-feira", "sexta-feira", "sábado"];
fn prop(s: &str) -> String { let mut p = true; s.chars().map(|c| { let r = if p { c.to_uppercase().to_string() } else { c.to_lowercase().to_string() }; p = !c.is_alphanumeric(); r }).collect() }
fn campo(c: &str) -> String { format!("[{}]", cita(c)) }

/// Pedaços possíveis de cada coluna nas linhas dos exemplos: (expressão, valor por linha, custo).
fn atomos(t: &Tab, so: &[String], l: &[usize]) -> Vec<At> {
    let mut o: Vec<At> = vec![];
    for (i, c) in t.cols.iter().enumerate() {
        if !so.is_empty() && !so.contains(c) || ["tabela", "lista", "registro", "funcao", "binario"].contains(&&*t.tipos[i]) { continue } let f = campo(c); let vs: Vec<&V> = l.iter().map(|&r| &t.rows[r][i]).collect(); if vs.iter().any(|v| matches!(v, V::Null | V::Err(_))) { continue }
        let mut poe = |e: String, v: Vec<String>, k: u32| if v.iter().all(|x| !x.is_empty()) { o.push((e, v, k)) };
        if vs.iter().all(|v| matches!(v, V::Date(_))) { let ds: Vec<_> = vs.iter().map(|v| if let V::Date(d) = v { date(*d) } else { unreachable!() }).collect(); let mut p = |e: &str, k: u32, g: &dyn Fn(&chrono::NaiveDateTime) -> String| poe(e.replace('§', &f), ds.iter().map(g).collect(), k);
            p("Text.From(§)", 1, &|d| if d.time() == chrono::NaiveTime::MIN { d.format("%d/%m/%Y").to_string() } else { d.format("%d/%m/%Y %H:%M:%S").to_string() }); p("Text.From(Date.Year(§))", 2, &|d| d.year().to_string()); p("Text.From(Date.Month(§))", 3, &|d| d.month().to_string()); p("Text.From(Date.Day(§))", 4, &|d| d.day().to_string()); p("Text.PadStart(Text.From(Date.Month(§)), 2, \"0\")", 4, &|d| format!("{:02}", d.month())); p("Text.PadStart(Text.From(Date.Day(§)), 2, \"0\")", 5, &|d| format!("{:02}", d.day())); p("Text.End(Text.From(Date.Year(§)), 2)", 6, &|d| format!("{:02}", d.year() % 100)); p("Text.From(Date.QuarterOfYear(§))", 5, &|d| (d.month0() / 3 + 1).to_string());
            for (e, k, up) in [("§", 3, 0), ("Text.Proper(§)", 4, 1), ("Text.Upper(§)", 5, 2)] { let cx = move |s: &str| match up { 1 => prop(s), 2 => s.to_uppercase(), _ => s.to_owned() }; p(&e.replace('§', "Date.MonthName(§)"), k, &|d| cx(MESES[d.month0() as usize])); p(&e.replace('§', "Text.Start(Date.MonthName(§), 3)"), k + 2, &|d| cx(&MESES[d.month0() as usize].chars().take(3).collect::<String>())); p(&e.replace('§', "Date.DayOfWeekName(§)"), k + 1, &|d| cx(DIAS[d.weekday().num_days_from_sunday() as usize])); p(&e.replace('§', "Text.Start(Date.DayOfWeekName(§), 3)"), k + 3, &|d| cx(&DIAS[d.weekday().num_days_from_sunday() as usize].chars().take(3).collect::<String>())) }
            p("Text.PadStart(Text.From(Time.Hour(§)), 2, \"0\")", 6, &|d| format!("{:02}", d.hour())); p("Text.PadStart(Text.From(Time.Minute(§)), 2, \"0\")", 7, &|d| format!("{:02}", d.minute())); continue }
        let tx: Vec<String> = vs.iter().map(|v| v.txt()).collect(); let e = if t.tipos[i] == "texto" { f.clone() } else { format!("Text.From({f})") };
        let mut bases: Vec<(String, Vec<String>, u32)> = vec![(e.clone(), tx.clone(), 1)];
        // Partes entre separadores, contadas do começo e do fim.
        for s in [" ", "-", "/", ",", ";", ".", "_", "@", ":", "|", "(", ")"] { let ps: Vec<Vec<&str>> = tx.iter().map(|x| x.split(s).collect()).collect(); if ps.iter().any(|p| p.len() < 2) { continue } let m = ps.iter().map(Vec::len).min().unwrap_or(0).min(6);
            for k in 0..m { bases.push((format!("Text.Split({e}, {}){{{k}}}", texto_m(s)), ps.iter().map(|p| p[k].to_owned()).collect(), 3 + k as u32)); if k < 3 { bases.push((if k == 0 { format!("Text.AfterDelimiter({e}, {}, {{0, RelativePosition.FromEnd}})", texto_m(s)) } else { format!("List.Reverse(Text.Split({e}, {})){{{k}}}", texto_m(s)) }, ps.iter().map(|p| p[p.len() - 1 - k].to_owned()).collect(), 4 + k as u32)) } }
            bases.push((format!("Text.BeforeDelimiter({e}, {}, {{0, RelativePosition.FromEnd}})", texto_m(s)), tx.iter().map(|x| x.rsplit_once(s).map_or("", |p| p.0).to_owned()).collect(), 5)); bases.push((format!("Text.AfterDelimiter({e}, {})", texto_m(s)), tx.iter().map(|x| x.split_once(s).map_or("", |p| p.1).to_owned()).collect(), 3)) }
        for (e, v, k) in bases { let u: Vec<String> = v.iter().map(|x| x.trim().to_owned()).collect(); if u != v { poe(format!("Text.Trim({e})"), u, k + 1) } poe(format!("Text.Upper({e})"), v.iter().map(|x| x.to_uppercase()).collect(), k + 2); poe(format!("Text.Lower({e})"), v.iter().map(|x| x.to_lowercase()).collect(), k + 2); poe(format!("Text.Proper({e})"), v.iter().map(|x| prop(x)).collect(), k + 2);
            let m = v.iter().map(|x| x.chars().count()).min().unwrap_or(0).min(12); for n in 1..=m { let (a, b): (Vec<String>, Vec<String>) = v.iter().map(|x| { let c: Vec<char> = x.chars().collect(); (c[..n].iter().collect(), c[c.len() - n..].iter().collect()) }).unzip(); poe(format!("Text.Upper(Text.Start({e}, {n}))"), a.iter().map(|x| x.to_uppercase()).collect(), k + 5); poe(format!("Text.Start({e}, {n})"), a, k + 3); poe(format!("Text.End({e}, {n})"), b, k + 4) }
            poe(e, v, k) }
        let dg: Vec<String> = tx.iter().map(|x| x.chars().filter(char::is_ascii_digit).collect()).collect(); if dg != tx { poe(format!("Text.Select({e}, {{\"0\"..\"9\"}})"), dg, 5) } let le: Vec<String> = tx.iter().map(|x| x.chars().filter(|c| c.is_alphabetic()).collect()).collect(); if le != tx { poe(format!("Text.Select({e}, {{\"A\"..\"Z\", \"a\"..\"z\", \"À\"..\"ÿ\"}})"), le, 6) }
    }
    o.sort_by_key(|x| x.2); let mut vistos = std::collections::HashSet::new(); o.retain(|x| vistos.insert(x.1.clone())); o
}
/// Monta o resultado juntando pedaços e textos fixos, pelo caminho de menor custo que serve para todos os exemplos.
fn junta(at: &[At], q: &[String]) -> Option<String> {
    // Estado: posição em cada exemplo.
    use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}}; let fim: Vec<usize> = q.iter().map(String::len).collect(); let mut melhor: HashMap<Vec<usize>, u32> = HashMap::new(); let mut de: HashMap<Vec<usize>, (Vec<usize>, String)> = HashMap::new(); let mut h = BinaryHeap::new(); let z = vec![0; q.len()]; melhor.insert(z.clone(), 0); h.push(Reverse((0u32, z.clone()))); let mut voltas = 0;
    while let Some(Reverse((k, p))) = h.pop() {
        if p == fim { let mut o = vec![]; let mut x = p; while let Some((a, e)) = de.get(&x) { o.push(e.clone()); x = a.clone() } o.reverse(); if !o.iter().any(|e| !e.starts_with('"')) { return None } return Some(o.join(" & ")) }
        if melhor.get(&p).is_some_and(|m| *m < k) { continue } voltas += 1; if voltas > 20000 { return None }
        let mut vai = |n: Vec<usize>, c: u32, e: String| { let c = k + c; if melhor.get(&n).is_none_or(|m| c < *m) { melhor.insert(n.clone(), c); de.insert(n.clone(), (p.clone(), e)); h.push(Reverse((c, n))) } };
        for (e, v, c) in at { if v.iter().zip(q).zip(&p).all(|((v, q), &i)| q[i..].starts_with(&**v)) { vai(p.iter().zip(v).map(|(i, v)| i + v.len()).collect(), c * 2, e.clone()) } }
        let r: Vec<&str> = q.iter().zip(&p).map(|(q, &i)| &q[i..]).collect(); let com: usize = r[0].char_indices().map(|(i, c)| i + c.len_utf8()).take_while(|&n| r.iter().all(|x| x.len() >= n && x.is_char_boundary(n) && x[..n] == r[0][..n])).last().unwrap_or(0);
        for (i, c) in r[0].char_indices() { let n = i + c.len_utf8(); if n > com { break } let letras = r[0][..n].chars().filter(|c| c.is_alphanumeric()).count() as u32; vai(p.iter().map(|i| i + n).collect(), 5 + n as u32 + letras * if q.len() > 1 { 4 } else { 9 }, texto_m(&r[0][..n])) }
    }
    None
}
fn num(s: &str) -> Option<f64> { let s = s.trim(); if s.is_empty() || s.starts_with('+') { return None } let t = if s.contains(',') { s.replace('.', "").replace(',', ".") } else { s.to_owned() }; t.parse().ok() }
/// Contas com uma ou duas colunas numéricas.
fn conta(t: &Tab, so: &[String], l: &[usize], q: &[f64]) -> Option<String> {
    let cs: Vec<(String, Vec<f64>)> = t.cols.iter().enumerate().filter(|(_, c)| so.is_empty() || so.contains(c)).filter_map(|(i, c)| Some((campo(c), l.iter().map(|&r| if let V::Num(n) = t.rows[r][i] { Some(n) } else { None }).collect::<Option<Vec<_>>>()?))).collect(); let ig = |v: &[f64]| v.iter().zip(q).all(|(a, b)| (a - b).abs() <= 1e-6 * b.abs().max(1.0));
    for (c, v) in &cs { if ig(v) { return Some(c.clone()) } for d in 0..5 { let p = 10f64.powi(d); if ig(&v.iter().map(|x| (x * p).round() / p).collect::<Vec<_>>()) { return Some(format!("Number.Round({c}, {d})")) } } if ig(&v.iter().map(|x| x.floor()).collect::<Vec<_>>()) { return Some(format!("Number.RoundDown({c})")) } if ig(&v.iter().map(|x| x.ceil()).collect::<Vec<_>>()) { return Some(format!("Number.RoundUp({c})")) } if ig(&v.iter().map(|x| x.abs()).collect::<Vec<_>>()) { return Some(format!("Number.Abs({c})")) } }
    for (c, v) in &cs { for (d, w) in &cs { if c == d { continue } for (o, f) in [("+", (|a, b| a + b) as fn(f64, f64) -> f64), ("*", |a, b| a * b), ("-", |a, b| a - b), ("/", |a, b| a / b)] { if ig(&v.iter().zip(w).map(|(a, b)| f(*a, *b)).collect::<Vec<_>>()) { return Some(format!("{c} {o} {d}")) } } } }
    if q.len() > 1 { for (c, v) in &cs { let k = q[0] / v[0]; if k.is_finite() && ig(&v.iter().map(|x| x * k).collect::<Vec<_>>()) { return Some(format!("{c} * {}", (k * 1e9).round() / 1e9)) } let k = q[0] - v[0]; if ig(&v.iter().map(|x| x + k).collect::<Vec<_>>()) { return Some(format!("{c} + {}", (k * 1e9).round() / 1e9)) } } } None
}
pub fn deduz(t: &Tab, so: &[String], ex: &[(usize, String)]) -> Option<(String, &'static str)> {
    let l: Vec<usize> = ex.iter().map(|x| x.0).collect(); let q: Vec<String> = ex.iter().map(|x| x.1.clone()).collect();
    if let Some(n) = q.iter().map(|x| num(x)).collect::<Option<Vec<f64>>>() { if let Some(f) = conta(t, so, &l, &n) { return Some((f, "decimal")) } } junta(&atomos(t, so, &l), &q).map(|f| (f, "texto"))
}
#[cfg(test)]
mod testes {
    use super::*; use crate::bi::tabela::{st, ymd};
    #[test] fn deduz_de_exemplos() {
        let mut t = Tab::new(vec!["Nome".into(), "Email".into(), "Q".into(), "P".into(), "D".into()]); t.tipos = ["texto", "texto", "decimal", "decimal", "data"].map(str::to_owned).to_vec(); t.rows = vec![vec![st("ana maria souza"), st("ana@loja.com"), V::Num(2.0), V::Num(10.5), V::Date(ymd(2024, 2, 29))], vec![st("Bruno LIMA"), st("bruno.l@sky.com.br"), V::Num(3.0), V::Num(4.0), V::Date(ymd(2023, 11, 5))]];
        for (e, f) in [(vec![(0, "Ana Maria Souza")], "Text.Proper([Nome])"), (vec![(0, "21")], "[Q] * [P]"), (vec![(0, "2024")], "Text.From(Date.Year([D]))"), (vec![(0, "loja.com"), (1, "sky.com.br")], "Text.AfterDelimiter([Email], \"@\")"), (vec![(0, "souza, ana"), (1, "LIMA, Bruno")], "Text.AfterDelimiter([Nome], \" \", {0, RelativePosition.FromEnd}) & \", \" & Text.Split([Nome], \" \"){0}"), (vec![(0, "Fev/24"), (1, "Nov/23")], "Text.Proper(Text.Start(Date.MonthName([D]), 3)) & \"/\" & Text.End(Text.From(Date.Year([D])), 2)"), (vec![(0, "4"), (1, "6")], "[Q] * 2")] { assert_eq!(deduz(&t, &[], &e.iter().map(|(l, v)| (*l, v.to_string())).collect::<Vec<_>>()).map(|x| x.0).as_deref(), Some(f)) }
        assert!(deduz(&t, &[], &[(0, "xyz".into()), (1, "123".into())]).is_none());
    }
}
