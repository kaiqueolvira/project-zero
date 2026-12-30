//! ODT (LibreOffice): o básico. O que passa daqui vira aviso.

use crate::modelo::*;
use crate::xml::{self, No, cor, esc, hex};
use pacote::zip::{Escritor, Zip};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::rc::Rc;

const MAX_XML: usize = 200 << 20;
const MAX_FIGURA: usize = 100 << 20;
const TIPO: &str = "application/vnd.oasis.opendocument.text";

// ------------------------------------------------------------ ler

/// "2.5cm", "1in", "12pt"... em twips.
fn med(s: &str) -> Option<i32> {
    let s = s.trim();
    let i = s.find(|c: char| c.is_ascii_alphabetic() || c == '%')?;
    let v: f64 = s[..i].parse().ok()?;
    let k = match &s[i..] {
        "cm" => 1440. / 2.54,
        "mm" => 1440. / 25.4,
        "in" => 1440.,
        "pt" => 20.,
        "pc" => 240.,
        "px" => 15.,
        _ => return None,
    };
    (v * k).is_finite().then(|| (v * k).round().clamp(-60_000., 60_000.) as i32)
}

struct Leitor<'a> {
    z: &'a Zip,
    /// (família, nome) → estilo.
    estilos: HashMap<(String, String), &'a No>,
    padroes: HashMap<String, &'a No>,
    fontes: HashMap<String, Rc<str>>,
    listas: HashMap<String, &'a No>,
    figuras: HashMap<String, Option<(Rc<[u8]>, bool)>>,
    perdas: Perdas,
}

#[derive(Clone)]
struct DaLista {
    nome: String,
    nivel: usize,
    numero: u32,
    /// Só o primeiro parágrafo de cada item ganha a marca.
    primeiro: bool,
}

pub fn ler(b: Vec<u8>) -> Result<(Doc, Perdas), String> {
    let z = Zip::abrir(b)?;
    if !z.tem("content.xml") || z.ler("mimetype", 1000).is_ok_and(|m| !m.starts_with(TIPO.as_bytes())) {
        return Err("O arquivo não é um documento de texto ODT.".into());
    }
    if z.ler("META-INF/manifest.xml", MAX_XML).is_ok_and(|m| m.windows(15).any(|j| j == b"encryption-data")) {
        return Err("O documento tem senha. Tire a senha no LibreOffice e abra de novo.".into());
    }
    let raiz = xml::ler(&z.ler("content.xml", MAX_XML)?)?;
    let comuns = z.ler("styles.xml", MAX_XML).and_then(|b| xml::ler(&b)).unwrap_or_default();
    let mut l = Leitor {
        z: &z,
        estilos: HashMap::new(),
        padroes: HashMap::new(),
        fontes: HashMap::new(),
        listas: HashMap::new(),
        figuras: HashMap::new(),
        perdas: Perdas::new(),
    };
    for r in [&comuns, &raiz] {
        for f in r.f("font-face-decls").into_iter().flat_map(|f| f.fs("font-face")) {
            if let (Some(n), Some(v)) = (f.a("name"), f.a("font-family")) {
                l.fontes.insert(n.into(), v.trim_matches(['\'', '"']).into());
            }
        }
        for g in ["styles", "automatic-styles"] {
            for e in r.f(g).into_iter().flat_map(|g| &g.filhos) {
                let fam = e.a("family").unwrap_or("").to_string();
                match (e.nome.as_str(), e.a("name")) {
                    ("default-style", _) => {
                        l.padroes.insert(fam, e);
                    }
                    ("style", Some(n)) => {
                        l.estilos.insert((fam, n.into()), e);
                    }
                    ("list-style", Some(n)) => {
                        l.listas.insert(n.into(), e);
                    }
                    _ => {}
                }
            }
        }
    }
    let mestre = comuns.f("master-styles").and_then(|m| m.f("master-page"));
    if mestre.is_some_and(|m| m.filhos.iter().any(|f| f.nome.starts_with("header") || f.nome.starts_with("footer"))) {
        l.perdas.insert("cabeçalho e rodapé");
    }
    let leiaute = mestre.and_then(|m| m.a("page-layout-name"));
    let props = comuns
        .f("automatic-styles")
        .into_iter()
        .flat_map(|a| a.fs("page-layout"))
        .find(|p| p.a("name") == leiaute)
        .and_then(|p| p.f("page-layout-properties"));
    let mut papel = Papel { esq: 1134, dir: 1134, cima: 1134, baixo: 1134, ..Default::default() };
    if let Some(p) = props {
        let m = |n: &str| p.a(n).or_else(|| if n.starts_with("margin") { p.a("margin") } else { None }).and_then(med);
        for (n, v) in [
            ("page-width", &mut papel.w),
            ("page-height", &mut papel.h),
            ("margin-left", &mut papel.esq),
            ("margin-right", &mut papel.dir),
            ("margin-top", &mut papel.cima),
            ("margin-bottom", &mut papel.baixo),
        ] {
            *v = m(n).unwrap_or(*v);
        }
        if p.f("columns").and_then(|c| c.a("column-count")).is_some_and(|c| c != "1") {
            l.perdas.insert("colunas");
        }
    }
    let corpo = raiz.em(&["body", "text"]).ok_or("O documento não tem texto.")?;
    let mut blocos = vec![];
    l.blocos(corpo, None, &mut blocos, 0);
    if blocos.is_empty() {
        blocos.push(Bloco::Par(Paragrafo::default()));
    }
    Ok((Doc { papel: papel.conferido(), blocos }, l.perdas))
}

impl<'a> Leitor<'a> {
    /// Do mais geral ao pedido, com o padrão da família antes de todos.
    fn cadeia(&self, fam: &str, nome: Option<&str>) -> Vec<&'a No> {
        let mut v = vec![];
        let mut n = nome;
        while let Some(e) = n.and_then(|n| self.estilos.get(&(fam.to_string(), n.to_string()))) {
            v.push(*e);
            if v.len() >= 20 {
                break;
            }
            n = e.a("parent-style-name");
        }
        v.extend(self.padroes.get(fam));
        v.reverse();
        v
    }

    fn letra(&mut self, e: &No, l: &mut Letra) {
        let Some(t) = e.f("text-properties") else { return };
        for (n, v) in &t.atrs {
            match n.as_str() {
                "font-name" => {
                    if let Some(f) = self.fontes.get(v) {
                        l.fonte = f.clone();
                    }
                }
                "font-family" => l.fonte = v.trim_matches(['\'', '"']).into(),
                "font-size" => {
                    if let Some(m) = med(v) {
                        l.tam = (m / 10).clamp(2, 3276) as u32;
                    } else if let Some(p) = v.strip_suffix('%').and_then(|p| p.parse::<f32>().ok()) {
                        l.tam = (l.tam as f32 * p / 100.).clamp(2., 3276.) as u32;
                    }
                }
                "font-weight" => l.negrito = v == "bold" || v.parse::<u32>().is_ok_and(|p| p >= 600),
                "font-style" => l.italico = v != "normal",
                "text-underline-style" => l.sublinhado = v != "none",
                "text-line-through-style" | "text-line-through-type" => l.riscado = v != "none",
                "color" => l.cor = cor(v),
                "background-color" => l.realce = cor(v),
                "text-position" => {
                    let p = v.split_whitespace().next().unwrap_or("0");
                    l.pos = match p {
                        "super" => 1,
                        "sub" => -1,
                        p => p.trim_end_matches('%').parse::<f32>().map_or(0, |p| p.partial_cmp(&0.).map_or(0, |o| o as i8)),
                    }
                }
                "text-transform" | "font-variant" if v != "none" && v != "normal" => {
                    self.perdas.insert("maiúsculas automáticas");
                }
                "display" if v == "none" => {
                    self.perdas.insert("texto oculto (aqui ele aparece)");
                }
                _ => {}
            }
        }
    }

    fn par(&mut self, e: &No, q: &mut Paragrafo) {
        let Some(p) = e.f("paragraph-properties") else { return };
        for (n, v) in &p.atrs {
            let m = med(v);
            match (n.as_str(), m) {
                ("text-align", _) => {
                    q.alinha = match v.as_str() {
                        "center" => Alinha::Centro,
                        "end" | "right" => Alinha::Direita,
                        "justify" => Alinha::Justo,
                        _ => Alinha::Esquerda,
                    }
                }
                ("margin-left", Some(m)) => q.esq = m,
                ("margin-right", Some(m)) => q.dir = m,
                ("text-indent", Some(m)) => q.primeira = m,
                ("margin-top", Some(m)) => q.antes = m.max(0),
                ("margin-bottom", Some(m)) => q.depois = m.max(0),
                ("line-height", Some(m)) if m > 0 => q.linha = Linha::Exata(m),
                ("line-height", None) => {
                    if let Some(p) = v.strip_suffix('%').and_then(|p| p.parse::<f32>().ok()).filter(|p| (10. ..=1000.).contains(p)) {
                        q.linha = Linha::Vezes((p * 2.4).round() as i32);
                    }
                }
                ("line-height-at-least", Some(m)) if m > 0 => q.linha = Linha::Minima(m),
                ("break-before", _) => q.nova_pagina = v == "page",
                ("border" | "border-top" | "border-bottom" | "border-left" | "border-right", _) if v != "none" => {
                    self.perdas.insert("bordas de parágrafo");
                }
                _ => {}
            }
        }
        if let Some(t) = p.f("tab-stops") {
            q.tabs = t
                .fs("tab-stop")
                .take(64)
                .filter_map(|t| {
                    let k = match t.a("type") {
                        Some("center") => 1,
                        Some("right") => 2,
                        Some("char") => 3,
                        _ => 0,
                    };
                    Some((med(t.a("position")?)?, k))
                })
                .collect();
        }
    }

    fn blocos(&mut self, n: &'a No, lista: Option<DaLista>, v: &mut Vec<Bloco>, fundo: usize) {
        let mut lista = lista;
        for x in &n.filhos {
            match x.nome.as_str() {
                "p" | "h" => {
                    if x.nome == "h" {
                        self.perdas.insert("estilos com nome (a aparência continua igual)");
                    }
                    let mut p = self.paragrafo(x, lista.as_ref(), fundo);
                    p.enxuga();
                    v.push(Bloco::Par(p));
                    if let Some(l) = &mut lista {
                        l.primeiro = false;
                    }
                }
                "list" => self.lista(x, lista.as_ref(), v, fundo + 1),
                "table" => {
                    let t = self.tabela(x, fundo + 1);
                    if !t.is_empty() {
                        v.push(Bloco::Tabela(t));
                    }
                }
                "section" => {
                    self.perdas.insert("seções");
                    self.blocos(x, lista.clone(), v, fundo + 1);
                }
                "table-of-content" | "alphabetical-index" | "user-index" | "bibliography" | "illustration-index" | "table-index" | "object-index" => {
                    self.perdas.insert("índice e sumário");
                    if let Some(c) = x.f("index-body") {
                        self.blocos(c, None, v, fundo + 1);
                    }
                }
                "index-title" => self.blocos(x, None, v, fundo + 1),
                "tracked-changes" => {
                    self.perdas.insert("alterações controladas");
                }
                "forms" if !x.filhos.is_empty() => {
                    self.perdas.insert("campos de formulário");
                }
                "frame" | "custom-shape" | "g" | "line" | "rect" => {
                    self.perdas.insert("desenhos e caixas de texto");
                }
                _ => {}
            }
        }
    }

    fn lista(&mut self, x: &'a No, fora: Option<&DaLista>, v: &mut Vec<Bloco>, fundo: usize) {
        let nome = x.a("style-name").map(String::from).or_else(|| fora.map(|f| f.nome.clone())).unwrap_or_default();
        let nivel = fora.map_or(0, |f| f.nivel + 1).min(9);
        let inicio = self.nivel(&nome, nivel).and_then(|n| n.a("start-value")).and_then(|s| s.parse().ok()).unwrap_or(1u32);
        let mut numero = inicio.clamp(1, 30_000);
        for i in x.filhos.iter().filter(|i| matches!(i.nome.as_str(), "list-item" | "list-header")) {
            if let Some(n) = i.a("start-value").and_then(|s| s.parse::<u32>().ok()) {
                numero = n.clamp(1, 30_000);
            }
            let d = DaLista { nome: nome.clone(), nivel, numero, primeiro: i.nome == "list-item" };
            self.blocos(i, Some(d), v, fundo);
            numero += (i.nome == "list-item") as u32;
        }
    }

    fn nivel(&self, nome: &str, nivel: usize) -> Option<&'a No> {
        let n = (nivel + 1).to_string();
        self.listas.get(nome)?.filhos.iter().find(|l| l.a("level") == Some(&n))
    }

    fn tabela(&mut self, t: &'a No, fundo: usize) -> Vec<Vec<Celula>> {
        let mut largs = vec![];
        for c in t.filhos.iter().flat_map(|f| if f.nome == "table-column" { std::slice::from_ref(f) } else { &f.filhos[..] }).filter(|c| c.nome == "table-column") {
            let w = self
                .cadeia("table-column", c.a("style-name"))
                .iter()
                .rev()
                .find_map(|e| e.f("table-column-properties")?.a("column-width").and_then(med))
                .unwrap_or(2000);
            let n = c.a("number-columns-repeated").and_then(|n| n.parse::<usize>().ok()).unwrap_or(1).min(100);
            largs.extend(std::iter::repeat_n(w, n));
        }
        let mut v = vec![];
        let linhas = t.filhos.iter().flat_map(|f| if f.nome == "table-row" { std::slice::from_ref(f) } else { &f.filhos[..] }).filter(|l| l.nome == "table-row");
        for r in linhas.take(20_000) {
            let mut l = vec![];
            for c in r.filhos.iter().take(100) {
                if c.nome == "covered-table-cell" || c.a("number-columns-spanned").is_some_and(|n| n != "1") || c.a("number-rows-spanned").is_some_and(|n| n != "1") {
                    self.perdas.insert("células mescladas");
                }
                if c.nome != "table-cell" {
                    continue;
                }
                let mut b = vec![];
                self.blocos(c, None, &mut b, fundo);
                let mut pars = vec![];
                for b in b {
                    match b {
                        Bloco::Par(p) => pars.push(p),
                        Bloco::Tabela(t) => {
                            self.perdas.insert("tabelas dentro de tabelas (o texto fica)");
                            pars.extend(t.into_iter().flatten().flat_map(|c| c.pars));
                        }
                    }
                }
                l.push(Celula { larg: largs.get(l.len()).copied().unwrap_or(2000), pars });
            }
            if !l.is_empty() {
                v.push(l);
            }
        }
        v
    }

    fn paragrafo(&mut self, x: &'a No, lista: Option<&DaLista>, fundo: usize) -> Paragrafo {
        let mut q = Paragrafo::default();
        let mut l = Letra { fonte: "Times New Roman".into(), tam: 24, ..Default::default() };
        for e in self.cadeia("paragraph", x.a("style-name")) {
            self.par(e, &mut q);
            self.letra(e, &mut l);
        }
        if let Some(d) = lista {
            let n = self.nivel(&d.nome, d.nivel);
            if let Some(a) = n.and_then(|n| n.f("list-level-properties")).and_then(|p| p.f("list-level-label-alignment")) {
                q.esq = a.a("margin-left").and_then(med).unwrap_or(q.esq);
                q.primeira = a.a("text-indent").and_then(med).unwrap_or(q.primeira);
            } else {
                (q.esq, q.primeira) = (360 * (d.nivel as i32 + 2), -360);
            }
            if d.primeiro {
                let marca = match n.map(|n| (n.nome.as_str(), n.a("num-format"))) {
                    Some(("list-level-style-number", f)) => match f {
                        Some("a") => Marca::Letra,
                        Some("A") => Marca::LetraGrande,
                        Some("i") => Marca::Romano,
                        Some("I") => Marca::RomanoGrande,
                        _ => Marca::Numero,
                    },
                    _ => Marca::Bolinha,
                };
                q.lista = Some(Lista { marca, numero: d.numero });
            } else {
                q.primeira = 0;
            }
        }
        let mut espaco = true;
        self.pedacos(x, &l, &mut q, &mut espaco, fundo);
        q
    }

    /// No ODT, espaços seguidos contam como um só; os de verdade vêm em `<text:s/>`.
    fn pedacos(&mut self, x: &'a No, l: &Letra, q: &mut Paragrafo, espaco: &mut bool, fundo: usize) {
        let poe = |q: &mut Paragrafo, s: &str| q.itens.push(Item::Texto(l.clone(), s.into()));
        for n in &x.filhos {
            match n.nome.as_str() {
                "" => {
                    let mut s = String::new();
                    for c in n.texto.chars() {
                        let e = matches!(c, ' ' | '\t' | '\n' | '\r');
                        if !(e && *espaco) {
                            s.push(if e { ' ' } else { c });
                        }
                        *espaco = e;
                    }
                    poe(q, &s);
                }
                "s" => {
                    let c = n.a("c").and_then(|c| c.parse::<usize>().ok()).unwrap_or(1).min(1000);
                    poe(q, &" ".repeat(c));
                    *espaco = false;
                }
                "tab" => {
                    poe(q, "\t");
                    *espaco = false;
                }
                "line-break" => {
                    q.itens.push(Item::Quebra);
                    *espaco = true;
                }
                "span" | "a" => {
                    let mut m = l.clone();
                    for e in self.cadeia("text", n.a("style-name")) {
                        self.letra(e, &mut m);
                    }
                    if n.nome == "a" {
                        m.link = n.a("href").map(Into::into).or(m.link);
                    }
                    self.pedacos(n, &m, q, espaco, fundo + 1);
                }
                "frame" => self.figura(n, q),
                "note" => {
                    self.perdas.insert("notas de rodapé");
                }
                "annotation" | "annotation-end" => {
                    self.perdas.insert("comentários");
                }
                "bookmark" | "bookmark-start" | "bookmark-end" | "reference-mark" | "reference-mark-start" | "reference-mark-end" => {
                    self.perdas.insert("indicadores");
                }
                "change" | "change-start" | "change-end" => {
                    self.perdas.insert("alterações controladas");
                }
                "soft-page-break" => {}
                "custom-shape" | "g" | "line" | "rect" | "ellipse" | "control" => {
                    self.perdas.insert("desenhos e caixas de texto");
                }
                "ruby" => {
                    if let Some(b) = n.f("ruby-base") {
                        self.pedacos(b, l, q, espaco, fundo + 1);
                    }
                    self.perdas.insert("campos (fica o último valor)");
                }
                _ => {
                    // Campos (data, página...): fica o texto que estava escrito.
                    self.perdas.insert("campos (fica o último valor)");
                    self.pedacos(n, l, q, espaco, fundo + 1);
                }
            }
        }
    }

    fn figura(&mut self, n: &No, q: &mut Paragrafo) {
        let Some(alvo) = n.f("image").and_then(|i| i.a("href")) else {
            self.perdas.insert(if n.f("object").is_some() || n.f("object-ole").is_some() { "objetos de outros programas" } else { "desenhos e caixas de texto" });
            return;
        };
        if n.f("object").is_some() || n.f("object-ole").is_some() {
            self.perdas.insert("objetos de outros programas");
        }
        if n.a("anchor-type").is_some_and(|a| a != "as-char") {
            self.perdas.insert("posição livre das figuras (ficam no meio do texto)");
        }
        // Endereço de fora nunca é buscado.
        let alvo = alvo.trim_start_matches("./").to_string();
        let z = self.z;
        let f = self.figuras.entry(alvo.clone()).or_insert_with(|| z.ler(&alvo, MAX_FIGURA).ok().and_then(|b| normaliza_imagem(&b))).clone();
        let Some((b, jpeg)) = f else {
            self.perdas.insert("figuras de um tipo que não abrimos");
            return;
        };
        let (pw, ph) = medida_imagem(&b).unwrap_or((96, 96));
        let px = |p: u32| (p as i64 * 15).clamp(15, 60_000) as i32;
        let m = |a: &str| n.a(a).and_then(med).filter(|m| *m > 0);
        q.itens.push(Item::Imagem(Imagem { w: m("width").unwrap_or(px(pw)), h: m("height").unwrap_or(px(ph)), b, jpeg }));
    }
}

// ------------------------------------------------------------ gravar

const NS: &str = concat!(
    "xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" ",
    "xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" ",
    "xmlns:draw=\"urn:oasis:names:tc:opendocument:xmlns:drawing:1.0\" xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\" ",
    "xmlns:xlink=\"http://www.w3.org/1999/xlink\" xmlns:svg=\"urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0\" office:version=\"1.2\""
);

/// Pontos com uma casa a mais que o necessário: volta exato em twips.
fn pt(v: i32) -> String {
    format!("{}pt", v as f64 / 20.)
}

#[derive(Default)]
struct Grava {
    c: String,
    /// Texto do estilo → nome.
    estilos: HashMap<String, String>,
    ordem: Vec<String>,
    midia: Vec<(Rc<[u8]>, bool)>,
    listas: String,
    n_listas: usize,
    aberta: Option<(Lista, i32, i32)>,
}

pub fn grava(d: &Doc) -> Result<Vec<u8>, String> {
    let mut g = Grava::default();
    for b in &d.blocos {
        match b {
            Bloco::Par(p) => g.bloco(p),
            Bloco::Tabela(t) => {
                g.fecha_lista();
                g.tabela(t);
            }
        }
    }
    g.fecha_lista();
    const CAB: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";
    let conteudo = format!(
        "{CAB}<office:document-content {NS}><office:automatic-styles>{}{}</office:automatic-styles><office:body><office:text>{}</office:text></office:body></office:document-content>",
        g.ordem.concat(),
        g.listas,
        g.c
    );
    let p = &d.papel;
    let estilos = format!(
        "{CAB}<office:document-styles {NS}><office:styles><style:default-style style:family=\"paragraph\"><style:text-properties fo:font-family=\"Calibri\" fo:font-size=\"11pt\"/></style:default-style></office:styles><office:automatic-styles><style:page-layout style:name=\"P\"><style:page-layout-properties fo:page-width=\"{}\" fo:page-height=\"{}\" style:print-orientation=\"{}\" fo:margin-left=\"{}\" fo:margin-right=\"{}\" fo:margin-top=\"{}\" fo:margin-bottom=\"{}\"/></style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name=\"Standard\" style:page-layout-name=\"P\"/></office:master-styles></office:document-styles>",
        pt(p.w),
        pt(p.h),
        if p.w > p.h { "landscape" } else { "portrait" },
        pt(p.esq),
        pt(p.dir),
        pt(p.cima),
        pt(p.baixo)
    );
    let mut man = format!("{CAB}<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.2\"><manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"{TIPO}\"/><manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/><manifest:file-entry manifest:full-path=\"styles.xml\" manifest:media-type=\"text/xml\"/>");
    let nome = |i: usize, j: bool| format!("Pictures/{}.{}", i + 1, if j { "jpg" } else { "png" });
    for (i, (_, j)) in g.midia.iter().enumerate() {
        let _ = write!(man, "<manifest:file-entry manifest:full-path=\"{}\" manifest:media-type=\"image/{}\"/>", nome(i, *j), if *j { "jpeg" } else { "png" });
    }
    man += "</manifest:manifest>";
    let mut z = Escritor::novo();
    z.por("mimetype", TIPO.as_bytes(), false)?;
    z.por("content.xml", conteudo.as_bytes(), true)?;
    z.por("styles.xml", estilos.as_bytes(), true)?;
    z.por("META-INF/manifest.xml", man.as_bytes(), true)?;
    for (i, (b, j)) in g.midia.iter().enumerate() {
        z.por(&nome(i, *j), b, false)?;
    }
    Ok(z.fim())
}

impl Grava {
    fn estilo(&mut self, fam: &str, corpo: String) -> String {
        let chave = format!("{fam}|{corpo}");
        if let Some(n) = self.estilos.get(&chave) {
            return n.clone();
        }
        let n = format!("{}{}", fam.chars().next().unwrap_or('e'), self.estilos.len() + 1);
        self.ordem.push(format!("<style:style style:name=\"{n}\" style:family=\"{fam}\">{corpo}</style:style>"));
        self.estilos.insert(chave, n.clone());
        n
    }

    fn fecha_lista(&mut self) {
        if self.aberta.take().is_some() {
            self.c += "</text:list>";
        }
    }

    fn bloco(&mut self, p: &Paragrafo) {
        let Some(l) = p.lista else {
            self.fecha_lista();
            return self.par(p);
        };
        let segue = self.aberta.is_some_and(|(a, e, f)| a.marca == l.marca && (e, f) == (p.esq, p.primeira) && (l.marca == Marca::Bolinha || l.numero == a.numero + 1));
        if !segue {
            self.fecha_lista();
            self.n_listas += 1;
            let n = self.n_listas;
            let prop = format!("<style:list-level-properties text:list-level-position-and-space-mode=\"label-alignment\"><style:list-level-label-alignment text:label-followed-by=\"listtab\" fo:margin-left=\"{}\" fo:text-indent=\"{}\"/></style:list-level-properties>", pt(p.esq), pt(p.primeira));
            let _ = match l.marca {
                Marca::Bolinha => write!(self.listas, "<text:list-style style:name=\"L{n}\"><text:list-level-style-bullet text:level=\"1\" text:bullet-char=\"•\">{prop}</text:list-level-style-bullet></text:list-style>"),
                m => {
                    let f = match m {
                        Marca::Letra => "a",
                        Marca::LetraGrande => "A",
                        Marca::Romano => "i",
                        Marca::RomanoGrande => "I",
                        _ => "1",
                    };
                    write!(self.listas, "<text:list-style style:name=\"L{n}\"><text:list-level-style-number text:level=\"1\" style:num-format=\"{f}\" style:num-suffix=\".\" text:start-value=\"{}\">{prop}</text:list-level-style-number></text:list-style>", l.numero)
                }
            };
            let _ = write!(self.c, "<text:list text:style-name=\"L{n}\">");
        }
        self.aberta = Some((l, p.esq, p.primeira));
        self.c += "<text:list-item>";
        self.par(p);
        self.c += "</text:list-item>";
    }

    fn tabela(&mut self, t: &[Vec<Celula>]) {
        self.c += "<table:table>";
        for c in t.iter().max_by_key(|l| l.len()).into_iter().flatten() {
            let e = self.estilo("table-column", format!("<style:table-column-properties style:column-width=\"{}\"/>", pt(c.larg)));
            let _ = write!(self.c, "<table:table-column table:style-name=\"{e}\"/>");
        }
        let b = self.estilo("table-cell", "<style:table-cell-properties fo:border=\"0.5pt solid #000000\" fo:padding=\"3pt\"/>".into());
        for l in t {
            self.c += "<table:table-row>";
            for c in l {
                let _ = write!(self.c, "<table:table-cell table:style-name=\"{b}\" office:value-type=\"string\">");
                for p in &c.pars {
                    self.bloco(p);
                }
                self.fecha_lista();
                if c.pars.is_empty() {
                    self.c += "<text:p/>";
                }
                self.c += "</table:table-cell>";
            }
            self.c += "</table:table-row>";
        }
        self.c += "</table:table>";
    }

    fn par(&mut self, p: &Paragrafo) {
        let mut s = format!(
            "<style:paragraph-properties fo:text-align=\"{}\" fo:margin-left=\"{}\" fo:margin-right=\"{}\" fo:text-indent=\"{}\" fo:margin-top=\"{}\" fo:margin-bottom=\"{}\"",
            ["start", "center", "end", "justify"][p.alinha as usize],
            pt(p.esq),
            pt(p.dir),
            pt(p.primeira),
            pt(p.antes),
            pt(p.depois)
        );
        let _ = match p.linha {
            Linha::Vezes(v) => write!(s, " fo:line-height=\"{}%\"", v as f64 / 2.4),
            Linha::Exata(v) => write!(s, " fo:line-height=\"{}\"", pt(v)),
            Linha::Minima(v) => write!(s, " style:line-height-at-least=\"{}\"", pt(v)),
        };
        if p.nova_pagina {
            s += " fo:break-before=\"page\"";
        }
        s += "><style:tab-stops>";
        for (x, k) in &p.tabs {
            let _ = write!(s, "<style:tab-stop style:position=\"{}\" style:type=\"{}\"/>", pt(*x), ["left", "center", "right", "char\" style:char=\","][*k as usize & 3]);
        }
        s += "</style:tab-stops></style:paragraph-properties>";
        let e = self.estilo("paragraph", s);
        let _ = write!(self.c, "<text:p text:style-name=\"{e}\">");
        for i in &p.itens {
            match i {
                Item::Quebra => self.c += "<text:line-break/>",
                Item::Imagem(i) => {
                    let n = self.midia.iter().position(|m| m.0 == i.b).unwrap_or_else(|| {
                        self.midia.push((i.b.clone(), i.jpeg));
                        self.midia.len() - 1
                    });
                    let _ = write!(self.c, "<draw:frame text:anchor-type=\"as-char\" svg:width=\"{}\" svg:height=\"{}\"><draw:image xlink:href=\"Pictures/{}.{}\" xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\"/></draw:frame>", pt(i.w), pt(i.h), n + 1, if i.jpeg { "jpg" } else { "png" });
                }
                Item::Texto(l, t) => {
                    let e = self.estilo("text", letra(l));
                    if let Some(u) = &l.link {
                        let _ = write!(self.c, "<text:a xlink:type=\"simple\" xlink:href=\"{}\">", esc(u));
                    }
                    let _ = write!(self.c, "<text:span text:style-name=\"{e}\">");
                    self.texto(t);
                    self.c += "</text:span>";
                    if l.link.is_some() {
                        self.c += "</text:a>";
                    }
                }
            }
        }
        self.c += "</text:p>";
    }

    fn texto(&mut self, t: &str) {
        let mut espacos = 0;
        let mut solto = String::new();
        // Todo espaço vai como <text:s/> quando encosta em outro ou na borda do pedaço.
        let v: Vec<char> = t.chars().collect();
        for (i, c) in v.iter().enumerate() {
            let vizinho = |j: Option<usize>| j.and_then(|j| v.get(j)).is_none_or(|c| matches!(c, ' ' | '\t'));
            if *c == ' ' && (vizinho(i.checked_sub(1)) || vizinho(Some(i + 1))) {
                espacos += 1;
                continue;
            }
            if espacos > 0 {
                self.c += &esc(&std::mem::take(&mut solto));
                let _ = write!(self.c, "<text:s text:c=\"{espacos}\"/>");
                espacos = 0;
            }
            if *c == '\t' {
                self.c += &esc(&std::mem::take(&mut solto));
                self.c += "<text:tab/>";
            } else {
                solto.push(*c);
            }
        }
        self.c += &esc(&solto);
        if espacos > 0 {
            let _ = write!(self.c, "<text:s text:c=\"{espacos}\"/>");
        }
    }
}

fn letra(l: &Letra) -> String {
    let mut s = format!("<style:text-properties fo:font-family=\"{}\" fo:font-size=\"{}pt\"", esc(&l.fonte), l.tam as f64 / 2.);
    let _ = write!(s, " fo:font-weight=\"{}\"", if l.negrito { "bold" } else { "normal" });
    let _ = write!(s, " fo:font-style=\"{}\"", if l.italico { "italic" } else { "normal" });
    let linha = |b: bool| if b { "solid" } else { "none" };
    let _ = write!(s, " style:text-underline-style=\"{}\" style:text-line-through-style=\"{}\"", linha(l.sublinhado), linha(l.riscado));
    if let Some(c) = l.cor {
        let _ = write!(s, " fo:color=\"#{}\"", hex(c));
    }
    if let Some(c) = l.realce {
        let _ = write!(s, " fo:background-color=\"#{}\"", hex(c));
    }
    if l.pos != 0 {
        let _ = write!(s, " style:text-position=\"{} 58%\"", if l.pos > 0 { "super" } else { "sub" });
    }
    s + "/>"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_e_volta() {
        let d = exemplo::completo();
        let (v, p) = ler(grava(&d).unwrap()).unwrap();
        assert!(p.is_empty(), "{p:?}");
        assert_eq!(v.papel, d.papel);
        for (a, b) in v.blocos.iter().zip(&d.blocos) {
            assert_eq!(a, b);
        }
        assert_eq!(v.blocos.len(), d.blocos.len());
    }

    #[test]
    fn espacos_ficam() {
        for t in ["  a  b ", "a\t b", " ", "x y"] {
            let d = Doc { blocos: vec![Bloco::Par(exemplo::par(t))], ..Default::default() };
            let Bloco::Par(p) = ler(grava(&d).unwrap()).unwrap().0.blocos.remove(0) else { panic!() };
            assert_eq!(p.texto(), t);
        }
    }

    #[test]
    fn lista_dentro_de_lista_e_perdas() {
        let c = r##"<office:document-content xmlns:office="o" xmlns:text="t" xmlns:style="s"><office:automatic-styles>
          <text:list-style style:name="L"><text:list-level-style-number text:level="1" style:num-format="1"/><text:list-level-style-bullet text:level="2"/></text:list-style></office:automatic-styles>
          <office:body><office:text><text:list text:style-name="L"><text:list-item><text:p>um</text:p><text:list><text:list-item><text:p>dentro</text:p></text:list-item></text:list></text:list-item>
          <text:list-item><text:p>dois</text:p><text:p>segue</text:p></text:list-item></text:list><text:p>a<text:note><text:note-body><text:p>x</text:p></text:note-body></text:note>
             b</text:p></office:text></office:body></office:document-content>"##;
        let mut z = Escritor::novo();
        z.por("content.xml", c.as_bytes(), true).unwrap();
        let (d, p) = ler(z.fim()).unwrap();
        let mut v = vec![];
        d.cada_par(&mut |p| v.push((p.texto(), p.lista.map(|l| (l.marca, l.numero)))));
        let e = |t: &str, l| (t.to_string(), l);
        assert_eq!(v, [e("um", Some((Marca::Numero, 1))), e("dentro", Some((Marca::Bolinha, 1))), e("dois", Some((Marca::Numero, 2))), e("segue", None), e("a b", None)]);
        assert_eq!(p.into_iter().collect::<Vec<_>>(), ["notas de rodapé"]);
    }

    #[test]
    fn medidas() {
        assert_eq!((med("2.54cm"), med("1in"), med("-12pt"), med("50%"), med("x")), (Some(1440), Some(1440), Some(-240), None, None));
        assert!(ler(b"abc".to_vec()).is_err());
    }
}
