//! Desenho do som: guarda só o maior e o menor valor de cada pedacinho. A memória tem teto:
//! quando enche, os pedacinhos vizinhos se juntam.

use crate::dsp::Quadro;

const MAX: usize = 1 << 18;

#[derive(Clone)]
pub struct Onda {
    taxa: u32,
    /// Quadros em cada pedacinho.
    por: u32,
    v: Vec<[i8; 2]>,
    ac: [f32; 2],
    n: u32,
    max: usize,
    quadros: u64,
}

impl Onda {
    pub fn nova(taxa: u32) -> Onda {
        Onda { taxa: taxa.max(1), por: (taxa / 200).max(1), v: Vec::new(), ac: [0.0; 2], n: 0, max: MAX, quadros: 0 }
    }

    pub fn somar(&mut self, q: &[Quadro]) {
        for s in q {
            self.ac[0] = self.ac[0].min(s[0]).min(s[1]);
            self.ac[1] = self.ac[1].max(s[0]).max(s[1]);
            self.n += 1;
            if self.n >= self.por {
                self.fechar();
            }
        }
        self.quadros += q.len() as u64;
    }

    fn fechar(&mut self) {
        if self.n == 0 {
            return;
        }
        self.v.push(self.ac.map(|v| (v * 127.0).round().clamp(-127.0, 127.0) as i8));
        (self.ac, self.n) = ([0.0; 2], 0);
        if self.v.len() >= self.max {
            self.v = self.v.chunks(2).map(|c| c.iter().fold([0; 2], |a, b| [a[0].min(b[0]), a[1].max(b[1])])).collect();
            self.v.shrink_to_fit();
            self.por *= 2;
        }
    }

    pub fn acabar(&mut self) {
        self.fechar();
    }

    /// Duração contada de verdade, amostra por amostra.
    pub fn duracao(&self) -> f64 {
        self.quadros as f64 / self.taxa as f64
    }

    /// `n` barras de `ini` a `fim` segundos: (para cima, para baixo), de 0 a 1.
    pub fn barras(&self, ini: f64, fim: f64, n: usize) -> Vec<(f32, f32)> {
        let k = self.taxa as f64 / self.por as f64;
        let em = |i: usize| (ini + (fim - ini) * i as f64 / n as f64) * k;
        (0..n)
            .map(|i| {
                let a = (em(i).max(0.0) as usize).min(self.v.len());
                let b = (em(i + 1).max(0.0).ceil() as usize).clamp(a, self.v.len());
                let m = self.v[a..b].iter().fold([0i8; 2], |a, b| [a[0].min(b[0]), a[1].max(b[1])]);
                (m[1] as f32 / 127.0, -(m[0] as f32) / 127.0)
            })
            .collect()
    }
}

/// Comandos de um `Path` com uma barra a cada 3 px, crescendo do meio para os dois lados.
pub fn comandos(b: &[(f32, f32)], altura: f32) -> String {
    use std::fmt::Write;
    let meio = altura / 2.0;
    let mut s = String::with_capacity(b.len() * 22);
    for (i, (c, d)) in b.iter().enumerate() {
        // A voz costuma ser baixa: a raiz deixa os sons fracos visíveis.
        let h = |v: f32| (v.clamp(0.0, 1.0).powf(0.7) * (meio - 2.0)).max(0.75);
        let _ = write!(s, "M{} {:.1}V{:.1}", i as f32 * 3.0 + 1.5, meio - h(*c), meio + h(*d));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::tests::seno;

    #[test]
    fn barras_seguem_o_som_e_a_memoria_tem_teto() {
        let mut o = Onda::nova(8000);
        o.max = 1000;
        o.somar(&seno(400.0, 8000, 30.0, 0.25));
        o.somar(&seno(400.0, 8000, 30.0, 0.75));
        o.acabar();
        assert!(o.v.len() < 1000, "{}", o.v.len());
        assert!((o.duracao() - 60.0).abs() < 1e-9);
        let b = o.barras(0.0, 60.0, 60);
        assert!(b[..29].iter().all(|v| (v.0 - 0.25).abs() < 0.02 && (v.1 - 0.25).abs() < 0.02));
        assert!(b[31..].iter().all(|v| (v.0 - 0.75).abs() < 0.02));
        assert!(o.barras(55.0, 90.0, 10)[9].0 == 0.0, "depois do fim é silêncio");
        assert_eq!(Onda::nova(48000).barras(0.0, 0.0, 3).len(), 3);
        assert!(comandos(&b, 100.0).starts_with("M1.5 "));
    }
}
