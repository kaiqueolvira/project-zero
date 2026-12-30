//! Tema do documento: cores, fontes e efeitos, conjuntos de estilos e espaçamento geral.
use super::desenho; use crate::{cena::desenho as cd, comum::{b, cor6, lista, n, t}};
use anyhow::{bail, Result}; use serde_json::{json, Map, Value};

type Rgb = [i32; 3];
fn rgb(c: &str) -> Option<Rgb> { let c = cor6(c)?; let p = |i: usize| i32::from_str_radix(&c[i..i + 2], 16).ok(); Some([p(0)?, p(2)?, p(4)?]) }
fn hex(c: Rgb) -> String { format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2]) }
fn mod_lum(c: &str, m: f64, o: f64) -> Rgb { let t = json!({"cores":{}}); rgb(&cd::resolve_cor(&t, &format!("{c},lumMod={},lumOff={}", m * 100., o * 100.)).0).unwrap_or([0; 3]) }
/// Uma cor do tema e as variantes que o Word deriva dela (tons claros em RGB, escuros pela luz).
fn variantes(c: &str) -> Vec<Rgb> {
    let Some(q) = rgb(c) else { return vec![] }; let tint = |k: f64| q.map(|v| (v as f64 * k + 255. * (1. - k)) as i32); let mut v = vec![q]; v.extend([0.1, 0.2, 0.4, 0.6].map(tint)); for (m, o) in [(0.2, 0.8), (0.4, 0.6), (0.6, 0.4), (191. / 255., 0.), (127. / 255., 0.)] { v.push(mod_lum(c, m, o)) } v
}
const CHAVES: [&str; 10] = ["ac1", "ac2", "ac3", "ac4", "ac5", "ac6", "dk2", "lt2", "hl", "fhl"];
/// Tabela de troca de cores entre dois temas.
pub fn mapa(velho: &Value, novo: &Value) -> Vec<(Rgb, String)> {
    let mut o = vec![]; for k in CHAVES { let (a, z) = (t(&velho["cores"], k), t(&novo["cores"], k)); if a.eq_ignore_ascii_case(z) { continue } o.extend(variantes(a).into_iter().zip(variantes(z)).map(|(a, z)| (a, hex(z)))) } o
}
fn troca(c: &str, mp: &[(Rgb, String)]) -> Option<String> { let q = rgb(c)?; if q == [0; 3] || q == [255; 3] { return None } mp.iter().map(|(a, z)| ((0..3).map(|i| (a[i] - q[i]).abs()).max().unwrap_or(99), z)).filter(|x| x.0 <= 2).min_by_key(|x| x.0).map(|x| x.1.clone()) }
/// Troca cores e fontes em todo o modelo. Desenhos guardam referência ao tema e mudam sozinhos.
fn anda(v: &mut Value, mp: &[(Rgb, String)], fs: &[(String, String)], chave: &str) {
    match v { Value::String(s) => if s.len() == 7 && s.starts_with('#') { if let Some(n) = troca(s, mp) { *s = n } } else if matches!(chave, "f" | "fonte") { if let Some(x) = fs.iter().find(|x| x.0.eq_ignore_ascii_case(s)) { *s = x.1.clone() } }, Value::Array(a) => a.iter_mut().for_each(|x| anda(x, mp, fs, chave)), Value::Object(m) => for (k, x) in m.iter_mut() { if !matches!(k.as_str(), "o" | "fx" | "src" | "text" | "tema") || (k == "o" && !x["objs"].is_array()) { anda(x, mp, fs, k) } }, _ => {} }
}
pub const EFEITOS: &[(&str, &str)] = &[("nenhum", "Sem efeito"), ("sutil", "Sutil"), ("sombra", "Sombra projetada"), ("brilho", "Brilho suave"), ("reflexo", "Reflexo"), ("relevo", "Relevo")];
/// O que o efeito põe numa forma que segue o tema.
fn efeito(id: &str) -> Map<String, Value> {
    let v = match id { "sutil" => json!({"sombra":{"c":"#000000","a":0.25,"b":3,"d":1.5,"ang":90}}), "sombra" => json!({"sombra":{"c":"#000000","a":0.5,"b":6,"d":4,"ang":45}}), "brilho" => json!({"brilho":{"c":"@ac1","a":0.4,"r":8}}), "reflexo" => json!({"reflexo":40}), "relevo" => json!({"chanfro":{"t":"circle","l":6}}), _ => json!({}) }; v.as_object().cloned().unwrap_or_default()
}
fn poe_efeito(v: &mut Value, id: &str) { match v { Value::Object(m) => { if m.get("segue").is_some_and(|x| x == true) { for k in ["sombra", "brilho", "reflexo", "chanfro"] { m.remove(k); } m.extend(efeito(id)); } m.values_mut().for_each(|x| poe_efeito(x, id)) } Value::Array(a) => a.iter_mut().for_each(|x| poe_efeito(x, id)), _ => {} } }

fn confere(tm: &Value) -> Result<()> { if let Some(c) = tm["cores"].as_object() { for (k, v) in c { if v.as_str().and_then(cor6).is_none() { bail!("cor do tema inválida em {k}") } } } for k in ["t", "c"] { if let Some(f) = tm["fontes"][k].as_str() { if f.trim().is_empty() || f.len() > 80 || f.contains(['"', '<', ';']) { bail!("nome de fonte inválido") } } } Ok(()) }
/// Aplica o tema: `novo` pode trazer só cores, só fontes ou só efeito.
pub fn aplica(m: &mut Value, novo: &Value) -> Result<()> {
    confere(novo)?; let velho = desenho::tema(m); let mut nv = velho.clone(); for k in ["id", "nome", "efeito"] { if !novo[k].is_null() { nv[k] = novo[k].clone() } } for g in ["cores", "fontes"] { for (k, v) in novo[g].as_object().into_iter().flatten() { nv[g][k] = v.clone() } } if let Some(e) = novo["efeito"].as_str() { if !EFEITOS.iter().any(|x| x.0 == e) { bail!("efeito desconhecido: {e}") } }
    let mp = mapa(&velho, &nv); let (vt, vc, nt, nc) = (t(&velho["fontes"], "t").to_owned(), t(&velho["fontes"], "c").to_owned(), t(&nv["fontes"], "t").to_owned(), t(&nv["fontes"], "c").to_owned()); let mut fs = vec![(vc.clone(), nc.clone())]; if !vt.eq_ignore_ascii_case(&vc) { fs.push((vt.clone(), nt.clone())) }
    // Nos estilos de título a fonte é a de títulos, mesmo quando as duas eram iguais.
    if let Some(es) = m["attrs"]["estilos"].as_object_mut() { for (id, e) in es.iter_mut() { let tit = n(e, "niv").is_some_and(|v| v > 0.) || id == "Titulo"; if let Some(f) = e["c"]["fonte"].as_str().map(str::to_owned) { if tit && f.eq_ignore_ascii_case(&vt) { e["c"]["fonte"] = json!(nt) } else if f.eq_ignore_ascii_case(&vc) { e["c"]["fonte"] = json!(nc) } } anda(e, &mp, &[], "") } }
    for k in ["cab", "rod", "marca", "corPagina", "bordaPagina"] { anda(&mut m["attrs"][k], &mp, &fs, k) } anda(&mut m["content"], &mp, &fs, ""); if novo["efeito"].is_string() { let e = t(&nv, "efeito").to_owned(); poe_efeito(&mut m["content"], &e) }
    if !m["attrs"]["conf"].is_object() { m["attrs"]["conf"] = json!({}) } m["attrs"]["conf"]["tema"] = nv; Ok(())
}
/// Tema por nome ou id da lista.
pub fn por_nome(q: &str) -> Option<Value> { let q = q.trim().to_lowercase(); lista(&cd::temas()).iter().find(|x| t(x, "id") == q || t(x, "nome").to_lowercase() == q).cloned() }

pub const CONJUNTOS: &[(&str, &str)] = &[("padrao", "Padrão"), ("elegante", "Básico elegante"), ("simples", "Básico simples"), ("numerado", "Básico numerado"), ("casual", "Casual"), ("centralizado", "Centralizado"), ("linhas", "Linhas distintas"), ("sombreado", "Sombreado"), ("minimalista", "Minimalista"), ("pb", "Preto e branco"), ("acad", "Acadêmico"), ("classico", "Clássico 2003")];
/// Muda título, subtítulo, títulos 1 a 9 e corpo, sem tocar no texto.
pub fn conjunto(m: &mut Value, id: &str) -> Result<()> {
    if !CONJUNTOS.iter().any(|x| x.0 == id) { bail!("conjunto de estilos desconhecido: {id}") } let tm = desenho::tema(m); let v = |k: &str, md: f64| hex(mod_lum(t(&tm["cores"], k), md, 0.)); let base = |k: &str| hex(rgb(t(&tm["cores"], k)).unwrap_or([0; 3])); let claro = hex(variantes(t(&tm["cores"], "ac1"))[2]); let (ft, fc) = (t(&tm["fontes"], "t").to_owned(), t(&tm["fontes"], "c").to_owned());
    let bl = |c: &str, l: f64| json!({"e":"single","l":l,"c":c}); let escuro = v("ac1", 191. / 255.); let mais = v("ac1", 127. / 255.); let ac = base("ac1");
    // (fonte, tamanhos dos níveis 1 a 4, cor, negrito, extra de caractere, extra de parágrafo) e corpo (depois, linha)
    let (f, zs, cor, neg, ec, ep, corpo, tit): (&str, [f64; 4], &str, bool, Value, Value, (f64, f64), Value) = match id {
        "padrao" => (&ft, [16., 13., 12., 11.], &escuro, false, json!({}), json!({}), (8., 1.08), json!({"c":{"tam":28,"esp":-0.5}})), "elegante" => (&ft, [18., 14., 12., 11.], &ac, false, json!({}), json!({"antes":18}), (8., 1.15), json!({"c":{"tam":32,"cor":escuro},"p":{"bordas":{"baixo":bl(&ac, 1.)}}})),
        "simples" => (&fc, [14., 13., 12., 11.], "#000000", true, json!({}), json!({}), (8., 1.08), json!({"c":{"tam":26,"neg":true}})), "numerado" => (&ft, [16., 13., 12., 11.], &escuro, true, json!({}), json!({}), (8., 1.08), json!({"c":{"tam":28}})), "casual" => (&fc, [15., 13., 12., 11.], &ac, true, json!({"ita":true}), json!({}), (10., 1.2), json!({"c":{"tam":30,"neg":true,"cor":ac}})),
        "centralizado" => (&ft, [16., 14., 12., 11.], &escuro, false, json!({"versal":true}), json!({"alin":"centro"}), (8., 1.15), json!({"c":{"tam":30,"versal":true},"p":{"alin":"centro"}})), "linhas" => (&ft, [16., 13., 12., 11.], &escuro, false, json!({}), json!({"bordas":{"baixo":bl(&ac, 0.75)}}), (8., 1.08), json!({"c":{"tam":30},"p":{"bordas":{"cima":bl(&ac, 1.5),"baixo":bl(&ac, 1.5)}}})),
        "sombreado" => (&ft, [15., 13., 12., 11.], &mais, true, json!({}), json!({"fundo":claro}), (8., 1.15), json!({"c":{"tam":30,"cor":"#FFFFFF"},"p":{"fundo":ac}})), "minimalista" => (&fc, [13., 12., 11., 11.], "#404040", true, json!({"esp":0.5}), json!({"antes":14}), (6., 1.15), json!({"c":{"tam":22,"esp":1}})), "pb" => (&ft, [16., 13., 12., 11.], "#000000", true, json!({}), json!({}), (8., 1.08), json!({"c":{"tam":28,"cor":"#000000"}})),
        "acad" => (&fc, [12., 12., 12., 12.], "#000000", true, json!({}), json!({"antes":18,"depois":18}), (0., 1.5), json!({"c":{"tam":14,"neg":true},"p":{"alin":"centro"}})), _ => (&ft, [16., 14., 13., 12.], "#000000", true, json!({}), json!({"antes":12,"depois":3}), (0., 1.), json!({"c":{"tam":16,"neg":true},"p":{"alin":"centro"}})) };
    let Some(es) = m["attrs"]["estilos"].as_object_mut() else { bail!("documento sem estilos") }; let limpa = |e: &mut Value| { for k in ["versal", "ita", "esp", "neg", "maiusc"] { if let Some(c) = e["c"].as_object_mut() { c.remove(k); } } for k in ["bordas", "borda", "fundo", "alin"] { if let Some(p) = e["p"].as_object_mut() { p.remove(k); } } };
    for i in 1..=9usize { let Some(e) = es.get_mut(&format!("Titulo{i}")) else { continue }; if !e["p"].is_object() { e["p"] = json!({}) } limpa(e); e["c"]["fonte"] = json!(f); e["c"]["tam"] = json!(zs[(i - 1).min(3)]); e["c"]["cor"] = json!(cor); if neg { e["c"]["neg"] = json!(true) } e["p"]["antes"] = json!([12., 10., 8., 6.][(i - 1).min(3)]); e["p"]["depois"] = json!(4); for (k, x) in ec.as_object().into_iter().flatten() { e["c"][k] = x.clone() } for (k, x) in ep.as_object().into_iter().flatten() { e["p"][k] = x.clone() } }
    if let Some(e) = es.get_mut("Titulo") { if !e["p"].is_object() { e["p"] = json!({}) } limpa(e); if let Some(c) = e["c"].as_object_mut() { c.remove("cor"); } e["c"]["fonte"] = json!(f); for g in ["c", "p"] { for (k, x) in tit[g].as_object().into_iter().flatten() { e[g][k] = x.clone() } } }
    if let Some(e) = es.get_mut("Normal") { e["p"]["depois"] = json!(corpo.0); e["p"]["linha"] = json!(corpo.1); if id == "acad" { e["p"]["alin"] = json!("just"); e["c"]["tam"] = json!(12) } } m["attrs"]["conf"]["conjunto"] = json!(id); Ok(())
}
pub const ESPACOS: &[(&str, &str, f64, f64, f64)] = &[("nenhum", "Sem espaço entre parágrafos", 0., 0., 1.), ("compacto", "Compacto", 0., 4., 1.), ("estreito", "Estreito", 0., 6., 1.15), ("aberto", "Aberto", 0., 10., 1.15), ("folgado", "Folgado", 0., 6., 1.5), ("duplo", "Duplo", 0., 8., 2.)];
pub fn espacos(m: &mut Value, q: &Value) -> Result<()> {
    let (a, d, l) = if let Some(s) = q.as_str() { let Some(x) = ESPACOS.iter().find(|x| x.0 == s) else { bail!("espaçamento desconhecido: {s}") }; (x.2, x.3, x.4) } else { (n(q, "antes").unwrap_or(0.), n(q, "depois").unwrap_or(8.), n(q, "linha").unwrap_or(1.08)) }; if !(0. ..=1584.).contains(&a) || !(0. ..=1584.).contains(&d) || !(0.06..=132.).contains(&l) { bail!("espaçamento fora do limite") }
    let e = &mut m["attrs"]["estilos"]["Normal"]; if !e["p"].is_object() { e["p"] = json!({}) } e["p"]["antes"] = json!(a); e["p"]["depois"] = json!(d); e["p"]["linha"] = json!(l); Ok(())
}
/// Aplica o que vier: `tema` (nome, id ou objeto), `cores`, `fontes`, `efeito`, `conjunto`, `espacos`.
pub fn design(m: &mut Value, a: &Value) -> Result<Value> {
    let mut fez = false; if let Some(q) = a["tema"].as_str() { let Some(x) = por_nome(q) else { bail!("tema não encontrado: {q}") }; aplica(m, &x)?; fez = true } else if a["tema"].is_object() { aplica(m, &a["tema"])?; fez = true }
    let mut p = json!({}); for k in ["cores", "fontes", "efeito"] { if !a[k].is_null() { p[k] = a[k].clone() } } if let Some(q) = a["cores"].as_str() { let Some(x) = por_nome(q) else { bail!("cores não encontradas: {q}") }; p["cores"] = x["cores"].clone() } if let Some(q) = a["fontes"].as_str() { let Some(x) = por_nome(q) else { bail!("fontes não encontradas: {q}") }; p["fontes"] = x["fontes"].clone() } if p.as_object().is_some_and(|o| !o.is_empty()) { aplica(m, &p)?; fez = true }
    if let Some(c) = a["conjunto"].as_str() { conjunto(m, c)?; fez = true } if !a["espacos"].is_null() { espacos(m, &a["espacos"])?; fez = true } if !fez { bail!("informe tema, cores, fontes, efeito, conjunto ou espacos") } Ok(json!({"tema":m["attrs"]["conf"]["tema"]["nome"],"conjunto":m["attrs"]["conf"]["conjunto"]}))
}
/// Pacote .thmx com o tema.
pub fn thmx(tm: &Value) -> Result<Vec<u8>> {
    confere(tm)?; let cab = crate::comum::CAB; let rel = |tp: &str, alvo: &str| format!("{cab}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/{tp}\" Target=\"{alvo}\"/></Relationships>");
    crate::comum::fechar_zip(&[("[Content_Types].xml".to_owned(), format!("{cab}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/theme/theme/themeManager.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.themeManager+xml\"/><Override PartName=\"/theme/theme/theme1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.theme+xml\"/></Types>").into_bytes()), ("_rels/.rels".to_owned(), rel("officeDocument", "theme/theme/themeManager.xml").into_bytes()), ("theme/theme/themeManager.xml".to_owned(), format!("{cab}<a:themeManager xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\"/>").into_bytes()), ("theme/theme/_rels/themeManager.xml.rels".to_owned(), rel("theme", "theme1.xml").into_bytes()), ("theme/theme/theme1.xml".to_owned(), xml_tema(tm).into_bytes())])
}
/// theme1.xml, com o efeito escolhido na lista de estilos de efeito.
pub fn xml_tema(tm: &Value) -> String {
    let x = crate::slides::grava::tema_x(tm); let e = match t(tm, "efeito") { "sutil" => "<a:outerShdw blurRad=\"38100\" dist=\"19050\" dir=\"5400000\"><a:srgbClr val=\"000000\"><a:alpha val=\"25000\"/></a:srgbClr></a:outerShdw>", "sombra" => "<a:outerShdw blurRad=\"76200\" dist=\"50800\" dir=\"2700000\"><a:srgbClr val=\"000000\"><a:alpha val=\"50000\"/></a:srgbClr></a:outerShdw>", "brilho" => "<a:glow rad=\"101600\"><a:schemeClr val=\"phClr\"><a:alpha val=\"40000\"/></a:schemeClr></a:glow>", "reflexo" => "<a:reflection stA=\"50000\" endPos=\"40000\" dir=\"5400000\" sy=\"-100000\" algn=\"bl\" rotWithShape=\"0\"/>", _ => "" };
    if e.is_empty() { x } else { let v = "<a:effectStyle><a:effectLst/></a:effectStyle>"; match x.rfind(v) { Some(i) => format!("{}<a:effectStyle><a:effectLst>{e}</a:effectLst></a:effectStyle>{}", &x[..i], &x[i + v.len()..]), None => x } }
}
pub fn listas() -> Value { let p = |v: &[(&str, &str)]| v.iter().map(|x| json!({"id":x.0,"nome":x.1})).collect::<Vec<_>>(); json!({"temas":cd::temas(),"conjuntos":p(CONJUNTOS),"efeitos":p(EFEITOS),"espacos":ESPACOS.iter().map(|x| json!({"id":x.0,"nome":x.1})).collect::<Vec<_>>(),"artes":super::folha::ARTES.iter().map(|x| json!({"id":x.0,"nome":x.1,"d":x.2})).collect::<Vec<_>>(),"linhas":super::folha::LINHAS}) }
#[cfg(test)]
mod testes { use super::*;
    #[test] fn azul_do_word_vira_a_cor_nova() { let ts = cd::temas(); let mp = mapa(&ts[0], &ts[1]); assert!(troca("#2F5496", &mp).is_some()); assert!(troca("#4472C4", &mp).is_some_and(|c| c == t(&ts[1]["cores"], "ac1"))); assert!(troca("#D9E2F3", &mp).is_some()); assert!(troca("#000000", &mp).is_none()); assert!(troca("#123456", &mp).is_none()); }
    #[test] fn ida_e_volta_do_tema() { let mut m = super::super::estilos::doc_vazio(); let antes = m["attrs"]["estilos"].clone(); aplica(&mut m, &cd::temas()[1]).unwrap(); assert_ne!(m["attrs"]["estilos"], antes); assert_eq!(m["attrs"]["estilos"]["Normal"]["c"]["fonte"], "Segoe UI"); aplica(&mut m, &cd::temas()[0]).unwrap(); assert_eq!(m["attrs"]["estilos"]["Titulo1"]["c"]["cor"], "#2F5496"); let _ = b(&m, "x"); }
}
