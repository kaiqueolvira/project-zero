//! N01: executa um programa Win32 de console. Requisitos em `specs/N01/SPEC.md`.
//! Uso: `basculante [--base <hexadecimal>] <programa.exe>`

use std::process::ExitCode;

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod imagem;

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1).peekable();
    let mut base = None;
    if args.next_if(|a| a == "--base").is_some() {
        let texto = args.next().unwrap_or_default();
        let texto = texto.to_string_lossy();
        base = usize::from_str_radix(texto.trim_start_matches("0x"), 16).ok();
        if base.is_none() {
            eprintln!("basculante: base inválida");
            return ExitCode::from(2);
        }
    }
    let Some(arquivo) = args.next() else {
        eprintln!("uso: basculante [--base <hexadecimal>] <programa.exe>");
        return ExitCode::from(2);
    };
    let carregada = std::fs::read(&arquivo)
        .map_err(|e| e.to_string())
        .and_then(|dados| imagem::Imagem::carregar(&dados, base));
    match carregada {
        Ok(imagem) => imagem.executar(),
        Err(e) => {
            eprintln!("basculante: {}: {e}", arquivo.to_string_lossy());
            ExitCode::from(127)
        }
    }
}

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
fn main() -> ExitCode {
    eprintln!("basculante: por enquanto só executa em Linux x86-64");
    ExitCode::from(2)
}
