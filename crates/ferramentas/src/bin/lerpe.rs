//! Mostra a estrutura de executáveis e DLLs, uma informação por linha, separada por TAB.
//! Uso: `lerpe <arquivo>...`

use basculante_formatos::pe::{Destino, Executavel, Simbolo};
use basculante_formatos::Erro;
use std::fmt::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let arquivos: Vec<_> = std::env::args_os().skip(1).collect();
    if arquivos.is_empty() {
        eprintln!("uso: lerpe <arquivo>...");
        return ExitCode::from(2);
    }
    let mut falhou = false;
    for arquivo in &arquivos {
        println!("arquivo\t{}", arquivo.to_string_lossy());
        let resultado = std::fs::read(arquivo)
            .map_err(|e| e.to_string())
            .and_then(|d| descrever(&d).map_err(|e| e.to_string()));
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

fn descrever(dados: &[u8]) -> Result<String, Erro> {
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
    let _ = writeln!(o, "relocacoes\t{}", e.relocacoes()?.len());
    Ok(o)
}
