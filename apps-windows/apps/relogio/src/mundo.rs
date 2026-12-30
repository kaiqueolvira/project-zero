//! Relógio mundial: cidades com latitude e longitude, busca, nascer e pôr do sol (fórmulas da
//! NOAA), mapa-múndi em vetor feito à mão e a sombra da noite. Nada vem da internet.

use chrono::{DateTime, Datelike, Local, NaiveDate, Offset, TimeZone, Timelike, Utc};
use chrono_tz::Tz;

/// Nome, fuso, latitude, longitude. Os nomes são gravados: não mude os que já existem.
#[rustfmt::skip]
pub const CIDADES: &[(&str, &str, f32, f32)] = &[
    ("Abu Dhabi, Emirados Árabes", "Asia/Dubai", 24.45, 54.38),
    ("Abuja, Nigéria", "Africa/Lagos", 9.06, 7.49),
    ("Acra, Gana", "Africa/Accra", 5.60, -0.19),
    ("Adelaide, Austrália", "Australia/Adelaide", -34.93, 138.60),
    ("Adis Abeba, Etiópia", "Africa/Addis_Ababa", 9.03, 38.74),
    ("Amsterdã, Holanda", "Europe/Amsterdam", 52.37, 4.90),
    ("Anchorage, EUA", "America/Anchorage", 61.22, -149.90),
    ("Ancara, Turquia", "Europe/Istanbul", 39.93, 32.86),
    ("Aracaju, Brasil", "America/Maceio", -10.91, -37.07),
    ("Argel, Argélia", "Africa/Algiers", 36.75, 3.06),
    ("Assunção, Paraguai", "America/Asuncion", -25.26, -57.58),
    ("Atenas, Grécia", "Europe/Athens", 37.98, 23.73),
    ("Auckland, Nova Zelândia", "Pacific/Auckland", -36.85, 174.76),
    ("Bagdá, Iraque", "Asia/Baghdad", 33.31, 44.37),
    ("Baku, Azerbaijão", "Asia/Baku", 40.41, 49.87),
    ("Bangkok, Tailândia", "Asia/Bangkok", 13.76, 100.50),
    ("Barcelona, Espanha", "Europe/Madrid", 41.39, 2.17),
    ("Beirute, Líbano", "Asia/Beirut", 33.89, 35.50),
    ("Belém, Brasil", "America/Belem", -1.46, -48.50),
    ("Belgrado, Sérvia", "Europe/Belgrade", 44.79, 20.45),
    ("Belo Horizonte, Brasil", "America/Sao_Paulo", -19.92, -43.94),
    ("Berlim, Alemanha", "Europe/Berlin", 52.52, 13.40),
    ("Boa Vista, Brasil", "America/Boa_Vista", 2.82, -60.67),
    ("Bogotá, Colômbia", "America/Bogota", 4.71, -74.07),
    ("Boston, EUA", "America/New_York", 42.36, -71.06),
    ("Brasília, Brasil", "America/Sao_Paulo", -15.79, -47.88),
    ("Brisbane, Austrália", "Australia/Brisbane", -27.47, 153.03),
    ("Bruxelas, Bélgica", "Europe/Brussels", 50.85, 4.35),
    ("Bucareste, Romênia", "Europe/Bucharest", 44.43, 26.10),
    ("Budapeste, Hungria", "Europe/Budapest", 47.50, 19.04),
    ("Buenos Aires, Argentina", "America/Argentina/Buenos_Aires", -34.60, -58.38),
    ("Cabul, Afeganistão", "Asia/Kabul", 34.56, 69.21),
    ("Cairo, Egito", "Africa/Cairo", 30.04, 31.24),
    ("Calgary, Canadá", "America/Edmonton", 51.05, -114.07),
    ("Campo Grande, Brasil", "America/Campo_Grande", -20.47, -54.62),
    ("Caracas, Venezuela", "America/Caracas", 10.48, -66.90),
    ("Carachi, Paquistão", "Asia/Karachi", 24.86, 67.01),
    ("Casablanca, Marrocos", "Africa/Casablanca", 33.57, -7.59),
    ("Catmandu, Nepal", "Asia/Kathmandu", 27.72, 85.32),
    ("Chicago, EUA", "America/Chicago", 41.88, -87.63),
    ("Cidade da Guatemala, Guatemala", "America/Guatemala", 14.63, -90.51),
    ("Cidade do Cabo, África do Sul", "Africa/Johannesburg", -33.92, 18.42),
    ("Cidade do México, México", "America/Mexico_City", 19.43, -99.13),
    ("Cidade do Panamá, Panamá", "America/Panama", 8.98, -79.52),
    ("Colombo, Sri Lanka", "Asia/Colombo", 6.93, 79.86),
    ("Copenhague, Dinamarca", "Europe/Copenhagen", 55.68, 12.57),
    ("Cuiabá, Brasil", "America/Cuiaba", -15.60, -56.10),
    ("Curitiba, Brasil", "America/Sao_Paulo", -25.43, -49.27),
    ("Daca, Bangladesh", "Asia/Dhaka", 23.81, 90.41),
    ("Dacar, Senegal", "Africa/Dakar", 14.72, -17.47),
    ("Denver, EUA", "America/Denver", 39.74, -104.99),
    ("Díli, Timor-Leste", "Asia/Dili", -8.56, 125.57),
    ("Doha, Catar", "Asia/Qatar", 25.29, 51.53),
    ("Dubai, Emirados Árabes", "Asia/Dubai", 25.20, 55.27),
    ("Dublin, Irlanda", "Europe/Dublin", 53.35, -6.26),
    ("Edimburgo, Reino Unido", "Europe/London", 55.95, -3.19),
    ("Estocolmo, Suécia", "Europe/Stockholm", 59.33, 18.07),
    ("Fernando de Noronha, Brasil", "America/Noronha", -3.85, -32.42),
    ("Florianópolis, Brasil", "America/Sao_Paulo", -27.60, -48.55),
    ("Fortaleza, Brasil", "America/Fortaleza", -3.73, -38.52),
    ("Frankfurt, Alemanha", "Europe/Berlin", 50.11, 8.68),
    ("Genebra, Suíça", "Europe/Zurich", 46.20, 6.14),
    ("Goiânia, Brasil", "America/Sao_Paulo", -16.69, -49.26),
    ("Halifax, Canadá", "America/Halifax", 44.65, -63.58),
    ("Hanói, Vietnã", "Asia/Bangkok", 21.03, 105.85),
    ("Harare, Zimbábue", "Africa/Harare", -17.83, 31.05),
    ("Havana, Cuba", "America/Havana", 23.11, -82.37),
    ("Helsinque, Finlândia", "Europe/Helsinki", 60.17, 24.94),
    ("Ho Chi Minh, Vietnã", "Asia/Ho_Chi_Minh", 10.82, 106.63),
    ("Hong Kong, China", "Asia/Hong_Kong", 22.32, 114.17),
    ("Honolulu, EUA", "Pacific/Honolulu", 21.31, -157.86),
    ("Houston, EUA", "America/Chicago", 29.76, -95.37),
    ("Istambul, Turquia", "Europe/Istanbul", 41.01, 28.98),
    ("Jacarta, Indonésia", "Asia/Jakarta", -6.21, 106.85),
    ("Jerusalém, Israel", "Asia/Jerusalem", 31.77, 35.21),
    ("Joanesburgo, África do Sul", "Africa/Johannesburg", -26.20, 28.05),
    ("João Pessoa, Brasil", "America/Fortaleza", -7.12, -34.86),
    ("Kiev, Ucrânia", "Europe/Kiev", 50.45, 30.52),
    ("Kinshasa, Congo", "Africa/Kinshasa", -4.44, 15.27),
    ("Kuala Lumpur, Malásia", "Asia/Kuala_Lumpur", 3.14, 101.69),
    ("Kuwait, Kuwait", "Asia/Kuwait", 29.38, 47.98),
    ("La Paz, Bolívia", "America/La_Paz", -16.50, -68.15),
    ("Lagos, Nigéria", "Africa/Lagos", 6.52, 3.38),
    ("Las Vegas, EUA", "America/Los_Angeles", 36.17, -115.14),
    ("Lima, Peru", "America/Lima", -12.05, -77.04),
    ("Lisboa, Portugal", "Europe/Lisbon", 38.72, -9.14),
    ("Londres, Reino Unido", "Europe/London", 51.51, -0.13),
    ("Los Angeles, EUA", "America/Los_Angeles", 34.05, -118.24),
    ("Luanda, Angola", "Africa/Luanda", -8.84, 13.23),
    ("Luxemburgo, Luxemburgo", "Europe/Luxembourg", 49.61, 6.13),
    ("Macapá, Brasil", "America/Belem", 0.03, -51.07),
    ("Maceió, Brasil", "America/Maceio", -9.67, -35.74),
    ("Madri, Espanha", "Europe/Madrid", 40.42, -3.70),
    ("Manágua, Nicarágua", "America/Managua", 12.11, -86.24),
    ("Manaus, Brasil", "America/Manaus", -3.12, -60.02),
    ("Manila, Filipinas", "Asia/Manila", 14.60, 120.98),
    ("Maputo, Moçambique", "Africa/Maputo", -25.97, 32.57),
    ("Melbourne, Austrália", "Australia/Melbourne", -37.81, 144.96),
    ("Miami, EUA", "America/New_York", 25.76, -80.19),
    ("Milão, Itália", "Europe/Rome", 45.46, 9.19),
    ("Montevidéu, Uruguai", "America/Montevideo", -34.90, -56.16),
    ("Montreal, Canadá", "America/Toronto", 45.50, -73.57),
    ("Moscou, Rússia", "Europe/Moscow", 55.76, 37.62),
    ("Mumbai, Índia", "Asia/Kolkata", 19.08, 72.88),
    ("Munique, Alemanha", "Europe/Berlin", 48.14, 11.58),
    ("Nairóbi, Quênia", "Africa/Nairobi", -1.29, 36.82),
    ("Natal, Brasil", "America/Fortaleza", -5.79, -35.21),
    ("Nova Délhi, Índia", "Asia/Kolkata", 28.61, 77.21),
    ("Nova York, EUA", "America/New_York", 40.71, -74.01),
    ("Novosibirsk, Rússia", "Asia/Novosibirsk", 55.01, 82.94),
    ("Nuuk, Groenlândia", "America/Nuuk", 64.18, -51.72),
    ("Osaka, Japão", "Asia/Tokyo", 34.69, 135.50),
    ("Oslo, Noruega", "Europe/Oslo", 59.91, 10.75),
    ("Palmas, Brasil", "America/Araguaina", -10.18, -48.33),
    ("Paris, França", "Europe/Paris", 48.86, 2.35),
    ("Pequim, China", "Asia/Shanghai", 39.90, 116.41),
    ("Perth, Austrália", "Australia/Perth", -31.95, 115.86),
    ("Phoenix, EUA", "America/Phoenix", 33.45, -112.07),
    ("Ponta Delgada, Açores", "Atlantic/Azores", 37.74, -25.67),
    ("Porto Alegre, Brasil", "America/Sao_Paulo", -30.03, -51.23),
    ("Porto Velho, Brasil", "America/Porto_Velho", -8.76, -63.90),
    ("Porto, Portugal", "Europe/Lisbon", 41.16, -8.63),
    ("Praga, Tchéquia", "Europe/Prague", 50.08, 14.44),
    ("Praia, Cabo Verde", "Atlantic/Cape_Verde", 14.93, -23.51),
    ("Quito, Equador", "America/Guayaquil", -0.18, -78.47),
    ("Recife, Brasil", "America/Recife", -8.05, -34.88),
    ("Reykjavik, Islândia", "Atlantic/Reykjavik", 64.15, -21.94),
    ("Riad, Arábia Saudita", "Asia/Riyadh", 24.71, 46.68),
    ("Rio Branco, Brasil", "America/Rio_Branco", -9.97, -67.82),
    ("Rio de Janeiro, Brasil", "America/Sao_Paulo", -22.91, -43.17),
    ("Roma, Itália", "Europe/Rome", 41.90, 12.50),
    ("Salvador, Brasil", "America/Bahia", -12.97, -38.50),
    ("Samoa, Apia", "Pacific/Apia", -13.83, -171.77),
    ("San Francisco, EUA", "America/Los_Angeles", 37.77, -122.42),
    ("San José, Costa Rica", "America/Costa_Rica", 9.93, -84.08),
    ("Santiago, Chile", "America/Santiago", -33.45, -70.67),
    ("Santo Domingo, República Dominicana", "America/Santo_Domingo", 18.49, -69.93),
    ("São Luís, Brasil", "America/Fortaleza", -2.53, -44.30),
    ("São Paulo, Brasil", "America/Sao_Paulo", -23.55, -46.63),
    ("Seattle, EUA", "America/Los_Angeles", 47.61, -122.33),
    ("Seul, Coreia do Sul", "Asia/Seoul", 37.57, 126.98),
    ("Singapura", "Asia/Singapore", 1.35, 103.82),
    ("Sófia, Bulgária", "Europe/Sofia", 42.70, 23.32),
    ("St. John's, Canadá", "America/St_Johns", 47.56, -52.71),
    ("Suva, Fiji", "Pacific/Fiji", -18.14, 178.44),
    ("Sydney, Austrália", "Australia/Sydney", -33.87, 151.21),
    ("Taipé, Taiwan", "Asia/Taipei", 25.03, 121.57),
    ("Tashkent, Uzbequistão", "Asia/Tashkent", 41.30, 69.24),
    ("Teerã, Irã", "Asia/Tehran", 35.69, 51.39),
    ("Teresina, Brasil", "America/Fortaleza", -5.09, -42.80),
    ("Tóquio, Japão", "Asia/Tokyo", 35.68, 139.69),
    ("Toronto, Canadá", "America/Toronto", 43.65, -79.38),
    ("Tunis, Tunísia", "Africa/Tunis", 36.81, 10.18),
    ("Vancouver, Canadá", "America/Vancouver", 49.28, -123.12),
    ("Varsóvia, Polônia", "Europe/Warsaw", 52.23, 21.01),
    ("Viena, Áustria", "Europe/Vienna", 48.21, 16.37),
    ("Vitória, Brasil", "America/Sao_Paulo", -20.32, -40.34),
    ("Vladivostok, Rússia", "Asia/Vladivostok", 43.12, 131.89),
    ("Washington, EUA", "America/New_York", 38.91, -77.04),
    ("Wellington, Nova Zelândia", "Pacific/Auckland", -41.29, 174.78),
    ("Xangai, China", "Asia/Shanghai", 31.23, 121.47),
    ("Yangon, Mianmar", "Asia/Yangon", 16.87, 96.20),
    ("Zurique, Suíça", "Europe/Zurich", 47.38, 8.54),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Cidade {
    /// O que fica gravado: o nome da tabela ou o código do fuso.
    pub id: String,
    pub nome: String,
    pub tz: Tz,
    pub pos: Option<(f64, f64)>,
}

/// Cidade pelo que foi gravado. Fusos fora da tabela não têm posição no mapa.
pub fn cidade(id: &str) -> Option<Cidade> {
    if let Some((n, tz, la, lo)) = CIDADES.iter().find(|c| c.0 == id) {
        return Some(Cidade { id: id.into(), nome: n.to_string(), tz: tz.parse().ok()?, pos: Some((*la as f64, *lo as f64)) });
    }
    let tz: Tz = id.parse().ok()?;
    let (regiao, nome) = id.rsplit_once('/')?;
    Some(Cidade { id: id.into(), nome: format!("{} ({regiao})", nome.replace('_', " ")), tz, pos: None })
}

/// Minúsculas e sem acento, para a busca.
pub fn simples(t: &str) -> String {
    t.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'ê' | 'è' => 'e',
            'í' | 'î' => 'i',
            'ó' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ü' => 'u',
            'ç' => 'c',
            '_' => ' ',
            c => c,
        })
        .collect()
}

/// Busca por cidade, país ou fuso. Quem começa com o texto vem primeiro.
pub fn buscar(texto: &str) -> Vec<Cidade> {
    let t = simples(texto.trim());
    let mut v: Vec<(bool, Cidade)> = CIDADES
        .iter()
        .filter(|c| simples(c.0).contains(&t) || simples(c.1).contains(&t))
        .filter_map(|c| Some((!simples(c.0).starts_with(&t), cidade(c.0)?)))
        .collect();
    v.sort_by_key(|x| x.0);
    let mut v: Vec<Cidade> = v.into_iter().map(|x| x.1).collect();
    // Os outros fusos que o app conhece, só quando a pessoa procura.
    if !t.is_empty() {
        let regioes = ["Africa/", "America/", "Antarctica/", "Asia/", "Atlantic/", "Australia/", "Europe/", "Indian/", "Pacific/"];
        v.extend(
            chrono_tz::TZ_VARIANTS
                .iter()
                .map(|z| z.name())
                .filter(|n| regioes.iter().any(|r| n.starts_with(r)) && simples(n).contains(&t) && !CIDADES.iter().any(|c| c.1 == *n))
                .filter_map(cidade),
        );
    }
    v
}

pub fn desvio_min(tz: Tz, t: DateTime<Utc>) -> i32 {
    t.with_timezone(&tz).offset().fix().local_minus_utc() / 60
}

/// "3 h 30 min à frente".
pub fn diferenca(min: i32) -> String {
    if min == 0 {
        return "Mesmo horário que você".into();
    }
    let (h, m) = (min.abs() / 60, min.abs() % 60);
    let q = match (h, m) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    };
    format!("{q} {}", if min > 0 { "à frente" } else { "atrás" })
}

pub fn dia_relativo(d: NaiveDate, hoje: NaiveDate) -> String {
    match (d - hoje).num_days() {
        0 => "Hoje".into(),
        1 => "Amanhã".into(),
        -1 => "Ontem".into(),
        _ => d.format("%d/%m").to_string(),
    }
}

// ---------- sol

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sol {
    /// Nascer e pôr do sol.
    Dia(DateTime<Utc>, DateTime<Utc>),
    SempreDia,
    SempreNoite,
}

/// Declinação do sol (graus) e equação do tempo (minutos).
fn sol(t: DateTime<Utc>) -> (f64, f64) {
    let jc = (t.timestamp() as f64 / 86400.0 + 2440587.5 - 2451545.0) / 36525.0;
    let l0 = (280.46646 + jc * (36000.76983 + jc * 0.0003032)).rem_euclid(360.0).to_radians();
    let m = (357.52911 + jc * (35999.05029 - 0.0001537 * jc)).to_radians();
    let e = 0.016708634 - jc * (0.000042037 + 0.0000001267 * jc);
    let c = m.sin() * (1.914602 - jc * (0.004817 + 0.000014 * jc)) + (2.0 * m).sin() * (0.019993 - 0.000101 * jc) + (3.0 * m).sin() * 0.000289;
    let om = (125.04 - 1934.136 * jc).to_radians();
    let lon = (l0.to_degrees() + c - 0.00569 - 0.00478 * om.sin()).to_radians();
    let ob = (23.0 + (26.0 + (21.448 - jc * (46.815 + jc * (0.00059 - jc * 0.001813))) / 60.0) / 60.0 + 0.00256 * om.cos()).to_radians();
    let dec = (ob.sin() * lon.sin()).asin().to_degrees();
    let y = (ob / 2.0).tan().powi(2);
    let eq = y * (2.0 * l0).sin() - 2.0 * e * m.sin() + 4.0 * e * y * m.sin() * (2.0 * l0).cos()
        - 0.5 * y * y * (4.0 * l0).sin()
        - 1.25 * e * e * (2.0 * m).sin();
    (dec, 4.0 * eq.to_degrees())
}

/// Seno da altura do sol num lugar.
fn altura(lat: f64, lon: f64, t: DateTime<Utc>) -> f64 {
    let (dec, eq) = sol(t);
    let min = t.num_seconds_from_midnight() as f64 / 60.0 + eq + 4.0 * lon;
    let h = (min / 4.0 - 180.0).to_radians();
    let (la, d) = (lat.to_radians(), dec.to_radians());
    la.sin() * d.sin() + la.cos() * d.cos() * h.cos()
}

/// Altura do sol no nascer: a borda de cima no horizonte, com a refração do ar.
const HORIZONTE: f64 = -0.833;

pub fn e_dia(lat: f64, lon: f64, t: DateTime<Utc>) -> bool {
    altura(lat, lon, t) > HORIZONTE.to_radians().sin()
}

/// Nascer e pôr do sol do dia `d` do lugar.
pub fn nascer_por(lat: f64, lon: f64, tz: Tz, d: NaiveDate) -> Option<Sol> {
    let meio = tz.from_local_datetime(&d.and_hms_opt(12, 0, 0)?).earliest()?.with_timezone(&Utc);
    let calc = |t: DateTime<Utc>, lado: f64| -> Result<DateTime<Utc>, bool> {
        let (dec, eq) = sol(t);
        let (la, de) = (lat.to_radians(), dec.to_radians());
        let c = (HORIZONTE.to_radians().sin() - la.sin() * de.sin()) / (la.cos() * de.cos());
        if !(-1.0..=1.0).contains(&c) {
            return Err(c < -1.0);
        }
        let min = 720.0 - 4.0 * lon - eq + lado * 4.0 * c.acos().to_degrees();
        let dia = meio.date_naive().and_hms_opt(0, 0, 0).map_or(meio, |n| n.and_utc());
        let mut x = dia + chrono::Duration::seconds((min * 60.0) as i64);
        // O dia do lugar e o dia UTC podem não ser o mesmo.
        while (x - meio).num_hours() > 13 {
            x -= chrono::Duration::days(1);
        }
        while (x - meio).num_hours() < -13 {
            x += chrono::Duration::days(1);
        }
        Ok(x)
    };
    let fino = |lado| calc(meio, lado).and_then(|t| calc(t, lado));
    Some(match (fino(-1.0), fino(1.0)) {
        (Ok(a), Ok(b)) => Sol::Dia(a, b),
        (Err(true), _) | (_, Err(true)) => Sol::SempreDia,
        _ => Sol::SempreNoite,
    })
}

pub fn texto_sol(c: &Cidade, t: DateTime<Utc>) -> String {
    let Some((la, lo)) = c.pos else { return String::new() };
    match nascer_por(la, lo, c.tz, t.with_timezone(&c.tz).date_naive()) {
        Some(Sol::Dia(a, b)) => {
            let h = |t: DateTime<Utc>| (t + chrono::Duration::seconds(30)).with_timezone(&c.tz).format("%H:%M").to_string();
            format!("Sol das {} às {}", h(a), h(b))
        }
        Some(Sol::SempreDia) => "O sol não se põe hoje".into(),
        Some(Sol::SempreNoite) => "O sol não nasce hoje".into(),
        None => String::new(),
    }
}

/// Quem não tem posição usa a hora: 6h às 18h é dia.
pub fn claro(c: &Cidade, t: DateTime<Utc>) -> bool {
    match c.pos {
        Some((la, lo)) => e_dia(la, lo, t),
        None => (6..18).contains(&t.with_timezone(&c.tz).hour()),
    }
}

// ---------- comparação

/// Instante escolhido na linha do tempo: `min` minutos depois da meia-noite local de `dia`.
pub fn instante(dia: NaiveDate, min: i32) -> DateTime<Utc> {
    let zero = dia.and_hms_opt(0, 0, 0).unwrap_or_default();
    // Onde a meia-noite não existe (horário de verão), começa na primeira hora que existir.
    let t = (0..4).find_map(|h| Local.from_local_datetime(&(zero + chrono::Duration::hours(h))).earliest());
    t.map_or(zero.and_utc(), |t| t.with_timezone(&Utc)) + chrono::Duration::minutes(min as i64)
}

pub struct Celula {
    pub texto: String,
    pub dia: bool,
    /// A célula em que começa outro dia mostra a data.
    pub vira: bool,
}

/// As 24 horas da cidade ao longo do dia local.
pub fn faixa(c: &Cidade, dia: NaiveDate) -> Vec<Celula> {
    (0..24)
        .map(|h| {
            let t = instante(dia, h * 60);
            let l = t.with_timezone(&c.tz);
            Celula {
                texto: if l.minute() == 0 { l.hour().to_string() } else { format!("{}:{:02}", l.hour(), l.minute()) },
                dia: claro(c, t + chrono::Duration::minutes(30)),
                vira: l.hour() == 0,
            }
        })
        .collect()
}

// ---------- mapa

/// O mapa vai de 84° N a 60° S (sem a Antártida), 2,5 pontos por grau.
pub const MAPA_W: usize = 900;
pub const MAPA_H: usize = 360;
const NORTE: f64 = 84.0;
const ESCALA: f64 = 2.5;

/// Posição no mapa, de 0 a 1.
pub fn no_mapa(lat: f64, lon: f64) -> (f64, f64) {
    ((lon + 180.0) / 360.0, ((NORTE - lat) * ESCALA / MAPA_H as f64).clamp(0.0, 1.0))
}

/// Contornos simplificados das terras (longitude, latitude), desenhados à mão para este app.
#[rustfmt::skip]
const TERRAS: &[&[(f32, f32)]] = &[
    // América do Norte e Central
    &[(-168.,66.),(-162.,70.),(-156.,71.),(-141.,70.),(-128.,70.),(-115.,68.),(-108.,68.),(-95.,68.),(-94.,72.),(-85.,69.),(-82.,67.),(-87.,64.),(-94.,61.),(-94.,58.),(-88.,56.),(-82.,55.),(-80.,51.),(-79.,54.),(-77.,57.),(-78.,62.),(-73.,62.),(-69.,59.),(-65.,60.),(-61.,56.),(-56.,52.),(-60.,50.),(-66.,50.),(-65.,48.),(-61.,46.),(-66.,44.),(-70.,43.),(-70.,41.),(-74.,40.),(-76.,35.),(-81.,31.),(-80.,26.),(-82.,28.),(-84.,30.),(-90.,29.),(-97.,28.),(-97.,22.),(-94.,18.),(-91.,19.),(-90.,21.),(-87.,21.),(-88.,16.),(-83.,15.),(-83.,10.),(-79.,9.),(-77.,8.),(-80.,7.),(-85.,10.),(-88.,13.),(-94.,16.),(-102.,18.),(-105.,20.),(-106.,23.),(-109.,26.),(-113.,31.),(-110.,24.),(-112.,26.),(-115.,30.),(-117.,33.),(-121.,35.),(-124.,40.),(-124.,47.),(-128.,51.),(-133.,56.),(-140.,60.),(-147.,61.),(-152.,59.),(-158.,56.),(-164.,54.),(-158.,58.),(-162.,59.),(-166.,62.),(-161.,64.)],
    // Groenlândia
    &[(-73.,78.),(-60.,82.),(-35.,83.),(-20.,81.),(-20.,74.),(-25.,70.),(-32.,68.),(-40.,65.),(-43.,60.),(-49.,61.),(-53.,66.),(-54.,70.),(-60.,76.)],
    // Ártico do Canadá
    &[(-80.,73.),(-72.,71.),(-62.,66.),(-65.,62.),(-72.,64.),(-78.,65.),(-73.,68.),(-85.,70.),(-88.,73.)],
    &[(-117.,73.),(-105.,73.),(-102.,69.),(-114.,69.)],
    &[(-125.,74.),(-120.,76.),(-116.,74.),(-122.,71.)],
    &[(-90.,80.),(-70.,83.),(-62.,82.),(-76.,78.),(-88.,76.)],
    // América do Sul
    &[(-77.,8.),(-72.,12.),(-62.,10.),(-52.,5.),(-50.,0.),(-44.,-3.),(-35.,-6.),(-35.,-9.),(-39.,-13.),(-39.,-18.),(-42.,-23.),(-48.,-26.),(-49.,-29.),(-53.,-34.),(-58.,-34.),(-57.,-38.),(-62.,-39.),(-65.,-43.),(-66.,-46.),(-69.,-51.),(-68.,-55.),(-74.,-53.),(-75.,-47.),(-73.,-38.),(-71.,-30.),(-70.,-18.),(-76.,-14.),(-81.,-6.),(-80.,-2.),(-78.,2.)],
    // África
    &[(-6.,36.),(10.,37.),(11.,34.),(20.,31.),(24.,32.),(32.,31.),(35.,27.),(37.,21.),(43.,12.),(51.,12.),(47.,4.),(41.,-2.),(39.,-7.),(41.,-15.),(35.,-20.),(35.,-24.),(32.,-28.),(27.,-34.),(19.,-34.),(15.,-27.),(12.,-17.),(14.,-10.),(9.,-1.),(9.,4.),(4.,6.),(-4.,5.),(-8.,4.),(-13.,8.),(-17.,14.),(-16.,20.),(-13.,28.),(-10.,31.)],
    &[(49.,-12.),(50.,-16.),(47.,-25.),(44.,-24.),(44.,-17.)],
    // Europa e Ásia
    &[(-9.,37.),(-9.,43.),(-2.,43.),(-1.,46.),(-5.,48.),(2.,51.),(5.,53.),(8.,54.),(8.,57.),(11.,56.),(10.,54.),(14.,54.),(21.,55.),(24.,59.),(30.,60.),(23.,60.),(21.,61.),(25.,65.),(22.,66.),(17.,61.),(19.,60.),(16.,56.),(13.,56.),(11.,59.),(7.,58.),(5.,61.),(12.,66.),(19.,70.),(28.,71.),(40.,67.),(33.,66.),(38.,64.),(44.,66.),(46.,68.),(60.,69.),(68.,69.),(70.,73.),(80.,73.),(87.,75.),(104.,78.),(113.,74.),(130.,71.),(140.,73.),(160.,70.),(170.,70.),(180.,69.),(180.,65.),(178.,63.),(170.,60.),(163.,59.),(162.,56.),(157.,51.),(156.,57.),(163.,62.),(155.,59.),(142.,59.),(135.,55.),(141.,52.),(139.,47.),(133.,43.),(130.,42.),(128.,39.),(129.,36.),(126.,35.),(126.,38.),(122.,39.),(121.,41.),(118.,39.),(122.,37.),(119.,35.),(122.,31.),(119.,25.),(114.,22.),(108.,21.),(106.,19.),(109.,14.),(107.,10.),(105.,9.),(103.,11.),(100.,13.),(99.,10.),(103.,5.),(104.,1.),(101.,3.),(98.,8.),(98.,16.),(94.,16.),(91.,22.),(87.,21.),(80.,15.),(80.,11.),(77.,8.),(73.,17.),(72.,21.),(67.,25.),(57.,26.),(51.,28.),(48.,30.),(51.,25.),(56.,26.),(60.,22.),(55.,17.),(44.,13.),(39.,21.),(35.,28.),(35.,31.),(36.,36.),(30.,36.),(27.,37.),(27.,40.),(29.,41.),(36.,42.),(41.,41.),(38.,45.),(38.,47.),(34.,45.),(31.,46.),(28.,43.),(28.,41.),(24.,41.),(23.,37.),(20.,40.),(19.,42.),(13.,46.),(14.,42.),(18.,40.),(16.,38.),(12.,42.),(8.,44.),(3.,43.),(0.,40.),(-1.,37.),(-5.,36.)],
    &[(-180.,69.),(-170.,66.),(-173.,64.),(-180.,65.)],
    // Ilhas da Europa
    &[(-5.,50.),(1.,51.),(0.,53.),(-2.,56.),(-3.,58.5),(-5.,58.),(-5.,54.),(-3.,53.),(-5.,52.)],
    &[(-10.,52.),(-6.,52.),(-6.,55.),(-10.,54.)],
    &[(-24.,65.),(-22.,64.),(-14.,65.),(-16.,66.5),(-22.,66.)],
    &[(11.,79.),(20.,80.),(25.,80.),(17.,77.)],
    &[(52.,71.),(56.,71.),(68.,77.),(60.,76.)],
    &[(12.,38.),(15.,38.),(15.,37.)],
    &[(8.,41.),(9.5,41.),(9.5,39.),(8.5,39.)],
    // Japão, Sacalina, Taiwan
    &[(130.,31.),(132.,34.),(136.,34.),(140.,35.),(142.,40.),(140.,41.),(137.,37.),(131.,34.)],
    &[(140.,42.),(145.,43.),(142.,45.5)],
    &[(142.,46.),(144.,49.),(143.,54.)],
    &[(120.,22.5),(121.,22.),(122.,25.),(121.,25.)],
    // Sudeste da Ásia
    &[(120.,18.),(122.,18.),(122.,14.),(126.,8.),(125.,6.),(122.,8.),(120.,14.)],
    &[(109.,1.),(111.,3.),(117.,7.),(119.,5.),(116.,-4.),(110.,-3.)],
    &[(95.,5.),(98.,4.),(106.,-3.),(105.,-6.),(101.,-2.)],
    &[(105.,-6.),(114.,-7.),(114.,-8.5),(106.,-7.5)],
    &[(119.,0.),(125.,1.5),(121.,0.),(123.,-5.),(120.,-5.),(119.,-3.)],
    &[(131.,-1.),(138.,-2.),(146.,-6.),(150.,-10.),(143.,-9.),(138.,-8.),(133.,-4.)],
    &[(80.,9.),(82.,7.),(80.,6.)],
    // Oceania
    &[(114.,-22.),(122.,-18.),(129.,-15.),(136.,-12.),(136.,-15.),(140.,-17.),(142.,-11.),(146.,-19.),(153.,-26.),(150.,-37.),(144.,-38.),(138.,-35.),(131.,-31.),(124.,-33.),(115.,-34.),(114.,-27.)],
    &[(145.,-41.),(148.,-41.),(147.,-43.5)],
    &[(173.,-35.),(178.,-38.),(175.,-41.5),(174.,-39.)],
    &[(173.,-41.),(174.,-42.),(170.,-46.),(167.,-46.),(170.,-43.)],
    // Caribe
    &[(-85.,22.),(-80.,23.),(-74.,20.),(-78.,20.)],
    &[(-74.,20.),(-69.,19.),(-72.,18.)],
];

/// Mares por dentro da terra: Cáspio e Aral.
const LAGOS: &[&[(f32, f32)]] = &[&[(47., 45.), (53., 46.), (53., 41.), (54., 37.), (50., 37.), (49., 41.)], &[(-88., 47.), (-84., 46.), (-80., 43.), (-83., 42.), (-87., 42.)]];

/// Quanto de cada ponto é terra (0 a 255), com 3 linhas por ponto para suavizar a borda.
pub fn terra() -> Vec<u8> {
    const N: usize = 3;
    let mut soma = vec![0u16; MAPA_W * MAPA_H];
    for y in 0..MAPA_H * N {
        let lat = NORTE as f32 - (y as f32 + 0.5) / (N as f32 * ESCALA as f32);
        let mut linha = vec![0i8; MAPA_W * N];
        for (polis, v) in [(TERRAS, 1i8), (LAGOS, 0)] {
            for p in polis {
                let mut xs: Vec<f32> = (0..p.len())
                    .filter_map(|i| {
                        let (a, b) = (p[i], p[(i + 1) % p.len()]);
                        ((a.1 > lat) != (b.1 > lat)).then(|| a.0 + (lat - a.1) / (b.1 - a.1) * (b.0 - a.0))
                    })
                    .collect();
                xs.sort_by(f32::total_cmp);
                for par in xs.chunks_exact(2) {
                    let px = |lon: f32| (((lon + 180.0) * ESCALA as f32 * N as f32) as usize).min(MAPA_W * N);
                    linha[px(par[0])..px(par[1])].fill(v);
                }
            }
        }
        for (x, v) in linha.iter().enumerate() {
            soma[y / N * MAPA_W + x / N] += *v as u16;
        }
    }
    soma.into_iter().map(|s| (s as usize * 255 / (N * N)) as u8).collect()
}

/// Pinta o mapa: mar, terra e a sombra da noite, com o crepúsculo suave.
pub fn pintar(terra: &[u8], t: DateTime<Utc>, mar: [u8; 3], cor_terra: [u8; 3], noite: [u8; 3], forca: f32) -> Vec<u8> {
    let (dec, eq) = sol(t);
    let d = dec.to_radians();
    let min = t.num_seconds_from_midnight() as f64 / 60.0 + eq;
    let cosh: Vec<f64> = (0..MAPA_W).map(|x| ((min + 4.0 * ((x as f64 + 0.5) / ESCALA - 180.0)) / 4.0 - 180.0).to_radians().cos()).collect();
    let mut px = Vec::with_capacity(MAPA_W * MAPA_H * 4);
    let mix = |a: u8, b: u8, k: f32| (a as f32 + (b as f32 - a as f32) * k) as u8;
    for y in 0..MAPA_H {
        let la = (NORTE - (y as f64 + 0.5) / ESCALA).to_radians();
        let (a, b) = (la.sin() * d.sin(), la.cos() * d.cos());
        for x in 0..MAPA_W {
            let alt = (a + b * cosh[x]) as f32;
            // Do horizonte até 12° abaixo dele.
            let k = ((-0.0145 - alt) / 0.193).clamp(0.0, 1.0) * forca;
            let l = terra[y * MAPA_W + x] as f32 / 255.0;
            for i in 0..3 {
                px.push(mix(mix(mar[i], cor_terra[i], l), noite[i], k));
            }
            px.push(255);
        }
    }
    px
}

pub fn data_curta(d: NaiveDate) -> String {
    const DIAS: [&str; 7] = ["dom", "seg", "ter", "qua", "qui", "sex", "sáb"];
    format!("{}, {}", DIAS[d.weekday().num_days_from_sunday() as usize], d.format("%d/%m/%Y"))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn utc(s: &str) -> DateTime<Utc> {
        s.parse::<chrono::NaiveDateTime>().unwrap().and_utc()
    }

    #[test]
    fn cidades_valem() {
        for c in CIDADES {
            assert!(cidade(c.0).is_some(), "{}", c.0);
            assert_eq!(CIDADES.iter().filter(|o| o.0 == c.0).count(), 1, "{}", c.0);
            assert!(c.2.abs() < 90.0 && c.3.abs() <= 180.0);
        }
        assert!(CIDADES.len() >= 150);
        // Os nomes que as versões anteriores gravavam.
        for n in ["Amsterdã, Holanda", "Belém, Brasil", "Hong Kong, China", "Madri, Espanha", "Nova Délhi, Índia", "Singapura", "São Paulo, Brasil", "Vancouver, Canadá", "Cidade do México, México", "Fernando de Noronha, Brasil", "Rio Branco, Brasil"] {
            assert!(cidade(n).is_some(), "{n}");
        }
        assert!(cidade("Lugar Nenhum").is_none());
    }

    #[test]
    fn busca() {
        assert_eq!(buscar("sao paulo")[0].nome, "São Paulo, Brasil");
        assert_eq!(buscar("tóq")[0].nome, "Tóquio, Japão");
        assert_eq!(buscar("ma")[0].nome, "Macapá, Brasil");
        assert!(buscar("ushuaia")[0].pos.is_none());
        assert_eq!(cidade(&buscar("ushuaia")[0].id).unwrap().nome, "Ushuaia (America/Argentina)");
        assert_eq!(buscar("").len(), CIDADES.len());
        assert!(buscar("zzzz").is_empty());
    }

    #[test]
    fn sol_confere() {
        // Valores conhecidos de tabelas públicas, com folga de 3 min.
        let perto = |id: &str, d: &str, nasce: &str, poe: &str| {
            let c = cidade(id).unwrap();
            let (la, lo) = c.pos.unwrap();
            let Some(Sol::Dia(a, b)) = nascer_por(la, lo, c.tz, d.parse().unwrap()) else { panic!("{id}") };
            for (t, e) in [(a, nasce), (b, poe)] {
                let l = t.with_timezone(&c.tz);
                assert_eq!(l.date_naive(), d.parse().unwrap(), "{id}");
                let (h, m) = e.split_once(':').unwrap();
                let alvo = h.parse::<i32>().unwrap() * 60 + m.parse::<i32>().unwrap();
                assert!((l.hour() as i32 * 60 + l.minute() as i32 - alvo).abs() <= 3, "{id}: {l} e {e}");
            }
        };
        perto("Londres, Reino Unido", "2026-06-21", "4:43", "21:21");
        perto("Londres, Reino Unido", "2026-12-21", "8:04", "15:53");
        perto("São Paulo, Brasil", "2026-12-21", "5:17", "18:52");
        perto("Nova York, EUA", "2026-03-20", "6:59", "19:09");
        perto("Sydney, Austrália", "2026-12-21", "5:41", "20:05");
        // Sol da meia-noite e noite polar em Tromsø.
        let tz: Tz = "Europe/Oslo".parse().unwrap();
        assert_eq!(nascer_por(69.65, 18.96, tz, "2026-06-21".parse().unwrap()), Some(Sol::SempreDia));
        assert_eq!(nascer_por(69.65, 18.96, tz, "2026-12-21".parse().unwrap()), Some(Sol::SempreNoite));
    }

    #[test]
    fn dia_e_noite() {
        let t = utc("2026-12-23T15:00:00");
        let c = |n: &str| cidade(n).unwrap();
        assert!(claro(&c("São Paulo, Brasil"), t));
        assert!(!claro(&c("Tóquio, Japão"), t));
        assert!(claro(&c("Nova York, EUA"), t));
        assert!(!claro(&c("Sydney, Austrália"), t));
        let s = sol(utc("2026-06-21T12:00:00"));
        assert!((s.0 - 23.43).abs() < 0.02, "{s:?}");
        let s = sol(utc("2026-11-03T12:00:00"));
        assert!((s.1 - 16.4).abs() < 0.2, "{s:?}");
    }

    #[test]
    fn mapa() {
        let t = terra();
        let em = |lat: f64, lon: f64| {
            let (x, y) = no_mapa(lat, lon);
            t[(y * MAPA_H as f64) as usize * MAPA_W + (x * MAPA_W as f64) as usize]
        };
        for (la, lo) in [(-10., -55.), (40., -100.), (20., 10.), (60., 100.), (-25., 135.), (72., -40.), (-19., 47.)] {
            assert_eq!(em(la, lo), 255, "{la} {lo}");
        }
        for (la, lo) in [(0., -30.), (30., -40.), (0., -150.), (-30., 80.), (38., 18.), (42., 51.)] {
            assert_eq!(em(la, lo), 0, "{la} {lo}");
        }
        let px = pintar(&t, utc("2026-12-23T12:00:00"), [200; 3], [200; 3], [0; 3], 1.0);
        let cor = |lat, lon| {
            let (x, y) = no_mapa(lat, lon);
            px[((y * MAPA_H as f64) as usize * MAPA_W + (x * MAPA_W as f64) as usize) * 4]
        };
        assert_eq!((cor(0.0, 0.0), cor(0.0, 179.0)), (200, 0));
    }

    #[test]
    fn diferencas_e_faixa() {
        assert_eq!(diferenca(0), "Mesmo horário que você");
        assert_eq!(diferenca(-90), "1 h 30 min atrás");
        assert_eq!(diferenca(720), "12 h à frente");
        let c = cidade("Catmandu, Nepal").unwrap();
        let f = faixa(&c, "2026-12-23".parse().unwrap());
        assert_eq!(f.len(), 24);
        assert!(f.iter().any(|x| x.dia) && f.iter().any(|x| !x.dia));
        assert_eq!(f.iter().filter(|x| x.vira).count(), 1);
    }
}
