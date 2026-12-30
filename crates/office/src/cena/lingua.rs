//! Língua com o que o próprio Windows traz, sem internet: ortografia, voz sintetizada, leitura de texto em imagem e escrita à mão.
use crate::comum as k;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{cmd, s, Cmd, Ctx};
use windows::{core::{HSTRING, PWSTR}, Win32::{Globalization::{ISpellChecker, ISpellCheckerFactory, SpellCheckerFactory}, System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, IEnumString, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED}}, Foundation::Point, Globalization::Language, Graphics::Imaging::{BitmapDecoder, BitmapPixelFormat, SoftwareBitmap}, Media::{Ocr::OcrEngine, SpeechSynthesis::SpeechSynthesizer}, Storage::Streams::{DataReader, DataWriter, InMemoryRandomAccessStream}, UI::Input::Inking::{InkRecognitionTarget, InkRecognizerContainer, InkStrokeBuilder, InkStrokeContainer}};

fn liga() {
    // SAFETY: repetir CoInitializeEx na mesma thread é inofensivo.
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
}
fn arquivo(c: &Ctx) -> std::path::PathBuf { c.dir.parent().unwrap_or(&c.dir).join(".dicionario.json") }
fn proprias(c: &Ctx) -> Vec<String> { std::fs::read(arquivo(c)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
fn nomes(e: IEnumString, max: usize) -> Vec<String> {
    let mut o = vec![];
    // SAFETY: cada texto devolvido pelo enumerador é nosso e é liberado aqui.
    unsafe { while o.len() < max { let mut p = [PWSTR::null()]; let mut n = 0; if e.Next(&mut p, Some(&mut n)).is_err() || n == 0 || p[0].is_null() { break } if let Ok(t) = p[0].to_string() { o.push(t) } CoTaskMemFree(Some(p[0].as_ptr() as _)); } } o
}
fn corretor(idioma: &str) -> Result<ISpellChecker> {
    liga(); let t = HSTRING::from(idioma);
    // SAFETY: `t` vive até o fim das chamadas.
    unsafe { let f: ISpellCheckerFactory = CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER).map_err(|e| anyhow!("o corretor do Windows não respondeu: {e}"))?; if !f.IsSupported(&t)?.as_bool() { bail!("o Windows não tem o corretor de '{idioma}' instalado. Há: {}", nomes(f.SupportedLanguages()?, 60).join(", ")) } Ok(f.CreateSpellChecker(&t)?) }
}
fn idioma(a: &Value) -> &str { a["idioma"].as_str().filter(|i| !i.is_empty()).unwrap_or("pt-BR") }
fn ortografia(c: &Ctx, a: &Value) -> Result<Value> {
    let so_dic = |v: &Value| -> Vec<String> { k::lista(v).iter().filter_map(|x| x.as_str()).map(|x| x.trim().to_string()).filter(|x| !x.is_empty() && x.len() < 80).collect() }; let (mais, menos) = (so_dic(&a["por"]), so_dic(&a["tirar"]));
    if !mais.is_empty() || !menos.is_empty() { let mut l = proprias(c); for p in mais { if !l.iter().any(|x| x.to_lowercase() == p.to_lowercase()) { l.push(p) } } l.retain(|x| !menos.iter().any(|m| m.to_lowercase() == x.to_lowercase())); l.sort_by_key(|x| x.to_lowercase()); so_core::save(&arquivo(c), &serde_json::to_vec(&l)?)?; if a["textos"].is_null() { return Ok(json!({"dicionario":l})) } }
    let cor = match corretor(idioma(a)) { Err(e) if k::b(a, "tolera") => return Ok(json!({"erros":[],"falta":idioma(a),"aviso":e.to_string()})), x => x? }; let meu: Vec<String> = proprias(c).iter().map(|p| p.to_lowercase()).collect(); let mut o = vec![];
    for (it, t) in k::lista(&a["textos"]).iter().enumerate() { let Some(t) = t.as_str().filter(|t| !t.trim().is_empty()) else { continue }; if t.len() > 1 << 20 { bail!("texto grande demais para conferir de uma vez") } let u: Vec<u16> = t.encode_utf16().collect();
        // SAFETY: os índices vêm em UTF-16 do próprio texto e são conferidos antes do corte.
        unsafe { let e = cor.Check(&HSTRING::from(t))?; loop { let mut x = None; if e.Next(&mut x).is_err() { break } let Some(x) = x else { break }; let (i, n) = (x.StartIndex()? as usize, x.Length()? as usize); let Some(p) = u.get(i..i + n) else { continue }; let p = String::from_utf16_lossy(p); if meu.contains(&p.to_lowercase()) { continue } let sug = nomes(cor.Suggest(&HSTRING::from(p.as_str()))?, 6); o.push(json!({"texto":it,"inicio":i,"tam":n,"palavra":p,"sugestoes":sug})); if o.len() >= 500 { break } } }
    } Ok(json!({"erros":o}))
}
/// Fala o texto e devolve um WAV. vel: 0.5 a 3.
pub fn fala(texto: &str, voz: &str, vel: f64) -> Result<Vec<u8>> {
    liga(); let f = SpeechSynthesizer::new()?; if !voz.is_empty() { let v = SpeechSynthesizer::AllVoices()?; let q = voz.to_lowercase(); let acha = v.into_iter().find(|x| x.DisplayName().is_ok_and(|n| n.to_string().to_lowercase().contains(&q)) || x.Language().is_ok_and(|n| n.to_string().to_lowercase().starts_with(&q))); let Some(x) = acha else { bail!("voz não instalada: {voz}") }; f.SetVoice(&x)? }
    f.Options()?.SetSpeakingRate(vel.clamp(0.5, 3.))?; let st = f.SynthesizeTextToStreamAsync(&HSTRING::from(texto))?.join()?; let n = st.Size()? as u32; let r = DataReader::CreateDataReader(&st.GetInputStreamAt(0)?)?; r.LoadAsync(n)?.join()?; let mut b = vec![0u8; n as usize]; r.ReadBytes(&mut b)?; Ok(b)
}
fn bitmap(d: &[u8]) -> Result<SoftwareBitmap> { let m = InMemoryRandomAccessStream::new()?; let w = DataWriter::CreateDataWriter(&m)?; w.WriteBytes(d)?; w.StoreAsync()?.join()?; w.FlushAsync()?.join()?; m.Seek(0)?; let b = BitmapDecoder::CreateAsync(&m)?.join()?.GetSoftwareBitmapAsync()?.join()?; Ok(SoftwareBitmap::ConvertWithAlpha(&b, BitmapPixelFormat::Bgra8, windows::Graphics::Imaging::BitmapAlphaMode::Premultiplied)?) }
/// Texto dentro de uma imagem, linha a linha.
pub fn ocr(d: &[u8], lingua: &str) -> Result<Vec<String>> {
    liga(); let l = Language::CreateLanguage(&HSTRING::from(lingua))?; if !OcrEngine::IsLanguageSupported(&l)? { bail!("o Windows não tem o leitor de imagem de '{lingua}'") } let e = OcrEngine::TryCreateFromLanguage(&l)?; let r = e.RecognizeAsync(&bitmap(d)?)?.join()?; r.Lines()?.into_iter().map(|x| Ok(x.Text()?.to_string())).collect()
}
/// Escrita à mão: traços [[x, y], …] viram as leituras mais prováveis.
pub fn escrita(tracos: &Value, lingua: &str) -> Result<Vec<String>> {
    liga(); let c = InkStrokeContainer::new()?; let b = InkStrokeBuilder::new()?; let mut n = 0;
    for t in k::lista(tracos) { let v: Vec<Point> = k::lista(t).iter().filter_map(|p| Some(Point { X: p[0].as_f64()? as f32, Y: p[1].as_f64()? as f32 })).collect(); if v.is_empty() { continue } n += 1; c.AddStroke(&b.CreateStroke(&windows_collections::IIterable::<Point>::from(v))?)? } if n == 0 { bail!("não há traços para ler") }
    let r = InkRecognizerContainer::new()?; let quer = if lingua.starts_with("pt") { "Portugu" } else { "(US)" }; let v = r.GetRecognizers()?; if let Some(x) = v.into_iter().find(|x| x.Name().is_ok_and(|n| n.to_string().contains(quer))) { r.SetDefaultRecognizer(&x)? } let q = r.RecognizeAsync(&c, InkRecognitionTarget::All)?.join()?;
    let mut o: Vec<String> = vec![String::new(); 3]; for w in q { let c: Vec<String> = w.GetTextCandidates()?.into_iter().map(|x| x.to_string()).collect(); for (i, l) in o.iter_mut().enumerate() { let Some(p) = c.get(i).or(c.first()) else { continue }; if !l.is_empty() { l.push(' ') } l.push_str(p) } } o.dedup(); Ok(o)
}
/// Comandos iguais nos três apps.
pub fn comandos() -> Vec<Cmd> {
    let st = json!({"type":"string"}); let v = json!({"type":"array","items":{"type":"string"}});
    vec![
        cmd("ortografia", "Confere a ortografia de uma lista de textos com o corretor do Windows, sem internet, e sugere trocas. tolera: sem o corretor do idioma, devolve lista vazia e o aviso em vez de erro. por e tirar mexem no dicionário pessoal", json!({"textos":v,"idioma":{"type":"string","description":"ex.: pt-BR (padrão), en-US"},"por":v,"tirar":v,"tolera":{"type":"boolean"}}), &[], false, ortografia),
        cmd("revisar_texto", "Confere gramática, clareza, concisão e formalidade (pt-BR) com regras locais, sem internet. Devolve, por texto, os trechos com motivo e sugestões", json!({"textos":v,"tipos":{"type":"array","items":{"type":"string","enum":["gramatica","clareza","concisao","formalidade"]}}}), &["textos"], false, |_, a| { let tp: Vec<&str> = k::lista(&a["tipos"]).iter().filter_map(Value::as_str).collect(); let mut o = vec![]; for (i, x) in k::lista(&a["textos"]).iter().enumerate() { for mut e in crate::texto::gramatica::revisar(x.as_str().unwrap_or(""), &tp) { e["texto"] = json!(i); o.push(e) } } Ok(json!({"erros":o})) }),
        cmd("falar", "Lê um texto em voz alta: devolve o som em WAV (base64), com a voz do Windows", json!({"texto":st,"voz":{"type":"string","description":"nome ou idioma da voz"},"velocidade":{"type":"number"},"caminho":st}), &["texto"], false, |_, a| k::entregar(a, "wav", fala(s(a, "texto")?, a["voz"].as_str().unwrap_or("pt"), k::n(a, "velocidade").unwrap_or(1.))?)),
        cmd("ler_imagem", "Lê o texto que está dentro de uma imagem (OCR do Windows)", json!({"dados":st,"idioma":st}), &["dados"], false, |_, a| { let d = s(a, "dados")?; let b = k::data_uri(d).map(|x| x.1).map(Ok).unwrap_or_else(|| k::de_b64(d))?; Ok(json!({"linhas":ocr(&b, idioma(a))?})) }),
        cmd("ler_escrita", "Converte escrita à mão em texto. tracos: lista de traços, cada um lista de [x, y]", json!({"tracos":{"type":"array"},"idioma":st}), &["tracos"], false, |_, a| Ok(json!({"leituras":escrita(&a["tracos"], idioma(a))?}))),
    ]
}
#[cfg(test)]
mod testes { use super::*;
    #[test] fn voz_e_leitura() { let w = fala("teste", "pt", 1.).unwrap(); assert!(w.starts_with(b"RIFF")); assert!(w.len() > 5000); }
}
