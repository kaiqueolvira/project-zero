#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Narrador no visual Maktub: lê em voz alta o que está na tela, com as vozes do Windows.

mod avisos;
mod braille;
mod cerebro;
mod comandos;
mod config;
mod demo;
mod dev;
mod fala;
mod gancho;
mod inicio;
mod linha;
mod moldura;
mod motor;
mod mundo;
mod sistema;
mod teclas;
mod uia;
mod voz;

use cerebro::{Pagina, Saida};
use comandos::{Cmd, GRUPOS, VARREDURA, VARREDURA_SETAS, layout, rotulos};
use config::Config;
use motor::{Msg, enviar};
use slint::{ComponentHandle, Model, ModelRc, SharedString, Timer, VecModel};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicIsize, Ordering::SeqCst};
use std::time::Duration;
use voz::VozInstalada;

slint::include_modules!();

/// Sem fala, gancho, moldura ou ação em outros programas.
pub fn travado() -> bool {
    fluent::em_teste() || cfg!(test)
}

struct Nucleo {
    ui: slint::Weak<App>,
    cfg: Config,
    ligado: bool,
    vozes: Vec<VozInstalada>,
    historico: Rc<VecModel<SharedString>>,
    aviso: Timer,
}

thread_local! {
    static N: RefCell<Option<Nucleo>> = const { RefCell::new(None) };
}

/// Programa que estava na frente antes de a janela do Narrador aparecer.
static ANTERIOR: AtomicIsize = AtomicIsize::new(0);

fn com(f: impl FnOnce(&mut Nucleo)) {
    N.with_borrow_mut(|n| {
        if let Some(n) = n {
            f(n);
        }
    });
}

impl Nucleo {
    fn aplicar(&mut self) {
        gancho::opcoes(&self.cfg);
        enviar(Msg::Config(Box::new(self.cfg.clone())));
        self.mostrar();
        self.gravar();
    }

    fn gravar(&mut self) {
        if let Err(e) = self.cfg.gravar() {
            self.avisar("Opções não gravadas", &e, true);
        }
    }

    fn mostrar(&self) {
        let Some(ui) = self.ui.upgrade() else { return };
        let c = &self.cfg;
        ui.set_ligado(self.ligado);
        ui.set_voz(self.vozes.iter().position(|v| v.id == c.voz).unwrap_or(0) as i32);
        ui.set_velocidade(c.velocidade as f32);
        ui.set_tom(c.tom as f32);
        ui.set_volume(c.volume as f32);
        ui.set_nivel(c.nivel - 1);
        ui.set_maiusculas(c.maiusculas);
        ui.set_pontuacao(c.pontuacao);
        ui.set_contexto(c.contexto);
        ui.set_contexto_ordem(!c.contexto_antes as i32);
        ui.set_eco_letras(c.eco_letras);
        ui.set_eco_palavras(c.eco_palavras);
        ui.set_eco_funcao(c.eco_funcao);
        ui.set_eco_navegacao(c.eco_navegacao);
        ui.set_eco_modificadores(c.eco_modificadores);
        ui.set_tecla(c.tecla);
        ui.set_travada(c.travada);
        ui.set_moldura(c.moldura);
        ui.set_varredura_na_web(c.varredura_na_web);
        ui.set_focar_item(c.focar_item);
        ui.set_mouse(c.mouse);
        ui.set_avisar_lupa(c.avisar_lupa);
        ui.set_ligar_ao_abrir(c.ligar_ao_abrir);
        ui.set_linha_braille(c.linha_braille);
        ui.set_colunas_correio(c.colunas_correio);
        if ui.get_layout() != c.layout || ui.get_comandos().row_count() == 0 {
            ui.set_layout(c.layout);
            mostrar_comandos(&ui, &ui.get_busca());
        }
    }

    fn colher(&mut self) {
        let Some(ui) = self.ui.upgrade() else { return };
        self.cfg = Config {
            voz: self.vozes.get(ui.get_voz() as usize).map(|v| v.id.clone()).unwrap_or_default(),
            velocidade: ui.get_velocidade().round() as i32,
            tom: ui.get_tom().round() as i32,
            volume: ui.get_volume().round() as i32,
            nivel: ui.get_nivel() + 1,
            maiusculas: ui.get_maiusculas(),
            pontuacao: ui.get_pontuacao(),
            contexto: ui.get_contexto(),
            contexto_antes: ui.get_contexto_ordem() == 0,
            eco_letras: ui.get_eco_letras(),
            eco_palavras: ui.get_eco_palavras(),
            eco_funcao: ui.get_eco_funcao(),
            eco_navegacao: ui.get_eco_navegacao(),
            eco_modificadores: ui.get_eco_modificadores(),
            tecla: ui.get_tecla(),
            travada: ui.get_travada(),
            moldura: ui.get_moldura(),
            varredura_na_web: ui.get_varredura_na_web(),
            focar_item: ui.get_focar_item(),
            mouse: ui.get_mouse(),
            avisar_lupa: ui.get_avisar_lupa(),
            ligar_ao_abrir: ui.get_ligar_ao_abrir(),
            layout: ui.get_layout(),
            linha_braille: ui.get_linha_braille(),
            colunas_correio: ui.get_colunas_correio(),
        }
        .validar();
        mostrar_comandos(&ui, &ui.get_busca());
        self.aplicar();
    }

    fn avisar(&mut self, titulo: &str, texto: &str, erro: bool) {
        let Some(ui) = self.ui.upgrade() else { return };
        fluent::tema::evento(if erro { fluent::tema::Evento::Erro } else { fluent::tema::Evento::Ok });
        ui.set_aviso_erro(erro);
        ui.set_aviso_titulo(titulo.into());
        ui.set_aviso_texto(texto.into());
        ui.set_aviso_visivel(true);
        let w = self.ui.clone();
        self.aviso.start(slint::TimerMode::SingleShot, Duration::from_secs(5), move || {
            if let Some(ui) = w.upgrade() {
                ui.set_aviso_visivel(false);
            }
        });
    }

    fn ligar(&mut self, sim: bool) {
        self.ligado = sim;
        gancho::LIGADO.store(sim, SeqCst);
        gancho::APRENDER.store(false, SeqCst);
        enviar(Msg::Ligar(sim));
        self.mostrar();
        if let Some(ui) = self.ui.upgrade() {
            ui.set_aprendendo(false);
        }
    }

    fn receber(&mut self, s: Saida) {
        let Some(ui) = self.ui.upgrade() else { return };
        match s {
            Saida::Falou(t) => {
                ui.set_braille(braille::traduzir(&t).into());
                ui.set_fala(t.as_str().into());
                self.historico.insert(0, t.into());
                if self.historico.row_count() > 500 {
                    self.historico.remove(500);
                }
            }
            Saida::Config(c) => {
                self.cfg = c;
                gancho::opcoes(&self.cfg);
                self.mostrar();
                self.gravar();
            }
            Saida::Varredura(v) => {
                gancho::VARREDURA.store(v, SeqCst);
                ui.set_varredura(v);
            }
            Saida::Mudo(v) => ui.set_mudo(v),
            Saida::Linha(t) => ui.set_linha_estado(t.into()),
            Saida::Vista(v) => ui.set_vista(v.into()),
            Saida::Lista(t, v) => {
                ui.set_lista_titulo(t.into());
                ui.set_lista(ModelRc::new(VecModel::from(v.into_iter().map(Into::into).collect::<Vec<SharedString>>())));
                // Em teste a sessão inventada não troca a página que está sendo conferida.
                if !travado() {
                    self.abrir(6);
                }
            }
            Saida::Pagina(p) => self.abrir(match p {
                Pagina::Comandos => 5,
                Pagina::Localizar => 6,
                Pagina::Historico => 7,
                Pagina::Braille => 4,
            }),
            Saida::Aprender(v) => {
                gancho::APRENDER.store(v, SeqCst);
                ui.set_aprendendo(v);
            }
            Saida::Passar => gancho::PASSAR.store(true, SeqCst),
            Saida::Cortina(v) => {
                if let Err(e) = sistema::cortina(v) {
                    self.avisar("Cortina", &e, true);
                }
            }
            Saida::Copiar(t) => {
                if let Err(e) = sistema::copiar(&t) {
                    self.avisar("Não copiei", &e, true);
                }
            }
            Saida::Sair => {
                let _ = slint::quit_event_loop();
            }
            Saida::Moldura(_) => {}
        }
    }

    /// Traz a janela para a frente e lembra de onde a pessoa veio.
    fn abrir(&mut self, pagina: i32) {
        let Some(ui) = self.ui.upgrade() else { return };
        ui.set_pagina(pagina);
        if travado() {
            return;
        }
        ANTERIOR.store(sistema::frente(), SeqCst);
        ui.window().set_minimized(false);
        let _ = ui.show();
        fluent::bring_to_front(ui.window());
    }
}

fn ligar(v: Option<bool>) {
    com(|n| {
        let v = v.unwrap_or(!n.ligado);
        if v != n.ligado {
            n.ligar(v);
        }
    });
}

fn falhou(t: String) {
    let _ = slint::invoke_from_event_loop(move || com(|n| n.avisar("Não deu certo", &t, true)));
}

fn receber(s: Saida) {
    let _ = slint::invoke_from_event_loop(move || com(|n| n.receber(s)));
}

/// Comandos que combinam com a busca, na ordem dos grupos.
fn filtrar(busca: &str, antigo: bool) -> Vec<(String, String, Vec<String>)> {
    let b = busca.trim().to_lowercase();
    let mut v = Vec::new();
    for l in layout(antigo) {
        for (i, t) in l.1.split(' ').enumerate() {
            let nome = if i == 0 { l.2.clone() } else { format!("{} (também)", l.2) };
            v.push((l.3.to_string(), nome, rotulos(t)));
        }
    }
    let grupo = GRUPOS[6].to_string();
    v.extend(VARREDURA.iter().map(|x| (grupo.clone(), format!("{} (Shift volta)", x.2), rotulos(x.0))));
    v.extend(VARREDURA_SETAS.iter().map(|x| (grupo.clone(), x.2.to_string(), rotulos(x.0))));
    v.retain(|(g, n, t)| b.is_empty() || format!("{g} {n} {}", t.join(" ")).to_lowercase().contains(&b));
    v
}

fn mostrar_comandos(ui: &App, busca: &str) {
    let mut antes = String::new();
    let v: Vec<Comando> = filtrar(busca, ui.get_layout() == 1)
        .into_iter()
        .map(|(g, n, t)| {
            let abre = if g == antes { String::new() } else { g.clone() };
            antes = g;
            Comando { grupo: abre.into(), texto: n.into(), teclas: ModelRc::new(VecModel::from(t.into_iter().map(Into::into).collect::<Vec<SharedString>>())) }
        })
        .collect();
    ui.set_comandos(ModelRc::new(VecModel::from(v)));
}

fn main() -> Result<(), slint::PlatformError> {
    if !fluent::single_instance("narrador", |_| com(|n| n.abrir(0))) {
        return Ok(());
    }
    let ui = App::new()?;
    fluent::maktub!(ui);
    let mut cfg = Config::ler();
    let vozes = voz::instaladas();
    // Sem escolha, vale a primeira em português, a mesma que a tela mostra.
    if cfg.voz.is_empty() || !vozes.iter().any(|v| v.id == cfg.voz) {
        cfg.voz = vozes.first().map(|v| v.id.clone()).unwrap_or_default();
    }
    ui.set_teste(fluent::em_teste());
    ui.set_com_windows(inicio::ligado());
    ui.set_vozes(ModelRc::new(VecModel::from(
        vozes.iter().map(|v| if v.idioma == 0x416 { v.nome.clone() } else { format!("{} (outro idioma)", v.nome) }.into()).collect::<Vec<SharedString>>(),
    )));
    let historico: Rc<VecModel<SharedString>> = Rc::default();
    ui.set_historico(historico.clone().into());
    fluent::tema::ligar(|e| {
        let c = e.accent;
        moldura::COR.store((c.blue() as u32) << 16 | (c.green() as u32) << 8 | c.red() as u32, SeqCst);
        true
    });

    ui.on_mudou(|| com(|n| n.colher()));
    ui.on_ligar(|v| ligar(Some(v)));
    ui.on_provar(|| enviar(Msg::Provar));
    let w = ui.as_weak();
    ui.on_filtrar(move |t| {
        if let Some(ui) = w.upgrade() {
            mostrar_comandos(&ui, &t);
        }
    });
    ui.on_buscar(|t| enviar(Msg::Buscar(t.into())));
    ui.on_escolher(|i| {
        // Volta ao programa antes de andar nele.
        sistema::devolver_frente(ANTERIOR.load(SeqCst));
        enviar(Msg::Escolher(i as usize));
    });
    ui.on_aprender(|| enviar(Msg::Cmd(Cmd::Aprender)));
    let h = historico.clone();
    ui.on_limpar(move || h.set_vec(Vec::new()));
    let h = historico.clone();
    ui.on_copiar(move || {
        let t: Vec<String> = h.iter().map(|x| x.to_string()).collect();
        com(|n| match sistema::copiar(&t.join("\r\n")) {
            Ok(()) => n.avisar("Histórico copiado", "", false),
            Err(e) => n.avisar("Não copiei", &e, true),
        });
    });
    let w = ui.as_weak();
    ui.on_iniciar_com_windows(move |v| {
        if let Err(e) = inicio::definir(v) {
            if let Some(ui) = w.upgrade() {
                ui.set_com_windows(!v);
            }
            com(|n| n.avisar("Não mudei a inicialização", &e, true));
        }
    });

    let ligado = cfg.ligar_ao_abrir;
    gancho::opcoes(&cfg);
    let fio = motor::comecar(cfg.clone(), vozes.clone(), receber);
    gancho::comecar();
    N.set(Some(Nucleo { ui: ui.as_weak(), cfg, ligado: false, vozes, historico, aviso: Timer::default() }));
    com(|n| {
        n.mostrar();
        if ligado {
            n.ligar(true);
        }
    });
    ui.window().on_close_requested(|| {
        let _ = slint::quit_event_loop();
        slint::CloseRequestResponse::HideWindow
    });
    let r = fluent::run(&ui, fluent::Backdrop::Mica);
    gancho::LIGADO.store(false, SeqCst);
    // A tela nunca pode ficar preta depois que o Narrador sai.
    if !travado() {
        let _ = sistema::cortina(false);
    }
    enviar(Msg::Fim);
    let _ = fio.join();
    r
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn busca_de_comandos() {
        assert!(filtrar("", false).len() > 130 && filtrar("", true).len() > 110);
        let v = filtrar("links", false);
        assert!(v.iter().any(|x| x.1 == "Lista de links" && x.2 == ["Narrador", "F7"]));
        assert!(filtrar("nada disso existe", true).is_empty());
    }
}
