//! Transmitir para um aparelho (TV, caixa de som) pelo seletor do próprio Windows.
//!
//! É a única parte do app que faz o Windows falar com a rede local, e só depois do clique da
//! pessoa: nada aqui é criado antes disso. O Windows manda o arquivo; o nosso som fica parado.

use std::sync::{Arc, Mutex};

use windows::Foundation::{Rect, TimeSpan, TypedEventHandler};
use windows::Media::Casting::{
    CastingConnection, CastingConnectionErrorStatus, CastingConnectionState, CastingDevicePicker, CastingDeviceSelectedEventArgs,
};
use windows::Media::Core::MediaSource;
use windows::Media::Playback::{MediaPlaybackState, MediaPlayer};
use windows::Storage::StorageFile;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Shell::IInitializeWithWindow;
use windows_core::{HSTRING, IInspectable, Interface, Ref};

type Res<T> = windows_core::Result<T>;

pub enum Evento {
    Ligou(String),
    Falhou(String),
    Caiu,
    Terminou,
}

#[derive(Default)]
struct Ligacao {
    jogador: Option<MediaPlayer>,
    conexao: Option<CastingConnection>,
}

pub struct Transmissor {
    _seletor: CastingDevicePicker,
    lig: Arc<Mutex<Ligacao>>,
}

type Avisar = Arc<dyn Fn(Evento) + Send + Sync>;

fn motivo(s: CastingConnectionErrorStatus) -> &'static str {
    match s {
        CastingConnectionErrorStatus::DeviceDidNotRespond => "o aparelho não respondeu",
        CastingConnectionErrorStatus::DeviceError => "o aparelho deu erro",
        CastingConnectionErrorStatus::DeviceLocked => "o aparelho está em uso",
        CastingConnectionErrorStatus::ProtectedPlaybackFailed => "o arquivo é protegido",
        CastingConnectionErrorStatus::InvalidCastingSource => "o aparelho não aceita este arquivo",
        _ => "motivo desconhecido",
    }
}

impl Transmissor {
    /// Abre o seletor do Windows ao lado do botão. `pos` em segundos, de onde continuar.
    pub fn escolher(hwnd: isize, onde: (f32, f32), arquivo: &str, pos: f64, video: bool, avisar: Avisar) -> Result<Transmissor, String> {
        if fluent::em_teste() || cfg!(test) {
            return Err("transmitir fica desligado em teste".into());
        }
        let r = (|| -> Res<Transmissor> {
            let s = CastingDevicePicker::new()?;
            // Num programa comum o seletor precisa saber em que janela aparecer.
            unsafe { s.cast::<IInitializeWithWindow>()?.Initialize(HWND(hwnd as *mut _))? };
            let f = s.Filter()?;
            f.SetSupportsVideo(video)?;
            f.SetSupportsAudio(!video)?;
            let lig = Arc::new(Mutex::new(Ligacao::default()));
            let (l, arq) = (lig.clone(), arquivo.to_string());
            s.CastingDeviceSelected(&TypedEventHandler::new(move |_: Ref<CastingDevicePicker>, a: Ref<CastingDeviceSelectedEventArgs>| {
                let Some(a) = a.as_ref() else { return Ok(()) };
                let ap = a.SelectedCastingDevice()?;
                let nome = ap.FriendlyName()?.to_string();
                let con = ap.CreateCastingConnection()?;
                let (l, arq, av) = (l.clone(), arq.clone(), avisar.clone());
                // Ligar demora: fora da thread da interface.
                std::thread::spawn(move || {
                    crate::mf::iniciar();
                    match ligar(&con, &arq, pos, av.clone()) {
                        Ok(j) => {
                            if let Ok(mut g) = l.lock() {
                                *g = Ligacao { jogador: Some(j), conexao: Some(con) };
                            }
                            av(Evento::Ligou(nome));
                        }
                        Err(e) => av(Evento::Falhou(e)),
                    }
                });
                Ok(())
            }))?;
            s.Show(Rect { X: onde.0, Y: onde.1, Width: 1.0, Height: 1.0 })?;
            Ok(Transmissor { _seletor: s, lig })
        })();
        r.map_err(|e| e.message().to_string())
    }

    fn com(&self, f: impl FnOnce(&MediaPlayer) -> Res<()>) {
        if let Ok(g) = self.lig.lock() {
            if let Some(j) = &g.jogador {
                if let Err(e) = f(j) {
                    eprintln!("transmissão: {e}");
                }
            }
        }
    }

    pub fn ligado(&self) -> bool {
        self.lig.lock().is_ok_and(|g| g.jogador.is_some())
    }

    pub fn tocar(&self, v: bool) {
        self.com(|j| if v { j.Play() } else { j.Pause() });
    }

    pub fn ir(&self, s: f64) {
        self.com(|j| j.PlaybackSession()?.SetPosition(TimeSpan { Duration: (s * 1e7) as i64 }));
    }

    pub fn posicao(&self) -> Option<f64> {
        let g = self.lig.lock().ok()?;
        Some(g.jogador.as_ref()?.PlaybackSession().ok()?.Position().ok()?.Duration as f64 / 1e7)
    }

    pub fn volume(&self, v: f64) {
        self.com(|j| j.SetVolume(v));
    }
}

impl Drop for Transmissor {
    fn drop(&mut self) {
        let Ok(mut g) = self.lig.lock() else { return };
        let l = std::mem::take(&mut *g);
        // Desligar também conversa com o aparelho: não segura a interface.
        std::thread::spawn(move || {
            if let Some(j) = l.jogador {
                let _ = j.Pause();
                let _ = j.Close();
            }
            if let Some(c) = l.conexao {
                let _ = c.DisconnectAsync().and_then(|d| d.get());
            }
        });
    }
}

fn ligar(con: &CastingConnection, arq: &str, pos: f64, av: Avisar) -> Result<MediaPlayer, String> {
    let texto = |e: windows_core::Error| e.message().to_string();
    let j = (|| -> Res<MediaPlayer> {
        let f = StorageFile::GetFileFromPathAsync(&HSTRING::from(arq))?.get()?;
        let j = MediaPlayer::new()?;
        j.SetAutoPlay(false)?;
        // As teclas de mídia continuam com o app, não com este tocador.
        j.CommandManager()?.SetIsEnabled(false)?;
        j.SetSource(&MediaSource::CreateFromStorageFile(&f)?)?;
        Ok(j)
    })()
    .map_err(texto)?;
    let st = (|| -> Res<CastingConnectionErrorStatus> { con.RequestStartCastingAsync(&j.GetAsCastingSource()?)?.get() })().map_err(texto)?;
    if st != CastingConnectionErrorStatus::Succeeded {
        let _ = j.Close();
        return Err(motivo(st).into());
    }
    let a = av.clone();
    let _ = con.StateChanged(&TypedEventHandler::new(move |c: Ref<CastingConnection>, _: Ref<IInspectable>| {
        if c.as_ref().is_some_and(|c| c.State().is_ok_and(|s| s == CastingConnectionState::Disconnected)) {
            a(Evento::Caiu);
        }
        Ok(())
    }));
    let _ = j.MediaEnded(&TypedEventHandler::new(move |_: Ref<MediaPlayer>, _: Ref<IInspectable>| {
        av(Evento::Terminou);
        Ok(())
    }));
    // Só começa a tocar com o aparelho ligado, para não sair som duas vezes.
    if let Ok(s) = j.PlaybackSession() {
        let _ = s.SetPosition(TimeSpan { Duration: (pos * 1e7) as i64 });
        if s.PlaybackState().is_ok_and(|p| p != MediaPlaybackState::Playing) {
            let _ = j.Play();
        }
    }
    Ok(j)
}
