//! Motor de voz comum às Legendas ao Vivo e ao Acesso de Voz. Tudo local: os reconhecedores são
//! os instalados no Windows ou o modelo que vem com o app (`livre`), o áudio só passa pela memória,
//! e não há rede.

pub mod audio;
pub mod encaixe;
pub mod fluxo;
pub mod gramatica;
pub mod livre;
pub mod prova;
pub mod sapi;

pub use audio::{Captura, Fonte};
pub use livre::{Dito, Livre};
pub use gramatica::{Gramatica, No};
pub use sapi::{Evento, Frase, Modo, Reconhecedor, Sessao, reconhecedores};
