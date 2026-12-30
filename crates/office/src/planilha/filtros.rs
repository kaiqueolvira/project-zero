//! Vários filtros na mesma planilha, um por tabela mais o da própria planilha: um fica ativo em `filtro`, os outros em `op["filtros"]`.
use super::{formula::*, livro::*, ops::{refiltra, Ed}};
use crate::comum::{esc, lista, n, t};
use anyhow::Result;
use serde_json::{json, Value};
fn guardados(a: &mut Aba) -> Vec<Value> { match a.op.remove("filtros") { Some(Value::Array(v)) => v, _ => vec![] } }
fn guarda(a: &mut Aba, v: Vec<Value>) { if v.is_empty() { a.op.remove("filtros"); } else { a.op.insert("filtros".into(), json!(v)); } }
/// O filtro que começa nesta célula, ativo ou guardado.
pub fn em(a: &Aba, p: P) -> Option<&Value> { a.filtro.iter().chain(lista(a.op.get("filtros").unwrap_or(&Value::Null))).find(|f| ret(&f["r"]).is_some_and(|r| r.0 == p)) }
/// Põe em uso o filtro da tabela ("" = o da planilha). Diz se ele existe.
pub fn ativa(a: &mut Aba, nome: &str) -> bool { let e = |f: &Value| t(f, "tabela").eq_ignore_ascii_case(nome) || t(f, "tabela").to_lowercase() == nome.to_lowercase(); if a.filtro.as_ref().is_some_and(e) { return true } let mut v = guardados(a); let r = v.iter().position(e); if let Some(i) = r { let f = v.remove(i); if let Some(x) = a.filtro.replace(f) { v.push(x) } } guarda(a, v); r.is_some() }
/// Liga um filtro novo, guardando o que estava em uso.
pub fn liga(l: &mut Livro, aba: usize, f: Value) { let a = l.ab(aba); let mut v = guardados(a); if let Some(x) = a.filtro.replace(f) { v.push(x) } guarda(a, v); a.filt.clear(); refiltra(l, aba) }
/// Tira o filtro em uso e volta ao último guardado.
pub fn tira(l: &mut Livro, aba: usize) { let a = l.ab(aba); let mut v = guardados(a); a.filtro = v.pop(); guarda(a, v); a.filt.clear(); refiltra(l, aba) }
pub fn tira_da(l: &mut Livro, aba: usize, nome: &str) { if ativa(l.ab(aba), nome) { tira(l, aba) } }
pub fn renomeia(a: &mut Aba, de: &str, para: &str) { let mut v = guardados(a); for f in a.filtro.iter_mut().chain(v.iter_mut()) { if f["tabela"] == de { f["tabela"] = json!(para) } } guarda(a, v) }
/// Aplica uma mudança a cada filtro guardado; `None` tira.
pub fn cada(a: &mut Aba, g: &mut dyn FnMut(Value) -> Option<Value>) { let v = guardados(a).into_iter().filter_map(|f| g(f)).collect(); guarda(a, v) }
impl Ed<'_> { pub(super) fn filtro_tabela(&mut self, aba: usize, o: &Value) -> Result<Value> { let x = self.l.abas[aba].tabelas[self.qual_tab(aba, o)?].clone(); if x.op["semCab"] == true { anyhow::bail!("a tabela {} está sem a linha de cabeçalho", x.nome) } let tem = em(&self.l.abas[aba], x.a).is_some(); let quer = o["ligado"].as_bool().unwrap_or(!tem); if quer && !tem { liga(self.l, aba, json!({"r":jret(x.a, (x.b.0 - x.totais as u32, x.b.1)),"cols":{},"tabela":x.nome})) } else if !quer && tem { tira_da(self.l, aba, &x.nome) } self.tudo = true; Ok(json!({"ligado":quer})) } }
/// Critérios das colunas, no formato do arquivo.
fn colunas(f: &Value) -> String { let mut v: Vec<(u32, &Value)> = f["cols"].as_object().into_iter().flatten().filter_map(|(k, c)| Some((k.parse().ok()?, c))).collect(); v.sort_by_key(|x| x.0); v.into_iter().filter_map(|(k, c)| { let d = if c["valores"].is_array() { let q = lista(&c["valores"]); format!("<filters{}>{}</filters>", if q.iter().any(|x| x == "") { " blank=\"1\"" } else { "" }, q.iter().filter_map(Value::as_str).filter(|s| !s.is_empty()).map(|s| format!("<filter val=\"{}\"/>", esc(s))).collect::<String>()) }
    else if let Some(q) = n(c, "topo") { if c["por"].is_string() && c["por"] != "pct" { return None } format!("<top10{}{} val=\"{}\"/>", if q < 0. { " top=\"0\"" } else { "" }, if c["por"] == "pct" { " percent=\"1\"" } else { "" }, q.abs()) }
    else { let q: Vec<String> = lista(&c["cond"]).iter().take(2).filter_map(|x| { let s = x["v"].as_str().map(String::from).unwrap_or_else(|| x["v"].to_string()); let (o, s) = match t(x, "op") { "=" => ("equal", s), "<>" => ("notEqual", s), ">" => ("greaterThan", s), ">=" => ("greaterThanOrEqual", s), "<" => ("lessThan", s), "<=" => ("lessThanOrEqual", s), "contem" => ("equal", format!("*{s}*")), "naoContem" => ("notEqual", format!("*{s}*")), "comeca" => ("equal", format!("{s}*")), "termina" => ("equal", format!("*{s}")), _ => return None }; Some(format!("<customFilter{} val=\"{}\"/>", if o == "equal" { String::new() } else { format!(" operator=\"{o}\"") }, esc(&s))) }).collect(); if q.is_empty() { return None } format!("<customFilters{}>{}</customFilters>", if q.len() > 1 && c["ou"] != true { " and=\"1\"" } else { "" }, q.concat()) };
    Some(format!("<filterColumn colId=\"{k}\">{d}</filterColumn>")) }).collect() }
/// Completa a parte da tabela, que a biblioteca grava só com o botão.
pub fn xml(l: &Livro, nome: &str, s: String) -> String { let Some(f) = l.abas.iter().find_map(|a| { let x = a.tabelas.iter().find(|x| x.nome == nome)?; em(a, x.a) }) else { return s }; let c = colunas(f); if c.is_empty() { return s } let Some(i) = s.find("<autoFilter ") else { return s }; let Some(j) = s[i..].find("/>") else { return s }; format!("{}>{c}</autoFilter>{}", &s[..i + j], &s[i + j + 2..]) }
