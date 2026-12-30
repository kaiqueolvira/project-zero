//! O visualizador: abre a foto fora da interface, cuida do zoom, da tira, das informações, da
//! animação e da apresentação.

use crate::biblioteca::{Item, Tipo, Vista, organiza, varre};
use crate::carrega::{self, Foto};
use crate::janela::{Janela, NoMenu, acerta, item, modelo, na_ui, no_fundo, pixels};
use crate::minis::Pedido;
use crate::{App, Est, InfoUi, ItemMenu, Mini, arq, exif, icones as ic, sistema};
use paint_motor::transforma::{gira90, gira180, gira270, redimensiona};
use paint_motor::{Img, Ret};
use slint::platform::Key;
use slint::{ComponentHandle, Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, Timer, TimerMode, VecModel};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::time::Duration;

/// Maior lado da imagem que vai inteira para a placa de vídeo. O resto aparece em pedaços nítidos.
const LADO_BASE: i32 = 2048;

// ------------------------------------------------------------ tarefa única em segundo plano

/// Uma thread que só faz o último pedido: o que chegou antes e não começou é esquecido.
pub struct Vaga<T>(Arc<(Mutex<(Option<T>, bool)>, Condvar)>);
impl<T: Send + 'static> Vaga<T> {
    pub fn nova(nome: &str, f: impl Fn(T) + Send + 'static) -> Vaga<T> {
        let v = Arc::new((Mutex::new((None, false)), Condvar::new()));
        let w = v.clone();
        let _ = std::thread::Builder::new().name(nome.into()).spawn(move || {
            loop {
                let t: T = {
                    let mut g = w.0.lock().unwrap_or_else(|e| e.into_inner());
                    loop {
                        if g.1 {
                            return;
                        }
                        if let Some(t) = g.0.take() {
                            break t;
                        }
                        g = w.1.wait(g).unwrap_or_else(|e| e.into_inner());
                    }
                };
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(t)));
            }
        });
        Vaga(v)
    }
    pub fn pede(&self, t: T) {
        self.0.0.lock().unwrap_or_else(|e| e.into_inner()).0 = Some(t);
        self.0.1.notify_one();
    }
}
impl<T> Drop for Vaga<T> {
    fn drop(&mut self) {
        self.0.0.lock().unwrap_or_else(|e| e.into_inner()).1 = true;
        self.0.1.notify_one();
    }
}

// ------------------------------------------------------------ câmera

/// Onde a foto está no palco. `zoom` = px da tela por px da foto (1 = tamanho real).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// Palco em px lógicos.
    pub palco: (f32, f32),
    pub img: (i32, i32),
    pub escala: f32,
    pub zoom: f32,
    pub x: f32,
    pub y: f32,
    pub ajustada: bool,
}
const ZOOM_MAX: f32 = 30.;

impl Camera {
    fn ajuste(&self) -> f32 {
        let (w, h) = (self.img.0.max(1) as f32, self.img.1.max(1) as f32);
        // Foto pequena não é esticada: aparece no tamanho real, como no original.
        (self.palco.0 * self.escala / w).min(self.palco.1 * self.escala / h).clamp(0.0005, 1.)
    }
    fn minimo(&self) -> f32 {
        self.ajuste().min(0.1)
    }
    pub fn tamanho(&self) -> (f32, f32) {
        let k = self.zoom / self.escala;
        (self.img.0 as f32 * k, self.img.1 as f32 * k)
    }
    pub fn ajusta(&mut self) {
        self.ajustada = true;
        self.zoom = self.ajuste();
        self.limita();
    }
    /// Muda o zoom sem tirar do lugar o ponto da foto que está em (px, py).
    pub fn zoom_em(&mut self, z: f32, px: f32, py: f32) {
        let z = z.clamp(self.minimo(), ZOOM_MAX);
        let k = z / self.zoom;
        self.x = px - (px - self.x) * k;
        self.y = py - (py - self.y) * k;
        self.zoom = z;
        self.ajustada = (z / self.ajuste() - 1.).abs() < 0.001;
        self.limita();
    }
    pub fn arrasta(&mut self, dx: f32, dy: f32) {
        self.x += dx;
        self.y += dy;
        self.limita();
    }
    /// Centraliza o que cabe e não deixa sobrar borda no que não cabe.
    fn limita(&mut self) {
        let (w, h) = self.tamanho();
        let f = |v: f32, t: f32, p: f32| if t <= p { (p - t) / 2. } else { v.clamp(p - t, 0.) };
        self.x = f(self.x, w, self.palco.0);
        self.y = f(self.y, h, self.palco.1);
    }
    pub fn arrastavel(&self) -> bool {
        let (w, h) = self.tamanho();
        w > self.palco.0 + 0.5 || h > self.palco.1 + 0.5
    }
    /// Pedaço da foto (px) que aparece.
    pub fn visivel(&self) -> Ret {
        let k = self.zoom / self.escala;
        let x0 = ((-self.x / k).floor() as i32).clamp(0, self.img.0);
        let y0 = ((-self.y / k).floor() as i32).clamp(0, self.img.1);
        let x1 = (((self.palco.0 - self.x) / k).ceil() as i32).clamp(x0, self.img.0);
        let y1 = (((self.palco.1 - self.y) / k).ceil() as i32).clamp(y0, self.img.1);
        Ret::novo(x0, y0, x1 - x0, y1 - y0)
    }
    /// Slider de 0 a 100, em escala logarítmica.
    pub fn pos(&self) -> f32 {
        let m = self.minimo();
        ((self.zoom / m).ln() / (ZOOM_MAX / m).ln() * 100.).clamp(0., 100.)
    }
    pub fn de_pos(&self, p: f32) -> f32 {
        let m = self.minimo();
        m * (ZOOM_MAX / m).powf(p.clamp(0., 100.) / 100.)
    }
}

// ------------------------------------------------------------ estado

/// A foto como está na tela: a aberta ou uma girada (só na tela).
#[derive(Clone)]
pub enum Mostrada {
    Original(Arc<Foto>),
    Girada(Arc<Img>),
}
impl Deref for Mostrada {
    type Target = Img;
    fn deref(&self) -> &Img {
        match self {
            Mostrada::Original(f) => &f.img,
            Mostrada::Girada(i) => i,
        }
    }
}

struct Abrir {
    vez: u64,
    caminho: Arc<Path>,
    video: bool,
}
struct Nitida {
    vez: u64,
    img: Mostrada,
    r: Ret,
    zoom: f32,
}
type Quadro = (SharedPixelBuffer<Rgba8Pixel>, Duration);

pub struct Visor {
    pub lista: Vec<Item>,
    pub pos: usize,
    pub foto: Option<Arc<Foto>>,
    pub mostrada: Option<Mostrada>,
    pub quartos: u8,
    pub cam: Camera,
    /// Maior lado da imagem que está na placa de vídeo.
    base: i32,
    vez: Arc<AtomicU64>,
    abridor: Vaga<Abrir>,
    afiador: Vaga<Nitida>,
    nitida: Option<Ret>,
    espera_nitida: Timer,
    pega: Option<(f32, f32)>,
    tira: Rc<VecModel<Mini>>,
    pedidos: Vec<(Pedido, i32)>,
    anima: Timer,
    giro_anima: Arc<AtomicU8>,
    erro: bool,
    // apresentação
    slides: Option<Vec<usize>>,
    n_slide: usize,
    pausada: bool,
    relogio: Timer,
    info: bool,
    roda_zoom: bool,
    favorita: bool,
}

impl Visor {
    pub fn novo() -> Visor {
        Visor {
            lista: vec![],
            pos: 0,
            foto: None,
            mostrada: None,
            quartos: 0,
            cam: Camera { palco: (800., 600.), img: (1, 1), escala: 1., zoom: 1., x: 0., y: 0., ajustada: true },
            base: 0,
            vez: Arc::default(),
            abridor: Vaga::nova("abre", |p: Abrir| {
                let _com = sistema::Com::novo();
                if p.video {
                    let q = sistema::quadro_de_video(&p.caminho, 1280).map(|i| ((i.w, i.h), pixels(&i)));
                    return na_ui(move |j| j.abriu_video(p.vez, q));
                }
                // Um arquivo estragado que derrube um decodificador vira erro na tela.
                let r = std::panic::catch_unwind(|| carrega::abre(&p.caminho)).unwrap_or_else(|_| Err("O arquivo está danificado.".into()));
                let r = r.map(|f| (pixels(&carrega::cabe(&f.img, LADO_BASE)), Arc::new(f)));
                na_ui(move |j| j.abriu(p.vez, r));
            }),
            afiador: Vaga::nova("nitida", |p: Nitida| {
                let c = p.img.recorte(p.r);
                let c = if p.zoom < 1. {
                    let t = |v: i32| ((v as f32 * p.zoom).round() as i32).max(1);
                    redimensiona(&c, t(c.w), t(c.h), true)
                } else {
                    c
                };
                let b = pixels(&c);
                na_ui(move |j| j.chegou_nitida(p.vez, p.r, b));
            }),
            nitida: None,
            espera_nitida: Timer::default(),
            pega: None,
            tira: Rc::default(),
            pedidos: vec![],
            anima: Timer::default(),
            giro_anima: Arc::default(),
            erro: false,
            slides: None,
            n_slide: 0,
            pausada: false,
            relogio: Timer::default(),
            info: false,
            roda_zoom: true,
            favorita: false,
        }
    }
    pub fn atual(&self) -> Option<&Item> {
        self.lista.get(self.pos)
    }
    pub fn renomeou(&mut self, de: &Path, para: &Path) {
        // A foto aberta guarda o caminho para salvar por cima e sugerir a cópia.
        if let Some(f) = self.foto.as_mut().filter(|f| f.caminho == de)
            && let Some(f) = Arc::get_mut(f)
        {
            f.caminho = para.into();
        }
    }
    pub fn chegou_mini(&mut self, p: &Pedido, foto: Option<Image>) {
        let Some(foto) = foto else { return };
        for (n, (q, _)) in self.pedidos.iter().enumerate() {
            if q == p
                && let Some(mut m) = self.tira.row_data(n)
            {
                (m.foto, m.tem) = (foto, true);
                self.tira.set_row_data(n, m);
                return;
            }
        }
    }
    pub fn menu(&self) -> Vec<ItemMenu> {
        let video = self.atual().is_some_and(|i| i.video);
        let tem = self.mostrada.is_some() && !video;
        let mut v = vec![item("abrir", ic::IMAGE, "Abrir outra foto…", "Ctrl+O")];
        if video {
            v.push(item("abrir-video", ic::VIDEO, "Abrir no Media Player", "Enter"));
        }
        v.extend([
            item("editar", ic::PENCIL_SIMPLE, "Editar", "Ctrl+E").se(tem),
            item("girar", ic::ARROW_CLOCKWISE, "Girar", "Ctrl+R").se(tem),
            item("salvar-copia", ic::FLOPPY_DISK, "Salvar uma cópia…", "Ctrl+S").se(tem),
            item("redim", ic::RESIZE, "Redimensionar…", "").se(tem),
            item("copiar", ic::COPY, "Copiar imagem", "Ctrl+C").linha().se(tem),
            item("copiar-caminho", ic::LINK, "Copiar caminho", "Ctrl+Shift+C"),
            item("compartilhar", ic::SHARE_NETWORK, "Compartilhar…", ""),
            item("imprimir", ic::PRINTER, "Imprimir…", "Ctrl+P").se(tem),
            item("fundo", ic::DESKTOP, "Usar como tela de fundo…", "").se(tem),
            item("mostrar", ic::FOLDER_OPEN, "Mostrar na pasta", "").linha(),
            item("renomear", ic::TEXT_T, "Renomear…", "F2"),
            item("favorito", ic::HEART, "Favorita", "").marcado(self.favorita),
            item("info", ic::INFO, "Informações", "Alt+Enter").marcado(self.info),
            item("slides", ic::SLIDESHOW, "Apresentação", "F5").linha(),
            item("cheia", ic::CORNERS_OUT, "Tela cheia", "F11"),
            item("roda", ic::RULER, "Zoom com a roda do mouse", "").marcado(self.roda_zoom),
            item("lixeira", ic::TRASH, "Mandar para a Lixeira…", "Del").linha().perigo(),
        ]);
        v
    }
    /// Posições das miniaturas da tira em volta da atual.
    fn janela_tira(&self) -> std::ops::Range<usize> {
        let cabem = ((self.cam.palco.0 / 65.) as usize).clamp(3, 41);
        faixa(self.pos, self.lista.len(), cabem)
    }
}

/// `n` posições em volta de `pos`, sem sair da lista.
fn faixa(pos: usize, total: usize, n: usize) -> std::ops::Range<usize> {
    let ini = pos.saturating_sub(n / 2).min(total.saturating_sub(n));
    ini..(ini + n).min(total)
}

/// Embaralha 0..n começando por `primeiro`.
fn embaralha(mut v: Vec<usize>, primeiro: usize, semente: u64) -> Vec<usize> {
    let mut s = semente | 1;
    for i in (1..v.len()).rev() {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        v.swap(i, (s % (i as u64 + 1)) as usize);
    }
    if let Some(p) = v.iter().position(|x| *x == primeiro) {
        v.swap(0, p);
    }
    v
}

fn gira(i: &Img, q: u8) -> Img {
    match q % 4 {
        1 => gira90(i),
        2 => gira180(i),
        3 => gira270(i),
        _ => i.clone(),
    }
}

/// As linhas do painel de informações.
pub fn informacoes(i: &Item, f: Option<&Foto>) -> Vec<InfoUi> {
    let mut v: Vec<InfoUi> = vec![];
    let mut p = |icone: &str, nome: &str, valor: String| {
        if !valor.trim().is_empty() {
            v.push(InfoUi { icone: icone.into(), nome: nome.into(), valor: valor.into() });
        }
    };
    p(ic::FILE, "Nome", i.nome());
    let local = |s: i64| chrono::DateTime::from_timestamp(s, 0).unwrap_or_default().with_timezone(&chrono::Local).format("%d/%m/%Y %H:%M").to_string();
    let e = f.and_then(|f| f.exif.as_deref()).and_then(exif::le).unwrap_or_default();
    match e.data {
        Some(d) => p(ic::CALENDAR, "Tirada em", d.format("%d/%m/%Y %H:%M:%S").to_string()),
        None => p(ic::CALENDAR, "Data", format!("{} (do arquivo)", local(i.mudou))),
    }
    if let Some(f) = f {
        let mp = f.img.w as f64 * f.img.h as f64 / 1e6;
        p(ic::RULER, "Dimensões", format!("{} × {} px{}", f.img.w, f.img.h, if mp >= 0.1 { format!(" ({} MP)", exif::num(mp, 1)) } else { String::new() }));
    }
    p(ic::HARD_DRIVE, "Tamanho", arq::tamanho_txt(i.tamanho));
    if let Some(k) = f.and_then(|f| f.formato) {
        p(ic::IMAGE, "Formato", format!("{}{}", k.nome(), if f.is_some_and(|f| f.animada) { ", animado" } else { "" }));
    }
    // Muitas câmeras repetem a marca no modelo.
    let camera = if e.modelo.to_lowercase().starts_with(&e.marca.to_lowercase()) { e.modelo.clone() } else { format!("{} {}", e.marca, e.modelo) };
    p(ic::CAMERA, "Câmera", camera);
    p(ic::APERTURE, "Lente", e.lente.clone());
    let mut tiro = vec![];
    if let Some(a) = e.abertura {
        tiro.push(format!("f/{}", exif::num(a, 1)));
    }
    if let Some(x) = e.exposicao {
        tiro.push(exif::exposicao_txt(x));
    }
    if let Some(x) = e.iso {
        tiro.push(format!("ISO {x}"));
    }
    if let Some(x) = e.focal {
        tiro.push(format!("{} mm", exif::num(x, 1)));
    }
    if let Some(x) = e.focal35 {
        tiro.push(format!("equivale a {x} mm"));
    }
    if let Some(x) = e.compensacao.filter(|x| *x != 0.) {
        tiro.push(format!("{}{} EV", if x > 0. { "+" } else { "" }, exif::num(x, 1)));
    }
    p(ic::APERTURE, "Exposição", tiro.join(", "));
    if let Some(x) = e.flash {
        p(ic::LIGHTNING, "Flash", if x { "Disparou".into() } else { "Não disparou".into() });
    }
    if let Some((la, lo)) = e.gps {
        let alt = e.altitude.map_or(String::new(), |a| format!(", {} m", exif::num(a, 0)));
        p(ic::MAP_PIN, "Local (só os números)", format!("{la:.6}, {lo:.6}{alt}"));
    }
    p(ic::USER, "Autor", e.autor.clone());
    p(ic::NOTE, "Descrição", e.descricao.clone());
    p(ic::NOTE, "Programa", e.programa.clone());
    p(ic::FOLDER, "Pasta", i.caminho.parent().map(|p| p.display().to_string()).unwrap_or_default());
    v
}

impl Janela {
    pub fn liga_visor(&self, ui: &App) {
        let g = ui.global::<Est>();
        g.set_tira(ModelRc::from(self.st.borrow().v.tira.clone()));
        {
            let mut s = self.st.borrow_mut();
            let s = &mut *s;
            (s.v.info, s.v.roda_zoom) = (s.prefs.info, s.prefs.roda_zoom);
        }
        let j = self.clone();
        g.on_palco(move |w, h| {
            if w < 8. || h < 8. {
                return;
            }
            {
                let e = j.escala();
                let c = &mut j.st.borrow_mut().v.cam;
                if c.palco == (w, h) && c.escala == e {
                    return;
                }
                (c.palco, c.escala) = ((w, h), e);
                if c.ajustada { c.ajusta() } else { c.arrasta(0., 0.) }
            }
            j.mostra_foto();
            j.mostra_tira();
        });
        let j = self.clone();
        g.on_roda(move |d, ctrl, x, y| {
            let zoom = j.st.borrow().v.roda_zoom != ctrl;
            if !zoom {
                if d != 0. {
                    j.passa(if d < 0. { 1 } else { -1 });
                }
                return;
            }
            j.zoom(|c| c.zoom_em(c.zoom * 1.0025f32.powf(d.clamp(-240., 240.)), x, y));
        });
        let j = self.clone();
        g.on_arrasta(move |fase, x, y| {
            let mexeu = {
                let mut s = j.st.borrow_mut();
                let v = &mut s.v;
                match (fase, v.pega) {
                    (0, _) => {
                        v.pega = Some((x, y));
                        false
                    }
                    (1, Some((px, py))) if v.cam.arrastavel() => {
                        v.pega = Some((x, y));
                        v.cam.arrasta(x - px, y - py);
                        true
                    }
                    (2, _) => {
                        v.pega = None;
                        false
                    }
                    _ => false,
                }
            };
            if mexeu {
                j.mostra_foto();
            }
            if fase == 0 {
                j.foca();
            }
        });
        let j = self.clone();
        g.on_duplo(move |x, y| {
            if j.st.borrow().v.atual().is_some_and(|i| i.video) {
                return;
            }
            j.zoom(|c| if c.ajustada && c.zoom < 1. { c.zoom_em(1., x, y) } else if c.ajustada { c.zoom_em(2., x, y) } else { c.ajusta() });
        });
        let j = self.clone();
        g.on_zoom_para(move |p| j.zoom_meio(|c| c.de_pos(p)));
        let j = self.clone();
        g.on_ir(move |p| j.vai(p as usize));
        let j = self.clone();
        g.on_direito_foto(move |x, y| j.comando(&format!("menu-foto:{x}:{y}")));
    }

    // ------------------------------------------------------------ abrir

    /// Abre um arquivo e, em seguida, lista os outros da mesma pasta (sem entrar nas de dentro).
    pub fn abre(&self, p: PathBuf) {
        let p = std::path::absolute(&p).unwrap_or(p);
        if p.is_dir() {
            return self.poe_pasta(&p);
        }
        if !arq::aceita(&p) {
            return self.erro("Não deu para abrir", &format!("“{}” não é uma foto ou vídeo que o app conheça.", arq::nome(&p)));
        }
        let Some(i) = Item::de(&p) else {
            return self.erro("Não deu para abrir", "O arquivo não existe mais ou não pode ser lido.");
        };
        let c = i.caminho.clone();
        self.abre_lista(vec![i], 0);
        let Some(pasta) = p.parent().map(Path::to_path_buf) else { return };
        no_fundo(move || {
            let v = varre(&[pasta], false, |_| true);
            let ordem = Vista { ordem: crate::biblioteca::Ordem::Nome, crescente: true, grupo: crate::biblioteca::Grupo::Nenhum, tipo: Tipo::Tudo, ..Default::default() };
            let s = organiza(&v, &ordem, &Default::default());
            let v: Vec<Item> = s.iter().flat_map(|s| &s.itens).map(|k| v[*k as usize].clone()).collect();
            na_ui(move |j| {
                {
                    let mut s = j.st.borrow_mut();
                    if s.v.lista.len() != 1 || s.v.lista[0].caminho != c {
                        return;
                    }
                    let Some(pos) = v.iter().position(|i| arq::mesmo(&i.caminho, &c)) else { return };
                    (s.v.lista, s.v.pos) = (v, pos);
                }
                j.mostra_nome();
                j.mostra_tira();
            });
        });
    }
    pub fn abre_lista(&self, lista: Vec<Item>, pos: usize) {
        {
            let mut s = self.st.borrow_mut();
            (s.v.lista, s.v.pos) = (lista, pos);
        }
        self.est(|g| g.set_tela(1));
        self.carrega();
        self.foca();
    }
    fn vai(&self, pos: usize) {
        {
            let mut s = self.st.borrow_mut();
            if pos >= s.v.lista.len() || pos == s.v.pos {
                return;
            }
            s.v.pos = pos;
        }
        self.carrega();
    }
    pub fn passa(&self, d: i32) {
        if self.st.borrow().v.slides.is_some() {
            return self.anda_slide(d);
        }
        let p = self.st.borrow().v.pos as i32 + d;
        if p >= 0 {
            self.vai(p as usize);
        }
    }
    /// Pede a foto da posição atual e mostra a miniatura enquanto ela não chega.
    pub fn carrega(&self) {
        let lado = self.lado_mini();
        let Some((it, espera)) = ({
            let mut s = self.st.borrow_mut();
            let s = &mut *s;
            let vez = s.v.vez.fetch_add(1, Ordering::SeqCst) + 1;
            s.v.anima.stop();
            s.v.espera_nitida.stop();
            s.v.relogio.stop();
            (s.v.foto, s.v.mostrada, s.v.nitida, s.v.quartos, s.v.erro, s.v.pega) = (None, None, None, 0, false, None);
            s.v.giro_anima.store(0, Ordering::Relaxed);
            s.v.atual().cloned().map(|i| {
                s.v.abridor.pede(Abrir { vez, caminho: i.caminho.clone(), video: i.video });
                // Foto pequena abre na hora: a miniatura só faria a imagem pular de tamanho.
                let m = s.g.mem.qualquer(&i.caminho).filter(|m| i.video || i.tamanho > 30_000 && m.size().width.max(m.size().height) as i32 >= lado);
                (i, m)
            })
        }) else {
            return;
        };
        if let Some(m) = &espera {
            let t = m.size();
            let mut s = self.st.borrow_mut();
            let k = 4000. / t.width.max(t.height).max(1) as f32;
            s.v.cam.img = ((t.width as f32 * k) as i32, (t.height as f32 * k) as i32);
            s.v.base = t.width.max(t.height) as i32;
            s.v.cam.ajusta();
        }
        self.est(|g| {
            g.set_erro("".into());
            // Na apresentação, a foto anterior fica até a próxima estar pronta: sem piscar preto.
            let fica = espera.is_none() && !it.video && g.get_slides() && g.get_tem_foto();
            g.set_abrindo(!fica);
            g.set_video(it.video);
            g.set_girada(false);
            g.set_tem_nitida(false);
            g.set_nitida(Image::default());
            if !fica {
                g.set_tem_foto(espera.is_some());
                g.set_foto(espera.unwrap_or_default());
            }
        });
        self.mostra_nome();
        self.mostra_foto();
        self.mostra_tira();
        self.mostra_info();
    }
    fn desta_vez(&self, vez: u64) -> bool {
        self.st.borrow().v.vez.load(Ordering::SeqCst) == vez
    }
    fn abriu(&self, vez: u64, r: Result<(SharedPixelBuffer<Rgba8Pixel>, Arc<Foto>), String>) {
        if !self.desta_vez(vez) {
            return;
        }
        let mut animada = false;
        match r {
            Err(e) => {
                self.st.borrow_mut().v.erro = true;
                self.est(|g| {
                    g.set_erro(e.into());
                    g.set_tem_foto(false);
                });
            }
            Ok((b, f)) => {
                animada = f.animada;
                {
                    let mut s = self.st.borrow_mut();
                    let v = &mut s.v;
                    v.cam.img = (f.img.w, f.img.h);
                    v.base = f.img.w.max(f.img.h).min(LADO_BASE);
                    v.cam.ajusta();
                    v.mostrada = Some(Mostrada::Original(f.clone()));
                    v.foto = Some(f);
                }
                self.est(|g| {
                    g.set_foto(Image::from_rgba8(b));
                    g.set_tem_foto(true);
                });
            }
        }
        self.est(|g| g.set_abrindo(false));
        self.mostra_foto();
        self.mostra_info();
        if animada {
            self.anima(vez);
        }
        self.arma_slide();
    }
    fn abriu_video(&self, vez: u64, q: Option<((i32, i32), SharedPixelBuffer<Rgba8Pixel>)>) {
        if !self.desta_vez(vez) {
            return;
        }
        if let Some((t, b)) = q {
            let mut s = self.st.borrow_mut();
            (s.v.cam.img, s.v.base) = (t, t.0.max(t.1));
            s.v.cam.ajusta();
            self.est(|g| {
                g.set_foto(Image::from_rgba8(b));
                g.set_tem_foto(true);
            });
        }
        self.est(|g| g.set_abrindo(false));
        self.mostra_foto();
        self.mostra_info();
    }

    /// GIF e WebP animados: uma thread decodifica dois quadros à frente e a interface troca.
    fn anima(&self, vez: u64) {
        let (p, atual, giro) = {
            let s = self.st.borrow();
            let Some(f) = &s.v.foto else { return };
            (f.caminho.clone(), s.v.vez.clone(), s.v.giro_anima.clone())
        };
        let (tx, rx) = mpsc::sync_channel::<Quadro>(2);
        no_fundo(move || {
            carrega::anima(&p, 1600, |i, d| {
                let i = match giro.load(Ordering::Relaxed) {
                    0 => i,
                    q => gira(&i, q),
                };
                atual.load(Ordering::SeqCst) == vez && tx.send((pixels(&i), d)).is_ok()
            });
        });
        self.proximo_quadro(vez, Rc::new(rx), Duration::ZERO);
    }
    fn proximo_quadro(&self, vez: u64, rx: Rc<mpsc::Receiver<Quadro>>, d: Duration) {
        let j = self.clone();
        self.st.borrow().v.anima.start(TimerMode::SingleShot, d, move || {
            // Na edição a animação fica parada (e a thread espera, sem gastar nada).
            let d = if j.tela() != 1 {
                Duration::from_millis(300)
            } else {
                match rx.try_recv() {
                    Ok((b, d)) => {
                        j.est(|g| g.set_foto(Image::from_rgba8(b)));
                        d
                    }
                    Err(mpsc::TryRecvError::Empty) => Duration::from_millis(8),
                    Err(_) => return,
                }
            };
            if j.desta_vez(vez) {
                j.proximo_quadro(vez, rx.clone(), d);
            }
        });
    }

    // ------------------------------------------------------------ na tela

    pub fn mostra_nome(&self) {
        let mut s = self.st.borrow_mut();
        let s = &mut *s;
        s.v.favorita = s.v.atual().is_some_and(|i| s.prefs.favoritos.contains(&*i.caminho));
        let (n, total) = (s.v.pos, s.v.lista.len());
        let nome = s.v.atual().map(|i| i.nome()).unwrap_or_default();
        let gira = s.v.slides.is_some();
        self.est(|g| {
            g.set_nome(nome.into());
            g.set_posicao(if total > 1 { format!("{} de {total}", n + 1).into() } else { "".into() });
            g.set_favorita(s.v.favorita);
            g.set_tem_ant(n > 0 && !gira);
            g.set_tem_prox(n + 1 < total && !gira);
        });
    }
    pub fn mostra_info(&self) {
        let s = self.st.borrow();
        let Some(i) = s.v.atual() else { return };
        let v = informacoes(i, s.v.foto.as_deref());
        let t = s.v.foto.as_ref().map_or(String::new(), |f| format!("{} × {} px · ", f.img.w, f.img.h)) + &arq::tamanho_txt(i.tamanho);
        self.est(|g| {
            g.set_info(modelo(v));
            g.set_ver_info(s.v.info);
            if g.get_tela() == 1 {
                g.set_tam_saida(t.into());
            }
        });
    }
    /// Lugar da foto e do pedaço nítido; pede um pedaço novo quando a tela sossega.
    pub fn mostra_foto(&self) {
        let precisa = {
            let s = self.st.borrow();
            let c = &s.v.cam;
            let (w, h) = c.tamanho();
            let k = c.zoom / c.escala;
            self.est(|g| {
                g.set_f_x(c.x);
                g.set_f_y(c.y);
                g.set_f_w(w);
                g.set_f_h(h);
                g.set_zoom(format!("{}%", exif::num((c.zoom * 100.) as f64, if c.zoom < 0.1 { 1 } else { 0 })).into());
                g.set_zoom_pos(c.pos());
                g.set_ajustada(c.ajustada);
                g.set_arrastavel(c.arrastavel());
                if let Some(r) = s.v.nitida {
                    g.set_n_x(c.x + r.x0 as f32 * k);
                    g.set_n_y(c.y + r.y0 as f32 * k);
                    g.set_n_w(r.w() as f32 * k);
                    g.set_n_h(r.h() as f32 * k);
                }
            });
            // Escala da imagem que já está na placa: falta nitidez se a tela pede mais, ou se
            // reduz tanto que serrilha.
            let b = s.v.base as f32 / c.img.0.max(c.img.1).max(1) as f32;
            s.v.mostrada.is_some() && !s.v.foto.as_ref().is_some_and(|f| f.animada) && (b < 1. && c.zoom > b * 1.02 || c.zoom < b * 0.7)
        };
        let s = self.st.borrow();
        if !precisa {
            s.v.espera_nitida.stop();
            return;
        }
        let j = self.clone();
        s.v.espera_nitida.start(TimerMode::SingleShot, Duration::from_millis(140), move || {
            let s = j.st.borrow();
            let Some(m) = &s.v.mostrada else { return };
            let r = s.v.cam.visivel();
            if r.w() > 0 && r.h() > 0 {
                s.v.afiador.pede(Nitida { vez: s.v.vez.load(Ordering::SeqCst), img: m.clone(), r, zoom: s.v.cam.zoom });
            }
        });
    }
    fn chegou_nitida(&self, vez: u64, r: Ret, b: SharedPixelBuffer<Rgba8Pixel>) {
        if !self.desta_vez(vez) {
            return;
        }
        {
            let mut s = self.st.borrow_mut();
            s.v.nitida = Some(r);
            let c = s.v.cam;
            let k = c.zoom / c.escala;
            self.est(|g| {
                g.set_nitida(Image::from_rgba8(b));
                g.set_n_x(c.x + r.x0 as f32 * k);
                g.set_n_y(c.y + r.y0 as f32 * k);
                g.set_n_w(r.w() as f32 * k);
                g.set_n_h(r.h() as f32 * k);
                g.set_tem_nitida(true);
            });
        }
    }
    pub fn mostra_tira(&self) {
        let lado = self.lado_mini();
        let mut s = self.st.borrow_mut();
        let s = &mut *s;
        let mut faltam = vec![];
        let (mut v, mut pedidos) = (vec![], vec![]);
        for n in s.v.janela_tira() {
            let i = &s.v.lista[n];
            let p = Janela::pedido(i, lado);
            let m = if i.na_nuvem { Some(None) } else { s.g.mem.pega(&p) };
            if m.is_none() {
                faltam.push((n.abs_diff(s.v.pos), p.clone()));
            }
            let foto = m.flatten();
            v.push(Mini { tem: foto.is_some(), foto: foto.unwrap_or_default(), video: i.video, atual: n == s.v.pos, nome: i.nome().into(), pos: n as i32 });
            pedidos.push((p, n as i32));
        }
        acerta(&s.v.tira, v);
        s.v.pedidos = pedidos;
        faltam.sort_by_key(|x| x.0);
        if s.prefs.tira && s.v.slides.is_none() {
            s.g.oficina.pede(faltam.into_iter().map(|x| x.1).collect());
        }
    }
    fn zoom(&self, f: impl FnOnce(&mut Camera)) {
        {
            let mut s = self.st.borrow_mut();
            if s.v.mostrada.is_none() {
                return;
            }
            f(&mut s.v.cam);
        }
        self.mostra_foto();
    }
    fn zoom_meio(&self, z: impl FnOnce(&Camera) -> f32) {
        self.zoom(|c| {
            let v = z(c);
            c.zoom_em(v, c.palco.0 / 2., c.palco.1 / 2.);
        });
    }

    // ------------------------------------------------------------ ações

    /// Tira da lista o que foi para a Lixeira e segue para a vizinha.
    pub fn saiu_do_visor(&self, v: &[PathBuf]) {
        let (vazia, troca) = {
            let mut s = self.st.borrow_mut();
            let atual = s.v.atual().map(|i| i.caminho.clone());
            let foi = |p: &Path| v.iter().any(|q| q == p);
            let antes = s.v.lista[..s.v.pos.min(s.v.lista.len())].iter().filter(|i| foi(&i.caminho)).count();
            s.v.lista.retain(|i| !foi(&i.caminho));
            s.v.pos = (s.v.pos - antes).min(s.v.lista.len().saturating_sub(1));
            (s.v.lista.is_empty(), atual.is_some_and(|a| foi(&a)))
        };
        if self.tela() != 1 {
            return;
        }
        if vazia {
            self.sai_do_visor();
        } else if troca {
            self.carrega();
        } else {
            self.mostra_nome();
            self.mostra_tira();
        }
    }
    fn sai_do_visor(&self) {
        {
            let mut s = self.st.borrow_mut();
            s.v.vez.fetch_add(1, Ordering::SeqCst);
            s.v.anima.stop();
            s.v.relogio.stop();
            s.v.espera_nitida.stop();
            (s.v.foto, s.v.mostrada, s.v.nitida, s.v.slides) = (None, None, None, None);
            s.v.lista.clear();
        }
        self.est(|g| {
            g.set_foto(Image::default());
            g.set_nitida(Image::default());
            g.set_tem_foto(false);
            g.set_cheia(false);
            g.set_slides(false);
            g.set_nome("".into());
            g.set_tela(0);
        });
        self.mostra_grade(true);
        self.foca();
    }
    fn gira_visor(&self) {
        let Some((f, q, vez)) = ({
            let mut s = self.st.borrow_mut();
            let v = &mut s.v;
            match v.foto.clone() {
                None => None,
                Some(f) => {
                    v.quartos = (v.quartos + 1) % 4;
                    v.giro_anima.store(v.quartos, Ordering::Relaxed);
                    Some((f, v.quartos, v.vez.load(Ordering::SeqCst)))
                }
            }
        }) else {
            return;
        };
        no_fundo(move || {
            let m = if q == 0 { Mostrada::Original(f) } else { Mostrada::Girada(Arc::new(gira(&f.img, q))) };
            let b = pixels(&carrega::cabe(&m, LADO_BASE));
            na_ui(move |j| {
                {
                    let mut s = j.st.borrow_mut();
                    // Girou de novo enquanto isso: vale a última.
                    if s.v.vez.load(Ordering::SeqCst) != vez || s.v.quartos != q {
                        return;
                    }
                    s.v.cam.img = (m.w, m.h);
                    s.v.cam.ajusta();
                    (s.v.mostrada, s.v.nitida) = (Some(m), None);
                }
                j.est(|g| {
                    g.set_tem_nitida(false);
                    g.set_foto(Image::from_rgba8(b));
                    g.set_girada(q != 0);
                });
                j.mostra_foto();
            });
        });
    }
    /// Copia a foto como está na tela (na edição, o resultado em tamanho cheio).
    pub fn copia_imagem(&self) {
        if self.tela() == 2 {
            return self.copia_resultado();
        }
        let Some(m) = self.st.borrow().v.mostrada.clone() else { return };
        no_fundo(move || {
            let r = sistema::copia_img(&m);
            let t = format!("{} × {} px", m.w, m.h);
            na_ui(move |j| j.diz(r, "Imagem copiada", &t));
        });
    }

    // ------------------------------------------------------------ apresentação

    fn comeca_slides(&self) {
        let da_galeria = self.tela() == 0;
        if da_galeria {
            let (lista, pos) = {
                let s = self.st.borrow();
                let alvo = s.g.alvos().into_iter().next();
                let mut l = s.g.lista();
                // Com várias marcadas, a apresentação é só delas.
                if s.g.sel.itens.len() > 1 {
                    l.retain(|i| s.g.sel.itens.contains(&i.caminho));
                }
                let pos = alvo.and_then(|a| l.iter().position(|i| *i.caminho == *a)).unwrap_or(0);
                (l, pos)
            };
            if !lista.iter().any(|i| !i.video) {
                return self.atencao("Nada para apresentar", "Não há fotos aqui.");
            }
            let pos = if lista[pos].video { lista.iter().position(|i| !i.video).unwrap_or(0) } else { pos };
            self.monta_slides(&lista, pos);
            self.est(|g| {
                g.set_cheia(true);
                g.set_slides(true);
                g.set_pausada(false);
            });
            return self.abre_lista(lista, pos);
        }
        let (lista, pos) = {
            let s = self.st.borrow();
            (s.v.lista.clone(), s.v.pos)
        };
        let Some(p) = lista.get(pos) else { return };
        let novo = if p.video { lista.iter().position(|i| !i.video) } else { Some(pos) };
        let Some(novo) = novo else {
            return self.atencao("Nada para apresentar", "Não há fotos nesta pasta.");
        };
        self.monta_slides(&lista, novo);
        self.est(|g| {
            g.set_cheia(true);
            g.set_slides(true);
            g.set_pausada(false);
        });
        if novo != pos { self.vai(novo) } else { self.arma_slide() }
        self.mostra_nome();
        self.foca();
    }
    fn monta_slides(&self, lista: &[Item], pos: usize) {
        let mut s = self.st.borrow_mut();
        let v: Vec<usize> = (0..lista.len()).filter(|i| !lista[*i].video && !lista[*i].na_nuvem || *i == pos).collect();
        let semente = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64);
        let v = if s.prefs.aleatoria { embaralha(v, pos, semente) } else { v };
        s.v.n_slide = v.iter().position(|x| *x == pos).unwrap_or(0);
        s.v.slides = Some(v);
        s.v.pausada = false;
    }
    /// O tempo conta a partir de quando a foto aparece, não de quando foi pedida.
    fn arma_slide(&self) {
        let s = self.st.borrow();
        if s.v.slides.is_none() || s.v.pausada {
            return;
        }
        let j = self.clone();
        let d = if s.v.erro { 1 } else { s.prefs.intervalo.clamp(1, 120) as u64 };
        s.v.relogio.start(TimerMode::SingleShot, Duration::from_secs(d), move || j.anda_slide(1));
    }
    fn anda_slide(&self, d: i32) {
        let alvo = {
            let mut s = self.st.borrow_mut();
            let s = &mut *s;
            let Some(v) = &s.v.slides else { return };
            let n = s.v.n_slide as i32 + d;
            let n = if s.prefs.repetir { n.rem_euclid(v.len().max(1) as i32) } else { n };
            let alvo = usize::try_from(n).ok().and_then(|n| v.get(n)).copied();
            if alvo.is_some() {
                s.v.n_slide = n as usize;
            }
            alvo
        };
        match alvo {
            Some(p) if p == self.st.borrow().v.pos => self.arma_slide(),
            Some(p) => self.vai(p),
            None if d < 0 => {}
            None => {
                self.para_slides();
                self.ok("Fim da apresentação", "");
            }
        }
    }
    fn para_slides(&self) {
        {
            let mut s = self.st.borrow_mut();
            s.v.slides = None;
            s.v.relogio.stop();
        }
        self.est(|g| {
            g.set_slides(false);
            g.set_cheia(false);
        });
        self.mostra_nome();
        self.mostra_tira();
    }

    // ------------------------------------------------------------ comandos e teclas

    pub fn comando_visor(&self, nome: &str, n: i32) -> bool {
        match nome {
            "voltar" => self.sai_do_visor(),
            "anterior" => self.passa(-1),
            "proxima" => self.passa(1),
            "girar" => self.gira_visor(),
            "abrir-video" => {
                let p = self.st.borrow().v.atual().map(|i| i.caminho.clone());
                if let Some(p) = p {
                    self.toca(&p);
                }
            }
            "info" | "tira" | "roda" => {
                {
                    let mut s = self.st.borrow_mut();
                    let s = &mut *s;
                    match nome {
                        "info" => {
                            s.prefs.info = !s.prefs.info;
                            s.v.info = s.prefs.info;
                        }
                        "tira" => {
                            s.prefs.tira = !s.prefs.tira;
                            let t = s.prefs.tira;
                            self.est(|g| g.set_ver_tira(t));
                        }
                        _ => {
                            s.prefs.roda_zoom = !s.prefs.roda_zoom;
                            s.v.roda_zoom = s.prefs.roda_zoom;
                        }
                    }
                }
                self.grava_prefs();
                self.mostra_info();
                self.mostra_tira();
            }
            "zoom-100" => self.zoom_meio(|_| 1.),
            "zoom-ajustar" => self.zoom(|c| c.ajusta()),
            "zoom+" => self.zoom_meio(|c| c.zoom * 1.25),
            "zoom-" => self.zoom_meio(|c| c.zoom / 1.25),
            "cheia" => self.est(|g| g.set_cheia(!g.get_cheia())),
            "sair-cheia" => {
                if self.st.borrow().v.slides.is_some() {
                    self.para_slides();
                }
                self.est(|g| g.set_cheia(false));
            }
            "slides" => {
                if self.st.borrow().v.slides.is_some() { self.para_slides() } else { self.comeca_slides() }
            }
            "slides-pausa" => {
                let p = {
                    let mut s = self.st.borrow_mut();
                    s.v.pausada = !s.v.pausada;
                    if s.v.pausada {
                        s.v.relogio.stop();
                    }
                    s.v.pausada
                };
                self.est(|g| g.set_pausada(p));
                self.arma_slide();
            }
            "tempo" | "aleatoria" | "repetir" => {
                {
                    let p = &mut self.st.borrow_mut().prefs;
                    match nome {
                        "tempo" => p.intervalo = n.clamp(1, 120),
                        "aleatoria" => p.aleatoria = !p.aleatoria,
                        _ => p.repetir = !p.repetir,
                    }
                }
                self.grava_prefs();
                let v = {
                    let s = self.st.borrow();
                    s.v.slides.is_some().then(|| (s.v.lista.clone(), s.v.pos, s.v.pausada))
                };
                if let Some((l, p, pausada)) = v {
                    self.monta_slides(&l, p);
                    self.st.borrow_mut().v.pausada = pausada;
                    self.arma_slide();
                }
            }
            _ => return false,
        }
        true
    }
    pub fn tecla_visor(&self, t: &str, e: &dyn Fn(Key) -> bool, ctrl: bool, alt: bool) -> bool {
        let (slides, cheia, video) = {
            let s = self.st.borrow();
            (s.v.slides.is_some(), self.ui().is_some_and(|u| u.global::<Est>().get_cheia()), s.v.atual().is_some_and(|i| i.video))
        };
        let c = match t {
            "e" if ctrl => "editar",
            "r" if ctrl => "girar",
            "0" if ctrl => "zoom-ajustar",
            "1" if ctrl => "zoom-100",
            "+" | "=" => "zoom+",
            "-" => "zoom-",
            "f" if !ctrl => "tira",
            " " if slides => "slides-pausa",
            _ if e(Key::Return) && alt => "info",
            _ if e(Key::Return) && video => "abrir-video",
            _ if e(Key::F11) => if slides { "sair-cheia" } else { "cheia" },
            _ if e(Key::Escape) => if cheia { "sair-cheia" } else { "voltar" },
            _ if e(Key::RightArrow) || e(Key::PageDown) => "proxima",
            _ if e(Key::LeftArrow) && alt => "voltar",
            _ if e(Key::LeftArrow) || e(Key::PageUp) => "anterior",
            _ if e(Key::Home) && !slides => {
                self.vai(0);
                return true;
            }
            _ if e(Key::End) && !slides => {
                let n = self.st.borrow().v.lista.len();
                self.vai(n.saturating_sub(1));
                return true;
            }
            _ => return false,
        };
        self.comando(c);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cam() -> Camera {
        let mut c = Camera { palco: (800., 600.), img: (4000, 2000), escala: 1., zoom: 1., x: 0., y: 0., ajustada: false };
        c.ajusta();
        c
    }

    #[test]
    fn camera_ajusta_e_centraliza() {
        let c = cam();
        assert_eq!((c.zoom, c.x, c.y), (0.2, 0., 100.));
        assert!(!c.arrastavel());
        let mut p = Camera { img: (100, 50), ..c };
        p.ajusta();
        assert_eq!((p.zoom, p.x), (1., 350.), "foto pequena não estica");
        let mut e = Camera { escala: 2., ..c };
        e.ajusta();
        assert_eq!((e.zoom, e.tamanho()), (0.4, (800., 400.)), "em tela 200% são o dobro de px");
    }

    #[test]
    fn zoom_segura_o_ponto_do_mouse() {
        let mut c = cam();
        let antes = ((600. - c.x) / c.zoom, (300. - c.y) / c.zoom);
        c.zoom_em(1., 600., 300.);
        let depois = ((600. - c.x) / c.zoom, (300. - c.y) / c.zoom);
        assert!((antes.0 - depois.0).abs() < 0.5 && (antes.1 - depois.1).abs() < 0.5, "{antes:?} {depois:?}");
        assert!(c.arrastavel() && !c.ajustada);
        c.arrasta(1e6, 1e6);
        assert_eq!((c.x, c.y), (0., 0.), "não passa da borda");
        c.arrasta(-1e6, -1e6);
        assert_eq!((c.x, c.y), (-3200., -1400.));
        assert_eq!(c.visivel(), Ret::novo(3200, 1400, 800, 600));
        c.zoom_em(1e9, 0., 0.);
        assert_eq!(c.zoom, ZOOM_MAX);
        c.zoom_em(0., 0., 0.);
        assert_eq!(c.zoom, 0.1);
        for p in [0., 30., 100.] {
            c.zoom_em(c.de_pos(p), 0., 0.);
            assert!((c.pos() - p).abs() < 0.1);
        }
    }

    #[test]
    fn tira_e_ordem_aleatoria() {
        assert_eq!(faixa(0, 100, 11), 0..11);
        assert_eq!(faixa(50, 100, 11), 45..56);
        assert_eq!(faixa(99, 100, 11), 89..100);
        assert_eq!(faixa(1, 3, 11), 0..3);
        assert_eq!(faixa(0, 0, 11), 0..0);
        let v = embaralha((0..50).collect(), 20, 12345);
        assert_eq!(v[0], 20, "começa pela foto que está na tela");
        let mut o = v.clone();
        o.sort();
        assert_eq!(o, (0..50).collect::<Vec<_>>(), "todas, uma vez cada");
        assert_ne!(v[1..], (0..50).filter(|x| *x != 20).collect::<Vec<_>>()[..]);
    }

    #[test]
    fn informacoes_da_camera() {
        let d = crate::teste::pasta("info");
        let p = d.join("a.jpg");
        carrega::tests::grava(&p, &crate::teste::foto(40, 30, 1), Some(&exif::tests::monta(true, 1, false)));
        let i = Item::de(&p).unwrap();
        let f = carrega::abre(&p).unwrap();
        let v = informacoes(&i, Some(&f));
        let tem = |n: &str| v.iter().find(|x| x.nome == n).map(|x| x.valor.to_string());
        assert_eq!(tem("Nome").unwrap(), "a.jpg");
        assert!(tem("Dimensões").unwrap().starts_with("40 × 30 px"));
        assert!(tem("Tirada em").is_some() && tem("Câmera").is_some() && tem("Exposição").unwrap().contains("ISO"), "{:?}", v.iter().map(|x| (x.nome.to_string(), x.valor.to_string())).collect::<Vec<_>>());
        let v = informacoes(&i, None);
        assert!(v.iter().any(|x| x.nome == "Data" && x.valor.contains("do arquivo")));
    }

    #[test]
    fn vaga_so_faz_o_ultimo() {
        let (tx, rx) = mpsc::channel();
        let (abre, trava) = mpsc::channel::<()>();
        let v = Vaga::nova("t", move |n: i32| {
            if n == 0 {
                let _ = trava.recv();
            }
            let _ = tx.send(n);
        });
        v.pede(0);
        std::thread::sleep(Duration::from_millis(80));
        (1..=5).for_each(|n| v.pede(n));
        abre.send(()).unwrap();
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), 0);
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), 5);
        assert!(rx.recv_timeout(Duration::from_millis(80)).is_err());
    }
}
