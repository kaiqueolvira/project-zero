#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bandeja;
mod dados;
mod foco;
mod mundo;
mod sound;
mod tempo;
mod toast;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

use chrono::{DateTime, Datelike, Local, NaiveDate, Timelike, Utc};
use slint::platform::Key;
use slint::{Model, ModelRc, SharedPixelBuffer, SharedString, VecModel};

use dados::{ATRASO_MAX, Alarme, Dados, Temporizador};
use fluent::tema::{self, Evento as Fundo};

slint::include_modules!();

const WEEKDAYS_SHORT: [&str; 7] = ["dom", "seg", "ter", "qua", "qui", "sex", "sáb"];
/// Sonecas oferecidas, na ordem de `Alarmes.sonecas`.
const SONECAS: [u32; 6] = [0, 5, 10, 20, 30, 60];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Alvo {
    Alarme(u32),
    Temporizador(u32),
    Foco,
}

/// Algo que terminou e precisa avisar.
#[derive(Clone, PartialEq, Debug)]
struct Aviso {
    alvo: Alvo,
    titulo: String,
    detalhe: String,
    /// Título e texto da notificação do Windows.
    toast: (String, String),
    /// Posição do som; `None` = mudo.
    som: Option<usize>,
    soneca: u32,
}

/// Fila de avisos: dois alarmes no mesmo minuto tocam um depois do outro.
#[derive(Default)]
struct Fila {
    atual: Option<Aviso>,
    espera: VecDeque<Aviso>,
}

impl Fila {
    /// Devolve `true` se o aviso deve começar agora.
    fn chegou(&mut self, a: Aviso) -> bool {
        // O aviso de foco não segura a fila: o próximo toma o lugar.
        if self.atual.as_ref().is_none_or(|x| x.alvo == Alvo::Foco) {
            self.atual = Some(a);
            return true;
        }
        if self.atual.as_ref().is_some_and(|x| x.alvo == a.alvo) || self.espera.iter().any(|x| x.alvo == a.alvo) {
            return false;
        }
        self.espera.push_back(a);
        false
    }
    fn proximo(&mut self) -> bool {
        self.atual = self.espera.pop_front();
        self.atual.is_some()
    }
    /// O alarme ou temporizador foi apagado.
    fn esquecer(&mut self, alvo: Alvo) {
        self.espera.retain(|x| x.alvo != alvo);
    }
}

struct State {
    d: Dados,
    proximo_id: u32,
    fila: Fila,
    ultimo_minuto: Option<i64>,
    sounds: Vec<(String, PathBuf)>,
    /// Toast do toque atual (quando deu para mostrar como notificação do Windows).
    toast: Option<toast::Ativo>,
    /// Temporizador na miniatura ou em tela cheia.
    destaque: u32,
    /// Som sendo ouvido e quando acaba.
    ouvindo: Option<(usize, Instant)>,
    // relógio mundial
    dia: NaiveDate,
    minuto: i32,
    terra: Vec<u8>,
    achadas: Vec<mundo::Cidade>,
    mapa_w: f32,
    /// O que o mapa e as faixas mostram agora, para só refazer quando muda.
    chave_mapa: String,
    chave_faixas: String,
    celulas: Vec<ModelRc<Celula>>,
    /// Falta gravar.
    sujo: bool,
    pode_gravar: bool,
    ultimo_salvo: i64,
}

impl State {
    fn novo(d: Dados, pode_gravar: bool, sounds: Vec<(String, PathBuf)>, hoje: NaiveDate) -> State {
        let mut st = State {
            d,
            proximo_id: 1,
            fila: Fila::default(),
            ultimo_minuto: None,
            sounds,
            toast: None,
            destaque: 0,
            ouvindo: None,
            dia: hoje,
            minuto: 0,
            terra: vec![],
            achadas: vec![],
            mapa_w: 600.0,
            chave_mapa: String::new(),
            chave_faixas: String::new(),
            celulas: vec![],
            sujo: false,
            pode_gravar,
            ultimo_salvo: 0,
        };
        for i in 0..st.d.timers.len() {
            st.d.timers[i].id = st.id();
        }
        for i in 0..st.d.alarms.len() {
            st.d.alarms[i].id = st.id();
        }
        st
    }
    fn id(&mut self) -> u32 {
        self.proximo_id += 1;
        self.proximo_id
    }
    fn plano(&self) -> Vec<(foco::Fase, u32)> {
        let d = &self.d;
        foco::plano(d.focus_total as u32, d.focus_minutes as u32, d.focus_break as u32, d.focus_skip)
    }
    fn tarefa(&self) -> Option<&foco::Tarefa> {
        let id = self.d.focus_session.as_ref().map_or(self.d.focus_task, |s| s.tarefa)?;
        self.d.tasks.iter().find(|t| t.id == id)
    }
}

type Shared = Rc<RefCell<State>>;

fn data_path() -> PathBuf {
    fluent::data_dir("relogio").join("dados.json")
}

fn save(st: &mut State, ui: &App) {
    st.sujo = false;
    st.ultimo_salvo = tempo::ms();
    if !st.pode_gravar {
        return;
    }
    let r = st.d.texto(tempo::agora().date_naive(), tempo::desvio()).and_then(|b| dados::gravar(&data_path(), &b).map_err(|e| e.to_string()));
    if let Err(e) = r {
        avisar(ui, &format!("Não consegui gravar: {e}"));
    }
}

fn avisar(ui: &App, texto: &str) {
    let g = ui.global::<Geral>();
    g.set_aviso(texto.into());
    g.set_avisando(true);
    let (w, t) = (ui.as_weak(), SharedString::from(texto));
    slint::Timer::single_shot(Duration::from_secs(if texto.len() > 60 { 12 } else { 3 }), move || {
        // Se outro aviso já entrou no lugar, ele tem o próprio tempo.
        if let Some(ui) = w.upgrade().filter(|ui| ui.global::<Geral>().get_aviso() == t) {
            ui.global::<Geral>().set_avisando(false);
        }
    });
}

// ---------- textos

fn hms(ms: u64) -> String {
    let s = ms.div_ceil(1000); // arredonda para cima, como um temporizador
    let (h, m, s) = (s / 3600, (s / 60) % 60, s % 60);
    if h > 0 { format!("{h:02}:{m:02}:{s:02}") } else { format!("{m:02}:{s:02}") }
}

/// (HH:MM:SS, ",cc")
fn partes(ms: u64) -> (String, String) {
    let s = ms / 1000;
    (format!("{:02}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60), format!(",{:02}", (ms % 1000) / 10))
}

fn hms_exact(ms: u64) -> String {
    let (a, b) = partes(ms);
    a + &b
}

fn total_label(ms: u64) -> String {
    let s = ms / 1000;
    let mut parts = vec![];
    for (v, u) in [(s / 3600, "h"), ((s / 60) % 60, "min"), (s % 60, "s")] {
        if v > 0 {
            parts.push(format!("{v} {u}"));
        }
    }
    if parts.is_empty() { "0 s".into() } else { parts.join(" ") }
}

fn days_label(days: &[bool; 7]) -> String {
    match days {
        [false, false, false, false, false, false, false] => "Somente uma vez".into(),
        [true, true, true, true, true, true, true] => "Todos os dias".into(),
        [false, true, true, true, true, true, false] => "Dias úteis".into(),
        [true, false, false, false, false, false, true] => "Fins de semana".into(),
        _ => days.iter().zip(WEEKDAYS_SHORT).filter(|(d, _)| **d).map(|(_, n)| n).collect::<Vec<_>>().join(", "),
    }
}

fn next_label(a: &Alarme, now: DateTime<Local>) -> String {
    let Some(t) = a.proximo(now) else { return String::new() };
    let mins = ((t - now).num_seconds() + 59) / 60;
    let (d, h, m) = (mins / 1440, (mins / 60) % 24, mins % 60);
    let mut s = String::from(if a.snooze_until.is_some() { "soneca, em " } else { "em " });
    if d > 0 {
        s += &format!("{d} d ");
    }
    if h > 0 {
        s += &format!("{h} h ");
    }
    if d == 0 {
        s += &format!("{m} min");
    }
    s.trim_end().to_string()
}

fn pt_weekday_date(now: DateTime<Local>) -> String {
    const DIAS: [&str; 7] = ["domingo", "segunda-feira", "terça-feira", "quarta-feira", "quinta-feira", "sexta-feira", "sábado"];
    const MESES: [&str; 12] = ["jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez"];
    format!("{}, {} de {}", DIAS[now.weekday().num_days_from_sunday() as usize], now.day(), MESES[now.month0() as usize])
}

fn texto_voltas(c: &dados::Cronometro) -> String {
    let mut s = String::from("Volta\tTempo\tTotal\r\n");
    for (i, (v, t)) in c.voltas().into_iter().enumerate() {
        s += &format!("{}\t{}\t{}\r\n", i + 1, hms_exact(v), hms_exact(t));
    }
    s
}

fn copiar(t: String) -> bool {
    // Em teste, a área de transferência da pessoa não é tocada.
    if cfg!(test) || fluent::em_teste() {
        return true;
    }
    arboard::Clipboard::new().and_then(|mut c| c.set_text(t)).is_ok()
}

// ---------- linhas das listas

fn timer_row(t: &Temporizador, agora: i64) -> TimerRow {
    let rem = t.resta(agora);
    TimerRow {
        name: t.name.clone().into(),
        total: total_label(t.total_ms).into(),
        remaining: hms(rem).into(),
        progress: if t.total_ms == 0 { 0.0 } else { rem as f32 / t.total_ms as f32 },
        running: t.started_ms.is_some(),
        finished: t.finished,
    }
}

fn alarm_row(a: &Alarme, now: DateTime<Local>) -> AlarmRow {
    AlarmRow {
        time: format!("{:02}:{:02}", a.hour, a.minute).into(),
        name: a.name.clone().into(),
        days: days_label(&a.days).into(),
        enabled: a.enabled,
        next: next_label(a, now).into(),
    }
}

fn lap_rows(c: &dados::Cronometro) -> Vec<LapRow> {
    let v = c.voltas();
    let (melhor, pior) = (v.iter().map(|x| x.0).min().unwrap_or(0), v.iter().map(|x| x.0).max().unwrap_or(0));
    let tag = |d| match d {
        _ if v.len() < 2 || melhor == pior => 0,
        d if d == melhor => 1,
        d if d == pior => 2,
        _ => 0,
    };
    let linha = |(i, x): (usize, &(u64, u64))| LapRow { index: i as i32 + 1, lap: hms_exact(x.0).into(), total: hms_exact(x.1).into(), tag: tag(x.0) };
    v.iter().enumerate().rev().map(linha).collect()
}

/// Atualiza o modelo no lugar: só mexe nas linhas que mudaram.
fn sincronizar<T: Clone + PartialEq + 'static>(m: ModelRc<T>, novas: Vec<T>, trocar: impl FnOnce(ModelRc<T>)) {
    let Some(v) = m.as_any().downcast_ref::<VecModel<T>>() else {
        return trocar(ModelRc::new(VecModel::from(novas)));
    };
    while v.row_count() > novas.len() {
        v.remove(v.row_count() - 1);
    }
    for (i, n) in novas.into_iter().enumerate() {
        match v.row_data(i) {
            None => v.push(n),
            Some(a) if a != n => v.set_row_data(i, n),
            _ => {}
        }
    }
}

fn textos(v: impl IntoIterator<Item = String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(v.into_iter().map(SharedString::from).collect::<Vec<_>>()))
}

// ---------- tela

/// Leva o estado inteiro para a tela. Só o que mudou é redesenhado.
fn pintar(ui: &App, st: &mut State) {
    let (now, ms) = (tempo::agora(), tempo::ms());
    let g = ui.global::<Geral>();
    g.set_agora(now.format("%H:%M").to_string().into());
    g.set_alarms_active(st.d.alarms.iter().filter(|a| a.enabled).count() as i32);
    let foco_rodando = st.d.focus_session.as_ref().is_some_and(|s| s.visto_ms.is_some());
    g.set_any_running(st.d.timers.iter().any(|t| t.started_ms.is_some()) || st.d.stopwatch.started_ms.is_some() || foco_rodando);

    let t = ui.global::<Temp>();
    sincronizar(t.get_lista(), st.d.timers.iter().map(|t| timer_row(t, ms)).collect(), |m| t.set_lista(m));
    if let Some(x) = st.d.timers.iter().find(|t| t.id == st.destaque) {
        t.set_destaque(timer_row(x, ms));
    }
    let a = ui.global::<Alarmes>();
    sincronizar(a.get_lista(), st.d.alarms.iter().map(|a| alarm_row(a, now)).collect(), |m| a.set_lista(m));

    let c = ui.global::<Cron>();
    let (tempo, cents) = partes(st.d.stopwatch.total(ms));
    c.set_tempo(tempo.into());
    c.set_cents(cents.into());
    c.set_rodando(st.d.stopwatch.started_ms.is_some());
    if c.get_voltas().row_count() != st.d.stopwatch.laps.len() {
        c.set_voltas(ModelRc::new(VecModel::from(lap_rows(&st.d.stopwatch))));
    }

    pintar_foco(ui, st, now.date_naive());
    if g.get_page() == 4 {
        pintar_mundo(ui, st, now);
    }
}

fn pintar_foco(ui: &App, st: &State, hoje: NaiveDate) {
    let f = ui.global::<Foco>();
    let d = &st.d;
    let plano = st.plano();
    f.set_plano(
        match foco::intervalos(&plano) {
            0 => "Sem intervalos".to_string(),
            1 => format!("Você terá 1 intervalo de {} min", d.focus_break),
            n => format!("Você terá {n} intervalos de {} min", d.focus_break),
        }
        .into(),
    );
    f.set_tarefa(st.tarefa().map(|t| t.texto.as_str()).unwrap_or_default().into());
    f.set_ativa(d.focus_session.is_some());
    if let Some(s) = &d.focus_session {
        let (rodando, intervalo) = (s.visto_ms.is_some(), s.fase() == foco::Fase::Intervalo);
        f.set_rodando(rodando);
        f.set_intervalo(intervalo);
        f.set_restante(hms(s.restante_ms.max(0) as u64).into());
        f.set_progresso(s.restante_ms as f32 / s.total_ms().max(1) as f32);
        let blocos = s.plano.iter().filter(|p| p.0 == foco::Fase::Foco).count();
        let atual = s.plano[..s.etapa.min(s.plano.len())].iter().filter(|p| p.0 == foco::Fase::Foco).count() + 1;
        f.set_fase(
            match (rodando, intervalo) {
                (false, _) => "Pausado".to_string(),
                (_, true) => "Intervalo".into(),
                _ if blocos > 1 => format!("Foco ({atual} de {blocos})"),
                _ => "Foco".into(),
            }
            .into(),
        );
        f.set_seguir(
            match s.plano.get(s.etapa + 1) {
                Some((foco::Fase::Intervalo, m)) => format!("Depois: intervalo de {m} min"),
                Some((_, m)) => format!("Depois: foco de {m} min"),
                None => "Último período".into(),
            }
            .into(),
        );
    } else {
        f.set_rodando(false);
        f.set_intervalo(false);
        f.set_restante(hms(d.focus_total.max(0) as u64 * 60_000).into());
        f.set_progresso(0.0);
        f.set_fase("Pronto para focar".into());
        f.set_seguir("".into());
    }
    let h = &d.focus_history;
    let feito = foco::minutos(h, hoje);
    f.set_hoje(foco::texto_min(feito).into());
    f.set_ontem(foco::texto_min(hoje.pred_opt().map_or(0, |o| foco::minutos(h, o))).into());
    f.set_meta_texto(foco::texto_min(d.focus_goal as i64).into());
    f.set_meta_fracao((feito as f32 / d.focus_goal.max(1) as f32).min(1.0));
    f.set_sequencia(foco::sequencia(h, hoje, d.focus_goal, d.focus_weekends) as i32);
    f.set_sessoes(h.get(&hoje).map_or(0, |x| x.sessoes));
    let semana = foco::semana(h, hoje);
    let topo = semana.iter().map(|x| x.1).max().unwrap_or(0).max(d.focus_goal as i64).max(1);
    let linhas = semana
        .iter()
        .map(|(dia, m)| DiaRow {
            nome: WEEKDAYS_SHORT[dia.weekday().num_days_from_sunday() as usize].into(),
            minutos: foco::texto_min(*m).into(),
            fracao: *m as f32 / topo as f32,
            cumprida: *m >= d.focus_goal as i64,
            hoje: *dia == hoje,
        })
        .collect();
    sincronizar(f.get_semana(), linhas, |m| f.set_semana(m));
    let atual = st.tarefa().map(|t| t.id);
    let linhas = d.tasks.iter().map(|t| TarefaRow { texto: t.texto.as_str().into(), feita: t.feita, atual: Some(t.id) == atual }).collect();
    sincronizar(f.get_tarefas(), linhas, |m| f.set_tarefas(m));
}

fn pintar_mundo(ui: &App, st: &mut State, now: DateTime<Local>) {
    let m = ui.global::<Mundo>();
    let utc = now.with_timezone(&Utc);
    let comparar = m.get_comparar();
    // Na comparação, a tela inteira mostra o instante escolhido.
    let t = if comparar { mundo::instante(st.dia, st.minuto) } else { utc };
    let cidades: Vec<mundo::Cidade> = st.d.cities.iter().filter_map(|c| mundo::cidade(c)).collect();
    let local = |t: DateTime<Utc>| t.with_timezone(&Local);
    let desvio_local = local(t).offset().local_minus_utc() / 60;
    let hoje = local(t).date_naive();

    let minuto = t.timestamp() / 60;
    let e = tema::atual();
    let chave = format!("{minuto} {:?} {} {:?}", st.d.cities, st.mapa_w as i32, (e.escura, e.surf, e.surf2, e.mute));
    if chave != st.chave_mapa {
        st.chave_mapa = chave;
        if st.terra.is_empty() {
            st.terra = mundo::terra();
        }
        let rgb = |c: slint::Color| [c.red(), c.green(), c.blue()];
        let entre = |a: [u8; 3], b: [u8; 3], k: f32| std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * k) as u8);
        let (mar, terra) = (rgb(e.surf2), entre(rgb(e.surf2), rgb(e.mute), 0.75));
        // mk-ok: a sombra da noite é preta nos dois temas
        let px = mundo::pintar(&st.terra, t, mar, terra, [0, 0, 0], if e.escura { 0.6 } else { 0.42 });
        let buf = SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, mundo::MAPA_W as u32, mundo::MAPA_H as u32);
        m.set_mapa(slint::Image::from_rgba8(buf));
        m.set_pontos(ModelRc::new(VecModel::from(pontos(&cidades, t, st.mapa_w))));
    }

    let mut linhas = vec![CityRow {
        name: "Hora local".into(),
        time: now.format("%H:%M").to_string().into(),
        date: "Hoje".into(),
        offset: pt_weekday_date(now).into(),
        sol: "".into(),
        dia: (6..18).contains(&now.hour()),
    }];
    linhas.extend(cidades.iter().map(|c| {
        let l = utc.with_timezone(&c.tz);
        CityRow {
            name: c.nome.as_str().into(),
            time: l.format("%H:%M").to_string().into(),
            date: mundo::dia_relativo(l.date_naive(), now.date_naive()).into(),
            offset: mundo::diferenca(mundo::desvio_min(c.tz, utc) - now.offset().local_minus_utc() / 60).into(),
            sol: mundo::texto_sol(c, utc).into(),
            dia: mundo::claro(c, utc),
        }
    }));
    sincronizar(m.get_cidades(), linhas, |x| m.set_cidades(x));

    if comparar {
        m.set_data(mundo::data_curta(st.dia).into());
        m.set_hora(local(t).format("%H:%M").to_string().into());
        let chave = format!("{} {:?}", st.dia, st.d.cities);
        if chave != st.chave_faixas {
            st.chave_faixas = chave;
            let faixa = |f: Vec<mundo::Celula>| ModelRc::new(VecModel::from(f.into_iter().map(|c| Celula { texto: c.texto.into(), dia: c.dia, vira: c.vira }).collect::<Vec<_>>()));
            let aqui = (0..24).map(|h| mundo::Celula { texto: h.to_string(), dia: (6..18).contains(&h), vira: h == 0 }).collect();
            st.celulas = std::iter::once(aqui).chain(cidades.iter().map(|c| mundo::faixa(c, st.dia))).map(faixa).collect();
        }
        let mut linhas = vec![FaixaRow {
            nome: "Hora local".into(),
            hora: m.get_hora(),
            data: "".into(),
            dif: "".into(),
            celulas: st.celulas.first().cloned().unwrap_or_default(),
        }];
        linhas.extend(cidades.iter().zip(st.celulas.iter().skip(1)).map(|(c, cel)| {
            let l = t.with_timezone(&c.tz);
            FaixaRow {
                nome: c.nome.as_str().into(),
                hora: l.format("%H:%M").to_string().into(),
                data: match (l.date_naive() - hoje).num_days() {
                    0 => "mesmo dia".into(),
                    1 => "dia seguinte".into(),
                    -1 => "dia anterior".into(),
                    _ => l.format("%d/%m").to_string().into(),
                },
                dif: mundo::diferenca(mundo::desvio_min(c.tz, t) - desvio_local).into(),
                celulas: cel.clone(),
            }
        }));
        sincronizar(m.get_faixas(), linhas, |x| m.set_faixas(x));
    }
}

/// Cidades no mapa. O rótulo só aparece onde cabe sem cobrir outro; o resto, com o mouse.
fn pontos(cidades: &[mundo::Cidade], t: DateTime<Utc>, w: f32) -> Vec<Ponto> {
    let h = w * mundo::MAPA_H as f32 / mundo::MAPA_W as f32;
    let mut ocupado: Vec<[f32; 4]> = vec![];
    let xy: Vec<_> = cidades.iter().filter_map(|c| Some((c, c.pos?))).map(|(c, (la, lo))| (c, mundo::no_mapa(la, lo))).collect();
    let pontas: Vec<[f32; 4]> = xy.iter().map(|(_, (x, y))| (*x as f32 * w, *y as f32 * h)).map(|(x, y)| [x - 5.0, y - 5.0, x + 5.0, y + 5.0]).collect();
    let bate = |a: &[f32; 4], b: &[f32; 4]| a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3];
    xy.into_iter()
        .map(|(c, (x, y))| {
            let nome = c.nome.split(',').next().unwrap_or_default();
            let (px, py, larg) = (x as f32 * w, y as f32 * h, nome.chars().count().max(5) as f32 * 7.5 + 14.0);
            let caixa = |esq: bool| if esq { [px - 9.0 - larg, py - 18.0, px - 9.0, py + 18.0] } else { [px + 9.0, py - 18.0, px + 9.0 + larg, py + 18.0] };
            let cabe = |c: &[f32; 4], oc: &[[f32; 4]]| c[0] >= 0.0 && c[2] <= w && c[1] >= 0.0 && c[3] <= h && !oc.iter().chain(&pontas).any(|o| bate(c, o));
            let lado = [false, true].into_iter().find(|e| cabe(&caixa(*e), &ocupado));
            if let Some(e) = lado {
                ocupado.push(caixa(e));
            }
            Ponto {
                x: x as f32,
                y: y as f32,
                nome: nome.into(),
                hora: t.with_timezone(&c.tz).format("%H:%M").to_string().into(),
                dia: mundo::claro(c, t),
                rotulo: lado.is_some(),
                esquerda: lado.unwrap_or(px + larg + 12.0 > w),
            }
        })
        .collect()
}

// ---------- contagem

/// O que terminou até agora. Não mexe em tela nem em som.
fn conferir(st: &mut State, ms: i64, now: DateTime<Local>) -> Vec<Aviso> {
    let mut v = vec![];
    for id in dados::alarmes_devidos(&mut st.d.alarms, &mut st.ultimo_minuto, now) {
        st.sujo = true;
        if let Some(a) = st.d.alarms.iter().find(|a| a.id == id) {
            v.push(Aviso {
                alvo: Alvo::Alarme(id),
                titulo: format!("{} · {:02}:{:02}", a.name, a.hour, a.minute),
                detalhe: "Alarme".into(),
                toast: (a.name.clone(), format!("Alarme · {:02}:{:02}", a.hour, a.minute)),
                som: Some(a.sound),
                soneca: a.soneca,
            });
        }
    }
    for t in &mut st.d.timers {
        let Some(atraso) = t.acabou(ms) else { continue };
        st.sujo = true;
        if atraso <= ATRASO_MAX {
            let d = format!("{} · {}", t.name, total_label(t.total_ms));
            v.push(Aviso {
                alvo: Alvo::Temporizador(t.id),
                titulo: "Temporizador concluído".into(),
                detalhe: d.clone(),
                toast: ("Temporizador concluído".into(), d),
                som: Some(0),
                soneca: 0,
            });
        }
    }
    let d = &mut st.d;
    if let Some(s) = &mut d.focus_session {
        let ev = s.avancar(ms, d.focus_goal, &mut d.focus_history);
        if let Some((e, quando)) = ev.last().copied() {
            st.sujo = true;
            let (titulo, detalhe, som) = match e {
                foco::Evento::HoraDoIntervalo => ("Hora do intervalo", format!("Descanse por {} min.", s.total_ms() / 60_000), d.focus_sound_end),
                foco::Evento::HoraDeFocar => ("Fim do intervalo", "Hora de voltar ao foco.".into(), d.focus_sound_break),
                foco::Evento::Fim => ("Sessão de foco concluída", format!("{} no total.", foco::texto_min(d.focus_total as i64)), d.focus_sound_end),
            };
            if e == foco::Evento::Fim {
                d.focus_session = None;
            }
            if ms - quando <= ATRASO_MAX {
                v.push(Aviso {
                    alvo: Alvo::Foco,
                    titulo: titulo.into(),
                    detalhe: detalhe.clone(),
                    toast: (titulo.into(), detalhe),
                    som: usize::try_from(som).ok(),
                    soneca: 0,
                });
            }
        }
    }
    v
}

fn tick(ui: &App, st: &mut State) {
    let ms = tempo::ms();
    for a in conferir(st, ms, tempo::agora()) {
        // Fundo vivo: amarelo quando um alarme toca, verde quando algo termina.
        tema::evento(if matches!(a.alvo, Alvo::Alarme(_)) { Fundo::Atencao } else { Fundo::Ok });
        if st.fila.chegou(a) {
            start_ring(ui, st);
        }
    }
    if st.ouvindo.is_some_and(|(_, fim)| Instant::now() >= fim) {
        st.ouvindo = None;
        ui.global::<Geral>().set_ouvindo(-1);
    }
    // O foco do dia é gravado a cada minuto, para não se perder se o PC desligar.
    let contando = st.d.focus_session.as_ref().is_some_and(|s| s.visto_ms.is_some());
    if st.sujo || (contando && ms - st.ultimo_salvo > 60_000) {
        save(st, ui);
    }
    if ui.window().is_visible() {
        pintar(ui, st);
    }
}

// ---------- toque

fn start_ring(ui: &App, st: &mut State) {
    let Some(a) = st.fila.atual.clone() else { return };
    parar_de_ouvir(ui, st);
    let g = ui.global::<Geral>();
    g.set_ring_title(a.titulo.into());
    g.set_ring_detail(a.detalhe.into());
    g.set_ring_soneca(a.soneca as i32);
    g.set_ringing(true);
    let som = a.som.and_then(|i| st.sounds.get(i).or(st.sounds.first())).map(|s| s.1.clone());
    match (a.alvo, som) {
        (Alvo::Foco, Some(p)) => sound::play_once(&p),
        (Alvo::Foco, None) => sound::stop(),
        (_, Some(p)) => sound::play_loop(&p),
        _ => sound::play_default(),
    }
    // Notificação do Windows com Soneca/Ignorar, como no Relógio original. A janela também
    // fica com o aviso de toque (clicar no toast a abre). Sem toast, a janela vem por cima.
    if let Some(t) = st.toast.take() {
        t.esconder();
    }
    st.toast = toast::mostrar(&a.toast.0, &a.toast.1, a.soneca > 0);
    if st.toast.is_none() {
        mostrar(ui);
    }
}

fn mostrar(ui: &App) {
    let _ = ui.show();
    ui.window().set_minimized(false);
    fluent::when_native(ui, |ui| {
        fluent::style_window(ui.window(), fluent::Backdrop::Mica);
        fluent::bring_to_front(ui.window());
    });
}

/// Encerra o toque atual e começa o próximo da fila.
fn stop_ring(ui: &App, st: &mut State) {
    sound::stop();
    if let Some(t) = st.toast.take() {
        t.esconder();
    }
    if st.fila.proximo() {
        start_ring(ui, st);
    } else {
        ui.global::<Geral>().set_ringing(false);
    }
}

fn soneca(st: &mut State, agora: DateTime<Local>) {
    let Some(Alvo::Alarme(id)) = st.fila.atual.as_ref().map(|a| a.alvo) else { return };
    if let Some(a) = st.d.alarms.iter_mut().find(|a| a.id == id && a.soneca > 0) {
        a.enabled = true;
        a.snooze_until = Some(agora + chrono::Duration::minutes(a.soneca as i64));
        st.sujo = true;
    }
}

fn parar_de_ouvir(ui: &App, st: &mut State) {
    if st.ouvindo.take().is_some() {
        sound::stop();
        ui.global::<Geral>().set_ouvindo(-1);
    }
}

// ---------- miniatura e tela cheia

fn destacar(ui: &App, st: &mut State, normal: &std::cell::Cell<Option<slint::PhysicalSize>>, modo: i32, alvo: i32, indice: i32) {
    let g = ui.global::<Geral>();
    let antes = g.get_destaque();
    if let Some(t) = usize::try_from(indice).ok().and_then(|i| st.d.timers.get(i)) {
        st.destaque = t.id;
    }
    if modo != 0 && alvo == 1 && !st.d.timers.iter().any(|t| t.id == st.destaque) {
        return;
    }
    let w = ui.window();
    if antes == 0 && modo != 0 {
        normal.set(Some(w.size()));
    }
    if modo != 0 {
        g.set_alvo(alvo);
    }
    g.set_destaque(modo);
    if (antes == 2) != (modo == 2) {
        w.set_fullscreen(modo == 2);
    }
    match modo {
        1 => w.set_size(slint::LogicalSize::new(260.0, 300.0)),
        0 if antes != 0 => {
            if let Some(s) = normal.take() {
                w.set_size(s);
            }
        }
        _ => {}
    }
}

thread_local! {
    static JANELA: RefCell<Option<slint::Weak<App>>> = const { RefCell::new(None) };
}

fn main() -> Result<(), slint::PlatformError> {
    // Instância única: abrir pelo Menu Iniciar com o Relógio já na bandeja mostra a janela
    // dele (em vez de uma segunda cópia com outro ícone). "--bandeja" de novo não faz nada.
    if !fluent::single_instance("relogio", |args| {
        if args.iter().any(|a| a == "--bandeja") {
            return;
        }
        JANELA.with(|j| {
            if let Some(ui) = j.borrow().as_ref().and_then(|w| w.upgrade()) {
                mostrar(&ui);
            }
        });
    }) {
        return Ok(());
    }
    toast::registrar();
    let ui = App::new()?;
    fluent::maktub!(ui);
    JANELA.with(|j| *j.borrow_mut() = Some(ui.as_weak()));

    let (saved, aviso, pode_gravar) = dados::abrir(&data_path(), tempo::agora());
    let geral = ui.global::<Geral>();
    // Página inicial opcional (útil para atalhos): RELOGIO_PAGINA=0..6 (5 = Tema, 6 = Ajustes)
    if let Some(p) = std::env::var("RELOGIO_PAGINA").ok().and_then(|v| v.parse::<i32>().ok()) {
        geral.set_page(p.clamp(0, 6));
    }
    let f = ui.global::<Foco>();
    f.set_total(saved.focus_total);
    f.set_pular(saved.focus_skip);
    f.set_periodo(saved.focus_minutes);
    f.set_pausa(saved.focus_break);
    f.set_meta(saved.focus_goal as i32);
    f.set_fins_de_semana(saved.focus_weekends);

    let sounds = sound::available();
    let som = |i: i32| i.clamp(-1, sounds.len() as i32 - 1) + 1;
    f.set_som_fim(som(saved.focus_sound_end));
    f.set_som_intervalo(som(saved.focus_sound_break));
    geral.set_sons(textos(sounds.iter().map(|s| s.0.clone())));
    geral.set_sons_ou_nenhum(textos(std::iter::once("Nenhum".to_string()).chain(sounds.iter().map(|s| s.0.clone()))));

    let hoje = tempo::agora().date_naive();
    let st: Shared = Rc::new(RefCell::new(State::novo(saved, pode_gravar, sounds, hoje)));
    pintar(&ui, &mut st.borrow_mut());
    if let Some(a) = aviso {
        avisar(&ui, &a);
    }

    // Liga um callback que mexe no estado; depois grava se precisar e atualiza a tela.
    macro_rules! on {
        ($g:ty, $cb:ident, |$ui:ident, $st:ident $(, $a:ident : $t:ty)*| $corpo:expr) => {{
            let (w, s) = (ui.as_weak(), st.clone());
            ui.global::<$g>().$cb(move |$($a: $t),*| {
                let ($ui, mut guarda) = match (w.upgrade(), s.try_borrow_mut()) {
                    (Some(u), Ok(g)) => (u, g),
                    _ => return,
                };
                let $st = &mut *guarda;
                $corpo;
                if $st.sujo {
                    save($st, &$ui);
                }
                pintar(&$ui, $st);
            });
        }};
    }

    // ---- Temporizadores ----
    fn no_timer(st: &mut State, i: Option<usize>, f: impl FnOnce(&mut Temporizador)) {
        if let Some(t) = i.and_then(|i| st.d.timers.get_mut(i)) {
            f(t);
            st.sujo = true;
        }
    }
    fn em_destaque(st: &State) -> Option<usize> {
        st.d.timers.iter().position(|t| t.id == st.destaque)
    }
    on!(Temp, on_alternar, |ui, st, i: i32| no_timer(st, usize::try_from(i).ok(), |t| t.alternar(tempo::ms())));
    on!(Temp, on_zerar, |ui, st, i: i32| no_timer(st, usize::try_from(i).ok(), |t| t.zerar()));
    on!(Temp, on_alternar_destaque, |ui, st| no_timer(st, em_destaque(st), |t| t.alternar(tempo::ms())));
    on!(Temp, on_zerar_destaque, |ui, st| no_timer(st, em_destaque(st), |t| t.zerar()));
    on!(Temp, on_remover, |ui, st, i: i32| {
        if (i as usize) < st.d.timers.len() {
            let t = st.d.timers.remove(i as usize);
            st.fila.esquecer(Alvo::Temporizador(t.id));
            st.sujo = true;
        }
    });
    on!(Temp, on_abrir, |ui, st, i: i32| {
        let g = ui.global::<Temp>();
        let t = usize::try_from(i).ok().and_then(|i| st.d.timers.get(i));
        let s = t.map_or(15 * 60, |t| t.total_ms / 1000);
        g.set_indice(if t.is_some() { i } else { -1 });
        g.set_nome(t.map_or("Temporizador", |t| t.name.as_str()).into());
        g.set_h((s / 3600) as i32);
        g.set_m((s / 60 % 60) as i32);
        g.set_s((s % 60) as i32);
        g.set_dialogo(true);
    });
    on!(Temp, on_salvar, |ui, st| {
        let g = ui.global::<Temp>();
        let total = (g.get_h().max(0) * 3600 + g.get_m().max(0) * 60 + g.get_s().max(0)) as u64;
        if total == 0 {
            avisar(&ui, "Escolha um tempo maior que zero.");
        } else {
            let nome = g.get_nome();
            let nome = if nome.trim().is_empty() { "Temporizador" } else { nome.trim() };
            match usize::try_from(g.get_indice()).ok().and_then(|i| st.d.timers.get_mut(i)) {
                Some(t) => {
                    t.name = nome.into();
                    // Trocar só o nome não mexe na contagem.
                    if t.total_ms != total * 1000 {
                        t.total_ms = total * 1000;
                        t.zerar();
                    }
                }
                None => {
                    let mut t = Temporizador::novo(nome, total);
                    t.id = st.id();
                    st.d.timers.push(t);
                }
            }
            st.sujo = true;
            g.set_dialogo(false);
        }
    });

    // ---- Alarmes ----
    on!(Alarmes, on_ligar, |ui, st, i: i32, on: bool| {
        if let Some(a) = st.d.alarms.get_mut(i as usize) {
            a.enabled = on;
            a.snooze_until = None;
            st.sujo = true;
        }
    });
    on!(Alarmes, on_remover, |ui, st, i: i32| {
        if (i as usize) < st.d.alarms.len() {
            let a = st.d.alarms.remove(i as usize);
            st.fila.esquecer(Alvo::Alarme(a.id));
            st.sujo = true;
        }
    });
    on!(Alarmes, on_abrir, |ui, st, i: i32| {
        let g = ui.global::<Alarmes>();
        let a = usize::try_from(i).ok().and_then(|i| st.d.alarms.get(i));
        g.set_indice(if a.is_some() { i } else { -1 });
        g.set_h(a.map_or(7, |a| a.hour as i32));
        g.set_m(a.map_or(0, |a| a.minute as i32));
        g.set_nome(a.map_or("Alarme", |a| a.name.as_str()).into());
        g.set_dias(ModelRc::new(VecModel::from(a.map_or([false, true, true, true, true, true, false], |a| a.days).to_vec())));
        g.set_som(a.map_or(0, |a| a.sound.min(st.sounds.len().saturating_sub(1)) as i32));
        let min = a.map_or(10, |a| a.soneca);
        // Um valor de fora da lista (arquivo editado) vira o mais próximo.
        g.set_soneca((0..SONECAS.len()).min_by_key(|k| SONECAS[*k].abs_diff(min)).unwrap_or(0) as i32);
        g.set_dialogo(true);
    });
    on!(Alarmes, on_salvar, |ui, st| {
        let g = ui.global::<Alarmes>();
        let (nome, dias, i) = (g.get_nome(), g.get_dias(), usize::try_from(g.get_indice()).ok().filter(|i| *i < st.d.alarms.len()));
        let novo = Alarme {
            id: match i {
                Some(i) => st.d.alarms[i].id,
                None => st.id(),
            },
            hour: g.get_h().clamp(0, 23) as u32,
            minute: g.get_m().clamp(0, 59) as u32,
            name: if nome.trim().is_empty() { "Alarme".into() } else { nome.trim().into() },
            days: std::array::from_fn(|k| dias.row_data(k).unwrap_or(false)),
            enabled: true,
            sound: g.get_som().max(0) as usize,
            soneca: SONECAS[g.get_soneca().clamp(0, SONECAS.len() as i32 - 1) as usize],
            snooze_until: None,
        };
        match i {
            Some(i) => st.d.alarms[i] = novo,
            None => st.d.alarms.push(novo),
        }
        st.d.alarms.sort_by_key(|a| (a.hour, a.minute));
        st.sujo = true;
        g.set_dialogo(false);
        tema::evento(Fundo::Ok);
    });

    // ---- Cronômetro ----
    on!(Cron, on_alternar, |ui, st| {
        st.d.stopwatch.alternar(tempo::ms());
        st.sujo = true;
    });
    on!(Cron, on_volta, |ui, st| {
        if st.d.stopwatch.started_ms.is_some() {
            let t = st.d.stopwatch.total(tempo::ms());
            st.d.stopwatch.laps.push(t);
            st.sujo = true;
        }
    });
    on!(Cron, on_zerar, |ui, st| {
        st.d.stopwatch = Default::default();
        st.sujo = true;
    });
    on!(Cron, on_copiar, |ui, st| {
        if !st.d.stopwatch.laps.is_empty() {
            avisar(&ui, if copiar(texto_voltas(&st.d.stopwatch)) { "Voltas copiadas." } else { "Não consegui copiar." });
        }
    });

    // ---- Foco ----
    on!(Foco, on_mudou, |ui, st| {
        let g = ui.global::<Foco>();
        let d = &mut st.d;
        d.focus_total = g.get_total();
        d.focus_skip = g.get_pular();
        d.focus_minutes = g.get_periodo();
        d.focus_break = g.get_pausa();
        d.focus_goal = g.get_meta().max(5) as u32;
        d.focus_weekends = g.get_fins_de_semana();
        d.focus_sound_end = g.get_som_fim() - 1;
        d.focus_sound_break = g.get_som_intervalo() - 1;
        // A meta nova já vale para hoje.
        if let Some(h) = d.focus_history.get_mut(&tempo::agora().date_naive()) {
            h.meta = d.focus_goal;
        }
        st.sujo = true;
    });
    fn iniciar(st: &mut State) {
        st.d.focus_session = Some(foco::Sessao::nova(st.plano(), st.d.focus_task, tempo::ms()));
        st.sujo = true;
    }
    on!(Foco, on_iniciar, |ui, st| iniciar(st));
    on!(Foco, on_alternar, |ui, st| match &mut st.d.focus_session {
        Some(s) => {
            s.avancar(tempo::ms(), st.d.focus_goal, &mut st.d.focus_history);
            s.pausar(tempo::ms());
            st.sujo = true;
        }
        None => iniciar(st),
    });
    on!(Foco, on_parar, |ui, st| {
        // O foco feito até aqui conta no dia.
        if let Some(mut s) = st.d.focus_session.take() {
            s.avancar(tempo::ms(), st.d.focus_goal, &mut st.d.focus_history);
            st.sujo = true;
        }
    });
    on!(Foco, on_pular_intervalo, |ui, st| {
        if let Some(s) = &mut st.d.focus_session {
            st.sujo |= s.pular_intervalo();
        }
    });
    on!(Foco, on_tarefa_nova, |ui, st, t: SharedString| {
        let t: String = t.trim().chars().take(300).collect();
        if !t.is_empty() {
            let id = st.d.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            st.d.tasks.push(foco::Tarefa { id, texto: t, feita: false });
            st.sujo = true;
        }
    });
    on!(Foco, on_tarefa_feita, |ui, st, i: i32| {
        if let Some(t) = st.d.tasks.get_mut(i as usize) {
            t.feita = !t.feita;
            if t.feita && st.d.focus_task == Some(t.id) {
                st.d.focus_task = None;
            }
            st.sujo = true;
        }
    });
    on!(Foco, on_tarefa_escolher, |ui, st, i: i32| {
        if let Some(t) = st.d.tasks.get(i as usize) {
            let atual = st.tarefa().map(|x| x.id);
            let nova = (atual != Some(t.id)).then_some(t.id);
            st.d.focus_task = nova;
            if let Some(s) = &mut st.d.focus_session {
                s.tarefa = nova;
            }
            st.sujo = true;
        }
    });
    on!(Foco, on_tarefa_remover, |ui, st, i: i32| {
        if (i as usize) < st.d.tasks.len() {
            let t = st.d.tasks.remove(i as usize);
            if st.d.focus_task == Some(t.id) {
                st.d.focus_task = None;
            }
            st.sujo = true;
        }
    });

    // ---- Relógio mundial ----
    on!(Mundo, on_mapa_largura, |ui, st, w: f32| st.mapa_w = w.max(1.0));
    on!(Mundo, on_remover, |ui, st, i: i32| {
        // A linha 0 é a hora local. O índice é o das cidades conhecidas.
        let id = st.d.cities.iter().filter(|c| mundo::cidade(c).is_some()).nth((i - 1).max(0) as usize).cloned();
        if let Some(id) = id.filter(|_| i >= 1) {
            st.d.cities.retain(|c| *c != id);
            st.sujo = true;
        }
    });
    fn achar(ui: &App, st: &mut State, t: &str) {
        st.achadas = mundo::buscar(t);
        let g = ui.global::<Mundo>();
        g.set_achadas(textos(st.achadas.iter().map(|c| c.nome.clone())));
        g.set_escolhida(0);
    }
    on!(Mundo, on_abrir, |ui, st| {
        ui.global::<Mundo>().set_busca("".into());
        achar(&ui, st, "");
        ui.global::<Mundo>().set_dialogo(true);
    });
    on!(Mundo, on_buscar, |ui, st, t: SharedString| achar(&ui, st, &t));
    on!(Mundo, on_adicionar, |ui, st| {
        let g = ui.global::<Mundo>();
        if let Some(c) = st.achadas.get(g.get_escolhida().max(0) as usize) {
            if st.d.cities.contains(&c.id) {
                avisar(&ui, "Essa cidade já está na lista.");
            } else {
                st.d.cities.push(c.id.clone());
                st.sujo = true;
            }
            g.set_dialogo(false);
        }
    });
    fn agora_na_linha(ui: &App, st: &mut State) {
        let n = tempo::agora();
        st.dia = n.date_naive();
        st.minuto = (n.hour() * 60 + n.minute()) as i32;
        ui.global::<Mundo>().set_minuto(st.minuto as f32);
    }
    on!(Mundo, on_mudou_comparar, |ui, st| agora_na_linha(&ui, st));
    on!(Mundo, on_mudar_dia, |ui, st, d: i32| match d {
        0 => agora_na_linha(&ui, st),
        d => st.dia = st.dia.checked_add_signed(chrono::Duration::days(d as i64)).unwrap_or(st.dia),
    });
    on!(Mundo, on_mudou_minuto, |ui, st| st.minuto = (ui.global::<Mundo>().get_minuto() / 15.0).round() as i32 * 15);

    // ---- Toque ----
    on!(Geral, on_ring_dismiss, |ui, st| {
        if let Some(Alvo::Temporizador(id)) = st.fila.atual.as_ref().map(|a| a.alvo) {
            if let Some(t) = st.d.timers.iter_mut().find(|t| t.id == id && t.finished) {
                t.zerar();
                st.sujo = true;
            }
        }
        stop_ring(&ui, st);
    });
    on!(Geral, on_ring_snooze, |ui, st| {
        soneca(st, tempo::agora());
        stop_ring(&ui, st);
    });
    on!(Geral, on_ouvir, |ui, st, i: i32| {
        let mesmo = st.ouvindo.is_some_and(|(k, _)| k as i32 == i);
        parar_de_ouvir(&ui, st);
        // Durante um toque, o som do alarme manda.
        if let Some((_, p)) = usize::try_from(i).ok().and_then(|i| st.sounds.get(i)).filter(|_| !mesmo && st.fila.atual.is_none()) {
            sound::play_once(p);
            st.ouvindo = Some((i as usize, Instant::now() + sound::duracao(p)));
            ui.global::<Geral>().set_ouvindo(i);
        }
    });

    // ---- Miniatura e tela cheia ----
    let normal = Rc::new(std::cell::Cell::new(None));
    let n = normal.clone();
    on!(Geral, on_destacar, |ui, st, modo: i32, alvo: i32, i: i32| destacar(&ui, st, &n, modo, alvo, i));
    on!(Geral, on_voltar, |ui, st| destacar(&ui, st, &normal, 0, 0, -1));

    // ---- Bandeja: o app segue rodando com a janela fechada, para os alarmes tocarem ----
    let marca = fluent::data_dir("relogio").join("autoinicio-definido");
    if !marca.exists() {
        bandeja::definir_autoinicio(true);
        let _ = std::fs::write(&marca, b"1");
    } else if bandeja::autoinicio_ativo() {
        // Mantém o caminho do executável em dia (ex.: depois de mover ou atualizar).
        bandeja::definir_autoinicio(true);
    }
    geral.set_autoinicio(bandeja::autoinicio_ativo());
    let tray = Rc::new(bandeja::Bandeja::criar());
    let (w, t) = (ui.as_weak(), tray.clone());
    let mudar_autoinicio = Rc::new(move |on: bool| {
        bandeja::definir_autoinicio(on);
        let ficou = bandeja::autoinicio_ativo();
        if let Some(b) = t.as_ref() {
            b.marcar_autoinicio(ficou);
        }
        if let Some(ui) = w.upgrade() {
            ui.global::<Geral>().set_autoinicio(ficou);
            if ficou != on {
                avisar(&ui, "O Windows não deixou mudar essa opção.");
            }
        }
    });
    let m = mudar_autoinicio.clone();
    geral.on_mudar_autoinicio(move |on| m(on));

    let w = ui.as_weak();
    ui.on_tecla(move |t, ctrl, alt| w.upgrade().is_some_and(|ui| tecla(&ui, &t, ctrl, alt)));

    // Tique: 50 ms com o cronômetro à vista, para ficar fluido; mais devagar no resto.
    let timer = Rc::new(slint::Timer::default());
    let (w, s, t, eu) = (ui.as_weak(), st.clone(), tray.clone(), Rc::downgrade(&timer));
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(50), move || {
        let Some(ui) = w.upgrade() else { return };
        for acao in t.as_ref().as_ref().map(|b| b.acoes()).unwrap_or_default() {
            match acao {
                bandeja::Acao::Abrir => mostrar(&ui),
                bandeja::Acao::Autoinicio(on) => mudar_autoinicio(on),
                bandeja::Acao::Sair => {
                    sound::stop();
                    if let Ok(mut st) = s.try_borrow_mut() {
                        if let Some(t) = st.toast.take() {
                            t.esconder();
                        }
                        save(&mut st, &ui);
                    }
                    let _ = slint::quit_event_loop();
                }
            }
        }
        // Botões do toast (chegam de outra thread e ficam numa fila).
        let eventos = s.try_borrow().ok().and_then(|st| st.toast.as_ref().map(|t| t.eventos())).unwrap_or_default();
        for e in eventos {
            match e {
                toast::Evento::Abrir => mostrar(&ui),
                toast::Evento::Soneca => ui.global::<Geral>().invoke_ring_snooze(),
                toast::Evento::Ignorar => ui.global::<Geral>().invoke_ring_dismiss(),
                toast::Evento::Falhou => {
                    if let Ok(mut st) = s.try_borrow_mut() {
                        st.toast = None;
                    }
                    mostrar(&ui);
                }
            }
        }
        if let Ok(mut st) = s.try_borrow_mut() {
            tick(&ui, &mut st);
            let g = ui.global::<Geral>();
            let fluido = ui.window().is_visible() && st.d.stopwatch.started_ms.is_some() && (g.get_page() == 3 || g.get_destaque() != 0);
            let alvo = Duration::from_millis(if fluido { 50 } else { 200 });
            if let Some(t) = eu.upgrade().filter(|t| t.interval() != alvo) {
                t.set_interval(alvo);
            }
        }
    });

    let (w, s, tem_bandeja) = (ui.as_weak(), st.clone(), tray.is_some());
    ui.window().on_close_requested(move || {
        if let (Some(ui), Ok(mut st)) = (w.upgrade(), s.try_borrow_mut()) {
            parar_de_ouvir(&ui, &mut st);
            while st.fila.atual.is_some() {
                stop_ring(&ui, &mut st);
            }
            save(&mut st, &ui);
        }
        if !tem_bandeja {
            let _ = slint::quit_event_loop();
        }
        slint::CloseRequestResponse::HideWindow
    });

    // "--bandeja" (usado ao iniciar com o Windows) começa só com o ícone.
    let so_bandeja = tray.is_some() && std::env::args().any(|a| a == "--bandeja");
    if !so_bandeja {
        ui.show()?;
        fluent::style(&ui, fluent::Backdrop::Mica);
    }
    slint::run_event_loop_until_quit()?;
    drop(timer);
    drop(tray);
    Ok(())
}

/// Atalhos. Devolve `true` se a tecla foi usada.
fn tecla(ui: &App, t: &str, ctrl: bool, alt: bool) -> bool {
    let e = |k: Key| t.chars().eq(std::iter::once(char::from(k)));
    let (g, cron, f, temp) = (ui.global::<Geral>(), ui.global::<Cron>(), ui.global::<Foco>(), ui.global::<Temp>());
    if temp.get_dialogo() || ui.global::<Alarmes>().get_dialogo() || ui.global::<Mundo>().get_dialogo() || g.get_ringing() {
        return false;
    }
    let em = g.get_destaque();
    let tela = if em != 0 { g.get_alvo() } else { g.get_page() };
    // O que dá para destacar na página aberta: nos temporizadores, o que está contando.
    let alvo = match tela {
        0 | 3 => Some((tela, -1)),
        1 => (0..temp.get_lista().row_count()).find(|i| temp.get_lista().row_data(*i).is_some_and(|r| r.running)).map(|i| (1, i as i32)),
        _ => None,
    };
    if alt {
        if e(Key::DownArrow) && em == 1 {
            g.invoke_voltar();
        } else if let (true, Some((a, i)), 0) = (e(Key::UpArrow), alvo, em) {
            g.invoke_destacar(1, a, i);
        } else {
            return false;
        }
        return true;
    }
    if ctrl {
        match t.to_lowercase().as_str() {
            n @ ("1" | "2" | "3" | "4" | "5") if em == 0 => g.set_page(n.parse::<i32>().unwrap_or(1) - 1),
            "n" if em == 0 => match tela {
                1 => temp.invoke_abrir(-1),
                2 => ui.global::<Alarmes>().invoke_abrir(-1),
                4 => ui.global::<Mundo>().invoke_abrir(),
                _ => return false,
            },
            "r" => match tela {
                0 => f.invoke_parar(),
                1 if em != 0 => temp.invoke_zerar_destaque(),
                3 => cron.invoke_zerar(),
                _ => return false,
            },
            "c" if tela == 3 => cron.invoke_copiar(),
            _ => return false,
        }
        return true;
    }
    if e(Key::F11) {
        match (em, alvo) {
            (2, _) => g.invoke_voltar(),
            (1, _) => g.invoke_destacar(2, tela, -1),
            (_, Some((a, i))) => g.invoke_destacar(2, a, i),
            _ => return false,
        }
    } else if e(Key::Escape) && em != 0 {
        g.invoke_voltar();
    } else if t == " " {
        match tela {
            0 => f.invoke_alternar(),
            1 if em != 0 => temp.invoke_alternar_destaque(),
            3 => cron.invoke_alternar(),
            _ => return false,
        }
    } else if t.eq_ignore_ascii_case("l") && tela == 3 {
        cron.invoke_volta();
    } else {
        return false;
    }
    true
}

#[cfg(test)]
mod testes {
    use super::*;
    use chrono::TimeZone;

    fn t(s: &str) -> DateTime<Local> {
        Local.from_local_datetime(&s.parse::<chrono::NaiveDateTime>().unwrap()).earliest().unwrap()
    }

    fn estado() -> State {
        State::novo(Dados::default(), false, vec![], "2026-12-23".parse().unwrap())
    }

    #[test]
    fn dois_alarmes_e_um_temporizador_juntos() {
        let mut st = estado();
        let mut a = st.d.alarms[0].clone();
        (a.enabled, a.soneca) = (true, 0);
        let mut b = a.clone();
        (b.id, b.soneca) = (st.id(), 20);
        st.d.alarms = vec![a, b];
        let i = t("2026-12-23T06:59:00");
        st.d.timers[0].alternar(i.timestamp_millis());
        assert!(conferir(&mut st, i.timestamp_millis(), i).is_empty());
        let j = t("2026-12-23T07:00:00");
        let v = conferir(&mut st, j.timestamp_millis(), j);
        assert_eq!(v.len(), 3);
        let comecam: Vec<bool> = v.into_iter().map(|a| st.fila.chegou(a)).collect();
        assert_eq!(comecam, [true, false, false]);
        // Soneca desligada não adia; a de 20 min adia 20.
        soneca(&mut st, j);
        assert!(st.d.alarms[0].snooze_until.is_none());
        assert!(st.fila.proximo());
        soneca(&mut st, j);
        assert_eq!(st.d.alarms[1].snooze_until, Some(t("2026-12-23T07:20:00")));
        assert!(st.fila.proximo());
        assert_eq!(st.fila.atual.as_ref().unwrap().titulo, "Temporizador concluído");
        assert!(!st.fila.proximo());
        let k = t("2026-12-23T07:20:00");
        assert_eq!(conferir(&mut st, k.timestamp_millis(), k).len(), 1);
    }

    #[test]
    fn temporizador_que_acabou_com_o_app_fechado() {
        let mut st = estado();
        let i = t("2026-12-23T10:00:00").timestamp_millis();
        st.d.timers[0].alternar(i); // 1 min
        st.d.timers[1].alternar(i - 5 * ATRASO_MAX); // 3 min, há 5 horas
        let j = t("2026-12-23T10:30:00");
        let v = conferir(&mut st, j.timestamp_millis(), j);
        assert_eq!(v.len(), 1);
        assert!(st.d.timers[0].finished && st.d.timers[1].finished);
    }

    #[test]
    fn foco_avisa_com_o_som_de_cada_fim() {
        let mut st = estado();
        (st.d.focus_total, st.d.focus_sound_end, st.d.focus_sound_break) = (60, 4, -1);
        let i = t("2026-12-23T10:00:00");
        st.d.focus_session = Some(foco::Sessao::nova(st.plano(), None, i.timestamp_millis()));
        let em = |st: &mut State, m: i64| {
            let n = i + chrono::Duration::minutes(m);
            conferir(st, n.timestamp_millis(), n).into_iter().map(|a| (a.titulo, a.som)).collect::<Vec<_>>()
        };
        assert_eq!(em(&mut st, 25), [("Hora do intervalo".to_string(), Some(4))]);
        assert_eq!(em(&mut st, 30), [("Fim do intervalo".to_string(), None)]);
        assert_eq!(em(&mut st, 60), [("Sessão de foco concluída".to_string(), Some(4))]);
        assert!(st.d.focus_session.is_none());
        assert_eq!(foco::minutos(&st.d.focus_history, "2026-12-23".parse().unwrap()), 55);
    }

    #[test]
    fn textos_das_telas() {
        assert_eq!(hms(59_001), "01:00");
        assert_eq!(hms(3_600_000), "01:00:00");
        assert_eq!(hms_exact(3_661_230), "01:01:01,23");
        assert_eq!(total_label(3_661_000), "1 h 1 min 1 s");
        assert_eq!(days_label(&[false; 7]), "Somente uma vez");
        assert_eq!(days_label(&[true, false, false, true, false, false, false]), "dom, qua");
        let c = dados::Cronometro { elapsed_ms: 0, started_ms: None, laps: vec![1000, 2500, 3000] };
        assert_eq!(texto_voltas(&c), "Volta\tTempo\tTotal\r\n1\t00:00:01,00\t00:00:01,00\r\n2\t00:00:01,50\t00:00:02,50\r\n3\t00:00:00,50\t00:00:03,00\r\n");
        assert_eq!(lap_rows(&c).iter().map(|l| (l.index, l.tag)).collect::<Vec<_>>(), [(3, 1), (2, 2), (1, 0)]);
        assert!(copiar("x".into())); // de mentira nos testes
    }

    #[test]
    fn rotulos_do_mapa_nao_se_cobrem() {
        let v: Vec<_> = ["São Paulo, Brasil", "Rio de Janeiro, Brasil", "Tóquio, Japão", "Auckland, Nova Zelândia"].iter().filter_map(|c| mundo::cidade(c)).collect();
        let p = pontos(&v, t("2026-12-23T12:00:00").with_timezone(&Utc), 600.0);
        assert!(p[0].rotulo || p[1].rotulo);
        assert!(p[3].esquerda);
    }
}
