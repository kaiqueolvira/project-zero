//! Preferências. É a única coisa que o app grava, e não há nada do que foi ouvido aqui.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lugar {
    Topo,
    Embaixo,
    Solta,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CorTexto {
    Tema,
    Branco,
    Amarelo,
    Verde,
    Ciano,
    Preto,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CorFundo {
    Tema,
    Preto,
    Branco,
    Azul,
}

/// As famílias do original, com fontes que todo Windows tem.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Letra {
    Tema,
    SemSerifa,
    Serifa,
    MonoSemSerifa,
    MonoSerifa,
    Casual,
    Cursiva,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Efeito {
    Nenhum,
    Contorno,
    Sombra,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ajustes {
    pub lugar: Lugar,
    pub computador: bool,
    pub microfone: bool,
    /// Token do reconhecedor escolhido; vazio = o primeiro que sabe ditado.
    pub idioma: String,
    /// Português pelo modelo local, no lugar do reconhecedor do Windows.
    pub portugues_local: bool,
    pub filtro: bool,
    /// Tamanho do texto em px.
    pub tamanho: f32,
    pub texto: CorTexto,
    pub fundo: CorFundo,
    /// 0 a 1.
    pub opacidade: f32,
    pub letra: Letra,
    pub efeito: Efeito,
    pub opacidade_texto: f32,
    pub atalho_ligado: bool,
    pub atalho: String,
    /// Posição e tamanho da janela solta, em px da tela.
    pub solta: Option<[i32; 4]>,
}

impl Default for Ajustes {
    fn default() -> Self {
        Self {
            lugar: Lugar::Topo,
            computador: true,
            microfone: false,
            idioma: String::new(),
            portugues_local: false,
            filtro: true,
            tamanho: 22.0,
            texto: CorTexto::Tema,
            fundo: CorFundo::Tema,
            opacidade: 0.92,
            letra: Letra::Tema,
            efeito: Efeito::Nenhum,
            opacidade_texto: 1.0,
            atalho_ligado: false,
            atalho: "Ctrl+Alt+L".into(),
            solta: None,
        }
    }
}

impl Ajustes {
    fn arquivo() -> std::path::PathBuf {
        fluent::data_dir("legendas").join("ajustes.json")
    }

    pub fn ler() -> Self {
        std::fs::read(Self::arquivo()).ok().and_then(|b| serde_json::from_slice::<Self>(&b).ok()).unwrap_or_default().arrumado()
    }

    /// Traz valores de fora da faixa para dentro (arquivo mexido à mão).
    pub fn arrumado(mut self) -> Self {
        let d = Self::default();
        let ok = |v: f32, a: f32, b: f32, p: f32| if v.is_finite() { v.clamp(a, b) } else { p };
        self.tamanho = ok(self.tamanho, 14.0, 64.0, d.tamanho);
        self.opacidade = ok(self.opacidade, 0.2, 1.0, d.opacidade);
        self.opacidade_texto = ok(self.opacidade_texto, 0.4, 1.0, d.opacidade_texto);
        if atalho(&self.atalho).is_err() {
            self.atalho = d.atalho;
            self.atalho_ligado = false;
        }
        self
    }

    /// Um dos estilos prontos do Windows; muda só a aparência.
    pub fn pronto(&mut self, qual: usize) {
        let d = Self::default();
        let (texto, fundo, tamanho) = match qual {
            1 => (CorTexto::Branco, CorFundo::Preto, d.tamanho),
            2 => (CorTexto::Preto, CorFundo::Branco, d.tamanho),
            3 => (CorTexto::Amarelo, CorFundo::Azul, d.tamanho),
            4 => (CorTexto::Branco, CorFundo::Preto, 40.0),
            _ => (d.texto, d.fundo, d.tamanho),
        };
        (self.texto, self.fundo, self.tamanho) = (texto, fundo, tamanho);
        (self.opacidade, self.opacidade_texto) = (if qual == 0 { d.opacidade } else { 1.0 }, 1.0);
        (self.letra, self.efeito) = (d.letra, d.efeito);
    }

    pub fn gravar(&self) -> Result<(), String> {
        let arq = Self::arquivo();
        let novo = arq.with_extension("novo");
        let b = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&novo, b).and_then(|_| std::fs::rename(&novo, &arq)).map_err(|e| format!("Não consegui salvar os ajustes: {e}"))
    }
}

/// Lê "Ctrl+Alt+L": (modificadores de RegisterHotKey, tecla).
pub fn atalho(s: &str) -> Result<(u32, u32), String> {
    let mut mods = 0;
    let mut tecla = None;
    for p in s.split('+').map(|p| p.trim().to_lowercase()) {
        match p.as_str() {
            "alt" => mods |= 1,
            "ctrl" | "control" => mods |= 2,
            "shift" => mods |= 4,
            "win" => mods |= 8,
            _ if tecla.is_some() => return Err("Use só uma tecla além de Ctrl, Alt, Shift e Win.".into()),
            _ => {
                let mut c = p.chars();
                tecla = match (c.next(), c.next()) {
                    (Some(l), None) if l.is_ascii_alphanumeric() => Some(l.to_ascii_uppercase() as u32),
                    (Some('f'), Some(_)) => p[1..].parse::<u32>().ok().filter(|n| (1..=12).contains(n)).map(|n| 0x6F + n),
                    _ => None,
                };
                if tecla.is_none() {
                    return Err(format!("Não conheço a tecla \"{p}\". Use letra, número ou F1 a F12."));
                }
            }
        }
    }
    let t = tecla.ok_or("Falta a tecla. Exemplo: Ctrl+Alt+L")?;
    if mods & 0b1011 == 0 {
        return Err("Comece com Ctrl, Alt ou Win.".into());
    }
    if mods == 10 && t == 'L' as u32 {
        return Err("Win+Ctrl+L é das legendas do próprio Windows. Escolha outro.".into());
    }
    if mods == 8 && t == 'L' as u32 {
        return Err("Win+L bloqueia o computador. Escolha outro.".into());
    }
    Ok((mods, t))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn atalhos() {
        assert_eq!(atalho("Ctrl+Alt+L"), Ok((3, 0x4C)));
        assert_eq!(atalho("ctrl + shift + f9"), Ok((6, 0x78)));
        for ruim in ["", "L", "Shift+A", "Ctrl+", "Ctrl+A+B", "Ctrl+F13", "Win+Ctrl+L", "Ctrl+Win+l", "Win+L", "Ctrl+ç"] {
            assert!(atalho(ruim).is_err(), "{ruim}");
        }
    }

    #[test]
    fn arquivo_estranho_nao_quebra() {
        let a: Ajustes = serde_json::from_str(r#"{"tamanho": 9000, "opacidade": -3, "atalho": "x", "atalho_ligado": true, "novo": 1}"#).unwrap();
        let a = a.arrumado();
        assert_eq!((a.tamanho, a.opacidade, a.atalho_ligado), (64.0, 0.2, false));
        assert_eq!(a.lugar, Lugar::Topo);
    }

    #[test]
    fn estilos_prontos_e_arquivo_antigo() {
        let velho: Ajustes = serde_json::from_str(r#"{"tamanho": 30.0, "opacidade_texto": 0.0}"#).unwrap();
        let mut a = velho.arrumado();
        assert_eq!((a.letra, a.efeito, a.opacidade_texto), (Letra::Tema, Efeito::Nenhum, 0.4));
        a.lugar = Lugar::Embaixo;
        a.pronto(3);
        assert_eq!((a.texto, a.fundo, a.opacidade_texto), (CorTexto::Amarelo, CorFundo::Azul, 1.0));
        a.pronto(4);
        assert_eq!(a.tamanho, 40.0);
        a.pronto(0);
        // O resto não muda.
        assert_eq!((a.texto, a.tamanho, a.lugar), (CorTexto::Tema, 22.0, Lugar::Embaixo));
    }

    #[test]
    fn microfone_atalho_e_modelo_comecam_desligados() {
        let a = Ajustes::default();
        assert!(!a.microfone && !a.atalho_ligado && !a.portugues_local && a.filtro);
    }
}
