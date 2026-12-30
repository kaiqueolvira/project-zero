//! Por que mudou, onde a distribuição é diferente, achados automáticos, registros por trás de um número e exportação com o layout da tela.
use super::{acha_visual, analise, com_modelo, consulta::{self, lista, Pedido}, dados_em, dax::{Cx, Ev, C}, filtros_de, grade, tabela::{Tab, V}};
use crate::txt;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::Ctx;
use std::{collections::HashSet, rc::Rc, time::Instant};

const MAX_CAMPOS: usize = 40;
/// Campos de texto com poucos valores, que servem para repartir um número.
fn candidatos(ev: &Ev, fora: &[C], campos: &[Value], max: usize) -> Vec<Value> {
    if !campos.is_empty() { return campos.to_vec() }
    ev.m.tabs.iter().enumerate().filter(|t| !t.1.oculta && !t.1.param).flat_map(|(ti, t)| t.cols.iter().enumerate().filter(move |(ci, c)| !fora.contains(&(ti, *ci)) && !c.oculta && !c.e_data() && c.auto_de.is_none() && !c.numerica() && (2..=max).contains(&c.dict.iter().filter(|v| !v.vazio()).count())).map(|(_, c)| json!({"tabela": t.nome, "coluna": c.nome}))).take(MAX_CAMPOS).collect()
}
/// Itens de um campo com o valor de cada um, no contexto dado.
struct Item { nome: String, chave: Value, v: f64 }
fn reparte(ev: &Ev, fora: &[&[Value]], filtros: &[Value], eixo: &[Value], valor: &Value) -> Result<(Vec<Item>, String)> {
    let q = json!({"tipo": "colunas", "campos": {"eixo": eixo, "valores": [valor]}, "filtros": filtros, "formato": {"max_categorias": 3500}}); let d = consulta::grafico(ev, &Pedido { visual: &q, fora: fora.to_vec(), destacar: &[], nivel: eixo.len().saturating_sub(1), expandir: true, caminho: &[] })?;
    let s = d.series.first().ok_or_else(|| anyhow!("sem dados"))?; Ok((d.cats.iter().zip(&d.chaves).zip(&s.val).filter_map(|((n, k), v)| Some(Item { nome: n.clone(), chave: k.last().cloned().unwrap_or(Value::Null), v: (*v)? })).collect(), s.fmt.clone()))
}
fn total(ev: &Ev, fora: &[&[Value]], filtros: &[Value], valor: &Value) -> Result<Option<f64>> { let q = json!({"tipo": "cartao", "campos": {"valores": [valor]}, "filtros": filtros}); Ok(consulta::cartao(ev, &Pedido { visual: &q, fora: fora.to_vec(), destacar: &[], nivel: 0, expandir: false, caminho: &[] })?.first().and_then(|x| x.1.num())) }
fn escreve(n: f64, f: &str) -> String { consulta::padrao(&V::Num(n), if f.is_empty() && n.fract() != 0.0 { "#,##0.00" } else { f }) }
fn pct(x: f64) -> String { crate::fmt::formatar(&V::Num(x), "0.0%") }
/// Filtros do ponto: uma lista pronta ou a posição no eixo.
fn ponto(ev: &Ev, v: &Value, fora: &[&[Value]], p: &Value) -> Result<(Vec<Value>, String)> {
    if let Some(l) = p.as_array() { let n = l.last().and_then(|f| f["valor"].as_array()).and_then(|x| x.first()).map(|x| match x { Value::String(s) => super::tabela::ler_data(s).filter(|_| s.len() >= 10 && s.contains('-')).map_or(s.clone(), |d| V::Date(d).txt()), Value::Null => "(Em branco)".into(), x => x.to_string() }).unwrap_or_default(); return Ok((l.clone(), n)) }
    let i = p.as_u64().ok_or_else(|| anyhow!("o ponto é a posição no eixo ou uma lista de filtros"))? as usize; let ei = lista(&v["campos"], "eixo"); let f = ei.first().ok_or_else(|| anyhow!("este visual não tem eixo"))?;
    let d = consulta::grafico(ev, &Pedido { visual: v, fora: fora.to_vec(), destacar: &[], nivel: 0, expandir: false, caminho: &[] })?; let k = d.chaves.get(i).and_then(|k| k.first()).ok_or_else(|| anyhow!("não há ponto na posição {i}"))?;
    Ok((vec![json!({"tabela": f["tabela"], "coluna": f["coluna"], "op": "em", "valor": [k]})], d.cats[i].clone()))
}
fn colunas_de(ev: &Ev, fs: &[Value]) -> Vec<C> { fs.iter().filter_map(|f| ev.m.campo(txt(f, "tabela"), txt(f, "coluna")).ok()).collect() }
/// Une os filtros dos dois pontos: mesma coluna, os dois valores.
fn une(a: &[Value], b: &[Value]) -> Vec<Value> { a.iter().map(|f| { let mut f = f.clone(); if let Some(g) = b.iter().find(|g| g["tabela"] == f["tabela"] && g["coluna"] == f["coluna"]) { let mut l = lista(&f, "valor").to_vec(); for x in lista(g, "valor") { if !l.contains(x) { l.push(x.clone()) } } f["valor"] = json!(l) } f }).collect() }

/// Explica o aumento ou a diminuição entre dois pontos do eixo.
pub fn explicar_mudanca(c: &Ctx, a: &Value) -> Result<Value> {
    let (d, m) = com_modelo(c, a)?; let (p, v) = acha_visual(&d, a)?; let fs = filtros_de(&d, p, txt(v, "id")); let ev = Ev::new(&m); let proprios = lista(v, "filtros"); let fora: Vec<&[Value]> = vec![&fs, lista(a, "selecao"), proprios];
    let f = lista(&v["campos"], "valores").get(a["valor"].as_u64().unwrap_or(0) as usize).ok_or_else(|| anyhow!("este visual não tem valor para explicar"))?; let ei = lista(&v["campos"], "eixo"); if ei.is_empty() { bail!("a comparação precisa de um eixo") }
    let ((fa, na), (fb, nb)) = (ponto(&ev, v, &fora[..2], &a["de"])?, ponto(&ev, v, &fora[..2], &a["ate"])?); if fa == fb { bail!("escolha dois pontos diferentes") }
    let (ta, tb) = (total(&ev, &fora, &fa, f)?.unwrap_or(0.0), total(&ev, &fora, &fb, f)?.unwrap_or(0.0)); let dif = tb - ta; if dif == 0.0 { bail!("o valor é igual nos dois pontos") }
    let usados = colunas_de(&ev, &fa); let mut o = vec![]; let mut fmt = consulta::valor(&m, f)?.fmt; let t0 = Instant::now();
    for k in candidatos(&ev, &usados, lista(a, "campos"), 200) {
        if t0.elapsed().as_secs() > 20 { break } let um = std::slice::from_ref(&k); let (Ok((x, fm)), Ok((y, _))) = (reparte(&ev, &fora, &fa, um, f), reparte(&ev, &fora, &fb, um, f)) else { continue }; if !fm.is_empty() { fmt = fm }
        let mut l: Vec<(String, Value, f64, f64)> = x.into_iter().map(|i| (i.nome, i.chave, i.v, 0.0)).collect(); for i in y { match l.iter_mut().find(|z| z.1 == i.chave) { Some(z) => z.3 = i.v, None => l.push((i.nome, i.chave, 0.0, i.v)) } }
        // campo sem ligação repete o total em todos os itens
        if l.len() < 2 || l.iter().all(|i| i.2 == ta && i.3 == tb) { continue }
        // força: quanto a mudança de cada item se afasta da mudança que teria se todos andassem juntos
        let r = if ta != 0.0 { tb / ta } else { 0.0 }; let peso: f64 = l.iter().map(|i| (i.2 * r).abs() + i.3.abs()).sum(); let forca = if peso > 0.0 { (l.iter().map(|i| (i.3 - i.2 * r).abs()).sum::<f64>() / peso).min(1.0) } else { 0.0 };
        l.sort_by(|p, q| (q.3 - q.2).abs().total_cmp(&(p.3 - p.2).abs())); let n = l.len(); let maior = l[0].clone(); let itens: Vec<Value> = l.iter().take(10).map(|i| json!({"nome": i.0, "chave": i.1, "de": i.2, "ate": i.3, "dif": i.3 - i.2, "t_de": escreve(i.2, &fmt), "t_ate": escreve(i.3, &fmt), "t_dif": escreve(i.3 - i.2, &fmt)})).collect();
        let nome = consulta::dim(&m, &k)?.nome; let junto = une(&fa, &fb); let vis = |tipo: &str| json!({"tipo": tipo, "titulo": format!("{} por {}: {na} e {nb}", consulta::valor(&m, f).map(|v| v.nome).unwrap_or_default(), nome), "campos": if tipo == "cascata" { json!({"eixo": ei, "valores": [f], "detalhes": [k]}) } else { json!({"eixo": ei, "valores": [f], "legenda": [k]}) }, "filtros": proprios.iter().cloned().chain(junto.clone()).collect::<Vec<_>>()});
        o.push(json!({"campo": k, "nome": nome, "itens": itens, "outros": n.saturating_sub(10), "forca": forca, "frase": format!("{} teve a maior {}: de {} para {}", maior.0, if maior.3 >= maior.2 { "alta" } else { "queda" }, escreve(maior.2, &fmt), escreve(maior.3, &fmt)), "visuais": {"cascata": vis("cascata"), "colunas_100": vis("colunas_100"), "faixas": vis("faixas"), "barras": vis("barras")}}))
    }
    o.sort_by(|x, y| y["forca"].as_f64().unwrap_or(0.0).total_cmp(&x["forca"].as_f64().unwrap_or(0.0))); o.truncate(10);
    Ok(json!({"de": na, "ate": nb, "valor_de": escreve(ta, &fmt), "valor_ate": escreve(tb, &fmt), "dif": escreve(dif, &fmt), "pct": if ta != 0.0 { json!(pct(dif / ta.abs())) } else { Value::Null }, "subiu": dif > 0.0, "explicacoes": o}))
}
/// Compara como um ponto se reparte com como o todo se reparte.
pub fn explicar_distribuicao(c: &Ctx, a: &Value) -> Result<Value> {
    let (d, m) = com_modelo(c, a)?; let (p, v) = acha_visual(&d, a)?; let fs = filtros_de(&d, p, txt(v, "id")); let ev = Ev::new(&m); let proprios = lista(v, "filtros"); let fora: Vec<&[Value]> = vec![&fs, lista(a, "selecao"), proprios];
    let f = lista(&v["campos"], "valores").get(a["valor"].as_u64().unwrap_or(0) as usize).ok_or_else(|| anyhow!("este visual não tem valor para comparar"))?; let (fp, np) = ponto(&ev, v, &fora[..2], &a["ponto"])?; let usados = colunas_de(&ev, &fp); let mut o = vec![]; let t0 = Instant::now();
    for k in candidatos(&ev, &usados, lista(a, "campos"), 200) {
        if t0.elapsed().as_secs() > 20 { break } let um = std::slice::from_ref(&k); let (Ok((todo, fm)), Ok((parte, _))) = (reparte(&ev, &fora, &[], um, f), reparte(&ev, &fora, &fp, um, f)) else { continue };
        let (st, sp): (f64, f64) = (todo.iter().map(|i| i.v.max(0.0)).sum(), parte.iter().map(|i| i.v.max(0.0)).sum()); if todo.len() < 2 || st <= 0.0 || sp <= 0.0 || todo.iter().all(|i| i.v == todo[0].v) && parte.len() == todo.len() && parte.iter().all(|i| i.v == parte[0].v) { continue }
        let mut l: Vec<(&Item, f64, f64, f64)> = todo.iter().map(|t| { let q = parte.iter().find(|i| i.chave == t.chave).map_or(0.0, |i| i.v); (t, q.max(0.0) / sp, t.v.max(0.0) / st, q) }).collect(); let forca = l.iter().map(|x| (x.1 - x.2).abs()).sum::<f64>() / 2.0; if forca < 0.01 { continue }
        let m1 = l.iter().max_by(|x, y| (x.1 - x.2).abs().total_cmp(&(y.1 - y.2).abs())).map(|x| (x.0.nome.clone(), x.1, x.2)).unwrap_or_default(); l.sort_by(|x, y| y.2.total_cmp(&x.2)); let n = l.len();
        let nome = consulta::dim(&m, &k)?.nome; o.push(json!({"campo": k, "nome": nome, "forca": forca, "itens": l.iter().take(10).map(|x| json!({"nome": x.0.nome, "chave": x.0.chave, "parte": x.1, "todo": x.2, "t_parte": pct(x.1), "t_todo": pct(x.2), "valor": escreve(x.3, &fm)})).collect::<Vec<_>>(), "outros": n.saturating_sub(10), "frase": format!("{} é {} em {np} e {} no todo", m1.0, pct(m1.1), pct(m1.2)),
            "visuais": {"colunas": {"tipo": "colunas", "titulo": format!("{np}: {nome}"), "campos": {"eixo": [k], "valores": [f]}, "filtros": proprios.iter().chain(&fp).cloned().collect::<Vec<_>>()}}}))
    }
    o.sort_by(|x, y| y["forca"].as_f64().unwrap_or(0.0).total_cmp(&x["forca"].as_f64().unwrap_or(0.0))); o.truncate(10); Ok(json!({"ponto": np, "explicacoes": o}))
}

// ---------- achados automáticos ----------
fn media(v: &[f64]) -> f64 { v.iter().sum::<f64>() / v.len().max(1) as f64 }
fn desvio(v: &[f64]) -> f64 { let m = media(v); (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len().max(1) as f64).sqrt() }
/// Quanto a reta explica da série.
fn r2(v: &[f64]) -> (f64, f64) { let p: Vec<(f64, f64)> = v.iter().enumerate().map(|(i, x)| (i as f64, *x)).collect(); let Some((s, b)) = analise::reta(&p) else { return (0.0, 0.0) }; let t = desvio(v).powi(2) * v.len() as f64; if t <= 0.0 { return (0.0, 0.0) } (s, 1.0 - p.iter().map(|(x, y)| (y - s * x - b).powi(2)).sum::<f64>() / t) }
/// Achados numa lista de categorias em ordem decrescente: (tipo, força, item).
fn por_categoria(v: &[f64]) -> Vec<(&'static str, f64, usize)> {
    let n = v.len(); let mut o = vec![]; if n < 3 { return o } let s: f64 = v.iter().sum(); let pos = v.iter().all(|x| *x >= 0.0); let resto = desvio(&v[1..]).max(media(v).abs() * 0.05);
    if pos && s > 0.0 && v[0] / s >= 0.5 { o.push(("dominante", v[0] / s, 0)) } else if n >= 4 && resto > 0.0 && (v[0] - v[1]) / resto >= 1.5 { o.push(("maiores", ((v[0] - v[1]) / resto / 4.0).min(1.0), 0)) }
    let (u, w) = (v[n - 1], v[n - 2]); let r = desvio(&v[..n - 1]).max(media(v).abs() * 0.05); if n >= 4 && r > 0.0 && (w - u) / r >= 1.5 { o.push(("menores", ((w - u) / r / 4.0).min(1.0), n - 1)) }
    let m = media(v).abs(); if n >= 4 && m > 0.0 && desvio(v) / m < 0.05 { o.push(("constante", 1.0 - desvio(v) / m * 10.0, 0)) } o
}
/// Achados numa série no tempo: (tipo, força, ponto).
fn no_tempo(v: &[f64]) -> Vec<(&'static str, f64, usize)> {
    let n = v.len(); let mut o = vec![]; if n < 6 { return o } let (s, r) = r2(v); let rel = (s * (n - 1) as f64).abs() / media(v).abs().max(1e-9); if r >= 0.6 && rel > 0.1 { o.push(("tendencia", r, 0)) }
    let k = analise::estacao(v); if k > 1 && n > 2 * k { o.push(("sazonalidade", 0.7, k)) }
    if k <= 1 { if let Some((i, z)) = analise::anomalias(&v.iter().map(|x| Some(*x)).collect::<Vec<_>>(), 60.0).iter().enumerate().filter_map(|(i, x)| x.filter(|x| x.3).map(|x| (i, (v[i] - x.0).abs() / (x.2 - x.0).abs().max(1e-9)))).max_by(|a, b| a.1.total_cmp(&b.1)) { o.push(("atipico", (z / 3.0).min(1.0), i)) } }
    // mudança de patamar: o corte que mais separa as médias, quando uma reta não explica
    if r < 0.75 { if let Some((i, z)) = (3..=n - 3).map(|i| { let (a, b) = v.split_at(i); let d = ((desvio(a).powi(2) * a.len() as f64 + desvio(b).powi(2) * b.len() as f64) / n as f64).sqrt(); (i, (media(b) - media(a)).abs() / d.max(media(v).abs() * 0.01).max(1e-9)) }).max_by(|a, b| a.1.total_cmp(&b.1)) { if z >= 3.0 { o.push(("mudanca", (z / 8.0).min(1.0), i)) } } } o
}
fn correlacao(a: &[f64], b: &[f64]) -> f64 { let (x, y) = (media(a), media(b)); let d = desvio(a) * desvio(b) * a.len() as f64; if d <= 0.0 { 0.0 } else { a.iter().zip(b).map(|(p, q)| (p - x) * (q - y)).sum::<f64>() / d } }

/// Até 32 cartões com o que chama atenção no modelo inteiro, numa tabela ou num visual.
pub fn insights(c: &Ctx, a: &Value) -> Result<Value> {
    let (d, m) = com_modelo(c, a)?; let ev = Ev::new(&m); let foco = a["id"].is_string(); let vz: Vec<Value> = vec![]; let (fs, proprios, vis) = if foco { let (p, v) = acha_visual(&d, a)?; (filtros_de(&d, p, txt(v, "id")), lista(v, "filtros").to_vec(), Some(v)) } else { (vz.clone(), vz.clone(), None) }; let fora: Vec<&[Value]> = vec![&fs, lista(a, "selecao"), &proprios]; let so = txt(a, "tabela");
    let mut vals: Vec<Value> = match vis { Some(v) => lista(&v["campos"], "valores").iter().chain(lista(&v["campos"], "linhas2")).filter(|f| consulta::valor(&m, f).is_ok()).cloned().collect(), None => m.meds.iter().filter(|x| x.ast.is_ok() && !x.oculta && (so.is_empty() || x.tabela == so)).map(|x| json!({"medida": x.nome})).collect() };
    if !foco { for t in m.tabs.iter().filter(|t| !t.oculta && !t.param && (so.is_empty() || t.nome == so)) { for k in t.cols.iter().filter(|k| !k.oculta && k.auto_de.is_none() && k.numerica() && super::modelo::agregacao(k) != "nenhuma") { let n = crate::dados::banco::norm(&k.nome); if !(n == "id" || n.ends_with(" id") || n.starts_with("id ") || n.ends_with("_id") || n.contains("codigo") || n == "ano") { vals.push(json!({"tabela": t.nome, "coluna": k.nome})) } } } } vals.truncate(8); if vals.is_empty() { bail!("não há números para analisar") }
    let dims = candidatos(&ev, &[], &[], 60); let tempos: Vec<Vec<Value>> = m.tabs.iter().filter(|t| !t.oculta).flat_map(|t| t.cols.iter().enumerate().filter(|(_, k)| k.e_data() && !k.oculta && k.auto_de.is_none()).map(|(ci, k)| { let p = |s: &str| json!({"tabela": t.nome, "coluna": format!("{}.{s}", k.nome)}); if k.dict.len() <= 45 || !t.cols.iter().any(|x| x.auto_de == Some(ci)) { vec![json!({"tabela": t.nome, "coluna": k.nome})] } else { vec![p("Ano"), p("Mês")] } })).take(3).collect();
    let nm = |f: &Value| consulta::valor(&m, f).map(|v| v.nome).unwrap_or_default(); let nd = |f: &Value| consulta::dim(&m, f).map(|d| d.nome).unwrap_or_default(); let mut o: Vec<(f64, Value)> = vec![]; let t0 = Instant::now(); let acabou = || t0.elapsed().as_millis() > 9000;
    let poe = |o: &mut Vec<(f64, Value)>, tipo: &str, forca: f64, titulo: String, frase: String, visual: Value| o.push((forca, json!({"tipo": tipo, "forca": forca, "titulo": titulo, "frase": frase, "visual": visual}))); let spec = |tipo: &str, campos: Value, formato: Value| json!({"tipo": tipo, "campos": campos, "filtros": proprios, "formato": formato});
    let mut guardado: Vec<(usize, usize, Vec<Item>)> = vec![];
    for (vi, f) in vals.iter().enumerate() {
        let n = nm(f); let tudo = total(&ev, &fora, &[], f)?; for (di, k) in dims.iter().enumerate() {
            if acabou() { break } let Ok((mut l, fm)) = reparte(&ev, &fora, &[], std::slice::from_ref(k), f) else { continue }; if l.len() < 2 || l.iter().all(|i| Some(i.v) == tudo) { continue } l.sort_by(|a, b| b.v.total_cmp(&a.v)); let v: Vec<f64> = l.iter().map(|i| i.v).collect(); let dn = nd(k);
            for (tp, fo, i) in por_categoria(&v) { let x = &l[i]; let (t, s) = match tp { "dominante" => (format!("{} concentra {n}", x.nome), format!("{} responde por {} de {n}.", x.nome, pct(x.v / v.iter().sum::<f64>()))), "maiores" => (format!("{} se destaca em {n}", x.nome), format!("{} tem {} em {n}, bem acima dos outros itens de {dn}.", x.nome, escreve(x.v, &fm))), "menores" => (format!("{} fica para trás em {n}", x.nome), format!("{} tem {} em {n}, bem abaixo dos outros itens de {dn}.", x.nome, escreve(x.v, &fm))), _ => (format!("{n} quase não muda por {dn}"), format!("{n} fica entre {} e {} em todos os itens de {dn}.", escreve(v[v.len() - 1], &fm), escreve(v[0], &fm))) }; poe(&mut o, tp, fo, t, s, spec(if tp == "dominante" && l.len() <= 6 { "rosca" } else { "colunas" }, json!({"eixo": [k], "valores": [f]}), json!({}))) }
            if l.len() >= 6 { guardado.push((vi, di, l)) }
        }
        for t in &tempos {
            if acabou() { break } let Ok((l, fm)) = reparte(&ev, &fora, &[], t, f) else { continue }; if l.iter().all(|i| Some(i.v) == tudo) { continue } let v: Vec<f64> = l.iter().map(|i| i.v).collect(); let cp = json!({"eixo": t, "valores": [f]});
            for (tp, fo, i) in no_tempo(&v) { let (t1, s, fx) = match tp { "tendencia" => { let sobe = r2(&v).0 > 0.0; (format!("{n} em {}", if sobe { "alta" } else { "queda" }), format!("{n} {} ao longo do tempo: de {} para {}.", if sobe { "cresce" } else { "cai" }, escreve(v[0], &fm), escreve(v[v.len() - 1], &fm)), json!({"tendencia": true})) } "sazonalidade" => (format!("{n} se repete em ciclos"), format!("O desenho de {n} se repete a cada {i} períodos."), json!({})), "atipico" => (format!("{n} fora do comum em {}", l[i].nome), format!("{n} foi {} em {}, longe do esperado.", escreve(v[i], &fm), l[i].nome), json!({"anomalias": {"ligada": true}})), _ => (format!("{n} mudou de patamar em {}", l[i].nome), format!("A média de {n} passou de {} para {} a partir de {}.", escreve(media(&v[..i]), &fm), escreve(media(&v[i..]), &fm), l[i].nome), json!({})) }; poe(&mut o, tp, fo, t1, s, json!({"tipo": "linha", "campos": cp, "filtros": proprios, "formato": fx, "expandir": t.len() > 1})) }
            // fatia de um item que quase não varia com o tempo
            if v.len() >= 6 { for k in dims.iter().take(8) { if acabou() { break } let Ok((g, _)) = reparte(&ev, &fora, &[], std::slice::from_ref(k), f) else { continue }; if g.len() < 2 || g.len() > 10 || g.iter().all(|i| Some(i.v) == tudo) { continue } let Some(m1) = g.iter().max_by(|a, b| a.v.total_cmp(&b.v)) else { continue }; let fi = json!([{"tabela": k["tabela"], "coluna": k["coluna"], "op": "em", "valor": [m1.chave]}]); let Ok((h, _)) = reparte(&ev, &fora, lista(&json!({"f": fi}), "f"), t, f) else { continue }; if h.len() != l.len() { continue } let q: Vec<f64> = h.iter().zip(&v).filter(|x| *x.1 > 0.0).map(|(a, b)| a.v / b).collect(); if q.len() < 6 || media(&q) < 0.1 || media(&q) > 0.95 { continue } let cv = desvio(&q) / media(&q); if cv < 0.08 { poe(&mut o, "proporcao", 0.8 - cv, format!("{} mantém a mesma fatia de {n}", m1.nome), format!("{} fica perto de {} de {n} em todo o período.", m1.nome, pct(media(&q))), json!({"tipo": "colunas_100", "campos": {"eixo": t, "valores": [f], "legenda": [k]}, "filtros": proprios, "formato": {}, "expandir": t.len() > 1})) } } }
        }
    }
    for (i, x) in guardado.iter().enumerate() { for y in &guardado[i + 1..] { if x.1 != y.1 || x.0 == y.0 { continue } let (mut p, mut q) = (vec![], vec![]); for a in &x.2 { if let Some(b) = y.2.iter().find(|b| b.chave == a.chave) { p.push(a.v); q.push(b.v) } } if p.len() < 6 { continue } let r = correlacao(&p, &q); if r.abs() < 0.85 { continue } let (na, nb, dn) = (nm(&vals[x.0]), nm(&vals[y.0]), nd(&dims[x.1])); poe(&mut o, "correlacao", r.abs() * 0.9, format!("{na} e {nb} andam {}", if r > 0.0 { "juntos" } else { "em sentidos opostos" }), format!("Entre os itens de {dn}, quando {na} sobe, {nb} {}.", if r > 0.0 { "também sobe" } else { "desce" }), spec("dispersao", json!({"eixo": [dims[x.1]], "valores": [vals[x.0], vals[y.0]]}), json!({}))) } }
    // os mais fortes primeiro, sem deixar um tipo só tomar a lista
    o.sort_by(|a, b| b.0.total_cmp(&a.0)); let mut visto: std::collections::HashMap<String, usize> = Default::default(); let mut l: Vec<(usize, f64, Value)> = o.into_iter().map(|(f, v)| { let n = visto.entry(txt(&v, "tipo").into()).or_insert(0); *n += 1; (*n - 1, f, v) }).collect(); l.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
    let n = l.len(); let max = a["max"].as_u64().unwrap_or(32).clamp(1, 32) as usize; let pula = a["pular"].as_u64().unwrap_or(0) as usize; let pula = if pula >= n { 0 } else { pula }; Ok(json!({"total": n, "pular": pula, "cartoes": l.into_iter().skip(pula).take(max).map(|x| x.2).collect::<Vec<_>>(), "parcial": acabou()}))
}

// ---------- registros por trás do número ----------
/// Linhas do modelo que formam um ponto do visual, com os filtros valendo. Com `formato`, vira arquivo (dados subjacentes).
pub fn registros(c: &Ctx, a: &Value) -> Result<Value> {
    let (d, m) = com_modelo(c, a)?; let (p, v) = acha_visual(&d, a)?; let arquivo = a["formato"].is_string(); if arquivo { permite(&d, a, true)? } let fs = filtros_de(&d, p, txt(v, "id")); let ev = Ev::new(&m); let campos = &v["campos"]; let fora: Vec<&[Value]> = vec![&fs, lista(a, "selecao"), lista(v, "filtros"), lista(a, "ponto")];
    let (cx, _) = consulta::contexto(&ev, &Cx::default(), &fora)?; let med = lista(campos, "valores").iter().chain(lista(campos, "linhas2")).find_map(|f| m.med(txt(f, "medida")));
    // a medida pode dizer quais linhas mostrar
    if let (Some(i), None) = (med.filter(|i| m.meds[*i].detalhe.is_some()), a["tabela"].as_str()) { let t = ev.detalhar(i, &Rc::new(cx.clone()))?; return devolve(&d, a, &m.meds[i].nome, &t, vec![], arquivo) }
    let ligada = |f: &Value| m.tab(txt(f, "tabela")).filter(|t| m.tabs[*t].n > 0 && !m.tabs[*t].param); let pela_formula = |i: usize| { let x = &m.meds[i]; let s = x.formula.to_lowercase(); m.tabs.iter().position(|t| { let n = t.nome.to_lowercase(); t.n > 0 && (s.contains(&format!("'{n}'")) || s.contains(&format!("{n}["))) }).or_else(|| m.tab(&x.tabela).filter(|t| m.tabs[*t].n > 0)) };
    let t = match a["tabela"].as_str() { Some(n) => m.tab(n).ok_or_else(|| anyhow!("tabela não encontrada: {n}"))?, None => ["valores", "linhas2", "eixo", "linhas", "colunas", "tarefas"].iter().flat_map(|k| lista(campos, k)).find_map(|f| match m.med(txt(f, "medida")) { Some(i) => pela_formula(i), None => ligada(f) }).ok_or_else(|| anyhow!("não achei a tabela por trás deste número"))? };
    let tb = &m.tabs[t]; let disp: Vec<usize> = (0..tb.cols.len()).filter(|i| tb.cols[*i].auto_de.is_none() && !tb.cols[*i].oculta).collect(); let quer: Vec<&str> = lista(a, "colunas").iter().filter_map(Value::as_str).collect(); let ix: Vec<usize> = if quer.is_empty() { disp.clone() } else { disp.iter().copied().filter(|i| quer.contains(&&*tb.cols[*i].nome)).collect() }; if ix.is_empty() { bail!("escolha pelo menos uma coluna") }
    let ls = ev.linhas(t, &cx); let mut r = Tab::new(ix.iter().map(|i| tb.cols[*i].nome.clone()).collect()); r.tipos = ix.iter().map(|i| tb.cols[*i].tipo.clone()).collect(); r.rows = ls.iter().filter(|l| (**l as usize) < tb.n).map(|l| ix.iter().map(|i| tb.cols[*i].v(*l as usize).clone()).collect()).collect();
    if !arquivo { let fm: Vec<&str> = ix.iter().map(|i| &*tb.cols[*i].formato).collect(); let de = a["inicio"].as_u64().unwrap_or(0) as usize; let n = a["limite"].as_u64().unwrap_or(500).clamp(1, 30_000) as usize; return Ok(json!({"tabela": tb.nome, "total": r.rows.len(), "colunas": ix.iter().map(|i| json!({"nome": tb.cols[*i].nome, "num": tb.cols[*i].numerica()})).collect::<Vec<_>>(), "disponiveis": disp.iter().map(|i| &tb.cols[*i].nome).collect::<Vec<_>>(), "linhas": r.rows.iter().skip(de).take(n).map(|l| l.iter().zip(&fm).map(|(v, f)| if v.vazio() { String::new() } else { consulta::padrao(v, f) }).collect::<Vec<_>>()).collect::<Vec<_>>()})) }
    devolve(&d, a, &tb.nome.clone(), &r, vec![], arquivo)
}
fn devolve(_d: &Value, a: &Value, nome: &str, t: &Tab, _x: Vec<Value>, arquivo: bool) -> Result<Value> {
    if arquivo { let mut t = t.clone(); let max = match txt(a, "formato") { "xlsx" => 150_000, _ => 30_000 }; let corta = t.rows.len() > max; t.rows.truncate(max); let mut r = dados_em(a, &t, &nome.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], " "))?; if corta { r["aviso"] = json!(format!("O arquivo leva as primeiras {max} linhas.")) } return Ok(r) }
    let n = a["limite"].as_u64().unwrap_or(500).clamp(1, 30_000) as usize; Ok(json!({"tabela": nome, "total": t.rows.len(), "colunas": t.cols.iter().zip(&t.tipos).map(|(n, t)| json!({"nome": n, "num": matches!(&**t, "inteiro" | "decimal" | "moeda" | "percentual")})).collect::<Vec<_>>(), "disponiveis": [], "linhas": t.rows.iter().take(n).map(|l| l.iter().map(|v| if v.vazio() { String::new() } else { consulta::padrao(v, "") }).collect::<Vec<_>>()).collect::<Vec<_>>()}))
}
/// O autor decide o que o leitor pode exportar: tudo, só o resumido ou nada.
pub fn permite(d: &Value, a: &Value, subjacente: bool) -> Result<()> { if a["leitor"] != true { return Ok(()) } match txt(&d["opcoes"], "exportacao") { "nada" => bail!("quem fez este relatório não permite exportar dados"), "resumido" if subjacente => bail!("quem fez este relatório só permite exportar os dados resumidos"), _ => Ok(()) } }

// ---------- exportar com o layout da tela ----------
/// Máscara do Excel parecida com o texto mostrado.
fn mascara(t: &str) -> String { let casas = t.rsplit_once(',').map_or(0, |x| x.1.chars().take_while(char::is_ascii_digit).count()); let mut m = if t.contains('.') || casas > 0 && t.len() > 6 { "#,##0".to_owned() } else { "0".into() }; if casas > 0 { m += "."; m += &"0".repeat(casas) } if t.trim_end().ends_with('%') { m += "%" } if t.contains("R$") { m = format!("\"R$\" {m}") } m }
/// Tabela ou matriz como aparece: cabeçalhos juntos, recuos, totais em negrito e cores.
pub fn com_layout(g: &Value, aba: &str) -> Result<Vec<u8>> {
    use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Workbook}; if !g["corpo"].is_array() { bail!("só tabela e matriz têm layout para exportar") } let mut wb = Workbook::new(); let sh = wb.add_worksheet(); let n: String = aba.chars().filter(|c| !"[]:*?/\\'".contains(*c)).take(31).collect(); if !n.is_empty() { sh.set_name(n)?; }
    let cor = |s: &str| super::grafico::cor_ok(s).filter(|s| s.len() == 7).and_then(|s| u32::from_str_radix(&s[1..], 16).ok()).map(Color::RGB); let vz = vec![]; let cab = g["cab"].as_array().unwrap_or(&vz); let mut ls: Vec<(&Value, &str)> = cab.iter().map(|l| (l, "cab")).collect(); for l in lista(g, "corpo") { ls.push((&l["c"], txt(l, "tipo"))) } if g["total"].is_object() { ls.push((&g["total"]["c"], "total")) }
    for (l, (cs, tipo)) in ls.iter().enumerate() {
        let mut col = 0u16; for x in cs.as_array().into_iter().flatten() {
            let t = txt(x, "t"); let mut f = Format::new(); let e = |k: &str| txt(x, k); if *tipo == "cab" { f = f.set_bold().set_border_bottom(FormatBorder::Thin) } else if *tipo != "dado" { f = f.set_bold() } if let Some(c) = cor(e("c")) { f = f.set_font_color(c) } if let Some(c) = cor(e("f")) { f = f.set_background_color(c) } if let Some(r) = x["n"].as_u64().filter(|r| *r > 0) { f = f.set_indent(r.min(15) as u8) }
            let w = x["cs"].as_u64().unwrap_or(1).clamp(1, 1000) as u16; if w > 1 { sh.merge_range(l as u32, col, l as u32, col + w - 1, t, &f.set_align(FormatAlign::Center))?; } else if let Some(v) = x["v"].as_f64() { sh.write_number_with_format(l as u32, col, v, &f.set_num_format(mascara(t)))?; } else { sh.write_string_with_format(l as u32, col, t.chars().take(32_767).collect::<String>(), &f)?; } col += w
        }
    }
    sh.autofit(); if !cab.is_empty() { sh.set_freeze_panes(cab.len() as u32, 0)?; } Ok(wb.save_to_buffer()?)
}
pub fn exportar_layout(ev: &Ev, v: &Value, fs: &[Value], a: &Value, nome: &str) -> Result<Value> {
    let vz: Vec<Value> = vec![]; let p = Pedido { visual: v, fora: vec![fs, lista(a, "selecao")], destacar: &vz, nivel: 0, expandir: !a["abertas"].is_array(), caminho: &vz }; let ab = a["abertas"].as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect::<HashSet<_>>());
    let r = match txt(v, "tipo") { "tabela" => grade::tabela(ev, &p, 30_000)?, "matriz" => grade::matriz(ev, &p, ab.as_ref())?, _ => bail!("só tabela e matriz têm layout para exportar") }; crate::saida(a, &format!("{nome}.xlsx"), "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", &com_layout(&r["grade"], nome)?)
}

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn categorias_e_tempo() {
        let q = |v: &[f64]| por_categoria(v).into_iter().map(|x| x.0).collect::<Vec<_>>(); assert_eq!(q(&[90.0, 5.0, 5.0]), ["dominante"]); assert_eq!(q(&[50.0, 21.0, 20.0, 19.0, 18.0]), ["maiores"]); assert_eq!(q(&[52.0, 51.0, 50.0, 49.0, 10.0]), ["menores"]); assert!(q(&[100.0, 99.0, 98.0, 98.0]).contains(&"constante")); assert!(q(&[10.0, 8.0, 6.0, 5.0]).is_empty());
        let q = |v: &[f64]| no_tempo(v).into_iter().map(|x| x.0).collect::<Vec<_>>(); assert_eq!(q(&(0..12).map(|i| 100.0 + 10.0 * i as f64).collect::<Vec<_>>()), ["tendencia"]); let s: Vec<f64> = (0..24).map(|i| [10.0, 20.0, 40.0, 20.0][i % 4] + 100.0).collect(); assert!(q(&s).contains(&"sazonalidade")); let mut p = vec![100.0, 101.0, 99.0, 100.0, 102.0, 100.0, 99.0, 101.0, 100.0, 101.0, 100.0, 99.0]; p[6] = 190.0; assert!(q(&p).contains(&"atipico"), "{:?}", q(&p)); assert!(q(&[10.0, 11.0, 10.0, 11.0, 10.0, 30.0, 31.0, 30.0, 31.0, 30.0]).contains(&"mudanca"));
        assert!((correlacao(&[1.0, 2.0, 3.0], &[2.0, 4.0, 6.0]) - 1.0).abs() < 1e-9 && correlacao(&[1.0, 2.0, 3.0], &[3.0, 2.0, 1.0]) < -0.99); assert_eq!(mascara("R$ 1.234,50"), "\"R$\" #,##0.00"); assert_eq!(mascara("12,5%"), "0.0%"); assert_eq!(mascara("1.234"), "#,##0");
    }
}
