#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Lupa no visual Maktub: amplia a tela inteira, uma lente ou uma faixa, e lê em voz alta.

mod atalhos;
mod config;
mod gancho;
mod inicio;
mod leitura;
mod motor;
mod seguir;
mod tela;
mod uia;
mod voz;

use atalhos::Acao;
use config::{Config, Modificador, Modo};
use leitura::{Cmd as Ler, Estado};
use motor::{Borda, PASSOS};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::{ComponentHandle, ModelRc, Timer, VecModel};
use std::cell::RefCell;
use std::sync::mpsc::Sender;
use std::time::Duration;
use tela::{Cmd, Motor};
use voz::VozInstalada;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::*;

slint::include_modules!();

struct Nucleo {
    ui: slint::Weak<App>,
    barra: Barra,
    cfg: Config,
    ligada: bool,
    /// Ctrl+Alt+menos: zoom guardado enquanto está em 100%.
    guardado: Option<u32>,
    motor: Motor,
    leitor: Sender<Ler>,
    vozes: Vec<VozInstalada>,
    aviso: Timer,
    barra_pronta: bool,
}

thread_local! {
    static N: RefCell<Option<Nucleo>> = const { RefCell::new(None) };
}

fn com(f: impl FnOnce(&mut Nucleo)) {
    N.with_borrow_mut(|n| {
        if let Some(n) = n {
            f(n);
        }
    });
}

fn hwnd(w: &slint::Window) -> Option<HWND> {
    match w.window_handle().window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

impl Nucleo {
    /// Manda o estado para a ampliação, a leitura, as telas e o disco.
    fn aplicar(&mut self) {
        self.motor.enviar(Cmd::Ajustar(Box::new(self.cfg.clone()), self.ligada));
        seguir::opcoes(self.ligada, self.cfg.seguir_foco, self.cfg.seguir_cursor);
        let _ = self.leitor.send(Ler::Ajustar { voz: self.cfg.voz.clone(), velocidade: self.cfg.velocidade, realcar: self.cfg.realcar });
        self.mostrar();
        let gravada = Config { zoom: self.guardado.unwrap_or(self.cfg.zoom), ..self.cfg.clone() };
        if let Err(e) = gravada.gravar() {
            self.avisar("Opções não gravadas", &e);
        }
    }

    fn mostrar(&mut self) {
        let Some(ui) = self.ui.upgrade() else { return };
        let c = &self.cfg;
        ui.set_ligada(self.ligada);
        ui.set_zoom(c.zoom as i32);
        ui.set_passo(PASSOS.iter().position(|p| *p == c.passo).unwrap_or(4) as i32);
        ui.set_modo(c.modo.indice());
        ui.set_inverter(c.inverter);
        ui.set_suavizar(c.suavizar);
        ui.set_seguir_mouse(c.seguir_mouse);
        ui.set_seguir_foco(c.seguir_foco);
        ui.set_seguir_cursor(c.seguir_cursor);
        ui.set_seguir_narrador(c.seguir_narrador);
        ui.set_mouse_centrado(c.mouse_centrado as i32);
        ui.set_cursor_centrado(c.cursor_centrado as i32);
        ui.set_lente_larg(c.lente_larg as f32);
        ui.set_lente_alt(c.lente_alt as f32);
        ui.set_borda(c.borda.indice());
        ui.set_faixa(c.faixa as f32);
        ui.set_modificador(c.modificador as i32);
        ui.set_voz(self.vozes.iter().position(|v| v.id == c.voz).unwrap_or(0) as i32);
        ui.set_velocidade(c.velocidade as f32);
        ui.set_realcar(c.realcar);
        ui.set_ligar_ao_abrir(c.ligar_ao_abrir);
        ui.set_barra(c.barra);
        let lista: Vec<Atalho> = atalhos::lista(c.modificador)
            .into_iter()
            .map(|(k, t)| Atalho {
                teclas: ModelRc::new(VecModel::from(teclas(&k).into_iter().map(Into::into).collect::<Vec<slint::SharedString>>())),
                texto: t.into(),
            })
            .collect();
        ui.set_atalhos(ModelRc::new(VecModel::from(lista)));
        self.barra.set_zoom(c.zoom as i32);
        self.barra.set_modo(c.modo.indice());
        self.mostrar_barra();
    }

    fn mostrar_barra(&mut self) {
        let quer = self.ligada && self.cfg.barra;
        if quer == self.barra.window().is_visible() {
            return;
        }
        if !quer {
            let _ = self.barra.hide();
            return;
        }
        if self.barra.show().is_err() {
            return;
        }
        if !std::mem::replace(&mut self.barra_pronta, true) {
            fluent::when_native(&self.barra, |b| {
                let Some(h) = hwnd(b.window()) else { return };
                unsafe {
                    let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
                    SetWindowLongPtrW(h, GWL_EXSTYLE, ex | (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW).0 as isize);
                    // Embaixo, no centro do monitor principal.
                    let (w, a) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
                    let t = b.window().size();
                    let p = slint::PhysicalPosition::new((w - t.width as i32) / 2, a - t.height as i32 - 96);
                    b.window().set_position(p);
                }
                fluent::style_window(b.window(), fluent::Backdrop::Acrylic);
            });
        }
    }

    fn colher(&mut self) {
        let Some(ui) = self.ui.upgrade() else { return };
        let c = &mut self.cfg;
        c.passo = *PASSOS.get(ui.get_passo() as usize).unwrap_or(&100);
        c.modo = Modo::de(ui.get_modo());
        c.inverter = ui.get_inverter();
        c.suavizar = ui.get_suavizar();
        c.seguir_mouse = ui.get_seguir_mouse();
        c.seguir_foco = ui.get_seguir_foco();
        c.seguir_cursor = ui.get_seguir_cursor();
        c.seguir_narrador = ui.get_seguir_narrador();
        c.mouse_centrado = ui.get_mouse_centrado() == 1;
        c.cursor_centrado = ui.get_cursor_centrado() == 1;
        c.lente_larg = ui.get_lente_larg().round() as u32;
        c.lente_alt = ui.get_lente_alt().round() as u32;
        c.borda = Borda::de(ui.get_borda());
        c.faixa = ui.get_faixa().round() as u32;
        c.modificador = *Modificador::TODOS.get(ui.get_modificador() as usize).unwrap_or(&Modificador::CtrlAlt);
        c.voz = self.vozes.get(ui.get_voz() as usize).map(|v| v.id.clone()).unwrap_or_default();
        c.velocidade = ui.get_velocidade().round() as i32;
        c.realcar = ui.get_realcar();
        c.ligar_ao_abrir = ui.get_ligar_ao_abrir();
        c.barra = ui.get_barra();
        *c = c.clone().validar();
        self.aplicar();
    }

    fn avisar(&mut self, titulo: &str, texto: &str) {
        let Some(ui) = self.ui.upgrade() else { return };
        fluent::tema::evento(fluent::tema::Evento::Erro);
        ui.set_aviso_titulo(titulo.into());
        ui.set_aviso_texto(texto.into());
        ui.set_aviso_visivel(true);
        let w = self.ui.clone();
        self.aviso.start(slint::TimerMode::SingleShot, Duration::from_secs(6), move || {
            if let Some(ui) = w.upgrade() {
                ui.set_aviso_visivel(false);
            }
        });
    }

    fn agir(&mut self, a: Acao) {
        let ler = |c| {
            let _ = self.leitor.send(c);
        };
        match a {
            Acao::Mais | Acao::Menos => {
                if a == Acao::Mais && !self.ligada {
                    self.ligada = true;
                } else {
                    self.guardado = None;
                    self.cfg.zoom = motor::zoom(self.cfg.zoom, self.cfg.passo, a == Acao::Mais);
                }
            }
            Acao::Desligar => {
                self.ligada = false;
                ler(Ler::Parar);
            }
            Acao::Inverter => self.cfg.inverter = !self.cfg.inverter,
            Acao::Vista(m) => self.cfg.modo = m,
            Acao::Ciclo => self.cfg.modo = self.cfg.modo.proximo(),
            Acao::Alternar => match self.guardado.take() {
                Some(z) => self.cfg.zoom = z,
                None if self.cfg.zoom > 100 => self.guardado = Some(std::mem::replace(&mut self.cfg.zoom, 100)),
                None => {}
            },
            Acao::LenteTamanho(x, y) => {
                self.cfg.lente_larg = (self.cfg.lente_larg as i32 + 5 * x).clamp(10, 100) as u32;
                self.cfg.lente_alt = (self.cfg.lente_alt as i32 + 5 * y).clamp(10, 100) as u32;
            }
            Acao::Espiar => return self.motor.enviar(Cmd::Espiar),
            Acao::Mover(x, y) => return self.motor.enviar(Cmd::Mover(x, y)),
            Acao::LenteMouse => return self.motor.enviar(Cmd::Medir),
            Acao::LerPausar => return ler(Ler::Alternar),
            Acao::LerAnterior => return ler(Ler::Anterior),
            Acao::LerProxima => return ler(Ler::Proxima),
            Acao::LerDe(x, y) => return ler(Ler::De(x, y)),
            Acao::PararLeitura => return ler(Ler::Parar),
            Acao::Ajustes => {
                if let Some(ui) = self.ui.upgrade() {
                    let _ = ui.show();
                    if !fluent::em_teste() {
                        fluent::bring_to_front(ui.window());
                    }
                }
                return;
            }
        }
        self.aplicar();
    }
}

/// "Ctrl Alt roda do mouse" → ["Ctrl", "Alt", "roda do mouse"].
fn teclas(k: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut resto = k;
    while let Some((a, b)) = resto.split_once(' ') {
        if !matches!(a, "Win" | "Ctrl" | "Alt" | "Shift" | "Caps" | "Insert" | "Ctrl+Alt") {
            break;
        }
        if a == "Caps" {
            v.push("Caps Lock".to_string());
            resto = b.strip_prefix("Lock ").unwrap_or(b);
        } else {
            v.extend(a.split('+').map(String::from));
            resto = b;
        }
    }
    v.push(resto.to_string());
    v
}

/// Atalho apertado em qualquer programa (chega pelo laço de eventos).
fn acao(a: Acao) {
    com(|n| n.agir(a));
}

fn falhou(t: String) {
    let _ = slint::invoke_from_event_loop(move || com(|n| n.avisar("Não deu certo", &t)));
}

fn faixa_arrastada(pct: u32) {
    com(|n| {
        n.cfg.faixa = pct;
        n.aplicar();
    });
}

fn lente_medida(l: u32, a: u32) {
    com(|n| {
        n.cfg.lente_larg = l;
        n.cfg.lente_alt = a;
        n.aplicar();
    });
}

fn leitura_mudou(e: Estado, frase: String) {
    com(|n| {
        let i = match e {
            Estado::Parada => 0,
            Estado::Lendo => 1,
            Estado::Pausada => 2,
        };
        n.barra.set_leitura(i);
        if let Some(ui) = n.ui.upgrade() {
            ui.set_leitura(i);
            ui.set_frase(frase.into());
        }
    });
}

fn main() -> Result<(), slint::PlatformError> {
    if !fluent::single_instance("lupa", |_| acao(Acao::Ajustes)) {
        return Ok(());
    }
    let ui = App::new()?;
    fluent::maktub!(ui);
    let barra = Barra::new()?;
    fluent::maktub!(barra);

    let mut cfg = Config::ler();
    let vozes = voz::instaladas();
    // Sem escolha, vale a primeira em português, a mesma que a tela mostra.
    if cfg.voz.is_empty() || !vozes.iter().any(|v| v.id == cfg.voz) {
        cfg.voz = vozes.first().map(|v| v.id.clone()).unwrap_or_default();
    }
    ui.set_teste(fluent::em_teste());
    ui.set_com_windows(inicio::ligado());
    ui.set_vozes(ModelRc::new(VecModel::from(
        vozes.iter().map(|v| if v.idioma == 0x416 { v.nome.clone() } else { format!("{} (outro idioma)", v.nome) }.into()).collect::<Vec<slint::SharedString>>(),
    )));

    let motor = tela::comecar();
    let leitor = leitura::comecar(motor.clone());
    seguir::comecar(motor.clone());
    let m = motor.clone();
    fluent::tema::ligar(move |e| {
        let c = e.accent;
        m.enviar(Cmd::Cor((c.blue() as u32) << 16 | (c.green() as u32) << 8 | c.red() as u32));
        true
    });

    barra.on_ampliar(|v| acao(if v { Acao::Mais } else { Acao::Menos }));
    barra.on_vista(|m| acao(Acao::Vista(Modo::de(m))));
    barra.on_ler(|| acao(Acao::LerPausar));
    barra.on_frase_anterior(|| acao(Acao::LerAnterior));
    barra.on_frase_proxima(|| acao(Acao::LerProxima));
    barra.on_ajustes(|| acao(Acao::Ajustes));
    barra.on_desligar(|| acao(Acao::Desligar));
    let b = barra.as_weak();
    barra.on_arrastar(move || {
        // O Windows move a janela enquanto o botão estiver apertado.
        if let Some(h) = b.upgrade().and_then(|b| hwnd(b.window())) {
            use windows::Win32::Foundation::{LPARAM, WPARAM};
            unsafe {
                let _ = windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture();
                let _ = PostMessageW(Some(h), WM_SYSCOMMAND, WPARAM(SC_MOVE as usize | 2), LPARAM(0));
            }
        }
    });

    ui.on_mudou(|| com(|n| n.colher()));
    ui.on_ligar(|v| {
        com(|n| {
            if v != n.ligada {
                n.agir(if v { Acao::Mais } else { Acao::Desligar });
            }
        })
    });
    ui.on_ampliar(|v| {
        com(|n| {
            // Mudar o zoom com a Lupa desligada só escolhe o nível.
            n.guardado = None;
            n.cfg.zoom = motor::zoom(n.cfg.zoom, n.cfg.passo, v);
            n.aplicar();
        })
    });
    ui.on_ler(|| acao(Acao::LerPausar));
    ui.on_frase_anterior(|| acao(Acao::LerAnterior));
    ui.on_frase_proxima(|| acao(Acao::LerProxima));
    ui.on_parar(|| acao(Acao::PararLeitura));
    let w = ui.as_weak();
    ui.on_iniciar_com_windows(move |v| {
        if let Err(e) = inicio::definir(v) {
            if let Some(ui) = w.upgrade() {
                ui.set_com_windows(!v);
            }
            com(|n| n.avisar("Não mudei a inicialização", &e));
        }
    });

    let ligada = cfg.ligar_ao_abrir;
    let nucleo = Nucleo {
        ui: ui.as_weak(),
        barra,
        cfg,
        ligada,
        guardado: None,
        motor,
        leitor,
        vozes,
        aviso: Timer::default(),
        barra_pronta: false,
    };
    N.set(Some(nucleo));
    com(|n| n.aplicar());
    // Fechar a janela de ajustes fecha a Lupa, inclusive com a barra aberta.
    ui.window().on_close_requested(|| {
        let _ = slint::quit_event_loop();
        slint::CloseRequestResponse::HideWindow
    });
    let r = fluent::run(&ui, fluent::Backdrop::Mica);
    // Desliga a ampliação antes de sair e espera a tela voltar ao normal.
    com(|n| {
        n.ligada = false;
        n.motor.enviar(Cmd::Ajustar(Box::new(n.cfg.clone()), false));
    });
    let fim = N.take();
    drop(fim);
    if !fluent::em_teste() {
        std::thread::sleep(Duration::from_millis(120));
    }
    r
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn teclas_separadas() {
        assert_eq!(teclas("Ctrl Alt roda do mouse"), ["Ctrl", "Alt", "roda do mouse"]);
        assert_eq!(teclas("Win +"), ["Win", "+"]);
        assert_eq!(teclas("Caps Lock Enter"), ["Caps Lock", "Enter"]);
        assert_eq!(teclas("Ctrl+Alt H"), ["Ctrl", "Alt", "H"]);
        assert_eq!(teclas("Qualquer tecla"), ["Qualquer tecla"]);
    }
}
