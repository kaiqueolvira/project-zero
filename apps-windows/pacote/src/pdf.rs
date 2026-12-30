//! Grava PDF: páginas com imagens e texto simples. Escreve aos poucos, então um documento de
//! muitas páginas não precisa caber na memória. Medidas em pontos (72 por polegada), com a
//! origem no canto de cima à esquerda.

use flate2::Compression;
use flate2::read::ZlibEncoder;
use std::io::{Read, Write};

/// Folha A4 em pontos.
pub const A4: (f32, f32) = (595.28, 841.89);

pub enum Imagem<'a> {
    /// Um arquivo JPEG inteiro, posto como está. Medidas e cor são lidas dele.
    Jpeg(&'a [u8]),
    /// Linhas de cima para baixo, 3 bytes por ponto.
    Rgb { w: u32, h: u32, px: &'a [u8] },
    /// 1 byte por ponto.
    Cinza { w: u32, h: u32, px: &'a [u8] },
    /// 1 bit por ponto (1 = branco), cada linha completa até o byte.
    PretoEBranco { w: u32, h: u32, px: &'a [u8] },
}

/// Uma imagem já gravada: pode aparecer em várias páginas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Figura {
    id: u32,
    pub w: u32,
    pub h: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Letra {
    Normal,
    Negrito,
}

/// O desenho de uma página. Entra no documento com `Pdf::pagina`.
pub struct Pagina {
    w: f32,
    h: f32,
    c: Vec<u8>,
    figuras: Vec<u32>,
}

impl Pagina {
    pub fn nova((w, h): (f32, f32)) -> Pagina {
        Pagina { w, h, c: vec![], figuras: vec![] }
    }

    pub fn figura(&mut self, f: Figura, x: f32, y: f32, w: f32, h: f32) {
        self.c.extend(format!("q {w:.2} 0 0 {h:.2} {x:.2} {:.2} cm /I{} Do Q\n", self.h - y - h, f.id).bytes());
        if !self.figuras.contains(&f.id) {
            self.figuras.push(f.id);
        }
    }

    /// `y` é a linha de base. Só letras do alfabeto latino; o resto vira "?".
    pub fn texto(&mut self, x: f32, y: f32, tamanho: f32, letra: Letra, [r, g, b]: [u8; 3], t: &str) {
        let cor = |v: u8| v as f32 / 255.;
        self.c.extend(format!("BT /F{} {tamanho:.2} Tf {:.3} {:.3} {:.3} rg {x:.2} {:.2} Td (", letra as u8, cor(r), cor(g), cor(b), self.h - y).bytes());
        for v in win_ansi(t) {
            if matches!(v, b'(' | b')' | b'\\') {
                self.c.push(b'\\');
            }
            self.c.push(v);
        }
        self.c.extend(b") Tj ET\n");
    }

    pub fn retangulo(&mut self, x: f32, y: f32, w: f32, h: f32, [r, g, b]: [u8; 3]) {
        let cor = |v: u8| v as f32 / 255.;
        self.c.extend(format!("{:.3} {:.3} {:.3} rg {x:.2} {:.2} {w:.2} {h:.2} re f\n", cor(r), cor(g), cor(b), self.h - y - h).bytes());
    }
}

pub struct Pdf<W: Write> {
    s: W,
    pos: u64,
    /// Onde começa cada objeto; o índice 0 é o objeto 1.
    onde: Vec<u64>,
    paginas: Vec<u32>,
}

// Objetos fixos: 1 catálogo, 2 lista de páginas, 3 e 4 letras, 5 informações.
const FIXOS: usize = 5;

impl<W: Write> Pdf<W> {
    pub fn novo(s: W) -> Result<Pdf<W>, String> {
        let mut p = Pdf { s, pos: 0, onde: vec![0; FIXOS], paginas: vec![] };
        p.poe(b"%PDF-1.5\n%\xE2\xE3\xCF\xD3\n")?;
        for (id, nome) in [(3, "Helvetica"), (4, "Helvetica-Bold")] {
            p.abre(id)?;
            p.poe(format!("<</Type/Font/Subtype/Type1/BaseFont/{nome}/Encoding/WinAnsiEncoding>>\nendobj\n").as_bytes())?;
        }
        Ok(p)
    }

    fn poe(&mut self, b: &[u8]) -> Result<(), String> {
        self.pos += b.len() as u64;
        self.s.write_all(b).map_err(|e| match e.kind() {
            std::io::ErrorKind::StorageFull => "O disco está cheio.".into(),
            _ => format!("Falha ao gravar o PDF: {e}"),
        })
    }
    fn novo_id(&mut self) -> u32 {
        self.onde.push(0);
        self.onde.len() as u32
    }
    fn abre(&mut self, id: u32) -> Result<(), String> {
        self.onde[id as usize - 1] = self.pos;
        self.poe(format!("{id} 0 obj\n").as_bytes())
    }
    fn fluxo(&mut self, id: u32, dic: &str, b: &[u8]) -> Result<(), String> {
        self.abre(id)?;
        self.poe(format!("<<{dic}/Length {}>>\nstream\n", b.len()).as_bytes())?;
        self.poe(b)?;
        self.poe(b"\nendstream\nendobj\n")
    }

    pub fn imagem(&mut self, i: &Imagem) -> Result<Figura, String> {
        let (w, h, cor, bits, dados, filtro) = match i {
            Imagem::Jpeg(b) => {
                let (w, h, canais) = medida_jpeg(b).ok_or("A imagem JPEG está estragada.")?;
                let cor = match canais {
                    1 => "/DeviceGray",
                    3 => "/DeviceRGB",
                    _ => return Err("Este tipo de JPEG não dá para pôr no PDF.".into()),
                };
                (w, h, cor, 8, b.to_vec(), "/DCTDecode")
            }
            Imagem::Rgb { w, h, px } => (*w, *h, "/DeviceRGB", 8, aperta(px, *w as usize * 3, *h)?, "/FlateDecode"),
            Imagem::Cinza { w, h, px } => (*w, *h, "/DeviceGray", 8, aperta(px, *w as usize, *h)?, "/FlateDecode"),
            Imagem::PretoEBranco { w, h, px } => (*w, *h, "/DeviceGray", 1, aperta(px, (*w as usize).div_ceil(8), *h)?, "/FlateDecode"),
        };
        let id = self.novo_id();
        self.fluxo(id, &format!("/Type/XObject/Subtype/Image/Width {w}/Height {h}/ColorSpace{cor}/BitsPerComponent {bits}/Filter{filtro}"), &dados)?;
        Ok(Figura { id, w, h })
    }

    pub fn pagina(&mut self, p: Pagina) -> Result<(), String> {
        let (conteudo, id) = (self.novo_id(), self.novo_id());
        self.fluxo(conteudo, "/Filter/FlateDecode", &zlib(&p.c)?)?;
        let figuras: String = p.figuras.iter().map(|f| format!("/I{f} {f} 0 R")).collect();
        self.abre(id)?;
        self.poe(
            format!(
                "<</Type/Page/Parent 2 0 R/MediaBox[0 0 {:.2} {:.2}]/Contents {conteudo} 0 R/Resources<</Font<</F0 3 0 R/F1 4 0 R>>/XObject<<{figuras}>>>>>>\nendobj\n",
                p.w, p.h
            )
            .as_bytes(),
        )?;
        self.paginas.push(id);
        Ok(())
    }

    /// Fecha o documento. Sem páginas não há PDF.
    pub fn fim(mut self, titulo: &str) -> Result<W, String> {
        if self.paginas.is_empty() {
            return Err("O documento não tem páginas.".into());
        }
        self.abre(1)?;
        self.poe(b"<</Type/Catalog/Pages 2 0 R>>\nendobj\n")?;
        self.abre(2)?;
        let filhos: String = self.paginas.iter().map(|p| format!("{p} 0 R ")).collect();
        self.poe(format!("<</Type/Pages/Count {}/Kids[{filhos}]>>\nendobj\n", self.paginas.len()).as_bytes())?;
        self.abre(5)?;
        let t: String = std::iter::once(0xFEFF).chain(titulo.encode_utf16()).map(|u| format!("{u:04X}")).collect();
        self.poe(format!("<</Title<{t}>>>\nendobj\n").as_bytes())?;
        let tabela = self.pos;
        let mut x = format!("xref\n0 {}\n0000000000 65535 f \n", self.onde.len() + 1);
        for o in &self.onde {
            x += &format!("{o:010} 00000 n \n");
        }
        x += &format!("trailer\n<</Size {}/Root 1 0 R/Info 5 0 R>>\nstartxref\n{tabela}\n%%EOF\n", self.onde.len() + 1);
        self.poe(x.as_bytes())?;
        self.s.flush().map_err(|e| format!("Falha ao gravar o PDF: {e}"))?;
        Ok(self.s)
    }
}

fn zlib(b: &[u8]) -> Result<Vec<u8>, String> {
    let mut v = vec![];
    ZlibEncoder::new(b, Compression::default()).read_to_end(&mut v).map_err(|e| e.to_string())?;
    Ok(v)
}
fn aperta(px: &[u8], linha: usize, h: u32) -> Result<Vec<u8>, String> {
    if linha == 0 || h == 0 || Some(px.len()) != linha.checked_mul(h as usize) {
        return Err("A imagem tem medidas erradas.".into());
    }
    zlib(px)
}

/// Largura, altura e número de canais de um JPEG.
pub fn medida_jpeg(b: &[u8]) -> Option<(u32, u32, u8)> {
    if !b.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut p = 2;
    loop {
        while *b.get(p)? != 0xFF {
            p += 1;
        }
        while *b.get(p)? == 0xFF {
            p += 1;
        }
        let m = *b.get(p)?;
        p += 1;
        if matches!(m, 0x01 | 0xD0..=0xD8) {
            continue;
        }
        let n = u16::from_be_bytes([*b.get(p)?, *b.get(p + 1)?]) as usize;
        if matches!(m, 0xC0..=0xCF) && !matches!(m, 0xC4 | 0xC8 | 0xCC) {
            let v = |i: usize| Some(u16::from_be_bytes([*b.get(p + i)?, *b.get(p + i + 1)?]) as u32);
            let (h, w) = (v(3)?, v(5)?);
            return (w > 0 && h > 0).then_some((w, h, *b.get(p + 7)?));
        }
        if m == 0xDA || m == 0xD9 || n < 2 {
            return None;
        }
        p += n;
    }
}

fn win_ansi(t: &str) -> impl Iterator<Item = u8> {
    t.chars().filter(|c| !c.is_control()).map(|c| match c {
        ' '..='~' | '\u{A0}'..='\u{FF}' => c as u32 as u8,
        '€' => 0x80,
        '‚' => 0x82,
        '„' => 0x84,
        '…' => 0x85,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        '–' | '‑' => 0x96,
        '—' => 0x97,
        '™' => 0x99,
        _ => b'?',
    })
}

/// Larguras da Helvetica, de 32 a 126, em milésimos do tamanho da letra.
#[rustfmt::skip]
const LARGURAS: [[u16; 95]; 2] = [
    [278,278,355,556,556,889,667,191,333,333,389,584,278,333,278,278,556,556,556,556,556,556,556,556,556,556,278,278,584,584,584,556,
     1015,667,667,722,722,667,611,778,722,278,500,667,556,833,722,778,667,778,722,667,611,722,667,944,667,667,611,278,278,278,469,556,
     333,556,556,500,556,556,278,556,556,222,222,500,222,833,556,556,556,556,333,500,278,556,500,722,500,500,500,334,260,334,584],
    [278,333,474,556,556,889,722,238,333,333,389,584,278,333,278,278,556,556,556,556,556,556,556,556,556,556,333,333,584,584,584,611,
     975,722,722,722,722,667,611,778,722,278,556,722,611,833,722,778,667,778,722,667,611,722,667,944,667,667,611,333,278,333,584,556,
     333,556,611,556,611,556,333,611,611,278,278,556,278,889,611,611,611,611,389,556,333,611,556,778,556,556,500,389,280,389,584],
];

/// Largura do texto em pontos. Acentos medem como a letra sem acento.
pub fn largura(t: &str, tamanho: f32, letra: Letra) -> f32 {
    let base = |v: u8| match v {
        32..=126 => v,
        0xC0..=0xC6 => b'A',
        0xC7 => b'C',
        0xC8..=0xCB => b'E',
        0xCC..=0xCF => b'I',
        0xD1 => b'N',
        0xD2..=0xD6 | 0xD8 => b'O',
        0xD9..=0xDC => b'U',
        0xE0..=0xE5 => b'a',
        0xE7 => b'c',
        0xE8..=0xEB => b'e',
        0xEC..=0xEF => b'i',
        0xF1 => b'n',
        0xF2..=0xF6 | 0xF8 => b'o',
        0xF9..=0xFC => b'u',
        0x91 | 0x92 | 0x82 | 0xAA | 0xBA => b'\'',
        0x85 | 0x97 | 0x99 => b'M',
        0xA0 => b' ',
        _ => b'0',
    };
    win_ansi(t).map(|v| LARGURAS[letra as usize][base(v) as usize - 32] as f32).sum::<f32>() * tamanho / 1000.
}

/// Quebra o texto em linhas que cabem em `max` pontos. Palavra maior que a linha é cortada.
pub fn linhas(t: &str, tamanho: f32, letra: Letra, max: f32) -> Vec<String> {
    let mut v = vec![];
    for par in t.lines() {
        let mut l = String::new();
        for p in par.split_whitespace() {
            let junto = if l.is_empty() { p.to_string() } else { format!("{l} {p}") };
            if largura(&junto, tamanho, letra) <= max {
                l = junto;
                continue;
            }
            if !l.is_empty() {
                v.push(std::mem::take(&mut l));
            }
            for c in p.chars() {
                l.push(c);
                if largura(&l, tamanho, letra) > max && l.chars().count() > 1 {
                    l.pop();
                    v.push(std::mem::replace(&mut l, c.to_string()));
                }
            }
        }
        v.push(l);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tabela_aponta_para_os_objetos() {
        let mut p = Pdf::novo(vec![]).unwrap();
        let f = p.imagem(&Imagem::Rgb { w: 2, h: 2, px: &[255, 0, 0, 0, 255, 0, 0, 0, 255, 9, 9, 9] }).unwrap();
        let g = p.imagem(&Imagem::PretoEBranco { w: 9, h: 1, px: &[0xAA, 0x80] }).unwrap();
        for _ in 0..2 {
            let mut q = Pagina::nova(A4);
            q.figura(f, 10., 10., 100., 100.);
            q.figura(g, 10., 120., 100., 10.);
            q.texto(10., 200., 12., Letra::Negrito, [0, 0, 0], "Ação (1) \\ – fim 漢");
            p.pagina(q).unwrap();
        }
        let b = p.fim("Relatório").unwrap();
        // Um caractere por byte, para as posições da tabela valerem no texto.
        let t: String = b.iter().map(|c| if c.is_ascii() { *c as char } else { '.' }).collect();
        let x: usize = t.rsplit("startxref\n").next().unwrap().lines().next().unwrap().parse().unwrap();
        assert!(t[x..].starts_with("xref\n0 12\n"), "5 fixos, 2 figuras e 2 por página: {}", &t[x..x + 12]);
        for (i, l) in t[x..].lines().skip(3).take(11).enumerate() {
            let onde: usize = l[..10].parse().unwrap();
            assert!(t[onde..].starts_with(&format!("{} 0 obj", i + 1)), "objeto {}", i + 1);
            assert_eq!(l.len() + 1, 20, "cada linha da tabela tem 20 bytes");
        }
        assert!(t.contains("/Count 2"));
    }

    #[test]
    fn recusa_o_que_nao_da() {
        assert!(Pdf::novo(vec![]).unwrap().fim("").is_err());
        let mut p = Pdf::novo(vec![]).unwrap();
        assert!(p.imagem(&Imagem::Rgb { w: 2, h: 2, px: &[0; 11] }).is_err());
        assert!(p.imagem(&Imagem::Jpeg(b"\xFF\xD8\xFF\xC0")).is_err());
        assert!(p.imagem(&Imagem::Jpeg(b"nada")).is_err());
        assert_eq!(medida_jpeg(&[0xFF, 0xD8, 0xFF, 0xE0, 0, 2, 0xFF, 0xC2, 0, 11, 8, 0, 20, 0, 30, 3]), Some((30, 20, 3)));
    }

    #[test]
    fn quebra_linhas() {
        assert_eq!(linhas("um dois\n\ntrês", 10., Letra::Normal, 500.), ["um dois", "", "três"]);
        for l in linhas(&"palavra ".repeat(40), 10., Letra::Normal, 100.) {
            assert!(largura(&l, 10., Letra::Normal) <= 100. && l.starts_with("palavra"));
        }
        let v = linhas(&"x".repeat(100), 10., Letra::Negrito, 60.);
        assert_eq!(v.concat().len(), 100);
        assert_eq!(largura("ção", 10., Letra::Normal), largura("cao", 10., Letra::Normal));
    }
}
