#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Notícias no visual Maktub: leitor de RSS e Atom. Fala só com os sites ligados pela pessoa.

mod dados;
mod feed;
mod fontes;
mod lista;

use dados::{Acervo, Site, Sites};
use lista::Filtro;
use slint::{ComponentHandle, Model, ModelRc, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

slint::include_modules!();

const MAX_FEED: usize = 8 << 20;
const PRAZO: Duration = Duration::from_secs(20);
const PEDACO: usize = 60;
/// Com o app aberto, busca de novo neste intervalo.
const RENOVAR: i64 = 30 * 60;

struct Estado {
    s: Sites,
    a: Acervo,
    filtros: Vec<Option<Filtro>>,
    filtro: Filtro,
    ver: Vec<usize>,
    mostrar: usize,
    /// Notícia aberta: site, link e título (a posição muda quando chegam novas).
    aberta: Option<(String, String, String)>,
    erros: HashMap<String, String>,
    linhas: Rc<VecModel<Noticia>>,
    faltam: usize,
    novas: usize,
    falhas: usize,
    tentou: i64,
    guardar: Timer,
    aviso: Timer,
    relogio: Timer,
}

thread_local!(static E: RefCell<Option<Rc<RefCell<Estado>>>> = const { RefCell::new(None) });

fn estado() -> Rc<RefCell<Estado>> {
    E.with(|e| e.borrow().clone().expect("estado criado no começo"))
}

fn utc() -> i64 {
    if fluent::em_teste() && let Some(t) = std::env::var("NOTICIAS_AGORA").ok().and_then(|t| t.parse().ok()) {
        return t;
    }
    chrono::Utc::now().timestamp()
}

fn modelo<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

fn avisar(ui: &App, t: &str, texto: &str, erro: bool) {
    ui.set_aviso(t.into());
    ui.set_aviso_detalhe(texto.into());
    ui.set_aviso_erro(erro);
    ui.set_aviso_visivel(true);
    let w = ui.as_weak();
    estado().borrow().aviso.start(TimerMode::SingleShot, Duration::from_secs(if erro { 6 } else { 3 }), move || {
        if let Some(ui) = w.upgrade() {
            ui.set_aviso_visivel(false);
        }
    });
}

fn gravar_sites(ui: &App) {
    let r = dados::gravar(&dados::dos_sites(), &estado().borrow().s);
    if let Err(m) = r {
        avisar(ui, "Sites", &m, true);
    }
}

/// Junta várias mudanças numa gravação só.
fn gravar_logo(ui: &App) {
    let w = ui.as_weak();
    estado().borrow().guardar.start(TimerMode::SingleShot, Duration::from_millis(1500), move || {
        let r = dados::gravar(&dados::do_acervo(), &estado().borrow().a);
        if let (Err(m), Some(ui)) = (r, w.upgrade()) {
            avisar(&ui, "Notícias", &m, true);
        }
    });
}

fn vista(e: &Estado, i: usize) -> Noticia {
    let n = &e.a.noticias[i];
    Noticia {
        titulo: n.titulo.as_str().into(),
        resumo: n.resumo.as_str().into(),
        site: lista::nome_do_site(&e.s, &n.site).into(),
        quando: lista::quando_aqui(n.data, utc()).into(),
        lida: n.lida,
        salva: n.salva,
        tem_link: !n.link.is_empty(),
    }
}

fn posicao_aberta(e: &Estado) -> Option<usize> {
    let (s, l, t) = e.aberta.as_ref()?;
    e.a.noticias.iter().position(|n| n.site == *s && n.link == *l && (!l.is_empty() || n.titulo == *t))
}

/// Refaz o menu das categorias e dos sites, com as não lidas.
fn menu(ui: &App) {
    let e = estado();
    let mut e = e.borrow_mut();
    let mut v = vec![(Ph::Todas, "Todas".to_string(), Some(Filtro::Todas)), (Ph::Salvas, "Salvas".into(), Some(Filtro::Salvas)), (Ph::Nada, "Categorias".into(), None)];
    for c in fontes::CATEGORIAS {
        if e.s.lista.iter().any(|s| s.ligado && s.categoria == c) {
            v.push((Ph::Categoria, c.into(), Some(Filtro::Categoria(c.into()))));
        }
    }
    v.push((Ph::Nada, "Sites".into(), None));
    v.extend(e.s.lista.iter().filter(|s| s.ligado).map(|s| (Ph::Site, s.nome.clone(), Some(Filtro::Site(s.url.clone())))));
    let conta = |f: &Option<Filtro>| match f {
        Some(Filtro::Salvas) => e.a.noticias.iter().filter(|n| n.salva).count(),
        Some(f) => lista::nao_lidas(&e.a, &e.s, f),
        None => 0,
    };
    let linhas = v.iter().map(|(i, n, f)| {
        let c = conta(f);
        ItemMenu { icone: i.glifo(ui), nome: n.as_str().into(), conta: if c > 0 { c.to_string() } else { String::new() }.into(), titulo: f.is_none() }
    });
    ui.set_filtros(modelo(linhas.collect()));
    e.filtros = v.into_iter().map(|x| x.2).collect();
    let p = e.filtros.iter().position(|f| f.as_ref() == Some(&e.filtro));
    if p.is_none() {
        e.filtro = Filtro::Todas;
    }
    ui.set_filtro(p.unwrap_or(0) as i32);
    ui.set_onde(match &e.filtro {
        Filtro::Todas => "Todas".into(),
        Filtro::Salvas => "Salvas".into(),
        Filtro::Categoria(c) => c.as_str().into(),
        Filtro::Site(u) => lista::nome_do_site(&e.s, u).into(),
    });
}

/// Ícones do menu, vindos da tela.
enum Ph {
    Todas,
    Salvas,
    Categoria,
    Site,
    Nada,
}

impl Ph {
    fn glifo(&self, ui: &App) -> slint::SharedString {
        let g = ui.global::<Glifos>();
        match self {
            Ph::Todas => g.get_todas(),
            Ph::Salvas => g.get_salvas(),
            Ph::Categoria => g.get_categoria(),
            Ph::Site => g.get_site(),
            Ph::Nada => "".into(),
        }
    }
}

/// Refaz a lista com o filtro, a busca e "não lidas". `do_topo` volta para a primeira página.
fn listar(ui: &App, do_topo: bool) {
    let e = estado();
    let mut e = e.borrow_mut();
    if do_topo {
        e.mostrar = PEDACO;
        ui.invoke_topo();
    }
    let e = &mut *e;
    e.ver = lista::escolher(&e.a, &e.s, &e.filtro, &ui.get_busca(), ui.get_quais() == 1);
    // A que está aberta não some da lista por ter acabado de ser lida.
    let aberta = posicao_aberta(e);
    if ui.get_quais() == 1
        && !do_topo
        && let Some(p) = aberta
        && !e.ver.contains(&p)
        && lista::escolher(&e.a, &e.s, &e.filtro, &ui.get_busca(), false).contains(&p)
    {
        let onde = e.ver.partition_point(|i| *i < p);
        e.ver.insert(onde, p);
    }
    let v: Vec<Noticia> = e.ver.iter().take(e.mostrar).map(|i| vista(e, *i)).collect();
    // Troca linha por linha, para a rolagem não pular.
    if v.len() == e.linhas.row_count() {
        for (i, n) in v.into_iter().enumerate() {
            if e.linhas.row_data(i).as_ref() != Some(&n) {
                e.linhas.set_row_data(i, n);
            }
        }
    } else {
        e.linhas.set_vec(v);
    }
    ui.set_tem_mais(e.ver.len() > e.mostrar);
    ui.set_escolhida(aberta.and_then(|p| e.ver.iter().take(e.mostrar).position(|i| *i == p)).map_or(-1, |p| p as i32));
    ui.set_tem(aberta.is_some());
    if let Some(p) = aberta {
        ui.set_aberta(vista(e, p));
    }
    ui.set_primeira(!e.s.comecou && e.a.noticias.is_empty());
    ui.set_vazio(
        if !e.ver.is_empty() {
            ""
        } else if !e.s.comecou && e.a.noticias.is_empty() {
            "Alguns sites já vêm escolhidos. O app só usa a internet depois que você mandar baixar, e só fala com os sites ligados."
        } else if !ui.get_busca().trim().is_empty() {
            "Nada encontrado com essa busca."
        } else if ui.get_quais() == 1 {
            "Tudo lido por aqui."
        } else if e.filtro == Filtro::Salvas {
            "Nenhuma notícia salva. Use o marcador ou Ctrl+S."
        } else if !e.s.lista.iter().any(|s| s.ligado) {
            "Nenhum site ligado. Escolha em Sites."
        } else if ui.get_baixando() {
            "Baixando as notícias…"
        } else {
            "Nenhuma notícia por aqui ainda."
        }
        .into(),
    );
    let n = e.ver.len();
    ui.set_fim(format!("{n} {}", if n == 1 { "notícia" } else { "notícias" }).into());
    if !ui.get_baixando() {
        ui.set_estado(if e.a.quando == 0 { "Nada baixado ainda".to_string() } else { format!("Atualizado {}", lista::quando_aqui(e.a.quando, utc())) }.into());
    }
}

fn sites(ui: &App) {
    let e = estado();
    let e = e.borrow();
    let mut antes = "";
    let v = e.s.lista.iter().map(|s| {
        let grupo = if s.categoria != antes { s.categoria.as_str() } else { "" };
        antes = &s.categoria;
        SiteV {
            nome: s.nome.as_str().into(),
            detalhe: s.url.trim_start_matches("https://").into(),
            erro: e.erros.get(&s.url).map_or("", |m| m.as_str()).into(),
            ligado: s.ligado,
            grupo: grupo.into(),
        }
    });
    ui.set_sites(modelo(v.collect()));
}

/// Deixa os sites da mesma categoria juntos, na ordem das categorias.
fn ordenar(s: &mut Sites) {
    s.lista.sort_by_key(|x| fontes::CATEGORIAS.iter().position(|c| *c == x.categoria).unwrap_or(usize::MAX));
}

fn tudo(ui: &App) {
    menu(ui);
    listar(ui, false);
    sites(ui);
}

fn pegar(url: &str) -> Result<feed::Feed, String> {
    let r = rede::baixar(url, "application/rss+xml, application/atom+xml, application/xml;q=0.9, text/xml;q=0.8", MAX_FEED, PRAZO, None).map_err(|e| e.to_string())?;
    feed::ler(&r.corpo, &r.tipo)
}

/// Baixa os sites pedidos, quatro por vez.
fn baixar(ui: &App, urls: Vec<String>) {
    {
        let e = estado();
        let mut e = e.borrow_mut();
        if e.faltam > 0 || urls.is_empty() {
            return;
        }
        (e.faltam, e.novas, e.falhas, e.tentou) = (urls.len(), 0, 0, utc());
        if !e.s.comecou {
            e.s.comecou = true;
        }
    }
    gravar_sites(ui);
    let total = urls.len();
    ui.set_baixando(true);
    ui.set_problema("".into());
    ui.set_estado(format!("0 de {total} sites").into());
    listar(ui, false);
    let (urls, vez) = (Arc::new(urls), Arc::new(AtomicUsize::new(0)));
    for _ in 0..total.min(4) {
        let (w, urls, vez) = (ui.as_weak(), urls.clone(), vez.clone());
        std::thread::spawn(move || {
            while let Some(u) = urls.get(vez.fetch_add(1, Ordering::Relaxed)) {
                let r = pegar(u);
                let u = u.clone();
                let _ = w.upgrade_in_event_loop(move |ui| chegou(&ui, &u, r, total));
            }
        });
    }
}

fn chegou(ui: &App, url: &str, r: Result<feed::Feed, String>, total: usize) {
    let acabou = {
        let e = estado();
        let mut e = e.borrow_mut();
        match r {
            // O site pode ter sido tirado enquanto baixava.
            Ok(f) if e.s.lista.iter().any(|s| s.url == url) => {
                e.erros.remove(url);
                e.novas += e.a.juntar(url, f, utc());
            }
            Ok(_) => {}
            Err(m) => {
                e.falhas += 1;
                e.erros.insert(url.into(), m);
            }
        }
        e.faltam = e.faltam.saturating_sub(1);
        ui.set_estado(format!("{} de {total} sites", total - e.faltam).into());
        if e.faltam == 0 {
            ui.set_baixando(false);
            ui.set_problema(
                match e.falhas {
                    0 => String::new(),
                    n if n == total => {
                        let m = e.erros.values().next().cloned().unwrap_or_default();
                        format!("Nenhum site respondeu. {m} Mostrando o que já estava baixado.")
                    }
                    1 => "1 site não respondeu. O motivo está em Sites.".into(),
                    n => format!("{n} sites não responderam. O motivo está em Sites."),
                }
                .into(),
            );
        }
        e.faltam == 0
    };
    if acabou {
        gravar_logo(ui);
        tudo(ui);
    } else {
        menu(ui);
        listar(ui, false);
    }
}

fn atualizar(ui: &App) {
    let urls: Vec<String> = estado().borrow().s.lista.iter().filter(|s| s.ligado).map(|s| s.url.clone()).collect();
    if urls.is_empty() {
        return avisar(ui, "Nenhum site ligado", "Ligue ao menos um em Sites.", true);
    }
    baixar(ui, urls);
}

fn abrir_noticia(ui: &App, linha: usize) {
    {
        let e = estado();
        let mut e = e.borrow_mut();
        let Some(&p) = e.ver.get(linha) else { return };
        let n = &mut e.a.noticias[p];
        n.lida = true;
        let (link, chave) = (n.link.clone(), (n.site.clone(), n.link.clone(), n.titulo.clone()));
        // A cópia que veio por outro feed também conta como lida.
        for o in e.a.noticias.iter_mut().filter(|o| !link.is_empty() && o.link == link) {
            o.lida = true;
        }
        e.aberta = Some(chave);
        if linha >= e.mostrar {
            e.mostrar = linha + PEDACO;
        }
    }
    listar(ui, false);
    menu(ui);
    gravar_logo(ui);
}

/// Muda a notícia aberta (e as cópias dela em outros feeds).
fn mudar_aberta(ui: &App, f: impl Fn(&mut dados::Noticia, bool), atual: impl Fn(&dados::Noticia) -> bool) {
    {
        let e = estado();
        let mut e = e.borrow_mut();
        let Some(p) = posicao_aberta(&e) else { return };
        let (v, link) = (!atual(&e.a.noticias[p]), e.a.noticias[p].link.clone());
        f(&mut e.a.noticias[p], v);
        for o in e.a.noticias.iter_mut().filter(|o| !link.is_empty() && o.link == link) {
            f(o, v);
        }
    }
    listar(ui, false);
    menu(ui);
    gravar_logo(ui);
}

fn link_aberto() -> Option<String> {
    let e = estado();
    let e = e.borrow();
    posicao_aberta(&e).map(|p| e.a.noticias[p].link.clone()).and_then(|l| feed::link_ok(&l))
}

/// Só chega aqui endereço que passou por `link_ok` (http ou https).
fn abrir_no_navegador(l: &str) -> Result<(), String> {
    if fluent::em_teste() {
        return Err("No modo de teste nada é aberto.".into());
    }
    use windows::core::{HSTRING, PCWSTR, w};
    let r = unsafe { windows::Win32::UI::Shell::ShellExecuteW(None, w!("open"), &HSTRING::from(l), PCWSTR::null(), PCWSTR::null(), windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL) };
    if r.0 as isize > 32 { Ok(()) } else { Err("Não deu para abrir o navegador.".into()) }
}

fn juntar_site(ui: &App) {
    let digitado = ui.get_novo_url().trim().to_string();
    let url = match digitado.split_once("://") {
        None => format!("https://{digitado}"),
        Some((p, _)) if p.eq_ignore_ascii_case("https") => digitado,
        Some(_) => return ui.set_erro_site("O app só usa endereços https, por segurança.".into()),
    };
    if !rede::endereco_ok(&url) {
        return ui.set_erro_site("Este endereço não parece certo. Exemplo: https://site.com.br/feed".into());
    }
    if estado().borrow().s.lista.iter().any(|s| s.url.eq_ignore_ascii_case(&url)) {
        return ui.set_erro_site("Este site já está na lista.".into());
    }
    ui.set_erro_site("".into());
    ui.set_conferindo(true);
    let nome = ui.get_novo_nome().trim().chars().take(80).collect::<String>();
    let categoria = fontes::CATEGORIAS[(ui.get_nova_cat().max(0) as usize).min(fontes::CATEGORIAS.len() - 1)].to_string();
    let w = ui.as_weak();
    std::thread::spawn(move || {
        let r = pegar(&url);
        let _ = w.upgrade_in_event_loop(move |ui| {
            ui.set_conferindo(false);
            let f = match r {
                Ok(f) => f,
                Err(m) => return ui.set_erro_site(m.into()),
            };
            let nome = [nome, f.titulo.clone()].into_iter().find(|n| !n.is_empty()).unwrap_or_else(|| url.trim_start_matches("https://").chars().take(80).collect());
            let r = {
                let e = estado();
                let mut e = e.borrow_mut();
                let r = e.s.juntar(Site { nome: nome.clone(), url: url.clone(), categoria, ligado: true });
                if r.is_ok() {
                    ordenar(&mut e.s);
                    e.s.comecou = true;
                    e.a.juntar(&url, f, utc());
                }
                r
            };
            if let Err(m) = r {
                return ui.set_erro_site(m.into());
            }
            ui.set_novo_url("".into());
            ui.set_novo_nome("".into());
            gravar_sites(&ui);
            gravar_logo(&ui);
            tudo(&ui);
            avisar(&ui, "Site adicionado", &nome, false);
        });
    });
}

/// Diálogo do Windows para escolher arquivo. Em teste devolve o caminho da variável de ambiente.
fn arquivo(ui: &App, gravar: bool) -> Option<std::path::PathBuf> {
    if fluent::em_teste() {
        return std::env::var_os("NOTICIAS_ARQUIVO").map(Into::into);
    }
    let d = rfd::FileDialog::new().add_filter("Lista de sites (OPML)", &["opml", "xml"]).set_parent(&ui.window().window_handle());
    if gravar { d.set_file_name("sites.opml").save_file() } else { d.pick_file() }
}

fn importar(ui: &App) {
    let Some(p) = arquivo(ui, false) else { return };
    let r = std::fs::metadata(&p).map_err(|e| e.to_string()).and_then(|m| if m.len() > 4 << 20 { Err("O arquivo é grande demais para ser uma lista de sites.".into()) } else { std::fs::read(&p).map_err(|e| e.to_string()) });
    match r.and_then(|b| dados::de_opml(&String::from_utf8_lossy(&b))) {
        Ok(v) => {
            let mut n = 0;
            {
                let e = estado();
                let mut e = e.borrow_mut();
                for s in v {
                    n += usize::from(e.s.juntar(s).is_ok());
                }
                ordenar(&mut e.s);
            }
            gravar_sites(ui);
            tudo(ui);
            avisar(ui, "Lista importada", &format!("{n} sites novos. Toque em Atualizar para baixar."), false);
        }
        Err(m) => avisar(ui, "Lista não importada", &m, true),
    }
}

fn exportar(ui: &App) {
    let Some(p) = arquivo(ui, true) else { return };
    let r = std::fs::write(&p, dados::para_opml(&estado().borrow().s));
    match r {
        Ok(()) => avisar(ui, "Lista exportada", &p.file_name().unwrap_or_default().to_string_lossy(), false),
        Err(e) => avisar(ui, "Lista não exportada", &e.to_string(), true),
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let mut s = Sites::abrir(&dados::dos_sites());
    ordenar(&mut s);
    let a = Acervo::abrir(&dados::do_acervo());
    let ui = App::new()?;
    fluent::maktub!(ui);
    ui.set_letra(s.letra as f32 / 100.0);
    ui.set_categorias(modelo(fontes::CATEGORIAS.iter().map(|c| (*c).into()).collect::<Vec<slint::SharedString>>()));
    let linhas = Rc::new(VecModel::default());
    ui.set_noticias(ModelRc::from(linhas.clone() as Rc<dyn Model<Data = Noticia>>));
    E.with(|e| {
        *e.borrow_mut() = Some(Rc::new(RefCell::new(Estado {
            s,
            a,
            filtros: vec![],
            filtro: Filtro::Todas,
            ver: vec![],
            mostrar: PEDACO,
            aberta: None,
            erros: HashMap::new(),
            linhas,
            faltam: 0,
            novas: 0,
            falhas: 0,
            tentou: 0,
            guardar: Timer::default(),
            aviso: Timer::default(),
            relogio: Timer::default(),
        })))
    });

    macro_rules! liga {
        ($sinal:ident, |$ui:ident $(, $a:ident)*| $corpo:expr) => {{
            let w = ui.as_weak();
            ui.$sinal(move |$($a),*| {
                let Some($ui) = w.upgrade() else { return };
                let $ui = &$ui;
                $corpo
            });
        }};
    }
    liga!(on_escolher_filtro, |ui, i| {
        let f = estado().borrow().filtros.get(i.max(0) as usize).cloned().flatten();
        if let Some(f) = f {
            estado().borrow_mut().filtro = f;
            menu(ui);
            listar(ui, true);
        }
    });
    liga!(on_filtrar, |ui| listar(ui, true));
    liga!(on_escolher, |ui, i| abrir_noticia(ui, i.max(0) as usize));
    liga!(on_andar, |ui, d| {
        let n = estado().borrow().ver.len() as i32;
        if n > 0 {
            abrir_noticia(ui, (ui.get_escolhida() + d).clamp(0, n - 1) as usize);
        }
    });
    liga!(on_mais, |ui| {
        estado().borrow_mut().mostrar += PEDACO;
        listar(ui, false);
    });
    liga!(on_abrir, |ui| match link_aberto() {
        Some(l) => {
            if let Err(m) = abrir_no_navegador(&l) {
                avisar(ui, "Não abriu", &m, true);
            }
        }
        None => avisar(ui, "Sem endereço", "O site não mandou o endereço desta notícia.", true),
    });
    liga!(on_copiar, |ui| {
        let Some(l) = link_aberto() else { return };
        let r = if fluent::em_teste() { Ok(()) } else { arboard::Clipboard::new().and_then(|mut c| c.set_text(l)) };
        match r {
            Ok(()) => avisar(ui, "Endereço copiado", "", false),
            Err(_) => avisar(ui, "Não copiado", "Outro programa está usando a área de transferência.", true),
        }
    });
    liga!(on_salvar, |ui| mudar_aberta(ui, |n, v| n.salva = v, |n| n.salva));
    liga!(on_marcar_lida, |ui| mudar_aberta(ui, |n, v| n.lida = v, |n| n.lida));
    liga!(on_marcar_todas, |ui| {
        {
            let e = estado();
            let mut e = e.borrow_mut();
            let links: std::collections::HashSet<String> = e.ver.iter().map(|i| e.a.noticias[*i].link.clone()).filter(|l| !l.is_empty()).collect();
            for i in e.ver.clone() {
                e.a.noticias[i].lida = true;
            }
            for n in e.a.noticias.iter_mut().filter(|n| links.contains(&n.link)) {
                n.lida = true;
            }
        }
        listar(ui, true);
        menu(ui);
        gravar_logo(ui);
    });
    liga!(on_atualizar, |ui| atualizar(ui));
    liga!(on_mudar_letra, |ui, d| {
        let l = {
            let e = estado();
            let mut e = e.borrow_mut();
            e.s.letra = if d == 0 { 100 } else { (e.s.letra as i32 + d).clamp(80, 160) as u32 };
            e.s.letra
        };
        ui.set_letra(l as f32 / 100.0);
        gravar_sites(ui);
    });
    liga!(on_juntar_site, |ui| juntar_site(ui));
    liga!(on_ligar_site, |ui, i, v| {
        let nova = {
            let e = estado();
            let mut e = e.borrow_mut();
            let Some(s) = e.s.lista.get_mut(i.max(0) as usize) else { return };
            s.ligado = v;
            let u = s.url.clone();
            // Ligou um site do qual não há nada: já baixa, se a pessoa já usa a internet no app.
            (v && e.s.comecou && !e.a.noticias.iter().any(|n| n.site == u)).then_some(u)
        };
        gravar_sites(ui);
        tudo(ui);
        if let Some(u) = nova {
            baixar(ui, vec![u]);
        }
    });
    liga!(on_tirar_site, |ui, i| {
        {
            let e = estado();
            let mut e = e.borrow_mut();
            let i = i.max(0) as usize;
            if i >= e.s.lista.len() {
                return;
            }
            let s = e.s.lista.remove(i);
            e.erros.remove(&s.url);
            e.a.tirar_site(&s.url);
        }
        gravar_sites(ui);
        gravar_logo(ui);
        tudo(ui);
    });
    liga!(on_importar, |ui| importar(ui));
    liga!(on_exportar, |ui| exportar(ui));
    liga!(on_restaurar, |ui| {
        let mut n = 0;
        {
            let e = estado();
            let mut e = e.borrow_mut();
            for mut s in Sites::default().lista {
                s.ligado = false;
                n += usize::from(e.s.juntar(s).is_ok());
            }
            ordenar(&mut e.s);
        }
        gravar_sites(ui);
        tudo(ui);
        avisar(ui, if n > 0 { "Sugeridos de volta" } else { "Nada a trazer" }, &if n > 0 { format!("{n} sites, desligados. Ligue os que quiser.") } else { "Todos os sugeridos já estão na lista.".into() }, false);
    });
    tudo(&ui);

    let w = ui.as_weak();
    let renovar = move || {
        let Some(ui) = w.upgrade() else { return };
        listar(&ui, false);
        let velho = {
            let e = estado();
            let e = e.borrow();
            let t = utc();
            e.s.comecou && e.faltam == 0 && t - e.a.quando > RENOVAR && t - e.tentou > RENOVAR && e.s.lista.iter().any(|s| s.ligado)
        };
        if velho {
            atualizar(&ui);
        }
    };
    renovar();
    estado().borrow().relogio.start(TimerMode::Repeated, Duration::from_secs(60), renovar);
    let r = fluent::run(&ui, fluent::Backdrop::Mica);
    // O que mudou no último segundo ainda não tinha sido gravado.
    if estado().borrow().guardar.running() {
        let _ = dados::gravar(&dados::do_acervo(), &estado().borrow().a);
    }
    r
}
