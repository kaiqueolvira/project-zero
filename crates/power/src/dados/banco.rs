//! Banco local: esquema (JSON) + uma tabela SQLite por tabela do usuário. É a fonte de dados dos outros apps do grupo.
use super::periodo;
use crate::{bi::tabela::{compara, de_js, ler_data, ler_num, ord, V}, fmt, fx::{self, X}, novo_id, txt};
use anyhow::{anyhow, bail, Context, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use rusqlite::{functions::FunctionFlags, params, params_from_iter, types::Value as S, Connection, OptionalExtension};
use serde_json::{json, Map, Value};
use so_core::Ctx;
use std::{collections::{HashMap, HashSet}, path::PathBuf, sync::Arc};

pub const TIPOS: &[(&str, &str)] = &[("texto", "Texto"), ("longo", "Texto longo"), ("inteiro", "Número inteiro"), ("decimal", "Número decimal"), ("moeda", "Moeda"), ("percentual", "Percentual"), ("data", "Data"), ("datahora", "Data e hora"), ("logico", "Sim/Não"), ("escolha", "Escolha"), ("multipla", "Escolhas (várias)"), ("pesquisa", "Pesquisa (relação)"), ("autonumeracao", "Numeração automática"), ("email", "E-mail"), ("telefone", "Telefone"), ("url", "Endereço (URL)"), ("arquivo", "Arquivo"), ("imagem", "Imagem"), ("formula", "Fórmula"), ("acumulada", "Acumulada"), ("referencia", "Referência (qualquer tabela)"), ("partes", "Lista de partes (registros e e-mails)")];
pub const OPS: &[&str] = &["=", "<>", ">", ">=", "<", "<=", "contem", "nao_contem", "comeca", "nao_comeca", "termina", "nao_termina", "vazio", "nao_vazio", "em", "nao_em", "entre", "nao_entre"];
#[path = "consulta_xml.rs"]
pub mod consulta_xml;
pub type Def = Value;
pub struct Bd { pub c: Connection, pub dir: PathBuf, defs: std::cell::RefCell<Option<Arc<Vec<Def>>>>, /** formulário de onde vem a gravação */ pub form: std::cell::RefCell<Option<String>>, /** falhas e fila dos fluxos de trabalho desta gravação */ pub pend: std::cell::RefCell<super::trabalhos::Pendente> }

pub fn norm(s: &str) -> String { s.to_lowercase().chars().map(|c| match c { 'á' | 'à' | 'â' | 'ã' | 'ä' => 'a', 'é' | 'è' | 'ê' | 'ë' => 'e', 'í' | 'ì' | 'î' | 'ï' => 'i', 'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o', 'ú' | 'ù' | 'û' | 'ü' => 'u', 'ç' => 'c', 'ñ' => 'n', c => c }).collect() }
/// Nome lógico: letras sem acento, números e _.
pub fn slug(s: &str) -> String { let mut o = String::new(); for c in norm(s.trim()).chars() { if c.is_ascii_alphanumeric() { o.push(c) } else if !o.ends_with('_') && !o.is_empty() { o.push('_') } } let o = o.trim_end_matches('_').chars().take(60).collect::<String>(); if o.starts_with(|c: char| c.is_ascii_digit()) { format!("n{o}") } else { o } }
pub fn lista<'a>(v: &'a Value, k: &str) -> &'a [Value] { v[k].as_array().map(Vec::as_slice).unwrap_or(&[]) }
pub fn arr<'a>(v: &'a mut Value, k: &str) -> &'a mut Vec<Value> { if !v[k].is_array() { v[k] = json!([]) } v[k].as_array_mut().expect("lista") }
pub fn agora() -> String { super::fusos::agora().format("%Y-%m-%dT%H:%M:%S").to_string() }
/// Nome da coluna no SQL; data e hora volta no fuso da pessoa.
fn no_sql(al: &str, c: &Value) -> String { let n = txt(c, "nome"); if txt(c, "tipo") == "datahora" { format!("loc({al}.c_{n})") } else { format!("{al}.c_{n}") } }
/// Valor convertido → como fica no banco: o horário de cada pessoa vai em UTC.
pub fn no_banco(c: &Value, v: S) -> S { match v { S::Text(t) if txt(c, "tipo") == "datahora" && txt(c, "comportamento") == "usuario" => S::Text(super::fusos::guarda(&t)), v => v } }
fn numerico(t: &str) -> bool { matches!(t, "inteiro" | "decimal" | "moeda" | "percentual") }
fn curto(t: &str) -> bool { matches!(t, "texto" | "email" | "telefone" | "url" | "autonumeracao" | "longo") }
pub fn coluna<'a>(d: &'a Def, n: &str) -> Result<&'a Value> { lista(d, "colunas").iter().find(|c| txt(c, "nome") == n).or_else(|| lista(d, "colunas").iter().find(|c| fx::igual(txt(c, "rotulo"), n) || slug(n) == txt(c, "nome"))).ok_or_else(|| anyhow!("a tabela {} não tem a coluna '{n}'", txt(d, "nome"))) }
fn sis(n: &str) -> Option<&'static str> { Some(match n { "_id" => "id", "_criado" => "criado", "_modificado" => "modificado", "_ativo" => "estado", _ => return None }) }
pub fn sql_v(s: S) -> Value { match s { S::Null => Value::Null, S::Integer(i) => json!(i), S::Real(r) => if r.fract() == 0.0 && r.abs() < 9e15 { json!(r as i64) } else { json!(r) }, S::Text(t) => json!(t), S::Blob(_) => Value::Null } }
pub fn iso(d: f64) -> String { V::Date(d).js().as_str().unwrap_or("").to_owned() }
/// Hierarquia de uma tabela que aponta para ela mesma.
const ARVORE: &[&str] = &["abaixo", "abaixo_ou_igual", "nao_abaixo", "acima", "acima_ou_igual"];
fn relativo(op: &str, v: &Value) -> Result<Option<(f64, f64)>> { periodo::intervalo(op, v, periodo::agora(), &periodo::fiscal()) }
/// Separa a negação do operador: `nao_comeca` = não (`comeca`).
fn nega(op: &str) -> (&str, bool) { match op { "nao_comeca" => ("comeca", true), "nao_termina" => ("termina", true), "nao_entre" => ("entre", true), _ => (op, false) } }
pub fn op_ok(op: &str) -> bool { op == "coringa" || OPS.contains(&op) || periodo::RELATIVOS.contains(&op) || periodo::FISCAIS.contains(&op) || ARVORE.contains(&op) }
/// Resume valores: contagem de linhas, de preenchidos, de distintos, soma, média, mínimo e máximo.
pub fn resume<'a>(op: &str, v: impl Iterator<Item = &'a Value>) -> Result<Option<f64>> {
    let v: Vec<&Value> = v.collect(); let n: Vec<f64> = v.iter().filter_map(|x| x.as_f64().or_else(|| x.as_bool().map(|b| b as i64 as f64))).collect();
    Ok(match op { "contagem" => Some(v.len() as f64), "contagem_coluna" => Some(v.iter().filter(|x| !x.is_null()).count() as f64), "contagem_distinta" => Some(v.iter().filter(|x| !x.is_null()).map(|x| norm(&x.to_string())).collect::<HashSet<_>>().len() as f64),
        "soma" => Some(n.iter().sum()), "media" if !n.is_empty() => Some(n.iter().sum::<f64>() / n.len() as f64), "minimo" => n.iter().copied().reduce(f64::min), "maximo" => n.iter().copied().reduce(f64::max), "media" => None, _ => bail!("operação desconhecida: {op}. Use contagem, contagem_coluna, contagem_distinta, soma, media, minimo ou maximo") })
}

struct Sql { joins: String, js: HashMap<String, (String, Def)>, p: Vec<S>, aliases: usize }
pub struct Achados { pub total: usize, pub linhas: Vec<Map<String, Value>> }

impl Bd {
    /// Banco visto por outro app do grupo.
    pub fn vizinho(c: &Ctx) -> Result<Bd> { Bd::em(c.dir.parent().ok_or_else(|| anyhow!("pasta de dados inválida"))?.join("dados")) }
    pub fn abrir(c: &Ctx) -> Result<Bd> { Bd::em(c.dir.clone()) }
    pub fn em(dir: PathBuf) -> Result<Bd> {
        std::fs::create_dir_all(&dir)?; let c = Connection::open(dir.join("dados.db"))?; c.busy_timeout(std::time::Duration::from_secs(8))?;
        c.execute_batch(super::trabalhos::TABELAS)?; c.execute_batch(super::tarefas::TABELAS)?; c.execute_batch(super::fluxodados::TABELAS)?; c.execute_batch(super::funcoes::TABELAS)?; c.execute_batch(super::trazer::TABELAS)?; c.execute_batch(super::avancado::TABELAS)?; c.execute_batch(super::assistente::TABELAS)?; c.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; CREATE TABLE IF NOT EXISTS _tabelas(nome TEXT PRIMARY KEY, ordem INTEGER, def TEXT NOT NULL); CREATE TABLE IF NOT EXISTS _escolhas(nome TEXT PRIMARY KEY, def TEXT NOT NULL); CREATE TABLE IF NOT EXISTS _nn(id TEXT PRIMARY KEY, def TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS _auditoria(id INTEGER PRIMARY KEY AUTOINCREMENT, quando TEXT, tabela TEXT, registro TEXT, acao TEXT, mudancas TEXT, origem TEXT); CREATE INDEX IF NOT EXISTS _aud_i ON _auditoria(tabela, registro);
            CREATE TABLE IF NOT EXISTS _eventos(id INTEGER PRIMARY KEY AUTOINCREMENT, tabela TEXT, registro TEXT, acao TEXT, colunas TEXT, quando TEXT); CREATE TABLE IF NOT EXISTS _notas(id TEXT PRIMARY KEY, tabela TEXT, registro TEXT, quando TEXT, texto TEXT); CREATE TABLE IF NOT EXISTS _config(nome TEXT PRIMARY KEY, valor TEXT NOT NULL);")?; super::atividades::migra(&c)?;
        c.create_scalar_function("norm", 1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, |x| Ok(match x.get::<S>(0)? { S::Text(t) => S::Text(norm(&t)), v => v }))?;
        c.create_scalar_function("loc", 1, FunctionFlags::SQLITE_UTF8, |x| Ok(match x.get::<S>(0)? { S::Text(t) => S::Text(super::fusos::mostra(&t)), v => v }))?;
        c.create_scalar_function("pfiscal", 1, FunctionFlags::SQLITE_UTF8, |x| Ok(match x.get::<S>(0)? { S::Text(t) => ler_data(&t).map(|d| S::Integer(periodo::codigo_fiscal(d))).unwrap_or(S::Null), _ => S::Null }))?;
        let b = Bd { c, dir, defs: Default::default(), form: Default::default(), pend: Default::default() }; periodo::define_fiscal(b.config("fiscal")?.and_then(|v| periodo::Fiscal::de(&v).ok()).unwrap_or_default()); super::fusos::usa(b.config("pessoal")?.and_then(|v| v["fuso"].as_i64())); super::ajustes::usa(&b)?; Ok(b)
    }
    pub fn config(&self, n: &str) -> Result<Option<Value>> { Ok(self.c.query_row("SELECT valor FROM _config WHERE nome = ?", [n], |r| r.get::<_, String>(0)).optional()?.and_then(|s| serde_json::from_str(&s).ok())) }
    pub fn grava_config(&self, n: &str, v: &Value) -> Result<()> { self.c.execute("INSERT INTO _config VALUES(?1, ?2) ON CONFLICT(nome) DO UPDATE SET valor = ?2", params![n, v.to_string()])?; Ok(()) }
    /// Avisa a tela do app Dados que algo mudou por fora.
    pub fn avisa(&self) { crate::avisa_tela(&self.dir) }
    // ---------- esquema ----------
    pub fn defs(&self) -> Result<Arc<Vec<Def>>> {
        if let Some(d) = &*self.defs.borrow() { return Ok(d.clone()) }
        let mut q = self.c.prepare("SELECT def FROM _tabelas ORDER BY ordem, nome")?; let v = q.query_map([], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?.iter().map(|s| serde_json::from_str(s).context("esquema corrompido")).collect::<Result<Vec<Def>>>()?;
        let v = Arc::new(v); *self.defs.borrow_mut() = Some(v.clone()); Ok(v)
    }
    pub fn def(&self, n: &str) -> Result<Def> { let d = self.defs()?; d.iter().find(|t| txt(t, "nome") == n).or_else(|| d.iter().find(|t| fx::igual(txt(t, "rotulo"), n) || fx::igual(txt(t, "plural"), n) || slug(n) == txt(t, "nome"))).cloned().ok_or_else(|| anyhow!("tabela não encontrada: {n}. Existem: {}", d.iter().map(|t| txt(t, "nome")).collect::<Vec<_>>().join(", "))) }
    pub fn grava_def(&self, d: &Def) -> Result<()> { let mut x = d.clone(); if let Some(v) = self.defs()?.iter().find(|v| v["nome"] == d["nome"]) { super::solucoes::guarda_travas(v, &mut x)? } let d = &x; self.c.execute("INSERT INTO _tabelas(nome, ordem, def) VALUES(?1, (SELECT COALESCE(MAX(ordem), 0) + 1 FROM _tabelas), ?2) ON CONFLICT(nome) DO UPDATE SET def = ?2", params![txt(d, "nome"), d.to_string()])?; *self.defs.borrow_mut() = None; Ok(()) }
    /// Roda tudo ou nada.
    pub fn tudo<R>(&self, f: impl FnOnce(&Bd) -> Result<R>) -> Result<R> { let (abre, fecha, volta) = if self.c.is_autocommit() { ("BEGIN IMMEDIATE", "COMMIT", "ROLLBACK") } else { ("SAVEPOINT s", "RELEASE s", "ROLLBACK TO s; RELEASE s") }; self.c.execute_batch(abre)?; match f(self) { Ok(r) => { self.c.execute_batch(fecha)?; Ok(r) } Err(e) => { self.c.execute_batch(volta)?; *self.defs.borrow_mut() = None; Err(e) } } }
    pub fn escolhas(&self) -> Result<Vec<Value>> { let mut q = self.c.prepare("SELECT def FROM _escolhas ORDER BY nome")?; let v = q.query_map([], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?; Ok(v.iter().filter_map(|s| serde_json::from_str(s).ok()).collect()) }
    pub fn nns(&self) -> Result<Vec<Value>> { let mut q = self.c.prepare("SELECT def FROM _nn ORDER BY id")?; let v = q.query_map([], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?; Ok(v.iter().filter_map(|s| serde_json::from_str(s).ok()).collect()) }
    /// Opções de uma coluna de escolha: próprias ou de um conjunto global.
    pub fn opcoes(&self, c: &Value) -> Result<Vec<Value>> { let g = txt(c, "conjunto"); if g.is_empty() { return Ok(lista(c, "opcoes").to_vec()) } if g == "moedas" { return super::moedas::opcoes(self) } Ok(self.escolhas()?.iter().find(|e| txt(e, "nome") == g).map(|e| lista(e, "opcoes").to_vec()).unwrap_or_default()) }
    pub fn cria_coluna_sql(&self, t: &str, c: &Value) -> Result<()> { if matches!(txt(c, "tipo"), "formula" | "acumulada") { return Ok(()) } let tp = match txt(c, "tipo") { "inteiro" | "logico" => "INTEGER", "decimal" | "moeda" | "percentual" => "REAL", _ => "TEXT" }; self.c.execute_batch(&format!("ALTER TABLE t_{t} ADD COLUMN c_{} {tp};", txt(c, "nome")))?; if txt(c, "tipo") == "pesquisa" { self.c.execute_batch(&format!("CREATE INDEX IF NOT EXISTS i_{t}_{0} ON t_{t}(c_{0});", txt(c, "nome")))? } Ok(()) }

    // ---------- leitura ----------
    fn expr(&self, q: &mut Sql, d: &Def, al: &str, cam: &str) -> Result<(String, Value)> {
        if let Some(s) = sis(cam) { return Ok((if matches!(s, "criado" | "modificado") { format!("loc({al}.{s})") } else { format!("{al}.{s}") }, json!({"nome": cam, "tipo": if cam == "_ativo" { "logico" } else if cam == "_id" { "texto" } else { "datahora" }}))) }
        if let Some((a, r)) = cam.split_once('.') {
            let c = coluna(d, a)?; if txt(c, "especie") == "json" { let p = super::avancado::caminho_json(r)?; return Ok((format!("json_extract({al}.c_{}, '{p}')", txt(c, "nome")), json!({"nome": cam, "rotulo": cam, "tipo": "texto", "json": true}))) } if txt(c, "tipo") != "pesquisa" { bail!("'{a}' não é uma pesquisa; não dá para seguir para '{r}'") } let k = format!("{al}.{}", txt(c, "nome"));
            if !q.js.contains_key(&k) { q.aliases += 1; if q.aliases > 12 { bail!("relações demais na mesma consulta") } let j = format!("j{}", q.aliases); let dd = self.def(txt(c, "tabela"))?; q.joins += &format!(" LEFT JOIN t_{} {j} ON {j}.id = {al}.c_{}", txt(&dd, "nome"), txt(c, "nome")); q.js.insert(k.clone(), (j, dd)); }
            let (j, dd) = q.js[&k].clone(); return self.expr(q, &dd, &j, r)
        }
        let c = coluna(d, cam)?.clone();
        if txt(&c, "tipo") == "acumulada" { let e = self.acumulada(q, d, al, &c)?; let mut c = c; c["tipo"] = json!(if txt(&c, "resultado").is_empty() { "decimal" } else { txt(&c, "resultado") }); return Ok((e, c)) } Ok((no_sql(al, &c), c))
    }
    /// Soma/contagem dos registros filhos, como subconsulta.
    fn acumulada(&self, q: &mut Sql, d: &Def, al: &str, c: &Value) -> Result<String> {
        let f = self.def(txt(c, "tabela"))?; let lk = coluna(&f, txt(c, "relacao"))?; if txt(lk, "tipo") != "pesquisa" || txt(lk, "tabela") != txt(d, "nome") { bail!("a coluna acumulada '{}' aponta para uma relação que não existe mais", txt(c, "rotulo")) }
        q.aliases += 1; let r = format!("r{}", q.aliases); let op = txt(c, "op"); let mut e = if op == "contagem" { "COUNT(*)".to_owned() } else { let k = coluna(&f, txt(c, "coluna"))?; if matches!(txt(k, "tipo"), "formula" | "acumulada") { bail!("não dá para acumular uma coluna calculada") } format!("{}({})", match op { "soma" => "SUM", "media" => "AVG", "minimo" => "MIN", "maximo" => "MAX", _ => bail!("operação desconhecida: {op}") }, if matches!(txt(k, "tipo"), "decimal" | "moeda" | "percentual") { format!("ROUND({}, {})", no_sql(&r, k), c["casas"].as_i64().unwrap_or(k["casas"].as_i64().unwrap_or(if txt(k, "tipo") == "percentual" { 4 } else { 2 })).clamp(0, 10)) } else { no_sql(&r, k) }) };
        if op == "soma" { e = format!("COALESCE({e}, 0)") } let mut w = if c["hierarquia"] == true { let pai = lista(d, "colunas").iter().find(|x| x["hierarquia"] == true && txt(x, "tipo") == "pesquisa").ok_or_else(|| anyhow!("a tabela não tem mais hierarquia"))?; format!("{r}.c_{} IN (WITH RECURSIVE h(i, n) AS (SELECT {al}.id, 0 UNION SELECT t.id, h.n + 1 FROM t_{} t JOIN h ON t.c_{} = h.i WHERE h.n < 10) SELECT i FROM h) AND {r}.estado = 1", txt(lk, "nome"), txt(d, "nome"), txt(pai, "nome")) } else { format!("{r}.c_{} = {al}.id AND {r}.estado = 1", txt(lk, "nome")) }; if c["filtro"].is_object() { let mut s = Sql { joins: String::new(), js: HashMap::new(), p: vec![], aliases: q.aliases }; let x = self.onde(&mut s, &f, &r, &c["filtro"])?; if !s.joins.is_empty() { bail!("o filtro da acumulada só aceita colunas da própria tabela") } if !x.is_empty() { w += &format!(" AND {x}"); q.p.extend(s.p) } }
        Ok(format!("(SELECT {e} FROM t_{} {r} WHERE {w})", txt(&f, "nome")))
    }
    fn onde(&self, q: &mut Sql, d: &Def, al: &str, f: &Value) -> Result<String> {
        let mut v = vec![]; for c in lista(f, "condicoes") { let s = if c["relacionada"].is_object() { self.relacionada(q, d, al, c)? } else if c["condicoes"].is_array() { self.onde(q, d, al, c)? } else { self.cond(q, d, al, c)? }; if !s.is_empty() { v.push(s) } }
        Ok(match v.len() { 0 => String::new(), 1 => v.remove(0), _ => format!("({})", v.join(if txt(f, "juncao") == "ou" { " OR " } else { " AND " })) })
    }
    fn cond(&self, q: &mut Sql, d: &Def, al: &str, c: &Value) -> Result<String> {
        let (cam, op, v) = (txt(c, "coluna"), if txt(c, "op").is_empty() { "=" } else { txt(c, "op") }, &c["valor"]); if !op_ok(op) { bail!("operador desconhecido: {op}. Use: {}", OPS.join(", ")) }
        if let (o, true) = nega(op) { let x = self.cond(q, d, al, &json!({"coluna": cam, "op": o, "valor": v}))?; return Ok(if x.is_empty() { x } else { format!("(NOT COALESCE({x}, 0))") }) }
        if ARVORE.contains(&op) { return self.arvore(q, d, al, cam, op, v) }
        let base = q.p.len(); let (mut e, mut col) = self.expr(q, d, al, cam)?; if q.p.len() > base && !matches!(op, "=" | "<>" | ">" | ">=" | "<" | "<=" | "vazio" | "nao_vazio") { bail!("operador não aceito nesta coluna acumulada") }
        if col["json"] == true { col["tipo"] = json!(match v { Value::Number(_) => "decimal", Value::Bool(_) => "logico", _ => "texto" }); col["casas"] = json!(10) }
        let tipo = txt(&col, "tipo").to_owned(); if op == "vazio" { return Ok(format!("({e} IS NULL OR {e} = '')")) } if op == "nao_vazio" { return Ok(format!("({e} IS NOT NULL AND {e} <> '')")) }
        if txt(c, "tipo_valor") == "coluna" {
            if !matches!(op, "=" | "<>" | ">" | ">=" | "<" | "<=") { bail!("entre duas colunas use =, <>, >, >=, < ou <=") } let (y, k) = self.expr(q, d, al, v.as_str().ok_or_else(|| anyhow!("informe a outra coluna"))?)?; let (a, b) = if curto(&tipo) && curto(txt(&k, "tipo")) { (format!("norm({e})"), format!("norm({y})")) } else { (e, y) };
            return Ok(match op { "=" => format!("{a} IS {b}"), "<>" => format!("{a} IS NOT {b}"), _ => format!("{a} {op} {b}") })
        }
        if tipo == "multipla" && matches!(op, "contem" | "nao_contem" | "em" | "nao_em") { let mut o = vec![]; for x in v.as_array().cloned().unwrap_or_else(|| s_lista(v)) { o.push(self.cond(q, d, al, &json!({"coluna": cam, "op": "=", "valor": x}))?) } if o.is_empty() { bail!("escolha ao menos uma opção") } return Ok(format!("{}({})", if op.starts_with("nao") { "NOT " } else { "" }, o.join(" OR "))) }
        if (periodo::RELATIVOS.contains(&op) || periodo::FISCAIS.contains(&op)) && !matches!(tipo.as_str(), "data" | "datahora") { bail!("'{op}' só vale para colunas de data") } if (tipo == "data" || col["comportamento"] == "data") && (op.ends_with("_horas") || op.ends_with("_minutos")) { bail!("a coluna '{}' não guarda hora; use dias", txt(&col, "rotulo")) }
        if let Some((div, resto, cmp, n)) = periodo::teste_fiscal(op, v)? { return Ok(format!("COALESCE(pfiscal({e}){} {cmp} {n}, 0)", if div { " / 100" } else if resto { " % 100" } else { "" })) }
        if let Some((a, z)) = relativo(op, v)? { q.p.push(S::Text(iso(a))); q.p.push(S::Text(iso(z))); return Ok(format!("({e} >= ? AND {e} < ?)")) }
        if matches!(tipo.as_str(), "referencia" | "partes") { return super::atividades::cond(self, &col, &e, op, v, &mut q.p) }
        if ["contem", "nao_contem", "comeca", "termina", "coringa"].contains(&op) || tipo == "pesquisa" && matches!(op, "<" | ">" | "<=" | ">=") {
            if tipo == "pesquisa" { let p = txt(&self.def(txt(&col, "tabela"))?, "principal").to_owned(); (e, col) = self.expr(q, d, al, &format!("{cam}.{p}"))?; }
            let s = norm(&v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string())).replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"); let s = match op { "comeca" => format!("{s}%"), "termina" => format!("%{s}"), "coringa" => format!("{}%", s.trim_end_matches('*').replace('*', "%")), _ => format!("%{s}%") };
            let _ = col; q.p.push(S::Text(s)); return Ok(format!("COALESCE(norm({e}), '') {}LIKE ? ESCAPE '\\'", if op == "nao_contem" { "NOT " } else { "" }))
        }
        if op == "em" || op == "nao_em" { let l = v.as_array().ok_or_else(|| anyhow!("'{op}' precisa de uma lista"))?; if l.is_empty() { return Ok(if op == "em" { "0" } else { "1" }.into()) } let mut o = vec![]; for x in l { o.push(self.cond(q, d, al, &json!({"coluna": cam, "op": "=", "valor": x}))?) } let x = o.join(" OR "); return Ok(if op == "nao_em" { format!("NOT COALESCE({x}, 0)") } else { format!("({x})") }) }
        if op == "entre" { let l = v.as_array().filter(|l| l.len() == 2).ok_or_else(|| anyhow!("'entre' precisa de [início, fim]"))?; let mut o = vec![]; for (x, k) in l.iter().zip([">=", "<="]) { if !x.is_null() { o.push(self.cond(q, d, al, &json!({"coluna": cam, "op": k, "valor": x}))?) } } return Ok(if o.is_empty() { String::new() } else { format!("({})", o.join(" AND ")) }) }
        if v.is_null() || v.as_str() == Some("") { return Ok(match op { "=" => format!("({e} IS NULL OR {e} = '')"), "<>" => format!("({e} IS NOT NULL AND {e} <> '')"), _ => bail!("falta o valor para comparar '{cam}'") }) }
        if tipo == "multipla" { let o = self.opcao(&col, v)?; q.p.push(S::Text(format!("%{}%", json!(o)))); return Ok(format!("COALESCE({e}, '') {}LIKE ?", if op == "<>" { "NOT " } else { "" })) }
        let k = if sis(cam.rsplit('.').next().unwrap_or("")).is_some() || q.p.len() > base { match v { Value::Number(n) => S::Real(n.as_f64().unwrap_or(0.0)), Value::Bool(b) => S::Integer(*b as i64), v => S::Text(v.as_str().unwrap_or("").to_owned()) } } else { self.converte(&col, v)? };
        // data sem hora comparada com data e hora: vale o dia inteiro
        if tipo == "datahora" { if let S::Text(t) = &k { if t.len() == 10 { match op { "=" => { q.p.push(S::Text(format!("{t}%"))); return Ok(format!("{e} LIKE ?")) } "<=" => { q.p.push(S::Text(format!("{t}T23:59:59"))); return Ok(format!("{e} <= ?")) } ">" => { q.p.push(S::Text(format!("{t}T23:59:59"))); return Ok(format!("{e} > ?")) } _ => {} } } } }
        let tx = curto(&tipo); q.p.push(match k { S::Text(t) if tx => S::Text(norm(&t)), k => k }); let e = if tx { format!("norm({e})") } else { e }; Ok(if op == "<>" { format!("({e} IS NULL OR {e} <> ?)") } else { format!("{e} {op} ?") })
    }
    /// Existe (ou não) registro ligado: N:1 `{coluna}`, 1:N `{tabela, coluna}` ou N:N `{nn}`, com condições próprias.
    fn relacionada(&self, q: &mut Sql, d: &Def, al: &str, c: &Value) -> Result<String> {
        let l = &c["relacionada"]; q.aliases += 1; if q.aliases > 40 { bail!("relações demais na mesma consulta") } let r = format!("e{}", q.aliases); let eu = txt(d, "nome");
        let (f, de, liga) = if !txt(l, "nn").is_empty() { let n = self.nns()?.into_iter().find(|n| txt(n, "id") == txt(l, "nn")).ok_or_else(|| anyhow!("relação N:N não encontrada"))?; let (a, z) = if txt(&n, "a") == eu { ("a", "b") } else if txt(&n, "b") == eu { ("b", "a") } else { bail!("a relação N:N não é desta tabela") }; let f = self.def(txt(&n, z))?; let t = txt(&f, "nome").to_owned(); (f, format!("nn_{} n{r} JOIN t_{t} {r} ON {r}.id = n{r}.{z}", txt(&n, "id")), format!("n{r}.{a} = {al}.id")) }
            else if !txt(l, "tabela").is_empty() { let f = self.def(txt(l, "tabela"))?; let k = coluna(&f, txt(l, "coluna"))?.clone(); if txt(&k, "tipo") != "pesquisa" || txt(&k, "tabela") != eu { bail!("'{}' não aponta para {}", txt(l, "coluna"), txt(d, "rotulo")) } let t = txt(&f, "nome").to_owned(); (f, format!("t_{t} {r}"), format!("{r}.c_{} = {al}.id", txt(&k, "nome"))) }
            else { let k = coluna(d, txt(l, "coluna"))?.clone(); if txt(&k, "tipo") != "pesquisa" { bail!("'{}' não é uma pesquisa", txt(l, "coluna")) } let f = self.def(txt(&k, "tabela"))?; let t = txt(&f, "nome").to_owned(); (f, format!("t_{t} {r}"), format!("{r}.id = {al}.c_{}", txt(&k, "nome"))) };
        if self.usa_formula(&f, c) { bail!("o filtro da tabela ligada não aceita coluna de fórmula") }
        let mut s = Sql { joins: String::new(), js: HashMap::new(), p: vec![], aliases: q.aliases }; let x = self.onde(&mut s, &f, &r, c)?; q.aliases = s.aliases; q.p.extend(s.p); Ok(format!("{}EXISTS(SELECT 1 FROM {de}{} WHERE {liga} AND {r}.estado = 1{})", if c["nao"] == true { "NOT " } else { "" }, s.joins, if x.is_empty() { x } else { format!(" AND {x}") }))
    }
    /// Filtro pela hierarquia: a própria tabela quando a coluna aponta para ela, ou a tabela ligada.
    fn arvore(&self, q: &mut Sql, d: &Def, al: &str, cam: &str, op: &str, v: &Value) -> Result<String> {
        let (e, col) = self.expr(q, d, al, cam)?; let alvo = if cam == "_id" { d.clone() } else if txt(&col, "tipo") == "pesquisa" { self.def(txt(&col, "tabela"))? } else { bail!("'{cam}' não é uma pesquisa: não tem hierarquia") }; let t = txt(&alvo, "nome").to_owned(); let propria = cam != "_id" && !cam.contains('.') && t == txt(d, "nome");
        let pai = if propria { txt(&col, "nome").to_owned() } else { lista(&alvo, "colunas").iter().filter(|c| txt(c, "tipo") == "pesquisa" && txt(c, "tabela") == t).max_by_key(|c| c["hierarquia"] == true).map(|c| txt(c, "nome").to_owned()).ok_or_else(|| anyhow!("a tabela '{}' não tem hierarquia: falta uma pesquisa para ela mesma", txt(&alvo, "rotulo")))? };
        let e = if propria { format!("{al}.id") } else { e }; let id = self.converte(&json!({"nome": pai, "rotulo": alvo["rotulo"], "tipo": "pesquisa", "tabela": t}), v)?; if id == S::Null { bail!("escolha o registro da hierarquia") } q.p.push(id.clone());
        let passo = if op.contains("acima") { format!("SELECT t.c_{pai} FROM t_{t} t JOIN h ON t.id = h.i WHERE t.c_{pai} IS NOT NULL") } else { format!("SELECT t.id FROM t_{t} t JOIN h ON t.c_{pai} = h.i") }; let x = format!("COALESCE({e} IN (WITH RECURSIVE h(i) AS (SELECT ? UNION {passo}) SELECT i FROM h), 0)");
        if op.ends_with("igual") { return Ok(x) } q.p.push(id); Ok(format!("{}({x} AND {e} <> ?)", if op == "nao_abaixo" { "NOT " } else { "" }))
    }
    fn usa_formula(&self, d: &Def, f: &Value) -> bool { lista(f, "condicoes").iter().any(|c| !c["relacionada"].is_object() && (self.usa_formula(d, c) || coluna(d, txt(c, "coluna")).is_ok_and(|c| txt(c, "tipo") == "formula"))) }
    /// Coluna usada para ordenar: a pesquisa ordena pelo nome do registro ligado.
    fn para_ordem(&self, d: &Def, cam: &str) -> Result<String> { Ok(match coluna(d, cam) { Ok(c) if txt(c, "tipo") == "pesquisa" => format!("{}.{}", txt(c, "nome"), txt(&self.def(txt(c, "tabela"))?, "principal")), _ => cam.to_owned() }) }
    /// Troca cada condição sem fórmula por `{"_pre": i}`, com a expressão SQL em `pre`.
    fn adianta(&self, q: &mut Sql, d: &Def, f: &mut Value, pre: &mut Vec<String>) -> Result<()> {
        if !f["condicoes"].is_array() { return Ok(()) }
        for c in arr(f, "condicoes") {
            let da_formula = |n: &str| coluna(d, n).is_ok_and(|c| txt(c, "tipo") == "formula");
            if c["relacionada"].is_object() { let e = self.relacionada(q, d, "a", c)?; *c = json!({"_pre": pre.len()}); pre.push(e) }
            else if c["condicoes"].is_array() { self.adianta(q, d, c, pre)? }
            else if !da_formula(txt(c, "coluna")) && !(txt(c, "tipo_valor") == "coluna" && da_formula(txt(c, "valor"))) { let e = self.cond(q, d, "a", c)?; *c = json!({"_pre": pre.len()}); pre.push(if e.is_empty() { "1".into() } else { e }) }
        } Ok(())
    }
    /// Consulta principal: filtro em árvore, ordem, busca, paginação. `a`: {filtro, ordem, busca, de, n, inativos, ids}
    pub fn consultar(&self, d: &Def, a: &Value) -> Result<Achados> {
        super::avancado::so_dela(d, a)?; let mut q = Sql { joins: String::new(), js: HashMap::new(), p: vec![], aliases: 0 }; let t = txt(d, "nome"); let mut w = vec![]; w.extend(super::avancado::vivos(d, "a")); let mem = self.usa_formula(d, &a["filtro"]) || lista(a, "ordem").iter().any(|o| coluna(d, txt(o, "coluna")).is_ok_and(|c| txt(c, "tipo") == "formula"));
        // colunas acumuladas entram no SELECT; os parâmetros delas vêm antes
        let mut sel = "a.id, loc(a.criado), loc(a.modificado), a.estado".to_owned(); let mut cs = vec![]; for c in lista(d, "colunas") { match txt(c, "tipo") { "formula" => {} "acumulada" => { let e = self.acumulada(&mut q, d, "a", c).unwrap_or_else(|_| "NULL".into()); sel += &format!(", {e}"); cs.push(c) } _ => { sel += &format!(", {}", no_sql("a", c)); cs.push(c) } } }
        // com fórmula no filtro ou na ordem, o resultado é filtrado na memória; o que não depende de fórmula já vem calculado pelo banco
        let (mut pre, mut filtro, ordem) = (vec![], a["filtro"].clone(), lista(a, "ordem"));
        if mem { self.adianta(&mut q, d, &mut filtro, &mut pre)?; for o in ordem { let cam = txt(o, "coluna"); pre.push(if coluna(d, cam).is_ok_and(|c| txt(c, "tipo") == "formula") { "NULL".into() } else { let cam = self.para_ordem(d, cam)?; self.expr(&mut q, d, "a", &cam)?.0 }) } for e in &pre { sel += &format!(", {e}") } }
        let ps = q.p.len(); if a["inativos"] != json!(true) { w.push("a.estado = 1".to_owned()) } if a["inativos"].as_str() == Some("so") { w.push("a.estado = 0".into()) }
        if let Some(l) = a["ids"].as_array() { w.push(format!("a.id IN ({})", vec!["?"; l.len()].join(","))); q.p.extend(l.iter().map(|x| S::Text(x.as_str().unwrap_or("").into()))) }
        if a["filtro"].is_object() && !mem { let x = self.onde(&mut q, d, "a", &a["filtro"])?; if !x.is_empty() { w.push(x) } }
        let b = txt(a, "busca").trim().to_owned(); if !b.is_empty() { let onde = super::avancado::vista(d, "busca"); let mut o = vec![]; for c in lista(d, "colunas").iter().filter(|c| (curto(txt(c, "tipo")) || txt(c, "tipo") == "pesquisa") && lista(&onde, "procurar").contains(&c["nome"])) { o.push(self.cond(&mut q, d, "a", &json!({"coluna": c["nome"], "op": if b.contains('*') { "coringa" } else if a["pelo_comeco"] == true { "comeca" } else { "contem" }, "valor": b}))?) } if !o.is_empty() { w.push(format!("({})", o.join(" OR "))) } }
        let cond = if w.is_empty() { String::new() } else { format!(" WHERE {}", w.join(" AND ")) }; let onde_p: Vec<S> = q.p[ps..].to_vec(); let joins0 = q.joins.clone();
        let (de, n) = (a["de"].as_u64().unwrap_or(0) as usize, a["n"].as_u64().unwrap_or(100) as usize); let mut ob = vec![];
        if !mem { for o in lista(a, "ordem") { let p0 = q.p.len(); let cam = self.para_ordem(d, txt(o, "coluna"))?; let (e, _) = self.expr(&mut q, d, "a", &cam)?; if q.p.len() > p0 { bail!("não dá para ordenar por acumulada com filtro") } ob.push(format!("norm({e}) {}", if o["desc"].as_bool() == Some(true) { "DESC" } else { "ASC" })) } } ob.push("loc(a.criado)".into()); ob.push("a.rowid".into());
        let total: usize = self.c.query_row(&format!("SELECT COUNT(*) FROM t_{t} a{joins0}{cond}"), params_from_iter(onde_p.iter()), |r| r.get::<_, i64>(0))? as usize;
        let sql = format!("SELECT {sel} FROM t_{t} a{}{cond} ORDER BY {}{}", q.joins, ob.join(", "), if mem { String::new() } else { format!(" LIMIT {n} OFFSET {de}") });
        let mut st = self.c.prepare(&sql)?; let mut rs = st.query(params_from_iter(q.p.iter()))?; let mut v = vec![];
        while let Some(r) = rs.next()? { let mut m = Map::new(); m.insert("_id".into(), json!(r.get::<_, String>(0)?)); for (i, k) in ["_criado", "_modificado"].iter().enumerate() { m.insert((*k).into(), sql_v(r.get(i + 1)?)); } m.insert("_ativo".into(), json!(r.get::<_, i64>(3)? != 0)); for (i, c) in cs.iter().enumerate() { let x = sql_v(r.get(i + 4)?); m.insert(txt(c, "nome").into(), match txt(c, "tipo") { "logico" => if x.is_null() { x } else { json!(x.as_i64() != Some(0)) }, "multipla" | "arquivo" | "imagem" | "partes" => x.as_str().and_then(|s| serde_json::from_str(s).ok()).unwrap_or(Value::Null), _ => x }); } if mem { m.insert("_pre".into(), (0..pre.len()).map(|i| Ok(sql_v(r.get(4 + cs.len() + i)?))).collect::<rusqlite::Result<Vec<_>>>()?.into()); } v.push(m) }
        self.calcula(d, &mut v, 0)?; if !mem { return Ok(Achados { total, linhas: v }) }
        let mut o = vec![]; for m in v { let r = Value::Object(m); if passa(d, &r, &filtro)? { let Value::Object(m) = r else { continue }; o.push(m) } }
        let o0 = pre.len() - ordem.len();
        o.sort_by(|x, y| { for (i, k) in ordem.iter().enumerate() { let c = coluna(d, txt(k, "coluna")).ok().filter(|c| txt(c, "tipo") == "formula").map(|c| txt(c, "nome")); let g = |m: &Map<String, Value>| de_js(match c { Some(c) => m.get(c).unwrap_or(&Value::Null), None => &m["_pre"][o0 + i] }, true); let z = ord(&g(x), &g(y)); if z.is_ne() { return if k["desc"].as_bool() == Some(true) { z.reverse() } else { z } } } std::cmp::Ordering::Equal });
        for m in &mut o { m.remove("_pre"); } let total = o.len(); Ok(Achados { total, linhas: o.into_iter().skip(de).take(n).collect() })
    }
    /// Preenche fórmulas e os textos prontos para mostrar (`_texto`).
    fn calcula(&self, d: &Def, v: &mut [Map<String, Value>], fundo: usize) -> Result<()> {
        let cs = lista(d, "colunas"); let mut nomes: HashMap<String, HashMap<String, String>> = HashMap::new(); let mut recs: HashMap<String, HashMap<String, X>> = HashMap::new(); let tem_f = cs.iter().any(|c| txt(c, "tipo") == "formula");
        for c in cs.iter().filter(|c| txt(c, "tipo") == "pesquisa") { let ids: Vec<String> = v.iter().filter_map(|m| m.get(txt(c, "nome")).and_then(Value::as_str).map(str::to_owned)).collect::<HashSet<_>>().into_iter().collect(); if ids.is_empty() { continue } let Ok(o) = self.def(txt(c, "tabela")) else { continue }; nomes.insert(txt(c, "nome").into(), self.rotulos(&o, &ids)?); if tem_f && fundo == 0 { let mut l = vec![]; for p in ids.chunks(500) { l.extend(self.consultar_f(&o, &json!({"ids": p, "n": 500, "inativos": true}), fundo + 1)?) } recs.insert(txt(c, "nome").into(), l.into_iter().map(|m| (txt(&json!(m), "_id").to_owned(), self.reg_fx(&o, &m, None))).collect()); } }
        for c in cs.iter().filter(|c| matches!(txt(c, "tipo"), "referencia" | "partes")) { nomes.insert(txt(c, "nome").into(), super::atividades::nomes(self, c, v)?); }
        let ops: HashMap<&str, Vec<Value>> = cs.iter().filter(|c| matches!(txt(c, "tipo"), "escolha" | "multipla")).map(|c| Ok((txt(c, "nome"), self.opcoes(c)?))).collect::<Result<_>>()?; let fs: Vec<(&Value, Result<crate::lang::Ast>)> = cs.iter().filter(|c| txt(c, "tipo") == "formula").map(|c| (c, fx::ler(txt(c, "formula")))).collect();
        let moedas = if cs.iter().any(|c| txt(c, "tipo") == "moeda") { super::moedas::todas(self)? } else { Value::Null };
        for m in v.iter_mut() {
            for (c, a) in &fs { let r = self.reg_fx(d, m, Some(&recs)); let x = match a { Ok(a) => fx::com_prazo(3, || fx::Ev { h: &mut fx::Campos(&r), esc: &mut vec![] }.ev(a)), Err(e) => Err(anyhow!("{e}")) }; m.insert(txt(c, "nome").into(), match x { Ok(x) => match x { X::V(v) => super::avancado::faixa(v.js()), x => json!(x.txt()) }, Err(e) => json!({"erro": e.to_string()}) }); }
            let mut t = Map::new(); for c in cs { let n = txt(c, "nome"); let x = m.get(n).unwrap_or(&Value::Null); if x.is_null() { continue } if let Some(z) = super::moedas::texto(&moedas, d, c, m) { t.insert(n.into(), json!(z)); continue } t.insert(n.into(), json!(texto(c, x, ops.get(n).map(Vec::as_slice).unwrap_or(&[]), nomes.get(n)))); } m.insert("_texto".into(), Value::Object(t));
        }
        Ok(())
    }
    fn consultar_f(&self, d: &Def, a: &Value, _f: usize) -> Result<Vec<Map<String, Value>>> { let mut d2 = d.clone(); arr(&mut d2, "colunas").retain(|c| txt(c, "tipo") != "formula"); Ok(self.consultar(&d2, a)?.linhas) }
    /// id -> texto da coluna principal.
    pub fn rotulos(&self, d: &Def, ids: &[String]) -> Result<HashMap<String, String>> { let mut o = HashMap::new(); for p in ids.chunks(500) { let mut s = self.c.prepare(&format!("SELECT id, c_{} FROM t_{} WHERE id IN ({})", txt(d, "principal"), txt(d, "nome"), vec!["?"; p.len()].join(",")))?; let mut r = s.query(params_from_iter(p.iter()))?; while let Some(r) = r.next()? { o.insert(r.get(0)?, sql_v(r.get(1)?).as_str().unwrap_or("").to_owned()); } } Ok(o) }
    pub fn ler(&self, d: &Def, id: &str) -> Result<Map<String, Value>> { self.consultar(d, &json!({"ids": [id], "inativos": true, "n": 1}))?.linhas.pop().ok_or_else(|| anyhow!("registro não encontrado em {}: {id}", txt(d, "nome"))) }
    /// Registro como valor de fórmula: datas são datas, escolha é o rótulo, pesquisa é o registro ligado.
    pub fn reg_fx(&self, d: &Def, m: &Map<String, Value>, ligados: Option<&HashMap<String, HashMap<String, X>>>) -> X {
        let mut v: fx::Rec = vec![]; for (k, x) in m.iter().filter(|(k, _)| k.starts_with('_') && *k != "_texto") { v.push((Arc::from(&**k), X::de(x, true))) }
        for c in lista(d, "colunas") { let n = txt(c, "nome"); let Some(x) = m.get(n) else { continue }; let tx = m.get("_texto").map(|t| txt(t, n)).filter(|s| !s.is_empty()); let y = match txt(c, "tipo") {
            "data" | "datahora" => X::de(x, true), "escolha" => if x.is_null() { fx::NADA } else { fx::t(tx.map(str::to_owned).unwrap_or_else(|| self.opcoes(c).ok().and_then(|o| o.iter().find(|o| o["valor"] == *x).map(|o| txt(o, "rotulo").to_owned())).unwrap_or_default())) },
            "multipla" => { let o = self.opcoes(c).unwrap_or_default(); fx::tab(x.as_array().into_iter().flatten().map(|v| fx::rec(vec![("Value", fx::t(o.iter().find(|o| o["valor"] == *v).map(|o| txt(o, "rotulo")).unwrap_or("")))])).collect()) }
            "pesquisa" => match x.as_str() { None => fx::NADA, Some(id) => ligados.and_then(|l| l.get(n)).and_then(|l| l.get(id)).cloned().unwrap_or_else(|| { let p = self.def(txt(c, "tabela")).map(|d| txt(&d, "principal").to_owned()).unwrap_or_default(); let r = tx.map(str::to_owned); fx::rec(vec![("_id", fx::t(id)), (&*p, r.map(fx::t).unwrap_or(fx::NADA))]) }) },
            _ => X::de(x, matches!(txt(c, "tipo"), "formula")) }; v.push((Arc::from(n), y)); }
        X::Rec(Arc::new(v))
    }
    /// Todos os registros como tabela de fórmula, com os registros ligados dentro.
    pub fn tabela_fx(&self, d: &Def, a: &Value) -> Result<X> {
        let r = self.consultar(d, a)?.linhas; let mut lig: HashMap<String, HashMap<String, X>> = HashMap::new();
        for c in lista(d, "colunas").iter().filter(|c| txt(c, "tipo") == "pesquisa") { let ids: Vec<&str> = r.iter().filter_map(|m| m.get(txt(c, "nome")).and_then(Value::as_str)).collect::<HashSet<_>>().into_iter().collect(); if ids.is_empty() { continue } let o = self.def(txt(c, "tabela"))?; let mut h = HashMap::new(); for p in ids.chunks(500) { for m in self.consultar(&o, &json!({"ids": p, "n": 500, "inativos": true}))?.linhas { h.insert(m["_id"].as_str().unwrap_or("").to_owned(), self.reg_fx(&o, &m, None)); } } lig.insert(txt(c, "nome").into(), h); }
        Ok(fx::tab(r.iter().map(|m| self.reg_fx(d, m, Some(&lig))).collect()))
    }
    // ---------- gravação ----------
    fn opcao(&self, c: &Value, v: &Value) -> Result<Value> { let o = self.opcoes(c)?; let s = v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string()); o.iter().find(|o| o["valor"] == *v).or_else(|| o.iter().find(|o| fx::igual(txt(o, "rotulo"), &s) || o["valor"].as_str().is_some_and(|x| x == s))).map(|o| o["valor"].clone()).ok_or_else(|| anyhow!("'{s}' não é uma opção de {}. Use: {}", txt(c, "rotulo"), o.iter().map(|o| txt(o, "rotulo")).collect::<Vec<_>>().join(", "))) }
    /// JSON recebido -> valor gravável, conferindo o tipo.
    pub fn converte(&self, c: &Value, v: &Value) -> Result<S> {
        let r = txt(c, "rotulo"); if v.is_null() || v.as_str().is_some_and(|s| s.trim().is_empty()) { return Ok(S::Null) } let v = &super::especies::le(c, v)?; if txt(c, "especie") == "grande" { if let Some(n) = v.as_i64() { let f = |k: &str| c[k].as_i64(); if f("min").is_some_and(|m| n < m) || f("max").is_some_and(|m| n > m) { bail!("{r}: fora do mínimo e máximo da coluna") } return Ok(S::Integer(n)) } } let tipo = txt(c, "tipo"); let s = || v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string());
        Ok(match tipo {
            t if numerico(t) => {
                let n = match v { Value::Number(n) => n.as_f64().unwrap_or(0.0), Value::Bool(b) => *b as i64 as f64, _ => ler_num(&s(), true).or_else(|| ler_num(&s(), false)).ok_or_else(|| anyhow!("{r}: '{}' não é um número", s()))? };
                if let Some(m) = c["min"].as_f64() { if n < m { bail!("{r}: o mínimo é {}", crate::bi::tabela::num_txt(m)) } } if let Some(m) = c["max"].as_f64() { if n > m { bail!("{r}: o máximo é {}", crate::bi::tabela::num_txt(m)) } }
                if let Some((lim, nome)) = match t { "moeda" => Some((922_337_203_685_477.0, "922.337.203.685.477")), "decimal" | "percentual" => Some((1e11, "100.000.000.000")), "inteiro" => Some((9_007_199_254_740_991.0, "9.007.199.254.740.991")), _ => None } { if n.abs() > lim { bail!("{r}: o valor passa do limite do tipo (±{nome})") } }
                if t == "inteiro" { if n.fract() != 0.0 { bail!("{r}: precisa ser um número inteiro") } S::Integer(n as i64) } else { let k = 10f64.powi(c["casas"].as_i64().filter(|_| txt(c, "precisao").is_empty()).unwrap_or(if t == "percentual" || !txt(c, "precisao").is_empty() { 4 } else { 2 }).clamp(0, 10) as i32); S::Real((n * k * (1.0 + f64::EPSILON)).round() / k) }
            }
            "data" | "datahora" => { let x = s(); let d = ler_data(&x).ok_or_else(|| anyhow!("{r}: '{x}' não é uma data"))?; S::Text(if tipo == "data" || c["comportamento"] == "data" { iso(d.floor()) } else if x.trim_end().ends_with('Z') && c["comportamento"] == "usuario" { super::fusos::mostra(x.trim()) } else { iso(d) }) }
            "logico" => S::Integer(match v { Value::Bool(b) => *b as i64, Value::Number(n) => (n.as_f64() != Some(0.0)) as i64, x if !txt(c, "sim").is_empty() && x.as_str().is_some_and(|x| fx::igual(x, txt(c, "sim"))) => 1, x if !txt(c, "nao").is_empty() && x.as_str().is_some_and(|x| fx::igual(x, txt(c, "nao"))) => 0, _ => match norm(&s()).as_str() { "sim" | "true" | "verdadeiro" | "1" | "s" => 1, "nao" | "false" | "falso" | "0" | "n" => 0, x => bail!("{r}: '{x}' não é Sim nem Não") } }),
            "escolha" => S::Text(self.opcao(c, v)?.as_str().unwrap_or("").to_owned()),
            "multipla" => { let l: Vec<Value> = match v { Value::Array(l) => l.clone(), v => s_lista(v) }; let mut o = vec![]; for x in &l { let y = self.opcao(c, x.get("Value").unwrap_or(x))?; if !o.contains(&y) { o.push(y) } } if o.is_empty() { S::Null } else { S::Text(json!(o).to_string()) } }
            "pesquisa" => { let d = self.def(txt(c, "tabela"))?; let x = v["_id"].as_str().map(str::to_owned).unwrap_or_else(s); let t = txt(&d, "nome"); if self.c.query_row(&format!("SELECT 1 FROM t_{t} WHERE id = ?"), [&x], |_| Ok(())).optional()?.is_some() { return Ok(S::Text(x)) }
                let mut q = self.c.prepare(&format!("SELECT id FROM t_{t} WHERE norm(c_{}) = ? LIMIT 2", txt(&d, "principal")))?; let ids = q.query_map([norm(&x)], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?; match ids.len() { 1 => S::Text(ids[0].clone()), 0 => bail!("{r}: não achei '{x}' em {}", txt(&d, "plural")), _ => bail!("{r}: há mais de um '{x}' em {}; informe o id", txt(&d, "plural")) } }
            "arquivo" | "imagem" => S::Text(self.anexo(c, v)?.to_string()), "referencia" | "partes" => super::atividades::converte(self, c, v)?,
            _ => { let x = s(); let k = x.chars().count(); let m = c["tamanho"].as_u64().unwrap_or(if tipo == "longo" { 1_000_000 } else { 850 }) as usize; if k > m { bail!("{r}: aceita até {m} caracteres (vieram {k})") }
                if tipo == "email" && !x.split_once('@').is_some_and(|(a, b)| !a.is_empty() && b.contains('.') && !x.contains(char::is_whitespace) && !b.starts_with('.') && !b.ends_with('.')) { bail!("{r}: '{x}' não é um e-mail válido") } if tipo == "url" && !(x.starts_with("http://") || x.starts_with("https://")) { bail!("{r}: o endereço precisa começar com http:// ou https://") } S::Text(x) }
        })
    }
    fn anexo(&self, c: &Value, v: &Value) -> Result<Value> {
        let r = txt(c, "rotulo"); if let (Some(a), None) = (v["arquivo"].as_str(), v["base64"].as_str()) { let p = self.arquivo(a)?; if !p.is_file() { bail!("{r}: anexo não encontrado") } let mut o = json!({"nome": txt(v, "nome"), "tipo": txt(v, "tipo"), "tamanho": std::fs::metadata(p)?.len(), "arquivo": a}); if !txt(v, "mini").is_empty() { self.arquivo(txt(v, "mini"))?; o["mini"] = v["mini"].clone() } return Ok(o) }
        let b = B64.decode(v["base64"].as_str().ok_or_else(|| anyhow!("{r}: envie {{nome, tipo, base64}}"))?.trim()).map_err(|_| anyhow!("{r}: base64 inválido"))?; let kb = c["tamanho_max"].as_u64().unwrap_or(if txt(c, "tipo") == "imagem" { 10_240 } else { 32_768 }); if b.len() as u64 > kb << 10 { bail!("{r}: o arquivo tem {} KB e o limite é {kb} KB", b.len().div_ceil(1024)) } let mut nome = txt(v, "nome").rsplit(['/', '\\']).next().unwrap_or("arquivo").to_owned(); super::ajustes::confere_anexo(self, &nome)?;
        let tp = if txt(c, "tipo") == "imagem" { match b.get(..4) { Some([0x89, b'P', b'N', b'G']) => "image/png", Some([0xff, 0xd8, ..]) => "image/jpeg", Some(b"GIF8") => "image/gif", Some(b"RIFF") => "image/webp", Some([b'B', b'M', ..]) => "image/bmp", _ => bail!("{r}: a imagem precisa ser PNG, JPEG, GIF, BMP ou WebP") } } else if txt(v, "tipo").is_empty() { "application/octet-stream" } else { txt(v, "tipo") };
        if txt(c, "tipo") == "imagem" { let (g, m) = super::avancado::imagem(&b).with_context(|| r.to_owned())?; let (id, mi) = (novo_id("a"), novo_id("a")); let p = self.dir.join("arquivos"); so_core::save(&p.join(&id), &g)?; so_core::save(&p.join(&mi), &m)?; if let Some(i) = nome.rfind('.') { nome.truncate(i) } return Ok(json!({"nome": format!("{nome}.jpg"), "tipo": "image/jpeg", "tamanho": g.len(), "arquivo": id, "mini": mi})) }
        let id = novo_id("a"); so_core::save(&self.dir.join("arquivos").join(&id), &b)?; Ok(json!({"nome": nome, "tipo": tp, "tamanho": b.len(), "arquivo": id}))
    }
    pub fn arquivo(&self, id: &str) -> Result<PathBuf> { if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric()) { bail!("anexo inválido") } Ok(self.dir.join("arquivos").join(id)) }
    /// Cria (sem id) ou altera um registro. Aplica padrões, regras, validação, chaves, auditoria e evento.
    pub fn salvar(&self, d: &Def, id: Option<&str>, vals: &Map<String, Value>, origem: &str) -> Result<Map<String, Value>> { self.tudo(|b| b.salvar_(d, id, vals, origem)) }
    fn salvar_(&self, d: &Def, id: Option<&str>, vals: &Map<String, Value>, origem: &str) -> Result<Map<String, Value>> {
        let t = txt(d, "nome"); let velho = match id { Some(i) => Some(self.ler(d, i)?), None => None }; let mut novo: Map<String, Value> = velho.clone().unwrap_or_default(); novo.remove("_texto"); let mut mexeu: Vec<String> = vec![]; let mut ativo = None;
        for (k, v) in vals { if k == "_ativo" { ativo = v.as_bool(); continue } if k.starts_with('_') { continue } let c = coluna(d, k)?; let n = txt(c, "nome"); if matches!(txt(c, "tipo"), "formula" | "acumulada") || c["auto"] == true { bail!("'{}' é calculada e não pode ser gravada", txt(c, "rotulo")) } novo.insert(n.into(), v.clone()); mexeu.push(n.into()) }
        if velho.is_none() { for c in lista(d, "colunas") { let n = txt(c, "nome"); if novo.contains_key(n) { continue } let p = &c["padrao"]; let p = match p.as_str().filter(|p| p.starts_with('=')) { Some(p) => fx::avaliar(p, &mut fx::Puro).with_context(|| format!("valor padrão de {}", txt(c, "rotulo")))?.js(), None => p.clone() }; if !p.is_null() { novo.insert(n.into(), p); mexeu.push(n.into()) } } }
        let r = super::regras::regras(self, d, &novo, self.form.borrow().as_deref())?; for (k, v) in r.valores { if novo.get(&k) != Some(&v) { novo.insert(k.clone(), v); if !mexeu.contains(&k) { mexeu.push(k) } } } if let Some(e) = r.erros.first() { bail!("{}", txt(e, "mensagem")) }
        super::moedas::aplica(self, d, velho.is_some(), &mut novo, &mut mexeu)?; super::ajustes::nome(self, d, velho.is_some(), &mut novo, &mut mexeu)?;
        if let Some(c) = super::relacoes::de_status(d) { super::relacoes::status(c, velho.as_ref(), &mut novo, &mut mexeu, &mut ativo)? }
        super::trabalhos::antes(self, d, velho.as_ref(), &mut novo, &mut mexeu, ativo)?; super::funcoes::antes(self, d, velho.as_ref(), &mut novo, &mut mexeu)?;
        let mut cs = vec![]; let mut ps = vec![]; let mut dif = Map::new();
        for c in lista(d, "colunas") {
            let n = txt(c, "nome"); let tipo = txt(c, "tipo"); if matches!(tipo, "formula" | "acumulada") { continue } let rot = txt(c, "rotulo"); let m = mexeu.iter().any(|x| x == n); let mut v = if m || velho.is_none() { self.converte(c, novo.get(n).unwrap_or(&Value::Null))? } else { S::Null };
            if tipo == "autonumeracao" && velho.is_none() && v == S::Null { v = S::Text(self.proximo(d, c)?) } if let S::Text(o) = &v { if m && tipo == "escolha" && velho.as_ref().and_then(|x| x.get(n)).and_then(Value::as_str) != Some(o) && self.opcoes(c)?.iter().any(|x| txt(x, "valor") == o && x["oculta"] == true) { bail!("{rot}: a opção escolhida não está mais em uso") } } let vazio = if m || velho.is_none() { v == S::Null } else { novo.get(n).is_none_or(Value::is_null) };
            if vazio && (c["obrigatoria"].as_bool() == Some(true) && !r.livres.contains(n) || r.obrigatorias.contains(n)) { bail!("{rot} é obrigatório") } if !m && velho.is_some() { continue }
            if c["unica"].as_bool() == Some(true) && v != S::Null { self.unico(t, &[(n, v.clone())], id, rot)? }
            let j = match tipo { "logico" => match &v { S::Integer(i) => json!(*i != 0), _ => Value::Null }, "multipla" | "arquivo" | "imagem" | "partes" => match &v { S::Text(s) => serde_json::from_str(s)?, _ => Value::Null }, _ => sql_v(v.clone()) }; let de = velho.as_ref().and_then(|v| v.get(n)).cloned().unwrap_or(Value::Null); if de != j { dif.insert(n.into(), json!([de, j])); } novo.insert(n.into(), j); cs.push(n.to_owned()); ps.push(no_banco(c, v));
        }
        for k in lista(d, "chaves") { let ns: Vec<&str> = lista(k, "colunas").iter().filter_map(Value::as_str).collect(); if velho.is_some() && !ns.iter().any(|n| mexeu.iter().any(|m| m == n)) { continue } let mut v = vec![]; for n in &ns { v.push((*n, self.converte(coluna(d, n)?, novo.get(*n).unwrap_or(&Value::Null))?)) } if v.iter().all(|x| x.1 != S::Null) { self.unico(t, &v, id, txt(k, "nome"))? } }
        let ag = super::fusos::agora_utc(); let rid = match id {
            None => { let i = fx::guid(); let mut c2 = String::from("id, criado, modificado, estado"); let mut pp = vec![S::Text(i.clone()), S::Text(ag.clone()), S::Text(ag.clone()), S::Integer(ativo.unwrap_or(true) as i64)]; for c in &cs { c2 += &format!(", c_{c}") } pp.extend(ps); self.c.execute(&format!("INSERT INTO t_{t}({c2}) VALUES({})", vec!["?"; pp.len()].join(",")), params_from_iter(pp))?; i }
            Some(i) => { let era = velho.as_ref().and_then(|v| v["_ativo"].as_bool()).unwrap_or(true); if let Some(a) = ativo.filter(|a| *a != era) { dif.insert("_ativo".into(), json!([era, a])); } if dif.is_empty() { return self.ler(d, i) } let mut s = String::from("modificado = ?"); let mut pp = vec![S::Text(ag.clone())]; if let Some(a) = ativo { s += ", estado = ?"; pp.push(S::Integer(a as i64)) } for (c, p) in cs.iter().zip(ps) { s += &format!(", c_{c} = ?"); pp.push(p) } pp.push(S::Text(i.into())); self.c.execute(&format!("UPDATE t_{t} SET {s} WHERE id = ?"), params_from_iter(pp))?; i.to_owned() }
        };
        self.registra(d, &rid, if id.is_none() { "criar" } else { "alterar" }, &Value::Object(dif), origem)?; super::funcoes::depois(self, d, &rid, velho.as_ref())?; self.ler(d, &rid)
    }
    fn unico(&self, t: &str, v: &[(&str, S)], id: Option<&str>, rot: &str) -> Result<()> { let w: Vec<String> = v.iter().map(|(n, _)| format!("norm(loc(c_{n})) = norm(?)")).collect(); let mut p: Vec<S> = v.iter().map(|x| x.1.clone()).collect(); p.push(S::Text(id.unwrap_or("").into())); if self.c.query_row(&format!("SELECT 1 FROM t_{t} WHERE {} AND id <> ?", w.join(" AND ")), params_from_iter(p), |_| Ok(())).optional()?.is_some() { bail!("já existe um registro com o mesmo valor em {rot}") } Ok(()) }
    fn proximo(&self, d: &Def, c: &Value) -> Result<String> { let mut d2 = self.def(txt(d, "nome"))?; let n = txt(c, "nome"); let k = arr(&mut d2, "colunas").iter_mut().find(|x| txt(x, "nome") == n).ok_or_else(|| anyhow!("coluna sumiu"))?; let p = k["proximo"].as_i64().unwrap_or(1); k["proximo"] = json!(p + 1); let m = if txt(k, "mascara").is_empty() { "{SEQ:0000}" } else { txt(k, "mascara") }.to_owned(); self.grava_def(&d2)?; Ok(numera(&m, p)) }
    pub fn registra(&self, d: &Def, id: &str, acao: &str, dif: &Value, origem: &str) -> Result<()> { self.registra_(d, id, acao, dif, origem)?; super::assistente::depois(self, d, id, acao, dif)?; super::trabalhos::depois(self, d, id, acao, dif) }
    fn registra_(&self, d: &Def, id: &str, acao: &str, dif: &Value, origem: &str) -> Result<()> { let (t, ag) = (txt(d, "nome"), super::fusos::agora_utc()); let cs = dif.as_object().map(|m| m.keys().cloned().collect::<Vec<_>>().join(",")).unwrap_or_default(); self.c.execute("INSERT INTO _eventos(tabela, registro, acao, colunas, quando) VALUES(?,?,?,?,?)", params![t, id, acao, cs, ag])?; let u = self.c.last_insert_rowid(); super::avancado::marca_versao(self, t, id, u, acao)?; if u % 500 == 0 { self.c.execute("DELETE FROM _eventos WHERE id < ?", [u - 20_000])?; } let ga = self.config("geral")?.map(|g| g["auditoria"].clone()).unwrap_or_default(); if d["auditoria"].as_bool() != Some(false) && ga["ligada"] != false { let mut dif = dif.clone(); if ga["rotulos"] == true && acao == "alterar" { let mut r = Map::new(); for c in lista(d, "colunas").iter().filter(|c| matches!(txt(c, "tipo"), "escolha" | "multipla") && c["auditada"] != false) { if let Some(p) = dif[txt(c, "nome")].as_array() { let ops = self.opcoes(c)?; r.insert(txt(c, "nome").to_owned(), p.iter().map(|x| json!(texto(c, x, &ops, None))).collect()); } } if !r.is_empty() { dif["_rotulos"] = Value::Object(r) } } if acao == "alterar" { if let Some(m) = dif.as_object_mut() { for c in lista(d, "colunas").iter().filter(|c| c["auditada"] == false) { m.shift_remove(txt(c, "nome")); } if m.is_empty() { return Ok(()) } } } if let Some(m) = dif.as_object_mut().filter(|_| acao != "excluir") { for v in m.values_mut() { corta(v); if let Some(l) = v.as_array_mut().filter(|_| acao == "alterar") { l.iter_mut().for_each(corta) } } } self.c.execute("INSERT INTO _auditoria(quando, tabela, registro, acao, mudancas, origem) VALUES(?,?,?,?,?,?)", params![ag, t, id, acao, dif.to_string(), origem])?; } Ok(()) }
    /// Apaga da auditoria o que passou do prazo escolhido.
    pub fn poda_auditoria(&self) -> Result<usize> { let n = self.config("retencao_auditoria")?.and_then(|v| v.as_i64()).unwrap_or(0); if n <= 0 { return Ok(0) } let lim = (chrono::Utc::now() - chrono::Duration::days(n)).format("%Y-%m-%dT%H:%M:%SZ").to_string(); Ok(self.c.execute("DELETE FROM _auditoria WHERE quando < ?", [lim])?) }
    /// Exclui respeitando o comportamento de cada relação. Devolve quantos saíram.
    pub fn excluir(&self, d: &Def, ids: &[String], origem: &str) -> Result<usize> { self.tudo(|b| { let mut vi = HashSet::new(); for i in ids { b.excluir_(d, i, origem, &mut vi)? } Ok(vi.len()) }) }
    fn excluir_(&self, d: &Def, id: &str, origem: &str, vi: &mut HashSet<String>) -> Result<()> {
        if !vi.insert(id.to_owned()) { return Ok(()) } if vi.len() > 50_000 { bail!("exclusão em cascata grande demais") } let r = self.ler(d, id)?; super::trabalhos::ao_excluir(self, d, &r)?; super::funcoes::ao_excluir(self, d, &r, "antes")?; let t = txt(d, "nome");
        for f in self.defs()?.iter() { for c in lista(f, "colunas").iter().filter(|c| txt(c, "tipo") == "pesquisa" && txt(c, "tabela") == t) {
            let (ft, n) = (txt(f, "nome"), txt(c, "nome")); let mut q = self.c.prepare(&format!("SELECT id FROM t_{ft} WHERE c_{n} = ?"))?; let fs = q.query_map([id], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?; let fs: Vec<_> = fs.into_iter().filter(|f| !vi.contains(f)).collect(); if fs.is_empty() { continue }
            match txt(c, "ao_excluir") { "restringir" => bail!("não dá para excluir: há {} registro(s) em {} ligados a este", fs.len(), txt(f, "plural")), "cascata" => for x in fs { self.excluir_(f, &x, origem, vi)? }, _ => for x in fs { self.c.execute(&format!("UPDATE t_{ft} SET c_{n} = NULL, modificado = ? WHERE id = ?"), params![agora(), x])?; self.registra(f, &x, "alterar", &json!({n: [id, null]}), origem)? } }
        } }
        for n in self.nns()? { if txt(&n, "a") == t { self.c.execute(&format!("DELETE FROM nn_{} WHERE a = ?", txt(&n, "id")), [id])?; } if txt(&n, "b") == t { self.c.execute(&format!("DELETE FROM nn_{} WHERE b = ?", txt(&n, "id")), [id])?; } }
        for (f, i) in super::atividades::solta(self, d, id)? { self.excluir_(&f, &i, origem, vi)? }
        self.c.execute(&format!("DELETE FROM t_{t} WHERE id = ?"), [id])?; let mut m = r; m.remove("_texto"); m.insert("_fuso".into(), self.config("pessoal")?.map(|v| v["fuso"].clone()).unwrap_or(Value::Null)); self.registra(d, id, "excluir", &Value::Object(m.clone()), origem)?; super::funcoes::ao_excluir(self, d, &m, "depois")
    }
}
/// Texto muito grande entra cortado na auditoria. Exclusão guarda tudo, porque é dela que se restaura.
fn corta(v: &mut Value) { if let Some(s) = v.as_str().filter(|s| s.len() > 5000) { let c: String = s.chars().take(5000).collect(); if c.len() < s.len() { *v = json!(c + "…") } } }
fn s_lista(v: &Value) -> Vec<Value> { v.as_str().map(|s| s.split([';', ',']).map(|x| json!(x.trim())).filter(|x| x != "").collect()).unwrap_or_else(|| vec![v.clone()]) }
/// "PED-{SEQ:0000}-{ANO}" -> "PED-0007-2026". {ALEATORIO:n} (ou {RANDSTRING:n}) dá n letras e números; {DATAUTC:yyyyMMdd} (ou {DATETIMEUTC:…}) dá a data UTC no formato.
fn numera(m: &str, n: i64) -> String {
    let mut o = String::new(); let mut r = m;
    while let Some(i) = r.find('{') { o += &r[..i]; let Some(f) = r[i..].find('}') else { return o + &r[i..] }; let k = &r[i + 1..i + f]; let (nome, arg) = k.split_once(':').unwrap_or((k, ""));
        match nome { "SEQ" | "SEQNUM" => { let w = arg.parse::<usize>().ok().filter(|_| nome == "SEQNUM").unwrap_or(arg.len()); o += &format!("{n:0w$}") } "ANO" => o += &chrono::Local::now().format("%Y").to_string(), "DATA" => o += &chrono::Local::now().format("%Y%m%d").to_string(), "ALEATORIO" | "RANDSTRING" => o += &aleatorio(arg.parse().unwrap_or(4)), "DATAUTC" | "DATETIMEUTC" => o += &data_net(chrono::Utc::now().naive_utc(), if arg.is_empty() { "yyyyMMddHHmmss" } else { arg }), _ => {} }
        r = &r[i + f + 1..] } o + r
}
fn aleatorio(n: usize) -> String { const L: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789"; let mut b = [0u8; 6]; let _ = getrandom::fill(&mut b); b.iter().take(n.clamp(1, 6)).map(|x| L[*x as usize % L.len()] as char).collect() }
/// Data no formato do .NET: yyyy, yy, MM, dd, HH, hh, mm, ss.
fn data_net(d: chrono::NaiveDateTime, f: &str) -> String { let mut o = String::new(); let c: Vec<char> = f.chars().collect(); let mut i = 0; while i < c.len() { let n = c[i..].iter().take_while(|x| **x == c[i]).count(); o += &match (c[i], n) { ('y', 4) => d.format("%Y").to_string(), ('y', 2) => d.format("%y").to_string(), ('M', 2) => d.format("%m").to_string(), ('d', 2) => d.format("%d").to_string(), ('H', 2) => d.format("%H").to_string(), ('h', 2) => d.format("%I").to_string(), ('m', 2) => d.format("%M").to_string(), ('s', 2) => d.format("%S").to_string(), (x, n) => x.to_string().repeat(n) }; i += n } o }
/// Confere a máscara antes de gravar a coluna.
pub fn mascara_ok(m: &str) -> Result<()> { let mut r = m; while let Some(i) = r.find('{') { let Some(f) = r[i..].find('}') else { bail!("falta fechar uma chave na máscara") }; let k = &r[i + 1..i + f]; let (nome, arg) = k.split_once(':').unwrap_or((k, "")); match nome { "SEQ" | "SEQNUM" | "ANO" | "DATA" | "DATAUTC" | "DATETIMEUTC" => {} "ALEATORIO" | "RANDSTRING" => if !arg.parse::<usize>().is_ok_and(|n| (1..=6).contains(&n)) { bail!("{{ALEATORIO:n}} aceita de 1 a 6 caracteres") }, _ => bail!("marcador desconhecido na máscara: {{{k}}}") } r = &r[i + f + 1..] } Ok(()) }
pub fn texto(c: &Value, x: &Value, ops: &[Value], nomes: Option<&HashMap<String, String>>) -> String {
    let ro = |v: &Value| ops.iter().find(|o| o["valor"] == *v).map(|o| txt(o, "rotulo").to_owned()).unwrap_or_else(|| v.as_str().unwrap_or("").into()); if let Some(e) = x["erro"].as_str() { return format!("Erro: {e}") } if let Some(t) = super::especies::texto(c, x) { return t }
    match txt(c, "tipo") { "escolha" => ro(x), "multipla" => x.as_array().into_iter().flatten().map(ro).collect::<Vec<_>>().join("; "), "pesquisa" => x.as_str().map(|i| nomes.and_then(|n| n.get(i)).cloned().unwrap_or_else(|| "(removido)".into())).unwrap_or_default(), "logico" => { let k = if x == &json!(true) { "sim" } else { "nao" }; if !txt(c, k).is_empty() { txt(c, k).into() } else if k == "sim" { "Sim".into() } else { "Não".into() } }, "arquivo" | "imagem" => txt(x, "nome").into(), "referencia" | "partes" => super::atividades::texto(x, nomes),
        t => { let v = de_js(x, matches!(t, "data" | "datahora") || matches!(t, "formula" | "acumulada") && x.as_str().is_some_and(|s| s.len() >= 10 && s.as_bytes()[4] == b'-')); let m = txt(c, "formato"); let casas = |n: i64| format!("#,##0{}{}", if n > 0 { "." } else { "" }, "0".repeat(n.clamp(0, 10) as usize)); super::ajustes::escreve(t, &v, &if !m.is_empty() { m.to_owned() } else { match t { "moeda" => format!("R$ {}", casas(c["casas"].as_i64().unwrap_or(2))), "decimal" => casas(c["casas"].as_i64().unwrap_or(2)), "inteiro" => "#,##0".into(), "percentual" => "0.##%".into(), "datahora" => if c["so_data"] == true || c["comportamento"] == "data" { "dd/MM/yyyy" } else { "dd/MM/yyyy HH:mm" }.into(), _ => return super::ajustes::data(&v).unwrap_or_else(|| v.txt()) } }, !m.is_empty()) } }
}
/// Filtro avaliado em memória sobre o JSON do registro (fórmulas e regras).
pub fn passa(d: &Def, r: &Value, f: &Value) -> Result<bool> {
    let ou = txt(f, "juncao") == "ou"; let l = lista(f, "condicoes"); if l.is_empty() { return Ok(true) }
    for c in l { if c["relacionada"].is_object() { bail!("tabela ligada não vale em regras") } let x = if c["condicoes"].is_array() { passa(d, r, c)? } else { condicao(d, r, c)? }; if x == ou { return Ok(ou) } } Ok(!ou)
}
fn condicao(d: &Def, r: &Value, c: &Value) -> Result<bool> {
    if let Some(i) = c["_pre"].as_u64() { return Ok(r["_pre"][i as usize] == 1) }
    let cam = txt(c, "coluna"); let col = coluna(d, cam)?; let n = txt(col, "nome"); let tipo = txt(col, "tipo"); let (op, neg) = nega(if txt(c, "op").is_empty() { "=" } else { txt(c, "op") }); if neg { let mut c = c.clone(); c["op"] = json!(op); return Ok(!condicao(d, r, &c)?) } let isd = matches!(tipo, "data" | "datahora"); let x = &r[n]; let y = if txt(c, "tipo_valor") == "coluna" { r[txt(coluna(d, c["valor"].as_str().unwrap_or(""))?, "nome")].clone() } else { c["valor"].clone() };
    let v = de_js(x, isd || tipo == "formula"); if let Some((div, resto, cmp, n)) = periodo::teste_fiscal(op, &y)? { let Some(k) = v.num().map(periodo::codigo_fiscal) else { return Ok(false) }; let k = if div { k / 100 } else if resto { k % 100 } else { k }; return Ok(match cmp { "=" => k == n, "<=" => k <= n, _ => k >= n }) }
    if ARVORE.contains(&op) { bail!("a hierarquia não vale em regras nem em colunas de fórmula") } if let Some((a, z)) = relativo(op, &y)? { return Ok(v.num().is_some_and(|d| d >= a && d < z)) }
    if tipo == "multipla" { let tem = x.as_array().into_iter().flatten().any(|v| *v == y || y.as_array().is_some_and(|y| y.contains(v))); return Ok(match op { "vazio" => x.is_null(), "nao_vazio" => !x.is_null(), "<>" | "nao_contem" | "nao_em" => !tem, _ => tem }) }
    if tipo == "logico" && matches!(op, "=" | "<>") { let b = |v: &Value| v.as_bool().unwrap_or_else(|| matches!(v.as_str().map(norm).as_deref(), Some("sim" | "true" | "1"))); return Ok((b(x) == b(&y)) == (op == "=")) }
    if matches!(op, "=" | "<>") && (y.is_null() || y.as_str() == Some("")) { return Ok(v.vazio() == (op == "=")) } compara(&v, op, &y)
}
