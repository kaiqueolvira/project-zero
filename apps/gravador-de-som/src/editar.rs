//! Cortar e converter. Sempre escreve num arquivo novo; quem chama põe no lugar no fim.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::dsp::{Quadro, Reamostrador};
use crate::fonte;
use crate::formato::{Formato, Qualidade};
use crate::mf::Escritor;

/// Rampa nas emendas (quadros), para o corte não estalar. Não muda a duração.
const RAMPA: u64 = 96;

pub const CANCELADO: &str = "cancelado";

/// O que sobra: `manter` fica com o trecho, senão fica com o que está em volta dele.
pub fn trechos(manter: bool, ini: f64, fim: f64, dur: f64) -> Vec<(f64, f64)> {
    if manter {
        return vec![(ini, fim)];
    }
    let mut v = Vec::new();
    if ini > 0.0 {
        v.push((0.0, ini));
    }
    if fim < dur {
        v.push((fim, f64::INFINITY));
    }
    v
}

/// Leva as marcas para o arquivo cortado; as que caíram fora somem.
pub fn marcas_no_corte(marcas: &[f64], trechos: &[(f64, f64)]) -> Vec<f64> {
    let mut antes = 0.0;
    let mut v = Vec::new();
    for (a, b) in trechos {
        v.extend(marcas.iter().filter(|m| **m >= *a && **m < *b).map(|m| antes + m - a));
        antes += b - a;
    }
    v
}

/// Lê `de` do começo ao fim e grava só os `trechos` (segundos, em ordem) em `para`. Conta as
/// amostras uma a uma, sem confiar nas posições do arquivo. Devolve quantos quadros ficaram.
#[allow(clippy::too_many_arguments)]
pub fn converter(
    de: &Path,
    trechos: &[(f64, f64)],
    para: &Path,
    f: Formato,
    q: Qualidade,
    canais: u16,
    prog: &dyn Fn(f32),
    cancelar: &AtomicBool,
) -> Result<u64, String> {
    let mut s = fonte::abrir(de)?;
    let mut buf: Vec<Quadro> = Vec::new();
    // A taxa certa só é garantida depois do primeiro pedaço (AAC de alta eficiência).
    let mut tem = s.ler(&mut buf);
    let taxa = s.taxa();
    let em_quadros = |t: f64| if t.is_finite() { (t.max(0.0) * taxa as f64).round() as u64 } else { u64::MAX };
    let tr: Vec<(u64, u64)> = trechos.iter().map(|t| (em_quadros(t.0), em_quadros(t.1))).filter(|t| t.1 > t.0).collect();
    let ultimo = tr.last().ok_or("o trecho escolhido está vazio")?.1;
    let total = em_quadros(s.duracao()).min(ultimo).max(1);
    let canais = if canais == 0 { s.canais() } else { canais };
    let mut w = Escritor::novo(para, f, taxa, canais, f.kbps(q))?;
    let mut ream = Reamostrador::new(taxa, w.taxa);
    let (mut pos, mut ficou, mut sai, mut pronto) = (0u64, 0u64, Vec::new(), Vec::new());
    let mut mostrei = 0.0;
    while tem && pos < ultimo {
        if cancelar.load(Ordering::Relaxed) {
            return Err(CANCELADO.into());
        }
        sai.clear();
        let fim_buf = pos + buf.len() as u64;
        for (k, (a, b)) in tr.iter().enumerate() {
            let (i, j) = ((*a).max(pos), (*b).min(fim_buf));
            if i >= j {
                continue;
            }
            for p in i..j {
                let mut g = 1.0f32;
                if k > 0 && p - a < RAMPA {
                    g = (p - a) as f32 / RAMPA as f32;
                }
                if k + 1 < tr.len() && b - p <= RAMPA {
                    g = g.min((b - p) as f32 / RAMPA as f32);
                }
                sai.push(buf[(p - pos) as usize].map(|v| v * g));
            }
        }
        ficou += sai.len() as u64;
        pronto.clear();
        ream.processar(&sai, &mut pronto);
        w.escrever(&pronto)?;
        pos = fim_buf;
        let p = (pos as f64 / total as f64).min(1.0) as f32;
        if p - mostrei > 0.01 {
            mostrei = p;
            prog(p);
        }
        buf.clear();
        tem = s.ler(&mut buf);
    }
    if s.falhou() {
        return Err("o arquivo está danificado no meio; nada foi mudado".into());
    }
    if ficou == 0 {
        return Err("não sobrou nenhum som no trecho escolhido".into());
    }
    pronto.clear();
    ream.fim(&mut pronto);
    w.escrever(&pronto)?;
    w.finalizar()?;
    Ok(ficou)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::tests::{frequencia, seno};
    use std::path::PathBuf;

    pub fn grava(p: &Path, f: Formato, taxa: u32, canais: u16, q: &[Quadro]) {
        let _ = std::fs::remove_file(p);
        let mut w = Escritor::novo(p, f, taxa, canais, 192).unwrap();
        for c in q.chunks(5000) {
            w.escrever(c).unwrap();
        }
        w.finalizar().unwrap();
    }

    fn le(p: &Path) -> (u32, u16, Vec<Quadro>, f64) {
        let mut s = fonte::abrir(p).unwrap();
        let mut v = Vec::new();
        while s.ler(&mut v) {}
        (s.taxa(), s.canais(), v, s.duracao())
    }

    fn conv(de: &Path, tr: &[(f64, f64)], para: &Path, f: Formato, canais: u16) -> Result<u64, String> {
        let _ = std::fs::remove_file(para);
        converter(de, tr, para, f, Qualidade::Melhor, canais, &|_| {}, &AtomicBool::new(false))
    }

    /// Grava e relê cada formato que este Windows oferece, em mono e estéreo.
    #[test]
    fn cada_formato_grava_e_rele() {
        let d = crate::pasta_teste("formatos");
        let tem = crate::mf::disponiveis(&d);
        eprintln!("formatos deste Windows: {tem:?}");
        assert!(tem.contains(&Formato::Wav));
        for f in tem {
            for canais in [1u16, 2] {
                let p = d.join(format!("{canais}.{}", f.ext()));
                let q = seno(440.0, 48000, 4.0, 0.5);
                grava(&p, f, 48000, canais, &q);
                let (taxa, c, v, dur) = le(&p);
                eprintln!("{f:?} pedido {canais} canal(is): saiu {c}, {taxa} Hz, {:.3} s lidos, {dur:.3} s no arquivo, {} bytes", v.len() as f64 / taxa as f64, std::fs::metadata(&p).unwrap().len());
                assert_eq!(taxa, 48000);
                assert!(c == canais || !f.sem_perdas());
                assert!((dur - 4.0).abs() < 0.15 && (v.len() as f64 / 48000.0 - 4.0).abs() < 0.15, "{f:?}: {dur}");
                assert!((frequencia(&v[9600..v.len() - 9600], taxa) - 440.0).abs() < 1.0, "{f:?}");
                if f.sem_perdas() {
                    assert_eq!(v.len(), q.len());
                    assert!(v.iter().zip(&q).all(|(a, b)| (a[0] - b[0]).abs() < 0.0001 && (a[1] - b[1]).abs() < 0.0001), "{f:?} perdeu qualidade");
                }
            }
        }
    }

    /// Som em que cada amostra diz onde está.
    fn escada(n: usize) -> Vec<Quadro> {
        (0..n).map(|i| [((i % 60000) as f32 - 30000.0) / 32768.0; 2]).collect()
    }

    fn escrito(d: &Path, n: usize) -> PathBuf {
        let p = d.join("escada.wav");
        grava(&p, Formato::Wav, 48000, 2, &escada(n));
        p
    }

    #[test]
    fn corte_exato_na_amostra() {
        let d = crate::pasta_teste("corte");
        let de = escrito(&d, 144_000);
        let ref_ = escada(144_000);
        for f in [Formato::Wav, Formato::Flac] {
            let p = d.join(format!("m.{}", f.ext()));
            // Manter de 0,5 a 1,25 s.
            assert_eq!(conv(&de, &trechos(true, 0.5, 1.25, 3.0), &p, f, 0).unwrap(), 36_000);
            assert_eq!(le(&p).2, ref_[24_000..60_000], "{f:?}");
            // Remover o mesmo trecho: só as rampas da emenda mudam.
            assert_eq!(conv(&de, &trechos(false, 0.5, 1.25, 3.0), &p, f, 0).unwrap(), 108_000);
            let v = le(&p).2;
            assert_eq!(v.len(), 108_000);
            assert_eq!(v[..23_900], ref_[..23_900]);
            assert_eq!(v[24_100..], ref_[60_100..]);
            assert_eq!(v[24_000][0], 0.0);
        }
        // Nas pontas não há emenda nem rampa.
        let p = d.join("p.wav");
        conv(&de, &trechos(false, 0.0, 1.0, 3.0), &p, Formato::Wav, 0).unwrap();
        assert_eq!(le(&p).2, ref_[48_000..]);
        assert!(conv(&de, &trechos(false, 0.0, 3.0, 3.0), &p, Formato::Wav, 0).is_err(), "não sobra nada");
        assert!(conv(&de, &[(5.0, 6.0)], &p, Formato::Wav, 0).is_err());
    }

    #[test]
    fn corta_formato_comprimido_e_troca_de_formato() {
        let d = crate::pasta_teste("comp");
        let mut q = seno(500.0, 48000, 2.0, 0.5);
        q.extend(seno(1500.0, 48000, 2.0, 0.5));
        for f in crate::mf::disponiveis(&d) {
            let de = d.join(format!("o.{}", f.ext()));
            grava(&de, f, 48000, 2, &q);
            let p = d.join(format!("c.{}", f.ext()));
            conv(&de, &[(2.2, 3.2)], &p, f, 0).unwrap();
            let (t, _, v, _) = le(&p);
            assert!((v.len() as f64 / t as f64 - 1.0).abs() < 0.15, "{f:?}");
            assert!((frequencia(&v[9600..v.len() - 9600], t) - 1500.0).abs() < 3.0, "{f:?}");
            // Exportar em outro formato, em mono.
            let w = d.join("x.wav");
            conv(&de, &[(0.0, f64::INFINITY)], &w, Formato::Wav, 1).unwrap();
            let (_, c, v, _) = le(&w);
            assert!(c == 1 && (v.len() as f64 / 48000.0 - 4.0).abs() < 0.15, "{f:?}");
        }
    }

    #[test]
    fn taxa_que_o_codificador_nao_aceita_vira_48k() {
        let d = crate::pasta_teste("taxa");
        let de = d.join("t.wav");
        grava(&de, Formato::Wav, 37_000, 1, &seno(300.0, 37_000, 2.0, 0.5));
        let p = d.join("t.m4a");
        conv(&de, &[(0.0, f64::INFINITY)], &p, Formato::M4a, 0).unwrap();
        let (t, _, v, _) = le(&p);
        assert_eq!(t, 48000);
        assert!((v.len() as f64 / 48000.0 - 2.0).abs() < 0.1);
        assert!((frequencia(&v[9600..v.len() - 9600], t) - 300.0).abs() < 1.0);
    }

    #[test]
    fn cancelar_e_marcas() {
        let d = crate::pasta_teste("cancela");
        let de = escrito(&d, 48_000);
        let r = converter(&de, &[(0.0, 1.0)], &d.join("n.wav"), Formato::Wav, Qualidade::Alta, 0, &|_| {}, &AtomicBool::new(true));
        assert_eq!(r.unwrap_err(), CANCELADO);
        let m = [0.5, 2.0, 4.0];
        assert_eq!(marcas_no_corte(&m, &trechos(true, 1.0, 3.0, 5.0)), [1.0]);
        assert_eq!(marcas_no_corte(&m, &trechos(false, 1.0, 3.0, 5.0)), [0.5, 2.0]);
    }

    #[test]
    fn arquivo_que_nao_e_som() {
        let d = crate::pasta_teste("naosom");
        for e in ["mp3", "m4a", "wma", "flac", "wav"] {
            let p = d.join(format!("lixo.{e}"));
            std::fs::write(&p, [7u8; 5000]).unwrap();
            assert!(conv(&p, &[(0.0, 1.0)], &d.join("s.wav"), Formato::Wav, 0).is_err(), "{e}");
        }
    }
}
