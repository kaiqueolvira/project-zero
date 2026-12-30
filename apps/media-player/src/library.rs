//! Biblioteca local: varre pastas, lê tags e capas embutidas (lofty) e guarda um
//! índice em JSON. Nada é buscado na internet.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use lofty::prelude::*;
use serde::{Deserialize, Serialize};

pub const AUDIO_EXTS: &[&str] = &["mp3", "flac", "wav", "ogg", "oga", "m4a", "aac", "opus", "wma"];
/// Muda quando a leitura das informações ganha um campo novo.
pub const VERSAO: u32 = 2;
pub const VIDEO_EXTS: &[&str] = &["mp4", "m4v", "mkv", "avi", "wmv", "mov", "webm"];

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Track {
    pub path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub album_artist: String,
    pub year: Option<u32>,
    pub track_no: Option<u32>,
    #[serde(default)]
    pub disc: Option<u32>,
    pub duration: f64,
    pub cover: Option<String>,
    pub mtime: u64,
    #[serde(default)]
    pub genre: String,
    /// Quando entrou na biblioteca (segundos desde 1970).
    #[serde(default)]
    pub added: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Video {
    pub path: String,
    pub title: String,
    pub duration: f64,
    pub thumb: Option<String>,
    pub mtime: u64,
    #[serde(default)]
    pub added: u64,
}

#[derive(Serialize, Deserialize, Default)]
pub struct Index {
    /// Versão do que é lido dos arquivos; índice mais antigo é relido uma vez.
    #[serde(default)]
    pub versao: u32,
    pub tracks: Vec<Track>,
    pub videos: Vec<Video>,
}

pub fn has_ext(p: &Path, exts: &[&str]) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .map(|e| exts.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn is_video(p: &Path) -> bool {
    has_ext(p, VIDEO_EXTS)
}

fn mtime(p: &Path) -> u64 {
    std::fs::metadata(p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn criado(p: &Path) -> u64 {
    let t = std::fs::metadata(p).and_then(|m| m.created().or_else(|_| m.modified())).ok();
    t.and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0)
}

fn agora() -> u64 {
    std::time::SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn hash_str(s: &str) -> String {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.to_lowercase().hash(&mut h);
    format!("{:016x}", h.finish())
}

pub fn covers_dir() -> PathBuf {
    let d = fluent::data_dir("media-player").join("capas");
    let _ = std::fs::create_dir_all(&d);
    d
}

fn index_path() -> PathBuf {
    fluent::data_dir("media-player").join("biblioteca.json")
}

pub fn load_index() -> Index {
    crate::store::ler_json(&index_path())
}

pub fn save_index(idx: &Index) {
    if let Ok(s) = serde_json::to_string(idx) {
        let _ = crate::store::gravar_seguro(&index_path(), s.as_bytes());
    }
}

/// Salva uma miniatura (até 320 px) da imagem em `bytes` no cache de capas.
fn save_thumb(bytes: &[u8], key: &str) -> Option<String> {
    let out = covers_dir().join(format!("{key}.png"));
    if out.exists() {
        return Some(out.to_string_lossy().into_owned());
    }
    let img = image::load_from_memory(bytes).ok()?;
    let thumb = img.thumbnail(320, 320).to_rgb8();
    thumb.save(&out).ok()?;
    Some(out.to_string_lossy().into_owned())
}

fn folder_cover(dir: &Path, key: &str) -> Option<String> {
    for name in ["cover.jpg", "folder.jpg", "Folder.jpg", "Cover.jpg", "cover.png", "front.jpg", "AlbumArtSmall.jpg"] {
        let p = dir.join(name);
        if p.exists() {
            if let Ok(bytes) = std::fs::read(&p) {
                return save_thumb(&bytes, key);
            }
        }
    }
    None
}

fn file_stem(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Lê as tags de um arquivo de áudio. Nunca falha: usa o nome do arquivo quando
/// não há tags.
pub fn read_track(path: &Path) -> Track {
    let mut t = Track {
        path: path.to_string_lossy().into_owned(),
        title: file_stem(path),
        mtime: mtime(path),
        ..Default::default()
    };
    let mut picture: Option<Vec<u8>> = None;
    if has_ext(path, &["wma"]) {
        // O lofty não conhece WMA: o próprio Windows diz as informações.
        crate::shell::info_musica(path, &mut t);
    }
    if let Ok(tf) = lofty::read_from_path(path) {
        t.duration = tf.properties().duration().as_secs_f64();
        if let Some(tag) = tf.primary_tag().or_else(|| tf.first_tag()) {
            if let Some(v) = tag.title() {
                if !v.trim().is_empty() {
                    t.title = v.trim().to_string();
                }
            }
            t.artist = tag.artist().map(|s| s.trim().to_string()).unwrap_or_default();
            t.album = tag.album().map(|s| s.trim().to_string()).unwrap_or_default();
            t.album_artist = tag
                .get_string(&ItemKey::AlbumArtist)
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            t.year = tag.year();
            t.track_no = tag.track();
            t.disc = tag.disk();
            t.genre = tag.genre().map(|s| s.trim().to_string()).unwrap_or_default();
            let pics = tag.pictures();
            let pic = pics
                .iter()
                .find(|p| p.pic_type() == lofty::picture::PictureType::CoverFront)
                .or_else(|| pics.first());
            if let Some(p) = pic {
                picture = Some(p.data().to_vec());
            }
        }
    }
    let dir = path.parent().unwrap_or(Path::new(""));
    let key = if t.album.is_empty() {
        hash_str(&t.path)
    } else {
        hash_str(&format!("{}|{}", album_artist_of(&t), t.album))
    };
    t.cover = picture
        .and_then(|b| save_thumb(&b, &key))
        .or_else(|| folder_cover(dir, &hash_str(&dir.to_string_lossy())));
    t
}

/// Relê uma música logo depois de as informações dela mudarem: a capa ganha outro nome no
/// cache, para a antiga não continuar aparecendo.
pub fn read_track_novo(path: &Path) -> Track {
    let mut t = read_track(path);
    t.cover = None;
    if let Ok((_, Some(b))) = crate::etiquetas::ler(path) {
        t.cover = save_thumb(&b, &hash_str(&format!("{}|{}|{}", t.path, t.mtime, b.len())));
    }
    if t.cover.is_none() {
        let dir = path.parent().unwrap_or(Path::new(""));
        t.cover = folder_cover(dir, &hash_str(&dir.to_string_lossy()));
    }
    t
}

fn virar(v: &mut [usize], inversa: bool) {
    if inversa {
        v.reverse();
    }
}

/// Vazio vai para o fim, como no original.
fn texto(s: &str) -> (bool, String) {
    let n = norm(s);
    (n.is_empty(), n)
}

/// 0 título, 1 artista, 2 álbum, 3 data de adição (mais novas primeiro), 4 gênero, 5 duração.
pub fn ordenar_musicas(t: &[Track], v: &mut [usize], ordem: i32, inversa: bool) {
    let disco = |t: &Track| (t.disc.unwrap_or(1), t.track_no.unwrap_or(999));
    match ordem {
        1 => v.sort_by_cached_key(|&i| (texto(&t[i].artist), texto(&t[i].album), disco(&t[i]), norm(&t[i].title))),
        2 => v.sort_by_cached_key(|&i| (texto(&t[i].album), disco(&t[i]), norm(&t[i].title))),
        3 => v.sort_by_cached_key(|&i| (std::cmp::Reverse(t[i].added), norm(&t[i].title))),
        4 => v.sort_by_cached_key(|&i| (texto(&t[i].genre), norm(&t[i].title))),
        5 => v.sort_by_cached_key(|&i| ((t[i].duration * 1000.0) as u64, norm(&t[i].title))),
        _ => v.sort_by_cached_key(|&i| norm(&t[i].title)),
    }
    virar(v, inversa);
}

/// 0 nome, 1 data de adição (mais novos primeiro), 2 duração.
pub fn ordenar_videos(t: &[Video], v: &mut [usize], ordem: i32, inversa: bool) {
    match ordem {
        1 => v.sort_by_cached_key(|&i| (std::cmp::Reverse(t[i].added), norm(&t[i].title))),
        2 => v.sort_by_cached_key(|&i| ((t[i].duration * 1000.0) as u64, norm(&t[i].title))),
        _ => v.sort_by_cached_key(|&i| norm(&t[i].title)),
    }
    virar(v, inversa);
}

/// 0 título, 1 artista, 2 ano (mais novos primeiro), 3 data de adição (mais novos primeiro).
pub fn ordenar_albuns<G>(t: &[Track], v: &mut [G], campos: impl Fn(&G) -> (&String, &String, &Vec<usize>), ordem: i32, inversa: bool) {
    v.sort_by_cached_key(|g| {
        let (titulo, artista, itens) = campos(g);
        let num = match ordem {
            2 => itens.iter().filter_map(|&i| t[i].year).max().unwrap_or(0) as u64,
            3 => itens.iter().map(|&i| t[i].added).max().unwrap_or(0),
            _ => 0,
        };
        (std::cmp::Reverse(num), if ordem == 1 { norm(artista) } else { String::new() }, norm(titulo))
    });
    if inversa {
        v.reverse();
    }
}

pub fn album_artist_of(t: &Track) -> String {
    if !t.album_artist.is_empty() {
        t.album_artist.clone()
    } else {
        t.artist.clone()
    }
}

pub fn walk(folders: &[String], exts: &[&str]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for f in folders {
        for e in walkdir::WalkDir::new(f).follow_links(true).into_iter().flatten() {
            if e.file_type().is_file() && has_ext(e.path(), exts) {
                out.push(e.into_path());
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Varre as pastas de música reaproveitando o índice antigo para arquivos que
/// não mudaram.
pub fn scan_music(folders: &[String], old: &[Track], versao: u32) -> Vec<Track> {
    let primeira = old.is_empty() || versao < VERSAO;
    let prev: HashMap<&str, &Track> = old.iter().map(|t| (t.path.as_str(), t)).collect();
    walk(folders, AUDIO_EXTS)
        .into_iter()
        .map(|p| {
            let key = p.to_string_lossy();
            match prev.get(key.as_ref()) {
                Some(t) if versao == VERSAO && t.mtime == mtime(&p) && t.cover.as_ref().is_none_or(|c| Path::new(c).exists()) => (*t).clone(),
                v => {
                    let mut t = read_track(&p);
                    // Na primeira vez vale a data do arquivo; depois, o dia em que apareceu.
                    t.added = v.map(|v| v.added).filter(|a| *a > 0).unwrap_or_else(|| if primeira { criado(&p) } else { agora() });
                    t
                }
            }
        })
        .collect()
}

pub fn scan_videos(folders: &[String], old: &[Video], versao: u32) -> Vec<Video> {
    let primeira = old.is_empty() || versao < VERSAO;
    let prev: HashMap<&str, &Video> = old.iter().map(|t| (t.path.as_str(), t)).collect();
    let paths = walk(folders, VIDEO_EXTS);
    let _com = crate::shell::ComGuard::new();
    paths
        .into_iter()
        .map(|p| {
            let key = p.to_string_lossy().into_owned();
            if let Some(v) = prev.get(key.as_str()) {
                if v.mtime == mtime(&p) && v.thumb.as_ref().is_some_and(|c| Path::new(c).exists()) {
                    let mut v = (*v).clone();
                    if v.added == 0 {
                        v.added = criado(&p);
                    }
                    return v;
                }
            }
            let added = prev.get(key.as_str()).map(|v| v.added).filter(|a| *a > 0).unwrap_or_else(|| if primeira { criado(&p) } else { agora() });
            let thumb_path = covers_dir().join(format!("v_{}.png", hash_str(&key)));
            let mut duration = 0.0;
            let mut thumb = None;
            if let Some(info) = crate::shell::video_info(&p, 400) {
                duration = info.duration;
                if let Some((w, h, rgba)) = info.thumb {
                    if image::save_buffer(&thumb_path, &rgba, w, h, image::ExtendedColorType::Rgba8).is_ok() {
                        thumb = Some(thumb_path.to_string_lossy().into_owned());
                    }
                }
            }
            Video { title: file_stem(&p), path: key, duration, thumb, mtime: mtime(&p), added }
        })
        .collect()
}

pub fn fmt_time(secs: f64) -> String {
    if !secs.is_finite() || secs <= 0.0 {
        return "0:00".into();
    }
    let s = secs as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

// ---------------------------------------------------------------- agrupamento

/// Normaliza para comparar nomes: minúsculas, espaços colapsados e aspas/traços
/// tipográficos trocados pelos simples.
pub fn norm(s: &str) -> String {
    let s: String = s
        .chars()
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' | '\u{00B4}' | '`' => '\'',
            '\u{201C}' | '\u{201D}' => '"',
            '\u{2010}'..='\u{2015}' => '-',
            _ => c,
        })
        .collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Artista principal: tira participações ("feat.", "ft.", "featuring", "part.")
/// do fim do nome, com ou sem parênteses/colchetes.
pub fn primary_artist(s: &str) -> String {
    // Só ASCII: mantém os mesmos índices de bytes de `s`.
    let lower = s.to_ascii_lowercase();
    let mut cut = s.len();
    for marker in [" feat. ", " feat ", " ft. ", " ft ", " featuring ", " part. ", "(feat", "[feat", "(ft.", "[ft.", "(featuring", "(part."] {
        if let Some(i) = lower.find(marker) {
            cut = cut.min(i);
        }
    }
    s[..cut].trim().trim_end_matches(['(', '[', '-', ',']).trim().to_string()
}

/// `true` para pastas do tipo "CD1", "Disc 2", "Disco 01".
fn is_disc_folder(name: &str) -> bool {
    let n = norm(name);
    for prefix in ["cd", "disc", "disco", "disk"] {
        if let Some(rest) = n.strip_prefix(prefix) {
            let rest = rest.trim_start_matches([' ', '-', '_', '.']);
            if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) {
                return true;
            }
        }
    }
    false
}

/// Tira do nome do álbum indicações de disco: "Álbum (Disc 1)", "Álbum [CD 2]",
/// "Álbum - Disco 1".
pub fn album_base_title(album: &str) -> String {
    let t = album.trim();
    let lower = t.to_ascii_lowercase();
    for open in ['(', '['] {
        if let Some(i) = lower.rfind(open) {
            let inner = lower[i + 1..].trim_end_matches([')', ']']);
            if is_disc_folder(inner) {
                return t[..i].trim().to_string();
            }
        }
    }
    if let Some(i) = lower.rfind(" - ") {
        if is_disc_folder(&lower[i + 3..]) {
            return t[..i].trim().to_string();
        }
    }
    t.to_string()
}

/// Pasta do álbum (sobe um nível quando a pasta é "CD1", "Disc 2"…), normalizada.
fn album_dir(path: &str) -> String {
    let p = Path::new(path);
    let mut dir = p.parent().unwrap_or(Path::new(""));
    if dir.file_name().is_some_and(|n| is_disc_folder(&n.to_string_lossy())) {
        dir = dir.parent().unwrap_or(dir);
    }
    norm(&dir.to_string_lossy().replace('/', "\\"))
}

pub struct AlbumGroup {
    pub title: String,
    pub artist: String,
    pub items: Vec<usize>,
}

/// Agrupa as faixas `idx` de `tracks` em álbuns.
///
/// A chave é o nome do álbum normalizado mais o artista do álbum (album artist),
/// quando existe em alguma faixa daquele álbum/pasta; senão, a pasta do álbum.
/// Assim faixas com artistas diferentes ("feat.", coletâneas) não viram álbuns
/// repetidos, e dois álbuns homônimos de artistas diferentes não se misturam.
pub fn group_albums(tracks: &[Track], idx: &[usize]) -> Vec<AlbumGroup> {
    let title_key = |t: &Track| norm(&album_base_title(&t.album));
    // 1ª passada: artista do álbum conhecido por (álbum, pasta).
    let mut aa_by_dir: HashMap<(String, String), String> = HashMap::new();
    for &i in idx {
        let t = &tracks[i];
        if !t.album_artist.trim().is_empty() {
            aa_by_dir
                .entry((title_key(t), album_dir(&t.path)))
                .or_insert_with(|| norm(&primary_artist(&t.album_artist)));
        }
    }
    // 2ª passada: chave final.
    let mut groups: HashMap<(String, String), Vec<usize>> = HashMap::new();
    for &i in idx {
        let t = &tracks[i];
        let tk = title_key(t);
        let dir = album_dir(&t.path);
        let aa = if t.album_artist.trim().is_empty() {
            aa_by_dir.get(&(tk.clone(), dir.clone())).cloned().unwrap_or_default()
        } else {
            norm(&primary_artist(&t.album_artist))
        };
        let second = if !aa.is_empty() && !tk.is_empty() { format!("aa:{aa}") } else { format!("dir:{dir}") };
        groups.entry((tk, second)).or_default().push(i);
    }
    let mut out: Vec<AlbumGroup> = groups
        .into_values()
        .map(|mut items| {
            items.sort_by_key(|&i| {
                let t = &tracks[i];
                (t.disc.unwrap_or(1), t.track_no.unwrap_or(999), norm(&t.title))
            });
            let first = &tracks[items[0]];
            let title = album_base_title(&first.album);
            let title = if title.is_empty() { "Álbum desconhecido".to_string() } else { title };
            AlbumGroup { title, artist: album_display_artist(tracks, &items), items }
        })
        .collect();
    out.sort_by_cached_key(|g| (norm(&g.title), norm(&g.artist)));
    out
}

/// Artista mostrado no álbum: o artista do álbum mais frequente; sem ele, o
/// artista principal comum a todas as faixas, ou "Vários artistas".
pub fn album_display_artist(tracks: &[Track], items: &[usize]) -> String {
    let mut counts: Vec<(String, String, usize)> = Vec::new();
    for &i in items {
        let aa = tracks[i].album_artist.trim();
        if aa.is_empty() {
            continue;
        }
        let k = norm(&primary_artist(aa));
        match counts.iter_mut().find(|c| c.0 == k) {
            Some(c) => c.2 += 1,
            None => counts.push((k, aa.to_string(), 1)),
        }
    }
    if let Some(best) = counts.iter().max_by_key(|c| c.2) {
        return best.1.clone();
    }
    let mut names = items.iter().map(|&i| primary_artist(&tracks[i].artist)).filter(|a| !a.is_empty());
    let Some(first) = names.next() else { return String::new() };
    let k = norm(&first);
    if names.all(|a| norm(&a) == k) { first } else { "Vários artistas".into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tr(path: &str, album: &str, artist: &str, aa: &str, n: u32) -> Track {
        Track {
            path: path.into(),
            title: format!("Faixa {n}"),
            artist: artist.into(),
            album: album.into(),
            album_artist: aa.into(),
            track_no: Some(n),
            ..Default::default()
        }
    }

    fn group(tracks: &[Track]) -> Vec<AlbumGroup> {
        let idx: Vec<usize> = (0..tracks.len()).collect();
        group_albums(tracks, &idx)
    }

    #[test]
    fn feat_sem_album_artist_vira_um_album() {
        let t = vec![
            tr(r"C:\M\Banda\Disco\01.mp3", "Disco", "Banda", "", 1),
            tr(r"C:\M\Banda\Disco\02.mp3", "Disco", "Banda feat. Fulano", "", 2),
            tr(r"C:\M\Banda\Disco\03.mp3", "Disco", "Banda (feat. Ciclano)", "", 3),
        ];
        let g = group(&t);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].artist, "Banda");
        assert_eq!(g[0].items, vec![0, 1, 2]);
    }

    #[test]
    fn maiusculas_e_espacos_nao_duplicam() {
        let t = vec![
            tr(r"C:\M\A\01.mp3", "Meu  Álbum", "X", "Artista", 1),
            tr(r"C:\M\A\02.mp3", "meu álbum ", "Y", "ARTISTA", 2),
        ];
        assert_eq!(group(&t).len(), 1);
    }

    #[test]
    fn coletanea_com_album_artist_em_pastas_diferentes() {
        let t = vec![
            tr(r"C:\M\Hits\CD1\01.mp3", "Hits (Disc 1)", "A", "Vários", 1),
            tr(r"C:\M\Outra\02.mp3", "Hits", "B", "Vários", 2),
        ];
        let g = group(&t);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].title, "Hits");
    }

    #[test]
    fn coletanea_sem_album_artist_agrupa_pela_pasta() {
        let t = vec![
            tr(r"C:\M\Verao\01.mp3", "Verão 2020", "A", "", 1),
            tr(r"C:\M\Verao\02.mp3", "Verão 2020", "B", "", 2),
            tr(r"C:\M\Verao\03.mp3", "Verão 2020", "C", "", 3),
        ];
        let g = group(&t);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].artist, "Vários artistas");
    }

    #[test]
    fn album_artist_parcial_e_herdado_na_mesma_pasta() {
        let t = vec![
            tr(r"C:\M\D\01.mp3", "D", "Banda", "Banda", 1),
            tr(r"C:\M\D\02.mp3", "D", "Banda & Amigo", "", 2),
        ];
        assert_eq!(group(&t).len(), 1);
    }

    #[test]
    fn homonimos_de_artistas_diferentes_ficam_separados() {
        let t = vec![
            tr(r"C:\M\X\Greatest Hits\01.mp3", "Greatest Hits", "X", "X", 1),
            tr(r"C:\M\Y\Greatest Hits\01.mp3", "Greatest Hits", "Y", "Y", 1),
            tr(r"C:\M\Z\Greatest Hits\01.mp3", "Greatest Hits", "Z", "", 1),
            tr(r"C:\M\W\Greatest Hits\01.mp3", "Greatest Hits", "W", "", 1),
        ];
        assert_eq!(group(&t).len(), 4);
    }

    #[test]
    fn discos_em_subpastas_sao_o_mesmo_album() {
        let mut a = tr(r"C:\M\Duplo\CD1\01.mp3", "Duplo", "B", "", 1);
        let mut b = tr(r"C:\M\Duplo\CD2\01.mp3", "Duplo", "B", "", 1);
        a.disc = Some(1);
        b.disc = Some(2);
        let g = group(&[b, a]);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].items, vec![1, 0], "disco 1 antes do disco 2");
    }

    #[test]
    fn sem_nome_de_album_agrupa_por_pasta() {
        let t = vec![
            tr(r"C:\M\Soltas\a.mp3", "", "A", "", 1),
            tr(r"C:\M\Soltas\b.mp3", "", "B", "", 2),
            tr(r"C:\M\Outras\c.mp3", "", "C", "C", 1),
        ];
        let g = group(&t);
        assert_eq!(g.len(), 2);
        assert!(g.iter().all(|g| g.title == "Álbum desconhecido"));
    }

    #[test]
    fn artista_principal() {
        assert_eq!(primary_artist("Banda feat. Fulano"), "Banda");
        assert_eq!(primary_artist("Banda (Feat. Fulano)"), "Banda");
        assert_eq!(primary_artist("Banda ft. X"), "Banda");
        assert_eq!(primary_artist("Fit for Rivals"), "Fit for Rivals");
        assert_eq!(album_base_title("Álbum [CD 2]"), "Álbum");
        assert_eq!(album_base_title("Álbum - Disco 1"), "Álbum");
        assert_eq!(album_base_title("Live (2001)"), "Live (2001)");
    }

    #[test]
    fn ordens_da_biblioteca() {
        let t = |title: &str, artist: &str, genre: &str, added, duration| Track { title: title.into(), artist: artist.into(), genre: genre.into(), added, duration, ..Default::default() };
        let ts = [t("Zebra", "beta", "Rock", 1, 30.0), t("amora", "", "Pop", 3, 10.0), t("Mel", "Alfa", "", 2, 20.0)];
        let ord = |o, inv| {
            let mut v = vec![0, 1, 2];
            ordenar_musicas(&ts, &mut v, o, inv);
            v
        };
        assert_eq!(ord(0, false), [1, 2, 0]);
        assert_eq!(ord(0, true), [0, 2, 1]);
        assert_eq!(ord(1, false), [2, 0, 1]); // sem artista por último
        assert_eq!(ord(3, false), [1, 2, 0]);
        assert_eq!(ord(4, false), [1, 0, 2]);
        assert_eq!(ord(5, false), [1, 2, 0]);
    }
}
