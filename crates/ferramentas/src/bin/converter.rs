//! Converte texto nas páginas de código com estado para `testes/diferencial/paginas.py` conferir
//! com o Windows. Cada pedido, com números de 32 bits: página, espaço (0 é sem limite), 1 para
//! recusar o que não tem sentido, 1 para escrever em vez de ler, tamanho e texto (letras de 16 bits
//! na escrita, bytes na leitura). A resposta: estado (0 certo, 1 faltou espaço, 2 recusado), tamanho
//! e o que foi gravado.

use basculante_formatos::nls::estado::{Convertido, Pagina7};
use std::io::{Read, Write};
use std::process::ExitCode;

fn pegar(resto: &mut &[u8], n: usize) -> Option<Vec<u8>> {
    let (antes, depois) = resto.split_at_checked(n)?;
    *resto = depois;
    Some(antes.to_vec())
}

fn numero(resto: &mut &[u8]) -> Option<u32> {
    Some(u32::from_le_bytes(pegar(resto, 4)?.try_into().ok()?))
}

fn resposta<T: Copy, const N: usize>(
    c: &Convertido<T>,
    cabe: u32,
    bytes: fn(T) -> [u8; N],
) -> Vec<u8> {
    let cabe = if cabe == 0 { usize::MAX } else { cabe as usize };
    let vai = c.cabem(cabe);
    let estado: u32 = match () {
        () if c.falta_espaco(cabe) => 1,
        () if c.recusado => 2,
        () => 0,
    };
    let mut saida = estado.to_le_bytes().to_vec();
    saida.extend((vai as u32).to_le_bytes());
    saida.extend(c.tudo[..vai].iter().flat_map(|l| bytes(*l)));
    saida
}

fn responder(resto: &mut &[u8]) -> Option<Vec<u8>> {
    let pagina = Pagina7::nova(numero(resto)?)?;
    let cabe = numero(resto)?;
    let recusar = numero(resto)? != 0;
    let escrever = numero(resto)? != 0;
    let n = numero(resto)? as usize;
    Some(if escrever {
        let texto: Vec<u16> = pegar(resto, n * 2)?
            .as_chunks()
            .0
            .iter()
            .map(|p| u16::from_le_bytes(*p))
            .collect();
        resposta(&pagina.escrever(&texto, recusar), cabe, |b: u8| [b])
    } else {
        let texto = pegar(resto, n)?;
        resposta(&pagina.ler(&texto, recusar), cabe, u16::to_le_bytes)
    })
}

fn main() -> ExitCode {
    let mut pedidos = Vec::new();
    if std::io::stdin().read_to_end(&mut pedidos).is_err() {
        return ExitCode::FAILURE;
    }
    let mut resto = &pedidos[..];
    let mut saida = Vec::new();
    while !resto.is_empty() {
        let Some(r) = responder(&mut resto) else {
            eprintln!("converter: pedido incompleto");
            return ExitCode::FAILURE;
        };
        saida.extend(r);
    }
    match std::io::stdout().write_all(&saida) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
