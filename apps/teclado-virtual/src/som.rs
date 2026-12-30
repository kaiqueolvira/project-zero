//! Som de tecla: um estalo de 12 ms gerado aqui mesmo.

use std::sync::OnceLock;
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
use windows::core::PCWSTR;

const TAXA: u32 = 22_050;

fn wav() -> Vec<u8> {
    let n = (TAXA as usize * 12) / 1000;
    let mut v = Vec::with_capacity(44 + n);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + n as u32).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    v.extend_from_slice(&TAXA.to_le_bytes());
    v.extend_from_slice(&TAXA.to_le_bytes());
    v.extend_from_slice(&[1, 0, 8, 0]);
    v.extend_from_slice(b"data");
    v.extend_from_slice(&(n as u32).to_le_bytes());
    for i in 0..n {
        let t = i as f32 / TAXA as f32;
        let a = (-t * 420.0).exp() * 0.35;
        let s = (t * 1900.0 * std::f32::consts::TAU).sin() + 0.5 * (t * 3700.0 * std::f32::consts::TAU).sin();
        v.push((128.0 + s / 1.5 * a * 127.0) as u8);
    }
    v
}

/// Único lugar que toca som. Mudo em teste.
pub fn clique() {
    if cfg!(test) || fluent::em_teste() {
        return;
    }
    static WAV: OnceLock<Vec<u8>> = OnceLock::new();
    let w = WAV.get_or_init(wav);
    unsafe {
        let _ = PlaySoundW(PCWSTR(w.as_ptr() as *const u16), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn cabecalho_bate_com_o_tamanho() {
        let w = super::wav();
        assert_eq!(u32::from_le_bytes(w[4..8].try_into().unwrap()) as usize, w.len() - 8);
        assert_eq!(u32::from_le_bytes(w[40..44].try_into().unwrap()) as usize, w.len() - 44);
        assert_eq!(&w[36..40], b"data");
    }
}
