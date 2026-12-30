//! Medidas, régua, datas e cores: contas sem interface.

use chrono::{Datelike, NaiveDateTime, Timelike};

/// (nome, twips por unidade, sigla)
pub const UNIDADES: [(&str, f64, &str); 4] =
    [("Centímetros", 1440. / 2.54, "cm"), ("Polegadas", 1440., "pol"), ("Pontos", 20., "pt"), ("Paicas", 240., "pc")];

pub const PAPEIS: [(&str, i32, i32); 7] = [
    ("A4", 11906, 16838),
    ("Carta", 12240, 15840),
    ("Ofício", 12240, 20160),
    ("A3", 16838, 23811),
    ("A5", 8391, 11906),
    ("Executivo", 10440, 15120),
    ("B5", 9978, 14173),
];

pub fn unidade(i: usize) -> (&'static str, f64, &'static str) {
    UNIDADES[i.min(3)]
}

/// Aceita vírgula ou ponto; `None` se não for número.
pub fn numero(t: &str) -> Option<f64> {
    t.trim().replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite())
}
pub fn mostra(v: f64) -> String {
    let s = format!("{v:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.replace('.', ",") }
}
pub fn para_twips(t: &str, u: usize) -> Option<i32> {
    numero(t).map(|v| (v * unidade(u).1).round()).filter(|v| v.abs() <= 60_000.).map(|v| v as i32)
}
pub fn de_twips(v: i32, u: usize) -> String {
    mostra(v as f64 / unidade(u).1)
}

/// Marcas da régua em twips, a partir do começo do texto: (posição, número ou nada, altura).
/// `px`: pontos de tela por twip, para não amontoar os números.
pub fn tracos(u: usize, antes: i32, depois: i32, px: f64) -> Vec<(f64, String, f32)> {
    let (_, t, _) = unidade(u);
    // Quanto vale cada número: em pontos, de 36 em 36.
    let (base, meias) = [(1., 2), (1., 8), (36., 2), (6., 6)][u.min(3)];
    let mut passo: f64 = base;
    while passo * t * px < 26. {
        passo *= 2.;
    }
    let meias = if passo * t * px / (meias as f64) < 5. { 2 } else { meias };
    let fino = passo * t / meias as f64;
    let (a, b) = ((-antes as f64 / fino).ceil() as i64, (depois as f64 / fino).floor() as i64);
    (a..=b)
        .take(2000)
        .filter(|i| *i != 0)
        .map(|i| {
            let x = i as f64 * fino;
            if i % meias == 0 {
                (x, mostra((i / meias) as f64 * passo).trim_start_matches('-').to_string(), 0.)
            } else {
                (x, String::new(), if i % meias * 2 == 0 || meias == 2 { 7. } else { 4. })
            }
        })
        .collect()
}

const DIAS: [&str; 7] = ["segunda-feira", "terça-feira", "quarta-feira", "quinta-feira", "sexta-feira", "sábado", "domingo"];
const MESES: [&str; 12] = ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"];

pub fn datas(t: NaiveDateTime) -> Vec<String> {
    let (d, m, a) = (t.day(), t.month(), t.year());
    let mes = MESES[m as usize - 1];
    let dia = DIAS[t.weekday().num_days_from_monday() as usize];
    vec![
        format!("{d:02}/{m:02}/{a}"),
        format!("{d:02}/{m:02}/{:02}", a.rem_euclid(100)),
        format!("{d}/{m}/{a}"),
        format!("{a}-{m:02}-{d:02}"),
        format!("{d} de {mes} de {a}"),
        format!("{dia}, {d} de {mes} de {a}"),
        format!("{d}-{}-{a}", &mes[..3]),
        format!("{mes} de {a}"),
        format!("{:02}:{:02}", t.hour(), t.minute()),
        format!("{:02}:{:02}:{:02}", t.hour(), t.minute(), t.second()),
        format!("{d:02}/{m:02}/{a} {:02}:{:02}", t.hour(), t.minute()),
    ]
}

/// 5 linhas de 10: cinzas, fortes, claras, médias e escuras.
pub const CORES: [u32; 50] = [
    0x000000, 0x262626, 0x434343, 0x666666, 0x808080, 0xA6A6A6, 0xBFBFBF, 0xD9D9D9, 0xF2F2F2, 0xFFFFFF, //
    0xC00000, 0xFF0000, 0xFF9900, 0xFFFF00, 0x92D050, 0x00B050, 0x00B0F0, 0x0070C0, 0x002060, 0x7030A0, //
    0xF4CCCC, 0xFCE5CD, 0xFFF2CC, 0xE2EFDA, 0xD9EAD3, 0xD0E0E3, 0xDDEBF7, 0xCFE2F3, 0xD9D2E9, 0xEAD1DC, //
    0xE06666, 0xF6B26B, 0xFFD966, 0xA9D08E, 0x93C47D, 0x76A5AF, 0x9BC2E6, 0x6FA8DC, 0x8E7CC3, 0xC27BA0, //
    0x990000, 0xB45F06, 0xBF9000, 0x548235, 0x38761D, 0x134F5C, 0x2F75B5, 0x0B5394, 0x351C75, 0x741B47,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeros_com_virgula() {
        assert_eq!((para_twips("2,54", 0), para_twips("1", 1), para_twips(" -0,5 ", 1), para_twips("72", 2)), (Some(1440), Some(1440), Some(-720), Some(1440)));
        for t in ["", "a", "1,2,3", "inf", "99999"] {
            assert_eq!(para_twips(t, 0), None, "{t}");
        }
        assert_eq!((de_twips(1440, 0), de_twips(720, 1), de_twips(0, 0), mostra(-0.001)), ("2,54".into(), "0,5".into(), "0".into(), "0".into()));
    }

    #[test]
    fn regua_nao_amontoa() {
        for u in 0..4 {
            for z in [0.1, 0.5, 1., 5.] {
                let px = 96. / 1440. * z;
                let v = tracos(u, 1800, 10106, px);
                let n: Vec<f64> = v.iter().filter(|t| !t.1.is_empty()).map(|t| t.0 * px).collect();
                assert!(n.windows(2).all(|j| j[1] - j[0] >= 25.9), "{u} {z}");
                assert!(!v.is_empty() && v.len() < 1000);
            }
        }
        let v = tracos(0, 1440, 5000, 0.0667);
        assert!(v.iter().any(|t| t.1 == "1" && (t.0 - 566.9).abs() < 0.1) && v.iter().any(|t| t.1 == "2" && t.0 < 0.));
    }

    #[test]
    fn datas_em_portugues() {
        let t = chrono::NaiveDate::from_ymd_opt(2026, 3, 7).unwrap().and_hms_opt(9, 5, 3).unwrap();
        let v = datas(t);
        assert_eq!((v[0].as_str(), v[5].as_str(), v[6].as_str(), v[9].as_str()), ("07/03/2026", "sábado, 7 de março de 2026", "7-mar-2026", "09:05:03"));
    }
}
