//! Conversões de cor: hex, HSV.

use crate::Px;

pub fn hex(c: Px) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

/// Aceita `#RGB`, `#RRGGBB` (com ou sem `#`).
pub fn de_hex(s: &str) -> Option<Px> {
    let s = s.trim().trim_start_matches('#');
    if !s.is_ascii() || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let p = |i: usize, n: usize| u8::from_str_radix(&s[i..i + n], 16).ok();
    match s.len() {
        3 => Some([p(0, 1)? * 17, p(1, 1)? * 17, p(2, 1)? * 17, 255]),
        6 => Some([p(0, 2)?, p(2, 2)?, p(4, 2)?, 255]),
        _ => None,
    }
}

/// RGB → (matiz 0–360, saturação 0–1, valor 0–1).
pub fn hsv(c: Px) -> (f32, f32, f32) {
    let [r, g, b] = [c[0] as f32 / 255., c[1] as f32 / 255., c[2] as f32 / 255.];
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let d = mx - mn;
    let h = if d == 0. {
        0.
    } else if mx == r {
        60. * ((g - b) / d).rem_euclid(6.)
    } else if mx == g {
        60. * ((b - r) / d + 2.)
    } else {
        60. * ((r - g) / d + 4.)
    };
    (h, if mx == 0. { 0. } else { d / mx }, mx)
}

pub fn de_hsv(h: f32, s: f32, v: f32) -> Px {
    let (s, v) = (s.clamp(0., 1.), v.clamp(0., 1.));
    let f = |n: f32| {
        let k = (n + h / 60.).rem_euclid(6.);
        ((v - v * s * k.min(4. - k).clamp(0., 1.)) * 255.).round() as u8
    };
    [f(5.), f(3.), f(1.), 255]
}

/// As 20 cores básicas do Paint, em duas linhas de 10.
pub const BASICAS: [Px; 20] = [
    [0, 0, 0, 255],
    [127, 127, 127, 255],
    [136, 0, 21, 255],
    [237, 28, 36, 255],
    [255, 127, 39, 255],
    [255, 242, 0, 255],
    [34, 177, 76, 255],
    [0, 162, 232, 255],
    [63, 72, 204, 255],
    [163, 73, 164, 255],
    [255, 255, 255, 255],
    [195, 195, 195, 255],
    [185, 122, 87, 255],
    [255, 174, 201, 255],
    [255, 201, 14, 255],
    [239, 228, 176, 255],
    [181, 230, 29, 255],
    [153, 217, 234, 255],
    [112, 146, 190, 255],
    [200, 191, 231, 255],
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_e_volta() {
        for r in (0..=255).step_by(15) {
            for g in (0..=255).step_by(17) {
                for b in (0..=255).step_by(51) {
                    let c = [r as u8, g as u8, b as u8, 255];
                    let (h, s, v) = hsv(c);
                    assert_eq!(de_hsv(h, s, v), c);
                    assert_eq!(de_hex(&hex(c)), Some(c));
                }
            }
        }
    }

    #[test]
    fn hex_invalido() {
        assert_eq!(de_hex("abc"), Some([0xAA, 0xBB, 0xCC, 255]));
        assert_eq!(de_hex("#12345"), None);
        assert_eq!(de_hex("çççç"), None);
        assert_eq!(de_hex("+12345"), None);
        assert_eq!(de_hex(""), None);
    }
}
