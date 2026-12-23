//! Fila de threads prontas (spec K02).
//!
//! Vale sempre a maior prioridade. Para ninguém passar fome, a thread que espera demais tem a
//! vez, mas nunca duas dessas seguidas enquanto houver outra de prioridade maior.

use alloc::collections::VecDeque;

pub const PRIORIDADES: usize = 32;
/// Pulsos de espera até ganhar a vez.
pub const FOME: u64 = 30;

#[derive(Default)]
pub struct Escala {
    filas: [VecDeque<(u32, u64)>; PRIORIDADES],
    socorro_agora: bool,
}

impl Escala {
    pub fn por(&mut self, id: u32, prioridade: u8, agora: u64) {
        self.filas[usize::from(prioridade).min(PRIORIDADES - 1)].push_back((id, agora));
    }

    pub fn tirar(&mut self, id: u32) {
        self.filas.iter_mut().for_each(|f| f.retain(|x| x.0 != id));
    }

    /// Maior prioridade à espera.
    pub fn maior(&self) -> Option<u8> {
        self.filas.iter().rposition(|f| !f.is_empty()).map(|i| i as u8)
    }

    pub fn proxima(&mut self, agora: u64) -> Option<u32> {
        let maior = usize::from(self.maior()?);
        let faminta = (0..maior)
            .filter_map(|p| self.filas[p].front().map(|x| (x.1, p)))
            .filter(|(desde, _)| agora.saturating_sub(*desde) >= FOME)
            .min();
        let fila = match faminta {
            Some((_, p)) if !self.socorro_agora => {
                self.socorro_agora = true;
                p
            }
            _ => {
                self.socorro_agora = false;
                maior
            }
        };
        self.filas[fila].pop_front().map(|x| x.0)
    }
}
