//! Aparar um vídeo e exportar um pedaço como GIF. O original nunca é alterado: sai sempre um
//! arquivo novo. Quando o começo cai num quadro-chave (o caso de cortar só o fim), o vídeo é
//! copiado sem recodificar; senão é recodificado, para o corte ficar exato.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use image::RgbaImage;
use windows::Win32::Media::MediaFoundation::*;
use windows::core::HSTRING;

use crate::video::{MfGuard, Mp4Writer, Quadros, buscar};

const S: i64 = 10_000_000;
/// Limite do original.
pub const GIF_MAX: i64 = 30 * S;

/// Andamento (0 a 100) e pedido de cancelar.
#[derive(Default)]
pub struct Andamento {
    pub feito: AtomicU32,
    pub cancelar: AtomicBool,
}

impl Andamento {
    fn marca(&self, agora: i64, total: i64) -> Result<(), String> {
        self.feito.store((agora.max(0) * 100 / total.max(1)).min(99) as u32, Ordering::Relaxed);
        if self.cancelar.load(Ordering::Relaxed) { Err(CANCELADO.into()) } else { Ok(()) }
    }
}

pub const CANCELADO: &str = "cancelado";

fn falha(e: windows::core::Error) -> String {
    e.message()
}

/// Corta `ini..fim` (100 ns) de `origem` para `destino`. Devolve `true` se saiu sem recodificar.
pub fn aparar(origem: &Path, destino: &Path, ini: i64, fim: i64, an: &Andamento) -> Result<bool, String> {
    let _mf = MfGuard::new().map_err(falha)?;
    if fim - ini < S / 10 {
        return Err("o trecho escolhido é curto demais".into());
    }
    let mut copia = false;
    crate::sistema::gravar_trocando(destino, |tmp| {
        copia = copiar(origem, tmp, ini, fim, an)?;
        if !copia {
            let _ = std::fs::remove_file(tmp);
            recodificar(origem, tmp, ini, fim, an)?;
        }
        Ok(())
    })?;
    Ok(copia)
}

/// Cópia direta dos dados comprimidos. `Ok(false)` = não dá para cortar assim sem perder a exatidão.
fn copiar(origem: &Path, destino: &Path, ini: i64, fim: i64, an: &Andamento) -> Result<bool, String> {
    unsafe {
        let reader = MFCreateSourceReaderFromURL(&HSTRING::from(origem.as_os_str()), None).map_err(falha)?;
        let mut attrs: Option<IMFAttributes> = None;
        MFCreateAttributes(&mut attrs, 1).map_err(falha)?;
        let attrs = attrs.unwrap();
        attrs.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_MPEG4).map_err(falha)?;
        let Ok(writer) = MFCreateSinkWriterFromURL(&HSTRING::from(destino.as_os_str()), None, &attrs) else { return Ok(false) };
        // Faixas: (posição no arquivo novo, é vídeo).
        let mut faixas = Vec::new();
        for i in 0.. {
            let Ok(t) = reader.GetNativeMediaType(i, 0) else { break };
            let video = t.GetGUID(&MF_MT_MAJOR_TYPE).map_err(falha)? == MFMediaType_Video;
            let _ = reader.SetStreamSelection(i, true);
            let liga = || -> windows::core::Result<u32> {
                reader.SetCurrentMediaType(i, None, &t)?;
                let n = writer.AddStream(&t)?;
                writer.SetInputMediaType(n, &t, None)?;
                Ok(n)
            };
            match liga() {
                Ok(n) => faixas.push((n, video)),
                Err(_) => return Ok(false),
            }
        }
        if !faixas.iter().any(|f| f.1) || writer.BeginWriting().is_err() {
            return Ok(false);
        }
        if ini > 0 && buscar(&reader, ini).is_err() {
            return Ok(false);
        }
        let mut base = None;
        let mut espera = Vec::new();
        let mut antes = i64::MIN;
        let mut abertas = faixas.len();
        while abertas > 0 {
            let (mut qual, mut flags, mut ts) = (0u32, 0u32, 0i64);
            let mut am: Option<IMFSample> = None;
            reader
                .ReadSample(MF_SOURCE_READER_ANY_STREAM.0 as u32, 0, Some(&mut qual), Some(&mut flags), Some(&mut ts), Some(&mut am))
                .map_err(falha)?;
            let (n, video) = *faixas.get(qual as usize).ok_or("faixa desconhecida")?;
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                abertas -= 1;
            }
            let Some(am) = am else { continue };
            if ts >= fim {
                // Esta faixa já passou do fim.
                if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 == 0 {
                    abertas -= 1;
                    let _ = reader.SetStreamSelection(qual, false);
                }
                continue;
            }
            if video {
                if base.is_none() {
                    let chave = am.GetUINT32(&MFSampleExtension_CleanPoint).unwrap_or(0) != 0;
                    // O começo tem de cair no próprio quadro-chave (folga de um quadro).
                    if !chave || (ini - ts).abs() > S / 30 {
                        return Ok(false);
                    }
                    base = Some(ts);
                }
                // Quadros fora de ordem dependem de quadros futuros: cortar no meio estragaria o fim.
                if ts < antes {
                    return Ok(false);
                }
                antes = ts;
                an.marca(ts - ini, fim - ini)?;
            }
            espera.push((n, ts, am));
            if let Some(b) = base {
                for (n, ts, am) in espera.drain(..) {
                    // Áudio de antes do corte fica de fora.
                    if ts < b {
                        continue;
                    }
                    am.SetSampleTime(ts - b).map_err(falha)?;
                    if let Ok(d) = am.GetUINT64(&MFSampleExtension_DecodeTimestamp) {
                        let _ = am.SetUINT64(&MFSampleExtension_DecodeTimestamp, (d as i64 - b).max(0) as u64);
                    }
                    writer.WriteSample(n, &am).map_err(falha)?;
                }
            }
        }
        Ok(base.is_some() && writer.Finalize().is_ok())
    }
}

/// Áudio do arquivo já decodificado em PCM 16 bits.
struct Som {
    reader: IMFSourceReader,
    canais: u32,
    taxa: u32,
}

const PRIMEIRO_AUDIO: u32 = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;

impl Som {
    fn abrir(p: &Path, ini: i64) -> Option<Som> {
        unsafe {
            let reader = MFCreateSourceReaderFromURL(&HSTRING::from(p.as_os_str()), None).ok()?;
            reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false).ok()?;
            reader.SetStreamSelection(PRIMEIRO_AUDIO, true).ok()?;
            let t = MFCreateMediaType().ok()?;
            t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio).ok()?;
            t.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM).ok()?;
            t.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16).ok()?;
            reader.SetCurrentMediaType(PRIMEIRO_AUDIO, None, &t).ok()?;
            let t = reader.GetCurrentMediaType(PRIMEIRO_AUDIO).ok()?;
            let (canais, taxa) = (t.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS).ok()?, t.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND).ok()?);
            if ini > 0 {
                buscar(&reader, ini).ok()?;
            }
            Some(Som { reader, canais, taxa })
        }
    }

    fn proximo(&self) -> Result<Option<(i64, Vec<i16>)>, String> {
        unsafe {
            loop {
                let (mut flags, mut ts) = (0u32, 0i64);
                let mut am: Option<IMFSample> = None;
                self.reader.ReadSample(PRIMEIRO_AUDIO, 0, None, Some(&mut flags), Some(&mut ts), Some(&mut am)).map_err(falha)?;
                if let Some(am) = am {
                    let b = am.ConvertToContiguousBuffer().map_err(falha)?;
                    let (mut p, mut n) = (std::ptr::null_mut(), 0u32);
                    b.Lock(&mut p, None, Some(&mut n)).map_err(falha)?;
                    let v = std::slice::from_raw_parts(p, n as usize).chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect();
                    b.Unlock().map_err(falha)?;
                    return Ok(Some((ts, v)));
                }
                if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                    return Ok(None);
                }
            }
        }
    }
}

/// Parte de um bloco de som (que começa em `ts`) dentro de `ini..fim`: (tempo novo, amostras).
fn dentro(ts: i64, pcm: &[i16], canais: u32, taxa: u32, ini: i64, fim: i64) -> Option<(i64, &[i16])> {
    let c = canais.max(1) as usize;
    let n = pcm.len() / c;
    let quadro = |t: i64| ((t.max(0) as i128 * taxa as i128 + S as i128 / 2) / S as i128) as usize;
    let a = quadro(ini - ts).min(n);
    let b = quadro(fim - ts).min(n);
    (b > a).then(|| ((ts + a as i64 * S / taxa as i64 - ini).max(0), &pcm[a * c..b * c]))
}

fn recodificar(origem: &Path, destino: &Path, ini: i64, fim: i64, an: &Andamento) -> Result<(), String> {
    let q = Quadros::abrir(origem).map_err(falha)?;
    let som = Som::abrir(origem, ini);
    let fps = q.fps.round().clamp(1.0, 120.0) as u32;
    let w = Mp4Writer::new(destino, q.width & !1, q.height & !1, fps, som.as_ref().map(|s| (s.canais.min(2), s.taxa))).map_err(falha)?;
    if ini > 0 {
        q.ir_para(ini).map_err(falha)?;
    }
    let dur = S / fps as i64;
    let mut som = som.filter(|s| s.canais <= 2);
    // O som vai sempre um pouco à frente do vídeo: o gravador quer as faixas intercaladas.
    let mut som_ate = 0i64;
    let mut alguma = false;
    let mut manda_som = |ate: i64| -> Result<(), String> {
        while som_ate < ate {
            let Some(s) = &som else { return Ok(()) };
            let Some((ts, pcm)) = s.proximo()? else {
                som = None;
                return Ok(());
            };
            if ts >= fim {
                som = None;
                return Ok(());
            }
            if let Some((t, p)) = dentro(ts, &pcm, s.canais, s.taxa, ini, fim) {
                let d = p.len() as i64 / s.canais as i64 * S / s.taxa as i64;
                w.write_audio(p, t, d).map_err(falha)?;
                som_ate = t + d;
            }
        }
        Ok(())
    };
    while let Some((ts, am)) = q.proximo().map_err(falha)? {
        if ts >= fim {
            break;
        }
        // Depois de buscar vêm os quadros desde o quadro-chave: só servem para decodificar.
        if ts + dur / 2 < ini {
            continue;
        }
        let t = (ts - ini).max(0);
        manda_som(t + S / 5)?;
        w.write_video(&q.pixels(&am).map_err(falha)?, q.width as usize * 4, t, dur).map_err(falha)?;
        alguma = true;
        an.marca(t, fim - ini)?;
    }
    if !alguma {
        return Err("não há imagem no trecho escolhido".into());
    }
    manda_som(fim - ini)?;
    w.finish().map_err(falha)
}

/// Fechamentos do tempo em centésimos sem acumular erro (o GIF só conhece centésimos).
fn centesimos(i: i64, fps: u32) -> i64 {
    (i * 100 + fps as i64 / 2) / fps as i64
}

/// Lado maior e capricho das cores: 0 baixa, 1 média, 2 alta.
fn qualidade(q: i32) -> (u32, i32) {
    match q {
        0 => (480, 20),
        1 => (720, 10),
        _ => (1080, 4),
    }
}

/// Exporta `ini..fim` (no máximo 30 s) como GIF que repete sem parar.
pub fn gif(origem: &Path, destino: &Path, ini: i64, fim: i64, fps: u32, qual: i32, an: &Andamento) -> Result<(), String> {
    use image::codecs::gif::{GifEncoder, Repeat};
    let _mf = MfGuard::new().map_err(falha)?;
    let fps = fps.clamp(1, 50);
    let fim = fim.min(ini + GIF_MAX);
    let total = ((fim - ini) * fps as i64 / S).max(1);
    let (max, vel) = qualidade(qual);
    crate::sistema::gravar_trocando(destino, |tmp| {
        let q = Quadros::abrir(origem).map_err(falha)?;
        if ini > 0 {
            q.ir_para(ini).map_err(falha)?;
        }
        let k = (max as f32 / q.width.max(q.height) as f32).min(1.0);
        let (w, h) = (((q.width as f32 * k) as u32).max(1), ((q.height as f32 * k) as u32).max(1));
        let arq = std::io::BufWriter::new(std::fs::File::create(tmp).map_err(|e| e.to_string())?);
        let mut enc = GifEncoder::new_with_speed(arq, vel);
        enc.set_repeat(Repeat::Infinite).map_err(|e| e.to_string())?;
        // Quadro que está na tela e desde quando; quadro igual só estica o tempo do anterior.
        let mut tela: Option<(RgbaImage, i64)> = None;
        let mut solta = |tela: &mut Option<(RgbaImage, i64)>, ate: i64| -> Result<(), String> {
            let Some((img, de)) = tela.take() else { return Ok(()) };
            let cs = (centesimos(ate, fps) - centesimos(de, fps)).max(2) as u32;
            let f = image::Frame::from_parts(img, 0, 0, image::Delay::from_numer_denom_ms(cs * 10, 1));
            enc.encode_frame(f).map_err(|e| e.to_string())
        };
        let mut i = 0i64;
        let mut atual: Option<IMFSample> = None;
        while i < total {
            let alvo = ini + i * S / fps as i64;
            // Anda até o quadro que está na tela no instante `alvo`.
            let prox = q.proximo().map_err(falha)?;
            let acabou = prox.is_none();
            let ts = prox.as_ref().map_or(i64::MAX, |p| p.0);
            if ts <= alvo + S / 100 {
                atual = prox.map(|p| p.1);
                continue;
            }
            let novo = match atual.as_ref().or(prox.as_ref().map(|p| &p.1)) {
                Some(am) => q.imagem(am).map_err(falha)?.ok_or("quadro inválido")?,
                None => return Err("não há imagem no trecho escolhido".into()),
            };
            let novo = if k < 1.0 { image::imageops::thumbnail(&novo, w, h) } else { novo };
            if tela.as_ref().is_none_or(|(t, _)| *t != novo) {
                solta(&mut tela, i)?;
                tela = Some((novo, i));
            }
            // O mesmo quadro vale para todos os instantes até o próximo chegar.
            i += 1;
            while i < total && ini + i * S / (fps as i64) + S / 100 < ts {
                i += 1;
            }
            an.marca(i, total)?;
            if acabou {
                break;
            }
            atual = prox.map(|p| p.1);
        }
        solta(&mut tela, total)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::video::probe;
    use std::path::PathBuf;

    /// 4 s a 30 fps: a cor de fundo diz o tempo (verde = quadro × 2) e o som é um degrau.
    fn video_de_teste(nome: &str) -> PathBuf {
        let _mf = MfGuard::new().unwrap();
        let p = std::env::temp_dir().join(format!("captura-{nome}-{}.mp4", std::process::id()));
        let (w, h) = (320u32, 240u32);
        let g = Mp4Writer::new(&p, w, h, 30, Some((2, 48000))).unwrap();
        for i in 0..120i64 {
            let f: Vec<u8> = [40, (i * 2) as u8, 40, 255].repeat((w * h) as usize);
            g.write_video(&f, w as usize * 4, i * S / 30, S / 30).unwrap();
            g.write_audio(&vec![if i < 60 { 0 } else { 8000 }; 3200], i * S / 30, S / 30).unwrap();
        }
        g.finish().unwrap();
        p
    }

    fn verde(p: &Path, at: i64) -> i32 {
        probe(p, at).unwrap().frame.unwrap().get_pixel(160, 120)[1] as i32
    }

    #[test]
    fn apara_o_fim_sem_recodificar_e_o_meio_com_exatidao() {
        let p = video_de_teste("aparar");
        let _mf = MfGuard::new().unwrap();
        let d = p.with_extension("fim.mp4");
        let copia = aparar(&p, &d, 0, 2 * S, &Andamento::default()).unwrap();
        assert!(copia, "cortar só o fim não precisa recodificar");
        let i = probe(&d, 0).unwrap();
        assert!((i.duration - 2 * S).abs() < S / 5, "{}", i.duration);
        assert_eq!((i.width, i.height), (320, 240));
        assert!((verde(&d, S) - 60).abs() < 14, "{}", verde(&d, S));
        assert!(crate::video::audio_format(&d).is_some(), "o som vai junto");

        let m = p.with_extension("meio.mp4");
        aparar(&p, &m, S + S / 2, 3 * S, &Andamento::default()).unwrap();
        let i = probe(&m, 0).unwrap();
        assert!((i.duration - S * 3 / 2).abs() < S / 5, "{}", i.duration);
        // 1,5 s = quadro 45 = verde 90.
        assert!((verde(&m, 0) - 90).abs() < 14, "{}", verde(&m, 0));
        // O som muda de nível em 2 s do original = 0,5 s do aparado.
        let s = Som::abrir(&m, 0).unwrap();
        let (mut muda, mut n) = (None, 0usize);
        while let Some((_, v)) = s.proximo().unwrap() {
            if muda.is_none() && let Some(k) = v.iter().position(|a| *a > 4000) {
                muda = Some(n + k);
            }
            n += v.len();
        }
        let t = muda.expect("o som sumiu") as f32 / 2.0 / 48000.0;
        assert!((t - 0.5).abs() < 0.08, "som em {t} s");
        assert_eq!(verde(&p, 0) / 10, 0, "o original continua igual");
        for f in [&p, &d, &m] {
            let _ = std::fs::remove_file(f);
        }
    }

    #[test]
    fn exporta_gif_no_tempo_certo() {
        use image::AnimationDecoder;
        let p = video_de_teste("gif");
        let g = p.with_extension("gif");
        gif(&p, &g, S, 3 * S, 15, 0, &Andamento::default()).unwrap();
        let d = image::codecs::gif::GifDecoder::new(std::io::BufReader::new(std::fs::File::open(&g).unwrap())).unwrap();
        let q = d.into_frames().collect_frames().unwrap();
        let ms: u32 = q.iter().map(|f| f.delay().numer_denom_ms().0 / f.delay().numer_denom_ms().1).sum();
        assert!((1950..=2050).contains(&ms), "{ms} ms em {} quadros", q.len());
        assert!((25..=30).contains(&q.len()), "{}", q.len());
        let v = q[0].buffer().get_pixel(100, 100)[1] as i32;
        assert!((v - 60).abs() < 16, "começa em 1 s: {v}");

        let an = Andamento::default();
        an.cancelar.store(true, Ordering::Relaxed);
        let c = p.with_extension("cancelado.gif");
        assert_eq!(gif(&p, &c, 0, 4 * S, 10, 0, &an), Err(CANCELADO.into()));
        assert!(!c.exists());
        for f in [&p, &g] {
            let _ = std::fs::remove_file(f);
        }
    }

    #[test]
    fn contas_de_tempo() {
        let pcm: Vec<i16> = (0..20).collect();
        // 10 quadros estéreo a 10 Hz = 1 s; pega de 0,3 s a 0,6 s.
        assert_eq!(dentro(0, &pcm, 2, 10, 3 * S / 10, 6 * S / 10), Some((0, &pcm[6..12])));
        assert_eq!(dentro(S, &pcm, 2, 10, S / 2, 9 * S), Some((S / 2, &pcm[..])));
        assert_eq!(dentro(5 * S, &pcm, 2, 10, 0, S), None);
        assert_eq!((0..=15).map(|i| centesimos(i, 15)).next_back(), Some(100));
    }
}
