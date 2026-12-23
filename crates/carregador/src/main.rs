//! N01: executa um programa Win32 de console. Requisitos em `specs/N01/SPEC.md`.
//! Uso: `basculante [--base <hexadecimal>] <programa.exe> [argumentos]`

use std::process::ExitCode;

mod comando;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod imagem;

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1).peekable();
    if args.next_if(|a| a == "--filho").is_some() {
        let numero = args.next().and_then(|a| a.to_str()?.parse().ok());
        return filho(numero.unwrap_or(-1));
    }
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
        eprintln!("uso: basculante [--base <hexadecimal>] <programa.exe> [argumentos]");
        return ExitCode::from(2);
    };
    let carregada = std::fs::read(&arquivo)
        .map_err(|e| e.to_string())
        .and_then(|dados| imagem::Imagem::carregar(&dados, base));
    let linha = comando::linha(std::iter::once(arquivo.clone()).chain(args));
    let caminho = comando::caminho(arquivo.as_ref());
    match carregada
        .and_then(|imagem| imagem.executar(caminho, comando::caminho(".".as_ref()), linha))
    {
        Ok(nunca) => match nunca {},
        Err(e) => {
            eprintln!("basculante: {}: {e}", arquivo.to_string_lossy());
            ExitCode::from(127)
        }
    }
}

/// Aberto por outro processo do carregador, a pedido de `CreateProcess`.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn filho(numero: i32) -> ExitCode {
    // SAFETY: o número vem de quem nos abriu e só é usado aqui.
    let Some(r) = (unsafe { basculante_kernel32::receber(numero) }) else {
        eprintln!("basculante: --filho é só para uso interno");
        return ExitCode::from(2);
    };
    let resultado = std::fs::read(&r.programa)
        .map_err(|e| e.to_string())
        .and_then(|dados| imagem::Imagem::carregar(&dados, None))
        .and_then(|imagem| imagem.executar(r.caminho, r.pasta, r.linha));
    match resultado {
        Ok(nunca) => match nunca {},
        Err(e) => {
            const FUNCAO_NAO_ACHADA: u32 = 0xc000_0139;
            eprintln!("basculante: {}: {e}", r.programa.display());
            basculante_plataforma::encerrar(FUNCAO_NAO_ACHADA)
        }
    }
}

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
fn main() -> ExitCode {
    eprintln!("basculante: por enquanto só executa em Linux x86-64");
    ExitCode::from(2)
}
