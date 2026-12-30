//! O documento no meio do caminho entre RTF (o que o editor fala), DOCX e ODT.
//! Medidas em twips (1/1440 de polegada).

use std::collections::BTreeSet;
use std::rc::Rc;

/// O que um arquivo tem e nós não guardamos, em português, sem repetir.
pub type Perdas = BTreeSet<&'static str>;

#[derive(Clone, PartialEq, Debug)]
pub struct Letra {
    pub fonte: Rc<str>,
    /// Meios pontos (22 = 11 pt).
    pub tam: u32,
    pub negrito: bool,
    pub italico: bool,
    pub sublinhado: bool,
    pub riscado: bool,
    /// 1 sobrescrito, -1 subscrito.
    pub pos: i8,
    pub cor: Option<[u8; 3]>,
    pub realce: Option<[u8; 3]>,
    pub link: Option<Rc<str>>,
}

impl Default for Letra {
    fn default() -> Self {
        Letra {
            fonte: "Calibri".into(),
            tam: 22,
            negrito: false,
            italico: false,
            sublinhado: false,
            riscado: false,
            pos: 0,
            cor: None,
            realce: None,
            link: None,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Imagem {
    /// Um PNG ou JPEG inteiro.
    pub b: Rc<[u8]>,
    pub jpeg: bool,
    pub w: i32,
    pub h: i32,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Item {
    /// Texto sem quebras; o tabulador vai como "\t".
    Texto(Letra, String),
    Quebra,
    Imagem(Imagem),
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Alinha {
    #[default]
    Esquerda,
    Centro,
    Direita,
    Justo,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Linha {
    /// Em 240 avos de linha (240 = simples).
    Vezes(i32),
    Exata(i32),
    Minima(i32),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Marca {
    Bolinha,
    Numero,
    Letra,
    LetraGrande,
    Romano,
    RomanoGrande,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lista {
    pub marca: Marca,
    /// Número deste item (não vale para bolinha).
    pub numero: u32,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Paragrafo {
    pub alinha: Alinha,
    pub esq: i32,
    pub dir: i32,
    /// Da primeira linha, em relação a `esq`.
    pub primeira: i32,
    pub antes: i32,
    pub depois: i32,
    pub linha: Linha,
    pub lista: Option<Lista>,
    /// Posição e tipo (0 esquerda, 1 centro, 2 direita, 3 decimal).
    pub tabs: Vec<(i32, u8)>,
    pub nova_pagina: bool,
    pub itens: Vec<Item>,
}

impl Default for Paragrafo {
    fn default() -> Self {
        Paragrafo {
            alinha: Alinha::Esquerda,
            esq: 0,
            dir: 0,
            primeira: 0,
            antes: 0,
            depois: 0,
            linha: Linha::Vezes(240),
            lista: None,
            tabs: vec![],
            nova_pagina: false,
            itens: vec![],
        }
    }
}

impl Paragrafo {
    pub fn texto(&self) -> String {
        self.itens
            .iter()
            .map(|i| match i {
                Item::Texto(_, t) => t.as_str(),
                Item::Quebra => "\n",
                Item::Imagem(_) => "",
            })
            .collect()
    }

    /// Junta pedaços vizinhos com a mesma letra e tira os vazios.
    pub fn enxuga(&mut self) {
        let mut v: Vec<Item> = Vec::with_capacity(self.itens.len());
        for i in self.itens.drain(..) {
            match (&i, v.last_mut()) {
                (Item::Texto(_, t), _) if t.is_empty() => {}
                (Item::Texto(l, t), Some(Item::Texto(l2, t2))) if l == l2 => t2.push_str(t),
                _ => v.push(i),
            }
        }
        self.itens = v;
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Celula {
    pub larg: i32,
    pub pars: Vec<Paragrafo>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Bloco {
    Par(Paragrafo),
    /// Linhas de células.
    Tabela(Vec<Vec<Celula>>),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Papel {
    pub w: i32,
    pub h: i32,
    pub esq: i32,
    pub dir: i32,
    pub cima: i32,
    pub baixo: i32,
}

pub const A4: (i32, i32) = (11906, 16838);

impl Default for Papel {
    /// A4 com as margens do WordPad.
    fn default() -> Self {
        Papel { w: A4.0, h: A4.1, esq: 1800, dir: 1800, cima: 1440, baixo: 1440 }
    }
}

impl Papel {
    /// Medidas vindas de arquivo: só valem se sobrar espaço para o texto.
    pub fn conferido(self) -> Papel {
        let p = self;
        let folga = |t: i32, a: i32, b: i32| (1440..=60_000).contains(&t) && a >= 0 && b >= 0 && a < t && b < t && t - a - b >= 720;
        if folga(p.w, p.esq, p.dir) && folga(p.h, p.cima, p.baixo) { p } else { Papel::default() }
    }
    pub fn util(&self) -> i32 {
        self.w - self.esq - self.dir
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Doc {
    pub papel: Papel,
    pub blocos: Vec<Bloco>,
}

impl Doc {
    /// Só as letras e os números, para conferir que nada sumiu numa conversão.
    pub fn essencia(&self) -> String {
        let mut s = String::new();
        self.cada_par(&mut |p| s.extend(p.texto().chars().filter(|c| c.is_alphanumeric())));
        s
    }

    pub fn imagens(&self) -> usize {
        let mut n = 0;
        self.cada_par(&mut |p| n += p.itens.iter().filter(|i| matches!(i, Item::Imagem(_))).count());
        n
    }

    pub fn cada_par<'a>(&'a self, f: &mut dyn FnMut(&'a Paragrafo)) {
        for b in &self.blocos {
            match b {
                Bloco::Par(p) => f(p),
                Bloco::Tabela(t) => t.iter().flatten().flat_map(|c| &c.pars).for_each(&mut *f),
            }
        }
    }
}

/// "PNG", "JPEG" ou nada: olha o começo do arquivo, não o nome.
pub fn tipo_imagem(b: &[u8]) -> Option<bool> {
    if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some(true)
    } else if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(false)
    } else {
        None
    }
}

/// PNG ou JPEG como está; BMP e GIF viram PNG.
pub fn normaliza_imagem(b: &[u8]) -> Option<(Rc<[u8]>, bool)> {
    if let Some(j) = tipo_imagem(b) {
        return Some((b.into(), j));
    }
    let mut l = image::ImageReader::new(std::io::Cursor::new(b)).with_guessed_format().ok()?;
    let mut lim = image::Limits::default();
    lim.max_image_width = Some(20_000);
    lim.max_image_height = Some(20_000);
    lim.max_alloc = Some(256 << 20);
    l.limits(lim);
    let mut v = std::io::Cursor::new(vec![]);
    l.decode().ok()?.write_to(&mut v, image::ImageFormat::Png).ok()?;
    Some((v.into_inner().into(), false))
}

/// Largura e altura em pontos da imagem, sem abri-la inteira.
pub fn medida_imagem(b: &[u8]) -> Option<(u32, u32)> {
    let (w, h) = image::ImageReader::new(std::io::Cursor::new(b)).with_guessed_format().ok()?.into_dimensions().ok()?;
    (w > 0 && h > 0).then_some((w, h))
}

/// O número de um item escrito como na lista: "3.", "c.", "iii.".
pub fn numero_txt(l: &Lista) -> String {
    let n = l.numero.max(1);
    let letras = |n: u32| {
        let (mut n, mut s) = (n, vec![]);
        while n > 0 {
            n -= 1;
            s.push(b'a' + (n % 26) as u8);
            n /= 26;
        }
        s.iter().rev().map(|b| *b as char).collect::<String>()
    };
    let romano = |mut n: u32| {
        let mut s = String::new();
        if n > 3999 {
            return n.to_string();
        }
        for (v, t) in [
            (1000, "m"),
            (900, "cm"),
            (500, "d"),
            (400, "cd"),
            (100, "c"),
            (90, "xc"),
            (50, "l"),
            (40, "xl"),
            (10, "x"),
            (9, "ix"),
            (5, "v"),
            (4, "iv"),
            (1, "i"),
        ] {
            while n >= v {
                s += t;
                n -= v;
            }
        }
        s
    };
    (match l.marca {
        Marca::Bolinha => return "•".into(),
        Marca::Numero => n.to_string(),
        Marca::Letra => letras(n),
        Marca::LetraGrande => letras(n).to_uppercase(),
        Marca::Romano => romano(n),
        Marca::RomanoGrande => romano(n).to_uppercase(),
    }) + "."
}

#[cfg(test)]
pub mod exemplo {
    use super::*;

    pub const PNG: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0x0D, 0x49, 0x48, 0x44, 0x52, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1F,
        0x15, 0xC4, 0x89, 0, 0, 0, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0xF8, 0xCF, 0xC0, 0xF0, 0x1F, 0, 5, 0, 1, 0xFF, 0x56,
        0xC7, 0x2F, 0x0D, 0, 0, 0, 0, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];

    pub fn par(t: &str) -> Paragrafo {
        let itens = if t.is_empty() { vec![] } else { vec![Item::Texto(Letra::default(), t.into())] };
        Paragrafo { itens, ..Default::default() }
    }

    /// Um pouco de cada coisa que o app sabe guardar.
    pub fn completo() -> Doc {
        let l = Letra::default();
        let t = |l: Letra, s: &str| Item::Texto(l, s.into());
        let titulo = Paragrafo {
            alinha: Alinha::Centro,
            depois: 200,
            itens: vec![t(
                Letra { tam: 40, negrito: true, fonte: "Arial".into(), cor: Some([200, 30, 60]), ..l.clone() },
                "Relatório de ação",
            )],
            ..Default::default()
        };
        let misto = Paragrafo {
            alinha: Alinha::Justo,
            esq: 720,
            dir: 360,
            primeira: -360,
            antes: 120,
            linha: Linha::Vezes(360),
            tabs: vec![(2880, 0), (5760, 2)],
            itens: vec![
                t(l.clone(), "a <b> & \"c\" {d} \\e\t"),
                t(Letra { italico: true, ..l.clone() }, "itálico "),
                t(Letra { sublinhado: true, ..l.clone() }, "sub"),
                t(Letra { riscado: true, ..l.clone() }, "risco"),
                t(Letra { pos: 1, ..l.clone() }, "2"),
                t(Letra { pos: -1, ..l.clone() }, "3"),
                Item::Quebra,
                t(Letra { realce: Some([255, 255, 0]), ..l.clone() }, "漢字 😀 ж"),
                t(Letra { link: Some("https://exemplo.com/a?b=1&c=2".into()), ..l.clone() }, "site"),
            ],
            ..Default::default()
        };
        let lista = |m, n, s: &str| Paragrafo {
            esq: 720,
            primeira: -360,
            lista: Some(Lista { marca: m, numero: n }),
            ..par(s)
        };
        let cel = |s: &str| Celula { larg: 2000, pars: vec![par(s)] };
        Doc {
            papel: Papel { w: 12240, h: 15840, esq: 1000, dir: 1100, cima: 1200, baixo: 1300 },
            blocos: vec![
                Bloco::Par(titulo),
                Bloco::Par(misto),
                Bloco::Par(lista(Marca::Bolinha, 1, "um")),
                Bloco::Par(lista(Marca::Numero, 1, "primeiro")),
                Bloco::Par(lista(Marca::Numero, 2, "segundo")),
                Bloco::Par(par("")),
                Bloco::Tabela(vec![vec![cel("A1"), cel("B1")], vec![cel("A2"), cel("B2")]]),
                Bloco::Par(Paragrafo {
                    nova_pagina: true,
                    itens: vec![Item::Imagem(Imagem { b: PNG.into(), jpeg: false, w: 1440, h: 720 })],
                    ..Default::default()
                }),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeros_de_lista() {
        let n = |marca, numero| numero_txt(&Lista { marca, numero });
        assert_eq!(n(Marca::Numero, 12), "12.");
        assert_eq!([n(Marca::Letra, 1), n(Marca::Letra, 26), n(Marca::Letra, 27), n(Marca::LetraGrande, 28)], ["a.", "z.", "aa.", "AB."]);
        assert_eq!([n(Marca::Romano, 4), n(Marca::RomanoGrande, 1994)], ["iv.", "MCMXCIV."]);
    }

    #[test]
    fn papel_maluco_vira_o_padrao() {
        assert_eq!(Papel { w: 100, ..Default::default() }.conferido(), Papel::default());
        assert_eq!(Papel { esq: i32::MAX, dir: i32::MAX, ..Default::default() }.conferido(), Papel::default());
        let p = exemplo::completo().papel;
        assert_eq!(p.conferido(), p);
    }

    #[test]
    fn imagens() {
        assert_eq!(medida_imagem(exemplo::PNG), Some((1, 1)));
        assert_eq!(tipo_imagem(exemplo::PNG), Some(false));
        assert!(normaliza_imagem(b"nada").is_none());
    }
}
