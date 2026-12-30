//! O relógio do app. Em teste pelo palco (`fluent::em_teste()`), `RELOGIO_AGORA`
//! ("2026-12-23T14:05:00") escolhe a hora e `RELOGIO_VELOCIDADE` acelera. Fora de teste,
//! as duas são ignoradas. As contas do app recebem a hora por parâmetro.

use std::sync::OnceLock;
use std::time::Instant;

use chrono::{DateTime, Local, NaiveDateTime, TimeZone};

struct Base {
    inicio: Instant,
    /// Hora no início, em ms desde 1970.
    ms: i64,
    velocidade: f64,
    falso: bool,
}

fn base() -> &'static Base {
    static B: OnceLock<Base> = OnceLock::new();
    B.get_or_init(|| {
        let mut b = Base { inicio: Instant::now(), ms: Local::now().timestamp_millis(), velocidade: 1.0, falso: false };
        if fluent::em_teste() {
            let hora = std::env::var("RELOGIO_AGORA").ok().and_then(|t| t.parse::<NaiveDateTime>().ok());
            if let Some(t) = hora.and_then(|n| Local.from_local_datetime(&n).earliest()) {
                b.ms = t.timestamp_millis();
                b.falso = true;
            }
            if let Some(v) = std::env::var("RELOGIO_VELOCIDADE").ok().and_then(|v| v.parse::<f64>().ok()) {
                b.velocidade = v.clamp(0.0, 10_000.0);
                b.falso = true;
            }
        }
        b
    })
}

/// Milissegundos que nunca voltam: acertar o relógio do Windows não mexe nas contagens.
pub fn ms() -> i64 {
    let b = base();
    b.ms + (b.inicio.elapsed().as_millis() as f64 * b.velocidade) as i64
}

/// Hora de parede.
pub fn agora() -> DateTime<Local> {
    if base().falso {
        return data(ms());
    }
    Local::now()
}

/// Diferença entre a hora de parede e `ms()`: some ao gravar, para a contagem valer na
/// próxima abertura.
pub fn desvio() -> i64 {
    agora().timestamp_millis() - ms()
}

pub fn data(ms: i64) -> DateTime<Local> {
    Local.timestamp_millis_opt(ms).single().unwrap_or_else(Local::now)
}
