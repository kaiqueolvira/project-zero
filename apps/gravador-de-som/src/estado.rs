//! O que a janela está mostrando e o que cada ação faz. Tudo que demora roda em outra thread e
//! volta por `na_tela`.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use slint::{ComponentHandle, Global, ModelRc, SharedString, VecModel, Weak};

use crate::ajustes::Ajustes;
use crate::biblioteca::{self, Catalogo, Item};
use crate::editar::{self, CANCELADO};
use crate::formato::{Formato, Qualidade, tamanho, tempo};
use crate::gravador::{self, Ev, Falha, Gravacao, Info, Interrompida, Pedido, Salvo};
use crate::mic::{self, ErroMic, Mic, TAXA};
use crate::onda::{Onda, comandos};
use crate::sistema;
use crate::tocador::{Tocador, VELOCIDADES};
use crate::{App, Gravada, Marca, S};

thread_local! {
    static E: RefCell<Option<Estado>> = const { RefCell::new(None) };
    static TIQUE: slint::Timer = slint::Timer::default();
    static AVISO: slint::Timer = slint::Timer::default();
}

/// Roda agora, se o estado não estiver em uso.
pub fn com<R>(f: impl FnOnce(&mut Estado) -> R) -> Option<R> {
    E.with(|e| {
        let mut e = e.try_borrow_mut().ok()?;
        let e = e.as_mut()?;
        let antes = e.lugar();
        let r = f(e);
        // O elemento que tinha o foco pode ter sumido da tela junto com a página.
        if e.lugar() != antes && e.dialogo.is_none() {
            focar();
        }
        e.ritmo();
        Some(r)
    })
}

/// Roda agora ou assim que o estado ficar livre; nada se perde.
pub fn entrega(f: impl FnOnce(&mut Estado) + 'static) {
    if E.with(|e| e.try_borrow_mut().is_ok()) {
        com(f);
    } else {
        slint::Timer::single_shot(Duration::from_millis(15), move || entrega(f));
    }
}

/// De qualquer thread para a da interface.
fn na_tela(f: impl FnOnce(&mut Estado) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || entrega(f));
}

pub fn focar() {
    slint::Timer::single_shot(Duration::ZERO, || {
        if let Some(ui) = E.with(|e| e.try_borrow().ok().and_then(|e| e.as_ref().filter(|e| e.dialogo.is_none()).and_then(|e| e.ui.upgrade()))) {
            ui.invoke_focar();
        }
    });
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Dialogo {
    Renomear,
    Exportar,
    Apagar,
    Trocar,
    Desistir,
    Sair,
}

enum Arrasto {
    Posicao,
    Ponta(bool),
    Novo(f64),
}

pub struct Estado {
    pub ui: Weak<App>,
    pub aj: Ajustes,
    ids_mic: Vec<String>,
    mics: (Vec<Mic>, Option<String>),
    formatos: Vec<Formato>,
    vigiada: Arc<Mutex<PathBuf>>,

    itens: Vec<Item>,
    visiveis: Vec<usize>,
    volta_lista: u64,
    catalogo: Catalogo,

    sel: Option<PathBuf>,
    pub dur: f64,
    pos: f64,
    onda: Option<Onda>,
    volta_onda: Arc<AtomicBool>,
    /// Quem desenha a onda segura isto enquanto lê o arquivo.
    lendo: Arc<Mutex<()>>,
    marcas: Vec<f64>,
    zoom: f64,
    vista: f64,
    tela: (f32, f32),
    arrasto: Option<Arrasto>,
    corte: Option<(f64, f64)>,
    ate: Option<f64>,
    mudo: f32,
    som: Tocador,

    grav: Option<Gravacao>,
    n_grav: u64,
    abrindo: bool,
    pausado: bool,
    nivel: f32,
    barras: u64,
    salvando: usize,
    raiz: PathBuf,
    perdidas: Vec<Interrompida>,

    tarefa: Option<Arc<AtomicBool>>,
    dialogo: Option<Dialogo>,
    fechando: bool,
}

fn lista(v: impl IntoIterator<Item = impl Into<SharedString>>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(v.into_iter().map(Into::into).collect::<Vec<SharedString>>()))
}

/// `hoje, 14:02`, `ontem, 9:10`, `03/12/2026, 14:02`.
fn quando(t: SystemTime) -> String {
    let t = chrono::DateTime::<chrono::Local>::from(t);
    let dias = (chrono::Local::now().date_naive() - t.date_naive()).num_days();
    let d = match dias {
        0 => "hoje".to_string(),
        1 => "ontem".to_string(),
        _ => t.format("%d/%m/%Y").to_string(),
    };
    format!("{d}, {}", t.format("%H:%M"))
}

/// Tempo por extenso, para o leitor de tela.
fn falado(s: f64) -> String {
    let s = s.max(0.0) as u64;
    let n = |v: u64, um: &str| format!("{v} {um}{}", if v == 1 { "" } else { "s" });
    match (s / 60, s % 60) {
        (0, s) => n(s, "segundo"),
        (m, s) => format!("{} e {}", n(m, "minuto"), n(s, "segundo")),
    }
}

pub fn iniciar(ui: &App) {
    let aj = Ajustes::ler();
    let dados = fluent::data_dir("gravador-de-som");
    let vigiada = Arc::new(Mutex::new(aj.pasta()));
    let som = Tocador::novo(aj.volume, |m| na_tela(move |e| e.nota("err", "Não deu para tocar", &format!("{}.", maiuscula(&m)), "")));
    let g = S::get(ui);
    g.set_volume(aj.volume);
    g.set_qualidades(lista(Qualidade::TODAS.map(|q| q.nome())));
    g.set_velocidades(lista(VELOCIDADES.map(|v| format!("{v}x").replace('.', ","))));
    let formatos = vec![aj.formato()];
    let mut e = Estado {
        ui: ui.as_weak(),
        ids_mic: vec![String::new()],
        mics: (Vec::new(), None),
        formatos,
        vigiada: vigiada.clone(),
        itens: Vec::new(),
        visiveis: Vec::new(),
        volta_lista: 0,
        catalogo: Catalogo::ler(dados.join("marcas.json")),
        sel: None,
        dur: 0.0,
        pos: 0.0,
        onda: None,
        volta_onda: Arc::default(),
        lendo: Arc::default(),
        marcas: Vec::new(),
        zoom: 1.0,
        vista: 0.0,
        tela: (600.0, 200.0),
        arrasto: None,
        corte: None,
        ate: None,
        mudo: 1.0,
        som,
        grav: None,
        n_grav: 0,
        abrindo: false,
        pausado: false,
        nivel: 0.0,
        barras: 0,
        salvando: 0,
        raiz: dados.join("em-andamento"),
        perdidas: Vec::new(),
        tarefa: None,
        dialogo: None,
        fechando: false,
        aj,
    };
    e.mostrar_ajustes();
    e.mostrar_mics();
    e.recarregar(None);
    e.status();
    e.procurar_perdidas();
    E.set(Some(e));

    std::thread::spawn(move || {
        crate::mf::iniciar();
        let f = crate::mf::disponiveis(&dados.join("prova"));
        let _ = std::fs::remove_dir(dados.join("prova"));
        na_tela(move |e| {
            e.formatos = f;
            e.mostrar_ajustes();
        });
    });
    // Vigia a pasta e os microfones: arquivos e aparelhos mudam por fora.
    std::thread::spawn(move || {
        let mut antes: (Option<SystemTime>, PathBuf) = Default::default();
        let mut mics = (Vec::new(), None);
        loop {
            let m = mic::listar();
            if m != mics {
                mics = m.clone();
                na_tela(move |e| {
                    e.mics = m;
                    e.mostrar_mics();
                });
            }
            let p = vigiada.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let agora = (std::fs::metadata(&p).and_then(|m| m.modified()).ok(), p);
            if agora != antes {
                let mesma = antes.1 == agora.1;
                antes = agora;
                if mesma {
                    na_tela(|e| e.recarregar(None));
                }
            }
            std::thread::sleep(Duration::from_secs(4));
        }
    });
}

/// Depois que a janela fecha: solta o estado antes de a thread acabar.
pub fn acabar() {
    TIQUE.with(|t| t.stop());
    AVISO.with(|t| t.stop());
    let e = E.take();
    drop(e);
}

fn maiuscula(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|p| p.to_uppercase().chain(c).collect()).unwrap_or_default()
}

// ---------------------------------------------------------------- ações

/// Ação de botão, menu ou tecla. As que abrem um diálogo do Windows não podem segurar o estado:
/// os relógios continuam rodando enquanto ele está aberto.
pub fn faz(a: &str) -> bool {
    let janela = || E.with(|e| e.try_borrow().ok()?.as_ref()?.ui.upgrade());
    match a {
        "focar" => {
            focar();
            true
        }
        "importar" => {
            if com(|e| e.livre()) != Some(true) {
                return false;
            }
            let Some(ui) = janela() else { return false };
            let v = sistema::escolhe_abrir(ui.window());
            entrega(|e| e.importar(v));
            true
        }
        "mudar-pasta" => {
            let Some(ui) = janela() else { return false };
            if let Some(p) = sistema::escolhe_pasta(ui.window()) {
                entrega(|e| e.mudar_pasta(Some(p)));
            }
            true
        }
        _ => com(|e| e.faz(a)).unwrap_or(false),
    }
}

pub fn confirmou() {
    if com(|e| e.dialogo) != Some(Some(Dialogo::Exportar)) {
        entrega(|e| e.confirmou());
        return;
    }
    let Some(Some((ui, de, f, q, canais))) = com(|e| {
        e.fechar_dialogo();
        let g = e.ui.upgrade()?;
        let s = S::get(&g);
        let f = *e.formatos.get(s.get_exp_formato().max(0) as usize)?;
        let r = (e.sel.clone()?, f, Qualidade::de(s.get_exp_qualidade()), s.get_exp_canais().clamp(0, 2) as u16);
        drop(s);
        Some((g, r.0, r.1, r.2, r.3))
    }) else {
        return;
    };
    let nome = de.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    if let Some(para) = sistema::escolhe_salvar(ui.window(), &nome, f) {
        entrega(move |e| e.exportar(de, para, f, q, canais));
    }
}

impl Estado {
    fn g(&self, f: impl FnOnce(S)) {
        if let Some(ui) = self.ui.upgrade() {
            f(S::get(&ui));
        }
    }

    fn lugar(&self) -> (bool, bool, bool, i32) {
        let pagina = self.ui.upgrade().map_or(0, |ui| S::get(&ui).get_pagina());
        (self.grav.is_some(), self.sel.is_some(), self.corte.is_some(), pagina)
    }

    /// O relógio da tela só anda quando há algo andando.
    fn ritmo(&self) {
        let quer = self.grav.is_some() || self.som.tocando();
        TIQUE.with(|t| {
            if quer && !t.running() {
                t.start(slint::TimerMode::Repeated, Duration::from_millis(33), || {
                    com(|e| e.tique());
                });
            } else if !quer && t.running() {
                t.stop();
            }
        });
    }

    /// Sem gravação, diálogo ou tarefa no caminho.
    fn livre(&mut self) -> bool {
        if self.grav.is_some() || self.dialogo.is_some() {
            return false;
        }
        if self.tarefa.is_some() {
            self.aviso("Espere a tarefa atual terminar", "");
            return false;
        }
        true
    }

    fn faz(&mut self, a: &str) -> bool {
        let gravando = self.grav.is_some();
        let ouvindo = !gravando && self.sel.is_some();
        match a {
            "gravar" => self.gravar(),
            "pausar" | "espaco" if gravando => {
                if let (Some(g), false) = (&self.grav, self.abrindo) {
                    g.pausar(!self.pausado);
                }
            }
            "marcar" if gravando => {
                if let Some(g) = &self.grav {
                    g.marcar();
                }
            }
            "marcar" if ouvindo => self.marcar(),
            "tocar" | "espaco" | "pausar" if ouvindo => self.tocar(),
            "menos10" if ouvindo => self.ir(self.pos - 10.0),
            "mais30" if ouvindo => self.ir(self.pos + 30.0),
            "menos5" if ouvindo => self.ir(self.pos - 5.0),
            "mais5" if ouvindo => self.ir(self.pos + 5.0),
            "comeco" if ouvindo => self.ir(0.0),
            "final" if ouvindo => self.ir(self.dur),
            "mais-zoom" if ouvindo => self.ampliar(self.zoom * 2.0, self.pos),
            "menos-zoom" if ouvindo => self.ampliar(self.zoom / 2.0, self.pos),
            "mudo" => {
                let v = if self.aj.volume > 0.0 { 0.0 } else { self.mudo.max(0.1) };
                if v == 0.0 {
                    self.mudo = self.aj.volume;
                }
                self.volume(v);
                self.g(|s| s.set_volume(v));
                self.aj.gravar();
            }
            "cortar" if ouvindo => {
                self.corte = match self.corte {
                    Some(_) => None,
                    None if self.dur < 0.2 => {
                        self.aviso("Curta demais para cortar", "");
                        return true;
                    }
                    None => Some((self.dur * 0.1, self.dur * 0.9)),
                };
                self.mostrar_corte();
                self.status();
            }
            "corte-inicio" | "corte-fim" if ouvindo => {
                let (p, d) = (self.pos, self.dur);
                if let Some((x, y)) = &mut self.corte {
                    if a == "corte-inicio" {
                        *x = p;
                        if *y <= *x {
                            *y = d;
                        }
                    } else {
                        *y = p;
                        if *x >= *y {
                            *x = 0.0;
                        }
                    }
                }
                self.mostrar_corte();
            }
            "corte-ouvir" if ouvindo => {
                if let Some((x, y)) = self.corte {
                    self.ir(x);
                    self.ate = Some(y);
                    self.som.tocar(true);
                    self.mostrar_tocando();
                }
            }
            "corte-copia" if ouvindo => self.cortar(false),
            "corte-trocar" if ouvindo => {
                if self.livre() {
                    self.abrir_dialogo(Dialogo::Trocar, "Substituir o original?", "O arquivo cortado fica no lugar do original, e o original vai para a Lixeira.", "Substituir");
                }
            }
            "renomear" if ouvindo => {
                if self.livre() {
                    let n = self.nome();
                    self.g(|s| {
                        s.set_dialogo_nome(n.into());
                        s.set_dialogo_erro("".into());
                    });
                    self.abrir_dialogo(Dialogo::Renomear, "Renomear gravação", "", "Renomear");
                }
            }
            "exportar" if ouvindo => {
                if self.livre() {
                    let i = self.formatos.iter().position(|f| *f == Formato::Mp3).unwrap_or(0) as i32;
                    self.g(|s| {
                        s.set_exp_formato(i);
                        s.set_exp_qualidade(0);
                        s.set_exp_canais(0);
                    });
                    self.exp_mudou();
                    self.abrir_dialogo(Dialogo::Exportar, "Exportar gravação", "Cria um arquivo novo. A gravação daqui não muda.", "Escolher onde salvar");
                }
            }
            "apagar" if ouvindo => {
                if self.livre() {
                    let t = format!("“{}” vai para a Lixeira do Windows.", self.nome());
                    self.abrir_dialogo(Dialogo::Apagar, "Apagar gravação?", &t, "Apagar");
                }
            }
            "desistir" => {
                if self.livre() {
                    self.abrir_dialogo(Dialogo::Desistir, "Descartar a gravação interrompida?", "O som dela vai para a Lixeira do Windows.", "Descartar");
                }
            }
            "recuperar" => self.recuperar(),
            "copiar" if ouvindo => {
                if let (Some(ui), Some(p)) = (self.ui.upgrade(), &self.sel) {
                    match sistema::copiar_arquivo(ui.window(), p) {
                        Ok(()) => self.aviso("Arquivo copiado", "Cole em uma pasta ou em uma mensagem."),
                        Err(m) => self.nota("err", "Não deu para copiar", &format!("{}.", maiuscula(&m)), ""),
                    }
                }
            }
            "mostrar" if ouvindo => {
                if let Some(p) = self.sel.clone() {
                    std::thread::spawn(move || sistema::mostrar_na_pasta(&p));
                }
            }
            "abrir-pasta" => {
                let p = self.aj.pasta();
                if p.is_dir() {
                    sistema::abrir(&p.to_string_lossy());
                } else {
                    self.aviso("A pasta ainda não existe", "Ela é criada na primeira gravação.");
                }
            }
            "pasta-padrao" => self.mudar_pasta(None),
            "privacidade" => sistema::abrir("ms-settings:privacy-microphone"),
            "nota-botao" => {
                sistema::abrir("ms-settings:privacy-microphone");
                self.nota("", "", "", "");
            }
            "fechar-nota" => self.nota("", "", "", ""),
            "ajustes" => self.g(|s| s.set_pagina(1)),
            "buscar" => self.g(|s| {
                if s.get_pagina() == 0 {
                    s.set_focar_busca(s.get_focar_busca() + 1);
                }
            }),
            "voltar" | "esc" => {
                let pagina = self.ui.upgrade().map_or(0, |ui| S::get(&ui).get_pagina());
                if pagina != 0 {
                    self.g(|s| s.set_pagina(0));
                } else if a == "esc" && self.corte.is_some() {
                    return self.faz("cortar");
                } else if ouvindo && (a == "voltar" || self.estreita()) {
                    self.escolher(None);
                } else {
                    return false;
                }
            }
            "cima" | "baixo" if !gravando && !self.visiveis.is_empty() => {
                let i = self.linha();
                let n = self.visiveis.len() as i32;
                let j = if i < 0 { 0 } else { (i + if a == "cima" { -1 } else { 1 }).clamp(0, n - 1) };
                if j != i {
                    self.escolher_linha(j);
                }
            }
            "cancelar-tarefa" => {
                if let Some(c) = &self.tarefa {
                    c.store(true, Ordering::Relaxed);
                }
            }
            _ => return false,
        }
        true
    }

    fn estreita(&self) -> bool {
        self.ui.upgrade().is_some_and(|ui| ui.window().size().width as f32 / ui.window().scale_factor() < 760.0)
    }

    // ------------------------------------------------------------ avisos e diálogos

    /// Aviso que fica até a pessoa fechar. Título vazio tira o aviso.
    fn nota(&self, tipo: &str, titulo: &str, texto: &str, botao: &str) {
        self.g(|s| {
            s.set_nota_tipo(tipo.into());
            s.set_nota_titulo(titulo.into());
            s.set_nota_texto(texto.into());
            s.set_nota_botao(botao.into());
        });
    }

    fn aviso(&self, titulo: &str, texto: &str) {
        self.g(|s| {
            s.set_toast_titulo(titulo.into());
            s.set_toast_texto(texto.into());
            s.set_toast(true);
        });
        AVISO.with(|t| {
            t.start(slint::TimerMode::SingleShot, Duration::from_secs(4), || {
                com(|e| e.g(|s| s.set_toast(false)));
            })
        });
    }

    fn abrir_dialogo(&mut self, d: Dialogo, titulo: &str, texto: &str, sim: &str) {
        self.dialogo = Some(d);
        let id = match d {
            Dialogo::Renomear => "renomear",
            Dialogo::Exportar => "exportar",
            Dialogo::Apagar => "apagar",
            Dialogo::Trocar => "trocar",
            Dialogo::Desistir => "desistir",
            Dialogo::Sair => "sair",
        };
        self.g(|s| {
            s.set_dialogo_titulo(titulo.into());
            s.set_dialogo_texto(texto.into());
            s.set_dialogo_sim(sim.into());
            s.set_dialogo_nao(if d == Dialogo::Sair { "Continuar aqui" } else { "Cancelar" }.into());
            s.set_dialogo(id.into());
        });
    }

    pub fn fechar_dialogo(&mut self) {
        self.dialogo = None;
        self.g(|s| s.set_dialogo("".into()));
    }

    fn confirmou(&mut self) {
        match self.dialogo {
            Some(Dialogo::Renomear) => self.renomear(),
            Some(Dialogo::Apagar) => {
                self.fechar_dialogo();
                self.apagar();
            }
            Some(Dialogo::Trocar) => {
                self.fechar_dialogo();
                self.cortar(true);
            }
            Some(Dialogo::Desistir) => {
                self.fechar_dialogo();
                let Some(i) = self.perdidas.first().cloned() else { return };
                self.trabalhar(
                    "Descartando",
                    false,
                    move |_, _| gravador::desistir(&i.dir),
                    |e, r| {
                        if let Err(m) = r {
                            e.nota("err", "Não deu para descartar", &format!("{}.", maiuscula(&m)), "");
                        }
                        e.procurar_perdidas();
                    },
                );
            }
            Some(Dialogo::Sair) => {
                self.fechar_dialogo();
                self.fechando = true;
                if let Some(g) = &self.grav {
                    g.parar();
                }
                self.sair_se_der();
            }
            _ => {}
        }
    }

    pub fn pode_sair(&mut self) -> bool {
        if self.grav.is_some() {
            if self.dialogo != Some(Dialogo::Sair) {
                self.abrir_dialogo(Dialogo::Sair, "Parar a gravação e sair?", "O que já foi gravado é salvo antes de fechar.", "Salvar e sair");
            }
            return false;
        }
        // Na segunda vez fecha mesmo: o que não terminou de ser salvo é recuperado ao abrir.
        if (self.salvando > 0 || self.tarefa.is_some()) && !self.fechando {
            self.fechando = true;
            self.aviso("Terminando antes de fechar", "Feche de novo para sair já.");
            return false;
        }
        true
    }

    fn sair_se_der(&self) {
        if self.fechando && self.grav.is_none() && self.salvando == 0 && self.tarefa.is_none() {
            let _ = slint::quit_event_loop();
        }
    }

    fn status(&self) {
        let Some(ui) = self.ui.upgrade() else { return };
        let s = S::get(&ui);
        let gravando = self.grav.is_some();
        s.set_modo(if gravando { "gravar" } else if self.sel.is_some() { "ouvir" } else { "" }.into());
        ui.set_modo(if gravando && self.pausado { "PAUSA" } else if gravando { "GRAVANDO" } else if self.corte.is_some() { "CORTE" } else { "NORMAL" }.into());
        ui.set_contexto(self.aj.pasta().file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default().into());
        let ligado = gravando && !self.pausado && !self.abrindo;
        ui.set_estado(if ligado { "microfone ligado" } else { "microfone desligado" }.into());
        ui.set_estado_tipo(if ligado { "err" } else { "" }.into());
        let n = self.itens.len();
        ui.set_fim(if n == 1 { "1 gravação".into() } else { format!("{n} gravações") }.into());
    }

    /// Faz algo demorado fora da tela, uma coisa por vez.
    fn trabalhar<R: Send + 'static>(
        &mut self,
        nome: &str,
        cancela: bool,
        f: impl FnOnce(&dyn Fn(f32), &AtomicBool) -> R + Send + 'static,
        depois: impl FnOnce(&mut Estado, R) + Send + 'static,
    ) {
        let parar = Arc::new(AtomicBool::new(false));
        self.tarefa = Some(parar.clone());
        self.g(|s| {
            s.set_tarefa(nome.into());
            s.set_tarefa_parte(0.0);
            s.set_tarefa_cancela(cancela);
        });
        std::thread::spawn(move || {
            let r = f(&|p| na_tela(move |e| e.g(|s| s.set_tarefa_parte(p))), &parar);
            na_tela(move |e| {
                e.tarefa = None;
                e.mostrar_tarefa();
                depois(e, r);
                e.sair_se_der();
            });
        });
    }

    fn mostrar_tarefa(&self) {
        if self.tarefa.is_none() {
            self.g(|s| {
                s.set_tarefa(if self.salvando > 0 { "Salvando a gravação" } else { "" }.into());
                s.set_tarefa_parte(0.0);
                s.set_tarefa_cancela(false);
            });
        }
    }

    // ------------------------------------------------------------ ajustes

    fn mostrar_mics(&mut self) {
        let (v, padrao) = &self.mics;
        let mut nomes = vec![match padrao {
            Some(p) => format!("Padrão do Windows ({p})"),
            None => "Padrão do Windows".into(),
        }];
        self.ids_mic = vec![String::new()];
        for m in v {
            nomes.push(m.nome.clone());
            self.ids_mic.push(m.id.clone());
        }
        let mut i = self.ids_mic.iter().position(|m| *m == self.aj.mic);
        if i.is_none() {
            // O escolhido está fora da tomada: continua escolhido, com aviso.
            nomes.push(format!("{} (desligado)", self.aj.mic_nome));
            self.ids_mic.push(self.aj.mic.clone());
            i = Some(nomes.len() - 1);
        }
        self.g(|s| {
            s.set_mics(lista(nomes));
            s.set_mic(i.unwrap_or(0) as i32);
        });
    }

    /// O formato escolhido, ou outro se este Windows não o grava.
    fn formato(&self) -> Formato {
        let f = self.aj.formato();
        if self.formatos.contains(&f) { f } else { self.formatos.first().copied().unwrap_or(Formato::Wav) }
    }

    fn mostrar_ajustes(&self) {
        let f = self.formato();
        self.g(|s| {
            s.set_formatos(lista(self.formatos.iter().map(|f| f.nome())));
            s.set_formato(self.formatos.iter().position(|x| *x == f).unwrap_or(0) as i32);
            s.set_qualidade(self.aj.qualidade.clamp(0, 2));
            s.set_tem_qualidade(!f.sem_perdas());
            s.set_canais(self.aj.canais as i32 - 1);
            s.set_pasta(self.aj.pasta().to_string_lossy().into_owned().into());
            s.set_pasta_padrao(self.aj.pasta.is_none());
        });
    }

    pub fn ajustou(&mut self) {
        let Some(ui) = self.ui.upgrade() else { return };
        let s = S::get(&ui);
        if let Some(id) = self.ids_mic.get(s.get_mic().max(0) as usize) {
            if *id != self.aj.mic {
                self.aj.mic = id.clone();
                self.aj.mic_nome = self.mics.0.iter().find(|m| m.id == *id).map(|m| m.nome.clone()).unwrap_or_default();
            }
        }
        if let Some(f) = self.formatos.get(s.get_formato().max(0) as usize) {
            self.aj.formato = f.ext().into();
        }
        self.aj.qualidade = s.get_qualidade().clamp(0, 2);
        self.aj.canais = (s.get_canais() + 1).clamp(1, 2) as u16;
        self.aj.gravar();
        s.set_tem_qualidade(!self.formato().sem_perdas());
    }

    fn mudar_pasta(&mut self, p: Option<PathBuf>) {
        if self.grav.is_some() {
            return;
        }
        self.escolher(None);
        self.aj.pasta = p.filter(|p| *p != sistema::pasta_padrao());
        self.aj.gravar();
        *self.vigiada.lock().unwrap_or_else(|e| e.into_inner()) = self.aj.pasta();
        self.itens.clear();
        self.filtrar();
        self.mostrar_ajustes();
        self.recarregar(None);
    }

    pub fn exp_mudou(&self) {
        self.g(|s| {
            let f = self.formatos.get(s.get_exp_formato().max(0) as usize);
            s.set_exp_tem_qualidade(f.is_some_and(|f| !f.sem_perdas()));
        });
    }

    // ------------------------------------------------------------ lista

    /// Lê a pasta de novo e, no fim, escolhe um arquivo se for pedido.
    fn recarregar(&mut self, escolher: Option<PathBuf>) {
        self.volta_lista += 1;
        let (volta, pasta) = (self.volta_lista, self.aj.pasta());
        let sabidas: Vec<Item> = self.itens.iter().filter(|i| i.dur.is_some()).cloned().collect();
        std::thread::spawn(move || {
            let mut v = biblioteca::listar(&pasta);
            for i in &mut v {
                i.dur = sabidas.iter().find(|s| s.caminho == i.caminho && s.tam == i.tam && s.quando == i.quando).and_then(|s| s.dur);
            }
            let faltam: Vec<PathBuf> = v.iter().filter(|i| i.dur.is_none()).map(|i| i.caminho.clone()).collect();
            na_tela(move |e| {
                // Uma leitura mais nova já está a caminho, mas o pedido de escolher não se perde.
                if e.volta_lista == volta || escolher.is_some() {
                    e.itens = v;
                    e.filtrar();
                    let sumiu = e.sel.as_ref().is_some_and(|s| !e.itens.iter().any(|i| i.caminho == *s));
                    if escolher.is_some() && e.grav.is_none() {
                        e.escolher(escolher);
                    } else if sumiu && e.tarefa.is_none() {
                        e.escolher(None);
                    }
                    e.status();
                }
            });
            let mut lote = Vec::new();
            let total = faltam.len();
            for (k, p) in faltam.into_iter().enumerate() {
                let d = crate::fonte::abrir(&p).map_or(-1.0, |f| f.duracao());
                lote.push((p, d));
                if lote.len() >= 20 || k + 1 == total {
                    let l = std::mem::take(&mut lote);
                    na_tela(move |e| {
                        for (p, d) in l {
                            if let Some(i) = e.itens.iter_mut().find(|i| i.caminho == p) {
                                i.dur = Some(d);
                            }
                        }
                        e.filtrar();
                        e.mostrar_meta();
                    });
                }
            }
        });
    }

    pub fn filtrar(&mut self) {
        let Some(ui) = self.ui.upgrade() else { return };
        let s = S::get(&ui);
        let b = biblioteca::simples(s.get_busca().trim());
        self.visiveis = (0..self.itens.len()).filter(|i| b.is_empty() || biblioteca::simples(&self.itens[*i].nome).contains(&b)).collect();
        let v: Vec<Gravada> = self
            .visiveis
            .iter()
            .map(|i| {
                let i = &self.itens[*i];
                let d = match i.dur {
                    Some(d) if d >= 0.0 => tempo(d, false),
                    Some(_) => "não abre".into(),
                    None => "…".into(),
                };
                Gravada {
                    nome: i.nome.as_str().into(),
                    detalhe: format!("{} · {d} · {}", quando(i.quando), tamanho(i.tam)).into(),
                    selecionada: self.sel.as_ref() == Some(&i.caminho),
                }
            })
            .collect();
        s.set_lista(ModelRc::new(VecModel::from(v)));
        s.set_total(self.itens.len() as i32);
        s.set_escolhida(self.linha());
    }

    fn linha(&self) -> i32 {
        self.visiveis.iter().position(|i| self.sel.as_ref() == Some(&self.itens[*i].caminho)).map_or(-1, |i| i as i32)
    }

    pub fn escolher_linha(&mut self, i: i32) {
        let p = self.visiveis.get(i.max(0) as usize).map(|i| self.itens[*i].caminho.clone());
        if self.grav.is_none() && self.dialogo.is_none() && p.is_some() && p != self.sel {
            self.escolher(p);
        }
    }

    fn item(&self) -> Option<&Item> {
        self.itens.iter().find(|i| Some(&i.caminho) == self.sel.as_ref())
    }

    fn nome(&self) -> String {
        self.sel.as_ref().and_then(|p| p.file_stem()).unwrap_or_default().to_string_lossy().into_owned()
    }

    fn mostrar_meta(&self) {
        if let Some(i) = self.item() {
            let ext = i.caminho.extension().unwrap_or_default().to_string_lossy().to_uppercase();
            let t = format!("{} · {} · {ext}", quando(i.quando), tamanho(i.tam));
            self.g(|s| s.set_meta(t.into()));
        }
    }

    /// Abre uma gravação (parada, no começo) ou nenhuma.
    fn escolher(&mut self, p: Option<PathBuf>) {
        self.volta_onda.store(true, Ordering::Relaxed);
        self.sel = p;
        self.corte = None;
        self.ate = None;
        self.arrasto = None;
        self.onda = None;
        (self.zoom, self.vista, self.pos) = (1.0, 0.0, 0.0);
        let item = self.item().map(|i| (i.tam, i.dur));
        self.dur = item.and_then(|i| i.1).unwrap_or(0.0).max(0.0);
        self.marcas = match (&self.sel, item) {
            (Some(p), Some((tam, _))) => self.catalogo.marcas(p, tam),
            _ => Vec::new(),
        };
        match self.sel.clone() {
            Some(p) => {
                self.som.abrir(p.clone());
                self.desenhar_arquivo(p);
            }
            None => drop(self.som.fechar()),
        }
        let nome = self.nome();
        self.g(|s| {
            s.set_nome(nome.into());
            s.set_carregando(self.sel.is_some());
            s.set_corte_modo(0);
        });
        self.mostrar_meta();
        self.mostrar_tocando();
        self.mostrar_corte();
        self.filtrar();
        self.status();
    }

    /// Lê o arquivo inteiro para desenhar a onda, mostrando aos poucos.
    fn desenhar_arquivo(&mut self, p: PathBuf) {
        let parar = Arc::new(AtomicBool::new(false));
        self.volta_onda = parar.clone();
        let lendo = self.lendo.clone();
        std::thread::spawn(move || {
            let _guarda = lendo.lock().unwrap_or_else(|e| e.into_inner());
            if parar.load(Ordering::Relaxed) {
                return;
            }
            let mut f = match crate::fonte::abrir(&p) {
                Ok(f) => f,
                Err(m) => {
                    return na_tela(move |e| {
                        if !parar.load(Ordering::Relaxed) {
                            e.g(|s| s.set_carregando(false));
                            e.nota("err", "Esta gravação não abre", &format!("{}.", maiuscula(&m)), "");
                        }
                    });
                }
            };
            let previa = f.duracao();
            let mut buf = Vec::new();
            let mut tem = f.ler(&mut buf);
            let mut onda = Onda::nova(f.taxa());
            let mut mostrei = std::time::Instant::now();
            while tem {
                if parar.load(Ordering::Relaxed) {
                    return;
                }
                onda.somar(&buf);
                buf.clear();
                if mostrei.elapsed() > Duration::from_millis(700) {
                    mostrei = std::time::Instant::now();
                    let (o, parar) = (onda.clone(), parar.clone());
                    na_tela(move |e| {
                        if !parar.load(Ordering::Relaxed) {
                            e.dur = previa.max(o.duracao());
                            e.onda = Some(o);
                            e.desenhar();
                        }
                    });
                }
                tem = f.ler(&mut buf);
            }
            onda.acabar();
            na_tela(move |e| {
                if !parar.load(Ordering::Relaxed) {
                    // A duração contada vale mais que a escrita no arquivo.
                    e.dur = onda.duracao();
                    e.onda = Some(onda);
                    e.g(|s| s.set_carregando(false));
                    e.desenhar();
                }
            });
        });
    }

    // ------------------------------------------------------------ onda e posição

    pub fn mediu(&mut self, w: f32, h: f32) {
        if w >= 1.0 && h >= 1.0 && (w, h) != self.tela {
            self.tela = (w, h);
            self.barras = u64::MAX;
            if self.grav.is_none() {
                self.desenhar();
            }
        }
    }

    fn largura(&self) -> f64 {
        (self.dur / self.zoom).max(0.001)
    }

    fn x(&self, t: f64) -> f32 {
        ((t - self.vista) / self.largura()) as f32
    }

    fn tempo_em(&self, x: f32) -> f64 {
        (self.vista + x as f64 * self.largura()).clamp(0.0, self.dur)
    }

    fn desenhar(&mut self) {
        self.vista = self.vista.clamp(0.0, (self.dur - self.largura()).max(0.0));
        let n = (self.tela.0 / 3.0) as usize;
        let c = match &self.onda {
            Some(o) => comandos(&o.barras(self.vista, self.vista + self.largura(), n), self.tela.1),
            None => String::new(),
        };
        let marcas: Vec<Marca> = self.marcas.iter().map(|m| Marca { texto: tempo(*m, true).into(), x: self.x(*m) }).collect();
        let d = self.dur.max(0.001);
        self.g(|s| {
            s.set_onda(c.into());
            s.set_marcas(ModelRc::new(VecModel::from(marcas)));
            s.set_dur_texto(tempo(self.dur, true).into());
            s.set_vista_a((self.vista / d) as f32);
            s.set_vista_b(((self.vista + self.largura()) / d) as f32);
            s.set_zoom(if self.zoom < 10.0 { format!("{:.1}x", self.zoom).replace(".0", "").replace('.', ",") } else { format!("{:.0}x", self.zoom) }.into());
            s.set_pode_mais(self.zoom < self.zoom_max());
            s.set_pode_menos(self.zoom > 1.0);
        });
        self.mostrar_pos();
        self.mostrar_corte();
    }

    /// Até caberem 2 s na tela.
    fn zoom_max(&self) -> f64 {
        (self.dur / 2.0).max(1.0)
    }

    /// Muda o zoom sem tirar `centro` do lugar dele na tela.
    fn ampliar(&mut self, z: f64, centro: f64) {
        let mut x = self.x(centro) as f64;
        if !(0.0..=1.0).contains(&x) {
            x = 0.5;
        }
        self.zoom = z.clamp(1.0, self.zoom_max());
        self.vista = centro - x * self.largura();
        self.desenhar();
    }

    pub fn rodou(&mut self, x: f32, d: f32, lado: bool) {
        if lado {
            self.vista -= d.signum() as f64 * self.largura() * 0.1;
            self.desenhar();
        } else if d != 0.0 {
            self.ampliar(self.zoom * if d > 0.0 { 1.25 } else { 0.8 }, self.tempo_em(x));
        }
    }

    fn mostrar_pos(&self) {
        self.g(|s| {
            s.set_pos_texto(tempo(self.pos, true).into());
            s.set_pos((self.pos / self.dur.max(0.001)) as f32);
            s.set_cursor(self.x(self.pos));
        });
    }

    fn mostrar_tocando(&self) {
        self.g(|s| s.set_tocando(self.som.tocando()));
    }

    pub fn ir(&mut self, t: f64) {
        self.pos = t.clamp(0.0, self.dur);
        self.ate = None;
        self.som.ir(self.pos);
        self.mostrar_pos();
        self.seguir();
    }

    /// Com zoom, a tela acompanha a posição.
    fn seguir(&mut self) {
        let x = self.x(self.pos);
        if self.zoom > 1.0 && !(0.0..=0.97).contains(&x) && self.arrasto.is_none() {
            self.vista = self.pos - self.largura() * 0.1;
            self.desenhar();
        }
    }

    fn tocar(&mut self) {
        let sim = !self.som.tocando();
        if sim && self.pos >= self.dur - 0.05 {
            self.ir(0.0);
        }
        self.ate = None;
        self.som.tocar(sim);
        self.mostrar_tocando();
    }

    pub fn volume(&mut self, v: f32) {
        self.aj.volume = v.clamp(0.0, 1.0);
        self.som.volume(self.aj.volume);
    }

    pub fn velocidade(&mut self) {
        self.g(|s| self.som.velocidade(*VELOCIDADES.get(s.get_velocidade().max(0) as usize).unwrap_or(&1.0)));
    }

    pub fn repetir(&mut self) {
        self.g(|s| self.som.repetir(s.get_repetir()));
    }

    pub fn apertou(&mut self, x: f32) {
        let t = self.tempo_em(x);
        if let Some((a, b)) = self.corte {
            let perto = |p: f64| (self.x(p) - x).abs() * self.tela.0;
            let (da, db) = (perto(a), perto(b));
            self.arrasto = Some(if da.min(db) <= 12.0 { Arrasto::Ponta(db < da) } else { Arrasto::Novo(t) });
        } else {
            self.ir(t);
            self.arrasto = Some(Arrasto::Posicao);
        }
    }

    pub fn arrastou(&mut self, x: f32) {
        let t = self.tempo_em(x);
        match (&self.arrasto, self.corte) {
            (Some(Arrasto::Posicao), _) => return self.ir(t),
            (Some(Arrasto::Ponta(fim)), Some((a, b))) => {
                // Passar por cima da outra ponta troca as duas de papel.
                let fixo = if *fim { a } else { b };
                self.arrasto = Some(Arrasto::Ponta(t > fixo));
                self.corte = Some((t.min(fixo), t.max(fixo)));
            }
            (Some(Arrasto::Novo(ini)), Some(_)) if (self.x(*ini) - x).abs() * self.tela.0 > 5.0 => {
                self.corte = Some((ini.min(t), ini.max(t)));
            }
            _ => return,
        }
        self.mostrar_corte();
    }

    pub fn soltou(&mut self) {
        if let Some(Arrasto::Novo(t)) = self.arrasto.take() {
            // Só um clique: procura, sem mexer no trecho.
            if self.corte.is_some_and(|(a, b)| (a - t).abs() > 1e-9 && (b - t).abs() > 1e-9) {
                self.ir(t);
            }
        }
    }

    fn trechos(&self) -> Option<Vec<(f64, f64)>> {
        let (a, b) = self.corte?;
        let manter = self.ui.upgrade().is_none_or(|ui| S::get(&ui).get_corte_modo() == 0);
        Some(editar::trechos(manter, a, b, self.dur))
    }

    pub fn mostrar_corte(&self) {
        self.g(|s| {
            s.set_cortando(self.corte.is_some());
            let Some((a, b)) = self.corte else { return };
            let fica: f64 = self.trechos().unwrap_or_default().iter().map(|t| t.1.min(self.dur) - t.0).sum();
            s.set_corte_a(self.x(a));
            s.set_corte_b(self.x(b));
            s.set_corte_ini(tempo(a, true).into());
            s.set_corte_fim(tempo(b, true).into());
            s.set_corte_sobra(format!("A gravação fica com {}.", tempo(fica, true)).into());
            s.set_corte_vale(fica >= 0.05 && fica < self.dur - 0.001);
        });
    }

    // ------------------------------------------------------------ marcas

    fn marcar(&mut self) {
        let p = self.pos;
        if self.marcas.iter().any(|m| (m - p).abs() < 0.05) {
            return;
        }
        self.marcas.push(p);
        self.marcas.sort_by(f64::total_cmp);
        self.guardar_marcas();
    }

    pub fn tirar_marca(&mut self, i: i32) {
        if (i as usize) < self.marcas.len() {
            self.marcas.remove(i as usize);
            self.guardar_marcas();
        }
    }

    pub fn ir_marca(&mut self, i: i32) {
        if let Some(m) = self.marcas.get(i as usize).copied() {
            self.ir(m);
        }
    }

    fn guardar_marcas(&mut self) {
        if let Some((p, tam)) = self.item().map(|i| (i.caminho.clone(), i.tam)) {
            self.catalogo.definir(&p, tam, &self.marcas);
        }
        self.desenhar();
    }

    fn marcar_arquivo(&mut self, p: &Path, m: &[f64]) {
        if let Ok(d) = std::fs::metadata(p) {
            self.catalogo.definir(p, d.len(), m);
        }
    }

    // ------------------------------------------------------------ arquivos

    /// Solta o arquivo aberto. Quem recebe espera, fora da tela, até ele estar mesmo livre.
    fn soltar(&mut self) -> impl FnOnce() + Send + 'static {
        self.volta_onda.store(true, Ordering::Relaxed);
        let (som, lendo) = (self.som.fechar(), self.lendo.clone());
        self.mostrar_tocando();
        move || {
            let _ = som.recv_timeout(Duration::from_secs(3));
            drop(lendo.lock());
        }
    }

    fn renomear(&mut self) {
        let Some(p) = self.sel.clone() else { return self.fechar_dialogo() };
        let novo = self.ui.upgrade().map(|ui| S::get(&ui).get_dialogo_nome().to_string()).unwrap_or_default();
        if let Err(m) = biblioteca::limpar_nome(&novo) {
            return self.g(|s| s.set_dialogo_erro(m.into()));
        }
        if self.tarefa.is_some() {
            return;
        }
        let solta = self.soltar();
        self.trabalhar(
            "Renomeando",
            false,
            move |_, _| {
                solta();
                (biblioteca::renomear(&p, &novo), p)
            },
            |e, (r, p)| match r {
                Ok(q) => {
                    e.fechar_dialogo();
                    e.catalogo.mudou_nome(&p, &q);
                    e.recarregar(Some(q));
                }
                Err(m) => {
                    e.g(|s| s.set_dialogo_erro(m.into()));
                    e.escolher_de_novo(p);
                }
            },
        );
    }

    /// Reabre depois de uma operação que não deu certo.
    fn escolher_de_novo(&mut self, p: PathBuf) {
        let d = self.dialogo;
        self.escolher(Some(p));
        self.dialogo = d;
    }

    fn apagar(&mut self) {
        let Some(p) = self.sel.clone() else { return };
        let solta = self.soltar();
        self.trabalhar(
            "Mandando para a Lixeira",
            false,
            move |_, _| {
                solta();
                (sistema::para_lixeira(&p), p)
            },
            |e, (r, p)| match r {
                Ok(()) => {
                    e.catalogo.definir(&p, 0, &[]);
                    e.escolher(None);
                    e.recarregar(None);
                    e.aviso("Gravação na Lixeira", "Dá para restaurar por lá.");
                }
                Err(m) => {
                    e.nota("err", "Não deu para apagar", &format!("{}.", maiuscula(&m)), "");
                    e.escolher_de_novo(p);
                }
            },
        );
    }

    fn cortar(&mut self, trocar: bool) {
        let (Some(de), Some(tr)) = (self.sel.clone(), self.trechos()) else { return };
        if !self.livre() {
            return;
        }
        let ext = de.extension().unwrap_or_default().to_string_lossy().to_lowercase();
        // O mesmo formato do original; se este Windows não o grava, um sem perdas.
        let pedido = if ext == "aac" { Some(Formato::M4a) } else { Formato::de_ext(&ext) };
        let f = pedido.filter(|f| self.formatos.contains(f)).unwrap_or(Formato::Wav);
        let marcas = editar::marcas_no_corte(&self.marcas, &tr);
        let data = self.item().map(|i| i.quando);
        let nome = self.nome();
        self.som.tocar(false);
        self.mostrar_tocando();
        let solta = trocar.then(|| self.soltar());
        self.trabalhar(
            "Cortando",
            true,
            move |prog, parar| {
                let r = (|| {
                    let pasta = de.parent().ok_or("o arquivo não está numa pasta")?;
                    let tmp = biblioteca::temporario(pasta, f.ext());
                    let r = editar::converter(&de, &tr, &tmp, f, Qualidade::Melhor, 0, prog, parar).and_then(|_| {
                        let Some(solta) = solta else {
                            return biblioteca::mover_para_livre(&tmp, pasta, &format!("{nome} (cortada)"), f.ext());
                        };
                        solta();
                        if let (Some(d), Ok(a)) = (data, std::fs::OpenOptions::new().write(true).open(&tmp)) {
                            let _ = a.set_modified(d);
                        }
                        // Primeiro o original vai para a Lixeira; se não for, nada muda.
                        sistema::para_lixeira(&de)?;
                        biblioteca::mover_para_livre(&tmp, pasta, &nome, f.ext())
                    });
                    if r.is_err() {
                        let _ = std::fs::remove_file(&tmp);
                    }
                    r
                })();
                (r, de)
            },
            move |e, (r, de)| match r {
                Ok(p) => {
                    e.marcar_arquivo(&p, &marcas);
                    e.recarregar(Some(p));
                    e.aviso(if trocar { "Gravação cortada" } else { "Cópia cortada salva" }, if trocar { "O original está na Lixeira." } else { "O original não mudou." });
                }
                Err(m) => {
                    if trocar && de.exists() {
                        e.escolher_de_novo(de);
                    }
                    if m == CANCELADO {
                        e.aviso("Corte cancelado", "Nada mudou.");
                    } else {
                        e.nota("err", "Não deu para cortar", &format!("{}.", maiuscula(&m)), "");
                    }
                }
            },
        );
    }

    fn exportar(&mut self, de: PathBuf, para: PathBuf, f: Formato, q: Qualidade, canais: u16) {
        if !self.livre() {
            return;
        }
        self.trabalhar(
            "Exportando",
            true,
            move |prog, parar| {
                let igual = |a: &Path, b: &Path| std::fs::canonicalize(a).ok().is_some_and(|a| std::fs::canonicalize(b).ok() == Some(a));
                if igual(&de, &para) {
                    return Err("escolha outro nome: esse é o próprio arquivo da gravação".to_string());
                }
                let pasta = para.parent().ok_or("escolha uma pasta")?;
                let tmp = biblioteca::temporario(pasta, f.ext());
                let mesmo = de.extension().is_some_and(|e| e.eq_ignore_ascii_case(f.ext())) && canais == 0 && (f.sem_perdas() || q == Qualidade::Melhor);
                // Já está no formato pedido: copia sem gastar qualidade.
                let r = if mesmo {
                    std::fs::copy(&de, &tmp).map(|_| ()).map_err(|e| sistema::erro_disco(&e))
                } else {
                    editar::converter(&de, &[(0.0, f64::INFINITY)], &tmp, f, q, canais, prog, parar).map(|_| ())
                };
                // A troca de um arquivo que já existe foi confirmada no diálogo de salvar.
                let r = r.and_then(|_| std::fs::rename(&tmp, &para).map_err(|e| sistema::erro_disco(&e)));
                if r.is_err() {
                    let _ = std::fs::remove_file(&tmp);
                }
                r.map(|_| para)
            },
            |e, r| match r {
                Ok(p) => {
                    if p.parent() == Some(&e.aj.pasta()) {
                        e.recarregar(None);
                    }
                    e.aviso("Gravação exportada", &p.file_name().unwrap_or_default().to_string_lossy());
                }
                Err(m) if m == CANCELADO => e.aviso("Exportação cancelada", ""),
                Err(m) => e.nota("err", "Não deu para exportar", &format!("{}.", maiuscula(&m)), ""),
            },
        );
    }

    pub fn importar(&mut self, v: Vec<PathBuf>) {
        if v.is_empty() || !self.livre() {
            return;
        }
        let pasta = self.aj.pasta();
        self.trabalhar(
            "Importando",
            true,
            move |prog, parar| {
                let n = v.len() as f32;
                let (mut ultimo, mut feitos, mut erros) = (None, 0, Vec::new());
                for (i, p) in v.iter().enumerate() {
                    if parar.load(Ordering::Relaxed) {
                        break;
                    }
                    match biblioteca::importar(p, &pasta) {
                        Ok(q) => {
                            ultimo = Some(q);
                            feitos += 1;
                        }
                        Err(m) => erros.push(format!("{}: {m}", p.file_name().unwrap_or_default().to_string_lossy())),
                    }
                    prog((i + 1) as f32 / n);
                }
                (ultimo, feitos, erros)
            },
            |e, (ultimo, feitos, erros)| {
                if feitos > 0 {
                    e.g(|s| s.set_busca("".into()));
                    e.recarregar(ultimo);
                    e.aviso(&if feitos == 1 { "1 arquivo importado".into() } else { format!("{feitos} arquivos importados") }, "");
                }
                if !erros.is_empty() {
                    let mais = erros.len().saturating_sub(4);
                    let mut t = erros[..erros.len().min(4)].join("\n");
                    if mais > 0 {
                        t += &format!("\ne mais {mais}");
                    }
                    e.nota("err", "Nem tudo foi importado", &t, "");
                }
            },
        );
    }

    // ------------------------------------------------------------ gravar

    fn gravar(&mut self) {
        if let Some(g) = &self.grav {
            return g.parar();
        }
        if self.dialogo.is_some() || self.fechando {
            return;
        }
        self.som.tocar(false);
        self.mostrar_tocando();
        self.corte = None;
        self.mostrar_corte();
        self.nota("", "", "", "");
        self.n_grav += 1;
        let id = self.n_grav;
        let p = Pedido {
            mic: self.aj.mic.clone(),
            canais: self.aj.canais,
            info: Info {
                formato: self.formato().ext().into(),
                qualidade: self.aj.qualidade,
                pasta: self.aj.pasta(),
                inicio: chrono::Local::now().timestamp(),
                ..Default::default()
            },
            raiz: self.raiz.clone(),
            espaco: sistema::espaco_livre,
        };
        (self.abrindo, self.pausado, self.nivel, self.barras) = (true, false, 0.0, u64::MAX);
        self.grav = Some(gravador::comecar(p, move |ev| na_tela(move |e| e.evento(id, ev))));
        let nome = match self.mics.0.iter().find(|m| m.id == self.aj.mic) {
            Some(m) => m.nome.clone(),
            None => self.mics.1.clone().unwrap_or_else(|| "Microfone padrão do Windows".into()),
        };
        let t = format!("{nome} · {}", self.formato().nome());
        self.g(|s| {
            s.set_pagina(0);
            s.set_abrindo(true);
            s.set_pausado(false);
            s.set_gravando_em(t.into());
            s.set_viva("".into());
            s.set_viva_marcas(ModelRc::default());
            s.set_quantas_marcas(0);
            s.set_silencio("".into());
            s.set_nivel(0.0);
            s.set_tempo(tempo(0.0, true).into());
        });
        self.status();
    }

    fn evento(&mut self, id: u64, ev: Ev) {
        let minha = self.grav.is_some() && id == self.n_grav;
        match ev {
            Ev::Comecou if minha => {
                self.abrindo = false;
                self.g(|s| s.set_abrindo(false));
                self.status();
            }
            Ev::Comecou => {}
            Ev::NaoComecou(f) => {
                if minha {
                    self.grav = None;
                }
                self.status();
                match f {
                    Falha::Mic(m) => {
                        let b = if m == ErroMic::Bloqueado { "Abrir privacidade do microfone" } else { "" };
                        self.nota("err", if b.is_empty() { "O microfone não abriu" } else { "Microfone bloqueado" }, &m.texto(), b);
                    }
                    Falha::Outra(m) => self.nota("err", "Não deu para gravar", &m, ""),
                }
                self.sair_se_der();
            }
            Ev::Parou(motivo) => {
                if minha {
                    self.grav = None;
                }
                if self.dialogo == Some(Dialogo::Sair) {
                    self.fechar_dialogo();
                }
                self.salvando += 1;
                self.mostrar_tarefa();
                self.status();
                if let Some(m) = motivo {
                    self.nota("warn", "A gravação parou sozinha", &m, "");
                }
            }
            Ev::Progresso(p) => {
                if self.tarefa.is_none() {
                    self.g(|s| s.set_tarefa_parte(p));
                }
            }
            Ev::Salvo(s) => {
                self.salvando = self.salvando.saturating_sub(1);
                self.mostrar_tarefa();
                self.salvou(s);
                self.sair_se_der();
            }
            Ev::NaoSalvo(m) => {
                self.salvando = self.salvando.saturating_sub(1);
                self.mostrar_tarefa();
                self.fechando = false;
                self.nota("err", "A gravação não foi salva", &format!("{}.", maiuscula(&m)), "");
                self.procurar_perdidas();
            }
        }
    }

    fn salvou(&mut self, s: Salvo) {
        self.marcar_arquivo(&s.caminho, &s.marcas);
        let nome = s.caminho.file_name().unwrap_or_default().to_string_lossy().into_owned();
        self.g(|g| g.set_busca("".into()));
        self.recarregar(Some(s.caminho));
        self.aviso("Gravação salva", &nome);
    }

    fn procurar_perdidas(&mut self) {
        let raiz = self.raiz.clone();
        std::thread::spawn(move || {
            let v = gravador::interrompidas(&raiz);
            na_tela(move |e| {
                e.perdidas = v;
                let t = e.perdidas.first().map_or(String::new(), |i| {
                    let d = chrono::DateTime::from_timestamp(i.inicio, 0).filter(|_| i.inicio > 0).map(|d| format!(" de {}", quando(d.into()))).unwrap_or_default();
                    let mais = match e.perdidas.len() {
                        1 => String::new(),
                        n => format!(" Há mais {}.", n - 1),
                    };
                    format!("A gravação{d}, com {}, não chegou a ser salva.{mais}", tempo(i.dur, false))
                });
                e.g(|s| s.set_recuperar(t.into()));
            });
        });
    }

    fn recuperar(&mut self) {
        let Some(i) = self.perdidas.first().cloned() else { return };
        if !self.livre() {
            return;
        }
        let pasta = self.aj.pasta();
        self.trabalhar(
            "Recuperando a gravação",
            false,
            move |prog, _| gravador::finalizar(&i.dir, Some(&pasta), prog),
            |e, r| {
                match r {
                    Ok(s) => e.salvou(s),
                    Err(m) => e.nota("err", "Não deu para recuperar", &format!("{}. O som continua guardado.", maiuscula(&m)), ""),
                }
                e.procurar_perdidas();
            },
        );
    }

    // ------------------------------------------------------------ relógio da tela

    fn tique(&mut self) {
        if self.grav.is_some() {
            return self.tique_gravando();
        }
        if self.arrasto.is_some() {
            return;
        }
        if self.som.terminou() {
            // Como no original: volta para o começo, parado.
            self.som.tocar(false);
            self.mostrar_tocando();
            self.ir(0.0);
            return;
        }
        let Some(p) = self.som.posicao() else { return };
        if let Some(ate) = self.ate.filter(|a| p >= *a) {
            self.som.tocar(false);
            self.mostrar_tocando();
            self.ir(ate);
            return;
        }
        if p != self.pos {
            self.pos = p.min(self.dur.max(p));
            self.mostrar_pos();
            self.seguir();
        }
    }

    fn tique_gravando(&mut self) {
        let Some(g) = &self.grav else { return };
        let n = (self.tela.0 / 3.0) as usize;
        let mut v = g.vivo();
        let secs = v.quadros as f64 / TAXA as f64;
        let pico = std::mem::take(&mut v.pico);
        let mudo = v.zeros > TAXA as u64 * 5;
        let (pausado, quantas) = (v.pausado, v.marcas.len() as i32);
        let desenho = (v.total_barras != self.barras).then(|| {
            self.barras = v.total_barras;
            let tem = v.barras.len().min(n);
            let mut b = vec![(0.0, 0.0); n - tem];
            b.extend(v.barras.iter().skip(v.barras.len() - tem));
            // A barra mais nova fica na direita; cada marca anda junto com o som dela.
            let m: Vec<f32> = v
                .marcas
                .iter()
                .map(|t| 1.0 - ((v.total_barras as f64 - t * TAXA as f64 / gravador::POR_BARRA as f64) / n.max(1) as f64) as f32)
                .filter(|x| (0.0..=1.0).contains(x))
                .collect();
            (comandos(&b, self.tela.1), m)
        });
        drop(v);
        let db = 20.0 * pico.max(1e-5).log10();
        self.nivel = if pausado { 0.0 } else { ((db + 60.0) / 60.0).clamp(0.0, 1.0).max(self.nivel - 0.03) };
        let nivel = self.nivel;
        self.g(|s| {
            s.set_tempo(tempo(secs, true).into());
            s.set_tempo_falado(falado(secs).into());
            s.set_nivel(nivel);
            s.set_nivel_texto(if pausado { "em pausa".into() } else { format!("{:.0} decibéis", nivel * 60.0 - 60.0) }.into());
            s.set_quantas_marcas(quantas);
            s.set_silencio(if mudo { "O microfone só está mandando silêncio. Veja se ele está no mudo ou bloqueado." } else { "" }.into());
            if let Some((c, m)) = desenho {
                s.set_viva(c.into());
                s.set_viva_marcas(ModelRc::new(VecModel::from(m)));
            }
        });
        if pausado != self.pausado {
            self.pausado = pausado;
            self.g(|s| s.set_pausado(pausado));
            self.status();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn datas_e_textos() {
        assert!(quando(SystemTime::now()).starts_with("hoje, "));
        assert!(quando(SystemTime::now() - Duration::from_secs(86_400)).starts_with("ontem, "));
        assert!(quando(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000)).starts_with("0"));
        assert_eq!(falado(75.4), "1 minuto e 15 segundos");
        assert_eq!(maiuscula("é"), "É");
    }
}
