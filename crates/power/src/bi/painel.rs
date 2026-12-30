//! Painéis: blocos de vários relatórios numa tela só, e conjuntos de dados que chegam em tempo real.
use super::{consulta::lista, filtro, modelo, tabela::{self as tb, Tab, V}, Loja};
use crate::{novo_id, txt};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Map, Value};
use so_core::{s, Ctx};

pub fn loja(c: &Ctx) -> Loja { Loja::em(c.dir.join("paineis")) }
const TIPOS: [&str; 8] = ["visual", "pagina", "imagem", "texto", "web", "insight", "intervalo", "tempo"];
/// Doze colunas; cada linha tem a altura de uma coluna.
const COLS: i64 = 12;

pub fn listar(c: &Ctx, _: &Value) -> Result<Value> {
    let l = loja(c); Ok(json!({"paineis": l.listar().into_iter().map(|mut x| { if let Ok(d) = l.ler(txt(&x, "nome")) { x["blocos"] = json!(lista(&d, "blocos").len()); x["relatorios"] = json!(relatorios(&d)) } x }).collect::<Vec<_>>()}))
}
pub fn relatorios(d: &Value) -> Vec<String> { let mut o: Vec<String> = vec![]; for b in lista(d, "blocos") { let r = txt(b, "relatorio"); if !r.is_empty() && !o.iter().any(|x| x == r) { o.push(r.into()) } } o }
/// Troca o nome do relatório em tudo que aponta para ele: blocos, alertas, assinaturas e metas.
fn troca(v: &mut Value, de: &str, para: &str) {
    match v { Value::Array(l) => l.iter_mut().for_each(|x| troca(x, de, para)), Value::Object(o) => for (k, x) in o.iter_mut() { if k == "relatorio" && x == de { *x = json!(para) } else { troca(x, de, para) } }, _ => {} }
}
pub fn leva(c: &Ctx, de: &str, para: &str) -> Result<()> {
    if de == para { return Ok(()) }
    for l in [loja(c), super::metas::loja(&c.dir)] { for x in l.listar() { l.editar(txt(&x, "nome"), |d| { troca(d, de, para); Ok(()) })? } }
    super::alertas::editar(c, |d| { troca(d, de, para); Ok(()) }).map(|_| ())
}
pub fn abrir(c: &Ctx, a: &Value) -> Result<Value> { let n = s(a, "painel")?; let l = loja(c); Ok(json!({"nome": n, "doc": l.ler(n)?, "historico": l.historico(n)})) }
/// criar, renomear, duplicar, excluir, opcoes, desfazer e refazer.
pub fn acao(c: &Ctx, a: &Value) -> Result<Value> {
    let l = loja(c); let n = s(a, "painel")?.trim(); let novo = || -> Result<String> { let x = txt(a, "novo").trim(); if x.is_empty() { bail!("informe o nome novo") } Ok(x.into()) };
    match s(a, "acao")? {
        "criar" => l.criar(n, &json!({"blocos": [], "opcoes": if a["opcoes"].is_object() { a["opcoes"].clone() } else { json!({}) }}))?,
        "renomear" => l.renomear(n, &novo()?)?, "duplicar" => l.criar(&novo()?, &l.ler(n)?)?, "excluir" => l.excluir(n)?,
        "opcoes" => { if !a["opcoes"].is_object() { bail!("'opcoes' é um objeto") } l.editar(n, |d| { if !d["opcoes"].is_object() { d["opcoes"] = json!({}) } super::mescla(&mut d["opcoes"], &a["opcoes"]); Ok(()) })? }
        "desfazer" => { if !l.desfazer(n)? { bail!("nada para desfazer") } } "refazer" => { if !l.refazer(n)? { bail!("nada para refazer") } }
        x => bail!("ação desconhecida: {x}"),
    }
    Ok(json!({"ok": true}))
}

// ---------- blocos ----------
fn num(b: &Value, k: &str, d: i64) -> i64 { b[k].as_f64().map_or(d, |x| x.round() as i64) }
/// Primeiro lugar vazio, da esquerda para a direita e de cima para baixo.
fn lugar(l: &[Value], w: i64, h: i64) -> (i64, i64) {
    let bate = |x: i64, y: i64| l.iter().any(|b| { let (bx, by, bw, bh) = (num(b, "x", 0), num(b, "y", 0), num(b, "w", 3), num(b, "h", 2)); x < bx + bw && bx < x + w && y < by + bh && by < y + h });
    for y in 0..5000 { for x in 0..=(COLS - w).max(0) { if !bate(x, y) { return (x, y) } } } (0, 0)
}
fn confere(c: &Ctx, b: &Value) -> Result<()> {
    let t = txt(b, "tipo"); if !TIPOS.contains(&t) { bail!("tipo de bloco desconhecido: '{t}'") } let link = txt(b, "link"); if !link.is_empty() && !["http://", "https://", "mailto:"].iter().any(|p| link.starts_with(p)) { bail!("o endereço começa com http://, https:// ou mailto:") }
    match t {
        "visual" => { if !b["visual"].is_object() { bail!("fixe o bloco a partir de um visual") } Loja::new(c).ler(s(b, "relatorio")?)?; } "pagina" => { let d = Loja::new(c).ler(s(b, "relatorio")?)?; super::pag_ref(&d, s(b, "pagina")?)?; }
        "imagem" => { let u = txt(b, "url"); if !u.starts_with("data:image/") && !u.starts_with("http://") && !u.starts_with("https://") { bail!("informe o endereço da imagem") } }
        "texto" | "web" if txt(b, "conteudo").trim().is_empty() => bail!("escreva o conteúdo do bloco"),
        "intervalo" => { if txt(&b["fonte"], "id").is_empty() { bail!("escolha a pasta de trabalho") } } "tempo" => { campo_tempo(c, b)?; } _ => {}
    }
    Ok(())
}
/// Cria ou muda um bloco; null apaga a opção.
/// Quem ficou debaixo do bloco mexido desce, em cadeia, até ninguém se sobrepor.
fn assenta(v: &mut [Value], id: &Value) {
    let q = |b: &Value| (num(b, "x", 0), num(b, "y", 0), num(b, "w", 4), num(b, "h", 3)); let Some(i0) = v.iter().position(|b| b["id"] == *id) else { return };
    let mut postos = vec![q(&v[i0])]; let mut ord: Vec<usize> = (0..v.len()).filter(|i| *i != i0).collect(); ord.sort_by_key(|i| { let r = q(&v[*i]); (r.1, r.0) });
    for i in ord { let mut r = q(&v[i]); while let Some(p) = postos.iter().find(|p| r.0 < p.0 + p.2 && p.0 < r.0 + r.2 && r.1 < p.1 + p.3 && p.1 < r.1 + r.3) { r.1 = p.1 + p.3 } v[i]["y"] = json!(r.1); postos.push(r); }
}
pub fn bloco_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let l = loja(c); let bs: Vec<Value> = if a["blocos"].is_array() { lista(a, "blocos").to_vec() } else { vec![a["bloco"].clone()] };
    l.editar(s(a, "painel")?, |d| {
        let mut ids = vec![];
        for mut n in bs {
            if !n.is_object() { bail!("'bloco' é um objeto") } if txt(&n, "tipo") == "intervalo" && (n["conteudo_base64"].is_string() || n["caminho"].is_string()) { n = planilha(c, n)? }
            let v = super::arr(d, "blocos"); let id = txt(&n, "id").to_owned();
            if id.is_empty() { let mut b = json!({"id": novo_id("b"), "w": if txt(&n, "tipo") == "pagina" { 12 } else { 4 }, "h": if txt(&n, "tipo") == "pagina" { 7 } else { 3 }}); super::mescla(&mut b, &n); if b["x"].is_null() { let (x, y) = lugar(v, num(&b, "w", 4), num(&b, "h", 3)); b["x"] = json!(x); b["y"] = json!(y) } v.push(b); }
            else { let b = v.iter_mut().find(|b| txt(b, "id") == id).ok_or_else(|| anyhow!("bloco não encontrado"))?; super::mescla(b, &n) }
            let b = if id.is_empty() { v.last_mut() } else { v.iter_mut().find(|b| txt(b, "id") == id) }.ok_or_else(|| anyhow!("bloco não encontrado"))?;
            let w = num(b, "w", 4).clamp(1, COLS); b["w"] = json!(w); b["h"] = json!(num(b, "h", 3).clamp(1, 40)); b["x"] = json!(num(b, "x", 0).clamp(0, COLS - w)); b["y"] = json!(num(b, "y", 0).clamp(0, 5000)); confere(c, b)?; let i = b["id"].clone(); assenta(v, &i); ids.push(i);
        }
        Ok(json!({"ids": ids}))
    })
}
pub fn bloco_excluir(c: &Ctx, a: &Value) -> Result<Value> { let ids = lista(a, "ids"); loja(c).editar(s(a, "painel")?, |d| { let v = super::arr(d, "blocos"); let n = v.len(); v.retain(|b| !ids.contains(&b["id"])); if v.len() == n { bail!("bloco não encontrado") } Ok(json!({"excluidos": n - v.len()})) }) }
/// Fixa um visual (com os filtros que valem agora) ou a página inteira. Mudar ou apagar o visual depois não mexe no bloco.
pub fn bloco_fixar(c: &Ctx, a: &Value) -> Result<Value> {
    let r = s(a, "relatorio")?; let mut d = Loja::new(c).ler(r)?; if a["leitor"] == true { filtro::aplica(c, r, &mut d) } let p = super::pag_ref(&d, s(a, "pagina")?)?; let m = modelo::carregar(&d, &c.dir)?;
    let mut b = if a["visual"].is_object() { json!({"tipo": "visual", "relatorio": r, "pagina": p["id"], "visual": a["visual"], "filtros": lista(a, "selecao"), "titulo": super::titulo(&a["visual"], &m)}) }
        else if let Some(id) = a["id"].as_str() { let v = lista(p, "visuais").iter().find(|v| txt(v, "id") == id).ok_or_else(|| anyhow!("visual não encontrado"))?; let mut v = v.clone(); if let Some(o) = v.as_object_mut() { for k in ["x", "y", "agrupado", "oculto"] { o.remove(k); } } let fs: Vec<Value> = super::filtros_de(&d, p, id).into_iter().chain(lista(a, "selecao").iter().cloned()).collect(); let t = super::titulo(&v, &m); json!({"tipo": "visual", "relatorio": r, "pagina": p["id"], "origem": id, "visual": v, "filtros": fs, "titulo": t}) }
        else { json!({"tipo": "pagina", "relatorio": r, "pagina": p["id"], "titulo": p["nome"]}) };
    if a["bloco"].is_object() { super::mescla(&mut b, &a["bloco"]) } let l = loja(c); let n = s(a, "painel")?; if !l.existe(n) { l.criar(n, &json!({"blocos": [], "opcoes": {}}))? } bloco_salvar(c, &json!({"painel": n, "bloco": b}))
}
fn acha(d: &Value, id: &str) -> Result<Value> { lista(d, "blocos").iter().find(|b| txt(b, "id") == id).cloned().ok_or_else(|| anyhow!("bloco não encontrado")) }
pub fn bloco_copiar(c: &Ctx, a: &Value) -> Result<Value> { let l = loja(c); let mut b = acha(&l.ler(s(a, "painel")?)?, s(a, "id")?)?; if let Some(o) = b.as_object_mut() { for k in ["id", "x", "y"] { o.remove(k); } } bloco_salvar(c, &json!({"painel": s(a, "para")?, "bloco": b})) }

/// O que o bloco calcula: relatório, modelo, visual e filtros.
fn monta(c: &Ctx, pn: &Value, b: &Value) -> Result<(Value, std::sync::Arc<modelo::Modelo>, Value, Vec<Value>)> {
    if txt(b, "tipo") == "tempo" { let d = json!({"tema": pn["opcoes"]["tema"], "consultas": [{"nome": "T", "fonte": {"tipo": "dados", "tabela": format!("tempo:{}", txt(b, "conjunto"))}, "etapas": [], "carregar": true}]}); let m = modelo::carregar(&d, &c.dir)?; let (v, f) = campo_tempo(c, b)?; return Ok((d, m, v, f)) }
    let mut d = Loja::new(c).ler(s(b, "relatorio")?)?; if txt(b, "tema") == "painel" || txt(b, "tema").is_empty() && pn["opcoes"]["tema"].is_object() { d["tema"] = pn["opcoes"]["tema"].clone() } super::tema::veste(&mut d); let m = modelo::carregar(&d, &c.dir)?; let mut v = b["visual"].clone(); super::tema::veste_visual(&d["tema"], &mut v); Ok((d, m, v, lista(b, "filtros").to_vec()))
}
pub fn bloco_ver(c: &Ctx, a: &Value) -> Result<Value> {
    super::imagens::pasta(&c.dir); let pn = loja(c).ler(s(a, "painel")?)?; let b = acha(&pn, s(a, "id")?)?; let (w, h) = (a["largura"].as_f64().unwrap_or(400.0).clamp(40.0, 4000.0), a["altura"].as_f64().unwrap_or(260.0).clamp(30.0, 4000.0));
    let mut o = json!({"tipo": b["tipo"], "titulo": b["titulo"]});
    match txt(&b, "tipo") {
        "visual" | "tempo" => {
            let (d, m, v, mut fs) = monta(c, &pn, &b)?; fs.extend(lista(a, "selecao").iter().cloned()); let r = super::calcular(&d, &m, &v, &fs, &[], a, w, h, true)?; let t = super::grafico::Tema::de(&d["tema"]); o["dados"] = r.dados; o["fundo"] = json!(t.fundo); o["texto"] = json!(t.texto); o["valor"] = valor_de(&o["dados"]); o["largura"] = json!(r.w); o["altura"] = json!(r.h);
            o["svg"] = json!(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{0}" height="{1}" viewBox="0 0 {0} {1}" font-family="{2}">{3}</svg>"#, r.w, r.h, t.fonte, r.svg)); o["atualizado"] = if txt(&b, "tipo") == "tempo" { json!(ultimo(c, txt(&b, "conjunto"))) } else { quando(c, txt(&b, "relatorio")) };
        }
        "pagina" => { let mut d = Loja::new(c).ler(txt(&b, "relatorio"))?; if txt(&b, "tema") == "painel" { d["tema"] = pn["opcoes"]["tema"].clone() } super::tema::veste(&mut d); let m = modelo::carregar(&d, &c.dir)?; let p = super::pag_ref(&d, txt(&b, "pagina"))?; o["svg"] = json!(super::pagina_svg_com(&d, &m, p, lista(a, "selecao"))); o["largura"] = p["largura"].clone(); o["altura"] = p["altura"].clone(); o["atualizado"] = quando(c, txt(&b, "relatorio")) }
        "intervalo" => o["linhas"] = json!(celulas(c, &b)?), _ => o["conteudo"] = b["conteudo"].clone(),
    }
    Ok(o)
}
/// O número principal de um cartão, KPI ou medidor.
pub fn valor_de(d: &Value) -> Value { let k = &d["cartoes"][0]["valor"]; if !k.is_null() { return k.clone() } if d["valor"].is_number() { return d["valor"].clone() } if d["valores"].is_array() { return d["valores"][0].clone() } Value::Null }
fn quando(c: &Ctx, n: &str) -> Value { Loja::new(c).listar().into_iter().find(|x| txt(x, "nome") == n).map_or(Value::Null, |x| x["modificado"].clone()) }
pub fn bloco_dados(c: &Ctx, a: &Value) -> Result<Value> {
    let pn = loja(c).ler(s(a, "painel")?)?; let b = acha(&pn, s(a, "id")?)?; let n = if txt(&b, "titulo").is_empty() { "Bloco" } else { txt(&b, "titulo") }.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], " ");
    let t = match txt(&b, "tipo") { "visual" | "tempo" => { let (d, m, v, fs) = monta(c, &pn, &b)?; let r = super::calcular(&d, &m, &v, &fs, &[], &json!({"sem_svg": true}), 400.0, 300.0, false)?; super::tab_visual(txt(&v, "tipo"), &r.dados) } "intervalo" => { let l = celulas(c, &b)?; let mut i = l.into_iter(); let mut t = Tab::new(i.next().unwrap_or_default().into_iter().map(|x| x.as_str().map_or_else(|| x.to_string(), str::to_owned)).collect()); t.rows = i.map(|r| r.iter().map(|x| tb::de_js(x, true)).collect()).collect(); t } _ => bail!("este bloco não tem dados para exportar") };
    super::dados_em(&json!({"formato": if txt(a, "formato").is_empty() { "csv" } else { txt(a, "formato") }, "caminho": a["caminho"], "sobrescrever": a["sobrescrever"]}), &t, &n)
}

/// Pergunta em texto livre sobre os relatórios que aparecem no painel.
pub fn perguntar(c: &Ctx, a: &Value) -> Result<Value> {
    let d = loja(c).ler(s(a, "painel")?)?; let mut e = anyhow!("fixe antes um visual de algum relatório"); for r in relatorios(&d) { match super::ia_perguntar(c, &json!({"relatorio": r, "pergunta": s(a, "pergunta")?})) { Ok(mut v) => { v["relatorio"] = json!(r); return Ok(v) } Err(x) => e = x } } Err(e)
}

// ---------- intervalo de planilha ----------
fn planilha(c: &Ctx, mut n: Value) -> Result<Value> {
    let (nome, b) = crate::entrada(&n)?; let nome = if nome.is_empty() { txt(&n, "caminho").rsplit(['/', '\\']).next().unwrap_or("").to_owned() } else { nome }; let id = super::guarda_fonte(c, &b)?; n["fonte"] = json!({"id": id, "arquivo": nome, "caminho": n["caminho"], "aba": n["aba"], "intervalo": n["intervalo"]});
    if let Some(o) = n.as_object_mut() { for k in ["conteudo_base64", "arquivo", "caminho", "aba", "intervalo"] { o.remove(k); } } if txt(&n, "titulo").is_empty() { n["titulo"] = json!(nome) } Ok(n)
}
/// "B2:D10" vira (linha, coluna, linha, coluna) a partir de zero.
fn faixa(t: &str) -> Result<(usize, usize, usize, usize)> {
    let um = |x: &str| -> Option<(usize, usize)> { let x = x.trim().replace('$', "").to_uppercase(); let i = x.find(|c: char| c.is_ascii_digit())?; let c = x[..i].bytes().try_fold(0usize, |a, b| b.is_ascii_uppercase().then(|| a * 26 + (b - b'A') as usize + 1))?; Some((x[i..].parse::<usize>().ok()?.checked_sub(1)?, c.checked_sub(1)?)) };
    let (a, b) = t.split_once(':').unwrap_or((t, t)); let (p, q) = (um(a), um(b)); match (p, q) { (Some(p), Some(q)) if q.0 >= p.0 && q.1 >= p.1 => Ok((p.0, p.1, q.0, q.1)), _ => bail!("intervalo inválido: use algo como A1:D10") }
}
fn celulas(c: &Ctx, b: &Value) -> Result<Vec<Vec<Value>>> {
    let f = &b["fonte"]; let cam = txt(f, "caminho"); let bytes = if !cam.is_empty() { std::fs::read(cam).or_else(|_| super::le_fonte(c, txt(f, "id")))? } else { super::le_fonte(c, txt(f, "id"))? };
    let aba = txt(f, "aba"); let (t, _) = tb::xlsx(&bytes, (!aba.is_empty()).then_some(aba))?; let l: Vec<Vec<V>> = t.rows; let iv = txt(f, "intervalo"); let (l0, c0, l1, c1) = if iv.is_empty() { (0, 0, l.len().min(500).saturating_sub(1), t.cols.len().saturating_sub(1)) } else { faixa(iv)? }; if l1 - l0 > 1000 || c1 - c0 > 100 { bail!("fixe um intervalo de até 1000 linhas e 100 colunas") }
    Ok((l0..=l1).map(|i| (c0..=c1).map(|j| l.get(i).and_then(|r| r.get(j)).map_or(Value::Null, V::js)).collect()).collect())
}

// ---------- tempo real ----------
fn conj(c: &std::path::Path, n: &str, ext: &str) -> Result<std::path::PathBuf> { Ok(c.join("tempo").join(format!("{}.{ext}", so_core::safe_name(n)?))) }
fn def_tempo(dir: &std::path::Path, n: &str) -> Result<Value> { serde_json::from_slice(&std::fs::read(conj(dir, n, "json")?).map_err(|_| anyhow!("conjunto em tempo real não encontrado: '{n}'"))?).map_err(Into::into) }
/// salvar {conjunto, campos:[{nome,tipo}], historico}, excluir, limpar ou listar.
pub fn tempo(c: &Ctx, a: &Value) -> Result<Value> {
    match s(a, "acao")? {
        "listar" => { let l = Loja::em(c.dir.join("tempo")).listar(); Ok(json!({"conjuntos": l.into_iter().filter_map(|x| { let n = txt(&x, "nome").to_owned(); let mut d = def_tempo(&c.dir, &n).ok()?; d["nome"] = json!(n); d["linhas"] = json!(linhas(&c.dir, &n).len()); d["ultimo"] = json!(ultimo(c, &n)); Some(d) }).collect::<Vec<_>>()})) }
        "salvar" => { let n = s(a, "conjunto")?.trim(); let cs = lista(a, "campos"); if cs.is_empty() { bail!("informe ao menos um campo") } for (i, x) in cs.iter().enumerate() { let k = txt(x, "nome").trim(); if k.is_empty() || k == "Quando" || cs[..i].iter().any(|y| txt(y, "nome") == k) { bail!("nome de campo vazio, repetido ou reservado: '{k}'") } if !["texto", "numero", "data"].contains(&txt(x, "tipo")) { bail!("o tipo do campo é texto, numero ou data") } } so_core::save(&conj(&c.dir, n, "json")?, json!({"campos": cs, "historico": a["historico"] == true}).to_string().as_bytes())?; Ok(json!({"ok": true})) }
        "limpar" => { let n = s(a, "conjunto")?; def_tempo(&c.dir, n)?; so_core::save(&conj(&c.dir, n, "jsonl")?, b"")?; modelo::vira_epoca(); Ok(json!({"ok": true})) }
        "excluir" => { let n = s(a, "conjunto")?; def_tempo(&c.dir, n)?; for e in ["json", "jsonl"] { let _ = std::fs::remove_file(conj(&c.dir, n, e)?); } modelo::vira_epoca(); Ok(json!({"ok": true})) }
        x => bail!("ação desconhecida: {x}"),
    }
}
fn linhas(dir: &std::path::Path, n: &str) -> Vec<Value> { conj(dir, n, "jsonl").ok().and_then(|p| std::fs::read_to_string(p).ok()).map(|t| t.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()).unwrap_or_default() }
fn ultimo(c: &Ctx, n: &str) -> Option<String> { linhas(&c.dir, n).last().map(|x| txt(x, "Quando").to_owned()) }
/// Linhas novas. Sem histórico fica só a última hora; com histórico, as 200 mil mais novas.
pub fn tempo_enviar(c: &Ctx, a: &Value) -> Result<Value> {
    let n = s(a, "conjunto")?; let d = def_tempo(&c.dir, n)?; let agora = chrono::Local::now().naive_local(); let novas = if a["linhas"].is_array() { lista(a, "linhas").to_vec() } else { vec![a["linhas"].clone()] }; if novas.is_empty() || novas.len() > 10_000 { bail!("envie de 1 a 10.000 linhas por vez") }
    let mut o = vec![]; for (i, l) in novas.iter().enumerate() { let Some(l) = l.as_object() else { bail!("cada linha é um objeto") }; let mut x = Map::new(); x.insert("Quando".into(), json!((agora + chrono::Duration::microseconds(i as i64)).format("%Y-%m-%dT%H:%M:%S%.6f").to_string())); if let Some(k) = l.keys().find(|k| !lista(&d, "campos").iter().any(|f| txt(f, "nome") == k.as_str())) { bail!("o campo '{k}' não existe neste conjunto") } for f in lista(&d, "campos") { let k = txt(f, "nome"); let v = l.get(k).cloned().unwrap_or(Value::Null); let ok = v.is_null() || match txt(f, "tipo") { "numero" => v.is_number(), "data" => v.as_str().is_some_and(|t| t.len() >= 10 && chrono::NaiveDate::parse_from_str(t.get(..10).unwrap_or(""), "%Y-%m-%d").is_ok()), _ => v.is_string() }; if !ok { bail!("linha {}: o valor de '{k}' não é {}", i + 1, txt(f, "tipo")) } x.insert(k.into(), v); } o.push(Value::Object(x)) }
    let mut l = linhas(&c.dir, n); l.extend(o); if d["historico"] != true { let corte = (agora - chrono::Duration::hours(1)).format("%Y-%m-%dT%H:%M:%S%.3f").to_string(); l.retain(|x| txt(x, "Quando") >= corte.as_str()) } if l.len() > 200_000 { l.drain(..l.len() - 200_000); }
    let t: String = l.iter().map(|x| x.to_string() + "\n").collect(); so_core::save(&conj(&c.dir, n, "jsonl")?, t.as_bytes())?; modelo::vira_epoca(); let _ = crate::avisa_tela(&c.dir); Ok(json!({"recebidas": novas.len(), "guardadas": l.len()}))
}
/// O conjunto como tabela, para os blocos e para relatórios.
pub fn tempo_tab(dir: &std::path::Path, n: &str) -> Result<Tab> {
    let d = def_tempo(dir, n)?; let cs = lista(&d, "campos"); let mut t = Tab::new(std::iter::once("Quando".to_owned()).chain(cs.iter().map(|f| txt(f, "nome").to_owned())).collect());
    for l in linhas(dir, n) { t.rows.push(std::iter::once(tb::de_js(&l["Quando"], true)).chain(cs.iter().map(|f| tb::de_js(&l[txt(f, "nome")], txt(f, "tipo") == "data"))).collect()) } Ok(t)
}
/// {conjunto, estilo: cartao|linha|barras|colunas|indicador, eixo, legenda, valores:[nomes], janela, unidade, op}
fn campo_tempo(c: &Ctx, b: &Value) -> Result<(Value, Vec<Value>)> {
    let n = s(b, "conjunto")?; let d = def_tempo(&c.dir, n)?; let est = txt(b, "estilo"); if !["cartao", "linha", "barras", "colunas", "indicador"].contains(&est) { bail!("escolha cartão, linha, barra, coluna ou medidor") } let tem = |k: &str| k == "Quando" || lista(&d, "campos").iter().any(|f| txt(f, "nome") == k); let vs: Vec<&str> = lista(b, "valores").iter().filter_map(Value::as_str).collect(); if vs.is_empty() { bail!("escolha o valor do bloco") } let ex = txt(b, "eixo"); let lg = txt(b, "legenda"); for k in vs.iter().copied().chain([ex, lg]).filter(|x| !x.is_empty()) { if !tem(k) { bail!("o campo '{k}' não existe neste conjunto") } }
    let f = |k: &str| json!({"tabela": "T", "coluna": k}); let um = ["cartao", "indicador"].contains(&est); let op = if txt(b, "op").is_empty() { if um { "ultimo" } else { "soma" } } else { txt(b, "op") };
    let mut fs = vec![]; if op == "ultimo" { if let Some(q) = ultimo(c, n) { fs.push(json!({"tabela": "T", "coluna": "Quando", "op": ">=", "valor": q})) } } else if let Some(j) = b["janela"].as_i64().filter(|x| *x > 0) { fs.push(json!({"tabela": "T", "coluna": "Quando", "op": "relativo", "valor": {"quando": "ultimo", "n": j, "unidade": if txt(b, "unidade").is_empty() { "minutos" } else { txt(b, "unidade") }}})) }
    let mut cp = json!({"valores": vs.iter().map(|k| { let mut x = f(k); x["op"] = json!(if op == "ultimo" { "media" } else { op }); x["nome"] = json!(k); x }).collect::<Vec<_>>()}); if !um { cp["eixo"] = json!([f(if ex.is_empty() { "Quando" } else { ex })]); if !lg.is_empty() { cp["legenda"] = json!([f(lg)]) } } let mut fm = json!({}); for k in ["minimo", "maximo", "meta"] { if b[k].is_number() { fm[k] = b[k].clone() } }
    Ok((json!({"id": b["id"], "tipo": est, "campos": cp, "formato": fm}), fs))
}
/// O painel inteiro num desenho só, para a assinatura e a exportação.
pub fn desenho(c: &Ctx, n: &str, d: &Value) -> Result<String> {
    use super::grafico::{cor_ok, corta, esc, Tema}; let t = Tema::de(&d["opcoes"]["tema"]); let (u, g) = (100.0, 10.0); let bs = lista(d, "blocos"); let alt = bs.iter().map(|b| num(b, "y", 0) + num(b, "h", 3)).max().unwrap_or(3) as f64 * u + g; let w = COLS as f64 * u + g; let mut o = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{alt}" viewBox="0 0 {w} {alt}" font-family="{}"><rect width="{w}" height="{alt}" fill="{}"/>"#, t.fonte, cor_ok(txt(&d["opcoes"], "fundo")).unwrap_or("#f0f0f0"));
    for b in bs {
        let (x, y, bw, bh) = (num(b, "x", 0) as f64 * u + g, num(b, "y", 0) as f64 * u + g, num(b, "w", 4) as f64 * u - g, num(b, "h", 3) as f64 * u - g); let tt = if b["ocultar_titulo"] == true { "" } else { txt(b, "titulo") }; let y0 = if tt.is_empty() { 8.0 } else { 34.0 }; let (iw, ih) = (bw - 16.0, bh - y0 - 8.0);
        let r = bloco_ver(c, &json!({"painel": n, "id": b["id"], "largura": iw, "altura": ih})); let fundo = r.as_ref().ok().and_then(|r| r["fundo"].as_str()).unwrap_or(&t.fundo).to_owned(); let cor = r.as_ref().ok().and_then(|r| r["texto"].as_str()).unwrap_or(&t.texto).to_owned(); o += &format!(r#"<svg x="{x}" y="{y}" width="{bw}" height="{bh}"><rect width="{bw}" height="{bh}" rx="6" fill="{fundo}"/>"#); if !tt.is_empty() { o += &format!(r#"<text x="10" y="22" font-size="14" font-weight="600" fill="{cor}">{}</text>"#, esc(&corta(tt, 14.0, bw - 20.0))) }
        match r { Ok(r) if r["svg"].is_string() => { let s = txt(&r, "svg"); let (vw, vh) = (r["largura"].as_f64().unwrap_or(iw), r["altura"].as_f64().unwrap_or(ih)); let miolo = s.find('>').map_or("", |i| &s[i + 1..]); let miolo = miolo.strip_suffix("</svg>").unwrap_or(miolo); o += &format!(r#"<svg x="8" y="{y0}" width="{iw}" height="{ih}" viewBox="0 0 {} {}" preserveAspectRatio="xMidYMid meet">{miolo}</svg>"#, if txt(b, "tipo") == "pagina" { vw } else { iw }, if txt(b, "tipo") == "pagina" { vh } else { ih }) }
            Ok(r) if r["linhas"].is_array() => for (i, l) in lista(&r, "linhas").iter().enumerate().take((ih / 20.0) as usize) { let n = l.as_array().map_or(1, Vec::len).max(1) as f64; for (j, k) in l.as_array().into_iter().flatten().enumerate() { let v = k.as_str().map_or_else(|| if k.is_null() { String::new() } else { k.to_string() }, str::to_owned); o += &format!(r#"<text x="{}" y="{}" font-size="12" fill="{cor}">{}</text>"#, 8.0 + j as f64 * iw / n, y0 + 14.0 + i as f64 * 20.0, esc(&corta(&v, 12.0, iw / n - 6.0))) } },
            Ok(_) => { let s = regex::Regex::new("<[^>]*>")?.replace_all(txt(b, "conteudo"), " ").into_owned(); for (i, l) in s.lines().enumerate().take((ih / 20.0) as usize) { o += &format!(r#"<text x="10" y="{}" font-size="13" fill="{cor}">{}</text>"#, y0 + 14.0 + i as f64 * 20.0, esc(&corta(l.trim(), 13.0, iw))) } } Err(e) => o += &format!(r#"<text x="10" y="{}" font-size="12" fill="{}">{}</text>"#, y0 + 14.0, t.sub, esc(&corta(&e.to_string(), 12.0, iw))) }
        o += "</svg>";
    }
    Ok(o + "</svg>")
}
