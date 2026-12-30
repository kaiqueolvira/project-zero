#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod acoes;
mod doc;
mod editor;
mod leiaute;
mod md;
mod orto;
mod pagina;
mod print;
mod sistema;
mod tela;
mod text;

use doc::{Ajustes, Doc, Sessao};
use slint::{CloseRequestResponse, ComponentHandle, ModelRc, VecModel};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;
use tela::{Estado, com, da_thread, ja};

slint::include_modules!();

/// Caminhos vindos da linha de comando (desta ou de outra instância).
fn caminhos(args: &[String]) -> Vec<PathBuf> {
    args.iter()
        .filter(|a| !a.starts_with("--") && !a.is_empty())
        .map(|a| {
            let p = PathBuf::from(a);
            std::fs::canonicalize(&p).map(sem_prefixo).unwrap_or(p)
        })
        .collect()
}

/// `canonicalize` devolve "\\?\C:\..."; o Bloco de Notas mostra o caminho normal.
fn sem_prefixo(p: PathBuf) -> PathBuf {
    let s = p.to_string_lossy();
    match s.strip_prefix(r"\\?\") {
        Some(r) if !r.starts_with("UNC\\") => PathBuf::from(r),
        _ => p,
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let outra = args.iter().any(|a| a == "--nova-janela");
    let recebida = args.iter().position(|a| a == "--receber").filter(|i| i + 1 < args.len()).map(|i| {
        let v: Vec<String> = args.drain(i..=i + 1).collect();
        PathBuf::from(&v[1])
    });

    // Instância única: com o app já aberto, os arquivos vão para ele e esta execução termina.
    if !outra
        && !fluent::single_instance("bloco-de-notas", |args: Vec<String>| {
            com(move |ui, st| {
                acoes::abre_varios(ui, st, caminhos(&args));
                fluent::bring_to_front(ui.window());
            });
        })
    {
        return Ok(());
    }

    let ui = App::new()?;
    fluent::maktub!(ui);

    let aj = doc::le_json::<Ajustes>("configuracoes.json").acerta();
    let mut docs = Vec::new();
    let mut atual = 0;
    let mut ler = Vec::new();
    if let Some(d) = recebida.as_deref().and_then(acoes::recebe) {
        docs.push(d);
    }
    if !outra {
        let s: Sessao = doc::le_json("sessao.json");
        atual = s.current;
        for (i, s) in s.docs.into_iter().enumerate() {
            let mut d = Doc::de_salvo(s);
            // Guias de arquivos sem alterações são relidas do disco, em segundo plano.
            if let Some(p) = d.path.clone().filter(|_| !d.modificado()) {
                if !p.exists() {
                    atual -= (i < atual) as usize;
                    continue;
                }
                d.loading = true;
                ler.push((d.id, p));
            }
            docs.push(d);
        }
    }
    if docs.is_empty() {
        docs.push(Doc::novo(1));
    }
    let modelos = tela::Modelos { trechos: Rc::new(VecModel::default()), faixas: Rc::new(VecModel::default()), ondas: Rc::new(VecModel::default()), guias: Rc::new(VecModel::default()) };
    ui.set_trechos(ModelRc::from(modelos.trechos.clone()));
    ui.set_faixas(ModelRc::from(modelos.faixas.clone()));
    ui.set_ondas(ModelRc::from(modelos.ondas.clone()));
    ui.set_tabs(ModelRc::from(modelos.guias.clone()));
    let orto = orto::Orto::nova(&aj.orto, |r| da_thread(move |ui, st| tela::da_ortografia(ui, st, r)));
    ui.set_find_case(aj.busca_caixa);
    ui.set_find_word(aj.busca_inteira);
    ui.set_find_wrap(aj.busca_volta);

    let st = Rc::new(RefCell::new(Estado {
        atual: atual.min(docs.len() - 1),
        docs,
        sessao: !outra,
        ultima: vec![],
        orto,
        orto_marcado: false,
        recentes: if aj.recentes { doc::le_json("recentes.json") } else { vec![] },
        aj,
        achados: Default::default(),
        perguntas: Default::default(),
        salvando: Default::default(),
        area: (0.0, 0.0),
        mouse: (0.0, 0.0),
        clique: None,
        arrasta: false,
        rolagem: slint::Timer::default(),
        recado: slint::Timer::default(),
        ctx: None,
        n: 0,
        guia_menu: 0,
        corrige: None,
        ultima_corrigida: None,
        nao_corrige: Default::default(),
        familias: vec![],
        ui: modelos,
    }));
    tela::registra(&ui, &st);
    {
        let mut st = st.borrow_mut();
        st.recentes.truncate(10);
        tela::mostra_ajustes(&ui, &mut st);
        acoes::recentes_na_tela(&ui, &st);
        let a = st.atual;
        tela::mostra(&ui, &mut st, a);
        for (id, p) in ler {
            acoes::le(id, p, None, true);
        }
        for p in caminhos(&args) {
            // A janela aberta por "abrir em nova janela" fica com o arquivo; as outras, também.
            acoes::abre(&ui, &mut st, p);
        }
        if doc::preso("sessao.json") {
            let t = "Outro programa está usando o arquivo das guias da última vez. Elas continuam guardadas e não serão trocadas: feche o Bloco de Notas e abra de novo daqui a pouco.";
            tela::erro(&ui, &mut st, "Guias anteriores", t.into());
        }
    }

    // Tamanho da folha: chega durante o desenho, então a pintura fica para logo depois.
    ui.on_area(|w, h| {
        slint::Timer::single_shot(Duration::ZERO, move || {
            com(move |ui, st| {
                if st.area != (w, h) {
                    st.area = (w, h);
                    tela::pinta(ui, st, false);
                }
            })
        });
    });
    ui.on_tecla(|t, c, s, a| ja(|ui, st| acoes::tecla(ui, st, &t, c, s, a)));
    ui.on_digitou(|t| ja(|ui, st| acoes::digitou(ui, st, &t)));
    ui.on_ponteiro(|k, b, x, y, s, c| ja(|ui, st| acoes::ponteiro(ui, st, k, b, x, y, s, c)));
    ui.on_roda(|x, y, c| ja(|ui, st| acoes::roda(ui, st, x, y, c)));
    ui.on_rolou(|x, y| ja(|ui, st| acoes::rolou(ui, st, x, y)));
    ui.on_faz(|id| ja(|ui, st| acoes::faz(ui, st, &id)));
    ui.on_faz_n(|id, n| ja(|ui, st| acoes::faz_n(ui, st, &id, n)));
    ui.on_mover_guia(|a, b| ja(|ui, st| acoes::move_guia(ui, st, a.max(0) as usize, b.max(0) as usize)));
    ui.on_aviso_escolheu(|i| ja(|ui, st| acoes::aviso(ui, st, i)));
    ui.on_respondeu(|i| ja(|ui, st| tela::respondeu(ui, st, i)));
    ui.on_find_changed(|| ja(|ui, st| tela::localiza(ui, st, true, true)));
    ui.on_goto_line(|v| ja(|ui, st| acoes::vai_para_linha(ui, st, &v)));
    ui.on_link_ok(|t, u| ja(|ui, st| acoes::link_ok(ui, st, &t, &u)));
    ui.on_pagina_ok(|| ja(acoes::pagina_ok));
    ui.on_pagina_mudou(|| ja(|ui, _| acoes::pagina_mudou(ui)));
    ui.on_settings_changed(|| ja(tela::mudou_ajustes));
    ui.on_escolheu_familia(|i| ja(|ui, st| acoes::escolheu_familia(ui, st, i.max(0) as usize)));
    ui.on_tipo_orto(|i, v| ja(|ui, st| acoes::tipo_orto(ui, st, i.max(0) as usize, v)));

    // Arquivos arrastados do Explorer: cada um numa guia.
    fluent::when_native(&ui, |ui| {
        sistema::aceita_arquivos(ui.window(), |v| {
            com(move |ui, st| {
                for p in v.into_iter().filter(|p| p.is_file()) {
                    acoes::abre(ui, st, p);
                }
            })
        });
    });

    let s = st.clone();
    let w = ui.as_weak();
    ui.window().on_close_requested(move || {
        let (Some(ui), Ok(mut st)) = (w.upgrade(), s.try_borrow_mut()) else { return CloseRequestResponse::KeepWindowShown };
        if acoes::pode_sair(&ui, &mut st) { CloseRequestResponse::HideWindow } else { CloseRequestResponse::KeepWindowShown }
    });

    // Sessão a cada 15 s (se algo mudou), para não perder texto se o PC desligar.
    let sessao = slint::Timer::default();
    sessao.start(slint::TimerMode::Repeated, Duration::from_secs(15), || {
        ja(|_, st| {
            if st.aj.continua {
                tela::guarda_sessao(st, false);
            }
        })
    });
    let vigia = slint::Timer::default();
    vigia.start(slint::TimerMode::Repeated, Duration::from_secs(2), || ja(|_, st| acoes::vigia(st)));

    fluent::run(&ui, fluent::Backdrop::MicaAlt)
}
