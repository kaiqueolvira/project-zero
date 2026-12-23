//! Parte da biblioteca C que tem arquivo próprio no Windows. Tudo fica na `ucrtbase`: esta DLL só
//! repassa os nomes. Requisitos em `specs/A07/SPEC.md`.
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

core::arch::global_asm!(
    ".section .drectve,\"yn\"",
    ".ascii \" -export:__C_specific_handler=ucrtbase.__C_specific_handler\"",
    ".ascii \" -export:__CxxFrameHandler3=ucrtbase.__CxxFrameHandler3\"",
    ".ascii \" -export:__current_exception=ucrtbase.__current_exception\"",
    ".ascii \" -export:__current_exception_context=ucrtbase.__current_exception_context\"",
    ".ascii \" -export:_is_exception_typeof=ucrtbase._is_exception_typeof\"",
    ".ascii \" -export:longjmp=ucrtbase.longjmp\"",
    ".ascii \" -export:memchr=ucrtbase.memchr\"",
    ".ascii \" -export:memcmp=ucrtbase.memcmp\"",
    ".ascii \" -export:memcpy=ucrtbase.memcpy\"",
    ".ascii \" -export:memmove=ucrtbase.memmove\"",
    ".ascii \" -export:memset=ucrtbase.memset\"",
    ".ascii \" -export:strchr=ucrtbase.strchr\"",
    ".ascii \" -export:strrchr=ucrtbase.strrchr\"",
    ".ascii \" -export:strstr=ucrtbase.strstr\"",
    ".ascii \" -export:wcschr=ucrtbase.wcschr\"",
    ".ascii \" -export:wcsrchr=ucrtbase.wcsrchr\"",
    ".ascii \" -export:wcsstr=ucrtbase.wcsstr\"",
    ".ascii \" -export:__intrinsic_setjmp=ucrtbase.__intrinsic_setjmp\"",
    ".ascii \" -export:__intrinsic_setjmpex=ucrtbase.__intrinsic_setjmpex\"",
    ".text",
);
