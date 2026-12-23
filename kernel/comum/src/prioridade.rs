//! Prioridade base de uma thread: classe do processo mais nível da thread (spec K02).
//!
//! Fonte: tabela pública "Scheduling Priorities", do Microsoft Learn.

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Classe {
    Ociosa = 4,
    Abaixo = 6,
    #[default]
    Normal = 8,
    Acima = 10,
    Alta = 13,
    TempoReal = 24,
}

pub const NIVEL_OCIOSO: i32 = -15;
pub const NIVEL_CRITICO: i32 = 15;

impl Classe {
    pub const TODAS: [Classe; 6] =
        [Self::Ociosa, Self::Abaixo, Self::Normal, Self::Acima, Self::Alta, Self::TempoReal];

    /// Classe de um processo novo cujo criador não escolheu outra.
    pub fn do_filho(self) -> Self {
        match self {
            Self::Ociosa | Self::Abaixo => self,
            _ => Self::Normal,
        }
    }
}

/// Nível que vale para um pedido. O Windows aceita também 16 e -16, com o
/// mesmo efeito de 15 e -15, e recusa o resto.
pub fn ajustar_nivel(classe: Classe, nivel: i32) -> Option<i32> {
    let normais = if classe == Classe::TempoReal { -7..=6 } else { -2..=2 };
    match nivel {
        n if normais.contains(&n) => Some(n),
        -16 | NIVEL_OCIOSO => Some(NIVEL_OCIOSO),
        16 | NIVEL_CRITICO => Some(NIVEL_CRITICO),
        _ => None,
    }
}

pub fn base(classe: Classe, nivel: i32) -> u8 {
    let real = classe == Classe::TempoReal;
    match nivel {
        NIVEL_OCIOSO => if real { 16 } else { 1 },
        NIVEL_CRITICO => if real { 31 } else { 15 },
        n => (classe as i32 + n) as u8,
    }
}
