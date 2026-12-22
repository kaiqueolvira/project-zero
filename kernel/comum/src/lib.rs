//! Partes do boot e do kernel que não tocam no hardware.
//!
//! Tudo aqui é código seguro e testado no computador comum com `cargo test`.
#![no_std]

pub mod acpi;
pub mod config;
pub mod elf;
pub mod entrega;
pub mod paginas;
pub mod quadros;

/// Tamanho da página básica do x86-64.
pub const PAGINA: u64 = 4096;
