//! Tabela de teclas de atalho (tipo 9).

use crate::leitor::{Erro, Leitor};

/// A tecla é um código virtual; sem esta opção, é um caractere.
pub const TECLA_VIRTUAL: u8 = 1;
pub const COM_SHIFT: u8 = 4;
pub const COM_CONTROL: u8 = 8;
pub const COM_ALT: u8 = 0x10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Acelerador {
    /// Opções acima, sem a marca de fim da tabela.
    pub opcoes: u8,
    pub tecla: u16,
    pub comando: u16,
}

/// A quantidade vem do tamanho do recurso; bytes que sobram são ignorados.
pub fn ler(dados: &[u8]) -> Result<Vec<Acelerador>, Erro> {
    let mut saida = Vec::with_capacity(dados.len() / 8);
    for entrada in dados.as_chunks::<8>().0 {
        let mut l = Leitor::em(entrada, 0);
        saida.push(Acelerador {
            opcoes: l.u16()? as u8 & 0x7F,
            tecla: l.u16()?,
            comando: l.u16()?,
        });
    }
    Ok(saida)
}
