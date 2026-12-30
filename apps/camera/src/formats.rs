//! Formatos (resolução, quadros por segundo e subtipo) que a câmera oferece, e as listas de
//! qualidade de foto e de vídeo mostradas nas configurações, como no app Câmera do Windows.

use serde::{Deserialize, Serialize};

/// Identifica um formato escolhido: largura, altura e quadros por segundo (fração).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FormatKey {
    pub width: u32,
    pub height: u32,
    pub fps_num: u32,
    pub fps_den: u32,
}

impl FormatKey {
    pub fn fps(&self) -> f64 {
        if self.fps_den == 0 { 0.0 } else { self.fps_num as f64 / self.fps_den as f64 }
    }
    pub fn pixels(&self) -> u64 {
        self.width as u64 * self.height as u64
    }
    /// Mesma resolução e praticamente os mesmos quadros por segundo (29,97 ≈ 30).
    pub fn same_as(&self, other: &FormatKey) -> bool {
        self.width == other.width && self.height == other.height && (self.fps() - other.fps()).abs() < 0.5
    }
}

/// Qualidade escolhida para uma câmera (`None` = automática).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CameraPrefs {
    pub photo: Option<FormatKey>,
    pub video: Option<FormatKey>,
}

/// Um formato nativo da câmera.
#[derive(Clone, Debug, PartialEq)]
pub struct Format {
    pub key: FormatKey,
    /// Subtipo legível (NV12, YUY2, MJPG...).
    pub subtype: String,
}

/// Maior vídeo que o codificador H.264 do Windows aceita com folga.
const MAX_VIDEO_PIXELS: u64 = 4096 * 2304;

/// Proporção legível: 16:9, 4:3, 16:10...
pub fn aspect(w: u32, h: u32) -> String {
    if w == 0 || h == 0 {
        return String::new();
    }
    let r = w as f64 / h as f64;
    for (a, b) in [(16, 9), (4, 3), (16, 10), (3, 2), (5, 4), (1, 1), (21, 9), (11, 9)] {
        if (r - a as f64 / b as f64).abs() < 0.02 {
            return format!("{a}:{b}");
        }
    }
    fn gcd(a: u32, b: u32) -> u32 {
        if b == 0 { a } else { gcd(b, a % b) }
    }
    let g = gcd(w, h).max(1);
    format!("{}:{}", w / g, h / g)
}

fn fps_text(key: &FormatKey) -> String {
    let f = key.fps();
    if (f - f.round()).abs() < 0.01 { format!("{}", f.round() as u32) } else { format!("{f:.2}").replace('.', ",") }
}

/// Rótulo de qualidade de foto: "2,1 megapixels 16:9 1920 × 1080".
pub fn photo_label(key: &FormatKey) -> String {
    let mp = key.pixels() as f64 / 1_000_000.0;
    let mp = if mp >= 10.0 { format!("{}", mp.round() as u64) } else { format!("{mp:.1}").replace('.', ",") };
    format!("{mp} megapixels {} {} × {}", aspect(key.width, key.height), key.width, key.height)
}

/// Rótulo de qualidade de vídeo: "1080p 16:9 30 fps".
pub fn video_label(key: &FormatKey, with_width: bool) -> String {
    let size = if with_width { format!("{}×{}", key.width, key.height) } else { format!("{}p", key.height) };
    format!("{size} {} {} fps", aspect(key.width, key.height), fps_text(key))
}

/// Descrição técnica do formato em uso: "1920 × 1080 · 30 fps · MJPG".
pub fn detail(f: &Format) -> String {
    format!("{} × {} · {} fps · {}", f.key.width, f.key.height, fps_text(&f.key), f.subtype)
}

/// Resoluções para foto (uma por tamanho, com até 30 qps), da maior para a menor.
pub fn photo_choices(formats: &[Format]) -> Vec<FormatKey> {
    let mut out: Vec<FormatKey> = Vec::new();
    for f in formats {
        let k = f.key;
        if k.pixels() == 0 || k.fps() < 1.0 {
            continue;
        }
        match out.iter_mut().find(|o| o.width == k.width && o.height == k.height) {
            Some(o) => {
                if better_photo_fps(&k, o) {
                    *o = k;
                }
            }
            None => out.push(k),
        }
    }
    out.sort_by(|a, b| b.pixels().cmp(&a.pixels()).then(b.width.cmp(&a.width)));
    out
}

/// Para foto preferimos a prévia mais fluida até 30 qps.
fn better_photo_fps(new: &FormatKey, old: &FormatKey) -> bool {
    let score = |k: &FormatKey| {
        let f = k.fps();
        if f <= 30.5 { (1, (f * 100.0) as i64) } else { (0, -(f * 100.0) as i64) }
    };
    score(new) > score(old)
}

/// Combinações de resolução e qps para vídeo, da maior para a menor.
pub fn video_choices(formats: &[Format]) -> Vec<FormatKey> {
    let mut out: Vec<FormatKey> = Vec::new();
    for f in formats {
        let k = f.key;
        if k.pixels() == 0 || k.pixels() > MAX_VIDEO_PIXELS || k.width % 2 != 0 || k.height % 2 != 0 || k.fps() < 5.0 {
            continue;
        }
        if !out.iter().any(|o| o.same_as(&k)) {
            out.push(k);
        }
    }
    out.sort_by(|a, b| {
        b.pixels().cmp(&a.pixels()).then(b.width.cmp(&a.width)).then(b.fps().total_cmp(&a.fps()))
    });
    out
}

/// Rótulos de vídeo, mostrando a largura só quando duas opções teriam o mesmo nome.
pub fn video_labels(choices: &[FormatKey]) -> Vec<String> {
    choices
        .iter()
        .map(|k| {
            let clash =
                choices.iter().any(|o| o.height == k.height && o.width != k.width && aspect(o.width, o.height) == aspect(k.width, k.height));
            video_label(k, clash)
        })
        .collect()
}

/// Escolha automática (a mesma de antes): até 1080p, de preferência com 24 qps ou mais.
pub fn auto_choice(choices: &[FormatKey]) -> Option<FormatKey> {
    choices
        .iter()
        .filter(|k| k.pixels() <= 1920 * 1080)
        .max_by(|a, b| {
            let s = |k: &FormatKey| (k.fps() >= 23.9, k.pixels(), k.fps().min(30.0) as u32);
            s(a).cmp(&s(b))
        })
        .copied()
}

/// Formato efetivo: o escolhido, se a câmera o oferecer; senão o automático.
pub fn resolve(choices: &[FormatKey], chosen: Option<FormatKey>) -> Option<FormatKey> {
    chosen
        .and_then(|k| index_of(choices, &k).map(|i| choices[i]))
        .or_else(|| auto_choice(choices))
        .or_else(|| choices.first().copied())
}

/// Posição de `want` na lista (ou `None`).
pub fn index_of(choices: &[FormatKey], want: &FormatKey) -> Option<usize> {
    choices.iter().position(|k| k.same_as(want))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(w: u32, h: u32, fps: u32, sub: &str) -> Format {
        Format { key: FormatKey { width: w, height: h, fps_num: fps, fps_den: 1 }, subtype: sub.into() }
    }

    fn sample() -> Vec<Format> {
        vec![
            f(640, 480, 30, "YUY2"),
            f(1920, 1080, 30, "MJPG"),
            f(1920, 1080, 5, "YUY2"),
            f(1280, 720, 60, "MJPG"),
            f(1280, 720, 30, "MJPG"),
            f(1280, 720, 10, "YUY2"),
            f(2592, 1944, 15, "MJPG"),
            f(640, 360, 30, "YUY2"),
        ]
    }

    #[test]
    fn rotulos() {
        let k = FormatKey { width: 1920, height: 1080, fps_num: 30, fps_den: 1 };
        assert_eq!(photo_label(&k), "2,1 megapixels 16:9 1920 × 1080");
        assert_eq!(video_label(&k, false), "1080p 16:9 30 fps");
        let ntsc = FormatKey { width: 1280, height: 720, fps_num: 30000, fps_den: 1001 };
        assert_eq!(video_label(&ntsc, false), "720p 16:9 29,97 fps");
        assert_eq!(aspect(640, 480), "4:3");
        assert_eq!(aspect(1280, 800), "16:10");
        assert_eq!(aspect(2592, 1944), "4:3");
        assert_eq!(aspect(1000, 300), "10:3");
    }

    #[test]
    fn fotos_uma_por_resolucao() {
        let p = photo_choices(&sample());
        let sizes: Vec<(u32, u32)> = p.iter().map(|k| (k.width, k.height)).collect();
        assert_eq!(sizes, vec![(2592, 1944), (1920, 1080), (1280, 720), (640, 480), (640, 360)]);
        // 1080p fica com 30 qps (não 5) e 720p com 30 (não 60).
        assert_eq!(p[1].fps_num, 30);
        assert_eq!(p[2].fps_num, 30);
    }

    #[test]
    fn videos_por_resolucao_e_qps() {
        let v = video_choices(&sample());
        let labels = video_labels(&v);
        assert_eq!(labels[0], "1944p 4:3 15 fps");
        assert!(labels.contains(&"1080p 16:9 30 fps".to_string()));
        assert!(labels.contains(&"720p 16:9 60 fps".to_string()));
        let i60 = labels.iter().position(|l| l == "720p 16:9 60 fps").unwrap();
        let i30 = labels.iter().position(|l| l == "720p 16:9 30 fps").unwrap();
        assert!(i60 < i30);
        assert_eq!(auto_choice(&v).map(|k| (k.width, k.fps_num)), Some((1920, 30)));
    }

    #[test]
    fn largura_aparece_quando_ha_ambiguidade() {
        let v = video_choices(&[f(1920, 1080, 30, "NV12"), f(1440, 1080, 30, "NV12")]);
        assert_eq!(video_labels(&v), vec!["1080p 16:9 30 fps".to_string(), "1080p 4:3 30 fps".to_string()]);
        // Mesma altura e mesma proporção aproximada: aí a largura desfaz a dúvida.
        let v = video_choices(&[f(1920, 1080, 30, "NV12"), f(1904, 1080, 30, "NV12")]);
        assert_eq!(video_labels(&v), vec!["1920×1080 16:9 30 fps".to_string(), "1904×1080 16:9 30 fps".to_string()]);
    }

    #[test]
    fn ntsc_igual_a_30() {
        let a = FormatKey { width: 1280, height: 720, fps_num: 30000, fps_den: 1001 };
        let b = FormatKey { width: 1280, height: 720, fps_num: 30, fps_den: 1 };
        assert!(a.same_as(&b));
        assert_eq!(index_of(&[b], &a), Some(0));
    }
}
