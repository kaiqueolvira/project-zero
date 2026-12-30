//! Configurar página: papel, orientação, margens, cabeçalho e rodapé com os códigos do original.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Pagina {
    /// Código do papel no Windows (`DMPAPER_*`).
    pub papel: i16,
    pub paisagem: bool,
    /// Milímetros: esquerda, direita, superior, inferior.
    pub margens: [f32; 4],
    pub cabecalho: String,
    pub rodape: String,
}

impl Default for Pagina {
    fn default() -> Self {
        Pagina { papel: 9, paisagem: false, margens: [20.0, 20.0, 25.0, 25.0], cabecalho: "&f".into(), rodape: "Página &p".into() }
    }
}

/// (código do Windows, nome, largura e altura em mm)
pub const PAPEIS: [(i16, &str, f32, f32); 8] = [
    (9, "A4 (210 × 297 mm)", 210.0, 297.0),
    (11, "A5 (148 × 210 mm)", 148.0, 210.0),
    (8, "A3 (297 × 420 mm)", 297.0, 420.0),
    (13, "B5 (182 × 257 mm)", 182.0, 257.0),
    (1, "Carta (216 × 279 mm)", 215.9, 279.4),
    (5, "Ofício (216 × 356 mm)", 215.9, 355.6),
    (7, "Executivo (184 × 267 mm)", 184.2, 266.7),
    (3, "Tabloide (279 × 432 mm)", 279.4, 431.8),
];

impl Pagina {
    pub fn indice(&self) -> usize {
        PAPEIS.iter().position(|p| p.0 == self.papel).unwrap_or(0)
    }
    /// Tamanho da folha em mm, já na orientação.
    pub fn folha(&self) -> (f32, f32) {
        let p = PAPEIS[self.indice()];
        if self.paisagem { (p.3, p.2) } else { (p.2, p.3) }
    }
    /// Margens que não comem a folha inteira.
    pub fn valida(&self) -> Result<(), String> {
        let (w, h) = self.folha();
        let [e, d, s, i] = self.margens;
        if self.margens.iter().any(|m| !m.is_finite() || *m < 0.0) {
            return Err("As margens têm de ser números a partir de zero.".into());
        }
        if e + d > w - 20.0 || s + i > h - 20.0 {
            return Err("As margens não cabem nesse papel: sobra menos de 2 cm para o texto.".into());
        }
        Ok(())
    }
}

/// "20,5" ou "20.5" → 20,5.
pub fn le_mm(t: &str) -> Option<f32> {
    t.trim().trim_end_matches("mm").trim().replace(',', ".").parse::<f32>().ok().filter(|v| v.is_finite() && (0.0..=500.0).contains(v))
}

pub fn mostra_mm(v: f32) -> String {
    format!("{}", (v * 10.0).round() / 10.0).replace('.', ",")
}

/// Troca os códigos do cabeçalho: `&f` nome, `&p` página, `&d` data, `&t` hora, `&&` o próprio
/// "&"; `&l`, `&c` e `&r` mandam o que vem depois para a esquerda, o centro ou a direita.
/// Devolve [esquerda, centro, direita]; sem código de posição, vai para o centro.
pub fn expande(t: &str, nome: &str, pagina: usize, data: &str, hora: &str) -> [String; 3] {
    let mut v = [String::new(), String::new(), String::new()];
    let mut onde = 1;
    let mut it = t.chars();
    while let Some(c) = it.next() {
        if c != '&' {
            v[onde].push(c);
            continue;
        }
        match it.next() {
            Some('f' | 'F') => v[onde].push_str(nome),
            Some('p' | 'P') => v[onde].push_str(&pagina.to_string()),
            Some('d' | 'D') => v[onde].push_str(data),
            Some('t' | 'T') => v[onde].push_str(hora),
            Some('l' | 'L') => onde = 0,
            Some('c' | 'C') => onde = 1,
            Some('r' | 'R') => onde = 2,
            Some('&') => v[onde].push('&'),
            Some(x) => v[onde].extend(['&', x]),
            None => v[onde].push('&'),
        }
    }
    v
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn codigos() {
        let e = |t| expande(t, "a.txt", 3, "01/02/2030", "10:20");
        assert_eq!(e("&f"), ["", "a.txt", ""]);
        assert_eq!(e("&l&d &t&cPágina &p&rA && B"), ["01/02/2030 10:20", "Página 3", "A & B"]);
        assert_eq!(e("&F &x &"), ["", "a.txt &x &", ""]);
        assert_eq!(e(""), ["", "", ""]);
    }

    #[test]
    fn margens() {
        let mut p = Pagina::default();
        assert!(p.valida().is_ok());
        p.margens = [150.0, 60.0, 10.0, 10.0];
        assert!(p.valida().is_err());
        p.paisagem = true;
        assert!(p.valida().is_ok());
        assert_eq!(p.folha(), (297.0, 210.0));
        assert_eq!((le_mm("12,5"), le_mm(" 7 mm"), le_mm("x"), le_mm("-3")), (Some(12.5), Some(7.0), None, None));
        assert_eq!(mostra_mm(12.5), "12,5");
        // Configuração antiga (sem o campo) abre com o padrão.
        assert_eq!(serde_json::from_str::<Pagina>("{}").unwrap(), Pagina::default());
    }
}
