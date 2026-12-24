//! Lista o conteúdo de arquivos compostos OLE, uma informação por linha, separada por TAB.
//! Uso: `lercomp <arquivo>...`
//!
//! `lercomp --regravar <3|4> <de> <para>` lê um arquivo e grava outro com o mesmo conteúdo.

use basculante_ferramentas::{crc32, escapar};
use basculante_formatos::composto::{gravar, Composto, Novo, Tipo, Versao};
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let arquivos: Vec<_> = std::env::args_os().skip(1).collect();
    if arquivos.is_empty() {
        eprintln!("uso: lercomp <arquivo>...");
        return ExitCode::from(2);
    }
    if arquivos[0] == "--regravar" {
        let feito = match &arquivos[1..] {
            [versao, de, para] => regravar(versao == "4", de.as_ref(), para.as_ref()),
            _ => Err("uso: lercomp --regravar <3|4> <de> <para>".to_string()),
        };
        return feito.map_or_else(
            |e| {
                eprintln!("{e}");
                ExitCode::FAILURE
            },
            |()| ExitCode::SUCCESS,
        );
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

fn regravar(quatro: bool, de: &Path, para: &Path) -> Result<(), String> {
    let dados = std::fs::read(de).map_err(|e| e.to_string())?;
    let c = Composto::ler(&dados).map_err(|e| e.to_string())?;
    let novos: Result<Vec<Novo>, _> = c
        .itens()
        .iter()
        .map(|i| {
            Ok(Novo {
                caminho: i.caminho.clone(),
                tipo: i.tipo,
                classe: i.classe,
                estado: i.estado,
                criacao: i.criacao,
                alteracao: i.alteracao,
                conteudo: c.conteudo(i)?,
            })
        })
        .collect();
    let versao = if quatro { Versao::Quatro } else { Versao::Tres };
    let saida = novos
        .and_then(|n| gravar(versao, &c.classe_raiz, c.estado_raiz, &n))
        .map_err(|e: basculante_formatos::Erro| e.to_string())?;
    std::fs::write(para, saida).map_err(|e| e.to_string())
}

fn mostrar(dados: &[u8]) -> Result<(), basculante_formatos::Erro> {
    let hex = |c: &[u8]| c.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let c = Composto::ler(dados)?;
    println!("raiz\t{}\t{:x}", hex(&c.classe_raiz), c.estado_raiz);
    for i in c.itens() {
        let caminho: Vec<_> = i.caminho.iter().map(|p| escapar(p)).collect();
        let caminho = caminho.join("/");
        match i.tipo {
            Tipo::Pasta => {
                let classe = hex(&i.classe);
                println!(
                    "pasta\t{caminho}\t{classe}\t{:x}\t{}\t{}",
                    i.estado, i.criacao, i.alteracao
                );
            }
            Tipo::Fluxo => match c.conteudo(i) {
                Ok(d) => println!("fluxo\t{caminho}\t{}\t{:08x}", d.len(), crc32(&d)),
                Err(e) => println!("fluxo\t{caminho}\t{}\terro: {e}", i.tamanho),
            },
        }
    }
    Ok(())
}
