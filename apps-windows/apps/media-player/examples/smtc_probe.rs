//! Confere o painel de mídia do Windows: lista as sessões de mídia ativas (título,
//! artista, álbum, estado, se há capa) e, opcionalmente, manda um comando para a
//! sessão cujo id contém "media-player".
//!
//! Uso: cargo run -p media-player --example smtc_probe [toggle|next|prev|pause|play]
//! Tudo local (API do próprio Windows); nenhuma chamada de rede.

use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;

fn main() -> windows::core::Result<()> {
    let cmd = std::env::args().nth(1);
    let mgr = Manager::RequestAsync()?.get()?;
    let sessions = mgr.GetSessions()?;
    println!("sessões: {}", sessions.Size()?);
    for s in &sessions {
        let id = s.SourceAppUserModelId()?.to_string();
        let props = s.TryGetMediaPropertiesAsync()?.get()?;
        let status = s.GetPlaybackInfo()?.PlaybackStatus()?;
        let thumb = props.Thumbnail().is_ok();
        let tl = s.GetTimelineProperties()?;
        println!(
            "- app={id}\n  titulo={:?} artista={:?} album={:?}\n  estado={:?} capa={thumb} posicao={:.1}s fim={:.1}s",
            props.Title()?.to_string(),
            props.Artist()?.to_string(),
            props.AlbumTitle()?.to_string(),
            status,
            tl.Position()?.Duration as f64 / 1e7,
            tl.EndTime()?.Duration as f64 / 1e7,
        );
        if id.to_lowercase().contains("media-player") {
            if let Some(c) = cmd.as_deref() {
                let ok = match c {
                    "toggle" => s.TryTogglePlayPauseAsync()?.get()?,
                    "next" => s.TrySkipNextAsync()?.get()?,
                    "prev" => s.TrySkipPreviousAsync()?.get()?,
                    "pause" => s.TryPauseAsync()?.get()?,
                    "play" => s.TryPlayAsync()?.get()?,
                    _ => false,
                };
                println!("  comando {c}: {ok}");
            }
        }
    }
    Ok(())
}
