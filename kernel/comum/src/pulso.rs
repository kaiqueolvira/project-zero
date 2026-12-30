//! Pulso do relógio e os pedidos dos programas por um mais curto (spec K01).
//!
//! O tempo do kernel é contado em partes de 1/1024 s, o pulso mais curto que existe. O pulso comum
//! junta 16 partes, os 15,625 ms do Windows.

use alloc::collections::BTreeMap;

/// Partes de um segundo.
pub const POR_SEGUNDO: u64 = 1024;
/// Partes no pulso de quando ninguém pede outro.
pub const COMUM: u64 = 16;
/// Este número de partes em unidades de 100 ns, para baixo: uma parte não dá um número inteiro.
pub const fn em_100_ns(partes: u64) -> u64 {
    partes * (10_000_000 / 128) / (POR_SEGUNDO / 128)
}

/// Partes que cobrem este tempo, em unidades de 100 ns.
pub fn de_100_ns(t: u64) -> u64 {
    (u128::from(t) * u128::from(POR_SEGUNDO)).div_ceil(10_000_000) as u64
}

/// Valores diferentes que um programa pode manter pedidos.
pub const MAXIMO_PEDIDOS: usize = 32;

/// Partes do pulso que atende um pedido em milissegundos.
fn partes(ms: u32) -> u64 {
    (u64::from(ms) * POR_SEGUNDO / 1000).clamp(1, COMUM)
}

/// Pedidos em vigor: programa e milissegundos, com quantas vezes cada um foi feito.
#[derive(Default)]
pub struct Pedidos(BTreeMap<(u32, u32), u32>);

impl Pedidos {
    pub const fn novo() -> Self {
        Pedidos(BTreeMap::new())
    }

    /// Falso se o pedido não vale.
    pub fn pedir(&mut self, programa: u32, ms: u32) -> bool {
        let vezes = self.0.get(&(programa, ms)).copied().unwrap_or(0);
        if ms == 0 || vezes == u32::MAX || vezes == 0 && self.dele(programa).count() >= MAXIMO_PEDIDOS {
            return false;
        }
        self.0.insert((programa, ms), vezes + 1);
        true
    }

    /// Desfaz um pedido do mesmo valor. Falso se não havia.
    pub fn desistir(&mut self, programa: u32, ms: u32) -> bool {
        let Some(vezes) = self.0.get_mut(&(programa, ms)) else { return false };
        *vezes -= 1;
        if *vezes == 0 {
            self.0.remove(&(programa, ms));
        }
        true
    }

    /// Esquece tudo o que um programa encerrado pediu.
    pub fn acabou(&mut self, programa: u32) {
        self.0.retain(|(p, _), _| *p != programa);
    }

    fn dele(&self, programa: u32) -> impl Iterator<Item = u32> + '_ {
        self.0.range((programa, 0)..=(programa, u32::MAX)).map(|((_, ms), _)| *ms)
    }

    /// Partes do pulso do sistema: o menor pedido de todos.
    pub fn atual(&self) -> u64 {
        self.0.keys().map(|(_, ms)| partes(*ms)).min().unwrap_or(COMUM)
    }

    /// Prazo de uma espera do programa. Quem não pediu nada continua no ritmo do pulso comum,
    /// mesmo que outro programa tenha acelerado o relógio.
    pub fn prazo(&self, programa: u32, prazo: u64) -> u64 {
        if self.dele(programa).any(|ms| partes(ms) < COMUM) {
            return prazo;
        }
        prazo.checked_next_multiple_of(COMUM).unwrap_or(u64::MAX)
    }
}

/// Quanto a hora avança em um pulso de `pulso` partes, com `passaram` partes ainda não contadas.
/// Ela só para em múltiplos do pulso, também logo depois de ele mudar de tamanho.
pub fn avanco(agora: u64, passaram: u64, pulso: u64) -> u64 {
    ((agora + passaram) / pulso * pulso).saturating_sub(agora)
}
