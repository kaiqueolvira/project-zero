//! Funções M de data, hora, fuso e duração: leitura, escrita e contas de calendário.
use super::{aval::Cx, nativas::{ar, cu, nats, Nat}, texto::opcao, valor::*};
use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, Timelike};

fn base() -> NaiveDateTime { NaiveDate::from_ymd_opt(1899, 12, 30).map(meia).unwrap_or_default() }
/// Número de série (dias desde 30/12/1899).
pub fn serie(c: &Cx, m: &M) -> R<f64> { let d = match m.nu() { M::Hora(h) => return Ok((*h - NaiveTime::MIN).num_microseconds().unwrap_or(0) as f64 / 864e8), M::Fuso(d, z) => *d + Duration::minutes((c.fuso - z) as i64), m => m.quando().ok_or_else(|| E::novo("Expression.Error", "não é data"))? }; let x = d - base(); Ok(x.num_days() as f64 + (x - Duration::days(x.num_days())).num_microseconds().unwrap_or(0) as f64 / 864e8) }
pub fn de_serie(x: f64) -> R<NaiveDateTime> { if !x.is_finite() || !(-693_593.0..2_958_466.0).contains(&x) { return expr("o número não corresponde a uma data") } Ok(base() + Duration::days(x.floor() as i64) + Duration::microseconds(((x - x.floor()) * 864e8 / 1000.0).round() as i64 * 1000)) }
fn data(y: i64, m: i64, d: i64) -> R<NaiveDate> { if !(1..=9999).contains(&y) { return expr("ano fora do limite (1 a 9999)") } NaiveDate::from_ymd_opt(y as i32, m as u32, d as u32).filter(|_| m > 0 && d > 0).ok_or_else(|| E::novo("Expression.Error", format!("a data {d}/{m}/{y} não existe"))) }
fn hora(h: i64, m: i64, s: f64) -> R<NaiveTime> { if h == 24 && m == 0 && s == 0.0 { return Ok(NaiveTime::MIN) } if !(0..24).contains(&h) || !(0..60).contains(&m) || !(0.0..60.0).contains(&s) { return expr("hora fora do limite") } NaiveTime::from_hms_nano_opt(h as u32, m as u32, s as u32, ((s.fract() * 1e7).round() as u32).min(9_999_999) * 100).ok_or_else(|| E::novo("Expression.Error", "hora fora do limite")) }
fn fuso_t(z: i32) -> String { format!("{}{:02}:{:02}", if z < 0 { '-' } else { '+' }, z.abs() / 60, z.abs() % 60) }
/// Escreve uma data com um formato do tipo dd/MM/yyyy HH:mm.
pub fn escreve(d: NaiveDateTime, z: Option<i32>, f: &str, c: &Cul) -> String {
    let q: Vec<char> = f.chars().collect(); let mut o = String::new(); let mut i = 0;
    while i < q.len() { let x = q[i]; let mut k = 1; while i + k < q.len() && q[i + k] == x { k += 1 } let du = |n: u32, k: usize| if k >= 2 { format!("{n:02}") } else { n.to_string() }; match x {
        '\\' => { if let Some(z) = q.get(i + 1) { o.push(*z) } k = 2 } '\'' | '"' => { k = 1; while i + k < q.len() && q[i + k] != x { o.push(q[i + k]); k += 1 } k += 1 } '%' if i == 0 => k = 1,
        'd' => o += &match k { 1 | 2 => du(d.day(), k), 3 => c.dias[d.weekday().num_days_from_sunday() as usize].chars().take(3).collect(), _ => c.dias[d.weekday().num_days_from_sunday() as usize].into() }, 'M' => o += &match k { 1 | 2 => du(d.month(), k), 3 => c.meses[d.month0() as usize].chars().take(3).collect(), _ => c.meses[d.month0() as usize].into() },
        'y' => o += &match k { 1 => (d.year() % 100).to_string(), 2 => format!("{:02}", d.year() % 100), _ => format!("{:0>k$}", d.year()) }, 'h' => o += &du((d.hour() + 11) % 12 + 1, k), 'H' => o += &du(d.hour(), k), 'm' => o += &du(d.minute(), k), 's' => o += &du(d.second(), k),
        'f' | 'F' => { let s = format!("{:09}", d.nanosecond()); let s = &s[..k.min(7)]; if x == 'f' { o += s } else { let s = s.trim_end_matches('0'); if s.is_empty() { if o.ends_with('.') { o.pop(); } } else { o += s } } } 't' => o += &c.am[(d.hour() >= 12) as usize].chars().take(if k == 1 { 1 } else { 9 }).collect::<String>(),
        'z' => { let z = z.unwrap_or(0); o += &match k { 1 => format!("{:+}", z / 60), 2 => format!("{}{:02}", if z < 0 { '-' } else { '+' }, z.abs() / 60), _ => fuso_t(z) } } 'K' => if let Some(z) = z { for _ in 0..k { o += &fuso_t(z) } }, 'g' => o += if c.nome.starts_with("en") { "A.D." } else { "d.C." }, _ => { for _ in 0..k { o.push(x) } } } i += k }
    o
}
/// Código padrão de uma letra → formato completo.
fn padrao(f: &str, c: &Cul) -> R<String> { let curta = if c.hora.contains("tt") { "h:mm tt" } else if c.hora.starts_with("H:") { "H:mm" } else { "HH:mm" }; Ok(match f { "d" => c.data.into(), "D" => c.longa.into(), "t" => curta.into(), "T" => c.hora.into(), "f" => format!("{} {curta}", c.longa), "F" => format!("{} {}", c.longa, c.hora), "g" => format!("{} {curta}", c.data), "G" => format!("{} {}", c.data, c.hora), "m" | "M" => if c.nome == "en-US" { "MMMM d" } else if c.nome.starts_with("pt") || c.nome.starts_with("es") { "d 'de' MMMM" } else { "d MMMM" }.into(), "y" | "Y" => if c.nome.starts_with("pt") || c.nome.starts_with("es") { "MMMM 'de' yyyy" } else { "MMMM yyyy" }.into(), "o" | "O" => "yyyy-MM-dd'T'HH:mm:ss.fffffffK".into(), "s" => "yyyy-MM-dd'T'HH:mm:ss".into(), "u" => "yyyy-MM-dd HH:mm:ss'Z'".into(), "r" | "R" => "ddd, dd MMM yyyy HH:mm:ss 'GMT'".into(), f if f.chars().count() == 1 => return expr(format!("formato de data desconhecido: {f}")), f => f.into() }) }
/// Texto de um valor de data, hora ou duração.
pub fn texto(m: &M, f: Option<&str>, c: &'static Cul) -> R<String> {
    if let M::Dur(d) = m.nu() { let us = d.num_microseconds().unwrap_or(0); let (n, u) = (us < 0, us.unsigned_abs()); let (di, h, mi, s, fr) = (u / 86_400_000_000, u / 3_600_000_000 % 24, u / 60_000_000 % 60, u / 1_000_000 % 60, u % 1_000_000); let sg = if n { "-" } else { "" }; let fr7 = format!("{:07}", fr * 10); return Ok(match f { None | Some("c" | "") => format!("{sg}{}{h:02}:{mi:02}:{s:02}{}", if di > 0 { format!("{di}.") } else { String::new() }, if fr > 0 { format!(".{fr7}") } else { String::new() }), Some("g") => format!("{sg}{}{h}:{mi:02}:{s:02}{}", if di > 0 { format!("{di}:") } else { String::new() }, if fr > 0 { format!("{}{}", c.dec, fr7.trim_end_matches('0')) } else { String::new() }), Some("G") => format!("{sg}{di}:{h:02}:{mi:02}:{s:02}{}{fr7}", c.dec), Some(f) => { let q: Vec<char> = f.chars().collect(); let mut o = String::new(); let mut i = 0; while i < q.len() { let x = q[i]; let mut k = 1; while i + k < q.len() && q[i + k] == x { k += 1 } match x { 'd' => o += &format!("{di:0>k$}"), 'h' => o += &format!("{h:0>k$}"), 'm' => o += &format!("{mi:0>k$}"), 's' => o += &format!("{s:0>k$}"), 'f' => o += &fr7[..k.min(7)], '\\' => { if let Some(z) = q.get(i + 1) { o.push(*z) } k = 2 } '\'' | '"' => { k = 1; while i + k < q.len() && q[i + k] != x { o.push(q[i + k]); k += 1 } k += 1 } _ => return expr("formato de duração inválido: separe com aspas ou barra invertida") } i += k } o } }) }
    let (d, z, pad) = match m.nu() { M::Data(d) => (meia(*d), None, c.data.to_owned()), M::Hora(h) => (base().date().and_time(*h), None, c.hora.to_owned()), M::DataHora(d) => (*d, None, format!("{} {}", c.data, c.hora)), M::Fuso(d, z) => (*d, Some(*z), format!("{} {} zzz", c.data, c.hora)), m => return m.nao("data, hora ou duração") };
    let mut f = match f { None | Some("") => pad, Some(f) => padrao(f, c)? }; if matches!(m.nu(), M::Data(_)) && f.ends_with("fffffffK") { f = "yyyy-MM-dd".into() } let (d, z) = if f.starts_with("ddd, dd MMM yyyy HH") && z.is_some() || f.ends_with("ss'Z'") { (d - Duration::minutes(z.unwrap_or(0) as i64), z) } else { (d, z) }; let k = if f.ends_with("'GMT'") { cul("en-US") } else { c }; Ok(escreve(d, z, &f, k))
}
#[derive(Default, Clone, Copy)] struct L { y: Option<i64>, m: Option<i64>, d: Option<i64>, h: Option<i64>, mi: i64, s: f64, z: Option<i32>, pm: Option<bool>, tem_h: bool }
fn ano2(y: i64, k: usize) -> i64 { if k <= 2 { if y < 50 { 2000 + y } else { 1900 + y } } else { y } }
/// Lê seguindo um formato exato.
fn le_fmt(s: &str, f: &str, c: &Cul) -> Option<L> {
    let (q, t): (Vec<char>, Vec<char>) = (f.chars().collect(), s.trim().chars().collect()); let (mut i, mut p, mut l) = (0, 0, L::default());
    let num = |p: &mut usize, max: usize, min: usize| -> Option<(i64, usize)> { let a = *p; while *p < t.len() && *p - a < max && t[*p].is_ascii_digit() { *p += 1 } if *p - a < min { return None } t[a..*p].iter().collect::<String>().parse().ok().map(|x| (x, *p - a)) };
    let nome = |p: &mut usize, l: &[&str], curto: bool| -> Option<i64> { let r: String = t[*p..].iter().collect::<String>().to_lowercase(); for (i, x) in l.iter().enumerate() { let x: String = if curto { x.chars().take(3).collect() } else { (*x).into() }; if r.starts_with(&x.to_lowercase()) { *p += x.chars().count(); if curto && t.get(*p) == Some(&'.') { *p += 1 } return Some(i as i64) } } None };
    while i < q.len() { let x = q[i]; let mut k = 1; while i + k < q.len() && q[i + k] == x { k += 1 } match x {
        'y' => { let (v, w) = num(&mut p, if k <= 2 { 2 } else { k.max(4) }, if k <= 2 { k } else { 4.min(k) })?; l.y = Some(ano2(v, w)) } 'M' if k > 2 => l.m = Some(nome(&mut p, &c.meses, k == 3)? + 1), 'M' => l.m = Some(num(&mut p, 2, k)?.0), 'd' if k > 2 => { nome(&mut p, &c.dias, k == 3)?; } 'd' => l.d = Some(num(&mut p, 2, k)?.0),
        'H' | 'h' => { l.h = Some(num(&mut p, 2, k.min(2))?.0); l.tem_h = true } 'm' => l.mi = num(&mut p, 2, k.min(2))?.0, 's' => l.s += num(&mut p, 2, k.min(2))?.0 as f64, 'f' | 'F' => { let (v, w) = num(&mut p, k, if x == 'f' { k } else { 0 }).unwrap_or((0, 1)); l.s += v as f64 / 10f64.powi(w as i32) } 't' => l.pm = Some(nome(&mut p, &c.am, false).or_else(|| nome(&mut p, &["AM", "PM"], false)).or_else(|| nome(&mut p, &["A", "P"], false))? == 1),
        'z' | 'K' => { let r: String = t[p..].iter().collect(); let (z, w) = le_fuso(&r)?; l.z = Some(z); p += w } '\\' => { if t.get(p) != q.get(i + 1) { return None } p += 1; k = 2 } '\'' | '"' => { k = 1; while i + k < q.len() && q[i + k] != x { if t.get(p) != Some(&q[i + k]) { return None } p += 1; k += 1 } k += 1 } '%' => k = 1, _ => for _ in 0..k { if t.get(p) != Some(&x) { return None } p += 1 } } i += k }
    if p < t.len() { None } else { Some(l) }
}
fn le_fuso(r: &str) -> Option<(i32, usize)> { let b = r.as_bytes(); match b.first()? { b'Z' | b'z' => Some((0, 1)), s @ (b'+' | b'-') => { let d: String = r[1..].chars().take_while(|c| c.is_ascii_digit() || *c == ':').collect(); let (h, m) = if let Some((h, m)) = d.split_once(':') { (h.parse::<i32>().ok()?, m.parse::<i32>().ok()?) } else if d.len() > 2 { (d[..d.len() - 2].parse().ok()?, d[d.len() - 2..].parse().ok()?) } else { (d.parse().ok()?, 0) }; if h > 14 || m > 59 { return None } Some(((h * 60 + m) * if *s == b'-' { -1 } else { 1 }, 1 + d.len())) } _ => None } }
/// Lê data e hora livres: ISO, na ordem da cultura ou com o mês por extenso.
fn le_livre(s: &str, c: &Cul) -> Option<L> {
    let mut s = s.trim().to_owned(); let mut l = L::default(); if s.is_empty() { return None } for (i, a) in [("am", false), ("pm", true), ("a. m.", false), ("p. m.", true)] { if s.to_lowercase().ends_with(i) { l.pm = Some(a); s.truncate(s.len() - i.len()); s = s.trim_end().into(); break } }
    let dig = |x: &str| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()); // compacto: 20260131 ou 20260131T101500
    let (a, b) = s.split_once(['T', ' ']).unwrap_or((&s, "")); if dig(a) && a.len() == 8 { l.y = a[..4].parse().ok(); l.m = a[4..6].parse().ok(); l.d = a[6..].parse().ok(); if dig(b) && b.len() >= 4 { l.tem_h = true; l.h = b[..2].parse().ok(); l.mi = b[2..4].parse().ok()?; l.s = b.get(4..6).and_then(|x| x.parse().ok()).unwrap_or(0.0); return Some(l) } if b.is_empty() { return Some(l) } s = b.into() }
    if let Some(i) = s.find(':') { // separa a hora
        let ini = s[..i].rfind(|c: char| !c.is_ascii_digit()).map_or(0, |k| k + s[k..].chars().next().map_or(1, char::len_utf8)); let mut h = s[ini..].to_owned(); let d = s[..ini].trim_end_matches(['T', 't', ' ', ',']).to_owned(); if let Some(k) = h.find(['Z', 'z', '+', '-']) { let (z, w) = le_fuso(&h[k..])?; if k + w != h.len() { return None } l.z = Some(z); h.truncate(k) } let v: Vec<&str> = h.trim().split(':').collect(); if v.len() > 3 { return None } l.h = Some(v[0].parse().ok()?); l.mi = v[1].parse().ok()?; l.s = v.get(2).map_or(Some(0.0), |x| x.replace(',', ".").parse().ok())?; l.tem_h = true; s = d }
    else if l.pm.is_some() { let k = s.rfind(' ').map_or(0, |k| k + 1); l.h = Some(s[k..].parse().ok()?); l.tem_h = true; s = s[..k].trim().into() }
    let low = s.to_lowercase(); let ps: Vec<&str> = low.split(|c: char| matches!(c, '/' | '-' | '.' | ' ' | ',')).filter(|x| !x.is_empty() && *x != "de" && *x != "of").collect(); if ps.is_empty() { return if l.tem_h || l.y.is_some() { Some(l) } else { None } }
    let mut ns: Vec<(i64, usize)> = vec![]; for p in &ps { if dig(p) { ns.push((p.parse().ok()?, p.len())) } else { let ac = |ls: &[&'static str; 12]| ls.iter().position(|m| m.to_lowercase() == *p || p.chars().count() >= 3 && m.to_lowercase().chars().take(3).eq(p.chars())); if let Some(m) = ac(&c.meses).or_else(|| ac(&cul("en-US").meses)) { if l.m.is_some() { return None } l.m = Some(m as i64 + 1) } else if !c.dias.iter().chain(&cul("en-US").dias).any(|d| { let d = d.to_lowercase(); d == *p || d.split('-').any(|x| x == *p) || d.chars().take(3).eq(p.chars()) }) { return None } } }
    if l.m.is_some() { match ns.as_slice() { [(a, 4), (d, _)] => { l.y = Some(*a); l.d = Some(*d) } [(d, _), (a, w)] => { l.d = Some(*d); l.y = Some(ano2(*a, *w)) } [(a, 4)] => { l.y = Some(*a); l.d = Some(1) } [(d, _)] => l.d = Some(*d), _ => return None } return Some(l) }
    match ns.as_slice() { [(a, 3..), (m, _), (d, _)] => { l.y = Some(*a); l.m = Some(*m); l.d = Some(*d) } [(a, _), (b, _), (y, w)] => { l.y = Some(ano2(*y, *w)); let mdy = c.data.starts_with('M'); l.m = Some(if mdy { *a } else { *b }); l.d = Some(if mdy { *b } else { *a }) } [(a, 4), (m, _)] => { l.y = Some(*a); l.m = Some(*m); l.d = Some(1) } [(m, _), (a, 4)] => { l.y = Some(*a); l.m = Some(*m); l.d = Some(1) } [(a, _), (b, _)] => { let mdy = c.data.starts_with('M'); l.m = Some(if mdy { *a } else { *b }); l.d = Some(if mdy { *b } else { *a }) } _ => return None } Some(l)
}
/// Lê o texto e devolve o tipo pedido: 'd' data, 'h' hora, 't' data e hora, 'z' com fuso.
pub fn le(cx: &Cx, s: &str, k: char, f: Option<&str>, c: &'static Cul) -> R<M> {
    let nome = match k { 'd' => "data", 'h' => "hora", 't' => "data e hora", _ => "data, hora e fuso" }; let ruim = || E::det("DataFormat.Error", format!("não dá para converter \"{s}\" em {nome}"), t(s));
    let l = match f { Some(f) => le_fmt(s, &padrao(f, c)?, c), None => le_livre(s, c) }.ok_or_else(ruim)?; let mut h = l.h.unwrap_or(0); if let Some(pm) = l.pm { if !(1..=12).contains(&h) { return Err(ruim()) } h = h % 12 + if pm { 12 } else { 0 } } let hr = hora(h, l.mi, l.s).map_err(|_| ruim())?; if k == 'h' { if !l.tem_h { return Err(ruim()) } return Ok(M::Hora(hr)) }
    let tem = l.y.is_some() || l.m.is_some() || l.d.is_some(); if !tem && k == 'd' { return Err(ruim()) } let hoje = cx.agora.date(); let d = if tem { data(l.y.unwrap_or(hoje.year() as i64), l.m.unwrap_or(1), l.d.unwrap_or(1)).map_err(|_| ruim())? } else { hoje };
    Ok(match k { 'd' => M::Data(d), 't' => { let x = d.and_time(hr); M::DataHora(match l.z { Some(z) => x + Duration::minutes((cx.fuso - z) as i64), None => x }) } _ => M::Fuso(d.and_time(hr), l.z.unwrap_or(cx.fuso)) })
}
/// Converte qualquer valor para data ('d'), hora ('h'), data e hora ('t') ou com fuso ('z').
pub fn converte(cx: &Cx, m: &M, k: char, c: &'static Cul) -> R<M> {
    let (d, z) = match m.nu() { M::Nulo => return Ok(M::Nulo), M::Txt(s) => return le(cx, s, k, None, c), M::Data(d) => (meia(*d), None), M::DataHora(d) => (*d, None), M::Fuso(d, z) => if k == 'z' { return Ok(m.nu().clone()) } else { (*d + Duration::minutes((cx.fuso - z) as i64), Some(*z)) }, M::Hora(h) => (base().date().and_time(*h), None), M::Num(x) => if k == 'h' { if !(0.0..1.0).contains(x) { return expr("a hora precisa ser um número entre 0 e 1") } (base() + Duration::milliseconds((x * 864e5).round() as i64), None) } else { (de_serie(*x)?, None) }, m => return m.nao("data") }; let _ = z;
    Ok(match k { 'd' => { if let M::Hora(_) = m.nu() { return m.nao("data") } M::Data(d.date()) } 'h' => { if let M::Data(_) = m.nu() { return Ok(M::Hora(NaiveTime::MIN)) } M::Hora(d.time()) } 't' => M::DataHora(d), _ => M::Fuso(d, cx.fuso) })
}
fn mais_meses(d: NaiveDate, n: i64) -> R<NaiveDate> { let t = d.year() as i64 * 12 + d.month0() as i64 + n; let (y, m) = (t.div_euclid(12), t.rem_euclid(12) + 1); if !(1..=9999).contains(&y) { return expr("a data ficou fora do limite") } data(y, m, (d.day() as i64).min(dias_mes(y as i32, m as u32) as i64)) }
pub fn dias_mes(y: i32, m: u32) -> u32 { match m { 2 => if NaiveDate::from_ymd_opt(y, 2, 29).is_some() { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 } }
/// Troca só o dia, mantendo hora e fuso.
fn com_dia(m: &M, f: impl Fn(NaiveDate) -> R<NaiveDate>) -> R<M> { Ok(match m { M::Data(d) => M::Data(f(*d)?), M::DataHora(d) => M::DataHora(f(d.date())?.and_time(d.time())), M::Fuso(d, z) => M::Fuso(f(d.date())?.and_time(d.time()), *z), m => return m.nao("data") }) }
fn dia(m: &M) -> R<NaiveDate> { m.quando().map(|d| d.date()).map_or_else(|| m.nao("data"), Ok) }
fn hr(m: &M) -> R<NaiveTime> { match m { M::Hora(h) => Ok(*h), m => m.quando().map(|d| d.time()).map_or_else(|| m.nao("hora"), Ok) } }
/// Começo ou fim de um período, mantendo o tipo.
fn borda(m: &M, fim: bool, f: impl Fn(NaiveDate) -> R<(NaiveDate, NaiveDate)>) -> R<M> { let (a, b) = f(dia(m)?)?; let r = if fim { b } else { a }; let h = if fim { NaiveTime::from_hms_nano_opt(23, 59, 59, 999_999_900).unwrap_or_default() } else { NaiveTime::MIN }; Ok(match m { M::Data(_) => M::Data(r), M::Fuso(_, z) => M::Fuso(r.and_time(h), *z), _ => M::DataHora(r.and_time(h)) }) }
fn prim(c: &Cx, m: &M) -> R<u32> { let _ = c; if m.nulo() { return Ok(if c.cul.nome == "de-DE" || c.cul.nome == "fr-FR" || c.cul.nome == "es-ES" || c.cul.nome == "it-IT" || c.cul.nome == "en-GB" { 1 } else { 0 }) } let k = m.int()?; if !(0..7).contains(&k) { return expr("o primeiro dia da semana vai de 0 (domingo) a 6 (sábado)") } Ok(k as u32) }
fn na_semana(d: NaiveDate, p: u32) -> u32 { (d.weekday().num_days_from_sunday() + 7 - p) % 7 }
pub fn semana_ano(d: NaiveDate, p: u32) -> u32 { let j = NaiveDate::from_ymd_opt(d.year(), 1, 1).unwrap_or(d); (d.ordinal0() + na_semana(j, p)) / 7 + 1 }
fn per(m: &M, u: &str, fim: bool, p: u32) -> R<M> { borda(m, fim, |d| { let ini = match u { "dia" => return Ok((d, d)), "semana" => { let a = d - Duration::days(na_semana(d, p) as i64); return Ok((a, a + Duration::days(6))) } "mes" => data(d.year() as i64, d.month() as i64, 1)?, "tri" => data(d.year() as i64, d.month0() as i64 / 3 * 3 + 1, 1)?, _ => data(d.year() as i64, 1, 1)? }; let n = match u { "mes" => 1, "tri" => 3, _ => 12 }; let f = mais_meses(ini, n - 1)?; Ok((ini, data(f.year() as i64, f.month() as i64, dias_mes(f.year(), f.month()) as i64)?)) }) }
fn ops(c: &Cx, a: &[M]) -> R<(Option<String>, &'static Cul)> { match ar(a, 1) { M::Reg(_) => { let f = opcao(c, &a[1], "Format")?; let k = opcao(c, &a[1], "Culture")?; Ok((if f.nulo() { None } else { Some(f.txt()?.to_string()) }, cu(c, &k)?)) } M::Nulo => Ok((None, cu(c, ar(a, 2))?)), M::Txt(s) => Ok((Some(s.to_string()), cu(c, ar(a, 2))?)), m => m.nao("texto ou registro de opções") } }
fn de_texto(c: &Cx, a: &[M], k: char) -> R<M> { let (f, u) = match ar(a, 1) { M::Txt(s) => (None, cul(s)), _ => ops(c, a)? }; le(c, &a[0].txt()?, k, f.as_deref(), u) }
fn p_texto(c: &Cx, a: &[M], ok: fn(&M) -> bool, q: &str) -> R<M> { if !ok(&a[0]) { return a[0].nao(q) } let (f, k) = ops(c, a)?; Ok(t(texto(&a[0], f.as_deref(), k)?)) }
fn nome_de(c: &Cx, a: &[M], mes: bool) -> R<M> { let d = dia(&a[0])?; let k = cu(c, ar(a, 1))?; Ok(t(if mes { k.meses[d.month0() as usize] } else { k.dias[d.weekday().num_days_from_sunday() as usize] })) }
fn seg(d: &M) -> R<f64> { match d { M::Dur(d) => Ok(d.num_microseconds().unwrap_or(0) as f64 / 1e6), m => m.nao("duração") } }
fn filetime(m: &M) -> R<NaiveDateTime> { let d = NaiveDate::from_ymd_opt(1601, 1, 1).map(meia).unwrap_or_default(); d.checked_add_signed(Duration::microseconds((m.num()? / 10.0) as i64)).ok_or_else(|| E::novo("Expression.Error", "a data ficou fora do limite")) }
fn some(m: &M, d: Duration) -> R<M> { let f = || E::novo("Expression.Error", "a data ficou fora do limite"); Ok(match m { M::Data(x) => M::Data(meia(*x).checked_add_signed(d).ok_or_else(f)?.date()), M::DataHora(x) => M::DataHora(x.checked_add_signed(d).ok_or_else(f)?), M::Fuso(x, z) => M::Fuso(x.checked_add_signed(d).ok_or_else(f)?, *z), m => return m.nao("data") }) }
/// Quantos períodos `m` está à frente de agora (negativo: atrás).
fn janela(c: &Cx, m: &M, u: &str) -> R<i64> {
    let x = match m { M::Fuso(d, z) => *d + Duration::minutes((c.fuso - z) as i64), m => m.quando().map_or_else(|| m.nao("data"), Ok)? }; let a = c.agora; let s = |d: NaiveDateTime| d.and_utc().timestamp(); let dd = |d: NaiveDateTime| (d.date() - base().date()).num_days(); let p = prim(c, &M::Nulo)? as i64; let mm = |d: NaiveDateTime| d.year() as i64 * 12 + d.month0() as i64;
    Ok(match u { "Day" => dd(x) - dd(a), "Week" => (dd(x) + 6 - p).div_euclid(7) - (dd(a) + 6 - p).div_euclid(7), "Month" => mm(x) - mm(a), "Quarter" => mm(x).div_euclid(3) - mm(a).div_euclid(3), "Year" => (x.year() - a.year()) as i64, "Hour" => s(x).div_euclid(3600) - s(a).div_euclid(3600), "Minute" => s(x).div_euclid(60) - s(a).div_euclid(60), "Second" => s(x) - s(a), _ => return expr("período desconhecido") })
}
/// `Date.IsInNextNDays` e as demais da família, escritas na própria linguagem.
pub fn familia(k: &str) -> Option<String> {
    let (mod_, r) = k.strip_prefix("Date.IsIn").map(|r| ("Date", r)).or_else(|| k.strip_prefix("DateTime.IsIn").map(|r| ("DateTime", r)))?; let us: &[&str] = if mod_ == "Date" { &["Day", "Week", "Month", "Quarter", "Year"] } else { &["Hour", "Minute", "Second"] };
    for u in us { for (p, de, ate) in [("Current", "0", "0"), ("Next", "1", "1"), ("Previous", "-1", "-1")] { if r == format!("{p}{u}") { return Some(format!("(d) => #\"#Janela\"(d, \"{u}\", {de}, {ate})")) } } if r == format!("NextN{u}s") { return Some(format!("(d, n as number) => #\"#Janela\"(d, \"{u}\", 1, n)")) } if r == format!("PreviousN{u}s") { return Some(format!("(d, n as number) => #\"#Janela\"(d, \"{u}\", -n, -1)")) } } None
}
pub static FS: &[Nat] = nats![
    "#Janela" 4 4 'n' |c, a| { let k = janela(c, &a[0], &a[1].txt()?)?; Ok(M::Log(k >= a[2].int()? && k <= a[3].int()?)) };
    "Date.IsInYearToDate" 1 1 'n' |c, a| { let d = dia(&a[0])?; Ok(M::Log(d.year() == c.agora.year() && d <= c.agora.date())) };
    "#date" 3 3 'x' |_, a| Ok(M::Data(data(a[0].int()?, a[1].int()?, a[2].int()?)?));
    "#time" 3 3 'x' |_, a| Ok(M::Hora(hora(a[0].int()?, a[1].int()?, a[2].num()?)?));
    "#datetime" 6 6 'x' |_, a| Ok(M::DataHora(data(a[0].int()?, a[1].int()?, a[2].int()?)?.and_time(hora(a[3].int()?, a[4].int()?, a[5].num()?)?)));
    "#datetimezone" 8 8 'x' |_, a| { let (h, m) = (a[6].int()?, a[7].int()?); if h.abs() > 14 || m.abs() > 59 { return expr("fuso fora do limite (-14 a 14 horas)") } Ok(M::Fuso(data(a[0].int()?, a[1].int()?, a[2].int()?)?.and_time(hora(a[3].int()?, a[4].int()?, a[5].num()?)?), (h * 60 + if h < 0 { -m.abs() } else { m }) as i32)) };
    "#duration" 4 4 'x' |_, a| { let s = a[0].num()? * 86400.0 + a[1].num()? * 3600.0 + a[2].num()? * 60.0 + a[3].num()?; if s.abs() > 9e11 { return expr("duração fora do limite") } Ok(M::Dur(Duration::microseconds((s * 1e6).round() as i64))) };
    "Date.AddDays" 2 2 'n' |_, a| some(&a[0], Duration::days(a[1].int()?.clamp(-9_000_000, 9_000_000)));
    "Date.AddWeeks" 2 2 'n' |_, a| some(&a[0], Duration::days(a[1].int()?.clamp(-1_000_000, 1_000_000) * 7));
    "Date.AddMonths" 2 2 'n' |_, a| { let k = a[1].int()?; com_dia(&a[0], |d| mais_meses(d, k)) };
    "Date.AddQuarters" 2 2 'n' |_, a| { let k = a[1].int()?; com_dia(&a[0], |d| mais_meses(d, k * 3)) };
    "Date.AddYears" 2 2 'n' |_, a| { let k = a[1].int()?; com_dia(&a[0], |d| mais_meses(d, k * 12)) };
    "Date.Day" 1 1 'n' |_, a| Ok(n(dia(&a[0])?.day()));
    "Date.Month" 1 1 'n' |_, a| Ok(n(dia(&a[0])?.month()));
    "Date.Year" 1 1 'n' |_, a| Ok(n(dia(&a[0])?.year()));
    "Date.DayOfWeek" 1 2 'n' |c, a| Ok(n(na_semana(dia(&a[0])?, prim(c, ar(a, 1))?)));
    "Date.DayOfWeekName" 1 2 'n' |c, a| nome_de(c, a, false);
    "Date.MonthName" 1 2 'n' |c, a| nome_de(c, a, true);
    "Date.DayOfYear" 1 1 'n' |_, a| Ok(n(dia(&a[0])?.ordinal()));
    "Date.DaysInMonth" 1 1 'n' |_, a| { let d = dia(&a[0])?; Ok(n(dias_mes(d.year(), d.month()))) };
    "Date.QuarterOfYear" 1 1 'n' |_, a| Ok(n(dia(&a[0])?.month0() / 3 + 1));
    "Date.WeekOfYear" 1 2 'n' |c, a| Ok(n(semana_ano(dia(&a[0])?, prim(c, ar(a, 1))?)));
    "Date.WeekOfMonth" 1 2 'n' |c, a| { let d = dia(&a[0])?; let p = prim(c, ar(a, 1))?; let i = d - Duration::days(d.day0() as i64); Ok(n((d.day0() + na_semana(i, p)) / 7 + 1)) };
    "Date.IsLeapYear" 1 1 'n' |_, a| Ok(M::Log(dias_mes(dia(&a[0])?.year(), 2) == 29));
    "Date.StartOfDay" 1 1 'n' |_, a| per(&a[0], "dia", false, 0);
    "Date.EndOfDay" 1 1 'n' |_, a| per(&a[0], "dia", true, 0);
    "Date.StartOfWeek" 1 2 'n' |c, a| per(&a[0], "semana", false, prim(c, ar(a, 1))?);
    "Date.EndOfWeek" 1 2 'n' |c, a| per(&a[0], "semana", true, prim(c, ar(a, 1))?);
    "Date.StartOfMonth" 1 1 'n' |_, a| per(&a[0], "mes", false, 0);
    "Date.EndOfMonth" 1 1 'n' |_, a| per(&a[0], "mes", true, 0);
    "Date.StartOfQuarter" 1 1 'n' |_, a| per(&a[0], "tri", false, 0);
    "Date.EndOfQuarter" 1 1 'n' |_, a| per(&a[0], "tri", true, 0);
    "Date.StartOfYear" 1 1 'n' |_, a| per(&a[0], "ano", false, 0);
    "Date.EndOfYear" 1 1 'n' |_, a| per(&a[0], "ano", true, 0);
    "Date.From" 1 2 'x' |c, a| converte(c, &a[0], 'd', cu(c, ar(a, 1))?);
    "DateTime.From" 1 2 'x' |c, a| converte(c, &a[0], 't', cu(c, ar(a, 1))?);
    "DateTimeZone.From" 1 2 'x' |c, a| converte(c, &a[0], 'z', cu(c, ar(a, 1))?);
    "Time.From" 1 2 'x' |c, a| converte(c, &a[0], 'h', cu(c, ar(a, 1))?);
    "Date.FromText" 1 2 'n' |c, a| de_texto(c, a, 'd');
    "DateTime.FromText" 1 2 'n' |c, a| de_texto(c, a, 't');
    "DateTimeZone.FromText" 1 2 'n' |c, a| de_texto(c, a, 'z');
    "Time.FromText" 1 2 'n' |c, a| de_texto(c, a, 'h');
    "Date.ToText" 1 3 'n' |c, a| p_texto(c, a, |m| matches!(m, M::Data(_)), "data");
    "DateTime.ToText" 1 3 'n' |c, a| p_texto(c, a, |m| matches!(m, M::DataHora(_)), "data e hora");
    "DateTimeZone.ToText" 1 3 'n' |c, a| p_texto(c, a, |m| matches!(m, M::Fuso(..)), "data, hora e fuso");
    "Time.ToText" 1 3 'n' |c, a| p_texto(c, a, |m| matches!(m, M::Hora(_)), "hora");
    "Duration.ToText" 1 2 'n' |c, a| p_texto(c, a, |m| matches!(m, M::Dur(_)), "duração");
    "Date.ToRecord" 1 1 'x' |_, a| { let d = dia(&a[0])?; Ok(reg(vec![("Year", n(d.year())), ("Month", n(d.month())), ("Day", n(d.day()))])) };
    "Time.ToRecord" 1 1 'x' |_, a| { let h = hr(&a[0])?; Ok(reg(vec![("Hour", n(h.hour())), ("Minute", n(h.minute())), ("Second", n(h.second() as f64 + h.nanosecond() as f64 / 1e9))])) };
    "DateTime.ToRecord" 1 1 'x' |_, a| { let (d, h) = (dia(&a[0])?, hr(&a[0])?); Ok(reg(vec![("Year", n(d.year())), ("Month", n(d.month())), ("Day", n(d.day())), ("Hour", n(h.hour())), ("Minute", n(h.minute())), ("Second", n(h.second() as f64 + h.nanosecond() as f64 / 1e9))])) };
    "DateTimeZone.ToRecord" 1 1 'x' |_, a| match &a[0] { M::Fuso(x, z) => { let (d, h) = (x.date(), x.time()); Ok(reg(vec![("Year", n(d.year())), ("Month", n(d.month())), ("Day", n(d.day())), ("Hour", n(h.hour())), ("Minute", n(h.minute())), ("Second", n(h.second() as f64 + h.nanosecond() as f64 / 1e9)), ("ZoneHours", n(z / 60)), ("ZoneMinutes", n(z % 60))])) } m => m.nao("data, hora e fuso") };
    "Duration.ToRecord" 1 1 'x' |_, a| { let s = seg(&a[0])?; Ok(reg(vec![("Days", n((s / 86400.0).trunc())), ("Hours", n((s / 3600.0).trunc() % 24.0)), ("Minutes", n((s / 60.0).trunc() % 60.0)), ("Seconds", n(s % 60.0))])) };
    "DateTime.AddZone" 2 3 'n' |_, a| match &a[0] { M::DataHora(d) => { let m = if ar(a, 2).nulo() { 0 } else { a[2].int()? }; let h = a[1].int()?; if h.abs() > 14 { return expr("fuso fora do limite (-14 a 14 horas)") } Ok(M::Fuso(*d, (h * 60 + if h < 0 { -m.abs() } else { m }) as i32)) } m => m.nao("data e hora") };
    "DateTime.Date" 1 1 'n' |_, a| Ok(M::Data(dia(&a[0])?));
    "DateTime.Time" 1 1 'n' |_, a| Ok(M::Hora(hr(&a[0])?));
    "DateTime.LocalNow" 0 0 'x' |_, _| Ok(M::DataHora(chrono::Local::now().naive_local()));
    "DateTime.FixedLocalNow" 0 0 'x' |c, _| Ok(M::DataHora(c.agora));
    "DateTime.FromFileTime" 1 1 'n' |c, a| Ok(M::DataHora(filetime(&a[0])? + Duration::minutes(c.fuso as i64)));
    "DateTimeZone.FromFileTime" 1 1 'n' |c, a| Ok(M::Fuso(filetime(&a[0])? + Duration::minutes(c.fuso as i64), c.fuso));
    "DateTimeZone.LocalNow" 0 0 'x' |c, _| Ok(M::Fuso(chrono::Local::now().naive_local(), c.fuso));
    "DateTimeZone.FixedLocalNow" 0 0 'x' |c, _| Ok(M::Fuso(c.agora, c.fuso));
    "DateTimeZone.UtcNow" 0 0 'x' |_, _| Ok(M::Fuso(chrono::Utc::now().naive_utc(), 0));
    "DateTimeZone.FixedUtcNow" 0 0 'x' |c, _| Ok(M::Fuso(c.agora - Duration::minutes(c.fuso as i64), 0));
    "DateTimeZone.RemoveZone" 1 1 'n' |_, a| match &a[0] { M::Fuso(d, _) => Ok(M::DataHora(*d)), m => m.nao("data, hora e fuso") };
    "DateTimeZone.SwitchZone" 2 3 'n' |_, a| match &a[0] { M::Fuso(d, z) => { let m = if ar(a, 2).nulo() { 0 } else { a[2].int()? }; let h = a[1].int()?; if h.abs() > 14 { return expr("fuso fora do limite (-14 a 14 horas)") } let k = (h * 60 + if h < 0 { -m.abs() } else { m }) as i32; Ok(M::Fuso(*d + Duration::minutes((k - z) as i64), k)) } m => m.nao("data, hora e fuso") };
    "DateTimeZone.ToLocal" 1 1 'n' |c, a| match &a[0] { M::Fuso(d, z) => Ok(M::Fuso(*d + Duration::minutes((c.fuso - z) as i64), c.fuso)), m => m.nao("data, hora e fuso") };
    "DateTimeZone.ToUtc" 1 1 'n' |_, a| match &a[0] { M::Fuso(d, z) => Ok(M::Fuso(*d - Duration::minutes(*z as i64), 0)), m => m.nao("data, hora e fuso") };
    "DateTimeZone.ZoneHours" 1 1 'n' |_, a| match &a[0] { M::Fuso(_, z) => Ok(n(z / 60)), m => m.nao("data, hora e fuso") };
    "DateTimeZone.ZoneMinutes" 1 1 'n' |_, a| match &a[0] { M::Fuso(_, z) => Ok(n(z % 60)), m => m.nao("data, hora e fuso") };
    "Time.Hour" 1 1 'n' |_, a| Ok(n(hr(&a[0])?.hour()));
    "Time.Minute" 1 1 'n' |_, a| Ok(n(hr(&a[0])?.minute()));
    "Time.Second" 1 1 'n' |_, a| { let h = hr(&a[0])?; Ok(n(h.second() as f64 + h.nanosecond() as f64 / 1e9)) };
    "Time.StartOfHour" 1 1 'n' |_, a| hora_b(&a[0], false);
    "Time.EndOfHour" 1 1 'n' |_, a| hora_b(&a[0], true);
    "Duration.Days" 1 1 'n' |_, a| Ok(n((seg(&a[0])? / 86400.0).trunc()));
    "Duration.Hours" 1 1 'n' |_, a| Ok(n((seg(&a[0])? / 3600.0).trunc() % 24.0));
    "Duration.Minutes" 1 1 'n' |_, a| Ok(n((seg(&a[0])? / 60.0).trunc() % 60.0));
    "Duration.Seconds" 1 1 'n' |_, a| Ok(n(seg(&a[0])? % 60.0));
    "Duration.TotalDays" 1 1 'n' |_, a| Ok(n(seg(&a[0])? / 86400.0));
    "Duration.TotalHours" 1 1 'n' |_, a| Ok(n(seg(&a[0])? / 3600.0));
    "Duration.TotalMinutes" 1 1 'n' |_, a| Ok(n(seg(&a[0])? / 60.0));
    "Duration.TotalSeconds" 1 1 'n' |_, a| Ok(n(seg(&a[0])?));
    "Duration.From" 1 1 'n' |_, a| match &a[0] { M::Dur(_) => Ok(a[0].clone()), M::Num(x) if x.abs() < 1e7 => Ok(M::Dur(Duration::microseconds((x * 864e8).round() as i64))), M::Txt(s) => le_dur(s), m => m.nao("duração") };
    "Duration.FromText" 1 1 'n' |_, a| le_dur(&a[0].txt()?);
];
fn hora_b(m: &M, fim: bool) -> R<M> { let f = |h: NaiveTime| if fim { NaiveTime::from_hms_nano_opt(h.hour(), 59, 59, 999_999_900) } else { NaiveTime::from_hms_opt(h.hour(), 0, 0) }.unwrap_or(h); Ok(match m { M::Hora(h) => M::Hora(f(*h)), M::DataHora(d) => M::DataHora(d.date().and_time(f(d.time()))), M::Fuso(d, z) => M::Fuso(d.date().and_time(f(d.time())), *z), m => return m.nao("hora") }) }
/// [-][d.]hh:mm[:ss[.fff]] ou ISO 8601 (P1DT2H).
fn le_dur(s: &str) -> R<M> {
    let ruim = || E::det("DataFormat.Error", format!("não dá para converter \"{s}\" em duração"), t(s)); let q = s.trim(); let (n, q) = q.strip_prefix('-').map_or((1.0, q), |q| (-1.0, q)); let mut tot = 0.0;
    if let Some(r) = q.strip_prefix('P') { let mut hora = false; let mut a = String::new(); for c in r.chars() { match c { 'T' => hora = true, '0'..='9' | '.' => a.push(c), 'D' | 'H' | 'M' | 'S' => { let k = match c { 'D' if !hora => 86400.0, 'H' if hora => 3600.0, 'M' if hora => 60.0, 'S' if hora => 1.0, _ => return Err(ruim()) }; tot += std::mem::take(&mut a).parse::<f64>().map_err(|_| ruim())? * k } _ => return Err(ruim()) } } if !a.is_empty() || r.is_empty() { return Err(ruim()) } }
    else if let Ok(d) = q.parse::<u32>() { tot = d as f64 * 86400.0 } else { let v: Vec<&str> = q.split(':').collect(); if !(2..=3).contains(&v.len()) { return Err(ruim()) } let (d, h) = v[0].split_once('.').unwrap_or(("0", v[0])); let p = |x: &str| x.parse::<f64>().map_err(|_| ruim()); let (d, h, m, sg) = (p(d)?, p(h)?, p(v[1])?, v.get(2).map_or(Ok(0.0), |x| p(x))?); if h >= 24.0 || m >= 60.0 || sg >= 60.0 { return Err(ruim()) } tot = d * 86400.0 + h * 3600.0 + m * 60.0 + sg }
    if tot > 9e11 { return Err(ruim()) } Ok(M::Dur(Duration::microseconds((n * tot * 1e6).round() as i64)))
}
