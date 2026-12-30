//! Opções de reprodução (velocidade, equalizador, legendas, vídeo, miniplayer, transmissão),
//! ações sobre itens da biblioteca e CD de áudio: a ponte entre a interface e os módulos.

use super::*;
use crate::dsp::{AjusteEq, PREDEFINIDOS};
use crate::etiquetas::{self, Capa, Info};
use crate::legendas::{self, Fala};
use crate::mf::{FaixaAudio, Formato};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Debug)]
pub enum OpLegenda {
    Arquivo(PathBuf),
    Embutida(u64),
}

/// Estado das opções; tudo aqui recomeça vazio a cada execução.
pub struct Extras {
    pub vel: f64,
    pub giro: u32,
    pub ultimo_quadro: Option<video::Quadro>,
    /// O som do vídeo já foi pedido (só depois de saber a duração).
    pub som_do_video: bool,
    /// O vídeo aberto (a fila já pode apontar para outro item quando ele fecha).
    video_cam: String,
    pub inicio: f64,
    pub faixas: Vec<FaixaAudio>,
    pub leg_opcoes: Vec<OpLegenda>,
    pub leg_falas: Vec<Fala>,
    pub leg_atraso: f64,
    leg_vez: u64,
    leg_parar: Arc<AtomicBool>,
    leg_vista: (String, String),
    /// (número no motor de som, índice na fila, caminho) da próxima faixa já pronta.
    pub preparada: Option<(u64, usize, String)>,
    pub paradas: store::Paradas,
    parada_em: std::time::Instant,
    aviso_vez: u64,
    saidas: Vec<String>,
    normal: Option<(slint::PhysicalSize, slint::PhysicalPosition, bool)>,
    editando: String,
    capa: Capa,
    renomeando: Option<usize>,
    pub leitores: Vec<char>,
    pub cd_letra: Option<char>,
    pub cd: Vec<cd::FaixaCd>,
    cd_marcadas: Vec<bool>,
    cd_parar: Arc<AtomicBool>,
    pub transmissor: Option<transmitir::Transmissor>,
}

impl Extras {
    pub fn new() -> Self {
        Extras {
            vel: 1.0,
            giro: 0,
            ultimo_quadro: None,
            som_do_video: false,
            video_cam: String::new(),
            inicio: 0.0,
            faixas: Vec::new(),
            leg_opcoes: Vec::new(),
            leg_falas: Vec::new(),
            leg_atraso: 0.0,
            leg_vez: 0,
            leg_parar: Arc::default(),
            leg_vista: Default::default(),
            preparada: None,
            paradas: store::load_paradas(),
            parada_em: std::time::Instant::now(),
            aviso_vez: 0,
            saidas: Vec::new(),
            normal: None,
            editando: String::new(),
            capa: Capa::Manter,
            renomeando: None,
            leitores: Vec::new(),
            cd_letra: None,
            cd: Vec::new(),
            cd_marcadas: Vec::new(),
            cd_parar: Arc::default(),
            transmissor: None,
        }
    }
}

pub fn modelo(v: impl IntoIterator<Item = String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(v.into_iter().map(SharedString::from).collect::<Vec<_>>()))
}

pub fn fmt_vel(v: f64) -> String {
    let s = format!("{v:.2}");
    format!("{}x", s.trim_end_matches('0').trim_end_matches('.').replace('.', ","))
}

/// Caminho de um diálogo do Windows. Em teste nenhuma janela abre: vale a variável dada.
pub fn escolher_arquivo(teste: &str, f: impl FnOnce() -> Option<PathBuf>) -> Option<PathBuf> {
    if fluent::em_teste() {
        return std::env::var_os(teste).map(PathBuf::from);
    }
    f()
}

/// Roda `f` fora da interface e entrega o resultado com o estado do app.
fn fora<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static, depois: impl FnOnce(&mut State, T) + Send + 'static) {
    std::thread::spawn(move || {
        let r = f();
        let _ = slint::invoke_from_event_loop(move || with_state(|s| depois(s, r)));
    });
}

impl State {
    fn rep_ui(&self, f: impl FnOnce(Rep)) {
        f(self.ui().global::<Rep>());
    }

    pub fn avisar(&mut self, icone: &str, t: &str) {
        self.x.aviso_vez += 1;
        let vez = self.x.aviso_vez;
        // Aviso comprido vira título e explicação, que quebra linha.
        let (tit, resto) = match t.split_once([':', ';']) {
            Some((a, b)) if t.chars().count() > 42 => (a, b.trim()),
            _ => (t, ""),
        };
        let resto: String = resto.chars().take(1).flat_map(|c| c.to_uppercase()).chain(resto.chars().skip(1)).collect();
        self.rep_ui(|r| {
            r.set_aviso(tit.into());
            r.set_aviso_texto(resto.into());
            r.set_aviso_icone(icone.into());
            r.set_aviso_visivel(true);
        });
        let tempo = 2200 + t.chars().count() as u64 * 35;
        Timer::single_shot(Duration::from_millis(tempo), move || {
            with_state(|s| {
                if s.x.aviso_vez == vez {
                    s.rep_ui(|r| r.set_aviso_visivel(false));
                }
            })
        });
    }

    pub fn avisar_ok(&mut self, t: &str) {
        let i = self.ui().global::<Ph>().get_check_circle();
        self.avisar(&i, t);
    }

    pub fn avisar_erro(&mut self, t: &str) {
        fluent::tema::evento(fluent::tema::Evento::Erro);
        let i = self.ui().global::<Ph>().get_warning_circle();
        self.avisar(&i, t);
    }

    // ------------------------------------------------------------ som

    pub fn iniciar_opcoes(&mut self) {
        let s = self.settings.clone();
        self.muted = s.mudo;
        self.rep_ui(|r| {
            r.set_eq_nomes(modelo(PREDEFINIDOS.iter().map(|p| p.0.to_string()).chain(["Personalizado".to_string()])));
            r.set_eq_ligado(s.eq_ligado);
            r.set_eq_pre(s.eq_pre);
            r.set_leg_ligada(s.leg_ligada);
            r.set_leg_tamanho(s.leg_tamanho);
            r.set_leg_cor(s.leg_cor);
            r.set_leg_fundo(s.leg_fundo);
            r.set_ajuste(s.ajuste_video);
            r.set_pode_transmitir(!fluent::em_teste());
            r.set_saidas(modelo(["Padrão do Windows".to_string()]));
        });
        let ui = self.ui();
        ui.set_ordem(s.ordem);
        ui.set_ordem_inversa(s.ordem_inversa);
        ui.set_ordem_albuns(s.ordem_albuns);
        ui.set_ordem_videos(s.ordem_videos);
        ui.set_continuar_videos(s.continuar_videos);
        ui.global::<Item>().set_cd_formato(s.copia_formato);
        self.mandar_eq();
        self.apply_volume();
        self.listar_saidas();
    }

    fn mandar_eq(&mut self) {
        let s = &self.settings;
        self.audio.equalizar(AjusteEq { ligado: s.eq_ligado, ganhos: s.eq_ganhos, pre: s.eq_pre });
        let i = PREDEFINIDOS.iter().position(|p| p.0 == s.eq_predefinido).unwrap_or(PREDEFINIDOS.len());
        let g: Vec<f32> = s.eq_ganhos.to_vec();
        self.rep_ui(|r| {
            r.set_eq_atual(i as i32);
            r.set_eq_ganhos(ModelRc::new(VecModel::from(g)));
        });
        self.sujo = true;
    }

    fn eq_escolher(&mut self, i: usize) {
        match PREDEFINIDOS.get(i) {
            Some((n, g)) => {
                self.settings.eq_predefinido = n.to_string();
                self.settings.eq_ganhos = *g;
            }
            None => self.settings.eq_predefinido = "Personalizado".into(),
        }
        self.mandar_eq();
    }

    fn eq_faixa(&mut self, i: usize, v: f32) {
        if let Some(g) = self.settings.eq_ganhos.get_mut(i) {
            *g = v.clamp(-dsp::GANHO_MAX, dsp::GANHO_MAX);
            self.settings.eq_predefinido = "Personalizado".into();
            self.mandar_eq();
        }
    }

    pub fn mudar_velocidade(&mut self, v: f64) {
        // Passos de 0,05: o controle é contínuo, mas ninguém quer 1,037x.
        let v = ((v * 20.0).round() / 20.0).clamp(0.25, 2.0);
        let mudou = v != self.x.vel;
        self.x.vel = v;
        self.audio.velocidade(v);
        self.rep_ui(|r| {
            r.set_velocidade(v as f32);
            r.set_velocidade_texto(fmt_vel(v).into());
        });
        if mudou && !self.ui().global::<Rep>().get_painel() {
            let i = self.ui().global::<Ph>().get_gauge();
            self.avisar(&i, &format!("Velocidade {}", fmt_vel(v)));
        }
    }

    /// Lista as saídas em segundo plano (o Windows às vezes demora).
    pub fn listar_saidas(&mut self) {
        fora(audio::dispositivos, |s, v| {
            let i = v.iter().position(|n| *n == s.settings.saida).map(|i| i as i32 + 1).unwrap_or(0);
            let nomes = modelo(["Padrão do Windows".to_string()].into_iter().chain(v.iter().cloned()));
            s.x.saidas = v;
            s.rep_ui(|r| {
                r.set_saidas(nomes);
                r.set_saida_atual(i);
            });
        });
    }

    fn escolher_saida(&mut self, i: i32) {
        let nome = usize::try_from(i - 1).ok().and_then(|i| self.x.saidas.get(i)).cloned();
        self.settings.saida = nome.clone().unwrap_or_default();
        self.audio.dispositivo(nome);
        self.rep_ui(|r| r.set_saida_atual(i));
        store::save_settings(&self.settings);
    }

    // ------------------------------------------------------------ emenda sem intervalo

    fn proximo_indice(&self) -> Option<usize> {
        let c = self.cur?;
        if self.settings.repeat == 2 {
            Some(c)
        } else if c + 1 < self.queue.len() {
            Some(c + 1)
        } else if self.settings.repeat == 1 {
            Some(0)
        } else {
            None
        }
    }

    pub fn cuidar_da_emenda(&mut self) {
        if !self.audio.active() || self.video.is_some() || self.x.transmissor.is_some() {
            return;
        }
        // A próxima já entrou?
        if let Some((id, i, cam)) = self.x.preparada.clone() {
            if self.audio.faixa() == id {
                self.x.preparada = None;
                if self.queue.get(i).is_some_and(|m| m.path == cam) {
                    self.cur = Some(i);
                    self.entrou_sem_intervalo();
                } else {
                    // A fila mudou bem na troca: toca o que a fila diz agora.
                    self.start_current();
                }
                return;
            }
        }
        let falta = (self.duration - self.audio.position()) / self.x.vel;
        let quero = self
            .proximo_indice()
            .filter(|_| self.playing && self.duration > 0.0 && falta < 12.0)
            .and_then(|i| self.queue.get(i).filter(|m| !m.video).map(|m| (i, m.path.clone())));
        let tenho = self.x.preparada.as_ref().map(|(_, i, c)| (*i, c.clone()));
        if quero != tenho && (quero.is_some() || falta > 0.5) {
            let id = self.audio.emendar(quero.as_ref().map(|q| q.1.as_str()));
            self.x.preparada = quero.map(|(i, c)| (id, i, c));
        }
    }

    fn entrou_sem_intervalo(&mut self) {
        let Some(m) = self.current().cloned() else { return };
        self.duration = m.duration;
        self.fails = 0;
        self.remember_recent(&m.path);
        self.push_now_playing();
        self.push_queue();
    }

    pub fn descartar_emenda(&mut self) {
        if self.x.preparada.take().is_some() {
            self.audio.emendar(None);
        }
    }

    // ------------------------------------------------------------ vídeo

    pub fn abrir_video(&mut self, m: &Media) {
        let inicio = if self.settings.continuar_videos { self.x.paradas.de(&m.path) } else { 0.0 };
        self.x.giro = 0;
        self.x.video_cam = m.path.clone();
        self.x.inicio = inicio;
        self.x.som_do_video = false;
        self.x.ultimo_quadro = None;
        self.x.faixas.clear();
        self.x.leg_atraso = 0.0;
        self.limpar_legenda();
        self.rep_ui(|r| {
            r.set_zoom(1.0);
            r.set_pan_x(0.0);
            r.set_pan_y(0.0);
            r.set_faixas(modelo([]));
            r.set_faixa_atual(0);
            r.set_leg_atraso("0,0 s".into());
        });
        self.video = Some(video::VideoPlayer::open(&m.path, inicio, 0, self.audio.comum.clone()));
        if inicio > 0.0 {
            let i = self.ui().global::<Ph>().get_clock_counter_clockwise();
            self.avisar(&i, &format!("Continuando de {}", fmt_time(inicio)));
        }
        let cam = m.path.clone();
        fora(
            move || {
                let p = Path::new(&cam);
                (legendas::vizinhas(p), legendas::embutidas(p), mf::faixas_audio(&cam), cam)
            },
            |s, (viz, emb, faixas, cam)| {
                if s.current().is_none_or(|m| m.path != cam) {
                    return;
                }
                let padrao = faixas.iter().position(|f| f.padrao).unwrap_or(0);
                s.rep_ui(|r| {
                    r.set_faixas(modelo(faixas.iter().map(|f| f.nome.clone())));
                    r.set_faixa_atual(padrao as i32);
                });
                s.x.faixas = faixas;
                let mut op: Vec<OpLegenda> = viz.into_iter().map(OpLegenda::Arquivo).collect();
                let arquivos = op.len();
                op.extend(emb.iter().map(|e| OpLegenda::Embutida(e.id)));
                // Legenda já escolhida enquanto a lista era montada tem prioridade.
                op.splice(0..0, s.x.leg_opcoes.drain(..));
                s.x.leg_opcoes = op;
                s.mostrar_opcoes_legenda(&emb);
                let atual = s.ui().global::<Rep>().get_legenda_atual();
                if atual == 0 && arquivos > 0 {
                    s.escolher_legenda(1);
                }
            },
        );
    }

    fn mostrar_opcoes_legenda(&mut self, emb: &[legendas::Embutida]) {
        let nomes: Vec<String> = self
            .x
            .leg_opcoes
            .iter()
            .map(|o| match o {
                OpLegenda::Arquivo(p) => p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
                OpLegenda::Embutida(id) => emb.iter().find(|e| e.id == *id).map(|e| e.nome.clone()).unwrap_or_else(|| "Legenda do vídeo".into()),
            })
            .collect();
        self.rep_ui(|r| r.set_legendas(modelo(["Nenhuma".to_string()].into_iter().chain(nomes))));
    }

    /// Chamado a cada passo do relógio de quadros: liga o som quando o vídeo abriu.
    pub fn cuidar_do_video(&mut self) {
        let Some(v) = &self.video else { return };
        if self.x.som_do_video || !v.shared.abriu.load(Ordering::Relaxed) {
            return;
        }
        self.x.som_do_video = true;
        let Some(m) = self.current().cloned() else { return };
        let dur = v.shared.duration();
        self.audio.play_video(&m.path, self.x.inicio, None, dur);
        if self.playing {
            self.audio.resume();
        }
    }

    fn trocar_faixa(&mut self, i: usize) {
        let (Some(f), Some(m), Some(v)) = (self.x.faixas.get(i), self.current().cloned(), &self.video) else { return };
        let (ind, pos, dur) = (f.indice, self.position(), v.shared.duration());
        self.audio.play_video(&m.path, pos, Some(ind), dur);
        self.rep_ui(|r| r.set_faixa_atual(i as i32));
    }

    fn girar(&mut self) {
        if let Some(v) = &self.video {
            self.x.giro = (self.x.giro + 90) % 360;
            v.girar(self.x.giro);
        }
    }

    /// Guarda onde o vídeo parou.
    pub fn marcar_parada(&mut self) {
        if self.video.is_none() || !self.x.som_do_video {
            return;
        }
        let (pos, dur) = (self.position(), self.duration);
        self.x.paradas.marcar(&self.x.video_cam, pos, dur);
        store::save_paradas(&self.x.paradas);
        self.x.parada_em = std::time::Instant::now();
    }

    pub fn marcar_de_vez_em_quando(&mut self) {
        if self.playing && self.x.parada_em.elapsed() > Duration::from_secs(10) {
            self.marcar_parada();
        }
    }

    // ------------------------------------------------------------ legendas

    fn limpar_legenda(&mut self) {
        self.x.leg_vez += 1;
        self.x.leg_parar.store(true, Ordering::Relaxed);
        self.x.leg_parar = Arc::default();
        self.x.leg_falas.clear();
        self.x.leg_opcoes.clear();
        self.x.leg_vista = Default::default();
        self.rep_ui(|r| {
            r.set_legendas(modelo(["Nenhuma".to_string()]));
            r.set_legenda_atual(0);
            r.set_leg_texto("".into());
            r.set_leg_topo("".into());
            r.set_leg_lendo(false);
        });
    }

    pub fn escolher_legenda(&mut self, i: usize) {
        self.x.leg_vez += 1;
        self.x.leg_parar.store(true, Ordering::Relaxed);
        self.x.leg_parar = Arc::default();
        self.x.leg_falas.clear();
        self.rep_ui(|r| {
            r.set_legenda_atual(i as i32);
            r.set_leg_lendo(i > 0);
        });
        self.mostrar_legenda();
        let Some(op) = i.checked_sub(1).and_then(|i| self.x.leg_opcoes.get(i)).cloned() else {
            self.rep_ui(|r| r.set_leg_lendo(false));
            return;
        };
        let Some(m) = self.current().cloned() else { return };
        let (vez, parar) = (self.x.leg_vez, self.x.leg_parar.clone());
        fora(
            move || match op {
                OpLegenda::Arquivo(p) => legendas::ler_arquivo(&p),
                OpLegenda::Embutida(id) => legendas::ler_embutida(Path::new(&m.path), id, &parar),
            },
            move |s, r| {
                if s.x.leg_vez != vez {
                    return;
                }
                s.rep_ui(|r| r.set_leg_lendo(false));
                match r {
                    Ok(f) => s.x.leg_falas = f,
                    Err(e) => {
                        s.rep_ui(|r| r.set_legenda_atual(0));
                        s.avisar_erro(&format!("Legenda não aberta: {e}"));
                    }
                }
                s.mostrar_legenda();
            },
        );
    }

    /// Arquivo escolhido à mão (ou arrastado para a janela).
    pub fn abrir_legenda(&mut self, p: PathBuf) {
        if self.video.is_none() {
            self.avisar_erro("Abra um vídeo antes de escolher a legenda");
            return;
        }
        let i = self.x.leg_opcoes.iter().position(|o| matches!(o, OpLegenda::Arquivo(a) if *a == p)).unwrap_or_else(|| {
            self.x.leg_opcoes.insert(0, OpLegenda::Arquivo(p.clone()));
            0
        });
        let emb = self.current().map(|m| legendas::embutidas(Path::new(&m.path))).unwrap_or_default();
        self.mostrar_opcoes_legenda(&emb);
        self.settings.leg_ligada = true;
        self.rep_ui(|r| r.set_leg_ligada(true));
        self.escolher_legenda(i + 1);
    }

    pub fn mostrar_legenda(&mut self) {
        let v = if self.x.leg_falas.is_empty() { Default::default() } else { legendas::em(&self.x.leg_falas, self.position() - self.x.leg_atraso) };
        if v != self.x.leg_vista {
            self.rep_ui(|r| {
                r.set_leg_texto(v.0.clone().into());
                r.set_leg_topo(v.1.clone().into());
            });
            self.x.leg_vista = v;
        }
    }

    fn atrasar_legenda(&mut self, d: f64) {
        let v = if d == 0.0 { 0.0 } else { (((self.x.leg_atraso + d) * 10.0).round() / 10.0).clamp(-600.0, 600.0) };
        self.x.leg_atraso = v;
        let t = format!("{}{:.1} s", if v > 0.0 { "+" } else { "" }, v).replace('.', ",").replace('-', "−");
        self.rep_ui(|r| r.set_leg_atraso(t.clone().into()));
        if !self.ui().global::<Rep>().get_painel() {
            let i = self.ui().global::<Ph>().get_subtitles();
            self.avisar(&i, &format!("Legenda: {t}"));
        }
        self.mostrar_legenda();
    }

    // ------------------------------------------------------------ miniplayer

    fn alternar_mini(&mut self) {
        use slint::winit_030::WinitWindowAccessor;
        let ui = self.ui();
        let w = ui.window();
        let r = ui.global::<Rep>();
        if !r.get_mini() {
            if ui.get_fullscreen() {
                ui.set_fullscreen(false);
                w.set_fullscreen(false);
            }
            let max = w.is_maximized();
            if max {
                w.set_maximized(false);
            }
            self.x.normal = Some((w.size(), w.position(), max));
            r.set_painel(false);
            r.set_mini(true);
            let video = self.video.is_some();
            let weak = ui.as_weak();
            // Só depois de a janela saber que o tamanho mínimo diminuiu.
            Timer::single_shot(Duration::from_millis(60), move || {
                let Some(ui) = weak.upgrade() else { return };
                let w = ui.window();
                let (lw, lh) = if video { (400.0, 256.0) } else { (380.0, 150.0) };
                w.set_size(slint::LogicalSize::new(lw, lh));
                let f = w.scale_factor();
                let canto = w
                    .with_winit_window(|w| {
                        w.current_monitor().map(|m| {
                            let (p, t) = (m.position(), m.size());
                            (p.x + t.width as i32, p.y + t.height as i32)
                        })
                    })
                    .flatten();
                if let Some((x, y)) = canto {
                    w.set_position(slint::PhysicalPosition::new(x - ((lw + 24.0) * f) as i32, y - ((lh + 96.0) * f) as i32));
                }
            });
        } else {
            r.set_mini(false);
            let normal = self.x.normal.take();
            let weak = ui.as_weak();
            Timer::single_shot(Duration::from_millis(60), move || {
                let (Some(ui), Some((t, p, max))) = (weak.upgrade(), normal) else { return };
                ui.window().set_size(t);
                ui.window().set_position(p);
                ui.window().set_maximized(max);
                ui.invoke_focar();
            });
        }
    }

    // ------------------------------------------------------------ transmitir

    fn hwnd(&self) -> Option<isize> {
        janela_nativa(&self.ui())
    }

    fn transmitir(&mut self) {
        let Some(m) = self.current().cloned() else { return };
        if cd::caminho(&m.path).is_some() {
            self.avisar_erro("Faixas de CD não podem ser transmitidas; copie o CD antes");
            return;
        }
        let Some(h) = self.hwnd() else { return };
        let t = self.ui().window().size();
        let av = Arc::new(|e: transmitir::Evento| {
            let _ = slint::invoke_from_event_loop(move || with_state(|s| s.evento_transmissao(e)));
        });
        match transmitir::Transmissor::escolher(h, (t.width as f32 - 200.0, t.height as f32 - 160.0), &m.path, self.position(), m.video, av) {
            Ok(t) => self.x.transmissor = Some(t),
            Err(e) => self.avisar_erro(&format!("Não deu para abrir a lista de aparelhos: {e}")),
        }
    }

    fn evento_transmissao(&mut self, e: transmitir::Evento) {
        match e {
            transmitir::Evento::Ligou(n) => {
                // O som sai no aparelho: aqui fica parado.
                self.audio.pause();
                self.playing = true;
                self.ui().set_playing(true);
                self.rep_ui(|r| r.set_transmitindo(n.clone().into()));
                self.avisar_ok(&format!("Transmitindo para {n}"));
            }
            transmitir::Evento::Falhou(m) => {
                self.x.transmissor = None;
                self.avisar_erro(&format!("Não deu para transmitir: {m}"));
            }
            transmitir::Evento::Caiu => self.parar_transmissao(),
            transmitir::Evento::Terminou => {
                self.parar_transmissao();
                self.next(true);
            }
        }
    }

    /// Volta a tocar aqui (pausado) do ponto em que o aparelho estava.
    pub fn parar_transmissao(&mut self) {
        let Some(t) = self.x.transmissor.take() else { return };
        let pos = t.posicao();
        let ligado = t.ligado();
        drop(t);
        self.rep_ui(|r| r.set_transmitindo("".into()));
        if ligado {
            self.playing = false;
            self.ui().set_playing(false);
            if let Some(p) = pos {
                self.seek(p);
            }
        }
    }

    // ------------------------------------------------------------ itens

    pub fn item_da_lista(&self, lista: i32, i: usize) -> Option<Media> {
        match lista {
            0 => self.song_view.get(i).map(|&t| (&self.tracks[t]).into()),
            1 => self.detail.get(i).cloned(),
            2 => self.queue.get(i).cloned(),
            3 => self.video_view.get(i).map(|&v| (&self.videos[v]).into()),
            5 => self.recent.get(i).cloned(),
            _ => None,
        }
    }

    fn abrir_menu(&mut self, lista: i32, i: usize) -> i32 {
        let ui = self.ui();
        let p = ui.global::<Ph>();
        let mut v: Vec<ItemMenu> = Vec::new();
        let mut por = |id: i32, icone: SharedString, t: &str| v.push(ItemMenu { id, icone, texto: t.into() });
        self.menu = (lista, i);
        por(1, p.get_play(), "Reproduzir");
        if lista == 4 {
            por(4, p.get_list_plus(), "Adicionar à fila");
            por(12, p.get_pencil_simple(), "Renomear");
            por(13, p.get_export(), "Exportar");
            por(14, p.get_trash(), "Excluir playlist");
        } else {
            let m = self.item_da_lista(lista, i);
            let arquivo = m.as_ref().is_some_and(|m| cd::caminho(&m.path).is_none());
            if lista != 2 {
                por(2, p.get_queue(), "Reproduzir a seguir");
                por(4, p.get_list_plus(), "Adicionar à fila");
            }
            if arquivo {
                por(3, p.get_playlist(), "Adicionar a uma playlist");
                if m.as_ref().is_some_and(|m| !m.video) {
                    por(5, p.get_pencil_simple(), "Editar informações");
                }
                por(6, p.get_info(), "Propriedades");
                por(7, p.get_folder_open(), "Mostrar na pasta");
            }
            let n = if lista == 2 { self.queue.len() } else { self.detail.len() };
            if lista == 2 || (lista == 1 && self.detail_playlist.is_some()) {
                if i > 0 {
                    por(8, p.get_arrow_up(), "Mover para cima");
                }
                if i + 1 < n {
                    por(9, p.get_arrow_down(), "Mover para baixo");
                }
                por(10, p.get_x(), if lista == 2 { "Tirar da fila" } else { "Tirar da playlist" });
            }
            if matches!(lista, 0 | 3) || (lista == 1 && self.detail_playlist.is_none()) {
                por(11, p.get_eye_slash(), "Tirar da biblioteca");
            }
        }
        let n = v.len() as i32;
        ui.global::<Item>().set_menu(ModelRc::new(VecModel::from(v)));
        n
    }

    fn escolher_menu(&mut self, id: i32) {
        let (lista, i) = self.menu;
        if lista == 4 {
            if i >= self.playlists.len() {
                return;
            }
            match id {
                1 => {
                    let v = self.playlist_media(i);
                    self.set_queue(v, 0, false);
                }
                4 => {
                    let v = self.playlist_media(i);
                    self.enqueue(v, false);
                }
                12 | 14 => {
                    self.x.renomeando = Some(i);
                    let ui = self.ui();
                    let it = ui.global::<Item>();
                    it.set_nome(self.playlists[i].name.clone().into());
                    if id == 12 { it.set_renomear(true) } else { it.set_excluir(true) }
                }
                _ => {}
            }
            return;
        }
        let Some(m) = self.item_da_lista(lista, i) else { return };
        match id {
            1 => match lista {
                2 => {
                    self.cur = Some(i);
                    self.start_current();
                }
                0 | 1 => {
                    let v = self.list(lista);
                    self.set_queue(v, i, false);
                }
                _ => self.set_queue(vec![m], 0, false),
            },
            2 => self.a_seguir(m),
            4 => {
                self.enqueue(vec![m], false);
                self.avisar_ok("Adicionado à fila");
            }
            5 => self.editar(&m.path),
            6 => {
                let (p, v) = (m.path.clone(), m.video);
                fora(
                    move || etiquetas::propriedades(Path::new(&p), v),
                    |s, v| {
                        let v: Vec<Prop> = v.into_iter().map(|(a, b)| Prop { nome: a.into(), valor: b.into() }).collect();
                        let ui = s.ui();
                        ui.global::<Item>().set_propriedades(ModelRc::new(VecModel::from(v)));
                        ui.global::<Item>().set_ver_propriedades(true);
                    },
                );
            }
            7 => {
                let p = m.path.clone();
                fora(move || shell::mostrar_na_pasta(Path::new(&p)), |s, r| if let Err(e) = r { s.avisar_erro(&e) });
            }
            8 => self.mover(lista, i, i.saturating_sub(1)),
            9 => self.mover(lista, i, i + 1),
            10 => self.tirar(lista, i),
            11 => {
                self.settings.ocultos.push(m.path.clone());
                store::save_settings(&self.settings);
                self.tracks.retain(|t| t.path != m.path);
                self.videos.retain(|t| t.path != m.path);
                self.detail.retain(|t| t.path != m.path);
                library::save_index(&library::Index { versao: library::VERSAO, tracks: self.tracks.clone(), videos: self.videos.clone() });
                self.rebuild_library();
                let linhas = self.rows(&self.detail);
                self.ui().set_detail_songs(linhas);
                self.ui().set_ocultos(self.settings.ocultos.len() as i32);
                self.avisar_ok("Tirado da biblioteca; o arquivo continua no disco");
            }
            _ => {}
        }
    }

    fn a_seguir(&mut self, m: Media) {
        let Some(c) = self.cur else {
            self.enqueue(vec![m], true);
            return;
        };
        if let Some(u) = &mut self.unshuffled {
            let atual = &self.queue[c].path;
            let i = u.iter().position(|x| x.path == *atual).map(|i| i + 1).unwrap_or(u.len());
            u.insert(i, m.clone());
        }
        self.queue.insert(c + 1, m);
        self.push_queue();
        self.avisar_ok("Vai tocar a seguir");
    }

    pub fn mover(&mut self, lista: i32, de: usize, para: usize) {
        if lista == 2 {
            if de >= self.queue.len() || para >= self.queue.len() {
                return;
            }
            mover_item(&mut self.queue, de, para);
            self.cur = self.cur.map(|c| novo_indice(c, de, para));
            // A ordem escolhida à mão passa a valer; não faz sentido "desembaralhar" depois.
            self.unshuffled = None;
            self.push_queue();
        } else if let (1, Some(pi)) = (lista, self.detail_playlist) {
            let (Some(&a), Some(&b)) = (self.detail_pos.get(de), self.detail_pos.get(para)) else { return };
            if let Some(pl) = self.playlists.get_mut(pi) {
                mover_item(&mut pl.paths, a, b);
                store::save_playlists(&self.playlists);
                self.open_playlist(pi);
            }
        }
    }

    fn renomear(&mut self) {
        let ui = self.ui();
        let it = ui.global::<Item>();
        let nome = it.get_nome().trim().to_string();
        let i = self.x.renomeando.take();
        it.set_renomear(false);
        let Some(p) = i.and_then(|i| self.playlists.get_mut(i)) else { return };
        if nome.is_empty() {
            return;
        }
        p.name = nome.clone();
        store::save_playlists(&self.playlists);
        self.push_playlists();
        if self.detail_kind == 2 && self.detail_playlist == i {
            ui.set_detail_title(nome.into());
        }
    }

    fn excluir_playlist(&mut self) {
        let i = self.x.renomeando.take();
        let Some(i) = i.filter(|i| *i < self.playlists.len()) else { return };
        self.playlists.remove(i);
        self.detail_playlist = None;
        store::save_playlists(&self.playlists);
        self.push_playlists();
        self.ui().set_page(4);
    }

    fn importar(&mut self, arquivos: Vec<PathBuf>) {
        for p in arquivos {
            match listas::ler_arquivo(&p) {
                Ok(l) if l.itens.is_empty() => self.avisar_erro("Não há nenhum arquivo nesta playlist"),
                Ok(l) => {
                    let faltam = l.itens.iter().filter(|p| !p.exists()).count();
                    let mut nome = l.nome.clone();
                    let mut k = 2;
                    while self.playlists.iter().any(|p| p.name == nome) {
                        nome = format!("{} ({k})", l.nome);
                        k += 1;
                    }
                    let n = l.itens.len();
                    let paths = l.itens.iter().map(|p| p.to_string_lossy().into_owned()).collect();
                    self.playlists.push(Playlist { name: nome.clone(), paths });
                    store::save_playlists(&self.playlists);
                    self.push_playlists();
                    let mut t = format!("\"{nome}\" importada com {n} {}", if n == 1 { "item" } else { "itens" });
                    if faltam > 0 {
                        t += &format!("; {faltam} fora do disco");
                    }
                    if l.ignorados > 0 {
                        t += &format!("; endereços de internet ignorados: {}", l.ignorados);
                    }
                    self.avisar_ok(&t);
                }
                Err(e) => self.avisar_erro(&format!("Playlist não aberta: {e}")),
            }
        }
    }

    fn exportar(&mut self, i: usize, destino: &Path) {
        let Some(pl) = self.playlists.get(i).cloned() else { return };
        let itens: Vec<listas::Item> = pl
            .paths
            .iter()
            .map(|p| {
                let (t, s) = match (self.track_by_path(p), self.videos.iter().find(|v| v.path == *p)) {
                    (Some(t), _) if !t.artist.is_empty() => (format!("{} - {}", t.artist, t.title), t.duration),
                    (Some(t), _) => (t.title.clone(), t.duration),
                    (_, Some(v)) => (v.title.clone(), v.duration),
                    _ => (Path::new(p).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(), 0.0),
                };
                listas::Item { caminho: p.clone(), titulo: t, segundos: s }
            })
            .collect();
        match listas::gravar(destino, &pl.name, &itens) {
            Ok(()) => self.avisar_ok("Playlist exportada"),
            Err(e) => self.avisar_erro(&format!("Não deu para exportar: {e}")),
        }
    }

    // ------------------------------------------------------------ editar informações

    fn mostrar_capa(&self, b: Option<&[u8]>) {
        let img = b.and_then(|b| image::load_from_memory(b).ok()).map(|i| i.thumbnail(168, 168).to_rgba8());
        let ui = self.ui();
        let it = ui.global::<Item>();
        it.set_tem_capa(img.is_some());
        it.set_capa(img.map(|i| Image::from_rgba8(video::Quadro::clone_from_slice(i.as_raw(), i.width(), i.height()))).unwrap_or_default());
    }

    fn editar(&mut self, p: &str) {
        match etiquetas::ler(Path::new(p)) {
            Ok((i, capa)) => {
                self.x.editando = p.to_string();
                self.x.capa = Capa::Manter;
                self.mostrar_capa(capa.as_deref());
                let ui = self.ui();
                let it = ui.global::<Item>();
                let nome = Path::new(p).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                it.set_arquivo(nome.into());
                it.set_titulo(i.titulo.into());
                it.set_artista(i.artista.into());
                it.set_artista_album(i.artista_album.into());
                it.set_album(i.album.into());
                it.set_genero(i.genero.into());
                it.set_ano(i.ano.into());
                it.set_faixa(i.faixa.into());
                it.set_erro("".into());
                it.set_editar(true);
            }
            Err(e) => self.avisar_erro(&format!("Sem edição: {e}")),
        }
    }

    fn trocar_capa(&mut self, p: &Path) {
        let r = std::fs::read(p).map_err(|e| e.to_string()).and_then(|b| {
            let c = Capa::Nova(b);
            etiquetas::conferir(&Info { capa: c.clone(), ..Default::default() }).map(|()| c)
        });
        match r {
            Ok(c) => {
                if let Capa::Nova(b) = &c {
                    self.mostrar_capa(Some(b));
                }
                self.x.capa = c;
                self.ui().global::<Item>().set_erro("".into());
            }
            Err(e) => self.ui().global::<Item>().set_erro(e.into()),
        }
    }

    fn salvar_info(&mut self) {
        let ui = self.ui();
        let it = ui.global::<Item>();
        let info = Info {
            titulo: it.get_titulo().into(),
            artista: it.get_artista().into(),
            artista_album: it.get_artista_album().into(),
            album: it.get_album().into(),
            genero: it.get_genero().into(),
            ano: it.get_ano().into(),
            faixa: it.get_faixa().into(),
            capa: self.x.capa.clone(),
        };
        if let Err(e) = etiquetas::conferir(&info) {
            it.set_erro(e.into());
            return;
        }
        it.set_erro("Gravando…".into());
        let p = self.x.editando.clone();
        fora(
            move || {
                let r = etiquetas::gravar(Path::new(&p), &info);
                let t = r.is_ok().then(|| library::read_track_novo(Path::new(&p)));
                (p, r, t)
            },
            |s, (p, r, t)| {
                let ui = s.ui();
                if let Err(e) = r {
                    ui.global::<Item>().set_erro(e.into());
                    return;
                }
                ui.global::<Item>().set_editar(false);
                let Some(mut t) = t else { return };
                if let Some(v) = s.tracks.iter_mut().find(|x| x.path == p) {
                    t.added = v.added;
                    *v = t.clone();
                    library::save_index(&library::Index { versao: library::VERSAO, tracks: s.tracks.clone(), videos: s.videos.clone() });
                }
                if let Some(c) = &t.cover {
                    s.images.remove(c);
                    s.requested.remove(c);
                }
                let m: Media = (&t).into();
                for x in s.queue.iter_mut().chain(s.detail.iter_mut()).chain(s.unshuffled.iter_mut().flatten()) {
                    if x.path == p {
                        *x = m.clone();
                    }
                }
                s.rebuild_library();
                let linhas = s.rows(&s.detail);
                ui.set_detail_songs(linhas);
                s.push_now_playing();
                s.push_queue();
                s.push_recent();
                s.smtc_path = "\0".into();
                s.avisar_ok("Informações gravadas");
            },
        );
    }

    // ------------------------------------------------------------ CD

    pub fn procurar_leitores(&mut self) {
        fora(cd::unidades, |s, v| {
            if v == s.x.leitores {
                return;
            }
            let ui = s.ui();
            let it = ui.global::<Item>();
            it.set_tem_leitor(!v.is_empty());
            it.set_leitores(modelo(v.iter().map(|c| format!("Unidade {c}:"))));
            it.set_leitor(0);
            s.x.leitores = v;
            s.ler_cd();
        });
    }

    fn ler_cd(&mut self) {
        let ui = self.ui();
        let it = ui.global::<Item>();
        let letra = self.x.leitores.get(it.get_leitor().max(0) as usize).copied();
        self.x.cd_letra = letra;
        self.x.cd.clear();
        self.x.cd_marcadas.clear();
        self.mostrar_cd();
        let Some(l) = letra else { return };
        it.set_cd_lendo(true);
        it.set_cd_situacao("".into());
        fora(
            move || cd::faixas(l),
            move |s, r| {
                let ui = s.ui();
                let it = ui.global::<Item>();
                it.set_cd_lendo(false);
                if s.x.cd_letra != Some(l) {
                    return;
                }
                match r {
                    Ok(v) if v.is_empty() => it.set_cd_aviso("Este disco não tem faixas de música.".into()),
                    Ok(v) => {
                        s.x.cd_marcadas = vec![true; v.len()];
                        s.x.cd = v;
                        if it.get_cd_album().is_empty() {
                            it.set_cd_album("CD de áudio".into());
                        }
                    }
                    Err(_) => it.set_cd_aviso("Não há disco no leitor, ou ele ainda está carregando. Coloque um CD de áudio e use \"Ler o disco\".".into()),
                }
                s.mostrar_cd();
            },
        );
    }

    pub fn mostrar_cd(&self) {
        let ui = self.ui();
        let it = ui.global::<Item>();
        let tocando = self.current().and_then(|m| cd::caminho(&m.path));
        let v: Vec<FaixaDisco> = self
            .x
            .cd
            .iter()
            .zip(&self.x.cd_marcadas)
            .map(|(f, m)| FaixaDisco {
                numero: f.numero as i32,
                titulo: format!("Faixa {}", f.numero).into(),
                duracao: fmt_time(f.duracao()).into(),
                marcada: *m,
                tocando: tocando.is_some_and(|(u, n)| Some(u) == self.x.cd_letra && n == f.numero),
            })
            .collect();
        it.set_cd(ModelRc::new(VecModel::from(v)));
        it.set_cd_marcadas(self.x.cd_marcadas.iter().filter(|m| **m).count() as i32);
        let pasta = cd::pasta_padrao(&self.settings.music_folders).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        it.set_cd_pasta(pasta.into());
    }

    fn tocar_cd(&mut self, i: usize) {
        let Some(l) = self.x.cd_letra else { return };
        let album = self.ui().global::<Item>().get_cd_album().to_string();
        let artista = self.ui().global::<Item>().get_cd_artista().to_string();
        let v: Vec<Media> = self
            .x
            .cd
            .iter()
            .map(|f| Media {
                path: cd::endereco(l, f.numero),
                title: format!("Faixa {}", f.numero),
                artist: artista.clone(),
                album: album.clone(),
                genre: String::new(),
                duration: f.duracao(),
                cover: None,
                video: false,
            })
            .collect();
        self.set_queue(v, i, false);
        self.mostrar_cd();
    }

    fn copiar_cd(&mut self) {
        let ui = self.ui();
        let it = ui.global::<Item>();
        if it.get_cd_copiando() {
            return;
        }
        let Some(pasta) = cd::pasta_padrao(&self.settings.music_folders) else {
            self.avisar_erro("Adicione uma pasta de música em Configurações para guardar a cópia");
            return;
        };
        let Some(unidade) = self.x.cd_letra else { return };
        let formato = Formato::TODOS[it.get_cd_formato().clamp(0, 4) as usize];
        self.settings.copia_formato = it.get_cd_formato();
        let album = it.get_cd_album().trim().to_string();
        let c = cd::Copia {
            unidade,
            numeros: self.x.cd.iter().zip(&self.x.cd_marcadas).filter(|x| *x.1).map(|x| x.0.numero).collect(),
            album: if album.is_empty() { "CD de áudio".into() } else { album },
            artista: it.get_cd_artista().trim().to_string(),
            pasta,
            formato,
            kbps: 192,
        };
        // Tocar e copiar ao mesmo tempo faz o leitor pular de um lado para o outro.
        if self.current().is_some_and(|m| cd::caminho(&m.path).is_some()) {
            self.stop_all();
            self.playing = false;
            self.push_now_playing();
        }
        self.x.cd_parar = Arc::default();
        let parar = self.x.cd_parar.clone();
        it.set_cd_copiando(true);
        it.set_cd_progresso(0.0);
        it.set_cd_situacao("Começando…".into());
        fora(
            move || {
                let mut ultimo = -1i32;
                cd::copiar(&c, &parar, |i, n, f| {
                    let p = (f * 200.0) as i32;
                    if p != ultimo {
                        ultimo = p;
                        let _ = slint::invoke_from_event_loop(move || {
                            with_state(|s| {
                                let ui = s.ui();
                                ui.global::<Item>().set_cd_progresso(f);
                                ui.global::<Item>().set_cd_situacao(format!("Copiando {} de {n}", i + 1).into());
                            })
                        });
                    }
                })
            },
            |s, r| {
                let ui = s.ui();
                let it = ui.global::<Item>();
                it.set_cd_copiando(false);
                match r {
                    Ok(v) => {
                        it.set_cd_situacao(format!("{} copiadas", if v.len() == 1 { "1 faixa".into() } else { format!("{} faixas", v.len()) }).into());
                        s.avisar_ok("CD copiado para a biblioteca");
                        s.start_scan();
                    }
                    Err(e) if e == "cancelado" => {
                        it.set_cd_situacao("Cópia cancelada; as faixas já prontas ficaram".into());
                        s.start_scan();
                    }
                    Err(e) => {
                        it.set_cd_situacao("A cópia parou".into());
                        s.avisar_erro(&format!("Não deu para copiar: {e}"));
                    }
                }
            },
        );
    }
}

pub fn mover_item<T>(v: &mut Vec<T>, de: usize, para: usize) {
    if de < v.len() && para < v.len() {
        let x = v.remove(de);
        v.insert(para, x);
    }
}

/// Onde vai parar o item que estava em `c` quando o de `de` muda para `para`.
pub fn novo_indice(c: usize, de: usize, para: usize) -> usize {
    if c == de {
        para
    } else if de < c && c <= para {
        c - 1
    } else if para <= c && c < de {
        c + 1
    } else {
        c
    }
}

fn salvar_quadro() {
    let mut dados = None;
    with_state(|s| {
        if let (Some(q), Some(m)) = (&s.x.ultimo_quadro, s.current()) {
            dados = Some((q.clone(), etiquetas::nome_quadro(&m.title, s.position())));
        } else {
            s.avisar_erro("Abra um vídeo para guardar uma imagem dele");
        }
    });
    let Some((q, nome)) = dados else { return };
    let destino = escolher_arquivo("MP_TESTE_QUADRO", || {
        rfd::FileDialog::new().set_title("Salvar imagem").set_file_name(&nome).add_filter("PNG", &["png"]).add_filter("JPEG", &["jpg", "jpeg"]).save_file()
    });
    let Some(p) = destino else { return };
    fora(
        move || {
            let jpg = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg"));
            let img = image::RgbaImage::from_raw(q.width(), q.height(), q.as_bytes().to_vec()).ok_or("imagem vazia")?;
            let img = image::DynamicImage::ImageRgb8(image::DynamicImage::ImageRgba8(img).to_rgb8());
            let mut b = Vec::new();
            let c = &mut std::io::Cursor::new(&mut b);
            let r = if jpg { image::codecs::jpeg::JpegEncoder::new_with_quality(c, 95).encode_image(&img) } else { img.write_to(c, image::ImageFormat::Png) };
            r.map_err(|e| e.to_string())?;
            store::gravar_seguro(&p, &b).map_err(|e| e.to_string())
        },
        |s, r: Result<(), String>| match r {
            Ok(()) => s.avisar_ok("Imagem salva"),
            Err(e) => s.avisar_erro(&format!("Imagem não salva: {e}")),
        },
    );
}

fn exportar_playlist(i: i32) {
    let mut alvo = None;
    with_state(|s| {
        let i = usize::try_from(i).ok().or(s.detail_playlist);
        alvo = i.and_then(|i| s.playlists.get(i).map(|p| (i, p.name.clone())));
    });
    let Some((i, nome)) = alvo else { return };
    let p = escolher_arquivo("MP_TESTE_EXPORTAR", || {
        rfd::FileDialog::new()
            .set_title("Exportar playlist")
            .set_file_name(format!("{}.m3u8", cd::nome_arquivo(&nome)))
            .add_filter("Playlist M3U8", &["m3u8"])
            .add_filter("Playlist M3U", &["m3u"])
            .save_file()
    });
    if let Some(p) = p {
        with_state(|s| s.exportar(i, &p));
    }
}

/// Liga os botões do painel, dos menus e do CD.
pub fn ligar(ui: &App) {
    let r = ui.global::<Rep>();
    r.on_mudar_velocidade(|v| with_state(|s| s.mudar_velocidade(v as f64)));
    r.on_eq_ligar(|v| {
        with_state(|s| {
            s.settings.eq_ligado = v;
            s.mandar_eq();
        })
    });
    r.on_eq_escolher(|i| with_state(|s| s.eq_escolher(i as usize)));
    r.on_eq_faixa(|i, v| with_state(|s| s.eq_faixa(i as usize, v)));
    r.on_eq_pre_mudou(|v| {
        with_state(|s| {
            s.settings.eq_pre = v.round();
            s.mandar_eq();
        })
    });
    r.on_saida_escolhida(|i| with_state(|s| s.escolher_saida(i)));
    r.on_pular(|d| {
        with_state(|s| {
            if s.current().is_some() {
                let p = s.position() + d as f64;
                s.seek(p);
            }
        })
    });
    r.on_alternar_mini(|| with_state(|s| s.alternar_mini()));
    r.on_legenda_escolhida(|i| with_state(|s| s.escolher_legenda(i as usize)));
    r.on_legenda_abrir(|| {
        let p = escolher_arquivo("MP_TESTE_LEGENDA", || rfd::FileDialog::new().set_title("Escolher legenda").add_filter("Legendas", legendas::EXTS).pick_file());
        if let Some(p) = p {
            with_state(|s| s.abrir_legenda(p));
        }
    });
    r.on_leg_ligar(|v| {
        with_state(|s| {
            s.settings.leg_ligada = v;
            store::save_settings(&s.settings);
            if !s.ui().global::<Rep>().get_painel() {
                s.avisar_ok(if v { "Legendas ligadas" } else { "Legendas desligadas" });
            }
        })
    });
    r.on_leg_atrasar(|d| with_state(|s| s.atrasar_legenda(d as f64)));
    r.on_leg_estilo(|| {
        with_state(|s| {
            let ui = s.ui();
            let r = ui.global::<Rep>();
            (s.settings.leg_tamanho, s.settings.leg_cor, s.settings.leg_fundo) = (r.get_leg_tamanho(), r.get_leg_cor(), r.get_leg_fundo());
            store::save_settings(&s.settings);
        })
    });
    r.on_faixa_escolhida(|i| with_state(|s| s.trocar_faixa(i as usize)));
    r.on_ajuste_mudou(|| {
        with_state(|s| {
            s.settings.ajuste_video = s.ui().global::<Rep>().get_ajuste();
            store::save_settings(&s.settings);
        })
    });
    r.on_girar(|| with_state(|s| s.girar()));
    r.on_salvar_quadro(salvar_quadro);
    r.on_transmitir(|| with_state(|s| s.transmitir()));
    r.on_parar_transmissao(|| with_state(|s| s.parar_transmissao()));

    let it = ui.global::<Item>();
    it.on_abrir_menu(|l, i| {
        let mut n = 0;
        with_state(|s| n = s.abrir_menu(l, i as usize));
        n
    });
    it.on_escolher(|id| {
        // Exportar abre um diálogo do Windows: não pode ser com o estado preso.
        let mut alvo = None;
        with_state(|s| match id {
            13 => alvo = Some(s.menu.1 as i32),
            _ => s.escolher_menu(id),
        });
        if let Some(i) = alvo {
            exportar_playlist(i);
        }
    });
    it.on_da_playlist(|id| {
        with_state(|s| {
            if let Some(i) = s.detail_playlist {
                s.menu = (4, i);
                s.escolher_menu(id);
            }
        })
    });
    it.on_mover(|l, de, para| with_state(|s| s.mover(l, de as usize, para as usize)));
    it.on_salvar(|| with_state(|s| s.salvar_info()));
    it.on_trocar_capa(|| {
        let p = escolher_arquivo("MP_TESTE_CAPA", || rfd::FileDialog::new().set_title("Escolher capa").add_filter("Imagens", &["jpg", "jpeg", "png"]).pick_file());
        if let Some(p) = p {
            with_state(|s| s.trocar_capa(&p));
        }
    });
    it.on_tirar_capa(|| {
        with_state(|s| {
            s.x.capa = Capa::Tirar;
            s.mostrar_capa(None);
        })
    });
    it.on_renomeada(|| with_state(|s| s.renomear()));
    it.on_excluida(|| with_state(|s| s.excluir_playlist()));
    it.on_trocar_leitor(|| with_state(|s| s.ler_cd()));
    it.on_cd_atualizar(|| with_state(|s| s.ler_cd()));
    it.on_cd_tocar(|i| with_state(|s| s.tocar_cd(i as usize)));
    it.on_cd_marcar(|i| {
        with_state(|s| {
            if let Some(m) = s.x.cd_marcadas.get_mut(i as usize) {
                *m = !*m;
            }
            let n = s.x.cd_marcadas.iter().filter(|m| **m).count();
            s.ui().global::<Item>().set_cd_marcadas(n as i32);
        })
    });
    it.on_cd_copiar(|| with_state(|s| s.copiar_cd()));
    it.on_cd_cancelar(|| with_state(|s| s.x.cd_parar.store(true, Ordering::Relaxed)));

    ui.on_importar_playlist(|| {
        let v = if fluent::em_teste() {
            std::env::var_os("MP_TESTE_IMPORTAR").map(|p| vec![PathBuf::from(p)])
        } else {
            rfd::FileDialog::new().set_title("Importar playlist").add_filter("Playlists", listas::LER).pick_files()
        };
        if let Some(v) = v {
            with_state(|s| s.importar(v));
        }
    });
    ui.on_exportar_playlist(exportar_playlist);
    ui.on_continuar_mudou(|v| {
        with_state(|s| {
            s.settings.continuar_videos = v;
            store::save_settings(&s.settings);
        })
    });
    ui.on_restaurar_ocultos(|| {
        with_state(|s| {
            s.settings.ocultos.clear();
            store::save_settings(&s.settings);
            s.ui().set_ocultos(0);
            s.start_scan();
        })
    });
    ui.on_reordenar(|| {
        with_state(|s| {
            let ui = s.ui();
            s.settings.ordem = ui.get_ordem();
            s.settings.ordem_inversa = ui.get_ordem_inversa();
            s.settings.ordem_albuns = ui.get_ordem_albuns();
            s.settings.ordem_videos = ui.get_ordem_videos();
            s.genero = usize::try_from(ui.get_genero() - 1).ok().and_then(|i| s.generos.get(i).cloned());
            store::save_settings(&s.settings);
            s.rebuild_library();
            s.push_queue();
        })
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mover_na_fila_segue_a_faixa_atual() {
        for de in 0..5 {
            for para in 0..5 {
                let mut v: Vec<usize> = (0..5).collect();
                mover_item(&mut v, de, para);
                for c in 0..5 {
                    assert_eq!(v[novo_indice(c, de, para)], c, "{de}->{para}, {c}");
                }
            }
        }
    }

    #[test]
    fn texto_da_velocidade() {
        assert_eq!([0.25, 1.0, 1.5, 2.0].map(fmt_vel), ["0,25x", "1x", "1,5x", "2x"]);
    }

    /// Cria as mídias inventadas usadas nos prints (não roda sozinho):
    /// `MP_GERAR=pasta cargo test -p media-player gerar_midias -- --ignored`
    #[test]
    #[ignore]
    fn gerar_midias() {
        use crate::dsp::tests::seno;
        use crate::mf::sintetico;
        let Ok(d) = std::env::var("MP_GERAR") else { return };
        let d = PathBuf::from(d);
        let _ = std::fs::create_dir_all(&d);
        let capa = |a: [u8; 3], b: [u8; 3]| {
            let i = image::RgbImage::from_fn(300, 300, |x, y| image::Rgb(if (x as i32 - 150).pow(2) + (y as i32 - 150).pow(2) < 9000 { a } else { b }));
            let mut v = Vec::new();
            i.write_to(&mut std::io::Cursor::new(&mut v), image::ImageFormat::Png).unwrap();
            v
        };
        let azul = capa([240, 200, 120], [40, 70, 140]);
        let verm = capa([250, 230, 220], [170, 50, 60]);
        for (n, (t, ar, al, g, ano, c, f)) in [
            ("Manhã clara", "Trio Sintético", "Ondas", "Jazz", "2019", &azul, Formato::Flac),
            ("Ponte de madeira", "Trio Sintético", "Ondas", "Jazz", "2019", &azul, Formato::Flac),
            ("Rua molhada", "Trio Sintético", "Ondas", "Jazz", "2019", &azul, Formato::Aac),
            ("Alto contraste", "Os Testadores", "Vermelho", "Rock", "2023", &verm, Formato::Aac),
            ("Zero a cem", "Os Testadores", "Vermelho", "Rock", "2023", &verm, Formato::Aac),
            ("Bateria nova", "Os Testadores", "Vermelho", "Rock", "2023", &verm, Formato::Flac),
        ]
        .into_iter()
        .enumerate()
        {
            let p = d.join(format!("{:02} {t}.{}", n + 1, f.ext()));
            sintetico::som(&p, f, 44100, &seno(220.0 + 40.0 * n as f64, 44100, 14.0 + 9.0 * n as f64, 0.2)).unwrap();
            let info = Info {
                titulo: t.into(),
                artista: ar.into(),
                artista_album: ar.into(),
                album: al.into(),
                genero: g.into(),
                ano: ano.into(),
                faixa: format!("{}/3", n % 3 + 1),
                capa: Capa::Nova(c.clone()),
            };
            etiquetas::gravar(&p, &info).unwrap();
        }
        let cor = |i: u32, x: u32, y: u32| if (x + i * 4) % 640 < 60 { [250, 240, 200] } else { [(x / 4) as u8, (y / 2) as u8, 120] };
        let sons = [seno(330.0, 48000, 50.0, 0.2), seno(550.0, 48000, 50.0, 0.2)];
        sintetico::video(&d.join("Passeio de teste.mp4"), 640, 360, 15, 750, 0, &sons, cor).unwrap();
        std::fs::write(d.join("Passeio de teste.srt"), "1\n00:00:00,000 --> 00:00:25,000\nPrimeira fala da legenda,\ncom acentuação e duas linhas.\n\n2\n00:00:25,000 --> 00:00:49,000\nSegunda fala.\n").unwrap();
        sintetico::video(&d.join("Em pé.mp4"), 640, 360, 15, 60, 90, &[], cor).unwrap();
    }
}
