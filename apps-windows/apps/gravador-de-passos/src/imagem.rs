//! O que se faz com as imagens: marcar o clique, tapar, recortar, diminuir e gravar. Só pontos
//! na memória; os arquivos saem sem nenhum metadado.

use crate::passo::Ret;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ExtendedColorType, ImageEncoder, Rgba, RgbaImage};

const REALCE: [u8; 3] = [230, 60, 40];
/// Largura das miniaturas da lista.
const MINI: u32 = 240;

/// Onde pôr as marcas, já em pontos da imagem.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Marca {
    pub alvo: Option<Ret>,
    pub ponto: Option<(i32, i32)>,
    /// Fim do arrasto.
    pub ate: Option<(i32, i32)>,
}

fn toda(i: &RgbaImage) -> Ret {
    Ret { x: 0, y: 0, w: i.width() as i32, h: i.height() as i32 }
}

/// Bloco cheio. Os pontos de baixo deixam de existir.
pub fn tapa(i: &mut RgbaImage, r: Ret) -> bool {
    pinta(i, r, [0, 0, 0])
}

fn pinta(i: &mut RgbaImage, r: Ret, [a, b, c]: [u8; 3]) -> bool {
    let Some(r) = r.cruza(&toda(i)) else { return false };
    for y in r.y..r.y + r.h {
        for x in r.x..r.x + r.w {
            i.put_pixel(x as u32, y as u32, Rgba([a, b, c, 255]));
        }
    }
    true
}

pub fn recorta(i: &RgbaImage, r: Ret) -> Option<RgbaImage> {
    let r = r.cruza(&toda(i))?;
    (r.w >= 8 && r.h >= 8).then(|| image::imageops::crop_imm(i, r.x as u32, r.y as u32, r.w as u32, r.h as u32).to_image())
}

fn contorno(i: &mut RgbaImage, r: Ret, grossura: i32, cor: [u8; 3]) {
    let g = grossura;
    pinta(i, Ret { h: g, ..r }, cor);
    pinta(i, Ret { y: r.y + r.h - g, h: g, ..r }, cor);
    pinta(i, Ret { w: g, ..r }, cor);
    pinta(i, Ret { x: r.x + r.w - g, w: g, ..r }, cor);
}

/// A seta do mouse, com a ponta na origem.
const SETA: [(f32, f32); 7] = [(0., 0.), (0., 17.), (4., 13.2), (6.8, 19.6), (9.6, 18.4), (6.8, 12.2), (12.2, 12.2)];

fn dentro(p: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut d = false;
    let mut j = p.len() - 1;
    for i in 0..p.len() {
        let ((xi, yi), (xj, yj)) = (p[i], p[j]);
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            d = !d;
        }
        j = i;
    }
    d
}

fn seta(i: &mut RgbaImage, px: i32, py: i32, e: f32) {
    let tam = (24. * e) as i32;
    for dy in -3..tam {
        for dx in -3..tam {
            let em = |ox: f32, oy: f32| dentro(&SETA, (dx as f32 + 0.5 + ox) / e, (dy as f32 + 0.5 + oy) / e);
            let miolo = em(0., 0.);
            let borda = !miolo && [(-1.6, 0.), (1.6, 0.), (0., -1.6), (0., 1.6)].iter().any(|(a, b)| em(a * e, b * e));
            if miolo || borda {
                pinta(i, Ret { x: px + dx, y: py + dy, w: 1, h: 1 }, if miolo { [255; 3] } else { [0; 3] });
            }
        }
    }
}

fn anel(i: &mut RgbaImage, px: i32, py: i32, raio: f32, grossura: f32, cor: [u8; 3]) {
    let n = (raio + grossura) as i32 + 1;
    for dy in -n..=n {
        for dx in -n..=n {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if (d - raio).abs() <= grossura / 2. {
                pinta(i, Ret { x: px + dx, y: py + dy, w: 1, h: 1 }, cor);
            }
        }
    }
}

/// Realça o controle clicado, o caminho do arrasto e o ponteiro.
pub fn marca(i: &mut RgbaImage, m: &Marca) {
    let e = (i.width().min(i.height()) as f32 / 900.).clamp(1., 2.5);
    let g = (3. * e) as i32;
    if let Some(r) = m.alvo.and_then(|r| r.cruza(&toda(i))) {
        // Um "alvo" do tamanho da imagem inteira não mostra nada.
        let tudo = r.w as i64 * r.h as i64 * 10 > i.width() as i64 * i.height() as i64 * 9;
        if !tudo && r.w > 2 && r.h > 2 {
            let fora = Ret { x: r.x - g, y: r.y - g, w: r.w + 2 * g, h: r.h + 2 * g };
            contorno(i, Ret { x: fora.x - 1, y: fora.y - 1, w: fora.w + 2, h: fora.h + 2 }, 1, [255; 3]);
            contorno(i, fora, g, REALCE);
        }
    }
    let Some((x, y)) = m.ponto else { return };
    if let Some((x2, y2)) = m.ate {
        let n = (x2 - x).abs().max((y2 - y).abs()).clamp(1, 20_000);
        for k in 0..=n {
            // Tracejado: o caminho não pode esconder o que está embaixo.
            if k / (6 * g) % 2 == 0 {
                let (px, py) = (x + (x2 - x) * k / n, y + (y2 - y) * k / n);
                pinta(i, Ret { x: px - g / 2, y: py - g / 2, w: g, h: g }, REALCE);
            }
        }
        anel(i, x2, y2, 9. * e, 4. * e, REALCE);
    }
    anel(i, x, y, 16. * e, 5. * e, [255; 3]);
    anel(i, x, y, 16. * e, 3. * e, REALCE);
    seta(i, x, y, e);
}

pub fn miniatura(i: &RgbaImage) -> RgbaImage {
    let w = MINI.min(i.width()).max(1);
    let h = ((i.height() as u64 * w as u64 / i.width().max(1) as u64) as u32).clamp(1, 2000);
    image::imageops::thumbnail(i, w, h)
}

pub fn png(i: &RgbaImage) -> Result<Vec<u8>, String> {
    let mut b = vec![];
    PngEncoder::new_with_quality(&mut b, CompressionType::Fast, FilterType::Adaptive)
        .write_image(i.as_raw(), i.width(), i.height(), ExtendedColorType::Rgba8)
        .map_err(|e| format!("Não deu para gravar a imagem: {e}"))?;
    Ok(b)
}

/// Para exportar: JPEG com no máximo `max` pontos de largura.
pub fn jpeg(i: &RgbaImage, max: u32) -> Result<(Vec<u8>, u32, u32), String> {
    let menor;
    let i = if i.width() > max {
        let h = (i.height() as u64 * max as u64 / i.width() as u64).max(1) as u32;
        menor = image::imageops::resize(i, max, h, image::imageops::FilterType::Triangle);
        &menor
    } else {
        i
    };
    let rgb: Vec<u8> = i.as_raw().chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    let mut b = vec![];
    JpegEncoder::new_with_quality(&mut b, 88)
        .write_image(&rgb, i.width(), i.height(), ExtendedColorType::Rgb8)
        .map_err(|e| format!("Não deu para preparar a imagem: {e}"))?;
    Ok((b, i.width(), i.height()))
}

pub fn abre(p: &std::path::Path) -> Result<RgbaImage, String> {
    let b = std::fs::read(p).map_err(|e| crate::arq::erro_disco(&e))?;
    let mut l = image::ImageReader::with_format(std::io::Cursor::new(b), image::ImageFormat::Png);
    // Muito mais do que qualquer conjunto de telas.
    let mut lim = image::Limits::default();
    lim.max_image_width = Some(40_000);
    lim.max_image_height = Some(40_000);
    lim.max_alloc = Some(1 << 30);
    l.limits(lim);
    l.decode().map(|i| i.into_rgba8()).map_err(|e| format!("A imagem está estragada: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn xadrez(w: u32, h: u32) -> RgbaImage {
        RgbaImage::from_fn(w, h, |x, y| Rgba([(x * 7) as u8, (y * 5) as u8, 200, 255]))
    }

    #[test]
    fn tapar_apaga_os_pontos_de_verdade() {
        let d = crate::teste::pasta("tapar");
        let mut i = xadrez(100, 80);
        let antes = i.clone();
        assert!(tapa(&mut i, Ret { x: 10, y: 10, w: 20, h: 20 }));
        assert!(!tapa(&mut i, Ret { x: 500, y: 0, w: 20, h: 20 }));
        assert!(tapa(&mut i, Ret { x: 90, y: 70, w: 500, h: 500 }), "passar da borda corta");
        let p = d.join("a.png");
        std::fs::write(&p, png(&i).unwrap()).unwrap();
        let l = abre(&p).unwrap();
        for (x, y, c) in l.enumerate_pixels() {
            let tapado = (10..30).contains(&x) && (10..30).contains(&y) || x >= 90 && y >= 70;
            assert_eq!(*c, if tapado { Rgba([0, 0, 0, 255]) } else { *antes.get_pixel(x, y) });
        }
    }

    #[test]
    fn recortar_e_miniatura() {
        let i = xadrez(1000, 500);
        let r = recorta(&i, Ret { x: 900, y: 400, w: 300, h: 300 }).unwrap();
        assert_eq!(r.dimensions(), (100, 100));
        assert_eq!(r.get_pixel(0, 0), i.get_pixel(900, 400));
        assert!(recorta(&i, Ret { x: 0, y: 0, w: 3, h: 300 }).is_none() && recorta(&i, Ret { x: -50, y: 0, w: 50, h: 9 }).is_none());
        assert_eq!(miniatura(&i).dimensions(), (240, 120));
        assert_eq!(miniatura(&xadrez(10, 5)).dimensions(), (10, 5));
        let (b, w, h) = jpeg(&i, 400).unwrap();
        assert_eq!((w, h), (400, 200));
        assert_eq!(pacote::pdf::medida_jpeg(&b), Some((400, 200, 3)));
        assert!(!b.windows(4).any(|p| p == b"Exif"));
    }

    #[test]
    fn marcas_aparecem_e_nao_saem_da_imagem() {
        let mut i = xadrez(300, 200);
        let limpa = i.clone();
        marca(&mut i, &Marca { alvo: Some(Ret { x: 50, y: 50, w: 60, h: 20 }), ponto: Some((80, 60)), ate: None });
        assert_eq!(i.get_pixel(48, 60).0[..3], REALCE);
        assert_eq!(i.get_pixel(100, 60), limpa.get_pixel(100, 60), "dentro do alvo continua legível");
        assert_ne!(i.get_pixel(82, 66), limpa.get_pixel(82, 66), "ponteiro");
        // Nos cantos, fora da imagem e com alvo do tamanho dela: não quebra.
        for p in [(0, 0), (299, 199), (-400, 9000)] {
            marca(&mut i, &Marca { alvo: Some(Ret { x: -10, y: -10, w: 900, h: 900 }), ponto: Some(p), ate: Some((p.1, p.0)) });
        }
        marca(&mut RgbaImage::new(1, 1), &Marca { ponto: Some((0, 0)), ..Default::default() });
    }

    #[test]
    fn imagem_estragada_e_erro() {
        let p = crate::teste::pasta("ruim").join("x.png");
        assert!(abre(&p).is_err());
        std::fs::write(&p, b"nada").unwrap();
        assert!(abre(&p).unwrap_err().contains("estragada"));
    }
}
