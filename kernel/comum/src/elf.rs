//! Leitor de ELF64, o formato do nosso kernel e dos nossos programas de teste.
//!
//! Só aceita executável de endereço fixo, para x86-64, com trechos alinhados à página.

use crate::PAGINA;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Erro {
    Curto,
    NaoEElf,
    TipoNaoAceito,
    TrechoInvalido,
    TrechoDesalinhado,
    TrechoSobreposto,
    ForaDaFaixa,
    GravavelEExecutavel,
    SemTrechos,
    EntradaInvalida,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trecho<'a> {
    pub endereco: u64,
    /// Pode ser maior que `dados`; o resto é zerado.
    pub tamanho: u64,
    pub dados: &'a [u8],
    pub gravavel: bool,
    pub executavel: bool,
}

impl Trecho<'_> {
    pub fn paginas(&self) -> u64 {
        self.tamanho.div_ceil(PAGINA)
    }
}

#[derive(Debug)]
pub struct Elf<'a> {
    bytes: &'a [u8],
    pub entrada: u64,
    tabela: usize,
    total: usize,
}

fn campo<const N: usize>(b: &[u8], pos: usize) -> Result<[u8; N], Erro> {
    let fim = pos.checked_add(N).ok_or(Erro::Curto)?;
    b.get(pos..fim).and_then(|s| s.try_into().ok()).ok_or(Erro::Curto)
}
fn u16_em(b: &[u8], pos: usize) -> Result<u16, Erro> {
    campo(b, pos).map(u16::from_le_bytes)
}
fn u32_em(b: &[u8], pos: usize) -> Result<u32, Erro> {
    campo(b, pos).map(u32::from_le_bytes)
}
fn u64_em(b: &[u8], pos: usize) -> Result<u64, Erro> {
    campo(b, pos).map(u64::from_le_bytes)
}

const TAMANHO_ITEM: usize = 56;

impl<'a> Elf<'a> {
    /// Confere o arquivo inteiro. Todo trecho precisa caber em `minimo..=maximo`.
    pub fn ler(bytes: &'a [u8], minimo: u64, maximo: u64) -> Result<Self, Erro> {
        if bytes.get(..4) != Some(b"\x7fELF") {
            return Err(Erro::NaoEElf);
        }
        // 64 bits, ordem de bytes baixa primeiro, executável de endereço fixo, x86-64.
        if campo::<2>(bytes, 4)? != [2, 1] || u16_em(bytes, 16)? != 2 || u16_em(bytes, 18)? != 62 {
            return Err(Erro::TipoNaoAceito);
        }
        if u16_em(bytes, 54)? as usize != TAMANHO_ITEM {
            return Err(Erro::TipoNaoAceito);
        }
        let elf = Elf {
            bytes,
            entrada: u64_em(bytes, 24)?,
            tabela: usize::try_from(u64_em(bytes, 32)?).map_err(|_| Erro::Curto)?,
            total: u16_em(bytes, 56)? as usize,
        };
        let mut algum = false;
        let mut entrada_ok = false;
        for i in 0..elf.total {
            let Some(t) = elf.item(i)? else { continue };
            algum = true;
            let fim = t.endereco + (t.tamanho - 1);
            if t.endereco < minimo || fim > maximo {
                return Err(Erro::ForaDaFaixa);
            }
            entrada_ok |= t.executavel && (t.endereco..=fim).contains(&elf.entrada);
            for j in 0..i {
                let Some(o) = elf.item(j)? else { continue };
                let fim_o = o.endereco + (o.tamanho - 1);
                if t.endereco / PAGINA <= fim_o / PAGINA && o.endereco / PAGINA <= fim / PAGINA {
                    return Err(Erro::TrechoSobreposto);
                }
            }
        }
        if !algum {
            return Err(Erro::SemTrechos);
        }
        if !entrada_ok {
            return Err(Erro::EntradaInvalida);
        }
        Ok(elf)
    }

    /// Os trechos a carregar, já conferidos por `ler`.
    pub fn trechos(&self) -> impl Iterator<Item = Trecho<'a>> + '_ {
        (0..self.total).filter_map(|i| self.item(i).ok().flatten())
    }

    fn item(&self, i: usize) -> Result<Option<Trecho<'a>>, Erro> {
        let b = self.bytes;
        let p = i
            .checked_mul(TAMANHO_ITEM)
            .and_then(|d| self.tabela.checked_add(d))
            .ok_or(Erro::Curto)?;
        let tipo = u32_em(b, p)?;
        let opcoes = u32_em(b, p + 4)?;
        let posicao = u64_em(b, p + 8)?;
        let endereco = u64_em(b, p + 16)?;
        let no_arquivo = u64_em(b, p + 32)?;
        let tamanho = u64_em(b, p + 40)?;
        // Tipo 1 é "carregar"; trecho vazio não ocupa nada.
        if tipo != 1 || tamanho == 0 {
            return Ok(None);
        }
        if no_arquivo > tamanho || endereco.checked_add(tamanho - 1).is_none() {
            return Err(Erro::TrechoInvalido);
        }
        if endereco % PAGINA != 0 {
            return Err(Erro::TrechoDesalinhado);
        }
        let (gravavel, executavel) = (opcoes & 2 != 0, opcoes & 1 != 0);
        if gravavel && executavel {
            return Err(Erro::GravavelEExecutavel);
        }
        let inicio = usize::try_from(posicao).map_err(|_| Erro::Curto)?;
        let n = usize::try_from(no_arquivo).map_err(|_| Erro::Curto)?;
        let fim = inicio.checked_add(n).ok_or(Erro::Curto)?;
        let dados = b.get(inicio..fim).ok_or(Erro::Curto)?;
        Ok(Some(Trecho { endereco, tamanho, dados, gravavel, executavel }))
    }
}
