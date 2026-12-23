//! N01: executa um programa Win32 de console. Requisitos em `specs/N01/SPEC.md`.
//! Uso: `basculante [--base <hexadecimal>] <programa.exe> [argumentos]`

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
use basculante_kernel32::{executar, Programa};
use std::process::ExitCode;

mod comando;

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
    let programa = Programa {
        base,
        caminho: comando::caminho(arquivo.as_ref()),
        pasta: comando::caminho(".".as_ref()),
        linha_de_comando: comando::linha(std::iter::once(arquivo.clone()).chain(args)),
        arquivo: arquivo.clone().into(),
    };
    // SAFETY: é a única chamada, e quem usa o comando pediu para executar este programa.
    match unsafe { executar(programa) } {
        Ok(nunca) => match nunca {},
        Err(e) => {
            eprintln!("basculante: {}: {}", arquivo.to_string_lossy(), e.texto);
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
    let programa = Programa {
        arquivo: r.programa.clone(),
        base: None,
        caminho: r.caminho,
        linha_de_comando: r.linha,
        pasta: r.pasta,
    };
    // SAFETY: é a única chamada, e o programa que nos abriu pediu para executar este.
    match unsafe { executar(programa) } {
        Ok(nunca) => match nunca {},
        Err(e) => {
            if e.nosso {
                eprintln!("basculante: {}: {}", r.programa.display(), e.texto);
            }
            basculante_plataforma::encerrar(e.saida)
        }
    }
}

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
fn main() -> ExitCode {
    eprintln!("basculante: por enquanto só executa em Linux x86-64");
    ExitCode::from(2)
}
