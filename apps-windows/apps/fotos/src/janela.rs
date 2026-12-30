//! O que as três telas (galeria, foto e edição) dividem: estado, comandos, teclado, menus,
//! diálogos e avisos.

use crate::biblioteca::{Grupo, Indice, Ordem, Tipo, Vista};
use crate::carrega::Formato;
use crate::edicao::Edicao;
use crate::galeria::Galeria;
use crate::minis::Oficina;
use crate::prefs::Prefs;
use crate::receita::Receita;
use crate::visor::Visor;
use crate::{App, Est, ItemMenu, arq, icones as ic, salvar, sistema};
use fluent::tema::{self, Evento};
use paint_motor::Img;
use paint_motor::impressao::{Pagina, leiaute};
use slint::platform::Key;
use slint::{ComponentHandle, Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, SharedString, Timer, VecModel};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// O que está esperando a resposta de um diálogo.
#[derive(Clone)]
pub enum Espera {
    Lixeira(Vec<PathBuf>),
    Renomear(PathBuf),
    Redim,
    Imprimir,
    Fundo,
    PorCima,
    Descartar(Depois),
}
/// O que fazer depois de descartar a edição.
#[derive(Clone)]
pub enum Depois {
    Voltar,
    Abrir(PathBuf),
    Sair,
}

pub struct Redim {
    /// Tamanho atual do resultado e o pedido.
    pub base: (i32, i32),
    pub w: String,
    pub h: String,
    pub pct: bool,
    pub prop: bool,
    pub formato: usize,
    pub qualidade: i32,
}

pub struct Estado {
    pub prefs: Prefs,
    pub g: Galeria,
    pub v: Visor,
    pub ed: Option<Edicao>,
    pub palco_ed: Option<(f32, f32)>,
    pub espera: Option<Espera>,
    pub redim: Option<Redim>,
    pub pagina_papel: Pagina,
    pub margem: i32,
    pub fundo_modo: i32,
    pub indice: Arc<Mutex<Option<Indice>>>,
}

#[derive(Clone)]
pub struct Janela {
    ui: slint::Weak<App>,
    pub st: Rc<RefCell<Estado>>,
    aviso: Rc<Timer>,
}

thread_local! {
    static ABERTA: RefCell<Option<Janela>> = const { RefCell::new(None) };
}

/// Roda `f` na interface, vindo de uma thread de fundo.
pub fn na_ui(f: impl FnOnce(&Janela) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(j) = Janela::aberta() {
            f(&j);
        }
    });
}
/// Trabalho fora da interface.
pub fn no_fundo(f: impl FnOnce() + Send + 'static) {
    let r = std::thread::Builder::new().name("fotos".into()).spawn(f);
    if r.is_err() {
        na_ui(|j| j.erro("Sem memória", "O Windows não deixou começar esta tarefa. Feche outros programas e tente de novo."));
    }
}

pub fn pixels(i: &Img) -> SharedPixelBuffer<Rgba8Pixel> {
    SharedPixelBuffer::clone_from_slice(i.bytes(), i.w as u32, i.h as u32)
}
pub fn modelo<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}
/// Troca só as linhas que mudaram: refazer a lista toda recriaria os elementos da tela.
pub fn acerta<T: Clone + PartialEq + 'static>(m: &VecModel<T>, v: Vec<T>) {
    while m.row_count() > v.len() {
        m.remove(m.row_count() - 1);
    }
    for (i, x) in v.into_iter().enumerate() {
        match m.row_data(i) {
            Some(y) if y == x => {}
            Some(_) => m.set_row_data(i, x),
            None => m.push(x),
        }
    }
}

pub fn item(id: &str, icone: &str, texto: &str, atalho: &str) -> ItemMenu {
    ItemMenu { id: id.into(), icone: icone.into(), texto: texto.into(), atalho: atalho.into(), ativo: true, ..Default::default() }
}
pub trait NoMenu {
    fn linha(self) -> Self;
    fn marcado(self, v: bool) -> Self;
    fn se(self, v: bool) -> Self;
    fn perigo(self) -> Self;
}
impl NoMenu for ItemMenu {
    fn linha(mut self) -> Self {
        self.linha = true;
        self
    }
    fn marcado(mut self, v: bool) -> Self {
        self.marcado = v;
        self
    }
    fn se(mut self, v: bool) -> Self {
        self.ativo = v;
        self
    }
    fn perigo(mut self) -> Self {
        self.perigo = true;
        self
    }
}

impl Janela {
    pub fn nova(ui: &App) -> Janela {
        let prefs = Prefs::le();
        let oficina = Oficina::nova(fluent::data_dir("fotos").join("miniaturas"), 2, |p, i| {
            let b = i.map(|i| pixels(&i));
            na_ui(move |j| j.chegou_mini(p, b));
        });
        let vista = Vista { ordem: prefs.ordem, crescente: prefs.crescente, grupo: prefs.grupo, tipo: prefs.tipo, ..Default::default() };
        let st = Estado {
            g: Galeria::nova(vista, oficina),
            v: Visor::novo(),
            ed: None,
            palco_ed: None,
            espera: None,
            redim: None,
            pagina_papel: Pagina { paisagem: false, margem_h: 12., margem_v: 12., centro_h: true, centro_v: true, escala: None },
            margem: 1,
            fundo_modo: 0,
            indice: Arc::default(),
            prefs,
        };
        let j = Janela { ui: ui.as_weak(), st: Rc::new(RefCell::new(st)), aviso: Rc::new(Timer::default()) };
        ABERTA.set(Some(j.clone()));
        let g = ui.global::<Est>();
        g.set_ver_tira(j.st.borrow().prefs.tira);
        g.set_ver_info(j.st.borrow().prefs.info);
        g.set_r_formatos(modelo(Formato::TODOS.iter().map(|f| f.nome().into()).collect()));
        j.liga(ui);
        j.liga_galeria(ui);
        j.liga_visor(ui);
        j.liga_edicao(ui);
        j.mostra_pastas();
        j.varre();
        j
    }
    pub fn aberta() -> Option<Janela> {
        ABERTA.with_borrow(|j| j.clone())
    }
    pub fn ui(&self) -> Option<App> {
        self.ui.upgrade()
    }
    /// Mexe nas propriedades da tela.
    pub fn est(&self, f: impl FnOnce(&Est)) {
        if let Some(ui) = self.ui() {
            f(&ui.global::<Est>());
        }
    }
    pub fn tela(&self) -> i32 {
        self.ui().map_or(0, |u| u.global::<Est>().get_tela())
    }
    pub fn escala(&self) -> f32 {
        self.ui().map_or(1., |u| u.window().scale_factor()).max(0.5)
    }
    /// Devolve o teclado para os atalhos do app.
    pub fn foca(&self) {
        self.est(|g| g.set_vez_foco(g.get_vez_foco() + 1));
    }
    pub fn grava_prefs(&self) {
        let r = self.st.borrow().prefs.grava();
        if let Err(e) = r {
            self.erro("Não deu para guardar", &e);
        }
    }
    pub fn ao_sair(&self) {
        let _ = self.st.borrow().prefs.grava();
    }

    // ------------------------------------------------------------ avisos

    fn mostra(&self, ev: Evento, titulo: &str, texto: &str) {
        self.est(|g| {
            g.set_t_icone(match ev {
                Evento::Ok => ic::CHECK_CIRCLE.into(),
                Evento::Erro => ic::X_CIRCLE.into(),
                Evento::Atencao => ic::WARNING.into(),
            });
            g.set_t_titulo(titulo.into());
            g.set_t_texto(texto.into());
            g.set_t_ver(true);
        });
        tema::evento(ev);
        let j = self.clone();
        let ms = if texto.len() > 60 { 6000 } else { 3500 };
        self.aviso.start(slint::TimerMode::SingleShot, Duration::from_millis(ms), move || j.est(|g| g.set_t_ver(false)));
    }
    pub fn ok(&self, titulo: &str, texto: &str) {
        self.mostra(Evento::Ok, titulo, texto);
    }
    pub fn atencao(&self, titulo: &str, texto: &str) {
        self.mostra(Evento::Atencao, titulo, texto);
    }
    pub fn erro(&self, titulo: &str, texto: &str) {
        self.mostra(Evento::Erro, titulo, texto);
    }

    // ------------------------------------------------------------ diálogos

    pub fn pergunta(&self, e: Espera, titulo: &str, texto: &str, sim: &str) {
        self.st.borrow_mut().espera = Some(e);
        self.est(|g| {
            g.set_d_titulo(titulo.into());
            g.set_d_texto(texto.into());
            g.set_d_valor(sim.into());
            g.set_d_erro("".into());
            g.set_dialogo("confirma".into());
        });
    }
    fn abre_dialogo(&self, e: Espera, nome: &str) {
        self.st.borrow_mut().espera = Some(e);
        self.est(|g| {
            g.set_d_erro("".into());
            g.set_dialogo(nome.into());
        });
    }
    fn fecha_dialogo(&self) {
        self.st.borrow_mut().espera = None;
        self.est(|g| g.set_dialogo("".into()));
        self.foca();
    }
    fn dialogo_ok(&self, texto: &str) {
        let Some(e) = self.st.borrow().espera.clone() else { return };
        match e {
            Espera::Lixeira(v) => {
                self.fecha_dialogo();
                self.manda_lixeira(v);
            }
            Espera::Renomear(p) => match arq::renomeia(&p, texto.trim_end()) {
                Ok(q) => {
                    self.fecha_dialogo();
                    self.renomeou(&p, &q);
                }
                Err(e) => self.est(|g| g.set_d_erro(e.as_str().into())),
            },
            Espera::Redim => self.redim_ok(),
            Espera::Imprimir => {
                self.fecha_dialogo();
                self.imprime();
            }
            Espera::Fundo => {
                self.fecha_dialogo();
                self.poe_fundo();
            }
            Espera::PorCima => {
                self.fecha_dialogo();
                self.salva(salvar::Destino::PorCima, None, None, None);
            }
            Espera::Descartar(d) => {
                self.fecha_dialogo();
                self.fecha_edicao();
                match d {
                    Depois::Voltar => {}
                    Depois::Abrir(p) => self.abre(p),
                    Depois::Sair => {
                        let _ = slint::quit_event_loop();
                    }
                }
            }
        }
    }

    /// Arquivos em que os comandos agem: os marcados, o que está aberto ou o que tem o foco.
    pub fn alvos(&self) -> Vec<PathBuf> {
        let s = self.st.borrow();
        if self.tela() != 0 {
            return s.v.atual().map(|i| i.caminho.to_path_buf()).into_iter().collect();
        }
        s.g.alvos()
    }

    fn pede_lixeira(&self) {
        let v = self.alvos();
        let (t, x) = match v.len() {
            0 => return,
            1 => ("Mandar para a Lixeira?".to_string(), format!("“{}” sai desta pasta e vai para a Lixeira do Windows, de onde dá para restaurar.", arq::nome(&v[0]))),
            n => (format!("Mandar {n} itens para a Lixeira?"), "Eles saem das pastas e vão para a Lixeira do Windows, de onde dá para restaurar.".into()),
        };
        self.pergunta(Espera::Lixeira(v), &t, &x, "Mandar para a Lixeira");
    }
    fn manda_lixeira(&self, v: Vec<PathBuf>) {
        no_fundo(move || {
            let (foi, erro) = sistema::lixeira(&v);
            na_ui(move |j| {
                j.sairam(&foi);
                match erro {
                    None => j.ok("Na Lixeira", &if foi.len() == 1 { arq::nome(&foi[0]) } else { format!("{} itens", foi.len()) }),
                    Some(e) => j.erro(if foi.is_empty() { "Nada foi para a Lixeira" } else { "Nem tudo foi para a Lixeira" }, &e),
                }
            });
        });
    }
    /// Tira da galeria e do visualizador o que não existe mais.
    pub fn sairam(&self, v: &[PathBuf]) {
        if v.is_empty() {
            return;
        }
        {
            let mut s = self.st.borrow_mut();
            let s = &mut *s;
            s.g.itens.retain(|i| !v.iter().any(|p| **p == *i.caminho));
            s.g.sel.itens.retain(|i| !v.iter().any(|p| **p == **i));
            v.iter().for_each(|p| {
                s.prefs.favoritos.remove(p);
            });
        }
        self.reorganiza(true);
        self.saiu_do_visor(v);
        self.grava_prefs();
    }
    fn renomeou(&self, de: &Path, para: &Path) {
        {
            let mut s = self.st.borrow_mut();
            let s = &mut *s;
            s.prefs.renomeou(de, para);
            let novo: Arc<Path> = para.into();
            for i in s.g.itens.iter_mut().chain(s.v.lista.iter_mut()) {
                if *i.caminho == *de {
                    i.caminho = novo.clone();
                }
            }
            if s.g.sel.itens.remove(de) {
                s.g.sel.itens.insert(novo);
            }
            s.v.renomeou(de, para);
        }
        self.grava_prefs();
        self.reorganiza(true);
        self.mostra_nome();
        self.mostra_info();
        self.ok("Renomeado", &arq::nome(para));
    }

    // ------------------------------------------------------------ menus

    pub fn abre_menu(&self, itens: Vec<ItemMenu>, x: f32, y: f32) {
        self.est(|g| {
            g.set_menu_aberto(false);
            g.set_menu(modelo(itens));
            g.set_menu_x(x);
            g.set_menu_y(y);
            g.set_menu_aberto(true);
        });
    }
    fn menu(&self, nome: &str, x: f32, y: f32) {
        let s = self.st.borrow();
        let p = &s.prefs;
        let v = match nome {
            "ordem" => vec![
                item("ordem:0", ic::CALENDAR, "Data em que foi tirada", "").marcado(p.ordem == Ordem::Tirada),
                item("ordem:1", ic::CALENDAR_PLUS, "Data de criação", "").marcado(p.ordem == Ordem::Criada),
                item("ordem:2", ic::CLOCK, "Data de modificação", "").marcado(p.ordem == Ordem::Modificada),
                item("ordem:3", ic::TEXT_AA, "Nome", "").marcado(p.ordem == Ordem::Nome),
                item("ordem:4", ic::HARD_DRIVE, "Tamanho", "").marcado(p.ordem == Ordem::Tamanho),
                item("sentido:0", ic::SORT_DESCENDING, "Do maior para o menor", "").marcado(!p.crescente).linha(),
                item("sentido:1", ic::SORT_ASCENDING, "Do menor para o maior", "").marcado(p.crescente),
                item("grupo:0", ic::CALENDAR_DOTS, "Agrupar por mês", "").marcado(p.grupo == Grupo::Mes).linha(),
                item("grupo:1", ic::FOLDERS, "Agrupar por pasta", "").marcado(p.grupo == Grupo::Pasta),
                item("grupo:2", ic::ROWS, "Sem grupos", "").marcado(p.grupo == Grupo::Nenhum),
                item("tipo:0", ic::IMAGES, "Fotos e vídeos", "").marcado(p.tipo == Tipo::Tudo).linha(),
                item("tipo:1", ic::IMAGE, "Só fotos", "").marcado(p.tipo == Tipo::Fotos),
                item("tipo:2", ic::VIDEO, "Só vídeos", "").marcado(p.tipo == Tipo::Videos),
            ],
            "tamanho" => vec![
                item("tam:0", ic::GRID_NINE, "Pequenas", "").marcado(p.tamanho == 0),
                item("tam:1", ic::GRID_FOUR, "Médias", "").marcado(p.tamanho == 1),
                item("tam:2", ic::SQUARE, "Grandes", "").marcado(p.tamanho == 2),
                item("rio:1", ic::ROWS, "Na proporção da foto", "").marcado(p.rio).linha(),
                item("rio:0", ic::SQUARES_FOUR, "Quadradas", "").marcado(!p.rio),
            ],
            "galeria" => vec![
                item("abrir", ic::IMAGE, "Abrir foto…", "Ctrl+O"),
                item("adicionar-pasta", ic::FOLDER_PLUS, "Adicionar pasta…", ""),
                item("atualizar", ic::ARROWS_CLOCKWISE, "Atualizar", "Ctrl+Shift+R").se(!p.pastas.is_empty()),
                item("tudo", ic::SELECTION_ALL, "Selecionar tudo", "Ctrl+A").linha().se(!s.g.vazia()),
                item("slides", ic::SLIDESHOW, "Apresentação", "F5").se(!s.g.vazia()),
            ],
            "marcadas" => vec![
                item("favorito", ic::HEART, "Favoritar ou tirar", ""),
                item("copiar", ic::COPY, "Copiar", "Ctrl+C"),
                item("compartilhar", ic::SHARE_NETWORK, "Compartilhar…", ""),
                item("tudo", ic::SELECTION_ALL, "Selecionar tudo", "Ctrl+A"),
            ],
            "slides" => {
                let mut v: Vec<ItemMenu> = [3, 5, 10, 30].iter().map(|n| item(&format!("tempo:{n}"), ic::TIMER, &format!("{n} segundos"), "").marcado(p.intervalo == *n)).collect();
                v.push(item("aleatoria", ic::SHUFFLE, "Ordem aleatória", "").marcado(p.aleatoria).linha());
                v.push(item("repetir", ic::REPEAT, "Recomeçar no fim", "").marcado(p.repetir));
                v.push(item("sair-cheia", ic::X, "Sair da apresentação", "Esc").linha());
                v
            }
            "salvar" => vec![
                item("salvar-copia", ic::FLOPPY_DISK, "Salvar uma cópia…", "Ctrl+S"),
                item("redim", ic::RESIZE, "Redimensionar ou mudar o formato…", ""),
                item("copiar", ic::COPY, "Copiar o resultado", "Ctrl+C"),
                item("por-cima", ic::WARNING, "Salvar por cima do original…", "").linha().perigo(),
            ],
            "foto" => s.v.menu(),
            _ => return,
        };
        drop(s);
        self.abre_menu(v, x, y);
    }

    // ------------------------------------------------------------ comandos

    fn liga(&self, ui: &App) {
        let g = ui.global::<Est>();
        let j = self.clone();
        g.on_comando(move |c| j.comando(&c));
        let j = self.clone();
        g.on_tecla(move |t, s, c, a| j.tecla(&t, s, c, a));
        let j = self.clone();
        g.on_d_ok(move |t| j.dialogo_ok(&t));
        let j = self.clone();
        g.on_redim(move |c, v| j.redim_mexe(&c, &v));
        let j = self.clone();
        ui.window().on_close_requested(move || {
            if j.ui().is_some_and(|u| u.global::<Est>().get_salvando()) {
                j.atencao("Salvando a foto", "Espere terminar para fechar.");
                return slint::CloseRequestResponse::KeepWindowShown;
            }
            if j.edicao_pendente() {
                j.pergunta_descartar(Depois::Sair);
                return slint::CloseRequestResponse::KeepWindowShown;
            }
            let _ = slint::quit_event_loop();
            slint::CloseRequestResponse::HideWindow
        });
    }

    pub fn edicao_pendente(&self) -> bool {
        self.st.borrow().ed.as_ref().is_some_and(|e| e.h.mudou())
    }
    pub fn pergunta_descartar(&self, d: Depois) {
        self.pergunta(Espera::Descartar(d), "Descartar as mudanças?", "A edição desta foto ainda não foi salva. O arquivo original está como sempre esteve.", "Descartar");
    }

    /// Abre um arquivo que veio de fora (linha de comando, arrastado, outra abertura do app).
    pub fn pede_abrir(&self, p: PathBuf) {
        if self.edicao_pendente() {
            self.pergunta_descartar(Depois::Abrir(p));
        } else {
            self.fecha_edicao();
            self.abre(p);
        }
    }

    pub fn comando(&self, c: &str) {
        let (nome, resto) = c.split_once(':').unwrap_or((c, ""));
        let n: i32 = resto.parse().unwrap_or(0);
        if let Some(m) = nome.strip_prefix("menu-") {
            let mut p = resto.split(':').map(|v| v.parse::<f32>().unwrap_or(0.));
            return self.menu(m, p.next().unwrap_or(0.), p.next().unwrap_or(0.));
        }
        match nome {
            "fechar-menu" => {
                self.est(|g| g.set_menu_aberto(false));
                self.foca();
            }
            "fechar-dialogo" => self.fecha_dialogo(),
            "abrir" => {
                if let Some(p) = self.ui().and_then(|u| sistema::escolhe_abrir(u.window())) {
                    self.pede_abrir(p);
                }
            }
            "lixeira" => self.pede_lixeira(),
            "favorito" => self.favorita(),
            "renomear" => {
                let Some(p) = self.alvos().into_iter().next() else { return };
                self.est(|g| {
                    g.set_d_valor(arq::radical(&p).into());
                    g.set_d_sufixo(format!(".{}", p.extension().unwrap_or_default().to_string_lossy()).into());
                });
                self.abre_dialogo(Espera::Renomear(p), "renomear");
            }
            "mostrar" => {
                if let Some(p) = self.alvos().into_iter().next() {
                    no_fundo(move || {
                        if let Err(e) = sistema::mostra_na_pasta(&p) {
                            na_ui(move |j| j.erro("Não deu para abrir a pasta", &e));
                        }
                    });
                }
            }
            "copiar-caminho" => {
                let v = self.alvos();
                let t = v.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("\r\n");
                self.diz(sistema::copia_txt(&t), "Caminho copiado", &if v.len() == 1 { t.clone() } else { format!("{} caminhos", v.len()) });
            }
            "copiar" if self.tela() == 0 => {
                let v = self.alvos();
                if !v.is_empty() {
                    self.diz(sistema::copia_arquivos(&v), "Copiado", &if v.len() == 1 { arq::nome(&v[0]) } else { format!("{} arquivos", v.len()) });
                }
            }
            "copiar" => self.copia_imagem(),
            "compartilhar" => {
                let v = self.alvos();
                if v.is_empty() {
                    return;
                }
                no_fundo(move || {
                    let r = sistema::prepara_compartilhar(&v);
                    na_ui(move |j| {
                        let Some(ui) = j.ui() else { return };
                        match r.and_then(|a| sistema::compartilha(ui.window(), a)) {
                            Ok(()) if sistema::protegido() => j.ok("Compartilhar", "No modo de teste o painel do Windows não abre."),
                            Ok(()) => {}
                            Err(e) => j.erro("Não deu para compartilhar", &e),
                        }
                    });
                });
            }
            "imprimir" => {
                let Some(m) = self.st.borrow().v.mostrada.clone() else { return };
                self.st.borrow_mut().pagina_papel.paisagem = m.w > m.h;
                let mini = Image::from_rgba8(pixels(&crate::carrega::cabe(&m, 420)));
                self.est(|g| g.set_i_foto(mini));
                self.previa_papel();
                self.abre_dialogo(Espera::Imprimir, "imprimir");
            }
            "i-paisagem" => {
                self.st.borrow_mut().pagina_papel.paisagem = n == 1;
                self.previa_papel();
            }
            "i-margem" => {
                let mut s = self.st.borrow_mut();
                s.margem = n.clamp(0, 2);
                let m = [0., 12., 25.][s.margem as usize];
                (s.pagina_papel.margem_h, s.pagina_papel.margem_v) = (m, m);
                drop(s);
                self.previa_papel();
            }
            "fundo" => {
                if self.st.borrow().v.mostrada.is_some() {
                    self.abre_dialogo(Espera::Fundo, "fundo");
                }
            }
            "fundo-modo" => {
                self.st.borrow_mut().fundo_modo = n;
                self.est(|g| g.set_fundo_modo(n));
            }
            "redim" => self.abre_redim(),
            "salvar-copia" => self.salva_copia(None, None, None),
            "por-cima" => self.pede_por_cima(),
            _ => {
                if !(self.comando_galeria(nome, n) || self.comando_visor(nome, n) || self.comando_edicao(nome, n)) {
                    debug_assert!(false, "comando sem dono: {c}");
                }
            }
        }
    }

    /// Aviso de copiar: deu certo ou o motivo de não ter dado.
    pub fn diz(&self, r: Result<(), String>, titulo: &str, texto: &str) {
        match r {
            Ok(()) => self.ok(titulo, texto),
            Err(e) => self.erro("Não deu para copiar", &e),
        }
    }

    fn favorita(&self) {
        let v = self.alvos();
        if v.is_empty() {
            return;
        }
        {
            let f = &mut self.st.borrow_mut().prefs.favoritos;
            // Se todos já são, tira; senão, marca os que faltam.
            if v.iter().all(|p| f.contains(p)) {
                v.iter().for_each(|p| {
                    f.remove(p);
                });
            } else {
                f.extend(v);
            }
        }
        self.grava_prefs();
        self.reorganiza(true);
        self.mostra_nome();
    }

    fn tecla(&self, t: &str, shift: bool, ctrl: bool, alt: bool) -> bool {
        let e = |k: Key| SharedString::from(k) == t;
        let Some(ui) = self.ui() else { return false };
        if !ui.global::<Est>().get_dialogo().is_empty() || ui.global::<Est>().get_menu_aberto() {
            return false;
        }
        // AltGr chega como Ctrl+Alt e serve para digitar.
        let ctrl = ctrl && !alt;
        let min = t.to_lowercase();
        let tela = self.tela();
        let c = match min.as_str() {
            "o" if ctrl => "abrir",
            "c" if ctrl && shift => "copiar-caminho",
            "c" if ctrl => "copiar",
            "p" if ctrl && tela == 1 => "imprimir",
            "s" if ctrl && tela > 0 => "salvar-copia",
            _ if e(Key::Delete) && tela < 2 => "lixeira",
            _ if e(Key::F2) && tela < 2 => "renomear",
            _ if e(Key::F5) && tela < 2 => "slides",
            _ => "",
        };
        if !c.is_empty() {
            self.comando(c);
            return true;
        }
        match tela {
            0 => self.tecla_galeria(&min, &e, shift, ctrl),
            1 => self.tecla_visor(&min, &e, ctrl, alt),
            _ => self.tecla_edicao(&min, &e, shift, ctrl),
        }
    }

    // ------------------------------------------------------------ impressão e tela de fundo

    fn previa_papel(&self) {
        let s = self.st.borrow();
        let Some(m) = &s.v.mostrada else { return };
        let p = &s.pagina_papel;
        let papel = if p.paisagem { (297., 210.) } else { (210., 297.) };
        let l = leiaute(papel, p, (m.w, m.h), (96., 96.));
        self.est(|g| {
            g.set_i_paisagem(p.paisagem);
            g.set_i_margem(s.margem);
            g.set_i_x((l.util.0 + l.canto.0) / papel.0);
            g.set_i_y((l.util.1 + l.canto.1) / papel.1);
            g.set_i_w(l.img.0 / papel.0);
            g.set_i_h(l.img.1 / papel.1);
        });
    }
    fn imprime(&self) {
        let (m, p, n) = {
            let s = self.st.borrow();
            (s.v.mostrada.clone(), s.pagina_papel, s.v.atual().map(|i| i.nome()).unwrap_or_default())
        };
        let (Some(m), Some(ui)) = (m, self.ui()) else { return };
        // Depois que o diálogo sair da tela: o do Windows trava a janela.
        let j = self.clone();
        Timer::single_shot(Duration::from_millis(60), move || match sistema::imprime(ui.window(), &m, &p, &n) {
            Ok(true) => j.ok("Enviado para a impressora", &n),
            Ok(false) => {}
            Err(e) => j.erro("Não deu para imprimir", &e),
        });
    }
    fn poe_fundo(&self) {
        let s = self.st.borrow();
        let (Some(f), Some(m)) = (s.v.foto.clone(), s.v.mostrada.clone()) else { return };
        let (modo, girada) = (s.fundo_modo, s.v.quartos != 0);
        no_fundo(move || {
            let pronto = matches!(arq::extensao(&f.caminho).as_str(), "jpg" | "jpeg" | "png" | "bmp") && !girada;
            let p = if pronto {
                Ok(f.caminho.clone())
            } else {
                // O Windows precisa de um arquivo num formato comum e que continue existindo.
                let p = fluent::data_dir("fotos").join("tela-de-fundo.jpg");
                let g = crate::carrega::Gravar { formato: Formato::Jpeg, qualidade: 95, exif: None, icc: f.icc.as_deref() };
                crate::carrega::codifica(&m, &g).and_then(|(b, _)| arq::grava(&p, &b, arq::Modo::Troca)).map(|_| p)
            };
            let r = p.and_then(|p| sistema::tela_de_fundo(&p, modo));
            na_ui(move |j| match r {
                Ok(()) => j.ok("Tela de fundo trocada", &arq::nome(&f.caminho)),
                Err(e) => j.erro("A tela de fundo não mudou", &e),
            });
        });
    }

    // ------------------------------------------------------------ redimensionar

    /// A receita do que está na tela: a da edição, ou só o giro do visualizador.
    fn receita(&self) -> Receita {
        let s = self.st.borrow();
        match &s.ed {
            Some(e) => e.h.atual.clone(),
            None => Receita { quartos: s.v.quartos, ..Default::default() },
        }
    }
    fn abre_redim(&self) {
        let r = self.receita();
        let Some(f) = self.st.borrow().v.foto.clone() else { return };
        let base = r.saida(f.img.w, f.img.h);
        let formato = Formato::TODOS.iter().position(|k| *k == salvar::formato_de(&f)).unwrap_or(0);
        let mut s = self.st.borrow_mut();
        let qualidade = s.prefs.qualidade;
        s.redim = Some(Redim { base, w: base.0.to_string(), h: base.1.to_string(), pct: false, prop: true, formato, qualidade });
        drop(s);
        let disco = f.marca.map_or(String::new(), |m| format!(", {}", arq::tamanho_txt(m.1)));
        self.est(|g| g.set_d_texto(format!("Agora: {} × {} px{disco}", base.0, base.1).into()));
        self.mostra_redim();
        self.abre_dialogo(Espera::Redim, "redim");
    }
    fn redim_mexe(&self, campo: &str, v: &str) {
        {
            let mut s = self.st.borrow_mut();
            let Some(r) = s.redim.as_mut() else { return };
            r.mexe(campo, v);
        }
        self.mostra_redim();
    }
    fn mostra_redim(&self) {
        let s = self.st.borrow();
        let Some(r) = &s.redim else { return };
        self.est(|g| {
            g.set_r_w(r.w.as_str().into());
            g.set_r_h(r.h.as_str().into());
            g.set_r_pct(r.pct);
            g.set_r_prop(r.prop);
            g.set_r_formato(r.formato as i32);
            g.set_r_qualidade(r.qualidade as f32);
            g.set_d_erro("".into());
            g.set_r_saida(match r.tamanho() {
                Ok((w, h)) => format!("Vai ficar com {w} × {h} px, em {}.", Formato::TODOS[r.formato].nome()).into(),
                Err(e) => e.into(),
            });
        });
    }
    fn redim_ok(&self) {
        let r = {
            let s = self.st.borrow();
            let Some(r) = &s.redim else { return };
            r.tamanho().map(|t| (t, r.base, Formato::TODOS[r.formato], r.qualidade))
        };
        match r {
            Err(e) => self.est(|g| g.set_d_erro(e.into())),
            Ok((t, base, f, q)) => {
                self.fecha_dialogo();
                self.st.borrow_mut().prefs.qualidade = q;
                self.grava_prefs();
                self.salva_copia((t != base).then_some(t), Some(f), Some(q as u8));
            }
        }
    }
}

impl Redim {
    /// Um campo mudou. Com proporção presa, o outro acompanha.
    fn mexe(&mut self, campo: &str, v: &str) {
        let (bw, bh) = self.base;
        let razao = bh as f64 / bw as f64;
        match campo {
            "pct" => {
                let t = self.tamanho().unwrap_or(self.base);
                self.pct = v == "1";
                (self.w, self.h) = if self.pct {
                    let p = |a: i32, b: i32| crate::exif::num(a as f64 * 100. / b as f64, 1);
                    (p(t.0, bw), p(t.1, bh))
                } else {
                    (t.0.to_string(), t.1.to_string())
                };
            }
            "w" => {
                self.w = v.into();
                if self.prop
                    && let Some(px) = salvar::medida(v, bw, self.pct)
                {
                    self.h = if self.pct { v.trim().into() } else { ((px as f64 * razao).round() as i32).max(1).to_string() };
                }
            }
            "h" => {
                self.h = v.into();
                if self.prop
                    && let Some(px) = salvar::medida(v, bh, self.pct)
                {
                    self.w = if self.pct { v.trim().into() } else { ((px as f64 / razao).round() as i32).max(1).to_string() };
                }
            }
            "prop" => {
                self.prop = v == "1";
                if self.prop {
                    let w = self.w.clone();
                    self.mexe("w", &w);
                }
            }
            "formato" => self.formato = v.parse().unwrap_or(0).min(Formato::TODOS.len() - 1),
            "qualidade" => self.qualidade = (v.parse::<f32>().unwrap_or(92.) as i32).clamp(1, 100),
            _ => {}
        }
    }
    fn tamanho(&self) -> Result<(i32, i32), &'static str> {
        let (Some(w), Some(h)) = (salvar::medida(&self.w, self.base.0, self.pct), salvar::medida(&self.h, self.base.1, self.pct)) else {
            return Err("Use números maiores que zero, até 30000 px por lado.");
        };
        if w as i64 * h as i64 > paint_motor::MAX_PX { Err("Grande demais: o limite é 100 megapixels.") } else { Ok((w, h)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redimensionar_mantem_a_proporcao() {
        let mut r = Redim { base: (4000, 3000), w: "4000".into(), h: "3000".into(), pct: false, prop: true, formato: 0, qualidade: 92 };
        r.mexe("w", "1000");
        assert_eq!((r.h.as_str(), r.tamanho()), ("750", Ok((1000, 750))));
        r.mexe("h", "1500");
        assert_eq!(r.w, "2000");
        r.mexe("pct", "1");
        assert_eq!((r.w.as_str(), r.h.as_str()), ("50", "50"));
        r.mexe("w", "25");
        assert_eq!(r.tamanho(), Ok((1000, 750)));
        r.mexe("pct", "0");
        assert_eq!(r.w, "1000");
        r.mexe("prop", "0");
        r.mexe("h", "10");
        assert_eq!(r.tamanho(), Ok((1000, 10)));
        r.mexe("w", "abc");
        assert!(r.tamanho().is_err());
        r.mexe("w", "30000");
        r.mexe("h", "30000");
        assert!(r.tamanho().unwrap_err().contains("100"));
    }
}
