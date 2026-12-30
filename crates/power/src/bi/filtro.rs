//! Filtros além do básico: período relativo, hierarquia, filtro no endereço, grupos de segmentações e escolhas de quem lê.
use super::{consulta::{self, dim, lista, rotulo}, dax::{Cx, Ev}, tabela::{serial, V}, Loja};
use crate::txt;
use anyhow::{anyhow, bail, Result};
use chrono::{Datelike, Duration, Local, Months, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use serde_json::{json, Value};
use so_core::Ctx;

/// Cartão sem condição: aparece no painel e não filtra nada.
pub fn vazio(f: &Value) -> bool { txt(f, "op").is_empty() && f["conds"].as_array().is_none_or(Vec::is_empty) && !f["topn"].is_object() && !f["campos"].is_array() }

// ---------- período relativo ----------
fn inicio(u: &str, d: NaiveDate) -> NaiveDate {
    match u { "semanas" => d - Duration::days(d.weekday().num_days_from_sunday() as i64), "meses" => d.with_day(1).unwrap_or(d), "trimestres" => NaiveDate::from_ymd_opt(d.year(), (d.month0() / 3) * 3 + 1, 1).unwrap_or(d), "anos" => NaiveDate::from_ymd_opt(d.year(), 1, 1).unwrap_or(d), _ => d }
}
fn anda(u: &str, d: NaiveDate, n: i64) -> NaiveDate {
    let mes = |k: i64| { let m = Months::new((n.abs() * k).min(12_000) as u32); if n < 0 { d.checked_sub_months(m) } else { d.checked_add_months(m) }.unwrap_or(d) };
    match u { "semanas" => d + Duration::days(7 * n), "meses" => mes(1), "trimestres" => mes(3), "anos" => mes(12), _ => d + Duration::days(n) }
}
/// Começo e fim (o fim fica de fora) de "últimos 3 meses", "esta semana", "próximas 2 horas"...
pub fn periodo(r: &Value, agora: NaiveDateTime) -> Result<(NaiveDateTime, NaiveDateTime)> {
    let n = r["n"].as_i64().or(r["n"].as_str().and_then(|x| x.trim().parse().ok())).unwrap_or(1); if !(1..=36_500).contains(&n) { bail!("a quantidade do período vai de 1 a 36500") }
    let (q, u) = (txt(r, "quando"), txt(r, "unidade")); if !["ultimo", "proximo", "este"].contains(&q) { bail!("'quando' é ultimo, proximo ou este") }
    if u == "minutos" || u == "horas" {
        let p = if u == "horas" { Duration::hours(1) } else { Duration::minutes(1) };
        return Ok(match q { "proximo" => (agora, agora + p * n as i32), "este" => { let z = agora.with_nanosecond(0).and_then(|x| x.with_second(0)).unwrap_or(agora); let z = if u == "horas" { z.with_minute(0).unwrap_or(z) } else { z }; (z, z + p) } _ => (agora - p * n as i32, agora + Duration::seconds(1)) });
    }
    let hoje = agora.date(); let cal = u.ends_with("_cal"); let b = u.trim_end_matches("_cal"); if !["dias", "semanas", "meses", "trimestres", "anos"].contains(&b) { bail!("unidade de período desconhecida: '{u}'") }
    let com = r["incluir_hoje"] != false; let um = Duration::days(1);
    let (i, f) = match q {
        "este" => { let i = inicio(b, hoje); (i, anda(b, i, 1)) }
        "proximo" if cal => { let i = anda(b, inicio(b, hoje), 1); (i, anda(b, i, n)) }
        "proximo" => { let i = if com { hoje } else { hoje + um }; (i, anda(b, i, n)) }
        _ if cal => { let f = inicio(b, hoje); (anda(b, f, -n), f) }
        _ => { let f = if com { hoje + um } else { hoje }; (anda(b, f, -n), f) }
    };
    Ok((i.and_time(NaiveTime::MIN), f.and_time(NaiveTime::MIN)))
}
/// Limites em número serial, contados a partir de hoje, da primeira ou da última data dos dados.
pub fn relativo(r: &Value, dict: &[V]) -> Result<(f64, f64)> {
    let ds = || dict.iter().filter_map(|v| if let V::Date(x) = v { Some(*x) } else { None }); let agora = Local::now().naive_local(); let base = NaiveDate::from_ymd_opt(1899, 12, 30).unwrap_or_default().and_time(NaiveTime::MIN);
    let de = |x: f64| base + Duration::seconds((x * 86400.0).round() as i64);
    let a = match txt(r, "ancora") { "primeira" => ds().reduce(f64::min).map_or(agora, de), "ultima" => ds().reduce(f64::max).map_or(agora, de), _ => agora } + Duration::days(r["desloc"].as_i64().unwrap_or(0).clamp(-36_500, 36_500));
    let (i, f) = periodo(r, a)?; Ok((serial(i), serial(f)))
}

// ---------- hierarquia ----------
/// Itens de vários campos, um dentro do outro. `c` = valor, `r` = rótulo, `f` = filhos.
pub fn hierarquia(ev: &Ev, fs: &[Value], fora: &[&[Value]], busca: &str) -> Result<Value> {
    let ds = fs.iter().map(|f| dim(ev.m, f)).collect::<Result<Vec<_>>>()?; let (cx, _) = consulta::contexto(ev, &Cx::default(), fora)?; let l = consulta::agrupar(ev, &cx, &ds, &[], &[], &json!({}), 20_000)?; let b = busca.to_lowercase();
    fn poe(no: &mut Vec<Value>, cam: &[(Value, String)]) { let Some(((c, r), resto)) = cam.split_first() else { return }; let i = match no.iter().rposition(|x| x["c"] == *c) { Some(i) => i, None => { no.push(json!({"c": c, "r": r, "f": []})); no.len() - 1 } }; if let Some(f) = no[i]["f"].as_array_mut() { poe(f, resto) } }
    let mut raiz = vec![]; let mut n = 0;
    for x in &l { let cam: Vec<(Value, String)> = ds.iter().zip(&x.k).map(|(d, k)| { let v = ev.dv(d, *k); (v.js(), rotulo(v, &d.fmt)) }).collect(); if !b.is_empty() && !cam.iter().any(|x| x.1.to_lowercase().contains(&b)) { continue } n += 1; poe(&mut raiz, &cam) }
    Ok(json!({"nome": ds[0].nome, "tipo": "texto", "niveis": ds.iter().map(|d| d.nome.clone()).collect::<Vec<_>>(), "campos": ds.iter().map(|d| d.json.clone()).collect::<Vec<_>>(), "total": n, "itens": raiz.iter().map(|x| json!([x["c"], x["r"]])).collect::<Vec<_>>(), "hier": raiz}))
}
/// Escolha de uma segmentação numa frase curta, para a exportação.
pub fn resumo(f: &Value) -> String {
    let t = |v: &Value| match v { Value::Null => "(Em branco)".into(), Value::String(s) if s.len() >= 10 && s.is_char_boundary(10) && s.as_bytes()[4] == b'-' => { let d: Vec<&str> = s[..10].split('-').collect(); if d.len() == 3 { format!("{}/{}/{}", d[2], d[1], d[0]) } else { s.clone() } } Value::String(s) => s.clone(), v => v.to_string().replace('.', ",") };
    if vazio(f) { return "Tudo".into() }
    if let Some(l) = f["valores"].as_array() { return l.iter().map(|x| x.as_array().into_iter().flatten().map(t).collect::<Vec<_>>().join(" › ")).collect::<Vec<_>>().join(", ") }
    if txt(f, "op") == "relativo" { let r = &f["valor"]; let u = match txt(r, "unidade") { "minutos" => "minutos", "horas" => "horas", "semanas" => "semanas", "meses" => "meses", "trimestres" => "trimestres", "anos" => "anos", "semanas_cal" => "semanas (calendário)", "meses_cal" => "meses (calendário)", "anos_cal" => "anos (calendário)", _ => "dias" }; return match txt(r, "quando") { "este" => format!("Período atual: {u}"), q => format!("{} {} {u}", if q == "proximo" { "Próximos" } else { "Últimos" }, r["n"]) } }
    let um = |c: &Value| -> String { let v = &c["valor"]; match txt(c, "op") { "em" | "nao_em" => lista(c, "valor").iter().map(t).collect::<Vec<_>>().join(", "), "entre" => match (v[0].is_null(), v[1].is_null()) { (true, true) => "Tudo".into(), (true, _) => format!("até {}", t(&v[1])), (_, true) => format!("a partir de {}", t(&v[0])), _ => format!("{} a {}", t(&v[0]), t(&v[1])) }, "contem" => format!("contém {}", t(v)), "nao_contem" => format!("não contém {}", t(v)), "comeca" => format!("começa com {}", t(v)), "nao_comeca" => format!("não começa com {}", t(v)), "vazio" => "em branco".into(), "nao_vazio" => "não em branco".into(), o => format!("{o} {}", t(v)) } };
    match f["conds"].as_array() { Some(l) => l.iter().map(um).collect::<Vec<_>>().join(if txt(f, "juncao") == "ou" { " ou " } else { " e " }), None => um(f) }
}

// ---------- filtro no endereço ----------
/// Lê "Vendas/Região eq 'Sul' and Vendas/Valor gt 10". Nomes com espaço usam _x0020_.
pub fn do_endereco(s: &str) -> Result<Vec<Value>> {
    let cs: Vec<char> = s.chars().collect(); let mut i = 0; let mut o = vec![];
    fn pula(c: &[char], i: &mut usize) { while c.get(*i).is_some_and(|x| x.is_whitespace()) { *i += 1 } }
    fn palavra(c: &[char], i: &mut usize) -> String { pula(c, i); let a = *i; while c.get(*i).is_some_and(|x| !x.is_whitespace() && !"(),'".contains(*x)) { *i += 1 } c[a..*i].iter().collect() }
    fn literal(c: &[char], i: &mut usize) -> Result<Value> {
        pula(c, i);
        if c.get(*i) == Some(&'\'') { *i += 1; let mut t = String::new(); loop { match c.get(*i) { None => bail!("faltou fechar as aspas no filtro do endereço"), Some('\'') if c.get(*i + 1) == Some(&'\'') => { t.push('\''); *i += 2 } Some('\'') => { *i += 1; return Ok(json!(t)) } Some(x) => { t.push(*x); *i += 1 } } } }
        let p = palavra(c, i); if p.is_empty() { bail!("faltou o valor no filtro do endereço") } Ok(match &*p { "null" => Value::Null, "true" => json!(true), "false" => json!(false), _ => p.parse::<f64>().map_or_else(|_| json!(p), |n| json!(n)) })
    }
    fn espera(c: &[char], i: &mut usize, x: char) -> Result<()> { pula(c, i); if c.get(*i) == Some(&x) { *i += 1; Ok(()) } else { bail!("faltou '{x}' no filtro do endereço") } }
    fn nome(t: &str) -> String { let mut o = String::new(); let mut r = t; while let Some(p) = r.find("_x") { let k = &r[p + 2..]; match (k.get(..4).and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32), k.get(4..5)) { (Some(ch), Some("_")) => { o += &r[..p]; o.push(ch); r = &k[5..] } _ => { o += &r[..p + 2]; r = k } } } o + r }
    let campo = |t: &str| -> Result<Value> { let (a, b) = t.split_once('/').ok_or_else(|| anyhow!("use Tabela/Coluna no filtro do endereço, não '{t}'"))?; Ok(json!({"tabela": nome(a), "coluna": nome(b)})) };
    loop {
        let p = palavra(&cs, &mut i); if p.is_empty() { bail!("filtro do endereço incompleto") }
        if ["contains", "startswith"].contains(&&*p) { espera(&cs, &mut i, '(')?; let mut f = campo(&palavra(&cs, &mut i))?; espera(&cs, &mut i, ',')?; f["valor"] = literal(&cs, &mut i)?; f["op"] = json!(if p == "contains" { "contem" } else { "comeca" }); espera(&cs, &mut i, ')')?; o.push(f) }
        else {
            let mut f = campo(&p)?; let op = palavra(&cs, &mut i);
            if op == "in" { espera(&cs, &mut i, '(')?; let mut l = vec![]; loop { l.push(literal(&cs, &mut i)?); pula(&cs, &mut i); if cs.get(i) == Some(&',') { i += 1 } else { break } } espera(&cs, &mut i, ')')?; f["op"] = json!("em"); f["valor"] = json!(l) }
            else { let v = literal(&cs, &mut i)?; let k = match &*op { "eq" => "=", "ne" => "<>", "gt" => ">", "ge" => ">=", "lt" => "<", "le" => "<=", _ => bail!("comparação desconhecida no filtro do endereço: '{op}'") }; if v.is_null() { f["op"] = json!(match k { "=" => "vazio", "<>" => "nao_vazio", _ => bail!("null só serve com eq e ne") }) } else { f["op"] = json!(k); f["valor"] = v } } o.push(f)
        }
        pula(&cs, &mut i); if i >= cs.len() { return Ok(o) } if palavra(&cs, &mut i) != "and" { bail!("use 'and' entre os filtros do endereço") }
    }
}
pub fn filtro_endereco(c: &Ctx, a: &Value) -> Result<Value> {
    let f = do_endereco(so_core::s(a, "texto")?)?; let (_, m) = super::com_modelo(c, a)?; let ev = Ev::new(&m); consulta::contexto(&ev, &Cx::default(), &[&f])?; Ok(json!({"filtros": f}))
}

// ---------- grupos de segmentações ----------
/// O que muda nas outras segmentações do mesmo grupo. Cada item: (página, visual, mudança).
pub fn do_grupo(d: &Value, id: &str, muda: &Value) -> Vec<(String, String, Value)> {
    let todos = || lista(d, "paginas").iter().flat_map(|p| lista(p, "visuais").iter().map(move |v| (p, v))); let Some((_, v)) = todos().find(|(_, v)| txt(v, "id") == id) else { return vec![] }; let g = txt(v, "grupo"); if g.is_empty() || txt(v, "tipo") != "segmentacao" { return vec![] }
    let mut x = json!({}); if v["grupo_filtro"] != false && muda.get("filtro").is_some() { x["filtro"] = muda["filtro"].clone() } if v["grupo_campo"] == true && muda["campos"].is_object() { x["campos"] = muda["campos"].clone(); x["filtro"] = muda["filtro"].clone() } if x == json!({}) { return vec![] }
    todos().filter(|(_, o)| txt(o, "tipo") == "segmentacao" && txt(o, "grupo") == g && txt(o, "id") != id).map(|(p, o)| (txt(p, "id").to_owned(), txt(o, "id").to_owned(), x.clone())).collect()
}

// ---------- escolhas de quem lê ----------
// Na leitura, filtros e segmentações não mudam o relatório: ficam num arquivo ao lado e somem ao redefinir.
fn arq(c: &Ctx, n: &str) -> Result<std::path::PathBuf> { Ok(c.dir.join("leitor").join(format!("{}.json", so_core::safe_name(n)?))) }
pub fn leitor(c: &Ctx, n: &str) -> Value { arq(c, n).ok().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_else(|| json!({})) }
fn grava(c: &Ctx, n: &str, v: &Value) -> Result<()> { Ok(so_core::save(&arq(c, n)?, &serde_json::to_vec(v)?)?) }
/// Põe as escolhas de quem lê por cima do relatório.
pub fn aplica(c: &Ctx, n: &str, d: &mut Value) {
    let l = leitor(c, n); if l["filtros"].is_array() { d["filtros"] = l["filtros"].clone() }
    for p in d["paginas"].as_array_mut().into_iter().flatten() { let id = txt(p, "id").to_owned(); if l["paginas"][&id].is_array() { p["filtros"] = l["paginas"][&id].clone() } for v in p["visuais"].as_array_mut().into_iter().flatten() { let k = txt(v, "id").to_owned(); if l["visuais"][&k].is_object() { super::mescla(v, &l["visuais"][&k]) } } }
}
/// Filtro travado continua como o autor deixou.
fn confere(antes: &[Value], novo: &[Value]) -> Result<()> { for f in antes { if (f["bloqueado"] == true || f["oculto"] == true) && !novo.contains(f) { bail!("este filtro está bloqueado neste relatório") } } Ok(()) }
pub fn leitor_filtros(c: &Ctx, a: &Value, d: &Value) -> Result<Value> {
    let n = so_core::s(a, "relatorio")?; let novo = lista(a, "filtros"); let mut l = leitor(c, n);
    match a["pagina"].as_str().filter(|x| !x.is_empty()) { Some(p) => { confere(lista(super::pag_ref(d, p)?, "filtros"), novo)?; if !l["paginas"].is_object() { l["paginas"] = json!({}) } l["paginas"][p] = json!(novo) } None => { confere(lista(d, "filtros"), novo)?; l["filtros"] = json!(novo) } } grava(c, n, &l)?; Ok(json!({"ok": true, "leitor": true}))
}
pub fn leitor_visuais(c: &Ctx, a: &Value, d: &Value) -> Result<Value> {
    let n = so_core::s(a, "relatorio")?; let p = super::pag_ref(d, so_core::s(a, "pagina")?)?; let mut l = leitor(c, n); if !l["visuais"].is_object() { l["visuais"] = json!({}) } let mut ids = vec![];
    let mut poe = |id: &str, m: &Value| { if !l["visuais"][id].is_object() { l["visuais"][id] = json!({}) } for (k, x) in m.as_object().into_iter().flatten() { if k != "id" { l["visuais"][id][k] = x.clone() } } };
    for m in lista(a, "visuais") {
        let id = txt(m, "id"); let v = lista(p, "visuais").iter().find(|v| txt(v, "id") == id).ok_or_else(|| anyhow!("na leitura não dá para criar visuais"))?; let livre = d["opcoes"]["personalizar"] == true && v["formato"]["personalizar"] != false;
        for k in m.as_object().into_iter().flatten().map(|x| &**x.0) { if !["id", "filtro", "filtros", "ordem", "texto_entrada", "resposta", "pergunta"].contains(&k) && !(livre && ["tipo", "campos"].contains(&k)) { bail!("'{k}' não muda na leitura; saia da leitura para editar") } }
        if m["filtros"].is_array() { confere(lista(v, "filtros"), lista(m, "filtros"))? } poe(id, m); for (_, o, x) in do_grupo(d, id, m) { poe(&o, &x) } ids.push(json!(id));
    }
    grava(c, n, &l)?; Ok(json!({"ids": ids, "leitor": true}))
}
/// Guarda o que um indicador mudou, sem tocar no relatório.
pub fn leitor_estado(c: &Ctx, n: &str, antes: &Value, depois: &Value) -> Result<()> {
    let mut l = leitor(c, n); for (p, q) in lista(antes, "paginas").iter().zip(lista(depois, "paginas")) { if p["filtros"] != q["filtros"] { if !l["paginas"].is_object() { l["paginas"] = json!({}) } l["paginas"][txt(q, "id")] = q["filtros"].clone() } for (v, w) in lista(p, "visuais").iter().zip(lista(q, "visuais")) { for k in ["filtro", "filtros", "ordem", "oculto"] { if v[k] != w[k] { if !l["visuais"].is_object() { l["visuais"] = json!({}) } let id = txt(w, "id"); if !l["visuais"][id].is_object() { l["visuais"][id] = json!({}) } l["visuais"][id][k] = w[k].clone() } } } } grava(c, n, &l)
}
pub fn leitor_redefinir(c: &Ctx, a: &Value) -> Result<Value> { let n = so_core::s(a, "relatorio")?; let havia = leitor(c, n) != json!({}); if havia { grava(c, n, &json!({}))? } Ok(json!({"redefinido": havia})) }
/// Relatório novo com nome usado antes não herda escolhas antigas.
pub fn esquece(c: &Ctx, n: &str) { if leitor(c, n) != json!({}) { let _ = grava(c, n, &json!({})); } }
pub fn leva(c: &Ctx, de: &str, para: &str) { let l = leitor(c, de); if l != json!({}) { let _ = grava(c, para, &l); let _ = grava(c, de, &json!({})); } }
pub fn leitor_ver(c: &Ctx, a: &Value) -> Result<Value> { let n = so_core::s(a, "relatorio")?; Loja::new(c).ler(n)?; Ok(leitor(c, n)) }

pub fn opcoes_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let o = &a["opcoes"]; if !o.is_object() { bail!("'opcoes' é um objeto") } Loja::new(c).editar(so_core::s(a, "relatorio")?, |d| { if !d["opcoes"].is_object() { d["opcoes"] = json!({}) } super::mescla(&mut d["opcoes"], o); Ok(json!({"opcoes": d["opcoes"]})) })
}
