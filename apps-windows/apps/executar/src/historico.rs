//! Histórico próprio do app (`dados.json` em `%APPDATA%\AppsLimpos\executar`) e opções.
//! O RunMRU do Windows só é lido quando a pessoa pede para importar; nunca é gravado.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// O Executar do Windows guarda 26 (de `a` a `z`).
pub const MAXIMO: usize = 26;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct Dados {
    pub historico: Vec<String>,
    pub guardar: bool,
    pub win_r: bool,
}

impl Default for Dados {
    fn default() -> Self {
        Dados { historico: Vec::new(), guardar: true, win_r: false }
    }
}

impl Dados {
    /// Põe no topo, sem repetir (maiúsculas não contam).
    pub fn usar(&mut self, linha: &str) {
        let linha = linha.trim();
        if !self.guardar || linha.is_empty() {
            return;
        }
        self.apagar(linha);
        self.historico.insert(0, linha.to_string());
        self.historico.truncate(MAXIMO);
    }

    pub fn apagar(&mut self, linha: &str) {
        let l = linha.to_lowercase();
        self.historico.retain(|h| h.to_lowercase() != l);
    }

    /// Junta os importados depois dos que já existem. Devolve quantos entraram.
    pub fn importar(&mut self, linhas: Vec<String>) -> usize {
        let antes = self.historico.len();
        for l in linhas {
            let igual = l.to_lowercase();
            if self.historico.len() < MAXIMO && !self.historico.iter().any(|h| h.to_lowercase() == igual) {
                self.historico.push(l);
            }
        }
        self.historico.len() - antes
    }
}

pub fn arquivo() -> PathBuf {
    fluent::data_dir("executar").join("dados.json")
}

pub fn ler(p: &Path) -> Dados {
    std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Grava por troca de arquivo: uma queda no meio não perde o histórico.
pub fn gravar(p: &Path, d: &Dados) -> std::io::Result<()> {
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(d).map_err(std::io::Error::other)?)?;
    std::fs::rename(tmp, p)
}

/// Ordena os valores do RunMRU: `MRUList` = "cab" e cada letra = `comando\1`.
pub fn ordenar_mru(lista: &str, valor: impl Fn(char) -> Option<String>) -> Vec<String> {
    lista
        .chars()
        .filter_map(valor)
        .map(|v| v.strip_suffix("\\1").map(String::from).unwrap_or(v))
        .filter(|v| !v.trim().is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topo_sem_repetir_e_limite() {
        let mut d = Dados::default();
        for n in 0..30 {
            d.usar(&format!("app{n}"));
        }
        assert_eq!(d.historico.len(), MAXIMO);
        d.usar("APP20");
        assert_eq!(d.historico[0], "APP20");
        assert_eq!(d.historico.iter().filter(|h| h.eq_ignore_ascii_case("app20")).count(), 1);
        d.guardar = false;
        d.usar("nada");
        assert_eq!(d.historico[0], "APP20");
        d.apagar("app20");
        assert!(!d.historico.iter().any(|h| h.eq_ignore_ascii_case("app20")));
    }

    #[test]
    fn importa_mru() {
        let v = |c: char| match c {
            'a' => Some("cmd\\1".to_string()),
            'b' => Some("notepad\\1".to_string()),
            _ => None,
        };
        let l = ordenar_mru("bxa", v);
        assert_eq!(l, ["notepad", "cmd"]);
        let mut d = Dados { historico: vec!["CMD".into()], ..Default::default() };
        assert_eq!(d.importar(l), 1);
        assert_eq!(d.historico, ["CMD", "notepad"]);
    }

    #[test]
    fn json_antigo_ou_quebrado_vira_padrao() {
        assert_eq!(serde_json::from_str::<Dados>("{}").unwrap(), Dados::default());
        assert_eq!(ler(Path::new("Z:\\nao-existe.json")), Dados::default());
    }
}
