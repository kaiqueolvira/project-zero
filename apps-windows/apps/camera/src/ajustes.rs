//! Ajustes do app gravados em `configuracoes.json`. Todo campo novo tem valor padrão: arquivos
//! de versões antigas continuam abrindo.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::arquivos;
use crate::capture::{PROPORCOES, modo};
use crate::controles::Guardado;
use crate::formats::CameraPrefs;

pub const LAPSOS: [u32; 7] = [1, 2, 5, 10, 30, 60, 300];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub mirror: bool,
    pub grid: bool,
    pub timer: u32,
    pub video_mode: bool,
    pub camera: Option<String>,
    /// Qualidade de foto e de vídeo escolhida para cada câmera (pelo link do dispositivo).
    pub quality: HashMap<String, CameraPrefs>,
    /// Último modo (`None` em arquivos antigos: vale `video_mode`).
    pub modo: Option<i32>,
    /// 0 terços, 1 proporção áurea, 2 mira, 3 quadrado.
    pub grade: i32,
    /// Com temporizador, continua fotografando até apertar de novo.
    pub repetir: bool,
    pub hdr: bool,
    pub estabilizar: bool,
    pub proporcao: usize,
    pub zoom: f32,
    /// Identificador do microfone; vazio = o padrão do Windows.
    pub microfone: String,
    pub sem_som: bool,
    pub pasta: Option<PathBuf>,
    /// Ao abrir: manter os ajustes da última vez ou começar do padrão.
    pub lembrar: bool,
    pub liberar_minimizada: bool,
    /// Segundos entre os quadros do lapso de tempo.
    pub lapso: u32,
    /// Ajustes do aparelho, por câmera.
    pub controles: HashMap<String, BTreeMap<String, Guardado>>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            mirror: true,
            grid: false,
            timer: 0,
            video_mode: false,
            camera: None,
            quality: HashMap::new(),
            modo: None,
            grade: 0,
            repetir: false,
            hdr: false,
            estabilizar: false,
            proporcao: 0,
            zoom: 1.0,
            microfone: String::new(),
            sem_som: false,
            pasta: None,
            lembrar: true,
            liberar_minimizada: true,
            lapso: 5,
            controles: HashMap::new(),
        }
    }
}

impl Settings {
    pub fn caminho() -> PathBuf {
        fluent::data_dir("camera").join("configuracoes.json")
    }

    pub fn carregar() -> Self {
        let p = Self::caminho();
        let Ok(t) = std::fs::read_to_string(&p) else { return Self::default() };
        match serde_json::from_str::<Settings>(&t) {
            Ok(s) => s.ao_abrir(),
            Err(_) => {
                // Guarda o arquivo ilegível antes de começar de novo.
                let _ = std::fs::copy(&p, p.with_extension("ilegivel.json"));
                Self::default()
            }
        }
    }

    /// Arruma valores fora do lugar e aplica a escolha "ao abrir".
    fn ao_abrir(mut self) -> Self {
        if ![0, 2, 5, 10].contains(&self.timer) {
            self.timer = 0;
        }
        if !LAPSOS.contains(&self.lapso) {
            self.lapso = 5;
        }
        if self.proporcao >= PROPORCOES.len() {
            self.proporcao = 0;
        }
        if !(0..=3).contains(&self.grade) {
            self.grade = 0;
        }
        self.zoom = if self.zoom.is_finite() { self.zoom.clamp(1.0, 100.0) } else { 1.0 };
        // O leitor de códigos nunca abre sozinho.
        self.modo = self.modo.filter(|m| (modo::FOTO..=modo::LAPSO).contains(m) && *m != modo::CODIGOS);
        if self.lembrar {
            return self;
        }
        // Câmera, qualidade, microfone e pasta são escolhas do computador: ficam.
        Settings {
            camera: self.camera,
            quality: self.quality,
            microfone: self.microfone,
            sem_som: self.sem_som,
            pasta: self.pasta,
            lembrar: false,
            liberar_minimizada: self.liberar_minimizada,
            ..Default::default()
        }
    }

    pub fn modo(&self) -> i32 {
        self.modo.unwrap_or(if self.video_mode { modo::VIDEO } else { modo::FOTO })
    }

    pub fn pasta(&self) -> PathBuf {
        self.pasta.clone().unwrap_or_else(arquivos::pasta_padrao)
    }

    pub fn gravar(&self) -> Result<(), String> {
        let json = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        crate::quadro::gravar_arquivo(&Self::caminho(), &json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arquivo_antigo_abre() {
        let t = r#"{"mirror":false,"grid":true,"timer":5,"video_mode":true,"camera":"x",
            "quality":{"x":{"photo":{"width":1280,"height":720,"fps_num":30,"fps_den":1},"video":null}}}"#;
        let s = serde_json::from_str::<Settings>(t).unwrap().ao_abrir();
        assert!(!s.mirror && s.grid && s.timer == 5);
        assert_eq!(s.modo(), modo::VIDEO);
        assert_eq!(s.quality["x"].photo.unwrap().width, 1280);
        assert!(s.lembrar && s.liberar_minimizada && s.zoom == 1.0);
        let volta: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(volta, s);
    }

    #[test]
    fn valores_estranhos_e_comecar_do_padrao() {
        let s = Settings { timer: 7, zoom: f32::NAN, proporcao: 99, modo: Some(modo::CODIGOS), lapso: 0, grade: 9, ..Default::default() }.ao_abrir();
        assert_eq!((s.timer, s.zoom, s.proporcao, s.modo(), s.lapso, s.grade), (0, 1.0, 0, modo::FOTO, 5, 0));
        let s = Settings {
            lembrar: false,
            hdr: true,
            zoom: 3.0,
            modo: Some(modo::LAPSO),
            camera: Some("c".into()),
            pasta: Some("D:/fotos".into()),
            controles: HashMap::from([("c".into(), BTreeMap::new())]),
            ..Default::default()
        }
        .ao_abrir();
        assert!(!s.hdr && s.zoom == 1.0 && s.modo() == modo::FOTO && s.controles.is_empty() && !s.lembrar);
        assert_eq!((s.camera.as_deref(), s.pasta()), (Some("c"), PathBuf::from("D:/fotos")));
    }
}
