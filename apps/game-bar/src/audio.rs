//! Som da gravação (WASAPI, modo compartilhado): o que o computador toca e, se ligado, o
//! microfone, que pode ser ligado e desligado no meio. Adaptado do app Captura.

use std::collections::VecDeque;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::core::Result;

pub const TAXA: u32 = 48_000;
pub const CANAIS: u32 = 2;
/// Máximo guardado por fonte (amostras intercaladas): 300 ms.
const FILA: usize = (TAXA * CANAIS) as usize * 3 / 10;

struct Fonte {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    fila: VecDeque<i16>,
}

impl Fonte {
    fn abrir(microfone: bool) -> Result<Fonte> {
        unsafe {
            let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let d = e.GetDefaultAudioEndpoint(if microfone { eCapture } else { eRender }, eConsole)?;
            let client: IAudioClient = d.Activate(CLSCTX_ALL, None)?;
            let f = WAVEFORMATEX {
                wFormatTag: WAVE_FORMAT_PCM as u16,
                nChannels: CANAIS as u16,
                nSamplesPerSec: TAXA,
                nAvgBytesPerSec: TAXA * CANAIS * 2,
                nBlockAlign: (CANAIS * 2) as u16,
                wBitsPerSample: 16,
                cbSize: 0,
            };
            let mut flags = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
            if !microfone {
                flags |= AUDCLNT_STREAMFLAGS_LOOPBACK;
            }
            client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 10_000_000, 0, &f, None)?;
            let capture: IAudioCaptureClient = client.GetService()?;
            client.Start()?;
            Ok(Fonte { client, capture, fila: VecDeque::new() })
        }
    }

    fn ler(&mut self) {
        unsafe {
            while let Ok(n) = self.capture.GetNextPacketSize() {
                if n == 0 {
                    break;
                }
                let (mut p, mut quadros, mut flags) = (std::ptr::null_mut(), 0u32, 0u32);
                if self.capture.GetBuffer(&mut p, &mut quadros, &mut flags, None, None).is_err() {
                    break;
                }
                let n = (quadros * CANAIS) as usize;
                if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || p.is_null() {
                    self.fila.extend(std::iter::repeat_n(0i16, n));
                } else {
                    self.fila.extend(std::slice::from_raw_parts(p as *const i16, n));
                }
                let _ = self.capture.ReleaseBuffer(quadros);
            }
        }
        // Relógios diferentes: se uma fonte adiantar demais, sai o mais antigo.
        let sobra = self.fila.len().saturating_sub(FILA);
        self.fila.drain(..sobra - sobra % CANAIS as usize);
    }
}

impl Drop for Fonte {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}

/// Mistura alinhada ao relógio da gravação. O que faltar (nada tocando) vira silêncio.
pub struct Mesa {
    pc: Option<Fonte>,
    mic: Option<Fonte>,
    /// Amostras por canal já entregues.
    dadas: u64,
}

impl Mesa {
    /// O que não abrir vira aviso; a gravação segue.
    pub fn nova(som_pc: bool, avisos: &mut Vec<String>) -> Mesa {
        let mut pc = None;
        if som_pc && !crate::sistema::em_teste() {
            match Fonte::abrir(false) {
                Ok(f) => pc = Some(f),
                Err(_) => avisos.push("Sem o som do computador: o Windows não deixou gravar.".into()),
            }
        }
        Mesa { pc, mic: None, dadas: 0 }
    }

    pub fn microfone(&mut self, ligar: bool) -> std::result::Result<(), String> {
        if !ligar {
            self.mic = None;
        } else if self.mic.is_none() && !crate::sistema::em_teste() {
            self.mic = Some(Fonte::abrir(true).map_err(|_| "O microfone não abriu. Veja se há um ligado e se o Windows permite o uso.".to_string())?);
        }
        Ok(())
    }

    /// O som que falta até `agora` (100 ns), com 60 ms de atraso para os pacotes chegarem.
    /// Devolve (amostras, começo, duração).
    pub fn ate(&mut self, agora: i64) -> Option<(Vec<i16>, i64, i64)> {
        let mut fontes: Vec<&mut Fonte> = self.pc.iter_mut().chain(self.mic.iter_mut()).collect();
        fontes.iter_mut().for_each(|f| f.ler());
        let alvo = (agora - 600_000).max(0) as u64 * TAXA as u64 / 10_000_000;
        if alvo < self.dadas + TAXA as u64 / 50 {
            return None;
        }
        let n = ((alvo - self.dadas) * CANAIS as u64) as usize;
        let mut soma = vec![0i32; n];
        for f in fontes {
            let k = n.min(f.fila.len());
            soma.iter_mut().zip(f.fila.drain(..k)).for_each(|(s, v)| *s += v as i32);
        }
        let ini = tempo(self.dadas);
        self.dadas = alvo;
        Some((soma.into_iter().map(|v| v.clamp(i16::MIN as i32, i16::MAX as i32) as i16).collect(), ini, tempo(alvo) - ini))
    }
}

/// Amostra (por canal) para 100 ns.
pub fn tempo(amostra: u64) -> i64 {
    (amostra as i128 * 10_000_000 / TAXA as i128) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sem_fonte_sai_silencio_sem_buracos() {
        let mut m = Mesa::nova(true, &mut Vec::new());
        assert!(m.pc.is_none() && m.microfone(true).is_ok() && m.mic.is_none(), "em teste nada é aberto");
        assert!(m.ate(500_000).is_none());
        let mut fim = 0;
        for t in 1..100 {
            if let Some((pcm, ini, d)) = m.ate(t * 333_333) {
                assert_eq!(ini, fim);
                assert!(pcm.iter().all(|v| *v == 0) && pcm.len() % 2 == 0);
                fim = ini + d;
            }
        }
        assert!((fim - (99 * 333_333 - 600_000)).abs() < 250_000);
    }
}
