//! Leitura de vídeos já gravados: a miniatura do rolo e, nos testes, os carimbos de tempo.

use std::path::Path;

use windows::Win32::Media::MediaFoundation::*;
use windows::core::{HSTRING, Result};

use crate::quadro::Quadro;

const VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;

/// Liga o Media Foundation enquanto existir (o Windows conta quantas vezes foi ligado).
struct Mf;

impl Mf {
    fn ligar() -> Result<Self> {
        unsafe { MFStartup(MF_VERSION, MFSTARTUP_FULL)? };
        Ok(Mf)
    }
}

impl Drop for Mf {
    fn drop(&mut self) {
        unsafe {
            let _ = MFShutdown();
        }
    }
}

/// Primeiro quadro do vídeo.
pub fn primeiro_quadro(p: &Path) -> Option<Quadro> {
    let _mf = Mf::ligar().ok()?;
    unsafe {
        let mut attrs = None;
        MFCreateAttributes(&mut attrs, 1).ok()?;
        let attrs: IMFAttributes = attrs?;
        attrs.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1).ok()?;
        let r = MFCreateSourceReaderFromURL(&HSTRING::from(p.as_os_str()), &attrs).ok()?;
        let t = MFCreateMediaType().ok()?;
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).ok()?;
        t.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32).ok()?;
        r.SetCurrentMediaType(VIDEO, None, &t).ok()?;
        let t = r.GetCurrentMediaType(VIDEO).ok()?;
        let tam = t.GetUINT64(&MF_MT_FRAME_SIZE).ok()?;
        let (w, h) = ((tam >> 32) as usize, tam as u32 as usize);
        let passo = t.GetUINT32(&MF_MT_DEFAULT_STRIDE).map(|v| v as i32 as isize).unwrap_or(w as isize * 4);
        for _ in 0..60 {
            let (mut flags, mut s) = (0u32, None);
            r.ReadSample(VIDEO, 0, None, Some(&mut flags), None, Some(&mut s)).ok()?;
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                return None;
            }
            let Some(s) = s else { continue };
            let b = s.ConvertToContiguousBuffer().ok()?;
            let (mut ptr, mut len) = (std::ptr::null_mut(), 0u32);
            b.Lock(&mut ptr, None, Some(&mut len)).ok()?;
            let bytes = std::slice::from_raw_parts(ptr, len as usize);
            let largura = passo.unsigned_abs();
            let mut q = None;
            if largura >= w * 4 && bytes.len() >= largura * h {
                let mut o = Quadro::novo(w, h);
                for (y, l) in o.px.chunks_exact_mut(w * 4).enumerate() {
                    let i = if passo < 0 { h - 1 - y } else { y } * largura;
                    l.copy_from_slice(&bytes[i..i + w * 4]);
                }
                q = Some(o);
            }
            let _ = b.Unlock();
            return q;
        }
        None
    }
}

#[cfg(test)]
pub struct Tempos {
    pub video: Vec<i64>,
    pub audio: Vec<i64>,
}

/// Carimbos de cada amostra gravada, na ordem do arquivo.
#[cfg(test)]
pub fn tempos(p: &Path) -> Result<Tempos> {
    let _mf = Mf::ligar()?;
    let r = unsafe { MFCreateSourceReaderFromURL(&HSTRING::from(p.as_os_str()), None)? };
    let ler = |fluxo: u32| {
        let mut v = Vec::new();
        loop {
            let (mut flags, mut ts, mut s) = (0u32, 0i64, None);
            let ok = unsafe { r.ReadSample(fluxo, 0, None, Some(&mut flags), Some(&mut ts), Some(&mut s)) };
            if ok.is_err() || flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                break;
            }
            if s.is_some() {
                v.push(ts);
            }
        }
        v
    };
    assert!(primeiro_quadro(p).is_some_and(|q| q.w > 0));
    Ok(Tempos { video: ler(VIDEO), audio: ler(MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32) })
}
