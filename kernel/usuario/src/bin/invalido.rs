//! Faz uma coisa proibida, escolhida pelo argumento. Se sobreviver, sai com 0.
#![no_std]
#![no_main]

use basculante_usuario::*;

include!("../proibido.rs");

#[no_mangle]
extern "C" fn inicio(caso: u64) -> ! {
    fazer(caso);
    sair(0)
}
