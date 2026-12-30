//! Fontes: do código no conteúdo da página para a letra (Unicode) e a largura dela.
//! Quando o arquivo não diz qual é a letra, a resposta é "não sei": nada é adivinhado.

use super::doc::{Doc, como_dic};
use super::obj::*;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::OnceLock;

/// Pares máximos num CMap.
const MAX_PARES: usize = 200_000;

// ------------------------------------------------------------ tabelas

fn glifos() -> &'static HashMap<&'static str, String> {
    static T: OnceLock<HashMap<&'static str, String>> = OnceLock::new();
    T.get_or_init(|| {
        include_str!("glifos.txt")
            .lines()
            .filter_map(|l| {
                let (n, v) = l.split_once(' ')?;
                Some((n, v.split(' ').filter_map(|h| u32::from_str_radix(h, 16).ok().and_then(char::from_u32)).collect()))
            })
            .collect()
    })
}
type Nomes = Vec<Option<&'static str>>;
fn codificacao(nome: &str) -> Option<&'static Nomes> {
    static T: OnceLock<HashMap<&'static str, Nomes>> = OnceLock::new();
    T.get_or_init(|| {
        include_str!("codificacoes.txt")
            .lines()
            .filter_map(|l| {
                let (n, v) = l.split_once(' ')?;
                Some((n, v.split(' ').map(|g| (g != "-").then_some(g)).collect()))
            })
            .collect()
    })
    .get(nome)
}
fn larguras(nome: &str) -> Option<&'static HashMap<&'static str, f32>> {
    static T: OnceLock<HashMap<&'static str, HashMap<&'static str, f32>>> = OnceLock::new();
    T.get_or_init(|| {
        include_str!("larguras.txt")
            .lines()
            .filter_map(|l| {
                let (n, v) = l.split_once(' ')?;
                Some((n, v.split(' ').filter_map(|p| p.split_once('=')).filter_map(|(g, w)| Some((g, w.parse().ok()?))).collect()))
            })
            .collect()
    })
    .get(nome)
}

/// A letra de um nome de glifo (lista da Adobe, `uni0041`, `u1F600`, `f_i`, `a.sc`).
pub fn letra_do_glifo(nome: &str) -> Option<String> {
    let nome = nome.split('.').next().filter(|n| !n.is_empty())?;
    let um = |n: &str| -> Option<String> {
        if let Some(s) = glifos().get(n) {
            return Some(s.clone());
        }
        let hex = |s: &str| s.bytes().all(|b| b.is_ascii_digit() || (b'A'..=b'F').contains(&b)).then(|| u32::from_str_radix(s, 16).ok()).flatten();
        if let Some(h) = n.strip_prefix("uni")
            && h.len() >= 4
            && h.len() % 4 == 0
            && h.is_ascii()
        {
            let u: Option<Vec<u16>> = h.as_bytes().chunks(4).map(|c| std::str::from_utf8(c).ok().and_then(hex).map(|v| v as u16)).collect();
            return String::from_utf16(&u?).ok();
        }
        if let Some(h) = n.strip_prefix('u')
            && (4..=6).contains(&h.len())
        {
            return hex(h).and_then(char::from_u32).map(String::from);
        }
        None
    };
    if nome.contains('_') && !glifos().contains_key(nome) {
        return nome.split('_').take(8).map(um).collect::<Option<String>>();
    }
    um(nome)
}

/// Letra que não diz nada a ninguém: controle, área privada, "não sei".
fn serve(c: char) -> bool {
    !matches!(c as u32, 0..=8 | 0xB | 0xE..=0x1F | 0x7F..=0x9F | 0xE000..=0xF8FF | 0xFFF0..=0xFFFF | 0xF0000..)
}

// ------------------------------------------------------------ CMap

#[derive(Debug, Default)]
pub struct Cmap {
    /// (bytes, menor, maior)
    espacos: Vec<(usize, u32, u32)>,
    letras: HashMap<u32, Rc<str>>,
    /// (de, até, destino em UTF-16): o último número anda com o código.
    faixas: Vec<(u32, u32, Vec<u16>)>,
    cids: Vec<(u32, u32, u32)>,
    vertical: bool,
}

fn codigo(s: &[u8]) -> u32 {
    s.iter().take(4).fold(0, |v, b| v << 8 | *b as u32)
}
fn utf16(s: &[u8]) -> Vec<u16> {
    match s {
        [b] => vec![*b as u16],
        _ => s.chunks_exact(2).take(32).map(|c| u16::from_be_bytes([c[0], c[1]])).collect(),
    }
}

impl Cmap {
    pub fn le(b: &[u8]) -> Cmap {
        let mut m = Cmap::default();
        let mut l = Lex::novo(b, 0);
        let mut v: Vec<Obj> = vec![];
        let mut n = 0;
        loop {
            match l.tok() {
                Tok::Fim => break,
                Tok::Palavra(w) => {
                    m.comando(w, &v);
                    v.clear();
                }
                t => {
                    n += 1;
                    if n > 3 * MAX_PARES {
                        break;
                    }
                    if let Some(o) = l.obj_de(t, false, 0) {
                        v.push(o);
                    }
                }
            }
        }
        m.faixas.sort_by_key(|f| f.0);
        m.cids.sort_by_key(|f| f.0);
        m
    }
    fn comando(&mut self, w: &[u8], v: &[Obj]) {
        let s = |o: &Obj| o.texto().cloned();
        match w {
            b"endcodespacerange" => {
                for p in v.chunks_exact(2) {
                    if let (Some(a), Some(b)) = (s(&p[0]), s(&p[1]))
                        && (1..=4).contains(&a.len())
                        && a.len() == b.len()
                        && self.espacos.len() < 256
                    {
                        self.espacos.push((a.len(), codigo(&a), codigo(&b)));
                    }
                }
            }
            b"endbfchar" => {
                for p in v.chunks_exact(2) {
                    let Some(a) = s(&p[0]) else { continue };
                    let t = match &p[1] {
                        Obj::Str(t) => String::from_utf16_lossy(&utf16(t)),
                        Obj::Nome(n) => std::str::from_utf8(n).ok().and_then(letra_do_glifo).unwrap_or_default(),
                        _ => continue,
                    };
                    self.poe(codigo(&a), &t);
                }
            }
            b"endbfrange" => {
                for p in v.chunks_exact(3) {
                    let (Some(a), Some(b)) = (s(&p[0]), s(&p[1])) else { continue };
                    let (a, b) = (codigo(&a), codigo(&b));
                    match &p[2] {
                        Obj::Str(t) if a <= b && self.faixas.len() < MAX_PARES => self.faixas.push((a, b, utf16(t))),
                        Obj::Arr(t) => {
                            for (i, t) in t.iter().enumerate() {
                                if let (Some(k), Some(t)) = (a.checked_add(i as u32).filter(|k| *k <= b), t.texto()) {
                                    self.poe(k, &String::from_utf16_lossy(&utf16(t)));
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            b"endcidchar" => {
                for p in v.chunks_exact(2) {
                    if let (Some(a), Some(c)) = (s(&p[0]), p[1].int()) {
                        let a = codigo(&a);
                        self.cid(a, a, c);
                    }
                }
            }
            b"endcidrange" => {
                for p in v.chunks_exact(3) {
                    if let (Some(a), Some(b), Some(c)) = (s(&p[0]), s(&p[1]), p[2].int()) {
                        self.cid(codigo(&a), codigo(&b), c);
                    }
                }
            }
            b"def" => {
                if let [.., Obj::Nome(n), Obj::Int(1)] = v
                    && n[..] == *b"WMode"
                {
                    self.vertical = true;
                }
            }
            _ => {}
        }
    }
    fn poe(&mut self, k: u32, t: &str) {
        if self.letras.len() < MAX_PARES {
            self.letras.insert(k, t.into());
        }
    }
    fn cid(&mut self, a: u32, b: u32, c: i64) {
        if a <= b
            && self.cids.len() < MAX_PARES
            && let Ok(c) = u32::try_from(c)
        {
            self.cids.push((a, b, c));
        }
    }

    fn unicode(&self, k: u32) -> Option<Rc<str>> {
        if let Some(t) = self.letras.get(&k) {
            return Some(t.clone());
        }
        let i = self.faixas.partition_point(|f| f.0 <= k).checked_sub(1)?;
        let (a, b, t) = self.faixas.get(i)?;
        if k > *b {
            return None;
        }
        let mut t = t.clone();
        let u = t.last_mut()?;
        *u = u.wrapping_add((k - a) as u16);
        Some(String::from_utf16_lossy(&t).into())
    }
    fn cid_de(&self, k: u32) -> Option<u32> {
        let i = self.cids.partition_point(|f| f.0 <= k).checked_sub(1)?;
        let (a, b, c) = self.cids.get(i)?;
        if k > *b { None } else { c.checked_add(k - a) }
    }
    /// Quantos bytes tem o próximo código.
    fn tamanho(&self, b: &[u8]) -> usize {
        for n in 1..=4.min(b.len()) {
            let k = codigo(&b[..n]);
            let cabe = |lo: u32, hi: u32| (0..n).all(|i| (lo >> (8 * i) & 255..=hi >> (8 * i) & 255).contains(&(k >> (8 * i) & 255)));
            if self.espacos.iter().any(|(m, lo, hi)| *m == n && cabe(*lo, *hi)) {
                return n;
            }
        }
        self.espacos.iter().map(|e| e.0).min().unwrap_or(2)
    }
}

// ------------------------------------------------------------ fonte

enum Codigos {
    /// Fonte simples: 1 byte por letra.
    Byte,
    /// Identity: 2 bytes, o código é o CID.
    Dois,
    Mapa(Cmap),
    /// `UniXX-UCS2` e `UniXX-UTF16`: o próprio código é a letra.
    Direto,
}

pub struct Fonte {
    codigos: Codigos,
    para_letra: Option<Cmap>,
    /// Fonte simples: letra de cada código, quando não há ToUnicode.
    simples: Vec<Option<Rc<str>>>,
    larg: HashMap<u32, f32>,
    padrao: f32,
    /// Acima e abaixo da linha de base, em frações do corpo.
    pub cima: f32,
    pub baixo: f32,
    pub vertical: bool,
}

pub struct Glifo {
    pub letra: Option<Rc<str>>,
    /// Avanço, em frações do corpo.
    pub larg: f32,
    pub espaco: bool,
}

impl Fonte {
    pub fn vazia() -> Fonte {
        Fonte { codigos: Codigos::Byte, para_letra: None, simples: vec![None; 256], larg: HashMap::new(), padrao: 0.5, cima: 0.8, baixo: -0.2, vertical: false }
    }

    pub fn le(doc: &Doc, d: &Dic) -> Fonte {
        let mut f = Fonte::vazia();
        if let Obj::Fluxo(s) = doc.pega(d, b"ToUnicode") {
            f.para_letra = doc.dados(&s).map(|b| Cmap::le(&b));
        }
        let sub = doc.pega(d, b"Subtype");
        if sub.nome() == Some(b"Type0") {
            f.le_composta(doc, d);
        } else {
            f.le_simples(doc, d, sub.nome().unwrap_or(b""));
        }
        f
    }

    fn alturas(&mut self, doc: &Doc, desc: &Dic) {
        let n = |k: &[u8]| doc.pega(desc, k).num().unwrap_or(0.) as f32 / 1000.;
        let (a, b) = (n(b"Ascent"), n(b"Descent"));
        if (0.4..1.6).contains(&a) {
            self.cima = a;
        }
        // Alguns escrevem a descida sem o sinal.
        let b = -b.abs();
        if (-0.8..-0.05).contains(&b) {
            self.baixo = b;
        }
    }

    fn le_composta(&mut self, doc: &Doc, d: &Dic) {
        self.padrao = 1.;
        self.codigos = match doc.pega(d, b"Encoding") {
            Obj::Fluxo(s) => {
                let m = doc.dados(&s).map(|b| Cmap::le(&b)).unwrap_or_default();
                self.vertical = m.vertical || doc.pega(&s.dic, b"WMode").int() == Some(1);
                Codigos::Mapa(m)
            }
            Obj::Nome(n) => {
                self.vertical = n.ends_with(b"-V");
                let t = String::from_utf8_lossy(&n);
                if t.starts_with("Uni") && (t.contains("UCS2") || t.contains("UTF16")) {
                    Codigos::Direto
                } else {
                    // Os outros mapas de fábrica (chinês, japonês, coreano) não estão aqui: sem
                    // ToUnicode, as letras deles ficam como desconhecidas.
                    Codigos::Dois
                }
            }
            _ => Codigos::Dois,
        };
        let filhas = doc.pega(d, b"DescendantFonts");
        let Some(c) = filhas.arr().and_then(|a| a.first()).and_then(|o| como_dic(doc.r(o))) else { return };
        if let Some(desc) = doc.pega_dic(&c, b"FontDescriptor") {
            self.alturas(doc, &desc);
        }
        if let Some(w) = doc.pega(&c, b"DW").num() {
            self.padrao = w as f32 / 1000.;
        }
        // W: [c [w1 w2 ...]  c1 c2 w ...]
        let w = doc.pega(&c, b"W");
        let w = w.arr().map(|a| a.as_slice()).unwrap_or(&[]);
        let mut i = 0;
        while let (Some(a), Some(b)) = (w.get(i).and_then(|o| doc.r(o).int()), w.get(i + 1)) {
            let Ok(a) = u32::try_from(a) else { break };
            match doc.r(b) {
                Obj::Arr(v) => {
                    for (k, x) in v.iter().enumerate() {
                        if let (Some(x), true) = (doc.r(x).num(), self.larg.len() < MAX_PARES) {
                            self.larg.insert(a.saturating_add(k as u32), x as f32 / 1000.);
                        }
                    }
                    i += 2;
                }
                b => {
                    let (Some(b), Some(x)) = (b.int(), w.get(i + 2).and_then(|o| doc.r(o).num())) else { break };
                    for k in a..=(b.clamp(0, 65535) as u32) {
                        if self.larg.len() >= MAX_PARES {
                            break;
                        }
                        self.larg.insert(k, x as f32 / 1000.);
                    }
                    i += 3;
                }
            }
        }
    }

    fn le_simples(&mut self, doc: &Doc, d: &Dic, sub: &[u8]) {
        let base = doc.pega(d, b"BaseFont");
        let base = String::from_utf8_lossy(base.nome().unwrap_or(b"")).into_owned();
        // "ABCDEF+Arial" é um subconjunto da Arial.
        let base = base.split_once('+').filter(|(a, _)| a.len() == 6).map_or(base.as_str(), |x| x.1);
        let desc = doc.pega_dic(d, b"FontDescriptor");
        let padrao = das_14(base);
        let mut escala = 1. / 1000.;
        if sub == b"Type3" {
            let m = d.get(&b"FontMatrix"[..]).map(|o| doc.numeros(o)).unwrap_or_default();
            if let Some(a) = m.first().filter(|a| a.abs() > 1e-9 && a.abs() < 10.) {
                escala = *a as f32;
            }
            (self.cima, self.baixo) = (0.75, -0.15);
        } else if let Some(desc) = &desc {
            self.alturas(doc, desc);
        }

        // Nomes dos glifos: a tabela de base e as diferenças.
        let sinais = desc.as_ref().and_then(|x| doc.pega(x, b"Flags").int()).unwrap_or(0);
        let simbolos = sinais & 4 != 0;
        let enc = doc.pega(d, b"Encoding");
        let nome_base = match &enc {
            Obj::Nome(n) => Some(String::from_utf8_lossy(n).into_owned()),
            o => o.dic().and_then(|e| doc.pega(e, b"BaseEncoding").nome().map(|n| String::from_utf8_lossy(n).into_owned())),
        };
        let embutida = desc.as_ref().is_some_and(|x| [&b"FontFile"[..], b"FontFile2", b"FontFile3"].iter().any(|k| x.contains_key(*k)));
        let tabela = nome_base.as_deref().and_then(codificacao).or_else(|| match padrao {
            Some("Symbol") => codificacao("SymbolEncoding"),
            Some("ZapfDingbats") => codificacao("ZapfDingbatsEncoding"),
            _ if sub == b"Type3" => None,
            // Fonte de símbolos embutida: só ela sabe o que é cada código.
            _ if simbolos && embutida => None,
            _ if sub == b"TrueType" => codificacao("WinAnsiEncoding"),
            _ => codificacao("StandardEncoding"),
        });
        let mut nomes: Vec<Option<String>> = (0..256).map(|i| tabela.and_then(|t| t.get(i).copied().flatten()).map(String::from)).collect();
        if nome_base.is_none()
            && let Some(Obj::Fluxo(s)) = desc.as_ref().map(|x| doc.pega(x, b"FontFile"))
            && let Some(b) = doc.dados(&s)
        {
            type1(&b, &mut nomes);
        }
        if let Some(dif) = enc.dic().map(|e| doc.pega(e, b"Differences")) {
            let mut k = 0usize;
            for o in dif.arr().map(|a| a.as_slice()).unwrap_or(&[]) {
                match doc.r(o) {
                    Obj::Nome(n) => {
                        if let Some(x) = nomes.get_mut(k) {
                            *x = Some(String::from_utf8_lossy(&n).into_owned());
                        }
                        k = k.saturating_add(1);
                    }
                    o => k = o.int().and_then(|n| usize::try_from(n).ok()).unwrap_or(k),
                }
            }
        }
        self.simples = nomes.iter().map(|n| n.as_deref().and_then(letra_do_glifo).map(Rc::from)).collect();

        // Larguras.
        let primeira = doc.pega(d, b"FirstChar").int().and_then(|n| u32::try_from(n).ok()).unwrap_or(0);
        if let Some(w) = doc.pega(d, b"Widths").arr() {
            for (i, x) in w.iter().take(256).enumerate() {
                if let Some(x) = doc.r(x).num() {
                    self.larg.insert(primeira.saturating_add(i as u32), x as f32 * escala);
                }
            }
            self.padrao = desc.as_ref().and_then(|x| doc.pega(x, b"MissingWidth").num()).unwrap_or(0.) as f32 * escala;
        } else if base.contains("Courier") {
            self.padrao = 0.6;
        } else if let Some(t) = larguras(padrao.unwrap_or("Helvetica")) {
            for (i, n) in nomes.iter().enumerate() {
                if let Some(w) = n.as_deref().and_then(|n| t.get(n)) {
                    self.larg.insert(i as u32, w / 1000.);
                }
            }
        }
    }

    /// Passa por cada letra do texto mostrado.
    pub fn percorre(&self, b: &[u8], mut f: impl FnMut(Glifo)) {
        let mut r = b;
        while !r.is_empty() {
            let n = match &self.codigos {
                Codigos::Byte => 1,
                Codigos::Dois | Codigos::Direto => 2,
                Codigos::Mapa(m) => m.tamanho(r),
            }
            .clamp(1, r.len());
            let (c, resto) = r.split_at(n);
            r = resto;
            let k = codigo(c);
            let cid = match &self.codigos {
                Codigos::Mapa(m) => m.cid_de(k).unwrap_or(0),
                _ => k,
            };
            let mut letra = self.para_letra.as_ref().and_then(|m| m.unicode(k));
            if letra.is_none() {
                letra = match &self.codigos {
                    Codigos::Byte => self.simples.get(k as usize).cloned().flatten(),
                    Codigos::Direto => char::from_u32(k).map(|c| c.to_string().into()),
                    _ => None,
                };
            }
            f(Glifo {
                letra: letra.filter(|t| !t.is_empty() && t.chars().all(serve)),
                larg: self.larg.get(&cid).copied().filter(|w| w.is_finite()).unwrap_or(self.padrao).clamp(-10., 10.),
                espaco: n == 1 && k == 32,
            });
        }
    }
}

/// O nome da fonte padrão que corresponde a este, se houver.
fn das_14(n: &str) -> Option<&'static str> {
    let m: String = n.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
    let (b, i) = (m.contains("bold"), m.contains("italic") || m.contains("oblique"));
    if m.starts_with("arial") || m.starts_with("helvetica") {
        Some(if b { "Helvetica-Bold" } else { "Helvetica" })
    } else if m.starts_with("times") {
        Some(match (b, i) {
            (true, true) => "Times-BoldItalic",
            (true, _) => "Times-Bold",
            (_, true) => "Times-Italic",
            _ => "Times-Roman",
        })
    } else if m == "symbol" || m.starts_with("symbolmt") {
        Some("Symbol")
    } else if m.starts_with("zapfdingbats") {
        Some("ZapfDingbats")
    } else {
        None
    }
}

/// A codificação de uma fonte Type 1 embutida: linhas `dup 65 /A put` na parte em texto claro.
fn type1(b: &[u8], nomes: &mut [Option<String>]) {
    let claro = b.get(..acha(b, b"eexec", 0).unwrap_or(b.len()).min(200_000)).unwrap_or(&[]);
    let Some(p) = acha(claro, b"/Encoding", 0) else { return };
    let mut l = Lex::novo(claro, p + 9);
    if matches!(l.tok(), Tok::Palavra(b"StandardEncoding")) {
        return;
    }
    let mut antes = [Obj::Nulo, Obj::Nulo];
    loop {
        match l.tok() {
            Tok::Fim | Tok::Palavra(b"def" | b"readonly") => break,
            Tok::Palavra(b"put") => {
                if let [Obj::Int(k), Obj::Nome(n)] = &antes
                    && let Some(x) = usize::try_from(*k).ok().and_then(|k| nomes.get_mut(k))
                {
                    *x = Some(String::from_utf8_lossy(n).into_owned());
                }
            }
            Tok::Valor(o) => {
                antes.swap(0, 1);
                antes[1] = o;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nomes_de_glifo() {
        let l = |n: &str| letra_do_glifo(n);
        assert_eq!(l("A").as_deref(), Some("A"));
        assert_eq!(l("ccedilla").as_deref(), Some("ç"));
        assert_eq!(l("uni00E7").as_deref(), Some("ç"));
        assert_eq!(l("u1F600").as_deref(), Some("😀"));
        assert_eq!(l("f_i").as_deref(), Some("fi"));
        assert_eq!(l("a.sc").as_deref(), Some("a"));
        assert_eq!((l("g123"), l(""), l(".notdef"), l("uniç")), (None, None, None, None));
        assert_eq!(codificacao("WinAnsiEncoding").unwrap().len(), 256);
        assert_eq!(larguras("Helvetica").unwrap()["A"], 667.);
    }

    #[test]
    fn cmap_de_letras() {
        let m = Cmap::le(b"1 begincodespacerange <0000> <FFFF> endcodespacerange 2 beginbfchar <0003> <0020> <0004> <00660069> endbfchar 2 beginbfrange <0010> <0012> <0041> <0020> <0021> [<0061> <D83DDE00>] endbfrange");
        let u = |k| m.unicode(k).map(|s| s.to_string());
        assert_eq!(u(3).as_deref(), Some(" "));
        assert_eq!(u(4).as_deref(), Some("fi"));
        assert_eq!((u(0x12).as_deref(), u(0x13)), (Some("C"), None));
        assert_eq!(u(0x21).as_deref(), Some("😀"));
        assert_eq!(m.tamanho(&[0, 3, 0]), 2);
    }

    #[test]
    fn cmap_de_cids_e_tamanhos_misturados() {
        let m = Cmap::le(b"2 begincodespacerange <00> <7F> <8140> <9FFC> endcodespacerange 1 begincidrange <20> <7E> 1 endcidrange 1 begincidchar <8140> 633 endcidchar /WMode 1 def");
        assert_eq!((m.tamanho(b"A"), m.tamanho(&[0x81, 0x40])), (1, 2));
        assert_eq!((m.cid_de(0x21), m.cid_de(0x8140), m.cid_de(0x7F)), (Some(2), Some(633), None));
        assert!(m.vertical);
        // faixa gigante não vira milhões de itens
        let m = Cmap::le(b"1 beginbfrange <00000000> <FFFFFFFF> <0041> endbfrange");
        assert_eq!(m.unicode(u32::MAX).is_some(), true);
    }

    #[test]
    fn type1_embutida() {
        let mut v = vec![None; 256];
        type1(b"%!PS /Encoding 256 array 0 1 255 {1 index exch /.notdef put} for dup 65 /alpha put dup 300 /x put readonly def eexec", &mut v);
        assert_eq!(v[65].as_deref(), Some("alpha"));
    }
}
