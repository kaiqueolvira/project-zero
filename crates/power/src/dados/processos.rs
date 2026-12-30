//! Fluxos de processo de negócio: estágios com passos, ramos por condição, vários por registro e várias tabelas.
//! Definição em `def.processos`: {id, nome, logico, descricao, estado, inicio, nos, globais}. Nó: estágio
//! {id, tipo:'estagio', nome, categoria, tabela, relacao, passos, ao_entrar, ao_sair, prox} ou condição {id, tipo:'condicao', juncao, condicoes, sim, nao}.
//! Dois nós que apontam para o mesmo próximo juntam os ramos.
use super::{atual, banco::{self, agora, arr, coluna, lista, norm, slug, Bd, Def}, guarda, origem, tab};
use crate::{novo_id, txt};
use anyhow::{anyhow, bail, Result};
use rusqlite::{params, OptionalExtension};
use serde_json::{json, Map, Value};
use so_core::{s, Ctx};
use std::collections::HashSet;

pub const ATIVOS: usize = 10; pub const ESTAGIOS: usize = 30; pub const PASSOS: usize = 30; pub const TABELAS: usize = 5; const RAMOS: usize = 10;
fn prepara(b: &Bd) -> Result<()> { b.c.execute_batch("CREATE TABLE IF NOT EXISTS _processos(id TEXT PRIMARY KEY, processo TEXT, tabela TEXT, registro TEXT, estado TEXT, atual TEXT, caminho TEXT, avisos TEXT, criado TEXT, mudou TEXT); CREATE UNIQUE INDEX IF NOT EXISTS _proc_i ON _processos(processo, registro)")?; Ok(()) }
fn no<'a>(p: &'a Value, id: &str) -> Option<&'a Value> { lista(p, "nos").iter().find(|n| txt(n, "id") == id) }
fn estagios(p: &Value) -> impl Iterator<Item = &Value> { lista(p, "nos").iter().filter(|n| txt(n, "tipo") == "estagio") }
fn saidas(n: &Value) -> Vec<(&'static str, &str)> { if txt(n, "tipo") == "condicao" { vec![("sim", txt(n, "sim")), ("nao", txt(n, "nao"))] } else { vec![("prox", txt(n, "prox"))] } }
fn fluxos_ctx(c: &Ctx) -> Ctx { Ctx { dir: c.dir.parent().unwrap_or(&c.dir).join("fluxos"), headless: c.headless } }

// ---------- definição ----------
/// Tudo que impede o processo de ser ativado, com o nó onde está.
pub fn valida(c: &Ctx, b: &Bd, d: &Def, p: &Value) -> Vec<Value> {
    let mut o = vec![]; let mut erro = |no: &str, m: String| o.push(json!({"no": no, "mensagem": m})); let fl = crate::loja::Loja::new(&fluxos_ctx(c)); let t0 = txt(d, "nome");
    if txt(p, "nome").trim().is_empty() { erro("", "dê um nome ao processo".into()) } if txt(p, "descricao").chars().count() > 2000 { erro("", "a descrição vai até 2.000 caracteres".into()) }
    let n = estagios(p).count(); if n == 0 { erro("", "o processo precisa de pelo menos um estágio".into()); return o } if n > ESTAGIOS { erro("", format!("são até {ESTAGIOS} estágios; há {n}")) }
    match no(p, txt(p, "inicio")) { None => { erro("", "não há por onde começar".into()); return o } Some(x) if txt(x, "tipo") != "estagio" => erro(txt(x, "id"), "o processo começa com um estágio, não com uma condição".into()), Some(x) if txt(x, "tabela") != t0 => erro(txt(x, "id"), "o primeiro estágio usa a tabela do processo".into()), _ => {} }
    let ts: HashSet<&str> = estagios(p).map(|e| txt(e, "tabela")).collect(); if ts.len() > TABELAS { erro("", format!("um processo usa até {TABELAS} tabelas; há {}", ts.len())) }
    for (k, r) in [("ativar", "ao ativar"), ("concluir", "ao concluir"), ("abandonar", "ao abandonar")] { let f = txt(&p["globais"], k); if !f.is_empty() && !fl.existe(f) { erro("", format!("o fluxo “{f}” ({r}) não existe")) } }
    let mut nomes = HashSet::new(); let mut vistos = HashSet::new();
    // anda por todos os ramos; cada nó é conferido com o estágio que vem antes dele
    fn anda(p: &Value, id: &str, antes: &str, trilha: &mut Vec<String>, ramos: usize, usa: &mut dyn FnMut(&Value, &str, usize), laco: &mut Vec<String>) { let Some(n) = no(p, id) else { return }; if trilha.iter().any(|t| t == id) { laco.push(id.to_owned()); return } let cond = txt(n, "tipo") == "condicao"; let r = ramos + cond as usize; usa(n, antes, r); if r > RAMOS + 1 { return } trilha.push(id.to_owned()); for (_, q) in saidas(n) { anda(p, q, if cond { antes } else { id }, trilha, r, usa, laco) } trilha.pop(); }
    let mut pares: Vec<(Value, String, usize)> = vec![]; let mut laco = vec![]; anda(p, txt(p, "inicio"), "", &mut vec![], 0, &mut |n, a, r| { let k = (n.clone(), a.to_owned(), r); if !pares.contains(&k) { pares.push(k) } }, &mut laco);
    for l in laco { erro(&l, "o caminho volta para trás e formaria um laço".into()) }
    for (n, antes, r) in &pares { let id = txt(n, "id"); let ant = no(p, antes); let novo = vistos.insert(id.to_owned());
        if txt(n, "tipo") == "condicao" {
            if *r > RAMOS && novo { erro(id, format!("são até {RAMOS} condições em sequência")) } let cs = lista(n, "condicoes"); if novo { if cs.is_empty() { erro(id, "a condição não tem regra".into()) } if cs.iter().any(|c| c["condicoes"].is_array()) { erro(id, "a condição usa só E ou só OU, sem grupos".into()) } if txt(n, "sim").is_empty() && txt(n, "nao").is_empty() { erro(id, "a condição não leva a nenhum estágio".into()) } }
            if let Some(a) = ant { match b.def(txt(a, "tabela")) { Ok(da) => for c in cs { let k = txt(c, "coluna"); let Ok(col) = coluna(&da, k) else { erro(id, format!("a coluna “{k}” não existe em {}", txt(&da, "rotulo"))); continue }; if !lista(a, "passos").iter().any(|s| txt(s, "coluna") == txt(col, "nome")) { erro(id, format!("“{}” não é um passo do estágio “{}”, que vem antes", txt(col, "rotulo"), txt(a, "nome"))) } }, Err(_) => {} } }
            continue
        }
        let nome = txt(n, "nome").trim(); if !antes.is_empty() { if let Some(a) = ant { let (ta, tn) = (txt(a, "tabela"), txt(n, "tabela")); if ta != tn && relacao(b, ta, tn, txt(n, "relacao")).is_err() { erro(id, format!("escolha a relação entre “{}” e “{nome}”", txt(a, "nome"))) } } }
        if !novo { continue } if nome.is_empty() { erro(id, "o estágio precisa de nome".into()) } else if !nomes.insert(norm(nome)) { erro(id, format!("há dois estágios chamados “{nome}”")) }
        let Ok(dt) = b.def(txt(n, "tabela")) else { erro(id, format!("a tabela “{}” não existe", txt(n, "tabela"))); continue }; let ps = lista(n, "passos"); if ps.is_empty() { erro(id, format!("o estágio “{nome}” precisa de pelo menos um passo")) } if ps.len() > PASSOS { erro(id, format!("são até {PASSOS} passos por estágio")) }
        for s in ps { match txt(s, "tipo") { "" | "coluna" => { let k = txt(s, "coluna"); match coluna(&dt, k) { Err(_) => erro(id, format!("o passo “{}” precisa de uma coluna", txt(s, "rotulo"))), Ok(c) if s["obrigatorio"] == true && matches!(txt(c, "tipo"), "formula" | "acumulada" | "autonumeracao") => erro(id, format!("“{}” é calculada e não pode ser obrigatória", txt(c, "rotulo"))), _ => {} } } "acao" | "fluxo" => { let f = txt(s, "fluxo"); if f.is_empty() || !fl.existe(f) { erro(id, format!("o passo “{}” precisa de um fluxo que exista", txt(s, "rotulo"))) } } x => erro(id, format!("passo desconhecido: {x}")) } }
        for k in ["ao_entrar", "ao_sair"] { let f = txt(n, k); if !f.is_empty() && !fl.existe(f) { erro(id, format!("o fluxo “{f}” não existe")) } }
    }
    for n in lista(p, "nos") { if !vistos.contains(txt(n, "id")) { o.push(json!({"no": n["id"], "mensagem": format!("“{}” está solto: nada leva até ele", if txt(n, "nome").is_empty() { "Condição" } else { txt(n, "nome") })})) } } o
}
/// Coluna que liga duas tabelas do processo. `true` = a pesquisa está na tabela seguinte (1:N); `false` = na anterior (N:1).
fn relacao(b: &Bd, de: &str, para: &str, rel: &str) -> Result<(bool, String)> {
    let (lado, col) = rel.split_once(':').ok_or_else(|| anyhow!("relação não escolhida"))?; let (t, alvo, f) = match lado { "filho" => (para, de, true), "pai" => (de, para, false), _ => bail!("relação inválida: {rel}") }; let d = b.def(t)?; let c = coluna(&d, col)?; if txt(c, "tipo") != "pesquisa" || txt(c, "tabela") != alvo { bail!("“{}” não liga as duas tabelas", txt(c, "rotulo")) } Ok((f, txt(c, "nome").to_owned()))
}
/// As relações possíveis entre duas tabelas, para a tela oferecer.
pub fn processo_relacoes(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let (x, y) = (b.def(s(a, "de")?)?, b.def(s(a, "para")?)?); let mut o = vec![]; for (l, d, e) in [("filho", &y, &x), ("pai", &x, &y)] { for k in lista(d, "colunas") { if txt(k, "tipo") == "pesquisa" && k["tabela"] == e["nome"] { o.push(json!({"id": format!("{l}:{}", txt(k, "nome")), "rotulo": format!("{} › {}", txt(d, "rotulo"), txt(k, "rotulo"))})) } } } Ok(json!(o))
}
fn arruma(b: &Bd, d: &Def, x: &mut Value) -> Result<()> {
    if txt(x, "nome").trim().is_empty() { bail!("dê um nome ao processo") } if txt(x, "logico").is_empty() { x["logico"] = json!(slug(txt(x, "nome"))) } if !matches!(txt(x, "estado"), "ativo" | "rascunho") { x["estado"] = json!("rascunho") } let t = txt(d, "nome").to_owned();
    if lista(d, "processos").iter().any(|p| p["id"] != x["id"] && crate::fx::igual(txt(p, "nome"), txt(x, "nome"))) { bail!("já existe um processo com esse nome nesta tabela") }
    if lista(x, "nos").is_empty() { let id = novo_id("n"); x["inicio"] = json!(id); let p = lista(d, "colunas").iter().find(|c| c["nome"] == d["principal"]).cloned().unwrap_or(Value::Null); x["nos"] = json!([{"id": id, "tipo": "estagio", "nome": "Novo estágio", "tabela": t, "passos": [{"tipo": "coluna", "rotulo": p["rotulo"], "coluna": p["nome"], "obrigatorio": false}]}]) }
    let mut ids = HashSet::new(); for n in arr(x, "nos") { if txt(n, "id").is_empty() { n["id"] = json!(novo_id("n")) } if !ids.insert(txt(n, "id").to_owned()) { bail!("dois nós com o mesmo id") } if !matches!(txt(n, "tipo"), "estagio" | "condicao") { bail!("nó desconhecido: {}", txt(n, "tipo")) } if txt(n, "tipo") == "estagio" { if txt(n, "tabela").is_empty() { n["tabela"] = json!(t) } let dt = b.def(txt(n, "tabela"))?; n["tabela"] = dt["nome"].clone(); for s in arr(n, "passos") { if matches!(txt(s, "tipo"), "" | "coluna") { s["tipo"] = json!("coluna"); if let Ok(c) = coluna(&dt, txt(s, "coluna")) { s["coluna"] = c["nome"].clone(); if txt(s, "rotulo").trim().is_empty() { s["rotulo"] = c["rotulo"].clone() } } } } } }
    let ruim = lista(x, "nos").iter().flat_map(saidas).find(|(_, q)| !q.is_empty() && !ids.contains(*q)).map(|q| q.1.to_owned()); if let Some(r) = ruim { bail!("ligação para um nó que não existe: {r}") } if no(x, txt(x, "inicio")).is_none() { x["inicio"] = lista(x, "nos")[0]["id"].clone() } Ok(())
}
pub fn processo_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    super::avancado::recusa(&tab(&Bd::abrir(c)?, a)?, "processo de negócio")?;
    let b = Bd::abrir(c)?; b.tudo(|b| { let mut d = tab(b, a)?; let mut x = atual(&d, "processos", &a["processo"]); arruma(b, &d, &mut x)?; if txt(&x, "estado") == "ativo" { liga(c, b, &d, &x)? } guarda(b, &mut d, "processos", x, "p") })
}
fn liga(c: &Ctx, b: &Bd, d: &Def, x: &Value) -> Result<()> { let p = valida(c, b, d, x); if !p.is_empty() { bail!("{}", p.iter().map(|p| txt(p, "mensagem")).collect::<Vec<_>>().join("; ")) } if lista(d, "processos").iter().filter(|p| txt(p, "estado") == "ativo" && p["id"] != x["id"]).count() >= ATIVOS { bail!("são até {ATIVOS} processos ativos por tabela: desative um antes") } Ok(()) }
pub fn processo_validar(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let d = tab(&b, a)?; let p = valida(c, &b, &d, &atual(&d, "processos", &a["processo"])); Ok(json!({"ok": p.is_empty(), "problemas": p})) }
pub fn processo_ativar(c: &Ctx, a: &Value) -> Result<Value> { let v = a["ativo"].as_bool().unwrap_or(true); processo_salvar(c, &json!({"tabela": a["tabela"], "processo": {"id": s(a, "id")?, "estado": if v { "ativo" } else { "rascunho" }}})) }
pub fn processos_ordem(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; b.tudo(|b| { let mut d = tab(b, a)?; let ids: Vec<&str> = lista(a, "ids").iter().filter_map(Value::as_str).collect(); if let Some(i) = ids.iter().find(|i| !lista(&d, "processos").iter().any(|f| txt(f, "id") == **i)) { bail!("não encontrado: {i}") } arr(&mut d, "processos").sort_by_key(|f| ids.iter().position(|i| *i == txt(f, "id")).unwrap_or(usize::MAX)); b.grava_def(&d)?; Ok(json!({"ok": true})) }) }
pub fn processo_excluir(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; prepara(&b)?; b.tudo(|b| { let mut d = tab(b, a)?; let id = s(a, "id")?; let l = arr(&mut d, "processos"); let n = l.len(); if l.iter().any(|x| txt(x, "id") == id && txt(x, "estado") == "ativo") { bail!("desative o processo antes de excluir") } l.retain(|x| txt(x, "id") != id); if l.len() == n { bail!("não encontrado: {id}") } b.c.execute("DELETE FROM _processos WHERE processo = ?", [id])?; b.grava_def(&d)?; Ok(json!({"ok": true})) })
}

// ---------- registro ----------
#[derive(Clone)] struct Inst { id: String, processo: String, tabela: String, registro: String, estado: String, atual: String, caminho: Vec<Value>, avisos: Vec<Value>, criado: String }
const COLS: &str = "id, processo, tabela, registro, estado, atual, caminho, avisos, criado";
fn linha(r: &rusqlite::Row) -> rusqlite::Result<Inst> { let j = |i: usize| -> rusqlite::Result<Vec<Value>> { Ok(serde_json::from_str(&r.get::<_, String>(i)?).unwrap_or_default()) }; Ok(Inst { id: r.get(0)?, processo: r.get(1)?, tabela: r.get(2)?, registro: r.get(3)?, estado: r.get(4)?, atual: r.get(5)?, caminho: j(6)?, avisos: j(7)?, criado: r.get(8)? }) }
fn insts(b: &Bd, reg: &str) -> Result<Vec<Inst>> { if reg.is_empty() || !reg.bytes().all(|x| x.is_ascii_alphanumeric() || x == b'-') { bail!("registro inválido") } let mut q = b.c.prepare(&format!("SELECT {COLS} FROM _processos WHERE registro = ?1 OR caminho LIKE ?2 ORDER BY mudou DESC, rowid DESC"))?; let v = q.query_map([reg.to_owned(), format!("%\"registro\":\"{reg}\"%")], linha)?.collect::<rusqlite::Result<Vec<_>>>()?; Ok(v) }
fn poe(b: &Bd, i: &Inst) -> Result<()> { b.c.execute("INSERT OR REPLACE INTO _processos VALUES(?,?,?,?,?,?,?,?,?,?)", params![i.id, i.processo, i.tabela, i.registro, i.estado, i.atual, json!(i.caminho).to_string(), json!(i.avisos).to_string(), i.criado, chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S%.6f").to_string()])?; b.avisa(); Ok(()) }
fn processo<'a>(d: &'a Def, id: &str) -> Result<&'a Value> { lista(d, "processos").iter().find(|p| txt(p, "id") == id || crate::fx::igual(txt(p, "nome"), id)).ok_or_else(|| anyhow!("processo não encontrado: {id}")) }
fn comeca(p: &Value, t: &str, r: &str) -> Inst { let e = txt(p, "inicio"); Inst { id: novo_id("i"), processo: txt(p, "id").into(), tabela: t.into(), registro: r.into(), estado: "ativo".into(), atual: e.into(), caminho: vec![json!({"estagio": e, "tabela": t, "registro": r, "entrou": agora()})], avisos: vec![], criado: agora() } }
/// Próximo estágio a partir de um nó, seguindo as condições com os valores do registro.
fn segue(d: &Def, p: &Value, r: &Map<String, Value>, de: &str) -> Result<Option<String>> { let mut x = de.to_owned(); for _ in 0..200 { let Some(n) = no(p, &x) else { return Ok(None) }; if txt(n, "tipo") == "estagio" { return Ok(Some(x)) } x = txt(n, if banco::passa(d, &json!(r), n)? { "sim" } else { "nao" }).to_owned() } bail!("o processo tem um laço") }
fn falta(d: &Def, e: &Value, r: &Map<String, Value>) -> Vec<String> { lista(e, "passos").iter().filter(|s| s["obrigatorio"] == true && txt(s, "tipo") == "coluna").filter(|s| { let v = r.get(txt(s, "coluna")).unwrap_or(&Value::Null); let l = coluna(d, txt(s, "coluna")).is_ok_and(|c| txt(c, "tipo") == "logico"); if l { *v != json!(true) && *v != json!(1) } else { v.is_null() || v.as_str() == Some("") || v.as_array().is_some_and(Vec::is_empty) } }).map(|s| txt(s, "rotulo").to_owned()).collect() }
fn parada(i: &Inst) -> &Value { i.caminho.last().unwrap_or(&Value::Null) }
fn roda(c: &Ctx, i: &mut Inst, p: &Value, e: &Value, fluxo: &str, quando: &str) {
    if fluxo.is_empty() { return } let q = parada(i); let en = json!({"registro": q["registro"], "tabela": q["tabela"], "estagio": e["nome"], "processo": p["nome"], "quando": quando});
    match crate::fluxos::executar(&fluxos_ctx(c), &json!({"fluxo": fluxo, "entradas": en, "esperar_s": 0})) { Ok(r) => i.avisos.push(json!({"quando": agora(), "fluxo": fluxo, "momento": quando, "execucao": r["id"]})), Err(x) => i.avisos.push(json!({"quando": agora(), "fluxo": fluxo, "momento": quando, "erro": x.to_string()})) } if i.avisos.len() > 50 { i.avisos.remove(0); }
}
fn dias(t: &str) -> i64 { crate::fluxos::expr::data(&json!(t)).map(|d| (crate::fluxos::expr::data(&json!(agora())).unwrap_or(d) - d).floor() as i64).unwrap_or(0) }
fn mostra(b: &Bd, p: &Value, i: &Inst, existe: bool) -> Result<Value> {
    let ids: Vec<&str> = i.caminho.iter().map(|x| txt(x, "estagio")).collect(); let pos = ids.iter().position(|x| *x == i.atual).unwrap_or(0); let mut tr: Vec<(String, Value)> = i.caminho.iter().map(|x| (txt(x, "estagio").to_owned(), x.clone())).collect();
    // o que vem depois é previsto com os valores de agora
    let q = parada(i); if let Some(e) = no(p, txt(q, "estagio")) { if let Ok(d) = b.def(txt(q, "tabela")) { if let Ok(r) = b.ler(&d, txt(q, "registro")) { let mut x = txt(e, "prox").to_owned(); let mut r = Some((d, r)); while let Some(n) = no(p, &x) { if tr.len() > ESTAGIOS { break } if txt(n, "tipo") == "estagio" { if tr.iter().any(|t| t.0 == x) { break } if r.as_ref().is_some_and(|r| r.0["nome"] != n["tabela"]) { r = None } tr.push((x.clone(), Value::Null)); x = txt(n, "prox").to_owned() } else { x = txt(n, if match &r { Some((d, r)) => banco::passa(d, &json!(r), n)?, None => false } { "sim" } else { "nao" }).to_owned() } } } } }
    let es = tr.iter().enumerate().filter_map(|(k, (id, x))| { let n = no(p, id)?; let feito = !x.is_null(); let mut v = json!({"id": id, "nome": n["nome"], "categoria": n["categoria"], "tabela": n["tabela"], "situacao": if i.estado != "ativo" && feito { txt(&json!({"e": i.estado}), "e").to_owned() } else if k == pos { "atual".into() } else if feito { "feito".into() } else { "depois".into() }}); if feito { let t = b.def(txt(n, "tabela")).ok(); let r = t.as_ref().and_then(|t| b.ler(t, txt(x, "registro")).ok()); v["registro"] = x["registro"].clone(); v["entrou"] = x["entrou"].clone(); v["dias"] = json!(dias(txt(x, "entrou"))); v["passos"] = json!(lista(n, "passos").iter().map(|s| { let mut s = s.clone(); if let (Some(t), Some(r)) = (&t, &r) { if let Ok(c) = coluna(t, txt(&s, "coluna")) { s["col"] = c.clone(); s["valor"] = r.get(txt(c, "nome")).cloned().unwrap_or(Value::Null); s["texto"] = r["_texto"][txt(c, "nome")].clone() } } s }).collect::<Vec<_>>()); if let (Some(t), Some(r)) = (&t, &r) { v["falta"] = json!(falta(t, n, r)) } } else { v["passos"] = n["passos"].clone() } Some(v) }).collect::<Vec<_>>();
    Ok(json!({"processo": p["id"], "nome": p["nome"], "estado": i.estado, "atual": i.atual, "estagios": es, "ultimo": pos + 1 == es.len(), "dias": dias(&i.criado), "avisos": i.avisos, "tabela": i.tabela, "registro": i.registro, "comecou": existe}))
}
/// O que a barra do formulário mostra: o processo em uso e os outros que valem para o registro.
pub fn processo_do_registro(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; prepara(&b)?; let d = tab(&b, a)?; let r = s(a, "registro")?; b.ler(&d, r)?; ve(&b, &d, r, txt(a, "processo")) }
fn ve(b: &Bd, d: &Def, r: &str, quer: &str) -> Result<Value> {
    let l = insts(b, r)?; let mut ops = vec![]; let mut achado = None; for i in &l { let Ok(t) = b.def(&i.tabela) else { continue }; let Ok(p) = processo(&t, &i.processo) else { continue }; if txt(p, "estado") != "ativo" { continue } ops.push(json!({"id": p["id"], "nome": p["nome"], "estado": i.estado})); if achado.is_none() && (quer.is_empty() || txt(p, "id") == quer) { achado = Some(mostra(b, p, i, true)?) } }
    for p in lista(d, "processos").iter().filter(|p| txt(p, "estado") == "ativo") { if ops.iter().any(|o| o["id"] == p["id"]) { continue } ops.push(json!({"id": p["id"], "nome": p["nome"], "estado": null})); if achado.is_none() && (quer.is_empty() || txt(p, "id") == quer) { achado = Some(mostra(b, p, &comeca(p, txt(d, "nome"), r), false)?) } }
    Ok(json!({"processo": achado, "opcoes": ops}))
}
pub fn processo_mover(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; prepara(&b)?; let d = tab(&b, a)?; let reg = s(a, "registro")?.to_owned(); b.ler(&d, &reg)?; let faz = s(a, "faz")?; let quer = txt(a, "processo");
    let achou = insts(&b, &reg)?.into_iter().find(|i| quer.is_empty() || i.processo == quer); let novo = achou.is_none(); let mut i = match achou { Some(i) => i, None => { let p = if quer.is_empty() { lista(&d, "processos").iter().find(|p| txt(p, "estado") == "ativo").ok_or_else(|| anyhow!("esta tabela não tem processo ativo"))? } else { processo(&d, quer)? }; comeca(p, txt(&d, "nome"), &reg) } };
    let raiz = b.def(&i.tabela)?; let p = processo(&raiz, &i.processo)?.clone(); if txt(&p, "estado") != "ativo" { bail!("o processo “{}” não está ativo", txt(&p, "nome")) } let g = |k: &str| txt(&p["globais"], k).to_owned();
    if novo { let e = no(&p, &i.atual).cloned().unwrap_or(Value::Null); roda(c, &mut i, &p, &e, &g("ativar"), "ativar"); roda(c, &mut i, &p, &e, txt(&e, "ao_entrar"), "entrar") }
    let pos = i.caminho.iter().position(|x| txt(x, "estagio") == i.atual).unwrap_or(0); let e = no(&p, &i.atual).cloned().ok_or_else(|| anyhow!("o estágio atual saiu do processo: comece de novo"))?; let onde = i.caminho[pos].clone(); if i.estado != "ativo" && !matches!(faz, "reativar" | "trocar") { bail!("o processo está {}: reative para continuar", i.estado) }
    let confere = |i: &Inst| -> Result<(Def, Map<String, Value>)> { let t = b.def(txt(&onde, "tabela"))?; let r = b.ler(&t, txt(&onde, "registro"))?; let f = falta(&t, &e, &r); if !f.is_empty() { bail!("para sair de “{}” preencha: {}", txt(no(&p, &i.atual).unwrap_or(&Value::Null), "nome"), f.join(", ")) } Ok((t, r)) };
    match faz {
        "trocar" => {}
        "proximo" => {
            let (t, r) = confere(&i)?; let q = segue(&t, &p, &r, txt(&e, "prox"))?.ok_or_else(|| anyhow!("este é o último estágio: use Concluir"))?; let n = no(&p, &q).cloned().unwrap_or(Value::Null); let (ta, tn) = (txt(&t, "nome").to_owned(), txt(&n, "tabela").to_owned());
            // já passou por ele e o caminho não mudou: só anda
            let volta = i.caminho.get(pos + 1).is_some_and(|x| txt(x, "estagio") == q); let destino = if volta { txt(&i.caminho[pos + 1], "registro").to_owned() } else if ta == tn { txt(&onde, "registro").to_owned() } else if let Some(x) = i.caminho.iter().find(|x| txt(x, "tabela") == tn) { txt(x, "registro").to_owned() } else {
                let (filho, col) = relacao(&b, &ta, &tn, txt(&n, "relacao"))?; let dn = b.def(&tn)?; let eu = txt(&onde, "registro").to_owned(); let v = txt(a, "vincular"); let id = if a["valores"].is_object() { let mut m = a["valores"].as_object().cloned().unwrap_or_default(); if filho { m.insert(col.clone(), json!(eu)); } let x = b.salvar(&dn, None, &m, origem())?; txt(&Value::Object(x), "_id").to_owned() } else if !v.is_empty() { b.ler(&dn, v)?; if filho { b.salvar(&dn, Some(v), &Map::from_iter([(col.clone(), json!(eu))]), origem())?; } v.to_owned() } else if !filho && r.get(&col).and_then(Value::as_str).is_some_and(|x| !x.is_empty()) { r[&col].as_str().unwrap_or("").to_owned() } else {
                    let ls = if filho { b.consultar(&dn, &json!({"filtro": {"condicoes": [{"coluna": col, "op": "=", "valor": eu}]}, "n": 50}))?.linhas } else { b.consultar(&dn, &json!({"n": 50}))?.linhas }; let ini = if filho { let k = coluna(&dn, &col)?; super::relacoes::ligado(&b, &dn, k, &eu)? } else { json!({}) };
                    return Ok(json!({"precisa": {"tabela": tn, "rotulo": dn["rotulo"], "estagio": n["nome"], "iniciais": ini, "registros": ls.iter().map(|m| json!({"id": m["_id"], "texto": m["_texto"][txt(&dn, "principal")]})).collect::<Vec<_>>()}})) };
                if !filho { b.salvar(&t, Some(&eu), &Map::from_iter([(col, json!(id))]), origem())?; } id };
            roda(c, &mut i, &p, &e, txt(&e, "ao_sair"), "sair"); if !volta { i.caminho.truncate(pos + 1); i.caminho.push(json!({"estagio": q, "tabela": tn, "registro": destino, "entrou": agora()})) } i.atual = q; roda(c, &mut i, &p, &n, txt(&n, "ao_entrar"), "entrar")
        }
        "anterior" => { if pos == 0 { bail!("este é o primeiro estágio") } i.atual = txt(&i.caminho[pos - 1], "estagio").into(); let n = no(&p, &i.atual).cloned().unwrap_or(Value::Null); roda(c, &mut i, &p, &e, txt(&e, "ao_sair"), "sair"); roda(c, &mut i, &p, &n, txt(&n, "ao_entrar"), "entrar") }
        "ir" => { let q = s(a, "estagio")?; if !i.caminho.iter().any(|x| txt(x, "estagio") == q) { bail!("só dá para ir a um estágio por onde o registro já passou") } if q != i.atual { i.atual = q.into(); let n = no(&p, q).cloned().unwrap_or(Value::Null); roda(c, &mut i, &p, &e, txt(&e, "ao_sair"), "sair"); roda(c, &mut i, &p, &n, txt(&n, "ao_entrar"), "entrar") } }
        "concluir" => { let (t, r) = confere(&i)?; if segue(&t, &p, &r, txt(&e, "prox"))?.is_some() { bail!("ainda há estágios pela frente") } roda(c, &mut i, &p, &e, txt(&e, "ao_sair"), "sair"); i.estado = "concluido".into(); roda(c, &mut i, &p, &e, &g("concluir"), "concluir") }
        "abandonar" => { i.estado = "abandonado".into(); roda(c, &mut i, &p, &e, &g("abandonar"), "abandonar") }
        "reativar" => { if i.estado == "ativo" { bail!("o processo já está em andamento") } i.estado = "ativo".into(); roda(c, &mut i, &p, &e, &g("ativar"), "ativar") }
        "acao" => { let k = a["passo"].as_u64().unwrap_or(u64::MAX) as usize; let st = lista(&e, "passos").get(k).filter(|s| matches!(txt(s, "tipo"), "acao" | "fluxo")).ok_or_else(|| anyhow!("este passo não executa nada"))?.clone(); let r = crate::fluxos::executar(&fluxos_ctx(c), &json!({"fluxo": st["fluxo"], "entradas": {"registro": onde["registro"], "tabela": onde["tabela"], "estagio": e["nome"], "processo": p["nome"]}, "esperar_s": 20}))?; i.avisos.push(json!({"quando": agora(), "fluxo": st["fluxo"], "momento": "passo", "execucao": r["id"], "estado": r["estado"]})) }
        x => bail!("faz é proximo, anterior, ir, concluir, abandonar, reativar, trocar ou acao, e não '{x}'"),
    }
    poe(&b, &i)?; let q = i.caminho.iter().find(|x| txt(x, "estagio") == i.atual).cloned().unwrap_or(Value::Null); let dq = b.def(txt(&q, "tabela"))?; let mut o = ve(&b, &dq, txt(&q, "registro"), &i.processo)?; o["abrir"] = json!({"tabela": q["tabela"], "registro": q["registro"]}); Ok(o)
}
/// Quantos registros há em cada estágio e em cada situação: serve ao funil.
pub fn processo_resumo(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; prepara(&b)?; let d = tab(&b, a)?; let p = processo(&d, s(a, "id")?)?; let mut q = b.c.prepare(&format!("SELECT {COLS} FROM _processos WHERE processo = ? ORDER BY mudou DESC"))?; let l = q.query_map([txt(p, "id")], linha)?.collect::<rusqlite::Result<Vec<_>>>()?; let ex: Vec<&Inst> = l.iter().filter(|i| b.c.query_row(&format!("SELECT 1 FROM t_{} WHERE id = ?", txt(&d, "nome")), [&i.registro], |_| Ok(())).optional().ok().flatten().is_some()).collect(); let n = |e: &str| ex.iter().filter(|i| i.estado == e).count(); let nomes = b.rotulos(&d, &ex.iter().map(|i| i.registro.clone()).collect::<Vec<_>>())?;
    Ok(json!({"total": ex.len(), "ativos": n("ativo"), "concluidos": n("concluido"), "abandonados": n("abandonado"), "estagios": estagios(p).map(|e| json!({"id": e["id"], "nome": e["nome"], "agora": ex.iter().filter(|i| i.estado == "ativo" && i.atual == txt(e, "id")).count(), "passaram": ex.iter().filter(|i| i.caminho.iter().any(|x| x["estagio"] == e["id"])).count()})).collect::<Vec<_>>(), "registros": ex.iter().take(200).map(|i| json!({"registro": i.registro, "nome": nomes.get(&i.registro), "estado": i.estado, "estagio": no(p, &i.atual).map(|e| e["nome"].clone()), "comecou": i.criado, "dias": dias(&i.criado)})).collect::<Vec<_>>()}))
}
