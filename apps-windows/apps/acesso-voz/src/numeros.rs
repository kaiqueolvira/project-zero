//! Números por extenso em português, ida e volta (0 a 999), e a limpeza do texto falado.

const UNIDADES: [&str; 20] = [
    "zero", "um", "dois", "três", "quatro", "cinco", "seis", "sete", "oito", "nove", "dez", "onze", "doze", "treze",
    "quatorze", "quinze", "dezesseis", "dezessete", "dezoito", "dezenove",
];
const DEZENAS: [&str; 10] =
    ["", "", "vinte", "trinta", "quarenta", "cinquenta", "sessenta", "setenta", "oitenta", "noventa"];
const CENTENAS: [&str; 10] = [
    "", "cento", "duzentos", "trezentos", "quatrocentos", "quinhentos", "seiscentos", "setecentos", "oitocentos",
    "novecentos",
];

/// "42" vira "quarenta e dois".
pub fn por_extenso(n: u32) -> String {
    match n {
        0..=19 => UNIDADES[n as usize].into(),
        20..=99 if n % 10 == 0 => DEZENAS[n as usize / 10].into(),
        20..=99 => format!("{} e {}", DEZENAS[n as usize / 10], UNIDADES[n as usize % 10]),
        100 => "cem".into(),
        101..=999 if n % 100 == 0 => CENTENAS[n as usize / 100].into(),
        101..=999 => format!("{} e {}", CENTENAS[n as usize / 100], por_extenso(n % 100)),
        _ => n.to_string(),
    }
}

/// Minúsculas, sem acento e sem pontuação, um espaço entre palavras. É a forma em que tudo é
/// comparado: "Configurações." e "configuracoes" são a mesma coisa.
pub fn limpar(s: &str) -> String {
    let mut r = String::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        let c = match c {
            'á' | 'à' | 'ã' | 'â' | 'ä' => 'a',
            'é' | 'ê' | 'è' | 'ë' => 'e',
            'í' | 'î' | 'ì' | 'ï' => 'i',
            'ó' | 'ô' | 'õ' | 'ò' | 'ö' => 'o',
            'ú' | 'û' | 'ù' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c if c.is_alphanumeric() || c == '+' => c,
            _ => ' ',
        };
        if c != ' ' || !(r.is_empty() || r.ends_with(' ')) {
            r.push(c);
        }
    }
    r.truncate(r.trim_end().len());
    r
}

/// Lê um número (algarismos ou por extenso) que ocupe o texto inteiro, já limpo.
pub fn ler(s: &str) -> Option<u32> {
    if let Ok(n) = s.parse() {
        return Some(n);
    }
    let mut total = 0u32;
    // 3 = ainda vale centena, 2 = dezena, 1 = unidade, 0 = acabou.
    let mut casa = 3;
    let mut espera_numero = true;
    for p in s.split(' ') {
        if p == "e" {
            if espera_numero {
                return None;
            }
            espera_numero = true;
            continue;
        }
        if !espera_numero {
            return None;
        }
        let acha = |v: &[&str]| v.iter().position(|x| !x.is_empty() && limpar(x) == p).map(|i| i as u32);
        let (valor, de_casa, resta) = if p == "cem" {
            (100, 3, 0)
        } else if let Some(i) = acha(&CENTENAS) {
            (i * 100, 3, 2)
        } else if let Some(i) = acha(&DEZENAS) {
            (i * 10, 2, 1)
        } else {
            let i = match p {
                "uma" => 1,
                "duas" => 2,
                "catorze" => 14,
                "meia" => 6,
                _ => acha(&UNIDADES)?,
            };
            (i, if i >= 10 { 2 } else { 1 }, 0)
        };
        if casa < de_casa || (valor == 0 && total > 0) {
            return None;
        }
        total += valor;
        casa = resta;
        espera_numero = false;
    }
    (!espera_numero).then_some(total)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ida_e_volta() {
        for n in 0..1000 {
            assert_eq!(ler(&limpar(&por_extenso(n))), Some(n), "{}", por_extenso(n));
            assert_eq!(ler(&n.to_string()), Some(n));
        }
    }

    #[test]
    fn recusa_o_que_nao_e_numero() {
        for s in ["", "e", "e dois", "vinte e", "vinte dois", "dois e vinte", "cem e um", "dez e um", "um dois", "abrir", "vinte e zero"] {
            assert_eq!(ler(s), None, "{s}");
        }
        assert_eq!(ler("duas"), Some(2));
        assert_eq!(ler("catorze"), Some(14));
    }

    #[test]
    fn limpa() {
        assert_eq!(limpar("  Abrir, o Bloco de Notas! "), "abrir o bloco de notas");
        assert_eq!(limpar("CONFIGURAÇÕES"), "configuracoes");
        assert_eq!(limpar("..."), "");
    }
}
