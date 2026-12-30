//! Fluxos de trabalho e ações do app Dados: rodam quando um registro muda, em segundo plano (com esperas e sessões que dá para
//! retomar) ou em tempo real (dentro da gravação, antes ou depois dela, e podem barrar a operação).
use super::banco::{agora, coluna, lista, passa, slug, sql_v, texto, Bd, Def};
use crate::{fx, novo_id, txt};
use anyhow::{anyhow, bail, Context, Result};
use rusqlite::{params, types::Value as S, OptionalExtension};
use serde_json::{json, Map, Value};
use so_core::{s, Ctx};
use std::{cell::RefCell, collections::HashSet, path::{Path, PathBuf}, sync::Mutex};

pub const TABELAS: &str = "CREATE TABLE IF NOT EXISTS _trabalhos(id TEXT PRIMARY KEY, def TEXT NOT NULL); CREATE TABLE IF NOT EXISTS _sessoes(id INTEGER PRIMARY KEY AUTOINCREMENT, trabalho TEXT, nome TEXT, tabela TEXT, registro TEXT, estado TEXT, motivo TEXT, mensagem TEXT, def TEXT, dados TEXT, acorda TEXT, inicio TEXT, fim TEXT, fundo INTEGER DEFAULT 0); CREATE INDEX IF NOT EXISTS _ses_i ON _sessoes(estado);";
/// Voltas seguidas no mesmo registro antes de o app parar um fluxo que chama a si mesmo.
const VOLTAS: i64 = 16;
const PASSOS: &[&str] = &["estagio", "criar", "atualizar", "estado", "filho", "acao", "fluxo", "parar", "se", "esperar", "saida"];
pub const ARGS: &[(&str, &str)] = &[("logico", "Sim/Não"), ("datahora", "Data e hora"), ("decimal", "Decimal"), ("tabela", "Registro"), ("lista", "Lista de registros"), ("referencia", "Referência a registro"), ("flutuante", "Ponto flutuante"), ("inteiro", "Inteiro"), ("moeda", "Moeda"), ("escolha", "Escolha"), ("texto", "Texto")];
#[derive(Default)]
pub struct Pendente { pub fila: bool, pub falhas: Vec<Value> }
thread_local! {
    /// Quantos fluxos em segundo plano levaram até aqui, e os que rodam agora em tempo real.
    static FUNDO: RefCell<i64> = const { RefCell::new(0) }; static CADEIA: RefCell<Vec<(String, String)>> = const { RefCell::new(vec![]) };
}

fn todos(b: &Bd) -> Result<Vec<Value>> { let mut q = b.c.prepare("SELECT def FROM _trabalhos ORDER BY rowid")?; let v = q.query_map([], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?; Ok(v.iter().filter_map(|s| serde_json::from_str(s).ok()).collect()) }
pub fn acha(b: &Bd, k: &str) -> Result<Value> { todos(b)?.into_iter().find(|x| txt(x, "id") == k || fx::igual(txt(x, "nome"), k) || !txt(x, "unico").is_empty() && txt(x, "unico") == k).ok_or_else(|| anyhow!("fluxo de trabalho ou ação não encontrado: {k}")) }
fn poe(b: &Bd, d: &Value) -> Result<()> { b.c.execute("INSERT INTO _trabalhos VALUES(?1, ?2) ON CONFLICT(id) DO UPDATE SET def = ?2", params![txt(d, "id"), d.to_string()])?; Ok(()) }
fn iso_em(seg: f64) -> String { (super::fusos::agora() + chrono::Duration::milliseconds((seg * 1000.0) as i64)).format("%Y-%m-%dT%H:%M:%S").to_string() }

// ---------- execução ----------
enum Fim { Ok(String), Cancela(String), Espera(Option<String>) }
struct Vez<'a> { b: &'a Bd, headless: bool, def: Value, d: Option<Def>, id: String,
    /// No "antes", o rascunho do registro; gravar altera só ele.
    rasc: Option<Map<String, Value>>, mexeu: Vec<String>, st: Value, direto: bool }
impl Vez<'_> {
    fn eu(&self) -> Result<Map<String, Value>> { let Some(d) = &self.d else { bail!("esta ação não tem registro principal") }; if let Some(r) = &self.rasc { return Ok(r.clone()) } if let Some(r) = self.st["excluido"].as_object() { return Ok(r.clone()) } self.b.ler(d, &self.id) }
    /// (tabela, registro) de um alvo: vazio = o próprio; uma pesquisa dele; ou o passo que criou o registro.
    fn alvo(&self, a: &str) -> Result<(Def, String)> {
        let Some(k) = a.strip_prefix("passo.") else { let d = self.d.as_ref().ok_or_else(|| anyhow!("esta ação não tem registro principal"))?; if a.is_empty() { return Ok((d.clone(), self.id.clone())) } let c = coluna(d, a)?; if txt(c, "tipo") != "pesquisa" { bail!("'{a}' não é uma pesquisa") } let i = self.eu()?.get(txt(c, "nome")).and_then(Value::as_str).map(str::to_owned).ok_or_else(|| anyhow!("'{}' está vazio neste registro", txt(c, "rotulo")))?; return Ok((self.b.def(txt(c, "tabela"))?, i)) };
        let x = &self.st["criados"][k]; if !x.is_object() { bail!("o passo que cria este registro ainda não rodou") } Ok((self.b.def(txt(x, "tabela"))?, txt(x, "registro").to_owned()))
    }
    /// (coluna, valor, texto) de um caminho: `cidade`, `cliente.cidade`, `passo.<id>.cidade`.
    fn campo(&self, cam: &str) -> Result<(Value, Value, String)> {
        let (d, r, c) = if let Some(x) = cam.strip_prefix("passo.") { let (p, c) = x.split_once('.').unwrap_or((x, "_id")); let (d, i) = self.alvo(&format!("passo.{p}"))?; let r = self.b.ler(&d, &i)?; (d, r, c.to_owned()) }
            else if let Some((l, c)) = cam.split_once('.') { let d = self.d.as_ref().ok_or_else(|| anyhow!("esta ação não tem registro principal"))?; coluna(d, l)?; let Ok((d, i)) = self.alvo(l) else { return Ok((Value::Null, Value::Null, String::new())) }; let r = self.b.ler(&d, &i)?; (d, r, c.to_owned()) }
            else { (self.d.clone().ok_or_else(|| anyhow!("esta ação não tem registro principal"))?, self.eu()?, cam.to_owned()) };
        if c.starts_with('_') { let v = r.get(&c).cloned().unwrap_or(Value::Null); let t = v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string()); return Ok((Value::Null, v, t)) }
        let k = coluna(&d, &c)?.clone(); let v = r.get(txt(&k, "nome")).cloned().unwrap_or(Value::Null); if v.is_null() { return Ok((k, v, String::new())) } let nomes = match (txt(&k, "tipo"), v.as_str()) { ("pesquisa", Some(i)) => Some(self.b.rotulos(&self.b.def(txt(&k, "tabela"))?, &[i.to_owned()])?), _ => None }; let t = texto(&k, &v, &self.b.opcoes(&k)?, nomes.as_ref()); Ok((k, v, t))
    }
    /// Um valor dinâmico: alternativas separadas por `|`, valendo a primeira que tiver conteúdo.
    fn ficha(&self, f: &str) -> Result<(Value, String)> {
        for p in f.split('|') { let p = p.trim(); if let Some(l) = p.strip_prefix('\'').and_then(|x| x.strip_suffix('\'')) { if l.is_empty() { continue } return Ok((json!(l), l.into())) }
            if let Some(r) = p.strip_prefix("agora").or_else(|| p.strip_prefix("hoje")) { let mut t = super::fusos::agora(); let r = r.trim(); if !r.is_empty() { t += prazo(r)? } let v = if p.starts_with("hoje") { t.format("%Y-%m-%d").to_string() } else { t.format("%Y-%m-%dT%H:%M:%S").to_string() }; let m = if p.starts_with("hoje") { t.format("%d/%m/%Y") } else { t.format("%d/%m/%Y %H:%M") }.to_string(); return Ok((json!(v), m)) }
            for k in ["entrada", "saida"] { if let Some(n) = p.strip_prefix(k).and_then(|x| x.strip_prefix('.')) { let v = &self.st[if k == "entrada" { "entradas" } else { "saidas" }][n]; if !v.is_null() { return Ok((v.clone(), v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string()))) } } }
            if p.starts_with("entrada.") || p.starts_with("saida.") { continue } if let Some(x) = p.strip_prefix("passo.").filter(|x| x.ends_with(".saida") || x.contains(".saida.")) { let (i, n) = x.split_once('.').unwrap_or((x, "")); let v = &self.st["retornos"][i][n.trim_start_matches("saida").trim_start_matches('.')]; if !v.is_null() { return Ok((v.clone(), v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string()))) } continue }
            let (_, v, t) = self.campo(p)?; if !v.is_null() && v != "" { return Ok((v, t)) } }
        Ok((Value::Null, String::new()))
    }
    fn valor(&self, v: &Value) -> Result<Value> {
        let Some(t) = v.as_str() else { return Ok(v.clone()) }; if !t.contains('{') { return Ok(v.clone()) } if let Some(m) = t.strip_prefix('{').and_then(|x| x.strip_suffix('}')).filter(|m| !m.contains(['{', '}'])) { return Ok(self.ficha(m)?.0) }
        let mut o = String::new(); let mut r = t; while let Some(i) = r.find('{') { o += &r[..i]; let Some(f) = r[i..].find('}') else { o += &r[i..]; return Ok(json!(o)) }; o += &self.ficha(&r[i + 1..i + f])?.1; r = &r[i + f + 1..] } Ok(json!(o + r))
    }
    fn valores(&self, d: &Def, vs: &Value, reg: Option<&Map<String, Value>>) -> Result<Map<String, Value>> {
        let mut o = Map::new(); for (k, x) in vs.as_object().into_iter().flatten() { let c = coluna(d, k)?; let n = txt(c, "nome").to_owned(); let (op, v) = if x.is_object() && !txt(x, "op").is_empty() { (txt(x, "op"), self.valor(&x["valor"])?) } else { ("definir", self.valor(x)?) }; let era = reg.and_then(|r| r.get(&n)).cloned().unwrap_or(Value::Null);
            let num = |v: &Value| -> Result<f64> { if v.is_null() { return Ok(0.0) } match self.b.converte(&json!({"nome": n, "rotulo": c["rotulo"], "tipo": "decimal", "casas": 10}), v)? { S::Real(f) => Ok(f), S::Integer(i) => Ok(i as f64), _ => Ok(0.0) } };
            o.insert(n.clone(), match op { "definir" => v, "limpar" => Value::Null, "acrescentar" => json!(format!("{}{}", era.as_str().map(str::to_owned).unwrap_or_else(|| if era.is_null() { String::new() } else { era.to_string() }), v.as_str().map(str::to_owned).unwrap_or_else(|| if v.is_null() { String::new() } else { v.to_string() }))), "somar" => json!(num(&era)? + num(&v)?), "subtrair" => json!(num(&era)? - num(&v)?), "multiplicar" => json!(num(&era)? * num(&v)?), _ => bail!("operação desconhecida: {op}") }); }
        for v in o.values_mut() { if let Some(f) = v.as_f64().filter(|f| f.fract() == 0.0 && f.abs() < 9e15 && v.is_f64()) { *v = json!(f as i64) } } Ok(o)
    }
    fn vale(&self, g: &Value) -> Result<bool> {
        let ou = txt(g, "juncao") == "ou"; let l = lista(g, "condicoes"); if l.is_empty() { return Ok(true) }
        for c in l { let x = if c["condicoes"].is_array() { self.vale(c)? } else { self.uma(c)? }; if x == ou { return Ok(ou) } } Ok(!ou)
    }
    fn uma(&self, c: &Value) -> Result<bool> {
        let cam = txt(c, "coluna"); let op = txt(c, "op"); let v = self.valor(&c["valor"])?;
        if matches!(op, "abaixo" | "abaixo_ou_igual" | "nao_abaixo") { let d = self.d.as_ref().ok_or_else(|| anyhow!("esta ação não tem registro principal"))?; return Ok(self.b.consultar(d, &json!({"ids": [self.id], "inativos": true, "n": 1, "filtro": {"juncao": "e", "condicoes": [{"coluna": cam, "op": op, "valor": v}]}}))?.total > 0) }
        if let Some(n) = cam.strip_prefix("entrada.") { let x = self.st["entradas"][n].clone(); let tp = lista(&self.def, "entradas").iter().find(|e| txt(e, "nome") == n).map(|e| match txt(e, "tipo") { "logico" => "logico", "datahora" => "datahora", "texto" | "referencia" | "tabela" => "texto", _ => "decimal" }).unwrap_or("texto"); return passa(&json!({"nome": "_", "colunas": [{"nome": "x", "rotulo": n, "tipo": tp}]}), &json!({"x": x}), &json!({"condicoes": [{"coluna": "x", "op": op, "valor": v}]})) }
        let (k, x, _) = self.campo(cam)?; if k.is_null() { let tp = if cam.ends_with("_ativo") { "logico" } else if cam.ends_with("_criado") || cam.ends_with("_modificado") { "datahora" } else { "texto" }; return passa(&json!({"nome": "_", "colunas": [{"nome": "x", "rotulo": cam, "tipo": tp}]}), &json!({"x": x}), &json!({"condicoes": [{"coluna": "x", "op": op, "valor": v}]})) }
        let n = txt(&k, "nome").to_owned(); let v = if matches!(txt(&k, "tipo"), "escolha" | "pesquisa") && !v.is_null() && !v.is_array() { sql_v(self.b.converte(&k, &v)?) } else { v }; passa(&json!({"nome": "_", "colunas": [k]}), &json!({n.clone(): x}), &json!({"condicoes": [{"coluna": n, "op": op, "valor": v}]}))
    }
    fn anota(&mut self, p: &Value, estado: &str, m: &str) { if let Some(l) = self.st["log"].as_array_mut() { if l.len() < 2000 { l.push(json!({"passo": p["id"], "tipo": p["tipo"], "nome": p["nome"], "quando": agora(), "estado": estado, "mensagem": m})) } } }
    fn corre(&mut self) -> Result<Fim> {
        let mut n = 0; loop {
            n += 1; if n > 20_000 { bail!("passos demais numa execução só") } let Some(q) = self.st["pilha"].as_array().and_then(|p| p.last()).cloned() else { return Ok(Fim::Ok(String::new())) }; let i = q[1].as_u64().unwrap_or(0) as usize;
            let Some(p) = self.def.pointer(q[0].as_str().unwrap_or("")).and_then(|l| l.get(i)).cloned() else { if let Some(l) = self.st["pilha"].as_array_mut() { l.pop(); } continue };
            let meu = format!("{}/{i}", q[0].as_str().unwrap_or("")); let anda = |st: &mut Value, desce: Option<String>| if let Some(l) = st["pilha"].as_array_mut() { if let Some(u) = l.last_mut() { u[1] = json!(i + 1) } if let Some(d) = desce { l.push(json!([d, 0])) } };
            let nome = if txt(&p, "nome").is_empty() { txt(&p, "tipo") } else { txt(&p, "nome") }.to_owned();
            match txt(&p, "tipo") {
                "estagio" => { self.anota(&p, "concluido", ""); anda(&mut self.st, Some(format!("{meu}/passos"))) }
                "se" => { let mut ir = None; for (k, r) in lista(&p, "ramos").iter().enumerate() { if self.vale(&r["condicao"]).with_context(|| nome.clone())? { ir = Some(format!("{meu}/ramos/{k}/passos")); break } } let m = match &ir { Some(r) => format!("ramo {}", r.rsplit('/').nth(1).and_then(|x| x.parse::<usize>().ok()).unwrap_or(0) + 1), None => "senão".into() }; self.anota(&p, "concluido", &m); anda(&mut self.st, Some(ir.unwrap_or(format!("{meu}/senao")))) }
                "esperar" => { if self.direto { bail!("espera só vale em segundo plano") } let desde = self.st["esperas"][txt(&p, "id")].as_str().map(str::to_owned).unwrap_or_else(agora); self.st["esperas"][txt(&p, "id")] = json!(desde); let ser = |t: &str| crate::fluxos::expr::data(&json!(t)); let ja = ser(&agora())?; let (mut ir, mut cedo): (Option<usize>, Option<(f64, String)>) = (None, None);
                    for (k, r) in lista(&p, "ramos").iter().enumerate() { let pz = &r["prazo"]; if !pz.is_null() && pz != "" { let t = pz.as_str().unwrap_or("").trim(); let quando = if let Some(x) = t.strip_prefix('+') { ser(&desde)? + prazo(&format!("+{x}"))?.num_milliseconds() as f64 / 86_400_000.0 } else { let v = self.valor(pz)?; if v.is_null() { continue } ser(v.as_str().unwrap_or(""))? }; if quando <= ja + 1e-9 { ir = Some(k); break } if cedo.as_ref().is_none_or(|c| quando < c.0) { cedo = Some((quando, super::banco::iso(quando))) } } else if self.vale(&r["condicao"]).with_context(|| nome.clone())? { ir = Some(k); break } }
                    let Some(k) = ir else { return Ok(Fim::Espera(cedo.map(|c| c.1))) }; if let Some(m) = self.st["esperas"].as_object_mut() { m.remove(txt(&p, "id")); } self.anota(&p, "concluido", &format!("ramo {}", k + 1)); anda(&mut self.st, Some(format!("{meu}/ramos/{k}/passos"))) }
                "parar" => { let m = self.valor(&p["mensagem"])?.as_str().unwrap_or("").to_owned(); self.anota(&p, txt(&p, "resultado"), &m); return Ok(if txt(&p, "resultado") == "cancelado" { Fim::Cancela(m) } else { Fim::Ok(m) }) }
                _ => { let m = self.faz(&p).with_context(|| nome.clone())?; self.anota(&p, "concluido", &m); anda(&mut self.st, None) }
            }
        }
    }
    fn faz(&mut self, p: &Value) -> Result<String> {
        let a = txt(p, "alvo"); match txt(p, "tipo") {
            "criar" => { let d = self.b.def(txt(p, "tabela"))?; let v = self.valores(&d, &p["valores"], None)?; let r = self.b.salvar(&d, None, &v, "trabalho")?; let i = r.get("_id").cloned().unwrap_or(Value::Null); self.st["criados"][txt(p, "id")] = json!({"tabela": d["nome"], "registro": i}); Ok(r.get(txt(&d, "principal")).and_then(Value::as_str).unwrap_or("").into()) }
            "atualizar" | "estado" => {
                let est = txt(p, "tipo") == "estado"; if a.is_empty() && self.rasc.is_some() { let d = self.d.clone().unwrap_or_default(); let r = self.eu()?; let v = if est { return Err(anyhow!("mudar o estado do próprio registro só vale depois da gravação")) } else { self.valores(&d, &p["valores"], Some(&r))? }; let n = v.len(); for (k, x) in v { if !self.mexeu.contains(&k) { self.mexeu.push(k.clone()) } if let Some(r) = &mut self.rasc { r.insert(k, x); } } return Ok(format!("{n} coluna(s)")) }
                if a.is_empty() && self.st["excluido"].is_object() { bail!("o registro já foi excluído") } let (d, i) = self.alvo(a)?; let r = self.b.ler(&d, &i)?; let v = if est { let mut m = Map::new(); m.insert("_ativo".into(), json!(p["ativo"] != false)); if let (Some(c), false) = (super::relacoes::de_status(&d), txt(p, "razao").is_empty()) { m.insert(txt(c, "nome").into(), p["razao"].clone()); } m } else { self.valores(&d, &p["valores"], Some(&r))? }; self.b.salvar(&d, Some(&i), &v, "trabalho")?; Ok(format!("{} coluna(s)", v.len()))
            }
            "filho" => { let f = acha(self.b, txt(p, "trabalho"))?; if f["filho"] != true { bail!("'{}' não aceita ser chamado como filho", txt(&f, "nome")) } if f["ativo"] != true { bail!("'{}' está desativado", txt(&f, "nome")) } let (d, i) = self.alvo(a)?; if d["nome"] != f["tabela"] { bail!("'{}' é da tabela {}", txt(&f, "nome"), txt(&f, "tabela")) } comeca(self.b, &f, &d, &i, None)?; Ok(txt(&f, "nome").into()) }
            "acao" => { let f = acha(self.b, txt(p, "acao"))?; let mut e = Map::new(); for (k, v) in p["entradas"].as_object().into_iter().flatten() { e.insert(k.clone(), self.valor(v)?); } let alvo = if txt(&f, "tabela").is_empty() { None } else { Some(self.alvo(a)?) }; let r = chama(self.b, self.headless, &f, alvo, &Value::Object(e))?; self.st["retornos"][txt(p, "id")] = r; Ok(txt(&f, "nome").into()) }
            "fluxo" => { let mut e = json!({"tabela": self.d.as_ref().map(|d| d["nome"].clone()), "registro": self.id}); for (k, v) in p["entradas"].as_object().into_iter().flatten() { e[k] = self.valor(v)?; } let r = crate::fluxos::executar(&Ctx { dir: self.b.dir.parent().unwrap_or(&self.b.dir).join("fluxos"), headless: self.headless }, &json!({"fluxo": p["fluxo"], "entradas": e, "esperar_s": if self.direto { 20 } else { 60 }}))?; if matches!(txt(&r, "estado"), "falha" | "falhou" | "erro") { bail!("o fluxo '{}' falhou: {}", txt(p, "fluxo"), txt(&r, "mensagem")) } Ok(txt(p, "fluxo").into()) }
            "saida" => { let n = txt(p, "saida"); let x = lista(&self.def, "saidas").iter().find(|s| txt(s, "nome") == n).cloned().ok_or_else(|| anyhow!("a saída '{n}' não existe"))?; let v = self.valor(&p["valor"])?; self.st["saidas"][n] = argumento(self.b, &x, &v)?; Ok(n.into()) }
            t => bail!("passo desconhecido: {t}"),
        }
    }
}
/// `+3d`, `-2h`, `+30min`, `+1sem`, `+2mes`.
fn prazo(t: &str) -> Result<chrono::Duration> { let t = t.trim().replace(' ', ""); let i = t.find(|c: char| c.is_alphabetic()).ok_or_else(|| anyhow!("prazo inválido: {t}. Use +3d, +2h, +30min, +1sem ou +2mes"))?; let n: f64 = t[..i].trim_start_matches('+').replace(',', ".").parse().map_err(|_| anyhow!("prazo inválido: {t}"))?; let u = match &t[i..] { "min" | "m" => 60.0, "h" => 3600.0, "d" => 86_400.0, "sem" => 604_800.0, "mes" | "mês" => 2_592_000.0, "s" => 1.0, x => bail!("unidade desconhecida: {x}") }; Ok(chrono::Duration::milliseconds((n * u * 1000.0) as i64)) }
fn inicio() -> Value { json!({"pilha": [["/passos", 0]], "criados": {}, "entradas": {}, "saidas": {}, "retornos": {}, "esperas": {}, "log": []}) }

/// Confere e converte um argumento de ação.
fn argumento(b: &Bd, e: &Value, v: &Value) -> Result<Value> {
    let n = txt(e, "nome"); if v.is_null() || v == "" { if e["obrigatorio"] == true { bail!("falta o argumento '{n}'") } return Ok(Value::Null) } let c = |t: &str| -> Result<Value> { Ok(sql_v(b.converte(&json!({"nome": n, "rotulo": n, "tipo": t, "casas": if t == "moeda" { 4 } else { 10 }}), v)?)) };
    Ok(match txt(e, "tipo") { "logico" => json!(match v { Value::Bool(x) => *x, v => matches!(super::banco::norm(&v.to_string().replace('"', "")).as_str(), "sim" | "true" | "1") }), "datahora" => c("datahora")?, "decimal" => c("decimal")?, "moeda" => c("moeda")?, "inteiro" | "escolha" => c("inteiro")?, "flutuante" => json!(v.as_f64().or_else(|| v.as_str().and_then(|s| s.replace(',', ".").parse().ok())).ok_or_else(|| anyhow!("{n}: não é um número"))?),
        "tabela" | "referencia" => { let d = b.def(txt(e, "tabela"))?; let i = sql_v(b.converte(&json!({"nome": n, "rotulo": n, "tipo": "pesquisa", "tabela": d["nome"]}), v)?); if txt(e, "tipo") == "tabela" { let mut r = b.ler(&d, i.as_str().unwrap_or(""))?; r.remove("_texto"); Value::Object(r) } else { i } }
        "lista" => { let l = v.as_array().ok_or_else(|| anyhow!("{n}: informe uma lista"))?; if l.len() > 5000 { bail!("{n}: lista grande demais") } json!(l) } _ => json!(v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string())) })
}
/// Executa uma ação e devolve as saídas. Com `reverter`, uma falha desfaz tudo.
pub fn chama(b: &Bd, headless: bool, f: &Value, alvo: Option<(Def, String)>, ent: &Value) -> Result<Value> {
    if txt(f, "tipo") != "acao" { bail!("'{}' não é uma ação", txt(f, "nome")) } if f["ativo"] != true { bail!("a ação '{}' está desativada", txt(f, "nome")) } if f["modelo"] == true { bail!("'{}' é um modelo", txt(f, "nome")) }
    for k in ent.as_object().into_iter().flatten().map(|x| x.0) { if !lista(f, "entradas").iter().any(|e| txt(e, "nome") == k) { bail!("a ação não tem a entrada '{k}'") } } let mut st = inicio(); for e in lista(f, "entradas") { st["entradas"][txt(e, "nome")] = argumento(b, e, &ent[txt(e, "nome")])? }
    let (d, id) = match alvo { Some((d, i)) => { b.ler(&d, &i)?; (Some(d), i) } None if !txt(f, "tabela").is_empty() => bail!("esta ação precisa de um registro de {}", txt(f, "tabela")), None => (None, String::new()) };
    let chave = (txt(f, "id").to_owned(), id.clone()); if CADEIA.with(|c| c.borrow().len()) as i64 >= VOLTAS { bail!("a ação '{}' chama a si mesma sem fim", txt(f, "nome")) }
    let corre = |b: &Bd| -> Result<Value> { CADEIA.with(|c| c.borrow_mut().push(chave.clone())); let mut v = Vez { b, headless, def: f.clone(), d: d.clone(), id: id.clone(), rasc: None, mexeu: vec![], st: st.clone(), direto: true }; let r = v.corre(); CADEIA.with(|c| c.borrow_mut().pop()); match r? { Fim::Cancela(m) => bail!("{}", if m.is_empty() { format!("a ação '{}' foi cancelada", txt(f, "nome")) } else { m }), _ => { for s in lista(f, "saidas") { if s["obrigatorio"] == true && v.st["saidas"][txt(s, "nome")].is_null() { bail!("a ação não definiu a saída '{}'", txt(s, "nome")) } } Ok(v.st["saidas"].clone()) } } };
    let r = if f["reverter"] == false { corre(b) } else { b.tudo(corre) }; if let Err(e) = &r { falhou(b, f, "", &id, e) } r
}
/// Guarda a falha de tempo real para gravar depois que a operação for desfeita.
fn falhou(b: &Bd, f: &Value, t: &str, id: &str, e: &anyhow::Error) { if f["registrar_falhas"] == true { b.pend.borrow_mut().falhas.push(json!({"trabalho": f["id"], "nome": f["nome"], "tabela": t, "registro": id, "mensagem": format!("{e:#}")})) } }
fn atual(b: &Bd, f: &Value, d: &Def, id: &str) -> Result<()> { // tempo real, depois da gravação
    let k = (txt(f, "id").to_owned(), id.to_owned()); let voltas = CADEIA.with(|c| c.borrow().iter().filter(|x| **x == k).count()) as i64; if voltas >= VOLTAS { bail!("o fluxo de trabalho '{}' repete sem fim neste registro", txt(f, "nome")) }
    CADEIA.with(|c| c.borrow_mut().push(k)); let mut v = Vez { b, headless: crate::sem_tela(), def: f.clone(), d: Some(d.clone()), id: id.to_owned(), rasc: None, mexeu: vec![], st: inicio(), direto: true }; let r = v.corre(); CADEIA.with(|c| c.borrow_mut().pop());
    match r { Ok(Fim::Cancela(m)) => { let e = anyhow!("{}", if m.is_empty() { format!("barrado por '{}'", txt(f, "nome")) } else { m }); falhou(b, f, txt(d, "nome"), id, &e); Err(e) } Err(e) => { let e = e.context(format!("fluxo de trabalho '{}'", txt(f, "nome"))); falhou(b, f, txt(d, "nome"), id, &e); Err(e) } Ok(_) => Ok(()) }
}
/// Põe na fila (segundo plano) ou roda já (tempo real).
fn comeca(b: &Bd, f: &Value, d: &Def, id: &str, excluido: Option<&Map<String, Value>>) -> Result<Option<i64>> {
    if txt(f, "modo") == "tempo_real" { atual(b, f, d, id)?; return Ok(None) } let fundo = FUNDO.with(|x| *x.borrow()); let mut st = inicio(); if let Some(r) = excluido { st["excluido"] = Value::Object(r.clone()) } let demais = fundo >= VOLTAS;
    b.c.execute("INSERT INTO _sessoes(trabalho, nome, tabela, registro, estado, motivo, mensagem, def, dados, inicio, fim, fundo) VALUES(?,?,?,?,?,?,?,?,?,?,?,?)", params![txt(f, "id"), txt(f, "nome"), txt(d, "nome"), id, if demais { "falhou" } else { "pronto" }, if demais { "repeticao" } else { "" }, if demais { "parado: o fluxo repetiu 16 vezes seguidas neste registro" } else { "" }, f.to_string(), st.to_string(), agora(), demais.then(agora), fundo])?;
    b.pend.borrow_mut().fila = true; Ok(Some(b.c.last_insert_rowid()))
}
fn dispara(f: &Value, acao: &str, cols: &[&str]) -> bool { let q = &f["quando"]; match acao { "criar" => q["criar"] == true, "excluir" => q["excluir"] == true, "alterar" => q["estado"] == true && cols.contains(&"_ativo") || lista(q, "colunas").iter().any(|c| cols.contains(&c.as_str().unwrap_or(""))), _ => false } }
fn da_tabela(b: &Bd, d: &Def) -> Result<Vec<Value>> { if b.c.query_row("SELECT 1 FROM _trabalhos LIMIT 1", [], |_| Ok(())).optional()?.is_none() { return Ok(vec![]) } Ok(todos(b)?.into_iter().filter(|f| f["ativo"] == true && f["modelo"] != true && txt(f, "tipo") != "acao" && f["tabela"] == d["nome"]).collect()) }
/// Antes de gravar uma alteração: pode mudar os valores ou barrar.
pub fn antes(b: &Bd, d: &Def, velho: Option<&Map<String, Value>>, novo: &mut Map<String, Value>, mexeu: &mut Vec<String>, ativo: Option<bool>) -> Result<()> {
    let Some(v) = velho else { return Ok(()) }; let fs = da_tabela(b, d)?; if fs.is_empty() { return Ok(()) } let mut cs: Vec<String> = mexeu.iter().filter(|k| v.get(*k) != novo.get(*k)).cloned().collect(); if ativo.is_some_and(|a| v.get("_ativo") != Some(&json!(a))) { cs.push("_ativo".into()) } let id = v.get("_id").and_then(Value::as_str).unwrap_or("").to_owned();
    for f in fs.iter().filter(|f| txt(f, "modo") == "tempo_real" && txt(f, "momento") == "antes" && dispara(f, "alterar", &cs.iter().map(String::as_str).collect::<Vec<_>>())) {
        let mut z = Vez { b, headless: crate::sem_tela(), def: f.clone(), d: Some(d.clone()), id: id.clone(), rasc: Some(novo.clone()), mexeu: vec![], st: inicio(), direto: true }; let r = z.corre(); let e = match r { Ok(Fim::Cancela(m)) => anyhow!("{}", if m.is_empty() { format!("barrado por '{}'", txt(f, "nome")) } else { m }), Err(e) => e.context(format!("fluxo de trabalho '{}'", txt(f, "nome"))), Ok(_) => { if let Some(r) = z.rasc { for k in z.mexeu { if let Some(x) = r.get(&k) { novo.insert(k.clone(), x.clone()); } if !mexeu.contains(&k) { mexeu.push(k) } } } continue } }; falhou(b, f, txt(d, "nome"), &id, &e); return Err(e)
    } Ok(())
}
/// Depois de criar ou alterar.
pub fn depois(b: &Bd, d: &Def, id: &str, acao: &str, dif: &Value) -> Result<()> {
    if !matches!(acao, "criar" | "alterar") { return Ok(()) } if b.c.query_row("SELECT 1 FROM _sessoes WHERE estado = 'aguardando' LIMIT 1", [], |_| Ok(())).optional()?.is_some() { b.pend.borrow_mut().fila = true } let cs: Vec<&str> = dif.as_object().into_iter().flatten().map(|x| x.0.as_str()).collect();
    for f in da_tabela(b, d)?.iter().filter(|f| dispara(f, acao, &cs) && !(acao == "alterar" && txt(f, "modo") == "tempo_real" && txt(f, "momento") == "antes")) { comeca(b, f, d, id, None)?; } Ok(())
}
/// Antes de excluir: os de tempo real podem barrar; os de segundo plano levam uma cópia do registro.
pub fn ao_excluir(b: &Bd, d: &Def, r: &Map<String, Value>) -> Result<()> { let id = r.get("_id").and_then(Value::as_str).unwrap_or(""); for f in da_tabela(b, d)?.iter().filter(|f| dispara(f, "excluir", &[])) { comeca(b, f, d, id, Some(r))?; } Ok(()) }

/// Ao fechar o banco: grava falhas de tempo real e chama quem roda a fila.
impl Drop for Bd {
    fn drop(&mut self) {
        let p = std::mem::take(&mut *self.pend.borrow_mut()); if !self.c.is_autocommit() { return } for f in &p.falhas { let _ = self.c.execute("INSERT INTO _sessoes(trabalho, nome, tabela, registro, estado, motivo, mensagem, inicio, fim, dados) VALUES(?,?,?,?,'falhou','tempo_real',?,?,?,'{}')", params![txt(f, "trabalho"), txt(f, "nome"), txt(f, "tabela"), txt(f, "registro"), txt(f, "mensagem"), agora(), agora()]); }
        if p.fila && !cfg!(test) && FUNDO.with(|x| *x.borrow()) == 0 { let d = self.dir.clone(); let _ = std::thread::Builder::new().stack_size(64 << 20).spawn(move || vigia(d)); }
    }
}
static VIVOS: Mutex<Vec<PathBuf>> = Mutex::new(vec![]);
/// Uma por pasta: roda a fila e dorme até o próximo prazo de espera.
fn vigia(d: PathBuf) {
    { let mut v = VIVOS.lock().unwrap_or_else(|e| e.into_inner()); if v.contains(&d) { drop(v); let _ = anda(&d); return } v.push(d.clone()) }
    loop { match anda(&d) { Ok(Some(q)) => { let s = crate::fluxos::expr::data(&json!(q)).ok().zip(crate::fluxos::expr::data(&json!(agora())).ok()).map(|(a, b)| (a - b) * 86_400.0).unwrap_or(5.0); std::thread::sleep(std::time::Duration::from_secs_f64(s.clamp(0.5, 30.0))) } Ok(None) => break, Err(e) => { eprintln!("fluxos de trabalho: {e:#}"); break } } }
    VIVOS.lock().unwrap_or_else(|e| e.into_inner()).retain(|x| *x != d);
}
pub fn acorda(c: &Ctx) { let d = c.dir.clone(); if !cfg!(test) && d.join("dados.db").exists() { let _ = std::thread::Builder::new().stack_size(64 << 20).spawn(move || vigia(d)); } }
/// Roda tudo o que está pronto e confere quem espera. Devolve a hora da próxima espera com prazo.
pub fn anda(dir: &Path) -> Result<Option<String>> {
    let b = Bd::em(dir.to_path_buf())?; let mut n = 0; let mut mudou = false; let mut vistos = HashSet::new();
    loop { let x: Option<(i64, bool)> = b.c.query_row("SELECT id, estado = 'aguardando' FROM _sessoes WHERE estado = 'pronto' ORDER BY id LIMIT 1", [], |r| Ok((r.get(0)?, r.get(1)?))).optional()?; let x = match x { Some(x) => Some(x), None => { let mut q = b.c.prepare("SELECT id FROM _sessoes WHERE estado = 'aguardando' AND COALESCE(motivo, '') <> 'pausado' ORDER BY id")?; let l = q.query_map([], |r| r.get::<_, i64>(0))?.collect::<rusqlite::Result<Vec<_>>>()?; l.into_iter().find(|i| !vistos.contains(i)).map(|i| (i, true)) } };
        let Some((id, esp)) = x else { break }; if esp { vistos.insert(id); } else { vistos.clear() } n += 1; if n > 5000 { break } let antes = if esp { "aguardando" } else { "pronto" }; if b.c.execute("UPDATE _sessoes SET estado = 'rodando' WHERE id = ? AND estado = ?", params![id, antes])? == 0 { continue } if sessao(&b, id, esp)? { mudou = true } }
    if mudou { b.avisa() } let p: Option<String> = b.c.query_row("SELECT MIN(acorda) FROM _sessoes WHERE estado = 'aguardando' AND acorda IS NOT NULL AND COALESCE(motivo, '') <> 'pausado'", [], |r| r.get(0)).optional()?.flatten(); drop(b); super::assistente::anda(dir)?; Ok([p, super::tarefas::anda(dir)?, super::fluxodados::anda(dir)?].into_iter().flatten().min())
}
/// Devolve se algo além de uma espera que continua aconteceu.
fn sessao(b: &Bd, id: i64, esp: bool) -> Result<bool> {
    let (t, r, def, st, fundo): (String, String, String, String, i64) = b.c.query_row("SELECT tabela, registro, def, dados, fundo FROM _sessoes WHERE id = ?", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?; let def: Value = serde_json::from_str(&def)?; let st: Value = serde_json::from_str(&st)?; let log = lista(&st, "log").len();
    let mut v = Vez { b, headless: crate::sem_tela(), d: Some(b.def(&t)).transpose().unwrap_or(None), id: r, rasc: None, mexeu: vec![], st, direto: false, def }; FUNDO.with(|x| *x.borrow_mut() = fundo + 1); let f = if v.d.is_none() { Err(anyhow!("a tabela '{t}' não existe mais")) } else { v.corre() }; FUNDO.with(|x| *x.borrow_mut() = 0);
    let (e, mo, m, ac) = match f { Ok(Fim::Ok(m)) => ("concluido", "", m, None), Ok(Fim::Cancela(m)) => ("cancelado", "", m, None), Ok(Fim::Espera(a)) => ("aguardando", "", String::new(), a), Err(e) => ("suspenso", "falhou", format!("{e:#}"), None) }; let fim = matches!(e, "concluido" | "cancelado"); let andou = lista(&v.st, "log").len() > log || e != "aguardando";
    if e == "suspenso" { if let Some(l) = v.st["log"].as_array_mut() { l.push(json!({"quando": agora(), "estado": "falhou", "mensagem": m})) } }
    if e == "concluido" && v.def["guardar_concluidos"] == false { b.c.execute("DELETE FROM _sessoes WHERE id = ?", [id])?; } else { b.c.execute("UPDATE _sessoes SET estado = ?, motivo = ?, mensagem = ?, dados = ?, acorda = ?, fim = ? WHERE id = ?", params![e, mo, m, v.st.to_string(), ac, fim.then(agora), id])?; } Ok(andou || !esp)
}

// ---------- conferência ----------
pub fn valida(b: &Bd, f: &Value) -> Vec<Value> {
    let mut l = vec![]; let acao = txt(f, "tipo") == "acao"; let d = b.def(txt(f, "tabela")).ok(); let mut p = |c: &str, m: String| l.push(json!({"caminho": c, "mensagem": m}));
    if d.is_none() && !(acao && txt(f, "tabela").is_empty()) { p("", "escolha a tabela".into()) } if lista(f, "passos").is_empty() { p("", "acrescente ao menos um passo".into()) }
    let q = &f["quando"]; if !acao && f["manual"] != true && f["filho"] != true && f["modelo"] != true && !(q["criar"] == true || q["excluir"] == true || q["estado"] == true || !lista(q, "colunas").is_empty()) { p("", "escolha quando o fluxo começa".into()) }
    if let Some(d) = &d { for c in lista(q, "colunas") { if coluna(d, c.as_str().unwrap_or("")).is_err() { p("", format!("a coluna '{}' do gatilho não existe", c.as_str().unwrap_or(""))) } } }
    for k in ["entradas", "saidas"] { let mut v = HashSet::new(); for e in lista(f, k) { let n = txt(e, "nome"); if n.is_empty() || !n.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') { p("", format!("argumento com nome inválido: '{n}'")) } if !v.insert(n.to_owned()) { p("", format!("argumento repetido: '{n}'")) } if !ARGS.iter().any(|a| a.0 == txt(e, "tipo")) { p("", format!("'{n}': tipo de argumento desconhecido")) } if matches!(txt(e, "tipo"), "tabela" | "referencia") && b.def(txt(e, "tabela")).is_err() { p("", format!("'{n}': escolha a tabela")) } } }
    let mut criados = std::collections::HashMap::new(); passos(b, f, d.as_ref(), &f["passos"], "/passos", 0, &mut criados, &mut l); l
}
#[allow(clippy::too_many_arguments)]
fn passos(b: &Bd, f: &Value, d: Option<&Def>, ps: &Value, cam: &str, fundo: usize, cr: &mut std::collections::HashMap<String, Def>, l: &mut Vec<Value>) {
    for (i, p) in ps.as_array().into_iter().flatten().enumerate() {
        let c = format!("{cam}/{i}"); let mut e = |m: String| l.push(json!({"caminho": c, "mensagem": m})); if fundo > 12 { return e("níveis demais".into()) } let t = txt(p, "tipo"); if !PASSOS.contains(&t) { e(format!("passo desconhecido: {t}")); continue } if txt(p, "id").is_empty() { e("passo sem id".into()) }
        let alvo = |a: &str, cr: &std::collections::HashMap<String, Def>| -> Result<Def> { if a.is_empty() { return d.cloned().ok_or_else(|| anyhow!("esta ação não tem registro principal")) } if let Some(k) = a.strip_prefix("passo.") { return cr.get(k).cloned().ok_or_else(|| anyhow!("o registro escolhido é criado depois deste passo")) } let c = coluna(d.ok_or_else(|| anyhow!("esta ação não tem registro principal"))?, a)?; b.def(txt(c, "tabela")) };
        let campo = |k: &str, cr: &std::collections::HashMap<String, Def>| -> Result<()> { if let Some(n) = k.strip_prefix("entrada.") { return if lista(f, "entradas").iter().any(|x| txt(x, "nome") == n) { Ok(()) } else { Err(anyhow!("a entrada '{n}' não existe")) } } if k.starts_with("saida.") || k.contains(".saida") { return Ok(()) } let (dd, c) = if let Some(x) = k.strip_prefix("passo.") { let (i, c) = x.split_once('.').unwrap_or((x, "_id")); (alvo(&format!("passo.{i}"), cr)?, c) } else if let Some((a, c)) = k.split_once('.') { (alvo(a, cr)?, c) } else { (alvo("", cr)?, k) }; if c.starts_with('_') { return Ok(()) } coluna(&dd, c).map(|_| ()) };
        let dinamico = |v: &Value, cr: &std::collections::HashMap<String, Def>| -> Result<()> { let Some(t) = v.as_str() else { return Ok(()) }; let mut r = t; while let Some(i) = r.find('{') { let Some(z) = r[i..].find('}') else { bail!("falta fechar uma chave em '{t}'") }; for x in r[i + 1..i + z].split('|') { let x = x.trim(); if x.starts_with('\'') { continue } if let Some(q) = x.strip_prefix("agora").or_else(|| x.strip_prefix("hoje")) { if !q.trim().is_empty() { prazo(q)?; } continue } campo(x, cr)? } r = &r[i + z + 1..] } Ok(()) };
        fn conds(g: &Value, o: &mut Vec<Value>) { for c in lista(g, "condicoes") { if c["condicoes"].is_array() { conds(c, o) } else { o.push(c.clone()) } } }
        let mut confere_cond = |g: &Value, vazia: bool, cr: &std::collections::HashMap<String, Def>, e: &mut dyn FnMut(String)| { let mut o = vec![]; conds(g, &mut o); if o.is_empty() && !vazia { e("a condição está vazia".into()) } for c in o { if let Err(x) = campo(txt(&c, "coluna"), cr).and_then(|_| dinamico(&c["valor"], cr)) { e(format!("{x:#}")) } if !super::banco::op_ok(txt(&c, "op")) { e(format!("operador desconhecido: {}", txt(&c, "op"))) } } };
        match t {
            "criar" | "atualizar" => { let dd = if t == "criar" { b.def(txt(p, "tabela")) } else { alvo(txt(p, "alvo"), cr) }; match dd { Err(x) => e(format!("{x:#}")), Ok(dd) => { let vs = p["valores"].as_object().cloned().unwrap_or_default(); if vs.is_empty() && t == "atualizar" { e("nenhuma coluna para atualizar".into()) } for (k, v) in &vs { match coluna(&dd, k) { Err(x) => e(format!("{x:#}")), Ok(k) => { if matches!(txt(k, "tipo"), "formula" | "acumulada") { e(format!("'{}' é calculada", txt(k, "rotulo"))) } let op = txt(v, "op"); if matches!(op, "somar" | "subtrair" | "multiplicar") && !matches!(txt(k, "tipo"), "inteiro" | "decimal" | "moeda" | "percentual") { e(format!("'{}' não é número", txt(k, "rotulo"))) } if op == "acrescentar" && !matches!(txt(k, "tipo"), "texto" | "longo" | "email" | "telefone" | "url") { e(format!("'{}' não é texto", txt(k, "rotulo"))) } } } if let Err(x) = dinamico(if v.is_object() { &v["valor"] } else { v }, cr) { e(format!("{x:#}")) } }
                if t == "criar" { for k in lista(&dd, "colunas") { let n = txt(k, "nome"); if k["obrigatoria"] == true && k["padrao"].is_null() && txt(k, "tipo") != "autonumeracao" && !vs.contains_key(n) { e(format!("falta '{}', que é obrigatória", txt(k, "rotulo"))) } } cr.insert(txt(p, "id").into(), dd); } } } }
            "estado" => { if let Err(x) = alvo(txt(p, "alvo"), cr) { e(format!("{x:#}")) } if txt(f, "momento") == "antes" && txt(p, "alvo").is_empty() { e("mudar o estado do próprio registro só vale depois da gravação".into()) } }
            "filho" => match acha(b, txt(p, "trabalho")) { Err(_) => e("escolha o fluxo filho".into()), Ok(x) => { if x["filho"] != true { e(format!("'{}' não aceita ser chamado como filho", txt(&x, "nome"))) } if alvo(txt(p, "alvo"), cr).is_ok_and(|a| a["nome"] != x["tabela"]) { e(format!("'{}' é de outra tabela", txt(&x, "nome"))) } } },
            "acao" => match acha(b, txt(p, "acao")) { Err(_) => e("escolha a ação".into()), Ok(x) => { for n in lista(&x, "entradas").iter().filter(|n| n["obrigatorio"] == true) { if p["entradas"][txt(n, "nome")].is_null() || p["entradas"][txt(n, "nome")] == "" { e(format!("falta a entrada '{}'", txt(n, "nome"))) } } for v in p["entradas"].as_object().into_iter().flatten().map(|x| x.1) { if let Err(x) = dinamico(v, cr) { e(format!("{x:#}")) } } } },
            "fluxo" => if txt(p, "fluxo").is_empty() { e("escolha o fluxo do app Fluxos".into()) }, "saida" => { if !lista(f, "saidas").iter().any(|s| s["nome"] == p["saida"]) { e("escolha a saída".into()) } if let Err(x) = dinamico(&p["valor"], cr) { e(format!("{x:#}")) } }
            "parar" => if !matches!(txt(p, "resultado"), "concluido" | "cancelado") { e("escolha como terminar".into()) },
            "estagio" => { if fundo > 0 { e("estágio não fica dentro de outro passo".into()) } passos(b, f, d, &p["passos"], &format!("{c}/passos"), fundo + 1, cr, l) }
            "se" | "esperar" => { let rs = lista(p, "ramos"); if rs.is_empty() { e("falta a condição".into()) } if t == "esperar" && (txt(f, "modo") == "tempo_real" || txt(f, "tipo") == "acao") { e("espera só vale em segundo plano; tire-a para usar tempo real".into()) } for r in rs { if t == "esperar" && !r["prazo"].is_null() && r["prazo"] != "" { let z = r["prazo"].as_str().unwrap_or(""); if let Err(x) = if z.starts_with('+') { prazo(z).map(|_| ()) } else { dinamico(&r["prazo"], cr) } { e(format!("{x:#}")) } } else { confere_cond(&r["condicao"], false, cr, &mut e) } } for (k, r) in rs.iter().enumerate() { passos(b, f, d, &r["passos"], &format!("{c}/ramos/{k}/passos"), fundo + 1, cr, l) } if t == "se" { passos(b, f, d, &p["senao"], &format!("{c}/senao"), fundo + 1, cr, l) } }
            _ => {}
        }
    }
}

// ---------- comandos ----------
fn resumo(b: &Bd, f: &Value) -> Result<Value> { let mut x = f.clone(); let mut q = b.c.prepare("SELECT estado, COUNT(*) FROM _sessoes WHERE trabalho = ? GROUP BY estado")?; let m: Map<String, Value> = q.query_map([txt(f, "id")], |r| Ok((r.get::<_, String>(0)?, json!(r.get::<_, i64>(1)?))))?.collect::<rusqlite::Result<_>>()?; x["sessoes"] = Value::Object(m); Ok(x) }
pub fn trabalhos(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; acorda(c); let t = txt(a, "tabela"); let l: Vec<Value> = todos(&b)?.iter().filter(|f| t.is_empty() || txt(f, "tabela") == t).map(|f| resumo(&b, f)).collect::<Result<_>>()?; Ok(json!({"trabalhos": l, "argumentos": ARGS})) }
pub fn trabalho_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let n = &a["trabalho"]; if !n.is_object() { bail!("'trabalho' é um objeto") } let velho = if txt(n, "id").is_empty() { None } else { Some(acha(&b, txt(n, "id"))?) }; if velho.as_ref().is_some_and(|v| v["ativo"] == true) { bail!("desative antes de editar") }
    let mut x = velho.clone().unwrap_or_else(|| json!({"id": novo_id("w"), "tipo": "trabalho", "modo": "segundo_plano", "quando": {}, "passos": [], "ativo": false, "guardar_concluidos": true, "registrar_falhas": true, "reverter": true, "criado": agora()}));
    for k in ["nome", "descricao", "tipo", "tabela", "modo", "momento", "quando", "manual", "filho", "modelo", "passos", "entradas", "saidas", "reverter", "registrar_falhas", "guardar_concluidos", "unico"] { if !n[k].is_null() { x[k] = n[k].clone() } }
    let nome = txt(&x, "nome").trim().to_owned(); if nome.is_empty() || nome.chars().count() > 100 { bail!("o nome precisa ter de 1 a 100 caracteres") } if todos(&b)?.iter().any(|f| f["id"] != x["id"] && fx::igual(txt(f, "nome"), &nome)) { bail!("já existe um fluxo de trabalho ou ação com o nome '{nome}'") } x["nome"] = json!(nome);
    if let Some(v) = &velho { if v["tipo"] != x["tipo"] { bail!("o tipo não muda depois de criado") } if v["tabela"] != x["tabela"] { bail!("a tabela não muda depois de criado") } } if !matches!(txt(&x, "tipo"), "trabalho" | "acao") { bail!("tipo é trabalho ou acao") } if !matches!(txt(&x, "modo"), "segundo_plano" | "tempo_real") { bail!("modo é segundo_plano ou tempo_real") } if !matches!(txt(&x, "momento"), "" | "antes" | "depois") { bail!("momento é antes ou depois") }
    if !txt(&x, "tabela").is_empty() { x["tabela"] = b.def(txt(&x, "tabela"))?["nome"].clone() } else if txt(&x, "tipo") != "acao" { bail!("escolha a tabela") }
    if txt(&x, "tipo") == "acao" { x["modo"] = json!("tempo_real"); if txt(&x, "unico").is_empty() { let p = super::solucoes::fornecedores(c, &json!({})).ok().and_then(|f| f.as_array().and_then(|l| l.last().map(|f| txt(f, "prefixo").to_owned()))).filter(|p| !p.is_empty()).unwrap_or_else(|| "new".into()); x["unico"] = json!(format!("{p}_{}", slug(txt(&x, "nome")))) } let u = txt(&x, "unico"); if !u.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') { bail!("o nome único usa só letras, números e _") } if todos(&b)?.iter().any(|f| f["id"] != x["id"] && f["unico"] == u) { bail!("o nome único '{u}' já existe") } if velho.as_ref().is_some_and(|v| v["unico"] != u) { bail!("o nome único não muda") } }
    if x.to_string().len() > 2 << 20 { bail!("fluxo grande demais") } fn ids(l: &mut Value) { for p in l.as_array_mut().into_iter().flatten() { if txt(p, "id").is_empty() { p["id"] = json!(novo_id("p")) } for k in ["passos", "senao"] { if p[k].is_array() { ids(&mut p[k]) } } if p["ramos"].is_array() { for r in p["ramos"].as_array_mut().into_iter().flatten() { ids(&mut r["passos"]) } } } } ids(&mut x["passos"]);
    x["modificado"] = json!(agora()); poe(&b, &x)?; b.avisa(); Ok(json!({"id": x["id"], "trabalho": x, "problemas": valida(&b, &x)}))
}
pub fn trabalho_validar(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let f = if a["trabalho"].is_object() { a["trabalho"].clone() } else { acha(&b, s(a, "trabalho")?)? }; Ok(json!({"problemas": valida(&b, &f)})) }
pub fn trabalho_ativar(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let mut f = acha(&b, s(a, "id")?)?; let on = a["ativo"] != false; if on { let p = valida(&b, &f); if let Some(x) = p.first() { bail!("corrija antes de ativar: {}{}", txt(x, "mensagem"), if p.len() > 1 { format!(" (e mais {})", p.len() - 1) } else { String::new() }) } } f["ativo"] = json!(on); poe(&b, &f)?; b.avisa(); Ok(json!({"ativo": on})) }
pub fn trabalho_excluir(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let f = acha(&b, s(a, "id")?)?; if f["ativo"] == true { bail!("desative antes de excluir") } let i = txt(&f, "id"); let n: i64 = b.c.query_row("SELECT COUNT(*) FROM _sessoes WHERE trabalho = ? AND estado IN ('pronto', 'rodando', 'aguardando')", [i], |r| r.get(0))?; if n > 0 { bail!("há {n} execução(ões) em andamento; cancele antes") } if let Some(x) = todos(&b)?.iter().find(|x| x["id"] != f["id"] && x["passos"].to_string().contains(&format!("\"{i}\""))) { bail!("'{}' chama este", txt(x, "nome")) } b.c.execute("DELETE FROM _trabalhos WHERE id = ?", [i])?; b.c.execute("DELETE FROM _sessoes WHERE trabalho = ?", [i])?; b.avisa(); Ok(json!({"ok": true})) }
pub fn trabalho_de_modelo(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let mut f = acha(&b, s(a, "modelo")?)?; if f["modelo"] != true { bail!("'{}' não é um modelo", txt(&f, "nome")) } drop(b); for k in ["id", "unico", "ativo", "criado"] { if let Some(m) = f.as_object_mut() { m.remove(k); } } f["modelo"] = json!(false); f["nome"] = json!(s(a, "nome")?); trabalho_salvar(c, &json!({"trabalho": f})) }
pub fn trabalho_executar(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let f = acha(&b, s(a, "trabalho")?)?; if txt(&f, "tipo") == "acao" { bail!("use acao_chamar para uma ação") } if f["ativo"] != true { bail!("'{}' está desativado", txt(&f, "nome")) } if f["manual"] != true { bail!("'{}' não aceita ser executado à mão", txt(&f, "nome")) } let d = b.def(txt(&f, "tabela"))?; let ids: Vec<&str> = lista(a, "registros").iter().filter_map(Value::as_str).collect(); if ids.is_empty() { bail!("informe os registros") }
    let mut l = vec![]; b.tudo(|b| { for i in &ids { b.ler(&d, i)?; if let Some(n) = comeca(b, &f, &d, i, None)? { l.push(n) } } Ok(()) })?; Ok(json!({"registros": ids.len(), "sessoes": l}))
}
pub fn acao_chamar(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let f = acha(&b, s(a, "acao")?)?; let al = if txt(a, "registro").is_empty() { None } else { let d = b.def(txt(&f, "tabela"))?; Some((d, txt(a, "registro").to_owned())) }; let r = chama(&b, c.headless, &f, al, if a["entradas"].is_object() { &a["entradas"] } else { &Value::Null })?; b.avisa(); Ok(json!({"saidas": r})) }
pub fn trabalho_sessoes(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; acorda(c); let um = a["id"].as_i64(); let mut w = vec!["1 = 1"]; let mut p: Vec<S> = vec![]; for (k, q) in [("trabalho", "trabalho = ?"), ("tabela", "tabela = ?"), ("registro", "registro = ?"), ("estado", "estado = ?")] { if !txt(a, k).is_empty() { w.push(q); p.push(S::Text(if k == "trabalho" { txt(&acha(&b, txt(a, k))?, "id").to_owned() } else { txt(a, k).to_owned() })) } } if let Some(i) = um { w.push("id = ?"); p.push(S::Integer(i)) }
    let mut q = b.c.prepare(&format!("SELECT id, trabalho, nome, tabela, registro, estado, motivo, mensagem, inicio, fim, acorda, dados FROM _sessoes WHERE {} ORDER BY id DESC LIMIT {}", w.join(" AND "), a["n"].as_i64().unwrap_or(200).clamp(1, 1000)))?; let l: Vec<Value> = q.query_map(rusqlite::params_from_iter(p), |r| { let g = |i| r.get::<_, Option<String>>(i); let st: Value = g(11)?.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default(); let mut x = json!({"id": r.get::<_, i64>(0)?, "trabalho": g(1)?, "nome": g(2)?, "tabela": g(3)?, "registro": g(4)?, "estado": g(5)?, "motivo": g(6)?, "mensagem": g(7)?, "inicio": g(8)?, "fim": g(9)?, "acorda": g(10)?}); if um.is_some() { x["passos"] = st["log"].clone(); x["pilha"] = st["pilha"].clone() } Ok(x) })?.collect::<rusqlite::Result<_>>()?;
    let mut nomes = std::collections::HashMap::<String, Vec<String>>::new(); for x in &l { nomes.entry(txt(x, "tabela").into()).or_default().push(txt(x, "registro").into()) } let mut l = l; for (t, i) in nomes { if let Ok(d) = b.def(&t) { let m = b.rotulos(&d, &i)?; for x in l.iter_mut().filter(|x| txt(x, "tabela") == t) { let n = m.get(txt(x, "registro")).cloned().unwrap_or_else(|| "(removido)".into()); x["registro_nome"] = json!(n) } } } Ok(json!({"sessoes": l}))
}
pub fn trabalho_sessao(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let id = a["id"].as_i64().ok_or_else(|| anyhow!("informe o id da execução"))?; let (e, m, st): (String, Option<String>, String) = b.c.query_row("SELECT estado, motivo, dados FROM _sessoes WHERE id = ?", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).optional()?.ok_or_else(|| anyhow!("execução não encontrada"))?; let fim = matches!(&*e, "concluido" | "cancelado" | "falhou");
    let muda = |e: &str, mo: &str, ac: Option<String>, f: Option<String>| b.c.execute("UPDATE _sessoes SET estado = ?, motivo = ?, acorda = ?, fim = ? WHERE id = ?", params![e, mo, ac, f, id]);
    match s(a, "faz")? { "excluir" => { if !fim { bail!("cancele antes de excluir") } b.c.execute("DELETE FROM _sessoes WHERE id = ?", [id])?; } "cancelar" => { if fim { bail!("a execução já terminou") } muda("cancelado", "pela_pessoa", None, Some(agora()))?; } "pausar" => { if !matches!(&*e, "pronto" | "aguardando") { bail!("só dá para pausar o que está na fila ou esperando") } muda("aguardando", "pausado", None, None)?; }
        "retomar" => { if !(e == "suspenso" || m.as_deref() == Some("pausado") || e == "rodando") { bail!("a execução não está parada") } let mut st: Value = serde_json::from_str(&st)?; st["retomado"] = json!(agora()); b.c.execute("UPDATE _sessoes SET dados = ?, mensagem = '' WHERE id = ?", params![st.to_string(), id])?; muda("pronto", "", None, None)?; b.pend.borrow_mut().fila = true; } x => bail!("faz é cancelar, pausar, retomar ou excluir, não '{x}'") } b.avisa(); Ok(json!({"ok": true}))
}
