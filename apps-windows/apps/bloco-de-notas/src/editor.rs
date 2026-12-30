//! O editor: texto, cursor, seleção, desfazer e o que aparece na tela. Só as linhas visíveis são
//! montadas, então o tamanho do arquivo não pesa ao digitar. O texto do arquivo é a verdade: a
//! visão formatada esconde as marcas do Markdown e traduz cada posição.

use crate::leiaute::{self, Params, Pronta, Vis};
use crate::md::{self, CELULA, CODIGO, Ctx, Est, Tipo};
use crate::text;
use i_slint_core::textlayout::sharedparley::FontContext;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;
use unicode_segmentation::UnicodeSegmentation;

/// Linha maior que isto é partida em pedaços na tela (o arquivo não muda).
const MAX_LINHA: usize = 2048;
pub const MARGEM_X: f32 = 12.0;
pub const MARGEM_Y: f32 = 8.0;
const MAX_DESFAZER: usize = 64 * 1024 * 1024;

struct Mud {
    at: usize,
    velho: String,
    novo: String,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Acao {
    Digita,
    Apaga,
    Outra,
}

struct Passo {
    muds: Vec<Mud>,
    antes: (usize, usize),
    depois: (usize, usize),
    acao: Acao,
}

/// Retângulo pintado atrás (ou por cima) do texto.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fx {
    Selecao,
    Codigo,
    Citacao,
    Grade,
    Risco,
    Achado,
    Cabecalho,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Faixa {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub t: Fx,
}

/// 0 texto, 1 suave, 2 link, 3 principal.
#[derive(Clone, PartialEq, Debug)]
pub struct Letra {
    pub p: leiaute::Pedaco,
    pub cor: u8,
    pub sub: bool,
    /// Desenhada com a fonte de ícones.
    pub icone: bool,
}

#[derive(Default)]
pub struct Quadro {
    pub letras: Vec<Letra>,
    pub faixas: Vec<Faixa>,
    /// Sublinhado ondulado da ortografia (x, y, largura).
    pub ondas: Vec<(f32, f32, f32)>,
    /// Cursor (x, y, altura).
    pub cursor: (f32, f32, f32),
    pub total: (f32, f32),
}

pub struct Cena<'a> {
    pub cx: &'a mut FontContext,
    pub p: &'a Params,
    pub w: f32,
    pub h: f32,
}

pub struct Editor {
    t: String,
    ini: Vec<usize>,
    /// `true` = a linha é continuação de uma comprida demais.
    cont: Vec<bool>,
    ncont: usize,
    pub cur: usize,
    pub anc: usize,
    fim: bool,
    meta: Option<f32>,
    pub formatado: bool,
    ctxs: Vec<Ctx>,
    /// Estilo escolhido sem seleção: vale para o que for digitado a seguir.
    pend: Option<u8>,
    desfeito: Vec<Passo>,
    refeito: Vec<Passo>,
    junta: bool,
    pub rev: u64,
    alt: Vec<f32>,
    tops: Vec<f64>,
    tops_ok: bool,
    pub sx: f32,
    pub sy: f64,
    cache: HashMap<u64, (Rc<Pronta>, u64)>,
    quadro: u64,
    tabs: HashMap<u32, (u64, Rc<Vec<f32>>)>,
    p: Option<(Params, bool)>,
    larg: f32,
}

fn hash(x: impl Hash) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    x.hash(&mut h);
    h.finish()
}

/// Começos de linha de um trecho que começa em `base`.
fn parte(t: &str, base: usize) -> (Vec<usize>, Vec<bool>) {
    let mut ini = Vec::with_capacity(t.len() / 40 + 1);
    let mut cont = Vec::with_capacity(t.len() / 40 + 1);
    let mut a = 0;
    loop {
        let z = t[a..].find('\n').map_or(t.len(), |i| a + i);
        ini.push(base + a);
        cont.push(false);
        while z - a > MAX_LINHA {
            let mut c = a + MAX_LINHA;
            while !t.is_char_boundary(c) {
                c -= 1;
            }
            if let Some(e) = t[a + MAX_LINHA / 2..].get(..c - a - MAX_LINHA / 2).and_then(|s| s.rfind(' ')) {
                c = a + MAX_LINHA / 2 + e + 1;
            }
            ini.push(base + c);
            cont.push(true);
            a = c;
        }
        if z == t.len() {
            return (ini, cont);
        }
        a = z + 1;
    }
}

#[derive(PartialEq, Clone, Copy)]
enum Classe {
    Branco,
    Palavra,
    Sinal,
}

fn classe(c: char) -> Classe {
    if c.is_whitespace() || c == CELULA {
        Classe::Branco
    } else if c.is_alphanumeric() || c == '_' || c == '\'' || c == '’' || ('\u{300}'..'\u{370}').contains(&c) {
        Classe::Palavra
    } else {
        Classe::Sinal
    }
}

/// Palavra (ou sequência de sinais) em volta do byte `b`.
fn palavra(t: &str, b: usize) -> Range<usize> {
    let c = t[b..].chars().next().filter(|c| classe(*c) == Classe::Palavra).or_else(|| t[..b].chars().next_back().filter(|c| classe(*c) == Classe::Palavra)).or_else(|| t[b..].chars().next());
    let Some(k) = c.map(classe) else { return b..b };
    let a = t[..b].char_indices().rev().take_while(|(_, c)| classe(*c) == k).last().map_or(b, |(i, _)| i);
    let z = t[b..].char_indices().find(|(_, c)| classe(*c) != k).map_or(t.len(), |(i, _)| b + i);
    a..z
}

type Letras = Vec<(char, Est)>;

fn letras(l: &md::Linha) -> Letras {
    l.cars.iter().map(|c| (c.c, c.e)).collect()
}

fn igual(l: &md::Linha, cs: &[(char, Est)], links: &[String]) -> bool {
    let url = |n: u16, l: &[String]| (n != 0).then(|| l.get(n as usize - 1).cloned());
    l.cars.len() == cs.len() && l.cars.iter().zip(cs).all(|(a, b)| a.c == b.0 && a.e.f == b.1.f && url(a.e.link, &l.links) == url(b.1.link, links))
}

impl Editor {
    pub fn novo(t: String) -> Self {
        let mut e = Editor {
            t: String::new(),
            ini: vec![0],
            cont: vec![false],
            ncont: 0,
            cur: 0,
            anc: 0,
            fim: false,
            meta: None,
            formatado: false,
            ctxs: vec![],
            pend: None,
            desfeito: vec![],
            refeito: vec![],
            junta: false,
            rev: 0,
            alt: vec![0.0],
            tops: vec![],
            tops_ok: false,
            sx: 0.0,
            sy: 0.0,
            cache: HashMap::new(),
            quadro: 0,
            tabs: HashMap::new(),
            p: None,
            larg: 0.0,
        };
        e.carrega(t);
        e
    }

    /// Troca o texto inteiro (abrir, recarregar): esquece o desfazer.
    pub fn carrega(&mut self, t: String) {
        self.t = t;
        self.refaz_linhas();
        (self.cur, self.anc, self.sx, self.sy) = (0, 0, 0.0, 0.0);
        self.desfeito.clear();
        self.refeito.clear();
        self.junta = false;
    }

    fn refaz_linhas(&mut self) {
        (self.ini, self.cont) = parte(&self.t, 0);
        self.ncont = self.cont.iter().filter(|c| **c).count();
        self.alt = vec![0.0; self.ini.len()];
        self.mudou();
    }

    fn mudou(&mut self) {
        self.tops_ok = false;
        self.rev += 1;
        self.meta = None;
        self.ctxs = if self.formatado { self.contextos() } else { vec![] };
    }

    fn contextos(&self) -> Vec<Ctx> {
        md::contextos((0..self.ini.len()).map(|i| self.linha(i)))
    }

    pub fn texto(&self) -> &str {
        &self.t
    }
    pub fn linhas(&self) -> usize {
        self.ini.len() - self.ncont
    }
    fn n(&self) -> usize {
        self.ini.len()
    }
    fn fim_de(&self, i: usize) -> usize {
        self.ini.get(i + 1).map_or(self.t.len(), |z| z - !self.cont[i + 1] as usize)
    }
    fn linha(&self, i: usize) -> &str {
        &self.t[self.ini[i]..self.fim_de(i)]
    }
    fn linha_de(&self, o: usize) -> usize {
        self.ini.partition_point(|&s| s <= o).saturating_sub(1)
    }
    fn ctx(&self, i: usize) -> Option<Ctx> {
        self.formatado.then(|| self.ctxs.get(i).copied().unwrap_or(Ctx::Normal))
    }
    fn vis(&self, i: usize) -> Vis {
        Vis::nova(self.linha(i), self.ctx(i))
    }
    fn escondida(&self, i: usize) -> bool {
        matches!(self.ctx(i), Some(Ctx::TabDelim(_)))
    }

    pub fn selecao(&self) -> Range<usize> {
        self.cur.min(self.anc)..self.cur.max(self.anc)
    }
    pub fn tem_selecao(&self) -> bool {
        self.cur != self.anc
    }
    /// Texto selecionado, como aparece.
    pub fn selecionado(&self) -> String {
        self.copia().0
    }

    /// (linha, coluna) a partir de 1.
    pub fn posicao(&self) -> (usize, usize) {
        let mut i = self.linha_de(self.cur);
        let real = i - if self.ncont == 0 { 0 } else { self.cont[..=i].iter().filter(|c| **c).count() };
        let mut col = 1;
        if self.formatado {
            let v = self.vis(i);
            return (real + 1, v.txt[..v.de_origem(self.cur - self.ini[i])].chars().count() + 1);
        }
        let fim = self.cur;
        while self.cont[i] {
            i -= 1;
        }
        col += self.t[self.ini[i]..fim].chars().count();
        (real + 1, col)
    }

    pub fn inicio_da_linha(&self, n: usize) -> Option<usize> {
        if n == 0 || n > self.linhas() {
            return None;
        }
        if self.ncont == 0 {
            return self.ini.get(n - 1).copied();
        }
        self.ini.iter().zip(&self.cont).filter(|(_, c)| !**c).nth(n - 1).map(|(s, _)| *s)
    }

    // ---------------------------------------------------- mudanças

    fn troca(&mut self, r: Range<usize>, novo: &str) {
        let mut a = self.linha_de(r.start);
        while self.cont[a] {
            a -= 1;
        }
        let mut z = self.linha_de(r.end) + 1;
        while z < self.n() && self.cont[z] {
            z += 1;
        }
        let ini = self.ini[a];
        let fim_velho = self.ini.get(z).map_or(self.t.len(), |s| s - 1);
        let d = novo.len() as isize - r.len() as isize;
        self.t.replace_range(r, novo);
        let fim = (fim_velho as isize + d) as usize;
        let (li, lc) = parte(&self.t[ini..fim], ini);
        self.ncont = self.ncont + lc.iter().filter(|c| **c).count() - self.cont[a..z].iter().filter(|c| **c).count();
        if d != 0 {
            self.ini[z..].iter_mut().for_each(|s| *s = (*s as isize + d) as usize);
        }
        // Guarda a altura das linhas que só mudaram por dentro: a rolagem não pula.
        let velhas = self.alt[a..z].to_vec();
        let alts: Vec<f32> = (0..li.len()).map(|k| if li.len() == velhas.len() { velhas[k] } else { 0.0 }).collect();
        self.alt.splice(a..z, alts);
        self.cont.splice(a..z, lc);
        self.ini.splice(a..z, li);
    }

    /// Aplica trocas (em ordem, sem sobreposição) como um passo de desfazer.
    fn aplica(&mut self, muds: Vec<(Range<usize>, String)>, depois: (usize, usize), acao: Acao) {
        let muds: Vec<_> = muds.into_iter().filter(|(r, n)| self.t[r.clone()] != **n).collect();
        let antes = (self.anc, self.cur);
        if !muds.is_empty() {
            let lista: Vec<Mud> = muds.iter().map(|(r, n)| Mud { at: r.start, velho: self.t[r.clone()].to_string(), novo: n.clone() }).collect();
            for (r, n) in muds.iter().rev() {
                self.troca(r.clone(), n);
            }
            self.refeito.clear();
            let junta = self.junta && acao != Acao::Outra && lista.len() == 1;
            let colou = junta
                && self.desfeito.last_mut().is_some_and(|p| {
                    if p.acao != acao || p.muds.len() != 1 || p.depois != antes {
                        return false;
                    }
                    let (u, m) = (&mut p.muds[0], &lista[0]);
                    if acao == Acao::Digita && u.velho.is_empty() && m.velho.is_empty() && m.at == u.at + u.novo.len() {
                        // Palavra nova, passo novo.
                        if u.novo.ends_with(char::is_whitespace) && !m.novo.starts_with(char::is_whitespace) || m.novo.contains('\n') {
                            return false;
                        }
                        u.novo.push_str(&m.novo);
                        p.depois = depois;
                        return true;
                    }
                    if acao == Acao::Apaga && u.novo.is_empty() && m.novo.is_empty() {
                        if m.at + m.velho.len() == u.at {
                            u.velho.insert_str(0, &m.velho);
                            u.at = m.at;
                        } else if m.at == u.at {
                            u.velho.push_str(&m.velho);
                        } else {
                            return false;
                        }
                        p.depois = depois;
                        return true;
                    }
                    false
                });
            if !colou {
                self.desfeito.push(Passo { muds: lista, antes, depois, acao });
                let peso = |p: &Passo| p.muds.iter().map(|m| m.velho.len() + m.novo.len() + 64).sum::<usize>();
                let mut soma: usize = self.desfeito.iter().map(peso).sum();
                while soma > MAX_DESFAZER && self.desfeito.len() > 1 {
                    soma -= peso(&self.desfeito.remove(0));
                }
            }
            self.mudou();
        }
        self.junta = acao != Acao::Outra;
        (self.anc, self.cur) = depois;
        self.fim = false;
        self.meta = None;
    }

    pub fn pode_desfazer(&self) -> bool {
        !self.desfeito.is_empty()
    }
    pub fn pode_refazer(&self) -> bool {
        !self.refeito.is_empty()
    }

    pub fn desfaz(&mut self) {
        let Some(p) = self.desfeito.pop() else { return };
        for m in &p.muds {
            self.troca(m.at..m.at + m.novo.len(), &m.velho);
        }
        self.mudou();
        (self.anc, self.cur) = p.antes;
        self.solta();
        self.refeito.push(p);
    }

    pub fn refaz(&mut self) {
        let Some(p) = self.refeito.pop() else { return };
        for m in p.muds.iter().rev() {
            self.troca(m.at..m.at + m.velho.len(), &m.novo);
        }
        self.mudou();
        (self.anc, self.cur) = p.depois;
        self.solta();
        self.desfeito.push(p);
    }

    /// Movimento do cursor encerra o que estava sendo digitado.
    fn solta(&mut self) {
        self.junta = false;
        self.pend = None;
        self.fim = false;
        self.meta = None;
    }

    pub fn marca(&mut self, a: usize, b: usize) {
        let lim = |mut x: usize| {
            x = x.min(self.t.len());
            while !self.t.is_char_boundary(x) {
                x -= 1;
            }
            x
        };
        (self.anc, self.cur) = (lim(a), lim(b));
        self.solta();
    }

    pub fn tudo(&mut self) {
        self.marca(0, self.t.len());
    }

    /// Troca um trecho do arquivo (substituir, corrigir palavra).
    pub fn substitui(&mut self, trocas: Vec<(Range<usize>, String)>) {
        let Some((r, n)) = trocas.last() else { return };
        let d: isize = trocas[..trocas.len() - 1].iter().map(|(r, n)| n.len() as isize - r.len() as isize).sum();
        let c = (r.start as isize + d) as usize + n.len();
        self.aplica(trocas, (c, c), Acao::Outra);
    }

    /// Correção automática de uma palavra que acabou de ser digitada: o cursor não sai do lugar.
    pub fn corrige(&mut self, r: Range<usize>, novo: &str) {
        if r.end > self.cur || self.tem_selecao() {
            return;
        }
        let c = self.cur + novo.len() - r.len();
        self.aplica(vec![(r, novo.to_string())], (c, c), Acao::Outra);
    }

    pub fn formata_visao(&mut self, liga: bool) {
        if self.formatado != liga {
            self.formatado = liga;
            self.cache.clear();
            self.alt.iter_mut().for_each(|a| *a = 0.0);
            let r = self.rev;
            self.mudou();
            self.rev = r;
            self.solta();
        }
    }

    // ---------------------------------------------------- digitar e apagar

    pub fn digita(&mut self, s: &str) {
        let s = s.replace("\r\n", "\n").replace('\r', "\n");
        if s.is_empty() {
            return;
        }
        let junto = s.graphemes(true).count() == 1;
        let ac = if junto { Acao::Digita } else { Acao::Outra };
        if !self.formatado {
            let r = self.selecao();
            let c = r.start + s.len();
            return self.aplica(vec![(r, s)], (c, c), ac);
        }
        let pend = self.pend;
        if self.tem_selecao() {
            self.apaga_selecao();
            self.junta = false;
        }
        let i = self.linha_de(self.cur);
        let (a, z) = (self.ini[i], self.fim_de(i));
        let rel = self.cur - a;
        let l = self.t[a..z].to_string();
        let ctx = self.ctxs[i];
        let m = md::le(&l, ctx);
        let s = if m.tipo.tabela() { s.replace('\n', " ").replace('|', "\\|") } else { s };
        if m.tipo == Tipo::TabDelim {
            return;
        }
        let k = m.cars.partition_point(|c| c.fim as usize <= rel);
        let antes = k.checked_sub(1).map(|k| m.cars[k]);
        let est = match (pend, antes) {
            (Some(f), _) => Est { f, link: 0 },
            // Escrevendo depois da marca que fecha: já saiu do estilo.
            (None, Some(c)) if c.fim as usize == rel => {
                // No fim de um link, o que vem depois não é link.
                let sai = m.cars.get(k).is_none_or(|n| n.e.link != c.e.link);
                Est { f: c.e.f, link: if sai { 0 } else { c.e.link } }
            }
            (None, Some(_)) => Est::default(),
            (None, None) => m.cars.first().filter(|c| c.ini as usize == rel && rel > m.prefixo).map(|c| Est { f: c.e.f, link: 0 }).unwrap_or_default(),
        };
        let sinal = s.chars().any(|c| matches!(c, '*' | '_' | '~' | '`' | '[' | ']' | '(' | ')' | '\\' | '\n'));
        let cru = format!("{}{s}{}", &l[..rel], &l[rel..]);
        if s.contains('\n') || (pend.is_none() && (est == Est::default() && antes.is_none_or(|c| c.e.link == 0) || sinal)) {
            let c = self.cur + s.len();
            self.aplica(vec![(self.cur..self.cur, s)], (c, c), ac);
            return;
        }
        let mut cs = letras(&m);
        // Espaço entre dois trechos do mesmo estilo também é do estilo.
        let mut j = k;
        while j > 0 && est.f != 0 && cs[j - 1].0.is_whitespace() && cs[j - 1].1.f == 0 {
            j -= 1;
        }
        if j > 0 && j < k && cs[j - 1].1.f == est.f {
            cs[j..k].iter_mut().for_each(|c| c.1.f = est.f);
        }
        let n = s.chars().count();
        cs.splice(k..k, s.chars().map(|c| (c, est)));
        let v = md::le(&cru, ctx);
        let (nova, m2) = if igual(&v, &cs, &m.links) {
            (cru, v)
        } else {
            let t = md::escreve_linha(m.tipo, &l[..m.prefixo], &cs, &m.links);
            let v = md::le(&t, ctx);
            (t, v)
        };
        let c = a + m2.cars.get(k + n - 1).map_or(nova.len(), |c| c.fim as usize);
        // Só o miolo que mudou entra no desfazer (é o que permite juntar letras).
        let mud = if nova.len() == l.len() + s.len() && nova[..rel] == l[..rel] && nova[rel..].starts_with(&s) { (self.cur..self.cur, s.clone()) } else { (a..z, nova) };
        self.aplica(vec![mud], (c, c), ac);
        // Depois de um espaço, a próxima letra continua no estilo.
        if est.f != 0 && (pend.is_some() || s.ends_with(char::is_whitespace)) {
            self.pend = Some(est.f);
        }
    }

    pub fn cola(&mut self, s: &str) {
        self.junta = false;
        self.digita(s);
        self.junta = false;
    }

    /// Linha `i` sem as letras do arquivo em `[a, b]` (posições na linha).
    fn sem(&self, i: usize, a: usize, b: usize) -> String {
        let l = self.linha(i);
        let ctx = self.ctxs[i];
        let m = md::le(l, ctx);
        let fica = |c: &md::Car| c.c == CELULA || !(c.ini as usize >= a && c.fim as usize <= b);
        let cs: Letras = m.cars.iter().filter(|c| fica(c)).map(|c| (c.c, c.e)).collect();
        let mut s = String::new();
        let mut pos = 0;
        let mut junta = None;
        for c in m.cars.iter().filter(|c| !fica(c)) {
            s.push_str(&l[pos..c.ini as usize]);
            pos = c.fim as usize;
            junta = Some(s.len());
        }
        s.push_str(&l[pos..]);
        // Marcas que ficaram vazias somem.
        if let Some(mut p) = junta {
            while let Some(k) = ["***", "**", "~~", "__", "*", "_", "`"].iter().find(|k| s[..p].ends_with(**k) && s[p..].starts_with(**k)) {
                s.replace_range(p - k.len()..p + k.len(), "");
                p -= k.len();
            }
            if s[..p].ends_with('[') && s[p..].starts_with("](") {
                if let Some(f) = s[p..].find(')') {
                    s.replace_range(p - 1..p + f + 1, "");
                }
            }
        }
        if igual(&md::le(&s, ctx), &cs, &m.links) { s } else { md::escreve_linha(m.tipo, &l[..m.prefixo], &cs, &m.links) }
    }

    fn apaga_selecao(&mut self) {
        let r = self.selecao();
        if !self.formatado {
            return self.aplica(vec![(r.clone(), String::new())], (r.start, r.start), Acao::Outra);
        }
        let (la, lb) = (self.linha_de(r.start), self.linha_de(r.end));
        let (ra, rb) = (r.start - self.ini[la], r.end - self.ini[lb]);
        let va = self.vis(la).de_origem(ra);
        let onde = |s: &Self, t: &str, ctx: Ctx| s.ini[la] + Vis::nova(t, Some(ctx)).origem(va);
        if la == lb {
            let n = self.sem(la, ra, rb);
            let c = onde(self, &n, self.ctxs[la]);
            return self.aplica(vec![(self.ini[la]..self.fim_de(la), n)], (c, c), Acao::Outra);
        }
        let tab = |i: usize| !matches!(self.ctxs[i], Ctx::Normal | Ctx::Cerca | Ctx::Codigo);
        if tab(la) || tab(lb) {
            // Linha inteira sai; pedaço de tabela só esvazia as células.
            let mut muds = Vec::new();
            for i in la..=lb {
                let (a, z) = (self.ini[i], self.fim_de(i));
                let v = self.vis(i);
                let (x, y) = (if i == la { va } else { 0 }, if i == lb { v.de_origem(rb) } else { v.txt.len() });
                let mut toda = x == 0 && y == v.txt.len() && !(i == lb && rb == 0);
                if let Ctx::TabCab(t) | Ctx::TabDelim(t) = self.ctxs[i] {
                    let fim = (t as usize..self.n()).take_while(|k| matches!(self.ctxs[*k], Ctx::TabCab(q) | Ctx::TabDelim(q) | Ctx::TabLin(q) if q == t)).last().unwrap_or(i);
                    toda = toda && t as usize >= la && (lb > fim || lb == fim && self.fim_de(lb) - self.ini[lb] <= rb + 2) && (t as usize > la || va == 0);
                }
                if toda {
                    muds.push((if i > 0 { a - 1..z } else { a..(z + 1).min(self.t.len()) }, String::new()));
                } else if !self.escondida(i) {
                    muds.push((a..z, self.sem(i, if i == la { ra } else { 0 }, if i == lb { rb } else { z - a })));
                }
            }
            let c = muds.first().map_or(r.start, |m| if m.1.is_empty() { m.0.start } else { self.ini[la] + ra.min(m.1.len()) });
            self.aplica(muds, (c, c), Acao::Outra);
            self.anc = self.cur.min(self.t.len());
            self.cur = self.anc;
            return;
        }
        let (l1, l2) = (self.linha(la).to_string(), self.linha(lb).to_string());
        let (m1, m2) = (md::le(&l1, self.ctxs[la]), md::le(&l2, self.ctxs[lb]));
        let e1 = self.sem(la, ra, l1.len());
        let e2 = self.sem(lb, 0, rb);
        let p2 = md::le(&e2, self.ctxs[lb]).prefixo.min(e2.len());
        let cru = if rb == 0 { format!("{e1}{l2}") } else { format!("{e1}{}", &e2[p2..]) };
        let mut links = m1.links.clone();
        let mut cs: Letras = m1.cars.iter().filter(|c| c.fim as usize <= ra).map(|c| (c.c, c.e)).collect();
        links.extend(m2.links.iter().cloned());
        let mais = m1.links.len() as u16;
        cs.extend(m2.cars.iter().filter(|c| c.ini as usize >= rb).map(|c| (c.c, Est { f: c.e.f, link: if c.e.link == 0 { 0 } else { c.e.link + mais } })));
        let nova = if igual(&md::le(&cru, self.ctxs[la]), &cs, &links) { cru } else { md::escreve_linha(m1.tipo, &l1[..m1.prefixo], &cs, &links) };
        let c = onde(self, &nova, self.ctxs[la]);
        self.aplica(vec![(self.ini[la]..self.fim_de(lb), nova)], (c, c), Acao::Outra);
    }

    pub fn apaga(&mut self, frente: bool, palavra: bool) {
        if self.tem_selecao() {
            return self.apaga_selecao();
        }
        let alvo = match (frente, palavra) {
            (false, false) => self.antes(self.cur),
            (true, false) => self.depois(self.cur),
            (false, true) => self.palavra_antes(self.cur),
            (true, true) => self.palavra_depois(self.cur),
        };
        let r = alvo.min(self.cur)..alvo.max(self.cur);
        if !self.formatado {
            // Volta uma letra por vez dentro de um grupo (acento separado), como no original.
            return self.aplica(vec![(r.clone(), String::new())], (r.start, r.start), Acao::Apaga);
        }
        let i = self.linha_de(self.cur);
        let v = self.vis(i);
        let b = v.de_origem(self.cur - self.ini[i]);
        let (a, z) = (self.ini[i], self.fim_de(i));
        if !frente && b == 0 {
            if v.tipo == Tipo::Regra {
                return self.aplica(vec![(a..z, String::new())], (a, a), Acao::Outra);
            }
            if v.tipo.tabela() {
                return;
            }
            let pre = v.origem(0);
            if v.tipo != Tipo::Par && v.tipo != Tipo::Codigo && v.tipo != Tipo::Cerca {
                let tira = if v.tipo.lista() && v.recuo >= 2 { 0..2 } else { 0..md::le(self.linha(i), self.ctxs[i]).prefixo };
                let c = a + pre - tira.len();
                return self.aplica(vec![(a + tira.start..a + tira.end, String::new())], (c, c), Acao::Outra);
            }
            if i == 0 {
                return;
            }
            let ant = self.vis(i - 1);
            if ant.tipo.tabela() {
                let c = self.antes(self.cur);
                if z == a {
                    return self.aplica(vec![(a - 1..a, String::new())], (c, c), Acao::Outra);
                }
                return self.marca(c, c);
            }
            if ant.tipo == Tipo::Regra {
                let p = self.ini[i - 1];
                return self.aplica(vec![(p..a, String::new())], (p, p), Acao::Outra);
            }
            return self.aplica(vec![(a - 1..a, String::new())], (a - 1, a - 1), Acao::Outra);
        }
        if frente && b == v.txt.len() {
            if v.tipo.tabela() || i + 1 >= self.n() || self.vis(i + 1).tipo.tabela() {
                return;
            }
            let p = md::le(self.linha(i + 1), self.ctxs[i + 1]).prefixo;
            return self.aplica(vec![(z..z + 1 + p, String::new())], (self.cur, self.cur), Acao::Outra);
        }
        if v.tipo.tabela() {
            let lim = if frente { v.txt[b..].starts_with(CELULA) } else { v.txt[..b].ends_with(CELULA) };
            if lim {
                return;
            }
        }
        let j = self.linha_de(alvo);
        if j != i {
            return;
        }
        let vb = v.de_origem(alvo - a);
        let (x, y) = v.trecho(b.min(vb), b.max(vb));
        if &self.t[a + x..a + y] == &v.txt[b.min(vb)..b.max(vb)] {
            let n = self.sem(i, x, y);
            if n.len() + (y - x) == z - a && n[..x] == self.t[a..a + x] {
                return self.aplica(vec![(a + x..a + y, String::new())], (a + x, a + x), Acao::Apaga);
            }
            let c = a + Vis::nova(&n, Some(self.ctxs[i])).origem(b.min(vb));
            return self.aplica(vec![(a..z, n)], (c, c), Acao::Outra);
        }
        let n = self.sem(i, x, y);
        let c = a + Vis::nova(&n, Some(self.ctxs[i])).origem(b.min(vb));
        self.aplica(vec![(a..z, n)], (c, c), Acao::Outra);
    }

    pub fn enter(&mut self) {
        if !self.formatado {
            self.junta = false;
            return self.digita("\n");
        }
        if self.tem_selecao() {
            self.apaga_selecao();
        }
        let i = self.linha_de(self.cur);
        let (a, z) = (self.ini[i], self.fim_de(i));
        let l = self.t[a..z].to_string();
        let ctx = self.ctxs[i];
        let m = md::le(&l, ctx);
        let rel = self.cur - a;
        let recuo = " ".repeat(m.recuo);
        let pre = match m.tipo {
            Tipo::TabCab | Tipo::TabLin | Tipo::TabDelim => {
                let ult = !matches!(self.ctxs.get(i + if m.tipo == Tipo::TabCab { 2 } else { 1 }), Some(Ctx::TabLin(_)));
                if ult {
                    return self.tabela(Tab::LinhaAbaixo);
                }
                let c = self.ini[i + if m.tipo == Tipo::TabCab { 2 } else { 1 }];
                let c = c + self.vis(self.linha_de(c)).origem(0);
                return self.marca(c, c);
            }
            t if (t.lista() || t == Tipo::Citacao) && m.cars.is_empty() => {
                // Item vazio: sai da lista.
                return self.aplica(vec![(a..z, String::new())], (a, a), Acao::Outra);
            }
            Tipo::Marcador => format!("{recuo}{} ", &l[m.recuo..m.recuo + 1]),
            Tipo::Tarefa(_) => format!("{recuo}{} [ ] ", &l[m.recuo..m.recuo + 1]),
            Tipo::Numero => {
                let n: u64 = m.marca.trim_end_matches(['.', ')']).parse().unwrap_or(0);
                format!("{recuo}{}{} ", n + 1, if m.marca.ends_with(')') { ')' } else { '.' })
            }
            Tipo::Citacao => "> ".into(),
            Tipo::Codigo => l[..l.len() - l.trim_start().len()].to_string(),
            _ => String::new(),
        };
        let k = m.cars.partition_point(|c| c.fim as usize <= rel);
        let cs = letras(&m);
        let rel = if k == 0 { rel.min(m.cars.first().map_or(rel, |c| c.ini as usize)) } else { rel };
        let (e, d) = if k == 0 && m.cars.first().is_some_and(|c| c.ini as usize >= rel) { (l[..m.prefixo].to_string(), l[m.prefixo..].to_string()) } else { (l[..rel].to_string(), l[rel..].to_string()) };
        let cru = matches!(ctx, Ctx::Codigo | Ctx::Cerca) || igual(&md::le(&e, ctx), &cs[..k], &m.links) && igual(&md::le(&format!("- {d}"), ctx), &cs[k..], &m.links);
        let (e, d) = if cru {
            (e, d)
        } else {
            (md::escreve_linha(m.tipo, &l[..m.prefixo], &cs[..k], &m.links), md::escreve(&cs[k..], &m.links, false))
        };
        // No começo de um título, a linha nova é que fica em branco, em cima.
        let (e, pre) = if k == 0 && matches!(m.tipo, Tipo::Titulo(_)) && !m.cars.is_empty() { (String::new(), l[..m.prefixo].to_string()) } else { (e, pre) };
        let c0 = a + e.len() + 1 + pre.len();
        let c = c0 + md::le(&format!("{pre}{d}"), Ctx::Normal).cars.first().map_or(0, |c| c.ini as usize).saturating_sub(pre.len()).min(if cru { 0 } else { usize::MAX });
        self.aplica(vec![(a..z, format!("{e}\n{pre}{d}"))], (c, c), Acao::Outra);
    }

    /// Tab: célula seguinte, nível da lista ou tabulação.
    pub fn tab(&mut self, volta: bool) {
        if !self.formatado {
            if !volta {
                self.digita("\t");
            }
            return;
        }
        let i = self.linha_de(self.cur);
        let v = self.vis(i);
        if v.tipo.tabela() {
            let b = v.de_origem(self.cur - self.ini[i]);
            let alvo = if volta { v.txt[..b].rfind(CELULA).map(|k| v.txt[..k].rfind(CELULA).map_or(0, |q| q + 1)) } else { v.txt[b..].find(CELULA).map(|k| b + k + 1) };
            if let Some(k) = alvo {
                let c = self.ini[i] + v.origem(k);
                return self.marca(c, c);
            }
            let mut j = i as isize;
            loop {
                j += if volta { -1 } else { 1 };
                match usize::try_from(j).ok().and_then(|j| self.ctxs.get(j)) {
                    Some(Ctx::TabDelim(_)) => continue,
                    Some(Ctx::TabLin(_) | Ctx::TabCab(_)) => {
                        let v = self.vis(j as usize);
                        let k = if volta { v.txt.rfind(CELULA).map_or(0, |q| q + 1) } else { 0 };
                        let c = self.ini[j as usize] + v.origem(k);
                        return self.marca(c, c);
                    }
                    _ => return if volta { () } else { self.tabela(Tab::LinhaAbaixo) },
                }
            }
        }
        let r = self.selecao();
        let (la, lb) = (self.linha_de(r.start), self.linha_de(r.end));
        let listas: Vec<usize> = (la..=lb).filter(|i| self.vis(*i).tipo.lista()).collect();
        if listas.is_empty() {
            if !volta {
                self.digita("\t");
            }
            return;
        }
        let muds: Vec<_> = listas
            .iter()
            .filter_map(|i| {
                let a = self.ini[*i];
                let n = self.linha(*i).bytes().take_while(|b| *b == b' ').count().min(2);
                if !volta { Some((a..a, "  ".to_string())) } else { (n > 0).then(|| (a..a + n, String::new())) }
            })
            .collect();
        let anda = |p: usize| muds.iter().filter(|(r, _)| r.start <= p).fold(p as isize, |s, (r, n)| s + n.len() as isize - r.len() as isize).max(0) as usize;
        let d = (anda(self.anc), anda(self.cur));
        self.aplica(muds, d, Acao::Outra);
    }

    /// (texto mostrado, Markdown) do trecho selecionado.
    pub fn copia(&self) -> (String, String) {
        let r = self.selecao();
        if !self.formatado {
            let t = self.t[r].to_string();
            return (t.clone(), t);
        }
        let (la, lb) = (self.linha_de(r.start), self.linha_de(r.end));
        let (mut t, mut m) = (Vec::new(), Vec::new());
        for i in la..=lb {
            let l = md::le(self.linha(i), self.ctxs[i]);
            let (a, z) = (r.start.max(self.ini[i]) - self.ini[i], r.end.min(self.fim_de(i)) - self.ini[i]);
            if i > la && i < lb || (i > la && z == self.linha(i).len()) {
                m.push(self.linha(i).to_string());
            } else {
                let cs: Letras = l.cars.iter().filter(|c| c.ini as usize >= a && c.fim as usize <= z).map(|c| (c.c, c.e)).collect();
                let toda = cs.len() == l.cars.len() && (i > la || !cs.is_empty());
                m.push(if l.tipo.tabela() && la == lb {
                    cs.iter().map(|c| if c.0 == CELULA { '\t' } else { c.0 }).collect()
                } else {
                    md::escreve_linha(if toda || i > la { l.tipo } else { Tipo::Par }, if toda || i > la { &self.linha(i)[..l.prefixo] } else { "" }, &cs, &l.links)
                });
            }
            if l.tipo != Tipo::TabDelim {
                let s: String = l.cars.iter().filter(|c| c.ini as usize >= a && c.fim as usize <= z).map(|c| if c.c == CELULA { '\t' } else { c.c }).collect();
                t.push(s);
            }
        }
        (t.join("\n"), m.join("\n"))
    }

    // ---------------------------------------------------- formatação

    fn ctx_de(&self, i: usize, todos: &[Ctx]) -> Ctx {
        todos.get(i).copied().unwrap_or(Ctx::Normal)
    }

    /// Marcas ligadas no cursor (ou em toda a seleção) e o tipo da linha.
    pub fn estilo_atual(&self) -> (u8, Tipo, bool) {
        let i = self.linha_de(self.cur);
        let ctx = if self.formatado { self.ctxs[i] } else { Ctx::Normal };
        let m = md::le(self.linha(i), ctx);
        let r = self.selecao();
        let a = self.ini[i];
        let (x, y) = (r.start.max(a) - a, r.end.min(self.fim_de(i)).max(a) - a);
        let f = if let Some(p) = self.pend {
            p
        } else if x < y {
            let mut cs = m.cars.iter().filter(|c| c.ini as usize >= x && c.fim as usize <= y && !c.c.is_whitespace()).peekable();
            if cs.peek().is_none() { 0 } else { cs.fold(255, |s, c| s & c.e.f) }
        } else {
            m.cars.iter().rev().find(|c| c.fim as usize <= x).filter(|c| c.fim as usize == x || m.cars.iter().any(|n| n.ini as usize >= x && n.e.f == c.e.f && n.ini > c.fim)).map_or(0, |c| c.e.f)
        };
        let link = m.cars.iter().any(|c| c.e.link != 0 && c.ini as usize <= x && c.fim as usize >= x);
        (f & 15, m.tipo, link)
    }

    pub fn alterna(&mut self, bit: u8) {
        if !self.tem_selecao() {
            if self.formatado {
                let f = self.pend.unwrap_or(self.estilo_atual().0);
                self.pend = Some(f ^ bit);
            } else {
                let mk = match bit {
                    md::NEGRITO => "**",
                    md::ITALICO => "*",
                    md::TACHADO => "~~",
                    _ => "`",
                };
                let c = self.cur;
                self.aplica(vec![(c..c, format!("{mk}{mk}"))], (c + mk.len(), c + mk.len()), Acao::Outra);
            }
            return;
        }
        self.reescreve(|cs| {
            let cheias = cs.iter().filter(|c| c.2 && !c.0.is_whitespace());
            let todas = cheias.clone().count() > 0 && cheias.clone().all(|c| c.1.f & bit != 0);
            for c in cs.iter_mut().filter(|c| c.2 && c.0 != CELULA) {
                if todas {
                    c.1.f &= !bit;
                } else {
                    c.1.f |= bit;
                }
            }
        });
    }

    /// Passa as letras das linhas tocadas (com a marca de selecionada) por `f` e grava de volta.
    fn reescreve(&mut self, f: impl Fn(&mut Vec<(char, Est, bool)>)) {
        let r = self.selecao();
        let todos = if self.formatado { self.ctxs.clone() } else { self.contextos() };
        let (la, lb) = (self.linha_de(r.start), self.linha_de(r.end));
        // "Todas ligadas?" vale para a seleção inteira, não linha a linha.
        let mut tudo: Vec<(char, Est, bool)> = Vec::new();
        let mut linhas = Vec::new();
        for i in la..=lb {
            let m = md::le(self.linha(i), self.ctx_de(i, &todos));
            if matches!(m.tipo, Tipo::Cerca | Tipo::Codigo | Tipo::Regra | Tipo::TabDelim) {
                continue;
            }
            let (a, z) = (r.start.max(self.ini[i]) - self.ini[i], r.end.min(self.fim_de(i)).max(self.ini[i]) - self.ini[i]);
            let de = tudo.len();
            tudo.extend(m.cars.iter().map(|c| (c.c, c.e, c.ini as usize >= a && c.fim as usize <= z)));
            linhas.push((i, m, de..tudo.len()));
        }
        let antes = tudo.clone();
        f(&mut tudo);
        let mut muds = Vec::new();
        let (mut sa, mut sb) = (None, None);
        let mut d = 0isize;
        for (i, m, q) in linhas {
            let l = self.linha(i);
            let base = (self.ini[i] as isize + d) as usize;
            let cs: Letras = tudo[q.clone()].iter().map(|c| (c.0, c.1)).collect();
            let nova = if tudo[q.clone()] == antes[q.clone()] { l.to_string() } else { md::escreve_linha(m.tipo, &l[..m.prefixo], &cs, &m.links) };
            let v = md::le(&nova, self.ctx_de(i, &todos));
            for (c, t) in v.cars.iter().zip(&tudo[q]) {
                if t.2 {
                    sa.get_or_insert(base + c.ini as usize);
                    sb = Some(base + c.fim as usize);
                }
            }
            d += nova.len() as isize - l.len() as isize;
            muds.push((self.ini[i]..self.fim_de(i), nova));
        }
        let (a, b) = (sa.unwrap_or(r.start), sb.unwrap_or(r.end));
        self.aplica(muds, if self.cur < self.anc { (b, a) } else { (a, b) }, Acao::Outra);
    }

    /// Troca o tipo das linhas selecionadas; já sendo todas desse tipo, volta a texto comum.
    pub fn bloco(&mut self, t: Tipo) {
        let todos = if self.formatado { self.ctxs.clone() } else { self.contextos() };
        let r = self.selecao();
        let (la, lb) = (self.linha_de(r.start), self.linha_de(r.end));
        let ls: Vec<(usize, md::Linha)> = (la..=lb).map(|i| (i, md::le(self.linha(i), self.ctx_de(i, &todos)))).filter(|(_, m)| !m.tipo.tabela() && !matches!(m.tipo, Tipo::Cerca | Tipo::Codigo | Tipo::Regra)).collect();
        let mesmo = |a: Tipo| a == t || (matches!(t, Tipo::Tarefa(_)) && matches!(a, Tipo::Tarefa(_)));
        let volta = !ls.is_empty() && ls.iter().all(|(_, m)| mesmo(m.tipo));
        let mut n = 0;
        let (mut anc, mut cur) = (self.anc as isize, self.cur as isize);
        let mut muds = Vec::new();
        for (i, m) in &ls {
            n += 1;
            let rec = if t.lista() { " ".repeat(m.recuo) } else { String::new() };
            let pre = match t {
                _ if volta => String::new(),
                Tipo::Titulo(k) => format!("{} ", "#".repeat(k as usize)),
                Tipo::Marcador => format!("{rec}- "),
                Tipo::Numero => format!("{rec}{n}. "),
                Tipo::Tarefa(_) => format!("{rec}- [ ] "),
                Tipo::Citacao => "> ".into(),
                _ => String::new(),
            };
            let a = self.ini[*i];
            let d = pre.len() as isize - m.prefixo as isize;
            for p in [(self.anc, &mut anc), (self.cur, &mut cur)] {
                if p.0 >= a + m.prefixo {
                    *p.1 += d;
                } else if p.0 >= a {
                    *p.1 += a as isize + pre.len() as isize - p.0 as isize;
                }
            }
            muds.push((a..a + m.prefixo, pre));
        }
        self.aplica(muds, (anc.max(0) as usize, cur.max(0) as usize), Acao::Outra);
    }

    pub fn limpa_formatacao(&mut self) {
        let todos = if self.formatado { self.ctxs.clone() } else { self.contextos() };
        let r = self.selecao();
        let (la, lb) = (self.linha_de(r.start), self.linha_de(r.end));
        if self.tem_selecao() && la == lb {
            // Só o pedaço escolhido; o tipo da linha fica.
            let l = md::le(self.linha(la), self.ctx_de(la, &todos));
            let a = self.ini[la];
            let toda = l.cars.iter().all(|c| c.ini as usize >= r.start - a && c.fim as usize <= r.end - a);
            if !toda {
                return self.reescreve(|cs| cs.iter_mut().filter(|c| c.2).for_each(|c| c.1 = Est::default()));
            }
        }
        let mut muds = Vec::new();
        for i in la..=lb {
            muds.push((self.ini[i]..self.fim_de(i), md::limpa(self.linha(i), self.ctx_de(i, &todos))));
        }
        let ini = self.ini[la];
        let fim = ini + muds.iter().map(|m| m.1.len() + 1).sum::<usize>() - 1;
        let tinha = self.tem_selecao();
        self.aplica(muds, if tinha { (ini, fim) } else { (fim, fim) }, Acao::Outra);
    }

    /// Link sob o cursor (ou a seleção): (trecho no arquivo, texto, endereço).
    pub fn link_em(&self, o: usize) -> Option<(Range<usize>, String, String)> {
        let i = self.linha_de(o);
        let ctx = if self.formatado { self.ctxs[i] } else { Ctx::Normal };
        let m = md::le(self.linha(i), ctx);
        let a = self.ini[i];
        let n = m.cars.iter().find(|c| c.e.link != 0 && a + c.ini as usize <= o && a + c.fim as usize >= o)?.e.link;
        let cs: Vec<_> = m.cars.iter().filter(|c| c.e.link == n).collect();
        let u = m.links[n as usize - 1].clone();
        Some((a + cs[0].ini as usize..a + cs.last()?.fim as usize, cs.iter().map(|c| c.c).collect(), u))
    }

    /// Põe, troca ou (endereço vazio) tira o link da seleção.
    pub fn poe_link(&mut self, t: &str, u: &str) {
        let r = if self.tem_selecao() { self.selecao() } else { self.link_em(self.cur).map_or(self.cur..self.cur, |l| l.0) };
        let i = self.linha_de(r.start);
        if self.linha_de(r.end) != i {
            return;
        }
        let todos = if self.formatado { self.ctxs.clone() } else { self.contextos() };
        let ctx = self.ctx_de(i, &todos);
        let l = self.linha(i).to_string();
        let mut m = md::le(&l, ctx);
        let a = self.ini[i];
        let (x, y) = (m.cars.partition_point(|c| (c.fim as usize) <= r.start - a), m.cars.partition_point(|c| (c.fim as usize) <= r.end - a));
        let f = m.cars.get(x).filter(|_| x < y).map_or(0, |c| c.e.f);
        let mut cs = letras(&m);
        m.links.push(u.to_string());
        let e = Est { f, link: if u.is_empty() { 0 } else { m.links.len() as u16 } };
        let t = t.replace(['\n', '\r'], " ");
        cs.splice(x..y, t.chars().map(|c| (c, e)));
        let nova = md::escreve_linha(m.tipo, &l[..m.prefixo], &cs, &m.links);
        let v = md::le(&nova, ctx);
        let c = a + v.cars.get(x + t.chars().count()).map_or(nova.len(), |c| c.ini as usize);
        self.aplica(vec![(a..a + l.len(), nova)], (c, c), Acao::Outra);
    }

    /// Marca ou desmarca a tarefa da linha.
    fn tarefa(&mut self, i: usize) {
        let m = md::le(self.linha(i), self.ctxs[i]);
        if let Tipo::Tarefa(v) = m.tipo {
            let p = self.ini[i] + m.recuo + 3;
            let d = (self.anc, self.cur);
            self.aplica(vec![(p..p + 1, if v { " " } else { "x" }.into())], d, Acao::Outra);
        }
    }

    pub fn insere_tabela(&mut self, lin: usize, col: usize) {
        let i = self.linha_de(self.selecao().end);
        let vazia = self.linha(i).trim().is_empty();
        let p = if vazia { self.ini[i] } else { self.fim_de(i) };
        let fim = if vazia { self.fim_de(i) } else { p };
        let l = format!("|{}", "  |".repeat(col));
        let antes = if vazia && (i == 0 || self.linha(i - 1).trim().is_empty()) { "" } else if vazia { "\n" } else { "\n\n" };
        let mut s = format!("{antes}{l}\n|{}", " --- |".repeat(col));
        for _ in 1..lin.max(2) {
            s += &format!("\n{l}");
        }
        // Uma linha vazia depois, para dar para sair da tabela.
        if self.n() <= i + 1 || !self.linha(i + 1).trim().is_empty() {
            s.push('\n');
        }
        let c = p + antes.len() + 2;
        self.aplica(vec![(p..fim, s)], (c, c), Acao::Outra);
    }

    pub fn em_tabela(&self) -> bool {
        self.formatado && self.ctxs.get(self.linha_de(self.cur)).is_some_and(|c| !matches!(c, Ctx::Normal | Ctx::Cerca | Ctx::Codigo))
    }

    pub fn tabela(&mut self, o: Tab) {
        let i = self.linha_de(self.cur);
        let Some(Ctx::TabCab(t) | Ctx::TabDelim(t) | Ctx::TabLin(t)) = self.ctxs.get(i).copied() else { return };
        let t = t as usize;
        let fim = (t..self.n()).take_while(|k| matches!(self.ctxs[*k], Ctx::TabCab(q) | Ctx::TabDelim(q) | Ctx::TabLin(q) if q as usize == t)).last().unwrap_or(t);
        let mut ls: Vec<Vec<String>> = (t..=fim).map(|k| md::celulas(self.linha(k)).into_iter().map(|r| self.linha(k)[r].to_string()).collect()).collect();
        let n = ls[0].len();
        ls.iter_mut().for_each(|l| l.resize(n.max(l.len()), String::new()));
        let v = self.vis(i);
        let mut col = v.txt[..v.de_origem(self.cur - self.ini[i])].matches(CELULA).count();
        let mut lin = i - t;
        let vazia = || vec![String::new(); n];
        match o {
            Tab::LinhaAcima if lin >= 2 => ls.insert(lin, vazia()),
            // Acima do cabeçalho: o cabeçalho antigo desce.
            Tab::LinhaAcima => {
                let c = std::mem::replace(&mut ls[0], vazia());
                ls.insert(2, c);
                lin = 0;
            }
            Tab::LinhaAbaixo => {
                lin = lin.max(1) + 1;
                ls.insert(lin, vazia());
                col = 0;
            }
            Tab::ColunaAntes | Tab::ColunaDepois => {
                col += (o == Tab::ColunaDepois) as usize;
                for (k, l) in ls.iter_mut().enumerate() {
                    l.insert(col.min(l.len()), if k == 1 { "---".into() } else { String::new() });
                }
            }
            Tab::ExcluiLinha if ls.len() > 2 => {
                if lin < 2 {
                    if ls.len() < 4 && ls.len() != 3 {
                        return;
                    }
                    ls[0] = ls.remove(2);
                    lin = 0;
                } else {
                    ls.remove(lin);
                    lin = if lin < ls.len() { lin } else if ls.len() > 2 { ls.len() - 1 } else { 0 };
                }
            }
            Tab::ExcluiColuna if n > 1 => {
                ls.iter_mut().for_each(|l| {
                    if col < l.len() {
                        l.remove(col);
                    }
                });
                col = col.min(n - 2);
            }
            _ => ls.clear(),
        }
        let (a, z) = (self.ini[t], self.fim_de(fim));
        if ls.is_empty() {
            return self.aplica(vec![(a..z, String::new())], (a, a), Acao::Outra);
        }
        let txt: Vec<String> = ls.iter().map(|l| format!("|{}", l.iter().map(|c| format!(" {c} |")).collect::<String>())).collect();
        let antes: usize = txt[..lin].iter().map(|l| l.len() + 1).sum();
        let c = a + antes + md::celulas(&txt[lin]).get(col).map_or(1, |r| r.start);
        self.aplica(vec![(a..z, txt.join("\n"))], (c, c), Acao::Outra);
    }

    // ---------------------------------------------------- mover

    fn antes(&self, o: usize) -> usize {
        let mut i = self.linha_de(o);
        let v = self.vis(i);
        let mut b = v.de_origem(o - self.ini[i]);
        while b > 0 {
            b = v.txt[..b].grapheme_indices(true).next_back().map_or(0, |g| g.0);
            let r = self.ini[i] + v.origem(b);
            if r < o || (r == o && b == 0) {
                if r == o {
                    break;
                }
                return r;
            }
        }
        while i > 0 {
            i -= 1;
            if self.escondida(i) {
                continue;
            }
            let v = self.vis(i);
            let r = self.ini[i] + v.origem(v.txt.len());
            return if r == o { self.antes_na(i, &v) } else { r };
        }
        self.ini[0] + self.vis(0).origem(0)
    }

    fn antes_na(&self, i: usize, v: &Vis) -> usize {
        let b = v.txt.grapheme_indices(true).next_back().map_or(0, |g| g.0);
        self.ini[i] + v.origem(b)
    }

    fn depois(&self, o: usize) -> usize {
        let mut i = self.linha_de(o);
        let v = self.vis(i);
        let mut b = v.de_origem(o - self.ini[i]);
        while b < v.txt.len() {
            b += v.txt[b..].graphemes(true).next().map_or(1, str::len);
            let r = self.ini[i] + v.origem(b);
            if r > o {
                return r;
            }
        }
        while i + 1 < self.n() {
            i += 1;
            if !self.escondida(i) {
                return self.ini[i] + self.vis(i).origem(0);
            }
        }
        o.max(self.ini[i] + v.origem(v.txt.len())).min(self.t.len())
    }

    fn palavra_antes(&self, o: usize) -> usize {
        let i = self.linha_de(o);
        let v = self.vis(i);
        let b = v.de_origem(o - self.ini[i]);
        let t = v.txt[..b].trim_end_matches(|c| classe(c) == Classe::Branco);
        if b == 0 {
            return self.antes(o);
        }
        let Some(k) = t.chars().next_back().map(classe) else { return self.ini[i] + v.origem(0) };
        let r = t.trim_end_matches(|c| classe(c) == k).len();
        self.ini[i] + v.origem(r)
    }

    fn palavra_depois(&self, o: usize) -> usize {
        let i = self.linha_de(o);
        let v = self.vis(i);
        let b = v.de_origem(o - self.ini[i]);
        let Some(k) = v.txt[b..].chars().next().map(classe) else { return self.depois(o) };
        let r = v.txt[b..].trim_start_matches(|c| classe(c) == k).trim_start_matches(|c| classe(c) == Classe::Branco);
        self.ini[i] + v.origem(v.txt.len() - r.len())
    }

    fn vai(&mut self, o: usize, estende: bool) {
        self.solta();
        self.cur = o;
        if !estende {
            self.anc = o;
        }
    }

    pub fn move_lado(&mut self, direita: bool, palavra: bool, estende: bool) {
        // Num parágrafo da direita para a esquerda, a seta segue a tela.
        let rtl = self.p.as_ref().is_some_and(|p| p.0.rtl);
        let frente = direita != rtl;
        if self.tem_selecao() && !estende && !palavra {
            let r = self.selecao();
            return self.vai(if frente { r.end } else { r.start }, false);
        }
        let o = match (frente, palavra) {
            (true, false) => self.depois(self.cur),
            (false, false) => self.antes(self.cur),
            (true, true) => self.palavra_depois(self.cur),
            (false, true) => self.palavra_antes(self.cur),
        };
        self.vai(o, estende);
    }

    pub fn move_ponta(&mut self, fim: bool, documento: bool, estende: bool, c: &mut Cena) {
        if documento {
            return self.vai(if fim { self.t.len() } else { 0 }, estende);
        }
        let i = self.linha_de(self.cur);
        let pr = self.pronta(i, c);
        let (b, f) = pr.ponta(pr.vis.de_origem(self.cur - self.ini[i]), self.fim, fim);
        let o = self.ini[i] + pr.vis.origem(b);
        self.vai(o, estende);
        self.fim = f;
    }

    pub fn move_linhas(&mut self, n: f32, pagina: bool, estende: bool, c: &mut Cena) {
        let (x, y, h) = self.caixa(c);
        let gx = self.meta.unwrap_or(x);
        let alvo = if pagina { y + h as f64 / 2.0 + (n * (c.h - h)) as f64 } else if n < 0.0 { y - 1.0 } else { y + h as f64 + 1.0 };
        if pagina {
            self.sy = (self.sy + (n * (c.h - h)) as f64).max(0.0);
        }
        let mut i = self.linha_em(alvo.max(0.0), c);
        let li = self.linha_de(self.cur);
        // Linhas de altura estimada: a vizinha é sempre a de cima ou a de baixo.
        if !pagina {
            let (topo, pr) = (self.topo(li, c), self.pronta(li, c));
            let dentro = alvo - topo;
            if dentro >= pr.topo as f64 && dentro < pr.h as f64 {
                i = li;
            } else {
                let mut j = li as isize;
                loop {
                    j += if n < 0.0 { -1 } else { 1 };
                    if j < 0 || j as usize >= self.n() {
                        let o = if n < 0.0 { self.ini[0] + self.vis(0).origem(0) } else { self.t.len() };
                        self.vai(o, estende);
                        return;
                    }
                    if !self.escondida(j as usize) {
                        break;
                    }
                }
                let j = j as usize;
                let pr = self.pronta(j, c);
                let (b, f) = pr.acha(gx, if n < 0.0 { pr.h } else { 0.0 });
                let o = self.ini[j] + pr.vis.origem(b);
                self.vai(o, estende);
                (self.fim, self.meta) = (f, Some(gx));
                return;
            }
        }
        let topo = self.topo(i, c);
        let pr = self.pronta(i, c);
        let (b, f) = pr.acha(gx, (alvo - topo) as f32);
        let o = self.ini[i] + pr.vis.origem(b);
        self.vai(o, estende);
        (self.fim, self.meta) = (f, Some(gx));
    }

    // ---------------------------------------------------- tela

    fn prepara(&mut self, c: &mut Cena) {
        let novo = (c.p.clone(), self.formatado);
        if self.p.as_ref() != Some(&novo) {
            let ancora = self.p.is_some().then(|| {
                let i = if self.tops_ok || self.uniforme() { self.linha_em_crua(self.sy, self.lh()) } else { 0 };
                i
            });
            self.p = Some(novo);
            self.cache.clear();
            self.tabs.clear();
            self.larg = 0.0;
            self.alt.iter_mut().for_each(|a| *a = 0.0);
            self.tops_ok = false;
            if let Some(i) = ancora {
                let (_, h) = self.unidade(c);
                self.sy = self.topo_com(i, h);
            }
        }
    }

    fn uniforme(&self) -> bool {
        !self.formatado && self.p.as_ref().is_some_and(|p| p.0.largura.is_none())
    }

    fn lh(&self) -> f32 {
        self.alt.iter().copied().find(|a| *a > 0.0).unwrap_or(20.0)
    }

    /// (largura média de uma letra, altura de uma linha).
    fn unidade(&mut self, c: &mut Cena) -> (f32, f32) {
        let k = hash("\u{0}unidade");
        let q = self.quadro;
        let pr = self.cache.entry(k).or_insert_with(|| (Rc::new(leiaute::compoe(c.cx, "abcdefghijklmnopqrst", None, &Params { largura: None, ..c.p.clone() }, &[])), q));
        pr.1 = q;
        (pr.0.w / 20.0, pr.0.h)
    }

    fn faz_tops(&mut self, lw: f32, lh: f32, larg: f32) {
        if self.tops_ok || self.uniforme() {
            return;
        }
        self.tops.clear();
        self.tops.reserve(self.n() + 1);
        let mut y = 0.0f64;
        for i in 0..self.n() {
            self.tops.push(y);
            y += if self.alt[i] > 0.0 {
                self.alt[i]
            } else if self.escondida(i) {
                0.0
            } else {
                let n = self.fim_de(i) - self.ini[i];
                lh * (n as f32 * lw / larg.max(1.0)).ceil().max(1.0)
            } as f64;
        }
        self.tops.push(y);
        self.tops_ok = true;
    }

    fn topo_com(&self, i: usize, lh: f32) -> f64 {
        if self.uniforme() || self.tops.len() <= i { i as f64 * lh as f64 } else { self.tops[i] }
    }

    fn topo(&mut self, i: usize, c: &mut Cena) -> f64 {
        let (lw, lh) = self.unidade(c);
        self.faz_tops(lw, lh, c.p.largura.unwrap_or(f32::MAX));
        self.topo_com(i, lh)
    }

    fn linha_em_crua(&self, y: f64, lh: f32) -> usize {
        let i = if self.uniforme() { (y / lh as f64) as usize } else { self.tops.partition_point(|t| *t <= y).saturating_sub(1) };
        i.min(self.n() - 1)
    }

    fn linha_em(&mut self, y: f64, c: &mut Cena) -> usize {
        self.topo(0, c);
        let (_, lh) = self.unidade(c);
        self.linha_em_crua(y, lh)
    }

    fn pronta(&mut self, i: usize, c: &mut Cena) -> Rc<Pronta> {
        self.prepara(c);
        let ctx = self.ctx(i);
        let cols = match ctx {
            Some(Ctx::TabCab(t) | Ctx::TabDelim(t) | Ctx::TabLin(t)) => self.colunas(t, c),
            _ => Rc::new(vec![]),
        };
        let bits: Vec<u32> = cols.iter().map(|w| w.to_bits()).collect();
        let tipo = ctx.map(|c| match c {
            Ctx::TabCab(_) => Ctx::TabCab(0),
            Ctx::TabDelim(_) => Ctx::TabDelim(0),
            Ctx::TabLin(_) => Ctx::TabLin(0),
            c => c,
        });
        let k = hash((self.linha(i), tipo, bits));
        let q = self.quadro;
        if let Some(p) = self.cache.get_mut(&k) {
            p.1 = q;
            let p = p.0.clone();
            return self.mede(i, p);
        }
        let pr = Rc::new(leiaute::compoe(c.cx, self.linha(i), ctx, c.p, &cols));
        self.cache.insert(k, (pr.clone(), q));
        self.mede(i, pr)
    }

    fn mede(&mut self, i: usize, p: Rc<Pronta>) -> Rc<Pronta> {
        self.larg = self.larg.max(p.w);
        if self.alt[i] != p.h {
            let velha = if self.tops_ok && !self.uniforme() { self.tops[i + 1] - self.tops[i] } else { -1.0 };
            self.alt[i] = p.h;
            if (velha - p.h as f64).abs() > 0.01 {
                self.tops_ok = false;
            }
        }
        p
    }

    fn colunas(&mut self, t: u32, c: &mut Cena) -> Rc<Vec<f32>> {
        let t0 = t as usize;
        let fim = (t0..self.n()).take_while(|k| matches!(self.ctxs[*k], Ctx::TabCab(q) | Ctx::TabDelim(q) | Ctx::TabLin(q) if q == t)).last().unwrap_or(t0);
        let k = hash(&self.t[self.ini[t0]..self.fim_de(fim)]);
        if let Some((h, w)) = self.tabs.get(&t) {
            if *h == k {
                return w.clone();
            }
        }
        let w = Rc::new(leiaute::mede_tabela(c.cx, (t0..=fim).map(|i| (self.linha(i), self.ctxs[i])), c.p));
        self.tabs.insert(t, (k, w.clone()));
        w
    }

    /// Cursor no documento: (x, y, altura), sem a margem.
    fn caixa(&mut self, c: &mut Cena) -> (f32, f64, f32) {
        let i = self.linha_de(self.cur);
        let pr = self.pronta(i, c);
        let (x, y, h) = pr.cursor(pr.vis.de_origem(self.cur - self.ini[i]), self.fim);
        (x, self.topo(i, c) + y as f64, h)
    }

    pub fn mostra_cursor(&mut self, c: &mut Cena) {
        let (x, y, h) = self.caixa(c);
        let vh = (c.h - 2.0 * MARGEM_Y).max(h) as f64;
        if y < self.sy {
            self.sy = y;
        } else if y + h as f64 > self.sy + vh {
            self.sy = y + h as f64 - vh;
        }
        if c.p.largura.is_none() {
            let vw = c.w - 2.0 * MARGEM_X - 8.0;
            if x < self.sx {
                self.sx = (x - 40.0).max(0.0);
            } else if x > self.sx + vw {
                self.sx = x - vw + 40.0;
            }
        }
    }

    /// Ponto da janela → posição no arquivo.
    pub fn acha(&mut self, x: f32, y: f32, c: &mut Cena) -> (usize, bool) {
        let ay = self.sy + (y - MARGEM_Y) as f64;
        let mut i = self.linha_em(ay.max(0.0), c);
        while self.escondida(i) && i + 1 < self.n() {
            i += 1;
        }
        let topo = self.topo(i, c);
        let pr = self.pronta(i, c);
        let (b, f) = pr.acha(x - MARGEM_X + self.sx, (ay - topo) as f32);
        (self.ini[i] + pr.vis.origem(b), f)
    }

    /// Clique: `vezes` 1 põe o cursor, 2 pega a palavra, 3 a linha.
    pub fn clica(&mut self, x: f32, y: f32, estende: bool, vezes: u32, c: &mut Cena) {
        let (o, f) = self.acha(x, y, c);
        let i = self.linha_de(o);
        if self.formatado && vezes == 1 && !estende {
            let pr = self.pronta(i, c);
            if matches!(pr.vis.tipo, Tipo::Tarefa(_)) && x - MARGEM_X < pr.x && x - MARGEM_X > pr.x - 28.0 {
                return self.tarefa(i);
            }
        }
        match vezes {
            1 => {
                self.vai(o, estende);
                self.fim = f;
            }
            2 => {
                let v = self.vis(i);
                let r = palavra(&v.txt, v.de_origem(o - self.ini[i]));
                let (a, z) = (self.ini[i] + v.trecho(r.start, r.end).0, self.ini[i] + v.origem(r.end));
                self.marca(a, z);
            }
            _ => {
                let (a, z) = (self.ini[i], if i + 1 < self.n() { self.ini[i + 1] } else { self.t.len() });
                self.marca(a, z);
            }
        }
    }

    /// Palavra sob a posição, para a ortografia: (trecho no arquivo, texto).
    pub fn palavra_em(&self, o: usize) -> Option<(Range<usize>, String)> {
        let i = self.linha_de(o);
        let v = self.vis(i);
        let r = palavra(&v.txt, v.de_origem(o - self.ini[i]));
        let t = v.txt[r.clone()].trim_matches(['\'', '’', '_']).to_string();
        if t.is_empty() || !t.chars().any(char::is_alphabetic) {
            return None;
        }
        let a = r.start + v.txt[r.clone()].find(&t).unwrap_or(0);
        let (x, y) = v.trecho(a, a + t.len());
        Some((self.ini[i] + x..self.ini[i] + y, t))
    }

    /// Palavra que termina logo antes do cursor (para a correção automática). `pula` = letras
    /// digitadas depois dela.
    pub fn palavra_antes_do_cursor(&self) -> Option<(Range<usize>, String)> {
        let i = self.linha_de(self.cur);
        let v = self.vis(i);
        let b = v.de_origem(self.cur - self.ini[i]);
        let t = v.txt[..b].trim_end_matches(|c| classe(c) != Classe::Palavra);
        if t.len() == b || t.is_empty() {
            return None;
        }
        self.palavra_em(self.ini[i] + v.origem(t.len()))
    }

    /// Texto da linha do cursor (para leitores de tela).
    pub fn linha_lida(&self) -> String {
        self.vis(self.linha_de(self.cur)).txt.replace(CELULA, ", ")
    }

    pub fn rola(&mut self, dx: f32, dy: f32) {
        self.sy = (self.sy - dy as f64).max(0.0);
        self.sx = (self.sx - dx).max(0.0);
    }

    /// Procura no que aparece (na visão formatada, sem as marcas).
    pub fn procura(&self, q: &str, o: text::Busca) -> Vec<(usize, usize)> {
        if !self.formatado {
            return text::procura(&self.t, q, o);
        }
        let mut out = Vec::new();
        for i in 0..self.n() {
            let v = self.vis(i);
            for (a, z) in text::procura(&v.txt, q, o) {
                let (x, y) = v.trecho(a, z);
                out.push((self.ini[i] + x, self.ini[i] + y));
            }
        }
        out
    }

    /// Monta o que aparece. `erros` recebe o texto de cada linha e devolve as palavras erradas
    /// (bytes); `achados` são os resultados da busca.
    pub fn pinta(&mut self, c: &mut Cena, achados: &[(usize, usize)], mut erros: impl FnMut(&str) -> Vec<(usize, usize)>) -> Quadro {
        self.quadro += 1;
        self.prepara(c);
        let vh = c.h - 2.0 * MARGEM_Y;
        // Mede as linhas visíveis até a posição assentar (as de fora têm altura estimada).
        for _ in 0..4 {
            let i0 = self.linha_em(self.sy, c);
            let d = self.sy - self.topo(i0, c);
            let mut y = -d;
            let mut i = i0;
            while i < self.n() && y < c.h as f64 {
                y += self.pronta(i, c).h as f64;
                i += 1;
            }
            let ok = self.tops_ok || self.uniforme();
            let topo = self.topo(i0, c);
            let total = self.topo(self.n(), c);
            let novo = (topo + d).min(total - vh as f64).max(0.0);
            let igual = (novo - self.sy).abs() < 0.01;
            self.sy = novo;
            if ok && igual {
                break;
            }
        }
        let total = self.topo(self.n(), c) as f32;
        let larg_tela = c.w - 2.0 * MARGEM_X - 8.0;
        if c.p.largura.is_none() {
            let (lw, _) = self.unidade(c);
            if self.larg == 0.0 || self.quadro % 64 == 1 {
                let m = (0..self.n()).map(|i| self.fim_de(i) - self.ini[i]).max().unwrap_or(0);
                self.larg = self.larg.max(m as f32 * lw * 0.9);
            }
            self.sx = self.sx.min((self.larg + 40.0 - larg_tela).max(0.0));
        } else {
            self.sx = 0.0;
        }
        let mut q = Quadro { total: (self.larg + 40.0 + 2.0 * MARGEM_X, total + 2.0 * MARGEM_Y), ..Default::default() };
        let sel = self.selecao();
        let ox = MARGEM_X - self.sx;
        let mut i = self.linha_em(self.sy, c);
        let mut y = (self.topo(i, c) - self.sy) as f32 + MARGEM_Y;
        while i < self.n() && y < c.h {
            let pr = self.pronta(i, c);
            let (a, z) = (self.ini[i], self.fim_de(i));
            let mut poe = |x: f32, dy: f32, w: f32, h: f32, t: Fx| q.faixas.push(Faixa { x: ox + x, y: y + dy, w, h, t });
            let largo = larg_tela.max(if c.p.largura.is_none() { self.larg } else { 0.0 });
            match pr.vis.tipo {
                Tipo::Codigo | Tipo::Cerca => poe(0.0, 0.0, largo, pr.h, Fx::Codigo),
                Tipo::Citacao => poe(2.0, 0.0, 3.0, pr.h, Fx::Citacao),
                Tipo::Regra => poe(0.0, pr.h / 2.0, larg_tela, 1.0, Fx::Grade),
                Tipo::TabCab | Tipo::TabLin => {
                    let w = pr.colunas.last().copied().unwrap_or(0.0);
                    if pr.vis.tipo == Tipo::TabCab {
                        poe(0.0, 0.0, w, pr.h, Fx::Cabecalho);
                        poe(0.0, 0.0, w, 1.0, Fx::Grade);
                    }
                    for x in &pr.colunas {
                        poe(*x, 0.0, 1.0, pr.h, Fx::Grade);
                    }
                    poe(0.0, pr.h - 1.0, w + 1.0, 1.0, Fx::Grade);
                }
                _ => {}
            }
            let de = achados.partition_point(|m| m.1 <= a);
            for m in achados[de..].iter().take_while(|m| m.0 < z.max(a + 1)).take(500) {
                let (s, e) = (pr.vis.de_origem(m.0.max(a) - a), pr.vis.de_origem(m.1.min(z) - a));
                for r in pr.areas(s, e) {
                    poe(r.0, r.1, r.2, r.3, Fx::Achado);
                }
            }
            if sel.start < sel.end && sel.start <= z && sel.end > a {
                let (s, e) = (pr.vis.de_origem(sel.start.max(a) - a), pr.vis.de_origem(sel.end.min(z) - a));
                for r in pr.areas(s, e) {
                    poe(r.0, r.1, r.2, r.3, Fx::Selecao);
                }
                // A quebra de linha selecionada aparece como um pedacinho no fim.
                if sel.end > z && !pr.vis.tipo.tabela() && self.cont.get(i + 1) == Some(&false) {
                    let r = pr.cursor(pr.vis.txt.len(), true);
                    poe(r.0, r.1, 6.0, r.2, Fx::Selecao);
                }
            }
            let cor = match pr.vis.tipo {
                Tipo::Citacao | Tipo::Cerca => 1,
                _ => 0,
            };
            let feita = pr.vis.tipo == Tipo::Tarefa(true);
            for p in &pr.pedacos {
                let mut p = p.clone();
                if p.e.f & CODIGO != 0 {
                    poe(p.x - 2.0, p.y, p.w + 4.0, p.h, Fx::Codigo);
                }
                if p.e.f & md::TACHADO != 0 || feita {
                    poe(p.x, p.y + p.h * 0.56, p.w, (p.tam / 14.0).max(1.0), Fx::Risco);
                }
                let link = p.e.link != 0;
                p.x += ox;
                p.y += y;
                q.letras.push(Letra { p, cor: if link { 2 } else if feita { 1 } else { cor }, sub: link, icone: false });
            }
            if pr.vis.tipo.lista() {
                let (txt, icone) = match pr.vis.tipo {
                    Tipo::Numero => (pr.vis.marca.clone(), false),
                    Tipo::Tarefa(v) => ((if v { "\u{e186}" } else { "\u{e45e}" }).to_string(), true),
                    _ => (["•", "◦", "▪"][(pr.vis.recuo / 2).min(2)].to_string(), false),
                };
                let w = 26.0 * c.p.tam / 15.0;
                q.letras.push(Letra {
                    p: leiaute::Pedaco { x: ox + pr.x - w, y: y + pr.topo, w: w - 6.0, h: pr.primeira(), txt, tam: if icone { c.p.tam * 1.1 } else { c.p.tam }, peso: 400, italico: false, mono: false, e: Est::default() },
                    cor: 3,
                    sub: false,
                    icone,
                });
            }
            if !matches!(pr.vis.tipo, Tipo::Codigo | Tipo::Cerca) {
                for (s, e) in erros(&pr.vis.txt) {
                    let est = pr.vis.estilo(s);
                    let pc = pr.vis.de_origem(self.cur.clamp(a, z) - a);
                    // A palavra que está sendo digitada ainda não está errada.
                    let digitando = self.junta && self.cur >= a && self.cur <= z && pc > s && pc <= e;
                    if est.link != 0 || est.f & CODIGO != 0 || digitando {
                        continue;
                    }
                    for r in pr.areas(s, e) {
                        q.ondas.push((ox + r.0, y + r.1 + r.3 * 0.9, r.2));
                    }
                }
            }
            y += pr.h;
            i += 1;
        }
        let (x, cy, h) = self.caixa(c);
        q.cursor = (ox + x, (cy - self.sy) as f32 + MARGEM_Y, h);
        if self.cache.len() > 400 {
            let lim = self.quadro.saturating_sub(3);
            self.cache.retain(|_, v| v.1 >= lim);
        }
        q
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tab {
    LinhaAcima,
    LinhaAbaixo,
    ColunaAntes,
    ColunaDepois,
    ExcluiLinha,
    ExcluiColuna,
    ExcluiTudo,
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ed(t: &str, f: bool) -> Editor {
        let mut e = Editor::novo(t.into());
        e.formata_visao(f);
        e
    }
    fn pe(e: &mut Editor, t: &str) {
        for c in t.chars() {
            if c == '\n' { e.enter() } else { e.digita(&c.to_string()) }
        }
    }
    /// Confere os índices de linha contra uma leitura do zero.
    fn confere(e: &Editor) {
        let (i, c) = parte(&e.t, 0);
        assert_eq!((&e.ini, &e.cont), (&i, &c));
        assert_eq!(e.alt.len(), i.len());
        assert_eq!(e.ncont, c.iter().filter(|c| **c).count());
    }

    #[test]
    fn digita_apaga_desfaz() {
        let mut e = ed("", false);
        pe(&mut e, "olá mundo\nfim");
        assert_eq!(e.texto(), "olá mundo\nfim");
        assert_eq!(e.posicao(), (2, 4));
        e.desfaz();
        assert_eq!(e.texto(), "olá mundo\n");
        e.desfaz();
        e.desfaz();
        assert_eq!(e.texto(), "olá ");
        e.refaz();
        assert_eq!(e.texto(), "olá mundo");
        e.apaga(false, true);
        assert_eq!(e.texto(), "olá ");
        e.marca(0, 4);
        e.digita("ô");
        assert_eq!(e.texto(), "ô ");
        e.desfaz();
        assert_eq!((e.texto(), e.selecao()), ("olá ", 0..4));
        confere(&e);
    }

    #[test]
    fn indices_batem_depois_de_muitas_trocas() {
        let mut e = ed(&format!("{}\nb\n{}", "palavra ".repeat(900), "x".repeat(5000)), false);
        confere(&e);
        assert_eq!(e.linhas(), 3);
        let mut s: u32 = 3;
        let mut r = |n: usize| {
            s = s.wrapping_mul(1103515245).wrapping_add(12345);
            (s >> 16) as usize % n.max(1)
        };
        let original = e.texto().to_string();
        for k in 0..300 {
            let (a, b) = (r(e.t.len() + 1), r(e.t.len() + 1));
            e.marca(a, if k % 3 == 0 { b } else { (a + r(9)).min(e.t.len()) });
            e.digita(["", "a", "\n", "xy\nz", " "][r(5)]);
            confere(&e);
        }
        while e.pode_desfazer() {
            e.desfaz();
        }
        assert_eq!(e.texto(), original);
        confere(&e);
    }

    #[test]
    fn negrito_enquanto_digita() {
        let mut e = ed("", true);
        pe(&mut e, "a ");
        e.alterna(md::NEGRITO);
        pe(&mut e, "bc de");
        e.alterna(md::NEGRITO);
        pe(&mut e, " f");
        assert_eq!(e.texto(), "a **bc de** f");
        // Marcas digitadas à mão também formatam, e depois delas o texto é comum.
        let mut e = ed("", true);
        pe(&mut e, "**x** y");
        assert_eq!(e.texto(), "**x** y");
        assert_eq!(e.vis(0).txt, "x y");
        // Meio do negrito: continua negrito.
        let mut e = ed("**ab**", true);
        e.marca(3, 3);
        pe(&mut e, " z ");
        assert_eq!(e.texto(), "**a z b**");
    }

    #[test]
    fn formata_selecao_nas_duas_visoes() {
        for f in [true, false] {
            let mut e = ed("um dois\n- três", f);
            e.marca(3, 15);
            e.alterna(md::ITALICO);
            assert_eq!(e.texto(), "um *dois*\n- *três*");
            e.alterna(md::ITALICO);
            assert_eq!(e.texto(), "um dois\n- três");
            e.bloco(Tipo::Numero);
            assert_eq!(e.texto(), "1. um dois\n2. três");
            e.bloco(Tipo::Numero);
            assert_eq!(e.texto(), "um dois\ntrês");
            e.bloco(Tipo::Titulo(2));
            assert_eq!(e.texto(), "## um dois\n## três");
            e.limpa_formatacao();
            assert_eq!(e.texto(), "um dois\ntrês");
        }
    }

    #[test]
    fn apagar_na_visao_formatada() {
        let mut e = ed("a **b** c", true);
        e.marca(5, 5);
        e.apaga(false, false);
        assert_eq!(e.texto(), "a  c");
        let mut e = ed("## T", true);
        e.marca(3, 3);
        e.apaga(false, false);
        assert_eq!(e.texto(), "T");
        // Junta linhas com estilos.
        let mut e = ed("**ab**\n- *cd*", true);
        let (a, b) = (e.ini[0] + 3, e.ini[1] + 4);
        e.marca(a, b);
        e.apaga(false, false);
        assert_eq!(e.vis(0).txt, "ad");
        assert_eq!(e.texto(), "**a***d*");
        e.desfaz();
        assert_eq!(e.texto(), "**ab**\n- *cd*");
        // Linha que ninguém tocou fica idêntica, mesmo escrita de outro jeito.
        let mut e = ed("__x__ _y_\nz", true);
        e.marca(e.t.len(), e.t.len());
        e.digita("!");
        assert_eq!(e.texto(), "__x__ _y_\nz!");
    }

    #[test]
    fn enter_em_lista_e_no_meio_do_estilo() {
        let mut e = ed("- um", true);
        e.marca(4, 4);
        pe(&mut e, "\ndois\n\nfora");
        assert_eq!(e.texto(), "- um\n- dois\nfora");
        let mut e = ed("9. a", true);
        e.marca(4, 4);
        e.enter();
        assert_eq!(e.texto(), "9. a\n10. ");
        let mut e = ed("**abcd**", true);
        e.marca(4, 4);
        e.enter();
        assert_eq!(e.texto(), "**ab**\n**cd**");
        e.digita("X");
        assert_eq!(e.texto(), "**ab**\n**Xcd**");
        e.tab(false);
        let mut e = ed("- a", true);
        e.marca(3, 3);
        e.tab(false);
        assert_eq!(e.texto(), "  - a");
        e.tab(true);
        assert_eq!(e.texto(), "- a");
    }

    #[test]
    fn tabela_inteira() {
        let mut e = ed("oi", true);
        e.marca(2, 2);
        e.insere_tabela(2, 2);
        pe(&mut e, "a");
        e.tab(false);
        pe(&mut e, "b|");
        e.tab(false);
        pe(&mut e, "1");
        assert_eq!(e.texto(), "oi\n\n| a | b\\| |\n| --- | --- |\n| 1 |  |\n");
        e.tab(false);
        e.tab(false);
        assert_eq!(e.texto().lines().count(), 6);
        pe(&mut e, "z");
        e.tabela(Tab::ColunaDepois);
        assert_eq!(e.texto().lines().last().unwrap(), "| z |  |  |");
        e.tabela(Tab::ExcluiLinha);
        e.tabela(Tab::ExcluiColuna);
        assert!(e.em_tabela());
        // Apagar por cima das células não estraga a grade.
        let mut e = ed("| a | b |\n|---|---|\n| 1 | 2 |", true);
        e.marca(2, 7);
        e.apaga(false, false);
        assert_eq!(e.vis(0).txt, "\u{1f}");
        e.apaga(false, false);
        assert_eq!(e.vis(0).txt, "\u{1f}");
        e.tabela(Tab::ExcluiTudo);
        assert_eq!(e.texto(), "");
    }

    #[test]
    fn links_na_selecao() {
        let mut e = ed("ver site aqui", true);
        e.marca(4, 8);
        e.poe_link("site", "https://a.com");
        assert_eq!(e.texto(), "ver [site](https://a.com) aqui");
        assert_eq!(e.link_em(6).unwrap().2, "https://a.com");
        e.marca(6, 6);
        e.poe_link("site", "");
        assert_eq!(e.texto(), "ver site aqui");
    }

    #[test]
    fn copia_visivel_e_markdown() {
        let mut e = ed("a **b** c\n- d", true);
        e.tudo();
        assert_eq!(e.copia(), ("a b c\nd".into(), "a **b** c\n- d".into()));
        e.marca(4, 5);
        assert_eq!(e.copia(), ("b".into(), "**b**".into()));
    }

    #[test]
    fn nunca_perde_letra_visivel() {
        // Digitar e apagar em posições variadas: o texto mostrado é sempre o esperado.
        let base = "x **ab cd** *e* `f g` [h i](http://z.com) ~~j~~ k";
        let e0 = ed(base, true);
        let v0 = e0.vis(0).txt;
        for b in 0..=v0.len() {
            let mut e = ed(base, true);
            let o = e.vis(0).origem(b);
            e.marca(o, o);
            e.digita("Q");
            let mut quer = v0.clone();
            quer.insert(b, 'Q');
            assert_eq!(e.vis(0).txt, quer, "digitar em {b}: {}", e.texto());
            e.apaga(false, false);
            assert_eq!(e.vis(0).txt, v0, "apagar em {b}: {}", e.texto());
            if b < v0.len() {
                let mut e = ed(base, true);
                let o = e.vis(0).origem(b);
                e.marca(o, o);
                e.apaga(true, false);
                let mut quer = v0.clone();
                quer.remove(b);
                assert_eq!(e.vis(0).txt, quer, "del em {b}: {}", e.texto());
            }
        }
    }

    fn cena<R>(w: Option<f32>, f: impl FnOnce(&mut Cena) -> R) -> R {
        let mut cx = leiaute::fontes_de_teste();
        let p = Params { familia: "Consolas".into(), mono: "Consolas".into(), tam: 16.0, peso: 400, italico: false, escala: 1.0, largura: w, rtl: false };
        f(&mut Cena { cx: &mut cx, p: &p, w: 400.0, h: 300.0 })
    }

    #[test]
    fn setas_e_clique_com_quebra() {
        cena(Some(200.0), |c| {
            let mut e = ed(&"palavra ".repeat(20), false);
            e.pinta(c, &[], |_| vec![]);
            e.move_linhas(1.0, false, false, c);
            let (_, col) = e.posicao();
            assert!(col > 10 && col < 40, "desceu uma linha visual: {col}");
            e.move_linhas(-1.0, false, false, c);
            assert_eq!(e.cur, 0);
            e.move_ponta(true, false, false, c);
            let q = e.pinta(c, &[], |_| vec![]);
            assert!(q.cursor.0 > 100.0 && q.cursor.1 < 20.0, "End fica na mesma linha visual");
            e.clica(MARGEM_X + 1.0, MARGEM_Y + 2.0, false, 2, c);
            assert_eq!(e.selecionado(), "palavra");
        });
    }

    #[test]
    fn arquivo_grande_nao_trava() {
        let t: String = (0..400_000).map(|i| format!("linha {i} de um arquivo grande de teste\n")).collect();
        for w in [None, Some(300.0)] {
            cena(w, |c| {
                let mut e = ed(&t, false);
                e.pinta(c, &[], |_| vec![]);
                e.marca(t.len() / 2, t.len() / 2);
                let q0 = std::time::Instant::now();
                for _ in 0..20 {
                    e.digita("a");
                    e.mostra_cursor(c);
                    let q = e.pinta(c, &[], |_| vec![]);
                    assert!(q.cursor.1 >= 0.0 && q.cursor.1 < 300.0);
                }
                let ms = q0.elapsed().as_millis() / 20;
                println!("{} MB, quebra {w:?}: {ms} ms por tecla (sem otimização)", t.len() >> 20);
                assert!(ms < 400);
                confere(&e);
            });
        }
    }

    #[test]
    fn pinta_formatado() {
        cena(Some(360.0), |c| {
            let mut e = ed("# Título\n- [ ] tarefa\n> cita\n\n| a | b |\n|---|---|\n| 1 | 2 |\n---\nerrado certo", true);
            let q = e.pinta(c, &[], |t| if t.starts_with("errado") { vec![(0, 6)] } else { vec![] });
            assert!(q.letras.iter().any(|l| l.p.txt == "Título" && l.p.tam > 30.0));
            assert_eq!(q.ondas.len(), 1);
            assert!((q.ondas[0].2 - 6.0 * 8.8).abs() < 2.0, "onda com a largura da palavra: {}", q.ondas[0].2);
            let caixa = q.letras.iter().find(|l| l.icone).unwrap().p.clone();
            e.clica(caixa.x + 12.0, caixa.y + 8.0, false, 1, c);
            assert!(e.texto().contains("- [x] tarefa"));
        });
    }
}
