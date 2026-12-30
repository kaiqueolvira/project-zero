//! Liga a tela ao editor: comandos, atalhos, papel, régua, diálogos e arquivos.

use crate::arq::{self, Conteudo, Tipo};
use crate::medida as md;
use crate::modelo::{self, Bloco, Doc, Imagem, Item as Peca, Papel, Perdas};
use crate::rico::{Cores, Paginador, Rico, de_cr};
use crate::{App, F, Item, Ph, Traco, rtf, sistema};
use serde::{Deserialize, Serialize};
use slint::{Color, ComponentHandle, Image, Model, ModelRc, SharedString, Timer, TimerMode, VecModel, Weak};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, SystemTime};
use windows::Win32::UI::Controls::RichEdit::*;

thread_local! {
    static ABERTA: RefCell<Option<Rc<Janela>>> = const { RefCell::new(None) };
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Ajustes {
    recentes: Vec<String>,
    regua: bool,
    barra: bool,
    papel_do_tema: bool,
    quebra: i32,
    unidade: usize,
    numerar: bool,
}
impl Default for Ajustes {
    fn default() -> Self {
        Ajustes { recentes: vec![], regua: true, barra: true, papel_do_tema: false, quebra: 1, unidade: 0, numerar: true }
    }
}

type Depois = Box<dyn FnOnce(&Rc<Janela>)>;

#[derive(Clone, Default)]
struct Recuos {
    primeira: i32,
    esq: i32,
    dir: i32,
    tabs: Vec<u32>,
}

struct Estado {
    caminho: Option<PathBuf>,
    tipo: Tipo,
    papel: Papel,
    perdas: Perdas,
    /// A pessoa já aceitou gravar sem o que está em `perdas` (ou sem formatação, em .txt).
    aceitou: bool,
    mexido: Option<SystemTime>,
    zoom: f32,
    rola_x: f32,
    cursor: (i32, i32),
    a: Ajustes,
    resposta: Option<Box<dyn FnOnce(&Rc<Janela>, i32)>>,
    regua: Option<Recuos>,
    paginas: Option<(Paginador, Vec<i32>, usize)>,
    fontes: Vec<String>,
    /// Largura e altura da figura no diálogo de tamanho.
    figura: Option<Imagem>,
    apertado: bool,
    link: Option<String>,
}

pub struct Janela {
    ui: Weak<App>,
    r: Rico,
    e: RefCell<Estado>,
    pendente: Cell<bool>,
    /// Espaço para a página na visualização, em pontos lógicos.
    area_pagina: Cell<(f32, f32)>,
    t_conta: Timer,
    t_aviso: Timer,
}

fn modelo_de<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}
fn textos(v: Vec<String>) -> ModelRc<SharedString> {
    modelo_de(v.into_iter().map(Into::into).collect())
}
fn cor3(c: Color) -> [u8; 3] {
    [c.red(), c.green(), c.blue()]
}
fn cor(c: [u8; 3]) -> Color {
    Color::from_rgb_u8(c[0], c[1], c[2])
}
fn no_disco() -> PathBuf {
    fluent::data_dir("wordpad").join("ajustes.json")
}

const TITULO_PERDAS: &str = "Nem tudo cabe no WordPad";

impl Janela {
    pub fn nova(ui: &App) -> Result<Rc<Janela>, String> {
        let r = Rico::novo()?;
        r.limpa()?;
        let a: Ajustes = std::fs::read(no_disco()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let j = Rc::new(Janela {
            ui: ui.as_weak(),
            r,
            e: RefCell::new(Estado {
                caminho: None,
                tipo: Tipo::Rtf,
                papel: Papel::default(),
                perdas: Perdas::new(),
                aceitou: false,
                mexido: None,
                zoom: 100.,
                rola_x: 0.,
                cursor: (0, 0),
                a: Ajustes { quebra: a.quebra.clamp(0, 2), unidade: a.unidade.min(3), ..a },
                resposta: None,
                regua: None,
                paginas: None,
                fontes: sistema::fontes(),
                figura: None,
                apertado: false,
                link: None,
            }),
            pendente: Cell::new(false),
            area_pagina: Cell::new((0., 0.)),
            t_conta: Timer::default(),
            t_aviso: Timer::default(),
        });
        ABERTA.with(|a| *a.borrow_mut() = Some(j.clone()));
        j.liga(ui);
        let w = Rc::downgrade(&j);
        j.r.ao_mudar(move || {
            if let Some(j) = w.upgrade() {
                j.pede_desenho();
            }
        });
        Ok(j)
    }

    fn com(f: impl FnOnce(&Rc<Janela>)) {
        if let Some(j) = ABERTA.with(|a| a.borrow().clone()) {
            f(&j);
        }
    }

    pub fn ao_sair(&self) {
        self.r.ao_mudar(|| {});
        ABERTA.with(|a| a.borrow_mut().take());
    }

    fn guarda_ajustes(&self) {
        let p = no_disco();
        if let Ok(b) = serde_json::to_vec_pretty(&self.e.borrow().a) {
            if let Some(d) = p.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = arq::grava(&p, &b);
        }
    }

    fn aviso(&self, titulo: &str, texto: &str, erro: bool) {
        let Some(ui) = self.ui.upgrade() else { return };
        ui.set_aviso(titulo.into());
        ui.set_aviso_detalhe(texto.into());
        ui.set_aviso_erro(erro);
        ui.set_aviso_visivel(true);
        if erro {
            fluent::tema::evento(fluent::tema::Evento::Erro);
        }
        let w = self.ui.clone();
        self.t_aviso.start(TimerMode::SingleShot, Duration::from_secs(if texto.len() > 60 { 7 } else { 4 }), move || {
            if let Some(ui) = w.upgrade() {
                ui.set_aviso_visivel(false);
            }
        });
    }
    fn erro(&self, titulo: &str, e: &str) {
        self.aviso(titulo, e, true);
    }

    /// Respostas: 0 cancelar, 1 confirmar, 2 a do meio.
    fn pergunta(&self, titulo: &str, texto: &str, sim: &str, meio: &str, perigo: bool, f: impl FnOnce(&Rc<Janela>, i32) + 'static) {
        let Some(ui) = self.ui.upgrade() else { return };
        ui.set_p_titulo(titulo.into());
        ui.set_p_texto(texto.into());
        ui.set_p_sim(sim.into());
        ui.set_p_meio(meio.into());
        ui.set_p_perigo(perigo);
        self.e.borrow_mut().resposta = Some(Box::new(f));
        ui.set_dialogo("pergunta".into());
    }

    // -------------------------------------------------------- desenho

    fn pede_desenho(&self) {
        if !self.pendente.replace(true) {
            Timer::single_shot(Duration::ZERO, || Janela::com(|j| j.desenha()));
        }
    }

    /// Pontos lógicos de tela por twip de papel.
    fn px(&self) -> f32 {
        96. / 1440. * self.e.borrow().zoom / 100.
    }

    /// Põe a folha no lugar e diz ao editor o tamanho dela.
    pub fn arruma(&self) {
        let Some(ui) = self.ui.upgrade() else { return };
        let esc = ui.window().scale_factor();
        let px = self.px();
        let (vw, vh) = (ui.get_folha_w() - 12., ui.get_folha_h());
        if vw < 40. || vh < 40. {
            return;
        }
        let mut e = self.e.borrow_mut();
        let p = e.papel;
        let certo = |v: f32| (v * esc).round() / esc;
        let (papel_x, papel_w, img_x, img_w, total_x);
        if e.a.quebra == 1 {
            papel_w = p.w as f32 * px;
            total_x = papel_w + 24.;
            e.rola_x = e.rola_x.clamp(0., (total_x - vw - 12.).max(0.));
            papel_x = if total_x <= vw { (vw - papel_w) / 2. } else { 12. - e.rola_x };
            img_x = papel_x + p.esq as f32 * px;
            img_w = p.util() as f32 * px;
        } else {
            (papel_x, papel_w, img_x, img_w, total_x) = (0., vw + 12., 24., vw - 36., 0.);
            e.rola_x = 0.;
        }
        ui.set_papel_x(papel_x);
        ui.set_papel_w(papel_w);
        ui.set_img_x(certo(img_x));
        ui.set_img_y(certo(12.));
        let (iw, ih) = ((img_w * esc).round() as i32, ((vh - 12.) * esc).floor() as i32);
        ui.set_img_w(iw as f32 / esc);
        ui.set_img_h(ih as f32 / esc);
        ui.set_total_x(total_x);
        ui.set_pos_x(e.rola_x);
        ui.set_util(img_w);
        let quebra = e.a.quebra != 0;
        let un = e.a.unidade;
        drop(e);
        let (antes, depois) = if quebra && total_x > 0. { (p.esq, p.w - p.esq) } else { ((20. / px) as i32, (img_w / px) as i32) };
        let t = md::tracos(un, antes, depois, px as f64);
        ui.set_tracos(modelo_de(t.into_iter().map(|(x, texto, alto)| Traco { x: x as f32 * px, texto: texto.into(), alto }).collect()));
        self.r.quebra(quebra);
        self.r.tamanho(iw, ih, 1440. * px * esc);
    }

    fn desenha(&self) {
        let Some(ui) = self.ui.upgrade() else { return };
        // O desenho e as leituras abaixo também avisam mudança; `pendente` ligado as ignora.
        match self.r.pinta() {
            Ok(b) => ui.set_figura(Image::from_rgb8(b)),
            Err(e) => self.erro("Não deu para mostrar o texto", &e),
        }
        let esc = ui.window().scale_factor();
        if let Some((x, y, h)) = self.r.cursor() {
            ui.set_cur_x(x as f32 / esc);
            ui.set_cur_y(y as f32 / esc);
            ui.set_cur_h(h as f32 / esc);
            self.segue_cursor(&ui, x, y, x as f32 / esc);
        }
        ui.set_cursor(self.r.cursor().is_some());
        let q = self.r.rolagem();
        ui.set_total(q.total as f32 / esc);
        ui.set_pos(q.pos as f32 / esc);
        if self.e.borrow().a.quebra == 0 {
            ui.set_total_x((q.total_x as f32) / esc + 36.);
            ui.set_pos_x(q.pos_x as f32 / esc);
        }
        self.mostra_formato(&ui);
        self.mostra_nome(&ui);
        let (d, r) = self.r.pode();
        ui.set_pode_desfazer(d);
        ui.set_pode_refazer(r);
        if !self.t_conta.running() {
            self.t_conta.start(TimerMode::SingleShot, Duration::from_millis(500), || Janela::com(|j| j.conta()));
        }
        self.pendente.set(false);
    }

    /// Com o papel mais largo que a janela, anda para o lado junto com o cursor.
    fn segue_cursor(&self, ui: &App, x: i32, y: i32, lx: f32) {
        let mut e = self.e.borrow_mut();
        if e.cursor == (x, y) || e.a.quebra != 1 || e.apertado {
            e.cursor = (x, y);
            return;
        }
        e.cursor = (x, y);
        let vw = ui.get_folha_w() - 12.;
        if ui.get_total_x() <= vw {
            return;
        }
        let na_tela = ui.get_img_x() + lx;
        let novo = if na_tela < 20. {
            e.rola_x + na_tela - 60.
        } else if na_tela > vw - 20. {
            e.rola_x + na_tela - vw + 60.
        } else {
            return;
        };
        e.rola_x = novo;
        Timer::single_shot(Duration::ZERO, || Janela::com(|j| j.arruma()));
    }

    fn mostra_nome(&self, ui: &App) {
        let e = self.e.borrow();
        let nome = e.caminho.as_deref().and_then(|p| p.file_name()).map_or("Documento".into(), |n| n.to_string_lossy().into_owned());
        let mudado = self.r.mudado();
        ui.set_titulo(format!("{}{nome} - WordPad", if mudado { "*" } else { "" }).into());
        ui.set_nome(nome.into());
        ui.set_formato(e.tipo.nome().into());
        ui.set_salvo(if mudado { "não salvo" } else if e.caminho.is_some() { "salvo" } else { "novo" }.into());
        ui.set_salvo_tipo(if mudado { "warn" } else { "ok" }.into());
        ui.set_unidade(md::unidade(e.a.unidade).2.into());
    }

    fn conta(&self) {
        let t = self.r.texto(false);
        let (p, l) = (t.split_whitespace().count(), t.chars().filter(|c| !c.is_control()).count());
        if let Some(ui) = self.ui.upgrade() {
            ui.set_contagem(format!("{p} {} · {l} {}", if p == 1 { "palavra" } else { "palavras" }, if l == 1 { "letra" } else { "letras" }).into());
        }
    }

    fn recuos(&self) -> Recuos {
        let p = self.r.par();
        let n = (p.Base.cTabCount.max(0) as usize).min(32);
        Recuos {
            primeira: p.Base.dxStartIndent,
            esq: p.Base.dxStartIndent + p.Base.dxOffset,
            dir: p.Base.dxRightIndent,
            tabs: p.Base.rgxTabs[..n].to_vec(),
        }
    }

    fn mostra_formato(&self, ui: &App) {
        let g = ui.global::<F>();
        let c = self.r.letra();
        let (m, f) = (c.Base.dwMask.0, c.Base.dwEffects.0);
        let tem = |b: u32| m & b != 0 && f & b != 0;
        let n = &c.Base.szFaceName;
        let nome = String::from_utf16_lossy(&n[..n.iter().position(|c| *c == 0).unwrap_or(n.len())]);
        g.set_fonte(if m & CFM_FACE.0 != 0 { nome.into() } else { "".into() });
        g.set_tamanho(if m & CFM_SIZE.0 != 0 { md::mostra(c.Base.yHeight as f64 / 20.).into() } else { "".into() });
        g.set_negrito(tem(CFM_BOLD.0));
        g.set_italico(tem(CFM_ITALIC.0));
        g.set_sublinhado(tem(CFM_UNDERLINE.0));
        g.set_riscado(tem(CFM_STRIKEOUT.0));
        g.set_sub(tem(CFE_SUBSCRIPT.0));
        g.set_sobre(tem(CFE_SUPERSCRIPT.0));
        g.set_cor(if tem(CFE_AUTOCOLOR.0) { ui.get_cursor_cor() } else { cor(de_cr(c.Base.crTextColor)) });
        g.set_realce(if m & CFM_BACKCOLOR.0 == 0 || tem(CFE_AUTOBACKCOLOR.0) { Color::from_argb_u8(0, 0, 0, 0) } else { cor(de_cr(c.crBackColor)) });
        let p = self.r.par();
        g.set_alinha(match p.Base.wAlignment {
            _ if p.Base.dwMask.0 & PFM_ALIGNMENT.0 == 0 => -1,
            PFA_CENTER => 1,
            PFA_RIGHT => 2,
            PFA_JUSTIFY => 3,
            _ => 0,
        });
        g.set_em_lista(p.Base.wNumbering.0 != 0);
        let (a, b) = self.r.sel();
        g.set_tem_sel(a != b);
        if self.e.borrow().regua.is_none() {
            self.mostra_recuos(ui, &self.recuos());
        }
    }
    fn mostra_recuos(&self, ui: &App, r: &Recuos) {
        let px = self.px();
        ui.set_r_primeira(r.primeira as f32 * px);
        ui.set_r_esq(r.esq as f32 * px);
        ui.set_r_dir(r.dir as f32 * px);
        let t: Vec<f32> = r.tabs.iter().map(|t| (t & 0xFF_FFFF) as f32 * px).collect();
        // Trocar o modelo no meio do arraste soltaria a marca da mão.
        let m = ui.get_r_tabs();
        if m.row_count() == t.len() && m.as_any().is::<VecModel<f32>>() {
            for (i, v) in t.into_iter().enumerate() {
                if m.row_data(i) != Some(v) {
                    m.set_row_data(i, v);
                }
            }
        } else {
            ui.set_r_tabs(modelo_de(t));
        }
    }

    fn cores_do_papel(&self, est: &fluent::tema::Estado) {
        let Some(ui) = self.ui.upgrade() else { return };
        let tema = self.e.borrow().a.papel_do_tema;
        let (papel, tinta) = if tema { (cor3(est.surf), cor3(est.ink)) } else { ([255; 3], [0; 3]) };
        ui.set_papel_cor(cor(papel));
        ui.set_cursor_cor(cor(tinta));
        self.r.cores(&Cores { papel, tinta, marca: fluent::tema::misturar(papel, cor3(est.accent), 0.45), na_marca: tinta });
    }

    // -------------------------------------------------------- ligações

    fn liga(self: &Rc<Self>, ui: &App) {
        macro_rules! l {
            ($alvo:expr, $on:ident, |$j:ident $(, $p:ident)*| $c:expr) => {{
                let w = Rc::downgrade(self);
                $alvo.$on(move |$($p),*| {
                    let Some($j) = w.upgrade() else { return Default::default() };
                    $c
                });
            }};
        }
        let g = ui.global::<F>();
        l!(g, on_cmd, |j, c| j.comando(&c));
        l!(g, on_poe_fonte, |j, f| {
            j.fonte(&f);
            j.foca();
        });
        l!(g, on_filtra, |j, t| j.filtra(&t));
        l!(g, on_poe_tamanho, |j, t| {
            match md::numero(&t).filter(|v| (1. ..=1638.).contains(v)) {
                Some(v) => {
                    let mut c = CHARFORMAT2W::default();
                    c.Base.dwMask = CFM_SIZE;
                    c.Base.yHeight = (v * 2.).round() as i32 * 10;
                    j.r.poe_letra(&mut c);
                }
                None => j.erro("Tamanho inválido", "Escreva um número de 1 a 1638."),
            }
            j.foca();
        });
        l!(g, on_poe_cor, |j, t| j.pinta_letra(&t, false));
        l!(g, on_poe_realce, |j, t| j.pinta_letra(&t, true));
        g.on_texto_da_cor(|c| format!("#{:02x}{:02x}{:02x}", c.red(), c.green(), c.blue()).into());
        l!(g, on_ajustes, |j| j.le_ajustes());
        l!(g, on_mudou_zoom, |j, v| j.zoom(v));
        l!(ui, on_abrir_recente, |j, p| j.pede_abrir(PathBuf::from(p.as_str())));
        l!(ui, on_tecla, |j, t, c, s, a| j.tecla(&t, c, s, a));
        l!(ui, on_digitou, |j, t| j.r.digita(&t));
        l!(ui, on_ponteiro, |j, t, b, x, y, s, c| j.ponteiro(t, b, x, y, s, c));
        l!(ui, on_roda, |j, x, y, c| j.roda(x, y, c));
        l!(ui, on_rolou, |j, p| {
            let e = j.escala();
            j.r.rola_para(j.r.rolagem().pos_x, (p * e) as i32);
        });
        l!(ui, on_rolou_x, |j, p| j.rola_lado(p));
        l!(ui, on_area, |j, _w, _h| j.arruma());
        l!(ui, on_foco, |j, f| j.r.foco(f));
        l!(ui, on_cabe_pagina, |j, w, h| {
            j.area_pagina.set((w, h));
            // Fora do cálculo do layout, que é de onde este aviso vem.
            Timer::single_shot(Duration::ZERO, || {
                Janela::com(|j| {
                    if let Some(ui) = j.ui.upgrade() {
                        j.mostra_pagina(&ui);
                    }
                })
            });
        });
        l!(ui, on_regua_arrasta, |j, q, x| j.arrasta_regua(q, x));
        l!(ui, on_regua_soltou, |j| j.solta_regua());
        l!(ui, on_regua_nova, |j, x| {
            let t = j.encaixa((x / j.px()) as i32);
            j.poe_tab(t);
        });
        l!(ui, on_regua_tira, |j, i| j.tira_tab(i));
        l!(ui, on_resposta, |j, n| {
            if let Some(ui) = j.ui.upgrade() {
                ui.set_dialogo("".into());
            }
            let f = j.e.borrow_mut().resposta.take();
            if let Some(f) = f {
                f(&j, n);
            }
        });
        l!(ui, on_d_ok, |j, d| j.confirma(&d));
        l!(ui, on_tab_por, |j, t| {
            let u = j.e.borrow().a.unidade;
            let Some(ui) = j.ui.upgrade() else { return };
            match md::para_twips(&t, u).filter(|v| *v > 0) {
                Some(v) => {
                    ui.set_d_erro("".into());
                    ui.set_d_tab("".into());
                    j.poe_tab(v);
                }
                None => ui.set_d_erro("Escreva uma posição maior que zero.".into()),
            }
            j.lista_tabs();
        });
        l!(ui, on_tab_tirar, |j, i| {
            j.tira_tab(i);
            j.lista_tabs();
        });
        l!(ui, on_figura_lado, |j, largura, t| {
            let Some(ui) = j.ui.upgrade() else { return };
            let e = j.e.borrow();
            let (Some(f), Some(v)) = (&e.figura, md::numero(&t)) else { return };
            if !ui.get_f_travar() {
                return;
            }
            let k = f.h as f64 / f.w.max(1) as f64;
            if largura { ui.set_f_altura(md::mostra(v * k).into()) } else { ui.set_f_largura(md::mostra(v / k).into()) }
        });
        let w = Rc::downgrade(self);
        ui.window().on_close_requested(move || {
            let Some(j) = w.upgrade() else { return slint::CloseRequestResponse::HideWindow };
            if !j.r.mudado() {
                return slint::CloseRequestResponse::HideWindow;
            }
            j.comando("sair");
            slint::CloseRequestResponse::KeepWindowShown
        });
        let w = Rc::downgrade(self);
        fluent::tema::ligar(move |e| {
            let Some(j) = w.upgrade() else { return false };
            j.cores_do_papel(e);
            true
        });

        g.set_cores(modelo_de(md::CORES.iter().map(|c| cor([(c >> 16) as u8, (c >> 8) as u8, *c as u8])).collect()));
        g.set_unidades(textos(md::UNIDADES.iter().map(|u| u.0.to_string()).collect()));
        ui.set_papeis(textos(md::PAPEIS.iter().map(|p| p.0.to_string()).chain(["Outro".into()]).collect()));
        self.filtra("");
        self.menus(ui);
        let a = self.e.borrow().a.clone();
        g.set_ver_regua(a.regua);
        g.set_ver_barra(a.barra);
        g.set_papel_do_tema(a.papel_do_tema);
        g.set_quebra(a.quebra);
        g.set_unidade_i(a.unidade as i32);
        self.cores_do_papel(&fluent::tema::atual());
    }

    fn escala(&self) -> f32 {
        self.ui.upgrade().map_or(1., |u| u.window().scale_factor())
    }
    fn foca(&self) {
        if let Some(ui) = self.ui.upgrade() {
            ui.invoke_focar();
        }
        self.pede_desenho();
    }

    fn menus(&self, ui: &App) {
        let ph = ui.global::<Ph>();
        let i = |id: &str, icone: SharedString, texto: &str, atalho: &str| Item { id: id.into(), icone, texto: texto.into(), atalho: atalho.into(), ativo: true, marcado: false, separar: false };
        let sep = |x: Item| Item { separar: true, ..x };
        ui.set_m_arquivo(modelo_de(vec![
            i("novo", ph.get_file_plus(), "Novo", "Ctrl+N"),
            i("abrir", ph.get_folder_open(), "Abrir", "Ctrl+O"),
            i("salvar", ph.get_floppy_disk(), "Salvar", "Ctrl+S"),
            i("salvar-como", ph.get_floppy_disk_back(), "Salvar como", "F12"),
            sep(i("visualizar", ph.get_eye(), "Visualizar impressão", "")),
            i("imprimir", ph.get_printer(), "Imprimir", "Ctrl+P"),
            i("imprimir-ja", ph.get_lightning(), "Impressão rápida", ""),
            i("papel", ph.get_file(), "Configurar página", ""),
            sep(i("tema", ph.get_palette(), "Tema", "")),
            i("sair", ph.get_sign_out(), "Sair", ""),
        ]));
        let g = ui.global::<F>();
        g.set_m_lista(modelo_de(vec![
            i("lista0", "".into(), "Sem lista", ""),
            i("lista1", "".into(), "•  Marcadores", ""),
            i("lista2", "".into(), "1.  Números", ""),
            i("lista3", "".into(), "a.  Letras", ""),
            i("lista4", "".into(), "A.  Letras maiúsculas", ""),
            i("lista5", "".into(), "i.  Romanos", ""),
            i("lista6", "".into(), "I.  Romanos maiúsculos", ""),
        ]));
        g.set_m_espaco(modelo_de(vec![
            i("linha20", "".into(), "1,0", "Ctrl+1"),
            i("linha23", "".into(), "1,15", ""),
            i("linha30", "".into(), "1,5", "Ctrl+5"),
            i("linha40", "".into(), "2,0", "Ctrl+2"),
            sep(i("depois", "".into(), "10 pt depois do parágrafo", "")),
            i("tabs", "".into(), "Tabulações…", ""),
        ]));
        self.recentes(ui);
    }
    fn recentes(&self, ui: &App) {
        let e = self.e.borrow();
        ui.set_recentes(modelo_de(
            e.a.recentes
                .iter()
                .map(|p| Item {
                    id: p.into(),
                    icone: ui.global::<Ph>().get_file_text(),
                    texto: Path::new(p).file_name().map_or(p.clone(), |n| n.to_string_lossy().into_owned()).into(),
                    atalho: "".into(),
                    ativo: true,
                    marcado: false,
                    separar: false,
                })
                .collect(),
        ));
    }
    fn lembra(&self, p: &Path) {
        {
            let mut e = self.e.borrow_mut();
            let s = p.to_string_lossy().into_owned();
            e.a.recentes.retain(|r| !r.eq_ignore_ascii_case(&s));
            e.a.recentes.insert(0, s);
            e.a.recentes.truncate(9);
        }
        self.guarda_ajustes();
        if let Some(ui) = self.ui.upgrade() {
            self.recentes(&ui);
        }
    }

    fn le_ajustes(&self) {
        let Some(ui) = self.ui.upgrade() else { return };
        let g = ui.global::<F>();
        {
            let mut e = self.e.borrow_mut();
            e.a.regua = g.get_ver_regua();
            e.a.barra = g.get_ver_barra();
            e.a.papel_do_tema = g.get_papel_do_tema();
            e.a.quebra = g.get_quebra().clamp(0, 2);
            e.a.unidade = g.get_unidade_i().clamp(0, 3) as usize;
        }
        self.cores_do_papel(&fluent::tema::atual());
        self.guarda_ajustes();
        self.arruma();
        self.foca();
    }

    fn filtra(&self, t: &str) {
        let Some(ui) = self.ui.upgrade() else { return };
        let t = t.trim().to_lowercase();
        let e = self.e.borrow();
        // Quem começa com o que foi escrito vem antes de quem só contém.
        let mut v: Vec<&String> = e.fontes.iter().filter(|f| f.to_lowercase().contains(&t)).collect();
        v.sort_by_key(|f| !f.to_lowercase().starts_with(&t));
        ui.global::<F>().set_fontes(textos(v.into_iter().cloned().collect()));
    }

    // -------------------------------------------------------- teclado e mouse

    /// `true` = a tecla já foi usada; `false` = é letra, e o campo escondido a entrega.
    fn tecla(self: &Rc<Self>, t: &str, ctrl: bool, shift: bool, alt: bool) -> bool {
        use slint::platform::Key;
        let Some(c) = t.chars().next() else { return true };
        let k = |k: Key| c == char::from(k);
        let mapa = [
            (Key::Backspace, 0x08u16),
            (Key::Delete, 0x2E),
            (Key::LeftArrow, 0x25),
            (Key::UpArrow, 0x26),
            (Key::RightArrow, 0x27),
            (Key::DownArrow, 0x28),
            (Key::Home, 0x24),
            (Key::End, 0x23),
            (Key::PageUp, 0x21),
            (Key::PageDown, 0x22),
        ];
        if k(Key::Insert) || k(Key::Delete) {
            match (k(Key::Insert), ctrl, shift) {
                (true, true, false) => return self.usa("copiar"),
                (true, false, true) => return self.usa("colar"),
                (false, false, true) => return self.usa("recortar"),
                (true, false, false) => {
                    self.r.tecla(0x2D, false, false);
                    return true;
                }
                _ => {}
            }
        }
        if alt && !ctrl {
            return k(Key::Backspace) && self.usa("desfazer");
        }
        if let Some((_, vk)) = mapa.iter().find(|(m, _)| k(*m)) {
            self.r.tecla(*vk, ctrl, shift);
            return true;
        }
        if k(Key::Return) {
            // Shift+Enter: outra linha no mesmo parágrafo.
            if shift { self.r.troca_sel("\u{b}") } else { self.r.digita("\n") }
            return true;
        }
        if k(Key::Tab) {
            if !ctrl {
                self.r.digita("\t");
            }
            return true;
        }
        if k(Key::F3) {
            return self.usa(if shift { "anterior" } else { "proximo" });
        }
        if k(Key::F12) {
            return self.usa("salvar-como");
        }
        if k(Key::Menu) || (k(Key::F10) && shift) {
            let (x, y, h) = self.r.cursor().unwrap_or_default();
            let e = self.escala();
            self.menu_solto(x as f32 / e, (y + h) as f32 / e);
            return true;
        }
        if ctrl && !alt {
            let cmd = match (c.to_ascii_lowercase(), shift) {
                ('n', false) => "novo",
                ('o', false) => "abrir",
                ('s', false) => "salvar",
                ('s', true) => "salvar-como",
                ('p', false) => "imprimir",
                ('z', false) => "desfazer",
                ('y', false) | ('z', true) => "refazer",
                ('x', false) => "recortar",
                ('c', false) => "copiar",
                ('v', false) => "colar",
                ('v', true) => "colar-texto",
                ('a', false) => "tudo",
                ('b', _) => "negrito",
                ('i', _) => "italico",
                ('u', _) => "sublinhado",
                ('l', false) => "esquerda",
                ('e', false) => "centro",
                ('r', false) => "direita",
                ('j', false) => "justo",
                ('l', true) => "lista",
                ('f', false) => "localizar",
                ('h', false) => "substituir",
                ('0', _) => "zoom0",
                ('1', false) => "linha20",
                ('2', false) => "linha40",
                ('5', false) => "linha30",
                ('=', false) => "sub",
                ('=', true) | ('+', _) => "sobre",
                ('>', _) | ('.', true) => "maior",
                ('<', _) | (',', true) => "menor",
                (' ', _) => "limpar",
                _ => return true,
            };
            return self.usa(cmd);
        }
        // Teclas sem letra (Esc, F1...) não viram texto.
        c.is_control() || ('\u{F700}'..='\u{F8FF}').contains(&c)
    }
    fn usa(self: &Rc<Self>, c: &str) -> bool {
        self.comando(c);
        true
    }

    fn ponteiro(self: &Rc<Self>, tipo: i32, botao: i32, x: f32, y: f32, shift: bool, ctrl: bool) {
        let e = self.escala();
        let (x, y) = ((x * e) as i32, (y * e) as i32);
        const DESCE: u32 = 0x201;
        const SOBE: u32 = 0x202;
        const ANDA: u32 = 0x200;
        const DUPLO: u32 = 0x203;
        match (tipo, botao) {
            (0, 0) => {
                if ctrl {
                    let pos = self.r.letra_em(x, y);
                    if let Some(u) = self.link_em(pos) {
                        self.e.borrow_mut().link = Some(u);
                        return self.comando("abrir-link");
                    }
                }
                self.e.borrow_mut().apertado = true;
                self.r.mouse(DESCE, x, y, true, ctrl, shift);
            }
            (1, 0) => {
                if std::mem::take(&mut self.e.borrow_mut().apertado) {
                    self.r.mouse(SOBE, x, y, false, ctrl, shift);
                }
            }
            (2, _) => {
                if self.e.borrow().apertado {
                    self.r.mouse(ANDA, x, y, true, false, false);
                }
            }
            (3, _) => {
                self.r.mouse(DUPLO, x, y, true, false, false);
                self.r.mouse(SOBE, x, y, false, false, false);
                self.e.borrow_mut().apertado = false;
            }
            (4, _) => {
                self.r.passa_mouse(x, y);
                if let Some(ui) = self.ui.upgrade() {
                    ui.set_no_texto(self.r.mouse_no_texto());
                }
            }
            (0, 1) => {
                let p = self.r.letra_em(x, y);
                let (a, b) = self.r.sel();
                if a == b || p < a || p > b {
                    self.r.marca(p, p);
                }
            }
            (1, 1) => self.menu_solto(x as f32 / e, y as f32 / e),
            _ => {}
        }
    }

    fn menu_solto(&self, x: f32, y: f32) {
        let Some(ui) = self.ui.upgrade() else { return };
        let ph = ui.global::<Ph>();
        let (a, b) = self.r.sel();
        let link = self.link_em(a);
        let figura = self.figura_marcada().is_some();
        let i = |id: &str, icone: SharedString, texto: &str, atalho: &str, ativo: bool| Item { id: id.into(), icone, texto: texto.into(), atalho: atalho.into(), ativo, marcado: false, separar: false };
        let mut v = vec![
            i("recortar", ph.get_scissors(), "Recortar", "Ctrl+X", a != b),
            i("copiar", ph.get_copy(), "Copiar", "Ctrl+C", a != b),
            i("colar", ph.get_clipboard_text(), "Colar", "Ctrl+V", true),
            i("colar-texto", ph.get_clipboard(), "Colar só o texto", "Ctrl+Shift+V", true),
            Item { separar: true, ..i("paragrafo", ph.get_paragraph(), "Parágrafo…", "", true) },
            i("tabs", ph.get_ruler(), "Tabulações…", "", true),
        ];
        if figura {
            v.push(i("tamanho-figura", ph.get_resize(), "Tamanho da figura…", "", true));
        }
        if link.is_some() {
            v.push(i("abrir-link", ph.get_arrow_square_out(), "Abrir link…", "", true));
        }
        self.e.borrow_mut().link = link;
        ui.set_m_contexto(modelo_de(v));
        ui.invoke_contexto(ui.get_img_x() + x, ui.get_img_y() + y);
    }

    /// Lê um pedaço do documento sem mexer na seleção nem na rolagem.
    fn pedaco(&self, a: i32, b: i32) -> Option<Doc> {
        let s = self.r.sel();
        self.r.marca(a, b);
        let t = self.r.rtf(true);
        self.r.marca(s.0, s.1);
        Some(rtf::ler(&t.ok()?).ok()?.0)
    }
    fn link_em(&self, pos: i32) -> Option<String> {
        let mut l = None;
        self.pedaco(pos, pos + 1)?.cada_par(&mut |p| {
            for i in &p.itens {
                if let Peca::Texto(t, _) = i {
                    l = l.take().or(t.link.as_ref().map(|u| u.to_string()));
                }
            }
        });
        l
    }
    fn figura_marcada(&self) -> Option<Imagem> {
        let (a, b) = self.r.sel();
        if b - a != 1 {
            return None;
        }
        let mut f = None;
        self.pedaco(a, b)?.cada_par(&mut |p| {
            for i in &p.itens {
                if let Peca::Imagem(i) = i {
                    f = Some(i.clone());
                }
            }
        });
        f
    }

    fn roda(&self, x: f32, y: f32, ctrl: bool) {
        if ctrl {
            let z = self.e.borrow().zoom;
            return self.zoom(if y > 0. { z * 1.1 } else { z / 1.1 });
        }
        let e = self.escala();
        let q = self.r.rolagem();
        if x != 0. {
            self.rola_lado(self.ui.upgrade().map_or(0., |u| u.get_pos_x()) - x);
        }
        if y != 0. {
            self.r.rola_para(q.pos_x, q.pos - (y * e) as i32);
        }
    }
    fn rola_lado(&self, p: f32) {
        if self.e.borrow().a.quebra == 0 {
            self.r.rola_para((p * self.escala()) as i32, self.r.rolagem().pos);
        } else {
            self.e.borrow_mut().rola_x = p;
            self.arruma();
        }
    }
    fn zoom(&self, v: f32) {
        let v = v.clamp(10., 500.).round();
        self.e.borrow_mut().zoom = v;
        if let Some(ui) = self.ui.upgrade() {
            ui.global::<F>().set_zoom(v);
        }
        self.arruma();
    }

    // -------------------------------------------------------- régua e tabulações

    fn encaixa(&self, t: i32) -> i32 {
        // Um quarto de centímetro, ou um oitavo de polegada.
        let p = if self.e.borrow().a.unidade == 0 { 141.73 } else { 180. };
        ((t as f64 / p).round() * p).round() as i32
    }
    fn arrasta_regua(&self, q: i32, x: f32) {
        let Some(ui) = self.ui.upgrade() else { return };
        let util = (ui.get_util() / self.px()) as i32;
        let t = self.encaixa((x / self.px()) as i32);
        let mut r = self.e.borrow().regua.clone().unwrap_or_else(|| self.recuos());
        match q {
            0 => r.primeira = t.clamp(0, util - r.dir - 200),
            1 => r.esq = t.clamp(0, util - r.dir - 200),
            2 => r.dir = t.clamp(0, util - r.esq.max(r.primeira) - 200),
            _ => {
                if let Some(v) = r.tabs.get_mut((q - 100) as usize) {
                    *v = (*v & !0xFF_FFFF) | t.clamp(1, util.max(1)) as u32;
                }
            }
        }
        self.mostra_recuos(&ui, &r);
        self.e.borrow_mut().regua = Some(r);
    }
    fn solta_regua(&self) {
        let Some(r) = self.e.borrow_mut().regua.take() else { return };
        self.poe_recuos(&r, true);
        self.foca();
    }
    fn poe_recuos(&self, r: &Recuos, tabs: bool) {
        let mut p = PARAFORMAT2::default();
        p.Base.dwMask = PFM_STARTINDENT | PFM_OFFSET | PFM_RIGHTINDENT;
        p.Base.dxStartIndent = r.primeira;
        p.Base.dxOffset = r.esq - r.primeira;
        p.Base.dxRightIndent = r.dir;
        if tabs {
            p.Base.dwMask |= PFM_TABSTOPS;
            let mut t = r.tabs.clone();
            t.sort_by_key(|t| t & 0xFF_FFFF);
            t.dedup_by_key(|t| *t & 0xFF_FFFF);
            t.truncate(32);
            p.Base.cTabCount = t.len() as i16;
            p.Base.rgxTabs[..t.len()].copy_from_slice(&t);
        }
        self.r.poe_par(&mut p);
    }
    fn poe_tab(&self, t: i32) {
        let mut r = self.recuos();
        if r.tabs.len() >= 32 {
            return self.erro("Já são 32 tabulações", "É o máximo por parágrafo.");
        }
        if t > 0 {
            r.tabs.push(t as u32);
            self.poe_recuos(&r, true);
        }
        self.pede_desenho();
    }
    /// `-1` tira todas.
    fn tira_tab(&self, i: i32) {
        self.e.borrow_mut().regua = None;
        let mut r = self.recuos();
        if i < 0 {
            r.tabs.clear();
        } else if (i as usize) < r.tabs.len() {
            r.tabs.remove(i as usize);
        }
        self.poe_recuos(&r, true);
        self.pede_desenho();
    }
    fn lista_tabs(&self) {
        let u = self.e.borrow().a.unidade;
        if let Some(ui) = self.ui.upgrade() {
            ui.set_d_tabs(textos(self.recuos().tabs.iter().map(|t| format!("{} {}", md::de_twips((t & 0xFF_FFFF) as i32, u), md::unidade(u).2)).collect()));
        }
    }

    // -------------------------------------------------------- comandos

    fn fonte(&self, f: &str) {
        let f = f.trim();
        if f.is_empty() {
            return;
        }
        let mut c = CHARFORMAT2W::default();
        c.Base.dwMask = CFM_FACE | CFM_CHARSET;
        c.Base.bCharSet = windows::Win32::Graphics::Gdi::DEFAULT_CHARSET;
        for (d, s) in c.Base.szFaceName[..31].iter_mut().zip(f.encode_utf16()) {
            *d = s;
        }
        self.r.poe_letra(&mut c);
    }
    fn pinta_letra(&self, t: &str, realce: bool) {
        let (mascara, auto) = if realce { (CFM_BACKCOLOR, CFE_AUTOBACKCOLOR) } else { (CFM_COLOR, CFE_AUTOCOLOR) };
        let mut c = CHARFORMAT2W::default();
        c.Base.dwMask = mascara;
        if t.is_empty() {
            c.Base.dwEffects = auto;
        } else {
            let Some(v) = crate::xml::cor(t.trim()) else {
                self.erro("Cor inválida", "Escreva no formato #1e66f5.");
                return self.foca();
            };
            let v = crate::rico::cr(v);
            if realce { c.crBackColor = v } else { c.Base.crTextColor = v }
        }
        self.r.poe_letra(&mut c);
        self.foca();
    }
    fn alterna(&self, bit: u32, mascara: u32) {
        let c = self.r.letra();
        let ligado = c.Base.dwMask.0 & bit != 0 && c.Base.dwEffects.0 & bit != 0;
        self.r.efeito(mascara, if ligado { 0 } else { bit });
    }
    fn alinha(&self, a: PARAFORMAT_ALIGNMENT) {
        let mut p = PARAFORMAT2::default();
        p.Base.dwMask = PFM_ALIGNMENT;
        p.Base.wAlignment = a;
        self.r.poe_par(&mut p);
    }
    fn lista(&self, tipo: u16) {
        let mut p = PARAFORMAT2::default();
        p.Base.dwMask = PFM_NUMBERING | PFM_OFFSET | PFM_NUMBERINGSTART | PFM_NUMBERINGSTYLE | PFM_NUMBERINGTAB;
        p.Base.wNumbering = PARAFORMAT_NUMBERING(tipo);
        p.wNumberingStart = 1;
        p.wNumberingStyle = PFNS_PERIOD;
        p.wNumberingTab = 360;
        p.Base.dxOffset = if tipo == 0 { 0 } else { 360 };
        self.r.poe_par(&mut p);
    }
    fn recua(&self, quanto: i32) {
        let r = self.recuos();
        let q = quanto.max(-r.primeira.min(r.esq));
        self.poe_recuos(&Recuos { primeira: r.primeira + q, esq: r.esq + q, ..r }, false);
    }

    pub fn comando(self: &Rc<Self>, c: &str) {
        let Some(ui) = self.ui.upgrade() else { return };
        match c {
            "novo" => self.depois_de_salvar(|j| j.novo()),
            "abrir" => self.depois_de_salvar(|j| {
                if let Some(p) = j.ui.upgrade().and_then(|u| sistema::escolhe_abrir(u.window())) {
                    j.abre(p);
                }
            }),
            "salvar" => return self.salva(false, None),
            "salvar-como" => return self.salva(true, None),
            "sair" => {
                return self.depois_de_salvar(|j| {
                    j.r.poe_mudado(false);
                    if let Some(ui) = j.ui.upgrade() {
                        let _ = ui.hide();
                    }
                });
            }
            "desfazer" => self.r.desfaz(),
            "refazer" => self.r.refaz(),
            "recortar" | "copiar" => {
                let (a, b) = self.r.sel();
                if a != b {
                    let r = self.r.rtf(true).and_then(|t| sistema::copia(ui.window(), &t, &self.r.texto(true)));
                    match r {
                        Ok(()) if c == "recortar" => self.r.troca_sel(""),
                        Ok(()) => {}
                        Err(e) => self.erro("Não deu para copiar", &e),
                    }
                }
            }
            "colar" | "colar-texto" => self.cola(&ui, c == "colar-texto"),
            "tudo" => self.r.marca(0, -1),
            "negrito" => self.alterna(CFE_BOLD.0, CFM_BOLD.0),
            "italico" => self.alterna(CFE_ITALIC.0, CFM_ITALIC.0),
            "sublinhado" => self.alterna(CFE_UNDERLINE.0, CFM_UNDERLINE.0),
            "riscado" => self.alterna(CFE_STRIKEOUT.0, CFM_STRIKEOUT.0),
            "sub" => self.alterna(CFE_SUBSCRIPT.0, CFM_SUBSCRIPT.0),
            "sobre" => self.alterna(CFE_SUPERSCRIPT.0, CFM_SUBSCRIPT.0),
            "maior" => self.r.cresce(1),
            "menor" => self.r.cresce(-1),
            "limpar" => {
                self.fonte("Calibri");
                let mut c = CHARFORMAT2W::default();
                c.Base.dwMask = CFM_SIZE | CFM_BOLD | CFM_ITALIC | CFM_UNDERLINE | CFM_STRIKEOUT | CFM_SUBSCRIPT | CFM_COLOR | CFM_BACKCOLOR;
                c.Base.dwEffects = CFE_AUTOCOLOR | CFE_AUTOBACKCOLOR;
                c.Base.yHeight = 220;
                self.r.poe_letra(&mut c);
            }
            "esquerda" => self.alinha(PFA_LEFT),
            "centro" => self.alinha(PFA_CENTER),
            "direita" => self.alinha(PFA_RIGHT),
            "justo" => self.alinha(PFA_JUSTIFY),
            "recuo+" => self.recua(720),
            "recuo-" => self.recua(-720),
            "lista" => self.lista(if self.r.par().Base.wNumbering.0 == 0 { 1 } else { 0 }),
            c if c.starts_with("lista") => self.lista(c[5..].parse().unwrap_or(0)),
            c if c.starts_with("linha") => {
                let mut p = PARAFORMAT2::default();
                p.Base.dwMask = PFM_LINESPACING;
                p.bLineSpacingRule = 5;
                p.dyLineSpacing = c[5..].parse().unwrap_or(20);
                self.r.poe_par(&mut p);
            }
            "depois" => {
                let mut p = PARAFORMAT2::default();
                p.Base.dwMask = PFM_SPACEAFTER;
                p.dySpaceAfter = if self.r.par().dySpaceAfter > 0 { 0 } else { 200 };
                self.r.poe_par(&mut p);
            }
            "paragrafo" => return self.abre_paragrafo(&ui),
            "tabs" => {
                self.lista_tabs();
                ui.set_d_erro("".into());
                ui.set_d_tab("".into());
                ui.set_dialogo("tabs".into());
                return;
            }
            "figura" => {
                if let Some(p) = sistema::escolhe_imagem(ui.window()) {
                    let r = std::fs::metadata(&p).ok().filter(|m| m.len() < 100 << 20).and_then(|_| std::fs::read(&p).ok());
                    match r {
                        Some(b) => self.poe_figura(&b),
                        None => self.erro("A figura não abriu", "O arquivo sumiu, está protegido ou passa de 100 MB."),
                    }
                }
            }
            "tamanho-figura" => {
                let Some(f) = self.figura_marcada() else { return };
                let u = self.e.borrow().a.unidade;
                ui.set_f_largura(md::de_twips(f.w, u).into());
                ui.set_f_altura(md::de_twips(f.h, u).into());
                ui.set_d_erro("".into());
                self.e.borrow_mut().figura = Some(f);
                ui.set_dialogo("figura".into());
                return;
            }
            "data" => {
                ui.set_datas(textos(md::datas(chrono::Local::now().naive_local())));
                ui.set_dialogo("data".into());
                return;
            }
            "localizar" | "substituir" => {
                let t = self.r.texto(true);
                if !t.is_empty() && t.len() < 100 && !t.contains(['\r', '\n']) {
                    ui.set_busca(t.into());
                }
                ui.set_recado_busca("".into());
                ui.set_trocar(c == "substituir");
                ui.set_buscando(true);
                ui.invoke_focar_busca();
                return;
            }
            "fecha-busca" => ui.set_buscando(false),
            "proximo" | "anterior" => {
                if ui.get_busca().is_empty() {
                    return self.comando("localizar");
                }
                self.acha(&ui, c == "anterior");
                return;
            }
            "substitui" => {
                let (a, b) = self.r.sel();
                // Só troca o que já está marcado como achado.
                if self.r.acha(&ui.get_busca(), a, b, ui.get_caso(), ui.get_inteira()) == Some((a, b)) {
                    self.r.troca_sel(&ui.get_troca());
                }
                self.acha(&ui, false);
                return;
            }
            "substitui-tudo" => return self.troca_tudo(&ui),
            "zoom0" => self.zoom(100.),
            "zoom+" | "zoom-" => {
                let z = self.e.borrow().zoom;
                self.zoom(if c == "zoom+" { ((z / 10.).floor() + 1.) * 10. } else { ((z / 10.).ceil() - 1.) * 10. });
            }
            "tema" => {
                ui.set_tela("tema".into());
                return;
            }
            "papel" => return self.abre_papel(&ui),
            "visualizar" => return self.visualiza(&ui),
            "pagina-antes" | "pagina-depois" => {
                if let Some((_, v, n)) = &mut self.e.borrow_mut().paginas {
                    *n = if c == "pagina-depois" { (*n + 1).min(v.len() - 1) } else { n.saturating_sub(1) };
                }
                return self.mostra_pagina(&ui);
            }
            "imprimir" | "imprimir-ja" => {
                let r = self.paginador().and_then(|p| {
                    let e = self.e.borrow().papel;
                    sistema::imprime(ui.window(), &p, &e, &ui.get_nome(), c == "imprimir-ja")
                });
                match r {
                    Ok(true) => self.aviso("Enviado para a impressora", "", false),
                    Ok(false) => {}
                    Err(e) => self.erro("Não deu para imprimir", &e),
                }
                if ui.get_tela() == "paginas" {
                    return;
                }
            }
            "abrir-link" => {
                let Some(u) = self.e.borrow_mut().link.take() else { return };
                return self.pergunta("Abrir este link?", &u.clone(), "Abrir", "", false, move |j, r| {
                    if r == 1 {
                        if let Err(e) = sistema::abre_link(&u) {
                            j.erro("O link não abriu", &e);
                        }
                    }
                });
            }
            _ => {}
        }
        if ui.get_dialogo().is_empty() && ui.get_tela().is_empty() {
            self.foca();
        }
        self.pede_desenho();
    }

    fn cola(&self, ui: &App, so_texto: bool) {
        use sistema::Colado::*;
        match sistema::cola(ui.window(), so_texto) {
            Some(Rtf(b)) => {
                if let Err(e) = self.r.poe_rtf(&rtf::sem_objetos(&b), true) {
                    self.erro("Não deu para colar", &e);
                }
            }
            Some(Texto(t)) => self.r.troca_sel(&t),
            Some(Imagem(b)) => self.poe_figura(&b),
            None => self.aviso("Nada para colar", "", false),
        }
    }

    fn poe_figura(&self, b: &[u8]) {
        let Some(((b, jpeg), (w, h))) = modelo::normaliza_imagem(b).and_then(|n| modelo::medida_imagem(&n.0).map(|m| (n, m))) else {
            return self.erro("A figura não abriu", "Use PNG, JPEG, BMP ou GIF.");
        };
        // 96 pontos por polegada, sem passar da largura do texto.
        let k = (self.e.borrow().papel.util() as f64 / (w as f64 * 15.)).min(1.);
        let lado = |p: u32| ((p as f64 * 15. * k).round() as i32).max(15);
        self.insere(&modelo::Imagem { b, jpeg, w: lado(w), h: lado(h) });
    }
    fn insere(&self, i: &modelo::Imagem) {
        let mut s = String::from("{\\rtf1\\ansi ");
        rtf::imagem(i, &mut s);
        s.push('}');
        if let Err(e) = self.r.poe_rtf(s.as_bytes(), true) {
            self.erro("A figura não entrou", &e);
        }
    }

    // -------------------------------------------------------- localizar

    fn acha(&self, ui: &App, para_tras: bool) {
        let (t, caso, pal) = (ui.get_busca(), ui.get_caso(), ui.get_inteira());
        let (a, b) = self.r.sel();
        let r = if para_tras {
            self.r.acha(&t, a, 0, caso, pal).map(|r| (r, false)).or_else(|| self.r.acha(&t, self.r.tam(), 0, caso, pal).map(|r| (r, true)))
        } else {
            self.r.acha(&t, b, -1, caso, pal).map(|r| (r, false)).or_else(|| self.r.acha(&t, 0, -1, caso, pal).map(|r| (r, true)))
        };
        match r {
            Some(((x, y), volta)) => {
                self.r.seleciona(x, y);
                ui.set_recado_busca(if volta { if para_tras { "Voltou ao fim" } else { "Voltou ao começo" } } else { "" }.into());
            }
            None => ui.set_recado_busca("Nada encontrado".into()),
        }
        self.pede_desenho();
    }

    fn troca_tudo(&self, ui: &App) {
        let (t, novo, caso, pal) = (ui.get_busca(), ui.get_troca(), ui.get_caso(), ui.get_inteira());
        let mut v = vec![];
        let mut de = 0;
        while let Some((a, b)) = self.r.acha(&t, de, -1, caso, pal) {
            v.push((a, b));
            de = b;
        }
        // De trás para a frente: as posições de antes continuam valendo.
        self.r.num_passo(|| {
            for (a, b) in v.iter().rev() {
                self.r.marca(*a, *b);
                self.r.troca_sel(&novo);
            }
        });
        ui.set_recado_busca(match v.len() {
            0 => "Nada encontrado".into(),
            1 => "1 troca".into(),
            n => format!("{n} trocas").into(),
        });
        self.pede_desenho();
    }

    // -------------------------------------------------------- diálogos

    fn abre_paragrafo(&self, ui: &App) {
        let u = self.e.borrow().a.unidade;
        let r = self.recuos();
        let p = self.r.par();
        let pt = |v: i32| md::mostra(v as f64 / 20.).into();
        ui.set_d_esq(md::de_twips(r.esq, u).into());
        ui.set_d_dir(md::de_twips(r.dir, u).into());
        ui.set_d_primeira(md::de_twips(r.primeira - r.esq, u).into());
        ui.set_d_antes(pt(p.dySpaceBefore));
        ui.set_d_depois(pt(p.dySpaceAfter));
        ui.set_d_linha(match p.bLineSpacingRule {
            1 => "1,5".into(),
            2 => "2".into(),
            3 | 4 => format!("{} pt", md::mostra(p.dyLineSpacing as f64 / 20.)).into(),
            5 => md::mostra(p.dyLineSpacing as f64 / 20.).into(),
            _ => "1".into(),
        });
        ui.set_d_alinha(ui.global::<F>().get_alinha().max(0));
        ui.set_d_erro("".into());
        ui.set_dialogo("paragrafo".into());
    }

    fn abre_papel(&self, ui: &App) {
        let e = self.e.borrow();
        let p = e.papel;
        let (a, b) = (p.w.min(p.h), p.w.max(p.h));
        let i = md::PAPEIS.iter().position(|(_, w, h)| (w - a).abs() < 30 && (h - b).abs() < 30).unwrap_or(md::PAPEIS.len());
        ui.set_g_papel(i as i32);
        ui.set_g_orienta((p.w > p.h) as i32);
        let u = e.a.unidade;
        ui.set_g_esq(md::de_twips(p.esq, u).into());
        ui.set_g_dir(md::de_twips(p.dir, u).into());
        ui.set_g_cima(md::de_twips(p.cima, u).into());
        ui.set_g_baixo(md::de_twips(p.baixo, u).into());
        ui.set_g_numerar(e.a.numerar);
        ui.set_d_erro("".into());
        ui.set_dialogo("papel".into());
    }

    fn confirma(self: &Rc<Self>, d: &str) {
        let Some(ui) = self.ui.upgrade() else { return };
        let u = self.e.borrow().a.unidade;
        let r = match d {
            "paragrafo" => self.confirma_paragrafo(&ui, u),
            "data" => {
                let v = ui.get_datas();
                if let Some(t) = v.row_data(ui.get_data_i().max(0) as usize) {
                    self.r.troca_sel(&t);
                }
                Ok(())
            }
            "figura" => {
                let f = self.e.borrow().figura.clone();
                let lado = |t: SharedString| md::para_twips(&t, u).filter(|v| (15..=31_680).contains(v)).ok_or("Escreva medidas entre 0,03 e 55 cm.");
                (|| {
                    let (w, h) = (lado(ui.get_f_largura())?, lado(ui.get_f_altura())?);
                    if let Some(f) = f {
                        self.insere(&Imagem { w, h, ..f });
                    }
                    Ok(())
                })()
            }
            "papel" => self.confirma_papel(&ui, u),
            _ => Ok(()),
        };
        match r {
            Ok(()) => {
                ui.set_dialogo("".into());
                self.pede_desenho();
                if d == "papel" && ui.get_tela() == "paginas" {
                    self.visualiza(&ui);
                }
            }
            Err(e) => ui.set_d_erro(e.into()),
        }
    }

    fn confirma_paragrafo(&self, ui: &App, u: usize) -> Result<(), &'static str> {
        const RUIM: &str = "Confira os números: recuos de 0 a 55 cm e espaços de 0 a 1500 pt.";
        let tw = |t: SharedString| md::para_twips(&t, u).filter(|v| v.abs() <= 31_680).ok_or(RUIM);
        let pt = |t: SharedString| md::para_twips(&t, 2).filter(|v| (0..=30_000).contains(v)).ok_or(RUIM);
        let (esq, dir, pri) = (tw(ui.get_d_esq())?, tw(ui.get_d_dir())?, tw(ui.get_d_primeira())?);
        if esq < 0 || dir < 0 || esq + pri < 0 {
            return Err("O recuo não pode sair da margem.");
        }
        let mut p = PARAFORMAT2::default();
        p.Base.dwMask = PFM_STARTINDENT | PFM_OFFSET | PFM_RIGHTINDENT | PFM_SPACEBEFORE | PFM_SPACEAFTER | PFM_LINESPACING | PFM_ALIGNMENT;
        p.Base.dxStartIndent = esq + pri;
        p.Base.dxOffset = -pri;
        p.Base.dxRightIndent = dir;
        p.dySpaceBefore = pt(ui.get_d_antes())?;
        p.dySpaceAfter = pt(ui.get_d_depois())?;
        let l = ui.get_d_linha();
        let l = l.trim().to_lowercase();
        if let Some(v) = l.strip_suffix("pt") {
            p.bLineSpacingRule = 4;
            p.dyLineSpacing = md::para_twips(v, 2).filter(|v| (20..=30_000).contains(v)).ok_or("Entre linhas: escreva 1,15 ou 14 pt.")?;
        } else {
            p.bLineSpacingRule = 5;
            p.dyLineSpacing = md::numero(&l).filter(|v| (0.25..=20.).contains(v)).map(|v| (v * 20.).round() as i32).ok_or("Entre linhas: escreva 1,15 ou 14 pt.")?;
        }
        p.Base.wAlignment = [PFA_LEFT, PFA_CENTER, PFA_RIGHT, PFA_JUSTIFY][ui.get_d_alinha().clamp(0, 3) as usize];
        self.r.poe_par(&mut p);
        Ok(())
    }

    fn confirma_papel(&self, ui: &App, u: usize) -> Result<(), &'static str> {
        const RUIM: &str = "As margens não deixam espaço para o texto.";
        let atual = self.e.borrow().papel;
        let (a, b) = md::PAPEIS.get(ui.get_g_papel().max(0) as usize).map_or((atual.w.min(atual.h), atual.w.max(atual.h)), |p| (p.1, p.2));
        let (w, h) = if ui.get_g_orienta() == 1 { (b, a) } else { (a, b) };
        let m = |t: SharedString| md::para_twips(&t, u).ok_or("Escreva as margens em números.");
        let p = Papel { w, h, esq: m(ui.get_g_esq())?, dir: m(ui.get_g_dir())?, cima: m(ui.get_g_cima())?, baixo: m(ui.get_g_baixo())? };
        if p.conferido() != p {
            return Err(RUIM);
        }
        {
            let mut e = self.e.borrow_mut();
            e.a.numerar = ui.get_g_numerar();
            e.papel = p;
        }
        if p != atual {
            self.r.poe_mudado(true);
        }
        self.guarda_ajustes();
        self.arruma();
        Ok(())
    }

    // -------------------------------------------------------- páginas

    fn paginador(&self) -> Result<Paginador, String> {
        let e = self.e.borrow();
        Paginador::novo(&self.r.rtf(false)?, e.papel, e.a.numerar)
    }
    fn visualiza(&self, ui: &App) {
        match self.paginador() {
            Ok(p) => {
                let v = p.paginas(None);
                self.e.borrow_mut().paginas = Some((p, v, 0));
                ui.set_tela("paginas".into());
                self.mostra_pagina(ui);
            }
            Err(e) => self.erro("Não deu para montar as páginas", &e),
        }
    }
    fn mostra_pagina(&self, ui: &App) {
        let e = self.e.borrow();
        let Some((p, v, n)) = &e.paginas else { return };
        ui.set_paginas(v.len() as i32);
        ui.set_pagina_n(*n as i32 + 1);
        match p.imagem(n + 1, v[*n]) {
            Ok(b) => {
                let esc = ui.window().scale_factor();
                let (w, h) = self.area_pagina.get();
                ui.set_pagina(Image::from_rgb8(crate::rico::reduz(b, (w * esc) as u32, (h * esc) as u32)));
            }
            Err(m) => self.erro("A página não apareceu", &m),
        }
    }

    // -------------------------------------------------------- arquivos

    fn novo(&self) {
        {
            let mut e = self.e.borrow_mut();
            (e.caminho, e.tipo, e.papel, e.perdas, e.aceitou, e.mexido) = (None, Tipo::Rtf, Papel::default(), Perdas::new(), false, None);
        }
        if let Err(e) = self.r.limpa() {
            self.erro("O documento novo não abriu", &e);
        }
        self.arruma();
        self.foca();
    }

    /// Pergunta se quer salvar o que mudou; segue com `f` se não for cancelado.
    fn depois_de_salvar(self: &Rc<Self>, f: impl FnOnce(&Rc<Janela>) + 'static) {
        if self.ui.upgrade().is_some_and(|u| u.get_ocupado()) {
            return;
        }
        if !self.r.mudado() {
            return f(self);
        }
        let nome = self.ui.upgrade().map(|u| u.get_nome()).unwrap_or_default();
        self.pergunta("Salvar as mudanças?", &format!("{nome} tem mudanças que ainda não foram salvas."), "Salvar", "Não salvar", false, move |j, r| match r {
            1 => j.salva(false, Some(Box::new(f))),
            2 => f(j),
            _ => {}
        });
    }

    pub fn pede_abrir(self: &Rc<Self>, p: PathBuf) {
        self.depois_de_salvar(move |j| j.abre(p));
    }

    pub fn abre(&self, p: PathBuf) {
        let Some(ui) = self.ui.upgrade() else { return };
        ui.set_ocupado(true);
        std::thread::spawn(move || {
            let r = arq::abre(&p);
            let _ = slint::invoke_from_event_loop(move || Janela::com(|j| j.abriu(p, r)));
        });
    }
    fn abriu(&self, p: PathBuf, r: Result<arq::Aberto, String>) {
        let Some(ui) = self.ui.upgrade() else { return };
        ui.set_ocupado(false);
        let a = match r {
            Ok(a) => a,
            Err(e) => {
                let s = p.to_string_lossy();
                if !p.exists() {
                    self.e.borrow_mut().a.recentes.retain(|r| *r != s);
                    self.guarda_ajustes();
                    self.recentes(&ui);
                }
                return self.erro("O arquivo não abriu", &e);
            }
        };
        let posto = self.r.limpa().and_then(|_| match &a.conteudo {
            Conteudo::Rtf(b) => self.r.poe_rtf(b, false),
            Conteudo::Texto(t) => self.r.poe_texto(t),
        });
        if let Err(e) = posto {
            self.novo();
            return self.erro("O arquivo não abriu", &e);
        }
        let mut perdas = a.perdas;
        if arq::so_letras(&self.r.texto(false)) != a.essencia {
            perdas.insert("partes do texto que o editor não mostrou");
        }
        let muitas = !perdas.is_empty();
        let lista = perdas.iter().copied().collect::<Vec<_>>().join(", ");
        {
            let mut e = self.e.borrow_mut();
            (e.caminho, e.tipo, e.papel, e.perdas, e.aceitou, e.mexido) = (Some(p.clone()), a.tipo, a.papel, perdas, false, a.mexido);
        }
        self.r.zera_historico();
        self.r.seleciona(0, 0);
        self.lembra(&p);
        self.arruma();
        self.foca();
        if muitas {
            self.aviso("Este arquivo tem mais do que o WordPad guarda", &format!("Fica de fora ao salvar por cima: {lista}."), true);
        }
    }

    /// `depois` só roda se tudo foi mesmo gravado.
    fn salva(self: &Rc<Self>, como: bool, depois: Option<Depois>) {
        let Some(ui) = self.ui.upgrade() else { return };
        if ui.get_ocupado() {
            return;
        }
        let (caminho, tipo) = {
            let e = self.e.borrow();
            (e.caminho.clone(), e.tipo)
        };
        let Some(p) = caminho.clone().filter(|_| !como) else {
            let nome = caminho.as_deref().and_then(|p| p.file_stem()).map_or("Documento".into(), |n| n.to_string_lossy().into_owned());
            let Some(p) = sistema::escolhe_salvar(ui.window(), &nome, tipo) else { return self.foca() };
            let novo = Tipo::da_ext(&p).unwrap_or(tipo);
            // Mesmo formato de texto: continua com a codificação do arquivo aberto.
            let novo = if novo.ext() == tipo.ext() { tipo } else { novo };
            if caminho.as_deref() != Some(&p) {
                self.e.borrow_mut().aceitou = false;
                return self.confere_e_grava(p, novo, false, depois);
            }
            return self.confere_e_grava(p, novo, true, depois);
        };
        self.confere_e_grava(p, tipo, true, depois);
    }

    /// `por_cima`: é o arquivo que está aberto.
    fn confere_e_grava(self: &Rc<Self>, p: PathBuf, tipo: Tipo, por_cima: bool, depois: Option<Depois>) {
        let (perdas, aceitou, mexido) = {
            let e = self.e.borrow();
            (e.perdas.iter().copied().collect::<Vec<_>>().join(", "), e.aceitou, e.mexido)
        };
        if por_cima && !perdas.is_empty() && !aceitou {
            let t = format!("Salvar por cima apaga do arquivo: {perdas}. Uma cópia deixa o original como está.");
            return self.pergunta(TITULO_PERDAS, &t, "Salvar uma cópia", "Salvar por cima", false, segue("perdas", p, tipo, por_cima, depois));
        }
        if matches!(tipo, Tipo::Txt(..)) && !aceitou && self.tem_formato() {
            return self.pergunta("Salvar só o texto?", "Texto simples não guarda letras, cores, figuras nem tabelas.", "Outro formato", "Só o texto", false, segue("txt", p, tipo, por_cima, depois));
        }
        if por_cima && mexido.is_some() && arq::mexido(&p).is_some_and(|m| Some(m) != mexido) {
            return self.pergunta("O arquivo mudou fora daqui", "Outro programa gravou neste arquivo depois que você abriu. Salvar por cima apaga aquela versão.", "Salvar uma cópia", "Salvar por cima", false, segue("mexido", p, tipo, por_cima, depois));
        }
        self.grava(p, tipo, depois);
    }

    /// Há alguma formatação que um .txt perderia?
    fn tem_formato(&self) -> bool {
        let Ok((d, _)) = self.r.rtf(false).and_then(|r| rtf::ler(&r)) else { return true };
        if d.blocos.iter().any(|b| matches!(b, Bloco::Tabela(_))) || d.imagens() > 0 {
            return true;
        }
        let mut achou = false;
        d.cada_par(&mut |p| {
            achou |= p.alinha != modelo::Alinha::Esquerda || p.lista.is_some() || p.esq != 0 || p.primeira != 0;
            for i in &p.itens {
                if let Peca::Texto(l, _) = i {
                    achou |= l.negrito || l.italico || l.sublinhado || l.riscado || l.pos != 0 || l.cor.is_some() || l.realce.is_some() || l.link.is_some() || l.tam != 22;
                }
            }
        });
        achou
    }

    fn grava(self: &Rc<Self>, p: PathBuf, tipo: Tipo, depois: Option<Depois>) {
        let Some(ui) = self.ui.upgrade() else { return };
        let rico = match self.r.rtf(false) {
            Ok(r) => r,
            Err(e) => return self.erro("Não foi salvo", &e),
        };
        let mut txt = self.r.texto(false);
        if matches!(tipo, Tipo::Txt(..)) {
            // Células de tabela viram tabulação; a figura não tem letra.
            txt = txt.replace('\u{7}', "\t").replace(['\u{FFFC}', '\u{FFF9}', '\u{FFFB}'], "").replace('\u{b}', "\n");
        }
        let papel = self.e.borrow().papel;
        ui.set_ocupado(true);
        // O que for digitado enquanto grava volta a marcar como não salvo.
        self.r.poe_mudado(false);
        let guarda = Rc::new(Cell::new(depois));
        DEPOIS.with(|d| *d.borrow_mut() = Some(guarda));
        std::thread::spawn(move || {
            let r = arq::monta(&rico, &txt, tipo, &papel).and_then(|f| arq::grava(&p, &f.bytes).map(|_| f.tipo));
            let _ = slint::invoke_from_event_loop(move || Janela::com(|j| j.gravou(p, tipo, r)));
        });
    }
    fn gravou(self: &Rc<Self>, p: PathBuf, pedido: Tipo, r: Result<Tipo, String>) {
        let Some(ui) = self.ui.upgrade() else { return };
        ui.set_ocupado(false);
        let depois = DEPOIS.with(|d| d.borrow_mut().take()).and_then(|c| c.take());
        match r {
            Err(e) => {
                self.r.poe_mudado(true);
                self.erro("Não foi salvo", &e);
            }
            Ok(tipo) => {
                {
                    let mut e = self.e.borrow_mut();
                    // O arquivo de agora já não tem o que não guardamos.
                    let aceitou = matches!(tipo, Tipo::Txt(..)) && e.aceitou;
                    (e.perdas, e.aceitou, e.mexido, e.tipo) = (Perdas::new(), aceitou, arq::mexido(&p), tipo);
                    e.caminho = Some(p.clone());
                }
                self.lembra(&p);
                if tipo != pedido {
                    self.aviso("Salvo em UTF-8", "Havia letras que não cabiam na codificação antiga.", false);
                } else {
                    self.aviso("Salvo", "", false);
                }
                if let Some(f) = depois {
                    return f(self);
                }
            }
        }
        self.pede_desenho();
    }
}

thread_local! {
    /// O que fazer quando a gravação em andamento terminar (só a interface mexe).
    static DEPOIS: RefCell<Option<Rc<Cell<Option<Depois>>>>> = const { RefCell::new(None) };
}

/// O que cada resposta faz: 1 salva em outro lugar, 2 segue assim mesmo.
fn segue(sim: &'static str, p: PathBuf, tipo: Tipo, por_cima: bool, depois: Option<Depois>) -> impl FnOnce(&Rc<Janela>, i32) + 'static {
    move |j, r| match r {
        1 => j.salva(true, depois),
        2 if sim == "mexido" => j.grava(p, tipo, depois),
        2 => {
            j.e.borrow_mut().aceitou = true;
            j.confere_e_grava(p, tipo, por_cima, depois)
        }
        _ => {}
    }
}
