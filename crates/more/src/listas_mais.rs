//! Listas: lugares, grupos de pessoas e a planilha que se atualiza sozinha.
use crate::{base::*, listas::semente, rede};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{cmd, s, save, Cmd, Ctx};
use std::path::{Path, PathBuf};

/// Coordenadas dentro de um texto: "-23,55 -46,63", "-23.55, -46.63" ou o endereço copiado de um site de mapas.
fn coordenadas(t: &str) -> Option<(f64, f64)> {
    let par = |x: &str| -> Option<(f64, f64)> { let n: Vec<f64> = x.split(|c: char| c == ',' || c == ';' || c.is_whitespace()).filter(|p| !p.is_empty()).map(|p| p.parse().ok()).collect::<Option<_>>()?; (n.len() == 2 && n[0].abs() <= 90. && n[1].abs() <= 180.).then(|| (n[0], n[1])) };
    let t = t.trim(); if let Some(r) = t.strip_prefix("geo:") { return par(r.split(['?', ';']).next()?) }
    if t.starts_with("http") {
        let v = |k: &str| t.split(['?', '&', '#']).find_map(|p| p.strip_prefix(k)).map(|x| x.replace("%2C", ",").replace("%2c", ","));
        if let Some(x) = ["q=", "query=", "ll="].iter().find_map(|k| v(k)).and_then(|x| par(&x)) { return Some(x) }
        if let (Some(a), Some(b)) = (v("mlat="), v("mlon=")) { return par(&format!("{a},{b}")) }
        let a = t.split("/@").nth(1)?; let mut p = a.split(','); return par(&format!("{},{}", p.next()?, p.next()?));
    }
    par(t).or_else(|| { let p: Vec<&str> = t.split([' ', ';']).filter(|x| !x.is_empty()).collect(); if p.len() == 2 && p.iter().all(|x| x.contains(',')) { par(&format!("{} {}", p[0].trim_end_matches(',').replace(',', "."), p[1].replace(',', "."))) } else { None } })
}
pub(crate) fn lugar(nome: &str, x: &Value) -> Result<Value> {
    let c = |t: &str| t.chars().filter(|c| !c.is_control()).take(300).collect::<String>().trim().to_owned();
    let mut o = json!({"nome":"","endereco":""}); let mut xy = None;
    match x { Value::String(t) => { xy = coordenadas(t); if xy.is_none() { o["nome"] = json!(c(t)) } }, Value::Object(_) => { o["nome"] = json!(c(txt(x, "nome"))); o["endereco"] = json!(c(txt(x, "endereco"))); if let (Some(a), Some(b)) = (x["lat"].as_f64(), x["lon"].as_f64()) { xy = Some((a, b)) } }, _ => bail!("lugar inválido em '{nome}'") }
    if let Some((a, b)) = xy { if !(a.abs() <= 90. && b.abs() <= 180.) { bail!("em '{nome}', a latitude vai de -90 a 90 e a longitude de -180 a 180") } o["lat"] = json!((a * 1e6).round() / 1e6); o["lon"] = json!((b * 1e6).round() / 1e6) }
    Ok(if txt(&o, "nome").is_empty() && txt(&o, "endereco").is_empty() && xy.is_none() { Value::Null } else { o })
}
pub(crate) fn lugar_txt(x: &Value) -> String { let (n, e) = (txt(x, "nome"), txt(x, "endereco")); match (n.is_empty(), e.is_empty()) { (false, false) => format!("{n}, {e}"), (false, true) => n.into(), (true, false) => e.into(), _ if x["lat"].is_number() => format!("{}, {}", x["lat"], x["lon"]), _ => String::new() } }

/// O nome é de um grupo de que esta pessoa faz parte?
pub(crate) fn no_grupo(v: &Value, grupo: &str, quem: &str) -> bool { linhas(v, "grupos").iter().any(|g| plano(txt(g, "nome")) == plano(grupo) && linhas(g, "membros").iter().filter_map(Value::as_str).any(|m| plano(m) == plano(quem))) }

// ---------- planilha ligada ----------
fn arq(c: &Ctx) -> PathBuf { c.dir.join("planilhas.json") }
fn ligadas(c: &Ctx) -> Vec<Value> { std::fs::read(arq(c)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
fn guarda(c: &Ctx, l: &[Value]) -> Result<()> { save(&arq(c), json!(l).to_string().as_bytes()) }
/// Grava só quando o que a lista mostra mudou, ou quando o arquivo sumiu.
fn grava(c: &Ctx, p: &mut Value) -> Result<bool> {
    let a = json!({"lista":p["lista"],"vista":p["vista"],"formato":"xlsx"}); let mut m = a.clone(); m["formato"] = json!("csv"); let r = crate::listas_arq::exportar(c, &m)?; let mut h = std::hash::DefaultHasher::new(); use std::hash::{Hash, Hasher}; r["conteudo"].to_string().hash(&mut h); r["base64"].to_string().hash(&mut h); let marca = format!("{:016x}", h.finish());
    let d = PathBuf::from(txt(p, "caminho")); if p["marca"] == marca && d.is_file() { return Ok(false) } if !d.parent().is_some_and(Path::is_dir) { bail!("a pasta da planilha não está ao alcance: {}", d.display()) }
    let r = crate::listas_arq::exportar(c, &a)?; save(&d, &de_b64(txt(&r, "base64"))?).map_err(|_| anyhow!("não deu para atualizar {}: feche o arquivo no outro programa", d.file_name().unwrap_or_default().to_string_lossy()))?; p["marca"] = json!(marca); p["em"] = json!(agora()); Ok(true)
}

pub(crate) fn comandos() -> Vec<Cmd> { vec![
    cmd("lugar_procurar", "Procura um endereço ou lugar no OpenStreetMap e traz as coordenadas. Só acessa a internet quando chamado", json!({"q":t()}), &["q"], false, |_, a| {
        let q = s(a, "q")?.trim(); if q.is_empty() || q.chars().count() > 300 { bail!("escreva o endereço") } let pc: String = q.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
        let r: Value = serde_json::from_slice(&rede::pegar(&format!("{}/search?format=jsonv2&limit=8&accept-language=pt-BR&q={pc}", std::env::var("SO_MAPA").unwrap_or_else(|_| "https://nominatim.openstreetmap.org".into())), false, 2 << 20)?.b).map_err(|_| anyhow!("o serviço de mapas respondeu algo que não entendi"))?; let n = |x: &Value| x.as_f64().or_else(|| x.as_str()?.parse().ok());
        Ok(json!(r.as_array().into_iter().flatten().filter_map(|x| Some(json!({"nome":txt(x, "name"),"endereco":txt(x, "display_name"),"lat":n(&x["lat"])?,"lon":n(&x["lon"])?}))).collect::<Vec<_>>()))
    }),
    cmd("lugar_ler", "Entende coordenadas escritas ou o link de um site de mapas, sem acessar a internet", json!({"texto":t()}), &["texto"], false, |_, a| Ok(coordenadas(s(a, "texto")?).map_or(json!({}), |(a, b)| json!({"lat":a,"lon":b})))),
    cmd("grupo_gravar", "Cria (sem id) ou muda um grupo de pessoas, que serve de valor nas colunas de pessoa", json!({"id":t(),"nome":t(),"membros":{"type":"array","items":t()}}), &["nome"], true, |c, a| tx(c, semente, "", |v| { let n = s(a, "nome")?.trim().chars().take(80).collect::<String>(); if n.is_empty() { bail!("dê um nome ao grupo") } let i = a["id"].as_str().map_or_else(id, str::to_owned);
        if !v["grupos"].is_array() { v["grupos"] = json!([]) } if linhas(v, "grupos").iter().any(|g| g["id"] != i && plano(txt(g, "nome")) == plano(&n)) { bail!("já existe um grupo com esse nome") } if a["id"].is_string() { ver(v, "grupos", &i)?; }
        let mut m: Vec<String> = vec![]; for x in linhas(a, "membros").iter().filter_map(Value::as_str).map(str::trim).filter(|x| !x.is_empty()).take(500) { if !m.iter().any(|y| plano(y) == plano(x)) { m.push(x.chars().take(120).collect()) } } let g = json!({"id":i,"nome":n,"membros":m}); let l = tab(v, "grupos"); match l.iter_mut().find(|g| g["id"] == i) { Some(x) => *x = g.clone(), None => l.push(g.clone()) } Ok(g) })),
    cmd("grupo_excluir", "Exclui um grupo. O nome continua nos itens onde ele já estava", json!({"id":t()}), &["id"], true, |c, a| tx(c, semente, "", |v| { let i = s(a, "id")?; ver(v, "grupos", i)?; tab(v, "grupos").retain(|g| g["id"] != i); Ok(json!({"ok":true})) })),
    cmd("planilhas", "Planilhas .xlsx ligadas às listas, que se atualizam quando a lista muda", json!({}), &[], false, |c, _| Ok(json!(ligadas(c)))),
    cmd("planilha_ligar", "Cria numa pasta uma planilha .xlsx com uma exibição da lista e a mantém em dia. O que mudar na planilha não volta para a lista", json!({"lista":t(),"vista":t(),"pasta":t(),"nome":t()}), &["lista", "pasta"], true, |c, a| {
        let v = ler(c, semente)?; let l = ver(&v, "listas", s(a, "lista")?)?; let d = Path::new(s(a, "pasta")?); if !d.is_absolute() || !d.is_dir() { bail!("escreva o caminho inteiro de uma pasta que existe") } if let Some(w) = a["vista"].as_str().filter(|w| !w.is_empty()) { ver(l, "vistas", w)?; }
        let n = so_core::safe_name(a["nome"].as_str().map(str::trim).filter(|n| !n.is_empty()).unwrap_or(txt(l, "nome")).trim_end_matches(".xlsx"))?; let mut j = d.join(format!("{n}.xlsx")); let mut k = 2; while j.exists() { j = d.join(format!("{n} ({k}).xlsx")); k += 1 }
        let mut p = json!({"id":id(),"lista":l["id"],"vista":a["vista"].as_str().unwrap_or(""),"nome":l["nome"],"caminho":j}); grava(c, &mut p)?; let mut t = ligadas(c); if t.len() >= 100 { bail!("no máximo 100 planilhas ligadas") } t.push(p.clone()); guarda(c, &t)?; Ok(p) }),
    cmd("planilha_soltar", "Para de atualizar uma planilha ligada. O arquivo fica onde está", json!({"id":t()}), &["id"], true, |c, a| { let i = s(a, "id")?; let mut l = ligadas(c); let n = l.len(); l.retain(|p| p["id"] != i); if l.len() == n { bail!("essa planilha não está ligada") } guarda(c, &l)?; Ok(json!({"ok":true})) }),
    cmd("planilhas_rodar", "Atualiza agora as planilhas ligadas cujas listas mudaram", json!({}), &[], true, |c, _| {
        let mut l = ligadas(c); if l.is_empty() { return Ok(json!({"mudou":0,"erros":[]})) } let v = ler(c, semente)?; let antes = json!(l); l.retain(|p| ver(&v, "listas", txt(p, "lista")).is_ok()); let (mut n, mut er) = (0, vec![]); for p in &mut l { match grava(c, p) { Ok(true) => n += 1, Ok(false) => {} Err(e) => er.push(e.to_string()) } } if json!(l) != antes { guarda(c, &l)? } Ok(json!({"mudou":n,"erros":er})) }),
] }
#[cfg(test)] mod t { use super::*;
    #[test] fn acha_coordenadas() { for (t, r) in [("-23.55, -46.63", true), ("-23,55 -46,63", true), ("geo:-23.55,-46.63?z=12", true), ("https://www.google.com/maps/place/X/@-23.55,-46.63,17z", true), ("https://www.openstreetmap.org/?mlat=-23.55&mlon=-46.63#map=1/2/3", true), ("https://maps.google.com/?q=-23.55%2C-46.63", true), ("Rua 10, 20", false), ("Avenida Paulista", false), ("100, 200", false)] { assert_eq!(coordenadas(t), r.then_some((-23.55, -46.63)), "{t}") } }
}
