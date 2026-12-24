//! Mostra a estrutura de executáveis e DLLs, uma informação por linha, separada por TAB.
//! Uso: `lerpe [--relocacoes|--mapa] <arquivo>...`. A primeira opção lista cada relocação em vez
//! de só contar; a segunda mostra só quais pedaços do arquivo vão para a memória.

use basculante_formatos::pe::{Destino, Executavel, Simbolo};
use basculante_formatos::Erro;
use std::fmt::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut arquivos: Vec<_> = std::env::args_os().skip(1).collect();
    let opcao = |nome: &str| arquivos.first().is_some_and(|a| a == nome);
    let (cada, mapa) = (opcao("--relocacoes"), opcao("--mapa"));
    if cada || mapa {
        arquivos.remove(0);
    }
    if arquivos.is_empty() {
        eprintln!("uso: lerpe [--relocacoes|--mapa] <arquivo>...");
        return ExitCode::from(2);
    }
    let mut falhou = false;
    for arquivo in &arquivos {
        println!("arquivo\t{}", arquivo.to_string_lossy());
        let resultado = std::fs::read(arquivo)
            .map_err(|e| e.to_string())
            .and_then(|d| {
                if mapa {
                    mapear(&d)
                } else {
                    descrever(&d, cada)
                }
                .map_err(|e| e.to_string())
            });
        match resultado {
            Ok(texto) => print!("{texto}"),
            Err(e) => {
                falhou = true;
                println!("erro\t{e}");
            }
        }
    }
    if falhou {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn mapear(dados: &[u8]) -> Result<String, Erro> {
    let mut o = String::new();
    for t in Executavel::ler(dados)?.mapa()? {
        let _ = writeln!(
            o,
            "trecho\t{:x}\t{:x}\t{:x}",
            t.endereco, t.posicao, t.tamanho
        );
    }
    Ok(o)
}

fn descrever(dados: &[u8], cada_relocacao: bool) -> Result<String, Erro> {
    let e = Executavel::ler(dados)?;
    let s = |t: &[u8]| t.escape_ascii().to_string();
    let mut o = String::new();
    let _ = writeln!(
        o,
        "cabecalho\t{:x}\t{:x}\t{:x}\t{:x}\t{:x}\t{:x}\t{:x}\t{:x}\t{:x}\t{:x}",
        e.maquina,
        e.caracteristicas,
        e.entrada,
        e.base,
        e.alinhamento_memoria,
        e.alinhamento_arquivo,
        e.tamanho_imagem,
        e.tamanho_cabecalhos,
        e.subsistema,
        e.opcoes_dll
    );
    for x in &e.secoes {
        let nome = x.nome.split(|b| *b == 0).next().unwrap_or_default();
        let _ = writeln!(
            o,
            "secao\t{}\t{:x}\t{:x}\t{:x}\t{:x}\t{:x}",
            s(nome),
            x.endereco,
            x.tamanho_memoria,
            x.posicao_arquivo,
            x.tamanho_arquivo,
            x.opcoes
        );
    }
    for x in e.exportacoes()? {
        let nome = x.nome.as_deref().map(s).unwrap_or_default();
        let _ = match x.destino {
            Destino::Endereco(r) => writeln!(o, "exporta\t{}\t{nome}\t{r:x}", x.ordinal),
            Destino::Encaminhada(d) => writeln!(o, "exporta\t{}\t{nome}\t->{}", x.ordinal, s(&d)),
        };
    }
    for (rotulo, lista) in [
        ("importa", e.importacoes()?),
        ("tardia", e.importacoes_tardias()?),
    ] {
        for i in lista {
            for simbolo in &i.simbolos {
                let _ = match simbolo {
                    Simbolo::Nome(n) => writeln!(o, "{rotulo}\t{}\t{}", s(&i.dll), s(n)),
                    Simbolo::Ordinal(n) => writeln!(o, "{rotulo}\t{}\t#{n}", s(&i.dll)),
                };
            }
        }
    }
    let relocacoes = e.relocacoes()?;
    let _ = writeln!(o, "relocacoes\t{}", relocacoes.len());
    if cada_relocacao {
        for r in relocacoes {
            let _ = writeln!(o, "relocacao\t{:x}\t{}", r.endereco, r.tipo);
        }
    }
    Ok(o)
}
