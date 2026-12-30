//! Quadro da câmera em memória (BGRX, linhas contíguas) e as operações comuns sobre ele:
//! enquadrar (proporção, zoom digital, estabilização), reduzir, converter para cinza e JPEG.

use std::path::Path;

/// Imagem BGRX de cima para baixo, sem espaço entre as linhas.
#[derive(Clone, Default, PartialEq)]
pub struct Quadro {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

impl std::fmt::Debug for Quadro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Quadro({}x{})", self.w, self.h)
    }
}

/// Imagem em tons de cinza (uma amostra por ponto, linhas contíguas).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gray {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

impl Quadro {
    pub fn novo(w: usize, h: usize) -> Self {
        Quadro { w, h, px: vec![0; w * h * 4] }
    }

    /// Ajusta o tamanho reaproveitando a memória.
    pub fn redimensionar(&mut self, w: usize, h: usize) {
        self.w = w;
        self.h = h;
        self.px.resize(w * h * 4, 0);
    }

    #[inline]
    pub fn cor(&self, x: usize, y: usize) -> [u8; 3] {
        let i = (y * self.w + x) * 4;
        [self.px[i], self.px[i + 1], self.px[i + 2]]
    }

    #[inline]
    pub fn por(&mut self, x: usize, y: usize, bgr: [u8; 3]) {
        let i = (y * self.w + x) * 4;
        self.px[i..i + 3].copy_from_slice(&bgr);
    }

    #[inline]
    fn u32_em(&self, i: usize) -> u32 {
        let b = &self.px[i * 4..i * 4 + 4];
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    }

    pub fn rgb(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(self.w * self.h * 3);
        for p in self.px.as_chunks::<4>().0 {
            v.extend_from_slice(&[p[2], p[1], p[0]]);
        }
        v
    }

    pub fn de_rgb(w: usize, h: usize, rgb: &[u8]) -> Self {
        let mut px = Vec::with_capacity(w * h * 4);
        for p in rgb.as_chunks::<3>().0 {
            px.extend_from_slice(&[p[2], p[1], p[0], 255]);
        }
        px.resize(w * h * 4, 0);
        Quadro { w, h, px }
    }

    /// Reduz para tons de cinza com no máximo `max_w` de largura, tirando a média de cada
    /// célula (até 4 × 4 amostras): sem isso as linhas finas somem ou piscam.
    pub fn cinza(&self, max_w: usize) -> Gray {
        let gw = self.w.min(max_w).max(1);
        let gh = (self.h * gw / self.w.max(1)).max(1);
        let mut data = vec![0u8; gw * gh];
        if self.w == 0 || self.h == 0 {
            return Gray { width: gw, height: gh, data };
        }
        let passos = |a: usize, b: usize| {
            let n = (b - a).clamp(1, 4);
            (0..n).map(move |k| a + (b - a).max(1) * k / n)
        };
        let colunas: Vec<Vec<usize>> = (0..gw)
            .map(|gx| passos(gx * self.w / gw, ((gx + 1) * self.w / gw).max(gx * self.w / gw + 1)).collect())
            .collect();
        for gy in 0..gh {
            let linhas: Vec<usize> =
                passos(gy * self.h / gh, ((gy + 1) * self.h / gh).max(gy * self.h / gh + 1)).collect();
            for (gx, cols) in colunas.iter().enumerate() {
                let mut soma = 0u32;
                for y in &linhas {
                    for x in cols {
                        let i = (y * self.w + x) * 4;
                        soma += self.px[i] as u32 * 29 + self.px[i + 1] as u32 * 150 + self.px[i + 2] as u32 * 77;
                    }
                }
                data[gy * gw + gx] = (soma / (linhas.len() * cols.len()) as u32 >> 8) as u8;
            }
        }
        Gray { width: gw, height: gh, data }
    }

    /// Cópia reduzida para caber em `max_w` × `max_h` (nunca aumenta).
    pub fn reduzido(&self, max_w: usize, max_h: usize) -> Quadro {
        let e = (max_w as f32 / self.w.max(1) as f32).min(max_h as f32 / self.h.max(1) as f32);
        if e >= 1.0 {
            return self.clone();
        }
        let mut atual = std::borrow::Cow::Borrowed(self);
        let (w, h) = (((self.w as f32 * e) as usize).max(1), ((self.h as f32 * e) as usize).max(1));
        // Metades por média antes do ajuste fino, para não serrilhar.
        while atual.w >= w * 2 && atual.h >= h * 2 {
            atual = std::borrow::Cow::Owned(atual.metade());
        }
        let mut out = Quadro::novo(w, h);
        recortar(&atual, &Recorte { x: 0.0, y: 0.0, w: atual.w as f32, h: atual.h as f32 }, &mut out);
        out
    }

    fn metade(&self) -> Quadro {
        let (w, h) = (self.w / 2, self.h / 2);
        let mut out = Quadro::novo(w, h);
        for y in 0..h {
            let (a, b) = (y * 2 * self.w * 4, (y * 2 + 1) * self.w * 4);
            for x in 0..w {
                for c in 0..4 {
                    let i = x * 8 + c;
                    let s = self.px[a + i] as u16
                        + self.px[a + i + 4] as u16
                        + self.px[b + i] as u16
                        + self.px[b + i + 4] as u16;
                    out.px[(y * w + x) * 4 + c] = (s / 4) as u8;
                }
            }
        }
        out
    }

    /// Gira 90° no sentido horário.
    pub fn girado(&self) -> Quadro {
        let mut out = Quadro::novo(self.h, self.w);
        for y in 0..self.h {
            for x in 0..self.w {
                out.por(self.h - 1 - y, x, self.cor(x, y));
            }
        }
        out
    }

    /// JPEG em memória.
    pub fn jpeg(&self, qualidade: u8) -> Result<Vec<u8>, String> {
        let mut v = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut v, qualidade)
            .encode(&self.rgb(), self.w as u32, self.h as u32, image::ExtendedColorType::Rgb8)
            .map_err(|e| e.to_string())?;
        Ok(v)
    }
}

/// Grava o arquivo inteiro de uma vez: escreve num temporário ao lado e troca o nome.
pub fn gravar_arquivo(destino: &Path, dados: &[u8]) -> Result<(), String> {
    if let Some(dir) = destino.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("a pasta não pôde ser criada ({e})"))?;
    }
    let mut nome = destino.file_name().unwrap_or_default().to_os_string();
    nome.push(".parte");
    let tmp = destino.with_file_name(nome);
    let r = std::fs::write(&tmp, dados).and_then(|_| std::fs::rename(&tmp, destino));
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r.map_err(|e| e.to_string())
}

/// Pedaço (em pontos, com fração) do quadro original que vai para a saída.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recorte {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Calcula o recorte e o tamanho da saída.
/// - `proporcao`: `None` = a do sensor;
/// - `zoom`: 1 ou mais (digital);
/// - `margem`: fração reservada em cada lado para a estabilização;
/// - `desvio`: quanto a janela anda, em pontos do quadro, para compensar o tremor.
pub fn enquadrar(
    w: usize,
    h: usize,
    proporcao: Option<(u32, u32)>,
    zoom: f32,
    margem: f32,
    desvio: (f32, f32),
) -> (Recorte, usize, usize) {
    let (fw, fh) = (w as f32, h as f32);
    let (mut cw, mut ch) = (fw, fh);
    if let Some((a, b)) = proporcao {
        let r = a as f32 / b.max(1) as f32;
        if fw / fh > r { cw = fh * r } else { ch = fw / r }
    }
    // Tamanho par: serve também para o codificador de vídeo.
    let (sw, sh) = (((cw / 2.0).round() as usize * 2).clamp(2, w.max(2)), ((ch / 2.0).round() as usize * 2).clamp(2, h.max(2)));
    let (sw, sh) = if proporcao.is_none() { (w, h) } else { (sw, sh) };
    let e = (1.0 - 2.0 * margem) / zoom.max(1.0);
    let (rw, rh) = (sw as f32 * e, sh as f32 * e);
    let x = ((fw - rw) / 2.0 + desvio.0).clamp(0.0, (fw - rw).max(0.0));
    let y = ((fh - rh) / 2.0 + desvio.1).clamp(0.0, (fh - rh).max(0.0));
    (Recorte { x, y, w: rw, h: rh }, sw, sh)
}

#[inline]
fn mistura(a: u32, b: u32, t: u32) -> u32 {
    // Dois canais por vez, peso de 0 a 256.
    let rb = ((a & 0x00ff_00ff) * (256 - t) + (b & 0x00ff_00ff) * t) >> 8 & 0x00ff_00ff;
    let ga = ((a >> 8 & 0x00ff_00ff) * (256 - t) + (b >> 8 & 0x00ff_00ff) * t) & 0xff00_ff00;
    rb | ga
}

/// Copia `r` de `src` para `out` (que já tem o tamanho certo), com interpolação bilinear.
pub fn recortar(src: &Quadro, r: &Recorte, out: &mut Quadro) {
    if src.w == 0 || src.h == 0 || out.w == 0 || out.h == 0 {
        return;
    }
    let (ex, ey) = (r.w / out.w as f32, r.h / out.h as f32);
    // Mesmo tamanho e sem fração: cópia direta.
    if (ex - 1.0).abs() < 1e-4 && (ey - 1.0).abs() < 1e-4 && r.x.fract() < 1e-3 && r.y.fract() < 1e-3 {
        let (x0, y0) = (r.x as usize, r.y as usize);
        if x0 + out.w <= src.w && y0 + out.h <= src.h {
            for y in 0..out.h {
                let i = ((y0 + y) * src.w + x0) * 4;
                out.px[y * out.w * 4..(y + 1) * out.w * 4].copy_from_slice(&src.px[i..i + out.w * 4]);
            }
            return;
        }
    }
    let eixo = |n: usize, o: f32, e: f32, max: usize| -> Vec<(usize, usize, u32)> {
        (0..n)
            .map(|i| {
                let p = (o + (i as f32 + 0.5) * e - 0.5).clamp(0.0, (max - 1) as f32);
                let a = p as usize;
                (a, (a + 1).min(max - 1), ((p - a as f32) * 256.0) as u32)
            })
            .collect()
    };
    let xs = eixo(out.w, r.x, ex, src.w);
    let ys = eixo(out.h, r.y, ey, src.h);
    let ow = out.w;
    for (linha, (ya, yb, ty)) in out.px.chunks_exact_mut(ow * 4).zip(&ys) {
        let (la, lb) = (ya * src.w, yb * src.w);
        for (p, (xa, xb, tx)) in linha.as_chunks_mut::<4>().0.iter_mut().zip(&xs) {
            let cima = mistura(src.u32_em(la + xa), src.u32_em(la + xb), *tx);
            let baixo = mistura(src.u32_em(lb + xa), src.u32_em(lb + xb), *tx);
            *p = mistura(cima, baixo, *ty).to_le_bytes();
        }
    }
}

#[cfg(test)]
pub mod testes {
    use super::*;

    /// Textura sem repetição, para testar alinhamento e recorte.
    pub fn textura(w: usize, h: usize) -> Quadro {
        let mut q = Quadro::novo(w, h);
        let mut s = 0x1234_5678u32;
        let (cw, ch) = (w / 8 + 2, h / 8 + 2);
        let ruido: Vec<[u8; 3]> = (0..cw * ch)
            .map(|_| {
                s ^= s << 13;
                s ^= s >> 17;
                s ^= s << 5;
                [(s >> 8) as u8, (s >> 16) as u8, (s >> 24) as u8]
            })
            .collect();
        for y in 0..h {
            for x in 0..w {
                // Manchas suaves de 8 pontos.
                let (gx, gy, fx, fy) = (x / 8, y / 8, (x % 8) as u32, (y % 8) as u32);
                let m = |c: usize| {
                    let v = |a: usize, b: usize| ruido[b * cw + a][c] as u32;
                    let a = v(gx, gy) * (8 - fx) + v(gx + 1, gy) * fx;
                    let b = v(gx, gy + 1) * (8 - fx) + v(gx + 1, gy + 1) * fx;
                    ((a * (8 - fy) + b * fy) / 64) as u8
                };
                q.por(x, y, [m(0), m(1), m(2)]);
            }
        }
        q
    }

    #[test]
    fn enquadra_por_proporcao_e_zoom() {
        let (r, w, h) = enquadrar(1920, 1080, None, 1.0, 0.0, (0.0, 0.0));
        assert_eq!((w, h, r), (1920, 1080, Recorte { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0 }));
        let (r, w, h) = enquadrar(1920, 1080, Some((1, 1)), 1.0, 0.0, (0.0, 0.0));
        assert_eq!((w, h, r.x, r.w), (1080, 1080, 420.0, 1080.0));
        let (_, w, h) = enquadrar(1920, 1080, Some((4, 3)), 1.0, 0.0, (0.0, 0.0));
        assert_eq!((w, h), (1440, 1080));
        // Zoom de 2x: mesma saída, metade do campo, no centro.
        let (r, w, h) = enquadrar(1920, 1080, None, 2.0, 0.0, (0.0, 0.0));
        assert_eq!((w, h, r), (1920, 1080, Recorte { x: 480.0, y: 270.0, w: 960.0, h: 540.0 }));
        // O desvio nunca sai do quadro.
        let (r, ..) = enquadrar(1920, 1080, None, 1.0, 0.05, (500.0, -500.0));
        assert!((r.x - 192.0).abs() < 0.01 && r.y == 0.0);
    }

    #[test]
    fn recorte_inteiro_e_copia_e_zoom_interpola() {
        let q = textura(64, 48);
        let mut o = Quadro::novo(32, 24);
        recortar(&q, &Recorte { x: 10.0, y: 5.0, w: 32.0, h: 24.0 }, &mut o);
        assert_eq!(o.cor(0, 0), q.cor(10, 5));
        assert_eq!(o.cor(31, 23), q.cor(41, 28));
        let mut g = Quadro::novo(64, 48);
        recortar(&q, &Recorte { x: 16.0, y: 12.0, w: 32.0, h: 24.0 }, &mut g);
        // Cada ponto da origem vira 2 × 2: o centro bate com a origem.
        let (a, b) = (g.cor(32, 24), q.cor(32, 24));
        for c in 0..3 {
            assert!((a[c] as i32 - b[c] as i32).abs() < 40, "{a:?} {b:?}");
        }
    }

    #[test]
    fn grava_por_troca_e_nao_deixa_resto() {
        let dir = std::env::temp_dir().join(format!("camera-quadro-{}", std::process::id()));
        let p = dir.join("sub").join("a.jpg");
        let j = textura(40, 30).jpeg(92).unwrap();
        gravar_arquivo(&p, &j).unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), j);
        assert_eq!(std::fs::read_dir(p.parent().unwrap()).unwrap().count(), 1);
        let i = image::load_from_memory(&j).unwrap();
        assert_eq!((i.width(), i.height()), (40, 30));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn giro_e_reducao() {
        let q = textura(64, 40);
        let g = q.girado();
        assert_eq!((g.w, g.h), (40, 64));
        assert_eq!(g.cor(39, 0), q.cor(0, 0));
        assert_eq!(q.reduzido(16, 16).w, 16);
        assert_eq!(q.reduzido(500, 500), q);
        let c = q.cinza(32);
        assert_eq!((c.width, c.height), (32, 20));
    }
}
