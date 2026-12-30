//! Estado global do kernel, protegido pela trava única.

use crate::{cpu, trava};
use core::cell::{Cell, UnsafeCell};

/// Valor global, acessado com a trava do kernel e nunca duas vezes ao mesmo tempo.
pub struct Celula<T> {
    em_uso: Cell<bool>,
    valor: UnsafeCell<T>,
}

// SAFETY: `com` confere que a trava é deste processador, desliga interrupções e recusa uso
// repetido.
unsafe impl<T: Send> Sync for Celula<T> {}

impl<T> Celula<T> {
    pub const fn nova(valor: T) -> Self {
        Celula { em_uso: Cell::new(false), valor: UnsafeCell::new(valor) }
    }

    /// Endereço do valor, para quem o lê antes de poder usar a trava.
    pub fn lugar(&self) -> *mut T {
        self.valor.get()
    }

    pub fn com<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        self.tentar(f).expect("estado do kernel usado duas vezes ao mesmo tempo")
    }

    /// Como `com`, mas devolve `None` se o valor já está em uso.
    pub fn tentar<R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        let ligadas = cpu::desligar_interrupcoes();
        assert!(trava::minha(), "estado do kernel usado sem a trava");
        let livre = !self.em_uso.replace(true);
        let r = livre.then(|| {
            // SAFETY: `em_uso` era falso e não há interrupção, e a trava é nossa, então
            // esta é a única referência.
            let r = f(unsafe { &mut *self.valor.get() });
            self.em_uso.set(false);
            r
        });
        if ligadas {
            cpu::ligar_interrupcoes();
        }
        r
    }
}
