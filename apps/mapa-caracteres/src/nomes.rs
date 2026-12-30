//! Nomes dos caracteres. Vêm da `getuname.dll`, a mesma tabela que o Mapa de Caracteres do
//! Windows usa, no idioma do Windows. Ela só cobre os códigos de 4 dígitos; para os emojis entra a
//! lista em português do nosso Teclado Virtual.

use std::collections::HashMap;
use std::sync::OnceLock;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::core::{s, w};

type FnNome = unsafe extern "system" fn(u16, *mut u16) -> i32;

fn do_windows() -> Option<FnNome> {
    static F: OnceLock<Option<FnNome>> = OnceLock::new();
    *F.get_or_init(|| unsafe {
        let m = LoadLibraryExW(w!("getuname.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        let p = GetProcAddress(m, s!("GetUName"))?;
        Some(std::mem::transmute::<unsafe extern "system" fn() -> isize, FnNome>(p))
    })
}

fn emojis() -> &'static HashMap<u32, &'static str> {
    static T: OnceLock<HashMap<u32, &'static str>> = OnceLock::new();
    T.get_or_init(|| {
        include_str!("../../teclado-virtual/src/emojis.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| l.split_once(' '))
            .filter_map(|(c, n)| Some((c.chars().next()? as u32, n)))
            .collect()
    })
}

/// Nome do caractere, ou vazio se nenhuma tabela o conhece.
pub fn nome(c: u32) -> String {
    if let Some(n) = emojis().get(&c).filter(|_| c > 0xFFFF) {
        return n.to_string();
    }
    if (0xE000..=0xF8FF).contains(&c) || c > 0xF_0000 {
        return "Uso privado (o desenho é da própria fonte)".into();
    }
    let (Some(f), Ok(c)) = (do_windows(), u16::try_from(c)) else { return String::new() };
    let mut b = [0u16; 1024];
    let n = unsafe { f(c, b.as_mut_ptr()) }.clamp(0, 1023) as usize;
    let n = b[..n].iter().position(|x| *x == 0).unwrap_or(n);
    String::from_utf16_lossy(&b[..n]).trim().to_string()
}

/// Sem maiúsculas nem acentos, para comparar.
pub fn chao(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

/// Nomes de todos os códigos, já sem acento, para a busca. Demora um instante: monte fora da tela.
pub fn indice() -> &'static HashMap<u32, String> {
    static T: OnceLock<HashMap<u32, String>> = OnceLock::new();
    T.get_or_init(|| {
        (0x20..0xE000u32)
            .chain(0xF900..0xFFFE)
            .chain(emojis().keys().copied().filter(|c| *c > 0xFFFF))
            .filter_map(|c| {
                let n = chao(&nome(c));
                (!n.is_empty()).then_some((c, n))
            })
            .collect()
    })
}

/// O que a busca pede.
#[derive(Debug, PartialEq)]
pub enum Pedido {
    Tudo,
    Codigo(u32),
    Letra(u32),
    /// Todas estas palavras no nome. O código serve quando o texto também é um número hexadecimal.
    Palavras(Vec<String>, Option<u32>),
}

pub fn entender(q: &str) -> Pedido {
    let q = q.trim();
    if q.is_empty() {
        return Pedido::Tudo;
    }
    let mut cs = q.chars();
    if let (Some(c), None) = (cs.next(), cs.next()) {
        return Pedido::Letra(c as u32);
    }
    let hex = |s: &str| u32::from_str_radix(s, 16).ok().filter(|c| char::from_u32(*c).is_some());
    let baixo = q.to_lowercase();
    for p in ["u+", "0x", "\\u", "&#x"] {
        if let Some(c) = baixo.strip_prefix(p).and_then(|r| hex(r.trim_matches(|c| matches!(c, '{' | '}' | ';')))) {
            return Pedido::Codigo(c);
        }
    }
    if let Some(c) = baixo.strip_prefix("&#").and_then(|r| r.trim_end_matches(';').parse().ok()).filter(|c| char::from_u32(*c).is_some()) {
        return Pedido::Codigo(c);
    }
    let codigo = if (4..=6).contains(&q.len()) { hex(q) } else { None };
    Pedido::Palavras(chao(q).split_whitespace().map(String::from).collect(), codigo)
}

pub fn combina(nome: &str, palavras: &[String]) -> bool {
    // Uma letra sozinha ("letra c") só vale como palavra inteira.
    palavras.iter().all(|p| if p.chars().count() == 1 { nome.split_whitespace().any(|n| n == p) } else { nome.contains(p.as_str()) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entende_o_que_se_digita() {
        assert_eq!(entender("  "), Pedido::Tudo);
        assert_eq!(entender("é"), Pedido::Letra(0xE9));
        for q in ["U+00E9", "u+e9", "0xE9", "&#233;", "&#xE9;", "\\u00e9", "\\u{e9}"] {
            assert_eq!(entender(q), Pedido::Codigo(0xE9), "{q}");
        }
        assert_eq!(entender("Letra É"), Pedido::Palavras(vec!["letra".into(), "e".into()], None));
        assert_eq!(entender("cafe"), Pedido::Palavras(vec!["cafe".into()], Some(0xCAFE)));
        // Metade de par substituto não é caractere.
        assert_eq!(entender("U+D800"), Pedido::Palavras(vec!["u+d800".into()], None));
    }

    #[test]
    fn nomes_do_windows_e_dos_emojis() {
        // O idioma depende do Windows; o que vale é existir e ser diferente entre letras.
        let (a, e) = (nome('a' as u32), nome('€' as u32));
        assert!(a.len() > 3 && e.len() > 3 && a != e, "{a} / {e}");
        println!("a = {a}; € = {e}; é = {}", nome(0xE9));
        assert_eq!(nome('😂' as u32), "chorando de rir risada lágrimas");
        assert!(nome(0xE001).starts_with("Uso privado"));
        assert_eq!(nome(0x2_0001), "");
    }

    #[test]
    fn busca_por_nome() {
        let i = indice();
        assert!(i.len() > 5000, "{}", i.len());
        assert!(combina(&i[&('😂' as u32)], &["rir".into(), "lagrimas".into()]));
        assert!(!combina("seta para a esquerda", &["seta".into(), "direita".into()]));
        assert!(combina("letra latina c", &["letra".into(), "c".into()]) && !combina("letra cirilica", &["letra".into(), "c".into()]));
    }
}
