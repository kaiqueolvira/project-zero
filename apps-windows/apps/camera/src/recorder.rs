//! Gravação de vídeo em MP4 (H.264 + AAC) com o IMFSinkWriter do Media Foundation.
//! Os codificadores são os do próprio Windows (com aceleração de hardware quando houver).

use std::path::Path;
use std::time::Instant;

use windows::Win32::Media::MediaFoundation::*;
use windows::core::{HSTRING, Result};

use crate::quadro::Quadro;

/// Linha do tempo da gravação sem as pausas. As pausas são guardadas no tempo contínuo da
/// gravação, então vídeo e som, que chegam com atrasos diferentes, são cortados no mesmo ponto.
#[derive(Default)]
pub struct Relogio {
    pausas: Vec<(i64, Option<i64>)>,
}

impl Relogio {
    pub fn pausar(&mut self, t: i64) {
        if !self.pausado() {
            self.pausas.push((t, None));
        }
    }

    pub fn continuar(&mut self, t: i64) {
        if let Some((a, fim @ None)) = self.pausas.last_mut() {
            *fim = Some(t.max(*a));
        }
    }

    pub fn pausado(&self) -> bool {
        matches!(self.pausas.last(), Some((_, None)))
    }

    /// Tempo no arquivo de um trecho que começa em `t` e dura `dur`. `None`: caiu numa pausa.
    pub fn mapear(&self, t: i64, dur: i64) -> Option<i64> {
        let mut fora = 0;
        for (a, b) in &self.pausas {
            let b = b.unwrap_or(i64::MAX);
            if t < b && t + dur.max(1) > *a {
                return None;
            }
            if b <= t {
                fora += b - a;
            }
        }
        Some(t - fora)
    }
}

pub struct Recorder {
    relogio: Relogio,
    writer: IMFSinkWriter,
    video: u32,
    audio: Option<u32>,
    width: u32,
    height: u32,
    frame_duration: i64,
    created: Instant,
    /// (carimbo do primeiro quadro na fonte, deslocamento em relação a `created`).
    video_origin: Option<(i64, i64)>,
    audio_origin: Option<(i64, i64)>,
    last_video_time: i64,
    finished: bool,
}

// O sink writer é usado pela thread de captura e pela de áudio, sempre atrás de um Mutex,
// e foi criado num apartamento MTA.
unsafe impl Send for Recorder {}

fn pack(hi: u32, lo: u32) -> u64 {
    ((hi as u64) << 32) | lo as u64
}

fn hns_since(t: Instant) -> i64 {
    (t.elapsed().as_nanos() / 100) as i64
}

impl Recorder {
    pub unsafe fn new(
        path: &Path,
        width: u32,
        height: u32,
        fps: (u32, u32),
        audio_format: Option<(u32, u32)>,
    ) -> Result<Self> {
        unsafe {
            let mut attrs: Option<IMFAttributes> = None;
            MFCreateAttributes(&mut attrs, 2)?;
            let attrs = attrs.unwrap();
            attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
            attrs.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_MPEG4)?;
            let writer = MFCreateSinkWriterFromURL(&HSTRING::from(path.as_os_str()), None, &attrs)?;

            // Vídeo: H.264 com taxa de bits proporcional à resolução (~9 Mbps em 1080p30).
            let fps_f = fps.0 as f64 / fps.1 as f64;
            let bitrate = ((width as f64 * height as f64 * fps_f * 0.15) as u32).clamp(1_000_000, 16_000_000);
            let out = MFCreateMediaType()?;
            out.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            out.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264)?;
            out.SetUINT32(&MF_MT_AVG_BITRATE, bitrate)?;
            out.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
            out.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_Main.0 as u32)?;
            out.SetUINT64(&MF_MT_FRAME_SIZE, pack(width, height))?;
            out.SetUINT64(&MF_MT_FRAME_RATE, pack(fps.0, fps.1))?;
            out.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack(1, 1))?;
            let video = writer.AddStream(&out)?;

            let input = MFCreateMediaType()?;
            input.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            input.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
            input.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
            input.SetUINT64(&MF_MT_FRAME_SIZE, pack(width, height))?;
            input.SetUINT64(&MF_MT_FRAME_RATE, pack(fps.0, fps.1))?;
            input.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack(1, 1))?;
            // Linhas de cima para baixo (passo positivo).
            input.SetUINT32(&MF_MT_DEFAULT_STRIDE, width * 4)?;
            writer.SetInputMediaType(video, &input, None)?;

            // Áudio: AAC 128 kbps a partir de PCM 16 bits.
            let audio = match audio_format {
                Some((channels, rate)) => {
                    let out = MFCreateMediaType()?;
                    out.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
                    out.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_AAC)?;
                    out.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
                    out.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, rate)?;
                    out.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, channels)?;
                    out.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 16000)?;
                    let index = writer.AddStream(&out)?;

                    let input = MFCreateMediaType()?;
                    input.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
                    input.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)?;
                    input.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
                    input.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, rate)?;
                    input.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, channels)?;
                    input.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, channels * 2)?;
                    input.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, rate * channels * 2)?;
                    writer.SetInputMediaType(index, &input, None)?;
                    Some(index)
                }
                None => None,
            };

            writer.BeginWriting()?;
            Ok(Recorder {
                relogio: Relogio::default(),
                writer,
                video,
                audio,
                width,
                height,
                frame_duration: (10_000_000i64 * fps.1 as i64) / fps.0.max(1) as i64,
                // Só agora: preparar o codificador pode demorar, e isso não faz parte do vídeo.
                created: Instant::now(),
                video_origin: None,
                audio_origin: None,
                last_video_time: -1,
                finished: false,
            })
        }
    }

    pub fn has_audio(&self) -> bool {
        self.audio.is_some()
    }

    pub fn pausar(&mut self, sim: bool) {
        let t = hns_since(self.created);
        if sim { self.relogio.pausar(t) } else { self.relogio.continuar(t) }
    }

    /// Escreve um quadro com o carimbo de tempo da fonte (ignorado durante uma pausa).
    pub fn write_video(&mut self, q: &Quadro, ts: i64) -> Result<()> {
        let (origin, offset) = *self.video_origin.get_or_insert((ts, hns_since(self.created)));
        match self.relogio.mapear(offset + (ts - origin), 0) {
            Some(t) => self.escrever(q, t),
            None => Ok(()),
        }
    }

    /// Lapso de tempo: o próximo quadro entra logo depois do anterior, sem ligar para o relógio.
    pub fn write_seguinte(&mut self, q: &Quadro) -> Result<()> {
        self.video_origin.get_or_insert((0, 0));
        let t = if self.last_video_time < 0 { 0 } else { self.last_video_time + self.frame_duration };
        self.escrever(q, t)
    }

    fn escrever(&mut self, q: &Quadro, time: i64) -> Result<()> {
        if q.w != self.width as usize || q.h != self.height as usize {
            return Err(windows::core::Error::from(windows::Win32::Foundation::E_INVALIDARG));
        }
        let time = time.max(self.last_video_time + 1);
        self.last_video_time = time;
        unsafe {
            let len = q.px.len();
            let buffer = MFCreateMemoryBuffer(len as u32)?;
            let mut dst = std::ptr::null_mut();
            buffer.Lock(&mut dst, None, None)?;
            std::ptr::copy_nonoverlapping(q.px.as_ptr(), dst, len);
            buffer.Unlock()?;
            buffer.SetCurrentLength(len as u32)?;

            let sample = MFCreateSample()?;
            sample.AddBuffer(&buffer)?;
            sample.SetSampleTime(time)?;
            sample.SetSampleDuration(self.frame_duration)?;
            self.writer.WriteSample(self.video, &sample)
        }
    }

    /// Escreve um bloco de áudio PCM, reposicionado na linha do tempo do vídeo.
    pub fn write_audio(&mut self, sample: &IMFSample, ts: i64) -> Result<()> {
        let Some(stream) = self.audio else { return Ok(()) };
        if self.finished {
            return Ok(());
        }
        unsafe {
            let duration = sample.GetSampleDuration().unwrap_or(0);
            let (origin, offset) =
                *self.audio_origin.get_or_insert((ts, (hns_since(self.created) - duration).max(0)));
            let Some(t) = self.relogio.mapear((offset + (ts - origin)).max(0), duration) else { return Ok(()) };
            sample.SetSampleTime(t)?;
            self.writer.WriteSample(stream, sample)
        }
    }

    /// Fecha o arquivo MP4.
    pub fn finish(&mut self) -> Result<()> {
        if self.finished {
            return Ok(());
        }
        self.finished = true;
        if self.video_origin.is_none() {
            return Err(windows::core::Error::from(windows::Win32::Foundation::E_FAIL));
        }
        unsafe { self.writer.Finalize() }
    }
}

#[cfg(test)]
mod tests {
    use super::Relogio;

    #[test]
    fn pausas_saem_da_linha_do_tempo() {
        let mut r = Relogio::default();
        assert_eq!(r.mapear(50, 10), Some(50));
        r.pausar(100);
        r.pausar(120); // repetido não conta
        assert!(r.pausado());
        assert_eq!(r.mapear(130, 0), None);
        // Bloco de som que chega atrasado, de antes da pausa, ainda entra.
        assert_eq!(r.mapear(80, 20), Some(80));
        assert_eq!(r.mapear(95, 10), None);
        r.continuar(300);
        assert!(!r.pausado());
        assert_eq!(r.mapear(299, 0), None);
        assert_eq!(r.mapear(300, 0), Some(100));
        // Vídeo e som no mesmo instante continuam no mesmo instante, também na segunda pausa.
        r.pausar(400);
        r.continuar(450);
        assert_eq!(r.mapear(500, 0), r.mapear(500, 10));
        assert_eq!(r.mapear(500, 0), Some(250));
        assert_eq!(r.mapear(350, 10), Some(150));
        r.continuar(900); // sem pausa aberta: nada muda
        assert_eq!(r.mapear(1000, 0), Some(750));
    }
}
