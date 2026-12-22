//! Linha de comando e caminho do programa, no formato que o Windows entrega.
#![cfg_attr(
    not(all(target_os = "linux", target_arch = "x86_64")),
    allow(dead_code)
)]

use std::{ffi::OsString, path::Path};

/// Junta os argumentos de modo que a regra documentada de separação devolva os mesmos.
pub fn linha(args: impl Iterator<Item = OsString>) -> String {
    let partes: Vec<String> = args.map(|a| proteger(&a.to_string_lossy())).collect();
    partes.join(" ")
}

fn proteger(arg: &str) -> String {
    if !arg.is_empty() && !arg.contains([' ', '\t', '\n', '\u{b}', '"']) {
        return arg.into();
    }
    let mut saida = String::from('"');
    let mut barras = 0;
    for c in arg.chars() {
        // Barras só precisam dobrar quando vêm antes de aspas.
        match c {
            '\\' => barras += 1,
            '"' => {
                saida.push_str(&"\\".repeat(barras + 1));
                barras = 0;
            }
            _ => barras = 0,
        }
        saida.push(c);
    }
    saida.push_str(&"\\".repeat(barras));
    saida.push('"');
    saida
}

/// Provisório até a parte A01: a raiz do hospedeiro aparece como `C:\`.
pub fn caminho(arquivo: &Path) -> String {
    let completo = std::fs::canonicalize(arquivo).unwrap_or_else(|_| arquivo.into());
    format!("C:{}", completo.to_string_lossy().replace('/', "\\"))
}

#[cfg(test)]
mod testes {
    use super::proteger;

    #[test]
    fn protege_argumentos() {
        for (entrada, saida) in [
            ("simples", "simples"),
            ("", r#""""#),
            ("com espaco", r#""com espaco""#),
            (r"c:\pasta\", r"c:\pasta\"),
            (r"c:\minha pasta\", r#""c:\minha pasta\\""#),
            (r#"a"b"#, r#""a\"b""#),
            (r#"a\"b"#, r#""a\\\"b""#),
        ] {
            assert_eq!(proteger(entrada), saida);
        }
    }
}
