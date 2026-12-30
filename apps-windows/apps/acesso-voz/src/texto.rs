//! Contas de texto: juntar o que foi ditado, trocar maiúsculas e tirar palavras do campo.

use crate::comandos::Formato;

/// Prepara o ditado para entrar depois de `antes` (o fim do que já está escrito): espaço quando
/// precisa e maiúscula no começo de frase.
pub fn juntar(antes: &str, novo: &str) -> String {
    let fim = antes.trim_end_matches(' ');
    let comeco = fim.is_empty() || fim.ends_with(['.', '!', '?', '\n']);
    let mut s = String::new();
    let cola = novo.starts_with([' ', ',', '.', ';', ':', '!', '?', ')', '”', '%', '\n']);
    if !(antes.is_empty() || antes.ends_with([' ', '\n', '(', '“', '/', '@', '#']) || cola) {
        s.push(' ');
    }
    let mut c = novo.chars();
    match c.next() {
        Some(p) if comeco => s.extend(p.to_uppercase()),
        Some(p) => s.push(p),
        None => return String::new(),
    }
    s.push_str(c.as_str());
    s
}

/// Dá a `novo` o espaço da frente e a maiúscula do trecho que ele vai substituir.
pub fn como(antigo: &str, novo: &str) -> String {
    let mut s: String = antigo.chars().take_while(|c| c.is_whitespace()).collect();
    let mut c = novo.trim().chars();
    match c.next() {
        Some(p) if antigo.trim_start().starts_with(char::is_uppercase) => s.extend(p.to_uppercase()),
        Some(p) => s.push(p),
        None => {}
    }
    s.push_str(c.as_str());
    s
}

pub fn formatar(t: &str, f: Formato) -> Option<String> {
    match f {
        Formato::Maiusculas => Some(t.to_uppercase()),
        Formato::Minusculas => Some(t.to_lowercase()),
        Formato::Iniciais => {
            let mut inicio = true;
            let mut s = String::with_capacity(t.len());
            for c in t.chars() {
                if inicio && c.is_alphabetic() { s.extend(c.to_uppercase()) } else { s.extend(c.to_lowercase()) }
                inicio = !(c.is_alphanumeric() || c == '\'' || c == '’');
            }
            Some(s)
        }
        // Estes são atalhos do próprio programa.
        Formato::Negrito | Formato::Italico | Formato::Sublinhado => None,
    }
}

/// Palavras diferentes de um texto, com 2 letras ou mais.
pub fn palavras(t: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for p in t.split(|c: char| !c.is_alphanumeric()).filter(|p| p.chars().count() > 1) {
        let p = p.to_lowercase();
        if !v.contains(&p) {
            v.push(p);
        }
    }
    v
}

/// O texto de uma palavra até a outra, com as duas dentro.
pub fn entre(texto: &str, de: &str, ate: &str) -> Option<String> {
    let fim = texto.rfind(&achar(texto, ate)?)? + achar(texto, ate)?.len();
    let ini = texto[..fim].rfind(&achar(&texto[..fim], de)?)?;
    Some(texto[ini..fim].into())
}

/// Acha no texto o trecho falado (sem acento nem maiúscula) e devolve como está escrito. Fica
/// com a última vez que aparece, que costuma ser a mais recente.
pub fn achar(texto: &str, falado: &str) -> Option<String> {
    let alvo: Vec<String> = crate::numeros::limpar(falado).split(' ').map(String::from).collect();
    // (início, fim, palavra limpa)
    let mut ps: Vec<(usize, usize, String)> = Vec::new();
    let mut ini = None;
    for (i, c) in texto.char_indices().chain([(texto.len(), ' ')]) {
        match (c.is_alphanumeric(), ini) {
            (true, None) => ini = Some(i),
            (false, Some(a)) => {
                ps.push((a, i, crate::numeros::limpar(&texto[a..i])));
                ini = None;
            }
            _ => {}
        }
    }
    ps.windows(alvo.len()).rev().find(|w| w.iter().zip(&alvo).all(|(a, b)| &a.2 == b)).map(|w| texto[w[0].0..w[w.len() - 1].1].into())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn junta_com_espaco_e_maiuscula() {
        assert_eq!(juntar("", "bom dia"), "Bom dia");
        assert_eq!(juntar("Bom dia", "pessoal"), " pessoal");
        assert_eq!(juntar("Bom dia", ","), ",");
        assert_eq!(juntar("Bom dia.", "tudo bem"), " Tudo bem");
        assert_eq!(juntar("Oi.\n", "é hoje"), "É hoje");
        assert_eq!(juntar("(", "veja"), "veja");
        assert_eq!(juntar("x", ""), "");
    }

    #[test]
    fn formata() {
        assert_eq!(formatar("reunião às 10h", Formato::Maiusculas).unwrap(), "REUNIÃO ÀS 10H");
        assert_eq!(formatar("BOM dia, joão d'ávila", Formato::Iniciais).unwrap(), "Bom Dia, João D'ávila");
        assert_eq!(formatar("ABC", Formato::Minusculas).unwrap(), "abc");
        assert_eq!(formatar("abc", Formato::Negrito), None);
    }

    #[test]
    fn acha_como_esta_escrito() {
        let t = "A Reunião é sexta. Outra REUNIÃO, segunda-feira";
        assert_eq!(achar(t, "reuniao").as_deref(), Some("REUNIÃO"));
        assert_eq!(achar(t, "reunião é sexta").as_deref(), Some("Reunião é sexta"));
        assert_eq!(achar(t, "segunda feira").as_deref(), Some("segunda-feira"));
        assert_eq!(achar(t, "terça"), None);
        assert_eq!(entre(t, "reunião", "segunda").as_deref(), Some("REUNIÃO, segunda"));
        assert_eq!(entre(t, "sexta", "segunda feira").as_deref(), Some("sexta. Outra REUNIÃO, segunda-feira"));
        assert_eq!(entre(t, "segunda", "sexta"), None);
        assert_eq!(como(" Tudo bem", "tudo vem"), " Tudo vem");
        assert_eq!(como("casa", " Caça."), "Caça.");
        assert_eq!(palavras("Oi, oi! A casa casa."), ["oi", "casa"]);
    }
}
