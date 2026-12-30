//! Desenho com a IA local: várias tabelas ligadas, fórmula e exibição a partir de uma frase.
//! A IA só propõe. O que ela escreve passa pela mesma conferência de quem digita, e nada é gravado sem o aceite.
use super::banco::{coluna, lista, norm, slug, Bd};
use crate::{ia::{self, Op}, txt};
use anyhow::{bail, Result};
use serde_json::{json, Value};
use so_core::{s, Ctx};

const SIMPLES: &[&str] = &["texto", "longo", "inteiro", "decimal", "moeda", "percentual", "data", "datahora", "logico", "escolha", "email", "telefone", "url"];
fn frase<'a>(a: &'a Value, k: &str) -> Result<&'a str> { let f = s(a, k)?.trim(); if f.is_empty() { bail!("escreva o que você quer") } if f.chars().count() > 1000 { bail!("o pedido passa de 1.000 letras") } Ok(f) }

// ---------- tabelas ----------
/// Proposta de uma a cinco tabelas. `tamanho` decide quantas colunas; `relacoes` liga umas às outras.
pub fn ia_tabelas(c: &Ctx, a: &Value) -> Result<Value> {
    let de = frase(a, "descricao")?; let n = a["quantas"].as_i64().unwrap_or(1); if !(1..=5).contains(&n) { bail!("peça de 1 a 5 tabelas") }
    let cols = match txt(a, "tamanho") { "pequena" => 4, "" | "media" => 8, "grande" => 15, t => bail!("tamanho desconhecido: {t}. Use pequena, media ou grande") }; let liga = a["relacoes"] != false && n > 1;
    let sis = format!("Você projeta tabelas de um banco de dados em português. Responda só um JSON com até {n} tabela(s), cada uma com até {cols} colunas além da principal.{} Tipos de coluna: {}. Só 'escolha' tem opções.", if liga { " Em 'relacoes', 'de' é a tabela dos muitos registros e 'para' a tabela apontada (cada pedido tem um cliente: de Pedido para Cliente)." } else { " Deixe 'relacoes' vazia." }, SIMPLES.join(", "));
    let t = json!({"type": "string"}); let f = json!({"type": "object", "properties": {"tabelas": {"type": "array", "items": {"type": "object", "properties": {"rotulo": t, "plural": t, "principal": t, "colunas": {"type": "array", "items": {"type": "object", "properties": {"rotulo": t, "tipo": {"type": "string", "enum": SIMPLES}, "opcoes": {"type": "array", "items": t}}, "required": ["rotulo", "tipo"]}}}, "required": ["rotulo", "plural", "colunas"]}}, "relacoes": {"type": "array", "items": {"type": "object", "properties": {"de": t, "para": t}, "required": ["de", "para"]}}}, "required": ["tabelas", "relacoes"]});
    let r = ia::pede_json(c, &sis, de, f, &Op { temperatura: Some(0.2), ..Default::default() })?; arruma(&r, n as usize, cols, liga)
}
/// Só passa o que dá para criar: nomes únicos, tipos conhecidos e relações entre tabelas da proposta.
fn arruma(r: &Value, n: usize, cols: usize, liga: bool) -> Result<Value> {
    let (mut ts, mut nomes): (Vec<Value>, Vec<String>) = (vec![], vec![]); let curto = |v: &Value, k: &str| txt(v, k).trim().chars().take(60).collect::<String>();
    for t in lista(r, "tabelas") { if ts.len() >= n { break } let ro = curto(t, "rotulo"); let k = norm(&ro); if slug(&ro).is_empty() || nomes.contains(&k) { continue } let pr = Some(curto(t, "principal")).filter(|p| !slug(p).is_empty()).unwrap_or_else(|| "Nome".into()); let mut vi = vec![norm(&pr)]; let mut cs = vec![];
        for q in lista(t, "colunas") { if cs.len() >= cols { break } let cr = curto(q, "rotulo"); if slug(&cr).is_empty() || vi.contains(&norm(&cr)) { continue } vi.push(norm(&cr)); let tp = SIMPLES.iter().find(|x| **x == txt(q, "tipo")).copied().unwrap_or("texto"); let mut op: Vec<&str> = vec![]; for o in lista(q, "opcoes").iter().filter_map(Value::as_str).map(str::trim).filter(|o| !o.is_empty()) { if !op.iter().any(|x| norm(x) == norm(o)) { op.push(o) } } cs.push(if tp == "escolha" && !op.is_empty() { json!({"rotulo": cr, "tipo": tp, "opcoes": op}) } else { json!({"rotulo": cr, "tipo": if tp == "escolha" { "texto" } else { tp }}) }) }
        let pl = curto(t, "plural"); ts.push(json!({"rotulo": ro, "plural": if pl.is_empty() { format!("{ro}s") } else { pl }, "principal": pr, "colunas": cs})); nomes.push(k) }
    if ts.is_empty() { bail!("a IA local não propôs nenhuma tabela. Tente descrever de outro jeito") }
    let mut rs: Vec<Value> = vec![]; if liga { for x in lista(r, "relacoes") { let q = |k: &str| nomes.iter().position(|t| *t == norm(txt(x, k))); if let (Some(d), Some(p)) = (q("de"), q("para")) { let v = json!({"de": ts[d]["rotulo"], "para": ts[p]["rotulo"]}); if d != p && !rs.contains(&v) { rs.push(v) } } } }
    Ok(json!({"tabelas": ts, "relacoes": rs}))
}
/// Cria as tabelas aceitas e depois as pesquisas entre elas. Se uma falhar, nenhuma das novas fica.
pub fn tabelas_criar(c: &Ctx, a: &Value) -> Result<Value> {
    let l = lista(a, "tabelas"); if l.is_empty() || l.len() > 5 { bail!("mande de 1 a 5 tabelas") } let mut feitas: Vec<(String, String)> = vec![];
    let mut faz = || -> Result<()> {
        for t in l { let r = super::tabela_salvar(c, &json!({"rotulo": t["rotulo"], "plural": t["plural"], "principal": t["principal"], "colunas": t["colunas"]}))?; feitas.push((norm(txt(t, "rotulo")), txt(&r, "nome").to_owned())) }
        for r in lista(a, "relacoes") { let q = |k: &str| feitas.iter().find(|f| f.0 == norm(txt(r, k))).map(|f| f.1.clone()); let (Some(d), Some(p)) = (q("de"), q("para")) else { bail!("a relação cita uma tabela que não está na lista") }; super::coluna_salvar(c, &json!({"tabela": d, "coluna": {"rotulo": r["para"], "tipo": "pesquisa", "tabela": p}}))?; } Ok(())
    };
    if let Err(e) = faz() { for (_, n) in feitas.iter().rev() { let _ = super::tabela_excluir(c, &json!({"tabela": n, "confirmar": true})); } return Err(e) }
    Ok(json!({"tabelas": feitas.into_iter().map(|f| f.1).collect::<Vec<_>>()}))
}

// ---------- fórmula ----------
const FUNCOES: &str = "If(cond, a, b), Switch(x, v1, r1, padrão), And, Or, Not, IsBlank, Coalesce, Round(n, casas), Abs, Max, Min, Mod, Sqrt, Power, Left, Right, Mid, Len, Upper, Lower, Proper, Trim, Concatenate, Substitute, Text(valor, \"formato\"), DateAdd(data, n, TimeUnit.Days), DateDiff(data1, data2, TimeUnit.Days), Year, Month, Day, Today(), Now()";
/// Uma fórmula que já calcula: se a primeira tentativa der erro, a IA recebe o erro e tenta mais uma vez.
pub fn ia_formula(c: &Ctx, a: &Value) -> Result<Value> {
    let fr = frase(a, "frase")?; let t = s(a, "tabela")?; let sis = { let b = Bd::abrir(c)?; let d = b.def(t)?; let l: Vec<String> = lista(&d, "colunas").iter().filter(|c| !matches!(txt(c, "tipo"), "arquivo" | "imagem" | "partes" | "multipla")).take(80).map(|c| format!("{} | {} | {}", txt(c, "nome"), txt(c, "rotulo"), txt(c, "tipo"))).collect(); format!("Você escreve fórmulas de coluna. Responda só um JSON {{\"formula\":\"...\"}}. Use o nome da coluna sem aspas, texto entre aspas duplas, & para juntar textos, ponto nas casas decimais.\nFunções: {FUNCOES}.\nColunas (nome | rótulo | tipo):\n{}", l.join("\n")) };
    let fo = json!({"type": "object", "properties": {"formula": {"type": "string"}}, "required": ["formula"]}); let op = Op { temperatura: Some(0.0), ..Default::default() }; let mut ped = fr.to_owned(); let mut erro = None;
    for _ in 0..2 { let r = ia::pede_json(c, &sis, &ped, fo.clone(), &op)?; let f = txt(&r, "formula").trim().trim_start_matches('=').trim().to_owned(); if f.is_empty() { continue } match super::conferir_formula(c, &json!({"tabela": t, "formula": f})) { Ok(v) => return Ok(json!({"formula": f, "texto": v["texto"], "aviso": v["aviso"]})), Err(e) => { ped = format!("{fr}\nA fórmula {f} deu erro: {e:#}. Corrija."); erro = Some((f, e)) } } }
    match erro { Some((f, e)) => bail!("a IA sugeriu {f}, mas ela não calcula: {e:#}"), None => bail!("a IA local não sugeriu nenhuma fórmula. Cite as colunas pelo nome") }
}

// ---------- exibição ----------
/// Colunas, na ordem, para uma exibição descrita em uma frase.
pub fn ia_exibicao(c: &Ctx, a: &Value) -> Result<Value> {
    let fr = frase(a, "frase")?; let b = Bd::abrir(c)?; let d = b.def(s(a, "tabela")?)?; let l: Vec<&Value> = lista(&d, "colunas").iter().filter(|c| !matches!(txt(c, "tipo"), "arquivo" | "imagem") && c["pesquisavel"] != false).take(80).collect(); let ns: Vec<&str> = l.iter().map(|c| txt(c, "nome")).collect();
    let sis = format!("Você escolhe as colunas de uma lista de {}. Responda só um JSON com 'colunas' (de 2 a 8 nomes, na ordem) e 'nome' (título curto da lista).\nColunas (nome | rótulo):\n{}", txt(&d, "plural"), l.iter().map(|c| format!("{} | {}", txt(c, "nome"), txt(c, "rotulo"))).collect::<Vec<_>>().join("\n"));
    let r = ia::pede_json(c, &sis, fr, json!({"type": "object", "properties": {"nome": {"type": "string"}, "colunas": {"type": "array", "items": {"type": "string", "enum": ns}}}, "required": ["colunas"]}), &Op { temperatura: Some(0.0), ..Default::default() })?;
    let mut o: Vec<String> = vec![]; for x in lista(&r, "colunas").iter().filter_map(Value::as_str) { let Some(k) = coluna(&d, x).ok().or_else(|| l.iter().copied().find(|c| norm(txt(c, "rotulo")) == norm(x))) else { continue }; let n = txt(k, "nome").to_owned(); if ns.contains(&n.as_str()) && !o.contains(&n) { o.push(n) } } if o.is_empty() { bail!("a IA local não escolheu nenhuma coluna desta tabela") } let p = txt(&d, "principal").to_owned(); if !o.contains(&p) { o.insert(0, p) } o.truncate(12);
    Ok(json!({"nome": txt(&r, "nome").trim().chars().take(100).collect::<String>(), "colunas": o}))
}
