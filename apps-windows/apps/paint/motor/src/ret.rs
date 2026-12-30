//! Retângulo de pixels, meio aberto: inclui (x0, y0) e exclui (x1, y1).

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Ret {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl Ret {
    pub const VAZIO: Ret = Ret { x0: 0, y0: 0, x1: 0, y1: 0 };

    pub fn novo(x: i32, y: i32, w: i32, h: i32) -> Ret {
        Ret { x0: x, y0: y, x1: x.saturating_add(w), y1: y.saturating_add(h) }
    }
    /// Menor retângulo de pixels que cobre os pontos, com uma folga em volta.
    pub fn de_pontos(pts: impl IntoIterator<Item = (f32, f32)>, folga: f32) -> Ret {
        let (mut a, mut b, mut c, mut d) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for (x, y) in pts {
            a = a.min(x);
            b = b.min(y);
            c = c.max(x);
            d = d.max(y);
        }
        if a > c {
            return Ret::VAZIO;
        }
        Ret {
            x0: (a - folga).floor() as i32,
            y0: (b - folga).floor() as i32,
            x1: (c + folga).ceil() as i32,
            y1: (d + folga).ceil() as i32,
        }
    }
    pub fn w(&self) -> i32 {
        (self.x1 - self.x0).max(0)
    }
    pub fn h(&self) -> i32 {
        (self.y1 - self.y0).max(0)
    }
    pub fn area(&self) -> i64 {
        self.w() as i64 * self.h() as i64
    }
    pub fn vazio(&self) -> bool {
        self.x1 <= self.x0 || self.y1 <= self.y0
    }
    pub fn une(&self, o: Ret) -> Ret {
        if self.vazio() {
            return o;
        }
        if o.vazio() {
            return *self;
        }
        Ret { x0: self.x0.min(o.x0), y0: self.y0.min(o.y0), x1: self.x1.max(o.x1), y1: self.y1.max(o.y1) }
    }
    pub fn corta(&self, o: Ret) -> Ret {
        let r = Ret { x0: self.x0.max(o.x0), y0: self.y0.max(o.y0), x1: self.x1.min(o.x1), y1: self.y1.min(o.y1) };
        if r.vazio() { Ret::VAZIO } else { r }
    }
    pub fn desloca(&self, dx: i32, dy: i32) -> Ret {
        Ret { x0: self.x0 + dx, y0: self.y0 + dy, x1: self.x1 + dx, y1: self.y1 + dy }
    }
    pub fn contem(&self, x: i32, y: i32) -> bool {
        x >= self.x0 && x < self.x1 && y >= self.y0 && y < self.y1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniao_e_corte() {
        let a = Ret::novo(0, 0, 10, 10);
        let b = Ret::novo(5, 5, 10, 10);
        assert_eq!(a.corta(b), Ret::novo(5, 5, 5, 5));
        assert_eq!(a.une(b), Ret::novo(0, 0, 15, 15));
        assert_eq!(a.une(Ret::VAZIO), a);
        assert!(a.corta(Ret::novo(20, 20, 5, 5)).vazio());
        assert!(a.contem(9, 9) && !a.contem(10, 9));
        assert_eq!(Ret::de_pontos([(1.5, 2.5), (4.0, 3.0)], 0.0), Ret { x0: 1, y0: 2, x1: 4, y1: 3 });
        assert!(Ret::de_pontos([], 1.0).vazio());
    }
}
