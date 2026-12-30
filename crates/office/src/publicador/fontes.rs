//! Fontes dentro da publicação e do pacote. Só vai a que a licença da própria fonte deixa incorporar.
use crate::{comum::*, slides::fontes::usadas, texto::fontes::faces};
use anyhow::Result;
use serde_json::{json, Value};

/// Ao gravar: junta os arquivos de fonte quando a publicação pede.
pub fn poe(m: &mut Value) { if m["fontesNoArquivo"] != true { return } let v: Vec<Value> = usadas(m).iter().flat_map(|n| faces(n).into_iter().map(|(neg, ita, d)| json!({"nome":n,"neg":neg,"ita":ita,"dados":para_b64(&d)})).collect::<Vec<_>>()).collect(); m["fontesArq"] = json!(v) }
/// Ao abrir: deixa as fontes prontas para desenhar e tira o peso do modelo.
pub fn tira(v: &mut Value) { let Some(Value::Array(q)) = v.as_object_mut().and_then(|m| m.remove("fontesArq")) else { return }; soma_fontes(q.iter().take(200).filter_map(|f| { let d = de_b64(t(f, "dados")).ok()?; ttf_parser::Face::parse(&d, 0).ok()?; Some(FonteArq { nome: t(f, "nome").into(), neg: b(f, "neg"), ita: b(f, "ita"), d }) }).collect()) }
/// Situação de cada fonte usada: instalada e se pode ir junto.
pub fn estado(d: &Value) -> Value { json!(usadas(d).iter().map(|n| { let v = faces(n); json!({"nome":n,"instalada":tem_fonte(n),"pode":!v.is_empty(),"bytes":v.iter().map(|x| x.2.len()).sum::<usize>()}) }).collect::<Vec<_>>()) }
/// Arquivos para o pacote e o trecho do relatório.
pub fn pacote(d: &Value) -> (Vec<(String, Vec<u8>)>, String) {
    let (mut v, mut foi, mut nao) = (vec![], String::new(), String::new()); for n in usadas(d) { let f = faces(&n); if f.is_empty() { nao += &format!("- {n}{}\r\n", if tem_fonte(&n) { ": a licença da fonte não deixa copiar" } else { ": não instalada neste computador" }); continue } foi += &format!("- {n}\r\n"); for (neg, ita, b) in f { v.push((format!("Fontes/{}{}{}.ttf", so_core::safe_name(&n).unwrap_or_else(|_| "Fonte".into()), if neg { " Negrito" } else { "" }, if ita { " Itálico" } else { "" }), b)) } }
    (v, format!("\r\nFontes incluídas no pacote\r\n{}\r\nFontes que não puderam ir\r\n{}", if foi.is_empty() { "Nenhuma.\r\n" } else { &foi }, if nao.is_empty() { "Nenhuma.\r\n" } else { &nao }))
}
pub fn cmd(d: Value) -> Result<Value> { Ok(json!({"fontes":estado(&d)})) }
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn fontes_na_publicacao() {
        let mut d = super::super::modelos::modelo("cartao", &json!({})).unwrap(); d["fontesNoArquivo"] = json!(true); let z = super::super::gravar(&d).unwrap(); let c: Value = serde_json::from_slice(&z).unwrap(); let v = lista(&c["fontesArq"]); assert!(!v.is_empty() && v.iter().all(|f| de_b64(t(f, "dados")).is_ok_and(|d| d.len() > 1000)));
        let r = super::super::ler(&z).unwrap(); assert!(r["fontesArq"].is_null() && r["fontesNoArquivo"] == true); let (a, rl) = pacote(&d); assert!(a.iter().any(|x| x.0.starts_with("Fontes/") && x.0.ends_with(".ttf")) && rl.contains("incluídas"), "{rl}");
    }
}
