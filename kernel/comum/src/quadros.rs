//! Controle dos quadros (páginas de memória física), um bit por quadro (spec K03).

pub struct Quadros<'a> {
    /// Bit 1 = ocupado.
    mapa: &'a mut [u64],
    total: u64,
    livres: u64,
    proximo: usize,
}

impl<'a> Quadros<'a> {
    /// Palavras de 64 bits necessárias para `total` quadros.
    pub fn palavras(total: u64) -> usize {
        total.div_ceil(64) as usize
    }

    /// Começa com tudo ocupado. O que passa do mapa dado é ignorado.
    pub fn novo(mapa: &'a mut [u64], total: u64) -> Self {
        mapa.fill(u64::MAX);
        let total = total.min(mapa.len() as u64 * 64);
        Quadros { mapa, total, livres: 0, proximo: 0 }
    }

    pub fn livres(&self) -> u64 {
        self.livres
    }

    fn ocupado(&self, q: u64) -> bool {
        self.mapa[(q / 64) as usize] & (1 << (q % 64)) != 0
    }

    /// Libera um quadro. Devolve falso se ele não existe ou já estava livre.
    pub fn liberar(&mut self, q: u64) -> bool {
        if q >= self.total || !self.ocupado(q) {
            return false;
        }
        self.mapa[(q / 64) as usize] &= !(1 << (q % 64));
        self.livres += 1;
        self.proximo = self.proximo.min((q / 64) as usize);
        true
    }

    /// Reserva um quadro. Devolve falso se não existe ou já estava ocupado.
    pub fn ocupar(&mut self, q: u64) -> bool {
        if q >= self.total || self.ocupado(q) {
            return false;
        }
        self.mapa[(q / 64) as usize] |= 1 << (q % 64);
        self.livres -= 1;
        true
    }

    pub fn pegar(&mut self) -> Option<u64> {
        let i = (self.proximo..self.mapa.len()).find(|&i| self.mapa[i] != u64::MAX)?;
        self.proximo = i;
        let q = i as u64 * 64 + u64::from(self.mapa[i].trailing_ones());
        self.ocupar(q).then_some(q)
    }

    /// `n` quadros seguidos, para dispositivos que leem a memória física direto.
    pub fn pegar_seguidos(&mut self, n: u64) -> Option<u64> {
        if n == 0 || n > self.livres {
            return None;
        }
        let mut achados = 0;
        for q in 0..self.total {
            achados = if self.ocupado(q) { 0 } else { achados + 1 };
            if achados == n {
                let inicio = q + 1 - n;
                for r in inicio..=q {
                    self.ocupar(r);
                }
                return Some(inicio);
            }
        }
        None
    }
}
