//! Liga a janela às duas threads (desenho e leitura): o que está aberto, comandos, teclado, mouse.

use crate::desenho::{self, Falha, MAX_PONTOS, Oficina, Pedido, Tipo, Trabalho};
use crate::folha::{Alvo, Link, Opcoes, Procura, Ret};
use crate::guarda::{Ajustes, Recente, erro_disco, grava};
use crate::leitura::{self, Busca, FolhaLida, Info, Leitor};
use crate::vista::{Ajuste, Vista, gira};
use crate::{App, Est, MarcaUi, MiniUi, PagUi, PropUi, RecUi, SumUi, impressao, sistema};
use fluent::tema::{self, Evento};
use slint::platform::Key;
use slint::{ComponentHandle, Image, Model, ModelRc, Rgb8Pixel, SharedPixelBuffer, SharedString, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const MAX_ARQUIVO: u64 = 1 << 30;
const MAX_ACHADOS: usize = 10_000;
/// Memória dos desenhos guardados.
const MAX_FOTOS: usize = 128 << 20;
const PASSO_MINI: f64 = 174.;
const PASSO_SUM: f64 = 34.;

type Foto = SharedPixelBuffer<Rgb8Pixel>;
/// Página e posição entre as letras dela.
type Pos = (usize, usize);

struct Aberto {
    caminho: PathBuf,
    nome: String,
    tipo: Tipo,
    bytes: Arc<Vec<u8>>,
    /// O arquivo tem o sinal de cifrado: sem ler as permissões, não se imprime nem copia.
    cifrado: bool,
    pronto: bool,
    info: Option<Info>,
    /// Por que o texto não está disponível.
    sem_texto: Option<String>,
}

struct Desenhada {
    img: Image,
    w: u32,
    h: u32,
    corte: Ret,
}

#[derive(Default)]
struct Achando {
    texto: String,
    op: Opcoes,
    id: u64,
    achados: BTreeMap<usize, Vec<(usize, usize)>>,
    total: usize,
    atual: Option<(usize, usize)>,
    andando: bool,
    /// Mostrar o achado atual assim que o texto da página dele chegar.
    mostrar: bool,
}

#[derive(Default)]
struct Mouse {
    desceu: bool,
    x: f64,
    y: f64,
    ini: (f64, f64),
    mexeu: bool,
    link: Option<Link>,
    /// Quando e onde foi o último clique, e quantos seguidos.
    ultimo: Option<(Instant, f64, f64, u32)>,
}

struct Estado {
    aj: Ajustes,
    ger: u64,
    doc: Option<Aberto>,
    v: Vista,
    fotos: HashMap<usize, Desenhada>,
    nitidas: HashMap<usize, Desenhada>,
    minis: HashMap<usize, Image>,
    erros: HashSet<usize>,
    folhas: HashMap<usize, Arc<FolhaLida>>,
    /// Onde começou e onde está a seleção.
    sel: Option<(Pos, Pos)>,
    mouse: Mouse,
    b: Achando,
    aberto_sum: Vec<bool>,
    sum_vis: Vec<usize>,
    pagina: usize,
    /// Lugar para onde ir quando a área da janela for conhecida.
    restaura: Option<(usize, f32)>,
    tela: i32,
    painel: i32,
    imprimindo: Option<Arc<AtomicBool>>,
    endereco: String,
}

struct Modelos {
    pags: Rc<VecModel<PagUi>>,
    marcas: Rc<VecModel<MarcaUi>>,
    minis: Rc<VecModel<MiniUi>>,
    sum: Rc<VecModel<SumUi>>,
}

#[derive(Clone)]
pub struct Janela {
    ui: slint::Weak<App>,
    st: Rc<RefCell<Estado>>,
    m: Rc<Modelos>,
    oficina: Oficina,
    leitor: Leitor,
    aviso: Rc<Timer>,
    espera_busca: Rc<Timer>,
    arrasto: Rc<Timer>,
    guarda: Rc<Timer>,
}

thread_local! {
    static ABERTA: RefCell<Option<Janela>> = const { RefCell::new(None) };
}

/// Roda `f` na interface, vindo de outra thread.
fn na_ui(f: impl FnOnce(&Janela) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(j) = Janela::aberta() {
            f(&j);
        }
    });
}
fn no_fundo(f: impl FnOnce() + Send + 'static) {
    if std::thread::Builder::new().name("arquivo".into()).spawn(f).is_err() {
        na_ui(|j| {
            j.est(|g| g.set_abrindo(false));
            j.erro("Sem memória", "Feche outros programas e tente de novo.");
        });
    }
}
fn nome_de(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.to_string_lossy().into_owned())
}
/// Troca só as linhas que mudaram: refazer a lista toda recriaria os elementos da tela.
fn acerta<T: Clone + PartialEq + 'static>(m: &VecModel<T>, v: Vec<T>) {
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

/// O tipo pelo conteúdo, não pela extensão.
pub fn tipo_de(b: &[u8]) -> Option<Tipo> {
    if b.starts_with(b"PK\x03\x04") {
        return Some(Tipo::Xps);
    }
    b.get(..b.len().min(1024))?.windows(5).any(|w| w == b"%PDF-").then_some(Tipo::Pdf)
}

fn le_arquivo(p: &Path) -> Result<(Vec<u8>, Tipo), String> {
    let m = std::fs::metadata(p).map_err(|e| erro_disco(&e))?;
    if !m.is_file() {
        return Err("Isto é uma pasta, não um documento.".into());
    }
    if m.len() > MAX_ARQUIVO {
        return Err("O arquivo passa de 1 GB e não cabe com folga na memória.".into());
    }
    let b = std::fs::read(p).map_err(|e| erro_disco(&e))?;
    let t = tipo_de(&b).ok_or("O arquivo não é um PDF, XPS ou OXPS (ou está vazio ou estragado).")?;
    Ok((b, t))
}

impl Estado {
    /// Tamanho da página inteira em pontos físicos, já girada.
    fn inteira(&self, i: usize, esc: f64) -> Option<(f64, f64)> {
        let p = self.v.onde(i)?;
        Some(((p[2] * esc).round().max(1.), (p[3] * esc).round().max(1.)))
    }
    fn troca(&self, w: f64, h: f64) -> (f64, f64) {
        if self.v.giro % 2 == 0 { (w, h) } else { (h, w) }
    }
    /// O desenho ideal da página: ela toda, ou reduzida quando o zoom passa do limite.
    fn ideal(&self, i: usize, esc: f64) -> Option<(Pedido, bool)> {
        let (w, h) = self.inteira(i, esc)?;
        let k = (MAX_PONTOS as f64 / (w * h)).sqrt().min(16_000. / w.max(h));
        // Com o pedaço nítido por cima, a página de baixo pode ser mais leve.
        let k = if k < 1. { k * 0.6 } else { 1. };
        let (pw, ph) = self.troca((w * k).round(), (h * k).round());
        Some((Pedido { pag: i, w: pw.max(1.) as u32, h: ph.max(1.) as u32, giro: self.v.giro, corte: None, mini: false }, k < 1.))
    }
    /// O pedaço visível, com folga, alinhado aos pontos da página.
    fn pedaco(&self, i: usize, esc: f64) -> Option<Pedido> {
        let (w, h) = self.inteira(i, esc)?;
        let (w, h) = self.troca(w, h);
        let area = self.v.larg * self.v.alt * esc * esc;
        let folga = if area * 2.25 < 12e6 { 0.25 } else { 0.05 };
        let r = self.v.pedaco(i, folga)?;
        let (x0, y0) = ((r[0] as f64 * w).floor(), (r[1] as f64 * h).floor());
        let (x1, y1) = ((r[2] as f64 * w).ceil().min(w), (r[3] as f64 * h).ceil().min(h));
        if x1 - x0 < 1. || y1 - y0 < 1. {
            return None;
        }
        let corte = [(x0 / w) as f32, (y0 / h) as f32, (x1 / w) as f32, (y1 / h) as f32];
        Some(Pedido { pag: i, w: (x1 - x0) as u32, h: (y1 - y0) as u32, giro: self.v.giro, corte: Some(corte), mini: false })
    }
    /// O pedaço nítido guardado ainda serve: cobre o que se vê, na mesma escala.
    fn serve(&self, i: usize, esc: f64) -> bool {
        let (Some(n), Some(v), Some((w, _))) = (self.nitidas.get(&i), self.v.pedaco(i, 0.), self.inteira(i, esc)) else { return false };
        let (lw, _) = self.troca(w, 0.);
        let lw = if self.v.giro % 2 == 0 { lw } else { self.inteira(i, esc).map_or(0., |t| t.1) };
        let escala = n.w as f64 / (n.corte[2] - n.corte[0]).max(1e-6) as f64;
        (escala / lw.max(1.) - 1.).abs() < 0.01 && (0..2).all(|k| n.corte[k] <= v[k] + 1e-4 && n.corte[k + 2] >= v[k + 2] - 1e-4)
    }
    fn mini_tam(&self, i: usize) -> (f64, f64) {
        let (w, h) = self.v.tam.get(i).copied().unwrap_or((816., 1056.));
        let (w, h) = self.troca(w as f64, h as f64);
        let k = (110. / w).min(140. / h);
        ((w * k).round().max(4.), (h * k).round().max(4.))
    }
    fn limpa_fotos(&mut self) {
        self.fotos.clear();
        self.nitidas.clear();
        self.minis.clear();
    }
    /// Solta os desenhos e textos mais longe do que se vê.
    fn poda(&mut self) {
        let vis = self.v.visiveis();
        let longe = |i: usize| if i < vis.start { vis.start - i } else { i.saturating_sub(vis.end.saturating_sub(1)) };
        self.nitidas.retain(|i, _| longe(*i) == 0);
        let mut v: Vec<(usize, usize)> = self.fotos.iter().map(|(i, f)| (*i, f.w as usize * f.h as usize * 3)).collect();
        v.sort_by_key(|x| longe(x.0));
        let mut soma = 0;
        for (i, n) in v {
            soma += n;
            if longe(i) > 0 && (soma > MAX_FOTOS || longe(i) > 12) {
                self.fotos.remove(&i);
            }
        }
        if self.folhas.len() > 40 {
            self.folhas.retain(|i, _| longe(*i) <= 12);
        }
        if self.minis.len() > 240 {
            let c = self.pagina;
            self.minis.retain(|i, _| i.abs_diff(c) < 90);
        }
    }
    fn selecao(&self) -> Option<(Pos, Pos)> {
        let (a, b) = self.sel?;
        (a != b).then(|| (a.min(b), a.max(b)))
    }
    /// Do trecho selecionado, o que cai na página: de qual letra até qual.
    fn sel_na(&self, i: usize) -> Option<(usize, usize)> {
        let (a, b) = self.selecao()?;
        if i < a.0 || i > b.0 {
            return None;
        }
        Some((if i == a.0 { a.1 } else { 0 }, if i == b.0 { b.1 } else { usize::MAX }))
    }
    fn link_em(&self, x: f64, y: f64) -> Option<Link> {
        let (i, fx, fy) = self.v.no_papel(x, y, false)?;
        let f = self.folhas.get(&i)?;
        // O último é o que está por cima.
        f.links.iter().rev().find(|l| fx >= l.caixa[0] && fx <= l.caixa[2] && fy >= l.caixa[1] && fy <= l.caixa[3]).cloned()
    }
    fn pos_em(&self, x: f64, y: f64) -> Option<(Pos, f32, f32)> {
        let (i, fx, fy) = self.v.no_papel(x, y, true)?;
        Some(((i, self.folhas.get(&i)?.texto.posicao(fx, fy)?), fx, fy))
    }
    fn refaz_sumario(&mut self) {
        self.sum_vis.clear();
        let Some(info) = self.doc.as_ref().and_then(|d| d.info.as_ref()) else { return };
        let mut fechado: Option<usize> = None;
        for (i, s) in info.sumario.iter().enumerate() {
            if fechado.is_some_and(|n| s.nivel > n) {
                continue;
            }
            fechado = (!self.aberto_sum.get(i).copied().unwrap_or(true)).then_some(s.nivel);
            self.sum_vis.push(i);
        }
    }
    /// O capítulo (entre os que aparecem) onde está a página atual.
    fn capitulo(&self) -> Option<usize> {
        let info = self.doc.as_ref()?.info.as_ref()?;
        let mut m: Option<(usize, usize)> = None;
        for &i in &self.sum_vis {
            if let Some(Alvo::Pagina(p, _)) = info.sumario.get(i)?.alvo {
                if p <= self.pagina && m.is_none_or(|m| p >= m.0) {
                    m = Some((p, i));
                }
            }
        }
        m.map(|m| m.1)
    }
}

impl Janela {
    pub fn aberta() -> Option<Janela> {
        ABERTA.with(|a| a.borrow().clone())
    }
    pub fn ui(&self) -> Option<App> {
        self.ui.upgrade()
    }
    fn est(&self, f: impl FnOnce(Est)) {
        if let Some(u) = self.ui() {
            f(u.global::<Est>());
        }
    }
    fn escala(&self) -> f64 {
        self.ui().map_or(1., |u| u.window().scale_factor() as f64).clamp(0.5, 8.)
    }

    pub fn nova(ui: &App) -> Janela {
        let oficina = Oficina::nova(|a| match a {
            desenho::Aviso::Aberto { ger, r } => na_ui(move |j| j.abriu(ger, r)),
            desenho::Aviso::Tamanhos { ger, de, v } => na_ui(move |j| j.mediu(ger, de, v)),
            desenho::Aviso::Pronto { ger, ped, r } => {
                let r = r.map(|q| Foto::clone_from_slice(&q.px, q.w, q.h));
                na_ui(move |j| j.desenhou(ger, ped, r));
            }
            desenho::Aviso::Imprimindo { feitas, total } => na_ui(move |j| j.est(|g| g.set_imprimindo(slint::format!("Imprimindo a página {} de {total}", feitas + 1)))),
            desenho::Aviso::Impresso(r) => na_ui(move |j| j.imprimiu(r)),
        });
        let leitor = Leitor::novo(|a| match a {
            leitura::Aviso::Aberto { ger, r } => na_ui(move |j| j.leu(ger, r)),
            leitura::Aviso::Pagina { ger, pag, f } => na_ui(move |j| j.leu_pagina(ger, pag, f)),
            leitura::Aviso::Achados { id, pag, v } => na_ui(move |j| j.achou(id, pag, v)),
            leitura::Aviso::Andou { id, feitas, total, com_texto, sem_mapa } => na_ui(move |j| j.andou(id, feitas, total, com_texto, sem_mapa)),
            leitura::Aviso::Copiado(s) => na_ui(move |j| match sistema::copia(&s) {
                Ok(()) => j.ok("Texto copiado", &slint::format!("{} letras", s.chars().count())),
                Err(e) => j.erro("Não copiou", &e),
            }),
        });
        let aj = Ajustes::le();
        let painel = aj.painel;
        let st = Estado {
            aj,
            ger: 0,
            doc: None,
            v: Vista::default(),
            fotos: HashMap::new(),
            nitidas: HashMap::new(),
            minis: HashMap::new(),
            erros: HashSet::new(),
            folhas: HashMap::new(),
            sel: None,
            mouse: Mouse::default(),
            b: Achando::default(),
            aberto_sum: vec![],
            sum_vis: vec![],
            pagina: 0,
            restaura: None,
            tela: 0,
            painel,
            imprimindo: None,
            endereco: String::new(),
        };
        let m = Modelos { pags: Rc::default(), marcas: Rc::default(), minis: Rc::default(), sum: Rc::default() };
        let j = Janela { ui: ui.as_weak(), st: Rc::new(RefCell::new(st)), m: Rc::new(m), oficina, leitor, aviso: Rc::default(), espera_busca: Rc::default(), arrasto: Rc::default(), guarda: Rc::default() };
        let g = ui.global::<Est>();
        g.set_paginas(j.m.pags.clone().into());
        g.set_marcas(j.m.marcas.clone().into());
        g.set_minis(j.m.minis.clone().into());
        g.set_sumario(j.m.sum.clone().into());
        g.set_painel(painel);
        macro_rules! liga {
            ($on:ident, |$j:ident $(, $a:ident)*| $c:expr) => {{
                let k = j.clone();
                g.$on(move |$($a),*| { let $j = &k; $c });
            }};
        }
        liga!(on_comando, |j, c| j.comando(&c));
        liga!(on_tecla, |j, t, s, c, a| j.tecla(&t, s, c, a));
        liga!(on_area, |j, w, h| j.area(w as f64, h as f64));
        liga!(on_ponteiro, |j, q, x, y, s| j.ponteiro(q, x as f64, y as f64, s));
        liga!(on_roda, |j, dx, dy, c, s, x, y| j.roda(dx as f64, dy as f64, c, s, x as f64, y as f64));
        liga!(on_barra, |j, h, p| {
            {
                let v = &mut j.st.borrow_mut().v;
                if h {
                    v.x = p as f64 * (v.tot_w - v.larg).max(0.);
                } else {
                    v.y = p as f64 * (v.tot_h - v.alt).max(0.);
                }
            }
            j.pinta();
        });
        liga!(on_ir_pagina, |j, t| {
            j.foca();
            let total = j.st.borrow().v.tam.len();
            match t.trim().parse::<usize>() {
                Ok(n) if n >= 1 && n <= total => j.vai(n - 1, 0.),
                _ => j.atencao("Página inexistente", &format!("O documento vai da página 1 à {total}.")),
            }
        });
        liga!(on_painel_rolou, |j| j.pinta());
        liga!(on_buscar, |j, t| {
            j.st.borrow_mut().b.texto = t.to_string();
            let k = j.clone();
            j.espera_busca.start(TimerMode::SingleShot, Duration::from_millis(250), move || k.busca());
        });
        liga!(on_imprimir, |j, q, t, a| j.imprime(q, &t, a));
        liga!(on_d_ok, |j, t| j.confirma(&t));
        ABERTA.with(|a| *a.borrow_mut() = Some(j.clone()));
        // De tempos em tempos, para uma queda não perder a página.
        let k = j.clone();
        j.guarda.start(TimerMode::Repeated, Duration::from_secs(30), move || k.lembra());
        j.mostra_recentes();
        j
    }

    // ------------------------------------------------------------ avisos

    fn mostra(&self, ev: Evento, titulo: &str, texto: &str) {
        self.est(|g| {
            g.set_t_tipo(match ev {
                Evento::Ok => 0,
                Evento::Atencao => 1,
                Evento::Erro => 2,
            });
            g.set_t_titulo(titulo.into());
            g.set_t_texto(texto.into());
            g.set_t_ver(true);
        });
        tema::evento(ev);
        let j = self.clone();
        let ms = if texto.len() > 60 { 6000 } else { 3500 };
        self.aviso.start(TimerMode::SingleShot, Duration::from_millis(ms), move || j.est(|g| g.set_t_ver(false)));
    }
    fn ok(&self, titulo: &str, texto: &str) {
        self.mostra(Evento::Ok, titulo, texto);
    }
    fn atencao(&self, titulo: &str, texto: &str) {
        self.mostra(Evento::Atencao, titulo, texto);
    }
    fn erro(&self, titulo: &str, texto: &str) {
        self.mostra(Evento::Erro, titulo, texto);
    }
    fn foca(&self) {
        self.est(|g| g.set_vez_foco(g.get_vez_foco().wrapping_add(1)));
    }
    fn dialogo(&self, nome: &str) {
        self.est(|g| {
            g.set_d_erro("".into());
            g.set_dialogo(nome.into());
        });
    }
    fn vai_para_tela(&self, t: i32) {
        self.st.borrow_mut().tela = t;
        self.est(|g| g.set_tela(t));
        self.foca();
    }

    // ------------------------------------------------------------ abrir e fechar

    pub fn abre(&self, p: PathBuf) {
        if self.ocupada() {
            return;
        }
        let p = std::path::absolute(&p).unwrap_or(p);
        self.est(|g| {
            g.set_abrindo(true);
            g.set_erro("".into());
            g.set_dialogo("".into());
            g.set_andamento("Abrindo".into());
        });
        no_fundo(move || {
            let r = le_arquivo(&p);
            na_ui(move |j| {
                j.est(|g| {
                    g.set_abrindo(false);
                    g.set_andamento("".into());
                });
                match r {
                    Ok((b, t)) => j.recebe(p, b, t),
                    // Quem já estava lendo um documento continua nele.
                    Err(e) => j.nao_abriu(&p, &e),
                }
            });
        });
    }
    fn nao_abriu(&self, p: &Path, e: &str) {
        if self.st.borrow().doc.is_some() {
            self.erro("Não deu para abrir", &format!("{}: {e}", nome_de(p)));
        } else {
            self.est(|g| g.set_erro(slint::format!("{}: {e}", nome_de(p))));
            self.vai_para_tela(0);
        }
    }
    /// Trocar de documento no meio da impressão deixaria a impressora sem as páginas.
    fn ocupada(&self) -> bool {
        let sim = self.st.borrow().imprimindo.is_some();
        if sim {
            self.atencao("Imprimindo", "Espere a impressão terminar, ou cancele.");
        }
        sim
    }
    fn recebe(&self, p: PathBuf, b: Vec<u8>, tipo: Tipo) {
        self.fecha();
        let cifrado = tipo == Tipo::Pdf && b.windows(8).any(|w| w == b"/Encrypt");
        self.est(|g| {
            g.set_nome(nome_de(&p).into());
            g.set_tipo(if tipo == Tipo::Pdf { "PDF" } else { "XPS" }.into());
            g.set_abrindo(true);
        });
        self.st.borrow_mut().doc = Some(Aberto { nome: nome_de(&p), caminho: p, tipo, bytes: Arc::new(b), cifrado, pronto: false, info: None, sem_texto: None });
        self.tenta(String::new());
    }
    /// Abre o documento recebido com esta senha, que não fica guardada em lugar nenhum daqui.
    fn tenta(&self, senha: String) {
        let mut s = self.st.borrow_mut();
        s.ger += 1;
        let ger = s.ger;
        let Some(d) = &s.doc else { return };
        self.oficina.abre(ger, d.bytes.clone(), d.caminho.clone(), d.tipo, senha.clone());
        self.leitor.abre(ger, d.bytes.clone(), d.tipo, senha);
    }
    fn abriu(&self, ger: u64, r: Result<(Vec<(f32, f32)>, usize), Falha>) {
        if ger != self.st.borrow().ger {
            return;
        }
        self.est(|g| g.set_abrindo(false));
        match r {
            Ok((v, total)) => {
                let painel = {
                    let mut s = self.st.borrow_mut();
                    let s = &mut *s;
                    let Some(d) = &mut s.doc else { return };
                    d.pronto = true;
                    let rec = s.aj.acha(&d.caminho).cloned();
                    let resto = v.last().copied().unwrap_or((816., 1056.));
                    s.v = Vista { tam: v, ..Default::default() };
                    s.v.tam.resize(total, resto);
                    if let Some(r) = rec {
                        s.v.dupla = r.dupla;
                        s.v.capa = r.capa;
                        s.v.ajuste = [Ajuste::Largura, Ajuste::Pagina, Ajuste::Livre][r.ajuste.min(2) as usize];
                        s.v.zoom = if r.zoom > 0. { r.zoom.clamp(0.1, 5.) } else { 1. };
                        s.restaura = Some((r.pagina.min(total.saturating_sub(1)), r.altura.clamp(0., 1.)));
                    }
                    s.painel
                };
                self.est(|g| {
                    g.set_total(total as i32);
                    g.set_dialogo("".into());
                    g.set_painel(painel);
                    g.set_lendo(true);
                });
                self.vai_para_tela(1);
                self.confere_total();
                self.lembra();
                self.pinta();
            }
            Err(Falha::Senha) => {
                let ja = self.ui().is_some_and(|u| u.global::<Est>().get_dialogo() == "senha");
                self.est(|g| {
                    g.set_d_erro("".into());
                    g.set_dialogo("senha".into());
                    if ja {
                        g.set_d_erro("Senha errada. Tente de novo.".into());
                    }
                });
            }
            Err(e) => {
                let texto = match e {
                    Falha::SemXps => "este Windows está sem o componente que desenha XPS. Ele pode ser ligado em Configurações, Sistema, Recursos opcionais (Visualizador XPS).".to_string(),
                    Falha::Ruim(s) => s,
                    Falha::Senha => String::new(),
                };
                let p = self.st.borrow().doc.as_ref().map(|d| d.caminho.clone()).unwrap_or_default();
                self.fecha();
                self.nao_abriu(&p, &texto);
            }
        }
    }
    fn mediu(&self, ger: u64, de: usize, v: Vec<(f32, f32)>) {
        {
            let mut s = self.st.borrow_mut();
            if ger != s.ger {
                return;
            }
            let mut mudou = false;
            for (i, t) in v.into_iter().enumerate() {
                if let Some(x) = s.v.tam.get_mut(de + i) {
                    mudou |= *x != t;
                    *x = t;
                }
            }
            if !mudou {
                return;
            }
            s.v.refaz();
        }
        self.pinta();
    }
    /// Se o leitor de texto contou outro número de páginas, ele leu outra coisa: não serve.
    fn confere_total(&self) {
        let mut s = self.st.borrow_mut();
        let total = s.v.tam.len();
        if let Some(d) = &mut s.doc {
            if d.pronto && d.info.as_ref().is_some_and(|i| i.paginas != total) {
                d.sem_texto = Some("O texto deste arquivo não pôde ser lido com segurança.".into());
            }
        }
    }
    fn leu(&self, ger: u64, r: Result<Info, Falha>) {
        {
            let mut s = self.st.borrow_mut();
            let s = &mut *s;
            if ger != s.ger {
                return;
            }
            let Some(d) = &mut s.doc else { return };
            match r {
                Ok(i) => {
                    s.aberto_sum = i.sumario.iter().map(|x| x.aberto).collect();
                    d.info = Some(i);
                    d.sem_texto = None;
                }
                Err(e) => {
                    d.sem_texto = Some(match e {
                        Falha::Senha => "A proteção deste arquivo não deixa ler o texto.".into(),
                        _ => "O texto deste arquivo não pôde ser lido.".into(),
                    });
                }
            }
            s.refaz_sumario();
        }
        self.confere_total();
        let tem = !self.st.borrow().sum_vis.is_empty();
        self.est(|g| {
            g.set_lendo(false);
            g.set_tem_sumario(tem);
        });
        self.pinta();
        if self.ui().is_some_and(|u| u.global::<Est>().get_busca()) {
            self.busca();
        }
    }
    /// Guarda onde a leitura está.
    pub fn lembra(&self) {
        let mut s = self.st.borrow_mut();
        let s = &mut *s;
        let Some(d) = s.doc.as_ref().filter(|d| d.pronto) else { return };
        if !s.aj.lembrar {
            return;
        }
        let i = s.v.atual();
        let altura = s.v.onde(i).filter(|_| s.v.giro == 0).map_or(0., |p| ((-p[1] + 12.) / p[3].max(1.)).clamp(0., 1.) as f32);
        // Antes de a janela aparecer não há lugar novo: vale o que estava guardado.
        let (pagina, altura) = s.restaura.unwrap_or((i, altura));
        let r = Recente {
            caminho: d.caminho.clone(),
            pagina,
            altura,
            total: s.v.tam.len(),
            ajuste: match s.v.ajuste {
                Ajuste::Largura => 0,
                Ajuste::Pagina => 1,
                Ajuste::Livre => 2,
            },
            zoom: s.v.zoom,
            dupla: s.v.dupla,
            capa: s.v.capa,
        };
        if s.aj.recentes.first() == Some(&r) {
            return;
        }
        s.aj.poe(r);
        // Sem conseguir gravar, só a posição se perde: não vale interromper a leitura.
        let _ = s.aj.grava();
    }
    fn fecha(&self) {
        self.lembra();
        self.espera_busca.stop();
        self.arrasto.stop();
        self.oficina.fecha();
        self.leitor.fecha();
        {
            let mut s = self.st.borrow_mut();
            s.ger += 1;
            s.doc = None;
            s.v = Vista::default();
            s.limpa_fotos();
            s.erros.clear();
            s.folhas.clear();
            s.sel = None;
            s.mouse = Mouse::default();
            s.b = Achando { op: s.b.op, id: s.b.id + 1, ..Default::default() };
            s.aberto_sum.clear();
            s.sum_vis.clear();
            s.pagina = 0;
            s.restaura = None;
        }
        self.est(|g| {
            g.set_busca(false);
            g.set_cheia(false);
            g.set_tem_sumario(false);
            g.set_mini_y(0.);
            g.set_sum_y(0.);
            g.set_abrindo(false);
            g.set_andamento("".into());
            g.set_dica_link("".into());
        });
        self.mostra_recentes();
    }
    fn mostra_recentes(&self) {
        let s = self.st.borrow();
        let v: Vec<RecUi> = s
            .aj
            .recentes
            .iter()
            .map(|r| {
                let pasta = r.caminho.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
                RecUi { nome: nome_de(&r.caminho).into(), detalhe: slint::format!("Página {} de {}  ·  {pasta}", r.pagina + 1, r.total.max(r.pagina + 1)) }
            })
            .collect();
        let lembrar = s.aj.lembrar;
        drop(s);
        self.est(|g| {
            g.set_recentes(ModelRc::new(VecModel::from(v)));
            g.set_lembrar(lembrar);
        });
    }

    // ------------------------------------------------------------ desenhar a tela

    fn area(&self, w: f64, h: f64) {
        {
            let mut s = self.st.borrow_mut();
            if w < 1. || h < 1. {
                return;
            }
            s.v.redimensiona(w, h);
            if let Some((p, a)) = s.restaura.take() {
                s.v.vai(p, a);
            }
        }
        self.pinta();
    }

    /// Refaz o que a janela mostra e pede às threads o que falta.
    fn pinta(&self) {
        let Some(ui) = self.ui() else { return };
        let g = ui.global::<Est>();
        let esc = self.escala();
        let mut s = self.st.borrow_mut();
        let s = &mut *s;
        if s.tela != 1 || !s.doc.as_ref().is_some_and(|d| d.pronto) || s.v.larg < 1. {
            return;
        }
        s.poda();
        let vis = s.v.visiveis();
        let red = |x: f64| ((x * esc).round() / esc) as f32;

        // ---- páginas
        let mut quer: Vec<Pedido> = vec![];
        let mut depois: Vec<Pedido> = vec![];
        let mut pags = vec![];
        for i in vis.clone() {
            let (Some(p), Some((ideal, grande))) = (s.v.onde(i), s.ideal(i, esc)) else { continue };
            let (w, h) = (red(p[2]), red(p[3]));
            let mut u = PagUi { n: i as i32 + 1, x: red(p[0]), y: red(p[1]), w, h, erro: s.erros.contains(&i), ..Default::default() };
            let foto = s.fotos.get(&i);
            if let Some(f) = foto {
                u.tem = true;
                u.foto = f.img.clone();
            }
            if foto.is_none_or(|f| (f.w, f.h) != (ideal.w, ideal.h)) && !u.erro {
                quer.push(ideal);
            }
            if grande && !u.erro {
                if s.serve(i, esc)
                    && let Some(n) = s.nitidas.get(&i)
                {
                    let c = gira(n.corte, s.v.giro);
                    u.tem_r = true;
                    (u.rx, u.ry, u.rw, u.rh) = (c[0] * w, c[1] * h, (c[2] - c[0]) * w, (c[3] - c[1]) * h);
                    u.rec = n.img.clone();
                } else if let Some(p) = s.pedaco(i, esc) {
                    depois.push(p);
                }
            }
            pags.push(u);
        }
        // Com uma página já na tela, o pedaço nítido vem antes de refazer o fundo dela.
        if quer.iter().all(|p| s.fotos.contains_key(&p.pag)) {
            depois.append(&mut quer);
            quer = depois;
        } else {
            quer.append(&mut depois);
        }

        // ---- seleção e achados
        let mut marcas = vec![];
        for i in vis.clone() {
            let Some(f) = s.folhas.get(&i) else { continue };
            let mut poe = |a: usize, b: usize, tipo: i32| {
                for r in f.texto.retangulos(a, b) {
                    if marcas.len() >= 3000 {
                        return;
                    }
                    if let Some(t) = s.v.na_tela(i, r)
                        && t[3] > 0.
                        && t[1] < s.v.alt
                    {
                        marcas.push(MarcaUi { x: t[0] as f32, y: t[1] as f32, w: (t[2] - t[0]) as f32, h: (t[3] - t[1]) as f32, tipo });
                    }
                }
            };
            for (k, (a, b)) in s.b.achados.get(&i).into_iter().flatten().enumerate() {
                poe(*a, *b, if s.b.atual == Some((i, k)) { 2 } else { 1 });
            }
            if let Some((a, b)) = s.sel_na(i) {
                poe(a, b, 0);
            }
        }

        // ---- barras e contadores
        let v = &s.v;
        let barra = |p: f64, vista: f64, tot: f64| if tot <= vista + 0.5 { (0., 1.) } else { ((p / (tot - vista)) as f32, (vista / tot) as f32) };
        let (vp, vt) = barra(v.y, v.alt, v.tot_h);
        let (hp, ht) = barra(v.x, v.larg, v.tot_w);
        g.set_sv_pos(vp);
        g.set_sv_tam(vt);
        g.set_sh_pos(hp);
        g.set_sh_tam(ht);
        g.set_zoom(slint::format!("{}%", (v.zoom * 100.).round()));
        g.set_ajuste(match v.ajuste {
            Ajuste::Largura => 0,
            Ajuste::Pagina => 1,
            Ajuste::Livre => 2,
        });
        g.set_dupla(v.dupla);
        g.set_capa(v.capa);
        let total = v.tam.len();
        let atual = v.atual();
        let mudou_pagina = atual != s.pagina;
        s.pagina = atual;
        g.set_pagina(atual as i32 + 1);

        // ---- painel
        let faixa = |y: f32, alt: f32, passo: f64, n: usize| {
            let a = ((-y as f64) / passo).floor().max(0.) as usize;
            let b = ((-y as f64 + alt as f64) / passo).ceil().max(0.) as usize;
            a.min(n)..b.min(n)
        };
        let mut minis = vec![];
        if s.painel == 1 {
            g.set_mini_total((total as f64 * PASSO_MINI) as f32);
            let alt = g.get_mini_alt();
            if mudou_pagina && alt > PASSO_MINI as f32 {
                let topo = (atual as f64 * PASSO_MINI) as f32;
                let y = -g.get_mini_y();
                if topo < y || topo + PASSO_MINI as f32 > y + alt {
                    let max = (total as f64 * PASSO_MINI) as f32 - alt;
                    g.set_mini_y(-(topo - (alt - PASSO_MINI as f32) / 2.).clamp(0., max.max(0.)));
                }
            }
            for i in faixa(g.get_mini_y(), alt, PASSO_MINI, total) {
                let (w, h) = s.mini_tam(i);
                let img = s.minis.get(&i);
                if img.is_none() && !s.erros.contains(&i) {
                    let (pw, ph) = s.troca((w * esc).round(), (h * esc).round());
                    quer.push(Pedido { pag: i, w: pw as u32, h: ph as u32, giro: s.v.giro, corte: None, mini: true });
                }
                minis.push(MiniUi { pag: i as i32 + 1, y: (i as f64 * PASSO_MINI) as f32, w: w as f32, h: h as f32, tem: img.is_some(), foto: img.cloned().unwrap_or_default(), atual: i == atual });
            }
        }
        let mut sum = vec![];
        if s.painel == 2
            && let Some(info) = s.doc.as_ref().and_then(|d| d.info.as_ref())
        {
            let n = s.sum_vis.len();
            let cap = s.capitulo();
            g.set_sum_total((n as f64 * PASSO_SUM) as f32);
            let alt = g.get_sum_alt();
            if mudou_pagina
                && let Some(k) = cap.and_then(|c| s.sum_vis.iter().position(|i| *i == c))
            {
                let topo = (k as f64 * PASSO_SUM) as f32;
                let y = -g.get_sum_y();
                if topo < y || topo + PASSO_SUM as f32 > y + alt {
                    g.set_sum_y(-(topo - alt / 2.).clamp(0., ((n as f64 * PASSO_SUM) as f32 - alt).max(0.)));
                }
            }
            for k in faixa(g.get_sum_y(), alt, PASSO_SUM, n) {
                let i = s.sum_vis[k];
                let Some(x) = info.sumario.get(i) else { continue };
                sum.push(SumUi {
                    i: i as i32,
                    y: (k as f64 * PASSO_SUM) as f32,
                    nivel: x.nivel.min(30) as i32,
                    texto: x.titulo.as_str().into(),
                    pag: match &x.alvo {
                        Some(Alvo::Pagina(p, _)) => slint::format!("{}", p + 1),
                        _ => SharedString::new(),
                    },
                    filhos: info.sumario.get(i + 1).is_some_and(|f| f.nivel > x.nivel),
                    aberto: s.aberto_sum.get(i).copied().unwrap_or(true),
                    vale: x.alvo.is_some(),
                    atual: cap == Some(i),
                });
            }
        }

        // ---- vizinhas, para rolar sem esperar
        for i in [vis.end, vis.start.wrapping_sub(1), vis.end + 1] {
            if i < total
                && !s.erros.contains(&i)
                && let Some((p, _)) = s.ideal(i, esc)
                && s.fotos.get(&i).is_none_or(|f| (f.w, f.h) != (p.w, p.h))
            {
                quer.push(p);
            }
        }
        let texto = s.doc.as_ref().is_some_and(|d| d.info.is_some() && d.sem_texto.is_none());
        let ler: Vec<usize> = vis.clone().chain([vis.end, vis.start.wrapping_sub(1)]).filter(|i| texto && *i < total && !s.folhas.contains_key(i)).collect();

        acerta(&self.m.pags, pags);
        acerta(&self.m.marcas, marcas);
        acerta(&self.m.minis, minis);
        acerta(&self.m.sum, sum);
        self.oficina.quer(quer);
        self.leitor.quer(ler);
    }

    fn desenhou(&self, ger: u64, ped: Pedido, r: Result<Foto, Falha>) {
        self.oficina.recebi(&ped);
        {
            let mut s = self.st.borrow_mut();
            if ger != s.ger || ped.giro != s.v.giro {
                return;
            }
            match r {
                Ok(q) => {
                    let img = Image::from_rgb8(q);
                    if ped.mini {
                        s.minis.insert(ped.pag, img);
                    } else {
                        let d = Desenhada { img, w: ped.w, h: ped.h, corte: ped.corte.unwrap_or([0., 0., 1., 1.]) };
                        if ped.corte.is_some() { s.nitidas.insert(ped.pag, d) } else { s.fotos.insert(ped.pag, d) };
                    }
                }
                Err(_) => {
                    s.erros.insert(ped.pag);
                }
            }
        }
        self.pinta();
    }
    fn leu_pagina(&self, ger: u64, pag: usize, f: Arc<FolhaLida>) {
        let mostrar = {
            let mut s = self.st.borrow_mut();
            if ger != s.ger {
                return;
            }
            s.folhas.insert(pag, f);
            s.b.mostrar && s.b.atual.is_some_and(|a| a.0 == pag)
        };
        if mostrar {
            self.mostra_achado();
        }
        self.pinta();
    }

    // ------------------------------------------------------------ andar pelo documento

    fn vai(&self, p: usize, altura: f32) {
        self.st.borrow_mut().v.vai(p, altura);
        self.pinta();
    }
    fn roda(&self, dx: f64, dy: f64, ctrl: bool, shift: bool, x: f64, y: f64) {
        {
            let mut s = self.st.borrow_mut();
            if ctrl {
                let z = s.v.zoom as f64 * 1.1f64.powf((dy / 60.).clamp(-5., 5.));
                s.v.poe_zoom(z as f32, x, y);
            } else if shift && dx == 0. {
                s.v.rola(-dy, 0.);
            } else {
                s.v.rola(-dx, -dy);
            }
        }
        self.pinta();
    }
    fn zoom(&self, z: f32) {
        {
            let v = &mut self.st.borrow_mut().v;
            let (x, y) = (v.larg / 2., v.alt / 2.);
            v.poe_zoom(z, x, y);
        }
        self.pinta();
    }
    fn mexe(&self, f: impl FnOnce(&mut Vista)) {
        f(&mut self.st.borrow_mut().v);
        self.pinta();
    }
    fn segue(&self, a: &Alvo) {
        match a {
            Alvo::Pagina(p, y) => self.vai(*p, *y),
            Alvo::Endereco(u) => {
                self.st.borrow_mut().endereco = u.clone();
                self.est(|g| g.set_d_texto(u.as_str().into()));
                self.dialogo("endereco");
            }
        }
    }

    // ------------------------------------------------------------ mouse

    fn ponteiro(&self, que: i32, x: f64, y: f64, shift: bool) {
        match que {
            0 => {
                self.foca();
                {
                    let mut s = self.st.borrow_mut();
                    let vez = match s.mouse.ultimo {
                        Some((t, a, b, n)) if t.elapsed() < Duration::from_millis(450) && (a - x).abs() + (b - y).abs() < 6. => n % 3 + 1,
                        _ => 1,
                    };
                    s.mouse.ultimo = Some((Instant::now(), x, y, vez));
                    s.mouse.link = if vez == 1 && !shift { s.link_em(x, y) } else { None };
                    (s.mouse.desceu, s.mouse.mexeu, s.mouse.ini, s.mouse.x, s.mouse.y) = (true, false, (x, y), x, y);
                    let pos = s.pos_em(x, y);
                    if let Some((p, fx, fy)) = pos {
                        let duas = s.folhas.get(&p.0).and_then(|f| match vez {
                            2 => f.texto.palavra(fx, fy),
                            3 => f.texto.linha(fx, fy),
                            _ => None,
                        });
                        s.sel = match (duas, s.sel) {
                            (Some((a, b)), _) => Some(((p.0, a), (p.0, b))),
                            (_, Some((a, _))) if shift => Some((a, p)),
                            _ => Some((p, p)),
                        };
                    } else {
                        s.sel = None;
                    }
                }
                self.pinta();
                // Segurando fora da área, a página anda sozinha.
                let j = self.clone();
                self.arrasto.start(TimerMode::Repeated, Duration::from_millis(30), move || j.anda_sozinha());
            }
            1 => {
                let desceu = {
                    let mut s = self.st.borrow_mut();
                    (s.mouse.x, s.mouse.y) = (x, y);
                    s.mouse.mexeu |= s.mouse.desceu && (x - s.mouse.ini.0).abs() + (y - s.mouse.ini.1).abs() > 4.;
                    s.mouse.desceu
                };
                if desceu {
                    self.estica();
                    return;
                }
                let s = self.st.borrow();
                let link = s.link_em(x, y);
                let texto = link.is_none() && s.v.no_papel(x, y, false).is_some_and(|(i, fx, fy)| s.folhas.get(&i).is_some_and(|f| f.texto.sobre(fx, fy)));
                drop(s);
                self.est(|g| {
                    g.set_cursor(if link.is_some() { 2 } else { texto as i32 });
                    g.set_dica_link(match link.map(|l| l.alvo) {
                        Some(Alvo::Pagina(p, _)) => slint::format!("Ir para a página {}", p + 1),
                        Some(Alvo::Endereco(u)) => u.into(),
                        None => SharedString::new(),
                    });
                });
            }
            _ => {
                self.arrasto.stop();
                let link = {
                    let mut s = self.st.borrow_mut();
                    s.mouse.desceu = false;
                    let l = s.mouse.link.take().filter(|_| !s.mouse.mexeu);
                    if s.selecao().is_none() {
                        s.sel = None;
                    }
                    l
                };
                if let Some(l) = link {
                    self.segue(&l.alvo);
                } else {
                    self.pinta();
                }
            }
        }
    }
    fn estica(&self) {
        {
            let mut s = self.st.borrow_mut();
            // Depois de dois ou três cliques, a palavra ou a linha fica como está.
            if !s.mouse.mexeu || s.mouse.ultimo.is_some_and(|u| u.3 > 1) {
                return;
            }
            let Some((p, ..)) = s.pos_em(s.mouse.x, s.mouse.y) else { return };
            let a = s.sel.map_or(p, |s| s.0);
            if s.sel == Some((a, p)) {
                return;
            }
            s.sel = Some((a, p));
        }
        self.pinta();
    }
    fn anda_sozinha(&self) {
        {
            let mut s = self.st.borrow_mut();
            let (x, y) = (s.mouse.x, s.mouse.y);
            let d = |p: f64, t: f64| if p < 0. { p } else if p > t { p - t } else { 0. };
            let (dx, dy) = (d(x, s.v.larg), d(y, s.v.alt));
            if !s.mouse.desceu || !s.mouse.mexeu || (dx == 0. && dy == 0.) {
                return;
            }
            s.v.rola((dx / 3.).clamp(-40., 40.), (dy / 3.).clamp(-40., 40.));
        }
        self.pinta();
        self.estica();
    }

    // ------------------------------------------------------------ busca

    fn busca(&self) {
        self.espera_busca.stop();
        let (ped, aviso) = {
            let mut s = self.st.borrow_mut();
            let s = &mut *s;
            let Some(d) = &s.doc else { return };
            s.b.id += 1;
            s.b.achados.clear();
            s.b.total = 0;
            s.b.atual = None;
            s.b.mostrar = false;
            let p = Procura::nova(&s.b.texto, s.b.op).filter(|_| d.sem_texto.is_none() && d.info.is_some());
            s.b.andando = p.is_some();
            (p.map(|o_que| Busca { id: s.b.id, o_que, de: s.pagina }), d.sem_texto.clone().unwrap_or_default())
        };
        self.est(|g| g.set_b_aviso(aviso.into()));
        match ped {
            Some(b) => self.leitor.busca(b),
            None => self.leitor.para_busca(),
        }
        self.conta(None);
        self.pinta();
    }
    /// O contador ao lado do campo. `fim`: a busca acabou.
    fn conta(&self, andamento: Option<usize>) {
        let s = self.st.borrow();
        let b = &s.b;
        let digitou = !b.texto.trim().is_empty() && s.doc.as_ref().is_some_and(|d| d.info.is_some() && d.sem_texto.is_none());
        let mais = if b.total >= MAX_ACHADOS { "+" } else { "" };
        let txt = if !digitou {
            String::new()
        } else if b.total == 0 {
            if b.andando { String::new() } else { "Nada".into() }
        } else {
            let k = b.atual.map_or(0, |(p, k)| b.achados.range(..p).map(|x| x.1.len()).sum::<usize>() + k + 1);
            format!("{k}/{}{mais}", b.total)
        };
        let (nada, andando) = (digitou && b.total == 0 && !b.andando, b.andando);
        drop(s);
        self.est(|g| {
            g.set_b_conta(txt.into());
            g.set_b_nada(nada);
            g.set_b_andando(andando);
            g.set_andamento(match andamento {
                Some(p) if andando => slint::format!("Buscando {p}%"),
                _ => SharedString::new(),
            });
        });
    }
    fn achou(&self, id: u64, pag: usize, v: Vec<(usize, usize)>) {
        let (primeiro, cheio) = {
            let mut s = self.st.borrow_mut();
            if id != s.b.id {
                return;
            }
            s.b.total += v.len();
            s.b.achados.insert(pag, v);
            let primeiro = s.b.atual.is_none();
            if primeiro {
                s.b.atual = Some((pag, 0));
            }
            let cheio = s.b.total >= MAX_ACHADOS;
            s.b.andando &= !cheio;
            (primeiro, cheio)
        };
        if cheio {
            self.leitor.para_busca();
        }
        if primeiro {
            self.mostra_achado();
        }
        self.conta(None);
        self.pinta();
    }
    fn andou(&self, id: u64, feitas: usize, total: usize, com_texto: bool, sem_mapa: bool) {
        let nada = {
            let mut s = self.st.borrow_mut();
            if id != s.b.id {
                return;
            }
            s.b.andando &= feitas < total;
            s.b.total == 0
        };
        self.conta(Some(feitas * 100 / total.max(1)));
        if feitas >= total {
            let a = if !com_texto && !sem_mapa {
                "Este documento não tem texto pesquisável: as páginas são imagens."
            } else if !com_texto {
                "Este documento não tem texto pesquisável: ele não diz quais letras desenha."
            } else if sem_mapa && nada {
                "Parte do texto deste documento não pode ser pesquisada: o arquivo não diz quais são as letras."
            } else {
                ""
            };
            self.est(|g| g.set_b_aviso(a.into()));
        }
    }
    fn mostra_achado(&self) {
        {
            let mut s = self.st.borrow_mut();
            let s = &mut *s;
            let Some((p, k)) = s.b.atual else { return };
            let Some((a, b)) = s.b.achados.get(&p).and_then(|v| v.get(k)).copied() else { return };
            match s.folhas.get(&p) {
                Some(f) => {
                    if let Some(r) = f.texto.retangulos(a, b).first() {
                        s.v.mostra(p, *r);
                    }
                    s.b.mostrar = false;
                }
                None => {
                    // O lugar exato vem quando o texto da página chegar.
                    s.v.vai(p, 0.);
                    s.b.mostrar = true;
                }
            }
        }
        self.conta(None);
        self.pinta();
    }
    fn outro_achado(&self, d: i32) {
        {
            let mut s = self.st.borrow_mut();
            let b = &mut s.b;
            let Some((p, k)) = b.atual else { return };
            let n = b.achados.get(&p).map_or(0, |v| v.len());
            b.atual = if d > 0 {
                if k + 1 < n { Some((p, k + 1)) } else { b.achados.range(p + 1..).next().or_else(|| b.achados.iter().next()).map(|x| (*x.0, 0)) }
            } else if k > 0 {
                Some((p, k - 1))
            } else {
                b.achados.range(..p).next_back().or_else(|| b.achados.iter().next_back()).map(|x| (*x.0, x.1.len().saturating_sub(1)))
            };
        }
        self.mostra_achado();
    }

    // ------------------------------------------------------------ comandos

    pub fn comando(&self, c: &str) {
        let (c, arg) = c.split_once(':').unwrap_or((c, ""));
        let n = arg.parse::<usize>().unwrap_or(0);
        match c {
            "abrir" => {
                if let Some(p) = self.ui().and_then(|u| sistema::escolhe_abrir(u.window())) {
                    self.abre(p);
                }
            }
            "recente" => {
                let p = self.st.borrow().aj.recentes.get(n).map(|r| r.caminho.clone());
                if let Some(p) = p {
                    self.abre(p);
                }
            }
            "tira-recente" => {
                let r = {
                    let mut s = self.st.borrow_mut();
                    s.aj.tira(n);
                    s.aj.grava()
                };
                self.gravou(r);
            }
            "limpar" => self.dialogo("limpar"),
            "lembrar" | "esquecer" => {
                let r = {
                    let mut s = self.st.borrow_mut();
                    s.aj.lembrar = c == "lembrar";
                    if !s.aj.lembrar {
                        s.aj.recentes.clear();
                    }
                    s.aj.grava()
                };
                self.gravou(r);
            }
            "limpa-erro" => self.est(|g| g.set_erro("".into())),
            "tema" => {
                self.lembra();
                self.vai_para_tela(2);
            }
            "voltar" => {
                let t = self.st.borrow().doc.as_ref().is_some_and(|d| d.pronto) as i32;
                self.vai_para_tela(t);
            }
            "fechar-menu" => {
                self.est(|g| g.set_menu_aberto(false));
                self.foca();
            }
            "fechar-dialogo" => {
                let senha = self.ui().is_some_and(|u| u.global::<Est>().get_dialogo() == "senha");
                self.dialogo("");
                self.foca();
                if senha {
                    self.fecha();
                    self.vai_para_tela(0);
                }
            }
            "cancelar-impressao" => {
                if let Some(c) = &self.st.borrow().imprimindo {
                    c.store(true, Ordering::Relaxed);
                }
                self.est(|g| g.set_imprimindo("Cancelando".into()));
            }
            _ if self.st.borrow().tela == 1 => self.comando_doc(c, n),
            _ => {}
        }
    }
    fn gravou(&self, r: Result<(), String>) {
        self.mostra_recentes();
        if let Err(e) = r {
            self.erro("Os ajustes não foram gravados", &e);
        }
    }
    fn comando_doc(&self, c: &str, n: usize) {
        let vizinha = |d: i32| {
            let s = self.st.borrow();
            s.v.vizinha(s.pagina, d)
        };
        match c {
            "ir" => {
                self.vai(n.saturating_sub(1), 0.);
                self.recolhe();
            }
            "pagina-anterior" => self.vai(vizinha(-1), 0.),
            "pagina-proxima" => self.vai(vizinha(1), 0.),
            "zoom+" | "zoom-" => {
                let z = self.st.borrow().v.degrau(c == "zoom+");
                self.zoom(z);
            }
            "zoom-100" => self.zoom(1.),
            "ajuste-largura" => self.mexe(|v| v.ajusta(Ajuste::Largura)),
            "ajuste-pagina" => self.mexe(|v| v.ajusta(Ajuste::Pagina)),
            "girar" | "girar-esquerda" => {
                {
                    let mut s = self.st.borrow_mut();
                    s.limpa_fotos();
                    s.v.giro = (s.v.giro + if c == "girar" { 1 } else { 3 }) % 4;
                    let p = s.pagina;
                    s.v.refaz();
                    s.v.vai(p, 0.);
                }
                self.pinta();
            }
            "dupla" | "capa" => {
                {
                    let mut s = self.st.borrow_mut();
                    let p = s.pagina;
                    if c == "dupla" {
                        s.v.dupla = !s.v.dupla;
                    } else {
                        s.v.capa = !s.v.capa;
                    }
                    s.v.refaz();
                    s.v.vai(p, 0.);
                }
                self.pinta();
            }
            "cheia" => self.est(|g| {
                g.set_cheia(!g.get_cheia());
                g.set_vez_foco(g.get_vez_foco().wrapping_add(1));
            }),
            "painel" => {
                let p = self.st.borrow().painel;
                self.painel(if p == 0 { 1 } else { 0 });
            }
            "painel-paginas" => self.painel(1),
            "painel-sumario" => self.painel(2),
            "capitulo" => {
                let a = self.st.borrow().doc.as_ref().and_then(|d| d.info.as_ref()?.sumario.get(n)?.alvo.clone());
                match a {
                    Some(a) => {
                        self.segue(&a);
                        self.recolhe();
                    }
                    None => self.comando_doc("abre-capitulo", n),
                }
            }
            "abre-capitulo" => {
                {
                    let mut s = self.st.borrow_mut();
                    if let Some(a) = s.aberto_sum.get_mut(n) {
                        *a = !*a;
                    }
                    s.refaz_sumario();
                }
                self.pinta();
            }
            "buscar" => {
                self.est(|g| {
                    if g.get_cheia() {
                        g.set_cheia(false);
                    }
                    if !g.get_busca() {
                        g.set_b_conta("".into());
                        g.set_b_aviso("".into());
                        g.set_busca(true);
                    } else {
                        g.set_foco_busca(g.get_foco_busca().wrapping_add(1));
                    }
                });
                let vazio = self.st.borrow().b.texto.is_empty();
                if vazio {
                    self.busca();
                }
            }
            "fechar-busca" => {
                self.est(|g| g.set_busca(false));
                self.st.borrow_mut().b.texto.clear();
                self.busca();
                self.foca();
            }
            "achado-proximo" | "achado-anterior" => {
                // Enter antes de a espera acabar: busca já.
                if self.espera_busca.running() {
                    self.busca();
                } else {
                    self.outro_achado(if c == "achado-proximo" { 1 } else { -1 });
                }
            }
            "b-exata" | "b-inteira" => {
                let op = {
                    let op = &mut self.st.borrow_mut().b.op;
                    if c == "b-exata" {
                        op.exata = !op.exata;
                    } else {
                        op.inteira = !op.inteira;
                    }
                    *op
                };
                self.est(|g| {
                    g.set_b_exata(op.exata);
                    g.set_b_inteira(op.inteira);
                });
                self.busca();
            }
            "copiar" => self.copia(),
            "tudo" => {
                let achou = {
                    let mut s = self.st.borrow_mut();
                    let p = s.pagina;
                    let n = s.folhas.get(&p).map_or(0, |f| f.texto.letras.len());
                    if n > 0 {
                        s.sel = Some(((p, 0), (p, n)));
                    }
                    n > 0
                };
                if !achou {
                    self.sem_texto();
                }
                self.pinta();
            }
            "salvar" => self.salva(),
            "imprimir" => {
                if self.ocupada() {
                    return;
                }
                let r = {
                    let s = self.st.borrow();
                    let Some(d) = &s.doc else { return };
                    match &d.info {
                        Some(i) if !i.imprimir => Err("O autor deste documento não permite imprimir."),
                        None if d.cifrado => Err("As permissões deste documento protegido ainda não puderam ser lidas."),
                        _ => Ok(()),
                    }
                };
                match r {
                    Ok(()) => self.dialogo("imprimir"),
                    Err(e) => self.atencao("Impressão protegida", e),
                }
            }
            "props" => self.propriedades(),
            "fechar" => {
                if !self.ocupada() {
                    self.fecha();
                    self.vai_para_tela(0);
                }
            }
            _ => {}
        }
    }
    /// Em janela estreita o painel cobre as páginas: depois de escolher, ele sai da frente.
    fn recolhe(&self) {
        let larga = self.ui().is_some_and(|u| u.window().size().width as f64 / self.escala() >= 760.);
        if !larga {
            self.painel(0);
        }
    }
    fn painel(&self, p: i32) {
        {
            let mut s = self.st.borrow_mut();
            s.painel = p;
            s.aj.painel = p;
            // Faz a lista ir até a página atual.
            s.pagina = usize::MAX;
        }
        self.est(|g| g.set_painel(p));
        self.pinta();
    }
    fn sem_texto(&self) {
        let s = self.st.borrow();
        let Some(d) = &s.doc else { return };
        let t = match (&d.sem_texto, &d.info) {
            (Some(t), _) => t.clone(),
            (_, None) => "O texto ainda está sendo lido. Tente de novo em instantes.".into(),
            _ if s.folhas.get(&s.pagina).is_some_and(|f| f.texto.sem_mapa > 0) => "O arquivo não diz quais são as letras desta página.".into(),
            _ => "Esta página não tem texto: ela pode ser uma imagem.".into(),
        };
        drop(s);
        self.atencao("Sem texto para selecionar", &t);
    }
    fn copia(&self) {
        let s = self.st.borrow();
        let Some(d) = &s.doc else { return };
        let pode = match &d.info {
            Some(i) => i.copiar,
            None => !d.cifrado,
        };
        let sel = s.selecao();
        let tem = !s.folhas.values().all(|f| !f.texto.tem_letras());
        drop(s);
        match sel {
            _ if !pode => self.atencao("Cópia protegida", "O autor deste documento não permite copiar o texto."),
            Some((a, b)) => self.leitor.copia(a, b),
            None if !tem => self.sem_texto(),
            None => self.atencao("Nada selecionado", "Arraste o mouse sobre o texto e tente de novo."),
        }
    }
    fn salva(&self) {
        let Some(ui) = self.ui() else { return };
        let Some((de, b)) = self.st.borrow().doc.as_ref().map(|d| (d.caminho.clone(), d.bytes.clone())) else { return };
        let Some(para) = sistema::escolhe_salvar(ui.window(), &de) else { return };
        no_fundo(move || {
            let r = grava(&para, &b);
            na_ui(move |j| match r {
                Ok(()) => j.ok("Cópia salva", &nome_de(&para)),
                Err(e) => j.erro("A cópia não foi salva", &e),
            });
        });
    }
    fn propriedades(&self) {
        let v = {
            let s = self.st.borrow();
            let Some(d) = &s.doc else { return };
            let mut v = vec![("Arquivo", d.nome.clone()), ("Pasta", d.caminho.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()), ("Tamanho", tamanho_txt(d.bytes.len())), ("Páginas", s.v.tam.len().to_string())];
            if let Some((w, h)) = s.v.tam.get(s.pagina) {
                v.push(("Tamanho desta página", format!("{:.0} × {:.0} mm", w / 96. * 25.4, h / 96. * 25.4)));
            }
            if let Some(i) = &d.info {
                v.extend(i.propriedades.iter().cloned());
            }
            if let Some(t) = &d.sem_texto {
                v.push(("Texto", t.clone()));
            }
            v
        };
        let v: Vec<PropUi> = v.into_iter().map(|(n, x)| PropUi { nome: n.into(), valor: x.into() }).collect();
        self.est(|g| g.set_props(ModelRc::new(VecModel::from(v))));
        self.dialogo("props");
    }
    fn confirma(&self, t: &str) {
        let qual = self.ui().map(|u| u.global::<Est>().get_dialogo().to_string()).unwrap_or_default();
        match qual.as_str() {
            "senha" => {
                if t.is_empty() {
                    self.est(|g| g.set_d_erro("Digite a senha.".into()));
                    return;
                }
                // O erro some e volta: assim o campo é marcado de novo a cada tentativa.
                self.est(|g| {
                    g.set_d_erro("".into());
                    g.set_abrindo(true);
                });
                self.tenta(t.to_string());
            }
            "endereco" => {
                self.dialogo("");
                self.foca();
                let u = std::mem::take(&mut self.st.borrow_mut().endereco);
                if let Err(e) = sistema::abre_endereco(&u) {
                    self.erro("Não abriu", &e);
                }
            }
            "limpar" => {
                self.dialogo("");
                self.foca();
                let r = {
                    let mut s = self.st.borrow_mut();
                    s.aj.recentes.clear();
                    s.aj.grava()
                };
                self.gravou(r);
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------ impressão

    fn imprime(&self, quais: i32, texto: &str, ajusta: bool) {
        let (total, atual, titulo) = {
            let s = self.st.borrow();
            let Some(d) = &s.doc else { return };
            (s.v.tam.len(), s.pagina, d.nome.clone())
        };
        let pags = match quais {
            0 => (0..total).collect(),
            1 => vec![atual],
            _ => match impressao::intervalo(texto, total) {
                Ok(v) => v,
                Err(e) => {
                    self.est(|g| g.set_d_erro(e.into()));
                    return;
                }
            },
        };
        self.dialogo("");
        self.foca();
        // O diálogo do Windows roda o próprio laço: só depois de esta chamada acabar.
        let j = self.clone();
        Timer::single_shot(Duration::from_millis(50), move || {
            let Some(ui) = j.ui() else { return };
            match sistema::escolhe_impressora(ui.window()) {
                Ok(None) => {}
                Ok(Some(hdc)) => {
                    if j.st.borrow().doc.is_none() || j.st.borrow().imprimindo.is_some() {
                        impressao::solta(hdc);
                        return;
                    }
                    let cancela = Arc::new(AtomicBool::new(false));
                    j.st.borrow_mut().imprimindo = Some(cancela.clone());
                    j.est(|g| g.set_imprimindo("Imprimindo".into()));
                    j.oficina.imprime(Trabalho { hdc, pags, ajusta, titulo, cancela });
                }
                Err(e) => j.atencao("Não imprimiu", &e),
            }
        });
    }
    fn imprimiu(&self, r: Result<usize, String>) {
        self.st.borrow_mut().imprimindo = None;
        self.est(|g| g.set_imprimindo("".into()));
        match r {
            Ok(n) => self.ok("Enviado para a impressora", &if n == 1 { "1 página".to_string() } else { format!("{n} páginas") }),
            Err(e) => self.erro("Não imprimiu", &e),
        }
    }

    // ------------------------------------------------------------ teclado

    fn tecla(&self, t: &str, shift: bool, ctrl: bool, alt: bool) -> bool {
        let e = |k: Key| SharedString::from(k) == t;
        let Some(ui) = self.ui() else { return false };
        let g = ui.global::<Est>();
        if !g.get_dialogo().is_empty() || g.get_menu_aberto() {
            return false;
        }
        // AltGr chega como Ctrl+Alt e serve para digitar.
        let ctrl = ctrl && !alt;
        let min = t.to_lowercase();
        let tela = self.st.borrow().tela;
        if ctrl && min == "o" {
            self.comando("abrir");
            return true;
        }
        if tela == 2 && e(Key::Escape) {
            self.comando("voltar");
            return true;
        }
        if tela != 1 {
            return false;
        }
        let c = match min.as_str() {
            "f" if ctrl => "buscar",
            "g" if ctrl => {
                g.set_cheia(false);
                g.set_foco_pagina(g.get_foco_pagina().wrapping_add(1));
                return true;
            }
            "p" if ctrl => "imprimir",
            "s" if ctrl => "salvar",
            "w" if ctrl => "fechar",
            "c" if ctrl => "copiar",
            "a" if ctrl => "tudo",
            "+" | "=" if ctrl => "zoom+",
            "-" | "_" if ctrl => "zoom-",
            "0" if ctrl => "zoom-100",
            "]" | "}" if ctrl => "girar",
            "[" | "{" if ctrl => "girar-esquerda",
            "\\" if ctrl && g.get_ajuste() == 0 => "ajuste-pagina",
            "\\" if ctrl => "ajuste-largura",
            _ if e(Key::Return) && alt => "props",
            _ if e(Key::F3) && shift => "achado-anterior",
            _ if e(Key::F3) => "achado-proximo",
            _ if e(Key::F4) && !alt => "painel",
            _ if e(Key::F11) => "cheia",
            _ if e(Key::Escape) => {
                let sel = self.st.borrow().sel.is_some();
                if g.get_cheia() {
                    "cheia"
                } else if g.get_busca() {
                    "fechar-busca"
                } else if sel {
                    self.st.borrow_mut().sel = None;
                    self.pinta();
                    return true;
                } else {
                    self.foca();
                    return true;
                }
            }
            _ => "",
        };
        if !c.is_empty() {
            self.comando(c);
            return true;
        }
        if alt {
            return false;
        }
        let (alt_v, larg, cabe, pagina_inteira, fim) = {
            let v = &self.st.borrow().v;
            (v.alt, v.larg, v.tot_w <= v.larg + 0.5, v.ajuste == Ajuste::Pagina, v.tam.len().saturating_sub(1))
        };
        // Com a página inteira na tela, avançar é ir para a outra página.
        let folha = |d: i32| {
            if pagina_inteira {
                self.comando(if d > 0 { "pagina-proxima" } else { "pagina-anterior" });
            } else {
                self.mexe(|v| v.rola(0., d as f64 * (alt_v * 0.9)));
            }
        };
        match () {
            _ if e(Key::PageDown) && ctrl => self.comando("pagina-proxima"),
            _ if e(Key::PageUp) && ctrl => self.comando("pagina-anterior"),
            _ if e(Key::PageDown) || (t == " " && !shift) => folha(1),
            _ if e(Key::PageUp) || t == " " => folha(-1),
            _ if e(Key::Home) => self.mexe(|v| v.rola(0., -1e12)),
            _ if e(Key::End) => self.mexe(|v| {
                v.vai(fim, 0.);
                v.rola(0., 1e12);
            }),
            _ if e(Key::DownArrow) => self.mexe(|v| v.rola(0., 60.)),
            _ if e(Key::UpArrow) => self.mexe(|v| v.rola(0., -60.)),
            _ if e(Key::RightArrow) && cabe => self.comando("pagina-proxima"),
            _ if e(Key::LeftArrow) && cabe => self.comando("pagina-anterior"),
            _ if e(Key::RightArrow) => self.mexe(|v| v.rola(larg / 10., 0.)),
            _ if e(Key::LeftArrow) => self.mexe(|v| v.rola(-larg / 10., 0.)),
            _ => return false,
        }
        true
    }
}

pub fn tamanho_txt(n: usize) -> String {
    let f = n as f64;
    match n {
        0..1024 => format!("{n} bytes"),
        1024..1_048_576 => format!("{:.0} KB", f / 1024.),
        _ => format!("{:.1} MB", f / 1_048_576.).replace('.', ","),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tipo_pelo_conteudo() {
        assert_eq!(tipo_de(b"%PDF-1.7"), Some(Tipo::Pdf));
        assert_eq!(tipo_de(b"lixo antes %PDF-1.4"), Some(Tipo::Pdf));
        assert_eq!(tipo_de(b"PK\x03\x04..."), Some(Tipo::Xps));
        assert_eq!(tipo_de(b"MZ"), None);
        assert_eq!(tipo_de(b""), None);
        assert!(le_arquivo(Path::new("C:/nao/existe.pdf")).is_err());
        assert_eq!((tamanho_txt(10), tamanho_txt(2048), tamanho_txt(1_572_864)), ("10 bytes".into(), "2 KB".into(), "1,5 MB".into()));
    }
}
