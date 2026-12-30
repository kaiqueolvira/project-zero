//! Razões de status com transições e mapeamento de colunas entre tabelas ligadas.
use super::banco::{arr, coluna, lista, Bd, Def};
use crate::txt;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Map, Value};

pub fn de_status(d: &Def) -> Option<&Value> { lista(d, "colunas").iter().find(|c| c["status"] == true) }
fn ativa(o: &Value) -> bool { txt(o, "estado") != "inativo" }
fn acha<'a>(ops: &'a [Value], v: &str) -> Option<&'a Value> { ops.iter().find(|o| txt(o, "valor") == v).or_else(|| ops.iter().find(|o| crate::fx::igual(txt(o, "rotulo"), v))) }
fn vai(o: &Value, v: &str) -> bool { lista(o, "vai").iter().any(|x| x == v) }
/// Confere a coluna de status: um lado ativo, um inativo e, com transições, saída para um inativo.
pub fn confere_status(d: &Def, o: &mut Value) -> Result<()> {
    if o["status"] != true { return Ok(()) } if txt(o, "tipo") != "escolha" || !txt(o, "conjunto").is_empty() { bail!("as razões de status são uma escolha com opções próprias") } if let Some(x) = de_status(d).filter(|x| x["nome"] != o["nome"]) { bail!("a tabela já tem razões de status: {}", txt(x, "rotulo")) }
    let copia = lista(o, "opcoes").to_vec(); for op in arr(o, "opcoes") {
        let e = txt(op, "estado").to_owned(); if !matches!(&*e, "" | "ativo" | "inativo") { bail!("estado é ativo ou inativo") } op["estado"] = json!(if e == "inativo" { "inativo" } else { "ativo" });
        let mut l: Vec<String> = vec![]; for x in lista(op, "vai") { let x = x.as_str().unwrap_or(""); if let Some(y) = acha(&copia, x) { let y = txt(y, "valor"); if y != txt(op, "valor") && !l.iter().any(|z| z == y) { l.push(y.into()) } } } op["vai"] = json!(l);
    }
    let ops = lista(o, "opcoes"); for (a, t) in [(true, "ativo"), (false, "inativo")] { if !ops.iter().any(|x| ativa(x) == a && x["oculta"] != true) { bail!("falta ao menos uma razão para o status {t}") } }
    if o["transicoes"] == true { for x in ops.iter().filter(|x| ativa(x)) { let (mut vi, mut fila) = (vec![txt(x, "valor")], vec![x]); let mut ok = false; while let Some(y) = fila.pop() { if !ativa(y) { ok = true; break } for z in lista(y, "vai").iter().filter_map(Value::as_str) { if !vi.contains(&z) { vi.push(z); if let Some(k) = acha(ops, z) { fila.push(k) } } } } if !ok { bail!("'{}' precisa de um caminho até uma razão inativa", txt(x, "rotulo")) } } } Ok(())
}
fn inicial<'a>(c: &'a Value, quer: bool, de: Option<&Value>) -> Option<&'a Value> { let ok = |o: &&Value| ativa(o) == quer && o["oculta"] != true && de.is_none_or(|d| c["transicoes"] != true || vai(d, txt(o, "valor"))); let l = lista(c, "opcoes"); l.iter().filter(ok).find(|o| o["valor"] == c["padrao"]).or_else(|| l.iter().find(ok)) }
/// Mantém a razão e o ativo/inativo de acordo ao gravar.
pub fn status(c: &Value, velho: Option<&Map<String, Value>>, novo: &mut Map<String, Value>, mexeu: &mut Vec<String>, ativo: &mut Option<bool>) -> Result<()> {
    let n = txt(c, "nome"); let ops = lista(c, "opcoes"); let era = velho.map(|v| v["_ativo"] != false); let de = velho.and_then(|v| v.get(n)).and_then(Value::as_str).and_then(|v| acha(ops, v)); let pos = |m: &mut Vec<String>| if !m.iter().any(|x| x == n) { m.push(n.into()) };
    let veio = if mexeu.iter().any(|m| m == n) { novo.get(n).and_then(Value::as_str).filter(|v| !v.is_empty()).map(str::to_owned) } else { None };
    // o valor padrão da coluna não conta como escolha quando o registro nasce inativo
    let veio = veio.filter(|v| !(velho.is_none() && *ativo == Some(false) && c["padrao"] == **v));
    let Some(v) = veio else { let quer = ativo.or(era).unwrap_or(true); if let (Some(d), true) = (de, era == Some(quer)) { novo.insert(n.into(), d["valor"].clone()); return Ok(()) } let o = inicial(c, quer, de).ok_or_else(|| anyhow!("de '{}' não dá para ir a uma razão {}", de.map_or("", |d| txt(d, "rotulo")), if quer { "ativa" } else { "inativa" }))?; novo.insert(n.into(), o["valor"].clone()); pos(mexeu); return Ok(()) };
    let Some(o) = acha(ops, &v) else { return Ok(()) }; if let Some(d) = de { if c["transicoes"] == true && d["valor"] != o["valor"] && !vai(d, txt(o, "valor")) { let l: Vec<&str> = lista(d, "vai").iter().filter_map(|x| acha(ops, x.as_str()?)).map(|x| txt(x, "rotulo")).collect(); bail!("de '{}' só dá para ir a: {}", txt(d, "rotulo"), if l.is_empty() { "nenhuma outra razão".into() } else { l.join(", ") }) } }
    if ativo.is_some_and(|a| a != ativa(o)) { bail!("a razão '{}' é do status {}", txt(o, "rotulo"), if ativa(o) { "ativo" } else { "inativo" }) } *ativo = Some(ativa(o)); Ok(())
}
/// Depois de criar ou alterar a coluna: quem já existia ganha a razão inicial do próprio status, e uma razão em uso não troca de lado.
pub fn aplica_status(b: &Bd, t: &str, c: &Value, velha: Option<&Value>) -> Result<()> {
    let n = txt(c, "nome"); for o in lista(c, "opcoes") { if let Some(v) = velha.filter(|v| v["status"] == true).and_then(|v| acha(lista(v, "opcoes"), txt(o, "valor"))) { if ativa(v) != ativa(o) && b.c.query_row(&format!("SELECT EXISTS(SELECT 1 FROM t_{t} WHERE c_{n} = ?)"), [txt(o, "valor")], |r| r.get::<_, bool>(0))? { bail!("a razão '{}' está em uso e não pode trocar de status", txt(o, "rotulo")) } } }
    if let Some(v) = velha { for o in lista(v, "opcoes") { if acha(lista(c, "opcoes"), txt(o, "valor")).is_none() && b.c.query_row(&format!("SELECT EXISTS(SELECT 1 FROM t_{t} WHERE c_{n} = ?)"), [txt(o, "valor")], |r| r.get::<_, bool>(0))? { bail!("a razão '{}' está em uso; marque como fora de uso", txt(o, "rotulo")) } } }
    for quer in [true, false] { if let Some(o) = inicial(&json!({"opcoes": c["opcoes"], "padrao": c["padrao"]}), quer, None) { b.c.execute(&format!("UPDATE t_{t} SET c_{n} = ?1 WHERE estado = ?2 AND c_{n} IS NULL"), rusqlite::params![txt(o, "valor"), quer as i64])?; } } Ok(())
}

// ---------- mapeamento ----------
fn teto(c: &Value) -> u64 { c["tamanho"].as_u64().unwrap_or(if txt(c, "tipo") == "longo" { 1_048_576 } else { 4000 }) }
/// Diz por que a coluna `de` não serve para preencher `para`.
fn serve(b: &Bd, de: &Value, para: &Value) -> Result<()> {
    let (a, z) = (txt(de, "rotulo"), txt(para, "rotulo")); let t = txt(para, "tipo"); if matches!(t, "formula" | "acumulada" | "autonumeracao" | "arquivo" | "imagem") { bail!("'{z}' não recebe valor por mapeamento") } if txt(de, "tipo") != t { bail!("'{a}' e '{z}' são de tipos diferentes") }
    if matches!(t, "texto" | "longo") && teto(para) < teto(de) { bail!("'{z}' aceita menos caracteres que '{a}'") } if t == "pesquisa" && de["tabela"] != para["tabela"] { bail!("'{a}' e '{z}' apontam para tabelas diferentes") }
    if matches!(t, "escolha" | "multipla") { let p = b.opcoes(para)?; if let Some(o) = b.opcoes(de)?.iter().find(|o| !p.iter().any(|x| crate::fx::igual(txt(x, "rotulo"), txt(o, "rotulo")))) { bail!("'{z}' não tem a opção '{}'", txt(o, "rotulo")) } } Ok(())
}
pub fn confere_mapa(b: &Bd, d: &Def, o: &mut Value) -> Result<()> {
    if lista(o, "mapa").is_empty() { return Ok(()) } if txt(o, "tipo") != "pesquisa" { bail!("só uma pesquisa tem mapeamento") } let pai = b.def(txt(o, "tabela"))?; let mut l: Vec<Value> = vec![];
    for m in lista(o, "mapa") { let (de, para) = (coluna(&pai, txt(m, "de"))?, coluna(d, txt(m, "para"))?); if para["nome"] == o["nome"] { bail!("a própria pesquisa já vem preenchida") } if para["status"] == true { bail!("a razão de status não entra no mapeamento") } if l.iter().any(|x| x["para"] == para["nome"]) { bail!("'{}' já recebe outra coluna", txt(para, "rotulo")) } serve(b, de, para)?; l.push(json!({"de": de["nome"], "para": para["nome"]})) } o["mapa"] = json!(l); Ok(())
}
/// Pares por nome igual e tipo compatível.
pub fn sugere_mapa(b: &Bd, d: &Def, c: &Value) -> Result<Vec<Value>> { let pai = b.def(txt(c, "tabela"))?; Ok(lista(d, "colunas").iter().filter(|p| p["nome"] != c["nome"] && p["status"] != true).filter_map(|p| lista(&pai, "colunas").iter().find(|x| (x["nome"] == p["nome"] || crate::fx::igual(txt(x, "rotulo"), txt(p, "rotulo"))) && serve(b, x, p).is_ok()).map(|x| json!({"de": x["nome"], "para": p["nome"]}))).collect()) }
/// Valores com que nasce um registro ligado a `id`.
pub fn ligado(b: &Bd, d: &Def, c: &Value, id: &str) -> Result<Value> {
    let pai = b.def(txt(c, "tabela"))?; let r = b.ler(&pai, id)?; let mut v = Map::new(); let mut t = Map::new(); v.insert(txt(c, "nome").into(), json!(id)); t.insert(txt(c, "nome").into(), r["_texto"][txt(&pai, "principal")].clone());
    for m in lista(c, "mapa") { let (Ok(de), Ok(para)) = (coluna(&pai, txt(m, "de")), coluna(d, txt(m, "para"))) else { continue }; if serve(b, de, para).is_err() { continue } let x = r.get(txt(de, "nome")).cloned().unwrap_or(Value::Null); if x.is_null() { continue }
        let x = if matches!(txt(para, "tipo"), "escolha" | "multipla") { let (a, z) = (b.opcoes(de)?, b.opcoes(para)?); let tr = |x: &Value| a.iter().find(|o| o["valor"] == *x).and_then(|o| z.iter().find(|p| crate::fx::igual(txt(p, "rotulo"), txt(o, "rotulo")))).map(|o| o["valor"].clone()); match &x { Value::Array(l) => json!(l.iter().filter_map(tr).collect::<Vec<_>>()), y => tr(y).unwrap_or(Value::Null) } } else { x };
        t.insert(txt(para, "nome").into(), r["_texto"][txt(de, "nome")].clone()); v.insert(txt(para, "nome").into(), x); }
    v.insert("_texto".into(), Value::Object(t)); Ok(Value::Object(v))
}
