//! Captura de áudio por WASAPI: o som do computador (loopback) ou o microfone, já em 16 kHz mono.
//! `Captura::abrir` é o único lugar que abre um aparelho de áudio, e recusa em modo de teste.

use crate::fluxo::TAXA;
use std::f32::consts::PI;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fonte {
    /// O que está tocando no computador.
    Computador,
    Microfone,
}

pub fn em_teste() -> bool {
    cfg!(test) || std::env::var_os("APPS_TESTE").is_some()
}

/// Captura em andamento. Ao soltar, para e fecha o aparelho.
pub struct Captura {
    parar: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Captura {
    /// Chama `ao_ouvir` com blocos de 16 kHz mono e `ao_falhar` se o aparelho sumir. Só volta
    /// depois de o aparelho abrir de verdade (ou com o motivo de não abrir).
    pub fn abrir(
        fonte: Fonte,
        mut ao_ouvir: impl FnMut(&[i16]) + Send + 'static,
        ao_falhar: impl FnOnce(String) + Send + 'static,
    ) -> Result<Self, String> {
        if em_teste() {
            return Err("Modo de teste: áudio desligado.".into());
        }
        let parar = Arc::new(AtomicBool::new(false));
        let p = parar.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let thread = std::thread::spawn(move || {
            let mut abriu = false;
            let r = capturar(fonte, &p, &mut ao_ouvir, &mut || {
                abriu = true;
                let _ = tx.send(Ok(()));
            });
            if let Err(e) = r {
                if abriu { ao_falhar(e) } else { drop(tx.send(Err(e))) }
            }
        });
        match rx.recv() {
            Ok(Ok(())) => Ok(Self { parar, thread: Some(thread) }),
            Ok(Err(e)) => Err(e),
            Err(_) => Err("A captura de áudio parou ao abrir.".into()),
        }
    }
}

impl Drop for Captura {
    fn drop(&mut self) {
        self.parar.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn explicar(fonte: Fonte, e: windows::core::Error) -> String {
    const NAO_ACHOU: i32 = 0x80070490u32 as i32;
    const NEGADO: i32 = 0x80070005u32 as i32;
    match (e.code().0, fonte) {
        (NAO_ACHOU, Fonte::Microfone) => "Nenhum microfone encontrado.".into(),
        (NAO_ACHOU, _) => "Nenhuma saída de som encontrada.".into(),
        (NEGADO, Fonte::Microfone) => {
            "O Windows bloqueou o microfone. Libere em Configurações, Privacidade e segurança, Microfone.".into()
        }
        (AUDCLNT_INVALIDADO, _) => "O aparelho de som foi desconectado ou trocado.".into(),
        _ => format!("Áudio: {} ({:#010x})", e.message().trim(), e.code().0),
    }
}
const AUDCLNT_INVALIDADO: i32 = 0x88890004u32 as i32;

fn capturar(
    fonte: Fonte,
    parar: &AtomicBool,
    ao_ouvir: &mut dyn FnMut(&[i16]),
    abriu: &mut dyn FnMut(),
) -> Result<(), String> {
    struct Com;
    impl Drop for Com {
        fn drop(&mut self) {
            unsafe { CoUninitialize() };
        }
    }
    let mut faz = || -> windows::core::Result<()> {
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
            let _com = Com;
            let lista: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let lado = if fonte == Fonte::Computador { eRender } else { eCapture };
            let cliente: IAudioClient = lista.GetDefaultAudioEndpoint(lado, eConsole)?.Activate(CLSCTX_ALL, None)?;
            let fmt = cliente.GetMixFormat()?;
            let f = *fmt;
            let marcas = if fonte == Fonte::Computador { AUDCLNT_STREAMFLAGS_LOOPBACK } else { 0 };
            let r = cliente.Initialize(AUDCLNT_SHAREMODE_SHARED, marcas, 2_000_000, 0, fmt, None);
            CoTaskMemFree(Some(fmt as *const _));
            r?;
            let leitor: IAudioCaptureClient = cliente.GetService()?;
            let (canais, bits, taxa) = (f.nChannels as usize, f.wBitsPerSample, f.nSamplesPerSec);
            let mut conv = Conversor::novo(taxa);
            let mut mono = Vec::new();
            cliente.Start()?;
            abriu();
            let inicio = Instant::now();
            let mut entregue = 0u64;
            while !parar.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(10));
                while leitor.GetNextPacketSize()? > 0 {
                    let mut dados = std::ptr::null_mut();
                    let (mut quadros, mut estado) = (0, 0);
                    leitor.GetBuffer(&mut dados, &mut quadros, &mut estado, None, None)?;
                    mono.clear();
                    if estado & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 {
                        mono.resize(quadros as usize, 0.0);
                    } else {
                        let bytes = std::slice::from_raw_parts(dados, quadros as usize * f.nBlockAlign as usize);
                        misturar(bytes, canais, bits, &mut mono);
                    }
                    leitor.ReleaseBuffer(quadros)?;
                    let pcm = conv.passar(&mono);
                    entregue += pcm.len() as u64;
                    ao_ouvir(&pcm);
                }
                // Sem nada tocando, o loopback não entrega pacotes: completa com silêncio para o
                // reconhecedor perceber que a frase acabou.
                let devido = inicio.elapsed().as_millis() as u64 * TAXA as u64 / 1000;
                if devido > entregue + TAXA as u64 / 10 {
                    let falta = (devido - entregue) as usize;
                    ao_ouvir(&vec![0; falta.min(TAXA as usize)]);
                    entregue = devido;
                }
            }
            cliente.Stop()
        }
    };
    faz().map_err(|e| explicar(fonte, e))
}

/// Média dos canais, em -1..1. O WASAPI compartilhado usa ponto flutuante de 32 bits; aceita
/// também inteiros de 16 e 32.
fn misturar(bytes: &[u8], canais: usize, bits: u16, saida: &mut Vec<f32>) {
    let passo = bits as usize / 8;
    for quadro in bytes.chunks_exact(passo * canais.max(1)) {
        let soma: f32 = quadro
            .chunks_exact(passo)
            .map(|a| match *a {
                [a, b, c, d] => f32::from_le_bytes([a, b, c, d]),
                [a, b] => i16::from_le_bytes([a, b]) as f32 / 32768.0,
                _ => 0.0,
            })
            .sum();
        saida.push(soma / canais.max(1) as f32);
    }
}

/// Conversor de taxa com filtro (sinc com janela de Hann), contínuo entre blocos.
pub struct Conversor {
    passo: f64,
    corte: f32,
    meia: usize,
    pos: f64,
    antes: Vec<f32>,
}

impl Conversor {
    pub fn novo(de: u32) -> Self {
        let passo = de as f64 / TAXA as f64;
        let meia = (8.0 * passo.max(1.0)).ceil() as usize;
        Self { passo, corte: (0.94 / passo.max(1.0)) as f32, meia, pos: meia as f64, antes: vec![0.0; meia] }
    }

    pub fn passar(&mut self, entrada: &[f32]) -> Vec<i16> {
        self.antes.extend_from_slice(entrada);
        let mut s = Vec::with_capacity((entrada.len() as f64 / self.passo) as usize + 1);
        while self.pos as usize + self.meia + 1 < self.antes.len() {
            let c = self.pos as usize;
            let mut soma = 0.0;
            for i in c + 1 - self.meia..=c + self.meia {
                let d = i as f32 - c as f32 - (self.pos - c as f64) as f32;
                let x = PI * d * self.corte;
                let sinc = if x.abs() < 1e-4 { 1.0 } else { x.sin() / x };
                let janela = 0.5 + 0.5 * (PI * d / (self.meia as f32 + 1.0)).cos();
                soma += self.antes[i] * sinc * janela * self.corte;
            }
            s.push((soma * 32767.0).clamp(-32768.0, 32767.0) as i16);
            self.pos += self.passo;
        }
        let corta = (self.pos as usize).saturating_sub(self.meia).min(self.antes.len());
        self.antes.drain(..corta);
        self.pos -= corta as f64;
        s
    }
}

/// Volume de um bloco, 0 a 1 em escala de decibéis (-60 dB a 0).
pub fn nivel(p: &[i16]) -> f32 {
    if p.is_empty() {
        return 0.0;
    }
    let rms = (p.iter().map(|a| (*a as f32 / 32768.0).powi(2)).sum::<f32>() / p.len() as f32).sqrt();
    if rms < 1e-3 { 0.0 } else { (1.0 + 20.0 * rms.log10() / 60.0).clamp(0.0, 1.0) }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn seno(hz: f32, taxa: u32, s: f32) -> Vec<f32> {
        (0..(taxa as f32 * s) as usize).map(|i| 0.5 * (2.0 * PI * hz * i as f32 / taxa as f32).sin()).collect()
    }
    fn rms(p: &[i16]) -> f32 {
        (p.iter().map(|a| (*a as f32 / 32768.0).powi(2)).sum::<f32>() / p.len() as f32).sqrt()
    }

    #[test]
    fn converte_taxa_sem_perder_voz_nem_dobrar_agudo() {
        for taxa in [16_000, 44_100, 48_000, 96_000] {
            let mut c = Conversor::novo(taxa);
            let mut s = Vec::new();
            for b in seno(1000.0, taxa, 1.0).chunks(480) {
                s.extend(c.passar(b));
            }
            assert!((s.len() as i32 - 16_000).abs() < 40, "{taxa}: {}", s.len());
            assert!((rms(&s[200..]) - 0.3535).abs() < 0.02, "{taxa}: {}", rms(&s[200..]));
        }
        // 12 kHz não cabe em 16 kHz: tem de sumir, não virar um som falso de 4 kHz.
        let s = Conversor::novo(48_000).passar(&seno(12_000.0, 48_000, 0.5));
        assert!(rms(&s[200..]) < 0.01, "{}", rms(&s[200..]));
    }

    #[test]
    fn blocos_dao_o_mesmo_que_inteiro() {
        let e = seno(440.0, 44_100, 0.3);
        let a = Conversor::novo(44_100).passar(&e);
        let mut c = Conversor::novo(44_100);
        let b: Vec<i16> = e.chunks(123).flat_map(|p| c.passar(p)).collect();
        assert_eq!(a.len(), b.len());
        // Um degrau de 16 bits é arredondamento.
        assert!(a.iter().zip(&b).all(|(x, y)| x.abs_diff(*y) <= 1));
    }

    #[test]
    fn mistura_canais() {
        let mut m = Vec::new();
        let b: Vec<u8> = [1.0f32, 0.0, -0.5, -0.5].iter().flat_map(|x| x.to_le_bytes()).collect();
        misturar(&b, 2, 32, &mut m);
        assert_eq!(m, [0.5, -0.5]);
    }

    #[test]
    fn volume() {
        assert_eq!(nivel(&[]), 0.0);
        assert_eq!(nivel(&[0; 100]), 0.0);
        assert!(nivel(&[32767; 100]) > 0.99);
        assert!(nivel(&[3276; 100]) > 0.6 && nivel(&[3276; 100]) < 0.7);
    }

    #[test]
    fn em_teste_nao_abre_aparelho() {
        assert!(Captura::abrir(Fonte::Microfone, |_| {}, |_| {}).is_err());
        assert!(Captura::abrir(Fonte::Computador, |_| {}, |_| {}).is_err());
    }
}
