//! Liga a interface ao motor: estado da gravação, o aviso à vista, a revisão e a saída.

use crate::cofre::{self, Pasta, Salvador};
use crate::exporta::{self, quantos};
use crate::gancho::{self, Gancho};
use crate::imagem;
use crate::motor::{Motor, Msg, Novo, Opcoes, ParaComentar, foto_para_comentar};
use crate::passo::{Passo, Ret};
use crate::prefs::{AREAS, FORMATOS, LIMITES, Prefs, escolha, lugar};
use crate::{App, Aviso, Comentar, Est, ItemUi, Mk, MkPaleta, MkTom, arq, mundo, win};
use image::RgbaImage;
use slint::platform::Key;
use slint::{ComponentHandle, Image, Model, ModelRc, PhysicalPosition, PhysicalSize, Rgba8Pixel, SharedPixelBuffer, SharedString, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

thread_local! {
    static E: RefCell<Option<Estado>> = const { RefCell::new(None) };
}

/// Mexe no estado, na linha da interface. Se ele estiver em uso (um diálogo do Windows deixa os
/// eventos correrem), tenta de novo logo depois.
pub fn com(f: impl FnOnce(&mut Estado) + 'static) {
    let mut f = Some(f);
    E.with(|e| {
        if let Ok(mut e) = e.try_borrow_mut() {
            match (e.as_mut(), f.take()) {
                (Some(e), Some(f)) => f(e),
                _ => {}
            }
        }
    });
    if let Some(f) = f {
        Timer::single_shot(Duration::from_millis(15), move || com(f));
    }
}

/// O mesmo, a partir de outra linha.
fn de_fora(f: impl FnOnce(&mut Estado) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || com(f));
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fase {
    Parado = 0,
    Gravando = 1,
    Pausado = 2,
    Terminando = 3,
    Limite = 4,
}

/// O que fazer depois que a pessoa aceitar perder a gravação atual.
#[derive(Clone, Copy, PartialEq)]
enum Depois {
    Iniciar,
    TelaInicial,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Comando {
    Iniciar,
    Pausar,
    Parar,
    Comentar,
    Desfazer,
    Refazer,
    Apagar,
    Mover(i32),
    Escolher(i32),
    Salvar,
    Nova,
    Grande,
    Voltar,
}

/// Os atalhos do original (Alt+A, U, O, C) e os da revisão.
fn atalho(tela: i32, fase: Fase, t: &str, shift: bool, ctrl: bool, alt: bool) -> Option<Comando> {
    let k = |k: Key| t == SharedString::from(k).as_str();
    let m = t.to_lowercase();
    if alt && !ctrl {
        let revisao = tela == 1 && fase == Fase::Parado;
        return match m.as_str() {
            "a" if fase == Fase::Parado => Some(Comando::Iniciar),
            "u" if matches!(fase, Fase::Gravando | Fase::Pausado) => Some(Comando::Pausar),
            "o" if !matches!(fase, Fase::Parado | Fase::Terminando) => Some(Comando::Parar),
            "c" if matches!(fase, Fase::Gravando | Fase::Pausado) => Some(Comando::Comentar),
            _ if revisao && k(Key::UpArrow) => Some(Comando::Mover(-1)),
            _ if revisao && k(Key::DownArrow) => Some(Comando::Mover(1)),
            _ => None,
        };
    }
    if fase != Fase::Parado {
        return None;
    }
    if k(Key::Escape) && tela >= 2 {
        return Some(Comando::Voltar);
    }
    if !(1..=2).contains(&tela) {
        return None;
    }
    if ctrl && !alt {
        return match m.as_str() {
            "z" if shift => Some(Comando::Refazer),
            "z" => Some(Comando::Desfazer),
            "y" => Some(Comando::Refazer),
            "s" => Some(Comando::Salvar),
            "n" => Some(Comando::Nova),
            _ => None,
        };
    }
    if tela == 2 {
        return if k(Key::LeftArrow) {
            Some(Comando::Escolher(-1))
        } else if k(Key::RightArrow) {
            Some(Comando::Escolher(1))
        } else {
            None
        };
    }
    if k(Key::Delete) {
        Some(Comando::Apagar)
    } else if k(Key::UpArrow) {
        Some(Comando::Escolher(-1))
    } else if k(Key::DownArrow) {
        Some(Comando::Escolher(1))
    } else if k(Key::Return) {
        Some(Comando::Grande)
    } else {
        None
    }
}

/// Os passos e o caminho de volta. As imagens antigas ficam no disco até o fim da revisão, então
/// desfazer é só trocar a lista.
#[derive(Default)]
pub struct Revisao {
    pub passos: Vec<Passo>,
    desfaz: Vec<Vec<Passo>>,
    refaz: Vec<Vec<Passo>>,
    /// Letras seguidas no mesmo campo são uma mudança só.
    digitando: Option<(u32, i32)>,
    pub salva: bool,
}

impl Revisao {
    fn marca(&mut self) {
        self.desfaz.push(self.passos.clone());
        if self.desfaz.len() > 200 {
            self.desfaz.remove(0);
        }
        self.refaz.clear();
        self.digitando = None;
        self.salva = false;
    }
    fn chega(&mut self, mut p: Passo) {
        p.id = self.passos.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        self.passos.push(p);
        self.salva = false;
    }
    fn apaga(&mut self, i: usize) -> bool {
        if i >= self.passos.len() {
            return false;
        }
        self.marca();
        self.passos.remove(i);
        true
    }
    /// Devolve a nova posição.
    fn move_(&mut self, i: usize, d: i32) -> Option<usize> {
        let j = i.checked_add_signed(d as isize)?;
        if i >= self.passos.len() || j >= self.passos.len() || i == j {
            return None;
        }
        self.marca();
        self.passos.swap(i, j);
        Some(j)
    }
    /// `campo`: 0 descrição, 1 comentário.
    fn escreve(&mut self, i: usize, campo: i32, t: &str) {
        let Some(id) = self.passos.get(i).map(|p| p.id) else { return };
        if self.digitando != Some((id, campo)) {
            self.marca();
            self.digitando = Some((id, campo));
        }
        if let Some(p) = self.passos.get_mut(i) {
            let t: String = t.chars().take(10_000).collect();
            if campo == 0 { p.descricao = t } else { p.comentario = t }
        }
        self.salva = false;
    }
    /// A imagem mudou (tapada ou recortada). `false` se o passo não é mais o mesmo.
    fn troca_imagem(&mut self, id: u32, velha: &str, nova: String) -> bool {
        let Some(i) = self.passos.iter().position(|p| p.id == id && p.imagem.as_deref() == Some(velha)) else { return false };
        self.marca();
        if let Some(p) = self.passos.get_mut(i) {
            p.imagem = Some(nova);
        }
        true
    }
    fn volta(&mut self) -> bool {
        let Some(v) = self.desfaz.pop() else { return false };
        self.refaz.push(std::mem::replace(&mut self.passos, v));
        (self.digitando, self.salva) = (None, false);
        true
    }
    fn refaz(&mut self) -> bool {
        let Some(v) = self.refaz.pop() else { return false };
        self.desfaz.push(std::mem::replace(&mut self.passos, v));
        (self.digitando, self.salva) = (None, false);
        true
    }
}

struct Gravacao {
    motor: Motor,
    gancho: Option<Gancho>,
    /// Tempo já contado antes da última pausa.
    antes: Duration,
    desde: Option<Instant>,
    limite: usize,
}

struct Sessao {
    pasta: Arc<Pasta>,
    salvador: Salvador,
}

pub struct Estado {
    ui: App,
    aviso: Option<Aviso>,
    janela_comentar: Option<Comentar>,
    comentando: Option<ParaComentar>,
    esperando: bool,
    prefs: Prefs,
    fase: Fase,
    grav: Option<Gravacao>,
    sessao: Option<Sessao>,
    rev: Revisao,
    sel: usize,
    lista: Rc<VecModel<ItemUi>>,
    minis: HashMap<String, Image>,
    /// A imagem inteira que está na tela.
    grande: Option<(String, Image)>,
    vez: Arc<AtomicU64>,
    ocupado: bool,
    depois: Depois,
    sobras: Vec<(Pasta, Vec<Passo>)>,
    relogio: Timer,
    toast: Timer,
}

fn quadro(i: &RgbaImage) -> SharedPixelBuffer<Rgba8Pixel> {
    SharedPixelBuffer::clone_from_slice(i.as_raw(), i.width(), i.height())
}

fn relogio_txt(d: Duration) -> String {
    let s = d.as_secs();
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{:02}:{:02}", s / 60, s % 60) }
}

pub fn liga(ui: &App) {
    let prefs = Prefs::le(&Prefs::arquivo());
    let lista = Rc::new(VecModel::default());
    let g = ui.global::<Est>();
    g.set_passos(ModelRc::from(lista.clone()));
    g.set_area(lugar(&AREAS, &prefs.area));
    g.set_limite(lugar(&LIMITES, &prefs.limite));
    g.set_formato(lugar(&FORMATOS, &prefs.formato));
    g.set_imagens(prefs.imagens);

    g.on_iniciar(|| com(|e| e.faz(Comando::Iniciar)));
    g.on_pausar(|| com(|e| e.faz(Comando::Pausar)));
    g.on_parar(|| com(|e| e.faz(Comando::Parar)));
    g.on_comentar(|| com(|e| e.faz(Comando::Comentar)));
    g.on_mais(|| com(|e| e.mais()));
    g.on_opcao(|o, v| com(move |e| e.opcao(o, v)));
    g.on_ir(|t| com(move |e| e.ir(t)));
    g.on_escolher(|i| com(move |e| e.escolhe(i.max(0) as usize)));
    g.on_editou(|c, t| com(move |e| e.editou(c, &t)));
    g.on_mover(|d| com(move |e| e.faz(Comando::Mover(d))));
    g.on_apagar(|| com(|e| e.faz(Comando::Apagar)));
    g.on_desfazer(|| com(|e| e.faz(Comando::Desfazer)));
    g.on_refazer(|| com(|e| e.faz(Comando::Refazer)));
    g.on_retangulo(|x, y, w, h| com(move |e| e.retangulo(Ret { x, y, w, h })));
    g.on_pedir_salvar(|| com(|e| e.faz(Comando::Salvar)));
    g.on_salvar(|| {
        com(|e| e.est().set_dialogo(0));
        // Fora do estado: o diálogo do Windows deixa os eventos correrem enquanto está aberto.
        Timer::single_shot(Duration::from_millis(1), escolhe_e_salva);
    });
    g.on_nova(|| com(|e| e.faz(Comando::Nova)));
    g.on_responder(|r| com(move |e| e.responde(r)));
    g.on_tecla(|t, shift, ctrl, alt| {
        let c = E.with(|e| {
            let e = e.try_borrow().ok()?;
            let e = e.as_ref()?;
            if e.est().get_dialogo() != 0 {
                return None;
            }
            atalho(e.est().get_tela(), e.fase, &t, shift, ctrl, alt)
        });
        if let Some(c) = c {
            com(move |e| e.faz(c));
        }
        c.is_some()
    });
    ui.window().on_close_requested(|| {
        com(|e| e.fechar());
        slint::CloseRequestResponse::KeepWindowShown
    });

    let mut e = Estado {
        ui: ui.clone_strong(),
        aviso: None,
        janela_comentar: None,
        comentando: None,
        esperando: false,
        prefs,
        fase: Fase::Parado,
        grav: None,
        sessao: None,
        rev: Revisao { salva: true, ..Default::default() },
        sel: 0,
        lista,
        minis: HashMap::new(),
        grande: None,
        vez: Arc::default(),
        ocupado: false,
        depois: Depois::TelaInicial,
        sobras: cofre::sobras(&cofre::raiz()),
        relogio: Timer::default(),
        toast: Timer::default(),
    };
    e.pergunta_sobra();
    E.set(Some(e));
}

/// Solta tudo no fim: o gancho sai, e uma gravação ainda aberta fica no disco para recuperar.
pub fn desliga() {
    E.take();
}

fn escolhe_e_salva() {
    let dados = E.with(|e| {
        let e = e.try_borrow().ok()?;
        let e = e.as_ref()?;
        Some((e.ui.clone_strong(), exporta::sugestao(&e.rev.passos, e.prefs.formato), e.prefs.formato))
    });
    let Some((ui, sugestao, f)) = dados else { return };
    if let Some((p, troca)) = win::escolhe_salvar(ui.window(), &sugestao, f) {
        com(move |e| e.exporta(p, if troca { arq::Modo::Troca } else { arq::Modo::Novo }));
    }
}

impl Estado {
    fn est(&self) -> Est<'_> {
        self.ui.global::<Est>()
    }

    pub fn para_frente(&mut self) {
        fluent::bring_to_front(self.ui.window());
    }

    fn avisa(&mut self, icone: &str, titulo: &str, texto: &str) {
        let g = self.est();
        let glifo = match icone {
            "ok" => "\u{e184}",
            _ => "\u{e4e0}",
        };
        g.set_t_icone(glifo.into());
        g.set_t_titulo(titulo.into());
        g.set_t_texto(texto.into());
        g.set_t_ver(true);
        let ui = self.ui.as_weak();
        self.toast.start(TimerMode::SingleShot, Duration::from_secs(6), move || {
            if let Some(ui) = ui.upgrade() {
                ui.global::<Est>().set_t_ver(false);
            }
        });
    }
    fn erro(&mut self, texto: &str) {
        self.avisa("err", "Não deu certo", texto);
    }

    fn faz(&mut self, c: Comando) {
        match c {
            Comando::Iniciar => {
                if self.fase != Fase::Parado || self.ocupado {
                    return;
                }
                if self.sem_salvar() {
                    self.depois = Depois::Iniciar;
                    self.est().set_dialogo(4);
                } else {
                    self.comeca();
                }
            }
            Comando::Pausar => self.pausa(),
            Comando::Parar => self.para(),
            Comando::Comentar => self.comenta(),
            Comando::Desfazer | Comando::Refazer => {
                let deu = !self.ocupado && (if c == Comando::Desfazer { self.rev.volta() } else { self.rev.refaz() });
                if deu {
                    self.mudou();
                }
            }
            Comando::Apagar => {
                if self.rev.apaga(self.sel) {
                    self.mudou();
                    self.avisa("ok", "Passo apagado", "Desfazer (Ctrl+Z) traz de volta.");
                }
            }
            Comando::Mover(d) => {
                if let Some(j) = self.rev.move_(self.sel, d) {
                    self.sel = j;
                    self.mudou();
                }
            }
            Comando::Escolher(d) => self.escolhe(self.sel.saturating_add_signed(d as isize)),
            Comando::Salvar => {
                if !self.ocupado && !self.rev.passos.is_empty() {
                    self.est().set_dialogo(1);
                }
            }
            Comando::Nova => {
                if self.ocupado {
                    return;
                }
                if self.sem_salvar() {
                    self.depois = Depois::TelaInicial;
                    self.est().set_dialogo(4);
                } else {
                    self.descarta();
                    self.ir(0);
                }
            }
            Comando::Grande => self.ir(2),
            Comando::Voltar => {
                let volta = if self.est().get_tela() == 2 || !self.rev.passos.is_empty() { 1 } else { 0 };
                self.ir(volta);
            }
        }
    }

    fn sem_salvar(&self) -> bool {
        !self.rev.passos.is_empty() && !self.rev.salva
    }

    fn ir(&mut self, tela: i32) {
        let com_imagem = self.rev.passos.get(self.sel).is_some_and(|p| p.imagem.is_some());
        if tela == 2 && !com_imagem {
            return;
        }
        self.est().set_tela(tela);
        if tela == 2 {
            self.est().set_zoom(0.);
        }
        let g = self.est();
        g.set_vez_foco(g.get_vez_foco() + 1);
    }

    fn opcao(&mut self, qual: i32, v: i32) {
        match qual {
            0 => self.prefs.area = escolha(&AREAS, v).unwrap_or(self.prefs.area),
            1 => self.prefs.limite = escolha(&LIMITES, v).unwrap_or(self.prefs.limite),
            2 => self.prefs.imagens = v == 1,
            _ => self.prefs.formato = escolha(&FORMATOS, v).unwrap_or(self.prefs.formato),
        }
        if let Err(e) = self.prefs.grava(&Prefs::arquivo()) {
            self.erro(&e);
        }
    }

    // ------------------------------------------------------------ gravar

    fn comeca(&mut self) {
        self.descarta();
        let pasta = match Pasta::nova(&cofre::raiz()) {
            Ok(p) => Arc::new(p),
            Err(e) => return self.erro(&e),
        };
        let salvador = Salvador::novo(pasta.clone(), |m| de_fora(move |e| e.erro(&m)));
        self.sessao = Some(Sessao { pasta: pasta.clone(), salvador });
        crate::mentira::recomeca();
        gancho::PERDIDOS.store(0, Ordering::SeqCst);
        let o = Opcoes { area: self.prefs.area, imagens: self.prefs.imagens };
        let motor = Motor::novo(mundo::abre(), o, self.prefs.limite, pasta, |n| de_fora(move |e| e.chegou(n)));
        self.grav = Some(Gravacao { motor, gancho: None, antes: Duration::ZERO, desde: None, limite: self.prefs.limite });
        // Primeiro o aviso à vista; só depois o gancho.
        if let Err(m) = self.mostra_aviso() {
            self.desiste(&m);
        }
    }

    fn desiste(&mut self, m: &str) {
        self.esconde_aviso();
        self.grav = None;
        self.muda(Fase::Parado);
        self.descarta();
        self.erro(m);
    }

    fn mostra_aviso(&mut self) -> Result<(), String> {
        if self.aviso.is_none() {
            let a = Aviso::new().map_err(|e| format!("O aviso de gravação não abriu, e sem ele não se grava: {e}"))?;
            fluent::maktub!(a);
            a.on_pausar(|| com(|e| e.faz(Comando::Pausar)));
            a.on_parar(|| com(|e| e.faz(Comando::Parar)));
            a.on_comentar(|| com(|e| e.faz(Comando::Comentar)));
            a.on_mais(|| com(|e| e.mais()));
            let w = a.as_weak();
            a.on_mover(move |dx, dy| {
                if let Some(a) = w.upgrade() {
                    let (p, s) = (a.window().position(), a.window().scale_factor());
                    a.window().set_position(PhysicalPosition::new(p.x + (dx * s) as i32, p.y + (dy * s) as i32));
                }
            });
            // Alt+F4 não tira o aviso.
            a.window().on_close_requested(|| slint::CloseRequestResponse::KeepWindowShown);
            self.aviso = Some(a);
        }
        let Some(a) = &self.aviso else { return Ok(()) };
        if let Some(h) = win::hwnd(self.ui.window()) {
            let (u, s) = win::tela_de(h);
            a.window().set_position(PhysicalPosition::new(u.x + (u.w - (440. * s) as i32) / 2, u.y + (8. * s) as i32));
        }
        a.set_estado(1);
        a.set_tempo("00:00".into());
        a.set_contagem("".into());
        a.show().map_err(|e| format!("O aviso de gravação não abriu, e sem ele não se grava: {e}"))?;
        fluent::when_native(a, |a| {
            if let Some(h) = win::hwnd(a.window()) {
                win::veste_aviso(h);
                win::fora_das_fotos(h, true);
            }
            com(|e| e.aviso_abriu());
        });
        Ok(())
    }

    /// O aviso só some depois de o gancho sair e a gravação acabar.
    fn esconde_aviso(&mut self) {
        if let Some(a) = &self.aviso {
            let _ = a.hide();
        }
        if let Some(h) = win::hwnd(self.ui.window()) {
            win::fora_das_fotos(h, false);
        }
    }

    fn aviso_a_vista(&self) -> bool {
        self.aviso.as_ref().and_then(|a| win::hwnd(a.window())).is_some_and(win::a_vista)
    }

    fn aviso_abriu(&mut self) {
        if self.fase != Fase::Parado || self.grav.is_none() {
            return;
        }
        if let Some(h) = win::hwnd(self.ui.window()) {
            win::fora_das_fotos(h, true);
        }
        if let Err(m) = self.liga_gancho() {
            return self.desiste(&m);
        }
        self.est().set_tela(0);
        self.ui.window().set_minimized(true);
        self.relogio.start(TimerMode::Repeated, Duration::from_millis(500), || com(|e| e.tique()));
    }

    fn liga_gancho(&mut self) -> Result<(), String> {
        if !self.aviso_a_vista() {
            return Err("O aviso de gravação não ficou à vista, e sem ele não se grava.".into());
        }
        let Some(g) = &mut self.grav else { return Ok(()) };
        g.gancho = Some(gancho::instala(g.motor.fila.clone())?);
        g.desde = Some(Instant::now());
        self.muda(Fase::Gravando);
        Ok(())
    }

    /// O gancho sai do Windows aqui (`Drop`), antes de qualquer outra coisa.
    fn solta_gancho(&mut self) {
        if let Some(g) = &mut self.grav {
            g.gancho = None;
            if let Some(d) = g.desde.take() {
                g.antes += d.elapsed();
            }
        }
    }

    fn muda(&mut self, f: Fase) {
        self.fase = f;
        let mais = self.grav.as_ref().is_some_and(|g| g.limite < LIMITES[LIMITES.len() - 1]);
        self.est().set_estado(f as i32);
        self.est().set_pode_mais(mais);
        if let Some(a) = &self.aviso {
            a.set_estado(f as i32);
            a.set_pode_mais(mais);
        }
        self.numeros();
    }

    fn numeros(&self) {
        let Some(g) = &self.grav else { return };
        let t: SharedString = relogio_txt(g.antes + g.desde.map(|d| d.elapsed()).unwrap_or_default()).into();
        let n: SharedString = format!("{} de {}", self.rev.passos.len(), g.limite).into();
        self.est().set_tempo(t.clone());
        self.est().set_contagem(n.clone());
        if let Some(a) = &self.aviso {
            a.set_tempo(t);
            a.set_contagem(n);
        }
    }

    fn tique(&mut self) {
        if self.fase == Fase::Parado {
            return self.relogio.stop();
        }
        if !self.aviso_a_vista() && self.fase == Fase::Gravando {
            self.pausa();
            self.para_frente();
            self.erro("O aviso de gravação saiu da vista, e a gravação foi pausada.");
        }
        self.numeros();
    }

    fn pausa(&mut self) {
        match self.fase {
            Fase::Gravando => {
                self.solta_gancho();
                self.assenta();
                self.muda(Fase::Pausado);
            }
            Fase::Pausado => {
                if let Err(m) = self.liga_gancho() {
                    self.para_frente();
                    self.erro(&m);
                }
            }
            _ => {}
        }
    }

    /// Sem mais eventos, o clique que esperava um segundo toque precisa se decidir.
    fn assenta(&self) {
        if let Some(g) = &self.grav {
            let _ = g.motor.fila.try_send(Msg::Assenta);
        }
    }

    fn mais(&mut self) {
        if self.fase != Fase::Limite {
            return;
        }
        let Some(g) = &mut self.grav else { return };
        let Some(novo) = LIMITES.into_iter().find(|l| *l > g.limite) else { return };
        g.limite = novo;
        g.motor.limite.store(novo, Ordering::SeqCst);
        if let Err(m) = self.liga_gancho() {
            self.para_frente();
            self.erro(&m);
        }
    }

    fn para(&mut self) {
        if matches!(self.fase, Fase::Parado | Fase::Terminando) {
            return;
        }
        if self.comentando.is_some() {
            // Há um comentário aberto: ele se resolve primeiro, para não se perder.
            if let Some(c) = &self.janela_comentar {
                fluent::bring_to_front(c.window());
            }
            return;
        }
        self.solta_gancho();
        self.muda(Fase::Terminando);
        if let Some(g) = self.grav.take() {
            g.motor.para();
        }
    }

    fn chegou(&mut self, n: Novo) {
        match n {
            Novo::Passo { passo, mini } => {
                if let (Some(n), Some(m)) = (&passo.imagem, mini) {
                    self.minis.insert(n.clone(), Image::from_rgba8(quadro(&m)));
                }
                self.rev.chega(passo);
                self.guarda();
                self.numeros();
            }
            Novo::Erro(m) => self.erro(&m),
            Novo::Limite => {
                if self.fase == Fase::Gravando {
                    self.solta_gancho();
                    self.muda(Fase::Limite);
                }
            }
            Novo::Fim => self.terminou(),
        }
    }

    fn terminou(&mut self) {
        if self.fase != Fase::Terminando {
            return;
        }
        self.relogio.stop();
        self.esconde_aviso();
        self.muda(Fase::Parado);
        self.ui.window().set_minimized(false);
        self.para_frente();
        if self.rev.passos.is_empty() {
            self.descarta();
            self.est().set_tela(0);
            return self.avisa("ok", "Nenhum passo", "Não houve cliques durante a gravação.");
        }
        self.abre_revisao();
        let perdidos = gancho::PERDIDOS.load(Ordering::SeqCst);
        if perdidos > 0 {
            self.erro(&format!("{perdidos} eventos do mouse chegaram rápido demais e ficaram de fora."));
        }
    }

    fn abre_revisao(&mut self) {
        let w = self.ui.window();
        let (t, s) = (w.size(), w.scale_factor());
        if !w.is_maximized() && (t.width as f32) < 900. * s {
            // Cabe na tela em que está.
            let livre = win::hwnd(w).map(|h| win::tela_de(h).0);
            let (lw, lh) = livre.map_or((1920, 1080), |r| (r.w.max(400), r.h.max(400)));
            let novo = PhysicalSize::new(((1000. * s) as u32).min(lw as u32 - 40), ((700. * s) as u32).min(lh as u32 - 60));
            w.set_size(novo);
            if let Some(r) = livre {
                w.set_position(PhysicalPosition::new(r.x + (r.w - novo.width as i32) / 2, r.y + (r.h - novo.height as i32) / 2));
            }
        }
        self.sel = 0;
        self.mudou();
        self.ir(1);
    }

    // ------------------------------------------------------------ comentar

    fn comenta(&mut self) {
        if !matches!(self.fase, Fase::Gravando | Fase::Pausado) || self.esperando {
            return;
        }
        self.espera(true);
        let imagens = self.prefs.imagens;
        std::thread::spawn(move || {
            let p = foto_para_comentar(&mut *mundo::abre(), imagens);
            de_fora(move |e| e.abre_comentario(p));
        });
    }

    fn espera(&mut self, sim: bool) {
        self.esperando = sim;
        if let Some(a) = &self.aviso {
            a.set_esperando(sim);
        }
    }

    fn abre_comentario(&mut self, p: ParaComentar) {
        if !matches!(self.fase, Fase::Gravando | Fase::Pausado) {
            return self.espera(false);
        }
        if self.janela_comentar.is_none() {
            let c = match Comentar::new() {
                Ok(c) => c,
                Err(m) => {
                    self.espera(false);
                    return self.erro(&format!("O comentário não abriu: {m}"));
                }
            };
            fluent::maktub!(c);
            c.on_cancelou(|| com(|e| e.fecha_comentario(None)));
            c.on_pronto(|t, x, y, w, h| com(move |e| e.fecha_comentario(Some((t, [x, y, w, h])))));
            c.window().on_close_requested(|| {
                com(|e| e.fecha_comentario(None));
                slint::CloseRequestResponse::KeepWindowShown
            });
            self.janela_comentar = Some(c);
        }
        let Some(c) = &self.janela_comentar else { return };
        let perto = self.aviso.as_ref().and_then(|a| win::hwnd(a.window())).map(win::tela_de);
        let (tela, s) = perto.unwrap_or((Ret { x: 0, y: 0, w: 1280, h: 720 }, 1.));
        let r = match &p.foto {
            Ok((i, r)) => {
                c.set_imagem(Image::from_rgba8(quadro(i)));
                *r
            }
            Err(m) => {
                c.set_motivo(m.into());
                let (w, h) = ((520. * s) as i32, (280. * s) as i32);
                Ret { x: tela.x + (tela.w - w) / 2, y: tela.y + (tela.h - h) / 2, w, h }
            }
        };
        c.set_com_imagem(p.foto.is_ok());
        c.window().set_position(PhysicalPosition::new(r.x, r.y));
        c.window().set_size(PhysicalSize::new(r.w.max(1) as u32, r.h.max(1) as u32));
        self.comentando = Some(p);
        if let Err(m) = c.show() {
            self.fecha_comentario(None);
            return self.erro(&format!("O comentário não abriu: {m}"));
        }
        fluent::when_native(c, move |c| {
            if let Some(h) = win::hwnd(c.window()) {
                win::fora_das_fotos(h, true);
            }
            // De novo: ao nascer, a janela usa a escala do monitor principal.
            c.window().set_position(PhysicalPosition::new(r.x, r.y));
            c.window().set_size(PhysicalSize::new(r.w.max(1) as u32, r.h.max(1) as u32));
            fluent::bring_to_front(c.window());
            c.invoke_limpar();
        });
    }

    /// `area`: a parte marcada, em frações da tela.
    fn fecha_comentario(&mut self, r: Option<(SharedString, [f32; 4])>) {
        if let Some(c) = &self.janela_comentar {
            let _ = c.hide();
            c.set_imagem(Image::default());
        }
        self.espera(false);
        let (Some(p), Some((texto, a))) = (self.comentando.take(), r) else { return };
        let (imagem, motivo) = match &p.foto {
            Ok((i, _)) => (pedaco(i, a), String::new()),
            Err(m) => (None, m.clone()),
        };
        let Some(g) = &self.grav else { return };
        let m = Msg::Comentario { texto: texto.to_string(), janela: p.janela.titulo, programa: p.janela.programa, imagem, motivo };
        if g.motor.fila.try_send(m).is_err() {
            self.erro("O comentário não coube na fila. Tente de novo.");
        }
    }

    // ------------------------------------------------------------ revisar

    /// Alguma coisa mudou na lista: tela, seleção e disco acompanham.
    fn mudou(&mut self) {
        self.sel = self.sel.min(self.rev.passos.len().saturating_sub(1));
        self.mostra_lista();
        self.mostra_passo();
        self.guarda();
    }

    fn guarda(&self) {
        if let Some(s) = &self.sessao {
            s.salvador.salva(&self.rev.passos);
        }
    }

    fn item(&self, i: usize, p: &Passo) -> ItemUi {
        let mut miudo = p.hora();
        if !p.programa.is_empty() {
            miudo += &format!(" · {}", p.programa);
        }
        let mini = p.imagem.as_ref().and_then(|n| self.minis.get(n)).cloned();
        ItemUi {
            numero: (i + 1).to_string().into(),
            texto: p.descricao.as_str().into(),
            miudo: miudo.into(),
            comentario: p.comentario.as_str().into(),
            motivo: p.motivo.as_str().into(),
            tem_imagem: p.imagem.is_some(),
            mini: mini.unwrap_or_default(),
        }
    }

    fn mostra_lista(&self) {
        let v: Vec<ItemUi> = self.rev.passos.iter().enumerate().map(|(i, p)| self.item(i, p)).collect();
        if v.len() != self.lista.row_count() {
            self.lista.set_vec(v);
        } else {
            for (i, x) in v.into_iter().enumerate() {
                if self.lista.row_data(i).as_ref() != Some(&x) {
                    self.lista.set_row_data(i, x);
                }
            }
        }
        let g = self.est();
        g.set_pode_desfazer(!self.rev.desfaz.is_empty());
        g.set_pode_refazer(!self.rev.refaz.is_empty());
    }

    fn mostra_passo(&mut self) {
        let p = self.rev.passos.get(self.sel).cloned();
        let g = self.est();
        g.set_sel(if p.is_some() { self.sel as i32 } else { -1 });
        let Some(p) = p else {
            if g.get_tela() == 2 {
                g.set_tela(1);
            }
            return;
        };
        g.set_atual(self.item(self.sel, &p));
        // Escrever de volta o mesmo texto levaria o cursor para o começo.
        if g.get_descricao() != p.descricao.as_str() {
            g.set_descricao(p.descricao.as_str().into());
        }
        if g.get_comentario() != p.comentario.as_str() {
            g.set_comentario(p.comentario.as_str().into());
        }
        match p.imagem {
            Some(n) => self.carrega(n),
            None if g.get_tela() == 2 => g.set_tela(1),
            None => {}
        }
    }

    fn carrega(&mut self, nome: String) {
        let vez = self.vez.fetch_add(1, Ordering::SeqCst) + 1;
        if self.grande.as_ref().is_some_and(|(n, _)| *n == nome) {
            return self.est().set_img_pronta(true);
        }
        self.est().set_img_pronta(false);
        let Some(s) = &self.sessao else { return };
        let (pasta, atual) = (s.pasta.clone(), self.vez.clone());
        std::thread::spawn(move || {
            // Quem segura a seta passa por muitos: só o último é aberto.
            std::thread::sleep(Duration::from_millis(40));
            if atual.load(Ordering::SeqCst) != vez {
                return;
            }
            let r = pasta.abre(&nome).map(|i| quadro(&i));
            de_fora(move |e| {
                if e.vez.load(Ordering::SeqCst) != vez {
                    return;
                }
                match r {
                    Ok(q) => {
                        let (w, h) = (q.width() as f32, q.height() as f32);
                        let i = Image::from_rgba8(q);
                        let g = e.est();
                        g.set_imagem(i.clone());
                        g.set_img_w(w);
                        g.set_img_h(h);
                        g.set_img_pronta(true);
                        e.grande = Some((nome, i));
                    }
                    Err(m) => e.erro(&format!("A imagem deste passo não abriu. {m}")),
                }
            });
        });
    }

    fn escolhe(&mut self, i: usize) {
        if i < self.rev.passos.len() {
            self.sel = i;
            self.rev.digitando = None;
            self.mostra_passo();
        }
    }

    fn editou(&mut self, campo: i32, t: &str) {
        self.rev.escreve(self.sel, campo, t);
        self.mostra_lista();
        if let Some(p) = self.rev.passos.get(self.sel) {
            self.est().set_atual(self.item(self.sel, p));
        }
        self.guarda();
    }

    fn trabalha(&mut self, texto: &str) {
        self.ocupado = !texto.is_empty();
        self.est().set_ocupado(texto.into());
    }

    /// Tapa ou recorta, já no arquivo, a parte que a pessoa marcou.
    fn retangulo(&mut self, r: Ret) {
        let ferramenta = self.est().get_ferramenta();
        if self.ocupado || r.w < 2 || r.h < 2 || !(1..=2).contains(&ferramenta) {
            return;
        }
        let Some((id, velha)) = self.rev.passos.get(self.sel).and_then(|p| Some((p.id, p.imagem.clone()?))) else { return };
        let Some(s) = &self.sessao else { return };
        let pasta = s.pasta.clone();
        self.trabalha(if ferramenta == 1 { "Tapando" } else { "Recortando" });
        std::thread::spawn(move || {
            let faz = || -> Result<_, String> {
                let mut i = pasta.abre(&velha)?;
                if ferramenta == 2 {
                    i = imagem::recorta(&i, r).ok_or("A parte marcada é pequena demais.")?;
                } else if !imagem::tapa(&mut i, r) {
                    return Err("A parte marcada ficou fora da imagem.".into());
                }
                let (nome, mini) = pasta.guarda(&i)?;
                Ok((nome, quadro(&mini)))
            };
            let r = faz();
            de_fora(move |e| {
                e.trabalha("");
                match r {
                    Ok((nome, mini)) => {
                        e.minis.insert(nome.clone(), Image::from_rgba8(mini));
                        if e.rev.troca_imagem(id, &velha, nome) {
                            e.mudou();
                        }
                    }
                    Err(m) => e.erro(&m),
                }
            });
        });
    }

    fn exporta(&mut self, para: PathBuf, modo: arq::Modo) {
        let Some(s) = &self.sessao else { return };
        if self.ocupado {
            return;
        }
        let (pasta, passos, f) = (s.pasta.clone(), self.rev.passos.clone(), self.prefs.formato);
        self.trabalha("Salvando");
        std::thread::spawn(move || {
            let anda = |k: usize, n: usize| de_fora(move |e| e.est().set_ocupado(format!("Salvando {} de {n}", k + 1).into()));
            let r = exporta::exporta(f, &passos, &pasta, &para, modo, &anda);
            de_fora(move |e| {
                e.trabalha("");
                match r {
                    Ok(()) => {
                        // Se mudou algo enquanto salvava, ainda há o que salvar.
                        e.rev.salva = e.rev.passos == passos;
                        let n = para.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                        e.avisa("ok", "Passos salvos", &n);
                    }
                    Err(m) => e.erro(&m),
                }
            });
        });
    }

    // ------------------------------------------------------------ sair, descartar, recuperar

    /// Apaga do disco a gravação que estava aberta.
    fn descarta(&mut self) {
        self.rev = Revisao { salva: true, ..Default::default() };
        self.sel = 0;
        self.minis.clear();
        self.grande = None;
        self.vez.fetch_add(1, Ordering::SeqCst);
        self.est().set_imagem(Image::default());
        self.mostra_lista();
        if let Some(Sessao { pasta, salvador }) = self.sessao.take() {
            // Espera a lista que ainda estivesse sendo escrita, senão ela voltaria.
            drop(salvador);
            if let Err(m) = pasta.apaga() {
                self.erro(&m);
            }
        }
    }

    fn fechar(&mut self) {
        if self.fase != Fase::Parado {
            // Fechar no meio não perde o que foi gravado: para e mostra.
            self.para_frente();
            return self.para();
        }
        if self.ocupado {
            return self.erro("Espere terminar para fechar.");
        }
        if self.sem_salvar() {
            return self.est().set_dialogo(2);
        }
        self.sai();
    }

    fn sai(&mut self) {
        self.descarta();
        let _ = slint::quit_event_loop();
    }

    fn pergunta_sobra(&mut self) {
        let Some((_, v)) = self.sobras.first() else { return };
        let quando = v.first().map(|p| p.data_hora()).unwrap_or_default();
        let t = format!("O app fechou antes de salvar uma gravação de {quando}, com {}. Quer recuperar?", quantos(v.len()));
        self.est().set_recuperar_texto(t.into());
        self.est().set_dialogo(3);
    }

    fn responde(&mut self, r: i32) {
        let qual = self.est().get_dialogo();
        self.est().set_dialogo(0);
        match (qual, r) {
            (2, 1) => self.sai(),
            (3, 1) if !self.sobras.is_empty() => {
                let (pasta, v) = self.sobras.remove(0);
                self.recupera(pasta, v);
            }
            (3, 2) if !self.sobras.is_empty() => {
                if let Err(m) = self.sobras.remove(0).0.apaga() {
                    self.erro(&m);
                }
                self.pergunta_sobra();
            }
            // Agora não: fica no disco, e a pergunta volta na próxima vez.
            (3, _) => self.sobras.clear(),
            (4, 1) => {
                self.descarta();
                if self.depois == Depois::Iniciar { self.comeca() } else { self.ir(0) }
            }
            _ => {}
        }
    }

    fn recupera(&mut self, pasta: Pasta, v: Vec<Passo>) {
        pasta.faxina(&v);
        let pasta = Arc::new(pasta);
        let nomes: Vec<String> = v.iter().filter_map(|p| p.imagem.clone()).collect();
        let salvador = Salvador::novo(pasta.clone(), |m| de_fora(move |e| e.erro(&m)));
        self.sessao = Some(Sessao { pasta: pasta.clone(), salvador });
        self.rev = Revisao { passos: v, ..Default::default() };
        self.abre_revisao();
        std::thread::spawn(move || {
            for n in nomes {
                let Some(m) = pasta.mini(&n).map(|m| quadro(&m)) else { continue };
                de_fora(move |e| {
                    e.minis.insert(n, Image::from_rgba8(m));
                    e.mostra_lista();
                });
            }
        });
    }
}

/// A parte marcada, de frações para pontos da imagem. Nada marcado: sem imagem.
fn pedaco(i: &RgbaImage, [x, y, w, h]: [f32; 4]) -> Option<RgbaImage> {
    let (iw, ih) = (i.width() as f32, i.height() as f32);
    let r = Ret { x: (x * iw) as i32, y: (y * ih) as i32, w: (w * iw).round() as i32, h: (h * ih).round() as i32 };
    imagem::recorta(i, r)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rev(n: usize) -> Revisao {
        let mut r = Revisao::default();
        for i in 0..n {
            r.chega(Passo { descricao: format!("d{i}"), imagem: Some(format!("{i}")), ..Default::default() });
        }
        r
    }
    fn textos(r: &Revisao) -> String {
        r.passos.iter().map(|p| p.descricao.as_str()).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn apagar_mover_e_voltar_atras() {
        let mut r = rev(3);
        assert_eq!(r.passos.iter().map(|p| p.id).collect::<Vec<_>>(), [1, 2, 3]);
        r.salva = true;
        assert!(r.apaga(1) && !r.apaga(9) && !r.salva);
        assert_eq!(textos(&r), "d0 d2");
        assert_eq!((r.move_(0, 1), r.move_(1, 1), r.move_(0, -1)), (Some(1), None, None));
        assert_eq!(textos(&r), "d2 d0");
        assert!(r.volta() && r.volta() && !r.volta());
        assert_eq!(textos(&r), "d0 d1 d2");
        assert!(r.refaz() && r.refaz() && !r.refaz());
        assert_eq!(textos(&r), "d2 d0");
        r.volta();
        r.apaga(0);
        assert!(!r.refaz(), "mudar algo encerra o refazer");
    }

    #[test]
    fn digitar_e_uma_mudanca_so() {
        let mut r = rev(2);
        for t in ["a", "ab", "abc"] {
            r.escreve(0, 0, t);
        }
        r.escreve(0, 1, "c");
        r.escreve(1, 0, "x");
        r.escreve(7, 0, "fora");
        assert_eq!(r.desfaz.len(), 3);
        r.volta();
        r.volta();
        assert_eq!((r.passos[0].descricao.as_str(), r.passos[0].comentario.as_str()), ("abc", ""));
        r.volta();
        assert_eq!(textos(&r), "d0 d1");
    }

    #[test]
    fn imagem_nova_so_no_passo_certo() {
        let mut r = rev(2);
        assert!(!r.troca_imagem(2, "0", "9".into()) && !r.troca_imagem(8, "1", "9".into()));
        assert!(r.troca_imagem(2, "1", "9".into()));
        assert_eq!(r.passos[1].imagem.as_deref(), Some("9"));
        r.volta();
        assert_eq!(r.passos[1].imagem.as_deref(), Some("1"));
    }

    #[test]
    fn atalhos() {
        let a = |tela, f, t: &str, s, c, al| atalho(tela, f, t, s, c, al);
        let k = |k: Key| SharedString::from(k).to_string();
        assert_eq!(a(0, Fase::Parado, "a", false, false, true), Some(Comando::Iniciar));
        assert_eq!(a(0, Fase::Gravando, "A", false, false, true), None);
        assert_eq!(a(0, Fase::Gravando, "u", false, false, true), Some(Comando::Pausar));
        assert_eq!(a(0, Fase::Limite, "o", false, false, true), Some(Comando::Parar));
        assert_eq!(a(0, Fase::Pausado, "c", false, false, true), Some(Comando::Comentar));
        assert_eq!(a(0, Fase::Parado, "a", false, false, false), None, "sem o Alt é só uma letra");
        assert_eq!(a(1, Fase::Parado, "z", true, true, false), Some(Comando::Refazer));
        assert_eq!(a(1, Fase::Parado, &k(Key::Delete), false, false, false), Some(Comando::Apagar));
        assert_eq!(a(2, Fase::Parado, &k(Key::Delete), false, false, false), None);
        assert_eq!(a(1, Fase::Parado, &k(Key::UpArrow), false, false, true), Some(Comando::Mover(-1)));
        assert_eq!(a(2, Fase::Parado, &k(Key::Escape), false, false, false), Some(Comando::Voltar));
        assert_eq!(a(1, Fase::Gravando, "z", false, true, false), None);
    }

    #[test]
    fn miudezas() {
        assert_eq!((relogio_txt(Duration::from_secs(65)), relogio_txt(Duration::from_secs(3725))), ("01:05".into(), "1:02:05".into()));
        let i = RgbaImage::new(200, 100);
        assert_eq!(pedaco(&i, [0.5, 0.5, 0.25, 0.25]).unwrap().dimensions(), (50, 25));
        assert!(pedaco(&i, [0.; 4]).is_none());
    }
}
