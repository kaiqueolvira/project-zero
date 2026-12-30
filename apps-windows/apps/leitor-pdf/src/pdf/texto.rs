//! O texto de uma página: passa pelos comandos do conteúdo e anota cada letra com a caixa dela.

use super::doc::{Doc, Pag, como_dic};
use super::fonte::Fonte;
use super::obj::*;
use crate::folha::Texto;
use std::collections::HashSet;
use std::rc::Rc;

/// Limites por página.
const MAX_COMANDOS: usize = 4_000_000;
const MAX_LETRAS: usize = 1_000_000;
const MAX_FORMAS: usize = 12;

/// Matriz do PDF: [a b c d e f].
type M = [f64; 6];
const UM: M = [1., 0., 0., 1., 0., 0.];
/// Primeiro `a`, depois `b`.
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

#[derive(Clone)]
struct Est {
    ctm: M,
    fonte: Option<Rc<Fonte>>,
    corpo: f64,
    tc: f64,
    tw: f64,
    th: f64,
    tl: f64,
    sobe: f64,
}

/// Trecho com texto de troca (`ActualText`).
struct Troca {
    texto: Option<String>,
    de: usize,
    sem_mapa: usize,
    caixa: Option<[f32; 4]>,
}

/// Onde a última letra terminou, para saber se vem espaço ou linha nova.
struct Fim {
    x: f64,
    y: f64,
    dir: (f64, f64),
    corpo: f64,
}

struct Leitor<'a> {
    doc: &'a Doc,
    pag: &'a Pag,
    t: Texto,
    fim: Option<Fim>,
    trocas: Vec<Troca>,
    comandos: usize,
    /// Formas abertas agora: uma não pode chamar a si mesma.
    abertas: HashSet<usize>,
}

pub fn le(doc: &Doc, pag: &Pag) -> Texto {
    let (w, h) = pag.tamanho();
    let mut l = Leitor { doc, pag, t: Texto::novo(w as f32, h as f32), fim: None, trocas: vec![], comandos: 0, abertas: HashSet::new() };
    let mut b = vec![];
    match doc.pega(&pag.dic, b"Contents") {
        Obj::Fluxo(f) => b = doc.dados(&f).unwrap_or_default(),
        Obj::Arr(a) => {
            for o in a.iter().take(20_000) {
                if let Obj::Fluxo(f) = doc.r(o)
                    && let Some(d) = doc.dados(&f)
                {
                    b.extend(d);
                    // Um comando não atravessa de um pedaço para o outro.
                    b.push(b' ');
                }
                if b.len() > super::filtro::LIMITE {
                    break;
                }
            }
        }
        _ => {}
    }
    let rec = como_dic(doc.r(&pag.recursos)).unwrap_or_default();
    l.conteudo(&b, &rec, UM, 0);
    l.t
}

impl Leitor<'_> {
    fn conteudo(&mut self, b: &[u8], rec: &Rc<Dic>, ctm: M, fundo: usize) {
        let mut e = Est { ctm, fonte: None, corpo: 0., tc: 0., tw: 0., th: 1., tl: 0., sobe: 0. };
        let mut pilha: Vec<Est> = vec![];
        let (mut tm, mut tlm) = (UM, UM);
        let mut l = Lex::novo(b, 0);
        let mut v: Vec<Obj> = vec![];
        let trocas_antes = self.trocas.len();
        loop {
            let w = match l.tok() {
                Tok::Fim => break,
                Tok::Palavra(w) if !matches!(w, b"true" | b"false" | b"null") => w,
                t => {
                    if let Some(o) = l.obj_de(t, false, 0)
                        && v.len() < 64
                    {
                        v.push(o);
                    }
                    continue;
                }
            };
            self.comandos += 1;
            if self.comandos > MAX_COMANDOS || self.t.letras.len() > MAX_LETRAS {
                break;
            }
            let n = |i: usize| v.get(i).and_then(Obj::num).unwrap_or(0.);
            let ultimo = |k: usize| v.len().checked_sub(k).and_then(|i| v.get(i));
            let seis = || -> Option<M> {
                let i = v.len().checked_sub(6)?;
                let m: M = std::array::from_fn(|k| v.get(i + k).and_then(Obj::num).unwrap_or(0.));
                m.iter().all(|x| x.abs() < 1e12).then_some(m)
            };
            let anda = |tlm: &mut M, tm: &mut M, x: f64, y: f64| {
                *tlm = vezes(&[1., 0., 0., 1., x, y], tlm);
                *tm = *tlm;
            };
            match w {
                b"q" if pilha.len() < 512 => pilha.push(e.clone()),
                b"Q" => {
                    if let Some(x) = pilha.pop() {
                        e = x;
                    }
                }
                b"cm" => {
                    if let Some(m) = seis() {
                        e.ctm = vezes(&m, &e.ctm);
                    }
                }
                b"BT" => (tm, tlm) = (UM, UM),
                b"Tc" => e.tc = n(0),
                b"Tw" => e.tw = n(0),
                b"Tz" => e.th = n(0) / 100.,
                b"TL" => e.tl = n(0),
                b"Ts" => e.sobe = n(0),
                b"Tf" => {
                    if let (Some(f), Some(c)) = (ultimo(2).and_then(Obj::nome), ultimo(1).and_then(Obj::num)) {
                        e.corpo = c;
                        e.fonte = Some(self.fonte(rec, f));
                    }
                }
                b"gs" => {
                    let g = ultimo(1).and_then(Obj::nome).and_then(|n| self.doc.pega_dic(rec, b"ExtGState").and_then(|g| self.doc.pega_dic(&g, n)));
                    if let Some(a) = g.and_then(|g| self.doc.pega(&g, b"Font").arr().cloned())
                        && let (Some(f), Some(c)) = (a.first(), a.get(1).and_then(Obj::num))
                    {
                        e.corpo = c;
                        e.fonte = Some(self.fonte_de(f));
                    }
                }
                b"Td" => anda(&mut tlm, &mut tm, n(0), n(1)),
                b"TD" => {
                    e.tl = -n(1);
                    anda(&mut tlm, &mut tm, n(0), n(1));
                }
                b"Tm" => {
                    if let Some(m) = seis() {
                        (tm, tlm) = (m, m);
                    }
                }
                b"T*" => anda(&mut tlm, &mut tm, 0., -e.tl),
                b"Tj" => {
                    if let Some(s) = ultimo(1).and_then(Obj::texto) {
                        self.mostra(&e, &mut tm, s);
                    }
                }
                b"'" | b"\"" => {
                    if w == b"\"" && v.len() >= 3 {
                        (e.tw, e.tc) = (n(0), n(1));
                    }
                    anda(&mut tlm, &mut tm, 0., -e.tl);
                    if let Some(s) = ultimo(1).and_then(Obj::texto) {
                        self.mostra(&e, &mut tm, s);
                    }
                }
                b"TJ" => {
                    let vert = e.fonte.as_ref().is_some_and(|f| f.vertical);
                    for o in ultimo(1).and_then(Obj::arr).map(|a| a.as_slice()).unwrap_or(&[]) {
                        if let Some(s) = o.texto() {
                            self.mostra(&e, &mut tm, s);
                        } else if let Some(k) = o.num() {
                            let d = -k / 1000. * e.corpo;
                            tm = vezes(&if vert { [1., 0., 0., 1., 0., d] } else { [1., 0., 0., 1., d * e.th, 0.] }, &tm);
                        }
                    }
                }
                b"BDC" => {
                    let p = match ultimo(1) {
                        Some(Obj::Nome(n)) => self.doc.pega_dic(rec, b"Properties").and_then(|p| self.doc.pega_dic(&p, n)),
                        Some(o) => como_dic(o.clone()),
                        None => None,
                    };
                    let texto = p.and_then(|p| self.doc.pega(&p, b"ActualText").texto().map(|s| super::extras::texto(s)));
                    self.abre_troca(texto);
                }
                b"BMC" => self.abre_troca(None),
                b"EMC" if self.trocas.len() > trocas_antes => self.fecha_troca(),
                b"Do" => {
                    let o = ultimo(1).and_then(Obj::nome).and_then(|n| self.doc.pega_dic(rec, b"XObject").map(|x| self.doc.pega(&x, n)));
                    if let Some(Obj::Fluxo(f)) = o
                        && fundo < MAX_FORMAS
                        && self.doc.pega(&f.dic, b"Subtype").nome() == Some(b"Form")
                        && self.abertas.insert(f.ini)
                    {
                        let m = f.dic.get(&b"Matrix"[..]).map(|o| self.doc.numeros(o)).and_then(|v| M::try_from(v).ok()).unwrap_or(UM);
                        let r = self.doc.pega_dic(&f.dic, b"Resources").unwrap_or_else(|| rec.clone());
                        if let Some(b) = self.doc.dados(&f) {
                            self.conteudo(&b, &r, vezes(&m, &e.ctm), fundo + 1);
                        }
                        self.abertas.remove(&f.ini);
                    }
                }
                b"BI" => pula_imagem(&mut l),
                _ => {}
            }
            v.clear();
        }
        while self.trocas.len() > trocas_antes {
            self.fecha_troca();
        }
    }

    fn fonte(&self, rec: &Rc<Dic>, nome: &[u8]) -> Rc<Fonte> {
        match self.doc.pega_dic(rec, b"Font").and_then(|f| f.get(nome).cloned()) {
            Some(o) => self.fonte_de(&o),
            None => Rc::new(Fonte::vazia()),
        }
    }
    fn fonte_de(&self, o: &Obj) -> Rc<Fonte> {
        let id = if let Obj::Ref(n, _) = o { *n } else { 0 };
        if id != 0
            && let Some(f) = self.doc.fontes.borrow().get(&id)
        {
            return f.clone();
        }
        let f = Rc::new(como_dic(self.doc.r(o)).map_or_else(Fonte::vazia, |d| Fonte::le(self.doc, &d)));
        if id != 0 {
            let mut c = self.doc.fontes.borrow_mut();
            if c.len() >= 256 {
                c.clear();
            }
            c.insert(id, f.clone());
        }
        f
    }

    fn mostra(&mut self, e: &Est, tm: &mut M, s: &[u8]) {
        let Some(f) = e.fonte.clone() else { return };
        f.percorre(s, |g| {
            if self.t.letras.len() > MAX_LETRAS {
                return;
            }
            let (w, cima, baixo) = (g.larg as f64, f.cima as f64, f.baixo as f64);
            let trm = vezes(&vezes(&[e.corpo * e.th, 0., 0., e.corpo, 0., e.sobe], tm), &e.ctm);
            let espaco = e.tc + if g.espaco { e.tw } else { 0. };
            let (anda, caixa, rumo) = if f.vertical {
                // Na vertical a letra fica centrada na coluna e desce um corpo.
                ([1., 0., 0., 1., 0., -e.corpo + espaco], [-0.5, -1., 0.5, 0.], (0., -1.))
            } else {
                ([1., 0., 0., 1., (w * e.corpo + espaco) * e.th, 0.], [w.min(0.), baixo, w.max(0.), cima], (w, 0.))
            };
            self.letra(&trm, caixa, rumo, g.letra.as_deref());
            *tm = vezes(&anda, tm);
        });
    }

    fn letra(&mut self, m: &M, c: [f64; 4], rumo: (f64, f64), letra: Option<&str>) {
        let (x, y) = ponto(m, 0., 0.);
        let (fx, fy) = ponto(m, rumo.0, rumo.1);
        if ![x, y, fx, fy].iter().all(|v| v.abs() < 1e7) {
            return;
        }
        let corpo = m[2].hypot(m[3]).max(0.01);
        let d = (fx - x).hypot(fy - y);
        let base = m[0].hypot(m[1]).max(1e-9);
        let dir = if d > 1e-6 { ((fx - x) / d, (fy - y) / d) } else { (m[0] / base, m[1] / base) };

        let cantos = [(c[0], c[1]), (c[2], c[1]), (c[2], c[3]), (c[0], c[3])].map(|(a, b)| {
            let (px, py) = ponto(m, a, b);
            self.pag.fracao(px, py)
        });
        let menor = |f: fn(&(f64, f64)) -> f64| cantos.iter().map(f).fold(f64::MAX, f64::min) as f32;
        let maior = |f: fn(&(f64, f64)) -> f64| cantos.iter().map(f).fold(f64::MIN, f64::max) as f32;
        let r = [menor(|p| p.0), menor(|p| p.1), maior(|p| p.0), maior(|p| p.1)];
        // Fora da folha não aparece, então também não se acha nem se copia.
        if r[2] < 0. || r[0] > 1. || r[3] < 0. || r[1] > 1. {
            return;
        }
        for t in &mut self.trocas {
            if t.texto.is_some() {
                t.caixa = Some(t.caixa.map_or(r, |c| une(c, r)));
            }
        }

        let antes = self.fim.replace(Fim { x: fx, y: fy, dir, corpo });
        let Some(s) = letra else {
            self.t.sem_mapa += 1;
            return;
        };
        if let Some(a) = antes {
            let (dx, dy) = (x - a.x, y - a.y);
            let ao_longo = dx * a.dir.0 + dy * a.dir.1;
            let de_lado = (dx * a.dir.1 - dy * a.dir.0).abs();
            let maior = corpo.max(a.corpo);
            let reto = a.dir.0 * dir.0 + a.dir.1 * dir.1 > 0.9;
            if !reto || de_lado > 0.6 * maior || ao_longo < -0.8 * maior {
                self.t.quebra('\n');
            } else if ao_longo > 0.17 * corpo.min(a.corpo) && !s.starts_with(char::is_whitespace) {
                self.t.quebra(' ');
            }
        }
        // Uma ligadura vira várias letras: a caixa é repartida entre elas.
        let n = s.chars().count().max(1) as f32;
        let (cx, cy) = ((r[2] - r[0]) / n, (r[3] - r[1]) / n);
        let deitado = dir.0.abs() >= dir.1.abs();
        let deitado = if self.pag.giro % 2 == 1 { !deitado } else { deitado };
        for (i, c) in s.chars().enumerate() {
            let i = i as f32;
            let q = if n == 1. {
                r
            } else if deitado {
                [r[0] + cx * i, r[1], r[0] + cx * (i + 1.), r[3]]
            } else {
                [r[0], r[1] + cy * i, r[2], r[1] + cy * (i + 1.)]
            };
            self.t.poe(if c == '\u{A0}' { ' ' } else { c }, q);
        }
    }

    fn abre_troca(&mut self, texto: Option<String>) {
        if self.trocas.len() < 256 {
            // Um texto de troca dentro de outro não vale: o de fora já responde por tudo.
            let dentro = self.trocas.iter().any(|t| t.texto.is_some());
            self.trocas.push(Troca { texto: texto.filter(|t| !dentro && t.len() < 10_000), de: self.t.letras.len(), sem_mapa: self.t.sem_mapa, caixa: None });
        }
    }
    fn fecha_troca(&mut self) {
        let Some(t) = self.trocas.pop() else { return };
        let (Some(s), Some(r)) = (t.texto, t.caixa) else { return };
        let s: Vec<char> = s.chars().filter(|c| !c.is_control() && *c != '\u{FEFF}').collect();
        // Mantém o espaço ou a quebra que veio antes da primeira letra do trecho.
        let mut de = t.de;
        while self.t.letras.get(de).is_some_and(|c| c.is_whitespace()) && self.t.caixas.get(de).is_some_and(|c| c[2] <= c[0]) {
            de += 1;
        }
        self.t.letras.truncate(de);
        self.t.caixas.truncate(de);
        self.t.sem_mapa = t.sem_mapa;
        let w = (r[2] - r[0]) / s.len().max(1) as f32;
        for (i, c) in s.iter().enumerate() {
            self.t.poe(*c, [r[0] + w * i as f32, r[1], r[0] + w * (i + 1) as f32, r[3]]);
        }
    }
}

fn une(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

/// Passa por uma imagem embutida no conteúdo (`BI ... ID bytes EI`).
fn pula_imagem(l: &mut Lex) {
    // O dicionário até o `ID`.
    for _ in 0..200 {
        match l.tok() {
            Tok::Palavra(b"ID") => break,
            Tok::Fim => return,
            _ => {}
        }
    }
    let mut p = l.p + 1;
    while let Some(k) = acha(l.b, b"EI", p) {
        p = k + 2;
        let antes = k.checked_sub(1).and_then(|i| l.b.get(i)).is_some_and(|c| branco(*c));
        let depois = l.b.get(p).is_none_or(|c| branco(*c));
        // Dentro da imagem "EI" pode aparecer por acaso: o que vem depois tem de ser texto.
        let texto = l.b.get(p..(p + 24).min(l.b.len())).unwrap_or(&[]).iter().all(|c| branco(*c) || (32..127).contains(c));
        if antes && depois && texto {
            l.p = p;
            return;
        }
    }
    l.p = l.b.len();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrizes() {
        let m = vezes(&[2., 0., 0., 2., 0., 0.], &[1., 0., 0., 1., 10., 20.]);
        assert_eq!(ponto(&m, 1., 1.), (12., 22.));
        assert_eq!(vezes(&UM, &m), m);
    }

    #[test]
    fn imagem_no_meio_do_conteudo() {
        let b = b"/W 1 /H 1 ID \xffEI \x80\x01 EI Q (x) Tj";
        let mut l = Lex::novo(b, 0);
        pula_imagem(&mut l);
        assert!(matches!(l.tok(), Tok::Palavra(b"Q")));
    }
}
