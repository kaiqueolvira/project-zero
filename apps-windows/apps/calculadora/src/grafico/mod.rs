//! Modo Gráfico: funções, variáveis, vista e a ligação com a tela. O desenho e a análise rodam
//! em outra thread; do desenho só o pedido mais novo é atendido.

pub mod analise;
pub mod desenho;
pub mod expr;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};

use slint::{ComponentHandle, Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, SharedString, VecModel, Weak};

use crate::{AnaliseRow, App, Edicao, EqRow, Graf, VarRow};
use desenho::{Cores, Estilo, Pedido, Traco, Vista};
use expr::{Ambiente, Equacao, Unidade};

/// Cores das curvas (Catppuccin): escuro e claro.
const CORES: [([u8; 3], [u8; 3]); 8] = [
    ([0x89, 0xb4, 0xfa], [0x1e, 0x66, 0xf5]),
    ([0xf3, 0x8b, 0xa8], [0xd2, 0x0f, 0x39]),
    ([0xa6, 0xe3, 0xa1], [0x40, 0xa0, 0x2b]),
    ([0xcb, 0xa6, 0xf7], [0x88, 0x39, 0xef]),
    ([0xfa, 0xb3, 0x87], [0xfe, 0x64, 0x0b]),
    ([0x94, 0xe2, 0xd5], [0x17, 0x92, 0x99]),
    ([0xf9, 0xe2, 0xaf], [0xdf, 0x8e, 0x1d]),
    ([0xf5, 0xc2, 0xe7], [0xea, 0x76, 0xcb]),
];
const MAX_LINHAS: usize = 20;

fn cor_da_curva(i: usize) -> [u8; 3] {
    let (e, c) = CORES[i % CORES.len()];
    if fluent::tema::atual().escura { e } else { c }
}

struct Linha {
    texto: String,
    eq: Option<Equacao>,
    erro: String,
    cor: usize,
    estilo: i32,
    visivel: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Var {
    pub valor: f64,
    pub min: f64,
    pub max: f64,
    pub passo: f64,
}

impl Default for Var {
    fn default() -> Self {
        Var { valor: 1.0, min: -10.0, max: 10.0, passo: 0.1 }
    }
}

impl Var {
    /// Encaixa no passo e na faixa.
    pub fn encaixar(&self, v: f64) -> f64 {
        let v = if self.passo > 0.0 { self.min + ((v - self.min) / self.passo).round() * self.passo } else { v };
        // Tira o ruído de 0,1 + 0,2.
        let v = (v * 1e9).round() / 1e9;
        v.clamp(self.min, self.max)
    }
}

/// O que fica gravado entre uma abertura e outra.
#[derive(Clone, Copy)]
pub struct Ajustes {
    pub unidade: i32,
    pub espessura: i32,
    pub grade: bool,
    pub eixos: bool,
}

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes { unidade: 0, espessura: 1, grade: true, eixos: true }
    }
}

pub struct Grafico {
    linhas: Vec<Linha>,
    vars: BTreeMap<u8, Var>,
    vista: Option<Vista>,
    w: f64,
    h: f64,
    pub ajustes: Ajustes,
    /// x do ponto rastreado pelo teclado.
    rastro_x: Option<f64>,
    fila: Sender<Pedido>,
    m_eqs: Rc<VecModel<EqRow>>,
    m_vars: Rc<VecModel<VarRow>>,
}

fn desenhista(rx: Receiver<Pedido>, ui: Weak<App>) {
    while let Ok(mut p) = rx.recv() {
        while let Ok(novo) = rx.try_recv() {
            p = novo;
        }
        let Some(pm) = desenho::desenhar(&p) else { continue };
        let buf = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(pm.data(), pm.width(), pm.height());
        let _ = ui.upgrade_in_event_loop(move |ui| ui.global::<Graf>().set_imagem(Image::from_rgba8_premultiplied(buf)));
    }
}

pub fn texto_num(v: f64) -> String {
    let s = format!("{:.6}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.replace('.', ",") }
}

pub fn ler_num(t: &str) -> Option<f64> {
    // Aceita conta: "2π", "-1/2".
    let e = Equacao::ler(t.trim()).ok()?;
    let n = e.funcao()?;
    if n.usa_x() || !e.letras.is_empty() {
        return None;
    }
    Some(n.valor(0.0, 0.0, &Ambiente::default())).filter(|v| v.is_finite())
}

/// Troca o trecho selecionado de `t` por `novo` ("⌫" apaga). Devolve o texto e o cursor.
pub fn editar(t: &str, a: usize, b: usize, novo: &str) -> (String, usize) {
    let borda = |mut i: usize| {
        i = i.min(t.len());
        while !t.is_char_boundary(i) {
            i -= 1;
        }
        i
    };
    let (mut ini, fim) = (borda(a.min(b)), borda(a.max(b)));
    if novo == "⌫" {
        if ini == fim {
            // Apaga "sin(" de uma vez, e um caractere no resto.
            let antes = &t[..ini];
            let nome = antes.strip_suffix('(').map_or(0, |r| 1 + r.chars().rev().take_while(|c| c.is_alphabetic() || "⁻¹".contains(*c)).map(char::len_utf8).sum::<usize>());
            ini -= if nome > 1 { nome } else { antes.chars().next_back().map_or(0, char::len_utf8) };
        }
        return (format!("{}{}", &t[..ini], &t[fim..]), ini);
    }
    (format!("{}{novo}{}", &t[..ini], &t[fim..]), ini + novo.len())
}

impl Grafico {
    fn novo(ui: &App, ajustes: Ajustes) -> Self {
        let (tx, rx) = channel();
        let w = ui.as_weak();
        std::thread::Builder::new().name("grafico".into()).stack_size(8 << 20).spawn(move || desenhista(rx, w)).ok();
        Grafico {
            linhas: vec![Linha::nova(0)],
            vars: BTreeMap::new(),
            vista: None,
            w: 0.0,
            h: 0.0,
            ajustes,
            rastro_x: None,
            fila: tx,
            m_eqs: Rc::default(),
            m_vars: Rc::default(),
        }
    }

    fn vista(&self) -> Vista {
        self.vista.unwrap_or_else(|| Vista::padrao(self.w.max(1.0), self.h.max(1.0)))
    }

    fn ambiente(&self) -> Ambiente {
        let mut a = Ambiente { unidade: Unidade::de_indice(self.ajustes.unidade), ..Default::default() };
        for (l, v) in &self.vars {
            a.letras[*l as usize] = v.valor;
        }
        a
    }

    fn pedido(&self, escala: f32) -> Pedido {
        let c = fluent::tema::atual();
        let rgb = |c: slint::Color| [c.red(), c.green(), c.blue()];
        Pedido {
            w: (self.w * escala as f64).round() as u32,
            h: (self.h * escala as f64).round() as u32,
            escala,
            vista: self.vista(),
            tracos: self
                .linhas
                .iter()
                .filter(|l| l.visivel)
                .filter_map(|l| {
                    Some(Traco {
                        eq: l.eq.clone()?,
                        cor: cor_da_curva(l.cor),
                        estilo: match l.estilo {
                            1 => Estilo::Tracejada,
                            2 => Estilo::Pontilhada,
                            _ => Estilo::Cheia,
                        },
                    })
                })
                .collect(),
            amb: self.ambiente(),
            grade: self.ajustes.grade,
            eixos: self.ajustes.eixos,
            espessura: [1.0, 2.0, 3.0, 4.0][self.ajustes.espessura.clamp(0, 3) as usize],
            cores: Cores { fundo: rgb(c.surf), texto: rgb(c.ink), suave: rgb(c.mute) },
        }
    }

    pub fn redesenhar(&self, ui: &App) {
        if self.w >= 8.0 && self.h >= 8.0 {
            let _ = self.fila.send(self.pedido(ui.window().scale_factor()));
        }
        self.mostrar_rastro(ui);
    }

    fn funcoes(&self) -> Vec<(usize, &Equacao)> {
        self.linhas.iter().enumerate().filter(|(_, l)| l.visivel).filter_map(|(i, l)| Some((i, l.eq.as_ref()?))).collect()
    }

    fn row(&self, i: usize) -> EqRow {
        let l = &self.linhas[i];
        let [r, g, b] = cor_da_curva(l.cor);
        EqRow {
            texto: l.texto.as_str().into(),
            cor: slint::Color::from_rgb_u8(r, g, b),
            cor_n: l.cor as i32,
            estilo: l.estilo,
            visivel: l.visivel,
            erro: l.erro.as_str().into(),
            funcao: l.eq.as_ref().is_some_and(|e| e.funcao().is_some()),
        }
    }

    /// Refaz a lista inteira (ao criar, apagar ou trocar de tema).
    fn listar(&self) {
        self.m_eqs.set_vec((0..self.linhas.len()).map(|i| self.row(i)).collect::<Vec<_>>());
    }

    fn atualiza_row(&self, i: usize) {
        if i < self.m_eqs.row_count() {
            self.m_eqs.set_row_data(i, self.row(i));
        }
    }

    /// Letras usadas nas equações viram controles; as que saíram somem.
    fn acertar_vars(&mut self) {
        let usadas: std::collections::BTreeSet<u8> = self.linhas.iter().filter_map(|l| l.eq.as_ref()).flat_map(|e| e.letras.iter().copied()).collect();
        let mudou = self.vars.len() != usadas.len() || self.vars.keys().any(|k| !usadas.contains(k));
        self.vars.retain(|k, _| usadas.contains(k));
        for l in usadas {
            self.vars.entry(l).or_default();
        }
        if mudou {
            self.m_vars.set_vec(self.vars.iter().map(|(l, v)| var_row(*l, v)).collect::<Vec<_>>());
        }
    }

    fn atualiza_var(&self, i: usize) {
        if let Some((l, v)) = self.vars.iter().nth(i) {
            self.m_vars.set_row_data(i, var_row(*l, v));
        }
    }

    pub fn mudar_texto(&mut self, i: usize, t: &str) {
        let Some(l) = self.linhas.get_mut(i) else { return };
        l.texto = t.into();
        (l.eq, l.erro) = match (t.trim().is_empty(), Equacao::ler(t)) {
            (true, _) => (None, String::new()),
            (_, Ok(e)) => (Some(e), String::new()),
            (_, Err(e)) => (None, e),
        };
        self.atualiza_row(i);
        self.acertar_vars();
    }

    fn nova(&mut self) -> bool {
        if self.linhas.len() >= MAX_LINHAS {
            return false;
        }
        // A primeira cor que ninguém está usando.
        let cor = (0..CORES.len()).find(|c| self.linhas.iter().all(|l| l.cor != *c)).unwrap_or(self.linhas.len() % CORES.len());
        self.linhas.push(Linha::nova(cor));
        self.m_eqs.push(self.row(self.linhas.len() - 1));
        true
    }

    fn remover(&mut self, i: usize) {
        if i < self.linhas.len() {
            self.linhas.remove(i);
            if self.linhas.is_empty() {
                self.linhas.push(Linha::nova(0));
            }
            self.listar();
            self.acertar_vars();
        }
    }

    fn mostrar_rastro(&self, ui: &App) {
        let g = ui.global::<Graf>();
        let (Some(x), true) = (self.rastro_x, g.get_rastrear()) else {
            g.set_rastro(false);
            return;
        };
        let v = self.vista();
        let px = v.px(x, self.w);
        self.por_rastro(ui, px, g.get_rastro_y() as f64, f64::INFINITY);
    }

    fn por_rastro(&self, ui: &App, px: f64, py: f64, perto: f64) -> bool {
        let g = ui.global::<Graf>();
        let v = self.vista();
        let r = desenho::rastrear(&self.funcoes(), &self.ambiente(), &v, self.w, self.h, px, py);
        let Some((i, x, y)) = r.filter(|(_, _, y)| (v.py(*y, self.h) - py).abs() <= perto) else {
            g.set_rastro(false);
            return false;
        };
        let [r, gr, b] = cor_da_curva(self.linhas[i].cor);
        g.set_rastro_cor(slint::Color::from_rgb_u8(r, gr, b));
        g.set_rastro_x(px as f32);
        g.set_rastro_y(v.py(y, self.h) as f32);
        g.set_rastro_texto(format!("({} ; {})", analise::numero(x), analise::numero(y)).into());
        g.set_rastro(true);
        true
    }
}

impl Linha {
    fn nova(cor: usize) -> Self {
        Linha { texto: String::new(), eq: None, erro: String::new(), cor, estilo: 0, visivel: true }
    }
}

fn var_row(l: u8, v: &Var) -> VarRow {
    VarRow {
        nome: SharedString::from(((b'a' + l) as char).to_string()),
        valor: v.valor as f32,
        minimo: v.min as f32,
        maximo: v.max as f32,
        texto: texto_num(v.valor).into(),
        t_min: texto_num(v.min).into(),
        t_max: texto_num(v.max).into(),
        t_passo: texto_num(v.passo).into(),
    }
}

fn aviso(ui: &App, texto: &str, ok: bool) {
    let g = ui.global::<Graf>();
    g.set_aviso(texto.into());
    g.set_aviso_ok(ok);
    g.set_avisando(true);
    fluent::tema::evento(if ok { fluent::tema::Evento::Ok } else { fluent::tema::Evento::Erro });
    let w = ui.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_secs(3), move || {
        if let Some(ui) = w.upgrade() {
            ui.global::<Graf>().set_avisando(false);
        }
    });
}

/// Desenha em outra thread e entrega (largura, altura, RGBA) para `f`, que também roda lá.
fn exportar(ui: &App, g: &Grafico, f: impl FnOnce(u32, u32, Vec<u8>) -> Result<&'static str, String> + Send + 'static) {
    let p = g.pedido(ui.window().scale_factor().max(2.0));
    let w = ui.as_weak();
    std::thread::spawn(move || {
        let r = match desenho::desenhar(&p) {
            Some(pm) => f(pm.width(), pm.height(), pm.data().to_vec()),
            None => Err("Não consegui desenhar o gráfico.".into()),
        };
        let _ = w.upgrade_in_event_loop(move |ui| match r {
            Ok(t) => aviso(&ui, t, true),
            Err(e) => aviso(&ui, &e, false),
        });
    });
}

fn escolher_arquivo(ui: &App) -> Option<std::path::PathBuf> {
    if fluent::em_teste() {
        return std::env::var_os("CALCULADORA_PNG").map(Into::into);
    }
    rfd::FileDialog::new()
        .set_parent(&ui.window().window_handle())
        .set_title("Salvar imagem do gráfico")
        .add_filter("Imagem PNG", &["png"])
        .set_file_name("grafico.png")
        .save_file()
}

/// Liga o global `Graf`. `guardar` é chamado quando um ajuste que fica gravado muda.
pub fn ligar(ui: &App, ajustes: Ajustes, guardar: impl Fn(Ajustes) + 'static) -> Rc<RefCell<Grafico>> {
    let est = Rc::new(RefCell::new(Grafico::novo(ui, ajustes)));
    let g = ui.global::<Graf>();
    {
        let e = est.borrow();
        e.listar();
        g.set_eqs(ModelRc::from(e.m_eqs.clone()));
        g.set_vars(ModelRc::from(e.m_vars.clone()));
        g.set_unidade(ajustes.unidade);
        g.set_espessura(ajustes.espessura);
        g.set_grade(ajustes.grade);
        g.set_eixos(ajustes.eixos);
        let cores: Vec<slint::Color> = (0..CORES.len()).map(|i| cor_da_curva(i)).map(|[r, g, b]| slint::Color::from_rgb_u8(r, g, b)).collect();
        g.set_cores(ModelRc::new(VecModel::from(cores)));
    }
    let guardar = Rc::new(guardar);

    // Muda o estado e redesenha.
    macro_rules! on {
        ($cb:ident, |$ui:ident, $g:ident $(, $a:ident : $t:ty)*| $corpo:expr) => {{
            let (w, e) = (ui.as_weak(), est.clone());
            g.$cb(move |$($a: $t),*| {
                let Some($ui) = w.upgrade() else { return };
                let mut borrow = e.borrow_mut();
                let $g = &mut *borrow;
                $corpo;
                $g.redesenhar(&$ui);
            });
        }};
    }

    on!(on_redimensionar, |ui, g, w: f32, h: f32| {
        let (w, h) = (w as f64, h as f64);
        if let Some(v) = g.vista.filter(|_| g.w > 8.0 && g.h > 8.0 && w > 8.0 && h > 8.0) {
            // Mantém a escala: a janela maior mostra mais, em volta do mesmo centro.
            let (cx, cy) = ((v.x0 + v.x1) / 2.0, (v.y0 + v.y1) / 2.0);
            let (mx, my) = ((v.x1 - v.x0) / 2.0 * w / g.w, (v.y1 - v.y0) / 2.0 * h / g.h);
            g.vista = Some(Vista { x0: cx - mx, x1: cx + mx, y0: cy - my, y1: cy + my });
        }
        (g.w, g.h) = (w, h);
        let _ = &ui;
    });
    on!(on_arrastar, |ui, g, dx: f32, dy: f32| {
        let _ = &ui;
        g.vista = Some(g.vista().mover(dx as f64, dy as f64, g.w, g.h));
    });
    on!(on_zoom, |ui, g, f: f32, x: f32, y: f32| {
        let _ = &ui;
        let (x, y) = if x < 0.0 { (g.w / 2.0, g.h / 2.0) } else { (x as f64, y as f64) };
        g.vista = Some(g.vista().zoom(f as f64, x, y, g.w, g.h));
    });
    on!(on_ajustar, |ui, g| {
        let _ = &ui;
        let v = {
            let f = g.funcoes();
            let eqs: Vec<&Equacao> = f.iter().map(|(_, e)| *e).collect();
            desenho::ajustar(&eqs, &g.ambiente(), &g.vista(), g.w, g.h)
        };
        g.vista = Some(v);
    });
    on!(on_vista_padrao, |ui, g| {
        let _ = &ui;
        g.vista = None;
    });
    on!(on_mudar_texto, |ui, g, i: i32, t: SharedString| {
        let _ = &ui;
        g.mudar_texto(i as usize, &t);
    });
    on!(on_nova, |ui, g| {
        if g.nova() {
            ui.global::<Graf>().set_ativa(g.linhas.len() as i32 - 1);
        } else {
            aviso(&ui, "O limite é de 20 funções.", false);
        }
    });
    on!(on_remover, |ui, g, i: i32| {
        g.remover(i as usize);
        let gl = ui.global::<Graf>();
        gl.set_ativa(gl.get_ativa().min(g.linhas.len() as i32 - 1));
    });
    on!(on_mudar_visivel, |ui, g, i: i32| {
        let _ = &ui;
        if let Some(l) = g.linhas.get_mut(i as usize) {
            l.visivel = !l.visivel;
            g.atualiza_row(i as usize);
        }
    });
    on!(on_mudar_cor, |ui, g, i: i32, c: i32| {
        let _ = &ui;
        if let Some(l) = g.linhas.get_mut(i as usize) {
            l.cor = c.clamp(0, CORES.len() as i32 - 1) as usize;
            g.atualiza_row(i as usize);
        }
    });
    on!(on_mudar_estilo, |ui, g, i: i32, k: i32| {
        let _ = &ui;
        if let Some(l) = g.linhas.get_mut(i as usize) {
            l.estilo = k.clamp(0, 2);
            g.atualiza_row(i as usize);
        }
    });
    on!(on_var_valor, |ui, g, i: i32, v: f32| {
        let _ = &ui;
        if let Some(x) = g.vars.values_mut().nth(i as usize) {
            x.valor = x.encaixar(v as f64);
            g.atualiza_var(i as usize);
        }
    });
    on!(on_var_faixa, |ui, g, i: i32, a: SharedString, b: SharedString, p: SharedString| {
        let nums = (ler_num(&a), ler_num(&b), ler_num(&p));
        match (nums, g.vars.values_mut().nth(i as usize)) {
            ((Some(a), Some(b), Some(p)), Some(x)) if a < b && p > 0.0 && p <= b - a => {
                *x = Var { valor: x.valor.clamp(a, b), min: a, max: b, passo: p };
                g.atualiza_var(i as usize);
            }
            _ => aviso(&ui, "Confira: o mínimo tem de ser menor que o máximo, e o passo, maior que zero.", false),
        }
    });
    let gd = guardar.clone();
    on!(on_mudar_ajustes, |ui, g| {
        let gl = ui.global::<Graf>();
        g.ajustes = Ajustes { unidade: gl.get_unidade(), espessura: gl.get_espessura(), grade: gl.get_grade(), eixos: gl.get_eixos() };
        gd(g.ajustes);
    });
    on!(on_abrir_janela, |ui, g| {
        let (v, gl) = (g.vista(), ui.global::<Graf>());
        gl.set_t_x0(texto_num(v.x0).into());
        gl.set_t_x1(texto_num(v.x1).into());
        gl.set_t_y0(texto_num(v.y0).into());
        gl.set_t_y1(texto_num(v.y1).into());
        gl.set_erro_janela("".into());
    });
    on!(on_mudar_janela, |ui, g, x0: SharedString, x1: SharedString, y0: SharedString, y1: SharedString| {
        let gl = ui.global::<Graf>();
        let v = match (ler_num(&x0), ler_num(&x1), ler_num(&y0), ler_num(&y1)) {
            (Some(x0), Some(x1), Some(y0), Some(y1)) => Some(Vista { x0, x1, y0, y1 }).filter(Vista::valida),
            _ => None,
        };
        gl.set_erro_janela(if v.is_some() { "" } else { "O mínimo tem de ser menor que o máximo." }.into());
        if v.is_some() {
            g.vista = v;
        }
    });
    on!(on_mudar_rastreio, |ui, g| {
        g.rastro_x = ui.global::<Graf>().get_rastrear().then(|| {
            let v = g.vista();
            (v.x0 + v.x1) / 2.0
        });
    });

    // Estes não redesenham.
    let (w, e) = (ui.as_weak(), est.clone());
    g.on_ponteiro(move |x, y, dentro| {
        let (Some(ui), Ok(mut g)) = (w.upgrade(), e.try_borrow_mut()) else { return };
        let ativo = ui.global::<Graf>().get_rastrear();
        if !dentro {
            if !ativo {
                ui.global::<Graf>().set_rastro(false);
            }
            return;
        }
        let v = g.vista();
        if g.por_rastro(&ui, x as f64, y as f64, if ativo { f64::INFINITY } else { 14.0 }) && ativo {
            g.rastro_x = Some(v.x(x as f64, g.w));
        }
    });
    let (w, e) = (ui.as_weak(), est.clone());
    g.on_analisar(move |i| {
        let Some(ui) = w.upgrade() else { return };
        let e = e.borrow();
        let Some(l) = e.linhas.get(i as usize) else { return };
        let Some(n) = l.eq.as_ref().and_then(|q| q.funcao()).cloned() else { return };
        let gl = ui.global::<Graf>();
        gl.set_analise(ModelRc::default());
        gl.set_analise_titulo(l.texto.as_str().into());
        gl.set_analisando(true);
        gl.set_analise_aberta(true);
        let (amb, w) = (e.ambiente(), ui.as_weak());
        let titulo = l.texto.clone();
        std::thread::spawn(move || {
            let r: Vec<(SharedString, SharedString)> = analise::analisar(&n, &amb).into_iter().map(|i| (i.titulo.into(), i.texto.into())).collect();
            let _ = w.upgrade_in_event_loop(move |ui| {
                let gl = ui.global::<Graf>();
                // Se a pessoa já pediu outra função, esta resposta não serve mais.
                if gl.get_analise_titulo() == titulo.as_str() {
                    let v: Vec<AnaliseRow> = r.into_iter().map(|(titulo, texto)| AnaliseRow { titulo, texto }).collect();
                    gl.set_analise(ModelRc::new(VecModel::from(v)));
                    gl.set_analisando(false);
                }
            });
        });
    });
    let (w, e) = (ui.as_weak(), est.clone());
    g.on_copiar_imagem(move || {
        let Some(ui) = w.upgrade() else { return };
        exportar(&ui, &e.borrow(), |w, h, px| {
            if crate::area::copiar_imagem(w as usize, h as usize, px) { Ok("Imagem copiada.") } else { Err("Não consegui copiar a imagem.".into()) }
        });
    });
    let (w, e) = (ui.as_weak(), est.clone());
    g.on_salvar_imagem(move || {
        // Fora do clique: o diálogo do Windows tem o próprio loop de mensagens.
        let (w, e) = (w.clone(), e.clone());
        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
            let Some(ui) = w.upgrade() else { return };
            let Some(mut arq) = escolher_arquivo(&ui) else { return };
            if arq.extension().is_none() {
                arq.set_extension("png");
            }
            exportar(&ui, &e.borrow(), move |w, h, px| {
                let img = image::RgbaImage::from_raw(w, h, px).ok_or("Não consegui montar a imagem.")?;
                let tmp = arq.with_extension("png.tmp");
                img.save_with_format(&tmp, image::ImageFormat::Png)
                    .map_err(|e| e.to_string())
                    .and_then(|_| std::fs::rename(&tmp, &arq).map_err(|e| e.to_string()))
                    .map_err(|e| {
                        let _ = std::fs::remove_file(&tmp);
                        format!("Não consegui salvar: {e}")
                    })?;
                Ok("Imagem salva.")
            });
        });
    });
    g.on_editar(|t, a, b, novo| {
        let (texto, cursor) = editar(&t, a.max(0) as usize, b.max(0) as usize, &novo);
        Edicao { texto: texto.into(), cursor: cursor as i32 }
    });

    // Tema novo: cores novas nas curvas e no fundo.
    let (w, e) = (ui.as_weak(), est.clone());
    fluent::tema::ligar(move |_| {
        // A primeira chamada é dentro do próprio `ligar`; o resto vem do temporizador do tema.
        let (w, e) = (w.clone(), e.clone());
        let vive = w.upgrade().is_some();
        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
            if let (Some(ui), Ok(g)) = (w.upgrade(), e.try_borrow()) {
                (0..g.linhas.len()).for_each(|i| g.atualiza_row(i));
                let cores: Vec<slint::Color> = (0..CORES.len()).map(|i| cor_da_curva(i)).map(|[r, g, b]| slint::Color::from_rgb_u8(r, g, b)).collect();
                ui.global::<Graf>().set_cores(ModelRc::new(VecModel::from(cores)));
                g.redesenhar(&ui);
            }
        });
        vive
    });
    est
}

/// Atalhos com o foco no gráfico: Ctrl + e Ctrl −, Ctrl 0, setas.
pub fn tecla(ui: &App, est: &Rc<RefCell<Grafico>>, texto: &str, ctrl: bool) -> bool {
    use slint::platform::Key;
    let g = ui.global::<Graf>();
    let e = |k: Key| texto.chars().eq(std::iter::once(char::from(k)));
    if ctrl {
        match texto {
            "+" | "=" => g.invoke_zoom(0.8, -1.0, 0.0),
            "-" => g.invoke_zoom(1.25, -1.0, 0.0),
            "0" => g.invoke_vista_padrao(),
            t if t.eq_ignore_ascii_case("c") => g.invoke_copiar_imagem(),
            t if t.eq_ignore_ascii_case("s") => g.invoke_salvar_imagem(),
            _ => return false,
        }
        return true;
    }
    let (dx, dy) = if e(Key::LeftArrow) {
        (1.0, 0.0)
    } else if e(Key::RightArrow) {
        (-1.0, 0.0)
    } else if e(Key::UpArrow) {
        (0.0, 1.0)
    } else if e(Key::DownArrow) {
        (0.0, -1.0)
    } else {
        return false;
    };
    let rastreando = g.get_rastrear() && dx != 0.0;
    if rastreando {
        let mut s = est.borrow_mut();
        let v = s.vista();
        let passo = (v.x1 - v.x0) / s.w.max(1.0) * 2.0;
        let x = s.rastro_x.unwrap_or((v.x0 + v.x1) / 2.0) - dx * passo;
        s.rastro_x = Some(x.clamp(v.x0, v.x1));
        s.mostrar_rastro(ui);
    } else {
        g.invoke_arrastar(dx as f32 * 40.0, dy as f32 * 40.0);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edicao_pelo_teclado_da_tela() {
        assert_eq!(editar("x+1", 1, 1, "²"), ("x²+1".into(), 3));
        assert_eq!(editar("x²+1", 3, 3, "⌫"), ("x+1".into(), 1));
        assert_eq!(editar("2sin(", 5, 5, "⌫"), ("2".into(), 1));
        assert_eq!(editar("abc", 0, 2, "⌫"), ("c".into(), 0));
        assert_eq!(editar("", 0, 0, "⌫"), ("".into(), 0));
        // Posição no meio de um caractere não quebra.
        assert_eq!(editar("²x", 1, 1, "a").0, "a²x");
        assert_eq!(editar("x", 9, 9, "+").0, "x+");
    }

    #[test]
    fn variavel_encaixa_no_passo() {
        let v = Var { valor: 0.0, min: -1.0, max: 1.0, passo: 0.1 };
        assert_eq!(v.encaixar(0.3000001), 0.3);
        assert_eq!(v.encaixar(5.0), 1.0);
        assert_eq!(v.encaixar(-0.04), 0.0);
        assert_eq!(ler_num("2π"), Some(2.0 * std::f64::consts::PI));
        assert_eq!(ler_num("-1/2"), Some(-0.5));
        assert_eq!(ler_num("x"), None);
        assert_eq!(ler_num("a"), None);
        assert_eq!(texto_num(-0.5), "-0,5");
    }
}
