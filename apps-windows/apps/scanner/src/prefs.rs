//! As últimas escolhas da pessoa.

use crate::aparelho::Escolhas;
use crate::arq;
use crate::salvar::Formato;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// Último aparelho usado.
    pub aparelho: String,
    /// Escolhas de cada aparelho, pelo identificador do Windows.
    pub escolhas: BTreeMap<String, Escolhas>,
    pub formato: Formato,
    /// Vazia = a sugerida (Imagens\Digitalizações).
    pub pasta: PathBuf,
    pub qualidade: i32,
    /// Mostrar a pasta depois de salvar.
    pub abrir: bool,
}
impl Default for Prefs {
    fn default() -> Self {
        Prefs { aparelho: String::new(), escolhas: BTreeMap::new(), formato: Formato::Pdf, pasta: PathBuf::new(), qualidade: 85, abrir: false }
    }
}

fn arquivo() -> PathBuf {
    crate::sistema::fluent_dados().join("ajustes.json")
}

impl Prefs {
    pub fn le() -> Prefs {
        let b = std::fs::read(arquivo()).ok();
        let p = b.as_ref().and_then(|b| serde_json::from_slice::<Prefs>(b).ok());
        if let (Some(b), None) = (&b, &p) {
            // Estragado: guarda uma cópia antes de começar do zero.
            let _ = arq::grava(&arquivo().with_extension("estragado.json"), b, arq::Modo::Troca);
        }
        let mut p = p.unwrap_or_default();
        p.qualidade = p.qualidade.clamp(10, 100);
        p
    }
    pub fn grava(&self) -> Result<(), String> {
        let b = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        arq::grava(&arquivo(), &b, arq::Modo::Troca).map_err(|e| format!("Não gravei as preferências. {e}"))
    }
    pub fn pasta(&self) -> PathBuf {
        if self.pasta.as_os_str().is_empty() { crate::sistema::pasta_sugerida() } else { self.pasta.clone() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aparelho::Origem;

    #[test]
    fn vai_e_volta_e_aguenta_estrago() {
        let mut p = Prefs { formato: Formato::Jpeg, abrir: true, ..Default::default() };
        p.escolhas.insert("a".into(), Escolhas { origem: Origem::Alimentador, dpi: Some(200), papel: Some("A4".into()), ..Default::default() });
        p.grava().unwrap();
        assert_eq!(Prefs::le(), p);
        std::fs::write(arquivo(), br#"{"qualidade":900,"escolhas":{"x":{"dpi":150}},"novo":1}"#).unwrap();
        let q = Prefs::le();
        assert_eq!((q.qualidade, q.escolhas["x"].dpi, q.formato), (100, Some(150), Formato::Pdf));
        std::fs::write(arquivo(), b"{{").unwrap();
        assert_eq!(Prefs::le(), Prefs::default());
        assert!(arquivo().with_extension("estragado.json").exists());
        assert!(p.pasta().ends_with("salvos"));
    }
}
