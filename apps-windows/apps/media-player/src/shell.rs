//! Utilidades do Shell do Windows: miniatura e duração de vídeos, lidas do cache
//! local de miniaturas do próprio Windows (sem rede).

use std::path::Path;

use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC, DeleteObject,
    GetDIBits, GetObjectW, HGDIOBJ,
};
use windows::Win32::Storage::EnhancedStorage::{
    PKEY_Media_Duration, PKEY_Music_AlbumArtist, PKEY_Music_AlbumTitle, PKEY_Music_DisplayArtist, PKEY_Music_Genre, PKEY_Music_TrackNumber,
    PKEY_Media_Year, PKEY_Title,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::UI::Shell::{IShellItem2, IShellItemImageFactory, SHCreateItemFromParsingName, SHOpenFolderAndSelectItems, SHParseDisplayName, SIIGBF_BIGGERSIZEOK};
use windows::core::HSTRING;

pub struct ComGuard(bool);

impl ComGuard {
    pub fn new() -> Self {
        let ok = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok() };
        ComGuard(ok)
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

pub struct VideoInfo {
    pub duration: f64,
    /// (largura, altura, RGBA)
    pub thumb: Option<(u32, u32, Vec<u8>)>,
}

/// Lê a duração e uma miniatura do vídeo. Precisa de COM inicializado na thread.
pub fn video_info(path: &Path, size: i32) -> Option<VideoInfo> {
    let wide = HSTRING::from(path.as_os_str());
    unsafe {
        let item2: IShellItem2 = SHCreateItemFromParsingName(&wide, None).ok()?;
        let duration = item2.GetUInt64(&PKEY_Media_Duration).map(|d| d as f64 / 10_000_000.0).unwrap_or(0.0);
        let factory: IShellItemImageFactory = SHCreateItemFromParsingName(&wide, None).ok()?;
        let thumb = factory
            .GetImage(SIZE { cx: size, cy: size * 9 / 16 }, SIIGBF_BIGGERSIZEOK)
            .ok()
            .and_then(|hbm| {
                let mut bm = BITMAP::default();
                let obj = HGDIOBJ(hbm.0);
                let r = if GetObjectW(obj, std::mem::size_of::<BITMAP>() as i32, Some(&mut bm as *mut _ as *mut _)) == 0 {
                    None
                } else {
                    let (w, h) = (bm.bmWidth, bm.bmHeight.abs());
                    let mut info = BITMAPINFO {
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
                    let mut buf = vec![0u8; (w * h * 4) as usize];
                    let dc = CreateCompatibleDC(None);
                    let lines = GetDIBits(dc, hbm, 0, h as u32, Some(buf.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS);
                    let _ = DeleteDC(dc);
                    if lines == 0 {
                        None
                    } else {
                        for px in buf.chunks_exact_mut(4) {
                            px.swap(0, 2);
                            px[3] = 255;
                        }
                        Some((w as u32, h as u32, buf))
                    }
                };
                let _ = DeleteObject(obj);
                r
            });
        Some(VideoInfo { duration, thumb })
    }
}

/// Informações de música que só o Windows sabe ler (WMA).
pub fn info_musica(path: &Path, t: &mut crate::library::Track) {
    let _com = ComGuard::new();
    unsafe {
        let Ok(i) = SHCreateItemFromParsingName::<_, _, IShellItem2>(&HSTRING::from(path.as_os_str()), None) else { return };
        let txt = |k: &windows::Win32::Foundation::PROPERTYKEY| {
            i.GetString(k)
                .ok()
                .map(|p| {
                    let s = p.to_string().unwrap_or_default();
                    windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const _));
                    s.trim().to_string()
                })
                .unwrap_or_default()
        };
        let titulo = txt(&PKEY_Title);
        if !titulo.is_empty() {
            t.title = titulo;
        }
        t.artist = txt(&PKEY_Music_DisplayArtist);
        t.album = txt(&PKEY_Music_AlbumTitle);
        t.album_artist = txt(&PKEY_Music_AlbumArtist);
        t.genre = txt(&PKEY_Music_Genre);
        t.year = i.GetUInt32(&PKEY_Media_Year).ok().filter(|v| *v > 0);
        t.track_no = i.GetUInt32(&PKEY_Music_TrackNumber).ok().filter(|v| *v > 0);
        t.duration = i.GetUInt64(&PKEY_Media_Duration).map(|d| d as f64 / 1e7).unwrap_or(0.0);
    }
}

/// Abre o Explorador com o arquivo selecionado.
pub fn mostrar_na_pasta(path: &Path) -> Result<(), String> {
    if fluent::em_teste() || cfg!(test) {
        return Ok(());
    }
    if !path.exists() {
        return Err("O arquivo não está mais neste lugar.".into());
    }
    let _com = ComGuard::new();
    unsafe {
        let mut id = std::ptr::null_mut();
        SHParseDisplayName(&HSTRING::from(path.as_os_str()), None, &mut id, 0, None).map_err(|e| e.message().to_string())?;
        let r = SHOpenFolderAndSelectItems(id, None, 0).map_err(|e| e.message().to_string());
        windows::Win32::System::Com::CoTaskMemFree(Some(id as *const _));
        r
    }
}
