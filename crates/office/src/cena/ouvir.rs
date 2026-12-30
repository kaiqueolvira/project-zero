//! Fala em texto com o reconhecedor que já vem no Windows, sem internet, e a análise de ritmo e tom do ensaio.
use crate::comum as k;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{cmd, Cmd};
use std::{collections::HashMap, sync::Mutex, time::{Duration, Instant}};
use windows::{core::{w, HSTRING, GUID, PCWSTR, PWSTR}, Win32::{Media::Speech::{IEnumSpObjectTokens, ISpObjectToken, ISpObjectTokenCategory, ISpRecoContext, ISpRecoGrammar, ISpRecoResult, ISpRecognizer, ISpStream, SPEVENT, SPFM_OPEN_READONLY, SPLO_STATIC, SPRECORESULTTIMES, SPRS_ACTIVE}, System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED}}};

pub const TAXA: u32 = 16000;
/// Os dois conjuntos de fala do Windows: o novo (OneCore) e o de mesa. Cada um tem as suas classes.
struct Casa { reg: PCWSTR, cat: u128, rec: u128, som: u128 }
const CASAS: [Casa; 2] = [
    Casa { reg: w!("HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Speech_OneCore\\Recognizers"), cat: 0x461ded9e_81d5_494f_bc96_6432c8645733, rec: 0x8a44ffb7_8140_432f_bec5_1b5ff725bac8, som: 0x0dd1b55e_2eb8_42e2_b8d0_f11594a29477 },
    Casa { reg: w!("HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Speech\\Recognizers"), cat: 0xa910187f_0c7a_45ac_92cc_59edafb77b53, rec: 0x41b89b6b_9399_11d2_9623_00c04f8ee628, som: 0x715d9c59_4442_11d2_9605_00c04f8ee628 },
];
/// Idiomas que se pode pedir, com o código que o Windows usa no reconhecedor.
const LINGUAS: &[(&str, &str, &str)] = &[("pt-BR", "416", "Português (Brasil)"), ("en-US", "409", "Inglês (Estados Unidos)"), ("en-GB", "809", "Inglês (Reino Unido)"), ("es-ES", "c0a", "Espanhol (Espanha)"), ("es-MX", "80a", "Espanhol (México)"), ("fr-FR", "40c", "Francês"), ("de-DE", "407", "Alemão"), ("it-IT", "410", "Italiano"), ("pt-PT", "816", "Português (Portugal)"), ("ja-JP", "411", "Japonês"), ("zh-CN", "804", "Chinês")];
/// Um WAV de 16 bits no disco enquanto o reconhecedor lê; some no fim.
struct Temp(std::path::PathBuf);
impl Drop for Temp { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
fn temp(d: &[u8]) -> Result<Temp> { use std::sync::atomic::{AtomicU64, Ordering::Relaxed}; static N: AtomicU64 = AtomicU64::new(0); let p = std::env::temp_dir().join(format!("so-fala-{}-{}.wav", std::process::id(), N.fetch_add(1, Relaxed))); std::fs::write(&p, d)?; Ok(Temp(p)) }
/// Monta o reconhecedor pronto para ditado, ou diz por que não dá.
unsafe fn monta(c: &Casa, cod: &str, wav: &std::path::Path) -> windows::core::Result<(ISpRecognizer, ISpRecoContext, ISpRecoGrammar)> {
    unsafe {
        let cat: ISpObjectTokenCategory = CoCreateInstance(&GUID::from_u128(c.cat), None, CLSCTX_INPROC_SERVER)?; cat.SetId(c.reg, false)?;
        let en: IEnumSpObjectTokens = cat.EnumTokens(&HSTRING::from(format!("Language={cod}")), PCWSTR::null())?; let mut tk: Option<ISpObjectToken> = None; en.Next(1, &mut tk, None)?; let Some(tk) = tk else { return Err(windows::core::Error::from_hresult(windows::core::HRESULT(0x8004503Au32 as i32))) };
        let rec: ISpRecognizer = CoCreateInstance(&GUID::from_u128(c.rec), None, CLSCTX_INPROC_SERVER)?; rec.SetRecognizer(&tk)?;
        let som: ISpStream = CoCreateInstance(&GUID::from_u128(c.som), None, CLSCTX_INPROC_SERVER)?; som.BindToFile(&HSTRING::from(wav.as_os_str()), SPFM_OPEN_READONLY, None, None, 0)?; rec.SetInput(&som, true)?;
        let cx = rec.CreateRecoContext()?; cx.SetNotifyWin32Event()?; let int = (1u64 << 38) | (1 << 34) | (1 << 30) | (1 << 33); cx.SetInterest(int, int)?;
        let g = cx.CreateGrammar(1)?; g.LoadDictation(PCWSTR::null(), SPLO_STATIC)?; Ok((rec, cx, g))
    }
}
/// Roda numa linha própria, com o COM ligado nela.
fn a_parte<T: Send + 'static>(f: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> { std::thread::spawn(move || { unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } f() }).join().map_err(|_| anyhow!("o reconhecedor de fala do Windows parou"))? }
/// Qual conjunto dita nesse idioma; a resposta fica guardada.
fn casa_de(cod: &'static str) -> Option<usize> {
    static V: Mutex<Option<HashMap<&'static str, Option<usize>>>> = Mutex::new(None); if let Some(r) = V.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).get(cod) { return *r }
    let r = a_parte(move || { let t = temp(&wav(&[0; 1600]))?; Ok((0..2).find(|i| unsafe { monta(&CASAS[*i], cod, &t.0) }.is_ok())) }).ok().flatten(); V.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(cod, r); r
}
/// WAV mono de 16 bits a 16 kHz.
pub fn wav(v: &[i16]) -> Vec<u8> { let n = v.len() as u32 * 2; let mut o = Vec::with_capacity(44 + n as usize); o.extend(b"RIFF"); o.extend((36 + n).to_le_bytes()); o.extend(b"WAVEfmt "); for x in [16u32.to_le_bytes(), 0x0001_0001u32.to_le_bytes(), TAXA.to_le_bytes(), (TAXA * 2).to_le_bytes(), 0x0010_0002u32.to_le_bytes()] { o.extend(x) } o.extend(b"data"); o.extend(n.to_le_bytes()); for x in v { o.extend(x.to_le_bytes()) } o }
/// Lê um WAV PCM (8, 16, 24, 32 bits ou ponto flutuante), mistura os canais e leva a 16 kHz.
pub fn amostras(d: &[u8]) -> Result<Vec<i16>> {
    if d.len() < 44 || &d[..4] != b"RIFF" || &d[8..12] != b"WAVE" { bail!("mande o som em WAV (os outros formatos a tela converte)") } let u = |i: usize, q: usize| d.get(i..i + q).map(|x| x.iter().rev().fold(0usize, |a, b| a << 8 | *b as usize)).unwrap_or(0);
    let (mut i, mut f, mut som) = (12, None, None); while i + 8 <= d.len() { let n = u(i + 4, 4); match &d[i..i + 4] { b"fmt " => f = Some((u(i + 8, 2), u(i + 10, 2), u(i + 12, 4), u(i + 22, 2), if n >= 40 { u(i + 32, 2) } else { 0 })), b"data" => { som = Some(&d[i + 8..(i + 8 + n).min(d.len())]); if f.is_some() { break } } _ => {} } i += 8 + n + n % 2; }
    let (Some((tp, can, tx, bits, sub)), Some(s)) = (f, som) else { bail!("o WAV está incompleto") }; let tp = if tp == 0xFFFE { sub } else { tp }; if can == 0 || tx < 1000 || !matches!((tp, bits), (1, 8 | 16 | 24 | 32) | (3, 32)) { bail!("este tipo de WAV não é lido") }
    let q = bits / 8; let m: Vec<f32> = s.chunks_exact(q * can).map(|c| c.chunks_exact(q).map(|x| match (tp, bits) { (3, _) => f32::from_le_bytes([x[0], x[1], x[2], x[3]]), (_, 8) => (x[0] as f32 - 128.) / 128., _ => { let mut z = [0u8; 4]; z[4 - q..].copy_from_slice(x); i32::from_le_bytes(z) as f32 / 2147483648. } }).sum::<f32>() / can as f32).collect();
    let r = tx as f64 / TAXA as f64; let n = (m.len() as f64 / r) as usize; if n > TAXA as usize * 3600 * 3 { bail!("o som passa de 3 horas") }
    // Média das amostras de origem que caem em cada uma de saída: segura o chiado de quem vem de taxa maior.
    Ok((0..n).map(|i| { let (a, b) = (i as f64 * r, (i + 1) as f64 * r); let (x, y) = (a as usize, (b.ceil() as usize).min(m.len())); let v = if r > 1. { let w = &m[x.min(y.saturating_sub(1))..y.max(1)]; w.iter().sum::<f32>() / w.len().max(1) as f32 } else { let z = m.get(x + 1).copied().unwrap_or(m[x]); m[x] + (z - m[x]) * (a - x as f64) as f32 }; (v.clamp(-1., 1.) * 32767.) as i16 }).collect())
}
/// Trechos reconhecidos: {ini, fim (segundos), t}.
pub fn transcreve(som: &[i16], lingua: &str) -> Result<Vec<Value>> {
    let q = lingua.to_lowercase(); let Some(l) = LINGUAS.iter().find(|x| x.0.to_lowercase() == q).or_else(|| LINGUAS.iter().find(|x| x.0.to_lowercase().starts_with(&q))) else { bail!("idioma não conhecido: {lingua}") };
    let Some(i) = casa_de(l.1) else { bail!("o Windows deste computador não tem o ditado em {}. Para ter: Configurações do Windows, Hora e idioma, Idioma e região, opções do idioma, Fala", l.2) };
    if som.iter().all(|x| x.unsigned_abs() < 40) { return Ok(vec![]) } let d = wav(som); let lim = Duration::from_secs(60 + som.len() as u64 / TAXA as u64 * 3); let cod = l.1;
    a_parte(move || {
        let t = temp(&d)?; let mut o = vec![]; let c0 = Instant::now();
        unsafe {
            let (_rec, cx, g) = monta(&CASAS[i], cod, &t.0)?; g.SetDictationState(SPRS_ACTIVE)?; let mut fim = false;
            while !fim {
                if c0.elapsed() > lim { bail!("o reconhecimento demorou demais") } let _ = cx.WaitForNotifyEvent(1000);
                loop {
                    let mut e = SPEVENT::default(); let mut n = 0; let _ = cx.GetEvents(1, &mut e, &mut n); if n == 0 { break }
                    match e._bitfield & 0xFFFF {
                        34 => fim = true,
                        38 => { let r = <ISpRecoResult as windows::core::Interface>::from_raw(e.lParam.0 as *mut _); let mut p = PWSTR::null(); r.GetText(u32::MAX, u32::MAX, true, &mut p, None)?; let s = if p.is_null() { String::new() } else { let s = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as *const _)); s }; let mut m = SPRECORESULTTIMES::default(); let _ = r.GetResultTimes(&mut m); let (a, z) = (m.ullStart as f64 / 1e7, (m.ullStart + m.ullLength) as f64 / 1e7); if !s.trim().is_empty() { o.push(json!({"ini":(a * 100.).round() / 100.,"fim":(z * 100.).round() / 100.,"t":s.trim()})) } }
                        // Outros eventos podem trazer um objeto em lParam (tipo 1 ou 2): solta para não vazar.
                        _ => if matches!((e._bitfield >> 16) & 0xFFFF, 1 | 2) && e.lParam.0 != 0 { drop(<windows::core::IUnknown as windows::core::Interface>::from_raw(e.lParam.0 as *mut _)) },
                    }
                }
            }
        }
        Ok(o)
    })
}
fn relogio(s: f64) -> String { let m = (s.max(0.) * 1000.).round() as u64; format!("{:02}:{:02}:{:02}.{:03}", m / 3_600_000, m / 60_000 % 60, m / 1000 % 60, m % 1000) }
/// Legenda WebVTT, com no máximo cerca de 12 palavras por quadro.
pub fn vtt(v: &[Value]) -> String {
    let mut o = String::from("WEBVTT\n"); for x in v { let (a, z) = (k::n(x, "ini").unwrap_or(0.), k::n(x, "fim").unwrap_or(0.)); let w: Vec<&str> = k::t(x, "t").split_whitespace().collect(); let q = w.len().div_ceil(12).max(1); let por = w.len().div_ceil(q).max(1); for (i, c) in w.chunks(por).enumerate() { let (i, n) = (i as f64, w.len().div_ceil(por) as f64); o += &format!("\n{} --> {}\n{}\n", relogio(a + (z - a) * i / n), relogio(a + (z - a) * (i + 1.) / n), c.join(" ").replace("-->", "→").replace('<', "‹")); } } o
}
/// Ritmo, pausas, volume e variação do tom, medidos no próprio som: valem em qualquer idioma.
pub fn analisa(v: &[i16]) -> Value {
    const Q: usize = 320; let e: Vec<f32> = v.chunks(Q).map(|c| (c.iter().map(|x| (*x as f32 / 32768.).powi(2)).sum::<f32>() / c.len() as f32).sqrt()).collect(); let dur = v.len() as f64 / TAXA as f64;
    let mut or = e.clone(); or.sort_by(f32::total_cmp); let p = |q: f64| or.get(((or.len() as f64 - 1.) * q).max(0.) as usize).copied().unwrap_or(0.); let (ruido, alto) = (p(0.1), p(0.95)); let lim = (ruido * 3.).max(alto * 0.12).max(0.004); if alto < 0.006 { return json!({"dur":dur,"falando":0,"pausas":[],"silabas":0,"porMinuto":0,"volume":0,"variaVolume":0,"tom":null,"variaTom":null}) }
    // Falando: quadros acima do limite; buracos de menos de 0,25 s contam como fala.
    let mut f: Vec<bool> = e.iter().map(|x| *x > lim).collect(); let mut i = 0; let mut pausas = vec![]; let ult = f.iter().rposition(|x| *x).unwrap_or(0); let pri = f.iter().position(|x| *x).unwrap_or(0);
    while i < f.len() { if f[i] { i += 1; continue } let j = (i..f.len()).find(|j| f[*j]).unwrap_or(f.len()); let d = (j - i) as f64 * 0.02; if i > pri && j <= ult { if d < 0.25 { f[i..j].fill(true) } else if d >= 1. { pausas.push(json!({"ini":(i as f64 * 2.).round() / 100.,"dur":(d * 100.).round() / 100.})) } } i = j; }
    let falando = f.iter().filter(|x| **x).count() as f64 * 0.02;
    // Sílabas: picos da energia alisada, com vale entre um e outro.
    let s: Vec<f32> = (0..e.len()).map(|i| { let w = &e[i.saturating_sub(2)..(i + 3).min(e.len())]; w.iter().sum::<f32>() / w.len() as f32 }).collect(); let (mut sil, mut vale, mut pico) = (0usize, 0f32, 0f32); let mut sobe = true; for (i, x) in s.iter().enumerate() { if sobe { if *x > pico { pico = *x } else if *x < pico * 0.8 { if pico > lim && f[i] && pico > vale * 1.25 { sil += 1 } sobe = false; vale = *x } } else if *x < vale { vale = *x } else if *x > vale * 1.25 { sobe = true; pico = *x } }
    // Tom: autocorrelação em quadros de 40 ms, a 8 kHz, de 70 a 400 Hz.
    let b: Vec<f32> = v.chunks_exact(2).map(|c| (c[0] as f32 + c[1] as f32) / 65536.).collect(); let mut tons = vec![]; for c in 0..b.len() / 320 { if !f.get(c * 2).copied().unwrap_or(false) { continue } let w = &b[c * 320..c * 320 + 320]; let r = |l: usize| { let (mut a, mut x, mut y) = (0f32, 0f32, 0f32); for i in 0..320 - l { a += w[i] * w[i + l]; x += w[i] * w[i]; y += w[i + l] * w[i + l] } a / (x * y).sqrt().max(1e-9) }; let (mut m, mut g) = (0., 0); for l in 20..=114 { let q = r(l); if q > m + 0.02 { m = q; g = l } } if m > 0.6 { tons.push(12. * (8000. / g as f32 / 100.).log2()) } }
    tons.sort_by(f32::total_cmp); let tm = tons.get(tons.len() / 2).copied(); let faixa = (tons.len() > 10).then(|| tons[tons.len() * 9 / 10] - tons[tons.len() / 10]);
    let vz: Vec<f32> = e.iter().zip(&f).filter(|x| *x.1).map(|x| 20. * x.0.max(1e-5).log10()).collect(); let md = vz.iter().sum::<f32>() / vz.len().max(1) as f32; let dv = (vz.iter().map(|x| (x - md).powi(2)).sum::<f32>() / vz.len().max(1) as f32).sqrt(); let r1 = |x: f32| (x as f64 * 10.).round() / 10.;
    // Em português a palavra falada tem perto de 2,1 sílabas.
    json!({"dur":(dur * 100.).round() / 100.,"falando":(falando * 100.).round() / 100.,"pausas":pausas,"silabas":sil,"porMinuto":if falando > 1. { (sil as f64 / 2.1 / falando * 60.).round() } else { 0. },"volume":r1(md),"variaVolume":r1(dv),"tom":tm.map(|x| (100. * 2f32.powf(x / 12.)).round()),"variaTom":faixa.map(r1)})
}
fn som_de(a: &Value) -> Result<Vec<i16>> { let d = if let Some(c) = a["caminho"].as_str() { std::fs::read(c).map_err(|e| anyhow!("não deu para ler {c}: {e}"))? } else { let s = k::t(a, "dados"); k::de_b64(s.rsplit(',').next().unwrap_or(s))? }; amostras(&d) }
pub fn comandos() -> Vec<Cmd> {
    let st = json!({"type":"string"});
    vec![
        cmd("fala_idiomas", "Idiomas em que o Windows deste computador transforma fala em texto, sem internet", json!({}), &[], false, |_, _| Ok(json!({"idiomas":LINGUAS.iter().map(|l| json!({"id":l.0,"nome":l.2,"tem":casa_de(l.1).is_some()})).collect::<Vec<_>>()}))),
        cmd("transcrever", "Transforma a fala de um WAV (base64 em 'dados', ou 'caminho') em texto com o reconhecedor do Windows, sem internet. Devolve os trechos com o tempo, o texto inteiro e a legenda WebVTT", json!({"dados":st,"caminho":st,"idioma":{"type":"string","description":"ex.: pt-BR (padrão), en-US"}}), &[], false, |_, a| { let v = transcreve(&som_de(a)?, a["idioma"].as_str().unwrap_or("pt-BR"))?; let tx = v.iter().map(|x| k::t(x, "t")).collect::<Vec<_>>().join(" "); Ok(json!({"texto":tx,"vtt":vtt(&v),"trechos":v})) }),
        cmd("analisar_fala", "Mede o ritmo, as pausas, o volume e a variação do tom de uma fala em WAV (base64 em 'dados', ou 'caminho'); vale em qualquer idioma", json!({"dados":st,"caminho":st}), &[], false, |_, a| Ok(analisa(&som_de(a)?))),
    ]
}
#[cfg(test)] mod testes {
    use super::*;
    #[test] fn fala_vira_texto() {
        let v = amostras(&crate::cena::lingua::fala("Good morning. This is a test of the new office.", "en-US", 1.).unwrap()).unwrap(); let r = transcreve(&v, "en-US").unwrap(); let t = r.iter().map(|x| k::t(x, "t").to_lowercase()).collect::<Vec<_>>().join(" "); assert!(t.contains("morning") || t.contains("test"), "{t}"); assert!(k::n(&r[0], "fim").unwrap() > k::n(&r[0], "ini").unwrap()); let l = vtt(&r); assert!(l.starts_with("WEBVTT\n") && l.contains(" --> "));
        assert!(transcreve(&vec![0; 16000], "en-US").unwrap().is_empty()); assert!(transcreve(&v, "xx").is_err());
    }
    #[test] fn ritmo_da_fala() {
        let f = |t: &str, v: f64| amostras(&crate::cena::lingua::fala(t, "pt", v).unwrap()).unwrap(); let t = "Bom dia a todos. Hoje vamos falar das vendas do trimestre e do plano para o ano que vem, com calma e com exemplos."; let (a, b) = (analisa(&f(t, 0.8)), analisa(&f(t, 2.))); let g = |v: &Value, c: &str| k::n(v, c).unwrap(); assert!(g(&b, "porMinuto") > g(&a, "porMinuto") * 1.3, "{a} {b}"); assert!(g(&a, "porMinuto") > 60. && g(&a, "porMinuto") < 260., "{a}"); assert!(g(&a, "tom") > 80. && g(&a, "tom") < 350., "{a}");
        let mut v = f("Primeira parte.", 1.); v.extend(vec![0; 48000]); v.extend(f("Segunda parte.", 1.)); let r = analisa(&v); assert_eq!(k::lista(&r["pausas"]).len(), 1, "{r}"); assert!(k::n(&r["pausas"][0], "dur").unwrap() > 2.5); assert_eq!(analisa(&vec![0; 32000])["falando"], 0);
    }
}
