//! Configurações, playlists e itens recentes, guardados em JSON na pasta de dados.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde::de::DeserializeOwned;

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings {
    pub music_folders: Vec<String>,
    pub video_folders: Vec<String>,
    pub volume: f32,
    pub shuffle: bool,
    pub repeat: i32,
    pub recent: Vec<String>,
    // Daqui para baixo: acrescentados depois (arquivos antigos não têm e usam o padrão).
    pub mudo: bool,
    pub eq_ligado: bool,
    pub eq_predefinido: String,
    pub eq_ganhos: [f32; 10],
    pub eq_pre: f32,
    /// Dispositivo de saída escolhido; vazio é o padrão do Windows.
    pub saida: String,
    pub leg_ligada: bool,
    /// 0 pequeno, 1 médio, 2 grande, 3 enorme.
    pub leg_tamanho: i32,
    /// 0 branco, 1 amarelo, 2 verde, 3 azul.
    pub leg_cor: i32,
    /// 0 sem fundo (contorno), 1 meio transparente, 2 preto.
    pub leg_fundo: i32,
    /// 0 título, 1 artista, 2 álbum, 3 data de adição, 4 gênero, 5 duração.
    pub ordem: i32,
    pub ordem_inversa: bool,
    /// 0 nome, 1 data de adição, 2 duração.
    pub ordem_videos: i32,
    /// 0 título, 1 artista, 2 ano, 3 data de adição.
    pub ordem_albuns: i32,
    /// Itens tirados da biblioteca (os arquivos continuam no disco).
    pub ocultos: Vec<String>,
    /// 0 ajustar, 1 preencher, 2 esticar.
    pub ajuste_video: i32,
    pub continuar_videos: bool,
    pub copia_formato: i32,
}

impl Default for Settings {
    fn default() -> Self {
        // Em teste a biblioteca é a pasta indicada, nunca a do dono do computador.
        let (musicas, videos) = if fluent::em_teste() || cfg!(test) {
            let v: Vec<String> = std::env::var("MP_TESTE_MIDIA").into_iter().collect();
            (v.clone(), v)
        } else {
            let home = PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default());
            let p = |n: &str| vec![home.join(n).to_string_lossy().into_owned()];
            (p("Music"), p("Videos"))
        };
        Settings {
            music_folders: musicas,
            video_folders: videos,
            volume: 0.8,
            shuffle: false,
            repeat: 0,
            recent: Vec::new(),
            mudo: false,
            eq_ligado: false,
            eq_predefinido: "Plano".into(),
            eq_ganhos: [0.0; 10],
            eq_pre: 0.0,
            saida: String::new(),
            leg_ligada: true,
            leg_tamanho: 1,
            leg_cor: 0,
            leg_fundo: 0,
            ordem: 0,
            ordem_inversa: false,
            ordem_videos: 0,
            ordem_albuns: 0,
            ocultos: Vec::new(),
            ajuste_video: 0,
            continuar_videos: true,
            copia_formato: 0,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Playlist {
    pub name: String,
    pub paths: Vec<String>,
}

fn file(name: &str) -> PathBuf {
    fluent::data_dir("media-player").join(name)
}

fn load<T: DeserializeOwned + Default>(name: &str) -> T {
    ler_json(&file(name))
}

/// Lê um JSON. Se o arquivo existir mas estiver estragado, guarda uma cópia antes de o app
/// começar do zero, para nada ser perdido na próxima gravação.
pub fn ler_json<T: DeserializeOwned + Default>(p: &Path) -> T {
    let Ok(s) = std::fs::read_to_string(p) else { return T::default() };
    serde_json::from_str(&s).unwrap_or_else(|e| {
        eprintln!("{}: {e}", p.display());
        let _ = std::fs::copy(p, p.with_extension("json.estragado"));
        T::default()
    })
}

/// Grava num arquivo ao lado e troca de uma vez: queda de energia não deixa pela metade.
pub fn gravar_seguro(p: &Path, b: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut nome = p.file_name().unwrap_or_default().to_os_string();
    nome.push(format!(".{}.tmp", std::process::id()));
    let tmp = p.with_file_name(nome);
    let r = std::fs::File::create(&tmp)
        .and_then(|mut f| f.write_all(b).and_then(|()| f.sync_all()))
        .and_then(|()| std::fs::rename(&tmp, p));
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r
}

fn save<T: Serialize>(name: &str, v: &T) {
    if let Ok(s) = serde_json::to_string_pretty(v) {
        if let Err(e) = gravar_seguro(&file(name), s.as_bytes()) {
            eprintln!("não deu para gravar {name}: {e}");
        }
    }
}

pub fn load_settings() -> Settings {
    load("configuracoes.json")
}

pub fn save_settings(s: &Settings) {
    save("configuracoes.json", s)
}

pub fn load_playlists() -> Vec<Playlist> {
    load("playlists.json")
}

pub fn save_playlists(p: &[Playlist]) {
    save("playlists.json", &p)
}

/// Onde cada vídeo parou.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Paradas {
    /// Do mais recente para o mais antigo: (caminho, segundo).
    pub itens: Vec<(String, f64)>,
}

impl Paradas {
    /// Guarda o ponto; no começo e no fim do vídeo não há o que continuar.
    pub fn marcar(&mut self, caminho: &str, pos: f64, dur: f64) {
        self.itens.retain(|(c, _)| c != caminho);
        if pos >= 10.0 && dur > 0.0 && pos < dur - (dur * 0.05).clamp(5.0, 180.0) {
            self.itens.insert(0, (caminho.to_string(), pos));
            self.itens.truncate(500);
        }
    }

    pub fn de(&self, caminho: &str) -> f64 {
        self.itens.iter().find(|(c, _)| c == caminho).map(|i| i.1).unwrap_or(0.0)
    }
}

pub fn load_paradas() -> Paradas {
    load("continuar.json")
}

pub fn save_paradas(p: &Paradas) {
    save("continuar.json", p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ajustes_antigos_continuam_abrindo() {
        let s: Settings = serde_json::from_str(r#"{"music_folders":["C:\\M"],"video_folders":[],"volume":0.3,"shuffle":true,"repeat":2,"recent":["a"]}"#).unwrap();
        assert_eq!((s.music_folders[0].as_str(), s.volume, s.repeat, s.recent.len()), (r"C:\M", 0.3, 2, 1));
        assert_eq!((s.eq_ligado, s.leg_tamanho, s.eq_predefinido.as_str()), (false, 1, "Plano"));
        let p: Vec<Playlist> = serde_json::from_str(r#"[{"name":"x","paths":["a","b"]}]"#).unwrap();
        assert_eq!(p[0].paths.len(), 2);
    }

    #[test]
    fn arquivo_estragado_vira_copia() {
        let d = std::env::temp_dir().join(format!("mp-json-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("playlists.json");
        std::fs::write(&p, "[{\"name\":").unwrap();
        assert!(ler_json::<Vec<Playlist>>(&p).is_empty());
        assert!(d.join("playlists.json.estragado").exists());
        gravar_seguro(&p, b"[]").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"[]");
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 2);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn continuar_de_onde_parou() {
        let mut p = Paradas::default();
        p.marcar("a", 60.0, 600.0);
        assert_eq!(p.de("a"), 60.0);
        p.marcar("a", 590.0, 600.0);
        assert_eq!(p.de("a"), 0.0, "no fim não continua");
        p.marcar("b", 4.0, 600.0);
        assert_eq!(p.de("b"), 0.0);
    }
}
