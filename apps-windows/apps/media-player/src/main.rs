#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod cd;
mod dsp;
mod etiquetas;
mod fonte;
mod legendas;
mod library;
mod listas;
mod mf;
mod rep;
mod shell;
mod smtc;
mod store;
mod transmitir;
mod video;

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use library::{Track, Video, fmt_time};
use slint::{ComponentHandle, Image, Model, ModelRc, SharedString, Timer, TimerMode, VecModel};
use store::{Playlist, Settings};

slint::include_modules!();

/// Um item reproduzível (música ou vídeo).
#[derive(Clone, Debug)]
struct Media {
    path: String,
    title: String,
    artist: String,
    album: String,
    genre: String,
    duration: f64,
    cover: Option<String>,
    video: bool,
}

impl From<&Track> for Media {
    fn from(t: &Track) -> Self {
        Media {
            path: t.path.clone(),
            title: t.title.clone(),
            artist: t.artist.clone(),
            album: t.album.clone(),
            genre: t.genre.clone(),
            duration: t.duration,
            cover: t.cover.clone(),
            video: false,
        }
    }
}

impl From<&Video> for Media {
    fn from(v: &Video) -> Self {
        Media {
            path: v.path.clone(),
            title: v.title.clone(),
            artist: "Vídeo".into(),
            album: String::new(),
            genre: String::new(),
            duration: v.duration,
            cover: v.thumb.clone(),
            video: true,
        }
    }
}

struct Group {
    title: String,
    subtitle: String,
    cover: Option<String>,
    items: Vec<usize>,
}

struct State {
    ui: slint::Weak<App>,
    settings: Settings,
    tracks: Vec<Track>,
    videos: Vec<Video>,
    playlists: Vec<Playlist>,
    scanning: bool,
    /// Pediram outra varredura enquanto uma estava em andamento.
    varrer_de_novo: bool,
    versao_indice: u32,
    search: String,
    generos: Vec<String>,
    genero: Option<String>,

    song_view: Vec<usize>,
    albums: Vec<Group>,
    artists: Vec<Group>,
    video_view: Vec<usize>,
    detail: Vec<Media>,
    /// Posição de cada item do detalhe na playlist (itens que sumiram do disco não aparecem).
    detail_pos: Vec<usize>,
    detail_kind: i32,
    detail_playlist: Option<usize>,
    recent: Vec<Media>,

    queue: Vec<Media>,
    unshuffled: Option<Vec<Media>>,
    cur: Option<usize>,
    audio: audio::Audio,
    video: Option<video::VideoPlayer>,
    playing: bool,
    duration: f64,
    muted: bool,
    fails: usize,

    images: HashMap<String, Image>,
    requested: std::collections::HashSet<String>,
    loader: std::sync::mpsc::Sender<String>,
    detail_cover: Option<String>,

    // Painel de mídia do Windows (SMTC): o que já foi enviado para ele.
    smtc: Option<smtc::Smtc>,
    smtc_path: String,
    smtc_playing: Option<bool>,
    smtc_timeline: Option<std::time::Instant>,

    x: rep::Extras,
    /// Item do menu de contexto: lista e índice.
    menu: (i32, usize),
    /// Há ajuste mudado ainda não gravado.
    sujo: bool,
}

thread_local! {
    static STATE: RefCell<Option<Rc<RefCell<State>>>> = const { RefCell::new(None) };
}

/// Executa `f` com o estado do app (somente na thread da interface).
fn with_state(f: impl FnOnce(&mut State)) {
    let st = STATE.with(|s| s.borrow().clone());
    if let Some(st) = st {
        f(&mut st.borrow_mut());
    }
}

fn lower(s: &str) -> String {
    s.to_lowercase()
}

impl State {
    fn ui(&self) -> App {
        self.ui.upgrade().expect("janela")
    }

    fn image(&mut self, path: &Option<String>) -> Option<Image> {
        let p = path.as_ref()?;
        if let Some(img) = self.images.get(p) {
            return Some(img.clone());
        }
        // Decodifica em segundo plano; as visões são atualizadas quando chegar.
        if self.requested.insert(p.clone()) {
            let _ = self.loader.send(p.clone());
        }
        None
    }

    /// Imagens novas chegaram do carregador: atualiza as grades e a capa atual.
    fn refresh_images(&mut self) {
        self.push_tiles();
        self.push_playlists();
        self.push_recent();
        self.push_now_playing();
        if self.ui().get_page() == 6 {
            let img = self.image(&self.detail_cover.clone());
            let ui = self.ui();
            ui.set_detail_has_cover(img.is_some());
            ui.set_detail_cover(img.unwrap_or_default());
        }
    }

    fn tile(&mut self, title: &str, subtitle: &str, cover: &Option<String>, video: bool, badge: &str) -> Tile {
        let img = self.image(cover);
        Tile {
            title: title.into(),
            subtitle: subtitle.into(),
            has_cover: img.is_some(),
            cover: img.unwrap_or_default(),
            video,
            badge: badge.into(),
        }
    }

    fn current(&self) -> Option<&Media> {
        self.cur.and_then(|i| self.queue.get(i))
    }

    fn song_row(&self, m: &Media) -> SongRow {
        let playing = self.current().is_some_and(|c| c.path == m.path);
        SongRow {
            title: m.title.clone().into(),
            artist: if m.artist.is_empty() { "Artista desconhecido".into() } else { m.artist.clone().into() },
            album: if m.album.is_empty() { "".into() } else { m.album.clone().into() },
            genre: m.genre.clone().into(),
            duration: fmt_time(m.duration).into(),
            playing,
            video: m.video,
        }
    }

    fn rows(&self, items: &[Media]) -> ModelRc<SongRow> {
        let rows: Vec<SongRow> = items.iter().map(|m| self.song_row(m)).collect();
        ModelRc::new(VecModel::from(rows))
    }

    fn track_by_path(&self, path: &str) -> Option<&Track> {
        self.tracks.iter().find(|t| t.path == path)
    }

    fn media_for_path(&self, p: &Path) -> Media {
        let key = p.to_string_lossy();
        if library::is_video(p) {
            if let Some(v) = self.videos.iter().find(|v| v.path == key) {
                return v.into();
            }
            return Media {
                path: key.into_owned(),
                title: p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
                artist: "Vídeo".into(),
                album: String::new(),
                genre: String::new(),
                duration: 0.0,
                cover: None,
                video: true,
            };
        }
        if let Some(t) = self.track_by_path(&key) {
            return t.into();
        }
        (&library::read_track(p)).into()
    }

    // ------------------------------------------------------------ visões

    fn matches(&self, t: &Track) -> bool {
        if self.search.is_empty() {
            return true;
        }
        let q = lower(&self.search);
        lower(&t.genre).contains(&q) || lower(&t.title).contains(&q) || lower(&t.artist).contains(&q) || lower(&t.album).contains(&q)
    }

    fn rebuild_library(&mut self) {
        let mut generos: BTreeMap<String, String> = BTreeMap::new();
        for t in self.tracks.iter().filter(|t| !t.genre.is_empty()) {
            generos.entry(library::norm(&t.genre)).or_insert_with(|| t.genre.clone());
        }
        self.generos = generos.into_values().collect();
        let qual = self.genero.as_ref().and_then(|g| self.generos.iter().position(|x| x == g));
        if qual.is_none() {
            self.genero = None;
        }
        let ui = self.ui();
        ui.set_generos(rep::modelo(["Gêneros".to_string()].into_iter().chain(self.generos.iter().cloned())));
        ui.set_genero(qual.map(|i| i as i32 + 1).unwrap_or(0));
        let so = self.genero.as_deref().map(library::norm);

        self.song_view = (0..self.tracks.len())
            .filter(|&i| so.as_ref().is_none_or(|g| library::norm(&self.tracks[i].genre) == *g) && self.matches(&self.tracks[i]))
            .collect();
        library::ordenar_musicas(&self.tracks, &mut self.song_view, self.settings.ordem, self.settings.ordem_inversa);
        self.video_view = (0..self.videos.len()).collect();
        library::ordenar_videos(&self.videos, &mut self.video_view, self.settings.ordem_videos, self.settings.ordem_inversa);

        // Artistas: mesma grafia em maiúsculas/espaços diferentes é o mesmo artista.
        let mut artists: BTreeMap<String, (String, Vec<usize>)> = BTreeMap::new();
        for &i in &self.song_view {
            let t = &self.tracks[i];
            let artist = if t.artist.is_empty() { "Artista desconhecido".to_string() } else { t.artist.clone() };
            artists.entry(library::norm(&artist)).or_insert_with(|| (artist, Vec::new())).1.push(i);
        }
        self.albums = library::group_albums(&self.tracks, &self.song_view)
            .into_iter()
            .map(|g| Group {
                subtitle: if g.artist.is_empty() { "Artista desconhecido".into() } else { g.artist },
                cover: g.items.iter().find_map(|&i| self.tracks[i].cover.clone()),
                title: g.title,
                items: g.items,
            })
            .collect();
        library::ordenar_albuns(&self.tracks, &mut self.albums, |g| (&g.title, &g.subtitle, &g.items), self.settings.ordem_albuns, self.settings.ordem_inversa);
        self.artists = artists
            .into_values()
            .map(|(name, items)| Group {
                subtitle: if items.len() == 1 { "1 música".into() } else { format!("{} músicas", items.len()) },
                title: name,
                cover: None,
                items,
            })
            .collect();
        self.artists.sort_by_key(|g| lower(&g.title));
        self.push_library();
    }

    fn push_library(&mut self) {
        let ui = self.ui();
        let songs: Vec<Media> = self.song_view.iter().map(|&i| (&self.tracks[i]).into()).collect();
        ui.set_songs(self.rows(&songs));
        self.push_tiles();
    }

    fn push_tiles(&mut self) {
        let ui = self.ui();
        let mut tiles = Vec::new();
        for g in 0..self.albums.len() {
            let (t, s, c) = (self.albums[g].title.clone(), self.albums[g].subtitle.clone(), self.albums[g].cover.clone());
            tiles.push(self.tile(&t, &s, &c, false, ""));
        }
        ui.set_albums(ModelRc::new(VecModel::from(tiles)));
        let tiles: Vec<Tile> = self
            .artists
            .iter()
            .map(|g| {
                let badge: String = g.title.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().collect()).unwrap_or_default();
                Tile {
                    title: g.title.clone().into(),
                    subtitle: g.subtitle.clone().into(),
                    cover: Image::default(),
                    has_cover: false,
                    video: false,
                    badge: badge.into(),
                }
            })
            .collect();
        ui.set_artists(ModelRc::new(VecModel::from(tiles)));
        let mut tiles = Vec::new();
        for i in 0..self.video_view.len() {
            let v = self.videos[self.video_view[i]].clone();
            let sub = if v.duration > 0.0 { fmt_time(v.duration) } else { "Vídeo".into() };
            tiles.push(self.tile(&v.title, &sub, &v.thumb, true, ""));
        }
        ui.set_videos(ModelRc::new(VecModel::from(tiles)));
        ui.set_status_text(
            format!("{} músicas e {} vídeos na biblioteca.", self.tracks.len(), self.videos.len()).into(),
        );
        ui.set_total_musicas(self.tracks.len() as i32);
        ui.set_total_videos(self.videos.len() as i32);
    }

    fn push_playlists(&mut self) {
        let ui = self.ui();
        let mut tiles = Vec::new();
        for i in 0..self.playlists.len() {
            let p = self.playlists[i].clone();
            let cover = p.paths.iter().find_map(|path| self.track_by_path(path).and_then(|t| t.cover.clone()));
            let sub = if p.paths.len() == 1 { "1 item".into() } else { format!("{} itens", p.paths.len()) };
            tiles.push(self.tile(&p.name, &sub, &cover, false, ""));
        }
        ui.set_playlists(ModelRc::new(VecModel::from(tiles)));
        let names: Vec<SharedString> = self.playlists.iter().map(|p| p.name.clone().into()).collect();
        ui.set_playlist_names(ModelRc::new(VecModel::from(names)));
    }

    fn push_recent(&mut self) {
        let recent: Vec<Media> = self
            .settings
            .recent
            .clone()
            .iter()
            .filter(|p| Path::new(p).exists())
            .map(|p| self.media_for_path(Path::new(p)))
            .collect();
        let mut tiles = Vec::new();
        for m in &recent {
            let sub = if m.video { "Vídeo".to_string() } else if m.artist.is_empty() { "Artista desconhecido".into() } else { m.artist.clone() };
            tiles.push(self.tile(&m.title, &sub, &m.cover, m.video, ""));
        }
        self.recent = recent;
        self.ui().set_recent(ModelRc::new(VecModel::from(tiles)));
    }

    fn push_settings(&self) {
        let ui = self.ui();
        let f: Vec<SharedString> = self.settings.music_folders.iter().map(|s| s.into()).collect();
        ui.set_music_folders(ModelRc::new(VecModel::from(f)));
        let f: Vec<SharedString> = self.settings.video_folders.iter().map(|s| s.into()).collect();
        ui.set_video_folders(ModelRc::new(VecModel::from(f)));
        ui.set_shuffle(self.settings.shuffle);
        ui.set_repeat(self.settings.repeat);
        ui.set_volume(self.settings.volume * 100.0);
        ui.set_ocultos(self.settings.ocultos.len() as i32);
    }

    fn push_detail(&mut self, title: &str, subtitle: &str, cover: &Option<String>) {
        let ui = self.ui();
        self.detail_cover = cover.clone();
        let img = self.image(cover);
        ui.set_detail_kind(self.detail_kind);
        ui.set_detail_title(title.into());
        ui.set_detail_subtitle(subtitle.into());
        ui.set_detail_has_cover(img.is_some());
        ui.set_detail_cover(img.unwrap_or_default());
        ui.set_detail_songs(self.rows(&self.detail));
        ui.set_page(6);
    }

    fn open_group(&mut self, album: bool, i: usize) {
        let groups = if album { &self.albums } else { &self.artists };
        let Some(g) = groups.get(i) else { return };
        let (title, cover) = (g.title.clone(), g.cover.clone());
        self.detail = g.items.iter().map(|&t| (&self.tracks[t]).into()).collect();
        let total: f64 = self.detail.iter().map(|m| m.duration).sum();
        let n = self.detail.len();
        let subtitle = if album {
            format!("{} · {} {} · {}", g.subtitle, n, if n == 1 { "música" } else { "músicas" }, fmt_time(total))
        } else {
            format!("{} {} · {}", n, if n == 1 { "música" } else { "músicas" }, fmt_time(total))
        };
        self.detail_kind = if album { 0 } else { 1 };
        self.detail_playlist = None;
        self.push_detail(&title, &subtitle, &cover);
    }

    fn playlist_media(&self, i: usize) -> Vec<Media> {
        self.playlists[i]
            .paths
            .iter()
            .filter(|p| Path::new(p).exists())
            .map(|p| self.media_for_path(Path::new(p)))
            .collect()
    }

    fn open_playlist(&mut self, i: usize) {
        if i >= self.playlists.len() {
            return;
        }
        self.detail = self.playlist_media(i);
        self.detail_pos = self.playlists[i].paths.iter().enumerate().filter(|(_, p)| Path::new(p).exists()).map(|(i, _)| i).collect();
        let cover = self.detail.iter().find_map(|m| m.cover.clone());
        let n = self.detail.len();
        let total: f64 = self.detail.iter().map(|m| m.duration).sum();
        let subtitle = format!("{} {} · {}", n, if n == 1 { "item" } else { "itens" }, fmt_time(total));
        self.detail_kind = 2;
        self.detail_playlist = Some(i);
        let name = self.playlists[i].name.clone();
        self.push_detail(&name, &subtitle, &cover);
    }

    fn list(&self, list: i32) -> Vec<Media> {
        match list {
            0 => self.song_view.iter().map(|&i| (&self.tracks[i]).into()).collect(),
            1 => self.detail.clone(),
            _ => self.queue.clone(),
        }
    }

    // ------------------------------------------------------------ fila e reprodução

    fn push_queue(&self) {
        let ui = self.ui();
        // Na fila o destaque é pela posição (a mesma faixa pode aparecer duas vezes).
        let rows: Vec<SongRow> = self
            .queue
            .iter()
            .enumerate()
            .map(|(i, m)| SongRow { playing: self.cur == Some(i), ..self.song_row(m) })
            .collect();
        ui.set_queue(ModelRc::new(VecModel::from(rows)));
        // Atualiza o destaque "tocando" nas outras listas.
        let refresh = |model: ModelRc<SongRow>, items: &[Media]| {
            for (i, m) in items.iter().enumerate() {
                if let Some(mut r) = model.row_data(i) {
                    let playing = self.current().is_some_and(|c| c.path == m.path);
                    if r.playing != playing {
                        r.playing = playing;
                        model.set_row_data(i, r);
                    }
                }
            }
        };
        let songs: Vec<Media> = self.song_view.iter().map(|&i| (&self.tracks[i]).into()).collect();
        refresh(ui.get_songs(), &songs);
        refresh(ui.get_detail_songs(), &self.detail);
    }

    fn set_queue(&mut self, items: Vec<Media>, start: usize, shuffle: bool) {
        if items.is_empty() {
            return;
        }
        let mut items = items;
        let mut start = start.min(items.len() - 1);
        if shuffle || self.settings.shuffle {
            self.unshuffled = Some(items.clone());
            // A faixa escolhida (aleatória em "Embaralhar") vem primeiro.
            let first = items.remove(start);
            fastrand::shuffle(&mut items);
            items.insert(0, first);
            start = 0;
            if shuffle && !self.settings.shuffle {
                self.settings.shuffle = true;
                self.ui().set_shuffle(true);
                store::save_settings(&self.settings);
            }
        } else {
            self.unshuffled = None;
        }
        self.queue = items;
        self.cur = Some(start);
        self.fails = 0;
        self.start_current();
    }

    fn stop_all(&mut self) {
        self.marcar_parada();
        // O Windows deixa de transmitir quando a faixa muda ou para.
        if self.x.transmissor.take().is_some() {
            self.ui().global::<Rep>().set_transmitindo("".into());
        }
        self.x.preparada = None;
        self.x.som_do_video = false;
        self.audio.stop();
        self.video = None;
    }

    fn effective_volume(&self) -> f32 {
        if self.muted { 0.0 } else { self.settings.volume }
    }

    fn start_current(&mut self) {
        self.stop_all();
        let Some(m) = self.current().cloned() else { return };
        let ui = self.ui();
        self.duration = m.duration;
        ui.set_video_has_frame(false);
        if m.video {
            self.abrir_video(&m);
            self.playing = true;
            ui.set_page(7);
        } else {
            match self.audio.play(&m.path) {
                Ok(d) => {
                    if self.duration <= 0.0 || (d > 0.0 && (d - self.duration).abs() > 1.0) {
                        self.duration = d;
                    }
                    self.playing = true;
                    self.fails = 0;
                }
                Err(e) => {
                    eprintln!("não foi possível tocar {}: {e}", m.path);
                    fluent::tema::evento(fluent::tema::Evento::Erro);
                    self.playing = false;
                    self.fails += 1;
                    if self.fails < self.queue.len() && self.cur.is_some_and(|c| c + 1 < self.queue.len()) {
                        self.cur = self.cur.map(|c| c + 1);
                        self.start_current();
                        return;
                    }
                }
            }
            if ui.get_page() == 7 && ui.get_fullscreen() {
                ui.window().set_fullscreen(false);
                ui.set_fullscreen(false);
            }
        }
        if self.playing {
            self.remember_recent(&m.path);
        }
        self.push_now_playing();
        if !self.playing {
            ui.set_now_artist("Não foi possível reproduzir este arquivo".into());
        }
        self.push_queue();
    }

    fn remember_recent(&mut self, path: &str) {
        if cd::caminho(path).is_some() {
            return;
        }
        self.settings.recent.retain(|p| p != path);
        self.settings.recent.insert(0, path.to_string());
        self.settings.recent.truncate(24);
        store::save_settings(&self.settings);
        self.push_recent();
    }

    fn push_now_playing(&mut self) {
        if !self.x.cd.is_empty() {
            self.mostrar_cd();
        }
        let ui = self.ui();
        let m = self.current().cloned();
        ui.set_has_media(m.is_some());
        ui.set_playing(self.playing);
        if let Some(m) = m {
            // A capa atual tem prioridade: carrega já, sem esperar a fila.
            if let Some(c) = &m.cover {
                if !self.images.contains_key(c) {
                    if let Ok(img) = Image::load_from_path(Path::new(c)) {
                        self.images.insert(c.clone(), img);
                    }
                }
            }
            let img = self.image(&m.cover);
            ui.set_now_title(m.title.clone().into());
            ui.set_now_artist(
                if m.video {
                    "Vídeo".into()
                } else if m.artist.is_empty() {
                    "Artista desconhecido".into()
                } else if m.album.is_empty() {
                    m.artist.clone().into()
                } else {
                    format!("{} · {}", m.artist, m.album).into()
                },
            );
            ui.set_now_has_cover(img.is_some());
            ui.set_now_cover(img.unwrap_or_default());
            ui.set_is_video(m.video);
            ui.set_duration(self.duration as f32);
            ui.set_dur_text(fmt_time(self.duration).into());
            ui.set_window_title(format!("{} - Media Player", m.title).into());
        } else {
            ui.set_now_title("".into());
            ui.set_now_artist("".into());
            ui.set_now_has_cover(false);
            ui.set_is_video(false);
            ui.set_duration(0.0);
            ui.set_dur_text("0:00".into());
            ui.set_position(0.0);
            ui.set_pos_text("0:00".into());
        }
    }

    fn position(&self) -> f64 {
        if let Some(p) = self.x.transmissor.as_ref().filter(|t| t.ligado()).and_then(|t| t.posicao()) {
            p
        } else if self.video.is_some() && !self.x.som_do_video {
            self.x.inicio
        } else {
            self.audio.position()
        }
    }

    fn toggle_play(&mut self) {
        if self.current().is_none() {
            if !self.queue.is_empty() {
                self.cur = Some(0);
                self.start_current();
            } else if !self.song_view.is_empty() {
                let items = self.list(0);
                self.set_queue(items, 0, false);
            }
            return;
        }
        if !self.audio.active() && self.video.is_none() {
            self.start_current();
            return;
        }
        self.playing = !self.playing;
        if let Some(t) = self.x.transmissor.as_ref().filter(|t| t.ligado()) {
            t.tocar(self.playing);
        } else if self.video.is_some() && !self.x.som_do_video {
            // Ainda abrindo: `cuidar_do_video` começa conforme `playing`.
        } else if self.playing {
            self.audio.resume();
        } else {
            self.audio.pause();
        }
        self.ui().set_playing(self.playing);
        if !self.playing {
            self.marcar_parada();
        }
    }

    fn next(&mut self, auto: bool) {
        let Some(c) = self.cur else { return };
        if auto && self.settings.repeat == 2 {
            self.start_current();
            return;
        }
        if c + 1 < self.queue.len() {
            self.cur = Some(c + 1);
            self.start_current();
        } else if self.settings.repeat == 1 && !self.queue.is_empty() {
            self.cur = Some(0);
            self.start_current();
        } else if auto {
            // Fim da fila: para e volta ao início da última faixa.
            self.stop_all();
            self.playing = false;
            self.push_now_playing();
            let ui = self.ui();
            ui.set_position(0.0);
            ui.set_pos_text("0:00".into());
        }
    }

    fn prev(&mut self) {
        let Some(c) = self.cur else { return };
        if self.position() > 3.0 || (c == 0 && self.settings.repeat != 1) {
            self.seek(0.0);
            return;
        }
        self.cur = Some(if c == 0 { self.queue.len() - 1 } else { c - 1 });
        self.start_current();
    }

    fn seek(&mut self, secs: f64) {
        let secs = if self.duration > 0.0 { secs.clamp(0.0, self.duration) } else { secs.max(0.0) };
        self.smtc_timeline = None;
        if let Some(t) = self.x.transmissor.as_ref().filter(|t| t.ligado()) {
            t.ir(secs);
        } else if let Some(v) = &self.video {
            if self.x.som_do_video {
                // O som espera o primeiro quadro do novo ponto.
                self.audio.comum.segurar.store(true, std::sync::atomic::Ordering::Relaxed);
                self.audio.seek(secs);
            } else {
                self.x.inicio = secs;
            }
            v.seek(secs);
        } else if self.audio.active() {
            self.descartar_emenda();
            self.audio.seek(secs);
        }
        let ui = self.ui();
        ui.set_position(secs as f32);
        ui.set_pos_text(fmt_time(secs).into());
    }

    fn apply_volume(&mut self) {
        let v = self.effective_volume();
        self.audio.set_volume(v);
        if let Some(t) = &self.x.transmissor {
            t.volume(v as f64);
        }
        self.sujo |= self.settings.mudo != self.muted;
        self.settings.mudo = self.muted;
        self.ui().set_muted(self.muted);
    }

    fn toggle_shuffle(&mut self) {
        self.settings.shuffle = !self.settings.shuffle;
        store::save_settings(&self.settings);
        self.ui().set_shuffle(self.settings.shuffle);
        let current = self.current().cloned();
        if self.settings.shuffle {
            if self.queue.len() > 1 {
                self.unshuffled = Some(self.queue.clone());
                let c = self.cur.unwrap_or(0);
                let first = self.queue.remove(c);
                fastrand::shuffle(&mut self.queue);
                self.queue.insert(0, first);
                self.cur = Some(0);
            }
        } else if let Some(orig) = self.unshuffled.take() {
            self.queue = orig;
            self.cur = current.and_then(|m| self.queue.iter().position(|q| q.path == m.path));
        }
        self.push_queue();
    }

    /// Mantém o painel de mídia do Windows em dia com a faixa e o estado.
    fn sync_smtc(&mut self) {
        let Some(sm) = &self.smtc else { return };
        let cur = self.current().cloned();
        let key = cur.as_ref().map(|m| m.path.clone()).unwrap_or_default();
        if key != self.smtc_path {
            match &cur {
                Some(m) => {
                    let artist = if m.video || !m.artist.is_empty() { m.artist.as_str() } else { "Artista desconhecido" };
                    sm.set_media(&m.title, if m.video { "" } else { artist }, &m.album, m.video, m.cover.as_deref());
                }
                None => sm.clear(),
            }
            self.smtc_path = key;
            self.smtc_playing = None;
            self.smtc_timeline = None;
        }
        if cur.is_none() {
            return;
        }
        let playing = self.playing && (self.audio.active() || self.video.is_some());
        if self.smtc_playing != Some(playing) {
            sm.set_playing(playing);
            self.smtc_playing = Some(playing);
            self.smtc_timeline = None;
        }
        if self.smtc_timeline.is_none_or(|t| t.elapsed() > Duration::from_secs(5)) {
            sm.set_timeline(self.position(), self.duration);
            self.smtc_timeline = Some(std::time::Instant::now());
        }
    }

    fn smtc_command(&mut self, cmd: smtc::Command) {
        match cmd {
            smtc::Command::Play => {
                if !self.playing || (!self.audio.active() && self.video.is_none()) {
                    self.toggle_play();
                }
            }
            smtc::Command::Pause => {
                if self.playing {
                    self.toggle_play();
                }
            }
            smtc::Command::Stop => {
                if self.playing {
                    self.toggle_play();
                }
                self.seek(0.0);
            }
            smtc::Command::Next => self.next(false),
            smtc::Command::Previous => self.prev(),
            smtc::Command::Seek(s) => self.seek(s),
        }
        self.sync_smtc();
    }

    fn change_volume(&mut self, delta: f32) {
        self.settings.volume = ((self.settings.volume + delta).clamp(0.0, 1.0) * 100.0).round() / 100.0;
        self.muted = false;
        self.apply_volume();
        self.ui().set_volume(self.settings.volume * 100.0);
    }

    fn tick(&mut self) {
        self.cuidar_da_emenda();
        self.marcar_de_vez_em_quando();
        self.sync_smtc();
        let ui = self.ui();
        if let Some(v) = &self.video {
            let s = v.shared.clone();
            let d = s.duration();
            if d.is_finite() && d > 0.0 && (d - self.duration).abs() > 0.5 {
                self.duration = d;
                ui.set_duration(d as f32);
                ui.set_dur_text(fmt_time(d).into());
            }
            if s.error.load(std::sync::atomic::Ordering::Relaxed) {
                eprintln!("falha ao abrir o vídeo");
                fluent::tema::evento(fluent::tema::Evento::Erro);
                self.video = None;
                self.audio.stop();
                self.playing = false;
                ui.set_playing(false);
                ui.set_now_artist("Não foi possível reproduzir este vídeo".into());
                if let Some(m) = self.current().cloned() {
                    self.settings.recent.retain(|p| *p != m.path);
                    store::save_settings(&self.settings);
                    self.push_recent();
                }
                return;
            }
            if self.x.som_do_video && self.playing && self.x.transmissor.is_none() && self.audio.finished() {
                self.next(true);
                return;
            }
        } else if self.audio.active() && self.playing && self.x.transmissor.is_none() && self.audio.finished() {
            self.next(true);
            return;
        }
        if (self.audio.active() || self.video.is_some()) && !ui.get_seeking() {
            let pos = self.position().min(self.duration.max(0.0));
            ui.set_position(pos as f32);
            ui.set_pos_text(fmt_time(pos).into());
        }
    }

    fn take_frame(&mut self) {
        self.cuidar_do_video();
        self.mostrar_legenda();
        let Some(v) = &self.video else { return };
        let frame = v.shared.frame.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(buf) = frame {
            self.x.ultimo_quadro = Some(buf.clone());
            let ui = self.ui();
            ui.set_video_frame(Image::from_rgba8(buf));
            ui.set_video_has_frame(true);
        }
    }

    fn enqueue(&mut self, items: Vec<Media>, play: bool) {
        if items.is_empty() {
            return;
        }
        if play {
            self.set_queue(items, 0, false);
            return;
        }
        if let Some(u) = &mut self.unshuffled {
            u.extend(items.iter().cloned());
        }
        self.queue.extend(items);
        if self.cur.is_none() {
            self.cur = Some(0);
            self.push_now_playing();
        }
        self.push_queue();
    }

    /// Mídias dentro do que foi aberto: arquivos, pastas e playlists.
    fn midias(&mut self, paths: Vec<PathBuf>) -> Vec<Media> {
        let mut files = Vec::new();
        for p in paths {
            if p.is_dir() {
                let folder = vec![p.to_string_lossy().into_owned()];
                files.extend(library::walk(&folder, library::AUDIO_EXTS));
                files.extend(library::walk(&folder, library::VIDEO_EXTS));
            } else if library::has_ext(&p, listas::LER) {
                match listas::ler_arquivo(&p) {
                    Ok(l) => files.extend(l.itens.into_iter().filter(|p| p.exists())),
                    Err(e) => self.avisar_erro(&format!("Playlist não aberta: {e}")),
                }
            } else if library::has_ext(&p, library::AUDIO_EXTS) || library::is_video(&p) {
                files.push(p);
            }
        }
        files.iter().map(|p| self.media_for_path(p)).collect()
    }

    fn open_paths(&mut self, paths: Vec<PathBuf>) {
        // Legenda solta em cima do vídeo que está tocando.
        if let ([p], true) = (&paths[..], self.video.is_some()) {
            if library::has_ext(p, legendas::EXTS) {
                self.abrir_legenda(p.clone());
                return;
            }
        }
        let items = self.midias(paths);
        self.enqueue(items, true);
    }

    /// Arquivos vindos de outra execução do app (instância única): entram no fim
    /// da fila; se nada estiver tocando, o primeiro deles começa a tocar.
    fn add_paths(&mut self, paths: Vec<PathBuf>) {
        let items = self.midias(paths);
        if items.is_empty() {
            return;
        }
        let idle = !self.playing || (!self.audio.active() && self.video.is_none());
        let first_new = self.queue.len();
        if let Some(u) = &mut self.unshuffled {
            u.extend(items.iter().cloned());
        }
        self.queue.extend(items);
        if idle {
            self.cur = Some(first_new);
            self.fails = 0;
            self.start_current();
        } else {
            self.push_queue();
        }
    }

    fn start_scan(&mut self) {
        if self.scanning {
            self.varrer_de_novo = true;
            return;
        }
        self.scanning = true;
        self.ui().set_scanning(true);
        let music = self.settings.music_folders.clone();
        let videos = self.settings.video_folders.clone();
        let old_tracks = self.tracks.clone();
        let old_videos = self.videos.clone();
        let versao = self.versao_indice;
        let ocultos = self.settings.ocultos.clone();
        std::thread::spawn(move || {
            let mut tracks = library::scan_music(&music, &old_tracks, versao);
            tracks.retain(|t| !ocultos.contains(&t.path));
            tracks.sort_by_key(|t| lower(&t.title));
            let mut vids = library::scan_videos(&videos, &old_videos, versao);
            vids.retain(|v| !ocultos.contains(&v.path));
            library::save_index(&library::Index { versao: library::VERSAO, tracks: tracks.clone(), videos: vids.clone() });
            let _ = slint::invoke_from_event_loop(move || {
                with_state(|s| {
                    // Algo pode ter sido tirado enquanto a varredura andava.
                    s.tracks = tracks.into_iter().filter(|t| !s.settings.ocultos.contains(&t.path)).collect();
                    s.videos = vids.into_iter().filter(|v| !s.settings.ocultos.contains(&v.path)).collect();
                    s.versao_indice = library::VERSAO;
                    s.scanning = false;
                    s.ui().set_scanning(false);
                    s.rebuild_library();
                    s.push_playlists();
                    s.push_recent();
                    s.push_queue();
                    if std::mem::take(&mut s.varrer_de_novo) {
                        s.start_scan();
                    }
                });
            });
        });
    }

    /// Tira um item da fila ou da playlist aberta.
    fn tirar(&mut self, list: i32, i: usize) {
        if list == 2 {
            if i >= self.queue.len() {
                return;
            }
            let removed = self.queue.remove(i);
            if let Some(u) = &mut self.unshuffled {
                if let Some(pos) = u.iter().position(|m| m.path == removed.path) {
                    u.remove(pos);
                }
            }
            match self.cur {
                Some(c) if c == i => {
                    if self.queue.is_empty() {
                        self.stop_all();
                        self.cur = None;
                        self.playing = false;
                    } else {
                        self.cur = Some(c.min(self.queue.len() - 1));
                        if self.playing { self.start_current() } else { self.stop_all() }
                    }
                }
                Some(c) if c > i => self.cur = Some(c - 1),
                _ => {}
            }
            self.push_now_playing();
            self.push_queue();
        } else if let (1, Some(pi)) = (list, self.detail_playlist) {
            if let (Some(&pos), Some(pl)) = (self.detail_pos.get(i), self.playlists.get_mut(pi)) {
                if pos < pl.paths.len() {
                    pl.paths.remove(pos);
                }
                store::save_playlists(&self.playlists);
                self.push_playlists();
                self.open_playlist(pi);
            }
        }
    }
}

/// Thread que decodifica capas (PNG/JPEG do cache) e as entrega em lotes.
fn spawn_image_loader() -> std::sync::mpsc::Sender<String> {
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    std::thread::Builder::new()
        .name("capas".into())
        .spawn(move || {
            while let Ok(first) = rx.recv() {
                let mut batch = vec![first];
                let started = std::time::Instant::now();
                let mut out = Vec::new();
                while let Some(p) = batch.pop() {
                    if let Ok(img) = image::open(&p) {
                        let rgba = img.to_rgba8();
                        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                            rgba.as_raw(),
                            rgba.width(),
                            rgba.height(),
                        );
                        out.push((p, Some(buf)));
                    } else {
                        out.push((p, None));
                    }
                    batch.extend(rx.try_iter());
                    if started.elapsed() > Duration::from_millis(300) {
                        break;
                    }
                }
                // O que sobrou volta para a fila no próximo lote.
                let rest = batch;
                let _ = slint::invoke_from_event_loop(move || {
                    with_state(|s| {
                        for (p, buf) in out {
                            if let Some(buf) = buf {
                                s.images.insert(p, Image::from_rgba8(buf));
                            }
                        }
                        for p in rest {
                            let _ = s.loader.send(p);
                        }
                        s.refresh_images();
                    })
                });
            }
        })
        .expect("thread de capas");
    tx
}

fn pick_folder(title: &str) -> Option<String> {
    rep::escolher_arquivo("MP_TESTE_PASTA", || rfd::FileDialog::new().set_title(title).pick_folder()).map(|p| p.to_string_lossy().into_owned())
}

/// Janela "Abrir arquivo(s)". Em teste nenhuma janela abre: valem os caminhos da variável.
fn pick_media() -> Option<Vec<PathBuf>> {
    if fluent::em_teste() {
        return std::env::var("MP_TESTE_ABRIR").ok().map(|v| v.split('|').map(PathBuf::from).collect());
    }
    let mut exts: Vec<&str> = library::AUDIO_EXTS.to_vec();
    exts.extend_from_slice(library::VIDEO_EXTS);
    exts.extend_from_slice(listas::LER);
    rfd::FileDialog::new()
        .set_title("Abrir arquivo(s)")
        .add_filter("Arquivos de mídia", &exts)
        .add_filter("Áudio", library::AUDIO_EXTS)
        .add_filter("Vídeo", library::VIDEO_EXTS)
        .add_filter("Playlists", listas::LER)
        .pick_files()
}

/// O número da janela para o Windows (painel de mídia, transmissão).
fn janela_nativa(ui: &App) -> Option<isize> {
    use slint::winit_030::WinitWindowAccessor;
    use slint::winit_030::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    ui.window()
        .with_winit_window(|w| match w.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
            _ => None,
        })
        .flatten()
}

fn main() -> Result<(), slint::PlatformError> {
    // Instância única: arquivos abertos com o app já aberto vão para a fila dele.
    let first = fluent::single_instance("media-player", |args: Vec<String>| {
        let paths: Vec<PathBuf> = args.iter().map(PathBuf::from).filter(|p| p.exists()).collect();
        with_state(|s| {
            if !paths.is_empty() {
                s.add_paths(paths);
            }
            fluent::bring_to_front(s.ui().window());
        });
    });
    if !first {
        return Ok(());
    }
    let ui = App::new()?;
    fluent::maktub!(ui);

    let settings = store::load_settings();
    let index = library::load_index();
    let mut tracks = index.tracks;
    tracks.retain(|t| !settings.ocultos.contains(&t.path));
    let mut videos = index.videos;
    videos.retain(|v| !settings.ocultos.contains(&v.path));
    tracks.sort_by_key(|t| lower(&t.title));
    let state = Rc::new(RefCell::new(State {
        ui: ui.as_weak(),
        audio: audio::Audio::new(if settings.mudo { 0.0 } else { settings.volume }, Some(settings.saida.clone()).filter(|s| !s.is_empty())),
        settings,
        tracks,
        videos,
        playlists: store::load_playlists(),
        scanning: false,
        varrer_de_novo: false,
        versao_indice: index.versao,
        generos: Vec::new(),
        genero: None,
        video_view: Vec::new(),
        detail_pos: Vec::new(),
        x: rep::Extras::new(),
        menu: (0, 0),
        sujo: false,
        search: String::new(),
        song_view: Vec::new(),
        albums: Vec::new(),
        artists: Vec::new(),
        detail: Vec::new(),
        detail_kind: 0,
        detail_playlist: None,
        recent: Vec::new(),
        queue: Vec::new(),
        unshuffled: None,
        cur: None,
        video: None,
        playing: false,
        duration: 0.0,
        muted: false,
        fails: 0,
        images: HashMap::new(),
        requested: Default::default(),
        loader: spawn_image_loader(),
        detail_cover: None,
        smtc: None,
        smtc_path: String::new(),
        smtc_playing: None,
        smtc_timeline: None,
    }));
    STATE.with(|s| *s.borrow_mut() = Some(state.clone()));

    with_state(|s| {
        s.push_settings();
        s.iniciar_opcoes();
    });
    rep::ligar(&ui);
    // Carrega a biblioteca em cache depois que a janela aparece.
    Timer::single_shot(Duration::from_millis(1), || {
        with_state(|s| {
            s.rebuild_library();
            s.push_playlists();
            s.push_recent();
            s.push_now_playing();
            s.push_queue();
            s.start_scan();
            s.procurar_leitores();
        })
    });
    // Para prints de revisão em builds de depuração: MP_PAGINA=pagina[.aba]
    #[cfg(debug_assertions)]
    if let Ok(p) = std::env::var("MP_PAGINA") {
        let mut it = p.split('.');
        if let Some(Ok(page)) = it.next().map(str::parse::<i32>) {
            ui.set_page(page);
            if page == 6 {
                Timer::single_shot(Duration::from_millis(300), || with_state(|s| s.open_group(true, 3)));
            }
        }
        if let Some(Ok(tab)) = it.next().map(str::parse::<i32>) {
            ui.set_music_tab(tab);
        }
    }

    // ---------------------------------------------------------------- callbacks
    ui.on_navigate(|p| {
        with_state(|s| {
            let ui = s.ui();
            if p == 1 && !s.search.is_empty() && ui.get_page() != 1 {
                // mantém o filtro
            }
            ui.set_page(p);
            if p == 9 && s.x.cd.is_empty() {
                s.procurar_leitores();
            }
        })
    });
    ui.on_search_edited(|t| {
        with_state(|s| {
            s.search = t.trim().to_string();
            s.rebuild_library();
            s.push_queue();
            let ui = s.ui();
            if !s.search.is_empty() && ui.get_page() != 1 {
                ui.set_page(1);
                ui.set_music_tab(0);
            }
        })
    });
    ui.on_play_song(|list, i| {
        with_state(|s| {
            if list == 2 {
                if (i as usize) < s.queue.len() {
                    s.cur = Some(i as usize);
                    s.start_current();
                }
            } else {
                let items = s.list(list);
                s.set_queue(items, i as usize, false);
            }
        })
    });
    ui.on_enqueue_song(|list, i| {
        with_state(|s| {
            if let Some(m) = s.item_da_lista(list, i as usize) {
                s.enqueue(vec![m], false);
                s.avisar_ok("Adicionado à fila");
            }
        })
    });
    ui.on_add_song_to(|list, i, p| {
        with_state(|s| {
            let Some(m) = s.item_da_lista(list, i as usize) else { return };
            if cd::caminho(&m.path).is_some() {
                s.avisar_erro("Faixas de CD só entram em playlists depois de copiadas");
                return;
            }
            if p < 0 {
                let n = s.playlists.len() + 1;
                let mut name = format!("Playlist {n}");
                let mut k = n;
                while s.playlists.iter().any(|pl| pl.name == name) {
                    k += 1;
                    name = format!("Playlist {k}");
                }
                s.playlists.push(Playlist { name, paths: vec![m.path] });
            } else if let Some(pl) = s.playlists.get_mut(p as usize) {
                pl.paths.push(m.path);
            }
            store::save_playlists(&s.playlists);
            s.push_playlists();
            s.avisar_ok("Adicionado à playlist");
            if let Some(dp) = s.detail_playlist {
                if s.detail_kind == 2 && s.ui().get_page() == 6 {
                    s.open_playlist(dp);
                }
            }
        })
    });
    ui.on_remove_song(|list, i| with_state(|s| s.tirar(list, i as usize)));
    ui.on_play_all(|list, shuffle| {
        with_state(|s| {
            let items = s.list(list);
            let start = if shuffle && !items.is_empty() { fastrand::usize(..items.len()) } else { 0 };
            s.set_queue(items, start, shuffle);
        })
    });
    ui.on_open_album(|i| with_state(|s| s.open_group(true, i as usize)));
    ui.on_open_artist(|i| with_state(|s| s.open_group(false, i as usize)));
    ui.on_play_album(|i| {
        with_state(|s| {
            if let Some(g) = s.albums.get(i as usize) {
                let items: Vec<Media> = g.items.iter().map(|&t| (&s.tracks[t]).into()).collect();
                s.set_queue(items, 0, false);
            }
        })
    });
    ui.on_play_artist(|i| {
        with_state(|s| {
            if let Some(g) = s.artists.get(i as usize) {
                let items: Vec<Media> = g.items.iter().map(|&t| (&s.tracks[t]).into()).collect();
                s.set_queue(items, 0, false);
            }
        })
    });
    ui.on_open_playlist(|i| with_state(|s| s.open_playlist(i as usize)));
    ui.on_play_playlist(|i| {
        with_state(|s| {
            if (i as usize) < s.playlists.len() {
                let items = s.playlist_media(i as usize);
                s.set_queue(items, 0, false);
            }
        })
    });
    ui.on_play_video(|i| {
        with_state(|s| {
            if let Some(m) = s.item_da_lista(3, i as usize) {
                s.set_queue(vec![m], 0, false);
            }
        })
    });
    ui.on_play_recent(|i| {
        with_state(|s| {
            if let Some(m) = s.recent.get(i as usize).cloned() {
                s.set_queue(vec![m], 0, false);
            }
        })
    });
    ui.on_open_files(|| {
        if let Some(files) = pick_media() {
            with_state(|s| s.open_paths(files));
        }
    });
    ui.on_adicionar_arquivos(|| {
        if let Some(files) = pick_media() {
            with_state(|s| s.add_paths(files));
        }
    });
    ui.on_open_folder(|| {
        if let Some(f) = pick_folder("Abrir pasta") {
            with_state(|s| s.open_paths(vec![PathBuf::from(f)]));
        }
    });
    ui.on_add_music_folder(|| {
        if let Some(f) = pick_folder("Adicionar pasta à biblioteca de música") {
            with_state(|s| {
                if !s.settings.music_folders.contains(&f) {
                    s.settings.music_folders.push(f);
                    store::save_settings(&s.settings);
                    fluent::tema::evento(fluent::tema::Evento::Ok);
                    s.push_settings();
                    s.start_scan();
                }
            });
        }
    });
    ui.on_remove_music_folder(|i| {
        with_state(|s| {
            if (i as usize) < s.settings.music_folders.len() {
                s.settings.music_folders.remove(i as usize);
                store::save_settings(&s.settings);
                s.push_settings();
                s.start_scan();
            }
        })
    });
    ui.on_add_video_folder(|| {
        if let Some(f) = pick_folder("Adicionar pasta à biblioteca de vídeos") {
            with_state(|s| {
                if !s.settings.video_folders.contains(&f) {
                    s.settings.video_folders.push(f);
                    store::save_settings(&s.settings);
                    fluent::tema::evento(fluent::tema::Evento::Ok);
                    s.push_settings();
                    s.start_scan();
                }
            });
        }
    });
    ui.on_remove_video_folder(|i| {
        with_state(|s| {
            if (i as usize) < s.settings.video_folders.len() {
                s.settings.video_folders.remove(i as usize);
                store::save_settings(&s.settings);
                s.push_settings();
                s.start_scan();
            }
        })
    });
    ui.on_rescan(|| with_state(|s| s.start_scan()));
    ui.on_create_playlist(|name| {
        with_state(|s| {
            s.playlists.push(Playlist { name: name.trim().to_string(), paths: Vec::new() });
            store::save_playlists(&s.playlists);
            s.push_playlists();
        })
    });
    ui.on_clear_queue(|| {
        with_state(|s| {
            s.stop_all();
            s.queue.clear();
            s.unshuffled = None;
            s.cur = None;
            s.playing = false;
            s.push_now_playing();
            s.push_queue();
        })
    });
    ui.on_toggle_play(|| with_state(|s| s.toggle_play()));
    ui.on_next(|| with_state(|s| s.next(false)));
    ui.on_prev(|| with_state(|s| s.prev()));
    ui.on_toggle_shuffle(|| with_state(|s| s.toggle_shuffle()));
    ui.on_cycle_repeat(|| {
        with_state(|s| {
            s.settings.repeat = (s.settings.repeat + 1) % 3;
            store::save_settings(&s.settings);
            s.ui().set_repeat(s.settings.repeat);
        })
    });
    ui.on_seek(|v| with_state(|s| s.seek(v as f64)));
    ui.on_volume_changed(|v| {
        with_state(|s| {
            s.settings.volume = (v / 100.0).clamp(0.0, 1.0);
            s.muted = false;
            s.apply_volume();
        })
    });
    ui.on_toggle_mute(|| {
        with_state(|s| {
            s.muted = !s.muted;
            s.apply_volume();
        })
    });
    ui.on_toggle_fullscreen(|| {
        with_state(|s| {
            let ui = s.ui();
            let fs = !ui.get_fullscreen();
            ui.set_fullscreen(fs);
            ui.window().set_fullscreen(fs);
            if fs && s.current().is_some() {
                ui.set_page(7);
            }
        })
    });
    ui.on_show_now_playing(|| with_state(|s| s.ui().set_page(7)));
    ui.on_volume_step(|d| with_state(|s| s.change_volume(d / 100.0)));

    // ---------------------------------------------------------------- teclas de mídia (SMTC)
    fluent::when_native(&ui, |ui| {
        // Em teste o painel de mídia do Windows do dono não pode mudar.
        if fluent::em_teste() {
            return;
        }
        let Some(hwnd) = janela_nativa(ui) else { return };
        // `when_native` pode chamar isto mais de uma vez (o timer dele dispara de
        // novo antes de parar): só liga os controles uma vez.
        let mut ja = false;
        with_state(|s| ja = s.smtc.is_some());
        if ja {
            return;
        }
        match smtc::Smtc::new(hwnd, |cmd| {
            let _ = slint::invoke_from_event_loop(move || with_state(|s| s.smtc_command(cmd)));
        }) {
            Ok(sm) => with_state(|s| {
                s.smtc = Some(sm);
                s.smtc_path = "\0".into(); // força o primeiro envio
                s.sync_smtc();
            }),
            Err(e) => eprintln!("painel de mídia do Windows indisponível: {e}"),
        }
    });

    // ---------------------------------------------------------------- timers
    let tick = Timer::default();
    tick.start(TimerMode::Repeated, Duration::from_millis(100), || with_state(|s| s.tick()));
    let frames = Timer::default();
    frames.start(TimerMode::Repeated, Duration::from_millis(10), || with_state(|s| s.take_frame()));
    // Salva o volume de vez em quando (evita gravar a cada movimento do controle).
    let saver = Timer::default();
    let last_vol = RefCell::new(-1.0f32);
    saver.start(TimerMode::Repeated, Duration::from_secs(2), move || {
        with_state(|s| {
            if *last_vol.borrow() != s.settings.volume || s.sujo {
                if *last_vol.borrow() >= 0.0 || s.sujo {
                    s.sujo = false;
                    store::save_settings(&s.settings);
                }
                *last_vol.borrow_mut() = s.settings.volume;
            }
        })
    });

    // ---------------------------------------------------------------- arrastar e soltar
    {
        use slint::winit_030::{EventResult, WinitWindowAccessor, winit};
        let pending: Rc<RefCell<Vec<PathBuf>>> = Rc::default();
        let batch = Rc::new(Timer::default());
        // Tela inteira: controles e cursor somem após 3 s sem mexer o mouse.
        let last_move = Rc::new(std::cell::Cell::new(std::time::Instant::now()));
        let last_pos = Rc::new(std::cell::Cell::new((f64::NAN, f64::NAN)));
        let over_bar = Rc::new(std::cell::Cell::new(false));
        let set_hidden = |ui: &App, hide: bool| {
            if ui.get_controls_hidden() != hide {
                ui.set_controls_hidden(hide);
                ui.window().with_winit_window(|w| w.set_cursor_visible(!hide));
            }
        };
        {
            let (last_move, over_bar) = (last_move.clone(), over_bar.clone());
            let weak = ui.as_weak();
            let idle = Timer::default();
            idle.start(TimerMode::Repeated, Duration::from_millis(250), move || {
                let Some(ui) = weak.upgrade() else { return };
                let immersive = ui.get_fullscreen() && ui.get_page() == 7;
                let hide = immersive && !over_bar.get() && last_move.get().elapsed() >= Duration::from_secs(3);
                set_hidden(&ui, hide);
            });
            std::mem::forget(idle); // vive enquanto o app estiver aberto
        }
        let weak = ui.as_weak();
        ui.window().on_winit_window_event(move |w, ev| {
            if let winit::event::WindowEvent::CursorMoved { position, .. } = ev {
                let (lx, ly) = last_pos.get();
                // O Windows às vezes repete a mesma posição: só conta movimento real.
                if lx.is_nan() || (position.x - lx).abs() > 1.0 || (position.y - ly).abs() > 1.0 {
                    last_pos.set((position.x, position.y));
                    last_move.set(std::time::Instant::now());
                    let bar = 120.0 * w.scale_factor() as f64;
                    over_bar.set(position.y > w.size().height as f64 - bar);
                    if let Some(ui) = weak.upgrade() {
                        set_hidden(&ui, false);
                    }
                }
            }
            if let winit::event::WindowEvent::CursorLeft { .. } = ev {
                over_bar.set(false);
            }
            if let winit::event::WindowEvent::DroppedFile(p) = ev {
                pending.borrow_mut().push(p.clone());
                let pending = pending.clone();
                batch.start(TimerMode::SingleShot, Duration::from_millis(150), move || {
                    let files: Vec<PathBuf> = std::mem::take(&mut *pending.borrow_mut());
                    with_state(|s| s.open_paths(files));
                });
            }
            EventResult::Propagate
        });
    }

    // ---------------------------------------------------------------- linha de comando
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).filter(|p| p.exists()).collect();
    if !args.is_empty() {
        let weak = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(50), move || {
            let _ = weak;
            with_state(|s| s.open_paths(args));
        });
    }

    let r = fluent::run(&ui, fluent::Backdrop::Mica);
    with_state(|s| {
        s.stop_all();
        store::save_settings(&s.settings);
    });
    STATE.with(|s| *s.borrow_mut() = None);
    r
}
