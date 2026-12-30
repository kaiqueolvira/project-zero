//! Texto das anotações: medido e rasterizado com GDI, na mesma fonte que a
//! interface usa para mostrá-lo ("Segoe UI"), em escala de cinza.

use image::RgbaImage;

pub const FONT: &str = "Segoe UI";

#[cfg(windows)]
mod imp {
    use super::*;
    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Gdi::{
        ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CLIP_DEFAULT_PRECIS, CreateCompatibleDC,
        CreateDIBSection, CreateFontW, DEFAULT_CHARSET, DIB_RGB_COLORS, DT_CALCRECT, DT_LEFT, DT_NOPREFIX, DT_TOP,
        DeleteDC, DeleteObject, DrawTextW, FW_SEMIBOLD, HDC, HFONT, OUT_DEFAULT_PRECIS, SelectObject, SetBkMode,
        SetTextColor, TRANSPARENT,
    };
    use windows::core::HSTRING;

    fn font(size: f32) -> HFONT {
        unsafe {
            CreateFontW(
                -(size.round().max(1.0) as i32),
                0,
                0,
                0,
                FW_SEMIBOLD.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                ANTIALIASED_QUALITY,
                0,
                &HSTRING::from(FONT),
            )
        }
    }

    fn calc(dc: HDC, text: &str) -> (i32, i32) {
        let mut wide: Vec<u16> = text.encode_utf16().collect();
        if wide.is_empty() {
            wide.push(' ' as u16);
        }
        let mut r = RECT::default();
        unsafe {
            DrawTextW(dc, &mut wide, &mut r, DT_CALCRECT | DT_LEFT | DT_TOP | DT_NOPREFIX);
        }
        (r.right - r.left, r.bottom - r.top)
    }

    /// Largura e altura do texto em pixels.
    pub fn measure(text: &str, size: f32) -> (f32, f32) {
        unsafe {
            let dc = CreateCompatibleDC(None);
            let f = font(size);
            let old = SelectObject(dc, f.into());
            let (w, h) = calc(dc, text);
            SelectObject(dc, old);
            let _ = DeleteObject(f.into());
            let _ = DeleteDC(dc);
            (w as f32, h as f32)
        }
    }

    /// Desenha `text` com o canto superior esquerdo em (x, y).
    pub fn draw(img: &mut RgbaImage, x: f32, y: f32, text: &str, color: [u8; 4], size: f32) {
        if text.is_empty() {
            return;
        }
        unsafe {
            let dc = CreateCompatibleDC(None);
            let f = font(size);
            let old_font = SelectObject(dc, f.into());
            let (w, h) = calc(dc, text);
            let (w, h) = (w.max(1) + 4, h.max(1) + 4);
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
            let Ok(bmp) = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) else {
                SelectObject(dc, old_font);
                let _ = DeleteObject(f.into());
                let _ = DeleteDC(dc);
                return;
            };
            let old_bmp = SelectObject(dc, bmp.into());
            // Fundo preto, texto branco: o brilho de cada pixel é a cobertura.
            std::ptr::write_bytes(bits as *mut u8, 0, (w * h * 4) as usize);
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, windows::Win32::Foundation::COLORREF(0x00ff_ffff));
            let mut wide: Vec<u16> = text.encode_utf16().collect();
            let mut r = RECT { left: 2, top: 2, right: w, bottom: h };
            DrawTextW(dc, &mut wide, &mut r, DT_LEFT | DT_TOP | DT_NOPREFIX);
            let _ = windows::Win32::Graphics::Gdi::GdiFlush();

            let src = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize);
            let (iw, ih) = img.dimensions();
            let ox = x.round() as i32 - 2;
            let oy = y.round() as i32 - 2;
            let ca = color[3] as f32 / 255.0;
            for py in 0..h {
                let ty = oy + py;
                if ty < 0 || ty >= ih as i32 {
                    continue;
                }
                for px in 0..w {
                    let tx = ox + px;
                    if tx < 0 || tx >= iw as i32 {
                        continue;
                    }
                    let i = ((py * w + px) * 4) as usize;
                    let cov = src[i].max(src[i + 1]).max(src[i + 2]) as f32 / 255.0;
                    if cov <= 0.0 {
                        continue;
                    }
                    let a = cov * ca;
                    let p = img.get_pixel_mut(tx as u32, ty as u32);
                    crate::raster::blend(p, color, a);
                }
            }

            SelectObject(dc, old_bmp);
            SelectObject(dc, old_font);
            let _ = DeleteObject(bmp.into());
            let _ = DeleteObject(f.into());
            let _ = DeleteDC(dc);
        }
    }
}

#[cfg(windows)]
pub use imp::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn text_is_measured_and_drawn() {
        let (w1, h1) = measure("Olá", 20.0);
        let (w2, _) = measure("Olá mundo", 20.0);
        assert!(w1 > 10.0 && h1 >= 20.0 && w2 > w1, "{w1} {h1} {w2}");
        let mut img = RgbaImage::from_pixel(120, 40, image::Rgba([255, 255, 255, 255]));
        draw(&mut img, 5.0, 5.0, "Teste", [255, 0, 0, 255], 24.0);
        let reds = img.pixels().filter(|p| p[0] > 200 && p[1] < 60 && p[2] < 60).count();
        assert!(reds > 40, "poucos pixels de texto: {reds}");
        // Nada fora da caixa medida.
        let (w, _) = measure("Teste", 24.0);
        let right = (5.0 + w + 3.0) as u32;
        assert!((right..120).all(|x| (0..40).all(|y| img.get_pixel(x, y).0 == [255, 255, 255, 255])));
    }
}
