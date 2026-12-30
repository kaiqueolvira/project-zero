//! Acha os dispositivos do barramento e entrega cada um a quem sabe usá-lo.

use crate::diga;
use crate::disco;
use crate::nvme::Nvme;
use crate::pci::{self, Funcao, Lugar, Portas};
use basculante_comum::acpi::{Configuracao, MAXIMO_CONFIGURACOES};
use crate::{ahci, e1000, rede, usb, virtio};

/// Devolve se todos os dispositivos conhecidos funcionaram.
pub fn iniciar(tela: (u32, u32), configuracao: Option<[Option<Configuracao>; MAXIMO_CONFIGURACOES]>) -> bool {
    let mut achados = [None::<Funcao>; 64];
    let mut n = 0;
    pci::visitar(configuracao, |f| {
        let Lugar { segmento, barramento: b, dispositivo: d, funcao: u } = f.lugar;
        let [c, s, i] = f.classe;
        // O segmento só aparece quando há mais de um.
        if segmento != 0 {
            diga!("pci segmento {segmento:04x}:");
        }
        diga!("pci {b:02x}:{d:02x}.{u} {:04x}:{:04x} classe {c:02x}{s:02x}{i:02x}", f.fabricante, f.modelo);
        let estendidas = pci::estendidas(&mut Portas, f.lugar).count();
        if estendidas > 0 {
            diga!("  {estendidas} capacidades estendidas");
        }
        if let Some(s) = pci::numero_de_serie(&mut Portas, f.lugar) {
            diga!("  número de série {:016x}", u64::from_be_bytes(s));
        }
        if n < achados.len() {
            achados[n] = Some(f);
            n += 1;
        }
    });
    let mut certo = true;
    for f in achados.into_iter().flatten() {
        let r = match (f.fabricante, f.classe) {
            (0x1af4, _) => virtio::iniciar(&f, tela),
            (_, [1, 8, 2]) => Some(("disco", Nvme::abrir(f.lugar).and_then(|d| disco::estrear(d, "NVMe")))),
            (_, [1, 6, 1]) => Some(("disco", ahci::iniciar(f.lugar))),
            (0x8086, [2, 0, 0]) if e1000::serve(f.modelo) => {
                Some(("rede", e1000::Intel::abrir(f.lugar, f.modelo).and_then(|p| rede::estrear(rede::Aparelho::Intel(p)))))
            }
            (_, [0x0c, 3, 0x30]) => Some(("USB", usb::abrir(f.lugar))),
            _ => None,
        };
        if let Some((nome, Err(m))) = r {
            diga!("{nome}: FALHOU: {m}");
            certo = false;
        }
    }
    certo
}
