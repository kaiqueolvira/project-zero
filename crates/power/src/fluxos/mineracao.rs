//! Mineração de processos: registro de eventos (planilha, tabela ou execuções de fluxos), mapa, variantes, indicadores e painéis.
use super::{expr, ler, resumos, le_exec};
use crate::{bi::tabela::{self, Tab, V}, dados::banco::{agora, lista, Bd}, entrada, loja::Loja, novo_id, saida, txt};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Map, Value};
use so_core::{s, save, Ctx};
use std::collections::{BTreeMap, HashMap, HashSet};

const MAX: usize = 200_000;
/// Uma atividade de um caso. Datas em segundos.
#[derive(Clone)]
pub struct Ev { caso: String, ativ: String, ini: f64, fim: f64, rec: String, at: Map<String, Value> }

fn pasta(c: &Ctx) -> std::path::PathBuf { c.dir.join("processos") }
fn arq(c: &Ctx, id: &str, x: &str) -> Result<std::path::PathBuf> { if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric()) { bail!("processo inválido") } Ok(pasta(c).join(format!("{id}.{x}.json"))) }
fn le(c: &Ctx, id: &str) -> Result<Value> { ler(&arq(c, id, "def")?).ok_or_else(|| anyhow!("processo não encontrado")) }

/// Lê a origem como tabela, antes das etapas.
fn bruta(c: &Ctx, o: &Value) -> Result<Tab> {
    match txt(o, "tipo") {
        "arquivo" => { let k = super::Cam::nova(c, false)?; let q = k.existe(s(o, "caminho")?)?; le_tab(&q.to_string_lossy(), &std::fs::read(&q)?, o["aba"].as_str()) }
        "tabela" => { let b = Bd::vizinho(c)?; let d = b.def(s(o, "tabela")?)?; crate::dados::tabela_plana(&b, &d, &json!({"tabela": d["nome"], "n": MAX}), true) }
        t => bail!("origem desconhecida: {t}. Use arquivo, tabela ou fluxo"),
    }
}
fn le_tab(n: &str, b: &[u8], aba: Option<&str>) -> Result<Tab> { let l = n.to_lowercase(); if l.ends_with(".csv") || l.ends_with(".txt") { promove(tabela::csv(b, None)?) } else if l.ends_with(".json") { tabela::de_json(&serde_json::from_slice(b)?) } else { promove(tabela::xlsx(b, aba)?.0) } }
fn promove(mut t: Tab) -> Result<Tab> { if !t.rows.is_empty() && t.cols.iter().all(|c| c.starts_with("Column")) { t = tabela::etapa(t, &json!({"tipo": "promover_cabecalhos"}), &|_| bail!(""))? } Ok(t) }
fn transformada(c: &Ctx, d: &Value) -> Result<Tab> { let mut t = bruta(c, &d["origem"])?; for (i, e) in lista(d, "etapas").iter().enumerate() { t = tabela::etapa(t, e, &|_| bail!("esta etapa não usa outra tabela")).map_err(|e| anyhow!("etapa {}: {e}", i + 1))? } Ok(t) }
fn seg(v: &V) -> Option<f64> { match v { V::Date(d) => Some(((d - 25569.0) * 86_400_000.0).round() / 1000.0), V::Str(t) => tabela::ler_data(t).map(|d| ((d - 25569.0) * 86_400_000.0).round() / 1000.0), _ => None } }
/// Datas em segundos, como os eventos.
fn quando(v: &Value) -> Result<f64> { Ok(((expr::data(v)? - 25569.0) * 86_400_000.0).round() / 1000.0) }
fn iso(s: f64) -> String { chrono::DateTime::from_timestamp(s.floor() as i64, 0).map(|d| d.format("%Y-%m-%dT%H:%M:%S").to_string()).unwrap_or_default() }

/// Adivinha as colunas pelo nome e pelo conteúdo, para a pessoa só conferir.
fn palpite(t: &Tab) -> Value {
    let n = |ps: &[&str]| t.cols.iter().find(|c| { let c = crate::dados::banco::norm(c); ps.iter().any(|p| c.contains(p)) }).cloned(); let datas: Vec<&String> = t.cols.iter().enumerate().filter(|(i, _)| { let a: Vec<&V> = t.rows.iter().take(50).map(|r| &r[*i]).filter(|v| !v.vazio()).collect(); !a.is_empty() && a.iter().all(|v| seg(v).is_some()) }).map(|x| x.1).collect();
    json!({"caso": n(&["caso", "case", "pedido", "processo", "id"]), "atividade": n(&["atividade", "activity", "etapa", "evento", "passo"]), "inicio": datas.first(), "fim": datas.get(1), "recurso": n(&["recurso", "resource", "usuario", "responsavel", "pessoa", "quem"])})
}
fn de_tabela(t: &Tab, m: &Value) -> Result<Vec<Ev>> {
    let c = |k: &str| -> Result<Option<usize>> { match txt(m, k) { "" => Ok(None), n => t.col(n).map(Some) } }; let q = |k: &str, r: &str| c(k)?.ok_or_else(|| anyhow!("escolha a coluna de {r}")); let (ca, at, ini) = (q("caso", "caso")?, q("atividade", "atividade")?, q("inicio", "data e hora")?); let (fi, re) = (c("fim")?, c("recurso")?);
    let ex: Vec<(String, usize)> = lista(m, "atributos").iter().filter_map(Value::as_str).map(|n| Ok((n.to_owned(), t.col(n)?))).collect::<Result<_>>()?; let mut o = vec![]; let mut ruins = 0;
    for r in t.rows.iter().take(MAX) { let (k, a) = (r[ca].txt(), r[at].txt()); let Some(i) = seg(&r[ini]).filter(|_| !k.trim().is_empty() && !a.trim().is_empty()) else { ruins += 1; continue }; let f = fi.and_then(|x| seg(&r[x])).unwrap_or(i).max(i); o.push(Ev { caso: k, ativ: a, ini: i, fim: f, rec: re.map(|x| r[x].txt()).unwrap_or_default(), at: ex.iter().map(|(n, x)| (n.clone(), r[*x].js())).collect() }) }
    if o.is_empty() { bail!("nenhuma linha tem caso, atividade e data válidos{}", if ruins > 0 { format!(" ({ruins} linhas ignoradas)") } else { String::new() }) } Ok(o)
}
/// Execuções de um fluxo viram eventos: cada execução é um caso, cada ação é uma atividade.
pub fn de_fluxo(c: &Ctx, f: &str, so: &str) -> Result<Vec<Ev>> {
    Loja::new(c).ler(f)?; let ids: Vec<String> = if so.is_empty() { resumos(c, f, 500).iter().map(|r| txt(r, "id").to_owned()).collect() } else { vec![so.to_owned()] }; let mut o = vec![];
    for id in ids { let Ok(v) = le_exec(c, f, &id) else { continue }; let t0 = quando(&v["inicio"]).unwrap_or(0.0); let mut t = t0; for p in lista(&v, "passos") { if p["estado"] == "pulado" { continue } let d = p["ms"].as_f64().unwrap_or(0.0) / 1000.0; let i = p["inicio"].as_str().and_then(|x| quando(&json!(x)).ok()).filter(|i| *i >= t0).unwrap_or(t); t = i + d; let mut at = Map::new(); at.insert("Estado".into(), p["estado"].clone()); at.insert("Execução".into(), v["estado"].clone()); o.push(Ev { caso: id.clone(), ativ: txt(p, "nome").into(), ini: i, fim: t, rec: String::new(), at }) } }
    Ok(o)
}

struct Caso<'a> { evs: Vec<&'a Ev>, var: String }
fn casos<'a>(l: &'a [Ev]) -> BTreeMap<&'a str, Caso<'a>> { let mut m: BTreeMap<&str, Caso> = BTreeMap::new(); for e in l { m.entry(&e.caso).or_insert(Caso { evs: vec![], var: String::new() }).evs.push(e) } for c in m.values_mut() { c.evs.sort_by(|a, b| a.ini.total_cmp(&b.ini)); /* no mesmo instante vale a ordem em que vieram */ c.var = c.evs.iter().map(|e| e.ativ.as_str()).collect::<Vec<_>>().join("\u{1}"); } m }
fn media(v: &[f64]) -> f64 { if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 } }
fn mediana(v: &[f64]) -> f64 { let mut v = v.to_vec(); v.sort_by(f64::total_cmp); let n = v.len(); if n == 0 { 0.0 } else if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 } }
/// Filtros: de, ate (período do caso), atributos {nome: [valores]}, atividades, variantes (posições), ligacao [a, b], recursos.
fn filtra(l: Vec<Ev>, f: &Value) -> Result<Vec<Ev>> {
    if f.is_null() { return Ok(l) } let per = |k: &str| match &f[k] { Value::Null => Ok(None), v if expr::vazio(v) => Ok(None), v => quando(v).map(Some) }; let (de, ate) = (per("de")?, per("ate")?.map(|x| if txt(f, "ate").len() <= 10 { x + 86399.0 } else { x })); let tx = |k: &str| lista(f, k).iter().map(expr::texto).collect::<Vec<_>>(); let (av, rs, lg) = (tx("atividades"), tx("recursos"), tx("ligacao")); let vs: Vec<usize> = lista(f, "variantes").iter().filter_map(|v| v.as_u64()).map(|x| x as usize).collect();
    let boa: HashSet<String> = { let m = casos(&l); let ord = ordem(&m); m.iter().filter(|(_, c)| { let (i, z) = (c.evs[0].ini, c.evs.iter().map(|e| e.fim).fold(0.0, f64::max)); de.is_none_or(|d| i >= d) && ate.is_none_or(|a| z <= a) && (av.is_empty() || c.evs.iter().any(|e| av.contains(&e.ativ))) && (rs.is_empty() || c.evs.iter().any(|e| rs.contains(&e.rec))) && (lg.len() != 2 || c.evs.windows(2).any(|w| w[0].ativ == lg[0] && w[1].ativ == lg[1])) && (vs.is_empty() || vs.iter().any(|v| ord.get(*v).is_some_and(|o| *o == c.var))) && f["atributos"].as_object().is_none_or(|a| a.iter().all(|(k, v)| { let v: Vec<String> = v.as_array().map(|l| l.iter().map(expr::texto).collect()).unwrap_or_else(|| vec![expr::texto(v)]); v.is_empty() || c.evs.iter().any(|e| v.contains(&expr::texto(&e.at[k]))) })) }).map(|(k, _)| k.to_string()).collect() };
    Ok(l.into_iter().filter(|e| boa.contains(&e.caso)).collect())
}
/// Variantes, da mais comum para a menos comum.
fn ordem(m: &BTreeMap<&str, Caso>) -> Vec<String> { let mut n: HashMap<&str, usize> = HashMap::new(); for c in m.values() { *n.entry(&c.var).or_default() += 1 } let mut v: Vec<(&str, usize)> = n.into_iter().collect(); v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0))); v.into_iter().map(|x| x.0.to_owned()).collect() }
/// Mapa, indicadores e variantes de um conjunto de eventos.
pub fn analisa(l: Vec<Ev>, f: &Value) -> Result<Value> {
    let mut vistos: Vec<Value> = vec![]; { let mut a: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new(); for e in &l { for (k, v) in &e.at { let m = a.entry(k.clone()).or_default(); if m.len() < 200 { *m.entry(expr::texto(v)).or_default() += 1 } } } for (k, v) in a { vistos.push(json!({"nome": k, "valores": v.keys().collect::<Vec<_>>()})) } }
    let ord0 = ordem(&casos(&l)); let l = filtra(l, f)?; let m = casos(&l); if m.is_empty() { return Ok(json!({"casos": 0, "eventos": 0, "nos": [], "ligacoes": [], "variantes": [], "atributos": vistos, "dias": [], "recursos": [], "lista": []})) }
    #[derive(Default)] struct No { n: usize, casos: usize, laco: usize, refeito: usize, d: Vec<f64> } #[derive(Default)] struct Li { n: usize, casos: HashSet<String>, d: Vec<f64> }
    let mut nos: BTreeMap<&str, No> = BTreeMap::new(); let mut lig: BTreeMap<(&str, &str), Li> = BTreeMap::new(); let (mut ini, mut fim): (BTreeMap<&str, usize>, BTreeMap<&str, usize>) = Default::default(); let mut dur = vec![]; let (mut com_laco, mut com_ref) = (0, 0); let mut dias: BTreeMap<String, (usize, Vec<f64>)> = BTreeMap::new(); let mut rec: BTreeMap<&str, (usize, f64)> = BTreeMap::new(); let mut det = vec![];
    for (k, c) in &m {
        let mut n: HashMap<&str, usize> = HashMap::new(); let mut la = false; for (i, e) in c.evs.iter().enumerate() { let x = nos.entry(&e.ativ).or_default(); x.n += 1; x.d.push(e.fim - e.ini); *n.entry(&e.ativ).or_default() += 1; if !e.rec.is_empty() { let r = rec.entry(&e.rec).or_default(); r.0 += 1; r.1 += e.fim - e.ini } if let Some(p) = i.checked_sub(1).map(|j| c.evs[j]) { let y = lig.entry((&p.ativ, &e.ativ)).or_default(); y.n += 1; y.casos.insert(k.to_string()); y.d.push((e.ini - p.fim).max(0.0)); if p.ativ == e.ativ { nos.get_mut(e.ativ.as_str()).unwrap().laco += 1; la = true } } }
        let mut rf = false; for (a, q) in &n { let x = nos.get_mut(a).unwrap(); x.casos += 1; if *q > 1 { x.refeito += q - 1; rf = true } } com_laco += la as usize; com_ref += rf as usize; *ini.entry(&c.evs[0].ativ).or_default() += 1; *fim.entry(&c.evs[c.evs.len() - 1].ativ).or_default() += 1;
        let (a, z) = (c.evs[0].ini, c.evs.iter().map(|e| e.fim).fold(0.0, f64::max)); dur.push(z - a); let d = dias.entry(iso(a)[..10].to_owned()).or_default(); d.0 += 1; d.1.push(z - a); if det.len() < 500 { det.push(json!({"caso": k, "inicio": iso(a), "fim": iso(z), "s": z - a, "eventos": c.evs.len(), "variante": ord0.iter().position(|o| *o == c.var)})) }
    }
    let t = m.len(); let mut vs: BTreeMap<usize, (usize, Vec<f64>, Vec<&str>)> = BTreeMap::new(); for (c, d) in m.values().zip(&dur) { let i = ord0.iter().position(|o| *o == c.var).unwrap_or(0); let v = vs.entry(i).or_default(); v.0 += 1; v.1.push(*d); if v.2.is_empty() { v.2 = c.evs.iter().map(|e| e.ativ.as_str()).collect() } }
    Ok(json!({"casos": t, "eventos": l.len(), "atividades": nos.len(), "duracao_media": media(&dur), "duracao_mediana": mediana(&dur), "casos_com_laco": com_laco, "casos_com_retrabalho": com_ref, "retrabalho_pct": com_ref as f64 * 100.0 / t as f64, "de": iso(l.iter().map(|e| e.ini).fold(f64::MAX, f64::min)), "ate": iso(l.iter().map(|e| e.fim).fold(0.0, f64::max)),
        "nos": nos.iter().map(|(k, n)| json!({"nome": k, "n": n.n, "casos": n.casos, "lacos": n.laco, "retrabalho": n.refeito, "media": media(&n.d), "mediana": mediana(&n.d), "total": n.d.iter().sum::<f64>(), "inicio": ini.get(k).unwrap_or(&0), "fim": fim.get(k).unwrap_or(&0)})).collect::<Vec<_>>(), "ligacoes": lig.iter().map(|((a, b), x)| json!({"de": a, "para": b, "n": x.n, "casos": x.casos.len(), "media": media(&x.d), "mediana": mediana(&x.d)})).collect::<Vec<_>>(),
        "variantes": vs.iter().map(|(i, v)| json!({"i": i, "n": v.0, "pct": v.0 as f64 * 100.0 / t as f64, "media": media(&v.1), "passos": v.2})).collect::<Vec<_>>(), "dias": dias.iter().map(|(k, v)| json!({"dia": k, "n": v.0, "media": media(&v.1)})).collect::<Vec<_>>(), "recursos": rec.iter().map(|(k, v)| json!({"nome": k, "n": v.0, "total": v.1})).collect::<Vec<_>>(), "atributos": vistos, "lista": det}))
}

fn grava_ev(c: &Ctx, id: &str, l: &[Ev]) -> Result<()> { save(&arq(c, id, "log")?, json!(l.iter().map(|e| json!([e.caso, e.ativ, e.ini, e.fim, e.rec, e.at])).collect::<Vec<_>>()).to_string().as_bytes()) }
fn le_ev(c: &Ctx, id: &str) -> Result<Vec<Ev>> { Ok(ler(&arq(c, id, "log")?).and_then(|v| v.as_array().cloned()).unwrap_or_default().iter().map(|e| Ev { caso: expr::texto(&e[0]), ativ: expr::texto(&e[1]), ini: e[2].as_f64().unwrap_or(0.0), fim: e[3].as_f64().unwrap_or(0.0), rec: expr::texto(&e[4]), at: e[5].as_object().cloned().unwrap_or_default() }).collect()) }
/// Cada gravação de tarefa é um caso; o recurso é quem gravou.
fn de_gravacoes(c: &Ctx, o: &Value) -> Result<Vec<Ev>> { let ids: Vec<&str> = lista(o, "ids").iter().filter_map(Value::as_str).collect(); let mut l = vec![]; for g in super::lacunas::gravacoes(c) { if !ids.is_empty() && !ids.contains(&txt(&g, "id")) { continue } for x in lista(&g, "passos") { let ini = quando(&x["inicio"])?; let mut at = Map::new(); at.insert("Programa".into(), x["programa"].clone()); l.push(Ev { caso: format!("{} ({})", txt(&g, "nome"), txt(&g, "id")), ativ: txt(x, "atividade").into(), ini, fim: quando(&x["fim"]).unwrap_or(ini), rec: txt(&g, "autor").into(), at }) } } if l.is_empty() { bail!("nenhuma gravação de tarefa para analisar") } Ok(l) }
fn eventos(c: &Ctx, d: &Value) -> Result<Vec<Ev>> { if d["origem"]["tipo"] == "gravacoes" { de_gravacoes(c, &d["origem"]) } else if d["origem"]["tipo"] == "fluxo" { de_fluxo(c, s(&d["origem"], "fluxo")?, "") } else { de_tabela(&transformada(c, d)?, &d["mapa"]) } }

pub fn processos(c: &Ctx, _: &Value) -> Result<Value> { let mut l: Vec<Value> = std::fs::read_dir(pasta(c)).into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".def.json")).filter_map(|e| ler(&e.path())).collect(); l.sort_by_key(|x| crate::dados::banco::norm(txt(x, "nome"))); Ok(json!(l.iter().map(|d| json!({"id": d["id"], "nome": d["nome"], "origem": d["origem"], "atualizado": d["atualizado"], "casos": d["casos"]})).collect::<Vec<_>>())) }
/// Mostra as primeiras linhas da origem e o palpite de colunas. Arquivo enviado fica em 'eventos/' na pasta dos fluxos.
pub fn processo_previa(c: &Ctx, a: &Value) -> Result<Value> {
    let mut o = a["origem"].clone(); if !a["conteudo_base64"].is_null() || !a["arquivo"].is_null() { let (n, b) = entrada(a)?; let n = so_core::safe_name(&n)?.to_string(); le_tab(&n, &b, None)?; let q = super::Cam::nova(c, false)?.resolve(&format!("eventos/{n}"))?; save(&q, &b)?; o = json!({"tipo": "arquivo", "caminho": format!("eventos/{n}")}) }
    if o["tipo"] == "gravacoes" { let l = de_gravacoes(c, &o)?; return Ok(json!({"origem": o, "casos": l.iter().map(|e| &e.caso).collect::<HashSet<_>>().len()})) } if o["tipo"] == "fluxo" { return Ok(json!({"origem": o, "casos": resumos(c, s(&o, "fluxo")?, 500).len()})) } let t = transformada(c, &json!({"origem": o, "etapas": a["etapas"]}))?; Ok(json!({"origem": o, "previa": t.json(0, 20), "palpite": palpite(&t)}))
}
pub fn processo_salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let id = txt(a, "id"); let novo = id.is_empty(); let mut d = if novo { json!({"id": novo_id("p"), "criado": agora(), "paineis": [painel_padrao()]}) } else { le(c, id)? };
    for k in ["nome", "origem", "etapas", "mapa", "paineis"] { if !a[k].is_null() { d[k] = a[k].clone() } } let n = txt(&d, "nome").trim().to_owned(); if n.is_empty() || n.chars().count() > 100 { bail!("dê um nome de até 100 letras ao processo") } d["nome"] = json!(n); if lista(&d, "paineis").is_empty() { bail!("o processo precisa de um painel") }
    for p in lista(&d, "paineis") { if txt(p, "nome").trim().is_empty() { bail!("dê um nome ao painel") } for k in lista(p, "cartoes") { if !CARTOES.contains(&txt(k, "tipo")) { bail!("cartão desconhecido: {}. Use: {}", txt(k, "tipo"), CARTOES.join(", ")) } } }
    if novo || !a["origem"].is_null() || !a["etapas"].is_null() || !a["mapa"].is_null() { refaz(c, &mut d)? } save(&arq(c, txt(&d, "id"), "def")?, d.to_string().as_bytes())?; Ok(json!({"id": d["id"], "nome": d["nome"], "casos": d["casos"]}))
}
pub const CARTOES: [&str; 9] = ["mapa", "indicador", "rosca", "colunas", "barras", "linhas", "grade", "variantes", "casos"];
fn painel_padrao() -> Value { let k = |t: &str, m: &str, w: u32, h: u32| json!({"id": novo_id("k"), "tipo": t, "medida": m, "w": w, "h": h}); json!({"nome": "Resumo", "filtros": {}, "cartoes": [k("indicador", "casos", 3, 1), k("indicador", "duracao_media", 3, 1), k("indicador", "duracao_mediana", 3, 1), k("indicador", "retrabalho_pct", 3, 1), k("mapa", "n", 8, 4), k("variantes", "n", 4, 4), k("linhas", "n", 6, 2), k("barras", "total", 6, 2)]}) }
fn refaz(c: &Ctx, d: &mut Value) -> Result<()> { let l = eventos(c, d)?; d["casos"] = json!(l.iter().map(|e| &e.caso).collect::<HashSet<_>>().len()); d["atualizado"] = json!(agora()); grava_ev(c, txt(d, "id"), &l) }
pub fn processo_atualizar(c: &Ctx, a: &Value) -> Result<Value> { let mut d = le(c, s(a, "id")?)?; refaz(c, &mut d)?; save(&arq(c, txt(&d, "id"), "def")?, d.to_string().as_bytes())?; Ok(json!({"casos": d["casos"], "atualizado": d["atualizado"]})) }
pub fn processo_excluir(c: &Ctx, a: &Value) -> Result<Value> { let id = s(a, "id")?; le(c, id)?; std::fs::remove_file(arq(c, id, "def")?)?; let _ = std::fs::remove_file(arq(c, id, "log")?); Ok(json!({"ok": true})) }
pub fn processo_ver(c: &Ctx, a: &Value) -> Result<Value> { let d = le(c, s(a, "id")?)?; let mut r = analisa(le_ev(c, txt(&d, "id"))?, &a["filtros"])?; r["processo"] = d; Ok(r) }
/// Mapa direto das execuções de um fluxo, sem salvar. Com 'execucao', só aquela.
pub fn fluxo_mapa(c: &Ctx, a: &Value) -> Result<Value> { let f = s(a, "fluxo")?; let mut r = analisa(de_fluxo(c, f, txt(a, "execucao"))?, &a["filtros"])?; let l = resumos(c, f, 500); let fa: Vec<f64> = l.iter().filter(|x| x["estado"] == "falha").filter_map(|x| quando(&x["inicio"]).ok()).collect(); r["execucoes"] = json!(l.len()); r["falhas"] = json!(fa.len()); let mut z = fa; z.sort_by(f64::total_cmp); r["entre_falhas"] = if z.len() > 1 { json!(media(&z.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>())) } else { Value::Null }; Ok(r) }
/// Eventos do processo em CSV, para usar em outro programa.
pub fn processo_exportar(c: &Ctx, a: &Value) -> Result<Value> { let d = le(c, s(a, "id")?)?; let l = filtra(le_ev(c, txt(&d, "id"))?, &a["filtros"])?; let mut w = csv::WriterBuilder::new().delimiter(b';').from_writer(vec![0xEF, 0xBB, 0xBF]); w.write_record(["Caso", "Atividade", "Início", "Fim", "Recurso"])?; for e in l { let sg = |t: String| if t.starts_with(['=', '+', '-', '@']) { format!("'{t}") } else { t }; w.write_record([sg(e.caso), sg(e.ativ), iso(e.ini), iso(e.fim), sg(e.rec)])? } saida(a, &format!("{}.csv", txt(&d, "nome")), "text/csv", &w.into_inner()?) }

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn mapa_variantes_e_filtros() {
        let d = std::env::temp_dir().join(format!("so-min-{}", novo_id("t"))); let c = Ctx { dir: d.join("fluxos"), headless: true }; let b = "Pedido;Etapa;Quando;Terminou;Quem;Cidade\n1;Recebe;2026-01-01 08:00;2026-01-01 09:00;Ana;Recife\n1;Separa;2026-01-01 10:00;2026-01-01 11:00;Bia;Recife\n1;Envia;2026-01-02 08:00;2026-01-02 08:30;Bia;Recife\n2;Recebe;2026-01-02 08:00;2026-01-02 09:00;Ana;Olinda\n2;Separa;2026-01-02 09:00;2026-01-02 10:00;Bia;Olinda\n2;Separa;2026-01-02 10:00;2026-01-02 11:00;Bia;Olinda\n2;Envia;2026-01-02 12:00;2026-01-02 12:30;Ana;Olinda\n3;Recebe;2026-01-05 08:00;2026-01-05 09:00;Ana;Recife\n3;Separa;2026-01-05 10:00;2026-01-05 11:00;Bia;Recife\n3;Envia;2026-01-05 12:00;2026-01-05 13:00;Bia;Recife\n";
        use base64::Engine; let p = processo_previa(&c, &json!({"arquivo": "log.csv", "conteudo_base64": base64::engine::general_purpose::STANDARD.encode(b)})).unwrap(); assert_eq!(p["palpite"]["caso"], "Pedido"); assert_eq!(p["palpite"]["atividade"], "Etapa"); assert_eq!(p["palpite"]["inicio"], "Quando"); assert_eq!(p["palpite"]["fim"], "Terminou"); let mut m = p["palpite"].clone(); m["recurso"] = json!("Quem"); m["atributos"] = json!(["Cidade"]);
        let id = processo_salvar(&c, &json!({"nome": "Pedidos", "origem": p["origem"], "mapa": m})).unwrap()["id"].clone(); let v = |f: Value| processo_ver(&c, &json!({"id": id, "filtros": f})).unwrap(); let r = v(Value::Null); assert_eq!((r["casos"].clone(), r["eventos"].clone()), (json!(3), json!(10))); assert_eq!(r["variantes"][0]["n"], 2); assert_eq!(r["casos_com_laco"], 1); let sp = r["nos"].as_array().unwrap().iter().find(|n| n["nome"] == "Separa").unwrap(); assert_eq!((sp["n"].clone(), sp["retrabalho"].clone(), sp["lacos"].clone()), (json!(4), json!(1), json!(1))); let li = r["ligacoes"].as_array().unwrap().iter().find(|n| n["de"] == "Recebe").unwrap(); assert_eq!((li["n"].clone(), li["mediana"].clone()), (json!(3), json!(3600.0)));
        assert_eq!(v(json!({"variantes": [1]}))["casos"], 1); assert_eq!(v(json!({"atributos": {"Cidade": ["Recife"]}}))["casos"], 2); assert_eq!(v(json!({"de": "2026-01-02", "ate": "2026-01-02"}))["casos"], 1); assert_eq!(v(json!({"ligacao": ["Separa", "Separa"]}))["casos"], 1); assert_eq!(v(json!({"atividades": ["Nada"]}))["casos"], 0);
        processo_salvar(&c, &json!({"id": id, "etapas": [{"tipo": "renomear", "coluna": "Etapa", "novo": "Fase"}], "mapa": {"caso": "Pedido", "atividade": "Fase", "inicio": "Quando"}})).unwrap(); assert_eq!(v(Value::Null)["eventos"], 10); assert!(processo_salvar(&c, &json!({"id": id, "mapa": {"caso": "Pedido", "atividade": "Sumiu", "inicio": "Quando"}})).is_err()); processo_excluir(&c, &json!({"id": id})).unwrap(); assert_eq!(processos(&c, &json!({})).unwrap(), json!([])); std::fs::remove_dir_all(d).unwrap();
    }
}
