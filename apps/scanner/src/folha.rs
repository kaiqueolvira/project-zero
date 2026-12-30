//! A imagem de uma página: ler o BMP que o aparelho manda (dado não confiável), guardar em PNG,
//! recortar, girar e reduzir. Toda conta de tamanho é conferida; nada aqui pode derrubar o app.

use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;

/// Limite de uma página na memória. A4 a 1200 ppp em cores dá uns 430 MB.
pub const LIMITE: u64 = 500_000_000;
const LADO: u32 = 60_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Cor {
    Pb,
    Cinza,
    Cores,
}
impl Cor {
    pub fn canais(self) -> usize {
        if self == Cor::Cores { 3 } else { 1 }
    }
}

/// Linhas de cima para baixo. Cores: RGB, 3 bytes. Cinza e preto e branco: 1 byte (0 ou 255 em P&B).
#[derive(Clone, PartialEq, Debug)]
pub struct Folha {
    pub w: u32,
    pub h: u32,
    pub cor: Cor,
    pub px: Vec<u8>,
}

/// Retângulo em pontos da imagem original.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Ret {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// Quantos bytes a página ocupa, se couber no limite.
pub fn cabe(w: u32, h: u32, canais: usize) -> Result<usize, String> {
    if w == 0 || h == 0 {
        return Err("A imagem veio vazia.".into());
    }
    let n = (w as u64).checked_mul(h as u64).and_then(|n| n.checked_mul(canais as u64));
    match n {
        Some(n) if n <= LIMITE && w <= LADO && h <= LADO => Ok(n as usize),
        _ => Err(format!("A imagem é grande demais ({w} × {h} pontos). Use uma resolução menor.")),
    }
}

fn memoria(n: usize) -> Result<Vec<u8>, String> {
    let mut v = Vec::new();
    v.try_reserve_exact(n).map_err(|_| "Falta memória para esta página. Feche outros programas ou use uma resolução menor.".to_string())?;
    Ok(v)
}

impl Folha {
    fn nova(w: u32, h: u32, cor: Cor) -> Result<Folha, String> {
        let n = cabe(w, h, cor.canais())?;
        let mut px = memoria(n)?;
        px.resize(n, 255);
        Ok(Folha { w, h, cor, px })
    }
    fn linha(&self) -> usize {
        self.w as usize * self.cor.canais()
    }

    /// Recorta e gira num passo só: o caminho da página original para a página como a pessoa vê.
    pub fn arruma(&self, recorte: Option<Ret>, giro: u8) -> Result<Folha, String> {
        let r = recorte.map_or(Ret { x: 0, y: 0, w: self.w, h: self.h }, |r| limita(r, self.w, self.h));
        let (w, h) = if giro % 2 == 1 { (r.h, r.w) } else { (r.w, r.h) };
        let c = self.cor.canais();
        let l = self.linha();
        let mut px = memoria(cabe(w, h, c)?)?;
        if giro % 4 == 0 {
            for y in r.y as usize..(r.y + r.h) as usize {
                let i = y * l + r.x as usize * c;
                px.extend_from_slice(&self.px[i..i + r.w as usize * c]);
            }
        } else {
            for y in 0..h {
                for x in 0..w {
                    // De onde vem o ponto (x, y) da página girada.
                    let (ox, oy) = match giro % 4 {
                        1 => (y, r.h - 1 - x),
                        2 => (r.w - 1 - x, r.h - 1 - y),
                        _ => (r.w - 1 - y, x),
                    };
                    let i = (r.y + oy) as usize * l + (r.x + ox) as usize * c;
                    px.extend_from_slice(&self.px[i..i + c]);
                }
            }
        }
        Ok(Folha { w, h, cor: self.cor, px })
    }

    /// Cópia com o lado maior até `lado`, fazendo a média dos pontos (o preto e branco vira cinza).
    pub fn reduz(&self, lado: u32) -> Folha {
        let maior = self.w.max(self.h);
        if maior <= lado.max(1) {
            return self.clone();
        }
        let conta = |v: u32| ((v as u64 * lado as u64 / maior as u64) as u32).max(1);
        let (w, h, c) = (conta(self.w), conta(self.h), self.cor.canais());
        let l = self.linha();
        let mut px = Vec::with_capacity(w as usize * h as usize * c);
        let faixa = |i: u32, n: u32, total: u32| {
            let a = (i as u64 * total as u64 / n as u64) as usize;
            let b = ((i as u64 + 1) * total as u64 / n as u64) as usize;
            // Em reduções fortes olha no máximo 8 pontos por lado: rápido e sem serrilhado.
            (a, b.max(a + 1), ((b.max(a + 1) - a) / 8).max(1))
        };
        for y in 0..h {
            let (y0, y1, py) = faixa(y, h, self.h);
            for x in 0..w {
                let (x0, x1, pxs) = faixa(x, w, self.w);
                let (mut s, mut n) = ([0u32; 3], 0u32);
                for yy in (y0..y1).step_by(py) {
                    for xx in (x0..x1).step_by(pxs) {
                        let i = yy * l + xx * c;
                        for (k, v) in s.iter_mut().enumerate().take(c) {
                            *v += self.px[i + k] as u32;
                        }
                        n += 1;
                    }
                }
                px.extend(s[..c].iter().map(|v| (v / n) as u8));
            }
        }
        Folha { w, h, cor: if self.cor == Cor::Pb { Cor::Cinza } else { self.cor }, px }
    }

    /// Para mostrar na tela.
    pub fn tela(&self) -> slint::SharedPixelBuffer<slint::Rgb8Pixel> {
        let mut b = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(self.w, self.h);
        let s = b.make_mut_bytes();
        match self.cor {
            Cor::Cores => s.copy_from_slice(&self.px),
            _ => s.as_chunks_mut::<3>().0.iter_mut().zip(&self.px).for_each(|(d, v)| *d = [*v; 3]),
        }
        b
    }

    /// 1 bit por ponto (1 = branco), cada linha completa até o byte.
    pub fn bits(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity((self.w as usize).div_ceil(8) * self.h as usize);
        for l in self.px.chunks_exact(self.linha()) {
            for g in l.chunks(8) {
                v.push(g.iter().enumerate().fold(0u8, |b, (i, p)| b | ((*p >= 128) as u8) << (7 - i)));
            }
        }
        v
    }

    pub fn png(&self) -> Result<Vec<u8>, String> {
        use image::ImageEncoder;
        use image::codecs::png::{CompressionType, FilterType, PngEncoder};
        let cor = if self.cor == Cor::Cores { image::ExtendedColorType::Rgb8 } else { image::ExtendedColorType::L8 };
        let mut v = vec![];
        PngEncoder::new_with_quality(&mut v, CompressionType::Fast, FilterType::Adaptive)
            .write_image(&self.px, self.w, self.h, cor)
            .map_err(|e| format!("Não deu para montar o PNG: {e}"))?;
        Ok(v)
    }

    /// Lê uma página guardada pelo próprio app. O arquivo pode ter sido mexido: mesmos limites.
    pub fn le_png(p: &Path, cor: Cor) -> Result<Folha, String> {
        use image::ImageDecoder;
        let f = std::fs::File::open(p).map_err(|e| crate::arq::erro_disco(&e))?;
        let ruim = |e: image::ImageError| format!("A página guardada está estragada: {e}");
        let d = image::codecs::png::PngDecoder::new(BufReader::new(f)).map_err(ruim)?;
        let (w, h) = d.dimensions();
        let canais = match d.color_type() {
            image::ColorType::Rgb8 => 3,
            image::ColorType::L8 => 1,
            _ => return Err("A página guardada tem um formato inesperado.".into()),
        };
        let n = cabe(w, h, canais)?;
        let cor = match (canais, cor) {
            (3, _) => Cor::Cores,
            (_, Cor::Pb) => Cor::Pb,
            _ => Cor::Cinza,
        };
        let mut px = memoria(n)?;
        px.resize(n, 0);
        d.read_image(&mut px).map_err(ruim)?;
        Ok(Folha { w, h, cor, px })
    }
}

/// O retângulo dentro da imagem, com pelo menos 1 ponto.
pub fn limita(r: Ret, w: u32, h: u32) -> Ret {
    let (x, y) = (r.x.min(w.saturating_sub(1)), r.y.min(h.saturating_sub(1)));
    Ret { x, y, w: r.w.clamp(1, (w - x).max(1)), h: r.h.clamp(1, (h - y).max(1)) }
}

/// Um recorte feito na página como ela aparece (frações, já recortada e girada) em pontos da original.
pub fn recorte_na_original([x0, y0, x1, y1]: [f32; 4], atual: Option<Ret>, giro: u8, (w, h): (u32, u32)) -> Ret {
    let f = |v: f32| if v.is_finite() { v.clamp(0., 1.) as f64 } else { 0. };
    let (x0, y0, x1, y1) = (f(x0.min(x1)), f(y0.min(y1)), f(x0.max(x1)), f(y0.max(y1)));
    let (x0, y0, x1, y1) = match giro % 4 {
        0 => (x0, y0, x1, y1),
        1 => (y0, 1. - x1, y1, 1. - x0),
        2 => (1. - x1, 1. - y1, 1. - x0, 1. - y0),
        _ => (1. - y1, x0, 1. - y0, x1),
    };
    let r = atual.map_or(Ret { x: 0, y: 0, w, h }, |r| limita(r, w, h));
    let (ax, bx) = ((x0 * r.w as f64).round() as u32, (x1 * r.w as f64).round() as u32);
    let (ay, by) = ((y0 * r.h as f64).round() as u32, (y1 * r.h as f64).round() as u32);
    limita(Ret { x: r.x + ax, y: r.y + ay, w: bx - ax, h: by - ay }, w, h)
}

// ------------------------------------------------------------ BMP

/// Página lida do aparelho e a resolução escrita nela, se houver.
pub fn le_bmp(p: &Path) -> Result<(Folha, Option<(f32, f32)>), String> {
    let f = std::fs::File::open(p).map_err(|e| crate::arq::erro_disco(&e))?;
    let n = f.metadata().map_err(|e| crate::arq::erro_disco(&e))?.len();
    bmp(BufReader::with_capacity(1 << 16, f), n)
}

pub fn bmp<R: Read + Seek>(mut f: R, tamanho: u64) -> Result<(Folha, Option<(f32, f32)>), String> {
    let curto = |_| "O aparelho mandou uma imagem incompleta.".to_string();
    const RUIM: &str = "O aparelho mandou uma imagem que não dá para ler";
    let mut cab = [0u8; 54];
    f.read_exact(&mut cab).map_err(curto)?;
    let u16_ = |i: usize| u16::from_le_bytes([cab[i], cab[i + 1]]);
    let u32_ = |i: usize| u32::from_le_bytes([cab[i], cab[i + 1], cab[i + 2], cab[i + 3]]);
    let i32_ = |i: usize| u32_(i) as i32;
    if &cab[..2] != b"BM" {
        return Err(format!("{RUIM} (não é BMP)."));
    }
    let tam_cab = u32_(14);
    let (w, h) = (i32_(18), i32_(22));
    let (bits, aperto) = (u16_(28), u32_(30));
    if !(40..=1024).contains(&tam_cab) || !matches!(bits, 1 | 4 | 8 | 24 | 32) || aperto != 0 {
        return Err(format!("{RUIM} ({bits} bits, tipo {aperto})."));
    }
    if w <= 0 || h == i32::MIN {
        return Err(format!("{RUIM} (medidas {w} × {h})."));
    }
    let w = w as u32;
    // Largura até LADO: a linha tem no máximo 240 mil bytes.
    cabe(w, 1, 4)?;
    let passo = ((w as u64 * bits as u64).div_ceil(32) * 4) as usize;

    // Paleta: 4 bytes por cor (B, G, R, 0).
    let mut paleta: Vec<[u8; 3]> = vec![];
    let mut depois = 14 + tam_cab as u64;
    if bits <= 8 {
        let max = 1usize << bits;
        let n = match u32_(46) {
            0 => max,
            n => (n as usize).min(max),
        };
        f.seek(SeekFrom::Start(14 + tam_cab as u64)).map_err(curto)?;
        let mut b = vec![0u8; n * 4];
        f.read_exact(&mut b).map_err(curto)?;
        depois += b.len() as u64;
        paleta = b.chunks_exact(4).map(|c| [c[2], c[1], c[0]]).collect();
        // Um índice além da paleta vira branco em vez de estourar.
        paleta.resize(max, [255; 3]);
    }
    let inicio = match u32_(10) as u64 {
        0 => depois,
        o if o >= 54 => o,
        _ => return Err(format!("{RUIM} (começo dos dados).")),
    };
    let sobra = tamanho.saturating_sub(inicio);
    // Alimentadores que não sabem o comprimento da folha mandam altura 0: vale o que chegou.
    let altura = match h {
        0 => u32::try_from(sobra / passo as u64).unwrap_or(u32::MAX),
        h => h.unsigned_abs(),
    };
    let de_baixo = h > 0;
    let cinza = paleta.iter().all(|c| c[0] == c[1] && c[1] == c[2]);
    let cor = match bits {
        1 if cinza && paleta.iter().all(|c| c[0] == 0 || c[0] == 255) => Cor::Pb,
        1 | 4 | 8 if cinza => Cor::Cinza,
        _ => Cor::Cores,
    };
    cabe(w, altura, cor.canais())?;
    if sobra < passo as u64 * altura as u64 {
        return Err("O aparelho mandou uma imagem incompleta.".into());
    }
    let mut folha = Folha::nova(w, altura, cor)?;
    f.seek(SeekFrom::Start(inicio)).map_err(curto)?;
    let l = folha.linha();
    let mut b = vec![0u8; passo];
    for k in 0..altura as usize {
        f.read_exact(&mut b).map_err(curto)?;
        let y = if de_baixo { altura as usize - 1 - k } else { k };
        let d = &mut folha.px[y * l..(y + 1) * l];
        let indice = |x: usize| -> [u8; 3] {
            let i = match bits {
                1 => b[x / 8] >> (7 - x % 8) & 1,
                4 => b[x / 2] >> (4 - x % 2 * 4) & 15,
                _ => b[x],
            };
            paleta[i as usize]
        };
        match (bits, cor) {
            (24 | 32, _) => {
                let n = bits as usize / 8;
                d.as_chunks_mut::<3>().0.iter_mut().zip(b.chunks_exact(n)).for_each(|(d, s)| *d = [s[2], s[1], s[0]]);
            }
            (_, Cor::Cores) => d.as_chunks_mut::<3>().0.iter_mut().enumerate().for_each(|(x, d)| *d = indice(x)),
            _ => d.iter_mut().enumerate().for_each(|(x, d)| *d = indice(x)[0]),
        }
    }
    let ppp = |v: i32| v as f32 * 0.0254;
    let dpi = (ppp(i32_(38)), ppp(i32_(42)));
    let bom = |v: f32| (20. ..=20_000.).contains(&v);
    Ok((folha, (bom(dpi.0) && bom(dpi.1)).then_some(dpi)))
}

/// Monta um BMP. Só o aparelho de mentira e os testes usam.
pub fn faz_bmp(f: &Folha, dpi: u32, de_cima: bool) -> Vec<u8> {
    let bits: u16 = match f.cor {
        Cor::Pb => 1,
        Cor::Cinza => 8,
        Cor::Cores => 24,
    };
    let cores = if bits <= 8 { 1usize << bits } else { 0 };
    let passo = (f.w as usize * bits as usize).div_ceil(32) * 4;
    let inicio = 54 + cores * 4;
    let mut v = Vec::with_capacity(inicio + passo * f.h as usize);
    v.extend(b"BM");
    v.extend(((inicio + passo * f.h as usize) as u32).to_le_bytes());
    v.extend([0; 4]);
    v.extend((inicio as u32).to_le_bytes());
    v.extend(40u32.to_le_bytes());
    v.extend((f.w as i32).to_le_bytes());
    v.extend((if de_cima { -(f.h as i32) } else { f.h as i32 }).to_le_bytes());
    v.extend(1u16.to_le_bytes());
    v.extend(bits.to_le_bytes());
    v.extend([0; 8]);
    let ppm = (dpi as f32 / 0.0254).round() as i32;
    v.extend(ppm.to_le_bytes());
    v.extend(ppm.to_le_bytes());
    v.extend([0; 8]);
    for i in 0..cores {
        let c = (i * 255 / (cores - 1)) as u8;
        v.extend([c, c, c, 0]);
    }
    let bits1 = if bits == 1 { f.bits() } else { vec![] };
    for k in 0..f.h as usize {
        let y = if de_cima { k } else { f.h as usize - 1 - k };
        let antes = v.len();
        if bits == 1 {
            let n = (f.w as usize).div_ceil(8);
            v.extend(&bits1[y * n..(y + 1) * n]);
        } else {
            let l = f.linha();
            let s = &f.px[y * l..(y + 1) * l];
            if bits == 24 { s.chunks_exact(3).for_each(|p| v.extend([p[2], p[1], p[0]])) } else { v.extend(s) }
        }
        v.resize(antes + passo, 0);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::teste::folha;
    use std::io::Cursor;

    fn le(b: &[u8]) -> Result<(Folha, Option<(f32, f32)>), String> {
        bmp(Cursor::new(b), b.len() as u64)
    }

    #[test]
    fn bmp_de_todo_tipo() {
        for cor in [Cor::Pb, Cor::Cinza, Cor::Cores] {
            for w in [1, 7, 8, 9, 33] {
                for de_cima in [false, true] {
                    let f = folha(w, 5, cor);
                    let (g, dpi) = le(&faz_bmp(&f, 300, de_cima)).unwrap();
                    assert_eq!(g, f, "{cor:?} {w} {de_cima}");
                    assert!((dpi.unwrap().0 - 300.).abs() < 0.1);
                }
            }
        }
    }

    #[test]
    fn bmp_com_defeito_nao_derruba() {
        let f = folha(20, 10, Cor::Cores);
        let bom = faz_bmp(&f, 200, false);
        // cortado em qualquer lugar: erro, nunca pânico
        for n in 0..bom.len() {
            assert!(le(&bom[..n]).is_err(), "{n}");
        }
        let troca = |i: usize, v: &[u8]| {
            let mut b = bom.clone();
            b[i..i + v.len()].copy_from_slice(v);
            b
        };
        for (i, v) in [
            (0, &b"XX"[..]),
            (10, &5u32.to_le_bytes()),
            (10, &u32::MAX.to_le_bytes()),
            (14, &12u32.to_le_bytes()),
            (14, &u32::MAX.to_le_bytes()),
            (18, &0i32.to_le_bytes()),
            (18, &(-5i32).to_le_bytes()),
            (18, &i32::MAX.to_le_bytes()),
            (22, &i32::MAX.to_le_bytes()),
            (22, &i32::MIN.to_le_bytes()),
            (22, &50_000i32.to_le_bytes()),
            (28, &16u16.to_le_bytes()),
            (30, &1u32.to_le_bytes()),
        ] {
            assert!(le(&troca(i, v)).is_err(), "posição {i}: {v:?}");
        }
        // altura 0 = o alimentador não sabia o comprimento
        let (g, _) = le(&troca(22, &0i32.to_le_bytes())).unwrap();
        assert_eq!((g.w, g.h), (20, 10));
        // resolução absurda é ignorada; começo dos dados 0 é calculado
        assert_eq!(le(&troca(38, &[0; 8])).unwrap().1, None);
        assert_eq!(le(&troca(10, &[0; 4])).unwrap().0, f);
        // paleta menor que os índices
        let mut b = faz_bmp(&folha(9, 3, Cor::Cinza), 100, false);
        b[46..50].copy_from_slice(&2u32.to_le_bytes());
        assert!(le(&b).is_ok());
        // qualquer byte do cabeçalho trocado: sem pânico
        for i in 0..54 {
            for v in [0, 1, 127, 128, 255] {
                let _ = le(&troca(i, &[v]));
            }
        }
    }

    #[test]
    fn girar_e_recortar() {
        let f = folha(4, 3, Cor::Cores);
        let g = f.arruma(None, 1).unwrap();
        assert_eq!((g.w, g.h), (3, 4));
        // o canto de baixo à esquerda sobe para o canto de cima à esquerda
        assert_eq!(g.px[..3], f.px[2 * 12..2 * 12 + 3]);
        let mut v = f.clone();
        for _ in 0..4 {
            v = v.arruma(None, 1).unwrap();
        }
        assert_eq!(v, f);
        assert_eq!(f.arruma(None, 3).unwrap().arruma(None, 1).unwrap(), f);
        assert_eq!(f.arruma(None, 2).unwrap(), f.arruma(None, 1).unwrap().arruma(None, 1).unwrap());
        // recortar a página girada dá o mesmo que recortar a original no lugar certo
        let f = folha(40, 30, Cor::Cinza);
        for giro in 0..4 {
            let vista = f.arruma(None, giro).unwrap();
            let r = recorte_na_original([0.25, 0.5, 0.75, 1.], None, giro, (40, 30));
            let a = f.arruma(Some(r), giro).unwrap();
            let (x, y) = ((vista.w as f32 * 0.25).round() as u32, (vista.h as f32 * 0.5).round() as u32);
            assert!((a.w as i32 - vista.w as i32 / 2).abs() <= 1 && a.h == vista.h / 2);
            // o giro inverte o arredondamento do meio ponto: compara aceitando 1 ponto
            let b = |dx: u32| vista.px[(y * vista.w + x + dx) as usize];
            assert!(a.px[0] == b(0) || (x > 0 && a.px[0] == vista.px[(y * vista.w + x - 1) as usize]) || a.px[0] == b(1), "giro {giro}");
            // recortar de novo soma os dois recortes
            let r2 = recorte_na_original([0., 0., 1., 1.], Some(r), giro, (40, 30));
            assert_eq!(r2, r);
        }
        let r = recorte_na_original([f32::NAN, 2., -1., 0.5], None, 0, (10, 10));
        assert!(r.w >= 1 && r.h >= 1 && r.x + r.w <= 10 && r.y + r.h <= 10);
        assert_eq!(limita(Ret { x: 99, y: 99, w: 0, h: u32::MAX }, 10, 10), Ret { x: 9, y: 9, w: 1, h: 1 });
    }

    #[test]
    fn png_vai_e_volta() {
        let d = crate::teste::pasta("png");
        for cor in [Cor::Pb, Cor::Cinza, Cor::Cores] {
            let f = folha(31, 17, cor);
            let p = d.join("a.png");
            std::fs::write(&p, f.png().unwrap()).unwrap();
            assert_eq!(Folha::le_png(&p, cor).unwrap(), f);
        }
        std::fs::write(d.join("b.png"), b"nada").unwrap();
        assert!(Folha::le_png(&d.join("b.png"), Cor::Cores).is_err());
    }

    #[test]
    fn reduzir_e_bits() {
        let f = folha(400, 200, Cor::Pb).reduz(100);
        assert_eq!((f.w, f.h, f.cor), (100, 50, Cor::Cinza));
        let b = Folha { w: 9, h: 1, cor: Cor::Pb, px: vec![255, 0, 255, 0, 255, 0, 255, 0, 255] };
        assert_eq!(b.bits(), [0xAA, 0x80]);
        assert!(cabe(u32::MAX, u32::MAX, 3).is_err() && cabe(0, 1, 1).is_err());
    }
}
