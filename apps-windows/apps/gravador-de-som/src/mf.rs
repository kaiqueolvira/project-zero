//! Media Foundation do Windows: lê e grava M4A, MP3, WMA e FLAC. Só arquivos locais.

use std::path::Path;
use std::sync::OnceLock;

use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::core::{GUID, HSTRING, Interface};

use crate::dsp::Quadro;
use crate::fonte::{Fonte, para_estereo};
use crate::formato::Formato;
use crate::wav::EscritorWav;

type Res<T> = windows_core::Result<T>;

/// Prepara esta thread (COM) e o Media Foundation (uma vez por programa). Não chame na
/// thread da interface.
pub fn iniciar() {
    static MF: OnceLock<()> = OnceLock::new();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    MF.get_or_init(|| unsafe {
        if let Err(e) = MFStartup(MF_VERSION, MFSTARTUP_FULL) {
            eprintln!("Media Foundation indisponível: {e}");
        }
    });
}

fn erro(e: windows_core::Error) -> String {
    let c = e.code();
    match c.0 as u32 {
        0x8007_0070 | 0x8007_0027 => crate::sistema::DISCO_CHEIO.into(),
        0x8007_0005 => "o Windows não deixou mexer nesse arquivo ou pasta".into(),
        0x8007_0020 => "o arquivo está aberto em outro programa".into(),
        0x8007_0002 | 0x8007_0003 => "o arquivo não existe mais".into(),
        _ if c == MF_E_UNSUPPORTED_BYTESTREAM_TYPE || c == MF_E_TOPO_CODEC_NOT_FOUND || c == MF_E_INVALIDSTREAMNUMBER => {
            "o arquivo não é de som ou o Windows não sabe ler esse tipo".into()
        }
        n => {
            let m = e.message();
            if m.is_empty() { format!("o Windows não conseguiu tratar o arquivo (código {n:#010x})") } else { m }
        }
    }
}

// ---------------------------------------------------------------- leitura

const TODAS: u32 = MF_SOURCE_READER_ALL_STREAMS.0 as u32;
const SOM: u32 = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;

pub struct SomMf {
    r: IMFSourceReader,
    taxa: u32,
    canais: usize,
    dur: f64,
    alvo: Option<f64>,
    falhou: bool,
}

// O leitor do Media Foundation é livre de thread (criado em MTA e sem janela).
unsafe impl Send for SomMf {}

impl SomMf {
    pub fn abrir(p: &Path) -> Result<Self, String> {
        iniciar();
        (|| unsafe {
            let r = MFCreateSourceReaderFromURL(&HSTRING::from(p.as_os_str()), None)?;
            r.SetStreamSelection(TODAS, false)?;
            r.SetStreamSelection(SOM, true)?;
            let t = MFCreateMediaType()?;
            t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
            t.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_Float)?;
            r.SetCurrentMediaType(SOM, None, &t)?;
            let dur = r
                .GetPresentationAttribute(MF_SOURCE_READER_MEDIASOURCE.0 as u32, &MF_PD_DURATION)
                .ok()
                .and_then(|v| u64::try_from(&v).ok())
                .map_or(0.0, |d| d as f64 / 1e7);
            let mut s = SomMf { r, taxa: 48000, canais: 2, dur, alvo: None, falhou: false };
            s.formato()?;
            Ok::<_, windows_core::Error>(s)
        })()
        .map_err(erro)
    }

    fn formato(&mut self) -> Res<()> {
        unsafe {
            let t = self.r.GetCurrentMediaType(SOM)?;
            self.taxa = t.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)?.clamp(1000, 768_000);
            self.canais = t.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)?.min(32) as usize;
        }
        Ok(())
    }
}

impl Fonte for SomMf {
    fn taxa(&self) -> u32 {
        self.taxa
    }
    fn canais(&self) -> u16 {
        self.canais.clamp(1, 2) as u16
    }
    fn duracao(&self) -> f64 {
        self.dur
    }
    fn ler(&mut self, sai: &mut Vec<Quadro>) -> bool {
        unsafe {
            loop {
                let (mut fl, mut ts, mut am) = (0u32, 0i64, None);
                if self.r.ReadSample(SOM, 0, None, Some(&mut fl), Some(&mut ts), Some(&mut am)).is_err() || fl & MF_SOURCE_READERF_ERROR.0 as u32 != 0 {
                    self.falhou = true;
                    return false;
                }
                if fl & MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0 as u32 != 0 {
                    let _ = self.formato();
                }
                if let Some(am) = am {
                    let Ok(b) = am.ConvertToContiguousBuffer() else {
                        self.falhou = true;
                        return false;
                    };
                    let (mut p, mut n) = (std::ptr::null_mut(), 0u32);
                    if b.Lock(&mut p, None, Some(&mut n)).is_err() {
                        self.falhou = true;
                        return false;
                    }
                    let v: Vec<f32> = if p.is_null() {
                        Vec::new()
                    } else {
                        std::slice::from_raw_parts(p, n as usize).chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
                    };
                    let _ = b.Unlock();
                    let antes = sai.len();
                    para_estereo(&v, self.canais, sai);
                    if let Some(a) = self.alvo {
                        let n = sai.len() - antes;
                        let cortar = (((a - ts as f64 / 1e7) * self.taxa as f64).round().max(0.0) as usize).min(n);
                        sai.drain(antes..antes + cortar);
                        if cortar < n {
                            self.alvo = None;
                        }
                    }
                    return true;
                }
                if fl & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                    return false;
                }
            }
        }
    }
    fn ir(&mut self, secs: f64) {
        let v = PROPVARIANT::from((secs.max(0.0) * 1e7) as i64);
        if unsafe { self.r.SetCurrentPosition(&GUID::zeroed(), &v) }.is_ok() {
            self.alvo = Some(secs);
        }
    }
    fn falhou(&self) -> bool {
        self.falhou
    }
}

// ---------------------------------------------------------------- escrita

fn guid(f: Formato) -> GUID {
    match f {
        Formato::M4a => MFAudioFormat_AAC,
        Formato::Mp3 => MFAudioFormat_MP3,
        Formato::Wma => MFAudioFormat_WMAudioV8,
        Formato::Flac => MFAudioFormat_FLAC,
        Formato::Wav => MFAudioFormat_PCM,
    }
}

/// Pergunta ao codificador do Windows os tipos que ele aceita e pega o mais próximo.
fn tipo_saida(f: Formato, taxa: u32, canais: u16, kbps: u32) -> Res<IMFMediaType> {
    unsafe {
        let lista = MFTranscodeGetAudioOutputAvailableTypes(&guid(f), MFT_ENUM_FLAG_ALL.0 as u32, None)?;
        let mut melhor: Option<(u32, IMFMediaType)> = None;
        for i in 0..lista.GetElementCount()? {
            let Ok(t) = lista.GetElement(i).and_then(|e| e.cast::<IMFMediaType>()) else { continue };
            let v = |k: &GUID| t.GetUINT32(k).unwrap_or(0);
            if v(&MF_MT_AUDIO_NUM_CHANNELS) != canais as u32 || v(&MF_MT_AUDIO_SAMPLES_PER_SECOND) != taxa {
                continue;
            }
            let bits = v(&MF_MT_AUDIO_BITS_PER_SAMPLE);
            if f.sem_perdas() && bits != 0 && bits != 16 {
                continue;
            }
            let dif = if f.sem_perdas() { 0 } else { (v(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND) * 8 / 1000).abs_diff(kbps) };
            if melhor.as_ref().is_none_or(|(d, _)| dif < *d) {
                melhor = Some((dif, t));
            }
        }
        melhor.map(|m| m.1).ok_or_else(|| windows_core::Error::new(MF_E_INVALIDMEDIATYPE, "o Windows não tem este codificador"))
    }
}

fn tipo_pcm(taxa: u32, canais: u16) -> Res<IMFMediaType> {
    let c = canais as u32;
    unsafe {
        let t = MFCreateMediaType()?;
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        t.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)?;
        t.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, c)?;
        t.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, taxa)?;
        t.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
        t.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, c * 2)?;
        t.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, taxa * c * 2)?;
        t.SetUINT32(&MF_MT_ALL_SAMPLES_INDEPENDENT, 1)?;
        Ok(t)
    }
}

fn amostra(b: &[u8], quando: u64, dur: u64) -> Res<IMFSample> {
    unsafe {
        let m = MFCreateMemoryBuffer(b.len() as u32)?;
        let mut p = std::ptr::null_mut();
        m.Lock(&mut p, None, None)?;
        std::ptr::copy_nonoverlapping(b.as_ptr(), p, b.len());
        m.Unlock()?;
        m.SetCurrentLength(b.len() as u32)?;
        let a = MFCreateSample()?;
        a.AddBuffer(&m)?;
        a.SetSampleTime(quando as i64)?;
        a.SetSampleDuration(dur as i64)?;
        Ok(a)
    }
}

enum Tipo {
    Wav(EscritorWav),
    Mf { w: IMFSinkWriter, i: u32, feito: u64 },
}

/// Grava som em qualquer dos formatos. Sem `finalizar`, o arquivo fica incompleto: apague-o.
pub struct Escritor {
    t: Tipo,
    pub taxa: u32,
    canais: u16,
}

impl Escritor {
    /// O codificador pode não aceitar a taxa (usa 48 kHz: veja `taxa`) nem mono (usa estéreo).
    pub fn novo(p: &Path, f: Formato, taxa: u32, canais: u16, kbps: u32) -> Result<Escritor, String> {
        if f == Formato::Wav {
            let w = EscritorWav::criar(p, taxa, canais).map_err(|e| crate::sistema::erro_disco(&e))?;
            return Ok(Escritor { t: Tipo::Wav(w), taxa, canais });
        }
        iniciar();
        let mut ultimo = None;
        for (t, c) in [(taxa, canais), (48000, canais), (taxa, 2), (48000, 2)] {
            match tipo_saida(f, t, c, kbps) {
                Ok(tipo) => {
                    return (|| unsafe {
                        let w = MFCreateSinkWriterFromURL(&HSTRING::from(p.as_os_str()), None, None)?;
                        let i = w.AddStream(&tipo)?;
                        w.SetInputMediaType(i, &tipo_pcm(t, c)?, None)?;
                        w.BeginWriting()?;
                        Ok(Escritor { t: Tipo::Mf { w, i, feito: 0 }, taxa: t, canais: c })
                    })()
                    .map_err(erro);
                }
                Err(e) => ultimo = Some(erro(e)),
            }
        }
        Err(ultimo.unwrap_or_else(|| "o Windows não tem este codificador".into()))
    }

    pub fn escrever(&mut self, q: &[Quadro]) -> Result<(), String> {
        let n = |v: f32| (v * 32768.0).round().clamp(-32768.0, 32767.0) as i16;
        let v: Vec<i16> = if self.canais == 1 { q.iter().map(|s| n((s[0] + s[1]) * 0.5)).collect() } else { q.iter().flat_map(|s| s.map(n)).collect() };
        match &mut self.t {
            Tipo::Wav(w) => w.escrever(&v).map_err(|e| crate::sistema::erro_disco(&e)),
            Tipo::Mf { w, i, feito } => {
                for p in v.chunks(8192 * self.canais as usize) {
                    let k = (p.len() / self.canais as usize) as u64;
                    let b: Vec<u8> = p.iter().flat_map(|s| s.to_le_bytes()).collect();
                    let t = |q: u64| q * 10_000_000 / self.taxa as u64;
                    let a = amostra(&b, t(*feito), t(*feito + k) - t(*feito)).map_err(erro)?;
                    unsafe { w.WriteSample(*i, &a) }.map_err(erro)?;
                    *feito += k;
                }
                Ok(())
            }
        }
    }

    pub fn finalizar(self) -> Result<(), String> {
        match self.t {
            Tipo::Wav(w) => w.finalizar().map_err(|e| crate::sistema::erro_disco(&e)),
            Tipo::Mf { w, .. } => unsafe { w.Finalize() }.map_err(erro),
        }
    }
}

/// Formatos que este Windows grava de verdade: cada um codifica um pedacinho de silêncio.
pub fn disponiveis(pasta: &Path) -> Vec<Formato> {
    let _ = std::fs::create_dir_all(pasta);
    Formato::TODOS
        .into_iter()
        .filter(|f| {
            let p = pasta.join(format!("prova-{}.{}", std::process::id(), f.ext()));
            let _ = std::fs::remove_file(&p);
            let r = Escritor::novo(&p, *f, 48000, 2, 128).and_then(|mut e| {
                e.escrever(&vec![[0.0; 2]; 9600])?;
                e.finalizar()
            });
            let _ = std::fs::remove_file(&p);
            r.is_ok()
        })
        .collect()
}
