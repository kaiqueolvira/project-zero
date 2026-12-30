//! Abrir imagens (com limite de tamanho), codificar para gravar e quadros de GIF e WebP animados.

use crate::arq::{self, PELO_WINDOWS, extensao};
use crate::exif;
use image::codecs::{gif, jpeg, png, webp};
use image::{AnimationDecoder, ColorType, ImageDecoder, ImageEncoder, ImageFormat, ImageReader};
use paint_motor::transforma::redimensiona;
use paint_motor::{Img, tamanho_ok};
use std::io::{BufReader, Cursor};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Formato {
    Jpeg,
    Png,
    Webp,
    Bmp,
    Gif,
    Tiff,
}

impl Formato {
    pub const TODOS: [Formato; 6] = [Formato::Jpeg, Formato::Png, Formato::Webp, Formato::Bmp, Formato::Gif, Formato::Tiff];
    pub fn ext(self) -> &'static str {
        ["jpg", "png", "webp", "bmp", "gif", "tif"][self as usize]
    }
    pub fn nome(self) -> &'static str {
        ["JPEG", "PNG", "WebP (sem perda)", "BMP", "GIF", "TIFF"][self as usize]
    }
    pub fn extensoes(self) -> &'static [&'static str] {
        match self {
            Formato::Jpeg => &["jpg", "jpeg", "jpe", "jfif"],
            Formato::Png => &["png"],
            Formato::Webp => &["webp"],
            Formato::Bmp => &["bmp", "dib"],
            Formato::Gif => &["gif"],
            Formato::Tiff => &["tif", "tiff"],
        }
    }
    #[cfg(test)]
    pub fn da_extensao(p: &Path) -> Option<Formato> {
        let e = extensao(p);
        Formato::TODOS.into_iter().find(|f| f.extensoes().contains(&e.as_str()))
    }
    pub fn guarda_exif(self) -> bool {
        matches!(self, Formato::Jpeg | Formato::Png | Formato::Webp)
    }
    pub fn guarda_transparencia(self) -> bool {
        !matches!(self, Formato::Jpeg | Formato::Bmp)
    }
}

/// Uma foto aberta, já em pé.
pub struct Foto {
    pub caminho: PathBuf,
    pub img: Img,
    /// Formato em que dá para salvar por cima (HEIC, ICO e afins só abrem).
    pub formato: Option<Formato>,
    pub exif: Option<Vec<u8>>,
    pub icc: Option<Vec<u8>>,
    pub animada: bool,
    /// O que se perderia ao salvar por cima (animação, outras páginas).
    pub perde: Option<&'static str>,
    /// Data e tamanho do arquivo quando foi aberto: salvar por cima confere se ele mudou.
    pub marca: Option<Marca>,
}

pub type Marca = (std::time::SystemTime, u64);
pub fn marca(p: &Path) -> Option<Marca> {
    let m = std::fs::metadata(p).ok()?;
    Some((m.modified().ok()?, m.len()))
}

const LIMITE_ARQUIVO: u64 = 1 << 30;

pub fn abre(p: &Path) -> Result<Foto, String> {
    let marca = marca(p);
    match &marca {
        None => return Err("O arquivo não existe mais ou não pode ser lido.".into()),
        Some((_, 0)) => return Err("O arquivo está vazio.".into()),
        Some((_, n)) if *n > LIMITE_ARQUIVO => return Err("O arquivo passa de 1 GB: grande demais para uma foto.".into()),
        _ => {}
    }
    let e = extensao(p);
    let e_raw = ["dng", "cr2", "cr3", "nef", "arw", "orf", "rw2", "raf", "pef", "srw"].contains(&e.as_str());
    let b = std::fs::read(p).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => "Sem permissão para ler o arquivo.".to_string(),
        _ => arq::erro_disco(&e),
    })?;
    if !e_raw {
        // O que vale é o conteúdo: um PNG com nome de HEIC abre pelo caminho normal.
        match decodifica(&b) {
            Ok(f) => return Ok(Foto { caminho: p.into(), marca, ..f }),
            Err(m) if !PELO_WINDOWS.contains(&e.as_str()) => return Err(m),
            Err(_) => {}
        }
    }
    let exif = exif::acha(&b[..b.len().min(4 << 20)]).map(|x| x[..x.len().min(64 << 10)].to_vec());
    drop(b);
    let img = crate::sistema::le_pelo_windows(p).map_err(|c| {
        let falta = match e.as_str() {
            "avif" => "“Extensão de Vídeo AV1”",
            "heic" | "heif" | "hif" => "“Extensões de Imagem HEIF” e “Extensões de Vídeo HEVC”",
            "jxl" => "“Extensão de Imagem JPEG XL”",
            _ if e_raw => "“Extensão de Imagem Raw”",
            _ => return format!("O Windows não conseguiu ler o arquivo ({c})."),
        };
        format!("O Windows não conseguiu ler este {}. Ele precisa da {falta}, da Microsoft Store; se já está instalada, o arquivo está danificado ({c}).", e.to_uppercase())
    })?;
    Ok(Foto { caminho: p.into(), img, formato: None, exif, icc: None, animada: false, perde: None, marca })
}

fn ruim(e: image::ImageError) -> String {
    match e {
        image::ImageError::Limits(_) => "A imagem é grande demais para abrir com segurança.".into(),
        image::ImageError::Unsupported(_) => "O arquivo usa um tipo de imagem que o app não conhece.".into(),
        _ => "O arquivo está danificado: não deu para ler a imagem.".into(),
    }
}

/// Lê dos bytes, com limite de dimensões e de memória, e aplica a orientação EXIF.
pub fn decodifica(b: &[u8]) -> Result<Foto, String> {
    let r = ImageReader::new(Cursor::new(b)).with_guessed_format().map_err(|e| e.to_string())?;
    let formato = match r.format() {
        Some(ImageFormat::Jpeg) => Some(Formato::Jpeg),
        Some(ImageFormat::Png) => Some(Formato::Png),
        Some(ImageFormat::WebP) => Some(Formato::Webp),
        Some(ImageFormat::Bmp) => Some(Formato::Bmp),
        Some(ImageFormat::Gif) => Some(Formato::Gif),
        Some(ImageFormat::Tiff) => Some(Formato::Tiff),
        Some(_) => None,
        None => return Err("Este arquivo não é uma imagem que o app consiga abrir.".into()),
    };
    let mut d = r.into_decoder().map_err(ruim)?;
    let (w, h) = d.dimensions();
    tamanho_ok(w as i64, h as i64)?;
    let mut limites = image::Limits::default();
    limites.max_alloc = Some(1 << 30);
    d.set_limits(limites).map_err(ruim)?;
    let exif = d.exif_metadata().ok().flatten();
    // Perfil gigante não é perfil, e o de tinta (CMYK) não vale para a imagem já em RGB.
    let icc = d.icc_profile().ok().flatten().filter(|p| p.len() < 4 << 20 && p.get(16..20).is_some_and(|c| *c == *b"RGB "));
    let giro = d.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut i = image::DynamicImage::from_decoder(d).map_err(ruim)?;
    i.apply_orientation(giro);
    let i = i.into_rgba8();
    let (w, h) = (i.width() as i32, i.height() as i32);
    let img = Img::de_bytes(w, h, i.as_raw()).ok_or("A imagem está vazia.")?;
    let animada = animada(b);
    let perde = if animada { Some("a animação") } else { exif::tem_mais_paginas(b).then_some("as outras páginas") };
    Ok(Foto { caminho: PathBuf::new(), img, formato, exif, icc, animada, perde, marca: None })
}

fn animada(b: &[u8]) -> bool {
    if b.starts_with(b"GIF8") {
        // Dois quadros já bastam para saber.
        return gif::GifDecoder::new(Cursor::new(b)).is_ok_and(|d| d.into_frames().take(2).filter(|f| f.is_ok()).count() == 2);
    }
    b.starts_with(b"RIFF") && webp::WebPDecoder::new(Cursor::new(b)).is_ok_and(|d| d.has_animation())
}

/// Reduz para caber em `lado` × `lado`; imagem menor fica como está.
pub fn cabe(i: &Img, lado: i32) -> Img {
    let m = i.w.max(i.h);
    if m <= lado {
        return i.clone();
    }
    let k = lado as f64 / m as f64;
    let t = |v: i32| ((v as f64 * k).round() as i32).max(1);
    redimensiona(i, t(i.w), t(i.h), true)
}

/// Quadros de uma animação, um por vez, sem guardar todos na memória. Recomeça sozinha; termina
/// quando `manda` devolve `false`.
pub fn anima(p: &Path, lado: i32, mut manda: impl FnMut(Img, Duration) -> bool) {
    loop {
        let abre = || Some(BufReader::new(std::fs::File::open(p).ok()?));
        let mut lim = image::Limits::default();
        lim.max_alloc = Some(256 << 20);
        let quadros = if extensao(p) == "webp" {
            abre().and_then(|r| webp::WebPDecoder::new(r).ok()).map(|d| d.into_frames())
        } else {
            abre().and_then(|r| gif::GifDecoder::new(r).ok()).and_then(|mut d| d.set_limits(lim).ok().map(|_| d.into_frames()))
        };
        let mut n = 0;
        for q in quadros.into_iter().flatten().map_while(|q| q.ok()) {
            let (num, den) = q.delay().numer_denom_ms();
            let ms = num / den.max(1);
            // Como os navegadores: tempos quase zero viram 100 ms.
            let ms = if ms < 20 { 100 } else { ms.min(60_000) };
            let b = q.into_buffer();
            let (w, h) = (b.width() as i32, b.height() as i32);
            if tamanho_ok(w as i64, h as i64).is_err() {
                return;
            }
            let Some(i) = Img::de_bytes(w, h, b.as_raw()) else { return };
            if !manda(cabe(&i, lado), Duration::from_millis(ms as u64)) {
                return;
            }
            n += 1;
        }
        if n < 2 {
            return;
        }
    }
}

fn rgb(i: &Img) -> Vec<u8> {
    i.px.iter().flat_map(|p| [p[0], p[1], p[2]]).collect()
}

pub struct Gravar<'a> {
    pub formato: Formato,
    /// 1 a 100, só para JPEG.
    pub qualidade: u8,
    pub exif: Option<&'a [u8]>,
    pub icc: Option<&'a [u8]>,
}

/// Bytes do arquivo pronto, e se os dados da câmera foram junto.
pub fn codifica(i: &Img, g: &Gravar) -> Result<(Vec<u8>, bool), String> {
    let f = g.formato;
    let (w, h) = (i.w as u32, i.h as u32);
    let txt = |e: image::ImageError| format!("Não deu para gerar o arquivo: {e}");
    let limite = match f {
        Formato::Webp => 16383,
        Formato::Jpeg | Formato::Gif => 65535,
        _ => u32::MAX,
    };
    if w > limite || h > limite {
        return Err(format!("{} aceita no máximo {limite} px por lado.", f.nome()));
    }
    // O JPEG guarda o bloco num pedaço de no máximo 64 KB.
    let exif = g.exif.filter(|_| f.guarda_exif()).and_then(|e| exif::para_gravar(e, w, h)).filter(|e| f != Formato::Jpeg || e.len() < 65_500);
    let opaca = !i.tem_transparencia();
    let mut fundo;
    let i = if !opaca && !f.guarda_transparencia() {
        fundo = i.clone();
        fundo.mapeia(|p| paint_motor::img::sobre(paint_motor::img::BRANCO, p, 255));
        &fundo
    } else {
        i
    };
    let sem_alfa = opaca || !f.guarda_transparencia();
    let mut v = Vec::new();
    let mut tem = exif.is_some();
    macro_rules! escreve {
        ($e:expr) => {{
            let mut e = $e;
            if let Some(x) = exif {
                tem = e.set_exif_metadata(x).is_ok();
            }
            if let Some(c) = g.icc {
                // Formato sem lugar para o perfil: a imagem vai sem ele.
                let _ = e.set_icc_profile(c.to_vec());
            }
            if sem_alfa {
                e.write_image(&rgb(i), w, h, ColorType::Rgb8.into()).map_err(txt)?;
            } else {
                e.write_image(i.bytes(), w, h, ColorType::Rgba8.into()).map_err(txt)?;
            }
        }};
    }
    match f {
        Formato::Jpeg => escreve!(jpeg::JpegEncoder::new_with_quality(Cursor::new(&mut v), g.qualidade.clamp(1, 100))),
        Formato::Png => escreve!(png::PngEncoder::new_with_quality(Cursor::new(&mut v), png::CompressionType::Level(3), png::FilterType::Adaptive)),
        Formato::Webp => escreve!(webp::WebPEncoder::new_lossless(Cursor::new(&mut v))),
        Formato::Bmp => escreve!(image::codecs::bmp::BmpEncoder::new(&mut v)),
        Formato::Tiff => escreve!(image::codecs::tiff::TiffEncoder::new(Cursor::new(&mut v))),
        Formato::Gif => {
            let q = image::RgbaImage::from_raw(w, h, i.bytes().to_vec()).ok_or("imagem inválida")?;
            let mut e = gif::GifEncoder::new_with_speed(&mut v, 10);
            e.encode_frame(image::Frame::new(q)).map_err(txt)?;
        }
    }
    Ok((v, tem))
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::teste::{foto, pasta};

    pub fn grava(p: &Path, i: &Img, exif: Option<&[u8]>) {
        let g = Gravar { formato: Formato::da_extensao(p).unwrap(), qualidade: 95, exif, icc: None };
        std::fs::write(p, codifica(i, &g).unwrap().0).unwrap();
    }

    #[test]
    fn todos_os_formatos_vao_e_voltam() {
        let d = pasta("formatos");
        let i = foto(60, 40, 3);
        let e = exif::tests::monta(false, 1, false);
        for f in Formato::TODOS {
            let p = d.join(format!("a.{}", f.ext()));
            let (b, tem) = codifica(&i, &Gravar { formato: f, qualidade: 95, exif: Some(&e), icc: None }).unwrap();
            assert_eq!(tem, f.guarda_exif(), "{f:?}");
            std::fs::write(&p, b).unwrap();
            let a = abre(&p).unwrap();
            assert_eq!((a.img.w, a.img.h, a.formato, a.animada), (60, 40, Some(f), false));
            assert_eq!(a.exif.is_some(), f.guarda_exif(), "{f:?}");
            if f.guarda_exif() {
                assert_eq!(exif::cabecalho(&p).exif.unwrap().modelo, "Modelo X", "{f:?}");
            }
            assert_eq!(exif::cabecalho(&p).tamanho, Some((60, 40)), "{f:?}");
            if !matches!(f, Formato::Jpeg | Formato::Gif) {
                assert_eq!(a.img, i, "{f:?}");
            }
        }
    }

    #[test]
    fn orientacao_do_exif_e_aplicada() {
        let d = pasta("orienta");
        let mut i = Img::nova(40, 20, [250, 250, 250, 255]);
        i.preenche(paint_motor::Ret::novo(0, 0, 20, 20), [200, 0, 0, 255]);
        // monta um JPEG com a marca 6 (precisa girar 90° no sentido horário para ficar em pé)
        let mut j = vec![];
        let mut e = jpeg::JpegEncoder::new_with_quality(&mut j, 95);
        e.set_exif_metadata(exif::tests::monta(true, 6, false)).unwrap();
        e.write_image(&rgb(&i), 40, 20, ColorType::Rgb8.into()).unwrap();
        let p = d.join("r.jpg");
        std::fs::write(&p, j).unwrap();
        let a = abre(&p).unwrap();
        assert_eq!((a.img.w, a.img.h), (20, 40));
        assert!(a.img.em(10, 5)[1] < 60 && a.img.em(10, 35)[1] > 200, "o vermelho foi da esquerda para cima");
        assert_eq!(exif::cabecalho(&p).tamanho, Some((20, 40)));
        // gravada de novo, sai em pé e sem girar duas vezes
        let (b, tem) = codifica(&a.img, &Gravar { formato: Formato::Jpeg, qualidade: 95, exif: a.exif.as_deref(), icc: None }).unwrap();
        assert!(tem);
        std::fs::write(&p, b).unwrap();
        let c = abre(&p).unwrap();
        assert_eq!((c.img.w, c.img.h), (20, 40));
        assert_eq!(exif::cabecalho(&p).exif.unwrap().iso, Some(400));
    }

    #[test]
    fn entrada_ruim_vira_mensagem() {
        let d = pasta("ruins");
        let p = |n: &str, b: &[u8]| {
            let p = d.join(n);
            std::fs::write(&p, b).unwrap();
            abre(&p).err().unwrap()
        };
        assert!(p("vazio.jpg", b"").contains("vazio"));
        assert!(p("texto.png", b"isto nao e imagem").contains("não é uma imagem"));
        assert!(p("x.heic", b"isto nao e imagem").contains("HEVC"));
        assert!(p("x.dng", b"isto nao e imagem").contains("Raw"));
        assert!(abre(&d.join("sumiu.jpg")).err().unwrap().contains("não existe"));
        // PNG que se diz gigante: recusado antes de reservar memória
        let mut b = codifica(&foto(8, 8, 1), &Gravar { formato: Formato::Png, qualidade: 90, exif: None, icc: None }).unwrap().0;
        b[16..20].copy_from_slice(&60_000u32.to_be_bytes());
        b[20..24].copy_from_slice(&60_000u32.to_be_bytes());
        assert!(!p("bomba.png", &b).is_empty());
        // cortado em qualquer ponto: erro, nunca queda
        let b = codifica(&foto(32, 32, 1), &Gravar { formato: Formato::Jpeg, qualidade: 90, exif: None, icc: None }).unwrap().0;
        for n in (1..b.len()).step_by(37) {
            let _ = decodifica(&b[..n]);
        }
    }

    pub fn gif_animado(p: &Path, n: u8) {
        let mut v = vec![];
        let mut e = gif::GifEncoder::new(&mut v);
        for k in 0..n {
            let q = image::RgbaImage::from_pixel(40, 30, image::Rgba([k * 60, 40, 200 - k * 40, 255]));
            e.encode_frame(image::Frame::from_parts(q, 0, 0, image::Delay::from_numer_denom_ms(120, 1))).unwrap();
        }
        drop(e);
        std::fs::write(p, v).unwrap();
    }

    #[test]
    fn gif_anima_e_recomeca() {
        let p = pasta("gif").join("a.gif");
        gif_animado(&p, 3);
        assert!(abre(&p).unwrap().animada);
        let mut cores = vec![];
        anima(&p, 20, |i, t| {
            assert_eq!((i.w, i.h, t.as_millis()), (20, 15, 120));
            cores.push(i.em(5, 5)[0] / 50);
            cores.len() < 7
        });
        assert_eq!(cores, [0, 1, 2, 0, 1, 2, 0]);
        gif_animado(&p, 1);
        assert!(!abre(&p).unwrap().animada);
        anima(&p, 20, |_, _| true); // um quadro só: não fica em volta para sempre
    }
}
