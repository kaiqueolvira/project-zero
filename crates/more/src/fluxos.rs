//! Fluxos: quando algo acontece no Listas ou no Planos, faz passos em qualquer app do pacote. Roda neste computador, com o app aberto, e nunca manda nada para fora: e-mail fica nos rascunhos.
use crate::base::*;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Map, Value};
use so_core::{cmd, outro_app, s, save, Cmd, Ctx};
use std::path::PathBuf;

const CONDS: &[&str] = &["sempre", "igual", "diferente", "contem", "maior", "menor", "vazio", "preenchido"];
const PASSOS: &[&str] = &["definir", "tarefa", "evento", "email", "item", "cartao", "aviso", "se"];
fn arq(c: &Ctx, n: &str) -> PathBuf { c.dir.join(n) }
fn le_arq(c: &Ctx, n: &str) -> Value { std::fs::read(arq(c, n)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null) }
fn fluxos(c: &Ctx) -> Vec<Value> { le_arq(c, "fluxos.json").as_array().cloned().unwrap_or_default() }
fn guarda(c: &Ctx, l: &[Value]) -> Result<()> { save(&arq(c, "fluxos.json"), serde_json::to_string(l)?.as_bytes()) }
fn app(c: &Ctx) -> &str { c.dir.file_name().and_then(|x| x.to_str()).unwrap_or("") }

/// Um item da lista ou cartão do plano, com os campos em texto.
struct Reg { id: String, onde: String, campos: Map<String, Value> }
fn registros(c: &Ctx, ondes: &[String]) -> Result<Vec<Reg>> {
    let mut o = vec![]; let tx = |x: &Value| x.as_str().map(str::to_owned).unwrap_or_default();
    if app(c) == "listas" {
        let v = ler(c, crate::listas::semente)?;
        for l in linhas(&v, "listas").iter().filter(|l| ondes.iter().any(|i| l["id"] == i.as_str())) { let cs = crate::listas_valores::todas(&v, l); for x in linhas(&v, "itens").iter().filter(|x| x["lista"] == l["id"] && !sim(x, "pasta_eh")) { let y = crate::listas_valores::completar(&v, l, x); o.push(Reg { id: tx(&x["id"]), onde: tx(&l["id"]), campos: cs.iter().map(|k| (txt(k, "nome").to_owned(), json!(crate::listas_valores::mostra(&v, k, &y["vals"][txt(k, "id")])))).collect() }) } }
    } else {
        let v = crate::planos::le(c)?;
        for x in linhas(&v, "cartoes").iter().filter(|x| ondes.iter().any(|i| x["plano"] == i.as_str())) { let p = ver(&v, "planos", txt(x, "plano"))?; let nome = |t: &str, i: &str| linhas(p, t).iter().find(|b| b["id"] == i).map(|b| txt(b, "nome").to_owned()).unwrap_or_default(); let junta = |k: &str| linhas(x, k).iter().filter_map(Value::as_str).collect::<Vec<_>>().join("; ");
            let mut m = Map::new(); for (n, k) in [("Título", "titulo"), ("Anotações", "nota"), ("Início", "inicio"), ("Vencimento", "vence")] { m.insert(n.into(), json!(txt(x, k))); } m.insert("Balde".into(), json!(nome("baldes", txt(x, "balde"))));
            m.insert("Progresso".into(), json!(match txt(x, "progresso") { "feito" => "Concluído", "andamento" => "Em andamento", _ => "Não iniciado" })); m.insert("Prioridade".into(), json!(match txt(x, "prioridade") { "urgente" => "Urgente", "importante" => "Importante", "baixa" => "Baixa", _ => "Média" }));
            m.insert("Responsáveis".into(), json!(junta("pessoas"))); m.insert("Etiquetas".into(), json!(linhas(x, "etiquetas").iter().filter_map(Value::as_str).map(|i| nome("etiquetas", i)).collect::<Vec<_>>().join("; "))); o.push(Reg { id: tx(&x["id"]), onde: tx(&x["plano"]), campos: m }) }
    } Ok(o)
}
fn numero(t: &str) -> Option<f64> { t.trim().parse().ok().or_else(|| t.trim().trim_start_matches("R$").trim().replace('.', "").replace(',', ".").parse().ok()) }
fn vale(campos: &Map<String, Value>, q: &Value) -> bool {
    let cond = txt(q, "cond"); if cond.is_empty() || cond == "sempre" { return true } let x = campos.get(txt(q, "campo")).and_then(Value::as_str).unwrap_or(""); let v = troca(txt(q, "valor"), campos);
    match cond { "igual" => plano(x) == plano(&v), "diferente" => plano(x) != plano(&v), "contem" => plano(x).contains(&plano(&v)), "vazio" => x.trim().is_empty(), "preenchido" => !x.trim().is_empty(), "maior" | "menor" => { let o = match (numero(x), numero(&v)) { (Some(a), Some(b)) => a.partial_cmp(&b), _ if x.trim().is_empty() => None, _ => Some(x.cmp(v.as_str())) }; o == Some(if cond == "maior" { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Less }) } _ => false }
}
/// Troca [Coluna], [hoje] e [hoje+3] pelo valor.
pub fn troca(t: &str, campos: &Map<String, Value>) -> String {
    let mut o = String::new(); let mut r = t;
    while let Some(i) = r.find('[') { let Some(f) = r[i..].find(']') else { break }; o += &r[..i]; let k = &r[i + 1..i + f]; let q = plano(k);
        if let Some(x) = campos.iter().find(|x| plano(x.0) == q) { o += x.1.as_str().unwrap_or("") } else if let Some(d) = q.strip_prefix("hoje") { match if d.trim().is_empty() { Some(0) } else { d.replace(' ', "").parse::<i64>().ok() } { Some(n) => o += &(hoje() + chrono::Duration::days(n.clamp(-3650, 3650))).to_string(), None => o += &r[i..i + f + 1] } } else { o += &r[i..i + f + 1] } r = &r[i + f + 1..]; } o + r
}
fn pelo_nome(app: &str, cm: &str, tab: &str, n: &str) -> Result<String> { let r = outro_app(app, cm, &json!({}))?; let l = if r.is_array() { &r } else { &r[tab] }; l.as_array().into_iter().flatten().find(|x| x["id"] == n || plano(txt(x, "nome")) == plano(n)).and_then(|x| x["id"].as_str()).map(str::to_owned).ok_or_else(|| anyhow!("não achei \"{n}\"")) }
/// Data escrita nos dois jeitos: 2026-12-31 ou 31/12/2026.
fn dia(t: &str) -> Value { let t = t.trim(); if let Ok(d) = data(t) { return json!(d.to_string()) } let p: Vec<&str> = t.get(..10).unwrap_or(t).split('/').collect(); if p.len() == 3 { if let Ok(d) = data(&format!("{}-{:0>2}-{:0>2}", p[2], p[1], p[0])) { return json!(d.to_string()) } } Value::Null }
/// Nome de pessoa vira o endereço que a Agenda conhece, para avisar o responsável da tarefa.
fn endereco(nome: &str) -> Option<String> { let r = outro_app("agenda", "contatos", &json!({"q":nome})).ok()?; let l = r.as_array().or(r["contatos"].as_array())?; let x = l.iter().find(|x| plano(txt(x, "nome")) == plano(nome))?; x["emails"].as_array().and_then(|l| l.first()).map(|e| e.as_str().or(e["email"].as_str()).or(e["valor"].as_str()).unwrap_or("").to_owned()).or_else(|| x["email"].as_str().map(str::to_owned)).filter(|e| e.contains('@')) }
fn passo(c: &Ctx, p: &Value, r: Option<&Reg>, avisos: &mut Vec<Value>) -> Result<bool> {
    let vazio = Map::new(); let m = r.map_or(&vazio, |r| &r.campos); let g = |k: &str| troca(txt(p, k), m);
    match txt(p, "tipo") {
        "se" => return Ok(vale(m, p)), "aviso" => avisos.push(json!(g("texto"))),
        "definir" => { let r = r.ok_or_else(|| anyhow!("este passo precisa de um item"))?; let (k, x) = (txt(p, "campo"), g("valor"));
            if app(c) == "listas" { outro_app("listas", "item_gravar", &json!({"id":r.id,"vals":{k:if x.is_empty() { Value::Null } else { json!(x) }}}))?; }
            else { let (k, x) = match k { "Título" => ("titulo", json!(x)), "Anotações" => ("nota", json!(x)), "Início" => ("inicio", dia(&x)), "Vencimento" => ("vence", dia(&x)), "Progresso" => ("progresso", json!(match plano(&x).as_str() { "concluido" | "feito" => "feito", "em andamento" => "andamento", _ => "nao" })), "Prioridade" => ("prioridade", json!(match plano(&x).as_str() { "urgente" => "urgente", "importante" => "importante", "baixa" => "baixa", _ => "media" })), "Responsáveis" => ("pessoas", json!(x.split(';').map(str::trim).filter(|x| !x.is_empty()).collect::<Vec<_>>())),
                "Balde" => { let v = crate::planos::le(c)?; ("balde", linhas(ver(&v, "planos", &r.onde)?, "baldes").iter().find(|b| plano(txt(b, "nome")) == plano(&x)).map(|b| b["id"].clone()).ok_or_else(|| anyhow!("não há balde \"{x}\""))?) } _ => bail!("este campo não pode ser mudado pelo fluxo") }; outro_app("planos", "editar", &json!({"id":r.id,k:x}))?; } }
        "tarefa" => { let mut a = json!({"titulo":g("titulo"),"nota":g("texto"),"vence":dia(&g("data"))}); if a["vence"].is_null() { a.as_object_mut().unwrap().remove("vence"); } let l = g("lista"); if !l.is_empty() { a["lista"] = json!(pelo_nome("tarefas", "listas", "listas", &l)?) } outro_app("tarefas", "criar", &a)?; }
        "evento" => { let d = dia(&g("data")); let d = d.as_str().ok_or_else(|| anyhow!("o evento precisa de uma data"))?; let h = g("hora"); let mut a = json!({"titulo":g("titulo"),"nota":g("texto")}); if h.len() == 5 { a["inicio"] = json!(format!("{d}T{h}")) } else { a["inicio"] = json!(format!("{d}T00:00")); a["diatodo"] = json!(true) } outro_app("agenda", "evento_gravar", &a)?; }
        "email" => { let para: Vec<String> = g("para").split([';', ',']).map(str::trim).filter(|x| !x.is_empty()).filter_map(|x| if x.contains('@') { Some(x.to_owned()) } else { endereco(x) }).collect(); let e = |x: &str| x.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"); outro_app(app(c), "email_preparar", &json!({"assunto":g("titulo"),"para":para,"html":g("texto").lines().map(|l| format!("<p>{}</p>", e(l))).collect::<String>()}))?; }
        "item" => { let l = pelo_nome("listas", "listas", "listas", &g("lista"))?; let mut v = Map::new(); for x in txt(p, "texto").lines() { if let Some((k, x)) = x.split_once(':') { v.insert(k.trim().into(), json!(troca(x.trim(), m))); } } if v.is_empty() { bail!("escreva os valores do item, um por linha: Coluna: valor") } outro_app("listas", "item_gravar", &json!({"lista":l,"vals":v}))?; }
        "cartao" => { let l = pelo_nome("planos", "planos", "planos", &g("lista"))?; let mut a = json!({"plano":l,"titulo":g("titulo"),"nota":g("texto")}); if let Value::String(d) = dia(&g("data")) { a["vence"] = json!(d) } outro_app("planos", "criar", &a)?; }
        x => bail!("passo desconhecido: {x}"),
    } Ok(true)
}
/// Roda os passos em ordem; para no primeiro erro ou quando um "só se" não vale.
fn roda(c: &Ctx, f: &Value, r: Option<&Reg>, avisos: &mut Vec<Value>) -> Value {
    let mut n = 0; let mut msg = String::new(); let mut ok = true;
    for p in linhas(f, "passos") { match passo(c, p, r, avisos) { Ok(true) => n += 1, Ok(false) => { msg = "parou no passo \"só se\"".into(); break } Err(e) => { ok = false; msg = format!("passo {}: {e}", n + 1); break } } }
    json!({"em":agora(),"fluxo":f["id"],"nome":f["nome"],"item":r.and_then(|r| r.campos.values().next().cloned()),"ok":ok,"passos":n,"msg":msg})
}
struct Trava(PathBuf); impl Drop for Trava { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
fn trava(c: &Ctx) -> Option<Trava> { let p = arq(c, ".fluxos.trava"); if std::fs::metadata(&p).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|d| d.as_secs() > 120)) { let _ = std::fs::remove_file(&p); } std::fs::OpenOptions::new().write(true).create_new(true).open(&p).ok().map(|_| Trava(p)) }
fn anota(e: &mut Value, l: &[Value]) { if !e["historico"].is_array() { e["historico"] = json!([]) } let h = e["historico"].as_array_mut().unwrap(); for x in l { h.insert(0, x.clone()) } h.truncate(100); }
fn base(rs: &[Reg]) -> Value { let mut o = Map::new(); for r in rs { o.insert(r.id.clone(), json!(r.campos)); } json!(o) }

pub fn comandos() -> Vec<Cmd> { vec![
    cmd("fluxos", "Fluxos deste app, os campos e lugares que podem usar, e o histórico das últimas vezes", json!({}), &[], false, |c, _| {
        let e = le_arq(c, "fluxos_estado.json"); let l: Vec<(String, String)> = if app(c) == "listas" { linhas(&ler(c, crate::listas::semente)?, "listas").iter().map(|l| (txt(l, "id").into(), txt(l, "nome").into())).collect() } else { linhas(&crate::planos::le(c)?, "planos").iter().map(|l| (txt(l, "id").into(), txt(l, "nome").into())).collect() };
        let campos = |i: &str| -> Result<Vec<String>> { if app(c) == "listas" { let v = ler(c, crate::listas::semente)?; Ok(crate::listas_valores::todas(&v, ver(&v, "listas", i)?).iter().map(|k| txt(k, "nome").to_owned()).collect()) } else { Ok(["Título", "Balde", "Progresso", "Prioridade", "Início", "Vencimento", "Responsáveis", "Etiquetas", "Anotações"].map(str::to_owned).to_vec()) } };
        Ok(json!({"fluxos":fluxos(c),"historico":e["historico"].as_array().cloned().unwrap_or_default(),"ondes":l.iter().map(|(i, n)| Ok(json!({"id":i,"nome":n,"campos":campos(i)?}))).collect::<Result<Vec<_>>>()?}))
    }),
    cmd("fluxo_gravar", "Cria (sem id) ou edita um fluxo. quando: {tipo: criado, mudou, botao ou hora; onde: id da lista ou do plano; campo, cond, valor; hora: 08:00; dias: 0 (domingo) a 6}. passos: lista de {tipo: definir, tarefa, evento, email, item, cartao, aviso ou se; titulo, texto, data, hora, para, lista, campo, cond, valor}. Textos aceitam [Coluna] e [hoje+3]. E-mail fica só nos rascunhos", json!({"id":t(),"nome":t(),"ativo":{"type":"boolean"},"quando":{"type":"object"},"passos":{"type":"array","items":{"type":"object"}}}), &[], true, |c, a| {
        let mut l = fluxos(c); let mut f = match a["id"].as_str() { Some(i) => l.iter().find(|f| f["id"] == i).cloned().ok_or_else(|| anyhow!("fluxo não encontrado"))?, None => json!({"id":id(),"nome":"","ativo":true,"quando":{},"passos":[]}) }; for k in ["nome", "ativo", "quando", "passos"] { if !a[k].is_null() { f[k] = a[k].clone() } }
        if txt(&f, "nome").trim().is_empty() { bail!("dê um nome ao fluxo") } let q = &f["quando"]; let tp = txt(q, "tipo"); if !["criado", "mudou", "botao", "hora"].contains(&tp) { bail!("escolha quando o fluxo começa") } if !txt(q, "cond").is_empty() && !CONDS.contains(&txt(q, "cond")) { bail!("condição inválida") }
        if tp == "hora" { if !txt(q, "hora").split_once(':').is_some_and(|(h, m)| h.parse::<u8>().is_ok_and(|h| h < 24) && m.len() == 2 && m.parse::<u8>().is_ok_and(|m| m < 60)) { bail!("hora inválida: use 08:00") } } else { let i = txt(q, "onde"); let ha = if app(c) == "listas" { ver(&ler(c, crate::listas::semente)?, "listas", i).is_ok() } else { ver(&crate::planos::le(c)?, "planos", i).is_ok() }; if !ha { bail!("escolha a lista ou o plano do fluxo") } }
        let ps = linhas(&f, "passos"); if ps.is_empty() || ps.len() > 30 { bail!("o fluxo precisa de 1 a 30 passos") } for p in ps { let k = txt(p, "tipo"); if !PASSOS.contains(&k) { bail!("passo desconhecido: {k}") } if ["tarefa", "evento", "email", "cartao"].contains(&k) && txt(p, "titulo").trim().is_empty() { bail!("falta o título de um passo") } if k == "definir" && tp == "hora" { bail!("fluxo por hora não tem um item para mudar") } }
        // Ligar agora não conta o que já existe como novidade.
        let mut e = le_arq(c, "fluxos_estado.json"); if !e.is_object() { e = json!({}) } let i = txt(&f, "id").to_owned(); if tp != "hora" { let on = txt(q, "onde").to_owned(); if e["base"][&on].is_null() || a["ativo"] == true { e["base"][&on] = base(&registros(c, &[on.clone()])?) } } else if a["id"].is_null() { let ja = chrono::Local::now().format("%H:%M").to_string().as_str() >= txt(q, "hora"); if ja { e["hora"][&i] = json!(hoje().to_string()) } } save(&arq(c, "fluxos_estado.json"), e.to_string().as_bytes())?;
        match l.iter_mut().find(|x| x["id"] == i.as_str()) { Some(x) => *x = f.clone(), None => l.push(f.clone()) } guarda(c, &l)?; Ok(f)
    }),
    cmd("fluxo_excluir", "Exclui um fluxo", json!({"id":t()}), &["id"], true, |c, a| { let i = s(a, "id")?; let mut l = fluxos(c); let n = l.len(); l.retain(|f| f["id"] != i); if l.len() == n { bail!("fluxo não encontrado") } guarda(c, &l)?; Ok(json!({"ok":true})) }),
    cmd("fluxo_disparar", "Roda um fluxo agora, num item (ou sem item, se for por hora)", json!({"id":t(),"item":t()}), &["id"], true, |c, a| {
        let i = s(a, "id")?; let f = fluxos(c).into_iter().find(|f| f["id"] == i).ok_or_else(|| anyhow!("fluxo não encontrado"))?; let on = txt(&f["quando"], "onde").to_owned(); let rs = registros(c, &[on])?; let r = match a["item"].as_str() { Some(i) => Some(rs.iter().find(|r| r.id == i).ok_or_else(|| anyhow!("o item não é desta lista"))?), None => None };
        if r.is_none() && linhas(&f, "passos").iter().any(|p| p["tipo"] == "definir") { bail!("escolha um item para rodar este fluxo") } let mut av = vec![]; let h = roda(c, &f, r, &mut av); let mut e = le_arq(c, "fluxos_estado.json"); if !e.is_object() { e = json!({}) } anota(&mut e, &[h.clone()]); save(&arq(c, "fluxos_estado.json"), e.to_string().as_bytes())?; Ok(json!({"resultado":h,"avisos":av}))
    }),
    cmd("fluxos_rodar", "Confere o que mudou desde a última vez e roda os fluxos ligados. A tela chama sozinha", json!({}), &[], true, |c, _| {
        let fs: Vec<Value> = fluxos(c).into_iter().filter(|f| sim(f, "ativo") && f["quando"]["tipo"] != "botao").collect(); if fs.is_empty() { return Ok(json!({"rodou":[],"avisos":[]})) } let Some(_t) = trava(c) else { return Ok(json!({"rodou":[],"avisos":[]})) };
        let mut e = le_arq(c, "fluxos_estado.json"); if !e.is_object() { e = json!({}) } let antes = e.clone(); let mut ondes: Vec<String> = fs.iter().filter(|f| f["quando"]["tipo"] != "hora").map(|f| txt(&f["quando"], "onde").to_owned()).collect(); ondes.sort(); ondes.dedup(); let rs = registros(c, &ondes)?; let (mut feito, mut av) = (vec![], vec![]);
        for r in &rs { let b = &e["base"][&r.onde]; if b.is_null() { continue } let velho = &b[&r.id]; let novo = velho.is_null(); if !novo && *velho == json!(r.campos) { continue }
            for f in fs.iter().filter(|f| f["quando"]["onde"] == r.onde.as_str()) { let q = &f["quando"]; if (q["tipo"] == "criado") != novo { continue }
                // "Mudou" com campo só vale quando aquele campo mudou; com condição, quando passa a valer.
                if !novo { let k = txt(q, "campo"); if !k.is_empty() && velho[k] == r.campos.get(k).cloned().unwrap_or(Value::Null) { continue } } if !vale(&r.campos, q) || feito.len() >= 200 { continue } feito.push(roda(c, f, Some(r), &mut av)) } }
        // O que os próprios passos mudaram não dispara de novo.
        for on in &ondes { e["base"][on] = base(&registros(c, &[on.clone()])?) }
        let ag = chrono::Local::now(); let (h, d) = (ag.format("%H:%M").to_string(), hoje().to_string()); let sem = { use chrono::Datelike; ag.weekday().num_days_from_sunday() as u64 };
        for f in fs.iter().filter(|f| f["quando"]["tipo"] == "hora") { let q = &f["quando"]; let i = txt(f, "id"); let ds = linhas(q, "dias"); if h.as_str() < txt(q, "hora") || e["hora"][i] == d.as_str() || !ds.is_empty() && !ds.iter().any(|x| x.as_u64() == Some(sem)) { continue } e["hora"][i] = json!(d); feito.push(roda(c, f, None, &mut av)) }
        anota(&mut e, &feito); if e != antes { save(&arq(c, "fluxos_estado.json"), e.to_string().as_bytes())? } Ok(json!({"rodou":feito,"avisos":av}))
    }),
] }
#[cfg(test)] mod t {
    use super::*;
    #[test] fn troca_campos() { let m = json!({"Preço":"10","Quem é":"Ana [Preço]"}); let m = m.as_object().unwrap(); assert_eq!(troca("[preco] de [quem e], [nada] e [hoje]", m), format!("10 de Ana [Preço], [nada] e {}", hoje())); assert_eq!(troca("sem fim [", m), "sem fim ["); assert!(vale(m, &json!({"campo":"Preço","cond":"maior","valor":"9,5"}))); assert!(!vale(m, &json!({"campo":"Outro","cond":"menor","valor":"1"}))); assert_eq!(dia("31/12/2026"), json!("2026-12-31")); assert_eq!(dia("nada"), Value::Null); }
}
