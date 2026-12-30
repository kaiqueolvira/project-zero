//! Regras de negócio: árvore de condições e ações, a mesma na tela (rascunho) e na gravação.
use super::banco::{coluna, lista, passa, sql_v, Bd, Def};
use crate::{fx, txt};
use anyhow::{anyhow, bail, Context, Result};
use rusqlite::types::Value as S;
use serde_json::{json, Map, Value};
use std::collections::HashSet;

#[derive(Default)]
pub struct Regras { pub ocultas: HashSet<String>, pub mostradas: HashSet<String>, pub obrigatorias: HashSet<String>, pub livres: HashSet<String>, pub bloqueadas: HashSet<String>, pub valores: Vec<(String, Value)>, pub erros: Vec<Value>, pub dicas: Vec<Value> }
const ACOES: [&str; 12] = ["mostrar", "ocultar", "obrigar", "liberar", "bloquear", "desbloquear", "definir", "padrao", "limpar", "erro", "recomendar", "se"];

fn livre(c: &Value) -> bool { !matches!(txt(c, "tipo"), "arquivo" | "imagem" | "formula" | "acumulada" | "pesquisa") }
/// No tipo da coluna: assim uma regra enxerga como número o que a anterior definiu como texto.
fn tipado(bd: &Bd, c: &Value, v: &Value) -> Result<Value> { if !livre(c) { return Ok(v.clone()) } Ok(match (txt(c, "tipo"), bd.converte(c, v)?) { ("logico", S::Integer(i)) => json!(i != 0), ("multipla", S::Text(s)) => serde_json::from_str(&s)?, (_, s) => sql_v(s) }) }
/// Colunas citadas num filtro ou numa árvore de regra.
pub fn citadas(v: &Value, o: &mut HashSet<String>) {
    match v { Value::Array(l) => l.iter().for_each(|x| citadas(x, o)), Value::Object(m) => {
        for (k, x) in m { match (k.as_str(), x.as_str()) { ("coluna", Some(n)) if !n.is_empty() => { o.insert(n.into()); } ("valor", Some(n)) if txt(v, "tipo_valor") == "coluna" => { o.insert(n.into()); } ("valor", Some(f)) if f.starts_with('=') => { let mut l = vec![]; if let Ok(a) = fx::ler(&f[1..]) { fx::nomes(&a, &mut l) } o.extend(l) } _ => citadas(x, o) } }
    } _ => {} }
}
/// `form`: None na gravação sem tela (só o escopo da tabela); Some(id) num formulário.
fn vale(d: &Def, g: &Value, form: Option<&str>) -> bool {
    let e = txt(g, "escopo"); let Some(f) = form else { return matches!(e, "" | "tabela") }; if let Some(x) = e.strip_prefix("formulario:") { if x != f { return false } }
    // coluna fora do formulário: a regra não roda ali (a da tabela ainda vale ao gravar)
    let Some(fm) = lista(d, "formularios").iter().find(|x| txt(x, "id") == f) else { return true }; let mut tem = HashSet::new(); citadas(&fm["abas"], &mut tem); for a in lista(fm, "abas") { for s in lista(a, "secoes") { for c in lista(s, "campos") { tem.insert(txt(c, "nome").to_owned()); } } } for k in ["cabecalho"] { for c in lista(fm, k) { tem.insert(c.as_str().unwrap_or(txt(c, "nome")).to_owned()); } }
    let mut c = HashSet::new(); citadas(g, &mut c); c.iter().all(|n| coluna(d, n).map_or(true, |k| tem.contains(txt(k, "nome"))))
}
struct Vez<'a> { bd: &'a Bd, d: &'a Def, r: &'a Map<String, Value>, reg: Value, o: Regras }
impl Vez<'_> {
    fn valor(&self, a: &Value) -> Result<Value> {
        if txt(a, "tipo_valor") == "coluna" { return Ok(self.reg[txt(coluna(self.d, txt(a, "valor"))?, "nome")].clone()) }
        let Some(f) = txt(a, "valor").strip_prefix('=') else { return Ok(a["valor"].clone()) };
        let mut m = self.reg.as_object().cloned().unwrap_or_default(); for (k, v) in self.r { m.entry(k.clone()).or_insert_with(|| v.clone()); } for c in lista(self.d, "colunas") { m.entry(txt(c, "nome")).or_insert(Value::Null); }
        let x = self.bd.reg_fx(self.d, &m, None); Ok(fx::com_prazo(3, || fx::avaliar(f, &mut fx::Campos(&x)))?.js())
    }
    fn se(&mut self, g: &Value) -> Result<()> { let ok = passa(self.d, &self.reg, &json!({"juncao": g["juncao"], "condicoes": g["condicoes"]}))?; for a in lista(g, if ok { "entao" } else { "senao" }) { self.acao(a)? } Ok(()) }
    fn acao(&mut self, a: &Value) -> Result<()> {
        let n = if txt(a, "coluna").is_empty() { String::new() } else { txt(coluna(self.d, txt(a, "coluna"))?, "nome").to_owned() };
        match txt(a, "acao") {
            "se" => self.se(a)?,
            "ocultar" => { self.o.mostradas.remove(&n); self.o.ocultas.insert(n); } "mostrar" => { self.o.ocultas.remove(&n); self.o.mostradas.insert(n); } "obrigar" => { self.o.livres.remove(&n); self.o.obrigatorias.insert(n); } "liberar" => { self.o.obrigatorias.remove(&n); self.o.livres.insert(n); } "bloquear" => { self.o.bloqueadas.insert(n); } "desbloquear" => { self.o.bloqueadas.remove(&n); }
            x @ ("definir" | "padrao" | "limpar") => { if x == "padrao" && !matches!(&self.reg[&n], Value::Null) && self.reg[&n] != "" { return Ok(()) } let v = if x == "limpar" { Value::Null } else { let v = self.valor(a)?; tipado(self.bd, coluna(self.d, &n)?, &v)? }; self.reg[&n] = v.clone(); self.o.valores.push((n, v)) }
            "erro" => self.o.erros.push(json!({"coluna": n, "mensagem": if txt(a, "mensagem").is_empty() { "o registro não atende a uma regra" } else { txt(a, "mensagem") }})),
            "recomendar" => { let it = lista(a, "itens"); let it: Vec<Value> = if it.is_empty() { vec![a.clone()] } else { it.to_vec() }; let mut l = vec![]; for i in it.iter().filter(|i| !i["valor"].is_null() && i["valor"] != "") { let c = if txt(i, "coluna").is_empty() { n.clone() } else { txt(coluna(self.d, txt(i, "coluna"))?, "nome").to_owned() }; let v = self.valor(i)?; l.push(json!({"coluna": c, "valor": tipado(self.bd, coluna(self.d, &c)?, &v)?})) }
                // já aceita: some da tela
                if !l.is_empty() && l.iter().all(|i| self.reg[txt(i, "coluna")] == i["valor"]) { return Ok(()) } self.o.dicas.push(json!({"coluna": n, "mensagem": a["mensagem"], "detalhes": a["detalhes"], "valor": l.first().map(|i| i["valor"].clone()), "itens": l})) }
            x => bail!("ação de regra desconhecida: {x}"),
        }
        Ok(())
    }
}
pub fn regras(bd: &Bd, d: &Def, r: &Map<String, Value>, form: Option<&str>) -> Result<Regras> {
    let mut reg = Value::Object(r.clone()); for (k, v) in r { if let Ok(c) = coluna(d, k) { let n = txt(c, "nome").to_owned(); if livre(c) { if let Ok(x) = tipado(bd, c, v) { reg[&n] = x } } } }
    let mut z = Vez { bd, d, r, reg, o: Regras::default() };
    for g in lista(d, "regras").iter().filter(|g| g["ativa"].as_bool() != Some(false) && vale(d, g, form)) { z.se(g).with_context(|| format!("regra '{}'", txt(g, "nome")))? }
    super::textos::traduz_regras(bd, d, &mut z.o)?; Ok(z.o)
}
/// Todos os problemas, cada um com o caminho do nó ("" é a primeira condição; "entao.0.senao.1" etc.).
pub fn valida(bd: &Bd, d: &Def, g: &Value) -> Vec<Value> {
    fn no(bd: &Bd, d: &Def, g: &Value, cam: &str, fundo: usize, l: &mut Vec<Value>) {
        let mut p = |c: &str, m: String| l.push(json!({"caminho": c, "mensagem": m})); if fundo > 10 { return p(cam, "condições encadeadas demais (o limite é 10)".into()) }
        let mut q = HashSet::new(); citadas(&g["condicoes"], &mut q); for n in &q { if let Err(e) = coluna(d, n) { p(cam, format!("{e:#}")) } } if q.iter().all(|n| coluna(d, n).is_ok()) { if let Err(e) = passa(d, &json!({}), &json!({"juncao": g["juncao"], "condicoes": g["condicoes"]})) { p(cam, format!("{e:#}")) } }
        if fundo > 0 && lista(g, "condicoes").is_empty() { p(cam, "a condição está vazia".into()) }
        if lista(g, "entao").is_empty() && lista(g, "senao").is_empty() { p(cam, if fundo == 0 { "a regra precisa de ao menos uma ação" } else { "a condição não leva a nenhuma ação" }.into()) }
        for k in ["entao", "senao"] { let t = lista(g, k); for (i, a) in t.iter().enumerate() {
            let c = if cam.is_empty() { format!("{k}.{i}") } else { format!("{cam}.{k}.{i}") }; let ac = txt(a, "acao"); let mut p = |m: String| l.push(json!({"caminho": c, "mensagem": m}));
            if !ACOES.contains(&ac) { p(format!("ação desconhecida: {ac}")); continue } if ac == "se" { if i + 1 < t.len() { p("nada pode vir depois de uma condição: ponha as ações no ramo dela".into()) } no(bd, d, a, &c, fundo + 1, l); continue }
            if txt(a, "coluna").is_empty() { if ac != "erro" { p("falta escolher a coluna".into()) } } else { match coluna(d, txt(a, "coluna")) { Err(e) => p(format!("{e:#}")), Ok(k) => if matches!(ac, "definir" | "padrao" | "limpar") && matches!(txt(k, "tipo"), "formula" | "acumulada" | "autonumeracao") { p(format!("'{}' é calculada: não dá para definir o valor", txt(k, "rotulo"))) } } }
            if matches!(ac, "erro" | "recomendar") && txt(a, "mensagem").trim().is_empty() { p("falta a mensagem".into()) }
            let vs: Vec<&Value> = match ac { "definir" | "padrao" => vec![a], "recomendar" => lista(a, "itens").iter().chain((!a["valor"].is_null()).then_some(a)).collect(), _ => vec![] };
            for v in vs { let r = (|| -> Result<()> { let k = coluna(d, if txt(v, "coluna").is_empty() { txt(a, "coluna") } else { txt(v, "coluna") })?; if txt(v, "tipo_valor") == "coluna" { coluna(d, txt(v, "valor"))?; return Ok(()) } if let Some(f) = txt(v, "valor").strip_prefix('=') { let f = fx::ler(f)?; let mut n = vec![]; fx::nomes(&f, &mut n); return Ok(()) } if v["valor"].is_null() || v["valor"] == "" { return Err(anyhow!("falta o valor")) } tipado(bd, k, &v["valor"]).map(|_| ()) })(); if let Err(e) = r { p(format!("{e:#}")) } }
        } }
    }
    let mut l = vec![]; no(bd, d, g, "", 0, &mut l); let e = txt(g, "escopo"); if let Some(f) = e.strip_prefix("formulario:") { if !lista(d, "formularios").iter().any(|x| txt(x, "id") == f) { l.push(json!({"caminho": "", "mensagem": "o formulário desta regra não existe mais"})) } } else if !matches!(e, "" | "tabela" | "formularios") { l.push(json!({"caminho": "", "mensagem": format!("escopo desconhecido: {e}")})) } l
}
