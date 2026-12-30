//! O que a pessoa escolheu, em `%APPDATA%\AppsLimpos\narrador\config.json`.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub voz: String,
    /// -10 a 10, como o SAPI.
    pub velocidade: i32,
    pub tom: i32,
    pub volume: i32,
    /// 1 só o texto; 2 tipo; 3 estado; 4 posição; 5 descrição e atalhos.
    pub nivel: i32,
    /// 0 não dizer, 1 dizer "maiúscula", 2 subir o tom.
    pub maiusculas: i32,
    /// 0 nenhuma, 1 alguma, 2 quase toda, 3 toda.
    pub pontuacao: i32,
    /// 0 nenhum, 1 janela, 2 mais próximo, 3 completo.
    pub contexto: i32,
    pub contexto_antes: bool,
    pub eco_letras: bool,
    pub eco_palavras: bool,
    pub eco_funcao: bool,
    pub eco_navegacao: bool,
    pub eco_modificadores: bool,
    /// 0 Caps Lock ou Insert, 1 Caps Lock, 2 Insert.
    pub tecla: i32,
    pub travada: bool,
    pub moldura: bool,
    pub varredura_na_web: bool,
    pub focar_item: bool,
    pub mouse: bool,
    pub avisar_lupa: bool,
    pub ligar_ao_abrir: bool,
    /// 0 padrão, 1 antigo (Windows 10).
    pub layout: i32,
    pub linha_braille: bool,
    pub colunas_correio: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            voz: String::new(),
            velocidade: 1,
            tom: 0,
            volume: 100,
            nivel: 3,
            maiusculas: 0,
            pontuacao: 1,
            contexto: 2,
            contexto_antes: true,
            eco_letras: true,
            eco_palavras: true,
            eco_funcao: false,
            eco_navegacao: false,
            eco_modificadores: false,
            tecla: 0,
            travada: false,
            moldura: true,
            varredura_na_web: true,
            focar_item: false,
            mouse: false,
            avisar_lupa: true,
            ligar_ao_abrir: true,
            layout: 0,
            linha_braille: false,
            colunas_correio: false,
        }
    }
}

impl Config {
    pub fn validar(mut self) -> Self {
        self.velocidade = self.velocidade.clamp(-10, 10);
        self.tom = self.tom.clamp(-10, 10);
        // Nunca chega a zero: quem depende da voz ficaria sem saída.
        self.volume = self.volume.clamp(10, 100);
        self.nivel = self.nivel.clamp(1, 5);
        self.maiusculas = self.maiusculas.clamp(0, 2);
        self.pontuacao = self.pontuacao.clamp(0, 3);
        self.contexto = self.contexto.clamp(0, 3);
        self.tecla = self.tecla.clamp(0, 2);
        self.layout = self.layout.clamp(0, 1);
        self
    }

    fn caminho() -> std::path::PathBuf {
        fluent::data_dir("narrador").join("config.json")
    }

    pub fn ler() -> Self {
        std::fs::read(Self::caminho()).ok().and_then(|b| serde_json::from_slice::<Config>(&b).ok()).unwrap_or_default().validar()
    }

    pub fn gravar(&self) -> Result<(), String> {
        let b = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        // Grava ao lado e troca: uma queda no meio não deixa o arquivo pela metade.
        let (c, novo) = (Self::caminho(), Self::caminho().with_extension("novo"));
        std::fs::write(&novo, b).and_then(|_| std::fs::rename(&novo, c)).map_err(|e| format!("não gravei as opções: {e}"))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn arquivo_estranho_volta_ao_aceitavel() {
        let c: Config = serde_json::from_str(r#"{"volume":0,"nivel":99,"velocidade":-77}"#).unwrap();
        let c = c.validar();
        assert_eq!((c.volume, c.nivel, c.velocidade), (10, 5, -10));
        assert!(c.eco_letras);
    }
}
