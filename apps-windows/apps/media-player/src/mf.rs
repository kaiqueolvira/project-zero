//! Media Foundation do Windows: abre o que o Windows sabe decodificar (vídeo e som), lista as
//! faixas de áudio e grava som em arquivo (cópia de CD). Só arquivos locais.

use std::path::Path;
use std::sync::OnceLock;

use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_CREATE_DEVICE_VIDEO_SUPPORT, D3D11_SDK_VERSION, D3D11CreateDevice, ID3D11Device,
    ID3D11Multithread,
};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::core::{GUID, HSTRING, Interface};

use crate::dsp::Quadro;
use crate::fonte::{Fonte, para_estereo};

type Res<T> = windows_core::Result<T>;

/// Prepara esta thread (COM) e o Media Foundation (uma vez por programa).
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

const TODAS: u32 = MF_SOURCE_READER_ALL_STREAMS.0 as u32;
const FONTE_MIDIA: u32 = MF_SOURCE_READER_MEDIASOURCE.0 as u32;
const VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
const FIM: u32 = MF_SOURCE_READERF_ENDOFSTREAM.0 as u32;
const ERRO: u32 = MF_SOURCE_READERF_ERROR.0 as u32;
const MUDOU: u32 = MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0 as u32;

fn leitor(caminho: &str, atr: Option<&IMFAttributes>) -> Res<IMFSourceReader> {
    unsafe { MFCreateSourceReaderFromURL(&HSTRING::from(caminho), atr) }
}

fn duracao(r: &IMFSourceReader) -> f64 {
    unsafe {
        r.GetPresentationAttribute(FONTE_MIDIA, &MF_PD_DURATION)
            .ok()
            .and_then(|v| u64::try_from(&v).ok())
            .map(|d| d as f64 / 1e7)
            .unwrap_or(0.0)
    }
}

fn posicionar(r: &IMFSourceReader, secs: f64) -> Res<()> {
    unsafe { r.SetCurrentPosition(&GUID::zeroed(), &PROPVARIANT::from((secs.max(0.0) * 1e7) as i64)) }
}

fn atributos(n: u32) -> Res<IMFAttributes> {
    let mut a = None;
    unsafe { MFCreateAttributes(&mut a, n)? };
    a.ok_or_else(windows_core::Error::empty)
}

// ---------------------------------------------------------------- faixas de áudio

#[derive(Clone, Debug, PartialEq)]
pub struct FaixaAudio {
    /// Número da faixa no arquivo (o que o Media Foundation usa).
    pub indice: u32,
    pub nome: String,
    /// É a que toca quando ninguém escolheu.
    pub padrao: bool,
}

/// Nomes em português dos idiomas mais comuns em arquivos de vídeo.
pub fn idioma(cod: &str) -> String {
    let c = cod.trim().to_ascii_lowercase();
    let base = c.split(['-', '_']).next().unwrap_or("");
    let n = match base {
        "pt" | "por" => {
            if c.ends_with("br") { "Português (Brasil)" } else { "Português" }
        }
        "en" | "eng" => "Inglês",
        "es" | "spa" => "Espanhol",
        "fr" | "fre" | "fra" => "Francês",
        "de" | "ger" | "deu" => "Alemão",
        "it" | "ita" => "Italiano",
        "ja" | "jpn" => "Japonês",
        "ko" | "kor" => "Coreano",
        "zh" | "chi" | "zho" => "Chinês",
        "ru" | "rus" => "Russo",
        "ar" | "ara" => "Árabe",
        "nl" | "dut" | "nld" => "Holandês",
        "pl" | "pol" => "Polonês",
        "" | "und" => "",
        _ => return cod.trim().to_string(),
    };
    n.to_string()
}

/// Faixas de áudio na ordem do arquivo: (índice no leitor, é a preferida).
///
/// Nos MP4 o Windows entrega as faixas de trás para a frente, e a preferida dele acaba sendo a
/// última (um comentário do diretor, por exemplo). Quem manda é a ordem escrita no arquivo.
fn audios(r: &IMFSourceReader, caminho: &str) -> Vec<(u32, bool)> {
    let mut v: Vec<(u32, bool, bool)> = Vec::new();
    unsafe {
        for i in 0..64u32 {
            let t = match r.GetNativeMediaType(i, 0) {
                Ok(t) => t,
                Err(e) if e.code() == MF_E_INVALIDSTREAMNUMBER => break,
                Err(_) => continue,
            };
            let som = t.GetMajorType().is_ok_and(|m| m == MFMediaType_Audio);
            v.push((i, som, r.GetStreamSelection(i).is_ok_and(|s| s.as_bool())));
        }
    }
    if let Some(t) = crate::legendas::mp4_trilhas(Path::new(caminho)) {
        if t.len() == v.len() && t.iter().rev().zip(&v).all(|(a, b)| a.0 == b.1) {
            v.reverse();
            for (a, b) in v.iter_mut().zip(&t) {
                a.2 = b.1;
            }
        }
    }
    v.into_iter().filter(|a| a.1).map(|(i, _, s)| (i, s)).collect()
}

/// Posição, entre os `audios`, da faixa que toca quando ninguém escolheu.
fn padrao(v: &[(u32, bool)]) -> usize {
    v.iter().position(|a| a.1).unwrap_or(0)
}

pub fn faixas_audio(caminho: &str) -> Vec<FaixaAudio> {
    iniciar();
    let Ok(r) = leitor(caminho, None) else { return Vec::new() };
    let lista = audios(&r, caminho);
    let p = padrao(&lista);
    let nome = |k: usize, i: u32| unsafe {
        let txt = |g: &GUID| r.GetPresentationAttribute(i, g).ok().map(|p| p.to_string()).unwrap_or_default();
        let mut partes = vec![format!("Faixa {}", k + 1)];
        for t in [idioma(&txt(&MF_SD_LANGUAGE)), txt(&MF_SD_STREAM_NAME)] {
            if !t.trim().is_empty() {
                partes.push(t.trim().to_string());
            }
        }
        let canais = r.GetNativeMediaType(i, 0).and_then(|t| t.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)).unwrap_or(0);
        match canais {
            1 => partes.push("mono".into()),
            2 => partes.push("estéreo".into()),
            6 => partes.push("5.1".into()),
            8 => partes.push("7.1".into()),
            _ => {}
        }
        partes.join(" · ")
    };
    lista.iter().enumerate().map(|(k, (i, _))| FaixaAudio { indice: *i, nome: nome(k, *i), padrao: k == p }).collect()
}

/// Dados do vídeo para a tela de propriedades.
pub fn detalhes_video(caminho: &str) -> Result<Vec<(String, String)>, String> {
    iniciar();
    let r = leitor(caminho, None).map_err(|e| e.message().to_string())?;
    let mut v = vec![("Duração".to_string(), crate::library::fmt_time(duracao(&r)))];
    unsafe {
        if let Ok(t) = r.GetNativeMediaType(VIDEO, 0) {
            if let Ok((w, h)) = t.GetUINT64(&MF_MT_FRAME_SIZE).map(par) {
                v.push(("Imagem".into(), format!("{w} × {h}")));
            }
            if let Ok((n, d)) = t.GetUINT64(&MF_MT_FRAME_RATE).map(par) {
                if d > 0 {
                    v.push(("Quadros por segundo".into(), format!("{:.2}", n as f64 / d as f64).replace('.', ",")));
                }
            }
            if let Ok(g) = t.GetGUID(&MF_MT_SUBTYPE) {
                let c = g.data1.to_le_bytes();
                if c.iter().all(|c| c.is_ascii_graphic()) {
                    v.push(("Codificação".into(), String::from_utf8_lossy(&c).into_owned()));
                }
            }
        }
    }
    for f in faixas_audio(caminho) {
        v.push(("Áudio".into(), f.nome));
    }
    Ok(v)
}

// ---------------------------------------------------------------- som

pub struct SomMf {
    r: IMFSourceReader,
    faixa: u32,
    taxa: u32,
    canais: usize,
    dur: f64,
    alvo: Option<f64>,
}

// O leitor do Media Foundation é livre de thread (criado em MTA e sem janela).
unsafe impl Send for SomMf {}

impl SomMf {
    /// `faixa`: número devolvido por `faixas_audio`; `None` é a padrão do arquivo.
    pub fn abrir(caminho: &str, faixa: Option<u32>) -> Result<Self, String> {
        iniciar();
        (|| unsafe {
            let r = leitor(caminho, None)?;
            let faixa = faixa.unwrap_or_else(|| {
                let v = audios(&r, caminho);
                v.get(padrao(&v)).map(|a| a.0).unwrap_or(MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32)
            });
            r.SetStreamSelection(TODAS, false)?;
            r.SetStreamSelection(faixa, true)?;
            let t = MFCreateMediaType()?;
            t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
            t.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_Float)?;
            r.SetCurrentMediaType(faixa, None, &t)?;
            let mut s = SomMf { dur: duracao(&r), r, faixa, taxa: 48000, canais: 2, alvo: None };
            s.formato()?;
            Ok::<_, windows_core::Error>(s)
        })()
        .map_err(|e| e.message().to_string())
    }

    fn formato(&mut self) -> Res<()> {
        unsafe {
            let t = self.r.GetCurrentMediaType(self.faixa)?;
            self.taxa = t.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)?.max(1);
            self.canais = t.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)? as usize;
        }
        Ok(())
    }
}

impl Fonte for SomMf {
    fn taxa(&self) -> u32 {
        self.taxa
    }
    fn duracao(&self) -> f64 {
        self.dur
    }
    fn ler(&mut self, sai: &mut Vec<Quadro>) -> bool {
        unsafe {
            loop {
                let (mut fl, mut ts, mut am) = (0u32, 0i64, None);
                if self.r.ReadSample(self.faixa, 0, None, Some(&mut fl), Some(&mut ts), Some(&mut am)).is_err() || fl & ERRO != 0 {
                    return false;
                }
                if fl & MUDOU != 0 {
                    let _ = self.formato();
                }
                if let Some(am) = am {
                    let Ok(b) = am.ConvertToContiguousBuffer() else { return false };
                    let (mut p, mut n) = (std::ptr::null_mut(), 0u32);
                    if b.Lock(&mut p, None, Some(&mut n)).is_err() {
                        return false;
                    }
                    let antes = sai.len();
                    // O buffer do Windows vem alinhado; a cópia por bytes não depende disso.
                    let bytes = std::slice::from_raw_parts(p, n as usize);
                    let v: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
                    let _ = b.Unlock();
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
                if fl & FIM != 0 {
                    return false;
                }
            }
        }
    }
    fn ir(&mut self, secs: f64) {
        if posicionar(&self.r, secs).is_ok() {
            self.alvo = Some(secs);
        }
    }
}

// ---------------------------------------------------------------- imagem

pub struct Imagem {
    pub pts: f64,
    amostra: IMFSample,
}

pub struct LeitorVideo {
    r: IMFSourceReader,
    pub dur: f64,
    /// Tamanho entregue (já com a proporção dos pixels aplicada).
    pub w: u32,
    pub h: u32,
    passo: i32,
    pub placa: bool,
    _d3d: Option<IMFDXGIDeviceManager>,
}

unsafe impl Send for LeitorVideo {}

/// Maior largura entregue à interface.
const MAX_W: u32 = 1920;

fn gerenciador() -> Res<IMFDXGIDeviceManager> {
    unsafe {
        let mut dev: Option<ID3D11Device> = None;
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_VIDEO_SUPPORT | D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut dev),
            None,
            None,
        )?;
        let dev = dev.ok_or_else(windows_core::Error::empty)?;
        let _ = dev.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);
        let (mut senha, mut g) = (0u32, None);
        MFCreateDXGIDeviceManager(&mut senha, &mut g)?;
        let g = g.ok_or_else(windows_core::Error::empty)?;
        g.ResetDevice(&dev, senha)?;
        Ok(g)
    }
}

fn par(v: u64) -> (u32, u32) {
    ((v >> 32) as u32, v as u32)
}

impl LeitorVideo {
    /// Tenta com a placa de vídeo; se não der, decodifica no processador.
    pub fn abrir(caminho: &str, placa: bool) -> Result<Self, String> {
        iniciar();
        if placa {
            if let Ok(v) = gerenciador().and_then(|g| Self::novo(caminho, Some(g))) {
                return Ok(v);
            }
        }
        Self::novo(caminho, None).map_err(|e| e.message().to_string())
    }

    fn novo(caminho: &str, g: Option<IMFDXGIDeviceManager>) -> Res<Self> {
        unsafe {
            let a = atributos(3)?;
            a.SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)?;
            if let Some(g) = &g {
                a.SetUnknown(&MF_SOURCE_READER_D3D_MANAGER, g)?;
                a.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
            }
            let r = leitor(caminho, Some(&a))?;
            r.SetStreamSelection(TODAS, false)?;
            r.SetStreamSelection(VIDEO, true)?;
            let nat = r.GetNativeMediaType(VIDEO, 0)?;
            let (nw, nh) = par(nat.GetUINT64(&MF_MT_FRAME_SIZE)?);
            // Só a parte visível (1080p costuma vir com 1088 linhas).
            let (mut vw, mut vh) = (nw, nh);
            let mut area = MFVideoArea::default();
            let bytes = std::slice::from_raw_parts_mut(&mut area as *mut _ as *mut u8, size_of::<MFVideoArea>());
            if nat.GetBlob(&MF_MT_MINIMUM_DISPLAY_APERTURE, bytes, None).is_ok() && area.Area.cx > 0 && area.Area.cy > 0 {
                (vw, vh) = (area.Area.cx as u32, area.Area.cy as u32);
            }
            let (px, py) = nat.GetUINT64(&MF_MT_PIXEL_ASPECT_RATIO).map(par).unwrap_or((1, 1));
            let mut w = if px > 0 && py > 0 { (vw as u64 * px as u64 / py as u64) as u32 } else { vw };
            let mut h = vh;
            if w > MAX_W {
                h = (h as u64 * MAX_W as u64 / w as u64) as u32;
                w = MAX_W;
            }
            // Vídeo de celular gravado de lado: o Windows já entrega a imagem em pé, mas dentro
            // do tamanho pedido; sem trocar os lados viria pequena, com faixas pretas.
            if nat.GetUINT32(&MF_MT_VIDEO_ROTATION).unwrap_or(0) % 180 == 90 {
                (w, h) = (h, w);
            }
            let (w, h) = ((w & !1).max(2), (h & !1).max(2));
            let t = MFCreateMediaType()?;
            t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            t.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
            t.SetUINT64(&MF_MT_FRAME_SIZE, ((w as u64) << 32) | h as u64)?;
            t.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1 << 32) | 1)?;
            t.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
            r.SetCurrentMediaType(VIDEO, None, &t)?;
            let mut v = LeitorVideo { dur: duracao(&r), r, w, h, passo: w as i32 * 4, placa: g.is_some(), _d3d: g };
            v.formato()?;
            Ok(v)
        }
    }

    fn formato(&mut self) -> Res<()> {
        unsafe {
            let t = self.r.GetCurrentMediaType(VIDEO)?;
            (self.w, self.h) = par(t.GetUINT64(&MF_MT_FRAME_SIZE)?);
            self.passo = t.GetUINT32(&MF_MT_DEFAULT_STRIDE).map(|v| v as i32).unwrap_or(self.w as i32 * 4);
        }
        Ok(())
    }

    /// `Ok(None)` no fim do arquivo.
    pub fn proxima(&mut self) -> Result<Option<Imagem>, String> {
        unsafe {
            loop {
                let (mut fl, mut ts, mut am) = (0u32, 0i64, None);
                self.r
                    .ReadSample(VIDEO, 0, None, Some(&mut fl), Some(&mut ts), Some(&mut am))
                    .map_err(|e| e.message().to_string())?;
                if fl & ERRO != 0 {
                    return Err("o decodificador parou".into());
                }
                if fl & MUDOU != 0 {
                    let _ = self.formato();
                }
                if let Some(amostra) = am {
                    return Ok(Some(Imagem { pts: ts as f64 / 1e7, amostra }));
                }
                if fl & FIM != 0 {
                    return Ok(None);
                }
            }
        }
    }

    pub fn ir(&mut self, secs: f64) {
        let _ = posicionar(&self.r, secs);
    }

    /// Copia os pixels para RGBA, linha a linha, de cima para baixo.
    pub fn pixels(&self, im: &Imagem) -> Option<Vec<u8>> {
        let (w, h) = (self.w as usize, self.h as usize);
        let mut out = vec![0u8; w * h * 4];
        let copiar = |out: &mut [u8], linha0: *const u8, passo: isize| unsafe {
            for (y, d) in out.chunks_exact_mut(w * 4).enumerate() {
                let s = std::slice::from_raw_parts(linha0.offset(passo * y as isize), w * 4);
                for (dp, sp) in d.chunks_exact_mut(4).zip(s.chunks_exact(4)) {
                    dp.copy_from_slice(&[sp[2], sp[1], sp[0], 255]);
                }
            }
        };
        unsafe {
            let b = if im.amostra.GetBufferCount().ok()? == 1 { im.amostra.GetBufferByIndex(0).ok()? } else { im.amostra.ConvertToContiguousBuffer().ok()? };
            if let Ok(b2) = b.cast::<IMF2DBuffer>() {
                let (mut p, mut passo) = (std::ptr::null_mut(), 0i32);
                if b2.Lock2D(&mut p, &mut passo).is_ok() {
                    copiar(&mut out, p, passo as isize);
                    let _ = b2.Unlock2D();
                    return Some(out);
                }
            }
            let (mut p, mut n) = (std::ptr::null_mut(), 0u32);
            b.Lock(&mut p, None, Some(&mut n)).ok()?;
            let passo = self.passo.unsigned_abs() as usize;
            let cabe = n as usize >= passo * (h - 1) + w * 4;
            if cabe {
                if self.passo < 0 {
                    copiar(&mut out, p.add(passo * (h - 1)), -(passo as isize));
                } else {
                    copiar(&mut out, p, passo as isize);
                }
            }
            let _ = b.Unlock();
            cabe.then_some(out)
        }
    }
}

// ---------------------------------------------------------------- gravar som

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Formato {
    Aac,
    Flac,
    Alac,
    Wma,
    Wav,
    /// Só para criar arquivos de teste.
    #[cfg(test)]
    Mp3,
}

impl Formato {
    pub const TODOS: [Formato; 5] = [Formato::Aac, Formato::Flac, Formato::Alac, Formato::Wma, Formato::Wav];
    pub fn ext(self) -> &'static str {
        match self {
            Formato::Aac | Formato::Alac => "m4a",
            Formato::Flac => "flac",
            Formato::Wma => "wma",
            Formato::Wav => "wav",
            #[cfg(test)]
            Formato::Mp3 => "mp3",
        }
    }
    fn guid(self) -> GUID {
        match self {
            Formato::Aac => MFAudioFormat_AAC,
            Formato::Alac => MFAudioFormat_ALAC,
            Formato::Flac => MFAudioFormat_FLAC,
            Formato::Wma => MFAudioFormat_WMAudioV8,
            Formato::Wav => MFAudioFormat_PCM,
            #[cfg(test)]
            Formato::Mp3 => MFAudioFormat_MP3,
        }
    }
}

/// Grava PCM de 16 bits estéreo. `prox` devolve blocos até `None`; `Err` cancela.
pub fn gravar(
    destino: &Path,
    f: Formato,
    taxa: u32,
    kbps: u32,
    mut prox: impl FnMut() -> Result<Option<Vec<u8>>, String>,
) -> Result<(), String> {
    if f == Formato::Wav {
        return gravar_wav(destino, taxa, prox);
    }
    iniciar();
    let erro = |e: windows_core::Error| e.message().to_string();
    unsafe {
        let w = MFCreateSinkWriterFromURL(&HSTRING::from(destino.as_os_str()), None, None).map_err(erro)?;
        let sai = tipo_saida(f, taxa, kbps).map_err(erro)?;
        let i = w.AddStream(&sai).map_err(erro)?;
        w.SetInputMediaType(i, &tipo_pcm(taxa).map_err(erro)?, None).map_err(erro)?;
        w.BeginWriting().map_err(erro)?;
        let mut feito = 0u64;
        while let Some(b) = prox()? {
            let q = b.len() as u64 / 4;
            if q == 0 {
                continue;
            }
            let a = amostra(&b, feito * 10_000_000 / taxa as u64, q * 10_000_000 / taxa as u64).map_err(erro)?;
            w.WriteSample(i, &a).map_err(erro)?;
            feito += q;
        }
        w.Finalize().map_err(erro)
    }
}

pub fn tipo_pcm(taxa: u32) -> Res<IMFMediaType> {
    unsafe {
        let t = MFCreateMediaType()?;
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        t.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)?;
        t.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 2)?;
        t.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, taxa)?;
        t.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
        t.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 4)?;
        t.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, taxa * 4)?;
        t.SetUINT32(&MF_MT_ALL_SAMPLES_INDEPENDENT, 1)?;
        Ok(t)
    }
}

pub fn amostra(b: &[u8], quando: u64, dur: u64) -> Res<IMFSample> {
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

/// Pergunta ao codificador do Windows os formatos que ele aceita e pega o mais próximo.
fn tipo_saida(f: Formato, taxa: u32, kbps: u32) -> Res<IMFMediaType> {
    unsafe {
        let sem_perda = matches!(f, Formato::Flac | Formato::Alac);
        let lista = MFTranscodeGetAudioOutputAvailableTypes(&f.guid(), MFT_ENUM_FLAG_ALL.0 as u32, None)?;
        let mut melhor: Option<(u32, IMFMediaType)> = None;
        for i in 0..lista.GetElementCount()? {
            let Ok(t) = lista.GetElement(i).and_then(|e| e.cast::<IMFMediaType>()) else { continue };
            let v = |k: &GUID| t.GetUINT32(k).unwrap_or(0);
            if v(&MF_MT_AUDIO_NUM_CHANNELS) != 2 || v(&MF_MT_AUDIO_SAMPLES_PER_SECOND) != taxa {
                continue;
            }
            let bits = v(&MF_MT_AUDIO_BITS_PER_SAMPLE);
            if sem_perda && bits != 0 && bits != 16 {
                continue;
            }
            let dif = if sem_perda { 0 } else { (v(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND) * 8 / 1000).abs_diff(kbps) };
            if melhor.as_ref().is_none_or(|(d, _)| dif < *d) {
                melhor = Some((dif, t));
            }
        }
        melhor.map(|m| m.1).ok_or_else(|| windows_core::Error::new(MF_E_INVALIDMEDIATYPE, "O Windows não tem este codificador"))
    }
}

fn gravar_wav(destino: &Path, taxa: u32, mut prox: impl FnMut() -> Result<Option<Vec<u8>>, String>) -> Result<(), String> {
    use std::io::{Seek, SeekFrom, Write};
    let e = |e: std::io::Error| e.to_string();
    let mut a = std::io::BufWriter::new(std::fs::File::create(destino).map_err(e)?);
    let cab = |n: u32| {
        let mut c = Vec::with_capacity(44);
        c.extend_from_slice(b"RIFF");
        c.extend_from_slice(&(36 + n).to_le_bytes());
        c.extend_from_slice(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
        c.extend_from_slice(&taxa.to_le_bytes());
        c.extend_from_slice(&(taxa * 4).to_le_bytes());
        c.extend_from_slice(b"\x04\0\x10\0data");
        c.extend_from_slice(&n.to_le_bytes());
        c
    };
    a.write_all(&cab(0)).map_err(e)?;
    let mut n = 0u32;
    while let Some(b) = prox()? {
        n = n.checked_add(b.len() as u32).filter(|n| *n < u32::MAX - 64).ok_or("arquivo WAV grande demais")?;
        a.write_all(&b).map_err(e)?;
    }
    a.seek(SeekFrom::Start(0)).map_err(e)?;
    a.write_all(&cab(n)).map_err(e)?;
    a.flush().map_err(e)
}

// ---------------------------------------------------------------- mídia inventada para teste

#[cfg(test)]
pub mod sintetico {
    use super::*;

    pub fn pcm(q: &[Quadro]) -> Vec<u8> {
        q.iter().flat_map(|s| s.map(|v| (v.clamp(-1.0, 1.0) * 32767.0).round() as i16)).flat_map(|v| v.to_le_bytes()).collect()
    }

    pub fn som(p: &Path, f: Formato, taxa: u32, q: &[Quadro]) -> Result<(), String> {
        let b = pcm(q);
        let mut partes: Vec<Vec<u8>> = b.chunks(16384).map(|c| c.to_vec()).collect();
        partes.reverse();
        gravar(p, f, taxa, 192, move || Ok(partes.pop()))
    }

    /// MP4 (H.264 + uma faixa AAC por item de `sons`). A cor do quadro `i` vem de `cor(i, x, y)`.
    pub fn video(p: &Path, w: u32, h: u32, fps: u32, n: u32, giro: u32, sons: &[Vec<Quadro>], cor: impl Fn(u32, u32, u32) -> [u8; 3]) -> Result<(), String> {
        iniciar();
        (|| unsafe {
            let wr = MFCreateSinkWriterFromURL(&HSTRING::from(p.as_os_str()), None, None)?;
            let tipo = |sub: &GUID| -> Res<IMFMediaType> {
                let t = MFCreateMediaType()?;
                t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
                t.SetGUID(&MF_MT_SUBTYPE, sub)?;
                t.SetUINT64(&MF_MT_FRAME_SIZE, ((w as u64) << 32) | h as u64)?;
                t.SetUINT64(&MF_MT_FRAME_RATE, ((fps as u64) << 32) | 1)?;
                t.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1 << 32) | 1)?;
                t.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
                Ok(t)
            };
            let s = tipo(&MFVideoFormat_H264)?;
            s.SetUINT32(&MF_MT_AVG_BITRATE, 3_000_000)?;
            if giro != 0 {
                s.SetUINT32(&MF_MT_VIDEO_ROTATION, giro)?;
            }
            let iv = wr.AddStream(&s)?;
            let e = tipo(&MFVideoFormat_RGB32)?;
            e.SetUINT32(&MF_MT_DEFAULT_STRIDE, w * 4)?;
            wr.SetInputMediaType(iv, &e, None)?;
            let mut ia = Vec::new();
            for _ in sons {
                let i = wr.AddStream(&tipo_saida(Formato::Aac, 48000, 128)?)?;
                wr.SetInputMediaType(i, &tipo_pcm(48000)?, None)?;
                ia.push(i);
            }
            wr.BeginWriting()?;
            let dq = 10_000_000 / fps as u64;
            for i in 0..n {
                let mut b = Vec::with_capacity((w * h * 4) as usize);
                for y in 0..h {
                    for x in 0..w {
                        let c = cor(i, x, y);
                        b.extend_from_slice(&[c[2], c[1], c[0], 255]);
                    }
                }
                wr.WriteSample(iv, &amostra(&b, i as u64 * dq, dq)?)?;
                // Intercala o som para o arquivo ficar como os de verdade.
                let por = 48000 / fps as usize;
                for (s, ix) in sons.iter().zip(&ia) {
                    let parte = s.get(i as usize * por..((i as usize + 1) * por).min(s.len())).unwrap_or(&[]);
                    if !parte.is_empty() {
                        wr.WriteSample(*ix, &amostra(&pcm(parte), i as u64 * dq, dq)?)?;
                    }
                }
            }
            wr.Finalize()
        })()
        .map_err(|e| e.message().to_string())
    }
}
