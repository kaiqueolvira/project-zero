//! Fila de threads prontas (spec K02).
//!
//! Vale sempre a maior prioridade. Para ninguém passar fome, a thread que espera demais tem a
//! vez, mas nunca duas dessas seguidas enquanto houver outra de prioridade maior.

use alloc::collections::VecDeque;

pub const PRIORIDADES: usize = 32;
/// Espera até ganhar a vez, em partes de 1/1024 s. No Windows, medimos de 2,4 a 2,5 segundos.
pub const FOME: u64 = 156 * crate::pulso::COMUM;
/// Acima disto ficam as prioridades de tempo real, que o socorro nunca interrompe.
const MAIOR_COMUM: usize = 15;

#[derive(Default)]
pub struct Escala {
    filas: [VecDeque<(u32, u64)>; PRIORIDADES],
    socorro_agora: bool,
    /// Alguém entrou na fila desde a última vez que se olhou.
    pub novas: bool,
}

impl Escala {
    pub fn por(&mut self, id: u32, prioridade: u8, agora: u64) {
        self.filas[usize::from(prioridade).min(PRIORIDADES - 1)].push_back((id, agora));
        self.novas = true;
    }

    /// Volta ao começo da fila quem foi interrompido antes de gastar a sua vez.
    pub fn devolver(&mut self, id: u32, prioridade: u8, agora: u64) {
        self.filas[usize::from(prioridade).min(PRIORIDADES - 1)].push_front((id, agora));
        self.novas = true;
    }

    pub fn tirar(&mut self, id: u32) {
        self.filas.iter_mut().for_each(|f| f.retain(|x| x.0 != id));
    }

    /// Muda a prioridade de quem está pronto. Quem não está na fila só muda ao voltar a ela.
    pub fn mudar(&mut self, id: u32, prioridade: u8, agora: u64) {
        if self.filas.iter().flatten().any(|x| x.0 == id) {
            self.tirar(id);
            self.por(id, prioridade, agora);
        }
    }

    /// Threads prontas, da maior prioridade para a menor.
    pub fn prontas(&self) -> impl Iterator<Item = (u32, u8)> + '_ {
        self.filas.iter().enumerate().rev().flat_map(|(p, f)| f.iter().map(move |x| (x.0, p as u8)))
    }

    /// Maior prioridade à espera, entre as threads que podem rodar aqui.
    pub fn maior(&self, pode: impl Fn(u32) -> bool) -> Option<u8> {
        self.prontas().find(|x| pode(x.0)).map(|x| x.1)
    }

    pub fn proxima(&mut self, agora: u64, pode: impl Fn(u32) -> bool) -> Option<u32> {
        let maior = usize::from(self.maior(&pode)?);
        let faminta = (0..maior)
            .filter(|_| maior <= MAIOR_COMUM)
            .filter_map(|p| self.filas[p].iter().find(|x| pode(x.0)).map(|x| (x.1, p)))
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
        let i = self.filas[fila].iter().position(|x| pode(x.0))?;
        self.filas[fila].remove(i).map(|x| x.0)
    }
}
