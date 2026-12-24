//! Anotação do que acontece no kernel e as chamadas que a leem (spec K12).

use crate::celula::Celula;
use crate::interrupcoes::{indice, Quadro};
use crate::processos::{com, Exec};
use crate::relogio;
use basculante_comum::estado::{Erro, Id};
use basculante_comum::rastro::*;

/// Ler o que o sistema inteiro faz exige o mesmo privilégio que no Windows, o de medir o sistema.
const PRIVILEGIO_MEDIR: u32 = 11;
/// Quantos são lidos por vez.
const POR_VEZ: usize = 32;

static RASTRO: Celula<Rastro<1024>> = Celula::nova(Rastro::novo());

pub fn anotar(tipo: u16, processo: Id, a: u64, b: u64) {
    // Se o anel está em uso, a falha aconteceu dentro dele: não há o que anotar.
    RASTRO.tentar(|r| {
        if r.quer(tipo) {
            let hora = relogio::pulsos() * (10_000_000 / relogio::PULSOS_POR_SEGUNDO);
            r.anotar(Evento { hora, tipo, processador: indice() as u16, processo, a, b });
        }
    });
}

pub fn quer(tipo: u16) -> bool {
    RASTRO.tentar(|r| r.quer(tipo)).unwrap_or(false)
}

/// Copia os mais novos que cabem. Devolve quantos bytes usou.
pub fn copiar(b: &mut [u8]) -> usize {
    RASTRO
        .tentar(|r| {
            let (de, n) = r.desde(0);
            let cabem = (b.len() / BYTES).min(n.len());
            let pula = de + (n.len() - cabem) as u64;
            let (_, i) = r.desde(pula);
            i.zip(b.as_chunks_mut::<BYTES>().0).for_each(|(e, b)| *b = e.bytes());
            cabem * BYTES
        })
        .unwrap_or(0)
}

pub fn atender(numero: u64, [a, b, c, ..]: [u64; 5]) -> Result<u64, Erro> {
    match numero {
        // Ler: a partir de qual, onde pôr e quantos cabem. Grava o número do primeiro (8 bytes) e os
        // acontecimentos; devolve quantos foram.
        91 => {
            com(|x| x.estado.tem_privilegio(x.quem().1, PRIVILEGIO_MEDIR))?;
            let (mut proximo, mut feitos, mut primeiro) = (a, 0, None);
            while feitos < c {
                let mut e = [[0; BYTES]; POR_VEZ];
                let quer = (c - feitos).min(POR_VEZ as u64) as usize;
                let (de, n) = RASTRO.com(|r| {
                    let (de, i) = r.desde(proximo);
                    let n = i.len().min(quer);
                    // Se o anel andou no meio da leitura, para: os números precisam ser seguidos.
                    if primeiro.is_some() && de != proximo {
                        return (de, 0);
                    }
                    i.zip(&mut e[..n]).for_each(|(v, e)| *e = v.bytes());
                    (de, n)
                });
                primeiro.get_or_insert(de);
                if n == 0 {
                    break;
                }
                let onde = c.checked_mul(BYTES as u64).and(b.checked_add(8 + feitos * BYTES as u64));
                escrever(onde.ok_or(Erro::MemoriaInvalida)?, e[..n].as_flattened())?;
                feitos += n as u64;
                proximo = de + n as u64;
            }
            escrever(b, &primeiro.unwrap_or(a).to_le_bytes())?;
            Ok(feitos)
        }
        // Escolher os tipos anotados. Devolve os de antes.
        92 => {
            com(|x| x.estado.tem_privilegio(x.quem().1, PRIVILEGIO_MEDIR))?;
            let quais = u32::try_from(a).ok().filter(|q| q & !TODOS == 0).ok_or(Erro::Parametro)?;
            Ok(RASTRO.com(|r| core::mem::replace(&mut r.quais, quais)).into())
        }
        // Nota de um programa.
        _ => {
            anotar(NOTA, com(|x| x.quem().1), a, b);
            Ok(0)
        }
    }
}

fn escrever(onde: u64, b: &[u8]) -> Result<(), Erro> {
    com(|x: &mut Exec| {
        let (_, p) = x.quem();
        x.copiar_ao_usuario(p, onde, b)
    })
}

pub fn chamada(q: &Quadro) {
    if quer(CHAMADA) {
        anotar(CHAMADA, com(|x| x.quem().1), q.rax, q.rdi);
    }
}
