//! Teclas de mídia e painel de mídia do Windows (System Media Transport Controls).
//!
//! Para um app Win32 o objeto vem de `ISystemMediaTransportControlsInterop::GetForWindow`.
//! Título, artista, álbum e capa são entregues ao Windows a partir dos dados locais
//! (a capa é o PNG do cache local de capas). Nenhuma chamada de rede.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use windows::Foundation::{TimeSpan, TypedEventHandler};
use windows::Media::{
    MediaPlaybackStatus, MediaPlaybackType, PlaybackPositionChangeRequestedEventArgs, SystemMediaTransportControls,
    SystemMediaTransportControlsButton, SystemMediaTransportControlsButtonPressedEventArgs,
    SystemMediaTransportControlsTimelineProperties,
};
use windows::Storage::StorageFile;
use windows::Storage::Streams::RandomAccessStreamReference;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::WinRT::ISystemMediaTransportControlsInterop;
use windows_core::{HSTRING, Ref};

#[derive(Clone, Copy, Debug)]
pub enum Command {
    Play,
    Pause,
    Stop,
    Next,
    Previous,
    Seek(f64),
}

pub struct Smtc {
    ctl: SystemMediaTransportControls,
    /// Geração da mídia atual: a capa carregada em segundo plano só é aplicada
    /// se a faixa ainda for a mesma.
    generation: Arc<AtomicU64>,
}

fn span(secs: f64) -> TimeSpan {
    TimeSpan { Duration: (secs.max(0.0) * 10_000_000.0) as i64 }
}

impl Smtc {
    /// Liga os controles à janela `hwnd`. `on_command` é chamado numa thread do
    /// Windows (não na da interface).
    pub fn new(hwnd: isize, on_command: impl Fn(Command) + Send + Sync + 'static) -> windows_core::Result<Smtc> {
        let interop = windows_core::factory::<SystemMediaTransportControls, ISystemMediaTransportControlsInterop>()?;
        let ctl: SystemMediaTransportControls = unsafe { interop.GetForWindow(HWND(hwnd as *mut _))? };
        ctl.SetIsEnabled(true)?;
        ctl.SetIsPlayEnabled(true)?;
        ctl.SetIsPauseEnabled(true)?;
        ctl.SetIsStopEnabled(true)?;
        ctl.SetIsNextEnabled(true)?;
        ctl.SetIsPreviousEnabled(true)?;
        ctl.SetPlaybackStatus(MediaPlaybackStatus::Closed)?;
        let cb = Arc::new(on_command);
        let c = cb.clone();
        ctl.ButtonPressed(&TypedEventHandler::new(
            move |_: Ref<SystemMediaTransportControls>, args: Ref<SystemMediaTransportControlsButtonPressedEventArgs>| {
                if let Some(a) = args.as_ref() {
                    let cmd = match a.Button()? {
                        SystemMediaTransportControlsButton::Play => Some(Command::Play),
                        SystemMediaTransportControlsButton::Pause => Some(Command::Pause),
                        SystemMediaTransportControlsButton::Stop => Some(Command::Stop),
                        SystemMediaTransportControlsButton::Next => Some(Command::Next),
                        SystemMediaTransportControlsButton::Previous => Some(Command::Previous),
                        _ => None,
                    };
                    if let Some(cmd) = cmd {
                        c(cmd);
                    }
                }
                Ok(())
            },
        ))?;
        let c = cb.clone();
        ctl.PlaybackPositionChangeRequested(&TypedEventHandler::new(
            move |_: Ref<SystemMediaTransportControls>, args: Ref<PlaybackPositionChangeRequestedEventArgs>| {
                if let Some(a) = args.as_ref() {
                    let pos = a.RequestedPlaybackPosition()?;
                    c(Command::Seek(pos.Duration as f64 / 10_000_000.0));
                }
                Ok(())
            },
        ))?;
        Ok(Smtc { ctl, generation: Arc::new(AtomicU64::new(0)) })
    }

    /// Mostra a mídia atual no painel do Windows. `cover` é um arquivo de imagem local.
    pub fn set_media(&self, title: &str, artist: &str, album: &str, video: bool, cover: Option<&str>) {
        let generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        let r = (|| -> windows_core::Result<()> {
            let du = self.ctl.DisplayUpdater()?;
            du.ClearAll()?;
            if video {
                du.SetType(MediaPlaybackType::Video)?;
                let vp = du.VideoProperties()?;
                vp.SetTitle(&HSTRING::from(title))?;
            } else {
                du.SetType(MediaPlaybackType::Music)?;
                let mp = du.MusicProperties()?;
                mp.SetTitle(&HSTRING::from(title))?;
                mp.SetArtist(&HSTRING::from(artist))?;
                mp.SetAlbumArtist(&HSTRING::from(artist))?;
                mp.SetAlbumTitle(&HSTRING::from(album))?;
            }
            du.Update()
        })();
        if let Err(e) = r {
            eprintln!("SMTC: {e}");
        }
        // A capa sai de um arquivo local; abrir o StorageFile é assíncrono, então
        // fica numa thread à parte para não travar a interface.
        let Some(cover) = cover.map(str::to_string) else { return };
        let ctl = self.ctl.clone();
        let gen_now = self.generation.clone();
        std::thread::spawn(move || {
            let r = (|| -> windows_core::Result<()> {
                let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(cover.as_str()))?.get()?;
                let stream = RandomAccessStreamReference::CreateFromFile(&file)?;
                if gen_now.load(Ordering::SeqCst) != generation {
                    return Ok(());
                }
                let du = ctl.DisplayUpdater()?;
                du.SetThumbnail(&stream)?;
                du.Update()
            })();
            if let Err(e) = r {
                eprintln!("SMTC (capa): {e}");
            }
        });
    }

    pub fn clear(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        if let Ok(du) = self.ctl.DisplayUpdater() {
            let _ = du.ClearAll();
            let _ = du.Update();
        }
        let _ = self.ctl.SetPlaybackStatus(MediaPlaybackStatus::Closed);
    }

    pub fn set_playing(&self, playing: bool) {
        let s = if playing { MediaPlaybackStatus::Playing } else { MediaPlaybackStatus::Paused };
        let _ = self.ctl.SetPlaybackStatus(s);
    }

    /// Linha do tempo (barra de progresso no painel do Windows).
    pub fn set_timeline(&self, position: f64, duration: f64) {
        let r = (|| -> windows_core::Result<()> {
            let tl = SystemMediaTransportControlsTimelineProperties::new()?;
            let duration = duration.max(0.0);
            tl.SetStartTime(span(0.0))?;
            tl.SetMinSeekTime(span(0.0))?;
            tl.SetEndTime(span(duration))?;
            tl.SetMaxSeekTime(span(duration))?;
            tl.SetPosition(span(position.min(duration)))?;
            self.ctl.UpdateTimelineProperties(&tl)
        })();
        if let Err(e) = r {
            eprintln!("SMTC (linha do tempo): {e}");
        }
    }
}
