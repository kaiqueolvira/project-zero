//! Aplica um `.reg` a um registro vazio em memória e mostra o resultado:
//! `chave TAB nome TAB tipo TAB bytes`. Não toca no registro real.
//!
//! Com `--gravar`, faz o contrário: lê operações da entrada padrão e escreve o `.reg` na saída.
//! Cada operação: um byte (0 abre chave, 1 apaga chave, 2 grava valor, 3 apaga valor), tamanho e
//! unidades do caminho ou do nome e, se grava, tipo, tamanho e dados. Números de 32 bits.

use basculante_formatos::reg::{self, Operacao, PaginaWindows};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::process::ExitCode;

type Valores = BTreeMap<String, (Vec<u16>, u32, Vec<u8>)>;

fn escapar(t: &[u16]) -> String {
    t.iter()
        .map(|u| match u {
            0x5C => "\\u005c".to_string(),
            0x20..=0xD7FF => char::from_u32((*u).into())
                .map(String::from)
                .unwrap_or_default(),
            _ => format!("\\u{u:04x}"),
        })
        .collect()
}

/// Nomes do registro não diferenciam maiúsculas.
fn dobrar(t: &[u16]) -> String {
    escapar(t).to_uppercase()
}

fn pegar<'a>(resto: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
    let (antes, depois) = resto.split_at_checked(n)?;
    *resto = depois;
    Some(antes)
}

fn numero(resto: &mut &[u8]) -> Option<u32> {
    Some(u32::from_le_bytes(pegar(resto, 4)?.try_into().ok()?))
}

fn operacao(resto: &mut &[u8]) -> Option<Operacao> {
    let qual = pegar(resto, 1)?[0];
    let n = numero(resto)? as usize;
    let texto = pegar(resto, n.checked_mul(2)?)?;
    let texto = texto.as_chunks().0.iter();
    let texto = texto.map(|b| u16::from_le_bytes(*b)).collect();
    Some(match qual {
        0 => Operacao::AbrirChave(texto),
        1 => Operacao::ApagarChave(texto),
        2 => {
            let tipo = numero(resto)?;
            let n = numero(resto)? as usize;
            Operacao::Gravar {
                nome: texto,
                tipo,
                dados: pegar(resto, n)?.to_vec(),
            }
        }
        3 => Operacao::ApagarValor(texto),
        _ => return None,
    })
}

fn gravar() -> ExitCode {
    let mut entrada = Vec::new();
    if std::io::stdin().read_to_end(&mut entrada).is_err() {
        return ExitCode::FAILURE;
    }
    let mut resto = &entrada[..];
    let mut operacoes = Vec::new();
    while !resto.is_empty() {
        let Some(op) = operacao(&mut resto) else {
            eprintln!("lerreg: operação incompleta");
            return ExitCode::FAILURE;
        };
        operacoes.push(op);
    }
    match std::io::stdout().write_all(&reg::gravar(&operacoes)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

fn main() -> ExitCode {
    let mut argumentos = std::env::args_os().skip(1).peekable();
    if argumentos.next_if(|a| a == "--gravar").is_some() {
        return gravar();
    }
    let mut pagina = 1252;
    if argumentos.next_if(|a| a == "--pagina").is_some() {
        pagina = argumentos
            .next()
            .and_then(|n| n.to_str()?.parse().ok())
            .unwrap_or(0);
    }
    let (Some(arquivo), Some(pagina)) = (argumentos.next(), PaginaWindows::nova(pagina)) else {
        eprintln!("uso: lerreg [--pagina <número>] <arquivo.reg>\n     lerreg --gravar");
        return ExitCode::from(2);
    };
    let lido = std::fs::read(&arquivo)
        .map_err(|e| e.to_string())
        .and_then(|d| reg::ler(&d, &pagina).map_err(|e| e.to_string()));
    let operacoes = match lido {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{}: {e}", arquivo.to_string_lossy());
            return ExitCode::FAILURE;
        }
    };

    let mut chaves: BTreeMap<String, (Vec<u16>, Valores)> = BTreeMap::new();
    let mut atual = String::new();
    for op in operacoes {
        match op {
            Operacao::AbrirChave(caminho) => {
                let cortes = caminho
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| **c == 0x5C)
                    .map(|(i, _)| i);
                for fim in cortes.chain([caminho.len()]) {
                    let parte = &caminho[..fim];
                    chaves
                        .entry(dobrar(parte))
                        .or_insert_with(|| (parte.to_vec(), Valores::new()));
                }
                atual = dobrar(&caminho);
            }
            Operacao::ApagarChave(caminho) => {
                let alvo = dobrar(&caminho);
                let filhos = format!("{alvo}{}", dobrar(&[0x5C]));
                chaves.retain(|k, _| *k != alvo && !k.starts_with(&filhos));
            }
            Operacao::Gravar { nome, tipo, dados } => {
                if let Some((_, valores)) = chaves.get_mut(&atual) {
                    let v = valores
                        .entry(dobrar(&nome))
                        .or_insert((nome, 0, Vec::new()));
                    (v.1, v.2) = (tipo, dados);
                }
            }
            Operacao::ApagarValor(nome) => {
                if let Some((_, valores)) = chaves.get_mut(&atual) {
                    valores.remove(&dobrar(&nome));
                }
            }
        }
    }

    let mut saida = String::new();
    for (caminho, valores) in chaves.values() {
        let chave = escapar(caminho);
        saida += &format!("{chave}\n");
        for (nome, tipo, dados) in valores.values() {
            let hex: String = dados.iter().map(|b| format!("{b:02x}")).collect();
            saida += &format!("{chave}\t{}\t{tipo}\t{hex}\n", escapar(nome));
        }
    }
    match std::io::stdout().write_all(saida.as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
