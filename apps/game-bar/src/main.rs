#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Game Bar no visual Maktub: uma barra por cima do jogo, com widgets. Tudo por fora: nenhum
//! código entra no jogo e a memória dele nunca é lida.
//!
//! As telas só pedem (`pedir`); quem muda o estado é `tratar`, sempre na linha da interface.

slint::include_modules!();

mod atalho;
mod audio;
mod config;
mod galeria;
mod gravador;
mod janela;
mod lugar;
mod medidor;
mod mp4;
mod sistema;
mod som;
mod tela;
/// Leitura de vídeo do app Captura, sem cópia.
#[allow(dead_code)]
#[path = "../../captura/src/video.rs"]
mod video;

use config::Config;
use gravador::{Aviso, Destino, Gravacao};
use lugar::{CAPTURA, DESEMPENHO, GALERIA, N, RECURSOS, SOM};
use medidor::{Amostra, Historico, Medidor};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant, SystemTime};

/// O que as telas deixam escolher.
#[derive(Clone, Copy, PartialEq)]
pub struct Escolhas {
    win_g: bool,
    atalhos: bool,
    iniciar: bool,
    escurecer: bool,
    tela: bool,
    fps60: bool,
    alta: bool,
    limite: usize,
    ponteiro: bool,
    som_pc: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Quem {
    Video,
    Reserva,
}

pub enum Acao {
    Faz(Faz, i32),
    Mudou(Escolhas),
    Nivel(i32, f32),
    Opaco(usize, f32),
    Soltou(usize),
    Argumentos(Vec<String>),
    AppFechou,
    Atalho(atalho::Pedido),
    Relogio,
    SemAviso(u32),
    IndicadorPronto,
    Foto(Result<PathBuf, String>),
    Gravador(Quem, Aviso),
    Som(som::Leitura),
    Medida(Box<Amostra>),
    Encerrou(String, Result<(), String>),
    Itens(u32, Vec<galeria::Item>),
    Miniatura(u32, usize, sistema::Figura),
    Apagou(Result<(), String>),
}

/// De qualquer linha: a ação roda depois, na linha da interface.
pub fn pedir(a: Acao) {
    let _ = slint::invoke_from_event_loop(move || tratar(a));
}

fn tratar(a: Acao) {
    ESTADO.with_borrow_mut(|e| {
        if let Some(e) = e {
            e.tratar(a);
        }
    });
}

thread_local! {
    static ESTADO: RefCell<Option<Estado>> = const { RefCell::new(None) };
}

/// Leitura da galeria em andamento; as anteriores desistem.
static LEITURA: AtomicU32 = AtomicU32::new(0);

struct Estado {
    cfg: Config,
    app: Option<App>,
    barra: Barra,
    aberta: bool,
    /// A barra já abriu nesta execução: os widgets fixos podem ficar na tela.
    fixos: bool,
    veu: Option<janela::Veu>,
    widgets: [Option<Widget>; N],
    indicador: Option<Indicador>,
    indicador_visivel: bool,
    alvo: isize,
    /// Para onde o foco volta.
    foco: isize,
    video: Option<Gravacao>,
    reserva: Option<Gravacao>,
    /// Começar a gravar assim que a reserva parar.
    gravar_depois: bool,
    mic: bool,
    ocupado: bool,
    aviso: (String, &'static str),
    aviso_n: u32,
    som: Option<som::Som>,
    leitura: som::Leitura,
    mexeu: Option<Instant>,
    medidor: Option<Medidor>,
    amostra: Amostra,
    historico: [Historico; 5],
    medindo: bool,
    programas: Vec<medidor::Programa>,
    encerrar: Option<medidor::Programa>,
    itens: Vec<galeria::Item>,
    lendo: bool,
    miniaturas: HashMap<(PathBuf, SystemTime), slint::Image>,
    apagar: Option<PathBuf>,
    relogio: slint::Timer,
    m_abertos: Rc<VecModel<bool>>,
    m_apps: Rc<VecModel<AppSom>>,
    m_medidas: Rc<VecModel<Medida>>,
    m_programas: Rc<VecModel<Programa>>,
    m_itens: Rc<VecModel<Item>>,
}

/// Troca só as linhas que mudaram: a lista não pisca e quem está sendo arrastado continua.
fn atualizar<T: Clone + PartialEq + 'static>(m: &VecModel<T>, v: Vec<T>) {
    for (i, x) in v.iter().enumerate() {
        match m.row_data(i) {
            Some(a) if a == *x => {}
            Some(_) => m.set_row_data(i, x.clone()),
            None => m.push(x.clone()),
        }
    }
    while m.row_count() > v.len() {
        m.remove(m.row_count() - 1);
    }
}

/// Cores do tema nas janelas pequenas, sem o fundo vivo (que redesenharia por cima do jogo).
macro_rules! vestir {
    ($ui:expr) => {{
        $ui.global::<Mk>().set_crt(fluent::fundo::linhas(255, 10));
        let w = $ui.as_weak();
        fluent::tema::ligar(move |e| {
            let Some(ui) = w.upgrade() else { return false };
            let g = ui.global::<Mk>();
            g.set_bg(e.bg);
            g.set_surf(e.surf);
            g.set_surf2(e.surf2);
            g.set_ink(e.ink);
            g.set_mute(e.mute);
            g.set_accent(e.accent);
            g.set_on_accent(e.on_accent);
            g.set_acc2(e.acc2);
            g.set_acc3(e.acc3);
            g.set_base(e.base);
            g.set_line(e.line);
            g.set_ok(e.ok);
            g.set_err(e.err);
            g.set_warn(e.warn);
            g.set_acc_ink(e.acc_ink);
            g.set_ok_ink(e.ok_ink);
            g.set_err_ink(e.err_ink);
            g.set_warn_ink(e.warn_ink);
            g.set_accent_borda(e.accent_borda);
            g.set_accent_texto(e.accent_texto);
            g.set_escura(e.escura);
            g.set_solido(e.solido);
            g.set_sem_movimento(e.sem_movimento);
            g.set_alto_contraste(e.alto_contraste);
            g.set_economia(e.economia);
            true
        });
    }};
}

/// Liga os pedidos de uma janela nova.
macro_rules! ouvir {
    ($ui:expr) => {{
        let d = $ui.global::<Dados>();
        d.on_faz(|f, i| pedir(Acao::Faz(f, i)));
        d.on_nivel(|i, v| pedir(Acao::Nivel(i, v)));
        let w = $ui.as_weak();
        d.on_mudou(move || {
            if let Some(ui) = w.upgrade() {
                pedir(Acao::Mudou(escolhas(&ui.global::<Dados>())));
            }
        });
    }};
}

fn escolhas(d: &Dados) -> Escolhas {
    Escolhas {
        win_g: d.get_win_g(),
        atalhos: d.get_atalhos(),
        iniciar: d.get_iniciar(),
        escurecer: d.get_escurecer(),
        tela: d.get_fonte() == 1,
        fps60: d.get_fps() == 1,
        alta: d.get_qualidade() == 1,
        limite: d.get_limite().max(0) as usize,
        ponteiro: d.get_ponteiro(),
        som_pc: d.get_som_pc(),
    }
}

/// O que cada janela mostra de uma vez só.
#[derive(Clone, Default)]
struct Textos {
    hora: SharedString,
    data: SharedString,
    alvo: SharedString,
    tempo: SharedString,
    pasta: SharedString,
}

impl Estado {
    fn novo() -> Result<Estado, slint::PlatformError> {
        let barra = Barra::new()?;
        vestir!(barra);
        ouvir!(barra);
        Ok(Estado {
            cfg: Config::ler(&config::arquivo()),
            app: None,
            barra,
            aberta: false,
            fixos: false,
            veu: None,
            widgets: Default::default(),
            indicador: None,
            indicador_visivel: false,
            alvo: 0,
            foco: 0,
            video: None,
            reserva: None,
            gravar_depois: false,
            mic: false,
            ocupado: false,
            aviso: (String::new(), ""),
            aviso_n: 0,
            som: None,
            leitura: Default::default(),
            mexeu: None,
            medidor: None,
            amostra: Default::default(),
            historico: Default::default(),
            medindo: false,
            programas: Vec::new(),
            encerrar: None,
            itens: Vec::new(),
            lendo: false,
            miniaturas: HashMap::new(),
            apagar: None,
            relogio: slint::Timer::default(),
            m_abertos: Rc::new(VecModel::from(vec![false; N])),
            m_apps: Default::default(),
            m_medidas: Rc::new(VecModel::from(vec![Medida::default(); 5])),
            m_programas: Default::default(),
            m_itens: Default::default(),
        })
    }

    // -------------------------------------------------------- telas

    fn cada(&self, f: &dyn Fn(Dados)) {
        f(self.barra.global::<Dados>());
        self.widgets.iter().flatten().for_each(|w| f(w.global::<Dados>()));
        if let Some(a) = &self.app {
            f(a.global::<Dados>());
        }
        if let Some(i) = &self.indicador {
            f(i.global::<Dados>());
        }
    }

    fn textos(&self) -> Textos {
        let agora = chrono::Local::now();
        const DIAS: [&str; 7] = ["dom", "seg", "ter", "qua", "qui", "sex", "sáb"];
        use chrono::Datelike;
        let alvo = if self.cfg.tela {
            "A tela inteira".into()
        } else if sistema::em_teste() {
            "Jogo de Teste".into()
        } else if janela::existe(self.alvo) {
            janela::titulo(self.alvo)
        } else {
            "Nenhuma janela na frente".into()
        };
        Textos {
            hora: agora.format("%H:%M").to_string().into(),
            data: format!("{}, {}", DIAS[agora.weekday().num_days_from_sunday() as usize], agora.format("%d/%m")).into(),
            alvo: alvo.into(),
            tempo: self.video.as_ref().map(Gravacao::tempo).filter(|t| !t.is_zero()).map(gravador::relogio).unwrap_or_default().into(),
            pasta: self.pasta().display().to_string().into(),
        }
    }

    /// Mostra o estado em todas as janelas. Repor o mesmo valor não redesenha nada.
    fn mostrar(&self) {
        let t = self.textos();
        let c = &self.cfg;
        self.cada(&|d| {
            d.set_win_g(c.win_g);
            d.set_atalhos(c.atalhos);
            d.set_iniciar(c.iniciar);
            d.set_escurecer(c.escurecer);
            d.set_fonte(c.tela as i32);
            d.set_fps(c.fps60 as i32);
            d.set_qualidade(c.alta as i32);
            d.set_limite(c.limite as i32);
            d.set_ponteiro(c.ponteiro);
            d.set_som_pc(c.som_pc);
            d.set_hora(t.hora.clone());
            d.set_data(t.data.clone());
            d.set_alvo(t.alvo.clone());
            d.set_tempo(t.tempo.clone());
            d.set_pasta(t.pasta.clone());
            d.set_gravando(self.video.is_some());
            d.set_reserva(self.reserva.is_some());
            d.set_mic(self.mic);
            d.set_ocupado(self.ocupado);
            d.set_aviso(self.aviso.0.as_str().into());
            d.set_aviso_tipo(self.aviso.1.into());
            d.set_medida(c.medida as i32);
            d.set_medindo_quadros(self.medindo);
            d.set_ordem(c.ordem as i32);
            d.set_lendo(self.lendo);
            let (nome, texto) = self.encerrar.as_ref().map(texto_de_encerrar).unwrap_or_default();
            d.set_encerrar_nome(nome.into());
            d.set_encerrar_texto(texto.into());
            d.set_apagar_nome(self.apagar.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default().into());
            d.set_saida(self.leitura.saida.as_deref().unwrap_or(if self.som.is_some() { "Nenhuma saída de som" } else { "" }).into());
            d.set_geral(self.leitura.geral);
            d.set_geral_mudo(self.leitura.mudo);
        });
        atualizar(&self.m_abertos, c.widgets.iter().map(|w| w.aberto).collect());
    }

    fn modelos(&self, d: Dados) {
        d.set_abertos(ModelRc::from(self.m_abertos.clone()));
        d.set_apps(ModelRc::from(self.m_apps.clone()));
        d.set_medidas(ModelRc::from(self.m_medidas.clone()));
        d.set_programas(ModelRc::from(self.m_programas.clone()));
        d.set_itens(ModelRc::from(self.m_itens.clone()));
    }

    fn visivel(&self, i: usize) -> bool {
        let w = &self.cfg.widgets[i];
        w.aberto && (self.aberta || (w.fixo && self.fixos))
    }

    fn modo(&self, i: usize) -> janela::Modo {
        let w = &self.cfg.widgets[i];
        if self.aberta { janela::ABERTA } else { janela::Modo { quieta: true, passa: w.passa, opaco: w.opaco } }
    }

    /// Deixa na tela só o que deve estar, e ligadas só as leituras que alguém está vendo.
    fn arrumar(&mut self) {
        for i in 0..N {
            match (self.visivel(i), self.widgets[i].is_some()) {
                (true, false) => {
                    if let Err(e) = self.criar_widget(i) {
                        self.cfg.widgets[i].aberto = false;
                        self.avisar("err", format!("A janela não abriu: {e}"));
                    }
                }
                (false, true) => {
                    if let Some(w) = self.widgets[i].take() {
                        let _ = w.hide();
                        // O pedido pode ter vindo de um botão dela: some depois que ele voltar.
                        slint::Timer::single_shot(Duration::ZERO, move || drop(w));
                    }
                }
                _ => {}
            }
            let m = self.modo(i);
            let c = self.cfg.widgets[i];
            if let Some(w) = &self.widgets[i] {
                w.set_barra_aberta(self.aberta);
                w.set_fixo(c.fixo);
                w.set_passa(c.passa);
                w.set_opaco(c.opaco);
                if !self.aberta || !c.fixo {
                    w.set_regulando(false);
                }
                if let Some(h) = janela::hwnd(w.window()) {
                    janela::modo(h, m);
                }
            }
        }
        if self.visivel(SOM) {
            if self.som.is_none() {
                self.som = Some(som::Som::ligar(|l| pedir(Acao::Som(l))));
            }
        } else {
            self.som = None;
        }
        if self.visivel(DESEMPENHO) || self.visivel(RECURSOS) {
            let nova = self.medidor.is_none();
            let m = self.medidor.get_or_insert_with(|| {
                self.historico.iter_mut().for_each(Historico::limpar);
                Medidor::ligar(|a| pedir(Acao::Medida(Box::new(a))))
            });
            m.pedir(medidor::Pedido::Programas(self.cfg.widgets[RECURSOS].aberto && (self.aberta || self.cfg.widgets[RECURSOS].fixo)));
            if nova && self.medindo {
                m.pedir(medidor::Pedido::Quadros(Some(self.alvo)));
            }
        } else {
            self.medidor = None;
            self.medindo = false;
        }
        if !self.visivel(DESEMPENHO) && self.medindo {
            self.medindo = false;
            if let Some(m) = &self.medidor {
                m.pedir(medidor::Pedido::Quadros(None));
            }
        }
        if !self.visivel(RECURSOS) {
            self.encerrar = None;
        }
        if !self.visivel(GALERIA) {
            self.apagar = None;
        }
        self.arrumar_indicador();
        self.arrumar_relogio();
    }

    fn criar_widget(&mut self, i: usize) -> Result<(), slint::PlatformError> {
        let w = Widget::new()?;
        vestir!(w);
        ouvir!(w);
        self.modelos(w.global::<Dados>());
        w.set_tipo(i as i32);
        w.set_larg(lugar::TAM[i].0);
        w.set_alt(lugar::TAM[i].1);
        let fraca = w.as_weak();
        // Direto, sem passar pela fila: a janela acompanha a mão.
        w.on_arrastar(move |dx, dy| {
            if let Some(w) = fraca.upgrade()
                && let Some(h) = janela::hwnd(w.window())
            {
                let e = w.window().scale_factor();
                let r = janela::retangulo(h);
                janela::mover(h, r.x + (dx * e).round() as i32, r.y + (dy * e).round() as i32);
            }
        });
        w.on_soltou(move || pedir(Acao::Soltou(i)));
        w.on_clarear(move |v| pedir(Acao::Opaco(i, v)));
        w.window().on_close_requested(move || {
            pedir(Acao::Faz(Faz::FecharWidget, i as i32));
            slint::CloseRequestResponse::KeepWindowShown
        });
        let r = self.lugar(i);
        w.window().set_position(slint::PhysicalPosition::new(r.x, r.y));
        w.show()?;
        let m = self.modo(i);
        fluent::when_native(&w, move |w| {
            fluent::style_window(w.window(), fluent::Backdrop::Acrylic);
            if let Some(h) = janela::hwnd(w.window()) {
                janela::fora_das_capturas(h);
                janela::modo(h, m);
                janela::mover(h, r.x, r.y);
            }
        });
        self.widgets[i] = Some(w);
        match i {
            DESEMPENHO => self.desenhar_medidas(),
            GALERIA => self.ler_galeria(),
            _ => {}
        }
        Ok(())
    }

    fn lugar(&self, i: usize) -> lugar::Ret {
        let t = janela::tela_de(self.alvo);
        match self.cfg.widgets[i].lugar {
            Some((x, y)) => {
                let (w, h) = lugar::tamanho(i, t.escala);
                lugar::encaixar(lugar::Ret { x, y, w, h }, &janela::telas())
            }
            None => lugar::costume(i, t.util, t.escala),
        }
    }

    fn abrir_barra(&mut self) {
        if self.aberta {
            return;
        }
        if let Some(j) = janela::candidata() {
            self.alvo = j;
        } else if !janela::existe(self.alvo) {
            self.alvo = 0;
        }
        self.foco = self.alvo;
        self.fechar_app();
        self.aberta = true;
        self.fixos = true;
        let t = janela::tela_de(self.alvo);
        if self.cfg.escurecer && !sistema::em_teste() {
            self.veu = janela::Veu::novo(t.toda);
        }
        self.mostrar();
        self.arrumar();
        self.mostrar();
        self.barra.set_curta(lugar::barra_curta(t.util, t.escala));
        let (x, y) = lugar::barra(t.util, t.escala);
        self.barra.window().set_position(slint::PhysicalPosition::new(x, y));
        if let Err(e) = self.barra.show() {
            self.aberta = false;
            self.veu = None;
            eprintln!("game-bar: {e}");
            return;
        }
        fluent::when_native(&self.barra, move |b| {
            fluent::style_window(b.window(), fluent::Backdrop::Acrylic);
            if let Some(h) = janela::hwnd(b.window()) {
                janela::fora_das_capturas(h);
                janela::modo(h, janela::ABERTA);
                janela::mover(h, x, y);
                janela::para_frente(h);
            }
        });
    }

    fn fechar_barra(&mut self) {
        if !self.aberta {
            return;
        }
        self.aberta = false;
        self.veu = None;
        let _ = self.barra.hide();
        self.arrumar();
        self.mostrar();
        janela::devolver_foco(self.foco);
        self.talvez_sair();
    }

    fn abrir_app(&mut self) -> Result<(), slint::PlatformError> {
        if let Some(a) = &self.app {
            a.window().set_minimized(false);
            fluent::bring_to_front(a.window());
            return Ok(());
        }
        let a = App::new()?;
        fluent::maktub!(a);
        ouvir!(a);
        self.modelos(a.global::<Dados>());
        a.window().on_close_requested(|| {
            pedir(Acao::AppFechou);
            slint::CloseRequestResponse::HideWindow
        });
        a.show()?;
        fluent::style(&a, fluent::Backdrop::Mica);
        self.app = Some(a);
        self.mostrar();
        Ok(())
    }

    fn fechar_app(&mut self) {
        if let Some(a) = self.app.take() {
            let _ = a.hide();
            slint::Timer::single_shot(Duration::ZERO, move || drop(a));
        }
    }

    /// Nada na tela, nada gravando e nenhum atalho ligado: não há por que continuar aberto.
    fn talvez_sair(&mut self) {
        let espera = self.cfg.win_g || self.cfg.atalhos;
        let trabalha = self.video.is_some() || self.reserva.is_some() || self.ocupado || self.indicador_visivel;
        if !self.aberta && self.app.is_none() && !espera && !trabalha && self.widgets.iter().all(Option::is_none) {
            let _ = slint::quit_event_loop();
        }
    }

    // -------------------------------------------------------- indicador, avisos e relógio

    fn arrumar_indicador(&mut self) {
        let quer = self.video.is_some() || self.reserva.is_some() || (!self.aviso.0.is_empty() && !self.visivel(CAPTURA) && self.app.is_none());
        if quer && self.indicador.is_none() {
            self.criar_indicador();
        }
        let Some(i) = &self.indicador else { return };
        if let Some(h) = janela::hwnd(i.window()) {
            if quer {
                let t = janela::tela_de(self.alvo);
                let r = janela::retangulo(h);
                let folga = (16.0 * t.escala) as i32;
                janela::mover(h, t.util.x + t.util.w - r.w - folga, t.util.y + folga);
            }
            janela::mostrar(h, quer);
        }
        self.indicador_visivel = quer;
    }

    /// Nasce fora da tela e é mostrado depois sem pegar o foco do jogo.
    fn criar_indicador(&mut self) {
        let Ok(i) = Indicador::new() else { return };
        vestir!(i);
        ouvir!(i);
        self.modelos(i.global::<Dados>());
        i.window().on_close_requested(|| slint::CloseRequestResponse::KeepWindowShown);
        i.window().set_position(slint::PhysicalPosition::new(-32000, -32000));
        if i.show().is_err() {
            return;
        }
        fluent::when_native(&i, |i| {
            fluent::style_window(i.window(), fluent::Backdrop::Acrylic);
            if let Some(h) = janela::hwnd(i.window()) {
                janela::fora_das_capturas(h);
                janela::modo(h, janela::Modo { quieta: true, ..janela::ABERTA });
            }
            pedir(Acao::IndicadorPronto);
        });
        self.indicador = Some(i);
    }

    fn avisar(&mut self, tipo: &'static str, texto: String) {
        self.aviso = (texto, tipo);
        self.aviso_n += 1;
        let n = self.aviso_n;
        slint::Timer::single_shot(Duration::from_secs(if tipo == "err" { 8 } else { 4 }), move || pedir(Acao::SemAviso(n)));
        self.arrumar_indicador();
    }

    fn arrumar_relogio(&mut self) {
        let precisa = self.aberta || self.app.is_some() || self.video.is_some() || self.medindo;
        if precisa && !self.relogio.running() {
            self.relogio.start(slint::TimerMode::Repeated, Duration::from_millis(500), || pedir(Acao::Relogio));
        } else if !precisa {
            self.relogio.stop();
        }
    }

    // -------------------------------------------------------- captura

    fn pasta(&self) -> PathBuf {
        if self.cfg.pasta.is_empty() { sistema::pasta_de_costume() } else { PathBuf::from(&self.cfg.pasta) }
    }

    /// O que capturar agora, e o nome que vai no arquivo.
    fn alvo_da_captura(&mut self) -> Result<(tela::Alvo, String), String> {
        if !self.aberta
            && let Some(j) = janela::candidata()
        {
            self.alvo = j;
        }
        if sistema::em_teste() {
            return Ok((tela::Alvo::Janela(0), "Jogo de Teste".into()));
        }
        if self.cfg.tela {
            return Ok((tela::Alvo::Tela(janela::tela_de(self.alvo).id), "Tela".into()));
        }
        if !janela::existe(self.alvo) {
            return Err("Nenhuma janela para capturar. Abra o jogo ou escolha Tela inteira.".into());
        }
        Ok((tela::Alvo::Janela(self.alvo), janela::titulo(self.alvo)))
    }

    fn foto(&mut self) {
        if self.ocupado {
            return;
        }
        match self.alvo_da_captura() {
            Ok((alvo, nome)) => {
                self.ocupado = true;
                let destino = sistema::livre(&self.pasta(), &sistema::nome_de_arquivo(&nome, &sistema::agora()), "png");
                std::thread::spawn(move || {
                    let r = tela::foto(alvo).and_then(|i| sistema::gravar_png(&i, &destino));
                    pedir(Acao::Foto(r.map(|_| destino)));
                });
            }
            Err(e) => self.avisar("err", e),
        }
    }

    fn comecar(&mut self, quem: Quem) {
        let (alvo, nome) = match self.alvo_da_captura() {
            Ok(a) => a,
            Err(e) => return self.avisar("err", e),
        };
        let pasta = self.pasta();
        let c = &self.cfg;
        let destino = match quem {
            Quem::Video => Destino::Arquivo(sistema::livre(&pasta, &sistema::nome_de_arquivo(&nome, &sistema::agora()), "mp4")),
            Quem::Reserva => Destino::Reserva(
                fluent::data_dir("game-bar").join("reserva"),
                Box::new(move || sistema::livre(&pasta, &sistema::nome_de_arquivo(&nome, &format!("{} 30 s", sistema::agora())), "mp4")),
            ),
        };
        let p = gravador::Pedido {
            alvo,
            destino,
            fps: c.fps(),
            alta: c.alta,
            ponteiro: c.ponteiro,
            som_pc: c.som_pc,
            mic: self.mic,
            limite: (quem == Quem::Video).then(|| Duration::from_secs(config::LIMITES[c.limite] * 60)),
        };
        match Gravacao::comecar(p, move |a| pedir(Acao::Gravador(quem, a))) {
            Ok(g) => match quem {
                Quem::Video => self.video = Some(g),
                Quem::Reserva => self.reserva = Some(g),
            },
            Err(e) => self.avisar("err", format!("A gravação não começou: {e}")),
        }
        self.arrumar_indicador();
        self.arrumar_relogio();
    }

    fn gravar(&mut self) {
        if let Some(g) = &self.video {
            g.parar();
        } else if let Some(r) = &self.reserva {
            // Uma coisa de cada vez: a gravação começa quando a reserva soltar a captura.
            self.gravar_depois = true;
            r.parar();
        } else {
            self.comecar(Quem::Video);
        }
    }

    fn microfone(&mut self) {
        self.mic = !self.mic;
        for g in self.video.iter().chain(&self.reserva) {
            g.ctl.mic.store(self.mic, Ordering::Relaxed);
        }
        if self.mic && self.video.is_none() && self.reserva.is_none() {
            self.avisar("ok", "Microfone ligado para a próxima gravação.".into());
        }
    }

    fn guardar(&mut self) {
        match &self.reserva {
            Some(_) if self.ocupado => {}
            Some(r) => {
                self.ocupado = true;
                r.ctl.guardar.store(true, Ordering::Relaxed);
                self.avisar("ok", "Salvando os últimos 30 s...".into());
            }
            None => self.avisar("err", "Ligue \"Guardar os últimos 30 s\" no widget Captura.".into()),
        }
    }

    fn do_gravador(&mut self, quem: Quem, a: Aviso) {
        match a {
            Aviso::Nota(t) => self.avisar("err", t),
            Aviso::SemMicrofone(t) => {
                self.mic = false;
                self.avisar("err", t);
            }
            Aviso::Guardou(r) => {
                self.ocupado = false;
                match r {
                    Ok(_) => self.avisar("ok", "Últimos 30 s salvos.".into()),
                    Err(e) => self.avisar("err", format!("Não salvou: {e}")),
                }
                self.ler_galeria();
            }
            Aviso::Fim(r) => {
                let acabou = match quem {
                    Quem::Video => self.video.take(),
                    Quem::Reserva => self.reserva.take(),
                };
                drop(acabou);
                let depois = std::mem::take(&mut self.gravar_depois) && r.is_ok();
                if quem == Quem::Reserva {
                    self.ocupado = false;
                }
                match r {
                    Ok(Some(_)) => self.avisar("ok", "Gravação salva.".into()),
                    Ok(None) => {}
                    Err(e) => self.avisar("err", format!("Gravação: {e}")),
                }
                if depois {
                    self.comecar(Quem::Video);
                } else {
                    // O microfone nunca fica ligado de uma gravação para a outra.
                    self.mic = false;
                }
                self.arrumar_indicador();
                self.arrumar_relogio();
                self.ler_galeria();
                self.talvez_sair();
            }
        }
    }

    // -------------------------------------------------------- som, medidas, galeria

    fn mostrar_apps(&self) {
        let v = self
            .leitura
            .apps
            .iter()
            .enumerate()
            .map(|(i, a)| {
                // A mesma imagem de antes: comparar pixels a cada segundo seria à toa.
                let antes = self.m_apps.row_data(i).filter(|x| x.nome == a.nome.as_str()).map(|x| x.icone);
                AppSom { nome: a.nome.as_str().into(), icone: antes.unwrap_or_else(|| a.icone.slint()), volume: a.volume, mudo: a.mudo }
            })
            .collect();
        atualizar(&self.m_apps, v);
    }

    fn nivel(&mut self, i: i32, v: f32) {
        let v = if v.is_finite() { v.clamp(0.0, 1.0) } else { return };
        self.mexeu = Some(Instant::now());
        let Some(s) = &self.som else { return };
        if i < 0 {
            self.leitura.geral = v;
            s.pedir(som::Pedido::Geral(v));
        } else if let Some(a) = self.leitura.apps.get_mut(i as usize) {
            a.volume = v;
            s.pedir(som::Pedido::App(a.chave.clone(), v));
            self.mostrar_apps();
        }
    }

    fn mudo(&mut self, app: Option<usize>) {
        let Some(s) = &self.som else { return };
        match app {
            None => {
                self.leitura.mudo = !self.leitura.mudo;
                s.pedir(som::Pedido::MudoGeral(self.leitura.mudo));
            }
            Some(i) => {
                if let Some(a) = self.leitura.apps.get_mut(i) {
                    a.mudo = !a.mudo;
                    s.pedir(som::Pedido::MudoApp(a.chave.clone(), a.mudo));
                }
            }
        }
        self.mostrar_apps();
    }

    fn medida(&mut self, a: Amostra) {
        if self.medidor.is_none() {
            return;
        }
        let parte = |(u, t): (u64, u64)| if t == 0 { 0.0 } else { (u as f64 * 100.0 / t as f64) as f32 };
        let h = &mut self.historico;
        h[0].por(a.cpu);
        if let Some(g) = a.gpu {
            h[1].por(g);
        }
        if let Some(v) = a.vram {
            h[2].por(parte(v));
        }
        h[3].por(parte(a.memoria));
        match &a.quadros {
            Some(Ok(q)) if self.medindo => h[4].por(*q),
            Some(Err(e)) if self.medindo => {
                let e = format!("Não deu para contar os quadros: {e}");
                self.medindo = false;
                self.avisar("err", e);
            }
            _ => {}
        }
        if let Some(p) = &a.programas {
            self.programas = medidor::mais_usam(p.clone(), self.cfg.ordem, 40);
            self.mostrar_programas();
        }
        self.amostra = a;
        self.desenhar_medidas();
    }

    fn mostrar_programas(&self) {
        let v = self
            .programas
            .iter()
            .map(|p| Programa {
                nome: if p.pids.len() > 1 { format!("{} ({})", p.nome, p.pids.len()).into() } else { p.nome.as_str().into() },
                cpu: medidor::porcento(p.cpu).into(),
                memoria: medidor::tamanho(p.memoria).into(),
                gpu: medidor::porcento(p.gpu).into(),
                disco: medidor::velocidade(p.disco).into(),
                pode: p.pode,
            })
            .collect();
        atualizar(&self.m_programas, v);
    }

    fn desenhar_medidas(&self) {
        let a = &self.amostra;
        let gb = |v: Option<(u64, u64)>| v.map(|(u, t)| format!("{} de {}", medidor::tamanho(u), medidor::tamanho(t)));
        let detalhes = [
            "Uso do processador".to_string(),
            if a.gpu.is_some() || self.historico[1].vazio() { "Parte mais ocupada da placa".into() } else { "O Windows não informou".into() },
            match gb(a.vram) {
                Some(t) if a.vram_dividida => format!("{t}, dividida"),
                Some(t) => t,
                None => "O Windows não informou".into(),
            },
            gb(Some(a.memoria)).unwrap_or_default(),
            if self.medindo { "Quadros por segundo".into() } else { "Desligado".into() },
        ];
        let v = detalhes
            .into_iter()
            .enumerate()
            .map(|(i, detalhe)| {
                let h = &self.historico[i];
                let (topo, unid) = if i == 4 { (medidor::topo_de_quadros(h.maior()), "") } else { (100.0, "%") };
                let (linha, area) = h.desenho(topo, 238.0, 124.0);
                let vazio = h.vazio();
                Medida {
                    valor: h.ultimo().map_or("—".into(), |v| format!("{}{unid}", v.round())).into(),
                    detalhe: detalhe.into(),
                    linha: linha.into(),
                    area: area.into(),
                    topo: if vazio { "".into() } else { format!("{topo}{unid}").into() },
                    resumo: if vazio { "".into() } else { format!("média {}{unid} · máx. {}{unid}", h.media().round(), h.maior().round()).into() },
                }
            })
            .collect();
        atualizar(&self.m_medidas, v);
    }

    fn medir_quadros(&mut self) {
        self.medindo = !self.medindo && (sistema::em_teste() || janela::existe(self.alvo));
        self.historico[4].limpar();
        if let Some(m) = &self.medidor {
            m.pedir(medidor::Pedido::Quadros(self.medindo.then_some(self.alvo)));
        }
        if !self.medindo && !janela::existe(self.alvo) && !sistema::em_teste() {
            self.avisar("err", "Nenhuma janela na frente para medir.".into());
        }
        self.desenhar_medidas();
    }

    fn encerrar(&mut self) {
        let Some(p) = self.encerrar.take() else { return };
        std::thread::spawn(move || {
            let r: Vec<_> = p.pids.iter().map(|(pid, criado)| sistema::encerrar(*pid, *criado)).collect();
            // Processos do mesmo programa se fecham uns aos outros: basta um ter dado certo.
            let r = if r.iter().any(Result::is_ok) { Ok(()) } else { r.into_iter().next_back().unwrap_or(Ok(())) };
            pedir(Acao::Encerrou(p.nome, r));
        });
    }

    fn ler_galeria(&mut self) {
        if !self.visivel(GALERIA) {
            return;
        }
        self.lendo = true;
        let n = LEITURA.fetch_add(1, Ordering::Relaxed) + 1;
        let pasta = self.pasta();
        let prontas: Vec<_> = self.miniaturas.keys().cloned().collect();
        std::thread::spawn(move || {
            let v = galeria::listar(&pasta);
            pedir(Acao::Itens(n, v.clone()));
            let _mf = video::MfGuard::new();
            for (i, x) in v.iter().enumerate() {
                if LEITURA.load(Ordering::Relaxed) != n {
                    return;
                }
                if !prontas.iter().any(|(p, q)| *p == x.caminho && *q == x.quando)
                    && let Some(f) = galeria::miniatura(x)
                {
                    pedir(Acao::Miniatura(n, i, f));
                }
            }
        });
    }

    fn mostrar_itens(&self) {
        let v = self
            .itens
            .iter()
            .map(|i| {
                let m = self.miniaturas.get(&(i.caminho.clone(), i.quando));
                Item { nome: i.nome.as_str().into(), detalhe: galeria::detalhe(i).into(), video: i.video, pronta: m.is_some(), miniatura: m.cloned().unwrap_or_default() }
            })
            .collect();
        atualizar(&self.m_itens, v);
    }

    // -------------------------------------------------------- tudo que chega

    fn guardar_ajustes(&mut self) {
        if let Err(e) = self.cfg.gravar(&config::arquivo()) {
            self.avisar("err", format!("Os ajustes não foram salvos: {e}"));
        }
    }

    fn conferir<T>(&mut self, oque: &str, r: Result<T, String>) {
        if let Err(e) = r {
            self.avisar("err", format!("{oque}: {e}"));
        }
    }

    fn mudou(&mut self, n: Escolhas) {
        let antes = (self.cfg.win_g, self.cfg.atalhos, self.cfg.iniciar);
        let c = &mut self.cfg;
        c.win_g = n.win_g;
        c.atalhos = n.atalhos;
        // Sem atalho não há o que esperar escondido.
        c.iniciar = n.iniciar && (n.win_g || n.atalhos);
        c.escurecer = n.escurecer;
        c.tela = n.tela;
        c.fps60 = n.fps60;
        c.alta = n.alta;
        c.limite = n.limite.min(config::LIMITES.len() - 1);
        c.ponteiro = n.ponteiro;
        c.som_pc = n.som_pc;
        let (win_g, atalhos, iniciar) = (c.win_g, c.atalhos, c.iniciar);
        if antes.0 != win_g || antes.1 != atalhos {
            if let Err(e) = self.ligar_atalhos() {
                (self.cfg.win_g, self.cfg.atalhos) = (false, false);
                self.avisar("err", format!("Os atalhos não ligaram: {e}"));
            }
        }
        if antes.2 != iniciar
            && let Err(e) = atalho::definir_autoinicio(iniciar)
        {
            self.cfg.iniciar = antes.2;
            self.avisar("err", format!("O Windows não mudou a inicialização: {e}"));
        }
        if self.aberta {
            let quer = self.cfg.escurecer && !sistema::em_teste();
            if quer != self.veu.is_some() {
                self.veu = if quer { janela::Veu::novo(janela::tela_de(self.alvo).toda) } else { None };
                // O escuro entra por último: a barra e os widgets voltam para cima dele.
                self.arrumar();
                if let Some(h) = janela::hwnd(self.barra.window()) {
                    janela::modo(h, janela::ABERTA);
                }
            }
        }
        self.guardar_ajustes();
    }

    fn ligar_atalhos(&self) -> Result<(), String> {
        atalho::ajustar(atalho::Ligados { barra: self.cfg.win_g, captura: self.cfg.atalhos }, |p| pedir(Acao::Atalho(p)))
    }

    fn faz(&mut self, f: Faz, i: i32) {
        let n = i.max(0) as usize;
        let w = n.min(N - 1);
        match f {
            Faz::AbrirBarra => self.abrir_barra(),
            Faz::FecharBarra => self.fechar_barra(),
            Faz::Widget => {
                self.cfg.widgets[w].aberto = !self.cfg.widgets[w].aberto;
                self.arrumar();
                self.guardar_ajustes();
            }
            Faz::FecharWidget => {
                self.cfg.widgets[w].aberto = false;
                self.arrumar();
                self.guardar_ajustes();
                self.talvez_sair();
            }
            Faz::Fixar => {
                let c = &mut self.cfg.widgets[w];
                c.fixo = !c.fixo;
                if !c.fixo {
                    // Solto volta ao normal: nada de widget que não se consegue clicar.
                    (c.passa, c.opaco) = (false, 100.0);
                }
                self.arrumar();
                self.guardar_ajustes();
                self.talvez_sair();
            }
            Faz::Passar => {
                self.cfg.widgets[w].passa = !self.cfg.widgets[w].passa;
                self.arrumar();
                self.guardar_ajustes();
            }
            Faz::Foto => self.foto(),
            Faz::Gravar => self.gravar(),
            Faz::Microfone => self.microfone(),
            Faz::Reserva => match &self.reserva {
                Some(r) => r.parar(),
                None if self.video.is_none() => self.comecar(Quem::Reserva),
                None => {}
            },
            Faz::Guardar => self.guardar(),
            Faz::MudoGeral => self.mudo(None),
            Faz::MudoApp => self.mudo(Some(n)),
            Faz::SomDoWindows => {
                self.conferir("A tela de som não abriu", sistema::abrir_som_do_windows());
                self.fechar_barra();
            }
            Faz::Medida => {
                self.cfg.medida = n.min(4);
                self.guardar_ajustes();
            }
            Faz::Quadros => self.medir_quadros(),
            Faz::Ordem => {
                self.cfg.ordem = n.min(3);
                if let Some(p) = &self.amostra.programas {
                    self.programas = medidor::mais_usam(p.clone(), self.cfg.ordem, 40);
                }
                self.mostrar_programas();
                self.guardar_ajustes();
            }
            Faz::Encerrar => self.encerrar = self.programas.get(n).filter(|p| p.pode).cloned(),
            Faz::EncerrarSim => self.encerrar(),
            Faz::EncerrarNao => self.encerrar = None,
            Faz::AbrirCaptura => {
                if let Some(x) = self.itens.get(n) {
                    let r = sistema::abrir_arquivo(&x.caminho);
                    self.conferir("Não abriu", r);
                    self.fechar_barra();
                }
            }
            Faz::MostrarCaptura => {
                if let Some(x) = self.itens.get(n) {
                    let r = sistema::mostrar_na_pasta(&x.caminho);
                    self.conferir("Não abriu", r);
                    self.fechar_barra();
                }
            }
            Faz::Apagar => self.apagar = self.itens.get(n).map(|x| x.caminho.clone()),
            Faz::ApagarSim => {
                if let Some(p) = self.apagar.take() {
                    std::thread::spawn(move || {
                        let _com = sistema::Com::novo();
                        pedir(Acao::Apagou(sistema::para_a_lixeira(&p)));
                    });
                }
            }
            Faz::ApagarNao => self.apagar = None,
            Faz::EscolherPasta => {}
            Faz::AbrirPasta => {
                let r = sistema::abrir_pasta(&self.pasta());
                self.conferir("A pasta não abriu", r);
                self.fechar_barra();
            }
            Faz::PastaDeCostume => {
                self.cfg.pasta.clear();
                self.guardar_ajustes();
                self.ler_galeria();
            }
            Faz::Sair => {
                let _ = slint::quit_event_loop();
            }
        }
    }

    fn argumentos(&mut self, a: &[String]) {
        if a.iter().any(|x| x == "--barra") {
            self.abrir_barra();
        } else if !a.iter().any(|x| x == "--residente")
            && let Err(e) = self.abrir_app()
        {
            eprintln!("game-bar: {e}");
        }
    }

    fn tratar(&mut self, a: Acao) {
        match a {
            Acao::Faz(Faz::EscolherPasta, _) => return self.escolher_pasta(),
            Acao::Faz(f, i) => self.faz(f, i),
            Acao::Mudou(n) => self.mudou(n),
            Acao::Nivel(i, v) => self.nivel(i, v),
            Acao::Opaco(i, v) => {
                self.cfg.widgets[i].opaco = v.clamp(30.0, 100.0);
                self.guardar_ajustes();
            }
            Acao::Soltou(i) => {
                if let Some(h) = self.widgets[i].as_ref().and_then(|w| janela::hwnd(w.window())) {
                    let antes = janela::retangulo(h);
                    let r = lugar::encaixar(antes, &janela::telas());
                    if r != antes {
                        janela::mover(h, r.x, r.y);
                    }
                    if self.cfg.widgets[i].lugar != Some((r.x, r.y)) {
                        self.cfg.widgets[i].lugar = Some((r.x, r.y));
                        self.guardar_ajustes();
                    }
                }
            }
            Acao::Argumentos(a) => self.argumentos(&a),
            Acao::AppFechou => {
                self.fechar_app();
                self.arrumar_relogio();
                self.talvez_sair();
            }
            Acao::Atalho(p) => match p {
                atalho::Pedido::Barra if self.aberta => self.fechar_barra(),
                atalho::Pedido::Barra => self.abrir_barra(),
                atalho::Pedido::Foto => self.foto(),
                atalho::Pedido::Gravar => self.gravar(),
                atalho::Pedido::Microfone => self.microfone(),
                atalho::Pedido::Guardar => self.guardar(),
            },
            Acao::Relogio => {
                // Medindo com a barra fechada: acompanha a janela que está na frente.
                if self.medindo
                    && !self.aberta
                    && let Some(j) = janela::frente()
                    && j != self.alvo
                {
                    self.alvo = j;
                    self.historico[4].limpar();
                    if let Some(m) = &self.medidor {
                        m.pedir(medidor::Pedido::Quadros(Some(j)));
                    }
                }
            }
            Acao::SemAviso(n) => {
                if n == self.aviso_n {
                    self.aviso = (String::new(), "");
                    self.arrumar_indicador();
                    self.talvez_sair();
                }
            }
            Acao::IndicadorPronto => self.arrumar_indicador(),
            Acao::Foto(r) => {
                self.ocupado = false;
                match r {
                    Ok(_) => self.avisar("ok", "Foto salva.".into()),
                    Err(e) => self.avisar("err", format!("A foto não saiu: {e}")),
                }
                self.ler_galeria();
            }
            Acao::Gravador(q, a) => self.do_gravador(q, a),
            Acao::Som(l) => {
                if self.som.is_none() || self.mexeu.is_some_and(|m| m.elapsed() < Duration::from_millis(400)) {
                    return;
                }
                self.leitura = l;
                self.mostrar_apps();
            }
            Acao::Medida(a) => self.medida(*a),
            Acao::Encerrou(nome, r) => match r {
                Ok(()) => self.avisar("ok", format!("{nome} foi encerrado.")),
                Err(e) => self.avisar("err", format!("{nome}: {e}")),
            },
            Acao::Itens(n, v) => {
                if n != LEITURA.load(Ordering::Relaxed) {
                    return;
                }
                self.lendo = false;
                self.miniaturas.retain(|(p, q), _| v.iter().any(|i| i.caminho == *p && i.quando == *q));
                self.itens = v;
                self.mostrar_itens();
            }
            Acao::Miniatura(n, i, f) => {
                if n == LEITURA.load(Ordering::Relaxed)
                    && let Some(x) = self.itens.get(i)
                {
                    self.miniaturas.insert((x.caminho.clone(), x.quando), f.slint());
                    self.mostrar_itens();
                }
                return;
            }
            Acao::Apagou(r) => {
                match r {
                    Ok(()) => self.avisar("ok", "Captura na Lixeira.".into()),
                    Err(e) => self.avisar("err", format!("Não apagou: {e}")),
                }
                self.ler_galeria();
            }
        }
        self.mostrar();
    }

    /// A janela do Windows gira a fila de mensagens enquanto está aberta: por isso ela roda
    /// depois, com o estado solto.
    fn escolher_pasta(&mut self) {
        let dono = self
            .app
            .as_ref()
            .and_then(|a| janela::hwnd(a.window()))
            .or_else(|| self.widgets[lugar::AJUSTES].as_ref().and_then(|w| janela::hwnd(w.window())))
            .map(|h| h.0 as isize);
        slint::Timer::single_shot(Duration::ZERO, move || {
            let r = sistema::escolher_pasta(dono.map(|h| windows::Win32::Foundation::HWND(h as *mut _)));
            ESTADO.with_borrow_mut(|e| {
                let Some(e) = e else { return };
                match r {
                    Ok(Some(p)) => {
                        e.cfg.pasta = p.display().to_string();
                        e.guardar_ajustes();
                        e.ler_galeria();
                    }
                    Ok(None) => {}
                    Err(m) => e.avisar("err", format!("Não deu para escolher a pasta: {m}")),
                }
                e.mostrar();
            });
        });
    }
}

fn texto_de_encerrar(p: &medidor::Programa) -> (String, String) {
    let n = p.pids.len();
    let quantos = if n == 1 { "O programa fecha".to_string() } else { format!("Os {n} processos dele fecham") };
    (p.nome.clone(), format!("{quantos} na hora, sem perguntar. O que não foi salvo se perde."))
}

fn main() -> Result<(), slint::PlatformError> {
    if !fluent::single_instance("game-bar", |a| tratar(Acao::Argumentos(a))) {
        return Ok(());
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let residente = args.iter().any(|a| a == "--residente");
    let mut e = Estado::novo()?;
    // Sobra de uma reserva que não terminou bem.
    let _ = std::fs::remove_dir_all(fluent::data_dir("game-bar").join("reserva"));
    let atalhos = e.ligar_atalhos();
    if residente && (atalhos.is_err() || !(e.cfg.win_g || e.cfg.atalhos)) {
        return Ok(());
    }
    e.modelos(e.barra.global::<Dados>());
    e.mostrar();
    e.argumentos(&args);
    e.conferir("Os atalhos não ligaram", atalhos);
    e.mostrar();
    ESTADO.with_borrow_mut(|x| *x = Some(e));
    let r = slint::run_event_loop_until_quit();
    atalho::desligar();
    // Fecha o vídeo em andamento antes de sair.
    let e = ESTADO.with_borrow_mut(Option::take);
    drop(e);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_as_linhas_que_mudaram() {
        let m = VecModel::from(vec![1, 2, 3]);
        atualizar(&m, vec![1, 5]);
        assert_eq!(m.iter().collect::<Vec<_>>(), [1, 5]);
        atualizar(&m, vec![1, 5, 6, 7]);
        assert_eq!(m.iter().collect::<Vec<_>>(), [1, 5, 6, 7]);
    }

    #[test]
    fn encerrar_diz_o_que_vai_acontecer() {
        let p = |n| medidor::Programa { nome: "X".into(), pids: vec![(1, 0); n], ..Default::default() };
        assert!(texto_de_encerrar(&p(1)).1.starts_with("O programa fecha"));
        assert!(texto_de_encerrar(&p(3)).1.starts_with("Os 3 processos"));
    }
}
