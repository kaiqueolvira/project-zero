//! Da previsão para o que a tela mostra (sem interface: é o que os testes conferem).

use crate::api::{Ar, Previsao, em};
use crate::ceu::{self, Unidades, decimal};
use chrono::{Datelike, NaiveDate, NaiveDateTime, Timelike};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct HoraV {
    pub hora: String,
    pub desenho: i32,
    pub tempo: String,
    pub temp: String,
    pub chuva: String,
    pub vento: String,
    /// Altura do ponto no gráfico: 0 embaixo, 1 em cima.
    pub alt: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct DiaV {
    pub nome: String,
    pub data: String,
    pub desenho: i32,
    pub tempo: String,
    pub max: String,
    pub min: String,
    pub chuva: String,
    /// Onde a barra do dia começa e termina dentro da faixa dos 10 dias (0 a 1).
    pub ini: f32,
    pub fim: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CartaoV {
    pub qual: i32,
    pub titulo: String,
    pub valor: String,
    pub nota: String,
    /// 0 a 1; negativo = sem barra.
    pub barra: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Resumo {
    pub temp: String,
    pub sensacao: String,
    pub desenho: i32,
    pub tempo: String,
    pub maxmin: String,
    pub aviso: String,
}

pub fn dia_hora(s: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").ok()
}

/// Agora no relógio da cidade.
pub fn agora_la(p: &Previsao, utc: i64) -> NaiveDateTime {
    let s = utc.saturating_add(p.utc_offset_seconds.clamp(-50_400, 50_400) as i64);
    chrono::DateTime::from_timestamp(s, 0).unwrap_or_default().naive_utc()
}

const SEMANA: [&str; 7] = ["Segunda", "Terça", "Quarta", "Quinta", "Sexta", "Sábado", "Domingo"];

fn nome_dia(d: NaiveDate, hoje: NaiveDate) -> &'static str {
    match (d - hoje).num_days() {
        0 => "Hoje",
        1 => "Amanhã",
        _ => SEMANA[d.weekday().num_days_from_monday() as usize],
    }
}

fn pct(v: Option<f64>) -> String {
    v.map_or(String::new(), |v| format!("{:.0}%", v.clamp(0.0, 100.0)))
}

/// Posição da hora atual na lista de horas (a última que já começou).
fn hora_atual(p: &Previsao, la: NaiveDateTime) -> usize {
    p.hourly.time.iter().take_while(|t| dia_hora(t).is_some_and(|t| t <= la)).count().saturating_sub(1)
}

/// Posição do dia de hoje (a previsão guardada pode ter começado antes).
pub fn hoje(p: &Previsao, la: NaiveDateTime) -> usize {
    let d = la.date();
    p.daily.time.iter().position(|t| NaiveDate::parse_from_str(t, "%Y-%m-%d").is_ok_and(|t| t >= d)).unwrap_or(0)
}

/// As próximas 24 horas, ou as horas de um dia (contado a partir de hoje).
pub fn horas(p: &Previsao, u: Unidades, la: NaiveDateTime, dia: usize) -> Vec<HoraV> {
    let h = &p.hourly;
    let posicoes: Vec<usize> = if dia == 0 {
        let i = hora_atual(p, la);
        (i..h.time.len().min(i + 25)).collect()
    } else {
        let Some(d) = p.daily.time.get(hoje(p, la) + dia) else { return vec![] };
        (0..h.time.len()).filter(|i| h.time[*i].starts_with(d.as_str())).collect()
    };
    let temps: Vec<f64> = posicoes.iter().filter_map(|i| em(&h.temperature_2m, *i)).collect();
    let (min, max) = temps.iter().fold((f64::MAX, f64::MIN), |(a, b), t| (a.min(*t), b.max(*t)));
    posicoes
        .iter()
        .enumerate()
        .map(|(n, &i)| {
            let t = em(&h.temperature_2m, i);
            let quando = dia_hora(&h.time[i]);
            let (desenho, tempo) = ceu::tempo(em(&h.weather_code, i), em(&h.is_day, i) != Some(0.0));
            HoraV {
                hora: match quando {
                    _ if n == 0 && dia == 0 => "Agora".into(),
                    Some(q) if q.hour() == 0 && dia == 0 => SEMANA[q.weekday().num_days_from_monday() as usize].chars().take(3).collect(),
                    Some(q) => format!("{:02}h", q.hour()),
                    None => String::new(),
                },
                desenho,
                tempo: tempo.into(),
                temp: u.temp(t),
                chuva: pct(em(&h.precipitation_probability, i)),
                vento: u.vento(em(&h.wind_speed_10m, i)),
                alt: t.map_or(0.5, |t| if max - min < 0.5 { 0.5 } else { ((t - min) / (max - min)) as f32 }),
            }
        })
        .collect()
}

pub fn dias(p: &Previsao, u: Unidades, la: NaiveDateTime) -> Vec<DiaV> {
    let d = &p.daily;
    let ini = hoje(p, la);
    let faixa = ini..d.time.len();
    let (mut a, mut b) = (f64::MAX, f64::MIN);
    for i in faixa.clone() {
        a = em(&d.temperature_2m_min, i).map_or(a, |t| a.min(t));
        b = em(&d.temperature_2m_max, i).map_or(b, |t| b.max(t));
    }
    let pos = |t: Option<f64>, falta: f32| t.map_or(falta, |t| if b - a < 0.5 { falta } else { ((t - a) / (b - a)) as f32 });
    faixa
        .filter_map(|i| {
            let data = NaiveDate::parse_from_str(&d.time[i], "%Y-%m-%d").ok()?;
            let (desenho, tempo) = ceu::tempo(em(&d.weather_code, i), true);
            let (min, max) = (em(&d.temperature_2m_min, i), em(&d.temperature_2m_max, i));
            Some(DiaV {
                nome: nome_dia(data, la.date()).into(),
                data: format!("{:02}/{:02}", data.day(), data.month()),
                desenho,
                tempo: tempo.into(),
                max: u.temp(max),
                min: u.temp(min),
                chuva: pct(em(&d.precipitation_probability_max, i)),
                ini: pos(min, 0.0),
                fim: pos(max, 1.0),
            })
        })
        .collect()
}

pub fn resumo(p: &Previsao, u: Unidades, la: NaiveDateTime) -> Resumo {
    let i = hoje(p, la);
    // Previsão guardada há mais de uma hora: vale a hora prevista, não o "agora" antigo.
    let velho = dia_hora(&p.current.time).is_none_or(|t| (la - t).num_minutes().abs() > 75);
    let h = hora_atual(p, la);
    let c = &p.current;
    let ou = |agora: Option<f64>, v: &[Option<f64>]| if velho { em(v, h).or(agora) } else { agora };
    let dia = ou(c.is_day, &p.hourly.is_day) != Some(0.0);
    let (desenho, tempo) = ceu::tempo(ou(c.weather_code, &p.hourly.weather_code), dia);
    // Primeira hora, nas próximas 12, em que a chuva é provável.
    let chove_agora = matches!(desenho, 6 | 7 | 9);
    let vem = (h + 1..h + 13).find(|j| em(&p.hourly.precipitation_probability, *j).is_some_and(|v| v >= 60.0));
    let aviso = match vem {
        Some(j) if !chove_agora => p.hourly.time.get(j).and_then(|t| dia_hora(t)).map_or(String::new(), |t| format!("Chuva provável por volta das {}h", t.hour())),
        _ => String::new(),
    };
    Resumo {
        temp: u.temp(ou(c.temperature_2m, &p.hourly.temperature_2m)),
        sensacao: u.temp(ou(c.apparent_temperature, &p.hourly.apparent_temperature)),
        desenho,
        tempo: tempo.into(),
        maxmin: format!("Máx. {}  Mín. {}", u.temp(em(&p.daily.temperature_2m_max, i)), u.temp(em(&p.daily.temperature_2m_min, i))),
        aviso,
    }
}

fn hhmm(s: Option<&Option<String>>) -> Option<NaiveDateTime> {
    s.and_then(|s| s.as_deref()).and_then(dia_hora)
}

pub fn cartoes(p: &Previsao, ar: Option<&Ar>, u: Unidades, la: NaiveDateTime, utc: i64) -> Vec<CartaoV> {
    let (i, h, c) = (hoje(p, la), hora_atual(p, la), &p.current);
    let mut v = Vec::new();
    let mut poe = |qual: i32, titulo: &str, valor: String, nota: String, barra: Option<f64>| {
        v.push(CartaoV { qual, titulo: titulo.into(), valor, nota, barra: barra.map_or(-1.0, |b| b.clamp(0.0, 1.0) as f32) });
    };
    if let Some(k) = c.wind_speed_10m {
        let de = ceu::rumo(c.wind_direction_10m);
        let raj = c.wind_gusts_10m.map_or(String::new(), |r| format!("\nRajadas de {}", u.vento(Some(r))));
        poe(0, "Vento", u.vento(Some(k)), format!("{}{}{raj}", ceu::forca_vento(k), if de.is_empty() { String::new() } else { format!(", de {de}") }), None);
    }
    if let Some(r) = c.relative_humidity_2m {
        poe(1, "Umidade", format!("{r:.0}%"), format!("Ponto de orvalho {}", u.temp(em(&p.hourly.dew_point_2m, h))), Some(r / 100.0));
    }
    if let Some(mm) = em(&p.daily.precipitation_sum, i) {
        let prob = em(&p.daily.precipitation_probability_max, i);
        poe(2, "Chuva hoje", format!("{} mm", decimal(mm)), prob.map_or(String::new(), |v| format!("Chance de {v:.0}%")), prob.map(|v| v / 100.0));
    }
    if let Some(x) = em(&p.hourly.uv_index, h) {
        poe(3, "Índice UV", format!("{x:.0}"), format!("{}\nMáximo de hoje: {:.0}", ceu::uv(x), em(&p.daily.uv_index_max, i).unwrap_or(x)), Some(x / 11.0));
    }
    if let (Some(a), Some(b)) = (hhmm(p.daily.sunrise.get(i)), hhmm(p.daily.sunset.get(i))) {
        let dura = (b - a).num_minutes().max(1);
        poe(4, "Sol", format!("{} – {}", a.format("%H:%M"), b.format("%H:%M")), format!("{} h {:02} min de luz", dura / 60, dura % 60), Some((la - a).num_minutes() as f64 / dura as f64));
    }
    if let Some(hpa) = c.pressure_msl {
        let antes = em(&p.hourly.temperature_2m, h).map(|_| if hpa >= 1013.0 { "Alta" } else { "Baixa" }).unwrap_or_default();
        poe(5, "Pressão", format!("{hpa:.0} hPa"), antes.into(), None);
    }
    if let Some(m) = em(&p.hourly.visibility, h) {
        poe(6, "Visibilidade", if m >= 10_000.0 { format!("{:.0} km", m / 1000.0) } else { format!("{} km", decimal(m / 1000.0)) }, ceu::visibilidade(m).into(), None);
    }
    if let Some(n) = c.cloud_cover {
        poe(7, "Nuvens", format!("{n:.0}%"), String::new(), Some(n / 100.0));
    }
    if let Some((a, x)) = ar.and_then(|a| Some((a, a.european_aqi?))) {
        let n = a.pm2_5.map_or(String::new(), |p| format!("PM2,5: {} µg/m³", decimal(p)));
        poe(8, "Qualidade do ar", ceu::ar(x).into(), n, Some(x / 100.0));
    }
    let (f, nome) = ceu::lua(utc);
    poe(9, "Lua", nome.into(), format!("{:.0}% iluminada", (1.0 - (f * std::f64::consts::TAU).cos()) * 50.0), None);
    v
}

/// "há 5 min", "às 14:20", "em 20/12".
pub fn idade(quando: i64, utc: i64, hora: String, data: String) -> String {
    match (utc - quando) / 60 {
        m if m < 1 => "atualizado agora".into(),
        m if m < 60 => format!("atualizado há {m} min"),
        m if m < 60 * 20 => format!("atualizado às {hora}"),
        _ => format!("dados de {data}"),
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Previsão inventada: 10 dias a partir de 24/12/2026, com uma pancada às 18h de hoje.
    pub fn exemplo() -> String {
        let dia = |d: usize| format!("2026-12-{:02}", 24 + d);
        let (mut time, mut temp, mut prob, mut cod, mut isd) = (vec![], vec![], vec![], vec![], vec![]);
        for d in 0..8 {
            for h in 0..24 {
                time.push(format!("{}T{h:02}:00", dia(d)));
                temp.push(20.0 + 8.0 * (((h as f64) - 9.0) / 24.0 * std::f64::consts::TAU).sin() + d as f64 * 0.3);
                prob.push(if h == 18 { 80 } else { 5 });
                cod.push(if h == 18 { 81 } else { 1 });
                isd.push(i32::from((6..19).contains(&h)));
            }
        }
        let n = 8;
        serde_json::json!({
            "utc_offset_seconds": -10800,
            "current": {"time": "2026-12-24T12:15", "temperature_2m": 25.6, "relative_humidity_2m": 61, "apparent_temperature": 27.2, "is_day": 1,
                "weather_code": 1, "cloud_cover": 30, "pressure_msl": 1015.2, "wind_speed_10m": 14.4, "wind_direction_10m": 130, "wind_gusts_10m": 31.0},
            "hourly": {"time": time, "temperature_2m": temp, "apparent_temperature": temp, "precipitation_probability": prob, "weather_code": cod, "is_day": isd,
                "uv_index": vec![6.4; 192], "visibility": vec![24000.0; 192], "dew_point_2m": vec![15.0; 192], "wind_speed_10m": vec![12.0; 192]},
            "daily": {"time": (0..n).map(dia).collect::<Vec<_>>(), "weather_code": vec![81; n], "temperature_2m_max": (0..n).map(|d| 28.0 + d as f64).collect::<Vec<_>>(),
                "temperature_2m_min": (0..n).map(|d| 12.0 + d as f64).collect::<Vec<_>>(), "sunrise": (0..n).map(|d| format!("{}T05:17", dia(d))).collect::<Vec<_>>(),
                "sunset": (0..n).map(|d| format!("{}T18:51", dia(d))).collect::<Vec<_>>(), "uv_index_max": vec![11.2; n], "precipitation_sum": vec![4.6; n], "precipitation_probability_max": vec![80; n]}
        })
        .to_string()
    }

    // 24/12/2026 12h20 em São Paulo.
    pub const UTC: i64 = 1_798_125_600;

    #[test]
    fn agora_e_proximas_horas() {
        let p = Previsao::ler(&exemplo()).unwrap();
        let la = agora_la(&p, UTC);
        assert_eq!(la.format("%d/%m %H:%M").to_string(), "24/12 12:20");
        let r = resumo(&p, Unidades::default(), la);
        assert_eq!((r.temp.as_str(), r.sensacao.as_str(), r.desenho, r.maxmin.as_str()), ("26°", "27°", 2, "Máx. 28°  Mín. 12°"));
        assert_eq!(r.aviso, "Chuva provável por volta das 18h");
        let h = horas(&p, Unidades::default(), la, 0);
        assert_eq!((h.len(), h[0].hora.as_str(), h[1].hora.as_str(), h[12].hora.as_str(), h[6].chuva.as_str()), (25, "Agora", "13h", "Sex", "80%"));
        assert!(h.iter().all(|x| (0.0..=1.0).contains(&x.alt)) && h.iter().any(|x| x.alt == 1.0) && h.iter().any(|x| x.alt == 0.0));
        let h = horas(&p, Unidades::default(), la, 2);
        assert_eq!((h.len(), h[0].hora.as_str()), (24, "00h"));
        assert!(horas(&p, Unidades::default(), la, 9).is_empty());
    }

    #[test]
    fn dez_dias() {
        let p = Previsao::ler(&exemplo()).unwrap();
        let d = dias(&p, Unidades { fahrenheit: true, ..Default::default() }, agora_la(&p, UTC));
        assert_eq!((d[0].nome.as_str(), d[1].nome.as_str(), d[2].nome.as_str(), d[2].data.as_str()), ("Hoje", "Amanhã", "Sábado", "26/12"));
        assert_eq!((d[0].ini, d.last().unwrap().fim, d[0].max.as_str()), (0.0, 1.0, "82°"));
        assert!(d.iter().all(|d| d.ini < d.fim));
    }

    #[test]
    fn previsao_guardada_ontem() {
        let p = Previsao::ler(&exemplo()).unwrap();
        // Um dia e meio depois, sem internet: usa a hora prevista e começa pelo dia certo.
        let la = agora_la(&p, UTC + 129_600);
        assert_eq!(dias(&p, Unidades::default(), la)[0].data, "26/12");
        assert_eq!(horas(&p, Unidades::default(), la, 0)[0].hora, "Agora");
        assert_ne!(resumo(&p, Unidades::default(), la).temp, "26°");
        // Muito depois do fim: nada quebra.
        let la = agora_la(&p, UTC + 86400 * 90);
        let _ = (dias(&p, Unidades::default(), la), horas(&p, Unidades::default(), la, 0), resumo(&p, Unidades::default(), la));
    }

    #[test]
    fn cartoes_completos_e_vazios() {
        let p = Previsao::ler(&exemplo()).unwrap();
        let la = agora_la(&p, UTC);
        let ar = Ar { european_aqi: Some(33.0), pm2_5: Some(8.25), ..Default::default() };
        let v = cartoes(&p, Some(&ar), Unidades::default(), la, UTC);
        assert_eq!(v.len(), 10);
        assert_eq!((v[0].valor.as_str(), v[0].nota.as_str()), ("14 km/h", "Fraco, de sudeste\nRajadas de 31 km/h"));
        assert_eq!(v[4].valor, "05:17 – 18:51");
        assert!((v[4].barra - 0.52).abs() < 0.02, "{}", v[4].barra);
        let vazio = Previsao::ler(r#"{"current":{"temperature_2m":1},"hourly":{"time":["x"]},"daily":{"time":["y"]}}"#).unwrap();
        let la = agora_la(&vazio, UTC);
        assert_eq!(cartoes(&vazio, None, Unidades::default(), la, UTC).len(), 1);
        assert!(dias(&vazio, Unidades::default(), la).is_empty());
    }

    #[test]
    fn idade_dos_dados() {
        let f = |s| idade(0, s, "14:20".into(), "20/12".into());
        assert_eq!((f(30), f(300), f(7200), f(200_000)), ("atualizado agora".into(), "atualizado há 5 min".into(), "atualizado às 14:20".into(), "dados de 20/12".into()));
    }
}
