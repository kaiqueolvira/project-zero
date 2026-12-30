//! Janela Obter dados: prévia de uma fonte antes de criar a consulta, drivers de banco e troca de fonte.
use super::{editor::erro_js, m::valor::{E, M}, modelo, passos, rel, txt};
use crate::loja::Loja;
use anyhow::{bail, Result};
use serde_json::{json, Value};
use so_core::Ctx;

fn s<'a>(a: &'a Value, k: &str) -> Result<&'a str> { match a[k].as_str() { Some(x) => Ok(x), None => bail!("falta {k}") } }
/// Abre a fonte sem gravar nada: devolve a lista do Navegador ou a prévia da tabela.
pub fn navegar(c: &Ctx, a: &Value) -> Result<Value> {
    let d = super::doc(c, a)?; let cod = s(a, "codigo")?; passos::confere(cod)?; let item = a["item"].as_u64(); let n = a["n"].as_u64().unwrap_or(50).min(1000) as usize;
    let r = passos::rodar(&d, &c.dir, 120, cod, move |cx, m| {
        if let M::Tab(t) = m.nu() { let p = |k: &str| t.cols.iter().position(|x| &**x == k); if let Some(id) = p("Data") {
            if let Some(i) = item { let l = t.rows.get(i as usize).ok_or_else(|| E::novo("Expression.Error", "esse item não existe"))?; return Ok(passos::para_tab(cx, &cx.f(&l[id])?)?.json(0, n)) }
            let ks: Vec<usize> = ["Id", "Schema", "Item", "Name", "Kind"].iter().filter_map(|k| p(k)).collect(); let mut o = vec![]; let mut vistos = std::collections::HashSet::new(); for (i, l) in t.rows.iter().enumerate() { let tx = |k: usize| cx.f(&l[k]).ok().and_then(|m| m.txt().ok()).map(|x| x.to_string()); let usa: Vec<usize> = if p("Id").is_some() && tx(ks[0]).is_some_and(|x| !x.is_empty()) { vec![ks[0]] } else if let (Some(a), Some(b)) = (p("Schema"), p("Item")) { vec![a, b] } else if let (Some(a), Some(b)) = (p("Item"), p("Kind")) { vec![a, b] } else { p("Name").into_iter().collect() }; let mut ch: String = usa.iter().filter_map(|k| Some(format!("{} = {}", super::m::ler::cita(&t.cols[*k]), super::m::ler::texto_m(&tx(*k)?)))).collect::<Vec<_>>().join(", "); ch = if ch.is_empty() || !vistos.insert(ch.clone()) { format!("{{{i}}}") } else { format!("{{[{ch}]}}") };
                let g = |k: &str| p(k).and_then(tx).filter(|x| !x.is_empty()); o.push(json!({"i": i, "nome": g("Name").or(g("Caption")).or(g("Item")).or(g("Id")).unwrap_or_else(|| format!("Tabela {}", i + 1)), "tipo": g("Kind").or(g("Source")).unwrap_or_default(), "esquema": g("Schema").unwrap_or_default(), "chave": ch})) } return Ok(json!({"itens": o})) } }
        Ok(passos::para_tab(cx, &m)?.json(0, n)) });
    match r { Ok(v) => Ok(v), Err(e) => Ok(json!({"erro": erro_js(&e.into())})) }
}
pub fn drivers(_: &Ctx, _: &Value) -> Result<Value> { Ok(json!({"drivers": crate::odbc::drivers()})) }
/// Textos entre aspas das fontes do relatório que são caminho, endereço ou servidor.
pub fn caminhos(c: &Ctx, a: &Value) -> Result<Value> {
    let ler = |d: &Value| -> Vec<Value> { let mut o: Vec<Value> = vec![]; for q in super::lista(d, "consultas") { let n = json!(txt(q, "nome")); for k in std::iter::once(txt(&q["fonte"], "codigo")).chain(super::lista(q, "etapas").iter().map(|e| txt(e, "codigo"))) { for f in super::m::ler::fontes(k) {
        match o.iter_mut().find(|y| y["valor"] == *f.valor && y["funcao"] == *f.funcao) { Some(y) => if let Some(l) = y["consultas"].as_array_mut() { if !l.contains(&n) { l.push(n.clone()) } }, None => o.push(json!({"funcao": f.funcao, "valor": f.valor, "extra": f.extra, "consultas": [n]})) } } } } o };
    let Some(para) = a["para"].as_str() else { return Ok(json!({"fontes": ler(&super::doc(c, a)?)})) }; let de = s(a, "de")?; if para.trim().is_empty() { bail!("informe o novo caminho") }
    Loja::new(c).editar(rel(a)?, |d| { let mut n = 0; for q in d["consultas"].as_array_mut().into_iter().flatten() { let mut t = |v: &mut Value| if let Some(k) = v["codigo"].as_str() { let (k, x) = super::m::ler::troca_fonte(k, de, para); if x > 0 { n += x; v["codigo"] = json!(k) } }; t(&mut q["fonte"]); for e in q["etapas"].as_array_mut().into_iter().flatten() { t(e) } } if n == 0 { bail!("nenhuma consulta usa {de}") } modelo::esquece(); Ok(json!({"trocas": n, "fontes": ler(d)})) })
}
