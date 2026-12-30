//! Sumários, índice remissivo, índice de autoridades e notas: linhas prontas para a página e para o .docx.
use super::{docx::num_pagina, estilos::numero};
use crate::comum::{b, lista, n, t};
use serde_json::{json, Value};
/// Marcas que não aparecem na página, com o nível que ocupam na lista de títulos paginados.
pub const OCULTOS: &[(&str, usize)] = &[("xe", 98), ("ta", 97), ("tc", 0)];
pub const CATEGORIAS: &[&str] = &["Jurisprudência", "Leis", "Outras autoridades", "Regras", "Tratados", "Regulamentos", "Dispositivos constitucionais"];
/// (nível, texto) de um campo oculto; `None` para os outros.
pub fn marca(a: &Value) -> Option<(usize, String)> { let k = t(a, "tipo"); let nv = OCULTOS.iter().find(|x| x.0 == k)?.1; let r = t(a, "rotulo"); Some(match k { "tc" => ((n(a, "n").unwrap_or(1.) as usize).clamp(1, 9), r.into()), "ta" => (nv, format!("{}\u{1}{r}", (n(a, "n").unwrap_or(1.) as usize).max(1))), _ => (nv, format!("{r}\u{1}{}", t(a, "x"))) }) }
pub fn tem_tc(v: &Value) -> bool { (v["type"] == "campo" && v["attrs"]["tipo"] == "tc") || lista(&v["content"]).iter().any(tem_tc) }
/// "IV" ou "d" de volta para número.
pub fn de_letras(s: &str) -> Option<u64> { if s.is_empty() || s.len() > 9 { return None } (1..=400usize).find(|k| ["upperRoman", "lowerRoman", "upperLetter", "lowerLetter"].iter().any(|f| numero(f, *k) == s)).map(|k| k as u64) }
/// "2-1" quando a legenda leva o número do capítulo; senão só o número.
pub fn seq(a: &Value) -> String { let k = n(a, "n").unwrap_or(1.) as i64; let x = &a["x"]; let s = numero(t(x, "fmt"), k.max(0) as usize); if x["nv"].is_number() { format!("{}{}{s}", x["c"].as_str().unwrap_or("0"), x["sep"].as_str().unwrap_or("-")) } else { s } }
#[derive(Clone, Debug, PartialEq)] pub struct Ent { pub nv: usize, pub tx: String, pub pg: String, pub ir: usize, pub cab: bool }
pub fn chave(s: &str) -> String { s.to_lowercase().chars().map(|c| match c { 'á' | 'à' | 'ã' | 'â' | 'ä' => 'a', 'é' | 'ê' | 'è' | 'ë' => 'e', 'í' | 'ì' | 'î' | 'ï' => 'i', 'ó' | 'ô' | 'õ' | 'ò' | 'ö' => 'o', 'ú' | 'ü' | 'ù' | 'û' => 'u', 'ç' => 'c', 'ñ' => 'n', c => c }).collect() }
/// Junta páginas repetidas e escreve a lista.
fn paginas(doc: &Value, v: &[usize], passim: bool) -> String { let mut v = v.to_vec(); v.sort(); v.dedup(); if passim && v.len() >= 5 { return "passim".into() } v.iter().map(|p| num_pagina(doc, *p)).collect::<Vec<_>>().join(", ") }
pub fn linhas(doc: &Value, sum: &[(usize, String, usize)], a: &Value) -> Vec<Ent> {
    let e = |nv, tx: &str, pg: String, ir, cab| Ent { nv, tx: tx.into(), pg, ir, cab };
    match t(a, "tipo") {
        "figuras" => { let rot = a["rotulo"].as_str().unwrap_or("Figura"); sum.iter().filter(|i| i.0 == 99 && (rot == "*" || i.1.trim_start().starts_with(&format!("{rot} ")))).map(|i| e(1, &i.1, num_pagina(doc, i.2), i.2, false)).collect() }
        "indice" => {
            let mut v: Vec<(String, String, String, usize)> = sum.iter().filter(|i| i.0 == 98).map(|i| { let (r, x) = i.1.split_once('\u{1}').unwrap_or((&i.1, "")); let (p, s) = r.split_once(':').unwrap_or((r, "")); (p.trim().into(), s.trim().into(), x.trim().into(), i.2) }).filter(|x: &(String, String, String, usize)| !x.0.is_empty()).collect();
            v.sort_by_key(|x| (chave(&x.0), chave(&x.1))); let mut o: Vec<Ent> = vec![]; let mut letra = String::new(); let mut i = 0;
            let grupo = |v: &[(String, String, String, usize)]| { let pg: Vec<usize> = v.iter().filter(|x| x.2.is_empty()).map(|x| x.3).collect(); let ver: Vec<String> = { let mut z: Vec<String> = v.iter().filter(|x| !x.2.is_empty()).map(|x| x.2.clone()).collect(); z.dedup(); z }; let mut s = vec![paginas(doc, &pg, false)]; s.extend(ver); (s.into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(". "), pg.first().copied().unwrap_or(0)) };
            while i < v.len() { let k = chave(&v[i].0); let mut j = i; while j < v.len() && chave(&v[j].0) == k { j += 1 } let l: String = k.chars().next().map(|c| if c.is_alphabetic() { c.to_uppercase().to_string() } else { "#".into() }).unwrap_or_default(); if b(a, "letras") && l != letra { o.push(e(1, &l, String::new(), 0, true)); letra = l }
                let mut m = i; while m < j && v[m].1.is_empty() { m += 1 } let (pg, ir) = grupo(&v[i..m]); let mut pr = e(1, &v[i].0, pg, ir, false); let mut subs = vec![];
                while m < j { let ks = chave(&v[m].1); let mut q = m; while q < j && chave(&v[q].1) == ks { q += 1 } let (pg, ir) = grupo(&v[m..q]); subs.push(e(2, &v[m].1, pg, ir, false)); m = q }
                if b(a, "corrido") && !subs.is_empty() { let s = subs.iter().map(|s| if s.pg.is_empty() { s.tx.clone() } else { format!("{}, {}", s.tx, s.pg) }).collect::<Vec<_>>().join("; "); pr.pg = if pr.pg.is_empty() { s } else { format!("{}; {s}", pr.pg) }; if pr.ir == 0 { pr.ir = subs[0].ir } o.push(pr) } else { o.push(pr); o.extend(subs) } i = j }
            o
        }
        "autoridades" => { let so = n(a, "cat").unwrap_or(0.) as usize; let mut v: Vec<(usize, String, usize)> = sum.iter().filter(|i| i.0 == 97).filter_map(|i| { let (c, x) = i.1.split_once('\u{1}')?; Some((c.parse().ok()?, x.trim().to_owned(), i.2)) }).filter(|x: &(usize, String, usize)| (so == 0 || x.0 == so) && !x.1.is_empty()).collect(); v.sort_by_key(|x| (x.0, chave(&x.1), x.2));
            let mut o = vec![]; let mut c = 0; let mut i = 0; while i < v.len() { if v[i].0 != c { c = v[i].0; o.push(e(1, CATEGORIAS.get(c - 1).copied().unwrap_or("Outras"), String::new(), 0, true)) } let mut j = i; while j < v.len() && v[j].0 == c && v[j].1 == v[i].1 { j += 1 } let pg: Vec<usize> = v[i..j].iter().map(|x| x.2).collect(); o.push(e(1, &v[i].1, paginas(doc, &pg, a["passim"] != false), pg[0], false)); i = j } o }
        _ => { let nv = n(a, "niveis").unwrap_or(3.) as usize; sum.iter().filter(|i| i.0 >= 1 && i.0 <= nv).map(|i| e(i.0, &i.1, num_pagina(doc, i.2), i.2, false)).collect() }
    }
}
/// Letra de cada nível nos formatos da galeria.
pub fn letra(forma: &str, nv: usize, cab: bool) -> Vec<Value> { if cab { return vec![json!({"type":"neg","attrs":{"v":true}})] } match (forma, nv) { ("classico", 1) => vec![json!({"type":"neg","attrs":{"v":true}})], ("elegante", 1) => vec![json!({"type":"neg","attrs":{"v":true}}), json!({"type":"versal"})], ("elegante", _) => vec![json!({"type":"ita","attrs":{"v":true}})], ("formal", 1) => vec![json!({"type":"maiusc"})], ("moderno", 1) => vec![json!({"type":"neg","attrs":{"v":true}}), json!({"type":"cor","attrs":{"c":"#2F5496"}})], _ => vec![] } }
pub fn lider(a: &Value) -> &'static str { match t(a, "lider") { "traco" => "-", "linha" => "_", "nada" => "", _ => if matches!(t(a, "tipo"), "indice") { "" } else { "." } } }
pub fn vazio(a: &Value) -> &'static str { match t(a, "tipo") { "indice" => "Nenhuma entrada de índice marcada.", "autoridades" => "Nenhuma citação marcada.", _ => "Nenhuma entrada de sumário." } }
/// Número mostrado na nota: `k` conta desde o começo do documento; `sec` é quantas havia antes desta seção; `pag` quantas antes desta página.
pub fn rotulo_nota(conf: &Value, fim: bool, k: usize, sec: usize, pag: Option<usize>) -> String { let c = &conf["notas"][if fim { "fim" } else { "rodape" }]; let ini = n(c, "ini").unwrap_or(1.).max(0.) as usize; let base = match t(c, "rec") { "sec" => k - sec, "pag" if !fim => k - pag.unwrap_or(0), _ => k }; let v = base.max(1) - 1 + ini; let f = c["fmt"].as_str().unwrap_or(if fim { "lowerRoman" } else { "decimal" }); if f == "chicago" { let s = ["*", "†", "‡", "§"][(v.max(1) - 1) % 4]; s.repeat((v.max(1) - 1) / 4 + 1) } else { numero(f, v) } }
/// Parágrafos da nota, com o número na frente do primeiro.
pub fn paragrafos_nota(rot: &str, corpo: &str) -> Vec<Value> {
    let tam = json!({"type":"tam","attrs":{"v":10}}); let num = json!({"type":"text","text":rot,"marks":[{"type":"sobr"},tam]}); let esp = json!({"type":"text","text":" ","marks":[tam]});
    let mut ps: Vec<Value> = match corpo.strip_prefix('\u{2}').and_then(|j| serde_json::from_str::<Vec<Value>>(j).ok()) { Some(v) => v, None => corpo.split('\n').map(|l| json!({"type":"paragraph","attrs":{"estilo":"Normal"},"content":if l.is_empty() { vec![] } else { vec![json!({"type":"text","text":l})] }})).collect() }; if ps.is_empty() { ps.push(json!({"type":"paragraph","attrs":{"estilo":"Normal"}})) }
    for p in ps.iter_mut() { for (k, v) in [("depois", json!(0)), ("linha", json!(1))] { if p["attrs"][k].is_null() { p["attrs"][k] = v } } for r in p["content"].as_array_mut().into_iter().flatten() { let ms = lista(&r["marks"]); if !ms.iter().any(|m| t(m, "type") == "tam") { let mut m = ms.to_vec(); m.push(tam.clone()); r["marks"] = json!(m) } } }
    let c = &mut ps[0]["content"]; let mut v = vec![num, esp]; v.extend(lista(c).iter().cloned()); *c = json!(v); ps
}
/// Corpo da nota como a página guarda: texto puro, ou os parágrafos formatados.
pub fn corpo_nota(a: &Value) -> String { if lista(&a["rico"]).is_empty() { t(a, "texto").into() } else { format!("\u{2}{}", a["rico"]) } }
#[cfg(test)] mod testes { use super::*;
    #[test] fn indice() { let s = vec![(98, "Água:doce\u{1}".to_string(), 1), (98, "Água\u{1}".into(), 2), (98, "Água\u{1}".into(), 2), (98, "Barco\u{1}Consulte Navio".into(), 3), (97, "2\u{1}Lei 1".into(), 1)]; let l = linhas(&json!({"attrs":{"pagina":{}}}), &s, &json!({"tipo":"indice","letras":true})); let v: Vec<_> = l.iter().map(|x| format!("{}{}|{}", if x.cab { "@" } else { "" }, x.tx, x.pg)).collect(); assert_eq!(v, ["@A|", "Água|2", "doce|1", "@B|", "Barco|Consulte Navio"]); assert_eq!(linhas(&json!({"attrs":{"pagina":{}}}), &s, &json!({"tipo":"autoridades"}))[1].tx, "Lei 1") }
    #[test] fn notas() { let c = json!({"notas":{"rodape":{"fmt":"chicago","rec":"sec"}}}); assert_eq!(rotulo_nota(&c, false, 6, 1, None), "**"); assert_eq!(rotulo_nota(&Value::Null, true, 4, 0, None), "iv") }
}
