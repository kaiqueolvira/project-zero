//! Citações e lista de referências nos estilos mais usados. O mesmo cálculo está em `ui/texto/citas.js`.
use crate::comum::{lista, t};
use serde_json::Value;
pub const ESTILOS: &[&str] = &["abnt", "apa", "mla", "chicago", "iso690", "ieee", "vancouver", "harvard"];
pub fn estilo(doc: &Value) -> &str { doc["attrs"]["conf"]["citas"].as_str().filter(|e| ESTILOS.contains(e)).unwrap_or("abnt") }
/// Fontes na ordem em que aparecem citadas (para os estilos numéricos), depois as não citadas.
fn ordem(doc: &Value) -> Vec<String> {
    fn anda(v: &Value, o: &mut Vec<String>) { if v["type"] == "campo" && v["attrs"]["tipo"] == "cit" { let r = t(&v["attrs"], "rotulo").to_owned(); if !o.contains(&r) { o.push(r) } } for x in lista(&v["content"]) { anda(x, o) } }
    let mut o = vec![]; anda(doc, &mut o); let fs = lista(&doc["attrs"]["fontes"]); o.retain(|i| fs.iter().any(|f| t(f, "id") == i)); for f in fs { let i = t(f, "id").to_owned(); if !o.contains(&i) { o.push(i) } } o
}
fn autores(f: &Value) -> Vec<(String, String)> { t(f, "autor").split(';').map(|a| { let (s, n) = a.trim().split_once(',').unwrap_or((a.trim(), "")); (s.trim().to_owned(), n.trim().to_owned()) }).filter(|a| !a.0.is_empty()).collect() }
fn iniciais(n: &str, ponto: &str, sep: &str) -> String { n.split_whitespace().filter_map(|x| x.chars().next()).map(|c| format!("{}{ponto}", c.to_uppercase())).collect::<Vec<_>>().join(sep) }
fn junta(v: &[String], fim: &str) -> String { match v.len() { 0 => String::new(), 1 => v[0].clone(), n => format!("{}{fim}{}", v[..n - 1].join(", "), v[n - 1]) } }
fn ponto(s: String) -> String { if s.is_empty() { s } else if s.ends_with(['.', '?', '!']) { s + " " } else { s + ". " } }
fn local(f: &Value) -> String { match (t(f, "cidade"), t(f, "editora")) { ("", e) => e.into(), (c, "") => c.into(), (c, e) if t(f, "tipo") != "artigo" => format!("{c}: {e}"), (_, e) => e.into() } }
pub fn chamada(doc: &Value, id: &str) -> String {
    let Some(f) = lista(&doc["attrs"]["fontes"]).iter().find(|f| t(f, "id") == id) else { return "(fonte removida)".into() };
    let ano = if t(f, "ano").is_empty() { "s.d." } else { t(f, "ano") }; let v = autores(f); let curto = t(f, "titulo").split_whitespace().next().unwrap_or("").to_owned(); let s: Vec<String> = v.iter().map(|a| a.0.clone()).collect();
    let num = || ordem(doc).iter().position(|x| x == id).unwrap_or(0) + 1; let ate = |max: usize, e: &str, et: &str| match s.len() { 0 => curto.clone(), n if n <= max => junta(&s, e), _ => format!("{} {et}", s[0]) };
    match estilo(doc) {
        "apa" => format!("({}, {ano})", ate(2, " & ", "et al.")), "harvard" => format!("({}, {ano})", ate(3, " e ", "et al.")), "mla" => format!("({})", ate(2, " e ", "et al.")), "chicago" => format!("({} {ano})", ate(3, " e ", "et al.")),
        "iso690" => format!("({}, {ano})", ate(3, " e ", "et al.").to_uppercase().replace(" E ", " e ").replace("ET AL.", "et al.")), "ieee" => format!("[{}]", num()), "vancouver" => format!("({})", num()),
        _ => { let au = match s.len() { 0 => curto.to_uppercase(), 1..=3 => s.iter().map(|x| x.to_uppercase()).collect::<Vec<_>>().join("; "), _ => format!("{} et al.", s[0].to_uppercase()) }; format!("({au}, {ano})") }
    }
}
pub fn referencias(doc: &Value) -> Vec<String> {
    let e = estilo(doc); let fs = lista(&doc["attrs"]["fontes"]); let ord = ordem(doc);
    let faz = |f: &Value| -> String {
        let v = autores(f); let ano = if t(f, "ano").is_empty() { "s.d." } else { t(f, "ano") }; let ti = t(f, "titulo"); let lo = local(f); let url = t(f, "url"); let nome = |a: &(String, String)| if a.1.is_empty() { a.0.clone() } else { format!("{}, {}", a.0, a.1) }; let natural = |a: &(String, String)| format!("{} {}", a.1, a.0).trim().to_owned();
        let abre = |a: &(String, String), sep: &str| { let i = iniciais(&a.1, ".", " "); if i.is_empty() { a.0.clone() } else { format!("{}{sep}{i}", a.0) } }; let prim = |fim: &str| { let w: Vec<String> = v.iter().enumerate().map(|(i, a)| if i == 0 { nome(a) } else { natural(a) }).collect(); if w.len() > 1 { junta(&w, fim) } else { w.first().cloned().unwrap_or_default() } };
        let r = match e {
            "apa" => format!("{}({ano}). {}{}", { let a = junta(&v.iter().map(|a| abre(a, ", ")).collect::<Vec<_>>(), ", & "); if a.is_empty() { a } else { a + " " } }, ponto(ti.into()), ponto(t(f, "editora").into())), "harvard" => format!("{}({ano}) {}{}", { let a = junta(&v.iter().map(|a| abre(a, ", ")).collect::<Vec<_>>(), " e "); if a.is_empty() { a } else { a + " " } }, ponto(ti.into()), ponto(lo)),
            "mla" => format!("{}{}{}", ponto(prim(", e ")), ponto(ti.into()), ponto([t(f, "editora"), ano].iter().filter(|x| !x.is_empty()).copied().collect::<Vec<_>>().join(", "))), "chicago" => format!("{}{ano}{}{}{}", ponto(prim(", e ")), if ano.ends_with('.') { " " } else { ". " }, ponto(ti.into()), ponto(lo)),
            "iso690" => format!("{}{}{}", ponto(junta(&v.iter().map(|a| nome(&(a.0.to_uppercase(), a.1.clone()))).collect::<Vec<_>>(), " e ")), ponto(ti.into()), ponto(if lo.is_empty() { ano.into() } else { format!("{lo}, {ano}") })),
            "ieee" => format!("{}{}{}", { let a = junta(&v.iter().map(|a| format!("{} {}", iniciais(&a.1, ".", " "), a.0).trim().to_owned()).collect::<Vec<_>>(), " e "); if a.is_empty() { a } else { a + ", " } }, ponto(ti.into()), ponto(if lo.is_empty() { ano.into() } else { format!("{lo}, {ano}") })), "vancouver" => format!("{}{}{}", ponto(v.iter().map(|a| format!("{} {}", a.0, iniciais(&a.1, "", "")).trim().to_owned()).collect::<Vec<_>>().join(", ")), ponto(ti.into()), ponto(if lo.is_empty() { ano.into() } else { format!("{lo}; {ano}") })),
            _ => { let au = v.iter().map(|a| nome(&(a.0.to_uppercase(), a.1.clone()))).collect::<Vec<_>>().join("; "); let c = if t(f, "tipo") == "site" { String::new() } else { lo }; format!("{}{}{}", ponto(au), ponto(ti.into()), ponto(if c.is_empty() { ano.into() } else { format!("{c}, {ano}") })) }
        };
        let r = r.trim_end().to_owned(); if url.is_empty() { r } else { match e { "abnt" | "iso690" | "harvard" | "vancouver" => format!("{r} Disponível em: {url}."), "ieee" => format!("{r} [Online]. Disponível: {url}"), _ => format!("{r} {url}") } }
    };
    if matches!(e, "ieee" | "vancouver") { return ord.iter().filter_map(|i| fs.iter().find(|f| t(f, "id") == i)).enumerate().map(|(i, f)| if e == "ieee" { format!("[{}] {}", i + 1, faz(f)) } else { format!("{}. {}", i + 1, faz(f)) }).collect() }
    let mut v: Vec<String> = fs.iter().map(faz).collect(); v.sort_by_key(|x| x.to_lowercase()); v
}
#[cfg(test)] mod testes { use super::*; use serde_json::json;
    fn d(e: &str) -> Value { json!({"attrs":{"conf":{"citas":e},"fontes":[{"id":"b","tipo":"livro","autor":"Silva, João Paulo; Souza, Maria","titulo":"Redes","ano":"2020","cidade":"São Paulo","editora":"Atlas"},{"id":"a","tipo":"site","autor":"Abreu, Ana","titulo":"Guia","ano":"2021","url":"https://x.org"}]},"content":[{"type":"paragraph","content":[{"type":"campo","attrs":{"tipo":"cit","rotulo":"b"}}]}]}) }
    #[test] fn estilos() { for (e, c, r) in [("abnt", "(SILVA; SOUZA, 2020)", "SILVA, João Paulo; SOUZA, Maria. Redes. São Paulo: Atlas, 2020."), ("apa", "(Silva & Souza, 2020)", "Silva, J. P., & Souza, M. (2020). Redes. Atlas."), ("mla", "(Silva e Souza)", "Silva, João Paulo, e Maria Souza. Redes. Atlas, 2020."), ("chicago", "(Silva e Souza 2020)", "Silva, João Paulo, e Maria Souza. 2020. Redes. São Paulo: Atlas."), ("ieee", "[1]", "[1] J. P. Silva e M. Souza, Redes. São Paulo: Atlas, 2020."), ("vancouver", "(1)", "1. Silva JP, Souza M. Redes. São Paulo: Atlas; 2020.")] { assert_eq!(chamada(&d(e), "b"), c); assert!(referencias(&d(e)).contains(&r.to_string()), "{e}: {:?}", referencias(&d(e))) } }
}
