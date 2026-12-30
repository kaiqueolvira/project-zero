//! O que todo dispositivo usa: registradores mapeados e memória dividida com ele.

use crate::memoria::{self, espelho};
use alloc::vec::Vec;
use basculante_comum::PAGINA;
use core::ptr::NonNull;

pub type Resultado<T> = Result<T, &'static str>;

/// Registradores de um dispositivo, já mapeados.
#[derive(Clone, Copy)]
pub struct Registros(pub u64);

impl Registros {
    pub fn ler<T>(self, p: u64) -> T {
        // SAFETY: a área veio de `mapear_dispositivo`, e as posições usadas estão no padrão.
        unsafe { ((self.0 + p) as *const T).read_volatile() }
    }
    pub fn gravar<T>(self, p: u64, v: T) {
        // SAFETY: como em `ler`.
        unsafe { ((self.0 + p) as *mut T).write_volatile(v) }
    }
    /// O padrão manda gravar 64 bits em duas metades.
    pub fn gravar64(self, p: u64, v: u64) {
        self.gravar(p, v as u32);
        self.gravar(p + 4, (v >> 32) as u32);
    }
}

/// Memória física seguida, que o dispositivo também acessa. Só volta com `devolver`: enquanto o
/// dispositivo puder escrever nela, perder a memória é melhor que estragar a de outro.
pub struct Troca {
    pub fisico: u64,
    p: NonNull<u8>,
    tamanho: usize,
}

// SAFETY: a memória é só deste valor (e do dispositivo); o ponteiro não é de nenhum processador.
unsafe impl Send for Troca {}

impl Troca {
    pub fn nova(tamanho: usize) -> Resultado<Self> {
        let n = tamanho.div_ceil(PAGINA as usize);
        let fisico =
            memoria::com(|g| g.seguidos(n as u64)).ok_or("sem memória para o dispositivo")?;
        let p = espelho(fisico);
        // SAFETY: quadros recém-obtidos, no espelho.
        unsafe { p.write_bytes(0, n * PAGINA as usize) };
        let p = NonNull::new(p).ok_or("endereço nulo")?;
        Ok(Troca { fisico, p, tamanho: n * PAGINA as usize })
    }

    /// O dispositivo não pode mais usar esta memória.
    pub fn devolver(self) {
        memoria::com(|g| (0..self.tamanho as u64 / PAGINA).for_each(|i| g.devolver(self.fisico + i * PAGINA)));
    }

    pub fn lugar<T>(&self, pos: usize) -> *mut T {
        assert!(pos + size_of::<T>() <= self.tamanho && pos.is_multiple_of(align_of::<T>()));
        // SAFETY: conferido acima.
        unsafe { self.p.as_ptr().add(pos).cast() }
    }

    pub fn ler<T: Copy>(&self, pos: usize) -> T {
        // SAFETY: `lugar` conferiu; o dispositivo pode mudar o valor, por isso é volátil. Só é
        // usada com inteiros.
        unsafe { self.lugar::<T>(pos).read_volatile() }
    }

    pub fn gravar<T>(&self, pos: usize, v: T) {
        // SAFETY: como em `ler`.
        unsafe { self.lugar::<T>(pos).write_volatile(v) }
    }

    pub fn por(&self, pos: usize, b: &[u8]) {
        b.iter().enumerate().for_each(|(i, x)| self.gravar(pos + i, *x));
    }

    pub fn igual(&self, pos: usize, b: &[u8]) -> bool {
        b.iter().enumerate().all(|(i, x)| self.ler::<u8>(pos + i) == *x)
    }

    pub fn copiar(&self, pos: usize, n: usize) -> Vec<u8> {
        (pos..pos + n).map(|i| self.ler(i)).collect()
    }
}
