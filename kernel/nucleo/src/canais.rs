//! Chamadas de portas e canais (spec K10).

use crate::chamadas::{aqui, curto, esperar, ler_bytes, limite, nome};
use crate::fichas::{entregar, ler_descritor};
use crate::processos::{self, handle};
use alloc::vec::Vec;
use basculante_comum::estado::{Confianca, Erro, MAXIMO_ANEXOS, TEMPO_ESGOTADO};

/// Tamanho da mensagem e, na metade alta, quantos anexos ela tem.
fn medidas(bytes: usize, anexos: usize) -> u64 {
    bytes as u64 | (anexos as u64) << 32
}

fn enviar(canal: u64, onde: u64, bytes: u64, anexos: u64, quantos: u64) -> Result<u64, Erro> {
    let dados = ler_bytes(onde, bytes)?;
    let lista = ler_bytes(anexos, quantos * 8)?;
    let n = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let anexos: Vec<_> = lista.chunks(8).map(|v| (n(v), Some(n(&v[4..])).filter(|a| *a != u32::MAX))).collect();
    aqui(|x, p| x.estado.enviar(p, handle(canal)?, dados, &anexos).map(|_| 0))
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
        // Enviar: canal, bytes e anexos, cada um com handle e direitos (tudo ligado mantém). A
        // metade alta do último número diz quantos milissegundos esperar por espaço na conta.
        73 => {
            let (quantos, ms) = (e as u32 as u64, e >> 32);
            if quantos > MAXIMO_ANEXOS as u64 {
                return Err(Erro::Parametro);
            }
            let ms = if ms == u32::MAX.into() { u64::MAX } else { ms };
            let fim = processos::com(|x| limite(x.quem().1, ms).map(|l| x.estado.agora().saturating_add(l)));
            loop {
                let r = enviar(a, b, c, d, quantos);
                if ms == 0 || !matches!(r, Err(Erro::Ocupado)) {
                    return r;
                }
                // Nada fica alocado durante a espera: a thread pode ser encerrada nela.
                let r = esperar(|x, p| {
                    // Alguém pode ter liberado a conta desde a tentativa.
                    if x.estado.cabe_enviar(p, c as usize) {
                        return Ok(Some(0));
                    }
                    let o = x.estado.espaco_para_enviar(p)?;
                    let resta = fim.map(|f| f.saturating_sub(x.estado.agora()));
                    x.estado.esperar([o].into(), false, resta)
                })?;
                if r == TEMPO_ESGOTADO {
                    return Err(Erro::Ocupado);
                }
            }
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
