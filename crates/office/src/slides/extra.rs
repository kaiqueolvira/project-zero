//! O que o formato .pptx não guarda (ou guarda diferente) vai junto, num customXml: a diferença entre o modelo e o que se lê de volta.
//! Assim nada se perde ao salvar, e o PowerPoint continua abrindo o arquivo. Se outro programa mudar o objeto, vale a mudança dele.
use crate::comum::{lista, t};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

pub const PARTE: &str = "customXml/item1.xml";
fn hash(v: &str) -> String { let mut h = 0xcbf29ce484222325u64; for b in v.bytes() { h = (h ^ b as u64).wrapping_mul(0x100000001b3) } format!("{h:016x}") }
fn hv(v: &Value) -> String { hash(&v.to_string()) }
/// Diferença de `de` para `para`; Null = iguais.
fn dif(de: &Value, para: &Value) -> Value {
    if de == para { return Value::Null } match (de, para) {
        (Value::Object(a), Value::Object(z)) => { let (mut mais, mut muda) = (Map::new(), Map::new()); let menos: Vec<&String> = a.keys().filter(|k| !z.contains_key(*k)).collect(); for (k, v) in z { match a.get(k) { None => { mais.insert(k.clone(), v.clone()); } Some(x) => { let d = dif(x, v); if !d.is_null() { muda.insert(k.clone(), d); } } } } let mut o = json!({}); if !mais.is_empty() { o["+"] = json!(mais) } if !muda.is_empty() { o["~"] = json!(muda) } if !menos.is_empty() { o["-"] = json!(menos) } o }
        (Value::Array(a), Value::Array(z)) if a.len() == z.len() && a.iter().all(|x| x.is_object() || x.is_array()) => { let mut m = Map::new(); for (i, (x, y)) in a.iter().zip(z).enumerate() { let d = dif(x, y); if !d.is_null() { m.insert(i.to_string(), d); } } json!({"[":m}) }
        _ => json!({"=":para}),
    }
}
/// `so_novos`: aplica só as chaves que não existem no lido.
fn aplica(v: &mut Value, d: &Value, so_novos: bool) {
    if d.is_null() { return } if let Some(x) = d.get("=") { if !so_novos { *v = x.clone() } return } if let Some(m) = d["["].as_object() { for (k, x) in m { if let Some(q) = k.parse::<usize>().ok().and_then(|i| v.get_mut(i)) { aplica(q, x, so_novos) } } return }
    let Some(o) = v.as_object_mut() else { return }; if !so_novos { for k in lista(&d["-"]) { if let Some(k) = k.as_str() { o.remove(k); } } } if let Some(m) = d["+"].as_object() { for (k, x) in m { if !so_novos || !o.contains_key(k) { o.insert(k.clone(), x.clone()); } } } if let Some(m) = d["~"].as_object() { for (k, x) in m { if let Some(q) = o.get_mut(k) { aplica(q, x, so_novos) } } }
}
fn troca(v: &mut Value, m: &HashMap<String, String>) { match v { Value::String(s) => if let Some(n) = s.strip_prefix("m:").and_then(|k| m.get(k)) { *s = format!("m:{n}") }, Value::Array(a) => a.iter_mut().for_each(|x| troca(x, m)), Value::Object(o) => o.iter_mut().for_each(|(k, x)| if k != "midia" { troca(x, m) }), _ => {} } }
/// Dá às mídias lidas os nomes que elas tinham no modelo original.
fn renomeia(d: &mut Value, nomes: &HashMap<String, String>) { let Some(m) = d["midia"].as_object().cloned() else { return }; let mut mapa = HashMap::new(); let mut novo = Map::new(); let mut k0 = 0; for (k, u) in &m { let n = nomes.get(&hash(u.as_str().unwrap_or(""))).filter(|n| !novo.contains_key(*n)).cloned().unwrap_or_else(|| { while nomes.values().any(|x| *x == format!("x{k0}")) || novo.contains_key(&format!("x{k0}")) { k0 += 1 } format!("x{k0}") }); novo.insert(n.clone(), u.clone()); mapa.insert(k.clone(), n); } troca(d, &mapa); d["midia"] = Value::Object(novo) }
fn sem(v: &Value, ks: &[&str]) -> Value { let mut v = v.clone(); if let Some(o) = v.as_object_mut() { for k in ks { o.remove(*k); } } v }
const FORA: [&str; 5] = ["slides", "layouts", "mestre", "mestres", "midia"];

fn pagina(a: &Value, z: &Value) -> Value { let ob = |v: &Value| -> HashMap<String, Value> { lista(&v["objs"]).iter().map(|o| (t(o, "id").to_string(), o.clone())).collect() }; let lidos = ob(a); let ids = |v: &Value| lista(&v["objs"]).iter().map(|o| o["id"].clone()).collect::<Vec<_>>(); let (sa, sz) = (sem(a, &["objs"]), sem(z, &["objs"])); let mut q = json!({"h":hv(&sa),"p":dif(&sa, &sz)}); let (ia, iz) = (ids(a), ids(z)); if ia != iz { q["de"] = json!(ia); q["ids"] = json!(iz) } let mut m = Map::new(); for o in lista(&z["objs"]) { let id = t(o, "id"); match lidos.get(id) { Some(l) => { let d = dif(l, o); if !d.is_null() { m.insert(id.into(), json!({"h":hv(l),"p":d})); } } None => { m.insert(id.into(), json!({"o":o})); } } } if !m.is_empty() { q["objs"] = json!(m) } q }
fn poe_pagina(v: &mut Value, q: &Value) { if q.is_null() { return } let igual = hv(&sem(v, &["objs"])) == t(q, "h"); let mut objs = v["objs"].take(); aplica(v, &q["p"], !igual); if let Some(a) = objs.as_array_mut() { let ids: Vec<Value> = a.iter().map(|o| o["id"].clone()).collect(); for o in a.iter_mut() { let x = &q["objs"][t(o, "id")]; if x["p"].is_object() { let novo = hv(o) != t(x, "h"); aplica(o, &x["p"], novo) } } if q["de"].is_array() && json!(ids) == q["de"] { let m: HashMap<String, Value> = a.iter().map(|o| (t(o, "id").to_string(), o.clone())).collect(); *a = lista(&q["ids"]).iter().filter_map(|i| { let i = i.as_str()?; m.get(i).cloned().or_else(|| q["objs"][i].get("o").cloned()) }).collect() } } v["objs"] = objs }

/// Conteúdo do customXml, ou None se o .pptx já guarda tudo.
pub fn faz(doc: &Value, lido: &Value) -> Option<String> {
    let mut nomes = HashMap::new(); for (k, u) in doc["midia"].as_object().into_iter().flatten() { nomes.insert(hash(u.as_str().unwrap_or("")), k.clone()); } let mut l = lido.clone(); renomeia(&mut l, &nomes); let fora = |a: &Value| sem(a, &FORA); let (da, dz) = (fora(&l), fora(doc)); let mut x = json!({"v":1,"h":hv(&da),"p":dif(&da, &dz)}); let tem: Vec<&String> = l["midia"].as_object().map(|m| m.keys().collect()).unwrap_or_default(); let mut usadas = String::new(); 
    x["mestre"] = pagina(&l["mestre"], &doc["mestre"]); for k in ["mestres", "layouts", "slides"] { let (a, z) = (lista(&l[k]), lista(&doc[k])); x[k] = json!(z.iter().enumerate().map(|(i, s)| pagina(a.get(i).unwrap_or(&Value::Null), s)).collect::<Vec<_>>()) } usadas += &x.to_string();
    // Mídia que só os extras usam vai inteira; das outras só o nome.
    let mut falta = Map::new(); for (k, u) in doc["midia"].as_object().into_iter().flatten() { if !tem.contains(&k) && usadas.contains(&format!("\"m:{k}\"")) { falta.insert(k.clone(), u.clone()); } } nomes.retain(|_, n| tem.contains(&&*n)); x["nomes"] = json!(nomes); if !falta.is_empty() { x["midia"] = json!(falta) }
    Some(format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<so:extra xmlns:so=\"urn:superoffice:slides\">{}</so:extra>", crate::comum::para_b64(x.to_string().as_bytes())))
}
/// Devolve ao modelo lido o que o formato não guardou.
pub fn poe(d: &mut Value, xml: &str) {
    let Some(b) = xml.split_once("<so:extra").and_then(|x| x.1.split_once('>')).and_then(|x| x.1.split_once("</so:extra>")).and_then(|x| crate::comum::de_b64(x.0.trim()).ok()) else { return }; let Ok(x) = serde_json::from_slice::<Value>(&b) else { return }; let nomes: HashMap<String, String> = x["nomes"].as_object().map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string())).collect()).unwrap_or_default(); renomeia(d, &nomes); if let Some(m) = x["midia"].as_object() { for (k, u) in m { d["midia"][k] = u.clone() } }
    poe_pagina(&mut d["mestre"], &x["mestre"]); for k in ["mestres", "layouts", "slides"] { let v = lista(&x[k]); if let Some(a) = d[k].as_array_mut() { let mesmo = a.len() == v.len(); for (i, s) in a.iter_mut().enumerate() {
        // Slides tirados ou somados por outro programa: vale o que tiver mais objetos iguais.
        let q = if mesmo { v.get(i) } else { let hs: Vec<(String, String)> = lista(&s["objs"]).iter().map(|o| (t(o, "id").to_string(), hv(o))).collect(); v.iter().map(|q| (hs.iter().filter(|(i, h)| t(&q["objs"][i], "h") == h).count(), q)).filter(|x| x.0 > 0).max_by_key(|x| x.0).map(|x| x.1) }; if let Some(q) = q { poe_pagina(s, q) } } } } let mut fora = Map::new(); for k in FORA { if let Some(v) = d.as_object_mut().and_then(|o| o.remove(k)) { fora.insert(k.into(), v); } } let igual = hv(d) == t(&x, "h"); aplica(d, &x["p"], !igual); for (k, v) in fora { d[k] = v }
}
