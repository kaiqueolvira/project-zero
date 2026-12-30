#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Clima no visual Maktub. Previsão do Open-Meteo, sem conta e sem saber onde a pessoa está.

mod api;
mod ceu;
mod dados;
mod tela;

use api::{Ar, Cidade, Previsao};
use ceu::Vento;
use chrono::TimeZone;
use dados::{Dados, Guardado};
use slint::{ComponentHandle, ModelRc, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

slint::include_modules!();

/// Com o app aberto, a previsão se renova sozinha neste intervalo.
const RENOVAR: i64 = 30 * 60;

struct Aberta {
    p: Previsao,
    ar: Option<Ar>,
    quando: i64,
}

struct Estado {
    d: Dados,
    atual: Option<usize>,
    aberta: Option<Aberta>,
    /// Temperatura e desenho de cada cidade, da última previsão guardada.
    resumos: Vec<(String, Option<f64>, i32)>,
    achadas: Vec<Cidade>,
    /// Só a resposta do último pedido vale.
    vez: u64,
    vez_busca: u64,
    tentou: i64,
    espera: Timer,
    aviso: Timer,
    relogio: Timer,
}

thread_local!(static E: RefCell<Option<Rc<RefCell<Estado>>>> = const { RefCell::new(None) });

fn estado() -> Rc<RefCell<Estado>> {
    E.with(|e| e.borrow().clone().expect("estado criado no começo"))
}

fn utc() -> i64 {
    // Relógio parado nos testes de tela, para os prints saírem iguais.
    if fluent::em_teste() && let Some(t) = std::env::var("CLIMA_AGORA").ok().and_then(|t| t.parse().ok()) {
        return t;
    }
    chrono::Utc::now().timestamp()
}

fn modelo<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

fn avisar(ui: &App, t: &str) {
    ui.set_aviso(t.into());
    ui.set_aviso_visivel(true);
    let w = ui.as_weak();
    estado().borrow().aviso.start(TimerMode::SingleShot, Duration::from_secs(5), move || {
        if let Some(ui) = w.upgrade() {
            ui.set_aviso_visivel(false);
        }
    });
}

fn gravar(ui: &App) {
    let r = estado().borrow().d.gravar();
    if let Err(m) = r {
        avisar(ui, &m);
    }
}

fn abrir_guardado(c: &Cidade) -> Option<Aberta> {
    let g = dados::guardado(c)?;
    Some(Aberta { p: Previsao::ler(&g.previsao).ok()?, ar: api::ler_ar(&g.ar), quando: g.quando })
}

fn resumir(c: &Cidade, a: Option<&Aberta>) -> (String, Option<f64>, i32) {
    let Some(a) = a else { return (c.chave(), None, 10) };
    let (la, agora) = (tela::agora_la(&a.p, utc()), &a.p.current);
    (c.chave(), agora.temperature_2m, tela::resumo(&a.p, Default::default(), la).desenho)
}

fn cidades(ui: &App) {
    let e = estado();
    let e = e.borrow();
    let v = e.d.cidades.iter().map(|c| {
        let r = e.resumos.iter().find(|r| r.0 == c.chave());
        CidadeV { nome: c.nome.as_str().into(), lugar: c.lugar.as_str().into(), temp: r.map_or(String::new(), |r| if r.1.is_some() { e.d.unidades.temp(r.1) } else { String::new() }).into(), desenho: r.map_or(10, |r| r.2) }
    });
    ui.set_cidades(modelo(v.collect()));
    ui.set_atual(e.atual.map_or(-1, |i| i as i32));
}

/// Passa a previsão aberta para a tela.
fn mostrar(ui: &App) {
    let e = estado();
    let e = e.borrow();
    let c = e.atual.and_then(|i| e.d.cidades.get(i));
    ui.set_cidade(c.map_or("", |c| &c.nome).into());
    ui.set_lugar(c.map_or("", |c| &c.lugar).into());
    let Some(a) = &e.aberta else {
        ui.set_tem(false);
        ui.set_idade("".into());
        return;
    };
    let (agora, u) = (utc(), e.d.unidades);
    let la = tela::agora_la(&a.p, agora);
    let r = tela::resumo(&a.p, u, la);
    ui.set_temp(r.temp.into());
    ui.set_sensacao(r.sensacao.into());
    ui.set_desenho(r.desenho);
    ui.set_tempo(r.tempo.into());
    ui.set_maxmin(r.maxmin.into());
    ui.set_chuva_aviso(r.aviso.into());
    let dias = tela::dias(&a.p, u, la);
    if ui.get_dia() < 0 || ui.get_dia() as usize >= dias.len() {
        ui.set_dia(0);
    }
    ui.set_dias(modelo(dias.into_iter().map(|d| Dia { nome: d.nome.into(), data: d.data.into(), desenho: d.desenho, tempo: d.tempo.into(), maxi: d.max.into(), mini: d.min.into(), chuva: d.chuva.into(), ini: d.ini, fim: d.fim }).collect()));
    let horas = tela::horas(&a.p, u, la, ui.get_dia() as usize);
    ui.set_horas(modelo(horas.into_iter().map(|h| Hora { hora: h.hora.into(), desenho: h.desenho, tempo: h.tempo.into(), temp: h.temp.into(), chuva: h.chuva.into(), vento: h.vento.into(), alt: h.alt }).collect()));
    ui.set_cartoes(modelo(tela::cartoes(&a.p, a.ar.as_ref(), u, la, agora).into_iter().map(|c| Cartao { qual: c.qual, titulo: c.titulo.into(), valor: c.valor.into(), nota: c.nota.into(), barra: c.barra }).collect()));
    let q = chrono::Local.timestamp_opt(a.quando, 0).single().unwrap_or_default();
    ui.set_idade(tela::idade(a.quando, agora, q.format("%H:%M").to_string(), q.format("%d/%m").to_string()).into());
    ui.set_tem(true);
}

fn escolher(ui: &App, i: usize) {
    {
        let e = estado();
        let mut e = e.borrow_mut();
        let Some(c) = e.d.cidades.get(i).cloned() else { return };
        e.atual = Some(i);
        e.aberta = abrir_guardado(&c);
        e.tentou = 0;
    }
    ui.set_erro("".into());
    ui.set_dia(0);
    cidades(ui);
    mostrar(ui);
    let velha = estado().borrow().aberta.as_ref().is_none_or(|a| utc() - a.quando > RENOVAR);
    if velha {
        atualizar(ui);
    } else {
        // Um pedido anterior, de outra cidade, não deve mudar esta tela.
        estado().borrow_mut().vez += 1;
        ui.set_baixando(false);
    }
}

fn atualizar(ui: &App) {
    let (c, vez) = {
        let e = estado();
        let mut e = e.borrow_mut();
        let Some(c) = e.atual.and_then(|i| e.d.cidades.get(i)).cloned() else { return };
        e.vez += 1;
        e.tentou = utc();
        (c, e.vez)
    };
    ui.set_baixando(true);
    let w = ui.as_weak();
    std::thread::spawn(move || {
        let r = api::baixar(&c);
        let g = r.map(|(previsao, ar)| Guardado { quando: utc(), previsao, ar });
        let gravou = g.as_ref().ok().and_then(|g| dados::guardar(&c, g).err());
        let _ = w.upgrade_in_event_loop(move |ui| {
            let e = estado();
            if let Ok(g) = &g
                && let Ok(p) = Previsao::ler(&g.previsao)
            {
                let a = Aberta { p, ar: api::ler_ar(&g.ar), quando: g.quando };
                let r = resumir(&c, Some(&a));
                let mut e = e.borrow_mut();
                e.resumos.retain(|x| x.0 != r.0);
                e.resumos.push(r);
                if e.vez == vez {
                    e.aberta = Some(a);
                }
            }
            if e.borrow().vez == vez {
                ui.set_baixando(false);
                ui.set_erro(g.err().unwrap_or_default().into());
                mostrar(&ui);
            }
            cidades(&ui);
            if let Some(m) = gravou {
                avisar(&ui, &m);
            }
        });
    });
}

/// Espera a pessoa parar de digitar e procura.
fn procurar(ui: &App, ja: bool) {
    let q = ui.get_busca().trim().to_string();
    let e = estado();
    let vez = {
        let mut e = e.borrow_mut();
        e.vez_busca += 1;
        e.espera.stop();
        e.vez_busca
    };
    if q.chars().count() < 2 {
        e.borrow_mut().achadas.clear();
        ui.set_achadas(ModelRc::default());
        ui.set_recado("".into());
        return;
    }
    ui.set_recado("Procurando…".into());
    let w = ui.as_weak();
    let pedir = move || {
        let (w, q) = (w.clone(), q.clone());
        std::thread::spawn(move || {
            let r = api::buscar(&q);
            let _ = w.upgrade_in_event_loop(move |ui| {
                let e = estado();
                if e.borrow().vez_busca != vez {
                    return;
                }
                let (v, recado) = match r {
                    Ok(v) if v.is_empty() => (v, "Nenhuma cidade com esse nome.".into()),
                    Ok(v) => (v, String::new()),
                    Err(m) => (vec![], m),
                };
                ui.set_achadas(modelo(v.iter().map(|c| CidadeV { nome: c.nome.as_str().into(), lugar: c.lugar.as_str().into(), ..Default::default() }).collect()));
                ui.set_recado(recado.into());
                e.borrow_mut().achadas = v;
            });
        });
    };
    if ja {
        pedir();
    } else {
        e.borrow().espera.start(TimerMode::SingleShot, Duration::from_millis(500), pedir);
    }
}

fn abrir_site() -> Result<(), String> {
    if fluent::em_teste() {
        return Err("No modo de teste nada é aberto.".into());
    }
    use windows::core::{PCWSTR, w};
    let r = unsafe { windows::Win32::UI::Shell::ShellExecuteW(None, w!("open"), w!("https://open-meteo.com/"), PCWSTR::null(), PCWSTR::null(), windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL) };
    if r.0 as isize > 32 { Ok(()) } else { Err("Não deu para abrir o navegador.".into()) }
}

fn main() -> Result<(), slint::PlatformError> {
    let d = Dados::ler();
    let ui = App::new()?;
    fluent::maktub!(ui);
    ui.set_grau(i32::from(d.unidades.fahrenheit));
    ui.set_vento(match d.unidades.vento {
        Vento::Kmh => 0,
        Vento::Ms => 1,
        Vento::Mph => 2,
    });
    let resumos = d.cidades.iter().map(|c| resumir(c, abrir_guardado(c).as_ref())).collect();
    let tem = !d.cidades.is_empty();
    E.with(|e| {
        *e.borrow_mut() = Some(Rc::new(RefCell::new(Estado { d, atual: None, aberta: None, resumos, achadas: vec![], vez: 0, vez_busca: 0, tentou: 0, espera: Timer::default(), aviso: Timer::default(), relogio: Timer::default() })))
    });

    macro_rules! liga {
        ($sinal:ident, |$ui:ident $(, $a:ident)*| $corpo:expr) => {{
            let w = ui.as_weak();
            ui.$sinal(move |$($a),*| {
                let Some($ui) = w.upgrade() else { return };
                let $ui = &$ui;
                $corpo
            });
        }};
    }
    liga!(on_procurar, |ui| procurar(ui, false));
    liga!(on_buscar_agora, |ui| procurar(ui, true));
    liga!(on_escolher, |ui, i| escolher(ui, i.max(0) as usize));
    liga!(on_atualizar, |ui| atualizar(ui));
    liga!(on_dia_mudou, |ui| mostrar(ui));
    liga!(on_escolher_achada, |ui, i| {
        let e = estado();
        let r = {
            let mut e = e.borrow_mut();
            let Some(c) = e.achadas.get(i.max(0) as usize).cloned() else { return };
            e.d.juntar(c)
        };
        match r {
            Ok(i) => {
                ui.set_busca("".into());
                procurar(ui, false);
                gravar(ui);
                escolher(ui, i);
            }
            Err(m) => avisar(ui, &m),
        }
    });
    liga!(on_subir, |ui, i| {
        {
            let e = estado();
            let mut e = e.borrow_mut();
            let i = i.max(0) as usize;
            if i >= e.d.cidades.len() {
                return;
            }
            let c = e.d.cidades.remove(i);
            e.d.cidades.insert(0, c);
            e.atual = Some(0);
        }
        gravar(ui);
        cidades(ui);
    });
    liga!(on_tirar, |ui, i| {
        let resta = {
            let e = estado();
            let mut e = e.borrow_mut();
            let i = i.max(0) as usize;
            if i >= e.d.cidades.len() {
                return;
            }
            let c = e.d.cidades.remove(i);
            dados::esquecer(&c);
            e.atual = None;
            e.aberta = None;
            e.vez += 1;
            !e.d.cidades.is_empty()
        };
        gravar(ui);
        ui.set_erro("".into());
        ui.set_baixando(false);
        if resta {
            escolher(ui, 0);
        } else {
            cidades(ui);
            mostrar(ui);
        }
    });
    liga!(on_unidades, |ui| {
        {
            let e = estado();
            let u = &mut e.borrow_mut().d.unidades;
            u.fahrenheit = ui.get_grau() == 1;
            u.vento = [Vento::Kmh, Vento::Ms, Vento::Mph][ui.get_vento().clamp(0, 2) as usize];
        }
        gravar(ui);
        cidades(ui);
        mostrar(ui);
    });
    liga!(on_abrir_fonte, |ui| {
        if let Err(m) = abrir_site() {
            avisar(ui, &m);
        }
    });

    // A cada minuto: acerta "agora" e renova o que passou de meia hora (com o app aberto).
    let w = ui.as_weak();
    estado().borrow().relogio.start(TimerMode::Repeated, Duration::from_secs(60), move || {
        let Some(ui) = w.upgrade() else { return };
        mostrar(&ui);
        let velha = {
            let e = estado();
            let e = e.borrow();
            let t = utc();
            e.atual.is_some() && !ui.get_baixando() && t - e.tentou > RENOVAR && e.aberta.as_ref().is_none_or(|a| t - a.quando > RENOVAR)
        };
        if velha {
            atualizar(&ui);
        }
    });
    if tem {
        escolher(&ui, 0);
    } else {
        cidades(&ui);
    }
    fluent::run(&ui, fluent::Backdrop::Mica)
}
