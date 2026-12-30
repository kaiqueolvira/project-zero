//! RTF: escreve o modelo para o editor e lê de volta o que o editor grava. Também olha o RTF
//! original para saber o que ele tem e o editor não guarda.

use crate::modelo::*;
use encoding_rs::Encoding;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::rc::Rc;

const FUNDO: usize = 500;

// ------------------------------------------------------------ peças do RTF

#[derive(Debug, PartialEq, Clone, Copy)]
enum Peca<'a> {
    Abre,
    Fecha,
    /// Palavra de controle e o número dela.
    Palavra(&'a str, Option<i32>),
    /// `\'xx`
    Byte(u8),
    /// `\{`, `\~`...
    Sinal(u8),
    Texto(&'a [u8]),
    Binario(&'a [u8]),
}

struct Pecas<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> Iterator for Pecas<'a> {
    type Item = Peca<'a>;
    fn next(&mut self) -> Option<Peca<'a>> {
        loop {
            let c = *self.b.get(self.p)?;
            self.p += 1;
            return Some(match c {
                b'{' => Peca::Abre,
                b'}' => Peca::Fecha,
                b'\r' | b'\n' | 0 => continue,
                b'\\' => {
                    let c = *self.b.get(self.p)?;
                    self.p += 1;
                    if c == b'\'' {
                        let h = self.b.get(self.p..self.p + 2).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
                        self.p = (self.p + 2).min(self.b.len());
                        let Some(h) = h else { continue };
                        return Some(Peca::Byte(h));
                    }
                    if !c.is_ascii_alphabetic() {
                        return Some(Peca::Sinal(c));
                    }
                    let i = self.p - 1;
                    while self.b.get(self.p).is_some_and(u8::is_ascii_alphabetic) {
                        self.p += 1;
                    }
                    let nome = std::str::from_utf8(&self.b[i..self.p]).unwrap_or("");
                    let j = self.p;
                    if self.b.get(self.p) == Some(&b'-') {
                        self.p += 1;
                    }
                    while self.b.get(self.p).is_some_and(u8::is_ascii_digit) {
                        self.p += 1;
                    }
                    let num = std::str::from_utf8(&self.b[j..self.p]).ok().and_then(|n| n.parse::<i64>().ok());
                    let num = num.map(|n| n.clamp(i32::MIN as i64, i32::MAX as i64) as i32);
                    if self.b.get(self.p) == Some(&b' ') {
                        self.p += 1;
                    }
                    if nome == "bin" {
                        let f = self.p.saturating_add(num.unwrap_or(0).max(0) as usize).min(self.b.len());
                        let d = &self.b[self.p..f];
                        self.p = f;
                        return Some(Peca::Binario(d));
                    }
                    Peca::Palavra(nome, num)
                }
                _ => {
                    let i = self.p - 1;
                    while self.b.get(self.p).is_some_and(|c| !matches!(c, b'{' | b'}' | b'\\' | b'\r' | b'\n' | 0)) {
                        self.p += 1;
                    }
                    Peca::Texto(&self.b[i..self.p])
                }
            });
        }
    }
}

fn pecas(b: &[u8]) -> Pecas<'_> {
    Pecas { b, p: 0 }
}

pub fn parece_rtf(b: &[u8]) -> bool {
    b.trim_ascii_start().starts_with(b"{\\rtf") || b.strip_prefix(b"\xEF\xBB\xBF").is_some_and(|b| b.starts_with(b"{\\rtf"))
}

// ------------------------------------------------------------ o que se perde, e limpeza na entrada

/// O que há no RTF original e o editor não guarda ao salvar.
pub fn perdas(b: &[u8]) -> Perdas {
    let mut p = Perdas::new();
    for x in pecas(b) {
        let Peca::Palavra(n, v) = x else { continue };
        p.insert(match n {
            "header" | "headerl" | "headerr" | "headerf" | "footer" | "footerl" | "footerr" | "footerf" => "cabeçalho e rodapé",
            "footnote" | "ftnsep" => "notas de rodapé",
            "annotation" | "atnid" => "comentários",
            "object" | "objdata" => "objetos de outros programas",
            "shp" | "do" | "shpgrp" | "shptxt" => "desenhos e caixas de texto",
            "bkmkstart" => "indicadores",
            "revised" | "deleted" | "revtbl" => "alterações controladas",
            "stylesheet" => "estilos com nome (a aparência continua igual)",
            "cols" if v.unwrap_or(1) > 1 => "colunas",
            "sect" => "seções",
            "formfield" => "campos de formulário",
            "tc" | "xe" => "índice e sumário",
            "mmath" | "moMath" => "fórmulas",
            _ => continue,
        });
    }
    p
}

/// Tira os objetos incorporados (OLE) antes de o editor ver o arquivo: eles podem rodar código
/// de outros programas. A figura que os representa fica.
pub fn sem_objetos(b: &[u8]) -> Vec<u8> {
    let mut s = Vec::with_capacity(b.len());
    let mut p = pecas(b);
    // Em cada grupo aberto: já entrou num \object? este é o \result dele?
    let mut objeto: Vec<bool> = vec![false];
    let mut grupo_novo = false;
    let mut calado: Option<usize> = None;
    loop {
        let i = p.p;
        let Some(x) = p.next() else { break };
        let fim = p.p;
        match x {
            Peca::Abre => {
                objeto.push(false);
                grupo_novo = true;
                if calado.is_none() {
                    s.extend(&b[i..fim]);
                }
                continue;
            }
            Peca::Fecha => {
                let n = objeto.len();
                if n > 1 {
                    objeto.pop();
                }
                if calado == Some(n) {
                    calado = None;
                }
                if calado.is_none() {
                    s.extend(&b[i..fim]);
                }
                grupo_novo = false;
                continue;
            }
            Peca::Sinal(b'*') if grupo_novo => {
                if calado.is_none() {
                    s.extend(&b[i..fim]);
                }
                continue;
            }
            Peca::Palavra("object", _) => {
                if let Some(o) = objeto.last_mut() {
                    *o = true;
                }
                grupo_novo = false;
                continue;
            }
            Peca::Palavra(n, _)
                if n.starts_with("obj") && n != "obj" || matches!(n, "result" | "linkself" | "rsltpict" | "rsltbmp" | "rsltmerge") =>
            {
                // Só o miolo de dados some; o grupo \result continua, agora como texto comum.
                if grupo_novo && n != "result" && calado.is_none() {
                    calado = Some(objeto.len());
                }
                grupo_novo = false;
                continue;
            }
            _ => {}
        }
        // Texto solto direto dentro do \object são dados, não documento.
        if calado.is_none() && !(objeto.last() == Some(&true) && matches!(x, Peca::Texto(_) | Peca::Byte(_) | Peca::Binario(_))) {
            s.extend(&b[i..fim]);
            // Garante a separação que o espaço comido dava.
            if matches!(x, Peca::Palavra(..)) && !s.ends_with(b" ") {
                s.push(b' ');
            }
        }
        grupo_novo = false;
    }
    s
}

// ------------------------------------------------------------ escrever

fn texto_rtf(s: &str, o: &mut String) {
    for c in s.chars() {
        match c {
            '\\' | '{' | '}' => {
                o.push('\\');
                o.push(c);
            }
            '\t' => *o += "\\tab ",
            '\n' => *o += "\\line ",
            ' '..='~' => o.push(c),
            '\0'..='\u{1F}' => {}
            _ => {
                for u in c.encode_utf16(&mut [0; 2]) {
                    let _ = write!(o, "\\u{}?", *u as i16);
                }
            }
        }
    }
}

#[derive(Default)]
struct Tabelas {
    fontes: Vec<Rc<str>>,
    cores: Vec<[u8; 3]>,
}
impl Tabelas {
    fn cor(&mut self, c: [u8; 3]) -> usize {
        let i = self.cores.iter().position(|x| *x == c).unwrap_or_else(|| {
            self.cores.push(c);
            self.cores.len() - 1
        });
        i + 1
    }
    fn fonte(&mut self, f: &Rc<str>) -> usize {
        self.fontes.iter().position(|x| x == f).unwrap_or_else(|| {
            self.fontes.push(f.clone());
            self.fontes.len() - 1
        })
    }
}

pub fn grava(d: &Doc) -> Vec<u8> {
    let mut t = Tabelas::default();
    t.fonte(&"Calibri".into());
    t.fonte(&"Symbol".into());
    let mut c = String::new();
    let ult = d.blocos.len().saturating_sub(1);
    for (i, b) in d.blocos.iter().enumerate() {
        match b {
            Bloco::Par(p) => {
                par(p, false, &mut t, &mut c);
                // Também no último: sem o \par, o editor do Windows perde o alinhamento e a quebra de
                // página dele quando só há uma imagem. Ele não cria um parágrafo a mais por isso.
                c += "\\par\n";
            }
            Bloco::Tabela(ls) => {
                for l in ls {
                    c += "\\trowd\\trgaph108\\trleft0";
                    let mut x = 0i32;
                    for cel in l {
                        x = x.saturating_add(cel.larg.clamp(200, 30_000));
                        for lado in ["t", "l", "b", "r"] {
                            let _ = write!(c, "\\clbrdr{lado}\\brdrs\\brdrw10");
                        }
                        let _ = write!(c, "\\cellx{x}");
                    }
                    c.push('\n');
                    for cel in l {
                        for (j, p) in cel.pars.iter().enumerate() {
                            if j > 0 {
                                c += "\\par\n";
                            }
                            par(p, true, &mut t, &mut c);
                        }
                        if cel.pars.is_empty() {
                            c += "\\pard\\intbl ";
                        }
                        c += "\\cell\n";
                    }
                    c += "\\row\n";
                }
                if i == ult {
                    c += "\\pard ";
                }
            }
        }
    }
    let mut o = String::from("{\\rtf1\\ansi\\ansicpg1252\\deff0\\uc1{\\fonttbl");
    for (i, f) in t.fontes.iter().enumerate() {
        let _ = write!(o, "{{\\f{i}\\fnil{} ", if &**f == "Symbol" || f.contains("Wingdings") { "\\fcharset2" } else { "\\fcharset0" });
        texto_rtf(&f.replace([';', '{', '}', '\\'], ""), &mut o);
        o += ";}";
    }
    o += "}{\\colortbl ;";
    for [r, g, b] in &t.cores {
        let _ = write!(o, "\\red{r}\\green{g}\\blue{b};");
    }
    o += "}\n";
    o += &papel_rtf(&d.papel);
    o += &c;
    o += "}\n";
    o.into_bytes()
}

fn papel_rtf(p: &Papel) -> String {
    let deitado = if p.w > p.h { "\\landscape" } else { "" };
    format!("\\paperw{}\\paperh{}\\margl{}\\margr{}\\margt{}\\margb{}{deitado}\n", p.w, p.h, p.esq, p.dir, p.cima, p.baixo)
}

fn par(p: &Paragrafo, celula: bool, t: &mut Tabelas, o: &mut String) {
    *o += "\\pard";
    if celula {
        *o += "\\intbl";
    }
    // Depois do \pard: antes dele, o editor do Windows zera a numeração.
    if let Some(l) = &p.lista {
        let marca = numero_txt(l);
        *o += "{\\pntext\\f";
        *o += if l.marca == Marca::Bolinha { "1\\'B7" } else { "0 " };
        if l.marca != Marca::Bolinha {
            *o += &marca;
        }
        *o += "\\tab}{\\*\\pn";
        let _ = match l.marca {
            Marca::Bolinha => write!(o, "\\pnlvlblt\\pnf1\\pnindent0{{\\pntxtb\\'B7}}}}"),
            m => {
                let m = match m {
                    Marca::Letra => "\\pnlcltr",
                    Marca::LetraGrande => "\\pnucltr",
                    Marca::Romano => "\\pnlcrm",
                    Marca::RomanoGrande => "\\pnucrm",
                    _ => "\\pndec",
                };
                write!(o, "\\pnlvlbody\\pnf0\\pnindent0\\pnstart{}{m}{{\\pntxta.}}}}", l.numero.max(1))
            }
        };
    }
    if p.nova_pagina {
        *o += "\\pagebb";
    }
    for (n, v) in [("li", p.esq), ("ri", p.dir), ("fi", p.primeira), ("sb", p.antes), ("sa", p.depois)] {
        if v != 0 {
            let _ = write!(o, "\\{n}{v}");
        }
    }
    let _ = match p.linha {
        Linha::Vezes(240) => Ok(()),
        Linha::Vezes(n) => write!(o, "\\sl{n}\\slmult1"),
        Linha::Minima(n) => write!(o, "\\sl{n}\\slmult0"),
        Linha::Exata(n) => write!(o, "\\sl-{n}\\slmult0"),
    };
    *o += match p.alinha {
        Alinha::Esquerda => "",
        Alinha::Centro => "\\qc",
        Alinha::Direita => "\\qr",
        Alinha::Justo => "\\qj",
    };
    for (x, k) in &p.tabs {
        *o += ["", "\\tqc", "\\tqr", "\\tqdec"][*k as usize & 3];
        let _ = write!(o, "\\tx{x}");
    }
    let mut antes = None;
    for i in &p.itens {
        match i {
            Item::Quebra => *o += "\\line ",
            Item::Imagem(i) => imagem(i, o),
            Item::Texto(l, s) => {
                if antes != Some(l) {
                    letra(l, t, o);
                    antes = Some(l);
                }
                match &l.link {
                    Some(u) => {
                        *o += "{\\field{\\*\\fldinst{HYPERLINK \"";
                        texto_rtf(&u.replace('"', "%22"), o);
                        *o += "\"}}{\\fldrslt{";
                        letra(l, t, o);
                        texto_rtf(s, o);
                        *o += "}}}";
                        antes = None;
                    }
                    None => texto_rtf(s, o),
                }
            }
        }
    }
    if p.itens.is_empty() {
        o.push(' ');
    }
}

fn letra(l: &Letra, t: &mut Tabelas, o: &mut String) {
    let _ = write!(o, "\\plain\\f{}\\fs{}", t.fonte(&l.fonte), l.tam);
    for (s, v) in [("\\b", l.negrito), ("\\i", l.italico), ("\\ul", l.sublinhado), ("\\strike", l.riscado), ("\\super", l.pos > 0), ("\\sub", l.pos < 0)] {
        if v {
            *o += s;
        }
    }
    if let Some(c) = l.cor {
        let _ = write!(o, "\\cf{}", t.cor(c));
    }
    if let Some(c) = l.realce {
        let _ = write!(o, "\\highlight{}", t.cor(c));
    }
    o.push(' ');
}

/// Um grupo `\pict` com PNG ou JPEG.
pub fn imagem(i: &Imagem, o: &mut String) {
    let (pw, ph) = medida_imagem(&i.b).unwrap_or((1, 1));
    // \picw e \pich em centésimos de milímetro, como o próprio Windows grava.
    let hi = |v: i32| (v as i64 * 2540 / 1440).clamp(1, 1_000_000);
    let _ = write!(
        o,
        "{{\\pict\\{}\\picw{}\\pich{}\\picwgoal{}\\pichgoal{} ",
        if i.jpeg { "jpegblip" } else { "pngblip" },
        if pw > 0 { hi(i.w) } else { 1 },
        if ph > 0 { hi(i.h) } else { 1 },
        i.w.max(1),
        i.h.max(1)
    );
    o.reserve(i.b.len() * 2 + i.b.len() / 40);
    for l in i.b.chunks(64) {
        for b in l {
            let _ = write!(o, "{b:02x}");
        }
        o.push('\n');
    }
    o.push('}');
}

/// Põe o tamanho do papel no RTF que o editor gravou (ele não guarda isso).
pub fn com_papel(b: &[u8], p: &Papel) -> Vec<u8> {
    let marca = b"\\viewkind";
    let i = b.windows(marca.len()).position(|j| j == marca).or_else(|| b.windows(5).position(|j| j == b"\\pard"));
    let Some(i) = i else { return b.to_vec() };
    let mut v = Vec::with_capacity(b.len() + 100);
    v.extend(&b[..i]);
    if !b[..i].windows(7).any(|j| j == b"\\paperw") {
        v.extend(papel_rtf(p).bytes());
    }
    v.extend(&b[i..]);
    v
}

pub fn papel(b: &[u8]) -> Papel {
    let mut p = Papel::default();
    for x in pecas(b) {
        let Peca::Palavra(n, Some(v)) = x else { continue };
        match n {
            "paperw" => p.w = v,
            "paperh" => p.h = v,
            "margl" => p.esq = v,
            "margr" => p.dir = v,
            "margt" => p.cima = v,
            "margb" => p.baixo = v,
            // As medidas valem para o documento todo e ficam no começo.
            "pard" => break,
            _ => {}
        }
    }
    p.conferido()
}

// ------------------------------------------------------------ ler

#[derive(Clone, Copy, PartialEq, Debug)]
enum Onde {
    Corpo,
    Fontes,
    Cores,
    Instrucao,
    Imagem,
    Pn,
    PnTexto,
    Nada,
}

#[derive(Clone)]
struct Est {
    onde: Onde,
    l: Letra,
    fonte: i32,
    /// Quantos caracteres pular depois de `\u`.
    uc: usize,
    par: Paragrafo,
    tabela: bool,
}

#[derive(Default)]
struct Campo {
    fundo: usize,
    instrucao: String,
}

struct Leitor {
    e: Est,
    pilha: Vec<Est>,
    fontes: HashMap<i32, (Rc<str>, u8)>,
    f_num: i32,
    f_nome: String,
    f_set: u8,
    cores: Vec<Option<[u8; 3]>>,
    cor: [i32; 3],
    cp: &'static Encoding,
    /// Bytes `\'xx` seguidos: letras de vários bytes só abrem juntas.
    bytes: Vec<u8>,
    alto: Option<u16>,
    pular: usize,
    campos: Vec<Campo>,
    img: Option<(Option<bool>, i32, i32, Vec<u8>, Option<u8>)>,
    pn: Option<Lista>,
    pn_novo: bool,
    contagem: Option<(Lista, i32)>,
    d: Doc,
    par: Paragrafo,
    linha: Vec<Celula>,
    celula: Vec<Paragrafo>,
    cellx: Vec<i32>,
    tab_tipo: u8,
    ilegiveis: usize,
}

fn pagina(set: u8, padrao: &'static Encoding) -> &'static Encoding {
    use encoding_rs::*;
    match set {
        128 => SHIFT_JIS,
        129 => EUC_KR,
        134 => GBK,
        136 => BIG5,
        161 => WINDOWS_1253,
        162 => WINDOWS_1254,
        163 => WINDOWS_1258,
        177 => WINDOWS_1255,
        178 => WINDOWS_1256,
        186 => WINDOWS_1257,
        204 => WINDOWS_1251,
        222 => WINDOWS_874,
        238 => WINDOWS_1250,
        _ => padrao,
    }
}

impl Leitor {
    fn poe(&mut self, s: &str) {
        match self.e.onde {
            Onde::Corpo => {
                let mut l = self.e.l.clone();
                l.fonte = self.fontes.get(&self.e.fonte).map_or_else(|| "Calibri".into(), |f| f.0.clone());
                l.link = self.campos.last().and_then(|c| link(&c.instrucao));
                if let Some(Item::Texto(l2, t)) = self.par.itens.last_mut()
                    && *l2 == l
                {
                    t.push_str(s);
                } else {
                    self.par.itens.push(Item::Texto(l, s.into()));
                }
            }
            Onde::Fontes => {
                for c in s.chars() {
                    if c == ';' {
                        let n = std::mem::take(&mut self.f_nome);
                        self.fontes.insert(self.f_num, (n.trim().into(), self.f_set));
                    } else if self.f_nome.len() < 200 {
                        self.f_nome.push(c);
                    }
                }
            }
            Onde::Cores => {
                for _ in s.matches(';') {
                    let c = self.cor;
                    self.cores.push((c[0] >= 0).then(|| c.map(|v| v.clamp(0, 255) as u8)));
                    self.cor = [-1; 3];
                }
            }
            Onde::Instrucao => {
                if let Some(c) = self.campos.last_mut()
                    && c.instrucao.len() < 10_000
                {
                    c.instrucao.push_str(s);
                }
            }
            Onde::Imagem => {
                if let Some((.., v, meio)) = &mut self.img {
                    for c in s.chars().filter_map(|c| c.to_digit(16)) {
                        match meio.take() {
                            Some(a) => v.push(a << 4 | c as u8),
                            None => *meio = Some(c as u8),
                        }
                    }
                }
            }
            Onde::Pn | Onde::PnTexto | Onde::Nada => {}
        }
    }

    fn descarrega(&mut self) {
        if self.bytes.is_empty() {
            return;
        }
        let b = std::mem::take(&mut self.bytes);
        let set = if self.e.onde == Onde::Fontes { self.f_set } else { self.fontes.get(&self.e.fonte).map_or(0, |f| f.1) };
        let s = if set == 2 {
            // Fontes de símbolo: o Windows usa a faixa particular do Unicode.
            b.iter().map(|b| char::from_u32(0xF000 + *b as u32).unwrap_or(' ')).collect()
        } else {
            pagina(set, self.cp).decode_without_bom_handling(&b).0.into_owned()
        };
        self.poe(&s);
    }

    fn fim_par(&mut self) {
        self.pn_novo = false;
        let mut p = std::mem::take(&mut self.par);
        let itens = std::mem::take(&mut p.itens);
        p = self.e.par.clone();
        p.itens = itens;
        p.enxuga();
        p.lista = self.pn.map(|l| {
            // O editor repete o número inicial em todos os itens; a contagem é nossa.
            let numero = match self.contagem {
                Some((a, esq)) if a.marca == l.marca && esq == p.esq => a.numero + 1,
                _ => l.numero,
            };
            let l = Lista { numero, ..l };
            self.contagem = Some((l, p.esq));
            l
        });
        if p.lista.is_none() {
            self.contagem = None;
        }
        if self.e.tabela {
            self.celula.push(p);
        } else {
            self.fecha_tabela_solta();
            self.d.blocos.push(Bloco::Par(p));
        }
    }

    /// Células sem `\row` no fim do arquivo não podem sumir.
    fn fecha_tabela_solta(&mut self) {
        if !self.celula.is_empty() {
            let pars = std::mem::take(&mut self.celula);
            self.linha.push(Celula { larg: 2000, pars });
        }
        if !self.linha.is_empty() {
            self.fim_linha();
        }
    }

    fn fim_linha(&mut self) {
        let mut l = std::mem::take(&mut self.linha);
        let mut x = 0;
        for (c, dir) in l.iter_mut().zip(&self.cellx) {
            c.larg = dir.saturating_sub(x).clamp(200, 30_000);
            x = *dir;
        }
        if l.is_empty() {
            return;
        }
        match self.d.blocos.last_mut() {
            Some(Bloco::Tabela(t)) => t.push(l),
            _ => self.d.blocos.push(Bloco::Tabela(vec![l])),
        }
    }

    fn palavra(&mut self, n: &str, v: Option<i32>) {
        use Onde::*;
        let liga = v != Some(0);
        let num = v.unwrap_or(0);
        if self.e.onde == Nada {
            return;
        }
        // Destinos.
        match n {
            "fonttbl" => return self.e.onde = Fontes,
            "colortbl" => {
                self.cor = [-1; 3];
                return self.e.onde = Cores;
            }
            "fldinst" => return self.e.onde = Instrucao,
            "fldrslt" => return self.e.onde = Corpo,
            "field" => {
                if self.campos.len() < FUNDO {
                    self.campos.push(Campo { fundo: self.pilha.len(), instrucao: String::new() });
                }
                return;
            }
            "pict" => {
                self.img = Some((None, 0, 0, vec![], None));
                return self.e.onde = Imagem;
            }
            "pntext" | "listtext" => return self.e.onde = PnTexto,
            "pn" => {
                self.pn = Some(Lista { marca: Marca::Bolinha, numero: 1 });
                self.pn_novo = true;
                return self.e.onde = Pn;
            }
            "pntxtb" | "pntxta" => return self.e.onde = PnTexto,
            "stylesheet" | "info" | "generator" | "listtable" | "listoverridetable" | "header" | "headerl" | "headerr" | "headerf" | "footer"
            | "footerl" | "footerr" | "footerf" | "footnote" | "annotation" | "themedata" | "nonshppict" | "objdata" | "revtbl" | "rsidtbl"
            | "xmlnstbl" | "picprop" | "bkmkstart" | "bkmkend" | "falt" | "panose" | "fontemb" | "sp" | "filetbl" | "nonesttables" => {
                return self.e.onde = Nada;
            }
            _ => {}
        }
        match self.e.onde {
            Fontes => match n {
                "f" => {
                    self.f_num = num;
                    self.f_set = 0;
                }
                "fcharset" => self.f_set = num.clamp(0, 255) as u8,
                _ => {}
            },
            Cores => {
                let i = match n {
                    "red" => 0,
                    "green" => 1,
                    "blue" => 2,
                    _ => return,
                };
                self.cor = self.cor.map(|c| c.max(0));
                self.cor[i] = num;
            }
            Imagem => {
                if let Some((tipo, w, h, ..)) = &mut self.img {
                    match n {
                        "pngblip" => *tipo = Some(false),
                        "jpegblip" => *tipo = Some(true),
                        "picwgoal" => *w = num,
                        "pichgoal" => *h = num,
                        _ => {}
                    }
                }
            }
            Pn => {
                if let Some(l) = &mut self.pn {
                    match n {
                        "pnlvlblt" => l.marca = Marca::Bolinha,
                        "pndec" => l.marca = Marca::Numero,
                        "pnlcltr" => l.marca = Marca::Letra,
                        "pnucltr" => l.marca = Marca::LetraGrande,
                        "pnlcrm" => l.marca = Marca::Romano,
                        "pnucrm" => l.marca = Marca::RomanoGrande,
                        "pnstart" => l.numero = num.clamp(1, 30_000) as u32,
                        _ => {}
                    }
                }
            }
            _ => self.formato(n, liga, num),
        }
    }

    fn formato(&mut self, n: &str, liga: bool, num: i32) {
        let med = num.clamp(-30_000, 30_000);
        let cor = |s: &Self| usize::try_from(num).ok().and_then(|i| s.cores.get(i).copied().flatten());
        let l = &mut self.e.l;
        let p = &mut self.e.par;
        match n {
            "ansicpg" => {
                let nome = format!("windows-{num}");
                self.cp = match num {
                    932 => encoding_rs::SHIFT_JIS,
                    936 => encoding_rs::GBK,
                    949 => encoding_rs::EUC_KR,
                    950 => encoding_rs::BIG5,
                    65001 => encoding_rs::UTF_8,
                    _ => Encoding::for_label(nome.as_bytes()).unwrap_or(encoding_rs::WINDOWS_1252),
                };
            }
            "deff" => self.e.fonte = num,
            "f" => self.e.fonte = num,
            "fs" => l.tam = num.clamp(2, 3276) as u32,
            "b" => l.negrito = liga,
            "i" => l.italico = liga,
            "ul" | "uldb" | "uld" | "uldash" | "ulth" | "ulwave" | "uldashd" | "uldashdd" | "ulw" | "ulhair" => l.sublinhado = liga,
            "ulnone" => l.sublinhado = false,
            "strike" | "striked" => l.riscado = liga,
            "super" => l.pos = liga as i8,
            "sub" => l.pos = -(liga as i8),
            "nosupersub" => l.pos = 0,
            "up" => l.pos = (num > 0) as i8,
            "dn" => l.pos = -((num > 0) as i8),
            "cf" => {
                let c = cor(self);
                self.e.l.cor = c;
            }
            "highlight" | "cb" | "chcbpat" => {
                let c = cor(self);
                self.e.l.realce = c;
            }
            "plain" => {
                self.e.l = Letra { tam: 24, ..Default::default() };
                self.e.fonte = 0;
            }
            "uc" => self.e.uc = num.clamp(0, 10) as usize,
            "pard" => {
                self.e.par = Paragrafo::default();
                self.e.tabela = false;
                // Um \pn que veio logo antes é deste parágrafo.
                if !self.pn_novo {
                    self.pn = None;
                }
                self.tab_tipo = 0;
            }
            "li" => p.esq = med,
            "ri" => p.dir = med,
            "fi" => p.primeira = med,
            "sb" => p.antes = med.max(0),
            "sa" => p.depois = med.max(0),
            "sl" => {
                p.linha = match med {
                    0 => Linha::Vezes(240),
                    m if m < 0 => Linha::Exata(-m),
                    m => Linha::Minima(m),
                }
            }
            "slmult" => {
                if let (true, Linha::Minima(m)) = (num == 1, p.linha) {
                    p.linha = Linha::Vezes(m);
                }
            }
            "ql" => p.alinha = Alinha::Esquerda,
            "qc" => p.alinha = Alinha::Centro,
            "qr" => p.alinha = Alinha::Direita,
            "qj" => p.alinha = Alinha::Justo,
            "pagebb" => p.nova_pagina = liga,
            "tqc" => self.tab_tipo = 1,
            "tqr" => self.tab_tipo = 2,
            "tqdec" => self.tab_tipo = 3,
            "tx" => {
                if p.tabs.len() < 64 {
                    p.tabs.push((med, self.tab_tipo));
                }
                self.tab_tipo = 0;
            }
            "intbl" => self.e.tabela = liga,
            "trowd" => self.cellx.clear(),
            "cellx" => {
                if self.cellx.len() < 200 {
                    self.cellx.push(num.clamp(0, 60_000));
                }
            }
            "par" | "sect" => self.fim_par(),
            "cell" | "nestcell" => {
                self.e.tabela = true;
                self.fim_par();
                let pars = std::mem::take(&mut self.celula);
                self.linha.push(Celula { larg: 2000, pars });
            }
            "row" | "nestrow" => self.fim_linha(),
            "line" => self.item(Item::Quebra),
            "page" => {
                if !self.par.itens.is_empty() {
                    self.fim_par();
                }
                self.e.par.nova_pagina = true;
            }
            "tab" => self.poe("\t"),
            "emdash" => self.poe("—"),
            "endash" => self.poe("–"),
            "lquote" => self.poe("‘"),
            "rquote" => self.poe("’"),
            "ldblquote" => self.poe("“"),
            "rdblquote" => self.poe("”"),
            "bullet" => self.poe("•"),
            "emspace" => self.poe("\u{2003}"),
            "enspace" => self.poe("\u{2002}"),
            _ => {}
        }
    }

    fn item(&mut self, i: Item) {
        if self.e.onde == Onde::Corpo {
            self.par.itens.push(i);
        }
    }

    fn fim_imagem(&mut self) {
        let Some((_, w, h, b, _)) = self.img.take() else { return };
        // Se o Windows guardou a figura como metarquivo, os pontos estão lá dentro.
        let achada = normaliza_imagem(&b).or_else(|| dib_de_wmf(&b).and_then(|b| normaliza_imagem(&b)));
        let Some((b, jpeg)) = achada else {
            self.ilegiveis += 1;
            return;
        };
        let (pw, ph) = medida_imagem(&b).unwrap_or((96, 96));
        let med = |v: i32, p: u32| if v > 0 { v.min(60_000) } else { (p as i64 * 15).clamp(15, 60_000) as i32 };
        self.par.itens.push(Item::Imagem(Imagem { w: med(w, pw), h: med(h, ph), b, jpeg }));
    }
}

fn link(instrucao: &str) -> Option<Rc<str>> {
    let r = instrucao.trim().strip_prefix("HYPERLINK")?.trim_start();
    let u = match r.strip_prefix('"') {
        Some(r) => r.split('"').next()?,
        None => r.split_whitespace().next()?,
    };
    (!u.is_empty()).then(|| u.into())
}

/// Procura num WMF o registro que desenha um bitmap e devolve um BMP inteiro.
fn dib_de_wmf(b: &[u8]) -> Option<Vec<u8>> {
    let u16_em = |p: usize| Some(u16::from_le_bytes(b.get(p..p + 2)?.try_into().ok()?));
    let u32_em = |p: usize| Some(u32::from_le_bytes(b.get(p..p + 4)?.try_into().ok()?));
    let mut p = if b.starts_with(&[0xD7, 0xCD, 0xC6, 0x9A]) { 22 } else { 0 };
    p += u16_em(p + 2)? as usize * 2;
    loop {
        let (n, f) = (u32_em(p)? as usize, u16_em(p + 4)?);
        if n < 3 || f == 0 {
            return None;
        }
        // META_STRETCHDIB, META_DIBSTRETCHBLT, META_DIBBITBLT
        let cab = match f {
            0x0F43 => 28,
            0x0B41 => 26,
            0x0940 => 22,
            _ => 0,
        };
        let fim = p.checked_add(n.checked_mul(2)?)?;
        if cab > 0 && n * 2 > cab + 40 {
            let d = b.get(p + cab..fim)?;
            let (tam, bits) = (u32::from_le_bytes(d.get(..4)?.try_into().ok()?), u16::from_le_bytes(d.get(14..16)?.try_into().ok()?));
            let comp = u32::from_le_bytes(d.get(16..20)?.try_into().ok()?);
            let usadas = u32::from_le_bytes(d.get(32..36)?.try_into().ok()?);
            if !(40..=200).contains(&tam) {
                return None;
            }
            let paleta = match (bits, usadas) {
                (1..=8, 0) => 1u32 << bits,
                (_, n) => n.min(256),
            };
            let mascaras = if tam == 40 && comp == 3 { 12 } else { 0 };
            let mut v = b"BM".to_vec();
            v.extend((14 + d.len() as u32).to_le_bytes());
            v.extend([0; 4]);
            v.extend((14 + tam + paleta * 4 + mascaras).to_le_bytes());
            v.extend(d);
            return Some(v);
        }
        p = fim;
    }
}

/// Lê RTF. O segundo valor é quantas figuras não deu para entender.
pub fn ler(b: &[u8]) -> Result<(Doc, usize), String> {
    if !parece_rtf(b) {
        return Err("O arquivo não é um documento RTF.".into());
    }
    let corpo = Est { onde: Onde::Corpo, l: Letra { tam: 24, ..Default::default() }, fonte: 0, uc: 1, par: Paragrafo::default(), tabela: false };
    let mut s = Leitor {
        e: corpo,
        pilha: vec![],
        fontes: HashMap::new(),
        f_num: 0,
        f_nome: String::new(),
        f_set: 0,
        cores: vec![],
        cor: [-1; 3],
        cp: encoding_rs::WINDOWS_1252,
        bytes: vec![],
        alto: None,
        pular: 0,
        campos: vec![],
        img: None,
        pn: None,
        pn_novo: false,
        contagem: None,
        d: Doc { papel: papel(b), blocos: vec![] },
        par: Paragrafo::default(),
        linha: vec![],
        celula: vec![],
        cellx: vec![],
        tab_tipo: 0,
        ilegiveis: 0,
    };
    let mut novo = false;
    let mut opcional = false;
    for x in pecas(b) {
        if !matches!(x, Peca::Byte(_)) {
            s.descarrega();
        }
        if !matches!(x, Peca::Palavra("u", _) | Peca::Byte(_) | Peca::Texto(_)) {
            s.alto = None;
        }
        match x {
            Peca::Abre => {
                if s.pilha.len() > FUNDO {
                    return Err("O documento tem grupos demais, um dentro do outro.".into());
                }
                s.pilha.push(s.e.clone());
                (novo, opcional, s.pular) = (true, false, 0);
                continue;
            }
            Peca::Fecha => {
                let Some(e) = s.pilha.pop() else { break };
                if s.e.onde == Onde::Imagem && e.onde != Onde::Imagem {
                    s.fim_imagem();
                }
                if s.campos.last().is_some_and(|c| s.pilha.len() < c.fundo) {
                    s.campos.pop();
                }
                // As propriedades do parágrafo valem até o próximo \pard, mesmo saindo do grupo.
                let (par, tabela, corpo) = (s.e.par.clone(), s.e.tabela, s.e.onde == Onde::Corpo);
                s.e = e;
                if corpo && s.e.onde == Onde::Corpo {
                    (s.e.par, s.e.tabela) = (par, tabela);
                }
                s.pular = 0;
                if s.pilha.is_empty() {
                    break;
                }
            }
            Peca::Palavra("u", Some(v)) => {
                let u = v as u16;
                let c = match (s.alto.take(), u) {
                    (_, 0xD800..=0xDBFF) => {
                        s.alto = Some(u);
                        None
                    }
                    (Some(a), 0xDC00..=0xDFFF) => char::decode_utf16([a, u]).next().and_then(Result::ok),
                    _ => char::from_u32(u as u32),
                };
                if let Some(c) = c {
                    s.poe(c.encode_utf8(&mut [0; 4]));
                }
                s.pular = s.e.uc;
            }
            Peca::Palavra(n, v) => {
                s.pular = 0;
                // Destino opcional que não conhecemos: o próprio formato manda ignorar.
                if opcional && !matches!(n, "fldinst" | "pn" | "shppict" | "pict") {
                    s.e.onde = Onde::Nada;
                }
                s.palavra(n, v);
            }
            Peca::Byte(v) => {
                if s.pular > 0 {
                    s.pular -= 1;
                } else {
                    s.bytes.push(v);
                }
            }
            Peca::Sinal(c) => {
                if c == b'*' && novo {
                    opcional = true;
                    continue;
                }
                match c {
                    b'\\' | b'{' | b'}' => {
                        if s.pular > 0 {
                            s.pular -= 1;
                        } else {
                            s.poe((c as char).encode_utf8(&mut [0; 4]));
                        }
                    }
                    b'~' => s.poe("\u{A0}"),
                    b'_' => s.poe("\u{2011}"),
                    b'-' => s.poe("\u{AD}"),
                    b'\r' | b'\n' => s.palavra("par", None),
                    b'\t' => s.poe("\t"),
                    _ => {}
                }
            }
            Peca::Texto(t) => {
                let n = s.pular.min(t.len());
                s.pular -= n;
                let t = &t[n..];
                if t.is_ascii() {
                    s.poe(std::str::from_utf8(t).unwrap_or(""));
                } else {
                    s.bytes.extend(t);
                }
            }
            Peca::Binario(v) => {
                if let (Onde::Imagem, Some((.., d, _))) = (s.e.onde, &mut s.img) {
                    d.extend(v);
                }
            }
        }
        (novo, opcional) = (false, false);
    }
    s.descarrega();
    // O editor sempre fecha com \par; sem ele, o último pedaço de texto ainda conta.
    if !s.par.itens.is_empty() {
        s.fim_par();
    }
    s.fecha_tabela_solta();
    if s.d.blocos.is_empty() {
        s.d.blocos.push(Bloco::Par(Paragrafo::default()));
    }
    Ok((s.d, s.ilegiveis))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn um(b: &[u8]) -> Vec<Paragrafo> {
        let mut v = vec![];
        ler(b).unwrap().0.cada_par(&mut |p| v.push(p.clone()));
        v
    }

    #[test]
    fn ida_e_volta() {
        let d = exemplo::completo();
        let r = grava(&d);
        assert!(r.is_ascii());
        let (v, ruins) = ler(&r).unwrap();
        assert_eq!(ruins, 0);
        assert_eq!(v.papel, d.papel);
        assert_eq!(v.blocos.len(), d.blocos.len());
        for (a, b) in v.blocos.iter().zip(&d.blocos) {
            assert_eq!(a, b);
        }
    }

    #[test]
    fn letras_de_outras_paginas() {
        let p = um(br"{\rtf1\ansi\ansicpg1252{\fonttbl{\f0 Arial;}{\f1\fcharset204 Arial Cyr;}{\f2\fcharset128 MS Mincho;}}\f0 a\'e7\'e3o \f1\'e6\'f3\f2\'8a\'bf\'8e\'9a\f0\u8364?\u-10179?\u-8704? fim\par}");
        assert_eq!(p[0].texto(), "ação жу漢字€😀 fim");
    }

    #[test]
    fn grupo_formato_e_campo() {
        let p = um(br#"{\rtf1{\fonttbl{\f0 Arial;}}{\colortbl ;\red255\green0\blue0;}\pard\qc a{\b b\cf1 c}d{\field{\*\fldinst{HYPERLINK "http://x.y"}}{\fldrslt{\ul z}}}{\*\naosei lixo}\par\pard e\par}"#);
        assert_eq!((p.len(), p[0].texto().as_str(), p[1].texto().as_str()), (2, "abcdz", "e"));
        assert_eq!((p[0].alinha, p[1].alinha), (Alinha::Centro, Alinha::Esquerda));
        let Item::Texto(l, t) = &p[0].itens[2] else { panic!() };
        assert_eq!((t.as_str(), l.negrito, l.cor), ("c", true, Some([255, 0, 0])));
        let Item::Texto(l, _) = &p[0].itens[4] else { panic!() };
        assert_eq!((l.link.as_deref(), l.sublinhado, l.negrito), (Some("http://x.y"), true, false));
    }

    #[test]
    fn lista_do_editor_conta_sozinha() {
        let p = um(br"{\rtf1{\fonttbl{\f0 A;}}{\pntext\f0 1.\tab}{\*\pn\pnlvlbody\pnf0\pnindent0\pnstart1\pndec{\pntxta.}}\pard\fi-360\li720 um\par{\pntext\f0 2.\tab}dois\par\pard tres\par}");
        assert_eq!(p.iter().map(|p| p.texto()).collect::<Vec<_>>(), ["um", "dois", "tres"]);
        assert_eq!(p.iter().map(|p| p.lista.map(|l| l.numero)).collect::<Vec<_>>(), [Some(1), Some(2), None]);
    }

    #[test]
    fn avisa_o_que_perde_e_tira_ole() {
        let r = br"{\rtf1{\stylesheet{\s0 Normal;}}{\header oi}{\object\objemb\objw1{\*\objclass Excel}{\*\objdata 0105AB}{\result{\pict\pngblip 89}}}antes{\*\bkmkstart x}depois\par}";
        let p = perdas(r);
        assert_eq!(p.len(), 4, "{p:?}");
        assert!(perdas(&grava(&exemplo::completo())).is_empty());
        let s = String::from_utf8(sem_objetos(r)).unwrap();
        assert!(!s.contains("obj") && !s.contains("0105AB") && !s.contains("Excel"), "{s}");
        assert!(s.contains("\\pngblip") && s.contains("antes") && s.contains("depois"), "{s}");
        assert_eq!(s.matches('{').count(), s.matches('}').count());
    }

    #[test]
    fn sem_objetos_nao_muda_o_resto() {
        let d = exemplo::completo();
        let r = grava(&d);
        assert_eq!(ler(&sem_objetos(&r)).unwrap().0, d);
    }

    #[test]
    fn papel_entra_no_rtf_do_editor() {
        let p = Papel { w: 12240, h: 15840, ..Default::default() };
        let r = com_papel(br"{\rtf1\ansi{\fonttbl{\f0 A;}}\viewkind4\uc1\pard oi\par}", &p);
        assert_eq!(papel(&r), p);
        assert_eq!(com_papel(&r, &Papel::default()), r, "não poe duas vezes");
        assert_eq!(ler(&r).unwrap().0.essencia(), "oi");
    }

    #[test]
    fn arquivo_estragado_nao_derruba() {
        let r = grava(&exemplo::completo());
        for i in (0..r.len()).step_by(3) {
            let _ = ler(&r[..i]);
            for t in [b'{', b'}', b'\\', 0xFF] {
                let mut m = r.clone();
                m[i] = t;
                let _ = ler(&m);
                let _ = perdas(&m);
                sem_objetos(&m);
            }
        }
        assert!(ler(&[b"{\\rtf1".as_slice(), &b"{".repeat(100_000)].concat()).is_err());
        assert!(ler(b"PK\x03\x04").is_err());
    }
}
