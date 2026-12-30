//! Lugares no disco para as páginas que não cabem na memória (spec K03).
//!
//! Só usa um disco que comece com a nossa marca; qualquer outro é deixado como está.

use crate::celula::Celula;
use crate::dispositivo::Resultado;
use crate::{despejo, memoria, rastro};
use crate::disco::{Disco, Pedido};
use basculante_comum::quadros::Quadros;
use basculante_comum::rastro::FALHA_DE_DISCO;
use basculante_comum::PAGINA;

pub const MARCA: &[u8] = b"BASCULANTE TROCA";
const SETORES: u64 = PAGINA / 512;

struct Troca {
    disco: Disco,
    lugares: Quadros<'static>,
    total: u64,
}

static TROCA: Celula<Option<Troca>> = Celula::nova(None);

/// Passa a usar o disco. A primeira página dele guarda a marca e nunca é usada.
pub fn instalar(mut disco: Disco) -> Result<u64, &'static str> {
    let total = disco.setores / SETORES;
    let palavras = Quadros::palavras(total);
    let bytes = (palavras as u64 * 8).div_ceil(PAGINA);
    let e = memoria::com(|g| g.seguidos(bytes)).ok_or("sem memória para o mapa da troca")?;
    // SAFETY: quadros recém-obtidos, no espelho, que ninguém mais usa nem devolve.
    let mapa = unsafe {
        memoria::espelho(e).write_bytes(0, (bytes * PAGINA) as usize);
        core::slice::from_raw_parts_mut(memoria::espelho(e).cast::<u64>(), palavras)
    };
    let mut lugares = Quadros::novo(mapa, total);
    // As primeiras páginas são do relatório de falha.
    (1 + despejo::RESERVADAS..total).for_each(|i| _ = lugares.liberar(i));
    let n = lugares.livres();
    despejo::preparar(&mut disco)?;
    TROCA.com(|t| *t = Some(Troca { disco, lugares, total: n }));
    Ok(n)
}

pub fn lugares() -> u64 {
    TROCA.com(|t| t.as_ref().map_or(0, |t| t.total))
}

pub fn livres() -> u64 {
    TROCA.com(|t| t.as_ref().map_or(0, |t| t.lugares.livres()))
}

pub fn reservar() -> Option<u64> {
    TROCA.com(|t| t.as_mut()?.lugares.pegar())
}

pub fn liberar(lugar: u64) {
    let certo = TROCA.com(|t| t.as_mut().is_some_and(|t| t.lugares.liberar(lugar)));
    assert!(certo, "lugar {lugar} da troca devolvido duas vezes");
}

/// O disco inteiro, para quem cuida das páginas reservadas.
pub fn no_disco<R>(f: impl FnOnce(&mut Disco) -> Resultado<R>) -> Resultado<R> {
    TROCA.tentar(|t| f(&mut t.as_mut().ok_or("sem disco de troca")?.disco)).ok_or("o disco de troca está em uso")?
}

fn pedir(gravar: bool, lugar: u64, quadro: u64) -> Option<()> {
    let (setor, onde, bytes) = (lugar * SETORES, quadro, PAGINA as u32);
    let p = if gravar { Pedido::Gravar { setor, onde, bytes } } else { Pedido::Ler { setor, onde, bytes } };
    let r = TROCA.com(|t| t.as_mut()?.disco.pedir(p, false).ok());
    if r.is_none() {
        rastro::anotar(FALHA_DE_DISCO, 0, lugar * SETORES, gravar.into());
        crate::diga!("[kernel] troca: o disco falhou no lugar {lugar}");
    }
    r
}

pub fn gravar(lugar: u64, quadro: u64) -> Option<()> {
    pedir(true, lugar, quadro)
}
pub fn ler(lugar: u64, quadro: u64) -> Option<()> {
    pedir(false, lugar, quadro)
}
