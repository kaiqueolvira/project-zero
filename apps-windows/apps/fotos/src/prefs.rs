//! Preferências, pastas da galeria e favoritos, em `%APPDATA%\AppsLimpos\fotos\ajustes.json`.

use crate::arq;
use crate::biblioteca::{Grupo, Ordem, Tipo};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Prefs {
    /// Só o que a pessoa escolheu. Começa vazia.
    pub pastas: Vec<PathBuf>,
    pub favoritos: HashSet<PathBuf>,
    pub ordem: Ordem,
    pub crescente: bool,
    pub grupo: Grupo,
    pub tipo: Tipo,
    /// 0 pequena, 1 média, 2 grande.
    pub tamanho: i32,
    /// Linhas que respeitam a proporção; sem isso, quadrados.
    pub rio: bool,
    pub tira: bool,
    pub info: bool,
    /// Segundos entre as fotos da apresentação.
    pub intervalo: i32,
    pub aleatoria: bool,
    pub repetir: bool,
    /// A roda do mouse: `true` zoom, `false` passa de foto (Ctrl troca).
    pub roda_zoom: bool,
    pub qualidade: i32,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            pastas: vec![],
            favoritos: HashSet::new(),
            ordem: Ordem::Tirada,
            crescente: false,
            grupo: Grupo::Mes,
            tipo: Tipo::Tudo,
            tamanho: 1,
            rio: true,
            tira: true,
            info: false,
            intervalo: 5,
            aleatoria: false,
            repetir: true,
            roda_zoom: true,
            qualidade: 92,
        }
    }
}

fn arquivo() -> PathBuf {
    fluent::data_dir("fotos").join("ajustes.json")
}

impl Prefs {
    pub fn le() -> Prefs {
        let b = std::fs::read(arquivo()).ok();
        let p = b.as_ref().and_then(|b| serde_json::from_slice::<Prefs>(b).ok());
        if let (Some(b), None) = (&b, &p) {
            // Estragado: guarda uma cópia antes de começar do zero, para nada se perder.
            let _ = arq::grava(&arquivo().with_extension("estragado.json"), b, arq::Modo::Troca);
        }
        p.unwrap_or_default().arruma()
    }
    fn arruma(mut self) -> Prefs {
        self.tamanho = self.tamanho.clamp(0, 2);
        self.intervalo = self.intervalo.clamp(1, 120);
        self.qualidade = self.qualidade.clamp(1, 100);
        self
    }
    pub fn grava(&self) -> Result<(), String> {
        let b = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        arq::grava(&arquivo(), &b, arq::Modo::Troca).map_err(|e| format!("Não gravei as preferências. {e}"))
    }
    /// `false` se ela (ou uma que a contém) já está na lista.
    pub fn poe_pasta(&mut self, p: &Path) -> bool {
        if self.pastas.iter().any(|q| p.starts_with(q)) {
            return false;
        }
        // Se a nova contém outras, elas passam a valer por ela.
        self.pastas.retain(|q| !q.starts_with(p));
        self.pastas.push(p.to_path_buf());
        true
    }
    pub fn renomeou(&mut self, de: &Path, para: &Path) {
        if self.favoritos.remove(de) {
            self.favoritos.insert(para.to_path_buf());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pastas_e_favoritos() {
        let mut p = Prefs::default();
        assert!(p.pastas.is_empty(), "nenhuma pasta por padrão");
        assert!(p.poe_pasta(Path::new("C:/a/b")));
        assert!(!p.poe_pasta(Path::new("C:/a/b/c")) && !p.poe_pasta(Path::new("C:/a/b")));
        assert!(p.poe_pasta(Path::new("C:/a/bc")));
        assert!(p.poe_pasta(Path::new("C:/a")));
        assert_eq!(p.pastas, [PathBuf::from("C:/a")]);
        p.favoritos.insert("C:/a/1.jpg".into());
        p.renomeou(Path::new("C:/a/1.jpg"), Path::new("C:/a/2.jpg"));
        p.renomeou(Path::new("C:/a/9.jpg"), Path::new("C:/a/8.jpg"));
        assert_eq!(p.favoritos, [PathBuf::from("C:/a/2.jpg")].into());
        let j = serde_json::to_string(&p).unwrap();
        assert_eq!(serde_json::from_str::<Prefs>(&j).unwrap(), p);
        let v: Prefs = serde_json::from_str(r#"{"intervalo":0,"tamanho":9}"#).unwrap();
        let v = v.arruma();
        assert_eq!((v.intervalo, v.tamanho, v.tira), (1, 2, true));
    }
}
