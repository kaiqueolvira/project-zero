#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cerebro;
mod certeza;
mod comandos;
mod dados;
mod ditado;
mod frases;
mod grade;
mod itens;
mod numeros;
mod por_cima;
mod sistema;
mod texto;
mod vocabulario;

use cerebro::{Aviso, Microfone, Pedido, Sobre, Tipo};
use comandos::{Contexto, Leitura, Modo, Personalizado};
use dados::Dados;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::*;

slint::include_modules!();

struct Estado {
    barra: Barra,
    app: App,
    sobre: por_cima::PorCima,
    dados: Dados,
    cerebro: Sender<Pedido>,
    nivel: Arc<AtomicU32>,
    encaixe: voz::encaixe::Encaixe,
    mic: Microfone,
    modo: Modo,
    passos: std::rc::Rc<VecModel<PassoUi>>,
    /// Quando limpar a resposta da barra.
    limpar_em: Option<Instant>,
}

thread_local! {
    static ESTADO: RefCell<Option<Estado>> = const { RefCell::new(None) };
}

fn com<R>(f: impl FnOnce(&mut Estado) -> R) -> Option<R> {
    ESTADO.with(|e| e.try_borrow_mut().ok()?.as_mut().map(f))
}

fn hwnd(w: &slint::Window) -> Option<HWND> {
    let h = w.window_handle();
    match h.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

/// A barra não rouba o foco do programa que a pessoa está usando.
fn sem_foco(h: HWND) {
    unsafe {
        let ex = WINDOW_EX_STYLE(GetWindowLongPtrW(h, GWL_EXSTYLE) as u32) | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
        SetWindowLongPtrW(h, GWL_EXSTYLE, ex.0 as isize);
    }
}

const ALTURA_BARRA: f32 = 56.0;

impl Estado {
    fn pedir(&mut self, p: Pedido) {
        if self.cerebro.send(p).is_err() {
            self.app.set_aviso("O reconhecimento parou de responder. Feche e abra o app.".into());
        }
    }

    fn aviso(&mut self, a: Aviso) {
        match a {
            Aviso::Microfone(m) => {
                self.mic = m;
                let n = match m {
                    Microfone::Desligado => 0,
                    Microfone::Abrindo => 1,
                    Microfone::Dormindo => 2,
                    Microfone::Ouvindo => 3,
                };
                self.barra.set_mic(n);
                self.app.set_mic(n);
                self.barra.set_ouvindo("".into());
            }
            Aviso::Modo(m) => {
                self.modo = m;
                self.barra.set_modo(m as i32);
                self.app.set_modo_nome(cerebro::nome_modo(m).into());
            }
            Aviso::Ouvindo(t) => self.barra.set_ouvindo(t.into()),
            Aviso::Resposta(t, s) => {
                self.barra.set_ouvindo("".into());
                self.barra.set_resposta(s.into());
                self.barra.set_tipo(match t {
                    Tipo::Neutro => 0,
                    Tipo::Certo => 1,
                    Tipo::Atencao => 2,
                    Tipo::Erro => 3,
                });
                match t {
                    Tipo::Erro => fluent::tema::evento(fluent::tema::Evento::Erro),
                    Tipo::Certo => fluent::tema::evento(fluent::tema::Evento::Ok),
                    Tipo::Atencao => fluent::tema::evento(fluent::tema::Evento::Atencao),
                    Tipo::Neutro => {}
                }
                self.limpar_em = Some(Instant::now() + Duration::from_secs(if t == Tipo::Erro { 12 } else { 6 }));
            }
            Aviso::Sobre(s) => self.por_cima(s),
            Aviso::AbrirAjuda => self.abrir(1),
            Aviso::AbrirGuia => self.abrir(0),
            Aviso::AbrirVocabulario => self.abrir(5),
        }
    }

    fn por_cima(&mut self, s: Sobre) {
        let t = fluent::tema::atual();
        let rgb = |c: slint::Color| [c.red(), c.green(), c.blue()];
        let principal = rgb(t.accent);
        let cores = por_cima::Cores { principal, sobre: fluent::tema::texto_sobre(principal), fundo: rgb(t.surf), texto: rgb(t.ink) };
        if let Err(e) = self.sobre.mostrar(&s, sistema::tela(sistema::da_frente().as_ref()), &cores) {
            self.aviso(Aviso::Resposta(Tipo::Erro, e));
        }
    }

    fn abrir(&mut self, pagina: i32) {
        self.app.set_pagina(pagina);
        let _ = self.app.show();
        fluent::when_native(&self.app, |a| {
            fluent::style_window(a.window(), fluent::Backdrop::Mica);
            if !fluent::em_teste() {
                fluent::bring_to_front(a.window());
            }
        });
    }

    fn listar(&self) {
        let busca = self.app.get_busca();
        let mut antes = "";
        let v: Vec<Comando> = frases::buscar(&busca)
            .into_iter()
            .map(|a| {
                let cabecalho = a.grupo != antes;
                antes = a.grupo;
                Comando { grupo: a.grupo.into(), frase: a.frase.into(), faz: a.faz.into(), cabecalho }
            })
            .collect();
        self.app.set_comandos(ModelRc::new(VecModel::from(v)));
    }

    fn listar_meus(&self) {
        let v: Vec<Meu> =
            self.dados.meus.iter().map(|m| Meu { frase: m.frase.as_str().into(), resumo: dados::resumo(m).into(), ativo: m.ativo }).collect();
        self.app.set_meus(ModelRc::new(VecModel::from(v)));
    }

    fn listar_vocabulario(&self) {
        let v: Vec<slint::SharedString> = self.dados.vocabulario.iter().rev().map(Into::into).collect();
        self.app.set_palavras(ModelRc::new(VecModel::from(v)));
        self.app.set_cabem(vocabulario::dica(&self.dados.vocabulario).1 as i32);
        let t: Vec<TrocaUi> =
            self.dados.trocas.iter().rev().map(|t| TrocaUi { ouvir: t.ouvir.as_str().into(), escrever: t.escrever.as_str().into() }).collect();
        self.app.set_trocas(ModelRc::new(VecModel::from(t)));
    }

    /// Devolve o erro para mostrar embaixo do campo; vazio quando entrou.
    fn palavra_nova(&mut self, p: &str) -> String {
        match vocabulario::conferir_palavra(p, &self.dados.vocabulario) {
            Ok(p) => {
                self.dados.vocabulario.push(p);
                self.mudou();
                String::new()
            }
            Err(e) => e,
        }
    }

    fn troca_nova(&mut self, ouvir: &str, escrever: &str) -> String {
        match vocabulario::conferir_troca(ouvir, escrever, &self.dados.trocas) {
            Ok(t) => {
                self.dados.trocas.push(t);
                self.mudou();
                String::new()
            }
            Err(e) => e,
        }
    }

    /// Salva e avisa o cérebro.
    fn mudou(&mut self) {
        match self.dados.gravar() {
            Ok(()) => self.app.set_aviso("".into()),
            Err(e) => {
                self.app.set_aviso(e.into());
                fluent::tema::evento(fluent::tema::Evento::Erro);
            }
        }
        let c = self.dados.config();
        self.pedir(Pedido::Config(c));
        self.listar_meus();
        self.listar_vocabulario();
    }

    fn editar(&mut self, i: i32) {
        let m = self.dados.meus.get(i as usize);
        let passos: Vec<PassoUi> = match m {
            Some(m) => m
                .passos
                .iter()
                .map(|p| {
                    let (tipo, valor) = dados::do_passo(p);
                    PassoUi { tipo, valor: valor.into(), erro: "".into() }
                })
                .collect(),
            None => vec![PassoUi::default()],
        };
        self.app.set_ed_frase(m.map(|m| m.frase.as_str()).unwrap_or("").into());
        self.app.set_editando(if m.is_some() { i } else { -1 });
        self.app.set_ed_erro("".into());
        self.passos.set_vec(passos);
        self.app.set_editor(true);
    }

    fn salvar(&mut self) {
        let i = self.app.get_editando();
        let frase = self.app.get_ed_frase().trim().to_string();
        let outros: Vec<Personalizado> =
            self.dados.meus.iter().enumerate().filter(|(n, _)| *n as i32 != i).map(|(_, m)| m.clone()).collect();
        let mut bom = true;
        self.app.set_ed_erro(match comandos::conferir_frase(&frase, &outros) {
            Ok(()) => "".into(),
            Err(e) => {
                bom = false;
                e.into()
            }
        });
        let mut passos = Vec::new();
        for n in 0..self.passos.row_count() {
            let mut p = self.passos.row_data(n).unwrap_or_default();
            p.erro = match dados::para_passo(p.tipo, &p.valor) {
                Ok(x) => {
                    passos.push(x);
                    "".into()
                }
                Err(e) => {
                    bom = false;
                    e.into()
                }
            };
            self.passos.set_row_data(n, p);
        }
        if !bom {
            return;
        }
        match self.dados.meus.get_mut(i as usize) {
            Some(m) => {
                m.frase = frase;
                m.passos = passos;
            }
            None => self.dados.meus.push(Personalizado { frase, passos, ativo: true }),
        }
        self.app.set_editor(false);
        self.mudou();
    }

    fn ditado_livre(&mut self, v: bool) {
        self.dados.ditado_livre = v;
        self.barra.set_ditado_livre(v);
        self.mudou();
    }

    fn microfone(&mut self) {
        self.pedir(match self.mic {
            Microfone::Desligado => Pedido::Ligar,
            Microfone::Dormindo => Pedido::Acordar,
            Microfone::Ouvindo => Pedido::Dormir,
            Microfone::Abrindo => return,
        });
    }

    fn tique(&mut self) {
        let alvo = f32::from_bits(self.nivel.load(Ordering::Relaxed));
        let agora = self.barra.get_nivel();
        let novo = if fluent::em_teste() && self.mic == Microfone::Ouvindo { 0.5 } else if alvo > agora { alvo } else { (agora - 0.08).max(alvo) };
        if (novo - agora).abs() > 0.01 {
            self.barra.set_nivel(novo);
        }
        if self.limpar_em.is_some_and(|t| t <= Instant::now()) {
            self.limpar_em = None;
            self.barra.set_resposta("".into());
        }
        if let Some(h) = hwnd(self.barra.window()) {
            self.encaixe.por(h, true, (ALTURA_BARRA * self.barra.window().scale_factor()) as i32);
        }
    }
}

fn sair() {
    com(|st| {
        // Espera o microfone fechar de verdade antes de sair.
        let (tx, rx) = std::sync::mpsc::channel();
        if st.cerebro.send(Pedido::Sair(tx)).is_ok() {
            let _ = rx.recv_timeout(Duration::from_secs(3));
        }
        if let Some(h) = hwnd(st.barra.window()) {
            st.encaixe.soltar(h);
        }
    });
    let _ = slint::quit_event_loop();
}

/// O que uma frase digitada faria, sem fazer.
fn ler_frase(t: &str, meus: &[Personalizado], modo: Modo) -> (bool, String) {
    if t.trim().is_empty() {
        return (false, String::new());
    }
    match comandos::interpretar(t, &Contexto { modo, personalizados: meus, ..Default::default() }) {
        Leitura::Faz(a) => {
            let certeza = (comandos::limiar(a.risco(), 0.0) * 100.0) as i32;
            (true, format!("{} (pede {certeza}% de certeza)", cerebro::descrever(&a, meus)))
        }
        _ => (false, "Não é um comando.".into()),
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let primeira = fluent::single_instance("acesso-voz", |_| {
        com(|st| st.abrir(0));
    });
    if !primeira {
        return Ok(());
    }
    let (barra, app) = (Barra::new()?, App::new()?);
    fluent::maktub!(barra);
    fluent::maktub!(app);

    let (dados, erro) = Dados::ler();
    let nivel = Arc::new(AtomicU32::new(0));
    let cerebro = cerebro::iniciar(dados.config(), nivel.clone(), |a| {
        let _ = slint::invoke_from_event_loop(move || {
            com(|st| st.aviso(a));
        });
    });
    let passos = std::rc::Rc::new(VecModel::default());
    app.set_ed_passos(ModelRc::from(passos.clone()));
    app.set_certeza(dados.ajuste * 100.0);
    app.set_ditado_livre(dados.ditado_livre);
    barra.set_ditado_livre(dados.ditado_livre);
    app.set_ditado_falta(voz::livre::achar().err().unwrap_or_default().into());
    app.set_aviso(erro.unwrap_or_default().into());
    match cerebro::reconhecedor() {
        Some(r) => app.set_motor(r.nome.into()),
        None => {
            app.set_motor_ok(false);
            app.set_motor("Este Windows não tem o reconhecedor de voz em português. Instale a fala do idioma em Configurações, Hora e idioma, Fala.".into());
        }
    }

    barra.on_microfone(|| {
        com(Estado::microfone);
    });
    app.on_microfone(|| {
        com(Estado::microfone);
    });
    barra.on_desligar(|| {
        com(|st| st.pedir(Pedido::Desligar));
    });
    barra.on_mudou_modo(|i| {
        let m = [Modo::Padrao, Modo::Comando, Modo::Ditado][i.clamp(0, 2) as usize];
        com(|st| st.pedir(Pedido::Modo(m)));
    });
    barra.on_abrir(|p| {
        com(|st| st.abrir(p));
    });
    barra.on_fechar(sair);
    app.on_buscou(|_| {
        com(|st| st.listar());
    });
    let w = app.as_weak();
    app.on_leu_frase(move |t| {
        let Some(app) = w.upgrade() else { return };
        com(|st| {
            let (boa, s) = ler_frase(&t, &st.dados.meus, st.modo);
            app.set_frase_boa(boa);
            app.set_frase_leitura(s.into());
        });
    });
    app.on_novo(|| {
        com(|st| st.editar(-1));
    });
    app.on_editar(|i| {
        com(|st| st.editar(i));
    });
    app.on_apagar(|i| {
        com(|st| {
            if (i as usize) < st.dados.meus.len() {
                st.dados.meus.remove(i as usize);
                st.mudou();
            }
        });
    });
    app.on_ligou(|i, v| {
        com(|st| {
            if let Some(m) = st.dados.meus.get_mut(i as usize) {
                m.ativo = v;
                st.mudou();
            }
        });
    });
    let p = passos.clone();
    app.on_passo_novo(move || p.push(PassoUi::default()));
    let p = passos.clone();
    app.on_passo_tipo(move |i, t| {
        if let Some(mut x) = p.row_data(i as usize) {
            x.tipo = t;
            x.erro = "".into();
            p.set_row_data(i as usize, x);
        }
    });
    let p = passos.clone();
    app.on_passo_valor(move |i, t| {
        if let Some(mut x) = p.row_data(i as usize) {
            x.valor = t;
            p.set_row_data(i as usize, x);
        }
    });
    let p = passos.clone();
    app.on_passo_apagar(move |i| {
        if (i as usize) < p.row_count() && p.row_count() > 1 {
            p.remove(i as usize);
        }
    });
    app.on_salvar(|| {
        com(Estado::salvar);
    });
    app.on_mudou_certeza(|v| {
        com(|st| {
            st.dados.ajuste = v / 100.0;
            st.mudou();
        });
    });
    app.on_palavra_nova(|p| com(|st| st.palavra_nova(&p)).unwrap_or_default().into());
    app.on_troca_nova(|o, e| com(|st| st.troca_nova(&o, &e)).unwrap_or_default().into());
    // As listas aparecem da mais nova para a mais velha.
    app.on_palavra_apagar(|i| {
        com(|st| {
            if let Some(i) = st.dados.vocabulario.len().checked_sub(i as usize + 1) {
                st.dados.vocabulario.remove(i);
                st.mudou();
            }
        });
    });
    app.on_troca_apagar(|i| {
        com(|st| {
            if let Some(i) = st.dados.trocas.len().checked_sub(i as usize + 1) {
                st.dados.trocas.remove(i);
                st.mudou();
            }
        });
    });
    app.on_testar_trocas(|t| com(|st| vocabulario::trocar(&t, &st.dados.trocas)).unwrap_or_default().into());
    app.on_mudou_ditado(|v| {
        com(|st| st.ditado_livre(v));
    });
    app.window().on_close_requested(|| slint::CloseRequestResponse::HideWindow);
    barra.window().on_close_requested(|| {
        sair();
        slint::CloseRequestResponse::HideWindow
    });

    let guia = !dados.viu_guia || std::env::args().any(|a| a == "--guia");
    ESTADO.with(|e| {
        *e.borrow_mut() = Some(Estado {
            barra: barra.clone_strong(),
            app: app.clone_strong(),
            sobre: Default::default(),
            dados,
            cerebro,
            nivel,
            encaixe: Default::default(),
            mic: Microfone::Desligado,
            modo: Modo::Padrao,
            passos,
            limpar_em: None,
        });
    });
    barra.show()?;
    fluent::when_native(&barra, |b| {
        if let Some(h) = hwnd(b.window()) {
            sem_foco(h);
        }
    });
    fluent::style(&app, fluent::Backdrop::Mica);
    com(|st| {
        st.listar();
        st.listar_meus();
        st.listar_vocabulario();
        if guia {
            st.abrir(0);
            st.dados.viu_guia = true;
            let _ = st.dados.gravar();
        }
    });
    let relogio = slint::Timer::default();
    relogio.start(slint::TimerMode::Repeated, Duration::from_millis(100), || {
        com(Estado::tique);
    });
    // Só no modo de teste: frases faladas de mentira, pelo mesmo caminho das de verdade.
    // `--dizer "mostrar grade;cinco"`, uma por segundo.
    let ditos = std::env::args().skip_while(|a| a != "--dizer").nth(1).filter(|_| fluent::em_teste());
    let fala = slint::Timer::default();
    if let Some(d) = ditos {
        com(|st| st.pedir(Pedido::Ligar));
        let fila: RefCell<Vec<String>> = RefCell::new(d.split(';').rev().map(String::from).collect());
        fala.start(slint::TimerMode::Repeated, Duration::from_millis(900), move || {
            if let Some(t) = fila.borrow_mut().pop() {
                // `outras:a|b` faz de conta que o modelo achou outras formas da última fala.
                if let Some(t) = t.strip_prefix("outras:") {
                    let textos = t.split('|').map(String::from).collect();
                    com(|st| st.pedir(Pedido::Livre(1, voz::Dito::Outras { de: 0, textos })));
                    return;
                }
                // `ditar:texto` faz de conta que o modelo ouviu uma fala livre.
                if let Some(t) = t.strip_prefix("ditar:") {
                    let texto = Some(t.to_string());
                    com(|st| {
                        st.pedir(Pedido::Modo(Modo::Ditado));
                        st.pedir(Pedido::Livre(1, voz::Dito::Trecho { de: 0, ate: 16_000 }));
                        st.pedir(Pedido::Livre(1, voz::Dito::Texto { de: 0, ate: 16_000, texto }));
                    });
                    return;
                }
                let baixa = t.starts_with('~');
                let c = if baixa { 0.6 } else { 0.95 };
                let texto = t.trim_start_matches('~').to_string();
                let f = voz::Frase { texto, confianca: c, pior_palavra: c, cobertura: 1.0, ..Default::default() };
                com(|st| st.pedir(Pedido::Voz(1, voz::Evento::Final(f))));
            }
        });
    }
    slint::run_event_loop_until_quit()?;
    ESTADO.with(|e| e.borrow_mut().take());
    Ok(())
}
