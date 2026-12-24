//! Biblioteca C como DLL, pelo comportamento documentado e observado. Requisitos em
//! `specs/A07/SPEC.md`.
//!
//! Toda função exportada segue o contrato da função C de mesmo nome: ponteiro inválido derruba o
//! programa, como no Windows. Por isso as funções são `unsafe` por inteiro, sem repetir o motivo.
#![no_std]
// Sem isto, o compilador trocaria laços daqui por chamadas às próprias funções (`strlen`, `memset`).
#![no_builtins]
#![allow(
    non_snake_case,
    non_camel_case_types,
    clippy::missing_safety_doc,
    clippy::too_many_arguments
)]

extern crate alloc;

#[macro_use]
mod base;
mod converte;
mod costumes;
mod descritores;
mod disco;
mod excecoes;
mod fluxos;
mod formata;
mod idioma;
mod letras;
mod mat;
mod mat_tabelas;
mod memoria;
mod ordem;
mod processos;
mod sistema;
mod tempo;
mod texto;
mod varredura;

pub use base::entrada;
