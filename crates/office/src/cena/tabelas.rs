//! Estilos de tabela da galeria: aparência de cada parte (tabela, faixa, cabeçalho, total, colunas das pontas).
use crate::comum::{b, t};
use serde_json::{json, Value};
use std::{fmt::Write, sync::OnceLock};

/// A = cor de destaque, B = segunda cor (Escuro 2). f fundo, c cor do texto, n negrito; bordas: e em volta, h entre linhas, v entre colunas, t r b l.
const FAMS: &str = r##"[
{"id":"tem1","nome":"Com tema 1","t":{"c":"@tx1","e":["A",1],"h":["A",1],"v":["A",1]},"fx":{"f":"A,a=40"},"cab":{"f":"A","c":"@bg1","n":1},"tot":{"n":1,"t":["A",1.5]},"pri":{"n":1,"r":["A",1]},"ult":{"n":1,"l":["A",1]}},
{"id":"tem2","nome":"Com tema 2","t":{"f":"A","c":"@bg1","e":["A,tint=50",0.75]},"fx":{"f":"A,tint=80"},"cab":{"n":1,"b":["@bg1",1.5]},"tot":{"n":1,"t":["@bg1",1.5]},"pri":{"n":1,"r":["@bg1",1.5]},"ult":{"n":1,"l":["@bg1",1.5]}},
{"id":"cl1","nome":"Claro 1","t":{"c":"@tx1","t":["A",1],"b":["A",1]},"fx":{"f":"A,a=20"},"cab":{"n":1,"b":["A",1]},"tot":{"n":1,"t":["A",1]},"pri":{"n":1},"ult":{"n":1}},
{"id":"cl2","nome":"Claro 2","t":{"c":"@tx1","e":["A",1]},"fx":{"t":["A",1],"b":["A",1]},"cab":{"f":"A","c":"@bg1","n":1},"tot":{"n":1,"t":["A",4]},"pri":{"n":1},"ult":{"n":1}},
{"id":"cl3","nome":"Claro 3","t":{"c":"@tx1","e":["A",1],"h":["A",1],"v":["A",1]},"fx":{"f":"A,a=20"},"cab":{"c":"A","n":1,"b":["A",2]},"tot":{"n":1,"t":["A",4]},"pri":{"n":1},"ult":{"n":1}},
{"id":"md1","nome":"Médio 1","t":{"f":"@bg1","c":"@tx1","e":["A",1],"h":["A",1]},"fx":{"f":"A,tint=20"},"cab":{"f":"A","c":"@bg1","n":1},"tot":{"f":"@bg1","n":1,"t":["A",4]},"pri":{"n":1},"ult":{"n":1}},
{"id":"md3","nome":"Médio 3","t":{"f":"@bg1","c":"@tx1","t":["@tx1",2],"b":["@tx1",2]},"fx":{"f":"@tx1,tint=20"},"cab":{"f":"A","c":"@bg1","n":1,"b":["@tx1",2]},"tot":{"f":"@bg1","n":1,"t":["@tx1",4]},"pri":{"f":"A","c":"@bg1","n":1},"ult":{"f":"A","c":"@bg1","n":1}},
{"id":"md4","nome":"Médio 4","t":{"f":"A,tint=20","c":"@tx1","e":["A",1],"h":["A",1],"v":["A",1]},"fx":{"f":"A,tint=40"},"cab":{"f":"A,tint=20","c":"A","n":1},"tot":{"f":"A,tint=20","n":1,"t":["A",2]},"pri":{"n":1},"ult":{"n":1}},
{"id":"es1","nome":"Escuro 1","t":{"f":"A","c":"@bg1"},"fx":{"f":"A,shade=60"},"cab":{"f":"@tx1","n":1,"b":["@bg1",2]},"tot":{"f":"A,shade=40","n":1,"t":["@bg1",2]},"pri":{"f":"A,shade=60","n":1,"r":["@bg1",2]},"ult":{"f":"A,shade=60","n":1,"l":["@bg1",2]}},
{"id":"es2","nome":"Escuro 2","t":{"f":"A,tint=20","c":"@tx1"},"fx":{"f":"A,tint=40"},"cab":{"f":"B","c":"@bg1","n":1},"tot":{"f":"A,tint=20","n":1,"t":["@tx1",4]},"pri":{"n":1},"ult":{"n":1}}
]"##;
fn fams() -> &'static Vec<Value> { static F: OnceLock<Vec<Value>> = OnceLock::new(); F.get_or_init(|| serde_json::from_str(FAMS).expect("tabela interna de estilos")) }
fn fam(id: &str) -> Option<&'static Value> { fams().iter().find(|f| f["id"] == id) }
fn segunda(c: &str) -> &'static str { match c { "@ac1" => "@ac2", "@ac3" => "@ac4", "@ac5" => "@ac6", _ => "@tx1" } }
fn cor(c: &str, ac: &str) -> String { match c.as_bytes().first() { Some(b'A') => format!("{ac}{}", &c[1..]), Some(b'B') => format!("{}{}", segunda(ac), &c[1..]), _ => c.into() } }
/// Cores de cada família na galeria.
fn cores(id: &str) -> &'static [&'static str] { match id { "tem1" | "tem2" => &["@ac1", "@ac2", "@ac3", "@ac4", "@ac5", "@ac6"], "es2" => &["@tx1", "@ac1", "@ac3", "@ac5"], _ => &["@tx1", "@ac1", "@ac2", "@ac3", "@ac4", "@ac5", "@ac6"] } }
/// Aparência de uma célula, ou nada quando o estilo não é desta lista.
pub fn cel(e: &Value, l: usize, c: usize, nl: usize, nc: usize) -> Option<Value> {
    let f = fam(t(e, "id"))?; let ac = e["cor"].as_str().unwrap_or("@ac1"); let com = e["cab"] != false; let cab = com && l == 0; let tot = b(e, "tot") && l + 1 == nl; let mut o = json!({"b":{},"neg":false});
    let risco = |v: &Value| json!({"c":cor(v[0].as_str().unwrap_or("A"), ac),"l":v[1]});
    // (parte, primeira e última linha, primeira e última coluna da região)
    let mut poe = |p: &Value, l0: usize, l1: usize, c0: usize, c1: usize| { if let Some(x) = p["f"].as_str() { o["fundo"] = json!(cor(x, ac)) } if let Some(x) = p["c"].as_str() { o["cor"] = json!(cor(x, ac)) } if p["n"] == 1 { o["neg"] = json!(true) }
        for (k, na, fora) in [("t", l == l0, "h"), ("b", l == l1, "h"), ("l", c == c0, "v"), ("r", c == c1, "v")] { let v = if na { if p[k].is_null() { &p["e"] } else { &p[k] } } else { &p[fora] }; if !v.is_null() { o["b"][k] = risco(v) } } };
    poe(&f["t"], 0, nl - 1, 0, nc - 1);
    let par = (l + !com as usize) % 2 == 1; if e["faixas"] != false && par && !cab && !tot { poe(&f["fx"], l, l, 0, nc - 1) } else if b(e, "faixasCol") && c.is_multiple_of(2) && !cab && !tot { poe(&f["fx"], com as usize, nl - 1, c, c) }
    if b(e, "ult") && c + 1 == nc { poe(&f["ult"], 0, nl - 1, c, c) } if b(e, "prim") && c == 0 { poe(&f["pri"], 0, nl - 1, 0, 0) } if tot { poe(&f["tot"], l, l, 0, nc - 1) } if cab { poe(&f["cab"], 0, 0, 0, nc - 1) } Some(o)
}
/// Identificador da nossa definição no arquivo.
pub fn guid(id: &str, c: &str) -> Option<String> { let i = fams().iter().position(|f| f["id"] == id)?; let j = ["@tx1", "@ac1", "@ac2", "@ac3", "@ac4", "@ac5", "@ac6"].iter().position(|x| *x == c)?; Some(format!("{{534F5442-{:04X}-4000-8000-{:012X}}}", i + 1, j + 1)) }
pub fn de_guid(g: &str) -> Option<(&'static str, &'static str)> { let g = g.trim_matches(|c| c == '{' || c == '}'); for f in fams() { let id = f["id"].as_str()?; for c in ["@tx1", "@ac1", "@ac2", "@ac3", "@ac4", "@ac5", "@ac6"] { if guid(id, c).is_some_and(|x| x[1..37].eq_ignore_ascii_case(g)) { return Some((id, c)) } } } None }
/// Definição do estilo para tableStyles.xml. `cx` transforma a cor do modelo em XML.
pub fn xml(id: &str, ac: &str, cx: &dyn Fn(&str) -> String) -> Option<String> {
    let f = fam(id)?; let g = guid(id, ac)?; let mut s = format!("<a:tblStyle styleId=\"{g}\" styleName=\"{} - {}\">", t(f, "nome"), ac.trim_start_matches('@'));
    let risco = |k: &str, v: &Value| if v.is_null() { String::new() } else { let l = v[1].as_f64().unwrap_or(1.); format!("<a:{k}><a:ln w=\"{}\" cmpd=\"{}\"><a:solidFill>{}</a:solidFill></a:ln></a:{k}>", (l * 12700.) as i64, if l >= 4. { "dbl" } else { "sng" }, cx(&cor(v[0].as_str().unwrap_or("A"), ac))) };
    for (tag, k) in [("wholeTbl", "t"), ("band1H", "fx"), ("band1V", "fx"), ("lastCol", "ult"), ("firstCol", "pri"), ("lastRow", "tot"), ("firstRow", "cab")] { let p = &f[k]; let lado = |k: &str| if p[k].is_null() { &p["e"] } else { &p[k] };
        write!(s, "<a:{tag}><a:tcTxStyle{}>{}</a:tcTxStyle><a:tcStyle><a:tcBdr>{}{}{}{}{}{}</a:tcBdr>{}</a:tcStyle></a:{tag}>", if p["n"] == 1 { " b=\"on\"" } else { "" }, p["c"].as_str().map(|c| format!("<a:fontRef idx=\"minor\"/>{}", cx(&cor(c, ac)))).unwrap_or_default(), risco("left", lado("l")), risco("right", lado("r")), risco("top", lado("t")), risco("bottom", lado("b")), risco("insideH", &p["h"]), risco("insideV", &p["v"]), p["f"].as_str().map(|c| format!("<a:fill><a:solidFill>{}</a:solidFill></a:fill>", cx(&cor(c, ac)))).unwrap_or_default()).ok()?; }
    s += "</a:tblStyle>"; Some(s)
}
/// Um estilo da galeria, com 5 x 5 células de amostra (cores do tema, resolvidas na tela).
fn item(id: &str, c: &str, nome: String) -> Value { let e = json!({"id":id,"cor":c,"cab":true,"faixas":true}); let m: Vec<Value> = (0..25).map(|i| { let v = super::desenho::estilo_cel(&e, i / 5, i % 5, 5, 5); json!({"f":v["fundo"],"c":v["cor"],"t":v["b"]["t"]["c"],"b":v["b"]["b"]["c"],"l":v["b"]["l"]["c"],"r":v["b"]["r"]["c"]}) }).collect(); json!({"id":id,"cor":c,"nome":nome,"m":m}) }
/// A galeria: grupos com (id, cor, nome), na ordem do PowerPoint. Os que já existiam mantêm o nome antigo no modelo.
pub fn galeria() -> Value {
    let nc = |c: &str| match c { "@tx1" => String::new(), x => format!(" – Ênfase {}", &x[3..]) }; let g = |ids: &[(&str, &str)]| -> Vec<Value> { ids.iter().flat_map(|(id, nome)| cores(id).iter().map(move |c| item(id, c, format!("{nome}{}", nc(c))))).collect() };
    let mut m = vec![item("nenhum", "@tx1", "Sem estilo, sem grade".into())]; let te = g(&[("tem1", "Com tema 1"), ("tem2", "Com tema 2")]); m.extend(te.iter().take(6).cloned()); m.push(item("grade", "@tx1", "Sem estilo, com grade".into())); m.extend(te.into_iter().skip(6));
    json!([{"nome":"Melhor opção para o documento","v":m},{"nome":"Claro","v":g(&[("cl1", "Claro 1"), ("cl2", "Claro 2"), ("cl3", "Claro 3")])},{"nome":"Médio","v":g(&[("md1", "Médio 1"), ("media", "Médio 2"), ("md3", "Médio 3"), ("md4", "Médio 4")])},{"nome":"Escuro","v":g(&[("es1", "Escuro 1"), ("es2", "Escuro 2")])}])
}
#[cfg(test)]
mod testes { use super::*;
    #[test] fn galeria_de_tabelas() {
        let g = galeria(); let v: Vec<&Value> = g.as_array().unwrap().iter().flat_map(|x| x["v"].as_array().unwrap()).collect(); assert_eq!(v.len(), 74); let mut vistos = std::collections::HashSet::new();
        for x in v { let e = json!({"id":x["id"],"cor":x["cor"],"cab":true,"faixas":true,"tot":true,"prim":true,"ult":true}); let q: Vec<Value> = (0..5).flat_map(|l| (0..4).map(move |c| (l, c))).map(|(l, c)| crate::cena::desenho::estilo_cel(&e, l, c, 5, 4)).collect(); assert!(vistos.insert(format!("{q:?}")) , "repetido: {x}"); if let Some(g) = guid(t(x, "id"), t(x, "cor")) { assert_eq!(de_guid(&g), Some((t(x, "id"), t(x, "cor"))).map(|(a, b)| (fam(a).unwrap()["id"].as_str().unwrap(), *["@tx1", "@ac1", "@ac2", "@ac3", "@ac4", "@ac5", "@ac6"].iter().find(|z| **z == b).unwrap()))); let s = xml(t(x, "id"), t(x, "cor"), &|c| format!("<a:srgbClr val=\"{}\"/>", &c[1..])).unwrap(); crate::comum::xml(&s.replace("<a:tblStyle ", "<a:tblStyle xmlns:a=\"x\" ")).unwrap(); } }
    }
}
