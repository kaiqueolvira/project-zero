//! O que os números querem dizer: tempo, vento, ar, sol, lua e unidades.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize, Default)]
pub enum Vento {
    #[default]
    Kmh,
    Ms,
    Mph,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Unidades {
    pub fahrenheit: bool,
    pub vento: Vento,
}

impl Unidades {
    pub fn grau(self, c: f64) -> f64 {
        if self.fahrenheit { c * 9.0 / 5.0 + 32.0 } else { c }
    }

    pub fn temp(self, c: Option<f64>) -> String {
        c.map_or("–".into(), |c| {
            let v = self.grau(c).round() as i64;
            format!("{v}°")
        })
    }

    pub fn vento(self, k: Option<f64>) -> String {
        let Some(k) = k else { return "–".into() };
        match self.vento {
            Vento::Kmh => format!("{:.0} km/h", k),
            Vento::Ms => format!("{} m/s", decimal(k / 3.6)),
            Vento::Mph => format!("{:.0} mph", k / 1.609_344),
        }
    }
}

/// Uma casa, com vírgula.
pub fn decimal(v: f64) -> String {
    format!("{v:.1}").replace('.', ",")
}

/// Desenho do tempo: 0 sol, 1 lua, 2 sol e nuvem, 3 lua e nuvem, 4 nublado, 5 neblina, 6 garoa,
/// 7 chuva, 8 neve, 9 trovoada, 10 sem dado.
pub fn tempo(codigo: Option<f64>, dia: bool) -> (i32, &'static str) {
    let Some(c) = codigo else { return (10, "Sem dado") };
    match c as i64 {
        0 => (if dia { 0 } else { 1 }, if dia { "Ensolarado" } else { "Céu limpo" }),
        1 => (if dia { 2 } else { 3 }, "Poucas nuvens"),
        2 => (if dia { 2 } else { 3 }, "Parcialmente nublado"),
        3 => (4, "Nublado"),
        45 => (5, "Neblina"),
        48 => (5, "Neblina com geada"),
        51 => (6, "Garoa fraca"),
        53 => (6, "Garoa"),
        55 => (6, "Garoa forte"),
        56 | 57 => (6, "Garoa congelante"),
        61 => (7, "Chuva fraca"),
        63 => (7, "Chuva"),
        65 => (7, "Chuva forte"),
        66 | 67 => (7, "Chuva congelante"),
        71 => (8, "Neve fraca"),
        73 => (8, "Neve"),
        75 => (8, "Neve forte"),
        77 => (8, "Grãos de neve"),
        80 => (7, "Pancadas fracas"),
        81 => (7, "Pancadas de chuva"),
        82 => (7, "Pancadas fortes"),
        85 | 86 => (8, "Pancadas de neve"),
        95 => (9, "Trovoadas"),
        96 | 99 => (9, "Trovoadas com granizo"),
        _ => (10, "Sem dado"),
    }
}

/// De onde o vento vem.
pub fn rumo(g: Option<f64>) -> &'static str {
    const R: [&str; 8] = ["norte", "nordeste", "leste", "sudeste", "sul", "sudoeste", "oeste", "noroeste"];
    g.filter(|g| g.is_finite()).map_or("", |g| R[((g.rem_euclid(360.0) + 22.5) / 45.0) as usize % 8])
}

pub fn forca_vento(k: f64) -> &'static str {
    match k {
        k if k < 2.0 => "Calmo",
        k if k < 20.0 => "Fraco",
        k if k < 39.0 => "Moderado",
        k if k < 62.0 => "Forte",
        k if k < 89.0 => "Vendaval",
        _ => "Tempestade",
    }
}

pub fn uv(v: f64) -> &'static str {
    match v {
        v if v < 3.0 => "Baixo",
        v if v < 6.0 => "Moderado: use protetor",
        v if v < 8.0 => "Alto: evite o meio do dia",
        v if v < 11.0 => "Muito alto: evite o sol",
        _ => "Extremo: não se exponha",
    }
}

/// Índice europeu de qualidade do ar.
pub fn ar(v: f64) -> &'static str {
    match v {
        v if v <= 20.0 => "Bom",
        v if v <= 40.0 => "Razoável",
        v if v <= 60.0 => "Moderado",
        v if v <= 80.0 => "Ruim",
        v if v <= 100.0 => "Muito ruim",
        _ => "Péssimo",
    }
}

pub fn visibilidade(m: f64) -> &'static str {
    match m {
        m if m < 1000.0 => "Muito baixa: neblina",
        m if m < 4000.0 => "Baixa",
        m if m < 10000.0 => "Boa",
        _ => "Ótima",
    }
}

/// Fase da lua (0 nova, 0,5 cheia) e o nome, para segundos desde 1970.
pub fn lua(seg: i64) -> (f64, &'static str) {
    // Lua nova de 6/1/2000 às 18h14 UTC e o ciclo médio de 29,530588853 dias.
    let f = ((seg - 947_182_440) as f64 / 86400.0 / 29.530_588_853).rem_euclid(1.0);
    const N: [&str; 8] = ["Nova", "Crescente côncava", "Quarto crescente", "Crescente gibosa", "Cheia", "Minguante gibosa", "Quarto minguante", "Minguante côncava"];
    (f, N[(f * 8.0 + 0.5) as usize % 8])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unidades() {
        let c = Unidades::default();
        let f = Unidades { fahrenheit: true, vento: Vento::Ms };
        assert_eq!((c.temp(Some(-0.4)), f.temp(Some(25.0)), c.temp(None)), ("0°".into(), "77°".into(), "–".into()));
        assert_eq!((c.vento(Some(18.0)), f.vento(Some(18.0))), ("18 km/h".into(), "5,0 m/s".into()));
        assert_eq!(Unidades { vento: Vento::Mph, ..c }.vento(Some(16.09)), "10 mph");
    }

    #[test]
    fn nomes() {
        assert_eq!((rumo(Some(0.0)), rumo(Some(359.0)), rumo(Some(135.0)), rumo(None)), ("norte", "norte", "sudeste", ""));
        assert_eq!((tempo(Some(0.0), true).0, tempo(Some(0.0), false).0, tempo(Some(42.0), true).0, tempo(None, true).0), (0, 1, 10, 10));
        assert_eq!((uv(11.0), ar(41.0), forca_vento(0.0)), ("Extremo: não se exponha", "Moderado", "Calmo"));
    }

    #[test]
    fn luas_conhecidas() {
        // Cheia em 24/12/2026 01h28 UTC, nova em 12/08/2026 17h37 UTC (eclipse total do sol).
        assert_eq!(lua(1_798_075_680).1, "Cheia");
        assert_eq!(lua(1_786_556_220).1, "Nova");
        assert_eq!(lua(-5_000_000_000).1.is_empty(), false);
    }
}
