//! Senhas das contas locais (spec S05). O cálculo é o Argon2id da biblioteca RustCrypto; aqui só há
//! o formato guardado e a comparação.
#![no_std]

use argon2::{Algorithm, Argon2, Params, Version};
use core::hint::black_box;

pub use argon2::Block as Bloco;

/// Custo das senhas novas: 19 MiB, duas voltas, uma linha. É o mínimo que a OWASP recomenda.
const MEMORIA: u32 = 19 << 10;
const VOLTAS: u32 = 2;
/// Blocos de 1 KiB que o cálculo usa.
pub const BLOCOS: usize = MEMORIA as usize;

/// Limite nosso, para um pedido não prender quem confere.
pub const MAIOR_SENHA: usize = 512;
const VERSAO: u32 = 1;
/// Versão, memória, voltas e linhas, com 4 bytes cada, o sorteio e o resumo.
pub const TAMANHO: usize = 16 + 16 + 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Falha {
    SenhaGrande,
    /// Os bytes guardados não são de uma senha, ou pedem mais memória do que há.
    Guardado,
}

/// O que se guarda no lugar da senha.
#[derive(Clone, Copy)]
pub struct Guardada([u8; TAMANHO]);

impl Guardada {
    /// `memoria` precisa de `BLOCOS` blocos; o conteúdo não importa.
    pub fn nova(senha: &[u8], sorteio: [u8; 16], memoria: &mut [Bloco]) -> Result<Self, Falha> {
        let mut b = Self::de_ninguem().0;
        b[16..32].copy_from_slice(&sorteio);
        let r = Guardada(b).calcular(senha, memoria)?;
        b[32..].copy_from_slice(&r);
        Ok(Guardada(b))
    }

    /// Para gastar o mesmo tempo quando a conta não existe. Nenhuma senha confere com ela.
    pub fn de_ninguem() -> Self {
        let mut b = [0; TAMANHO];
        for (onde, v) in b.as_chunks_mut::<4>().0.iter_mut().zip([VERSAO, MEMORIA, VOLTAS, 1]) {
            *onde = v.to_le_bytes();
        }
        Guardada(b)
    }

    pub fn ler(b: &[u8]) -> Result<Self, Falha> {
        let g = Guardada(b.try_into().map_err(|_| Falha::Guardado)?);
        let certo = g.numero(0) == VERSAO && g.numero(1) as usize <= BLOCOS && (1..=16).contains(&g.numero(2)) && g.numero(3) == 1;
        if certo { Ok(g) } else { Err(Falha::Guardado) }
    }

    pub fn bytes(&self) -> &[u8; TAMANHO] {
        &self.0
    }

    /// Se a senha é esta. O tempo não depende de quantos bytes do resumo batem.
    pub fn confere(&self, senha: &[u8], memoria: &mut [Bloco]) -> Result<bool, Falha> {
        let r = self.calcular(senha, memoria)?;
        let diferenca = r.iter().zip(&self.0[32..]).fold(0, |d, (a, b)| black_box(d | (a ^ b)));
        // Um resumo de zeros é o de ninguém.
        let ninguem = self.0[32..].iter().fold(0, |d, b| d | b) == 0;
        Ok(black_box(diferenca) == 0 && !ninguem)
    }

    fn numero(&self, i: usize) -> u32 {
        u32::from_le_bytes([self.0[i * 4], self.0[i * 4 + 1], self.0[i * 4 + 2], self.0[i * 4 + 3]])
    }

    fn calcular(&self, senha: &[u8], memoria: &mut [Bloco]) -> Result<[u8; 32], Falha> {
        if senha.len() > MAIOR_SENHA {
            return Err(Falha::SenhaGrande);
        }
        let p = Params::new(self.numero(1), self.numero(2), self.numero(3), Some(32)).map_err(|_| Falha::Guardado)?;
        let mut r = [0; 32];
        let a = Argon2::new(Algorithm::Argon2id, Version::V0x13, p);
        a.hash_password_into_with_memory(senha, &self.0[16..32], &mut r, &mut *memoria).map_err(|_| Falha::Guardado)?;
        Ok(r)
    }
}
