//! Endereços e respostas do Open-Meteo (sem chave nem conta). Tudo que chega é conferido:
//! número ausente vira "sem dado", nunca erro.

use serde::Deserialize;
use std::time::Duration;

const MAX: usize = 2 << 20;
const PRAZO: Duration = Duration::from_secs(15);

#[derive(Clone, Debug, PartialEq, serde::Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Cidade {
    pub nome: String,
    /// Estado e país.
    pub lugar: String,
    pub lat: f64,
    pub lon: f64,
}

impl Cidade {
    pub fn ok(&self) -> bool {
        !self.nome.is_empty() && self.lat.is_finite() && self.lon.is_finite() && self.lat.abs() <= 90.0 && self.lon.abs() <= 180.0
    }

    /// Nome do arquivo guardado e jeito de saber se duas são a mesma.
    pub fn chave(&self) -> String {
        format!("{:.2}_{:.2}", self.lat, self.lon)
    }
}

/// Só letras e números passam como estão.
fn escapar(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

pub fn url_busca(q: &str) -> String {
    format!("https://geocoding-api.open-meteo.com/v1/search?name={}&count=10&language=pt&format=json", escapar(q.trim()))
}

pub fn url_previsao(c: &Cidade) -> String {
    format!(
        "https://api.open-meteo.com/v1/forecast?latitude={:.2}&longitude={:.2}\
         &current=temperature_2m,relative_humidity_2m,apparent_temperature,is_day,precipitation,weather_code,cloud_cover,pressure_msl,wind_speed_10m,wind_direction_10m,wind_gusts_10m\
         &hourly=temperature_2m,apparent_temperature,relative_humidity_2m,dew_point_2m,precipitation_probability,precipitation,weather_code,wind_speed_10m,wind_direction_10m,uv_index,visibility,is_day\
         &daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset,uv_index_max,precipitation_sum,precipitation_probability_max,wind_speed_10m_max,wind_direction_10m_dominant\
         &timezone=auto&forecast_days=10",
        c.lat, c.lon
    )
}

pub fn url_ar(c: &Cidade) -> String {
    format!("https://air-quality-api.open-meteo.com/v1/air-quality?latitude={:.2}&longitude={:.2}&current=european_aqi,pm2_5,pm10,ozone&timezone=auto", c.lat, c.lon)
}

fn texto(url: &str) -> Result<String, String> {
    let r = rede::baixar(url, "application/json", MAX, PRAZO, None).map_err(|e| e.to_string())?;
    String::from_utf8(r.corpo).map_err(|_| "O serviço de clima mandou uma resposta que não dá para ler.".into())
}

pub fn buscar(q: &str) -> Result<Vec<Cidade>, String> {
    ler_busca(&texto(&url_busca(q))?)
}

/// Previsão e ar, como vieram (é o que se guarda para ver sem internet). O ar é opcional.
pub fn baixar(c: &Cidade) -> Result<(String, String), String> {
    let p = texto(&url_previsao(c))?;
    Previsao::ler(&p)?;
    Ok((p, texto(&url_ar(c)).unwrap_or_default()))
}

fn limpo(s: Option<String>) -> String {
    s.unwrap_or_default().chars().filter(|c| !c.is_control()).take(80).collect::<String>().trim().to_string()
}

pub fn ler_busca(t: &str) -> Result<Vec<Cidade>, String> {
    #[derive(Deserialize)]
    struct R {
        #[serde(default)]
        results: Vec<U>,
    }
    #[derive(Deserialize)]
    struct U {
        name: Option<String>,
        admin1: Option<String>,
        country: Option<String>,
        latitude: Option<f64>,
        longitude: Option<f64>,
    }
    let r: R = serde_json::from_str(t).map_err(|_| "O serviço de cidades mandou uma resposta que não dá para ler.")?;
    let v = r.results.into_iter().take(10).filter_map(|u| {
        let lugar = [limpo(u.admin1), limpo(u.country)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
        Some(Cidade { nome: limpo(u.name), lugar, lat: u.latitude?, lon: u.longitude? }).filter(Cidade::ok)
    });
    Ok(v.collect())
}

type N = Option<f64>;

#[derive(Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct Agora {
    pub time: String,
    pub temperature_2m: N,
    pub relative_humidity_2m: N,
    pub apparent_temperature: N,
    pub is_day: N,
    pub precipitation: N,
    pub weather_code: N,
    pub cloud_cover: N,
    pub pressure_msl: N,
    pub wind_speed_10m: N,
    pub wind_direction_10m: N,
    pub wind_gusts_10m: N,
}

#[derive(Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct Horas {
    pub time: Vec<String>,
    pub temperature_2m: Vec<N>,
    pub apparent_temperature: Vec<N>,
    pub relative_humidity_2m: Vec<N>,
    pub dew_point_2m: Vec<N>,
    pub precipitation_probability: Vec<N>,
    pub precipitation: Vec<N>,
    pub weather_code: Vec<N>,
    pub wind_speed_10m: Vec<N>,
    pub wind_direction_10m: Vec<N>,
    pub uv_index: Vec<N>,
    pub visibility: Vec<N>,
    pub is_day: Vec<N>,
}

#[derive(Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct Dias {
    pub time: Vec<String>,
    pub weather_code: Vec<N>,
    pub temperature_2m_max: Vec<N>,
    pub temperature_2m_min: Vec<N>,
    pub sunrise: Vec<Option<String>>,
    pub sunset: Vec<Option<String>>,
    pub uv_index_max: Vec<N>,
    pub precipitation_sum: Vec<N>,
    pub precipitation_probability_max: Vec<N>,
    pub wind_speed_10m_max: Vec<N>,
    pub wind_direction_10m_dominant: Vec<N>,
}

#[derive(Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct Previsao {
    /// Diferença do fuso da cidade para o UTC, em segundos.
    pub utc_offset_seconds: i32,
    pub current: Agora,
    pub hourly: Horas,
    pub daily: Dias,
}

impl Previsao {
    pub fn ler(t: &str) -> Result<Previsao, String> {
        let p: Previsao = serde_json::from_str(t).map_err(|_| "O serviço de clima mandou uma resposta que não dá para ler.")?;
        if p.current.temperature_2m.is_none() || p.daily.time.is_empty() || p.hourly.time.is_empty() {
            return Err("O serviço de clima respondeu sem os dados da previsão.".into());
        }
        if p.hourly.time.len() > 400 || p.daily.time.len() > 20 {
            return Err("O serviço de clima mandou dados demais.".into());
        }
        Ok(p)
    }
}

#[derive(Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(default)]
pub struct Ar {
    pub european_aqi: N,
    pub pm2_5: N,
    pub pm10: N,
    pub ozone: N,
}

pub fn ler_ar(t: &str) -> Option<Ar> {
    #[derive(Deserialize)]
    struct R {
        current: Ar,
    }
    serde_json::from_str::<R>(t).ok().map(|r| r.current).filter(|a| a.european_aqi.is_some())
}

/// Valor da posição `i`, se existir.
pub fn em(v: &[N], i: usize) -> N {
    v.get(i).copied().flatten().filter(|x| x.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enderecos() {
        let u = url_busca(" São João & cia ");
        assert!(u.contains("name=S%C3%A3o%20Jo%C3%A3o%20%26%20cia&count"), "{u}");
        let c = Cidade { nome: "X".into(), lat: -23.5475, lon: -46.63611, ..Default::default() };
        for u in [u, url_previsao(&c), url_ar(&c)] {
            assert!(rede::endereco_ok(&u), "{u}");
        }
        // A posição vai arredondada: não precisa ser o ponto exato.
        assert!(url_previsao(&c).contains("latitude=-23.55&longitude=-46.64&"));
    }

    #[test]
    fn busca_estranha() {
        let t = r#"{"results":[{"name":"Curitiba","latitude":-25.4,"longitude":-49.2,"admin1":"Paraná","country":"Brasil","x":1},
            {"name":"Sem lugar"},{"name":"Fora","latitude":999,"longitude":0},{"name":"Ru\u0000im\n","latitude":1,"longitude":2}]}"#;
        let v = ler_busca(t).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!((v[0].nome.as_str(), v[0].lugar.as_str()), ("Curitiba", "Paraná, Brasil"));
        assert_eq!(v[1].nome, "Ruim");
        assert!(ler_busca(r#"{"generationtime_ms":0.5}"#).unwrap().is_empty());
        assert!(ler_busca("<html>").is_err());
    }

    #[test]
    fn previsao_com_buracos() {
        assert!(Previsao::ler("{}").is_err() && Previsao::ler("[1").is_err());
        let p = Previsao::ler(r#"{"current":{"temperature_2m":21.5},"hourly":{"time":["2026-12-24T00:00"],"temperature_2m":[null]},"daily":{"time":["2026-12-24"]}}"#).unwrap();
        assert_eq!((em(&p.hourly.temperature_2m, 0), em(&p.hourly.uv_index, 5)), (None, None));
        assert_eq!(ler_ar(""), None);
        assert_eq!(ler_ar(r#"{"current":{"european_aqi":33}}"#).unwrap().european_aqi, Some(33.0));
    }

    /// Usa a internet de verdade: só à mão, com `--ignored` e sem `APPS_TESTE`.
    #[test]
    #[ignore = "usa a internet"]
    fn open_meteo_de_verdade() {
        let v = buscar("Brasília").unwrap();
        println!("{v:?}");
        let (p, ar) = baixar(&v[0]).unwrap();
        let p = Previsao::ler(&p).unwrap();
        println!("{:?} / {:?}", p.current, ler_ar(&ar));
        assert_eq!((p.daily.time.len(), p.hourly.time.len()), (10, 240));
        assert!(ler_ar(&ar).is_some());
    }
}
