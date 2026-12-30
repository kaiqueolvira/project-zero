//! Onde cada letra cai na tela. Usa o mesmo motor de texto do Slint (parley, com as mesmas fontes
//! e a mesma altura de linha), então o que se mede aqui é o que o `Text` da interface desenha.

use crate::md::{self, CELULA, CODIGO, Ctx, Est, ITALICO, NEGRITO, Tipo};
use i_slint_core::graphics::FontRequest;
use i_slint_core::textlayout::sharedparley::{FontContext, parley};
use parley::editing::{Cursor, Selection};
use parley::layout::Affinity;
use parley::style::{FontFamily, FontFamilyName, FontStyle, FontWeight, GenericFamily, LineHeight, OverflowWrap, TextWrapMode, WordBreak};
use parley::{Alignment, BaseDirection, Layout, LayoutContext, StyleProperty};
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Clone, PartialEq, Debug)]
pub struct Params {
    pub familia: String,
    pub mono: String,
    /// Tamanho da letra em px lógicos, já com o zoom.
    pub tam: f32,
    pub peso: u16,
    pub italico: bool,
    pub escala: f32,
    /// Largura para quebrar a linha; `None` = sem quebra.
    pub largura: Option<f32>,
    pub rtl: bool,
}

/// Texto mostrado de uma linha e a volta para o arquivo.
pub struct Vis {
    pub txt: String,
    /// (byte em `txt`, começo e fim na linha do arquivo, estilo) por letra; `None` = igual ao arquivo.
    mapa: Option<Vec<(u32, u32, u32, Est)>>,
    conteudo: usize,
    pub tipo: Tipo,
    pub recuo: usize,
    pub marca: String,
    pub links: Vec<String>,
}

/// Paradas de tabulação do Bloco de Notas.
const TAB: usize = 8;

impl Vis {
    /// `ctx` = `None` mostra o texto como está no arquivo.
    pub fn nova(l: &str, ctx: Option<Ctx>) -> Vis {
        let (cars, mut v) = match ctx {
            None => {
                let v = Vis { txt: String::new(), mapa: None, conteudo: 0, tipo: Tipo::Par, recuo: 0, marca: String::new(), links: Vec::new() };
                if !l.contains('\t') {
                    return Vis { txt: l.to_string(), ..v };
                }
                let cars = l.char_indices().map(|(i, c)| md::Car { c, ini: i as u32, fim: (i + c.len_utf8()) as u32, e: Est::default() }).collect();
                (cars, v)
            }
            Some(c) => {
                let m = md::le(l, c);
                let v = Vis { txt: String::new(), mapa: None, conteudo: m.prefixo, tipo: m.tipo, recuo: m.recuo, marca: m.marca, links: m.links };
                (m.cars, v)
            }
        };
        let mut mapa = Vec::with_capacity(cars.len());
        let mut col = 0;
        for c in &cars {
            if c.c == '\t' {
                for k in 0..TAB - col % TAB {
                    mapa.push((v.txt.len() as u32, if k == 0 { c.ini } else { c.fim }, c.fim, c.e));
                    v.txt.push(' ');
                }
                col += TAB - col % TAB;
            } else {
                mapa.push((v.txt.len() as u32, c.ini, c.fim, c.e));
                v.txt.push(c.c);
                col += 1;
            }
        }
        v.mapa = Some(mapa);
        v
    }

    /// Posição na linha do arquivo → byte no texto mostrado.
    pub fn de_origem(&self, o: usize) -> usize {
        match &self.mapa {
            None => o.min(self.txt.len()),
            Some(m) => {
                let n = m.partition_point(|x| x.2 as usize <= o);
                m.get(n).map_or(self.txt.len(), |x| x.0 as usize)
            }
        }
    }

    /// Byte no texto mostrado → posição na linha do arquivo.
    pub fn origem(&self, b: usize) -> usize {
        match &self.mapa {
            None => b.min(self.txt.len()),
            Some(m) => {
                let n = m.partition_point(|x| (x.0 as usize) < b);
                if n == 0 { m.first().map_or(self.conteudo, |x| x.1 as usize) } else { m[n - 1].2 as usize }
            }
        }
    }

    /// Trecho do arquivo que corresponde às letras `[a, b)` mostradas.
    pub fn trecho(&self, a: usize, b: usize) -> (usize, usize) {
        match &self.mapa {
            None => (a, b),
            Some(m) => {
                let i = m.partition_point(|x| (x.0 as usize) < a);
                let j = m.partition_point(|x| (x.0 as usize) < b);
                if i >= j { (self.origem(a), self.origem(a)) } else { (m[i].1 as usize, m[j - 1].2 as usize) }
            }
        }
    }

    pub fn estilo(&self, b: usize) -> Est {
        self.mapa.as_ref().and_then(|m| m.get(m.partition_point(|x| (x.0 as usize) <= b).checked_sub(1)?)).map(|x| x.3).unwrap_or_default()
    }
}

/// Pedaço de texto com um estilo só, pronto para virar um `Text`.
#[derive(Clone, PartialEq, Debug)]
pub struct Pedaco {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub txt: String,
    pub tam: f32,
    pub peso: u16,
    pub italico: bool,
    pub mono: bool,
    pub e: Est,
}

struct Bloco {
    l: Layout<Est>,
    x: f32,
    y: f32,
    ini: usize,
    fim: usize,
}

pub struct Pronta {
    pub vis: Vis,
    blocos: Vec<Bloco>,
    pub h: f32,
    pub w: f32,
    /// Onde o texto começa (depois do marcador da lista, da barra da citação...).
    pub x: f32,
    pub topo: f32,
    pub pedacos: Vec<Pedaco>,
    /// Linhas verticais da tabela.
    pub colunas: Vec<f32>,
    escala: f32,
}

thread_local! {
    static LC: RefCell<LayoutContext<Est>> = RefCell::new(LayoutContext::new());
    /// (altura da linha, linha de base) do `Text` do Slint para uma letra de 100 px.
    static BASE: RefCell<HashMap<(String, u16, bool), (f32, f32)>> = RefCell::new(HashMap::new());
}

fn razao(cx: &mut FontContext, familia: &str, peso: u16, italico: bool) -> f32 {
    let r = FontRequest { family: Some(familia.into()), weight: Some(peso as i32), italic: italico, ..Default::default() };
    cx.query_font(&r).and_then(|f| f.natural_line_height_ratio).unwrap_or(1.2)
}

fn pilha(f: &str) -> FontFamily<'_> {
    FontFamily::List(Cow::Owned(vec![
        FontFamilyName::named(f),
        FontFamilyName::Generic(GenericFamily::SystemUi),
        FontFamilyName::Generic(GenericFamily::SansSerif),
    ]))
}

/// Altura e linha de base de uma linha de `Text` com esta letra.
fn base(cx: &mut FontContext, familia: &str, peso: u16, italico: bool, tam: f32) -> (f32, f32) {
    let k = (familia.to_string(), peso, italico);
    let (h, b) = BASE.with_borrow(|m| m.get(&k).copied()).unwrap_or_else(|| {
        let l = monta(cx, "x", &[], familia, peso, italico, 100.0, 1.0, None, false, familia);
        let m = l.lines().next().map_or((120.0, 95.0), |x| (x.metrics().line_height, x.metrics().baseline));
        BASE.with_borrow_mut(|b| b.insert(k, m));
        m
    });
    (h * tam / 100.0, b * tam / 100.0)
}

#[allow(clippy::too_many_arguments)]
fn monta(
    cx: &mut FontContext,
    t: &str,
    estilos: &[(usize, usize, Est)],
    familia: &str,
    peso: u16,
    italico: bool,
    tam: f32,
    escala: f32,
    largura: Option<f32>,
    rtl: bool,
    mono: &str,
) -> Layout<Est> {
    let r = razao(cx, familia, peso, italico);
    LC.with_borrow_mut(|lc| {
        let mut b = lc.ranged_builder(&mut cx.inner, t, escala, false);
        b.push_default(StyleProperty::LineHeight(LineHeight::FontSizeRelative(r)));
        b.push_default(pilha(familia));
        b.push_default(StyleProperty::FontWeight(FontWeight::new(peso as f32)));
        b.push_default(StyleProperty::FontStyle(if italico { FontStyle::Italic } else { FontStyle::Normal }));
        b.push_default(StyleProperty::FontSize(tam));
        b.push_default(StyleProperty::Brush(Est::default()));
        if largura.is_some() {
            b.push_default(StyleProperty::WordBreak(WordBreak::Normal));
            b.push_default(StyleProperty::OverflowWrap(OverflowWrap::Anywhere));
        } else {
            b.push_default(StyleProperty::WordBreak(WordBreak::KeepAll));
            b.push_default(StyleProperty::TextWrapMode(TextWrapMode::NoWrap));
        }
        for &(a, z, e) in estilos.iter().filter(|s| s.0 < s.1 && s.2 != Est::default()) {
            b.push(StyleProperty::Brush(e), a..z);
            if e.f & NEGRITO != 0 {
                b.push(StyleProperty::FontWeight(FontWeight::new(700.0)), a..z);
            }
            if e.f & ITALICO != 0 {
                b.push(StyleProperty::FontStyle(FontStyle::Italic), a..z);
            }
            if e.f & CODIGO != 0 {
                b.push(pilha(mono), a..z);
                b.push(StyleProperty::FontSize(tam * 0.92), a..z);
            }
        }
        if rtl {
            b.set_base_direction(BaseDirection::Rtl);
        }
        let mut l = b.build(t);
        l.break_all_lines(largura.map(|w| w * escala));
        l.align(if rtl { Alignment::Right } else { Alignment::Left }, Default::default());
        l
    })
}

fn faixas(v: &Vis, a: usize, z: usize) -> Vec<(usize, usize, Est)> {
    let mut out: Vec<(usize, usize, Est)> = Vec::new();
    if v.tipo == Tipo::Par && v.links.is_empty() && v.mapa.is_none() {
        return out;
    }
    for (k, m) in v.mapa.iter().flatten().enumerate() {
        let i = m.0 as usize;
        if i < a || i >= z {
            continue;
        }
        let f = v.mapa.as_ref().and_then(|t| t.get(k + 1)).map_or(v.txt.len(), |n| n.0 as usize);
        match out.last_mut() {
            Some(u) if u.2 == m.3 && u.1 == i - a => u.1 = f - a,
            _ => out.push((i - a, f - a, m.3)),
        }
    }
    out
}

pub const RECUO: f32 = 26.0;

pub fn tamanho_titulo(n: u8) -> f32 {
    [2.0, 1.6, 1.35, 1.2, 1.08, 1.0][(n.clamp(1, 6) - 1) as usize]
}

/// Larguras das colunas de uma tabela, para caber em `p.largura`.
pub fn mede_tabela<'a>(cx: &mut FontContext, linhas: impl Iterator<Item = (&'a str, Ctx)>, p: &Params) -> Vec<f32> {
    let mut w: Vec<f32> = Vec::new();
    for (l, c) in linhas {
        let v = Vis::nova(l, Some(c));
        if v.tipo == Tipo::TabDelim {
            continue;
        }
        let mut a = 0;
        for (k, t) in v.txt.split(CELULA).enumerate() {
            let peso = if v.tipo == Tipo::TabCab { 700 } else { p.peso };
            let m = monta(cx, t, &faixas(&v, a, a + t.len()), &p.familia, peso, p.italico, p.tam, 1.0, None, p.rtl, &p.mono).full_width();
            if w.len() <= k {
                w.push(48.0);
            }
            w[k] = w[k].max(m.ceil() + 2.0);
            a += t.len() + 1;
        }
    }
    let folga = w.len() as f32 * 2.0 * CELULA_PAD;
    if let Some(l) = p.largura {
        let cabe = (l - folga).max(w.len() as f32 * 24.0);
        // Encolhe primeiro as colunas mais largas.
        for _ in 0..12 {
            let soma: f32 = w.iter().sum();
            if soma <= cabe {
                break;
            }
            let teto = cabe / w.len() as f32;
            let largas: f32 = w.iter().filter(|x| **x > teto).sum();
            let k = 1.0 - (soma - cabe) / largas.max(1.0);
            w.iter_mut().filter(|x| **x > teto).for_each(|x| *x = (*x * k).max(teto));
        }
    }
    w
}

const CELULA_PAD: f32 = 8.0;

/// Monta uma linha do documento. `cols` são as larguras, quando ela é de tabela.
pub fn compoe(cx: &mut FontContext, l: &str, ctx: Option<Ctx>, p: &Params, cols: &[f32]) -> Pronta {
    let vis = Vis::nova(l, ctx);
    let (mut tam, mut peso, mut familia) = (p.tam, p.peso, p.familia.as_str());
    let (mut x, mut topo, mut pe) = (0.0, 0.0, 0.0);
    let nivel = (vis.recuo as f32 / 2.0).floor();
    match vis.tipo {
        Tipo::Titulo(n) => {
            tam *= tamanho_titulo(n);
            peso = 700;
            topo = p.tam * 0.35;
            pe = p.tam * 0.15;
        }
        t if t.lista() => x = RECUO * p.tam / 15.0 * (nivel + 1.0),
        Tipo::Citacao => x = 16.0,
        Tipo::Codigo | Tipo::Cerca => {
            familia = &p.mono;
            x = 10.0;
        }
        Tipo::TabCab => peso = 700,
        _ => {}
    }
    let (hl, _) = base(cx, familia, peso, p.italico, tam);
    let mut out = Pronta { vis, blocos: Vec::new(), h: 0.0, w: 0.0, x, topo, pedacos: Vec::new(), colunas: Vec::new(), escala: p.escala };
    if out.vis.tipo == Tipo::TabDelim {
        return out;
    }
    let tabela = out.vis.tipo.tabela();
    let mut a = 0;
    let mut cx_x = x;
    let mut alt: f32 = 0.0;
    let partes: Vec<(usize, usize)> = if tabela {
        out.vis
            .txt
            .split(CELULA)
            .map(|t| {
                let r = (a, a + t.len());
                a = r.1 + 1;
                r
            })
            .collect()
    } else {
        vec![(0, out.vis.txt.len())]
    };
    if tabela {
        (topo, pe) = (5.0, 5.0);
        out.topo = topo;
        out.colunas.push(0.0);
    }
    for (k, (a, z)) in partes.iter().copied().enumerate() {
        let larg = if tabela { Some(cols.get(k).copied().unwrap_or(48.0)) } else { p.largura.map(|w| (w - x).max(40.0)) };
        if tabela {
            cx_x += CELULA_PAD;
        }
        let ly = monta(cx, &out.vis.txt[a..z], &faixas(&out.vis, a, z), familia, peso, p.italico, tam, p.escala, larg, p.rtl, &p.mono);
        alt = alt.max(ly.height() / p.escala);
        out.w = out.w.max(cx_x + ly.full_width() / p.escala);
        out.blocos.push(Bloco { l: ly, x: cx_x, y: topo, ini: a, fim: z });
        if tabela {
            cx_x += larg.unwrap_or(0.0) + CELULA_PAD;
            out.colunas.push(cx_x);
        }
    }
    if tabela {
        // Linha com menos células que o cabeçalho: a grade continua.
        for w in cols.iter().skip(partes.len()) {
            cx_x += w + 2.0 * CELULA_PAD;
            out.colunas.push(cx_x);
        }
        out.w = out.w.max(cx_x);
    }
    out.h = topo + alt.max(hl) + pe;
    if out.vis.tipo == Tipo::Regra {
        out.h = hl;
        return out;
    }
    out.pedacos = pedacos(cx, &out, familia, p, tam, peso);
    out
}

fn pedacos(cx: &mut FontContext, pr: &Pronta, familia: &str, p: &Params, tam: f32, peso: u16) -> Vec<Pedaco> {
    let mut out: Vec<Pedaco> = Vec::new();
    let s = pr.escala;
    for b in &pr.blocos {
        let txt = &pr.vis.txt[b.ini..b.fim];
        for lin in b.l.lines() {
            let m = lin.metrics();
            let mut x = m.offset + m.inline_min_coord.min(0.0);
            // (começo, fim, x, largura, estilo, rtl)
            let mut grupo: Option<(usize, usize, f32, f32, Est, bool)> = None;
            let mut fecha = |g: (usize, usize, f32, f32, Est, bool), out: &mut Vec<Pedaco>| {
                let t = &txt[g.0..g.1];
                if t.trim().is_empty() && g.4.f & (md::TACHADO | CODIGO) == 0 {
                    return;
                }
                let cod = g.4.f & CODIGO != 0;
                let (f, ta) = if cod { (p.mono.as_str(), tam * 0.92) } else { (familia, tam) };
                let pe = if g.4.f & NEGRITO != 0 { 700 } else { peso };
                let it = p.italico || g.4.f & ITALICO != 0;
                let (h, bl) = base(cx, f, pe, it, ta);
                out.push(Pedaco {
                    x: b.x + g.2 / s,
                    y: b.y + m.baseline / s - bl,
                    w: g.3 / s,
                    h,
                    txt: t.to_string(),
                    tam: ta,
                    peso: pe,
                    italico: it,
                    mono: cod || familia == p.mono,
                    e: g.4,
                });
            };
            for run in lin.runs() {
                for c in run.visual_clusters() {
                    let (r, w, e, d) = (c.text_range(), c.advance(), c.style().brush, c.is_rtl());
                    match &mut grupo {
                        Some(g) if g.4 == e && g.5 == d && (if d { r.end == g.0 } else { r.start == g.1 }) => {
                            g.0 = g.0.min(r.start);
                            g.1 = g.1.max(r.end);
                            g.3 += w;
                        }
                        _ => {
                            if let Some(g) = grupo.take() {
                                fecha(g, &mut out);
                            }
                            grupo = Some((r.start, r.end, x, w, e, d));
                        }
                    }
                    x += w;
                }
            }
            if let Some(g) = grupo {
                fecha(g, &mut out);
            }
        }
    }
    out
}

fn afin(fim: bool) -> Affinity {
    if fim { Affinity::Upstream } else { Affinity::Downstream }
}

impl Pronta {
    fn bloco(&self, b: usize) -> Option<&Bloco> {
        self.blocos.iter().find(|k| b <= k.fim).or(self.blocos.last())
    }

    /// Retângulo do cursor (x, y, altura) em px lógicos, dentro da linha.
    pub fn cursor(&self, b: usize, fim: bool) -> (f32, f32, f32) {
        let Some(k) = self.bloco(b) else { return (self.x, self.topo, self.h.max(1.0)) };
        let c = Cursor::from_byte_index(&k.l, b.clamp(k.ini, k.fim) - k.ini, afin(fim));
        let r = c.geometry(&k.l, 0.0);
        let s = self.escala;
        (k.x + r.x0 as f32 / s, k.y + r.y0 as f32 / s, (r.y1 - r.y0) as f32 / s)
    }

    /// Letra mais perto do ponto: (byte, se fica no fim da linha de cima numa quebra).
    pub fn acha(&self, x: f32, y: f32) -> (usize, bool) {
        let s = self.escala;
        let i = if self.colunas.len() > 1 { self.colunas[1..].iter().position(|c| x < *c).unwrap_or(self.blocos.len()).min(self.blocos.len() - 1) } else { 0 };
        let Some(k) = self.blocos.get(i) else { return (0, false) };
        let y = (y - k.y).clamp(0.0, (k.l.height() / s - 1.0).max(0.0));
        let c = Cursor::from_point(&k.l, (x - k.x) * s, y * s);
        (k.ini + c.index(), c.affinity() == Affinity::Upstream && c.index() != 0)
    }

    /// Retângulos (x, y, largura, altura) das letras `[a, b)`.
    pub fn areas(&self, a: usize, b: usize) -> Vec<(f32, f32, f32, f32)> {
        let s = self.escala;
        let mut v = Vec::new();
        for k in &self.blocos {
            let (i, j) = (a.max(k.ini), b.min(k.fim));
            if i < j {
                let c = |p| Cursor::from_byte_index(&k.l, p - k.ini, Affinity::Downstream);
                let sel = Selection::new(c(i), if j == k.fim { Cursor::from_byte_index(&k.l, j - k.ini, Affinity::Upstream) } else { c(j) });
                sel.geometry_with(&k.l, |r, _| v.push((k.x + r.x0 as f32 / s, k.y + r.y0 as f32 / s, r.width() as f32 / s, r.height() as f32 / s)));
            }
        }
        v
    }

    /// Começo e fim (bytes) da linha visual onde o cursor está.
    pub fn ponta(&self, b: usize, fim: bool, para_o_fim: bool) -> (usize, bool) {
        let Some(k) = self.bloco(b) else { return (0, false) };
        let c = Cursor::from_byte_index(&k.l, b.clamp(k.ini, k.fim) - k.ini, afin(fim));
        let sel = Selection::new(c, c);
        let r = if para_o_fim { sel.line_end(&k.l, false) } else { sel.line_start(&k.l, false) }.focus();
        (k.ini + r.index(), r.affinity() == Affinity::Upstream && r.index() != 0)
    }

    /// Altura da primeira linha visual (para alinhar o marcador da lista).
    pub fn primeira(&self) -> f32 {
        self.blocos.first().and_then(|b| b.l.lines().next()).map_or(self.h, |l| l.metrics().line_height / self.escala)
    }
}

/// Contexto de fontes do Slint nesta thread (o mesmo que desenha a tela).
pub fn com_fontes<R>(f: impl FnOnce(&mut FontContext) -> R) -> Option<R> {
    let c = i_slint_core::SlintContext::current()?;
    let mut fc = c.font_context().borrow_mut();
    Some(f(&mut fc))
}

/// Famílias instaladas, em ordem alfabética.
pub fn familias() -> Vec<String> {
    com_fontes(|c| {
        let mut v: Vec<String> = c.inner.collection.family_names().map(str::to_string).filter(|n| !n.starts_with("Phosphor") && !n.starts_with('@')).collect();
        v.sort_by_key(|n| n.to_lowercase());
        v.dedup();
        v
    })
    .unwrap_or_default()
}

/// Conteúdo das fontes da família que só existem dentro do app (para a impressão).
pub fn embutidas(familia: &str) -> Vec<Vec<u8>> {
    use parley::fontique::SourceKind;
    com_fontes(|c| {
        let Some(f) = c.inner.collection.family_by_name(familia) else { return vec![] };
        f.fonts()
            .iter()
            .filter_map(|i| match &i.source().kind {
                SourceKind::Memory(b) => Some(b.as_ref().to_vec()),
                _ => None,
            })
            .collect()
    })
    .unwrap_or_default()
}

#[cfg(test)]
pub fn fontes_de_teste() -> FontContext {
    FontContext::new(parley::FontContext::new())
}

#[cfg(test)]
mod testes {
    use super::*;

    pub fn p(w: Option<f32>) -> Params {
        Params { familia: "Consolas".into(), mono: "Consolas".into(), tam: 16.0, peso: 400, italico: false, escala: 1.0, largura: w, rtl: false }
    }

    #[test]
    fn quebra_mede_e_acha() {
        let mut c = fontes_de_teste();
        let t = "palavras que passam da largura e quebram em mais de uma linha";
        let l = compoe(&mut c, t, None, &p(Some(160.0)), &[]);
        let uma = compoe(&mut c, t, None, &p(None), &[]);
        assert!(l.h > uma.h * 3.0 && uma.pedacos.len() == 1 && l.pedacos.len() > 3);
        // Os pedaços juntos são o texto (menos os espaços do fim de cada linha).
        let j: String = l.pedacos.iter().map(|p| p.txt.as_str()).collect();
        assert_eq!(j, t);
        // Cada posição volta para ela mesma pelo clique.
        for (i, _) in t.char_indices() {
            let (x, y, h) = l.cursor(i, false);
            assert_eq!(l.acha(x + 0.5, y + h / 2.0).0, i, "posição {i}");
        }
        assert!(l.areas(0, t.len()).len() > 3);
        // Zoom maior, mais linhas; a mesma largura.
        let z = compoe(&mut c, t, None, &Params { tam: 32.0, ..p(Some(160.0)) }, &[]);
        assert!(z.h > l.h * 2.0 && z.w <= 176.0);
    }

    #[test]
    fn tab_e_marcas() {
        let v = Vis::nova("a\tb", None);
        assert_eq!(v.txt, "a       b");
        assert_eq!((v.de_origem(1), v.de_origem(2), v.origem(8), v.origem(1)), (1, 8, 2, 1));
        let v = Vis::nova("x **ab** y", Some(Ctx::Normal));
        assert_eq!(v.txt, "x ab y");
        assert_eq!(v.origem(4), 6);
        assert_eq!(v.de_origem(8), 4);
        assert_eq!(v.trecho(2, 4), (4, 6));
    }

    #[test]
    fn tabela_tem_colunas() {
        let mut c = fontes_de_teste();
        let ls = [("| a | bbbbbb |", Ctx::TabCab(0)), ("|---|---|", Ctx::TabDelim(0)), ("| 1 | 2 |", Ctx::TabLin(0))];
        let w = mede_tabela(&mut c, ls.iter().copied(), &p(Some(400.0)));
        assert_eq!(w.len(), 2);
        assert!(w[1] > w[0]);
        let l = compoe(&mut c, ls[2].0, Some(ls[2].1), &p(Some(400.0)), &w);
        assert_eq!(l.colunas.len(), 3);
        assert_eq!(l.acha(l.colunas[1] + 9.0, 8.0).0, 2);
        assert_eq!(compoe(&mut c, ls[1].0, Some(ls[1].1), &p(Some(400.0)), &w).h, 0.0);
    }

    #[test]
    fn direita_para_esquerda() {
        let mut c = fontes_de_teste();
        let l = compoe(&mut c, "abc", None, &Params { rtl: true, ..p(Some(300.0)) }, &[]);
        assert!(l.pedacos[0].x > 200.0);
    }
}
