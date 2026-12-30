//! O que o app guarda: os comandos da pessoa e o quanto de certeza pedir. Nada do que é dito.

use crate::cerebro::Config;
use crate::comandos::{Passo, Personalizado};
use crate::vocabulario::Troca;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Dados {
    pub meus: Vec<Personalizado>,
    pub ajuste: f32,
    pub viu_guia: bool,
    /// Ditado livre pelo modelo local.
    pub ditado_livre: bool,
    /// Palavras da pessoa, para o modelo escrever do jeito certo.
    pub vocabulario: Vec<String>,
    pub trocas: Vec<Troca>,
}

impl Dados {
    fn arquivo() -> std::path::PathBuf {
        fluent::data_dir("acesso-voz").join("dados.json")
    }

    /// Lê o arquivo. Se estiver estragado, guarda uma cópia e devolve o motivo: os comandos da
    /// pessoa não somem calados.
    pub fn ler() -> (Self, Option<String>) {
        let arq = Self::arquivo();
        let Ok(b) = std::fs::read(&arq) else { return Default::default() };
        match serde_json::from_slice::<Self>(&b) {
            Ok(mut d) => {
                d.ajuste = if d.ajuste.is_finite() { d.ajuste.clamp(-0.2, 0.2) } else { 0.0 };
                (d, None)
            }
            Err(e) => {
                let copia = arq.with_extension("estragado.json");
                let _ = std::fs::copy(&arq, &copia);
                (Self::default(), Some(format!("Não consegui ler seus comandos ({e}). Guardei o arquivo em {}.", copia.display())))
            }
        }
    }

    pub fn gravar(&self) -> Result<(), String> {
        let arq = Self::arquivo();
        let novo = arq.with_extension("novo");
        let b = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&novo, b).and_then(|_| std::fs::rename(&novo, &arq)).map_err(|e| format!("Não consegui salvar: {e}"))
    }

    pub fn config(&self) -> Config {
        Config {
            personalizados: self.meus.clone(),
            ajuste: self.ajuste,
            ditado_livre: self.ditado_livre,
            vocabulario: self.vocabulario.clone(),
            trocas: self.trocas.clone(),
        }
    }
}

/// Passo como aparece no editor: (tipo, valor).
pub fn do_passo(p: &Passo) -> (i32, String) {
    match p {
        Passo::Texto(t) => (0, t.clone()),
        Passo::Teclas(t) => (1, t.clone()),
        Passo::Abrir(t) => (2, t.clone()),
        Passo::Esperar(ms) => (3, ms.to_string()),
    }
}

pub fn para_passo(tipo: i32, valor: &str) -> Result<Passo, String> {
    let p = match tipo {
        0 => Passo::Texto(valor.into()),
        1 => Passo::Teclas(valor.trim().into()),
        2 => Passo::Abrir(valor.trim().trim_matches('"').into()),
        _ => Passo::Esperar(valor.trim().parse().map_err(|_| "Escreva os milissegundos.".to_string())?),
    };
    p.conferir()?;
    Ok(p)
}

pub fn resumo(p: &Personalizado) -> String {
    p.passos
        .iter()
        .map(|p| match p {
            Passo::Texto(t) => format!("escreve \"{}\"", t.chars().take(30).collect::<String>()),
            Passo::Teclas(t) => format!("aperta {t}"),
            Passo::Abrir(t) => format!("abre {t}"),
            Passo::Esperar(ms) => format!("espera {ms} ms"),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn passos_ida_e_volta() {
        for (t, v) in [(0, "Olá!"), (1, "ctrl+c"), (2, "https://exemplo.com"), (3, "500")] {
            let p = para_passo(t, v).unwrap();
            assert_eq!(do_passo(&p), (t, v.to_string()));
        }
        assert!(para_passo(3, "abc").is_err());
        assert!(para_passo(0, "").is_err());
        assert!(para_passo(1, "ctrl+").is_err());
        assert!(para_passo(2, r#""C:\a b\c.txt""#).is_ok());
    }

    #[test]
    fn arquivo_ida_e_volta() {
        let d = Dados {
            meus: vec![Personalizado { frase: "oi casa".into(), passos: vec![Passo::Texto("x".into()), Passo::Esperar(5)], ativo: false }],
            ajuste: 0.1,
            viu_guia: true,
            ditado_livre: true,
            vocabulario: vec!["Maktub".into()],
            trocas: vec![Troca { ouvir: "mac tube".into(), escrever: "Maktub".into() }],
        };
        // Arquivo de antes desta opção: desligada.
        let velho: Dados = serde_json::from_str(r#"{"ajuste":0.1}"#).unwrap();
        assert!(!velho.ditado_livre && velho.vocabulario.is_empty() && velho.trocas.is_empty());
        let v: Dados = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
        assert!(v.meus == d.meus && v.ditado_livre && v.vocabulario == d.vocabulario && v.trocas == d.trocas);
        assert_eq!(resumo(&v.meus[0]), "escreve \"x\", espera 5 ms");
    }
}
