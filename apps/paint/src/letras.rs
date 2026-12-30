//! Texto com GDI: mede, desenha e lista as fontes instaladas.

use paint_motor::texto::{Fonte, Tipografia};
use std::cell::RefCell;
use windows::Win32::Foundation::{COLORREF, LPARAM, SIZE};
use windows::Win32::Graphics::Gdi::*;
use windows::core::{HSTRING, PCWSTR};

/// Um DC de memória com a última fonte usada já criada.
pub struct Gdi {
    dc: HDC,
    atual: RefCell<Option<(Fonte, HFONT, HGDIOBJ)>>,
}

impl Gdi {
    pub fn novo() -> Gdi {
        Gdi { dc: unsafe { CreateCompatibleDC(None) }, atual: RefCell::new(None) }
    }
    fn usa(&self, f: &Fonte) {
        let mut a = self.atual.borrow_mut();
        if a.as_ref().is_some_and(|x| x.0 == *f) {
            return;
        }
        self.solta(a.take());
        unsafe {
            let h = CreateFontW(
                -(f.px().round().max(1.) as i32),
                0,
                0,
                0,
                if f.negrito { 700 } else { 400 },
                f.italico as u32,
                f.sublinhado as u32,
                f.tachado as u32,
                DEFAULT_CHARSET,
                OUT_TT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                ANTIALIASED_QUALITY,
                0,
                &HSTRING::from(f.familia.as_str()),
            );
            let velha = SelectObject(self.dc, h.into());
            *a = Some((f.clone(), h, velha));
        }
    }
    fn solta(&self, a: Option<(Fonte, HFONT, HGDIOBJ)>) {
        if let Some((_, h, velha)) = a {
            unsafe {
                SelectObject(self.dc, velha);
                let _ = DeleteObject(h.into());
            }
        }
    }
}

impl Drop for Gdi {
    fn drop(&mut self) {
        let a = self.atual.borrow_mut().take();
        self.solta(a);
        unsafe {
            let _ = DeleteDC(self.dc);
        }
    }
}

impl Tipografia for Gdi {
    fn altura(&self, f: &Fonte) -> i32 {
        self.usa(f);
        let mut m = TEXTMETRICW::default();
        unsafe {
            let _ = GetTextMetricsW(self.dc, &mut m);
        }
        (m.tmHeight + m.tmExternalLeading).max(1)
    }

    fn avancos(&self, f: &Fonte, s: &[char]) -> Vec<i32> {
        if s.is_empty() {
            return vec![];
        }
        self.usa(f);
        let u: Vec<u16> = s.iter().collect::<String>().encode_utf16().collect();
        let mut dx = vec![0i32; u.len()];
        let mut t = SIZE::default();
        unsafe {
            let _ = GetTextExtentExPointW(self.dc, PCWSTR(u.as_ptr()), u.len() as i32, 0, None, Some(dx.as_mut_ptr()), &mut t);
        }
        // Um caractere pode ocupar duas unidades UTF-16: vale a última.
        let mut i = 0;
        s.iter()
            .map(|c| {
                i += c.len_utf16();
                dx[i - 1]
            })
            .collect()
    }

    fn mascara(&self, f: &Fonte, linhas: &[(String, i32, i32)], w: i32, h: i32) -> Vec<u8> {
        let n = w.max(0) as usize * h.max(0) as usize;
        let mut m = vec![0; n];
        if n == 0 {
            return m;
        }
        self.usa(f);
        unsafe {
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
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
            let Ok(bmp) = CreateDIBSection(Some(self.dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) else { return m };
            let velho = SelectObject(self.dc, bmp.into());
            SetBkMode(self.dc, TRANSPARENT);
            SetTextColor(self.dc, COLORREF(0x00FF_FFFF));
            for (s, x, y) in linhas {
                let u: Vec<u16> = s.encode_utf16().collect();
                let _ = TextOutW(self.dc, *x, *y, &u);
            }
            let _ = GdiFlush();
            // Letra branca em fundo preto (o DIB nasce zerado): o brilho é a cobertura.
            let px = std::slice::from_raw_parts(bits as *const [u8; 4], n);
            for (c, p) in m.iter_mut().zip(px) {
                *c = p[1];
            }
            SelectObject(self.dc, velho);
            let _ = DeleteObject(bmp.into());
        }
        m
    }
}

/// Famílias de fontes instaladas, em ordem alfabética.
pub fn familias() -> Vec<String> {
    unsafe extern "system" fn junta(l: *const LOGFONTW, _: *const TEXTMETRICW, _: u32, p: LPARAM) -> i32 {
        unsafe {
            let v = &mut *(p.0 as *mut Vec<String>);
            let n = &(*l).lfFaceName;
            let fim = n.iter().position(|c| *c == 0).unwrap_or(n.len());
            let s = String::from_utf16_lossy(&n[..fim]);
            if !s.is_empty() && !s.starts_with('@') {
                v.push(s);
            }
        }
        1
    }
    let mut v: Vec<String> = Vec::new();
    unsafe {
        let dc = CreateCompatibleDC(None);
        let l = LOGFONTW { lfCharSet: DEFAULT_CHARSET, ..Default::default() };
        EnumFontFamiliesExW(dc, &l, Some(junta), LPARAM(&mut v as *mut _ as isize), 0);
        let _ = DeleteDC(dc);
    }
    v.sort_by_key(|s| s.to_lowercase());
    v.dedup();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fonte(pt: f32) -> Fonte {
        Fonte { familia: "Segoe UI".into(), pt, negrito: false, italico: false, sublinhado: false, tachado: false }
    }

    #[test]
    fn mede_e_desenha() {
        let g = Gdi::novo();
        let f = fonte(18.);
        let s: Vec<char> = "Olá😀b".chars().collect();
        let a = g.avancos(&f, &s);
        assert_eq!(a.len(), 5);
        assert!(a.windows(2).all(|w| w[0] <= w[1]) && a[0] > 5, "{a:?}");
        assert!(g.altura(&f) >= 24);
        let m = g.mascara(&f, &[("Olá".into(), 2, 2)], 80, 40);
        assert!(m.iter().filter(|c| **c > 200).count() > 40);
        let direita = a[2] + 2 + 4;
        assert!((0..40).all(|y| (direita..80).all(|x| m[(y * 80 + x) as usize] == 0)));
        let mut n = f.clone();
        n.sublinhado = true;
        let t = |m: &[u8]| m.iter().filter(|c| **c > 0).count();
        assert!(t(&g.mascara(&n, &[("Olá".into(), 2, 2)], 80, 40)) > t(&m));
    }

    #[test]
    fn lista_fontes() {
        let v = familias();
        assert!(v.iter().any(|f| f == "Segoe UI"));
        assert!(v.windows(2).all(|w| w[0] != w[1]));
    }
}
