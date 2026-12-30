//! Ajustes gravados. O microfone não entra aqui de propósito: ele começa sempre desligado.

use crate::lugar::N;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Widget {
    pub aberto: bool,
    /// Continua na tela com a barra fechada.
    pub fixo: bool,
    /// Fixo: o clique passa para o que está atrás.
    pub passa: bool,
    /// Fixo: opacidade em %.
    pub opaco: f32,
    /// Canto de cima, em pixels da tela.
    pub lugar: Option<(i32, i32)>,
}

impl Default for Widget {
    fn default() -> Self {
        Widget { aberto: false, fixo: false, passa: false, opaco: 100.0, lugar: None }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub win_g: bool,
    pub atalhos: bool,
    pub iniciar: bool,
    pub escurecer: bool,
    /// Grava a tela inteira em vez da janela do jogo.
    pub tela: bool,
    pub fps60: bool,
    pub alta: bool,
    /// Posição na lista `LIMITES`.
    pub limite: usize,
    pub ponteiro: bool,
    pub som_pc: bool,
    /// Vazio = a de costume.
    pub pasta: String,
    pub ordem: usize,
    pub medida: usize,
    pub widgets: Vec<Widget>,
}

/// Minutos.
pub const LIMITES: [u64; 4] = [30, 60, 120, 240];

impl Default for Config {
    fn default() -> Self {
        let mut widgets = vec![Widget::default(); N];
        // Os três do dia a dia já aparecem na primeira vez.
        widgets[..3].iter_mut().for_each(|w| w.aberto = true);
        Config {
            win_g: false,
            atalhos: false,
            iniciar: false,
            escurecer: true,
            tela: false,
            fps60: false,
            alta: false,
            limite: 1,
            ponteiro: true,
            som_pc: true,
            pasta: String::new(),
            ordem: 0,
            medida: 0,
            widgets,
        }
    }
}

impl Config {
    /// Acerta o que veio de outra versão ou de um arquivo mexido à mão.
    fn conferida(mut self) -> Self {
        self.widgets.resize(N, Widget::default());
        for w in &mut self.widgets {
            w.opaco = if w.opaco.is_finite() { w.opaco.clamp(30.0, 100.0) } else { 100.0 };
        }
        self.limite = self.limite.min(LIMITES.len() - 1);
        self.ordem = self.ordem.min(3);
        self.medida = self.medida.min(4);
        self
    }

    pub fn ler(p: &Path) -> Self {
        let Ok(s) = std::fs::read_to_string(p) else { return Self::default() };
        serde_json::from_str::<Config>(&s)
            .unwrap_or_else(|_| {
                // Ajustes estragados: guarda uma cópia antes de começar do zero.
                let _ = std::fs::copy(p, p.with_extension("json.estragado"));
                Self::default()
            })
            .conferida()
    }

    pub fn gravar(&self, p: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = p.with_extension("json.novo");
        std::fs::write(&tmp, json).and_then(|_| std::fs::rename(&tmp, p)).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            e.to_string()
        })
    }

    pub fn fps(&self) -> u32 {
        if self.fps60 { 60 } else { 30 }
    }
}

pub fn arquivo() -> PathBuf {
    fluent::data_dir("game-bar").join("config.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(n: &str) -> PathBuf {
        std::env::temp_dir().join(format!("game-bar-{n}-{}.json", std::process::id()))
    }

    #[test]
    fn tudo_que_mexe_no_pc_comeca_desligado() {
        let c = Config::default();
        assert!(!c.win_g && !c.atalhos && !c.iniciar);
        assert!(c.widgets.iter().all(|w| !w.fixo && !w.passa));
    }

    #[test]
    fn configuracao_antiga_continua_abrindo() {
        let p = temp("antiga");
        std::fs::write(&p, r#"{"win_g":true,"limite":99,"campo_que_sumiu":1,"widgets":[{"fixo":true,"opaco":5}]}"#).unwrap();
        let c = Config::ler(&p);
        assert!(c.win_g && c.escurecer && c.som_pc);
        assert_eq!(c.limite, 3);
        assert_eq!(c.widgets.len(), N);
        assert!(c.widgets[0].fixo && c.widgets[0].opaco == 30.0);
        let _ = std::fs::remove_file(p);
    }

    #[test]
    fn estragada_guarda_copia_e_volta_ao_padrao() {
        let p = temp("ruim");
        std::fs::write(&p, "{isto não é json").unwrap();
        assert_eq!(Config::ler(&p), Config::default());
        let copia = p.with_extension("json.estragado");
        assert!(copia.exists());
        let _ = std::fs::remove_file(copia);
        let _ = std::fs::remove_file(p);
    }

    #[test]
    fn grava_e_le_de_volta() {
        let p = temp("volta");
        let mut c = Config::default();
        c.widgets[2] = Widget { aberto: true, fixo: true, passa: true, opaco: 55.0, lugar: Some((-1200, 40)) };
        c.pasta = r"D:\Jogos".into();
        c.gravar(&p).unwrap();
        assert_eq!(Config::ler(&p), c);
        let _ = std::fs::remove_file(p);
    }
}
