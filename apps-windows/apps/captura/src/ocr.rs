//! Leitura de texto na imagem com o OCR do próprio Windows (Windows.Media.Ocr), que roda
//! neste computador, e o que se faz com o texto: copiar, montar tabela e achar dados sensíveis.

use image::RgbaImage;

#[derive(Clone, Debug, PartialEq)]
pub struct Palavra {
    pub t: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Palavra {
    fn meio(&self) -> f32 {
        self.y + self.h / 2.0
    }
}

/// Texto achado, em linhas de cima para baixo (coordenadas em pixels da imagem).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Leitura {
    pub linhas: Vec<Vec<Palavra>>,
}

/// Lê o texto. Demora: chame fora da linha da interface.
pub fn ler(img: &RgbaImage) -> Result<Leitura, String> {
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
    let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };
    let r = ler_mta(img);
    if com {
        unsafe { CoUninitialize() };
    }
    r
}

fn ler_mta(img: &RgbaImage) -> Result<Leitura, String> {
    use windows::Globalization::Language;
    use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::DataWriter;
    use windows::core::HSTRING;
    let erro = |e: windows::core::Error| format!("o leitor de texto do Windows falhou: {}", e.message());

    let motor = ["pt-BR", "en-US"]
        .iter()
        .find_map(|l| OcrEngine::TryCreateFromLanguage(&Language::CreateLanguage(&HSTRING::from(*l)).ok()?).ok())
        .or_else(|| OcrEngine::TryCreateFromUserProfileLanguages().ok())
        .ok_or("o Windows não tem o leitor de texto instalado para português nem inglês")?;

    // Letra miúda é lida melhor ampliada; imagem grande demais o Windows recusa.
    let max = OcrEngine::MaxImageDimension().map_err(erro)?.max(64);
    let (w, h) = img.dimensions();
    let k = if w.max(h) > max {
        max as f32 / w.max(h) as f32
    } else if w.max(h) * 2 <= max && w * h <= 3_000_000 {
        2.0
    } else {
        1.0
    };
    let mut im = if k == 1.0 {
        img.clone()
    } else {
        let d = |v: u32| ((v as f32 * k) as u32).max(1);
        image::imageops::resize(img, d(w), d(h), image::imageops::FilterType::CatmullRom)
    };
    crate::raster::achatar(&mut im);
    // Uma tira muito fina (uma linha só) é recusada ou mal lida: ganha margem branca em volta.
    let margem = 24u32;
    let (nw, nh) = ((im.width() + margem * 2).min(max), (im.height() + margem * 2).min(max));
    let (mx, my) = ((nw - im.width()) / 2, (nh - im.height()) / 2);
    let fundo = *im.get_pixel(0, 0);
    let mut tela = RgbaImage::from_pixel(nw, nh, fundo);
    image::imageops::replace(&mut tela, &im, mx as i64, my as i64);
    let mut bytes = tela.into_raw();
    bytes.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));

    let dw = DataWriter::new().map_err(erro)?;
    dw.WriteBytes(&bytes).map_err(erro)?;
    drop(bytes);
    let buf = dw.DetachBuffer().map_err(erro)?;
    let bmp = SoftwareBitmap::CreateCopyFromBuffer(&buf, BitmapPixelFormat::Bgra8, nw as i32, nh as i32).map_err(erro)?;
    let lido = motor.RecognizeAsync(&bmp).and_then(|o| o.get()).map_err(erro)?;

    let mut linhas = Vec::new();
    for l in lido.Lines().map_err(erro)? {
        let mut v = Vec::new();
        for p in l.Words().map_err(erro)? {
            let r = p.BoundingRect().map_err(erro)?;
            v.push(Palavra {
                t: p.Text().map_err(erro)?.to_string_lossy(),
                x: (r.X - mx as f32) / k,
                y: (r.Y - my as f32) / k,
                w: r.Width / k,
                h: r.Height / k,
            });
        }
        if !v.is_empty() {
            linhas.push(v);
        }
    }
    linhas.sort_by(|a, b| {
        let (p, q) = (&a[0], &b[0]);
        // Mesma altura (colunas lado a lado): da esquerda para a direita.
        if (p.meio() - q.meio()).abs() < p.h.min(q.h) * 0.4 { p.x.total_cmp(&q.x) } else { p.meio().total_cmp(&q.meio()) }
    });
    Ok(Leitura { linhas })
}

impl Leitura {
    /// Palavras na ordem de leitura.
    pub fn palavras(&self) -> impl Iterator<Item = &Palavra> {
        self.linhas.iter().flatten()
    }

    /// Texto das palavras `de..=ate` (posições na ordem de leitura).
    pub fn trecho(&self, de: usize, ate: usize) -> String {
        let mut n = 0;
        let mut linhas = Vec::new();
        for l in &self.linhas {
            let v: Vec<&str> = l.iter().enumerate().filter(|(i, _)| (de..=ate).contains(&(n + i))).map(|(_, p)| p.t.as_str()).collect();
            n += l.len();
            if !v.is_empty() {
                linhas.push(v.join(" "));
            }
        }
        linhas.join("\n")
    }

    pub fn tudo(&self) -> String {
        self.trecho(0, usize::MAX)
    }

    /// Palavra no ponto, ou a mais próxima (a mesma linha pesa mais).
    pub fn perto(&self, x: f32, y: f32) -> Option<usize> {
        let fora = |v: f32, a: f32, t: f32| (a - v).max(v - a - t).max(0.0);
        self.palavras()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                let d = |p: &Palavra| fora(x, p.x, p.w) + 4.0 * fora(y, p.y, p.h);
                d(a).total_cmp(&d(b))
            })
            .map(|(i, _)| i)
    }

    /// Linhas e colunas pela posição das palavras. `None` = não parece uma tabela.
    pub fn tabela(&self) -> Option<Vec<Vec<String>>> {
        // O OCR às vezes devolve cada coluna como uma linha separada: refaz as fileiras.
        let mut ps: Vec<&Palavra> = self.palavras().collect();
        ps.sort_by(|a, b| a.meio().total_cmp(&b.meio()));
        let mut fileiras: Vec<Vec<&Palavra>> = Vec::new();
        for p in ps {
            match fileiras.last_mut() {
                Some(f) if (f.iter().map(|q| q.meio()).sum::<f32>() / f.len() as f32 - p.meio()).abs() < p.h.min(f[0].h) * 0.6 => f.push(p),
                _ => fileiras.push(vec![p]),
            }
        }
        // Células: palavras separadas por um vão maior que a altura da letra.
        type Celula = (f32, f32, String);
        let mut cel: Vec<Vec<Celula>> = Vec::new();
        for f in &mut fileiras {
            f.sort_by(|a, b| a.x.total_cmp(&b.x));
            let mut v: Vec<Celula> = Vec::new();
            for p in f.iter() {
                match v.last_mut() {
                    Some(c) if p.x - c.1 < p.h => {
                        c.1 = c.1.max(p.x + p.w);
                        c.2.push(' ');
                        c.2.push_str(&p.t);
                    }
                    _ => v.push((p.x, p.x + p.w, p.t.clone())),
                }
            }
            cel.push(v);
        }
        // Colunas: junção das células que se sobrepõem na horizontal (título solto não conta).
        let mut faixas: Vec<(f32, f32)> = cel.iter().filter(|f| f.len() > 1).flatten().map(|c| (c.0, c.1)).collect();
        faixas.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut col: Vec<(f32, f32)> = Vec::new();
        for (a, b) in faixas {
            match col.last_mut() {
                Some(c) if a < c.1 => c.1 = c.1.max(b),
                _ => col.push((a, b)),
            }
        }
        if col.len() < 2 || cel.iter().filter(|f| f.len() > 1).count() < 2 {
            return None;
        }
        Some(
            cel.iter()
                .map(|f| {
                    let mut linha = vec![String::new(); col.len()];
                    for (a, b, t) in f {
                        let i = (0..col.len())
                            .max_by(|&i, &j| {
                                let s = |k: usize| b.min(col[k].1) - a.max(col[k].0);
                                s(i).total_cmp(&s(j))
                            })
                            .unwrap_or(0);
                        if !linha[i].is_empty() {
                            linha[i].push(' ');
                        }
                        linha[i].push_str(t);
                    }
                    linha
                })
                .collect(),
        )
    }

    /// Caixas (x, y, largura, altura) de e-mails e telefones.
    pub fn sensiveis(&self) -> Vec<(f32, f32, f32, f32)> {
        let mut v = Vec::new();
        for l in &self.linhas {
            let t: Vec<&str> = l.iter().map(|p| p.t.as_str()).collect();
            for (a, b) in emails(&t).into_iter().chain(telefones(&t)) {
                let c = &l[a..=b];
                let x0 = c.iter().map(|p| p.x).fold(f32::MAX, f32::min);
                let y0 = c.iter().map(|p| p.y).fold(f32::MAX, f32::min);
                let x1 = c.iter().map(|p| p.x + p.w).fold(f32::MIN, f32::max);
                let y1 = c.iter().map(|p| p.y + p.h).fold(f32::MIN, f32::max);
                // Folga: a caixa do OCR passa raspando nas letras.
                let f = ((y1 - y0) * 0.15).max(2.0);
                v.push((x0 - f, y0 - f, x1 - x0 + 2.0 * f, y1 - y0 + 2.0 * f));
            }
        }
        v
    }
}

/// Tabela para colar no Excel (texto com tabulações) e no Word (HTML).
pub fn tsv(t: &[Vec<String>]) -> String {
    t.iter().map(|l| l.iter().map(|c| c.replace(['\t', '\n'], " ")).collect::<Vec<_>>().join("\t")).collect::<Vec<_>>().join("\r\n")
}

pub fn html(t: &[Vec<String>]) -> String {
    let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let l: String = t.iter().map(|l| format!("<tr>{}</tr>", l.iter().map(|c| format!("<td>{}</td>", esc(c))).collect::<String>())).collect();
    format!("<table>{l}</table>")
}

/// `nome@dominio.algo`, mesmo que o OCR tenha separado em pedaços ("ana @ site.com").
fn emails(t: &[&str]) -> Vec<(usize, usize)> {
    let parte = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || "._%+-@".contains(c));
    let mut v = Vec::new();
    for (i, p) in t.iter().enumerate() {
        if !p.contains('@') {
            continue;
        }
        let (mut a, mut b) = (i, i);
        if p.starts_with('@') && i > 0 && parte(t[i - 1]) {
            a -= 1;
        }
        // Junta o domínio enquanto ele estiver incompleto.
        let dominio = |b: usize| t[i..=b].concat().split('@').nth(1).unwrap_or("").to_string();
        while b + 1 < t.len()
            && parte(t[b + 1])
            && !t[b + 1].contains('@')
            && (dominio(b).is_empty() || dominio(b).ends_with(['.', '-']) || t[b + 1].starts_with('.'))
        {
            b += 1;
        }
        let d = dominio(b);
        let d = d.trim_end_matches(|c: char| !c.is_alphanumeric());
        let nome = t[a..=b].concat();
        let nome = nome.split('@').next().unwrap_or("").trim_start_matches(|c: char| !c.is_alphanumeric());
        // O OCR troca ponto por vírgula às vezes; um "@usuario" sozinho não é e-mail.
        if !nome.is_empty() && d.len() >= 4 && d.contains(['.', ',']) {
            v.push((a, b));
        }
    }
    v
}

/// Sequências de palavras que formam um telefone (8 a 13 dígitos).
fn telefones(t: &[&str]) -> Vec<(usize, usize)> {
    let limpa = |s: &str| s.trim_matches(|c: char| ",;:".contains(c)).to_string();
    let peca = |s: &str| {
        let s = limpa(s);
        !s.is_empty() && s.chars().all(|c| c.is_ascii_digit() || "+()-.–".contains(c))
    };
    let digitos = |s: &str| s.chars().filter(|c| c.is_ascii_digit()).count();
    let mut v = Vec::new();
    let mut i = 0;
    while i < t.len() {
        if !peca(t[i]) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j + 1 < t.len() && peca(t[j + 1]) && !t[j].ends_with([',', ';']) {
            j += 1;
        }
        // Em "Ramal 3 11 98765-4321 2024" tenta primeiro o trecho mais longo que serve.
        let mut achou = None;
        'fora: for n in (1..=j - i + 1).rev() {
            for a in i..=j + 1 - n {
                let s = t[a..a + n].iter().map(|p| limpa(p)).collect::<Vec<_>>().join(" ");
                let d = digitos(&s);
                let sinais = s.contains(['-', '–', '(', '+']) || (n > 1 && n <= 5);
                let pontos = s.matches('.').count();
                let serve = match d {
                    8 | 9 => s.contains(['-', '–']) || (n == 2 && digitos(&limpa(t[a])) >= 4),
                    10..=13 => sinais || pontos == 2 || pontos == 0,
                    _ => false,
                };
                if serve && pontos < 3 {
                    achou = Some((a, a + n - 1));
                    break 'fora;
                }
            }
        }
        if let Some(a) = achou {
            v.push(a);
        }
        i = j + 1;
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linha(y: f32, ps: &[(f32, &str)]) -> Vec<Palavra> {
        ps.iter().map(|(x, t)| Palavra { t: t.to_string(), x: *x, y, w: t.chars().count() as f32 * 8.0, h: 14.0 }).collect()
    }

    #[test]
    fn acha_emails() {
        assert_eq!(emails(&["Fale:", "ana.b@site.com.br,", "ok"]), [(1, 1)]);
        assert_eq!(emails(&["ana", "@", "site", ".com"]), [(0, 3)]);
        assert_eq!(emails(&["ana@", "site.com", "depois"]), [(0, 1)]);
        assert!(emails(&["siga", "@usuario", "agora"]).is_empty());
        assert!(emails(&["10", "@", "5"]).is_empty());
    }

    #[test]
    fn acha_telefones() {
        assert_eq!(telefones(&["Tel:", "(11)", "98765-4321", "hoje"]), [(1, 2)]);
        assert_eq!(telefones(&["+55", "11", "98765-4321"]), [(0, 2)]);
        assert_eq!(telefones(&["11987654321"]), [(0, 0)]);
        assert_eq!(telefones(&["3456-7890"]), [(0, 0)]);
        assert_eq!(telefones(&["+1", "(425)", "555-0100"]), [(0, 2)]);
        assert_eq!(telefones(&["(11)3456-7890,", "(21)3456-7890"]), [(0, 0), (1, 1)]);
        for nao in [&["12/03/2024"][..], &["R$", "1.234.567,89"], &["2024"], &["192.168.100.200"], &["Pedido", "12345678"], &["10:30"]] {
            assert!(telefones(nao).is_empty(), "{nao:?}");
        }
    }

    #[test]
    fn trecho_e_mais_proxima() {
        let l = Leitura { linhas: vec![linha(0.0, &[(0.0, "um"), (30.0, "dois")]), linha(30.0, &[(0.0, "três")])] };
        assert_eq!(l.tudo(), "um dois\ntrês");
        assert_eq!(l.trecho(1, 2), "dois\ntrês");
        assert_eq!(l.perto(35.0, 5.0), Some(1));
        assert_eq!(l.perto(500.0, 36.0), Some(2), "na altura da linha de baixo");
        assert_eq!(Leitura::default().perto(0.0, 0.0), None);
    }

    #[test]
    fn monta_tabela() {
        let l = Leitura {
            linhas: vec![
                linha(0.0, &[(0.0, "Lista"), (45.0, "de"), (66.0, "preços"), (120.0, "do"), (140.0, "mês")]),
                linha(30.0, &[(0.0, "Produto"), (120.0, "Preço"), (220.0, "Qtd")]),
                // Uma coluna devolvida como linha à parte.
                linha(60.0, &[(0.0, "Tela"), (36.0, "azul")]),
                linha(61.0, &[(120.0, "10,00"), (224.0, "3")]),
                linha(90.0, &[(0.0, "Cabo"), (225.0, "7")]),
            ],
        };
        let t = l.tabela().unwrap();
        assert_eq!(t[1], ["Produto", "Preço", "Qtd"]);
        assert_eq!(t[2], ["Tela azul", "10,00", "3"]);
        assert_eq!(t[3], ["Cabo", "", "7"]);
        assert!(tsv(&t).contains("Tela azul\t10,00\t3\r\n"));
        assert!(html(&[vec!["a<b".into()]]).contains("<td>a&lt;b</td>"));
        let texto = Leitura { linhas: vec![linha(0.0, &[(0.0, "só"), (20.0, "texto")]), linha(20.0, &[(0.0, "corrido")])] };
        assert!(texto.tabela().is_none());
    }

    /// OCR de verdade, numa imagem escrita aqui mesmo.
    #[test]
    fn le_texto_desenhado() {
        let mut img = RgbaImage::from_pixel(560, 170, image::Rgba([255, 255, 255, 255]));
        let preto = [20, 20, 20, 255];
        crate::text::draw(&mut img, 20.0, 15.0, "Reunião de segunda-feira", preto, 26.0);
        crate::text::draw(&mut img, 20.0, 60.0, "maria@exemplo.com.br", preto, 26.0);
        crate::text::draw(&mut img, 20.0, 105.0, "Telefone (11) 98765-4321", preto, 26.0);
        let l = ler(&img).expect("OCR do Windows");
        let t = l.tudo();
        assert!(t.contains("Reuni") && t.contains("segunda"), "{t}");
        assert_eq!(l.linhas.len(), 3, "{t}");
        let s = l.sensiveis();
        assert_eq!(s.len(), 2, "{t} {s:?}");
        // Depois de tampar, o texto não volta nem com outro OCR.
        let tarjas: Vec<_> = s.iter().map(|&(x, y, w, h)| crate::raster::Shape::Redact { a: (x, y), b: (x + w, y + h) }).collect();
        let limpa = crate::raster::render(&img, &tarjas, &|_, _| {});
        let t = ler(&limpa).unwrap().tudo();
        assert!(!t.contains("maria") && !t.contains("exemplo") && !t.contains("98765"), "{t}");
        assert!(t.contains("segunda"), "o que não foi tampado continua: {t}");
    }
}
