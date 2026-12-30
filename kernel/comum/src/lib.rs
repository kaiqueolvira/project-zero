//! Partes do boot e do kernel que não tocam no hardware.
//!
//! Tudo aqui é código seguro e testado no computador comum com `cargo test`.
#![no_std]

#[cfg(feature = "kernel")]
extern crate alloc;

pub mod acessos;
pub mod acpi;
#[cfg(feature = "kernel")]
pub mod arquivos;
pub mod assinatura;
#[cfg(feature = "kernel")]
pub mod cache;
pub mod config;
pub mod despejo;
pub mod discos;
pub mod elf;
#[cfg(feature = "kernel")]
pub mod entrada;
pub mod entrega;
#[cfg(feature = "kernel")]
pub mod escala;
#[cfg(feature = "kernel")]
pub mod estado;
pub mod falhas;
#[cfg(feature = "kernel")]
pub mod imagem;
#[cfg(feature = "kernel")]
pub mod maquina;
#[cfg(feature = "kernel")]
pub mod ntfs;
pub mod paginas;
#[cfg(feature = "kernel")]
pub mod avisos;
#[cfg(feature = "kernel")]
pub mod partes;
pub mod pci;
#[cfg(feature = "kernel")]
pub mod pe;
#[cfg(feature = "kernel")]
pub mod prioridade;
#[cfg(feature = "kernel")]
pub mod formatar;
#[cfg(feature = "kernel")]
pub mod pulso;
pub mod quadros;
pub mod rastro;
#[cfg(feature = "kernel")]
pub mod seguranca;
#[cfg(feature = "kernel")]
pub mod rede;
#[cfg(feature = "kernel")]
pub mod regioes;
#[cfg(feature = "kernel")]
pub mod registro;
#[cfg(feature = "kernel")]
pub mod usb;
pub mod variaveis;
#[cfg(feature = "kernel")]
pub mod volume;

/// Tamanho da página básica do x86-64.
pub const PAGINA: u64 = 4096;
