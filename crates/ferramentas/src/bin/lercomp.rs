//! Lista o conteúdo de arquivos compostos OLE, uma informação por linha, separada por TAB.
//! Uso: `lercomp <arquivo>...`

use basculante_ferramentas::{crc32, escapar};
use basculante_formatos::composto::{Composto, Tipo};
use std::process::ExitCode;

fn main() -> ExitCode {
    let arquivos: Vec<_> = std::env::args_os().skip(1).collect();
    if arquivos.is_empty() {
        eprintln!("uso: lercomp <arquivo>...");
        return ExitCode::from(2);
    }
    let mut falhou = false;
    for arquivo in &arquivos {
        println!("arquivo\t{}", arquivo.to_string_lossy());
        let lido = std::fs::read(arquivo).map_err(|e| e.to_string());
        let resultado = lido.and_then(|d| mostrar(&d).map_err(|e| e.to_string()));
        if let Err(e) = resultado {
            falhou = true;
            println!("erro\t{e}");
        }
    }
    if falhou {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn mostrar(dados: &[u8]) -> Result<(), basculante_formatos::Erro> {
    let hex = |c: &[u8]| c.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let c = Composto::ler(dados)?;
    println!("raiz\t{}", hex(&c.classe_raiz));
    for i in c.itens() {
        let caminho: Vec<_> = i.caminho.iter().map(|p| escapar(p)).collect();
        let caminho = caminho.join("/");
        match i.tipo {
            Tipo::Pasta => {
                let classe = hex(&i.classe);
                println!("pasta\t{caminho}\t{classe}\t{}\t{}", i.criacao, i.alteracao);
            }
            Tipo::Fluxo => match c.conteudo(i) {
                Ok(d) => println!("fluxo\t{caminho}\t{}\t{:08x}", d.len(), crc32(&d)),
                Err(e) => println!("fluxo\t{caminho}\t{}\terro: {e}", i.tamanho),
            },
        }
    }
    Ok(())
}
