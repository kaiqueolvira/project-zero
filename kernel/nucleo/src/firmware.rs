//! Acesso às tabelas ACPI na memória física.

use crate::memoria::espelho;
use basculante_comum::acpi::{self, Configuracao, Controladores, Cronometro, Energia, MAXIMO_CONFIGURACOES};

pub struct Achados {
    pub controladores: Option<Controladores>,
    pub cronometro: Option<Cronometro>,
    pub energia: Option<Energia>,
    pub configuracoes: Option<[Option<Configuracao>; MAXIMO_CONFIGURACOES]>,
}

fn bytes(fisico: u64, n: usize, limite: u64) -> Option<&'static [u8]> {
    if fisico == 0 || fisico.checked_add(n as u64)? > limite {
        return None;
    }
    // SAFETY: dentro do espelho; a ACPI fica em memória que o kernel nunca entrega nem altera.
    Some(unsafe { core::slice::from_raw_parts(espelho(fisico), n) })
}

pub fn ler(rsdp: u64, limite: u64) -> Achados {
    let mut a = Achados { controladores: None, cronometro: None, energia: None, configuracoes: None };
    let tabela = |e| bytes(e, acpi::tamanho(bytes(e, acpi::CABECALHO, limite)?)?, limite);
    let Some(raiz) = bytes(rsdp, 36, limite).and_then(acpi::raiz) else { return a };
    let Some(lista) = tabela(raiz.endereco).filter(|t| acpi::assinatura(t).is_some()) else {
        return a;
    };
    let mut desligado = None;
    for t in acpi::itens(lista, raiz.itens_de_8).filter_map(tabela) {
        a.controladores = a.controladores.or_else(|| acpi::controladores(t));
        a.cronometro = a.cronometro.or_else(|| acpi::cronometro(t));
        a.configuracoes = a.configuracoes.or_else(|| acpi::configuracoes(t));
        let codigo = match acpi::energia(t) {
            Some((e, onde)) => {
                a.energia = Some(e);
                tabela(onde)
            }
            None => (acpi::assinatura(t) == Some(*b"SSDT")).then_some(t),
        };
        desligado = desligado.or_else(|| acpi::desligado(codigo?));
    }
    // Sem o tipo de sono, não há como desligar.
    a.energia = a.energia.zip(desligado).map(|(e, desligado)| Energia { desligado, ..e });
    a
}
