//! Imagens que o navegador não abre (TIFF, HEIC, JPEG XR, ícone, EMF e WMF) viram PNG com o que o próprio Windows traz.
use anyhow::{anyhow, bail, Result};
use std::ffi::c_void;
use windows::{Graphics::Imaging::{BitmapAlphaMode, BitmapDecoder, BitmapPixelFormat, BitmapTransform, ColorManagementMode, ExifOrientationMode}, Storage::Streams::{DataWriter, InMemoryRandomAccessStream}, Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED}};

pub const EXTS: &[&str] = &["tif", "tiff", "heic", "heif", "jxr", "wdp", "ico", "emf", "wmf"];
const MAX: f64 = 4000.;
fn grava(w: u32, h: u32, d: Vec<u8>) -> Result<Vec<u8>> {
    let i = image::RgbaImage::from_raw(w, h, d).ok_or_else(|| anyhow!("imagem inválida"))?; let mut o = std::io::Cursor::new(vec![]); i.write_to(&mut o, image::ImageFormat::Png)?; Ok(o.into_inner())
}
pub fn para_png(ext: &str, d: &[u8]) -> Result<Vec<u8>> {
    match ext { "emf" => metarquivo(d), "wmf" => wmf(d), _ => foto(d).map_err(|e| anyhow!(if ext.starts_with("hei") { format!("o Windows deste computador não abriu a imagem HEIC: {e}") } else { format!("imagem não reconhecida: {e}") })) }
}
fn foto(d: &[u8]) -> Result<Vec<u8>> {
    // SAFETY: repetir CoInitializeEx na mesma thread é inofensivo.
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
    let m = InMemoryRandomAccessStream::new()?; let w = DataWriter::CreateDataWriter(&m)?; w.WriteBytes(d)?; w.StoreAsync()?.join()?; w.FlushAsync()?.join()?; m.Seek(0)?;
    let b = BitmapDecoder::CreateAsync(&m)?.join()?; let (l, a) = (b.OrientedPixelWidth()?, b.OrientedPixelHeight()?); if l == 0 || a == 0 || l as u64 * a as u64 > 100_000_000 { bail!("tamanho de imagem não aceito") }
    let p = b.GetPixelDataTransformedAsync(BitmapPixelFormat::Rgba8, BitmapAlphaMode::Straight, &BitmapTransform::new()?, ExifOrientationMode::RespectExifOrientation, ColorManagementMode::ColorManageToSRgb)?.join()?.DetachPixelData()?; grava(l, a, p.to_vec())
}

#[repr(C)] struct Ret { l: i32, t: i32, r: i32, b: i32 }
#[repr(C)] struct Info { tam: u32, w: i32, h: i32, planos: u16, bits: u16, comp: u32, resto: [u32; 6] }
#[repr(C)] struct Foto { mm: i32, x: i32, y: i32, mf: *mut c_void }
#[link(name = "gdi32")] extern "system" {
    fn SetEnhMetaFileBits(n: u32, d: *const u8) -> *mut c_void; fn SetWinMetaFileBits(n: u32, d: *const u8, dc: *mut c_void, f: *const Foto) -> *mut c_void; fn DeleteEnhMetaFile(h: *mut c_void) -> i32;
    fn PlayEnhMetaFile(dc: *mut c_void, h: *mut c_void, r: *const Ret) -> i32; fn CreateCompatibleDC(dc: *mut c_void) -> *mut c_void; fn DeleteDC(dc: *mut c_void) -> i32; fn GdiFlush() -> i32;
    fn CreateDIBSection(dc: *mut c_void, i: *const Info, uso: u32, bits: *mut *mut c_void, sec: *mut c_void, off: u32) -> *mut c_void; fn SelectObject(dc: *mut c_void, o: *mut c_void) -> *mut c_void; fn DeleteObject(o: *mut c_void) -> i32;
}
fn i32_em(d: &[u8], i: usize) -> Option<i32> { Some(i32::from_le_bytes(d.get(i..i + 4)?.try_into().ok()?)) }
fn i16_em(d: &[u8], i: usize) -> Option<i16> { Some(i16::from_le_bytes(d.get(i..i + 2)?.try_into().ok()?)) }
fn wmf(d: &[u8]) -> Result<Vec<u8>> {
    // Cabeçalho "placeable": traz a moldura e quantas unidades há em uma polegada.
    let (corpo, w, h) = if d.starts_with(&[0xD7, 0xCD, 0xC6, 0x9A]) { let g = |i| i16_em(d, i).map(f64::from).ok_or_else(|| anyhow!("WMF cortado")); let pol = g(14)?.max(1.); (d.get(22..).ok_or_else(|| anyhow!("WMF cortado"))?, (g(10)? - g(6)?).abs() / pol * 2540., (g(12)? - g(8)?).abs() / pol * 2540.) } else { (d, 10_000., 7_500.) };
    if corpo.len() < 18 || w < 1. || h < 1. { bail!("WMF inválido") }
    // SAFETY: o tamanho passado é o do próprio trecho; a função copia os dados.
    let e = unsafe { let f = Foto { mm: 8, x: w as i32, y: h as i32, mf: std::ptr::null_mut() }; SetWinMetaFileBits(corpo.len() as u32, corpo.as_ptr(), std::ptr::null_mut(), &f) }; if e.is_null() { bail!("WMF inválido") } desenha(e, w, h)
}
fn metarquivo(d: &[u8]) -> Result<Vec<u8>> {
    if d.len() < 88 || i32_em(d, 0) != Some(1) || d.get(40..44) != Some(b" EMF") { bail!("EMF inválido") } let g = |i| i32_em(d, i).unwrap_or(0) as f64; let (w, h) = (g(32) - g(24), g(36) - g(28)); if w < 1. || h < 1. { bail!("EMF sem tamanho") }
    // SAFETY: o tamanho passado é o do próprio trecho; a função copia os dados.
    let e = unsafe { SetEnhMetaFileBits(d.len() as u32, d.as_ptr()) }; if e.is_null() { bail!("EMF inválido") } desenha(e, w, h)
}
/// Toca o metarquivo sobre branco e sobre preto: a diferença entre os dois dá a transparência. `w` e `h` em centésimos de milímetro.
fn desenha(e: *mut c_void, w: f64, h: f64) -> Result<Vec<u8>> {
    let k = 96. / 2540. * 2.; let e0 = (MAX / (w * k).max(h * k)).min(1.); let (l, a) = ((w * k * e0).round().max(1.) as usize, (h * k * e0).round().max(1.) as usize); let n = l * a * 4;
    // SAFETY: `bits` aponta para l*a*4 bytes do DIB, que vive até o DeleteObject; tudo o que foi criado é liberado antes de sair.
    let r = unsafe {
        let dc = CreateCompatibleDC(std::ptr::null_mut()); let i = Info { tam: 40, w: l as i32, h: -(a as i32), planos: 1, bits: 32, comp: 0, resto: [0; 6] }; let mut bits: *mut c_void = std::ptr::null_mut(); let bm = CreateDIBSection(dc, &i, 0, &mut bits, std::ptr::null_mut(), 0);
        let r = if bm.is_null() || bits.is_null() { None } else {
            let ant = SelectObject(dc, bm); let area = Ret { l: 0, t: 0, r: l as i32, b: a as i32 }; let mut passa = |fundo: u8| { std::ptr::write_bytes(bits as *mut u8, fundo, n); let ok = PlayEnhMetaFile(dc, e, &area); GdiFlush(); (ok != 0).then(|| std::slice::from_raw_parts(bits as *const u8, n).to_vec()) };
            let r = passa(255).zip(passa(0)); SelectObject(dc, ant); r };
        if !bm.is_null() { DeleteObject(bm); } DeleteDC(dc); DeleteEnhMetaFile(e); r };
    let Some((cl, es)) = r else { bail!("o Windows não desenhou a imagem") };
    let o = cl.chunks_exact(4).zip(es.chunks_exact(4)).flat_map(|(c, p)| { let al = 255 - (0..3).map(|i| c[i].saturating_sub(p[i])).max().unwrap_or(0); let q = |i: usize| if al == 0 { 0 } else { (p[i] as u32 * 255 / al as u32).min(255) as u8 }; [q(2), q(1), q(0), al] }).collect(); grava(l as u32, a as u32, o)
}
#[cfg(test)]
mod testes { use super::*;
    fn ler(d: &[u8]) -> image::RgbaImage { image::load_from_memory(d).unwrap().to_rgba8() }
    #[test] fn metarquivos_e_tiff() {
        let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"50\"><rect x=\"0\" y=\"0\" width=\"50\" height=\"50\" fill=\"#ff0000\"/></svg>";
        for (e, d) in [("emf", crate::cena::vetor::emf(svg, 200.).unwrap()), ("wmf", crate::cena::vetor::wmf(svg, 150.).unwrap())] { let i = ler(&para_png(e, &d).unwrap()); let (w, h) = i.dimensions(); assert!((w as f32 / h as f32 - 2.).abs() < 0.1, "{e} {w}x{h}"); assert_eq!(i.get_pixel(w / 4, h / 2).0, [255, 0, 0, 255], "{e}"); }
        let t = crate::cena::vetor::tiff(&[image::RgbaImage::from_pixel(6, 4, image::Rgba([0, 128, 255, 255]))], 96.); let i = ler(&para_png("tif", &t).unwrap()); assert_eq!((i.dimensions(), i.get_pixel(3, 2).0), ((6, 4), [0, 128, 255, 255]));
        assert!(para_png("emf", b"nada").is_err() && para_png("wmf", &[0; 30]).is_err() && para_png("tif", b"nada").is_err())
    }
}
