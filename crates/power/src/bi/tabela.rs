//! Valores, importação e etapas de transformação (estilo Power Query).
use super::dax;
use anyhow::{anyhow, bail, Context, Result};
use chrono::{Datelike, NaiveDate, NaiveDateTime, Timelike};
use serde_json::{json, Value};
use std::{collections::{HashMap, HashSet}, hash::{Hash, Hasher}, sync::Arc};

/// Data é o número serial do Excel (dias desde 30/12/1899), para a aritmética funcionar igual.
#[derive(Clone, Debug)]
pub enum V { Null, Num(f64), Str(Arc<str>), Bool(bool), Date(f64), Err(Arc<str>) }
impl PartialEq for V { fn eq(&self, o: &V) -> bool { match (self, o) {
    (V::Null, V::Null) => true, (V::Num(a), V::Num(b)) | (V::Date(a), V::Date(b)) => a == b, (V::Num(a), V::Date(b)) | (V::Date(a), V::Num(b)) => a == b,
    (V::Str(a), V::Str(b)) | (V::Err(a), V::Err(b)) => a == b, (V::Bool(a), V::Bool(b)) => a == b, _ => false } } }
impl Eq for V {}
impl Hash for V { fn hash<H: Hasher>(&self, h: &mut H) { match self { V::Null => 0.hash(h), V::Num(n) | V::Date(n) => { 1.hash(h); (if *n == 0.0 { 0.0 } else { *n }).to_bits().hash(h) } V::Str(s) => { 2.hash(h); s.hash(h) } V::Bool(b) => { 3.hash(h); b.hash(h) } V::Err(_) => 4.hash(h) } } }
fn epoch() -> NaiveDateTime { NaiveDate::from_ymd_opt(1899, 12, 30).unwrap().and_hms_opt(0, 0, 0).unwrap() }
pub fn serial(d: NaiveDateTime) -> f64 { let x = d - epoch(); x.num_days() as f64 + (x.num_seconds() - x.num_days() * 86400) as f64 / 86400.0 }
pub fn date(n: f64) -> NaiveDateTime { let n = n.clamp(-600_000.0, 2_900_000.0); epoch() + chrono::Duration::days(n.floor() as i64) + chrono::Duration::seconds(((n - n.floor()) * 86_400_000.0).round() as i64 / 1000) }
pub fn ymd(y: i32, m: i32, d: i32) -> f64 {
    let t = y as i64 * 12 + m as i64 - 1;
    NaiveDate::from_ymd_opt(t.div_euclid(12).clamp(-9999, 9999) as i32, t.rem_euclid(12) as u32 + 1, 1).map(|x| serial(x.and_hms_opt(0, 0, 0).unwrap()) + d as f64 - 1.0).unwrap_or(0.0)
}
pub fn st(s: impl AsRef<str>) -> V { V::Str(Arc::from(s.as_ref())) }
pub fn num_txt(n: f64) -> String { if n == n.trunc() && n.abs() < 1e15 { format!("{}", n as i64) } else { format!("{}", (n * 1e10).round() / 1e10).replace('.', ",") } }
impl V {
    pub fn txt(&self) -> String { match self {
        V::Null => String::new(), V::Num(n) => num_txt(*n), V::Str(s) => s.to_string(), V::Bool(b) => if *b { "Verdadeiro".into() } else { "Falso".into() },
        V::Date(d) => { let x = date(*d); if d.fract() == 0.0 { x.format("%d/%m/%Y").to_string() } else { x.format("%d/%m/%Y %H:%M:%S").to_string() } }
        V::Err(e) => format!("Erro: {e}") } }
    pub fn js(&self) -> Value { match self {
        V::Null => Value::Null, V::Num(n) => if n.is_finite() { if n.fract() == 0.0 && n.abs() < 9e15 { json!(*n as i64) } else { json!(n) } } else { Value::Null }, V::Str(s) => json!(&**s), V::Bool(b) => json!(b),
        V::Date(d) => { let x = date(*d); json!(if d.fract() == 0.0 { x.format("%Y-%m-%d").to_string() } else { x.format("%Y-%m-%dT%H:%M:%S").to_string() }) } V::Err(e) => json!({"erro": &**e}) } }
    pub fn num(&self) -> Option<f64> { match self { V::Num(n) | V::Date(n) => Some(*n), V::Bool(b) => Some(*b as u8 as f64), _ => None } }
    pub fn vazio(&self) -> bool { matches!(self, V::Null) || matches!(self, V::Str(s) if s.is_empty()) }
}
pub fn ord(a: &V, b: &V) -> std::cmp::Ordering {
    use std::cmp::Ordering::*;
    let k = |v: &V| match v { V::Null => 0, V::Num(_) | V::Date(_) => 1, V::Str(_) => 2, V::Bool(_) => 3, V::Err(_) => 4 };
    match (a, b) { (V::Num(x) | V::Date(x), V::Num(y) | V::Date(y)) => x.partial_cmp(y).unwrap_or(Equal), (V::Str(x), V::Str(y)) => x.to_lowercase().cmp(&y.to_lowercase()).then_with(|| x.cmp(y)), (V::Bool(x), V::Bool(y)) => x.cmp(y), _ => k(a).cmp(&k(b)) }
}
/// JSON da tela/MCP para valor. Texto em ISO vira data quando `data` é true.
pub fn de_js(v: &Value, data: bool) -> V { match v { Value::Null => V::Null, Value::Bool(b) => V::Bool(*b), Value::Number(n) => V::Num(n.as_f64().unwrap_or(0.0)), Value::String(s) => if data { ler_data(s).map(V::Date).unwrap_or_else(|| st(s)) } else { st(s) }, o => st(o.to_string()) } }

pub fn ler_num(s: &str, pt: bool) -> Option<f64> {
    let mut t = s.trim().trim_start_matches("R$").replace(['\u{a0}', ' '], ""); let mut k = 1.0;
    if t.starts_with('(') && t.ends_with(')') && t.len() > 2 { t = format!("-{}", &t[1..t.len() - 1]) }
    if t.starts_with("-R$") { t = format!("-{}", &t[3..]) }
    if t.ends_with('%') { t.pop(); k = 0.01 }
    if t.is_empty() || !t.chars().all(|c| c.is_ascii_digit() || "+-.,eE".contains(c)) || !t.chars().any(|c| c.is_ascii_digit()) { return None }
    let (mil, dec) = if pt { ('.', ',') } else { (',', '.') };
    if let Some(p) = t.rfind(dec) { if t[..p].contains(dec) || t[p + 1..].contains(mil) { return None } }
    if t.contains(mil) { let int = t.split(dec).next().unwrap_or("").trim_start_matches(['-', '+']); let g: Vec<&str> = int.split(mil).collect(); if g[0].len() > 3 || g[0].is_empty() || g[1..].iter().any(|x| x.len() != 3) { return None } }
    t.replace(mil, "").replace(dec, ".").parse::<f64>().ok().map(|x| if k == 1.0 { x } else { (x * k * 1e12).round() / 1e12 })
}
pub fn ler_data(s: &str) -> Option<f64> {
    let s = s.trim(); if s.len() < 6 || s.len() > 40 || !s.is_char_boundary(1) { return None }
    let (d, h) = s.split_once(['T', ' ']).unwrap_or((s, ""));
    let p: Vec<&str> = d.split(['/', '-', '.']).collect(); if p.len() != 3 || p.iter().any(|x| x.is_empty() || !x.bytes().all(|b| b.is_ascii_digit())) { return None }
    let n: Vec<i32> = p.iter().filter_map(|x| x.parse().ok()).collect(); if n.len() != 3 { return None }
    let (y, m, dd) = if p[0].len() == 4 { (n[0], n[1], n[2]) } else if n[1] > 12 { (n[2], n[0], n[1]) } else { (n[2], n[1], n[0]) };
    let y = if y < 100 { y + if y < 50 { 2000 } else { 1900 } } else { y };
    let base = serial(NaiveDate::from_ymd_opt(y, m as u32, dd as u32)?.and_hms_opt(0, 0, 0)?);
    let h = h.trim_end_matches('Z').split(['+', '-']).next().unwrap_or(""); if h.is_empty() { return Some(base) }
    let t: Vec<f64> = h.split(':').filter_map(|x| x.parse().ok()).collect(); if t.len() < 2 || t[0] > 23.0 || t[1] > 59.0 { return None }
    Some(base + (t[0] * 3600.0 + t[1] * 60.0 + t.get(2).unwrap_or(&0.0)) / 86400.0)
}

#[derive(Clone, Debug, Default)]
pub struct Tab { pub cols: Vec<String>, pub tipos: Vec<String>, pub rows: Vec<Vec<V>>, /** Vazio para tabela; senão lista, registro, valor ou função. */ pub forma: String }
impl Tab {
    pub fn new(cols: Vec<String>) -> Tab { let n = cols.len(); Tab { cols, tipos: vec!["qualquer".into(); n], rows: vec![], forma: String::new() } }
    pub fn col(&self, n: &str) -> Result<usize> { self.cols.iter().position(|c| c == n).or_else(|| self.cols.iter().position(|c| c.eq_ignore_ascii_case(n))).ok_or_else(|| anyhow!("coluna não encontrada: {n}")) }
    fn add(&mut self, n: &str, tipo: &str, mut f: impl FnMut(&[V], usize) -> V) -> Result<()> {
        if n.trim().is_empty() { bail!("a coluna nova precisa de nome") } if self.cols.iter().any(|c| c == n) { bail!("já existe a coluna '{n}'") }
        for (i, r) in self.rows.iter_mut().enumerate() { let v = f(r, i); r.push(v) }
        self.cols.push(n.into()); self.tipos.push(tipo.into()); Ok(())
    }
    pub fn json(&self, de: usize, n: usize) -> Value { json!({"colunas": self.cols, "tipos": self.tipos, "total": self.rows.len(), "forma": self.forma, "linhas": self.rows.iter().skip(de).take(n).map(|r| r.iter().map(V::js).collect::<Vec<_>>()).collect::<Vec<_>>()}) }
}
fn uniq(cols: Vec<String>) -> Vec<String> { let mut seen = HashSet::new(); cols.into_iter().enumerate().map(|(i, c)| { let b = if c.trim().is_empty() { format!("Column{}", i + 1) } else { c.trim().to_string() }; let mut n = b.clone(); let mut k = 1; while !seen.insert(n.to_lowercase()) { n = format!("{b}_{k}"); k += 1 } n }).collect() }

// ---------- importação ----------
pub const MAX_LINHAS: usize = 1_000_000;
pub fn csv(b: &[u8], sep: Option<u8>) -> Result<Tab> {
    let s = match std::str::from_utf8(b) { Ok(s) => s.to_owned(), Err(_) => b.iter().map(|&x| x as char).collect() };
    let s = s.trim_start_matches('\u{feff}'); let l1 = s.lines().next().unwrap_or("");
    let sep = sep.unwrap_or_else(|| *[b';', b'\t', b',', b'|'].iter().max_by_key(|c| (l1.matches(**c as char).count(), **c == b';')).unwrap());
    let mut rd = csv::ReaderBuilder::new().delimiter(sep).has_headers(false).flexible(true).from_reader(s.as_bytes());
    let mut rows: Vec<Vec<V>> = vec![];
    for r in rd.records() { let r = r?; if rows.len() >= MAX_LINHAS { bail!("arquivo com mais de {MAX_LINHAS} linhas") } rows.push(r.iter().map(|x| if x.is_empty() { V::Null } else { st(x) }).collect()) }
    let n = rows.iter().map(Vec::len).max().unwrap_or(0); if n == 0 { bail!("arquivo vazio") } for r in &mut rows { r.resize(n, V::Null) }
    let mut t = Tab::new((1..=n).map(|i| format!("Column{i}")).collect()); t.rows = rows; Ok(t)
}
pub fn xlsx(b: &[u8], aba: Option<&str>) -> Result<(Tab, Vec<String>)> {
    use calamine::{Data, Reader};
    let mut wb = calamine::open_workbook_auto_from_rs(std::io::Cursor::new(b)).context("não consegui abrir a planilha")?;
    let abas = wb.sheet_names().to_vec(); let nome = match aba { Some(a) => a.to_owned(), None => abas.first().cloned().ok_or_else(|| anyhow!("planilha sem abas"))? };
    let r = wb.worksheet_range(&nome).with_context(|| format!("aba '{nome}'"))?; let n = r.width();
    if n == 0 { bail!("a aba '{nome}' está vazia") }
    let mut t = Tab::new((1..=n).map(|i| format!("Column{i}")).collect());
    t.rows = r.rows().take(MAX_LINHAS).map(|r| r.iter().map(|c| match c { Data::Empty => V::Null, Data::String(s) => st(s), Data::Float(f) => V::Num(*f), Data::Int(i) => V::Num(*i as f64), Data::Bool(b) => V::Bool(*b), Data::DateTime(d) => V::Date(d.as_f64()), Data::DateTimeIso(s) => ler_data(s).map(V::Date).unwrap_or_else(|| st(s)), Data::Error(e) => V::Err(Arc::from(format!("{e:?}"))), o => st(o.to_string()) }).collect()).collect();
    Ok((t, abas))
}
pub fn de_json(v: &Value) -> Result<Tab> {
    let a = match v { Value::Array(a) => a, Value::Object(o) => match o.values().find_map(|x| x.as_array().filter(|a| a.first().is_some_and(Value::is_object))) { Some(a) => a, None => return de_json(&json!([v])) }, _ => bail!("o JSON precisa ser uma lista de registros") };
    let mut cols: Vec<String> = vec![]; let mut ix: HashMap<String, usize> = HashMap::new(); let mut rows = vec![];
    for r in a.iter().take(MAX_LINHAS) {
        let mut row = vec![V::Null; cols.len()];
        let mut flat = vec![]; fn ach(p: &str, v: &Value, o: &mut Vec<(String, V)>, d: usize) { match v { Value::Object(m) if d < 4 => for (k, x) in m { ach(&if p.is_empty() { k.clone() } else { format!("{p}.{k}") }, x, o, d + 1) }, _ => o.push((if p.is_empty() { "Valor".into() } else { p.into() }, de_js(v, false))) } }
        ach("", r, &mut flat, 0);
        for (k, x) in flat { let i = *ix.entry(k.clone()).or_insert_with(|| { cols.push(k); cols.len() - 1 }); if row.len() <= i { row.resize(i + 1, V::Null) } row[i] = x }
        rows.push(row);
    }
    if cols.is_empty() { bail!("o JSON não tem registros") }
    for r in &mut rows { r.resize(cols.len(), V::Null) }
    let mut t = Tab::new(uniq(cols)); t.rows = rows; Ok(t)
}
pub fn guardar(t: &Tab) -> Value { json!({"cols": t.cols, "tipos": t.tipos, "rows": t.rows.iter().map(|r| r.iter().map(|v| match v { V::Date(d) => json!({"d": d}), V::Err(e) => json!({"e": &**e}), v => v.js() }).collect::<Vec<_>>()).collect::<Vec<_>>()}) }
pub fn reler(v: &Value) -> Result<Tab> {
    let l = |k: &str| v[k].as_array().map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_owned()).collect::<Vec<_>>()).ok_or_else(|| anyhow!("fonte corrompida"));
    let (cols, tipos) = (l("cols")?, l("tipos")?); if cols.len() != tipos.len() { bail!("fonte corrompida") } let n = cols.len();
    let rows = v["rows"].as_array().into_iter().flatten().map(|r| { let mut r: Vec<V> = r.as_array().into_iter().flatten().map(|x| if let Some(d) = x["d"].as_f64() { V::Date(d) } else if let Some(e) = x["e"].as_str() { V::Err(Arc::from(e)) } else { de_js(x, false) }).collect(); r.resize(n, V::Null); r }).collect();
    Ok(Tab { cols, tipos, rows, forma: String::new() })
}
/// "1.234" serve para os dois lados; se todo ponto separa exatamente três dígitos, é milhar brasileiro.
fn milhar_pt(v: &[&V]) -> bool {
    let p: Vec<&str> = v.iter().filter_map(|x| match x { V::Str(s) if s.contains('.') => Some(&**s), _ => None }).collect();
    !p.is_empty() && p.iter().all(|s| !s.trim_start_matches('-').starts_with("0.") && s.split('.').skip(1).all(|g| g.len() == 3))
}
/// Descobre o tipo de cada coluna, como o "Tipo Alterado" automático. Devolve (coluna, tipo, local).
pub fn detectar(t: &Tab) -> Vec<Value> {
    (0..t.cols.len()).filter_map(|c| {
        let v: Vec<&V> = t.rows.iter().take(2000).map(|r| &r[c]).filter(|v| !v.vazio()).collect(); if v.is_empty() { return None }
        let all = |f: &dyn Fn(&V) -> bool| v.iter().all(|x| f(x));
        let (mut pt, mut int) = (false, false);
        let tipo = if all(&|x| matches!(x, V::Bool(_))) || all(&|x| matches!(x, V::Str(s) if matches!(s.to_lowercase().as_str(), "true" | "false" | "verdadeiro" | "falso"))) { "logico" }
            else if all(&|x| matches!(x, V::Date(_)) || matches!(x, V::Str(s) if ler_data(s).is_some())) { if all(&|x| match x { V::Date(d) => d.fract() == 0.0, V::Str(s) => ler_data(s).is_some_and(|d| d.fract() == 0.0), _ => false }) { "data" } else { "datahora" } }
            else if all(&|x| matches!(x, V::Num(_))) { int = all(&|x| matches!(x, V::Num(n) if n.fract() == 0.0)); "n" }
            // zero à esquerda (CEP, código) continua texto
            else if v.iter().any(|x| matches!(x, V::Str(s) if s.len() > 1 && s.starts_with('0') && s.bytes().all(|b| b.is_ascii_digit()))) { "texto" }
            else { let ok = |p: bool| all(&|x| match x { V::Num(_) => true, V::Str(s) => ler_num(s, p).is_some(), _ => false });
                let en = ok(false); pt = ok(true) && (!en || v.iter().any(|x| matches!(x, V::Str(s) if s.contains("R$"))) || milhar_pt(&v)); if en || pt { int = all(&|x| match x { V::Str(s) => ler_num(s, pt).is_some_and(|n| n.fract() == 0.0) && !s.contains(if pt { ',' } else { '.' }), V::Num(n) => n.fract() == 0.0, _ => false }); "n" } else { "texto" } };
        Some(json!({"coluna": t.cols[c], "tipo": if tipo == "n" { if int { "inteiro" } else { "decimal" } } else { tipo }, "local": if pt { "pt" } else { "en" }}))
    }).collect()
}
pub const TIPOS: &[&str] = &["texto", "inteiro", "decimal", "moeda", "percentual", "data", "datahora", "logico", "hora", "datahorafuso", "duracao", "binario", "qualquer"];
pub fn converter(v: &V, tipo: &str, pt: bool) -> V {
    if matches!(v, V::Null | V::Err(_)) { return v.clone() }
    let er = || V::Err(Arc::from(format!("não consegui converter '{}' em {tipo}", v.txt()).as_str()));
    match tipo {
        "texto" => st(v.txt()), "qualquer" => v.clone(),
        "inteiro" | "decimal" | "moeda" | "percentual" => match v { V::Str(s) if s.trim().is_empty() => return V::Null, V::Str(s) => ler_num(s, pt).or_else(|| ler_num(s, !pt)), v => v.num() }.map(|n| V::Num(if tipo == "inteiro" { n.round() } else { n })).unwrap_or_else(er),
        "data" | "datahora" => match v { V::Str(s) if s.trim().is_empty() => return V::Null, V::Str(s) => ler_data(s), V::Num(n) | V::Date(n) => Some(*n), _ => None }.map(|n| V::Date(if tipo == "data" { n.floor() } else { n })).unwrap_or_else(er),
        "logico" => match v { V::Bool(_) => v.clone(), V::Num(n) => V::Bool(*n != 0.0), V::Str(s) => match s.trim().to_lowercase().as_str() { "true" | "verdadeiro" | "sim" | "1" => V::Bool(true), "false" | "falso" | "não" | "nao" | "0" => V::Bool(false), _ => er() }, _ => er() },
        _ => er(),
    }
}

// ---------- etapas ----------
pub const ETAPAS: &str = "promover_cabecalhos, rebaixar_cabecalhos, tipos{colunas:[{coluna,tipo,local}]}, renomear{coluna,novo}, remover_colunas{colunas}, manter_colunas{colunas}, reordenar{colunas}, duplicar_coluna{coluna,novo}, filtrar{coluna,op,valor}, classificar{coluna,desc}, manter_linhas{modo:topo|fim|intervalo,n,de}, remover_linhas{modo:topo|fim|alternadas|vazias|duplicadas|erros,n,colunas}, substituir{coluna,de,para,inteira}, substituir_erros{coluna,para}, preencher{coluna,direcao:baixo|cima}, dividir_coluna{coluna,delimitador|n}, mesclar_colunas{colunas,separador,novo}, extrair{coluna,modo:primeiros|ultimos|intervalo|antes|depois|comprimento,n,de,delimitador,novo}, texto{coluna,modo:maiusculas|minusculas|capitalizar|aparar|limpar|prefixo|sufixo,texto}, matematica{coluna,op:+|-|*|/|^|mod|abs|arredondar|raiz,valor}, data_parte{coluna,parte:ano|trimestre|mes|nome_mes|dia|semana|dia_semana|nome_dia|hora|idade|inicio_mes|fim_mes,novo}, coluna_personalizada{novo,formula}, coluna_condicional{novo,regras:[{coluna,op,valor,saida}],senao}, coluna_indice{novo,inicio,passo}, agrupar{chaves,agregacoes:[{novo,op,coluna}]}, pivotar{coluna,valores,op}, despivotar{colunas,outras,atributo,valor}, transpor, inverter, mesclar_consultas{consulta,chaves_esq,chaves_dir,tipo_juncao:esquerda|direita|interna|completa|anti_esquerda|anti_direita,colunas}, acrescentar_consultas{consultas}, aplicar{op,coluna|colunas,coluna2,args,novo} (operações em operacoes_coluna), filtrar{regras:[{coluna,op,valor,liga:e|ou}]}, classificar{ordens:[{coluna,desc}]}, manter_linhas{modo:duplicadas|erros}, remover_linhas{modo:alternadas,de,remover,manter}, contar_linhas, mover{colunas,para:inicio|fim|esquerda|direita}, dividir_coluna{por:posicoes|minuscula_maiuscula|maiuscula_minuscula|digito_texto|texto_digito,ocorrencia:primeira|ultima,linhas,partes}, mesclar_colunas{substituir:true}, coluna_m{novo,formula em M,tipo_dado}, coluna_posicao{ordens,empate}, coluna_parecidos{coluna,limite}, agrupar{difuso}, mesclar{consulta,chaves_esq,chaves_dir,tipo_juncao,difuso,limite}, expandir{coluna,modo:tabela|registro|lista,campos,prefixo,agregacoes}, extrair_lista{coluna,separador}, converter_lista{coluna}, converter_tabela, invocar{funcao,args,novo}, m{codigo em M; cite a etapa anterior pelo nome}";
fn strs(e: &Value, k: &str) -> Vec<String> { e[k].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect()).unwrap_or_default() }
/// Comparação da linguagem M: diferencia maiúsculas e nulo não entra em "não contém".
fn compara_m(v: &V, op: &str, alvo: &Value) -> Result<bool> {
    if let (V::Str(a), Value::String(b)) = (v, alvo) { return Ok(match op { "=" => **a == **b, "<>" => **a != **b, ">" => **a > **b, ">=" => **a >= **b, "<" => **a < **b, "<=" => **a <= **b, "contem" => a.contains(&**b), "nao_contem" => !a.contains(&**b), "comeca" => a.starts_with(&**b), "termina" => a.ends_with(&**b), _ => return compara(v, op, alvo) }) }
    if let (V::Str(a), Value::Array(l), "em" | "nao_em") = (v, alvo, op) { let k = l.iter().any(|x| x.as_str() == Some(&**a)); return Ok(k == (op == "em")) } if matches!(v, V::Null) && op == "nao_contem" { return Ok(false) } compara(v, op, alvo)
}
pub fn compara(v: &V, op: &str, alvo: &Value) -> Result<bool> {
    let isd = matches!(v, V::Date(_)); let x = match (v, alvo) { (V::Num(_), Value::String(s)) => ler_num(s, true).or_else(|| ler_num(s, false)).map(V::Num).unwrap_or_else(|| st(s)), (V::Bool(_), Value::String(s)) => converter(&st(s), "logico", true), _ => de_js(alvo, isd) };
    let (a, b) = (v.txt().to_lowercase(), x.txt().to_lowercase()); let o = ord(v, &x);
    let igual = if let (V::Str(_), V::Str(_)) = (v, &x) { a == b } else { *v == x };
    Ok(match op { "=" => igual, "<>" => !igual, ">" => o.is_gt() && !v.vazio(), ">=" => o.is_ge() && !v.vazio(), "<" => o.is_lt() && !v.vazio(), "<=" => o.is_le() && !v.vazio(),
        "contem" => a.contains(&b), "nao_contem" => !a.contains(&b), "comeca" => a.starts_with(&b), "termina" => a.ends_with(&b), "nao_comeca" => !a.starts_with(&b), "nao_termina" => !a.ends_with(&b), "vazia" => matches!(v, V::Str(s) if s.is_empty()), "nao_vazia" => !matches!(v, V::Str(s) if s.is_empty()), "vazio" => v.vazio(), "nao_vazio" => !v.vazio(),
        "entre" => { let r = alvo.as_array().filter(|r| r.len() == 2).ok_or_else(|| anyhow!("'entre' precisa de [início, fim]"))?; (r[0].is_null() || compara(v, ">=", &r[0])?) && (r[1].is_null() || compara(v, "<=", &r[1])?) }
        "em" => alvo.as_array().into_iter().flatten().any(|y| compara(v, "=", y).unwrap_or(false) || (y.is_null() && v.vazio())),
        "nao_em" => !compara(v, "em", alvo)?, "ultimos_dias" => { let h = serial(chrono::Local::now().naive_local()).floor(); v.num().is_some_and(|d| isd && d <= h + 1.0 && d > h - alvo.as_f64().unwrap_or(0.0)) }
        _ => bail!("operador desconhecido: {op}") })
}
pub fn agrega<'a>(op: &str, it: impl Iterator<Item = &'a V>) -> Result<V> {
    let v: Vec<&V> = it.collect(); let n: Vec<f64> = v.iter().filter_map(|x| x.num()).collect(); let isd = v.iter().any(|x| matches!(x, V::Date(_)));
    let w = |x: f64| if isd { V::Date(x) } else { V::Num(x) };
    Ok(match op { "soma" => if n.is_empty() { V::Null } else { V::Num(n.iter().sum()) }, "media" => if n.is_empty() { V::Null } else { w(n.iter().sum::<f64>() / n.len() as f64) },
        "minimo" => if n.is_empty() { v.iter().filter(|x| !x.vazio()).min_by(|a, b| ord(a, b)).map(|x| (*x).clone()).unwrap_or(V::Null) } else { w(n.iter().copied().fold(f64::INFINITY, f64::min)) },
        "maximo" => if n.is_empty() { v.iter().filter(|x| !x.vazio()).max_by(|a, b| ord(a, b)).map(|x| (*x).clone()).unwrap_or(V::Null) } else { w(n.iter().copied().fold(f64::NEG_INFINITY, f64::max)) },
        "contagem" => V::Num(v.iter().filter(|x| !x.vazio()).count() as f64), "linhas" => V::Num(v.len() as f64), "distintos" => V::Num(v.iter().filter(|x| !x.vazio()).collect::<HashSet<_>>().len() as f64),
        "mediana" => { let mut n = n; n.sort_by(f64::total_cmp); let k = n.len(); if k == 0 { V::Null } else if k % 2 == 1 { w(n[k / 2]) } else { w((n[k / 2 - 1] + n[k / 2]) / 2.0) } }
        "desvio" | "variancia" => { let k = n.len() as f64; if k == 0.0 { V::Null } else { let m = n.iter().sum::<f64>() / k; let s = n.iter().map(|x| (x - m).powi(2)).sum::<f64>() / k; V::Num(if op == "desvio" { s.sqrt() } else { s }) } }
        "primeiro" => v.iter().find(|x| !x.vazio()).map(|x| (*x).clone()).unwrap_or(V::Null), "ultimo" => v.iter().rev().find(|x| !x.vazio()).map(|x| (*x).clone()).unwrap_or(V::Null),
        _ => bail!("agregação desconhecida: {op}") })
}
pub const MESES: [&str; 12] = ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"];
pub const DIAS: [&str; 7] = ["domingo", "segunda-feira", "terça-feira", "quarta-feira", "quinta-feira", "sexta-feira", "sábado"];
pub fn parte_data(v: &V, p: &str) -> Result<V> {
    let n = match v { V::Date(n) => *n, V::Null => return Ok(V::Null), V::Str(s) => match ler_data(s) { Some(n) => n, None => return Ok(V::Err(Arc::from("não é data"))) }, _ => return Ok(V::Err(Arc::from("não é data"))) }; let d = date(n);
    Ok(match p { "ano" => V::Num(d.year() as f64), "trimestre" => V::Num((d.month0() / 3 + 1) as f64), "mes" => V::Num(d.month() as f64), "nome_mes" => st(MESES[d.month0() as usize]), "dia" => V::Num(d.day() as f64), "semana" => V::Num(d.iso_week().week() as f64),
        "dia_semana" => V::Num(d.weekday().num_days_from_sunday() as f64 + 1.0), "nome_dia" => st(DIAS[d.weekday().num_days_from_sunday() as usize]), "hora" => V::Num(d.hour() as f64),
        "idade" => { let h = chrono::Local::now().naive_local(); V::Num((h.year() - d.year() - ((h.month(), h.day()) < (d.month(), d.day())) as i32) as f64) }
        "inicio_mes" => V::Date(ymd(d.year(), d.month() as i32, 1)), "fim_mes" => V::Date(ymd(d.year(), d.month() as i32 + 1, 1) - 1.0), _ => bail!("parte de data desconhecida: {p}") })
}
fn capital(s: &str) -> String { let mut up = true; s.chars().map(|c| { let r = if up { c.to_uppercase().to_string() } else { c.to_lowercase().to_string() }; up = !c.is_alphanumeric(); r }).collect() }

pub fn etapa(mut t: Tab, e: &Value, outra: &dyn Fn(&str) -> Result<Tab>) -> Result<Tab> {
    let tipo = e["tipo"].as_str().ok_or_else(|| anyhow!("etapa sem 'tipo'"))?; let g = |k: &str| e[k].as_str().unwrap_or(""); let n = e["n"].as_f64().unwrap_or(1.0).max(0.0) as usize;
    let col = |t: &Tab| t.col(g("coluna"));
    match tipo {
        "promover_cabecalhos" => { if t.rows.is_empty() { bail!("sem linhas para virar cabeçalho") } let h = t.rows.remove(0); t.cols = uniq(h.iter().map(V::txt).collect()) }
        "rebaixar_cabecalhos" => { let h = t.cols.iter().map(st).collect(); t.rows.insert(0, h); t.cols = (1..=t.cols.len()).map(|i| format!("Column{i}")).collect(); t.tipos = vec!["qualquer".into(); t.cols.len()] }
        "tipos" => for x in e["colunas"].as_array().into_iter().flatten() {
            let c = t.col(x["coluna"].as_str().unwrap_or(""))?; let tp = x["tipo"].as_str().unwrap_or(""); if !TIPOS.contains(&tp) { bail!("tipo desconhecido: {tp}. Use: {}", TIPOS.join(", ")) }
            let pt = x["local"].as_str() != Some("en"); for r in &mut t.rows { r[c] = converter(&r[c], tp, pt) } t.tipos[c] = tp.into()
        },
        "renomear" => { let c = col(&t)?; let nv = g("novo").trim(); if nv.is_empty() { bail!("nome novo vazio") } if t.cols.iter().enumerate().any(|(i, x)| i != c && x.eq_ignore_ascii_case(nv)) { bail!("já existe a coluna '{nv}'") } t.cols[c] = nv.into() }
        "remover_colunas" | "manter_colunas" | "reordenar" => {
            let ix = strs(e, "colunas").iter().map(|c| t.col(c)).collect::<Result<Vec<_>>>()?; if ix.is_empty() { bail!("escolha ao menos uma coluna") }
            let k: Vec<usize> = match tipo { "manter_colunas" => ix, "remover_colunas" => (0..t.cols.len()).filter(|i| !ix.contains(i)).collect(), _ => ix.iter().copied().chain((0..t.cols.len()).filter(|i| !ix.contains(i))).collect() };
            if k.is_empty() { bail!("a tabela ficaria sem colunas") }
            t.cols = k.iter().map(|&i| t.cols[i].clone()).collect(); t.tipos = k.iter().map(|&i| t.tipos[i].clone()).collect(); for r in &mut t.rows { *r = k.iter().map(|&i| r[i].clone()).collect() }
        }
        "duplicar_coluna" => { let c = col(&t)?; let nn = if g("novo").is_empty() { format!("{} - Copiar", t.cols[c]) } else { g("novo").into() }; let tp = t.tipos[c].clone(); t.add(&nn, &tp, |r, _| r[c].clone())? }
        "filtrar" => { let c = col(&t)?; let (op, v) = (g("op"), &e["valor"]); if let Some(r) = t.rows.first() { compara(&r[c], op, v)?; } t.rows.retain(|r| compara_m(&r[c], op, v).unwrap_or(false)) }
        "classificar" => { let c = col(&t)?; let d = e["desc"].as_bool().unwrap_or(false); t.rows.sort_by(|a, b| { let o = match (&a[c], &b[c]) { (V::Str(x), V::Str(y)) => x.cmp(y), (x, y) => ord(x, y) }; if d { o.reverse() } else { o } }) }
        "manter_linhas" => match g("modo") { "fim" => { let k = t.rows.len().saturating_sub(n); t.rows.drain(..k); } "intervalo" => { let de = e["de"].as_u64().unwrap_or(1).max(1) as usize - 1; t.rows = t.rows.into_iter().skip(de).take(n).collect() } _ => t.rows.truncate(n) },
        "remover_linhas" => match g("modo") {
            "fim" => { let k = t.rows.len().saturating_sub(n); t.rows.truncate(k) } "topo" => { let k = n.min(t.rows.len()); t.rows.drain(..k); }
            "alternadas" => { let mut i = 0; t.rows.retain(|_| { i += 1; i % 2 == 1 }) } "vazias" => t.rows.retain(|r| r.iter().any(|v| !v.vazio())),
            m @ ("duplicadas" | "erros") => { let mut ix = strs(e, "colunas").iter().map(|c| t.col(c)).collect::<Result<Vec<_>>>()?; if ix.is_empty() { ix = (0..t.cols.len()).collect() }
                if m == "erros" { t.rows.retain(|r| !ix.iter().any(|&i| matches!(r[i], V::Err(_)))) } else { let mut seen = HashSet::new(); t.rows.retain(|r| seen.insert(ix.iter().map(|&i| r[i].clone()).collect::<Vec<_>>())) } }
            m => bail!("modo desconhecido: {m}"),
        },
        "substituir" => { let c = col(&t)?; let (de, para, int) = (g("de").to_owned(), g("para").to_owned(), e["inteira"].as_bool().unwrap_or(false)); let tp = t.tipos[c].clone();
            for r in &mut t.rows { let s = r[c].txt(); if matches!(r[c], V::Err(_)) { continue } if (de.is_empty() && r[c].vazio()) || (!de.is_empty() && s == de) { r[c] = if para.is_empty() { V::Null } else { converter(&st(&para), &tp, true) } } else if !int && !de.is_empty() && matches!(r[c], V::Str(_)) && s.contains(&de) { r[c] = st(s.replace(&de, &para)) } } }
        "substituir_erros" => { let c = col(&t)?; let tp = t.tipos[c].clone(); let p = if e["para"].is_null() || g("para").is_empty() && e["para"].is_string() { V::Null } else { converter(&de_js(&e["para"], false), &tp, true) }; for r in &mut t.rows { if matches!(r[c], V::Err(_)) { r[c] = p.clone() } } }
        "preencher" => { let c = col(&t)?; let mut u = V::Null; let mut f = |r: &mut Vec<V>| if r[c].vazio() { r[c] = u.clone() } else { u = r[c].clone() }; if g("direcao") == "cima" { t.rows.iter_mut().rev().for_each(&mut f) } else { t.rows.iter_mut().for_each(&mut f) } }
        "dividir_coluna" => {
            let c = col(&t)?; let d = g("delimitador").to_owned(); if d.is_empty() && e["n"].is_null() { bail!("informe o delimitador ou o número de caracteres") }
            let parts: Vec<Vec<V>> = t.rows.iter().map(|r| { let s = r[c].txt(); if r[c].vazio() { return vec![] } if d.is_empty() { let k = n.max(1); let ch: Vec<char> = s.chars().collect(); ch.chunks(k).map(|x| st(x.iter().collect::<String>())).collect() } else { s.split(&*d).map(|x| st(x.trim())).collect() } }).collect();
            let w = parts.iter().map(Vec::len).max().unwrap_or(1).clamp(1, 50); let base = t.cols[c].clone();
            t.cols.splice(c..=c, (1..=w).map(|i| format!("{base}.{i}"))); t.tipos.splice(c..=c, (0..w).map(|_| "texto".to_string()));
            for (r, mut p) in t.rows.iter_mut().zip(parts) { p.resize(w, V::Null); r.splice(c..=c, p); }
        }
        "mesclar_colunas" => { let ix = strs(e, "colunas").iter().map(|c| t.col(c)).collect::<Result<Vec<_>>>()?; if ix.len() < 2 { bail!("escolha duas ou mais colunas") } let sep = g("separador").to_owned(); let nn = if g("novo").is_empty() { "Mesclado" } else { g("novo") }; t.add(nn, "texto", |r, _| st(ix.iter().filter(|&&i| !matches!(r[i], V::Null)).map(|&i| r[i].txt()).collect::<Vec<_>>().join(&sep)))? }
        "extrair" => {
            let c = col(&t)?; let m = g("modo").to_owned(); let de = e["de"].as_u64().unwrap_or(0) as usize; let d = g("delimitador").to_owned();
            if !["primeiros", "ultimos", "intervalo", "antes", "depois", "comprimento"].contains(&&*m) { bail!("modo desconhecido: {m}") }
            let f = |v: &V| { if v.vazio() { return V::Null } let s = v.txt(); let ch: Vec<char> = s.chars().collect(); match &*m { "comprimento" => V::Num(ch.len() as f64), "primeiros" => st(ch.iter().take(n).collect::<String>()), "ultimos" => st(ch[ch.len().saturating_sub(n)..].iter().collect::<String>()), "intervalo" => st(ch.iter().skip(de).take(n).collect::<String>()), "antes" => st(s.split_once(&*d).map(|x| x.0).unwrap_or(&s)), _ => st(s.split_once(&*d).map(|x| x.1).unwrap_or("")) } };
            if g("novo").is_empty() { for r in &mut t.rows { r[c] = f(&r[c]) } t.tipos[c] = if m == "comprimento" { "inteiro" } else { "texto" }.into() } else { t.add(g("novo"), if m == "comprimento" { "inteiro" } else { "texto" }, |r, _| f(&r[c]))? }
        }
        "texto" => { let c = col(&t)?; let (m, x) = (g("modo"), g("texto")); if !["maiusculas", "minusculas", "capitalizar", "aparar", "limpar", "prefixo", "sufixo"].contains(&m) { bail!("modo desconhecido: {m}") } for r in &mut t.rows { if matches!(r[c], V::Null | V::Err(_)) { continue } let s = r[c].txt(); r[c] = st(match m { "maiusculas" => s.to_uppercase(), "minusculas" => s.to_lowercase(), "capitalizar" => capital(&s), "aparar" => s.trim().into(), "limpar" => s.chars().filter(|c| !c.is_control()).collect(), "prefixo" => format!("{x}{s}"), _ => format!("{s}{x}") }) } t.tipos[c] = "texto".into() }
        "matematica" => { let c = col(&t)?; let v = e["valor"].as_f64().unwrap_or(0.0); let op = g("op"); if !["+", "-", "*", "/", "^", "mod", "abs", "arredondar", "raiz"].contains(&op) { bail!("operação desconhecida: {op}") }
            for r in &mut t.rows { if let Some(x) = r[c].num() { let y = match op { "+" => x + v, "-" => x - v, "*" => x * v, "/" => x / v, "^" => x.powf(v), "mod" => x.rem_euclid(v), "abs" => x.abs(), "raiz" => x.sqrt(), _ => { let k = 10f64.powi(v as i32); (x * k).round() / k } }; r[c] = if y.is_finite() { V::Num(y) } else { V::Err(Arc::from("resultado inválido")) } } } if op != "+" && op != "-" && t.tipos[c] == "inteiro" { t.tipos[c] = "decimal".into() } }
        "data_parte" => { let c = col(&t)?; let p = g("parte"); parte_data(&V::Date(1.0), p)?; let nn = if g("novo").is_empty() { format!("{} {}", t.cols[c], p.replace('_', " ")) } else { g("novo").into() }; t.add(&nn, if p.starts_with("nome") { "texto" } else if p.ends_with("_mes") { "data" } else { "inteiro" }, |r, _| parte_data(&r[c], p).unwrap_or(V::Null))? }
        "coluna_personalizada" => { let vals = dax::coluna(&t, g("formula"))?; let tp = tipo_de(&vals); let mut it = vals.into_iter(); t.add(g("novo"), tp, |_, _| it.next().unwrap_or(V::Null))? }
        "coluna_condicional" => {
            let rs = e["regras"].as_array().filter(|r| !r.is_empty()).ok_or_else(|| anyhow!("faltaram as regras"))?; let ix = rs.iter().map(|r| t.col(r["coluna"].as_str().unwrap_or(""))).collect::<Result<Vec<_>>>()?;
            for r in rs { compara(&V::Num(0.0), r["op"].as_str().unwrap_or(""), &r["valor"])?; }
            let vals: Vec<V> = t.rows.iter().map(|r| { for (q, &i) in rs.iter().zip(&ix) { let op = q["op"].as_str().unwrap_or(""); if matches!(r[i], V::Null) && ![ "=", "<>", "vazio", "nao_vazio", "em", "nao_em"].contains(&op) { return V::Err(Arc::from("a comparação com nulo não dá verdadeiro nem falso")) } if compara_m(&r[i], op, &q["valor"]).unwrap_or(false) { return de_js(&q["saida"], false) } } de_js(&e["senao"], false) }).collect();
            let tp = tipo_de(&vals); let mut it = vals.into_iter(); t.add(g("novo"), tp, |_, _| it.next().unwrap_or(V::Null))?
        }
        "coluna_indice" => { let (i, p) = (e["inicio"].as_f64().unwrap_or(0.0), e["passo"].as_f64().unwrap_or(1.0)); let nn = if g("novo").is_empty() { "Índice" } else { g("novo") }; t.add(nn, "inteiro", |_, k| V::Num(i + p * k as f64))? }
        "agrupar" => {
            let ks = strs(e, "chaves"); let ix = ks.iter().map(|c| t.col(c)).collect::<Result<Vec<_>>>()?;
            let ags = e["agregacoes"].as_array().filter(|a| !a.is_empty()).ok_or_else(|| anyhow!("faltaram as agregações"))?.iter().map(|a| { let op = a["op"].as_str().unwrap_or("linhas"); agrega(op, std::iter::empty())?; Ok((a["novo"].as_str().filter(|x| !x.is_empty()).unwrap_or(op).to_owned(), op.to_owned(), if op == "linhas" { 0 } else { t.col(a["coluna"].as_str().unwrap_or(""))? })) }).collect::<Result<Vec<_>>>()?;
            let (gr, od) = grupos(&t.rows, &ix); let tipos = ix.iter().map(|&i| t.tipos[i].clone()).chain(ags.iter().map(|(_, op, c)| if op == "minimo" || op == "maximo" || op == "primeiro" || op == "ultimo" { t.tipos[*c].clone() } else if ["linhas", "contagem", "distintos"].contains(&&**op) { "inteiro".into() } else { "decimal".into() })).collect();
            let rows = od.into_iter().map(|k| { let rs = &gr[&k]; let mut r = k.clone(); for (_, op, c) in &ags { r.push(agrega(op, rs.iter().map(|&i| &t.rows[i][*c]))?) } Ok(r) }).collect::<Result<_>>()?;
            t = Tab { cols: uniq(ks.into_iter().chain(ags.iter().map(|a| a.0.clone())).collect()), tipos, rows, forma: String::new() }
        }
        "pivotar" => {
            let c = col(&t)?; let v = t.col(g("valores"))?; let op = if g("op").is_empty() { "soma" } else { g("op") }; let ix: Vec<usize> = (0..t.cols.len()).filter(|&i| i != c && i != v).collect();
            let mut hs: Vec<V> = vec![]; let mut seen = HashSet::new(); for r in &t.rows { if seen.insert(r[c].clone()) { hs.push(r[c].clone()) } } if hs.len() > 500 { bail!("a coluna tem {} valores distintos; o limite para pivotar é 500", hs.len()) }
            let (gr, od) = grupos(&t.rows, &ix); let rows = od.into_iter().map(|k| { let rs = &gr[&k]; let mut r = k.clone(); for h in &hs { let vz = if ["linhas", "contagem", "distintos"].contains(&op) { V::Num(0.0) } else { V::Null }; let s: Vec<&V> = rs.iter().filter(|&&i| t.rows[i][c] == *h).map(|&i| &t.rows[i][v]).collect(); r.push(if s.is_empty() { vz } else { agrega(op, s.into_iter())? }) } Ok(r) }).collect::<Result<_>>()?;
            t = Tab { cols: uniq(ix.iter().map(|&i| t.cols[i].clone()).chain(hs.iter().map(V::txt)).collect()), tipos: ix.iter().map(|&i| t.tipos[i].clone()).chain(hs.iter().map(|_| t.tipos[v].clone())).collect(), rows, forma: String::new() }
        }
        "despivotar" => {
            let mut ix = strs(e, "colunas").iter().map(|c| t.col(c)).collect::<Result<Vec<_>>>()?; if e["outras"].as_bool() == Some(true) { ix = (0..t.cols.len()).filter(|i| !ix.contains(i)).collect() } if ix.is_empty() { bail!("escolha as colunas") }
            let k: Vec<usize> = (0..t.cols.len()).filter(|i| !ix.contains(i)).collect(); let nm = |a: &str, d: &str| if g(a).is_empty() { d.to_owned() } else { g(a).to_owned() };
            let rows = t.rows.iter().flat_map(|r| ix.iter().filter(|&&i| !matches!(r[i], V::Null)).map(|&i| k.iter().map(|&j| r[j].clone()).chain([st(&t.cols[i]), r[i].clone()]).collect::<Vec<_>>()).collect::<Vec<_>>()).collect();
            t = Tab { cols: uniq(k.iter().map(|&i| t.cols[i].clone()).chain([nm("atributo", "Atributo"), nm("valor", "Valor")]).collect()), tipos: k.iter().map(|&i| t.tipos[i].clone()).chain(["texto".to_string(), t.tipos[ix[0]].clone()]).collect(), rows, forma: String::new() }
        }
        "transpor" => { if t.rows.len() > 2000 { bail!("tabela grande demais para transpor (limite de 2.000 linhas)") } let rows = (0..t.cols.len()).map(|c| t.rows.iter().map(|r| r[c].clone()).collect()).collect(); let n = t.rows.len(); t = Tab::new((1..=n).map(|i| format!("Column{i}")).collect()); t.rows = rows }
        "inverter" => t.rows.reverse(),
        "acrescentar_consultas" => for q in strs(e, "consultas") { let o = outra(&q)?; for (c, tp) in o.cols.iter().zip(&o.tipos) { if t.col(c).is_err() { t.add(c, tp, |_, _| V::Null)? } } let ix: Vec<Option<usize>> = t.cols.iter().map(|c| o.col(c).ok()).collect(); t.rows.extend(o.rows.iter().map(|r| ix.iter().map(|i| i.map(|i| r[i].clone()).unwrap_or(V::Null)).collect::<Vec<_>>())) },
        "mesclar_consultas" => {
            let o = outra(g("consulta"))?; let a = strs(e, "chaves_esq").iter().map(|c| t.col(c)).collect::<Result<Vec<_>>>()?; let b = strs(e, "chaves_dir").iter().map(|c| o.col(c)).collect::<Result<Vec<_>>>()?; if a.is_empty() || a.len() != b.len() { bail!("informe o mesmo número de chaves dos dois lados") }
            let k = { let c = strs(e, "colunas"); if c.is_empty() { let dir = ["direita", "completa", "anti_direita"].contains(&g("tipo_juncao")); (0..o.cols.len()).filter(|i| dir || !b.contains(i)).collect() } else { c.iter().map(|c| o.col(c)).collect::<Result<Vec<_>>>()? } }; let j = if g("tipo_juncao").is_empty() { "esquerda" } else { g("tipo_juncao") };
            if !["esquerda", "direita", "interna", "completa", "anti_esquerda", "anti_direita"].contains(&j) { bail!("tipo de junção desconhecido: {j}") }
            let (gr, _) = grupos(&o.rows, &b); let mut used = vec![false; o.rows.len()]; let w = t.cols.len(); let mut rows = vec![];
            for r in t.rows { let ks: Vec<V> = a.iter().map(|&i| r[i].clone()).collect(); match gr.get(&ks) {
                Some(m) => for &i in m { used[i] = true; if !j.starts_with("anti") { rows.push(r.iter().cloned().chain(k.iter().map(|&c| o.rows[i][c].clone())).collect()) } if rows.len() > MAX_LINHAS { bail!("a junção passou de {MAX_LINHAS} linhas") } },
                None => if ["esquerda", "completa", "anti_esquerda"].contains(&j) { rows.push(r.into_iter().chain(k.iter().map(|_| V::Null)).collect::<Vec<_>>()) } } }
            if ["direita", "completa", "anti_direita"].contains(&j) { for (i, u) in used.iter().enumerate() { if !u { let mut r = vec![V::Null; w]; r.extend(k.iter().map(|&c| o.rows[i][c].clone())); rows.push(r) } } }
            let q = g("consulta").to_owned(); let nv: Vec<String> = k.iter().map(|&c| if t.cols.contains(&o.cols[c]) { format!("{q}.{}", o.cols[c]) } else { o.cols[c].clone() }).collect(); t.cols = uniq(t.cols.into_iter().chain(nv).collect()); t.tipos.extend(k.iter().map(|&c| o.tipos[c].clone())); t.rows = rows
        }
        x => bail!("etapa desconhecida: {x}. Etapas: {ETAPAS}"),
    }
    Ok(t)
}
/// Hora, duração e data com fuso chegam como texto de exibição; aqui viram número ou data para o modelo.
pub fn exotico(v: &V, tipo: &str) -> V {
    let V::Str(s) = v else { return v.clone() }; if tipo == "datahorafuso" { let s = s.trim(); let s = s.rsplit_once(' ').filter(|x| x.1.starts_with(['+', '-'])).map_or(s, |x| x.0); return ler_data(s).map(V::Date).unwrap_or(V::Null) }
    let (neg, s) = s.strip_prefix('-').map_or((false, &**s), |x| (true, x)); let (d, h) = match s.split_once('.') { Some((d, h)) if h.contains(':') => (d.parse::<f64>().unwrap_or(0.0), h), _ => (0.0, s) }; let p: Vec<f64> = h.split(':').filter_map(|x| x.replace(',', ".").parse().ok()).collect(); let x = d + p.iter().zip([3600.0, 60.0, 1.0]).map(|(a, b)| a * b).sum::<f64>() / 86400.0; let x = if neg { -x } else { x }; if tipo == "hora" { V::Date(x) } else { V::Num(x) }
}
pub fn tipo_de(v: &[V]) -> &'static str { let mut it = v.iter().filter(|x| !matches!(x, V::Null | V::Err(_))); match it.next() { None => "qualquer", Some(V::Num(_)) => if v.iter().all(|x| x.num().is_none_or(|n| n.fract() == 0.0)) { "inteiro" } else { "decimal" }, Some(V::Date(_)) => "data", Some(V::Bool(_)) => "logico", _ => "texto" } }
type Gr = (HashMap<Vec<V>, Vec<usize>>, Vec<Vec<V>>);
fn grupos(rows: &[Vec<V>], ix: &[usize]) -> Gr { let mut m: HashMap<Vec<V>, Vec<usize>> = HashMap::new(); let mut od = vec![]; for (i, r) in rows.iter().enumerate() { let k: Vec<V> = ix.iter().map(|&c| r[c].clone()).collect(); m.entry(k.clone()).or_insert_with(|| { od.push(k); vec![] }).push(i) } (m, od) }
/// Qualidade, distribuição e estatística de cada coluna.
pub fn perfil(t: &Tab) -> Value {
    json!(t.cols.iter().enumerate().map(|(c, n)| { let tot = t.rows.len().max(1) as f64; let er = t.rows.iter().filter(|r| matches!(r[c], V::Err(_))).count(); let vz = t.rows.iter().filter(|r| r[c].vazio()).count(); let mut f: HashMap<&V, usize> = HashMap::new(); for r in &t.rows { *f.entry(&r[c]).or_default() += 1 }
        let mut top: Vec<_> = f.iter().collect(); top.sort_by(|a, b| b.1.cmp(a.1).then_with(|| ord(a.0, b.0))); let ag = |op: &str| agrega(op, t.rows.iter().map(|r| &r[c])).map(|v| v.js()).unwrap_or(Value::Null); let nm = t.rows.iter().any(|r| matches!(r[c], V::Num(_)));
        json!({"coluna": n, "tipo": t.tipos[c], "validos": ((tot - er as f64 - vz as f64) / tot * 100.0).round().max(0.0), "erros": er, "vazios": vz, "distintos": f.len(), "unicos": f.values().filter(|&&x| x == 1).count(), "minimo": ag("minimo"), "maximo": ag("maximo"), "media": if nm { ag("media") } else { Value::Null }, "desvio": if nm { ag("desvio") } else { Value::Null }, "frequentes": top.iter().take(8).map(|(v, n)| json!([v.js(), n])).collect::<Vec<_>>()}) }).collect::<Vec<_>>())
}
