//! Modo varredura: passa pelas linhas e, depois do disparo, pelas teclas da linha escolhida.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mira {
    #[default]
    Parada,
    Linha(usize),
    Tecla(usize, usize),
}

/// Voltas completas numa linha, sem escolher nada, antes de voltar às linhas.
const VOLTAS: usize = 2;

#[derive(Default)]
pub struct Varredura {
    pub mira: Mira,
    voltas: usize,
    /// Quantas teclas há em cada linha.
    linhas: Vec<usize>,
}

impl Varredura {
    /// Novo desenho de teclas (o Nav e o numérico mudam as linhas).
    pub fn mudar(&mut self, linhas: Vec<usize>) {
        if linhas != self.linhas {
            self.linhas = linhas;
            self.mira = Mira::Parada;
        }
    }

    pub fn parar(&mut self) {
        self.mira = Mira::Parada;
    }

    fn proxima_linha(&self, de: Option<usize>) -> Mira {
        let n = self.linhas.len();
        let ini = de.map_or(0, |i| i + 1);
        (0..n).map(|k| (ini + k) % n).find(|i| self.linhas[*i] > 0).map_or(Mira::Parada, Mira::Linha)
    }

    /// Um passo do relógio.
    pub fn passo(&mut self) {
        self.mira = match self.mira {
            Mira::Parada => self.proxima_linha(None),
            Mira::Linha(l) => self.proxima_linha(Some(l)),
            Mira::Tecla(l, t) if t + 1 < self.linhas[l] => Mira::Tecla(l, t + 1),
            Mira::Tecla(l, _) => {
                self.voltas += 1;
                if self.voltas >= VOLTAS { self.proxima_linha(None) } else { Mira::Tecla(l, 0) }
            }
        };
    }

    /// O disparo: escolhe a linha, ou devolve a tecla escolhida (linha, posição).
    pub fn disparo(&mut self) -> Option<(usize, usize)> {
        match self.mira {
            Mira::Parada => {
                self.passo();
                None
            }
            Mira::Linha(l) => {
                self.voltas = 0;
                self.mira = Mira::Tecla(l, 0);
                None
            }
            Mira::Tecla(l, t) => {
                self.mira = self.proxima_linha(None);
                Some((l, t))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linha_depois_tecla() {
        let mut v = Varredura::default();
        v.mudar(vec![0, 2, 3]);
        v.passo();
        assert_eq!(v.mira, Mira::Linha(1)); // a linha vazia fica de fora
        v.passo();
        assert_eq!(v.mira, Mira::Linha(2));
        assert_eq!(v.disparo(), None);
        v.passo();
        assert_eq!(v.disparo(), Some((2, 1)));
        assert_eq!(v.mira, Mira::Linha(1));
    }

    #[test]
    fn desiste_da_linha_depois_de_duas_voltas() {
        let mut v = Varredura::default();
        v.mudar(vec![2]);
        v.passo();
        v.disparo();
        for _ in 0..3 {
            v.passo();
            assert!(matches!(v.mira, Mira::Tecla(0, _)));
        }
        v.passo();
        assert_eq!(v.mira, Mira::Linha(0));
        v.mudar(vec![]);
        v.passo();
        assert_eq!(v.mira, Mira::Parada);
    }
}
