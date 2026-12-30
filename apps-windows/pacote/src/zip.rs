//! ZIP simples: sem senha, sem ZIP64 e sem vários volumes. Tudo na memória, com limites.

use flate2::Compression;
use flate2::read::{DeflateDecoder, DeflateEncoder};
use std::io::Read;

const MAX_ITENS: usize = 20_000;

#[derive(Debug, Clone)]
struct Item {
    nome: String,
    metodo: u16,
    senha: bool,
    crc: u32,
    comprimido: usize,
    tamanho: usize,
    onde: usize,
}

pub struct Zip {
    b: Vec<u8>,
    itens: Vec<Item>,
}

fn u16_em(b: &[u8], p: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(p..p.checked_add(2)?)?.try_into().ok()?))
}
fn u32_em(b: &[u8], p: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(p..p.checked_add(4)?)?.try_into().ok()?))
}

impl Zip {
    pub fn abrir(b: Vec<u8>) -> Result<Zip, String> {
        let ruim = || "O arquivo está incompleto ou estragado.".to_string();
        // O fim do diretório fica nos últimos 64 KB (depois dele só cabe um comentário).
        let de = b.len().saturating_sub(65_557);
        let fim = (de..b.len().saturating_sub(21)).rev().find(|p| b[*p..].starts_with(b"PK\x05\x06")).ok_or_else(ruim)?;
        let n = u16_em(&b, fim + 10).ok_or_else(ruim)? as usize;
        let mut p = u32_em(&b, fim + 16).ok_or_else(ruim)? as usize;
        if n == 0xFFFF || p == 0xFFFF_FFFF {
            return Err("O arquivo é grande demais para este app.".into());
        }
        if n > MAX_ITENS {
            return Err("O arquivo tem itens demais.".into());
        }
        let mut itens = Vec::with_capacity(n);
        for _ in 0..n {
            let ler = || -> Option<(Item, usize)> {
                if !b.get(p..)?.starts_with(b"PK\x01\x02") {
                    return None;
                }
                let nl = u16_em(&b, p + 28)? as usize;
                let pula = nl + u16_em(&b, p + 30)? as usize + u16_em(&b, p + 32)? as usize;
                let nome = String::from_utf8_lossy(b.get(p + 46..p + 46 + nl)?).replace('\\', "/");
                let i = Item {
                    nome: nome.trim_start_matches('/').to_string(),
                    senha: u16_em(&b, p + 8)? & 1 != 0,
                    metodo: u16_em(&b, p + 10)?,
                    crc: u32_em(&b, p + 16)?,
                    comprimido: u32_em(&b, p + 20)? as usize,
                    tamanho: u32_em(&b, p + 24)? as usize,
                    onde: u32_em(&b, p + 42)? as usize,
                };
                Some((i, p + 46 + pula))
            };
            let (i, q) = ler().ok_or_else(ruim)?;
            itens.push(i);
            p = q;
        }
        Ok(Zip { b, itens })
    }

    pub fn nomes(&self) -> impl Iterator<Item = &str> {
        self.itens.iter().map(|i| i.nome.as_str())
    }

    pub fn tem(&self, nome: &str) -> bool {
        self.acha(nome).is_some()
    }

    fn acha(&self, nome: &str) -> Option<&Item> {
        let nome = nome.trim_start_matches('/');
        self.itens.iter().find(|i| i.nome.eq_ignore_ascii_case(nome))
    }

    /// O conteúdo de um item, com no máximo `limite` bytes depois de aberto. A soma de controle é
    /// conferida.
    pub fn ler(&self, nome: &str, limite: usize) -> Result<Vec<u8>, String> {
        let i = self.acha(nome).ok_or_else(|| format!("Falta uma parte do arquivo: {nome}."))?;
        let ruim = || format!("Uma parte do arquivo está estragada: {nome}.");
        if i.senha {
            return Err("O arquivo tem senha.".into());
        }
        if i.tamanho > limite {
            return Err(format!("Uma parte do arquivo é grande demais: {nome}."));
        }
        let ini = (|| {
            if !self.b.get(i.onde..)?.starts_with(b"PK\x03\x04") {
                return None;
            }
            Some(i.onde + 30 + u16_em(&self.b, i.onde + 26)? as usize + u16_em(&self.b, i.onde + 28)? as usize)
        })()
        .ok_or_else(ruim)?;
        let dados = ini.checked_add(i.comprimido).and_then(|f| self.b.get(ini..f)).ok_or_else(ruim)?;
        let v = match i.metodo {
            0 => dados.to_vec(),
            8 => {
                // Um byte a mais que o anunciado basta para notar um arquivo mentiroso.
                let mut v = Vec::with_capacity(i.tamanho.min(1 << 20));
                DeflateDecoder::new(dados).take(i.tamanho as u64 + 1).read_to_end(&mut v).map_err(|_| ruim())?;
                v
            }
            _ => return Err("O arquivo usa uma compactação que este app não conhece.".into()),
        };
        if v.len() != i.tamanho || crc32(&v) != i.crc { Err(ruim()) } else { Ok(v) }
    }
}

pub fn crc32(b: &[u8]) -> u32 {
    let mut c = flate2::Crc::new();
    c.update(b);
    c.sum()
}

/// Monta um ZIP. Os itens saem na ordem em que entram.
#[derive(Default)]
pub struct Escritor {
    b: Vec<u8>,
    dir: Vec<u8>,
    n: usize,
}

impl Escritor {
    pub fn novo() -> Escritor {
        Escritor::default()
    }

    /// `comprimir: false` guarda como está (o `mimetype` do ODT exige; JPEG e PNG não encolhem).
    pub fn por(&mut self, nome: &str, dados: &[u8], comprimir: bool) -> Result<(), String> {
        let grande = || "O arquivo ficaria grande demais.".to_string();
        let mut v = vec![];
        if comprimir {
            DeflateEncoder::new(dados, Compression::default()).read_to_end(&mut v).map_err(|e| e.to_string())?;
        }
        let comprimir = comprimir && v.len() < dados.len();
        let corpo: &[u8] = if comprimir { &v } else { dados };
        let onde = u32::try_from(self.b.len()).map_err(|_| grande())?;
        let (nc, nt) = (u32::try_from(corpo.len()).map_err(|_| grande())?, u32::try_from(dados.len()).map_err(|_| grande())?);
        if self.n >= MAX_ITENS || nome.len() > 60_000 || self.b.len() + corpo.len() > u32::MAX as usize - (1 << 24) {
            return Err(grande());
        }
        // Do campo "versão necessária" até o tamanho do nome extra: igual nos dois cabeçalhos.
        let mut c = vec![20, 0];
        c.extend(0x0800u16.to_le_bytes()); // nome em UTF-8
        c.extend(if comprimir { 8u16 } else { 0 }.to_le_bytes());
        c.extend([0, 0, 0x21, 0]); // 1º/1/1980: a data não conta nada de quem gravou
        c.extend(crc32(dados).to_le_bytes());
        c.extend(nc.to_le_bytes());
        c.extend(nt.to_le_bytes());
        c.extend((nome.len() as u16).to_le_bytes());
        c.extend([0, 0]);
        self.b.extend(b"PK\x03\x04");
        self.b.extend(&c);
        self.b.extend(nome.as_bytes());
        self.b.extend(corpo);
        self.dir.extend(b"PK\x01\x02\x14\0");
        self.dir.extend(&c);
        self.dir.extend([0; 10]);
        self.dir.extend(onde.to_le_bytes());
        self.dir.extend(nome.as_bytes());
        self.n += 1;
        Ok(())
    }

    pub fn fim(mut self) -> Vec<u8> {
        let (onde, tam, n) = (self.b.len() as u32, self.dir.len() as u32, self.n as u16);
        self.b.append(&mut self.dir);
        self.b.extend(b"PK\x05\x06\0\0\0\0");
        self.b.extend(n.to_le_bytes());
        self.b.extend(n.to_le_bytes());
        self.b.extend(tam.to_le_bytes());
        self.b.extend(onde.to_le_bytes());
        self.b.extend([0, 0]);
        self.b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exemplo() -> Vec<u8> {
        let mut e = Escritor::novo();
        e.por("mimetype", b"application/teste", false).unwrap();
        e.por("pasta/coração.xml", "olá ".repeat(500).as_bytes(), true).unwrap();
        e.por("vazio", b"", true).unwrap();
        e.fim()
    }

    #[test]
    fn grava_e_le_de_volta() {
        let b = exemplo();
        assert_eq!(&b[30..38], b"mimetype", "o primeiro item fica sem compactar logo no começo");
        assert!(b.len() < 700);
        let z = Zip::abrir(b).unwrap();
        assert_eq!(z.nomes().collect::<Vec<_>>(), ["mimetype", "pasta/coração.xml", "vazio"]);
        assert_eq!(z.ler("/Pasta/coração.xml", 1 << 20).unwrap(), "olá ".repeat(500).as_bytes());
        assert_eq!(z.ler("vazio", 0).unwrap(), b"");
        assert!(z.tem("MIMETYPE") && !z.tem("outro"));
        assert!(z.ler("outro", 10).is_err());
    }

    #[test]
    fn respeita_limite_e_nota_mentira() {
        let b = exemplo();
        assert!(Zip::abrir(b.clone()).unwrap().ler("pasta/coração.xml", 100).unwrap_err().contains("grande demais"));
        // Diz que o item aberto tem 10 bytes: não pode devolver mais nem aceitar.
        let mut m = b.clone();
        let p = m.windows(4).rposition(|j| j == b"PK\x01\x02").unwrap();
        let p2 = m[..p].windows(4).rposition(|j| j == b"PK\x01\x02").unwrap();
        m[p2 + 24..p2 + 28].copy_from_slice(&10u32.to_le_bytes());
        assert!(Zip::abrir(m).unwrap().ler("pasta/coração.xml", 1 << 20).is_err());
        let mut t = b.clone();
        t[40] ^= 1; // dentro do mimetype
        assert!(Zip::abrir(t).unwrap().ler("mimetype", 100).is_err());
    }

    #[test]
    fn lixo_nao_derruba() {
        let b = exemplo();
        assert!(Zip::abrir(vec![]).is_err());
        assert!(Zip::abrir(b"nada disso".to_vec()).is_err());
        for i in 0..b.len() {
            let mut m = b.clone();
            m[i] = m[i].wrapping_add(0x7F);
            for v in [m, b[..i].to_vec()] {
                if let Ok(z) = Zip::abrir(v) {
                    for n in z.nomes().map(String::from).collect::<Vec<_>>() {
                        let _ = z.ler(&n, 1 << 16);
                    }
                }
            }
        }
    }
}
