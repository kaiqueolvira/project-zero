#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Teclado Virtual no visual Maktub: digita na janela em primeiro plano sem roubar o foco dela.

mod campo;
mod config;
mod controle;
mod emojis;
mod envio;
mod figura;
mod gancho;
mod janela;
mod painel;
mod previsao;
mod rotulos;
mod sistema;
mod som;
mod teclas;
mod varredura;

use config::{Config, GATILHOS};
use envio::{Evento, Mods, mandar, toque};
use janela::Borda;
use painel::{Aberto, BOTAO, EMOJI, Painel};
use previsao::{Campo, Previsor, Resposta};
use rotulos::{Estado, Layout};
use slint::{ComponentHandle, Model, ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};
use teclas::{Acao, Formato, Modif, Papel, Tecla, Trava};
use varredura::{Mira, Varredura};

slint::include_modules!();

/// Sugestões entram na varredura e na espera do mouse com números a partir daqui.
const SUGESTAO: usize = 1000;
/// Depois de mandar uma tecla, por quanto tempo ela ainda pode parecer do teclado de verdade.
const NOSSA: Duration = Duration::from_millis(150);

#[derive(Default, Clone, Copy, PartialEq)]
struct Fisico {
    shift: bool,
    ctrl: bool,
    alt: bool,
    altgr: bool,
    win: bool,
}

struct App_ {
    cfg: Config,
    teclas: Vec<Tecla>,
    /// Tecla virtual de cada uma (0 = nenhuma), para acender o que é apertado no teclado físico.
    vks: Vec<u32>,
    fisicas: Vec<bool>,
    modelo: Rc<VecModel<TeclaUi>>,
    layout: Layout,
    formato: Formato,
    decimal: char,
    mods: Mods,
    fisico: Fisico,
    travas: [bool; 3],
    fn_: bool,
    nav: bool,
    esmaecido: bool,
    bloqueada: bool,
    apertada: Option<(usize, u16)>,
    ultima: Instant,
    previsor: Previsor,
    sugestoes: Vec<String>,
    seq: u64,
    perguntar: Sender<u64>,
    varredura: Varredura,
    pairando: Option<(usize, Instant)>,
    repetir: Timer,
    relogio: Timer,
    varrer: Timer,
    /// Leitura do controle de jogo: só anda na varredura, com um botão escolhido.
    jogo: Timer,
    controle: controle::Controle,
    painel: Painel,
    frente: isize,
    passo: u32,
}

type E = Rc<RefCell<App_>>;

thread_local! {
    static TELA: RefCell<Option<(slint::Weak<App>, E)>> = const { RefCell::new(None) };
    static OPCOES: RefCell<Option<Opcoes>> = const { RefCell::new(None) };
}

fn com_tela(f: impl FnOnce(&App, &E)) {
    let alvo = TELA.with_borrow(|t| t.as_ref().and_then(|(w, e)| Some((w.upgrade()?, e.clone()))));
    if let Some((ui, e)) = alvo {
        f(&ui, &e);
    }
}

// ---------------------------------------------------------------- desenho das teclas

/// (texto, número do ícone, nome para leitor de tela) das teclas de nome fixo.
fn cara(nome: &'static str) -> (&'static str, i32, &'static str) {
    match nome {
        "Backspace" => ("", 1, "Apagar"),
        "Enter" => ("", 2, "Enter"),
        "Menu" => ("", 5, "Menu de contexto"),
        "↑" => ("", 6, "Seta para cima"),
        "↓" => ("", 7, "Seta para baixo"),
        "←" => ("", 8, "Seta para a esquerda"),
        "→" => ("", 9, "Seta para a direita"),
        "Espaço" => ("", 0, "Espaço"),
        "Del" => ("Del", 0, "Delete"),
        "Ins" => ("Ins", 0, "Insert"),
        "PgUp" => ("PgUp", 0, "Página para cima"),
        "PgDn" => ("PgDn", 0, "Página para baixo"),
        "PrtSc" => ("PrtSc", 0, "Print Screen"),
        n => (n, 0, n),
    }
}

impl App_ {
    fn estado(&self) -> Estado {
        Estado {
            shift: self.mods.tem(Modif::Shift) || self.fisico.shift,
            caps: self.travas[0],
            altgr: self.mods.tem(Modif::AltGr) || self.fisico.altgr,
        }
    }

    fn remontar(&mut self, ui: &App) {
        self.formato = rotulos::formato(self.layout);
        self.decimal = rotulos::decimal(self.layout);
        let altgr = rotulos::tem_altgr(self.layout);
        let (t, larg) = match self.cfg.desenho {
            _ if self.nav => teclas::navegacao(),
            1 => teclas::toque(self.formato, altgr, false),
            4 => teclas::toque(self.formato, altgr, true),
            2 | 3 => teclas::uma_mao(self.formato, altgr),
            _ => teclas::completo(self.formato, self.cfg.numerico, altgr),
        };
        ui.set_estreito(matches!(self.cfg.desenho, 2 | 3));
        ui.set_troca_layout(rotulos::instalados().len() > 1);
        self.vks = t.iter().map(|k| if k.sc == 0 { 0 } else { rotulos::vk(self.layout, k.sc) }).collect();
        self.fisicas = vec![false; t.len()];
        self.teclas = t;
        self.apertada = None;
        self.pairando = None;
        self.modelo.set_vec(self.teclas.iter().enumerate().map(|(i, _)| self.desenho(i)).collect::<Vec<_>>());
        ui.set_largura(larg);
        ui.set_linhas(self.teclas.iter().map(|k| k.linha + k.h).max().unwrap_or(1) as i32);
        ui.set_layout(format!("{} · {}", self.formato.nome(), rotulos::idioma(self.layout)).into());
        self.linhas_da_varredura();
        self.mostrar(ui);
    }

    fn desenho(&self, i: usize) -> TeclaUi {
        let k = &self.teclas[i];
        let mut u = TeclaUi {
            x: k.x,
            y: k.linha as f32,
            w: k.w,
            h: k.h as f32,
            papel: 1,
            apertada: self.apertada.is_some_and(|(a, _)| a == i) || self.fisicas[i],
            mira: match self.varredura.mira {
                Mira::Parada => false,
                Mira::Linha(l) => self.fileira(l).contains(&i),
                Mira::Tecla(l, t) => self.fileira(l).get(t) == Some(&i),
            },
            ..Default::default()
        };
        let nomear = |u: &mut TeclaUi, (t, ic, r): (&str, i32, &str)| {
            u.texto = t.into();
            u.icone = ic;
            u.rotulo = r.into();
        };
        match k.papel {
            Papel::Letra if self.fn_ && teclas::com_fn(k.sc).is_some() => {
                let n = teclas::com_fn(k.sc).map_or("", |f| f.1);
                nomear(&mut u, (n, 0, n));
                u.ligada = true;
            }
            Papel::Letra => {
                let e = self.estado();
                let base = Estado { caps: e.caps, ..Default::default() };
                let l = self.layout;
                let agora = rotulos::sai(l, k.sc, e);
                u.papel = 0;
                if let Some(s) = agora {
                    u.texto = s.c.to_string().into();
                    u.rotulo = u.texto.clone();
                    u.morta = s.morta;
                }
                // Sem modificador, mostra também o que sai com Shift (menos nas letras) e AltGr.
                if !e.shift && !e.altgr {
                    let cima = rotulos::sai(l, k.sc, Estado { shift: true, ..base });
                    if let Some(c) = cima.filter(|c| agora.is_none_or(|a| c.c.to_lowercase().ne(a.c.to_lowercase()))) {
                        u.cima = c.c.to_string().into();
                    }
                    if let Some(g) = rotulos::sai(l, k.sc, Estado { altgr: true, ..base }) {
                        u.altgr = g.c.to_string().into();
                    }
                }
            }
            Papel::Numerico(nome) => {
                let d = teclas::digito(k.sc).unwrap_or(self.decimal);
                if self.travas[1] {
                    u.papel = 0;
                    u.texto = d.to_string().into();
                    u.rotulo = format!("{d} do teclado numérico").into();
                } else {
                    nomear(&mut u, cara(nome));
                }
            }
            // No painel Nav a barra de espaço tem o tamanho das outras: precisa do nome.
            Papel::Fixa("Espaço") if self.nav => nomear(&mut u, ("Espaço", 0, "Espaço")),
            Papel::Fixa(nome) => nomear(&mut u, cara(nome)),
            Papel::Mod(m) => {
                let (t, ic, r, f) = match m {
                    Modif::Shift => (if k.w >= 1.5 { "Shift" } else { "" }, if k.w >= 1.5 { 0 } else { 3 }, "Shift", self.fisico.shift),
                    Modif::Ctrl => ("Ctrl", 0, "Control", self.fisico.ctrl),
                    Modif::Alt => ("Alt", 0, "Alt", self.fisico.alt),
                    Modif::AltGr => ("AltGr", 0, "Alt Gr", self.fisico.altgr),
                    Modif::Win => ("", 4, "Tecla Windows", self.fisico.win),
                };
                nomear(&mut u, (t, ic, r));
                u.ligada = self.mods.tem(m) || f;
            }
            Papel::Trava(t) => {
                let (n, r, i) = match t {
                    Trava::Caps => ("Caps", "Caps Lock", 0),
                    Trava::Num => ("Num", "Num Lock", 1),
                    Trava::Scroll => ("ScrLk", "Scroll Lock", 2),
                };
                nomear(&mut u, (n, 0, r));
                u.ligada = self.travas[i];
            }
            Papel::Acao(a) => {
                u.papel = 2;
                let (t, ic, r, on) = match a {
                    Acao::Fn => ("Fn", 0, "Fn: teclas F1 a F12", self.fn_),
                    Acao::Nav if self.nav => ("", 17, "Teclado completo", true),
                    Acao::Nav => ("", 10, "Só navegação", false),
                    Acao::Subir => ("", 11, "Mover para cima", false),
                    Acao::Descer => ("", 12, "Mover para baixo", false),
                    Acao::Encaixar => ("", 13, "Encaixar na borda da tela", janela::encaixada()),
                    Acao::Esmaecer => ("", 14, "Esmaecer", self.esmaecido),
                    Acao::Numerico => ("", 15, "Teclado numérico", self.cfg.numerico),
                    Acao::Opcoes => ("", 16, "Opções", false),
                };
                nomear(&mut u, (t, ic, r));
                u.ligada = on;
            }
        }
        u
    }

    /// Redesenha só as teclas que mudaram, e a faixa de cima e a de baixo.
    fn mostrar(&mut self, ui: &App) {
        for i in 0..self.teclas.len() {
            let novo = self.desenho(i);
            if self.modelo.row_data(i).as_ref() != Some(&novo) {
                self.modelo.set_row_data(i, novo);
            }
        }
        let s = if self.cfg.prever { self.previsor.sugestoes() } else { Vec::new() };
        if s != self.sugestoes {
            let v: Vec<SharedString> = s.iter().map(Into::into).collect();
            ui.set_sugestoes(ModelRc::new(VecModel::from(v)));
            self.sugestoes = s;
            self.linhas_da_varredura();
        }
        ui.set_mira_sugestao(match self.varredura.mira {
            Mira::Linha(0) if !self.topo().is_empty() => SUGESTAO as i32,
            Mira::Tecla(0, t) if !self.topo().is_empty() => t as i32,
            _ => -1,
        });
        let modo = match (self.fn_, self.nav, self.cfg.modo) {
            _ if self.painel.aberto != Aberto::Nao => "EMOJI",
            (true, ..) => "FN",
            (_, true, _) => "NAV",
            (_, _, 1) => "PAIRAR",
            (_, _, 2) => "VARRER",
            _ => "NORMAL",
        };
        ui.set_modo(modo.into());
        ui.set_clique_dispara(self.cfg.modo == 2 && self.cfg.gatilho_clique);
        let (recado, estado, tipo) = match self.previsor.campo {
            _ if self.bloqueada => {
                ("a janela da frente é de administrador: reabra o teclado como administrador em Opções", "janela protegida", "warn")
            }
            _ if !self.cfg.prever => ("previsão desligada", "", ""),
            Campo::Senha => ("campo de senha: nada é sugerido nem guardado", "senha", "warn"),
            Campo::Duvida => ("sem sugestões neste campo", "", ""),
            Campo::Texto => ("escreva para ver sugestões", if self.cfg.prever && self.cfg.aprender { "aprendendo" } else { "" }, "ok"),
        };
        ui.set_recado(recado.into());
        ui.set_estado(estado.into());
        ui.set_estado_tipo(tipo.into());
        let nomes = ["caps", "num", "scroll"];
        let t: Vec<SharedString> = nomes.iter().zip(self.travas).filter(|(_, l)| *l).map(|(n, _)| (*n).into()).collect();
        if ui.get_travas().iter().ne(t.iter().cloned()) {
            ui.set_travas(ModelRc::new(VecModel::from(t)));
        }
        if fluent::em_teste() {
            ui.set_fim(ensaio().into());
        }
    }

    // ------------------------------------------------------------ varredura

    /// As teclas de uma linha da varredura; com sugestões na tela, elas são a linha 0.
    fn fileira(&self, l: usize) -> Vec<usize> {
        let topo = self.topo();
        let extra = !topo.is_empty() as usize;
        if extra == 1 && l == 0 {
            return topo;
        }
        let mut v: Vec<usize> = (0..self.teclas.len()).filter(|i| self.teclas[*i].linha as usize == l - extra).collect();
        v.sort_by(|a, b| self.teclas[*a].x.total_cmp(&self.teclas[*b].x));
        v
    }

    fn linhas_da_varredura(&mut self) {
        let n = teclas::LINHAS as usize + !self.topo().is_empty() as usize;
        let v = (0..n).map(|l| self.fileira(l).len()).collect();
        self.varredura.mudar(v);
    }

    // ------------------------------------------------------------ digitar

    fn atalho(&self) -> bool {
        self.mods.atalho() || self.fisico.ctrl || self.fisico.win || (self.fisico.alt && !self.fisico.altgr)
    }

    /// Conta ao previsor o que a tecla escreveu.
    fn anotar(&mut self, k: &Tecla, sc: u16) {
        if !self.cfg.prever {
            return;
        }
        if self.atalho() || sc != k.sc {
            self.previsor.esquecer();
            return;
        }
        match k.papel {
            Papel::Letra => {
                if let Some(s) = rotulos::sai(self.layout, sc, self.estado()) {
                    self.seq += 1;
                    self.previsor.letra(s.c, s.morta, self.seq);
                    let _ = self.perguntar.send(self.seq);
                }
            }
            Papel::Numerico(_) if self.travas[1] => self.previsor.letra('0', false, 0),
            Papel::Fixa("Backspace") => self.previsor.apagar(),
            Papel::Fixa("Espaço" | "Enter" | "Tab" | "/" | "*" | "-" | "+") => self.previsor.terminar(),
            _ => self.previsor.esquecer(),
        }
        if self.previsor.mudou() {
            guardar_palavras(self);
        }
    }

    fn enviar(&mut self, ev: &[Evento]) {
        self.ultima = Instant::now();
        if !mandar(ev) {
            self.bloqueada = true;
        }
    }
}

/// O que sairia pelo teclado, em modo de teste: "1E↓ 1E↑".
fn ensaio() -> String {
    let ev = envio::ensaio();
    let nome = |e: &Evento| match e {
        Evento::Tecla { sc, desce } => format!("{sc:02X}{}", if *desce { "↓" } else { "↑" }),
        Evento::Texto { u, .. } => char::from_u32(*u as u32).unwrap_or('?').to_string(),
    };
    let ult = ev.iter().filter(|e| !matches!(e, Evento::Texto { desce: false, .. })).collect::<Vec<_>>();
    ult.iter().rev().take(10).rev().map(|e| nome(e)).collect::<Vec<_>>().join(" ")
}

fn descer(ui: &App, st: &E, i: usize) {
    let mut a = st.borrow_mut();
    let Some(k) = a.teclas.get(i).copied() else { return };
    if a.cfg.som {
        som::clique();
    }
    if a.tecla_da_busca(ui, &k) {
        return;
    }
    match k.papel {
        Papel::Acao(ac) => {
            drop(a);
            acao(ui, st, ac);
            return;
        }
        Papel::Mod(m) => {
            let e = a.mods.clicar(m);
            a.enviar(&[e]);
        }
        Papel::Trava(t) => {
            a.enviar(&toque(k.sc));
            let n = t as usize;
            a.travas[n] = !a.travas[n];
        }
        _ => {
            let sc = if a.fn_ { teclas::com_fn(k.sc).map_or(k.sc, |f| f.0) } else { k.sc };
            a.apertada = Some((i, sc));
            a.enviar(&[Evento::Tecla { sc, desce: true }]);
            a.anotar(&k, sc);
            repetir(&a, st);
        }
    }
    a.mostrar(ui);
}

/// Segurar a tecla repete, no ritmo do Painel de Controle.
fn repetir(a: &App_, st: &E) {
    let (espera, cada) = sistema::repeticao();
    let w = Rc::downgrade(st);
    a.repetir.start(TimerMode::SingleShot, espera, move || {
        let Some(st) = w.upgrade() else { return };
        let w = Rc::downgrade(&st);
        let mais = move || {
            let Some(st) = w.upgrade() else { return };
            com_tela(|ui, _| {
                let mut a = st.borrow_mut();
                let Some((i, sc)) = a.apertada else { return };
                let k = a.teclas[i];
                a.enviar(&[Evento::Tecla { sc, desce: true }]);
                a.anotar(&k, sc);
                a.mostrar(ui);
            });
        };
        st.borrow().repetir.start(TimerMode::Repeated, cada, mais);
    });
}

fn subir(ui: &App, st: &E) {
    let mut a = st.borrow_mut();
    let Some((_, sc)) = a.apertada.take() else { return };
    a.repetir.stop();
    a.enviar(&[Evento::Tecla { sc, desce: false }]);
    let solta = a.mods.soltar();
    a.enviar(&solta);
    a.fn_ = false;
    a.mostrar(ui);
}

fn usar_sugestao(ui: &App, st: &E, i: usize) {
    let mut a = st.borrow_mut();
    let Some(p) = a.sugestoes.get(i).cloned() else { return };
    if a.cfg.som {
        som::clique();
    }
    let mut ev = a.mods.soltar();
    let (apaga, resto) = previsao::troca(a.previsor.digitado(), &p);
    ev.extend((0..apaga).flat_map(|_| toque(0x0E)));
    ev.extend(envio::texto(&resto));
    if a.cfg.espaco {
        ev.extend(toque(0x39));
    }
    a.enviar(&ev);
    let espaco = a.cfg.espaco;
    a.previsor.aceitar(&p, espaco);
    if a.previsor.mudou() {
        guardar_palavras(&a);
    }
    a.mostrar(ui);
}

fn guardar_palavras(a: &App_) {
    let r = config::gravar_palavras(&a.previsor.aprendidas);
    let n = a.previsor.aprendidas.len() as i32;
    OPCOES.with_borrow(|o| {
        if let Some(o) = o {
            o.set_palavras(n);
            if let Err(e) = r {
                avisar(o, "err", &format!("Não consegui gravar as palavras: {e}"));
            }
        }
    });
}

fn acao(ui: &App, st: &E, ac: Acao) {
    let h = janela::hwnd(ui.window());
    let mut a = st.borrow_mut();
    match (ac, h) {
        (Acao::Fn, _) => a.fn_ = !a.fn_,
        (Acao::Nav, _) => {
            a.nav = !a.nav;
            a.remontar(ui);
            return;
        }
        (Acao::Numerico, _) => {
            a.cfg.numerico = !a.cfg.numerico;
            let cfg = a.cfg.clone();
            a.remontar(ui);
            drop(a);
            salvar(&cfg);
            return;
        }
        (Acao::Subir, Some(h)) => janela::mover(h, Borda::Cima),
        (Acao::Descer, Some(h)) => janela::mover(h, Borda::Baixo),
        (Acao::Encaixar, Some(h)) => {
            if janela::encaixada() { janela::desencaixar(h) } else { janela::encaixar(h, Borda::Baixo) }
        }
        (Acao::Esmaecer, Some(h)) => {
            a.esmaecido = !a.esmaecido;
            janela::esmaecer(h, a.esmaecido);
        }
        (Acao::Opcoes, _) => {
            drop(a);
            abrir_opcoes(st);
            return;
        }
        _ => {}
    }
    a.mostrar(ui);
}

// ---------------------------------------------------------------- modos de uso

fn pairou(ui: &App, st: &E, i: usize, sim: bool) {
    // No palco o cursor de verdade está em outra mesa e o Windows avisa "saiu" na hora.
    if !sim && fluent::em_teste() {
        return;
    }
    let mut a = st.borrow_mut();
    if a.cfg.modo != 1 {
        return;
    }
    if sim {
        a.pairando = Some((i, Instant::now()));
    } else if a.pairando.is_some_and(|(p, _)| p == i) {
        a.pairando = None;
    }
    ui.set_pairada(a.pairando.map_or(-1, |(p, _)| p as i32));
    ui.set_progresso(0.0);
}

/// Escolhe por número: tecla ou sugestão. Usado pela espera do mouse e pela varredura.
fn escolher(ui: &App, st: &E, i: usize) {
    if i >= BOTAO {
        painel::botao(ui, st, i);
    } else if i >= EMOJI {
        painel::escolher_emoji(ui, st, i - EMOJI);
    } else if i >= SUGESTAO {
        usar_sugestao(ui, st, i - SUGESTAO);
    } else {
        descer(ui, st, i);
        subir(ui, st);
    }
}

fn disparar(ui: &App, st: &E) {
    let alvo = {
        let mut a = st.borrow_mut();
        if a.cfg.modo != 2 {
            return;
        }
        let r = a.varredura.disparo().and_then(|(l, t)| a.fileira(l).get(t).copied());
        // O destaque fica um ciclo inteiro na nova posição.
        a.varrer.restart();
        a.mostrar(ui);
        r
    };
    if let Some(i) = alvo {
        escolher(ui, st, i);
    }
}

fn gatilho_apertado() {
    let _ = slint::invoke_from_event_loop(|| com_tela(disparar));
}

/// Liga e desliga relógios e gancho conforme as opções.
fn aplicar_modo(ui: &App, st: &E) -> Result<(), String> {
    let mut a = st.borrow_mut();
    a.varredura.parar();
    a.pairando = None;
    a.abrir_painel(ui, Aberto::Nao);
    a.jogo.stop();
    if a.cfg.modo == 2 && a.cfg.controle > 0 && !fluent::em_teste() {
        a.jogo.start(TimerMode::Repeated, Duration::from_millis(16), || {
            com_tela(|ui, st| {
                let sim = {
                    let mut a = st.borrow_mut();
                    let b = a.cfg.controle as usize;
                    a.controle.disparou(b)
                };
                if sim {
                    disparar(ui, st);
                }
            });
        });
    }
    ui.set_pairada(-1);
    let r = if a.cfg.modo == 2 {
        a.varrer.start(TimerMode::Repeated, Duration::from_millis(a.cfg.varrer_ms as u64), || {
            com_tela(|ui, st| {
                let mut a = st.borrow_mut();
                a.varredura.passo();
                a.mostrar(ui);
            });
        });
        gancho::ligar(GATILHOS[a.cfg.gatilho as usize].1, gatilho_apertado)
    } else {
        a.varrer.stop();
        gancho::desligar();
        Ok(())
    };
    ui.set_prever(a.cfg.prever);
    a.previsor.nao_aprender = !(a.cfg.aprender && a.cfg.prever);
    if !a.cfg.prever {
        a.previsor.esquecer();
    }
    a.remontar(ui);
    r
}

// ---------------------------------------------------------------- acompanhar o Windows

fn relogio(ui: &App, st: &E) {
    let espera = {
        let a = st.borrow();
        a.pairando.filter(|_| a.cfg.modo == 1).map(|(i, t)| (i, t.elapsed().as_secs_f32() * 1000.0 / a.cfg.pausa_ms as f32))
    };
    if let Some((i, p)) = espera {
        ui.set_progresso(p.min(1.0));
        if p >= 1.0 {
            st.borrow_mut().pairando = None;
            ui.set_pairada(-1);
            escolher(ui, st, i);
        }
    }
    if fluent::em_teste() || ui.window().is_minimized() {
        return;
    }
    let mut a = st.borrow_mut();
    a.passo = a.passo.wrapping_add(1);
    let mut mudou = false;

    let frente = janela::frente();
    if frente != a.frente {
        a.frente = frente;
        a.previsor.esquecer();
        a.bloqueada = janela::frente_bloqueada();
        let _ = a.perguntar.send(0);
        mudou = true;
    }
    if a.passo.is_multiple_of(4) {
        let l = rotulos::ativo();
        if l != a.layout {
            a.layout = l;
            a.remontar(ui);
        }
        let t = sistema::travas();
        mudou |= t != a.travas;
        a.travas = t;
    }
    if a.passo.is_multiple_of(10) {
        let _ = a.perguntar.send(0);
    }
    let ap = sistema::apertada;
    // Os que nós seguramos já aparecem ligados; estes são os do teclado físico.
    let f = Fisico {
        shift: ap(0x10) && !a.mods.tem(Modif::Shift),
        ctrl: ap(0x11) && !a.mods.tem(Modif::Ctrl) && !a.mods.tem(Modif::AltGr),
        alt: ap(0xA4) && !a.mods.tem(Modif::Alt),
        altgr: ap(0xA5) && !a.mods.tem(Modif::AltGr),
        win: (ap(0x5B) || ap(0x5C)) && !a.mods.tem(Modif::Win),
    };
    mudou |= f != a.fisico;
    a.fisico = f;
    if a.ultima.elapsed() > NOSSA && a.apertada.is_none() {
        let mut outra = false;
        for i in 0..a.teclas.len() {
            let v = a.vks[i];
            let b = v != 0 && !matches!(a.teclas[i].papel, Papel::Mod(_)) && ap(v);
            if b != a.fisicas[i] {
                a.fisicas[i] = b;
                mudou = true;
                outra |= b;
            }
        }
        // Escreveu no teclado de verdade: não dá mais para saber o que há no campo.
        if outra {
            a.previsor.esquecer();
        }
    }
    if mudou {
        a.mostrar(ui);
    }
}

fn respondeu(r: Resposta) {
    let _ = slint::invoke_from_event_loop(move || {
        com_tela(|ui, st| {
            let mut a = st.borrow_mut();
            a.previsor.resposta(r);
            if a.previsor.mudou() {
                guardar_palavras(&a);
            }
            a.mostrar(ui);
        });
    });
}

// ---------------------------------------------------------------- janela de opções

fn avisar(o: &Opcoes, tipo: &str, texto: &str) {
    o.set_aviso_tipo(tipo.into());
    o.set_aviso(texto.into());
}

fn salvar(cfg: &Config) {
    let r = config::gravar_config(cfg);
    OPCOES.with_borrow(|o| {
        let Some(o) = o else { return };
        preencher(o, cfg);
        match r {
            Ok(()) => o.set_aviso(SharedString::new()),
            Err(e) => avisar(o, "err", &format!("Não consegui salvar as opções: {e}")),
        }
    });
}

fn preencher(o: &Opcoes, c: &Config) {
    o.set_som(c.som);
    o.set_numerico(c.numerico);
    o.set_modo(c.modo);
    o.set_pausa(c.pausa_ms as f32 / 1000.0);
    o.set_varrer(c.varrer_ms as f32 / 1000.0);
    o.set_gatilho(c.gatilho);
    o.set_gatilho_clique(c.gatilho_clique);
    o.set_controle(c.controle);
    o.set_desenho(c.desenho);
    o.set_tamanho(c.tamanho as f32);
    o.set_prever(c.prever);
    o.set_espaco(c.espaco);
    o.set_aprender(c.aprender);
    o.set_iniciar(c.iniciar);
}

fn abrir_opcoes(st: &E) {
    let ja = OPCOES.with_borrow(|o| o.as_ref().map(|o| o.clone_strong()));
    let o = match ja {
        Some(o) => o,
        None => match criar_opcoes(st) {
            Ok(o) => {
                OPCOES.set(Some(o.clone_strong()));
                o
            }
            Err(e) => {
                eprintln!("opções: {e}");
                return;
            }
        },
    };
    {
        let a = st.borrow();
        preencher(&o, &a.cfg);
        o.set_palavras(a.previsor.aprendidas.len() as i32);
    }
    if o.show().is_ok() {
        fluent::when_native(&o, |o| {
            fluent::style_window(o.window(), fluent::Backdrop::Mica);
            if !fluent::em_teste() {
                fluent::bring_to_front(o.window());
            }
        });
    }
}

fn criar_opcoes(st: &E) -> Result<Opcoes, slint::PlatformError> {
    let o = Opcoes::new()?;
    fluent::maktub!(o);
    fluent::style(&o, fluent::Backdrop::Mica);
    let g: Vec<SharedString> = GATILHOS.iter().map(|g| g.0.into()).collect();
    o.set_gatilhos(ModelRc::new(VecModel::from(g)));
    let g: Vec<SharedString> = controle::BOTOES.iter().map(|g| g.0.into()).collect();
    o.set_controles(ModelRc::new(VecModel::from(g)));
    o.set_admin(unsafe { windows::Win32::UI::Shell::IsUserAnAdmin().as_bool() });

    let (w, s) = (o.as_weak(), st.clone());
    o.on_mudou(move || {
        let Some(o) = w.upgrade() else { return };
        let (cfg, outra_medida) = {
            let mut a = s.borrow_mut();
            let antes = (a.cfg.desenho, a.cfg.tamanho);
            a.cfg = Config {
                som: o.get_som(),
                numerico: o.get_numerico(),
                modo: o.get_modo(),
                pausa_ms: (o.get_pausa() * 1000.0).round() as u32,
                varrer_ms: (o.get_varrer() * 1000.0).round() as u32,
                gatilho: o.get_gatilho(),
                gatilho_clique: o.get_gatilho_clique(),
                controle: o.get_controle(),
                desenho: o.get_desenho(),
                tamanho: o.get_tamanho().round() as i32,
                prever: o.get_prever(),
                espaco: o.get_espaco(),
                aprender: o.get_aprender(),
                iniciar: a.cfg.iniciar,
                recentes: a.cfg.recentes.clone(),
            }
            .conferida();
            (a.cfg.clone(), antes != (a.cfg.desenho, a.cfg.tamanho))
        };
        salvar(&cfg);
        com_tela(|ui, st| {
            if let Err(e) = aplicar_modo(ui, st) {
                fluent::tema::evento(fluent::tema::Evento::Erro);
                avisar(&o, "err", &format!("A tecla de disparo não respondeu: {e}"));
            }
            if outra_medida {
                painel::arrumar(ui, &cfg);
            }
        });
    });
    let (w, s) = (o.as_weak(), st.clone());
    o.on_mudar_iniciar(move |v| {
        let Some(o) = w.upgrade() else { return };
        match sistema::definir_autoinicio(v) {
            Ok(()) => {
                let cfg = {
                    let mut a = s.borrow_mut();
                    a.cfg.iniciar = v;
                    a.cfg.clone()
                };
                salvar(&cfg);
                fluent::tema::evento(fluent::tema::Evento::Ok);
            }
            Err(e) => {
                o.set_iniciar(!v);
                fluent::tema::evento(fluent::tema::Evento::Erro);
                avisar(&o, "err", &format!("Não deu para mudar: {e}"));
            }
        }
    });
    let (w, s) = (o.as_weak(), st.clone());
    o.on_apagar_palavras(move || {
        let mut a = s.borrow_mut();
        a.previsor.aprendidas.clear();
        a.previsor.esquecer();
        guardar_palavras(&a);
        if let Some(o) = w.upgrade().filter(|_| a.previsor.aprendidas.is_empty()) {
            avisar(&o, "ok", "Palavras apagadas");
        }
    });
    let w = o.as_weak();
    o.on_reabrir_admin(move || match sistema::reabrir_admin() {
        Ok(()) => {
            let _ = slint::quit_event_loop();
        }
        Err(e) => {
            if let Some(o) = w.upgrade() {
                avisar(&o, "warn", &e);
            }
        }
    });
    Ok(o)
}

// ----------------------------------------------------------------

fn main() -> Result<(), slint::PlatformError> {
    let anterior = janela::frente();
    if let Some(p) = sistema::pid_a_esperar(std::env::args().skip(1)) {
        sistema::esperar(p);
    }
    let primeira = fluent::single_instance("teclado-virtual", |_| {
        com_tela(|ui, _| {
            ui.window().set_minimized(false);
        });
    });
    if !primeira {
        return Ok(());
    }
    let ui = App::new()?;
    fluent::maktub!(ui);
    let modelo = Rc::new(VecModel::default());
    ui.set_teclas(ModelRc::from(modelo.clone()));
    let mut previsor = Previsor::default();
    previsor.aprendidas = config::ler_palavras();
    let st: E = Rc::new(RefCell::new(App_ {
        cfg: config::ler_config(),
        teclas: Vec::new(),
        vks: Vec::new(),
        fisicas: Vec::new(),
        modelo,
        layout: rotulos::ativo(),
        formato: Formato::Ansi,
        decimal: '.',
        mods: Mods::default(),
        fisico: Fisico::default(),
        travas: if fluent::em_teste() { [false, true, false] } else { sistema::travas() },
        fn_: false,
        nav: false,
        esmaecido: false,
        bloqueada: false,
        apertada: None,
        ultima: Instant::now(),
        previsor,
        sugestoes: Vec::new(),
        seq: 0,
        perguntar: campo::ligar(respondeu),
        varredura: Varredura::default(),
        pairando: None,
        repetir: Timer::default(),
        relogio: Timer::default(),
        varrer: Timer::default(),
        jogo: Timer::default(),
        controle: Default::default(),
        painel: Painel::default(),
        frente: 0,
        passo: 0,
    }));
    TELA.set(Some((ui.as_weak(), st.clone())));

    macro_rules! liga {
        ($on:ident, |$u:ident, $s:ident $(, $a:ident)*| $corpo:expr) => {{
            let (w, $s) = (ui.as_weak(), st.clone());
            ui.$on(move |$($a),*| {
                let Some($u) = w.upgrade() else { return Default::default() };
                $corpo
            });
        }};
    }
    liga!(on_desceu, |u, s, i| descer(&u, &s, i as usize));
    liga!(on_subiu, |u, s| subir(&u, &s));
    liga!(on_pairou, |u, s, i, v| pairou(&u, &s, i as usize, v));
    liga!(on_sugestao, |u, s, i| usar_sugestao(&u, &s, i as usize));
    liga!(on_botao, |u, s, n| painel::botao(&u, &s, n as usize));
    liga!(on_emoji, |u, s, i| painel::escolher_emoji(&u, &s, i as usize));
    liga!(on_disparo, |u, s| disparar(&u, &s));
    liga!(on_tecla_fisica, |u, s, t| {
        // Só acontece com a própria janela em foco (na prática, no teste da varredura).
        let varre = s.borrow().cfg.modo == 2 && t == " ";
        if varre {
            disparar(&u, &s);
        }
        varre
    });

    if let Err(e) = aplicar_modo(&ui, &st) {
        eprintln!("varredura: {e}");
    }
    let _ = st.borrow().perguntar.send(0);
    st.borrow().relogio.start(TimerMode::Repeated, Duration::from_millis(60), || com_tela(relogio));

    let s = st.clone();
    let w = ui.as_weak();
    ui.window().on_close_requested(move || {
        encerrar(&s, w.upgrade().as_ref());
        let _ = slint::quit_event_loop();
        slint::CloseRequestResponse::HideWindow
    });

    ui.show()?;
    fluent::style(&ui, fluent::Backdrop::Mica);
    fluent::when_native(&ui, move |ui| {
        if let Some(h) = janela::hwnd(ui.window()) {
            janela::sem_foco(h, anterior);
            janela::comeco(h);
            com_tela(|ui, st| {
                let c = st.borrow().cfg.clone();
                if (c.desenho, c.tamanho) != (0, 100) {
                    painel::arrumar(ui, &c);
                }
            });
        }
    });
    slint::run_event_loop_until_quit()?;
    encerrar(&st, Some(&ui));
    Ok(())
}

/// Nada pode ficar preso: modificadores, gancho e o pedaço da tela reservado.
fn encerrar(st: &E, ui: Option<&App>) {
    gancho::desligar();
    if let Ok(mut a) = st.try_borrow_mut() {
        a.repetir.stop();
        if let Some((_, sc)) = a.apertada.take() {
            a.enviar(&[Evento::Tecla { sc, desce: false }]);
        }
        let ev = a.mods.soltar();
        a.enviar(&ev);
    }
    if let Some(h) = ui.and_then(|u| janela::hwnd(u.window())) {
        janela::desencaixar(h);
    }
}
