//! Grade do mouse: retângulo dividido em 9, que vai se fechando até o alvo. Só contas.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Ret {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Ret {
    pub fn centro(&self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }

    #[cfg(test)]
    pub fn contem(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }

    /// Quadrado `n` (1 a 9, da esquerda para a direita e de cima para baixo). Os nove cobrem o
    /// retângulo sem buraco nem sobra.
    pub fn parte(&self, n: u32) -> Option<Ret> {
        if !(1..=9).contains(&n) {
            return None;
        }
        let (c, l) = ((n as i32 - 1) % 3, (n as i32 - 1) / 3);
        let corta = |ini: i32, tam: i32, i: i32| (ini + tam * i / 3, tam * (i + 1) / 3 - tam * i / 3);
        let ((x, w), (y, h)) = (corta(self.x, self.w, c), corta(self.y, self.h, l));
        Some(Ret { x, y, w, h })
    }
}

#[derive(Clone, Debug, Default)]
pub struct Grade {
    pilha: Vec<Ret>,
}

impl Grade {
    /// Menor lado que ainda se divide.
    const MINIMO: i32 = 9;

    pub fn nova(tela: Ret) -> Self {
        Self { pilha: vec![tela] }
    }

    pub fn atual(&self) -> Ret {
        *self.pilha.last().expect("a grade tem sempre a tela inteira")
    }

    /// Entra no quadrado; `false` se já está pequena demais (o ponteiro já está no lugar).
    pub fn entrar(&mut self, n: u32) -> bool {
        let r = self.atual();
        match r.parte(n) {
            Some(p) if r.w.min(r.h) >= Self::MINIMO => {
                self.pilha.push(p);
                true
            }
            _ => false,
        }
    }

    pub fn voltar(&mut self) -> bool {
        if self.pilha.len() > 1 {
            self.pilha.pop();
            return true;
        }
        false
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const TELA: Ret = Ret { x: -1920, y: 0, w: 1920, h: 1079 };

    #[test]
    fn nove_partes_cobrem_tudo() {
        for r in [TELA, Ret { x: 5, y: 7, w: 10, h: 11 }] {
            let area: i32 = (1..=9).map(|n| r.parte(n).unwrap()).map(|p| p.w * p.h).sum();
            assert_eq!(area, r.w * r.h);
            assert_eq!(r.parte(1).unwrap().x, r.x);
            let u = r.parte(9).unwrap();
            assert_eq!((u.x + u.w, u.y + u.h), (r.x + r.w, r.y + r.h));
        }
        assert_eq!(TELA.parte(0), None);
        assert_eq!(TELA.parte(10), None);
    }

    #[test]
    fn chega_em_qualquer_ponto() {
        for (x, y) in [(-1920, 0), (-1, 1078), (-777, 333)] {
            let mut g = Grade::nova(TELA);
            while let Some(n) = (1..=9).find(|n| g.atual().parte(*n).unwrap().contem(x, y)) {
                if !g.entrar(n) {
                    break;
                }
            }
            let (cx, cy) = g.atual().centro();
            assert!((cx - x).abs() <= 5 && (cy - y).abs() <= 9, "{x},{y} parou em {cx},{cy}");
        }
    }

    #[test]
    fn volta() {
        let mut g = Grade::nova(TELA);
        assert!(!g.voltar());
        g.entrar(5);
        assert_ne!(g.atual(), TELA);
        assert!(g.voltar());
        assert_eq!(g.atual(), TELA);
    }
}
