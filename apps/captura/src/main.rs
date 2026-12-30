#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Ferramenta de Captura: recorte e gravação de tela com anotações, sem
//! telemetria, sem rede e sem IA generativa. A captura de foto é feita com GDI, a de vídeo
//! com DXGI + Media Foundation; as anotações são queimadas na imagem em Rust e o
//! resultado vai para a área de transferência e/ou um arquivo local.

mod aparar;
mod atalho;
mod audio;
mod capture;
mod cor;
mod emoji;
mod ocr;
mod raster;
mod record;
mod regua;
mod settings;
mod sistema;
mod text;
mod video;

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

use image::RgbaImage;
use raster::{Caixa, Prim, PxRect, Shape, Stroke};
use regua::{Guia, Regua};
use settings::Settings;
use slint::{ComponentHandle, Model, ModelRc, SharedPixelBuffer, SharedString, VecModel};

slint::include_modules!();

const TOOL_NONE: i32 = 0;
const TOOL_PEN: i32 = 1;
const TOOL_HIGHLIGHTER: i32 = 2;
const TOOL_ERASER: i32 = 3;
const TOOL_CROP: i32 = 4;
const TOOL_SHAPE: i32 = 5;
const TOOL_TEXT: i32 = 6;
const TOOL_LER: i32 = 7;
const UNDO_LIMIT: usize = 60;

/// Documento editável: a captura (imutável, compartilhada) e as anotações por cima.
#[derive(Clone)]
struct Doc {
    base: Arc<RgbaImage>,
    shapes: Vec<Shape>,
}

#[derive(Clone)]
enum Drag {
    None,
    Draw,
    Erase,
    CropNew { x0: f32, y0: f32 },
    CropCorner { fx: f32, fy: f32 },
    CropMove { dx: f32, dy: f32 },
    Regua { dx: f32, dy: f32 },
    /// Anotação `i` andando; `forma` é como ela estava.
    Mover { i: usize, x0: f32, y0: f32, forma: Shape },
    /// Anotação `i` puxada pelo canto (0 a 3: em cima à esquerda, à direita, embaixo...).
    Escala { i: usize, canto: usize, forma: Shape },
    Ler { de: usize, x0: f32, y0: f32 },
}

/// Sessão de seleção: a tela "congelada" mostrada na sobreposição.
struct Session {
    shot: RgbaImage,
    origin: (i32, i32),
    windows: Vec<capture::Janela>,
    hl: Option<(PxRect, isize)>,
    /// Seleção da área de uma gravação de vídeo (não de uma foto).
    video: bool,
    /// Traço da forma livre, em pixels da imagem.
    livre: Vec<(f32, f32)>,
    livre_svg: String,
    cor: [u8; 3],
}

/// Texto sendo digitado: posição (pixels da imagem) e o documento de antes.
struct TextEdit {
    x: f32,
    y: f32,
    snapshot: Vec<Shape>,
}

type RecHandle = JoinHandle<Result<record::Outcome, String>>;

/// Estado da gravação de tela.
enum Rec {
    Idle,
    Countdown { region: capture::Rect, janela: Option<isize>, left: i32, frame: Option<capture::FrameWindow> },
    Running {
        ctl: Arc<record::Control>,
        handle: RecHandle,
        region: capture::Rect,
        janela: Option<isize>,
        frame: Option<capture::FrameWindow>,
        paused: bool,
    },
    Finishing { handle: RecHandle },
}

/// O que começar.
#[derive(Clone, Copy, PartialEq)]
enum Modo {
    Foto,
    Video,
    Texto,
    Cor,
}

/// Ação que troca ou fecha o conteúdo: pode ter de esperar a pergunta "descartar?".
#[derive(Clone)]
enum Pend {
    Nova,
    AbrirDialogo,
    Abrir(PathBuf),
    Fechar,
}

/// Vídeo mostrado na janela.
struct Video {
    path: PathBuf,
    dur: i64,
    /// Ainda não foi salvo pela pessoa (some se ela descartar).
    provisorio: bool,
}

#[derive(Default)]
struct Corte {
    an: Arc<aparar::Andamento>,
    sondando: bool,
    quer: Option<i64>,
}

struct State {
    settings: Settings,
    doc: Option<Doc>,
    undo: Vec<Doc>,
    redo: Vec<Doc>,
    drawing: Option<Shape>,
    /// Quantas linhas do modelo são de anotações já concluídas.
    base_rows: usize,
    erase_backup: Option<Doc>,
    erased: bool,
    drag: Drag,
    /// Tolerância (px da imagem) do último clique: borracha e alças do recorte.
    tol: f32,
    crop: (f32, f32, f32, f32),
    text_edit: Option<TextEdit>,
    session: Option<Session>,
    rec: Rec,
    /// Última gravação concluída (mostrada na janela principal).
    video: Option<Video>,
    busy: bool,
    /// A janela foi escondida para capturar e tem de voltar.
    voltar: bool,
    /// Há mudanças que não foram salvas; `rev` muda a cada edição.
    sujo: bool,
    rev: u64,
    pend: Option<Pend>,
    /// Arquivo gravado sozinho (sem as anotações).
    auto_salvo: Option<PathBuf>,
    sel: Option<usize>,
    andou: bool,
    regua: Option<Regua>,
    guia: Option<Guia>,
    leitura: Option<ocr::Leitura>,
    leitura_n: u64,
    trecho: Option<(usize, usize)>,
    corte: Corte,
}

struct Ctx {
    id: usize,
    ui: App,
    ov: Overlay,
    bar: RecBar,
    strokes: Rc<VecModel<AnotView>>,
    toast_timer: slint::Timer,
    rec_timer: slint::Timer,
    copia_timer: slint::Timer,
    corte_timer: slint::Timer,
    mostrada: Cell<bool>,
    st: RefCell<State>,
}

// ---------------------------------------------------------------- janelas do programa

thread_local! {
    static JANELAS: RefCell<Vec<Rc<Ctx>>> = const { RefCell::new(Vec::new()) };
    static PROXIMA: Cell<usize> = const { Cell::new(1) };
}

fn todas() -> Vec<Rc<Ctx>> {
    JANELAS.with_borrow(|j| j.clone())
}

fn janela(id: usize) -> Option<Rc<Ctx>> {
    JANELAS.with_borrow(|j| j.iter().find(|c| c.id == id).cloned())
}

/// Trabalhos em andamento fora da interface: o programa espera por eles antes de sair.
static TRABALHOS: AtomicUsize = AtomicUsize::new(0);
/// Só a cópia automática mais nova vale.
static COPIA: AtomicU64 = AtomicU64::new(0);

/// Faz o trabalho pesado fora da interface e entrega o resultado à janela, se ela ainda existir.
fn fora<T: Send + 'static>(id: usize, faz: impl FnOnce() -> T + Send + 'static, depois: impl FnOnce(&Rc<Ctx>, T) + Send + 'static) {
    struct Conta;
    impl Drop for Conta {
        fn drop(&mut self) {
            TRABALHOS.fetch_sub(1, Ordering::SeqCst);
        }
    }
    TRABALHOS.fetch_add(1, Ordering::SeqCst);
    std::thread::spawn(move || {
        let _c = Conta;
        let r = faz();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(c) = janela(id) {
                depois(&c, r);
            }
        });
    });
}

fn argb(c: [u8; 4]) -> slint::Color {
    slint::Color::from_argb_u8(c[3], c[0], c[1], c[2])
}

fn vazia() -> AnotView {
    AnotView { size: 1.0, ..Default::default() }
}

fn shape_views(s: &Shape) -> Vec<AnotView> {
    match s {
        Shape::Text { x, y, text, color, size, .. } => {
            vec![AnotView { tipo: 1, x: *x, y: *y, text: text.as_str().into(), color: argb(*color), size: *size, ..vazia() }]
        }
        Shape::Emoji { x, y, size, ch } => emoji::imagem(*ch, *size)
            .map(|i| AnotView { tipo: 2, x: *x, y: *y, lado: *size, img: to_slint_image(&i), ..vazia() })
            .into_iter()
            .collect(),
        _ => s
            .prims()
            .iter()
            .map(|p| match p {
                Prim::Stroke(s) => AnotView { commands: p.svg_commands().into(), color: argb(s.color), width: s.width, ..vazia() },
                Prim::Fill { color, .. } => AnotView { commands: p.svg_commands().into(), fill: argb(*color), ..vazia() },
            })
            .collect(),
    }
}

fn to_slint_image(img: &RgbaImage) -> slint::Image {
    let buf = SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(img.as_raw(), img.width(), img.height());
    slint::Image::from_rgba8(buf)
}

/// A captura com todas as anotações (texto e emoji são desenhados à parte).
fn render_doc(d: &Doc) -> RgbaImage {
    raster::render(&d.base, &d.shapes, &|img, s| match s {
        Shape::Text { x, y, text, color, size, .. } => text::draw(img, *x, *y, text, *color, *size),
        Shape::Emoji { x, y, size, ch } => emoji::desenha(img, *x, *y, *size, *ch),
        _ => {}
    })
}

/// Abre a imagem já na posição certa (fotos de celular vêm deitadas com um aviso de giro).
fn ler_imagem(p: &Path) -> Result<RgbaImage, String> {
    use image::ImageDecoder;
    let e = |_| "o arquivo não é uma imagem que este app abre".to_string();
    let mut d = image::ImageReader::open(p)
        .and_then(|r| r.with_guessed_format())
        .map_err(|e| e.to_string())?
        .into_decoder()
        .map_err(e)?;
    let giro = d.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut img = image::DynamicImage::from_decoder(d).map_err(e)?;
    img.apply_orientation(giro);
    Ok(img.to_rgba8())
}

/// Caminho que ainda não existe: "nome.ext", "nome (2).ext"...
fn nome_livre(dir: &Path, nome: &str, ext: &str) -> PathBuf {
    (1..)
        .map(|n| dir.join(if n == 1 { format!("{nome}.{ext}") } else { format!("{nome} ({n}).{ext}") }))
        .find(|p| !p.exists())
        .unwrap_or_else(|| dir.join(format!("{nome}.{ext}")))
}

fn nome_de(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn nome_da_captura() -> String {
    format!("Captura de tela {}", chrono::Local::now().format("%Y-%m-%d %H%M%S"))
}

/// "1:05,3" a partir de unidades de 100 ns.
fn tempo(t: i64) -> String {
    let d = t.max(0) / 1_000_000;
    format!("{}:{:02},{}", d / 600, d / 10 % 60, d % 10)
}

/// O aviso rápido é estreito: o que passa de uma linha desce para o detalhe, já quebrado.
fn quebra_aviso(t: &str) -> (String, String) {
    let quebra = |t: &str, max: usize| {
        let mut v = vec![String::new()];
        for p in t.split_whitespace() {
            // Palavra sem espaço (um caminho, um endereço) também não pode vazar.
            let p: String = if p.chars().count() > max { p.chars().take(max - 1).chain(['…']).collect() } else { p.into() };
            let l = v.last_mut().expect("nunca vazia");
            if l.is_empty() {
                *l = p;
            } else if l.chars().count() + p.chars().count() < max {
                l.push(' ');
                l.push_str(&p);
            } else {
                v.push(p);
            }
        }
        v
    };
    if t.chars().count() <= 42 {
        return (t.into(), String::new());
    }
    // Prefere cortar no fim de uma frase ou nos dois-pontos.
    let (a, b) = match t.find(". ").or_else(|| t.find(": ")).filter(|i| t[..*i].chars().count() <= 42) {
        Some(i) => (t[..i].to_string(), t[i + 2..].to_string()),
        None => {
            let v = quebra(t, 42);
            (v[0].clone(), v[1..].join(" "))
        }
    };
    (a, quebra(&b, 52).join("\n"))
}

/// Junta o trecho escolhido numa faixa por linha, para a tarja não mostrar nem o tamanho das palavras.
fn faixas(l: &ocr::Leitura, de: usize, ate: usize) -> Vec<(f32, f32, f32, f32)> {
    let mut n = 0;
    let mut v = Vec::new();
    for linha in &l.linhas {
        let mut c: Option<(f32, f32, f32, f32)> = None;
        for p in linha {
            if (de..=ate).contains(&n) {
                let (x0, y0, x1, y1) = c.unwrap_or((p.x, p.y, p.x + p.w, p.y + p.h));
                c = Some((x0.min(p.x), y0.min(p.y), x1.max(p.x + p.w), y1.max(p.y + p.h)));
            }
            n += 1;
        }
        v.extend(c.map(|(x0, y0, x1, y1)| (x0, y0, x1 - x0, y1 - y0)));
    }
    v
}

impl Ctx {
    // ------------------------------------------------------------ interface

    fn sync_strokes(&self) {
        let mut st = self.st.borrow_mut();
        let mut v: Vec<AnotView> = st.doc.iter().flat_map(|d| &d.shapes).flat_map(shape_views).collect();
        st.base_rows = v.len();
        if let Some(s) = &st.drawing {
            v.extend(shape_views(s));
        }
        let sel = st.sel.and_then(|i| st.doc.as_ref()?.shapes.get(i)).map(Shape::caixa);
        drop(st);
        self.strokes.set_vec(v);
        if let Some(c) = sel {
            self.ui.set_sel_x(c.x);
            self.ui.set_sel_y(c.y);
            self.ui.set_sel_w(c.w);
            self.ui.set_sel_h(c.h);
        }
        self.ui.set_sel_ativa(sel.is_some());
    }

    /// Atualiza só as linhas da anotação em andamento (arrasto rápido).
    fn sync_drawing(&self) {
        let (base, views) = {
            let st = self.st.borrow();
            (st.base_rows, st.drawing.as_ref().map(shape_views).unwrap_or_default())
        };
        while self.strokes.row_count() > base + views.len() {
            self.strokes.remove(self.strokes.row_count() - 1);
        }
        for (i, v) in views.into_iter().enumerate() {
            if base + i < self.strokes.row_count() {
                self.strokes.set_row_data(base + i, v);
            } else {
                self.strokes.push(v);
            }
        }
    }

    fn sync_history(&self) {
        let st = self.st.borrow();
        self.ui.set_can_undo(!st.undo.is_empty());
        self.ui.set_can_redo(!st.redo.is_empty());
        self.ui.set_saved(false);
    }

    fn sync_image(&self) {
        let st = self.st.borrow();
        match &st.doc {
            Some(d) => {
                self.ui.set_snip(to_slint_image(&d.base));
                self.ui.set_img_w(d.base.width() as i32);
                self.ui.set_img_h(d.base.height() as i32);
                self.ui.set_has_image(true);
            }
            None => self.ui.set_has_image(false),
        }
    }

    fn sync_all(&self) {
        self.sync_image();
        self.sync_strokes();
        self.sync_history();
    }

    /// Depois de cada edição: marca que há o que salvar e copia de novo, se for para copiar sozinho.
    fn mudou(&self) {
        {
            let mut st = self.st.borrow_mut();
            st.sujo = true;
            st.rev += 1;
        }
        self.sync_history();
        if self.st.borrow().settings.auto_copy {
            let id = self.id;
            self.copia_timer.start(slint::TimerMode::SingleShot, Duration::from_millis(500), move || {
                if let Some(c) = janela(id) {
                    c.copiar(false);
                }
            });
        }
    }

    /// Aviso rápido neutro (ícone de informação).
    fn toast(self: &Rc<Self>, text: &str) {
        self.toast_kind(text, 0);
    }

    /// Aviso de que deu certo: toast com o ícone de sucesso e o fundo vivo em verde.
    fn toast_ok(self: &Rc<Self>, text: &str) {
        fluent::tema::evento(fluent::tema::Evento::Ok);
        self.toast_kind(text, 1);
    }

    /// Aviso de erro: toast com o ícone de erro e o fundo vivo em vermelho.
    fn toast_err(self: &Rc<Self>, text: &str) {
        fluent::tema::evento(fluent::tema::Evento::Erro);
        self.toast_kind(text, 2);
    }

    fn toast_kind(self: &Rc<Self>, text: &str, kind: i32) {
        self.ui.set_toast_kind(kind);
        let (titulo, resto) = quebra_aviso(text);
        self.ui.set_toast(titulo.into());
        self.ui.set_toast_detalhe(resto.into());
        self.ui.set_toast_visible(true);
        let me = Rc::downgrade(self);
        self.toast_timer.start(slint::TimerMode::SingleShot, Duration::from_millis(2600 + 40 * text.chars().count().saturating_sub(40) as u64), move || {
            if let Some(me) = me.upgrade() {
                me.ui.set_toast_visible(false);
            }
        });
    }

    /// Põe os ajustes na tela.
    fn aplica(&self, s: &Settings) {
        let ui = &self.ui;
        ui.set_mode(s.mode.clamp(0, 3));
        ui.set_delay(s.delay);
        ui.set_pen_color(s.pen_color);
        ui.set_pen_size(s.pen_size);
        ui.set_hl_color(s.hl_color);
        ui.set_hl_size(s.hl_size);
        ui.set_shape_kind(s.shape_kind.clamp(0, 4));
        ui.set_shape_color(s.shape_color);
        ui.set_shape_size(s.shape_size);
        ui.set_text_color(s.text_color);
        ui.set_text_size(s.text_size);
        ui.set_kind(s.kind.clamp(0, 1));
        ui.set_mic(s.mic);
        ui.set_system_audio(s.system_audio);
        let c = ui.global::<Cfg>();
        c.set_auto_copy(s.auto_copy);
        c.set_auto_save(s.auto_save);
        c.set_auto_save_video(s.auto_save_video);
        c.set_pasta_fotos(s.pasta_fotos().to_string_lossy().as_ref().into());
        c.set_pasta_videos(s.pasta_videos().to_string_lossy().as_ref().into());
        c.set_perguntar(s.ask_discard);
        c.set_varias_janelas(s.multi_window);
        c.set_ajustar(s.adjust);
        c.set_ponteiro(s.pointer);
        c.set_borda(s.border);
        c.set_borda_cor(s.border_color);
        c.set_borda_tam(s.border_size.clamp(1.0, 20.0));
        c.set_atalhos(s.hotkeys);
        c.set_prtsc(s.prtsc);
        c.set_com_windows(s.autostart);
        c.set_forma_contorno(s.shape_outline);
        c.set_forma_cheia(s.shape_fill);
        c.set_forma_cheia_cor(s.shape_fill_color);
        c.set_forma_opacidade(s.shape_opacity.clamp(10.0, 100.0));
        c.set_emoji(s.emoji.as_str().into());
        c.set_gif_fps(s.gif_fps.clamp(0, 2));
        c.set_gif_qualidade(s.gif_quality.clamp(0, 2));
        self.ov.set_cor_formato(s.color_format.clamp(0, 2));
        self.st.borrow_mut().settings = s.clone();
    }

    /// Recolhe os ajustes da tela, grava e passa para as outras janelas.
    fn save_settings(self: &Rc<Self>) {
        let (ui, c) = (&self.ui, self.ui.global::<Cfg>());
        let s = {
            let mut st = self.st.borrow_mut();
            let s = &mut st.settings;
            let antes = s.clone();
            s.mode = ui.get_mode();
            s.delay = ui.get_delay();
            s.pen_color = ui.get_pen_color();
            s.pen_size = ui.get_pen_size();
            s.hl_color = ui.get_hl_color();
            s.hl_size = ui.get_hl_size();
            s.shape_kind = ui.get_shape_kind();
            s.shape_color = ui.get_shape_color();
            s.shape_size = ui.get_shape_size();
            s.text_color = ui.get_text_color();
            s.text_size = ui.get_text_size();
            s.kind = ui.get_kind();
            s.mic = ui.get_mic();
            s.system_audio = ui.get_system_audio();
            s.auto_copy = c.get_auto_copy();
            s.auto_save = c.get_auto_save();
            s.auto_save_video = c.get_auto_save_video();
            s.ask_discard = c.get_perguntar();
            s.multi_window = c.get_varias_janelas();
            s.adjust = c.get_ajustar();
            s.pointer = c.get_ponteiro();
            s.border = c.get_borda();
            s.border_color = c.get_borda_cor();
            s.border_size = c.get_borda_tam().round();
            s.hotkeys = c.get_atalhos();
            s.prtsc = c.get_prtsc();
            s.autostart = c.get_com_windows();
            s.shape_outline = c.get_forma_contorno();
            s.shape_fill = c.get_forma_cheia();
            s.shape_fill_color = c.get_forma_cheia_cor();
            s.shape_opacity = c.get_forma_opacidade().round();
            s.emoji = c.get_emoji().into();
            s.gif_fps = c.get_gif_fps();
            s.gif_quality = c.get_gif_qualidade();
            s.color_format = self.ov.get_cor_formato();
            if *s == antes {
                return;
            }
            s.clone()
        };
        self.grava_ajustes(&s);
    }

    fn grava_ajustes(self: &Rc<Self>, s: &Settings) {
        if let Err(e) = s.save() {
            self.toast_err(&format!("Não foi possível guardar os ajustes: {e}"));
        }
        for c in todas() {
            if c.id != self.id {
                c.aplica(s);
            }
        }
    }

    fn mudou_atalhos(self: &Rc<Self>) {
        let c = self.ui.global::<Cfg>();
        if !c.get_atalhos() && !c.get_prtsc() {
            c.set_com_windows(false);
        }
        let l = atalho::Ligados { win_shift: c.get_atalhos(), prtsc: c.get_prtsc() };
        if let Err(e) = atalho::ajustar(l, atalho_apertado) {
            c.set_atalhos(false);
            c.set_prtsc(false);
            c.set_com_windows(false);
            let _ = atalho::ajustar(atalho::Ligados { win_shift: false, prtsc: false }, atalho_apertado);
            self.toast_err(&format!("O Windows não deixou ligar os atalhos: {e}"));
        }
        let quer = c.get_com_windows();
        if quer != self.st.borrow().settings.autostart
            && let Err(e) = atalho::definir_autoinicio(quer)
        {
            c.set_com_windows(!quer);
            self.toast_err(&format!("Não foi possível mudar o início com o Windows: {e}"));
        }
        self.save_settings();
    }

    /// Troca (ou volta para a de costume) a pasta das fotos (0) ou dos vídeos (1).
    fn muda_pasta(self: &Rc<Self>, qual: i32, padrao: bool) {
        let mut s = self.st.borrow().settings.clone();
        let nova = if padrao {
            String::new()
        } else {
            let (titulo, atual) =
                if qual == 0 { ("Pasta das capturas", s.pasta_fotos()) } else { ("Pasta das gravações", s.pasta_videos()) };
            match sistema::escolhe_pasta(self.ui.window(), titulo, &atual) {
                Some(p) => p.to_string_lossy().into_owned(),
                None => return,
            }
        };
        *(if qual == 0 { &mut s.photo_dir } else { &mut s.video_dir }) = nova;
        self.aplica(&s);
        self.grava_ajustes(&s);
    }

    fn abre_pasta(self: &Rc<Self>, qual: i32) {
        let p = {
            let s = &self.st.borrow().settings;
            if qual == 0 { s.pasta_fotos() } else { s.pasta_videos() }
        };
        if let Err(e) = sistema::abrir_pasta(&p) {
            self.toast_err(&format!("Não foi possível abrir a pasta: {e}"));
        }
    }

    // ------------------------------------------------------------ janela

    fn main_hwnd(&self) -> Option<isize> {
        capture::hwnd_of(self.ui.window())
    }

    fn mostrar(&self) {
        self.st.borrow_mut().voltar = false;
        if self.mostrada.replace(true) {
            if let Some(h) = self.main_hwnd() {
                capture::set_visible(h, true);
            }
            return;
        }
        let _ = self.ui.show();
        fluent::style(&self.ui, fluent::Backdrop::Mica);
        let id = self.id;
        fluent::when_native(&self.ui, move |ui| {
            sistema::aceita_arquivos(ui.window(), move |p| {
                if let Some(c) = janela(id) {
                    c.pedir(Pend::Abrir(p));
                }
            });
            fluent::bring_to_front(ui.window());
        });
    }

    /// Depois de cancelar: a janela volta só se foi escondida por nós; uma que nunca apareceu
    /// (pedida pelo atalho) some.
    fn volta(self: &Rc<Self>) {
        let voltar = std::mem::take(&mut self.st.borrow_mut().voltar);
        if voltar {
            self.mostrar();
        } else if !self.mostrada.get() {
            self.some();
        }
    }

    fn some(self: &Rc<Self>) {
        JANELAS.with_borrow_mut(|j| j.retain(|c| c.id != self.id));
        let _ = self.ov.hide();
        let _ = self.bar.hide();
        let _ = self.ui.hide();
        let espera = {
            let s = &self.st.borrow().settings;
            s.hotkeys || s.prtsc
        };
        if todas().is_empty() && !espera {
            let _ = slint::quit_event_loop();
        }
    }

    // ------------------------------------------------------------ pergunta antes de descartar

    /// Faz a ação, perguntando antes se há algo que não foi salvo.
    fn pedir(self: &Rc<Self>, p: Pend) {
        self.commit_text();
        if self.ui.get_corte_ocupado() {
            // Fechar no meio cancela: o arquivo pela metade é apagado e o original não muda.
            if !matches!(p, Pend::Fechar) {
                return;
            }
            self.st.borrow().corte.an.cancelar.store(true, Ordering::Relaxed);
        }
        let texto = {
            let st = self.st.borrow();
            if st.busy {
                return;
            }
            let outra = st.settings.multi_window && !matches!(p, Pend::Fechar);
            (st.sujo && st.settings.ask_discard && !outra).then_some(if st.video.is_some() {
                "Esta gravação ainda não foi salva e vai ser apagada."
            } else {
                "Esta imagem tem mudanças que não foram salvas."
            })
        };
        match texto {
            Some(t) => {
                self.st.borrow_mut().pend = Some(p);
                self.ui.set_pergunta_texto(t.into());
                self.ui.set_pergunta(true);
                self.mostrar();
            }
            None => self.faz(p),
        }
    }

    fn resposta(self: &Rc<Self>, r: i32) {
        let Some(p) = self.st.borrow_mut().pend.take() else { return };
        match r {
            1 => self.faz(p),
            2 => self.salvar(Some(p)),
            _ => {}
        }
    }

    fn faz(self: &Rc<Self>, p: Pend) {
        match p {
            Pend::Nova => self.iniciar(if self.ui.get_kind() == 1 { Modo::Video } else { Modo::Foto }, true),
            Pend::AbrirDialogo => {
                if let Some(p) = sistema::escolhe_abrir(self.ui.window()) {
                    self.carrega(p);
                }
            }
            Pend::Abrir(p) => self.carrega(p),
            Pend::Fechar => {
                self.larga_provisorio();
                self.some();
            }
        }
    }

    /// Apaga a gravação que a pessoa preferiu não guardar (só a cópia provisória deste app).
    fn larga_provisorio(&self) {
        let v = self.st.borrow_mut().video.take();
        if let Some(v) = v.filter(|v| v.provisorio) {
            let _ = std::fs::remove_file(v.path);
        }
    }

    fn carrega(self: &Rc<Self>, p: PathBuf) {
        let nome = nome_de(&p);
        fora(self.id, move || ler_imagem(&p), move |c, r| match r {
            Ok(img) => c.alvo().recebe(img, false),
            Err(e) => c.toast_err(&format!("Não foi possível abrir {nome}: {e}")),
        });
    }

    /// Janela que recebe o conteúdo novo: esta, ou outra se a pessoa quer várias.
    fn alvo(self: &Rc<Self>) -> Rc<Ctx> {
        let outra = {
            let st = self.st.borrow();
            st.settings.multi_window && (st.doc.is_some() || st.video.is_some())
        };
        if outra && let Ok(c) = nova_janela() {
            self.volta();
            return c;
        }
        self.clone()
    }

    // ------------------------------------------------------------ captura

    fn iniciar(self: &Rc<Self>, modo: Modo, esconder: bool) {
        self.commit_text();
        {
            let mut st = self.st.borrow_mut();
            if st.busy {
                return;
            }
            st.busy = true;
        }
        self.save_settings();
        // Pelo atalho nada espera e nenhuma janela some, como no original.
        let mut delay = 0;
        if esconder {
            if let Some(h) = self.main_hwnd() {
                capture::set_visible(h, false);
                self.st.borrow_mut().voltar = true;
            }
            // Espera a janela sumir de verdade (animação do DWM) mais o atraso escolhido.
            delay = 300 + if modo == Modo::Foto { self.ui.get_delay().max(0) as u64 * 1000 } else { 0 };
        }
        let me = self.clone();
        slint::Timer::single_shot(Duration::from_millis(delay), move || match modo {
            Modo::Foto => me.do_capture(me.ui.get_mode(), false),
            Modo::Video => match me.ui.get_mode() {
                2 => me.begin_countdown(capture::monitor_under_cursor().rect, None),
                m => me.do_capture(if m == 1 { 1 } else { 0 }, true),
            },
            Modo::Texto => me.do_capture(4, false),
            Modo::Cor => me.do_capture(5, false),
        });
    }

    fn do_capture(self: &Rc<Self>, mode: i32, video: bool) {
        if mode == 2 {
            match capture::capture_rect(capture::virtual_screen()) {
                Some(img) => self.finish(img, None),
                None => self.falhou(),
            }
            return;
        }
        let mon = capture::monitor_under_cursor();
        let Some(shot) = capture::capture_rect(mon.rect) else {
            self.falhou();
            return;
        };
        let windows = capture::list_windows()
            .iter()
            .filter_map(|j| j.r.intersect(&mon.rect).map(|r| capture::Janela { hwnd: j.hwnd, r }))
            .collect();
        let ov = &self.ov;
        ov.set_shot(to_slint_image(&shot));
        ov.set_video(video);
        ov.set_has_hl(false);
        ov.set_dragging(false);
        ov.set_ajustando(false);
        ov.set_ajuste(video || self.st.borrow().settings.adjust);
        ov.set_livre("".into());
        self.st.borrow_mut().session = Some(Session {
            shot,
            origin: (mon.rect.x, mon.rect.y),
            windows,
            hl: None,
            video,
            livre: Vec::new(),
            livre_svg: String::new(),
            cor: [0; 3],
        });
        ov.set_mode(mode);

        // Um pixel a mais de altura: uma janela sem borda do tamanho exato do monitor
        // é tratada pelo Windows como tela cheia e não aparece (fica transparente).
        let pos = slint::PhysicalPosition::new(mon.rect.x, mon.rect.y);
        let size = slint::PhysicalSize::new(mon.rect.w as u32, mon.rect.h as u32 + 1);
        ov.window().set_position(pos);
        ov.window().set_size(size);
        if ov.show().is_err() {
            self.falhou();
            return;
        }
        // Ao mudar de monitor o DPI pode mudar: reaplica posição e tamanho físicos.
        ov.window().set_position(pos);
        ov.window().set_size(size);
        let (aw, ah) = self.overlay_logical();
        ov.set_area_w(aw);
        ov.set_area_h(ah);
        let id = self.id;
        fluent::when_native(ov, move |ov| {
            if let Some(h) = capture::hwnd_of(ov.window()) {
                capture::bring_to_top(h);
            }
            // A escala certa só se sabe com a janela pronta.
            if let Some(c) = janela(id) {
                let (aw, ah) = c.overlay_logical();
                ov.set_area_w(aw);
                ov.set_area_h(ah);
            }
        });
        // O palco só arrasta em linha reta: o traço curvo do ensaio é feito aqui.
        if mode == 3 && fluent::em_teste() && std::env::var_os("CAPTURA_TESTE_LIVRE").is_some() {
            let me = self.clone();
            slint::Timer::single_shot(Duration::from_millis(2500), move || {
                for i in 0..=60 {
                    let (s, c) = (i as f32 * 0.1047).sin_cos();
                    me.livre_ponto(420.0 + 330.0 * c, 330.0 + 240.0 * s, i == 0);
                }
            });
            let me = self.clone();
            slint::Timer::single_shot(Duration::from_millis(6500), move || me.livre_fim());
        }
        if mode == 1 || mode == 5 {
            let (cx, cy) = capture::cursor_pos();
            let sf = ov.window().scale_factor();
            self.hover((cx - mon.rect.x) as f32 / sf, (cy - mon.rect.y) as f32 / sf);
        }
    }

    fn falhou(self: &Rc<Self>) {
        self.cancel_snip();
        self.mostrar();
        self.toast_err("O Windows não deixou capturar a tela agora");
    }

    /// Tamanho lógico da área capturada na sobreposição (monitor físico / escala).
    fn overlay_logical(&self) -> (f32, f32) {
        let sf = self.ov.window().scale_factor().max(0.1);
        match &self.st.borrow().session {
            Some(sess) => (sess.shot.width() as f32 / sf, sess.shot.height() as f32 / sf),
            None => (1.0, 1.0),
        }
    }

    fn hover(&self, lx: f32, ly: f32) {
        let win = self.overlay_logical();
        let mut st = self.st.borrow_mut();
        let Some(sess) = st.session.as_mut() else { return };
        let dims = sess.shot.dimensions();
        let (px, py) = raster::logical_to_image_point(lx, ly, win, dims);
        if self.ov.get_mode() == 5 {
            let (x, y) = ((px as i32).clamp(0, dims.0 as i32 - 1), (py as i32).clamp(0, dims.1 as i32 - 1));
            let p = sess.shot.get_pixel(x as u32, y as u32);
            sess.cor = [p[0], p[1], p[2]];
            self.ov.set_lupa(to_slint_image(&cor::lupa(&sess.shot, x, y, 15)));
            self.ov.set_cor(slint::Color::from_rgb_u8(p[0], p[1], p[2]));
            self.ov.set_cor_texto(cor::texto(self.ov.get_cor_formato(), sess.cor).into());
            return;
        }
        let ax = sess.origin.0 + px as i32;
        let ay = sess.origin.1 + py as i32;
        match capture::window_at(&sess.windows, ax, ay) {
            Some(capture::Janela { hwnd, r }) => {
                let rel = PxRect {
                    x: (r.x - sess.origin.0).max(0) as u32,
                    y: (r.y - sess.origin.1).max(0) as u32,
                    w: r.w as u32,
                    h: r.h as u32,
                };
                sess.hl = Some((rel, hwnd));
                let (x, y) = raster::image_to_logical(rel.x as f32, rel.y as f32, win, dims);
                let (w, h) = raster::image_to_logical(rel.w as f32, rel.h as f32, win, dims);
                self.ov.set_hl_x(x);
                self.ov.set_hl_y(y);
                self.ov.set_hl_w(w);
                self.ov.set_hl_h(h);
                self.ov.set_has_hl(true);
            }
            None => {
                sess.hl = None;
                self.ov.set_has_hl(false);
            }
        }
    }

    fn select_logical(self: &Rc<Self>, lx: f32, ly: f32, lw: f32, lh: f32) {
        let win = self.overlay_logical();
        let (video, r, origin) = {
            let st = self.st.borrow();
            let Some(sess) = st.session.as_ref() else { return };
            let Some(r) = raster::logical_to_image_rect((lx, ly, lw, lh), win, sess.shot.dimensions()) else { return };
            (sess.video, r, sess.origin)
        };
        if video {
            self.close_overlay();
            let region = capture::Rect { x: origin.0 + r.x as i32, y: origin.1 + r.y as i32, w: r.w as i32, h: r.h as i32 };
            self.begin_countdown(region, None);
            return;
        }
        let img = {
            let st = self.st.borrow();
            let Some(sess) = st.session.as_ref() else { return };
            image::imageops::crop_imm(&sess.shot, r.x, r.y, r.w, r.h).to_image()
        };
        if self.ov.get_mode() == 4 {
            self.extrai(img);
        } else {
            self.finish(img, None);
        }
    }

    /// Extrator: lê o pedaço escolhido e copia o texto, sem abrir a imagem.
    fn extrai(self: &Rc<Self>, img: RgbaImage) {
        self.close_overlay();
        self.st.borrow_mut().busy = false;
        self.mostrar();
        self.toast("Lendo o texto…");
        let faz = move || {
            let t = ocr::ler(&img)?.tudo();
            if !t.is_empty() {
                sistema::copiar_texto(&t)?;
            }
            Ok::<_, String>(t)
        };
        fora(self.id, faz, |c, r| match r {
            Ok(t) if t.is_empty() => c.toast("Não achei texto nessa área"),
            Ok(t) => {
                let curto: String = t.chars().take(60).map(|c| if c == '\n' { ' ' } else { c }).collect();
                c.toast_ok(&format!("Texto copiado: {curto}{}", if t.chars().count() > 60 { "…" } else { "" }));
            }
            Err(e) => c.toast_err(&format!("Não foi possível ler o texto: {e}")),
        });
    }

    /// Encolhe a seleção em ajuste até o que há dentro dela.
    fn ao_conteudo(&self) {
        let (ov, win) = (&self.ov, self.overlay_logical());
        let (x, y) = (ov.get_sx().min(ov.get_cx()), ov.get_sy().min(ov.get_cy()));
        let (w, h) = ((ov.get_cx() - ov.get_sx()).abs(), (ov.get_cy() - ov.get_sy()).abs());
        let st = self.st.borrow();
        let Some(sess) = &st.session else { return };
        let dims = sess.shot.dimensions();
        let Some(r) = raster::logical_to_image_rect((x, y, w, h), win, dims) else { return };
        let r = raster::ao_conteudo(&sess.shot, r);
        let (x, y) = raster::image_to_logical(r.x as f32, r.y as f32, win, dims);
        let (w, h) = raster::image_to_logical(r.w as f32, r.h as f32, win, dims);
        ov.invoke_escolhe(x, y, w, h);
    }

    fn livre_ponto(&self, lx: f32, ly: f32, comeco: bool) {
        use std::fmt::Write;
        let win = self.overlay_logical();
        let mut st = self.st.borrow_mut();
        let Some(sess) = st.session.as_mut() else { return };
        let (lx, ly) = (lx.clamp(0.0, win.0), ly.clamp(0.0, win.1));
        let p = raster::logical_to_image_point(lx, ly, win, sess.shot.dimensions());
        if comeco {
            sess.livre.clear();
            sess.livre_svg.clear();
        } else if sess.livre.last().is_some_and(|u| (u.0 - p.0).abs() + (u.1 - p.1).abs() < 1.5) {
            return;
        }
        let _ = write!(sess.livre_svg, "{} {lx:.1} {ly:.1} ", if comeco { "M" } else { "L" });
        sess.livre.push(p);
        self.ov.set_livre(sess.livre_svg.as_str().into());
    }

    fn livre_fim(self: &Rc<Self>) {
        let corte = {
            let st = self.st.borrow();
            let Some(sess) = st.session.as_ref() else { return };
            raster::recorte_livre(&sess.shot, &sess.livre)
        };
        match corte {
            Some((img, traco)) => self.finish(img, Some(traco)),
            // Só um clique ou uma linha: continua esperando o traço.
            None => self.ov.set_livre("".into()),
        }
    }

    fn pick_window(self: &Rc<Self>) {
        let (video, r, hwnd, origin) = {
            let st = self.st.borrow();
            let Some(sess) = st.session.as_ref() else { return };
            let Some((r, h)) = sess.hl else { return };
            (sess.video, r, h, sess.origin)
        };
        if video {
            self.close_overlay();
            let area = capture::Rect { x: origin.0 + r.x as i32, y: origin.1 + r.y as i32, w: r.w as i32, h: r.h as i32 };
            // Pode ter andado desde a foto da tela; e o vídeo leva a janela inteira.
            match capture::window_rect(hwnd).filter(|_| hwnd != 0) {
                Some(r) => self.begin_countdown(r, Some(hwnd)),
                None => self.begin_countdown(area, None),
            }
            return;
        }
        let img = {
            let st = self.st.borrow();
            let Some(sess) = st.session.as_ref() else { return };
            image::imageops::crop_imm(&sess.shot, r.x, r.y, r.w, r.h).to_image()
        };
        self.finish(img, None);
    }

    fn whole_shot(self: &Rc<Self>) {
        let Some(sess) = self.st.borrow_mut().session.take() else { return };
        if sess.video {
            self.close_overlay();
            let (w, h) = sess.shot.dimensions();
            self.begin_countdown(capture::Rect { x: sess.origin.0, y: sess.origin.1, w: w as i32, h: h as i32 }, None);
        } else {
            self.finish(sess.shot, None);
        }
    }

    fn pega_cor(self: &Rc<Self>) {
        let Some(c) = self.st.borrow().session.as_ref().map(|s| s.cor) else { return };
        let t = cor::texto(self.ov.get_cor_formato(), c);
        self.save_settings();
        self.close_overlay();
        self.st.borrow_mut().busy = false;
        self.mostrar();
        match sistema::copiar_texto(&t) {
            Ok(()) => self.toast_ok(&format!("Cor {t} copiada")),
            Err(e) => self.toast_err(&format!("Não foi possível copiar a cor: {e}")),
        }
    }

    fn close_overlay(&self) {
        let _ = self.ov.hide();
        self.ov.set_shot(slint::Image::default());
        self.st.borrow_mut().session = None;
    }

    fn cancel_snip(self: &Rc<Self>) {
        self.close_overlay();
        self.st.borrow_mut().busy = false;
        self.volta();
    }

    fn finish(self: &Rc<Self>, mut img: RgbaImage, traco: Option<Vec<(f32, f32)>>) {
        self.close_overlay();
        self.st.borrow_mut().busy = false;
        let s = self.st.borrow().settings.clone();
        if s.border {
            let c = Self::palette_color(self.ui.get_pen_colors(), s.border_color, 255);
            raster::contorno(&mut img, traco.as_deref(), c, s.border_size.clamp(1.0, 20.0) as u32);
        }
        self.alvo().recebe(img, true);
    }

    /// Mostra uma imagem nova para editar. `captura` = veio da tela (copia e salva sozinha).
    fn recebe(self: &Rc<Self>, img: RgbaImage, captura: bool) {
        self.larga_provisorio();
        let base = Arc::new(img);
        let (had_image, s) = {
            let mut st = self.st.borrow_mut();
            let had = st.doc.is_some();
            st.doc = Some(Doc { base: base.clone(), shapes: Vec::new() });
            st.undo.clear();
            st.redo.clear();
            st.drawing = None;
            st.text_edit = None;
            st.drag = Drag::None;
            st.sel = None;
            st.sujo = false;
            st.rev += 1;
            st.auto_salvo = None;
            st.leitura = None;
            st.trecho = None;
            (had, st.settings.clone())
        };
        self.copia_timer.stop();
        self.ui.set_has_video(false);
        self.ui.set_aparando(false);
        self.ui.set_text_editing(false);
        self.ui.set_tool(TOOL_NONE);
        self.ui.set_crop_active(false);
        self.ui.set_tema_aberto(false);
        self.ui.set_cfg_aberta(false);
        self.ui.set_palavras(ModelRc::default());
        self.muda_regua(0);
        self.ui.set_fit_mode(true);
        self.sync_all();
        self.aparece(!had_image);

        let salvar = (captura && s.auto_save).then(|| nome_livre(&s.pasta_fotos(), &nome_da_captura(), "png"));
        let copiar = captura && s.auto_copy;
        if !copiar && salvar.is_none() {
            return;
        }
        let n = COPIA.fetch_add(1, Ordering::SeqCst) + 1;
        let faz = move || {
            let copia = copiar.then(|| {
                if COPIA.load(Ordering::SeqCst) != n { Ok(()) } else { sistema::copiar_imagem((*base).clone()) }
            });
            (copia, salvar.map(|p| sistema::salvar_imagem((*base).clone(), &p).map(|_| p)))
        };
        fora(self.id, faz, |c, (copia, salvo)| {
            let mut msgs = Vec::new();
            let mut erro = false;
            match copia {
                Some(Ok(())) => msgs.push("copiada"),
                Some(Err(_)) => {
                    erro = true;
                    msgs.push("não foi copiada (outro programa está usando a área de transferência)");
                }
                None => {}
            }
            match salvo {
                Some(Ok(p)) => {
                    msgs.push("salva na pasta de capturas");
                    let mut st = c.st.borrow_mut();
                    st.auto_salvo = Some(p);
                    let limpo = !st.sujo;
                    drop(st);
                    c.ui.set_saved(limpo);
                }
                Some(Err(_)) => {
                    erro = true;
                    msgs.push("não foi salva sozinha");
                }
                None => {}
            }
            let t = format!("Captura {}", msgs.join(" e "));
            if erro { c.toast_err(&t) } else { c.toast_ok(&t) }
        });
    }

    /// Traz a janela, do tamanho do conteúdo quando ele acabou de chegar.
    fn aparece(self: &Rc<Self>, crescer: bool) {
        if self.main_hwnd().is_some() {
            if crescer {
                self.grow_window();
            }
            self.mostrar();
        } else {
            self.mostrar();
            let id = self.id;
            fluent::when_native(&self.ui, move |_| {
                if let Some(c) = janela(id) {
                    c.grow_window();
                }
            });
        }
    }

    /// Aumenta a janela compacta para caber o conteúdo (até 90% da área de trabalho).
    fn grow_window(&self) {
        let Some(h) = self.main_hwnd() else { return };
        let (iw, ih) = {
            let st = self.st.borrow();
            match &st.doc {
                Some(d) => d.base.dimensions(),
                None if st.video.is_some() => (960, 680),
                None => return,
            }
        };
        let mon = capture::monitor_of_window(h);
        let sf = self.ui.window().scale_factor();
        let max_w = mon.work.w as f32 / sf * 0.9;
        let max_h = mon.work.h as f32 / sf * 0.9;
        // Margem da imagem + vidro da janela (8 + 8), barra de cima (50), barra de status (26).
        let w = (iw as f32 / sf + 64.0 + 28.0).max(1000.0).min(max_w);
        let h_ = (ih as f32 / sf + 64.0 + 16.0 + 50.0 + 26.0 + 32.0).max(520.0).min(max_h);
        self.ui.window().set_size(slint::LogicalSize::new(w, h_));
        let x = mon.work.x + ((mon.work.w as f32 - w * sf) / 2.0) as i32;
        let y = mon.work.y + ((mon.work.h as f32 - (h_ + 32.0) * sf) / 2.0).max(0.0) as i32;
        self.ui.window().set_position(slint::PhysicalPosition::new(x, y));
    }

    // ------------------------------------------------------------ gravação de tela

    /// Mostra a moldura e a barra com a contagem 3-2-1.
    fn begin_countdown(self: &Rc<Self>, region: capture::Rect, janela: Option<isize>) {
        let mon = capture::monitor_at(region.x + region.w / 2, region.y + region.h / 2);
        // Uma janela pode passar da beirada da tela: ela é gravada inteira mesmo assim.
        let limite = if janela.is_some() { region } else { mon.rect };
        let Some(region) = record::even_region(region, limite) else {
            self.st.borrow_mut().busy = false;
            self.volta();
            self.toast_err("A área escolhida é pequena demais para gravar");
            return;
        };
        let err = fluent::tema::atual().err;
        let frame = capture::FrameWindow::show(region, 2, (err.red(), err.green(), err.blue()));
        self.bar.set_phase(0);
        self.bar.set_count(3);
        self.bar.set_paused(false);
        self.bar.set_elapsed("0:00".into());
        let _ = self.bar.show();
        fluent::when_native(&self.bar, move |bar| {
            let Some(h) = capture::hwnd_of(bar.window()) else { return };
            // No palco a barra continua visível, para dar para conferir a tela dela.
            if !sistema::em_teste() {
                capture::exclude_from_capture(h);
            }
            capture::round_corners(h);
            let size = bar.window().size();
            let (bw, bh) = (size.width as i32, size.height as i32);
            let x = (region.x + region.w / 2 - bw / 2).clamp(mon.work.x + 4, (mon.work.x + mon.work.w - bw - 4).max(mon.work.x));
            let above = region.y - bh - 12;
            let y = if above >= mon.rect.y + 4 { above } else { region.y + 12 };
            capture::place_topmost(h, x, y);
        });
        self.st.borrow_mut().rec = Rec::Countdown { region, janela, left: 3, frame };
        let me = Rc::downgrade(self);
        self.rec_timer.start(slint::TimerMode::Repeated, Duration::from_millis(1000), move || {
            if let Some(me) = me.upgrade() {
                me.tick_countdown();
            }
        });
    }

    fn tick_countdown(self: &Rc<Self>) {
        let left = {
            let mut st = self.st.borrow_mut();
            let Rec::Countdown { left, .. } = &mut st.rec else { return };
            *left -= 1;
            *left
        };
        if left > 0 {
            self.bar.set_count(left);
        } else {
            self.start_recording();
        }
    }

    fn cancel_countdown(self: &Rc<Self>) {
        self.rec_timer.stop();
        let _ = self.bar.hide();
        {
            let mut st = self.st.borrow_mut();
            st.rec = Rec::Idle;
            st.busy = false;
        }
        self.volta();
    }

    fn start_recording(self: &Rc<Self>) {
        let (region, janela, frame, s) = {
            let mut st = self.st.borrow_mut();
            match std::mem::replace(&mut st.rec, Rec::Idle) {
                Rec::Countdown { region, janela, frame, .. } => (region, janela, frame, st.settings.clone()),
                other => {
                    st.rec = other;
                    return;
                }
            }
        };
        let dir = if s.auto_save_video { s.pasta_videos() } else { settings::pasta_provisoria() };
        let path = dir.join(video::default_video_name());
        let (ctl, handle) =
            record::start(record::Params { region, path, mic: s.mic, system: s.system_audio, janela, ponteiro: s.pointer });
        self.bar.set_phase(1);
        self.st.borrow_mut().rec = Rec::Running { ctl, handle, region, janela, frame, paused: false };
        let id = self.id;
        self.rec_timer.start(slint::TimerMode::Repeated, Duration::from_millis(100), move || {
            if let Some(me) = self::janela(id) {
                me.tick_running();
            }
        });
    }

    fn tick_running(self: &Rc<Self>) {
        let (ms, done) = {
            let mut st = self.st.borrow_mut();
            match &mut st.rec {
                Rec::Running { ctl, handle, region, janela, frame, .. } => {
                    // A moldura acompanha a janela gravada.
                    if let (Some(h), Some(f)) = (*janela, frame.as_ref())
                        && let Some(r) = capture::window_rect(h).filter(|r| r != region && r.w > 1)
                    {
                        *region = r;
                        f.mover(r, 2);
                    }
                    (Some(ctl.active_ms.load(Ordering::Acquire)), handle.is_finished())
                }
                Rec::Finishing { handle } => (None, handle.is_finished()),
                _ => return,
            }
        };
        if let Some(ms) = ms {
            self.bar.set_elapsed(video::format_duration(ms as i64 * 10_000).into());
        }
        if done {
            self.finish_recording();
        }
    }

    fn pause_toggle(&self) {
        let mut st = self.st.borrow_mut();
        if let Rec::Running { ctl, paused, .. } = &mut st.rec {
            *paused = !*paused;
            ctl.state.store(if *paused { record::PAUSE } else { record::RUN }, Ordering::Release);
            self.bar.set_paused(*paused);
        }
    }

    /// Para (`discard = false`) ou descarta a gravação; a thread fecha o arquivo.
    fn stop_recording(self: &Rc<Self>, discard: bool) {
        let _ = self.bar.hide();
        let mut st = self.st.borrow_mut();
        match std::mem::replace(&mut st.rec, Rec::Idle) {
            Rec::Running { ctl, handle, .. } => {
                ctl.state.store(if discard { record::DISCARD } else { record::STOP }, Ordering::Release);
                // A moldura some aqui (sai junto com o estado anterior).
                st.rec = Rec::Finishing { handle };
            }
            outro => st.rec = outro,
        }
    }

    fn finish_recording(self: &Rc<Self>) {
        self.rec_timer.stop();
        let _ = self.bar.hide();
        let handle = {
            let mut st = self.st.borrow_mut();
            st.busy = false;
            match std::mem::replace(&mut st.rec, Rec::Idle) {
                Rec::Running { handle, .. } | Rec::Finishing { handle } => handle,
                other => {
                    st.rec = other;
                    return;
                }
            }
        };
        let result = handle.join().unwrap_or_else(|_| Err("a gravação foi interrompida".into()));
        match result {
            Ok(o) if o.discarded => {
                self.mostrar();
                self.toast("Gravação descartada");
            }
            Ok(o) => {
                let provisorio = !self.st.borrow().settings.auto_save_video;
                let c = self.alvo();
                c.show_video(o, provisorio);
                if provisorio {
                    c.toast("Gravação pronta. Ela só fica se você salvar.");
                } else {
                    c.toast_ok("Gravação salva na pasta de gravações");
                }
            }
            Err(e) => {
                self.mostrar();
                self.toast_err(&format!("Não foi possível gravar: {e}"));
            }
        }
    }

    fn show_video(self: &Rc<Self>, o: record::Outcome, provisorio: bool) {
        self.larga_provisorio();
        let dur = o.info.as_ref().map(|i| i.duration).unwrap_or(o.duration);
        let mut info = video::format_duration(dur);
        if let Some(i) = &o.info {
            info.push_str(&format!(" · {} × {}", i.width, i.height));
        }
        info.push_str(" · MP4");
        if !o.warnings.is_empty() {
            info.push_str(&format!(" · sem áudio: {}", o.warnings.join(", ")));
        }
        match o.info.as_ref().and_then(|i| i.frame.as_ref()) {
            Some(f) => self.ui.set_video_thumb(to_slint_image(f)),
            None => self.ui.set_video_thumb(slint::Image::default()),
        }
        self.ui.set_video_name(nome_de(&o.path).into());
        self.ui.set_video_info(info.into());
        self.ui.set_video_provisorio(provisorio);
        {
            let mut st = self.st.borrow_mut();
            st.doc = None;
            st.undo.clear();
            st.redo.clear();
            st.drawing = None;
            st.text_edit = None;
            st.sel = None;
            st.sujo = provisorio;
            st.video = Some(Video { path: o.path, dur, provisorio });
        }
        self.copia_timer.stop();
        self.ui.set_text_editing(false);
        self.ui.set_crop_active(false);
        self.ui.set_tool(TOOL_NONE);
        self.ui.set_aparando(false);
        self.sync_all();
        self.ui.set_has_video(true);
        self.aparece(true);
    }

    fn play_video(self: &Rc<Self>) {
        let path = self.st.borrow().video.as_ref().map(|v| v.path.clone());
        if let Some(p) = path
            && !sistema::em_teste()
            && !capture::shell_open(&p)
        {
            self.toast_err("Não há um programa para reproduzir MP4");
        }
    }

    fn open_video_folder(self: &Rc<Self>) {
        let path = self.st.borrow().video.as_ref().map(|v| v.path.clone());
        match path {
            Some(p) => sistema::mostrar_na_pasta(&p),
            None => self.abre_pasta(1),
        }
    }

    // ------------------------------------------------------------ aparar e GIF

    fn abre_aparador(self: &Rc<Self>) {
        if self.st.borrow().video.as_ref().is_none_or(|v| v.dur <= 0) {
            self.toast_err("Não foi possível ler a duração deste vídeo");
            return;
        }
        self.ui.set_corte_ini(0.0);
        self.ui.set_corte_fim(1.0);
        self.ui.set_aparando(true);
        self.corte_mexeu(true);
    }

    /// Trecho escolhido, em unidades de 100 ns.
    fn corte_trecho(&self) -> (i64, i64) {
        let d = self.st.borrow().video.as_ref().map_or(0, |v| v.dur) as f64;
        ((self.ui.get_corte_ini() as f64 * d) as i64, (self.ui.get_corte_fim() as f64 * d) as i64)
    }

    fn corte_mexeu(self: &Rc<Self>, comeco: bool) {
        let (a, b) = self.corte_trecho();
        self.ui.set_corte_texto_ini(tempo(a).into());
        self.ui.set_corte_texto_fim(tempo(b).into());
        self.ui.set_corte_texto_dura(format!("Trecho de {}", tempo(b - a)).into());
        self.ui.set_corte_passa_gif(b - a > aparar::GIF_MAX);
        self.sonda(if comeco { a } else { (b - 700_000).max(a) });
    }

    /// Mostra o quadro de `t`. Enquanto um está sendo lido, só o pedido mais novo espera.
    fn sonda(self: &Rc<Self>, t: i64) {
        let p = {
            let mut st = self.st.borrow_mut();
            if st.corte.sondando {
                st.corte.quer = Some(t);
                return;
            }
            let Some(p) = st.video.as_ref().map(|v| v.path.clone()) else { return };
            st.corte.sondando = true;
            p
        };
        let faz = move || {
            let _mf = video::MfGuard::new().ok()?;
            video::probe(&p, t).ok()?.frame
        };
        fora(self.id, faz, |c, q| {
            if let Some(q) = q {
                c.ui.set_video_thumb(to_slint_image(&q));
            }
            let quer = {
                let mut st = c.st.borrow_mut();
                st.corte.sondando = false;
                st.corte.quer.take()
            };
            if let Some(t) = quer {
                c.sonda(t);
            }
        });
    }

    fn corte_ocupa(self: &Rc<Self>) -> Arc<aparar::Andamento> {
        let an = Arc::new(aparar::Andamento::default());
        self.st.borrow_mut().corte.an = an.clone();
        self.ui.set_corte_feito(0.0);
        self.ui.set_corte_ocupado(true);
        let (id, a) = (self.id, an.clone());
        self.corte_timer.start(slint::TimerMode::Repeated, Duration::from_millis(150), move || {
            if let Some(c) = janela(id) {
                c.ui.set_corte_feito(a.feito.load(Ordering::Relaxed) as f32 / 100.0);
            }
        });
        an
    }

    fn corte_libera(self: &Rc<Self>, oque: &str, r: &Result<(), String>) {
        self.corte_timer.stop();
        self.ui.set_corte_ocupado(false);
        match r {
            Err(e) if e == aparar::CANCELADO => self.toast("Cancelado: nada foi gravado"),
            Err(e) => self.toast_err(&format!("Não foi possível {oque}: {e}")),
            Ok(()) => {}
        }
    }

    fn corte_salvar(self: &Rc<Self>) {
        let (a, b) = self.corte_trecho();
        let (origem, dir, provisorio) = {
            let st = self.st.borrow();
            let Some(v) = &st.video else { return };
            let casa = v.path.parent().filter(|_| !v.provisorio).map(Path::to_path_buf);
            (v.path.clone(), casa.unwrap_or_else(|| st.settings.pasta_videos()), v.provisorio)
        };
        let nome = origem.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let destino = nome_livre(&dir, &format!("{nome} (aparado)"), "mp4");
        let an = self.corte_ocupa();
        let faz = move || {
            aparar::aparar(&origem, &destino, a, b, &an)?;
            let _mf = video::MfGuard::new().map_err(|e| e.message())?;
            Ok::<_, String>((video::probe(&destino, 0).ok(), destino))
        };
        fora(self.id, faz, move |c, r| {
            c.corte_libera("aparar o vídeo", &r.as_ref().map(|_| ()).map_err(String::clone));
            let Ok((info, path)) = r else { return };
            let nome = nome_de(&path);
            if !provisorio {
                c.show_video(record::Outcome { path, duration: b - a, discarded: false, warnings: Vec::new(), info }, false);
            }
            // Gravação que ainda não foi salva continua na tela: a pessoa decide o que fazer com ela.
            c.toast_ok(&format!("Salvo como {nome}"));
        });
    }

    fn corte_gif(self: &Rc<Self>) {
        let (a, b) = self.corte_trecho();
        let (origem, dir, s) = {
            let st = self.st.borrow();
            let Some(v) = &st.video else { return };
            (v.path.clone(), st.settings.pasta_videos(), st.settings.clone())
        };
        let nome = format!("{}.gif", origem.file_stem().unwrap_or_default().to_string_lossy());
        let _ = std::fs::create_dir_all(&dir);
        let Some(destino) = sistema::escolhe_salvar(self.ui.window(), "Salvar como GIF", &dir, &nome, &[("GIF", &["gif"])]) else {
            return;
        };
        let fps = [10, 15, 25][s.gif_fps.clamp(0, 2) as usize];
        let an = self.corte_ocupa();
        let nome = nome_de(&destino);
        fora(self.id, move || aparar::gif(&origem, &destino, a, b, fps, s.gif_quality, &an), move |c, r| {
            c.corte_libera("criar o GIF", &r);
            if r.is_ok() {
                c.toast_ok(&format!("Salvo como {nome}"));
            }
        });
    }

    // ------------------------------------------------------------ exportação

    fn doc(&self) -> Option<Doc> {
        self.st.borrow().doc.clone()
    }

    /// Copia a imagem com as anotações. `avisa` = pedido da pessoa (não a cópia automática).
    fn copiar(self: &Rc<Self>, avisa: bool) {
        let Some(d) = self.doc() else { return };
        self.copia_timer.stop();
        let n = COPIA.fetch_add(1, Ordering::SeqCst) + 1;
        let faz = move || {
            let img = render_doc(&d);
            // Uma cópia mais nova já foi pedida: esta não pode passar por cima.
            if COPIA.load(Ordering::SeqCst) != n { Ok(()) } else { sistema::copiar_imagem(img) }
        };
        fora(self.id, faz, move |c, r| match r {
            Ok(()) if avisa => c.toast_ok("Copiado"),
            Ok(()) => {}
            Err(e) => c.toast_err(&format!("Não foi possível copiar: {e}")),
        });
    }

    fn copy(self: &Rc<Self>) {
        self.commit_text();
        self.copiar(true);
    }

    /// Salvar como. Se der certo, continua com `depois`.
    fn salvar(self: &Rc<Self>, depois: Option<Pend>) {
        self.commit_text();
        if self.st.borrow().video.is_some() {
            self.save_video_as(depois);
            return;
        }
        let Some(d) = self.doc() else { return };
        let (dir, rev) = {
            let st = self.st.borrow();
            (st.settings.pasta_fotos(), st.rev)
        };
        let _ = std::fs::create_dir_all(&dir);
        let tipos: &[(&str, &[&str])] = &[("PNG", &["png"]), ("JPEG", &["jpg", "jpeg"])];
        let nome = format!("{}.png", nome_da_captura());
        let Some(path) = sistema::escolhe_salvar(self.ui.window(), "Salvar como", &dir, &nome, tipos) else { return };
        let nome = nome_de(&path);
        fora(self.id, move || sistema::salvar_imagem(render_doc(&d), &path), move |c, r| match r {
            Ok(()) => {
                let igual = c.st.borrow().rev == rev;
                if igual {
                    c.st.borrow_mut().sujo = false;
                    c.ui.set_saved(true);
                }
                c.toast_ok(&format!("Salvo como {nome}"));
                if let Some(p) = depois {
                    c.pedir(p);
                }
            }
            Err(e) => c.toast_err(&format!("Não foi possível salvar: {e}")),
        });
    }

    fn save_video_as(self: &Rc<Self>, depois: Option<Pend>) {
        let (src, provisorio, dir) = {
            let st = self.st.borrow();
            let Some(v) = &st.video else { return };
            let dir = v.path.parent().filter(|_| !v.provisorio).map(Path::to_path_buf);
            (v.path.clone(), v.provisorio, dir.unwrap_or_else(|| st.settings.pasta_videos()))
        };
        let _ = std::fs::create_dir_all(&dir);
        let Some(dst) = sistema::escolhe_salvar(self.ui.window(), "Salvar vídeo como", &dir, &nome_de(&src), &[("Vídeo MP4", &["mp4"])])
        else {
            return;
        };
        if dst == src {
            return;
        }
        let faz = move || {
            sistema::gravar_trocando(&dst, |t| std::fs::copy(&src, t).map(|_| ()).map_err(|e| e.to_string()))?;
            if provisorio {
                let _ = std::fs::remove_file(&src);
            }
            Ok::<_, String>(dst)
        };
        fora(self.id, faz, move |c, r| match r {
            Ok(dst) => {
                let nome = nome_de(&dst);
                if provisorio {
                    let mut st = c.st.borrow_mut();
                    st.sujo = false;
                    if let Some(v) = &mut st.video {
                        v.path = dst;
                        v.provisorio = false;
                    }
                    drop(st);
                    c.ui.set_video_provisorio(false);
                    c.ui.set_video_name(nome.as_str().into());
                }
                c.toast_ok(&format!("Salvo como {nome}"));
                if let Some(p) = depois {
                    c.pedir(p);
                }
            }
            Err(e) => c.toast_err(&format!("Não foi possível salvar: {e}")),
        });
    }

    /// Passa uma cópia da imagem (já com as anotações) para outro programa.
    fn com_arquivo(self: &Rc<Self>, usa: impl FnOnce(&Rc<Ctx>, PathBuf) -> Result<(), String> + Send + 'static) {
        self.commit_text();
        let Some(d) = self.doc() else { return };
        fora(self.id, move || sistema::arquivo_temporario(render_doc(&d)), move |c, r| {
            if let Err(e) = r.and_then(|p| usa(c, p)) {
                c.toast_err(&format!("Não deu certo: {e}"));
            }
        });
    }

    fn compartilhar(self: &Rc<Self>) {
        self.commit_text();
        let (d, v) = {
            let st = self.st.borrow();
            (st.doc.clone(), st.video.as_ref().map(|v| v.path.clone()))
        };
        let faz = move || {
            let p = match (d, v) {
                (Some(d), _) => sistema::arquivo_temporario(render_doc(&d))?,
                (None, Some(p)) => p,
                _ => return Err("não há o que compartilhar".into()),
            };
            sistema::preparar_compartilhar(&p)
        };
        fora(self.id, faz, |c, r: Result<_, String>| {
            let r = r.and_then(|a| sistema::compartilhar(sistema::hwnd(c.ui.window()).ok_or("a janela não está pronta")?, a));
            if let Err(e) = r {
                c.toast_err(&format!("Não foi possível compartilhar: {e}"));
            }
        });
    }

    fn imprimir(self: &Rc<Self>) {
        self.commit_text();
        let Some(d) = self.doc() else { return };
        match sistema::imprimir(self.ui.window(), render_doc(&d), "Captura de tela") {
            Ok(true) => self.toast_ok("Enviado para a impressora"),
            Ok(false) => {}
            Err(e) => self.toast_err(&format!("Não foi possível imprimir: {e}")),
        }
    }

    // ------------------------------------------------------------ edição

    fn push_undo(st: &mut State, snapshot: Doc) {
        st.undo.push(snapshot);
        if st.undo.len() > UNDO_LIMIT {
            st.undo.remove(0);
        }
        st.redo.clear();
    }

    fn undo(self: &Rc<Self>) {
        self.cancel_text();
        self.end_crop();
        let changed_base = {
            let mut st = self.st.borrow_mut();
            let Some(cur) = st.doc.clone() else { return };
            let Some(prev) = st.undo.pop() else { return };
            let changed = !Arc::ptr_eq(&cur.base, &prev.base);
            st.doc = Some(prev);
            st.redo.push(cur);
            changed
        };
        self.after_history(changed_base);
    }

    fn redo(self: &Rc<Self>) {
        self.cancel_text();
        self.end_crop();
        let changed_base = {
            let mut st = self.st.borrow_mut();
            let Some(cur) = st.doc.clone() else { return };
            let Some(next) = st.redo.pop() else { return };
            let changed = !Arc::ptr_eq(&cur.base, &next.base);
            st.doc = Some(next);
            st.undo.push(cur);
            changed
        };
        self.after_history(changed_base);
    }

    fn after_history(self: &Rc<Self>, changed_base: bool) {
        if changed_base {
            self.sync_image();
            self.ui.set_fit_mode(true);
        }
        self.st.borrow_mut().sel = None;
        self.sync_strokes();
        self.mudou();
        if self.ui.get_tool() == TOOL_LER {
            self.ler_texto();
        }
    }

    fn palette_color(colors: ModelRc<slint::Color>, idx: i32, alpha: u8) -> [u8; 4] {
        let c = colors.row_data(idx.max(0) as usize).unwrap_or(slint::Color::from_rgb_u8(0, 0, 0));
        [c.red(), c.green(), c.blue(), alpha]
    }

    fn ink(&self, tool: i32) -> Stroke {
        let ui = &self.ui;
        let sf = ui.window().scale_factor();
        let (color, size) = if tool == TOOL_PEN {
            (Self::palette_color(ui.get_pen_colors(), ui.get_pen_color(), 255), ui.get_pen_size())
        } else {
            (Self::palette_color(ui.get_hl_colors(), ui.get_hl_color(), 110), ui.get_hl_size())
        };
        Stroke { color, width: size.round().max(1.0) * sf, points: Vec::new() }
    }

    fn new_shape(&self, x: f32, y: f32) -> Shape {
        let ui = &self.ui;
        let c = ui.global::<Cfg>();
        let sf = ui.window().scale_factor();
        let a = (c.get_forma_opacidade().clamp(10.0, 100.0) * 2.55).round() as u8;
        let color = Self::palette_color(ui.get_pen_colors(), ui.get_shape_color(), a);
        let width = ui.get_shape_size().round().max(1.0) * sf;
        let fill = c.get_forma_cheia().then(|| Self::palette_color(ui.get_pen_colors(), c.get_forma_cheia_cor(), a));
        // Sem contorno e sem preenchimento não haveria nada para ver.
        let borda = if c.get_forma_contorno() || fill.is_none() { width } else { 0.0 };
        let p = (x, y);
        match ui.get_shape_kind() {
            1 => Shape::Rect { a: p, b: p, color, width: borda, fill },
            2 => Shape::Ellipse { a: p, b: p, color, width: borda, fill },
            3 => Shape::Line { a: p, b: p, color, width, arrow: false },
            4 => Shape::Emoji { x, y, size: 8.0, ch: c.get_emoji().chars().next().unwrap_or('😀') },
            _ => Shape::Line { a: p, b: p, color, width, arrow: true },
        }
    }

    fn erase_at(&self, x: f32, y: f32, tol: f32) {
        let removed = {
            let mut st = self.st.borrow_mut();
            let Some(doc) = st.doc.as_mut() else { return };
            let before = doc.shapes.len();
            doc.shapes.retain(|s| !s.hit(x, y, tol));
            before != doc.shapes.len()
        };
        if removed {
            self.st.borrow_mut().erased = true;
            self.sync_strokes();
        }
    }

    /// Troca uma anotação por outra (ou apaga) como um passo só do desfazer.
    fn muda_selecao(&self, f: impl FnOnce(&Shape) -> Option<Shape>) {
        {
            let mut st = self.st.borrow_mut();
            let (Some(i), Some(doc)) = (st.sel, st.doc.clone()) else { return };
            let Some(s) = doc.shapes.get(i) else { return };
            let novo = f(s);
            Self::push_undo(&mut st, doc);
            let st = &mut *st;
            let Some(d) = st.doc.as_mut() else { return };
            match novo {
                Some(n) => d.shapes[i] = n,
                None => {
                    d.shapes.remove(i);
                    st.sel = None;
                }
            }
        }
        self.sync_strokes();
        self.mudou();
    }

    // ------------------------------------------------------------ régua

    fn muda_regua(&self, q: i32) {
        let esc = self.ui.get_px_tela().clamp(0.05, 50.0);
        let (w, h) = self.image_dims();
        let (w, h) = (w as f32, h as f32);
        self.st.borrow_mut().regua = match q {
            1 => Some(Regua { tipo: regua::Tipo::Regua, centro: (w / 2.0, h / 2.0), graus: 0.0, tam: (480.0 * esc).min(w * 0.9), esc }),
            2 => Some(Regua {
                tipo: regua::Tipo::Transferidor,
                centro: (w / 2.0, h / 2.0),
                graus: 0.0,
                tam: (300.0 * esc).min(w.min(h) * 0.9),
                esc,
            }),
            _ => None,
        };
        self.ui.set_regua(q);
        self.sync_regua();
    }

    fn sync_regua(&self) {
        let st = self.st.borrow();
        let Some(r) = &st.regua else { return };
        let (riscos, nums) = r.marcas();
        self.ui.set_regua_corpo(r.corpo().into());
        self.ui.set_regua_riscos(riscos.into());
        self.ui.set_regua_x(r.centro.0);
        self.ui.set_regua_y(r.centro.1);
        self.ui.set_regua_graus(r.mostrador());
        let nums: Vec<Marca> = nums.into_iter().map(|((x, y), t)| Marca { x, y, text: t.into(), ..Default::default() }).collect();
        self.ui.set_regua_nums(ModelRc::new(VecModel::from(nums)));
    }

    fn gira_regua(&self, passo: f32) {
        if let Some(r) = &mut self.st.borrow_mut().regua {
            r.gira(passo);
        }
        self.sync_regua();
    }

    // ------------------------------------------------------------ ler o texto da imagem

    fn ler_texto(self: &Rc<Self>) {
        let (d, n) = {
            let mut st = self.st.borrow_mut();
            st.leitura = None;
            st.trecho = None;
            st.leitura_n += 1;
            (st.doc.clone(), st.leitura_n)
        };
        let Some(d) = d else { return };
        self.sync_leitura();
        self.ui.set_lendo(true);
        fora(self.id, move || ocr::ler(&render_doc(&d)), move |c, r| {
            // Já saiu da leitura ou a imagem mudou.
            if c.st.borrow().leitura_n != n || c.ui.get_tool() != TOOL_LER {
                return;
            }
            c.ui.set_lendo(false);
            match r {
                Ok(l) => c.st.borrow_mut().leitura = Some(l),
                Err(e) => c.toast_err(&format!("Não foi possível ler o texto: {e}")),
            }
            c.sync_leitura();
        });
    }

    fn sync_leitura(&self) {
        let st = self.st.borrow();
        let v: Vec<Marca> = st
            .leitura
            .iter()
            .flat_map(|l| l.palavras())
            .enumerate()
            .map(|(i, p)| Marca {
                x: p.x,
                y: p.y,
                w: p.w,
                h: p.h,
                marcada: st.trecho.is_some_and(|(a, b)| (a..=b).contains(&i)),
                ..Default::default()
            })
            .collect();
        self.ui.set_palavras(ModelRc::new(VecModel::from(v)));
        self.ui.set_tem_selecao_texto(st.trecho.is_some());
    }

    fn escolhe_trecho(&self, t: Option<(usize, usize)>) {
        self.st.borrow_mut().trecho = t;
        self.sync_leitura();
    }

    fn tudo_lido(&self) {
        let n = self.st.borrow().leitura.as_ref().map_or(0, |l| l.palavras().count());
        self.escolhe_trecho((n > 0).then(|| (0, n - 1)));
    }

    fn copia_lido(self: &Rc<Self>, q: i32) {
        let r = {
            let st = self.st.borrow();
            let Some(l) = &st.leitura else { return };
            match q {
                2 => match l.tabela() {
                    Some(t) => sistema::copiar_tabela(&t).map(|_| format!("Tabela copiada: {} linhas", t.len())),
                    None => Err("não achei uma tabela aqui".into()),
                },
                1 => match st.trecho {
                    Some((a, b)) => sistema::copiar_texto(&l.trecho(a, b)).map(|_| "Trecho copiado".to_string()),
                    None => return,
                },
                _ => sistema::copiar_texto(&l.tudo()).map(|_| "Texto copiado".to_string()),
            }
        };
        // A imagem não pode voltar por cima do texto que acabou de ser copiado.
        COPIA.fetch_add(1, Ordering::SeqCst);
        self.copia_timer.stop();
        match r {
            Ok(t) => self.toast_ok(&t),
            Err(e) => self.toast_err(&format!("Não foi possível copiar: {e}")),
        }
    }

    /// Põe tarjas sobre e-mails e telefones, ou sobre o trecho escolhido.
    fn tampa(self: &Rc<Self>, sozinho: bool) {
        let (n, salvo) = {
            let mut st = self.st.borrow_mut();
            let st = &mut *st;
            let Some(l) = &st.leitura else { return };
            let v = match st.trecho {
                _ if sozinho => l.sensiveis(),
                Some((a, b)) => faixas(l, a, b),
                None => return,
            };
            if let Some(d) = st.doc.clone().filter(|_| !v.is_empty()) {
                Self::push_undo(st, d);
                if let Some(d) = &mut st.doc {
                    d.shapes.extend(v.iter().map(|&(x, y, w, h)| {
                        let f = (h * 0.15).max(2.0);
                        Shape::Redact { a: (x - f, y - f), b: (x + w + f, y + h + f) }
                    }));
                }
            }
            (v.len(), st.auto_salvo.is_some())
        };
        if n == 0 {
            self.toast("Não achei e-mails nem telefones");
            return;
        }
        self.sync_strokes();
        self.mudou();
        // Lê de novo: o que foi tampado não pode continuar disponível para copiar.
        self.ler_texto();
        let q = if n == 1 { "1 trecho tampado".to_string() } else { format!("{n} trechos tampados") };
        if salvo {
            self.toast(&format!("{q}. O arquivo salvo sozinho na pasta ainda mostra esses dados."));
        } else {
            self.toast_ok(&q);
        }
    }

    // ------------------------------------------------------------ texto

    fn start_text(&self, x: f32, y: f32) {
        let sf = self.ui.window().scale_factor();
        let (ex, ey, existing) = {
            let mut st = self.st.borrow_mut();
            let Some(doc) = st.doc.as_mut() else { return };
            let snapshot = doc.shapes.clone();
            let hit = doc.shapes.iter().rposition(|s| matches!(s, Shape::Text { .. }) && s.hit(x, y, 2.0));
            let (ex, ey, existing) = match hit.map(|i| doc.shapes.remove(i)) {
                Some(Shape::Text { x, y, text, color, size, .. }) => (x, y, Some((text, color, size))),
                _ => {
                    let size = self.ui.get_text_size().round() * sf;
                    (x, y - size * 0.7, None)
                }
            };
            st.text_edit = Some(TextEdit { x: ex, y: ey, snapshot });
            (ex, ey, existing)
        };
        match existing {
            Some((text, color, size)) => {
                self.ui.set_edit_text(text.into());
                self.ui.set_text_size((size / sf).round());
                let colors = self.ui.get_pen_colors();
                if let Some(i) = (0..colors.row_count()).find(|&i| {
                    let c = colors.row_data(i).unwrap();
                    [c.red(), c.green(), c.blue()] == [color[0], color[1], color[2]]
                }) {
                    self.ui.set_text_color(i as i32);
                }
            }
            None => self.ui.set_edit_text(SharedString::new()),
        }
        self.ui.set_edit_x(ex);
        self.ui.set_edit_y(ey);
        self.ui.set_text_editing(true);
        self.sync_strokes();
    }

    /// Conclui o texto em edição (vazio = nada ou apaga o texto que existia).
    fn commit_text(&self) {
        let Some(te) = self.st.borrow_mut().text_edit.take() else { return };
        self.ui.set_text_editing(false);
        let txt = self.ui.get_edit_text().trim().to_string();
        let sf = self.ui.window().scale_factor();
        let size = self.ui.get_text_size().round().max(1.0) * sf;
        let color = Self::palette_color(self.ui.get_pen_colors(), self.ui.get_text_color(), 255);
        let mudou = {
            let mut st = self.st.borrow_mut();
            let Some(doc) = st.doc.as_mut() else { return };
            if !txt.is_empty() {
                let (w, h) = text::measure(&txt, size);
                doc.shapes.push(Shape::Text { x: te.x, y: te.y, text: txt, color, size, w, h });
            }
            let mudou = doc.shapes != te.snapshot;
            if mudou {
                let snap = Doc { base: doc.base.clone(), shapes: te.snapshot };
                Self::push_undo(&mut st, snap);
            }
            mudou
        };
        self.sync_strokes();
        if mudou {
            self.mudou();
        }
        self.ui.invoke_focus_keys();
    }

    fn cancel_text(&self) {
        let Some(te) = self.st.borrow_mut().text_edit.take() else { return };
        self.ui.set_text_editing(false);
        if let Some(doc) = self.st.borrow_mut().doc.as_mut() {
            doc.shapes = te.snapshot;
        }
        self.sync_strokes();
        self.ui.invoke_focus_keys();
    }

    // ------------------------------------------------------------ mouse no editor

    /// Canto da anotação escolhida perto do ponto.
    fn alca(&self, x: f32, y: f32, tol: f32) -> Option<(usize, usize, Shape)> {
        let st = self.st.borrow();
        let i = st.sel?;
        let s = st.doc.as_ref()?.shapes.get(i)?;
        let c = s.caixa();
        (0..4)
            .find(|q| {
                let px = if q % 2 == 1 { c.x + c.w } else { c.x };
                let py = if *q >= 2 { c.y + c.h } else { c.y };
                (px - x).abs() <= tol && (py - y).abs() <= tol
            })
            .map(|q| (i, q, s.clone()))
    }

    fn canvas_down(&self, x: f32, y: f32, tol: f32) {
        self.st.borrow_mut().tol = tol;
        let tool = self.ui.get_tool();
        if self.st.borrow().text_edit.is_some() {
            // Clicar fora do texto conclui a edição (e não começa outro).
            self.commit_text();
            if tool == TOOL_TEXT {
                return;
            }
        }
        let (mut x, mut y) = (x, y);
        if tool != TOOL_CROP && tool != TOOL_LER {
            let larg = if tool == TOOL_PEN || tool == TOOL_HIGHLIGHTER { Some(self.ink(tool).width) } else { None };
            let mut st = self.st.borrow_mut();
            let st = &mut *st;
            st.guia = None;
            if let Some(r) = &st.regua {
                match larg.and_then(|l| r.guia((x, y), tol * 1.4).map(|g| (g, l))) {
                    Some((g, l)) => {
                        st.guia = Some(g);
                        (x, y) = r.alinha((x, y), g, l);
                    }
                    None if r.contem((x, y)) => {
                        st.drag = Drag::Regua { dx: x - r.centro.0, dy: y - r.centro.1 };
                        return;
                    }
                    None => {}
                }
            }
        }
        match tool {
            TOOL_NONE => {
                let drag = if let Some((i, canto, forma)) = self.alca(x, y, tol * 1.1) {
                    Drag::Escala { i, canto, forma }
                } else {
                    let mut st = self.st.borrow_mut();
                    let achou = st.doc.as_ref().and_then(|d| {
                        let i = d.shapes.iter().rposition(|s| s.hit(x, y, tol * 0.6))?;
                        Some((i, d.shapes[i].clone()))
                    });
                    st.sel = achou.as_ref().map(|a| a.0);
                    achou.map_or(Drag::None, |(i, forma)| Drag::Mover { i, x0: x, y0: y, forma })
                };
                {
                    let mut st = self.st.borrow_mut();
                    st.drag = drag;
                    st.andou = false;
                }
                self.sync_strokes();
            }
            TOOL_PEN | TOOL_HIGHLIGHTER | TOOL_SHAPE => {
                let shape = if tool == TOOL_SHAPE {
                    self.new_shape(x, y)
                } else {
                    let mut s = self.ink(tool);
                    s.points.push((x, y));
                    Shape::Ink(s)
                };
                let mut st = self.st.borrow_mut();
                st.drawing = Some(shape);
                st.drag = Drag::Draw;
                drop(st);
                self.sync_drawing();
            }
            TOOL_TEXT => self.start_text(x, y),
            TOOL_ERASER => {
                {
                    let mut st = self.st.borrow_mut();
                    st.erase_backup = st.doc.clone();
                    st.erased = false;
                    st.drag = Drag::Erase;
                }
                self.erase_at(x, y, tol);
            }
            TOOL_LER => {
                let de = self.st.borrow().leitura.as_ref().and_then(|l| l.perto(x, y));
                if let Some(de) = de {
                    self.st.borrow_mut().drag = Drag::Ler { de, x0: x, y0: y };
                    self.escolhe_trecho(Some((de, de)));
                }
            }
            TOOL_CROP => {
                let mut st = self.st.borrow_mut();
                let (cx, cy, cw, ch) = st.crop;
                let corners = [(cx, cy), (cx + cw, cy), (cx, cy + ch), (cx + cw, cy + ch)];
                let grab = tol * 1.6;
                let near = corners.iter().position(|&(px, py)| (px - x).abs() <= grab && (py - y).abs() <= grab);
                st.drag = if let Some(i) = near {
                    let (fx, fy) = corners[3 - i];
                    Drag::CropCorner { fx, fy }
                } else if x >= cx && x <= cx + cw && y >= cy && y <= cy + ch {
                    Drag::CropMove { dx: x - cx, dy: y - cy }
                } else {
                    Drag::CropNew { x0: x, y0: y }
                };
            }
            _ => {}
        }
    }

    /// Próximos pontos do traço: presos na beirada da régua, se ele começou nela.
    fn na_regua(&self, x: f32, y: f32) -> Vec<(f32, f32)> {
        let st = self.st.borrow();
        match (&st.regua, st.guia, &st.drawing) {
            (Some(r), Some(g), Some(Shape::Ink(s))) => r.caminho(s.points.last().copied().unwrap_or((x, y)), (x, y), g, s.width),
            _ => vec![(x, y)],
        }
    }

    fn canvas_move(&self, x: f32, y: f32) {
        let (drag, tol) = {
            let st = self.st.borrow();
            (st.drag.clone(), st.tol)
        };
        match drag {
            Drag::Draw => {
                let pts = self.na_regua(x, y);
                {
                    let mut st = self.st.borrow_mut();
                    match st.drawing.as_mut() {
                        Some(Shape::Ink(s)) => {
                            // Ignora movimentos menores que meio pixel (menos pontos, traço mais liso).
                            if let (Some(&(lx, ly)), Some(&(x, y))) = (s.points.last(), pts.last())
                                && (lx - x).abs() < 0.5
                                && (ly - y).abs() < 0.5
                            {
                                return;
                            }
                            s.points.extend(pts);
                        }
                        Some(Shape::Line { b, .. } | Shape::Rect { b, .. } | Shape::Ellipse { b, .. }) => *b = (x, y),
                        Some(Shape::Emoji { x: ex, y: ey, size, .. }) => *size = (x - *ex).max(y - *ey).max(8.0),
                        _ => return,
                    }
                }
                self.sync_drawing();
            }
            Drag::Erase => self.erase_at(x, y, tol),
            Drag::Regua { dx, dy } => {
                if let Some(r) = &mut self.st.borrow_mut().regua {
                    r.centro = (x - dx, y - dy);
                }
                self.sync_regua();
            }
            Drag::Mover { i, x0, y0, forma } => {
                if self.st.borrow().andou || (x - x0).abs() + (y - y0).abs() > tol * 0.3 {
                    self.poe(i, &forma, forma.translated(x - x0, y - y0));
                }
            }
            Drag::Escala { i, canto, forma } => {
                let c = forma.caixa();
                let (px, w) = if canto % 2 == 0 { (x, c.x + c.w - x) } else { (c.x, x - c.x) };
                let (py, h) = if canto < 2 { (y, c.y + c.h - y) } else { (c.y, y - c.y) };
                self.poe(i, &forma, forma.na_caixa(Caixa { x: px, y: py, w, h }));
            }
            Drag::Ler { de, .. } => {
                let ate = self.st.borrow().leitura.as_ref().and_then(|l| l.perto(x, y)).unwrap_or(de);
                self.escolhe_trecho(Some((de.min(ate), de.max(ate))));
            }
            Drag::CropNew { x0, y0 } => self.set_crop_from(x0, y0, x, y),
            Drag::CropCorner { fx, fy } => self.set_crop_from(fx, fy, x, y),
            Drag::CropMove { dx, dy } => {
                let (iw, ih) = self.image_dims();
                let (_, _, cw, ch) = self.st.borrow().crop;
                let nx = (x - dx).clamp(0.0, (iw as f32 - cw).max(0.0));
                let ny = (y - dy).clamp(0.0, (ih as f32 - ch).max(0.0));
                self.set_crop((nx, ny, cw, ch));
            }
            Drag::None => {}
        }
    }

    /// Anotação sendo movida ou esticada: o desfazer guarda só o estado de antes do arrasto.
    fn poe(&self, i: usize, antes: &Shape, novo: Shape) {
        {
            let mut st = self.st.borrow_mut();
            let st = &mut *st;
            if !std::mem::replace(&mut st.andou, true)
                && let Some(mut d) = st.doc.clone()
            {
                if let Some(s) = d.shapes.get_mut(i) {
                    *s = antes.clone();
                }
                Self::push_undo(st, d);
            }
            if let Some(s) = st.doc.as_mut().and_then(|d| d.shapes.get_mut(i)) {
                *s = novo;
            }
        }
        self.sync_strokes();
    }

    fn canvas_up(&self, x: f32, y: f32) {
        let pts = self.na_regua(x, y);
        let (drag, tol) = {
            let mut st = self.st.borrow_mut();
            st.guia = None;
            (std::mem::replace(&mut st.drag, Drag::None), st.tol)
        };
        match drag {
            Drag::Draw => {
                let sf = self.ui.window().scale_factor();
                let mut st = self.st.borrow_mut();
                let mut fez = false;
                if let Some(mut s) = st.drawing.take() {
                    let keep = match &mut s {
                        Shape::Ink(ink) => {
                            if ink.points.last() != pts.last() && ink.points.len() > 1 {
                                ink.points.extend(pts);
                            }
                            true
                        }
                        Shape::Line { a, b, .. } | Shape::Rect { a, b, .. } | Shape::Ellipse { a, b, .. } => {
                            *b = (x, y);
                            // Um clique sem arrastar não cria forma.
                            (a.0 - b.0).abs() + (a.1 - b.1).abs() >= 3.0
                        }
                        Shape::Emoji { x: ex, y: ey, size, .. } => {
                            // Um clique põe o emoji no tamanho de costume, no meio do ponteiro.
                            if (x - *ex).max(y - *ey) < tol {
                                *size = 48.0 * sf;
                                (*ex, *ey) = (x - *size / 2.0, y - *size / 2.0);
                            }
                            true
                        }
                        Shape::Text { .. } | Shape::Redact { .. } => false,
                    };
                    if keep && let Some(doc) = st.doc.clone() {
                        Self::push_undo(&mut st, doc);
                        if let Some(d) = &mut st.doc {
                            d.shapes.push(s);
                        }
                        fez = true;
                    }
                }
                drop(st);
                self.sync_strokes();
                if fez {
                    self.mudou();
                }
            }
            Drag::Erase => {
                let mut st = self.st.borrow_mut();
                let backup = st.erase_backup.take();
                let apagou = st.erased;
                if apagou && let Some(b) = backup {
                    Self::push_undo(&mut st, b);
                }
                drop(st);
                if apagou {
                    self.mudou();
                }
            }
            Drag::Mover { .. } | Drag::Escala { .. } => {
                if self.st.borrow().andou {
                    self.mudou();
                }
            }
            Drag::Ler { de, x0, y0 } => {
                // Um clique fora de qualquer palavra desfaz a escolha.
                let parado = (x - x0).abs() + (y - y0).abs() < tol;
                let dentro = self.st.borrow().leitura.as_ref().and_then(|l| {
                    l.palavras().nth(de).map(|p| Caixa { x: p.x, y: p.y, w: p.w, h: p.h }.contem(x0, y0, tol))
                });
                if parado && dentro != Some(true) {
                    self.escolhe_trecho(None);
                }
            }
            Drag::CropNew { x0, y0 } => {
                // Um clique sem arrastar não apaga a área atual.
                if (x - x0).abs() < 2.0 && (y - y0).abs() < 2.0 {
                    return;
                }
                self.set_crop_from(x0, y0, x, y);
            }
            _ => {}
        }
    }

    fn image_dims(&self) -> (u32, u32) {
        self.st.borrow().doc.as_ref().map(|d| d.base.dimensions()).unwrap_or((1, 1))
    }

    fn set_crop_from(&self, x0: f32, y0: f32, x1: f32, y1: f32) {
        if let Some(r) = raster::normalize_crop(x0, y0, x1, y1, self.image_dims()) {
            self.set_crop((r.x as f32, r.y as f32, r.w as f32, r.h as f32));
        }
    }

    fn set_crop(&self, c: (f32, f32, f32, f32)) {
        self.st.borrow_mut().crop = c;
        self.ui.set_crop_x(c.0);
        self.ui.set_crop_y(c.1);
        self.ui.set_crop_w(c.2);
        self.ui.set_crop_h(c.3);
    }

    fn tool_changed(self: &Rc<Self>, tool: i32) {
        if tool != TOOL_TEXT {
            self.commit_text();
        }
        if self.st.borrow_mut().sel.take().is_some() {
            self.sync_strokes();
        }
        if tool == TOOL_LER {
            self.ler_texto();
        } else {
            {
                let mut st = self.st.borrow_mut();
                st.leitura = None;
                st.trecho = None;
                st.leitura_n += 1;
            }
            self.ui.set_lendo(false);
            self.sync_leitura();
        }
        if tool == TOOL_CROP {
            let (w, h) = self.image_dims();
            self.set_crop((0.0, 0.0, w as f32, h as f32));
            self.ui.set_crop_active(true);
        } else {
            self.ui.set_crop_active(false);
        }
    }

    fn end_crop(&self) {
        if self.ui.get_crop_active() {
            self.ui.set_crop_active(false);
            self.ui.set_tool(TOOL_NONE);
        }
    }

    fn crop_apply(&self) {
        let (cx, cy, cw, ch) = self.st.borrow().crop;
        let dims = self.image_dims();
        self.end_crop();
        let Some(r) = raster::normalize_crop(cx, cy, cx + cw, cy + ch, dims) else { return };
        if (r.w, r.h) == dims {
            return;
        }
        {
            let mut st = self.st.borrow_mut();
            let Some(doc) = st.doc.clone() else { return };
            let (img, shapes) = raster::crop(&doc.base, &doc.shapes, r);
            Self::push_undo(&mut st, doc);
            st.doc = Some(Doc { base: Arc::new(img), shapes });
        }
        self.ui.set_fit_mode(true);
        self.st.borrow_mut().sel = None;
        self.sync_all();
        self.mudou();
    }

}

/// Imagens da grade de emojis: feitas uma vez só, fora da interface.
fn grade_de_emojis(c: &Rc<Ctx>) {
    thread_local! {
        static GRADE: RefCell<Option<ModelRc<EmojiView>>> = const { RefCell::new(None) };
    }
    if let Some(m) = GRADE.with_borrow(Clone::clone) {
        c.ui.global::<Cfg>().set_emojis(m);
        return;
    }
    let lado = 28.0 * c.ui.window().scale_factor();
    let faz = move || emoji::LISTA.chars().filter_map(|ch| Some((ch, emoji::imagem(ch, lado)?))).collect::<Vec<_>>();
    fora(c.id, faz, |c, v| {
        let v: Vec<EmojiView> = v.iter().map(|(ch, i)| EmojiView { ch: ch.to_string().into(), img: to_slint_image(i) }).collect();
        let m = ModelRc::new(VecModel::from(v));
        GRADE.set(Some(m.clone()));
        c.ui.global::<Cfg>().set_emojis(m);
    });
}

/// Cria mais uma janela do programa (ainda sem mostrar).
fn nova_janela() -> Result<Rc<Ctx>, slint::PlatformError> {
    let ui = App::new()?;
    fluent::maktub!(ui);
    let ov = Overlay::new()?;
    fluent::maktub!(ov);
    let bar = RecBar::new()?;
    fluent::maktub!(bar);
    let strokes = Rc::new(VecModel::<AnotView>::default());
    ui.set_strokes(ModelRc::from(strokes.clone()));
    ui.set_tem_paint(sistema::tem_paint());

    let settings = todas().first().map(|c| c.st.borrow().settings.clone()).unwrap_or_else(Settings::load);
    let ctx = Rc::new(Ctx {
        id: PROXIMA.replace(PROXIMA.get() + 1),
        ui: ui.clone_strong(),
        ov: ov.clone_strong(),
        bar: bar.clone_strong(),
        strokes,
        toast_timer: slint::Timer::default(),
        rec_timer: slint::Timer::default(),
        copia_timer: slint::Timer::default(),
        corte_timer: slint::Timer::default(),
        mostrada: Cell::new(false),
        st: RefCell::new(State {
            settings: settings.clone(),
            doc: None,
            undo: Vec::new(),
            redo: Vec::new(),
            drawing: None,
            base_rows: 0,
            erase_backup: None,
            erased: false,
            drag: Drag::None,
            tol: 4.0,
            crop: (0.0, 0.0, 0.0, 0.0),
            text_edit: None,
            session: None,
            rec: Rec::Idle,
            video: None,
            busy: false,
            voltar: false,
            sujo: false,
            rev: 0,
            pend: None,
            auto_salvo: None,
            sel: None,
            andou: false,
            regua: None,
            guia: None,
            leitura: None,
            leitura_n: 0,
            trecho: None,
            corte: Corte::default(),
        }),
    });
    ctx.aplica(&settings);

    // Os callbacks guardam referências fracas para não criar ciclos com a UI.
    macro_rules! on {
        ($comp:expr, $setter:ident, |$c:ident $(, $arg:ident)*| $body:expr) => {{
            let w = Rc::downgrade(&ctx);
            $comp.$setter(move |$($arg),*| {
                if let Some($c) = w.upgrade() {
                    $body;
                }
            });
        }};
    }

    on!(ui, on_new_snip, |c| c.pedir(Pend::Nova));
    on!(ui, on_abrir_imagem, |c| c.pedir(Pend::AbrirDialogo));
    on!(ui, on_resposta, |c, r| c.resposta(r));
    on!(ui, on_copy, |c| c.copy());
    on!(ui, on_save, |c| c.salvar(None));
    on!(ui, on_undo, |c| c.undo());
    on!(ui, on_redo, |c| c.redo());
    on!(ui, on_tool_changed, |c, t| c.tool_changed(t));
    on!(ui, on_settings_changed, |c| c.save_settings());
    on!(ui, on_crop_apply, |c| c.crop_apply());
    on!(ui, on_crop_cancel, |c| c.end_crop());
    on!(ui, on_canvas_down, |c, x, y, tol| c.canvas_down(x, y, tol));
    on!(ui, on_canvas_move, |c, x, y| c.canvas_move(x, y));
    on!(ui, on_canvas_up, |c, x, y| c.canvas_up(x, y));
    on!(ui, on_text_commit, |c| c.commit_text());
    on!(ui, on_text_cancel, |c| c.cancel_text());
    on!(ui, on_play_video, |c| c.play_video());
    on!(ui, on_save_video, |c| c.save_video_as(None));
    on!(ui, on_open_video_folder, |c| c.open_video_folder());
    on!(ui, on_no_paint, |c| c.com_arquivo(|_, p| sistema::abrir_no_paint(&p)));
    on!(ui, on_abrir_com, |c| c.com_arquivo(|c, p| sistema::abrir_com(sistema::hwnd(c.ui.window()), &p)));
    on!(ui, on_compartilhar, |c| c.compartilhar());
    on!(ui, on_imprimir, |c| c.imprimir());
    on!(ui, on_extrair_texto, |c| c.iniciar(Modo::Texto, true));
    on!(ui, on_pegar_cor, |c| c.iniciar(Modo::Cor, true));
    on!(ui, on_mudar_regua, |c, q| c.muda_regua(q));
    on!(ui, on_girar_regua, |c, g| c.gira_regua(g));
    on!(ui, on_apagar_selecao, |c| c.muda_selecao(|_| None));
    on!(ui, on_mover_selecao, |c, x, y| c.muda_selecao(|s| Some(s.translated(x, y))));
    on!(ui, on_copiar_lido, |c, q| c.copia_lido(q));
    on!(ui, on_escolher_tudo_lido, |c| c.tudo_lido());
    on!(ui, on_tampar, |c, q| c.tampa(q));
    on!(ui, on_abrir_aparador, |c| c.abre_aparador());
    on!(ui, on_corte_mexeu, |c, q| c.corte_mexeu(q));
    on!(ui, on_corte_salvar, |c| c.corte_salvar());
    on!(ui, on_corte_gif, |c| c.corte_gif());
    on!(ui, on_corte_cancelar, |c| c.st.borrow().corte.an.cancelar.store(true, Ordering::Relaxed));
    on!(ui, on_fechar_aparador, |c| c.ui.set_aparando(false));

    let cfg = ui.global::<Cfg>();
    on!(cfg, on_mudou, |c| c.save_settings());
    on!(cfg, on_mudou_atalhos, |c| c.mudou_atalhos());
    on!(cfg, on_trocar_pasta, |c, q| c.muda_pasta(q, false));
    on!(cfg, on_pasta_padrao, |c, q| c.muda_pasta(q, true));
    on!(cfg, on_abrir_pasta, |c, q| c.abre_pasta(q));

    on!(ov, on_pointer_moved, |c, x, y| c.hover(x, y));
    on!(ov, on_select_rect, |c, x, y, w, h| c.select_logical(x, y, w, h));
    on!(ov, on_pick_window, |c| c.pick_window());
    on!(ov, on_whole_screen, |c| c.whole_shot());
    on!(ov, on_cancel, |c| c.cancel_snip());
    on!(ov, on_livre_ponto, |c, x, y, i| c.livre_ponto(x, y, i));
    on!(ov, on_livre_fim, |c| c.livre_fim());
    on!(ov, on_pegar_cor, |c| c.pega_cor());
    on!(ov, on_ao_conteudo, |c| c.ao_conteudo());
    on!(ov, on_formato_cor, |c| {
        c.ov.set_cor_formato((c.ov.get_cor_formato() + 1) % 3);
        let cor = c.st.borrow().session.as_ref().map(|s| s.cor).unwrap_or_default();
        c.ov.set_cor_texto(cor::texto(c.ov.get_cor_formato(), cor).into());
    });

    on!(bar, on_pause_toggle, |c| c.pause_toggle());
    on!(bar, on_stop, |c| c.stop_recording(false));
    on!(bar, on_discard, |c| c.stop_recording(true));
    on!(bar, on_cancel, |c| c.cancel_countdown());

    let id = ctx.id;
    ui.window().on_close_requested(move || {
        // Depois deste evento: fechar pode mostrar uma pergunta ou acabar com a janela.
        slint::Timer::single_shot(Duration::ZERO, move || {
            if let Some(c) = janela(id) {
                c.pedir(Pend::Fechar);
            }
        });
        slint::CloseRequestResponse::KeepWindowShown
    });
    // A grade de emojis fica pronta logo depois, sem atrasar a abertura.
    slint::Timer::single_shot(Duration::from_millis(400), move || {
        if let Some(c) = janela(id) {
            grade_de_emojis(&c);
        }
    });
    JANELAS.with_borrow_mut(|j| j.push(ctx.clone()));
    Ok(ctx)
}

// ---------------------------------------------------------------- pedidos de fora

/// Chamado na linha do gancho de teclado: só avisa a interface.
fn atalho_apertado(p: atalho::Pedido) {
    let _ = slint::invoke_from_event_loop(move || atende(p));
}

/// Atalho global: vai direto para a seleção.
fn atende(p: atalho::Pedido) {
    let v = todas();
    // Já há uma seleção ou gravação em andamento.
    if v.iter().any(|c| c.st.borrow().busy) {
        return;
    }
    let livre = v.into_iter().find(|c| {
        let st = c.st.borrow();
        // Com mudanças por salvar a janela não é tocada: a captura abre em outra.
        !st.sujo && st.text_edit.is_none() && !(st.settings.multi_window && (st.doc.is_some() || st.video.is_some()))
    });
    if let Some(c) = livre.or_else(|| nova_janela().ok()) {
        c.iniciar(if p == atalho::Pedido::Video { Modo::Video } else { Modo::Foto }, false);
    }
}

fn arquivo_dos_argumentos(a: &[String]) -> Option<PathBuf> {
    a.iter().find(|a| !a.starts_with('-')).map(PathBuf::from).filter(|p| p.is_file())
}

/// Outra execução do programa passou a vez para esta.
fn recebe_args(a: Vec<String>) {
    if a.iter().any(|a| a == "--residente") {
        return;
    }
    let v = todas();
    if v.iter().any(|c| c.st.borrow().busy) {
        return;
    }
    let Some(c) = v.into_iter().next().or_else(|| nova_janela().ok()) else { return };
    c.mostrar();
    fluent::bring_to_front(c.ui.window());
    if let Some(p) = arquivo_dos_argumentos(&a) {
        c.pedir(Pend::Abrir(p));
    }
}

fn main() -> Result<(), slint::PlatformError> {
    capture::enable_dpi_awareness();
    if !fluent::single_instance("captura", recebe_args) {
        return Ok(());
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let s = Settings::load();
    let l = atalho::Ligados { win_shift: s.hotkeys, prtsc: s.prtsc };
    let atalhos = atalho::ajustar(l, atalho_apertado);
    std::thread::spawn(sistema::limpar_temporarios);
    if args.iter().any(|a| a == "--residente") {
        if !(s.hotkeys || s.prtsc) || atalhos.is_err() {
            return Ok(());
        }
    } else {
        let c = nova_janela()?;
        c.mostrar();
        if let Err(e) = atalhos {
            c.toast_err(&format!("Os atalhos globais não ligaram: {e}"));
        }
        if let Some(p) = arquivo_dos_argumentos(&args) {
            c.pedir(Pend::Abrir(p));
        }
    }
    // No palco, faz de conta que o atalho global foi apertado (o gancho de verdade não é ligado).
    if fluent::em_teste()
        && let Ok(t) = std::env::var("CAPTURA_TESTE_ATALHO")
    {
        slint::Timer::single_shot(Duration::from_millis(1500), move || {
            atende(if t == "video" { atalho::Pedido::Video } else { atalho::Pedido::Foto });
        });
    }
    let r = slint::run_event_loop_until_quit();
    atalho::desligar();
    JANELAS.with_borrow_mut(Vec::clear);
    // Uma captura pode estar sendo gravada ou copiada: espera terminar.
    let t = std::time::Instant::now();
    while TRABALHOS.load(Ordering::SeqCst) > 0 && t.elapsed().as_secs() < 30 {
        std::thread::sleep(Duration::from_millis(20));
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tempos_e_nomes() {
        assert_eq!(tempo(653_000_000), "1:05,3");
        assert_eq!(tempo(-5), "0:00,0");
        let d = std::env::temp_dir().join(format!("captura-nome-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(nome_livre(&d, "a", "png"), d.join("a.png"));
        std::fs::write(d.join("a.png"), b"x").unwrap();
        assert_eq!(nome_livre(&d, "a", "png"), d.join("a (2).png"));
        assert!(ler_imagem(&d.join("a.png")).is_err(), "arquivo estragado não derruba o app");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn aviso_cabe_na_caixa() {
        assert_eq!(quebra_aviso("Copiado"), ("Copiado".into(), String::new()));
        let (a, b) = quebra_aviso("Não foi possível salvar: o disco está cheio e não cabe mais nada nele por enquanto, tente outra pasta");
        assert_eq!(a, "Não foi possível salvar");
        assert!(b.lines().count() == 2 && b.lines().all(|l| l.chars().count() <= 52), "{b}");
        let (a, _) = quebra_aviso("Captura copiada para a área de transferência e salva na pasta de capturas");
        assert!(a.chars().count() <= 42, "{a}");
    }

    #[test]
    fn tarja_junta_as_palavras_da_linha() {
        let p = |x: f32, y: f32| ocr::Palavra { t: "a".into(), x, y, w: 10.0, h: 8.0 };
        let l = ocr::Leitura { linhas: vec![vec![p(0.0, 0.0), p(20.0, 0.0), p(40.0, 1.0)], vec![p(5.0, 20.0)]] };
        assert_eq!(faixas(&l, 1, 3), vec![(20.0, 0.0, 30.0, 9.0), (5.0, 20.0, 10.0, 8.0)]);
    }

    /// Tarja, emoji e texto saem queimados na imagem exportada.
    #[test]
    fn exporta_com_tudo_queimado() {
        let base = Arc::new(RgbaImage::from_pixel(200, 120, image::Rgba([250, 250, 250, 255])));
        let d = Doc {
            base,
            shapes: vec![
                Shape::Redact { a: (10.0, 10.0), b: (60.0, 30.0) },
                Shape::Emoji { x: 100.0, y: 20.0, size: 48.0, ch: '😀' },
                Shape::Rect { a: (10.0, 60.0), b: (60.0, 100.0), color: [0, 0, 255, 255], width: 0.0, fill: Some([0, 255, 0, 255]) },
            ],
        };
        let i = render_doc(&d);
        assert_eq!(i.get_pixel(30, 20).0, [0, 0, 0, 255]);
        assert_eq!(i.get_pixel(30, 80).0, [0, 255, 0, 255]);
        let e = i.get_pixel(108, 44).0;
        assert!(e[0] > 200 && e[2] < 160, "amarelo do emoji: {e:?}");
    }
}
