//! O que a pessoa escolheu, guardado em `%APPDATA%\AppsLimpos\lupa\config.json`.

use crate::motor::{Borda, PASSOS, ZOOM_MAX, ZOOM_MIN};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Modo {
    TelaCheia,
    Lente,
    Encaixada,
}

impl Modo {
    pub const TODOS: [Modo; 3] = [Modo::TelaCheia, Modo::Lente, Modo::Encaixada];
    pub fn indice(self) -> i32 {
        self as i32
    }
    pub fn de(i: i32) -> Modo {
        *Self::TODOS.get(i.max(0) as usize).unwrap_or(&Modo::TelaCheia)
    }
    /// Ctrl+Alt+M: tela cheia, encaixada, lente e de volta.
    pub fn proximo(self) -> Modo {
        match self {
            Modo::TelaCheia => Modo::Encaixada,
            Modo::Encaixada => Modo::Lente,
            Modo::Lente => Modo::TelaCheia,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Modificador {
    CtrlAlt,
    CapsLock,
    Insert,
}

impl Modificador {
    pub const TODOS: [Modificador; 3] = [Modificador::CtrlAlt, Modificador::CapsLock, Modificador::Insert];
    pub fn nome(self) -> &'static str {
        match self {
            Modificador::CtrlAlt => "Ctrl+Alt",
            Modificador::CapsLock => "Caps Lock",
            Modificador::Insert => "Insert",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub zoom: u32,
    pub passo: u32,
    pub modo: Modo,
    pub inverter: bool,
    pub suavizar: bool,
    pub seguir_mouse: bool,
    pub seguir_foco: bool,
    pub seguir_cursor: bool,
    pub seguir_narrador: bool,
    pub mouse_centrado: bool,
    pub cursor_centrado: bool,
    pub lente_larg: u32,
    pub lente_alt: u32,
    pub borda: Borda,
    pub faixa: u32,
    pub modificador: Modificador,
    pub voz: String,
    /// -10 a 10, como o SAPI.
    pub velocidade: i32,
    pub realcar: bool,
    pub ligar_ao_abrir: bool,
    pub barra: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            zoom: 200,
            passo: 100,
            modo: Modo::TelaCheia,
            inverter: false,
            suavizar: true,
            seguir_mouse: true,
            seguir_foco: true,
            seguir_cursor: true,
            seguir_narrador: true,
            mouse_centrado: false,
            cursor_centrado: false,
            lente_larg: 30,
            lente_alt: 30,
            borda: Borda::Cima,
            faixa: 25,
            modificador: Modificador::CtrlAlt,
            voz: String::new(),
            velocidade: 0,
            realcar: true,
            ligar_ao_abrir: true,
            barra: true,
        }
    }
}

impl Config {
    /// Arquivo mexido à mão não pode virar zoom impossível.
    pub fn validar(mut self) -> Self {
        self.zoom = self.zoom.clamp(ZOOM_MIN, ZOOM_MAX);
        if !PASSOS.contains(&self.passo) {
            self.passo = 100;
        }
        self.lente_larg = self.lente_larg.clamp(10, 100);
        self.lente_alt = self.lente_alt.clamp(10, 100);
        self.faixa = self.faixa.clamp(10, 50);
        self.velocidade = self.velocidade.clamp(-10, 10);
        self
    }

    fn caminho() -> std::path::PathBuf {
        fluent::data_dir("lupa").join("config.json")
    }

    pub fn ler() -> Self {
        std::fs::read(Self::caminho()).ok().and_then(|b| serde_json::from_slice::<Config>(&b).ok()).unwrap_or_default().validar()
    }

    pub fn gravar(&self) -> Result<(), String> {
        let b = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(Self::caminho(), b).map_err(|e| format!("não gravei as opções: {e}"))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn arquivo_estranho_volta_ao_aceitavel() {
        let c: Config = serde_json::from_str(r#"{"zoom": 99999, "passo": 7, "faixa": 90, "velocidade": -50}"#).unwrap();
        let c = c.validar();
        assert_eq!((c.zoom, c.passo, c.faixa, c.velocidade), (1600, 100, 50, -10));
        assert!(c.seguir_mouse);
    }

    #[test]
    fn ida_e_volta() {
        let c = Config { modo: Modo::Lente, voz: "x".into(), ..Default::default() };
        assert_eq!(serde_json::from_slice::<Config>(&serde_json::to_vec(&c).unwrap()).unwrap(), c);
    }

    #[test]
    fn ciclo_passa_pelos_tres() {
        let mut m = Modo::TelaCheia;
        let mut v = vec![];
        for _ in 0..3 {
            v.push(m);
            m = m.proximo();
        }
        assert_eq!(m, Modo::TelaCheia);
        assert!(Modo::TODOS.iter().all(|x| v.contains(x)));
    }
}
