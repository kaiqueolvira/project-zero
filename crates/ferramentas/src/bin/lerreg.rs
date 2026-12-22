//! Aplica um `.reg` a um registro vazio em memória e mostra o resultado:
//! `chave TAB nome TAB tipo TAB bytes`. Não toca no registro real.

use basculante_ferramentas::Cp1252;
use basculante_formatos::reg::{self, Operacao};
use std::collections::BTreeMap;
use std::io::Write;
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

fn main() -> ExitCode {
    let Some(arquivo) = std::env::args_os().nth(1) else {
        eprintln!("uso: lerreg <arquivo.reg>");
        return ExitCode::from(2);
    };
    let lido = std::fs::read(&arquivo)
        .map_err(|e| e.to_string())
        .and_then(|d| reg::ler(&d, &Cp1252).map_err(|e| e.to_string()));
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
