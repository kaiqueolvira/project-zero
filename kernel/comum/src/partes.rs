//! Partes travadas de arquivos (spec K06). As respostas são as do Windows, medidas por
//! `basculante-diferencial ... arquivos` e `... partes`.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

/// Quem trava: a abertura do arquivo e o processo. Outra abertura do mesmo processo é outro dono, e
/// uma cópia do handle em outro processo também.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dono {
    pub aberto: u32,
    pub processo: u32,
}

struct Parte {
    no: u32,
    dono: Dono,
    inicio: u64,
    n: u64,
    exclusiva: bool,
}

/// Se os dois trechos têm algum byte em comum.
fn cruza(a: (u64, u64), b: (u64, u64)) -> bool {
    let fim = |(i, n): (u64, u64)| u128::from(i) + u128::from(n);
    u128::from(a.0) < fim(b) && u128::from(b.0) < fim(a)
}

#[derive(Default)]
pub struct Partes(Vec<Parte>, BTreeSet<u32>);

impl Partes {
    /// Trava, se ninguém impede. Uma exclusiva não aceita nenhuma outra, nem do mesmo dono; uma
    /// dividida só não aceita as exclusivas dos outros.
    pub fn travar(&mut self, no: u32, dono: Dono, inicio: u64, n: u64, exclusiva: bool) -> bool {
        let livre = !self.0.iter().any(|p| p.no == no && (exclusiva || p.exclusiva && p.dono != dono) && cruza((p.inicio, p.n), (inicio, n)));
        if livre {
            self.0.push(Parte { no, dono, inicio, n, exclusiva });
        }
        livre
    }

    /// Solta uma trava com exatamente este começo e este tamanho; a exclusiva antes das outras.
    pub fn soltar(&mut self, no: u32, dono: Dono, inicio: u64, n: u64) -> bool {
        let minha = |p: &Parte| p.no == no && p.dono == dono && (p.inicio, p.n) == (inicio, n);
        let achada = self.0.iter().position(|p| minha(p) && p.exclusiva).or_else(|| self.0.iter().position(minha));
        achada.map(|i| self.0.remove(i)).is_some()
    }

    /// Solta tudo o que cabe em `quais`.
    pub fn soltar_todas(&mut self, quais: impl Fn(Dono) -> bool) {
        self.0.retain(|p| !quais(p.dono));
    }

    /// Ler é barrado pelas exclusivas dos outros; gravar, também pelas que se dividem, até as minhas.
    pub fn deixa(&self, no: u32, dono: Dono, inicio: u64, n: u64, gravar: bool) -> bool {
        !self.0.iter().any(|p| {
            p.no == no && cruza((p.inicio, p.n), (inicio, n)) && if p.exclusiva { p.dono != dono } else { gravar }
        })
    }

    /// Anota que alguém tentou travar algo neste arquivo, mesmo sem conseguir.
    pub fn usar(&mut self, no: u32) {
        self.1.insert(no);
    }

    pub fn usado(&self, no: u32) -> bool {
        self.1.contains(&no)
    }

    /// O arquivo foi fechado por todos.
    pub fn esquecer(&mut self, no: u32) {
        self.1.remove(&no);
    }

    /// Quantas travas há.

    pub fn total(&self) -> usize {
        self.0.len()
    }
}
