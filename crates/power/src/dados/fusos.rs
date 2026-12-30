//! Fuso da pessoa: datas "no horário de cada um" ficam em UTC no banco (com Z) e voltam no fuso escolhido.
use super::banco::iso;
use crate::bi::tabela::{date, ler_data, serial};
use anyhow::{bail, Result};
use chrono::{LocalResult, NaiveDateTime, TimeZone, Utc};
use std::sync::RwLock;

const IANA: &[(i64, &str)] = &[(0, "Etc/GMT+12"), (2, "Pacific/Honolulu"), (3, "America/Anchorage"), (4, "America/Los_Angeles"), (10, "America/Denver"), (20, "America/Chicago"), (29, "America/Mexico_City"), (35, "America/New_York"), (45, "America/Bogota"), (50, "America/Halifax"), (55, "America/Manaus"), (56, "America/Santiago"), (58, "America/Cuiaba"), (60, "America/St_Johns"), (65, "America/Sao_Paulo"), (69, "America/Argentina/Buenos_Aires"), (70, "America/Fortaleza"), (74, "America/Montevideo"), (75, "Etc/GMT+2"), (80, "Atlantic/Azores"), (83, "Atlantic/Cape_Verde"), (85, "Europe/London"), (92, "Etc/UTC"), (95, "Europe/Prague"), (105, "Europe/Paris"), (110, "Europe/Berlin"), (113, "Africa/Lagos"), (120, "Africa/Cairo"), (130, "Europe/Athens"), (135, "Asia/Jerusalem"), (140, "Africa/Johannesburg"), (145, "Europe/Moscow"), (150, "Asia/Riyadh"), (155, "Africa/Nairobi"), (160, "Asia/Tehran"), (165, "Asia/Dubai"), (175, "Asia/Kabul"), (185, "Asia/Karachi"), (190, "Asia/Kolkata"), (193, "Asia/Kathmandu"), (195, "Asia/Dhaka"), (203, "Asia/Yangon"), (205, "Asia/Bangkok"), (210, "Asia/Shanghai"), (215, "Asia/Singapore"), (225, "Australia/Perth"), (230, "Asia/Seoul"), (235, "Asia/Tokyo"), (245, "Australia/Darwin"), (255, "Australia/Sydney"), (260, "Australia/Brisbane"), (280, "Pacific/Guadalcanal"), (285, "Pacific/Fiji"), (290, "Pacific/Auckland"), (300, "Pacific/Tongatapu")];
static MEU: RwLock<Option<chrono_tz::Tz>> = RwLock::new(None);
fn meu() -> Option<chrono_tz::Tz> { *MEU.read().unwrap_or_else(|e| e.into_inner()) }
pub fn acha(cod: i64) -> Result<chrono_tz::Tz> { match IANA.iter().find(|x| x.0 == cod).and_then(|x| x.1.parse().ok()) { Some(z) => Ok(z), None => bail!("fuso horário desconhecido: {cod}") } }
/// None usa o fuso do computador.
pub fn usa(cod: Option<i64>) { let z = cod.and_then(|c| acha(c).ok()); *MEU.write().unwrap_or_else(|e| e.into_inner()) = z; }
/// Usa outro fuso enquanto existir e devolve o da pessoa no fim, até quando dá erro.
pub struct Troca(Option<i64>);
impl Troca { pub fn para(c: Option<i64>, volta: Option<i64>) -> Troca { usa(c); Troca(volta) } }
impl Drop for Troca { fn drop(&mut self) { usa(self.0) } }
fn de_utc(u: NaiveDateTime, z: Option<chrono_tz::Tz>) -> NaiveDateTime { match z { Some(z) => z.from_utc_datetime(&u).naive_local(), None => chrono::Local.from_utc_datetime(&u).naive_local() } }
/// Horário que não existe (entrada do horário de verão) anda uma hora; o que se repete vale o primeiro.
fn a_utc(l: NaiveDateTime, z: Option<chrono_tz::Tz>) -> NaiveDateTime {
    fn f<T: TimeZone>(z: &T, l: NaiveDateTime) -> NaiveDateTime { for h in 0..=3 { match z.from_local_datetime(&(l + chrono::Duration::hours(h))) { LocalResult::Single(d) | LocalResult::Ambiguous(d, _) => return d.naive_utc(), LocalResult::None => {} } } l }
    match z { Some(z) => f(&z, l), None => f(&chrono::Local, l) }
}
pub fn agora() -> NaiveDateTime { de_utc(Utc::now().naive_utc(), meu()) }
pub fn agora_utc() -> String { Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string() }
/// Texto do banco → texto no fuso da pessoa. Sem Z, fica como está.
pub fn mostra(s: &str) -> String { match s.strip_suffix('Z').and_then(ler_data) { Some(d) => iso(serial(de_utc(date(d), meu()))), None => s.to_owned() } }
/// Texto no fuso da pessoa → UTC com Z.
pub fn guarda(s: &str) -> String { if s.ends_with('Z') { return s.to_owned() } match ler_data(s) { Some(d) => a_utc(date(d), meu()).format("%Y-%m-%dT%H:%M:%SZ").to_string(), None => s.to_owned() } }

#[cfg(test)]
mod t {
    use super::*;
    fn d(s: &str) -> NaiveDateTime { date(ler_data(s).unwrap()) }
    #[test] fn ida_e_volta() {
        for (c, z) in IANA { assert!(z.parse::<chrono_tz::Tz>().is_ok(), "{c} {z}"); }
        let ny = Some(acha(35).unwrap()); let f = |s: &str| a_utc(d(s), ny).format("%Y-%m-%dT%H:%M").to_string();
        assert_eq!(f("2026-01-15T12:00"), "2026-01-15T17:00"); assert_eq!(f("2026-07-15T12:00"), "2026-07-15T16:00");
        assert_eq!(f("2026-03-08T02:30"), "2026-03-08T07:30"); // não existe: vira 03:30
        assert_eq!(f("2026-11-01T01:30"), "2026-11-01T05:30"); // acontece duas vezes: a primeira
        assert_eq!(de_utc(d("2026-07-01T02:00"), Some(acha(65).unwrap())), d("2026-06-30T23:00"));
    }
}
