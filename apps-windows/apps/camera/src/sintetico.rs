//! Câmera de mentira. É a única que existe quando o app está em teste (`APPS_TESTE`) ou nos
//! testes automáticos: gera quadros desenhados em memória e um microfone que inventa um tom
//! (nunca tocado). Nenhum aparelho do computador é listado nem aberto.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::barras::{Tipo, desenhar};
use crate::controles::{CINTILACAO, Controle, EXPOSICAO, Guardado};
use crate::documento::Cantos;
use crate::formats::{Format, FormatKey};
use crate::quadro::{Quadro, Recorte, recortar};

#[derive(Clone, Debug, PartialEq)]
pub enum Cena {
    Paisagem,
    /// Cena larga que passa devagar, como quem vira a câmera.
    Panorama,
    Documento,
    Barras,
    Imagem(PathBuf),
    /// Câmera simples, sem nenhum ajuste.
    SemAjustes,
    // Situações sem imagem.
    SemCamera,
    Bloqueada,
    EmUso,
}

/// Cena pedida pela variável `CAMERA_CENA` (ou uma imagem em `CAMERA_QUADRO_TESTE`).
/// `None` fora do modo de teste.
pub fn cena_de_teste() -> Option<Cena> {
    if !crate::arquivos::em_teste() {
        return None;
    }
    if let Some(p) = std::env::var_os("CAMERA_QUADRO_TESTE") {
        return Some(Cena::Imagem(p.into()));
    }
    Some(match std::env::var("CAMERA_CENA").as_deref() {
        Ok("panorama") => Cena::Panorama,
        Ok("documento") => Cena::Documento,
        Ok("barras") => Cena::Barras,
        Ok("sem-ajustes") => Cena::SemAjustes,
        Ok("sem-camera") => Cena::SemCamera,
        Ok("bloqueada") => Cena::Bloqueada,
        Ok("em-uso") => Cena::EmUso,
        _ => Cena::Paisagem,
    })
}

/// Folha clara com "texto" sobre uma mesa escura, com os cantos dados (fração do quadro).
pub fn folha(w: usize, h: usize, c: &Cantos) -> Quadro {
    let mut q = Quadro::novo(w, h);
    for y in 0..h {
        for x in 0..w {
            let v = 58 + ((x * 3 + y * 7 + (y / 9) * 11) % 13) as i32 + (x * 18 / w) as i32;
            q.por(x, y, [(v * 5 / 10) as u8, (v * 8 / 10) as u8, v as u8]);
        }
    }
    let ponto = |u: f32, v: f32| {
        let m = |a: (f32, f32), b: (f32, f32), t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        m(m(c[0], c[1], u), m(c[3], c[2], u), v)
    };
    let (nu, nv) = (w * 2, h * 2);
    for j in 0..nv {
        for i in 0..nu {
            let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
            let linha = (v * 26.0) as usize;
            let palavra = (u * 60.0) as usize;
            let tinta = (3..23).contains(&linha)
                && (v * 26.0).fract() > 0.45
                && (0.10..0.90).contains(&u)
                && (palavra * 7 + linha * 5) % 9 > 1
                && !(linha % 6 == 5 && u > 0.55);
            let luz = 0.80 + 0.20 * u;
            let cor = if linha == 3 && tinta { [150.0, 60.0, 40.0] } else if tinta { [60.0; 3] } else { [228.0, 236.0, 240.0] };
            let p = ponto(u, v);
            let (x, y) = ((p.0 * w as f32) as usize, (p.1 * h as f32) as usize);
            if x < w && y < h {
                q.por(x, y, cor.map(|k| (k * luz) as u8));
            }
        }
    }
    q
}

/// Etiqueta com um código de barras no meio do quadro.
pub fn barras(w: usize, h: usize, tipo: Tipo, texto: &str) -> Quadro {
    let mods = desenhar(tipo, texto);
    let m = (w * 6 / 10 / mods.len()).max(2);
    let x0 = (w - mods.len() * m) / 2;
    let mut q = Quadro::novo(w, h);
    for y in 0..h {
        for x in 0..w {
            let etiqueta = x >= x0.saturating_sub(16) && x < x0 + mods.len() * m + 16 && (h / 4..h * 3 / 4).contains(&y);
            let barra = etiqueta
                && x >= x0
                && mods.get((x - x0) / m).copied().unwrap_or(false)
                && (h / 4 + 14..h * 3 / 4 - 14).contains(&y);
            let cor = if barra {
                [30, 26, 24]
            } else if etiqueta {
                [232, 236, 238]
            } else {
                [(90 + x * 50 / w) as u8, (70 + y * 50 / h) as u8, 80]
            };
            q.por(x, y, cor);
        }
    }
    q
}

/// Paisagem desenhada: céu, sol, morros e campo com textura.
fn paisagem(w: usize, h: usize, larga: usize) -> Quadro {
    let mut q = Quadro::novo(w * larga, h);
    let e = 720.0 / h as f32;
    let mut s = 0x9E37_79B9u32;
    let graos: Vec<u8> = (0..4096)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            (s >> 24) as u8
        })
        .collect();
    let grao = |x: f32, y: f32, t: f32| {
        let (a, b) = ((x / t) as usize, (y / t) as usize);
        graos[(a.wrapping_mul(73) ^ b.wrapping_mul(151)) & 4095] as f32 / 255.0 - 0.5
    };
    for x in 0..q.w {
        let fx = x as f32 * e;
        let m1 = 380.0 + 60.0 * (fx / 190.0).sin() + 34.0 * (fx / 71.0 + 1.0).sin();
        let m2 = 470.0 + 42.0 * (fx / 260.0 + 2.0).sin() + 14.0 * (fx / 47.0).sin();
        for y in 0..h {
            let fy = y as f32 * e;
            let sol = ((fx - 980.0).powi(2) + (fy - 150.0).powi(2)).sqrt();
            let nuvem = grao(fx, fy, 90.0) * 18.0 + grao(fx + 40.0, fy + 20.0, 37.0) * 10.0;
            let c: [f32; 3] = if fy > m2 {
                let g = grao(fx, fy, 9.0) * 46.0 + grao(fx, fy, 31.0) * 40.0;
                [58.0 + g * 0.5, 122.0 + g, 84.0 + g * 0.8]
            } else if fy > m1 {
                let g = grao(fx, fy, 17.0) * 26.0;
                [128.0 + g, 104.0 + g, 86.0 + g]
            } else if sol < 58.0 {
                [150.0, 226.0, 252.0]
            } else {
                let t = fy / 480.0;
                [214.0 - 26.0 * t + nuvem, 176.0 + 26.0 * t + nuvem, 128.0 + 90.0 * t + nuvem]
            };
            q.por(x, y, c.map(|v| v.clamp(0.0, 255.0) as u8));
        }
    }
    q
}

pub fn formatos() -> Vec<Format> {
    let f = |w, h, fps, sub: &str| Format {
        key: FormatKey { width: w, height: h, fps_num: fps, fps_den: 1 },
        subtype: sub.into(),
    };
    vec![
        f(1280, 720, 30, "MJPG"),
        f(640, 480, 30, "YUY2"),
        f(640, 360, 30, "YUY2"),
        f(640, 360, 15, "YUY2"),
        f(320, 180, 30, "YUY2"),
    ]
}

pub const NOMES: [(&str, &str); 2] = [
    ("Câmera de teste (quadros desenhados)", "teste://camera-1"),
    ("Segunda câmera de teste", "teste://camera-2"),
];

pub const MICROFONES: [(&str, &str); 2] = [("Microfone de teste", "teste://mic-1"), ("Outro microfone de teste", "teste://mic-2")];

pub struct Falsa {
    cena: Cena,
    pub link: String,
    pub atual: Format,
    base: Quadro,
    pronta: Quadro,
    controles: Vec<Controle>,
    comeco: Instant,
    n: u64,
}

impl Falsa {
    pub fn abrir(cena: Cena, indice: usize, formato: Format) -> Result<Self, String> {
        let c = |id, min, max, padrao, tem_auto| Controle {
            id,
            min,
            max,
            passo: 1,
            padrao,
            valor: padrao,
            auto: tem_auto,
            tem_auto,
            tem_manual: true,
        };
        let controles = if cena == Cena::SemAjustes {
            vec![]
        } else {
            vec![
                c(EXPOSICAO, -9, 0, -5, true),
                c("ganho", 0, 100, 20, false),
                Controle { passo: 10, ..c("branco", 2800, 6500, 4600, true) },
                c("foco", 0, 250, 30, true),
                c("brilho", -64, 64, 0, false),
                c("contraste", 0, 100, 50, false),
                c("saturacao", 0, 128, 64, false),
                c("nitidez", 0, 14, 5, false),
                c(CINTILACAO, 0, 2, 2, false),
            ]
        };
        let mut f = Falsa {
            cena,
            link: NOMES[indice.min(1)].1.into(),
            atual: formato,
            base: Quadro::default(),
            pronta: Quadro::default(),
            controles,
            comeco: Instant::now(),
            n: 0,
        };
        f.montar()?;
        Ok(f)
    }

    fn montar(&mut self) -> Result<(), String> {
        let (w, h) = (self.atual.key.width as usize, self.atual.key.height as usize);
        self.base = match &self.cena {
            Cena::Documento => folha(w, h, &[(0.24, 0.10), (0.70, 0.15), (0.78, 0.92), (0.17, 0.86)]),
            Cena::Barras => barras(w, h, Tipo::Ean13, "7891000315507"),
            Cena::Panorama => paisagem(w, h, 3),
            Cena::Imagem(p) => {
                let i = image::open(p).map_err(|e| format!("quadro de teste ilegível: {e}"))?.to_rgb8();
                let q = Quadro::de_rgb(i.width() as usize, i.height() as usize, i.as_raw());
                let mut o = Quadro::novo(w, h);
                recortar(&q, &Recorte { x: 0.0, y: 0.0, w: q.w as f32, h: q.h as f32 }, &mut o);
                o
            }
            _ => paisagem(w, h, 1),
        };
        self.revelar();
        Ok(())
    }

    fn valor(&self, id: &str) -> Option<i32> {
        // No automático a câmera de mentira usa o valor de fábrica.
        self.controles.iter().find(|c| c.id == id).map(|c| if c.auto { c.padrao } else { c.valor })
    }

    /// Aplica exposição, brilho e contraste ao desenho.
    fn revelar(&mut self) {
        let ev = 2f32.powi(self.valor(EXPOSICAO).unwrap_or(-5) + 5);
        let brilho = self.valor("brilho").unwrap_or(0) as f32;
        let contraste = self.valor("contraste").unwrap_or(50) as f32 / 50.0;
        let tab: Vec<u8> = (0..256)
            .map(|v| ((v as f32 * ev - 128.0) * contraste + 128.0 + brilho).clamp(0.0, 255.0) as u8)
            .collect();
        self.pronta = self.base.clone();
        self.pronta.px.iter_mut().for_each(|p| *p = tab[*p as usize]);
    }

    pub fn aplicar_formato(&mut self, f: Format) -> Result<(), String> {
        self.atual = f;
        self.montar()
    }

    pub fn controles(&self) -> Vec<Controle> {
        self.controles.clone()
    }

    pub fn definir(&mut self, id: &str, g: Guardado) -> Result<(), String> {
        let c = self.controles.iter_mut().find(|c| c.id == id).ok_or("a câmera não tem esse ajuste")?;
        c.valor = c.ajustado(g.valor);
        c.auto = g.auto && c.tem_auto;
        self.revelar();
        Ok(())
    }

    /// Próximo quadro, no ritmo do formato. Devolve o carimbo de tempo (100 ns).
    pub fn ler(&mut self, q: &mut Quadro) -> i64 {
        let passo = Duration::from_secs_f64(1.0 / self.atual.key.fps().max(1.0));
        let (w, h) = (self.atual.key.width as usize, self.atual.key.height as usize);
        self.n += 1;
        let quando = passo * self.n as u32;
        match quando.checked_sub(self.comeco.elapsed()) {
            Some(falta) => std::thread::sleep(falta),
            // Atrasou (compilação de teste, máquina ocupada): pula quadros como uma câmera faria.
            None => self.n = (self.comeco.elapsed().as_secs_f64() / passo.as_secs_f64()) as u64,
        }
        q.redimensionar(w, h);
        let sobra = self.pronta.w - w;
        let x0 = if sobra == 0 { 0 } else { (self.comeco.elapsed().as_millis() as usize * w / 9000) % sobra };
        for y in 0..h {
            let i = (y * self.pronta.w + x0) * 4;
            q.px[y * w * 4..(y + 1) * w * 4].copy_from_slice(&self.pronta.px[i..i + w * 4]);
        }
        if matches!(self.cena, Cena::Paisagem | Cena::SemAjustes) {
            // Balão que atravessa a cena: dá para ver que a imagem está viva.
            let r = h / 14;
            let t = self.comeco.elapsed().as_secs_f32();
            let (cx, cy) = (((t * 0.08).fract() * w as f32) as isize, (h as f32 * (0.3 + 0.03 * t.sin())) as isize);
            for y in (cy - r as isize).max(0)..(cy + r as isize).min(h as isize) {
                for x in (cx - r as isize).max(0)..(cx + r as isize).min(w as isize) {
                    if (x - cx).pow(2) + (y - cy).pow(2) < (r * r) as isize {
                        q.por(x as usize, y as usize, if (x - cx) / (r as isize / 3).max(1) % 2 == 0 { [60, 60, 214] } else { [96, 196, 240] });
                    }
                }
            }
        }
        (self.comeco.elapsed().as_nanos() / 100) as i64
    }
}
