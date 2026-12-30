//! Seletor de cor: textos em HEX, RGB e HSL e o recorte ampliado da lupa.

use image::RgbaImage;

/// 0 = HEX, 1 = RGB, 2 = HSL.
pub fn texto(formato: i32, [r, g, b]: [u8; 3]) -> String {
    match formato {
        1 => format!("rgb({r}, {g}, {b})"),
        2 => {
            let (h, s, l) = hsl([r, g, b]);
            format!("hsl({h}, {s}%, {l}%)")
        }
        _ => format!("#{r:02X}{g:02X}{b:02X}"),
    }
}

/// Matiz em graus, saturação e luminosidade em %.
pub fn hsl([r, g, b]: [u8; 3]) -> (u32, u32, u32) {
    let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let (l, d) = ((mx + mn) / 2.0, mx - mn);
    if d <= 0.0 {
        return (0, 0, (l * 100.0).round() as u32);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs());
    let h = if mx == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if mx == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    ((h * 60.0).round() as u32 % 360, (s * 100.0).round() as u32, (l * 100.0).round() as u32)
}

/// Quadrado de `n` × `n` pixels em volta do ponto. Fora da imagem fica preto.
pub fn lupa(img: &RgbaImage, x: i32, y: i32, n: u32) -> RgbaImage {
    let m = n as i32 / 2;
    RgbaImage::from_fn(n, n, |i, j| {
        let (px, py) = (x - m + i as i32, y - m + j as i32);
        if px >= 0 && py >= 0 && (px as u32) < img.width() && (py as u32) < img.height() {
            *img.get_pixel(px as u32, py as u32)
        } else {
            image::Rgba([0, 0, 0, 255])
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatos() {
        assert_eq!(texto(0, [255, 128, 0]), "#FF8000");
        assert_eq!(texto(1, [255, 128, 0]), "rgb(255, 128, 0)");
        assert_eq!(texto(2, [255, 128, 0]), "hsl(30, 100%, 50%)");
        assert_eq!(hsl([255, 0, 0]), (0, 100, 50));
        assert_eq!(hsl([0, 0, 255]), (240, 100, 50));
        assert_eq!(hsl([128, 128, 128]), (0, 0, 50));
        assert_eq!(hsl([255, 0, 1]), (0, 100, 50), "360 volta para 0");
        assert_eq!(hsl([255, 255, 255]), (0, 0, 100));
    }

    #[test]
    fn lupa_no_canto() {
        let img = RgbaImage::from_fn(4, 4, |x, y| image::Rgba([x as u8 + 1, y as u8 + 1, 9, 255]));
        let l = lupa(&img, 0, 0, 5);
        assert_eq!(l.get_pixel(2, 2).0, [1, 1, 9, 255]);
        assert_eq!(l.get_pixel(1, 2).0, [0, 0, 0, 255]);
        assert_eq!(l.get_pixel(3, 3).0, [2, 2, 9, 255]);
    }
}
