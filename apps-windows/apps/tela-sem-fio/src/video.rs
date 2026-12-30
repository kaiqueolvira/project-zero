//! Toca a fonte de mídia do Windows e entrega cada quadro como imagem.

use std::sync::Mutex;
use windows::Foundation::TypedEventHandler;
use windows::Graphics::DirectX::Direct3D11::IDirect3DSurface;
use windows::Media::Core::MediaSource;
use windows::Media::Playback::{MediaPlayer, MediaPlayerFailedEventArgs};
use windows::Win32::Foundation::{E_FAIL, HMODULE};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_WARP;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::IDXGISurface;
use windows::Win32::System::WinRT::Direct3D11::CreateDirect3D11SurfaceFromDXGISurface;
use windows::core::{Error, IInspectable, Interface, Ref, Result};

/// RGB, linha a linha, sem sobras.
pub struct Quadro {
    pub w: u32,
    pub h: u32,
    pub rgb: Vec<u8>,
}

impl Quadro {
    /// Degradê que anda, para ver a tela funcionando sem aparelho.
    pub fn de_mentira(n: u32) -> Quadro {
        let (w, h) = (640u32, 360u32);
        let mut rgb = Vec::with_capacity((w * h * 3) as usize);
        for y in 0..h {
            for x in 0..w {
                rgb.extend([((x + n * 8) % 256) as u8, (y * 255 / h) as u8, 160]);
            }
        }
        Quadro { w, h, rgb }
    }
}

struct Placa {
    dev: ID3D11Device,
    ctx: ID3D11DeviceContext,
    alvo: Option<Alvo>,
}
// SAFETY: objetos do Direct3D 11 servem em qualquer thread; o Mutex do `Tocador` deixa uma
// por vez e a placa está em modo protegido.
unsafe impl Send for Alvo {}
struct Alvo {
    tam: (u32, u32),
    tex: ID3D11Texture2D,
    leitura: ID3D11Texture2D,
    sup: IDirect3DSurface,
}

impl Placa {
    fn nova() -> Result<Placa> {
        let mut r = Err(Error::from(E_FAIL));
        // Sem placa que sirva, o Windows desenha no processador.
        for (tipo, op) in [
            (D3D_DRIVER_TYPE_HARDWARE, D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT),
            (D3D_DRIVER_TYPE_HARDWARE, D3D11_CREATE_DEVICE_BGRA_SUPPORT),
            (D3D_DRIVER_TYPE_WARP, D3D11_CREATE_DEVICE_BGRA_SUPPORT),
        ] {
            let (mut d, mut c) = (None, None);
            r = unsafe { D3D11CreateDevice(None, tipo, HMODULE::default(), op, None, D3D11_SDK_VERSION, Some(&mut d), None, Some(&mut c)) };
            if let (Ok(()), Some(dev), Some(ctx)) = (&r, d, c) {
                unsafe {
                    let _ = dev.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);
                }
                return Ok(Placa { dev, ctx, alvo: None });
            }
        }
        Err(r.err().unwrap_or_else(|| Error::from(E_FAIL)))
    }

    fn quadro(&mut self, p: &MediaPlayer) -> Result<Option<Quadro>> {
        let s = p.PlaybackSession()?;
        let (w, h) = (s.NaturalVideoWidth()?, s.NaturalVideoHeight()?);
        if w == 0 || h == 0 {
            return Ok(None);
        }
        let k = (1920. / w as f64).min(1080. / h.min(w) as f64).min(1.);
        let tam = (((w as f64 * k) as u32).max(2), ((h as f64 * k) as u32).max(2));
        unsafe {
            if self.alvo.as_ref().is_none_or(|a| a.tam != tam) {
                let d = D3D11_TEXTURE2D_DESC {
                    Width: tam.0,
                    Height: tam.1,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Usage: D3D11_USAGE_DEFAULT,
                    BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
                    CPUAccessFlags: 0,
                    MiscFlags: 0,
                };
                let l = D3D11_TEXTURE2D_DESC { Usage: D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..d };
                let (mut t, mut u) = (None, None);
                self.dev.CreateTexture2D(&d, None, Some(&mut t))?;
                self.dev.CreateTexture2D(&l, None, Some(&mut u))?;
                let (Some(tex), Some(leitura)) = (t, u) else { return Err(E_FAIL.into()) };
                let sup = CreateDirect3D11SurfaceFromDXGISurface(&tex.cast::<IDXGISurface>()?)?.cast()?;
                self.alvo = Some(Alvo { tam, tex, leitura, sup });
            }
            let Some(a) = &self.alvo else { return Ok(None) };
            p.CopyFrameToVideoSurface(&a.sup)?;
            self.ctx.CopyResource(&a.leitura, &a.tex);
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            self.ctx.Map(&a.leitura, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
            let mut rgb = Vec::with_capacity((tam.0 * tam.1 * 3) as usize);
            for y in 0..tam.1 as usize {
                // SAFETY: cada linha tem RowPitch bytes, pelo menos 4 por ponto.
                let l = std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), tam.0 as usize * 4);
                for c in l.chunks_exact(4) {
                    rgb.extend([c[2], c[1], c[0]]);
                }
            }
            self.ctx.Unmap(&a.leitura, 0);
            Ok(Some(Quadro { w: tam.0, h: tam.1, rgb }))
        }
    }
}

pub struct Tocador(MediaPlayer);

impl Tocador {
    pub fn novo(m: &MediaSource, quadro: impl Fn(Quadro) + Send + Sync + 'static, falhou: impl Fn(String) + Send + Sync + 'static) -> Result<Tocador> {
        let p = MediaPlayer::new()?;
        p.SetIsVideoFrameServerEnabled(true)?;
        p.SetRealTimePlayback(true)?;
        p.SetAutoPlay(true)?;
        // Sem os botões de mídia do Windows: é a tela de outro aparelho, não uma música.
        p.CommandManager()?.SetIsEnabled(false)?;
        let placa = Mutex::new(Placa::nova()?);
        p.VideoFrameAvailable(&TypedEventHandler::new(move |p: Ref<MediaPlayer>, _: Ref<IInspectable>| {
            // Se o quadro anterior ainda está sendo lido, este fica para trás.
            if let (Some(p), Ok(mut d)) = (p.as_ref(), placa.try_lock()) {
                if let Ok(Some(q)) = d.quadro(p) {
                    quadro(q);
                }
            }
            Ok(())
        }))?;
        p.MediaFailed(&TypedEventHandler::new(move |_: Ref<MediaPlayer>, a: Ref<MediaPlayerFailedEventArgs>| {
            let e = a.as_ref().and_then(|a| a.ExtendedErrorCode().ok()).map_or(0, |e| e.0 as u32);
            falhou(format!("o vídeo não abriu (código {e:#010x})."));
            Ok(())
        }))?;
        p.SetSource(m)?;
        p.Play()?;
        Ok(Tocador(p))
    }
    pub fn som(&self, v: f64) {
        let _ = self.0.SetVolume(v.clamp(0., 1.));
    }
}
impl Drop for Tocador {
    fn drop(&mut self) {
        let _ = self.0.Pause();
        let _ = self.0.Close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::mpsc::channel;
    use std::time::Duration;
    use windows::Foundation::TimeSpan;
    use windows::Media::Core::*;
    use windows::Media::MediaProperties::{MediaEncodingSubtypes, VideoEncodingProperties};
    use windows::Storage::Streams::DataWriter;

    /// Um vídeo inventado, sem som, passa pelo mesmo caminho da tela recebida.
    #[test]
    fn quadros_de_um_video_inventado() {
        let _ = unsafe { windows::Win32::System::WinRT::RoInitialize(windows::Win32::System::WinRT::RO_INIT_MULTITHREADED) };
        let prop = VideoEncodingProperties::CreateUncompressed(&MediaEncodingSubtypes::Bgra8().unwrap(), 320, 180).unwrap();
        let f = prop.FrameRate().unwrap();
        f.SetNumerator(30).unwrap();
        f.SetDenominator(1).unwrap();
        let fonte = MediaStreamSource::CreateFromDescriptor(&VideoStreamDescriptor::Create(&prop).unwrap()).unwrap();
        fonte.SetBufferTime(TimeSpan { Duration: 0 }).unwrap();
        let n = Arc::new(AtomicU32::new(0));
        fonte
            .SampleRequested(&TypedEventHandler::new(move |_, a: Ref<MediaStreamSourceSampleRequestedEventArgs>| {
                let k = n.fetch_add(1, Ordering::Relaxed);
                if let (Some(a), true) = (a.as_ref(), k < 90) {
                    let w = DataWriter::new()?;
                    w.WriteBytes(&[200u8, 100, 20, 255].repeat(320 * 180))?;
                    let s = MediaStreamSample::CreateFromBuffer(&w.DetachBuffer()?, TimeSpan { Duration: k as i64 * 333_333 })?;
                    a.Request()?.SetSample(&s)?;
                }
                Ok(())
            }))
            .unwrap();
        let (tx, rx) = channel();
        let e = tx.clone();
        let m = MediaSource::CreateFromMediaStreamSource(&fonte).unwrap();
        let t = Tocador::novo(&m, move |q| drop(tx.send(Ok(q))), move |s| drop(e.send(Err(s)))).unwrap();
        t.som(0.);
        let fim = std::time::Instant::now() + Duration::from_secs(40);
        loop {
            let q = rx.recv_timeout(fim.saturating_duration_since(std::time::Instant::now())).expect("nenhum quadro chegou").unwrap();
            assert_eq!((q.w, q.h, q.rgb.len()), (320, 180, 320 * 180 * 3));
            let c = &q.rgb[320 * 90 * 3..][..3];
            if (c[0] as i32 - 20).abs() < 12 && (c[1] as i32 - 100).abs() < 12 && (c[2] as i32 - 200).abs() < 12 {
                break;
            }
        }
    }
}
