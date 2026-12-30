//! Preferências e lista de recentes, em `%APPDATA%\AppsLimpos\paint\ajustes.json`.

use paint_motor::Px;
use paint_motor::estudio::{Ferramenta, Opcoes};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const MAX_RECENTES: usize = 10;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Ajustes {
    pub op: Opcoes,
    pub ferramenta: Ferramenta,
    pub proprias: Vec<Px>,
    pub recentes: Vec<PathBuf>,
    pub reguas: bool,
    pub grade: bool,
    pub camadas: bool,
    pub status: bool,
    pub miniatura: bool,
    /// 0 polegadas, 1 centímetros, 2 pixels.
    pub unidade: i32,
}

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes {
            op: Opcoes::default(),
            ferramenta: Ferramenta::Pincel,
            proprias: vec![],
            recentes: vec![],
            reguas: false,
            grade: false,
            camadas: true,
            status: true,
            miniatura: false,
            unidade: 2,
        }
    }
}

fn arquivo() -> PathBuf {
    fluent::data_dir("paint").join("ajustes.json")
}

impl Ajustes {
    pub fn le() -> Ajustes {
        let mut a: Ajustes = std::fs::read(arquivo()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        a.op.arruma();
        a.recentes.truncate(MAX_RECENTES);
        a.proprias.truncate(10);
        a.unidade = a.unidade.clamp(0, 2);
        a
    }
    pub fn grava(&self) -> Result<(), String> {
        let b = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        // Arquivo ao lado e troca: uma falha no meio não perde o que já estava guardado.
        let tmp = arquivo().with_extension("tmp");
        std::fs::write(&tmp, b).and_then(|()| std::fs::rename(&tmp, arquivo())).map_err(|e| format!("Não gravei as preferências: {e}"))
    }
    pub fn lembra(&mut self, p: &Path) {
        self.recentes.retain(|r| r != p);
        self.recentes.insert(0, p.to_path_buf());
        self.recentes.truncate(MAX_RECENTES);
    }
    /// A cor nova entra na frente das personalizadas.
    pub fn guarda_cor(&mut self, c: Px) {
        self.proprias.retain(|p| *p != c);
        self.proprias.insert(0, c);
        self.proprias.truncate(10);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recentes_e_cores() {
        let mut a = Ajustes::default();
        for i in 0..15 {
            a.lembra(Path::new(&format!("{i}.png")));
            a.guarda_cor([i, 0, 0, 255]);
        }
        a.lembra(Path::new("9.png"));
        assert_eq!((a.recentes.len(), a.recentes[0].to_str()), (10, Some("9.png")));
        assert_eq!((a.proprias.len(), a.proprias[0]), (10, [14, 0, 0, 255]));
        let j = serde_json::to_vec(&a).unwrap();
        assert_eq!(serde_json::from_slice::<Ajustes>(&j).unwrap().recentes, a.recentes);
        // arquivo antigo ou pela metade usa o padrão do que falta
        assert!(serde_json::from_str::<Ajustes>("{\"grade\":true}").unwrap().grade);
    }
}
