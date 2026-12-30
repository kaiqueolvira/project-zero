//! Lista o conteúdo de arquivos compostos OLE, uma informação por linha, separada por TAB.
//! Uso: `lercomp <arquivo>...`
//!
//! `lercomp --limites <fundo> <teto> <pedido> <arquivo>...` lista só até essa profundidade e essa
//! quantidade de itens, e faz uma só leitura de `pedido` bytes em cada fluxo.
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
    let numero = |i: usize| arquivos.get(i)?.to_str()?.parse::<usize>().ok();
    let (limites, arquivos) = if arquivos[0] == "--limites" {
        let (Some(fundo), Some(teto), Some(pedido)) = (numero(1), numero(2), numero(3)) else {
            eprintln!("uso: lercomp --limites <fundo> <teto> <pedido> <arquivo>...");
            return ExitCode::from(2);
        };
        (Some((fundo, teto, pedido)), &arquivos[4..])
    } else {
        (None, &arquivos[..])
    };
    let mut falhou = false;
    for arquivo in arquivos {
        println!("arquivo\t{}", arquivo.to_string_lossy());
        let lido = std::fs::read(arquivo).map_err(|e| e.to_string());
        let resultado = lido.and_then(|d| mostrar(&d, limites).map_err(|e| e.to_string()));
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
    if let Some(f) = c.falhas().first() {
        return Err(format!("lista incompleta: {}", f.erro));
    }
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

fn mostrar(
    dados: &[u8],
    limites: Option<(usize, usize, usize)>,
) -> Result<(), basculante_formatos::Erro> {
    let hex = |c: &[u8]| c.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let caminho = |partes: &[Vec<u16>]| {
        let partes: Vec<_> = partes.iter().map(|p| escapar(p)).collect();
        partes.join("/")
    };
    let c = Composto::ler(dados)?;
    println!("raiz\t{}\t{:x}", hex(&c.classe_raiz), c.estado_raiz);
    let listado = limites.map(|(fundo, teto, _)| c.listar(fundo, teto));
    let (itens, falhas) = match &listado {
        Some((itens, falhas)) => (&itens[..], &falhas[..]),
        None => (c.itens(), c.falhas()),
    };
    let mut falhas = falhas.iter().peekable();
    for n in 0..=itens.len() {
        while let Some(f) = falhas.next_if(|f| f.depois_de == n) {
            println!("falha\t{}\t{}", caminho(&f.pasta), f.erro);
        }
        let Some(i) = itens.get(n) else { break };
        let caminho = caminho(&i.caminho);
        let conteudo = match limites {
            Some((_, _, pedido)) => c.ler_parte(i, pedido),
            None => c.conteudo(i),
        };
        match (i.tipo, conteudo) {
            (Tipo::Pasta, conteudo) => {
                let classe = hex(&i.classe);
                let erro = conteudo.map_or_else(|e| format!("\terro: {e}"), |_| String::new());
                println!(
                    "pasta\t{caminho}\t{classe}\t{:x}\t{}\t{}{erro}",
                    i.estado, i.criacao, i.alteracao
                );
            }
            (_, Ok(d)) => println!("fluxo\t{caminho}\t{}\t{:08x}", d.len(), crc32(&d)),
            (_, Err(e)) => println!("fluxo\t{caminho}\t{}\terro: {e}", i.tamanho),
        }
    }
    Ok(())
}
