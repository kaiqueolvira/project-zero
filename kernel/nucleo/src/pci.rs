//! Acesso ao barramento PCI pelas portas antigas (spec D01).

use crate::cpu::{entrar32, sair32};
use crate::memoria;
use crate::relogio;
pub use basculante_comum::pci::*;

pub struct Portas;

impl Portas {
    fn escolher(l: Lugar, p: u8) {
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
    fn ler(&mut self, l: Lugar, p: u8) -> u32 {
        Self::escolher(l, p);
        // SAFETY: leitura da posição escolhida.
        unsafe { entrar32(0xcfc) }
    }
    fn gravar(&mut self, l: Lugar, p: u8, v: u32) {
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
