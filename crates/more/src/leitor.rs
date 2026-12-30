//! Leitura de texto em imagem e de letra à mão com o que o Windows já traz. Nada sai da máquina.
use crate::base::*;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{cmd, Cmd};
use windows::{core::HSTRING, Foundation::Point, Globalization::Language, Graphics::Imaging::{BitmapAlphaMode, BitmapDecoder, BitmapPixelFormat, BitmapTransform, ColorManagementMode, ExifOrientationMode}, Media::Ocr::OcrEngine, Storage::Streams::{DataWriter, InMemoryRandomAccessStream}, UI::Input::Inking::{InkRecognitionTarget, InkRecognizerContainer, InkStrokeBuilder, InkStrokeContainer}, Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED}};

// SAFETY: repetir CoInitializeEx na mesma thread é inofensivo.
fn com() { unsafe { crate::base::com_vivo(); let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } }
/// Texto da imagem e onde está cada linha: {texto, largura, altura, linhas: [{t, x, y, l, a}]}.
pub fn imagem(b: &[u8], idioma: &str) -> Result<Value> {
    com(); let e = InMemoryRandomAccessStream::new()?; let w = DataWriter::CreateDataWriter(&e)?; w.WriteBytes(b)?; w.StoreAsync()?.join()?; w.DetachStream()?; e.Seek(0)?;
    let d = BitmapDecoder::CreateAsync(&e)?.join().map_err(|_| anyhow!("o Windows não abriu esta imagem"))?; let (l, a) = (d.OrientedPixelWidth()?, d.OrientedPixelHeight()?); if l == 0 || a == 0 { bail!("imagem vazia") }
    let max = OcrEngine::MaxImageDimension()? as f64; let t = BitmapTransform::new()?;
    // Texto miúdo é lido melhor ampliado; imagem enorme precisa caber no limite do leitor.
    let k = (max / l.max(a) as f64).min(if l.max(a) < 1200 { 2.0 } else { 1.0 }); t.SetScaledWidth(((d.PixelWidth()? as f64 * k) as u32).max(40))?; t.SetScaledHeight(((d.PixelHeight()? as f64 * k) as u32).max(40))?;
    let m = d.GetSoftwareBitmapTransformedAsync(BitmapPixelFormat::Bgra8, BitmapAlphaMode::Premultiplied, &t, ExifOrientationMode::RespectExifOrientation, ColorManagementMode::DoNotColorManage)?.join()?;
    let g = Language::CreateLanguage(&HSTRING::from(if idioma.is_empty() { "pt-BR" } else { idioma })).ok().and_then(|g| OcrEngine::TryCreateFromLanguage(&g).ok()).map(Ok).unwrap_or_else(OcrEngine::TryCreateFromUserProfileLanguages).map_err(|_| anyhow!("o Windows não tem leitor de texto em imagem instalado"))?;
    let r = g.RecognizeAsync(&m)?.join()?; let mut o = vec![]; let mut tx = vec![];
    for x in r.Lines()? { let s = x.Text()?.to_string(); let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, 0f64, 0f64); for p in x.Words()? { let q = p.BoundingRect()?; x0 = x0.min(q.X as f64); y0 = y0.min(q.Y as f64); x1 = x1.max((q.X + q.Width) as f64); y1 = y1.max((q.Y + q.Height) as f64); }
        o.push(json!({"t":s,"x":(x0 / k).round(),"y":(y0 / k).round(),"l":((x1 - x0) / k).round(),"a":((y1 - y0) / k).round()})); tx.push(s); }
    Ok(json!({"texto":tx.join("\n"),"largura":l,"altura":a,"linhas":o}))
}
/// Escrita à mão em texto. Cada traço é uma lista [x,y,x,y...]. Devolve as linhas, de cima para baixo.
pub fn mao(tr: &[Vec<f64>], idioma: &str) -> Result<Value> {
    com(); if tr.is_empty() { return Ok(json!({"texto":"","linhas":[]})) }
    let c = InkRecognizerContainer::new()?; let rs = c.GetRecognizers()?; if rs.Size()? == 0 { bail!("o Windows não tem leitor de letra à mão instalado (Configurações, Hora e idioma, Idioma)") }
    let quer = if idioma.starts_with("en") { "English" } else { "Portug" }; if let Some(r) = rs.into_iter().find(|r| r.Name().is_ok_and(|n| n.to_string().contains(quer))) { c.SetDefaultRecognizer(&r)?; }
    // O leitor espera letra de tamanho comum: a tinta é levada para perto disso.
    let ys = tr.iter().map(|t| { let v = t.iter().skip(1).step_by(2); let (a, b) = v.fold((f64::MAX, f64::MIN), |m, y| (m.0.min(*y), m.1.max(*y))); b - a }); let mut hs: Vec<f64> = ys.collect(); hs.sort_by(f64::total_cmp); let h = hs[hs.len() * 3 / 4].max(8.); let k = (60. / h).clamp(0.2, 4.);
    let mut o: Vec<Value> = vec![];
    for g in em_linhas(tr) {
        let b = InkStrokeBuilder::new()?; let k2 = InkStrokeContainer::new()?;
        for i in &g { let mut p: Vec<Point> = tr[*i].chunks_exact(2).map(|q| Point { X: (q[0] * k) as f32, Y: (q[1] * k) as f32 }).collect(); if p.len() == 1 { let q = p[0]; p.push(Point { X: q.X + 1., Y: q.Y + 1. }); } let l: windows_collections::IIterable<Point> = p.into(); k2.AddStroke(&b.CreateStroke(&l)?)?; }
        let r = c.RecognizeAsync(&k2, InkRecognitionTarget::All)?.join()?; let mut ps: Vec<(f32, Vec<String>)> = vec![];
        for x in r { ps.push((x.BoundingRect()?.X, x.GetTextCandidates()?.into_iter().take(5).map(|t| t.to_string()).collect())); }
        ps.sort_by(|a, b| a.0.total_cmp(&b.0)); let t = ps.iter().filter_map(|p| p.1.first().cloned()).collect::<Vec<_>>().join(" "); if t.is_empty() { continue }
        let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN); for i in &g { for q in tr[*i].chunks_exact(2) { x0 = x0.min(q[0]); x1 = x1.max(q[0]); y0 = y0.min(q[1]); y1 = y1.max(q[1]); } }
        o.push(json!({"t":t,"x":x0,"y":y0,"l":x1 - x0,"a":y1 - y0,"tracos":g,"opcoes":if ps.len() == 1 { json!(ps[0].1) } else { json!([]) }}));
    }
    Ok(json!({"texto":o.iter().map(|l| txt(l, "t").to_owned()).collect::<Vec<_>>().join("\n"),"linhas":o}))
}
/// Junta os traços em linhas de escrita pela sobreposição vertical.
fn em_linhas(tr: &[Vec<f64>]) -> Vec<Vec<usize>> {
    let cx: Vec<(f64, f64, f64)> = tr.iter().map(|t| { let (mut a, mut b, mut x) = (f64::MAX, f64::MIN, f64::MAX); for q in t.chunks_exact(2) { a = a.min(q[1]); b = b.max(q[1]); x = x.min(q[0]); } (a, b, x) }).collect();
    let mut hs: Vec<f64> = cx.iter().map(|c| c.1 - c.0).collect(); hs.sort_by(f64::total_cmp); let med = hs[hs.len() / 2].max(6.); let mut i: Vec<usize> = (0..tr.len()).collect(); i.sort_by(|a, b| (cx[*a].0 + cx[*a].1).total_cmp(&(cx[*b].0 + cx[*b].1)));
    let mut o: Vec<(f64, f64, Vec<usize>)> = vec![];
    // Os traços grandes formam as linhas; pingos, acentos e pontos entram depois na linha mais perto.
    let (grandes, miudos): (Vec<_>, Vec<_>) = i.into_iter().partition(|j| cx[*j].1 - cx[*j].0 >= med * 0.35);
    for j in grandes { let (a, b, _) = cx[j]; let m = (a + b) / 2.; match o.iter_mut().find(|l| m > l.0 - med * 0.35 && m < l.1 + med * 0.35) { Some(l) => { l.0 = l.0.min(a.max(l.0 - med)); l.1 = l.1.max(b.min(l.1 + med)); l.2.push(j) } None => o.push((a, b, vec![j])) } }
    let base = o.len(); for j in miudos { let (a, b, _) = cx[j]; let m = (a + b) / 2.; let d = |l: &(f64, f64, Vec<usize>)| (l.0 - m).max(m - l.1).max(0.); match o[..base].iter_mut().min_by(|x, y| d(x).total_cmp(&d(y))).filter(|l| d(l) < med * 0.8) { Some(l) => l.2.push(j), None => o.push((a, b, vec![j])) } }
    o.sort_by(|a, b| a.0.total_cmp(&b.0)); o.into_iter().map(|mut l| { l.2.sort(); l.2 }).collect()
}
pub fn comandos() -> Vec<Cmd> { vec![
    cmd("imagem_texto", "Lê o texto que aparece numa imagem, com o leitor do Windows, sem internet. Informe 'anexo', ou 'caminho', ou 'base64'. Devolve o texto e a posição de cada linha", json!({"anexo":t(),"caminho":t(),"base64":t(),"idioma":{"type":"string","description":"pt-BR (padrão) ou en-US"}}), &[], false, |c, a| {
        let b = match a["anexo"].as_str() { Some(i) => ler_anexo(c, i)?, None => entrada(a)?.1 }; if b.len() > 60 << 20 { bail!("imagem grande demais") } imagem(&b, txt(a, "idioma")) }),
    cmd("tinta_texto", "Transforma escrita à mão em texto, com o leitor do Windows. 'tracos' é uma lista de traços [x,y,x,y...]", json!({"tracos":{"type":"array","items":{"type":"array","items":{"type":"number"}}},"idioma":t()}), &["tracos"], false, |_, a| {
        let t: Vec<Vec<f64>> = linhas(a, "tracos").iter().filter_map(|x| x.as_array().map(|p| p.iter().filter_map(Value::as_f64).collect::<Vec<_>>())).filter(|p| p.len() >= 2).collect(); if t.len() > 5000 { bail!("são traços demais de uma vez") } mao(&t, txt(a, "idioma")) }),
] }

#[cfg(test)]
mod testes { use super::*;
    #[test] fn le_texto_em_imagem() { let p = png_de_svg("<svg xmlns='http://www.w3.org/2000/svg' width='600' height='140'><rect width='600' height='140' fill='white'/><text x='20' y='60' font-family='Arial' font-size='36'>Pagar o aluguel</text><text x='20' y='110' font-family='Arial' font-size='36'>Total 1250</text></svg>", 1.).unwrap(); let r = imagem(&p, "pt-BR").unwrap(); assert!(plano(txt(&r, "texto")).contains("pagar o aluguel") && txt(&r, "texto").contains("1250"), "{r}"); assert_eq!(linhas(&r, "linhas").len(), 2); assert!((num(&r["linhas"][0], "x", 0.) - 20.).abs() < 15.); }
    #[test] fn le_letra_a_mao() { // "oi" em letra de forma e, na linha de baixo, "L".
        let mut o = vec![]; for i in 0..=24 { let a = i as f64 * std::f64::consts::PI / 12.; o.extend([100. + 20. * a.sin(), 100. - 25. * a.cos()]); } let tr = vec![o, vec![140., 78., 140., 100., 140., 125.], vec![140., 60., 141., 62.], vec![100., 200., 100., 230., 100., 260., 120., 260., 140., 260.]];
        let r = mao(&tr, "pt-BR").unwrap(); assert_eq!(linhas(&r, "linhas").len(), 2, "{r}"); assert!(plano(txt(&r, "texto")).starts_with("oi"), "{r}"); }
}
