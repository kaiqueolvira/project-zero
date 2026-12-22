use std::fmt;

/// Falha de leitura, com a posição do arquivo onde ela aconteceu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Erro {
    pub posicao: usize,
    pub motivo: &'static str,
}

impl fmt::Display for Erro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (posição 0x{:X})", self.motivo, self.posicao)
    }
}

impl std::error::Error for Erro {}

/// Cursor little-endian que confere limites em toda leitura.
pub(crate) struct Leitor<'a> {
    dados: &'a [u8],
    posicao: usize,
}

impl<'a> Leitor<'a> {
    pub fn em(dados: &'a [u8], posicao: usize) -> Self {
        Self { dados, posicao }
    }

    pub fn erro(&self, motivo: &'static str) -> Erro {
        Erro {
            posicao: self.posicao,
            motivo,
        }
    }

    pub fn posicao(&self) -> usize {
        self.posicao
    }

    pub fn voltar_para(&mut self, posicao: usize) {
        self.posicao = posicao;
    }

    pub fn acabou(&self) -> bool {
        self.posicao >= self.dados.len()
    }

    pub fn bytes(&mut self, quantidade: usize) -> Result<&'a [u8], Erro> {
        let trecho = self
            .posicao
            .checked_add(quantidade)
            .and_then(|fim| self.dados.get(self.posicao..fim))
            .ok_or_else(|| self.erro("dados terminam antes do esperado"))?;
        self.posicao += quantidade;
        Ok(trecho)
    }

    fn fixo<const N: usize>(&mut self) -> Result<[u8; N], Erro> {
        let mut saida = [0; N];
        saida.copy_from_slice(self.bytes(N)?);
        Ok(saida)
    }

    pub fn u16(&mut self) -> Result<u16, Erro> {
        self.fixo().map(u16::from_le_bytes)
    }

    pub fn u32(&mut self) -> Result<u32, Erro> {
        self.fixo().map(u32::from_le_bytes)
    }

    pub fn u64(&mut self) -> Result<u64, Erro> {
        self.fixo().map(u64::from_le_bytes)
    }
}
