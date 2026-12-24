//! Responde chaves de ordenação e comparações para `testes/diferencial/ordem.py` conferir com o
//! Windows. Na entrada, um pedido atrás do outro, com números de 32 bits menos os textos, de 16:
//! tamanho do nome do idioma, nome, opções, tamanho do primeiro texto, texto, tamanho do segundo,
//! texto. Segundo texto de tamanho 0xffffffff pede a chave do primeiro. Com o bit 31 nas opções, é
//! uma busca do segundo no primeiro, e os bits 20 a 23 dizem onde.
//! Na saída, para cada pedido, o tamanho da resposta e a resposta.

use basculante_formatos::nls::ordem::{achar, chave, comparar, ordens, Onde};
use std::io::{Read, Write};
use std::process::ExitCode;

struct Pedidos(std::vec::IntoIter<u8>);

impl Pedidos {
    fn numero(&mut self) -> Option<u32> {
        let mut n = [0; 4];
        for b in &mut n {
            *b = self.0.next()?;
        }
        Some(u32::from_le_bytes(n))
    }
    fn texto(&mut self, n: u32) -> Option<Vec<u16>> {
        (0..n)
            .map(|_| Some(u16::from_le_bytes([self.0.next()?, self.0.next()?])))
            .collect()
    }
}

fn responder(p: &mut Pedidos) -> Option<Vec<u8>> {
    let n = p.numero()?;
    let nome = String::from_utf16(&p.texto(n)?).ok()?;
    let opcoes = p.numero()?;
    let n = p.numero()?;
    let a = p.texto(n)?;
    let ordem = ordens().do_nome(&nome.to_lowercase().replace('_', "-")).0;
    Some(match p.numero()? {
        u32::MAX => {
            let partes = chave(ordem, &a, opcoes);
            partes.into_iter().flat_map(|p| p.0).collect()
        }
        n if opcoes >> 31 != 0 => {
            let onde = match opcoes >> 20 & 15 {
                1 => Onde::NoComeco,
                2 => Onde::NoFim,
                4 => Onde::DoComeco,
                _ => Onde::DoFim,
            };
            let resto = opcoes & 0x7f0f_ffff;
            let achado = achar(ordem, &a, &p.texto(n)?, resto, onde);
            let (i, n) = achado.map_or((-1, 0), |(i, n)| (i as i32, n as i32));
            [i, n].map(i32::to_le_bytes).concat()
        }
        n => vec![2_u8.wrapping_add_signed(comparar(ordem, &a, &p.texto(n)?, opcoes) as i8)],
    })
}

fn main() -> ExitCode {
    let mut entrada = Vec::new();
    if let Err(e) = std::io::stdin().read_to_end(&mut entrada) {
        eprintln!("não consegui ler: {e}");
        return ExitCode::FAILURE;
    }
    let mut pedidos = Pedidos(entrada.into_iter());
    let mut saida = Vec::new();
    while let Some(r) = responder(&mut pedidos) {
        saida.extend((r.len() as u32).to_le_bytes());
        saida.extend(r);
    }
    match std::io::stdout().write_all(&saida) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}
