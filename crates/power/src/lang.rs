//! Leitor de expressões comum: DAX (bi), Power Fx (apps, dados, agentes) e WDL (fluxos). Só gera árvore; nada é executado aqui.
use anyhow::{bail, Result};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lang { Dax, Fx, Wdl }
#[derive(Clone, Debug, PartialEq)]
pub enum Ast {
    Num(f64), Str(String), Id(String),
    /// DAX: Tabela[coluna] ou [medida]
    Col(Option<String>, String),
    Member(Box<Ast>, String), Index(Box<Ast>, Box<Ast>), Call(String, Vec<Ast>),
    Bin(&'static str, Box<Ast>, Box<Ast>), Un(&'static str, Box<Ast>),
    Rec(Vec<(String, Ast)>), List(Vec<Ast>), Chain(Vec<Ast>), Var(Vec<(String, Ast)>, Box<Ast>), Interp(Vec<Ast>),
}
#[derive(Clone, Debug, PartialEq)]
enum T { Num(f64), Dec(String), Str(String), Id(String), QId(String), Br(String), Op(&'static str), Interp(Vec<Ast>), End }

const OPS: &[&str] = &["&&", "||", "<>", "<=", ">=", "==", "!=", "?[", "?.", "+", "-", "*", "/", "^", "&", "=", "<", ">", "(", ")", ",", ";", "{", "}", "[", "]", ".", ":", "!", "%", "@"];

fn lex(src: &str, lang: Lang) -> Result<Vec<(T, usize)>> {
    let c: Vec<char> = src.chars().collect();
    let (mut i, mut out) = (0, vec![]);
    let quoted = |i: &mut usize, q: char| -> Result<String> {
        let st = *i; *i += 1; let mut s = String::new();
        loop { match c.get(*i) {
            None => bail!("texto sem fechar a partir da posição {}", st + 1),
            Some(&x) if x == q => { if c.get(*i + 1) == Some(&q) { s.push(q); *i += 2 } else { *i += 1; return Ok(s) } }
            Some(&x) => { s.push(x); *i += 1 }
        } }
    };
    'a: while i < c.len() {
        let (ch, nx, at) = (c[i], c.get(i + 1).copied().unwrap_or(' '), i);
        if ch.is_whitespace() { i += 1; continue }
        if lang != Lang::Wdl && ((ch == '/' && nx == '/') || (lang == Lang::Dax && ch == '-' && nx == '-')) { while i < c.len() && c[i] != '\n' { i += 1 } continue }
        if ch == '/' && nx == '*' { i += 2; while i < c.len() && !(c[i] == '*' && c.get(i + 1) == Some(&'/')) { i += 1 } i += 2; continue }
        if ch.is_ascii_digit() || (ch == '.' && nx.is_ascii_digit()) {
            let st = i; while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.') { i += 1 }
            if i < c.len() && (c[i] == 'e' || c[i] == 'E') && c.get(i + 1).is_some_and(|x| x.is_ascii_digit() || *x == '-' || *x == '+') { i += 2; while i < c.len() && c[i].is_ascii_digit() { i += 1 } }
            let s: String = c[st..i].iter().collect();
            if lang == Lang::Wdl && s.contains('.') { out.push((T::Dec(s), at)); continue }
            out.push((T::Num(s.parse().map_err(|_| anyhow::anyhow!("número inválido: {s}"))?), at)); continue
        }
        if ch == '"' { let s = quoted(&mut i, '"')?; out.push((T::Str(s), at)); continue }
        if ch == '\'' { let s = quoted(&mut i, '\'')?; out.push((if lang == Lang::Wdl { T::Str(s) } else { T::QId(s) }, at)); continue }
        if ch == '$' && nx == '"' && lang == Lang::Fx {
            i += 2; let (mut parts, mut s) = (vec![], String::new());
            loop { match c.get(i) {
                None => bail!("texto interpolado sem fechar"),
                Some('"') if c.get(i + 1) == Some(&'"') => { s.push('"'); i += 2 }
                Some('"') => { i += 1; break }
                Some('{') if c.get(i + 1) == Some(&'{') => { s.push('{'); i += 2 }
                Some('}') if c.get(i + 1) == Some(&'}') => { s.push('}'); i += 2 }
                Some('{') => {
                    if !s.is_empty() { parts.push(Ast::Str(std::mem::take(&mut s))) }
                    let st = i + 1; let mut d = 1; i += 1; let mut q = false;
                    while i < c.len() && d > 0 { match c[i] { '"' => q = !q, '{' if !q => d += 1, '}' if !q => d -= 1, _ => {} } i += 1 }
                    if d > 0 { bail!("faltou fechar '}}' na interpolação") }
                    parts.push(parse(&c[st..i - 1].iter().collect::<String>(), lang)?);
                }
                Some(&x) => { s.push(x); i += 1 }
            } }
            if !s.is_empty() { parts.push(Ast::Str(s)) }
            out.push((T::Interp(parts), at)); continue
        }
        if ch == '[' && lang == Lang::Dax {
            let mut s = String::new(); i += 1;
            loop { match c.get(i) { None => bail!("faltou fechar ']'"), Some(']') if c.get(i + 1) == Some(&']') => { s.push(']'); i += 2 } Some(']') => { i += 1; break } Some(&x) => { s.push(x); i += 1 } } }
            out.push((T::Br(s), at)); continue
        }
        if ch.is_alphabetic() || ch == '_' {
            let st = i; while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') { i += 1 }
            // DAX: STDEV.P, PERCENTILE.INC
            while lang == Lang::Dax && c.get(i) == Some(&'.') && c.get(i + 1).is_some_and(|x| x.is_alphanumeric()) { i += 1; while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') { i += 1 } }
            out.push((T::Id(c[st..i].iter().collect()), at)); continue
        }
        for o in OPS { if c[i..].iter().take(o.len()).collect::<String>() == **o { out.push((T::Op(o), at)); i += o.len(); continue 'a } }
        bail!("caractere inesperado '{ch}' na posição {}", i + 1)
    }
    out.push((T::End, c.len())); Ok(out)
}
struct P { t: Vec<(T, usize)>, i: usize, lang: Lang, depth: usize }
impl P {
    fn pk(&self) -> &T { &self.t[self.i].0 }
    fn nx(&mut self) -> T { let t = self.t[self.i].0.clone(); if self.i + 1 < self.t.len() { self.i += 1 } t }
    fn is(&self, o: &str) -> bool { matches!(self.pk(), T::Op(x) if *x == o) }
    fn eat(&mut self, o: &str) -> bool { let r = self.is(o); if r { self.nx(); } r }
    fn need(&mut self, o: &str) -> Result<()> { if self.eat(o) { Ok(()) } else { bail!("esperava '{o}' na posição {}", self.t[self.i].1 + 1) } }
    fn kw(&self, k: &str) -> bool { matches!(self.pk(), T::Id(x) if x.eq_ignore_ascii_case(k)) }
    fn chain(&mut self) -> Result<Ast> {
        if self.lang != Lang::Fx { return self.expr(0) }
        let mut v = vec![];
        loop {
            while self.eat(";") {}
            if matches!(self.pk(), T::End) || self.is(")") || self.is(",") || self.is("}") { break }
            v.push(self.expr(0)?);
            if !self.is(";") { break }
        }
        Ok(match v.len() { 0 => Ast::Id("Blank".into()), 1 => v.remove(0), _ => Ast::Chain(v) })
    }
    fn binop(&self) -> Option<(&'static str, u8)> {
        Some(match self.pk() {
            T::Op("||") => ("||", 1), T::Op("&&") => ("&&", 2),
            T::Op("==") if self.lang == Lang::Dax => ("==", 4), T::Op("=") | T::Op("==") => ("=", 4), T::Op("<>") | T::Op("!=") => ("<>", 4),
            T::Op("<") => ("<", 4), T::Op(">") => (">", 4), T::Op("<=") => ("<=", 4), T::Op(">=") => (">=", 4),
            T::Op("&") => ("&", 5), T::Op("+") => ("+", 6), T::Op("-") => ("-", 6), T::Op("*") => ("*", 7), T::Op("/") => ("/", 7), T::Op("^") => ("^", 9),
            T::Id(x) if self.lang != Lang::Wdl => match (x.to_ascii_lowercase().as_str(), self.lang) { ("in", _) => ("in", 4), ("exactin", Lang::Fx) => ("exactin", 4), ("as", Lang::Fx) => ("as", 10), ("or", Lang::Fx) => ("||", 1), ("and", Lang::Fx) => ("&&", 2), _ => return None },
            _ => return None,
        })
    }
    fn expr(&mut self, min: u8) -> Result<Ast> {
        self.depth += 1; if self.depth > 120 { bail!("expressão aninhada demais") }
        if self.lang == Lang::Dax && self.kw("VAR") {
            let mut vars = vec![];
            while self.kw("VAR") { self.nx(); let T::Id(n) = self.nx() else { bail!("nome de variável esperado depois de VAR") }; self.need("=")?; vars.push((n, self.expr(0)?)) }
            if !self.kw("RETURN") { bail!("faltou RETURN depois das variáveis") }
            self.nx(); let r = self.expr(0)?; self.depth -= 1; return Ok(Ast::Var(vars, Box::new(r)))
        }
        let mut l = self.unary()?;
        while let Some((o, p)) = self.binop() { if p < min { break } self.nx(); let r = self.expr(p + 1)?; l = Ast::Bin(o, Box::new(l), Box::new(r)) }
        self.depth -= 1; Ok(l)
    }
    fn unary(&mut self) -> Result<Ast> {
        if self.eat("-") { return Ok(Ast::Un("-", Box::new(self.expr(8)?))) }
        if self.eat("+") { return self.expr(8) }
        if self.eat("!") { return Ok(Ast::Un("!", Box::new(self.expr(8)?))) }
        if self.lang != Lang::Wdl && self.kw("not") && !matches!(self.t.get(self.i + 1), Some((T::Op("("), _))) { self.nx(); return Ok(Ast::Un("!", Box::new(self.expr(if self.lang == Lang::Dax { 4 } else { 8 })?))) }
        let mut e = self.prim()?;
        loop {
            if self.lang != Lang::Dax && (self.is(".") || self.is("?.")) { self.nx(); match self.nx() { T::Id(n) | T::QId(n) => e = Ast::Member(Box::new(e), n), _ => bail!("nome esperado depois de '.'") } }
            else if self.lang == Lang::Fx && self.is("[") && matches!(self.t.get(self.i + 1), Some((T::Op("@"), _))) { self.nx(); self.nx(); let (T::Id(n) | T::QId(n)) = self.nx() else { bail!("nome esperado em [@...]") }; self.need("]")?; e = Ast::Member(Box::new(e), n) }
            else if self.lang == Lang::Wdl && (self.is("[") || self.is("?[")) { self.nx(); let k = self.expr(0)?; self.need("]")?; e = Ast::Index(Box::new(e), Box::new(k)) }
            else if self.lang == Lang::Fx && self.is("%") { self.nx(); e = Ast::Bin("/", Box::new(e), Box::new(Ast::Num(100.0))) }
            else { return Ok(e) }
        }
    }
    fn args(&mut self, close: &str) -> Result<Vec<Ast>> {
        let mut v = vec![];
        if self.eat(close) { return Ok(v) }
        loop {
            if self.is(",") || self.is(close) || (self.lang == Lang::Dax && self.is(";")) { v.push(Ast::Id("Blank".into())) } else { v.push(self.chain()?) }
            if self.eat(close) { return Ok(v) }
            // DAX em português separa argumentos com ';'
            if !(self.lang == Lang::Dax && self.eat(";")) { self.need(",")? }
        }
    }
    fn prim(&mut self) -> Result<Ast> {
        let at = self.t[self.i].1 + 1;
        Ok(match self.nx() {
            T::Num(n) => Ast::Num(n), T::Dec(s) => Ast::Call("decimal".into(), vec![Ast::Str(s)]), T::Str(s) => Ast::Str(s), T::Interp(p) => Ast::Interp(p), T::Br(c) => Ast::Col(None, c),
            T::QId(t) => if let (Lang::Dax, T::Br(_)) = (self.lang, self.pk()) { let T::Br(c) = self.nx() else { unreachable!() }; Ast::Col(Some(t), c) } else { Ast::Id(t) },
            T::Id(n) => {
                if let (Lang::Dax, T::Br(_)) = (self.lang, self.pk()) { let T::Br(c) = self.nx() else { unreachable!() }; Ast::Col(Some(n), c) }
                else if self.eat("(") { Ast::Call(n, self.args(")")?) } else { Ast::Id(n) }
            }
            T::Op("(") => { let e = self.chain()?; if self.lang == Lang::Dax && (self.is(",") || self.is(";")) { let mut v = vec![e]; while self.eat(",") || self.eat(";") { v.push(self.expr(0)?) } self.need(")")?; return Ok(Ast::List(v)) } self.need(")")?; e }
            T::Op("{") if self.lang == Lang::Dax => Ast::List(self.args("}")?),
            T::Op("{") => { let mut v = vec![]; if !self.eat("}") { loop { let (T::Id(k) | T::QId(k) | T::Str(k)) = self.nx() else { bail!("nome de campo esperado no registro") }; self.need(":")?; v.push((k, self.expr(0)?)); if self.eat("}") { break } self.need(",")?; } } Ast::Rec(v) }
            T::Op("[") if self.lang == Lang::Fx => Ast::List(self.args("]")?),
            T::End => bail!("a expressão terminou antes do esperado"),
            t => bail!("não entendi {} na posição {at}", match t { T::Op(o) => format!("'{o}'"), x => format!("{x:?}") }),
        })
    }
}
pub fn parse(src: &str, lang: Lang) -> Result<Ast> {
    if src.len() > 20_000 { bail!("expressão grande demais") }
    let mut p = P { t: lex(src, lang)?, i: 0, lang, depth: 0 };
    let e = p.chain()?;
    if !matches!(p.pk(), T::End) { bail!("sobrou texto na posição {}", p.t[p.i].1 + 1) }
    Ok(e)
}

// ---------- DAX: consultas e funções do usuário ----------
/// Parâmetro de função: `nome : tipo subtipo modo`. `expr` calcula dentro da função; sem ele, o valor é calculado antes.
#[derive(Clone, Debug, PartialEq)]
pub struct ParDax { pub nome: String, pub tipo: String, pub sub: String, pub expr: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct FnDax { pub ps: Vec<ParDax>, pub corpo: Ast }
#[derive(Clone, Debug)]
pub struct DefDax { pub tipo: String, pub tabela: Option<String>, pub nome: String, pub ast: Option<Ast>, pub func: Option<FnDax>, pub texto: String, pub desc: String, pub pos: (usize, usize) }
#[derive(Clone, Debug)]
pub struct AvalDax { pub ast: Ast, pub ordem: Vec<(Ast, bool)>, pub de: Vec<Ast> }
#[derive(Clone, Debug, Default)]
pub struct ConsultaDax { pub defs: Vec<DefDax>, pub avals: Vec<AvalDax> }
impl P {
    fn funcao(&mut self) -> Result<FnDax> {
        const TIPOS: &[&str] = &["ANYVAL", "SCALAR", "TABLE", "ANYREF", "CALENDARREF", "COLUMNREF", "MEASUREREF", "TABLEREF"]; const SUBS: &[&str] = &["VARIANT", "INT64", "DECIMAL", "DOUBLE", "STRING", "DATETIME", "BOOLEAN", "NUMERIC"];
        self.need("(")?; let mut ps: Vec<ParDax> = vec![];
        while !self.eat(")") {
            if !ps.is_empty() { self.need(",")? }
            let T::Id(nome) = self.nx() else { bail!("esperava o nome de um parâmetro na posição {}", self.t[self.i.saturating_sub(1)].1 + 1) }; if ps.iter().any(|x| x.nome.eq_ignore_ascii_case(&nome)) { bail!("parâmetro repetido: {nome}") }
            let (mut tipo, mut sub, mut modo) = (String::new(), String::new(), None);
            if self.eat(":") { while let T::Id(x) = self.pk().clone() { let at = self.t[self.i].1 + 1; self.nx(); let u = x.to_uppercase(); if TIPOS.contains(&&*u) { tipo = u } else if SUBS.contains(&&*u) { sub = u } else if u == "VAL" || u == "EXPR" { modo = Some(u == "EXPR") } else { bail!("tipo de parâmetro desconhecido '{x}' na posição {at}") } } }
            if tipo.is_empty() { tipo = if sub.is_empty() { "ANYVAL" } else { "SCALAR" }.into() } if !sub.is_empty() && tipo != "SCALAR" { bail!("só o tipo SCALAR aceita subtipo ({nome})") }
            let refe = tipo.ends_with("REF"); if refe && modo == Some(false) { bail!("o parâmetro '{nome}' é uma referência e só aceita EXPR") }
            ps.push(ParDax { nome, tipo, sub, expr: modo.unwrap_or(refe) });
        }
        self.need("=")?; self.need(">")?; Ok(FnDax { ps, corpo: self.expr(0)? })
    }
    fn fecha(&self) -> Result<()> { if !matches!(self.pk(), T::End) { bail!("sobrou texto na posição {}", self.t[self.i].1 + 1) } Ok(()) }
}
pub fn funcao_dax(src: &str) -> Result<FnDax> { let mut p = P { t: lex(src, Lang::Dax)?, i: 0, lang: Lang::Dax, depth: 0 }; let f = p.funcao()?; p.fecha()?; Ok(f) }
/// Comentários `///` logo acima da posição.
fn descricao(c: &[char], at: usize) -> String {
    let s: String = c[..at].iter().collect(); let mut l: Vec<&str> = s.lines().collect(); if !s.ends_with('\n') && l.last().is_some_and(|x| !x.trim_start().starts_with("///")) { l.pop(); }
    let mut o: Vec<&str> = l.iter().rev().map(|x| x.trim()).skip_while(|x| x.is_empty()).take_while(|x| x.starts_with("///")).map(|x| x[3..].trim()).collect(); o.reverse(); o.join("\n")
}
pub fn consulta_dax(src: &str) -> Result<ConsultaDax> {
    if src.len() > 400_000 { bail!("consulta grande demais") }
    let c: Vec<char> = src.chars().collect(); let mut p = P { t: lex(src, Lang::Dax)?, i: 0, lang: Lang::Dax, depth: 0 }; let mut q = ConsultaDax::default();
    if !p.kw("DEFINE") && !p.kw("EVALUATE") { let ast = p.expr(0)?; p.fecha()?; q.avals.push(AvalDax { ast, ordem: vec![], de: vec![] }); return Ok(q) }
    while !matches!(p.pk(), T::End) {
        let ini = p.t[p.i].1; let T::Id(k) = p.nx() else { bail!("esperava DEFINE ou EVALUATE na posição {}", ini + 1) };
        match k.to_uppercase().as_str() {
            "DEFINE" => loop {
                let at = p.t[p.i].1; let T::Id(k) = p.pk().clone() else { break }; let tipo = k.to_uppercase(); if !["MEASURE", "VAR", "TABLE", "COLUMN", "FUNCTION"].contains(&&*tipo) { break } p.nx();
                let campo = tipo == "MEASURE" || tipo == "COLUMN"; let mut tabela = None;
                let nome = match p.nx() { T::Br(n) if campo => n, T::Id(n) | T::QId(n) => if campo { tabela = Some(n); let T::Br(c) = p.nx() else { bail!("esperava Tabela[Nome] depois de {tipo}, na posição {}", at + 1) }; c } else { n }, _ => bail!("esperava um nome depois de {tipo}, na posição {}", at + 1) };
                p.need("=")?; let a = p.t[p.i].1; p.depth = 0; let (mut ast, mut func) = (None, None); if tipo == "FUNCTION" { func = Some(p.funcao()?) } else { ast = Some(p.expr(0)?) }
                let b = p.t[p.i].1; q.defs.push(DefDax { tipo, tabela, nome, ast, func, texto: corta_fim(&c[a..b]), desc: descricao(&c, at), pos: (at, b) });
            },
            "EVALUATE" => {
                p.depth = 0; let ast = p.expr(0)?; let (mut ordem, mut de) = (vec![], vec![]);
                if p.kw("ORDER") { p.nx(); if !p.kw("BY") { bail!("faltou BY depois de ORDER, na posição {}", p.t[p.i].1 + 1) } p.nx(); loop { let x = p.expr(0)?; let d = p.kw("DESC"); if d || p.kw("ASC") { p.nx(); } ordem.push((x, d)); if !p.eat(",") { break } } }
                if p.kw("START") { p.nx(); if !p.kw("AT") { bail!("faltou AT depois de START, na posição {}", p.t[p.i].1 + 1) } p.nx(); if ordem.is_empty() { bail!("START AT precisa de ORDER BY") } loop { de.push(p.expr(0)?); if !p.eat(",") { break } } }
                q.avals.push(AvalDax { ast, ordem, de });
            }
            _ => bail!("esperava DEFINE ou EVALUATE na posição {}", ini + 1),
        }
    }
    Ok(q)
}
/// Tira do fim espaços e comentários que pertencem à próxima definição.
fn corta_fim(c: &[char]) -> String { let s: String = c.iter().collect(); let mut l: Vec<&str> = s.trim_end().lines().collect(); while l.len() > 1 && l.last().is_some_and(|x| { let x = x.trim(); x.is_empty() || x.starts_with("//") || x.starts_with("--") }) { l.pop(); } l.join("\n").trim_end().to_owned() }
#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn precedencia() {
        let p = |s, l| format!("{:?}", parse(s, l).unwrap());
        assert_eq!(p("1+2*3", Lang::Dax), p("1+(2*3)", Lang::Dax)); assert_eq!(p("a - b - c", Lang::Fx), p("(a - b) - c", Lang::Fx));
        assert_eq!(p("SUM(A[b];1)", Lang::Dax), p("SUM('A'[b], 1)", Lang::Dax)); assert_eq!(p("a && b || c", Lang::Fx), p("(a And b) Or c", Lang::Fx));
        assert!(parse("VAR x = 1 RETURN x + 1", Lang::Dax).is_ok()); assert!(parse("Set(x, 1); Navigate(T2)", Lang::Fx).is_ok()); assert!(parse("$\"oi {nome & \"}\"}\"", Lang::Fx).is_ok());
        assert!(parse("body('x')?['a'][0]", Lang::Wdl).is_ok()); assert!(parse(&"(".repeat(5000), Lang::Fx).is_err()); assert!(parse(&"-".repeat(5000), Lang::Fx).is_err()); assert!(parse("1 2", Lang::Dax).is_err());
    }
}
