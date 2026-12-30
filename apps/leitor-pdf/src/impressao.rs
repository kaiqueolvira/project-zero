//! Impressão: onde a página cai na folha, e o envio pelo GDI. O diálogo é o do Windows.

use crate::desenho::{Motor, Quadro, Trabalho, cancelado};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::Xps::{AbortDoc, DOCINFOW, EndDoc, EndPage, StartDocW, StartPage};
use windows::core::{HSTRING, PCWSTR};

/// "1-3, 7, 10-" vira a lista de páginas (a partir de 0), na ordem escrita.
pub fn intervalo(s: &str, total: usize) -> Result<Vec<usize>, String> {
    let ruim = || "Escreva as páginas assim: 1-3, 7, 10-12.".to_string();
    let mut v = vec![];
    for p in s.split([',', ';']).map(str::trim).filter(|p| !p.is_empty()) {
        let n = |s: &str| s.trim().parse::<usize>().map_err(|_| ruim());
        let (a, b) = match p.split_once('-') {
            Some((a, "")) => (n(a)?, total),
            Some(("", b)) => (1, n(b)?),
            Some((a, b)) => (n(a)?, n(b)?),
            None => (n(p)?, n(p)?),
        };
        if a == 0 || a > total || b == 0 || b > total {
            return Err(format!("O documento vai da página 1 à {total}."));
        }
        if a > b {
            return Err(ruim());
        }
        v.extend(a - 1..b);
        if v.len() > 100_000 {
            return Err("São páginas demais de uma vez.".into());
        }
    }
    if v.is_empty() { Err(ruim()) } else { Ok(v) }
}

/// A folha, em pontos do aparelho.
#[derive(Clone, Copy, Debug)]
pub struct Folha {
    pub dpi: (i32, i32),
    /// Área onde a impressora consegue escrever.
    pub util: (i32, i32),
}

/// Onde a página entra: x, y, largura, altura, e se foi virada para aproveitar a folha.
pub fn lugar(f: &Folha, pag: (f32, f32), ajusta: bool) -> (i32, i32, i32, i32, bool) {
    let (uw, uh) = (f.util.0.max(1) as f32, f.util.1.max(1) as f32);
    let vira = (pag.0 > pag.1) != (uw > uh) && pag.0 != pag.1;
    let pag = if vira { (pag.1, pag.0) } else { pag };
    let (w, h) = (pag.0 / 96. * f.dpi.0 as f32, pag.1 / 96. * f.dpi.1 as f32);
    let k = if ajusta { (uw / w).min(uh / h) } else { 1. };
    let (w, h) = (w * k, h * k);
    (((uw - w) / 2.).round() as i32, ((uh - h) / 2.).round() as i32, (w.round() as i32).max(1), (h.round() as i32).max(1), vira)
}

/// Põe o desenho no lugar dele.
pub fn poe(dc: HDC, q: &Quadro, x: i32, y: i32, w: i32, h: i32) -> bool {
    let bgr: Vec<u8> = q.px.chunks_exact(3).flat_map(|p| [p[2], p[1], p[0], 0]).collect();
    if bgr.len() != q.w as usize * q.h as usize * 4 {
        return false;
    }
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: q.w as i32, biHeight: -(q.h as i32), biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() },
        ..Default::default()
    };
    unsafe {
        SetStretchBltMode(dc, HALFTONE);
        StretchDIBits(dc, x, y, w, h, 0, 0, q.w as i32, q.h as i32, Some(bgr.as_ptr() as *const _), &info, DIB_RGB_COLORS, SRCCOPY) != 0
    }
}

pub fn solta(hdc: isize) {
    unsafe {
        let _ = DeleteDC(HDC(hdc as *mut _));
    }
}

/// Imprime e solta o HDC. Devolve quantas páginas saíram.
pub fn imprime(m: &Motor, t: &Trabalho, avisa: &dyn Fn(usize, usize)) -> Result<usize, String> {
    let r = envia(m, t, avisa);
    solta(t.hdc);
    r
}

fn envia(m: &Motor, t: &Trabalho, avisa: &dyn Fn(usize, usize)) -> Result<usize, String> {
    if crate::sistema::protegido() {
        return Err("No modo de teste nada é impresso.".into());
    }
    let dc = HDC(t.hdc as *mut _);
    unsafe {
        let cap = |i| GetDeviceCaps(Some(dc), i);
        let f = Folha { dpi: (cap(LOGPIXELSX), cap(LOGPIXELSY)), util: (cap(HORZRES), cap(VERTRES)) };
        if f.dpi.0 <= 0 || f.dpi.1 <= 0 || f.util.0 <= 0 || f.util.1 <= 0 {
            return Err("A impressora não informou o tamanho do papel.".into());
        }
        let nome = HSTRING::from(&t.titulo);
        let di = DOCINFOW { cbSize: size_of::<DOCINFOW>() as i32, lpszDocName: PCWSTR(nome.as_ptr()), ..Default::default() };
        if StartDocW(dc, &di) <= 0 {
            return Err("O Windows recusou o trabalho de impressão.".into());
        }
        let falha = |e: String| {
            AbortDoc(dc);
            Err(e)
        };
        for (i, p) in t.pags.iter().enumerate() {
            if cancelado(t) {
                return falha("Impressão cancelada.".into());
            }
            avisa(i, t.pags.len());
            let tam = match m.tamanho(*p) {
                Ok(t) => t,
                Err(_) => return falha(format!("Não deu para ler a página {}.", p + 1)),
            };
            let (x, y, w, h, vira) = lugar(&f, tam, t.ajusta);
            // 300 pontos por polegada bastam e cabem na memória.
            let k = (300. / f.dpi.0.max(f.dpi.1) as f32).min(1.).min((34e6 / (w as f32 * h as f32)).sqrt());
            let (pw, ph) = (((w as f32 * k) as u32).clamp(1, 16_000), ((h as f32 * k) as u32).clamp(1, 16_000));
            let (rw, rh) = if vira { (ph, pw) } else { (pw, ph) };
            let q = match m.desenha(*p, rw, rh, None) {
                Ok(q) => q.girado(vira as i32),
                Err(_) => return falha(format!("Não deu para desenhar a página {}.", p + 1)),
            };
            if StartPage(dc) <= 0 || !poe(dc, &q, x, y, w, h) || EndPage(dc) <= 0 {
                return falha("A impressora parou de aceitar as páginas.".into());
            }
        }
        if EndDoc(dc) <= 0 {
            return Err("A impressora não terminou o trabalho.".into());
        }
    }
    Ok(t.pags.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intervalos() {
        assert_eq!(intervalo("1-3, 5", 9).unwrap(), [0, 1, 2, 4]);
        assert_eq!(intervalo("8-;-2", 9).unwrap(), [7, 8, 0, 1]);
        for r in ["", "0", "10", "3-1", "a", "1-99", "1--2"] {
            assert!(intervalo(r, 9).is_err(), "{r}");
        }
    }
    #[test]
    fn lugar_na_folha() {
        let f = Folha { dpi: (600, 600), util: (4800, 6600) }; // 8 × 11 pol
        // A4 em pé, ajustada: encosta na altura e fica centrada
        let (x, y, w, h, v) = lugar(&f, (793.7, 1122.5), true);
        assert!(!v && y == 0 && h == 6600 && x > 0 && (x * 2 + w - 4800).abs() <= 1);
        // Deitada: vira para aproveitar a folha
        let (.., w, h, v) = lugar(&f, (1056., 768.), true);
        assert!(v && w == 4800 && h == 6600);
        // Tamanho real: 1 polegada = 600 pontos
        assert_eq!(lugar(&f, (96., 96.), false), (2100, 3000, 600, 600, false));
    }
    #[test]
    fn desenha_num_dc_de_memoria() {
        unsafe {
            let dc = CreateCompatibleDC(None);
            let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: 40, biHeight: -40, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
            let mut p = std::ptr::null_mut();
            let bm = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut p, None, 0).unwrap();
            let velho = SelectObject(dc, bm.into());
            assert!(poe(dc, &Quadro { w: 2, h: 2, px: vec![255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255] }, 10, 10, 20, 20));
            assert_eq!(GetPixel(dc, 12, 12).0, 0x0000FF);
            assert_eq!(GetPixel(dc, 27, 12).0, 0x00FF00);
            assert_eq!(GetPixel(dc, 2, 2).0, 0);
            assert!(!poe(dc, &Quadro { w: 9, h: 9, px: vec![0; 3] }, 0, 0, 1, 1));
            SelectObject(dc, velho);
            let _ = DeleteObject(bm.into());
            let _ = DeleteDC(dc);
        }
    }
}
