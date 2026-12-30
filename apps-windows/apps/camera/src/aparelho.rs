//! A câmera e o microfone de verdade, pelo Media Foundation, e a troca pela câmera de mentira.
//!
//! Em teste (`APPS_TESTE` ou testes automáticos) tudo aqui devolve o `sintetico`: as três portas
//! para o aparelho real (`enum_devices`, `abrir_real` e `Microfone::abrir_real`) têm cada uma a
//! sua trava, então nem um erro acima delas consegue ligar a câmera.

use std::collections::HashMap;

use windows::Win32::Foundation::E_ACCESSDENIED;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::core::{GUID, HRESULT, Interface, PWSTR};

use crate::arquivos::em_teste;
use crate::capture::CamState;
use crate::controles::{Aparelho, Controle, Guardado};
use crate::formats::{Format, FormatKey};
use crate::quadro::Quadro;
use crate::sintetico::{self, Cena, Falsa};

const VIDEO_STREAM: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
const AUDIO_STREAM: u32 = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;

/// Uma câmera encontrada.
pub struct Dispositivo {
    pub nome: String,
    pub link: String,
    ativar: Option<IMFActivate>,
}

/// Lista as câmeras. Com `cena`, só as de mentira.
pub fn cameras(cena: Option<&Cena>) -> Vec<Dispositivo> {
    if let Some(c) = cena {
        return if *c == Cena::SemCamera {
            vec![]
        } else {
            sintetico::NOMES.iter().map(|(n, l)| Dispositivo { nome: (*n).into(), link: (*l).into(), ativar: None }).collect()
        };
    }
    unsafe {
        enum_devices(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID)
            .into_iter()
            .enumerate()
            .map(|(i, a)| {
                let mut nome = get_string(&a, &MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME);
                if nome.is_empty() {
                    nome = format!("Câmera {}", i + 1);
                }
                let link = get_string(&a, &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK);
                Dispositivo { nome, link, ativar: Some(a) }
            })
            .collect()
    }
}

/// (nome, identificador) dos microfones. Listar não abre nem escuta nenhum.
pub fn microfones(cena: Option<&Cena>) -> Vec<(String, String)> {
    if cena.is_some() {
        return sintetico::MICROFONES.iter().map(|(n, l)| ((*n).into(), (*l).into())).collect();
    }
    unsafe {
        enum_devices(MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_AUDCAP_GUID)
            .iter()
            .map(|a| {
                (
                    get_string(a, &MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME),
                    get_string(a, &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_AUDCAP_ENDPOINT_ID),
                )
            })
            .filter(|(_, id)| !id.is_empty())
            .collect()
    }
}

pub struct Sessao {
    source: IMFMediaSource,
    reader: IMFSourceReader,
    link: String,
    /// Formatos nativos e o índice de cada um no leitor.
    formats: Vec<(Format, u32)>,
    current: Format,
    width: u32,
    height: u32,
    fps: (u32, u32),
    stride: i32,
    aparelho: Aparelho,
    /// Como cada ajuste mexido estava antes: volta ao fechar, para não atrapalhar outros apps.
    originais: HashMap<&'static str, Guardado>,
}

impl Drop for Sessao {
    fn drop(&mut self) {
        for (id, g) in self.originais.drain() {
            let _ = self.aparelho.definir(id, g);
        }
        unsafe {
            let _ = self.source.Shutdown();
        }
    }
}

/// Câmera aberta: a de verdade ou a de teste.
pub enum Camera {
    Real(Box<Sessao>),
    Falsa(Box<Falsa>),
}

impl Camera {
    /// Abre a câmera no formato que `querer` escolher entre os que ela oferece.
    pub fn abrir(
        d: &Dispositivo,
        indice: usize,
        cena: Option<&Cena>,
        querer: impl Fn(&str, &[Format]) -> Option<FormatKey>,
    ) -> Result<Camera, CamState> {
        let Some(cena) = cena else { return unsafe { abrir_real(d, querer) }.map(|s| Camera::Real(Box::new(s))).map_err(|e| classify(&e)) };
        match cena {
            Cena::SemCamera => return Err(CamState::NoCamera),
            Cena::Bloqueada => return Err(CamState::Denied),
            Cena::EmUso => return Err(CamState::InUse),
            _ => {}
        }
        let lista = sintetico::formatos();
        let f = querer(&d.link, &lista).and_then(|k| lista.iter().find(|f| f.key.same_as(&k)).cloned());
        Falsa::abrir(cena.clone(), indice, f.unwrap_or_else(|| lista[0].clone()))
            .map(|f| Camera::Falsa(Box::new(f)))
            .map_err(CamState::Failed)
    }

    pub fn link(&self) -> &str {
        match self {
            Camera::Real(s) => &s.link,
            Camera::Falsa(f) => &f.link,
        }
    }

    pub fn formatos(&self) -> Vec<Format> {
        match self {
            Camera::Real(s) => s.formats.iter().map(|(f, _)| f.clone()).collect(),
            Camera::Falsa(_) => sintetico::formatos(),
        }
    }

    pub fn atual(&self) -> Format {
        match self {
            Camera::Real(s) => s.current.clone(),
            Camera::Falsa(f) => f.atual.clone(),
        }
    }

    /// Largura, altura e quadros por segundo dos quadros entregues.
    pub fn medidas(&self) -> (u32, u32, (u32, u32)) {
        match self {
            Camera::Real(s) => (s.width, s.height, s.fps),
            Camera::Falsa(f) => (f.atual.key.width, f.atual.key.height, (f.atual.key.fps_num, f.atual.key.fps_den)),
        }
    }

    /// Troca o formato com a câmera ligada.
    pub fn aplicar_formato(&mut self, k: &FormatKey) -> Result<(), ()> {
        match self {
            Camera::Real(s) => unsafe { apply_format(s, k) }.map_err(|_| ()),
            Camera::Falsa(f) => {
                let novo = sintetico::formatos().into_iter().find(|x| x.key.same_as(k)).ok_or(())?;
                f.aplicar_formato(novo).map_err(|_| ())
            }
        }
    }

    pub fn controles(&self) -> Vec<Controle> {
        match self {
            Camera::Real(s) => s.aparelho.listar(),
            Camera::Falsa(f) => f.controles(),
        }
    }

    pub fn definir(&mut self, atual: &Controle, g: Guardado) -> Result<(), String> {
        let g = Guardado { valor: atual.ajustado(g.valor), auto: g.auto && atual.tem_auto };
        match self {
            Camera::Real(s) => {
                s.aparelho.definir(atual.id, g)?;
                s.originais.entry(atual.id).or_insert(atual.guardado());
                Ok(())
            }
            Camera::Falsa(f) => f.definir(atual.id, g),
        }
    }

    /// Espera o próximo quadro. `Ok(None)`: a câmera ainda não mandou nada.
    pub fn ler(&mut self, q: &mut Quadro) -> Result<Option<i64>, CamState> {
        let s = match self {
            Camera::Falsa(f) => return Ok(Some(f.ler(q))),
            Camera::Real(s) => s,
        };
        let (mut flags, mut ts) = (0u32, 0i64);
        let mut sample: Option<IMFSample> = None;
        unsafe { s.reader.ReadSample(VIDEO_STREAM, 0, None, Some(&mut flags), Some(&mut ts), Some(&mut sample)) }
            .map_err(|e| classify(&e))?;
        if flags & MF_SOURCE_READERF_ERROR.0 as u32 != 0 {
            return Err(CamState::Failed("A câmera parou de responder.".into()));
        }
        if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
            return Err(CamState::NoCamera);
        }
        let Some(sample) = sample else { return Ok(None) };
        let (w, h) = (s.width as usize, s.height as usize);
        let mut veio = false;
        let _ = unsafe {
            with_pixels(&sample, s, |scan0, pitch| {
                q.redimensionar(w, h);
                for (y, linha) in q.px.chunks_exact_mut(w * 4).enumerate() {
                    std::ptr::copy_nonoverlapping(scan0.offset(y as isize * pitch), linha.as_mut_ptr(), w * 4);
                }
                veio = true;
            })
        };
        Ok(veio.then_some(ts))
    }
}

/// Microfone aberto para gravar: o de verdade ou um tom inventado (nunca tocado).
pub enum Microfone {
    Real { source: IMFMediaSource, reader: IMFSourceReader, canais: u32, taxa: u32 },
    Falso { comeco: Option<std::time::Instant>, blocos: u64 },
}

// Criado num apartamento MTA e usado por uma thread de cada vez.
unsafe impl Send for Microfone {}

impl Drop for Microfone {
    fn drop(&mut self) {
        if let Microfone::Real { source, .. } = self {
            unsafe {
                let _ = source.Shutdown();
            }
        }
    }
}

impl Microfone {
    /// `id` vazio = o microfone padrão do Windows. `None` se não houver ou se foi recusado.
    pub fn abrir(id: &str, falso: bool) -> Option<Self> {
        if falso {
            return Some(Microfone::Falso { comeco: None, blocos: 0 });
        }
        unsafe { Self::abrir_real(id) }
    }

    pub fn formato(&self) -> (u32, u32) {
        match self {
            Microfone::Real { canais, taxa, .. } => (*canais, *taxa),
            Microfone::Falso { .. } => (1, 48000),
        }
    }

    unsafe fn abrir_real(id: &str) -> Option<Self> {
        if em_teste() {
            return None;
        }
        unsafe {
            let mut attrs: Option<IMFAttributes> = None;
            MFCreateAttributes(&mut attrs, 2).ok()?;
            let attrs = attrs?;
            attrs.SetGUID(&MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_AUDCAP_GUID).ok()?;
            if id.is_empty() {
                // 0 = eConsole: o microfone padrão do Windows.
                attrs.SetUINT32(&MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_AUDCAP_ROLE, 0).ok()?;
            } else {
                attrs
                    .SetString(
                        &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_AUDCAP_ENDPOINT_ID,
                        &windows::core::HSTRING::from(id),
                    )
                    .ok()?;
            }
            let source = MFCreateDeviceSource(&attrs).ok()?;
            let Ok(reader) = MFCreateSourceReaderFromMediaSource(&source, None) else {
                let _ = source.Shutdown();
                return None;
            };
            let canais = reader
                .GetNativeMediaType(AUDIO_STREAM, 0)
                .and_then(|t| t.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS))
                .unwrap_or(2)
                .clamp(1, 2);
            // O codificador AAC do Windows aceita 44,1 kHz ou 48 kHz, 16 bits.
            for taxa in [48000u32, 44100] {
                let ok = (|| -> windows::core::Result<()> {
                    let t = MFCreateMediaType()?;
                    t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
                    t.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)?;
                    t.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
                    t.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, taxa)?;
                    t.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, canais)?;
                    t.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, canais * 2)?;
                    t.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, taxa * canais * 2)?;
                    reader.SetCurrentMediaType(AUDIO_STREAM, None, &t)
                })();
                if ok.is_ok() {
                    return Some(Microfone::Real { source, reader, canais, taxa });
                }
            }
            let _ = source.Shutdown();
            None
        }
    }

    /// Próximo bloco de som. `Err` quando o microfone sumiu.
    pub fn ler(&mut self) -> Result<Option<(IMFSample, i64)>, ()> {
        match self {
            Microfone::Real { reader, .. } => {
                let (mut flags, mut ts) = (0u32, 0i64);
                let mut sample = None;
                unsafe { reader.ReadSample(AUDIO_STREAM, 0, None, Some(&mut flags), Some(&mut ts), Some(&mut sample)) }
                    .map_err(|_| ())?;
                if flags & (MF_SOURCE_READERF_ERROR.0 | MF_SOURCE_READERF_ENDOFSTREAM.0) as u32 != 0 {
                    return Err(());
                }
                Ok(sample.map(|s| (s, ts)))
            }
            Microfone::Falso { comeco, blocos } => {
                // Blocos de 20 ms de um tom baixo de 440 Hz.
                const N: u64 = 960;
                *blocos += 1;
                let fim = std::time::Duration::from_millis(20 * *blocos);
                // Como num microfone de verdade, o som só começa a correr na primeira leitura.
                std::thread::sleep(fim.saturating_sub(comeco.get_or_insert_with(std::time::Instant::now).elapsed()));
                let ini = (*blocos - 1) * N;
                let pcm: Vec<u8> = (ini..ini + N)
                    .flat_map(|i| ((i as f32 * 440.0 * std::f32::consts::TAU / 48000.0).sin() * 3000.0).to_le_i16())
                    .collect();
                amostra(&pcm, 200_000).map(|s| Some((s, (*blocos as i64 - 1) * 200_000))).map_err(|_| ())
            }
        }
    }
}

trait EmBytes {
    fn to_le_i16(self) -> [u8; 2];
}

impl EmBytes for f32 {
    fn to_le_i16(self) -> [u8; 2] {
        (self as i16).to_le_bytes()
    }
}

/// Amostra do Media Foundation com os bytes dados.
fn amostra(dados: &[u8], dur: i64) -> windows::core::Result<IMFSample> {
    unsafe {
        let b = MFCreateMemoryBuffer(dados.len() as u32)?;
        let mut p = std::ptr::null_mut();
        b.Lock(&mut p, None, None)?;
        std::ptr::copy_nonoverlapping(dados.as_ptr(), p, dados.len());
        b.Unlock()?;
        b.SetCurrentLength(dados.len() as u32)?;
        let s = MFCreateSample()?;
        s.AddBuffer(&b)?;
        s.SetSampleDuration(dur)?;
        Ok(s)
    }
}

/// Copia os pixels do quadro (BGRX) e chama `f(scan0, pitch)`.
unsafe fn with_pixels(sample: &IMFSample, s: &Sessao, f: impl FnOnce(*const u8, isize)) -> windows::core::Result<()> {
    unsafe {
        let buffer = sample.GetBufferByIndex(0)?;
        if let Ok(b2) = buffer.cast::<IMF2DBuffer>() {
            let mut scan0 = std::ptr::null_mut();
            let mut pitch = 0i32;
            if b2.Lock2D(&mut scan0, &mut pitch).is_ok() {
                if pitch.unsigned_abs() as usize >= s.width as usize * 4 {
                    f(scan0, pitch as isize);
                }
                let _ = b2.Unlock2D();
                return Ok(());
            }
        }
        let mut ptr = std::ptr::null_mut();
        let mut len = 0u32;
        buffer.Lock(&mut ptr, None, Some(&mut len))?;
        let stride = s.stride as isize;
        let needed = stride.unsigned_abs() * s.height as usize;
        if (len as usize) >= needed && stride.unsigned_abs() >= s.width as usize * 4 {
            let scan0 = if stride < 0 { ptr.add(needed - stride.unsigned_abs()) } else { ptr };
            f(scan0, stride);
        }
        let _ = buffer.Unlock();
        Ok(())
    }
}

unsafe fn enum_devices(kind: GUID) -> Vec<IMFActivate> {
    // Trava de baixo: em teste nenhum aparelho é sequer listado.
    if em_teste() {
        return Vec::new();
    }
    unsafe {
        let mut out = Vec::new();
        let mut attrs: Option<IMFAttributes> = None;
        if MFCreateAttributes(&mut attrs, 1).is_err() {
            return out;
        }
        let Some(attrs) = attrs else { return out };
        if attrs.SetGUID(&MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, &kind).is_err() {
            return out;
        }
        let mut list: *mut Option<IMFActivate> = std::ptr::null_mut();
        let mut count = 0u32;
        if MFEnumDeviceSources(&attrs, &mut list, &mut count).is_ok() && !list.is_null() {
            for i in 0..count as usize {
                if let Some(a) = (*list.add(i)).take() {
                    out.push(a);
                }
            }
            CoTaskMemFree(Some(list as *const _));
        }
        out
    }
}

unsafe fn get_string(attrs: &IMFAttributes, key: &GUID) -> String {
    unsafe {
        let mut p = PWSTR::null();
        let mut len = 0u32;
        if attrs.GetAllocatedString(key, &mut p, &mut len).is_ok() && !p.is_null() {
            let s = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as *const _));
            s
        } else {
            String::new()
        }
    }
}

fn split64(v: u64) -> (u32, u32) {
    ((v >> 32) as u32, v as u32)
}

fn subtype_name(g: &GUID) -> String {
    let known = [
        (MFVideoFormat_NV12, "NV12"),
        (MFVideoFormat_YUY2, "YUY2"),
        (MFVideoFormat_MJPG, "MJPG"),
        (MFVideoFormat_RGB24, "RGB24"),
        (MFVideoFormat_RGB32, "RGB32"),
        (MFVideoFormat_I420, "I420"),
        (MFVideoFormat_IYUV, "IYUV"),
        (MFVideoFormat_UYVY, "UYVY"),
        (MFVideoFormat_H264, "H264"),
        (MFVideoFormat_L8, "L8"),
    ];
    if let Some((_, n)) = known.iter().find(|(k, _)| k == g) {
        return (*n).to_string();
    }
    // Subtipos FOURCC: os 4 primeiros bytes são o código em ASCII.
    let fourcc = g.data1.to_le_bytes();
    if fourcc.iter().all(|c| c.is_ascii_alphanumeric() || *c == b' ') {
        String::from_utf8_lossy(&fourcc).trim().to_string()
    } else {
        format!("{:08X}", g.data1)
    }
}

/// Preferência de subtipo quando a mesma resolução e qps vêm em mais de um formato.
fn subtype_rank(name: &str) -> u32 {
    match name {
        "NV12" => 3,
        "YUY2" => 2,
        "MJPG" => 1,
        _ => 0,
    }
}

/// Lista os formatos nativos do leitor (com o índice de cada um).
unsafe fn native_formats(reader: &IMFSourceReader) -> Vec<(Format, u32)> {
    unsafe {
        let mut out = Vec::new();
        let mut i = 0u32;
        while let Ok(t) = reader.GetNativeMediaType(VIDEO_STREAM, i) {
            let index = i;
            i += 1;
            let Ok(size) = t.GetUINT64(&MF_MT_FRAME_SIZE) else { continue };
            let (width, height) = split64(size);
            let (fps_num, fps_den) = t.GetUINT64(&MF_MT_FRAME_RATE).map(split64).unwrap_or((30, 1));
            let (fps_num, fps_den) = if fps_num == 0 || fps_den == 0 { (30, 1) } else { (fps_num, fps_den) };
            if width == 0 || height == 0 {
                continue;
            }
            let subtype = subtype_name(&t.GetGUID(&MF_MT_SUBTYPE).unwrap_or_default());
            out.push((Format { key: FormatKey { width, height, fps_num, fps_den }, subtype }, index));
        }
        out
    }
}

/// Melhor formato nativo para `key` (o subtipo preferido entre os equivalentes).
fn pick_native(formats: &[(Format, u32)], key: &FormatKey) -> Option<(Format, u32)> {
    formats
        .iter()
        .filter(|(f, _)| f.key.same_as(key))
        .max_by_key(|(f, _)| subtype_rank(&f.subtype))
        .cloned()
}

/// Aplica o formato nativo `native` e pede a saída em RGB32. Atualiza o tamanho da sessão.
unsafe fn configure(
    reader: &IMFSourceReader,
    native: Option<u32>,
) -> windows::core::Result<(u32, u32, (u32, u32), i32)> {
    unsafe {
        if let Some(index) = native {
            let t = reader.GetNativeMediaType(VIDEO_STREAM, index)?;
            reader.SetCurrentMediaType(VIDEO_STREAM, None, &t)?;
        }
        let out = MFCreateMediaType()?;
        out.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        out.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
        reader.SetCurrentMediaType(VIDEO_STREAM, None, &out)?;
        let cur = reader.GetCurrentMediaType(VIDEO_STREAM)?;
        let (width, height) = split64(cur.GetUINT64(&MF_MT_FRAME_SIZE)?);
        let fps = cur.GetUINT64(&MF_MT_FRAME_RATE).map(split64).unwrap_or((30, 1));
        let fps = if fps.0 == 0 || fps.1 == 0 { (30, 1) } else { fps };
        let stride = cur.GetUINT32(&MF_MT_DEFAULT_STRIDE).map(|v| v as i32).unwrap_or(width as i32 * 4);
        Ok((width, height, fps, stride))
    }
}

unsafe fn abrir_real(
    dev: &Dispositivo,
    querer: impl Fn(&str, &[Format]) -> Option<FormatKey>,
) -> windows::core::Result<Sessao> {
    let ativar = dev.ativar.as_ref().filter(|_| !em_teste()).ok_or(windows::core::Error::from(E_ACCESSDENIED))?;
    unsafe {
        let source: IMFMediaSource = ativar.ActivateObject()?;
        let result = (|| -> windows::core::Result<Sessao> {
            let mut attrs: Option<IMFAttributes> = None;
            MFCreateAttributes(&mut attrs, 2)?;
            let attrs = attrs.unwrap();
            attrs.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1)?;
            let reader = MFCreateSourceReaderFromMediaSource(&source, &attrs)?;

            let formats = native_formats(&reader);
            let list: Vec<Format> = formats.iter().map(|(f, _)| f.clone()).collect();
            let want = querer(&dev.link, &list);
            let native = want.and_then(|k| pick_native(&formats, &k));
            // Se o formato escolhido falhar, tenta o padrão do driver.
            let (width, height, fps, stride) = match configure(&reader, native.as_ref().map(|(_, i)| *i)) {
                Ok(v) => v,
                Err(_) => configure(&reader, None)?,
            };
            let _ = reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false);
            reader.SetStreamSelection(VIDEO_STREAM, true)?;
            let current = native.map(|(f, _)| f).filter(|f| f.key.width == width && f.key.height == height).unwrap_or(
                Format {
                    key: FormatKey { width, height, fps_num: fps.0, fps_den: fps.1 },
                    subtype: "RGB32".into(),
                },
            );
            Ok(Sessao {
                aparelho: Aparelho::novo(&source),
                originais: HashMap::new(),
                source: source.clone(),
                reader,
                link: dev.link.clone(),
                formats,
                current,
                width,
                height,
                fps,
                stride,
            })
        })();
        if result.is_err() {
            let _ = source.Shutdown();
        }
        result
    }
}

/// Troca o formato com a câmera ligada, sem fechar o app nem a sessão.
unsafe fn apply_format(s: &mut Sessao, key: &FormatKey) -> windows::core::Result<()> {
    unsafe {
        let Some((format, index)) = pick_native(&s.formats, key) else {
            return Err(windows::core::Error::from(windows::Win32::Foundation::E_INVALIDARG));
        };
        let (width, height, fps, stride) = configure(&s.reader, Some(index))?;
        s.width = width;
        s.height = height;
        s.fps = fps;
        s.stride = stride;
        s.current = format;
        Ok(())
    }
}

/// Traduz o erro do Media Foundation numa situação amigável.
pub fn classify(e: &windows::core::Error) -> CamState {
    let code = e.code();
    if code == E_ACCESSDENIED || bloqueada_pela_privacidade() {
        return CamState::Denied;
    }
    const SHARING_VIOLATION: HRESULT = HRESULT(0x80070020_u32 as i32);
    const BUSY: HRESULT = HRESULT(0x800700AA_u32 as i32);
    const DEVICE_IN_USE: HRESULT = HRESULT(0xC00D3EA4_u32 as i32);
    if code == MF_E_HW_MFT_FAILED_START_STREAMING
        || code == MF_E_VIDEO_RECORDING_DEVICE_INVALIDATED
        || code == MF_E_VIDEO_RECORDING_DEVICE_PREEMPTED
        || code == SHARING_VIOLATION
        || code == BUSY
        || code == DEVICE_IN_USE
    {
        return CamState::InUse;
    }
    const NOT_FOUND: HRESULT = HRESULT(0x80070490_u32 as i32);
    const DEVICE_NOT_CONNECTED: HRESULT = HRESULT(0x8007048F_u32 as i32);
    if code == NOT_FOUND || code == DEVICE_NOT_CONNECTED || code == MF_E_SHUTDOWN {
        return CamState::NoCamera;
    }
    CamState::Failed(format!("Código do erro: {}", hex(code)))
}

pub fn hex(code: HRESULT) -> String {
    format!("0x{:08X}", code.0 as u32)
}

/// `true` quando a privacidade do Windows bloqueia a câmera para apps da área de trabalho.
fn bloqueada_pela_privacidade() -> bool {
    if em_teste() {
        return false;
    }
    use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
    use windows::core::{HSTRING, w};
    fn denied(root: HKEY, key: &str) -> bool {
        let mut buf = [0u16; 32];
        let mut size = (buf.len() * 2) as u32;
        let ok = unsafe {
            RegGetValueW(
                root,
                &HSTRING::from(key),
                w!("Value"),
                RRF_RT_REG_SZ,
                None,
                Some(buf.as_mut_ptr() as *mut _),
                Some(&mut size),
            )
        };
        if ok.is_err() {
            return false;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..len]).eq_ignore_ascii_case("Deny")
    }
    const BASE: &str = r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\webcam";
    let non_packaged = format!(r"{BASE}\NonPackaged");
    denied(HKEY_LOCAL_MACHINE, BASE) || denied(HKEY_CURRENT_USER, BASE) || denied(HKEY_CURRENT_USER, &non_packaged)
}


#[cfg(test)]
mod tests {
    use super::*;

    /// Prova das travas: nos testes (e com `APPS_TESTE`) nada real é listado nem aberto.
    #[test]
    fn nenhum_aparelho_real_em_teste() {
        assert!(em_teste());
        assert!(cameras(None).is_empty());
        assert!(microfones(None).is_empty());
        assert!(unsafe { Microfone::abrir_real("") }.is_none());
        let d = Dispositivo { nome: "x".into(), link: "x".into(), ativar: None };
        assert!(matches!(Camera::abrir(&d, 0, None, |_, _| None), Err(CamState::Denied)));
        assert!(cameras(Some(&Cena::Paisagem)).iter().all(|d| d.ativar.is_none() && d.link.starts_with("teste://")));
        assert!(microfones(Some(&Cena::Paisagem)).iter().all(|m| m.1.starts_with("teste://")));
    }

    fn fmt(w: u32, h: u32, fps: u32, sub: &str) -> Format {
        Format { key: FormatKey { width: w, height: h, fps_num: fps, fps_den: 1 }, subtype: sub.into() }
    }

    #[test]
    fn prefere_o_subtipo_mais_leve() {
        let l = [(fmt(640, 480, 30, "MJPG"), 0), (fmt(640, 480, 30, "NV12"), 1), (fmt(640, 480, 15, "NV12"), 2)];
        let k = FormatKey { width: 640, height: 480, fps_num: 30000, fps_den: 1001 };
        assert_eq!(pick_native(&l, &k).map(|(_, i)| i), Some(1));
    }
}
