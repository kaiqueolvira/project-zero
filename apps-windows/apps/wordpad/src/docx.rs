//! DOCX: o básico. O que passa daqui (cabeçalho, notas, comentários...) vira aviso.

use crate::modelo::*;
use crate::xml::{self, No, cor, esc, hex};
use pacote::zip::{Escritor, Zip};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::rc::Rc;

const MAX_XML: usize = 200 << 20;
const MAX_FIGURA: usize = 100 << 20;
/// Medida do desenho: 914400 por polegada.
const EMU: i64 = 635;

// ------------------------------------------------------------ ler

/// Um degrau de formatação: só o que foi dito.
#[derive(Clone, Default)]
struct Estilo {
    base: Option<String>,
    r: Vec<Rc<No>>,
    p: Vec<Rc<No>>,
}

struct Leitor<'a> {
    z: &'a Zip,
    rels: HashMap<String, String>,
    estilos: HashMap<String, Estilo>,
    padrao_r: Letra,
    padrao_p: Paragrafo,
    padrao_estilo: Option<String>,
    temas: [Option<Rc<str>>; 2],
    /// numId → níveis (marca, início, esq, primeira).
    listas: HashMap<String, Vec<Nivel>>,
    contagem: HashMap<(String, usize), u32>,
    figuras: HashMap<String, Option<(Rc<[u8]>, bool)>>,
    perdas: Perdas,
}

#[derive(Clone, Copy)]
struct Nivel {
    marca: Marca,
    inicio: u32,
    esq: i32,
    primeira: i32,
}

fn num(n: &No, a: &str) -> Option<i32> {
    n.a(a)?.parse::<f64>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(-60_000., 60_000.) as i32)
}
/// `<w:b/>`, `<w:b w:val="0"/>`...
fn liga(n: &No) -> bool {
    !matches!(n.a("val"), Some("0" | "false" | "off" | "none"))
}

fn copia(n: &No) -> No {
    No { nome: n.nome.clone(), atrs: n.atrs.clone(), filhos: n.filhos.iter().map(copia).collect(), texto: n.texto.clone() }
}

pub fn ler(b: Vec<u8>) -> Result<(Doc, Perdas), String> {
    let z = Zip::abrir(b)?;
    let parte = |n: &str| z.ler(n, MAX_XML).and_then(|b| xml::ler(&b));
    // O documento principal é o que as relações dizem; quase sempre word/document.xml.
    let principal = parte("_rels/.rels")
        .ok()
        .and_then(|r| r.fs("Relationship").find(|r| r.a("Type").is_some_and(|t| t.ends_with("/officeDocument"))).and_then(|r| r.a("Target")).map(String::from))
        .unwrap_or_else(|| "word/document.xml".into());
    let principal = principal.trim_start_matches('/').to_string();
    if !z.tem(&principal) {
        return Err("O arquivo não é um documento do Word (.docx).".into());
    }
    let raiz = parte(&principal)?;
    let (pasta, nome) = principal.rsplit_once('/').unwrap_or(("", &principal));
    let junto = |n: &str| if n.starts_with('/') { n[1..].to_string() } else if pasta.is_empty() { n.into() } else { format!("{pasta}/{n}") };
    let mut rels = HashMap::new();
    let mut achado = HashMap::new();
    if let Ok(r) = parte(&junto(&format!("_rels/{nome}.rels"))) {
        for r in r.fs("Relationship") {
            let (Some(id), Some(alvo)) = (r.a("Id"), r.a("Target")) else { continue };
            let fora = r.a("TargetMode") == Some("External");
            let alvo = if fora { alvo.to_string() } else { junto(alvo) };
            if let Some(t) = r.a("Type").and_then(|t| t.rsplit('/').next()) {
                achado.entry(t.to_string()).or_insert_with(|| alvo.clone());
            }
            rels.insert(id.to_string(), alvo);
        }
    }
    let ligada = |t: &str| achado.get(t).and_then(|n| parte(n).ok());
    let mut l = Leitor {
        z: &z,
        rels,
        estilos: HashMap::new(),
        padrao_r: Letra { tam: 20, fonte: "Times New Roman".into(), ..Default::default() },
        padrao_p: Paragrafo::default(),
        padrao_estilo: None,
        temas: [None, None],
        listas: HashMap::new(),
        contagem: HashMap::new(),
        figuras: HashMap::new(),
        perdas: Perdas::new(),
    };
    if let Some(t) = ligada("theme") {
        for (i, n) in ["majorFont", "minorFont"].iter().enumerate() {
            l.temas[i] = t.acha(n).and_then(|f| f.f("latin")).and_then(|f| f.a("typeface")).filter(|f| !f.is_empty()).map(Into::into);
        }
    }
    if let Some(e) = ligada("styles") {
        l.estilos(&e);
    }
    if let Some(n) = ligada("numbering") {
        l.numeracao(&n);
    }
    for (t, m) in [("header", "cabeçalho e rodapé"), ("footer", "cabeçalho e rodapé"), ("comments", "comentários"), ("vbaProject", "macros")] {
        if achado.contains_key(t) {
            l.perdas.insert(m);
        }
    }
    let corpo = raiz.f("body").ok_or("O documento não tem texto.")?;
    let papel = l.papel(corpo);
    let mut blocos = l.blocos(corpo, 0);
    if blocos.is_empty() {
        blocos.push(Bloco::Par(Paragrafo::default()));
    }
    Ok((Doc { papel, blocos }, l.perdas))
}

impl Leitor<'_> {
    fn papel(&mut self, corpo: &No) -> Papel {
        let mut p = Papel { esq: 1440, dir: 1440, ..Default::default() };
        if let Some(s) = corpo.f("sectPr") {
            if let Some(t) = s.f("pgSz") {
                (p.w, p.h) = (num(t, "w").unwrap_or(p.w), num(t, "h").unwrap_or(p.h));
            }
            if let Some(m) = s.f("pgMar") {
                for (n, v) in [("left", &mut p.esq), ("right", &mut p.dir), ("top", &mut p.cima), ("bottom", &mut p.baixo)] {
                    *v = num(m, n).map_or(*v, i32::abs);
                }
            }
            if s.f("cols").and_then(|c| num(c, "num")).unwrap_or(1) > 1 {
                self.perdas.insert("colunas");
            }
        }
        p.conferido()
    }

    fn estilos(&mut self, e: &No) {
        if let Some(d) = e.f("docDefaults") {
            if let Some(r) = d.em(&["rPrDefault", "rPr"]) {
                let mut l = self.padrao_r.clone();
                self.letra(r, &mut l);
                self.padrao_r = l;
            }
            if let Some(p) = d.em(&["pPrDefault", "pPr"]) {
                let mut q = self.padrao_p.clone();
                self.par(p, &mut q);
                self.padrao_p = q;
            }
        }
        for s in e.fs("style") {
            let Some(id) = s.a("styleId") else { continue };
            if s.a("type") == Some("paragraph") && s.a("default").is_some_and(|d| d == "1" || d == "true") {
                self.padrao_estilo = Some(id.into());
            }
            self.estilos.insert(
                id.into(),
                Estilo {
                    base: s.f("basedOn").and_then(|b| b.a("val")).map(String::from),
                    r: s.f("rPr").map(|r| Rc::new(copia(r))).into_iter().collect(),
                    p: s.f("pPr").map(|r| Rc::new(copia(r))).into_iter().collect(),
                },
            );
        }
    }

    /// Do estilo mais geral ao pedido. Um ciclo de estilos para depois de 20.
    fn cadeia(&self, id: &str) -> Vec<Estilo> {
        let mut v = vec![];
        let mut id = Some(id.to_string());
        while let Some(e) = id.as_ref().and_then(|i| self.estilos.get(i)) {
            v.push(e.clone());
            if v.len() >= 20 {
                break;
            }
            id = e.base.clone();
        }
        v.reverse();
        v
    }

    fn numeracao(&mut self, n: &No) {
        let mut abstratos: HashMap<&str, Vec<Nivel>> = HashMap::new();
        for a in n.fs("abstractNum") {
            let Some(id) = a.a("abstractNumId") else { continue };
            let v = a
                .fs("lvl")
                .take(9)
                .map(|l| {
                    let ind = l.em(&["pPr", "ind"]);
                    let i = |a: &str, b: &str| ind.and_then(|i| num(i, a).or_else(|| num(i, b)));
                    Nivel {
                        marca: match l.f("numFmt").and_then(|f| f.a("val")) {
                            Some("bullet" | "none") => Marca::Bolinha,
                            Some("lowerLetter") => Marca::Letra,
                            Some("upperLetter") => Marca::LetraGrande,
                            Some("lowerRoman") => Marca::Romano,
                            Some("upperRoman") => Marca::RomanoGrande,
                            _ => Marca::Numero,
                        },
                        inicio: l.f("start").and_then(|s| num(s, "val")).unwrap_or(1).clamp(1, 30_000) as u32,
                        esq: i("left", "start").unwrap_or(720),
                        primeira: i("hanging", "hanging").map(|h| -h).or_else(|| i("firstLine", "firstLine")).unwrap_or(-360),
                    }
                })
                .collect();
            abstratos.insert(id, v);
        }
        for x in n.fs("num") {
            let (Some(id), Some(a)) = (x.a("numId"), x.f("abstractNumId").and_then(|a| a.a("val"))) else { continue };
            if let Some(v) = abstratos.get(a) {
                self.listas.insert(id.into(), v.clone());
            }
        }
    }

    fn letra(&mut self, r: &No, l: &mut Letra) {
        for n in &r.filhos {
            let v = n.a("val").unwrap_or("");
            match n.nome.as_str() {
                "rFonts" => {
                    let tema = |a: &str| n.a(a).and_then(|t| self.temas[if t.starts_with("major") { 0 } else { 1 }].clone());
                    if let Some(f) = tema("asciiTheme").or_else(|| n.a("ascii").or_else(|| n.a("hAnsi")).map(Into::into)) {
                        l.fonte = f;
                    }
                }
                "sz" => {
                    if let Some(t) = num(n, "val") {
                        l.tam = t.clamp(2, 3276) as u32;
                    }
                }
                "b" => l.negrito = liga(n),
                "i" => l.italico = liga(n),
                "u" => l.sublinhado = liga(n),
                "strike" | "dstrike" => l.riscado = liga(n),
                "color" => l.cor = cor(v),
                "highlight" => l.realce = realce(v),
                "shd" => l.realce = n.a("fill").and_then(cor).or(l.realce),
                "vertAlign" => {
                    l.pos = match v {
                        "superscript" => 1,
                        "subscript" => -1,
                        _ => 0,
                    }
                }
                "caps" | "smallCaps" if liga(n) => {
                    self.perdas.insert("maiúsculas automáticas");
                }
                "vanish" if liga(n) => {
                    self.perdas.insert("texto oculto (aqui ele aparece)");
                }
                "ins" | "del" | "rPrChange" => {
                    self.perdas.insert("alterações controladas");
                }
                _ => {}
            }
        }
    }

    fn par(&mut self, p: &No, q: &mut Paragrafo) {
        for n in &p.filhos {
            match n.nome.as_str() {
                "jc" => {
                    q.alinha = match n.a("val") {
                        Some("center") => Alinha::Centro,
                        Some("right" | "end") => Alinha::Direita,
                        Some("both" | "distribute") => Alinha::Justo,
                        _ => Alinha::Esquerda,
                    }
                }
                "ind" => {
                    let i = |a: &str, b: &str| num(n, a).or_else(|| num(n, b));
                    q.esq = i("left", "start").unwrap_or(q.esq);
                    q.dir = i("right", "end").unwrap_or(q.dir);
                    q.primeira = i("hanging", "hanging").map(|h| -h).or_else(|| i("firstLine", "firstLine")).unwrap_or(q.primeira);
                }
                "spacing" => {
                    q.antes = num(n, "before").unwrap_or(q.antes).max(0);
                    q.depois = num(n, "after").unwrap_or(q.depois).max(0);
                    if let Some(v) = num(n, "line").filter(|v| *v > 0) {
                        q.linha = match n.a("lineRule") {
                            Some("exact") => Linha::Exata(v),
                            Some("atLeast") => Linha::Minima(v),
                            _ => Linha::Vezes(v),
                        };
                    }
                }
                "tabs" => {
                    for t in n.fs("tab").take(64) {
                        let Some(x) = num(t, "pos") else { continue };
                        q.tabs.retain(|(y, _)| *y != x);
                        let k = match t.a("val") {
                            Some("clear") => continue,
                            Some("center") => 1,
                            Some("right" | "end") => 2,
                            Some("decimal") => 3,
                            _ => 0,
                        };
                        q.tabs.push((x, k));
                    }
                    q.tabs.sort_unstable();
                }
                "pageBreakBefore" => q.nova_pagina = liga(n),
                "pBdr" | "framePr" => {
                    self.perdas.insert("bordas de parágrafo");
                }
                "sectPr" => {
                    self.perdas.insert("seções");
                }
                "pPrChange" => {
                    self.perdas.insert("alterações controladas");
                }
                _ => {}
            }
        }
    }

    fn blocos(&mut self, n: &No, fundo: usize) -> Vec<Bloco> {
        let mut v = vec![];
        for x in &n.filhos {
            match x.nome.as_str() {
                "p" => self.paragrafo(x, fundo, &mut v),
                "tbl" => {
                    let t = self.tabela(x, fundo);
                    if !t.is_empty() {
                        v.push(Bloco::Tabela(t));
                    }
                }
                "sdt" => {
                    self.perdas.insert("campos de formulário");
                    if let Some(c) = x.f("sdtContent") {
                        v.extend(self.blocos(c, fundo + 1));
                    }
                }
                "ins" | "del" | "moveFrom" | "moveTo" | "customXml" | "smartTag" => {
                    self.perdas.insert(if x.nome.starts_with("customXml") || x.nome == "smartTag" { "marcações do Word" } else { "alterações controladas" });
                    if !matches!(x.nome.as_str(), "del" | "moveFrom") {
                        v.extend(self.blocos(x, fundo + 1));
                    }
                }
                "altChunk" => {
                    self.perdas.insert("partes de outros arquivos");
                }
                _ => {}
            }
        }
        v
    }

    fn tabela(&mut self, t: &No, fundo: usize) -> Vec<Vec<Celula>> {
        let grade: Vec<i32> = t.f("tblGrid").map(|g| g.fs("gridCol").map(|c| num(c, "w").unwrap_or(2000)).collect()).unwrap_or_default();
        let mut v = vec![];
        for r in t.fs("tr").take(20_000) {
            let mut l = vec![];
            for c in r.fs("tc").take(100) {
                let pr = c.f("tcPr");
                if pr.is_some_and(|p| p.f("gridSpan").is_some() || p.f("vMerge").is_some()) {
                    self.perdas.insert("células mescladas");
                }
                let larg = pr
                    .and_then(|p| p.f("tcW"))
                    .filter(|w| !matches!(w.a("type"), Some("pct" | "auto")))
                    .and_then(|w| num(w, "w"))
                    .filter(|w| *w > 0)
                    .or_else(|| grade.get(l.len()).copied())
                    .unwrap_or(2000);
                let mut pars = vec![];
                for b in self.blocos(c, fundo + 1) {
                    match b {
                        Bloco::Par(p) => pars.push(p),
                        // Tabela dentro de tabela: o texto fica, em sequência.
                        Bloco::Tabela(t) => {
                            self.perdas.insert("tabelas dentro de tabelas (o texto fica)");
                            pars.extend(t.into_iter().flatten().flat_map(|c| c.pars));
                        }
                    }
                }
                l.push(Celula { larg, pars });
            }
            if !l.is_empty() {
                v.push(l);
            }
        }
        v
    }

    fn paragrafo(&mut self, x: &No, fundo: usize, v: &mut Vec<Bloco>) {
        let mut q = self.padrao_p.clone();
        let mut l = self.padrao_r.clone();
        let pr = x.f("pPr");
        let estilo = pr.and_then(|p| p.f("pStyle")).and_then(|s| s.a("val")).map(String::from).or_else(|| self.padrao_estilo.clone());
        let mut num_pr = None;
        if let Some(e) = &estilo {
            for e in self.cadeia(e) {
                for p in &e.p {
                    self.par(p, &mut q);
                    num_pr = p.f("numPr").map(copia).or(num_pr);
                }
                for r in &e.r {
                    self.letra(r, &mut l);
                }
            }
            if Some(e) != self.padrao_estilo.as_ref() {
                self.perdas.insert("estilos com nome (a aparência continua igual)");
            }
        }
        num_pr = pr.and_then(|p| p.f("numPr")).map(copia).or(num_pr);
        if let Some(n) = num_pr {
            self.lista(&n, &mut q);
        }
        // O recuo escrito no próprio parágrafo vence o da lista.
        if let Some(p) = pr {
            self.par(p, &mut q);
        }
        let mut quebras = vec![];
        self.corridas(x, &l, None, fundo, &mut q, &mut quebras);
        // Quebra de página no meio do parágrafo: divide em dois.
        let itens = std::mem::take(&mut q.itens);
        let mut resto = itens.into_iter();
        let mut feito = 0;
        let mut q0 = q.clone();
        for c in quebras {
            let mut p = q0.clone();
            p.itens = resto.by_ref().take(c - feito).collect();
            feito = c;
            if !p.itens.is_empty() || q0.nova_pagina {
                p.enxuga();
                v.push(Bloco::Par(p));
            }
            q0.nova_pagina = true;
            q0.lista = None;
        }
        q0.itens = resto.collect();
        q0.enxuga();
        v.push(Bloco::Par(q0));
    }

    fn lista(&mut self, n: &No, q: &mut Paragrafo) {
        let v = |a: &str| n.f(a).and_then(|x| x.a("val"));
        let (Some(id), nivel) = (v("numId"), v("ilvl").and_then(|n| n.parse::<usize>().ok()).unwrap_or(0).min(8)) else { return };
        if id == "0" {
            return q.lista = None;
        }
        let Some(ni) = self.listas.get(id).and_then(|l| l.get(nivel)).copied() else { return };
        let c = self.contagem.entry((id.into(), nivel)).or_insert(ni.inicio - 1);
        *c = c.saturating_add(1).min(30_000);
        let numero = *c;
        // Um item de nível menor recomeça os de dentro.
        self.contagem.retain(|(i, n), _| i != id || *n <= nivel);
        (q.esq, q.primeira) = (ni.esq, ni.primeira);
        q.lista = Some(Lista { marca: ni.marca, numero });
    }

    /// Junta o texto de um parágrafo (ou de um pedaço dele).
    fn corridas(&mut self, x: &No, base: &Letra, link: Option<Rc<str>>, fundo: usize, q: &mut Paragrafo, quebras: &mut Vec<usize>) {
        for n in &x.filhos {
            match n.nome.as_str() {
                "r" => self.corrida(n, base, &link, fundo, q, quebras),
                "hyperlink" => {
                    let u = n.a("id").and_then(|i| self.rels.get(i)).map(|u| u.as_str().into());
                    if u.is_none() {
                        self.perdas.insert("indicadores");
                    }
                    self.corridas(n, base, u.or_else(|| link.clone()), fundo, q, quebras);
                }
                "ins" | "moveTo" => {
                    self.perdas.insert("alterações controladas");
                    self.corridas(n, base, link.clone(), fundo, q, quebras);
                }
                "del" | "moveFrom" => {
                    self.perdas.insert("alterações controladas");
                }
                "smartTag" | "customXml" | "dir" | "bdo" => self.corridas(n, base, link.clone(), fundo, q, quebras),
                "fldSimple" => {
                    self.perdas.insert("campos (fica o último valor)");
                    self.corridas(n, base, link.clone(), fundo, q, quebras);
                }
                "sdt" => {
                    self.perdas.insert("campos de formulário");
                    if let Some(c) = n.f("sdtContent") {
                        self.corridas(c, base, link.clone(), fundo, q, quebras);
                    }
                }
                "oMath" | "oMathPara" => {
                    self.perdas.insert("fórmulas");
                }
                "bookmarkStart" if n.a("name") != Some("_GoBack") => {
                    self.perdas.insert("indicadores");
                }
                _ => {}
            }
        }
    }

    fn corrida(&mut self, r: &No, base: &Letra, link: &Option<Rc<str>>, fundo: usize, q: &mut Paragrafo, quebras: &mut Vec<usize>) {
        let mut l = base.clone();
        if let Some(p) = r.f("rPr") {
            if let Some(e) = p.f("rStyle").and_then(|s| s.a("val")) {
                for e in self.cadeia(e) {
                    for r in &e.r {
                        self.letra(r, &mut l);
                    }
                }
            }
            self.letra(p, &mut l);
        }
        l.link = link.clone();
        let t = |s: &str| Item::Texto(l.clone(), s.into());
        for n in &r.filhos {
            match n.nome.as_str() {
                "t" => q.itens.push(t(&n.filhos.iter().map(|t| t.texto.as_str()).collect::<String>().replace(['\r', '\n'], " "))),
                "tab" | "ptab" => q.itens.push(t("\t")),
                "noBreakHyphen" => q.itens.push(t("\u{2011}")),
                "softHyphen" => q.itens.push(t("\u{AD}")),
                "sym" => {
                    let c = n.a("char").and_then(|c| u32::from_str_radix(c, 16).ok()).and_then(char::from_u32);
                    if let Some(c) = c {
                        let f = n.a("font").map_or_else(|| l.fonte.clone(), Into::into);
                        q.itens.push(Item::Texto(Letra { fonte: f, ..l.clone() }, c.into()));
                    }
                }
                "br" | "cr" => match n.a("type") {
                    Some("page") => quebras.push(q.itens.len()),
                    Some("column") => {
                        self.perdas.insert("colunas");
                    }
                    _ => q.itens.push(Item::Quebra),
                },
                "drawing" | "pict" | "object" | "AlternateContent" => {
                    if fundo < 50 {
                        self.desenho(n, fundo, q);
                    }
                }
                "footnoteReference" | "endnoteReference" => {
                    self.perdas.insert("notas de rodapé");
                }
                "commentReference" => {
                    self.perdas.insert("comentários");
                }
                "fldChar" | "instrText" => {
                    self.perdas.insert("campos (fica o último valor)");
                }
                _ => {}
            }
        }
    }

    fn desenho(&mut self, n: &No, fundo: usize, q: &mut Paragrafo) {
        if n.nome == "object" {
            self.perdas.insert("objetos de outros programas");
        }
        if n.acha("txbxContent").is_some() {
            self.perdas.insert("desenhos e caixas de texto");
            return;
        }
        if n.acha("anchor").is_some() {
            self.perdas.insert("posição livre das figuras (ficam no meio do texto)");
        }
        let id = n.acha("blip").and_then(|b| b.a("embed")).or_else(|| n.acha("imagedata").and_then(|b| b.a("id")));
        let Some(alvo) = id.and_then(|i| self.rels.get(i)).cloned() else {
            self.perdas.insert("desenhos e caixas de texto");
            return;
        };
        let _ = fundo;
        let z = self.z;
        let f = self.figuras.entry(alvo.clone()).or_insert_with(|| z.ler(&alvo, MAX_FIGURA).ok().and_then(|b| normaliza_imagem(&b))).clone();
        let Some((b, jpeg)) = f else {
            self.perdas.insert("figuras de um tipo que não abrimos");
            return;
        };
        let emu = |a: &str| n.acha("extent").and_then(|e| e.a(a)).and_then(|v| v.parse::<i64>().ok()).map(|v| (v / EMU).clamp(15, 60_000) as i32);
        let (pw, ph) = medida_imagem(&b).unwrap_or((96, 96));
        let px = |p: u32| (p as i64 * 15).clamp(15, 60_000) as i32;
        q.itens.push(Item::Imagem(Imagem { w: emu("cx").unwrap_or(px(pw)), h: emu("cy").unwrap_or(px(ph)), b, jpeg }));
    }
}

fn realce(n: &str) -> Option<[u8; 3]> {
    Some(match n {
        "yellow" => [255, 255, 0],
        "green" => [0, 255, 0],
        "cyan" => [0, 255, 255],
        "magenta" => [255, 0, 255],
        "blue" => [0, 0, 255],
        "red" => [255, 0, 0],
        "darkBlue" => [0, 0, 128],
        "darkCyan" => [0, 128, 128],
        "darkGreen" => [0, 128, 0],
        "darkMagenta" => [128, 0, 128],
        "darkRed" => [128, 0, 0],
        "darkYellow" => [128, 128, 0],
        "darkGray" => [128, 128, 128],
        "lightGray" => [192, 192, 192],
        "black" => [0, 0, 0],
        _ => return None,
    })
}

// ------------------------------------------------------------ gravar

const CAB: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PR: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

#[derive(Default)]
struct Grava {
    c: String,
    rels: Vec<(String, bool)>,
    midia: Vec<(Rc<[u8]>, bool)>,
    /// Uma numeração por lista: (marca, começo, esquerda, primeira).
    listas: Vec<(Marca, u32, i32, i32)>,
    antes: Option<(Lista, i32)>,
    figuras: usize,
}

pub fn grava(d: &Doc) -> Result<Vec<u8>, String> {
    let mut g = Grava::default();
    for (i, b) in d.blocos.iter().enumerate() {
        match b {
            Bloco::Par(p) => g.par(p),
            Bloco::Tabela(t) => {
                g.tabela(t);
                // O Word exige um parágrafo depois da tabela no fim e entre duas tabelas.
                if !matches!(d.blocos.get(i + 1), Some(Bloco::Par(_))) {
                    g.c += "<w:p/>";
                }
            }
        }
    }
    let p = &d.papel;
    let deitado = if p.w > p.h { " w:orient=\"landscape\"" } else { "" };
    let doc = format!(
        "{CAB}<w:document xmlns:w=\"{W}\" xmlns:r=\"{R}\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\"><w:body>{}<w:sectPr><w:pgSz w:w=\"{}\" w:h=\"{}\"{deitado}/><w:pgMar w:top=\"{}\" w:right=\"{}\" w:bottom=\"{}\" w:left=\"{}\" w:header=\"720\" w:footer=\"720\" w:gutter=\"0\"/></w:sectPr></w:body></w:document>",
        g.c, p.w, p.h, p.cima, p.dir, p.baixo, p.esq
    );
    let mut num = format!("{CAB}<w:numbering xmlns:w=\"{W}\">");
    for (i, (m, ini, esq, pri)) in g.listas.iter().enumerate() {
        let (f, t) = match m {
            Marca::Bolinha => ("bullet", "•"),
            Marca::Numero => ("decimal", "%1."),
            Marca::Letra => ("lowerLetter", "%1."),
            Marca::LetraGrande => ("upperLetter", "%1."),
            Marca::Romano => ("lowerRoman", "%1."),
            Marca::RomanoGrande => ("upperRoman", "%1."),
        };
        let _ = write!(num, "<w:abstractNum w:abstractNumId=\"{i}\"><w:multiLevelType w:val=\"singleLevel\"/><w:lvl w:ilvl=\"0\"><w:start w:val=\"{ini}\"/><w:numFmt w:val=\"{f}\"/><w:lvlText w:val=\"{t}\"/><w:lvlJc w:val=\"left\"/><w:pPr>{}</w:pPr></w:lvl></w:abstractNum>", ind(*esq, 0, *pri));
    }
    for i in 0..g.listas.len() {
        let _ = write!(num, "<w:num w:numId=\"{}\"><w:abstractNumId w:val=\"{i}\"/></w:num>", i + 1);
    }
    num += "</w:numbering>";
    let mut rels = format!("{CAB}<Relationships xmlns=\"{PR}\"><Relationship Id=\"rId1\" Type=\"{R}/styles\" Target=\"styles.xml\"/><Relationship Id=\"rId2\" Type=\"{R}/numbering\" Target=\"numbering.xml\"/>");
    for (i, (alvo, fora)) in g.rels.iter().enumerate() {
        let (t, m) = if *fora { ("hyperlink", " TargetMode=\"External\"") } else { ("image", "") };
        let _ = write!(rels, "<Relationship Id=\"rId{}\" Type=\"{R}/{t}\" Target=\"{}\"{m}/>", i + 10, esc(alvo));
    }
    rels += "</Relationships>";
    let ct = "application/vnd.openxmlformats-officedocument.wordprocessingml";
    let tipos = format!("{CAB}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Default Extension=\"png\" ContentType=\"image/png\"/><Default Extension=\"jpeg\" ContentType=\"image/jpeg\"/><Override PartName=\"/word/document.xml\" ContentType=\"{ct}.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"{ct}.styles+xml\"/><Override PartName=\"/word/numbering.xml\" ContentType=\"{ct}.numbering+xml\"/></Types>");
    let raiz = format!("{CAB}<Relationships xmlns=\"{PR}\"><Relationship Id=\"rId1\" Type=\"{R}/officeDocument\" Target=\"word/document.xml\"/></Relationships>");
    let estilos = format!("{CAB}<w:styles xmlns:w=\"{W}\"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"Calibri\" w:hAnsi=\"Calibri\" w:eastAsia=\"Calibri\" w:cs=\"Calibri\"/><w:sz w:val=\"22\"/></w:rPr></w:rPrDefault><w:pPrDefault/></w:docDefaults><w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style></w:styles>");
    let mut z = Escritor::novo();
    for (n, t) in [
        ("[Content_Types].xml", &tipos),
        ("_rels/.rels", &raiz),
        ("word/document.xml", &doc),
        ("word/styles.xml", &estilos),
        ("word/numbering.xml", &num),
        ("word/_rels/document.xml.rels", &rels),
    ] {
        z.por(n, t.as_bytes(), true)?;
    }
    for (i, (b, jpeg)) in g.midia.iter().enumerate() {
        z.por(&format!("word/media/image{}.{}", i + 1, if *jpeg { "jpeg" } else { "png" }), b, false)?;
    }
    Ok(z.fim())
}

fn ind(esq: i32, dir: i32, pri: i32) -> String {
    let p = if pri < 0 { format!("w:hanging=\"{}\"", -pri) } else { format!("w:firstLine=\"{pri}\"") };
    format!("<w:ind w:left=\"{esq}\" w:right=\"{dir}\" {p}/>")
}

impl Grava {
    fn rel(&mut self, alvo: String, fora: bool) -> String {
        let i = self.rels.iter().position(|r| r.0 == alvo && r.1 == fora).unwrap_or_else(|| {
            self.rels.push((alvo, fora));
            self.rels.len() - 1
        });
        format!("rId{}", i + 10)
    }

    fn tabela(&mut self, t: &[Vec<Celula>]) {
        const B: &str = "w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"";
        self.c += "<w:tbl><w:tblPr><w:tblW w:w=\"0\" w:type=\"auto\"/><w:tblBorders>";
        for l in ["top", "left", "bottom", "right", "insideH", "insideV"] {
            let _ = write!(self.c, "<w:{l} {B}/>");
        }
        self.c += "</w:tblBorders><w:tblLayout w:type=\"fixed\"/></w:tblPr><w:tblGrid>";
        for c in t.iter().max_by_key(|l| l.len()).into_iter().flatten() {
            let _ = write!(self.c, "<w:gridCol w:w=\"{}\"/>", c.larg);
        }
        self.c += "</w:tblGrid>";
        for l in t {
            self.c += "<w:tr>";
            for c in l {
                let _ = write!(self.c, "<w:tc><w:tcPr><w:tcW w:w=\"{}\" w:type=\"dxa\"/></w:tcPr>", c.larg);
                c.pars.iter().for_each(|p| self.par(p));
                if c.pars.is_empty() {
                    self.c += "<w:p/>";
                }
                self.c += "</w:tc>";
            }
            self.c += "</w:tr>";
        }
        self.c += "</w:tbl>";
    }

    fn par(&mut self, p: &Paragrafo) {
        self.c += "<w:p><w:pPr>";
        if p.nova_pagina {
            self.c += "<w:pageBreakBefore/>";
        }
        if let Some(l) = p.lista {
            let segue = self.antes.is_some_and(|(a, e)| a.marca == l.marca && e == p.esq && (l.marca == Marca::Bolinha || l.numero == a.numero + 1));
            if !segue {
                self.listas.push((l.marca, l.numero, p.esq, p.primeira));
            }
            let _ = write!(self.c, "<w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"{}\"/></w:numPr>", self.listas.len());
        }
        self.antes = p.lista.map(|l| (l, p.esq));
        if !p.tabs.is_empty() {
            self.c += "<w:tabs>";
            for (x, k) in &p.tabs {
                let _ = write!(self.c, "<w:tab w:val=\"{}\" w:pos=\"{x}\"/>", ["left", "center", "right", "decimal"][*k as usize & 3]);
            }
            self.c += "</w:tabs>";
        }
        let (v, r) = match p.linha {
            Linha::Vezes(v) => (v, "auto"),
            Linha::Exata(v) => (v, "exact"),
            Linha::Minima(v) => (v, "atLeast"),
        };
        let _ = write!(self.c, "<w:spacing w:before=\"{}\" w:after=\"{}\" w:line=\"{v}\" w:lineRule=\"{r}\"/>", p.antes, p.depois);
        self.c += &ind(p.esq, p.dir, p.primeira);
        let _ = write!(self.c, "<w:jc w:val=\"{}\"/></w:pPr>", ["left", "center", "right", "both"][p.alinha as usize]);
        for i in &p.itens {
            match i {
                Item::Quebra => self.c += "<w:r><w:br/></w:r>",
                Item::Imagem(i) => self.imagem(i),
                Item::Texto(l, t) => {
                    let id = l.link.as_ref().map(|u| self.rel(u.to_string(), true));
                    if let Some(id) = &id {
                        let _ = write!(self.c, "<w:hyperlink r:id=\"{id}\">");
                    }
                    self.c += "<w:r>";
                    self.c += &letra(l);
                    for (i, s) in t.split('\t').enumerate() {
                        if i > 0 {
                            self.c += "<w:tab/>";
                        }
                        if !s.is_empty() {
                            let _ = write!(self.c, "<w:t xml:space=\"preserve\">{}</w:t>", esc(s));
                        }
                    }
                    self.c += "</w:r>";
                    if id.is_some() {
                        self.c += "</w:hyperlink>";
                    }
                }
            }
        }
        self.c += "</w:p>";
    }

    fn imagem(&mut self, i: &Imagem) {
        let n = self.midia.iter().position(|m| Rc::ptr_eq(&m.0, &i.b) || m.0 == i.b).unwrap_or_else(|| {
            self.midia.push((i.b.clone(), i.jpeg));
            self.midia.len() - 1
        });
        let id = self.rel(format!("media/image{}.{}", n + 1, if i.jpeg { "jpeg" } else { "png" }), false);
        self.figuras += 1;
        let (k, cx, cy) = (self.figuras, i.w as i64 * EMU, i.h as i64 * EMU);
        const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
        const P: &str = "http://schemas.openxmlformats.org/drawingml/2006/picture";
        let _ = write!(
            self.c,
            "<w:r><w:drawing><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\"><wp:extent cx=\"{cx}\" cy=\"{cy}\"/><wp:docPr id=\"{k}\" name=\"Imagem {k}\"/><a:graphic xmlns:a=\"{A}\"><a:graphicData uri=\"{P}\"><pic:pic xmlns:pic=\"{P}\"><pic:nvPicPr><pic:cNvPr id=\"{k}\" name=\"Imagem {k}\"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed=\"{id}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>"
        );
    }
}

/// A ordem dos elementos é a que o formato pede.
fn letra(l: &Letra) -> String {
    let f = esc(&l.fonte);
    let mut s = format!("<w:rPr><w:rFonts w:ascii=\"{f}\" w:hAnsi=\"{f}\" w:eastAsia=\"{f}\" w:cs=\"{f}\"/>");
    for (v, t) in [(l.negrito, "<w:b/>"), (l.italico, "<w:i/>"), (l.riscado, "<w:strike/>")] {
        if v {
            s += t;
        }
    }
    if let Some(c) = l.cor {
        let _ = write!(s, "<w:color w:val=\"{}\"/>", hex(c));
    }
    let _ = write!(s, "<w:sz w:val=\"{0}\"/><w:szCs w:val=\"{0}\"/>", l.tam);
    if l.sublinhado {
        s += "<w:u w:val=\"single\"/>";
    }
    if let Some(c) = l.realce {
        let _ = write!(s, "<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{}\"/>", hex(c));
    }
    if l.pos != 0 {
        let _ = write!(s, "<w:vertAlign w:val=\"{}\"/>", if l.pos > 0 { "superscript" } else { "subscript" });
    }
    s + "</w:rPr>"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pacote(doc: &str, extras: &[(&str, &str)]) -> Vec<u8> {
        let mut z = Escritor::novo();
        z.por("word/document.xml", format!("<w:document xmlns:w=\"w\"><w:body>{doc}</w:body></w:document>").as_bytes(), true).unwrap();
        for (n, t) in extras {
            z.por(n, t.as_bytes(), true).unwrap();
        }
        z.fim()
    }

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
    fn estilos_e_numeracao() {
        let rels = r#"<Relationships><Relationship Id="a" Type="x/styles" Target="styles.xml"/><Relationship Id="b" Type="x/numbering" Target="numbering.xml"/><Relationship Id="c" Type="x/header" Target="header1.xml"/></Relationships>"#;
        let est = r#"<w:styles xmlns:w="w"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Arial"/><w:sz w:val="24"/></w:rPr></w:rPrDefault></w:docDefaults>
            <w:style w:type="paragraph" w:default="1" w:styleId="N"><w:pPr><w:spacing w:after="160"/></w:pPr></w:style>
            <w:style w:type="paragraph" w:styleId="T"><w:basedOn w:val="N"/><w:pPr><w:jc w:val="center"/></w:pPr><w:rPr><w:b/><w:sz w:val="40"/></w:rPr></w:style>
            <w:style w:type="paragraph" w:styleId="Laco"><w:basedOn w:val="Laco"/></w:style></w:styles>"#;
        let num = r#"<w:numbering xmlns:w="w"><w:abstractNum w:abstractNumId="7"><w:lvl w:ilvl="0"><w:start w:val="3"/><w:numFmt w:val="lowerRoman"/><w:pPr><w:ind w:left="500" w:hanging="250"/></w:pPr></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="7"/></w:num></w:numbering>"#;
        let item = r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr></w:pPr><w:r><w:t>i</w:t></w:r></w:p>"#;
        let doc = format!(
            r#"<w:p><w:pPr><w:pStyle w:val="T"/></w:pPr><w:r><w:t>Tí</w:t></w:r><w:r><w:rPr><w:b w:val="0"/></w:rPr><w:t xml:space="preserve"> fim</w:t></w:r></w:p>{item}{item}<w:p><w:pPr><w:pStyle w:val="Laco"/></w:pPr><w:r><w:t>antes</w:t><w:br w:type="page"/><w:t>depois</w:t></w:r><w:del><w:r><w:delText>x</w:delText></w:r></w:del></w:p>"#
        );
        let (d, p) = ler(pacote(&doc, &[("word/_rels/document.xml.rels", rels), ("word/styles.xml", est), ("word/numbering.xml", num)])).unwrap();
        let mut v = vec![];
        d.cada_par(&mut |p| v.push(p.clone()));
        assert_eq!(v.iter().map(|p| p.texto()).collect::<Vec<_>>(), ["Tí fim", "i", "i", "antes", "depois"]);
        assert_eq!((v[0].alinha, v[0].depois), (Alinha::Centro, 160));
        let Item::Texto(l, _) = &v[0].itens[0] else { panic!() };
        assert_eq!((l.negrito, l.tam, &*l.fonte), (true, 40, "Arial"));
        let Item::Texto(l, _) = &v[0].itens[1] else { panic!() };
        assert!(!l.negrito);
        assert_eq!((v[1].lista, v[1].esq, v[1].primeira), (Some(Lista { marca: Marca::Romano, numero: 3 }), 500, -250));
        assert_eq!(v[2].lista.unwrap().numero, 4);
        assert!(v[4].nova_pagina && !v[3].nova_pagina);
        assert!(p.contains("cabeçalho e rodapé") && p.contains("alterações controladas"), "{p:?}");
    }

    #[test]
    fn nao_e_docx() {
        assert!(ler(b"abc".to_vec()).is_err());
        let mut z = Escritor::novo();
        z.por("a.txt", b"oi", true).unwrap();
        assert!(ler(z.fim()).is_err());
        assert!(ler(pacote("<w:p>", &[])).is_err());
    }
}
