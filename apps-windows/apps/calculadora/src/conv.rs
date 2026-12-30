//! Conversor de unidades. A moeda usa a cotação que a pessoa digita (ver `moeda.rs`): sem rede.
//! Cada unidade vira a unidade base da categoria por `valor * fator + deslocamento`.

use crate::engine::{format_number, group};

pub struct Unit {
    pub name: &'static str,
    pub factor: f64,
    pub offset: f64,
}

const fn u(name: &'static str, factor: f64) -> Unit {
    Unit { name, factor, offset: 0.0 }
}

pub struct Category {
    pub id: &'static str,
    pub name: &'static str,
    pub glyph: &'static str,
    pub units: &'static [Unit],
    pub from: usize,
    pub to: usize,
    /// Aceita valores negativos (só temperatura, como no Windows).
    pub negative: bool,
}

const KIB: f64 = 1024.0;

pub static CATEGORIES: &[Category] = &[
    Category {
        id: "moeda",
        name: "Moeda",
        glyph: "\u{EAFD}",
        units: crate::moeda::UNIDADES,
        from: 1,
        to: 0,
        negative: false,
    },
    Category {
        id: "volume",
        name: "Volume",
        glyph: "\u{E7B8}",
        units: &[
            u("Mililitros", 1e-3),
            u("Centímetros cúbicos", 1e-3),
            u("Litros", 1.0),
            u("Metros cúbicos", 1000.0),
            u("Colheres de chá (EUA)", 0.004_928_921_593_75),
            u("Colheres de sopa (EUA)", 0.014_786_764_781_25),
            u("Onças fluidas (EUA)", 0.029_573_529_562_5),
            u("Xícaras (EUA)", 0.236_588_236_5),
            u("Pints (EUA)", 0.473_176_473),
            u("Quartos (EUA)", 0.946_352_946),
            u("Galões (EUA)", 3.785_411_784),
            u("Polegadas cúbicas", 0.016_387_064),
            u("Pés cúbicos", 28.316_846_592),
            u("Jardas cúbicas", 764.554_857_984),
            u("Galões (Reino Unido)", 4.546_09),
            u("Colheres de chá (Reino Unido)", 0.005_919_388_020_833_333),
            u("Colheres de sopa (Reino Unido)", 0.017_758_164_062_5),
            u("Onças fluidas (Reino Unido)", 0.028_413_062_5),
            u("Pints (Reino Unido)", 0.568_261_25),
            u("Quartos (Reino Unido)", 1.136_522_5),
        ],
        from: 2,
        to: 0,
        negative: false,
    },
    Category {
        id: "comprimento",
        name: "Comprimento",
        glyph: "\u{ECC6}",
        units: &[
            u("Ângstrons", 1e-10),
            u("Nanômetros", 1e-9),
            u("Mícrons", 1e-6),
            u("Milímetros", 1e-3),
            u("Centímetros", 1e-2),
            u("Metros", 1.0),
            u("Quilômetros", 1e3),
            u("Polegadas", 0.0254),
            u("Pés", 0.3048),
            u("Jardas", 0.9144),
            u("Milhas", 1609.344),
            u("Milhas náuticas", 1852.0),
        ],
        from: 4,
        to: 7,
        negative: false,
    },
    Category {
        id: "massa",
        name: "Peso e massa",
        glyph: "\u{F158}",
        units: &[
            u("Quilates", 2e-4),
            u("Miligramas", 1e-6),
            u("Centigramas", 1e-5),
            u("Decigramas", 1e-4),
            u("Gramas", 1e-3),
            u("Decagramas", 1e-2),
            u("Hectogramas", 1e-1),
            u("Quilogramas", 1.0),
            u("Toneladas métricas", 1e3),
            u("Onças", 0.028_349_523_125),
            u("Libras", 0.453_592_37),
            u("Stones", 6.350_293_18),
            u("Toneladas curtas (EUA)", 907.184_74),
            u("Toneladas longas (Reino Unido)", 1016.046_908_8),
        ],
        from: 7,
        to: 10,
        negative: false,
    },
    Category {
        id: "temperatura",
        name: "Temperatura",
        glyph: "\u{E9CA}",
        units: &[
            Unit { name: "Celsius", factor: 1.0, offset: 273.15 },
            Unit { name: "Fahrenheit", factor: 5.0 / 9.0, offset: 459.67 * 5.0 / 9.0 },
            Unit { name: "Kelvin", factor: 1.0, offset: 0.0 },
            Unit { name: "Rankine", factor: 5.0 / 9.0, offset: 0.0 },
        ],
        from: 0,
        to: 1,
        negative: true,
    },
    Category {
        id: "energia",
        name: "Energia",
        glyph: "\u{E945}",
        units: &[
            u("Elétron-volts", 1.602_176_634e-19),
            u("Joules", 1.0),
            u("Quilojoules", 1e3),
            u("Calorias térmicas", 4.184),
            u("Calorias alimentares", 4184.0),
            u("Pés-libras", 1.355_817_948_331_400_4),
            u("Unidades térmicas britânicas", 1055.055_852_62),
            u("Quilowatts-hora", 3.6e6),
        ],
        from: 4,
        to: 2,
        negative: false,
    },
    Category {
        id: "area",
        name: "Área",
        glyph: "\u{E9A6}",
        units: &[
            u("Milímetros quadrados", 1e-6),
            u("Centímetros quadrados", 1e-4),
            u("Metros quadrados", 1.0),
            u("Hectares", 1e4),
            u("Quilômetros quadrados", 1e6),
            u("Polegadas quadradas", 0.000_645_16),
            u("Pés quadrados", 0.092_903_04),
            u("Jardas quadradas", 0.836_127_36),
            u("Acres", 4046.856_422_4),
            u("Milhas quadradas", 2_589_988.110_336),
        ],
        from: 2,
        to: 6,
        negative: false,
    },
    Category {
        id: "velocidade",
        name: "Velocidade",
        glyph: "\u{EC4A}",
        units: &[
            u("Centímetros por segundo", 0.01),
            u("Metros por segundo", 1.0),
            u("Quilômetros por hora", 1.0 / 3.6),
            u("Pés por segundo", 0.3048),
            u("Milhas por hora", 0.447_04),
            u("Nós", 1852.0 / 3600.0),
            u("Mach", 340.3),
        ],
        from: 2,
        to: 4,
        negative: false,
    },
    Category {
        id: "tempo",
        name: "Tempo",
        glyph: "\u{E916}",
        units: &[
            u("Microssegundos", 1e-6),
            u("Milissegundos", 1e-3),
            u("Segundos", 1.0),
            u("Minutos", 60.0),
            u("Horas", 3600.0),
            u("Dias", 86400.0),
            u("Semanas", 604_800.0),
            u("Anos", 31_557_600.0),
        ],
        from: 4,
        to: 3,
        negative: false,
    },
    Category {
        id: "potencia",
        name: "Potência",
        glyph: "\u{E83E}",
        units: &[
            u("Watts", 1.0),
            u("Quilowatts", 1e3),
            u("Cavalos-vapor (EUA)", 745.699_871_582_270_2),
            u("Cavalos-vapor métricos (cv)", 735.498_75),
            u("Pés-libras por minuto", 0.022_596_965_805_523_33),
            u("BTUs por minuto", 17.584_264_210_333_33),
        ],
        from: 1,
        to: 2,
        negative: false,
    },
    Category {
        id: "dados",
        name: "Dados",
        glyph: "\u{E950}",
        units: &[
            u("Bits", 0.125),
            u("Nibbles", 0.5),
            u("Bytes", 1.0),
            u("Kilobits", 125.0),
            u("Kibibits", 128.0),
            u("Kilobytes", 1e3),
            u("Kibibytes", KIB),
            u("Megabits", 1.25e5),
            u("Mebibits", KIB * KIB / 8.0),
            u("Megabytes", 1e6),
            u("Mebibytes", KIB * KIB),
            u("Gigabits", 1.25e8),
            u("Gibibits", KIB * KIB * KIB / 8.0),
            u("Gigabytes", 1e9),
            u("Gibibytes", KIB * KIB * KIB),
            u("Terabits", 1.25e11),
            u("Tebibits", KIB * KIB * KIB * KIB / 8.0),
            u("Terabytes", 1e12),
            u("Tebibytes", KIB * KIB * KIB * KIB),
            u("Petabytes", 1e15),
            u("Pebibytes", KIB * KIB * KIB * KIB * KIB),
            u("Petabits", 1.25e14),
            u("Pebibits", KIB * KIB * KIB * KIB * KIB / 8.0),
            u("Exabits", 1.25e17),
            u("Exbibits", KIB * KIB * KIB * KIB * KIB * KIB / 8.0),
            u("Exabytes", 1e18),
            u("Exbibytes", KIB * KIB * KIB * KIB * KIB * KIB),
            u("Zettabits", 1.25e20),
            u("Zebibits", KIB * KIB * KIB * KIB * KIB * KIB * KIB / 8.0),
            u("Zettabytes", 1e21),
            u("Zebibytes", KIB * KIB * KIB * KIB * KIB * KIB * KIB),
            u("Yottabits", 1.25e23),
            u("Yobibits", KIB * KIB * KIB * KIB * KIB * KIB * KIB * KIB / 8.0),
            u("Yottabytes", 1e24),
            u("Yobibytes", KIB * KIB * KIB * KIB * KIB * KIB * KIB * KIB),
        ],
        from: 13,
        to: 9,
        negative: false,
    },
    Category {
        id: "pressao",
        name: "Pressão",
        glyph: "\u{EC48}",
        units: &[
            u("Atmosferas", 101_325.0),
            u("Bars", 1e5),
            u("Quilopascals", 1e3),
            u("Milímetros de mercúrio", 133.322_387_415),
            u("Pascals", 1.0),
            u("Libras por polegada quadrada (psi)", 6894.757_293_168),
        ],
        from: 0,
        to: 1,
        negative: false,
    },
    Category {
        id: "angulo",
        name: "Ângulo",
        glyph: "\u{EB3C}",
        units: &[
            u("Graus", 1.0),
            u("Radianos", 180.0 / std::f64::consts::PI),
            u("Grados", 0.9),
        ],
        from: 0,
        to: 1,
        negative: false,
    },
];

pub fn convert(cat: &Category, from: usize, to: usize, v: f64) -> f64 {
    let (a, b) = (&cat.units[from], &cat.units[to]);
    let base = v * a.factor + a.offset;
    (base - b.offset) / b.factor
}

/// Coisas do dia a dia para comparar (os "quantos X" do original), na unidade base da categoria.
fn curiosas(id: &str) -> &'static [(&'static str, f64)] {
    match id {
        "volume" => &[("xícaras de café", 0.236_588_2), ("banheiras", 378.5412), ("piscinas olímpicas", 3_750_000.0)],
        "comprimento" => &[("clipes de papel", 0.035_052), ("mãos", 0.186_69), ("aviões jumbo", 76.0)],
        "massa" => &[("flocos de neve", 2e-6), ("bolas de futebol", 0.4325), ("elefantes", 4000.0), ("baleias", 90_000.0)],
        "energia" => &[("pilhas", 9000.0), ("bananas", 439_614.0), ("fatias de bolo", 1_046_700.0)],
        "area" => &[("mãos", 0.012_516_104), ("folhas de papel", 0.060_322_46), ("campos de futebol", 10_869.66), ("castelos", 100_000.0)],
        "velocidade" => &[("tartarugas", 0.0894), ("cavalos", 20.115), ("aviões a jato", 245.85)],
        "potencia" => &[("lâmpadas", 60.0), ("cavalos", 745.7), ("locomotivas", 2_982_799.486)],
        "dados" => &[("disquetes", 1_474_560.0), ("CDs", 734_003_200.0), ("DVDs", 5_046_586_572.8)],
        _ => &[],
    }
}

/// Número curto das comparações: 2 casas, ou mais quando é pequeno.
fn curto(v: f64) -> String {
    let casas = if v.abs() >= 100.0 { 0 } else if v.abs() >= 1.0 { 2 } else { 3 };
    let s = format!("{v:.casas$}");
    group(if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.') } else { &s })
}

/// "Aproximadamente igual a": até duas outras unidades e uma coisa do dia a dia, as mais
/// próximas de 1 em ordem de grandeza.
pub fn comparacoes(cat: &Category, de: usize, para: usize, v: f64) -> Vec<String> {
    if v == 0.0 || !v.is_finite() || matches!(cat.id, "moeda" | "temperatura") {
        return vec![];
    }
    let base = v * cat.units[de].factor;
    let perto = |x: f64| x.abs().log10().abs();
    let serve = |x: f64| (0.01..1e7).contains(&x.abs());
    let mut unid: Vec<(f64, &str)> = cat
        .units
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != de && *i != para)
        .map(|(_, u)| (base / u.factor, u.name))
        .filter(|(x, _)| serve(*x))
        .collect();
    unid.sort_by(|a, b| perto(a.0).total_cmp(&perto(b.0)));
    unid.truncate(2);
    let mut r: Vec<String> = unid.into_iter().map(|(x, n)| format!("{} {}", curto(x), n.to_lowercase())).collect();
    let mut c: Vec<(f64, &str)> = curiosas(cat.id).iter().map(|(n, f)| (base / f, *n)).filter(|(x, _)| serve(*x)).collect();
    c.sort_by(|a, b| perto(a.0).total_cmp(&perto(b.0)));
    if let Some((x, n)) = c.first() {
        r.push(format!("{} {n}", curto(*x)));
    }
    r
}

/// Estado do conversor: um campo é a entrada (digitado), o outro é o resultado.
pub struct Conv {
    pub cat: usize,
    pub units: [usize; 2],
    pub active: usize,
    entry: String,
    /// Moeda: quanto vale 1 da unidade 0 na unidade 1 (nada = sem cotação guardada).
    pub taxa: Option<f64>,
}

impl Conv {
    pub fn new(cat: usize) -> Self {
        let c = &CATEGORIES[cat];
        Conv { cat, units: [c.from, c.to], active: 0, entry: "0".into(), taxa: None }
    }

    pub fn category(&self) -> &'static Category {
        &CATEGORIES[self.cat]
    }

    pub fn moeda(&self) -> bool {
        self.category().id == "moeda"
    }

    pub fn comparacoes(&self) -> Vec<String> {
        comparacoes(self.category(), self.units[self.active], self.units[1 - self.active], self.input())
    }

    fn input(&self) -> f64 {
        self.entry.parse().unwrap_or(0.0)
    }

    fn output(&self) -> f64 {
        let o = 1 - self.active;
        if self.moeda() {
            return match self.taxa {
                Some(t) if self.active == 0 => self.input() * t,
                Some(t) => self.input() / t,
                None => f64::NAN,
            };
        }
        convert(self.category(), self.units[self.active], self.units[o], self.input())
    }

    /// Texto dos dois campos.
    pub fn values(&self) -> [String; 2] {
        let a = group(&self.entry);
        let o = self.output();
        let b = if !o.is_finite() {
            "—".into()
        } else if self.moeda() {
            crate::moeda::formatar(o, self.units[1 - self.active])
        } else {
            format_number(o)
        };
        if self.active == 0 { [a, b] } else { [b, a] }
    }

    /// Torna o campo `i` a entrada; ele passa a conter o valor que mostrava.
    pub fn activate(&mut self, i: usize) {
        if i == self.active || i > 1 {
            return;
        }
        let v = self.output();
        self.active = i;
        self.entry = if !v.is_finite() {
            "0".into()
        } else if self.moeda() {
            crate::moeda::cru(v, self.units[i])
        } else {
            raw(v)
        };
    }

    pub fn set_unit(&mut self, field: usize, unit: usize) {
        if field < 2 && unit < self.category().units.len() {
            self.units[field] = unit;
        }
    }

    /// Troca as unidades de lugar (o valor digitado fica onde está).
    pub fn swap(&mut self) {
        self.units.swap(0, 1);
    }

    pub fn press(&mut self, key: &str) {
        match key {
            "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
                if self.entry.chars().filter(|c| c.is_ascii_digit()).count() >= 16 {
                    return;
                }
                if self.entry == "0" {
                    self.entry.clear();
                } else if self.entry == "-0" {
                    self.entry = "-".into();
                }
                self.entry.push_str(key);
            }
            "," | "." => {
                if !self.entry.contains('.') {
                    self.entry.push('.');
                }
            }
            "back" => {
                self.entry.pop();
                if self.entry.is_empty() || self.entry == "-" {
                    self.entry = "0".into();
                }
            }
            "CE" | "C" => self.entry = "0".into(),
            "neg" if self.category().negative => {
                if let Some(r) = self.entry.strip_prefix('-') {
                    self.entry = r.to_string();
                } else {
                    self.entry.insert(0, '-');
                }
            }
            _ => {}
        }
    }
}

/// Número como texto cru ('.' decimal), sem ruído de ponto flutuante.
fn raw(v: f64) -> String {
    crate::engine::parse_display(&format_number(v)).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cat(id: &str) -> &'static Category {
        CATEGORIES.iter().find(|c| c.id == id).unwrap()
    }

    fn idx(c: &Category, name: &str) -> usize {
        c.units.iter().position(|u| u.name == name).unwrap()
    }

    fn conv(id: &str, from: &str, to: &str, v: f64) -> f64 {
        let c = cat(id);
        convert(c, idx(c, from), idx(c, to), v)
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-9 * b.abs().max(1.0)
    }

    #[test]
    fn valores_conhecidos() {
        assert!(close(conv("comprimento", "Polegadas", "Centímetros", 1.0), 2.54));
        assert!(close(conv("comprimento", "Milhas", "Quilômetros", 1.0), 1.609344));
        assert!(close(conv("massa", "Libras", "Quilogramas", 1.0), 0.45359237));
        assert!(close(conv("temperatura", "Celsius", "Fahrenheit", 100.0), 212.0));
        assert!(close(conv("temperatura", "Fahrenheit", "Celsius", -40.0), -40.0));
        assert!(close(conv("temperatura", "Celsius", "Kelvin", 0.0), 273.15));
        assert!(close(conv("temperatura", "Kelvin", "Rankine", 100.0), 180.0));
        assert!(close(conv("volume", "Galões (EUA)", "Litros", 1.0), 3.785411784));
        assert!(close(conv("area", "Hectares", "Metros quadrados", 1.0), 10_000.0));
        assert!(close(conv("velocidade", "Quilômetros por hora", "Metros por segundo", 36.0), 10.0));
        assert!(close(conv("tempo", "Dias", "Horas", 2.0), 48.0));
        assert!(close(conv("dados", "Kibibytes", "Bytes", 1.0), 1024.0));
        assert!(close(conv("dados", "Kilobytes", "Bytes", 1.0), 1000.0));
        assert!(close(conv("dados", "Bytes", "Bits", 1.0), 8.0));
        assert!(close(conv("dados", "Gibibytes", "Mebibytes", 1.0), 1024.0));
        assert!(close(conv("energia", "Quilowatts-hora", "Joules", 1.0), 3.6e6));
        assert!(close(conv("energia", "Calorias alimentares", "Quilojoules", 1.0), 4.184));
        assert!(close(conv("pressao", "Atmosferas", "Pascals", 1.0), 101_325.0));
        assert!(close(conv("pressao", "Bars", "Quilopascals", 1.0), 100.0));
        assert!(close(conv("angulo", "Radianos", "Graus", std::f64::consts::PI), 180.0));
        assert!(close(conv("angulo", "Graus", "Grados", 90.0), 100.0));
    }

    #[test]
    fn ida_e_volta() {
        for c in CATEGORIES {
            for a in 0..c.units.len() {
                for b in 0..c.units.len() {
                    for v in [0.0, 1.0, 37.5, 12345.678] {
                        let there = convert(c, a, b, v);
                        let back = convert(c, b, a, there);
                        assert!(close(back, v), "{} {} -> {} : {v} voltou {back}", c.id, c.units[a].name, c.units[b].name);
                    }
                }
            }
        }
    }

    #[test]
    fn quantos_x() {
        let c = cat("comprimento");
        let v = comparacoes(c, idx(c, "Metros"), idx(c, "Pés"), 152.0);
        assert_eq!(v.len(), 3);
        assert_eq!(v[2], "2 aviões jumbo");
        assert!(comparacoes(c, 0, 1, 0.0).is_empty());
        let t = cat("temperatura");
        assert!(comparacoes(t, 0, 1, 20.0).is_empty());
        assert!(close(conv("volume", "Pints (Reino Unido)", "Mililitros", 1.0), 568.26125));
        assert!(close(conv("dados", "Yobibytes", "Zebibytes", 1.0), 1024.0));
        assert!(close(conv("comprimento", "Nanômetros", "Ângstrons", 1.0), 10.0));
    }

    #[test]
    fn digitacao_e_troca() {
        let i = CATEGORIES.iter().position(|c| c.id == "comprimento").unwrap();
        let mut c = Conv::new(i);
        c.units = [idx(cat("comprimento"), "Metros"), idx(cat("comprimento"), "Centímetros")];
        for k in ["1", ",", "5"] {
            c.press(k);
        }
        assert_eq!(c.values(), ["1,5".to_string(), "150".to_string()]);
        c.swap();
        assert_eq!(c.values()[1], "0,015");
        c.activate(1);
        assert_eq!(c.values()[1], "0,015");
        for _ in 0..4 {
            c.press("back");
        }
        assert_eq!(c.values(), ["0".to_string(), "0".to_string()]);
        // Negativo só na temperatura.
        c.press("5");
        c.press("neg");
        assert!(!c.values()[1].starts_with('-'));
        let t = CATEGORIES.iter().position(|c| c.id == "temperatura").unwrap();
        let mut c = Conv::new(t);
        c.press("4");
        c.press("0");
        c.press("neg");
        assert_eq!(c.values(), ["-40".to_string(), "-40".to_string()]);
    }
}
