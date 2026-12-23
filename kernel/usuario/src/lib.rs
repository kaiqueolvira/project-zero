//! Chamadas ao kernel e o mínimo para escrever um programa. Interface nossa e provisória.
#![no_std]

use core::arch::asm;
use core::fmt::{self, Write};

pub const SEM_LIMITE: u64 = u64::MAX;
pub const TEMPO_ESGOTADO: i64 = 0x102;
pub const ABANDONADO: i64 = 0x80;

/// Chamada crua. Negativo é erro.
pub fn chamar(numero: u64, a: u64, b: u64, c: u64, d: u64) -> i64 {
    let r: i64;
    // SAFETY: o kernel confere todo endereço recebido e preserva os outros registradores.
    unsafe {
        asm!(
            "int 0x80",
            inlateout("rax") numero => r,
            in("rdi") a, in("rsi") b, in("rdx") c, in("r10") d,
        )
    }
    r
}

pub fn sair(codigo: i64) -> ! {
    chamar(0, codigo as u64, 0, 0, 0);
    unreachable!()
}
pub fn sair_da_thread(codigo: i64) -> ! {
    chamar(17, codigo as u64, 0, 0, 0);
    unreachable!()
}
pub fn ceder() {
    chamar(2, 0, 0, 0, 0);
}
pub fn dormir(ms: u64) {
    chamar(3, ms, 0, 0, 0);
}
/// Letra da próxima tecla apertada que tenha uma.
pub fn ler_letra(limite: u64) -> Option<char> {
    loop {
        let t = chamar(4, limite, 0, 0, 0);
        if t < 0 {
            return None;
        }
        if t & 0x1_0000 == 0 && t & 0xff != 0 {
            return Some(char::from(t as u8));
        }
    }
}
pub fn criar_evento(nome: &str, manual: bool, ligado: bool) -> i64 {
    let opcoes = u64::from(manual) | u64::from(ligado) << 1;
    chamar(5, nome.as_ptr() as u64, nome.len() as u64, opcoes, 0)
}
pub fn criar_mutex(nome: &str) -> i64 {
    chamar(6, nome.as_ptr() as u64, nome.len() as u64, 0, 0)
}
pub fn criar_semaforo(nome: &str, atual: u64, maximo: u64) -> i64 {
    chamar(7, nome.as_ptr() as u64, nome.len() as u64, atual, maximo)
}
pub fn mudar_evento(h: i64, ligado: bool) -> i64 {
    chamar(8, h as u64, u64::from(ligado), 0, 0)
}
pub fn soltar_mutex(h: i64) -> i64 {
    chamar(9, h as u64, 0, 0, 0)
}
pub fn soltar_semaforo(h: i64, n: u64) -> i64 {
    chamar(10, h as u64, n, 0, 0)
}
pub fn esperar(handles: &[i64], todos: bool, limite: u64) -> i64 {
    let mut b = [0u32; 64];
    b.iter_mut().zip(handles).for_each(|(d, h)| *d = *h as u32);
    chamar(11, b.as_ptr() as u64, handles.len() as u64, u64::from(todos), limite)
}
pub fn esperar_um(h: i64, limite: u64) -> i64 {
    esperar(&[h], false, limite)
}
pub fn fechar(h: i64) -> i64 {
    chamar(12, h as u64, 0, 0, 0)
}
pub fn criar_thread(f: extern "C" fn(u64) -> !, argumento: u64, prioridade: u8) -> i64 {
    const PILHA: u64 = 16384;
    let p = alocar(PILHA);
    if p < 0 {
        return p;
    }
    chamar(13, f as *const () as u64, argumento, p as u64 + PILHA, prioridade.into())
}
pub fn criar_processo(nome: &str, argumento: u64) -> i64 {
    chamar(14, nome.as_ptr() as u64, nome.len() as u64, argumento, 0)
}
/// Código de saída, se já terminou.
pub fn codigo(h: i64) -> Option<i64> {
    let mut c = 0i64;
    (chamar(15, h as u64, &raw mut c as u64, 0, 0) == 0).then(|| {
        // SAFETY: variável nossa, que o kernel acabou de preencher.
        unsafe { (&raw const c).read_volatile() }
    })
}
pub fn encerrar(h: i64, codigo: i64) -> i64 {
    chamar(16, h as u64, codigo as u64, 0, 0)
}
pub fn mudar_prioridade(p: u8) -> i64 {
    chamar(18, p.into(), 0, 0, 0)
}
pub fn alocar(tamanho: u64) -> i64 {
    chamar(19, tamanho, 0, 0, 0)
}
pub fn agora() -> u64 {
    chamar(20, 0, 0, 0, 0) as u64
}
/// (x, y, botões).
pub fn ponteiro() -> (u32, u32, u8) {
    let v = chamar(22, 0, 0, 0, 0);
    (v as u32 & 0xffff, (v >> 16) as u32 & 0xffff, (v >> 32) as u8)
}
pub fn quadros_livres() -> i64 {
    chamar(23, 0, 0, 0, 0)
}

/// Junta o texto para a linha sair inteira, sem se misturar com a de outro programa.
pub struct Linha {
    b: [u8; 256],
    n: usize,
}

impl Write for Linha {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            let mut t = [0; 4];
            let t = c.encode_utf8(&mut t).as_bytes();
            if self.n + t.len() > self.b.len() {
                self.enviar();
            }
            self.b[self.n..self.n + t.len()].copy_from_slice(t);
            self.n += t.len();
        }
        Ok(())
    }
}

impl Linha {
    fn enviar(&mut self) {
        chamar(1, self.b.as_ptr() as u64, self.n as u64, 0, 0);
        self.n = 0;
    }
}

pub fn escrever(a: fmt::Arguments) {
    let mut l = Linha { b: [0; 256], n: 0 };
    let _ = l.write_fmt(a);
    l.enviar();
}

#[macro_export]
macro_rules! diga {
    ($($a:tt)*) => { $crate::escrever(format_args!("{}\n", format_args!($($a)*))) };
}

#[panic_handler]
fn panico(i: &core::panic::PanicInfo) -> ! {
    diga!("PÂNICO no programa: {i}");
    sair(101)
}
