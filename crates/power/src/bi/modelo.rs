//! Modelo em memória: consultas, tabelas codificadas por dicionário, relacionamentos e medidas. Montado do documento e guardado em cache.
use super::{dax, tabela::{self as tb, Tab, V}};
use crate::{lang::{parse, Ast, Lang}, txt};
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};
use std::{collections::HashMap, hash::{Hash, Hasher}, path::Path, sync::{Arc, Mutex, OnceLock}};

/// Coluna codificada: `dict[0]` é sempre o branco; a última posição de `cod` é a linha em branco virtual.
#[derive(Debug, Clone)]
pub struct Coluna {
    pub nome: String, pub tipo: String, pub dict: Vec<V>, pub cod: Vec<u32>,
    pub formato: String, pub oculta: bool, pub calc: bool,
    /// Parte automática de uma coluna de data ("Data.Ano").
    pub auto_de: Option<usize>, pub ordem: Option<usize>, pub agregacao: String, pub categoria: String,
    post: OnceLock<Vec<Vec<u32>>>,
}
impl Coluna {
    pub fn de(nome: &str, tipo: &str, vals: impl Iterator<Item = V>) -> Coluna {
        let (mut dict, mut cod, mut ix) = (vec![V::Null], vec![], HashMap::from([(V::Null, 0u32)]));
        for v in vals { let v = if matches!(v, V::Err(_)) { V::Null } else { v }; let c = *ix.entry(v.clone()).or_insert_with(|| { dict.push(v); dict.len() as u32 - 1 }); cod.push(c) }
        cod.push(0);
        Coluna { nome: nome.into(), tipo: tipo.into(), dict, cod, formato: String::new(), oculta: false, calc: false, auto_de: None, ordem: None, agregacao: String::new(), categoria: String::new(), post: OnceLock::new() }
    }
    pub fn v(&self, r: usize) -> &V { &self.dict[self.cod[r] as usize] }
    /// Linhas de cada código.
    pub fn post(&self) -> &[Vec<u32>] { self.post.get_or_init(|| { let mut p = vec![vec![]; self.dict.len()]; for (r, c) in self.cod.iter().enumerate() { p[*c as usize].push(r as u32) } p }) }
    pub fn numerica(&self) -> bool { matches!(&*self.tipo, "inteiro" | "decimal" | "moeda" | "percentual") }
    pub fn e_data(&self) -> bool { matches!(&*self.tipo, "data" | "datahora") }
}
#[derive(Debug, Clone)]
pub struct Tabela { pub nome: String, pub cols: Vec<Coluna>, pub n: usize, pub branco: bool, pub oculta: bool, pub calc: bool, /** Parâmetro de campo: nome, referência e ordem. */ pub param: bool, /** Coluna que marca a tabela como de datas. */ pub datas: Option<usize> }
impl Tabela {
    fn de(nome: &str, t: &Tab) -> Tabela {
        // Tabelas, listas e binários não entram no modelo; hora, duração e fuso entram como o original faz.
        let fora = |tp: &str| matches!(tp, "tabela" | "lista" | "registro" | "funcao" | "binario" | "tipo"); let ajuste = |tp: &str| matches!(tp, "hora" | "duracao" | "datahorafuso");
        let t = &if t.tipos.iter().any(|x| fora(x) || ajuste(x)) { let k: Vec<usize> = (0..t.cols.len()).filter(|&i| !fora(&t.tipos[i])).collect(); Tab { cols: k.iter().map(|&i| t.cols[i].clone()).collect(), tipos: k.iter().map(|&i| match &*t.tipos[i] { "duracao" => "decimal".into(), "hora" | "datahorafuso" => "datahora".into(), x => x.to_owned() }).collect(), rows: t.rows.iter().map(|r| k.iter().map(|&i| if ajuste(&t.tipos[i]) { tb::exotico(&r[i], &t.tipos[i]) } else { r[i].clone() }).collect()).collect(), forma: t.forma.clone() } } else { t.clone() };
        let cols = t.cols.iter().zip(&t.tipos).enumerate().map(|(c, (n, tp))| Coluna::de(n, if tp == "qualquer" { tb::tipo_de(&t.rows.iter().map(|r| r[c].clone()).collect::<Vec<_>>()) } else { tp }, t.rows.iter().map(|r| r[c].clone()))).collect();
        Tabela { nome: nome.into(), cols, n: t.rows.len(), branco: false, oculta: false, calc: false, param: false, datas: None }
    }
    pub fn col(&self, n: &str) -> Option<usize> { self.cols.iter().position(|c| igual(&c.nome, n)) }
    pub fn total(&self) -> usize { self.n + self.branco as usize }
}
pub fn igual(a: &str, b: &str) -> bool { a == b || a.to_lowercase() == b.to_lowercase() }
#[derive(Debug, Clone)]
pub struct Rel {
    pub id: String, pub de: (usize, usize), pub para: (usize, usize), pub ativa: bool, pub ambas: bool, /** Segurança por linha passa nos dois sentidos. */ pub seg: bool, pub card: String,
    /// código do lado "de" -> código do lado "para" (None: sem par)
    pub mapa: Vec<Option<u32>>, pub volta: Vec<Option<u32>>,
}
impl Rel { pub fn nn(&self) -> bool { self.card == "*:*" } }
#[derive(Debug, Clone)]
pub struct Medida { pub formato_dax: Option<Ast>, pub detalhe: Option<Ast>, pub extra: Value, pub tabela: String, pub nome: String, pub formula: String, pub ast: std::result::Result<Ast, String>, pub formato: String, pub oculta: bool }
#[derive(Debug, Default, Clone)]
pub struct Modelo { pub tabs: Vec<Tabela>, pub rels: Vec<Rel>, pub meds: Vec<Medida>, pub funcs: Vec<dax::Funcao>, pub grupos: Vec<dax::Grupo>, pub erros: Vec<Value>, /** O que as funções INFO contam e não está nas tabelas: papéis, pastas, descrições, origem de cada consulta. */ pub meta: Arc<Value> }

impl Default for Medida { fn default() -> Medida { Medida { formato_dax: None, detalhe: None, extra: Value::Null, tabela: String::new(), nome: String::new(), formula: String::new(), ast: Ok(Ast::Id("BLANK".into())), formato: String::new(), oculta: false } } }
impl Modelo {
    pub fn poe_tabela(&mut self, n: &str, t: &Tab) { self.tabs.retain(|x| !igual(&x.nome, n)); let mut t = Tabela::de(n, t); t.calc = true; self.tabs.push(t); let k = self.tabs.len() - 1; self.datas(k) }
    pub fn poe_coluna(&mut self, t: usize, n: &str, v: Vec<V>) { let mut c = Coluna::de(n, tb::tipo_de(&v), v.into_iter()); c.calc = true; if let Some(i) = self.tabs[t].col(n) { self.tabs[t].cols[i] = c } else { self.tabs[t].cols.push(c) } self.datas(t) }
    pub fn tab(&self, n: &str) -> Option<usize> { self.tabs.iter().position(|t| igual(&t.nome, n)) }
    pub fn med(&self, n: &str) -> Option<usize> { self.meds.iter().position(|m| igual(&m.nome, n)) }
    pub fn campo(&self, t: &str, c: &str) -> Result<(usize, usize)> {
        let i = self.tab(t).ok_or_else(|| anyhow!("tabela não encontrada: {t}"))?;
        Ok((i, self.tabs[i].col(c).ok_or_else(|| anyhow!("coluna não encontrada: {t}[{c}]"))?))
    }
    /// Acrescenta Ano/Trimestre/Mês/Dia a cada coluna de data, como a hierarquia automática.
    fn datas(&mut self, t: usize) {
        let ds: Vec<usize> = (0..self.tabs[t].cols.len()).filter(|&c| self.tabs[t].cols[c].e_data() && self.tabs[t].cols[c].auto_de.is_none()).collect();
        for c in ds {
            let pai = self.tabs[t].cols[c].clone();
            if self.tabs[t].cols.iter().any(|x| x.auto_de == Some(c)) { continue }
            let mut novo = |suf: &str, tipo: &str, f: &dyn Fn(&V) -> V| -> usize {
                let vals: Vec<V> = pai.dict.iter().map(f).collect();
                let mut k = Coluna::de(&format!("{}.{suf}", pai.nome), tipo, pai.cod[..pai.cod.len() - 1].iter().map(|&i| vals[i as usize].clone()));
                k.auto_de = Some(c); k.agregacao = "nenhuma".into(); k.formato = if tipo == "inteiro" { "0".into() } else { String::new() };
                self.tabs[t].cols.push(k); self.tabs[t].cols.len() - 1
            };
            let p = |x: &str, v: &V| tb::parte_data(v, x).unwrap_or(V::Null);
            novo("Ano", "inteiro", &|v| p("ano", v));
            novo("Trimestre", "texto", &|v| match p("trimestre", v) { V::Num(n) => tb::st(format!("Trim {n}")), _ => V::Null });
            let m = novo("Mês", "texto", &|v| p("nome_mes", v));
            novo("Dia", "inteiro", &|v| p("dia", v));
            let o = novo("Nº do mês", "inteiro", &|v| p("mes", v));
            self.tabs[t].cols[m].ordem = Some(o); self.tabs[t].cols[o].oculta = true;
        }
    }
    /// Religa as tabelas depois da segurança; colunas negadas ainda servem de chave.
    fn ligar_nomes(&mut self, doc: &Value, nega: &[String]) -> Vec<(String, String)> {
        if nega.is_empty() { return self.ligar(doc) } let nomes: Vec<Vec<String>> = self.tabs.iter().map(|t| t.cols.iter().map(|c| c.nome.clone()).collect()).collect(); for c in self.tabs.iter_mut().flat_map(|t| &mut t.cols) { if let Some(x) = c.nome.strip_prefix('\0') { c.nome = x.to_owned() } } let e = self.ligar(doc); for (t, n) in self.tabs.iter_mut().zip(nomes) { for (c, n) in t.cols.iter_mut().zip(n) { c.nome = n } } e
    }
    fn ligar(&mut self, doc: &Value) -> Vec<(String, String)> {
        let mut er = vec![];
        self.rels.clear();
        for t in &mut self.tabs { t.branco = false }
        for r in doc["relacoes"].as_array().into_iter().flatten() {
            let f = || -> Result<Rel> {
                let (de, para) = (self.campo(txt(&r["de"], "tabela"), txt(&r["de"], "coluna"))?, self.campo(txt(&r["para"], "tabela"), txt(&r["para"], "coluna"))?);
                if de.0 == para.0 { bail!("a relação precisa de duas tabelas diferentes") }
                let (a, b) = (&self.tabs[de.0].cols[de.1], &self.tabs[para.0].cols[para.1]);
                let ch = |v: &V| match v { V::Str(s) => tb::st(s.to_lowercase()), V::Date(d) => V::Date(d.floor()), v => v.clone() };
                let ix: HashMap<V, u32> = b.dict.iter().enumerate().skip(1).map(|(i, v)| (ch(v), i as u32)).collect();
                let mapa: Vec<Option<u32>> = a.dict.iter().enumerate().map(|(i, v)| if i == 0 { None } else { ix.get(&ch(v)).copied() }).collect();
                let mut volta = vec![None; b.dict.len()];
                for (i, m) in mapa.iter().enumerate() { if let Some(m) = m { volta[*m as usize] = Some(i as u32) } }
                let card = match txt(r, "cardinalidade") { "" => "*:1", c => c }.to_owned();
                if card.ends_with(":1") && b.post().iter().skip(1).any(|p| p.len() > 1) { bail!("a coluna {}[{}] tem valores repetidos; o lado 1 precisa de valores únicos", self.tabs[para.0].nome, b.nome) }
                Ok(Rel { id: txt(r, "id").into(), de, para, ativa: r["ativa"].as_bool().unwrap_or(true), ambas: txt(r, "direcao") == "ambas" || card == "1:1", seg: r["seguranca"] == true, card, mapa, volta })
            };
            match f() { Ok(x) => self.rels.push(x), Err(e) => er.push((format!("relação {}[{}] → {}[{}]", txt(&r["de"], "tabela"), txt(&r["de"], "coluna"), txt(&r["para"], "tabela"), txt(&r["para"], "coluna")), format!("{e:#}"))) }
        }
        for r in &self.rels {
            if r.nn() { continue }
            let a = &self.tabs[r.de.0]; let c = &a.cols[r.de.1];
            if c.cod[..a.n].iter().any(|&k| r.mapa[k as usize].is_none()) { self.tabs[r.para.0].branco = true }
        }
        er
    }
    pub fn resumo(&self) -> Value {
        let ve = |n: &str| !n.starts_with('\0');
        json!({"tabelas": self.tabs.iter().enumerate().filter(|(_, t)| ve(&t.nome)).map(|(i, t)| json!({"nome": t.nome, "linhas": t.n, "oculta": t.oculta, "calculada": t.calc, "parametro_campo": t.param, "grupo_calculo": self.grupos.iter().any(|g| g.col.0 == i), "datas": t.datas.map(|c| t.cols[c].nome.clone()),
            "colunas": t.cols.iter().filter(|c| ve(&c.nome)).map(|c| json!({"nome": c.nome, "tipo": c.tipo, "formato": c.formato, "oculta": c.oculta, "calculada": c.calc, "distintos": c.dict.len() - 1, "agregacao": agregacao(c), "categoria": c.categoria, "parte_de": c.auto_de.map(|i| t.cols[i].nome.clone()), "ordenar_por": if c.auto_de.is_some() { None } else { c.ordem.map(|i| t.cols[i].nome.clone()) }})).collect::<Vec<_>>()})).collect::<Vec<_>>(),
            "medidas": self.meds.iter().map(|m| json!({"tabela": m.tabela, "nome": m.nome, "formula": m.formula, "formato": m.formato, "oculta": m.oculta, "erro": m.ast.as_ref().err(), "formato_dax": m.extra["formato_dax"], "descricao": m.extra["descricao"], "pasta": m.extra["pasta"], "categoria": m.extra["categoria"], "sinonimos": m.extra["sinonimos"], "detalhe": m.extra["detalhe"]})).collect::<Vec<_>>(),
            "funcoes": self.funcs.iter().map(|f| json!({"nome": f.nome, "formula": f.formula, "erro": f.f.as_ref().err(), "parametros": f.f.as_ref().map(|d| d.ps.iter().map(|p| p.nome.clone()).collect::<Vec<_>>()).unwrap_or_default()})).collect::<Vec<_>>(),
            "relacoes": self.rels.iter().filter(|r| ve(&self.tabs[r.de.0].nome) && ve(&self.tabs[r.para.0].nome)).map(|r| json!({"id": r.id, "de": {"tabela": self.tabs[r.de.0].nome, "coluna": self.tabs[r.de.0].cols[r.de.1].nome}, "para": {"tabela": self.tabs[r.para.0].nome, "coluna": self.tabs[r.para.0].cols[r.para.1].nome}, "ativa": r.ativa, "direcao": if r.ambas { "ambas" } else { "unica" }, "seguranca": r.seg, "cardinalidade": r.card})).collect::<Vec<_>>(),
            "erros": self.erros})
    }
}
pub fn agregacao(c: &Coluna) -> &str { if !c.agregacao.is_empty() { &c.agregacao } else if c.numerica() { "soma" } else { "contagem" } }

type Cache<T> = Mutex<Vec<(u64, Arc<T>)>>;
static CONSULTAS: Cache<Tab> = Mutex::new(vec![]);
static MODELOS: Cache<Modelo> = Mutex::new(vec![]);
fn guardado<T>(c: &Cache<T>, max: usize, k: u64, f: impl FnOnce() -> Result<T>) -> Result<Arc<T>> {
    let l = || c.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, v)) = l().iter().find(|(x, _)| *x == k) { return Ok(v.clone()) }
    let v = Arc::new(f()?);
    let mut g = l();
    if g.len() >= max { g.remove(0); }
    g.push((k, v.clone()));
    Ok(v)
}
fn hash(x: impl Hash) -> u64 { let mut h = std::collections::hash_map::DefaultHasher::new(); x.hash(&mut h); h.finish() }

pub fn consulta<'a>(doc: &'a Value, n: &str) -> Result<&'a Value> { doc["consultas"].as_array().into_iter().flatten().find(|q| igual(txt(q, "nome"), n)).ok_or_else(|| anyhow!("consulta não encontrada: {n}")) }
fn rev_dados(dir: &Path) -> String { dir.parent().map(|p| format!("{}{:?}", std::fs::read_to_string(p.join("dados").join(".rev")).unwrap_or_default(), std::fs::metadata(p.join("fluxos/ambiente.json")).and_then(|m| m.modified()).ok())).unwrap_or_default() }
/// Muda quando uma fonte lida pelo código pode ter mudado: atualizar e liberar arquivo.
static EPOCA: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub fn vira_epoca() { EPOCA.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
pub fn esquece() { CONSULTAS.lock().unwrap_or_else(|e| e.into_inner()).clear() }
/// Tudo que muda o resultado de uma consulta, incluindo as consultas de que ela depende.
/// Permissão e senha entram pela data do arquivo, porque a janela e o MCP são processos separados.
fn chave(doc: &Value, n: &str, ate: usize, dir: &Path, prof: usize) -> Result<u64> {
    if prof > 20 { bail!("as consultas se referenciam em círculo") }
    let q = consulta(doc, n)?;
    let et: Vec<&Value> = q["etapas"].as_array().into_iter().flatten().take(ate).collect();
    let mut s = format!("{}{}{:?}", dir.display(), q["fonte"], et);
    if txt(&q["fonte"], "tipo") == "dados" { match txt(&q["fonte"], "tabela").strip_prefix("tempo:") { Some(n) => s += &format!("{:?}", std::fs::metadata(dir.join("tempo").join(format!("{n}.jsonl"))).and_then(|m| m.modified()).ok()), None => s += &rev_dados(dir) } }
    if !doc["privacidade"].is_null() { s += &doc["privacidade"].to_string() }
    let citadas = super::passos::citadas(doc, q, ate); if !citadas.is_empty() { for n in &citadas { s += &format!("|{}", chave(doc, n, usize::MAX, dir, prof + 1)?) } }
    if super::passos::usa_m(doc, q, ate, 0) { s += &format!("|m{}", EPOCA.load(std::sync::atomic::Ordering::Relaxed)); for f in ["acessos_m.json", "credenciais.bin"] { s += &format!("{:?}", std::fs::metadata(dir.join(f)).and_then(|m| m.modified()).ok()) } if s.contains("CommonDataService") || s.contains("Dados.Tabela") { s += &rev_dados(dir) } if ["LocalNow", "UtcNow", "IsIn", "Random", "FixedLocal", "FixedUtc", "neste_", "ultimos_", "proximo", "anterior_", "acumulado_"].iter().any(|k| s.contains(k)) { s += &chrono::Local::now().format("%Y%m%d%H%M").to_string() } }
    if s.contains("ultimos_dias") || s.contains("idade") || s.contains("TODAY") || s.contains("NOW") { s += &chrono::Local::now().format("%Y%m%d%H").to_string() }
    Ok(hash(s))
}
pub fn fonte(f: &Value, dir: &Path) -> Result<Tab> {
    let ler = || -> Result<Vec<u8>> { std::fs::read(dir.join("fontes").join(so_core::safe_name(txt(f, "id"))?)).context("o arquivo de origem não está mais guardado") };
    Ok(match txt(f, "tipo") {
        "csv" => tb::csv(&ler()?, txt(f, "separador").bytes().next())?,
        "xlsx" => tb::xlsx(&ler()?, f["aba"].as_str())?.0,
        "json" => tb::de_json(&serde_json::from_slice(&ler()?).context("JSON inválido")?)?,
        "tabela" => tb::reler(&serde_json::from_slice(&ler()?)?)?,
        "dados" => super::de_dados(dir, txt(f, "tabela"))?,
        t => bail!("tipo de fonte desconhecido: {t}"),
    })
}
/// Resultado da consulta depois das primeiras `ate` etapas.
pub fn avaliar(doc: &Value, n: &str, ate: usize, dir: &Path) -> Result<Arc<Tab>> { avaliar_p(doc, n, ate, dir, 0) }
fn avaliar_p(doc: &Value, n: &str, ate: usize, dir: &Path, prof: usize) -> Result<Arc<Tab>> {
    let k = chave(doc, n, ate, dir, prof)?;
    guardado(&CONSULTAS, 48, k, || {
        let q = consulta(doc, n)?; if let Err(m) = super::editor::barreira(doc, q) { return Err(super::passos::Falha { razao: "Formula.Firewall".into(), msg: m, det: String::new(), etapa: ate, nome: String::new() }.into()) }
        if super::passos::usa_m(doc, q, ate, 0) { return super::passos::avaliar(doc, q, ate, dir) }
        let et: Vec<&Value> = q["etapas"].as_array().into_iter().flatten().take(ate).collect();
        let Some((u, ant)) = et.split_last() else { return if txt(&q["fonte"], "tipo") == "consulta" { Ok((*avaliar_p(doc, txt(&q["fonte"], "nome"), usize::MAX, dir, prof + 1)?).clone()) } else { fonte(&q["fonte"], dir) } };
        let t = (*avaliar_p(doc, n, ant.len(), dir, prof)?).clone();
        tb::etapa(t, u, &|o| Ok((*avaliar_p(doc, o, usize::MAX, dir, prof + 1)?).clone())).with_context(|| format!("etapa {} ({})", et.len(), txt(u, "tipo")))
    })
}
/// Modelo visto por uma pessoa: `como` = {papeis: [..], usuario}. Sem papéis, o modelo inteiro.
pub fn carregar_como(doc: &Value, dir: &Path, como: &Value) -> Result<Arc<Modelo>> {
    let u = txt(como, "usuario"); dax::finge((!u.is_empty()).then(|| u.to_owned())); let m = carregar(doc, dir)?; let ps: Vec<&str> = como["papeis"].as_array().into_iter().flatten().filter_map(Value::as_str).collect(); if ps.is_empty() { return Ok(m) }
    let k = hash((Arc::as_ptr(&m) as usize, doc["papeis"].to_string(), doc["relacoes"].to_string(), doc["config"].to_string(), como.to_string(), chrono::Local::now().format("%Y%m%d").to_string()));
    guardado(&VISTAS, 4, k, || Ok((m.clone(), restringe(doc, &m, &ps)?))).map(|x| x.1.clone())
}
#[allow(clippy::type_complexity)]
static VISTAS: Cache<(Arc<Modelo>, Arc<Modelo>)> = Mutex::new(vec![]);
/// Tira do modelo as linhas, colunas e tabelas que os papéis não mostram. Vários papéis se somam.
fn restringe(doc: &Value, m: &Modelo, ps: &[&str]) -> Result<Arc<Modelo>> {
    let mut linhas: Vec<Vec<bool>> = m.tabs.iter().map(|t| vec![false; t.n]).collect(); let (mut nega, mut prim): (Vec<String>, bool) = (vec![], true);
    for p in ps {
        let r = doc["papeis"].as_array().into_iter().flatten().find(|x| igual(txt(x, "nome"), p)).ok_or_else(|| anyhow!("papel não encontrado: {p}"))?; let mut mk = vec![];
        for (t, f) in r["tabelas"].as_object().into_iter().flatten() { let f = f.as_str().unwrap_or(""); if f.trim().is_empty() { continue } let i = m.tab(t).ok_or_else(|| anyhow!("papel {p}: tabela não encontrada: {t}"))?; mk.push((i, dax::passa(m, i, f).with_context(|| format!("papel {p}, tabela {t}"))?)) }
        for (t, v) in dax::visiveis(m, &mk).into_iter().enumerate() { for l in v { linhas[t][l as usize] = true } }
        let ob: Vec<String> = r["objetos"].as_object().into_iter().flatten().filter(|(_, v)| v.as_str() == Some("nenhum")).map(|(k, _)| k.to_lowercase()).collect(); if prim { nega = ob; prim = false } else { nega.retain(|x| ob.contains(x)) }
    }
    let mut n = m.clone();
    for (t, tab) in n.tabs.iter_mut().enumerate() {
        let k: Vec<usize> = (0..tab.n).filter(|&l| linhas[t][l]).collect(); tab.n = k.len(); let some = nega.contains(&tab.nome.to_lowercase());
        for c in &mut tab.cols { let prox = |x: &str| format!("{}[{}]", tab.nome, x).to_lowercase(); let fora = some || nega.contains(&prox(&c.nome)) || c.auto_de.is_some() && nega.iter().any(|x| x.ends_with(']') && prox(&c.nome).starts_with(&format!("{}.", &x[..x.len() - 1])));
            let mut o = Coluna::de(&c.nome, &c.tipo, k.iter().map(|&l| c.v(l).clone())); o.formato = c.formato.clone(); o.oculta = c.oculta; o.calc = c.calc; o.auto_de = c.auto_de; o.ordem = c.ordem; o.agregacao = c.agregacao.clone(); o.categoria = c.categoria.clone(); if fora { o.nome = format!("\0{}", o.nome); o.oculta = true } *c = o }
    }
    let er = n.ligar_nomes(doc, &nega); if !er.is_empty() && m.erros.is_empty() { bail!("{}", er.into_iter().map(|x| x.1).collect::<Vec<_>>().join("; ")) }
    for t in &mut n.tabs { if nega.contains(&t.nome.to_lowercase()) { t.nome = format!("\0{}", t.nome); t.oculta = true } }
    for i in 0..n.meds.len() { if n.meds[i].ast.is_ok() { if let Err(e) = dax::conferir(&n, i) { n.meds[i].ast = Err(format!("{e:#}")) } } }
    Ok(Arc::new(n))
}
pub fn carregar(doc: &Value, dir: &Path) -> Result<Arc<Modelo>> {
    let mut s = String::new();
    for q in doc["consultas"].as_array().into_iter().flatten() { s += &format!("{}{}{:?}|", txt(q, "nome"), q["carregar"], chave(doc, txt(q, "nome"), usize::MAX, dir, 0).ok()) }
    for k in ["medidas", "colunas", "tabelas", "relacoes", "config", "config_tabelas", "funcoes", "grupos_calculo", "medidas_implicitas", "papeis", "hierarquias", "perspectivas", "culturas", "cultura", "descricao"] { s += &doc[k].to_string() }
    if s.contains("TODAY") || s.contains("NOW") { s += &chrono::Local::now().format("%Y%m%d%H%M").to_string() }
    guardado(&MODELOS, 6, hash(s), || Ok(montar(doc, dir)))
}
fn meta(doc: &Value, dir: &Path) -> Value {
    let mut o = json!({"quando": tb::serial(chrono::Local::now().naive_local()), "pasta": dir.to_string_lossy()});
    for k in ["medidas", "colunas", "tabelas", "relacoes", "config", "config_tabelas", "funcoes", "grupos_calculo", "medidas_implicitas", "papeis", "hierarquias", "perspectivas", "culturas", "cultura", "descricao"] { if !doc[k].is_null() { o[k] = doc[k].clone() } }
    o["consultas"] = doc["consultas"].as_array().into_iter().flatten().map(|q| {
        // dados digitados podem ser enormes: aí o código fica de fora
        let f = &q["fonte"]; let grande = f["linhas"].as_array().is_some_and(|l| l.len() > 500); let codigo = if grande { String::new() } else { super::passos::codigo(doc, q, usize::MAX, dir, true).unwrap_or_default() };
        json!({"nome": q["nome"], "carregar": q["carregar"], "atualizar": q["atualizar"], "grupo": q["grupo"], "descricao": q["descricao"], "fonte": {"tipo": f["tipo"]}, "codigo": codigo, "arquivo": if txt(f, "arquivo").is_empty() { txt(f, "caminho") } else { txt(f, "arquivo") }, "origens": super::editor::fontes_de(q)})
    }).collect(); o
}
fn montar(doc: &Value, dir: &Path) -> Modelo {
    let mut m = Modelo { meta: Arc::new(meta(doc, dir)), ..Default::default() };
    let arr = |k: &str| doc[k].as_array().cloned().unwrap_or_default();
    let mut er: Vec<(String, String)> = vec![];
    for q in arr("consultas") {
        if q["carregar"].as_bool() == Some(false) { continue }
        match avaliar(doc, txt(&q, "nome"), usize::MAX, dir) { Ok(t) if t.forma == "funcao" => {} Ok(t) => m.tabs.push(Tabela::de(txt(&q, "nome"), &t)), Err(e) => er.push((format!("consulta {}", txt(&q, "nome")), format!("{e:#}"))) }
    }
    for t in 0..m.tabs.len() { m.datas(t) }
    for x in arr("funcoes") { m.funcs.push(dax::Funcao { nome: txt(&x, "nome").into(), formula: txt(&x, "formula").into(), f: crate::lang::funcao_dax(txt(&x, "formula")).map_err(|e| format!("{e:#}")) }) }
    for i in 0..m.funcs.len() { if let Err(e) = dax::confere_funcao(&m, i) { er.push((format!("função {}", m.funcs[i].nome), format!("{e:#}"))) } }
    let mut gs = arr("grupos_calculo"); gs.sort_by_key(|g| std::cmp::Reverse(g["precedencia"].as_i64().unwrap_or(0)));
    for g in gs {
        let mut t = Tab::new(vec![txt(&g, "coluna").into(), "Ordinal".into()]); t.tipos = vec!["texto".into(), "inteiro".into()];
        let item = |i: &Value| dax::Item { nome: txt(i, "nome").into(), ast: parse(txt(i, "formula"), Lang::Dax).map_err(|e| format!("{e:#}")), formato: Some(txt(i, "formato")).filter(|x| !x.trim().is_empty()).and_then(|x| parse(x, Lang::Dax).ok()) };
        let its: Vec<dax::Item> = g["itens"].as_array().into_iter().flatten().map(item).collect(); for (n, i) in its.iter().enumerate() { t.rows.push(vec![tb::st(i.nome.clone()), V::Num(n as f64)]) }
        let mut t = Tabela::de(txt(&g, "nome"), &t); t.calc = true; t.cols[0].ordem = Some(1); t.cols[1].oculta = true; t.cols[1].agregacao = "nenhuma".into(); m.tabs.push(t);
        let uma = |k: &str| (!txt(&g[k], "formula").trim().is_empty()).then(|| item(&g[k])); m.grupos.push(dax::Grupo { col: (m.tabs.len() - 1, 0), prec: g["precedencia"].as_i64().unwrap_or(0), itens: its, sem: uma("sem_selecao"), varias: uma("varias_selecoes") });
    }
    for x in arr("medidas") {
        let seg = |k: &str| Some(txt(&x, k)).filter(|x| !x.trim().is_empty()).and_then(|x| parse(x, Lang::Dax).ok());
        m.meds.push(Medida { formato_dax: seg("formato_dax"), detalhe: seg("detalhe"), extra: x.clone(), tabela: txt(&x, "tabela").into(), nome: txt(&x, "nome").into(), formula: txt(&x, "formula").into(), ast: parse(txt(&x, "formula"), Lang::Dax).map_err(|e| format!("{e:#}")), formato: txt(&x, "formato").into(), oculta: x["oculta"].as_bool().unwrap_or(false) });
    }
    // Colunas e tabelas calculadas podem depender umas das outras: repete até ninguém mais avançar.
    let mut pend: Vec<(bool, Value)> = arr("tabelas").into_iter().map(|x| (true, x)).chain(arr("colunas").into_iter().map(|x| (false, x))).collect();
    let mut rel_er = m.ligar(doc);
    let mut ult: Vec<(String, String)> = vec![];
    while !pend.is_empty() {
        let (antes, mut resta) = (pend.len(), vec![]);
        ult.clear();
        for (e_tab, x) in pend {
            let nome = txt(&x, "nome").to_owned();
            let r = if e_tab { dax::tabela(&m, txt(&x, "formula")).map(|t| { let mut t = Tabela::de(&nome, &t); t.calc = true; t.param = x["parametro_campo"] == true && t.cols.len() >= 3; if t.param { t.cols[0].ordem = Some(2); t.cols[1].oculta = true; t.cols[2].oculta = true } m.tabs.push(t); let k = m.tabs.len() - 1; m.datas(k) }) } else {
                m.tab(txt(&x, "tabela")).ok_or_else(|| anyhow!("tabela não encontrada: {}", txt(&x, "tabela"))).and_then(|t| dax::coluna_calculada(&m, t, txt(&x, "formula")).map(|v| { let mut c = Coluna::de(&nome, tb::tipo_de(&v), v.into_iter()); c.calc = true; m.tabs[t].cols.push(c); m.datas(t) }))
            };
            match r { Ok(()) => rel_er = m.ligar(doc), Err(e) => { ult.push((if e_tab { format!("tabela {nome}") } else { format!("coluna {}[{nome}]", txt(&x, "tabela")) }, format!("{e:#}"))); resta.push((e_tab, x)) } }
        }
        if resta.len() == antes { break }
        pend = resta;
        if pend.is_empty() { ult.clear() }
    }
    er.extend(ult); er.extend(rel_er);
    for t in &mut m.tabs {
        t.oculta = doc["config_tabelas"][&t.nome]["oculta"].as_bool().unwrap_or(false); t.datas = doc["config_tabelas"][&t.nome]["tabela_de_datas"].as_str().and_then(|c| t.col(c));
        for i in 0..t.cols.len() {
            let c = &doc["config"][&t.nome][&t.cols[i].nome];
            if c.is_null() { continue }
            let o = c["ordenar_por"].as_str().and_then(|n| t.col(n));
            let k = &mut t.cols[i];
            if let Some(f) = c["formato"].as_str() { k.formato = f.into() }
            if let Some(b) = c["oculta"].as_bool() { k.oculta = b }
            if let Some(a) = c["agregacao"].as_str() { k.agregacao = a.into() } if let Some(a) = c["categoria"].as_str() { k.categoria = a.into() }
            if o.is_some() { k.ordem = o }
        }
    }
    if doc["medidas_implicitas"] == false { for c in m.tabs.iter_mut().flat_map(|t| &mut t.cols) { c.agregacao = "nenhuma".into() } }
    for i in 0..m.meds.len() { if let Err(e) = dax::conferir(&m, i) { er.push((format!("medida {}", m.meds[i].nome), format!("{e:#}"))); m.meds[i].ast = Err(format!("{e:#}")) } }
    m.erros = er.into_iter().map(|(o, e)| json!({"onde": o, "erro": e})).collect();
    m
}
