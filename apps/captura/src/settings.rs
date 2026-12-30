//! Preferências salvas em JSON na pasta de dados local do app.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    /// 0 = retângulo, 1 = janela, 2 = tela inteira, 3 = forma livre.
    pub mode: i32,
    /// Atraso em segundos (0, 3, 5 ou 10).
    pub delay: i32,
    pub auto_copy: bool,
    pub auto_save: bool,
    pub pen_color: i32,
    pub pen_size: f32,
    pub hl_color: i32,
    pub hl_size: f32,
    /// 0 = seta, 1 = retângulo, 2 = elipse, 3 = linha.
    pub shape_kind: i32,
    pub shape_color: i32,
    pub shape_size: f32,
    pub text_color: i32,
    pub text_size: f32,
    /// 0 = foto (captura), 1 = vídeo (gravação de tela).
    pub kind: i32,
    /// Áudio da gravação (desligado por padrão).
    pub mic: bool,
    pub system_audio: bool,
    /// Ponteiro do mouse no vídeo.
    pub pointer: bool,
    /// Acertar os cantos da seleção antes de confirmar.
    pub adjust: bool,
    /// Gravações vão direto para a pasta; desligado, ficam provisórias até a pessoa salvar.
    pub auto_save_video: bool,
    /// Pastas escolhidas (vazio = a de costume).
    pub photo_dir: String,
    pub video_dir: String,
    pub ask_discard: bool,
    pub multi_window: bool,
    /// Contorno em toda captura.
    pub border: bool,
    pub border_color: i32,
    pub border_size: f32,
    pub shape_outline: bool,
    pub shape_fill: bool,
    pub shape_fill_color: i32,
    /// Opacidade das formas, em %.
    pub shape_opacity: f32,
    pub emoji: String,
    pub color_format: i32,
    /// Atalhos globais (desligados até a pessoa ligar) e início com o Windows.
    pub hotkeys: bool,
    pub prtsc: bool,
    pub autostart: bool,
    pub gif_fps: i32,
    pub gif_quality: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            mode: 0,
            delay: 0,
            auto_copy: true,
            auto_save: false,
            pen_color: 2,
            pen_size: 4.0,
            hl_color: 0,
            hl_size: 16.0,
            shape_kind: 0,
            shape_color: 2,
            shape_size: 4.0,
            text_color: 2,
            text_size: 20.0,
            kind: 0,
            mic: false,
            system_audio: false,
            pointer: true,
            adjust: false,
            auto_save_video: true,
            photo_dir: String::new(),
            video_dir: String::new(),
            ask_discard: true,
            multi_window: false,
            border: false,
            border_color: 0,
            border_size: 2.0,
            shape_outline: true,
            shape_fill: false,
            shape_fill_color: 4,
            shape_opacity: 100.0,
            emoji: "😀".into(),
            color_format: 0,
            hotkeys: false,
            prtsc: false,
            autostart: false,
            gif_fps: 1,
            gif_quality: 1,
        }
    }
}

fn path() -> PathBuf {
    fluent::data_dir("captura").join("config.json")
}

impl Settings {
    pub fn load() -> Self {
        let Ok(s) = std::fs::read_to_string(path()) else { return Self::default() };
        serde_json::from_str(&s).unwrap_or_else(|_| {
            // Ajustes estragados: guarda uma cópia antes de começar do zero.
            let _ = std::fs::copy(path(), path().with_extension("json.estragado"));
            Self::default()
        })
    }

    pub fn save(&self) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        crate::sistema::gravar_trocando(&path(), |t| std::fs::write(t, json).map_err(|e| e.to_string()))
    }

    pub fn pasta_fotos(&self) -> PathBuf {
        if self.photo_dir.is_empty() { screenshots_dir() } else { PathBuf::from(&self.photo_dir) }
    }

    pub fn pasta_videos(&self) -> PathBuf {
        if self.video_dir.is_empty() { crate::video::recordings_dir() } else { PathBuf::from(&self.video_dir) }
    }
}

/// Onde ficam as gravações que ainda não foram salvas (salvar automaticamente desligado).
pub fn pasta_provisoria() -> PathBuf {
    fluent::data_dir("captura").join("gravacoes-nao-salvas")
}

/// `%USERPROFILE%\Pictures\Capturas de tela` (ou a pasta Imagens redirecionada).
pub fn screenshots_dir() -> PathBuf {
    if crate::sistema::em_teste() {
        return fluent::data_dir("captura").join("Capturas de tela");
    }
    crate::capture::pictures_dir()
        .or_else(|| std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("Pictures")))
        .unwrap_or_else(std::env::temp_dir)
        .join("Capturas de tela")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_use_defaults() {
        let s: Settings = serde_json::from_str(r#"{"mode":1,"auto_save":true}"#).unwrap();
        assert_eq!(s.mode, 1);
        assert!(s.auto_save);
        assert!(s.auto_copy);
        assert_eq!(s.delay, 0);
        assert_eq!(s.kind, 0);
        assert!(!s.mic && !s.system_audio, "áudio da gravação começa desligado");
        assert!(!s.hotkeys && !s.prtsc && !s.autostart, "atalhos globais só por escolha da pessoa");
        assert!(s.auto_save_video, "quem já usava continua com a gravação salva sozinha");
        assert!(s.pasta_fotos().ends_with("Capturas de tela"));
    }
}
