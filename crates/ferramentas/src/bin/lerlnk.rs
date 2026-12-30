//! Mostra o conteúdo de atalhos: `lerlnk [--resumo | --campos] <arquivo.lnk>...`
//!
//! `--campos` escreve um atalho por linha, com campos escapados e separados por tabulação, para a
//! comparação com o Windows.

use basculante_ferramentas::{cp1252, escapar};
use basculante_formatos::lnk;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut arquivos: Vec<_> = std::env::args_os().skip(1).collect();
    let resumo = arquivos.first().is_some_and(|a| a == "--resumo");
    let campos = arquivos.first().is_some_and(|a| a == "--campos");
    if resumo || campos {
        arquivos.remove(0);
    }
    if arquivos.is_empty() {
        eprintln!("uso: lerlnk [--resumo | --campos] <arquivo.lnk>...");
        return ExitCode::from(2);
    }
    let (mut lidos, mut falhas) = (0, 0);
    for arquivo in &arquivos {
        let nome = arquivo.to_string_lossy();
        let resultado = std::fs::read(arquivo)
            .map_err(|e| e.to_string())
            .and_then(|dados| lnk::ler(&dados, cp1252).map_err(|e| e.to_string()));
        match resultado {
            Ok(a) => {
                lidos += 1;
                if campos {
                    linha(&a);
                } else if !resumo {
                    mostrar(&nome, &a);
                }
            }
            Err(e) => {
                falhas += 1;
                if campos {
                    println!("erro");
                }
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
        ("destino local", &a.destino_local),
        ("destino com variáveis", &a.destino_ambiente),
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
    if let Some(d) = &a.destino_ids {
        println!("  destino pela lista: {:?} {}", d.raiz, d.caminho);
    }
    if let Some(r) = &a.destino_rede {
        println!("  destino de rede: {}", r.destino);
    }
    println!("  janela: {:?}", a.janela);
}

fn linha(a: &lnk::Atalho) {
    let texto = |t: &Option<String>| match t {
        Some(t) => format!("={}", escapar(&t.encode_utf16().collect::<Vec<_>>())),
        None => "-".into(),
    };
    let (raiz, ids) = match &a.destino_ids {
        None => ("-".into(), None),
        Some(d) => {
            let raiz = match d.raiz {
                lnk::Raiz::Nenhuma => "completo".into(),
                lnk::Raiz::AreaDeTrabalho => "mesa".into(),
                lnk::Raiz::AreaDeTrabalhoComum => "mesa comum".into(),
                lnk::Raiz::Pasta(g) => g.iter().map(|b| format!("{b:02x}")).collect(),
            };
            (raiz, Some(d.caminho.clone()))
        }
    };
    let rede = a.destino_rede.as_ref();
    let campos = [
        raiz,
        texto(&ids),
        texto(&a.destino_ambiente),
        texto(&a.destino_local),
        texto(&rede.map(|r| r.destino.clone())),
        texto(&rede.and_then(|r| r.unidade.clone())),
        texto(&a.argumentos),
        texto(&a.pasta_trabalho),
        texto(&a.nome),
        texto(&a.local_icone),
        a.indice_icone.to_string(),
        format!("{:?}", a.janela),
        a.tecla.to_string(),
    ];
    println!("{}", campos.join("\t"));
}
