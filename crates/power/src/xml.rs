//! XML em memória: ler, escrever, mudar e consultar com XPath 1.0. Não abre entidade externa nem segue DTD.
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Map, Value};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tipo { Raiz, Elem, Texto, Cdata, Coment, Instr }
#[derive(Clone, Debug)]
pub struct No { pub pai: usize, pub tipo: Tipo, pub nome: String, pub attrs: Vec<(String, String)>, pub texto: String, pub filhos: Vec<usize> }
#[derive(Clone, Debug)]
pub struct Doc { pub nos: Vec<No> }

pub fn esc(s: &str) -> String { let mut o = String::with_capacity(s.len()); for c in s.chars() { match c { '&' => o += "&amp;", '<' => o += "&lt;", '>' => o += "&gt;", '"' => o += "&quot;", '\'' => o += "&apos;", c => o.push(c) } } o }
/// Texto dentro de um elemento: aspas não precisam de escape.
fn esc_t(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") }
fn esc_a(s: &str) -> String { esc_t(s).replace('"', "&quot;").replace('\n', "&#10;") }
pub fn desc(s: &str) -> Result<String> {
    if !s.contains('&') { return Ok(s.into()) } let mut o = String::with_capacity(s.len()); let mut r = s;
    while let Some(i) = r.find('&') { o += &r[..i]; let z = r[i..].find(';').filter(|z| *z < 12).ok_or_else(|| anyhow!("'&' solto no XML"))?; let e = &r[i + 1..i + z]; let so; let t = match e { "amp" => "&", "lt" => "<", "gt" => ">", "quot" => "\"", "apos" => "'", _ => { let n = e.strip_prefix("#x").or(e.strip_prefix("#X")).map(|h| u32::from_str_radix(h, 16)).or_else(|| e.strip_prefix('#').map(str::parse)).and_then(|n| n.ok()).and_then(char::from_u32).ok_or_else(|| anyhow!("entidade desconhecida no XML: &{e};"))?; so = n.to_string(); so.as_str() } }; o += t; r = &r[i + z + 1..] } o += r; Ok(o)
}
fn nome_ok(s: &str) -> bool { s.starts_with(|c: char| c.is_alphabetic() || c == '_' || c == ':') && s.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':')) }

impl Doc {
    pub fn novo() -> Doc { Doc { nos: vec![No { pai: 0, tipo: Tipo::Raiz, nome: String::new(), attrs: vec![], texto: String::new(), filhos: vec![] }] } }
    pub fn poe(&mut self, pai: usize, tipo: Tipo, nome: &str, texto: &str) -> usize { let i = self.nos.len(); self.nos.push(No { pai, tipo, nome: nome.into(), attrs: vec![], texto: texto.into(), filhos: vec![] }); self.nos[pai].filhos.push(i); i }
    pub fn ler(s: &str) -> Result<Doc> {
        let s = s.trim_start_matches('\u{feff}'); let mut d = Doc::novo(); let mut at = 0; let mut fundo = 0; let mut r = s; let onde = |r: &str| s[..s.len() - r.len()].matches('\n').count() + 1;
        while !r.is_empty() {
            let Some(i) = r.find('<') else { if at != 0 { bail!("XML incompleto: faltou fechar <{}>", d.nos[at].nome) } if !r.trim().is_empty() { bail!("texto fora do elemento principal (linha {})", onde(r)) } break };
            if i > 0 { let t = &r[..i]; if at == 0 { if !t.trim().is_empty() { bail!("texto fora do elemento principal (linha {})", onde(r)) } } else { d.poe(at, Tipo::Texto, "", &desc(t)?); } r = &r[i..]; }
            let ate = |f: &str, de: usize| r[de..].find(f).map(|k| k + de).ok_or_else(|| anyhow!("XML incompleto na linha {}", onde(r)));
            if r.starts_with("<!--") { let z = ate("-->", 4)?; d.poe(at, Tipo::Coment, "", &r[4..z]); r = &r[z + 3..]; continue }
            if r.starts_with("<![CDATA[") { let z = ate("]]>", 9)?; if at == 0 { bail!("CDATA fora do elemento principal") } d.poe(at, Tipo::Cdata, "", &r[9..z]); r = &r[z + 3..]; continue }
            if r.starts_with("<?") { let z = ate("?>", 2)?; let (n, t) = r[2..z].split_once(char::is_whitespace).unwrap_or((&r[2..z], "")); d.poe(at, Tipo::Instr, n, t.trim()); r = &r[z + 2..]; continue }
            if r.starts_with("<!") { let z = ate(">", 2)?; if r[..z].contains('[') { bail!("XML com DTD interno não é aceito") } r = &r[z + 1..]; continue }
            if let Some(x) = r.strip_prefix("</") { let z = x.find('>').ok_or_else(|| anyhow!("XML incompleto na linha {}", onde(r)))?; let n = x[..z].trim(); if at == 0 || d.nos[at].nome != n { bail!("</{n}> não combina com a abertura (linha {})", onde(r)) } at = d.nos[at].pai; fundo -= 1; r = &x[z + 1..]; continue }
            // abertura: o fim é o primeiro '>' fora de aspas
            let mut asp = None; let mut z = None; for (k, c) in r.char_indices().skip(1) { match (asp, c) { (None, '"' | '\'') => asp = Some(c), (Some(a), c) if a == c => asp = None, (None, '>') => { z = Some(k); break } _ => {} } } let z = z.ok_or_else(|| anyhow!("XML incompleto na linha {}", onde(r)))?; let mut m = &r[1..z]; let so = m.ends_with('/'); if so { m = &m[..m.len() - 1] }
            let k = m.find(char::is_whitespace).unwrap_or(m.len()); let n = &m[..k]; if !nome_ok(n) { bail!("nome de elemento inválido: '{n}' (linha {})", onde(r)) } if at == 0 && d.nos[0].filhos.iter().any(|f| d.nos[*f].tipo == Tipo::Elem) { bail!("o XML tem mais de um elemento principal (linha {})", onde(r)) } let e = d.poe(at, Tipo::Elem, n, ""); let mut q = m[k..].trim_start();
            while !q.is_empty() { let i = q.find('=').ok_or_else(|| anyhow!("atributo sem valor na linha {}", onde(r)))?; let n = q[..i].trim(); let v = q[i + 1..].trim_start(); let a = v.chars().next().filter(|c| matches!(c, '"' | '\'')).ok_or_else(|| anyhow!("atributo sem aspas na linha {}", onde(r)))?; let f = v[1..].find(a).ok_or_else(|| anyhow!("atributo sem fim na linha {}", onde(r)))?; if !nome_ok(n) { bail!("atributo inválido: '{n}'") } if d.nos[e].attrs.iter().any(|x| x.0 == n) { bail!("atributo repetido: '{n}'") } d.nos[e].attrs.push((n.into(), desc(&v[1..f + 1])?)); q = v[f + 2..].trim_start() }
            r = &r[z + 1..]; if !so { at = e; fundo += 1; if fundo > 500 { bail!("XML com níveis demais") } }
        }
        if at != 0 { bail!("XML incompleto: faltou fechar <{}>", d.nos[at].nome) } if d.raiz().is_none() { bail!("não é um XML: falta o elemento principal") } Ok(d)
    }
    pub fn raiz(&self) -> Option<usize> { self.nos[0].filhos.iter().copied().find(|f| self.nos[*f].tipo == Tipo::Elem) }
    pub fn texto(&self, i: usize) -> String { match self.nos[i].tipo { Tipo::Texto | Tipo::Cdata | Tipo::Coment | Tipo::Instr => self.nos[i].texto.clone(), _ => { let mut o = String::new(); self.junta(i, &mut o); o } } }
    fn junta(&self, i: usize, o: &mut String) { for f in &self.nos[i].filhos { match self.nos[*f].tipo { Tipo::Texto | Tipo::Cdata => *o += &self.nos[*f].texto, Tipo::Elem => self.junta(*f, o), _ => {} } } }
    pub fn poe_texto(&mut self, i: usize, t: &str) { self.nos[i].filhos.clear(); if !t.is_empty() { self.poe(i, Tipo::Texto, "", t); } }
    pub fn tira(&mut self, i: usize) { let p = self.nos[i].pai; self.nos[p].filhos.retain(|f| *f != i) }
    /// Copia um elemento de outro documento para dentro de `pai`.
    pub fn enxerta(&mut self, pai: usize, de: &Doc, i: usize) -> usize { let n = de.nos[i].clone(); let k = self.poe(pai, n.tipo, &n.nome, &n.texto); self.nos[k].attrs = n.attrs; for f in n.filhos { self.enxerta(k, de, f); } k }
    /// Com `recuo`, cada elemento vai para a sua linha; quem tem texto fica como está.
    pub fn escreve(&self, i: usize, recuo: Option<usize>) -> String { let mut o = String::new(); if i == 0 { for f in &self.nos[0].filhos { self.esc(*f, recuo, 0, &mut o); if recuo.is_some() { o.push('\n') } } if o.ends_with('\n') { o.pop(); } } else { self.esc(i, recuo, 0, &mut o) } o }
    fn esc(&self, i: usize, r: Option<usize>, n: usize, o: &mut String) {
        let x = &self.nos[i]; match x.tipo { Tipo::Texto => *o += &esc_t(&x.texto), Tipo::Cdata => { *o += "<![CDATA["; *o += &x.texto.replace("]]>", "]]]]><![CDATA[>"); *o += "]]>" } Tipo::Coment => { *o += "<!--"; *o += &x.texto; *o += "-->" } Tipo::Instr => { *o += "<?"; *o += &x.nome; if !x.texto.is_empty() { o.push(' '); *o += &x.texto } *o += "?>" } Tipo::Raiz => {}
            Tipo::Elem => { o.push('<'); *o += &x.nome; for (k, v) in &x.attrs { o.push(' '); *o += k; *o += "=\""; *o += &esc_a(v); o.push('"') } let fs: Vec<usize> = if r.is_some() && x.filhos.iter().all(|f| self.nos[*f].tipo != Tipo::Texto || self.nos[*f].texto.trim().is_empty()) && x.filhos.iter().any(|f| self.nos[*f].tipo == Tipo::Elem) { x.filhos.iter().copied().filter(|f| self.nos[*f].tipo != Tipo::Texto).collect() } else { x.filhos.clone() }; if fs.is_empty() { *o += " />"; return } o.push('>'); let quebra = r.is_some() && fs.iter().all(|f| self.nos[*f].tipo != Tipo::Texto && self.nos[*f].tipo != Tipo::Cdata); for f in &fs { if quebra { o.push('\n'); *o += &" ".repeat(r.unwrap_or(0) * (n + 1)) } self.esc(*f, r, n + 1, o) } if quebra { o.push('\n'); *o += &" ".repeat(r.unwrap_or(0) * n) } *o += "</"; *o += &x.nome; o.push('>') } }
    }
    fn espaco(&self, mut i: usize, pre: &str) -> String { let k = if pre.is_empty() { "xmlns".to_owned() } else { format!("xmlns:{pre}") }; loop { if let Some(a) = self.nos[i].attrs.iter().find(|a| a.0 == k) { return a.1.clone() } if i == 0 { return String::new() } i = self.nos[i].pai } }
    /// Objeto do jeito do Power Automate: atributos com @, texto em #text, repetidos viram lista.
    pub fn json(&self) -> Value { let mut m = Map::new(); for f in &self.nos[0].filhos { let n = &self.nos[*f]; if n.tipo == Tipo::Instr && n.nome == "xml" { let mut q = Map::new(); for p in n.texto.split_whitespace() { if let Some((k, v)) = p.split_once('=') { q.insert(format!("@{k}"), json!(v.trim_matches(['"', '\'']))); } } m.insert("?xml".into(), Value::Object(q)); } else if n.tipo == Tipo::Elem { m.insert(n.nome.clone(), self.js(*f)); } } Value::Object(m) }
    fn js(&self, i: usize) -> Value { let n = &self.nos[i]; let el: Vec<usize> = n.filhos.iter().copied().filter(|f| self.nos[*f].tipo == Tipo::Elem).collect(); let t: String = n.filhos.iter().filter(|f| matches!(self.nos[**f].tipo, Tipo::Texto | Tipo::Cdata)).map(|f| self.nos[*f].texto.as_str()).collect(); if el.is_empty() && n.attrs.is_empty() { return if n.filhos.is_empty() { Value::Null } else { json!(t) } } let mut m = Map::new(); for (k, v) in &n.attrs { m.insert(format!("@{k}"), json!(v)); } for f in el { let (k, v) = (self.nos[f].nome.clone(), self.js(f)); match m.get_mut(&k) { Some(Value::Array(l)) => l.push(v), Some(x) => { let a = x.take(); *x = json!([a, v]) } None => { m.insert(k, v); } } } if !t.trim().is_empty() { m.insert("#text".into(), json!(t)); } Value::Object(m) }
    pub fn de_json(v: &Value) -> Result<Doc> {
        let m = v.as_object().ok_or_else(|| anyhow!("xml: era esperado um objeto com um elemento principal"))?; let mut d = Doc::novo(); if let Some(x) = m.get("?xml") { let t = x.as_object().into_iter().flatten().map(|(k, v)| format!("{}=\"{}\"", k.trim_start_matches('@'), v.as_str().unwrap_or(""))).collect::<Vec<_>>().join(" "); d.poe(0, Tipo::Instr, "xml", &t); } let l: Vec<_> = m.iter().filter(|(k, _)| *k != "?xml").collect(); if l.len() != 1 || l[0].1.is_array() { bail!("xml: o objeto precisa ter um elemento principal só") }
        fn t(v: &Value) -> String { match v { Value::String(s) => s.clone(), Value::Null => String::new(), v => v.to_string() } }
        fn anda(d: &mut Doc, pai: usize, k: &str, v: &Value, n: usize) -> Result<()> { if !nome_ok(k) { bail!("xml: '{k}' não serve para nome de elemento") } if n > 200 { bail!("xml: níveis demais") } if let Value::Array(l) = v { for x in l { anda(d, pai, k, x, n + 1)? } return Ok(()) } let e = d.poe(pai, Tipo::Elem, k, ""); match v { Value::Object(m) => for (k, x) in m { if let Some(a) = k.strip_prefix('@') { if !nome_ok(a) { bail!("xml: atributo inválido '{a}'") } d.nos[e].attrs.push((a.into(), t(x))) } else if k == "#text" { d.poe(e, Tipo::Texto, "", &t(x)); } else if k == "#cdata-section" { d.poe(e, Tipo::Cdata, "", &t(x)); } else { anda(d, e, k, x, n + 1)? } }, v => { let x = t(v); if !x.is_empty() { d.poe(e, Tipo::Texto, "", &x); } } } Ok(()) }
        anda(&mut d, 0, l[0].0, l[0].1, 0)?; Ok(d)
    }
}

// ---------- XPath ----------
/// Um nó, ou um atributo dele.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct R(pub usize, pub Option<usize>);
#[derive(Clone, Debug)]
pub enum Xp { Nos(Vec<R>), Num(f64), Txt(String), Bool(bool) }
#[derive(Clone, PartialEq, Debug)]
enum Tk { Nome(String), Txt(String), Num(f64), S(&'static str) }
#[derive(Debug)]
enum Ex { Op(&'static str, Box<Ex>, Box<Ex>), Neg(Box<Ex>), Txt(String), Num(f64), Fn(String, Vec<Ex>), Cam(Option<Box<Ex>>, bool, Vec<Passo>), Filtro(Box<Ex>, Vec<Ex>) }
#[derive(Debug)]
struct Passo { eixo: String, teste: String, preds: Vec<Ex> }
const EIXOS: &[&str] = &["child", "descendant", "descendant-or-self", "self", "parent", "ancestor", "ancestor-or-self", "following-sibling", "preceding-sibling", "attribute"];
fn lex(s: &str) -> Result<Vec<Tk>> {
    let c: Vec<char> = s.chars().collect(); let mut o: Vec<Tk> = vec![]; let mut i = 0; const D: [&str; 5] = ["//", "::", "..", "!=", "<="]; const U: &str = "/()[]@,|+-=<>.*$";
    while i < c.len() { let x = c[i]; if x.is_whitespace() { i += 1; continue } if x == '"' || x == '\'' { let z = (i + 1..c.len()).find(|k| c[*k] == x).ok_or_else(|| anyhow!("XPath: texto sem fechar aspas"))?; o.push(Tk::Txt(c[i + 1..z].iter().collect())); i = z + 1; continue }
        if x.is_ascii_digit() || x == '.' && c.get(i + 1).is_some_and(|d| d.is_ascii_digit()) { let mut z = i; while z < c.len() && (c[z].is_ascii_digit() || c[z] == '.') { z += 1 } let t: String = c[i..z].iter().collect(); o.push(Tk::Num(t.parse().map_err(|_| anyhow!("XPath: número inválido '{t}'"))?)); i = z; continue }
        let par: String = c[i..(i + 2).min(c.len())].iter().collect(); if let Some(d) = D.iter().chain(&[">="]).find(|d| **d == par) { o.push(Tk::S(d)); i += 2; continue }
        let opera = o.last().is_some_and(|t| match t { Tk::S(s) => matches!(*s, ")" | "]" | "." | ".." | "nome*"), _ => true });
        if x == '*' { o.push(Tk::S(if opera { "*" } else { "nome*" })); i += 1; continue }
        if x.is_alphabetic() || x == '_' { let mut z = i; while z < c.len() && (c[z].is_alphanumeric() || matches!(c[z], '_' | '-' | '.') || c[z] == ':' && c.get(z + 1).is_some_and(|k| k.is_alphabetic() || *k == '_' || *k == '*') && c.get(z.wrapping_sub(1)) != Some(&':')) { z += 1 } let mut t: String = c[i..z].iter().collect(); if t.ends_with(':') && c.get(z) == Some(&'*') { t.push('*'); z += 1 } i = z; let k = ["and", "or", "div", "mod"].iter().find(|k| **k == t); match k { Some(k) if opera => o.push(Tk::S(k)), _ => o.push(Tk::Nome(t)) } continue }
        let k = U.find(x).ok_or_else(|| anyhow!("XPath: '{x}' não era esperado"))?; o.push(Tk::S(&U[k..k + 1])); i += 1 } Ok(o)
}
struct P { t: Vec<Tk>, i: usize, n: usize }
impl P {
    fn e(&self, s: &str) -> bool { self.t.get(self.i) == Some(&Tk::S(s_est(s))) }
    fn come(&mut self, s: &str) -> bool { let r = self.e(s); if r { self.i += 1 } r }
    fn quer(&mut self, s: &str) -> Result<()> { if self.come(s) { Ok(()) } else { bail!("XPath: faltou '{s}'") } }
    fn expr(&mut self, nivel: usize) -> Result<Ex> {
        const N: [&[&str]; 7] = [&["or"], &["and"], &["=", "!="], &["<", "<=", ">", ">="], &["+", "-"], &["*", "div", "mod"], &["|"]]; self.n += 1; if self.n > 5000 { bail!("XPath grande demais") }
        if nivel == 6 && self.come("-") { return Ok(Ex::Neg(Box::new(self.expr(6)?))) } if nivel == N.len() { return self.uniao() }
        let mut a = self.expr(nivel + 1)?; while let Some(o) = N[nivel].iter().find(|o| self.e(o)) { self.i += 1; let b = self.expr(nivel + 1)?; a = Ex::Op(o, Box::new(a), Box::new(b)) } Ok(a)
    }
    fn uniao(&mut self) -> Result<Ex> {
        let base = match self.t.get(self.i).cloned() { Some(Tk::Txt(s)) => { self.i += 1; Some(Ex::Txt(s)) } Some(Tk::Num(n)) => { self.i += 1; Some(Ex::Num(n)) } Some(Tk::S("(")) => { self.i += 1; let e = self.expr(0)?; self.quer(")")?; Some(e) }
            Some(Tk::Nome(f)) if self.t.get(self.i + 1) == Some(&Tk::S("(")) && !matches!(f.as_str(), "text" | "node" | "comment" | "processing-instruction") => { self.i += 2; let mut a = vec![]; while !self.e(")") { a.push(self.expr(0)?); if !self.come(",") { break } } self.quer(")")?; Some(Ex::Fn(f, a)) } _ => None };
        match base { Some(b) => { let mut b = b; let p = self.preds()?; if !p.is_empty() { b = Ex::Filtro(Box::new(b), p) } if self.e("/") || self.e("//") { let ps = self.passos(false)?; b = Ex::Cam(Some(Box::new(b)), false, ps) } Ok(b) } None => { let abs = self.e("/") || self.e("//"); let ps = self.passos(true)?; Ok(Ex::Cam(None, abs, ps)) } }
    }
    fn preds(&mut self) -> Result<Vec<Ex>> { let mut o = vec![]; while self.come("[") { o.push(self.expr(0)?); self.quer("]")? } Ok(o) }
    fn passos(&mut self, ini: bool) -> Result<Vec<Passo>> {
        let mut o = vec![]; let mut primeiro = ini; let dos = || Passo { eixo: "descendant-or-self".into(), teste: "node()".into(), preds: vec![] };
        loop { if self.come("//") { o.push(dos()) } else if self.come("/") { if primeiro && !matches!(self.t.get(self.i), Some(Tk::Nome(_) | Tk::S("@" | "." | ".." | "nome*"))) { return Ok(o) } } else if !primeiro { return Ok(o) } primeiro = false; o.push(self.passo()?) }
    }
    fn passo(&mut self) -> Result<Passo> {
        if self.come("..") { return Ok(Passo { eixo: "parent".into(), teste: "node()".into(), preds: vec![] }) } if self.come(".") { return Ok(Passo { eixo: "self".into(), teste: "node()".into(), preds: self.preds()? }) }
        let mut eixo = if self.come("@") { "attribute".to_owned() } else { "child".into() }; if let (Some(Tk::Nome(n)), Some(Tk::S("::"))) = (self.t.get(self.i), self.t.get(self.i + 1)) { if !EIXOS.contains(&n.as_str()) { bail!("XPath: eixo não aceito: {n}") } eixo = n.clone(); self.i += 2 }
        let teste = match self.t.get(self.i).cloned() { Some(Tk::S("nome*")) => { self.i += 1; "*".into() } Some(Tk::Nome(n)) => { self.i += 1; if self.come("(") { if let Some(Tk::Txt(_)) = self.t.get(self.i) { self.i += 1 } self.quer(")")?; n + "()" } else { n } } _ => bail!("XPath: caminho incompleto") }; Ok(Passo { eixo, teste, preds: self.preds()? })
    }
}
fn s_est(s: &str) -> &'static str { const T: &[&str] = &["/", "//", "::", "..", ".", "!=", "<=", ">=", "(", ")", "[", "]", "@", ",", "|", "+", "-", "=", "<", ">", "*", "nome*", "and", "or", "div", "mod"]; T.iter().find(|t| **t == s).copied().unwrap_or("?") }
struct Cx { r: R, pos: usize, de: usize }
impl Doc {
    pub fn valor(&self, r: R) -> String { match r.1 { Some(a) => self.nos[r.0].attrs[a].1.clone(), None => self.texto(r.0) } }
    pub fn xpath(&self, s: &str) -> Result<Xp> { let mut p = P { t: lex(s)?, i: 0, n: 0 }; if p.t.is_empty() { bail!("XPath vazio") } let e = p.expr(0)?; if p.i < p.t.len() { bail!("XPath: sobrou texto no fim") } self.ev(&e, &Cx { r: R(0, None), pos: 1, de: 1 }) }
    /// Só os nós, para as ações que mexem neles.
    pub fn acha(&self, s: &str) -> Result<Vec<R>> { match self.xpath(s)? { Xp::Nos(l) => Ok(l), _ => bail!("a consulta XPath precisa apontar para elementos") } }
    fn t(&self, x: &Xp) -> String { match x { Xp::Nos(l) => l.first().map(|r| self.valor(*r)).unwrap_or_default(), Xp::Num(n) => if n.is_nan() { "NaN".into() } else { n.to_string() }, Xp::Txt(s) => s.clone(), Xp::Bool(b) => b.to_string() } }
    fn n(&self, x: &Xp) -> f64 { match x { Xp::Num(n) => *n, Xp::Bool(b) => *b as u8 as f64, x => self.t(x).trim().parse().unwrap_or(f64::NAN) } }
    fn b(x: &Xp) -> bool { match x { Xp::Nos(l) => !l.is_empty(), Xp::Num(n) => *n != 0.0 && !n.is_nan(), Xp::Txt(s) => !s.is_empty(), Xp::Bool(b) => *b } }
    fn compara(&self, o: &str, a: &Xp, b: &Xp) -> bool {
        let num = |x: f64, y: f64| match o { "=" => x == y, "!=" => x != y, "<" => x < y, "<=" => x <= y, ">" => x > y, _ => x >= y };
        match (a, b) { (Xp::Nos(l), Xp::Nos(m)) => l.iter().any(|x| m.iter().any(|y| self.compara(o, &Xp::Txt(self.valor(*x)), &Xp::Txt(self.valor(*y))))), (Xp::Nos(l), Xp::Num(_) | Xp::Txt(_)) => l.iter().any(|x| self.compara(o, &Xp::Txt(self.valor(*x)), b)), (Xp::Num(_) | Xp::Txt(_), Xp::Nos(l)) => l.iter().any(|x| self.compara(o, a, &Xp::Txt(self.valor(*x)))), _ if !matches!(o, "=" | "!=") => num(self.n(a), self.n(b)), (Xp::Bool(_), _) | (_, Xp::Bool(_)) => (Self::b(a) == Self::b(b)) == (o == "="), (Xp::Num(_), _) | (_, Xp::Num(_)) => num(self.n(a), self.n(b)), _ => (self.t(a) == self.t(b)) == (o == "=") }
    }
    fn ordena(&self, l: &mut Vec<R>) { let mut o = vec![0usize; self.nos.len()]; let mut k = 0; let mut f = vec![0]; while let Some(i) = f.pop() { o[i] = k; k += 1; f.extend(self.nos[i].filhos.iter().rev()) } l.sort_by_key(|r| (o[r.0], r.1.map_or(0, |a| a + 1))); l.dedup() }
    fn eixo(&self, r: R, e: &str) -> Vec<R> {
        let v = |l: Vec<usize>| l.into_iter().map(|i| R(i, None)).collect::<Vec<_>>(); let desc = |i: usize| { let mut o = vec![]; let mut f: Vec<usize> = self.nos[i].filhos.iter().rev().copied().collect(); while let Some(i) = f.pop() { o.push(i); f.extend(self.nos[i].filhos.iter().rev()) } o }; let anc = |i: usize| { let mut o = vec![]; let mut i = i; while i != 0 { i = self.nos[i].pai; o.push(i) } o };
        if r.1.is_some() { return match e { "self" | "descendant-or-self" => vec![r], "parent" => vec![R(r.0, None)], "ancestor" => { let mut o = vec![r.0]; o.extend(anc(r.0)); v(o) } "ancestor-or-self" => { let mut o = vec![r, R(r.0, None)]; o.extend(v(anc(r.0))); o } _ => vec![] } }
        let i = r.0; let irmaos = |depois: bool| { if i == 0 { return vec![] } let l = &self.nos[self.nos[i].pai].filhos; let k = l.iter().position(|x| *x == i).unwrap_or(0); if depois { l[k + 1..].to_vec() } else { l[..k].iter().rev().copied().collect() } };
        match e { "child" => v(self.nos[i].filhos.clone()), "descendant" => v(desc(i)), "descendant-or-self" => { let mut o = vec![i]; o.extend(desc(i)); v(o) } "self" => vec![r], "parent" => if i == 0 { vec![] } else { vec![R(self.nos[i].pai, None)] }, "ancestor" => v(anc(i)), "ancestor-or-self" => { let mut o = vec![i]; o.extend(anc(i)); v(o) } "following-sibling" => v(irmaos(true)), "preceding-sibling" => v(irmaos(false)), _ => (0..self.nos[i].attrs.len()).filter(|a| { let n = &self.nos[i].attrs[*a].0; n != "xmlns" && !n.starts_with("xmlns:") }).map(|a| R(i, Some(a))).collect() }
    }
    fn casa(&self, r: R, t: &str) -> bool {
        let n = &self.nos[r.0]; match t { "node()" => return true, "text()" => return r.1.is_none() && matches!(n.tipo, Tipo::Texto | Tipo::Cdata), "comment()" => return n.tipo == Tipo::Coment, "processing-instruction()" => return n.tipo == Tipo::Instr, _ => {} } if r.1.is_none() && n.tipo != Tipo::Elem { return false }
        let nm = match r.1 { Some(a) => &n.attrs[a].0, None => &n.nome }; t == "*" || nm == t || t.strip_suffix(":*").is_some_and(|p| nm.split_once(':').is_some_and(|x| x.0 == p))
    }
    fn filtra(&self, l: Vec<R>, ps: &[Ex]) -> Result<Vec<R>> { let mut l = l; for p in ps { let de = l.len(); let mut o = vec![]; for (k, r) in l.into_iter().enumerate() { let v = self.ev(p, &Cx { r, pos: k + 1, de })?; if match v { Xp::Num(n) => n == (k + 1) as f64, v => Self::b(&v) } { o.push(r) } } l = o } Ok(l) }
    fn ev(&self, e: &Ex, c: &Cx) -> Result<Xp> {
        Ok(match e { Ex::Txt(s) => Xp::Txt(s.clone()), Ex::Num(n) => Xp::Num(*n), Ex::Neg(x) => Xp::Num(-self.n(&self.ev(x, c)?)),
            Ex::Op("or", a, b) => Xp::Bool(Self::b(&self.ev(a, c)?) || Self::b(&self.ev(b, c)?)), Ex::Op("and", a, b) => Xp::Bool(Self::b(&self.ev(a, c)?) && Self::b(&self.ev(b, c)?)),
            Ex::Op("|", a, b) => match (self.ev(a, c)?, self.ev(b, c)?) { (Xp::Nos(mut x), Xp::Nos(y)) => { x.extend(y); self.ordena(&mut x); Xp::Nos(x) } _ => bail!("XPath: '|' só junta elementos") },
            Ex::Op(o, a, b) => { let (x, y) = (self.ev(a, c)?, self.ev(b, c)?); match *o { "+" => Xp::Num(self.n(&x) + self.n(&y)), "-" => Xp::Num(self.n(&x) - self.n(&y)), "*" => Xp::Num(self.n(&x) * self.n(&y)), "div" => Xp::Num(self.n(&x) / self.n(&y)), "mod" => Xp::Num(self.n(&x) % self.n(&y)), o => Xp::Bool(self.compara(o, &x, &y)) } }
            Ex::Filtro(x, p) => match self.ev(x, c)? { Xp::Nos(l) => Xp::Nos(self.filtra(l, p)?), _ => bail!("XPath: só elementos aceitam filtro") },
            Ex::Cam(b, abs, ps) => { let mut l = match b { Some(b) => match self.ev(b, c)? { Xp::Nos(l) => l, _ => bail!("XPath: caminho a partir de um valor") }, None => vec![if *abs { R(0, None) } else { c.r }] }; for p in ps { let mut o = vec![]; for r in l { o.extend(self.filtra(self.eixo(r, &p.eixo).into_iter().filter(|r| self.casa(*r, &p.teste)).collect(), &p.preds)?) } self.ordena(&mut o); l = o; if l.len() > 5_000_000 { bail!("XPath: resultado grande demais") } } Xp::Nos(l) }
            Ex::Fn(f, a) => { let v = a.iter().map(|x| self.ev(x, c)).collect::<Result<Vec<_>>>()?; let g = |i: usize| v.get(i).ok_or_else(|| anyhow!("XPath: {f} precisa de mais argumentos")); let t = |i: usize| match v.get(i) { Some(x) => self.t(x), None => self.valor(c.r) }; let nos = |i: usize| match g(i)? { Xp::Nos(l) => Ok(l.clone()), _ => bail!("XPath: {f} espera elementos") }; let nome = || -> Result<Option<(R, String)>> { let r = if v.is_empty() { Some(c.r) } else { nos(0)?.first().copied() }; Ok(r.map(|r| (r, match r.1 { Some(a) => self.nos[r.0].attrs[a].0.clone(), None => self.nos[r.0].nome.clone() }))) };
                match f.as_str() { "string" => Xp::Txt(t(0)), "number" => Xp::Num(match v.first() { Some(x) => self.n(x), None => t(0).trim().parse().unwrap_or(f64::NAN) }), "boolean" => Xp::Bool(Self::b(g(0)?)), "not" => Xp::Bool(!Self::b(g(0)?)), "true" => Xp::Bool(true), "false" => Xp::Bool(false), "count" => Xp::Num(nos(0)?.len() as f64), "sum" => Xp::Num(nos(0)?.iter().map(|r| self.valor(*r).trim().parse::<f64>().unwrap_or(f64::NAN)).sum()), "position" => Xp::Num(c.pos as f64), "last" => Xp::Num(c.de as f64), "floor" => Xp::Num(self.n(g(0)?).floor()), "ceiling" => Xp::Num(self.n(g(0)?).ceil()), "round" => Xp::Num((self.n(g(0)?) + 0.5).floor()),
                    "concat" => Xp::Txt(v.iter().map(|x| self.t(x)).collect()), "contains" => { g(1)?; Xp::Bool(t(0).contains(&t(1))) } "starts-with" => { g(1)?; Xp::Bool(t(0).starts_with(&t(1))) } "string-length" => Xp::Num(t(0).chars().count() as f64), "normalize-space" => Xp::Txt(t(0).split_whitespace().collect::<Vec<_>>().join(" ")), "substring-before" => { g(1)?; Xp::Txt(t(0).split_once(&t(1)).map(|x| x.0.to_owned()).unwrap_or_default()) } "substring-after" => { g(1)?; Xp::Txt(t(0).split_once(&t(1)).map(|x| x.1.to_owned()).unwrap_or_default()) }
                    "substring" => { let i = (self.n(g(1)?) + 0.5).floor(); let z = match v.get(2) { Some(x) => i + (self.n(x) + 0.5).floor(), None => f64::INFINITY }; Xp::Txt(t(0).chars().enumerate().filter(|(k, _)| { let p = (*k + 1) as f64; p >= i && p < z }).map(|x| x.1).collect()) } "translate" => { let (a, b): (Vec<char>, Vec<char>) = (t(1).chars().collect(), t(2).chars().collect()); g(2)?; Xp::Txt(t(0).chars().filter_map(|x| match a.iter().position(|y| *y == x) { Some(i) => b.get(i).copied(), None => Some(x) }).collect()) }
                    "name" => Xp::Txt(nome()?.map(|x| x.1).unwrap_or_default()), "local-name" => Xp::Txt(nome()?.map(|x| x.1.rsplit(':').next().unwrap_or("").to_owned()).unwrap_or_default()), "namespace-uri" => Xp::Txt(nome()?.map(|(r, n)| self.espaco(r.0, n.split_once(':').map_or("", |x| x.0))).unwrap_or_default()), f => bail!("XPath: função desconhecida: {f}") } } })
    }
    /// Resultado para expressões: lista de textos ou um valor.
    pub fn xpath_js(&self, s: &str) -> Result<Value> { Ok(match self.xpath(s)? { Xp::Nos(l) => json!(l.iter().map(|r| if r.1.is_some() || matches!(self.nos[r.0].tipo, Tipo::Texto | Tipo::Cdata) { self.valor(*r) } else { self.escreve(r.0, None) }).collect::<Vec<_>>()), Xp::Num(n) => if !n.is_finite() { Value::Null } else if n.fract() == 0.0 && n.abs() < 9e15 { json!(n as i64) } else { json!(n) }, Xp::Txt(s) => json!(s), Xp::Bool(b) => json!(b) }) }
}

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn le_consulta_e_escreve() {
        let x = "<?xml version=\"1.0\"?><loja xmlns:p=\"urn:p\"><!-- nota --><item id=\"1\" cor='azul'><nome>Tela &amp; cia</nome><p:preco>10.5</p:preco></item><item id=\"2\"><nome><![CDATA[a<b]]></nome><p:preco>4</p:preco></item><vazio/></loja>"; let d = Doc::ler(x).unwrap(); let q = |s: &str| d.xpath_js(s).unwrap();
        for (s, v) in [("/loja/item/nome/text()", json!(["Tela & cia", "a<b"])), ("string(//item[2]/@id)", json!("2")), ("count(//item)", json!(2)), ("sum(//p:preco)", json!(14.5)), ("//item[@cor='azul']/nome", json!(["<nome>Tela &amp; cia</nome>"])), ("//item[p:preco > 5]/@id", json!(["1"])), ("//item[last()]/nome/text()", json!(["a<b"])), ("//item[position()=1 and @cor]/@id", json!(["1"])), ("/loja/*[name()='vazio']", json!(["<vazio />"])), ("namespace-uri(//p:preco)", json!("urn:p")), ("local-name(//p:preco)", json!("preco")), ("//nome/../@id", json!(["1", "2"])), ("//item[1]/following-sibling::item/@id", json!(["2"])), ("count(//item | //vazio)", json!(3)), ("3 + 4 * 2 - 1", json!(10)), ("7 div 2", json!(3.5)), ("7 mod 4", json!(3)), ("contains(//nome, 'cia')", json!(true)), ("substring('12345', 2, 3)", json!("234")), ("translate('bar','abc','AB')", json!("BAr")), ("normalize-space('  a   b ')", json!("a b")), ("not(//nada)", json!(true)), ("string-length('ação')", json!(4)), ("//comment()", json!(["<!-- nota -->"])), ("(//item)[1]/@id", json!(["1"])), ("-(2)", json!(-2)), ("//ancestor::loja/item[1]/@cor", json!(["azul"])), ("substring-before('a=b','=')", json!("a"))] { assert_eq!(q(s), v, "{s}") }
        assert_eq!(Doc::ler(&d.escreve(0, None)).unwrap().escreve(0, None), d.escreve(0, None)); assert!(d.escreve(0, Some(2)).contains("\n  <item id=\"1\" cor=\"azul\">\n    <nome>Tela"));
        for r in ["<a><b></a>", "<a", "<a x=1/>", "oi", "<a/><b/>", "<a>&nada;</a>", "<!DOCTYPE a [<!ENTITY x 'y'>]><a/>", "<a x='1' x='2'/>"] { assert!(Doc::ler(r).is_err(), "{r}") } for r in ["//", "item[", "f(", "@", "nada::x", "foo(1)"] { assert!(d.xpath(r).is_err(), "{r}") }
        let j = json!({"a": {"@id": "1", "b": ["x", "y"], "c": null}}); let t = Doc::de_json(&j).unwrap().escreve(0, None); assert_eq!(t, "<a id=\"1\"><b>x</b><b>y</b><c /></a>"); assert_eq!(Doc::ler(&t).unwrap().json(), j); assert!(Doc::de_json(&json!({"a": 1, "b": 2})).is_err());
        let mut d = Doc::ler("<a><b/></a>").unwrap(); let b = d.acha("//b").unwrap()[0].0; d.poe_texto(b, "1 < 2"); let o = Doc::ler("<z k='1'><w/></z>").unwrap(); d.enxerta(b, &o, o.raiz().unwrap()); assert_eq!(d.escreve(0, None), "<a><b>1 &lt; 2<z k=\"1\"><w /></z></b></a>"); d.tira(b); assert_eq!(d.escreve(0, None), "<a />");
    }
}
