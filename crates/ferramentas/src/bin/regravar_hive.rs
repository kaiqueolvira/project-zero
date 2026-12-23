//! Lê um arquivo binário do registro e grava outro com o mesmo conteúdo.
//! Uso: `regravar_hive <3 a 6> <entrada> <saída> [arquivo de onde tirar a segurança]`

use basculante_formatos::hive::{gravar, Chave, Hive, Nova};
use basculante_formatos::Erro;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [versao, entrada, saida, outro @ ..] = &args[..] else {
        return Err("uso: regravar_hive <3 a 6> <entrada> <saída> [segurança]".into());
    };
    let dados = std::fs::read(entrada)?;
    let h = Hive::abrir(&dados)?;
    let mut segurancas = Vec::new();
    let raiz = copiar(&h, &h.raiz()?, &mut segurancas, 0)?;
    let modelo = outro.first().map(std::fs::read).transpose()?;
    if let Some(m) = &modelo {
        let m = Hive::abrir(m)?;
        let unica = m.seguranca(&m.raiz()?)?.to_vec();
        let todas = vec![&unica[..]; segurancas.len()];
        std::fs::write(saida, gravar(&raiz, &todas, versao.parse()?, 0)?)?;
    } else {
        std::fs::write(saida, gravar(&raiz, &segurancas, versao.parse()?, 0)?)?;
    }
    Ok(())
}

fn copiar<'a>(
    h: &Hive<'a>,
    c: &Chave,
    segurancas: &mut Vec<&'a [u8]>,
    nivel: u32,
) -> Result<Nova<'a>, Erro> {
    let s = h.seguranca(c)?;
    let seguranca = segurancas.iter().position(|x| *x == s).unwrap_or_else(|| {
        segurancas.push(s);
        segurancas.len() - 1
    });
    let filhas = if nivel < 512 {
        h.filhas(c)?
    } else {
        Vec::new()
    };
    let filhas = filhas.iter().map(|f| copiar(h, f, segurancas, nivel + 1));
    Ok(Nova {
        nome: c.nome.clone(),
        modificada: c.modificada,
        classe: c.classe.clone(),
        seguranca,
        valores: h.valores(c)?,
        filhas: filhas.collect::<Result<_, _>>()?,
    })
}
