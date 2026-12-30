//! Imagens guardadas no fluxo e coleções de elementos que vários fluxos usam.
use super::{alvos, dados::Fez, edita::{self, muda}, motor::D, pc, valor::{f, R}};
use crate::{dados::banco::{agora, arr, lista}, fx::igual, loja::Loja, novo_id, txt};
use anyhow::{anyhow, bail, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Value};
use so_core::{s, save, Ctx};
use std::path::PathBuf;

const MAX: usize = 2 << 20; const TOTAL: usize = 12 << 20;
fn b64(t: &str) -> Result<Vec<u8>> { B64.decode(t.rsplit("base64,").next().unwrap_or(t)).map_err(|_| anyhow!("o arquivo veio danificado")) }
/// Largura e altura de um PNG.
fn medidas(b: &[u8]) -> Option<(u32, u32)> { let n = |i: usize| b.get(i..i + 4).map(|x| u32::from_be_bytes(x.try_into().unwrap())); (b.starts_with(b"\x89PNG\r\n\x1a\n") && b.get(12..16) == Some(b"IHDR")).then(|| Some((n(16)?, n(20)?))).flatten().filter(|(w, h)| *w > 0 && *h > 0 && *w <= 8192 && *h <= 8192) }
fn acha<'a>(d: &'a Value, n: &str) -> Option<&'a Value> { lista(&d["desk"], "imagens").iter().find(|x| igual(txt(x, "nome"), n.trim())) }
/// Troca o nome de uma imagem nas ações e nos elementos.
fn renomeia(d: &mut Value, de: &str, para: &str) {
    for s in arr(&mut d["desk"], "subs") { for a in arr(s, "acoes") { if let Some(t) = a["params"]["imagens"].as_str() { if t.lines().any(|l| igual(l.trim(), de)) { a["params"]["imagens"] = json!(t.lines().map(|l| if igual(l.trim(), de) { para } else { l }).collect::<Vec<_>>().join("\n")) } } } }
    for e in d["desk"]["elementos"].as_array_mut().into_iter().flatten() { if igual(txt(e, "imagem"), de) { e["imagem"] = json!(para) } }
}
/// Onde a imagem é usada: ações, com a linha, e elementos.
fn usos(d: &Value, n: &str) -> Vec<Value> {
    let mut o = vec![]; for s in lista(&d["desk"], "subs") { for (i, a) in lista(s, "acoes").iter().enumerate() { if txt(&a["params"], "imagens").lines().any(|l| igual(l.trim(), n)) { o.push(json!({"sub": s["nome"], "linha": i + 1, "id": a["id"], "nome": super::cat::acao(txt(a, "tipo")).map_or("", |x| txt(x, "nome"))})) } } }
    for e in lista(&d["desk"], "elementos") { if igual(txt(e, "imagem"), n) { o.push(json!({"elemento": e["nome"]})) } } o
}
/// Guarda, renomeia, move de pasta ou exclui uma imagem do fluxo.
pub fn imagem(c: &Ctx, a: &Value) -> Result<Value> { muda(c, a, |d| poe(d, a)) }
/// O mesmo, num documento já aberto: serve também ao importar.
pub fn poe(d: &mut Value, a: &Value) -> Result<Value> {
        if !d["desk"]["imagens"].is_array() { d["desk"]["imagens"] = json!([]) } let id = txt(a, "id").to_owned(); let i = lista(&d["desk"], "imagens").iter().position(|x| !id.is_empty() && txt(x, "id") == id); if !id.is_empty() && i.is_none() { bail!("esta imagem não existe mais") }
        if a["excluir"] == true { let i = i.ok_or_else(|| anyhow!("informe a imagem"))?; arr(&mut d["desk"], "imagens").remove(i); return Ok(json!({"ok": true})) }
        let velho = i.map(|i| txt(&d["desk"]["imagens"][i], "nome").to_owned()); let n = match txt(a, "nome").trim() { "" => velho.clone().ok_or_else(|| anyhow!("informe o nome da imagem"))?, n => n.to_owned() };
        if n.chars().count() > 120 || n.contains(['\n', '%', '/', '\\']) { bail!("nome de imagem inválido: '{n}'") } if lista(&d["desk"], "imagens").iter().enumerate().any(|(k, x)| Some(k) != i && igual(txt(x, "nome"), &n)) { bail!("já existe a imagem '{n}'") }
        let mut x = i.map(|i| d["desk"]["imagens"][i].clone()).unwrap_or(json!({"id": novo_id("im"), "pasta": ""}));
        if let Some(t) = a["base64"].as_str() { let b = b64(t)?; let (w, h) = medidas(&b).ok_or_else(|| anyhow!("a imagem precisa ser um PNG de até 8192 pontos de lado"))?; if b.len() > MAX { bail!("a imagem passa de 2 MB; recorte só o pedaço a procurar") } if lista(&d["desk"], "imagens").iter().map(|x| txt(x, "dados").len() * 3 / 4).sum::<usize>() + b.len() > TOTAL { bail!("as imagens deste fluxo passariam de 12 MB") } x["dados"] = json!(B64.encode(&b)); x["largura"] = json!(w); x["altura"] = json!(h); x["bytes"] = json!(b.len()) } else if i.is_none() { bail!("falta a imagem") }
        if let Some(p) = a["pasta"].as_str() { if p.chars().count() > 80 { bail!("o nome da pasta vai até 80 letras") } x["pasta"] = json!(p.trim()) } x["nome"] = json!(n); if let Some(v) = velho.filter(|v| *v != n) { renomeia(d, &v, &n) }
        let mut o = x.clone(); o.as_object_mut().unwrap().remove("dados"); let l = arr(&mut d["desk"], "imagens"); match i { Some(i) => l[i] = x, None => l.push(x) } Ok(o)
}
/// As imagens do fluxo e onde cada uma é usada; com id, também o conteúdo; com limpar, tira as que ninguém usa.
pub fn imagens(c: &Ctx, a: &Value) -> Result<Value> {
    let n = s(a, "fluxo")?; if a["limpar"] == true { return muda(c, a, |d| { let k: Vec<String> = lista(&d["desk"], "imagens").iter().map(|x| txt(x, "nome").to_owned()).filter(|n| usos(d, n).is_empty()).collect(); arr(&mut d["desk"], "imagens").retain(|x| !k.iter().any(|n| n == txt(x, "nome"))); Ok(json!({"tirou": k})) }) }
    let d = Loja::new(c).ler(n)?; let id = txt(a, "id"); if !id.is_empty() { let x = lista(&d["desk"], "imagens").iter().find(|x| txt(x, "id") == id).ok_or_else(|| anyhow!("esta imagem não existe mais"))?; let mut x = x.clone(); x["usos"] = json!(usos(&d, txt(&x, "nome"))); return Ok(x) }
    Ok(json!(lista(&d["desk"], "imagens").iter().map(|x| { let mut x = x.clone(); x["usos"] = json!(usos(&d, txt(&x, "nome"))); x }).collect::<Vec<_>>()))
}
/// Foto da tela para recortar uma imagem, depois de esperar alguns segundos.
pub fn captura(c: &Ctx, a: &Value) -> Result<Value> {
    if crate::via_mcp() { bail!("fotografar a tela da pessoa só pela tela do SuperOffice") } if c.headless { return Ok(json!({"simulado": true})) }
    let e = a["espera"].as_f64().unwrap_or(0.0); if !(0.0..=60.0).contains(&e) { bail!("a espera vai de 0 a 60 segundos") } std::thread::sleep(std::time::Duration::from_secs_f64(e));
    let p = c.dir.join("ajuda").join(novo_id("foto")).with_extension("png"); std::fs::create_dir_all(p.parent().unwrap())?; let r = pc::avulso(c, "captura", json!({"tela": "todas", "para": "arquivo", "formato": "png", "arquivo": p.to_string_lossy()})).and_then(|_| Ok(std::fs::read(&p)?)); let _ = std::fs::remove_file(&p); let b = r?; let (w, h) = medidas(&b).ok_or_else(|| anyhow!("a foto não saiu"))?; Ok(json!({"base64": B64.encode(b), "largura": w, "altura": h}))
}
/// Se o texto é o nome de uma imagem do fluxo, grava num arquivo temporário para o ajudante ler.
pub fn temporaria(d: &D<'_>, n: &str) -> R<Option<PathBuf>> { let Some(x) = acha(&d.def, n) else { return Ok(None) }; let b = B64.decode(txt(x, "dados")).map_err(|_| super::valor::Falha { cod: "falhou".into(), msg: format!("a imagem '{n}' está danificada") })?; let p = d.e.n.c.dir.join("ajuda"); std::fs::create_dir_all(&p)?; let p = p.join(novo_id("img")).with_extension("png"); std::fs::write(&p, b)?; Ok(Some(p)) }
/// Última tentativa para achar um elemento da tela: a imagem ligada a ele. Só vale para ações de clique, foco e passar o mouse.
pub fn pela_imagem(d: &mut D<'_>, t: &str, p: &Value) -> R<Option<Fez>> {
    let clique = match t { "el_passa" => "nenhum", "el_clica" => match txt(p, "clique") { "" => "esquerdo", x => x }, "el_aperta" | "el_foca" | "el_radio" | "el_guia" => "esquerdo", _ => return Ok(None) }.to_owned(); let nome = super::valor::texto(&p["elemento"]);
    let Some(e) = alvos::elemento(&d.def, &nome).cloned() else { return Ok(None) }; let im = txt(&e, "imagem"); if im.is_empty() { return Ok(None) } if acha(&d.def, im).is_none() { return f("elemento", format!("a imagem '{im}', ligada a '{nome}', não existe mais")) }
    let q = json!({"imagens": im, "onde": "tela", "tolerancia": e["tolerancia"].as_f64().unwrap_or(10.0), "algoritmo": if txt(&e, "algoritmo").is_empty() { "basico" } else { txt(&e, "algoritmo") }}); let Some(k) = pc::acha_imagem(d, &q)?.into_iter().next() else { return Ok(None) }; d.anota(|x| x["por_imagem"] = json!(true));
    pc::mouse_em(d, &json!({"clique": clique, "posicao": "c", "velocidade": "instante"}), &k)?; Ok(Some(Fez::default()))
}

// ---------- coleções de elementos ----------
fn pasta(c: &Ctx) -> PathBuf { c.dir.join("colecoes") }
fn arq(c: &Ctx, id: &str) -> Result<PathBuf> { if id.is_empty() || !id.chars().all(|x| x.is_ascii_alphanumeric() || x == '_') { bail!("coleção desconhecida") } Ok(pasta(c).join(format!("{id}.json"))) }
fn ler(c: &Ctx, id: &str) -> Result<Value> { Ok(serde_json::from_slice(&std::fs::read(arq(c, id)?).map_err(|_| anyhow!("esta coleção não existe mais"))?)?) }
fn todas(c: &Ctx) -> Vec<Value> { let mut l: Vec<Value> = std::fs::read_dir(pasta(c)).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")).filter_map(|e| serde_json::from_slice(&std::fs::read(e.path()).ok()?).ok()).collect(); l.sort_by_key(|x: &Value| txt(x, "nome").to_lowercase()); l }
fn grava(c: &Ctx, v: &mut Value) -> Result<()> { let (id, n) = (txt(v, "id").to_owned(), txt(v, "nome").trim().to_owned()); if n.is_empty() || n.chars().count() > 80 { bail!("o nome da coleção tem de 1 a 80 letras") } if todas(c).iter().any(|x| txt(x, "id") != id && igual(txt(x, "nome"), &n)) { bail!("já existe a coleção '{n}'") } v["nome"] = json!(n); v["mudado"] = json!(agora()); std::fs::create_dir_all(pasta(c))?; Ok(save(&arq(c, &id)?, v.to_string().as_bytes())?) }
fn onde(c: &Ctx, id: &str) -> Vec<(String, u64)> { let l = Loja::new(c); l.listar().iter().filter_map(|x| { let n = txt(x, "nome"); let v = l.ler(n).ok()?["desk"]["colecoes"][id].as_u64()?; Some((n.to_owned(), v)) }).collect() }
/// Coleções guardadas, com os fluxos que usam cada uma; com id, a coleção inteira.
pub fn colecoes(c: &Ctx, a: &Value) -> Result<Value> { let id = txt(a, "id"); if !id.is_empty() { return ler(c, id) } Ok(json!(todas(c).into_iter().map(|x| { let i = txt(&x, "id").to_owned(); json!({"id": i, "nome": x["nome"], "descricao": x["descricao"], "versao": x["versao"], "mudado": x["mudado"], "elementos": lista(&x, "elementos").iter().map(|e| e["nome"].clone()).collect::<Vec<_>>(), "usos": onde(c, &i).into_iter().map(|(f, v)| json!({"fluxo": f, "versao": v})).collect::<Vec<_>>()}) }).collect::<Vec<_>>())) }
/// Os elementos escolhidos do fluxo, com as imagens ligadas a eles.
fn do_fluxo(c: &Ctx, a: &Value) -> Result<(Vec<Value>, Vec<Value>)> {
    let d = Loja::new(c).ler(s(a, "fluxo")?)?; let q: Vec<&str> = lista(a, "elementos").iter().filter_map(Value::as_str).collect(); let mut es: Vec<Value> = lista(&d["desk"], "elementos").iter().filter(|e| q.is_empty() || q.iter().any(|n| igual(n, txt(e, "nome")))).cloned().collect(); if es.is_empty() { bail!("escolha ao menos um elemento do fluxo") }
    let im: Vec<Value> = lista(&d["desk"], "imagens").iter().filter(|i| es.iter().any(|e| igual(txt(e, "imagem"), txt(i, "nome")))).cloned().collect(); for e in &mut es { let o = e.as_object_mut().unwrap(); o.remove("colecao"); if let Some(x) = o.remove("origem") { o.insert("id".into(), x); } } Ok((es, im))
}
/// Publica os elementos de um fluxo como coleção, ou muda nome, descrição e um elemento da coleção. Cada mudança nos elementos sobe a versão.
pub fn salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let id = txt(a, "id"); let novo = id.is_empty(); let mut v = if novo { json!({"id": novo_id("col"), "nome": "", "descricao": "", "versao": 0, "elementos": [], "imagens": []}) } else { ler(c, id)? }; for k in ["nome", "descricao"] { if let Some(t) = a[k].as_str() { v[k] = json!(t) } } let mut mexeu = novo;
    if a["fluxo"].is_string() { let (es, im) = do_fluxo(c, a)?; for (k, l) in [("elementos", es), ("imagens", im)] { let at = arr(&mut v, k); for x in l { match at.iter().position(|y| igual(txt(y, "nome"), txt(&x, "nome"))) { Some(i) => { let id = at[i]["id"].clone(); at[i] = x; at[i]["id"] = id } None => at.push(x) } } } mexeu = true } else if novo { bail!("informe o fluxo de onde vêm os elementos") }
    if a["elemento"].is_object() { let e = &a["elemento"]; if a["excluir"] == true { let q = txt(e, "id"); let l = arr(&mut v, "elementos"); let n = l.len(); l.retain(|x| txt(x, "id") != q); if l.len() == n { bail!("este elemento não está na coleção") } } else { let mut d = json!({"desk": {"elementos": v["elementos"].take(), "imagens": v["imagens"], "subs": []}}); edita::poe_elemento(&mut d, e)?; v["elementos"] = d["desk"]["elementos"].take() } mexeu = true }
    if mexeu { v["versao"] = json!(v["versao"].as_u64().unwrap_or(0) + 1) } grava(c, &mut v)?; Ok(v)
}
/// Copia a coleção com outro nome.
pub fn copiar(c: &Ctx, a: &Value) -> Result<Value> { let mut v = ler(c, s(a, "id")?)?; v["id"] = json!(novo_id("col")); v["nome"] = json!(s(a, "nome")?); v["versao"] = json!(1); grava(c, &mut v)?; Ok(v) }
pub fn excluir(c: &Ctx, a: &Value) -> Result<Value> { let id = s(a, "id")?; ler(c, id)?; let u = onde(c, id); if !u.is_empty() && a["forcar"] != true { bail!("em uso por: {}", u.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(", ")) } for (n, _) in u { muda(c, &json!({"fluxo": n}), |d| { solta(d, id, true); Ok(()) })? } std::fs::remove_file(arq(c, id)?)?; Ok(json!({"ok": true})) }
/// Desliga os elementos da coleção; com `fica`, eles viram elementos comuns do fluxo.
fn solta(d: &mut Value, id: &str, fica: bool) -> usize { if let Some(m) = d["desk"]["colecoes"].as_object_mut() { m.remove(id); } let us = alvos::usados(d); let mut n = 0; if let Some(l) = d["desk"]["elementos"].as_array_mut() { l.retain_mut(|e| { if txt(e, "colecao") != id { return true } if fica || us.contains(&txt(e, "nome").to_lowercase()) { let o = e.as_object_mut().unwrap(); o.remove("colecao"); o.remove("origem"); true } else { n += 1; false } }) } n }
/// Põe a coleção no fluxo, atualiza para a versão nova ou tira. Ao tirar, o que está em uso fica como elemento comum.
pub fn incluir(c: &Ctx, a: &Value) -> Result<Value> {
    let id = s(a, "id")?.to_owned(); if a["tirar"] == true { return muda(c, a, |d| Ok(json!({"tirou": solta(d, &id, false)}))) } let k = ler(c, &id)?;
    muda(c, a, |d| {
        for x in ["elementos", "imagens"] { if !d["desk"][x].is_array() { d["desk"][x] = json!([]) } } if !d["desk"]["colecoes"].is_object() { d["desk"]["colecoes"] = json!({}) } let us = alvos::usados(d); let (mut novos, mut mudou) = (0, 0);
        for i in lista(&k, "imagens") { let l = arr(&mut d["desk"], "imagens"); match l.iter().position(|y| igual(txt(y, "nome"), txt(i, "nome"))) { Some(p) => { if l[p]["dados"] != i["dados"] { if txt(&l[p], "colecao") != id { bail!("o fluxo já tem outra imagem chamada '{}'; mude o nome de uma delas", txt(i, "nome")) } let v = l[p]["id"].clone(); l[p] = i.clone(); l[p]["id"] = v; l[p]["colecao"] = json!(id) } } None => { let mut i = i.clone(); i["id"] = json!(novo_id("im")); i["colecao"] = json!(id); l.push(i) } } }
        for e in lista(&k, "elementos") { let l = arr(&mut d["desk"], "elementos"); let p = l.iter().position(|y| txt(y, "colecao") == id && y["origem"] == e["id"]); if l.iter().enumerate().any(|(q, y)| Some(q) != p && igual(txt(y, "nome"), txt(e, "nome"))) { bail!("o fluxo já tem outro elemento chamado '{}'; mude o nome de um deles", txt(e, "nome")) } let mut x = e.clone(); x["colecao"] = json!(id); x["origem"] = e["id"].clone(); match p { Some(p) => { let (i, v) = (l[p]["id"].clone(), txt(&l[p], "nome").to_owned()); x["id"] = i; if x != l[p] { mudou += 1 } let n = txt(&x, "nome").to_owned(); l[p] = x; if v != n { edita::troca_elemento(d, &v, &n) } } None => { x["id"] = json!(novo_id("e")); l.push(x); novos += 1 } } }
        let vivos: Vec<Value> = lista(&k, "elementos").iter().map(|e| e["id"].clone()).collect(); arr(&mut d["desk"], "elementos").retain_mut(|e| { if txt(e, "colecao") != id || vivos.contains(&e["origem"]) { return true } if us.contains(&txt(e, "nome").to_lowercase()) { let o = e.as_object_mut().unwrap(); o.remove("colecao"); o.remove("origem"); true } else { false } });
        d["desk"]["colecoes"][&id] = k["versao"].clone(); Ok(json!({"novos": novos, "mudaram": mudou, "versao": k["versao"]}))
    })
}
/// Arquivo da coleção, para levar a outro computador.
pub fn exportar(c: &Ctx, a: &Value) -> Result<Value> { let mut v = ler(c, s(a, "id")?)?; v["formato"] = json!("superoffice-colecao"); Ok(json!({"nome": format!("{}.socolecao", txt(&v, "nome").replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "-")), "mime": "application/json", "base64": B64.encode(v.to_string())})) }
pub fn importar(c: &Ctx, a: &Value) -> Result<Value> {
    let v: Value = serde_json::from_slice(&b64(s(a, "base64")?)?).map_err(|_| anyhow!("este arquivo não é uma coleção de elementos"))?; if txt(&v, "formato") != "superoffice-colecao" { bail!("este arquivo não é uma coleção de elementos") }
    // tudo passa pelas mesmas conferências de quem digita na tela
    let mut d = json!({"desk": {"elementos": [], "imagens": [], "subs": []}}); for i in lista(&v, "imagens") { let b = b64(txt(i, "dados"))?; let (w, h) = medidas(&b).ok_or_else(|| anyhow!("a coleção tem uma imagem inválida"))?; if b.len() > MAX { bail!("a coleção tem uma imagem maior que 2 MB") } d["desk"]["imagens"].as_array_mut().unwrap().push(json!({"id": novo_id("im"), "nome": txt(i, "nome"), "pasta": txt(i, "pasta"), "dados": B64.encode(&b), "largura": w, "altura": h, "bytes": b.len()})) }
    for e in lista(&v, "elementos") { edita::poe_elemento(&mut d, &json!({"nome": e["nome"], "tipo": if e["tipo"] == "web" { "web" } else { "" }, "seletor": e["seletor"], "seletores": e["seletores"], "foto": e["foto"], "imagem": e["imagem"], "algoritmo": e["algoritmo"], "tolerancia": e["tolerancia"]}))?; }
    let ids: std::collections::HashMap<String, Value> = lista(&v, "elementos").iter().map(|e| (txt(e, "nome").to_lowercase(), e["id"].clone())).collect(); for e in arr(&mut d["desk"], "elementos") { if let Some(i) = ids.get(&txt(e, "nome").to_lowercase()).filter(|i| i.is_string()) { e["id"] = i.clone() } }
    // o mesmo arquivo em versão mais nova atualiza a coleção que já está aqui
    let id = txt(&v, "id"); let ja = arq(c, id).ok().filter(|p| p.exists()).is_some(); if ja && v["versao"].as_u64() < ler(c, id)?["versao"].as_u64() { bail!("a coleção que já está aqui é mais nova que a do arquivo") } let mut o = json!({"id": if arq(c, id).is_ok() { id.to_owned() } else { novo_id("col") }, "nome": txt(&v, "nome"), "descricao": txt(&v, "descricao"), "versao": v["versao"].as_u64().unwrap_or(1).max(1), "elementos": d["desk"]["elementos"], "imagens": d["desk"]["imagens"]}); grava(c, &mut o)?; Ok(o)
}
