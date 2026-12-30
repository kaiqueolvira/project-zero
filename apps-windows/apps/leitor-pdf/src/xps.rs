//! XPS e OXPS por dentro: páginas, letras com posição, links, sumário e propriedades. Quem
//! desenha é o Windows. XML sem DTD e sem entidade externa, tudo com limite.

use crate::folha::{Alvo, ItemSumario, Link, Ret, Texto, endereco_aceito};
use pacote::zip::Zip;
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

const MAX_XML: usize = 64 << 20;
const MAX_FONTE: usize = 64 << 20;
const MAX_NOS: usize = 1_000_000;
const FUNDO: usize = 128;
const MAX_PAGINAS: usize = 50_000;
const MAX_ITENS: usize = 20_000;

// ------------------------------------------------------------ XML

#[derive(Debug, Default)]
struct No {
    /// Sem o prefixo.
    nome: String,
    atrs: Vec<(String, String)>,
    filhos: Vec<No>,
    texto: String,
}
impl No {
    fn a(&self, n: &str) -> Option<&str> {
        self.atrs.iter().find(|(k, _)| k == n).map(|(_, v)| v.as_str())
    }
    fn f(&self, n: &str) -> Option<&No> {
        self.filhos.iter().find(|f| f.nome == n)
    }
    fn acha<'a>(&'a self, n: &str, v: &mut Vec<&'a No>) {
        for f in &self.filhos {
            if f.nome == n {
                v.push(f);
            }
            f.acha(n, v);
        }
    }
}
fn local(n: &[u8]) -> String {
    let n = n.rsplit(|b| *b == b':').next().unwrap_or(n);
    String::from_utf8_lossy(n).into_owned()
}
fn solta(s: &str) -> String {
    // Só as entidades de fábrica (&amp; &lt; ...) e as numéricas.
    quick_xml::escape::unescape(s).map(|v| v.into_owned()).unwrap_or_else(|_| s.to_string())
}
fn no(e: &BytesStart) -> No {
    let atrs = e.attributes().with_checks(false).flatten().map(|a| (local(a.key.as_ref()), solta(&String::from_utf8_lossy(&a.value)))).collect();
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
fn xml(b: &[u8]) -> Result<No, String> {
    let ruim = || "Uma parte do documento está estragada.".to_string();
    let t = em_texto(b);
    let mut r = Reader::from_str(&t);
    r.config_mut().check_end_names = false;
    let mut pilha = vec![No::default()];
    let mut n = 0;
    loop {
        let e = r.read_event().map_err(|_| ruim())?;
        n += 1;
        if n > 4 * MAX_NOS || pilha.len() > FUNDO {
            return Err("O documento é complicado demais para este app.".into());
        }
        match e {
            Event::Start(e) => pilha.push(no(&e)),
            Event::Empty(e) => pilha.last_mut().ok_or_else(ruim)?.filhos.push(no(&e)),
            Event::End(_) => {
                let f = pilha.pop().ok_or_else(ruim)?;
                pilha.last_mut().ok_or_else(ruim)?.filhos.push(f);
            }
            Event::Text(x) => {
                if let (Ok(s), Some(p)) = (x.decode(), pilha.last_mut()) {
                    p.texto.push_str(&s);
                }
            }
            Event::GeneralRef(x) => {
                if let (Ok(s), Some(p)) = (x.decode(), pilha.last_mut()) {
                    p.texto.push_str(&solta(&format!("&{s};")));
                }
            }
            Event::DocType(_) => return Err("O documento usa um recurso de XML que não é aceito por segurança.".into()),
            Event::Eof => break,
            _ => {}
        }
    }
    // Um arquivo cortado deixa elementos abertos: fecha todos.
    while pilha.len() > 1 {
        let f = pilha.pop().unwrap_or_default();
        if let Some(p) = pilha.last_mut() {
            p.filhos.push(f);
        }
    }
    pilha.pop().ok_or_else(ruim)
}

/// Junta um endereço relativo à parte que o cita.
fn junta(base: &str, alvo: &str) -> String {
    let alvo = alvo.split('#').next().unwrap_or("");
    let mut v: Vec<&str> = if alvo.starts_with('/') { vec![] } else { base.rsplit_once('/').map_or("", |x| x.0).split('/').collect() };
    for p in alvo.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                v.pop();
            }
            p => v.push(p),
        }
    }
    desfaz_pct(&v.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join("/"))
}
fn desfaz_pct(s: &str) -> String {
    let b = s.as_bytes();
    let mut v = vec![];
    let mut i = 0;
    while let Some(&c) = b.get(i) {
        let h = |k: usize| b.get(i + k).and_then(|c| (*c as char).to_digit(16));
        if let (b'%', Some(x), Some(y)) = (c, h(1), h(2)) {
            v.push((x * 16 + y) as u8);
            i += 3;
        } else {
            v.push(c);
            i += 1;
        }
    }
    String::from_utf8_lossy(&v).into_owned()
}

// ------------------------------------------------------------ medidas da fonte

/// O mínimo de uma TrueType/OpenType: largura de cada letra.
struct Medidas {
    b: Vec<u8>,
    unidades: f32,
    n_hmtx: usize,
    hmtx: usize,
    cmap: Option<usize>,
    pub cima: f32,
    pub baixo: f32,
}
impl Medidas {
    fn u16(&self, p: usize) -> Option<u16> {
        le16(&self.b, p)
    }
    fn le(mut b: Vec<u8>, nome: &str) -> Option<Medidas> {
        if nome.to_ascii_lowercase().ends_with(".odttf") {
            embaralha(&mut b, nome)?;
        }
        let ini = if b.starts_with(b"ttcf") { le32(&b, 12)? as usize } else { 0 };
        let n = le16(&b, ini.checked_add(4)?)? as usize;
        let tab = |t: &[u8]| (0..n).find_map(|i| {
            let p = ini + 12 + i * 16;
            (b.get(p..p + 4)? == t).then(|| le32(&b, p + 8)).flatten().map(|o| o as usize)
        });
        let (head, hhea, hmtx, cm) = (tab(b"head")?, tab(b"hhea")?, tab(b"hmtx")?, tab(b"cmap"));
        let unidades = le16(&b, head.checked_add(18)?).filter(|u| *u >= 16)? as f32;
        let (cima, baixo) = (le16(&b, hhea.checked_add(4)?)? as i16 as f32 / unidades, le16(&b, hhea + 6)? as i16 as f32 / unidades);
        let n_hmtx = le16(&b, hhea.checked_add(34)?)? as usize;
        // A tabela de letras: Unicode completo, depois o básico, depois símbolos.
        let cmap = cm.and_then(|c| {
            let k = le16(&b, c.checked_add(2)?)? as usize;
            let mut m: Option<(i32, usize)> = None;
            for i in 0..k.min(64) {
                let p = c + 4 + i * 8;
                let (pl, en, o) = (le16(&b, p)?, le16(&b, p + 2)?, c.checked_add(le32(&b, p + 4)? as usize)?);
                let nota = match (pl, en, le16(&b, o)) {
                    (3, 10, Some(12)) => 4,
                    (3, 1, Some(4)) => 3,
                    (0, _, Some(4 | 12)) => 2,
                    (3, 0, Some(4)) => 1,
                    _ => 0,
                };
                if nota > m.map_or(0, |m| m.0) {
                    m = Some((nota, o));
                }
            }
            m.map(|m| m.1)
        });
        let ok = |v: f32, a: f32, z: f32, d: f32| if (a..z).contains(&v) { v } else { d };
        Some(Medidas { unidades, n_hmtx, hmtx, cmap, cima: ok(cima, 0.4, 1.6, 0.9), baixo: ok(baixo, -0.8, 0., -0.2), b })
    }
    fn avanco(&self, g: usize) -> Option<f32> {
        let i = g.min(self.n_hmtx.checked_sub(1)?);
        Some(self.u16(self.hmtx.checked_add(i * 4)?)? as f32 / self.unidades)
    }
    fn glifo(&self, c: char) -> Option<usize> {
        let (p, c) = (self.cmap?, c as u32);
        if self.u16(p)? == 12 {
            let n = le32(&self.b, p + 12)? as usize;
            let (mut a, mut z) = (0, n.min(100_000));
            while a < z {
                let m = (a + z) / 2;
                let q = p + 16 + m * 12;
                let (ini, fim, g) = (le32(&self.b, q)?, le32(&self.b, q + 4)?, le32(&self.b, q + 8)?);
                if c < ini {
                    z = m;
                } else if c > fim {
                    a = m + 1;
                } else {
                    return usize::try_from(g.checked_add(c - ini)?).ok();
                }
            }
            return None;
        }
        let c = u16::try_from(c).ok()?;
        let sx2 = self.u16(p + 6)? as usize;
        let i = (0..sx2 / 2).find(|i| self.u16(p + 14 + i * 2).is_some_and(|f| f >= c))?;
        let (fim, ini_p, d_p, r_p) = (p + 14, p + 16 + sx2, p + 16 + 2 * sx2, p + 16 + 3 * sx2);
        let _ = fim;
        let (ini, d, r) = (self.u16(ini_p + i * 2)?, self.u16(d_p + i * 2)?, self.u16(r_p + i * 2)?);
        if c < ini {
            return None;
        }
        if r == 0 {
            return Some(c.wrapping_add(d) as usize);
        }
        let g = self.u16(r_p + i * 2 + r as usize + (c - ini) as usize * 2)?;
        (g != 0).then(|| g.wrapping_add(d) as usize)
    }
}
fn le16(b: &[u8], p: usize) -> Option<u16> {
    Some(u16::from_be_bytes(b.get(p..p.checked_add(2)?)?.try_into().ok()?))
}
fn le32(b: &[u8], p: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(p..p.checked_add(4)?)?.try_into().ok()?))
}
/// A fonte do XPS vem com os 32 primeiros bytes misturados com o GUID do próprio nome.
fn embaralha(b: &mut [u8], nome: &str) -> Option<()> {
    let arq = nome.rsplit('/').next()?;
    let hex: Vec<u8> = arq.split('.').next()?.bytes().filter(|c| *c != b'-' && *c != b'{' && *c != b'}').map(|c| (c as char).to_digit(16).map(|d| d as u8)).collect::<Option<_>>()?;
    if hex.len() != 32 {
        return None;
    }
    let k: Vec<u8> = hex.chunks(2).map(|c| c[0] * 16 + c[1]).collect();
    for i in 0..32 {
        *b.get_mut(i)? ^= k[15 - i % 16];
    }
    Some(())
}

// ------------------------------------------------------------ documento

pub struct Xps {
    zip: Zip,
    pags: Vec<PagXps>,
    /// Nome do lugar → página.
    nomes: HashMap<String, usize>,
    docs: Vec<String>,
    fontes: RefCell<HashMap<String, Option<Rc<Medidas>>>>,
}
struct PagXps {
    parte: String,
}

/// Matriz do XPS: [m11 m12 m21 m22 dx dy].
type M = [f64; 6];
const UM: M = [1., 0., 0., 1., 0., 0.];
fn vezes(a: &M, b: &M) -> M {
    [
        a[0] * b[0] + a[1] * b[2],
        a[0] * b[1] + a[1] * b[3],
        a[2] * b[0] + a[3] * b[2],
        a[2] * b[1] + a[3] * b[3],
        a[4] * b[0] + a[5] * b[2] + b[4],
        a[4] * b[1] + a[5] * b[3] + b[5],
    ]
}
fn ponto(m: &M, x: f64, y: f64) -> (f64, f64) {
    (x * m[0] + y * m[2] + m[4], x * m[1] + y * m[3] + m[5])
}
fn matriz(s: &str) -> Option<M> {
    let v: Vec<f64> = s.split([',', ' ']).filter(|p| !p.is_empty()).map(|p| p.parse().ok().filter(|v: &f64| v.is_finite() && v.abs() < 1e9)).collect::<Option<_>>()?;
    v.try_into().ok()
}
fn num(n: &No, a: &str) -> Option<f64> {
    n.a(a)?.trim().parse::<f64>().ok().filter(|v| v.is_finite() && v.abs() < 1e7)
}

impl Xps {
    pub fn abre(b: Vec<u8>) -> Result<Xps, String> {
        let zip = Zip::abrir(b)?;
        let ler = |n: &str| zip.ler(n, MAX_XML).and_then(|b| xml(&b));
        let rels = ler("_rels/.rels")?;
        let seq = alvo_do_tipo(&rels, "/fixedrepresentation").ok_or("Este pacote não é um documento XPS.")?;
        let seq = junta("", &seq);
        let s = ler(&seq)?;
        let (mut pags, mut nomes, mut docs) = (vec![], HashMap::new(), vec![]);
        let mut refs = vec![];
        s.acha("DocumentReference", &mut refs);
        for r in refs.iter().take(1000) {
            let Some(d) = r.a("Source").map(|s| junta(&seq, s)) else { continue };
            let Ok(x) = ler(&d) else { continue };
            let mut c = vec![];
            x.acha("PageContent", &mut c);
            for p in c {
                let Some(parte) = p.a("Source").map(|s| junta(&d, s)) else { continue };
                if pags.len() >= MAX_PAGINAS {
                    break;
                }
                let mut l = vec![];
                p.acha("LinkTarget", &mut l);
                for l in l {
                    if let Some(n) = l.a("Name") {
                        nomes.entry(n.to_string()).or_insert(pags.len());
                    }
                }
                pags.push(PagXps { parte });
            }
            docs.push(d);
        }
        if pags.is_empty() {
            return Err("O documento não tem páginas.".into());
        }
        Ok(Xps { zip, pags, nomes, docs, fontes: Default::default() })
    }
    pub fn paginas(&self) -> usize {
        self.pags.len()
    }

    fn alvo(&self, u: &str) -> Option<Alvo> {
        if let Some((antes, nome)) = u.split_once('#')
            && !antes.contains(':')
        {
            return self.nomes.get(nome).map(|p| Alvo::Pagina(*p, 0.));
        }
        endereco_aceito(u).map(Alvo::Endereco)
    }

    pub fn sumario(&self) -> Vec<ItemSumario> {
        let mut v = vec![];
        for d in &self.docs {
            let (pasta, arq) = d.rsplit_once('/').unwrap_or(("", d));
            let rels = if pasta.is_empty() { format!("_rels/{arq}.rels") } else { format!("{pasta}/_rels/{arq}.rels") };
            let Ok(r) = self.zip.ler(&rels, MAX_XML).and_then(|b| xml(&b)) else { continue };
            let Some(e) = alvo_do_tipo(&r, "/documentstructure") else { continue };
            let Ok(x) = self.zip.ler(&junta(d, &e), MAX_XML).and_then(|b| xml(&b)) else { continue };
            let mut itens = vec![];
            x.acha("OutlineEntry", &mut itens);
            for i in itens.iter().take(MAX_ITENS.saturating_sub(v.len())) {
                let titulo: String = i.a("Description").unwrap_or("").chars().take(300).map(|c| if c.is_control() { ' ' } else { c }).collect();
                let nivel = i.a("OutlineLevel").and_then(|n| n.parse::<usize>().ok()).unwrap_or(1).clamp(1, 32) - 1;
                v.push(ItemSumario { nivel, titulo: if titulo.trim().is_empty() { "(sem título)".into() } else { titulo }, alvo: i.a("OutlineTarget").and_then(|u| self.alvo(u)), aberto: true });
            }
        }
        v
    }

    pub fn propriedades(&self) -> Vec<(&'static str, String)> {
        let mut v = vec![];
        let faz = || -> Option<No> {
            let r = xml(&self.zip.ler("_rels/.rels", MAX_XML).ok()?).ok()?;
            let c = alvo_do_tipo(&r, "/core-properties")?;
            xml(&self.zip.ler(&junta("", &c), MAX_XML).ok()?).ok()
        };
        if let Some(x) = faz() {
            let campos = [("title", "Título"), ("creator", "Autor"), ("subject", "Assunto"), ("keywords", "Palavras-chave"), ("description", "Descrição"), ("created", "Criado em"), ("modified", "Modificado em")];
            for (k, n) in campos {
                let mut l = vec![];
                x.acha(k, &mut l);
                let t: String = l.first().map(|n| n.texto.trim().chars().take(500).map(|c| if c.is_control() { ' ' } else { c }).collect()).unwrap_or_default();
                if !t.is_empty() {
                    v.push((n, t));
                }
            }
        }
        v
    }

    fn fonte(&self, parte: &str) -> Option<Rc<Medidas>> {
        if let Some(f) = self.fontes.borrow().get(parte) {
            return f.clone();
        }
        let f = self.zip.ler(parte, MAX_FONTE).ok().and_then(|b| Medidas::le(b, parte)).map(Rc::new);
        let mut c = self.fontes.borrow_mut();
        if c.len() > 24 {
            c.clear();
        }
        c.insert(parte.to_string(), f.clone());
        f
    }

    pub fn pagina(&self, i: usize) -> Result<(Texto, Vec<Link>), String> {
        let p = self.pags.get(i).ok_or("página inexistente")?;
        let x = xml(&self.zip.ler(&p.parte, MAX_XML)?)?;
        let f = x.f("FixedPage").ok_or("página sem conteúdo")?;
        let (w, h) = (num(f, "Width").filter(|v| *v > 0.1).unwrap_or(816.), num(f, "Height").filter(|v| *v > 0.1).unwrap_or(1056.));
        let mut l = LeitorXps { x: self, parte: &p.parte, w, h, t: Texto::novo((w * 0.75) as f32, (h * 0.75) as f32), links: vec![], fim: None };
        l.anda(f, UM, None);
        Ok((l.t, l.links))
    }
}

fn alvo_do_tipo(rels: &No, fim: &str) -> Option<String> {
    let mut v = vec![];
    rels.acha("Relationship", &mut v);
    v.iter().find(|r| r.a("Type").is_some_and(|t| t.to_ascii_lowercase().ends_with(fim))).and_then(|r| r.a("Target").map(String::from))
}

struct LeitorXps<'a> {
    x: &'a Xps,
    parte: &'a str,
    w: f64,
    h: f64,
    t: Texto,
    links: Vec<Link>,
    /// Fim da última letra: x, y, direção e corpo.
    fim: Option<(f64, f64, (f64, f64), f64)>,
}

impl LeitorXps<'_> {
    fn anda(&mut self, n: &No, m: M, elo: Option<&Alvo>) {
        for f in &n.filhos {
            let desenha = matches!(f.nome.as_str(), "Canvas" | "Glyphs" | "Path");
            if !desenha {
                continue;
            }
            let t = f.a("RenderTransform").and_then(matriz).or_else(|| f.f(&format!("{}.RenderTransform", f.nome))?.f("MatrixTransform")?.a("Matrix").and_then(matriz));
            let m = t.map_or(m, |t| vezes(&t, &m));
            let meu = f.a("FixedPage.NavigateUri").and_then(|u| self.x.alvo(u));
            let elo = meu.as_ref().or(elo);
            match f.nome.as_str() {
                "Canvas" => self.anda(f, m, elo),
                "Glyphs" => {
                    let r = self.glifos(f, &m);
                    self.link(r, elo);
                }
                _ => {
                    if elo.is_some() {
                        let r = f.a("Data").and_then(limites).map(|r| self.caixa(&m, r));
                        self.link(r, elo);
                    }
                }
            }
        }
    }
    fn link(&mut self, r: Option<Ret>, elo: Option<&Alvo>) {
        if let (Some(caixa), Some(a)) = (r, elo)
            && self.links.len() < 5000
        {
            self.links.push(Link { caixa, alvo: a.clone() });
        }
    }
    fn caixa(&self, m: &M, r: [f64; 4]) -> Ret {
        let c = [(r[0], r[1]), (r[2], r[1]), (r[2], r[3]), (r[0], r[3])].map(|(x, y)| ponto(m, x, y));
        let f = |v: f64, t: f64| (v / t) as f32;
        let (x0, x1) = c.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0)));
        let (y0, y1) = c.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        [f(x0, self.w), f(y0, self.h), f(x1, self.w), f(y1, self.h)]
    }

    /// Uma linha de letras. Devolve a caixa dela toda.
    fn glifos(&mut self, n: &No, m: &M) -> Option<Ret> {
        let s = n.a("UnicodeString").unwrap_or("");
        // "{}" no começo protege um texto que começa com chave.
        let s = s.strip_prefix("{}").unwrap_or(s);
        let (mut x, y, corpo) = (num(n, "OriginX")?, num(n, "OriginY")?, num(n, "FontRenderingEmSize")?);
        let fonte = n.a("FontUri").map(|u| junta(self.parte, u)).and_then(|p| self.x.fonte(&p));
        let (cima, baixo) = fonte.as_ref().map_or((0.9, 0.2), |f| (f.cima as f64, -f.baixo as f64));
        let esquerda = n.a("BidiLevel").and_then(|b| b.trim().parse::<u32>().ok()).is_some_and(|b| b % 2 == 1);
        let letras: Vec<char> = s.chars().take(200_000).collect();
        let indices = n.a("Indices").unwrap_or("");
        if letras.is_empty() {
            // Só glifos, sem dizer as letras.
            self.t.sem_mapa += indices.split(';').filter(|i| !i.is_empty()).count();
            return None;
        }
        // "(2:1)gid,avanço,u,v;" — grupos de letras por glifo; o avanço vem em centésimos do corpo.
        let mut it = indices.split(';');
        let mut i = 0;
        let mut tudo: Option<Ret> = None;
        while i < letras.len() {
            let e = it.next().unwrap_or("").trim();
            let (grupo, resto) = match e.strip_prefix('(').and_then(|r| r.split_once(')')) {
                Some((g, r)) => {
                    let mut p = g.split(':').map(|n| n.trim().parse::<usize>().unwrap_or(1).clamp(1, 64));
                    ((p.next().unwrap_or(1), p.next().unwrap_or(1)), r)
                }
                None => ((1, 1), e),
            };
            let largura = |e: &str, c: Option<char>| -> f64 {
                let mut p = e.split(',');
                let gid = p.next().and_then(|g| g.trim().parse::<usize>().ok());
                if let Some(a) = p.next().and_then(|a| a.trim().parse::<f64>().ok()).filter(|a| a.is_finite() && a.abs() < 1e6) {
                    return a / 100.;
                }
                let f = fonte.as_ref();
                gid.or_else(|| f?.glifo(c?)).and_then(|g| f?.avanco(g)).map_or(0.5, |v| v as f64)
            };
            let c0 = letras.get(i).copied();
            let mut w = largura(resto, c0);
            for _ in 1..grupo.1 {
                w += largura(it.next().unwrap_or("").trim(), None);
            }
            w *= corpo;
            let k = grupo.0.min(letras.len() - i);
            let (a, z) = if esquerda { (x - w, x) } else { (x, x + w) };
            let r = [a, y - cima * corpo, z, y + baixo * corpo];
            self.separa(m, x, y, if esquerda { -w } else { w }, corpo, c0);
            for (j, c) in letras.iter().skip(i).take(k).enumerate() {
                let p = (z - a) / k as f64;
                let q = [a + p * j as f64, r[1], a + p * (j + 1) as f64, r[3]];
                let q = self.caixa(m, q);
                let fora = q[2] < 0. || q[0] > 1. || q[3] < 0. || q[1] > 1.;
                if !fora && self.t.letras.len() < 1_000_000 {
                    self.t.poe(if *c == '\u{A0}' { ' ' } else { *c }, q);
                    tudo = Some(tudo.map_or(q, |u| [u[0].min(q[0]), u[1].min(q[1]), u[2].max(q[2]), u[3].max(q[3])]));
                }
            }
            x += if esquerda { -w } else { w };
            i += k;
        }
        tudo
    }

    /// Espaço ou linha nova entre uma letra e a anterior.
    fn separa(&mut self, m: &M, x: f64, y: f64, w: f64, corpo: f64, c: Option<char>) {
        let ((px, py), (fx, fy)) = (ponto(m, x, y), ponto(m, x + w, y));
        let tam = corpo * m[2].hypot(m[3]);
        let d = (fx - px).hypot(fy - py);
        let dir = if d > 1e-6 { ((fx - px) / d, (fy - py) / d) } else { (1., 0.) };
        if let Some((ax, ay, ad, at)) = self.fim {
            let (dx, dy) = (px - ax, py - ay);
            let (longo, lado) = (dx * ad.0 + dy * ad.1, (dx * ad.1 - dy * ad.0).abs());
            if ad.0 * dir.0 + ad.1 * dir.1 < 0.9 || lado > 0.6 * tam.max(at) || longo < -0.8 * tam.max(at) {
                self.t.quebra('\n');
            } else if longo > 0.17 * tam.min(at) && !c.is_some_and(char::is_whitespace) {
                self.t.quebra(' ');
            }
        }
        self.fim = Some((fx, fy, dir, tam));
    }
}

/// Limites aproximados de um desenho: os pares de números da geometria abreviada.
fn limites(d: &str) -> Option<[f64; 4]> {
    let mut v = vec![];
    for p in d.split(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E'))).filter(|p| !p.is_empty()).take(4000) {
        if let Ok(x) = p.parse::<f64>() {
            v.push(x);
        }
    }
    // Um "F1" na frente é a regra de preenchimento, não uma coordenada.
    if d.trim_start().starts_with('F') && !v.is_empty() {
        v.remove(0);
    }
    if v.len() < 4 || d.contains(['A', 'a', 'H', 'h', 'V', 'v']) || d.chars().any(|c| matches!(c, 'l' | 'm' | 'c' | 'q' | 's')) {
        return None;
    }
    let mut r = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for p in v.chunks_exact(2) {
        r = [r[0].min(p[0]), r[1].min(p[1]), r[2].max(p[0]), r[3].max(p[1])];
    }
    r.iter().all(|v| v.abs() < 1e7).then_some(r)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use pacote::zip::Escritor;

    /// Um XPS de duas páginas, com sumário, links, propriedades e uma fonte do Windows.
    pub fn exemplo(fonte: Option<&[u8]>) -> Vec<u8> {
        let pag = |corpo: &str| format!(r##"<FixedPage Width="816" Height="1056" xmlns="http://schemas.microsoft.com/xps/2005/06" xml:lang="pt-BR">{corpo}</FixedPage>"##);
        let g = |x: f32, y: f32, t: &str, mais: &str| {
            format!(r##"<Glyphs Fill="#FF000000" FontUri="/Resources/00112233-4455-6677-8899-AABBCCDDEEFF.odttf" FontRenderingEmSize="32" OriginX="{x}" OriginY="{y}" UnicodeString="{t}" {mais}/>"##)
        };
        let p1 = pag(&(g(96., 120., "Olá, coração do XPS", "")
            + &g(96., 200., "pular para a página dois", r##"FixedPage.NavigateUri="../FixedDocument.fdoc#dois""##)
            + &g(96., 260., "site", r##"FixedPage.NavigateUri="https://exemplo.org/""##)
            + r##"<Path Data="F1 M 96,300 L 296,300 296,340 96,340 Z" Fill="#FF3366CC" FixedPage.NavigateUri="file:///C:/x"/>"##
            + &format!(r##"<Canvas RenderTransform="1,0,0,1,0,400">{}</Canvas>"##, g(96., 100., "AV", r##"Indices=",100;,50""##))));
        let p2 = pag(&g(96., 120., "Segunda página: coracao", ""));
        let mut e = Escritor::novo();
        let ns = r##"xmlns="http://schemas.openxmlformats.org/package/2006/relationships""##;
        let t = "http://schemas.microsoft.com/xps/2005/06";
        let mut por = |n: &str, d: &str| e.por(n, d.as_bytes(), true).unwrap();
        por("[Content_Types].xml", r##"<?xml version="1.0" encoding="utf-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="fdseq" ContentType="application/vnd.ms-package.xps-fixeddocumentsequence+xml"/><Default Extension="fdoc" ContentType="application/vnd.ms-package.xps-fixeddocument+xml"/><Default Extension="fpage" ContentType="application/vnd.ms-package.xps-fixedpage+xml"/><Default Extension="struct" ContentType="application/vnd.ms-package.xps-documentstructure+xml"/><Default Extension="odttf" ContentType="application/vnd.ms-package.obfuscated-opentype"/><Default Extension="xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/></Types>"##);
        por("_rels/.rels", &format!(r##"<Relationships {ns}><Relationship Id="R1" Type="{t}/fixedrepresentation" Target="/FixedDocumentSequence.fdseq"/><Relationship Id="R2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="/docProps/core.xml"/></Relationships>"##));
        por("docProps/core.xml", r##"<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>Exemplo &amp; teste</dc:title><dc:creator>Ninguém</dc:creator></cp:coreProperties>"##);
        por("FixedDocumentSequence.fdseq", &format!(r##"<FixedDocumentSequence xmlns="{t}"><DocumentReference Source="/Documents/1/FixedDocument.fdoc"/></FixedDocumentSequence>"##));
        por("Documents/1/FixedDocument.fdoc", &format!(r##"<FixedDocument xmlns="{t}"><PageContent Source="Pages/1.fpage"/><PageContent Source="Pages/2.fpage"><PageContent.LinkTargets><LinkTarget Name="dois"/></PageContent.LinkTargets></PageContent></FixedDocument>"##));
        por("Documents/1/_rels/FixedDocument.fdoc.rels", &format!(r##"<Relationships {ns}><Relationship Id="R1" Type="{t}/documentstructure" Target="Structure/a.struct"/></Relationships>"##));
        por("Documents/1/Structure/a.struct", r##"<DocumentStructure xmlns="http://schemas.microsoft.com/xps/2005/06/documentstructure"><DocumentStructure.Outline><DocumentOutline xml:lang="pt-BR"><OutlineEntry OutlineLevel="1" Description="Começo" OutlineTarget="../FixedDocument.fdoc#nada"/><OutlineEntry OutlineLevel="2" Description="Parte dois" OutlineTarget="../FixedDocument.fdoc#dois"/></DocumentOutline></DocumentStructure.Outline></DocumentStructure>"##);
        let rf = format!(r##"<Relationships {ns}><Relationship Id="R1" Type="{t}/required-resource" Target="/Resources/00112233-4455-6677-8899-AABBCCDDEEFF.odttf"/></Relationships>"##);
        por("Documents/1/Pages/1.fpage", &p1);
        por("Documents/1/Pages/_rels/1.fpage.rels", &rf);
        por("Documents/1/Pages/2.fpage", &p2);
        por("Documents/1/Pages/_rels/2.fpage.rels", &rf);
        if let Some(f) = fonte {
            let mut f = f.to_vec();
            embaralha(&mut f, "00112233-4455-6677-8899-AABBCCDDEEFF.odttf").unwrap();
            e.por("Resources/00112233-4455-6677-8899-AABBCCDDEEFF.odttf", &f, true).unwrap();
        }
        e.fim()
    }

    #[test]
    fn le_o_exemplo() {
        let f = std::fs::read(r"C:\Windows\Fonts\arial.ttf").ok();
        let x = Xps::abre(exemplo(f.as_deref())).unwrap();
        assert_eq!(x.paginas(), 2);
        let (t, l) = x.pagina(0).unwrap();
        assert_eq!(t.trecho(0, 1000), "Olá, coração do XPS\npular para a página dois\nsite\nAV");
        // Canvas com o atributo: vale o deslocamento de 400.
        let v = t.letras.len() - 1;
        assert!((t.caixas[v][0] - (96. + 32.) / 816.).abs() < 1e-4 && t.caixas[v][3] > 500. / 1056.);
        // O link para um arquivo do computador não existe; os outros dois sim.
        assert_eq!(l.iter().map(|l| l.alvo.clone()).collect::<Vec<_>>(), [Alvo::Pagina(1, 0.), Alvo::Endereco("https://exemplo.org/".into())]);
        if f.is_some() {
            // Larguras de verdade da Arial: "O" tem 0,778 do corpo.
            assert!((t.caixas[0][2] - (96. + 32. * 0.778) / 816.).abs() < 1e-3);
        }
        let s = x.sumario();
        assert_eq!((s[1].titulo.as_str(), s[1].nivel, s[1].alvo.clone()), ("Parte dois", 1, Some(Alvo::Pagina(1, 0.))));
        assert_eq!(s[0].alvo, None);
        assert_eq!(x.propriedades()[0], ("Título", "Exemplo & teste".to_string()));
        assert!(x.pagina(9).is_err());
    }

    #[test]
    fn xml_perigoso() {
        assert!(xml(br#"<!DOCTYPE a [<!ENTITY x SYSTEM "file:///c:/x">]><a>&x;</a>"#).is_err());
        assert!(xml("<a>".repeat(5000).as_bytes()).is_err());
        assert_eq!(xml(b"<a><b x='1'>oi &lt;</b>").unwrap().f("a").unwrap().f("b").unwrap().texto, "oi <");
        assert_eq!(junta("Documents/1/a.fdoc", "../../../../x/%41.fpage#z"), "x/A.fpage");
        assert_eq!(junta("a/b", "/c/d"), "c/d");
    }

    #[test]
    fn estragado_nao_derruba() {
        let b = exemplo(None);
        let mut s = 7u32;
        for n in 0..400 {
            let mut c = b.clone();
            for _ in 0..4 {
                s = s.wrapping_mul(1664525).wrapping_add(1013904223);
                let k = s as usize % c.len();
                c[k] ^= (s >> 13) as u8;
            }
            if n % 3 == 0 {
                c.truncate(s as usize % b.len());
            }
            if let Ok(x) = Xps::abre(c) {
                let _ = (x.pagina(0), x.pagina(1), x.sumario(), x.propriedades());
            }
        }
        // Fonte lixo
        for n in 0..200usize {
            let f: Vec<u8> = (0..n * 3).map(|i| (i * 37 + n) as u8).collect();
            if let Some(m) = Medidas::le(f, "a.ttf") {
                let _ = (m.glifo('a'), m.avanco(5));
            }
        }
    }
}
