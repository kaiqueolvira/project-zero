//! Rascunhos de exibições e formulários, publicação e dependências de tabelas e colunas.
use super::banco::{lista, Bd};
use crate::txt;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{s, Ctx};

// ---------- rascunhos ----------
fn onde(t: &str) -> Result<&'static str> { Ok(match t { "exibicao" => "exibicoes", "formulario" => "formularios", _ => bail!("o rascunho é de exibicao ou formulario") }) }
/// Guarda sem mostrar a quem usa: a versão publicada continua valendo até publicar.
pub fn rascunho_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let k = onde(s(a, "tipo")?)?; let x = &a["item"]; if !x.is_object() { bail!("'item' é um objeto") }
    let b = Bd::abrir(c)?; b.tudo(|b| {
        let mut d = b.def(s(a, "tabela")?)?; let id = txt(x, "id"); let viva = lista(&d, k).iter().find(|y| txt(y, "id") == id).cloned(); let velho = lista(&d, "rascunhos").iter().find(|y| txt(y, "id") == id).cloned();
        if !id.is_empty() && viva.is_none() && velho.is_none() { bail!("não encontrado: {id}") }
        let mut n = velho.as_ref().map(|v| v["item"].clone()).or(viva).unwrap_or_else(|| json!({})); for (p, v) in x.as_object().into_iter().flatten() { n[p] = v.clone() } if txt(&n, "nome").trim().is_empty() { bail!("informe o nome") }
        let id = if id.is_empty() { super::novo_id("r") } else { id.to_owned() }; n["id"] = json!(id); let r = json!({"id": id, "tipo": a["tipo"], "nome": n["nome"], "novo": !lista(&d, k).iter().any(|y| txt(y, "id") == id), "quando": super::fusos::agora_utc(), "item": n});
        if !d["rascunhos"].is_array() { d["rascunhos"] = json!([]) } let l = super::arr(&mut d, "rascunhos"); l.retain(|y| txt(y, "id") != id); l.push(r.clone()); b.grava_def(&d)?; Ok(r)
    })
}
pub fn rascunhos(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let t = txt(a, "tabela"); let mut o = vec![]; for d in b.defs()?.iter().filter(|d| t.is_empty() || txt(d, "nome") == t) { for r in lista(d, "rascunhos") { let mut r = r.clone(); r["tabela"] = d["nome"].clone(); r["plural"] = d["plural"].clone(); o.push(r) } } Ok(json!({"rascunhos": o})) }
fn solta(c: &Ctx, t: &str, id: &str) -> Result<()> { let b = Bd::abrir(c)?; b.tudo(|b| { let mut d = b.def(t)?; let l = super::arr(&mut d, "rascunhos"); let n = l.len(); l.retain(|y| txt(y, "id") != id); if l.len() == n { bail!("rascunho não encontrado: {id}") } b.grava_def(&d) }) }
pub fn rascunho_descartar(c: &Ctx, a: &Value) -> Result<Value> { solta(c, s(a, "tabela")?, s(a, "id")?)?; Ok(json!({"ok": true})) }
/// Põe no ar os rascunhos: um, os de uma tabela ou todos. O que não passa na conferência continua rascunho.
pub fn publicar(c: &Ctx, a: &Value) -> Result<Value> {
    let l = rascunhos(c, a)?; let id = txt(a, "id"); let (mut ok, mut ruim) = (vec![], vec![]);
    for r in lista(&l, "rascunhos").iter().filter(|r| id.is_empty() || txt(r, "id") == id) {
        let mut i = r["item"].clone(); if r["novo"] == true { if let Some(m) = i.as_object_mut() { m.shift_remove("id"); } }
        let q = if r["tipo"] == "exibicao" { super::exibicao_salvar(c, &json!({"tabela": r["tabela"], "exibicao": i})) } else { super::formulario_salvar(c, &json!({"tabela": r["tabela"], "formulario": i})) };
        match q { Ok(x) => { solta(c, txt(r, "tabela"), txt(r, "id"))?; ok.push(json!({"tabela": r["tabela"], "tipo": r["tipo"], "nome": r["nome"], "id": x["id"]})) } Err(e) => ruim.push(json!({"tabela": r["tabela"], "id": r["id"], "nome": r["nome"], "erro": format!("{e:#}")})) }
    }
    if ok.is_empty() && ruim.is_empty() && !id.is_empty() { bail!("rascunho não encontrado: {id}") } Ok(json!({"publicados": ok, "falhas": ruim}))
}

// ---------- dependências ----------
const FORMULAS: &[&str] = &["formula", "padrao", "se", "valor", "expressao", "codigo", "texto", "xml", "script"];
const NOMES: &[&str] = &["rotulo", "descricao", "titulo", "plural", "mensagem", "detalhes", "id"];
/// `v` usa a coluna `n`? Vale o nome inteiro, um caminho que começa nele ou a palavra dentro de uma fórmula.
fn cita(v: &Value, n: &str) -> bool {
    let eu = |x: &str| x == n || x.strip_prefix(n).is_some_and(|r| r.starts_with('.'));
    match v { Value::String(x) => eu(x), Value::Array(l) => l.iter().any(|x| cita(x, n)), Value::Object(m) => m.iter().any(|(k, x)| {
        if NOMES.contains(&k.as_str()) || k == "nome" && ["id", "campos", "secoes", "op"].iter().any(|k| m.contains_key(*k)) { return false }
        if let (Value::String(t), true) = (x, FORMULAS.contains(&k.as_str())) { return t.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.')).any(eu) } if k == "valores" && x.as_object().is_some_and(|x| x.keys().any(|k| eu(k))) { return true } cita(x, n) }), _ => false }
}
/// O que usa uma tabela ou uma coluna. `impede` diz se é preciso resolver antes de excluir.
pub fn dependencias(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let d = b.def(s(a, "tabela")?)?; let t = txt(&d, "nome").to_owned(); let mut o: Vec<Value> = vec![]; let mut poe = |tipo: &str, nome: &str, tabela: &str, id: &str, impede: bool| o.push(json!({"tipo": tipo, "nome": nome, "tabela": tabela, "id": id, "impede": impede}));
    let col = if txt(a, "coluna").is_empty() { None } else { Some(super::banco::coluna(&d, txt(a, "coluna"))?.clone()) }; let n = col.as_ref().map(|c| txt(c, "nome")).unwrap_or("").to_owned();
    const PARTES: &[(&str, &str, bool)] = &[("exibicoes", "Exibição", false), ("formularios", "Formulário", false), ("graficos", "Gráfico", false), ("regras", "Regra", true), ("processos", "Processo", false), ("duplicidades", "Regra de repetidos", false), ("chaves", "Chave", true)];
    for f in b.defs()?.iter() {
        let ft = txt(f, "nome"); let minha = ft == t;
        // da própria tabela, a coluna pelo nome; das outras, pelo caminho da pesquisa que chega aqui
        let alvos: Vec<String> = if n.is_empty() { vec![] } else if minha { vec![n.clone()] } else { lista(f, "colunas").iter().filter(|c| c["tipo"] == "pesquisa" && c["tabela"] == *t).map(|c| format!("{}.{n}", txt(c, "nome"))).collect() };
        if !n.is_empty() { for (k, r, im) in PARTES { for x in lista(f, k) { if alvos.iter().any(|q| cita(x, q)) || *k == "chaves" && minha && lista(x, "colunas").contains(&json!(n)) { poe(r, txt(x, "nome"), ft, txt(x, "id"), *im && minha) } } } }
        for x in lista(f, "colunas") { let (r, tp) = (txt(x, "rotulo"), txt(x, "tipo")); if n.is_empty() { if !minha && matches!(tp, "pesquisa" | "acumulada") && x["tabela"] == *t { poe(if tp == "pesquisa" { "Pesquisa" } else { "Coluna acumulada" }, r, ft, txt(x, "nome"), true) } continue } if minha && x["nome"] == *n { continue }
            if tp == "acumulada" && x["tabela"] == *t && (x["coluna"] == *n || x["relacao"] == *n || cita(&x["filtro"], &n)) { poe("Coluna acumulada", r, ft, txt(x, "nome"), true) } else if tp == "formula" && alvos.iter().any(|q| cita(&json!({"formula": x["formula"]}), q)) { poe("Fórmula", r, ft, txt(x, "nome"), minha) } else if tp == "pesquisa" && (minha && lista(x, "mapa").iter().any(|m| m["para"] == *n) || x["tabela"] == *t && lista(x, "mapa").iter().any(|m| m["de"] == *n)) { poe("Mapeamento", r, ft, txt(x, "nome"), false) } }
    }
    let usa = |x: &Value| -> bool { fn da(x: &Value, t: &str, n: &str) -> bool { match x { Value::Object(m) => { if ["tabela", "ta", "destino"].iter().any(|k| m.get(*k).is_some_and(|v| v == t)) && (n.is_empty() || m.values().any(|v| cita(v, n)) || cita(x, n)) { return true } m.values().any(|v| da(v, t, n)) } Value::Array(l) => l.iter().any(|v| da(v, t, n)), _ => false } } da(x, &t, &n) };
    for p in super::paineis_de(&b)? { if usa(&p) { poe("Painel", txt(&p, "nome"), "", txt(&p, "id"), false) } }
    for (tb, r) in [("_trabalhos", "Fluxo de trabalho"), ("_funcoes", "Função"), ("_tarefas", "Tarefa"), ("_cargas", "Fluxo de dados")] { let Ok(mut q) = b.c.prepare(&format!("SELECT def FROM {tb}")) else { continue }; let l = q.query_map([], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?; for x in l { let x: Value = serde_json::from_str(&x)?; if usa(&x) { poe(r, txt(&x, "nome"), &t, txt(&x, "id"), false) } } }
    if n.is_empty() { for r in b.nns()? { if r["a"] == *t || r["b"] == *t { poe("Relação N:N", txt(&r, "rotulo"), txt(&r, if r["a"] == *t { "b" } else { "a" }), txt(&r, "id"), false) } } }
    if d["principal"] == *n && !n.is_empty() { poe("Coluna principal", txt(&d, "plural"), &t, "", true) }
    let im = o.iter().filter(|x| x["impede"] == true).count(); Ok(json!({"itens": o, "impedem": im}))
}

// ---------- atividades recentes ----------
/// Atividades de todos os registros, das mais novas para as mais antigas: o bloco de linha do tempo do painel.
pub fn atividades_recentes(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let n = a["n"].as_u64().unwrap_or(10).clamp(1, 50); let q: Vec<&str> = lista(a, "tabelas").iter().filter_map(Value::as_str).collect(); let mut o = vec![];
    for t in &q { if b.def(t)?["atividade"] != true { return Err(anyhow!("'{t}' não é uma tabela de atividade")) } }
    for d in b.defs()?.iter().filter(|d| d["atividade"] == true && (q.is_empty() || q.contains(&txt(d, "nome")))) { let p = txt(d, "principal"); for mut l in b.consultar(d, &json!({"n": n, "inativos": true, "ordem": [{"coluna": "_modificado", "desc": true}]}))?.linhas { super::sistema_txt(&mut l); o.push(json!({"tabela": d["nome"], "rotulo": d["rotulo"], "icone": d["icone"], "id": l["_id"], "assunto": l["_texto"][p], "aberta": l["_ativo"], "quando": l["_modificado"], "quando_texto": l["_texto"]["_modificado"]})) } }
    o.sort_by(|x, y| txt(y, "quando").cmp(txt(x, "quando"))); o.truncate(n as usize); Ok(json!({"itens": o}))
}
