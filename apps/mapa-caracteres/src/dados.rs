//! Favoritos, recentes e a última fonte, em `%APPDATA%\AppsLimpos\mapa-caracteres\dados.json`.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const MAX_RECENTES: usize = 60;
const MAX_FAVORITOS: usize = 2000;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Dados {
    pub fonte: String,
    pub conjunto: u32,
    pub favoritos: Vec<u32>,
    pub recentes: Vec<u32>,
}

impl Default for Dados {
    fn default() -> Self {
        Dados { fonte: "Segoe UI".into(), conjunto: 0, favoritos: vec![], recentes: vec![] }
    }
}

fn caminho() -> PathBuf {
    fluent::data_dir("mapa-caracteres").join("dados.json")
}

impl Dados {
    pub fn ler() -> Dados {
        Self::ler_de(&caminho())
    }

    fn ler_de(p: &Path) -> Dados {
        let Ok(b) = std::fs::read(p) else { return Dados::default() };
        let mut d: Dados = serde_json::from_slice(&b).unwrap_or_else(|_| {
            // Arquivo estragado: guarda uma cópia em vez de gravar por cima.
            let _ = std::fs::copy(p, p.with_extension("estragado.json"));
            Dados::default()
        });
        for (v, max) in [(&mut d.favoritos, MAX_FAVORITOS), (&mut d.recentes, MAX_RECENTES)] {
            let mut ja = std::collections::HashSet::new();
            v.retain(|c| char::from_u32(*c).is_some() && ja.insert(*c));
            v.truncate(max);
        }
        d
    }

    pub fn gravar(&self) -> Result<(), String> {
        self.gravar_em(&caminho())
    }

    fn gravar_em(&self, p: &Path) -> Result<(), String> {
        let b = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        let t = p.with_extension("tmp");
        std::fs::write(&t, b).and_then(|_| std::fs::rename(&t, p)).map_err(|e| format!("Não deu para gravar os favoritos: {e}"))
    }

    pub fn usar(&mut self, c: u32) {
        self.recentes.retain(|x| *x != c);
        self.recentes.insert(0, c);
        self.recentes.truncate(MAX_RECENTES);
    }

    /// Põe ou tira dos favoritos; devolve como ficou.
    pub fn favoritar(&mut self, c: u32) -> bool {
        if self.favoritos.contains(&c) {
            self.favoritos.retain(|x| *x != c);
            false
        } else {
            self.favoritos.push(c);
            true
        }
    }
}

/// Formas de escrever o caractere, para copiar.
pub struct Formas {
    pub codigo: String,
    pub html: String,
    pub utf8: String,
    pub utf16: String,
    pub alt: String,
}

pub fn formas(c: char) -> Formas {
    let n = c as u32;
    let mut b = [0; 4];
    let utf8 = c.encode_utf8(&mut b).bytes().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ");
    let mut b = [0; 2];
    let utf16 = c.encode_utf16(&mut b).iter().map(|b| format!("{b:04X}")).collect::<Vec<_>>().join(" ");
    // Alt+0 e o número na página 1252: só existe para o que está nela.
    let alt = crate::fontes::do_conjunto(1252)
        .contains(&n)
        .then(|| (0x20u32..=0xFF).find(|b| de_1252(*b as u8) == Some(n)))
        .flatten()
        .map(|b| format!("Alt+0{b}"))
        .unwrap_or_default();
    Formas { codigo: format!("U+{n:04X}"), html: format!("&#{n};"), utf8, utf16, alt }
}

fn de_1252(b: u8) -> Option<u32> {
    use windows::Win32::Globalization::{MB_ERR_INVALID_CHARS, MultiByteToWideChar};
    let mut s = [0u16; 2];
    let n = unsafe { MultiByteToWideChar(1252, MB_ERR_INVALID_CHARS, &[b], Some(&mut s)) };
    (n == 1).then_some(s[0] as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formas_de_escrever() {
        let f = formas('ç');
        assert_eq!((f.codigo.as_str(), f.html.as_str(), f.utf8.as_str(), f.alt.as_str()), ("U+00E7", "&#231;", "C3 A7", "Alt+0231"));
        assert_eq!(formas('€').alt, "Alt+0128");
        let f = formas('😀');
        assert_eq!((f.codigo.as_str(), f.utf16.as_str(), f.alt.as_str()), ("U+1F600", "D83D DE00", ""));
    }

    #[test]
    fn recentes_e_favoritos() {
        let mut d = Dados::default();
        for c in 0..100 {
            d.usar(0x100 + c);
        }
        d.usar(0x150);
        assert_eq!((d.recentes.len(), d.recentes[0]), (MAX_RECENTES, 0x150));
        assert_eq!(d.recentes.iter().filter(|c| **c == 0x150).count(), 1);
        assert!(d.favoritar(65) && !d.favoritar(65) && d.favoritos.is_empty());
    }

    #[test]
    fn arquivo_estranho() {
        let d = std::env::temp_dir().join(format!("mapa-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("dados.json");
        std::fs::write(&p, r#"{"favoritos":[65,65,55296,9999999],"novo":1}"#).unwrap();
        assert_eq!(Dados::ler_de(&p).favoritos, [65]);
        std::fs::write(&p, "{ruim").unwrap();
        assert_eq!(Dados::ler_de(&p), Dados::default());
        assert!(d.join("dados.estragado.json").exists());
        let x = Dados { fonte: "Arial".into(), ..Default::default() };
        x.gravar_em(&p).unwrap();
        assert_eq!(Dados::ler_de(&p), x);
        let _ = std::fs::remove_dir_all(&d);
    }
}
