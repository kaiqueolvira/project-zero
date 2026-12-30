//! De onde vem o som: arquivos decodificados em Rust (symphonia), o que só o Windows sabe
//! abrir (Media Foundation), CD de áudio e silêncio (vídeo mudo).

use std::fs::File;
use std::path::Path;

use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{CODEC_TYPE_NULL, Decoder, DecoderOptions};
use symphonia::core::errors::Error;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use symphonia::core::units::TimeBase;

use crate::dsp::Quadro;

pub trait Fonte: Send {
    fn taxa(&self) -> u32;
    /// Segundos; 0 quando não dá para saber.
    fn duracao(&self) -> f64;
    /// Acrescenta mais um pedaço em `sai`. `false` quando acabou.
    fn ler(&mut self, sai: &mut Vec<Quadro>) -> bool;
    /// Vai para o segundo pedido, exato.
    fn ir(&mut self, secs: f64);
}

/// Junta `canais` intercalados em estéreo (ordem do Windows: FL FR FC LFE BL BR SL SR).
pub fn para_estereo(ent: &[f32], canais: usize, sai: &mut Vec<Quadro>) {
    const M: f32 = 0.707;
    match canais {
        0 => {}
        1 => sai.extend(ent.iter().map(|v| [*v, *v])),
        2 => sai.extend(ent.chunks_exact(2).map(|c| [c[0], c[1]])),
        n => sai.extend(ent.chunks_exact(n).map(|c| {
            let v = |i: usize| c.get(i).copied().unwrap_or(0.0);
            let (l, r) = match n {
                3 => (v(0) + M * v(2), v(1) + M * v(2)),
                4 => (v(0) + M * v(2), v(1) + M * v(3)),
                5 => (v(0) + M * v(2) + M * v(3), v(1) + M * v(2) + M * v(4)),
                _ => (v(0) + M * v(2) + M * v(4) + M * v(6), v(1) + M * v(2) + M * v(5) + M * v(7)),
            };
            [l * 0.6, r * 0.6]
        })),
    }
}

// ---------------------------------------------------------------- arquivos em Rust

pub struct SomArquivo {
    formato: Box<dyn FormatReader>,
    dec: Box<dyn Decoder>,
    trilha: u32,
    taxa: u32,
    base: Option<TimeBase>,
    duracao: f64,
    /// Depois de `ir`: joga fora o que vem antes deste segundo.
    alvo: Option<f64>,
    /// Quadros de enchimento no começo e total útil (marca `iTunSMPB` dos m4a).
    folga: Option<(u64, u64)>,
    /// Próximo quadro, contado do começo do arquivo (com o enchimento).
    quadro: u64,
}

impl SomArquivo {
    pub fn abrir(p: &Path) -> Result<Self, String> {
        let arq = File::open(p).map_err(|e| e.to_string())?;
        let mss = MediaSourceStream::new(Box::new(arq), Default::default());
        let mut dica = Hint::new();
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        dica.with_extension(&ext);
        let op = FormatOptions { enable_gapless: true, ..Default::default() };
        let formato = symphonia::default::get_probe()
            .format(&dica, mss, &op, &MetadataOptions::default())
            .map_err(|e| e.to_string())?
            .format;
        let t = formato.tracks().iter().find(|t| t.codec_params.codec != CODEC_TYPE_NULL && t.codec_params.sample_rate.is_some());
        let t = t.ok_or("sem faixa de áudio")?;
        let dec = symphonia::default::get_codecs()
            .make(&t.codec_params, &DecoderOptions::default())
            .map_err(|e| e.to_string())?;
        let taxa = t.codec_params.sample_rate.unwrap_or(44100);
        let base = t.codec_params.time_base;
        let duracao = base
            .zip(t.codec_params.n_frames)
            .map(|(b, n)| b.calc_time(n))
            .map(|t| t.seconds as f64 + t.frac)
            .unwrap_or(0.0);
        let folga = if matches!(ext.as_str(), "m4a" | "mp4") { itunsmpb(p) } else { None };
        let duracao = folga.map(|(_, n)| n as f64 / taxa as f64).unwrap_or(duracao);
        let trilha = t.id;
        let mut s = SomArquivo { formato, dec, trilha, taxa, base, duracao, alvo: None, folga, quadro: 0 };
        // Confere que dá para decodificar de verdade antes de dizer que abriu.
        let mut teste = Vec::new();
        while teste.is_empty() {
            if !s.pacote(&mut teste) {
                return Err("nenhum som pôde ser lido".into());
            }
        }
        s.ir(0.0);
        Ok(s)
    }

    fn pacote(&mut self, sai: &mut Vec<Quadro>) -> bool {
        let mut erros = 0;
        loop {
            let pk = match self.formato.next_packet() {
                Ok(p) => p,
                Err(Error::ResetRequired) => {
                    self.dec.reset();
                    continue;
                }
                Err(_) => return false,
            };
            if pk.track_id() != self.trilha {
                continue;
            }
            let quando = self.base.map(|b| b.calc_time(pk.ts())).map(|t| t.seconds as f64 + t.frac).unwrap_or(0.0);
            let d = match self.dec.decode(&pk) {
                Ok(d) => d,
                Err(Error::DecodeError(_)) if erros < 64 => {
                    erros += 1;
                    continue;
                }
                Err(_) => return false,
            };
            let spec = *d.spec();
            self.taxa = spec.rate;
            let mut b = SampleBuffer::<f32>::new(d.capacity() as u64, spec);
            b.copy_interleaved_ref(d);
            let antes = sai.len();
            para_estereo(b.samples(), spec.channels.count(), sai);
            let n = sai.len() - antes;
            self.quadro = (quando * self.taxa as f64).round() as u64;
            // Recorta o que vem antes do ponto pedido e o enchimento do codificador.
            let pre = self.folga.map(|(p, _)| p).unwrap_or(0);
            let ini = pre + self.alvo.map(|a| (a * self.taxa as f64).round() as u64).unwrap_or(0);
            let cortar = ini.saturating_sub(self.quadro).min(n as u64) as usize;
            sai.drain(antes..antes + cortar);
            if let Some((p, total)) = self.folga {
                let fim = p + total;
                let sobra = (self.quadro + n as u64).saturating_sub(fim) as usize;
                let len = sai.len();
                sai.truncate(antes.max(len.saturating_sub(sobra)));
                if self.quadro >= fim {
                    return false;
                }
            }
            if cortar < n {
                self.alvo = None;
            }
            return true;
        }
    }
}

impl Fonte for SomArquivo {
    fn taxa(&self) -> u32 {
        self.taxa
    }
    fn duracao(&self) -> f64 {
        self.duracao
    }
    fn ler(&mut self, sai: &mut Vec<Quadro>) -> bool {
        self.pacote(sai)
    }
    fn ir(&mut self, secs: f64) {
        let secs = if self.duracao > 0.0 { secs.min((self.duracao - 0.01).max(0.0)) } else { secs };
        let pre = self.folga.map(|(p, _)| p as f64 / self.taxa as f64).unwrap_or(0.0);
        // Começa um pouco antes: o MP3 precisa dos quadros anteriores para soar certo.
        let de = (secs + pre - 0.12).max(0.0);
        let r = self.formato.seek(SeekMode::Accurate, SeekTo::Time { time: de.into(), track_id: Some(self.trilha) });
        if let Err(e) = r {
            eprintln!("não deu para ir a {secs:.1} s: {e}");
            return;
        }
        self.dec.reset();
        self.alvo = Some(secs);
    }
}

/// Enchimento e total de amostras gravados pelo iTunes e outros codificadores AAC.
fn itunsmpb(p: &Path) -> Option<(u64, u64)> {
    use lofty::file::AudioFile;
    use lofty::mp4::{AtomData, AtomIdent, Mp4File};
    let mut f = File::open(p).ok()?;
    let m = Mp4File::read_from(&mut f, lofty::config::ParseOptions::new().read_cover_art(false)).ok()?;
    let id = AtomIdent::Freeform { mean: "com.apple.iTunes".into(), name: "iTunSMPB".into() };
    let a = m.ilst()?.get(&id)?;
    let AtomData::UTF8(t) = a.data().next()? else { return None };
    ler_smpb(t)
}

pub fn ler_smpb(t: &str) -> Option<(u64, u64)> {
    let v: Vec<u64> = t.split_whitespace().filter_map(|x| u64::from_str_radix(x, 16).ok()).collect();
    let (pre, total) = (*v.get(1)?, *v.get(3)?);
    (total > 0 && pre < 100_000).then_some((pre, total))
}

// ---------------------------------------------------------------- silêncio e emendas

/// Som de um vídeo: a faixa escolhida seguida de silêncio até o fim da imagem (ou só
/// silêncio, se o vídeo é mudo). Assim o som sempre serve de relógio.
pub struct ComSilencio {
    pub som: Option<Box<dyn Fonte>>,
    pub dur: f64,
    pub feitos: u64,
}

impl Fonte for ComSilencio {
    fn taxa(&self) -> u32 {
        self.som.as_ref().map(|s| s.taxa()).unwrap_or(48000)
    }
    fn duracao(&self) -> f64 {
        self.dur
    }
    fn ler(&mut self, sai: &mut Vec<Quadro>) -> bool {
        let antes = sai.len();
        if let Some(s) = &mut self.som {
            if s.ler(sai) {
                self.feitos += (sai.len() - antes) as u64;
                return true;
            }
        }
        let falta = (self.dur * self.taxa() as f64) as u64;
        if self.feitos >= falta {
            return false;
        }
        let n = (falta - self.feitos).min(4096);
        sai.resize(antes + n as usize, [0.0; 2]);
        self.feitos += n;
        true
    }
    fn ir(&mut self, secs: f64) {
        self.feitos = (secs * self.taxa() as f64) as u64;
        if let Some(s) = &mut self.som {
            s.ir(secs);
        }
    }
}

/// Abre um arquivo de som: primeiro em Rust; se não der, pelo Windows (WMA, Opus, Ogg...).
pub fn abrir(p: &Path) -> Result<Box<dyn Fonte>, String> {
    if let Some((unidade, n)) = crate::cd::caminho(&p.to_string_lossy()) {
        return crate::cd::abrir_faixa(unidade, n);
    }
    let puro = SomArquivo::abrir(p);
    match puro {
        Ok(s) => Ok(Box::new(s)),
        Err(e) => match crate::mf::SomMf::abrir(&p.to_string_lossy(), None) {
            Ok(s) => Ok(Box::new(s)),
            Err(e2) => Err(format!("{e} / {e2}")),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marca_do_itunes() {
        let t = " 00000000 00000840 000001C0 00000000003CD500 00000000 00000000";
        assert_eq!(ler_smpb(t), Some((0x840, 0x3CD500)));
        assert_eq!(ler_smpb("lixo"), None);
    }

    #[test]
    fn cinco_ponto_um_vira_estereo_sem_perder_o_centro() {
        let mut s = Vec::new();
        para_estereo(&[0.0, 0.0, 1.0, 0.0, 0.0, 0.0], 6, &mut s);
        assert_eq!(s.len(), 1);
        assert!(s[0][0] > 0.3 && s[0][0] == s[0][1]);
    }
}
