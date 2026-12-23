//! Chamadas de portas e canais (spec K10).

use crate::chamadas::{aqui, curto, ler_bytes, nome};
use crate::fichas::{entregar, ler_descritor};
use crate::processos::handle;
use alloc::vec::Vec;
use basculante_comum::estado::{Confianca, Erro, MAXIMO_ANEXOS};

/// Tamanho da mensagem e, na metade alta, quantos anexos ela tem.
fn medidas(bytes: usize, anexos: usize) -> u64 {
    bytes as u64 | (anexos as u64) << 32
}

pub fn atender(numero: u64, [a, b, c, d, e]: [u64; 5]) -> Result<u64, Erro> {
    match numero {
        // Porta nova: nome, quantas ligações podem esperar e descritor.
        70 => {
            let n = nome(a, b)?.ok_or(Erro::Parametro)?;
            let g = ler_descritor(d)?;
            aqui(|x, p| x.estado.criar_porta(p, n, curto(c)?, g.as_ref()).map(u64::from))
        }
        // Ligar-se: nome e confiança em quem atende (0 anônimo, 1 identificar, 2 representar).
        71 => {
            let n = nome(a, b)?.ok_or(Erro::Parametro)?;
            let confianca = match c {
                0 => Confianca::Anonimo,
                1 => Confianca::Identificar,
                2 => Confianca::Representar,
                _ => return Err(Erro::Parametro),
            };
            aqui(|x, p| x.estado.ligar(p, &n, confianca).map(u64::from))
        }
        72 => aqui(|x, p| x.estado.atender(p, handle(a)?).map(u64::from)),
        // Enviar: canal, bytes e anexos, cada um com handle e direitos (tudo ligado mantém).
        73 => {
            if e > MAXIMO_ANEXOS as u64 {
                return Err(Erro::Parametro);
            }
            let dados = ler_bytes(b, c)?;
            let lista = ler_bytes(d, e * 8)?;
            let n = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
            let anexos: Vec<_> = lista.chunks(8).map(|v| (n(v), Some(n(&v[4..])).filter(|a| *a != u32::MAX))).collect();
            aqui(|x, p| x.estado.enviar(p, handle(a)?, dados, &anexos).map(|_| 0))
        }
        // Receber: canal, lugar e tamanho para os bytes e para os handles. Se algo não cabe, a
        // mensagem continua à espera.
        74 => aqui(|x, p| {
            let h = handle(a)?;
            let (dados, anexos) = x.estado.proxima_mensagem(p, h)?;
            if dados.len() as u64 > c || anexos as u64 > e {
                return Err(Erro::Limite);
            }
            let dados = dados.to_vec();
            x.copiar_ao_usuario(p, b, &dados)?;
            // Confere o lugar dos handles antes de abri-los.
            x.copiar_ao_usuario(p, d, &[0; MAXIMO_ANEXOS * 4][..anexos * 4])?;
            let abertos: Vec<u8> = x.estado.tirar_mensagem(p, h)?.iter().flat_map(|h| h.to_le_bytes()).collect();
            x.copiar_ao_usuario(p, d, &abertos)?;
            Ok(medidas(dados.len(), anexos))
        }),
        75 => aqui(|x, p| x.estado.proxima_mensagem(p, handle(a)?).map(|(d, n)| medidas(d.len(), n))),
        // Quem está do outro lado: o número do processo ou, com um lugar para ela, a ficha.
        76 => aqui(|x, p| {
            let (processo, ficha) = x.estado.outro_lado(p, handle(a)?)?;
            if b == 0 {
                return Ok(processo.into());
            }
            let dados = ficha.ok_or(Erro::NaoEncontrado)?.gravar();
            entregar(x, p, b, c, &dados)
        }),
        _ => aqui(|x, p| {
            let (t, _) = x.quem();
            x.estado.agir_como_outro(t, p, handle(a)?).map(|_| 0)
        }),
    }
}
