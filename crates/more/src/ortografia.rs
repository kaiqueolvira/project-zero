//! Ortografia com o corretor do Windows (local) e um dicionário pessoal nosso, comum aos apps do grupo.
use crate::base::*;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{cmd, s, Cmd, Ctx};
use std::path::PathBuf;
use windows::{core::{HSTRING, PWSTR}, Win32::{Globalization::{ISpellChecker, ISpellCheckerFactory, SpellCheckerFactory}, System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, IEnumString, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED}}};

fn arquivo(c: &Ctx) -> PathBuf { c.dir.parent().unwrap_or(&c.dir).join(".dicionario.json") }
fn proprias(c: &Ctx) -> Vec<String> { std::fs::read(arquivo(c)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
fn nomes(e: IEnumString, max: usize) -> Vec<String> {
    let mut o = vec![];
    // SAFETY: cada texto devolvido pelo enumerador é nosso e é liberado aqui.
    unsafe { while o.len() < max { let mut p = [PWSTR::null()]; let mut n = 0; if e.Next(&mut p, Some(&mut n)).is_err() || n == 0 || p[0].is_null() { break } if let Ok(t) = p[0].to_string() { o.push(t) } CoTaskMemFree(Some(p[0].as_ptr() as _)); } } o
}
fn fabrica() -> Result<ISpellCheckerFactory> {
    // SAFETY: chamadas COM comuns; a repetição de CoInitializeEx na mesma thread é inofensiva.
    unsafe { crate::base::com_vivo(); let _ = CoInitializeEx(None, COINIT_MULTITHREADED); CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER).map_err(|e| anyhow!("o corretor do Windows não respondeu: {e}")) }
}
fn corretor(idioma: &str) -> Result<ISpellChecker> {
    let f = fabrica()?; let t = HSTRING::from(idioma);
    // SAFETY: `t` vive até o fim das chamadas.
    unsafe { if !f.IsSupported(&t)?.as_bool() { bail!("o Windows não tem o corretor de '{idioma}' instalado. Há: {}", nomes(f.SupportedLanguages()?, 60).join(", ")) } Ok(f.CreateSpellChecker(&t)?) }
}
fn conferir(c: &Ctx, a: &Value) -> Result<Value> {
    let t = s(a, "texto")?; if t.len() > 1 << 20 { bail!("texto grande demais para conferir de uma vez") }
    let k = corretor(a["idioma"].as_str().filter(|i| !i.is_empty()).unwrap_or("pt-BR"))?; let meu: Vec<String> = proprias(c).iter().map(|p| p.to_lowercase()).collect(); let u: Vec<u16> = t.encode_utf16().collect(); let mut o = vec![];
    // SAFETY: os índices vêm em unidades UTF-16 do próprio texto e são conferidos antes do corte.
    unsafe { let e = k.Check(&HSTRING::from(t))?; loop { let mut x = None; if e.Next(&mut x).is_err() { break } let Some(x) = x else { break }; let (i, n) = (x.StartIndex()? as usize, x.Length()? as usize); let Some(p) = u.get(i..i + n) else { continue }; let p = String::from_utf16_lossy(p); if !meu.contains(&p.to_lowercase()) { o.push(json!({"inicio":i,"tam":n,"palavra":p})) } if o.len() >= 500 { break } } }
    Ok(json!(o))
}
pub fn comandos() -> Vec<Cmd> {
    vec![
        cmd("ortografia", "Confere a ortografia com o corretor do Windows, sem internet. Devolve {inicio, tam, palavra} (posições em UTF-16)", json!({"texto":t(),"idioma":{"type":"string","description":"ex.: pt-BR (padrão), en-US"}}), &["texto"], false, conferir),
        cmd("ortografia_sugerir", "Sugestões para uma palavra errada", json!({"palavra":t(),"idioma":t()}), &["palavra"], false, |_, a| { let k = corretor(a["idioma"].as_str().filter(|i| !i.is_empty()).unwrap_or("pt-BR"))?;
            // SAFETY: a HSTRING vive até a chamada voltar.
            Ok(json!(unsafe { nomes(k.Suggest(&HSTRING::from(s(a, "palavra")?))?, 8) })) }),
        cmd("ortografia_idiomas", "Idiomas de correção instalados no Windows", json!({}), &[], false, |_, _| { let f = fabrica()?;
            // SAFETY: leitura simples do enumerador.
            Ok(json!(unsafe { nomes(f.SupportedLanguages()?, 200) })) }),
        cmd("dicionario", "Dicionário pessoal: lista, e acrescenta ou tira palavras", json!({"por":{"type":"array","items":{"type":"string"}},"tirar":{"type":"array","items":{"type":"string"}}}), &[], false, |c, a| {
            let mut l = proprias(c); let antes = l.len(); for p in linhas(a, "por").iter().filter_map(Value::as_str).map(str::trim) { if p.is_empty() || p.contains(char::is_whitespace) || p.len() > 80 { bail!("palavra inválida: '{p}'") } if !l.iter().any(|x| x.to_lowercase() == p.to_lowercase()) { l.push(p.to_owned()) } }
            let fora: Vec<String> = linhas(a, "tirar").iter().filter_map(Value::as_str).map(str::to_lowercase).collect(); l.retain(|x| !fora.contains(&x.to_lowercase())); l.sort_by_key(|x| plano(x)); if l.len() != antes || !fora.is_empty() { so_core::save(&arquivo(c), &serde_json::to_vec(&l)?)?; } Ok(json!(l))
        }),
    ]
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn erros_e_sugestoes() {
        let d = std::env::temp_dir().join(format!("so-orto-{}", std::process::id())).join("app"); std::fs::create_dir_all(&d).unwrap(); let c = Ctx { dir: d.clone(), headless: true };
        let l = comandos(); let r = |n: &str, a: Value| (l.iter().find(|k| k.name == n).unwrap().run)(&c, &a);
        let li = r("ortografia_idiomas", json!({})).unwrap(); let id = if linhas(&json!({"x":li.clone()}), "x").iter().any(|x| x == "pt-BR") { "pt-BR" } else { li[0].as_str().unwrap() }.to_owned();
        let e = r("ortografia", json!({"texto":"xqzvkw","idioma":id})).unwrap(); assert_eq!(e[0]["palavra"], "xqzvkw"); assert_eq!(e[0]["inicio"], 0);
        r("dicionario", json!({"por":["XQZVKW"]})).unwrap(); assert_eq!(r("ortografia", json!({"texto":"xqzvkw","idioma":id})).unwrap(), json!([]));
        r("dicionario", json!({"tirar":["xqzvkw"]})).unwrap(); assert_eq!(r("ortografia", json!({"texto":"xqzvkw","idioma":id})).unwrap().as_array().unwrap().len(), 1);
        assert!(r("ortografia", json!({"texto":"a","idioma":"zz-ZZ"})).is_err()); println!("idioma usado: {id}; instalados: {li}"); std::fs::remove_dir_all(d.parent().unwrap()).unwrap();
    }
}
