//! Partes do boot e do kernel que não tocam no hardware.
//!
//! Tudo aqui é código seguro e testado no computador comum com `cargo test`.
#![no_std]

#[cfg(feature = "kernel")]
extern crate alloc;

pub mod acessos;
pub mod acpi;
pub mod config;
pub mod elf;
pub mod entrada;
pub mod entrega;
#[cfg(feature = "kernel")]
pub mod escala;
#[cfg(feature = "kernel")]
pub mod estado;
pub mod falhas;
pub mod paginas;
pub mod pci;
#[cfg(feature = "kernel")]
pub mod prioridade;
pub mod quadros;
#[cfg(feature = "kernel")]
pub mod regioes;

/// Tamanho da página básica do x86-64.
pub const PAGINA: u64 = 4096;
