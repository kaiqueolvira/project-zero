//! Leitura de códigos nos quadros da prévia, 100% local: QR pela crate `rqrr` e códigos de
//! barras pelo módulo `barras`.
//!
//! A thread de captura entrega, a cada ~300 ms, um quadro reduzido em tons de cinza; uma
//! thread própria procura o código e avisa a interface com o texto e os cantos encontrados.

use std::sync::mpsc::{Receiver, SyncSender, TrySendError, sync_channel};

use crate::barras;
use crate::quadro::Gray;

/// Código encontrado: tipo, texto e os 4 cantos, normalizados (0..1) em relação ao quadro
/// original (sem espelhar).
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// "QR", "EAN-13", "Code 128"...
    pub tipo: &'static str,
    pub text: String,
    pub corners: [(f32, f32); 4],
}

/// Procura um código QR no quadro. Devolve o primeiro que decodificar.
pub fn decode(img: &Gray) -> Option<Found> {
    if img.width < 21 || img.height < 21 || img.data.len() < img.width * img.height {
        return None;
    }
    let (w, h) = (img.width, img.height);
    let mut prepared = rqrr::PreparedImage::prepare_from_greyscale(w, h, |x, y| img.data[y * w + x]);
    for grid in prepared.detect_grids() {
        let Ok((_, text)) = grid.decode() else { continue };
        let corners = grid.bounds.map(|p| (p.x as f32 / w as f32, p.y as f32 / h as f32));
        return Some(Found { tipo: "QR", text, corners });
    }
    None
}

/// Procura primeiro um QR e depois um código de barras.
pub fn decodificar(img: &Gray) -> Option<Found> {
    decode(img).or_else(|| {
        barras::decodificar(img).map(|l| Found { tipo: l.tipo.nome(), text: l.texto, corners: l.cantos })
    })
}

/// Thread que analisa um quadro por vez (códigos ou bordas do papel).
pub fn spawn(nome: &str, mut analisar: impl FnMut(Gray) + Send + 'static) -> Option<SyncSender<Gray>> {
    let (tx, rx): (SyncSender<Gray>, Receiver<Gray>) = sync_channel(1);
    std::thread::Builder::new()
        .name(nome.into())
        .spawn(move || {
            while let Ok(img) = rx.recv() {
                analisar(img);
            }
        })
        .ok()?;
    Some(tx)
}

/// Entrega um quadro sem bloquear: se a análise ainda estiver ocupado, o quadro é descartado.
pub fn offer(tx: &SyncSender<Gray>, img: Gray) {
    match tx.try_send(img) {
        Ok(()) | Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => {}
    }
}

/// `true` quando o texto é um endereço web que pode ser aberto no navegador.
pub fn is_web_url(text: &str) -> bool {
    let t = text.trim();
    let lower = t.to_ascii_lowercase();
    (lower.starts_with("http://") || lower.starts_with("https://"))
        && t.len() > lower.find("://").unwrap_or(0) + 3
        && !t.chars().any(|c| c.is_whitespace() || c.is_control())
}

#[cfg(test)]
mod tests {
    use super::*;
    use qrcode::{Color, QrCode};

    /// Desenha o código numa imagem em tons de cinza, com margem e um fundo levemente ruidoso.
    fn render(text: &str, scale: usize, margin: usize, canvas: (usize, usize), at: (usize, usize)) -> Gray {
        let code = QrCode::new(text.as_bytes()).unwrap();
        let n = code.width();
        let colors = code.to_colors();
        let (cw, ch) = canvas;
        let mut data: Vec<u8> = (0..cw * ch).map(|i| 200 + (i * 7 % 23) as u8).collect();
        let side = (n + 2 * margin) * scale;
        for y in 0..side {
            for x in 0..side {
                let (mx, my) = ((x / scale) as isize - margin as isize, (y / scale) as isize - margin as isize);
                let dark = mx >= 0
                    && my >= 0
                    && (mx as usize) < n
                    && (my as usize) < n
                    && colors[my as usize * n + mx as usize] == Color::Dark;
                data[(at.1 + y) * cw + at.0 + x] = if dark { 20 } else { 245 };
            }
        }
        Gray { width: cw, height: ch, data }
    }

    #[test]
    fn decodifica_texto_e_cantos() {
        let img = render("https://exemplo.com.br/caminho?a=1&b=2", 4, 4, (640, 360), (200, 60));
        let found = decode(&img).expect("o código deveria ser lido");
        assert_eq!(found.text, "https://exemplo.com.br/caminho?a=1&b=2");
        for (x, y) in found.corners {
            assert!((200.0 / 640.0..=1.0).contains(&x), "x fora do código: {x}");
            assert!((60.0 / 360.0..=1.0).contains(&y), "y fora do código: {y}");
        }
    }

    #[test]
    fn decodifica_acentos() {
        let img = render("Olá, câmera! Ação", 5, 4, (400, 400), (40, 40));
        assert_eq!(decode(&img).map(|f| f.text).as_deref(), Some("Olá, câmera! Ação"));
    }

    #[test]
    fn imagem_sem_codigo() {
        let img = Gray { width: 320, height: 240, data: vec![128; 320 * 240] };
        assert_eq!(decode(&img), None);
    }

    #[test]
    fn reducao_de_bgrx_para_cinza_mantem_o_codigo() {
        // Monta um quadro BGRX 1280x720 a partir da imagem em cinza e reduz para 640.
        let small = render("TESTE-123", 8, 4, (1280, 720), (400, 100));
        let mut bgrx = vec![0u8; 1280 * 720 * 4];
        for (i, v) in small.data.iter().enumerate() {
            bgrx[i * 4..i * 4 + 4].copy_from_slice(&[*v, *v, *v, 0]);
        }
        let gray = crate::quadro::Quadro { w: 1280, h: 720, px: bgrx }.cinza(640);
        assert_eq!((gray.width, gray.height), (640, 360));
        assert_eq!(decode(&gray).map(|f| f.text).as_deref(), Some("TESTE-123"));
    }

    /// Gera a imagem usada pelo quadro sintético (CAMERA_QUADRO_TESTE) nos testes da interface.
    /// Rode com: CAMERA_GERAR_QUADRO=<saida.png> cargo test -p camera -- --ignored gera_quadro
    #[test]
    #[ignore]
    fn gera_quadro_de_teste() {
        let Some(out) = std::env::var_os("CAMERA_GERAR_QUADRO") else { return };
        let (w, h) = (1280usize, 720usize);
        let code = render("https://exemplo.com.br/cardapio?mesa=12", 7, 4, (w, h), (430, 110));
        let mut img = image::RgbImage::new(w as u32, h as u32);
        for (i, p) in img.pixels_mut().enumerate() {
            let (x, y) = (i % w, i / w);
            let v = code.data[i];
            let inside = (430..430 + 400).contains(&x) && (110..110 + 400).contains(&y);
            *p = if inside {
                image::Rgb([v, v, v])
            } else {
                // Degradê de fundo.
                image::Rgb([(40 + x * 120 / w) as u8, (60 + y * 100 / h) as u8, 150])
            };
        }
        img.save(out).unwrap();
    }

    #[test]
    fn codigo_de_barras_pelo_mesmo_caminho() {
        let q = crate::sintetico::barras(960, 540, barras::Tipo::Ean13, "7891000315507");
        let f = decodificar(&q.cinza(1280)).unwrap();
        assert_eq!((f.tipo, f.text.as_str()), ("EAN-13", "7891000315507"));
    }

    #[test]
    fn so_abre_enderecos_web() {
        assert!(is_web_url("https://exemplo.com"));
        assert!(is_web_url("HTTP://exemplo.com/a"));
        assert!(!is_web_url("https://"));
        assert!(!is_web_url("file:///C:/Windows/notepad.exe"));
        assert!(!is_web_url("ms-settings:privacy"));
        assert!(!is_web_url("javascript:alert(1)"));
        assert!(!is_web_url("https://exemplo.com/a b"));
        assert!(!is_web_url("texto qualquer"));
    }
}
