//! Estado global do kernel em um só processador.

use crate::cpu;
use core::cell::{Cell, UnsafeCell};

/// Valor global, acessado com interrupções desligadas e nunca duas vezes ao mesmo tempo.
pub struct Celula<T> {
    em_uso: Cell<bool>,
    valor: UnsafeCell<T>,
}

// SAFETY: só há um processador ligado; `com` desliga interrupções e recusa uso repetido.
unsafe impl<T: Send> Sync for Celula<T> {}

impl<T> Celula<T> {
    pub const fn nova(valor: T) -> Self {
        Celula { em_uso: Cell::new(false), valor: UnsafeCell::new(valor) }
    }

    pub fn com<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        self.tentar(f).expect("estado do kernel usado duas vezes ao mesmo tempo")
    }

    /// Como `com`, mas devolve `None` se o valor já está em uso.
    pub fn tentar<R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        let ligadas = cpu::desligar_interrupcoes();
        let livre = !self.em_uso.replace(true);
        let r = livre.then(|| {
            // SAFETY: `em_uso` era falso e não há interrupção nem outro processador, então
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
