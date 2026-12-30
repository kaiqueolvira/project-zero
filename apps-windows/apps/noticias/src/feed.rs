//! Leitura de RSS, RDF e Atom. O arquivo vem da internet e não é confiável: DTD e entidades
//! externas não são aceitas, HTML vira texto puro e só entram links http/https.

use chrono::{DateTime, NaiveDate, NaiveDateTime};
use roxmltree::{Document, Node, ParsingOptions};

const MAX_ITENS: usize = 200;
const MAX_TITULO: usize = 300;
const MAX_RESUMO: usize = 1500;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Item {
    pub titulo: String,
    pub resumo: String,
    pub link: String,
    /// Segundos desde 1970, se o feed disse.
    pub data: Option<i64>,
}

#[derive(Debug, PartialEq, Default)]
pub struct Feed {
    pub titulo: String,
    pub itens: Vec<Item>,
}

/// Bytes para texto, pela codificação que o arquivo diz ter.
fn decodificar(b: &[u8], tipo: &str) -> String {
    let rotulo = |s: &str| {
        let s = s.trim_start_matches([' ', '=']).trim_start_matches(['"', '\'']);
        let fim = s.find(['"', '\'', ';', ' ', '?']).unwrap_or(s.len());
        encoding_rs::Encoding::for_label(s[..fim].as_bytes())
    };
    let cabeca = String::from_utf8_lossy(&b[..b.len().min(200)]).to_lowercase();
    let xml = cabeca.split_once("?>").and_then(|(a, _)| a.split_once("encoding")).and_then(|(_, r)| rotulo(r));
    let http = || tipo.to_lowercase().split_once("charset").and_then(|(_, r)| rotulo(r));
    // `decode` já respeita a marca de ordem de bytes, se houver.
    xml.or_else(http).unwrap_or(encoding_rs::UTF_8).decode(b).0.into_owned()
}

/// Troca as entidades do HTML por letras. O que não conhece fica como está.
fn entidades(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut r = s;
    while let Some(i) = r.find('&') {
        o.push_str(&r[..i]);
        r = &r[i..];
        let fim = r.bytes().take(12).position(|b| b == b';');
        let c = fim.and_then(|f| {
            let n = &r[1..f];
            if let Some(h) = n.strip_prefix("#x").or_else(|| n.strip_prefix("#X")) {
                return u32::from_str_radix(h, 16).ok().and_then(char::from_u32);
            }
            if let Some(d) = n.strip_prefix('#') {
                return d.parse().ok().and_then(char::from_u32);
            }
            entidade(n)
        });
        match (c, fim) {
            (Some(c), Some(f)) => {
                o.push(c);
                r = &r[f + 1..];
            }
            _ => {
                o.push('&');
                r = &r[1..];
            }
        }
    }
    o.push_str(r);
    o
}

fn entidade(n: &str) -> Option<char> {
    const T: [(&str, char); 22] = [
        ("amp", '&'), ("lt", '<'), ("gt", '>'), ("quot", '"'), ("apos", '\''), ("nbsp", ' '), ("ndash", '–'), ("mdash", '—'), ("hellip", '…'), ("lsquo", '‘'), ("rsquo", '’'),
        ("ldquo", '“'), ("rdquo", '”'), ("bull", '•'), ("laquo", '«'), ("raquo", '»'), ("ordm", 'º'), ("ordf", 'ª'), ("deg", '°'), ("euro", '€'), ("ccedil", 'ç'), ("Ccedil", 'Ç'),
    ];
    if let Some((_, c)) = T.iter().find(|t| t.0 == n) {
        return Some(*c);
    }
    // aacute, Atilde, ocirc…: a letra e o acento.
    let mut cs = n.chars();
    let l = cs.next()?;
    let base = match cs.as_str() {
        "acute" => "aáeéiíoóuúAÁEÉIÍOÓUÚ",
        "grave" => "aàeèiìoòuùAÀEÈIÌOÒUÙ",
        "circ" => "aâeêiîoôuûAÂEÊIÎOÔUÛ",
        "tilde" => "aãoõnñAÃOÕNÑ",
        "uml" => "aäeëiïoöuüAÄEËIÏOÖUÜ",
        _ => return None,
    };
    let v: Vec<char> = base.chars().collect();
    v.chunks(2).find(|p| p[0] == l).map(|p| p[1])
}

/// HTML para texto puro, em uma linha só.
pub fn texto_puro(html: &str, max: usize) -> String {
    // Alguns feeds mandam o HTML com as entidades trocadas duas vezes; duas passadas bastam.
    let mut s = html.to_string();
    for _ in 0..2 {
        s = entidades(&sem_marcas(&s));
    }
    let s = sem_marcas(&s);
    let mut o = String::new();
    for p in s.split(|c: char| c.is_whitespace() || c.is_control()).filter(|p| !p.is_empty()) {
        if !o.is_empty() {
            o.push(' ');
        }
        // Marcas que invertem a direção do texto não entram.
        o.extend(p.chars().filter(|c| !matches!(*c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}' | '\u{200B}')));
        if o.len() > max * 4 {
            break;
        }
    }
    match o.char_indices().nth(max) {
        Some((i, _)) => format!("{}…", o[..i].trim_end()),
        None => o,
    }
}

fn sem_marcas(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    let mut r = s;
    while let Some(i) = r.find('<') {
        o.push_str(&r[..i]);
        r = &r[i..];
        let c = r[1..].chars().next();
        if !c.is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?')) {
            // "3 < 5" é texto.
            o.push('<');
            r = &r[1..];
            continue;
        }
        let nome: String = r[1..].chars().take_while(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect();
        // O miolo destes não é texto para ler.
        let fim = match nome.as_str() {
            "script" | "style" | "iframe" | "svg" => {
                let f = format!("</{nome}");
                r.to_ascii_lowercase().find(&f).unwrap_or(r.len())
            }
            _ if r.starts_with("<!--") => r.find("-->").map_or(r.len(), |f| f + 2),
            _ => 0,
        };
        r = r[fim..].find('>').map_or("", |f| &r[fim + f + 1..]);
        o.push(' ');
    }
    o.push_str(r);
    o
}

/// Só endereço da web, sem espaço, sem usuário e senha embutidos.
pub fn link_ok(s: &str) -> Option<String> {
    let s = s.trim();
    let baixo = s.get(..8.min(s.len())).unwrap_or_default().to_ascii_lowercase();
    let resto = if baixo.starts_with("https://") {
        &s[8..]
    } else if baixo.starts_with("http://") {
        &s[7..]
    } else {
        return None;
    };
    let casa = resto.split(['/', '?', '#']).next().unwrap_or_default();
    let bom = s.len() <= 2000
        && !casa.is_empty()
        && !casa.contains('@')
        && casa.chars().next().is_some_and(char::is_alphanumeric)
        && !s.chars().any(|c| c.is_whitespace() || c.is_control() || matches!(c, '"' | '<' | '>' | '\\' | '`'));
    bom.then(|| s.to_string())
}

fn data(s: &str) -> Option<i64> {
    let s = s.trim();
    let d = DateTime::parse_from_rfc3339(s).or_else(|_| DateTime::parse_from_rfc2822(s)).or_else(|_| DateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%z"));
    if let Ok(d) = d {
        return Some(d.timestamp());
    }
    // Meses e dias em português ("qua, 23 dez 2026 10:00:00 -0300"), como na Folha.
    let mut t = s.to_lowercase();
    for (a, b) in [("fev", "feb"), ("abr", "apr"), ("mai", "may"), ("ago", "aug"), ("set", "sep"), ("out", "oct"), ("dez", "dec")] {
        t = t.replace(&format!(" {a} "), &format!(" {b} "));
    }
    let sem_dia = t.split_once(", ").map_or(t.as_str(), |x| x.1).to_string();
    if let Ok(d) = DateTime::parse_from_rfc2822(&sem_dia).or_else(|_| DateTime::parse_from_str(&sem_dia, "%d %b %Y %H:%M:%S %z")) {
        return Some(d.timestamp());
    }
    // Sem fuso: vale o de Brasília.
    let brasilia = 3 * 3600;
    for f in ["%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M:%S", "%d/%m/%Y %H:%M", "%d %b %Y %H:%M:%S"] {
        if let Ok(d) = NaiveDateTime::parse_from_str(&sem_dia, f).or_else(|_| NaiveDateTime::parse_from_str(s, f)) {
            return Some(d.and_utc().timestamp() + brasilia);
        }
    }
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok().and_then(|d| d.and_hms_opt(12, 0, 0)).map(|d| d.and_utc().timestamp())
}

/// Todo o texto dentro do nó (CDATA e texto comum).
fn conteudo(n: Node) -> String {
    n.descendants().filter(|d| d.is_text()).filter_map(|d| d.text()).collect()
}

fn filho<'a, 'i>(n: Node<'a, 'i>, nomes: &[&str]) -> Option<Node<'a, 'i>> {
    nomes.iter().find_map(|q| n.children().find(|c| c.is_element() && c.tag_name().name() == *q && !conteudo(*c).trim().is_empty()))
}

fn link(n: Node) -> Option<String> {
    // Atom: <link href rel="alternate">. RSS: <link>endereço</link> ou guid que é endereço.
    let atom = |rel: Option<&str>| {
        n.children()
            .filter(|c| c.is_element() && c.tag_name().name() == "link" && c.attribute("rel") == rel)
            .find_map(|c| c.attribute("href").and_then(link_ok))
    };
    let texto = |nome: &str| n.children().filter(|c| c.is_element() && c.tag_name().name() == nome).find_map(|c| link_ok(&conteudo(c)));
    texto("link").or_else(|| atom(Some("alternate"))).or_else(|| atom(None)).or_else(|| texto("guid")).or_else(|| texto("id"))
}

pub fn ler(b: &[u8], tipo: &str) -> Result<Feed, String> {
    let t = decodificar(b, tipo);
    // O XML 1.0 não aceita controles soltos, mas alguns feeds mandam.
    let t: String = t.trim_start_matches('\u{FEFF}').trim_start().chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\r' | '\t')).collect();
    let op = ParsingOptions { allow_dtd: false, nodes_limit: 300_000, ..Default::default() };
    let d = Document::parse_with_options(&t, op).map_err(|e| match e {
        roxmltree::Error::DtdDetected => "Este feed usa um recurso que não é aceito por segurança.".to_string(),
        _ if t.to_lowercase().contains("<html") => "Este endereço é uma página, não um feed.".into(),
        _ => "O feed veio com defeito e não deu para ler.".into(),
    })?;
    let raiz = d.root_element();
    let canal = match raiz.tag_name().name() {
        "rss" | "RDF" => raiz.children().find(|c| c.has_tag_name("channel") || c.tag_name().name() == "channel").unwrap_or(raiz),
        "feed" => raiz,
        _ => return Err("Este endereço não é um feed RSS nem Atom.".into()),
    };
    let titulo = filho(canal, &["title"]).map(|n| texto_puro(&conteudo(n), 80)).unwrap_or_default();
    // No RDF os itens ficam fora do canal.
    let itens = raiz
        .descendants()
        .filter(|n| n.is_element() && matches!(n.tag_name().name(), "item" | "entry"))
        .take(MAX_ITENS)
        .filter_map(|n| {
            let resumo = filho(n, &["description", "summary", "encoded", "content"]).map(|n| texto_puro(&conteudo(n), MAX_RESUMO)).unwrap_or_default();
            let titulo = filho(n, &["title"]).map(|n| texto_puro(&conteudo(n), MAX_TITULO)).unwrap_or_default();
            let titulo = if titulo.is_empty() { texto_puro(&resumo, 90) } else { titulo };
            if titulo.is_empty() {
                return None;
            }
            let data = ["pubDate", "published", "date", "updated"].iter().find_map(|q| filho(n, &[q]).and_then(|n| data(&conteudo(n))));
            Some(Item { resumo: if resumo == titulo { String::new() } else { resumo }, titulo, link: link(n).unwrap_or_default(), data })
        })
        .collect();
    Ok(Feed { titulo, itens })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rss_comum() {
        let x = r#"<?xml version="1.0"?><rss version="2.0" xmlns:content="http://purl.org/rss/1.0/modules/content/"><channel><title>Jornal &amp; Cia</title>
          <item><title><![CDATA[ Chuva  <b>forte</b> ]]></title><link>https://x.com/a?b=1&amp;c=2</link><description>&lt;p&gt;Ol&amp;aacute; &lt;img src="x"&gt;mundo&lt;/p&gt;</description><pubDate>Thu, 24 Dec 2026 09:30:00 -0300</pubDate></item>
          <item><title>Sem link bom</title><link>javascript:alert(1)</link><guid>file:///c:/x</guid></item><item><link>https://x.com</link></item></channel></rss>"#;
        let f = ler(x.as_bytes(), "").unwrap();
        assert_eq!((f.titulo.as_str(), f.itens.len()), ("Jornal & Cia", 2));
        assert_eq!(f.itens[0], Item { titulo: "Chuva forte".into(), resumo: "Olá mundo".into(), link: "https://x.com/a?b=1&c=2".into(), data: Some(1_798_115_400) });
        assert_eq!(f.itens[1].link, "");
    }

    #[test]
    fn atom_e_rdf() {
        let x = r#"<feed xmlns="http://www.w3.org/2005/Atom"><title>A</title><entry><title type="html">T&amp;ccedil;</title><link rel="self" href="https://x.com/self"/><link rel="alternate" href="https://x.com/1"/><updated>2026-12-24T12:30:00Z</updated><summary>r</summary></entry></feed>"#;
        let f = ler(x.as_bytes(), "").unwrap();
        assert_eq!(f.itens[0], Item { titulo: "Tç".into(), resumo: "r".into(), link: "https://x.com/1".into(), data: Some(1_798_115_400) });
        let x = r#"<rdf:RDF xmlns:rdf="r" xmlns="http://purl.org/rss/1.0/" xmlns:dc="d"><channel><title>C</title></channel><item><title>I</title><link>http://x.com/2</link><dc:date>2026-12-24T09:30:00-03:00</dc:date></item></rdf:RDF>"#;
        let f = ler(x.as_bytes(), "").unwrap();
        assert_eq!((f.titulo.as_str(), f.itens.len(), f.itens[0].data), ("C", 1, Some(1_798_115_400)));
    }

    #[test]
    fn codificacoes() {
        let mut b = b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><rss><channel><title>S\xE3o Paulo \x93x\x94</title></channel></rss>".to_vec();
        assert_eq!(ler(&b, "").unwrap().titulo, "São Paulo “x”");
        b.splice(..b.iter().position(|c| *c == b'>').unwrap() + 1, []);
        assert_eq!(ler(&b, "text/xml; charset=iso-8859-1").unwrap().titulo, "São Paulo “x”");
        assert_eq!(ler("\u{FEFF}\n<rss><channel><title>ç\u{1}</title></channel></rss>".as_bytes(), "").unwrap().titulo, "ç");
    }

    #[test]
    fn recusa_o_perigoso() {
        let bomba = r#"<!DOCTYPE x [<!ENTITY a "aaaa"><!ENTITY b "&a;&a;">]><rss><channel><title>&b;</title></channel></rss>"#;
        assert!(ler(bomba.as_bytes(), "").unwrap_err().contains("segurança"));
        let fora = r#"<!DOCTYPE x SYSTEM "file:///c:/windows/win.ini"><rss/>"#;
        assert!(ler(fora.as_bytes(), "").is_err());
        assert!(ler(b"<html><body>oi</body></html>", "").is_err());
        for x in ["", "oi", "<rss>", "<rss><channel><item>"] {
            assert!(ler(x.as_bytes(), "").is_err(), "{x}");
        }
        assert_eq!(ler(b"<rss/>", "").unwrap().itens.len(), 0);
    }

    #[test]
    fn links() {
        assert_eq!(link_ok(" HTTPS://G1.globo.com/a ").as_deref(), Some("HTTPS://G1.globo.com/a"));
        for r in ["", "g1.globo.com", "ftp://x.com", "https://", "https://a@b.com", "https://x.com/a b", "https://x.com/\"&calc", "file:///c:/a.exe", "ms-settings:x", "https://ççç\n.com", "é"] {
            assert_eq!(link_ok(r), None, "{r}");
        }
    }

    #[test]
    fn html_vira_texto() {
        assert_eq!(texto_puro("a<br/>b &amp; c <script>x<y</script>d <!-- <p> --> e 3 < 5 &naoexiste; &#8220;ok&#x201D;", 200), "a b & c d e 3 < 5 &naoexiste; “ok”");
        assert_eq!(texto_puro("abcdef", 3), "abc…");
        assert_eq!(texto_puro("<p", 10), "");
        assert_eq!(texto_puro("&amp;lt;b&amp;gt;oi&amp;lt;/b&amp;gt; \u{202E}x", 50), "oi x");
        assert_eq!(texto_puro("&Atilde;&otilde;&Eacute;", 50), "ÃõÉ");
    }

    #[test]
    fn datas() {
        let certo = Some(1_798_115_400);
        for s in ["Thu, 24 Dec 2026 12:30:00 GMT", "24 Dez 2026 09:30:00 -0300", "qui, 24 dez 2026 09:30:00 -0300", "2026-12-24T09:30:00-0300", "2026-12-24 09:30:00", "24/12/2026 09:30"] {
            assert_eq!(data(s), certo, "{s}");
        }
        assert_eq!(data("ontem"), None);
    }
}
