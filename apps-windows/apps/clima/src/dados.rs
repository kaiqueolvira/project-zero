//! Cidades e unidades em `dados.json`; a última previsão de cada cidade em `guardado\`, para ver
//! sem internet.

use crate::api::Cidade;
use crate::ceu::Unidades;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const MAX_CIDADES: usize = 30;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Dados {
    /// A primeira é a que abre.
    pub cidades: Vec<Cidade>,
    pub unidades: Unidades,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Guardado {
    /// Quando foi baixado (segundos desde 1970).
    pub quando: i64,
    pub previsao: String,
    pub ar: String,
}

fn pasta() -> PathBuf {
    fluent::data_dir("clima")
}

fn trocar(p: &Path, b: &[u8]) -> Result<(), String> {
    let t = p.with_extension("tmp");
    std::fs::write(&t, b).and_then(|_| std::fs::rename(&t, p)).map_err(|e| format!("Não deu para gravar: {e}"))
}

impl Dados {
    pub fn ler() -> Dados {
        Self::ler_de(&pasta().join("dados.json"))
    }

    fn ler_de(p: &Path) -> Dados {
        let Ok(b) = std::fs::read(p) else { return Dados::default() };
        let mut d: Dados = serde_json::from_slice(&b).unwrap_or_else(|_| {
            let _ = std::fs::copy(p, p.with_extension("estragado.json"));
            Dados::default()
        });
        d.cidades.retain(Cidade::ok);
        d.cidades.truncate(MAX_CIDADES);
        d
    }

    pub fn gravar(&self) -> Result<(), String> {
        trocar(&pasta().join("dados.json"), &serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?)
    }

    /// Põe a cidade na lista (ou acha a que já está) e devolve a posição.
    pub fn juntar(&mut self, c: Cidade) -> Result<usize, String> {
        if let Some(i) = self.cidades.iter().position(|x| x.chave() == c.chave()) {
            return Ok(i);
        }
        if self.cidades.len() >= MAX_CIDADES {
            return Err(format!("Já são {MAX_CIDADES} cidades. Tire uma para pôr outra."));
        }
        self.cidades.push(c);
        Ok(self.cidades.len() - 1)
    }
}

fn arquivo(c: &Cidade) -> PathBuf {
    let d = pasta().join("guardado");
    let _ = std::fs::create_dir_all(&d);
    d.join(format!("{}.json", c.chave()))
}

pub fn guardar(c: &Cidade, g: &Guardado) -> Result<(), String> {
    trocar(&arquivo(c), &serde_json::to_vec(g).map_err(|e| e.to_string())?)
}

pub fn guardado(c: &Cidade) -> Option<Guardado> {
    let p = arquivo(c);
    (std::fs::metadata(&p).ok()?.len() < 8 << 20).then_some(())?;
    serde_json::from_slice(&std::fs::read(p).ok()?).ok()
}

pub fn esquecer(c: &Cidade) {
    let _ = std::fs::remove_file(arquivo(c));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(lat: f64) -> Cidade {
        Cidade { nome: format!("C{lat}"), lat, ..Default::default() }
    }

    #[test]
    fn sem_repetir_e_com_limite() {
        let mut d = Dados::default();
        assert_eq!((d.juntar(c(1.0)), d.juntar(c(2.0)), d.juntar(c(1.001))), (Ok(0), Ok(1), Ok(0)));
        for i in 3..=MAX_CIDADES {
            d.juntar(c(i as f64)).unwrap();
        }
        assert!(d.juntar(c(80.0)).is_err());
    }

    #[test]
    fn arquivo_estranho() {
        let d = std::env::temp_dir().join(format!("clima-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("dados.json");
        std::fs::write(&p, r#"{"cidades":[{"nome":"A","lat":1,"lon":2},{"nome":"","lat":1},{"nome":"B","lat":500}],"velho":0}"#).unwrap();
        assert_eq!(Dados::ler_de(&p).cidades.len(), 1);
        std::fs::write(&p, "oi").unwrap();
        assert_eq!(Dados::ler_de(&p), Dados::default());
        assert!(d.join("dados.estragado.json").exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}
