#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

mod formato;
mod importa;
mod percebe;
mod sistema;
mod sqlite;

slint::include_modules!();

/// Cores das notas, na ordem do índice guardado em `Note::color` (as notas antigas mantêm o
/// índice): Amarelo, Verde, Rosa, Roxo, Azul, Cinza, Grafite e Laranja. As cinco primeiras e a
/// última são tons do Catppuccin; Cinza e Grafite são neutros da paleta.
const TONS_NOTA: [&str; 8] = ["yellow", "green", "pink", "mauve", "blue", "", "", "peach"];
const N_CORES: usize = TONS_NOTA.len();

/// Cores de uma nota na paleta de agora: (corpo, texto, contorno).
///
/// O corpo é o tom do Catppuccin na versão pastel (a versão "escura" do tom, feita pra paletas
/// escuras), em qualquer paleta: é o que parece nota autoadesiva; a versão "clara" do tom é
/// escura demais pra um corpo de nota (o amarelo vira marrom). O texto é o que der mais
/// contraste sobre o corpo (≥ 4,5:1 nas 19 paletas, ver o teste). O contorno é o tom na versão
/// da paleta atual: marca a amostra de cor nos cards, onde o pastel some sobre o claro.
fn cores_nota(c: usize, e: &fluent::tema::Estado) -> (slint::Color, slint::Color, slint::Color) {
    match c.min(N_CORES - 1) {
        // Cinza: o neutro suave da paleta.
        5 => if e.escura { (e.mute, e.bg, e.mute) } else { (e.surf2, e.ink, e.mute) },
        // Grafite: o neutro escuro da paleta.
        6 => if e.escura { (e.surf, e.ink, e.mute) } else { (e.ink, e.surf, e.ink) },
        c => {
            let tom = |escura: bool| fluent::tema::tons(escura).into_iter().find(|t| t.id == TONS_NOTA[c]).map(|t| t.cor).unwrap_or(e.accent);
            let corpo = tom(true);
            let [r, g, b] = fluent::tema::texto_sobre([corpo.red(), corpo.green(), corpo.blue()]);
            (corpo, slint::Color::from_rgb_u8(r, g, b), tom(e.escura))
        }
    }
}

fn hex(c: slint::Color) -> u32 {
    ((c.red() as u32) << 16) | ((c.green() as u32) << 8) | c.blue() as u32
}

#[derive(Serialize, Deserialize, Clone)]
struct Note {
    id: u32,
    text: String,
    color: usize,
    updated: DateTime<Local>,
    open: bool,
    #[serde(default)]
    pos: Option<(f32, f32)>,
    #[serde(default)]
    size: Option<(f32, f32)>,
    /// Arquivos em `imagens/`, na ordem em que aparecem no topo da nota.
    #[serde(default)]
    images: Vec<String>,
    /// Descrição de cada imagem, pelo nome do arquivo.
    #[serde(default)]
    alts: HashMap<String, String>,
    /// Sempre à frente das outras janelas.
    #[serde(default)]
    topo: bool,
    /// Tamanho da letra (15 quando a pessoa não mudou).
    #[serde(default)]
    fonte: Option<i32>,
}

impl Note {
    fn nova(id: u32, color: usize) -> Note {
        Note { id, text: String::new(), color, updated: Local::now(), open: false, pos: None, size: None, images: Vec::new(), alts: HashMap::new(), topo: false, fonte: None }
    }

    fn is_empty(&self) -> bool {
        self.text.trim().is_empty() && self.images.is_empty()
    }
}

#[derive(Serialize, Deserialize, Default)]
struct Saved {
    notes: Vec<Note>,
    #[serde(default)]
    list_open: Option<bool>,
}

/// Escolhas da pessoa, num arquivo separado das notas.
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Ajustes {
    confirma: bool,
    percebe: bool,
    restaura: bool,
    topo: bool,
}

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes { confirma: true, percebe: true, restaura: true, topo: false }
    }
}

struct State {
    notes: Vec<Note>,
    windows: HashMap<u32, NoteWindow>,
    query: String,
    dirty: bool,
    aj: Ajustes,
    lista_aberta: bool,
    /// Excluídas nesta sessão, para poder voltar atrás. As imagens só são apagadas na saída.
    lixo: Vec<Note>,
    /// Imagem tirada de uma nota: (nota, posição, arquivo, descrição).
    img_lixo: Vec<(u32, usize, String, Option<String>)>,
    /// Nota que espera a confirmação para ser excluída.
    pedida: u32,
    /// O que o botão do aviso da nota faz.
    acao: HashMap<u32, Acao>,
    recado: slint::Timer,
    /// O último salvamento falhou (para avisar uma vez só).
    falhou: bool,
    /// Falso quando o arquivo existe e não pôde ser lido.
    pode_gravar: bool,
}

#[derive(Clone)]
enum Acao {
    Abre { alvo: String, texto: String },
    Evento { quando: DateTime<Local>, com_hora: bool, titulo: String, texto: String },
    VoltaImagem,
}

type Shared = Rc<RefCell<State>>;

fn data_path() -> PathBuf {
    fluent::data_dir("notas-adesivas").join("notas.json")
}

fn ajustes_path() -> PathBuf {
    fluent::data_dir("notas-adesivas").join("configuracoes.json")
}

/// Lê as notas. Um arquivo que não abre é guardado ao lado antes de qualquer gravação. O `bool` diz
/// se pode gravar: sem ter lido nem copiado, gravar apagaria as notas da pessoa.
fn le_notas() -> (Saved, Option<String>, bool) {
    let p = data_path();
    let mut r = std::fs::read(&p);
    // Antivírus e cópias de segurança prendem o arquivo por um instante.
    for _ in 0..5 {
        if r.is_ok() || r.as_ref().is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
        r = std::fs::read(&p);
    }
    let b = match r {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Saved::default(), None, true),
        Err(e) => {
            let t = format!("Não deu para ler {}: {e}. Suas notas continuam lá. Nada será gravado até você fechar e abrir o app de novo.", p.display());
            return (Saved::default(), Some(t), false);
        }
    };
    match serde_json::from_slice(&b) {
        Ok(s) => (s, None, true),
        Err(_) => {
            let q = p.with_file_name(format!("notas-estragado-{}.json", Local::now().format("%Y%m%d-%H%M%S")));
            match std::fs::copy(&p, &q) {
                Ok(_) => (Saved::default(), Some(format!("O arquivo das notas está estragado. Guardei uma cópia em {} e comecei em branco.", q.display())), true),
                Err(e) => (Saved::default(), Some(format!("O arquivo das notas está estragado e não consegui guardar uma cópia ({e}). Nada será gravado por cima.")), false),
            }
        }
    }
}

fn persist(st: &mut State) -> bool {
    // Guarda posição e tamanho das janelas abertas.
    for n in st.notes.iter_mut() {
        if let Some(w) = st.windows.get(&n.id) {
            let win = w.window();
            // Minimizada, a posição é um lugar fora da tela.
            if !win.is_visible() || win.is_minimized() {
                continue;
            }
            let sf = win.scale_factor();
            let p = win.position().to_logical(sf);
            let s = win.size().to_logical(sf);
            n.pos = Some((p.x, p.y));
            n.size = Some((s.width, s.height));
        }
    }
    let saved = Saved { notes: st.notes.clone(), list_open: Some(st.lista_aberta) };
    let ok = st.pode_gravar && serde_json::to_vec_pretty(&saved).is_ok_and(|b| sistema::grava(&data_path(), &b).is_ok());
    // Sem gravar, continua pendente: tenta de novo em 2 s.
    st.dirty = !ok;
    for w in st.windows.values() {
        w.set_saved(ok);
    }
    if !ok && !st.falhou {
        slint::Timer::single_shot(Duration::ZERO, || {
            com(|ui, s| recado(ui, &mut s.borrow_mut(), "Não consegui salvar as notas no disco. Vou continuar tentando.", false));
        });
    }
    st.falhou = !ok;
    ok
}

fn images_dir() -> PathBuf {
    let d = fluent::data_dir("notas-adesivas").join("imagens");
    let _ = std::fs::create_dir_all(&d);
    d
}

/// Uma imagem que não abre continua na lista (em branco), para a ordem bater com `images`.
fn images_model(n: &Note) -> ModelRc<ImagemNota> {
    let dir = images_dir();
    let v: Vec<ImagemNota> = n
        .images
        .iter()
        .map(|f| ImagemNota {
            img: slint::Image::load_from_path(&dir.join(f)).unwrap_or_else(|_| slint::Image::from_rgba8(slint::SharedPixelBuffer::new(4, 1))),
            alt: n.alts.get(f).cloned().unwrap_or_default().into(),
        })
        .collect();
    ModelRc::new(VecModel::from(v))
}

fn rendered(text: &str, percebe: bool) -> slint::StyledText {
    slint::StyledText::from_markdown(&formato::para_exibir(text, percebe)).unwrap_or_else(|_| slint::StyledText::from_plain_text(text))
}

fn new_image_name(id: u32, ext: &str) -> String {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    format!("nota{id}-{ms}-{}.{ext}", N.fetch_add(1, Ordering::Relaxed))
}

/// Cola uma imagem da área de transferência (só quando não há texto nela).
fn paste_clipboard_image(id: u32) -> Option<String> {
    if fluent::em_teste() {
        return None;
    }
    let mut cb = arboard::Clipboard::new().ok()?;
    if cb.get_text().map(|t| !t.is_empty()).unwrap_or(false) {
        return None;
    }
    let img = cb.get_image().ok()?;
    let buf = image::RgbaImage::from_raw(img.width as u32, img.height as u32, img.bytes.into_owned())?;
    let name = new_image_name(id, "png");
    buf.save(images_dir().join(&name)).ok()?;
    Some(name)
}

fn when(t: DateTime<Local>) -> String {
    let now = Local::now();
    if t.date_naive() == now.date_naive() {
        t.format("%H:%M").to_string()
    } else if (now.date_naive() - t.date_naive()).num_days() < 7 {
        const DIAS: [&str; 7] = ["dom", "seg", "ter", "qua", "qui", "sex", "sáb"];
        use chrono::Datelike;
        format!("{} {}", DIAS[t.weekday().num_days_from_sunday() as usize], t.format("%H:%M"))
    } else {
        t.format("%d/%m/%Y").to_string()
    }
}

fn refresh_list(ui: &App, st: &State) {
    let mut notes: Vec<&Note> = st.notes.iter().filter(|n| combina(n, &st.query)).collect();
    notes.sort_by(|a, b| b.updated.cmp(&a.updated));
    let tema = fluent::tema::atual();
    let nomes = ui.global::<NoteColors>().get_names();
    let cards: Vec<NoteCard> = notes
        .iter()
        .map(|n| {
            let c = n.color.min(N_CORES - 1);
            NoteCard {
                id: n.id as i32,
                preview: preview(n).into(),
                updated: when(n.updated).into(),
                tone: cores_nota(c, &tema).0,
                edge: cores_nota(c, &tema).2,
                open: n.open,
                color_name: slint::Model::row_data(&nomes, c).unwrap_or_default(),
            }
        })
        .collect();
    ui.set_notes(ModelRc::new(VecModel::from(cards)));
    ui.set_total(st.notes.len() as i32);
    ui.set_pode_desfazer(!st.lixo.is_empty());
}

/// Texto para procurar: minúsculo e sem acento.
fn dobra(t: &str) -> String {
    t.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

/// A busca olha o texto sem as marcas e a descrição das imagens.
fn combina(n: &Note, q: &str) -> bool {
    let q = dobra(q.trim());
    q.is_empty() || dobra(&formato::sem_marcas(&n.text)).contains(&q) || n.alts.values().any(|a| dobra(a).contains(&q))
}

fn preview(n: &Note) -> String {
    let fotos = match n.images.len() {
        0 => String::new(),
        1 => "1 imagem\n".into(),
        k => format!("{k} imagens\n"),
    };
    let texto: String = formato::sem_marcas(&n.text).chars().take(400).collect();
    if n.is_empty() { "Nota vazia".into() } else { format!("{fotos}{}", texto.trim()) }
}

fn note_title(n: &Note) -> String {
    let plain = formato::sem_marcas(&n.text);
    let first = plain.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim();
    if first.is_empty() { "Nota".into() } else { first.chars().take(40).collect() }
}

/// Pinta a nota com a cor dela na paleta de agora: corpo, texto, amostras do menu e a barra de
/// título nativa (que as notas pintam sozinhas: `Backdrop::Acrylic`).
fn style_note(w: &NoteWindow, color: usize) {
    let tema = fluent::tema::atual();
    let c = color.min(N_CORES - 1);
    let (body, ink, _) = cores_nota(c, &tema);
    w.set_body(body);
    w.set_ink(ink);
    let (cores, tintas): (Vec<_>, Vec<_>) = (0..N_CORES).map(|i| cores_nota(i, &tema)).map(|(b, t, _)| (b, t)).unzip();
    w.set_swatches(ModelRc::new(VecModel::from(cores)));
    w.set_swatch_inks(ModelRc::new(VecModel::from(tintas)));
    let (b, t) = (hex(body), hex(ink));
    fluent::when_native(w, move |w| fluent::set_caption_color(w.window(), b, t));
}

/// Negrito, itálico, sublinhado, tachado e lista ligados na seleção (botões cheios).
fn update_active(w: &NoteWindow, anchor: i32, cursor: i32) {
    let text = w.get_text();
    let (a, c) = (anchor.max(0) as usize, cursor.max(0) as usize);
    let v: Vec<bool> = ["**", "*", "++", "~~"]
        .iter()
        .map(|m| formato::ativa(&text, a, c, m))
        .chain(std::iter::once(formato::lista_ativa(&text, a, c)))
        .collect();
    w.set_active(ModelRc::new(VecModel::from(v)));
}

/// Abre (ou traz para frente) a janela de uma nota.
fn open_note(ui: &App, s: &Shared, id: u32, focus: bool) {
    {
        let mut st = s.borrow_mut();
        if let Some(w) = st.windows.get(&id) {
            let _ = w.show();
            w.window().set_minimized(false);
            if focus {
                fluent::bring_to_front(w.window());
                w.invoke_focus_text();
            }
            return;
        }
        if let Some(n) = st.notes.iter_mut().find(|n| n.id == id) {
            n.open = true;
        }
    }
    let Ok(w) = NoteWindow::new() else { return };
    fluent::maktub!(w);
    {
        let st = s.borrow();
        let Some(n) = st.notes.iter().find(|n| n.id == id) else { return };
        w.set_text(n.text.clone().into());
        w.set_rendered(rendered(&n.text, st.aj.percebe));
        w.set_topo(n.topo);
        w.set_font_size(n.fonte.unwrap_or(15).clamp(9, 48));
        w.set_images(images_model(n));
        w.set_color_index(n.color.min(N_CORES - 1) as i32);
        w.set_words(formato::palavras(&n.text) as i32);
        w.set_updated(when(n.updated).into());
        w.set_note_title(note_title(n).into());
        let sf = ui.window().scale_factor();
        if let Some((x, y)) = n.pos.filter(|(x, y)| sistema::na_tela(((x + 40.0) * sf) as i32, ((y + 20.0) * sf) as i32)) {
            w.window().set_position(slint::LogicalPosition::new(x, y));
        }
        if let Some((wd, ht)) = n.size {
            w.window().set_size(slint::LogicalSize::new(wd, ht));
        }
    }

    let (sw, uw, ww) = (s.clone(), ui.as_weak(), w.as_weak());
    w.on_edited(move |t: SharedString| {
        if let (Some(ui), Some(w)) = (uw.upgrade(), ww.upgrade()) {
            set_text(&ui, &w, &sw, id, t.into());
        }
    });

    let ww = w.as_weak();
    w.on_selection(move |anchor, cursor| {
        if let Some(w) = ww.upgrade() {
            update_active(&w, anchor, cursor);
        }
    });

    // Negrito, itálico, sublinhado, tachado, lista.
    let (sw, uw, ww) = (s.clone(), ui.as_weak(), w.as_weak());
    w.on_format(move |kind, anchor, cursor| {
        let (Some(ui), Some(w)) = (uw.upgrade(), ww.upgrade()) else { return };
        let text = w.get_text();
        let (a, c) = (anchor.max(0) as usize, cursor.max(0) as usize);
        let (novo, na, nb) = if kind == "lista" {
            formato::alternar_lista(&text, a, c)
        } else if kind == "limpar" {
            formato::limpar(&text, a, c)
        } else {
            formato::alternar(&text, a, c, &kind)
        };
        w.set_text(novo.clone().into());
        // Mantém a direção da seleção original.
        if c >= a { w.invoke_select(na as i32, nb as i32) } else { w.invoke_select(nb as i32, na as i32) }
        set_text(&ui, &w, &sw, id, novo);
        update_active(&w, na as i32, nb as i32);
    });

    let (sw, uw, ww) = (s.clone(), ui.as_weak(), w.as_weak());
    w.on_enter(move |a, c| {
        let (Some(ui), Some(w)) = (uw.upgrade(), ww.upgrade()) else { return false };
        let Some((novo, p)) = formato::enter(&w.get_text(), a.max(0) as usize, c.max(0) as usize) else { return false };
        w.set_text(novo.clone().into());
        w.invoke_select(p as i32, p as i32);
        set_text(&ui, &w, &sw, id, novo);
        true
    });

    // Imagens: arquivo, colar (Ctrl+V) e remover.
    let (sw, uw, ww) = (s.clone(), ui.as_weak(), w.as_weak());
    w.on_add_image(move || {
        let Some(path) = sistema::escolhe_imagem() else { return };
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("png").to_lowercase();
        let name = new_image_name(id, &ext);
        // Só entra o que é mesmo uma imagem.
        if slint::Image::load_from_path(&path).is_err() {
            com(|ui, s| recado(ui, &mut s.borrow_mut(), "Esse arquivo não é uma imagem que eu consiga abrir.", false));
            return fluent::tema::evento(fluent::tema::Evento::Erro);
        }
        if std::fs::copy(&path, images_dir().join(&name)).is_ok() {
            if let (Some(ui), Some(w)) = (uw.upgrade(), ww.upgrade()) {
                add_image(&ui, &w, &sw, id, name);
            }
        } else {
            fluent::tema::evento(fluent::tema::Evento::Erro);
        }
    });
    let (sw, uw, ww) = (s.clone(), ui.as_weak(), w.as_weak());
    w.on_paste_image(move || {
        let Some(name) = paste_clipboard_image(id) else { return false };
        if let (Some(ui), Some(w)) = (uw.upgrade(), ww.upgrade()) {
            add_image(&ui, &w, &sw, id, name);
        }
        true
    });
    let (sw, uw, ww) = (s.clone(), ui.as_weak(), w.as_weak());
    w.on_remove_image(move |i| {
        let st = &mut *sw.borrow_mut();
        let Some(n) = st.notes.iter_mut().find(|n| n.id == id) else { return };
        let i = i.max(0) as usize;
        if i < n.images.len() {
            let f = n.images.remove(i);
            let alt = n.alts.remove(&f);
            n.updated = Local::now();
            if let Some(w) = ww.upgrade() {
                w.set_images(images_model(n));
                w.set_saved(false);
                w.set_acao_icone(w.global::<Ph>().get_image());
                w.set_acao_texto("Imagem removida".into());
                w.set_acao_botao("Desfazer".into());
                w.set_acao_copia(false);
                w.set_acao_aberta(true);
            }
            // O arquivo só é apagado na saída.
            st.img_lixo.push((id, i, f, alt));
            st.acao.insert(id, Acao::VoltaImagem);
        }
        st.dirty = true;
        if let Some(ui) = uw.upgrade() {
            refresh_list(&ui, st);
        }
    });
    let sw = s.clone();
    w.on_view_image(move |i| {
        let st = sw.borrow();
        if let Some(n) = st.notes.iter().find(|n| n.id == id) {
            ver_imagem(n, i.max(0) as usize);
        }
    });
    let sw = s.clone();
    w.on_save_image(move |i| {
        let f = sw.borrow().notes.iter().find(|n| n.id == id).and_then(|n| n.images.get(i.max(0) as usize).cloned());
        if let Some(f) = f {
            salva_imagem(&f);
        }
    });
    let (sw, uw, ww) = (s.clone(), ui.as_weak(), w.as_weak());
    w.on_set_alt(move |i, t| {
        let st = &mut *sw.borrow_mut();
        let Some(n) = st.notes.iter_mut().find(|n| n.id == id) else { return };
        let Some(f) = n.images.get(i.max(0) as usize).cloned() else { return };
        let t = t.trim();
        if t.is_empty() {
            n.alts.remove(&f);
        } else {
            n.alts.insert(f, t.to_string());
        }
        if let Some(w) = ww.upgrade() {
            w.set_images(images_model(n));
        }
        persist(st);
        if let Some(ui) = uw.upgrade() {
            refresh_list(&ui, st);
        }
    });

    // Percepções: mostra o que foi clicado; só o botão abre.
    let (sw, ww) = (s.clone(), w.as_weak());
    w.on_link(move |u| {
        let Some(w) = ww.upgrade() else { return };
        let Some((tipo, texto, linha)) = formato::achado(&w.get_text(), &u) else { return };
        let ph = w.global::<Ph>();
        let (icone, botao, acao) = match tipo {
            percebe::Tipo::Data => {
                let Some((quando, com_hora)) = percebe::quando(&texto, Local::now()) else { return };
                w.set_acao_texto(quando.format(if com_hora { "%d/%m/%Y às %H:%M" } else { "%d/%m/%Y" }).to_string().into());
                (ph.get_calendar_plus(), "Criar evento", Acao::Evento { quando, com_hora, titulo: linha, texto })
            }
            t => {
                let Some(alvo) = percebe::endereco(t, &texto) else { return };
                w.set_acao_texto(if t == percebe::Tipo::Link { alvo.clone().into() } else { texto.clone().into() });
                let (i, b) = match t {
                    percebe::Tipo::Telefone => (ph.get_phone(), "Ligar"),
                    percebe::Tipo::Email => (ph.get_envelope(), "Escrever"),
                    _ => (ph.get_link(), "Abrir"),
                };
                (i, b, Acao::Abre { alvo, texto })
            }
        };
        w.set_acao_icone(icone);
        w.set_acao_botao(botao.into());
        w.set_acao_copia(true);
        w.set_acao_aberta(true);
        sw.borrow_mut().acao.insert(id, acao);
    });
    let (sw, uw, ww) = (s.clone(), ui.as_weak(), w.as_weak());
    w.on_acao(move |copia| {
        let (Some(ui), Some(w)) = (uw.upgrade(), ww.upgrade()) else { return };
        let Some(a) = sw.borrow_mut().acao.remove(&id) else { return };
        let r = match a {
            Acao::VoltaImagem => {
                let st = &mut *sw.borrow_mut();
                let k = st.img_lixo.iter().rposition(|x| x.0 == id);
                if let (Some(k), Some(n)) = (k, st.notes.iter_mut().find(|n| n.id == id)) {
                    let (_, i, f, alt) = st.img_lixo.remove(k);
                    if let Some(a) = alt {
                        n.alts.insert(f.clone(), a);
                    }
                    n.images.insert(i.min(n.images.len()), f);
                    w.set_images(images_model(n));
                    persist(st);
                    refresh_list(&ui, st);
                }
                Ok(())
            }
            Acao::Abre { texto, .. } | Acao::Evento { texto, .. } if copia => sistema::copia(&texto),
            Acao::Abre { alvo, .. } => sistema::abre(&alvo),
            Acao::Evento { quando, com_hora, titulo, .. } => {
                let p = fluent::data_dir("notas-adesivas").join("evento.ics");
                std::fs::write(&p, percebe::evento(&titulo, quando, com_hora)).map_err(|e| e.to_string()).and_then(|_| sistema::abre(&p.to_string_lossy()))
            }
        };
        if let Err(e) = r {
            w.set_acao_icone(w.global::<Ph>().get_warning());
            w.set_acao_texto(e.into());
            w.set_acao_botao("".into());
            w.set_acao_copia(false);
            w.set_acao_aberta(true);
        }
    });

    let (sw, uw) = (s.clone(), ui.as_weak());
    w.on_new_note(move || {
        if let Some(ui) = uw.upgrade() {
            new_note(&ui, &sw);
        }
    });

    let (sw, uw, ww) = (s.clone(), ui.as_weak(), w.as_weak());
    w.on_set_color(move |c| {
        let mut st = sw.borrow_mut();
        if let Some(n) = st.notes.iter_mut().find(|n| n.id == id) {
            n.color = c.clamp(0, N_CORES as i32 - 1) as usize;
            if let Some(w) = ww.upgrade() {
                w.set_color_index(c);
                style_note(&w, n.color);
            }
        }
        st.dirty = true;
        if let Some(ui) = uw.upgrade() {
            refresh_list(&ui, &st);
        }
    });

    w.on_show_list(|| com(|ui, s| mostrar_lista(ui, s)));
    w.on_search_notes(|| {
        com(|ui, s| {
            mostrar_lista(ui, s);
            ui.invoke_focus_search();
        })
    });
    w.on_next_note(move |frente| com(move |ui, s| proxima(ui, s, Some(id), frente)));
    let sw = s.clone();
    w.on_topo_mudou(move |v| {
        let st = &mut *sw.borrow_mut();
        if let Some(n) = st.notes.iter_mut().find(|n| n.id == id) {
            n.topo = v;
        }
        persist(st);
    });
    let sw = s.clone();
    w.on_font_changed(move |v| {
        let st = &mut *sw.borrow_mut();
        if let Some(n) = st.notes.iter_mut().find(|n| n.id == id) {
            n.fonte = (v != 15).then_some(v);
        }
        st.dirty = true;
    });

    let (sw, ww) = (s.clone(), w.as_weak());
    w.on_delete_note(move || {
        let Some(w) = ww.upgrade() else { return };
        let pergunta = {
            let st = sw.borrow();
            st.aj.confirma && st.notes.iter().any(|n| n.id == id && !n.is_empty())
        };
        if pergunta {
            w.set_confirma(true);
        } else {
            com(move |ui, s| delete_note(ui, s, id));
        }
    });
    w.on_delete_ok(move |nao| {
        com(move |ui, s| {
            if nao {
                nao_pergunta(ui, s);
            }
            delete_note(ui, s, id);
        })
    });
    w.on_close_note(move || com(move |ui, s| close_note(ui, s, id)));
    w.window().on_close_requested(move || {
        com(move |ui, s| close_note(ui, s, id));
        slint::CloseRequestResponse::KeepWindowShown
    });

    let _ = w.show();
    fluent::style(&w, fluent::Backdrop::Acrylic);
    // A cor da nota acompanha o tema (paleta clara/escura, troca de paleta...).
    let (sw, ww) = (s.clone(), w.as_weak());
    fluent::tema::ligar(move |_| {
        let Some(w) = ww.upgrade() else { return false };
        let color = sw.try_borrow().ok().and_then(|st| st.notes.iter().find(|n| n.id == id).map(|n| n.color)).unwrap_or(w.get_color_index() as usize);
        style_note(&w, color);
        true
    });
    // Notas reabertas ao iniciar ficam fora da edição (mostradas já formatadas).
    if focus {
        w.invoke_focus_text();
    } else {
        w.invoke_focus_window();
    }
    let mut st = s.borrow_mut();
    st.windows.insert(id, w);
    refresh_list(ui, &st);
}

/// Fecha a janela da nota. Uma nota vazia fechada é descartada, como no Windows.
fn close_note(ui: &App, s: &Shared, id: u32) {
    let w = {
        let st = &mut *s.borrow_mut();
        persist(st);
        if let Some(n) = st.notes.iter_mut().find(|n| n.id == id) {
            n.open = false;
        }
        st.notes.retain(|n| n.id != id || !n.is_empty());
        persist(st);
        refresh_list(ui, st);
        st.windows.remove(&id)
    };
    if let Some(w) = w {
        let _ = w.hide();
    }
}

/// Ctrl+Tab: passa para a próxima nota aberta, na ordem da lista.
fn proxima(ui: &App, s: &Shared, de: Option<u32>, frente: bool) {
    let prox = {
        let st = s.borrow();
        let mut v: Vec<&Note> = st.notes.iter().filter(|n| st.windows.contains_key(&n.id)).collect();
        v.sort_by_key(|n| n.id);
        let k = v.len();
        match de.and_then(|d| v.iter().position(|n| n.id == d)) {
            _ if k == 0 => None,
            Some(i) => Some(v[(i + if frente { 1 } else { k - 1 }) % k].id),
            None => Some(v[if frente { 0 } else { k - 1 }].id),
        }
    };
    if let Some(id) = prox {
        open_note(ui, s, id, true);
    }
}

thread_local! {
    static VISOR: RefCell<Option<VerImagem>> = const { RefCell::new(None) };
}

/// Imagem grande, numa janela própria.
fn ver_imagem(n: &Note, i: usize) {
    let Some(f) = n.images.get(i).cloned() else { return };
    let Ok(img) = slint::Image::load_from_path(&images_dir().join(&f)) else {
        return com(|ui, s| recado(ui, &mut s.borrow_mut(), "O arquivo da imagem não abriu.", false));
    };
    let Ok(v) = VerImagem::new() else { return };
    fluent::maktub!(v);
    v.set_img(img);
    v.set_alt(n.alts.get(&f).cloned().unwrap_or_default().into());
    v.on_salvar(move || salva_imagem(&f));
    let fecha = || {
        slint::Timer::single_shot(Duration::ZERO, || {
            if let Some(v) = VISOR.with_borrow_mut(Option::take) {
                let _ = v.hide();
            }
        })
    };
    v.on_fechar(fecha);
    v.window().on_close_requested(move || {
        fecha();
        slint::CloseRequestResponse::KeepWindowShown
    });
    let _ = v.show();
    fluent::style(&v, fluent::Backdrop::Mica);
    v.invoke_focar();
    if let Some(antiga) = VISOR.with_borrow_mut(|g| g.replace(v)) {
        let _ = antiga.hide();
    }
}

fn salva_imagem(f: &str) {
    let ext = Path::new(f).extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or("png".into());
    let Some(p) = sistema::escolhe_salvar("Salvar imagem", &format!("imagem.{ext}"), "Imagem", &ext) else { return };
    let r = std::fs::copy(images_dir().join(f), &p);
    com(move |ui, s| {
        let t = match r {
            Ok(_) => format!("Imagem salva em {}", p.display()),
            Err(e) => format!("Não deu para salvar a imagem: {e}"),
        };
        recado(ui, &mut s.borrow_mut(), &t, false);
    });
}

fn set_text(ui: &App, w: &NoteWindow, s: &Shared, id: u32, text: String) {
    let st = &mut *s.borrow_mut();
    if let Some(n) = st.notes.iter_mut().find(|n| n.id == id) {
        n.text = text;
        n.updated = Local::now();
        w.set_updated(when(n.updated).into());
        w.set_note_title(note_title(n).into());
        w.set_rendered(rendered(&n.text, st.aj.percebe));
        w.set_words(formato::palavras(&n.text) as i32);
    }
    st.dirty = true;
    w.set_saved(false);
    refresh_list(ui, st);
}

fn add_image(ui: &App, w: &NoteWindow, s: &Shared, id: u32, name: String) {
    let mut st = s.borrow_mut();
    if let Some(n) = st.notes.iter_mut().find(|n| n.id == id) {
        n.images.push(name);
        n.updated = Local::now();
        w.set_images(images_model(n));
        w.set_updated(when(n.updated).into());
    }
    st.dirty = true;
    w.set_saved(false);
    refresh_list(ui, &st);
}

fn new_note(ui: &App, s: &Shared) {
    let id = {
        let mut st = s.borrow_mut();
        let id = st.notes.iter().map(|n| n.id).max().unwrap_or(0) + 1;
        // A nota nova herda a cor da última usada, como no Windows.
        let color = st.notes.iter().max_by_key(|n| n.updated).map(|n| n.color).unwrap_or(0);
        let topo = st.aj.topo;
        st.notes.push(Note { open: true, topo, ..Note::nova(id, color) });
        refresh_list(ui, &st);
        id
    };
    open_note(ui, s, id, true);
    fluent::tema::evento(fluent::tema::Evento::Ok);
}

/// Exclui de verdade (a confirmação já passou). Dá para desfazer enquanto o app estiver aberto.
fn delete_note(ui: &App, s: &Shared, id: u32) {
    let (w, vazia) = {
        let st = &mut *s.borrow_mut();
        persist(st);
        let Some(i) = st.notes.iter().position(|n| n.id == id) else { return };
        let n = st.notes.remove(i);
        let vazia = n.is_empty();
        if !vazia {
            st.lixo.push(n);
        }
        persist(st);
        refresh_list(ui, st);
        if !vazia {
            recado(ui, st, "Nota excluída", true);
        }
        (st.windows.remove(&id), vazia)
    };
    // A lista aparece antes de a janela sumir: é nela que dá para desfazer.
    if !vazia && !ui.window().is_visible() {
        mostrar_lista(ui, s);
    }
    if let Some(w) = w {
        let _ = w.hide();
    }
    fluent::tema::evento(fluent::tema::Evento::Ok);
}

fn desfaz_exclusao(ui: &App, s: &Shared) {
    let volta = {
        let st = &mut *s.borrow_mut();
        let Some(mut n) = st.lixo.pop() else { return };
        // O número pode ter sido usado por uma nota nova.
        if st.notes.iter().any(|x| x.id == n.id) {
            n.id = st.notes.iter().map(|n| n.id).max().unwrap_or(0) + 1;
        }
        let volta = n.open.then_some(n.id);
        st.notes.push(n);
        persist(st);
        refresh_list(ui, st);
        ui.set_recado_visivel(false);
        volta
    };
    if let Some(id) = volta {
        open_note(ui, s, id, false);
    }
}

fn nao_pergunta(ui: &App, s: &Shared) {
    ui.set_aj_confirma(false);
    guarda_ajustes(ui, s);
}

fn guarda_ajustes(ui: &App, s: &Shared) {
    let st = &mut *s.borrow_mut();
    let antes = st.aj.percebe;
    st.aj = Ajustes { confirma: ui.get_aj_confirma(), percebe: ui.get_aj_percebe(), restaura: ui.get_aj_restaura(), topo: ui.get_aj_topo() };
    let ok = serde_json::to_vec_pretty(&st.aj).is_ok_and(|b| sistema::grava(&ajustes_path(), &b).is_ok());
    if !ok {
        recado(ui, st, "Não consegui salvar as configurações.", false);
    }
    if antes != st.aj.percebe {
        for n in &st.notes {
            if let Some(w) = st.windows.get(&n.id) {
                w.set_rendered(rendered(&n.text, st.aj.percebe));
            }
        }
    }
}

/// Aviso no pé da lista por alguns segundos.
fn recado(ui: &App, st: &mut State, t: &str, desfaz: bool) {
    ui.set_recado(t.into());
    ui.set_recado_desfaz(desfaz);
    ui.set_recado_visivel(true);
    let w = ui.as_weak();
    st.recado.start(slint::TimerMode::SingleShot, Duration::from_secs(12), move || {
        if let Some(ui) = w.upgrade() {
            ui.set_recado_visivel(false);
        }
    });
}

fn aviso(ui: &App, titulo: &str, texto: String) {
    ui.set_aviso_titulo(titulo.into());
    ui.set_aviso_texto(texto.into());
    ui.set_aviso_aberto(true);
}

/// Copia o arquivo escolhido e lê a cópia fora da interface.
fn importar() {
    let Some(p) = sistema::escolhe_importar() else { return };
    std::thread::spawn(move || {
        let r = importa::abre(&p);
        let _ = slint::invoke_from_event_loop(move || com(move |ui, s| chegaram(ui, s, r)));
    });
}

fn chegaram(ui: &App, s: &Shared, r: Result<importa::Vindas, String>) {
    let mut v = match r {
        Ok(v) => v,
        Err(e) => return aviso(ui, "Não deu para importar", e),
    };
    if v.notas.is_empty() {
        return aviso(ui, "Nada para importar", format!("O arquivo não tem notas com conteúdo. {}", v.avisos.join(" ")));
    }
    let st = &mut *s.borrow_mut();
    let k = v.notas.len();
    let base = st.notes.iter().chain(&st.lixo).map(|n| n.id).max().unwrap_or(0);
    let dir = images_dir();
    for (i, mut n) in v.notas.into_iter().enumerate() {
        n.id = base + 1 + i as u32;
        n.open = false;
        // As imagens ganham nomes novos: nunca caem em cima das que já existem.
        for f in std::mem::take(&mut n.images) {
            let alt = n.alts.remove(&f);
            let ext = Path::new(&f).extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or("png".into());
            let nome = new_image_name(n.id, &ext);
            match v.imagens.get(&f).map(|b| std::fs::write(dir.join(&nome), b)) {
                Some(Ok(())) => {
                    if let Some(a) = alt {
                        n.alts.insert(nome.clone(), a);
                    }
                    n.images.push(nome);
                }
                _ => v.avisos.push("Uma imagem não pôde ser gravada.".into()),
            }
        }
        st.notes.push(n);
    }
    persist(st);
    ui.set_pagina(0);
    refresh_list(ui, st);
    let t = if k == 1 { "1 nota importada".to_string() } else { format!("{k} notas importadas") };
    if v.avisos.is_empty() { recado(ui, st, &t, false) } else { aviso(ui, &t, v.avisos.join(" ")) }
}

fn exportar(s: &Shared) {
    let nome = format!("notas-{}.json", Local::now().format("%Y-%m-%d"));
    let Some(p) = sistema::escolhe_salvar("Exportar notas", &nome, "Cópia das notas", "json") else { return };
    let notas = s.borrow().notes.clone();
    std::thread::spawn(move || {
        let r = importa::exporta(&notas, &images_dir()).and_then(|(b, faltou)| sistema::grava(&p, &b).map(|_| faltou).map_err(|e| e.to_string()));
        let _ = slint::invoke_from_event_loop(move || {
            com(move |ui, s| match r {
                Ok(0) => recado(ui, &mut s.borrow_mut(), &format!("Cópia salva em {}", p.display()), false),
                Ok(n) => aviso(ui, "Cópia salva", format!("{n} imagem(ns) não foi(ram) achada(s) e ficou(aram) de fora.")),
                Err(e) => aviso(ui, "Não deu para exportar", e),
            })
        });
    });
}

thread_local! {
    static LISTA: RefCell<Option<(slint::Weak<App>, Shared)>> = const { RefCell::new(None) };
}

/// Roda logo depois do evento atual, com a lista e o estado livres.
fn com(f: impl FnOnce(&App, &Shared) + 'static) {
    slint::Timer::single_shot(Duration::ZERO, move || {
        let x = LISTA.with_borrow(|l| l.as_ref().and_then(|(w, s)| Some((w.upgrade()?, s.clone()))));
        if let Some((ui, s)) = x {
            f(&ui, &s);
        }
    });
}

/// Mostra a lista de notas e a traz para a frente.
fn mostrar_lista(ui: &App, s: &Shared) {
    let _ = ui.show();
    ui.window().set_minimized(false);
    if let Ok(mut st) = s.try_borrow_mut() {
        st.lista_aberta = true;
        st.dirty = true;
    }
    fluent::when_native(ui, |ui| {
        fluent::style_window(ui.window(), fluent::Backdrop::Mica);
        fluent::bring_to_front(ui.window());
    });
    ui.invoke_focus_teclas();
}

fn main() -> Result<(), slint::PlatformError> {
    // Instância única: abrir de novo traz a lista para a frente, em vez de abrir outra
    // cópia (que duplicaria as janelas de nota e disputaria o notas.json).
    if !fluent::single_instance("notas-adesivas", |_args| com(|ui, s| mostrar_lista(ui, s))) {
        return Ok(());
    }
    let ui = App::new()?;
    fluent::maktub!(ui);

    let (saved, problema, pode_gravar) = le_notas();
    let aj: Ajustes = std::fs::read(ajustes_path()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    ui.set_aj_confirma(aj.confirma);
    ui.set_aj_percebe(aj.percebe);
    ui.set_aj_restaura(aj.restaura);
    ui.set_aj_topo(aj.topo);
    ui.set_aj_inicio(sistema::com_o_windows());
    let mut notes = saved.notes;
    if !aj.restaura {
        notes.iter_mut().for_each(|n| n.open = false);
    }
    let reopen: Vec<u32> = notes.iter().filter(|n| n.open).map(|n| n.id).collect();
    // A lista volta como estava; aberta com o Windows, só as notas (se houver alguma).
    let inicio = std::env::args().any(|a| a == "--inicio");
    let lista = reopen.is_empty() || (saved.list_open != Some(false) && !inicio) || problema.is_some();
    let s: Shared = Rc::new(RefCell::new(State {
        notes,
        windows: HashMap::new(),
        query: String::new(),
        dirty: false,
        aj,
        lista_aberta: lista,
        lixo: Vec::new(),
        img_lixo: Vec::new(),
        pedida: 0,
        acao: HashMap::new(),
        recado: slint::Timer::default(),
        falhou: false,
        pode_gravar,
    }));
    LISTA.set(Some((ui.as_weak(), s.clone())));
    // Os tons dos cards acompanham o tema.
    let (sw, uw) = (s.clone(), ui.as_weak());
    fluent::tema::ligar(move |_| {
        let Some(ui) = uw.upgrade() else { return false };
        if let Ok(st) = sw.try_borrow() {
            refresh_list(&ui, &st);
        }
        true
    });

    ui.on_new_note(|| com(new_note));
    ui.on_open_note(|id| com(move |ui, s| open_note(ui, s, id as u32, true)));
    ui.on_close_note(|id| com(move |ui, s| close_note(ui, s, id as u32)));
    ui.on_next_note(|frente| com(move |ui, s| proxima(ui, s, None, frente)));
    ui.on_undo_delete(|| com(desfaz_exclusao));
    ui.on_ajuste_mudou(|| com(guarda_ajustes));
    ui.on_importar(importar);
    ui.on_exportar(|| com(|_, s| exportar(s)));
    ui.on_delete_note(|id| {
        com(move |ui, s| {
            let id = id as u32;
            let pergunta = {
                let mut st = s.borrow_mut();
                st.pedida = id;
                st.aj.confirma && st.notes.iter().any(|n| n.id == id && !n.is_empty())
            };
            if pergunta { ui.set_confirma(true) } else { delete_note(ui, s, id) }
        })
    });
    ui.on_delete_ok(|nao| {
        com(move |ui, s| {
            if nao {
                nao_pergunta(ui, s);
            }
            let id = s.borrow().pedida;
            delete_note(ui, s, id);
        })
    });
    ui.on_inicio_mudou(|v| {
        com(move |ui, s| {
            if let Err(e) = sistema::liga_com_o_windows(v) {
                ui.set_aj_inicio(!v);
                recado(ui, &mut s.borrow_mut(), &e, false);
            }
        })
    });
    // Sai com as notas ainda marcadas como abertas: voltam na próxima vez.
    ui.on_close_all(|| {
        com(|_, s| {
            persist(&mut s.borrow_mut());
            let _ = slint::quit_event_loop();
        })
    });
    let (sw, uw) = (s.clone(), ui.as_weak());
    ui.on_search(move |q| {
        let mut st = sw.borrow_mut();
        st.query = q.into();
        if let Some(ui) = uw.upgrade() {
            refresh_list(&ui, &st);
        }
    });

    // Salvamento automático (texto digitado) a cada 2 s.
    let sw = s.clone();
    let autosave = slint::Timer::default();
    autosave.start(slint::TimerMode::Repeated, Duration::from_secs(2), move || {
        if let Ok(mut st) = sw.try_borrow_mut() {
            if st.dirty {
                persist(&mut st);
            }
        }
    });

    let sw = s.clone();
    ui.window().on_close_requested(move || {
        if let Ok(mut st) = sw.try_borrow_mut() {
            st.lista_aberta = false;
            persist(&mut st);
        }
        slint::CloseRequestResponse::HideWindow
    });

    if lista {
        ui.show()?;
        fluent::style(&ui, fluent::Backdrop::Mica);
        ui.invoke_focus_teclas();
    }
    for id in reopen {
        open_note(&ui, &s, id, false);
    }
    if let Some(t) = problema {
        aviso(&ui, "Problema nas notas guardadas", t);
    }
    // O app só fecha quando todas as janelas (lista e notas) estão fechadas.
    slint::run_event_loop()?;
    let st = &mut *s.borrow_mut();
    // Só com as notas gravadas é que as imagens excluídas podem sumir.
    if persist(st) {
        let dir = images_dir();
        for f in st.lixo.iter().flat_map(|n| &n.images).chain(st.img_lixo.iter().map(|x| &x.2)) {
            let _ = std::fs::remove_file(dir.join(f));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Toda cor de nota fica legível (texto ≥ 4,5:1 sobre ela) nas 19 paletas.
    #[test]
    fn cores_das_notas_legiveis_nas_19_paletas() {
        for p in fluent::paletas::PALETAS {
            let escolha = fluent::tema::Escolha { p: p.id.into(), ..Default::default() };
            let sis = fluent::tema::Sistema {
                escuro: p.escura,
                cor: None,
                economia: false,
                sem_movimento: false,
                sem_transparencia: false,
                alto_contraste: false,
            };
            let e = fluent::tema::calcular(&escolha, &sis);
            for c in 0..N_CORES {
                let (corpo, texto, _) = cores_nota(c, &e);
                let k = fluent::tema::contraste([corpo.red(), corpo.green(), corpo.blue()], [texto.red(), texto.green(), texto.blue()]);
                assert!(k >= 4.5, "{} cor {c}: {k:.2}", p.id);
            }
        }
    }

    /// O notas.json das versões anteriores continua abrindo.
    #[test]
    fn arquivo_antigo_abre() {
        let j = r#"{"notes":[{"id":3,"text":"oi","color":2,"updated":"2025-01-02T10:00:00-03:00","open":true}],"list_open":null}"#;
        let s: Saved = serde_json::from_str(j).unwrap();
        let n = &s.notes[0];
        assert!(n.open && !n.topo && n.alts.is_empty() && n.fonte.is_none() && s.list_open.is_none());
    }

    #[test]
    fn busca_sem_acento_e_na_descricao() {
        let mut n = Note::nova(1, 0);
        n.text = "Comprar **pão** e maçã".into();
        n.images.push("x.png".into());
        n.alts.insert("x.png".into(), "Cardápio".into());
        assert!(combina(&n, "pao e MACA") && combina(&n, "cardapio") && combina(&n, " ") && !combina(&n, "leite"));
    }
}
