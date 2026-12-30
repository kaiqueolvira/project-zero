//! Formatação de números e datas em pt-BR, com as máscaras usadas por DAX FORMAT, Power Fx Text e formatNumber/formatDateTime.
use crate::bi::tabela::{date, num_txt, DIAS, MESES, V};
use chrono::{Datelike, Timelike};

fn milhar(s: &str) -> String {
    let n = s.len();
    s.char_indices().fold(String::new(), |mut o, (i, c)| { if i > 0 && (n - i) % 3 == 0 { o.push('.') } o.push(c); o })
}
/// Número com `dec` casas fixas e milhar opcional.
pub fn numero(n: f64, dec: usize, mil: bool) -> String {
    let s = format!("{:.*}", dec.min(15), n.abs());
    let (i, d) = s.split_once('.').unwrap_or((&s, ""));
    let i = if mil { milhar(i) } else { i.to_owned() };
    let neg = n < 0.0 && s.bytes().any(|b| (b'1'..=b'9').contains(&b));
    format!("{}{i}{}{d}", if neg { "-" } else { "" }, if d.is_empty() { "" } else { "," })
}
/// 12.900 vira "12,9 mil": eixos e rótulos.
pub fn curto(n: f64) -> String {
    let a = n.abs();
    let (k, s) = if a >= 999.5e9 { (1e12, " tri") } else if a >= 999.5e6 { (1e9, " bi") } else if a >= 999.5e3 { (1e6, " mi") } else if a >= 10e3 { (1e3, " mil") } else { return if n.fract() == 0.0 { numero(n, 0, true) } else { trim0(numero(n, if a < 1.0 { 3 } else { 2 }, true)) } };
    format!("{}{s}", trim0(numero(n / k, if a / k >= 100.0 { 0 } else { 1 }, true)))
}
fn trim0(s: String) -> String { if s.contains(',') { s.trim_end_matches('0').trim_end_matches(',').to_owned() } else { s } }

fn data(n: f64, f: &str) -> String {
    let d = date(n);
    let c: Vec<char> = f.chars().collect();
    let (mut i, mut o, mut ant) = (0, String::new(), ' ');
    let h12 = f.contains("tt") || f.to_uppercase().contains("AM/PM");
    while i < c.len() {
        let x = c[i];
        if x == '\'' || x == '"' { i += 1; while i < c.len() && c[i] != x { o.push(c[i]); i += 1 } i += 1; continue }
        if x == '\\' && i + 1 < c.len() { o.push(c[i + 1]); i += 2; continue }
        if c[i..].iter().take(5).collect::<String>().eq_ignore_ascii_case("AM/PM") { o += if d.hour() < 12 { "AM" } else { "PM" }; i += 5; continue }
        let mut k = 1;
        while i + k < c.len() && c[i + k] == x { k += 1 }
        // 'm' é minuto depois de hora ou antes de segundos; senão é mês
        let minuto = x == 'm' && (ant == 'h' || c.get(i + k) == Some(&':') && matches!(c.get(i + k + 1), Some('s' | 'S')));
        let pad = |v: u32| if k >= 2 { format!("{v:02}") } else { v.to_string() };
        let (mes, dia) = (MESES[d.month0() as usize], DIAS[d.weekday().num_days_from_sunday() as usize]);
        let tres = |s: &str| s.chars().take(3).collect::<String>();
        match x {
            'n' | 'N' => { o += &if k == 1 { d.minute().to_string() } else { pad(d.minute()) }; ant = 'm' }
            'd' | 'D' => { o += &match k { 1 | 2 => pad(d.day()), 3 => tres(dia), _ => dia.into() }; ant = 'd' }
            'm' if minuto => { o += &pad(d.minute()); ant = 'm' }
            'M' | 'm' => { o += &match k { 1 | 2 => pad(d.month()), 3 => tres(mes), _ => mes.into() }; ant = 'M' }
            'y' | 'Y' => { o += &if k <= 2 { format!("{:02}", d.year().rem_euclid(100)) } else { format!("{:04}", d.year()) }; ant = 'y' }
            'h' | 'H' => { let h = d.hour(); o += &pad(if x == 'h' && h12 { if h % 12 == 0 { 12 } else { h % 12 } } else { h }); ant = 'h' }
            's' | 'S' => { o += &pad(d.second()); ant = 's' }
            'q' | 'Q' => o += &(d.month0() / 3 + 1).to_string(),
            'f' => o += &"0".repeat(k),
            't' => o += if d.hour() < 12 { "AM" } else { "PM" },
            _ => for _ in 0..k { o.push(x) },
        }
        i += k;
    }
    o
}
fn tem_data(f: &str) -> bool {
    let mut q = false;
    f.chars().any(|c| { if c == '"' { q = !q } !q && matches!(c, 'd' | 'M' | 'y' | 'h' | 'H' | 'm' | 'Y' | 'D') })
}
fn mascara(n: f64, f: &str) -> String {
    let sec: Vec<&str> = f.split(';').collect();
    let (f, n) = if n == 0.0 && sec.len() > 2 { (sec[2], n) } else if n < 0.0 && sec.len() > 1 && !sec[1].is_empty() { (sec[1], n.abs()) } else { (sec[0], n) };
    let c: Vec<char> = f.chars().collect();
    let (mut pre, mut pos, mut i) = (String::new(), String::new(), 0);
    let (mut zi, mut zd, mut hd, mut ponto, mut mil, mut pct, mut visto, mut esc) = (0, 0, 0, false, false, false, false, 0);
    while i < c.len() {
        match c[i] {
            '0' | '#' => { visto = true; if esc > 0 && !ponto { mil = true; esc = 0 } if ponto { if c[i] == '0' { zd += 1 } hd += 1 } else if c[i] == '0' { zi += 1 } }
            ',' if visto => esc += 1,
            '.' if !ponto && (visto || c.get(i + 1).is_some_and(|x| "0#".contains(*x))) => { ponto = true; visto = true }
            '%' => { pct = true; if visto { pos.push('%') } else { pre.push('%') } }
            '"' => { i += 1; while i < c.len() && c[i] != '"' { if visto { pos.push(c[i]) } else { pre.push(c[i]) } i += 1 } }
            '\\' if i + 1 < c.len() => { i += 1; if visto { pos.push(c[i]) } else { pre.push(c[i]) } }
            x => if visto { pos.push(x) } else { pre.push(x) },
        }
        i += 1;
    }
    if !visto { return pre }
    let v = n * if pct { 100.0 } else { 1.0 } / 1000f64.powi(esc);
    // evita 1,005 -> 1,00 por erro binário
    let v = (v * 10f64.powi(hd) * (1.0 + f64::EPSILON)).round() / 10f64.powi(hd);
    let s = numero(v.abs(), hd as usize, false);
    let (int, dec) = s.split_once(',').unwrap_or((&s, ""));
    let mut int = if int == "0" && zi == 0 { String::new() } else { format!("{int:0>zi$}") };
    if mil { int = milhar(&int) }
    let mut dec = dec.to_owned();
    while dec.len() > zd && dec.ends_with('0') { dec.pop(); }
    if int.is_empty() && dec.is_empty() { int.push('0') }
    format!("{}{pre}{int}{}{dec}{pos}", if v < 0.0 { "-" } else { "" }, if dec.is_empty() { "" } else { "," })
}
pub fn formatar(v: &V, f: &str) -> String {
    if f.is_empty() || matches!(v, V::Null) { return v.txt() }
    let f = match f.to_lowercase().as_str() {
        "general number" | "geral" | "g" => return v.txt(),
        "currency" | "moeda" | "c" | "c2" => "R$ #,##0.00", "fixed" => "0.00", "standard" | "n" | "n2" => "#,##0.00", "n0" => "#,##0", "percent" | "percentual" | "p" | "p2" => "0.00%", "p0" => "0%", "inteiro" => "#,##0", "decimal" => "#,##0.00",
        "scientific" => return v.num().map(|n| format!("{n:.2E}").replace('.', ",")).unwrap_or_default(),
        "short date" | "shortdate" | "data" => "dd/MM/yyyy", "long date" | "longdate" => "dddd, d 'de' MMMM 'de' yyyy", "medium date" => "dd-MMM-yy", "short time" | "shorttime" => "HH:mm", "long time" | "longtime" => "HH:mm:ss",
        "general date" | "datahora" | "shortdatetime" => "dd/MM/yyyy HH:mm", "true/false" => return v.txt(), "yes/no" => return if v.num().unwrap_or(0.0) != 0.0 { "Sim".into() } else { "Não".into() },
        "curto" => return v.num().map(curto).unwrap_or_else(|| v.txt()), _ => f,
    };
    match v { V::Date(d) => data(*d, if tem_data(f) { f } else { "dd/MM/yyyy" }), V::Num(n) => if tem_data(f) && !f.contains(['0', '#']) { data(*n, f) } else if n.is_finite() { mascara(*n, f) } else { num_txt(*n) }, _ => v.txt() }
}
#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn mascaras() {
        let f = |n: f64, m: &str| formatar(&V::Num(n), m);
        assert_eq!(f(1234.5, "#,##0.00"), "1.234,50"); assert_eq!(f(-1234.5, "R$ #,##0.00"), "-R$ 1.234,50"); assert_eq!(f(0.256, "0.0%"), "25,6%");
        assert_eq!(f(1234567.0, "0.0,,\" mi\""), "1,2 mi"); assert_eq!(f(5.0, "000"), "005"); assert_eq!(f(-3.0, "0;(0)"), "(3)"); assert_eq!(f(1.5, "0.##"), "1,5"); assert_eq!(f(1.005, "0.00"), "1,01"); assert_eq!(f(0.0, "0.0"), "0,0");
        assert_eq!(f(0.5, "#.0"), ",5"); assert_eq!(curto(12900.0), "12,9 mil"); assert_eq!(curto(999_950.0), "1 mi"); assert_eq!(curto(1500.0), "1.500");
        let d = V::Date(crate::bi::tabela::ymd(2025, 3, 7) + 0.5 + 5.0 / 1440.0);
        assert_eq!(formatar(&d, "dd/MM/yyyy HH:mm"), "07/03/2025 12:05"); assert_eq!(formatar(&d, "mmm yyyy"), "mar 2025"); assert_eq!(formatar(&d, "yyyy-MM-dd'T'hh:mm tt"), "2025-03-07T12:05 PM"); assert_eq!(formatar(&d, "long date"), "sexta-feira, 7 de março de 2025");
    }
}
