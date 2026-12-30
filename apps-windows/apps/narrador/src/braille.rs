//! Texto em braille de seis pontos (português, grau 1), para o visualizador.

const LETRAS: &str = "⠁⠃⠉⠙⠑⠋⠛⠓⠊⠚⠅⠇⠍⠝⠕⠏⠟⠗⠎⠞⠥⠧⠺⠭⠽⠵";

fn sinal(c: char) -> &'static str {
    match c {
        'á' => "⠷",
        'é' => "⠿",
        'í' => "⠌",
        'ó' => "⠬",
        'ú' => "⠾",
        'â' => "⠡",
        'ê' => "⠣",
        'ô' => "⠹",
        'à' => "⠫",
        'ã' => "⠜",
        'õ' => "⠪",
        'ç' => "⠯",
        'ü' => "⠳",
        ',' => "⠂",
        ';' => "⠆",
        ':' => "⠒",
        '.' => "⠄",
        '?' => "⠢",
        '!' => "⠖",
        '-' => "⠤",
        '"' | '“' | '”' => "⠦",
        '*' => "⠔",
        '(' => "⠣⠄",
        ')' => "⠠⠜",
        '+' => "⠖",
        '=' => "⠶",
        '/' => "⠐⠂",
        '@' => "⠱",
        '%' => "⠸⠴",
        '$' => "⠰",
        ' ' | '\n' | '\r' | '\t' => "⠀",
        // Sem sinal conhecido: célula cheia, para a falta aparecer.
        _ => "⠿⠿",
    }
}

pub fn traduzir(t: &str) -> String {
    let mut s = String::new();
    let mut numero = false;
    for palavra in t.split_inclusive(char::is_whitespace) {
        let letras: Vec<char> = palavra.chars().filter(|c| c.is_alphabetic()).collect();
        // Palavra toda em maiúsculas leva o sinal duas vezes, no começo.
        let caixa_alta = letras.len() > 1 && letras.iter().all(|c| c.is_uppercase());
        if caixa_alta {
            s += "⠨⠨";
        }
        for c in palavra.chars() {
            if let Some(d) = c.to_digit(10) {
                if !std::mem::replace(&mut numero, true) {
                    s.push('⠼');
                }
                s.extend(LETRAS.chars().nth((d as usize + 9) % 10));
                continue;
            }
            // Ponto e vírgula dentro do número não encerram o sinal de número.
            if !(numero && matches!(c, '.' | ',')) {
                numero = false;
            }
            if c.is_uppercase() && !caixa_alta {
                s.push('⠨');
            }
            for m in c.to_lowercase() {
                match m {
                    'a'..='z' => s.extend(LETRAS.chars().nth((m as u8 - b'a') as usize)),
                    m => s += sinal(m),
                }
            }
        }
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn letras_numeros_e_acentos() {
        assert_eq!(traduzir("abc"), "⠁⠃⠉");
        assert_eq!(traduzir("Ana"), "⠨⠁⠝⠁");
        assert_eq!(traduzir("RG 10"), "⠨⠨⠗⠛⠀⠼⠁⠚");
        assert_eq!(traduzir("1,5"), "⠼⠁⠂⠑");
        assert_eq!(traduzir("ação"), "⠁⠯⠜⠕");
        assert!(traduzir("todas as teclas").chars().all(|c| ('\u{2800}'..='\u{283F}').contains(&c)));
    }
}
