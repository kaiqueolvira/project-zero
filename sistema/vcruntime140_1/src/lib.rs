//! Parte da biblioteca C que tem arquivo próprio no Windows. Tudo fica na `ucrtbase`: esta DLL só
//! existe para quem a pede (o repasse vem com as exceções de C++). Requisitos em `specs/A07/SPEC.md`.
#![no_std]

#[panic_handler]
fn panico(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

/// Ponto de entrada: não há nada a preparar.
#[no_mangle]
pub extern "system" fn entrada(_: usize, _: u32, _: usize) -> i32 {
    1
}
