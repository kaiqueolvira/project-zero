//! Últimos acontecimentos do kernel (spec K12), em um anel que esquece os mais antigos.

pub const NASCEU_PROCESSO: u16 = 1;
pub const ACABOU_PROCESSO: u16 = 2;
pub const NASCEU_THREAD: u16 = 3;
pub const ACABOU_THREAD: u16 = 4;
/// Código da falha e instrução.
pub const FALHA_DE_PROGRAMA: u16 = 5;
pub const FALHA_DO_KERNEL: u16 = 6;
pub const FALHA_DE_DISCO: u16 = 7;
/// Anotado por um programa.
pub const NOTA: u16 = 8;
/// Muito frequentes: só entram se alguém pedir.
pub const TROCA_DE_THREAD: u16 = 9;
pub const CHAMADA: u16 = 10;
/// Tipos anotados desde o início, um bit para cada.
pub const DE_SEMPRE: u32 = 0x1fe;
pub const TODOS: u32 = 0x7fe;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Evento {
    /// Centenas de nanossegundos desde que o kernel começou.
    pub hora: u64,
    pub tipo: u16,
    pub processador: u16,
    pub processo: u32,
    pub a: u64,
    pub b: u64,
}

pub const BYTES: usize = 32;

impl Evento {
    pub fn bytes(&self) -> [u8; BYTES] {
        let mut b = [0; BYTES];
        b[..8].copy_from_slice(&self.hora.to_le_bytes());
        b[8..10].copy_from_slice(&self.tipo.to_le_bytes());
        b[10..12].copy_from_slice(&self.processador.to_le_bytes());
        b[12..16].copy_from_slice(&self.processo.to_le_bytes());
        b[16..24].copy_from_slice(&self.a.to_le_bytes());
        b[24..].copy_from_slice(&self.b.to_le_bytes());
        b
    }
}

pub struct Rastro<const N: usize> {
    itens: [Evento; N],
    /// Quantos já passaram por aqui.
    total: u64,
    pub quais: u32,
}

impl<const N: usize> Rastro<N> {
    pub const fn novo() -> Self {
        const VAZIO: Evento = Evento { hora: 0, tipo: 0, processador: 0, processo: 0, a: 0, b: 0 };
        Rastro { itens: [VAZIO; N], total: 0, quais: DE_SEMPRE }
    }

    pub fn quer(&self, tipo: u16) -> bool {
        self.quais >> tipo & 1 != 0
    }

    pub fn anotar(&mut self, e: Evento) {
        self.itens[(self.total % N as u64) as usize] = e;
        self.total += 1;
    }

    /// O número do primeiro que ainda existe a partir de `n`, e eles em ordem.
    pub fn desde(&self, n: u64) -> (u64, impl ExactSizeIterator<Item = &Evento>) {
        let n = n.clamp(self.total.saturating_sub(N as u64), self.total);
        (n, (0..(self.total - n) as usize).map(move |i| &self.itens[((n + i as u64) % N as u64) as usize]))
    }
}

impl<const N: usize> Default for Rastro<N> {
    fn default() -> Self {
        Self::novo()
    }
}
