//! Liga a tela ao resto. Tudo que demora (aparelho, imagens, disco) roda em outras threads e volta
//! por `na_tela`.

use crate::aparelho::{Achado, Aparelho, Escolhas, Evento, Falha, Fonte, ModoCor, Origem, Parada, Pedido, Sinal};
use crate::arq::Modo;
use crate::doc::{Documento, Pagina};
use crate::folha::{self, Folha};
use crate::prefs::Prefs;
use crate::salvar::{self, Formato};
use crate::{App, Est, MiniUi, sistema};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel, Weak};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

/// Lado maior da miniatura guardada e da imagem que aparece grande.
const MINI: u32 = 320;
const VISTA: u32 = 2400;

type Trabalho = Box<dyn FnOnce() + Send>;

/// Uma thread que faz os trabalhos em ordem.
struct Oficina(mpsc::Sender<Trabalho>);
impl Oficina {
    fn nova() -> Oficina {
        let (tx, rx) = mpsc::channel::<Trabalho>();
        std::thread::spawn(move || rx.into_iter().for_each(|t| t()));
        Oficina(tx)
    }
    fn faz(&self, t: impl FnOnce() + Send + 'static) {
        let _ = self.0.send(Box::new(t));
    }
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Ocupado {
    #[default]
    Nada,
    Digitaliza,
    Previa,
    Salva,
}
#[derive(Clone, Copy, PartialEq)]
enum Fase {
    Procurando,
    Nenhum,
    Falhou,
    Pronto,
    Lendo,
}

struct Dados {
    prefs: Prefs,
    doc: Documento,
    achados: Vec<Achado>,
    qual: usize,
    fontes: Vec<Fonte>,
    fonte: usize,
    esc: Escolhas,
    fase: Fase,
    falha: (String, String),
    ocupado: Ocupado,
    parada: Parada,
    parar_salvar: Arc<AtomicBool>,
    minis: HashMap<u64, Folha>,
    prontas: HashMap<u64, (Pagina, slint::Image)>,
    atual: usize,
    /// A página que está grande na tela.
    vista: Option<Pagina>,
    /// Quantas folhas chegaram nesta digitalização.
    novas: u32,
    /// O que uma folha teve de errado depois de chegar.
    problema: Option<String>,
    salvo: Option<PathBuf>,
    fecha_depois: bool,
}

pub struct Janela {
    ui: Weak<App>,
    ap: Arc<dyn Aparelho>,
    folhas: Oficina,
    visor: Oficina,
    d: RefCell<Dados>,
    /// Muda a cada busca de aparelho: resposta de busca antiga é ignorada.
    vez: Cell<u32>,
    vez_foto: Arc<AtomicU64>,
    toast: slint::Timer,
}

thread_local! {
    static JANELA: RefCell<Option<Rc<Janela>>> = const { RefCell::new(None) };
}

/// Roda na thread da interface.
fn na_tela(f: impl FnOnce(&Rc<Janela>) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(j) = Janela::aberta() {
            f(&j);
        }
    });
}
fn textos(v: impl IntoIterator<Item = String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(v.into_iter().map(SharedString::from).collect::<Vec<_>>()))
}
fn plural(n: usize, um: &str, muitos: &str) -> String {
    if n == 1 { format!("1 {um}") } else { format!("{n} {muitos}") }
}

/// O que a folha recebida vira: a página, a miniatura e o arquivo dela já gravado.
fn recebe(bmp: &std::path::Path, pasta: &std::path::Path, id: u64, dpi: Option<i32>) -> Result<(Pagina, Folha), String> {
    let r = (|| {
        let (f, do_bmp) = folha::le_bmp(bmp)?;
        // Vale a resolução pedida: vários drivers escrevem qualquer coisa no arquivo.
        let dpi = dpi.map(|d| (d as f32, d as f32)).or(do_bmp).unwrap_or((300., 300.));
        let p = Pagina { id, w: f.w, h: f.h, cor: f.cor, dpi, giro: 0, recorte: None };
        crate::arq::grava(&p.arquivo(pasta), &f.png()?, Modo::Troca)?;
        Ok((p, f.reduz(MINI)))
    })();
    let _ = std::fs::remove_file(bmp);
    r
}

fn papel_parecido((w, h): (f32, f32)) -> Option<&'static str> {
    let perto = |a: f32, b: f32| (a - b).abs() < 4.;
    [("A4", 210., 297.), ("Carta", 215.9, 279.4), ("A5", 148., 210.), ("Ofício", 215.9, 355.6), ("A3", 297., 420.)]
        .into_iter()
        .find(|(_, a, b)| perto(w, *a) && perto(h, *b) || perto(w, *b) && perto(h, *a))
        .map(|p| p.0)
}

impl Janela {
    pub fn aberta() -> Option<Rc<Janela>> {
        JANELA.with(|j| j.borrow().clone())
    }
    pub fn ui(&self) -> Option<App> {
        self.ui.upgrade()
    }
    fn est(&self, f: impl FnOnce(Est)) {
        if let Some(ui) = self.ui.upgrade() {
            f(ui.global::<Est>());
        }
    }

    pub fn nova(ui: &App) -> Rc<Janela> {
        let prefs = Prefs::le();
        let mut aviso = None;
        let dados = sistema::fluent_dados();
        let doc = Documento::abre(dados.join("paginas")).or_else(|e| {
            // Sem a pasta de dados ainda dá para trabalhar, só que sem recuperar depois.
            aviso = Some(e);
            Documento::abre(std::env::temp_dir().join(format!("AppsLimpos-scanner-{}", std::process::id())))
        });
        let doc = match doc {
            Ok(d) => d,
            Err(e) => {
                eprintln!("scanner: {e}");
                std::process::exit(1);
            }
        };
        let recuperadas = doc.paginas.len();
        let j = Rc::new(Janela {
            ui: ui.as_weak(),
            ap: crate::aparelho::escolhe(),
            folhas: Oficina::nova(),
            visor: Oficina::nova(),
            vez: Cell::new(0),
            vez_foto: Arc::default(),
            toast: slint::Timer::default(),
            d: RefCell::new(Dados {
                esc: Escolhas::default(),
                achados: vec![],
                qual: 0,
                fontes: vec![],
                fonte: 0,
                fase: Fase::Procurando,
                falha: Default::default(),
                ocupado: Ocupado::Nada,
                parada: Parada::default(),
                parar_salvar: Arc::default(),
                minis: HashMap::new(),
                prontas: HashMap::new(),
                atual: 0,
                vista: None,
                novas: 0,
                problema: None,
                salvo: None,
                fecha_depois: false,
                prefs,
                doc,
            }),
        });
        JANELA.with(|v| *v.borrow_mut() = Some(j.clone()));
        j.liga(ui);
        ui.global::<Est>().set_minis(ModelRc::new(VecModel::<MiniUi>::default()));
        if recuperadas > 0 {
            j.nota("warn", "Suas páginas voltaram", &format!("{} da última vez ainda não {} em nenhum arquivo.", plural(recuperadas, "página", "páginas"), if recuperadas == 1 { "foi salva" } else { "foram salvas" }), "");
            j.est(|e| e.set_vista(1));
            j.faz_minis();
        }
        if let Some(e) = aviso {
            j.nota("warn", "As páginas não ficam guardadas", &format!("Não deu para usar a pasta de dados do app. {e}"), "");
        }
        j.pinta_paginas();
        j.procura();
        j
    }

    fn liga(self: &Rc<Self>, ui: &App) {
        let e = ui.global::<Est>();
        macro_rules! ouve {
            ($on:ident, |$j:ident $(, $a:ident)*| $corpo:expr) => {{
                let fraca = Rc::downgrade(self);
                e.$on(move |$($a),*| if let Some($j) = fraca.upgrade() { $corpo });
            }};
        }
        ouve!(on_comando, |j, c| j.comando(&c));
        let fraca = Rc::downgrade(self);
        e.on_tecla(move |t, shift, ctrl, alt| fraca.upgrade().is_some_and(|j| j.tecla(&t, shift, ctrl, alt)));
        ouve!(on_escolher, |j, o, i| j.escolher(&o, i));
        ouve!(on_pede_duplex, |j, v| j.muda_escolha(|e| e.duplex = v));
        ouve!(on_ajustar, |j, o, v, fim| j.ajustar(&o, v, fim));
        ouve!(on_abrir, |j, i| j.abre(i as usize));
        ouve!(on_mover, |j, de, para| j.move_(de, para));
        ouve!(on_salvar_muda, |j, o, v| j.salvar_muda(&o, v));
        ouve!(on_salvar, |j, n| j.salvar(&n));
        let fraca = Rc::downgrade(self);
        ui.window().on_close_requested(move || match fraca.upgrade() {
            Some(j) if !j.pode_fechar() => slint::CloseRequestResponse::KeepWindowShown,
            _ => slint::CloseRequestResponse::HideWindow,
        });
    }

    // -------------------------------------------------------- avisos

    fn nota(&self, tipo: &str, titulo: &str, texto: &str, acao: &str) {
        self.est(|e| {
            e.set_n_tipo(tipo.into());
            e.set_n_texto(texto.into());
            e.set_n_acao(acao.into());
            e.set_n_titulo(titulo.into());
        });
    }
    fn sem_nota(&self) {
        self.nota("", "", "", "");
    }
    fn erro(&self, titulo: &str, r: Result<(), String>) {
        if let Err(e) = r {
            self.nota("err", titulo, &e, "");
        }
    }
    fn diz(&self, icone: &str, t: &str) {
        self.est(|e| {
            e.set_t_icone(icone.into());
            e.set_t_titulo(t.into());
            e.set_t_ver(true);
        });
        let ui = self.ui.clone();
        self.toast.start(slint::TimerMode::SingleShot, Duration::from_millis(2600), move || {
            if let Some(ui) = ui.upgrade() {
                ui.global::<Est>().set_t_ver(false);
            }
        });
    }
    fn dialogo(&self, n: i32) {
        self.est(|e| {
            e.set_dialogo(n);
            if n == 0 {
                e.set_vez_foco(e.get_vez_foco().wrapping_add(1));
            }
        });
    }

    // -------------------------------------------------------- aparelhos

    fn proxima_vez(&self) -> u32 {
        self.vez.set(self.vez.get().wrapping_add(1));
        self.vez.get()
    }
    fn procura(self: &Rc<Self>) {
        if self.d.borrow().ocupado != Ocupado::Nada {
            return;
        }
        self.d.borrow_mut().fase = Fase::Procurando;
        self.pinta_ajustes();
        let (vez, ap) = (self.proxima_vez(), self.ap.clone());
        std::thread::spawn(move || {
            let r = ap.lista();
            na_tela(move |j| if j.vez.get() == vez { j.achou(r) });
        });
    }
    fn achou(self: &Rc<Self>, r: Result<Vec<Achado>, Falha>) {
        {
            let mut d = self.d.borrow_mut();
            d.fontes.clear();
            match r {
                Ok(v) if v.is_empty() => {
                    d.achados.clear();
                    d.fase = Fase::Nenhum;
                    d.falha = ("Nenhum scanner encontrado".into(), "Ligue o aparelho e confira o cabo ou a rede. Se for novo, instale o driver do fabricante e adicione em Configurações > Bluetooth e dispositivos > Impressoras e scanners.".into());
                }
                Ok(v) => {
                    d.qual = v.iter().position(|a| a.id == d.prefs.aparelho).unwrap_or(0);
                    d.achados = v;
                }
                Err(f) => {
                    d.achados.clear();
                    d.fase = Fase::Falhou;
                    d.falha = (f.titulo, f.texto);
                }
            }
        }
        if self.d.borrow().achados.is_empty() { self.pinta_ajustes() } else { self.usa_aparelho() }
    }
    /// Pergunta ao aparelho escolhido o que ele oferece.
    fn usa_aparelho(self: &Rc<Self>) {
        let id = {
            let mut d = self.d.borrow_mut();
            let Some(a) = d.achados.get(d.qual) else { return };
            let id = a.id.clone();
            d.fase = Fase::Lendo;
            d.fontes.clear();
            d.esc = d.prefs.escolhas.get(&id).cloned().unwrap_or_default();
            id
        };
        self.pinta_ajustes();
        self.limpa_mesa();
        let (vez, ap) = (self.proxima_vez(), self.ap.clone());
        std::thread::spawn(move || {
            let r = ap.fontes(&id);
            na_tela(move |j| {
                if j.vez.get() != vez {
                    return;
                }
                {
                    let mut d = j.d.borrow_mut();
                    let d = &mut *d;
                    match r {
                        Ok(v) => {
                            d.fontes = v;
                            d.fonte = d.esc.arruma(&d.fontes).unwrap_or(0);
                            d.fase = Fase::Pronto;
                        }
                        Err(f) => {
                            d.fase = Fase::Falhou;
                            d.falha = (f.titulo, f.texto);
                        }
                    }
                }
                j.pinta_ajustes();
            });
        });
    }
    fn limpa_mesa(&self) {
        self.est(|e| {
            e.set_tem_previa(false);
            e.set_previa(Default::default());
            e.set_ax(0.);
            e.set_ay(0.);
            e.set_bx(1.);
            e.set_by(1.);
        });
    }

    fn muda_escolha(&self, f: impl FnOnce(&mut Escolhas)) {
        {
            let mut d = self.d.borrow_mut();
            let d = &mut *d;
            f(&mut d.esc);
            d.fonte = d.esc.arruma(&d.fontes).unwrap_or(0);
        }
        self.pinta_ajustes();
        self.guarda_escolhas();
    }
    fn guarda_escolhas(&self) {
        let r = {
            let mut d = self.d.borrow_mut();
            let Some(id) = d.achados.get(d.qual).map(|a| a.id.clone()) else { return };
            let esc = d.esc.clone();
            d.prefs.aparelho = id.clone();
            d.prefs.escolhas.insert(id, esc);
            d.prefs.grava()
        };
        self.erro("Suas escolhas não foram guardadas", r);
    }
    fn escolher(self: &Rc<Self>, o: &str, i: i32) {
        let i = i.max(0) as usize;
        let fonte = {
            let d = self.d.borrow();
            if d.ocupado != Ocupado::Nada {
                return;
            }
            d.fontes.get(d.fonte).cloned()
        };
        match (o, fonte) {
            ("aparelho", _) => {
                {
                    let mut d = self.d.borrow_mut();
                    if i >= d.achados.len() || i == d.qual && d.fase == Fase::Pronto {
                        return;
                    }
                    d.qual = i;
                    d.prefs.aparelho = d.achados[i].id.clone();
                }
                self.usa_aparelho();
            }
            ("origem", _) => {
                let nova = self.d.borrow().fontes.get(i).map(|f| f.origem);
                if let Some(o) = nova {
                    self.limpa_mesa();
                    self.muda_escolha(|e| e.origem = o);
                }
            }
            ("modo", Some(f)) => self.muda_escolha(|e| e.modo = f.modos.get(i).copied()),
            ("dpi", Some(f)) => self.muda_escolha(|e| e.dpi = f.dpis.get(i).copied()),
            ("papel", Some(f)) => self.muda_escolha(|e| e.papel = f.papeis.get(i).map(|p| p.nome.into())),
            _ => {}
        }
    }
    fn ajustar(&self, o: &str, v: f32, fim: bool) {
        {
            let mut d = self.d.borrow_mut();
            let d = &mut *d;
            let Some(f) = d.fontes.get(d.fonte) else { return };
            let v = v.round() as i32;
            if o == "brilho" {
                d.esc.brilho = f.brilho.map(|b| b.arruma(v));
            } else {
                d.esc.contraste = f.contraste.map(|b| b.arruma(v));
            }
        }
        self.pinta_ajustes();
        if fim {
            self.guarda_escolhas();
        }
    }

    fn pinta_ajustes(&self) {
        let d = self.d.borrow();
        self.est(|e| {
            e.set_fase(d.fase as i32);
            // A ordem do enum é a da tela.
            e.set_f_titulo(d.falha.0.as_str().into());
            e.set_f_texto(d.falha.1.as_str().into());
            muda_lista(&e.get_aparelhos(), d.achados.iter().map(|a| a.nome.clone()).collect(), |m| e.set_aparelhos(m));
            e.set_aparelho(d.qual as i32);
            let Some(f) = d.fontes.get(d.fonte) else { return };
            let onde = |p: Option<usize>| p.unwrap_or(0) as i32;
            muda_lista(&e.get_origens(), d.fontes.iter().map(|f| f.origem.nome().to_string()).collect(), |m| e.set_origens(m));
            e.set_origem(d.fonte as i32);
            e.set_mesa(f.origem == Origem::Mesa);
            muda_lista(&e.get_modos(), f.modos.iter().map(|m| m.nome().to_string()).collect(), |m| e.set_modos(m));
            e.set_modo(onde(f.modos.iter().position(|m| Some(*m) == d.esc.modo)));
            muda_lista(&e.get_dpis(), f.dpis.iter().map(|v| format!("{v} ppp")).collect(), |m| e.set_dpis(m));
            e.set_dpi(onde(f.dpis.iter().position(|v| Some(*v) == d.esc.dpi)));
            muda_lista(&e.get_papeis(), f.papeis.iter().map(|p| p.nome.to_string()).collect(), |m| e.set_papeis(m));
            e.set_papel(onde(f.papeis.iter().position(|p| Some(p.nome) == d.esc.papel.as_deref())));
            e.set_tem_duplex(f.duplex);
            e.set_duplex(d.esc.duplex);
            let b = f.brilho.unwrap_or(crate::aparelho::Faixa { min: 0, max: 1, passo: 1, padrao: 0 });
            e.set_tem_brilho(f.brilho.is_some());
            e.set_b_min(b.min as f32);
            e.set_b_max(b.max as f32);
            e.set_b_passo(b.passo as f32);
            e.set_b_padrao(b.padrao as f32);
            e.set_brilho(d.esc.brilho.unwrap_or(b.padrao) as f32);
            let c = f.contraste.unwrap_or(crate::aparelho::Faixa { min: 0, max: 1, passo: 1, padrao: 0 });
            e.set_tem_contraste(f.contraste.is_some());
            e.set_c_min(c.min as f32);
            e.set_c_max(c.max as f32);
            e.set_c_passo(c.passo as f32);
            e.set_c_padrao(c.padrao as f32);
            e.set_contraste(d.esc.contraste.unwrap_or(c.padrao) as f32);
            if let Some((w, h)) = f.maximo {
                e.set_mesa_w(w * 25.4);
                e.set_mesa_h(h * 25.4);
            }
        });
    }

    // -------------------------------------------------------- digitalizar

    fn pinta_ocupado(&self, texto: &str, parte: f32) {
        let o = self.d.borrow().ocupado;
        self.est(|e| {
            e.set_ocupado(o as i32);
            e.set_o_texto(texto.into());
            e.set_o_parte(parte);
            if o == Ocupado::Nada {
                e.set_cancelando(false);
            }
        });
    }

    fn digitaliza(self: &Rc<Self>, previa: bool, trocar: Option<u64>) {
        let area = self.ui().map(|ui| {
            let e = ui.global::<Est>();
            [e.get_ax(), e.get_ay(), e.get_bx(), e.get_by()]
        });
        let (pedido, parada, pasta, id0) = {
            let mut d = self.d.borrow_mut();
            let d = &mut *d;
            if d.ocupado != Ocupado::Nada || d.fase != Fase::Pronto {
                return;
            }
            let (Some(a), Some(f)) = (d.achados.get(d.qual), d.fontes.get(d.fonte)) else { return };
            if previa && f.origem != Origem::Mesa {
                return;
            }
            let area = match (area, f.maximo) {
                (Some([x0, y0, x1, y1]), Some((w, h))) => Some([x0 * w, y0 * h, (x1 - x0) * w, (y1 - y0) * h]),
                _ => None,
            };
            let mut p = if previa { Pedido::previa(&a.id, f, &d.esc) } else { Pedido::novo(&a.id, f, &d.esc, area) };
            p.uma = trocar.is_some();
            if let Err(f) = p.confere() {
                nota_depois(self, f);
                return;
            }
            if !previa && trocar.is_none() {
                d.doc.comeca();
                if d.doc.paginas.is_empty() && !d.doc.da_desfazer() {
                    d.minis.clear();
                    d.prontas.clear();
                }
            }
            d.ocupado = if previa { Ocupado::Previa } else { Ocupado::Digitaliza };
            d.parada = Parada::default();
            d.novas = 0;
            d.problema = None;
            (p, d.parada.clone(), d.doc.pasta.clone(), d.doc.novo_id())
        };
        self.sem_nota();
        if previa {
            self.est(|e| e.set_vista(0));
        } else {
            self.guarda_escolhas();
            self.pinta_paginas();
        }
        self.pinta_ocupado("Preparando o scanner…", 0.);

        let ids = Arc::new(AtomicU64::new(id0));
        let trabalhos = self.folhas.0.clone();
        let (dpi, origem, pasta2) = (pedido.dpi, pedido.origem, pasta.clone());
        let sinal: Sinal = Arc::new(move |ev| match ev {
            Evento::Anda(n, parte) => {
                let t = match (previa, origem) {
                    (true, _) => "Fazendo a prévia…".to_string(),
                    (_, Origem::Mesa) => format!("Digitalizando… {:.0}%", parte * 100.),
                    _ => format!("Digitalizando a folha {n}…"),
                };
                na_tela(move |j| j.pinta_ocupado(&t, parte));
            }
            Evento::Estado(s) => na_tela(move |j| j.pinta_ocupado(&format!("{s}…"), 0.)),
            Evento::Folha(bmp) => {
                let (ids, pasta) = (ids.clone(), pasta2.clone());
                let _ = trabalhos.send(Box::new(move || {
                    if previa {
                        let r = folha::le_bmp(&bmp).map(|(f, _)| f.reduz(1600).tela());
                        let _ = std::fs::remove_file(&bmp);
                        return na_tela(move |j| j.chegou_previa(r));
                    }
                    let r = recebe(&bmp, &pasta, ids.fetch_add(1, Ordering::Relaxed), dpi);
                    na_tela(move |j| j.chegou(r, trocar));
                }));
            }
        });
        let (ap, fila) = (self.ap.clone(), self.folhas.0.clone());
        std::thread::spawn(move || {
            let r = ap.digitaliza(&pedido, &pasta, &parada, &sinal);
            // Pela mesma fila: só termina depois da última folha estar guardada.
            let _ = fila.send(Box::new(move || na_tela(move |j| j.terminou(r, previa, trocar.is_some()))));
        });
    }

    fn chegou_previa(&self, r: Result<slint::SharedPixelBuffer<slint::Rgb8Pixel>, String>) {
        match r {
            Ok(b) => self.est(|e| {
                e.set_previa(slint::Image::from_rgb8(b));
                e.set_tem_previa(true);
            }),
            Err(e) => self.d.borrow_mut().problema = Some(e),
        }
    }
    fn chegou(&self, r: Result<(Pagina, Folha), String>, trocar: Option<u64>) {
        let r = {
            let mut d = self.d.borrow_mut();
            match r {
                Ok((p, mini)) => {
                    d.minis.insert(p.id, mini);
                    let id = p.id;
                    let r = match trocar {
                        // Só a primeira folha toma o lugar; se vier outra, entra no fim.
                        Some(velha) if d.novas == 0 => d.doc.substitui(velha, p),
                        _ => d.doc.junta(p),
                    };
                    d.novas += 1;
                    d.atual = d.doc.onde(id).unwrap_or(0);
                    r
                }
                Err(e) => {
                    d.problema.get_or_insert(e);
                    Ok(())
                }
            }
        };
        self.erro("A página não ficou guardada", r);
        self.est(|e| e.set_vista(1));
        self.pinta_paginas();
    }
    fn terminou(&self, r: Result<(), Falha>, previa: bool, troca: bool) {
        let (novas, problema) = {
            let mut d = self.d.borrow_mut();
            d.ocupado = Ocupado::Nada;
            (d.novas as usize, d.problema.take())
        };
        self.pinta_ocupado("", 0.);
        self.pinta_paginas();
        let guardadas = match novas {
            0 => String::new(),
            1 => " A folha que já tinha saído ficou guardada.".into(),
            n => format!(" As {n} folhas que já tinham saído ficaram guardadas."),
        };
        match (r, problema) {
            (Err(f), _) if f.cancelou => self.diz("\u{e4f6}", if previa { "Prévia cancelada" } else { "Digitalização cancelada" }),
            (Err(f), _) => self.nota("err", &f.titulo, &format!("{}{guardadas}", f.texto), ""),
            (Ok(()), Some(p)) => self.nota("err", "Uma folha não deu certo", &format!("{p}{guardadas}"), ""),
            (Ok(()), None) if previa => {}
            (Ok(()), None) if troca => self.diz("\u{e184}", "Página trocada"),
            (Ok(()), None) => self.diz("\u{e184}", &plural(novas, "página digitalizada", "páginas digitalizadas")),
        }
    }

    // -------------------------------------------------------- páginas

    /// Miniaturas das páginas que vieram da última vez.
    fn faz_minis(&self) {
        let d = self.d.borrow();
        for p in d.doc.paginas.iter().filter(|p| !d.minis.contains_key(&p.id)).cloned() {
            let pasta = d.doc.pasta.clone();
            self.folhas.faz(move || {
                let r = Folha::le_png(&p.arquivo(&pasta), p.cor).map(|f| f.reduz(MINI));
                na_tela(move |j| {
                    match r {
                        Ok(f) => {
                            j.d.borrow_mut().minis.insert(p.id, f);
                        }
                        Err(e) => j.nota("err", "Uma página não abriu", &e, ""),
                    }
                    j.pinta_paginas();
                });
            });
        }
    }

    fn pinta_paginas(&self) {
        let Some(ui) = self.ui() else { return };
        let e = ui.global::<Est>();
        let mut d = self.d.borrow_mut();
        let d = &mut *d;
        d.atual = d.atual.min(d.doc.paginas.len().saturating_sub(1));
        let v: Vec<MiniUi> = d
            .doc
            .paginas
            .iter()
            .map(|p| {
                if d.prontas.get(&p.id).is_none_or(|(q, _)| q != p)
                    && let Some(m) = d.minis.get(&p.id)
                    && let Ok(f) = m.arruma(p.recorte_em(m.w, m.h), p.giro)
                {
                    d.prontas.insert(p.id, (p.clone(), slint::Image::from_rgb8(f.tela())));
                }
                let foto = d.prontas.get(&p.id).filter(|(q, _)| q == p).map(|(_, i)| i.clone());
                let (w, h) = p.milimetros();
                MiniUi { tem: foto.is_some(), foto: foto.unwrap_or_default(), w, h, descricao: descreve(p).into() }
            })
            .collect();
        // Mesma quantidade: troca só o conteúdo, para não desmontar o que a pessoa está segurando.
        let m = e.get_minis();
        if m.row_count() == v.len() {
            v.into_iter().enumerate().for_each(|(i, x)| m.set_row_data(i, x));
        } else {
            e.set_minis(ModelRc::new(VecModel::from(v)));
        }
        e.set_da_desfazer(d.doc.da_desfazer());
        e.set_da_refazer(d.doc.da_refazer());
        let n = d.doc.paginas.len();
        let Some(p) = d.doc.paginas.get(d.atual).cloned() else {
            d.vista = None;
            self.vez_foto.fetch_add(1, Ordering::Relaxed);
            e.set_atual(0);
            e.set_tem_foto(false);
            e.set_cortando(false);
            e.set_p_info("".into());
            return;
        };
        e.set_atual(d.atual as i32);
        e.set_p_info(format!("{} de {n} · {}", d.atual + 1, descreve(&p)).into());
        e.set_tem_recorte(p.recorte.is_some());
        let (w, h) = p.milimetros();
        e.set_pag_w(w);
        e.set_pag_h(h);
        if d.vista.as_ref() == Some(&p) {
            return;
        }
        if d.vista.as_ref().is_none_or(|v| v.id != p.id) {
            e.set_zoom(1.);
        }
        e.set_cortando(false);
        d.vista = Some(p.clone());
        // Primeiro a miniatura esticada, na hora; a nítida vem em seguida.
        match d.prontas.get(&p.id) {
            Some((_, i)) => {
                e.set_foto(i.clone());
                e.set_tem_foto(true);
            }
            None => e.set_tem_foto(false),
        }
        let vez = self.vez_foto.fetch_add(1, Ordering::Relaxed) + 1;
        let (vezes, pasta) = (self.vez_foto.clone(), d.doc.pasta.clone());
        self.visor.faz(move || {
            if vezes.load(Ordering::Relaxed) != vez {
                return;
            }
            let r = p.carrega(&pasta).map(|f| f.reduz(VISTA).tela());
            na_tela(move |j| {
                if j.vez_foto.load(Ordering::Relaxed) != vez {
                    return;
                }
                match r {
                    Ok(b) => j.est(|e| {
                        e.set_foto(slint::Image::from_rgb8(b));
                        e.set_tem_foto(true);
                    }),
                    Err(e) => j.nota("err", "A página não abriu", &e, ""),
                }
            });
        });
    }

    fn abre(&self, i: usize) {
        {
            let mut d = self.d.borrow_mut();
            if i >= d.doc.paginas.len() || i == d.atual {
                return;
            }
            d.atual = i;
        }
        self.pinta_paginas();
    }
    fn move_(&self, de: i32, para: i32) {
        let (Ok(de), Ok(para)) = (usize::try_from(de), usize::try_from(para)) else { return };
        let n = self.d.borrow().doc.paginas.len();
        if de < n && para < n && de != para {
            self.edita(|d| {
                d.atual = para;
                d.doc.move_(de, para)
            });
        }
    }
    /// Uma mudança nas páginas. Enquanto digitaliza ou salva, não.
    fn edita(&self, f: impl FnOnce(&mut Dados) -> Result<(), String>) {
        let r = {
            let mut d = self.d.borrow_mut();
            if d.ocupado != Ocupado::Nada {
                return;
            }
            f(&mut d)
        };
        self.erro("A mudança não ficou guardada", r);
        self.pinta_paginas();
    }

    // -------------------------------------------------------- comandos

    fn tecla(self: &Rc<Self>, t: &str, shift: bool, ctrl: bool, alt: bool) -> bool {
        use slint::platform::Key;
        let Some(ui) = self.ui() else { return false };
        let e = ui.global::<Est>();
        let k = |x: Key| t.chars().next() == Some(char::from(x));
        let paginas = e.get_vista() == 1;
        let c = if alt {
            return false;
        } else if ctrl {
            match t.to_lowercase().as_str() {
                "s" => "salvar",
                "n" => "digitalizar",
                "p" => "previa",
                "z" if shift => "refazer",
                "z" => "desfazer",
                "y" => "refazer",
                "r" if paginas => if shift { "esquerda" } else { "direita" },
                "e" if paginas => "recortar",
                "a" if e.get_vista() == 0 => "area-inteira",
                "+" | "=" if paginas => "zoom+",
                "-" if paginas => "zoom-",
                "0" if paginas => "zoom0",
                _ if k(Key::LeftArrow) && paginas => "antes",
                _ if k(Key::RightArrow) && paginas => "depois",
                _ => return false,
            }
        } else if k(Key::Escape) {
            if e.get_cortando() {
                "cancela-recorte"
            } else if e.get_ocupado() != 0 {
                "cancelar"
            } else if e.get_vista() == 3 {
                "vista-paginas"
            } else {
                "fechar-nota"
            }
        } else if k(Key::F5) {
            "procurar"
        } else if k(Key::Return) && e.get_cortando() {
            "recorta"
        } else if !paginas || e.get_cortando() {
            return false;
        } else if k(Key::Delete) {
            "apagar"
        } else if k(Key::LeftArrow) || k(Key::PageUp) {
            "anterior"
        } else if k(Key::RightArrow) || k(Key::PageDown) {
            "proxima"
        } else if k(Key::Home) {
            "primeira"
        } else if k(Key::End) {
            "ultima"
        } else {
            return false;
        };
        self.comando(c);
        true
    }

    fn comando(self: &Rc<Self>, c: &str) {
        let Some(ui) = self.ui() else { return };
        let e = ui.global::<Est>();
        let (atual, n, livre) = {
            let d = self.d.borrow();
            (d.atual, d.doc.paginas.len(), d.ocupado == Ocupado::Nada)
        };
        let zoom = |z: f32| if !e.get_cortando() { e.set_zoom(z.clamp(1., 8.)) };
        match c {
            "procurar" => self.procura(),
            "digitalizar" => self.digitaliza(false, None),
            "previa" => self.digitaliza(true, None),
            "de-novo" => {
                let id = self.d.borrow().doc.paginas.get(atual).map(|p| p.id);
                if id.is_some() {
                    self.digitaliza(false, id);
                }
            }
            "cancelar" => {
                let d = self.d.borrow();
                match d.ocupado {
                    Ocupado::Nada => return,
                    Ocupado::Salva => d.parar_salvar.store(true, Ordering::Relaxed),
                    _ => d.parada.para(),
                }
                e.set_cancelando(true);
            }
            "normal" => self.muda_escolha(|e| (e.brilho, e.contraste) = (None, None)),
            "area-inteira" => {
                e.set_ax(0.);
                e.set_ay(0.);
                e.set_bx(1.);
                e.set_by(1.);
            }

            "anterior" if atual > 0 => self.abre(atual - 1),
            "proxima" => self.abre(atual + 1),
            "primeira" => self.abre(0),
            "ultima" if n > 0 => self.abre(n - 1),
            "antes" if atual > 0 => self.move_(atual as i32, atual as i32 - 1),
            "depois" => self.move_(atual as i32, atual as i32 + 1),
            "direita" => self.edita(|d| d.doc.gira(atual, 1)),
            "esquerda" => self.edita(|d| d.doc.gira(atual, 3)),
            "apagar" if n > 0 && livre => {
                self.edita(|d| d.doc.apaga(atual));
                self.diz("\u{e4a6}", "Página apagada. Ctrl+Z traz de volta");
            }
            "desfazer" => self.edita(|d| d.doc.desfaz()),
            "refazer" => self.edita(|d| d.doc.refaz()),
            "recortar" if n > 0 && livre && e.get_tem_foto() => {
                e.set_cx(0.);
                e.set_cy(0.);
                e.set_dx(1.);
                e.set_dy(1.);
                e.set_zoom(1.);
                e.set_cortando(true);
            }
            "cancela-recorte" => self.fim_do_recorte(&e),
            "recorta" => {
                let q = [e.get_cx(), e.get_cy(), e.get_dx(), e.get_dy()];
                self.fim_do_recorte(&e);
                if q != [0., 0., 1., 1.] {
                    self.edita(|d| {
                        let Some(p) = d.doc.paginas.get(atual) else { return Ok(()) };
                        let r = folha::recorte_na_original(q, p.recorte, p.giro, (p.w, p.h));
                        d.doc.recorta(atual, Some(r))
                    });
                }
            }
            "sem-recorte" => {
                self.fim_do_recorte(&e);
                self.edita(|d| d.doc.recorta(atual, None));
            }
            "zoom+" => zoom(e.get_zoom() * 1.25),
            "zoom-" => zoom(e.get_zoom() / 1.25),
            "zoom0" => zoom(1.),
            "zoom2" => zoom(2.5),
            "vista-paginas" => e.set_vista(1),

            "salvar" if livre && n > 0 => self.abre_salvar(),
            "pasta" => {
                let atual = self.d.borrow().prefs.pasta();
                if let Some(p) = sistema::escolhe_pasta(ui.window(), &atual) {
                    self.d.borrow_mut().prefs.pasta = p;
                    self.pinta_salvar();
                }
            }
            "sem-conflito" => e.set_s_conflito(false),
            "fechar-dialogo" => {
                self.d.borrow_mut().fecha_depois = false;
                self.dialogo(0);
            }
            "fechar-nota" => self.sem_nota(),
            "acao-nota" => {
                if let Some(p) = self.d.borrow().salvo.clone() {
                    mostra(p);
                }
            }
            "descartar" if livre && n > 0 => {
                e.set_d_titulo("Descartar tudo?".into());
                e.set_d_texto(format!("{} e isso não dá para desfazer. O que você já salvou em arquivo continua lá.", if n == 1 { "A página da tela será apagada".into() } else { format!("As {n} páginas da tela serão apagadas") }).into());
                self.dialogo(3);
            }
            "descarta" => {
                self.dialogo(0);
                self.edita(|d| {
                    d.minis.clear();
                    d.prontas.clear();
                    d.doc.descarta()
                });
                self.sem_nota();
            }
            "salvar-e-fechar" => {
                self.d.borrow_mut().fecha_depois = true;
                self.abre_salvar();
            }
            "guardar-e-fechar" => sai(),
            "descartar-e-fechar" => {
                let r = self.d.borrow_mut().doc.descarta();
                match r {
                    Ok(()) => sai(),
                    Err(m) => {
                        self.dialogo(0);
                        self.erro("Não deu para descartar", Err(m));
                    }
                }
            }
            _ => {}
        }
    }
    fn fim_do_recorte(&self, e: &Est) {
        e.set_cortando(false);
        e.set_vez_foco(e.get_vez_foco().wrapping_add(1));
    }

    // -------------------------------------------------------- salvar

    fn abre_salvar(&self) {
        let nome = chrono::Local::now().format("Digitalização %Y-%m-%d").to_string();
        self.est(|e| {
            e.set_s_erro("".into());
            e.set_s_conflito(false);
            let d = self.d.borrow();
            let f = d.prefs.formato;
            e.set_s_nome(salvar::nome_livre(&d.prefs.pasta(), &nome, f, d.doc.paginas.len()).into());
        });
        self.pinta_salvar();
        self.dialogo(1);
    }
    fn pinta_salvar(&self) {
        let d = self.d.borrow();
        let (f, n) = (d.prefs.formato, d.doc.paginas.len());
        self.est(|e| {
            e.set_s_formato(f as i32);
            e.set_s_pasta(d.prefs.pasta().to_string_lossy().as_ref().into());
            e.set_s_qualidade(d.prefs.qualidade as f32);
            e.set_s_abrir(d.prefs.abrir);
            e.set_s_resumo(
                match (f.um_so() || n == 1, f) {
                    (true, _) if n > 1 => format!("As {n} páginas num arquivo só."),
                    (true, _) => "Um arquivo.".into(),
                    _ => format!("Um arquivo por página, numerados de 1 a {n}."),
                }
                .into(),
            );
        });
    }
    fn salvar_muda(&self, o: &str, v: f32) {
        {
            let p = &mut self.d.borrow_mut().prefs;
            match o {
                "formato" => p.formato = Formato::TODOS.get(v.max(0.) as usize).copied().unwrap_or_default(),
                "qualidade" => p.qualidade = (v as i32).clamp(10, 100),
                _ => p.abrir = v > 0.5,
            }
        }
        self.est(|e| e.set_s_erro("".into()));
        self.pinta_salvar();
    }
    /// `pedido`: o nome digitado, ou a resposta ao conflito ("troca" ou "outro", com o nome já guardado).
    fn salvar(self: &Rc<Self>, pedido: &str) {
        let Some(ui) = self.ui() else { return };
        let e = ui.global::<Est>();
        let (nome, modo) = match (e.get_s_conflito(), pedido) {
            (true, "troca") => (e.get_s_nome().to_string(), Modo::Troca),
            (true, _) => (e.get_s_outro().to_string(), Modo::Novo),
            (false, n) => (n.trim().to_string(), Modo::Novo),
        };
        if let Err(m) = crate::arq::nome_valido(&nome) {
            e.set_s_conflito(false);
            return e.set_s_erro(m.into());
        }
        let (p, parar) = {
            let mut d = self.d.borrow_mut();
            if d.ocupado != Ocupado::Nada || d.doc.paginas.is_empty() {
                return;
            }
            let (pasta, f, n) = (d.prefs.pasta(), d.prefs.formato, d.doc.paginas.len());
            if modo == Modo::Novo {
                let ja: Vec<PathBuf> = salvar::destinos(&pasta, &nome, f, n).into_iter().filter(|p| crate::arq::ocupado(p)).collect();
                if let Some(p) = ja.first() {
                    let quais = if ja.len() == 1 { format!("“{}” já está na pasta.", crate::arq::nome(p)) } else { format!("{} arquivos com esses nomes já estão na pasta, a começar por “{}”.", ja.len(), crate::arq::nome(p)) };
                    e.set_s_resumo(format!("{quais} Substituir apaga o que está lá.").into());
                    e.set_s_outro(salvar::nome_livre(&pasta, &nome, f, n).into());
                    e.set_s_nome(nome.into());
                    e.set_s_conflito(true);
                    return;
                }
            }
            d.ocupado = Ocupado::Salva;
            d.parar_salvar = Arc::default();
            let p = salvar::Pedido { origem: d.doc.pasta.clone(), paginas: d.doc.paginas.clone(), formato: f, pasta, nome, qualidade: d.prefs.qualidade as u8 };
            (p, d.parar_salvar.clone())
        };
        self.dialogo(0);
        self.sem_nota();
        self.pinta_ocupado("Salvando…", 0.);
        let r = self.d.borrow().prefs.grava();
        self.erro("Suas escolhas não foram guardadas", r);
        std::thread::spawn(move || {
            let n = p.paginas.len();
            let anda = move |i: usize| na_tela(move |j| j.pinta_ocupado(&format!("Salvando a página {} de {n}…", (i + 1).min(n)), i as f32 / n as f32));
            let r = salvar::salva(&p, modo, &anda, &parar);
            na_tela(move |j| j.salvou(r, p));
        });
    }
    fn salvou(&self, r: Result<Vec<PathBuf>, String>, p: salvar::Pedido) {
        let fecha = {
            let mut d = self.d.borrow_mut();
            d.ocupado = Ocupado::Nada;
            std::mem::take(&mut d.fecha_depois) && r.is_ok()
        };
        self.pinta_ocupado("", 0.);
        let v = match r {
            Ok(v) => v,
            Err(e) if e == salvar::PAROU => return self.nota("warn", "Salvamento cancelado", &e, ""),
            Err(e) => return self.nota("err", "Não deu para salvar", &format!("{e} As páginas continuam aqui."), ""),
        };
        let r = self.d.borrow_mut().doc.salvou(&p.paginas);
        let (titulo, texto) = match v.as_slice() {
            [um] => (format!("Salvo: {}", crate::arq::nome(um)), format!("Em {}. A próxima digitalização começa um documento novo.", p.pasta.display())),
            _ => (format!("{} arquivos salvos", v.len()), format!("De “{}” em diante, em {}. A próxima digitalização começa um documento novo.", crate::arq::nome(&v[0]), p.pasta.display())),
        };
        self.nota("ok", &titulo, &texto, "Mostrar na pasta");
        self.erro("Salvou, mas a lista de pendentes não foi atualizada", r);
        let abrir = {
            let mut d = self.d.borrow_mut();
            d.salvo = v.first().cloned();
            d.prefs.abrir
        };
        if let (true, Some(p)) = (abrir, v.first()) {
            mostra(p.clone());
        }
        if fecha {
            // Um instante para o Explorador receber o pedido.
            slint::Timer::single_shot(Duration::from_millis(if abrir { 600 } else { 0 }), sai);
        }
    }

    // -------------------------------------------------------- fechar

    /// Chamado quando a pessoa fecha a janela. `false` = ainda não.
    fn pode_fechar(&self) -> bool {
        let d = self.d.borrow();
        let ja_pediu = match d.ocupado {
            Ocupado::Nada => true,
            Ocupado::Salva => d.parar_salvar.swap(true, Ordering::Relaxed),
            _ => {
                let p = d.parada.parou();
                d.parada.para();
                p
            }
        };
        if !ja_pediu {
            drop(d);
            self.est(|e| e.set_cancelando(true));
            self.nota("warn", "Cancelando antes de fechar", "Espere um instante. Se o aparelho não responder, feche de novo e o app sai assim mesmo.", "");
            return false;
        }
        // Com o aparelho preso, sair já: as páginas ficam guardadas para a próxima vez.
        if d.ocupado != Ocupado::Nada || !d.doc.sujo() {
            return true;
        }
        let n = d.doc.paginas.len();
        drop(d);
        self.est(|e| {
            e.set_d_titulo(if n == 1 { "Uma página ainda não foi salva".into() } else { format!("{n} páginas ainda não foram salvas").into() });
            e.set_d_texto("Guardando para depois, elas voltam quando você abrir o Scanner de novo.".into());
        });
        self.dialogo(2);
        false
    }
    pub fn ao_sair(&self) {
        let mut d = self.d.borrow_mut();
        // Digitalização presa pode ainda estar escrevendo na pasta: a limpeza fica para a próxima vez.
        if d.ocupado == Ocupado::Nada {
            d.doc.fecha();
        }
    }
}

fn nota_depois(j: &Rc<Janela>, f: Falha) {
    // Mostra depois que os dados forem soltos.
    let j = Rc::downgrade(j);
    slint::Timer::single_shot(Duration::ZERO, move || {
        if let Some(j) = j.upgrade() {
            j.nota("warn", &f.titulo, &f.texto, "");
        }
    });
}
fn sai() {
    let _ = slint::quit_event_loop();
}
fn mostra(p: PathBuf) {
    std::thread::spawn(move || {
        if let Err(e) = sistema::mostra_na_pasta(&p) {
            na_tela(move |j| j.nota("err", "Não deu para mostrar a pasta", &e, ""));
        }
    });
}
/// Só troca a lista se ela mudou: trocar fecha a seleção aberta.
fn muda_lista(tem: &ModelRc<SharedString>, v: Vec<String>, poe: impl FnOnce(ModelRc<SharedString>)) {
    if tem.row_count() != v.len() || tem.iter().zip(&v).any(|(a, b)| a != b.as_str()) {
        poe(textos(v));
    }
}
fn descreve(p: &Pagina) -> String {
    let mm = p.milimetros();
    let tamanho = papel_parecido(mm).map_or_else(|| format!("{:.0} × {:.0} mm", mm.0, mm.1), String::from);
    let cor = [ModoCor::PretoEBranco, ModoCor::Cinza, ModoCor::Cores][p.cor as usize].nome();
    format!("{tamanho} · {:.0} ppp · {cor}", p.dpi.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::folha::{Cor, faz_bmp};

    #[test]
    fn receber_uma_folha() {
        let d = crate::teste::pasta("receber");
        let f = crate::teste::folha(827, 1169, Cor::Cinza);
        let b = d.join("folha-1.bmp");
        std::fs::write(&b, faz_bmp(&f, 72, false)).unwrap();
        let (p, mini) = recebe(&b, &d, 7, Some(100)).unwrap();
        assert_eq!((p.dpi, p.w, mini.h), ((100., 100.), 827, MINI));
        assert_eq!(descreve(&p), "A4 · 100 ppp · Tons de cinza");
        assert_eq!(p.carrega(&d).unwrap(), f);
        assert!(!b.exists(), "o BMP some");
        std::fs::write(&b, b"BM nada").unwrap();
        assert!(recebe(&b, &d, 8, None).is_err() && !b.exists());
        assert_eq!(papel_parecido((297., 210.)), Some("A4"));
        assert_eq!(papel_parecido((50., 60.)), None);
    }
}
