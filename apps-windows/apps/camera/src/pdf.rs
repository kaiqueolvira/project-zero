//! PDF de várias páginas com uma foto JPEG em cada uma (o JPEG entra como está, sem perder
//! qualidade). Escrito à mão, seguindo o PDF 1.4: não precisa de biblioteca.

/// Uma página: o JPEG e o tamanho dele em pontos de imagem.
#[derive(Clone)]
pub struct Pagina {
    pub jpeg: Vec<u8>,
    pub w: usize,
    pub h: usize,
}

/// Lado maior da folha, em pontos de impressão (o do A4).
const LADO: f64 = 841.89;

pub fn montar(paginas: &[Pagina]) -> Option<Vec<u8>> {
    if paginas.is_empty() || paginas.iter().any(|p| p.w == 0 || p.h == 0) {
        return None;
    }
    let mut out: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut onde: Vec<usize> = Vec::new();
    fn objeto(out: &mut Vec<u8>, onde: &mut Vec<usize>, corpo: &str, fluxo: Option<&[u8]>) {
        onde.push(out.len());
        out.extend(format!("{} 0 obj\n{corpo}\n", onde.len()).bytes());
        if let Some(f) = fluxo {
            out.extend(b"stream\n");
            out.extend(f);
            out.extend(b"\nendstream\n");
        }
        out.extend(b"endobj\n");
    }
    objeto(&mut out, &mut onde, "<< /Type /Catalog /Pages 2 0 R >>", None);
    let filhos: String = (0..paginas.len()).map(|i| format!("{} 0 R ", 3 + i * 3)).collect();
    objeto(&mut out, &mut onde, &format!("<< /Type /Pages /Count {} /Kids [ {filhos}] >>", paginas.len()), None);
    for (i, p) in paginas.iter().enumerate() {
        let e = LADO / p.w.max(p.h) as f64;
        let (w, h) = (p.w as f64 * e, p.h as f64 * e);
        let n = 3 + i * 3;
        objeto(
            &mut out,
            &mut onde,
            &format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w:.2} {h:.2}] /Contents {} 0 R /Resources << /XObject << /Im0 {} 0 R >> >> >>",
                n + 1,
                n + 2
            ),
            None,
        );
        let c = format!("q {w:.2} 0 0 {h:.2} 0 0 cm /Im0 Do Q");
        objeto(&mut out, &mut onde, &format!("<< /Length {} >>", c.len()), Some(c.as_bytes()));
        objeto(
            &mut out,
            &mut onde,
            &format!(
                "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>",
                p.w,
                p.h,
                p.jpeg.len()
            ),
            Some(&p.jpeg),
        );
    }
    let tabela = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", onde.len() + 1).bytes());
    for o in &onde {
        out.extend(format!("{o:010} 00000 n \n").bytes());
    }
    out.extend(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{tabela}\n%%EOF\n", onde.len() + 1).bytes());
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quadro::testes::textura;

    #[test]
    fn varias_paginas_com_tabela_certa() {
        let pg = |w, h| Pagina { jpeg: textura(w, h).jpeg(90).unwrap(), w, h };
        let ps = [pg(120, 80), pg(80, 120), pg(64, 64)];
        let d = montar(&ps).unwrap();
        // A tabela aponta para o começo exato de cada objeto.
        let s = String::from_utf8_lossy(&d);
        let ini: usize = s.lines().rev().nth(1).unwrap().parse().unwrap();
        assert!(d[ini..].starts_with(b"xref\n0 12\n"));
        let tab = String::from_utf8(d[ini..].to_vec()).unwrap();
        for (i, l) in tab.lines().skip(3).take(11).enumerate() {
            let o: usize = l[..10].parse().unwrap();
            assert_eq!(l.len() + 1, 20);
            assert!(d[o..].starts_with(format!("{} 0 obj\n", i + 1).as_bytes()));
        }
        // Cada JPEG está lá, inteiro.
        for p in &ps {
            assert!(d.windows(p.jpeg.len()).any(|w| w == p.jpeg));
        }
        assert!(s.contains("/Count 3"));
        assert!(montar(&[]).is_none());
        // CAMERA_PDF_SAIDA=<arquivo> guarda o PDF para conferir com outro programa.
        if let Some(p) = std::env::var_os("CAMERA_PDF_SAIDA") {
            std::fs::write(p, &d).unwrap();
        }
    }
}
