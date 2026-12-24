//! `hostname`: o nome do computador. Requisitos em `specs/U06/SPEC.md`, R42.
#![no_std]
#![no_main]

use utilitarios::argumentos::{como_em_c, resto_da_linha};
use utilitarios::*;

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetComputerNameExW(tipo: u32, para: *mut u16, cabe: *mut u32) -> i32;
}

#[no_mangle]
extern "C" fn entrada() -> ! {
    match como_em_c(resto_da_linha()).first() {
        None => (),
        Some(a) if a[..] == [47, 63] || a[..] == [45, 63] => {
            ajudar(fala(
                "Mostra o nome deste computador.\n\nhostname\n",
                "Shows the name of this computer.\n\nhostname\n",
            ));
            sair(1)
        }
        Some(_) => {
            reclamar(
                fala(
                    "hostname: o nome não pode ser trocado por aqui.",
                    "hostname: the name cannot be changed here.",
                ),
                None,
            );
            sair(1)
        }
    }
    const NA_REDE: u32 = 1;
    let mut nome = [0u16; 300];
    let mut n = nome.len() as u32;
    // SAFETY: `n` diz o tamanho do espaço.
    if unsafe { GetComputerNameExW(NA_REDE, nome.as_mut_ptr(), &mut n) } == 0 {
        reclamar(
            fala(
                "hostname: nome não disponível.",
                "hostname: name not available.",
            ),
            None,
        );
        sair(1)
    }
    let mut s = Saida::padrao();
    s.por(&texto::codificar(
        pagina_do_terminal(true),
        &nome[..n as usize],
    ));
    s.por(b"\r\n");
    s.gravar();
    sair(0)
}
