//! Gravação de tela: uma thread captura a região com o Desktop Duplication (DXGI),
//! desenha o cursor por cima, mistura o áudio opcional e escreve o MP4 a 30 fps.
//! Se o DXGI não estiver disponível (ou a região estiver num monitor girado),
//! cai para GDI (BitBlt). Janelas marcadas com WDA_EXCLUDEFROMCAPTURE (a barra de
//! gravação e a moldura) não aparecem em nenhum dos dois caminhos.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::HMODULE;
use windows::Graphics::Capture::{Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_UNKNOWN};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_MODE_ROTATION_IDENTITY, DXGI_MODE_ROTATION_UNSPECIFIED, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::UI::WindowsAndMessaging::{CURSOR_SHOWING, CURSORINFO, DI_NORMAL, DrawIconEx, GetCursorInfo, GetIconInfo, HICON, ICONINFO};
use windows::core::Interface;

use crate::audio;
use crate::capture::Rect;
use crate::video::{MfGuard, Mp4Writer};

pub const FPS: i64 = 30;

pub const RUN: u8 = 0;
pub const PAUSE: u8 = 1;
pub const STOP: u8 = 2;
pub const DISCARD: u8 = 3;

/// Estado compartilhado entre a interface e a thread de gravação.
#[derive(Default)]
pub struct Control {
    pub state: AtomicU8,
    /// Tempo gravado (sem as pausas), em milissegundos.
    pub active_ms: AtomicU64,
}

pub struct Params {
    pub region: Rect,
    pub path: PathBuf,
    pub mic: bool,
    pub system: bool,
    /// Grava só esta janela, aonde ela for (mesmo coberta por outra).
    pub janela: Option<isize>,
    pub ponteiro: bool,
}

pub struct Outcome {
    pub path: PathBuf,
    pub duration: i64,
    pub discarded: bool,
    pub warnings: Vec<String>,
    /// Conferido no arquivo final com o leitor do Media Foundation.
    pub info: Option<crate::video::VideoInfo>,
}

/// Região com largura e altura pares (exigência do H.264), dentro de `bounds`.
pub fn even_region(r: Rect, bounds: Rect) -> Option<Rect> {
    let r = r.intersect(&bounds)?;
    let w = r.w & !1;
    let h = r.h & !1;
    (w >= 16 && h >= 16).then_some(Rect { x: r.x, y: r.y, w, h })
}

pub fn start(params: Params) -> (Arc<Control>, JoinHandle<Result<Outcome, String>>) {
    let ctl = Arc::new(Control::default());
    let c = ctl.clone();
    let handle = std::thread::Builder::new()
        .name("gravacao".into())
        .spawn(move || run(params, &c))
        .expect("thread de gravação");
    (ctl, handle)
}

// ---------------------------------------------------------------- DIB (GDI)

/// Bitmap 32 bits de cima para baixo com um DC próprio.
struct Dib {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    len: usize,
}

impl Dib {
    fn new(w: i32, h: i32) -> Option<Dib> {
        unsafe {
            let dc = CreateCompatibleDC(None);
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            let bmp = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
            let old = SelectObject(dc, bmp.into());
            Some(Dib { dc, bmp, old, bits: bits as *mut u8, len: (w * h * 4) as usize })
        }
    }

    fn bytes(&self) -> &[u8] {
        unsafe {
            let _ = GdiFlush();
            std::slice::from_raw_parts(self.bits, self.len)
        }
    }

    fn bytes_mut(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, self.len) }
    }
}

impl Drop for Dib {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bmp.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

/// Desenha o cursor do mouse (se visível) sobre o quadro.
fn draw_cursor(dib: &Dib, region: Rect) {
    if crate::sistema::em_teste() {
        return;
    }
    unsafe {
        let mut ci = CURSORINFO { cbSize: std::mem::size_of::<CURSORINFO>() as u32, ..Default::default() };
        if GetCursorInfo(&mut ci).is_err() || ci.flags.0 & CURSOR_SHOWING.0 == 0 || ci.hCursor.is_invalid() {
            return;
        }
        let icon = HICON(ci.hCursor.0);
        let mut ii = ICONINFO::default();
        if GetIconInfo(icon, &mut ii).is_err() {
            return;
        }
        if !ii.hbmMask.is_invalid() {
            let _ = DeleteObject(ii.hbmMask.into());
        }
        if !ii.hbmColor.is_invalid() {
            let _ = DeleteObject(ii.hbmColor.into());
        }
        let x = ci.ptScreenPos.x - ii.xHotspot as i32 - region.x;
        let y = ci.ptScreenPos.y - ii.yHotspot as i32 - region.y;
        if x > region.w || y > region.h || x < -128 || y < -128 {
            return;
        }
        let _ = DrawIconEx(dib.dc, x, y, icon, 0, 0, 0, None, DI_NORMAL);
    }
}

// ---------------------------------------------------------------- captura

/// Desktop Duplication de uma saída (monitor) com a região copiada para uma
/// textura de leitura pela CPU.
struct Dd {
    ctx: ID3D11DeviceContext,
    dup: IDXGIOutputDuplication,
    staging: ID3D11Texture2D,
    region: Rect,
    origin: (i32, i32),
}

impl Dd {
    fn new(region: Rect) -> windows::core::Result<Dd> {
        unsafe {
            let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
            let mut found = None;
            'outer: for a in 0.. {
                let Ok(adapter) = factory.EnumAdapters1(a) else { break };
                for o in 0.. {
                    let Ok(output) = adapter.EnumOutputs(o) else { break };
                    let desc = output.GetDesc()?;
                    let r = desc.DesktopCoordinates;
                    let mon = Rect { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top };
                    let upright = desc.Rotation == DXGI_MODE_ROTATION_IDENTITY || desc.Rotation == DXGI_MODE_ROTATION_UNSPECIFIED;
                    if upright && mon.intersect(&region) == Some(region) {
                        found = Some((adapter, output, (mon.x, mon.y)));
                        break 'outer;
                    }
                }
            }
            let Some((adapter, output, origin)) = found else {
                return Err(windows::core::Error::from(windows::Win32::Foundation::E_FAIL));
            };
            let mut device = None;
            let mut ctx = None;
            D3D11CreateDevice(
                &adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut ctx),
            )?;
            let device: ID3D11Device = device.unwrap();
            let output1: IDXGIOutput1 = output.cast()?;
            let dup = output1.DuplicateOutput(&device)?;
            let desc = D3D11_TEXTURE2D_DESC {
                Width: region.w as u32,
                Height: region.h as u32,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_STAGING,
                BindFlags: 0,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                MiscFlags: 0,
            };
            let mut staging = None;
            device.CreateTexture2D(&desc, None, Some(&mut staging))?;
            Ok(Dd { ctx: ctx.unwrap(), dup, staging: staging.unwrap(), region, origin })
        }
    }

    /// Copia o quadro novo (se houver) para `out`. `Ok(false)` = tela não mudou.
    fn grab(&mut self, out: &mut [u8], timeout_ms: u32) -> windows::core::Result<bool> {
        unsafe {
            let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut res: Option<IDXGIResource> = None;
            match self.dup.AcquireNextFrame(timeout_ms, &mut info, &mut res) {
                Ok(()) => {}
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => return Ok(false),
                Err(e) => return Err(e),
            }
            let copied = (|| -> windows::core::Result<()> {
                let tex: ID3D11Texture2D = res.as_ref().unwrap().cast()?;
                let b = D3D11_BOX {
                    left: (self.region.x - self.origin.0) as u32,
                    top: (self.region.y - self.origin.1) as u32,
                    front: 0,
                    right: (self.region.x - self.origin.0 + self.region.w) as u32,
                    bottom: (self.region.y - self.origin.1 + self.region.h) as u32,
                    back: 1,
                };
                self.ctx.CopySubresourceRegion(&self.staging, 0, 0, 0, 0, &tex, 0, Some(&b));
                Ok(())
            })();
            let _ = self.dup.ReleaseFrame();
            copied?;
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.ctx.Map(&self.staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            let row = self.region.w as usize * 4;
            for y in 0..self.region.h as usize {
                let src = (mapped.pData as *const u8).add(y * mapped.RowPitch as usize);
                std::ptr::copy_nonoverlapping(src, out.as_mut_ptr().add(y * row), row);
            }
            self.ctx.Unmap(&self.staging, 0);
            Ok(true)
        }
    }
}

/// Windows.Graphics.Capture: a janela como a placa de vídeo a mostra, inclusive o que o
/// `PrintWindow` entrega preto (vídeo e jogos).
struct Acelerada {
    ctx: ID3D11DeviceContext,
    device: ID3D11Device,
    winrt: IDirect3DDevice,
    pool: Direct3D11CaptureFramePool,
    sessao: GraphicsCaptureSession,
    tam: SizeInt32,
    leitura: Option<(ID3D11Texture2D, (u32, u32))>,
    /// O último quadro, sem folga entre as linhas.
    imagem: Vec<u8>,
    dela: (usize, usize),
}

impl Acelerada {
    fn nova(hwnd: windows::Win32::Foundation::HWND) -> windows::core::Result<Acelerada> {
        unsafe {
            let (mut device, mut ctx) = (None, None);
            D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut device), None, Some(&mut ctx))?;
            let falta = || windows::core::Error::from(windows::Win32::Foundation::E_FAIL);
            let (device, ctx) = (device.ok_or_else(falta)?, ctx.ok_or_else(falta)?);
            let winrt: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&device.cast::<IDXGIDevice>()?)?.cast()?;
            let item: GraphicsCaptureItem = windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?.CreateForWindow(hwnd)?;
            let tam = item.Size()?;
            let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&winrt, DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, tam)?;
            let sessao = pool.CreateCaptureSession(&item)?;
            // O ponteiro é desenhado por nós; a borda amarela só some no Windows 11.
            sessao.SetIsCursorCaptureEnabled(false)?;
            let _ = sessao.SetIsBorderRequired(false);
            sessao.StartCapture()?;
            Ok(Acelerada { ctx, device, winrt, pool, sessao, tam, leitura: None, imagem: vec![], dela: (0, 0) })
        }
    }

    /// Guarda o quadro mais novo. `Ok(false)`: a janela não mudou.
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
                self.device.CreateTexture2D(&desc, None, Some(&mut t))?;
                self.leitura = t.map(|t| (t, (d.Width, d.Height)));
            }
            if let Some((t, _)) = &self.leitura {
                self.ctx.CopyResource(t, &tex);
                let mut m = D3D11_MAPPED_SUBRESOURCE::default();
                self.ctx.Map(t, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
                // Logo depois de a janela crescer, a textura ainda tem o tamanho velho.
                let (l, a) = (agora.Width.clamp(0, d.Width as i32) as usize, agora.Height.clamp(0, d.Height as i32) as usize);
                self.imagem.resize(l * a * 4, 0);
                for (y, linha) in self.imagem.chunks_exact_mut((l * 4).max(1)).enumerate() {
                    std::ptr::copy_nonoverlapping((m.pData as *const u8).add(y * m.RowPitch as usize), linha.as_mut_ptr(), l * 4);
                }
                self.ctx.Unmap(t, 0);
                self.dela = (l, a);
            }
        }
        q.Close()?;
        if agora != self.tam && agora.Width > 0 && agora.Height > 0 {
            self.pool.Recreate(&self.winrt, DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, agora)?;
            self.tam = agora;
        }
        Ok(true)
    }

    /// Espera o primeiro quadro; sem ele em meio segundo, este caminho não serve para a janela.
    fn comecar(hwnd: windows::Win32::Foundation::HWND) -> Option<Acelerada> {
        let mut a = Acelerada::nova(hwnd).ok()?;
        let t = Instant::now();
        while t.elapsed() < Duration::from_millis(500) {
            if a.atualizar().ok()? {
                return Some(a);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        None
    }
}

impl Drop for Acelerada {
    fn drop(&mut self) {
        let _ = self.sessao.Close();
        let _ = self.pool.Close();
    }
}

/// Encaixa a imagem da janela no quadro (que tem o tamanho do começo da gravação): o que
/// sobra é cortado e o que falta fica preto. `de` = onde começa a parte visível da janela.
fn compor(out: &mut [u8], (w, h): (usize, usize), src: &[u8], (sw, sh): (usize, usize), (ox, oy): (usize, usize)) {
    let n = w.min(sw.saturating_sub(ox)) * 4;
    for y in 0..h {
        let linha = &mut out[y * w * 4..(y + 1) * w * 4];
        let sy = y + oy;
        let m = if sy < sh { n } else { 0 };
        if m > 0 {
            let a = (sy * sw + ox) * 4;
            linha[..m].copy_from_slice(&src[a..a + m]);
        }
        linha[m..].fill(0);
    }
}

/// Pede à própria janela que se desenhe: funciona andando, coberta ou meio fora da tela.
struct DaJanela {
    hwnd: windows::Win32::Foundation::HWND,
    dib: Option<(Dib, (i32, i32))>,
    /// `None`: ainda não tentou; `Some(None)`: não serve, vai pelo `PrintWindow`.
    acelerada: Option<Option<Acelerada>>,
}

impl DaJanela {
    /// `Ok(retângulo)` com o quadro novo; `Err(())` quando a janela fechou.
    fn grab(&mut self, (w, h): (i32, i32), out: &mut [u8]) -> Result<Option<Rect>, ()> {
        use windows::Win32::Foundation::RECT;
        use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};
        use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, IsIconic, IsWindow};
        unsafe {
            if !IsWindow(Some(self.hwnd)).as_bool() {
                return Err(());
            }
            // Minimizada não tem o que desenhar: o vídeo segura o último quadro.
            if IsIconic(self.hwnd).as_bool() {
                return Ok(None);
            }
            let mut r = RECT::default();
            GetWindowRect(self.hwnd, &mut r).map_err(|_| ())?;
            let vis = crate::capture::window_rect(self.hwnd.0 as isize).ok_or(())?;
            let hwnd = self.hwnd;
            // Em teste, só o caminho que não passa pela composição da tela.
            let a = self.acelerada.get_or_insert_with(|| if crate::sistema::em_teste() { None } else { Acelerada::comecar(hwnd) });
            if let Some(x) = a {
                if x.atualizar().is_ok() {
                    compor(out, (w as usize, h as usize), &x.imagem, x.dela, (0, 0));
                    return Ok(Some(vis));
                }
                *a = None;
            }
            let t = (r.right - r.left, r.bottom - r.top);
            if t.0 <= 0 || t.1 <= 0 {
                return Ok(None);
            }
            if self.dib.as_ref().is_none_or(|d| d.1 != t) {
                self.dib = Dib::new(t.0, t.1).map(|d| (d, t));
            }
            let Some((dib, _)) = &self.dib else { return Ok(None) };
            // 2 = PW_RENDERFULLCONTENT: inclui o que é desenhado pela placa de vídeo.
            if !PrintWindow(self.hwnd, dib.dc, PRINT_WINDOW_FLAGS(2)).as_bool() {
                return Ok(None);
            }
            let canto = ((vis.x - r.left).max(0) as usize, (vis.y - r.top).max(0) as usize);
            // A sombra em volta da janela não entra.
            let ate = ((canto.0 + vis.w as usize).min(t.0 as usize), (canto.1 + vis.h as usize).min(t.1 as usize));
            compor(out, (w as usize, h as usize), dib.bytes(), (t.0 as usize, t.1 as usize), canto);
            for y in 0..h as usize {
                let ini = if y + canto.1 >= ate.1 { 0 } else { (ate.0 - canto.0).min(w as usize) };
                out[(y * w as usize + ini) * 4..(y + 1) * w as usize * 4].fill(0);
            }
            Ok(Some(vis))
        }
    }
}

enum Grabber {
    Dd(Dd),
    Gdi(Dib),
    Janela(DaJanela),
    /// Quadros inventados: em teste a tela de verdade nunca é lida.
    Ensaio(u8),
}

impl Grabber {
    fn new(region: Rect, janela: Option<isize>) -> Option<Grabber> {
        if let Some(h) = janela {
            return Some(Grabber::Janela(DaJanela { hwnd: windows::Win32::Foundation::HWND(h as *mut _), dib: None, acelerada: None }));
        }
        if crate::sistema::em_teste() {
            return Some(Grabber::Ensaio(0));
        }
        match Dd::new(region) {
            Ok(dd) => Some(Grabber::Dd(dd)),
            Err(_) => Dib::new(region.w, region.h).map(Grabber::Gdi),
        }
    }

    /// Copia o quadro para `out`. Gravando uma janela, atualiza a posição em `region`; devolve
    /// `false` quando a janela fechou.
    fn grab(&mut self, region: &mut Rect, out: &mut [u8], timeout_ms: u32) -> bool {
        match self {
            Grabber::Janela(j) => match j.grab((region.w, region.h), out) {
                Ok(Some(r)) => (region.x, region.y) = (r.x, r.y),
                Ok(None) => {}
                Err(()) => return false,
            },
            Grabber::Ensaio(n) => {
                *n = n.wrapping_add(2);
                for (i, p) in out.chunks_exact_mut(4).enumerate() {
                    p.copy_from_slice(&[200, *n, (i as i32 % region.w * 255 / region.w) as u8, 255]);
                }
            }
            Grabber::Dd(dd) => match dd.grab(out, timeout_ms) {
                Ok(_) => {}
                Err(_) => {
                    // Acesso perdido (troca de área de trabalho, UAC, resolução): tenta
                    // recriar; se não der, segue com GDI.
                    *self = match Dd::new(*region) {
                        Ok(dd) => Grabber::Dd(dd),
                        Err(_) => match Dib::new(region.w, region.h) {
                            Some(d) => Grabber::Gdi(d),
                            None => return true,
                        },
                    };
                }
            },
            Grabber::Gdi(dib) => unsafe {
                let screen = GetDC(None);
                let _ = BitBlt(dib.dc, 0, 0, region.w, region.h, Some(screen), region.x, region.y, SRCCOPY | CAPTUREBLT);
                ReleaseDC(None, screen);
                out.copy_from_slice(dib.bytes());
            },
        }
        true
    }
}

// ---------------------------------------------------------------- laço

fn run(p: Params, ctl: &Control) -> Result<Outcome, String> {
    let mut region = p.region;
    let _mf = MfGuard::new().map_err(|e| e.to_string())?;
    let (mut mixer, warnings) =
        if p.mic || p.system { audio::Mixer::open(p.mic, p.system) } else { (None, Vec::new()) };
    if let Some(dir) = p.path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let writer = Mp4Writer::new(
        &p.path,
        region.w as u32,
        region.h as u32,
        FPS as u32,
        mixer.as_ref().map(|_| (audio::CHANNELS, audio::RATE)),
    )
    .map_err(|e| format!("codificador: {e}"))?;
    let mut grabber = Grabber::new(region, p.janela).ok_or("não foi possível capturar a tela")?;
    let mut canvas = Dib::new(region.w, region.h).ok_or("sem memória para o quadro")?;
    let mut clean = vec![0u8; region.w as usize * region.h as usize * 4];
    // Primeiro quadro: o DXGI entrega a imagem inicial logo na primeira chamada.
    if !grabber.grab(&mut region, &mut clean, 500) {
        return Err("a janela escolhida foi fechada".into());
    }

    let start = Instant::now();
    let mut paused_total = Duration::ZERO;
    let mut pause_at: Option<Instant> = None;
    let active = |paused_total: Duration| ((start.elapsed() - paused_total).as_nanos() / 100) as i64;
    let mut frame_idx: i64 = 0;
    let frame_dur = 10_000_000 / FPS;
    let mut final_state = STOP;
    let mut error = None;

    loop {
        let st = ctl.state.load(Ordering::Acquire);
        if st == STOP || st == DISCARD {
            final_state = st;
            break;
        }
        if st == PAUSE {
            pause_at.get_or_insert_with(Instant::now);
            if let Some(m) = mixer.as_mut() {
                m.discard();
            }
            std::thread::sleep(Duration::from_millis(15));
            continue;
        }
        if let Some(t) = pause_at.take() {
            paused_total += t.elapsed();
        }
        let now = active(paused_total);
        ctl.active_ms.store((now / 10_000) as u64, Ordering::Release);

        if let Some(m) = mixer.as_mut()
            && let Some((pcm, t, d)) = m.take_until(now)
            && let Err(e) = writer.write_audio(&pcm, t, d)
        {
            error = Some(format!("áudio: {e}"));
            break;
        }

        let next = frame_idx * 10_000_000 / FPS;
        if now >= next {
            // A janela fechou: a gravação termina e fica salva.
            if !grabber.grab(&mut region, &mut clean, 0) {
                break;
            }
            canvas.bytes_mut().copy_from_slice(&clean);
            if p.ponteiro {
                draw_cursor(&canvas, region);
            }
            if let Err(e) = writer.write_video(canvas.bytes(), region.w as usize * 4, next, frame_dur) {
                error = Some(format!("vídeo: {e}"));
                break;
            }
            frame_idx += 1;
            // Se a máquina atrasou, pula quadros em vez de acumular atraso.
            let due = now * FPS / 10_000_000;
            if frame_idx < due {
                frame_idx = due;
            }
        } else {
            let wait = ((next - now) / 10_000).clamp(1, 5) as u64;
            std::thread::sleep(Duration::from_millis(wait));
        }
    }

    let duration = frame_idx * 10_000_000 / FPS;
    drop(mixer);
    let finished = if frame_idx > 0 { writer.finish().map_err(|e| e.to_string()) } else { Err("nenhum quadro".into()) };
    let discarded = final_state == DISCARD;
    if discarded || finished.is_err() || error.is_some() {
        let _ = std::fs::remove_file(&p.path);
    }
    if let Some(e) = error {
        return Err(e);
    }
    let mut info = None;
    if !discarded {
        finished?;
        info = crate::video::probe(&p.path, (duration / 2).min(10_000_000)).ok();
    }
    Ok(Outcome { path: p.path, duration, discarded, warnings, info })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_is_even_and_clipped() {
        let mon = Rect { x: 0, y: 0, w: 1920, h: 1080 };
        assert_eq!(even_region(Rect { x: 100, y: 50, w: 641, h: 481 }, mon), Some(Rect { x: 100, y: 50, w: 640, h: 480 }));
        assert_eq!(even_region(Rect { x: 1900, y: 0, w: 100, h: 100 }, mon), Some(Rect { x: 1900, y: 0, w: 20, h: 100 }));
        assert_eq!(even_region(Rect { x: 0, y: 0, w: 10, h: 300 }, mon), None);
    }

    #[test]
    fn janela_maior_ou_menor_que_o_quadro() {
        // Janela 3×2 com sombra de 1 px à esquerda, num quadro 4×3.
        let src: Vec<u8> = (1..=6u8).flat_map(|v| [v; 4]).collect();
        let mut out = vec![9u8; 4 * 3 * 4];
        compor(&mut out, (4, 3), &src, (3, 2), (1, 0));
        let px: Vec<u8> = out.chunks(4).map(|p| p[0]).collect();
        assert_eq!(px, [2, 3, 0, 0, 5, 6, 0, 0, 0, 0, 0, 0]);
        let mut out = vec![9u8; 4];
        compor(&mut out, (1, 1), &src, (3, 2), (0, 1));
        assert_eq!(out, [4; 4], "maior que o quadro: corta");
    }

    /// Captura só uma janela criada aqui, fora da tela, com uma cor conhecida.
    #[test]
    #[ignore = "usa a captura do Windows em uma janela própria"]
    fn captura_acelerada_de_uma_janela_propria() {
        use windows::Win32::Foundation::*;
        use windows::Win32::UI::WindowsAndMessaging::*;
        use windows::core::w;
        unsafe extern "system" fn proc_(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
            unsafe {
                if m == WM_ERASEBKGND {
                    let mut r = RECT::default();
                    let _ = GetClientRect(h, &mut r);
                    let p = CreateSolidBrush(COLORREF(0x302010));
                    FillRect(HDC(a.0 as *mut _), &r, p);
                    let _ = DeleteObject(p.into());
                    return LRESULT(1);
                }
                DefWindowProcW(h, m, a, b)
            }
        }
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || unsafe {
            let c = WNDCLASSW { lpfnWndProc: Some(proc_), lpszClassName: w!("CapturaProva"), ..Default::default() };
            RegisterClassW(&c);
            let j = CreateWindowExW(WS_EX_NOACTIVATE, w!("CapturaProva"), w!("Prova"), WS_POPUP, -30000, -30000, 320, 200, None, None, None, None).unwrap();
            let _ = ShowWindow(j, SW_SHOWNOACTIVATE);
            let _ = UpdateWindow(j);
            tx.send(j.0 as isize).unwrap();
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).as_bool() {
                DispatchMessageW(&m);
            }
        });
        let h = HWND(rx.recv().unwrap() as *mut _);
        if let Err(e) = Acelerada::nova(h) {
            panic!("não abriu: {e}");
        }
        let a = Acelerada::comecar(h).expect("nenhum quadro em meio segundo");
        println!("{:?} {:?}", a.dela, &a.imagem[(100 * 320 + 160) * 4..][..4]);
        assert_eq!(a.dela, (320, 200));
        assert_eq!(a.imagem[(100 * 320 + 160) * 4..][..3], [0x30, 0x20, 0x10]);
    }

    /// Gravação inteira com quadros inventados: começa, pausa, continua e para.
    #[test]
    fn grava_de_ponta_a_ponta_com_quadros_inventados() {
        let path = std::env::temp_dir().join(format!("captura-grava-{}.mp4", std::process::id()));
        let region = Rect { x: 0, y: 0, w: 320, h: 240 };
        let (ctl, h) = start(Params { region, path: path.clone(), mic: false, system: false, janela: None, ponteiro: true });
        let espera = |ms| {
            let t = Instant::now();
            while ctl.active_ms.load(Ordering::Acquire) < ms && t.elapsed().as_secs() < 60 {
                std::thread::sleep(Duration::from_millis(10));
            }
        };
        espera(500);
        ctl.state.store(PAUSE, Ordering::Release);
        std::thread::sleep(Duration::from_millis(700));
        ctl.state.store(RUN, Ordering::Release);
        espera(1000);
        ctl.state.store(STOP, Ordering::Release);
        let o = h.join().unwrap().unwrap();
        let _ = std::fs::remove_file(&path);
        let i = o.info.unwrap();
        assert_eq!((i.width, i.height), (320, 240));
        assert!(o.duration < 16_000_000, "a pausa não entra: {}", o.duration);
        assert!(!o.discarded);
    }
}
