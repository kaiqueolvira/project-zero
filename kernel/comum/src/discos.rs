//! Comandos e respostas dos discos NVMe e SATA (spec D03), sem tocar no hardware.

use crate::PAGINA;

pub const SETOR: u64 = 512;

fn n16(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}
fn n64(b: &[u8], i: usize) -> u64 {
    core::array::from_fn::<_, 4, _>(|k| u64::from(n16(b, i + k * 2)) << (k * 16)).iter().sum()
}

/// O que se quer do disco. `Guardar` só termina com tudo o que já foi gravado a salvo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pedido {
    Ler { setor: u64, onde: u64, bytes: u32 },
    Gravar { setor: u64, onde: u64, bytes: u32 },
    Guardar,
}

impl Pedido {
    /// O mesmo pedido em um disco que começa `n` setores adiante.
    pub fn a_partir_de(self, n: u64) -> Self {
        match self {
            Pedido::Guardar => self,
            Pedido::Ler { setor, onde, bytes } => Pedido::Ler { setor: setor + n, onde, bytes },
            Pedido::Gravar { setor, onde, bytes } => Pedido::Gravar { setor: setor + n, onde, bytes },
        }
    }

    /// Falso se o pedido passa do fim do disco ou não é feito de setores inteiros.
    pub fn cabe(self, setores: u64) -> bool {
        match self {
            Pedido::Guardar => true,
            Pedido::Ler { setor, onde, bytes } | Pedido::Gravar { setor, onde, bytes } => {
                let b = u64::from(bytes);
                let n = b / SETOR;
                b > 0
                    && b.is_multiple_of(SETOR)
                    // Os dois tipos de disco só aceitam memória em posição múltipla de 4.
                    && onde.is_multiple_of(4)
                    && setor.checked_add(n).is_some_and(|f| f <= setores)
            }
        }
    }
}

pub mod nvme {
    use super::*;

    /// Comando de 64 bytes, em números de 32 bits.
    pub type Comando = [u32; 16];

    /// Páginas que cabem na lista de um pedido, além da primeira.
    pub const NA_LISTA: usize = PAGINA as usize / 8;

    fn comando(codigo: u8, numero: u16, espaco: u32, dados: (u64, u64), extras: [u32; 3]) -> Comando {
        let mut c = [0; 16];
        c[0] = u32::from(codigo) | u32::from(numero) << 16;
        c[1] = espaco;
        for (i, e) in [dados.0, dados.1].into_iter().enumerate() {
            c[6 + i * 2] = e as u32;
            c[7 + i * 2] = (e >> 32) as u32;
        }
        c[10..13].copy_from_slice(&extras);
        c
    }

    /// Descrição do controlador (`qual` 1), de um espaço (0) ou a lista de espaços ativos (2).
    pub fn identificar(numero: u16, qual: u8, espaco: u32, onde: u64) -> Comando {
        comando(6, numero, espaco, (onde, 0), [qual.into(), 0, 0])
    }
    /// Fila 1 de respostas, com a interrupção 0.
    pub fn criar_respostas(numero: u16, itens: u16, onde: u64) -> Comando {
        comando(5, numero, 0, (onde, 0), [u32::from(itens - 1) << 16 | 1, 3, 0])
    }
    /// Fila 1 de pedidos, que responde na fila 1.
    pub fn criar_pedidos(numero: u16, itens: u16, onde: u64) -> Comando {
        comando(1, numero, 0, (onde, 0), [u32::from(itens - 1) << 16 | 1, 1 << 16 | 1, 0])
    }

    /// `lista` é uma página física, preenchida por `por(posição, endereço)` se o pedido usar mais de duas.
    pub fn pedir(numero: u16, espaco: u32, p: Pedido, lista: u64, mut por: impl FnMut(usize, u64)) -> Comando {
        let (codigo, setor, onde, bytes) = match p {
            Pedido::Guardar => return comando(0, numero, espaco, (0, 0), [0; 3]),
            Pedido::Gravar { setor, onde, bytes } => (1, setor, onde, bytes),
            Pedido::Ler { setor, onde, bytes } => (2, setor, onde, bytes),
        };
        let fim = onde + u64::from(bytes);
        let segunda = onde / PAGINA * PAGINA + PAGINA;
        let resto = (segunda..fim).step_by(PAGINA as usize);
        let segundo = match resto.clone().count() {
            0 => 0,
            1 => segunda,
            _ => {
                resto.enumerate().for_each(|(i, e)| por(i, e));
                lista
            }
        };
        let n = u64::from(bytes) / SETOR;
        comando(codigo, numero, espaco, (onde, segundo), [setor as u32, (setor >> 32) as u32, n as u32 - 1])
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Controlador {
        /// Maior pedido, em bytes, para páginas mínimas de 4 KiB.
        pub maior: u64,
        /// Guarda gravações em memória própria até receber `Guardar`.
        pub adia: bool,
    }

    pub fn controlador(b: &[u8; 4096]) -> Controlador {
        // Zero quer dizer sem limite; o nosso é o da lista de uma página.
        let nosso = NA_LISTA as u64 * PAGINA;
        let maior = match b[77] {
            0 => nosso,
            n => 1u64.checked_shl(12 + u32::from(n)).unwrap_or(nosso).min(nosso),
        };
        Controlador { maior, adia: b[525] & 1 != 0 }
    }

    /// Setores do espaço, se eles forem de 512 bytes e sem dados extras.
    pub fn espaco(b: &[u8; 4096]) -> Option<u64> {
        // Com mais de 16 formatos, dois bits a mais dizem qual está em uso.
        let f = usize::from(b[26] & 15 | b[26] >> 1 & 0x30);
        let formato = 128 + f * 4;
        let simples = n16(b, formato) == 0 && b[formato + 2] == 9;
        Some(n64(b, 0)).filter(|n| simples && *n > 0)
    }
}

pub mod sata {
    use super::*;

    /// Começo do comando, de 20 bytes, em números de 32 bits.
    pub type Comando = [u32; 5];

    fn comando(codigo: u8, setor: u64, n: u16) -> Comando {
        let s = |i: u32| (setor >> (i * 8) & 0xff) as u32;
        [
            0x8027 | u32::from(codigo) << 16,
            s(0) | s(1) << 8 | s(2) << 16 | 0x40 << 24,
            s(3) | s(4) << 8 | s(5) << 16,
            n.into(),
            0,
        ]
    }

    pub fn identificar() -> Comando {
        let mut c = comando(0xec, 0, 0);
        c[1] = 0;
        c
    }

    pub fn pedir(p: Pedido) -> Comando {
        match p {
            Pedido::Guardar => comando(0xea, 0, 0),
            Pedido::Ler { setor, bytes, .. } => comando(0x25, setor, (bytes / 512) as u16),
            Pedido::Gravar { setor, bytes, .. } => comando(0x35, setor, (bytes / 512) as u16),
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Descricao {
        pub setores: u64,
        pub adia: bool,
    }

    /// Nada se o disco não usa endereços de 48 bits ou setores de 512 bytes.
    pub fn descricao(b: &[u8; 512]) -> Option<Descricao> {
        let p = |i: usize| n16(b, i * 2);
        let (sabe, ligado) = (p(83), p(85));
        // Só valem as palavras que dizem ser válidas; a 106 fala do tamanho do setor.
        if sabe & 0xc400 != 0x4400 || p(106) & 0xd000 == 0x5000 {
            return None;
        }
        let setores = n64(b, 200);
        (setores > 0 && setores < 1 << 48).then_some(Descricao { setores, adia: ligado & 1 << 5 != 0 })
    }
}
