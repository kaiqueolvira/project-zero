//! Exibição do app Dados escrita como consulta FetchXML.
use super::banco::{coluna, lista, Bd, Def};
use crate::txt;
use anyhow::{bail, Result};
use serde_json::Value;
use std::collections::BTreeMap;

const OPS: &[(&str, &str)] = &[
    ("=", "eq"), ("<>", "ne"), (">", "gt"), (">=", "ge"), ("<", "lt"), ("<=", "le"), ("vazio", "null"), ("nao_vazio", "not-null"), ("em", "in"), ("nao_em", "not-in"), ("entre", "between"), ("nao_entre", "not-between"),
    ("comeca", "begins-with"), ("nao_comeca", "not-begin-with"), ("termina", "ends-with"), ("nao_termina", "not-end-with"), ("em_data", "on"), ("ate_data", "on-or-before"), ("desde_data", "on-or-after"),
    ("hoje", "today"), ("ontem", "yesterday"), ("amanha", "tomorrow"), ("esta_semana", "this-week"), ("semana_passada", "last-week"), ("proxima_semana", "next-week"), ("este_mes", "this-month"), ("mes_passado", "last-month"), ("proximo_mes", "next-month"), ("este_ano", "this-year"), ("ano_passado", "last-year"), ("proximo_ano", "next-year"),
    ("este_periodo_fiscal", "this-fiscal-period"), ("periodo_fiscal_passado", "last-fiscal-period"), ("proximo_periodo_fiscal", "next-fiscal-period"), ("este_ano_fiscal", "this-fiscal-year"), ("ano_fiscal_passado", "last-fiscal-year"), ("proximo_ano_fiscal", "next-fiscal-year"),
    ("ultimas_horas", "last-x-hours"), ("ultimos_dias", "last-x-days"), ("ultimas_semanas", "last-x-weeks"), ("ultimos_meses", "last-x-months"), ("ultimos_anos", "last-x-years"), ("ultimos_periodos_fiscais", "last-x-fiscal-periods"), ("ultimos_anos_fiscais", "last-x-fiscal-years"),
    ("proximas_horas", "next-x-hours"), ("proximos_dias", "next-x-days"), ("proximas_semanas", "next-x-weeks"), ("proximos_meses", "next-x-months"), ("proximos_anos", "next-x-years"), ("proximos_periodos_fiscais", "next-x-fiscal-periods"), ("proximos_anos_fiscais", "next-x-fiscal-years"),
    ("mais_de_minutos", "olderthan-x-minutes"), ("mais_de_horas", "olderthan-x-hours"), ("mais_de_dias", "olderthan-x-days"), ("mais_de_semanas", "olderthan-x-weeks"), ("mais_de_meses", "olderthan-x-months"), ("mais_de_anos", "olderthan-x-years"),
    ("ano_fiscal", "in-fiscal-year"), ("periodo_fiscal", "in-fiscal-period"), ("periodo_ano_fiscal", "in-fiscal-period-and-year"), ("ate_periodo_fiscal", "in-or-before-fiscal-period-and-year"), ("desde_periodo_fiscal", "in-or-after-fiscal-period-and-year"),
    ("abaixo", "under"), ("abaixo_ou_igual", "eq-or-under"), ("nao_abaixo", "not-under"), ("acima", "above"), ("acima_ou_igual", "eq-or-above"),
];
/// Operador daqui para um operador FetchXML.
pub fn local(o: &str) -> Option<&'static str> { OPS.iter().find(|x| x.1 == o).map(|x| x.0) }
fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }
fn valor(v: &Value) -> String { match v { Value::Null => String::new(), Value::String(s) => s.clone(), Value::Bool(b) => (*b as u8).to_string(), v => v.to_string() } }
fn campo(n: &str) -> String { match n { "_id" => "id".into(), "_criado" => "createdon".into(), "_modificado" => "modifiedon".into(), "_ativo" => "statecode".into(), n => n.into() } }

struct Gera<'a> { b: &'a Bd, d: &'a Def, ligas: BTreeMap<String, String>, n: usize }
impl Gera<'_> {
    /// Caminho por pesquisa vira junção externa; devolve ` entityname="…"` e o nome do atributo.
    fn liga(&mut self, c: &str) -> Result<(String, String)> {
        let Some((l, r)) = c.split_once('.') else { return Ok((String::new(), campo(c))) };
        if r.contains('.') { bail!("a consulta FetchXML só vai a uma tabela de distância: {c}") }
        let t = txt(coluna(self.d, l)?, "tabela").to_owned(); self.ligas.entry(l.into()).or_insert(t); Ok((format!(" entityname=\"a_{l}\""), campo(r)))
    }
    fn filtro(&mut self, f: &Value, d: &Def, raiz: bool, p: usize, o: &mut String) -> Result<()> {
        if lista(f, "condicoes").is_empty() { return Ok(()) }
        let r = " ".repeat(p); o.push_str(&format!("{r}<filter type=\"{}\">\n", if txt(f, "juncao") == "ou" { "or" } else { "and" }));
        for c in lista(f, "condicoes") {
            if c["relacionada"].is_object() { self.relacionada(c, d, p + 2, o)?; continue }
            if c["condicoes"].is_array() { self.filtro(c, d, raiz, p + 2, o)?; continue }
            let (e, n) = if raiz { self.liga(txt(c, "coluna"))? } else { (String::new(), campo(txt(c, "coluna"))) }; let op = if txt(c, "op").is_empty() { "=" } else { txt(c, "op") };
            let multi = !n.is_empty() && e.is_empty() && coluna(d, txt(c, "coluna")).is_ok_and(|c| txt(c, "tipo") == "multipla");
            let (x, v) = match op { "contem" | "nao_contem" if multi => (if op == "contem" { "contain-values" } else { "not-contain-values" }, c["valor"].clone()), "contem" => ("like", Value::from(format!("%{}%", valor(&c["valor"])))), "nao_contem" => ("not-like", Value::from(format!("%{}%", valor(&c["valor"])))), op => match OPS.iter().find(|x| x.0 == op) { Some(x) => (x.1, c["valor"].clone()), None => bail!("o filtro '{op}' não existe em FetchXML") } };
            let i = format!("{r}  <condition{e} attribute=\"{}\" operator=\"{x}\"", esc(&n));
            if txt(c, "tipo_valor") == "coluna" { o.push_str(&format!("{i} valueof=\"{}\" />\n", esc(&campo(txt(c, "valor"))))) }
            else if let Some(l) = v.as_array() { o.push_str(&format!("{i}>{}</condition>\n", l.iter().map(|v| format!("<value>{}</value>", esc(&valor(v)))).collect::<String>())) }
            else if v.is_null() || matches!(op, "vazio" | "nao_vazio") { o.push_str(&format!("{i} />\n")) } else { o.push_str(&format!("{i} value=\"{}\" />\n", esc(&valor(&v)))) }
        }
        o.push_str(&format!("{r}</filter>\n")); Ok(())
    }
    fn relacionada(&mut self, c: &Value, d: &Def, p: usize, o: &mut String) -> Result<()> {
        let l = &c["relacionada"]; let r = " ".repeat(p); self.n += 1; let tipo = if c["nao"] == true { "not any" } else { "any" }; let eu = txt(d, "nome");
        if !txt(l, "nn").is_empty() {
            let Some(n) = self.b.nns()?.into_iter().find(|n| txt(n, "id") == txt(l, "nn")) else { bail!("relação N:N não encontrada") }; let (a, z) = if txt(&n, "a") == eu { ("a", "b") } else { ("b", "a") }; let t = txt(&n, z).to_owned(); let f = self.b.def(&t)?;
            o.push_str(&format!("{r}<link-entity name=\"nn_{}\" from=\"{a}\" to=\"id\" link-type=\"{tipo}\" intersect=\"true\">\n{r}  <link-entity name=\"{}\" from=\"id\" to=\"{z}\">\n", esc(txt(&n, "id")), esc(&t))); self.filtro(c, &f, false, p + 4, o)?; o.push_str(&format!("{r}  </link-entity>\n{r}</link-entity>\n"));
        } else {
            let (t, de, para) = if txt(l, "tabela").is_empty() { (txt(coluna(d, txt(l, "coluna"))?, "tabela").to_owned(), "id".to_owned(), txt(l, "coluna").to_owned()) } else { (txt(l, "tabela").to_owned(), txt(l, "coluna").to_owned(), "id".to_owned()) }; let f = self.b.def(&t)?;
            o.push_str(&format!("{r}<link-entity name=\"{}\" from=\"{}\" to=\"{}\" link-type=\"{tipo}\">\n", esc(&t), esc(&de), esc(&para))); self.filtro(c, &f, false, p + 2, o)?; o.push_str(&format!("{r}</link-entity>\n"));
        }
        Ok(())
    }
}
pub fn gera(b: &Bd, d: &Def, x: &Value) -> Result<String> {
    let mut g = Gera { b, d, ligas: BTreeMap::new(), n: 0 }; let (mut proprias, mut de_fora) = (vec![], BTreeMap::<String, Vec<String>>::new());
    for c in lista(x, "colunas") { let n = c.as_str().unwrap_or(txt(c, "nome")); let (e, a) = g.liga(n)?; if e.is_empty() { proprias.push(a) } else { de_fora.entry(n.split('.').next().unwrap_or("").into()).or_default().push(a) } }
    let mut ordem = String::new(); for c in lista(x, "ordem") { let (e, a) = g.liga(txt(c, "coluna"))?; ordem.push_str(&format!("    <order{e} attribute=\"{}\"{} />\n", esc(&a), if c["desc"] == true { " descending=\"true\"" } else { "" })) }
    let mut f = x["filtro"].clone(); if x["inativos"] != true { let s = serde_json::json!({"coluna": "_ativo", "op": "=", "valor": 0}); f = if lista(&f, "condicoes").is_empty() { serde_json::json!({"condicoes": [s]}) } else { serde_json::json!({"condicoes": [s, f]}) } }
    let mut fs = String::new(); g.filtro(&f, d, true, 4, &mut fs)?;
    let mut o = format!("<fetch>\n  <entity name=\"{}\">\n    <attribute name=\"id\" />\n", esc(txt(d, "nome"))); for a in proprias { o.push_str(&format!("    <attribute name=\"{}\" />\n", esc(&a))) } o.push_str(&ordem); o.push_str(&fs);
    for (l, t) in &g.ligas { o.push_str(&format!("    <link-entity name=\"{}\" from=\"id\" to=\"{l}\" alias=\"a_{l}\" link-type=\"outer\">\n", esc(t))); for a in de_fora.get(l).into_iter().flatten() { o.push_str(&format!("      <attribute name=\"{}\" />\n", esc(a))) } o.push_str("    </link-entity>\n") }
    o.push_str("  </entity>\n</fetch>\n"); Ok(o)
}
