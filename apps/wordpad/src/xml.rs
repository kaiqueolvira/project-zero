//! Árvore XML pequena para DOCX e ODT. O arquivo é dado não confiável: sem DTD, sem entidade
//! externa, com limite de profundidade e de tamanho.

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

const FUNDO: usize = 256;
const MAX_NOS: usize = 3_000_000;

#[derive(Debug, Default)]
pub struct No {
    /// Nome sem o prefixo: `w:p` vira `p`. Texto solto tem nome vazio.
    pub nome: String,
    pub atrs: Vec<(String, String)>,
    pub filhos: Vec<No>,
    pub texto: String,
}

impl No {
    /// Atributo pelo nome sem prefixo.
    pub fn a(&self, nome: &str) -> Option<&str> {
        self.atrs.iter().find(|(n, _)| n == nome).map(|(_, v)| v.as_str())
    }
    pub fn f(&self, nome: &str) -> Option<&No> {
        self.filhos.iter().find(|f| f.nome == nome)
    }
    pub fn fs<'a>(&'a self, nome: &'a str) -> impl Iterator<Item = &'a No> {
        self.filhos.iter().filter(move |f| f.nome == nome)
    }
    /// Desce por uma sequência de nomes.
    pub fn em(&self, nomes: &[&str]) -> Option<&No> {
        nomes.iter().try_fold(self, |n, x| n.f(x))
    }
    /// Procura em toda a árvore abaixo.
    pub fn acha(&self, nome: &str) -> Option<&No> {
        self.filhos.iter().find_map(|f| if f.nome == nome { Some(f) } else { f.acha(nome) })
    }
}

fn local(n: &[u8]) -> String {
    let n = n.rsplit(|b| *b == b':').next().unwrap_or(n);
    String::from_utf8_lossy(n).into_owned()
}

fn no(e: &BytesStart) -> No {
    let atrs = e
        .attributes()
        .with_checks(false)
        .flatten()
        .map(|a| {
            let v = String::from_utf8_lossy(&a.value);
            let v = quick_xml::escape::unescape(&v).map(|v| v.into_owned()).unwrap_or_else(|_| v.to_string());
            (local(a.key.as_ref()), v)
        })
        .collect();
    No { nome: local(e.name().as_ref()), atrs, ..Default::default() }
}

fn em_texto(b: &[u8]) -> String {
    let u16s = |b: &[u8], f: fn([u8; 2]) -> u16| String::from_utf16_lossy(&b.chunks_exact(2).map(|c| f([c[0], c[1]])).collect::<Vec<_>>());
    match b {
        [0xFF, 0xFE, r @ ..] => u16s(r, u16::from_le_bytes),
        [0xFE, 0xFF, r @ ..] => u16s(r, u16::from_be_bytes),
        [0xEF, 0xBB, 0xBF, r @ ..] => String::from_utf8_lossy(r).into_owned(),
        _ => String::from_utf8_lossy(b).into_owned(),
    }
}

pub fn ler(b: &[u8]) -> Result<No, String> {
    let ruim = || "O conteúdo do documento está estragado.".to_string();
    let t = em_texto(b);
    let mut r = Reader::from_str(&t);
    r.config_mut().check_end_names = false;
    let mut pilha = vec![No::default()];
    let mut nos = 0;
    let solta = |pilha: &mut Vec<No>, s: &str| {
        let Some(p) = pilha.last_mut() else { return };
        match p.filhos.last_mut() {
            Some(f) if f.nome.is_empty() => f.texto.push_str(s),
            _ => p.filhos.push(No { texto: s.into(), ..Default::default() }),
        }
    };
    loop {
        nos += 1;
        if nos > MAX_NOS {
            return Err("O documento é grande demais.".into());
        }
        match r.read_event().map_err(|_| ruim())? {
            Event::Start(e) => {
                if pilha.len() > FUNDO {
                    return Err(ruim());
                }
                pilha.push(no(&e));
            }
            Event::Empty(e) => {
                if let Some(p) = pilha.last_mut() {
                    p.filhos.push(no(&e));
                }
            }
            Event::End(_) => {
                let f = pilha.pop().ok_or_else(ruim)?;
                pilha.last_mut().ok_or_else(ruim)?.filhos.push(f);
            }
            Event::Text(x) => solta(&mut pilha, &x.decode().map_err(|_| ruim())?),
            Event::CData(x) => solta(&mut pilha, &x.decode().map_err(|_| ruim())?),
            Event::GeneralRef(x) => {
                let c = match x.resolve_char_ref() {
                    Ok(Some(c)) => c.to_string(),
                    _ => match x.decode().map_err(|_| ruim())?.as_ref() {
                        "amp" => "&",
                        "lt" => "<",
                        "gt" => ">",
                        "quot" => "\"",
                        "apos" => "'",
                        _ => return Err(ruim()),
                    }
                    .into(),
                };
                solta(&mut pilha, &c);
            }
            Event::DocType(_) => return Err("O documento usa um recurso de XML que não é aceito por segurança.".into()),
            Event::Eof => break,
            _ => {}
        }
    }
    if pilha.len() != 1 {
        return Err(ruim());
    }
    pilha.pop().and_then(|mut p| p.filhos.drain(..).find(|f| !f.nome.is_empty())).ok_or_else(ruim)
}

/// Texto pronto para entrar no XML. Caracteres que o XML proíbe somem.
pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => o += "&amp;",
            '<' => o += "&lt;",
            '>' => o += "&gt;",
            '"' => o += "&quot;",
            '\t' | '\n' | '\r' => o.push(c),
            '\0'..='\u{1F}' | '\u{FFFE}' | '\u{FFFF}' => {}
            c => o.push(c),
        }
    }
    o
}

/// "#a1b2c3" ou "a1b2c3".
pub fn cor(s: &str) -> Option<[u8; 3]> {
    let s = s.trim_start_matches('#');
    if s.len() != 6 || !s.is_ascii() {
        return None;
    }
    let v = u32::from_str_radix(s, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}
pub fn hex([r, g, b]: [u8; 3]) -> String {
    format!("{r:02x}{g:02x}{b:02x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arvore() {
        let n = ler("\u{FEFF}<?xml version=\"1.0\"?><w:a x:b=\"1 &amp; 2\"><c>olá &lt;&#x41;&gt; <![CDATA[<b>]]></c><c/></w:a>".as_bytes()).unwrap();
        assert_eq!((n.nome.as_str(), n.a("b")), ("a", Some("1 & 2")));
        assert_eq!(n.f("c").unwrap().filhos[0].texto, "olá <A> <b>");
        assert_eq!(n.fs("c").count(), 2);
    }

    #[test]
    fn recusa() {
        assert!(ler(b"").is_err());
        assert!(ler(b"<a><b></b>").is_err());
        assert!(ler(b"<!DOCTYPE a [<!ENTITY x \"y\">]><a>&x;</a>").is_err());
        assert!(ler(b"<a>&x;</a>").is_err());
        assert!(ler("<a>".repeat(1000).as_bytes()).is_err());
    }

    #[test]
    fn cores_e_escape() {
        assert_eq!(cor("#0A0b0C"), Some([10, 11, 12]));
        assert_eq!((cor("auto"), cor("é1234")), (None, None));
        assert_eq!(esc("a<\u{1}&\"b"), "a&lt;&amp;&quot;b");
    }
}
