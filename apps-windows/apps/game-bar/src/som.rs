//! Volume geral e por programa (WASAPI). Uma linha própria, só enquanto o widget Som está na
//! tela. Trocar a saída padrão não tem jeito documentado: isso fica com a tela do Windows.

// Os nomes da interface do volume são os do Windows.
#![allow(non_snake_case)]

use crate::sistema::{Figura, caminho_do_processo, icone, nome_do_programa};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree, STGM_READ};
use windows::core::{BOOL, GUID, HRESULT, Interface, Result};

/// O volume geral fica numa parte do Windows que a lista de recursos da raiz não liga.
#[windows_core::interface("5CDF2C82-841E-4546-9722-0CF74078229A")]
unsafe trait IAudioEndpointVolume: windows_core::IUnknown {
    fn RegisterControlChangeNotify(&self, p: *mut core::ffi::c_void) -> HRESULT;
    fn UnregisterControlChangeNotify(&self, p: *mut core::ffi::c_void) -> HRESULT;
    fn GetChannelCount(&self, n: *mut u32) -> HRESULT;
    fn SetMasterVolumeLevel(&self, db: f32, quem: *const GUID) -> HRESULT;
    fn SetMasterVolumeLevelScalar(&self, v: f32, quem: *const GUID) -> HRESULT;
    fn GetMasterVolumeLevel(&self, db: *mut f32) -> HRESULT;
    fn GetMasterVolumeLevelScalar(&self, v: *mut f32) -> HRESULT;
    fn SetChannelVolumeLevel(&self, canal: u32, db: f32, quem: *const GUID) -> HRESULT;
    fn SetChannelVolumeLevelScalar(&self, canal: u32, v: f32, quem: *const GUID) -> HRESULT;
    fn GetChannelVolumeLevel(&self, canal: u32, db: *mut f32) -> HRESULT;
    fn GetChannelVolumeLevelScalar(&self, canal: u32, v: *mut f32) -> HRESULT;
    fn SetMute(&self, mudo: BOOL, quem: *const GUID) -> HRESULT;
    fn GetMute(&self, mudo: *mut BOOL) -> HRESULT;
}

#[derive(Clone)]
pub struct App {
    /// Caminho do programa (ou "sistema"): junta os vários sons do mesmo programa.
    pub chave: String,
    pub nome: String,
    pub volume: f32,
    pub mudo: bool,
    pub icone: Arc<Figura>,
}

#[derive(Clone, Default)]
pub struct Leitura {
    /// `None` = nenhuma saída de som ligada.
    pub saida: Option<String>,
    pub geral: f32,
    pub mudo: bool,
    pub apps: Vec<App>,
}

pub enum Pedido {
    Geral(f32),
    MudoGeral(bool),
    App(String, f32),
    MudoApp(String, bool),
}

pub struct Som(Sender<Pedido>);

impl Som {
    pub fn ligar(avisar: impl Fn(Leitura) + Send + 'static) -> Som {
        let (tx, rx) = channel();
        std::thread::spawn(move || cuidar(rx, avisar));
        Som(tx)
    }

    pub fn pedir(&self, p: Pedido) {
        let _ = self.0.send(p);
    }
}

/// Arrastar o volume gera muitos pedidos: de cada alvo só vale o último.
fn juntar(v: Vec<Pedido>) -> Vec<Pedido> {
    let alvo = |p: &Pedido| match p {
        Pedido::Geral(_) => (0, String::new()),
        Pedido::MudoGeral(_) => (1, String::new()),
        Pedido::App(c, _) => (2, c.clone()),
        Pedido::MudoApp(c, _) => (3, c.clone()),
    };
    let mut m = BTreeMap::new();
    v.into_iter().for_each(|p| drop(m.insert(alvo(&p), p)));
    m.into_values().collect()
}

fn cuidar(rx: Receiver<Pedido>, avisar: impl Fn(Leitura)) {
    let _com = crate::sistema::Com::novo();
    let mut mesa: Box<dyn Mesa> = if crate::sistema::em_teste() { Box::new(Falsa::nova()) } else { Box::new(Verdadeira::default()) };
    avisar(mesa.ler());
    loop {
        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(p) => {
                let v = juntar(std::iter::once(p).chain(rx.try_iter()).collect());
                v.iter().for_each(|p| mesa.mudar(p));
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        avisar(mesa.ler());
    }
}

trait Mesa {
    fn ler(&mut self) -> Leitura;
    fn mudar(&mut self, p: &Pedido);
}

// ------------------------------------------------------------ a de verdade

#[derive(Default)]
struct Verdadeira {
    /// Nome e ícone não mudam: lidos uma vez por programa.
    conhecidos: HashMap<String, (String, Arc<Figura>)>,
    pids: HashMap<u32, Option<PathBuf>>,
}

fn saida() -> Result<IMMDevice> {
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        e.GetDefaultAudioEndpoint(eRender, eConsole)
    }
}

/// PKEY_Device_FriendlyName
const NOME: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0), pid: 14 };

fn nome_da_saida(d: &IMMDevice) -> Result<String> {
    unsafe {
        let mut v = d.OpenPropertyStore(STGM_READ)?.GetValue(&NOME)?;
        let p = PropVariantToStringAlloc(&v);
        let _ = PropVariantClear(&mut v);
        let p = p?;
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as *const _));
        Ok(s)
    }
}

fn sessoes(d: &IMMDevice) -> Result<Vec<(u32, bool, ISimpleAudioVolume)>> {
    unsafe {
        let m: IAudioSessionManager2 = d.Activate(CLSCTX_ALL, None)?;
        let e = m.GetSessionEnumerator()?;
        let mut v = Vec::new();
        for i in 0..e.GetCount()? {
            let Ok(c) = e.GetSession(i) else { continue };
            if c.GetState().is_ok_and(|s| s == AudioSessionStateExpired) {
                continue;
            }
            let (Ok(c2), Ok(vol)) = (c.cast::<IAudioSessionControl2>(), c.cast::<ISimpleAudioVolume>()) else { continue };
            v.push((c2.GetProcessId().unwrap_or(0), c2.IsSystemSoundsSession().0 == 0, vol));
        }
        Ok(v)
    }
}

const SISTEMA: &str = "sistema";

impl Verdadeira {
    fn chave(&mut self, pid: u32, do_sistema: bool) -> String {
        if do_sistema || pid == 0 {
            return SISTEMA.into();
        }
        // O número pode ser de outro programa daqui a pouco, mas a sessão some junto com ele.
        match self.pids.entry(pid).or_insert_with(|| caminho_do_processo(pid)) {
            Some(p) => p.to_string_lossy().into_owned(),
            None => format!("programa {pid}"),
        }
    }

    fn app(&mut self, chave: &str) -> (String, Arc<Figura>) {
        self.conhecidos
            .entry(chave.to_string())
            .or_insert_with(|| match chave {
                SISTEMA => ("Sons do sistema".into(), Arc::default()),
                c if c.starts_with("programa ") => ("Programa protegido".into(), Arc::default()),
                c => {
                    let p = PathBuf::from(c);
                    (nome_do_programa(&p), Arc::new(icone(&p).unwrap_or_default()))
                }
            })
            .clone()
    }

    fn tentar(&mut self) -> Result<Leitura> {
        let d = saida()?;
        let mut l = Leitura { saida: Some(nome_da_saida(&d).unwrap_or_else(|_| "Saída de som".into())), ..Default::default() };
        unsafe {
            let v: IAudioEndpointVolume = d.Activate(CLSCTX_ALL, None)?;
            let mut mudo = BOOL(0);
            v.GetMasterVolumeLevelScalar(&mut l.geral).ok()?;
            v.GetMute(&mut mudo).ok()?;
            l.mudo = mudo.as_bool();
        }
        let todas = sessoes(&d)?;
        self.pids.retain(|p, _| todas.iter().any(|s| s.0 == *p));
        for (pid, sis, vol) in todas {
            let chave = self.chave(pid, sis);
            let (volume, mudo) = unsafe { (vol.GetMasterVolume().unwrap_or(1.0), vol.GetMute().is_ok_and(|m| m.as_bool())) };
            match l.apps.iter_mut().find(|a| a.chave == chave) {
                Some(a) => {
                    a.volume = a.volume.max(volume);
                    a.mudo &= mudo;
                }
                None => {
                    let (nome, icone) = self.app(&chave);
                    l.apps.push(App { chave, nome, volume, mudo, icone });
                }
            }
        }
        // Ordem fixa: a lista não dança a cada segundo.
        l.apps.sort_by(|a, b| (a.chave != SISTEMA, a.nome.to_lowercase(), &a.chave).cmp(&(b.chave != SISTEMA, b.nome.to_lowercase(), &b.chave)));
        Ok(l)
    }

    fn aplicar(&mut self, p: &Pedido) -> Result<()> {
        let d = saida()?;
        let quem = std::ptr::null();
        unsafe {
            match p {
                Pedido::Geral(v) => d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)?.SetMasterVolumeLevelScalar(v.clamp(0.0, 1.0), quem).ok()?,
                Pedido::MudoGeral(m) => d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)?.SetMute((*m).into(), quem).ok()?,
                Pedido::App(c, _) | Pedido::MudoApp(c, _) => {
                    for (pid, sis, vol) in sessoes(&d)? {
                        if self.chave(pid, sis) != *c {
                            continue;
                        }
                        match p {
                            Pedido::App(_, v) => vol.SetMasterVolume(v.clamp(0.0, 1.0), quem)?,
                            Pedido::MudoApp(_, m) => vol.SetMute(*m, quem)?,
                            _ => {}
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

impl Mesa for Verdadeira {
    fn ler(&mut self) -> Leitura {
        self.tentar().unwrap_or_default()
    }
    fn mudar(&mut self, p: &Pedido) {
        // Se não deu, a leitura seguinte mostra o volume que ficou.
        let _ = self.aplicar(p);
    }
}

// ------------------------------------------------------------ a de teste

struct Falsa(Leitura);

impl Falsa {
    fn nova() -> Falsa {
        let app = |nome: &str, volume, mudo, c: [u8; 3]| {
            let fig = image::RgbaImage::from_fn(32, 32, |x, y| {
                let d = (x as i32 - 16).pow(2) + (y as i32 - 16).pow(2);
                image::Rgba([c[0], c[1], c[2], if d < 200 { 255 } else { 0 }])
            });
            App { chave: nome.into(), nome: nome.into(), volume, mudo, icone: Arc::new(Figura::de(fig)) }
        };
        Falsa(Leitura {
            saida: Some("Alto-falantes de Teste".into()),
            geral: 0.62,
            mudo: false,
            apps: vec![app("Jogo de Teste", 1.0, false, [240, 160, 60]), app("Navegador Inventado", 0.45, false, [90, 150, 240]), app("Conversa Falsa", 0.8, true, [130, 200, 120])],
        })
    }
}

impl Mesa for Falsa {
    fn ler(&mut self) -> Leitura {
        self.0.clone()
    }
    fn mudar(&mut self, p: &Pedido) {
        let l = &mut self.0;
        match p {
            Pedido::Geral(v) => l.geral = v.clamp(0.0, 1.0),
            Pedido::MudoGeral(m) => l.mudo = *m,
            Pedido::App(c, v) => l.apps.iter_mut().filter(|a| a.chave == *c).for_each(|a| a.volume = v.clamp(0.0, 1.0)),
            Pedido::MudoApp(c, m) => l.apps.iter_mut().filter(|a| a.chave == *c).for_each(|a| a.mudo = *m),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrastar_vale_o_ultimo_de_cada() {
        let v = juntar(vec![Pedido::Geral(0.1), Pedido::App("a".into(), 0.2), Pedido::Geral(0.9), Pedido::App("b".into(), 0.3), Pedido::App("a".into(), 0.4)]);
        assert_eq!(v.len(), 3);
        assert!(v.iter().any(|p| matches!(p, Pedido::Geral(x) if *x == 0.9)));
        assert!(v.iter().any(|p| matches!(p, Pedido::App(c, x) if c == "a" && *x == 0.4)));
    }

    #[test]
    fn em_teste_a_mesa_e_falsa() {
        let (tx, rx) = channel();
        let s = Som::ligar(move |l| drop(tx.send(l)));
        let l = rx.recv_timeout(Duration::from_secs(20)).unwrap();
        assert_eq!((l.apps.len(), l.saida.as_deref()), (3, Some("Alto-falantes de Teste")));
        s.pedir(Pedido::App("Jogo de Teste".into(), 7.0));
        s.pedir(Pedido::MudoGeral(true));
        let l = (0..3).map(|_| rx.recv_timeout(Duration::from_secs(20)).unwrap()).find(|l| l.mudo).unwrap();
        assert_eq!(l.apps[0].volume, 1.0);
    }
}
