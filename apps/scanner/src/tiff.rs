//! TIFF de várias páginas (a crate `image` só grava uma). Aperto LZW, que todo programa lê;
//! preto e branco sai com 1 bit por ponto. Escreve página a página, sem juntar tudo na memória.

use crate::folha::{Cor, Folha};
use std::io::{Seek, SeekFrom, Write};

/// Tabela do LZW: cada casa guarda (prefixo << 8 | byte) << 12 | código.
struct Lzw {
    tabela: Vec<u32>,
    sai: Vec<u8>,
    resto: u32,
    n: u32,
}

const CASAS: usize = 1 << 13;
const VAZIA: u32 = u32::MAX;
const LIMPA: u32 = 256;
const FIM: u32 = 257;

impl Lzw {
    fn poe(&mut self, codigo: u32, bits: u32) {
        self.resto = self.resto << bits | codigo;
        self.n += bits;
        while self.n >= 8 {
            self.n -= 8;
            self.sai.push((self.resto >> self.n) as u8);
        }
        self.resto &= (1 << self.n) - 1;
    }

    fn aperta(dados: &[u8]) -> Vec<u8> {
        let mut z = Lzw { tabela: vec![VAZIA; CASAS], sai: Vec::with_capacity(dados.len() / 2 + 16), resto: 0, n: 0 };
        let (mut bits, mut livre) = (9, 258u32);
        z.poe(LIMPA, bits);
        let mut it = dados.iter();
        if let Some(b) = it.next() {
            let mut prefixo = *b as u32;
            for b in it {
                let chave = prefixo << 8 | *b as u32;
                let mut casa = (chave.wrapping_mul(0x9E37_79B1) >> 19) as usize;
                let achou = loop {
                    match z.tabela[casa] {
                        VAZIA => break None,
                        v if v >> 12 == chave => break Some(v & 0xFFF),
                        _ => casa = (casa + 1) % CASAS,
                    }
                };
                if let Some(c) = achou {
                    prefixo = c;
                    continue;
                }
                z.poe(prefixo, bits);
                z.tabela[casa] = chave << 12 | livre;
                livre += 1;
                if livre == 4094 {
                    z.poe(LIMPA, bits);
                    z.tabela.fill(VAZIA);
                    (bits, livre) = (9, 258);
                } else if livre == 1 << bits {
                    bits += 1;
                }
                prefixo = *b as u32;
            }
            z.poe(prefixo, bits);
            // Quem lê ainda soma uma entrada depois deste código.
            livre += 1;
            if livre == 1 << bits && bits < 12 {
                bits += 1;
            }
        }
        z.poe(FIM, bits);
        if z.n > 0 {
            z.sai.push((z.resto << (8 - z.n)) as u8);
        }
        z.sai
    }
}

pub struct Tiff<W: Write + Seek> {
    s: W,
    pos: u64,
    /// Onde está escrito o endereço da próxima página.
    elo: u64,
    n: u16,
    total: u16,
}

const LINHAS: usize = 128;

impl<W: Write + Seek> Tiff<W> {
    pub fn novo(s: W, total: usize) -> Result<Tiff<W>, String> {
        let total = u16::try_from(total).map_err(|_| "São páginas demais para um arquivo TIFF.")?;
        let mut t = Tiff { s, pos: 0, elo: 4, n: 0, total };
        t.poe(b"II*\0\0\0\0\0")?;
        Ok(t)
    }
    fn poe(&mut self, b: &[u8]) -> Result<(), String> {
        self.pos += b.len() as u64;
        if self.pos > u32::MAX as u64 {
            return Err("O TIFF passaria de 4 GB, o máximo do formato. Salve em PDF ou em partes.".into());
        }
        self.s.write_all(b).map_err(|e| crate::arq::erro_disco(&e))
    }
    fn par(&mut self) -> Result<(), String> {
        if self.pos % 2 == 1 { self.poe(&[0]) } else { Ok(()) }
    }

    pub fn pagina(&mut self, f: &Folha, dpi: (f32, f32)) -> Result<(), String> {
        let c = f.cor.canais();
        let (dados, linha) = match f.cor {
            Cor::Pb => (std::borrow::Cow::Owned(f.bits()), (f.w as usize).div_ceil(8)),
            _ => (std::borrow::Cow::Borrowed(&f.px[..]), f.w as usize * c),
        };
        let (mut onde, mut quanto) = (vec![], vec![]);
        for faixa in dados.chunks(linha * LINHAS) {
            let mut b = faixa.to_vec();
            if f.cor != Cor::Pb {
                // Guarda a diferença para o ponto da esquerda: aperta bem mais.
                for l in b.chunks_exact_mut(linha) {
                    for i in (c..linha).rev() {
                        l[i] = l[i].wrapping_sub(l[i - c]);
                    }
                }
            }
            let z = Lzw::aperta(&b);
            onde.push(self.pos as u32);
            quanto.push(z.len() as u32);
            self.poe(&z)?;
        }
        self.par()?;

        let longos = |v: &[u32]| v.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>();
        let curtos = |v: &[u16]| v.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>();
        let razao = |v: f32| longos(&[(v.clamp(1., 100_000.) * 100.).round() as u32, 100]);
        let (cores, bits) = (f.cor == Cor::Cores, if f.cor == Cor::Pb { 1u16 } else { 8 });
        const C: u16 = 3;
        const L: u16 = 4;
        const R: u16 = 5;
        // (etiqueta, tipo, bytes)
        let mut campos: Vec<(u16, u16, Vec<u8>)> = vec![
            (254, L, longos(&[2])),
            (256, L, longos(&[f.w])),
            (257, L, longos(&[f.h])),
            (258, C, curtos(&vec![bits; c])),
            (259, C, curtos(&[5])),
            (262, C, curtos(&[if cores { 2 } else { 1 }])),
            (273, L, longos(&onde)),
            (277, C, curtos(&[c as u16])),
            (278, L, longos(&[LINHAS as u32])),
            (279, L, longos(&quanto)),
            (282, R, razao(dpi.0)),
            (283, R, razao(dpi.1)),
            (284, C, curtos(&[1])),
            (296, C, curtos(&[2])),
            (297, C, curtos(&[self.n, self.total])),
        ];
        if f.cor != Cor::Pb {
            campos.push((317, C, curtos(&[2])));
        }
        // Os valores que não cabem em 4 bytes vão antes da lista.
        let mut lista = curtos(&[campos.len() as u16]);
        for (etiqueta, tipo, v) in campos {
            let n = v.len() as u32 / match tipo {
                C => 2,
                L => 4,
                _ => 8,
            };
            lista.extend(curtos(&[etiqueta, tipo]));
            lista.extend(longos(&[n]));
            if v.len() <= 4 {
                let mut q = v;
                q.resize(4, 0);
                lista.extend(q);
            } else {
                lista.extend(longos(&[self.pos as u32]));
                self.poe(&v)?;
                self.par()?;
            }
        }
        let aqui = self.pos;
        let proximo = self.pos + lista.len() as u64;
        lista.extend(longos(&[0]));
        self.poe(&lista)?;
        let erro = |e: std::io::Error| crate::arq::erro_disco(&e);
        self.s.seek(SeekFrom::Start(self.elo)).map_err(erro)?;
        self.s.write_all(&(aqui as u32).to_le_bytes()).map_err(erro)?;
        self.s.seek(SeekFrom::Start(self.pos)).map_err(erro)?;
        self.elo = proximo;
        self.n += 1;
        Ok(())
    }

    pub fn fim(mut self) -> Result<W, String> {
        self.s.flush().map_err(|e| crate::arq::erro_disco(&e))?;
        Ok(self.s)
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::teste::folha;
    use image::ImageDecoder;
    use std::io::Cursor;

    /// Lê todas as páginas: o leitor só olha a primeira, então o começo aponta para cada uma.
    pub fn le_tudo(b: &[u8]) -> Vec<(u32, u32, image::ColorType, Vec<u8>)> {
        let u32_ = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
        let (mut v, mut p) = (vec![], u32_(4));
        while p != 0 {
            assert_eq!(p % 2, 0);
            let mut c = b.to_vec();
            c[4..8].copy_from_slice(&p.to_le_bytes());
            let d = image::codecs::tiff::TiffDecoder::new(Cursor::new(c)).unwrap();
            let (w, h) = d.dimensions();
            let cor = d.color_type();
            let mut px = vec![0; d.total_bytes() as usize];
            d.read_image(&mut px).unwrap();
            v.push((w, h, cor, px));
            let n = u16::from_le_bytes([b[p as usize], b[p as usize + 1]]) as usize;
            p = u32_(p as usize + 2 + n * 12);
        }
        v
    }

    #[test]
    fn varias_paginas_voltam_iguais() {
        let v = [folha(300, 400, Cor::Cores), folha(257, 129, Cor::Cinza), folha(1, 1, Cor::Cores), folha(70, 300, Cor::Pb)];
        let mut t = Tiff::novo(Cursor::new(vec![]), v.len()).unwrap();
        for f in &v {
            t.pagina(f, (300., 150.)).unwrap();
        }
        let l = le_tudo(&t.fim().unwrap().into_inner());
        assert_eq!(l.len(), 4);
        for (f, (w, h, _, px)) in v.iter().zip(&l) {
            assert_eq!((f.w, f.h), (*w, *h));
            if f.cor == Cor::Pb && px.len() != f.px.len() {
                assert_eq!(*px, f.bits());
            } else {
                assert_eq!(*px, f.px, "{:?}", f.cor);
            }
        }
    }

    #[test]
    fn lzw_com_a_tabela_cheia() {
        // Ruído enche a tabela muitas vezes; liso faz sequências compridas.
        let mut s = 7u32;
        let ruido: Vec<u8> = (0..200 * 500).map(|_| {
            s = s.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (s >> 16) as u8
        }).collect();
        for (px, w) in [(ruido, 200), (vec![255; 100_000], 200)] {
            let f = Folha { w, h: px.len() as u32 / w, cor: Cor::Cinza, px };
            let mut t = Tiff::novo(Cursor::new(vec![]), 1).unwrap();
            t.pagina(&f, (200., 200.)).unwrap();
            assert_eq!(le_tudo(&t.fim().unwrap().into_inner())[0].3, f.px);
        }
        // Todos os tamanhos perto das trocas de largura do código.
        for n in (250..262).chain(505..520).chain(1015..1030) {
            let mut s = 1u32;
            let px: Vec<u8> = (0..n).map(|_| { s = s.wrapping_mul(1_103_515_245).wrapping_add(12_345); (s >> 16) as u8 }).collect();
            let f = Folha { w: n, h: 1, cor: Cor::Cinza, px };
            let mut t = Tiff::novo(Cursor::new(vec![]), 1).unwrap();
            t.pagina(&f, (200., 200.)).unwrap();
            assert_eq!(le_tudo(&t.fim().unwrap().into_inner())[0].3, f.px, "{n}");
        }
    }
}
