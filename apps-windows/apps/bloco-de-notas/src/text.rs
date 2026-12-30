//! Leitura/gravação de texto (codificação, quebras de linha) e busca.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum LineEnding {
    Crlf,
    Lf,
    Cr,
}

impl LineEnding {
    pub fn label(self) -> &'static str {
        match self {
            LineEnding::Crlf => "Windows (CRLF)",
            LineEnding::Lf => "Unix (LF)",
            LineEnding::Cr => "Macintosh (CR)",
        }
    }
}

pub const ANSI: &str = "ANSI";
pub const UTF8: &str = "UTF-8";
/// Codificações que dá para escolher ao salvar, na ordem do original.
pub const CODIFICACOES: [&str; 5] = [ANSI, "UTF-16 LE", "UTF-16 BE", UTF8, "UTF-8 com BOM"];
pub const FINAIS: [LineEnding; 3] = [LineEnding::Crlf, LineEnding::Lf, LineEnding::Cr];

/// Nome conhecido da codificação (sessão antiga ou mexida cai em UTF-8).
pub fn codificacao(n: &str) -> &'static str {
    CODIFICACOES.iter().copied().find(|c| *c == n).unwrap_or(UTF8)
}

pub struct Decoded {
    pub text: String,
    pub encoding: &'static str,
    pub line_ending: LineEnding,
    /// Havia bytes que não formam letra nesta codificação: salvar por cima os perderia.
    pub ruim: bool,
}

/// Codificação pelo BOM, pelo conteúdo (UTF-16 sem BOM, UTF-8 válido) ou ANSI.
fn adivinha(b: &[u8]) -> &'static str {
    if b.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return "UTF-8 com BOM";
    } else if b.starts_with(&[0xFF, 0xFE]) {
        return "UTF-16 LE";
    } else if b.starts_with(&[0xFE, 0xFF]) {
        return "UTF-16 BE";
    }
    // UTF-16 sem BOM: texto comum tem um zero a cada dois bytes, sempre do mesmo lado.
    let am = &b[..b.len().min(4096) & !1];
    if b.len() % 2 == 0 && am.len() >= 4 {
        let z = |k: usize| am.iter().skip(k).step_by(2).filter(|x| **x == 0).count() * 2;
        let (par, imp) = (z(0), z(1));
        if imp * 10 > am.len() * 7 && par == 0 {
            return "UTF-16 LE";
        } else if par * 10 > am.len() * 7 && imp == 0 {
            return "UTF-16 BE";
        }
    }
    if std::str::from_utf8(b).is_ok() { UTF8 } else { ANSI }
}

/// Detecta a codificação e normaliza as quebras de linha para '\n'.
pub fn decode(bytes: &[u8]) -> Decoded {
    decode_como(bytes, adivinha(bytes))
}

/// Lê com a codificação pedida (menu "Reabrir com codificação").
pub fn decode_como(bytes: &[u8], encoding: &str) -> Decoded {
    let encoding = codificacao(encoding);
    let sem = |bom: &[u8]| bytes.strip_prefix(bom).unwrap_or(bytes);
    let (raw, ruim) = match encoding {
        ANSI => {
            let (t, e) = encoding_rs::WINDOWS_1252.decode_without_bom_handling(bytes);
            (t.into_owned(), e)
        }
        "UTF-16 LE" => {
            let (t, e) = encoding_rs::UTF_16LE.decode_without_bom_handling(sem(&[0xFF, 0xFE]));
            (t.into_owned(), e)
        }
        "UTF-16 BE" => {
            let (t, e) = encoding_rs::UTF_16BE.decode_without_bom_handling(sem(&[0xFE, 0xFF]));
            (t.into_owned(), e)
        }
        _ => match std::str::from_utf8(sem(&[0xEF, 0xBB, 0xBF])) {
            Ok(s) => (s.to_owned(), false),
            Err(_) => (String::from_utf8_lossy(sem(&[0xEF, 0xBB, 0xBF])).into_owned(), true),
        },
    };
    let crlf = raw.matches("\r\n").count();
    let lf = raw.matches('\n').count() - crlf;
    let cr = raw.matches('\r').count() - crlf;
    let line_ending = if crlf >= lf && crlf >= cr {
        LineEnding::Crlf
    } else if lf >= cr {
        LineEnding::Lf
    } else {
        LineEnding::Cr
    };
    let text = if crlf + cr > 0 { raw.replace("\r\n", "\n").replace('\r', "\n") } else { raw };
    Decoded { text, encoding, line_ending, ruim }
}

/// Letras que a codificação não tem: quantas, e até oito delas para mostrar no aviso.
pub fn perdidas(text: &str, encoding: &str) -> (usize, String) {
    if codificacao(encoding) != ANSI || text.is_ascii() {
        return (0, String::new());
    }
    let (mut n, mut ex) = (0, String::new());
    let mut b = [0; 4];
    for c in text.chars().filter(|c| !c.is_ascii()) {
        if encoding_rs::WINDOWS_1252.encode(c.encode_utf8(&mut b)).2 {
            n += 1;
            if ex.chars().count() < 8 && !ex.contains(c) {
                ex.push(c);
            }
        }
    }
    (n, ex)
}

/// Bytes do arquivo, na codificação e com o fim de linha pedidos. Letra que não existe em ANSI
/// vira "?" (quem chama avisa antes).
pub fn encode(text: &str, ending: LineEnding, encoding: &str) -> Vec<u8> {
    use std::borrow::Cow;
    let t: Cow<str> = match ending {
        LineEnding::Lf => text.into(),
        LineEnding::Crlf => text.replace('\n', "\r\n").into(),
        LineEnding::Cr => text.replace('\n', "\r").into(),
    };
    match codificacao(encoding) {
        ANSI => {
            let mut v = Vec::with_capacity(t.len());
            let mut b = [0; 4];
            for c in t.chars() {
                match c {
                    c if c.is_ascii() => v.push(c as u8),
                    c => {
                        let (x, _, ruim) = encoding_rs::WINDOWS_1252.encode(c.encode_utf8(&mut b));
                        if ruim { v.push(b'?') } else { v.extend_from_slice(&x) }
                    }
                }
            }
            v
        }
        "UTF-16 LE" => [0xFF, 0xFE].into_iter().chain(t.encode_utf16().flat_map(u16::to_le_bytes)).collect(),
        "UTF-16 BE" => [0xFE, 0xFF].into_iter().chain(t.encode_utf16().flat_map(u16::to_be_bytes)).collect(),
        "UTF-8 com BOM" => [0xEF, 0xBB, 0xBF].into_iter().chain(t.bytes()).collect(),
        _ => t.into_owned().into_bytes(),
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Busca {
    pub caixa: bool,
    pub inteira: bool,
}

/// Ocorrências de `q`, só palavras inteiras se pedido.
pub fn procura(t: &str, q: &str, o: Busca) -> Vec<(usize, usize)> {
    let mut v = find_all(t, q, o.caixa);
    if o.inteira {
        let letra = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
        v.retain(|&(a, z)| {
            !(letra(t[..a].chars().next_back()) && letra(t[a..].chars().next())) && !(letra(t[z..].chars().next()) && letra(t[..z].chars().next_back()))
        });
    }
    v
}

/// Todas as ocorrências (início, fim em bytes) de `query`, sem sobreposição.
pub fn find_all(text: &str, query: &str, match_case: bool) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    if query.is_empty() {
        return out;
    }
    if match_case {
        let mut from = 0;
        while let Some(i) = text[from..].find(query) {
            let s = from + i;
            out.push((s, s + query.len()));
            from = s + query.len();
        }
        return out;
    }
    let q: Vec<char> = query.chars().flat_map(char::to_lowercase).collect();
    let mut i = 0;
    while i < text.len() {
        // A busca comum é por texto simples: pula direto o que nem começa igual.
        let b = text.as_bytes()[i];
        if b < 128 && q[0].is_ascii() && b.to_ascii_lowercase() != q[0] as u8 {
            i += 1;
            continue;
        }
        if let Some(end) = match_at(text, i, &q) {
            out.push((i, end));
            i = end;
        } else {
            i += text[i..].chars().next().map(char::len_utf8).unwrap_or(1);
        }
    }
    out
}

fn match_at(text: &str, start: usize, q: &[char]) -> Option<usize> {
    let mut qi = 0;
    for (off, c) in text[start..].char_indices() {
        for lc in c.to_lowercase() {
            if qi >= q.len() || q[qi] != lc {
                return None;
            }
            qi += 1;
        }
        if qi == q.len() {
            return Some(start + off + c.len_utf8());
        }
    }
    None
}

/// Lista de arquivos recentes: põe `path` no topo, sem repetir, com no máximo `max` itens.
pub fn push_recent<T: PartialEq>(list: &mut Vec<T>, path: T, max: usize) {
    list.retain(|p| *p != path);
    list.insert(0, path);
    list.truncate(max);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_crlf_and_ansi() {
        let d = decode(b"a\r\nb\r\n");
        assert_eq!(d.text, "a\nb\n");
        assert_eq!(d.line_ending, LineEnding::Crlf);
        let d = decode(&[0x63, 0x61, 0x66, 0xE9]); // "café" em Windows-1252
        assert_eq!(d.text, "café");
        assert_eq!(d.encoding, "ANSI");
        assert_eq!(encode("a\nb", LineEnding::Crlf, UTF8), b"a\r\nb");
    }

    #[test]
    fn finds_case_insensitive() {
        assert_eq!(find_all("Olá olá OLÁ", "olá", false).len(), 3);
        assert_eq!(find_all("Olá olá OLÁ", "olá", true), vec![(5, 9)]);
    }

    #[test]
    fn codificacoes_vao_e_voltam() {
        let t = "Olá, ação €\nfim 😀\n";
        for c in CODIFICACOES {
            let t = if c == ANSI { "Olá, ação €\nfim\n" } else { t };
            for f in FINAIS {
                let b = encode(t, f, c);
                let d = decode(&b);
                assert_eq!((d.text.as_str(), d.encoding, d.line_ending, d.ruim), (t, c, f, false));
            }
        }
        // UTF-16 sem BOM também é reconhecido.
        let b: Vec<u8> = "linha comum".encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert_eq!(decode(&b).text, "linha comum");
    }

    #[test]
    fn avisa_o_que_se_perderia() {
        assert_eq!(perdidas("ação €", ANSI), (0, String::new()));
        assert_eq!(perdidas("aλ😀λ", ANSI), (3, "λ😀".into()));
        assert_eq!(perdidas("aλ😀λ", UTF8).0, 0);
        assert_eq!(encode("aλ😀", LineEnding::Lf, ANSI), b"a??");
        // Todos os 256 bytes de um arquivo ANSI sobrevivem.
        let b: Vec<u8> = (0..=255u8).filter(|b| *b != b'\r').collect();
        assert_eq!(encode(&decode_como(&b, ANSI).text, LineEnding::Lf, ANSI), b);
        assert!(decode_como(&[b'a', 0xE9, b'b'], UTF8).ruim);
    }

    #[test]
    fn palavra_inteira() {
        let o = Busca { inteira: true, caixa: false };
        assert_eq!(procura("casa casas (Casa)", "casa", o), vec![(0, 4), (12, 16)]);
        assert_eq!(procura("a-b", "-", o).len(), 1);
    }

    #[test]
    fn recentes() {
        let mut l = vec![1, 2, 3];
        push_recent(&mut l, 3, 3);
        assert_eq!(l, vec![3, 1, 2]);
        push_recent(&mut l, 9, 3);
        assert_eq!(l, vec![9, 3, 1]);
    }
}
