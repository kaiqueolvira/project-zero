//! Opções e palavras aprendidas, em `%APPDATA%\AppsLimpos\teclado-virtual`.

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct Config {
    pub som: bool,
    pub numerico: bool,
    /// 0 clicar, 1 passar o mouse, 2 varredura.
    pub modo: i32,
    pub pausa_ms: u32,
    pub varrer_ms: u32,
    /// Posição em [`GATILHOS`].
    pub gatilho: i32,
    pub gatilho_clique: bool,
    /// Botão do controle de jogo que também dispara (posição em `controle::BOTOES`; 0 = nenhum).
    pub controle: i32,
    /// 0 completo, 1 toque, 2 uma mão à esquerda, 3 uma mão à direita, 4 dividido.
    pub desenho: i32,
    /// Tamanho da janela, em %.
    pub tamanho: i32,
    pub prever: bool,
    pub espaco: bool,
    pub aprender: bool,
    pub iniciar: bool,
    /// Emojis usados há pouco, do mais novo para o mais velho.
    pub recentes: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            som: true,
            numerico: false,
            modo: 0,
            pausa_ms: 1000,
            varrer_ms: 1000,
            gatilho: 0,
            gatilho_clique: false,
            controle: 0,
            desenho: 0,
            tamanho: 100,
            prever: true,
            espaco: true,
            aprender: true,
            iniciar: false,
            recentes: String::new(),
        }
    }
}

/// Teclas físicas que podem disparar a varredura: (nome, tecla virtual).
pub const GATILHOS: [(&str, u32); 6] =
    [("Espaço", 0x20), ("Enter", 0x0D), ("Tab", 0x09), ("F8", 0x77), ("F9", 0x78), ("F12", 0x7B)];

impl Config {
    /// Conserta valores fora da faixa (arquivo mexido à mão).
    pub fn conferida(mut self) -> Self {
        self.modo = self.modo.clamp(0, 2);
        self.pausa_ms = self.pausa_ms.clamp(500, 3000);
        self.varrer_ms = self.varrer_ms.clamp(500, 3000);
        self.gatilho = self.gatilho.clamp(0, GATILHOS.len() as i32 - 1);
        self.controle = self.controle.clamp(0, crate::controle::BOTOES.len() as i32 - 1);
        self.desenho = self.desenho.clamp(0, 4);
        self.tamanho = self.tamanho.clamp(70, 140);
        self.recentes = self.recentes.chars().take(crate::painel::RECENTES).collect();
        self
    }
}

fn arquivo(nome: &str) -> PathBuf {
    fluent::data_dir("teclado-virtual").join(nome)
}

fn ler<T: DeserializeOwned + Default>(nome: &str) -> T {
    std::fs::read_to_string(arquivo(nome)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn gravar<T: Serialize>(nome: &str, v: &T) -> std::io::Result<()> {
    let (p, tmp) = (arquivo(nome), arquivo(&format!("{nome}.tmp")));
    std::fs::write(&tmp, serde_json::to_string_pretty(v).map_err(std::io::Error::other)?)?;
    std::fs::rename(tmp, p)
}

pub fn ler_config() -> Config {
    ler::<Config>("opcoes.json").conferida()
}
pub fn gravar_config(c: &Config) -> std::io::Result<()> {
    gravar("opcoes.json", c)
}
pub fn ler_palavras() -> BTreeMap<String, u32> {
    ler("palavras.json")
}
pub fn gravar_palavras(p: &BTreeMap<String, u32>) -> std::io::Result<()> {
    gravar("palavras.json", p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valores_estranhos_sao_consertados() {
        let c: Config = serde_json::from_str(r#"{"modo": 9, "pausa_ms": 1, "gatilho": -4}"#).unwrap();
        let c = c.conferida();
        assert_eq!((c.modo, c.pausa_ms, c.gatilho, c.som), (2, 500, 0, true));
        // Opções gravadas por uma versão antiga ganham o padrão do que é novo.
        assert_eq!((c.controle, c.desenho, c.tamanho), (0, 0, 100));
        let c: Config = serde_json::from_str(r#"{"controle": 99, "desenho": 9, "tamanho": 1000}"#).unwrap();
        let c = c.conferida();
        assert_eq!((c.controle, c.desenho, c.tamanho), (9, 4, 140));
    }
}
