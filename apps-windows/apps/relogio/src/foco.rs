//! Sessões de foco: plano (foco e intervalos), contagem, histórico por dia, meta e sequência.
//! Tudo recebe a hora por parâmetro.

use std::collections::BTreeMap;

use chrono::{Datelike, Days, Local, NaiveDate, TimeZone, Weekday};
use serde::{Deserialize, Serialize};

const MIN: i64 = 60_000;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Fase {
    Foco,
    Intervalo,
}

/// Divide o tempo total em blocos de foco e intervalos (em minutos). O resto que não dá um
/// bloco de pelo menos 10 minutos entra no último.
pub fn plano(total: u32, periodo: u32, intervalo: u32, pular: bool) -> Vec<(Fase, u32)> {
    let (periodo, mut resto) = (periodo.max(1), total.max(1));
    let mut v = vec![];
    if !pular && intervalo > 0 {
        while resto >= periodo + intervalo + periodo.min(10) {
            v.push((Fase::Foco, periodo));
            v.push((Fase::Intervalo, intervalo));
            resto -= periodo + intervalo;
        }
    }
    v.push((Fase::Foco, resto));
    v
}

pub fn intervalos(p: &[(Fase, u32)]) -> usize {
    p.iter().filter(|(f, _)| *f == Fase::Intervalo).count()
}

#[derive(Serialize, Deserialize, Clone, Copy, Default, PartialEq, Debug)]
pub struct Dia {
    #[serde(default)]
    pub ms: i64,
    #[serde(default)]
    pub sessoes: i32,
    /// Meta que valia no dia, em minutos (0 = anterior às metas).
    #[serde(default)]
    pub meta: u32,
}

impl Dia {
    fn cumprida(&self, meta: u32) -> bool {
        let m = if self.meta > 0 { self.meta } else { meta };
        self.ms >= m as i64 * MIN
    }
}

pub type Historico = BTreeMap<NaiveDate, Dia>;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Sessao {
    pub plano: Vec<(Fase, u32)>,
    pub etapa: usize,
    pub restante_ms: i64,
    /// Última vez que a contagem foi atualizada; `None` = pausada.
    pub visto_ms: Option<i64>,
    #[serde(default)]
    pub tarefa: Option<u32>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Evento {
    /// Terminou um bloco de foco e começou um intervalo.
    HoraDoIntervalo,
    /// Terminou o intervalo e voltou o foco.
    HoraDeFocar,
    /// Terminou tudo.
    Fim,
}

impl Sessao {
    pub fn nova(plano: Vec<(Fase, u32)>, tarefa: Option<u32>, agora: i64) -> Self {
        let r = plano.first().map_or(0, |p| p.1 as i64 * MIN);
        Sessao { plano, etapa: 0, restante_ms: r, visto_ms: Some(agora), tarefa }
    }

    /// Um arquivo estragado não pode derrubar o app.
    pub fn valida(&self) -> bool {
        self.plano.get(self.etapa).is_some_and(|p| self.restante_ms >= 0 && self.restante_ms <= p.1 as i64 * MIN) && self.plano.len() < 500
    }

    pub fn fase(&self) -> Fase {
        self.plano.get(self.etapa).map_or(Fase::Foco, |p| p.0)
    }

    pub fn total_ms(&self) -> i64 {
        self.plano.get(self.etapa).map_or(0, |p| p.1 as i64 * MIN)
    }

    /// Conta até `agora`, credita o foco no dia certo e devolve o que aconteceu, com a hora
    /// de cada coisa. `Fim` é sempre o último: depois dele a sessão deve ser descartada.
    pub fn avancar(&mut self, agora: i64, meta: u32, hist: &mut Historico) -> Vec<(Evento, i64)> {
        let mut ev = vec![];
        while let Some(v) = self.visto_ms {
            let usa = (agora - v).clamp(0, self.restante_ms);
            if self.fase() == Fase::Foco {
                creditar(hist, v, v + usa, meta);
            }
            self.restante_ms -= usa;
            self.visto_ms = Some(v + usa);
            if self.restante_ms > 0 {
                self.visto_ms = Some(agora.max(v));
                break;
            }
            self.concluir(v + usa, meta, hist, &mut ev);
        }
        ev
    }

    fn concluir(&mut self, quando: i64, meta: u32, hist: &mut Historico, ev: &mut Vec<(Evento, i64)>) {
        if self.fase() == Fase::Foco {
            dia(hist, crate::tempo::data(quando).date_naive(), meta).sessoes += 1;
        }
        self.etapa += 1;
        if self.etapa >= self.plano.len() {
            self.visto_ms = None;
            ev.push((Evento::Fim, quando));
            return;
        }
        self.restante_ms = self.total_ms();
        ev.push((if self.fase() == Fase::Intervalo { Evento::HoraDoIntervalo } else { Evento::HoraDeFocar }, quando));
    }

    /// Pula o intervalo atual. Só vale durante um intervalo.
    pub fn pular_intervalo(&mut self) -> bool {
        if self.fase() != Fase::Intervalo || self.etapa + 1 >= self.plano.len() {
            return false;
        }
        self.etapa += 1;
        self.restante_ms = self.total_ms();
        true
    }

    pub fn pausar(&mut self, agora: i64) {
        self.visto_ms = if self.visto_ms.is_some() { None } else { Some(agora) };
    }
}

fn dia(h: &mut Historico, d: NaiveDate, meta: u32) -> &mut Dia {
    let e = h.entry(d).or_default();
    e.meta = meta;
    e
}

/// Soma o foco entre dois instantes, dividindo na meia-noite.
fn creditar(h: &mut Historico, mut de: i64, ate: i64, meta: u32) {
    while de < ate {
        let d = crate::tempo::data(de).date_naive();
        let amanha = d
            .checked_add_days(Days::new(1))
            .and_then(|a| a.and_hms_opt(0, 0, 0))
            .and_then(|n| Local.from_local_datetime(&n).earliest())
            .map_or(ate, |t| t.timestamp_millis());
        // Onde a meia-noite não existe (horário de verão), a conta segue sem dividir.
        let fim = if amanha > de { amanha.min(ate) } else { ate };
        dia(h, d, meta).ms += fim - de;
        de = fim;
    }
}

fn util(d: NaiveDate) -> bool {
    !matches!(d.weekday(), Weekday::Sat | Weekday::Sun)
}

/// Dias seguidos com a meta cumprida, até ontem ou hoje. Sem os fins de semana, sábado e
/// domingo não quebram a sequência (e contam se a meta foi cumprida).
pub fn sequencia(h: &Historico, hoje: NaiveDate, meta: u32, fins_de_semana: bool) -> u32 {
    let ok = |d: NaiveDate| h.get(&d).is_some_and(|x| x.cumprida(meta));
    let mut n = ok(hoje) as u32;
    let mut d = hoje;
    while let Some(a) = d.pred_opt() {
        d = a;
        if ok(d) {
            n += 1;
        } else if fins_de_semana || util(d) || (hoje - d).num_days() > 4000 {
            break;
        }
    }
    n
}

pub fn minutos(h: &Historico, d: NaiveDate) -> i64 {
    h.get(&d).map_or(0, |x| x.ms / MIN)
}

/// Os 7 dias até hoje.
pub fn semana(h: &Historico, hoje: NaiveDate) -> Vec<(NaiveDate, i64)> {
    (0..7).rev().filter_map(|k| hoje.checked_sub_days(Days::new(k))).map(|d| (d, minutos(h, d))).collect()
}

pub fn texto_min(m: i64) -> String {
    match (m / 60, m % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Tarefa {
    pub id: u32,
    pub texto: String,
    #[serde(default)]
    pub feita: bool,
}

#[cfg(test)]
mod testes {
    use super::*;

    fn t(s: &str) -> i64 {
        let n: chrono::NaiveDateTime = s.parse().unwrap();
        Local.from_local_datetime(&n).earliest().unwrap().timestamp_millis()
    }
    fn d(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    #[test]
    fn intervalos_pelo_tempo() {
        let n = |t| intervalos(&plano(t, 25, 5, false));
        assert_eq!((n(15), n(30), n(45), n(60), n(90), n(240)), (0, 0, 1, 1, 2, 7));
        assert_eq!(intervalos(&plano(240, 25, 5, true)), 0);
        assert_eq!(intervalos(&plano(240, 25, 0, false)), 0);
        for t in 1..=480 {
            assert_eq!(plano(t, 25, 5, false).iter().map(|p| p.1).sum::<u32>(), t);
        }
    }

    #[test]
    fn sessao_inteira() {
        let mut h = Historico::new();
        let i = t("2026-12-21T10:00:00");
        let mut s = Sessao::nova(plano(45, 25, 5, false), None, i);
        assert!(s.avancar(i + 10 * MIN, 60, &mut h).is_empty());
        assert_eq!(s.restante_ms, 15 * MIN);
        assert_eq!(s.avancar(i + 26 * MIN, 60, &mut h), [(Evento::HoraDoIntervalo, i + 25 * MIN)]);
        assert_eq!(s.restante_ms, 4 * MIN);
        // Pausa de 10 min no intervalo.
        s.pausar(i + 26 * MIN);
        assert!(s.avancar(i + 36 * MIN, 60, &mut h).is_empty());
        s.pausar(i + 36 * MIN);
        // O app fechado até o fim: tudo sai de uma vez, com as horas certas.
        let ev = s.avancar(i + 600 * MIN, 60, &mut h);
        assert_eq!(ev, [(Evento::HoraDeFocar, i + 40 * MIN), (Evento::Fim, i + 55 * MIN)]);
        assert_eq!(h[&d("2026-12-21")], Dia { ms: 40 * MIN, sessoes: 2, meta: 60 });
    }

    #[test]
    fn meia_noite_divide_o_foco() {
        let mut h = Historico::new();
        let i = t("2026-12-21T23:50:00");
        let mut s = Sessao::nova(plano(25, 25, 5, false), None, i);
        s.avancar(i + 25 * MIN, 60, &mut h);
        assert_eq!((minutos(&h, d("2026-12-21")), minutos(&h, d("2026-12-22"))), (10, 15));
        assert_eq!(h[&d("2026-12-22")].sessoes, 1);
    }

    #[test]
    fn pular_so_no_intervalo() {
        let mut h = Historico::new();
        let mut s = Sessao::nova(plano(60, 25, 5, false), None, 0);
        assert!(!s.pular_intervalo());
        s.avancar(26 * MIN, 60, &mut h);
        assert!(s.pular_intervalo());
        assert_eq!((s.fase(), s.restante_ms), (Fase::Foco, 30 * MIN));
    }

    #[test]
    fn relogio_que_volta_nao_estraga() {
        let mut h = Historico::new();
        let mut s = Sessao::nova(plano(25, 25, 5, false), None, 100 * MIN);
        assert!(s.avancar(90 * MIN, 60, &mut h).is_empty());
        assert_eq!(s.restante_ms, 25 * MIN);
    }

    #[test]
    fn sequencia_de_dias() {
        let ok = Dia { ms: 60 * MIN, sessoes: 2, meta: 60 };
        // qui 17, sex 18, seg 21, ter 22 de dezembro de 2026
        let h: Historico = ["2026-12-17", "2026-12-18", "2026-12-21", "2026-12-22"].iter().map(|x| (d(x), ok)).collect();
        let hoje = d("2026-12-23");
        assert_eq!(sequencia(&h, hoje, 60, false), 4);
        assert_eq!(sequencia(&h, hoje, 60, true), 2);
        assert_eq!(sequencia(&h, d("2026-12-22"), 60, true), 2);
        assert_eq!(sequencia(&h, d("2026-12-25"), 60, false), 0);
        assert_eq!(sequencia(&Historico::new(), hoje, 60, false), 0);
        assert_eq!(semana(&h, hoje).len(), 7);
        assert_eq!(semana(&h, hoje)[5].1, 60);
        assert_eq!(texto_min(135), "2 h 15 min");
    }
}
