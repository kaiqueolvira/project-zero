//! O que os menus, os atalhos e o mouse fazem: abrir, salvar, guias, formatação, página.

use crate::doc::{self, Carimbo, Doc, Fora, Salvo, Visao};
use crate::editor::Tab;
use crate::md::{self, Tipo};
use crate::orto::{Pedido, TIPOS};
use crate::pagina::{self, Pagina};
use crate::tela::*;
use crate::text::{self, Decoded};
use crate::{print, sistema, *};
use slint::platform::Key;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const MAX_RECENTES: usize = 10;
/// Acima disto o arquivo não é aberto: não caberia com folga na memória.
const MAX_ARQUIVO: u64 = 1024 * 1024 * 1024;

// ------------------------------------------------------------ recentes

pub fn recentes_na_tela(ui: &App, st: &Estado) {
    let v: Vec<SharedString> = st
        .recentes
        .iter()
        .map(|p| {
            let nome = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let dir: Vec<char> = p.parent().map(|d| d.to_string_lossy().chars().collect()).unwrap_or_default();
            let dir: String = if dir.len() > 48 { std::iter::once('…').chain(dir[dir.len() - 47..].iter().copied()).collect() } else { dir.iter().collect() };
            format!("{nome}  ({dir})").into()
        })
        .collect();
    ui.set_recents(ModelRc::new(VecModel::from(v)));
}

fn recente(ui: &App, st: &mut Estado, p: &Path) {
    if st.aj.recentes {
        text::push_recent(&mut st.recentes, p.to_path_buf(), MAX_RECENTES);
        doc::grava_json("recentes.json", &st.recentes);
        recentes_na_tela(ui, st);
    }
}

// ------------------------------------------------------------ abrir

/// Abre um arquivo numa guia (ou mostra a guia, se já estiver aberto).
pub fn abre(ui: &App, st: &mut Estado, p: PathBuf) {
    if let Some(i) = st.docs.iter().position(|d| d.path.as_deref() == Some(p.as_path())) {
        return mostra(ui, st, i);
    }
    let d = Doc::de_arquivo(p.clone());
    let id = d.id;
    // Substitui uma guia vazia "Sem título" em vez de abrir outra.
    let vazia = !st.doc().loading && st.doc().path.is_none() && st.doc().ed.texto().is_empty();
    let i = if vazia {
        st.docs[st.atual] = d;
        st.atual
    } else {
        st.docs.push(d);
        st.docs.len() - 1
    };
    mostra(ui, st, i);
    le(id, p, None, false);
}

/// Abre vários, em guias ou em outras janelas, conforme a configuração.
pub fn abre_varios(ui: &App, st: &mut Estado, v: Vec<PathBuf>) {
    for p in v {
        if p.is_dir() {
            erro(ui, st, "Não dá para abrir", format!("{} é uma pasta.", p.display()));
        } else if st.aj.em_janela && !st.docs.iter().any(|d| d.path.as_deref() == Some(p.as_path())) {
            if let Err(e) = sistema::nova_janela(&[p.as_os_str()]) {
                erro(ui, st, "Nova janela", e);
            }
        } else {
            abre(ui, st, p);
        }
    }
}

/// Lê e decodifica fora da interface. `quieto`: ao restaurar a sessão, um arquivo que sumiu só
/// sai da lista. `enc`: codificação forçada.
pub fn le(id: u64, p: PathBuf, enc: Option<&'static str>, quieto: bool) {
    std::thread::spawn(move || {
        let r = (|| {
            let c = Carimbo::de(&p)?;
            if c.tam > MAX_ARQUIVO {
                return Err(std::io::Error::other("o arquivo passa de 1 GB, grande demais para o Bloco de Notas"));
            }
            let b = std::fs::read(&p)?;
            Ok((enc.map_or_else(|| text::decode(&b), |e| text::decode_como(&b, e)), c))
        })()
        .map_err(|e| e.to_string());
        da_thread(move |ui, st| leu(ui, st, id, p, r, quieto));
    });
}

fn leu(ui: &App, st: &mut Estado, id: u64, p: PathBuf, r: Result<(Decoded, Carimbo), String>, quieto: bool) {
    // A guia pode ter sido fechada enquanto o arquivo era lido.
    let Some(i) = st.indice(id) else { return };
    match r {
        Ok((x, c)) => {
            let d = &mut st.docs[i];
            (d.loading, d.enc, d.fim, d.disco) = (false, x.encoding, x.line_ending, Some(c));
            d.ed.carrega(x.text.clone());
            d.gravado(x.text);
            d.ruim = x.ruim;
            let cur = d.cursor;
            d.ed.marca(cur, cur);
            if !quieto {
                recente(ui, st, &p);
            }
            if i == st.atual {
                mostra(ui, st, i);
                pinta(ui, st, true);
            } else {
                guias(ui, st);
            }
            if x.ruim {
                recado(ui, st, "Alguns bytes do arquivo não formam letras nesta codificação.");
            }
        }
        Err(e) => {
            let d = &mut st.docs[i];
            if d.loading && (d.ed.texto().is_empty() && d.saved.is_empty()) {
                tira(ui, st, id);
            } else {
                d.loading = false;
                mostra(ui, st, st.atual);
            }
            if !quieto {
                st.recentes.retain(|q| *q != p);
                recentes_na_tela(ui, st);
                erro(ui, st, "Não foi possível abrir", format!("{}\n{e}", p.display()));
            }
        }
    }
}

/// Lê de novo do disco, descartando o que está na guia.
fn recarrega(ui: &App, st: &mut Estado, id: u64, enc: Option<&'static str>) {
    let Some(i) = st.indice(id) else { return };
    let d = &mut st.docs[i];
    let Some(p) = d.path.clone() else { return };
    d.cursor = d.ed.cur;
    d.loading = true;
    d.fora = None;
    situacao(ui, st);
    le(id, p, enc, false);
}

// ------------------------------------------------------------ salvar

/// O que a pessoa já aceitou neste salvamento.
#[derive(Clone, Copy, Default)]
struct Aceito {
    perda: bool,
    fora: bool,
    ruim: bool,
}

pub fn salva(ui: &App, st: &mut Estado, id: u64, como: bool, depois: Option<Depois>) {
    let Some(i) = st.indice(id) else { return };
    let d = &st.docs[i];
    if d.loading {
        return;
    }
    let destino = match (&d.path, como) {
        (Some(p), false) => p.clone(),
        _ => {
            let pasta = d.path.as_ref().and_then(|p| p.parent()).map(Path::to_path_buf);
            let Some(p) = sistema::escolhe_salvar(ui.window(), &d.sugestao(), pasta.as_deref(), d.ed.formatado) else { return };
            if st.docs.iter().any(|o| o.id != id && o.path.as_deref() == Some(p.as_path())) {
                return erro(ui, st, "Não foi possível salvar", format!("{} já está aberto em outra guia.", p.display()));
            }
            p
        }
    };
    confere(ui, st, id, destino, Aceito::default(), depois);
}

/// Avisa antes de perder alguma coisa; sem nada a avisar, grava.
fn confere(ui: &App, st: &mut Estado, id: u64, p: PathBuf, ok: Aceito, depois: Option<Depois>) {
    let Some(i) = st.indice(id) else { return };
    let d = &st.docs[i];
    let nome = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let (n, quais) = if ok.perda { (0, String::new()) } else { text::perdidas(d.ed.texto(), d.enc) };
    if n > 0 {
        let t = Texto {
            titulo: "Alguns caracteres se perderiam".into(),
            texto: format!(
                "{nome} está em ANSI, que não tem {} ({}{}). Em ANSI cada um viraria um ponto de interrogação.",
                if n == 1 { "1 caractere do texto".into() } else { format!("{} caracteres do texto", fmt_int(n)) },
                quais.chars().map(String::from).collect::<Vec<_>>().join(" "),
                if n > quais.chars().count() { " …" } else { "" }
            ),
            sim: "Salvar em UTF-8",
            outra: "Salvar em ANSI assim mesmo",
            cancela: "Cancelar",
            perigo: false,
        };
        return pergunta(ui, st, t, move |ui, st, r| {
            if r == 1 {
                if let Some(i) = st.indice(id) {
                    st.docs[i].enc = text::UTF8;
                }
            }
            if r != 0 {
                confere(ui, st, id, p, Aceito { perda: true, ..ok }, depois);
            }
        });
    }
    let mesmo = d.path.as_deref() == Some(p.as_path());
    if mesmo && !ok.fora && d.disco.is_some() && Carimbo::de(&p).is_ok_and(|c| Some(c) != d.disco) {
        let t = Texto {
            titulo: "O arquivo mudou fora daqui".into(),
            texto: format!("Outro programa mudou {nome} depois que você abriu. Salvar troca essa versão pela sua."),
            sim: "Salvar a minha",
            outra: "",
            cancela: "Cancelar",
            perigo: true,
        };
        return pergunta(ui, st, t, move |ui, st, r| {
            if r == 1 {
                confere(ui, st, id, p, Aceito { fora: true, ..ok }, depois);
            }
        });
    }
    if mesmo && d.ruim && !ok.ruim {
        let t = Texto {
            titulo: "O arquivo tinha bytes estranhos".into(),
            texto: format!("Parte de {nome} não formava letras em {} e aparece como \u{FFFD}. Salvar por cima perde esses bytes. Para guardar o original, use Salvar como.", d.saved_enc),
            sim: "Salvar por cima",
            outra: "",
            cancela: "Cancelar",
            perigo: true,
        };
        return pergunta(ui, st, t, move |ui, st, r| {
            if r == 1 {
                confere(ui, st, id, p, Aceito { ruim: true, ..ok }, depois);
            }
        });
    }
    if st.salvando.contains(&id) {
        // Ainda gravando a versão anterior: espera a vez.
        slint::Timer::single_shot(Duration::from_millis(80), move || com(move |ui, st| confere(ui, st, id, p, ok, depois)));
        return;
    }
    st.salvando.insert(id);
    let d = &st.docs[i];
    let (t, enc, fim) = (d.ed.texto().to_string(), d.enc, d.fim);
    // `depois` não sai desta thread: fica guardado até a resposta.
    st.n += 1;
    let n = st.n;
    ESPERA.with_borrow_mut(|e| e.push((n, depois)));
    std::thread::spawn(move || {
        let r = sistema::grava(&p, &text::encode(&t, fim, enc)).map_err(|e| e.to_string());
        da_thread(move |ui, st| {
            st.salvando.remove(&id);
            let depois = ESPERA.with_borrow_mut(|e| e.iter().position(|x| x.0 == n).and_then(|i| e.remove(i).1));
            match r {
                Ok(c) => {
                    if let Some(i) = st.indice(id) {
                        let d = &mut st.docs[i];
                        let (enc2, fim2) = (d.enc, d.fim);
                        d.path = Some(p.clone());
                        (d.enc, d.fim) = (enc, fim);
                        d.gravado(t);
                        (d.enc, d.fim) = (enc2, fim2);
                        d.disco = Some(c);
                        let f = st.aj.formatacao;
                        st.docs[i].acerta_visao(f);
                        recente(ui, st, &p);
                        pinta(ui, st, false);
                        situacao(ui, st);
                        fluent::tema::evento(fluent::tema::Evento::Ok);
                    }
                    if let Some(f) = depois {
                        f(ui, st);
                    }
                }
                Err(e) => erro(ui, st, "Não foi possível salvar", format!("{}\n{e}", p.display())),
            }
        });
    });
}

thread_local! {
    static ESPERA: std::cell::RefCell<Vec<(u64, Option<Depois>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Salva todas as alteradas, uma depois da outra; para se a pessoa cancelar.
fn salva_tudo(ui: &App, st: &mut Estado, mut ids: Vec<u64>) {
    while let Some(id) = ids.pop() {
        if st.indice(id).is_some_and(|i| st.docs[i].modificado()) {
            return salva(ui, st, id, false, Some(Box::new(move |ui, st| salva_tudo(ui, st, ids))));
        }
    }
}

// ------------------------------------------------------------ guias

fn tira(ui: &App, st: &mut Estado, id: u64) {
    let Some(i) = st.indice(id) else { return };
    st.docs.remove(i);
    if st.docs.is_empty() {
        st.docs.push(Doc::novo(1));
    }
    if st.atual > i || st.atual >= st.docs.len() {
        st.atual = st.atual.saturating_sub(1);
    }
    let a = st.atual;
    mostra(ui, st, a);
}

/// Fecha as guias, perguntando das alteradas. `fim` só roda se nenhuma for cancelada.
fn fecha(ui: &App, st: &mut Estado, mut ids: Vec<u64>, tirar: bool, fim: Option<Depois>) {
    let Some(id) = ids.pop() else {
        if let Some(f) = fim {
            f(ui, st);
        }
        return;
    };
    let Some(i) = st.indice(id) else { return fecha(ui, st, ids, tirar, fim) };
    let segue = move |ui: &App, st: &mut Estado| {
        if tirar {
            tira(ui, st, id);
        }
        fecha(ui, st, ids, tirar, fim);
    };
    if !st.docs[i].modificado() {
        return segue(ui, st);
    }
    mostra(ui, st, i);
    let t = Texto {
        titulo: "Bloco de Notas".into(),
        texto: format!("Deseja salvar as alterações em {}?", st.docs[i].titulo()),
        sim: "Salvar",
        outra: "Não salvar",
        cancela: "Cancelar",
        perigo: false,
    };
    pergunta(ui, st, t, move |ui, st, r| match r {
        1 => salva(ui, st, id, false, Some(Box::new(segue))),
        2 => segue(ui, st),
        _ => {}
    });
}

pub fn fecha_guia(ui: &App, st: &mut Estado, i: usize) {
    let Some(d) = st.docs.get(i) else { return };
    let ultima = st.docs.len() == 1;
    let id = d.id;
    // Fechar a última guia fecha o app, como no Windows 11.
    let fim: Option<Depois> = ultima.then(|| -> Depois {
        Box::new(|_, st| {
            guarda_sessao(st, true);
            let _ = slint::quit_event_loop();
        })
    });
    fecha(ui, st, vec![id], true, fim);
}

/// Fechar a janela. `true` = pode fechar já.
pub fn pode_sair(ui: &App, st: &mut Estado) -> bool {
    guarda_ajustes(ui, st);
    // Sem conseguir guardar as guias, pergunta de cada uma em vez de fechar e perder o texto.
    if st.sessao && st.aj.continua && guarda_sessao(st, true) {
        return true;
    }
    if !st.docs.iter().any(Doc::modificado) {
        if st.sessao {
            limpa_sessao();
        }
        return true;
    }
    let ids = st.docs.iter().rev().map(|d| d.id).collect();
    fecha(
        ui,
        st,
        ids,
        false,
        Some(Box::new(|_, st| {
            if st.sessao {
                limpa_sessao();
            }
            let _ = slint::quit_event_loop();
        })),
    );
    false
}

/// "Começar em branco": o que não foi salvo já foi perguntado.
fn limpa_sessao() {
    doc::grava_json("sessao.json", &doc::Sessao::default());
}

/// Guia arrastada para fora: passa o documento para outra janela por um arquivo do app. Só sai
/// daqui depois que a outra janela pegou.
fn solta_guia(ui: &App, st: &mut Estado, i: usize) {
    if st.docs.len() < 2 || st.docs.get(i).is_none_or(|d| d.loading) {
        return;
    }
    let d = &st.docs[i];
    let id = d.id;
    // Vai inteiro, mesmo sem alterações: a outra janela não depende do disco.
    let mut s = d.para_salvar();
    s.text = d.ed.texto().to_string();
    s.saved = d.saved.clone();
    let nome = format!("guia-{}-{}.json", std::process::id(), id);
    if !doc::grava_json(&nome, &s) {
        return erro(ui, st, "Nova janela", "Não deu para passar a guia para outra janela.".into());
    }
    let p = doc::arquivo(&nome);
    if let Err(e) = sistema::nova_janela(&["--receber".as_ref(), p.as_os_str()]) {
        let _ = std::fs::remove_file(&p);
        return erro(ui, st, "Nova janela", e);
    }
    let rev = d.ed.rev;
    fn espera(p: PathBuf, id: u64, rev: u64, ate: Instant) {
        slint::Timer::single_shot(Duration::from_millis(150), move || {
            if p.exists() {
                if Instant::now() < ate {
                    return espera(p, id, rev, ate);
                }
                let _ = std::fs::remove_file(&p);
                return com(|ui, st| erro(ui, st, "Nova janela", "A outra janela não respondeu. A guia continua aqui.".into()));
            }
            com(move |ui, st| {
                // Se a pessoa continuou escrevendo aqui, a guia fica.
                if st.indice(id).is_some_and(|i| st.docs[i].ed.rev == rev) {
                    tira(ui, st, id);
                }
            });
        });
    }
    espera(p, id, rev, Instant::now() + Duration::from_secs(15));
}

/// Documento passado por outra janela.
pub fn recebe(p: &Path) -> Option<Doc> {
    let s: Salvo = serde_json::from_slice(&std::fs::read(p).ok()?).ok()?;
    // Só apaga arquivo que é mesmo de passagem de guia.
    if p.parent() == doc::arquivo("x").parent() && p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("guia-")) {
        let _ = std::fs::remove_file(p);
    }
    Some(Doc::de_salvo(s))
}

// ------------------------------------------------------------ mudança por fora

/// Confere, em segundo plano, se algum arquivo aberto mudou ou sumiu.
pub fn vigia(st: &Estado) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static INDO: AtomicBool = AtomicBool::new(false);
    let v: Vec<_> = st.docs.iter().filter(|d| !d.loading && !st.salvando.contains(&d.id)).filter_map(|d| Some((d.id, d.path.clone()?, d.disco?))).collect();
    // Um caminho de rede lento não acumula conferências.
    if v.is_empty() || INDO.swap(true, Ordering::Relaxed) {
        return;
    }
    std::thread::spawn(move || {
        let r: Vec<_> = v
            .into_iter()
            .map(|(id, p, c)| {
                let f = match Carimbo::de(&p) {
                    Ok(n) if n != c => Some(Fora::Mudou(n)),
                    Ok(_) => None,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(Fora::Sumiu),
                    Err(_) => None,
                };
                (id, c, f)
            })
            .collect();
        INDO.store(false, Ordering::Relaxed);
        da_thread(move |ui, st| {
            let mut mudou = false;
            for (id, c, f) in r {
                if let Some(i) = st.indice(id).filter(|i| !st.salvando.contains(&st.docs[*i].id)) {
                    let d = &mut st.docs[i];
                    // Salvou ou recarregou enquanto conferia: o resultado já não vale.
                    if d.disco == Some(c) && !d.loading && d.fora != f {
                        d.fora = f;
                        mudou |= i == st.atual;
                    }
                }
            }
            if mudou {
                situacao(ui, st);
            }
        });
    });
}

pub fn aviso(ui: &App, st: &mut Estado, i: i32) {
    let id = st.doc().id;
    match (st.doc().fora, i) {
        (Some(Fora::Mudou(_)), 1) => recarrega(ui, st, id, None),
        (Some(Fora::Mudou(c)), _) => {
            // Mantém o texto daqui; como difere do disco, fica como não salvo.
            let d = &mut st.docs[st.atual];
            d.disco = Some(c);
            d.fora = None;
            if !d.modificado() {
                d.saved.push('\u{0}');
                let s = std::mem::take(&mut d.saved);
                d.gravado(s);
            }
            situacao(ui, st);
        }
        (Some(Fora::Sumiu), 1) => salva(ui, st, id, false, None),
        (Some(Fora::Sumiu), _) => {
            let d = &mut st.docs[st.atual];
            d.disco = None;
            d.fora = None;
            situacao(ui, st);
        }
        _ => {}
    }
}

// ------------------------------------------------------------ página e impressão

fn abre_pagina(ui: &App, st: &Estado) {
    let p = &st.aj.pagina;
    ui.set_pg_papel(p.indice() as i32);
    ui.set_pg_orientacao(p.paisagem as i32);
    let m = p.margens.map(|m| SharedString::from(pagina::mostra_mm(m)));
    ui.set_pg_esq(m[0].clone());
    ui.set_pg_dir(m[1].clone());
    ui.set_pg_sup(m[2].clone());
    ui.set_pg_inf(m[3].clone());
    ui.set_pg_cab(p.cabecalho.clone().into());
    ui.set_pg_rod(p.rodape.clone().into());
    ui.set_pg_erro("".into());
    pagina_mudou(ui);
    ui.set_show_pagina(true);
    ui.invoke_focus_pagina();
}

fn pagina_da_tela(ui: &App) -> Result<Pagina, String> {
    let mm = |t: SharedString, n: &str| pagina::le_mm(&t).ok_or(format!("A margem {n} precisa ser um número em milímetros."));
    let p = Pagina {
        papel: pagina::PAPEIS[(ui.get_pg_papel().max(0) as usize).min(pagina::PAPEIS.len() - 1)].0,
        paisagem: ui.get_pg_orientacao() == 1,
        margens: [mm(ui.get_pg_esq(), "esquerda")?, mm(ui.get_pg_dir(), "direita")?, mm(ui.get_pg_sup(), "superior")?, mm(ui.get_pg_inf(), "inferior")?],
        cabecalho: ui.get_pg_cab().into(),
        rodape: ui.get_pg_rod().into(),
    };
    p.valida()?;
    Ok(p)
}

pub fn pagina_mudou(ui: &App) {
    let p = Pagina { papel: pagina::PAPEIS[(ui.get_pg_papel().max(0) as usize).min(pagina::PAPEIS.len() - 1)].0, paisagem: ui.get_pg_orientacao() == 1, ..Pagina::default() };
    let (w, h) = p.folha();
    ui.set_pg_w(w);
    ui.set_pg_h(h);
}

pub fn pagina_ok(ui: &App, st: &mut Estado) {
    match pagina_da_tela(ui) {
        Ok(p) => {
            st.aj.pagina = p;
            guarda_ajustes(ui, st);
            ui.set_show_pagina(false);
        }
        Err(e) => ui.set_pg_erro(e.into()),
    }
}

fn imprime(ui: &App, st: &mut Estado) {
    let d = st.doc();
    if d.loading {
        return;
    }
    let job = print::Job {
        title: d.titulo(),
        text: d.ed.texto().to_string(),
        selecao: d.ed.tem_selecao().then(|| d.ed.texto()[d.ed.selecao()].to_string()),
        font: st.aj.font_family.clone(),
        size_pt: st.aj.font_size,
        peso: if st.aj.estilo >= 2 { 700 } else { 400 },
        italico: st.aj.estilo & 1 == 1,
        pagina: st.aj.pagina.clone(),
        rtl: d.rtl,
        embutidas: leiaute::embutidas(&st.aj.font_family),
    };
    let dono = sistema::hwnd(ui.window()).map(|h| h.0 as isize);
    // Thread com pilha folgada: o diálogo carrega a interface do driver da impressora.
    let r = std::thread::Builder::new().name("impressao".into()).stack_size(8 * 1024 * 1024).spawn(move || {
        let r = print::imprime(dono, &job);
        da_thread(move |ui, st| match r {
            Ok(Some(n)) => recado(ui, st, if n == 1 { "1 página enviada".to_string() } else { format!("{n} páginas enviadas") }),
            Ok(None) => {}
            Err(e) => erro(ui, st, "Não foi possível imprimir", e),
        });
    });
    if let Err(e) = r {
        erro(ui, st, "Não foi possível imprimir", e.to_string());
    }
}

// ------------------------------------------------------------ formatação

/// Formatar um documento comum liga a visão formatada, a não ser que a pessoa tenha escolhido
/// ver a sintaxe.
fn prepara_formatacao(ui: &App, st: &mut Estado) -> bool {
    if !st.aj.formatacao {
        return false;
    }
    if !pode_formatar(st) {
        recado(ui, st, "Arquivo grande demais para a visão formatada.");
        return false;
    }
    let d = &mut st.docs[st.atual];
    if d.visao == Visao::Auto && !d.ed.formatado {
        d.visao = Visao::Formatada;
        d.acerta_visao(true);
    }
    true
}

fn visao(ui: &App, st: &mut Estado, formatada: bool) {
    if formatada && !pode_formatar(st) {
        return recado(ui, st, "Arquivo grande demais para a visão formatada.");
    }
    let d = &mut st.docs[st.atual];
    d.visao = if formatada { Visao::Formatada } else { Visao::Sintaxe };
    let f = st.aj.formatacao;
    st.docs[st.atual].acerta_visao(f);
    refaz_busca(ui, st);
    mexeu(ui, st);
}

fn abre_dialogo_link(ui: &App, st: &mut Estado) {
    if !prepara_formatacao(ui, st) {
        return;
    }
    let e = &st.doc().ed;
    let (t, u) = match e.link_em(e.cur) {
        Some((_, t, u)) => (t, u),
        None => {
            let s = e.selecionado();
            if s.contains('\n') {
                return recado(ui, st, "Escolha um texto de uma linha só para o link.");
            }
            if md::link_seguro(&s) { (s.clone(), s) } else { (s, String::new()) }
        }
    };
    ui.set_link_texto(t.into());
    ui.set_link_url(u.into());
    ui.set_link_erro("".into());
    ui.set_show_link(true);
    ui.invoke_focus_link();
}

pub fn link_ok(ui: &App, st: &mut Estado, t: &str, u: &str) {
    let mut u = u.trim().to_string();
    if !u.is_empty() && !u.contains(':') {
        u = if u.contains('@') && !u.contains('/') { format!("mailto:{u}") } else { format!("https://{u}") };
    }
    if u.is_empty() || !md::link_seguro(&u) {
        ui.set_link_erro("Digite um endereço http, https ou mailto.".into());
        return;
    }
    let t = if t.trim().is_empty() { u.clone() } else { t.to_string() };
    ui.set_show_link(false);
    st.ed().poe_link(&t, &u);
    mexeu(ui, st);
}

// ------------------------------------------------------------ comandos

pub fn faz(ui: &App, st: &mut Estado, id: &str) {
    if st.doc().loading && !matches!(id, "novo" | "nova-janela" | "abrir" | "fechar" | "sair" | "guia-seguinte" | "guia-anterior" | "barra" | "fonte" | "limpar-recentes") {
        return;
    }
    let atual = st.atual;
    let id_doc = st.doc().id;
    let n = st.docs.len();
    match id {
        "novo" => {
            let k = st.sem_titulo();
            st.docs.push(Doc::novo(k));
            ui.set_show_settings(false);
            mostra(ui, st, n);
        }
        "nova-janela" => {
            if let Err(e) = sistema::nova_janela(&[]) {
                erro(ui, st, "Nova janela", e);
            }
        }
        "abrir" => {
            let v = sistema::escolhe_abrir(ui.window());
            abre_varios(ui, st, v);
        }
        "limpar-recentes" => {
            st.recentes.clear();
            doc::grava_json("recentes.json", &st.recentes);
            recentes_na_tela(ui, st);
        }
        "salvar" => salva(ui, st, id_doc, false, None),
        "salvar-como" => salva(ui, st, id_doc, true, None),
        "salvar-tudo" => {
            let ids = st.docs.iter().rev().map(|d| d.id).collect();
            salva_tudo(ui, st, ids);
        }
        "pagina" => abre_pagina(ui, st),
        "imprimir" => imprime(ui, st),
        "fechar" => fecha_guia(ui, st, atual),
        "fechar-outras" | "fechar-direita" => {
            let g = st.guia_menu;
            let ids = st.docs.iter().enumerate().rev().filter(|(i, _)| if id == "fechar-outras" { *i != g } else { *i > g }).map(|(_, d)| d.id).collect();
            fecha(ui, st, ids, true, None);
        }
        "fechar-esta" => fecha_guia(ui, st, st.guia_menu),
        "guia-para-janela" => solta_guia(ui, st, st.guia_menu),
        "sair" => {
            if pode_sair(ui, st) {
                let _ = slint::quit_event_loop();
            }
        }
        "guia-seguinte" => mostra(ui, st, (atual + 1) % n),
        "guia-anterior" => mostra(ui, st, (atual + n - 1) % n),
        "desfazer" => {
            st.ed().desfaz();
            // Desfez a correção automática: não corrige mais essa palavra.
            if let Some((_, p)) = st.ultima_corrigida.take().filter(|c| c.0 == id_doc) {
                st.nao_corrige.insert(p);
            }
            refaz_busca(ui, st);
            mexeu(ui, st);
        }
        "refazer" => {
            st.ed().refaz();
            refaz_busca(ui, st);
            mexeu(ui, st);
        }
        "copiar" | "recortar" => {
            if !st.doc().ed.tem_selecao() {
                return;
            }
            // Na visão formatada, copia o texto como aparece; na sintaxe, o Markdown.
            let (t, _) = st.doc().ed.copia();
            let t = if st.doc().fim == text::LineEnding::Crlf || cfg!(windows) { t.replace('\n', "\r\n") } else { t };
            if let Err(e) = sistema::copia(&t) {
                return erro(ui, st, "Copiar", e);
            }
            if id == "recortar" {
                st.ed().apaga(false, false);
                refaz_busca(ui, st);
                mexeu(ui, st);
            }
        }
        "colar" => {
            if let Some(t) = sistema::colado() {
                st.ed().cola(&t);
                refaz_busca(ui, st);
                mexeu(ui, st);
            }
        }
        "excluir" => {
            st.ed().apaga(true, false);
            mexeu(ui, st);
        }
        "tudo" => {
            st.ed().tudo();
            pinta(ui, st, false);
            situacao(ui, st);
        }
        "hora" => {
            let t = chrono::Local::now().format("%H:%M %d/%m/%Y").to_string();
            st.ed().cola(&t);
            mexeu(ui, st);
        }
        "localizar" => abre_busca(ui, st, false),
        "substituir" => abre_busca(ui, st, true),
        "proxima" | "anterior" => {
            if !ui.get_show_find() {
                let s = st.doc().ed.selecionado();
                if ui.get_find_query().is_empty() && (s.is_empty() || s.contains('\n')) {
                    return abre_busca(ui, st, false);
                }
                if ui.get_find_query().is_empty() {
                    ui.set_find_query(s.into());
                }
                ui.set_show_find(true);
            }
            localiza(ui, st, id == "proxima", false);
        }
        "fechou-busca" => {
            pinta(ui, st, false);
            ui.invoke_focus_editor();
        }
        "substitui-um" => {
            if acha(ui, st) {
                let s = st.doc().ed.selecao();
                if st.achados.v.binary_search(&(s.start, s.end)).is_ok() {
                    let r = ui.get_find_replacement().to_string();
                    st.ed().substitui(vec![(s, r)]);
                }
                localiza(ui, st, true, false);
            }
        }
        "substitui-tudo" => {
            if acha(ui, st) {
                let r = ui.get_find_replacement().to_string();
                let v: Vec<_> = st.achados.v.iter().map(|m| (m.0..m.1, r.clone())).collect();
                let k = v.len();
                st.ed().substitui(v);
                acha(ui, st);
                mexeu(ui, st);
                ui.set_find_status(if k == 1 { "1 substituição".into() } else { format!("{} substituições", fmt_int(k)).into() });
            }
        }
        "ir-para" => {
            ui.set_line_count(st.doc().ed.linhas().min(i32::MAX as usize) as i32);
            ui.set_goto_value(st.doc().ed.posicao().0.to_string().into());
            ui.set_goto_error("".into());
            ui.set_show_goto(true);
            ui.invoke_focus_goto();
        }
        "fonte" => {
            ui.set_pagina_config(0);
            ui.set_show_settings(true);
        }
        "zoom-mais" => zoom(ui, st, 10),
        "zoom-menos" => zoom(ui, st, -10),
        "zoom-0" => {
            let z = 100 - st.doc().zoom;
            zoom(ui, st, z);
        }
        "barra" => {
            ui.set_status_bar(!ui.get_status_bar());
            mudou_ajustes(ui, st);
        }
        "quebra" => {
            ui.set_word_wrap(!ui.get_word_wrap());
            mudou_ajustes(ui, st);
        }
        "rtl" => {
            let d = &mut st.docs[atual];
            d.rtl = !d.rtl;
            mexeu(ui, st);
        }
        "visao" => {
            let f = st.doc().ed.formatado;
            visao(ui, st, !f);
        }
        "visao-formatada" => visao(ui, st, true),
        "visao-sintaxe" => visao(ui, st, false),
        "link" => abre_dialogo_link(ui, st),
        "abre-link" => {
            if let Some(u) = st.ctx.as_ref().and_then(|c| c.link.clone()) {
                abre_link(ui, st, &u);
            }
        }
        "copia-link" => {
            if let Some(Err(e)) = st.ctx.as_ref().and_then(|c| c.link.as_deref()).map(sistema::copia) {
                erro(ui, st, "Copiar", e);
            }
        }
        "tira-link" => {
            if let Some((_, t, _)) = st.doc().ed.link_em(st.doc().ed.cur) {
                st.ed().poe_link(&t, "");
                mexeu(ui, st);
            }
        }
        "ignorar" | "dicionario" => {
            if let Some((_, p)) = st.ctx.take().and_then(|c| c.palavra) {
                st.orto.envia(if id == "ignorar" { Pedido::Ignora(p) } else { Pedido::Adiciona(p) });
                pinta(ui, st, false);
            }
        }
        "reabrir" => {
            ui.set_show_reabrir(true);
        }
        "negrito" | "italico" | "tachado" | "codigo" => {
            if prepara_formatacao(ui, st) {
                st.ed().alterna(match id {
                    "negrito" => md::NEGRITO,
                    "italico" => md::ITALICO,
                    "tachado" => md::TACHADO,
                    _ => md::CODIGO,
                });
                mexeu(ui, st);
                ui.invoke_focus_editor();
            }
        }
        "limpar" => {
            if st.aj.formatacao {
                st.ed().limpa_formatacao();
                mexeu(ui, st);
                ui.invoke_focus_editor();
            }
        }
        _ => comando_com_numero(ui, st, id),
    }
}

fn comando_com_numero(ui: &App, st: &mut Estado, id: &str) {
    let bloco = match id {
        "lista" => Some(Tipo::Marcador),
        "numerada" => Some(Tipo::Numero),
        "tarefa" => Some(Tipo::Tarefa(false)),
        "citacao" => Some(Tipo::Citacao),
        "titulo-0" => Some(Tipo::Par),
        _ => id.strip_prefix("titulo-").and_then(|n| n.parse().ok()).map(Tipo::Titulo),
    };
    if let Some(b) = bloco {
        if prepara_formatacao(ui, st) {
            st.ed().bloco(b);
            mexeu(ui, st);
            ui.invoke_focus_editor();
        }
        return;
    }
    if let Some(o) = id.strip_prefix("tab-") {
        st.ed().tabela(match o {
            "acima" => Tab::LinhaAcima,
            "abaixo" => Tab::LinhaAbaixo,
            "antes" => Tab::ColunaAntes,
            "depois" => Tab::ColunaDepois,
            "x-linha" => Tab::ExcluiLinha,
            "x-coluna" => Tab::ExcluiColuna,
            _ => Tab::ExcluiTudo,
        });
        mexeu(ui, st);
        ui.invoke_focus_editor();
        return;
    }
    let numero = |p: &str| id.strip_prefix(p).and_then(|n| n.parse::<usize>().ok());
    if let Some(e) = numero("cod-").and_then(|i| text::CODIFICACOES.get(i)) {
        st.docs[st.atual].enc = e;
        situacao(ui, st);
        let (n, _) = text::perdidas(st.doc().ed.texto(), e);
        if n > 0 {
            recado(ui, st, format!("{} caractere(s) não existem em {e}. Ao salvar eu pergunto antes.", fmt_int(n)));
        }
    } else if let Some(f) = numero("fim-").and_then(|i| text::FINAIS.get(i)) {
        st.docs[st.atual].fim = *f;
        situacao(ui, st);
    } else if let Some(i) = numero("sugestao-") {
        if let Some(c) = st.ctx.take() {
            if let (Some((r, p)), Some(s)) = (c.palavra, c.sugestoes.get(i)) {
                if st.ed().texto().get(r.clone()) == Some(p.as_str()) {
                    st.ed().substitui(vec![(r, s.clone())]);
                    mexeu(ui, st);
                }
            }
        }
    }
}

pub fn faz_n(ui: &App, st: &mut Estado, id: &str, n: i32) {
    let i = n.max(0) as usize;
    match id {
        "guia" if i < st.docs.len() && i != st.atual => {
            ui.set_show_settings(false);
            mostra(ui, st, i);
        }
        "guia" => ui.invoke_focus_editor(),
        "fechar-guia" => fecha_guia(ui, st, i),
        "solta-guia" => solta_guia(ui, st, i),
        "menu-guia" => {
            st.guia_menu = i;
            let ph = ui.global::<Ph>();
            let k = st.docs.len();
            let v = vec![
                item("fechar-esta", &ph.get_x(), "Fechar guia", true),
                item("fechar-outras", &ph.get_x_circle(), "Fechar outras guias", k > 1),
                item("fechar-direita", &ph.get_arrow_right(), "Fechar guias à direita", i + 1 < k),
                ItemMenu { separar: true, ..item("guia-para-janela", &ph.get_app_window(), "Mover para nova janela", k > 1) },
            ];
            ui.set_ctx_itens(ModelRc::new(VecModel::from(v)));
        }
        "recente" => {
            let Some(p) = st.recentes.get(i).cloned() else { return };
            if p.exists() {
                abre_varios(ui, st, vec![p]);
            } else {
                st.recentes.remove(i);
                doc::grava_json("recentes.json", &st.recentes);
                recentes_na_tela(ui, st);
                erro(ui, st, "Não foi possível abrir", format!("{} não existe mais.", p.display()));
            }
        }
        "tabela" => {
            if !st.doc().loading && prepara_formatacao(ui, st) {
                st.ed().insere_tabela(i / 100, (i % 100).max(1));
                mexeu(ui, st);
                ui.invoke_focus_editor();
            }
        }
        "reabrir" => {
            let Some(e) = text::CODIFICACOES.get(i).copied() else { return };
            let id = st.doc().id;
            if !st.doc().modificado() {
                return recarrega(ui, st, id, Some(e));
            }
            let t = Texto {
                titulo: "Reabrir o arquivo".into(),
                texto: format!("As alterações não salvas em {} serão perdidas.", st.doc().titulo()),
                sim: "Reabrir",
                outra: "",
                cancela: "Cancelar",
                perigo: true,
            };
            pergunta(ui, st, t, move |ui, st, r| {
                if r == 1 {
                    recarrega(ui, st, id, Some(e));
                }
            });
        }
        _ => {}
    }
}

pub fn move_guia(ui: &App, st: &mut Estado, de: usize, para: usize) {
    if de >= st.docs.len() || para >= st.docs.len() {
        return;
    }
    let atual = st.doc().id;
    let d = st.docs.remove(de);
    st.docs.insert(para, d);
    st.atual = st.indice(atual).unwrap_or(0);
    situacao(ui, st);
}

pub fn vai_para_linha(ui: &App, st: &mut Estado, v: &str) {
    let Ok(n) = v.trim().replace('.', "").parse::<usize>() else {
        return ui.set_goto_error("Digite um número de linha válido.".into());
    };
    match st.doc().ed.inicio_da_linha(n) {
        Some(o) => {
            ui.set_show_goto(false);
            st.ed().marca(o, o);
            mexeu(ui, st);
        }
        None => ui.set_goto_error("O número da linha está além do número total de linhas.".into()),
    }
}

pub fn zoom(ui: &App, st: &mut Estado, d: i32) {
    let z = &mut st.docs[st.atual].zoom;
    *z = (*z + d).clamp(10, 500);
    pinta(ui, st, false);
    ui.set_zoom(st.doc().zoom);
}

pub fn escolheu_familia(ui: &App, st: &mut Estado, i: usize) {
    if let Some(f) = st.familias.get(i) {
        st.aj.font_family = f.clone();
        guarda_ajustes(ui, st);
        mostra_ajustes(ui, st);
        pinta(ui, st, false);
    }
}

pub fn tipo_orto(ui: &App, st: &mut Estado, i: usize, liga: bool) {
    if let Some((e, _)) = TIPOS.get(i) {
        st.aj.orto.fora.retain(|f| f != e);
        if !liga {
            st.aj.orto.fora.push(e.to_string());
        }
        guarda_ajustes(ui, st);
        mostra_ajustes(ui, st);
        pinta(ui, st, false);
    }
}

pub fn abre_link(ui: &App, st: &mut Estado, u: &str) {
    if let Err(e) = sistema::abre_link(u) {
        erro(ui, st, "Abrir link", e);
    }
}

// ------------------------------------------------------------ teclado e mouse

pub fn digitou(ui: &App, st: &mut Estado, t: &str) {
    if st.doc().loading {
        return;
    }
    st.ed().digita(t);
    talvez_corrige(st, t);
    refaz_busca(ui, st);
    mexeu(ui, st);
}

/// Teclas do editor. `true` = tratada aqui.
pub fn tecla(ui: &App, st: &mut Estado, t: &str, ctrl: bool, shift: bool, alt: bool) -> bool {
    let e = |k: Key| SharedString::from(k) == t;
    if st.doc().loading {
        return false;
    }
    if ctrl && !alt {
        let c = match t.to_lowercase().as_str() {
            "a" if !shift => "tudo",
            "c" if !shift => "copiar",
            "x" if !shift => "recortar",
            "v" => "colar",
            "z" if shift => "refazer",
            "z" => "desfazer",
            "y" if !shift => "refazer",
            "b" if !shift => "negrito",
            "i" if !shift => "italico",
            "k" if !shift => "link",
            " " => "limpar",
            _ => "",
        };
        if !c.is_empty() {
            if st.aj.formatacao || !matches!(c, "negrito" | "italico" | "link" | "limpar") {
                faz(ui, st, c);
            }
            return true;
        }
    }
    if e(Key::Insert) && (ctrl || shift) {
        faz(ui, st, if ctrl { "copiar" } else { "colar" });
        return true;
    }
    if e(Key::Delete) && shift && !ctrl {
        faz(ui, st, "recortar");
        return true;
    }
    if e(Key::Menu) || (e(Key::F10) && shift) {
        contexto(ui, st, ui.get_cur_x(), ui.get_cur_y() + ui.get_cur_h(), true);
        return true;
    }
    let mudou = if e(Key::Backspace) {
        st.ed().apaga(false, ctrl);
        true
    } else if e(Key::Delete) {
        st.ed().apaga(true, ctrl);
        true
    } else if t == "\n" && !ctrl {
        st.ed().enter();
        talvez_corrige(st, "\n");
        true
    } else if (e(Key::Tab) || e(Key::Backtab)) && !ctrl {
        st.ed().tab(shift || e(Key::Backtab));
        true
    } else {
        false
    };
    if mudou {
        refaz_busca(ui, st);
        mexeu(ui, st);
        return true;
    }
    if alt {
        return false;
    }
    let andou = if e(Key::LeftArrow) || e(Key::RightArrow) {
        st.ed().move_lado(e(Key::RightArrow), ctrl, shift);
        true
    } else if (e(Key::UpArrow) || e(Key::DownArrow)) && ctrl {
        let h = ui.get_cur_h();
        st.ed().rola(0.0, if e(Key::UpArrow) { h } else { -h });
        pinta(ui, st, false);
        return true;
    } else if e(Key::UpArrow) || e(Key::DownArrow) {
        let n = if e(Key::UpArrow) { -1.0 } else { 1.0 };
        st.cena(ui, |ed, c| ed.move_linhas(n, false, shift, c)).is_some()
    } else if (e(Key::PageUp) || e(Key::PageDown)) && !ctrl {
        let n = if e(Key::PageUp) { -1.0 } else { 1.0 };
        st.cena(ui, |ed, c| ed.move_linhas(n, true, shift, c)).is_some()
    } else if e(Key::Home) || e(Key::End) {
        let fim = e(Key::End);
        st.cena(ui, |ed, c| ed.move_ponta(fim, ctrl, shift, c)).is_some()
    } else {
        false
    };
    if andou {
        mexeu(ui, st);
    }
    andou
}

/// `k`: 0 apertou, 1 soltou, 2 arrastando, 3 só passando. `b`: 0 esquerdo, 1 direito.
pub fn ponteiro(ui: &App, st: &mut Estado, k: i32, b: i32, x: f32, y: f32, shift: bool, ctrl: bool) {
    if st.doc().loading {
        return;
    }
    match (k, b) {
        (0, 0) => {
            if ctrl {
                // Link só abre com Ctrl+clique (ou pelo menu).
                if let Some(u) = link_no_ponto(ui, st, x, y) {
                    return abre_link(ui, st, &u);
                }
            }
            let agora = Instant::now();
            let vezes = match st.clique {
                Some((q, cx, cy, n)) if agora - q < Duration::from_millis(450) && (cx - x).abs() < 5.0 && (cy - y).abs() < 5.0 => n % 3 + 1,
                _ => 1,
            };
            st.clique = Some((agora, x, y, vezes));
            st.mouse = (x, y);
            st.arrasta = true;
            st.cena(ui, |e, c| e.clica(x, y, shift, vezes, c));
            pinta(ui, st, false);
            situacao(ui, st);
            // Arrastando para fora da folha, ela rola sozinha.
            st.rolagem.start(slint::TimerMode::Repeated, Duration::from_millis(40), || {
                ja(|ui, st| {
                    let ((x, y), (w, h)) = (st.mouse, st.area);
                    let f = |p: f32, m: f32| if p < 0.0 { -p } else if p > m { m - p } else { 0.0 };
                    let (dx, dy) = (f(x, w), f(y, h));
                    if st.arrasta && (dx != 0.0 || dy != 0.0) {
                        st.ed().rola(dx, dy);
                        arrasta(ui, st);
                    }
                })
            });
        }
        (1, 0) => {
            st.arrasta = false;
            st.rolagem.stop();
        }
        (1, 1) => contexto(ui, st, x, y, false),
        (2, _) if st.arrasta => {
            st.mouse = (x, y);
            arrasta(ui, st);
        }
        (3, _) => {
            let mao = st.doc().ed.formatado && ctrl && link_no_ponto(ui, st, x, y).is_some();
            if ui.get_mao() != mao {
                ui.set_mao(mao);
            }
        }
        _ => {}
    }
}

fn link_no_ponto(ui: &App, st: &mut Estado, x: f32, y: f32) -> Option<String> {
    let o = st.cena(ui, |e, c| e.acha(x, y, c).0)?;
    st.doc().ed.link_em(o).map(|l| l.2)
}

fn arrasta(ui: &App, st: &mut Estado) {
    let ((x, y), (w, h)) = (st.mouse, st.area);
    let vezes = st.clique.map_or(1, |c| c.3);
    if vezes == 1 {
        st.cena(ui, |e, c| e.clica(x.clamp(0.0, w), y.clamp(0.0, h), true, 1, c));
        pinta(ui, st, false);
        situacao(ui, st);
    }
}

pub fn roda(ui: &App, st: &mut Estado, dx: f32, dy: f32, ctrl: bool) {
    if ctrl {
        return zoom(ui, st, if dy > 0.0 { 10 } else { -10 });
    }
    st.ed().rola(dx, dy);
    pinta(ui, st, false);
}

pub fn rolou(ui: &App, st: &mut Estado, x: f32, y: f32) {
    let e = st.ed();
    (e.sx, e.sy) = (-x, -y as f64);
    pinta(ui, st, false);
}
