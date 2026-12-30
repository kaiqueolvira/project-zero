//! Estado do app e o que vai para a tela: guias, editor, barra de status e perguntas.

use crate::doc::{self, Ajustes, Doc, Fora, MAX_FORMATADO, Sessao, Visao};
use crate::editor::{Cena, Editor, Fx};
use crate::leiaute::{self, Params};
use crate::md::Tipo;
use crate::orto::{Orto, Pedido, Resposta, TIPOS};
use crate::pagina;
use crate::text::{self, Busca};
use crate::*;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::collections::HashSet;
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

pub type Depois = Box<dyn FnOnce(&App, &mut Estado)>;
type Resp = Box<dyn FnOnce(&App, &mut Estado, i32)>;

#[derive(Default)]
pub struct Achados {
    pub chave: Option<(u64, u64, bool, String, Busca)>,
    pub v: Rc<Vec<(usize, usize)>>,
    /// Procurando em outra thread (arquivo grande).
    pub espera: bool,
}

pub struct Estado {
    pub docs: Vec<Doc>,
    pub atual: usize,
    pub aj: Ajustes,
    /// Esta janela guarda a sessão ao fechar (só a primeira).
    pub sessao: bool,
    pub ultima: Vec<(u64, u64, usize, i32, &'static str, u8, bool, bool, u8)>,
    pub orto: Orto,
    pub orto_marcado: bool,
    pub recentes: Vec<PathBuf>,
    pub achados: Achados,
    pub perguntas: std::collections::VecDeque<(Texto, Resp)>,
    pub salvando: HashSet<u64>,
    pub area: (f32, f32),
    pub mouse: (f32, f32),
    pub clique: Option<(std::time::Instant, f32, f32, u32)>,
    pub arrasta: bool,
    pub rolagem: slint::Timer,
    pub recado: slint::Timer,
    /// Palavra errada do menu de contexto e a posição do menu.
    pub ctx: Option<Ctx>,
    pub n: u64,
    pub guia_menu: usize,
    /// Correção automática em andamento: (pedido, documento, onde, palavra).
    pub corrige: Option<(u64, u64, Range<usize>, String)>,
    pub ultima_corrigida: Option<(u64, String)>,
    pub nao_corrige: HashSet<String>,
    pub familias: Vec<String>,
    pub ui: Modelos,
}

pub struct Ctx {
    pub n: u64,
    pub palavra: Option<(Range<usize>, String)>,
    pub errada: bool,
    pub sugestoes: Vec<String>,
    pub link: Option<String>,
    pub pos: (f32, f32),
    pub aberto: bool,
}

#[derive(Clone)]
pub struct Texto {
    pub titulo: String,
    pub texto: String,
    pub sim: &'static str,
    pub outra: &'static str,
    pub cancela: &'static str,
    pub perigo: bool,
}

pub struct Modelos {
    pub trechos: Rc<VecModel<Trecho>>,
    pub faixas: Rc<VecModel<Faixa>>,
    pub ondas: Rc<VecModel<Onda>>,
    pub guias: Rc<VecModel<TabInfo>>,
}

thread_local! {
    /// Janela e estado, para o que chega de fora do laço de eventos.
    static CTX: RefCell<Option<(slint::Weak<App>, Rc<RefCell<Estado>>)>> = const { RefCell::new(None) };
}

pub fn registra(ui: &App, st: &Rc<RefCell<Estado>>) {
    CTX.with(|c| *c.borrow_mut() = Some((ui.as_weak(), st.clone())));
}

/// Roda com a janela e o estado; se estiverem em uso (um diálogo do Windows aberto), espera.
pub fn com(f: impl FnOnce(&App, &mut Estado) + 'static) {
    let Some((w, s)) = CTX.with(|c| c.borrow().as_ref().map(|(w, s)| (w.clone(), s.clone()))) else { return };
    let Some(ui) = w.upgrade() else { return };
    if let Ok(mut st) = s.try_borrow_mut() {
        f(&ui, &mut st);
        return;
    }
    slint::Timer::single_shot(Duration::from_millis(60), move || com(f));
}

/// O mesmo, para resultado vindo de outra thread.
pub fn da_thread(f: impl FnOnce(&App, &mut Estado) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || com(f));
}

/// Chamada direta da interface: se o estado estiver ocupado, ignora.
pub fn ja<R: Default>(f: impl FnOnce(&App, &mut Estado) -> R) -> R {
    let Some((w, s)) = CTX.with(|c| c.borrow().as_ref().map(|(w, s)| (w.clone(), s.clone()))) else { return R::default() };
    match (w.upgrade(), s.try_borrow_mut()) {
        (Some(ui), Ok(mut st)) => f(&ui, &mut st),
        _ => R::default(),
    }
}

/// Atualiza um modelo mexendo só no que mudou.
fn poe<T: Clone + PartialEq + 'static>(m: &VecModel<T>, v: Vec<T>) {
    let n = m.row_count();
    if v.len() < n {
        for i in (v.len()..n).rev() {
            m.remove(i);
        }
    }
    for (i, x) in v.into_iter().enumerate() {
        if i >= n {
            m.push(x);
        } else if m.row_data(i).as_ref() != Some(&x) {
            m.set_row_data(i, x);
        }
    }
}

fn onda(w: f32) -> SharedString {
    let mut s = String::from("M 0 3");
    let (mut x, mut k) = (0.0, false);
    while x < w {
        x = (x + 2.5f32).min(w);
        s += &format!(" L {x:.1} {}", if k { 3 } else { 1 });
        k = !k;
    }
    s.into()
}

pub fn fmt_int(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    out
}

/// Encurta um nome para caber na barra de status ("começo…fim").
pub fn encurta(nome: &str, max: usize) -> String {
    let c: Vec<char> = nome.chars().collect();
    if c.len() <= max {
        return nome.to_owned();
    }
    let a = (max - 1) / 2;
    let z = max - 1 - a;
    format!("{}…{}", c[..a].iter().collect::<String>(), c[c.len() - z..].iter().collect::<String>())
}

impl Estado {
    pub fn doc(&self) -> &Doc {
        &self.docs[self.atual]
    }
    pub fn ed(&mut self) -> &mut Editor {
        &mut self.docs[self.atual].ed
    }
    pub fn indice(&self, id: u64) -> Option<usize> {
        self.docs.iter().position(|d| d.id == id)
    }
    pub fn sem_titulo(&self) -> u32 {
        (1..).find(|n| !self.docs.iter().any(|d| d.path.is_none() && d.untitled == *n)).unwrap_or(1)
    }

    fn params(&self, ui: &App) -> Params {
        let d = self.doc();
        Params {
            familia: self.aj.font_family.clone(),
            mono: doc::MONO.into(),
            tam: self.aj.font_size * 1.3333 * d.zoom as f32 / 100.0,
            peso: if self.aj.estilo >= 2 { 700 } else { 400 },
            italico: self.aj.estilo & 1 == 1,
            escala: ui.window().scale_factor(),
            largura: self.aj.word_wrap.then(|| (self.area.0 - 2.0 * editor::MARGEM_X - 8.0).max(40.0)),
            rtl: d.rtl,
        }
    }

    /// Chama o editor com as fontes da janela à mão.
    pub fn cena<R>(&mut self, ui: &App, f: impl FnOnce(&mut Editor, &mut Cena) -> R) -> Option<R> {
        let p = self.params(ui);
        let (w, h) = self.area;
        let ed = &mut self.docs[self.atual].ed;
        leiaute::com_fontes(|cx| f(ed, &mut Cena { cx, p: &p, w, h }))
    }
}

/// Repinta o editor. `segue`: rola até o cursor aparecer.
pub fn pinta(ui: &App, st: &mut Estado, segue: bool) {
    if st.area.0 < 1.0 || st.doc().loading {
        poe(&st.ui.trechos, vec![]);
        poe(&st.ui.faixas, vec![]);
        poe(&st.ui.ondas, vec![]);
        return;
    }
    if segue {
        st.cena(ui, |e, c| e.mostra_cursor(c));
    }
    let achados = if ui.get_show_find() { st.achados.v.clone() } else { Rc::new(vec![]) };
    let p = st.params(ui);
    let (w, h) = st.area;
    let vale = st.aj.orto.vale(&st.doc().ext());
    let Estado { docs, atual, orto, .. } = &mut *st;
    let ed = &mut docs[*atual].ed;
    let Some(q) = leiaute::com_fontes(|cx| ed.pinta(&mut Cena { cx, p: &p, w, h }, &achados, |t| if vale { orto.erros(t) } else { vec![] })) else { return };
    let (sx, sy) = (ed.sx, ed.sy);
    let letras = q
        .letras
        .into_iter()
        .map(|l| Trecho {
            x: l.p.x,
            y: l.p.y,
            w: l.p.w,
            h: l.p.h,
            texto: l.p.txt.into(),
            tam: l.p.tam,
            peso: l.p.peso as i32,
            italico: l.p.italico,
            mono: l.p.mono,
            icone: l.icone,
            sublinha: l.sub,
            cor: l.cor as i32,
        })
        .collect();
    let faixas = q
        .faixas
        .into_iter()
        .map(|f| Faixa {
            x: f.x,
            y: f.y,
            w: f.w,
            h: f.h,
            tipo: match f.t {
                Fx::Selecao => 0,
                Fx::Codigo => 1,
                Fx::Citacao => 2,
                Fx::Grade => 3,
                Fx::Risco => 4,
                Fx::Achado => 5,
                Fx::Cabecalho => 6,
            },
        })
        .collect();
    let ondas = q.ondas.into_iter().map(|o| Onda { x: o.0, y: o.1, w: o.2, desenho: onda(o.2) }).collect();
    poe(&st.ui.faixas, faixas);
    poe(&st.ui.trechos, letras);
    poe(&st.ui.ondas, ondas);
    ui.set_cur_x(q.cursor.0);
    ui.set_cur_y(q.cursor.1);
    ui.set_cur_h(q.cursor.2);
    ui.set_total_w(if st.aj.word_wrap { w } else { q.total.0 });
    ui.set_total_h(q.total.1);
    ui.set_rola_x(-sx);
    ui.set_rola_y(-(sy as f32));
    // Verifica o que apareceu, com uma folga para não competir com a digitação.
    if vale && st.orto.falta() && !st.orto_marcado {
        st.orto_marcado = true;
        slint::Timer::single_shot(Duration::from_millis(150), || {
            com(|_, st| {
                st.orto_marcado = false;
                st.orto.pede();
            })
        });
    }
}

/// Depois de mexer no texto ou no cursor: pinta e atualiza a barra de status.
pub fn mexeu(ui: &App, st: &mut Estado) {
    pinta(ui, st, true);
    situacao(ui, st);
}

pub fn guias(ui: &App, st: &Estado) {
    poe(&st.ui.guias, st.docs.iter().map(|d| TabInfo { title: d.titulo().into(), modified: d.modificado() }).collect());
    if ui.get_current_tab() != st.atual as i32 {
        ui.set_current_tab(st.atual as i32);
    }
}

pub fn situacao(ui: &App, st: &Estado) {
    guias(ui, st);
    let d = st.doc();
    ui.set_tab_title(d.titulo().into());
    ui.set_status_name(encurta(&d.titulo(), 32).into());
    ui.set_line_ending(d.fim.label().into());
    ui.set_encoding(d.enc.into());
    ui.set_zoom(d.zoom);
    ui.set_no_disco(d.path.is_some());
    ui.set_loading(if d.loading { format!("Abrindo {}…", d.titulo()).into() } else { "".into() });
    ui.set_formatado(d.ed.formatado);
    ui.set_visao(if !st.aj.formatacao || !(d.md() || d.ed.formatado || d.visao != Visao::Auto) { "" } else if d.ed.formatado { "Formatado" } else { "Sintaxe" }.into());
    ui.set_rtl(d.rtl);
    let (f, t, link) = if d.loading { (0, Tipo::Par, false) } else { d.ed.estilo_atual() };
    ui.set_marcas(f as i32);
    ui.set_em_link(link);
    ui.set_em_tabela(d.ed.em_tabela());
    ui.set_bloco(match t {
        Tipo::Titulo(n) => n as i32,
        Tipo::Marcador => 10,
        Tipo::Numero => 11,
        Tipo::Tarefa(_) => 12,
        Tipo::Citacao => 13,
        _ => 0,
    });
    ui.set_tem_selecao(d.ed.tem_selecao());
    ui.set_pode_desfazer(d.ed.pode_desfazer());
    ui.set_pode_refazer(d.ed.pode_refazer());
    ui.set_linha_lida(d.ed.linha_lida().into());
    let (ln, col) = d.ed.posicao();
    ui.set_cursor_pos(format!("Ln {}, Col {}", fmt_int(ln), fmt_int(col)).into());
    let quantos = |n: usize| if n == 1 { "1 caractere".to_string() } else { format!("{} caracteres", fmt_int(n)) };
    let n = d.letras();
    ui.set_stats(if d.ed.tem_selecao() {
        let s = if d.ed.formatado { d.ed.selecionado().chars().count() } else { d.ed.texto()[d.ed.selecao()].chars().count() };
        format!("{} de {}", fmt_int(s), quantos(n)).into()
    } else {
        quantos(n).into()
    });
    let nome = d.titulo();
    let (a, b, c) = match d.fora {
        Some(Fora::Mudou(_)) if d.modificado() => (format!("{nome} foi mudado por outro programa. Recarregar descarta as suas alterações."), "Recarregar", "Manter o meu"),
        Some(Fora::Mudou(_)) => (format!("{nome} foi mudado por outro programa."), "Recarregar", "Manter"),
        Some(Fora::Sumiu) => (format!("{nome} foi apagado ou movido. O texto continua aqui; salve para gravar de novo."), "Salvar", "Dispensar"),
        None => (String::new(), "", ""),
    };
    ui.set_aviso(a.into());
    ui.set_aviso_a(b.into());
    ui.set_aviso_b(c.into());
}

/// Mostra a guia `i`.
pub fn mostra(ui: &App, st: &mut Estado, i: usize) {
    st.atual = i.min(st.docs.len() - 1);
    st.arrasta = false;
    st.achados = Achados::default();
    let f = st.aj.formatacao;
    st.docs[st.atual].acerta_visao(f);
    if ui.get_show_find() {
        acha(ui, st);
        conta_achados(ui, st);
    }
    pinta(ui, st, false);
    situacao(ui, st);
    if !ui.get_perg_aberta() && !ui.get_show_settings() {
        ui.invoke_focus_editor();
    }
}

// ------------------------------------------------------------ perguntas e recados

fn mostra_pergunta(ui: &App, st: &Estado) {
    if let Some((t, _)) = st.perguntas.front() {
        ui.set_perg_titulo(t.titulo.clone().into());
        ui.set_perg_texto(t.texto.clone().into());
        ui.set_perg_sim(t.sim.into());
        ui.set_perg_outra(t.outra.into());
        ui.set_perg_cancela(t.cancela.into());
        ui.set_perg_perigo(t.perigo);
        ui.set_perg_aberta(true);
    }
}

/// Pergunta dentro da janela. A resposta: 1 = `sim`, 2 = `outra`, 0 = cancelar.
pub fn pergunta(ui: &App, st: &mut Estado, t: Texto, f: impl FnOnce(&App, &mut Estado, i32) + 'static) {
    st.perguntas.push_back((t, Box::new(f)));
    if st.perguntas.len() == 1 {
        mostra_pergunta(ui, st);
    }
}

pub fn respondeu(ui: &App, st: &mut Estado, r: i32) {
    ui.set_perg_aberta(false);
    if let Some((_, f)) = st.perguntas.pop_front() {
        // Uma pergunta feita pela resposta entra na fila e aparece logo abaixo.
        let havia = st.perguntas.len();
        f(ui, st, r);
        if havia > 0 || st.perguntas.len() > 1 {
            mostra_pergunta(ui, st);
        }
    }
}

pub fn erro(ui: &App, st: &mut Estado, titulo: &str, texto: String) {
    fluent::tema::evento(fluent::tema::Evento::Erro);
    pergunta(ui, st, Texto { titulo: titulo.into(), texto, sim: "Entendi", outra: "", cancela: "", perigo: false }, |_, _, _| {});
}

pub fn recado(ui: &App, st: &mut Estado, t: impl Into<SharedString>) {
    ui.set_recado(t.into());
    ui.set_recado_visivel(true);
    let w = ui.as_weak();
    st.recado.start(slint::TimerMode::SingleShot, Duration::from_millis(3200), move || {
        if let Some(ui) = w.upgrade() {
            ui.set_recado_visivel(false);
        }
    });
}

// ------------------------------------------------------------ busca

const BUSCA_THREAD: usize = 4 * 1024 * 1024;

/// Acha as ocorrências do que está na barra. `false` = ainda procurando (arquivo grande).
pub fn acha(ui: &App, st: &mut Estado) -> bool {
    let q: String = ui.get_find_query().into();
    let o = Busca { caixa: ui.get_find_case(), inteira: ui.get_find_word() };
    let d = &st.docs[st.atual];
    let k = (d.id, d.ed.rev, d.ed.formatado, q.clone(), o);
    if st.achados.chave.as_ref() == Some(&k) {
        return !st.achados.espera;
    }
    if d.ed.texto().len() < BUSCA_THREAD || q.is_empty() {
        st.achados = Achados { v: Rc::new(d.ed.procura(&q, o)), chave: Some(k), espera: false };
        return true;
    }
    let t = d.ed.texto().to_string();
    st.achados = Achados { chave: Some(k.clone()), v: Rc::new(vec![]), espera: true };
    ui.set_find_status("Procurando…".into());
    std::thread::spawn(move || {
        let v = text::procura(&t, &q, o);
        da_thread(move |ui, st| {
            if st.achados.chave.as_ref() == Some(&k) {
                st.achados.v = Rc::new(v);
                st.achados.espera = false;
                localiza(ui, st, true, true);
            }
        });
    });
    false
}

fn conta_achados(ui: &App, st: &Estado) {
    let s = st.doc().ed.selecao();
    let v = &st.achados.v;
    ui.set_find_status(if ui.get_find_query().is_empty() || st.achados.espera {
        "".into()
    } else if v.is_empty() {
        "Nenhum resultado".into()
    } else if let Ok(i) = v.binary_search(&(s.start, s.end)) {
        format!("{} de {}", fmt_int(i + 1), fmt_int(v.len())).into()
    } else {
        format!("{} resultados", fmt_int(v.len())).into()
    });
}

/// Vai para a próxima (ou anterior) ocorrência. `aqui`: vale também a que está sob a seleção.
pub fn localiza(ui: &App, st: &mut Estado, frente: bool, aqui: bool) {
    if ui.get_find_query().is_empty() {
        st.achados = Achados::default();
        ui.set_find_status("".into());
        return pinta(ui, st, false);
    }
    if !acha(ui, st) {
        return;
    }
    let s = st.doc().ed.selecao();
    let v = st.achados.v.clone();
    let i = if frente {
        let de = if aqui || s.is_empty() { s.start } else { s.start + 1 };
        Some(v.partition_point(|m| m.0 < de)).filter(|i| *i < v.len())
    } else {
        v.partition_point(|m| m.0 < s.start).checked_sub(1)
    };
    let volta = ui.get_find_wrap() || aqui;
    let (i, deu_volta) = match i {
        Some(i) => (i, false),
        None if v.is_empty() || !volta => {
            conta_achados(ui, st);
            if !v.is_empty() {
                ui.set_find_status(if frente { "Fim do documento" } else { "Início do documento" }.into());
            }
            return pinta(ui, st, false);
        }
        None => (if frente { 0 } else { v.len() - 1 }, true),
    };
    st.ed().marca(v[i].0, v[i].1);
    mexeu(ui, st);
    conta_achados(ui, st);
    if deu_volta && !aqui && v.len() > 1 {
        ui.set_find_status(format!("{} · {}", ui.get_find_status(), if frente { "voltou ao início" } else { "voltou ao fim" }).into());
    }
}

pub fn abre_busca(ui: &App, st: &mut Estado, troca: bool) {
    // Como no original, procura o que estiver selecionado.
    let s = st.doc().ed.selecionado();
    if !s.is_empty() && !s.contains('\n') && s.len() <= 400 {
        ui.set_find_query(s.into());
    }
    ui.set_show_settings(false);
    ui.set_show_find(true);
    ui.set_find_replace(troca);
    if acha(ui, st) {
        conta_achados(ui, st);
    }
    pinta(ui, st, false);
    ui.invoke_focus_find();
}

/// O texto mudou com a busca aberta.
pub fn refaz_busca(ui: &App, st: &mut Estado) {
    if ui.get_show_find() && !ui.get_find_query().is_empty() && st.doc().ed.texto().len() < BUSCA_THREAD {
        acha(ui, st);
        conta_achados(ui, st);
    }
}

// ------------------------------------------------------------ sessão

static VEZ: std::sync::Mutex<u64> = std::sync::Mutex::new(0);
/// A última gravação das guias falhou.
static FALHOU: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Grava as guias abertas. Com `espera`, devolve se deu certo.
pub fn guarda_sessao(st: &mut Estado, espera: bool) -> bool {
    if !st.sessao {
        return true;
    }
    let mut r: Vec<_> = st.docs.iter().map(Doc::resumo).collect();
    r.push((0, 0, st.atual, 0, "", 0, false, false, 0));
    // A gravação anterior, em segundo plano, pode ter falhado: tenta de novo.
    if r == st.ultima && !espera && !FALHOU.load(std::sync::atomic::Ordering::Relaxed) {
        return true;
    }
    st.ultima = r;
    let s = Sessao { docs: st.docs.iter().map(Doc::para_salvar).collect(), current: st.atual };
    st.n += 1;
    let n = st.n;
    let grava = move || {
        let Ok(mut v) = VEZ.lock() else { return false };
        if n <= *v {
            return true;
        }
        let ok = doc::grava_json("sessao.json", &s);
        if ok {
            *v = n;
        }
        FALHOU.store(!ok, std::sync::atomic::Ordering::Relaxed);
        ok
    };
    if espera {
        return grava();
    }
    std::thread::spawn(grava);
    true
}

pub fn guarda_ajustes(ui: &App, st: &mut Estado) {
    st.aj.busca_caixa = ui.get_find_case();
    st.aj.busca_inteira = ui.get_find_word();
    st.aj.busca_volta = ui.get_find_wrap();
    doc::grava_json("configuracoes.json", &st.aj);
}

// ------------------------------------------------------------ configurações na tela

const TAMANHOS: [&str; 16] = ["8", "9", "10", "11", "12", "14", "16", "18", "20", "22", "24", "26", "28", "36", "48", "72"];

fn lista(v: impl IntoIterator<Item = impl Into<SharedString>>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(v.into_iter().map(Into::into).collect::<Vec<SharedString>>()))
}

pub fn mostra_ajustes(ui: &App, st: &mut Estado) {
    let a = &st.aj;
    ui.set_word_wrap(a.word_wrap);
    ui.set_status_bar(a.status_bar);
    ui.set_font_family(a.font_family.clone().into());
    ui.set_font_size(a.font_size);
    ui.set_estilo(a.estilo as i32);
    ui.set_formatacao(a.formatacao);
    ui.set_em_janela(a.em_janela);
    ui.set_continua(a.continua);
    ui.set_usa_recentes(a.recentes);
    ui.set_orto(a.orto.liga);
    ui.set_orto_auto(a.orto.auto);
    ui.set_orto_pt(a.orto.pt);
    ui.set_orto_en(a.orto.en);
    ui.set_tem_pt(st.orto.tem.0);
    ui.set_tem_en(st.orto.tem.1);
    ui.set_tipos_orto(ModelRc::new(VecModel::from(TIPOS.iter().map(|t| TipoOrto { nome: t.1.into(), ligado: !a.orto.fora.iter().any(|f| f == t.0) }).collect::<Vec<_>>())));
    if st.familias.is_empty() {
        let mut v = leiaute::familias();
        v.retain(|f| f != doc::MONO && f != doc::SANS);
        v.splice(0..0, [doc::MONO.to_string(), doc::SANS.to_string()]);
        ui.set_familias(lista(v.iter().map(String::as_str)));
        ui.set_tamanhos(lista(TAMANHOS));
        ui.set_pg_papeis(lista(pagina::PAPEIS.map(|p| p.1)));
        st.familias = v;
    }
    ui.set_familia(st.familias.iter().position(|f| *f == st.aj.font_family).map_or(-1, |i| i as i32));
    ui.set_tamanho(TAMANHOS.iter().position(|t| t.parse::<f32>().ok() == Some(st.aj.font_size)).map_or(-1, |i| i as i32));
}

/// Lê o que a pessoa mudou na tela de configurações.
pub fn mudou_ajustes(ui: &App, st: &mut Estado) {
    let velho = st.aj.clone();
    let a = &mut st.aj;
    a.word_wrap = ui.get_word_wrap();
    a.status_bar = ui.get_status_bar();
    a.font_size = ui.get_font_size();
    a.estilo = ui.get_estilo().clamp(0, 3) as u8;
    a.formatacao = ui.get_formatacao();
    a.em_janela = ui.get_em_janela();
    a.continua = ui.get_continua();
    a.recentes = ui.get_usa_recentes();
    a.orto.liga = ui.get_orto();
    a.orto.auto = ui.get_orto_auto();
    a.orto.pt = ui.get_orto_pt();
    a.orto.en = ui.get_orto_en();
    if (velho.orto.pt, velho.orto.en) != (a.orto.pt, a.orto.en) {
        st.orto.idiomas(&a.orto);
    }
    if velho.recentes && !a.recentes {
        st.recentes.clear();
        doc::grava_json("recentes.json", &st.recentes);
        crate::acoes::recentes_na_tela(ui, st);
    }
    let f = st.aj.formatacao;
    st.docs[st.atual].acerta_visao(f);
    guarda_ajustes(ui, st);
    mostra_ajustes(ui, st);
    pinta(ui, st, false);
    situacao(ui, st);
}

// ------------------------------------------------------------ menu de contexto

pub fn item(id: impl Into<SharedString>, icone: &str, texto: impl Into<SharedString>, ativo: bool) -> ItemMenu {
    ItemMenu { id: id.into(), icone: icone.into(), texto: texto.into(), ativo, ..Default::default() }
}

/// Pede as sugestões da palavra e abre o menu quando chegarem (ou em 400 ms, sem elas).
pub fn contexto(ui: &App, st: &mut Estado, x: f32, y: f32, no_cursor: bool) {
    if st.doc().loading {
        return;
    }
    let o = if no_cursor { st.doc().ed.cur } else { st.cena(ui, |e, c| e.acha(x, y, c).0).unwrap_or(0) };
    let s = st.doc().ed.selecao();
    if !no_cursor && !(s.start <= o && o <= s.end && !s.is_empty()) {
        st.ed().marca(o, o);
        mexeu(ui, st);
    }
    let d = st.doc();
    let palavra = if st.aj.orto.vale(&d.ext()) { d.ed.palavra_em(o) } else { None };
    let errada = palavra.as_ref().is_some_and(|p| st.orto.erros(&p.1).contains(&(0, p.1.len())));
    let link = d.ed.link_em(o).map(|l| l.2);
    st.n += 1;
    let n = st.n;
    let espera = palavra.is_some();
    if let Some(p) = &palavra {
        // A mesma palavra, sozinha, diz se está errada; e já pede as sugestões.
        st.orto.pede();
        st.orto.envia(Pedido::Sugere(n, p.1.clone()));
    }
    st.ctx = Some(Ctx { n, palavra, errada, sugestoes: vec![], link, pos: (x, y), aberto: false });
    if espera {
        slint::Timer::single_shot(Duration::from_millis(400), move || com(move |ui, st| abre_contexto(ui, st, n)));
    } else {
        abre_contexto(ui, st, n);
    }
}

fn abre_contexto(ui: &App, st: &mut Estado, n: u64) {
    let Some(c) = st.ctx.as_mut().filter(|c| c.n == n && !c.aberto) else { return };
    c.aberto = true;
    let ph = ui.global::<Ph>();
    let mut v = Vec::new();
    if let Some((_, p)) = c.palavra.as_ref() {
        c.errada = c.errada || st.orto.erros(p).contains(&(0, p.len()));
        if c.errada {
            for (i, s) in c.sugestoes.iter().enumerate() {
                v.push(item(format!("sugestao-{i}"), &ph.get_check(), s.as_str(), true));
            }
            if c.sugestoes.is_empty() {
                v.push(item("", &ph.get_check(), "Sem sugestões", false));
            }
            v.push(item("ignorar", &ph.get_eye_slash(), "Ignorar", true));
            v.push(item("dicionario", &ph.get_book_open(), "Adicionar ao dicionário", true));
        }
    }
    let d = &st.docs[st.atual];
    let sel = d.ed.tem_selecao();
    let com_linha = |mut i: ItemMenu, l: bool| {
        i.separar = l;
        i
    };
    if let Some(u) = &c.link {
        let pode = crate::md::link_seguro(u);
        let l = !v.is_empty();
        v.push(com_linha(item("abre-link", &ph.get_arrow_square_out(), "Abrir link", pode), l));
        v.push(item("copia-link", &ph.get_copy(), "Copiar link", true));
        v.push(item("link", &ph.get_link(), "Editar link...", true));
        v.push(item("tira-link", &ph.get_link_break(), "Remover link", true));
    }
    let l = !v.is_empty();
    v.push(com_linha(item("desfazer", &ph.get_arrow_u_up_left(), "Desfazer", d.ed.pode_desfazer()), l));
    v.push(com_linha(item("recortar", &ph.get_scissors(), "Recortar", sel), true));
    v.push(item("copiar", &ph.get_copy(), "Copiar", sel));
    v.push(item("colar", &ph.get_clipboard(), "Colar", true));
    v.push(item("excluir", &ph.get_trash(), "Excluir", sel));
    v.push(item("tudo", &ph.get_selection_all(), "Selecionar tudo", !d.ed.texto().is_empty()));
    v.push(ItemMenu { marcado: d.rtl, ..com_linha(item("rtl", &ph.get_text_align_right(), "Da direita para a esquerda", true), true) });
    let (x, y) = c.pos;
    ui.set_ctx_itens(ModelRc::new(VecModel::from(v)));
    ui.invoke_abre_contexto_editor(x, y);
}

/// Resposta da thread da ortografia.
pub fn da_ortografia(ui: &App, st: &mut Estado, r: Resposta) {
    match r {
        Resposta::Linhas(g, v) => {
            if st.orto.recebe(g, v) {
                pinta(ui, st, false);
            }
        }
        Resposta::Sugestoes(n, v) => {
            if let Some(c) = st.ctx.as_mut().filter(|c| c.n == n) {
                c.sugestoes = v;
                abre_contexto(ui, st, n);
            }
        }
        Resposta::Tem(pt, en) => {
            st.orto.tem = (pt, en);
            ui.set_tem_pt(pt);
            ui.set_tem_en(en);
        }
        Resposta::Correcao(n, p, c) => {
            let Some((_, id, r, q)) = st.corrige.take_if(|k| k.0 == n) else { return };
            let Some(novo) = c.filter(|_| p == q && st.doc().id == id) else { return };
            let e = st.ed();
            // O texto pode ter andado enquanto a resposta vinha.
            if e.texto().get(r.clone()) == Some(p.as_str()) && r.end <= e.cur {
                e.corrige(r, &novo);
                st.ultima_corrigida = Some((id, p));
                mexeu(ui, st);
            }
        }
    }
}

/// Uma separação acabou de ser digitada: manda conferir a palavra de antes.
pub fn talvez_corrige(st: &mut Estado, digitado: &str) {
    st.ultima_corrigida = None;
    let d = &st.docs[st.atual];
    if !st.aj.orto.auto || !st.aj.orto.vale(&d.ext()) || digitado.chars().last().is_none_or(|c| c.is_alphanumeric() || "'’-_@/\\".contains(c)) {
        return;
    }
    if let Some((r, p)) = d.ed.palavra_antes_do_cursor().filter(|p| !st.nao_corrige.contains(&p.1)) {
        st.n += 1;
        let (n, id) = (st.n, d.id);
        st.orto.envia(Pedido::Corrige(n, p.clone()));
        st.corrige = Some((n, id, r, p));
    }
}

pub fn pode_formatar(st: &Estado) -> bool {
    st.doc().ed.texto().len() <= MAX_FORMATADO
}
