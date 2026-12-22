//! Mostra o conteúdo de atalhos: `lerlnk [--resumo] <arquivo.lnk>...`

use basculante_formatos::lnk;
use std::process::ExitCode;

/// Aproximação para textos antigos: cada byte vira o caractere de mesmo número.
fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|b| char::from(*b)).collect()
}

fn main() -> ExitCode {
    let mut arquivos: Vec<_> = std::env::args_os().skip(1).collect();
    let resumo = arquivos.first().is_some_and(|a| a == "--resumo");
    if resumo {
        arquivos.remove(0);
    }
    if arquivos.is_empty() {
        eprintln!("uso: lerlnk [--resumo] <arquivo.lnk>...");
        return ExitCode::from(2);
    }
    let (mut lidos, mut falhas) = (0, 0);
    for arquivo in &arquivos {
        let nome = arquivo.to_string_lossy();
        let resultado = std::fs::read(arquivo)
            .map_err(|e| e.to_string())
            .and_then(|dados| lnk::ler(&dados, latin1).map_err(|e| e.to_string()));
        match resultado {
            Ok(a) => {
                lidos += 1;
                if !resumo {
                    mostrar(&nome, &a);
                }
            }
            Err(e) => {
                falhas += 1;
                eprintln!("{nome}: {e}");
            }
        }
    }
    if resumo {
        println!("{lidos} lidos, {falhas} com erro");
    }
    if falhas == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn mostrar(nome: &str, a: &lnk::Atalho) {
    println!("{nome}");
    let campos = [
        ("destino", &a.destino_local),
        ("argumentos", &a.argumentos),
        ("pasta", &a.pasta_trabalho),
        ("descrição", &a.nome),
        ("relativo", &a.caminho_relativo),
        ("ícone", &a.local_icone),
    ];
    for (rotulo, valor) in campos {
        if let Some(v) = valor {
            println!("  {rotulo}: {v}");
        }
    }
    println!("  janela: {:?}", a.janela);
}
