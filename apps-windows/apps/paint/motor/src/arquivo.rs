//! Abrir e salvar: PNG, JPEG, BMP (4 tipos), GIF, TIFF e o projeto com camadas.

use crate::documento::{Doc, Fundo};
use crate::img::sobre;
use crate::transforma::luz;
use crate::{Img, Px, tamanho_ok};
use image::codecs::{gif, jpeg, png, tiff};
use image::{ColorType, ImageDecoder, ImageEncoder, ImageReader};
use serde::{Deserialize, Serialize};
use std::io::Cursor;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Formato {
    Png,
    Jpeg,
    Bmp24,
    Bmp256,
    Bmp16,
    BmpMono,
    Gif,
    Tiff,
    Projeto,
}

pub const EXT_PROJETO: &str = "mkpaint";
/// Extensões que sabemos abrir.
pub const ABRE: [&str; 13] = ["png", "jpg", "jpeg", "jpe", "jfif", "bmp", "dib", "gif", "tif", "tiff", "webp", "ico", EXT_PROJETO];

impl Formato {
    pub const TODOS: [Formato; 9] = [
        Formato::Png,
        Formato::Jpeg,
        Formato::Bmp24,
        Formato::Bmp256,
        Formato::Bmp16,
        Formato::BmpMono,
        Formato::Gif,
        Formato::Tiff,
        Formato::Projeto,
    ];
    pub fn nome(self) -> &'static str {
        match self {
            Formato::Png => "Imagem PNG",
            Formato::Jpeg => "Imagem JPEG",
            Formato::Bmp24 => "Bitmap de 24 bits",
            Formato::Bmp256 => "Bitmap de 256 cores",
            Formato::Bmp16 => "Bitmap de 16 cores",
            Formato::BmpMono => "Bitmap monocromático",
            Formato::Gif => "Imagem GIF",
            Formato::Tiff => "Imagem TIFF",
            Formato::Projeto => "Projeto do Paint (camadas)",
        }
    }
    pub fn extensoes(self) -> &'static [&'static str] {
        match self {
            Formato::Png => &["png"],
            Formato::Jpeg => &["jpg", "jpeg", "jpe", "jfif"],
            Formato::Bmp24 | Formato::Bmp256 | Formato::Bmp16 | Formato::BmpMono => &["bmp", "dib"],
            Formato::Gif => &["gif"],
            Formato::Tiff => &["tif", "tiff"],
            Formato::Projeto => &[EXT_PROJETO],
        }
    }
    pub fn da_extensao(p: &Path) -> Option<Formato> {
        let e = p.extension()?.to_str()?.to_lowercase();
        Formato::TODOS.into_iter().find(|f| f.extensoes().contains(&e.as_str()))
    }
    /// Garante a extensão certa no caminho escolhido.
    pub fn com_extensao(self, p: &Path) -> PathBuf {
        let e = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        if self.extensoes().contains(&e.as_str()) {
            return p.to_path_buf();
        }
        let mut s = p.as_os_str().to_owned();
        s.push(".");
        s.push(self.extensoes()[0]);
        s.into()
    }
    pub fn guarda_transparencia(self) -> bool {
        matches!(self, Formato::Png | Formato::Gif | Formato::Tiff | Formato::Projeto)
    }
}

pub struct Aberto {
    pub doc: Doc,
    /// Formato em que dá para salvar por cima (webp e ico só abrem).
    pub formato: Option<Formato>,
}

fn txt(e: impl std::fmt::Display) -> String {
    e.to_string()
}

pub fn abre(p: &Path) -> Result<Aberto, String> {
    let b = std::fs::read(p).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => "O arquivo não existe mais.".to_string(),
        std::io::ErrorKind::PermissionDenied => "Sem permissão para ler o arquivo.".to_string(),
        _ => txt(e),
    })?;
    if b.starts_with(MAGICA) {
        return Ok(Aberto { doc: le_projeto(&b)?, formato: Some(Formato::Projeto) });
    }
    let (img, formato) = decodifica(&b)?;
    let dpi = le_dpi(&b).unwrap_or((96., 96.));
    Ok(Aberto { doc: Doc::de_imagem(img, dpi), formato })
}

/// Lê uma imagem dos bytes, pelo conteúdo (não pela extensão), com a orientação EXIF aplicada.
pub fn decodifica(b: &[u8]) -> Result<(Img, Option<Formato>), String> {
    use image::ImageFormat as F;
    let r = ImageReader::new(Cursor::new(b)).with_guessed_format().map_err(txt)?;
    let formato = match r.format() {
        Some(F::Png) => Some(Formato::Png),
        Some(F::Jpeg) => Some(Formato::Jpeg),
        Some(F::Bmp) => Some(match b.get(28) {
            Some(1) => Formato::BmpMono,
            Some(4) => Formato::Bmp16,
            Some(8) => Formato::Bmp256,
            _ => Formato::Bmp24,
        }),
        Some(F::Gif) => Some(Formato::Gif),
        Some(F::Tiff) => Some(Formato::Tiff),
        Some(_) => None,
        None => return Err("Este arquivo não é uma imagem que o Paint consiga abrir.".into()),
    };
    let ruim = |e: image::ImageError| format!("O arquivo está danificado ou usa um tipo não aceito ({e}).");
    let mut d = r.into_decoder().map_err(ruim)?;
    let (w, h) = d.dimensions();
    tamanho_ok(w as i64, h as i64)?;
    let mut limites = image::Limits::default();
    limites.max_alloc = Some(1 << 31);
    d.set_limits(limites).map_err(ruim)?;
    let giro = d.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut i = image::DynamicImage::from_decoder(d).map_err(ruim)?;
    i.apply_orientation(giro);
    let i = i.into_rgba8();
    Img::de_bytes(i.width() as i32, i.height() as i32, i.as_raw()).map(|i| (i, formato)).ok_or_else(|| "Imagem vazia.".into())
}

/// Salva (primeiro num arquivo ao lado, depois troca) para nunca deixar um arquivo pela metade.
pub fn salva(doc: &Doc, p: &Path, f: Formato) -> Result<(), String> {
    let b = codifica(doc, f)?;
    let mut tmp = p.as_os_str().to_owned();
    tmp.push(".tmp-paint");
    let tmp = PathBuf::from(tmp);
    let r = std::fs::write(&tmp, b).and_then(|_| std::fs::rename(&tmp, p));
    if let Err(e) = r {
        let _ = std::fs::remove_file(&tmp);
        return Err(match e.kind() {
            std::io::ErrorKind::PermissionDenied => "Sem permissão para gravar aqui (o arquivo pode ser só leitura).".into(),
            _ => txt(e),
        });
    }
    Ok(())
}

pub fn codifica(doc: &Doc, f: Formato) -> Result<Vec<u8>, String> {
    if f == Formato::Projeto {
        return grava_projeto(doc);
    }
    let mut img = doc.achatar();
    if !f.guarda_transparencia() {
        let fundo = [doc.fundo.cor[0], doc.fundo.cor[1], doc.fundo.cor[2], 255];
        img.mapeia(|p| sobre(fundo, p, 255));
    }
    codifica_img(&img, doc.dpi, f)
}

fn codifica_img(img: &Img, dpi: (f32, f32), f: Formato) -> Result<Vec<u8>, String> {
    let (w, h) = (img.w as u32, img.h as u32);
    let mut v = Vec::new();
    match f {
        Formato::Png | Formato::Projeto => {
            // Nível 3: quatro vezes mais rápido que o padrão (3,3 s contra 13,6 s em 4000×3000) e 7% maior.
            let e = png::PngEncoder::new_with_quality(Cursor::new(&mut v), png::CompressionType::Level(3), png::FilterType::Adaptive);
            if img.tem_transparencia() {
                e.write_image(img.bytes(), w, h, ColorType::Rgba8.into()).map_err(txt)?;
            } else {
                e.write_image(&rgb(img), w, h, ColorType::Rgb8.into()).map_err(txt)?;
            }
            poe_dpi_png(&mut v, dpi);
        }
        Formato::Jpeg => {
            let mut e = jpeg::JpegEncoder::new_with_quality(Cursor::new(&mut v), 92);
            e.set_pixel_density(jpeg::PixelDensity {
                density: (dpi.0.round().clamp(1., 65535.) as u16, dpi.1.round().clamp(1., 65535.) as u16),
                unit: jpeg::PixelDensityUnit::Inches,
            });
            if w > 65535 || h > 65535 {
                return Err("JPEG aceita no máximo 65535 px por lado.".into());
            }
            e.write_image(&rgb(img), w, h, ColorType::Rgb8.into()).map_err(txt)?;
        }
        Formato::Bmp24 => v = bmp(img, dpi, 24),
        Formato::Bmp256 => v = bmp(img, dpi, 8),
        Formato::Bmp16 => v = bmp(img, dpi, 4),
        Formato::BmpMono => v = bmp(img, dpi, 1),
        Formato::Gif => {
            if w > 65535 || h > 65535 {
                return Err("GIF aceita no máximo 65535 px por lado.".into());
            }
            let q = image::RgbaImage::from_raw(w, h, img.bytes().to_vec()).ok_or("imagem inválida")?;
            let mut e = gif::GifEncoder::new_with_speed(&mut v, 10);
            e.encode_frame(image::Frame::new(q)).map_err(txt)?;
            drop(e);
        }
        Formato::Tiff => {
            let e = tiff::TiffEncoder::new(Cursor::new(&mut v));
            if img.tem_transparencia() {
                e.write_image(img.bytes(), w, h, ColorType::Rgba8.into()).map_err(txt)?;
            } else {
                e.write_image(&rgb(img), w, h, ColorType::Rgb8.into()).map_err(txt)?;
            }
            tiff_dpi(&mut v, Some(dpi));
        }
    }
    Ok(v)
}

fn rgb(i: &Img) -> Vec<u8> {
    i.px.iter().flat_map(|p| [p[0], p[1], p[2]]).collect()
}

// ------------------------------------------------------------ BMP

/// As 16 cores do Windows, na ordem da paleta VGA.
const VGA: [Px; 16] = [
    [0, 0, 0, 255],
    [128, 0, 0, 255],
    [0, 128, 0, 255],
    [128, 128, 0, 255],
    [0, 0, 128, 255],
    [128, 0, 128, 255],
    [0, 128, 128, 255],
    [128, 128, 128, 255],
    [192, 192, 192, 255],
    [255, 0, 0, 255],
    [0, 255, 0, 255],
    [255, 255, 0, 255],
    [0, 0, 255, 255],
    [255, 0, 255, 255],
    [0, 255, 255, 255],
    [255, 255, 255, 255],
];

/// 256 cores tiradas da própria imagem (corte mediano sobre um histograma de 15 bits).
fn paleta256(i: &Img) -> Vec<Px> {
    let mut hist = vec![(0u32, [0u64; 3]); 1 << 15];
    let k = |p: &Px| (p[0] as usize >> 3) << 10 | (p[1] as usize >> 3) << 5 | p[2] as usize >> 3;
    for p in &i.px {
        let h = &mut hist[k(p)];
        h.0 += 1;
        for c in 0..3 {
            h.1[c] += p[c] as u64;
        }
    }
    type Cor = ([u8; 3], u32);
    let media = |h: &(u32, [u64; 3])| std::array::from_fn(|c| (h.1[c] / h.0 as u64) as u8);
    let mut caixas: Vec<Vec<Cor>> = vec![hist.iter().filter(|h| h.0 > 0).map(|h| (media(h), h.0)).collect()];
    let extensao = |v: &[Cor]| {
        (0..3)
            .map(|c| {
                let (a, b) = v.iter().fold((255, 0), |(a, b), p| (p.0[c].min(a), p.0[c].max(b)));
                (b.saturating_sub(a), c)
            })
            .max()
            .unwrap_or((0, 0))
    };
    while caixas.len() < 256 {
        let Some((n, (_, c))) = caixas.iter().enumerate().filter(|(_, v)| v.len() > 1).map(|(n, v)| (n, extensao(v))).max_by_key(|(_, e)| e.0) else {
            break;
        };
        let mut v = caixas.swap_remove(n);
        v.sort_by_key(|p| p.0[c]);
        let total: u64 = v.iter().map(|p| p.1 as u64).sum();
        let mut soma = 0;
        let corte = v.iter().position(|p| {
            soma += p.1 as u64;
            soma * 2 >= total
        });
        let b = v.split_off((corte.unwrap_or(0) + 1).clamp(1, v.len() - 1));
        caixas.push(v);
        caixas.push(b);
    }
    caixas
        .iter()
        .map(|v| {
            let n: u64 = v.iter().map(|p| p.1 as u64).sum::<u64>().max(1);
            let m = |c: usize| (v.iter().map(|p| p.0[c] as u64 * p.1 as u64).sum::<u64>() / n) as u8;
            [m(0), m(1), m(2), 255]
        })
        .collect()
}

fn bmp(i: &Img, dpi: (f32, f32), bits: u16) -> Vec<u8> {
    let paleta = match bits {
        1 => vec![[0, 0, 0, 255], [255, 255, 255, 255]],
        4 => VGA.to_vec(),
        8 => paleta256(i),
        _ => vec![],
    };
    let passo = (i.w as usize * bits as usize).div_ceil(32) * 4;
    let ini = 54 + paleta.len() * 4;
    let tam = ini + passo * i.h as usize;
    let mut v = Vec::with_capacity(tam);
    let u32le = |v: &mut Vec<u8>, n: u32| v.extend(n.to_le_bytes());
    v.extend(b"BM");
    for n in [tam as u32, 0, ini as u32, 40, i.w as u32, i.h as u32] {
        u32le(&mut v, n);
    }
    v.extend(1u16.to_le_bytes());
    v.extend(bits.to_le_bytes());
    let ppm = |d: f32| (d / 0.0254).round() as u32;
    for n in [0, (passo * i.h as usize) as u32, ppm(dpi.0), ppm(dpi.1), paleta.len() as u32, 0] {
        u32le(&mut v, n);
    }
    v.extend(paleta.iter().flat_map(|p| [p[2], p[1], p[0], 0]));
    let mut perto = std::collections::HashMap::new();
    let mut indice = |p: Px| -> u8 {
        if bits == 1 {
            return (luz(p) >= 128) as u8;
        }
        *perto.entry([p[0], p[1], p[2]]).or_insert_with(|| {
            let d = |q: &Px| (0..3).map(|c| (p[c] as i32 - q[c] as i32).pow(2)).sum::<i32>();
            (0..paleta.len()).min_by_key(|k| d(&paleta[*k])).unwrap_or(0) as u8
        })
    };
    for y in (0..i.h).rev() {
        let ini = v.len();
        let l = i.linha(y, 0, i.w);
        match bits {
            24 => v.extend(l.iter().flat_map(|p| [p[2], p[1], p[0]])),
            8 => v.extend(l.iter().map(|p| indice(*p))),
            4 => v.extend(l.chunks(2).map(|c| indice(c[0]) << 4 | c.get(1).map_or(0, |p| indice(*p)))),
            _ => v.extend(l.chunks(8).map(|c| c.iter().enumerate().fold(0, |b, (k, p)| b | indice(*p) << (7 - k)))),
        }
        v.resize(ini + passo, 0);
    }
    v
}

// ------------------------------------------------------------ resolução (DPI)

fn crc(b: &[u8]) -> u32 {
    !b.iter().fold(!0u32, |mut c, x| {
        c ^= *x as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        c
    })
}

/// O codificador não grava a resolução: entra um bloco pHYs logo depois do cabeçalho.
fn poe_dpi_png(v: &mut Vec<u8>, dpi: (f32, f32)) {
    if v.len() < 33 {
        return;
    }
    let mut c = b"pHYs".to_vec();
    for d in [dpi.0, dpi.1] {
        c.extend(((d / 0.0254).round() as u32).to_be_bytes());
    }
    c.push(1);
    let k = crc(&c);
    let mut bloco = 9u32.to_be_bytes().to_vec();
    bloco.extend(&c);
    bloco.extend(k.to_be_bytes());
    v.splice(33..33, bloco);
}

/// Lê a resolução do TIFF ou, com `novo`, grava (as marcas já existem no arquivo).
fn tiff_dpi(v: &mut [u8], novo: Option<(f32, f32)>) -> Option<(f32, f32)> {
    let grande = match v.get(..4)? {
        b"II*\0" => false,
        b"MM\0*" => true,
        _ => return None,
    };
    fn n(v: &[u8], i: usize, q: usize, grande: bool) -> Option<usize> {
        let b = v.get(i..i.checked_add(q)?)?;
        let f = |a: usize, x: &u8| a << 8 | *x as usize;
        Some(if grande { b.iter().fold(0, f) } else { b.iter().rev().fold(0, f) })
    }
    let ifd = n(v, 4, 4, grande)?;
    let (mut x, mut y, mut un) = (None, None, 2);
    for k in 0..n(v, ifd, 2, grande)? {
        let e = ifd + 2 + k * 12;
        match n(v, e, 2, grande)? {
            282 => x = n(v, e + 8, 4, grande),
            283 => y = n(v, e + 8, 4, grande),
            296 => {
                if novo.is_some() && !grande {
                    v.get_mut(e + 8..e + 10)?.copy_from_slice(&2u16.to_le_bytes());
                }
                un = n(v, e + 8, 2, grande)?;
            }
            _ => {}
        }
    }
    let (x, y) = (x?, y?);
    if let Some(d) = novo {
        for (i, d) in [(x, d.0), (y, d.1)] {
            v.get_mut(i..i + 4)?.copy_from_slice(&((d * 100.).round() as u32).to_le_bytes());
            v.get_mut(i + 4..i + 8)?.copy_from_slice(&100u32.to_le_bytes());
        }
        return novo;
    }
    let r = |i: usize| Some(n(v, i, 4, grande)? as f32 / n(v, i + 4, 4, grande)?.max(1) as f32);
    let k = match un {
        2 => 1.,
        3 => 2.54,
        _ => return None,
    };
    Some((r(x)? * k, r(y)? * k))
}

/// Resolução gravada no arquivo, se houver uma que faça sentido.
pub fn le_dpi(b: &[u8]) -> Option<(f32, f32)> {
    let be = |i: usize| b.get(i..i + 4).map(|x| u32::from_be_bytes(x.try_into().unwrap()));
    let le = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()));
    let m = |v: u32| (v as f32 * 0.0254 * 100.).round() / 100.;
    let r = if b.starts_with(b"\x89PNG") {
        let mut i = 8;
        loop {
            let n = be(i)? as usize;
            match b.get(i + 4..i + 8)? {
                b"pHYs" if *b.get(i + 16)? == 1 => break (m(be(i + 8)?), m(be(i + 12)?)),
                b"IDAT" | b"IEND" => return None,
                _ => i = i.checked_add(n)?.checked_add(12)?,
            }
        }
    } else if b.starts_with(b"\xFF\xD8\xFF\xE0") && b.get(6..11)? == b"JFIF\0" {
        let u = |i: usize| Some(u16::from_be_bytes([*b.get(i)?, *b.get(i + 1)?]) as f32);
        match b.get(13)? {
            1 => (u(14)?, u(16)?),
            2 => (u(14)? * 2.54, u(16)? * 2.54),
            _ => return None,
        }
    } else if b.starts_with(b"BM") {
        (m(le(38)?), m(le(42)?))
    } else {
        tiff_dpi(&mut b.to_vec(), None)?
    };
    let ok = |d: f32| (1. ..=10_000.).contains(&d);
    // Arredonda o que é inteiro na prática (96 dpi vira 3780 px/m = 96,01).
    let a = |d: f32| if (d - d.round()).abs() < 0.03 { d.round() } else { d };
    (ok(r.0) && ok(r.1)).then_some((a(r.0), a(r.1)))
}

// ------------------------------------------------------------ projeto

const MAGICA: &[u8] = b"MKPAINT1";

#[derive(Serialize, Deserialize)]
struct Cabecalho {
    w: i32,
    h: i32,
    dpi: (f32, f32),
    fundo: Px,
    fundo_visivel: bool,
    ativa: usize,
    camadas: Vec<CamadaArq>,
}
#[derive(Serialize, Deserialize)]
struct CamadaArq {
    nome: String,
    visivel: bool,
    opacidade: u8,
    bytes: usize,
}

/// `MKPAINT1`, tamanho do cabeçalho (u32), cabeçalho em JSON e um PNG por camada.
fn grava_projeto(d: &Doc) -> Result<Vec<u8>, String> {
    let mut pngs = Vec::new();
    let mut c = Cabecalho { w: d.w, h: d.h, dpi: d.dpi, fundo: d.fundo.cor, fundo_visivel: d.fundo.visivel, ativa: d.ativa, camadas: vec![] };
    for l in &d.camadas {
        let p = codifica_img(&l.img, d.dpi, Formato::Png)?;
        c.camadas.push(CamadaArq { nome: l.nome.clone(), visivel: l.visivel, opacidade: l.opacidade, bytes: p.len() });
        pngs.push(p);
    }
    let j = serde_json::to_vec(&c).map_err(txt)?;
    let mut v = MAGICA.to_vec();
    v.extend((j.len() as u32).to_le_bytes());
    v.extend(j);
    pngs.iter().for_each(|p| v.extend(p));
    Ok(v)
}

fn le_projeto(b: &[u8]) -> Result<Doc, String> {
    let ruim = || "O projeto está danificado.".to_string();
    let n = u32::from_le_bytes(b.get(8..12).ok_or_else(ruim)?.try_into().unwrap()) as usize;
    let mut i = 12usize.checked_add(n).ok_or_else(ruim)?;
    let c: Cabecalho = serde_json::from_slice(b.get(12..i).ok_or_else(ruim)?).map_err(|_| ruim())?;
    tamanho_ok(c.w as i64, c.h as i64)?;
    if c.camadas.is_empty() || c.camadas.len() > 500 {
        return Err(ruim());
    }
    let dpi = if c.dpi.0 >= 1. && c.dpi.1 >= 1. { c.dpi } else { (96., 96.) };
    let mut d = Doc { w: c.w, h: c.h, dpi, fundo: Fundo { cor: c.fundo, visivel: c.fundo_visivel }, camadas: vec![], ativa: 0, prox_id: 1 };
    for (k, l) in c.camadas.into_iter().enumerate() {
        let fim = i.checked_add(l.bytes).ok_or_else(ruim)?;
        let (img, _) = decodifica(b.get(i..fim).ok_or_else(ruim)?)?;
        if (img.w, img.h) != (c.w, c.h) {
            return Err(ruim());
        }
        d.insere(k, img, Some(l.nome));
        d.camadas[k].visivel = l.visivel;
        d.camadas[k].opacidade = l.opacidade;
        i = fim;
    }
    d.ativa = c.ativa.min(d.camadas.len() - 1);
    Ok(d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ret;
    use crate::img::{BRANCO, NADA, PRETO};

    fn doc() -> Doc {
        let mut i = Img::nova(37, 21, BRANCO);
        i.preenche(Ret::novo(3, 4, 10, 8), [255, 0, 0, 255]);
        i.preenche(Ret::novo(15, 4, 10, 8), [0, 0, 255, 255]);
        i.preenche(Ret::novo(30, 0, 7, 21), PRETO);
        Doc::de_imagem(i, (300., 150.))
    }
    fn pasta(n: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("paint-motor-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn ida_e_volta_em_todos_os_formatos() {
        let d = doc();
        let dir = pasta("fmt");
        for f in Formato::TODOS {
            let p = f.com_extensao(&dir.join(format!("{f:?}")));
            salva(&d, &p, f).unwrap();
            let a = abre(&p).unwrap_or_else(|e| panic!("{f:?}: {e}"));
            assert_eq!(a.formato, Some(f));
            assert_eq!((a.doc.w, a.doc.h), (37, 21), "{f:?}");
            let i = a.doc.achatar();
            let perto = |x, y, c: Px| {
                let p = i.em(x, y);
                (0..4).all(|k| (p[k] as i32 - c[k] as i32).abs() <= if f == Formato::Jpeg { 45 } else { 3 })
            };
            if f != Formato::BmpMono {
                assert!(perto(7, 8, [255, 0, 0, 255]) && perto(20, 8, [0, 0, 255, 255]), "{f:?} {:?}", i.em(7, 8));
            }
            assert!(perto(33, 10, PRETO) && perto(1, 1, BRANCO), "{f:?}");
            if f != Formato::Gif {
                assert_eq!(a.doc.dpi, (300., 150.), "{f:?}");
            }
        }
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 9, "sobrou arquivo temporário");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn transparencia() {
        let mut d = Doc::de_imagem(Img { w: 2, h: 1, px: vec![[10, 20, 30, 128], NADA] }, (96., 96.));
        d.fundo.cor = [0, 255, 0, 255];
        let i = |f| decodifica(&codifica(&d, f).unwrap()).unwrap().0;
        assert_eq!(i(Formato::Png).em(0, 0), [10, 20, 30, 128]);
        assert_eq!(i(Formato::Tiff).em(1, 0)[3], 0);
        assert_eq!(i(Formato::Bmp24).em(1, 0), [0, 255, 0, 255]);
    }

    #[test]
    fn projeto_guarda_as_camadas() {
        let mut d = doc();
        d.insere(1, Img::nova(37, 21, [1, 2, 3, 77]), Some("Céu".into()));
        d.camadas[1].opacidade = 99;
        d.camadas[0].visivel = false;
        d.fundo = Fundo { cor: [9, 9, 9, 255], visivel: false };
        let b = grava_projeto(&d).unwrap();
        let v = le_projeto(&b).unwrap();
        assert_eq!((v.ativa, v.fundo, v.camadas.len()), (1, d.fundo, 2));
        assert_eq!((v.camadas[1].nome.as_str(), v.camadas[1].opacidade, v.camadas[0].visivel), ("Céu", 99, false));
        assert!(v.camadas.iter().zip(&d.camadas).all(|(a, b)| a.img == b.img));
        // qualquer corte ou lixo dá erro, nunca pane
        for n in 0..b.len().min(400) {
            assert!(le_projeto(&b[..n]).is_err());
        }
        assert!(le_projeto(&b[..b.len() - 9]).is_err());
    }

    #[test]
    fn arquivos_ruins_dao_erro() {
        assert!(decodifica(b"ola").is_err());
        assert!(decodifica(b"\x89PNG\r\n\x1a\nxxxxxxxxxxxxxxxx").is_err());
        assert!(abre(Path::new("Z:/nao/existe.png")).is_err());
        for b in [&b"\x89PNG\r\n\x1a\n\xFF\xFF\xFF\xFFabcd"[..], b"BM", b"\xFF\xD8\xFF\xE0\0\0JFIF\0", b"II*\0\xFF\xFF\xFF\xFF", b"MM\0*"] {
            assert_eq!(le_dpi(b), None);
        }
    }

    #[test]
    fn extensoes() {
        let c = |f: Formato, p: &str| f.com_extensao(Path::new(p)).to_string_lossy().into_owned();
        assert_eq!(c(Formato::Png, "a"), "a.png");
        assert_eq!(c(Formato::Png, "foto.v2"), "foto.v2.png");
        assert_eq!(c(Formato::Jpeg, "a.JPEG"), "a.JPEG");
        assert_eq!(Formato::da_extensao(Path::new("x.TIF")), Some(Formato::Tiff));
        assert_eq!(Formato::da_extensao(Path::new("x.txt")), None);
    }

    #[test]
    fn paleta_com_muitas_cores() {
        let mut i = Img::nova(256, 64, BRANCO);
        for y in 0..64 {
            for x in 0..256 {
                i.poe(x, y, [x as u8, y as u8 * 4, 255 - x as u8, 255]);
            }
        }
        assert_eq!(paleta256(&i).len(), 256);
        let v = decodifica(&bmp(&i, (96., 96.), 8)).unwrap().0;
        let erro: i64 = i.px.iter().zip(&v.px).map(|(a, b)| (0..3).map(|c| (a[c] as i64 - b[c] as i64).abs()).sum::<i64>()).sum();
        assert!(erro / (256 * 64 * 3) < 10, "erro médio {}", erro / (256 * 64 * 3));
        assert_eq!(paleta256(&Img::nova(5, 5, PRETO)).len(), 1);
    }
}
