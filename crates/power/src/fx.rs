//! Interpretador de fórmulas ao estilo Power Fx. O que depende do app (variáveis, telas, dados) fica no `Host`.
use crate::{bi::tabela::{agrega, date, de_js, ler_data, ler_num, num_txt, ord, serial, st, ymd, V}, fmt, lang::{self, Ast, Lang}};
use anyhow::{anyhow, bail, Result};
use chrono::{Datelike, Timelike};
use serde_json::{json, Map, Value};
use std::{cell::Cell, collections::HashSet, sync::Arc, time::Instant};

pub type Rec = Vec<(Arc<str>, X)>;
#[derive(Clone, Debug)]
pub enum X { V(V), Rec(Arc<Rec>), Tab(Arc<Vec<X>>), /** Controle ou tela, pelo nome. */ Ctl(Arc<str>) }
pub const NADA: X = X::V(V::Null);
pub fn n(x: f64) -> X { X::V(if x.is_finite() { V::Num(x) } else { V::Err(Arc::from("resultado numérico inválido")) }) }
pub fn t(s: impl AsRef<str>) -> X { X::V(st(s)) }
pub fn b(x: bool) -> X { X::V(V::Bool(x)) }
pub fn tab(v: Vec<X>) -> X { X::Tab(Arc::new(v)) }
pub fn rec(v: Vec<(&str, X)>) -> X { X::Rec(Arc::new(v.into_iter().map(|(k, x)| (Arc::from(k), x)).collect())) }
pub fn igual(a: &str, b: &str) -> bool { a == b || a.to_lowercase() == b.to_lowercase() }

impl X {
    pub fn vazio(&self) -> bool { matches!(self, X::V(v) if v.vazio()) }
    pub fn txt(&self) -> String { match self { X::V(V::Bool(v)) => v.to_string(), X::V(v) => v.txt(), X::Rec(r) => r.iter().find(|(k, _)| !k.starts_with('_')).map(|(_, x)| x.txt()).unwrap_or_default(), X::Tab(l) => l.iter().map(X::txt).collect::<Vec<_>>().join(", "), X::Ctl(c) => c.to_string() } }
    pub fn num(&self) -> Result<f64> { match self {
        X::V(V::Null) => Ok(0.0), X::V(V::Str(s)) => if s.trim().is_empty() { Ok(0.0) } else { ler_num(s, true).or_else(|| ler_num(s, false)).ok_or_else(|| anyhow!("'{s}' não é um número")) },
        X::V(V::Err(e)) => bail!("{e}"), X::V(v) => v.num().ok_or_else(|| anyhow!("esperava um número")), _ => bail!("esperava um número, veio {}", self.tipo()) } }
    pub fn data(&self) -> Result<f64> { match self { X::V(V::Date(d) | V::Num(d)) => Ok(*d), X::V(V::Str(s)) => ler_data(s).ok_or_else(|| anyhow!("'{s}' não é uma data")), X::V(V::Null) => bail!("a data está em branco"), _ => bail!("esperava uma data, veio {}", self.tipo()) } }
    pub fn bool(&self) -> Result<bool> { match self { X::V(V::Bool(x)) => Ok(*x), X::V(V::Null) => Ok(false), X::V(V::Num(x)) => Ok(*x != 0.0), X::V(V::Str(s)) => match s.to_lowercase().as_str() { "true" | "verdadeiro" | "sim" => Ok(true), "false" | "falso" | "não" | "nao" | "" => Ok(false), _ => bail!("'{s}' não é verdadeiro nem falso") }, X::V(V::Err(e)) => bail!("{e}"), _ => bail!("esperava verdadeiro ou falso, veio {}", self.tipo()) } }
    pub fn linhas(&self) -> Result<Arc<Vec<X>>> { match self { X::Tab(l) => Ok(l.clone()), X::V(V::Null) => Ok(Arc::new(vec![])), X::Rec(_) => Ok(Arc::new(vec![self.clone()])), _ => bail!("esperava uma tabela, veio {}", self.tipo()) } }
    pub fn tipo(&self) -> &'static str { match self { X::V(V::Null) => "vazio", X::V(V::Num(_)) => "número", X::V(V::Str(_)) => "texto", X::V(V::Bool(_)) => "lógico", X::V(V::Date(_)) => "data", X::V(V::Err(_)) => "erro", X::Rec(_) => "registro", X::Tab(_) => "tabela", X::Ctl(_) => "controle" } }
    pub fn campo(&self, k: &str) -> Option<&X> { match self { X::Rec(r) => r.iter().find(|(c, _)| &**c == k).or_else(|| r.iter().find(|(c, _)| igual(c, k))).map(|(_, x)| x), _ => None } }
    pub fn js(&self) -> Value { match self { X::V(v) => v.js(), X::Rec(r) => Value::Object(r.iter().map(|(k, x)| (k.to_string(), x.js())).collect::<Map<_, _>>()), X::Tab(l) => Value::Array(l.iter().map(X::js).collect()), X::Ctl(c) => json!(&**c) } }
    /// JSON vira valor; textos em ISO viram data só quando `datas`.
    pub fn de(v: &Value, datas: bool) -> X { match v {
        Value::Array(l) => tab(l.iter().map(|x| if x.is_object() || x.is_array() { X::de(x, datas) } else { rec(vec![("Value", X::de(x, datas))]) }).collect()), Value::Object(m) => X::Rec(Arc::new(m.iter().map(|(k, x)| (Arc::from(&**k), X::de(x, datas))).collect())),
        Value::String(s) if datas && s.len() >= 10 && s.as_bytes()[4] == b'-' => X::V(ler_data(s).map(V::Date).unwrap_or_else(|| st(s))), v => X::V(de_js(v, false)) } }
    fn com(&self, novos: Vec<(Arc<str>, X)>) -> X { let mut r = match self { X::Rec(r) => (**r).clone(), _ => vec![] }; for (k, x) in novos { match r.iter_mut().find(|(c, _)| igual(c, &k)) { Some(p) => p.1 = x, None => r.push((k, x)) } } X::Rec(Arc::new(r)) }
}
pub fn mescla(a: &X, b: &X) -> X { match b { X::Rec(r) => a.com((**r).clone()), _ => a.clone() } }
pub fn iguais(a: &X, c: &X) -> bool { match (a, c) {
    (X::V(x), X::V(y)) => x == y || (x.vazio() && y.vazio()) || matches!((x, y), (V::Date(d), V::Str(s)) | (V::Str(s), V::Date(d)) if ler_data(s) == Some(*d)),
    (X::Rec(x), X::Rec(_)) => match (a.campo("_id"), c.campo("_id")) { (Some(i), Some(j)) => iguais(i, j), _ => x.iter().all(|(k, v)| c.campo(k).is_some_and(|w| iguais(v, w))) },
    // escolha/pesquisa comparada com texto usa o rótulo
    (X::Rec(_), X::V(V::Str(_))) => iguais(a.campo("Value").or(a.campo("_id")).unwrap_or(&NADA), c), (X::V(V::Str(_)), X::Rec(_)) => iguais(c, a),
    (X::Tab(x), X::Tab(y)) => x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| iguais(p, q)), (X::Ctl(x), X::Ctl(y)) => x == y, _ => false } }
fn valor(x: &X) -> V { match x { X::V(v) => v.clone(), x => st(x.txt()) } }

#[derive(Clone, Default)]
pub struct Esc { pub rec: Option<X>, pub alias: Option<Arc<str>> }
pub trait Host {
    fn nome(&mut self, _n: &str) -> Result<Option<X>> { Ok(None) }
    fn membro(&mut self, c: &str, p: &str) -> Result<X> { bail!("'{c}' não tem a propriedade '{p}'") }
    /// Função do app. Recebe os argumentos sem avaliar.
    fn chama(&mut self, _f: &str, _a: &[Ast], _e: &mut Vec<Esc>) -> Result<Option<X>> { Ok(None) }
}
pub struct Puro; impl Host for Puro {}
/// Só variáveis fixas: colunas calculadas, regras.
pub struct Campos<'a>(pub &'a X); impl Host for Campos<'_> { fn nome(&mut self, n: &str) -> Result<Option<X>> { Ok(self.0.campo(n).cloned()) } }

pub struct Ev<'a> { pub h: &'a mut dyn Host, pub esc: &'a mut Vec<Esc> }
thread_local! { static FIM: Cell<Option<Instant>> = const { Cell::new(None) }; static PASSOS: Cell<u32> = const { Cell::new(0) }; }
/// Roda `f` com limite de tempo, para fórmula errada não travar o servidor.
pub fn com_prazo<R>(seg: u64, f: impl FnOnce() -> R) -> R { let a = FIM.replace(Some(Instant::now() + std::time::Duration::from_secs(seg))); let r = f(); FIM.set(a); r }
pub fn avaliar(src: &str, h: &mut dyn Host) -> Result<X> { let a = ler(src)?; Ev { h, esc: &mut vec![] }.ev(&a) }
pub fn ler(src: &str) -> Result<Ast> { lang::parse(src.trim().trim_start_matches('='), Lang::Fx) }

pub const FUNCOES: &[(&str, &str)] = &[
    ("Lógica", "If Switch And Or Not IfError IsError Error IsBlank IsEmpty Coalesce Blank With Boolean"),
    ("Número", "Abs Round RoundUp RoundDown Int Trunc Sqrt Power Exp Ln Log Mod Pi Rand RandBetween Sin Cos Tan Asin Acos Atan Degrees Radians Value Decimal Float IsNumeric Sum Average Min Max StdevP VarP Count CountA CountIf CountRows"),
    ("Texto", "Text Concatenate Concat Len Left Right Mid Upper Lower Proper Trim TrimEnds Substitute Replace Find StartsWith EndsWith Split Char IsMatch Match MatchAll EncodeUrl EncodeHTML PlainText GUID JSON ParseJSON"),
    ("Data", "Now Today Date Time DateTime DateValue TimeValue DateTimeValue DateAdd DateDiff Year Month Day Hour Minute Second Weekday WeekNum ISOWeekNum EDate EOMonth IsToday UTCNow UTCToday IsUTCToday"),
    ("Tabela", "Table Filter Search LookUp Sort SortByColumns First Last FirstN LastN Index Distinct GroupBy Ungroup AddColumns DropColumns ShowColumns RenameColumns ForAll Sequence Shuffle Patch"),
    ("Cor", "RGBA ColorValue ColorFade"),
    ("Calculadas", "ADDHOURS ADDDAYS ADDWEEKS ADDMONTHS ADDYEARS SUBTRACTHOURS SUBTRACTDAYS SUBTRACTWEEKS SUBTRACTMONTHS SUBTRACTYEARS DIFFINMINUTES DIFFINHOURS DIFFINDAYS DIFFINWEEKS DIFFINMONTHS DIFFINYEARS CONCAT TRIMLEFT TRIMRIGHT"),
];
const ENUMS: &[&str] = &["Color", "SortOrder", "TimeUnit", "DateTimeFormat", "ScreenTransition", "Align", "VerticalAlign", "Icon", "NotificationType", "FormMode", "DisplayMode", "BorderStyle", "FontWeight", "TextMode", "TextFormat", "Layout", "LayoutDirection", "LayoutAlignItems", "LayoutJustifyContent", "ImagePosition", "Match", "MatchOptions", "JSONFormat", "StartOfWeek", "ErrorKind", "Overflow", "RemoveFlags", "LoadingSpinner", "FormPattern", "Font"];
/// Início da semana pedido (nome de StartOfWeek ou o número das planilhas): dia, contando do domingo, e o número do primeiro dia.
fn inicio_semana(x: &X) -> (u32, f64) { match x.txt().as_str() { "Monday" | "2" | "11" => (1, 1.0), "MondayZero" | "3" => (1, 0.0), "Tuesday" | "12" => (2, 1.0), "Wednesday" | "13" => (3, 1.0), "Thursday" | "14" => (4, 1.0), "Friday" | "15" => (5, 1.0), "Saturday" | "16" => (6, 1.0), _ => (0, 1.0) } }
const CORES: &[(&str, &str)] = &[("White", "#ffffff"), ("Black", "#000000"), ("Red", "#d92d20"), ("Green", "#0f8a3c"), ("Blue", "#1f5fbf"), ("Yellow", "#f2c200"), ("Orange", "#e8710a"), ("Purple", "#7a3fb8"), ("Pink", "#e24d8b"), ("Gray", "#808080"), ("LightGray", "#d3d3d3"), ("DarkGray", "#a9a9a9"), ("DimGray", "#696969"), ("Navy", "#000080"), ("Teal", "#008080"), ("Brown", "#8b4513"), ("Gold", "#d4a017"), ("LightBlue", "#add8e6"), ("DarkBlue", "#00308f"), ("LightGreen", "#90ee90"), ("DarkGreen", "#006400"), ("DarkRed", "#8b0000"), ("Beige", "#f5f5dc"), ("Coral", "#ff7f50"), ("Indigo", "#4b0082"), ("Lime", "#32cd32"), ("Maroon", "#800000"), ("Olive", "#808000"), ("Silver", "#c0c0c0"), ("Turquoise", "#40e0d0"), ("Violet", "#ee82ee"), ("Transparent", "#00000000"), ("WhiteSmoke", "#f5f5f5"), ("AliceBlue", "#f0f8ff")];
fn cor(s: &str) -> Result<[u8; 4]> {
    let c = CORES.iter().find(|(k, _)| igual(k, s)).map(|c| c.1).unwrap_or(s); let h = c.strip_prefix('#').ok_or_else(|| anyhow!("cor desconhecida: {s}"))?; if ![6, 8].contains(&h.len()) || !h.bytes().all(|b| b.is_ascii_hexdigit()) { bail!("cor inválida: {s}") }
    let p = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0); Ok([p(0), p(2), p(4), if h.len() == 8 { p(6) } else { 255 }])
}
fn cor_txt([r, g, b, a]: [u8; 4]) -> X { t(if a == 255 { format!("#{r:02x}{g:02x}{b:02x}") } else { format!("#{r:02x}{g:02x}{b:02x}{a:02x}") }) }
fn regex(p: &str) -> Result<regex::Regex> {
    let p = match p { "Match.Email" | "Email" => r"^[^\s@]+@[^\s@]+\.[^\s@]+$", "Digit" => r"\d", "MultipleDigits" => r"\d+", "Letter" => r"\p{L}", "MultipleLetters" => r"\p{L}+", "Hyphen" => "-", "Any" => ".", x => x };
    regex::RegexBuilder::new(p).size_limit(1 << 20).build().map_err(|_| anyhow!("expressão regular inválida: {p}"))
}
fn agora() -> f64 { serial(crate::dados::fusos::agora()) }
/// Agora em UTC, como data em série.
fn utc() -> f64 { serial(chrono::Utc::now().naive_utc()) }
fn unidade(s: &str) -> Result<char> { Ok(match s.to_lowercase().trim_end_matches('s') { "" | "day" | "dia" => 'd', "month" | "mese" | "mê" | "mes" | "mê s" => 'M', "year" | "ano" => 'y', "hour" | "hora" => 'h', "minute" | "minuto" => 'm', "second" | "segundo" => 's', "week" | "semana" => 'w', "quarter" | "trimestre" => 'q', "millisecond" => 'f', _ => bail!("unidade de tempo desconhecida: {s}") }) }
fn soma_data(d: f64, k: f64, u: char) -> f64 { let x = date(d); let mes = |m: i32| { let p = ymd(x.year(), x.month() as i32 + m, 1); let ult = date(ymd(x.year(), x.month() as i32 + m + 1, 1) - 1.0).day(); p + (x.day().min(ult) - 1) as f64 + d.rem_euclid(1.0) }; let k = k.trunc(); match u { 'd' => d + k, 'w' => d + 7.0 * k, 'M' => mes(k as i32), 'q' => mes(k as i32 * 3), 'y' => mes(k as i32 * 12), 'h' => d + k / 24.0, 'm' => d + k / 1440.0, 's' => d + k / 86400.0, _ => d + k / 86_400_000.0 } }
fn dif_data(a: f64, z: f64, u: char) -> f64 { let (x, y) = (date(a), date(z)); let m = (y.year() - x.year()) * 12 + y.month() as i32 - x.month() as i32; match u { 'd' => z.floor() - a.floor(), 'w' => ((z.floor() - a.floor()) / 7.0).trunc(), 'M' => m as f64, 'q' => (y.year() - x.year()) as f64 * 4.0 + (y.month0() / 3) as f64 - (x.month0() / 3) as f64, 'y' => (y.year() - x.year()) as f64, k => { let s = ((z - a) * 86400.0).round(); match k { 'h' => (s / 3600.0).trunc(), 'm' => (s / 60.0).trunc(), 's' => s, _ => s * 1000.0 } } } }
fn arred(x: f64, c: f64, m: char) -> f64 { let k = 10f64.powi(c.clamp(-15.0, 15.0) as i32); let y = x * k; let y = (y * 1e9).round() / 1e9; let r = match m { 'u' => y.abs().ceil() * y.signum(), 'd' => y.abs().floor() * y.signum(), _ => y.abs().round() * y.signum() }; r / k }
fn capital(s: &str) -> String { let mut u = true; s.chars().map(|c| { let r = if u { c.to_uppercase().to_string() } else { c.to_lowercase().to_string() }; u = !c.is_alphanumeric() && c != '\''; r }).collect() }
fn alea() -> f64 { let mut x = [0u8; 8]; let _ = getrandom::fill(&mut x); (u64::from_le_bytes(x) >> 11) as f64 / (1u64 << 53) as f64 }
pub fn guid() -> String { let mut x = [0u8; 16]; let _ = getrandom::fill(&mut x); x[6] = x[6] & 15 | 64; x[8] = x[8] & 63 | 128; let h: String = x.iter().map(|b| format!("{b:02x}")).collect(); format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..]) }

impl Ev<'_> {
    fn passo(&self) -> Result<()> { let k = PASSOS.get().wrapping_add(1); PASSOS.set(k); if k % 1024 == 0 && FIM.get().is_some_and(|f| Instant::now() > f) { bail!("a fórmula demorou demais e foi interrompida") } Ok(()) }
    pub fn ev(&mut self, a: &Ast) -> Result<X> {
        self.passo()?;
        Ok(match a {
            Ast::Num(x) => n(*x), Ast::Str(s) => t(s), Ast::Id(k) => return self.nome(k), Ast::Interp(p) => { let mut s = String::new(); for x in p { s += &self.txt(x)? } t(s) }
            Ast::Member(e, k) => {
                if let Ast::Id(en) = &**e { if self.escopo(en).is_none() { if en == "Color" { return cor(k).map(cor_txt) } if let Some(x) = ENUMS.iter().find(|x| **x == en) { if self.h.nome(x)?.is_none() { return Ok(t(k)) } } } }
                let x = self.ev(e)?; return self.membro(&x, k)
            }
            Ast::Un("-", x) => n(-self.num(x)?), Ast::Un(_, x) => b(!self.bool(x)?),
            Ast::Bin(o, l, r) => return self.bin(o, l, r),
            Ast::Rec(f) => { let mut v: Rec = Vec::with_capacity(f.len()); for (k, x) in f { v.push((Arc::from(&**k), self.ev(x)?)) } X::Rec(Arc::new(v)) }
            Ast::List(l) => { let mut v = vec![]; for x in l { let y = self.ev(x)?; v.push(if matches!(y, X::Rec(_)) { y } else { rec(vec![("Value", y)]) }) } tab(v) }
            Ast::Chain(l) => { let mut u = NADA; for x in l { u = self.ev(x)? } u }
            Ast::Call(f, a) => return self.chama(f, a),
            _ => bail!("expressão não aceita aqui"),
        })
    }
    fn escopo(&self, k: &str) -> Option<X> { for e in self.esc.iter().rev() { let r = e.rec.as_ref()?; match &e.alias { Some(a) => if igual(a, k) { return Some(r.clone()) }, None => { if k == "ThisRecord" { return Some(r.clone()) } if let Some(x) = r.campo(k) { return Some(x.clone()) } } } } None }
    fn nome(&mut self, k: &str) -> Result<X> {
        match k { "Blank" => return Ok(NADA), "true" | "True" => return Ok(b(true)), "false" | "False" => return Ok(b(false)), _ => {} }
        if let Some(x) = self.escopo(k) { return Ok(x) } if let Some(x) = self.h.nome(k)? { return Ok(x) } bail!("nome não reconhecido: '{k}'")
    }
    pub fn membro(&mut self, x: &X, k: &str) -> Result<X> { match x {
        X::Rec(_) => x.campo(k).cloned().ok_or_else(|| anyhow!("o registro não tem o campo '{k}'")), X::V(V::Null) => Ok(NADA), X::Ctl(c) => self.h.membro(&c.clone(), k),
        X::Tab(l) => Ok(tab(l.iter().map(|r| rec(vec![(k, r.campo(k).cloned().unwrap_or(NADA))])).collect())), X::V(V::Str(_)) if k == "Value" => Ok(x.clone()), _ => bail!("'{k}' não existe em {}", x.tipo()) } }
    pub fn num(&mut self, a: &Ast) -> Result<f64> { self.ev(a)?.num() }
    pub fn txt(&mut self, a: &Ast) -> Result<String> { let x = self.ev(a)?; if let X::V(V::Err(e)) = &x { bail!("{e}") } Ok(x.txt()) }
    pub fn bool(&mut self, a: &Ast) -> Result<bool> { self.ev(a)?.bool() }
    fn bin(&mut self, o: &str, l: &Ast, r: &Ast) -> Result<X> {
        if o == "&&" { return Ok(b(self.bool(l)? && self.bool(r)?)) } if o == "||" { return Ok(b(self.bool(l)? || self.bool(r)?)) } if o == "as" { return self.ev(l) }
        let (x, y) = (self.ev(l)?, self.ev(r)?);
        Ok(match o {
            "&" => t(x.txt() + &y.txt()), "=" => b(iguais(&x, &y)), "<>" => b(!iguais(&x, &y)),
            "in" | "exactin" => { let s = |z: &X| if o == "in" { z.txt().to_lowercase() } else { z.txt() }; b(match &y { X::Tab(l) => l.iter().any(|r| iguais(r, &x) || matches!(r, X::Rec(c) if c.len() == 1 && (iguais(&c[0].1, &x) || matches!(&c[0].1, X::V(V::Str(_))) && s(&c[0].1) == s(&x)))), _ => s(&y).contains(&s(&x)) }) }
            "<" | ">" | "<=" | ">=" => { let c = if let (X::V(V::Str(p)), X::V(V::Str(q))) = (&x, &y) { ord(&V::Str(p.clone()), &V::Str(q.clone())) } else { let f = |z: &X| if let X::V(V::Str(s)) = z { ler_data(s).map(Ok).unwrap_or_else(|| z.num()) } else { z.num() }; f(&x)?.partial_cmp(&f(&y)?).unwrap_or(std::cmp::Ordering::Equal) }; b(match o { "<" => c.is_lt(), ">" => c.is_gt(), "<=" => c.is_le(), _ => c.is_ge() }) }
            "+" | "-" if matches!(x, X::V(V::Date(_))) || matches!(y, X::V(V::Date(_))) => { let (p, q) = (x.num()?, y.num()?); if o == "+" { X::V(V::Date(p + q)) } else if matches!(y, X::V(V::Date(_))) { n(p - q) } else { X::V(V::Date(p - q)) } }
            _ => { let (p, q) = (x.num()?, y.num()?); n(match o { "+" => { let s = p + q; if s.abs() < 1e12 { (s * 1e10).round() / 1e10 } else { s } } "-" => { let s = p - q; if s.abs() < 1e12 { (s * 1e10).round() / 1e10 } else { s } } "*" => p * q, "/" => { if q == 0.0 { bail!("divisão por zero") } p / q } "^" => p.powf(q), _ => bail!("operador desconhecido: {o}") }) }
        })
    }
    /// Avalia a tabela de uma função de linha, com o apelido de `As`.
    pub fn fonte(&mut self, a: &Ast) -> Result<(Arc<Vec<X>>, Option<Arc<str>>)> { if let Ast::Bin("as", s, k) = a { let Ast::Id(k) = &**k else { bail!("nome esperado depois de As") }; return Ok((self.ev(s)?.linhas()?, Some(Arc::from(&**k)))) } Ok((self.ev(a)?.linhas()?, None)) }
    pub fn linha<R>(&mut self, r: &X, alias: &Option<Arc<str>>, f: impl FnOnce(&mut Self) -> Result<R>) -> Result<R> { self.esc.push(Esc { rec: Some(r.clone()), alias: alias.clone() }); let x = f(self); self.esc.pop(); x }
    /// Nome de coluna escrito como texto ou como identificador.
    pub fn col(&mut self, a: &Ast) -> Result<String> { match a { Ast::Id(k) => Ok(k.clone()), Ast::Str(s) => Ok(s.clone()), a => self.txt(a) } }
    fn mapa(&mut self, a: &Ast, f: impl Fn(&str) -> X) -> Result<X> { let x = self.ev(a)?; Ok(match &x { X::Tab(l) => tab(l.iter().map(|r| rec(vec![("Value", f(&r.txt()))])).collect()), _ => f(&x.txt()) }) }
    pub fn chama(&mut self, f: &str, a: &[Ast]) -> Result<X> {
        if let Some(x) = self.h.chama(f, a, self.esc)? { return Ok(x) }
        let nn = |k: usize| -> Result<()> { if a.len() < k { bail!("{f} precisa de {k} argumento(s)") } Ok(()) };
        macro_rules! s { ($i:expr) => { self.txt(a.get($i).ok_or_else(|| anyhow!("{f}: faltou o argumento {}", $i + 1))?)? } } macro_rules! v { ($i:expr) => { self.num(a.get($i).ok_or_else(|| anyhow!("{f}: faltou o argumento {}", $i + 1))?)? } } macro_rules! x { ($i:expr) => { self.ev(a.get($i).ok_or_else(|| anyhow!("{f}: faltou o argumento {}", $i + 1))?)? } }
        macro_rules! ou { ($i:expr, $d:expr) => { if a.len() > $i { v!($i) } else { $d } } } macro_rules! d { ($i:expr) => { x!($i).data()? } }
        Ok(match f {
            "If" => { nn(2)?; let mut i = 0; while i + 1 < a.len() { if self.bool(&a[i])? { return self.ev(&a[i + 1]) } i += 2 } if i < a.len() { return self.ev(&a[i]) } NADA }
            "Switch" => { nn(3)?; let k = x!(0); let mut i = 1; while i + 1 < a.len() { let c = x!(i); if iguais(&k, &c) { return self.ev(&a[i + 1]) } i += 2 } if i < a.len() { return self.ev(&a[i]) } NADA }
            "And" => { for x in a { if !self.bool(x)? { return Ok(b(false)) } } b(true) } "Or" => { for x in a { if self.bool(x)? { return Ok(b(true)) } } b(false) } "Not" => { nn(1)?; b(!self.bool(&a[0])?) }
            "IfError" => { nn(2)?; let mut u = NADA; let mut i = 0; while i < a.len() { match self.ev(&a[i]) { Ok(X::V(V::Err(_))) | Err(_) => { if i + 1 >= a.len() { bail!("IfError sem alternativa") } return self.ev(&a[i + 1]) } Ok(x) => u = x } i += 2 } if a.len() % 2 == 1 { self.ev(&a[a.len() - 1])? } else { u } }
            "Error" => { let y = x!(0); bail!("{}", match &y { X::Rec(_) => y.campo("Message").map(X::txt).unwrap_or_else(|| "erro".into()), y => y.txt() }) }
            _ if f.len() > 6 && f.starts_with("ADD") && f == f.to_uppercase() => X::V(V::Date(soma_data(d!(1), v!(0), unidade(&f[3..])?))), _ if f.starts_with("SUBTRACT") => X::V(V::Date(soma_data(d!(1), -v!(0), unidade(&f[8..])?))), _ if f.starts_with("DIFFIN") => n(dif_data(d!(0), d!(1), unidade(&f[6..])?)),
            "TRIMLEFT" => { let (z, k) = (s!(0), v!(1).max(0.0) as usize); t(z.chars().skip(k).collect::<String>()) } "TRIMRIGHT" => { let (z, k) = (s!(0), v!(1).max(0.0) as usize); let q = z.chars().count().saturating_sub(k); t(z.chars().take(q).collect::<String>()) }
            "UTCNow" => X::V(V::Date(utc())), "UTCToday" => X::V(V::Date(utc().floor())), "IsUTCToday" => b(d!(0).floor() == utc().floor()),
            "IsError" => { nn(1)?; b(matches!(self.ev(&a[0]), Ok(X::V(V::Err(_))) | Err(_))) }
            "IsBlank" => { nn(1)?; b(x!(0).vazio()) } "IsEmpty" => { nn(1)?; b(x!(0).linhas()?.is_empty()) } "Blank" => NADA, "Coalesce" => { for y in a { let y = self.ev(y)?; if !y.vazio() { return Ok(y) } } NADA }
            "IsBlankOrError" => { nn(1)?; b(match self.ev(&a[0]) { Ok(X::V(V::Err(_))) | Err(_) => true, Ok(x) => x.vazio() }) }
            "With" => { nn(2)?; let r = x!(0); return self.linha(&r, &None, |e| e.ev(&a[1])) } "Boolean" => { nn(1)?; b(x!(0).bool()?) }
            "Abs" => n(v!(0).abs()), "Round" => n(arred(v!(0), ou!(1, 0.0), 'r')), "RoundUp" => n(arred(v!(0), ou!(1, 0.0), 'u')), "RoundDown" => n(arred(v!(0), ou!(1, 0.0), 'd')), "Int" => n(v!(0).floor()), "Trunc" => n(arred(v!(0), ou!(1, 0.0), 'd')),
            "Sqrt" => n(v!(0).sqrt()), "Power" => n(v!(0).powf(v!(1))), "Exp" => n(v!(0).exp()), "Ln" => n(v!(0).ln()), "Log" => n(v!(0).ln() / ou!(1, 10.0).ln()), "Mod" => { let (p, q) = (v!(0), v!(1)); if q == 0.0 { bail!("divisão por zero") } n(p - q * (p / q).floor()) }
            "Pi" => n(std::f64::consts::PI), "Sin" => n(v!(0).sin()), "Cos" => n(v!(0).cos()), "Tan" => n(v!(0).tan()), "Asin" => n(v!(0).asin()), "Acos" => n(v!(0).acos()), "Atan" => n(v!(0).atan()), "Degrees" => n(v!(0).to_degrees()), "Radians" => n(v!(0).to_radians()),
            "Rand" => n(alea()), "RandBetween" => { let (p, q) = (v!(0).ceil(), v!(1).floor()); n(p + (alea() * (q - p + 1.0)).floor()) }
            "Value" | "Decimal" | "Float" => { let y = x!(0); if y.vazio() { NADA } else { n(y.num()?) } } "IsNumeric" => { let y = x!(0); b(!y.vazio() && y.num().is_ok()) }
            "Sum" | "Average" | "Min" | "Max" | "StdevP" | "VarP" => {
                nn(1)?; let mut vs = vec![]; let p = x!(0); if let X::Tab(_) = p { let (l, k) = self.fonte(&a[0])?; for r in l.iter() { vs.push(match a.get(1) { Some(y) => self.linha(r, &k, |e| e.ev(y))?, None => r.campo("Value").cloned().unwrap_or_else(|| match r { X::Rec(c) => c.first().map(|x| x.1.clone()).unwrap_or(NADA), r => r.clone() }) }) } } else { vs.push(p); for y in &a[1..] { vs.push(self.ev(y)?) } }
                let vs: Vec<V> = vs.into_iter().filter(|x| !x.vazio()).map(|x| Ok(match x { X::V(d @ V::Date(_)) => d, x => V::Num(x.num()?) })).collect::<Result<_>>()?; X::V(agrega(match f { "Sum" => "soma", "Average" => "media", "Min" => "minimo", "Max" => "maximo", "StdevP" => "desvio", _ => "variancia" }, vs.iter())?)
            }
            "CountRows" => { nn(1)?; n(x!(0).linhas()?.len() as f64) } "CountIf" => { nn(2)?; let (l, k) = self.fonte(&a[0])?; let mut c = 0; for r in l.iter() { if self.linha(r, &k, |e| e.cond(&a[1..]))? { c += 1 } } n(c as f64) }
            "Count" | "CountA" => { nn(1)?; let l = x!(0).linhas()?; n(l.iter().filter(|r| { let y = match r { X::Rec(c) => c.first().map(|c| &c.1).unwrap_or(&NADA), r => r }; if f == "Count" { matches!(y, X::V(V::Num(_))) } else { !y.vazio() } }).count() as f64) }
            "Text" => { nn(1)?; let y = x!(0); if a.len() < 2 { t(y.txt()) } else { let m = s!(1); let y = match &y { X::V(V::Str(s)) => ler_data(s).map(V::Date).or_else(|| ler_num(s, true).map(V::Num)).unwrap_or_else(|| st(s)), y => valor(y) }; let m = match m.as_str() { "LongDate" => "long date", "ShortDate" => "short date", "ShortTime" | "ShortTime24" => "HH:mm", "LongTime" | "LongTime24" => "HH:mm:ss", "ShortDateTime" | "ShortDateTime24" => "dd/MM/yyyy HH:mm", "LongDateTime" | "LongDateTime24" => "d 'de' MMMM 'de' yyyy HH:mm", "UTC" => "yyyy-MM-dd'T'HH:mm:ss", m => m }; t(fmt::formatar(&y, m)) } }
            "Concatenate" | "CONCAT" => { let mut o = String::new(); for y in a { o += &self.txt(y)? } t(o) } "Concat" => { nn(2)?; let (l, k) = self.fonte(&a[0])?; let sep = if a.len() > 2 { s!(2) } else { String::new() }; let mut o = vec![]; for r in l.iter() { o.push(self.linha(r, &k, |e| e.txt(&a[1]))?) } t(o.join(&sep)) }
            "Len" => n(s!(0).chars().count() as f64), "Left" => { let (z, k) = (s!(0), v!(1)); t(z.chars().take(k.max(0.0) as usize).collect::<String>()) } "Right" => { let c: Vec<char> = s!(0).chars().collect(); let k = v!(1).max(0.0) as usize; t(c[c.len().saturating_sub(k)..].iter().collect::<String>()) }
            "Mid" => { let z = s!(0); let p = v!(1); if p < 1.0 { bail!("Mid começa em 1") } let k = ou!(2, 1e9); t(z.chars().skip(p as usize - 1).take(k.max(0.0) as usize).collect::<String>()) }
            "Upper" => { nn(1)?; return self.mapa(&a[0], |z| t(z.to_uppercase())) } "Lower" => { nn(1)?; return self.mapa(&a[0], |z| t(z.to_lowercase())) } "Proper" => { nn(1)?; return self.mapa(&a[0], |z| t(capital(z))) } "Trim" => { nn(1)?; return self.mapa(&a[0], |z| t(z.split_whitespace().collect::<Vec<_>>().join(" "))) } "TrimEnds" => { nn(1)?; return self.mapa(&a[0], |z| t(z.trim())) }
            "Substitute" => { let (z, p, q) = (s!(0), s!(1), s!(2)); if p.is_empty() { t(z) } else if a.len() > 3 { let k = v!(3) as usize; let mut i = 0; let mut o = String::new(); for (j, w) in z.split(&p).enumerate() { if j > 0 { i += 1; o += if i == k { &q } else { &p } } o += w } t(o) } else { t(z.replace(&p, &q)) } }
            "Replace" => { let c: Vec<char> = s!(0).chars().collect(); let i = (v!(1).max(1.0) as usize - 1).min(c.len()); let k = (i + v!(2).max(0.0) as usize).min(c.len()); t(c[..i].iter().collect::<String>() + &s!(3) + &c[k..].iter().collect::<String>()) }
            "Find" => { let (p, z) = (s!(0), s!(1)); let i = ou!(2, 1.0).max(1.0) as usize - 1; let c: Vec<char> = z.chars().collect(); let r: String = c.iter().skip(i).collect(); match r.find(&p) { Some(k) => n((i + r[..k].chars().count() + 1) as f64), None => NADA } }
            "StartsWith" => { let (z, p) = (s!(0).to_lowercase(), s!(1).to_lowercase()); b(z.starts_with(&p)) } "EndsWith" => { let (z, p) = (s!(0).to_lowercase(), s!(1).to_lowercase()); b(z.ends_with(&p)) }
            "Split" => { let (z, p) = (s!(0), s!(1)); let v: Vec<String> = if p.is_empty() { z.chars().map(String::from).collect() } else { z.split(&p).map(str::to_owned).collect() }; tab(v.into_iter().map(|w| rec(vec![("Value", t(w))])).collect()) } "Char" | "UniChar" => t(char::from_u32(v!(0) as u32).map(String::from).unwrap_or_default()),
            "IsMatch" => { let (z, p) = (s!(0), s!(1)); let op = if a.len() > 2 { s!(2) } else { String::new() }; let ic = if op.contains("IgnoreCase") { "(?i)" } else { "" }; b(regex(&if op.contains("Contains") || p == "Email" { format!("{ic}{p}").replace("(?i)Email", "Email") } else { format!("{ic}^(?:{p})$") })?.is_match(&z)) }
            "Match" | "MatchAll" => { let z = s!(0); let r = regex(&s!(1))?; let g = |c: regex::Captures| rec(vec![("FullMatch", t(&c[0])), ("StartMatch", n(z[..c.get(0).map_or(0, |m| m.start())].chars().count() as f64 + 1.0)), ("SubMatches", tab(c.iter().skip(1).map(|m| rec(vec![("Value", m.map(|m| t(m.as_str())).unwrap_or(NADA))])).collect()))]); if f == "Match" { r.captures(&z).map(g).unwrap_or(NADA) } else { tab(r.captures_iter(&z).map(g).collect()) } }
            "EncodeUrl" => t(s!(0).bytes().map(|c| if c.is_ascii_alphanumeric() || b"-_.~".contains(&c) { (c as char).to_string() } else { format!("%{c:02X}") }).collect::<String>()), "EncodeHTML" => t(s!(0).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")),
            "PlainText" => { let z = s!(0); let mut o = String::new(); let mut d = false; for c in z.chars() { match c { '<' => d = true, '>' if d => d = false, c if !d => o.push(c), _ => {} } } t(o.replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", " ").replace("&quot;", "\"").replace("&amp;", "&")) }
            "GUID" => t(guid()), "JSON" => { let y = x!(0).js(); t(if a.len() > 1 && s!(1).contains("Indent") { serde_json::to_string_pretty(&y)? } else { y.to_string() }) } "ParseJSON" => X::de(&serde_json::from_str(&s!(0)).map_err(|e| anyhow!("JSON inválido: {e}"))?, false),
            "Now" => X::V(V::Date(agora())), "Today" => X::V(V::Date(agora().floor())), "Date" => X::V(V::Date(ymd(v!(0) as i32, v!(1) as i32, 1) + v!(2).trunc() - 1.0)), "Time" => X::V(V::Date((v!(0) * 3600.0 + v!(1) * 60.0 + ou!(2, 0.0)) / 86400.0)), "DateTime" => X::V(V::Date(ymd(v!(0) as i32, v!(1) as i32, 1) + v!(2).trunc() - 1.0 + (v!(3) * 3600.0 + v!(4) * 60.0 + ou!(5, 0.0)) / 86400.0)),
            "TimeZoneOffset" => { let f = serial(chrono::Utc::now().naive_utc()) - agora(); n((f * 1440.0).round()) } "DateValue" => X::V(V::Date(d!(0).floor())), "DateTimeValue" => X::V(V::Date(d!(0))), "TimeValue" => { let z = s!(0); let p: Vec<f64> = z.split(':').map(|w| w.trim().parse::<f64>().map_err(|_| anyhow!("hora inválida: {z}"))).collect::<Result<_>>()?; X::V(V::Date((p[0] * 3600.0 + p.get(1).unwrap_or(&0.0) * 60.0 + p.get(2).unwrap_or(&0.0)) / 86400.0)) }
            "DateAdd" => { let (p, k) = (d!(0), v!(1)); let u = unidade(&if a.len() > 2 { s!(2) } else { String::new() })?; X::V(V::Date(soma_data(p, k, u))) } "DateDiff" => { let (p, q) = (d!(0), d!(1)); n(dif_data(p, q, unidade(&if a.len() > 2 { s!(2) } else { String::new() })?)) }
            "Year" => n(date(d!(0)).year() as f64), "Month" => n(date(d!(0)).month() as f64), "Day" => n(date(d!(0)).day() as f64), "Hour" => n(date(d!(0)).hour() as f64), "Minute" => n(date(d!(0)).minute() as f64), "Second" => n(date(d!(0)).second() as f64), "Weekday" => { let d = d!(0); let (i, z) = if a.len() > 1 { inicio_semana(&x!(1)) } else { (0, 1.0) }; n(((date(d).weekday().num_days_from_sunday() + 7 - i) % 7) as f64 + z) } "ISOWeekNum" => n(date(d!(0)).iso_week().week() as f64),
            "WeekNum" => { let x = date(d!(0)); let i = if a.len() > 1 { inicio_semana(&x!(1)).0 } else { 0 }; let j = (date(ymd(x.year(), 1, 1)).weekday().num_days_from_sunday() + 7 - i) % 7; n(((x.ordinal0() + j) / 7 + 1) as f64) } "EDate" => X::V(V::Date(soma_data(d!(0).floor(), v!(1), 'M'))), "EOMonth" => { let x = date(d!(0)); X::V(V::Date(ymd(x.year(), x.month() as i32 + ou!(1, 0.0) as i32 + 1, 1) - 1.0)) } "IsToday" => b(d!(0).floor() == agora().floor()),
            "Table" => { let mut v = vec![]; for y in a { match self.ev(y)? { X::Tab(l) => v.extend(l.iter().cloned()), y => v.push(y) } } tab(v) }
            "Filter" => { nn(2)?; let (l, k) = self.fonte(&a[0])?; let mut v = vec![]; for r in l.iter() { if self.linha(r, &k, |e| e.cond(&a[1..]))? { v.push(r.clone()) } } tab(v) }
            "LookUp" => { nn(2)?; let (l, k) = self.fonte(&a[0])?; for r in l.iter() { if self.linha(r, &k, |e| e.bool(&a[1]))? { return match a.get(2) { Some(y) => self.linha(r, &k, |e| e.ev(y)), None => Ok(r.clone()) } } } NADA }
            "Search" => { nn(3)?; let l = x!(0).linhas()?; let z = s!(1).to_lowercase(); let cs = a[2..].iter().map(|c| self.col(c)).collect::<Result<Vec<_>>>()?; tab(l.iter().filter(|r| z.is_empty() || cs.iter().any(|c| r.campo(c).is_some_and(|v| v.txt().to_lowercase().contains(&z)))).cloned().collect()) }
            "Sort" => { nn(2)?; let (l, k) = self.fonte(&a[0])?; let desc = a.len() > 2 && s!(2).to_lowercase().starts_with("desc"); let mut v = vec![]; for r in l.iter() { v.push((valor(&self.linha(r, &k, |e| e.ev(&a[1]))?), r.clone())) } v.sort_by(|p, q| { let o = ord(&p.0, &q.0); if desc { o.reverse() } else { o } }); tab(v.into_iter().map(|p| p.1).collect()) }
            "SortByColumns" => { nn(2)?; let l = x!(0).linhas()?; let mut ks = vec![]; let mut i = 1; while i < a.len() { let c = self.col(&a[i])?; let de = i + 1 < a.len() && s!(i + 1).to_lowercase().starts_with("desc"); ks.push((c, de)); i += 2 } let mut v = (*l).clone(); v.sort_by(|p, q| { for (c, de) in &ks { let o = ord(&valor(p.campo(c).unwrap_or(&NADA)), &valor(q.campo(c).unwrap_or(&NADA))); if o.is_ne() { return if *de { o.reverse() } else { o } } } std::cmp::Ordering::Equal }); tab(v) }
            "First" => { nn(1)?; x!(0).linhas()?.first().cloned().unwrap_or(NADA) } "Last" => { nn(1)?; x!(0).linhas()?.last().cloned().unwrap_or(NADA) } "FirstN" => { let l = x!(0).linhas()?; let k = ou!(1, 1.0).max(0.0) as usize; tab(l.iter().take(k).cloned().collect()) } "LastN" => { let l = x!(0).linhas()?; let k = ou!(1, 1.0).max(0.0) as usize; tab(l[l.len().saturating_sub(k)..].to_vec()) } "Index" => { let l = x!(0).linhas()?; let k = v!(1); if k < 1.0 { bail!("Index começa em 1") } l.get(k as usize - 1).cloned().ok_or_else(|| anyhow!("Index {k} passou do fim da tabela"))? }
            "Distinct" => { nn(2)?; let (l, k) = self.fonte(&a[0])?; let mut vi = HashSet::new(); let mut v = vec![]; for r in l.iter() { let y = self.linha(r, &k, |e| e.ev(&a[1]))?; if vi.insert(valor(&y)) { v.push(rec(vec![("Value", y)])) } } tab(v) }
            "GroupBy" => { nn(3)?; let l = x!(0).linhas()?; let cs = a[1..].iter().map(|c| self.col(c)).collect::<Result<Vec<_>>>()?; let (g, cs) = cs.split_last().ok_or_else(|| anyhow!("GroupBy sem colunas"))?; let mut o: Vec<(Vec<V>, Rec, Vec<X>)> = vec![]; let mut ix = std::collections::HashMap::new(); for r in l.iter() { let k: Vec<V> = cs.iter().map(|c| valor(r.campo(c).unwrap_or(&NADA))).collect(); let i = *ix.entry(k.clone()).or_insert_with(|| { o.push((k, cs.iter().map(|c| (Arc::from(&**c), r.campo(c).cloned().unwrap_or(NADA))).collect(), vec![])); o.len() - 1 }); if let X::Rec(c) = r { o[i].2.push(X::Rec(Arc::new(c.iter().filter(|(k, _)| !cs.iter().any(|c| igual(c, k))).cloned().collect()))) } } tab(o.into_iter().map(|(_, mut r, l)| { r.push((Arc::from(&**g), tab(l))); X::Rec(Arc::new(r)) }).collect()) }
            "Ungroup" => { nn(2)?; let l = x!(0).linhas()?; let g = self.col(&a[1])?; let mut v = vec![]; for r in l.iter() { let X::Rec(c) = r else { continue }; let base = X::Rec(Arc::new(c.iter().filter(|(k, _)| !igual(k, &g)).cloned().collect())); for y in r.campo(&g).unwrap_or(&NADA).linhas()?.iter() { v.push(mescla(&base, y)) } } tab(v) }
            "AddColumns" => { nn(3)?; let (l, k) = self.fonte(&a[0])?; let mut v = vec![]; for r in l.iter() { let mut ns = vec![]; for p in a[1..].chunks(2) { if p.len() < 2 { bail!("AddColumns: faltou a fórmula da última coluna") } let c = self.col(&p[0])?; ns.push((Arc::from(c), self.linha(r, &k, |e| e.ev(&p[1]))?)) } v.push(r.com(ns)) } tab(v) }
            "DropColumns" | "ShowColumns" => { nn(2)?; let y = x!(0); let cs = a[1..].iter().map(|c| self.col(c)).collect::<Result<Vec<_>>>()?; let m = f == "ShowColumns"; let g = |r: &X| match r { X::Rec(c) => X::Rec(Arc::new(c.iter().filter(|(k, _)| cs.iter().any(|c| igual(c, k)) == m).cloned().collect())), r => r.clone() }; if let X::Rec(_) = y { g(&y) } else { tab(y.linhas()?.iter().map(g).collect()) } }
            "RenameColumns" => { nn(3)?; let l = x!(0).linhas()?; let mut ps = vec![]; for p in a[1..].chunks(2) { if p.len() < 2 { bail!("RenameColumns: faltou o nome novo") } ps.push((self.col(&p[0])?, self.col(&p[1])?)) } tab(l.iter().map(|r| match r { X::Rec(c) => X::Rec(Arc::new(c.iter().map(|(k, v)| (ps.iter().find(|p| igual(&p.0, k)).map(|p| Arc::from(&*p.1)).unwrap_or_else(|| k.clone()), v.clone())).collect())), r => r.clone() }).collect()) }
            "ForAll" => { nn(2)?; let (l, k) = self.fonte(&a[0])?; let mut v = vec![]; for r in l.iter() { let y = self.linha(r, &k, |e| e.ev(&a[1]))?; if !matches!(y, X::V(V::Null)) { v.push(if matches!(y, X::Rec(_)) { y } else { rec(vec![("Value", y)]) }) } } tab(v) }
            "Sequence" => { let k = v!(0).max(0.0); if k > 50_000.0 { bail!("Sequence aceita até 50.000 linhas") } let (p, q) = (ou!(1, 1.0), ou!(2, 1.0)); tab((0..k as usize).map(|i| rec(vec![("Value", n(p + q * i as f64))])).collect()) } "Shuffle" => { nn(1)?; let mut v = (*x!(0).linhas()?).clone(); for i in (1..v.len()).rev() { v.swap(i, (alea() * (i + 1) as f64) as usize) } tab(v) }
            "Patch" => { nn(2)?; let mut r = x!(0); if !matches!(r, X::Rec(_) | X::V(V::Null)) { bail!("Patch: fonte de dados desconhecida") } for y in &a[1..] { let y = self.ev(y)?; r = mescla(&r, &y) } r }
            "RGBA" => { let mut c = [0u8; 4]; for i in 0..3 { c[i] = v!(i).clamp(0.0, 255.0) as u8 } c[3] = (ou!(3, 1.0).clamp(0.0, 1.0) * 255.0).round() as u8; cor_txt(c) } "ColorValue" => cor_txt(cor(&s!(0))?), "ColorFade" => { let c = cor(&s!(0))?; let k = v!(1).clamp(-1.0, 1.0); let g = |x: u8| if k < 0.0 { (x as f64 * (1.0 + k)) as u8 } else { (x as f64 + (255.0 - x as f64) * k) as u8 }; cor_txt([g(c[0]), g(c[1]), g(c[2]), c[3]]) }
            _ => bail!("função desconhecida: {f}"),
        })
    }
    fn cond(&mut self, a: &[Ast]) -> Result<bool> { for x in a { if !self.bool(x)? { return Ok(false) } } Ok(true) }
}
/// Nomes (identificadores e chamadas) usados na fórmula: serve para dependências e para validar.
pub fn nomes(a: &Ast, o: &mut Vec<String>) { match a {
    Ast::Id(k) => o.push(k.clone()), Ast::Member(e, _) => nomes(e, o), Ast::Un(_, e) => nomes(e, o), Ast::Bin(_, l, r) | Ast::Index(l, r) => { nomes(l, o); nomes(r, o) } Ast::Call(f, l) => { o.push(format!("{f}()")); l.iter().for_each(|x| nomes(x, o)) }
    Ast::List(l) | Ast::Chain(l) | Ast::Interp(l) => l.iter().for_each(|x| nomes(x, o)), Ast::Rec(l) => l.iter().for_each(|x| nomes(&x.1, o)), _ => {} } }
pub fn num_fx(x: f64) -> String { num_txt(x).replace(',', ".") }

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn formulas() {
        let f = |s: &str| avaliar(s, &mut Puro).unwrap_or_else(|e| panic!("{s}: {e}")).txt(); let c = |s: &str, r: &str| assert_eq!(f(s), r, "{s}");
        c("1 + 2 * 3 ^ 2", "19"); c("-2 ^ 2", "-4"); c("0.1 + 0.2", "0,3"); c("50%", "0,5"); c("\"a\" & 1.5", "a1,5"); c("$\"Oi {Upper(\"ana\")}!\"", "Oi ANA!"); c("If(1 > 2, \"x\", 2 > 1, \"y\", \"z\")", "y"); c("Switch(3, 1, \"a\", 3, \"c\")", "c"); c("IfError(1 / 0, -1)", "-1"); c("Coalesce(Blank(), \"\", 7)", "7"); c("Round(2.345, 2)", "2,35"); c("Round(-2.5, 0)", "-3"); c("RoundUp(2.01, 1)", "2,1"); c("Mod(-7, 3)", "2");
        c("Text(1234.5, \"R$ #,##0.00\")", "R$ 1.234,50"); c("Text(Date(2025, 3, 7), \"dd/MM/yyyy\")", "07/03/2025"); c("Date(2025, 1, 31) + 1", "01/02/2025"); c("DateAdd(Date(2025, 1, 31), 1, TimeUnit.Months)", "28/02/2025"); c("DateDiff(Date(2024, 2, 28), Date(2024, 3, 1))", "2"); c("DateDiff(Date(2024, 12, 31), Date(2025, 1, 1), \"months\")", "1"); c("EOMonth(Date(2024, 2, 1), 0)", "29/02/2024"); c("Value(\"1.234,56\")", "1234,56");
        c("ADDDAYS(3, Date(2025, 1, 30))", "02/02/2025"); c("SUBTRACTMONTHS(1, Date(2025, 3, 31))", "28/02/2025"); c("DIFFINDAYS(Date(2025, 1, 1), Date(2025, 1, 31))", "30"); c("TRIMLEFT(\"ABC123\", 3) & TRIMRIGHT(\"ABC123\", 3)", "123ABC"); c("CONCAT(\"a\", 1)", "a1"); c("IfError(Error(\"x\"), \"pego\")", "pego"); c("Decimal(\"1,5\") + Float(2)", "3,5"); c("IsUTCToday(UTCNow())", "true");
        c("Mid(\"abcdef\", 2, 3)", "bcd"); c("Find(\"ã\", \"maçã\")", "4"); c("Substitute(\"a-b-c\", \"-\", \"+\", 2)", "a-b+c"); c("Proper(\"joão da silva\")", "João Da Silva"); c("Trim(\"  a   b \")", "a b"); c("IsMatch(\"a@b.co\", Match.Email)", "true"); c("IsMatch(\"abc1\", \"[a-z]+\")", "false"); c("Concat(MatchAll(\"a1b22\", \"\\d+\"), FullMatch, \"|\")", "1|22"); c("Last(Split(\"a,b\", \",\")).Value", "b");
        c("Sum([1, 2, 3], Value * 2)", "12"); c("Max(3, 9, 4)", "9"); c("CountRows(Filter(Sequence(10), Mod(Value, 2) = 0))", "5"); c("Concat(Sort([3, 1, 2], Value, SortOrder.Descending), Value)", "321"); c("LookUp(Table({n: \"a\", v: 1}, {n: \"b\", v: 2}), n = \"b\", v)", "2"); c("Concat(Filter([1, 2] As p, CountRows(Filter([2, 3] As q, q.Value = p.Value)) > 0), Value)", "2"); c("With({x: 3}, x * x)", "9"); c("First(GroupBy(Table({c: \"a\", v: 1}, {c: \"a\", v: 5}), \"c\", \"g\")).g.v", "1, 5"); c("Sum(AddColumns([1, 2], \"d\", Value * 10), d)", "30"); c("\"B\" in [\"a\", \"b\"]", "true"); c("\"b\" exactin \"ABC\"", "false"); c("ParseJSON(\"{\"\"a\"\":{\"\"b\"\":[1,2]}}\").a.b", "1, 2"); c("Patch({a: 1, b: 2}, {b: 3}).b", "3"); c("ColorFade(Color.Black, 50%)", "#7f7f7f"); c("RGBA(255, 0, 0, 0.5)", "#ff000080"); c("Concat(ForAll([1, 2], Value + 1), Value, \";\")", "2;3");
        for e in ["Foo(1)", "x + 1", "1 / 0", "{a: 1}.b", "Value(\"abc\")", "Index([1], 5)"] { assert!(avaliar(e, &mut Puro).is_err(), "{e}") }
        assert!(com_prazo(0, || avaliar("CountRows(Filter(Sequence(50000), CountRows(Sequence(50)) = 1))", &mut Puro)).is_err());
    }
}
