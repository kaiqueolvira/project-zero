//! Markdown leve, linha por linha. O texto do arquivo é sempre a verdade: aqui só se descobre o
//! que aparece (sem as marcas), de que posição do arquivo cada letra veio e como gravar de volta
//! uma linha que a pessoa formatou. Linhas que ninguém mexe ficam idênticas, byte a byte.

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

pub const NEGRITO: u8 = 1;
pub const ITALICO: u8 = 2;
pub const TACHADO: u8 = 4;
pub const CODIGO: u8 = 8;

/// Separador (invisível) entre as células de uma tabela no texto mostrado.
pub const CELULA: char = '\u{1f}';

/// Estilo de uma letra: marcas ligadas e o link (0 = nenhum; n = `links[n - 1]`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Est {
    pub f: u8,
    pub link: u16,
}

/// Uma letra mostrada e o pedaço da linha (bytes) de onde ela veio.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Car {
    pub c: char,
    pub ini: u32,
    pub fim: u32,
    pub e: Est,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Tipo {
    Par,
    Titulo(u8),
    Marcador,
    Numero,
    Tarefa(bool),
    Citacao,
    Regra,
    /// Linha ``` que abre ou fecha um bloco de código.
    Cerca,
    Codigo,
    TabCab,
    TabDelim,
    TabLin,
}

impl Tipo {
    pub fn tabela(self) -> bool {
        matches!(self, Tipo::TabCab | Tipo::TabDelim | Tipo::TabLin)
    }
    pub fn lista(self) -> bool {
        matches!(self, Tipo::Marcador | Tipo::Numero | Tipo::Tarefa(_))
    }
}

/// O que as linhas em volta dizem sobre uma linha.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Ctx {
    Normal,
    Cerca,
    Codigo,
    /// O número é a linha onde a tabela começa.
    TabCab(u32),
    TabDelim(u32),
    TabLin(u32),
}

#[derive(Clone, Debug)]
pub struct Linha {
    pub tipo: Tipo,
    /// Espaços antes do marcador (define o nível da lista).
    pub recuo: usize,
    /// Bytes do começo da linha que não aparecem (recuo + marcador).
    pub prefixo: usize,
    /// "1." nas listas numeradas.
    pub marca: String,
    pub cars: Vec<Car>,
    pub links: Vec<String>,
}

impl Linha {
    pub fn texto(&self) -> String {
        self.cars.iter().map(|c| c.c).collect()
    }
}

// ------------------------------------------------------------ contexto

fn cerca(l: &str) -> Option<(char, usize)> {
    let t = l.trim_start();
    let c = t.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let n = t.chars().take_while(|x| *x == c).count();
    (n >= 3 && l.len() - t.len() < 4 && !(c == '`' && t[n..].contains('`'))).then_some((c, n))
}

/// `|---|:--:|`: quantas colunas, ou `None`.
fn delimitador(l: &str) -> Option<usize> {
    if !l.contains('|') || !l.contains('-') || l.chars().any(|c| !matches!(c, '|' | '-' | ':' | ' ' | '\t')) {
        return None;
    }
    let c = celulas(l);
    c.iter().all(|r| l[r.clone()].trim_matches(':').chars().all(|x| x == '-') && l[r.clone()].contains('-')).then_some(c.len())
}

/// O trecho (sem espaços em volta) de cada célula de uma linha de tabela.
pub fn celulas(l: &str) -> Vec<std::ops::Range<usize>> {
    let b = l.as_bytes();
    let mut cortes = Vec::new();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\\' => i += 1,
            b'|' => cortes.push(i),
            _ => {}
        }
        i += 1;
    }
    let mut out = Vec::new();
    let mut a = 0;
    let fim = l.len();
    cortes.push(fim);
    let n = cortes.len();
    for (k, &z) in cortes.iter().enumerate() {
        let t = &l[a..z];
        let vazio = t.trim().is_empty();
        // A barra do começo e a do fim só enfeitam.
        if !(vazio && ((k == 0 && n > 1) || k == n - 1)) {
            let ini = if vazio { a + t.len().min(1) } else { a + t.len() - t.trim_start().len() };
            out.push(ini..if vazio { ini } else { a + t.trim_end().len() });
        }
        a = (z + 1).min(fim);
    }
    out
}

/// Contexto de cada linha do documento.
pub fn contextos<'a>(linhas: impl Iterator<Item = &'a str>) -> Vec<Ctx> {
    let ls: Vec<&str> = linhas.collect();
    let mut out = vec![Ctx::Normal; ls.len()];
    let mut dentro: Option<(char, usize)> = None;
    let mut i = 0;
    while i < ls.len() {
        let l = ls[i];
        let c = cerca(l);
        if let Some((ch, n)) = dentro {
            let fecha = c.is_some_and(|(x, m)| x == ch && m >= n) && l.trim().chars().all(|x| x == ch);
            out[i] = if fecha { Ctx::Cerca } else { Ctx::Codigo };
            if fecha {
                dentro = None;
            }
        } else if let Some(c) = c {
            dentro = Some(c);
            out[i] = Ctx::Cerca;
        } else if l.contains('|') && ls.get(i + 1).and_then(|d| delimitador(d)).is_some_and(|n| n == celulas(l).len()) {
            let t = i as u32;
            out[i] = Ctx::TabCab(t);
            out[i + 1] = Ctx::TabDelim(t);
            i += 2;
            while i < ls.len() && ls[i].contains('|') && cerca(ls[i]).is_none() {
                out[i] = Ctx::TabLin(t);
                i += 1;
            }
            continue;
        }
        i += 1;
    }
    out
}

// ------------------------------------------------------------ leitura

fn regra(t: &str) -> bool {
    let t = t.trim();
    ['-', '*', '_'].iter().any(|m| t.chars().filter(|c| c == m).count() >= 3 && t.chars().all(|c| c == *m || c == ' '))
}

/// Separa o começo da linha: (tipo, recuo, prefixo, marca).
fn prefixo(l: &str) -> (Tipo, usize, usize, String) {
    let t = l.trim_start_matches([' ', '\t']);
    let recuo = l.len() - t.len();
    let nada = (Tipo::Par, 0, 0, String::new());
    if regra(t) {
        return (Tipo::Regra, 0, 0, String::new());
    }
    let n = t.bytes().take_while(|b| *b == b'#').count();
    if (1..=6).contains(&n) && recuo < 4 && t[n..].starts_with(' ') {
        return (Tipo::Titulo(n as u8), recuo, recuo + n + 1, String::new());
    }
    if t.starts_with("> ") || t == ">" {
        return (Tipo::Citacao, recuo, recuo + t.len().min(2), String::new());
    }
    if ["- ", "* ", "+ "].iter().any(|m| t.starts_with(m)) {
        let r = &t[2..];
        for (m, v) in [("[ ] ", false), ("[x] ", true), ("[X] ", true)] {
            if r.starts_with(m) {
                return (Tipo::Tarefa(v), recuo, recuo + 6, String::new());
            }
        }
        return (Tipo::Marcador, recuo, recuo + 2, String::new());
    }
    let d = t.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=9).contains(&d) && (t[d..].starts_with(". ") || t[d..].starts_with(") ")) {
        return (Tipo::Numero, recuo, recuo + d + 2, t[..d + 1].to_string());
    }
    nada
}

fn crua(l: &str, base: usize, cars: &mut Vec<Car>, e: Est) {
    cars.extend(l.char_indices().map(|(i, c)| Car { c, ini: (base + i) as u32, fim: (base + i + c.len_utf8()) as u32, e }));
}

/// Lê um trecho de texto corrido (negrito, itálico, tachado, código, links).
fn corrido(src: &str, base: usize, cars: &mut Vec<Car>, links: &mut Vec<String>) {
    let corpo = src.trim_end();
    let rabo = corpo.len();
    if !corpo.bytes().any(|b| matches!(b, b'*' | b'_' | b'~' | b'`' | b'[' | b'\\' | b'&' | b'<' | b':')) {
        return crua(src, base, cars, Est::default());
    }
    let de = cars.len();
    // O ponto na frente impede que o começo vire título, lista, citação...
    let s = format!(".{corpo}");
    let mut e = Est::default();
    let mut imagem = 0;
    for (ev, r) in Parser::new_ext(&s, Options::ENABLE_STRIKETHROUGH).into_offset_iter() {
        if imagem > 0 && !matches!(ev, Event::Start(Tag::Image { .. }) | Event::End(TagEnd::Image)) {
            continue;
        }
        let bit = |t: u8| t;
        match ev {
            Event::Start(Tag::Emphasis) => e.f |= bit(ITALICO),
            Event::End(TagEnd::Emphasis) => e.f &= !ITALICO,
            Event::Start(Tag::Strong) => e.f |= bit(NEGRITO),
            Event::End(TagEnd::Strong) => e.f &= !NEGRITO,
            Event::Start(Tag::Strikethrough) => e.f |= bit(TACHADO),
            Event::End(TagEnd::Strikethrough) => e.f &= !TACHADO,
            Event::Start(Tag::Link { dest_url, .. }) => {
                links.push(dest_url.to_string());
                e.link = links.len() as u16;
            }
            Event::End(TagEnd::Link) => e.link = 0,
            Event::Start(Tag::Image { .. }) => {
                // Imagem aparece como está escrita: este editor não mostra figuras.
                if imagem == 0 {
                    crua(&s[r.clone()], base + r.start - 1, cars, e);
                }
                imagem += 1;
            }
            Event::End(TagEnd::Image) => imagem -= 1,
            Event::Text(t) => {
                let r = if r.start == 0 { 1..r.end } else { r };
                let t: &str = if t.starts_with('.') && r.start == 1 && t.len() == r.len() + 1 { &t[1..] } else { &t };
                if s[r.clone()] == *t {
                    crua(t, base + r.start - 1, cars, e);
                } else {
                    // Entidade (&amp;): a letra vale o trecho inteiro.
                    let (a, z) = ((base + r.start - 1) as u32, (base + r.end - 1) as u32);
                    for (k, c) in t.chars().enumerate() {
                        cars.push(Car { c, ini: if k == 0 { a } else { z }, fim: z, e });
                    }
                }
            }
            Event::Code(t) => {
                let dentro = &s[r.clone()];
                let n = dentro.bytes().take_while(|b| *b == b'`').count();
                let mio = &dentro[n..dentro.len() - n];
                let pula = mio.find(&*t).unwrap_or(0);
                let e = Est { f: e.f | CODIGO, link: e.link };
                if mio.get(pula..pula + t.len()) == Some(&*t) {
                    crua(&t, base + r.start - 1 + n + pula, cars, e);
                } else {
                    crua(mio, base + r.start - 1 + n, cars, e);
                }
            }
            Event::InlineHtml(_) | Event::Html(_) => crua(&s[r.clone()], base + r.start - 1, cars, e),
            _ => {}
        }
    }
    // `\*`: apagar a letra apaga a barra junto.
    let mut antes = base;
    for c in &mut cars[de..] {
        let a = c.ini as usize;
        if a > antes && src.as_bytes()[a - 1 - base] == b'\\' {
            c.ini -= 1;
        }
        antes = c.fim as usize;
    }
    soltos(&mut cars[de..], links);
    crua(&src[rabo..], base + rabo, cars, Est::default());
}

/// Endereços escritos sem marca (http://..., www., alguem@site) também são links.
fn soltos(cars: &mut [Car], links: &mut Vec<String>) {
    let mut i = 0;
    while i < cars.len() {
        if cars[i].c.is_whitespace() || (i > 0 && !cars[i - 1].c.is_whitespace() && cars[i - 1].c != '(') {
            i += 1;
            continue;
        }
        let mut z = i + cars[i..].iter().position(|c| c.c.is_whitespace() || matches!(c.c, '<' | '>' | '"')).unwrap_or(cars.len() - i);
        while z > i && matches!(cars[z - 1].c, '.' | ',' | ';' | ':' | '!' | '?' | ')') {
            z -= 1;
        }
        let ok = z > i && cars[i..z].iter().all(|c| c.e.link == 0 && c.e.f & CODIGO == 0);
        if ok {
            let p: String = cars[i..z].iter().map(|c| c.c).collect();
            if let Some(u) = endereco(&p) {
                links.push(u);
                for c in &mut cars[i..z] {
                    c.e.link = links.len() as u16;
                }
            }
        }
        i = z.max(i + 1);
    }
}

fn endereco(p: &str) -> Option<String> {
    let b = p.to_ascii_lowercase();
    let h = b.strip_prefix("https://").or(b.strip_prefix("http://"));
    (h.is_some_and(|r| r.len() > 1 && r.starts_with(|c: char| c.is_alphanumeric()))).then(|| p.to_string())
}

/// Só estes endereços abrem por clique (nada de arquivo, script ou programa).
pub fn link_seguro(u: &str) -> bool {
    let b = u.trim().to_ascii_lowercase();
    (b.starts_with("https://") || b.starts_with("http://") || b.starts_with("mailto:")) && !b.chars().any(|c| c.is_control())
}

pub fn le(l: &str, ctx: Ctx) -> Linha {
    let mut out = Linha { tipo: Tipo::Par, recuo: 0, prefixo: 0, marca: String::new(), cars: Vec::with_capacity(l.len()), links: Vec::new() };
    match ctx {
        Ctx::Cerca | Ctx::Codigo => {
            out.tipo = if ctx == Ctx::Cerca { Tipo::Cerca } else { Tipo::Codigo };
            crua(l, 0, &mut out.cars, Est::default());
        }
        Ctx::TabDelim(_) => out.tipo = Tipo::TabDelim,
        Ctx::TabCab(_) | Ctx::TabLin(_) => {
            out.tipo = if matches!(ctx, Ctx::TabCab(_)) { Tipo::TabCab } else { Tipo::TabLin };
            let cs = celulas(l);
            for (k, r) in cs.iter().enumerate() {
                if k > 0 {
                    out.cars.push(Car { c: CELULA, ini: cs[k - 1].end as u32, fim: r.start as u32, e: Est::default() });
                } else {
                    out.prefixo = r.start;
                }
                corrido(&l[r.clone()], r.start, &mut out.cars, &mut out.links);
            }
        }
        Ctx::Normal => {
            (out.tipo, out.recuo, out.prefixo, out.marca) = prefixo(l);
            if out.tipo != Tipo::Regra {
                let p = out.prefixo;
                corrido(&l[p..], p, &mut out.cars, &mut out.links);
            }
        }
    }
    out
}

// ------------------------------------------------------------ gravação

fn marca_de(b: u8, alternativa: bool) -> &'static str {
    match b {
        NEGRITO => "**",
        ITALICO if alternativa => "_",
        ITALICO => "*",
        _ => "~~",
    }
}

fn escapa(cs: &[(char, Est)], i: usize, em_tabela: bool) -> bool {
    let c = cs[i].0;
    let ant = i.checked_sub(1).map(|k| cs[k].0);
    let pro = cs.get(i + 1).map(|x| x.0);
    let branco = |x: Option<char>| x.is_none_or(char::is_whitespace);
    let letra = |x: Option<char>| x.is_some_and(char::is_alphanumeric);
    match c {
        '`' => true,
        '*' => !(branco(ant) && branco(pro)),
        '_' => !(letra(ant) && letra(pro)) && !(branco(ant) && branco(pro)),
        '~' => ant == Some('~') || pro == Some('~') || !branco(pro),
        '\\' => pro.is_none_or(|p| p.is_ascii_punctuation()) || cs.get(i + 1).is_some_and(|n| n.1 != cs[i].1),
        '[' | ']' => cs[i].1.link != 0 || cs[i..].iter().any(|x| x.0 == '(' || x.1.link != 0) || c == '[',
        '<' => pro.is_some_and(|p| p.is_ascii_alphabetic() || matches!(p, '/' | '!' | '?')),
        '&' => letra(pro) || pro == Some('#'),
        '!' => cs.get(i + 1).is_some_and(|n| n.1.link != 0 || n.0 == '['),
        '|' => em_tabela,
        _ => false,
    }
}

fn grava(cs: &[(char, Est)], links: &[String], em_tabela: bool, alt: bool) -> String {
    let mut cs = cs.to_vec();
    // Marca não pode encostar em espaço: espaços das pontas ficam de fora.
    for b in [NEGRITO, ITALICO, TACHADO] {
        let mut i = 0;
        while i < cs.len() {
            if cs[i].1.f & b == 0 {
                i += 1;
                continue;
            }
            let z = cs[i..].iter().position(|c| c.1.f & b == 0).map_or(cs.len(), |k| i + k);
            for k in (i..z).take_while(|k| cs[*k].0.is_whitespace()).collect::<Vec<_>>() {
                cs[k].1.f &= !b;
            }
            for k in (i..z).rev().take_while(|k| cs[*k].0.is_whitespace()).collect::<Vec<_>>() {
                cs[k].1.f &= !b;
            }
            i = z;
        }
    }
    let mut out = String::new();
    let mut pilha: Vec<u8> = Vec::new();
    let mut link = 0u16;
    let mut i = 0;
    let fecha = |out: &mut String, pilha: &mut Vec<u8>, f: u8| {
        while pilha.iter().any(|b| f & b == 0) {
            out.push_str(marca_de(pilha.pop().unwrap(), alt));
        }
    };
    while i < cs.len() {
        let (c, e) = cs[i];
        if e.link != link {
            fecha(&mut out, &mut pilha, 0);
            if link != 0 {
                out.push_str(&fim_link(links, link));
            }
            if e.link != 0 {
                out.push('[');
            }
            link = e.link;
        }
        fecha(&mut out, &mut pilha, e.f);
        let ate = |b: u8| cs[i..].iter().take_while(|x| x.1.f & b != 0 && x.1.link == e.link).count();
        let mut abre: Vec<u8> = [NEGRITO, ITALICO, TACHADO].into_iter().filter(|b| e.f & b != 0 && !pilha.contains(b)).collect();
        abre.sort_by_key(|b| std::cmp::Reverse(ate(*b)));
        for b in abre {
            out.push_str(marca_de(b, alt));
            pilha.push(b);
        }
        if e.f & CODIGO != 0 {
            let n = cs[i..].iter().take_while(|x| x.1 == e).count();
            let t: String = cs[i..i + n].iter().map(|x| x.0).collect();
            let mut maior = 0;
            let mut seq = 0;
            for x in t.chars() {
                seq = if x == '`' { seq + 1 } else { 0 };
                maior = maior.max(seq);
            }
            let aspas = "`".repeat(maior + 1);
            let folga = if t.starts_with('`') || t.ends_with('`') || (t.starts_with(' ') && t.ends_with(' ') && !t.trim().is_empty()) { " " } else { "" };
            let t = if em_tabela { t.replace('|', "\\|") } else { t };
            out.push_str(&format!("{aspas}{folga}{t}{folga}{aspas}"));
            i += n;
            continue;
        }
        if escapa(&cs, i, em_tabela) {
            out.push('\\');
        }
        out.push(c);
        i += 1;
    }
    fecha(&mut out, &mut pilha, 0);
    if link != 0 {
        out.push_str(&fim_link(links, link));
    }
    out
}

fn fim_link(links: &[String], n: u16) -> String {
    let u = links.get(n as usize - 1).cloned().unwrap_or_default();
    if u.is_empty() || u.contains([' ', '(', ')', '<', '>']) { format!("](<{}>)", u.replace(['<', '>'], "")) } else { format!("]({u})") }
}

/// Um link escrito por extenso (texto igual ao endereço) volta sem colchetes.
fn solta_iguais(cs: &mut [(char, Est)], links: &[String]) {
    let mut i = 0;
    while i < cs.len() {
        let l = cs[i].1.link;
        let n = cs[i..].iter().take_while(|x| x.1.link == l).count();
        if l != 0 {
            let t: String = cs[i..i + n].iter().map(|x| x.0).collect();
            let livre = |c: Option<&(char, Est)>| c.is_none_or(|c| c.0.is_whitespace());
            if links.get(l as usize - 1).is_some_and(|u| *u == t) && endereco(&t).is_some() && livre(cs.get(i + n)) && (i == 0 || livre(cs.get(i - 1))) {
                cs[i..i + n].iter_mut().for_each(|x| x.1.link = 0);
            }
        }
        i += n;
    }
}

fn mesmo(cars: &[Car], links: &[String], cs: &[(char, Est)], l2: &[String]) -> bool {
    cars.len() == cs.len()
        && cars.iter().zip(cs).all(|(a, b)| {
            let url = |n: u16, l: &[String]| (n != 0).then(|| l.get(n as usize - 1).cloned().unwrap_or_default());
            a.c == b.0 && (a.e.f == b.1.f || a.c.is_whitespace()) && (url(a.e.link, links) == url(b.1.link, l2) || a.c.is_whitespace())
        })
}

/// Texto corrido formatado → Markdown, conferido lendo de volta. Nunca perde letra: se a
/// formatação não couber em Markdown, sai sem ela.
pub fn escreve(cs: &[(char, Est)], links: &[String], em_tabela: bool) -> String {
    let mut v = cs.to_vec();
    solta_iguais(&mut v, links);
    for alt in [false, true] {
        let s = grava(&v, links, em_tabela, alt);
        let (mut c, mut l) = (Vec::new(), Vec::new());
        corrido(&s, 0, &mut c, &mut l);
        if mesmo(&c, &l, cs, links) {
            return s;
        }
    }
    let limpo: Vec<(char, Est)> = v.iter().map(|x| (x.0, Est::default())).collect();
    grava(&limpo, links, em_tabela, false)
}

/// Grava uma linha inteira a partir das letras (as de tabela trazem [`CELULA`] entre células).
pub fn escreve_linha(tipo: Tipo, prefixo: &str, cs: &[(char, Est)], links: &[String]) -> String {
    match tipo {
        Tipo::TabCab | Tipo::TabLin => {
            let mut s = String::from("|");
            for c in cs.split(|c| c.0 == CELULA) {
                s.push_str(&format!(" {} |", escreve(c, links, true)));
            }
            s
        }
        Tipo::Codigo | Tipo::Cerca | Tipo::Regra | Tipo::TabDelim => format!("{prefixo}{}", cs.iter().map(|c| c.0).collect::<String>()),
        _ => {
            let corpo = escreve(cs, links, false);
            let s = format!("{prefixo}{corpo}");
            if tipo == Tipo::Par && self::prefixo(&s).0 != Tipo::Par {
                // "1. " digitado como texto comum não pode virar lista ao gravar.
                let d = corpo.bytes().take_while(u8::is_ascii_digit).count();
                return format!("{prefixo}{}\\{}", &corpo[..d], &corpo[d..]);
            }
            s
        }
    }
}

/// Tira toda a formatação de uma linha: sobram as letras.
pub fn limpa(l: &str, ctx: Ctx) -> String {
    let v = le(l, ctx);
    match v.tipo {
        Tipo::Regra | Tipo::Cerca | Tipo::TabDelim => String::new(),
        Tipo::TabCab | Tipo::TabLin => v.texto().replace(CELULA, "\t"),
        _ => v.texto(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ve(l: &str) -> (String, Vec<u8>) {
        let v = le(l, Ctx::Normal);
        (v.texto(), v.cars.iter().map(|c| c.e.f).collect())
    }

    #[test]
    fn marcas_somem_e_o_estilo_fica() {
        assert_eq!(ve("a **b** *c*"), ("a b c".into(), vec![0, 0, 1, 0, 2]));
        assert_eq!(ve("***x*** ~~y~~ `z`"), ("x y z".into(), vec![3, 0, 4, 0, 8]));
        assert_eq!(ve("5 * 3 * 2").0, "5 * 3 * 2");
        assert_eq!(ve(r"\*nada\*"), ("*nada*".into(), vec![0; 6]));
        assert_eq!(ve("AT&amp;T").0, "AT&T");
        assert_eq!(ve("termina com espaço  ").0, "termina com espaço  ");
        assert_eq!(ve("<b>x</b> ![foto](a.png)").0, "<b>x</b> ![foto](a.png)");
    }

    #[test]
    fn origem_de_cada_letra() {
        let v = le("a **é** b", Ctx::Normal);
        let o: Vec<_> = v.cars.iter().map(|c| (c.ini, c.fim)).collect();
        assert_eq!(o, vec![(0, 1), (1, 2), (4, 6), (8, 9), (9, 10)]);
        let v = le(r"\*x", Ctx::Normal);
        assert_eq!((v.cars[0].ini, v.cars[0].fim), (0, 2));
    }

    #[test]
    fn blocos() {
        let t = |l| le(l, Ctx::Normal).tipo;
        assert_eq!(t("## Oi"), Tipo::Titulo(2));
        assert_eq!(t("#semespaco"), Tipo::Par);
        assert_eq!(t("- a"), Tipo::Marcador);
        assert_eq!(t("  12. a"), Tipo::Numero);
        assert_eq!(t("- [x] feito"), Tipo::Tarefa(true));
        assert_eq!(t("> cit"), Tipo::Citacao);
        assert_eq!(t("---"), Tipo::Regra);
        assert_eq!(le("  - a", Ctx::Normal).recuo, 2);
    }

    #[test]
    fn links_e_enderecos() {
        let v = le("ver [site](https://a.com) e http://b.com/x.", Ctx::Normal);
        assert_eq!(v.texto(), "ver site e http://b.com/x.");
        assert_eq!(v.links, vec!["https://a.com", "http://b.com/x"]);
        assert_eq!(v.cars.last().unwrap().e.link, 0);
        assert!(link_seguro("https://a.com") && !link_seguro("file:///c:/x.exe") && !link_seguro("javascript:1") && !link_seguro("C:\\x.exe"));
    }

    #[test]
    fn tabela_e_codigo() {
        let t = "x\n| a | b |\n|---|:-:|\n| 1 | **2** |\n\n```rust\n# não é título\n```\nfim";
        let c = contextos(t.split('\n'));
        assert_eq!(c, vec![Ctx::Normal, Ctx::TabCab(1), Ctx::TabDelim(1), Ctx::TabLin(1), Ctx::Normal, Ctx::Cerca, Ctx::Codigo, Ctx::Cerca, Ctx::Normal]);
        let v = le("| 1 | **2** |", c[3]);
        assert_eq!(v.texto(), format!("1{CELULA}2"));
        assert_eq!(v.cars[2].e.f, NEGRITO);
        assert_eq!(celulas("|  | b |").len(), 2);
        assert_eq!(celulas(r"a \| b | c").len(), 2);
    }

    #[test]
    fn grava_e_le_de_volta() {
        // Sequência fixa de combinações: letras e estilos variados.
        let letras: Vec<char> = "ab c*_`[]()!\\~é1.#<&".chars().collect();
        let mut x: u32 = 7;
        let mut r = |n: usize| {
            x = x.wrapping_mul(1103515245).wrapping_add(12345);
            (x >> 16) as usize % n
        };
        let mut perdeu = 0;
        for _ in 0..4000 {
            let mut cs = Vec::new();
            let mut e = Est::default();
            for _ in 0..r(14) + 1 {
                if r(4) == 0 {
                    e.f = [0, 1, 2, 3, 4, 8, 5][r(7)];
                }
                cs.push((letras[r(letras.len())], e));
            }
            // Espaço no fim da linha com código/marca não tem como ser representado igual.
            while cs.last().is_some_and(|c| c.0 == ' ') {
                cs.pop();
            }
            if cs.is_empty() {
                continue;
            }
            let s = escreve(&cs, &[], false);
            let v = {
                let (mut c, mut l) = (Vec::new(), Vec::new());
                corrido(&s, 0, &mut c, &mut l);
                c
            };
            let quer: String = cs.iter().map(|c| c.0).collect();
            assert_eq!(v.iter().map(|c| c.c).collect::<String>(), quer, "perdeu letra: {s:?}");
            if !v.iter().zip(&cs).all(|(a, b)| a.e.f == b.1.f || a.c == ' ') {
                perdeu += 1;
            }
        }
        // Casos impossíveis em Markdown (marca grudada em pontuação) saem sem formatação.
        assert!(perdeu < 2600, "formatação perdida demais: {perdeu}");
        println!("sem formatação: {perdeu} de 4000");
    }

    #[test]
    fn grava_linha() {
        let n = Est { f: NEGRITO, link: 0 };
        let cs: Vec<_> = "oi ".chars().map(|c| (c, n)).chain("tu".chars().map(|c| (c, Est::default()))).collect();
        assert_eq!(escreve_linha(Tipo::Marcador, "- ", &cs, &[]), "- **oi** tu");
        let p: Vec<_> = "1. não é lista".chars().map(|c| (c, Est::default())).collect();
        let s = escreve_linha(Tipo::Par, "", &p, &[]);
        assert_eq!(s, "1\\. não é lista");
        assert_eq!(le(&s, Ctx::Normal).texto(), "1. não é lista");
        let t: Vec<_> = "a|b\u{1f}c".chars().map(|c| (c, Est::default())).collect();
        assert_eq!(escreve_linha(Tipo::TabLin, "", &t, &[]), "| a\\|b | c |");
        let k: Vec<_> = "site".chars().map(|c| (c, Est { f: 0, link: 1 })).collect();
        assert_eq!(escreve(&k, &["https://a.com".into()], false), "[site](https://a.com)");
        assert_eq!(limpa("## **x** [y](http://z)", Ctx::Normal), "x y");
    }
}
