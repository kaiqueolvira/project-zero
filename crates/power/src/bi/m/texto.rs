//! Funções M de texto e número, e a conversão de valores para texto.
use super::{aval::Cx, ler::Nome, nativas::{ar, cu, nats, Nat}, tempo, valor::*};
use std::rc::Rc;

/// Número no formato geral, com o separador decimal da cultura.
pub fn num_g(x: f64, c: &Cul) -> String {
    if x.is_nan() { return "NaN".into() } if x.is_infinite() { return if x > 0.0 { "∞" } else { "-∞" }.into() } if x == 0.0 { return "0".into() }
    let s = format!("{:e}", x); let (m, e) = s.split_once('e').unwrap_or((&s, "0")); let e: i32 = e.parse().unwrap_or(0);
    let r = if (-5..15).contains(&e) { format!("{x}") } else { format!("{m}E{}{:02}", if e < 0 { '-' } else { '+' }, e.abs()) }; if c.dec == '.' { r } else { r.replace('.', &c.dec.to_string()) }
}
fn milhar(int: &str, c: &Cul) -> String { let n = int.len(); int.chars().enumerate().flat_map(|(i, d)| if i > 0 && (n - i) % 3 == 0 { vec![c.mil, d] } else { vec![d] }).collect() }
/// Arredonda com a regra pedida: 0 cima, 1 baixo, 2 longe do zero, 3 para o zero, 4 par.
pub fn arred(x: f64, d: i32, modo: i64) -> f64 {
    let p = 10f64.powi(d.clamp(-300, 300)); let y = if d == 0 { x } else { x * p }; if !y.is_finite() { return x } let y2 = (y * 1e6).round() / 1e6; let y = if (y - y2).abs() < y.abs() * 1e-15 + 1e-12 { y2 } else { y };
    let f = y.floor(); let k = y - f; let r = if k < 0.5 { f } else if k > 0.5 { f + 1.0 } else { match modo { 0 => f + 1.0, 1 => f, 2 => if y < 0.0 { f } else { f + 1.0 }, 3 => if y < 0.0 { f + 1.0 } else { f }, _ => if f % 2.0 == 0.0 { f } else { f + 1.0 } } }; if d == 0 { r } else { r / p }
}
fn fixo(x: f64, d: usize, c: &Cul, mil: bool) -> String { let s = format!("{:.*}", d, arred(x.abs(), d as i32, 2)); let (i, f) = s.split_once('.').unwrap_or((&s, "")); let zero = s.bytes().all(|b| b == b'0' || b == b'.'); format!("{}{}{}{}", if x < 0.0 && !zero { "-" } else { "" }, if mil { milhar(i, c) } else { i.into() }, if d > 0 { c.dec.to_string() } else { String::new() }, f) }
/// Formata um número com código padrão (N2, P1, X…) ou personalizado (#,##0.00).
pub fn fmt_num(x: f64, f: &str, c: &Cul) -> R<String> {
    let f0 = f.chars().next(); let Some(k) = f0 else { return Ok(num_g(x, c)) }; let prec: Option<usize> = f[k.len_utf8()..].parse().ok(); let padrao = k.is_ascii_alphabetic() && (f.len() == 1 || prec.is_some()); if prec.is_some_and(|p| p > 99) { return expr("precisão alta demais no formato") }
    if padrao { return Ok(match k.to_ascii_uppercase() {
        'G' | 'R' => match prec { Some(p) if p > 0 && k.to_ascii_uppercase() == 'G' && x != 0.0 => { let e = x.abs().log10().floor() as i32; num_g(arred(x, p as i32 - 1 - e, 2), c) } _ => num_g(x, c) },
        'F' => fixo(x, prec.unwrap_or(2), c, false), 'N' => fixo(x, prec.unwrap_or(2), c, true), 'P' => { let s = fixo(x * 100.0, prec.unwrap_or(2), c, true); if c.nome == "en-US" || c.nome == "pt-BR" || c.nome == "en-GB" { s + "%" } else { s + "\u{a0}%" } }
        'C' => { let s = fixo(x.abs(), prec.unwrap_or(2), c, true); let neg = if x < 0.0 { "-" } else { "" }; if c.moeda == "€" { format!("{neg}{s} €") } else { format!("{neg}{}{s}", c.moeda) } }
        'D' => { if x.fract() != 0.0 { return expr("o formato D só aceita número inteiro") } format!("{}{:0>w$}", if x < 0.0 { "-" } else { "" }, format!("{}", x.abs()), w = prec.unwrap_or(0)) } 'E' => { let s = format!("{:.*e}", prec.unwrap_or(6), x); let (m, e) = s.split_once('e').unwrap_or((&s, "0")); let e: i32 = e.parse().unwrap_or(0); format!("{}{k}{}{:03}", m.replace('.', &c.dec.to_string()), if e < 0 { '-' } else { '+' }, e.abs()) }
        'X' => { if x.fract() != 0.0 || x.abs() > 9e18 { return expr("o formato X só aceita número inteiro") } let s = if x < 0.0 && x >= i32::MIN as f64 { format!("{:X}", x as i32) } else { format!("{:X}", x as i64) }; let s = format!("{:0>w$}", s, w = prec.unwrap_or(0)); if k == 'x' { s.to_lowercase() } else { s } }
        _ => return expr(format!("formato de número desconhecido: {f}")),
    }) }
    let mut secs: Vec<String> = vec![String::new()]; let (mut asp, mut it) = (None, f.chars()); while let Some(q) = it.next() { if asp.is_none() && q == ';' { secs.push(String::new()); continue } if q == '\'' || q == '"' { asp = match asp { Some(a) if a == q => None, None => Some(q), a => a } } if let Some(s) = secs.last_mut() { s.push(q); if q == '\\' { if let Some(z) = it.next() { s.push(z) } } } }
    let (sec, x, neg) = if x < 0.0 && secs.len() > 1 && !secs[1].is_empty() { (&secs[1], -x, false) } else if x == 0.0 && secs.len() > 2 { (&secs[2], x, false) } else { (&secs[0], x.abs(), x < 0.0) };
    // Partes: 0/# são casas; o resto entra como está.
    enum T { Dig(char), Pt, Lit(char), Exp(String, usize) } let (mut ts, mut v, mut mil, mut pct) = (vec![], x, false, 0); let q: Vec<char> = sec.chars().collect(); let mut i = 0; let mut ponto = false; let ult = q.iter().rposition(|c| matches!(c, '0' | '#')).unwrap_or(0); let prim = q.iter().position(|c| matches!(c, '0' | '#')).unwrap_or(usize::MAX); let mut esc = 0;
    while i < q.len() { match q[i] {
        '0' | '#' => ts.push(T::Dig(q[i])), '.' if !ponto => { ponto = true; ts.push(T::Pt) } '.' => {} ',' => { if i > ult || q[i + 1..].iter().find(|c| **c != ',') == Some(&'.') { esc += 1 } else if i > prim && !ponto { mil = true } }
        '%' => { pct += 2; ts.push(T::Lit('%')) } '‰' => { pct += 3; ts.push(T::Lit('‰')) } '\\' => { i += 1; if let Some(z) = q.get(i) { ts.push(T::Lit(*z)) } } a @ ('\'' | '"') => { i += 1; while i < q.len() && q[i] != a { ts.push(T::Lit(q[i])); i += 1 } }
        e @ ('E' | 'e') if matches!(q.get(i + 1), Some('0')) || matches!(q.get(i + 1), Some('+' | '-')) && q.get(i + 2) == Some(&'0') => { let mut s = e.to_string(); if q[i + 1] != '0' { i += 1; s.push(q[i]) } let mut n = 0; while q.get(i + 1) == Some(&'0') { n += 1; i += 1 } ts.push(T::Exp(s, n)) } z => ts.push(T::Lit(z)) } i += 1 }
    v *= 10f64.powi(pct); v /= 10f64.powi(3 * esc); let pos = ts.iter().position(|t| matches!(t, T::Pt)).unwrap_or(ts.len()); let ints: Vec<char> = ts[..pos].iter().filter_map(|t| if let T::Dig(c) = t { Some(*c) } else { None }).collect(); let decs: Vec<char> = ts[pos..].iter().filter_map(|t| if let T::Dig(c) = t { Some(*c) } else { None }).collect();
    if ints.is_empty() && decs.is_empty() { return Ok(format!("{}{}", if neg { "-" } else { "" }, ts.iter().filter_map(|t| if let T::Lit(c) = t { Some(*c) } else { None }).collect::<String>())) }
    let mut ex = 0; if ts.iter().any(|t| matches!(t, T::Exp(..))) && v != 0.0 { ex = v.log10().floor() as i32 - (ints.len().max(1) as i32 - 1); v /= 10f64.powi(ex); if arred(v, decs.len() as i32, 2) >= 10f64.powi(ints.len().max(1) as i32) { v /= 10.0; ex += 1 } }
    let s = format!("{:.*}", decs.len(), arred(v, decs.len() as i32, 2)); let (si, sf) = s.split_once('.').unwrap_or((&s, "")); let min = ints.iter().position(|c| *c == '0').map_or(0, |p| ints.len() - p); let si = si.trim_start_matches('0'); let si = format!("{si:0>min$}"); let zero = si.bytes().all(|b| b == b'0') && sf.bytes().all(|b| b == b'0');
    let mind = decs.iter().rposition(|c| *c == '0').map_or(0, |p| p + 1); let mut sf: Vec<char> = sf.chars().collect(); while sf.len() > mind && sf.last() == Some(&'0') { sf.pop(); }
    let sic: Vec<char> = si.chars().collect(); let (tot, mut nd, mut feito) = (ints.len(), 0, 0); let mut o = String::from(if neg && !zero { "-" } else { "" }); let mut fr = sf.iter(); let mut dep = false;
    let poe = |o: &mut String, k: usize| { let r = sic.len() - k; o.push(sic[k]); if mil && r > 1 && (r - 1) % 3 == 0 { o.push(c.mil) } };
    for t in &ts { match t { T::Dig(_) if !dep => { nd += 1; let ate = sic.len().saturating_sub(tot - nd); while feito < ate { poe(&mut o, feito); feito += 1 } } T::Dig(_) => if let Some(d) = fr.next() { o.push(*d) }, T::Pt => { if ints.is_empty() { while feito < sic.len() { poe(&mut o, feito); feito += 1 } } dep = true; if !sf.is_empty() { o.push(c.dec) } } T::Lit(l) => o.push(*l), T::Exp(e, n) => { let sinal = if ex < 0 { "-" } else if e.ends_with('+') { "+" } else { "" }; o += &format!("{}{sinal}{:0>n$}", &e[..1], ex.abs(), n = *n) } } } Ok(o)
}
/// Lê número escrito na cultura: milhar, sinal, moeda, percentual, parênteses e expoente.
pub fn le_num(s: &str, c: &Cul) -> Option<f64> {
    let mut s = s.trim().replace(['\u{a0}', ' '], ""); let mut neg = false; let mut div = false; if s.starts_with('(') && s.ends_with(')') { neg = true; s = s[1..s.len() - 1].into() } for m in ["R$", "US$", "$", "€", "£"] { s = s.replacen(m, "", 1) } if let Some(p) = s.strip_suffix('%') { s = p.into(); div = true }
    if let Some(p) = s.strip_prefix('-') { neg = !neg; s = p.into() } else if let Some(p) = s.strip_prefix('+') { s = p.into() } else if let Some(p) = s.strip_suffix('-') { neg = !neg; s = p.into() } if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) { return u64::from_str_radix(h, 16).ok().map(|x| x as f64) }
    match &*s.to_lowercase() { "nan" => return Some(f64::NAN), "∞" | "infinity" => return Some(if neg { f64::NEG_INFINITY } else { f64::INFINITY }), _ => {} } if !s.chars().any(|c| c.is_ascii_digit()) { return None }
    let mut o = String::new(); let mut dec = false; for q in s.chars() { if q == c.dec && !dec { dec = true; o.push('.') } else if q == c.mil && !dec && !o.is_empty() { } else if q.is_ascii_digit() || matches!(q, 'e' | 'E' | '-' | '+') { o.push(q) } else { return None } } if div { let (m, e) = o.split_once(['e', 'E']).unwrap_or((&o, "0")); o = format!("{m}e{}", e.parse::<i32>().ok()? - 2) } o.parse::<f64>().ok().map(|x| if neg { -x } else { x })
}
/// Texto de um valor simples, na cultura.
pub fn texto_de(m: &M, c: &Cul) -> String { match m.nu() { M::Nulo => String::new(), M::Txt(s) => s.to_string(), M::Num(x) => num_g(*x, c), M::Log(b) => if *b { "true" } else { "false" }.into(), M::Bin(b) => base64(b), m => tempo::texto(m, None, cul(c.nome)).unwrap_or_else(|_| format!("[{}]", m.nome_t())) } }
pub fn base64(b: &[u8]) -> String { const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"; b.chunks(3).flat_map(|k| { let n = (k[0] as u32) << 16 | (*k.get(1).unwrap_or(&0) as u32) << 8 | *k.get(2).unwrap_or(&0) as u32; (0..4).map(move |i| if i <= k.len() { T[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' }) }).collect() }
pub fn de_base64(s: &str) -> Option<Vec<u8>> { let (mut o, mut n, mut k) = (vec![], 0u32, 0); for b in s.bytes().filter(|b| !b.is_ascii_whitespace() && *b != b'=') { let v = match b { b'A'..=b'Z' => b - b'A', b'a'..=b'z' => b - b'a' + 26, b'0'..=b'9' => b - b'0' + 52, b'+' | b'-' => 62, b'/' | b'_' => 63, _ => return None }; n = n << 6 | v as u32; k += 6; if k >= 8 { k -= 8; o.push((n >> k) as u8); n &= (1 << k) - 1 } } Some(o) }
/// Número a partir de qualquer valor, como `Number.From`.
pub fn num_de(c: &Cx, m: &M, k: &'static Cul) -> R<M> { Ok(match m.nu() { M::Nulo => M::Nulo, M::Num(_) => m.nu().clone(), M::Log(b) => n(*b as u8), M::Txt(s) => match le_num(s, k) { Some(x) => M::Num(x), None => return formato(format!("não dá para converter \"{s}\" em número"), m.clone()) }, M::Dur(d) => M::Num(d.num_microseconds().unwrap_or(0) as f64 / 864e8), M::Hora(_) | M::Data(_) | M::DataHora(_) | M::Fuso(..) => M::Num(tempo::serie(c, m)?), m => return m.nao("número") }) }
fn ig(m: &M) -> bool { matches!(m.nu(), M::Fun(f) if match &f.c { Corpo::Nat(g) => g.nome == "Comparer.OrdinalIgnoreCase", Corpo::Par(g, p) => g.nome == "#Comparer.Cultura" && matches!(p.get(1), Some(M::Log(true))), _ => false }) }
pub fn ignora(m: &M) -> bool { ig(m) }
fn dobra(s: &str, i: bool) -> Vec<char> { if i { s.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect() } else { s.chars().collect() } }
/// Posições em que `b` aparece em `a`.
pub fn acha(a: &str, b: &str, i: bool, junto: bool) -> Vec<usize> { let (a, b) = (dobra(a, i), dobra(b, i)); if b.is_empty() { return vec![0] } let mut o = vec![]; let mut k = 0; while k + b.len() <= a.len() { if a[k..k + b.len()] == b[..] { o.push(k); k += if junto { 1 } else { b.len() } } else { k += 1 } } o }
pub fn tira(s: &[char]) -> M { t(s.iter().collect::<String>()) }
fn aparas(m: &M) -> R<Option<Vec<char>>> { Ok(match m { M::Nulo => None, M::Txt(s) => Some(s.chars().collect()), M::Lista(l) => Some(l.iter().filter_map(|p| match &*p.0.borrow() { Es::Pronto(M::Txt(s)) => s.chars().next(), _ => None }).collect()), m => return m.nao("texto ou lista de caracteres") }) }
fn apara(c: &Cx, a: &[M], ini: bool, fim: bool) -> R<M> { let s = a[0].txt()?; if let M::Lista(l) = ar(a, 1) { c.todos(l)?; } let cs = aparas(ar(a, 1))?; let f = |c: char| match &cs { None => c.is_whitespace(), Some(v) => v.contains(&c) }; let mut r: &str = &s; if ini { r = r.trim_start_matches(f) } if fim { r = r.trim_end_matches(f) } Ok(t(r)) }
fn faixa(s: &[char], de: usize, n: usize) -> R<()> { if de + n > s.len() { return Err(E::novo("Expression.Error", format!("a posição {} passa do fim do texto, que tem {} caracteres", de + n, s.len()))) } Ok(()) }
fn delim(c: &Cx, a: &[M], antes: bool) -> R<M> {
    let (s, d) = (a[0].txt()?, a[1].txt()?); let (mut n, mut fim) = (0, false); match ar(a, 2) { M::Nulo => {} M::Lista(l) => { let v = c.todos(l)?; n = v.first().unwrap_or(&M::Nulo).pos()?; fim = v.get(1).map(M::num).transpose()?.unwrap_or(0.0) == 1.0 } m => n = m.pos()? }
    let ps = acha(&s, &d, false, false); let k = if fim { ps.iter().rev().nth(n) } else { ps.get(n) }; let q: Vec<char> = s.chars().collect(); let w = d.chars().count(); Ok(match k { Some(k) if antes => tira(&q[..*k]), Some(k) => tira(&q[k + w..]), None if antes != fim => t(&*s), None => t("") })
}
fn ocorre(v: Vec<usize>, m: &M) -> R<M> { Ok(match m { M::Nulo => n(v.first().map_or(-1.0, |x| *x as f64)), m => match m.int()? { 0 => n(v.first().map_or(-1.0, |x| *x as f64)), 1 => n(v.last().map_or(-1.0, |x| *x as f64)), _ => lista(v.into_iter().map(|x| n(x as f64)).collect()) } }) }
/// Conjunto de caracteres vindo de texto ou de lista (com intervalos já abertos).
fn chars_de(c: &Cx, m: &M) -> R<Vec<char>> { Ok(match m { M::Txt(s) => s.chars().collect(), M::Lista(l) => { let mut o = vec![]; for x in c.todos(l)? { o.extend(x.txt()?.chars()) } o } m => return m.nao("texto ou lista de caracteres") }) }
fn junta_t(c: &Cx, l: &[P], sep: &str) -> R<M> { let mut o = String::new(); let mut pri = true; for x in c.todos(l)? { if x.nulo() { continue } if !pri { o += sep } pri = false; o += &x.txt()? } Ok(t(o)) }
fn fatr(x: f64) -> R<f64> { if x < 0.0 || x.fract() != 0.0 { return expr("esperava um inteiro não negativo") } let mut r = 1.0f64; let mut i = 2.0; while i <= x && r.is_finite() { r *= i; i += 1.0 } Ok(r) }
fn sorte(c: &Cx) -> f64 { let mut x = c.semente.get(); x ^= x << 13; x ^= x >> 7; x ^= x << 17; c.semente.set(x); (x >> 11) as f64 / (1u64 << 53) as f64 }
pub fn sorteia(c: &Cx, s: &M) -> R<f64> { if let M::Num(x) = s { c.semente.set((x.to_bits() ^ 0x9E37_79B9_7F4A_7C15) | 1); for _ in 0..5 { sorte(c); } } Ok(sorte(c)) }
fn guid(c: &Cx) -> String { let mut b = [0u8; 16]; for x in b.iter_mut() { *x = (sorte(c) * 256.0) as u8 } b[6] = b[6] & 15 | 64; b[8] = b[8] & 63 | 128; let h: String = b.iter().map(|x| format!("{x:02x}")).collect(); format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..]) }
fn inteiro(c: &Cx, a: &[M], min: f64, max: f64) -> R<M> { let k = cu(c, ar(a, 1))?; let x = num_de(c, &a[0], k)?.num()?; let r = arred(x, 0, if ar(a, 2).nulo() { 4 } else { a[2].int()? }); if !(min..=max).contains(&r) { return expr(format!("o número {} não cabe neste tipo inteiro", num_g(r, c.cul))) } Ok(M::Num(r)) }
fn arr(a: &[M], modo: i64) -> R<M> { let d = if ar(a, 1).nulo() { 0 } else { a[1].int()? as i32 }; Ok(M::Num(arred(a[0].num()?, d, modo))) }
fn teto(a: &[M], f: fn(f64) -> f64) -> R<M> { let d = if ar(a, 1).nulo() { 0 } else { a[1].int()? as i32 }; let p = 10f64.powi(d); let y = a[0].num()? * p; let z = y.round(); let y = if (y - z).abs() < 1e-9 * y.abs().max(1.0) { z } else { y }; Ok(M::Num(f(y) / p)) }
fn bits(a: &[M], f: fn(i64, i64) -> i64) -> R<M> { if a.iter().any(M::nulo) { return Ok(M::Nulo) } Ok(M::Num(f(a[0].int()?, a[1].int()?) as f64)) }
pub fn txt_from(c: &Cx, m: &M, k: &'static Cul) -> R<M> { let _ = c; Ok(match m { M::Nulo => M::Nulo, M::Lista(_) | M::Reg(_) | M::Tab(_) | M::Fun(_) | M::Tipo(_) => return m.nao("texto"), m => t(texto_de(m, k)) }) }
fn logico(m: &M) -> R<M> { Ok(match m { M::Nulo => M::Nulo, M::Log(b) => M::Log(*b), M::Num(x) => M::Log(*x != 0.0), M::Txt(s) => match &*s.trim().to_lowercase() { "true" | "verdadeiro" => M::Log(true), "false" | "falso" => M::Log(false), _ => return formato(format!("não dá para converter \"{s}\" em verdadeiro ou falso"), m.clone()) }, m => return m.nao("lógico") }) }
pub fn opcao(c: &Cx, m: &M, k: &str) -> R<M> { match m { M::Reg(r) => r.iter().find(|x| &*x.0 == k).map_or(Ok(M::Nulo), |x| c.f(&x.1)), _ => Ok(M::Nulo) } }

pub static FS: &[Nat] = nats![
    "Text.Length" 1 1 'n' |_, a| Ok(n(a[0].txt()?.chars().count() as f64));
    "Text.From" 1 2 'x' |c, a| txt_from(c, &a[0], cu(c, ar(a, 1))?);
    "Text.InferNumberType" 1 2 'x' |c, a| { let s = a[0].txt()?; let k = cu(c, ar(a, 1))?; Ok(M::Tipo(Ty::Num(match le_num(&s, k) { Some(x) if s.trim().ends_with('%') => { let _ = x; "Percentage.Type" } Some(x) if x.fract() == 0.0 && !s.contains(k.dec) => "Int64.Type", Some(_) => "Number.Type", None => return formato("o texto não é um número", a[0].clone()) }))) };
    "Text.NewGuid" 0 0 'x' |c, _| Ok(t(guid(c)));
    "Guid.From" 1 1 'n' |_, a| { let s: String = a[0].txt()?.chars().filter(|c| !matches!(c, '{' | '}' | '(' | ')' | '-')).collect::<String>().to_lowercase(); if s.len() != 32 || !s.bytes().all(|b| b.is_ascii_hexdigit()) { return formato("não é um GUID", a[0].clone()) } Ok(t(format!("{}-{}-{}-{}-{}", &s[..8], &s[8..12], &s[12..16], &s[16..20], &s[20..]))) };
    "Text.ToList" 1 1 'x' |_, a| Ok(lista(a[0].txt()?.chars().map(|c| t(c.to_string())).collect()));
    "Text.At" 2 2 'n' |_, a| { let s: Vec<char> = a[0].txt()?.chars().collect(); let i = a[1].pos()?; faixa(&s, i, 1)?; Ok(tira(&s[i..i + 1])) };
    "Text.Middle" 2 3 'n' |_, a| { let s: Vec<char> = a[0].txt()?.chars().collect(); let i = a[1].pos()?.min(s.len()); let k = if ar(a, 2).nulo() { s.len() } else { a[2].pos()? }; Ok(tira(&s[i..(i + k).min(s.len())])) };
    "Text.Range" 2 3 'n' |_, a| { let s: Vec<char> = a[0].txt()?.chars().collect(); let i = a[1].pos()?; faixa(&s, i, 0)?; let k = if ar(a, 2).nulo() { s.len() - i } else { a[2].pos()? }; faixa(&s, i, k)?; Ok(tira(&s[i..i + k])) };
    "Text.Start" 2 2 'n' |_, a| { let s: Vec<char> = a[0].txt()?.chars().collect(); Ok(tira(&s[..a[1].pos()?.min(s.len())])) };
    "Text.End" 2 2 'n' |_, a| { let s: Vec<char> = a[0].txt()?.chars().collect(); Ok(tira(&s[s.len() - a[1].pos()?.min(s.len())..])) };
    "Text.Insert" 3 3 'n' |_, a| { let s: Vec<char> = a[0].txt()?.chars().collect(); let i = a[1].pos()?; faixa(&s, i, 0)?; Ok(t(format!("{}{}{}", s[..i].iter().collect::<String>(), a[2].txt()?, s[i..].iter().collect::<String>()))) };
    "Text.Remove" 2 2 'n' |c, a| { let v = chars_de(c, &a[1])?; Ok(t(a[0].txt()?.chars().filter(|x| !v.contains(x)).collect::<String>())) };
    "Text.Select" 2 2 'n' |c, a| { let v = chars_de(c, &a[1])?; Ok(t(a[0].txt()?.chars().filter(|x| v.contains(x)).collect::<String>())) };
    "Text.RemoveRange" 2 3 'n' |_, a| { let mut s: Vec<char> = a[0].txt()?.chars().collect(); let i = a[1].pos()?; let k = if ar(a, 2).nulo() { 1 } else { a[2].pos()? }; faixa(&s, i, k)?; s.drain(i..i + k); Ok(tira(&s)) };
    "Text.Replace" 3 3 'n' |_, a| { let (s, d, p) = (a[0].txt()?, a[1].txt()?, a[2].txt()?); Ok(if d.is_empty() { M::Txt(s) } else { t(s.replace(&*d, &p)) }) };
    "Text.ReplaceRange" 4 4 'n' |_, a| { let s: Vec<char> = a[0].txt()?.chars().collect(); let (i, k) = (a[1].pos()?, a[2].pos()?); faixa(&s, i, k)?; Ok(t(format!("{}{}{}", s[..i].iter().collect::<String>(), a[3].txt()?, s[i + k..].iter().collect::<String>()))) };
    "Text.Contains" 2 3 'n' |_, a| Ok(M::Log(!acha(&a[0].txt()?, &a[1].txt()?, ig(ar(a, 2)), true).is_empty()));
    "Text.StartsWith" 2 3 'n' |_, a| { let i = ig(ar(a, 2)); Ok(M::Log(dobra(&a[0].txt()?, i).starts_with(&dobra(&a[1].txt()?, i)))) };
    "Text.EndsWith" 2 3 'n' |_, a| { let i = ig(ar(a, 2)); Ok(M::Log(dobra(&a[0].txt()?, i).ends_with(&dobra(&a[1].txt()?, i)))) };
    "Text.PositionOf" 2 4 'x' |_, a| ocorre(acha(&a[0].txt()?, &a[1].txt()?, ig(ar(a, 3)), true), ar(a, 2));
    "Text.PositionOfAny" 2 3 'x' |c, a| { let v = chars_de(c, &a[1])?; ocorre(a[0].txt()?.chars().enumerate().filter(|x| v.contains(&x.1)).map(|x| x.0).collect(), ar(a, 2)) };
    "Text.AfterDelimiter" 2 3 'n' |c, a| delim(c, a, false);
    "Text.BeforeDelimiter" 2 3 'n' |c, a| delim(c, a, true);
    "Text.BetweenDelimiters" 3 5 'n' |c, a| { let mut p = vec![a[0].clone(), a[1].clone()]; if !ar(a, 3).nulo() { p.push(a[3].clone()) } if acha(&a[0].txt()?, &a[1].txt()?, false, false).is_empty() { return Ok(t("")) } let r = delim(c, &p, false)?; let mut p = vec![r, a[2].clone()]; if !ar(a, 4).nulo() { p.push(a[4].clone()) } delim(c, &p, true) };
    "Text.Clean" 1 1 'n' |_, a| Ok(t(a[0].txt()?.chars().filter(|c| !c.is_control()).collect::<String>()));
    "Text.Combine" 1 2 'x' |c, a| junta_t(c, &*a[0].lis()?, &if ar(a, 1).nulo() { "".into() } else { a[1].txt()? });
    "Text.Format" 2 3 'x' |c, a| { let (f, k) = (a[0].txt()?, cu(c, ar(a, 2))?); let mut o = String::new(); let mut r: &str = &f; while let Some(i) = r.find("#{").into_iter().chain(r.find("#[")).min() { o += &r[..i]; let fim = if r[i..].starts_with("#{") { '}' } else { ']' }; let j = r[i..].find(fim).ok_or_else(|| E::novo("Expression.Error", "o texto do formato está incompleto"))? + i; let k1 = &r[i + 2..j]; let v = if fim == '}' { c.item(&a[1], &M::Num(k1.trim().parse().map_err(|_| E::novo("Expression.Error", "posição inválida no formato"))?), false)? } else { c.campo(&a[1], k1, false)? }; o += &texto_de(&v, k); r = &r[j + 1..] } Ok(t(o + r)) };
    "Text.Lower" 1 2 'n' |_, a| Ok(t(a[0].txt()?.to_lowercase()));
    "Text.Upper" 1 2 'n' |_, a| Ok(t(a[0].txt()?.to_uppercase()));
    "Text.Proper" 1 2 'n' |_, a| { let mut up = true; let mut o = String::new(); for c in a[0].txt()?.chars() { if c.is_alphabetic() { if up { o.extend(c.to_uppercase()) } else { o.extend(c.to_lowercase()) } up = false } else { o.push(c); up = c != '\'' } } Ok(t(o)) };
    "Text.PadStart" 2 3 'n' |_, a| { let s = a[0].txt()?; let p = if ar(a, 2).nulo() { ' ' } else { a[2].txt()?.chars().next().unwrap_or(' ') }; Ok(t(format!("{}{s}", p.to_string().repeat(a[1].pos()?.min(1_000_000).saturating_sub(s.chars().count()))))) };
    "Text.PadEnd" 2 3 'n' |_, a| { let s = a[0].txt()?; let p = if ar(a, 2).nulo() { ' ' } else { a[2].txt()?.chars().next().unwrap_or(' ') }; Ok(t(format!("{s}{}", p.to_string().repeat(a[1].pos()?.min(1_000_000).saturating_sub(s.chars().count()))))) };
    "Text.Repeat" 2 2 'n' |_, a| { let (s, k) = (a[0].txt()?, a[1].pos()?); if s.len().saturating_mul(k) > 50_000_000 { return expr("o texto ficaria grande demais") } Ok(t(s.repeat(k))) };
    "Text.Reverse" 1 1 'n' |_, a| Ok(t(a[0].txt()?.chars().rev().collect::<String>()));
    "Text.Split" 2 2 'x' |_, a| { let (s, d) = (a[0].txt()?, a[1].txt()?); Ok(lista(if d.is_empty() { vec![M::Txt(s)] } else { s.split(&*d).map(t).collect() })) };
    "Text.SplitAny" 2 2 'x' |_, a| { let d: Vec<char> = a[1].txt()?.chars().collect(); Ok(lista(a[0].txt()?.split(&d[..]).map(t).collect())) };
    "Text.Trim" 1 2 'n' |c, a| apara(c, a, true, true);
    "Text.TrimStart" 1 2 'n' |c, a| apara(c, a, true, false);
    "Text.TrimEnd" 1 2 'n' |c, a| apara(c, a, false, true);
    "Character.FromNumber" 1 1 'n' |_, a| char::from_u32(a[0].pos()? as u32).map(|c| t(c.to_string())).ok_or_else(|| E::novo("Expression.Error", "não há caractere com esse número"));
    "Character.ToNumber" 1 1 'n' |_, a| { let s = a[0].txt()?; let mut i = s.chars(); match (i.next(), i.next()) { (Some(c), None) => Ok(n(c as u32)), _ => expr("esperava um único caractere") } };
    "Byte.From" 1 3 'n' |c, a| inteiro(c, a, 0.0, 255.0);
    "Int8.From" 1 3 'n' |c, a| inteiro(c, a, -128.0, 127.0);
    "Int16.From" 1 3 'n' |c, a| inteiro(c, a, -32768.0, 32767.0);
    "Int32.From" 1 3 'n' |c, a| inteiro(c, a, -2147483648.0, 2147483647.0);
    "Int64.From" 1 3 'n' |c, a| inteiro(c, a, -9.223372036854775e18, 9.223372036854775e18);
    "Currency.From" 1 3 'n' |c, a| Ok(M::Num(arred(num_de(c, &a[0], cu(c, ar(a, 1))?)?.num()?, 4, if ar(a, 2).nulo() { 4 } else { a[2].int()? })));
    "Decimal.From" 1 2 'n' |c, a| num_de(c, &a[0], cu(c, ar(a, 1))?);
    "Double.From" 1 2 'n' |c, a| num_de(c, &a[0], cu(c, ar(a, 1))?);
    "Percentage.From" 1 2 'n' |c, a| num_de(c, &a[0], cu(c, ar(a, 1))?);
    "Single.From" 1 2 'n' |c, a| Ok(M::Num(num_de(c, &a[0], cu(c, ar(a, 1))?)?.num()? as f32 as f64));
    "Number.From" 1 2 'x' |c, a| num_de(c, &a[0], cu(c, ar(a, 1))?);
    "Number.FromText" 1 2 'n' |c, a| { a[0].txt()?; num_de(c, &a[0], cu(c, ar(a, 1))?) };
    "Number.ToText" 1 3 'n' |c, a| Ok(t(fmt_num(a[0].num()?, &if ar(a, 1).nulo() { "".into() } else { a[1].txt()? }, cu(c, ar(a, 2))?)?));
    "Number.IsNaN" 1 1 'x' |_, a| Ok(M::Log(a[0].num()?.is_nan()));
    "Number.IsEven" 1 1 'x' |_, a| Ok(M::Log(a[0].num()? % 2.0 == 0.0));
    "Number.IsOdd" 1 1 'x' |_, a| Ok(M::Log((a[0].num()? % 2.0).abs() == 1.0));
    "Number.Round" 1 3 'n' |_, a| arr(a, if ar(a, 2).nulo() { 4 } else { a[2].int()? });
    "Number.RoundAwayFromZero" 1 2 'n' |_, a| if a[0].num()? < 0.0 { teto(a, f64::floor) } else { teto(a, f64::ceil) };
    "Number.RoundTowardZero" 1 2 'n' |_, a| teto(a, f64::trunc);
    "Number.RoundDown" 1 2 'n' |_, a| teto(a, f64::floor);
    "Number.RoundUp" 1 2 'n' |_, a| teto(a, f64::ceil);
    "Number.Abs" 1 1 'n' |_, a| Ok(M::Num(a[0].num()?.abs()));
    "Number.Combinations" 2 2 'n' |_, a| { let (x, k) = (a[0].num()?, a[1].num()?); if k < 0.0 || k > x { return expr("a combinação precisa de 0 ≤ k ≤ n") } let k = k.min(x - k); let mut r = 1.0; let mut i = 0.0; while i < k { r = r * (x - i) / (i + 1.0); i += 1.0 } Ok(M::Num(r.round())) };
    "Number.Permutations" 2 2 'n' |_, a| { let (x, k) = (a[0].num()?, a[1].num()?); if k < 0.0 || k > x { return expr("a permutação precisa de 0 ≤ k ≤ n") } let mut r = 1.0; let mut i = 0.0; while i < k && f64::is_finite(r) { r *= x - i; i += 1.0 } Ok(M::Num(r)) };
    "Number.Factorial" 1 1 'n' |_, a| Ok(M::Num(fatr(a[0].num()?)?));
    "Number.Exp" 1 1 'n' |_, a| Ok(M::Num(a[0].num()?.exp()));
    "Number.IntegerDivide" 2 3 'n' |_, a| if a[1].nulo() { Ok(M::Nulo) } else { Ok(M::Num((a[0].num()? / a[1].num()?).trunc())) };
    "Number.Ln" 1 1 'n' |_, a| Ok(M::Num(a[0].num()?.ln()));
    "Number.Log" 1 2 'n' |_, a| Ok(M::Num(if ar(a, 1).nulo() { a[0].num()?.ln() } else { let b = a[1].num()?; let x = a[0].num()?; if b == 10.0 { x.log10() } else if b == 2.0 { x.log2() } else { x.ln() / b.ln() } }));
    "Number.Log10" 1 1 'n' |_, a| Ok(M::Num(a[0].num()?.log10()));
    "Number.Mod" 2 3 'n' |_, a| if a[1].nulo() { Ok(M::Nulo) } else { Ok(M::Num(a[0].num()? % a[1].num()?)) };
    "Number.Power" 2 2 'n' |_, a| if a[1].nulo() { Ok(M::Nulo) } else { Ok(M::Num(a[0].num()?.powf(a[1].num()?))) };
    "Number.Sign" 1 1 'n' |_, a| { let x = a[0].num()?; Ok(M::Num(if x == 0.0 { 0.0 } else { x.signum() })) };
    "Number.Sqrt" 1 1 'n' |_, a| Ok(M::Num(a[0].num()?.sqrt()));
    "Number.Random" 0 0 'x' |c, _| Ok(M::Num(sorte(c)));
    "Number.RandomBetween" 2 2 'x' |c, a| { let (x, y) = (a[0].num()?, a[1].num()?); Ok(M::Num(x + sorte(c) * (y - x))) };
    "Number.Acos" 1 1 'n' |_, a| Ok(M::Num(a[0].num()?.acos()));
    "Number.Asin" 1 1 'n' |_, a| Ok(M::Num(a[0].num()?.asin()));
    "Number.Atan" 1 1 'n' |_, a| Ok(M::Num(a[0].num()?.atan()));
    "Number.Atan2" 2 2 'n' |_, a| if a[1].nulo() { Ok(M::Nulo) } else { Ok(M::Num(a[0].num()?.atan2(a[1].num()?))) };
    "Number.Cos" 1 1 'n' |_, a| Ok(M::Num(a[0].num()?.cos()));
    "Number.Cosh" 1 1 'n' |_, a| Ok(M::Num(a[0].num()?.cosh()));
    "Number.Sin" 1 1 'n' |_, a| Ok(M::Num(a[0].num()?.sin()));
    "Number.Sinh" 1 1 'n' |_, a| Ok(M::Num(a[0].num()?.sinh()));
    "Number.Tan" 1 1 'n' |_, a| Ok(M::Num(a[0].num()?.tan()));
    "Number.Tanh" 1 1 'n' |_, a| Ok(M::Num(a[0].num()?.tanh()));
    "Number.BitwiseAnd" 2 2 'x' |_, a| bits(a, |x, y| x & y);
    "Number.BitwiseOr" 2 2 'x' |_, a| bits(a, |x, y| x | y);
    "Number.BitwiseXor" 2 2 'x' |_, a| bits(a, |x, y| x ^ y);
    "Number.BitwiseNot" 1 1 'n' |_, a| Ok(M::Num(!a[0].int()? as f64));
    "Number.BitwiseShiftLeft" 2 2 'x' |_, a| bits(a, |x, y| if (0..64).contains(&y) { x << y } else { 0 });
    "Number.BitwiseShiftRight" 2 2 'x' |_, a| bits(a, |x, y| if (0..64).contains(&y) { x >> y } else { 0 });
    "Logical.From" 1 1 'x' |_, a| logico(&a[0]);
    "Logical.FromText" 1 1 'n' |_, a| { a[0].txt()?; logico(&a[0]) };
    "Logical.ToText" 1 1 'n' |_, a| Ok(t(if a[0].log()? { "true" } else { "false" }));
    "Comparer.Ordinal" 2 2 'x' |_, a| Ok(n(ordem(&a[0], &a[1]) as i32));
    "Comparer.OrdinalIgnoreCase" 2 2 'x' |_, a| Ok(n(compara_i(&a[0], &a[1]) as i32));
    "#Comparer.Cultura" 4 4 'x' |_, a| Ok(n(if matches!(a[1], M::Log(true)) { compara_i(&a[2], &a[3]) } else { cultural(&a[2], &a[3]) } as i32));
    "Comparer.FromCulture" 1 2 'x' |_, a| { a[0].txt()?; super::nativas::parcial("#Comparer.Cultura", vec![a[0].clone(), M::Log(matches!(ar(a, 1), M::Log(true)))]) };
    "Comparer.Equals" 3 3 'x' |c, a| Ok(M::Log(c.ch(&a[0].fun()?, &a[1..])?.num()? == 0.0));
    "Replacer.ReplaceText" 3 3 'n' |_, a| { let (s, d, p) = (a[0].txt()?, a[1].txt()?, a[2].txt()?); Ok(if d.is_empty() { if s.is_empty() { M::Txt(p) } else { M::Txt(s) } } else { t(s.replace(&*d, &p)) }) };
    "Replacer.ReplaceValue" 3 3 'x' |c, a| Ok(if c.igual(&a[0], &a[1])? { a[2].clone() } else { a[0].clone() });
    "Uri.EscapeDataString" 1 1 'x' |_, a| Ok(t(escapa(&a[0].txt()?)));
    "Uri.BuildQueryString" 1 1 'x' |c, a| { let mut o = vec![]; for (k, v) in a[0].reg()?.iter() { match c.f(v)? { M::Lista(l) => for x in c.todos(&l)? { o.push(format!("{}={}", escapa(k), escapa(&x.txt()?))) }, x => o.push(format!("{}={}", escapa(k), escapa(&x.txt()?))) } } Ok(t(o.join("&"))) };
    "Uri.Combine" 2 2 'x' |_, a| { let (b, r) = (a[0].txt()?, a[1].txt()?); if r.contains("://") { return Ok(M::Txt(r)) } let (esq, resto) = b.split_once("://").ok_or_else(|| E::novo("Expression.Error", "o endereço base precisa ser completo"))?; let (host, cam) = resto.split_once('/').unwrap_or((resto, "")); let cam = cam.split(['?', '#']).next().unwrap_or(""); let junto = if let Some(r) = r.strip_prefix('/') { r.to_string() } else { format!("{}{r}", cam.rfind('/').map_or("", |i| &cam[..i + 1])) }; let (p, q) = junto.split_at(junto.find(['?', '#']).unwrap_or(junto.len())); let mut v: Vec<&str> = vec![]; for x in p.split('/') { match x { "." => {} ".." => { v.pop(); } x => v.push(x) } } Ok(t(format!("{esq}://{host}/{}{q}", v.join("/")))) };
    "Uri.Parts" 1 1 'x' |_, a| partes(&a[0].txt()?);
    "Lines.ToText" 1 2 'x' |c, a| { let s = if ar(a, 1).nulo() { "\r\n".into() } else { a[1].txt()? }; let mut o = String::new(); for x in c.todos(&a[0].lis()?)? { o += &x.txt()?; o += &s } Ok(t(o)) };
    "Lines.FromText" 1 3 'x' |_, a| Ok(lista(linhas(&a[0].txt()?, matches!(ar(a, 2), M::Log(true))).into_iter().map(t).collect()));
];
pub fn linhas(s: &str, sep: bool) -> Vec<String> { let mut o = vec![]; let mut a = String::new(); let mut it = s.chars().peekable(); while let Some(c) = it.next() { if c == '\r' || c == '\n' { if sep { a.push(c) } if c == '\r' && it.peek() == Some(&'\n') { it.next(); if sep { a.push('\n') } } o.push(std::mem::take(&mut a)) } else { a.push(c) } } if !a.is_empty() { o.push(a) } o }
pub fn compara_i(a: &M, b: &M) -> std::cmp::Ordering { match (a, b) { (M::Txt(x), M::Txt(y)) => x.to_uppercase().cmp(&y.to_uppercase()), _ => ordem(a, b) } }
fn sem_acento(s: &str) -> String { s.to_lowercase().chars().map(|c| match c { 'á' | 'à' | 'â' | 'ã' | 'ä' => 'a', 'é' | 'è' | 'ê' | 'ë' => 'e', 'í' | 'ì' | 'î' | 'ï' => 'i', 'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o', 'ú' | 'ù' | 'û' | 'ü' => 'u', 'ç' => 'c', 'ñ' => 'n', c => c }).collect() }
fn cultural(a: &M, b: &M) -> std::cmp::Ordering { match (a, b) { (M::Txt(x), M::Txt(y)) => sem_acento(x).cmp(&sem_acento(y)).then_with(|| x.to_lowercase().cmp(&y.to_lowercase())).then_with(|| y.cmp(x)), _ => ordem(a, b) } }
pub fn escapa(s: &str) -> String { s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
pub fn desescapa(s: &str) -> String { let b = s.as_bytes(); let mut o = vec![]; let mut i = 0; while i < b.len() { let h = |k: usize| b.get(k).and_then(|x| (*x as char).to_digit(16)); if b[i] == b'%' { if let (Some(x), Some(y)) = (h(i + 1), h(i + 2)) { o.push((x * 16 + y) as u8); i += 3; continue } } o.push(if b[i] == b'+' { b' ' } else { b[i] }); i += 1 } String::from_utf8_lossy(&o).into() }
fn partes(u: &str) -> R<M> {
    let (esq, r) = u.split_once("://").unwrap_or(("http", u)); let (r, frag) = r.split_once('#').map_or((r, String::new()), |(a, b)| (a, format!("#{b}"))); let (r, q) = r.split_once('?').unwrap_or((r, "")); let (aut, cam) = r.find('/').map_or((r, "/"), |i| (&r[..i], &r[i..])); let (usr, hp) = aut.rsplit_once('@').unwrap_or(("", aut)); let (h, p) = hp.rsplit_once(':').filter(|x| x.1.bytes().all(|b| b.is_ascii_digit()) && !x.1.is_empty()).unwrap_or((hp, "")); let (us, se) = usr.split_once(':').unwrap_or((usr, ""));
    let porta = p.parse::<f64>().unwrap_or(match esq { "https" => 443.0, "ftp" => 21.0, "http" => 80.0, _ => -1.0 }); let qs: Vec<(Nome, P)> = q.split('&').filter(|x| !x.is_empty()).map(|x| { let (k, v) = x.split_once('=').unwrap_or((x, "")); (desescapa(k).into(), P::ok(t(desescapa(v)))) }).collect();
    Ok(reg(vec![("Scheme", t(esq)), ("Host", t(h)), ("Port", M::Num(porta)), ("Path", t(cam)), ("Query", M::Reg(Rc::new(qs))), ("Fragment", t(frag)), ("UserName", t(us)), ("Password", t(se))]))
}
