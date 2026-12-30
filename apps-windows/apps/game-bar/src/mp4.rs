//! Escreve o MP4 (H.264 + AAC) com o Media Foundation do Windows e junta os pedaços dos últimos
//! 30 segundos sem recodificar a imagem. A leitura (miniatura, conferência) usa o código do app
//! Captura.

use crate::audio::{CANAIS, TAXA, tempo};
use std::path::Path;
use windows::Win32::Media::MediaFoundation::*;
use windows::core::{Error, HSTRING, Result};

fn par(alto: u32, baixo: u32) -> u64 {
    ((alto as u64) << 32) | baixo as u64
}

fn atributos(hardware: bool) -> Result<IMFAttributes> {
    let mut a: Option<IMFAttributes> = None;
    unsafe {
        MFCreateAttributes(&mut a, 2)?;
        let a = a.ok_or_else(|| Error::from(windows::Win32::Foundation::E_FAIL))?;
        a.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_MPEG4)?;
        if hardware {
            a.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
        } else {
            // Só copia: o freio que segura quem escreve depressa demais só atrasaria.
            a.SetUINT32(&MF_SINK_WRITER_DISABLE_THROTTLING, 1)?;
        }
        Ok(a)
    }
}

/// Faixa de som: entra PCM 16 bits, sai AAC.
fn faixa_de_som(w: &IMFSinkWriter) -> Result<u32> {
    unsafe {
        let tipo = |sub, taxa_bytes| -> Result<IMFMediaType> {
            let t = MFCreateMediaType()?;
            t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
            t.SetGUID(&MF_MT_SUBTYPE, sub)?;
            t.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
            t.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, TAXA)?;
            t.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, CANAIS)?;
            t.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, taxa_bytes)?;
            Ok(t)
        };
        let n = w.AddStream(&tipo(&MFAudioFormat_AAC, 24_000)?)?;
        let pcm = tipo(&MFAudioFormat_PCM, TAXA * CANAIS * 2)?;
        pcm.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, CANAIS * 2)?;
        w.SetInputMediaType(n, &pcm, None)?;
        Ok(n)
    }
}

fn amostra(bytes: &[u8], t: i64, d: i64) -> Result<IMFSample> {
    unsafe {
        let b = MFCreateMemoryBuffer(bytes.len() as u32)?;
        let mut p = std::ptr::null_mut();
        b.Lock(&mut p, None, None)?;
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
        b.Unlock()?;
        b.SetCurrentLength(bytes.len() as u32)?;
        let s = MFCreateSample()?;
        s.AddBuffer(&b)?;
        s.SetSampleTime(t)?;
        s.SetSampleDuration(d)?;
        Ok(s)
    }
}

fn bytes(pcm: &[i16]) -> &[u8] {
    // SAFETY: i16 não tem espaço vazio e o tamanho em bytes é o dobro.
    unsafe { std::slice::from_raw_parts(pcm.as_ptr() as *const u8, pcm.len() * 2) }
}

/// Bits por segundo da imagem.
pub fn taxa_de_bits(w: u32, h: u32, fps: u32, alta: bool) -> u32 {
    let por_ponto = if alta { 0.2 } else { 0.1 };
    ((w as f64 * h as f64 * fps as f64 * por_ponto) as u32).clamp(2_000_000, 50_000_000)
}

#[derive(Clone, Copy, Debug)]
pub struct Formato {
    pub w: u32,
    pub h: u32,
    pub fps: u32,
    pub alta: bool,
}

pub struct Mp4 {
    w: IMFSinkWriter,
    video: u32,
    som: Option<u32>,
    tam: usize,
}

impl Mp4 {
    /// Largura e altura pares (exigência do H.264).
    pub fn novo(p: &Path, f: Formato, com_som: bool) -> Result<Mp4> {
        unsafe {
            let w = MFCreateSinkWriterFromURL(&HSTRING::from(p), None, &atributos(true)?)?;
            let tipo = |sub| -> Result<IMFMediaType> {
                let t = MFCreateMediaType()?;
                t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
                t.SetGUID(&MF_MT_SUBTYPE, sub)?;
                t.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
                t.SetUINT64(&MF_MT_FRAME_SIZE, par(f.w, f.h))?;
                t.SetUINT64(&MF_MT_FRAME_RATE, par(f.fps, 1))?;
                t.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, par(1, 1))?;
                Ok(t)
            };
            let sai = tipo(&MFVideoFormat_H264)?;
            sai.SetUINT32(&MF_MT_AVG_BITRATE, taxa_de_bits(f.w, f.h, f.fps, f.alta))?;
            sai.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0 as u32)?;
            let video = match w.AddStream(&sai) {
                Ok(v) => v,
                Err(_) => {
                    // Alguns codificadores não aceitam o perfil High: tenta o Main.
                    sai.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_Main.0 as u32)?;
                    w.AddStream(&sai)?
                }
            };
            let entra = tipo(&MFVideoFormat_RGB32)?;
            // Linhas de cima para baixo (passo positivo).
            entra.SetUINT32(&MF_MT_DEFAULT_STRIDE, f.w * 4)?;
            w.SetInputMediaType(video, &entra, None)?;
            let som = if com_som { Some(faixa_de_som(&w)?) } else { None };
            w.BeginWriting()?;
            Ok(Mp4 { w, video, som, tam: (f.w * f.h * 4) as usize })
        }
    }

    /// Quadro BGRA sem folga entre as linhas. Tempos em 100 ns.
    pub fn imagem(&self, bgra: &[u8], t: i64, d: i64) -> Result<()> {
        unsafe { self.w.WriteSample(self.video, &amostra(&bgra[..self.tam], t, d)?) }
    }

    pub fn som(&self, pcm: &[i16], t: i64, d: i64) -> Result<()> {
        match self.som {
            Some(n) if !pcm.is_empty() => unsafe { self.w.WriteSample(n, &amostra(bytes(pcm), t, d)?) },
            _ => Ok(()),
        }
    }

    pub fn fechar(self) -> Result<()> {
        unsafe { self.w.Finalize() }
    }
}

/// Junta pedaços só de imagem (arquivo, começo em 100 ns) e o som que os acompanha. `som` começa
/// na amostra `som_ini` do mesmo relógio. A imagem é copiada como está, sem perda.
pub fn juntar(pedacos: &[(&Path, i64)], som: &[i16], som_ini: u64, destino: &Path) -> Result<()> {
    let Some(&(_, base)) = pedacos.first() else { return Err(Error::from(windows::Win32::Foundation::E_INVALIDARG)) };
    unsafe {
        let w = MFCreateSinkWriterFromURL(&HSTRING::from(destino), None, &atributos(false)?)?;
        let mut faixas = None;
        let mut dado = 0usize; // posição em `som`
        let mut manda_som = |n: u32, ate: i64| -> Result<()> {
            while dado < som.len() {
                let t = tempo(som_ini + dado as u64 / CANAIS as u64) - base;
                if t >= ate {
                    break;
                }
                let k = (TAXA * CANAIS / 10) as usize;
                let fim = (dado + k).min(som.len());
                // Som de antes do primeiro quadro fica de fora.
                if t >= 0 {
                    let d = tempo((fim - dado) as u64 / CANAIS as u64);
                    w.WriteSample(n, &amostra(bytes(&som[dado..fim]), t, d)?)?;
                    dado = fim;
                } else {
                    dado = (dado + CANAIS as usize * (TAXA as usize / 1000)).min(som.len());
                }
            }
            Ok(())
        };
        let mut fim = 0;
        for (p, ini) in pedacos {
            let r = MFCreateSourceReaderFromURL(&HSTRING::from(*p), None)?;
            let v = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
            let t = r.GetNativeMediaType(v, 0)?;
            r.SetCurrentMediaType(v, None, &t)?;
            let (nv, ns) = match faixas {
                Some(f) => f,
                None => {
                    let nv = w.AddStream(&t)?;
                    w.SetInputMediaType(nv, &t, None)?;
                    let ns = faixa_de_som(&w)?;
                    w.BeginWriting()?;
                    *faixas.insert((nv, ns))
                }
            };
            loop {
                let (mut flags, mut ts) = (0u32, 0i64);
                let mut am: Option<IMFSample> = None;
                r.ReadSample(v, 0, None, Some(&mut flags), Some(&mut ts), Some(&mut am))?;
                if let Some(am) = am {
                    let novo = ts + ini - base;
                    manda_som(ns, novo + 2_000_000)?;
                    if let Ok(d) = am.GetUINT64(&MFSampleExtension_DecodeTimestamp) {
                        let _ = am.SetUINT64(&MFSampleExtension_DecodeTimestamp, (d as i64 + ini - base).max(0) as u64);
                    }
                    am.SetSampleTime(novo)?;
                    w.WriteSample(nv, &am)?;
                    fim = fim.max(novo + am.GetSampleDuration().unwrap_or(0));
                }
                if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                    break;
                }
            }
        }
        if let Some((_, ns)) = faixas {
            manda_som(ns, fim)?;
        }
        w.Finalize()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taxas() {
        assert_eq!(taxa_de_bits(1920, 1080, 60, true), 24_883_200);
        assert_eq!(taxa_de_bits(1920, 1080, 30, false), 6_220_800);
        assert_eq!(taxa_de_bits(320, 240, 30, false), 2_000_000);
        assert_eq!(taxa_de_bits(7680, 4320, 60, true), 50_000_000);
    }
}
