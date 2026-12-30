//! Thread de captura: lê os quadros da câmera (`aparelho`), enquadra (proporção, zoom digital,
//! estabilização) e distribui para a prévia, as fotos, o vídeo e os modos especiais.
//!
//! Tudo é local: nada aqui fala com a rede.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, SyncSender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use slint::{Rgb8Pixel, Rgba8Pixel, SharedPixelBuffer};
use windows::Win32::Media::MediaFoundation::{MF_VERSION, MFSTARTUP_FULL, MFShutdown, MFStartup};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};

use crate::aparelho::{self, Camera, Dispositivo, Microfone, hex};
use crate::controles::{self, Controle, EXPOSICAO, Guardado, ZOOM};
use crate::documento::{self, Cantos};
use crate::formats::{self, CameraPrefs, Format, FormatKey};
use crate::movimento::{Estabilizador, MARGEM};
use crate::panorama::{FOCO, Panorama, Passo};
use crate::quadro::{Gray, Quadro, enquadrar, gravar_arquivo, recortar};
use crate::recorder::Recorder;
use crate::sintetico::Cena;
use crate::{arquivos, hdr, qr};

/// Modos do app (o mesmo número na interface).
pub mod modo {
    pub const FOTO: i32 = 0;
    pub const VIDEO: i32 = 1;
    pub const CODIGOS: i32 = 2;
    pub const DOCUMENTO: i32 = 3;
    pub const QUADRO: i32 = 4;
    pub const PANORAMA: i32 = 5;
    pub const LAPSO: i32 = 6;

    pub fn de_video(m: i32) -> bool {
        m == VIDEO || m == LAPSO
    }
    pub fn de_papel(m: i32) -> bool {
        m == DOCUMENTO || m == QUADRO
    }
}

/// Situação da câmera mostrada na interface.
#[derive(Clone, Debug, PartialEq)]
pub enum CamState {
    Starting,
    Live,
    NoCamera,
    InUse,
    Denied,
    Failed(String),
    /// Solta porque a janela está minimizada.
    Suspensa,
}

/// Pedidos da interface para a thread de captura.
pub enum Cmd {
    Select(usize),
    Retry,
    Photo {
        path: PathBuf,
        hdr: bool,
    },
    /// Fotos em sequência na pasta dada, até `PararSequencia`.
    Sequencia(PathBuf),
    PararSequencia,
    /// Congela um quadro para a revisão de documento.
    Documento,
    StartRecording {
        path: PathBuf,
        /// Identificador do microfone (vazio = padrão do Windows); `None` = sem som.
        mic: Option<String>,
    },
    /// Um quadro a cada intervalo, num vídeo de 30 quadros por segundo.
    Lapso(PathBuf, Duration),
    Pausar(bool),
    StopRecording,
    Panorama,
    ConcluirPanorama(PathBuf),
    CancelarPanorama,
    Controle(String, Guardado),
    ControlesDeFabrica,
    /// Solta a câmera (janela minimizada) ou volta a abrir.
    Suspender(bool),
    /// Reaplica o formato preferido (mudou a escolha nas configurações ou o modo).
    ApplyFormat,
    Quit,
}

/// Avisos da thread de captura para a interface.
pub enum Event {
    /// (nome, identificador) de cada câmera e o índice da que está aberta.
    Devices(Vec<(String, String)>, usize),
    Microfones(Vec<(String, String)>),
    State(CamState),
    Frame(SharedPixelBuffer<Rgba8Pixel>),
    PhotoSaved(PathBuf, SharedPixelBuffer<Rgb8Pixel>),
    PhotoFailed(String),
    /// Fundindo as exposições (`true`) ou terminou.
    Hdr(bool),
    /// As fotos do HDR já foram tiradas; juntar acontece à parte, sem prender a câmera.
    HdrJuntando,
    /// Quantas fotos a sequência já tirou; `true` quando acabou.
    Sequencia(usize, bool),
    RecordingStarted(SharedPixelBuffer<Rgb8Pixel>, bool),
    /// Quadros já gravados no lapso de tempo.
    Lapso(usize),
    RecordingFinished(PathBuf),
    RecordingFailed(String),
    /// Formatos nativos da câmera aberta (identificada pelo link) e o formato em uso.
    Formats(String, Vec<Format>, Format),
    /// Ajustes que o aparelho tem (link, lista) e o maior zoom do próprio aparelho (0 = não tem).
    Controles(Vec<Controle>, f32),
    /// Resultado da leitura de códigos do último quadro analisado.
    Qr(Option<qr::Found>),
    /// Bordas do papel no último quadro analisado.
    Bordas(Option<Cantos>),
    Documento(Arc<Quadro>, Option<Cantos>),
    /// Peças coladas, um aviso para a pessoa e a prévia do que já entrou.
    Panorama(usize, Option<&'static str>, Option<SharedPixelBuffer<Rgb8Pixel>>),
    Aviso(String),
}

pub type Notify = Arc<dyn Fn(Event) + Send + Sync + 'static>;

/// O que muda a cada quadro, sem passar pelo canal.
#[derive(Clone, Copy, Debug)]
pub struct Ajustes {
    pub modo: i32,
    pub zoom: f32,
    /// Posição em `PROPORCOES`.
    pub proporcao: usize,
    pub estabilizar: bool,
}

pub const PROPORCOES: [(&str, Option<(u32, u32)>); 5] =
    [("Da câmera", None), ("4:3", Some((4, 3))), ("16:9", Some((16, 9))), ("3:2", Some((3, 2))), ("1:1", Some((1, 1)))];

pub const ZOOM_DIGITAL: f32 = 5.0;

/// Opções compartilhadas com a interface sem passar pelo canal.
#[derive(Clone)]
pub struct Shared {
    /// Espelhar a prévia (as fotos e vídeos nunca são espelhados).
    pub mirror: Arc<AtomicBool>,
    /// `true` enquanto a interface ainda não desenhou o último quadro enviado.
    pub frame_in_flight: Arc<AtomicBool>,
    /// Qualidade e ajustes escolhidos por câmera e o modo atual (foto ou vídeo).
    pub prefs: Arc<Mutex<FormatPrefs>>,
    pub ajustes: Arc<Mutex<Ajustes>>,
}

/// Preferências lidas pela thread de captura ao abrir uma câmera.
#[derive(Default)]
pub struct FormatPrefs {
    pub by_camera: HashMap<String, CameraPrefs>,
    pub video_mode: bool,
    /// Ajustes do aparelho a reaplicar ao abrir.
    pub controles: HashMap<String, BTreeMap<String, Guardado>>,
}

impl FormatPrefs {
    /// Formato desejado para a câmera `link` no modo atual, entre os que ela oferece.
    fn wanted(&self, link: &str, available: &[Format]) -> Option<FormatKey> {
        let choices =
            if self.video_mode { formats::video_choices(available) } else { formats::photo_choices(available) };
        let chosen = self.by_camera.get(link).and_then(|p| if self.video_mode { p.video } else { p.photo });
        formats::resolve(&choices, chosen)
    }
}

/// Inicia a thread. `cena` troca a câmera real pela de mentira; em teste é sempre assim.
pub fn spawn(
    notify: Notify,
    shared: Shared,
    preferred: Option<String>,
    cena: Option<Cena>,
) -> std::io::Result<(Sender<Cmd>, std::thread::JoinHandle<()>)> {
    let cena = cena.or_else(|| arquivos::em_teste().then_some(Cena::Paisagem));
    let (tx, rx) = channel();
    let handle = std::thread::Builder::new().name("captura".into()).spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        match MFStartup(MF_VERSION, MFSTARTUP_FULL) {
            Ok(()) => {
                Captura::nova(notify, shared, preferred, cena).rodar(&rx);
                let _ = MFShutdown();
            }
            Err(e) => {
                notify(Event::State(CamState::Failed(format!("Media Foundation indisponível ({})", hex(e.code())))))
            }
        }
        CoUninitialize();
    })?;
    Ok((tx, handle))
}

struct Gravacao {
    recorder: Arc<Mutex<Recorder>>,
    parar_som: Arc<AtomicBool>,
    som: Option<std::thread::JoinHandle<()>>,
    path: PathBuf,
    /// Onde o vídeo é escrito até terminar.
    parcial: PathBuf,
    primeiro: bool,
    pausado: bool,
    lapso: Option<Lapso>,
}

struct Lapso {
    intervalo: Duration,
    proximo: Instant,
    quadros: usize,
}

struct Sequencia {
    dir: PathBuf,
    n: usize,
    ultima: Instant,
}

/// Fotos com exposições diferentes, uma por vez, esperando a câmera acomodar.
struct Hdr {
    path: PathBuf,
    exposicao: Controle,
    valores: Vec<i32>,
    fotos: Vec<Quadro>,
    esperar: u32,
}

const MAX_SEQUENCIA: usize = 100;
const INTERVALO_SEQUENCIA: Duration = Duration::from_millis(120);
/// Quadros descartados depois de mudar a exposição (o sensor leva alguns para obedecer).
const ACOMODAR: u32 = 6;

/// Conta os arquivos que ainda estão sendo gravados, para não sair antes deles.
pub struct Pendente(Arc<AtomicUsize>);

impl Pendente {
    pub fn novo(n: &Arc<AtomicUsize>) -> Self {
        n.fetch_add(1, Ordering::SeqCst);
        Pendente(n.clone())
    }
}

impl Drop for Pendente {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Dá tempo de os arquivos em andamento chegarem ao disco antes de sair.
pub fn esperar_pendentes(n: &AtomicUsize) {
    let ini = Instant::now();
    while n.load(Ordering::SeqCst) > 0 && ini.elapsed() < Duration::from_secs(30) {
        std::thread::sleep(Duration::from_millis(20));
    }
}

enum Espera {
    Reabrir,
    Sair,
}

enum Fluxo {
    Segue,
    Reabrir,
    Sair,
}

struct Captura {
    notify: Notify,
    shared: Shared,
    cena: Option<Cena>,
    querida: Option<String>,
    dispositivos: Vec<Dispositivo>,
    cam: Option<Camera>,
    controles: Vec<Controle>,
    /// Zoom já mandado ao aparelho (quando ele tem).
    zoom_aplicado: f32,
    estab: Option<Estabilizador>,
    foto: Option<PathBuf>,
    documento: bool,
    sequencia: Option<Sequencia>,
    hdr: Option<Hdr>,
    panorama: Option<Panorama>,
    /// Começa o panorama no próximo quadro.
    panorama_espera: bool,
    gravacao: Option<Gravacao>,
    pendentes: Arc<AtomicUsize>,
    leitor: Option<SyncSender<Gray>>,
    bordas: Option<SyncSender<Gray>>,
    ultima_analise: Instant,
    pool: Vec<SharedPixelBuffer<Rgba8Pixel>>,
    saida: Quadro,
}

impl Captura {
    fn nova(notify: Notify, shared: Shared, querida: Option<String>, cena: Option<Cena>) -> Self {
        let n = notify.clone();
        let leitor = qr::spawn("leitor-codigos", move |g| n(Event::Qr(qr::decodificar(&g))));
        let n = notify.clone();
        let bordas = qr::spawn("bordas-papel", move |g| n(Event::Bordas(documento::detectar(&g).map(|c| documento::refinar(&g, c)))));
        Captura {
            notify,
            shared,
            cena,
            querida,
            dispositivos: Vec::new(),
            cam: None,
            controles: Vec::new(),
            zoom_aplicado: 1.0,
            estab: None,
            foto: None,
            documento: false,
            sequencia: None,
            hdr: None,
            panorama: None,
            panorama_espera: false,
            gravacao: None,
            pendentes: Arc::default(),
            leitor,
            bordas,
            ultima_analise: Instant::now(),
            pool: Vec::new(),
            saida: Quadro::default(),
        }
    }

    fn avisa(&self, e: Event) {
        (self.notify)(e)
    }

    fn rodar(&mut self, rx: &Receiver<Cmd>) {
        let mut bruto = Quadro::default();
        'fora: loop {
            if self.cam.is_none()
                && let Err(estado) = self.abrir()
            {
                self.avisa(Event::State(estado));
                match self.esperar(rx) {
                    Espera::Reabrir => continue,
                    Espera::Sair => break,
                }
            }
            while let Ok(cmd) = rx.try_recv() {
                match self.executar(cmd) {
                    Fluxo::Segue => {}
                    Fluxo::Reabrir => continue 'fora,
                    Fluxo::Sair => break 'fora,
                }
                if self.cam.is_none() {
                    // Suspensa: espera a janela voltar.
                    match self.esperar(rx) {
                        Espera::Reabrir => continue 'fora,
                        Espera::Sair => break 'fora,
                    }
                }
            }
            let Some(cam) = self.cam.as_mut() else { continue };
            match cam.ler(&mut bruto) {
                Ok(Some(ts)) => self.processar(&bruto, ts),
                Ok(None) => {}
                Err(estado) => {
                    self.encerrar_tudo("A câmera parou no meio.");
                    self.cam = None;
                    self.avisa(Event::State(estado));
                    match self.esperar(rx) {
                        Espera::Reabrir => {}
                        Espera::Sair => break,
                    }
                }
            }
        }
        self.encerrar_tudo("O app foi fechado.");
        self.cam = None;
        esperar_pendentes(&self.pendentes);
    }

    fn abrir(&mut self) -> Result<(), CamState> {
        self.avisa(Event::State(CamState::Starting));
        self.avisa(Event::Microfones(aparelho::microfones(self.cena.as_ref())));
        self.dispositivos = aparelho::cameras(self.cena.as_ref());
        if self.dispositivos.is_empty() {
            self.avisa(Event::Devices(Vec::new(), 0));
            return Err(CamState::NoCamera);
        }
        let i = self
            .querida
            .as_ref()
            .and_then(|l| self.dispositivos.iter().position(|d| &d.link == l))
            .unwrap_or(0);
        self.avisa(Event::Devices(self.dispositivos.iter().map(|d| (d.nome.clone(), d.link.clone())).collect(), i));
        let prefs = self.shared.prefs.clone();
        let mut cam = Camera::abrir(&self.dispositivos[i], i, self.cena.as_ref(), |link, lista| {
            prefs.lock().ok().and_then(|p| p.wanted(link, lista))
        })?;
        // Reaplica os ajustes guardados que ainda fazem sentido.
        let guardados = prefs.lock().ok().and_then(|p| p.controles.get(cam.link()).cloned()).unwrap_or_default();
        for c in cam.controles() {
            if let Some(g) = guardados.get(c.id).filter(|g| **g != c.guardado()) {
                let _ = cam.definir(&c, *g);
            }
        }
        self.querida = Some(self.dispositivos[i].link.clone());
        self.cam = Some(cam);
        self.zoom_aplicado = 1.0;
        self.estab = None;
        self.avisa_formatos();
        self.avisa_controles();
        self.avisa(Event::State(CamState::Live));
        Ok(())
    }

    fn avisa_formatos(&self) {
        if let Some(c) = &self.cam {
            self.avisa(Event::Formats(c.link().into(), c.formatos(), c.atual()));
        }
    }

    fn avisa_controles(&mut self) {
        let Some(c) = &self.cam else { return };
        self.controles = c.controles();
        self.manda_controles();
    }

    fn manda_controles(&self) {
        if self.cam.is_none() {
            return;
        }
        let zoom = self.zoom_do_aparelho().map_or(0.0, |z| z.max as f32 / z.min as f32);
        let lista = self.controles.iter().filter(|c| c.id != ZOOM).cloned().collect();
        self.avisa(Event::Controles(lista, zoom));
    }

    /// O zoom do aparelho só serve se der para saber quantas vezes ele aproxima.
    fn zoom_do_aparelho(&self) -> Option<&Controle> {
        self.controles.iter().find(|c| c.id == ZOOM && c.tem_manual && c.min > 0 && c.max > c.min)
    }

    /// Espera um pedido enquanto não há câmera aberta.
    fn esperar(&mut self, rx: &Receiver<Cmd>) -> Espera {
        const FORA: &str = "A câmera não está disponível.";
        loop {
            match rx.recv() {
                Ok(Cmd::Retry | Cmd::Suspender(false)) => return Espera::Reabrir,
                Ok(Cmd::Select(i)) => {
                    if let Some(d) = self.dispositivos.get(i) {
                        self.querida = Some(d.link.clone());
                    }
                    return Espera::Reabrir;
                }
                Ok(Cmd::Photo { .. } | Cmd::Sequencia(_) | Cmd::Documento | Cmd::Panorama) => {
                    self.avisa(Event::PhotoFailed(FORA.into()))
                }
                Ok(Cmd::StartRecording { .. } | Cmd::Lapso(..)) => self.avisa(Event::RecordingFailed(FORA.into())),
                Ok(Cmd::Quit) | Err(_) => return Espera::Sair,
                Ok(_) => {}
            }
        }
    }

    fn executar(&mut self, cmd: Cmd) -> Fluxo {
        match cmd {
            Cmd::Select(i) => {
                if let Some(d) = self.dispositivos.get(i) {
                    self.querida = Some(d.link.clone());
                }
                self.encerrar_tudo("A câmera foi trocada.");
                self.cam = None;
                return Fluxo::Reabrir;
            }
            Cmd::Retry => {}
            Cmd::Photo { path, hdr } => {
                if hdr {
                    self.comecar_hdr(path);
                } else {
                    self.foto = Some(path);
                }
            }
            Cmd::Sequencia(dir) => {
                let ultima = Instant::now().checked_sub(INTERVALO_SEQUENCIA).unwrap_or_else(Instant::now);
                self.sequencia = Some(Sequencia { dir, n: 0, ultima });
            }
            Cmd::PararSequencia => {
                // Soltou antes do primeiro quadro: sai ao menos uma foto.
                if let Some(s) = self.sequencia.as_mut().filter(|s| s.n == 0) {
                    s.n = 1;
                    self.foto = Some(arquivos::novo_caminho(&s.dir, "Pro", "jpg"));
                }
                self.parar_sequencia()
            }
            Cmd::Documento => self.documento = true,
            Cmd::StartRecording { path, mic } => self.comecar_gravacao(path, mic, None),
            Cmd::Lapso(path, intervalo) => {
                self.comecar_gravacao(path, None, Some(Lapso { intervalo, proximo: Instant::now(), quadros: 0 }))
            }
            Cmd::Pausar(sim) => {
                if let Some(g) = self.gravacao.as_mut() {
                    g.pausado = sim;
                    if let Ok(mut r) = g.recorder.lock() {
                        r.pausar(sim);
                    }
                    if let Some(l) = g.lapso.as_mut() {
                        l.proximo = Instant::now();
                    }
                }
            }
            Cmd::StopRecording => self.concluir_gravacao(),
            Cmd::Panorama => {
                self.panorama = None;
                self.avisa(Event::Panorama(0, None, None));
                // O primeiro quadro entra em `processar`.
                self.panorama_espera = true;
            }
            Cmd::ConcluirPanorama(path) => self.concluir_panorama(path),
            Cmd::CancelarPanorama => {
                self.panorama = None;
                self.panorama_espera = false;
            }
            Cmd::Controle(id, g) => {
                if self.hdr.is_none()
                    && let Some(c) = self.controles.iter().find(|c| c.id == id).cloned()
                    && let Some(cam) = self.cam.as_mut()
                {
                    match cam.definir(&c, g) {
                        // Não relê o aparelho inteiro a cada passo do controle deslizante.
                        Ok(()) => {
                            if let Some(c) = self.controles.iter_mut().find(|c| c.id == id) {
                                c.valor = c.ajustado(g.valor);
                                c.auto = g.auto && c.tem_auto;
                            }
                            self.manda_controles();
                        }
                        Err(e) => {
                            self.avisa(Event::Aviso(format!("{}: {e}.", c.nome())));
                            self.avisa_controles();
                        }
                    }
                }
            }
            Cmd::ControlesDeFabrica => {
                if self.hdr.is_none()
                    && let Some(cam) = self.cam.as_mut()
                {
                    for c in self.controles.iter().filter(|c| c.id != ZOOM && c.id != controles::CINTILACAO) {
                        let _ = cam.definir(c, c.de_fabrica());
                    }
                    self.avisa_controles();
                }
            }
            Cmd::Suspender(true) => {
                // Nunca corta uma gravação ou panorama no meio.
                if self.gravacao.is_none() && self.panorama.is_none() && self.hdr.is_none() && self.sequencia.is_none() {
                    self.cam = None;
                    self.avisa(Event::State(CamState::Suspensa));
                }
            }
            Cmd::Suspender(false) => {}
            Cmd::ApplyFormat => return self.trocar_formato(),
            Cmd::Quit => return Fluxo::Sair,
        }
        Fluxo::Segue
    }

    fn trocar_formato(&mut self) -> Fluxo {
        // Nunca troca o formato no meio de uma gravação.
        if self.gravacao.is_some() || self.panorama.is_some() || self.hdr.is_some() {
            return Fluxo::Segue;
        }
        let Some(cam) = self.cam.as_mut() else { return Fluxo::Segue };
        let querido = self.shared.prefs.lock().ok().and_then(|p| p.wanted(cam.link(), &cam.formatos()));
        if let Some(k) = querido.filter(|k| !k.same_as(&cam.atual().key)) {
            if cam.aplicar_formato(&k).is_err() {
                // O driver não aceitou a troca com a câmera ligada: reabre.
                self.cam = None;
                return Fluxo::Reabrir;
            }
            self.estab = None;
            self.avisa_formatos();
        }
        Fluxo::Segue
    }

    /// Guarda o que estiver em andamento antes de soltar a câmera.
    fn encerrar_tudo(&mut self, motivo: &str) {
        self.concluir_gravacao();
        self.parar_sequencia();
        self.panorama_espera = false;
        if self.panorama.take().is_some() || self.documento || self.foto.is_some() || self.hdr.is_some() {
            self.avisa(Event::PhotoFailed(motivo.into()));
        }
        self.documento = false;
        self.foto = None;
        if let Some(h) = self.hdr.take() {
            if let Some(cam) = self.cam.as_mut() {
                let _ = cam.definir(&h.exposicao, h.exposicao.guardado());
            }
            self.avisa(Event::Hdr(false));
        }
    }

    // ------------------------------------------------------------ quadro a quadro

    fn processar(&mut self, bruto: &Quadro, ts: i64) {
        let Some(a) = self.shared.ajustes.lock().ok().map(|a| *a) else { return };
        let mut zoom = a.zoom.clamp(1.0, 100.0);
        if let Some(z) = self.zoom_do_aparelho().cloned() {
            if (zoom - self.zoom_aplicado).abs() > 0.005 {
                self.zoom_aplicado = zoom;
                if let Some(cam) = self.cam.as_mut() {
                    let g = Guardado { valor: (z.min as f32 * zoom) as i32, auto: false };
                    let _ = cam.definir(&z, g);
                }
            }
            zoom = 1.0;
        } else {
            zoom = zoom.min(ZOOM_DIGITAL);
        }
        let estabiliza = a.estabilizar && a.modo == modo::VIDEO;
        let desvio = if estabiliza { self.estab.get_or_insert_default().passo(bruto) } else { (0.0, 0.0) };
        if !estabiliza {
            self.estab = None;
        }
        let proporcao = PROPORCOES.get(a.proporcao).and_then(|p| p.1).filter(|_| a.modo == modo::FOTO);
        // Panorama usa o quadro inteiro.
        if a.modo == modo::PANORAMA {
            zoom = 1.0;
        }
        let margem = if estabiliza { MARGEM } else { 0.0 };
        let (r, w, h) = enquadrar(bruto.w, bruto.h, proporcao, zoom, margem, desvio);
        let mut saida = std::mem::take(&mut self.saida);
        let inteiro = (w, h) == (bruto.w, bruto.h) && zoom <= 1.0 && !estabiliza;
        if !inteiro {
            saida.redimensionar(w, h);
            recortar(bruto, &r, &mut saida);
        }
        self.distribuir(if inteiro { bruto } else { &saida }, ts, a.modo);
        self.saida = saida;
    }

    fn distribuir(&mut self, q: &Quadro, ts: i64, modo_atual: i32) {
        // Prévia (descarta se a anterior ainda não foi desenhada).
        if !self.shared.frame_in_flight.swap(true, Ordering::AcqRel) {
            // Rodízio de 3: quando a interface troca de quadro, o anterior volta a ser só nosso.
            if self.pool.first().is_some_and(|b| b.width() as usize != q.w || b.height() as usize != q.h) {
                self.pool.clear();
            }
            if self.pool.len() < 3 {
                self.pool.push(SharedPixelBuffer::new(q.w as u32, q.h as u32));
            }
            let mut buf = self.pool.remove(0);
            previa(q, self.shared.mirror.load(Ordering::Relaxed), buf.make_mut_bytes());
            self.pool.push(buf.clone());
            self.avisa(Event::Frame(buf));
        }

        // Códigos e bordas: quadro reduzido em cinza, a cada ~300 ms, em outra thread.
        if self.ultima_analise.elapsed() >= Duration::from_millis(300) {
            let destino = match modo_atual {
                modo::CODIGOS => Some((&self.leitor, 1280)),
                modo::DOCUMENTO | modo::QUADRO => Some((&self.bordas, 320)),
                _ => None,
            };
            if let Some((Some(tx), larg)) = destino {
                self.ultima_analise = Instant::now();
                qr::offer(tx, q.cinza(larg));
            }
        }

        // Foto (sempre sem espelhar, como no app Câmera do Windows).
        if let Some(path) = self.foto.take() {
            self.salvar_foto(q.clone(), path);
        }
        self.passo_sequencia(q);
        self.passo_hdr(q);
        if std::mem::take(&mut self.documento) {
            let (q, notify) = (Arc::new(q.clone()), self.notify.clone());
            std::thread::spawn(move || {
                let c = documento::detectar(&q.cinza(320)).map(|c| documento::refinar(&q.cinza(1920), c));
                notify(Event::Documento(q, c));
            });
        }
        self.passo_panorama(q);
        self.passo_gravacao(q, ts);
    }

    fn salvar_foto(&self, q: Quadro, path: PathBuf) {
        let (notify, p) = (self.notify.clone(), Pendente::novo(&self.pendentes));
        // A codificação JPEG roda fora da thread de captura para não travar a prévia.
        std::thread::spawn(move || {
            salvar(&q, path, &notify);
            drop(p);
        });
    }

    fn passo_sequencia(&mut self, q: &Quadro) {
        let Some(s) = self.sequencia.as_mut() else { return };
        // No máximo quatro na fila de gravação: segura a memória em computador lento.
        if s.ultima.elapsed() < INTERVALO_SEQUENCIA || self.pendentes.load(Ordering::SeqCst) >= 4 {
            return;
        }
        s.ultima = Instant::now();
        s.n += 1;
        let (n, p) = (s.n, arquivos::novo_caminho(&s.dir, &format!("Seq{:03}", s.n), "jpg"));
        self.salvar_foto(q.clone(), p);
        self.avisa(Event::Sequencia(n, false));
        if n >= MAX_SEQUENCIA {
            self.parar_sequencia();
        }
    }

    fn parar_sequencia(&mut self) {
        if let Some(s) = self.sequencia.take() {
            self.avisa(Event::Sequencia(s.n, true));
        }
    }

    // ------------------------------------------------------------ HDR

    fn comecar_hdr(&mut self, path: PathBuf) {
        // No automático o valor muda sozinho: lê de novo na hora.
        if let Some(c) = &self.cam {
            self.controles = c.controles();
        }
        let e = self.controles.iter().find(|c| c.id == EXPOSICAO && c.tem_manual).cloned();
        let valores = e.as_ref().and_then(|e| hdr::exposicoes(e.valor, e.min, e.max, e.passo));
        let (Some(e), Some(valores), Some(cam)) = (e, valores, self.cam.as_mut()) else {
            self.foto = Some(path);
            return;
        };
        if cam.definir(&e, Guardado { valor: valores[0], auto: false }).is_err() {
            self.avisa(Event::Aviso("A câmera recusou mudar a exposição: a foto saiu sem HDR.".into()));
            self.foto = Some(path);
            return;
        }
        self.avisa(Event::Hdr(true));
        self.hdr = Some(Hdr { path, exposicao: e, valores, fotos: Vec::new(), esperar: ACOMODAR });
    }

    fn passo_hdr(&mut self, q: &Quadro) {
        let Some(h) = self.hdr.as_mut() else { return };
        if h.esperar > 0 {
            h.esperar -= 1;
            return;
        }
        h.fotos.push(q.clone());
        let Some(cam) = self.cam.as_mut() else { return };
        if let Some(v) = h.valores.get(h.fotos.len())
            && cam.definir(&h.exposicao, Guardado { valor: *v, auto: false }).is_ok()
        {
            h.esperar = ACOMODAR;
            return;
        }
        let _ = cam.definir(&h.exposicao, h.exposicao.guardado());
        let Some(h) = self.hdr.take() else { return };
        self.avisa_controles();
        self.avisa(Event::HdrJuntando);
        let (notify, p) = (self.notify.clone(), Pendente::novo(&self.pendentes));
        std::thread::spawn(move || {
            let r = hdr::fundir(&h.fotos).or_else(|| h.fotos.into_iter().next());
            if let Some(q) = r {
                salvar(&q, h.path, &notify);
            }
            drop(p);
        });
    }

    // ------------------------------------------------------------ panorama

    fn passo_panorama(&mut self, q: &Quadro) {
        if std::mem::take(&mut self.panorama_espera) {
            self.panorama = Some(Panorama::novo(q, FOCO));
            self.avisa(Event::Panorama(1, None, None));
            return;
        }
        let Some(p) = self.panorama.as_mut() else { return };
        let passo = p.alimentar(q);
        let n = p.pecas();
        let faixa = (passo == Passo::Novo).then(|| p.previa()).flatten().map(|q| para_slint(&q));
        self.avisa(Event::Panorama(
            n,
            match passo {
                Passo::Perdido => Some("Volte um pouco e vá mais devagar"),
                Passo::Cheio => Some("Chegou ao tamanho máximo: conclua"),
                _ => None,
            },
            faixa,
        ));
    }

    fn concluir_panorama(&mut self, path: PathBuf) {
        self.panorama_espera = false;
        let Some(pano) = self.panorama.take() else { return };
        let (notify, p) = (self.notify.clone(), Pendente::novo(&self.pendentes));
        std::thread::spawn(move || {
            match pano.concluir() {
                Some(q) => drop(salvar(&q, path, &notify)),
                None => notify(Event::PhotoFailed("A câmera não andou: vire-a devagar para um dos lados.".into())),
            }
            drop(p);
        });
    }

    // ------------------------------------------------------------ vídeo

    fn comecar_gravacao(&mut self, path: PathBuf, mic: Option<String>, lapso: Option<Lapso>) {
        let Some(cam) = self.cam.as_ref().filter(|_| self.gravacao.is_none()) else { return };
        let (w, h, fps) = cam.medidas();
        let mic = mic.and_then(|id| Microfone::abrir(&id, self.cena.is_some()));
        let fps = if lapso.is_some() { (30, 1) } else { fps };
        match iniciar_gravacao(path, w, h, fps, mic, lapso) {
            Ok(g) => self.gravacao = Some(g),
            Err(e) => self.avisa(Event::RecordingFailed(e)),
        }
    }

    fn passo_gravacao(&mut self, q: &Quadro, ts: i64) {
        let Some(g) = self.gravacao.as_mut() else { return };
        let mut aviso = None;
        if g.primeiro {
            g.primeiro = false;
            let som = g.recorder.lock().map(|r| r.has_audio()).unwrap_or(false);
            aviso = Some(Event::RecordingStarted(miniatura(q), som));
        }
        let r = match (&mut g.lapso, g.recorder.lock()) {
            (_, Err(_)) => Ok(()),
            (None, Ok(mut r)) => r.write_video(q, ts),
            (Some(l), Ok(mut r)) if !g.pausado && Instant::now() >= l.proximo => {
                l.proximo = Instant::now() + l.intervalo;
                l.quadros += 1;
                aviso = aviso.or(Some(Event::Lapso(l.quadros)));
                r.write_seguinte(q)
            }
            _ => Ok(()),
        };
        if let Some(e) = aviso {
            self.avisa(e);
        }
        if let Err(e) = r {
            // O que já foi gravado antes da falha continua valendo, se o arquivo fechar.
            self.concluir_gravacao();
            self.avisa(Event::Aviso(format!("A gravação parou por uma falha ({}).", hex(e.code()))));
        }
    }

    fn concluir_gravacao(&mut self) {
        let Some(mut g) = self.gravacao.take() else { return };
        g.parar_som.store(true, Ordering::Relaxed);
        if let Some(t) = g.som.take() {
            let _ = t.join();
        }
        let r = g.recorder.lock().map_err(|_| "a gravação foi interrompida".to_string()).and_then(|mut r| {
            r.finish().map_err(|e| hex(e.code()))
        });
        let r = r.and_then(|_| std::fs::rename(&g.parcial, &g.path).map_err(|e| e.to_string()));
        match r {
            Ok(()) => self.avisa(Event::RecordingFinished(g.path)),
            Err(e) => {
                // Só apaga o parcial quando ele não tem nada dentro.
                if std::fs::metadata(&g.parcial).is_ok_and(|m| m.len() < 4096) {
                    let _ = std::fs::remove_file(&g.parcial);
                }
                self.avisa(Event::RecordingFailed(format!("Não foi possível concluir o vídeo ({e}).")))
            }
        }
    }
}

fn iniciar_gravacao(
    path: PathBuf,
    w: u32,
    h: u32,
    fps: (u32, u32),
    mic: Option<Microfone>,
    lapso: Option<Lapso>,
) -> Result<Gravacao, String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("Não foi possível criar a pasta: {e}"))?;
    }
    let parcial = path.with_extension("gravando.mp4");
    let r = unsafe { Recorder::new(&parcial, w, h, fps, mic.as_ref().map(|m| m.formato())) }
        .map_err(|e| format!("Não foi possível iniciar a gravação ({}).", hex(e.code())))?;
    let recorder = Arc::new(Mutex::new(r));
    let parar_som = Arc::new(AtomicBool::new(false));
    let som = mic.map(|mut mic| {
        let (rec, parar) = (recorder.clone(), parar_som.clone());
        std::thread::spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            }
            while !parar.load(Ordering::Relaxed) {
                match mic.ler() {
                    Ok(Some((s, ts))) => {
                        if let Ok(mut r) = rec.lock() {
                            let _ = r.write_audio(&s, ts);
                        }
                    }
                    Ok(None) => {}
                    Err(()) => break,
                }
            }
            drop(mic);
            unsafe { CoUninitialize() };
        })
    });
    Ok(Gravacao { recorder, parar_som, som, path, parcial, primeiro: true, pausado: false, lapso })
}

/// Grava a foto e avisa a interface.
pub fn salvar(q: &Quadro, path: PathBuf, notify: &Notify) -> bool {
    let r = q.jpeg(92).and_then(|j| gravar_arquivo(Path::new(&path), &j));
    let ok = r.is_ok();
    notify(match r {
        Ok(()) => Event::PhotoSaved(path, miniatura(q)),
        Err(e) => Event::PhotoFailed(format!("Não foi possível salvar a foto: {e}")),
    });
    ok
}

/// BGRX -> RGBA, espelhado se pedido.
fn previa(q: &Quadro, espelhar: bool, dst: &mut [u8]) {
    let troca = |d: &mut [u8; 4], s: &[u8; 4]| *d = [s[2], s[1], s[0], 255];
    for (d, s) in dst.chunks_exact_mut(q.w * 4).zip(q.px.chunks_exact(q.w * 4)) {
        let (d, s) = (d.as_chunks_mut::<4>().0, s.as_chunks::<4>().0);
        if espelhar {
            d.iter_mut().zip(s.iter().rev()).for_each(|(d, s)| troca(d, s));
        } else {
            d.iter_mut().zip(s).for_each(|(d, s)| troca(d, s));
        }
    }
}

pub fn para_slint(q: &Quadro) -> SharedPixelBuffer<Rgb8Pixel> {
    SharedPixelBuffer::clone_from_slice(&q.rgb(), q.w as u32, q.h as u32)
}

/// Miniatura para o botão da última captura.
pub fn miniatura(q: &Quadro) -> SharedPixelBuffer<Rgb8Pixel> {
    para_slint(&q.reduzido(240, 240))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::video;

    /// Roda a thread de captura inteira com a câmera de mentira.
    struct Bancada {
        tx: Sender<Cmd>,
        rx: Receiver<Event>,
        shared: Shared,
        thread: Option<std::thread::JoinHandle<()>>,
        dir: PathBuf,
    }

    impl Bancada {
        fn nova(nome: &str, cena: Cena, modo_atual: i32) -> Self {
            let k = FormatKey { width: 320, height: 180, fps_num: 30, fps_den: 1 };
            let escolha = CameraPrefs { photo: Some(k), video: Some(k) };
            let shared = Shared {
                mirror: Arc::default(),
                frame_in_flight: Arc::default(),
                prefs: Arc::new(Mutex::new(FormatPrefs {
                    by_camera: HashMap::from([
                        ("teste://camera-1".to_string(), escolha),
                        ("teste://camera-2".to_string(), escolha),
                    ]),
                    video_mode: modo::de_video(modo_atual),
                    controles: HashMap::new(),
                })),
                ajustes: Arc::new(Mutex::new(Ajustes { modo: modo_atual, zoom: 1.0, proporcao: 0, estabilizar: false })),
            };
            let (etx, rx) = channel();
            let etx = Mutex::new(etx);
            let voo = shared.frame_in_flight.clone();
            let notify: Notify = Arc::new(move |e| {
                if matches!(e, Event::Frame(_)) {
                    voo.store(false, Ordering::Release);
                }
                let _ = etx.lock().unwrap().send(e);
            });
            let (tx, t) = spawn(notify, shared.clone(), None, Some(cena)).unwrap();
            let dir = std::env::temp_dir().join(format!("camera-banca-{nome}-{}", std::process::id()));
            Bancada { tx, rx, shared, thread: Some(t), dir }
        }

        fn ate<T>(&self, mut f: impl FnMut(Event) -> Option<T>) -> T {
            let ini = Instant::now();
            loop {
                let e = self.rx.recv_timeout(Duration::from_secs(20)).expect("a captura parou de responder");
                if let Some(t) = f(e) {
                    return t;
                }
                assert!(ini.elapsed() < Duration::from_secs(60), "demorou demais");
            }
        }

        fn ao_vivo(&self) {
            self.ate(|e| matches!(e, Event::State(CamState::Live)).then_some(()));
        }

        fn quadros(&self, n: usize) {
            let mut i = 0;
            self.ate(|e| {
                i += matches!(e, Event::Frame(_)) as usize;
                (i >= n).then_some(())
            });
        }

        fn foto(&self) -> PathBuf {
            self.ate(|e| match e {
                Event::PhotoSaved(p, _) => Some(p),
                Event::PhotoFailed(m) => panic!("{m}"),
                _ => None,
            })
        }

        fn video(&self) -> PathBuf {
            self.ate(|e| match e {
                Event::RecordingFinished(p) => Some(p),
                Event::RecordingFailed(m) | Event::Aviso(m) => panic!("{m}"),
                _ => None,
            })
        }
    }

    impl Drop for Bancada {
        fn drop(&mut self) {
            let _ = self.tx.send(Cmd::Quit);
            if let Some(t) = self.thread.take() {
                let _ = t.join();
            }
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    #[test]
    fn foto_com_proporcao_zoom_e_nunca_espelhada() {
        let b = Bancada::nova("foto", Cena::Barras, modo::FOTO);
        b.ao_vivo();
        b.shared.mirror.store(true, Ordering::Relaxed);
        *b.shared.ajustes.lock().unwrap() = Ajustes { modo: 0, zoom: 2.0, proporcao: 4, estabilizar: false };
        b.quadros(2);
        b.tx.send(Cmd::Photo { path: b.dir.join("a.jpg"), hdr: false }).unwrap();
        let i = image::open(b.foto()).unwrap();
        assert_eq!((i.width(), i.height()), (180, 180));
    }

    #[test]
    fn video_com_pausa_foto_no_meio_e_som_em_sincronia() {
        let b = Bancada::nova("video", Cena::Paisagem, modo::VIDEO);
        b.ao_vivo();
        let ini = Instant::now();
        b.tx.send(Cmd::StartRecording { path: b.dir.join("v.mp4"), mic: Some(String::new()) }).unwrap();
        b.ate(|e| match e {
            Event::RecordingStarted(_, som) => Some(assert!(som)),
            Event::RecordingFailed(m) => panic!("{m}"),
            _ => None,
        });
        std::thread::sleep(Duration::from_millis(1200));
        b.tx.send(Cmd::Photo { path: b.dir.join("meio.jpg"), hdr: false }).unwrap();
        assert!(b.foto().exists());
        b.tx.send(Cmd::Pausar(true)).unwrap();
        std::thread::sleep(Duration::from_millis(1500));
        b.tx.send(Cmd::Pausar(false)).unwrap();
        std::thread::sleep(Duration::from_millis(1200));
        b.tx.send(Cmd::StopRecording).unwrap();
        let p = b.video();
        let total = ini.elapsed().as_secs_f64();
        assert_eq!(std::fs::read_dir(&b.dir).unwrap().count(), 2, "sobrou arquivo parcial");
        let t = video::tempos(&p).unwrap();
        let (v, a) = (t.video, t.audio);
        assert!(v.windows(2).all(|w| w[1] > w[0]), "vídeo fora de ordem");
        assert!(a.windows(2).all(|w| w[1] > w[0]), "som fora de ordem");
        // A pausa saiu do arquivo, e sem buraco no lugar dela.
        let fim = |x: &[i64]| *x.last().unwrap() as f64 / 1e7;
        assert!(fim(&v) > 1.8 && fim(&v) < total - 1.3, "vídeo com {} s de {total}", fim(&v));
        let buraco = v.windows(2).map(|w| w[1] - w[0]).max().unwrap();
        assert!(buraco < 6_000_000, "buraco de {} ms", buraco / 10_000);
        assert!((fim(&v) - fim(&a)).abs() < 0.35, "vídeo {} s e som {} s", fim(&v), fim(&a));
    }

    #[test]
    fn lapso_junta_um_quadro_por_intervalo() {
        let b = Bancada::nova("lapso", Cena::Paisagem, modo::LAPSO);
        b.ao_vivo();
        b.tx.send(Cmd::Lapso(b.dir.join("l.mp4"), Duration::from_millis(150))).unwrap();
        b.ate(|e| matches!(e, Event::Lapso(8)).then_some(()));
        b.tx.send(Cmd::StopRecording).unwrap();
        let t = video::tempos(&b.video()).unwrap();
        assert!((8..=11).contains(&t.video.len()), "{}", t.video.len());
        assert!(t.audio.is_empty());
        // Tocado a 30 quadros por segundo.
        assert!(t.video.windows(2).all(|w| (w[1] - w[0] - 333_333).abs() < 4000), "{:?}", t.video);
    }

    #[test]
    fn sequencia_e_hdr() {
        let b = Bancada::nova("seq", Cena::Paisagem, modo::FOTO);
        b.ao_vivo();
        b.tx.send(Cmd::Sequencia(b.dir.clone())).unwrap();
        b.ate(|e| matches!(e, Event::Sequencia(4, false)).then_some(()));
        b.tx.send(Cmd::PararSequencia).unwrap();
        let n = b.ate(|e| if let Event::Sequencia(n, true) = e { Some(n) } else { None });
        b.tx.send(Cmd::Photo { path: b.dir.join("hdr.jpg"), hdr: true }).unwrap();
        b.ate(|e| matches!(e, Event::Hdr(true)).then_some(()));
        // A câmera fica livre antes de as três fotos serem juntadas.
        b.ate(|e| matches!(e, Event::HdrJuntando).then_some(()));
        assert!(b.foto().ends_with("hdr.jpg"));
        assert_eq!(arquivos::listar(&b.dir).len(), n + 1);
        // Soltar logo em seguida ainda rende uma foto.
        b.tx.send(Cmd::Sequencia(b.dir.clone())).unwrap();
        b.tx.send(Cmd::PararSequencia).unwrap();
        b.ate(|e| matches!(e, Event::Sequencia(1, true)).then_some(()));
        assert!(b.foto().exists());
    }

    #[test]
    fn hdr_devolve_a_exposicao_e_controles_voltam_ao_padrao() {
        let b = Bancada::nova("ctl", Cena::Paisagem, modo::FOTO);
        let lista = |b: &Bancada| b.ate(|e| if let Event::Controles(l, _) = e { Some(l) } else { None });
        let exp = |l: &[Controle]| l.iter().find(|c| c.id == EXPOSICAO).unwrap().guardado();
        assert_eq!(exp(&lista(&b)), Guardado { valor: -5, auto: true });
        b.tx.send(Cmd::Controle(EXPOSICAO.into(), Guardado { valor: -3, auto: false })).unwrap();
        assert_eq!(exp(&lista(&b)), Guardado { valor: -3, auto: false });
        b.tx.send(Cmd::Photo { path: b.dir.join("h.jpg"), hdr: true }).unwrap();
        // Ao terminar, o aparelho é lido de novo.
        assert_eq!(exp(&lista(&b)), Guardado { valor: -3, auto: false });
        b.foto();
        b.tx.send(Cmd::ControlesDeFabrica).unwrap();
        let l = lista(&b);
        assert!(l.iter().all(|c| c.guardado() == c.de_fabrica()));
    }

    #[test]
    fn minimizada_solta_a_camera_mas_nao_corta_video() {
        let b = Bancada::nova("susp", Cena::Paisagem, modo::VIDEO);
        b.ao_vivo();
        b.tx.send(Cmd::Suspender(true)).unwrap();
        b.ate(|e| matches!(e, Event::State(CamState::Suspensa)).then_some(()));
        std::thread::sleep(Duration::from_millis(200));
        assert!(b.rx.try_iter().all(|e| !matches!(e, Event::Frame(_))), "ainda chegam quadros");
        b.tx.send(Cmd::Suspender(false)).unwrap();
        b.ao_vivo();
        b.tx.send(Cmd::StartRecording { path: b.dir.join("x.mp4"), mic: None }).unwrap();
        b.quadros(5);
        b.tx.send(Cmd::Suspender(true)).unwrap();
        b.quadros(5);
        // Trocar de câmera conclui o vídeo em vez de perdê-lo.
        b.tx.send(Cmd::Select(1)).unwrap();
        assert!(b.video().exists());
        b.ate(|e| matches!(e, Event::Devices(_, 1)).then_some(()));
        b.ao_vivo();
    }

    #[test]
    fn documento_e_codigos_pela_thread() {
        let b = Bancada::nova("doc", Cena::Documento, modo::DOCUMENTO);
        b.ao_vivo();
        b.ate(|e| matches!(e, Event::Bordas(Some(_))).then_some(()));
        b.tx.send(Cmd::Documento).unwrap();
        let (q, c) = b.ate(|e| if let Event::Documento(q, c) = e { Some((q, c)) } else { None });
        let r = documento::corrigir(&q, &c.expect("cantos"), 2000).unwrap();
        assert!(r.w > 100 && r.h > 100);
        drop(b);
        let b = Bancada::nova("cod", Cena::Barras, modo::CODIGOS);
        let t = b.ate(|e| if let Event::Qr(Some(f)) = e { Some(f.text) } else { None });
        assert_eq!(t, "7891000315507");
    }

    #[test]
    fn panorama_pela_thread() {
        let b = Bancada::nova("pano", Cena::Panorama, modo::PANORAMA);
        b.ao_vivo();
        b.tx.send(Cmd::Panorama).unwrap();
        b.ate(|e| matches!(e, Event::Panorama(5.., ..)).then_some(()));
        b.tx.send(Cmd::ConcluirPanorama(b.dir.join("p.jpg"))).unwrap();
        let i = image::open(b.foto()).unwrap();
        assert!(i.width() > 400, "{}x{}", i.width(), i.height());
    }

    #[test]
    fn situacoes_sem_imagem() {
        for (c, e) in [(Cena::SemCamera, CamState::NoCamera), (Cena::Bloqueada, CamState::Denied), (Cena::EmUso, CamState::InUse)] {
            let b = Bancada::nova("sit", c, modo::FOTO);
            b.ate(|x| matches!(&x, Event::State(s) if *s == e).then_some(()));
            b.tx.send(Cmd::Photo { path: b.dir.join("n.jpg"), hdr: false }).unwrap();
            b.ate(|x| matches!(x, Event::PhotoFailed(_)).then_some(()));
        }
    }
}
