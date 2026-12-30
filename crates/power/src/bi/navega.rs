//! Navegação do relatório: indicadores, navegadores de página, detalhamento entre relatórios, avisos e gravação de dados.
use super::{consulta::{self, dim, lista, rotulo, texto_din, valor}, dax::{Cx, Ev}, grafico::{cor_ok, corta, esc, Out, Tema}, tabela::V, Loja};
use crate::{novo_id, txt};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{s, Ctx};
use std::rc::Rc;

// ---------- indicadores ----------
fn estado(p: &Value, a: &Value) -> Value { json!({"estado": lista(p, "visuais").iter().map(|v| (txt(v, "id").to_owned(), json!({"filtro": v["filtro"], "filtros": v["filtros"], "ordem": v["ordem"], "oculto": v["oculto"]}))).collect::<serde_json::Map<_, _>>(), "filtros": p["filtros"], "tela": a["tela"]}) }
/// criar, atualizar, aplicar, excluir, renomear, mover, agrupar e opcoes.
pub fn marcador(c: &Ctx, a: &Value) -> Result<Value> {
    let ac = s(a, "acao")?; let n = s(a, "relatorio")?;
    if ac == "aplicar" && a["leitor"] == true { let antes = { let mut d = Loja::new(c).ler(n)?; super::filtro::aplica(c, n, &mut d); d }; let mut d = antes.clone(); let r = aplica(&mut d, s(a, "id")?)?; super::filtro::leitor_estado(c, n, &antes, &d)?; return Ok(r) }
    Loja::new(c).editar(n, |d| {
        if ac == "aplicar" { return aplica(d, s(a, "id")?) }
        if ac == "criar" {
            let p = super::pag_ref(d, s(a, "pagina")?)?; let mut x = estado(p, a); x["id"] = json!(novo_id("k")); x["pagina"] = p["id"].clone(); x["nome"] = json!(if txt(a, "nome").is_empty() { format!("Indicador {}", lista(d, "marcadores").len() + 1) } else { txt(a, "nome").into() }); if a["opcoes"].is_object() { x["opcoes"] = a["opcoes"].clone() }
            super::arr(d, "marcadores").push(x.clone()); return Ok(x)
        }
        let id = s(a, "id")?.to_owned(); let i = lista(d, "marcadores").iter().position(|x| txt(x, "id") == id).ok_or_else(|| anyhow!("indicador não encontrado"))?;
        match ac {
            "excluir" => { super::arr(d, "marcadores").remove(i); }
            "renomear" => d["marcadores"][i]["nome"] = json!(s(a, "nome")?),
            "atualizar" => { let pid = a["pagina"].as_str().map_or_else(|| txt(&d["marcadores"][i], "pagina").to_owned(), str::to_owned); let p = super::pag_ref(d, &pid)?; let e = estado(p, a); let pid = p["id"].clone(); super::mescla(&mut d["marcadores"][i], &e); d["marcadores"][i]["pagina"] = pid; }
            "mover" => { let k = a["posicao"].as_u64().ok_or_else(|| anyhow!("falta 'posicao'"))? as usize; let l = super::arr(d, "marcadores"); let x = l.remove(i); l.insert(k.min(l.len()), x) }
            "agrupar" => super::mescla(&mut d["marcadores"][i], &json!({"grupo": if txt(a, "grupo").is_empty() { Value::Null } else { a["grupo"].clone() }})),
            "opcoes" => d["marcadores"][i]["opcoes"] = a["opcoes"].clone(),
            _ => bail!("ação desconhecida: {ac}"),
        }
        Ok(json!({"ok": true}))
    })
}
fn aplica(d: &mut Value, id: &str) -> Result<Value> {
    let k = lista(d, "marcadores").iter().find(|x| txt(x, "id") == id).cloned().ok_or_else(|| anyhow!("indicador não encontrado"))?; let o = &k["opcoes"]; let (dados, ver) = (o["dados"] != false, o["exibicao"] != false); let so = lista(o, "visuais");
    let p = super::pag(d, txt(&k, "pagina"))?; if dados && so.is_empty() { p["filtros"] = k["filtros"].clone() }
    for v in super::arr(p, "visuais") { let e = &k["estado"][txt(v, "id")]; if e.is_null() || !so.is_empty() && !so.contains(&v["id"]) { continue } let m: serde_json::Map<String, Value> = e.as_object().into_iter().flatten().filter(|(c, _)| if *c == "oculto" { ver } else { dados }).map(|(a, b)| (a.clone(), b.clone())).collect(); super::mescla(v, &Value::Object(m)) }
    Ok(json!({"pagina": if o["pagina_atual"] == false { Value::Null } else { k["pagina"].clone() }, "tela": if dados { k["tela"].clone() } else { Value::Null }, "visuais": so}))
}

// ---------- navegadores ----------
/// Botões das páginas ou dos indicadores, sempre iguais ao relatório de agora.
pub fn navegador(d: &Value, v: &Value, pagina: &str, w: f64, h: f64, t: &Tema) -> (String, Value) {
    let f = &v["formato"]; let marc = txt(v, "tipo") == "nav_marcadores"; let so = lista(f, "nav_itens"); let g = txt(f, "nav_grupo");
    let it: Vec<(String, String, bool)> = if marc { lista(d, "marcadores").iter().filter(|m| (g.is_empty() || txt(m, "grupo") == g) && (so.is_empty() || so.contains(&m["id"]))).map(|m| (txt(m, "id").into(), txt(m, "nome").into(), txt(v, "nav_atual") == txt(m, "id"))).collect() }
        else { lista(d, "paginas").iter().filter(|p| if so.is_empty() { (f["nav_ocultas"] == true || p["oculta"] != true) && (f["nav_dicas"] == true || p["dica"] != true) } else { so.contains(&p["id"]) }).map(|p| (txt(p, "id").into(), txt(p, "nome").into(), txt(p, "id") == pagina)).collect() };
    let mut o = Out { s: String::new() }; let n = it.len(); if n == 0 { o.t(w / 2.0, h / 2.0, if marc { "Crie um indicador para aparecer aqui" } else { "Nenhuma página para mostrar" }, 12.0, &t.sub, "middle", ""); return (o.s, json!({"itens": []})) }
    let e = f["nav_espaco"].as_f64().unwrap_or(4.0).clamp(0.0, 60.0); let cols = match txt(f, "nav_layout") { "vertical" => 1, "grade" => f["nav_colunas"].as_u64().map_or((n as f64).sqrt().ceil() as usize, |x| x as usize).clamp(1, n), _ => n }; let lins = n.div_ceil(cols);
    let (bw, bh) = (((w - e * (cols - 1) as f64) / cols as f64).max(8.0), ((h - e * (lins - 1) as f64) / lins as f64).max(8.0)); let px = f["nav_tamanho"].as_f64().unwrap_or(13.0).clamp(6.0, 60.0); let r = f["nav_raio"].as_f64().unwrap_or(4.0).clamp(0.0, 60.0);
    let c = |k: &str, p: &str| cor_ok(txt(f, k)).unwrap_or(p).to_owned(); let (cor, tx, ca, ta) = (c("nav_cor", "#ffffff"), c("nav_texto", &t.texto), c("nav_cor_atual", &t.cores[0]), c("nav_texto_atual", "#ffffff"));
    for (i, (id, nome, on)) in it.iter().enumerate() {
        let (x, y) = ((i % cols) as f64 * (bw + e), (i / cols) as f64 * (bh + e)); let (a, b) = if *on { (&ca, &ta) } else { (&cor, &tx) };
        o.s += &format!(r#"<g class="nv" role="button" tabindex="0" data-alvo="{}" aria-label="{}"{}>"#, esc(id), esc(nome), if *on { r#" aria-current="true""# } else { "" });
        o.r(x + 0.5, y + 0.5, bw - 1.0, bh - 1.0, a, &format!(r#"rx="{r}" stroke="{}""#, if *on { a } else { &t.grade })); o.t(x + bw / 2.0, y + bh / 2.0 + px * 0.35, &corta(nome, px, bw - 10.0), px, b, "middle", if *on { r#"font-weight="600""# } else { "" }); o.s += "</g>";
    }
    (o.s, json!({"itens": it.iter().map(|x| json!({"id": x.0, "nome": x.1, "atual": x.2})).collect::<Vec<_>>()}))
}

// ---------- detalhamento e dica ----------
/// Páginas de detalhamento de outros relatórios que aceitam estes campos.
pub fn destinos(c: &Ctx, a: &Value) -> Result<Value> {
    let eu = s(a, "relatorio")?; let cs = lista(a, "campos"); let l = Loja::new(c); let mut o = vec![]; let ig = |x: &Value, y: &Value| txt(x, "tabela").to_lowercase() == txt(y, "tabela").to_lowercase() && txt(x, "coluna").to_lowercase() == txt(y, "coluna").to_lowercase();
    for r in l.listar() { let n = txt(&r, "nome"); if n == eu || n.is_empty() { continue } let Ok(d) = l.ler(n) else { continue }; for p in lista(&d, "paginas") { let q = &p["detalhe"]; if q["entre_relatorios"] == true && lista(q, "campos").iter().any(|x| cs.iter().any(|y| ig(x, y))) { o.push(json!({"relatorio": n, "pagina": p["id"], "nome": p["nome"], "campos": q["campos"], "manter": q["manter"] != false})) } } }
    Ok(json!({"destinos": o}))
}
/// Desenho de uma página inteira com filtros a mais: serve à dica de página.
pub fn desenhar(c: &Ctx, a: &Value) -> Result<Value> { let (d, m) = super::com_modelo(c, a)?; let p = super::pag_ref(&d, s(a, "pagina")?)?; Ok(json!({"svg": super::pagina_svg_com(&d, &m, p, lista(a, "selecao")), "largura": p["largura"], "altura": p["altura"]})) }

// ---------- avisos ----------
/// Avisos do relatório: uma frase por medida (some quando vem vazia) ou as linhas de uma coluna de recados.
pub fn avisos(c: &Ctx, a: &Value) -> Result<Value> {
    let (d, m) = super::com_modelo(c, a)?; let ev = Ev::new(&m); let mut o = vec![];
    for (i, x) in lista(&d, "avisos").iter().enumerate() {
        if x["desligado"] == true { continue } let tipo = if txt(x, "tipo").is_empty() { "info" } else { txt(x, "tipo") }; let (cx, _) = consulta::contexto(&ev, &Cx::default(), &[lista(&d, "filtros"), lista(x, "filtros"), lista(a, "selecao")])?;
        let r = (|| -> Result<()> { if !txt(&x["campo"], "medida").is_empty() { let v = valor(&m, &x["campo"])?; let rc = Rc::new(cx.clone()); let y = ev.calc(&v.q, &rc)?; if !y.vazio() && !matches!(y, V::Bool(false)) { let t = if matches!(y, V::Bool(true)) { txt(x, "texto").to_owned() } else { texto_din(&v, &y, &ev.masc(&v.q, &rc)) }; if !t.is_empty() { o.push(json!({"aviso": i, "tipo": tipo, "texto": t})) } } } else { let q = dim(&m, &x["campo"])?; for l in consulta::agrupar(&ev, &cx, std::slice::from_ref(&q), &[], &[], &json!({}), 5)? { let v = ev.dv(&q, l.k[0]); if !v.vazio() { o.push(json!({"aviso": i, "tipo": tipo, "texto": rotulo(v, &q.fmt)})) } } } Ok(()) })();
        if let Err(e) = r { o.push(json!({"aviso": i, "tipo": "erro", "texto": format!("Aviso com problema: {e}")})) }
    }
    Ok(json!({"avisos": o}))
}
pub fn avisos_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let l = a["avisos"].as_array().ok_or_else(|| anyhow!("'avisos' é uma lista"))?; let (_, m) = super::com_modelo(c, a)?; for x in l { if txt(&x["campo"], "medida").is_empty() { dim(&m, &x["campo"])?; } else { valor(&m, &x["campo"])?; } }
    Loja::new(c).editar(s(a, "relatorio")?, |d| { d["avisos"] = json!(l); Ok(json!({"ok": true})) })
}

// ---------- gravação de dados pelo relatório ----------
/// Monta os valores e grava na tabela do app Dados. `formato.dados` do botão:
/// {tabela, operacao: criar|alterar|excluir, registro: fonte, valores: [{coluna, fonte}], sucesso}. Fonte: {tipo: fixo|campo|segmentacao, valor|campo|visual, padrao, obrigatorio}.
pub fn gravar(c: &Ctx, a: &Value) -> Result<Value> {
    let (d, m) = super::com_modelo(c, a)?; let p = super::pag_ref(&d, s(a, "pagina")?)?; let id = s(a, "id")?; let v = lista(p, "visuais").iter().find(|v| txt(v, "id") == id).ok_or_else(|| anyhow!("botão não encontrado"))?; let q = &v["formato"]["dados"]; let t = txt(q, "tabela"); if t.is_empty() { bail!("escolha a tabela do app Dados na ação do botão") }
    let ev = Ev::new(&m); let fs = super::filtros_de(&d, p, id); let sel = lista(a, "selecao"); let (cx, _) = consulta::contexto(&ev, &Cx::default(), &[&fs, sel])?; let cx = Rc::new(cx);
    let ler = |f: &Value, nome: &str| -> Result<Value> {
        let x = match txt(f, "tipo") {
            "campo" => { let k = &f["campo"]; if txt(k, "medida").is_empty() && txt(k, "op").is_empty() { let q = dim(&m, k)?; let l = ev.valores(q.c, &cx); let l: Vec<&V> = l.iter().map(|x| ev.dv(&q, *x)).filter(|x| !x.vazio()).collect(); match l.len() { 0 => Value::Null, 1 => l[0].js(), n => bail!("{nome}: selecione um só item ({n} estão valendo agora)") } } else { ev.calc(&valor(&m, k)?.q, &cx)?.js() } }
            "segmentacao" => { let s = lista(p, "visuais").iter().find(|x| x["id"] == f["visual"]).ok_or_else(|| anyhow!("{nome}: a segmentação ligada a este botão não existe mais"))?; if !txt(s, "texto_entrada").is_empty() { s["texto_entrada"].clone() } else { match &s["filtro"] { g if g["valor"].is_array() && txt(g, "op") == "em" => { let l = lista(g, "valor"); if l.len() > 1 { json!(l.iter().map(|x| x.as_str().map_or_else(|| x.to_string(), str::to_owned)).collect::<Vec<_>>().join(", ")) } else { l.first().cloned().unwrap_or(Value::Null) } } g if g["conds"].is_array() => g["conds"][0]["valor"].clone(), g => g["valor"].clone() } } }
            _ => f["valor"].clone(),
        };
        let vz = x.is_null() || x.as_str().is_some_and(|x| x.trim().is_empty()); if !vz { return Ok(x) } if !f["padrao"].is_null() && f["padrao"] != "" { return Ok(f["padrao"].clone()) } if f["obrigatorio"] == true { bail!("preencha {nome}") } Ok(Value::Null)
    };
    let mut vs = serde_json::Map::new(); for x in lista(q, "valores") { let n = txt(x, "coluna"); let y = ler(&x["fonte"], if txt(x, "rotulo").is_empty() { n } else { txt(x, "rotulo") })?; if y.is_null() && x["fonte"]["pula_vazio"] == true { continue } vs.insert(n.into(), y); }
    let op = txt(q, "operacao"); let reg = if op == "criar" { Value::Null } else { let r = ler(&q["registro"], "o registro")?; if r.is_null() { bail!("selecione o registro que vai mudar") } r };
    let r = match op { "criar" => so_core::outro_app("dados", "salvar_registro", &json!({"tabela": t, "valores": vs})), "alterar" => so_core::outro_app("dados", "salvar_registro", &json!({"tabela": t, "id": reg, "valores": vs})), "excluir" => so_core::outro_app("dados", "excluir_registros", &json!({"tabela": t, "ids": [reg]})), _ => bail!("operação desconhecida: '{op}'") };
    let r = r.map_err(|e| anyhow!("Não deu para gravar: {e}"))?; let n = match op { "criar" => "Registro criado", "alterar" => "Registro alterado", _ => "Registro excluído" }; Ok(json!({"mensagem": if txt(q, "sucesso").is_empty() { n } else { txt(q, "sucesso") }, "registro": r["_id"]}))
}
