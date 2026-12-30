//! Alocação de memória dentro do kernel, tirada do espelho.
//!
//! Pedidos pequenos vêm de listas por tamanho (16 a 2048 bytes); os maiores, de quadros vizinhos.

use crate::celula::Celula;
use crate::memoria;
use basculante_comum::PAGINA;
use core::alloc::{GlobalAlloc, Layout};
use core::ptr::null_mut;
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

struct Monte;

static EM_USO: AtomicU64 = AtomicU64::new(0);

/// Bytes entregues e ainda não devolvidos.
pub fn em_uso() -> u64 {
    EM_USO.load(Relaxed)
}

struct Listas([*mut u8; 8]);
// SAFETY: os ponteiros são blocos livres, usados só através da `Celula`.
unsafe impl Send for Listas {}

static LIVRES: Celula<Listas> = Celula::nova(Listas([null_mut(); 8]));

#[global_allocator]
static MONTE: Monte = Monte;

/// Tamanho real do bloco e, se for pequeno, a lista dele.
fn medida(l: Layout) -> (usize, Option<usize>) {
    let n = l.size().max(l.align()).max(16);
    if n <= 2048 {
        let n = n.next_power_of_two();
        (n, Some(n.trailing_zeros() as usize - 4))
    } else {
        (n.next_multiple_of(PAGINA as usize), None)
    }
}

// SAFETY: cada bloco sai de uma lista ou de quadros livres e só volta em `dealloc`; o tamanho é
// múltiplo do alinhamento pedido, e blocos ficam em posição múltipla do próprio tamanho.
unsafe impl GlobalAlloc for Monte {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if l.align() > PAGINA as usize {
            return null_mut();
        }
        let (n, lista) = medida(l);
        EM_USO.fetch_add(n as u64, Relaxed);
        let Some(lista) = lista else {
            return memoria::com(|g| g.seguidos(n as u64 / PAGINA))
                .map_or(null_mut(), memoria::espelho);
        };
        LIVRES.com(|f| {
            if f.0[lista].is_null() {
                let Some(q) = memoria::com(|g| g.quadro()) else { return null_mut() };
                for i in (0..PAGINA as usize).step_by(n) {
                    // SAFETY: bloco dentro do quadro recém-obtido.
                    unsafe {
                        let b = memoria::espelho(q).add(i);
                        b.cast::<*mut u8>().write(f.0[lista]);
                        f.0[lista] = b;
                    }
                }
            }
            let b = f.0[lista];
            // SAFETY: `b` é um bloco livre, que guarda o endereço do seguinte.
            f.0[lista] = unsafe { b.cast::<*mut u8>().read() };
            b
        })
    }

    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        EM_USO.fetch_sub(medida(l).0 as u64, Relaxed);
        match medida(l) {
            // SAFETY: o bloco volta a ser só nosso; cabe nele um ponteiro.
            (_, Some(lista)) => LIVRES.com(|f| unsafe {
                p.cast::<*mut u8>().write(f.0[lista]);
                f.0[lista] = p;
            }),
            (n, None) => memoria::com(|g| {
                let inicio = memoria::fisico(p);
                (inicio..inicio + n as u64).step_by(PAGINA as usize).for_each(|q| g.devolver(q));
            }),
        }
    }
}
