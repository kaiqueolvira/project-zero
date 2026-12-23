//! Lista o conteúdo de arquivos binários do registro, uma informação por linha, separada por TAB.
//! Uso: `lerhive <arquivo>...`

use basculante_ferramentas::{crc32, escapar};
use basculante_formatos::hive::{Chave, Hive};
use basculante_formatos::Erro;
use std::process::ExitCode;

fn main() -> ExitCode {
    let arquivos: Vec<_> = std::env::args_os().skip(1).collect();
    if arquivos.is_empty() {
        eprintln!("uso: lerhive <arquivo>...");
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

fn mostrar(dados: &[u8]) -> Result<(), Erro> {
    let h = Hive::abrir(dados)?;
    println!("versao\t1.{}\t{}", h.versao, h.completo);
    let mut raiz = h.raiz()?;
    raiz.nome.clear();
    andar(&h, &raiz, "", 0)
}

fn andar(h: &Hive, c: &Chave, caminho: &str, nivel: u32) -> Result<(), Erro> {
    /// O registro não passa disto; mais que isto só em arquivo que aponta para si mesmo.
    const MAXIMO: u32 = 512;
    let seguranca = h.seguranca(c)?;
    let classe: Vec<u16> = c
        .classe
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| u16::from_le_bytes(*p))
        .collect();
    println!(
        "chave\t{caminho}\t{}\t{}\t{}",
        escapar(&classe),
        c.modificada,
        seguranca
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    for v in h.valores(c)? {
        println!(
            "valor\t{caminho}\t{}\t{}\t{}\t{:08x}",
            escapar(&v.nome),
            v.tipo,
            v.dados.len(),
            crc32(&v.dados)
        );
    }
    if nivel < MAXIMO {
        for f in h.filhas(c)? {
            andar(h, &f, &format!("{caminho}/{}", escapar(&f.nome)), nivel + 1)?;
        }
    }
    Ok(())
}
