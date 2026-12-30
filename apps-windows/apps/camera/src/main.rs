#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Câmera: clone do app Câmera do Windows 11, sem telemetria, sem rede e sem IA.
//! Fotos (JPEG), vídeos (MP4) e documentos (JPEG ou PDF) vão para o "Rolo da Câmera" do usuário.

mod ajustes;
mod aparelho;
mod arquivos;
mod barras;
mod capture;
mod controles;
mod documento;
mod formats;
mod hdr;
mod movimento;
mod panorama;
mod papel;
mod pdf;
mod qr;
mod quadro;
mod recorder;
mod rolo;
mod sintetico;
mod video;

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ajustes::{LAPSOS, Settings};
use capture::{Ajustes, CamState, Cmd, Event, FormatPrefs, PROPORCOES, Pendente, Shared, ZOOM_DIGITAL, modo};
use controles::{CINTILACAO, Controle, EXPOSICAO, Guardado};
use formats::FormatKey;
use slint::{Image, Model, ModelRc, SharedPixelBuffer, SharedString, Timer, TimerMode, VecModel};

slint::include_modules!();

// ---------------------------------------------------------------- estado da interface

struct AppState {
    settings: Settings,
    tx: Sender<Cmd>,
    shared: Shared,
    links: Vec<String>,
    microfones: Vec<String>,
    camera_index: usize,
    last: Option<PathBuf>,
    pending_video_thumb: Option<SharedPixelBuffer<slint::Rgb8Pixel>>,
    countdown_timer: Timer,
    rec_timer: Timer,
    /// Tempo já gravado antes da última pausa e quando a gravação voltou a andar.
    rec_soma: Duration,
    rec_start: Option<Instant>,
    flash_timer: Timer,
    toast_timer: Timer,
    /// Segurar o disparo começa a sequência de fotos.
    segurar_timer: Timer,
    segurando: bool,
    /// Câmera cujos formatos estão nas listas de qualidade.
    formats_link: String,
    photo_choices: Vec<FormatKey>,
    video_choices: Vec<FormatKey>,
    controles: Vec<Controle>,
    controle_mandado: Instant,
    /// Tamanho do último quadro (para desenhar o contorno do código).
    frame_size: (u32, u32),
    /// Último código lido (texto e cantos).
    qr: Option<qr::Found>,
    qr_lost_timer: Timer,
    minimizada: bool,
    pendentes: Arc<AtomicUsize>,
}

impl AppState {
    /// Conta um arquivo sendo gravado fora da interface: o app só sai depois dele.
    fn trabalho(&self) -> Pendente {
        Pendente::novo(&self.pendentes)
    }

    fn mandar(&self, c: Cmd) {
        let _ = self.tx.send(c);
    }
}

thread_local! {
    static STATE: RefCell<Option<AppState>> = const { RefCell::new(None) };
    static UI: RefCell<Option<slint::Weak<App>>> = const { RefCell::new(None) };
}

fn com_estado<R>(f: impl FnOnce(&mut AppState) -> R) -> Option<R> {
    STATE.with(|s| s.borrow_mut().as_mut().map(f))
}

fn send(cmd: Cmd) {
    com_estado(|st| st.mandar(cmd));
}

/// Pasta onde tudo é salvo agora.
fn pasta() -> PathBuf {
    com_estado(|st| st.settings.pasta()).unwrap_or_else(arquivos::pasta_padrao)
}

fn novo_caminho(sufixo: &str, ext: &str) -> PathBuf {
    arquivos::novo_caminho(&pasta(), sufixo, ext)
}

/// Leva um aviso de qualquer thread para a interface.
fn evento(weak: &slint::Weak<App>, ev: Event) {
    let _ = weak.upgrade_in_event_loop(move |ui| handle_event(&ui, ev));
}

/// Aviso rápido. `erro` troca o ícone (ok ou alerta) e pinta o fundo vivo de vermelho.
fn show_toast(ui: &App, text: &str, erro: bool) {
    ui.set_toast(text.into());
    ui.set_toast_erro(erro);
    if erro {
        fluent::tema::evento(fluent::tema::Evento::Erro);
    }
    let weak = ui.as_weak();
    com_estado(|st| {
        st.toast_timer.start(TimerMode::SingleShot, Duration::from_millis(3500), move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_toast(SharedString::new());
            }
        })
    });
}

fn update_settings(f: impl FnOnce(&mut Settings)) {
    let r = com_estado(|st| {
        f(&mut st.settings);
        st.settings.gravar()
    });
    if let Some(Err(e)) = r {
        UI.with(|u| {
            if let Some(ui) = u.borrow().as_ref().and_then(|w| w.upgrade()) {
                show_toast(&ui, &format!("Os ajustes não foram gravados: {e}."), true);
            }
        });
    }
}

/// Repassa à captura o que vale a cada quadro.
fn aplicar_ajustes(ui: &App) {
    let m = ui.get_modo();
    com_estado(|st| {
        if let Ok(mut a) = st.shared.ajustes.lock() {
            *a = Ajustes {
                modo: m,
                zoom: st.settings.zoom,
                proporcao: st.settings.proporcao,
                estabilizar: st.settings.estabilizar,
            };
        }
        // Espelhar papel, código ou panorama só atrapalha a leitura.
        let espelha = st.settings.mirror && !modo::de_papel(m) && m != modo::PANORAMA;
        st.shared.mirror.store(espelha, Ordering::Relaxed);
        if let Ok(mut p) = st.shared.prefs.lock() {
            p.video_mode = modo::de_video(m);
        }
    });
}

fn textos(v: impl IntoIterator<Item = impl AsRef<str>>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(v.into_iter().map(|s| s.as_ref().into()).collect::<Vec<SharedString>>()))
}

fn set_last(ui: &App, path: PathBuf, thumb: Option<SharedPixelBuffer<slint::Rgb8Pixel>>) {
    ui.set_has_last(true);
    ui.set_last_is_video(arquivos::is_video(&path));
    match thumb {
        Some(t) => {
            ui.set_last_thumb(Image::from_rgb8(t));
            ui.set_has_last_thumb(true);
        }
        None => ui.set_has_last_thumb(false),
    }
    com_estado(|st| st.last = Some(path));
}

fn load_last_thumbnail(ui: &App) {
    let (weak, dir) = (ui.as_weak(), pasta());
    // Lê a pasta e gera a miniatura fora da thread da interface.
    std::thread::spawn(move || {
        let ultimo = arquivos::listar(&dir).into_iter().next();
        let mini = ultimo.as_deref().and_then(rolo::imagem_de).map(|q| capture::miniatura(&q));
        let _ = weak.upgrade_in_event_loop(move |ui| match ultimo {
            Some(p) => set_last(&ui, p, mini),
            None => {
                ui.set_has_last(false);
                com_estado(|st| st.last = None);
            }
        });
    });
}

// ---------------------------------------------------------------- avisos da captura

fn handle_event(ui: &App, ev: Event) {
    match ev {
        Event::Frame(buf) => {
            let size = (buf.width(), buf.height());
            ui.set_frame(Image::from_rgba8(buf));
            com_estado(|st| {
                st.frame_size = size;
                st.shared.frame_in_flight.store(false, Ordering::Release)
            });
        }
        Event::Formats(link, list, current) => {
            let photo = formats::photo_choices(&list);
            let video = formats::video_choices(&list);
            ui.set_photo_qualities(textos(photo.iter().map(formats::photo_label)));
            ui.set_video_qualities(textos(formats::video_labels(&video)));
            ui.set_format_detail(formats::detail(&current).into());
            com_estado(|st| {
                st.formats_link = link;
                st.photo_choices = photo;
                st.video_choices = video;
            });
            refresh_quality_indexes(ui);
        }
        Event::Controles(lista, zoom) => mostrar_controles(ui, lista, zoom),
        Event::Qr(found) => on_qr(ui, found),
        Event::Bordas(c) => {
            let papel = modo::de_papel(ui.get_modo());
            if let Some(c) = c.filter(|_| papel) {
                ui.set_bordas(ModelRc::new(VecModel::from(papel::pontos(&c, false))));
                ui.set_bordas_ok(true);
            } else {
                ui.set_bordas_ok(false);
            }
        }
        Event::Documento(q, c) => {
            if modo::de_papel(ui.get_modo()) {
                papel::abrir(ui, q, c);
            }
        }
        Event::Devices(list, index) => {
            ui.set_cameras(textos(list.iter().map(|(n, _)| n)));
            ui.set_camera_index(index as i32);
            let muda = com_estado(|st| {
                st.links = list.into_iter().map(|(_, l)| l).collect();
                st.camera_index = index;
                st.links.get(index).filter(|l| st.settings.camera.as_ref() != Some(l)).cloned()
            });
            if let Some(Some(l)) = muda {
                update_settings(|s| s.camera = Some(l));
            }
        }
        Event::Microfones(lista) => {
            ui.set_microfones(textos(
                ["Padrão do Windows", "Sem som"].into_iter().chain(lista.iter().map(|(n, _)| n.as_str())),
            ));
            let i = com_estado(|st| {
                st.microfones = lista.into_iter().map(|(_, id)| id).collect();
                let s = &st.settings;
                if s.sem_som {
                    1
                } else {
                    // Microfone desconectado: vale o padrão até ele voltar.
                    st.microfones.iter().position(|m| *m == s.microfone).map_or(0, |i| i as i32 + 2)
                }
            });
            ui.set_microfone_idx(i.unwrap_or(0));
        }
        Event::State(state) => mostrar_situacao(ui, state),
        Event::PhotoSaved(path, thumb) => {
            fluent::tema::evento(fluent::tema::Evento::Ok);
            set_last(ui, path, Some(thumb));
        }
        Event::PhotoFailed(msg) => show_toast(ui, &msg, true),
        Event::Aviso(msg) => show_toast(ui, &msg, true),
        Event::Hdr(v) => ui.set_hdr_andando(v),
        Event::HdrJuntando => {
            ui.set_hdr_andando(false);
            show_toast(ui, "Juntando as fotos do HDR…", false);
        }
        Event::Sequencia(n, fim) => {
            ui.set_sequencia(if fim { 0 } else { n as i32 });
            if fim {
                com_estado(|st| st.segurando = false);
                show_toast(ui, &if n == 1 { "1 foto salva.".into() } else { format!("{n} fotos salvas.") }, false);
            }
        }
        Event::RecordingStarted(thumb, audio) => {
            ui.set_recording_audio(audio);
            com_estado(|st| {
                st.pending_video_thumb = Some(thumb);
                // O relógio conta a partir do primeiro quadro gravado, não do clique.
                if st.rec_start.is_some() {
                    st.rec_start = Some(Instant::now());
                }
            });
        }
        Event::Lapso(n) => ui.set_lapso_quadros(n as i32),
        Event::RecordingFinished(path) => {
            stop_rec_ui(ui);
            fluent::tema::evento(fluent::tema::Evento::Ok);
            let thumb = com_estado(|st| st.pending_video_thumb.take()).flatten();
            set_last(ui, path, thumb);
        }
        Event::RecordingFailed(msg) => {
            stop_rec_ui(ui);
            com_estado(|st| st.pending_video_thumb = None);
            show_toast(ui, &msg, true);
        }
        Event::Panorama(n, aviso, faixa) => {
            if !ui.get_panorama_ativo() {
                return;
            }
            ui.set_panorama_pecas(n as i32);
            ui.set_panorama_aviso(aviso.unwrap_or("").into());
            if let Some(f) = faixa {
                ui.set_panorama_faixa(Image::from_rgb8(f));
            }
        }
    }
}

fn mostrar_situacao(ui: &App, state: CamState) {
    let (code, detail) = match state {
        CamState::Starting => (0, String::new()),
        CamState::Live => (1, String::new()),
        CamState::NoCamera => (2, String::new()),
        CamState::InUse => (3, String::new()),
        CamState::Denied => (4, String::new()),
        CamState::Failed(d) => (5, d),
        CamState::Suspensa => (6, String::new()),
    };
    let antes = ui.get_state();
    ui.set_state(code);
    // O fundo vivo avisa quando a câmera falha (uma vez por mudança de situação).
    if code != antes {
        match code {
            3..=5 => fluent::tema::evento(fluent::tema::Evento::Erro),
            2 => fluent::tema::evento(fluent::tema::Evento::Atencao),
            _ => {}
        }
    }
    ui.set_error_detail(detail.into());
    if code != 1 {
        cancel_countdown(ui);
        ui.set_panorama_ativo(false);
        ui.set_bordas_ok(false);
        ui.set_sequencia(0);
        if ui.get_recording() {
            stop_rec_ui(ui);
        }
    }
}

// ---------------------------------------------------------------- ajustes do aparelho

fn para_ui(c: &Controle) -> ControleUi {
    ControleUi {
        id: c.id.into(),
        nome: c.nome().into(),
        minimo: c.min as f32,
        maximo: c.max as f32,
        valor: c.valor as f32,
        texto: c.texto().into(),
        automatico: c.auto,
        tem_auto: c.tem_auto && c.tem_manual,
    }
}

fn mostrar_controles(ui: &App, lista: Vec<Controle>, zoom: f32) {
    let (cint, resto): (Vec<Controle>, Vec<Controle>) = lista.into_iter().partition(|c| c.id == CINTILACAO);
    ui.set_hdr_disponivel(
        resto.iter().any(|c| c.id == EXPOSICAO && c.tem_manual && hdr::exposicoes(c.valor, c.min, c.max, c.passo).is_some()),
    );
    let ops = cint.first().map(controles::opcoes_cintilacao).unwrap_or_default();
    ui.set_cintilacao_idx(cint.first().and_then(|c| ops.iter().position(|o| o.0 == c.valor)).map_or(-1, |i| i as i32));
    ui.set_cintilacao_opcoes(textos(ops.iter().map(|o| o.1)));
    ui.set_zoom_aparelho(zoom > 1.0);
    ui.set_zoom_max(if zoom > 1.0 { zoom } else { ZOOM_DIGITAL });
    // Muda linha a linha quando dá: trocar a lista inteira soltaria o controle que está sendo arrastado.
    let m = ui.get_controles();
    let novos: Vec<ControleUi> = resto.iter().map(para_ui).collect();
    if m.row_count() == novos.len() && m.iter().zip(&novos).all(|(a, b)| a.id == b.id) {
        for (i, n) in novos.into_iter().enumerate() {
            if m.row_data(i).as_ref() != Some(&n) {
                m.set_row_data(i, n);
            }
        }
    } else {
        ui.set_controles(ModelRc::new(VecModel::from(novos)));
    }
    com_estado(|st| st.controles = resto.into_iter().chain(cint).collect());
    mostrar_zoom(ui);
}

/// Manda um ajuste ao aparelho. Durante o arraste, no máximo dez vezes por segundo.
fn definir_controle(id: &str, valor: f32, automatico: bool, fim: bool) {
    let mandou = com_estado(|st| {
        let c = st.controles.iter().find(|c| c.id == id).cloned()?;
        if !fim && st.controle_mandado.elapsed() < Duration::from_millis(100) {
            return None;
        }
        st.controle_mandado = Instant::now();
        let g = Guardado { valor: c.ajustado(valor.round() as i32), auto: automatico && c.tem_auto };
        st.mandar(Cmd::Controle(id.into(), g));
        Some((st.links.get(st.camera_index).cloned()?, g))
    })
    .flatten();
    let Some((link, g)) = mandou.filter(|_| fim) else { return };
    update_settings(|s| {
        s.controles.entry(link).or_default().insert(id.into(), g);
    });
    guardar_controles_na_captura();
}

fn guardar_controles_na_captura() {
    com_estado(|st| {
        if let Ok(mut p) = st.shared.prefs.lock() {
            p.controles = st.settings.controles.clone();
        }
    });
}

fn mostrar_zoom(ui: &App) {
    let z = com_estado(|st| {
        st.settings.zoom = st.settings.zoom.clamp(1.0, ui.get_zoom_max().max(1.0));
        st.settings.zoom
    })
    .unwrap_or(1.0);
    ui.set_zoom(z);
    ui.set_zoom_texto(format!("{z:.1}×").replace('.', ",").into());
    aplicar_ajustes(ui);
}

/// `passos` de zoom (cada um aproxima 10%); 0 volta para 1×.
fn mudar_zoom(ui: &App, passos: f32) {
    let antes = ui.get_zoom();
    let z = if passos == 0.0 { 1.0 } else { antes * 1.1f32.powf(passos) };
    let z = if (z - 1.0).abs() < 0.05 { 1.0 } else { z.clamp(1.0, ui.get_zoom_max().max(1.0)) };
    update_settings(|s| s.zoom = z);
    mostrar_zoom(ui);
}

/// Posição da qualidade em uso (escolhida ou automática) nas duas listas.
fn refresh_quality_indexes(ui: &App) {
    let Some((pi, vi)) = com_estado(|st| {
        let prefs = st.settings.quality.get(&st.formats_link).copied().unwrap_or_default();
        let index = |choices: &[FormatKey], chosen| {
            formats::resolve(choices, chosen).and_then(|k| formats::index_of(choices, &k)).map(|i| i as i32).unwrap_or(-1)
        };
        (index(&st.photo_choices, prefs.photo), index(&st.video_choices, prefs.video))
    }) else {
        return;
    };
    ui.set_photo_quality_index(pi);
    ui.set_video_quality_index(vi);
}

/// Guarda a qualidade escolhida para a câmera atual e aplica sem reiniciar.
fn choose_quality(ui: &App, video: bool, index: usize) {
    let Some(Some((link, key))) = com_estado(|st| {
        let choices = if video { &st.video_choices } else { &st.photo_choices };
        choices.get(index).map(|k| (st.formats_link.clone(), *k))
    }) else {
        return;
    };
    update_settings(|s| {
        let e = s.quality.entry(link).or_default();
        if video { e.video = Some(key) } else { e.photo = Some(key) }
    });
    com_estado(|st| {
        if let Ok(mut p) = st.shared.prefs.lock() {
            p.by_camera = st.settings.quality.clone();
        }
        st.mandar(Cmd::ApplyFormat);
    });
    refresh_quality_indexes(ui);
}

// ---------------------------------------------------------------- códigos

/// Contorno do QR no espaço do quadro (já espelhado se a prévia estiver espelhada).
fn qr_outline(found: &qr::Found, size: (u32, u32), mirror: bool) -> String {
    let (w, h) = (size.0.max(1) as f32, size.1.max(1) as f32);
    let mut cmd = String::new();
    for (i, (x, y)) in found.corners.iter().enumerate() {
        let x = if mirror { 1.0 - x } else { *x };
        cmd.push_str(&format!("{} {:.1} {:.1} ", if i == 0 { "M" } else { "L" }, x * w, y * h));
    }
    cmd.push('Z');
    cmd
}

fn on_qr(ui: &App, found: Option<qr::Found>) {
    if ui.get_modo() != modo::CODIGOS {
        return;
    }
    let Some(found) = found else { return };
    // Código novo na tela: o fundo vivo confirma a leitura (não a cada quadro do mesmo código).
    if !ui.get_qr_card() || ui.get_qr_text().as_str() != found.text {
        fluent::tema::evento(fluent::tema::Evento::Ok);
    }
    let size = com_estado(|st| st.frame_size).unwrap_or((1, 1));
    ui.set_qr_outline(qr_outline(&found, size, ui.get_mirror()).into());
    ui.set_qr_view_width(size.0 as f32);
    ui.set_qr_view_height(size.1 as f32);
    ui.set_qr_detected(true);
    ui.set_qr_text(found.text.as_str().into());
    ui.set_qr_tipo(found.tipo.into());
    ui.set_qr_is_url(qr::is_web_url(&found.text));
    ui.set_qr_card(true);
    // O contorno some quando o código sai de vista; o cartão fica até ser fechado.
    let weak = ui.as_weak();
    com_estado(|st| {
        st.qr = Some(found);
        st.qr_lost_timer.start(TimerMode::SingleShot, Duration::from_millis(900), move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_qr_detected(false);
            }
        });
    });
}

/// Copia texto para a área de transferência do Windows (CF_UNICODETEXT).
fn copy_to_clipboard(text: &str) -> bool {
    // Em teste a área de transferência do dono não é tocada.
    if fluent::em_teste() {
        return true;
    }
    use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL};
    use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
    use windows::Win32::System::Ole::CF_UNICODETEXT;
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        if OpenClipboard(None).is_err() {
            return false;
        }
        let mut ok = false;
        if EmptyClipboard().is_ok()
            && let Ok(mem) = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2)
        {
            let dst = GlobalLock(mem) as *mut u16;
            if !dst.is_null() {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
                let _ = GlobalUnlock(mem);
                ok = SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(mem.0))).is_ok();
            }
            if !ok {
                let _ = GlobalFree(Some(HGLOBAL(mem.0)));
            }
        }
        let _ = CloseClipboard();
        ok
    }
}

// ---------------------------------------------------------------- modos e disparo

fn ocupado(ui: &App) -> bool {
    ui.get_recording() || ui.get_countdown() > 0 || ui.get_panorama_ativo() || ui.get_sequencia() > 0 || ui.get_hdr_andando()
}

fn set_mode(ui: &App, m: i32) {
    if ocupado(ui) || !(modo::FOTO..=modo::LAPSO).contains(&m) {
        return;
    }
    ui.set_modo(m);
    ui.set_bordas_ok(false);
    if m != modo::CODIGOS {
        ui.set_qr_card(false);
        ui.set_qr_detected(false);
        com_estado(|st| {
            st.qr = None;
            st.qr_lost_timer.stop();
        });
        update_settings(|s| {
            s.modo = Some(m);
            s.video_mode = m == modo::VIDEO;
        });
    }
    aplicar_ajustes(ui);
    send(Cmd::ApplyFormat);
}

fn cancel_countdown(ui: &App) {
    ui.set_countdown(0);
    com_estado(|st| st.countdown_timer.stop());
}

fn stop_rec_ui(ui: &App) {
    ui.set_recording(false);
    ui.set_pausado(false);
    com_estado(|st| {
        st.rec_timer.stop();
        st.rec_start = None;
        st.rec_soma = Duration::ZERO;
    });
}

fn format_elapsed(d: Duration) -> String {
    let s = d.as_secs();
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
    } else {
        format!("{:02}:{:02}", s / 60, s % 60)
    }
}

fn start_rec_ui(ui: &App) {
    ui.set_recording(true);
    ui.set_pausado(false);
    ui.set_recording_audio(true);
    ui.set_lapso_quadros(0);
    ui.set_rec_time("00:00".into());
    let weak = ui.as_weak();
    com_estado(|st| {
        st.rec_soma = Duration::ZERO;
        st.rec_start = Some(Instant::now());
        st.rec_timer.start(TimerMode::Repeated, Duration::from_millis(250), move || {
            let Some(ui) = weak.upgrade() else { return };
            if let Some(t) = com_estado(|st| st.rec_soma + st.rec_start.map_or(Duration::ZERO, |i| i.elapsed())) {
                ui.set_rec_time(format_elapsed(t).into());
            }
        });
    });
}

fn pausar(ui: &App) {
    if !ui.get_recording() {
        return;
    }
    let sim = !ui.get_pausado();
    ui.set_pausado(sim);
    com_estado(|st| {
        if sim {
            st.rec_soma += st.rec_start.take().map_or(Duration::ZERO, |i| i.elapsed());
        } else {
            st.rec_start = Some(Instant::now());
        }
        st.mandar(Cmd::Pausar(sim));
    });
}

fn tirar_foto(ui: &App) {
    let hdr = ui.get_hdr() && ui.get_hdr_disponivel() && ui.get_modo() == modo::FOTO;
    send(Cmd::Photo { path: novo_caminho(if hdr { "HDR" } else { "Pro" }, "jpg"), hdr });
    ui.set_flashing(true);
    let weak = ui.as_weak();
    com_estado(|st| {
        st.flash_timer.start(TimerMode::SingleShot, Duration::from_millis(70), move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_flashing(false);
            }
        })
    });
}

/// Executa a ação do disparo (depois do temporizador, se houver).
fn capture_now(ui: &App) {
    if ui.get_state() != 1 || ui.get_revisao_aberta() {
        return;
    }
    match ui.get_modo() {
        modo::FOTO => {
            tirar_foto(ui);
            // "Repetir": já começa a próxima contagem, até a pessoa apertar de novo.
            if ui.get_repetir() && ui.get_timer_seconds() > 0 {
                contar(ui, ui.get_timer_seconds());
            }
        }
        modo::VIDEO => {
            let mic = com_estado(|st| (!st.settings.sem_som).then(|| st.settings.microfone.clone())).flatten();
            send(Cmd::StartRecording { path: novo_caminho("Pro", "mp4"), mic });
            start_rec_ui(ui);
        }
        modo::LAPSO => {
            let s = LAPSOS.get(ui.get_lapso_idx().max(0) as usize).copied().unwrap_or(5);
            send(Cmd::Lapso(novo_caminho("Lapso", "mp4"), Duration::from_secs(s as u64)));
            start_rec_ui(ui);
        }
        modo::DOCUMENTO | modo::QUADRO => send(Cmd::Documento),
        modo::PANORAMA => {
            ui.set_panorama_pecas(0);
            ui.set_panorama_aviso("".into());
            ui.set_panorama_faixa(Image::default());
            ui.set_panorama_ativo(true);
            send(Cmd::Panorama);
        }
        _ => {}
    }
}

fn contar(ui: &App, segundos: i32) {
    ui.set_countdown(segundos);
    let weak = ui.as_weak();
    com_estado(|st| {
        st.countdown_timer.start(TimerMode::Repeated, Duration::from_secs(1), move || {
            let Some(ui) = weak.upgrade() else { return };
            let left = ui.get_countdown() - 1;
            if left <= 0 {
                cancel_countdown(&ui);
                capture_now(&ui);
            } else {
                ui.set_countdown(left);
            }
        })
    });
}

fn on_shutter(ui: &App) {
    if ui.get_countdown() > 0 {
        cancel_countdown(ui);
        return;
    }
    if ui.get_recording() {
        send(Cmd::StopRecording);
        com_estado(|st| st.rec_timer.stop());
        return;
    }
    if ui.get_panorama_ativo() {
        ui.set_panorama_ativo(false);
        send(Cmd::ConcluirPanorama(novo_caminho("Panorama", "jpg")));
        return;
    }
    if ui.get_state() != 1 || ui.get_modo() == modo::CODIGOS || ui.get_revisao_aberta() || ui.get_hdr_andando() {
        return;
    }
    match ui.get_timer_seconds() {
        s if s > 0 && ui.get_modo() != modo::PANORAMA => contar(ui, s),
        _ => capture_now(ui),
    }
}

/// Apertou o disparo (mouse, espaço ou Enter): se continuar apertado no modo Foto, começa a sequência.
fn disparo_apertou(ui: &App) {
    let weak = ui.as_weak();
    let pode = ui.get_modo() == modo::FOTO && ui.get_state() == 1 && !ocupado(ui) && ui.get_timer_seconds() == 0;
    com_estado(|st| {
        st.segurando = false;
        if pode {
            st.segurar_timer.start(TimerMode::SingleShot, tempo_de_segurar(), move || {
                if let Some(ui) = weak.upgrade() {
                    ui.set_sequencia(1);
                    com_estado(|st| st.segurando = true);
                    send(Cmd::Sequencia(pasta()));
                }
            });
        }
    });
}

fn tempo_de_segurar() -> Duration {
    // O palco solta as teclas e o botão rápido demais: em teste dá para encurtar.
    let ms = std::env::var("CAMERA_SEGURAR_MS").ok().filter(|_| fluent::em_teste()).and_then(|v| v.parse().ok());
    Duration::from_millis(ms.unwrap_or(450))
}

/// Soltou. `valeu`: soltou em cima do botão (fora dele, desiste).
fn disparo_soltou(ui: &App, valeu: bool) {
    let seq = com_estado(|st| {
        st.segurar_timer.stop();
        std::mem::take(&mut st.segurando)
    });
    if seq == Some(true) {
        send(Cmd::PararSequencia);
    } else if valeu {
        on_shutter(ui);
    }
}

// ---------------------------------------------------------------- pasta de destino

fn mostrar_pasta(ui: &App) {
    let (p, sua) = com_estado(|st| (st.settings.pasta(), st.settings.pasta.is_some())).unwrap_or_default();
    ui.set_folder_path(p.display().to_string().into());
    ui.set_pasta_escolhida(sua);
}

fn usar_pasta(ui: &App, p: Option<PathBuf>) {
    if let Some(Err(e)) = p.as_deref().map(arquivos::gravavel) {
        show_toast(ui, &format!("Não dá para salvar nessa pasta: {e}"), true);
        return;
    }
    update_settings(|s| s.pasta = p);
    mostrar_pasta(ui);
    load_last_thumbnail(ui);
}

fn escolher_pasta(ui: &App) {
    if fluent::em_teste() {
        if let Some(p) = std::env::var_os("CAMERA_TESTE_PASTA") {
            usar_pasta(ui, Some(p.into()));
        }
        return;
    }
    // Fora do tratamento do clique: a janela do Windows tem o próprio laço de mensagens.
    let weak = ui.as_weak();
    Timer::single_shot(Duration::from_millis(10), move || {
        let Some(ui) = weak.upgrade() else { return };
        let r = rfd::FileDialog::new()
            .set_parent(&ui.window().window_handle())
            .set_title("Onde salvar as fotos e os vídeos")
            .set_directory(pasta())
            .pick_folder();
        if r.is_some() {
            usar_pasta(&ui, r);
        }
    });
}

// ---------------------------------------------------------------- começo e fim

/// Passa os ajustes gravados para a tela.
fn mostrar_ajustes(ui: &App, s: &Settings) {
    ui.set_mirror(s.mirror);
    ui.set_grid(s.grid);
    ui.set_grade_tipo(s.grade);
    ui.set_timer_seconds(s.timer as i32);
    ui.set_repetir(s.repetir);
    ui.set_modo(s.modo());
    ui.set_hdr(s.hdr);
    ui.set_estabilizar(s.estabilizar);
    ui.set_proporcoes(textos(PROPORCOES.iter().map(|p| p.0)));
    ui.set_proporcao_idx(s.proporcao as i32);
    ui.set_lapsos(textos(LAPSOS.iter().map(|s| if *s < 60 { format!("{s} s") } else { format!("{} min", s / 60) })));
    ui.set_lapso_idx(LAPSOS.iter().position(|l| *l == s.lapso).unwrap_or(2) as i32);
    ui.set_ao_abrir(!s.lembrar as i32);
    ui.set_liberar_minimizada(s.liberar_minimizada);
}

/// Solta a câmera quando a janela é minimizada e volta a abrir quando ela reaparece.
fn vigiar_janela(ui: &App) -> Timer {
    let t = Timer::default();
    let weak = ui.as_weak();
    t.start(TimerMode::Repeated, Duration::from_millis(400), move || {
        let Some(ui) = weak.upgrade() else { return };
        let agora = ui.window().is_minimized();
        let parada = !ocupado(&ui);
        com_estado(|st| {
            // Só conta como minimizada depois que a gravação acabar: aí solta a câmera.
            let solta = agora && st.settings.liberar_minimizada && parada;
            if solta != st.minimizada && (solta || !agora) {
                st.minimizada = solta;
                st.mandar(Cmd::Suspender(solta));
            }
        });
    });
    t
}

fn ligar_botoes(ui: &App) {
    // Cada ação recebe a interface viva.
    macro_rules! ao {
        ($evento:ident, |$ui:ident $(, $arg:ident)*| $corpo:expr) => {{
            let w = ui.as_weak();
            ui.$evento(move |$($arg),*| {
                let Some($ui) = w.upgrade() else { return };
                let $ui = &$ui;
                $corpo;
            });
        }};
    }
    ao!(on_shutter, |ui| on_shutter(ui));
    ao!(on_disparo_apertou, |ui| disparo_apertou(ui));
    ao!(on_disparo_soltou, |ui, valeu| disparo_soltou(ui, valeu));
    ao!(on_foto_agora, |ui| if ui.get_recording() { tirar_foto(ui) });
    ao!(on_pausar, |ui| pausar(ui));
    ao!(on_set_mode, |ui, m| set_mode(ui, m));
    ao!(on_cancelar_panorama, |ui| {
        ui.set_panorama_ativo(false);
        send(Cmd::CancelarPanorama)
    });
    ao!(on_set_photo_quality, |ui, i| choose_quality(ui, false, i.max(0) as usize));
    ao!(on_set_video_quality, |ui, i| choose_quality(ui, true, i.max(0) as usize));
    ao!(on_qr_copy, |ui| {
        if copy_to_clipboard(&ui.get_qr_text()) {
            fluent::tema::evento(fluent::tema::Evento::Ok);
            show_toast(ui, "Texto copiado.", false);
        } else {
            show_toast(ui, "Não foi possível copiar o texto.", true);
        }
    });
    ao!(on_qr_open, |ui| {
        // Só abre endereços http(s), e só quando a pessoa clica em "Abrir".
        let text = ui.get_qr_text();
        if qr::is_web_url(&text) {
            arquivos::abrir(text.trim());
        }
    });
    ao!(on_switch_camera, |ui| {
        if !ocupado(ui) {
            let next = com_estado(|st| (st.camera_index + 1) % st.links.len().max(1)).unwrap_or(0);
            send(Cmd::Select(next))
        }
    });
    ui.on_select_camera(move |i| send(Cmd::Select(i.max(0) as usize)));
    ao!(on_set_mirror, |ui, on| {
        ui.set_mirror(on);
        update_settings(|s| s.mirror = on);
        aplicar_ajustes(ui);
        if let Some(Some((f, size))) = com_estado(|st| st.qr.clone().map(|f| (f, st.frame_size))) {
            ui.set_qr_outline(qr_outline(&f, size, on).into());
        }
    });
    ao!(on_set_grid, |ui, on| {
        ui.set_grid(on);
        update_settings(|s| s.grid = on)
    });
    ao!(on_set_grade_tipo, |ui, i| {
        ui.set_grade_tipo(i);
        ui.set_grid(true);
        update_settings(|s| (s.grade, s.grid) = (i, true))
    });
    ao!(on_set_timer, |ui, secs| {
        ui.set_timer_seconds(secs);
        update_settings(|s| s.timer = secs as u32)
    });
    ao!(on_set_repetir, |ui, v| {
        ui.set_repetir(v);
        update_settings(|s| s.repetir = v)
    });
    ao!(on_set_hdr, |ui, v| {
        ui.set_hdr(v);
        update_settings(|s| s.hdr = v)
    });
    ao!(on_set_estabilizar, |ui, v| {
        ui.set_estabilizar(v);
        update_settings(|s| s.estabilizar = v);
        aplicar_ajustes(ui)
    });
    ao!(on_set_proporcao, |ui, i| {
        update_settings(|s| s.proporcao = i.max(0) as usize);
        aplicar_ajustes(ui)
    });
    ao!(on_set_lapso, |ui, i| {
        let i = i.rem_euclid(LAPSOS.len() as i32);
        ui.set_lapso_idx(i);
        update_settings(|s| s.lapso = LAPSOS[i as usize])
    });
    ao!(on_set_microfone, |ui, i| {
        let _ = ui;
        let id = com_estado(|st| st.microfones.get((i - 2).max(0) as usize).cloned()).flatten();
        update_settings(|s| {
            s.sem_som = i == 1;
            s.microfone = if i >= 2 { id.unwrap_or_default() } else { String::new() };
        })
    });
    ao!(on_set_ao_abrir, |ui, i| {
        let _ = ui;
        update_settings(|s| s.lembrar = i == 0)
    });
    ao!(on_set_liberar, |ui, v| {
        ui.set_liberar_minimizada(v);
        update_settings(|s| s.liberar_minimizada = v)
    });
    ao!(on_set_cintilacao, |ui, i| {
        let _ = ui;
        let v = com_estado(|st| {
            let c = st.controles.iter().find(|c| c.id == CINTILACAO)?;
            controles::opcoes_cintilacao(c).get(i.max(0) as usize).map(|o| o.0)
        });
        if let Some(Some(v)) = v {
            definir_controle(CINTILACAO, v as f32, false, true);
        }
    });
    ui.on_definir_controle(|id, v, auto, fim| definir_controle(&id, v, auto, fim));
    ao!(on_controles_de_fabrica, |ui| {
        send(Cmd::ControlesDeFabrica);
        if let Some(Some(link)) = com_estado(|st| st.links.get(st.camera_index).cloned()) {
            // A redução de cintilação depende da rede elétrica, não do gosto: fica como está.
            update_settings(|s| {
                if let Some(m) = s.controles.get_mut(&link) {
                    m.retain(|k, _| k == CINTILACAO);
                }
            });
            guardar_controles_na_captura();
        }
        show_toast(ui, "Ajustes da câmera de volta ao padrão.", false)
    });
    ao!(on_mudar_zoom, |ui, p| mudar_zoom(ui, p));
    ao!(on_cycle_timer, |ui| {
        let next = match ui.get_timer_seconds() {
            0 => 2,
            2 => 5,
            5 => 10,
            _ => 0,
        };
        ui.set_timer_seconds(next);
        update_settings(|s| s.timer = next as u32)
    });
    ui.on_retry(move || send(Cmd::Retry));
    ao!(on_open_last, |ui| if !ocupado(ui) { rolo::abrir(ui) });
    ui.on_open_folder(move || {
        let dir = pasta();
        let _ = std::fs::create_dir_all(&dir);
        arquivos::abrir(&dir.to_string_lossy());
    });
    ao!(on_escolher_pasta, |ui| escolher_pasta(ui));
    ao!(on_pasta_padrao, |ui| usar_pasta(ui, None));
    // Endereço local das Configurações do Windows (não é acesso à rede).
    ui.on_open_privacy_settings(move || arquivos::abrir("ms-settings:privacy-webcam"));

    // Documento.
    ao!(on_mover_canto, |ui, i, x, y, fim| papel::mover(ui, i.max(0) as usize, x, y, fim));
    ao!(on_revisao_filtrar, |ui, f| papel::filtro(ui, f));
    ao!(on_revisao_girar, |ui| papel::girar(ui));
    ao!(on_revisao_concluir, |ui, pagina| papel::concluir(ui, pagina));
    ao!(on_revisao_fechar, |ui| papel::fechar(ui));
    ao!(on_salvar_pdf, |ui| papel::salvar_pdf(ui));
    ao!(on_descartar_paginas, |ui| papel::descartar(ui));

    // Rolo.
    ao!(on_rolo_andar, |ui, d| rolo::andar(ui, d));
    ao!(on_rolo_escolher, |ui, i| rolo::escolher(ui, i.max(0) as usize));
    ao!(on_rolo_fechar, |ui| rolo::fechar(ui));
    ao!(on_rolo_confirmar_apagar, |ui| rolo::apagar(ui));
    ui.on_rolo_abrir(|| {
        if let Some(p) = rolo::atual() {
            arquivos::abrir(&p.to_string_lossy());
        }
    });
    ui.on_rolo_mostrar(|| {
        if let Some(p) = rolo::atual() {
            std::thread::spawn(move || arquivos::mostrar_na_pasta(&p));
        }
    });
}

fn main() -> Result<(), slint::PlatformError> {
    // Instância única: abrir o app de novo só traz a janela existente para a frente.
    if !fluent::single_instance("camera", |_args| {
        UI.with(|u| {
            if let Some(ui) = u.borrow().as_ref().and_then(|w| w.upgrade()) {
                fluent::bring_to_front(ui.window());
            }
        });
    }) {
        return Ok(());
    }
    let ui = App::new()?;
    UI.with(|u| *u.borrow_mut() = Some(ui.as_weak()));
    fluent::maktub!(ui);

    let settings = Settings::carregar();
    mostrar_ajustes(&ui, &settings);
    let shared = Shared {
        mirror: Arc::new(AtomicBool::new(settings.mirror)),
        frame_in_flight: Arc::new(AtomicBool::new(false)),
        prefs: Arc::new(Mutex::new(FormatPrefs {
            by_camera: settings.quality.clone(),
            video_mode: modo::de_video(settings.modo()),
            controles: settings.controles.clone(),
        })),
        ajustes: Arc::new(Mutex::new(Ajustes {
            modo: settings.modo(),
            zoom: settings.zoom,
            proporcao: settings.proporcao,
            estabilizar: settings.estabilizar,
        })),
    };
    let weak = ui.as_weak();
    let notify: capture::Notify = Arc::new(move |ev| evento(&weak, ev));
    // Em teste (`APPS_TESTE`) `cena_de_teste` devolve a câmera de mentira: nada real é aberto.
    let (tx, thread) = match capture::spawn(notify, shared.clone(), settings.camera.clone(), sintetico::cena_de_teste()) {
        Ok(v) => v,
        Err(e) => return Err(slint::PlatformError::Other(format!("não foi possível iniciar a captura: {e}"))),
    };

    STATE.with(|s| {
        *s.borrow_mut() = Some(AppState {
            settings,
            tx,
            shared,
            links: Vec::new(),
            microfones: Vec::new(),
            camera_index: 0,
            last: None,
            pending_video_thumb: None,
            countdown_timer: Timer::default(),
            rec_timer: Timer::default(),
            rec_soma: Duration::ZERO,
            rec_start: None,
            flash_timer: Timer::default(),
            toast_timer: Timer::default(),
            segurar_timer: Timer::default(),
            segurando: false,
            formats_link: String::new(),
            photo_choices: Vec::new(),
            video_choices: Vec::new(),
            controles: Vec::new(),
            controle_mandado: Instant::now(),
            frame_size: (1, 1),
            qr: None,
            qr_lost_timer: Timer::default(),
            minimizada: false,
            pendentes: Arc::default(),
        })
    });
    mostrar_pasta(&ui);
    aplicar_ajustes(&ui);
    load_last_thumbnail(&ui);
    ligar_botoes(&ui);
    let _vigia = vigiar_janela(&ui);

    let result = fluent::run(&ui, fluent::Backdrop::Mica);

    // Conclui uma gravação em andamento, guarda as páginas soltas e fecha a câmera antes de sair.
    send(Cmd::Quit);
    let _ = thread.join();
    if let Some(p) = com_estado(|st| st.pendentes.clone()) {
        capture::esperar_pendentes(&p);
    }
    papel::ao_sair();
    STATE.with(|s| s.borrow_mut().take());
    result
}
