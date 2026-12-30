//! Leitor próprio do PDF: só o que o app precisa além do desenho (texto com posição, sumário,
//! links, propriedades e senha). Quem desenha as páginas é o Windows.
//!
//! O arquivo é dado não confiável: tudo tem limite, nada é indexado sem conferir e nada é
//! executado (JavaScript, Launch, anexos e formulários nem são lidos).

pub mod cripto;
pub mod doc;
pub mod extras;
pub mod filtro;
pub mod fonte;
pub mod obj;
pub mod texto;
#[cfg(test)]
pub mod testes;
