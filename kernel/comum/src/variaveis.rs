//! Variáveis por thread (spec K05): quais lugares estão em uso e o que cada thread vê neles.
//!
//! O kernel só guarda, por thread, o endereço de um bloco. O resto é do programa: os lugares são de
//! todas as threads, e cada bloco tem um valor por lugar.

/// Lugares que um programa pode pedir, como no Windows.
pub const LUGARES: usize = 1088;

/// Lugares em uso. Cada um conta quantas vezes já foi pedido: um valor guardado antes disso não
/// vale mais, e assim ninguém precisa mexer nos blocos das outras threads.
pub struct Lugares {
    usados: [bool; LUGARES],
    vezes: [u32; LUGARES],
}

impl Default for Lugares {
    fn default() -> Self {
        Self::novo()
    }
}

impl Lugares {
    pub const fn novo() -> Self {
        Lugares { usados: [false; LUGARES], vezes: [1; LUGARES] }
    }

    /// O menor lugar livre.
    pub fn pegar(&mut self) -> Option<usize> {
        let n = self.usados.iter().position(|u| !u)?;
        self.usados[n] = true;
        Some(n)
    }

    /// Falso se o lugar não estava em uso.
    pub fn soltar(&mut self, n: usize) -> bool {
        let Some(u) = self.usados.get_mut(n).filter(|u| **u) else { return false };
        *u = false;
        self.vezes[n] = self.vezes[n].wrapping_add(1).max(1);
        true
    }

    fn vez(&self, n: usize) -> Option<u32> {
        self.vezes.get(n).copied()
    }
}

/// Valores de uma thread. Um bloco todo de zeros está pronto para usar.
#[repr(C)]
pub struct Bloco {
    /// Endereço do próprio bloco, para o programa achá-lo.
    pub eu: u64,
    valores: [u64; LUGARES],
    vezes: [u32; LUGARES],
}

impl Bloco {
    pub const fn novo() -> Self {
        Bloco { eu: 0, valores: [0; LUGARES], vezes: [0; LUGARES] }
    }

    /// `None` se o lugar não existe. Lugar nunca usado por esta thread vale zero.
    pub fn ler(&self, l: &Lugares, n: usize) -> Option<u64> {
        let vez = l.vez(n)?;
        Some(if self.vezes[n] == vez { self.valores[n] } else { 0 })
    }

    /// A thread que pediu um lugar o vê em zero. Nas outras, continua o que elas tiverem posto
    /// enquanto ninguém o usava (medido).
    pub fn zerar(&mut self, n: usize) {
        self.valores[n] = 0;
    }

    /// Falso se o lugar não existe. Como no Windows, não confere se alguém o pediu.
    pub fn por(&mut self, l: &Lugares, n: usize, v: u64) -> bool {
        let Some(vez) = l.vez(n) else { return false };
        (self.valores[n], self.vezes[n]) = (v, vez);
        true
    }
}
