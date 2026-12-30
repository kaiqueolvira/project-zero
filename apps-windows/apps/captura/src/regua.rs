//! Régua e transferidor: a caneta que encosta na beirada anda sobre ela.

pub type P = (f32, f32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    Regua,
    Transferidor,
}

/// Tudo em pixels da imagem; ângulo em graus (0 = deitada).
#[derive(Clone, Copy, Debug)]
pub struct Regua {
    pub tipo: Tipo,
    pub centro: P,
    pub graus: f32,
    /// Comprimento da régua, ou diâmetro do transferidor.
    pub tam: f32,
    /// Quantos pixels da imagem fazem um pixel de tela (tamanho das marcas).
    pub esc: f32,
}

/// Beirada em que o traço ficou preso.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Guia {
    /// Lado de cima (-1) ou de baixo (1) da régua.
    Reta(f32),
    Arco,
}

impl Regua {
    fn meia_altura(&self) -> f32 {
        34.0 * self.esc
    }

    /// Do sistema da imagem para o da régua (centro na origem, deitada).
    fn dentro(&self, p: P) -> P {
        let (s, c) = self.graus.to_radians().sin_cos();
        let (x, y) = (p.0 - self.centro.0, p.1 - self.centro.1);
        (x * c + y * s, -x * s + y * c)
    }

    fn fora(&self, p: P) -> P {
        let (s, c) = self.graus.to_radians().sin_cos();
        (self.centro.0 + p.0 * c - p.1 * s, self.centro.1 + p.0 * s + p.1 * c)
    }

    pub fn contem(&self, p: P) -> bool {
        let (x, y) = self.dentro(p);
        match self.tipo {
            Tipo::Regua => x.abs() <= self.tam / 2.0 && y.abs() <= self.meia_altura(),
            Tipo::Transferidor => x.hypot(y) <= self.tam / 2.0,
        }
    }

    /// Beirada perto do ponto (`folga` em pixels da imagem), para prender o traço.
    pub fn guia(&self, p: P, folga: f32) -> Option<Guia> {
        let (x, y) = self.dentro(p);
        match self.tipo {
            Tipo::Regua => {
                let perto = (y.abs() - self.meia_altura()).abs() <= folga && x.abs() <= self.tam / 2.0 + folga;
                perto.then_some(Guia::Reta(if y < 0.0 { -1.0 } else { 1.0 }))
            }
            Tipo::Transferidor => ((x.hypot(y) - self.tam / 2.0).abs() <= folga).then_some(Guia::Arco),
        }
    }

    /// Ponto do traço (de largura `larg`) encostado por fora na beirada.
    pub fn alinha(&self, p: P, g: Guia, larg: f32) -> P {
        let (x, y) = self.dentro(p);
        match g {
            Guia::Reta(lado) => {
                let m = self.tam / 2.0;
                self.fora((x.clamp(-m, m), lado * (self.meia_altura() + larg / 2.0)))
            }
            Guia::Arco => {
                let (d, r) = (x.hypot(y).max(0.001), self.tam / 2.0 + larg / 2.0);
                self.fora((x / d * r, y / d * r))
            }
        }
    }

    /// Pontos do traço preso, de `de` até `ate`. No arco preenche o caminho: num movimento rápido
    /// chegam poucos pontos e a curva viraria uma reta.
    pub fn caminho(&self, de: P, ate: P, g: Guia, larg: f32) -> Vec<P> {
        let fim = self.alinha(ate, g, larg);
        if g != Guia::Arco {
            return vec![fim];
        }
        let ang = |p: P| {
            let (x, y) = self.dentro(p);
            y.atan2(x).to_degrees()
        };
        let a = ang(de);
        // Pelo lado mais curto.
        let d = (ang(fim) - a + 540.0).rem_euclid(360.0) - 180.0;
        let n = (d.abs() / 3.0).ceil().max(1.0) as i32;
        let raio = self.tam / 2.0 + larg / 2.0;
        (1..=n)
            .map(|i| {
                let (s, c) = (a + d * i as f32 / n as f32).to_radians().sin_cos();
                self.fora((raio * c, raio * s))
            })
            .collect()
    }

    /// Gira de `passo` em `passo` graus, sempre parando nos múltiplos, entre 0 e 179.
    pub fn gira(&mut self, passo: f32) {
        let volta = if self.tipo == Tipo::Regua { 180.0 } else { 360.0 };
        self.graus = (self.graus + passo).round().rem_euclid(volta);
    }

    /// Ângulo mostrado, contado como na escola (anti-horário).
    pub fn mostrador(&self) -> i32 {
        let volta = if self.tipo == Tipo::Regua { 180.0 } else { 360.0 };
        (-self.graus).rem_euclid(volta).round() as i32
    }

    /// Caminho do corpo para o `Path` da tela.
    pub fn corpo(&self) -> String {
        match self.tipo {
            Tipo::Regua => {
                let (m, h) = (self.tam / 2.0, self.meia_altura());
                poligono([(-m, -h), (m, -h), (m, h), (-m, h)].map(|p| self.fora(p)))
            }
            Tipo::Transferidor => {
                let r = self.tam / 2.0;
                poligono((0..120).map(|i| {
                    let (s, c) = (i as f32 * 3.0).to_radians().sin_cos();
                    self.fora((r * c, r * s))
                }))
            }
        }
    }

    /// Risquinhos e números (texto e posição do centro).
    pub fn marcas(&self) -> (String, Vec<(P, String)>) {
        use std::fmt::Write;
        let (mut s, mut n) = (String::new(), Vec::new());
        let mut risco = |a: P, b: P| {
            let (a, b) = (self.fora(a), self.fora(b));
            let _ = write!(s, "M {:.1} {:.1} L {:.1} {:.1} ", a.0, a.1, b.0, b.1);
        };
        match self.tipo {
            Tipo::Regua => {
                let (m, h, e) = (self.tam / 2.0, self.meia_altura(), self.esc);
                let passo = 10.0 * e;
                for i in 0..=(self.tam / passo) as i32 {
                    let x = -m + i as f32 * passo;
                    let c = if i % 10 == 0 { 16.0 } else if i % 5 == 0 { 11.0 } else { 6.0 } * e;
                    risco((x, -h), (x, -h + c));
                    risco((x, h), (x, h - c));
                    if i % 10 == 0 && i > 0 && x < m - 14.0 * e {
                        // Em pixels da imagem, que é o que interessa ao medir uma captura.
                        n.push((self.fora((x, 0.0)), format!("{}", (i as f32 * passo).round() as i32)));
                    }
                }
            }
            Tipo::Transferidor => {
                let r = self.tam / 2.0;
                for g in (0..360).step_by(5) {
                    let (sn, c) = (-(g as f32)).to_radians().sin_cos();
                    let t = if g % 30 == 0 { 16.0 } else if g % 10 == 0 { 11.0 } else { 6.0 } * self.esc;
                    risco((r * c, r * sn), ((r - t) * c, (r - t) * sn));
                    if g % 30 == 0 {
                        let q = r - 30.0 * self.esc;
                        n.push((self.fora((q * c, q * sn)), g.to_string()));
                    }
                }
                let k = 8.0 * self.esc;
                risco((-k, 0.0), (k, 0.0));
                risco((0.0, -k), (0.0, k));
            }
        }
        (s, n)
    }
}

fn poligono(p: impl IntoIterator<Item = P>) -> String {
    use std::fmt::Write;
    let mut s = String::new();
    for (i, (x, y)) in p.into_iter().enumerate() {
        let _ = write!(s, "{}{x:.1} {y:.1} ", if i == 0 { "M " } else { "L " });
    }
    s.push('Z');
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn regua(graus: f32) -> Regua {
        Regua { tipo: Tipo::Regua, centro: (200.0, 100.0), graus, tam: 300.0, esc: 1.0 }
    }

    #[test]
    fn traco_encosta_na_regua_deitada() {
        let r = regua(0.0);
        let g = r.guia((150.0, 70.0), 12.0).unwrap();
        assert_eq!(g, Guia::Reta(-1.0));
        let (x, y) = r.alinha((170.0, 20.0), g, 4.0);
        assert!((x - 170.0).abs() < 0.01 && (y - 64.0).abs() < 0.01, "{x} {y}");
        assert_eq!(r.alinha((900.0, 20.0), g, 4.0).0, 350.0, "não passa da ponta");
        assert!(r.guia((150.0, 100.0), 12.0).is_none());
        assert!(r.contem((150.0, 100.0)) && !r.contem((150.0, 140.0)));
    }

    #[test]
    fn regua_girada_da_linha_reta() {
        let mut r = regua(0.0);
        r.gira(45.0);
        let g = Guia::Reta(1.0);
        let (a, b) = (r.alinha((120.0, 60.0), g, 2.0), r.alinha((260.0, 190.0), g, 2.0));
        let ang = (b.1 - a.1).atan2(b.0 - a.0).to_degrees();
        assert!((ang - 45.0).abs() < 0.01, "{ang}");
        assert_eq!(r.mostrador(), 135);
        r.gira(-46.0);
        assert_eq!(r.graus, 179.0);
    }

    #[test]
    fn transferidor_prende_no_circulo() {
        let t = Regua { tipo: Tipo::Transferidor, centro: (100.0, 100.0), graus: 30.0, tam: 120.0, esc: 1.0 };
        let g = t.guia((100.0, 165.0), 8.0).unwrap();
        let p = t.alinha((300.0, 100.0), g, 6.0);
        assert!(((p.0 - 100.0).hypot(p.1 - 100.0) - 63.0).abs() < 0.01);
        assert!(t.guia((100.0, 100.0), 8.0).is_none());
        // Um quarto de volta num movimento só ainda sai redondo.
        let c = t.caminho((100.0, 37.0), (170.0, 100.0), g, 6.0);
        assert_eq!(c.len(), 30);
        assert!(c.iter().all(|p| ((p.0 - 100.0).hypot(p.1 - 100.0) - 63.0).abs() < 0.05 && p.0 > 99.0 && p.1 < 101.0));
        let (riscos, nums) = t.marcas();
        assert_eq!(nums.len(), 12);
        assert_eq!(riscos.matches('M').count(), 74);
    }
}
