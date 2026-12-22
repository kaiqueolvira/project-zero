//! Acesso às tabelas ACPI na memória física.

use crate::memoria::espelho;
use basculante_comum::acpi::{self, Controladores, Cronometro};

pub struct Achados {
    pub controladores: Option<Controladores>,
    pub cronometro: Option<Cronometro>,
}

fn bytes(fisico: u64, n: usize, limite: u64) -> Option<&'static [u8]> {
    if fisico == 0 || fisico.checked_add(n as u64)? > limite {
        return None;
    }
    // SAFETY: dentro do espelho; a ACPI fica em memória que o kernel nunca entrega nem altera.
    Some(unsafe { core::slice::from_raw_parts(espelho(fisico), n) })
}

pub fn ler(rsdp: u64, limite: u64) -> Achados {
    let mut a = Achados { controladores: None, cronometro: None };
    let tabela = |e| bytes(e, acpi::tamanho(bytes(e, acpi::CABECALHO, limite)?)?, limite);
    let Some(raiz) = bytes(rsdp, 36, limite).and_then(acpi::raiz) else { return a };
    let Some(lista) = tabela(raiz.endereco).filter(|t| acpi::assinatura(t).is_some()) else {
        return a;
    };
    for t in acpi::itens(lista, raiz.itens_de_8).filter_map(tabela) {
        a.controladores = a.controladores.or_else(|| acpi::controladores(t));
        a.cronometro = a.cronometro.or_else(|| acpi::cronometro(t));
    }
    a
}
