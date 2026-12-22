//! Lista recursos, textos e versão de executáveis, uma informação por linha, separada por TAB.
//! Uso: `lerrec <arquivo>...`

use basculante_ferramentas::{crc32, escapar};
use basculante_formatos::pe::Executavel;
use basculante_formatos::recursos::{self, Identificador, TIPO_TABELA_TEXTOS, TIPO_VERSAO};
use basculante_formatos::Erro;
use std::fmt::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let arquivos: Vec<_> = std::env::args_os().skip(1).collect();
    if arquivos.is_empty() {
        eprintln!("uso: lerrec <arquivo>...");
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

fn id(i: &Identificador) -> String {
    match i {
        Identificador::Numero(n) => format!("#{n}"),
        Identificador::Texto(t) => escapar(t),
    }
}

fn descrever(dados: &[u8]) -> Result<String, Erro> {
    let mut o = String::new();
    for r in recursos::listar(&Executavel::ler(dados)?)? {
        let (tipo, nome) = (id(&r.tipo), id(&r.nome));
        let (idioma, tamanho, soma) = (r.idioma, r.dados.len(), crc32(r.dados));
        let _ = writeln!(
            o,
            "recurso\t{tipo}\t{nome}\t{idioma}\t{tamanho}\t{soma:08x}"
        );
        match (&r.tipo, &r.nome) {
            (Identificador::Numero(TIPO_TABELA_TEXTOS), Identificador::Numero(bloco)) => {
                match recursos::textos(*bloco, r.dados) {
                    Ok(lista) => {
                        for (n, t) in lista {
                            let _ = writeln!(o, "texto\t{idioma}\t{n}\t{}", escapar(&t));
                        }
                    }
                    Err(e) => _ = writeln!(o, "invalido\ttexto\t{nome}\t{idioma}\t{e}"),
                }
            }
            (Identificador::Numero(TIPO_VERSAO), _) => match recursos::versao(r.dados) {
                Ok(v) => {
                    let n = |x: [u16; 4]| x.map(|p| p.to_string()).join(".");
                    let _ = writeln!(o, "versao\t{idioma}\t{}\t{}", n(v.arquivo), n(v.produto));
                    for t in v.textos {
                        let (a, b, c) = (escapar(&t.tabela), escapar(&t.nome), escapar(&t.valor));
                        let _ = writeln!(o, "rotulo\t{idioma}\t{a}\t{b}\t{c}");
                    }
                }
                Err(e) => _ = writeln!(o, "invalido\tversao\t{nome}\t{idioma}\t{e}"),
            },
            _ => {}
        }
    }
    Ok(o)
}
