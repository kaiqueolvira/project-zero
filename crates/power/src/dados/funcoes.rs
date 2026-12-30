//! Funções e plug-ins do app Dados escritos em fórmulas: funções que qualquer app chama, plug-ins que rodam quando um registro
//! é criado, alterado ou excluído (antes ou depois de gravar) e plug-ins acionados à mão.
use super::banco::{agora, coluna, lista, slug, Bd, Def};
use crate::{fx::{self, Esc, Ev, Host, NADA, X}, lang::Ast, novo_id, txt};
use anyhow::{anyhow, bail, Context, Result};
use rusqlite::params;
use serde_json::{json, Map, Value};
use so_core::{s, Ctx};
use std::{cell::RefCell, collections::HashMap, sync::Arc};

pub const TABELAS: &str = "CREATE TABLE IF NOT EXISTS _funcoes(id TEXT PRIMARY KEY, def TEXT NOT NULL); CREATE TABLE IF NOT EXISTS _funcoes_log(id INTEGER PRIMARY KEY AUTOINCREMENT, funcao TEXT, nome TEXT, quando TEXT, registro TEXT, erro TEXT);";
pub const ARGS: &[(&str, &str)] = &[("logico", "Sim/Não"), ("texto", "Texto"), ("flutuante", "Ponto flutuante"), ("decimal", "Decimal"), ("datahora", "Data e hora"), ("inteiro", "Inteiro")];
/// Chamadas dentro de chamadas antes de parar: função que chama a si mesma, plug-in que altera o que o dispara.
const FUNDO: usize = 8;
const LINHAS: u64 = 5000;
thread_local! { static PILHA: RefCell<Vec<String>> = const { RefCell::new(vec![]) }; }
struct Nivel; impl Nivel { fn entra(n: &str) -> Result<Nivel> { PILHA.with(|p| { let mut p = p.borrow_mut(); if p.len() >= FUNDO { bail!("'{n}' foi chamada em voltas ({} níveis); revise a fórmula", p.len()) } p.push(n.into()); Ok(Nivel) }) } } impl Drop for Nivel { fn drop(&mut self) { PILHA.with(|p| { p.borrow_mut().pop(); }) } }

fn todas(b: &Bd) -> Result<Vec<Value>> { let mut q = b.c.prepare("SELECT def FROM _funcoes ORDER BY rowid")?; let v = q.query_map([], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?; Ok(v.iter().filter_map(|s| serde_json::from_str(s).ok()).collect()) }
fn acha(b: &Bd, k: &str) -> Result<Value> { todas(b)?.into_iter().find(|x| txt(x, "id") == k || txt(x, "unico") == k || fx::igual(txt(x, "nome"), k)).ok_or_else(|| anyhow!("função não encontrada: {k}")) }
/// Valores de um registro de fórmula prontos para gravar: escolha pelo rótulo, pesquisa pelo id.
fn valores(d: &Def, r: &X) -> Result<Map<String, Value>> { let X::Rec(l) = r else { bail!("esperava um registro com as colunas a gravar") }; let mut m = Map::new(); for (k, x) in l.iter().filter(|(k, _)| !k.starts_with('_')) { let c = coluna(d, k)?; m.insert(txt(c, "nome").into(), da_coluna(c, x)); } Ok(m) }
fn da_coluna(c: &Value, x: &X) -> Value { match txt(c, "tipo") { "pesquisa" => match x.campo("_id") { Some(i) => i.js(), None => x.js() }, "multipla" => match x { X::Tab(l) => json!(l.iter().map(|r| r.campo("Value").unwrap_or(r).txt()).collect::<Vec<_>>()), x => x.js() }, _ => match x.campo("Value") { Some(v) => v.js(), None => x.js() } } }

struct H<'a> { b: &'a Bd, nomes: HashMap<String, X>, /** registro que ainda vai ser gravado (plug-in "antes") */ novo: Option<(Def, Map<String, Value>)>, mexeu: Vec<String>, tabs: Vec<String>, limite: Vec<String>, cache: HashMap<String, X>, fs: Option<Vec<Value>>, fora: Fora }
/// O que só um comando da barra faz: avisar, abrir e perguntar.
#[derive(Default)] struct Fora { vale: bool, efeitos: Vec<Value>, resp: std::collections::VecDeque<bool>, pergunta: Option<Value> }
impl H<'_> {
    fn def(&mut self, k: &str) -> Result<Option<Def>> { let Ok(d) = self.b.def(k) else { return Ok(None) }; let n = txt(&d, "nome").to_owned(); if !self.limite.is_empty() && !self.limite.contains(&n) { bail!("a tabela {} não está entre as referenciadas por esta função", txt(&d, "plural")) } if !self.tabs.contains(&n) { self.tabs.push(n) } Ok(Some(d)) }
    fn alvo(&mut self, a: &[Ast], f: &str) -> Result<Def> { match a.first() { Some(Ast::Id(k)) => self.def(k)?.ok_or_else(|| anyhow!("{f}: tabela não encontrada: {k}")), _ => bail!("{f}: o primeiro argumento é uma tabela") } }
    fn le(&self, d: &Def, id: &str) -> Result<X> { let l = self.b.tabela_fx(d, &json!({"ids": [id], "inativos": true, "n": 1}))?.linhas()?; l.first().cloned().ok_or_else(|| anyhow!("registro não encontrado")) }
    fn grava(&mut self, d: &Def, id: Option<&str>, m: &Map<String, Value>) -> Result<X> { let r = self.b.salvar(d, id, m, "funcao")?; self.cache.clear(); self.le(d, r["_id"].as_str().unwrap_or("")) }
}
impl Host for H<'_> {
    fn nome(&mut self, n: &str) -> Result<Option<X>> {
        if n == "NewRecord" { if let Some((d, m)) = &self.novo { let mut m = m.clone(); m.remove("_texto"); return Ok(Some(inteiro(self.b, d, &m))) } } if let Some(x) = self.nomes.get(n).or_else(|| self.nomes.iter().find(|(k, _)| fx::igual(k, n)).map(|x| x.1)) { return Ok(Some(x.clone())) }
        if n == "Environment" { let c = Ctx { dir: self.b.dir.parent().unwrap_or(&self.b.dir).join("fluxos"), headless: true }; let l = crate::fluxos::ambiente_todas(&c); let v: Vec<(&str, X)> = l.iter().map(|(k, v)| (k.as_str(), X::de(v, true))).collect(); return Ok(Some(fx::rec(vec![("Variables", fx::rec(v))]))) }
        let Some(d) = self.def(n)? else { return Ok(None) }; let k = txt(&d, "nome").to_owned(); if let Some(x) = self.cache.get(&k) { return Ok(Some(x.clone())) } let x = self.b.tabela_fx(&d, &json!({"n": LINHAS}))?; self.cache.insert(k, x.clone()); Ok(Some(x))
    }
    fn chama(&mut self, f: &str, a: &[Ast], e: &mut Vec<Esc>) -> Result<Option<X>> {
        macro_rules! ev { ($i:expr) => { Ev { h: self, esc: e }.ev(a.get($i).ok_or_else(|| anyhow!("{f}: faltou o argumento {}", $i + 1))?)? } }
        Ok(Some(match f {
            "Set" => { let x = ev!(1); match &a[0] { Ast::Id(k) => { self.nomes.insert(k.clone(), x.clone()); }
                Ast::Member(o, k) if matches!(&**o, Ast::Id(o) if o == "NewRecord") => { let Some((d, m)) = &mut self.novo else { bail!("Set(NewRecord…) só vale em plug-in que roda antes de gravar") }; let c = coluna(d, k)?; if matches!(txt(c, "tipo"), "formula" | "acumulada") { bail!("'{}' é calculada", txt(c, "rotulo")) } let n = txt(c, "nome").to_owned(); m.insert(n.clone(), da_coluna(c, &x)); if !self.mexeu.contains(&n) { self.mexeu.push(n) } }
                _ => bail!("Set: o primeiro argumento é uma variável ou uma coluna de NewRecord") } x }
            "Notify" if self.fora.vale => { let x = ev!(0).txt(); let nv = match a.get(1) { Some(Ast::Member(o, k)) if matches!(&**o, Ast::Id(o) if o == "NotificationType") => k.to_lowercase(), Some(_) => ev!(1).txt().to_lowercase(), None => "information".into() }; self.fora.efeitos.push(json!({"tipo": "aviso", "texto": x, "nivel": nv})); fx::b(true) }
            "Confirm" if self.fora.vale => { let m = ev!(0).txt(); let o = if a.len() > 1 { ev!(1) } else { NADA }; let g = |k: &str| o.campo(k).map(X::txt).unwrap_or_default(); match self.fora.resp.pop_front() { Some(r) => fx::b(r), None => { self.fora.pergunta = Some(json!({"texto": m, "titulo": g("Title"), "subtitulo": g("Subtitle"), "sim": g("ConfirmButton"), "nao": g("CancelButton")})); bail!("esperando a resposta") } } }
            "Navigate" if self.fora.vale => { let e = match a.first() { Some(Ast::Id(k)) if self.b.def(k).is_ok() => json!({"tipo": "tabela", "tabela": self.b.def(k)?["nome"]}), Some(Ast::Call(f, x)) if f == "Defaults" => json!({"tipo": "novo", "tabela": self.alvo(x, "Navigate")?["nome"]}), _ => { let id = ev!(0).campo("_id").map(X::txt).filter(|i| !i.is_empty()).ok_or_else(|| anyhow!("Navigate: mande uma tabela, um registro ou Defaults(Tabela)"))?; let d = self.b.defs()?.iter().find(|d| self.b.ler(d, &id).is_ok()).cloned().ok_or_else(|| anyhow!("Navigate: o registro não existe mais"))?; json!({"tipo": "abrir", "tabela": d["nome"], "id": id}) } }; self.fora.efeitos.push(e); fx::b(true) }
            "Defaults" => { self.alvo(a, f)?; fx::rec(vec![]) }
            "Collect" => { let d = self.alvo(a, f)?; let mut u = NADA; for i in 1..a.len() { for r in ev!(i).linhas()?.iter() { let m = valores(&d, r)?; u = self.grava(&d, None, &m)? } } u }
            "Patch" => { let d = self.alvo(a, f)?; let r = ev!(1); let id = r.campo("_id").map(X::txt).filter(|i| !i.is_empty()); let mut m = if id.is_none() { valores(&d, &r).unwrap_or_default() } else { Map::new() }; for i in 2..a.len() { m.extend(valores(&d, &ev!(i))?) } self.grava(&d, id.as_deref(), &m)? }
            "Remove" => { let d = self.alvo(a, f)?; let mut ids = vec![]; for i in 1..a.len() { for r in ev!(i).linhas()?.iter() { if let Some(x) = r.campo("_id") { ids.push(x.txt()) } } } if !ids.is_empty() { self.b.excluir(&d, &ids, "funcao")?; self.cache.clear() } NADA }
            "RemoveIf" => { let d = self.alvo(a, f)?; let l = ev!(0).linhas()?; let mut ids = vec![]; for r in l.iter() { let mut ok = true; for c in &a[1..] { ok &= Ev { h: self, esc: e }.linha(r, &None, |e| e.bool(c))? } if ok { if let Some(x) = r.campo("_id") { ids.push(x.txt()) } } } if !ids.is_empty() { self.b.excluir(&d, &ids, "funcao")?; self.cache.clear() } NADA }
            "Refresh" => { self.cache.clear(); NADA }
            "Error" => { let x = ev!(0); let m = x.campo("Message").map(X::txt).unwrap_or_else(|| x.txt()); bail!("{}", if m.is_empty() { "erro sem mensagem".into() } else { m }) }
            _ => { if self.fs.is_none() { self.fs = Some(todas(self.b)?) } let Some(d) = self.fs.iter().flatten().find(|x| x["tipo"] == "funcao" && x["ativa"] != false && (txt(x, "unico") == f || txt(x, "nome") == f)).cloned() else { return Ok(None) }; let es = lista(&d, "entradas"); if a.len() > es.len() { bail!("{f} aceita até {} argumento(s)", es.len()) } let mut m = Map::new(); for (i, k) in es.iter().enumerate().take(a.len()) { m.insert(txt(k, "nome").into(), ev!(i).js()); } saida(&d, &corre(self.b, &d, &m, None)?.0)? }
        }))
    }
}
/// O registro com todas as colunas: as que não vieram ficam em branco.
fn inteiro(b: &Bd, d: &Def, m: &Map<String, Value>) -> X { let mut m = m.clone(); for c in lista(d, "colunas") { m.entry(txt(c, "nome")).or_insert(Value::Null); } b.reg_fx(d, &m, None) }
/// Um valor no tipo declarado.
fn no_tipo(t: &str, n: &str, x: X) -> Result<X> { if matches!(&x, X::V(v) if v.vazio()) { return Ok(NADA) } (|| Ok::<X, anyhow::Error>(match t { "logico" => fx::b(x.bool()?), "texto" => fx::t(x.txt()), "flutuante" | "decimal" => fx::n(x.num()?), "inteiro" => { let v = x.num()?; if v.fract() != 0.0 { bail!("precisa ser um número inteiro") } fx::n(v) } "datahora" => X::V(crate::bi::tabela::V::Date(x.data()?)), _ => bail!("tipo desconhecido: {t}") }))().with_context(|| format!("'{n}'")) }
/// Resultado conforme as saídas: uma só pode vir direto; várias vêm num registro com esses nomes.
fn saida(d: &Value, x: &X) -> Result<X> { let l = lista(d, "saidas"); if l.is_empty() { return Ok(NADA) } if l.len() == 1 && !matches!(x, X::Rec(_)) { return no_tipo(txt(&l[0], "tipo"), txt(&l[0], "nome"), x.clone()) } let mut o = vec![]; for k in l { let n = txt(k, "nome"); let v = x.campo(n).cloned().ok_or_else(|| anyhow!("a fórmula não devolveu a saída '{n}'; termine com {{{n}: valor}}"))?; o.push((Arc::from(n), no_tipo(txt(k, "tipo"), n, v)?)) } if o.len() == 1 { return Ok(o.remove(0).1) } Ok(X::Rec(Arc::new(o))) }
struct Vez<'a> { d: &'a Def, novo: Option<&'a Map<String, Value>>, velho: Option<&'a Map<String, Value>>, antes: bool }
type Fim = (X, Vec<String>, Option<Map<String, Value>>, Vec<String>);
/// Roda a fórmula. Devolve o resultado, as tabelas usadas e, no "antes", o registro com as colunas mexidas.
fn corre(b: &Bd, f: &Value, ent: &Map<String, Value>, v: Option<Vez>) -> Result<Fim> {
    let _n = Nivel::entra(txt(f, "nome"))?; let mut nomes = HashMap::new(); for e in lista(f, "entradas") { let n = txt(e, "nome"); let x = ent.iter().find(|(k, _)| fx::igual(k, n)).map(|x| x.1.clone()).unwrap_or(Value::Null); if x.is_null() && e["obrigatorio"] == true { bail!("informe '{n}'") } nomes.insert(n.to_owned(), no_tipo(txt(e, "tipo"), n, X::de(&x, true))?); }
    let mut novo = None; if let Some(v) = &v { if let Some(m) = v.velho { nomes.insert("OldRecord".into(), inteiro(b, v.d, m)); } if let Some(m) = v.novo { if v.antes { novo = Some((v.d.clone(), m.clone())) } else { nomes.insert("NewRecord".into(), inteiro(b, v.d, m)); } } if let Some(m) = v.novo.or(v.velho) { nomes.insert("ThisRecord".into(), inteiro(b, v.d, m)); } }
    let limite: Vec<String> = lista(f, "tabelas").iter().filter_map(|t| t.as_str().map(str::to_owned)).chain(v.iter().map(|v| txt(v.d, "nome").to_owned())).collect(); let limite = if lista(f, "tabelas").is_empty() { vec![] } else { limite };
    let mut h = H { b, nomes, novo, mexeu: vec![], tabs: vec![], limite, cache: HashMap::new(), fs: None, fora: Fora::default() }; let a = fx::ler(txt(f, "formula"))?; let x = b.tudo(|_| fx::com_prazo(10, || Ev { h: &mut h, esc: &mut vec![] }.ev(&a)))?; let m = h.novo.take().map(|x| x.1); Ok((x, h.tabs, m, h.mexeu))
}
/// Fórmula de um comando da barra: Self.Selected.Item e Self.Selected.AllItems são os registros escolhidos.
/// Devolve o resultado, os efeitos na tela e, se parou num Confirm, a pergunta (aí nada fica gravado).
pub fn de_comando(b: &Bd, d: &Def, formula: &str, ids: &[String], resp: &[bool]) -> Result<(X, Vec<Value>, Option<Value>)> {
    let mut l = vec![]; for i in ids { l.push(inteiro(b, d, &b.ler(d, i)?)) } let um = l.first().cloned().unwrap_or(NADA); let sel = fx::rec(vec![("Item", um), ("AllItems", X::Tab(Arc::new(l)))]); let nomes = HashMap::from([("Self".to_owned(), fx::rec(vec![("Selected", sel)]))]);
    let mut h = H { b, nomes, novo: None, mexeu: vec![], tabs: vec![], limite: vec![], cache: HashMap::new(), fs: None, fora: Fora { vale: true, resp: resp.iter().copied().collect(), ..Fora::default() } }; let a = fx::ler(formula)?; let r = b.tudo(|_| fx::com_prazo(10, || Ev { h: &mut h, esc: &mut vec![] }.ev(&a))); if let Some(p) = h.fora.pergunta { return Ok((NADA, vec![], Some(p))) } Ok((r?, h.fora.efeitos, None))
}
fn plugins(b: &Bd, t: &str, quando: &str, momento: &str) -> Result<Vec<Value>> { Ok(todas(b)?.into_iter().filter(|f| f["tipo"] == "automatico" && f["ativa"] != false && f["tabela"] == t && f["quando"][quando] == true && txt(f, "momento") == momento).collect()) }
/// Uma fórmula de condição, se houver, decide se o plug-in roda.
fn vale(b: &Bd, f: &Value, v: &Vez) -> Result<bool> { if txt(f, "condicao").trim().is_empty() { return Ok(true) } let mut c = f.clone(); c["formula"] = f["condicao"].clone(); corre(b, &c, &Map::new(), Some(Vez { d: v.d, novo: v.novo, velho: v.velho, antes: false }))?.0.bool() }
fn erra(f: &Value, e: anyhow::Error) -> anyhow::Error { anyhow!("{e:#} (plug-in “{}”)", txt(f, "nome")) }
/// Antes de gravar: pode mudar colunas ou barrar com Error().
pub fn antes(b: &Bd, d: &Def, velho: Option<&Map<String, Value>>, novo: &mut Map<String, Value>, mexeu: &mut Vec<String>) -> Result<()> { for f in plugins(b, txt(d, "nome"), if velho.is_some() { "alterar" } else { "criar" }, "antes")? { let r = { let v = Vez { d, novo: Some(novo), velho, antes: true }; if !vale(b, &f, &v).map_err(|e| erra(&f, e))? { continue } corre(b, &f, &Map::new(), Some(v)).map_err(|e| erra(&f, e))? }; if let Some(m) = r.2 { for k in r.3 { if let Some(x) = m.get(&k) { novo.insert(k.clone(), x.clone()); } if !mexeu.contains(&k) { mexeu.push(k) } } } } Ok(()) }
/// Depois de gravar, na mesma transação: um erro aqui desfaz a gravação.
pub fn depois(b: &Bd, d: &Def, id: &str, velho: Option<&Map<String, Value>>) -> Result<()> { let fs = plugins(b, txt(d, "nome"), if velho.is_some() { "alterar" } else { "criar" }, "depois")?; if fs.is_empty() { return Ok(()) } for f in fs { let n = b.ler(d, id)?; let v = Vez { d, novo: Some(&n), velho, antes: false }; if vale(b, &f, &v).map_err(|e| erra(&f, e))? { corre(b, &f, &Map::new(), Some(v)).map_err(|e| erra(&f, e))?; } } Ok(()) }
pub fn ao_excluir(b: &Bd, d: &Def, r: &Map<String, Value>, momento: &str) -> Result<()> { for f in plugins(b, txt(d, "nome"), "excluir", momento)? { let v = Vez { d, novo: None, velho: Some(r), antes: false }; if vale(b, &f, &v).map_err(|e| erra(&f, e))? { corre(b, &f, &Map::new(), Some(v)).map_err(|e| erra(&f, e))?; } } Ok(()) }

// ---------- comandos ----------
fn confere(b: &Bd, x: &Value) -> Result<Value> {
    let mut x = x.clone(); let nome = txt(&x, "nome").trim().to_owned(); if nome.is_empty() { bail!("dê um nome") } x["nome"] = json!(nome); let tipo = txt(&x, "tipo").to_owned(); if !["funcao", "automatico", "instantaneo"].contains(&&*tipo) { bail!("o tipo é funcao, automatico ou instantaneo") }
    let un = slug(if txt(&x, "unico").is_empty() { &nome } else { txt(&x, "unico") }); if todas(b)?.iter().any(|y| y["id"] != x["id"] && (txt(y, "unico") == un || fx::igual(txt(y, "nome"), &nome))) { bail!("já existe uma função com esse nome") } x["unico"] = json!(un); if txt(&x, "formula").trim().is_empty() { bail!("escreva a fórmula") } fx::ler(txt(&x, "formula")).context("fórmula")?; if !txt(&x, "condicao").trim().is_empty() { fx::ler(txt(&x, "condicao")).context("condição")?; }
    for k in ["entradas", "saidas"] { if tipo == "automatico" { x[k] = json!([]); continue } let mut v: Vec<String> = vec![]; for e in lista(&x, k) { let n = txt(e, "nome").to_lowercase(); if n.is_empty() || !n.chars().all(|c| c.is_alphanumeric() || c == '_') || n.starts_with(|c: char| c.is_ascii_digit()) { bail!("o nome '{}' só pode ter letras, números e _", txt(e, "nome")) } if v.contains(&n) { bail!("'{n}' está repetido") } if !ARGS.iter().any(|a| a.0 == txt(e, "tipo")) { bail!("'{n}': tipo não aceito: {}", txt(e, "tipo")) } v.push(n) } if !x[k].is_array() { x[k] = json!([]) } }
    let mut ts = vec![]; for t in lista(&x, "tabelas") { ts.push(b.def(t.as_str().unwrap_or(""))?["nome"].clone()) } if ts.len() > 5 { bail!("uma função referencia até 5 tabelas") } x["tabelas"] = json!(ts);
    if tipo == "automatico" { x["tabela"] = b.def(txt(&x, "tabela")).context("tabela do plug-in")?["nome"].clone(); if !["criar", "alterar", "excluir"].iter().any(|k| x["quando"][*k] == true) { bail!("escolha quando o plug-in roda") } if !["antes", "depois"].contains(&txt(&x, "momento")) { x["momento"] = json!("depois") } } else if tipo == "instantaneo" && !txt(&x, "tabela").is_empty() { x["tabela"] = b.def(txt(&x, "tabela"))?["nome"].clone() } Ok(x)
}
pub fn listar(c: &Ctx, _: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let mut q = b.c.prepare("SELECT nome, quando, registro, erro FROM _funcoes_log ORDER BY id DESC LIMIT 50")?; let l = q.query_map([], |r| Ok(json!({"nome": r.get::<_, String>(0)?, "quando": r.get::<_, String>(1)?, "registro": r.get::<_, Option<String>>(2)?, "erro": r.get::<_, Option<String>>(3)?})))?.collect::<rusqlite::Result<Vec<_>>>()?; Ok(json!({"funcoes": todas(&b)?, "tipos": ARGS.iter().map(|a| json!([a.0, a.1])).collect::<Vec<_>>(), "execucoes": l})) }
pub fn salvar(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let mut x = if txt(a, "id").is_empty() { json!({"ativa": true, "tipo": "funcao"}) } else { acha(&b, txt(a, "id"))? }; for (k, v) in a.as_object().into_iter().flatten() { if k != "id" && !v.is_null() { x[k] = v.clone() } } let mut x = confere(&b, &x)?; if txt(&x, "id").is_empty() { x["id"] = json!(novo_id("f")) } b.c.execute("INSERT INTO _funcoes VALUES(?1, ?2) ON CONFLICT(id) DO UPDATE SET def = ?2", params![txt(&x, "id"), x.to_string()])?; b.avisa(); Ok(x) }
pub fn excluir(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let f = acha(&b, s(a, "id")?)?; let (n, u) = (txt(&f, "nome").to_owned(), txt(&f, "unico").to_owned()); if let Some(o) = todas(&b)?.iter().find(|o| o["id"] != f["id"] && fx::ler(txt(o, "formula")).is_ok_and(|a| { let mut l = vec![]; chamadas(&a, &mut l); l.iter().any(|k| *k == u || fx::igual(k, &n)) })) { bail!("'{n}' é usada por '{}'", txt(o, "nome")) } b.c.execute("DELETE FROM _funcoes WHERE id = ?", [txt(&f, "id")])?; b.avisa(); Ok(json!({"excluida": n})) }
fn chamadas(a: &Ast, o: &mut Vec<String>) { let mut l = |x: &[Ast]| for y in x { chamadas(y, o) }; match a { Ast::Call(f, x) => { l(x); o.push(f.clone()) } Ast::Member(x, _) | Ast::Un(_, x) => chamadas(x, o), Ast::Index(x, y) | Ast::Bin(_, x, y) => { chamadas(x, o); chamadas(y, o) } Ast::Rec(v) => for (_, x) in v { chamadas(x, o) }, Ast::List(v) | Ast::Chain(v) | Ast::Interp(v) => l(v), _ => {} } }
/// Roda uma função ou um plug-in instantâneo. `teste` desfaz tudo no fim.
pub fn executar(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let f = acha(&b, s(a, "funcao")?)?; let ent = a["entradas"].as_object().cloned().unwrap_or_default(); let teste = a["teste"] == true; if f["ativa"] == false && !teste { bail!("'{}' está desligada", txt(&f, "nome")) } let id = txt(a, "registro"); let d = if txt(&f, "tabela").is_empty() { None } else { Some(b.def(txt(&f, "tabela"))?) };
    let r = match &d { Some(d) if !id.is_empty() => Some(b.ler(d, id)?), Some(d) => bail!("escolha um registro de {}", txt(d, "plural")), None => None }; if teste { b.c.execute_batch("BEGIN IMMEDIATE")? }
    let velho = if f["tipo"] == "automatico" { r.as_ref() } else { None }; let v = d.as_ref().zip(r.as_ref()).map(|(d, m)| Vez { d, novo: Some(m), velho, antes: txt(&f, "momento") == "antes" }); let z = corre(&b, &f, &ent, v).and_then(|z| Ok((if f["tipo"] == "automatico" { z.0.clone() } else { saida(&f, &z.0)? }, z.1, z.2, z.3)));
    if teste { b.c.execute_batch("ROLLBACK")? } else { b.c.execute("INSERT INTO _funcoes_log(funcao, nome, quando, registro, erro) VALUES(?,?,?,?,?)", params![txt(&f, "id"), txt(&f, "nome"), agora(), id, z.as_ref().err().map(|e| format!("{e:#}"))])?; b.avisa() }
    let (x, ts, m, mx) = z?; let sd = lista(&f, "saidas"); let o = if sd.len() == 1 { json!({txt(&sd[0], "nome"): x.js()}) } else if sd.is_empty() { json!({}) } else { x.js() }; Ok(json!({"saidas": o, "resultado": x.js(), "tabelas": ts, "teste": teste, "mudaria": m.map(|m| mx.iter().map(|k| (k.clone(), m[k].clone())).collect::<Map<_, _>>())}))
}
