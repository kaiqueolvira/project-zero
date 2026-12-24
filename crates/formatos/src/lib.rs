//! Leitores de formatos de arquivo do Basculante.
//!
//! Regra geral: a entrada nunca é confiável. Arquivo inválido vira `Erro`, nunca pânico.

pub mod composto;
pub mod hive;
mod leitor;
pub mod lnk;
pub mod maiusculas;
pub mod nls;
pub mod pe;
pub mod recursos;
pub mod reg;

pub use leitor::Erro;
