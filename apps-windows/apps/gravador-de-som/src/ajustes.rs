//! Preferências do app, em `ajustes.json`.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::formato::Formato;

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Ajustes {
    /// Vazio = o padrão do Windows.
    pub mic: String,
    pub mic_nome: String,
    pub formato: String,
    pub qualidade: i32,
    pub canais: u16,
    /// `None` = "Gravações de som" em Documentos.
    pub pasta: Option<PathBuf>,
    pub volume: f32,
}

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes { mic: String::new(), mic_nome: String::new(), formato: "m4a".into(), qualidade: 0, canais: 2, pasta: None, volume: 1.0 }
    }
}

fn arquivo() -> PathBuf {
    fluent::data_dir("gravador-de-som").join("ajustes.json")
}

impl Ajustes {
    pub fn ler() -> Ajustes {
        let mut a: Ajustes = std::fs::read(arquivo()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        a.canais = a.canais.clamp(1, 2);
        a.volume = if a.volume.is_finite() { a.volume.clamp(0.0, 1.0) } else { 1.0 };
        a
    }

    pub fn gravar(&self) {
        if let Ok(b) = serde_json::to_vec_pretty(self) {
            let _ = crate::sistema::gravar_inteiro(&arquivo(), &b);
        }
    }

    pub fn formato(&self) -> Formato {
        Formato::de_ext(&self.formato).unwrap_or(Formato::M4a)
    }
    pub fn pasta(&self) -> PathBuf {
        self.pasta.clone().unwrap_or_else(crate::sistema::pasta_padrao)
    }
}
