//! O que o app lembra entre uma vez e outra, em `%APPDATA%\AppsLimpos\gravador-de-passos`.

use crate::arq;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Area {
    /// Só a tela em que se clicou: mostra o contexto sem expor as outras.
    #[default]
    Monitor,
    Janela,
    Tudo,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Formato {
    #[default]
    Html,
    Zip,
    Pdf,
}

impl Formato {
    pub fn extensao(self) -> &'static str {
        match self {
            Formato::Html => "html",
            Formato::Zip => "zip",
            Formato::Pdf => "pdf",
        }
    }
    pub fn nome(self) -> &'static str {
        match self {
            Formato::Html => "Página da web",
            Formato::Zip => "Pasta compactada",
            Formato::Pdf => "Documento PDF",
        }
    }
}

// Na ordem em que aparecem na tela.
pub const FORMATOS: [Formato; 3] = [Formato::Html, Formato::Zip, Formato::Pdf];
pub const AREAS: [Area; 3] = [Area::Monitor, Area::Janela, Area::Tudo];
pub const LIMITES: [usize; 4] = [25, 50, 100, 200];

/// A posição de uma escolha na lista da tela.
pub fn lugar<T: PartialEq>(v: &[T], x: &T) -> i32 {
    v.iter().position(|y| y == x).unwrap_or(0) as i32
}
/// A escolha que está nessa posição.
pub fn escolha<T: Copy>(v: &[T], i: i32) -> Option<T> {
    v.get(usize::try_from(i).ok()?).copied()
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Prefs {
    pub area: Area,
    pub imagens: bool,
    pub limite: usize,
    pub formato: Formato,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs { area: Area::Monitor, imagens: true, limite: 25, formato: Formato::Html }
    }
}

impl Prefs {
    pub fn arquivo() -> PathBuf {
        fluent::data_dir("gravador-de-passos").join("ajustes.json")
    }
    pub fn le(p: &Path) -> Prefs {
        let mut v = std::fs::read(p).ok().and_then(|b| serde_json::from_slice::<Prefs>(&b).ok()).unwrap_or_default();
        if !LIMITES.contains(&v.limite) {
            v.limite = LIMITES[0];
        }
        v
    }
    pub fn grava(&self, p: &Path) -> Result<(), String> {
        let b = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        arq::grava(p, &b, arq::Modo::Troca).map_err(|e| format!("Não gravei as opções. {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lembra_e_aguenta_estrago() {
        let p = crate::teste::pasta("prefs").join("ajustes.json");
        assert_eq!(Prefs::le(&p), Prefs::default());
        let v = Prefs { area: Area::Janela, imagens: false, limite: 200, formato: Formato::Pdf };
        v.grava(&p).unwrap();
        assert_eq!(Prefs::le(&p), v);
        std::fs::write(&p, r#"{"limite":7,"area":"Tudo"}"#).unwrap();
        assert_eq!(Prefs::le(&p), Prefs { area: Area::Tudo, ..Prefs::default() });
        std::fs::write(&p, "{").unwrap();
        assert_eq!(Prefs::le(&p), Prefs::default());
        assert_eq!((lugar(&LIMITES, &100), escolha(&LIMITES, 3), escolha(&LIMITES, -1), escolha(&LIMITES, 4)), (2, Some(200), None, None));
    }
}
