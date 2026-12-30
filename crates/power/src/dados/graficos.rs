//! Gráficos salvos por tabela: séries, categorias, empilhamento, maiores/menores e troca por arquivo XML.
use super::banco::{self, coluna, lista, norm, Bd, Def};
use super::periodo;
use crate::bi::consulta::{Dados, Serie};
use crate::bi::{grafico, tabela};
use crate::txt;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

pub const TIPOS: &[&str] = &["colunas", "barras", "area", "linha", "pizza", "rosca", "funil"];
const SOMAVEL: &[&str] = &["inteiro", "decimal", "moeda", "percentual", "logico", "formula", "calculada", "acumulada"];
const NOVALOR: &[&str] = &["arquivo", "imagem", "longo"];

/// Valida e completa a definição de um gráfico.
pub fn confere(b: &Bd, d: &Def, x: &Value) -> Result<Value> {
    let mut g = x.clone(); let tipo = if txt(x, "tipo").is_empty() { "colunas" } else { txt(x, "tipo") };
    if !TIPOS.contains(&tipo) { bail!("tipo de gráfico desconhecido: {tipo}. Use {}", TIPOS.join(", ")) }
    let pilha = txt(x, "pilha"); if !["", "empilhado", "100"].contains(&pilha) { bail!("empilhar aceita 'empilhado' ou '100'") }
    if !pilha.is_empty() && !["colunas", "barras", "area"].contains(&tipo) { bail!("só dá para empilhar colunas, barras e área") }
    let mut cats = vec![]; for c in lista(x, "categorias") {
        let k = super::caminho(b, d, txt(c, "coluna"))?; let t = txt(&k, "tipo"); if NOVALOR.contains(&t) { bail!("'{}' não serve de categoria", txt(&k, "rotulo")) }
        let p = txt(c, "parte"); if !p.is_empty() && !periodo::PARTES.contains(&p) { bail!("parte desconhecida: {p}. Use {}", periodo::PARTES.join(", ")) }
        cats.push(json!({"coluna": txt(c, "coluna"), "parte": if data(&k) { if p.is_empty() { "dia" } else { p } } else { "" }}));
    }
    let mut ser = vec![]; for s in lista(x, "series") {
        let op = if txt(s, "op").is_empty() { "contagem" } else { txt(s, "op") }; banco::resume(op, std::iter::empty())?; let como = match txt(s, "como") { "" if s["linha"] == true => "linha", x => x }; if !["", "coluna", "linha", "area"].contains(&como) { bail!("a série é desenhada como coluna, linha ou area") } if matches!(txt(s, "como"), "linha" | "area") && como != tipo && tipo != "colunas" { bail!("para misturar desenhos, o tipo do gráfico precisa ser colunas") } let mut o = json!({"op": op, "nome": txt(s, "nome"), "como": como, "linha": matches!(como, "linha" | "area")});
        if op != "contagem" { let c = coluna(d, txt(s, "coluna"))?; let t = txt(c, "tipo"); if !op.starts_with("contagem") && !SOMAVEL.contains(&t) { bail!("'{}' não é número: use contagem_coluna ou contagem_distinta", txt(c, "rotulo")) } o["coluna"] = c["nome"].clone() }
        ser.push(o);
    }
    if cats.is_empty() || cats.len() > 2 { bail!("escolha uma ou duas categorias") } if ser.is_empty() || ser.len() > 5 { bail!("escolha de uma a cinco séries") }
    if cats.len() == 2 && ser.len() > 1 { bail!("com duas categorias, o gráfico aceita uma série só") }
    if ["pizza", "rosca", "funil"].contains(&tipo) && (cats.len() > 1 || ser.len() > 1) { bail!("este tipo aceita uma série e uma categoria") }
    if x["limite"].is_object() { let n = x["limite"]["n"].as_u64().unwrap_or(0); if n == 0 || !["maiores", "menores"].contains(&txt(&x["limite"], "modo")) { bail!("o limite precisa de modo ('maiores' ou 'menores') e n") } }
    g["tipo"] = json!(tipo); g["pilha"] = json!(pilha); g["categorias"] = json!(cats); g["series"] = json!(ser); Ok(g)
}
fn data(k: &Value) -> bool { matches!(txt(k, "tipo"), "data" | "datahora") }
fn formato(v: Option<&Value>, op: &str) -> String { v.filter(|_| !op.starts_with("contagem")).map(|v| if !txt(v, "formato").is_empty() { txt(v, "formato") } else { match txt(v, "tipo") { "moeda" => "R$ #,##0.00", _ => "#,##0.##" } }).unwrap_or("#,##0").to_owned() }
pub fn nome_serie(d: &Def, v: Option<&Value>, op: &str) -> String {
    match v { None => format!("Quantidade de {}", txt(d, "plural")), Some(v) => format!("{} de {}", match op { "soma" => "Soma", "media" => "Média", "minimo" => "Mínimo", "contagem_coluna" => "Preenchidos", "contagem_distinta" => "Valores distintos", _ => "Máximo" }, txt(v, "rotulo")) }
}
struct Grupo { chave: String, rotulo: String, brutos: Vec<Value> }
/// Filtro que devolve só os registros do grupo.
fn filtro(cam: &str, dt: bool, g: &Grupo) -> Value {
    if g.rotulo.is_empty() { return json!({"coluna": cam, "op": "vazio"}) } if cam.contains('.') && !dt { return json!({"coluna": cam, "op": "=", "valor": g.rotulo}) }
    if dt { let mut l: Vec<&str> = g.brutos.iter().filter_map(Value::as_str).collect(); l.sort(); return json!({"coluna": cam, "op": "entre", "valor": [l.first(), l.last()]}) }
    let mut l: Vec<Value> = vec![]; for v in &g.brutos { if !l.contains(v) { l.push(v.clone()) } }
    if l.iter().any(|v| v.is_array()) { return json!({"juncao": "e", "condicoes": l[0].as_array().into_iter().flatten().map(|v| json!({"coluna": cam, "op": "contem", "valor": v})).collect::<Vec<_>>()}) }
    if l.len() == 1 { json!({"coluna": cam, "op": "=", "valor": l[0]}) } else { json!({"coluna": cam, "op": "em", "valor": l}) }
}
/// Calcula e desenha. `a` traz exibição, filtro, inativos, largura e altura.
pub fn calcula(b: &Bd, d: &Def, g: &Value, a: &Value) -> Result<Value> {
    let g = confere(b, d, g)?; let mut p = super::pedido(d, a)?; p["n"] = json!(5_000_000); p["ordem"] = json!([]); let mut linhas = b.consultar(d, &p)?.linhas;
    let cats: Vec<(String, String, Value)> = lista(&g, "categorias").iter().map(|c| Ok((txt(c, "coluna").to_owned(), txt(c, "parte").to_owned(), super::caminho(b, d, txt(c, "coluna"))?))).collect::<Result<_>>()?;
    let longe: Vec<&str> = cats.iter().map(|c| c.0.as_str()).filter(|c| c.contains('.')).collect(); if !longe.is_empty() { for bl in linhas.chunks_mut(900) { super::caminhos(b, d, bl, &longe)? } }
    // agrupa
    let mut eixos: Vec<(Vec<Grupo>, HashMap<String, usize>)> = cats.iter().map(|_| (vec![], HashMap::new())).collect(); let mut cel: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (i, m) in linhas.iter().enumerate() {
        let mut ix = [0usize; 2]; for (n, (cam, parte, k)) in cats.iter().enumerate() {
            let dt = data(k); let bruto = if cam.contains('.') { m["_texto"][cam].clone() } else { m.get(cam.as_str()).cloned().unwrap_or(Value::Null) };
            let (ch, ro) = if dt { bruto.as_str().and_then(tabela::ler_data).map(|x| periodo::parte(x, parte)).unwrap_or_default() } else { let t = m["_texto"][cam].as_str().unwrap_or("").to_owned(); (norm(&t), t) };
            let (l, h) = &mut eixos[n]; let j = *h.entry(ch.clone()).or_insert_with(|| { l.push(Grupo { chave: ch, rotulo: ro, brutos: vec![] }); l.len() - 1 }); l[j].brutos.push(bruto); ix[n] = j;
        }
        cel.entry((ix[0], ix[1])).or_default().push(i);
    }
    let series = lista(&g, "series"); let col = |s: &Value| -> Option<Value> { coluna(d, txt(s, "coluna")).ok().cloned() }; let vale = |s: &Value, l: &[usize]| -> Result<Option<f64>> { let n = txt(s, "coluna"); banco::resume(txt(s, "op"), l.iter().map(|i| linhas[*i].get(n).unwrap_or(&Value::Null))) };
    let vazio: Vec<usize> = vec![]; let dois = cats.len() == 2; let n1 = eixos[0].0.len(); let n2 = if dois { eixos[1].0.len() } else { 1 };
    // valor de cada categoria pela primeira série, para ordenar e cortar
    let total: Vec<Option<f64>> = (0..n1).map(|i| { let l: Vec<usize> = (0..n2).flat_map(|j| cel.get(&(i, j)).unwrap_or(&vazio).iter().copied()).collect(); vale(&series[0], &l) }).collect::<Result<_>>()?;
    let mut ordem: Vec<usize> = (0..n1).filter(|i| dois || series.len() > 1 || total[*i].is_some()).collect(); let v = |i: usize| total[i].unwrap_or(f64::MIN);
    let lim = g["limite"].is_object().then(|| (txt(&g["limite"], "modo") == "menores", g["limite"]["n"].as_u64().unwrap_or(5) as usize)); let todas = ordem.len();
    if let Some((men, n)) = lim { ordem.sort_by(|a, b| if men { v(*a).total_cmp(&v(*b)) } else { v(*b).total_cmp(&v(*a)) }); ordem.truncate(n) }
    let dt = data(&cats[0].2); if dt { ordem.sort_by(|a, b| eixos[0].0[*a].chave.cmp(&eixos[0].0[*b].chave)) } else if lim.is_none() { ordem.sort_by(|a, b| v(*b).total_cmp(&v(*a))) }
    let max = a["max"].as_u64().unwrap_or(if dt { 60 } else { 20 }) as usize; let cortado = ordem.len() > max; ordem.truncate(max);
    let mut seg: Vec<usize> = (0..n2).collect(); if dois { let e = &eixos[1].0; let ops: Vec<String> = lista(&cats[1].2, "opcoes").iter().map(|o| norm(txt(o, "rotulo"))).collect(); let p = |i: usize| ops.iter().position(|o| *o == e[i].chave).unwrap_or(usize::MAX); seg.sort_by(|a, b| p(*a).cmp(&p(*b)).then(e[*a].chave.cmp(&e[*b].chave))) }
    let rot = |x: &Grupo| if x.rotulo.is_empty() { "(Em branco)".to_owned() } else { x.rotulo.clone() };
    let mut ss: Vec<Serie> = vec![]; let mut filtros2 = vec![];
    if dois { let c = col(&series[0]); let op = txt(&series[0], "op"); for (k, j) in seg.iter().enumerate() { let val = ordem.iter().map(|i| match cel.get(&(*i, *j)) { Some(l) => vale(&series[0], l), None => Ok(None) }).collect::<Result<Vec<_>>>()?; ss.push(Serie { nome: rot(&eixos[1].0[*j]), val, fmt: formato(c.as_ref(), op), linha: false, cor: k, chave: None, ..Default::default() }); filtros2.push(filtro(&cats[1].0, data(&cats[1].2), &eixos[1].0[*j])) } }
    else { for (k, s) in series.iter().enumerate() { let c = col(s); let op = txt(s, "op"); let val = ordem.iter().map(|i| vale(s, cel.get(&(*i, 0)).unwrap_or(&vazio))).collect::<Result<Vec<_>>>()?; ss.push(Serie { nome: if txt(s, "nome").is_empty() { nome_serie(d, c.as_ref(), op) } else { txt(s, "nome").into() }, val, fmt: formato(c.as_ref(), op), linha: s["linha"] == true && txt(&g, "tipo") == "colunas", area: s["como"] == "area" && txt(&g, "tipo") == "colunas", cor: k, chave: None, ..Default::default() }) } }
    // cores das opções da segunda categoria
    let mut tema = grafico::Tema::de(&a["tema"]); if dois { let cores: Vec<String> = seg.iter().enumerate().map(|(k, j)| lista(&cats[1].2, "opcoes").iter().find(|o| norm(txt(o, "rotulo")) == eixos[1].0[*j].chave).and_then(|o| grafico::cor_ok(txt(o, "cor"))).map(str::to_owned).unwrap_or_else(|| grafico::PALETA[k % 8].into())).collect(); if lista(&cats[1].2, "opcoes").iter().any(|o| !txt(o, "cor").is_empty()) { tema.cores = cores } }
    let (tipo, pilha) = (txt(&g, "tipo"), txt(&g, "pilha")); let nome_t = match (tipo, pilha) { (_, "") if ss.iter().any(|s| s.linha) => "combo".into(), (t, "") => t.to_owned(), ("area", "empilhado") => "area_empilhada".into(), (t, "empilhado") => format!("{t}_empilhadas"), (t, _) => format!("{t}_100") };
    let nomes = if dois { nome_serie(d, col(&series[0]).as_ref(), txt(&series[0], "op")) } else { ss.iter().map(|s| s.nome.clone()).collect::<Vec<_>>().join(", ") }; let titulo = format!("{nomes} por {}", cats.iter().map(|c| txt(&c.2, "rotulo")).collect::<Vec<_>>().join(" e "));
    let gs: Vec<Value> = ordem.iter().enumerate().map(|(n, i)| { let tx: Vec<Value> = ss.iter().map(|s| s.val[n].map(|v| json!(crate::fmt::formatar(&tabela::V::Num(v), &s.fmt))).unwrap_or(Value::Null)).collect(); json!({"grupo": rot(&eixos[0].0[*i]), "valor": ss[0].val[n], "texto": tx[0], "valores": ss.iter().map(|s| s.val[n]).collect::<Vec<_>>(), "textos": tx, "cor": lista(&cats[0].2, "opcoes").iter().find(|o| norm(txt(o, "rotulo")) == eixos[0].0[*i].chave).and_then(|o| grafico::cor_ok(txt(o, "cor"))), "filtro": filtro(&cats[0].0, dt, &eixos[0].0[*i])}) }).collect();
    let dados = Dados { cats: ordem.iter().map(|i| rot(&eixos[0].0[*i])).collect(), series: ss, eixo: txt(&cats[0].2, "rotulo").into(), campos: vec![json!(cats[0].0)], cortado, ..Default::default() };
    let (w, h) = (a["largura"].as_f64().unwrap_or(640.0).clamp(100.0, 3000.0), a["altura"].as_f64().unwrap_or(320.0).clamp(80.0, 2000.0));
    let corpo = grafico::desenhar(&nome_t, &dados, &json!({"rotulos": ordem.len() * dados.series.len() <= 14, "eixo_secundario": dados.series.iter().any(|s| s.linha && s.fmt != dados.series[0].fmt)}), w, h, &tema);
    let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" font-family="{}">{corpo}</svg>"#, tema.fonte);
    Ok(json!({"titulo": titulo, "tipo": nome_t, "series": dados.series.iter().map(|s| s.nome.clone()).collect::<Vec<_>>(), "filtros_series": filtros2, "grupos": gs, "categorias": todas, "cortado": cortado, "svg": svg}))
}

// ---------- troca por arquivo ----------
const OP: &[(&str, &str)] = &[("contagem", "count"), ("contagem_coluna", "countcolumn"), ("contagem_distinta", "countdistinct"), ("soma", "sum"), ("media", "avg"), ("minimo", "min"), ("maximo", "max")];
const PT: &[(&str, &str)] = &[("dia", "day"), ("semana", "week"), ("mes", "month"), ("trimestre", "quarter"), ("ano", "year"), ("periodo_fiscal", "fiscal-period"), ("ano_fiscal", "fiscal-year")];
const TP: &[(&str, &str, &str)] = &[("colunas", "", "Column"), ("colunas", "empilhado", "StackedColumn"), ("colunas", "100", "StackedColumn100"), ("barras", "", "Bar"), ("barras", "empilhado", "StackedBar"), ("barras", "100", "StackedBar100"), ("area", "", "Area"), ("area", "empilhado", "StackedArea"), ("area", "100", "StackedArea100"), ("linha", "", "Line"), ("pizza", "", "Pie"), ("rosca", "", "Doughnut"), ("funil", "", "Funnel")];
fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }
fn des(s: &str) -> String { s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&") }
pub fn xml(d: &Def, g: &Value) -> Result<String> {
    let t = txt(d, "nome"); let mut at = String::new(); let mut med = String::new(); let mut desenho = String::new();
    for (i, s) in lista(g, "series").iter().enumerate() {
        let op = txt(s, "op"); let ox = OP.iter().find(|x| x.0 == op).map(|x| x.1).unwrap_or("count"); let c = if op == "contagem" { format!("{t}id") } else { txt(s, "coluna").to_owned() };
        at.push_str(&format!("            <attribute alias=\"serie_{i}\" name=\"{}\" aggregate=\"{ox}\"/>\n", esc(&c))); med.push_str(&format!("          <measurecollection><measure alias=\"serie_{i}\"/></measurecollection>\n"));
        let ch = if s["como"] == "area" { "Area" } else if s["linha"] == true { "Line" } else { TP.iter().find(|x| x.0 == txt(g, "tipo") && x.1 == txt(g, "pilha")).map(|x| x.2).unwrap_or("Column") }; desenho.push_str(&format!("        <Series ChartType=\"{ch}\" Name=\"{}\"/>\n", esc(txt(s, "nome"))));
    }
    for (i, c) in lista(g, "categorias").iter().enumerate() { let p = PT.iter().find(|x| x.0 == txt(c, "parte")).map(|x| format!(" dategrouping=\"{}\"", x.1)).unwrap_or_default(); at.push_str(&format!("            <attribute groupby=\"true\" alias=\"grupo_{i}\" name=\"{}\"{p}/>\n", esc(txt(c, "coluna")))) }
    let l = &g["limite"]; let (n, o) = if l.is_object() { (format!(" count=\"{}\"", l["n"]), format!("            <order alias=\"serie_0\" descending=\"{}\"/>\n", txt(l, "modo") == "maiores")) } else { Default::default() };
    Ok(format!("<visualization>\n  <name>{}</name>\n  <description>{}</description>\n  <primaryentitytypecode>{}</primaryentitytypecode>\n  <datadescription>\n    <datadefinition>\n      <fetchcollection>\n        <fetch mapping=\"logical\" aggregate=\"true\"{n}>\n          <entity name=\"{t}\">\n{at}{o}          </entity>\n        </fetch>\n      </fetchcollection>\n      <categorycollection>\n        <category>\n{med}        </category>\n      </categorycollection>\n    </datadefinition>\n  </datadescription>\n  <presentationdescription>\n    <Chart>\n      <Series>\n{desenho}      </Series>\n    </Chart>\n  </presentationdescription>\n</visualization>\n", esc(txt(g, "nome")), esc(txt(g, "descricao")), esc(t)))
}
/// Marcas de um XML simples: (nome, atributos, texto logo depois). Não resolve entidades externas.
fn marcas(x: &str) -> Vec<(String, Map<String, Value>, String)> {
    let mut o = vec![]; for p in x.split('<').skip(1) {
        if p.starts_with(['/', '?', '!']) { continue } let Some((m, tx)) = p.split_once('>') else { continue }; let m = m.trim_end_matches('/'); let nome: String = m.chars().take_while(|c| !c.is_whitespace()).collect(); let mut r = &m[nome.len()..]; let mut at = Map::new();
        while let Some((k, resto)) = r.split_once('=') { let resto = resto.trim_start(); let Some(q) = resto.chars().next().filter(|c| matches!(c, '"' | '\'')) else { break }; let Some((v, f)) = resto[1..].split_once(q) else { break }; at.insert(k.trim().to_owned(), json!(des(v))); r = f }
        o.push((nome, at, des(tx.trim())));
    } o
}
/// Lê o XML e devolve (tabela, gráfico). A tabela e as colunas precisam existir; quem chama confere.
pub fn de_xml(x: &str) -> Result<(String, Value)> {
    if x.len() > 2_000_000 { bail!("o arquivo é grande demais para um gráfico") } let m = marcas(x); if !m.iter().any(|t| t.0 == "visualization") { bail!("este arquivo não é um gráfico exportado") }
    let texto = |n: &str| m.iter().find(|t| t.0 == n).map(|t| t.2.clone()).unwrap_or_default(); let ent = m.iter().find(|t| t.0 == "entity").and_then(|t| t.1.get("name")).and_then(Value::as_str).map(str::to_owned).unwrap_or_else(|| texto("primaryentitytypecode"));
    if ent.is_empty() { bail!("o arquivo não diz qual é a tabela") } let (mut ser, mut cat) = (vec![], vec![]); let tipos: Vec<(&str, &str)> = m.iter().filter(|t| t.0 == "Series").filter_map(|t| Some((t.1.get("ChartType")?.as_str()?, t.1.get("Name").and_then(Value::as_str).unwrap_or("")))).collect();
    let campo = |n: &str| match n { "createdon" => "_criado".into(), "modifiedon" => "_modificado".into(), "statecode" => "_ativo".into(), n => n.to_owned() };
    for (_, a, _) in m.iter().filter(|t| t.0 == "attribute") { let v = |k: &str| a.get(k).and_then(Value::as_str).unwrap_or("");
        if v("groupby") == "true" { cat.push(json!({"coluna": campo(v("name")), "parte": PT.iter().find(|x| x.1 == v("dategrouping")).map(|x| x.0).unwrap_or("")})) }
        else if !v("aggregate").is_empty() { let op = OP.iter().find(|x| x.1 == v("aggregate")).map(|x| x.0).ok_or_else(|| anyhow!("cálculo desconhecido: {}", v("aggregate")))?; let (ch, nome) = tipos.get(ser.len()).copied().unwrap_or(("", "")); let mista = tipos.iter().any(|t| t.0 == "Column"); let como = match ch { "Line" if mista => "linha", "Area" if mista => "area", _ => "" }; ser.push(json!({"op": op, "coluna": v("name"), "nome": nome, "como": como, "linha": !como.is_empty()})) } }
    let ch = tipos.iter().find(|t| t.0 == "Column").or(tipos.iter().find(|t| t.0 != "Line")).or(tipos.first()).map(|t| t.0).unwrap_or("Column"); let t = TP.iter().find(|x| x.2 == ch).ok_or_else(|| anyhow!("tipo de gráfico sem equivalente aqui: {ch}"))?;
    let mut g = json!({"nome": texto("name"), "descricao": texto("description"), "tipo": t.0, "pilha": t.1, "series": ser, "categorias": cat});
    if let Some(n) = m.iter().find(|t| t.0 == "fetch").and_then(|t| t.1.get("count")).and_then(Value::as_str).and_then(|n| n.parse::<u64>().ok()) { let desc = m.iter().find(|t| t.0 == "order").and_then(|t| t.1.get("descending")).and_then(Value::as_str) != Some("false"); g["limite"] = json!({"modo": if desc { "maiores" } else { "menores" }, "n": n}) }
    Ok((ent, g))
}

// ---------- painéis ----------
pub const LAYOUTS: &[&str] = &["2", "3", "variado", "4"];
/// Valida um painel: blocos (gráfico ou lista), fluxos de registros e filtros.
pub fn confere_painel(b: &Bd, x: &Value) -> Result<Value> {
    let mut p = x.clone(); if txt(x, "nome").trim().is_empty() { bail!("informe o nome do painel") } let tipo = if txt(x, "tipo").is_empty() { "padrao" } else { txt(x, "tipo") }; if !["padrao", "fluxos", "fluxo_unico"].contains(&tipo) { bail!("tipo de painel: padrao, fluxos ou fluxo_unico") }
    let ly = if txt(x, "layout").is_empty() { "2" } else { txt(x, "layout") }; if !LAYOUTS.contains(&ly) { bail!("layout: {}", LAYOUTS.join(", ")) } p["tipo"] = json!(tipo); p["layout"] = json!(ly);
    let ve_exib = |d: &Def, e: &str| -> Result<()> { if e.is_empty() || lista(d, "exibicoes").iter().any(|y| txt(y, "id") == e) { Ok(()) } else { bail!("exibição desconhecida em {}: {e}", txt(d, "plural")) } };
    let (bl, fl) = (lista(x, "blocos"), lista(x, "fluxos")); if tipo == "padrao" && bl.len() > 6 { bail!("um painel aceita até 6 blocos") } if tipo == "padrao" && !fl.is_empty() { bail!("fluxos só existem em painel interativo") } if tipo == "fluxo_unico" && fl.len() > 1 { bail!("este painel aceita um fluxo só") }
    for k in bl {
        if k["tipo"] == "atividades" { for t in lista(k, "tabelas") { if b.def(t.as_str().unwrap_or(""))?["atividade"] != true { bail!("a linha do tempo do painel só mostra tabelas de atividade") } } if !k["n"].is_null() && !k["n"].as_i64().is_some_and(|n| (1..=50).contains(&n)) { bail!("a linha do tempo mostra de 1 a 50 atividades") } continue }
        let d = b.def(txt(k, "tabela"))?; ve_exib(&d, txt(k, "exibicao"))?; for e in lista(k, "exibicoes").iter().filter_map(Value::as_str) { ve_exib(&d, e)? }
        match txt(k, "tipo") { "grafico" => { let g = &k["grafico"]; if g.is_object() { confere(b, &d, g)?; } else { acha(&d, g.as_str().unwrap_or(""))?; } } "lista" => if !["", "nao", "todas", "escolhidas"].contains(&txt(k, "seletor")) { bail!("seletor: nao, todas ou escolhidas") }, t => bail!("bloco desconhecido: {t}. Use grafico ou lista") }
    }
    for f in fl { let d = b.def(txt(f, "tabela"))?; ve_exib(&d, txt(f, "exibicao"))?; for c in [txt(f, "cor"), txt(f, "ordem")] { if !c.is_empty() { super::caminho(b, &d, c)?; } } let o = super::caminho(b, &d, if txt(f, "ordem").is_empty() { "_id" } else { txt(f, "ordem") })?; if o["ordenavel"] == false || matches!(txt(&o, "tipo"), "multipla" | "arquivo" | "imagem") { bail!("a coluna '{}' não ordena o fluxo do painel", txt(&o, "rotulo")) } }
    if !txt(x, "tabela").is_empty() { let d = b.def(txt(x, "tabela"))?; for c in lista(x, "globais").iter().filter_map(Value::as_str) { let k = coluna(&d, c)?; if k["filtro_global"] == false { bail!("a coluna '{}' está fora do filtro global; ligue nas propriedades dela", txt(k, "rotulo")) } } let c = txt(x, "data"); if !c.is_empty() && !data(&super::caminho(b, &d, c)?) { bail!("o filtro de período precisa de uma coluna de data") } }
    else if tipo != "padrao" { bail!("escolha a tabela que filtra o painel") }
    Ok(p)
}
pub fn acha<'a>(d: &'a Def, id: &str) -> Result<&'a Value> { lista(d, "graficos").iter().find(|g| txt(g, "id") == id || norm(txt(g, "nome")) == norm(id)).ok_or_else(|| anyhow!("gráfico não encontrado em {}: {id}", txt(d, "plural"))) }
