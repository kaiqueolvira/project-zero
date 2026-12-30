//! Modo Cálculo de data: diferença entre datas e somar/subtrair anos, meses e dias.

use chrono::{Datelike, Months, NaiveDate, Weekday};

#[derive(Debug, PartialEq, Default, Clone, Copy)]
pub struct Diff {
    pub years: u32,
    pub months: u32,
    pub weeks: u32,
    pub days: u32,
    pub total_days: i64,
}

/// Diferença entre duas datas (a ordem não importa): o maior número de meses
/// inteiros que cabe (fim de mês ajustado, como no Windows), e o resto em semanas e dias.
pub fn diff(a: NaiveDate, b: NaiveDate) -> Diff {
    let (s, e) = if a <= b { (a, b) } else { (b, a) };
    let total_days = (e - s).num_days();
    let mut m = ((e.year() - s.year()) * 12 + e.month() as i32 - s.month() as i32).max(0) as u32;
    while m > 0 && s.checked_add_months(Months::new(m)).is_none_or(|d| d > e) {
        m -= 1;
    }
    let base = s.checked_add_months(Months::new(m)).unwrap_or(s);
    let rest = (e - base).num_days() as u32;
    Diff { years: m / 12, months: m % 12, weeks: rest / 7, days: rest % 7, total_days }
}

fn plural(n: u32, one: &str, many: &str) -> String {
    format!("{} {}", n, if n == 1 { one } else { many })
}

/// "1 ano, 2 meses, 3 semanas, 4 dias" (ou "Mesmas datas").
pub fn diff_text(d: &Diff) -> String {
    if d.total_days == 0 {
        return "Mesmas datas".into();
    }
    let mut parts = Vec::new();
    if d.years > 0 {
        parts.push(plural(d.years, "ano", "anos"));
    }
    if d.months > 0 {
        parts.push(plural(d.months, "mês", "meses"));
    }
    if d.weeks > 0 {
        parts.push(plural(d.weeks, "semana", "semanas"));
    }
    if d.days > 0 {
        parts.push(plural(d.days, "dia", "dias"));
    }
    parts.join(", ")
}

pub fn total_text(d: &Diff) -> String {
    let n = d.total_days;
    let s = crate::engine::group(&n.to_string());
    if n == 1 { format!("{s} dia") } else { format!("{s} dias") }
}

/// Soma (ou subtrai) anos, meses e dias, nessa ordem; dia 31 vira o último dia do mês.
pub fn add(d: NaiveDate, years: u32, months: u32, days: u32, subtract: bool) -> Option<NaiveDate> {
    let m = Months::new(years * 12 + months);
    let days = chrono::Days::new(days as u64);
    let r = if subtract {
        d.checked_sub_months(m)?.checked_sub_days(days)?
    } else {
        d.checked_add_months(m)?.checked_add_days(days)?
    };
    (1..=9999).contains(&r.year()).then_some(r)
}

pub const MONTHS: [&str; 12] = [
    "janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro",
    "dezembro",
];

fn weekday(w: Weekday) -> &'static str {
    match w {
        Weekday::Mon => "segunda-feira",
        Weekday::Tue => "terça-feira",
        Weekday::Wed => "quarta-feira",
        Weekday::Thu => "quinta-feira",
        Weekday::Fri => "sexta-feira",
        Weekday::Sat => "sábado",
        Weekday::Sun => "domingo",
    }
}

/// "sexta-feira, 17 de dezembro de 2027"
pub fn long_date(d: NaiveDate) -> String {
    format!("{}, {} de {} de {}", weekday(d.weekday()), d.day(), MONTHS[d.month0() as usize], d.year())
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    let next = if month == 12 { NaiveDate::from_ymd_opt(year + 1, 1, 1) } else { NaiveDate::from_ymd_opt(year, month + 1, 1) };
    next.and_then(|n| n.pred_opt()).map(|d| d.day()).unwrap_or(31)
}

/// Ajusta uma parte da data (0 = dia, 1 = mês, 2 = ano) com rolagem circular
/// no dia e no mês, e o dia limitado ao tamanho do mês.
pub fn step(d: NaiveDate, part: i32, delta: i32) -> NaiveDate {
    let (mut y, mut m, mut day) = (d.year(), d.month() as i32, d.day() as i32);
    match part {
        0 => {
            let n = days_in_month(y, m as u32) as i32;
            day = (day - 1 + delta).rem_euclid(n) + 1;
        }
        1 => m = (m - 1 + delta).rem_euclid(12) + 1,
        _ => y = (y + delta).clamp(1601, 9999),
    }
    let day = day.min(days_in_month(y, m as u32) as i32);
    NaiveDate::from_ymd_opt(y, m as u32, day as u32).unwrap_or(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn diferenca_basica() {
        let r = diff(d(2024, 1, 1), d(2025, 3, 25));
        assert_eq!((r.years, r.months, r.weeks, r.days), (1, 2, 3, 3));
        assert_eq!(r.total_days, 449);
        assert_eq!(diff_text(&r), "1 ano, 2 meses, 3 semanas, 3 dias");
        assert_eq!(total_text(&r), "449 dias");
        // Ordem invertida dá o mesmo.
        assert_eq!(diff(d(2025, 3, 25), d(2024, 1, 1)), r);
        assert_eq!(diff_text(&diff(d(2026, 5, 5), d(2026, 5, 5))), "Mesmas datas");
        assert_eq!(diff_text(&diff(d(2026, 5, 5), d(2026, 5, 6))), "1 dia");
    }

    #[test]
    fn bissextos() {
        // 2024 é bissexto: fevereiro tem 29 dias.
        assert_eq!(diff(d(2024, 2, 1), d(2024, 3, 1)).total_days, 29);
        assert_eq!(diff(d(2023, 2, 1), d(2023, 3, 1)).total_days, 28);
        assert_eq!(diff(d(2024, 1, 1), d(2025, 1, 1)).total_days, 366);
        assert_eq!(diff(d(1900, 1, 1), d(1901, 1, 1)).total_days, 365); // 1900 não é bissexto
        assert_eq!(diff(d(2000, 1, 1), d(2001, 1, 1)).total_days, 366); // 2000 é
        // 29/02 + 1 ano = 28/02.
        assert_eq!(add(d(2024, 2, 29), 1, 0, 0, false), Some(d(2025, 2, 28)));
        assert_eq!(add(d(2024, 2, 29), 4, 0, 0, false), Some(d(2028, 2, 29)));
        let r = diff(d(2024, 2, 29), d(2025, 2, 28));
        assert_eq!((r.years, r.months, r.weeks, r.days), (1, 0, 0, 0));
    }

    #[test]
    fn fim_de_mes() {
        assert_eq!(add(d(2025, 1, 31), 0, 1, 0, false), Some(d(2025, 2, 28)));
        assert_eq!(add(d(2024, 1, 31), 0, 1, 0, false), Some(d(2024, 2, 29)));
        assert_eq!(add(d(2025, 3, 31), 0, 1, 0, true), Some(d(2025, 2, 28)));
        assert_eq!(add(d(2025, 8, 31), 0, 1, 1, false), Some(d(2025, 10, 1)));
        let r = diff(d(2025, 1, 31), d(2025, 3, 1));
        assert_eq!((r.months, r.days, r.total_days), (1, 1, 29));
    }

    #[test]
    fn somar_subtrair() {
        assert_eq!(add(d(2026, 12, 17), 1, 0, 0, false), Some(d(2027, 12, 17)));
        assert_eq!(add(d(2026, 12, 17), 0, 0, 15, false), Some(d(2027, 1, 1)));
        assert_eq!(add(d(2026, 1, 1), 0, 0, 1, true), Some(d(2025, 12, 31)));
        assert_eq!(add(d(2026, 12, 17), 1, 2, 3, true), Some(d(2025, 10, 14)));
        assert_eq!(add(d(9999, 12, 31), 0, 0, 1, false), None);
        assert_eq!(long_date(d(2027, 12, 17)), "sexta-feira, 17 de dezembro de 2027");
    }

    #[test]
    fn seletor() {
        assert_eq!(step(d(2025, 1, 31), 1, 1), d(2025, 2, 28));
        assert_eq!(step(d(2025, 12, 31), 0, 1), d(2025, 12, 1));
        assert_eq!(step(d(2025, 1, 1), 0, -1), d(2025, 1, 31));
        assert_eq!(step(d(2024, 2, 29), 2, 1), d(2025, 2, 28));
        assert_eq!(step(d(2025, 1, 15), 1, -1), d(2025, 12, 15));
    }
}
