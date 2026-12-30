//! Pasta de trabalho em memória: células, dependências, recálculo e desfazer.
use super::{avalia::{num, Amb}, fmt, formula::*, funcoes};
use serde_json::{json, Map, Value};
use std::{cell::RefCell, collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque}, ops::Bound, sync::Arc};

/// imp: fórmula antiga (sem derramar); mat: matriz fixa de Ctrl+Shift+Enter.
#[derive(Clone, Debug)] pub struct Form { pub ex: Ex, pub imp: bool, pub mat: Option<P> }
#[derive(Clone, Debug)] pub struct Cel { pub v: V, pub f: Option<Arc<Form>>, pub e: u32, pub der: Option<P>, pub pai: Option<P>, /// Trechos com formato próprio.
    pub r: Option<Arc<Vec<Value>>> }
impl Default for Cel { fn default() -> Self { Cel { v: V::Vazio, f: None, e: 0, der: None, pai: None, r: None } } }
#[derive(Clone, Debug)] pub struct Tabela { pub nome: String, pub a: P, pub b: P, pub cols: Vec<String>, pub totais: bool, pub estilo: String, pub filtro: bool, /// semCab, prim, ult, semTiras, tirasCol.
    pub op: Value }
#[derive(Clone, Debug)] pub struct Nome { pub nome: String, pub ex: Ex, /// Planilha onde o nome vale (nenhuma = pasta inteira).
    pub so: Option<String>, pub com: String }
impl Nome { pub fn chave(&self) -> String { match &self.so { Some(a) => format!("{}!{}", a.to_lowercase(), self.nome.to_lowercase()), None => self.nome.to_lowercase() } } }
/// A chave das células é (coluna, linha): percorrer uma coluna inteira é rápido.
#[derive(Clone, Default)] pub struct Aba {
    pub nome: String, pub cel: BTreeMap<P, Cel>, pub larg: BTreeMap<u32, f64>, pub alt: BTreeMap<u32, (f64, bool)>, pub oc_l: BTreeSet<u32>, pub oc_c: BTreeSet<u32>, pub filt: BTreeSet<u32>, pub est_l: BTreeMap<u32, u32>, pub est_c: BTreeMap<u32, u32>, pub nv_l: BTreeMap<u32, u8>, pub nv_c: BTreeMap<u32, u8>,
    pub mescl: Vec<(P, P)>, pub cong: P, pub filtro: Option<Value>, pub cf: Vec<Value>, pub val: Vec<Value>, pub obj: Vec<Value>, pub mini: Vec<Value>, pub din: Vec<Value>, pub tabelas: Vec<Tabela>, pub com: BTreeMap<P, String>, pub link: BTreeMap<P, String>, pub op: Map<String, Value>,
}
pub const LARG: f64 = 8.43; pub const ALT: f64 = 15.;
impl Aba {
    pub fn nova(nome: &str) -> Aba { Aba { nome: nome.into(), ..Default::default() } }
    pub fn get(&self, p: P) -> Option<&Cel> { self.cel.get(&(p.1, p.0)) }
    pub fn valor(&self, p: P) -> V { self.get(p).map_or(V::Vazio, |c| c.v.clone()) }
    pub fn mutc(&mut self, p: P) -> &mut Cel { let e = self.est_l.get(&p.0).or_else(|| self.est_c.get(&p.1)).copied().unwrap_or(0); self.cel.entry((p.1, p.0)).or_insert_with(|| Cel { e, ..Default::default() }) }
    /// Células existentes numa área, coluna a coluna, como ((linha, coluna), célula).
    pub fn faixa(&self, a: P, b: P) -> impl Iterator<Item = (P, &Cel)> { let mut c = Some(a.1); let mut it: Option<std::collections::btree_map::Range<P, Cel>> = None; std::iter::from_fn(move || loop { if let Some(i) = &mut it { if let Some((k, x)) = i.next() { return Some(((k.1, k.0), x)) } it = None } let k = c?; if k > b.1 { c = None; return None } match self.cel.range((k, a.0)..).next().map(|x| x.0.0) { None => { c = None; return None } Some(q) if q > b.1 => { c = None; return None } Some(q) => { c = q.checked_add(1); it = Some(self.cel.range((Bound::Included((q, a.0)), Bound::Included((q, b.0))))) } } }) }
    /// Última linha e coluna com conteúdo.
    pub fn usado(&self) -> P { let c = self.cel.iter().rev().find(|(_, x)| x.v != V::Vazio || x.f.is_some()).map_or(0, |k| k.0.0); let mut l = 0; let mut q = 0; while let Some(k) = self.cel.range((q, 0)..).next().map(|x| x.0.0) { if let Some((k, _)) = self.cel.range((k, 0)..=(k, ML)).rev().find(|(_, x)| x.v != V::Vazio || x.f.is_some()) { l = l.max(k.1) } q = k + 1 } (l, c) }
    pub fn largura(&self, c: u32) -> f64 { self.larg.get(&c).copied().unwrap_or_else(|| self.op.get("largPadrao").and_then(Value::as_f64).unwrap_or(LARG)) }
    pub fn px_c(&self, c: u32) -> f64 { if self.oc_c.contains(&c) { 0. } else { (self.largura(c) * 7. + 5.).round() } }
    pub fn px_l(&self, l: u32) -> f64 { if self.lin_oculta(l) { 0. } else { (self.alt.get(&l).map_or(self.op.get("altPadrao").and_then(Value::as_f64).unwrap_or(ALT), |a| a.0) * 4. / 3.).round() } }
    pub fn lin_oculta(&self, l: u32) -> bool { self.oc_l.contains(&l) || self.filt.contains(&l) }
    pub fn filtrada(&self, l: u32) -> bool { self.filt.contains(&l) }
    pub fn mescla(&self, p: P) -> Option<(P, P)> { self.mescl.iter().find(|m| m.0.0 <= p.0 && p.0 <= m.1.0 && m.0.1 <= p.1 && p.1 <= m.1.1).copied() }
}
type Cid = (usize, P);
#[derive(Default)] struct Deps { prec: HashMap<Cid, Vec<Area>>, cel: HashMap<Cid, Vec<Cid>>, bal: HashMap<(usize, u32), Vec<(P, P, Cid)>>, largas: Vec<(Area, Cid)>, vol: HashSet<Cid>, din: HashSet<Cid> }
impl Deps {
    fn poe(&mut self, id: Cid, ps: Vec<Area>, vol: bool, din: bool) { for a in &ps { if a.a == a.b { self.cel.entry((a.aba, a.a)).or_default().push(id) } else if a.b.1 / 8 - a.a.1 / 8 > 32 { self.largas.push((*a, id)) } else { for b in a.a.1 / 8..=a.b.1 / 8 { self.bal.entry((a.aba, b)).or_default().push((a.a, a.b, id)) } } } self.prec.insert(id, ps); if vol { self.vol.insert(id); } if din { self.din.insert(id); } }
    fn tira(&mut self, id: Cid) { for a in self.prec.remove(&id).unwrap_or_default() { if a.a == a.b { if let Some(v) = self.cel.get_mut(&(a.aba, a.a)) { v.retain(|x| *x != id) } } else if a.b.1 / 8 - a.a.1 / 8 > 32 { self.largas.retain(|x| x.1 != id) } else { for b in a.a.1 / 8..=a.b.1 / 8 { if let Some(v) = self.bal.get_mut(&(a.aba, b)) { v.retain(|x| x.2 != id) } } } } self.vol.remove(&id); self.din.remove(&id); }
    fn de(&self, x: Cid) -> Vec<Cid> { let p = x.1; let mut v = self.cel.get(&x).cloned().unwrap_or_default(); let d = |a: P, b: P| a.0 <= p.0 && p.0 <= b.0 && a.1 <= p.1 && p.1 <= b.1; if let Some(b) = self.bal.get(&(x.0, p.1 / 8)) { v.extend(b.iter().filter(|k| d(k.0, k.1)).map(|k| k.2)) } v.extend(self.largas.iter().filter(|k| k.0.aba == x.0 && d(k.0.a, k.0.b)).map(|k| k.1)); v }
}
#[derive(Clone)] pub struct Foto { abas: Vec<Arc<Aba>>, nomes: BTreeMap<String, Nome>, pub ativa: usize, pub rot: String, cfg: Value, tema: Vec<String> }
type Ind = HashMap<String, u32>;
pub struct Livro { /// Matrizes sem espaço para derramar: tentam de novo a cada recálculo.
    pub desp: HashSet<Cid>, pub abas: Vec<Arc<Aba>>, pub nomes: BTreeMap<String, Nome>, pub estilos: Vec<Value>, mapa: HashMap<String, u32>, pub titulo: String, pub props: Value, pub ativa: usize, deps: Option<Deps>, ind: RefCell<HashMap<(usize, u32), (u32, u32, Arc<Ind>)>>, pub manual: bool, pub iter: bool, pub circ: Vec<Cid>, pub pend: Vec<Cid>, volta: Vec<Foto>, adiante: Vec<Foto>, pub rev: u64, pub tema: Vec<String>, /// Estilos com nome, estilos de tabela, fontes do tema, opções de cálculo e o mais que é da pasta e se desfaz.
    pub cfg: Value, pub senha: String, /// Arquivo com senha de abertura ainda não informada.
    pub trancado: Option<Vec<u8>> }
fn chv(v: &V) -> Option<String> { match v { V::N(n) => Some(format!("n{}", n.to_bits())), V::T(t) => Some(format!("t{}", t.to_lowercase())), _ => None } }

impl Livro {
    pub fn novo() -> Livro { let mut l = Livro::vazio(); l.abas.push(Arc::new(Aba::nova("Planilha1"))); l }
    pub fn vazio() -> Livro { let mut l = Livro { desp: HashSet::new(), abas: vec![], nomes: BTreeMap::new(), estilos: vec![], mapa: HashMap::new(), titulo: String::new(), props: json!({}), ativa: 0, deps: None, ind: Default::default(), manual: false, iter: false, circ: vec![], pend: vec![], volta: vec![], adiante: vec![], rev: 0, tema: vec![], cfg: json!({}), senha: String::new(), trancado: None }; l.estilo(json!({})); l }
    pub fn idx(&self, n: &str) -> Option<usize> { let n = n.to_lowercase(); self.abas.iter().position(|a| a.nome.to_lowercase() == n) }
    pub fn ab(&mut self, i: usize) -> &mut Aba { Arc::make_mut(&mut self.abas[i]) }
    pub fn tabela(&self, k: &str) -> Option<(usize, &Tabela)> { self.abas.iter().enumerate().find_map(|(i, a)| a.tabelas.iter().find(|t| t.nome.to_lowercase() == k).map(|t| (i, t))) }
    /// Registra um estilo e devolve o número dele.
    pub fn estilo(&mut self, mut v: Value) -> u32 { if let Some(o) = v.as_object_mut() { o.retain(|k, x| !(x.is_null() || *x == false || x == "" || (k == "fmt" && x == "General") || (k == "recuo" && *x == 0) || (k == "rot" && *x == 0))) } let k = v.to_string(); if let Some(i) = self.mapa.get(&k) { return *i } let i = self.estilos.len() as u32; self.mapa.insert(k, i); self.estilos.push(v); i }
    pub fn muda_est(&mut self, e: u32, m: &Value) -> u32 { let mut v = self.estilos[e as usize].clone(); for (k, x) in m.as_object().into_iter().flatten() { v[k] = x.clone() } self.estilo(v) }
    pub fn fmt(&self, e: u32) -> &str { self.estilos[e as usize]["fmt"].as_str().unwrap_or("General") }
    pub fn fmt_em(&self, aba: usize, p: P) -> &str { self.abas[aba].get(p).map_or("General", |c| self.fmt(c.e)) }
    /// Linha com o valor exato numa coluna, pelo índice em memória.
    pub fn indice(&self, aba: usize, c: u32, l0: u32, l1: u32, v: &V) -> Option<u32> {
        let k = chv(v)?; let mut m = self.ind.borrow_mut(); let x = m.get(&(aba, c)); let i = match x { Some((a, b, i)) if *a == l0 && *b == l1 => i.clone(), _ => { let mut i = Ind::new(); for (p, x) in self.abas[aba].faixa((l0, c), (l1, c)) { if let Some(k) = chv(&x.v) { i.entry(k).or_insert(p.0); } } let i = Arc::new(i); m.insert((aba, c), (l0, l1, i.clone())); i } }; i.get(&k).copied()
    }
    // ---------- desfazer ----------
    pub fn foto(&self, rot: &str) -> Foto { Foto { abas: self.abas.clone(), nomes: self.nomes.clone(), ativa: self.ativa, rot: rot.into(), cfg: self.cfg.clone(), tema: self.tema.clone() } }
    pub fn marca(&mut self, f: Foto) { self.volta.push(f); if self.volta.len() > 80 { self.volta.remove(0); } self.adiante.clear(); self.rev += 1 }
    pub fn restaura(&mut self, f: Foto) { self.abas = f.abas; self.nomes = f.nomes; self.cfg = f.cfg; self.tema = f.tema; self.ativa = f.ativa.min(self.abas.len() - 1); self.deps = None; self.ind.borrow_mut().clear(); self.rev += 1 }
    pub fn desfaz(&mut self) -> Option<String> { let f = self.volta.pop()?; let r = f.rot.clone(); let a = self.foto(&r); self.adiante.push(a); self.restaura(f); Some(r) }
    pub fn refaz(&mut self) -> Option<String> { let f = self.adiante.pop()?; let r = f.rot.clone(); let a = self.foto(&r); self.volta.push(a); self.restaura(f); Some(r) }
    pub fn historia(&self) -> (Option<&str>, Option<&str>) { (self.volta.last().map(|f| f.rot.as_str()), self.adiante.last().map(|f| f.rot.as_str())) }
    pub fn limpa_hist(&mut self) { self.volta.clear(); self.adiante.clear() }
    /// Cópia barata (as planilhas são compartilhadas até alguém mexer) para simular algo.
    pub fn copia_leve(&self) -> Livro { let mut l = Livro::vazio(); l.abas = self.abas.clone(); l.estilos = self.estilos.clone(); l.nomes = self.nomes.clone(); l.cfg = self.cfg.clone(); l.tema = self.tema.clone(); l }
    // ---------- edição ----------
    pub fn estrutura(&mut self) { self.deps = None; self.ind.borrow_mut().clear() }
    /// O nome da planilha ganha do nome da pasta.
    pub fn nome_em(&self, aba: usize, k: &str) -> Option<&Nome> { let k = k.to_lowercase(); self.abas.get(aba).and_then(|a| self.nomes.get(&format!("{}!{k}", a.nome.to_lowercase()))).or_else(|| self.nomes.get(&k)) }
    fn precs(&self, aba: usize, pos: P, ex: &Ex) -> (Vec<Area>, bool, bool) {
        let am = Amb::novo(self, aba, pos); let (mut o, mut vol, mut din) = (vec![], false, false); let mut nomes: Vec<Ex> = vec![]; let mut vis = HashSet::new(); let mut f = |e: &Ex, nomes: &mut Vec<Ex>| match e { Ex::R(r) => if let Some((x, y)) = r.aba.as_deref().and_then(|n| super::externo::varias(self, n)) { for q in x..=y { o.push(Area { aba: q, a: r.a, b: r.b }) } } else if let Ok(a) = am.area(r) { o.push(a) }, Ex::Faixa(..) => { din = true } Ex::Fn(f, _) => if funcoes::volatil(f.en) { vol = true; din |= matches!(f.en, "OFFSET" | "INDIRECT") }, Ex::Nome(n) => { let k = n.to_lowercase(); if vis.insert(k.clone()) { if let Some(x) = self.nome_em(aba, &k) { nomes.push(x.ex.clone()) } else if let Some((i, t)) = self.tabela(&k) { o.push(Area { aba: i, a: (t.a.0 + 1, t.a.1), b: (t.b.0 - t.totais as u32, t.b.1) }) } } } Ex::Desc(n, _) => { let k = n.to_lowercase(); if vis.insert(k.clone()) { if let Some(x) = self.nome_em(aba, &k) { nomes.push(x.ex.clone()) } } } Ex::Tab { t, esp, c1, c2 } => { if let Ok(V::R(a)) = Amb::novo(self, aba, pos).tab(t, esp, c1.as_deref(), c2.as_deref()) { o.push(a) } } _ => {} };
        ex.visita(&mut |e| f(e, &mut nomes)); while let Some(e) = nomes.pop() { e.visita(&mut |x| f(x, &mut nomes)) } o.sort_by_key(|a| (a.aba, a.a, a.b)); o.dedup(); (o, vol, din)
    }
    fn deps(&mut self) -> &mut Deps { if self.deps.is_none() { let mut d = Deps::default(); for (i, a) in self.abas.iter().enumerate() { for (k, c) in &a.cel { if let Some(f) = &c.f { let p = (k.1, k.0); let (v, vo, di) = self.precs(i, p, &f.ex); d.poe((i, p), v, vo, di) } } } self.deps = Some(d) } self.deps.as_mut().unwrap() }
    /// Troca o conteúdo de uma célula (sem recalcular). Devolve as que mudaram junto (derramadas).
    pub fn poe(&mut self, aba: usize, p: P, v: V, f: Option<Arc<Form>>) -> Vec<Cid> {
        let mut m = vec![(aba, p)]; let velha = self.abas[aba].get(p).cloned(); if let Some(d) = velha.as_ref().and_then(|c| c.der) { m.extend(self.limpa_der(aba, p, d)) }
        if self.deps.is_some() { if velha.as_ref().is_some_and(|c| c.f.is_some()) { self.deps.as_mut().unwrap().tira((aba, p)) } if let Some(f) = &f { let (a, b, c) = self.precs(aba, p, &f.ex); self.deps.as_mut().unwrap().poe((aba, p), a, b, c) } }
        if let Some(pai) = velha.as_ref().and_then(|c| c.pai) { m.push((aba, pai)) } let vz = v == V::Vazio && f.is_none(); let c = self.ab(aba).mutc(p); if !matches!((&c.v, &v), (V::T(a), V::T(b)) if a == b) { c.r = None } c.v = v; c.f = f; c.der = None; c.pai = None; if vz && c.e == 0 { self.ab(aba).cel.remove(&(p.1, p.0)); } self.ind.borrow_mut().remove(&(aba, p.1)); m
    }
    fn limpa_der(&mut self, aba: usize, p: P, d: P) -> Vec<Cid> { let mut m = vec![]; let a = self.ab(aba); for l in p.0..p.0 + d.0 { for c in p.1..p.1 + d.1 { if (l, c) != p { if let Some(x) = a.cel.get_mut(&(c, l)) { if x.pai == Some(p) { x.v = V::Vazio; x.pai = None; if x.e == 0 { a.cel.remove(&(c, l)); } m.push((aba, (l, c))) } } } } } if let Some(x) = a.cel.get_mut(&(p.1, p.0)) { x.der = None } for c in p.1..p.1 + d.1 { self.ind.borrow_mut().remove(&(aba, c)); } m }
    /// Guarda o resultado; devolve as células derramadas que mudaram.
    fn grava(&mut self, aba: usize, p: P, v: V) -> Vec<Cid> { let v = match v { V::N(x) if self.cfg["calc"]["precisao"] == true => V::N(super::edita::exibido(x, self.fmt_em(aba, p))), v => v };
        let c = self.abas[aba].get(p).cloned().unwrap_or_default(); let f = c.f.clone(); let mut m = vec![];
        let (d, v, mat) = match (&f, v) { (Some(f), V::A(x)) if f.mat.is_some() => (f.mat.unwrap(), x.d[0].clone(), Some(x)), (Some(f), V::A(x)) if !f.imp => ((x.l as u32, x.c as u32), x.d[0].clone(), Some(x)), (Some(f), w) if f.mat.is_some_and(|m| m != (1, 1)) => (f.mat.unwrap(), w.clone(), Some(Arc::new(Mat { l: 1, c: 1, d: vec![w] }))), (_, V::A(x)) => ((1, 1), x.d[0].clone(), None), (_, V::L(_)) => ((1, 1), V::E(E::Calc), None), (_, w) => ((1, 1), w, None) };
        let v = if v == V::Vazio { V::N(0.) } else { v }; if let Some(o) = c.der { if o != d || mat.is_none() { m.extend(self.limpa_der(aba, p, o)) } }
        let mut fin = v; let mut der = None; if let (Some(x), true) = (&mat, d != (1, 1)) {
            let fora = p.0 + d.0 > ML || p.1 + d.1 > MC; let ocup = fora || self.abas[aba].faixa(p, (p.0 + d.0 - 1, p.1 + d.1 - 1)).any(|(q, c)| q != p && c.pai != Some(p) && (c.v != V::Vazio || c.f.is_some())) || self.abas[aba].mescl.iter().any(|k| k.0.0 < p.0 + d.0 && k.1.0 >= p.0 && k.0.1 < p.1 + d.1 && k.1.1 >= p.1);
            if ocup { fin = V::E(E::Despejar); self.desp.insert((aba, p)); if c.der.is_some() { m.extend(self.limpa_der(aba, p, d)) } } else { der = Some(d); for i in 0..d.0 { for j in 0..d.1 { if (i, j) == (0, 0) { continue } let q = (p.0 + i, p.1 + j); let n = x.em(i as usize, j as usize); let n = if n == V::Vazio { V::N(0.) } else { n }; let k = self.ab(aba).mutc(q); if k.v != n || k.pai != Some(p) { k.v = n; k.pai = Some(p); m.push((aba, q)) } } } for c in p.1..p.1 + d.1 { self.ind.borrow_mut().remove(&(aba, c)); } }
        }
        let k = self.ab(aba).mutc(p); k.v = fin; k.der = der; self.ind.borrow_mut().remove(&(aba, p.1)); m
    }
    pub fn grava_calc(&mut self, aba: usize, p: P, v: V) { let m = self.grava(aba, p, v); let _ = m; }
    pub fn calcula(&self, aba: usize, p: P, f: &Form) -> V { let mut a = Amb::novo(self, aba, p); let mut v = a.ev(&f.ex); if f.imp { if let V::R(r) = v { if r.a != r.b { return a.ev(&Ex::Un('@', Box::new(f.ex.clone()))) } } } v = a.de(v); v }
    /// Recalcula o que depende das células mudadas.
    pub fn recalcula(&mut self, mud: Vec<Cid>) { if self.manual { self.pend.extend(mud); return } self.recalc(mud, true) }
    pub fn tudo(&mut self) { self.deps = None; self.ind.borrow_mut().clear(); let t: Vec<Cid> = self.deps().prec.keys().copied().collect(); self.circ.clear(); self.recalc(t, true); self.pend.clear() }
    fn recalc(&mut self, mut mud: Vec<Cid>, vol: bool) {
        self.deps(); mud.extend(self.desp.drain()); if vol { mud.extend(self.deps.as_ref().unwrap().vol.iter().copied()) } let mut circ: HashSet<Cid> = self.circ.drain(..).collect(); mud.extend(circ.iter().copied());
        for rod in 0..12 {
            let d = self.deps.as_ref().unwrap(); let mut suj: HashMap<Cid, (Vec<Cid>, u32)> = HashMap::new(); let mut fila: VecDeque<Cid> = VecDeque::new(); let mut vis: HashSet<Cid> = HashSet::new();
            for x in mud.drain(..) { if vis.insert(x) { fila.push_back(x) } } while let Some(x) = fila.pop_front() { let ds = d.de(x); for y in &ds { if vis.insert(*y) { fila.push_back(*y) } } if d.prec.contains_key(&x) { suj.insert(x, (ds, 0)); } }
            if suj.is_empty() { break } let ks: Vec<Cid> = suj.keys().copied().collect(); for k in &ks { for y in suj[k].0.clone() { if let Some(s) = suj.get_mut(&y) { s.1 += 1 } } }
            let mut pr: Vec<Cid> = ks.iter().filter(|k| suj[k].1 == 0).copied().collect(); pr.sort_unstable_by(|a, b| b.cmp(a)); let mut novos = vec![]; let mut feitos = 0;
            let mut faz = |s: &mut Self, k: Cid| { if let Some(f) = s.abas[k.0].get(k.1).and_then(|c| c.f.clone()) { let v = s.calcula(k.0, k.1, &f); novos.extend(s.grava(k.0, k.1, v)) } };
            while let Some(k) = pr.pop() { feitos += 1; circ.remove(&k); faz(self, k); for y in std::mem::take(&mut suj.get_mut(&k).unwrap().0) { if let Some(s) = suj.get_mut(&y) { s.1 -= 1; if s.1 == 0 { pr.push(y) } } } }
            if feitos < suj.len() { let mut r: Vec<Cid> = suj.iter().filter(|x| x.1.1 > 0).map(|x| *x.0).collect(); r.sort_unstable(); if self.iter { let (q, d) = (self.cfg["calc"]["iterN"].as_f64().unwrap_or(100.).clamp(1., 32767.) as usize, self.cfg["calc"]["iterD"].as_f64().unwrap_or(0.001)); for _ in 0..q { let mut maior = 0f64; for k in &r { let num = |s: &Self| if let V::N(x) = s.abas[k.0].valor(k.1) { x } else { 0. }; let a = num(self); faz(self, *k); maior = maior.max((num(self) - a).abs()) } if maior < d { break } } } else { for k in &r { self.grava(k.0, k.1, V::N(0.)); circ.insert(*k); } } }
            // INDIRETO e DESLOC podem ter lido algo ainda não recalculado.
            let din: Vec<Cid> = if rod == 0 { self.deps.as_ref().unwrap().din.iter().filter(|k| suj.contains_key(k) && !circ.contains(k)).copied().collect() } else { vec![] }; mud = novos; mud.extend(din); if mud.is_empty() { break }
        } self.circ = circ.into_iter().collect(); self.circ.sort_unstable(); self.rev += 1
    }
    pub fn precedentes(&mut self, x: Cid) -> Vec<Area> { self.deps().prec.get(&x).cloned().unwrap_or_default() }
    pub fn dependentes(&mut self, x: Cid) -> Vec<Cid> { let mut v = self.deps().de(x); v.sort_unstable(); v.dedup(); v }
    // ---------- entrada ----------
    /// Interpreta o que foi digitado: fórmula, número, data, lógico, erro ou texto.
    pub fn entrada(&self, t: &str, texto: bool) -> Result<(V, Option<Arc<Form>>, Option<&'static str>), String> {
        if t.is_empty() { return Ok((V::Vazio, None, None)) } if texto && !t.starts_with('=') { return Ok((tx(t), None, None)) } if let Some(r) = t.strip_prefix('\'') { return Ok((tx(r), None, None)) }
        let fo = if t.len() > 1 && t.starts_with('=') { Some(&t[1..]) } else if t.len() > 1 && (t.starts_with('+') || t.starts_with('-')) && fmt::valor(t).is_none() && t[1..].starts_with(|c: char| c.is_alphanumeric() || c == '(') && analisa_usuario(t).is_ok_and(|e| { let mut n = false; e.visita(&mut |x| n |= matches!(x, Ex::Nome(_))); !n }) { Some(t.strip_prefix('+').unwrap_or(t)) } else { None };
        if let Some(f) = fo { let ex = analisa_usuario(f)?; return Ok((V::Vazio, Some(Arc::new(Form { ex, imp: false, mat: None })), None)) }
        if let Some((n, f)) = fmt::valor(t) { return Ok((V::N(n), None, f)) } match t.to_uppercase().as_str() { "VERDADEIRO" | "TRUE" => return Ok((V::B(true), None, None)), "FALSO" | "FALSE" => return Ok((V::B(false), None, None)), _ => {} } if let Some(e) = E::de(t) { return Ok((V::E(e), None, None)) } if t.chars().count() > 32767 { return Err("o texto passa de 32.767 caracteres".into()) } Ok((tx(t), None, None))
    }
    /// Formato herdado por uma fórmula (data, moeda, porcentagem) quando a célula está no Geral.
    pub fn herda(&self, aba: usize, p: P, ex: &Ex) -> Option<String> {
        match ex { Ex::Fn(f, x) => match f.en { "TODAY" | "DATE" | "EDATE" | "EOMONTH" | "WORKDAY" | "WORKDAY.INTL" | "DATEVALUE" => Some("dd/mm/yyyy".into()), "NOW" => Some("dd/mm/yyyy hh:mm".into()), "TIME" | "TIMEVALUE" => Some("hh:mm".into()), "PMT" | "PV" | "FV" | "IPMT" | "PPMT" | "NPV" | "SLN" | "DDB" | "DB" | "SYD" => Some("\"R$\" #,##0.00".into()), "RATE" | "IRR" | "XIRR" | "MIRR" => Some("0.00%".into()), "SUM" | "MAX" | "MIN" | "AVERAGE" | "IF" | "IFERROR" | "ROUND" | "SUBTOTAL" | "INDEX" | "VLOOKUP" | "XLOOKUP" | "ABS" | "MEDIAN" => { let i = match f.en { "IF" => 1, "SUBTOTAL" => 1, _ => 0 }; if matches!(f.en, "INDEX" | "VLOOKUP" | "XLOOKUP") { return None } x.get(i).and_then(|e| self.herda(aba, p, e)) } _ => None },
            Ex::R(r) => { let i = match &r.aba { Some(n) => self.idx(n)?, None => aba }; let f = self.fmt_em(i, r.a); if f == "General" || f == "@" { None } else { Some(f.into()) } } Ex::Par(a) | Ex::Un(_, a) => self.herda(aba, p, a), Ex::Bin("+" | "-", a, b) => { let (x, y) = (self.herda(aba, p, a), self.herda(aba, p, b)); if let (Some(x), Some(y), Ex::Bin("-", ..)) = (&x, &y, ex) { if fmt::eh_data(x) && fmt::eh_data(y) && !x.contains('h') { return None } } x.or(y) } Ex::Bin("*", a, b) => { let (x, y) = (self.herda(aba, p, a), self.herda(aba, p, b)); let m = |z: &Option<String>| z.as_ref().is_some_and(|z| !z.contains('%') && !fmt::eh_data(z)); if m(&x) { x } else if m(&y) { y } else { None } } Ex::Bin("/", a, b) => { let x = self.herda(aba, p, a)?; if self.herda(aba, p, b).is_some() || x.contains('%') || fmt::eh_data(&x) { None } else { Some(x) } } _ => None }
    }
    /// Texto para a barra de fórmulas.
    pub fn editavel(&self, aba: usize, p: P) -> String { let Some(c) = self.abas[aba].get(p) else { return String::new() }; if let Some(f) = &c.f { return format!("={}", f.ex.txt(Id::Pt)) } if c.pai.is_some() { let q = c.pai.unwrap(); return self.editavel(aba, q) } match &c.v { V::N(n) => { let f = self.fmt(c.e); if fmt::eh_data(f) && *n >= 0. { let h = n.fract() != 0.; return fmt::formata(&c.v, if *n < 1. { "hh:mm:ss" } else if h { "dd/mm/yyyy hh:mm:ss" } else { "dd/mm/yyyy" }).0.unwrap_or_default() } if f.contains('%') { return format!("{}%", fmt::geral(n * 100.)) } fmt::geral(*n) } V::T(t) => { if self.fmt(c.e) != "@" && (t.starts_with(['=', '\'', '+']) || fmt::valor(t).is_some() || matches!(t.to_uppercase().as_str(), "VERDADEIRO" | "FALSO")) { format!("'{t}") } else { t.to_string() } } V::Vazio => String::new(), v => super::avalia::txt(v).unwrap_or_else(|e| e.pt().into()) } }
    pub fn mostra(&self, aba: usize, p: P) -> String { match self.abas[aba].get(p) { Some(c) => fmt::formata(&c.v, self.fmt(c.e)).0.unwrap_or("#####".into()), None => String::new() } }
    /// Aplica f a todas as referências de todas as fórmulas, nomes, gráficos e regras.
    pub fn em_refs(&mut self, f: &mut dyn FnMut(usize, &mut Ref) -> bool) {
        let mut str_f = |i: usize, s: &str, f: &mut dyn FnMut(usize, &mut Ref) -> bool| -> Option<String> { let mut e = analisa(s.trim_start_matches('='), false).ok()?; e.refs_mut(&mut |r| f(i, r)); Some(e.txt(Id::En)) };
        for i in 0..self.abas.len() { let ks: Vec<P> = self.abas[i].cel.iter().filter(|x| x.1.f.is_some()).map(|x| *x.0).collect(); let a = Arc::make_mut(&mut self.abas[i]); for k in ks { let c = a.cel.get_mut(&k).unwrap(); let mut n = (**c.f.as_ref().unwrap()).clone(); n.ex.refs_mut(&mut |r| f(i, r)); c.f = Some(Arc::new(n)) }
            fn anda(v: &mut Value, g: &mut dyn FnMut(&str) -> Option<String>) { match v { Value::Object(o) => for (k, x) in o.iter_mut() { if matches!(k.as_str(), "vals" | "cats" | "nomeRef" | "tamRef" | "rotCel" | "celulas" | "celula" | "f1" | "f2" | "formula" | "dados") { if let Some(s) = x.as_str() { if s.starts_with('=') || matches!(k.as_str(), "vals" | "cats" | "nomeRef" | "tamRef" | "rotCel" | "celulas" | "celula" | "formula" | "dados") { if let Some(n) = g(s) { *x = json!(if s.starts_with('=') { format!("={n}") } else { n }) } } } } else { anda(x, g) } }, Value::Array(l) => l.iter_mut().for_each(|x| anda(x, g)), _ => {} } }
            for v in a.cf.iter_mut().chain(a.val.iter_mut()).chain(a.obj.iter_mut()).chain(a.mini.iter_mut()) { anda(v, &mut |s| str_f(i, s, f)) } for d in a.din.iter_mut() { if let Some(s) = d["fonte"].as_str().filter(|s| s.contains('!')) { if let Some(n) = str_f(i, s, f) { d["fonte"] = json!(n) } } for x in d["fontes"].as_array_mut().into_iter().flatten() { if let Some(n) = x.as_str().filter(|s| s.contains('!')).and_then(|s| str_f(i, s, f)) { *x = json!(n) } } } }
        for n in self.nomes.values_mut() { n.ex.refs_mut(&mut |r| f(usize::MAX, r)) } self.estrutura()
    }
}
/// Retângulo guardado em JSON: [l0,c0,l1,c1].
pub fn ret(v: &Value) -> Option<(P, P)> { let a = v.as_array()?; let g = |i: usize| a.get(i).and_then(Value::as_u64).map(|n| n as u32); Some(((g(0)?, g(1)?), (g(2)?, g(3)?))) }
pub fn jret(a: P, b: P) -> Value { json!([a.0, a.1, b.0, b.1]) }
pub fn contem(a: P, b: P, p: P) -> bool { a.0 <= p.0 && p.0 <= b.0 && a.1 <= p.1 && p.1 <= b.1 }
#[allow(dead_code)] fn _n(v: &V) { let _ = num(v); }
