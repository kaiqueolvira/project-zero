//! O que fica gravado em `dados.json`. Tudo que é novo tem valor padrão: o arquivo das
//! versões anteriores continua abrindo, e a versão anterior continua lendo o novo.

use std::path::Path;

use chrono::{DateTime, Datelike, Local, NaiveDate, TimeZone};
use serde::{Deserialize, Serialize};

use crate::foco::{Historico, Sessao, Tarefa};

/// Quanto tempo depois ainda vale tocar um temporizador que acabou com o app fechado.
pub const ATRASO_MAX: i64 = 3_600_000;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Temporizador {
    #[serde(skip)]
    pub id: u32,
    pub name: String,
    pub total_ms: u64,
    #[serde(default)]
    pub elapsed_ms: u64,
    /// Início da contagem em andamento (ms desde 1970).
    #[serde(default)]
    pub started_ms: Option<i64>,
    #[serde(default)]
    pub finished: bool,
}

impl Temporizador {
    pub fn novo(name: &str, secs: u64) -> Self {
        Temporizador { id: 0, name: name.into(), total_ms: secs * 1000, elapsed_ms: 0, started_ms: None, finished: false }
    }
    pub fn decorrido(&self, agora: i64) -> u64 {
        self.elapsed_ms.saturating_add(self.started_ms.map_or(0, |s| (agora - s).max(0) as u64))
    }
    pub fn resta(&self, agora: i64) -> u64 {
        self.total_ms.saturating_sub(self.decorrido(agora))
    }
    pub fn alternar(&mut self, agora: i64) {
        if self.started_ms.is_some() {
            self.elapsed_ms = self.decorrido(agora).min(self.total_ms);
            self.started_ms = None;
        } else {
            if self.finished || self.resta(agora) == 0 {
                self.zerar();
            }
            self.started_ms = Some(agora);
        }
    }
    pub fn zerar(&mut self) {
        (self.elapsed_ms, self.started_ms, self.finished) = (0, None, false);
    }
    /// Se acabou, para e diz há quantos ms foi.
    pub fn acabou(&mut self, agora: i64) -> Option<i64> {
        let s = self.started_ms?;
        if self.resta(agora) > 0 {
            return None;
        }
        let fim = s + self.total_ms.saturating_sub(self.elapsed_ms) as i64;
        (self.elapsed_ms, self.started_ms, self.finished) = (self.total_ms, None, true);
        Some(agora - fim)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Cronometro {
    #[serde(default)]
    pub elapsed_ms: u64,
    #[serde(default)]
    pub started_ms: Option<i64>,
    /// Tempo total no fim de cada volta.
    #[serde(default)]
    pub laps: Vec<u64>,
}

impl Cronometro {
    pub fn total(&self, agora: i64) -> u64 {
        self.elapsed_ms + self.started_ms.map_or(0, |s| (agora - s).max(0) as u64)
    }
    pub fn alternar(&mut self, agora: i64) {
        if self.started_ms.is_some() {
            self.elapsed_ms = self.total(agora);
            self.started_ms = None;
        } else {
            self.started_ms = Some(agora);
        }
    }
    /// (duração da volta, total) de cada uma.
    pub fn voltas(&self) -> Vec<(u64, u64)> {
        let mut antes = 0;
        self.laps.iter().map(|t| (t.saturating_sub(std::mem::replace(&mut antes, *t)), *t)).collect()
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Alarme {
    #[serde(skip)]
    pub id: u32,
    pub hour: u32,
    pub minute: u32,
    pub name: String,
    /// dom..sáb; nenhum marcado = toca uma vez só.
    pub days: [bool; 7],
    pub enabled: bool,
    pub sound: usize,
    /// Minutos de soneca; 0 = desligada. Os alarmes antigos tinham sempre 5.
    #[serde(default = "soneca_antiga")]
    pub soneca: u32,
    #[serde(default)]
    pub snooze_until: Option<DateTime<Local>>,
}

fn soneca_antiga() -> u32 {
    5
}

impl Alarme {
    pub fn uma_vez(&self) -> bool {
        self.days.iter().all(|d| !d)
    }

    fn bate(&self, t: DateTime<Local>) -> bool {
        use chrono::Timelike;
        self.hour == t.hour() && self.minute == t.minute() && (self.uma_vez() || self.days[t.weekday().num_days_from_sunday() as usize])
    }

    /// Próxima vez que o alarme toca.
    pub fn proximo(&self, agora: DateTime<Local>) -> Option<DateTime<Local>> {
        if self.snooze_until.is_some() {
            return self.snooze_until;
        }
        (0..8).find_map(|add| {
            let d = agora.date_naive().checked_add_days(chrono::Days::new(add))?;
            if !self.uma_vez() && !self.days[d.weekday().num_days_from_sunday() as usize] {
                return None;
            }
            Local.from_local_datetime(&d.and_hms_opt(self.hour, self.minute, 0)?).earliest().filter(|t| *t > agora)
        })
    }
}

/// Alarmes que tocam entre o último minuto visto e agora. O PC que dormiu até 10 minutos
/// ainda toca o que perdeu; depois disso, só o do minuto atual.
pub fn alarmes_devidos(alarmes: &mut [Alarme], ultimo: &mut Option<i64>, agora: DateTime<Local>) -> Vec<u32> {
    let m = agora.timestamp().div_euclid(60);
    let mut tocar = vec![];
    for a in alarmes.iter_mut().filter(|a| a.enabled) {
        if a.snooze_until.is_some_and(|s| agora >= s) {
            // Soneca de ontem (o app ficou fechado): não toca mais.
            let velha = a.snooze_until.is_some_and(|s| (agora - s).num_milliseconds() > ATRASO_MAX);
            a.snooze_until = None;
            if a.uma_vez() {
                a.enabled = false;
            }
            if !velha {
                tocar.push(a.id);
            }
        }
    }
    let de = match *ultimo {
        Some(u) if u == m => return tocar,
        Some(u) if u < m && m - u <= 10 => u + 1,
        _ => m,
    };
    *ultimo = Some(m);
    for a in alarmes.iter_mut().filter(|a| a.enabled && a.snooze_until.is_none()) {
        if (de..=m).filter_map(|k| Local.timestamp_opt(k * 60, 0).single()).any(|t| a.bate(t)) {
            if a.uma_vez() {
                a.enabled = false;
            }
            if !tocar.contains(&a.id) {
                tocar.push(a.id);
            }
        }
    }
    tocar
}

fn meta_padrao() -> u32 {
    60
}
fn total_padrao() -> i32 {
    30
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Dados {
    pub timers: Vec<Temporizador>,
    pub alarms: Vec<Alarme>,
    pub cities: Vec<String>,
    /// Tamanho do bloco de foco e do intervalo, em minutos.
    pub focus_minutes: i32,
    pub focus_break: i32,
    /// Campos das versões anteriores; viram histórico na leitura.
    #[serde(default)]
    pub focus_done_date: Option<NaiveDate>,
    #[serde(default)]
    pub focus_done: i32,

    #[serde(default = "total_padrao")]
    pub focus_total: i32,
    #[serde(default)]
    pub focus_skip: bool,
    #[serde(default = "meta_padrao")]
    pub focus_goal: u32,
    #[serde(default)]
    pub focus_weekends: bool,
    /// Som do fim da sessão e do intervalo; -1 = nenhum.
    #[serde(default)]
    pub focus_sound_end: i32,
    #[serde(default)]
    pub focus_sound_break: i32,
    #[serde(default)]
    pub focus_history: Historico,
    #[serde(default)]
    pub focus_session: Option<Sessao>,
    #[serde(default)]
    pub focus_task: Option<u32>,
    #[serde(default)]
    pub tasks: Vec<Tarefa>,
    #[serde(default)]
    pub stopwatch: Cronometro,
}

impl Default for Dados {
    fn default() -> Self {
        Dados {
            timers: vec![
                Temporizador::novo("1 min", 60),
                Temporizador::novo("3 min", 180),
                Temporizador::novo("5 min", 300),
                Temporizador::novo("10 min", 600),
            ],
            alarms: vec![Alarme {
                id: 0,
                hour: 7,
                minute: 0,
                name: "Bom dia".into(),
                days: [false, true, true, true, true, true, false],
                enabled: false,
                sound: 0,
                soneca: 10,
                snooze_until: None,
            }],
            cities: vec!["Londres, Reino Unido".into(), "Nova York, EUA".into(), "Tóquio, Japão".into()],
            focus_minutes: 25,
            focus_break: 5,
            focus_done_date: None,
            focus_done: 0,
            focus_total: 30,
            focus_skip: false,
            focus_goal: 60,
            focus_weekends: false,
            focus_sound_end: 0,
            focus_sound_break: 0,
            focus_history: Historico::new(),
            focus_session: None,
            focus_task: None,
            tasks: vec![],
            stopwatch: Cronometro::default(),
        }
    }
}

impl Dados {
    pub fn ler(texto: &[u8]) -> Result<Dados, String> {
        let mut d: Dados = serde_json::from_slice(texto).map_err(|e| e.to_string())?;
        // Valores fora do lugar (arquivo editado à mão) não podem derrubar o app.
        d.alarms.iter_mut().for_each(|a| (a.hour, a.minute, a.soneca) = (a.hour.min(23), a.minute.min(59), a.soneca.min(60)));
        d.focus_minutes = d.focus_minutes.clamp(5, 240);
        d.focus_break = d.focus_break.clamp(0, 60);
        d.focus_total = d.focus_total.clamp(5, 480);
        d.focus_goal = d.focus_goal.clamp(5, 1440);
        d.focus_session = d.focus_session.filter(Sessao::valida);
        if let Some(dia) = d.focus_done_date.filter(|_| d.focus_done > 0) {
            // Só sabemos quantas sessões foram, não os minutos.
            d.focus_history.entry(dia).or_default().sessoes = d.focus_done.max(d.focus_history.get(&dia).map_or(0, |x| x.sessoes));
        }
        Ok(d)
    }

    /// Texto a gravar. `desvio` leva as contagens em andamento para a hora de parede.
    pub fn texto(&self, hoje: NaiveDate, desvio: i64) -> Result<Vec<u8>, String> {
        let mut d = self.clone();
        for t in d.timers.iter_mut().map(|t| &mut t.started_ms).chain([&mut d.stopwatch.started_ms]) {
            *t = t.map(|v| v + desvio);
        }
        if let Some(s) = &mut d.focus_session {
            s.visto_ms = s.visto_ms.map(|v| v + desvio);
        }
        d.focus_done_date = Some(hoje);
        d.focus_done = d.focus_history.get(&hoje).map_or(0, |x| x.sessoes);
        serde_json::to_vec_pretty(&d).map_err(|e| e.to_string())
    }
}

/// Grava ao lado e troca: uma queda de energia não deixa o arquivo pela metade.
pub fn gravar(arq: &Path, texto: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let tmp = arq.with_extension("json.tmp");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(texto)?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&tmp, arq)
}

/// Lê o arquivo. Se não der para entender, guarda uma cópia antes de seguir com o padrão e
/// devolve o aviso para a pessoa. O `bool` diz se pode gravar por cima: sem cópia, não pode.
pub fn abrir(arq: &Path, agora: DateTime<Local>) -> (Dados, Option<String>, bool) {
    let b = match std::fs::read(arq) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Dados::default(), None, true),
        Err(e) => return (Dados::default(), Some(format!("Não consegui ler os alarmes gravados: {e}. Nada será gravado até reabrir o app.")), false),
    };
    match Dados::ler(&b) {
        Ok(d) => (d, None, true),
        Err(_) => {
            let copia = arq.with_file_name(format!("dados-com-erro-{}.json", agora.format("%Y%m%d-%H%M%S")));
            let r = std::fs::write(&copia, &b);
            let onde = match &r {
                Ok(()) => format!("Guardei uma cópia em {}.", copia.display()),
                Err(e) => format!("Não consegui guardar uma cópia ({e}), então nada será gravado por cima."),
            };
            (Dados::default(), Some(format!("O arquivo de alarmes está estragado e não abriu. {onde}")), r.is_ok())
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Como a versão anterior gravava.
    const ANTIGO: &str = r#"{
      "timers": [{"name": "Café", "total_ms": 240000}],
      "alarms": [
        {"hour": 6, "minute": 30, "name": "Acordar", "days": [false,true,true,true,true,true,false], "enabled": true, "sound": 3},
        {"hour": 22, "minute": 5, "name": "Remédio", "days": [false,false,false,false,false,false,false], "enabled": false, "sound": 12}
      ],
      "cities": ["Tóquio, Japão"],
      "focus_minutes": 50, "focus_break": 10
    }"#;

    fn t(s: &str) -> DateTime<Local> {
        Local.from_local_datetime(&s.parse::<chrono::NaiveDateTime>().unwrap()).earliest().unwrap()
    }

    #[test]
    fn formato_antigo_nao_perde_alarme() {
        let d = Dados::ler(ANTIGO.as_bytes()).unwrap();
        assert_eq!(d.alarms.len(), 2);
        let a = &d.alarms[0];
        assert_eq!((a.hour, a.minute, a.name.as_str(), a.enabled, a.sound, a.soneca), (6, 30, "Acordar", true, 3, 5));
        assert_eq!((d.focus_minutes, d.focus_break, d.focus_total, d.focus_goal), (50, 10, 30, 60));
        assert_eq!(d.timers[0].total_ms, 240000);
        // Com os campos do fim, que vieram depois.
        let com = ANTIGO.replace("\"focus_break\": 10", "\"focus_break\": 10, \"focus_done_date\": \"2026-12-22\", \"focus_done\": 3");
        let d = Dados::ler(com.as_bytes()).unwrap();
        assert_eq!(d.focus_history[&"2026-12-22".parse().unwrap()].sessoes, 3);
        // Ida e volta sem mudar nada dos alarmes; os nomes antigos continuam no arquivo.
        let b = d.texto("2026-12-22".parse().unwrap(), 0).unwrap();
        assert_eq!(Dados::ler(&b).unwrap().alarms, d.alarms);
        let s = String::from_utf8(b).unwrap();
        for k in ["\"hour\"", "\"days\"", "\"sound\"", "\"focus_done\": 3", "\"cities\""] {
            assert!(s.contains(k), "{k}");
        }
    }

    #[test]
    fn arquivo_estragado_vira_copia() {
        let dir = std::env::temp_dir().join(format!("relogio-teste-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let arq = dir.join("dados.json");
        std::fs::write(&arq, b"{\"alarms\": [").unwrap();
        let (d, aviso, pode) = abrir(&arq, t("2026-12-23T10:00:00"));
        assert!(pode);
        assert!(aviso.unwrap().contains("cópia"));
        assert_eq!(d.alarms.len(), 1);
        assert_eq!(std::fs::read(dir.join("dados-com-erro-20261223-100000.json")).unwrap(), b"{\"alarms\": [");
        gravar(&arq, &d.texto("2026-12-23".parse().unwrap(), 0).unwrap()).unwrap();
        assert!(abrir(&arq, t("2026-12-23T10:00:00")).1.is_none());
        assert!(!dir.join("dados.json.tmp").exists());
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(abrir(&arq, t("2026-12-23T10:00:00")).1.is_none());
    }

    fn alarme(id: u32, h: u32, m: u32, dias: [bool; 7]) -> Alarme {
        Alarme { id, hour: h, minute: m, name: "x".into(), days: dias, enabled: true, sound: 0, soneca: 10, snooze_until: None }
    }

    #[test]
    fn alarmes_na_hora() {
        // Quarta, 23/12/2026.
        let mut a = [alarme(1, 7, 0, [false; 7]), alarme(2, 7, 0, [false, true, true, true, true, true, false]), alarme(3, 7, 0, [true, false, false, false, false, false, true])];
        let mut u = None;
        assert!(alarmes_devidos(&mut a, &mut u, t("2026-12-23T06:59:59")).is_empty());
        assert_eq!(alarmes_devidos(&mut a, &mut u, t("2026-12-23T07:00:00")), [1, 2]);
        assert!(alarmes_devidos(&mut a, &mut u, t("2026-12-23T07:00:30")).is_empty());
        assert!(!a[0].enabled && a[1].enabled);
        // Dormiu das 6h58 às 7h04 do dia seguinte: toca. Até 7h30: não.
        u = Some(t("2026-12-24T06:58:00").timestamp() / 60);
        assert_eq!(alarmes_devidos(&mut a, &mut u, t("2026-12-24T07:04:00")), [2]);
        u = Some(t("2026-12-25T06:58:00").timestamp() / 60);
        assert!(alarmes_devidos(&mut a, &mut u, t("2026-12-25T07:30:00")).is_empty());
    }

    #[test]
    fn soneca_por_alarme() {
        let mut a = [alarme(1, 7, 0, [false; 7])];
        a[0].snooze_until = Some(t("2026-12-23T07:20:00"));
        let mut u = None;
        assert!(alarmes_devidos(&mut a, &mut u, t("2026-12-23T07:19:59")).is_empty());
        assert_eq!(a[0].proximo(t("2026-12-23T07:19:59")), Some(t("2026-12-23T07:20:00")));
        assert_eq!(alarmes_devidos(&mut a, &mut u, t("2026-12-23T07:20:00")), [1]);
        assert!(!a[0].enabled);
        // Soneca de ontem não toca ao abrir.
        let mut a = [alarme(1, 7, 0, [true; 7])];
        a[0].snooze_until = Some(t("2026-12-22T07:20:00"));
        assert!(alarmes_devidos(&mut a, &mut None, t("2026-12-23T09:00:00")).is_empty());
        assert!(a[0].enabled && a[0].snooze_until.is_none());
    }

    #[test]
    fn proxima_vez() {
        let a = alarme(1, 7, 0, [false, true, false, false, false, false, false]);
        assert_eq!(a.proximo(t("2026-12-23T08:00:00")), Some(t("2026-12-28T07:00:00")));
        assert_eq!(a.proximo(t("2026-12-28T07:00:00")), Some(t("2027-01-04T07:00:00")));
    }

    #[test]
    fn contagens_sobrevivem_ao_fechar() {
        let mut d = Dados::default();
        let i = t("2026-12-23T10:00:00").timestamp_millis();
        d.timers[2].alternar(i); // 5 min
        d.stopwatch.alternar(i);
        d.stopwatch.laps.push(1500);
        // O relógio do Windows foi adiantado 1 h durante o uso: a contagem não muda.
        let b = d.texto("2026-12-23".parse().unwrap(), 3_600_000).unwrap();
        let mut n = Dados::ler(&b).unwrap();
        let depois = i + 3_600_000 + 120_000;
        assert_eq!(n.timers[2].resta(depois), 180_000);
        assert_eq!(n.stopwatch.total(depois), 120_000);
        assert_eq!(n.timers[2].acabou(depois), None);
        assert_eq!(n.timers[2].acabou(depois + 200_000), Some(20_000));
        assert!(n.timers[2].finished);
        n.timers[2].alternar(depois);
        assert_eq!(n.timers[2].resta(depois), 300_000);
    }

    #[test]
    fn pausa_e_voltas() {
        let mut c = Cronometro::default();
        c.alternar(0);
        c.laps.push(c.total(1000));
        c.laps.push(c.total(1700));
        c.alternar(2000);
        assert_eq!(c.total(99_000), 2000);
        assert_eq!(c.voltas(), [(1000, 1000), (700, 1700)]);
        let mut x = Temporizador::novo("a", 10);
        x.alternar(0);
        x.alternar(4000);
        assert_eq!(x.resta(50_000), 6000);
    }
}
