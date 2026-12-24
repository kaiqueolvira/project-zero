//! Acesso ao barramento PCI (spec D01): pelas portas antigas no que elas alcançam, que são os
//! primeiros 256 bytes do segmento 0, e pela memória no resto.

use crate::cpu::{entrar32, sair32};
use crate::memoria;
use crate::relogio;
use crate::celula::Celula;
use basculante_comum::acpi::{Configuracao, MAXIMO_CONFIGURACOES};
pub use basculante_comum::pci::*;

/// Onde a configuração inteira aparece na memória, segundo a ACPI.
static NA_MEMORIA: Celula<[Option<Configuracao>; MAXIMO_CONFIGURACOES]> = Celula::nova([None; MAXIMO_CONFIGURACOES]);

/// Endereço de um registrador na memória, se a ACPI disse onde está o barramento dele.
fn na_memoria(l: Lugar, p: u16) -> Option<*mut u32> {
    let c = NA_MEMORIA.com(|v| {
        v.iter().flatten().find(|c| c.segmento == l.segmento && (c.primeiro..=c.ultimo).contains(&l.barramento)).copied()
    })?;
    let e = c.base
        + (u64::from(l.barramento) << 20 | u64::from(l.dispositivo) << 15 | u64::from(l.funcao) << 12)
        + u64::from(p & 0xffc);
    memoria::mapear_dispositivo(e, 4).ok().map(|e| e as *mut u32)
}

/// Visita as funções de todos os segmentos que a ACPI descreve ou, sem ela, só as do 0.
pub fn visitar(na_memoria: Option<[Option<Configuracao>; MAXIMO_CONFIGURACOES]>, mut f: impl FnMut(Funcao)) {
    let v = na_memoria.unwrap_or_default();
    NA_MEMORIA.com(|x| *x = v);
    enumerar(&mut Portas, 0, (0, 255), |_, x| f(x));
    for c in v.iter().flatten().filter(|c| c.segmento != 0) {
        enumerar(&mut Portas, c.segmento, (c.primeiro, c.ultimo), |_, x| f(x));
    }
}

pub struct Portas;

impl Portas {
    /// As portas não alcançam a área estendida nem os outros segmentos.
    fn alcanca(l: Lugar, p: u16) -> bool {
        l.segmento == 0 && p < 256
    }

    fn escolher(l: Lugar, p: u16) {
        let e = 1 << 31
            | u32::from(l.barramento) << 16
            | u32::from(l.dispositivo) << 11
            | u32::from(l.funcao) << 8
            | u32::from(p & !3);
        // SAFETY: só seleciona a posição de configuração.
        unsafe { sair32(0xcf8, e) }
    }
}

impl Acesso for Portas {
    fn ler(&mut self, l: Lugar, p: u16) -> u32 {
        if !Self::alcanca(l, p) {
            // SAFETY: registrador de configuração, mapeado sem cache.
            return na_memoria(l, p).map_or(u32::MAX, |e| unsafe { e.read_volatile() });
        }
        Self::escolher(l, p);
        // SAFETY: leitura da posição escolhida.
        unsafe { entrar32(0xcfc) }
    }
    fn gravar(&mut self, l: Lugar, p: u16, v: u32) {
        if !Self::alcanca(l, p) {
            if let Some(e) = na_memoria(l, p) {
                // SAFETY: como na leitura; os chamadores só mudam capacidades conhecidas.
                unsafe { e.write_volatile(v) }
            }
            return;
        }
        Self::escolher(l, p);
        // SAFETY: os chamadores só mudam o registrador de comando e as capacidades conhecidas.
        unsafe { sair32(0xcfc, v) }
    }
}

/// Permite ao dispositivo responder na memória e lê-la por conta própria, sem a linha antiga
/// de interrupção.
pub fn ligar(l: Lugar) {
    let v = Portas.ler(l, 4);
    // Metade alta em zero: ali, gravar 1 apagaria avisos de erro.
    Portas.gravar(l, 4, v & 0xffff | 1 << 1 | 1 << 2 | 1 << 10);
}

/// Faz a entrada 0 da tabela MSI-X mandar `vetor` a este processador.
pub fn ligar_msix(l: Lugar, vetor: u8) -> Result<(), &'static str> {
    let p = capacidades(&mut Portas, l).find(|c| c.1 == 0x11).ok_or("sem MSI-X")?.0;
    let tabela = Portas.ler(l, p + 4);
    let base = regiao(&mut Portas, l, (tabela & 7) as u8).ok_or("tabela MSI-X sem endereço")?;
    let e = memoria::mapear_dispositivo(base + u64::from(tabela & !7), 16)
        .map_err(|_| "não mapeou a tabela MSI-X")?;
    let v = Portas.ler(l, p);
    Portas.gravar(l, p, v & !(1 << 30) | 1 << 31);
    let destino = 0xfee0_0000 | u32::from(relogio::identidade()) << 12;
    for (i, v) in [destino, 0, u32::from(vetor), 0].into_iter().enumerate() {
        // SAFETY: os 16 bytes da entrada 0, mapeados acima.
        unsafe { (e as *mut u32).add(i).write_volatile(v) }
    }
    Ok(())
}

/// Faz a interrupção única do MSI mandar `vetor` a este processador.
pub fn ligar_msi(l: Lugar, vetor: u8) -> Result<(), &'static str> {
    let p = capacidades(&mut Portas, l).find(|c| c.1 == 5).ok_or("sem MSI")?.0;
    let v = Portas.ler(l, p);
    let de_64 = v & 1 << 23 != 0;
    Portas.gravar(l, p + 4, 0xfee0_0000 | u32::from(relogio::identidade()) << 12);
    if de_64 {
        Portas.gravar(l, p + 8, 0);
    }
    let dado = p + if de_64 { 12 } else { 8 };
    Portas.gravar(l, dado, Portas.ler(l, dado) & !0xffff | u32::from(vetor));
    // Ligada e com uma mensagem só.
    Portas.gravar(l, p, v & !(7 << 20) | 1 << 16);
    Ok(())
}
