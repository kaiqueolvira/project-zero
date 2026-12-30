//! Mede no Windows com que código termina quem faz algo proibido e como a saída das threads vira
//! o código do processo.

use basculante_comum::falhas::CASOS;
use std::os::windows::process::CommandExt;
use std::process::Command;

include!("../../usuario/src/proibido.rs");

#[link(name = "kernel32")]
extern "system" {
    fn SetErrorMode(m: u32) -> u32;
    fn ExitThread(c: u32) -> !;
    fn ExitProcess(c: u32) -> !;
    fn GetCurrentProcess() -> *mut std::ffi::c_void;
    fn TerminateThread(h: *mut std::ffi::c_void, c: u32) -> i32;
    fn TerminateProcess(h: *mut std::ffi::c_void, c: u32) -> i32;
}

/// Formas de terminar, e o código esperado do processo.
const SAIDAS: [(&str, u32); 7] = [
    ("a última thread sai por último", 9),
    ("a principal sai por último", 5),
    ("ExitProcess com outra thread viva", 6),
    ("TerminateThread na outra, principal sai", 5),
    ("TerminateProcess em si", 4),
    ("código 259", 259),
    ("falha em outra thread", 0xc000_001d),
];

fn outra(f: impl FnOnce() + Send + 'static) {
    std::thread::spawn(f);
}
fn pausa(ms: u64) {
    std::thread::sleep(std::time::Duration::from_millis(ms));
}

/// O processo filho. Não volta.
pub fn filho(caso: u64) -> ! {
    // SAFETY: tira as janelas de erro deste processo, que existe só para terminar.
    unsafe {
        // Sem o bit 4, que mandaria o Windows consertar acessos desalinhados.
        SetErrorMode(0x8003);
        match caso {
            100 => {
                outra(|| { pausa(150); ExitThread(9) });
                ExitThread(5)
            }
            101 => {
                outra(|| ExitThread(9));
                pausa(150);
                ExitThread(5)
            }
            102 => {
                outra(|| pausa(5000));
                ExitProcess(6)
            }
            // Encerrar a última thread assim não serve de medida: o Windows mantém threads próprias
            // no processo, e o código passa a ser o delas.
            103 => {
                let t = std::thread::spawn(|| pausa(5000));
                pausa(50);
                TerminateThread(std::os::windows::io::AsRawHandle::as_raw_handle(&t), 8);
                ExitThread(5)
            }
            104 => _ = TerminateProcess(GetCurrentProcess(), 4),
            105 => ExitProcess(259),
            106 => {
                outra(|| fazer(10));
                pausa(5000);
            }
            c => fazer(c),
        }
    }
    std::process::exit(0)
}

pub fn rodar() -> bool {
    let eu = std::env::current_exe().expect("próprio caminho");
    let casos = CASOS.iter().zip(0u64..).chain(SAIDAS.iter().zip(100..));
    // Quatro por vez, para não pesar.
    let casos: Vec<_> = casos.collect();
    let mut certo = true;
    for grupo in casos.chunks(4) {
        let filhos: Vec<_> = grupo
            .iter()
            .map(|(_, n)| {
                Command::new(&eu)
                    .args(["filho", &n.to_string()])
                    .stderr(std::process::Stdio::null())
                    .creation_flags(0x800_0000)
                    .spawn()
                    .expect("filho")
            })
            .collect();
        for (((nome, esperado), _), mut f) in grupo.iter().zip(filhos) {
            let c = f.wait().expect("fim").code().expect("código") as u32;
            if c != *esperado {
                println!("DIFERENÇA em {nome}: esperado {esperado:#x}, Windows {c:#x}");
                certo = false;
            }
        }
    }
    certo
}
