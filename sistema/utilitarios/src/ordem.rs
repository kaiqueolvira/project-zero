//! Usado pelo `sort` e pelo `qsort` da nossa biblioteca C (`sistema/ucrtbase`).
//!
//! Ordenação rápida com a mesma sequência de trocas do `qsort` da biblioteca C: é ela que decide a
//! ordem dos iguais. Medida pelas comparações que o `qsort` público pede (E3 da U06).

use alloc::vec::Vec;

/// `c(a, b)` é maior que zero quando `a` vem depois de `b`.
pub fn ordenar<T: Copy>(v: &mut [T], c: &dyn Fn(&T, &T) -> i32) {
    let v = core::cell::Cell::from_mut(v).as_slice_of_cells();
    por_lugar(v.len(), &|a, b| c(&v[a].get(), &v[b].get()), &|a, b| {
        v[a].swap(&v[b])
    })
}

/// O mesmo para `n` itens que só se alcançam pelo lugar: `c` compara e `troca` troca dois lugares.
pub fn por_lugar(n: usize, c: &dyn Fn(usize, usize) -> i32, troca: &dyn Fn(usize, usize)) {
    if n < 2 {
        return;
    }
    let mut pilha: Vec<(usize, usize)> = Vec::new();
    // Os limites contam o último item.
    let (mut a, mut b) = (0, n - 1);
    loop {
        if b - a < 8 {
            // Poucos: o maior vai para o fim, várias vezes.
            while b > a {
                let mut maior = a;
                for i in a + 1..=b {
                    if c(i, maior) > 0 {
                        maior = i
                    }
                }
                troca(maior, b);
                b -= 1
            }
        } else {
            let mut meio = a + (b - a).div_ceil(2);
            for (x, y) in [(a, meio), (a, b), (meio, b)] {
                if c(x, y) > 0 {
                    troca(x, y)
                }
            }
            let (mut i, mut j) = (a, b);
            loop {
                if meio > i {
                    i += 1;
                    while i < meio && c(i, meio) <= 0 {
                        i += 1
                    }
                }
                if meio <= i {
                    i += 1;
                    while i <= b && c(i, meio) <= 0 {
                        i += 1
                    }
                }
                j -= 1;
                while j > meio && c(j, meio) > 0 {
                    j -= 1
                }
                if j < i {
                    break;
                }
                troca(i, j);
                // O do meio pode ter mudado de lugar.
                if meio == j {
                    meio = i
                }
            }
            // Os iguais ao do meio já estão no lugar.
            j += 1;
            if meio < j {
                j -= 1;
                while j > meio && c(j, meio) == 0 {
                    j -= 1
                }
            }
            if meio >= j {
                j -= 1;
                while j > a && c(j, meio) == 0 {
                    j -= 1
                }
            }
            // O trecho maior espera.
            if j as isize - a as isize >= b as isize - i as isize {
                if a < j {
                    pilha.push((a, j))
                }
                if i < b {
                    a = i;
                    continue;
                }
            } else {
                if i < b {
                    pilha.push((i, b))
                }
                if a < j {
                    b = j;
                    continue;
                }
            }
        }
        match pilha.pop() {
            Some(p) => (a, b) = p,
            None => return,
        }
    }
}
