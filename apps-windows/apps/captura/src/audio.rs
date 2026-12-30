//! Áudio opcional da gravação de tela via WASAPI (modo compartilhado): microfone
//! e/ou som do sistema (loopback do dispositivo de saída padrão). O Windows já
//! converte cada fonte para PCM 16 bits estéreo 48 kHz; aqui só se mistura.

use std::collections::VecDeque;

use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::core::Result;

pub const RATE: u32 = 48_000;
pub const CHANNELS: u32 = 2;
/// Máximo guardado por fonte (amostras intercaladas): ~300 ms.
const MAX_QUEUE: usize = (RATE as usize * CHANNELS as usize) * 3 / 10;

struct Source {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    queue: VecDeque<i16>,
}

impl Source {
    fn open(loopback: bool) -> Result<Source> {
        unsafe {
            let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let device =
                if loopback { enumerator.GetDefaultAudioEndpoint(eRender, eConsole)? } else { enumerator.GetDefaultAudioEndpoint(eCapture, eConsole)? };
            let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
            let format = WAVEFORMATEX {
                wFormatTag: WAVE_FORMAT_PCM as u16,
                nChannels: CHANNELS as u16,
                nSamplesPerSec: RATE,
                nAvgBytesPerSec: RATE * CHANNELS * 2,
                nBlockAlign: (CHANNELS * 2) as u16,
                wBitsPerSample: 16,
                cbSize: 0,
            };
            let mut flags = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
            if loopback {
                flags |= AUDCLNT_STREAMFLAGS_LOOPBACK;
            }
            // Buffer de 1 s: a thread de gravação lê a cada poucos milissegundos.
            client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 10_000_000, 0, &format, None)?;
            let capture: IAudioCaptureClient = client.GetService()?;
            client.Start()?;
            Ok(Source { client, capture, queue: VecDeque::new() })
        }
    }

    /// Lê tudo o que chegou. `keep = false` descarta (gravação pausada).
    fn pump(&mut self, keep: bool) {
        unsafe {
            loop {
                let Ok(n) = self.capture.GetNextPacketSize() else { return };
                if n == 0 {
                    break;
                }
                let mut data = std::ptr::null_mut();
                let mut frames = 0u32;
                let mut flags = 0u32;
                if self.capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None).is_err() {
                    return;
                }
                if keep {
                    let count = frames as usize * CHANNELS as usize;
                    if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null() {
                        self.queue.extend(std::iter::repeat_n(0i16, count));
                    } else {
                        let s = std::slice::from_raw_parts(data as *const i16, count);
                        self.queue.extend(s.iter().copied());
                    }
                }
                let _ = self.capture.ReleaseBuffer(frames);
            }
            if !keep {
                self.queue.clear();
            }
            // Se uma fonte adiantar demais (relógios diferentes), descarta o mais antigo.
            if self.queue.len() > MAX_QUEUE {
                let extra = self.queue.len() - MAX_QUEUE;
                let extra = extra - extra % CHANNELS as usize;
                self.queue.drain(..extra);
            }
        }
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}

/// Mistura das fontes abertas, alinhada ao relógio da gravação: o som do sistema
/// não manda pacotes quando nada toca, então o que faltar vira silêncio.
pub struct Mixer {
    sources: Vec<Source>,
    /// Quadros (amostras por canal) já entregues.
    emitted: u64,
}

impl Mixer {
    /// Abre as fontes pedidas. As que falharem viram avisos; `None` se nenhuma abriu.
    pub fn open(mic: bool, system: bool) -> (Option<Mixer>, Vec<String>) {
        let mut sources = Vec::new();
        let mut warnings = Vec::new();
        // Em teste nenhum som é gravado.
        let (mic, system) = if crate::sistema::em_teste() { (false, false) } else { (mic, system) };
        if system {
            match Source::open(true) {
                Ok(s) => sources.push(s),
                Err(_) => warnings.push("som do sistema indisponível".to_string()),
            }
        }
        if mic {
            match Source::open(false) {
                Ok(s) => sources.push(s),
                Err(_) => warnings.push("microfone indisponível".to_string()),
            }
        }
        if sources.is_empty() {
            return (None, warnings);
        }
        (Some(Mixer { sources, emitted: 0 }), warnings)
    }

    pub fn discard(&mut self) {
        for s in &mut self.sources {
            s.pump(false);
        }
    }

    /// Entrega o PCM que falta até `active` (100 ns de gravação), com um atraso
    /// fixo para os pacotes terem chegado. Devolve (pcm, tempo, duração).
    pub fn take_until(&mut self, active: i64) -> Option<(Vec<i16>, i64, i64)> {
        for s in &mut self.sources {
            s.pump(true);
        }
        const LAG: i64 = 600_000; // 60 ms
        let target = ((active - LAG).max(0) as u64) * RATE as u64 / 10_000_000;
        if target < self.emitted + (RATE as u64 / 100) {
            return None; // espera juntar ao menos 10 ms
        }
        let frames = (target - self.emitted) as usize;
        let samples = frames * CHANNELS as usize;
        let mut mix = vec![0i32; samples];
        for s in &mut self.sources {
            let n = samples.min(s.queue.len());
            for (m, v) in mix.iter_mut().zip(s.queue.drain(..n)) {
                *m += v as i32;
            }
        }
        let pcm: Vec<i16> = mix.into_iter().map(|v| v.clamp(i16::MIN as i32, i16::MAX as i32) as i16).collect();
        let time = (self.emitted as i64) * 10_000_000 / RATE as i64;
        self.emitted = target;
        let end = (self.emitted as i64) * 10_000_000 / RATE as i64;
        Some((pcm, time, end - time))
    }
}
