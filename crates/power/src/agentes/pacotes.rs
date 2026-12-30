//! Coleções de componentes (partes que vários agentes usam) e pacotes: agentes, coleções, fluxos e prompts juntos em um .zip com versão.
//! A coleção é um documento como o de um agente, com 'colecao': true. Assim todo o editor serve para ela.
use super::{ag, autoria, edita, monta, prompts, txt};
use crate::{dados::banco::{agora, arr, lista}, entrada, fluxos, fx, loja::Loja, saida};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{s, save, Ctx};
use std::{collections::{BTreeMap, BTreeSet}, io::{Read, Write}, path::PathBuf};

/// (tipo na conversa com a tela, campo do agente)
pub const PARTES: &[(&str, &str)] = &[("topico", "topicos"), ("ferramenta", "ferramentas"), ("servidor", "servidores"), ("filho", "filhos"), ("conhecimento", "conhecimento"), ("grupo", "grupos"), ("entidade", "entidades"), ("variavel", "variaveis"), ("habilidade", "habilidades")];
fn campo(t: &str) -> Option<&'static str> { PARTES.iter().find(|p| p.0 == t).map(|p| p.1) }
fn chave(v: &Value) -> &str { if txt(v, "id").is_empty() { txt(v, "nome") } else { txt(v, "id") } }
fn colecao(c: &Ctx, n: &str) -> Result<Value> { let d = Loja::new(c).ler(n)?; if d["colecao"] != true { bail!("'{n}' não é uma coleção") } Ok(d) }
fn nomes(d: &Value, k: &str) -> Vec<String> { lista(d, k).iter().filter_map(Value::as_str).map(str::to_owned).collect() }
fn docs(c: &Ctx) -> Vec<(String, Value)> { let l = Loja::new(c); l.listar().iter().filter_map(|x| { let n = txt(x, "nome").to_owned(); l.ler(&n).ok().map(|d| (n, d)) }).collect() }

/// O agente com o que vem das coleções ligadas. No uso, vale a versão publicada da coleção.
pub fn junta(c: &Ctx, mut d: Value, uso: bool) -> Value {
    for n in nomes(&d, "colecoes") {
        let Ok(k) = colecao(c, &n) else { continue }; let k = if uso { autoria::em_uso(c, &n, k) } else { k };
        for (_, q) in PARTES { for x in lista(&k, q) { if lista(&d, q).iter().any(|y| chave(y) == chave(x) || *q != "conhecimento" && fx::igual(txt(y, "nome"), txt(x, "nome"))) { continue } let mut x = x.clone(); x["colecao"] = json!(n); arr(&mut d, q).push(x) } }
    } d
}
/// Componentes que chegam por coleção, para a tela oferecer nas listas.
pub fn de_fora(c: &Ctx, d: &Value) -> Value { let j = junta(c, d.clone(), false); let mut o = vec![]; for (t, q) in PARTES { for x in lista(&j, q).iter().filter(|x| x["colecao"].is_string()) { o.push(json!({"tipo": t, "id": chave(x), "nome": x["nome"], "colecao": x["colecao"]})) } } json!(o) }
/// Textos guardados sob certas chaves, em qualquer profundidade.
fn sob(v: &Value, ks: &[&str], o: &mut BTreeSet<String>) { match v { Value::Object(m) => for (k, x) in m { if ks.contains(&k.as_str()) { if let Some(s) = x.as_str().filter(|s| !s.is_empty() && !s.starts_with('=')) { o.insert(s.into()); } } sob(x, ks, o) }, Value::Array(l) => l.iter().for_each(|x| sob(x, ks, o)), _ => {} } }
fn textos(v: &Value, o: &mut Vec<String>) { match v { Value::String(s) => o.push(s.clone()), Value::Object(m) => m.values().for_each(|x| textos(x, o)), Value::Array(l) => l.iter().for_each(|x| textos(x, o)), _ => {} } }
fn cita(v: &Value, tipo: &str, alvo: &Value) -> bool { let mut l = vec![]; textos(v, &mut l); match tipo { "variavel" => { let g = format!("Global.{}", txt(alvo, "nome")); l.iter().any(|t| t.match_indices(&g).any(|(i, _)| !t[i + g.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_'))) } "entidade" => l.iter().any(|t| t == txt(alvo, "nome")), _ => l.iter().any(|t| t == chave(alvo)) } }
/// Tudo que os itens escolhidos precisam para funcionar: (tipo, chave, nome, veio por dependência).
fn fecho(d: &Value, itens: &[(String, String)]) -> Result<Vec<(String, String, String, bool)>> {
    let acha = |t: &str, k: &str| campo(t).and_then(|q| lista(d, q).iter().find(|x| chave(x) == k)); let mut o: Vec<(String, String, String, bool)> = vec![];
    for (t, k) in itens { let x = acha(t, k).ok_or_else(|| anyhow!("componente não encontrado: {t} {k}"))?; if !x["sistema"].is_null() { bail!("'{}' é um tópico de sistema e fica em cada agente", txt(x, "nome")) } if !o.iter().any(|y| y.0 == *t && y.1 == *k) { o.push((t.clone(), k.clone(), txt(x, "nome").into(), false)) } }
    let mut i = 0; while i < o.len() { let x = acha(&o[i].0, &o[i].1).cloned().unwrap_or_default(); for (t, q) in PARTES { for y in lista(d, q) { if y["sistema"].is_null() && !o.iter().any(|z| z.0 == *t && z.1 == chave(y)) && cita(&x, t, y) { o.push(((*t).into(), chave(y).into(), txt(y, "nome").into(), true)) } } } i += 1 } Ok(o)
}
fn pede_itens(a: &Value) -> Result<Vec<(String, String)>> { let l: Vec<_> = lista(a, "itens").iter().map(|x| (txt(x, "tipo").to_owned(), txt(x, "id").to_owned())).collect(); if l.is_empty() { bail!("escolha ao menos um componente") } Ok(l) }
fn ligados(c: &Ctx, n: &str) -> Vec<String> { docs(c).into_iter().filter(|(_, d)| nomes(d, "colecoes").iter().any(|x| x == n)).map(|x| x.0).collect() }

pub fn colecoes(c: &Ctx, _: &Value) -> Result<Value> { let t = docs(c); Ok(json!(t.iter().filter(|x| x.1["colecao"] == true).map(|(n, d)| json!({"nome": n, "descricao": d["descricao"], "principal": d["principal"], "agentes": t.iter().filter(|(_, a)| nomes(a, "colecoes").contains(n)).map(|x| &x.0).collect::<Vec<_>>(), "itens": PARTES.iter().flat_map(|(t, q)| lista(d, q).iter().map(move |x| json!({"tipo": t, "id": chave(x), "nome": x["nome"]}))).collect::<Vec<_>>()})).collect::<Vec<_>>())) }
/// Cria (sem 'colecao') ou altera descrição e agente principal.
pub fn colecao_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let p = txt(a, "principal"); if !p.is_empty() && Loja::new(c).ler(p)?["colecao"] == true { bail!("o principal precisa ser um agente") }
    if txt(a, "colecao").is_empty() { let n = s(a, "nome")?.trim(); if n.is_empty() { bail!("dê um nome à coleção") } super::curto(n, 42, "o nome")?; Loja::new(c).criar(n, &json!({"id": crate::novo_id("g"), "colecao": true, "principal": p, "idioma": "pt-BR", "idiomas": [], "icone": "", "descricao": txt(a, "descricao"), "instrucoes": "", "sugestoes": [], "ia": {}, "topicos": [], "variaveis": [], "entidades": [], "conhecimento": [], "casos": []}))?; return Ok(json!({"nome": n})) }
    let n = s(a, "colecao")?; colecao(c, n)?; edita(c, &json!({"agente": n}), |d| { for k in ["descricao", "principal"] { if a[k].is_string() { d[k] = a[k].clone() } } Ok(json!({"nome": n})) })
}
pub fn colecao_ligar(c: &Ctx, a: &Value) -> Result<Value> { let n = s(a, "colecao")?; if a["ligar"] != false { colecao(c, n)?; } edita(c, a, |d| { if d["colecao"] == true { bail!("uma coleção não usa outra coleção") } let l = arr(d, "colecoes"); if a["ligar"] == false { l.retain(|x| x != n) } else if !l.iter().any(|x| x == n) { l.push(json!(n)) } Ok(json!({"colecoes": l})) }) }
/// Passa componentes do agente para a coleção, com tudo de que eles dependem, e liga os dois. 'conferir' só mostra o que iria.
pub fn colecao_mover(c: &Ctx, a: &Value) -> Result<Value> {
    let (n, k) = (ag(a)?, s(a, "colecao")?); let col = colecao(c, k)?; let p = txt(&col, "principal"); if !p.is_empty() && p != n { bail!("só o agente principal '{p}' muda esta coleção") } let d = Loja::new(c).ler(n)?; if d["colecao"] == true { bail!("escolha um agente") } let mut l = fecho(&d, &pede_itens(a)?)?;
    if a["conferir"] == true { return Ok(json!(l.iter().map(|x| json!({"tipo": x.0, "id": x.1, "nome": x.2, "dependencia": x.3})).collect::<Vec<_>>())) } if a["sem_dependencias"] == true { if p.is_empty() { bail!("deixar dependências de fora só é possível em coleção com agente principal") } l.retain(|x| !x.3) }
    for x in &l { let q = campo(&x.0).unwrap_or("topicos"); if lista(&col, q).iter().any(|y| fx::igual(txt(y, "nome"), &x.2)) { bail!("a coleção já tem '{}'", x.2) } }
    edita(c, &json!({"agente": k}), |e| { for x in &l { let q = campo(&x.0).unwrap_or("topicos"); if let Some(y) = lista(&d, q).iter().find(|y| chave(y) == x.1) { arr(e, q).push(y.clone()) } } Ok(()) })?;
    edita(c, a, |e| { for x in &l { arr(e, campo(&x.0).unwrap_or("topicos")).retain(|y| chave(y) != x.1) } let q = arr(e, "colecoes"); if !q.iter().any(|x| x == k) { q.push(json!(k)) } Ok(()) })?; Ok(json!({"movidos": l.len()}))
}
/// Traz componentes da coleção para o agente. Se outro agente usa a coleção, ela mantém os dela.
pub fn colecao_tirar(c: &Ctx, a: &Value) -> Result<Value> {
    let (n, k) = (ag(a)?, s(a, "colecao")?); let col = colecao(c, k)?; let l = fecho(&col, &pede_itens(a)?)?; let fica = ligados(c, k).iter().any(|x| x != n); edita(c, a, |e| { for x in &l { let q = campo(&x.0).unwrap_or("topicos"); if let Some(y) = lista(&col, q).iter().find(|y| chave(y) == x.1) { if !lista(e, q).iter().any(|z| chave(z) == x.1) { arr(e, q).push(y.clone()) } } } Ok(()) })?;
    if !fica { edita(c, &json!({"agente": k}), |e| { for x in &l { arr(e, campo(&x.0).unwrap_or("topicos")).retain(|y| chave(y) != x.1) } Ok(()) })? } Ok(json!({"trazidos": l.len(), "mantidos_na_colecao": fica}))
}
/// Antes de excluir: coleção em uso não sai.
pub fn livre(c: &Ctx, n: &str) -> Result<()> { let l = ligados(c, n); if !l.is_empty() { bail!("em uso por: {}. Desligue antes", l.join(", ")) } Ok(()) }
/// Nome novo de agente ou coleção chega a quem aponta para ele.
pub fn muda_nome(c: &Ctx, de: &str, para: &str) {
    let l = Loja::new(c); for (n, d) in docs(c) { if !nomes(&d, "colecoes").iter().any(|x| x == de) && txt(&d, "principal") != de && !lista(&d, "filhos").iter().any(|f| txt(f, "agente_ligado") == de) { continue } let _ = l.editar(&n, |d| { for x in arr(d, "colecoes") { if x == de { *x = json!(para) } } if txt(d, "principal") == de { d["principal"] = json!(para) } if let Some(f) = d["filhos"].as_array_mut() { for f in f { if txt(f, "agente_ligado") == de { f["agente_ligado"] = json!(para) } } } Ok(()) }); }
    let p = pacs(c); for x in p.listar() { let _ = p.editar(txt(&x, "nome"), |d| { for x in arr(d, "agentes") { if x == de { *x = json!(para) } } Ok(()) }); }
}

// ---------- pacotes ----------
fn pacs(c: &Ctx) -> Loja { Loja::em(c.dir.join("pacotes")) }
fn base(c: &Ctx, p: &str) -> Result<Loja> { Ok(Loja::em(c.dir.join("pacotes-base").join(so_core::safe_name(p)?))) }
fn flx(c: &Ctx) -> Result<Loja> { Ok(Loja::em(c.dir.parent().ok_or_else(|| anyhow!("pasta de dados inválida"))?.join("fluxos").join("docs"))) }
fn versao(v: &str) -> Result<Vec<u64>> { let l: Option<Vec<u64>> = v.split('.').map(|x| (x.len() <= 9).then(|| x.parse().ok()).flatten()).collect(); l.filter(|l| (2..=4).contains(&l.len())).ok_or_else(|| anyhow!("versão inválida: '{v}'. Exemplo: 1.0.0.0")) }
fn ordem(v: &str) -> Vec<u64> { let mut l = versao(v).unwrap_or_default(); l.resize(4, 0); l }
pub fn pacotes(c: &Ctx, a: &Value) -> Result<Value> {
    let p = pacs(c); let l: Vec<Value> = p.listar().iter().filter_map(|x| { let n = txt(x, "nome"); let mut d = p.ler(n).ok()?; if !txt(a, "pacote").is_empty() && txt(a, "pacote") != n { return None } d["nome"] = json!(n); d["modificado"] = x["modificado"].clone(); Some(d) }).collect(); if !txt(a, "pacote").is_empty() { let mut d = l.into_iter().next().ok_or_else(|| anyhow!("pacote não encontrado"))?; let e = exigidos(c, &d); d["faltam"] = e["faltam"].clone(); d["tabelas"] = e["tabelas"].clone(); return Ok(d) } Ok(json!(l))
}
pub fn pacote_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let p = pacs(c); let velho = txt(a, "pacote").to_owned(); let n = if a["nome"].is_string() { txt(a, "nome").trim() } else { velho.as_str() }.to_owned(); if n.is_empty() { bail!("dê um nome ao pacote") } if a["versao"].is_string() { versao(txt(a, "versao"))?; } let (ds, fl) = (Loja::new(c), flx(c)?);
    for (k, l) in [("agentes", &ds), ("fluxos", &fl)] { for x in nomes(a, k) { if !l.existe(&x) { bail!("não existe '{x}'") } } }
    if velho.is_empty() { if txt(a, "editor").trim().is_empty() { bail!("diga quem é o editor do pacote") } p.criar(&n, &json!({"editor": "", "descricao": "", "versao": "1.0.0.0", "preferido": false, "agentes": [], "fluxos": []}))? } else if velho != n { p.renomear(&velho, &n)?; if let (Ok(a), Ok(b)) = (so_core::safe_name(&velho), so_core::safe_name(&n)) { let r = c.dir.join("pacotes-base"); let _ = std::fs::rename(r.join(a), r.join(b)); } }
    p.editar(&n, |d| { if d["gerido"] == true && ["agentes", "fluxos", "versao", "editor"].iter().any(|k| !a[*k].is_null()) { bail!("pacote gerido: o conteúdo só muda importando uma versão nova") } for k in ["editor", "descricao", "versao"] { if a[k].is_string() { d[k] = json!(txt(a, k).trim()) } } for k in ["agentes", "fluxos"] { if a[k].is_array() { d[k] = json!(nomes(a, k)) } } if a["preferido"].is_boolean() { d["preferido"] = a["preferido"].clone() } Ok(()) })?;
    if a["preferido"] == true { for x in p.listar() { if txt(&x, "nome") != n { let _ = p.editar(txt(&x, "nome"), |d| { d["preferido"] = json!(false); Ok(()) }); } } } Ok(json!({"nome": n}))
}
/// Agente novo entra sozinho no pacote preferido.
pub fn novo(c: &Ctx, n: &str) { let p = pacs(c); for x in p.listar() { let _ = p.editar(txt(&x, "nome"), |d| { if d["preferido"] == true && d["gerido"] != true { arr(d, "agentes").push(json!(n)) } Ok(()) }); } }
/// O que os agentes e fluxos do pacote usam e ainda não está nele. Tabelas e chaves não vão no pacote.
fn exigidos(c: &Ctx, p: &Value) -> Value {
    let (ds, fl) = (Loja::new(c), flx(c)); let (mut ag, mut fx, mut tb) = (nomes(p, "agentes").into_iter().collect::<BTreeSet<_>>(), nomes(p, "fluxos").into_iter().collect::<BTreeSet<_>>(), BTreeSet::new()); let (a0, f0) = (ag.clone(), fx.clone()); let (mut va, mut vf) = (BTreeSet::new(), BTreeSet::new());
    loop { let mut mudou = false; for n in ag.clone() { if !va.insert(n.clone()) { continue } mudou = true; if let Ok(d) = ds.ler(&n) { ag.extend(nomes(&d, "colecoes")); let mut o = BTreeSet::new(); sob(&d, &["agente", "agente_ligado"], &mut o); ag.extend(o.into_iter().filter(|x| ds.existe(x))); sob(&d, &["fluxo"], &mut fx); sob(&d, &["tabela"], &mut tb) } } for n in fx.clone() { if !vf.insert(n.clone()) { continue } mudou = true; if let Some(d) = fl.as_ref().ok().and_then(|l| l.ler(&n).ok()) { sob(&d, &["fluxo"], &mut fx); sob(&d, &["tabela"], &mut tb); let mut o = BTreeSet::new(); sob(&d, &["agente"], &mut o); ag.extend(o.into_iter().filter(|x| ds.existe(x))) } } if !mudou { break } }
    let fx: Vec<_> = fx.into_iter().filter(|x| fl.as_ref().is_ok_and(|l| l.existe(x))).collect(); json!({"faltam": {"agentes": ag.difference(&a0).collect::<Vec<_>>(), "fluxos": fx.iter().filter(|x| !f0.contains(*x)).collect::<Vec<_>>()}, "tabelas": tb})
}
pub fn pacote_exigidos(c: &Ctx, a: &Value) -> Result<Value> { let n = s(a, "pacote")?; let p = pacs(c); let d = p.ler(n)?; if d["gerido"] == true { bail!("pacote gerido: o conteúdo só muda importando uma versão nova") } let e = exigidos(c, &d); p.editar(n, |d| { for k in ["agentes", "fluxos"] { let mais = nomes(&e["faltam"], k); arr(d, k).extend(mais.into_iter().map(Value::from)) } Ok(()) })?; Ok(e) }
/// Pacote gerido leva junto o que instalou. O outro só some da lista: os agentes ficam.
pub fn pacote_excluir(c: &Ctx, a: &Value) -> Result<Value> {
    let n = s(a, "pacote")?; let p = pacs(c); let d = p.ler(n)?; let mut k = 0; if d["gerido"] == true { let (ds, fl) = (Loja::new(c), flx(c)?); let ag = nomes(&d, "agentes"); for (x, e) in docs(c) { if ag.contains(&x) { continue } if let Some(q) = nomes(&e, "colecoes").iter().find(|q| ag.contains(q)) { bail!("o agente '{x}' usa a coleção '{q}' deste pacote. Desligue antes") } } for x in ag { if ds.existe(&x) { ds.excluir(&x)?; autoria::tira(c, &x); k += 1 } } for x in nomes(&d, "fluxos") { if fl.existe(&x) { fl.excluir(&x)?; k += 1 } } let _ = std::fs::remove_dir_all(c.dir.join("pacotes-base").join(so_core::safe_name(n)?)); } p.excluir(n)?; Ok(json!({"removidos": k}))
}
fn sem_comentarios(d: &Value) -> Value { let mut d = d.clone(); if let Some(m) = d.as_object_mut() { m.remove("gerido"); } if let Some(l) = d["topicos"].as_array_mut() { for t in l { if let Some(m) = t.as_object_mut() { m.remove("comentarios"); } } } d }
pub fn pacote_exportar(c: &Ctx, a: &Value) -> Result<Value> {
    let n = s(a, "pacote")?; let p = pacs(c); let d = p.ler(n)?; if d["gerido"] == true { bail!("pacote gerido não pode ser exportado de novo") } if lista(&d, "agentes").is_empty() && lista(&d, "fluxos").is_empty() { bail!("o pacote está vazio") } let e = exigidos(c, &d); let f: Vec<String> = nomes(&e["faltam"], "agentes").into_iter().chain(nomes(&e["faltam"], "fluxos")).collect(); if !f.is_empty() && a["mesmo_faltando"] != true { bail!("faltam no pacote: {}", f.join(", ")) }
    let v = if txt(a, "versao").is_empty() { let mut l = ordem(txt(&d, "versao")); if d["exportado"].is_string() { l[3] += 1 } l.iter().map(u64::to_string).collect::<Vec<_>>().join(".") } else { versao(txt(a, "versao"))?; txt(a, "versao").to_owned() }; let ger = a["gerido"] == true;
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![])); let o = zip::write::SimpleFileOptions::default(); let mut poe = |n: String, v: &Value| -> Result<()> { z.start_file(n, o)?; z.write_all(serde_json::to_string_pretty(v)?.as_bytes())?; Ok(()) };
    poe("pacote.json".into(), &json!({"formato": "superoffice-pacote", "nome": n, "editor": d["editor"], "descricao": d["descricao"], "versao": v, "gerido": ger, "aberto": a["aberto"] == true, "agentes": d["agentes"], "fluxos": d["fluxos"], "tabelas": e["tabelas"]}))?; let ds = Loja::new(c); let mut ps = BTreeSet::new();
    for (i, x) in nomes(&d, "agentes").iter().enumerate() { let g = ds.ler(x)?; sob(&g, &["prompt"], &mut ps); poe(format!("agentes/{i}.json"), &json!({"nome": x, "agente": sem_comentarios(&g), "saber": super::saberes(c, &g)?}))? } let fl = flx(c)?; for (i, x) in nomes(&d, "fluxos").iter().enumerate() { poe(format!("fluxos/{i}.json"), &json!({"nome": x, "fluxo": fl.ler(x)?}))? } for x in ps { if let Ok(p) = prompts::ler(c, &x) { let mut p = p; for k in ["execucoes", "rodadas"] { p[k] = json!([]) } poe(format!("prompts/{x}.json"), &p)? } }
    let b = z.finish()?.into_inner(); p.editar(n, |d| { d["versao"] = json!(v); d["exportado"] = json!(agora()); Ok(()) })?; saida(a, &format!("{n} {v}.zip"), "application/zip", &b)
}
/// Junta a versão nova com o que a pessoa mudou por cima da antiga: parte que ela não tocou recebe a nova.
fn mescla(velha: &Value, nova: &Value, minha: &Value) -> Value {
    let mut o = nova.clone(); for (k, m) in minha.as_object().into_iter().flatten() { if k == "gerido" || m == &velha[k] { continue } let com_chave = |v: &Value| v.as_array().is_some_and(|l| l.iter().all(|x| x.is_object() && !chave(x).is_empty())); if !(com_chave(m) && (nova[k].is_null() || com_chave(&nova[k]))) { o[k] = m.clone(); continue }
        let acha = |v: &Value, c: &str| lista(v, k).iter().find(|x| chave(x) == c).cloned(); let mut l: Vec<Value> = vec![]; for n in lista(nova, k) { let (e, v) = (acha(minha, chave(n)), acha(velha, chave(n))); match (e, v) { (Some(e), Some(v)) if e != v => l.push(e), (None, Some(_)) => {} _ => l.push(n.clone()) } } for e in lista(minha, k) { if l.iter().any(|x| chave(x) == chave(e)) { continue } let v = acha(velha, chave(e)); if v.as_ref() != Some(e) { l.push(e.clone()) } } o[k] = json!(l) } o
}
pub fn pacote_importar(c: &Ctx, a: &Value) -> Result<Value> {
    let (arq, b) = entrada(a)?; let mut reg = vec![format!("{} Importação de {arq}", agora())]; match importa(c, &b, a, &mut reg) { Ok(mut r) => { reg.push("Concluída".into()); r["ok"] = json!(true); r["registro"] = json!(reg.join("\r\n")); Ok(r) } Err(e) => { reg.push(format!("ERRO: {e:#}")); reg.push("Nada foi alterado".into()); Ok(json!({"ok": false, "erro": format!("{e:#}"), "registro": reg.join("\r\n")})) } }
}
fn importa(c: &Ctx, b: &[u8], a: &Value, reg: &mut Vec<String>) -> Result<Value> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(b)).map_err(|_| anyhow!("não é um arquivo de pacote"))?; if z.len() > 2000 { bail!("o pacote tem arquivos demais") } let mut m: BTreeMap<String, Value> = BTreeMap::new(); let mut soma = 0u64; for i in 0..z.len() { let f = z.by_index(i).map_err(|_| anyhow!("o ZIP está danificado"))?; if f.is_dir() { continue } let n = f.name().map(|n| n.into_owned()).unwrap_or_default(); let mut t = String::new(); f.take(64 << 20).read_to_string(&mut t).map_err(|_| anyhow!("'{n}' não é texto"))?; soma += t.len() as u64; if soma > 256 << 20 { bail!("o pacote passa de 256 MB") } m.insert(n.clone(), serde_json::from_str(&t).map_err(|_| anyhow!("'{n}' está danificado"))?); }
    let p = m.get("pacote.json").filter(|p| txt(p, "formato") == "superoffice-pacote").cloned().ok_or_else(|| anyhow!("não é um arquivo de pacote"))?; let n = so_core::safe_name(txt(&p, "nome"))?.to_string(); let v = txt(&p, "versao").to_owned(); versao(&v)?; let ger = p["gerido"] == true; reg.push(format!("Pacote {n} {v}, {}", if ger { "gerido" } else { "não gerido" })); let ps = pacs(c); let velho = ps.ler(&n).ok();
    if let Some(x) = &velho { let vx = txt(x, "versao"); if (x["gerido"] == true) != ger { bail!("já existe o pacote '{n}' {}. Os dois não podem trocar de tipo", if ger { "não gerido" } else { "gerido" }) } if ordem(&v) <= ordem(vx) { bail!("a versão instalada é {vx}. Para atualizar, a nova precisa ser maior que {v}") } if a["atualizar"] != true { bail!("já existe a versão {vx}. Confirme a atualização") } }
    let (ds, fl) = (Loja::new(c), flx(c)?); let meu = |k: &str, x: &str| velho.as_ref().is_some_and(|p| nomes(p, k).iter().any(|y| y == x)); let mut ag = vec![]; let mut fs = vec![];
    for (arq, x) in &m { let nome = || -> Result<String> { Ok(so_core::safe_name(txt(x, "nome"))?.to_string()) }; if arq.starts_with("agentes/") { let nome = nome()?; if ds.existe(&nome) && !meu("agentes", &nome) { bail!("já existe um agente ou coleção '{nome}' fora deste pacote") } ag.push((nome, x)) } else if arq.starts_with("fluxos/") { let nome = nome()?; if fl.existe(&nome) && !meu("fluxos", &nome) { bail!("já existe um fluxo '{nome}' fora deste pacote") } fs.push((nome, fluxos::monta(&x["fluxo"])?)) } }
    if ag.is_empty() && fs.is_empty() { bail!("o pacote está vazio") } let bs = base(c, &n)?; let mut prontos = vec![]; for (nome, x) in ag { let mut d = monta(c, x, true).map_err(|e| anyhow!("agente '{nome}': {e:#}"))?; if ger { d["gerido"] = json!({"pacote": n, "trava": p["aberto"] != true}) } prontos.push((nome, d)) }
    // daqui em diante só grava: tudo já foi conferido
    for (x, v) in &m { if let Some(id) = x.strip_prefix("prompts/").and_then(|x| x.strip_suffix(".json")) { if id.bytes().all(|b| b.is_ascii_alphanumeric()) && !id.is_empty() && (velho.is_some() || prompts::ler(c, id).is_err()) { let mut v = v.clone(); v["id"] = json!(id); save(&c.dir.join("prompts").join(format!("{id}.json")), v.to_string().as_bytes())?; reg.push(format!("Prompt {}", txt(&v, "nome"))) } } }
    for (x, f) in &fs { if fl.existe(x) { fl.editar(x, |d| { let lig = d["ativo"].clone(); *d = f.clone(); if !lig.is_null() { d["ativo"] = lig } Ok(()) })? } else { fl.criar(x, f)? } reg.push(format!("Fluxo {x}")) }
    for (x, d) in &prontos { let antes = bs.ler(x).ok(); if ds.existe(x) { ds.editar(x, |e| { *e = match &antes { Some(o) => mescla(o, d, e), None => d.clone() }; Ok(()) })? } else { ds.criar(x, d)? } if ger { if bs.existe(x) { bs.editar(x, |e| { *e = d.clone(); Ok(()) })? } else { bs.criar(x, d)? } } reg.push(format!("{} {x}", if d["colecao"] == true { "Coleção" } else { "Agente" })) }
    let f = json!({"editor": txt(&p, "editor"), "descricao": txt(&p, "descricao"), "versao": v, "gerido": ger, "preferido": velho.as_ref().is_some_and(|x| x["preferido"] == true), "agentes": prontos.iter().map(|x| &x.0).collect::<Vec<_>>(), "fluxos": fs.iter().map(|x| &x.0).collect::<Vec<_>>(), "instalado": agora()}); if let Some(o) = &velho { if ger { for x in nomes(o, "agentes") { if !prontos.iter().any(|y| y.0 == x) && ds.existe(&x) { ds.excluir(&x)?; reg.push(format!("Saiu na versão nova: {x}")) } } } ps.editar(&n, |d| { *d = f.clone(); Ok(()) })? } else { ps.criar(&n, &f)? }
    if !lista(&p, "tabelas").is_empty() { reg.push(format!("Tabelas usadas, que não vêm no pacote: {}", nomes(&p, "tabelas").join(", "))) } Ok(json!({"nome": n, "versao": v, "agentes": f["agentes"], "fluxos": f["fluxos"], "tabelas": p["tabelas"]}))
}
/// O que foi mudado por cima do agente gerido: null quando ele não veio de pacote gerido.
pub fn camada(c: &Ctx, n: &str, d: &Value) -> Value { let p = txt(&d["gerido"], "pacote"); if p.is_empty() { return Value::Null } json!({"pacote": p, "trava": d["gerido"]["trava"], "mudou": base(c, p).and_then(|b| b.ler(n)).is_ok_and(|b| b != *d)}) }
pub fn camada_tirar(c: &Ctx, a: &Value) -> Result<Value> { let n = ag(a)?; let d = Loja::new(c).ler(n)?; let p = txt(&d["gerido"], "pacote"); if p.is_empty() { bail!("este agente não veio de um pacote gerido") } let b = base(c, p)?.ler(n)?; Loja::new(c).editar(n, |d| { *d = b; Ok(json!({"ok": true})) }) }
/// Agente travado pelo pacote é só leitura.
pub fn pode(d: &Value) -> Result<()> { if d["gerido"]["trava"] == true { bail!("este agente veio do pacote gerido '{}' e é só leitura. Duplique para alterar", txt(&d["gerido"], "pacote")) } Ok(()) }
pub fn guarda_saber(c: &Ctx, id: &str, l: &[Value]) -> Result<()> { let p: PathBuf = super::saber::arquivo(c, id)?; save(&p, json!({"trechos": l}).to_string().as_bytes()) }

#[cfg(test)]
mod t {
    use super::*; use crate::agentes::testes::{fim, msg, top, Cena};
    fn bytes(r: &Value) -> Vec<u8> { use base64::Engine; let t = ["base64", "conteudo_base64"].iter().map(|k| txt(r, k)).find(|x| !x.is_empty()).unwrap_or(""); base64::engine::general_purpose::STANDARD.decode(t).unwrap() }
    fn b64(b: &[u8]) -> String { use base64::Engine; base64::engine::general_purpose::STANDARD.encode(b) }
    #[test]
    fn colecao_serve_a_varios_agentes() {
        let k = Cena::com(json!({"topicos": [top("Horário", "que horas abre", json!([msg("Das 8 às {Global.fecha}"), {"tipo": "redirecionar", "params": {"topico": "Extra"}}])), top("Extra", "zzz extra", json!([msg("Até já")]))]})); let c = &k.c; edita(c, &json!({"agente": "Loja"}), |d| { d["variaveis"] = json!([{"nome": "fecha", "tipo": "texto", "padrao": "18"}, {"nome": "outra", "tipo": "texto"}]); Ok(()) }).unwrap(); let id = txt(crate::agentes::motor::topico(&Loja::new(c).ler("Loja").unwrap(), "Horário").unwrap(), "id").to_owned();
        colecao_salvar(c, &json!({"nome": "Comum"})).unwrap(); let p = json!({"agente": "Loja", "colecao": "Comum", "itens": [{"tipo": "topico", "id": id}], "conferir": true}); let l = colecao_mover(c, &p).unwrap(); let n: Vec<&str> = l.as_array().unwrap().iter().map(|x| txt(x, "nome")).collect(); assert_eq!(n, ["Horário", "Extra", "fecha"], "{l}"); let mut p = p; p["conferir"] = json!(false); let antes = k.diz("que horas abre"); colecao_mover(c, &p).unwrap(); assert_eq!(lista(&Loja::new(c).ler("Loja").unwrap(), "variaveis").len(), 1); assert!(antes.starts_with("Das 8 às 18"), "{antes}"); assert_eq!(k.diz("que horas abre"), antes, "continua respondendo");
        crate::agentes::criar(c, &json!({"nome": "Filial"})).unwrap(); colecao_ligar(c, &json!({"agente": "Filial", "colecao": "Comum"})).unwrap(); let r = crate::agentes::iniciar(c, &json!({"agente": "Filial"})).unwrap(); let r = crate::agentes::conversar(c, &json!({"agente": "Filial", "conversa": r["conversa"], "mensagem": "que horas abre"})).unwrap(); assert!(r.to_string().contains("Das 8 às 18"), "{r}"); assert!(crate::agentes::excluir(c, &json!({"agente": "Comum"})).is_err(), "em uso"); assert_eq!(colecoes(c, &json!({})).unwrap()[0]["agentes"].as_array().unwrap().len(), 2);
        crate::agentes::renomear(c, &json!({"agente": "Comum", "novo": "Base"})).unwrap(); assert_eq!(Loja::new(c).ler("Filial").unwrap()["colecoes"], json!(["Base"])); let r = colecao_tirar(c, &json!({"agente": "Loja", "colecao": "Base", "itens": [{"tipo": "topico", "id": id}]})).unwrap(); assert_eq!(r["mantidos_na_colecao"], true); colecao_salvar(c, &json!({"colecao": "Base", "principal": "Filial"})).unwrap(); let x = json!({"agente": "Loja", "colecao": "Base", "itens": [{"tipo": "variavel", "id": "outra"}]}); assert!(colecao_mover(c, &x).is_err(), "só o principal"); fim(c);
    }
    #[test]
    fn pacote_vai_volta_e_atualiza() {
        let k = Cena::com(json!({"topicos": [top("Preço", "ver preço", json!([msg("R$ 10")]))]})); let c = &k.c; assert!(pacote_salvar(c, &json!({"nome": "Kit"})).is_err(), "pede editor"); pacote_salvar(c, &json!({"nome": "Kit", "editor": "Nós", "preferido": true})).unwrap(); crate::agentes::criar(c, &json!({"nome": "Novo"})).unwrap(); assert_eq!(pacotes(c, &json!({"pacote": "Kit"})).unwrap()["agentes"], json!(["Novo"]), "preferido recebe os novos"); pacote_salvar(c, &json!({"pacote": "Kit", "agentes": ["Loja"]})).unwrap();
        let fx = Ctx { dir: c.dir.parent().unwrap().join("fluxos"), headless: true }; fluxos::criar(&fx, &json!({"nome": "Avisa", "gatilho": {"tipo": "manual"}, "acoes": []})).unwrap(); edita(c, &json!({"agente": "Loja"}), |d| { d["ferramentas"] = json!([{"id": "f1", "nome": "Avisar", "tipo": "fluxo", "ativo": true, "config": {"fluxo": "Avisa"}}]); Ok(()) }).unwrap(); assert!(pacote_exportar(c, &json!({"pacote": "Kit"})).unwrap_err().to_string().contains("Avisa")); pacote_exigidos(c, &json!({"pacote": "Kit"})).unwrap();
        let v1 = bytes(&pacote_exportar(c, &json!({"pacote": "Kit", "gerido": true, "aberto": true})).unwrap()); edita(c, &json!({"agente": "Loja"}), |d| { d["descricao"] = json!("Nova"); Ok(()) }).unwrap(); let v2 = bytes(&pacote_exportar(c, &json!({"pacote": "Kit", "gerido": true, "aberto": true})).unwrap()); assert_eq!(pacotes(c, &json!({"pacote": "Kit"})).unwrap()["versao"], "1.0.0.1"); let trava = bytes(&pacote_exportar(c, &json!({"pacote": "Kit", "gerido": true, "versao": "2.0"})).unwrap());
        let o = Cena::com(json!({"topicos": []})); let c2 = &o.c; let entra = |b: &[u8], at: bool| pacote_importar(c2, &json!({"arquivo": "k.zip", "conteudo_base64": b64(b), "atualizar": at})).unwrap(); let r = entra(&v1, false); assert!(r["ok"] == false && txt(&r, "registro").contains("fora deste pacote"), "{r}"); Loja::new(c2).excluir("Loja").unwrap(); let r = entra(&v1, false); assert!(r["ok"] == true, "{r}"); assert_eq!(o.diz("ver preço"), "R$ 10"); assert!(flx(c2).unwrap().existe("Avisa"));
        edita(c2, &json!({"agente": "Loja"}), |d| { d["instrucoes"] = json!("Minhas"); Ok(()) }).unwrap(); assert_eq!(camada(c2, "Loja", &Loja::new(c2).ler("Loja").unwrap())["mudou"], true); assert_eq!(entra(&v2, false)["ok"], false, "pede confirmação"); assert_eq!(entra(&v2, true)["ok"], true); let d = Loja::new(c2).ler("Loja").unwrap(); assert_eq!((txt(&d, "descricao"), txt(&d, "instrucoes")), ("Nova", "Minhas"), "a minha mudança fica por cima"); camada_tirar(c2, &json!({"agente": "Loja"})).unwrap(); let d = Loja::new(c2).ler("Loja").unwrap(); assert_eq!((txt(&d, "instrucoes"), &camada(c2, "Loja", &d)["mudou"]), ("", &json!(false)));
        assert_eq!(entra(&v1, true)["ok"], false, "versão menor"); assert_eq!(entra(&trava, true)["ok"], true); assert!(edita(c2, &json!({"agente": "Loja"}), |_| Ok(())).unwrap_err().to_string().contains("só leitura")); assert_eq!(pacote_excluir(c2, &json!({"pacote": "Kit"})).unwrap()["removidos"], 2); assert!(!Loja::new(c2).existe("Loja")); assert_eq!(entra(b"PKxx", false)["ok"], false); fim(c); fim(c2);
    }
}
