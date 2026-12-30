//! WAV próprio: leitura desconfiada (o arquivo pode estar quebrado) e escrita que aguenta queda
//! no meio e passa de 4 GB (vira RF64). É também o formato da gravação em andamento.

use std::fs::{File, OpenOptions};
use std::io::{self, BufReader, Read, Seek, SeekFrom, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;

use crate::dsp::Quadro;
use crate::fonte::{Fonte, para_estereo};

/// Tamanho fixo do cabeçalho que este app escreve (com lugar guardado para o RF64).
pub const CABECALHO: u64 = 80;

fn cabecalho(taxa: u32, canais: u16, dados: u64) -> Vec<u8> {
    let bloco = canais as u32 * 2;
    let grande = dados + CABECALHO > u32::MAX as u64;
    let mut c = Vec::with_capacity(CABECALHO as usize);
    let u = |v: u64| if grande { u32::MAX } else { v as u32 };
    c.extend_from_slice(if grande { b"RF64" } else { b"RIFF" });
    c.extend_from_slice(&u(dados + CABECALHO - 8).to_le_bytes());
    c.extend_from_slice(b"WAVE");
    c.extend_from_slice(if grande { b"ds64" } else { b"JUNK" });
    c.extend_from_slice(&28u32.to_le_bytes());
    let mut ds = [0u8; 28];
    if grande {
        ds[..8].copy_from_slice(&(dados + CABECALHO - 8).to_le_bytes());
        ds[8..16].copy_from_slice(&dados.to_le_bytes());
        ds[16..24].copy_from_slice(&(dados / bloco as u64).to_le_bytes());
    }
    c.extend_from_slice(&ds);
    c.extend_from_slice(b"fmt ");
    c.extend_from_slice(&16u32.to_le_bytes());
    c.extend_from_slice(&1u16.to_le_bytes());
    c.extend_from_slice(&canais.to_le_bytes());
    c.extend_from_slice(&taxa.to_le_bytes());
    c.extend_from_slice(&(taxa * bloco).to_le_bytes());
    c.extend_from_slice(&(bloco as u16).to_le_bytes());
    c.extend_from_slice(&16u16.to_le_bytes());
    c.extend_from_slice(b"data");
    c.extend_from_slice(&u(dados).to_le_bytes());
    c
}

pub struct EscritorWav {
    f: File,
    taxa: u32,
    canais: u16,
    dados: u64,
}

impl EscritorWav {
    /// Outros programas podem ler o arquivo, mas não mexer nele, enquanto está aberto.
    pub fn criar(p: &Path, taxa: u32, canais: u16) -> io::Result<Self> {
        let mut f = OpenOptions::new().write(true).create_new(true).share_mode(1).open(p)?;
        f.write_all(&cabecalho(taxa, canais, 0))?;
        Ok(EscritorWav { f, taxa, canais, dados: 0 })
    }

    /// Amostras intercaladas. Se o disco encher no meio, o que já entrou continua valendo.
    pub fn escrever(&mut self, v: &[i16]) -> io::Result<()> {
        let b: Vec<u8> = v.iter().flat_map(|s| s.to_le_bytes()).collect();
        self.f.write_all(&b)?;
        self.dados += b.len() as u64;
        Ok(())
    }

    pub fn quadros(&self) -> u64 {
        self.dados / (self.canais as u64 * 2)
    }

    pub fn sincronizar(&mut self) -> io::Result<()> {
        self.f.sync_data()
    }

    pub fn finalizar(mut self) -> io::Result<()> {
        self.f.seek(SeekFrom::Start(0))?;
        self.f.write_all(&cabecalho(self.taxa, self.canais, self.dados))?;
        self.f.sync_data()
    }
}

/// Acerta o cabeçalho de uma gravação que parou sem ser fechada. Devolve os quadros dela, ou
/// `None` se o arquivo não é deste app. Dá erro se outra cópia do app ainda está gravando nele.
pub fn reparar(p: &Path) -> io::Result<Option<(u32, u16, u64)>> {
    let mut f = OpenOptions::new().read(true).write(true).share_mode(1).open(p)?;
    let mut c = [0u8; CABECALHO as usize];
    if f.read_exact(&mut c).is_err() || &c[48..52] != b"fmt " || &c[72..76] != b"data" {
        return Ok(None);
    }
    let canais = u16::from_le_bytes([c[58], c[59]]);
    let taxa = u32::from_le_bytes([c[60], c[61], c[62], c[63]]);
    if !(1..=2).contains(&canais) || !(8000..=192_000).contains(&taxa) {
        return Ok(None);
    }
    let bloco = canais as u64 * 2;
    let dados = (f.metadata()?.len() - CABECALHO) / bloco * bloco;
    f.set_len(CABECALHO + dados)?;
    f.seek(SeekFrom::Start(0))?;
    f.write_all(&cabecalho(taxa, canais, dados))?;
    f.sync_data()?;
    Ok(Some((taxa, canais, dados / bloco)))
}

// ---------------------------------------------------------------- leitura

pub struct SomWav {
    f: BufReader<File>,
    taxa: u32,
    canais: usize,
    /// Bytes por amostra e se é ponto flutuante.
    bytes: usize,
    real: bool,
    inicio: u64,
    quadros: u64,
    pos: u64,
    falhou: bool,
}

impl SomWav {
    pub fn abrir(p: &Path) -> Result<SomWav, String> {
        let ruim = || "o arquivo WAV está danificado ou é de um tipo que não conheço".to_string();
        let f = File::open(p).map_err(|e| crate::sistema::erro_disco(&e))?;
        let tam = f.metadata().map_err(|e| crate::sistema::erro_disco(&e))?.len();
        let mut f = BufReader::new(f);
        let mut c = [0u8; 12];
        f.read_exact(&mut c).map_err(|_| ruim())?;
        if !matches!(&c[..4], b"RIFF" | b"RF64") || &c[8..] != b"WAVE" {
            return Err(ruim());
        }
        let mut fmt: Option<(bool, usize, u32, usize)> = None;
        let mut grande = None;
        let mut pos = 12u64;
        // Um arquivo malicioso pode ter milhões de pedaços vazios.
        for _ in 0..4096 {
            let mut h = [0u8; 8];
            f.seek(SeekFrom::Start(pos)).map_err(|_| ruim())?;
            if f.read_exact(&mut h).is_err() {
                break;
            }
            let n = u32::from_le_bytes([h[4], h[5], h[6], h[7]]) as u64;
            pos += 8;
            match &h[..4] {
                b"ds64" if n >= 16 => {
                    let mut d = [0u8; 16];
                    f.read_exact(&mut d).map_err(|_| ruim())?;
                    grande = d[8..].try_into().ok().map(u64::from_le_bytes);
                }
                b"fmt " => {
                    let mut d = [0u8; 40];
                    let k = n.min(40) as usize;
                    if k < 16 {
                        return Err(ruim());
                    }
                    f.read_exact(&mut d[..k]).map_err(|_| ruim())?;
                    let u = |i: usize| u16::from_le_bytes([d[i], d[i + 1]]);
                    let mut tipo = u(0);
                    if tipo == 0xFFFE && k >= 26 {
                        tipo = u(24);
                    }
                    let (canais, bits) = (u(2) as usize, u(14) as usize);
                    let taxa = u32::from_le_bytes([d[4], d[5], d[6], d[7]]);
                    let certo = matches!((tipo, bits), (1, 8 | 16 | 24 | 32) | (3, 32));
                    if !certo || !(1..=8).contains(&canais) || !(1000..=768_000).contains(&taxa) || u(12) as usize != canais * bits / 8 {
                        return Err(ruim());
                    }
                    fmt = Some((tipo == 3, canais, taxa, bits / 8));
                }
                b"data" => {
                    let (real, canais, taxa, bytes) = fmt.ok_or_else(ruim)?;
                    let resto = tam.saturating_sub(pos);
                    // Tamanho 0 ou máximo: quem gravou não chegou a fechar o arquivo.
                    let n = match n {
                        0xFFFF_FFFF => grande.unwrap_or(resto),
                        0 => resto,
                        n => n,
                    };
                    let quadros = n.min(resto) / (canais * bytes) as u64;
                    return Ok(SomWav { f, taxa, canais, bytes, real, inicio: pos, quadros, pos: 0, falhou: false }.no_comeco());
                }
                _ => {}
            }
            pos = pos.checked_add(n + (n & 1)).filter(|p| *p < tam).ok_or_else(ruim)?;
        }
        Err(ruim())
    }

    fn no_comeco(mut self) -> Self {
        self.ir(0.0);
        self
    }
}

impl Fonte for SomWav {
    fn taxa(&self) -> u32 {
        self.taxa
    }
    fn canais(&self) -> u16 {
        self.canais.min(2) as u16
    }
    fn duracao(&self) -> f64 {
        self.quadros as f64 / self.taxa as f64
    }
    fn ler(&mut self, sai: &mut Vec<Quadro>) -> bool {
        let n = (self.quadros - self.pos).min(8192) as usize;
        if n == 0 {
            return false;
        }
        let mut b = vec![0u8; n * self.canais * self.bytes];
        if self.f.read_exact(&mut b).is_err() {
            self.pos = self.quadros;
            self.falhou = true;
            return false;
        }
        let v: Vec<f32> = b
            .chunks_exact(self.bytes)
            .map(|c| match (self.bytes, self.real) {
                (1, _) => (c[0] as f32 - 128.0) / 128.0,
                (2, _) => i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0,
                (3, _) => (i32::from_le_bytes([0, c[0], c[1], c[2]]) >> 8) as f32 / 8_388_608.0,
                (_, false) => i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f32 / 2_147_483_648.0,
                (_, true) => Some(f32::from_le_bytes([c[0], c[1], c[2], c[3]])).filter(|v| v.is_finite()).unwrap_or(0.0).clamp(-8.0, 8.0),
            })
            .collect();
        para_estereo(&v, self.canais, sai);
        self.pos += n as u64;
        true
    }
    fn ir(&mut self, secs: f64) {
        self.pos = ((secs.max(0.0) * self.taxa as f64).round() as u64).min(self.quadros);
        if self.f.seek(SeekFrom::Start(self.inicio + self.pos * (self.canais * self.bytes) as u64)).is_err() {
            self.pos = self.quadros;
            self.falhou = true;
        }
    }
    fn falhou(&self) -> bool {
        self.falhou
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn le(p: &Path) -> Result<Vec<Quadro>, String> {
        let mut s = SomWav::abrir(p)?;
        let mut v = Vec::new();
        while s.ler(&mut v) {}
        Ok(v)
    }

    #[test]
    fn grava_le_e_conserta_o_que_ficou_aberto() {
        let d = crate::pasta_teste("wav");
        let p = d.join("a.wav");
        let mut w = EscritorWav::criar(&p, 48000, 1).unwrap();
        let am: Vec<i16> = (0..5000).map(|i| (i * 7 % 30000) as i16).collect();
        w.escrever(&am).unwrap();
        assert_eq!(w.quadros(), 5000);
        // Enquanto grava, ninguém conserta.
        assert!(reparar(&p).is_err());
        drop(w); // como numa queda: cabeçalho com tamanho zero
        std::fs::OpenOptions::new().append(true).open(&p).unwrap().write_all(&[9]).unwrap(); // meia amostra
        assert_eq!(reparar(&p).unwrap(), Some((48000, 1, 5000)));
        let v = le(&p).unwrap();
        assert_eq!(v.len(), 5000);
        assert!(v.iter().zip(&am).all(|(q, a)| (q[0] * 32768.0).round() as i16 == *a && q[0] == q[1]));
        let mut s = SomWav::abrir(&p).unwrap();
        s.ir(4000.0 / 48000.0);
        let mut v = Vec::new();
        while s.ler(&mut v) {}
        assert_eq!(v.len(), 1000);
    }

    #[test]
    fn cabecalho_acima_de_4_gb() {
        let dados = 5_000_000_000u64;
        let c = cabecalho(48000, 2, dados);
        assert_eq!(c.len() as u64, CABECALHO);
        assert_eq!(&c[..4], b"RF64");
        assert_eq!(u64::from_le_bytes(c[28..36].try_into().unwrap()), dados);
        assert_eq!(&c[76..80], &[255; 4]);
        assert_eq!(cabecalho(48000, 2, 100).len() as u64, CABECALHO);
        // Quem lê acredita no arquivo, não no número escrito.
        let p = crate::pasta_teste("rf64").join("g.wav");
        let mut b = c;
        b.extend_from_slice(&[0; 400]);
        std::fs::write(&p, b).unwrap();
        assert_eq!(le(&p).unwrap().len(), 100);
    }

    #[test]
    fn lixo_nao_derruba() {
        let d = crate::pasta_teste("lixo");
        let p = d.join("l.wav");
        let bom = {
            let mut b = cabecalho(44100, 2, 400);
            b.extend_from_slice(&[1; 400]);
            b
        };
        for corte in 0..bom.len() {
            std::fs::write(&p, &bom[..corte]).unwrap();
            let _ = le(&p);
        }
        // Troca um byte por vez do cabeçalho: pode dar erro, não pode travar nem estourar.
        for i in 0..CABECALHO as usize {
            for v in [0u8, 1, 0x7F, 0xFF] {
                let mut b = bom.clone();
                b[i] = v;
                std::fs::write(&p, &b).unwrap();
                let _ = le(&p);
                let _ = reparar(&p);
            }
        }
        std::fs::write(&p, b"nada disso").unwrap();
        assert!(SomWav::abrir(&p).is_err());
        assert!(SomWav::abrir(&d.join("nao-existe.wav")).is_err());
    }
}
