//! Funções financeiras e estatísticas do DAX, só sobre números. Datas chegam como número de série.
use super::tabela::{date, ymd};
use anyhow::{bail, Result};
use chrono::Datelike;

type D = (i32, i32, i32);
fn dmy(x: f64) -> D { let d = date(x.floor()); (d.year(), d.month() as i32, d.day() as i32) }
fn fim_mes(x: f64) -> bool { let (y, m, _) = dmy(x); ymd(y, m + 1, 1) - 1.0 == x.floor() }
fn d360(a: f64, z: f64, eu: bool) -> f64 {
    let ((y1, m1, mut d1), (y2, m2, mut d2)) = (dmy(a), dmy(z));
    if eu { d1 = d1.min(30); d2 = d2.min(30) } else { if m1 == 2 && fim_mes(a) { if m2 == 2 && fim_mes(z) { d2 = 30 } d1 = 30 } if d2 == 31 && d1 >= 30 { d2 = 30 } if d1 == 31 { d1 = 30 } }
    ((y2 - y1) * 360 + (m2 - m1) * 30 + d2 - d1) as f64
}
/// Dias entre duas datas na convenção pedida: 0 e 4 usam mês de 30 dias.
fn dias(a: f64, z: f64, b: i32) -> f64 { match b { 0 => d360(a, z, false), 4 => d360(a, z, true), _ => z.floor() - a.floor() } }
fn bissexto(y: i32) -> bool { y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) }
pub fn fracao(a: f64, z: f64, b: i32) -> f64 {
    let (a, z) = if a > z { (z, a) } else { (a, z) };
    match b { 0 | 4 => dias(a, z, b) / 360.0, 2 => dias(a, z, b) / 360.0, 3 => dias(a, z, b) / 365.0, _ => {
        let ((y1, m1, d1), (y2, m2, d2)) = (dmy(a), dmy(z)); let ate_um = y1 == y2 || (y2 == y1 + 1 && (m1, d1) >= (m2, d2));
        let ano = if ate_um { if (y1 == y2 && bissexto(y1)) || (bissexto(y1) && y1 != y2 && (m1, d1) <= (2, 29)) || (bissexto(y2) && y1 != y2 && (m2, d2) >= (2, 29)) { 366.0 } else { 365.0 } } else { (ymd(y2 + 1, 1, 1) - ymd(y1, 1, 1)) / (y2 - y1 + 1) as f64 }; (z.floor() - a.floor()) / ano } }
}
/// Soma meses mantendo o dia; se `eom`, sempre o último dia do mês.
fn mes(x: f64, k: i32, eom: bool) -> f64 { let (y, m, d) = dmy(x); let u = ymd(y, m + k + 1, 1) - 1.0; if eom { u } else { (ymd(y, m + k, 1) + d as f64 - 1.0).min(u) } }
/// Cupom anterior, próximo cupom e quantos faltam até o vencimento.
fn cupom(s: f64, m: f64, f: i32) -> (f64, f64, f64) { let p = 12 / f; let e = fim_mes(m); let mut k = 0; loop { let d = mes(m, -k * p, e); if d <= s || k > 5000 { return (d, mes(m, -(k - 1) * p, e), k as f64) } k += 1 } }
fn dias_cupom(p: f64, n: f64, f: i32, b: i32) -> f64 { match b { 1 => n - p, 3 => 365.0 / f as f64, _ => 360.0 / f as f64 } }
fn ate_cupom(s: f64, p: f64, n: f64, f: i32, b: i32) -> f64 { if b == 0 || b == 4 { dias_cupom(p, n, f, b) - dias(p, s, b) } else { n - s } }
fn preco(s: f64, m: f64, r: f64, y: f64, red: f64, f: i32, b: i32) -> f64 {
    let (p, n, k) = cupom(s, m, f); let e = dias_cupom(p, n, f, b); let (dsc, a) = (ate_cupom(s, p, n, f, b) / e, dias(p, s, b) / e); let ff = f as f64; let c = 100.0 * r / ff; let q = 1.0 + y / ff;
    if k <= 1.0 { return (c + red) / (y / ff * dsc + 1.0) - c * a } red / q.powf(k - 1.0 + dsc) + (0..k as i32).map(|i| c / q.powf(i as f64 + dsc)).sum::<f64>() - c * a
}
/// Raiz de uma função: alarga o intervalo até trocar de sinal e divide ao meio.
fn raiz(f: impl Fn(f64) -> f64, ini: f64, min: f64) -> Option<f64> {
    let f0 = f(ini); if f0 == 0.0 { return Some(ini) } let mut h = 0.01f64.max(ini.abs() * 0.05); let (mut a, mut z, mut fa, mut fz) = (ini, ini, f0, f0);
    for _ in 0..200 { let na = (ini - h).max(min + (a - min) * 0.5); let x = f(na); if x.is_finite() { if x * fz <= 0.0 { a = na; fa = x; break } if x * fa <= 0.0 { z = a; a = na; fa = x; break } a = na; fa = x } let nz = ini + h; let x = f(nz); if x.is_finite() { if x * fa <= 0.0 { z = nz; break } if x * fz <= 0.0 { a = z; fa = fz; z = nz; break } z = nz; fz = x } h *= 1.6 }
    if !(fa * f(z) <= 0.0) { return None } for _ in 0..200 { let m = (a + z) / 2.0; let x = f(m); if x == 0.0 { return Some(m) } if (x < 0.0) == (fa < 0.0) { a = m; fa = x } else { z = m } if (z - a).abs() < 1e-15 * m.abs().max(1e-3) { break } } Some((a + z) / 2.0)
}
/// Soma de dias/dias do período ao longo dos períodos de cupom a partir de `base`.
fn quase(base: f64, passo: i32, de: f64, ate: f64, f: i32, b: i32) -> f64 {
    let e = fim_mes(base); let mut t = 0.0; let mut k = 0; if passo < 0 { while mes(base, k * 12 / f, e) > de { k -= 1 } }
    loop { let (p, n) = (mes(base, k * 12 / f, e), mes(base, (k + 1) * 12 / f, e)); if p >= ate || k > 5000 { return t } let (i, z) = (p.max(de), n.min(ate)); if z > i { t += dias(i, z, b) / dias_cupom(p, n, f, b) } k += 1 }
}
fn impar_inicio(s: f64, m: f64, i: f64, c1: f64, r: f64, y: f64, red: f64, f: i32, b: i32) -> f64 {
    let e = fim_mes(m); let p = 12 / f; let ff = f as f64; let c = 100.0 * r / ff; let q = 1.0 + y / ff; let mut n = 0; while mes(m, -(n + 1) * p, e) >= c1 { n += 1 }
    let mut k = 0; while mes(c1, -(k + 1) * p, e) > s { k += 1 } let (ini, fim) = (mes(c1, -(k + 1) * p, e), mes(c1, -k * p, e)); let g = k as f64 + ate_cupom(s, ini, fim, f, b) / dias_cupom(ini, fim, f, b);
    red / q.powf(n as f64 + g) + c * quase(c1, -1, i, c1, f, b) / q.powf(g) + (1..=n).map(|k| c / q.powf(k as f64 + g)).sum::<f64>() - c * quase(c1, -1, i, s, f, b)
}
fn pmt(r: f64, n: f64, pv: f64, fv: f64, t: f64) -> f64 { if r == 0.0 { -(pv + fv) / n } else { let k = (1.0 + r).powf(n); -(pv * k + fv) * r / ((1.0 + r * t) * (k - 1.0)) } }
fn fv(r: f64, n: f64, p: f64, pv: f64, t: f64) -> f64 { if r == 0.0 { -(pv + p * n) } else { let k = (1.0 + r).powf(n); -(pv * k + p * (1.0 + r * t) * (k - 1.0) / r) } }
fn ipmt(r: f64, k: f64, n: f64, pv: f64, fut: f64, t: f64) -> f64 { if t != 0.0 && k == 1.0 { return 0.0 } let p = pmt(r, n, pv, fut, t); let i = fv(r, k - 1.0, p, pv, t) * r; if t != 0.0 { i / (1.0 + r) } else { i } }
/// Depreciação acumulada até um instante, com troca para linha reta quando compensa.
fn vdb(c: f64, s: f64, l: f64, i: f64, z: f64, fat: f64, sem: bool) -> f64 {
    let mut v = c; let mut t = 0.0; let mut k = 0.0; while k < z { let mut d = (v * (fat / l).min(1.0)).min((v - s).max(0.0)); if !sem { let r = (l - k).max(1e-9); d = d.max((v - s).max(0.0) / r.max(1.0)) } let part = (z.min(k + 1.0) - i.max(k)).max(0.0); t += d * part; v -= d; k += 1.0 } t
}
fn meses30(a: f64, z: f64) -> f64 { z.floor() - a.floor() }

/// Todas as funções que recebem só números. `x` já vem com os opcionais omitidos fora da lista ou NaN.
pub fn calc(f: &str, x: &[f64]) -> Result<f64> {
    let g = |i: usize| -> Result<f64> { match x.get(i) { Some(v) if !v.is_nan() => Ok(*v), _ => bail!("{f}: faltou o argumento {}", i + 1) } }; let o = |i: usize, d: f64| x.get(i).copied().filter(|v| !v.is_nan()).unwrap_or(d);
    let base = |i: usize| -> Result<i32> { let b = o(i, 0.0) as i32; if !(0..=4).contains(&b) { bail!("{f}: a base precisa ser de 0 a 4") } Ok(b) }; let freq = |i: usize| -> Result<i32> { let v = g(i)?.round() as i32; if ![1, 2, 4].contains(&v) { bail!("{f}: a frequência precisa ser 1, 2 ou 4") } Ok(v) };
    let ordem = |a: usize, b: usize| -> Result<()> { if g(a)?.floor() >= g(b)?.floor() { bail!("{f}: as datas estão fora de ordem") } Ok(()) }; let pos = |i: usize| -> Result<f64> { let v = g(i)?; if v <= 0.0 { bail!("{f}: o argumento {} precisa ser maior que zero", i + 1) } Ok(v) };
    let r = match f {
        "PMT" => pmt(g(0)?, g(1)?, g(2)?, o(3, 0.0), o(4, 0.0)), "FV" => fv(g(0)?, g(1)?, g(2)?, o(3, 0.0), o(4, 0.0)),
        "PV" => { let (r, n, p, v, t) = (g(0)?, g(1)?, g(2)?, o(3, 0.0), o(4, 0.0)); if r == 0.0 { -(v + p * n) } else { let k = (1.0 + r).powf(n); -(v + p * (1.0 + r * t) * (k - 1.0) / r) / k } }
        "IPMT" | "PPMT" => { let (r, k, n) = (g(0)?, g(1)?, g(2)?); if k < 1.0 || k >= n + 1.0 { bail!("{f}: o período precisa estar entre 1 e {n}") } let i = ipmt(r, k, n, g(3)?, o(4, 0.0), o(5, 0.0)); if f == "IPMT" { i } else { pmt(r, n, g(3)?, o(4, 0.0), o(5, 0.0)) - i } }
        "ISPMT" => g(3)? * g(0)? * (g(1)? / g(2)? - 1.0),
        "NPER" => { let (r, p, v, z, t) = (g(0)?, g(1)?, g(2)?, o(3, 0.0), o(4, 0.0)); if r == 0.0 { -(v + z) / p } else { let k = p * (1.0 + r * t) / r; ((k - z) / (k + v)).ln() / (1.0 + r).ln() } }
        "RATE" => { let (n, p, v, z, t, i) = (g(0)?, g(1)?, g(2)?, o(3, 0.0), o(4, 0.0), o(5, 0.1)); raiz(|r| { let k = (1.0f64 + r).powf(n); v * k + if r.abs() < 1e-12 { p * n } else { p * (1.0 + r * t) * (k - 1.0) / r } + z }, i, -1.0).ok_or_else(|| anyhow::anyhow!("RATE não convergiu"))? }
        "CUMIPMT" | "CUMPRINC" => { let (r, n, v, i, z, t) = (pos(0)?, pos(1)?, pos(2)?, g(3)?, g(4)?, g(5)?); if i < 1.0 || z < i || z > n { bail!("{f}: períodos inválidos") } let p = pmt(r, n, v, 0.0, t); (i.ceil() as i64..=z as i64).map(|k| { let j = ipmt(r, k as f64, n, v, 0.0, t); if f == "CUMIPMT" { j } else { p - j } }).sum() }
        "SLN" => (g(0)? - g(1)?) / g(2)?, "SYD" => (g(0)? - g(1)?) * (g(2)? - g(3)? + 1.0) * 2.0 / (g(2)? * (g(2)? + 1.0)),
        "DB" => { let (c, s, l, p, m) = (g(0)?, g(1)?, pos(2)?, pos(3)?, o(4, 12.0)); let r = ((1.0 - (s / c).powf(1.0 / l)) * 1000.0).round() / 1000.0; let mut d = c * r * m / 12.0; let mut t = d; for k in 2..=p as i64 { d = if k as f64 > l { (c - t) * r * (12.0 - m) / 12.0 } else { (c - t) * r }; t += d } d }
        "DDB" => { let (c, s, l, p, k) = (g(0)?, g(1)?, pos(2)?, pos(3)?, o(4, 2.0)); if p > l { bail!("DDB: o período passa da vida útil") } let q = (k / l).min(1.0); let (a, z) = if q >= 1.0 { (if p == 1.0 { c } else { 0.0 }, 0.0) } else { (c * (1.0 - q).powf(p - 1.0), c * (1.0 - q).powf(p)) }; (a - z.max(s)).max(0.0) }
        "VDB" => { let (c, s, l, i, z) = (g(0)?, g(1)?, pos(2)?, g(3)?, g(4)?); if i < 0.0 || z < i || z > l { bail!("VDB: períodos inválidos") } vdb(c, s, l, i, z, o(5, 2.0), o(6, 0.0) != 0.0) }
        "AMORLINC" | "AMORDEGRC" => { let (mut c, p0, p1, s, n, r, b) = (g(0)?, g(1)?, g(2)?, g(3)?, g(4)?.floor(), pos(5)?, base(6)?); if f == "AMORLINC" { let um = c * r; let f0 = fracao(p0, p1, b) * r * c; let k = ((c - s - f0) / um).floor(); if n == 0.0 { f0 } else if n <= k { um } else if n == k + 1.0 { c - s - um * k - f0 } else { 0.0 } } else { let v = 1.0 / r; let r = r * if v < 3.0 { 1.0 } else if v < 5.0 { 1.5 } else if v <= 6.0 { 2.0 } else { 2.5 }; let mut d = (fracao(p0, p1, b) * r * c).round(); c -= d; let mut resto = c - s; for k in 0..n as i64 { d = (r * c).round(); resto -= d; if resto < 0.0 { let q = (v - k as f64).round(); return Ok(if n as i64 - k <= 1 && (q == 0.0 || q == 1.0 || q == 2.0) { (c * 0.5).round() } else { 0.0 }) } c -= d } d } }
        "EFFECT" => { let n = pos(1)?.floor(); (1.0 + g(0)? / n).powf(n) - 1.0 } "NOMINAL" => { let n = pos(1)?.floor(); ((1.0 + g(0)?).powf(1.0 / n) - 1.0) * n } "RRI" => (g(2)? / g(1)?).powf(1.0 / pos(0)?) - 1.0, "PDURATION" => ((pos(2)?).ln() - (pos(1)?).ln()) / (1.0 + pos(0)?).ln(),
        "DOLLARDE" | "DOLLARFR" => { let (v, q) = (g(0)?, g(1)?.trunc()); if q < 1.0 { bail!("{f}: a fração precisa ser 1 ou mais") } let k = 10f64.powf(q.log10().ceil()); if f == "DOLLARDE" { v.trunc() + v.fract() * k / q } else { v.trunc() + v.fract() * q / k } }
        "ACCRINTM" => { ordem(0, 1)?; g(3)? * g(2)? * fracao(g(0)?, g(1)?, base(4)?) }
        "ACCRINT" => { ordem(0, 2)?; let (i, c, s, r, p, q, b) = (g(0)?.floor(), g(1)?.floor(), g(2)?.floor(), g(3)?, g(4)?, freq(5)?, base(6)?); let de = if o(7, 1.0) == 0.0 && s > c { c } else { i }; p * r / q as f64 * quase(c, -1, de, s, q, b) }
        "COUPDAYBS" | "COUPDAYS" | "COUPDAYSNC" | "COUPNCD" | "COUPNUM" | "COUPPCD" => { ordem(0, 1)?; let (s, q, b) = (g(0)?.floor(), freq(2)?, base(3)?); let (p, n, k) = cupom(s, g(1)?.floor(), q); match f { "COUPDAYBS" => dias(p, s, b), "COUPDAYS" => dias_cupom(p, n, q, b), "COUPDAYSNC" => ate_cupom(s, p, n, q, b), "COUPNCD" => n, "COUPNUM" => k, _ => p } }
        "PRICE" => { ordem(0, 1)?; preco(g(0)?.floor(), g(1)?.floor(), g(2)?, g(3)?, pos(4)?, freq(5)?, base(6)?) }
        "YIELD" => { ordem(0, 1)?; let (s, m, r, p, red, q, b) = (g(0)?.floor(), g(1)?.floor(), g(2)?, pos(3)?, pos(4)?, freq(5)?, base(6)?); raiz(|y| preco(s, m, r, y, red, q, b) - p, r.max(0.01), -(q as f64)).ok_or_else(|| anyhow::anyhow!("YIELD não convergiu"))? }
        "DURATION" | "MDURATION" => { ordem(0, 1)?; let (s, m, r, y, q, b) = (g(0)?.floor(), g(1)?.floor(), g(2)?, g(3)?, freq(4)?, base(5)?); let (p, n, k) = cupom(s, m, q); let ff = q as f64; let d = ate_cupom(s, p, n, q, b) / dias_cupom(p, n, q, b); let (mut a, mut t) = (0.0, 0.0); for i in 0..k as i32 { let e = i as f64 + d; let v = (100.0 * r / ff + if i as f64 == k - 1.0 { 100.0 } else { 0.0 }) / (1.0 + y / ff).powf(e); t += v; a += v * e / ff } if f == "DURATION" { a / t } else { a / t / (1.0 + y / ff) } }
        "DISC" => { ordem(0, 1)?; (g(3)? - g(2)?) / pos(3)? / fracao(g(0)?, g(1)?, base(4)?) } "INTRATE" => { ordem(0, 1)?; (g(3)? - g(2)?) / pos(2)? / fracao(g(0)?, g(1)?, base(4)?) } "RECEIVED" => { ordem(0, 1)?; g(2)? / (1.0 - g(3)? * fracao(g(0)?, g(1)?, base(4)?)) }
        "PRICEDISC" => { ordem(0, 1)?; g(3)? * (1.0 - g(2)? * fracao(g(0)?, g(1)?, base(4)?)) } "YIELDDISC" => { ordem(0, 1)?; (g(3)? - g(2)?) / pos(2)? / fracao(g(0)?, g(1)?, base(4)?) }
        "PRICEMAT" | "YIELDMAT" => { ordem(0, 1)?; let (s, m, i, r, v, b) = (g(0)?, g(1)?, g(2)?, g(3)?, g(4)?, base(5)?); let (im, sm, is) = (fracao(i, m, b), fracao(s, m, b), fracao(i, s, b)); if f == "PRICEMAT" { 100.0 * ((1.0 + im * r) / (1.0 + sm * v) - is * r) } else { ((1.0 + im * r) / (v / 100.0 + is * r) - 1.0) / sm } }
        "ODDFPRICE" | "ODDFYIELD" => { ordem(2, 0)?; ordem(0, 3)?; ordem(3, 1)?; let (s, m, i, c, r, v, red, q, b) = (g(0)?.floor(), g(1)?.floor(), g(2)?.floor(), g(3)?.floor(), g(4)?, g(5)?, pos(6)?, freq(7)?, base(8)?); if f == "ODDFPRICE" { impar_inicio(s, m, i, c, r, v, red, q, b) } else { raiz(|y| impar_inicio(s, m, i, c, r, y, red, q, b) - v, r.max(0.01), -(q as f64)).ok_or_else(|| anyhow::anyhow!("ODDFYIELD não convergiu"))? } }
        "ODDLPRICE" | "ODDLYIELD" => { ordem(0, 1)?; ordem(2, 0)?; let (s, m, l, r, v, red, q, b) = (g(0)?.floor(), g(1)?.floor(), g(2)?.floor(), g(3)?, g(4)?, pos(5)?, freq(6)?, base(7)?); let ff = q as f64; let c = 100.0 * r / ff; let (dc, a, d) = (quase(l, 1, l, m, q, b), quase(l, 1, l, s, q, b), quase(l, 1, s, m, q, b)); if f == "ODDLPRICE" { (red + dc * c) / (d * v / ff + 1.0) - a * c } else { ((red + dc * c) / (v + a * c) - 1.0) * ff / d } }
        "TBILLPRICE" | "TBILLYIELD" | "TBILLEQ" => { ordem(0, 1)?; let d = meses30(g(0)?, g(1)?); if d > 366.0 { bail!("{f}: o vencimento passa de um ano") } let v = pos(2)?; match f { "TBILLPRICE" => 100.0 * (1.0 - v * d / 360.0), "TBILLYIELD" => (100.0 - v) / v * 360.0 / d, _ if d <= 182.0 => 365.0 * v / (360.0 - v * d), _ => { let p = 1.0 - v * d / 360.0; let t = d / if d > 365.0 { 366.0 } else { 365.0 }; (-2.0 * t + 2.0 * (t * t - (2.0 * t - 1.0) * (1.0 - 1.0 / p)).sqrt()) / (2.0 * t - 1.0) } } }
        // estatística
        "COMBIN" | "COMBINA" | "PERMUT" => { let (mut n, k) = (g(0)?.trunc(), g(1)?.trunc()); if f == "COMBINA" { n = if n == 0.0 && k == 0.0 { 0.0 } else { n + k - 1.0 } } if n < 0.0 || k < 0.0 || k > n { bail!("{f}: números fora do intervalo") } if f == "PERMUT" { (0..k as i64).map(|i| n - i as f64).product() } else { let k = k.min(n - k); (1..=k as i64).fold(1.0f64, |a, i| (a * (n - k + i as f64) / i as f64).round()) } }
        "NORM.DIST" => { let s = pos(2)?; let z = (g(0)? - g(1)?) / s; if g(3)? != 0.0 { phi(z) } else { dens(z) / s } } "NORM.S.DIST" => if g(1)? != 0.0 { phi(g(0)?) } else { dens(g(0)?) }, "NORM.INV" => g(1)? + pos(2)? * phi_inv(f, g(0)?)?, "NORM.S.INV" => phi_inv(f, g(0)?)?,
        "EXPON.DIST" => { let (x, l) = (g(0)?, pos(1)?); if x < 0.0 { bail!("{f}: o valor não pode ser negativo") } if g(2)? != 0.0 { 1.0 - (-l * x).exp() } else { l * (-l * x).exp() } }
        "POISSON.DIST" => { let (k, l) = (g(0)?.trunc(), g(1)?); if k < 0.0 || l < 0.0 { bail!("{f}: os valores não podem ser negativos") } if g(2)? != 0.0 { if l == 0.0 { 1.0 } else { 1.0 - gama_p(k + 1.0, l) } } else if l == 0.0 { (k == 0.0) as u8 as f64 } else { (k * l.ln() - l - lgama(k + 1.0)).exp() } }
        "CHISQ.DIST" => { let (x, d) = (g(0)?, pos(1)?.trunc()); if x < 0.0 { bail!("{f}: o valor não pode ser negativo") } if g(2)? != 0.0 { gama_p(d / 2.0, x / 2.0) } else { ((d / 2.0 - 1.0) * x.ln() - x / 2.0 - d / 2.0 * 2f64.ln() - lgama(d / 2.0)).exp() } } "CHISQ.DIST.RT" => 1.0 - gama_p(pos(1)?.trunc() / 2.0, g(0)? / 2.0),
        "CHISQ.INV" | "CHISQ.INV.RT" => { let d = pos(1)?.trunc(); let p = prob(f, g(0)?)?; inv(|x| gama_p(d / 2.0, x / 2.0), if f.ends_with("RT") { 1.0 - p } else { p }, 0.0, f64::INFINITY) }
        "BETA.DIST" => { let (a, b, i, z) = (pos(1)?, pos(2)?, o(4, 0.0), o(5, 1.0)); let x = (g(0)? - i) / (z - i); if !(0.0..=1.0).contains(&x) { bail!("{f}: valor fora do intervalo") } if g(3)? != 0.0 { beta_i(a, b, x) } else { ((a - 1.0) * x.ln() + (b - 1.0) * (1.0 - x).ln() + lgama(a + b) - lgama(a) - lgama(b)).exp() / (z - i) } } "BETA.INV" => { let (a, b, i, z) = (pos(1)?, pos(2)?, o(3, 0.0), o(4, 1.0)); i + (z - i) * inv(|x| beta_i(a, b, x), prob(f, g(0)?)?, 0.0, 1.0) }
        "T.DIST" => { let (x, d) = (g(0)?, pos(1)?.trunc()); if g(2)? != 0.0 { t_cdf(x, d) } else { (lgama((d + 1.0) / 2.0) - lgama(d / 2.0) - 0.5 * (d * std::f64::consts::PI).ln() - (d + 1.0) / 2.0 * (1.0 + x * x / d).ln()).exp() } } "T.DIST.2T" => { let x = g(0)?; if x < 0.0 { bail!("{f}: o valor não pode ser negativo") } 2.0 * (1.0 - t_cdf(x, pos(1)?.trunc())) } "T.DIST.RT" => 1.0 - t_cdf(g(0)?, pos(1)?.trunc()),
        "T.INV" => { let d = pos(1)?.trunc(); t_inv(prob(f, g(0)?)?, d) } "T.INV.2T" => { let d = pos(1)?.trunc(); t_inv(1.0 - prob(f, g(0)?)? / 2.0, d) } "CONFIDENCE.NORM" => phi_inv(f, 1.0 - prob(f, g(0)?)? / 2.0)? * pos(1)? / pos(2)?.trunc().sqrt(), "CONFIDENCE.T" => { let n = pos(2)?.trunc(); if n < 2.0 { bail!("{f}: a amostra precisa de dois valores") } t_inv(1.0 - prob(f, g(0)?)? / 2.0, n - 1.0) * pos(1)? / n.sqrt() }
        _ => bail!("função não disponível: {f}"),
    };
    if r.is_finite() { Ok(r) } else { bail!("{f}: o resultado não é um número") }
}
/// Valor presente com datas soltas; `r` é a taxa anual.
pub fn xnpv(v: &[(f64, f64)], r: f64) -> f64 { let d0 = v.first().map_or(0.0, |x| x.1); v.iter().map(|(p, d)| p / (1.0 + r).powf((d - d0) / 365.0)).sum() }
pub fn xirr(v: &[(f64, f64)], i: f64) -> Option<f64> { if !v.iter().any(|x| x.0 > 0.0) || !v.iter().any(|x| x.0 < 0.0) { return None } raiz(|r| xnpv(v, r), i, -1.0) }

fn prob(f: &str, p: f64) -> Result<f64> { if p > 0.0 && p < 1.0 { Ok(p) } else { bail!("{f}: a probabilidade precisa estar entre 0 e 1") } }
fn lgama(x: f64) -> f64 { const C: [f64; 9] = [0.999_999_999_999_809_9, 676.520_368_121_885_1, -1_259.139_216_722_402_8, 771.323_428_777_653_1, -176.615_029_162_140_6, 12.507_343_278_686_905, -0.138_571_095_265_720_12, 9.984_369_578_019_572e-6, 1.505_632_735_149_311_6e-7]; if x < 0.5 { return (std::f64::consts::PI / (std::f64::consts::PI * x).sin()).ln() - lgama(1.0 - x) } let x = x - 1.0; let t = x + 7.5; let a = C[1..].iter().enumerate().fold(C[0], |a, (i, c)| a + c / (x + i as f64 + 1.0)); 0.5 * (2.0 * std::f64::consts::PI).ln() + (x + 0.5) * t.ln() - t + a.ln() }
/// Gama incompleta regularizada.
fn gama_p(a: f64, x: f64) -> f64 { if x <= 0.0 { return 0.0 } let k = (a * x.ln() - x - lgama(a)).exp(); if x < a + 1.0 { let (mut s, mut t, mut n) = (1.0 / a, 1.0 / a, a); for _ in 0..10_000 { n += 1.0; t *= x / n; s += t; if t < s * 1e-17 { break } } (s * k).min(1.0) } else { let mut b = x + 1.0 - a; let mut c = 1e300; let mut d = 1.0 / b; let mut h = d; for i in 1..10_000 { let an = -(i as f64) * (i as f64 - a); b += 2.0; d = 1.0 / (an * d + b); c = b + an / c; let e = d * c; h *= e; if (e - 1.0).abs() < 1e-16 { break } } 1.0 - k * h } }
/// Beta incompleta regularizada.
fn beta_i(a: f64, b: f64, x: f64) -> f64 {
    if x <= 0.0 { return 0.0 } if x >= 1.0 { return 1.0 } if x > (a + 1.0) / (a + b + 2.0) { return 1.0 - beta_i(b, a, 1.0 - x) } let k = (lgama(a + b) - lgama(a) - lgama(b) + a * x.ln() + b * (1.0 - x).ln()).exp(); let z = |v: f64| if v.abs() < 1e-300 { 1e-300 } else { v }; let mut c = 1.0; let mut d = 1.0 / z(1.0 - (a + b) * x / (a + 1.0)); let mut h = d;
    for m in 1..10_000 { let m = m as f64; let n = m * (b - m) * x / ((a + 2.0 * m - 1.0) * (a + 2.0 * m)); d = 1.0 / z(1.0 + n * d); c = z(1.0 + n / c); h *= d * c; let n = -(a + m) * (a + b + m) * x / ((a + 2.0 * m) * (a + 2.0 * m + 1.0)); d = 1.0 / z(1.0 + n * d); c = z(1.0 + n / c); let e = d * c; h *= e; if (e - 1.0).abs() < 1e-16 { break } } k * h / a
}
fn dens(z: f64) -> f64 { (-z * z / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt() }
fn phi(z: f64) -> f64 { let p = gama_p(0.5, z * z / 2.0) / 2.0; if z < 0.0 { 0.5 - p } else { 0.5 + p } }
fn phi_inv(f: &str, p: f64) -> Result<f64> { Ok(inv(phi, prob(f, p)?, f64::NEG_INFINITY, f64::INFINITY)) }
fn t_cdf(t: f64, d: f64) -> f64 { let p = beta_i(d / 2.0, 0.5, d / (d + t * t)) / 2.0; if t > 0.0 { 1.0 - p } else { p } }
fn t_inv(p: f64, d: f64) -> f64 { inv(|x| t_cdf(x, d), p, f64::NEG_INFINITY, f64::INFINITY) }
/// Inversa de uma distribuição crescente.
fn inv(f: impl Fn(f64) -> f64, p: f64, a: f64, z: f64) -> f64 { let mut a = if a.is_finite() { a } else { let mut k = -1.0; while f(k) > p && k > -1e300 { k *= 2.0 } k }; let mut z = if z.is_finite() { z } else { let mut k = 1.0; while f(k) < p && k < 1e300 { k *= 2.0 } k }; for _ in 0..200 { let m = (a + z) / 2.0; if f(m) < p { a = m } else { z = m } } (a + z) / 2.0 }

/// Regressão linear: devolve os coeficientes (x1.., constante), os erros-padrão e as medidas do ajuste.
pub struct Reta { pub coef: Vec<f64>, pub erro: Vec<f64>, pub r2: f64, pub ey: f64, pub f: f64, pub gl: f64, pub reg: f64, pub res: f64 }
pub fn regressao(y: &[f64], xs: &[Vec<f64>], constante: bool) -> Result<Reta> {
    let n = y.len(); let k = xs.len() + constante as usize; if n < k { bail!("LINEST: há menos linhas do que coeficientes") } let c = |i: usize, l: usize| if i < xs.len() { xs[i][l] } else { 1.0 };
    let mut a: Vec<Vec<f64>> = (0..k).map(|i| (0..k).map(|j| (0..n).map(|l| c(i, l) * c(j, l)).sum()).chain((0..k).map(|j| (i == j) as u8 as f64)).collect()).collect(); let b: Vec<f64> = (0..k).map(|i| (0..n).map(|l| c(i, l) * y[l]).sum()).collect();
    for i in 0..k { let p = (i..k).max_by(|p, q| a[*p][i].abs().total_cmp(&a[*q][i].abs())).unwrap(); if a[p][i].abs() < 1e-12 { bail!("LINEST: as colunas dependem uma da outra") } a.swap(i, p); let v = a[i][i]; for x in a[i].iter_mut() { *x /= v } for j in 0..k { if j != i { let m = a[j][i]; for t in 0..2 * k { let w = a[i][t]; a[j][t] -= m * w } } } }
    let mut coef: Vec<f64> = (0..k).map(|i| (0..k).map(|j| a[i][k + j] * b[j]).sum()).collect(); let my = if constante { y.iter().sum::<f64>() / n as f64 } else { 0.0 }; let res: f64 = (0..n).map(|l| (y[l] - (0..k).map(|i| coef[i] * c(i, l)).sum::<f64>()).powi(2)).sum(); let tot: f64 = y.iter().map(|v| (v - my).powi(2)).sum(); let gl = (n - k) as f64; let s2 = if gl > 0.0 { res / gl } else { 0.0 }; let mut erro: Vec<f64> = (0..k).map(|i| (s2 * a[i][k + i]).max(0.0).sqrt()).collect(); if !constante { coef.push(0.0); erro.push(0.0) }
    let reg = tot - res; Ok(Reta { coef, erro, r2: if tot == 0.0 { 1.0 } else { reg / tot }, ey: s2.sqrt(), f: if s2 > 0.0 { reg / xs.len() as f64 / s2 } else { 0.0 }, gl, reg, res })
}
#[cfg(test)]
mod testes {
    use super::*;
    /// Valores publicados nos exemplos da documentação das funções.
    #[test] fn exemplos_publicados() {
        let d = |s: &str| { let p: Vec<i32> = s.split('-').map(|x| x.parse().unwrap()).collect(); ymd(p[0], p[1], p[2]) }; let mut ruim = vec![];
        for l in include_str!("dax_fin.txt").lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
            let (c, r) = l.split_once('=').unwrap(); let (f, a) = c.trim().split_once('(').unwrap(); let v = |s: &str| { let s = s.trim(); if s.is_empty() { f64::NAN } else if s.len() > 7 && s.matches('-').count() == 2 { d(s) } else { s.parse::<f64>().unwrap_or_else(|_| panic!("{l}")) } }; let x: Vec<f64> = a.trim_end().trim_end_matches(')').split(',').map(v).collect(); let e = v(r); let casas = r.trim().split('.').nth(1).map_or(0, |x| x.len()) as i32;
            match calc(f, &x) { Ok(k) if (k - e).abs() <= 0.6 * 10f64.powi(-casas) => {} o => ruim.push(format!("{l}  veio {o:?}")) }
        }
        let v = [(-10000.0, "2008-1-1"), (2750.0, "2008-3-1"), (4250.0, "2008-10-30"), (3250.0, "2009-2-15"), (2750.0, "2009-4-1")].map(|(p, x)| (p, d(x))); if (xirr(&v, 0.1).unwrap() - 0.373362535).abs() > 1e-8 { ruim.push(format!("XIRR {:?}", xirr(&v, 0.1))) } if (xnpv(&v, 0.09) - 2086.647602).abs() > 1e-5 { ruim.push(format!("XNPV {}", xnpv(&v, 0.09))) }
        assert!(ruim.is_empty(), "\n{}", ruim.join("\n"));
    }
}
