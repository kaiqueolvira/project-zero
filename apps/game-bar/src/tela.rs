//! A imagem da janela do jogo ou da tela, pela Windows.Graphics.Capture: quem entrega é o
//! compositor do Windows, o jogo nem fica sabendo. Também conta os quadros que ela entrega.
//! Adaptado do gravador do app Captura.

use image::RgbaImage;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use windows::Foundation::{TimeSpan, TypedEventHandler};
use windows::Graphics::Capture::{Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::{E_FAIL, HMODULE, HWND};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Gdi::HMONITOR;
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::core::Interface;

const FORMATO: DirectXPixelFormat = DirectXPixelFormat::B8G8R8A8UIntNormalized;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alvo {
    Janela(isize),
    Tela(isize),
}

struct Placa {
    device: ID3D11Device,
    ctx: ID3D11DeviceContext,
    winrt: IDirect3DDevice,
}

fn placa() -> windows::core::Result<Placa> {
    unsafe {
        let (mut device, mut ctx) = (None, None);
        D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut device), None, Some(&mut ctx))?;
        let falta = || windows::core::Error::from(E_FAIL);
        let (device, ctx) = (device.ok_or_else(falta)?, ctx.ok_or_else(falta)?);
        let winrt = CreateDirect3D11DeviceFromDXGIDevice(&device.cast::<IDXGIDevice>()?)?.cast()?;
        Ok(Placa { device, ctx, winrt })
    }
}

fn item(alvo: Alvo) -> windows::core::Result<GraphicsCaptureItem> {
    let f = windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
    unsafe {
        match alvo {
            Alvo::Janela(h) => f.CreateForWindow(HWND(h as *mut _)),
            Alvo::Tela(m) => f.CreateForMonitor(HMONITOR(m as *mut _)),
        }
    }
}

/// Captura em andamento.
pub struct Viva {
    p: Placa,
    pool: Direct3D11CaptureFramePool,
    sessao: GraphicsCaptureSession,
    tam: SizeInt32,
    leitura: Option<(ID3D11Texture2D, (u32, u32))>,
    /// O último quadro (BGRA), sem folga entre as linhas.
    imagem: Vec<u8>,
    dela: (usize, usize),
}

impl Viva {
    fn nova(alvo: Alvo, ponteiro: bool) -> windows::core::Result<Viva> {
        let p = placa()?;
        let item = item(alvo)?;
        let tam = item.Size()?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&p.winrt, FORMATO, 2, tam)?;
        let sessao = pool.CreateCaptureSession(&item)?;
        let _ = sessao.SetIsCursorCaptureEnabled(ponteiro);
        // A borda amarela só some no Windows 11.
        let _ = sessao.SetIsBorderRequired(false);
        sessao.StartCapture()?;
        Ok(Viva { p, pool, sessao, tam, leitura: None, imagem: vec![], dela: (0, 0) })
    }

    /// Guarda o quadro mais novo. `Ok(false)`: nada mudou.
    fn atualizar(&mut self) -> windows::core::Result<bool> {
        let mut quadro = None;
        // Sem quadro novo o Windows devolve vazio, que aqui chega como erro sem código.
        while let Ok(q) = self.pool.TryGetNextFrame() {
            if let Some(velho) = quadro.replace(q) {
                Direct3D11CaptureFrame::Close(&velho)?;
            }
        }
        let Some(q) = quadro else { return Ok(false) };
        let agora = q.ContentSize()?;
        unsafe {
            let tex: ID3D11Texture2D = q.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface()?;
            let mut d = D3D11_TEXTURE2D_DESC::default();
            tex.GetDesc(&mut d);
            if self.leitura.as_ref().is_none_or(|l| l.1 != (d.Width, d.Height)) {
                let desc = D3D11_TEXTURE2D_DESC { MipLevels: 1, ArraySize: 1, Usage: D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, MiscFlags: 0, ..d };
                let mut t = None;
                self.p.device.CreateTexture2D(&desc, None, Some(&mut t))?;
                self.leitura = t.map(|t| (t, (d.Width, d.Height)));
            }
            if let Some((t, _)) = &self.leitura {
                self.p.ctx.CopyResource(t, &tex);
                let mut m = D3D11_MAPPED_SUBRESOURCE::default();
                self.p.ctx.Map(t, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
                // Logo depois de a janela crescer, a textura ainda tem o tamanho velho.
                let (l, a) = (agora.Width.clamp(0, d.Width as i32) as usize, agora.Height.clamp(0, d.Height as i32) as usize);
                self.imagem.resize(l * a * 4, 0);
                for (y, linha) in self.imagem.chunks_exact_mut((l * 4).max(1)).enumerate() {
                    std::ptr::copy_nonoverlapping((m.pData as *const u8).add(y * m.RowPitch as usize), linha.as_mut_ptr(), l * 4);
                }
                self.p.ctx.Unmap(t, 0);
                self.dela = (l, a);
            }
        }
        q.Close()?;
        if agora != self.tam && agora.Width > 0 && agora.Height > 0 {
            self.pool.Recreate(&self.p.winrt, FORMATO, 2, agora)?;
            self.tam = agora;
        }
        Ok(true)
    }
}

impl Drop for Viva {
    fn drop(&mut self) {
        let _ = self.sessao.Close();
        let _ = self.pool.Close();
    }
}

/// Encaixa a imagem no quadro do vídeo (que tem o tamanho do começo da gravação): o que sobra é
/// cortado e o que falta fica preto.
fn compor(out: &mut [u8], (w, h): (usize, usize), src: &[u8], (sw, sh): (usize, usize)) {
    let n = w.min(sw) * 4;
    for y in 0..h {
        let linha = &mut out[y * w * 4..(y + 1) * w * 4];
        let m = if y < sh { n } else { 0 };
        linha[..m].copy_from_slice(&src[y * sw * 4..][..m]);
        linha[m..].fill(0);
    }
}

pub enum Fonte {
    Viva(Box<Viva>, Alvo),
    /// "Jogo" desenhado: em teste a tela de verdade nunca é lida.
    Ensaio(u32),
}

const ENSAIO: (u32, u32) = (640, 360);

impl Fonte {
    pub fn abrir(alvo: Alvo, ponteiro: bool) -> Result<Fonte, String> {
        if crate::sistema::em_teste() {
            return Ok(Fonte::Ensaio(0));
        }
        let mut v = Viva::nova(alvo, ponteiro).map_err(|e| format!("o Windows não deixou capturar esta janela ({})", e.message()))?;
        // O primeiro quadro chega logo; janela minimizada não entrega nenhum.
        let t = Instant::now();
        while t.elapsed() < Duration::from_millis(1500) {
            if v.atualizar().map_err(|e| e.message())? {
                return Ok(Fonte::Viva(Box::new(v), alvo));
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        Err("a janela não mostrou nenhuma imagem (está minimizada?)".into())
    }

    pub fn tamanho(&self) -> (u32, u32) {
        match self {
            Fonte::Viva(v, _) => (v.dela.0 as u32, v.dela.1 as u32),
            Fonte::Ensaio(_) => ENSAIO,
        }
    }

    /// Põe o quadro de agora em `out` (BGRA, `w`×`h`). `false` = a janela fechou.
    pub fn quadro(&mut self, out: &mut [u8], (w, h): (u32, u32)) -> bool {
        match self {
            Fonte::Viva(v, alvo) => {
                if let Alvo::Janela(j) = alvo
                    && !crate::janela::existe(*j)
                {
                    return false;
                }
                // Minimizada ou com a placa ocupada: o vídeo segura o último quadro.
                let _ = v.atualizar();
                compor(out, (w as usize, h as usize), &v.imagem, v.dela);
            }
            Fonte::Ensaio(n) => {
                *n += 1;
                let img = jogo_de_ensaio(w, h, *n);
                for (o, p) in out.chunks_exact_mut(4).zip(img.pixels()) {
                    o.copy_from_slice(&[p.0[2], p.0[1], p.0[0], 255]);
                }
            }
        }
        true
    }

    fn foto(&mut self) -> Option<RgbaImage> {
        let (w, h) = self.tamanho();
        let mut b = vec![0u8; (w * h * 4) as usize];
        self.quadro(&mut b, (w, h));
        for p in b.chunks_exact_mut(4) {
            p.swap(0, 2);
            p[3] = 255;
        }
        RgbaImage::from_raw(w, h, b)
    }
}

pub fn foto(alvo: Alvo) -> Result<RgbaImage, String> {
    let _com = crate::sistema::Com::novo();
    Fonte::abrir(alvo, false)?.foto().filter(|i| i.width() > 0 && i.height() > 0).ok_or_else(|| "a imagem veio vazia".into())
}

/// Um jogo inventado: céu, chão e uma nave que anda.
pub fn jogo_de_ensaio(w: u32, h: u32, n: u32) -> RgbaImage {
    let nave = (n * 4) % w.max(1);
    RgbaImage::from_fn(w, h, |x, y| {
        let chao = h * 2 / 3;
        if y.abs_diff(h / 2) < h / 16 && x.abs_diff(nave) < w / 12 {
            image::Rgba([250, 200, 90, 255])
        } else if y > chao {
            let faixa = ((x + n * 4) / 40 + (y - chao) / 20) % 2;
            if faixa == 0 { image::Rgba([40, 90, 70, 255]) } else { image::Rgba([50, 110, 85, 255]) }
        } else {
            image::Rgba([30 + (y * 90 / h.max(1)) as u8, 40, 110 + (y * 100 / h.max(1)) as u8, 255])
        }
    })
}

// ------------------------------------------------------------ quadros por segundo

/// Conta os quadros novos que o Windows entrega da janela. É uma aproximação: não passa da taxa
/// do monitor, e jogo parado (sem imagem nova) conta menos. Só conta; a imagem não é lida.
pub struct Contador {
    _p: Placa,
    pool: Direct3D11CaptureFramePool,
    sessao: GraphicsCaptureSession,
    n: Arc<AtomicU32>,
    desde: Instant,
}

impl Contador {
    pub fn novo(janela: isize) -> Result<Contador, String> {
        if crate::sistema::em_teste() {
            return Err("modo de teste".into());
        }
        let faz = || -> windows::core::Result<Contador> {
            let p = placa()?;
            let item = item(Alvo::Janela(janela))?;
            let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&p.winrt, FORMATO, 2, item.Size()?)?;
            let n = Arc::new(AtomicU32::new(0));
            let conta = n.clone();
            pool.FrameArrived(&TypedEventHandler::new(move |pool: windows::core::Ref<Direct3D11CaptureFramePool>, _| {
                if let Some(pool) = pool.as_ref() {
                    while let Ok(q) = pool.TryGetNextFrame() {
                        conta.fetch_add(1, Ordering::Relaxed);
                        q.Close()?;
                    }
                }
                Ok(())
            }))?;
            let sessao = pool.CreateCaptureSession(&item)?;
            let _ = sessao.SetIsBorderRequired(false);
            let _ = sessao.SetIsCursorCaptureEnabled(false);
            // Sem isto, as versões novas do Windows param em 60 mesmo num monitor mais rápido.
            let _ = sessao.SetMinUpdateInterval(TimeSpan { Duration: 10_000 });
            sessao.StartCapture()?;
            Ok(Contador { _p: p, pool, sessao, n, desde: Instant::now() })
        };
        faz().map_err(|e| e.message())
    }

    /// Quadros por segundo desde a última pergunta.
    pub fn taxa(&mut self) -> f32 {
        let s = self.desde.elapsed().as_secs_f32();
        self.desde = Instant::now();
        taxa(self.n.swap(0, Ordering::Relaxed), s)
    }
}

pub fn taxa(quadros: u32, segundos: f32) -> f32 {
    if segundos > 0.0 { quadros as f32 / segundos } else { 0.0 }
}

impl Drop for Contador {
    fn drop(&mut self) {
        let _ = self.sessao.Close();
        let _ = self.pool.Close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn janela_maior_ou_menor_que_o_video() {
        let src: Vec<u8> = (1..=6u8).flat_map(|v| [v; 4]).collect(); // 3×2
        let mut out = vec![9u8; 4 * 3 * 4];
        compor(&mut out, (4, 3), &src, (3, 2));
        assert_eq!(out.chunks(4).map(|p| p[0]).collect::<Vec<_>>(), [1, 2, 3, 0, 4, 5, 6, 0, 0, 0, 0, 0]);
        let mut out = vec![9u8; 2 * 4];
        compor(&mut out, (2, 1), &src, (3, 2));
        assert_eq!(out.chunks(4).map(|p| p[0]).collect::<Vec<_>>(), [1, 2]);
        compor(&mut out, (2, 1), &[], (0, 0));
        assert_eq!(out, [0; 8], "sem imagem ainda: preto");
    }

    #[test]
    fn em_teste_a_foto_e_desenhada() {
        let a = foto(Alvo::Tela(0)).unwrap();
        assert_eq!(a.dimensions(), ENSAIO);
        assert!(Contador::novo(1).is_err());
    }

    #[test]
    fn taxa_de_quadros() {
        assert_eq!(taxa(60, 1.0), 60.0);
        assert_eq!(taxa(30, 0.5), 60.0);
        assert_eq!(taxa(5, 0.0), 0.0);
    }
}
