//! Apoio a quem monta o agente: comentários, referências de variável, código em texto, busca, publicação e conferência de cartões.
use super::{cartao, entende::exibicao, motor::{acha_no, conforme, esquema_de, todos, topico}, no_def, yaml};
use crate::{dados::banco::{agora, arr, lista, norm}, fx, loja::Loja, novo_id, txt};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{s, save, Ctx};
use std::path::PathBuf;

// ---------- nomes dentro de fórmulas ----------
/// Identificadores de uma fórmula com a posição, sem olhar dentro de textos entre aspas. Global.x e Sistema.x contam como um só.
fn idents(f: &str) -> Vec<(usize, usize)> {
    let b: Vec<(usize, char)> = f.char_indices().collect(); let fim = |i: usize| b.get(i).map_or(f.len(), |x| x.0); let (mut o, mut i) = (vec![], 0); let letra = |c: char| c.is_alphanumeric() || c == '_';
    while i < b.len() { let c = b[i].1; if matches!(c, '"' | '\'') { i += 1; while i < b.len() && b[i].1 != c { i += 1 } i += 1; continue } if c.is_alphabetic() || c == '_' { let a = i; while i < b.len() && letra(b[i].1) { i += 1 } let membro = b[..a].iter().rev().find(|x| !x.1.is_whitespace()).is_some_and(|x| x.1 == '.'); if matches!(&f[b[a].0..fim(i)], "Global" | "Sistema") && b.get(i).is_some_and(|x| x.1 == '.') { i += 1; while i < b.len() && letra(b[i].1) { i += 1 } } let campo = b[i..].iter().find(|x| !x.1.is_whitespace()).is_some_and(|x| x.1 == ':' ); if !membro && !campo { o.push((b[a].0, fim(i))) } continue } if letra(c) { while i < b.len() && letra(b[i].1) { i += 1 } continue } i += 1 } o
}
fn troca_fx(f: &str, de: &str, para: &str) -> String { let mut o = String::new(); let mut p = 0; for (a, b) in idents(f) { if fx::igual(&f[a..b], de) { o.push_str(&f[p..a]); o.push_str(para); p = b } } o + &f[p..] }
/// Aplica `f` às fórmulas de um texto: tudo depois do = inicial, ou o que está entre chaves.
fn nas_formulas(t: &str, f: &mut dyn FnMut(&str) -> String) -> String {
    if let Some(x) = t.strip_prefix('=') { return format!("={}", f(x)) } let c: Vec<char> = t.chars().collect(); let (mut o, mut i) = (String::new(), 0);
    while i < c.len() { if matches!(c[i], '{' | '}') && c.get(i + 1) == Some(&c[i]) { o.push(c[i]); o.push(c[i]); i += 2; continue } if c[i] != '{' { o.push(c[i]); i += 1; continue } let (mut j, mut n, mut a) = (i + 1, 1, false); while j < c.len() { match c[j] { '"' => a = !a, '{' if !a => n += 1, '}' if !a => { n -= 1; if n == 0 { break } } _ => {} } j += 1 } if j >= c.len() { o.extend(&c[i..]); break } o.push('{'); o.push_str(&f(&c[i + 1..j].iter().collect::<String>())); o.push('}'); i = j + 1 } o
}
#[derive(Clone, Copy, PartialEq)] enum Q { Var, Formula, Texto }
fn cond_m(c: &mut Value, f: &mut dyn FnMut(&mut String, Q)) { if let Value::String(x) = &mut c["formula"] { f(x, Q::Formula) } if c["itens"].is_array() { for x in arr(c, "itens") { cond_m(x, f) } } if let Some(Value::String(x)) = c.get_mut("a") { f(x, Q::Formula) } if let Some(Value::String(x)) = c.get_mut("b") { f(x, Q::Texto) } if c["formula"].is_null() { if let Some(m) = c.as_object_mut() { m.remove("formula"); } } }
fn fundo(v: &mut Value, f: &mut dyn FnMut(&mut String, Q)) { match v { Value::String(x) => f(x, Q::Texto), Value::Array(l) => l.iter_mut().for_each(|x| fundo(x, f)), Value::Object(m) => for (k, x) in m.iter_mut() { if k == "corpo" { if let Value::String(s) = x { if s.trim_start().starts_with('=') { f(s, Q::Texto) } } } else { fundo(x, f) } }, _ => {} } }
/// Passa por todo lugar de um nó onde pode haver variável: nome puro, fórmula ou texto com chaves.
fn lugares(n: &mut Value, f: &mut dyn FnMut(&mut String, Q)) {
    let d = no_def(txt(n, "tipo")); for p in d.map(|d| lista(d, "params")).unwrap_or(&[]) { let (k, t) = (txt(p, "nome"), txt(p, "tipo")); let Some(v) = n["params"].get_mut(k) else { continue }; match t { "var" => if let Value::String(x) = v { f(x, Q::Var) }, "formula" => if let Value::String(x) = v { f(x, if x.starts_with('=') { Q::Texto } else { Q::Formula }) }, "campos" => for c in v.as_array_mut().into_iter().flatten() { if let Value::String(x) = &mut c["var"] { f(x, Q::Var) } }, "mapa" if k == "saidas" => for x in v.as_object_mut().into_iter().flat_map(|m| m.values_mut()) { if let Value::String(x) = x { f(x, Q::Var) } }, "esquema" | "esquema_cartao" | "no" | "fontes" | "topicos" | "entidades" | "itens" => {}, "cartao" => if let Value::String(x) = v { if x.trim_start().starts_with('=') { f(x, Q::Texto) } }, _ => fundo(v, f) } }
    for r in n["ramos"].as_array_mut().into_iter().flatten() { if r["condicao"].is_object() { cond_m(&mut r["condicao"], f) } }
}
fn nos_m(l: &mut [Value], f: &mut dyn FnMut(&mut Value)) { for n in l { f(n); for r in n["ramos"].as_array_mut().into_iter().flatten() { if let Some(l) = r["acoes"].as_array_mut() { nos_m(l, f) } } } }
/// Troca o nome de uma variável em um tópico inteiro. Devolve quantos lugares mudaram.
pub fn renomeia(t: &mut Value, de: &str, para: &str) -> usize {
    let mut n = 0; let mut f = |x: &mut String, q: Q| { let y = match q { Q::Var => if fx::igual(x, de) { para.to_owned() } else { return }, Q::Formula => troca_fx(x, de, para), Q::Texto => nas_formulas(x, &mut |s| troca_fx(s, de, para)) }; if y != *x { *x = y; n += 1 } };
    if t["gatilho"]["condicao"].is_object() { cond_m(&mut t["gatilho"]["condicao"], &mut f) } for e in t["entradas"].as_array_mut().into_iter().flatten() { for k in ["valor", "pergunta", "repetir", "invalida", "falha_texto", "padrao"] { if let Some(Value::String(x)) = e.get_mut(k) { f(x, Q::Texto) } } if let Some(Value::String(x)) = e.get_mut("validar") { f(x, Q::Formula) } } if !para.contains('.') { for k in ["entradas", "saidas"] { for e in t[k].as_array_mut().into_iter().flatten() { if let Some(Value::String(x)) = e.get_mut("nome") { f(x, Q::Var) } } } }
    if let Some(l) = t["nos"].as_array_mut() { nos_m(l, &mut |x| lugares(x, &mut f)) } n
}
pub fn variavel_renomear(c: &Ctx, a: &Value) -> Result<Value> {
    super::no_topico(c, a, |t| { let (de, para) = (s(a, "antigo")?.trim().to_owned(), s(a, "nome")?.trim().to_owned()); if !super::nome_var(&para) { bail!("nome inválido: use letras, números e _") } let vs = super::motor::grava_vars(t); if !vs.iter().any(|v| fx::igual(v, &de)) { bail!("a variável '{de}' não existe neste tópico") } if !fx::igual(&de, &para) && !para.starts_with("Global.") && vs.iter().any(|v| fx::igual(v, &para)) { bail!("já existe a variável '{para}' neste tópico") } if para.starts_with("Global.") && ["entradas", "saidas"].iter().any(|k| lista(t, k).iter().any(|e| fx::igual(txt(e, "nome"), &de))) { bail!("uma entrada ou saída do tópico não pode virar global") } let n = renomeia(t, &de, &para); Ok(json!({"nome": para, "lugares": n})) }).and_then(|r| { if let Some(g) = txt(&r, "nome").strip_prefix("Global.") { super::edita(c, a, |d| { if !lista(d, "variaveis").iter().any(|v| fx::igual(txt(v, "nome"), g)) { let tp = topico(d, txt(a, "topico")).map(super::motor::vars_de).and_then(|l| l.into_iter().find(|x| fx::igual(&x.0, txt(&r, "nome")))).map(|x| x.1).unwrap_or_default(); let tp = match tp.as_str() { "numero" | "logico" | "tabela" | "registro" => tp, _ => "texto".into() }; arr(d, "variaveis").push(json!({"nome": g, "tipo": tp, "padrao": "", "descricao": ""})) } Ok(()) })? } Ok(r) })
}
/// Onde uma variável aparece: [{topico, topico_nome, id, no, grava}].
pub fn referencias(c: &Ctx, a: &Value) -> Result<Value> {
    let d = Loja::new(c).ler(super::ag(a)?)?; let v = s(a, "variavel")?.trim(); let so = if v.contains('.') { None } else { Some(topico(&d, s(a, "topico")?).ok_or_else(|| anyhow!("tópico não encontrado"))?["id"].clone()) }; let mut o = vec![];
    for t in lista(&d, "topicos") { if so.as_ref().is_some_and(|i| *i != t["id"]) { continue } let mut t2 = t.clone(); let tem = |x: &mut dyn FnMut(&mut dyn FnMut(&mut String, Q))| { let (mut n, mut g) = (0, false); x(&mut |s: &mut String, q: Q| { match q { Q::Var => if fx::igual(s, v) { n += 1; g = true }, Q::Formula => n += idents(s).iter().filter(|(a, b)| fx::igual(&s[*a..*b], v)).count(), Q::Texto => { let _ = nas_formulas(s, &mut |f| { n += idents(f).iter().filter(|(a, b)| fx::igual(&f[*a..*b], v)).count(); f.to_owned() }); } } }); (n, g) };
        if t2["gatilho"]["condicao"].is_object() { let mut cd = t2["gatilho"]["condicao"].take(); let (n, _) = tem(&mut |f| cond_m(&mut cd, f)); if n > 0 { o.push(json!({"topico": t["id"], "topico_nome": t["nome"], "id": "", "no": "Condição do gatilho", "grava": false})) } } for k in ["entradas", "saidas"] { if lista(t, k).iter().any(|e| fx::igual(txt(e, "nome"), v)) { o.push(json!({"topico": t["id"], "topico_nome": t["nome"], "id": "", "no": if k == "entradas" { "Entrada do tópico" } else { "Saída do tópico" }, "grava": k == "entradas"})) } }
        if let Some(l) = t2["nos"].as_array_mut() { nos_m(l, &mut |n| { let (id, nome) = (n["id"].clone(), n["nome"].clone()); let (k, g) = tem(&mut |f| lugares(n, f)); if k > 0 { o.push(json!({"topico": t["id"], "topico_nome": t["nome"], "id": id, "no": nome, "grava": g})) } }) } }
    Ok(json!(o))
}

// ---------- comentários ----------
pub fn comentario_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    super::no_topico(c, a, |t| {
        let x = txt(a, "texto").trim().to_owned(); if x.chars().count() > 4000 { bail!("o comentário passa de 4.000 letras") } let id = txt(a, "id"); if id.is_empty() { if x.is_empty() { bail!("escreva o comentário") } let no = txt(a, "no"); if !no.is_empty() && acha_no(lista(t, "nos"), no).is_none() { bail!("nó não encontrado") } let n = novo_id("m"); let l = arr(t, "comentarios"); if l.len() >= 500 { bail!("no máximo 500 comentários por tópico") } l.push(json!({"id": n, "no": no, "texto": x, "quando": agora(), "editado": null, "resolvido": false, "respostas": []})); return Ok(json!({"id": n})) }
        let l = arr(t, "comentarios"); let k = l.iter_mut().find(|k| txt(k, "id") == id).ok_or_else(|| anyhow!("comentário não encontrado"))?; if a["resolvido"].is_boolean() { k["resolvido"] = a["resolvido"].clone() } if a["responder"] == true { if x.is_empty() { bail!("escreva a resposta") } let n = novo_id("m"); arr(k, "respostas").push(json!({"id": n, "texto": x, "quando": agora(), "editado": null})); return Ok(json!({"id": n})) } if !x.is_empty() { let r = txt(a, "resposta"); let q = if r.is_empty() { k } else { arr(k, "respostas").iter_mut().find(|q| txt(q, "id") == r).ok_or_else(|| anyhow!("resposta não encontrada"))? }; q["texto"] = json!(x); q["editado"] = json!(agora()) } Ok(json!({"id": id}))
    })
}
pub fn comentario_excluir(c: &Ctx, a: &Value) -> Result<Value> { super::no_topico(c, a, |t| { let id = s(a, "id")?; let l = arr(t, "comentarios"); let n = l.len(); let r = txt(a, "resposta"); if r.is_empty() { l.retain(|k| txt(k, "id") != id); if l.len() == n { bail!("comentário não encontrado") } } else { let k = l.iter_mut().find(|k| txt(k, "id") == id).ok_or_else(|| anyhow!("comentário não encontrado"))?; let q = arr(k, "respostas"); let n = q.len(); q.retain(|x| txt(x, "id") != r); if q.len() == n { bail!("resposta não encontrada") } } Ok(json!({"ok": true})) }) }

// ---------- código do tópico ----------
/// O tópico como texto. Destinos aparecem pelo nome, para o texto servir em outro agente.
pub fn codigo(c: &Ctx, a: &Value) -> Result<Value> {
    let d = Loja::new(c).ler(super::ag(a)?)?; let mut t = topico(&d, s(a, "topico")?).cloned().ok_or_else(|| anyhow!("tópico não encontrado"))?; if let Some(m) = t.as_object_mut() { for k in ["id", "ordem", "comentarios", "sistema"] { m.remove(k); } m.retain(|_, v| !matches!(v, Value::Null) && v != &json!("") && v != &json!([])); }
    let nome = |v: &mut Value| if let Some(x) = v.as_str().and_then(|i| topico(&d, i)) { *v = x["nome"].clone() }; if let Some(l) = t["nos"].as_array_mut() { nos_m(l, &mut |n| { for k in ["topico", "falha_topico"] { if n["params"][k].is_string() { nome(&mut n["params"][k]) } } if let Some(l) = n["params"].get_mut("interromper_topicos").and_then(Value::as_array_mut) { l.iter_mut().for_each(&nome) } }) } Ok(json!({"texto": yaml::escreve(&t)}))
}
/// Troca nomes de tópicos por ids, dentro da lista dada.
pub fn liga_nomes(ts: &mut [Value]) { let l: Vec<(String, String)> = ts.iter().map(|t| (txt(t, "nome").to_owned(), txt(t, "id").to_owned())).collect(); let id = |v: &mut Value| if let Some(x) = v.as_str() { if !l.iter().any(|y| y.1 == x) { if let Some(y) = l.iter().find(|y| fx::igual(&y.0, x)) { *v = json!(y.1) } } }; for t in ts.iter_mut() { if let Some(q) = t["nos"].as_array_mut() { nos_m(q, &mut |n| { for k in ["topico", "falha_topico"] { if n["params"][k].is_string() { id(&mut n["params"][k]) } } if let Some(l) = n["params"].get_mut("interromper_topicos").and_then(Value::as_array_mut) { l.iter_mut().for_each(&id) } }) } } }
/// Lê o texto e grava: em 'topico', substitui; sem ele, cria outro.
pub fn codigo_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let v = yaml::ler(s(a, "texto")?)?; if !v.is_object() { bail!("o texto precisa ter as chaves do tópico: nome, gatilho, nos") } const K: &[&str] = &["nome", "exibicao", "descricao", "ativo", "gatilho", "entradas", "saidas", "nos"]; if let Some(k) = v.as_object().into_iter().flat_map(|m| m.keys()).find(|k| !K.contains(&k.as_str())) { bail!("chave desconhecida: '{k}'. Aceitas: {}", K.join(", ")) } if v["nos"].is_null() || v["gatilho"].is_null() { bail!("faltou 'gatilho' ou 'nos'") } if !v["nos"].is_array() { bail!("'nos' precisa ser uma lista") }
    let mut p = v; p["agente"] = a["agente"].clone(); for k in ["descricao", "exibicao"] { if p[k].is_null() { p[k] = json!("") } } for k in ["entradas", "saidas"] { if p[k].is_null() { p[k] = json!([]) } } if !txt(a, "topico").is_empty() { p["topico"] = a["topico"].clone() } let r = super::topico_salvar(c, &p)?; super::edita(c, a, |d| { let mut ts = std::mem::take(arr(d, "topicos")); liga_nomes(&mut ts); d["topicos"] = json!(ts); Ok(()) })?; Ok(r)
}

// ---------- busca ----------
pub fn procurar(c: &Ctx, a: &Value) -> Result<Value> {
    let d = Loja::new(c).ler(super::ag(a)?)?; let q = norm(s(a, "texto")?.trim()); if q.is_empty() { return Ok(json!([])) } let so = txt(a, "tipo"); let mut o: Vec<(usize, Value)> = vec![]; let nota = |t: &str| { let t = norm(t); if t == q { Some(0) } else if t.starts_with(&q) { Some(1) } else if t.contains(&q) { Some(2) } else { None } }; let trecho = |t: &str| { let n = norm(t); let i = n.find(&q).map(|i| n[..i].chars().count()).unwrap_or(0); let a = i.saturating_sub(30); format!("{}{}", if a > 0 { "…" } else { "" }, t.chars().skip(a).take(120).collect::<String>().replace('\n', " ")) };
    let mut poe = |tipo: &str, nome: &str, outros: &[&str], v: Value| { if !so.is_empty() && so != tipo { return } let r = nota(nome).map(|x| (x, String::new())).or_else(|| outros.iter().find_map(|t| nota(t).map(|_| (3, trecho(t))))); if let Some((p, t)) = r { let mut v = v; v["tipo"] = json!(tipo); v["nome"] = json!(nome); v["trecho"] = json!(t); o.push((p, v)) } };
    for t in lista(&d, "topicos") { let fr: Vec<&str> = lista(&t["gatilho"], "frases").iter().filter_map(Value::as_str).chain([txt(t, "exibicao"), txt(t, "descricao")]).collect(); poe("topico", txt(t, "nome"), &fr, json!({"topico": t["id"]})); let mut ns = vec![]; todos(lista(t, "nos"), &mut ns); for n in ns { let mut ts = vec![]; fn junta(v: &Value, o: &mut Vec<String>) { match v { Value::String(s) => o.push(s.clone()), Value::Array(l) => l.iter().for_each(|x| junta(x, o)), Value::Object(m) => m.values().for_each(|x| junta(x, o)), _ => {} } } junta(&n["params"], &mut ts); let ts: Vec<&str> = ts.iter().map(String::as_str).collect(); poe("no", txt(n, "nome"), &ts, json!({"topico": t["id"], "id": n["id"], "onde": t["nome"], "icone": no_def(txt(n, "tipo")).map(|d| d["icone"].clone())})) } }
    for (l, k) in [("ferramentas", "ferramenta"), ("habilidades", "habilidade"), ("filhos", "filho")] { for f in lista(&d, l) { poe(k, txt(f, "nome"), &[txt(f, "descricao")], json!({"id": f["id"]})) } } for f in lista(&d, "conhecimento") { poe("conhecimento", txt(f, "nome"), &[txt(f, "descricao")], json!({"id": f["id"]})) } for e in lista(&d, "entidades") { let i: Vec<&str> = lista(e, "itens").iter().flat_map(|i| std::iter::once(txt(i, "valor")).chain(lista(i, "sinonimos").iter().filter_map(Value::as_str))).chain([txt(e, "descricao")]).collect(); poe("entidade", txt(e, "nome"), &i, json!({})) } for v in lista(&d, "variaveis") { poe("variavel", &format!("Global.{}", txt(v, "nome")), &[txt(v, "nome"), txt(v, "descricao")], json!({})) }
    o.sort_by_key(|x| x.0); Ok(json!(o.into_iter().take(80).map(|x| x.1).collect::<Vec<_>>()))
}

// ---------- publicação ----------
fn arq_pub(c: &Ctx, n: &str) -> Result<PathBuf> { Ok(c.dir.join("publicados").join(format!("{}.json", so_core::safe_name(n)?))) }
pub fn publicado(c: &Ctx, n: &str) -> Option<Value> { serde_json::from_slice(&std::fs::read(arq_pub(c, n).ok()?).ok()?).ok() }
/// O que as conversas de uso seguem: a versão publicada; sem publicação, o rascunho.
pub fn em_uso(c: &Ctx, n: &str, d: Value) -> Value { match publicado(c, n) { Some(p) if p["agente"].is_object() => p["agente"].clone(), _ => d } }
pub fn muda_nome(c: &Ctx, de: &str, para: &str) { super::motor::extras::muda_nome(c, de, para); if let (Ok(a), Ok(b)) = (arq_pub(c, de), arq_pub(c, para)) { let _ = std::fs::rename(a, b); } }
pub fn tira(c: &Ctx, n: &str) { super::motor::extras::tira(c, n); if let Ok(a) = arq_pub(c, n) { let _ = std::fs::remove_file(a); } }
pub fn situacao(c: &Ctx, n: &str, d: &Value) -> Value { match publicado(c, n) { Some(p) => json!({"quando": p["quando"], "versao": p["versao"], "nota": p["nota"], "mudou": p["agente"] != *d}), None => Value::Null } }
pub fn publicar(c: &Ctx, a: &Value) -> Result<Value> {
    let n = super::ag(a)?; let d = Loja::new(c).ler(n)?; let ps = super::problemas(c, &d); let e = ps.iter().filter(|p| txt(p, "nivel") == "erro").count(); if e > 0 { bail!("{} {} a publicação. Veja em Problemas", e, if e == 1 { "erro impede" } else { "erros impedem" }) }
    let v = publicado(c, n).and_then(|p| p["versao"].as_u64()).unwrap_or(0) + 1; let q = agora(); save(&arq_pub(c, n)?, json!({"agente": d, "quando": q, "versao": v, "nota": txt(a, "nota").trim()}).to_string().as_bytes())?; Ok(json!({"versao": v, "quando": q, "avisos": ps.len(), "avaliacao": super::aval::situacao(c, &Loja::new(c).ler(n)?, n)["aviso"]}))
}
/// Rascunho volta a ser igual à versão publicada. Dá para desfazer.
pub fn reverter(c: &Ctx, a: &Value) -> Result<Value> { let n = super::ag(a)?; let p = publicado(c, n).ok_or_else(|| anyhow!("o agente ainda não foi publicado"))?; super::edita(c, a, |d| { *d = p["agente"].clone(); Ok(json!({"versao": p["versao"]})) }) }

// ---------- cartões e esquemas ----------
pub fn cartao_conferir(_: &Ctx, a: &Value) -> Result<Value> {
    let t = s(a, "corpo")?.trim(); if let Some(f) = t.strip_prefix('=') { struct V; impl fx::Host for V { fn nome(&mut self, _: &str) -> Result<Option<fx::X>> { Ok(Some(fx::X::V(crate::bi::tabela::V::Null))) } } let v = fx::com_prazo(5, || fx::avaliar(f, &mut V))?; let k = cartao::arruma(v.js())?; return Ok(json!({"cartao": k, "entradas": cartao::entradas(&k), "formula": true})) } let k = cartao::ler(t)?; Ok(json!({"cartao": k, "entradas": cartao::entradas(&k), "formula": false, "como_formula": format!("={}", em_formula(&k, 0))}))
}
/// JSON escrito como registro de fórmula, para trocar valores fixos por variáveis.
fn em_formula(v: &Value, n: usize) -> String { let p = "  ".repeat(n + 1); let f = "  ".repeat(n); let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\"")); match v { Value::Object(m) if m.is_empty() => "{}".into(), Value::Object(m) => format!("{{\n{}\n{f}}}", m.iter().map(|(k, x)| format!("{p}{}: {}", if k.chars().all(|c| c.is_alphanumeric() || c == '_') && !k.starts_with(|c: char| c.is_ascii_digit()) { k.clone() } else { format!("'{k}'") }, em_formula(x, n + 1))).collect::<Vec<_>>().join(",\n")), Value::Array(l) if l.is_empty() => "[]".into(), Value::Array(l) => format!("[\n{}\n{f}]", l.iter().map(|x| format!("{p}{}", em_formula(x, n + 1))).collect::<Vec<_>>().join(",\n")), Value::String(s) => q(s), Value::Null => "Blank()".into(), v => v.to_string() } }
/// Esquema tirado de um exemplo e, se vier 'esquema', a conferência do exemplo com ele.
pub fn esquema(_: &Ctx, a: &Value) -> Result<Value> { let v: Value = serde_json::from_str(s(a, "exemplo")?).map_err(|e| anyhow!("o exemplo não é um JSON válido: {e}"))?; let e = if a["esquema"].is_null() { esquema_de(&v) } else { a["esquema"].clone() }; let r = conforme(&v, &e, "")?; Ok(json!({"esquema": e, "valor": r})) }
/// Nome de tópico que a pessoa vê, para listas da tela.
pub fn nomes(d: &Value) -> Vec<Value> { lista(d, "topicos").iter().map(|t| json!({"id": t["id"], "nome": t["nome"], "exibicao": exibicao(t)})).collect() }

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn troca_so_a_variavel() {
        assert_eq!(troca_fx("nome & \"nome\" & x.nome & Global.nome & {nome: nome} & Nomes", "nome", "cliente"), "cliente & \"nome\" & x.nome & Global.nome & {nome: cliente} & Nomes"); assert_eq!(troca_fx("Upper(Global.a) & a", "Global.a", "Global.b"), "Upper(Global.b) & a"); assert_eq!(nas_formulas("Oi {nome}, {{nome}} e nome {If(nome = \"}\", 1, 2)}", &mut |f| troca_fx(f, "nome", "n")), "Oi {n}, {{nome}} e nome {If(n = \"}\", 1, 2)}");
        let mut t = json!({"entradas": [{"nome": "nome"}], "gatilho": {"tipo": "frases"}, "nos": [{"tipo": "pergunta", "params": {"var": "nome", "texto": "nome {nome}?", "validar": "Len(nome) > 2"}}, {"tipo": "condicao", "ramos": [{"condicao": {"juncao": "e", "itens": [{"a": "nome", "op": "igual", "b": "nome"}]}, "acoes": [{"tipo": "definir", "params": {"var": "x", "valor": "=Lower(nome)"}}]}]}, {"tipo": "redirecionar", "params": {"entradas": {"nome": "{nome}"}, "saidas": {"nome": "nome"}}}]});
        assert_eq!(renomeia(&mut t, "nome", "cli"), 8); assert_eq!(t["nos"][0]["params"], json!({"var": "cli", "texto": "nome {cli}?", "validar": "Len(cli) > 2"})); assert_eq!(t["nos"][1]["ramos"][0]["condicao"], json!({"juncao": "e", "itens": [{"a": "cli", "op": "igual", "b": "nome"}]})); assert_eq!(t["nos"][2]["params"], json!({"entradas": {"nome": "{cli}"}, "saidas": {"nome": "cli"}}));
    }
    #[test]
    fn cartao_vira_formula() { let c = Ctx { dir: std::env::temp_dir(), headless: true }; let r = cartao_conferir(&c, &json!({"corpo": r#"{"type":"AdaptiveCard","$schema":"x","body":[{"type":"Input.Text","id":"a","label":"diga \"a\""}]}"#})).unwrap(); let r2 = cartao_conferir(&c, &json!({"corpo": r["como_formula"]})).unwrap(); assert_eq!((&r2["cartao"], &r2["entradas"][0]["id"]), (&r["cartao"], &json!("a"))); }
}
