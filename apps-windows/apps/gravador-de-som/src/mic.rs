//! Microfones: lista e captura pelo WASAPI (modo compartilhado). O Windows já entrega no
//! formato pedido. Em teste nada disso é tocado: os aparelhos são desenhados por código.

use std::time::{Duration, Instant};

use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, STGM_READ};
use windows::core::HSTRING;

pub const TAXA: u32 = 48_000;

#[derive(Clone, Debug, PartialEq)]
pub struct Mic {
    pub id: String,
    pub nome: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ErroMic {
    /// A privacidade do Windows não deixa.
    Bloqueado,
    /// Não há microfone nenhum.
    Nenhum,
    /// O escolhido não está ligado.
    Ausente,
    /// Saiu no meio da gravação.
    Removido,
    EmUso,
    Outro(String),
}

impl ErroMic {
    pub fn texto(&self) -> String {
        match self {
            ErroMic::Bloqueado => "O Windows está bloqueando o microfone. Libere em Privacidade e segurança, Microfone, na opção para aplicativos da área de trabalho.".into(),
            ErroMic::Nenhum => "O Windows não achou nenhum microfone. Ligue um e tente de novo.".into(),
            ErroMic::Ausente => "O microfone escolhido não está ligado. Escolha outro na lista.".into(),
            ErroMic::Removido => "O microfone foi desligado ou trocado durante a gravação.".into(),
            ErroMic::EmUso => "Outro programa está usando o microfone só para ele. Feche-o e tente de novo.".into(),
            ErroMic::Outro(m) => format!("O microfone não abriu: {m}"),
        }
    }
}

impl From<windows_core::Error> for ErroMic {
    fn from(e: windows_core::Error) -> Self {
        let c = e.code();
        match c.0 as u32 {
            0x8007_0005 => ErroMic::Bloqueado,
            0x8007_0490 => ErroMic::Nenhum,
            _ if c == AUDCLNT_E_DEVICE_INVALIDATED || c == AUDCLNT_E_RESOURCES_INVALIDATED => ErroMic::Removido,
            _ if c == AUDCLNT_E_DEVICE_IN_USE => ErroMic::EmUso,
            n => ErroMic::Outro(Some(e.message()).filter(|m| !m.is_empty()).unwrap_or_else(|| format!("código {n:#010x}"))),
        }
    }
}

pub trait Captura {
    /// Acrescenta as amostras (intercaladas) que chegaram desde a última vez.
    fn ler(&mut self, sai: &mut Vec<i16>) -> Result<(), ErroMic>;
    /// Pausado, o aparelho para de mandar som.
    fn pausar(&mut self, sim: bool) -> Result<(), ErroMic>;
}

fn enumerador() -> windows_core::Result<IMMDeviceEnumerator> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
    }
}

/// Lê e solta um texto que o Windows alocou.
unsafe fn texto(p: windows::core::PWSTR) -> String {
    unsafe {
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as *const _));
        s
    }
}

unsafe fn descrever(d: &IMMDevice) -> windows_core::Result<Mic> {
    // Nome do aparelho (PKEY_Device_FriendlyName).
    let chave = windows::Win32::Foundation::PROPERTYKEY { fmtid: windows::core::GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0), pid: 14 };
    unsafe {
        let id = texto(d.GetId()?);
        let nome = d.OpenPropertyStore(STGM_READ).and_then(|s| s.GetValue(&chave)).map(|v| v.to_string()).unwrap_or_default();
        Ok(Mic { id, nome: if nome.trim().is_empty() { "Microfone".into() } else { nome } })
    }
}

/// Microfones ligados e o nome do padrão do Windows. Só pergunta: nenhum é aberto.
/// Não chame na thread da interface.
pub fn listar() -> (Vec<Mic>, Option<String>) {
    if crate::em_teste() {
        let m = |id: &str, nome: &str| Mic { id: id.into(), nome: nome.into() };
        let v = vec![
            m("falso:fala", "Microfone de teste (fala)"),
            m("falso:tom", "Microfone de teste (tom)"),
            m("falso:bloqueado", "Microfone bloqueado"),
            m("falso:removido", "Microfone que se solta"),
        ];
        return (v, Some("Microfone de teste (fala)".into()));
    }
    (|| unsafe {
        let e = enumerador()?;
        let c = e.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
        let v = (0..c.GetCount()?).filter_map(|i| descrever(&c.Item(i).ok()?).ok()).collect();
        let padrao = e.GetDefaultAudioEndpoint(eCapture, eConsole).ok().and_then(|d| descrever(&d).ok()).map(|m| m.nome);
        Ok::<_, windows_core::Error>((v, padrao))
    })()
    .unwrap_or_default()
}

/// Abre o microfone e começa a ouvir. `id` vazio é o padrão do Windows.
pub fn abrir(id: &str, canais: u16) -> Result<Box<dyn Captura>, ErroMic> {
    if crate::em_teste() {
        return Falso::abrir(id, canais).map(|f| Box::new(f) as Box<dyn Captura>);
    }
    Real::abrir(id, canais).map(|r| Box::new(r) as Box<dyn Captura>)
}

struct Real {
    cliente: IAudioClient,
    captura: IAudioCaptureClient,
    canais: usize,
}

impl Real {
    fn abrir(id: &str, canais: u16) -> Result<Real, ErroMic> {
        unsafe {
            let e = enumerador()?;
            let d = if id.is_empty() {
                e.GetDefaultAudioEndpoint(eCapture, eConsole)?
            } else {
                let d = e.GetDevice(&HSTRING::from(id)).map_err(|_| ErroMic::Ausente)?;
                if d.GetState()? != DEVICE_STATE_ACTIVE {
                    return Err(ErroMic::Ausente);
                }
                d
            };
            let cliente: IAudioClient = d.Activate(CLSCTX_ALL, None)?;
            let f = WAVEFORMATEX {
                wFormatTag: WAVE_FORMAT_PCM as u16,
                nChannels: canais,
                nSamplesPerSec: TAXA,
                nAvgBytesPerSec: TAXA * canais as u32 * 2,
                nBlockAlign: canais * 2,
                wBitsPerSample: 16,
                cbSize: 0,
            };
            // Folga de 2 s: um disco lento por um instante não corta a gravação.
            let bandeiras = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
            cliente.Initialize(AUDCLNT_SHAREMODE_SHARED, bandeiras, 20_000_000, 0, &f, None)?;
            let captura: IAudioCaptureClient = cliente.GetService()?;
            cliente.Start()?;
            Ok(Real { cliente, captura, canais: canais as usize })
        }
    }
}

impl Captura for Real {
    fn ler(&mut self, sai: &mut Vec<i16>) -> Result<(), ErroMic> {
        unsafe {
            while self.captura.GetNextPacketSize()? > 0 {
                let (mut p, mut n, mut fl) = (std::ptr::null_mut(), 0u32, 0u32);
                self.captura.GetBuffer(&mut p, &mut n, &mut fl, None, None)?;
                let k = n as usize * self.canais;
                if fl & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || p.is_null() {
                    sai.extend(std::iter::repeat_n(0i16, k));
                } else {
                    sai.extend_from_slice(std::slice::from_raw_parts(p as *const i16, k));
                }
                self.captura.ReleaseBuffer(n)?;
            }
        }
        Ok(())
    }

    fn pausar(&mut self, sim: bool) -> Result<(), ErroMic> {
        unsafe {
            if sim {
                self.cliente.Stop()?;
                self.cliente.Reset()?;
            } else {
                self.cliente.Start()?;
            }
        }
        Ok(())
    }
}

impl Drop for Real {
    fn drop(&mut self) {
        unsafe {
            let _ = self.cliente.Stop();
        }
    }
}

// ---------------------------------------------------------------- aparelhos de mentira

struct Falso {
    canais: usize,
    fala: bool,
    /// Segundos até o fio se soltar.
    solta: Option<f64>,
    antes: Option<Instant>,
    sobra: f64,
    n: u64,
}

impl Falso {
    fn abrir(id: &str, canais: u16) -> Result<Falso, ErroMic> {
        let (fala, solta) = match id {
            "" | "falso:fala" => (true, None),
            "falso:tom" => (false, None),
            "falso:removido" => (false, Some(2.0)),
            "falso:bloqueado" => return Err(ErroMic::Bloqueado),
            _ => return Err(ErroMic::Ausente),
        };
        Ok(Falso { canais: canais as usize, fala, solta, antes: Some(Instant::now()), sobra: 0.0, n: 0 })
    }
}

/// Tom de 440 Hz.
pub fn tom(n: u64) -> f32 {
    let f = (n * 440 % TAXA as u64) as f64 / TAXA as f64;
    (2.0 * std::f64::consts::PI * f).sin() as f32 * 0.5
}

/// Algo com cara de fala: sílabas, pausas entre frases e uma voz que sobe e desce.
pub fn fala(n: u64) -> f32 {
    let t = n as f64 / TAXA as f64;
    let frase = t % 3.7;
    if frase > 2.9 {
        return 0.002 * (t * 7919.0).sin() as f32;
    }
    let silaba = (t * 4.3 * std::f64::consts::PI).sin().abs().powf(0.7);
    let forca = 0.45 + 0.4 * (t * 1.7).sin() * (t * 0.9).cos();
    let altura = 2.0 * std::f64::consts::PI * (130.0 * t + 4.0 * (t * 2.1).sin());
    let voz: f64 = (1..=6).map(|k| (altura * k as f64).sin() / (1.0 + (k as f64 - 3.0).abs())).sum();
    (voz * silaba * forca * 0.28) as f32
}

impl Captura for Falso {
    fn ler(&mut self, sai: &mut Vec<i16>) -> Result<(), ErroMic> {
        let Some(antes) = self.antes else { return Ok(()) };
        let agora = Instant::now();
        self.sobra += (agora - antes).min(Duration::from_secs(2)).as_secs_f64() * TAXA as f64;
        self.antes = Some(agora);
        for _ in 0..self.sobra as u64 {
            let v = (if self.fala { fala(self.n) } else { tom(self.n) } * 32767.0) as i16;
            sai.extend(std::iter::repeat_n(v, self.canais));
            self.n += 1;
        }
        self.sobra = self.sobra.fract();
        match self.solta {
            Some(s) if self.n as f64 / TAXA as f64 >= s => Err(ErroMic::Removido),
            _ => Ok(()),
        }
    }

    fn pausar(&mut self, sim: bool) -> Result<(), ErroMic> {
        self.antes = (!sim).then(Instant::now);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aparelhos_de_teste_e_erros() {
        let (v, p) = listar();
        assert!(v.len() >= 3 && v.iter().all(|m| m.id.starts_with("falso:")) && p.is_some());
        assert_eq!(abrir("falso:bloqueado", 1).err(), Some(ErroMic::Bloqueado));
        assert_eq!(abrir("outro", 1).err(), Some(ErroMic::Ausente));
        assert_eq!(ErroMic::from(windows_core::Error::from(windows_core::HRESULT(0x8007_0005u32 as i32))), ErroMic::Bloqueado);
        assert_eq!(ErroMic::from(windows_core::Error::from(AUDCLNT_E_DEVICE_INVALIDATED)), ErroMic::Removido);
        assert!((0..TAXA as u64 * 8).all(|n| fala(n).abs() < 1.0));
    }
}
