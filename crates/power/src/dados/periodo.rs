//! Períodos relativos e ano fiscal dos filtros. Datas em número de série, como no resto do grupo.
use crate::bi::tabela::{date, ler_data, serial, ymd};
use anyhow::{bail, Result};
use chrono::{Datelike, NaiveDateTime};
use serde_json::{json, Value};
use std::cell::RefCell;

/// Ano fiscal: dia de início e tamanho do período.
#[derive(Clone, Debug, PartialEq)]
pub struct Fiscal { pub mes: i32, pub dia: i32, pub periodo: String }
impl Default for Fiscal { fn default() -> Self { Fiscal { mes: 1, dia: 1, periodo: "trimestral".into() } } }
thread_local! { static FISCAL: RefCell<Fiscal> = RefCell::default(); }
pub fn define_fiscal(f: Fiscal) { FISCAL.with(|x| *x.borrow_mut() = f) }
pub fn fiscal() -> Fiscal { FISCAL.with(|x| x.borrow().clone()) }
impl Fiscal {
    pub fn de(v: &Value) -> Result<Fiscal> {
        let p = v["periodo"].as_str().unwrap_or("trimestral"); if !["anual", "semestral", "trimestral", "mensal", "quatro_semanas"].contains(&p) { bail!("período fiscal inválido: {p}. Use anual, semestral, trimestral, mensal ou quatro_semanas") }
        let n = |k: &str| v[k].as_i64().or_else(|| v[k].as_str().and_then(|s| s.trim().parse().ok())).unwrap_or(1); let (mes, dia) = (n("mes"), n("dia")); if !(1..=12).contains(&mes) || !(1..=28).contains(&dia) { bail!("o ano fiscal começa num dia de 1 a 28 de um mês de 1 a 12") } Ok(Fiscal { mes: mes as i32, dia: dia as i32, periodo: p.into() })
    }
    pub fn js(&self) -> Value { json!({"mes": self.mes, "dia": self.dia, "periodo": self.periodo}) }
    /// Meses de cada período; 0 = quatro semanas.
    fn passo(&self) -> i32 { match self.periodo.as_str() { "anual" => 12, "semestral" => 6, "mensal" => 1, "quatro_semanas" => 0, _ => 3 } }
    fn n(&self) -> i32 { match self.passo() { 0 => 13, m => 12 / m } }
    fn inicio(&self, ano: i32, p: i32) -> f64 { let t = ano * self.n() + p; let (a, p) = (t.div_euclid(self.n()), t.rem_euclid(self.n())); match self.passo() { 0 => ymd(a, self.mes, self.dia) + 28.0 * p as f64, m => ymd(a, self.mes + m * p, self.dia) } }
    /// (ano fiscal, período de 1 em diante). O ano fiscal leva o número do ano em que começa.
    pub fn onde(&self, d: f64) -> (i32, i32) { let y = date(d).year(); let y = if d < self.inicio(y, 0) { y - 1 } else { y }; ((y), (0..self.n()).rev().find(|p| d >= self.inicio(y, *p)).unwrap_or(0) + 1) }
}

const SEMPRE: (f64, f64) = (-600_000.0, 2_900_000.0);
/// Operadores que viram um intervalo de datas.
pub const RELATIVOS: &[&str] = &["hoje", "ontem", "amanha", "esta_semana", "semana_passada", "proxima_semana", "este_mes", "mes_passado", "proximo_mes", "este_trimestre", "trimestre_passado", "proximo_trimestre", "este_ano", "ano_passado", "proximo_ano", "este_periodo_fiscal", "periodo_fiscal_passado", "proximo_periodo_fiscal", "este_ano_fiscal", "ano_fiscal_passado", "proximo_ano_fiscal",
    "ultimas_horas", "ultimos_dias", "ultimas_semanas", "ultimos_meses", "ultimos_anos", "ultimos_periodos_fiscais", "ultimos_anos_fiscais", "proximas_horas", "proximos_dias", "proximas_semanas", "proximos_meses", "proximos_anos", "proximos_periodos_fiscais", "proximos_anos_fiscais",
    "mais_de_minutos", "mais_de_horas", "mais_de_dias", "mais_de_semanas", "mais_de_meses", "mais_de_anos", "em_data", "ate_data", "desde_data"];
/// Operadores que comparam o número do ano e do período fiscal.
pub const FISCAIS: &[&str] = &["ano_fiscal", "periodo_fiscal", "periodo_ano_fiscal", "ate_periodo_fiscal", "desde_periodo_fiscal"];
pub fn agora() -> f64 { serial(super::fusos::agora()) }
fn mes(d: f64, n: i32) -> f64 { let x: NaiveDateTime = date(d); let (y, m) = (x.year(), x.month() as i32 + n); let ult = (ymd(y, m + 1, 1) - ymd(y, m, 1)) as i32; ymd(y, m, (x.day() as i32).min(ult)) + d.fract() }
/// Intervalo [de, até) de um operador relativo; None se o operador não for de data.
pub fn intervalo(op: &str, v: &Value, agora: f64, f: &Fiscal) -> Result<Option<(f64, f64)>> {
    if !RELATIVOS.contains(&op) { return Ok(None) }
    let h = agora.floor(); let d = date(h); let (y, m) = (d.year(), d.month() as i32); let dom = h - d.weekday().num_days_from_sunday() as f64; let tri = (m - 1) / 3 * 3 + 1; let (fa, fp) = f.onde(h); let fp = fp - 1;
    let n = || -> Result<f64> { let n = v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())).unwrap_or(7.0); if !(1.0..=100_000.0).contains(&n) { bail!("informe um número de 1 em diante") } Ok(n.floor()) };
    let dia = || v.as_str().and_then(ler_data).map(f64::floor).ok_or_else(|| anyhow::anyhow!("informe uma data, como 31/12/2026"));
    let (a, z) = match op {
        "hoje" => (h, h + 1.0), "ontem" => (h - 1.0, h), "amanha" => (h + 1.0, h + 2.0),
        "esta_semana" => (dom, dom + 7.0), "semana_passada" => (dom - 7.0, dom), "proxima_semana" => (dom + 7.0, dom + 14.0),
        "este_mes" => (ymd(y, m, 1), ymd(y, m + 1, 1)), "mes_passado" => (ymd(y, m - 1, 1), ymd(y, m, 1)), "proximo_mes" => (ymd(y, m + 1, 1), ymd(y, m + 2, 1)),
        "este_trimestre" => (ymd(y, tri, 1), ymd(y, tri + 3, 1)), "trimestre_passado" => (ymd(y, tri - 3, 1), ymd(y, tri, 1)), "proximo_trimestre" => (ymd(y, tri + 3, 1), ymd(y, tri + 6, 1)),
        "este_ano" => (ymd(y, 1, 1), ymd(y + 1, 1, 1)), "ano_passado" => (ymd(y - 1, 1, 1), ymd(y, 1, 1)), "proximo_ano" => (ymd(y + 1, 1, 1), ymd(y + 2, 1, 1)),
        "este_periodo_fiscal" => (f.inicio(fa, fp), f.inicio(fa, fp + 1)), "periodo_fiscal_passado" => (f.inicio(fa, fp - 1), f.inicio(fa, fp)), "proximo_periodo_fiscal" => (f.inicio(fa, fp + 1), f.inicio(fa, fp + 2)),
        "este_ano_fiscal" => (f.inicio(fa, 0), f.inicio(fa + 1, 0)), "ano_fiscal_passado" => (f.inicio(fa - 1, 0), f.inicio(fa, 0)), "proximo_ano_fiscal" => (f.inicio(fa + 1, 0), f.inicio(fa + 2, 0)),
        "ultimas_horas" => (agora - n()? / 24.0, agora + 1.0 / 86400.0), "ultimos_dias" => (h - n()? + 1.0, h + 1.0), "ultimas_semanas" => (h - 7.0 * n()?, h + 1.0), "ultimos_meses" => (mes(h, -n()? as i32), h + 1.0), "ultimos_anos" => (mes(h, -12 * n()? as i32), h + 1.0),
        "ultimos_periodos_fiscais" => (f.inicio(fa, fp - n()? as i32), f.inicio(fa, fp)), "ultimos_anos_fiscais" => (f.inicio(fa - n()? as i32, 0), f.inicio(fa, 0)),
        "proximas_horas" => (agora, agora + n()? / 24.0), "proximos_dias" => (h, h + n()? + 1.0), "proximas_semanas" => (h, h + 7.0 * n()? + 1.0), "proximos_meses" => (h, mes(h, n()? as i32) + 1.0), "proximos_anos" => (h, mes(h, 12 * n()? as i32) + 1.0),
        "proximos_periodos_fiscais" => (f.inicio(fa, fp + 1), f.inicio(fa, fp + 1 + n()? as i32)), "proximos_anos_fiscais" => (f.inicio(fa + 1, 0), f.inicio(fa + 1 + n()? as i32, 0)),
        "mais_de_minutos" => (SEMPRE.0, agora - n()? / 1440.0), "mais_de_horas" => (SEMPRE.0, agora - n()? / 24.0), "mais_de_dias" => (SEMPRE.0, h - n()?), "mais_de_semanas" => (SEMPRE.0, h - 7.0 * n()?), "mais_de_meses" => (SEMPRE.0, mes(h, -n()? as i32)), "mais_de_anos" => (SEMPRE.0, mes(h, -12 * n()? as i32)),
        "em_data" => { let d = dia()?; (d, d + 1.0) } "ate_data" => (SEMPRE.0, dia()? + 1.0), "desde_data" => (dia()?, SEMPRE.1), _ => return Ok(None),
    };
    Ok(Some((a, z)))
}
/// Teste fiscal sobre `ano*100+período`: (dividir por, ficar com o resto de, comparador, número).
pub fn teste_fiscal(op: &str, v: &Value) -> Result<Option<(bool, bool, &'static str, i64)>> {
    if !FISCAIS.contains(&op) { return Ok(None) }
    let l: Vec<i64> = match v { Value::Array(l) => l.iter().filter_map(|x| x.as_i64().or_else(|| x.as_str().and_then(|s| s.trim().parse().ok()))).collect(), Value::Number(n) => n.as_i64().into_iter().collect(), _ => v.as_str().unwrap_or("").split([';', ',', '/']).filter_map(|s| s.trim().parse().ok()).collect() };
    let um = || if l.len() == 1 { Ok(l[0]) } else { bail!("informe um número só") }; let dois = || if l.len() == 2 { Ok(l[0] * 100 + l[1]) } else { bail!("informe o ano e o período: 2026; 2") };
    Ok(Some(match op { "ano_fiscal" => (true, false, "=", um()?), "periodo_fiscal" => (false, true, "=", um()?), "periodo_ano_fiscal" => (false, false, "=", dois()?), "ate_periodo_fiscal" => (false, false, "<=", dois()?), _ => (false, false, ">=", dois()?) }))
}
pub fn codigo_fiscal(d: f64) -> i64 { let (a, p) = fiscal().onde(d); a as i64 * 100 + p as i64 }
pub const PARTES: &[&str] = &["dia", "semana", "mes", "trimestre", "ano", "periodo_fiscal", "ano_fiscal"];
/// Grupo de uma data: (chave que ordena, texto para mostrar).
pub fn parte(d: f64, p: &str) -> (String, String) {
    let x = date(d); let (y, m) = (x.year(), x.month());
    match p { "ano" => (format!("{y:04}"), y.to_string()), "mes" => (format!("{y:04}-{m:02}"), format!("{m:02}/{y}")), "trimestre" => { let t = (m - 1) / 3 + 1; (format!("{y:04}-{t}"), format!("T{t} {y}")) }
        "semana" => { let a = d.floor() - x.weekday().num_days_from_sunday() as f64; let (i, f) = (date(a), date(a + 6.0)); (i.format("%Y-%m-%d").to_string(), format!("{} a {}", i.format("%d/%m"), f.format("%d/%m/%Y"))) }
        "ano_fiscal" => { let a = fiscal().onde(d).0; (format!("{a:04}"), format!("AF {a}")) } "periodo_fiscal" => { let (a, p) = fiscal().onde(d); (format!("{a:04}-{p:02}"), format!("P{p} AF {a}")) }
        _ => (x.format("%Y-%m-%d").to_string(), x.format("%d/%m/%Y").to_string()) }
}

#[cfg(test)]
mod t {
    use super::*;
    fn i(op: &str, v: Value, f: &Fiscal) -> String { let (a, z) = intervalo(op, &v, ymd(2026, 3, 31) + 0.5, f).unwrap().unwrap(); format!("{} {}", date(a).format("%Y-%m-%d %H"), date(z).format("%Y-%m-%d %H")) }
    #[test] fn relativos() {
        let f = Fiscal::default(); let j = Value::Null; // 31/03/2026 é uma terça-feira
        assert_eq!(i("amanha", j.clone(), &f), "2026-04-01 00 2026-04-02 00"); assert_eq!(i("semana_passada", j.clone(), &f), "2026-03-22 00 2026-03-29 00"); assert_eq!(i("proximo_mes", j.clone(), &f), "2026-04-01 00 2026-05-01 00");
        assert_eq!(i("ultimos_meses", json!(1), &f), "2026-02-28 00 2026-04-01 00"); assert_eq!(i("ultimas_horas", json!("6"), &f), "2026-03-31 06 2026-03-31 12"); assert_eq!(i("trimestre_passado", j.clone(), &f), "2025-10-01 00 2026-01-01 00");
        assert_eq!(i("em_data", json!("05/01/2026"), &f), "2026-01-05 00 2026-01-06 00"); assert!(intervalo("em_data", &json!("x"), 1.0, &f).is_err()); assert!(intervalo("ultimos_dias", &json!(0), 1.0, &f).is_err());
    }
    #[test] fn fiscais() {
        let f = Fiscal::de(&json!({"mes": 7, "dia": 1, "periodo": "semestral"})).unwrap(); assert_eq!(f.onde(ymd(2026, 3, 31)), (2025, 2)); assert_eq!(f.onde(ymd(2026, 7, 1)), (2026, 1));
        assert_eq!(i("este_ano_fiscal", Value::Null, &f), "2025-07-01 00 2026-07-01 00"); assert_eq!(i("proximo_periodo_fiscal", Value::Null, &f), "2026-07-01 00 2027-01-01 00"); assert_eq!(i("ultimos_periodos_fiscais", json!(2), &f), "2025-01-01 00 2026-01-01 00");
        let q = Fiscal::de(&json!({"periodo": "quatro_semanas"})).unwrap(); assert_eq!(q.onde(ymd(2026, 1, 29)), (2026, 2)); assert_eq!(q.onde(ymd(2026, 12, 31)), (2026, 13)); assert!(Fiscal::de(&json!({"mes": 13})).is_err());
        assert_eq!(teste_fiscal("periodo_ano_fiscal", &json!("2026; 2")).unwrap(), Some((false, false, "=", 202602))); assert!(teste_fiscal("ano_fiscal", &json!("")).is_err());
        assert_eq!(parte(ymd(2026, 3, 31), "semana").1, "29/03 a 04/04/2026"); assert_eq!(parte(ymd(2026, 3, 31), "trimestre").1, "T1 2026");
    }
}
