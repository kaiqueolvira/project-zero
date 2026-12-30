//! Agregações: uma tabela de resumo responde às contas no lugar da tabela detalhada quando tem tudo que a pergunta precisa.
//! Junto ficam o comportamento do filtro de valor (combina filtros da mesma tabela) e o aviso de que a tabela detalhada foi lida.
use super::*;
use std::cell::Cell as Ce;

/// O que uma coluna do resumo guarda. `Linhas` conta linhas do detalhe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fun { Grupo, Soma, Min, Max, Conta, Linhas }
impl Fun {
    pub fn de(s: &str) -> Option<Fun> { Some(match s { "agrupar" => Fun::Grupo, "soma" => Fun::Soma, "minimo" => Fun::Min, "maximo" => Fun::Max, "contagem" => Fun::Conta, "linhas" => Fun::Linhas, _ => return None }) }
}
#[derive(Clone, Debug)]
pub struct Item { pub col: usize, pub fun: Fun, /** Coluna do detalhe (ou de uma dimensão, em Grupo). */ pub org: Option<C> }
#[derive(Clone, Debug)]
pub struct Agreg { pub tab: usize, pub det: usize, pub prec: i64, pub itens: Vec<Item> }

thread_local! { static TOCOU: Ce<bool> = const { Ce::new(false) }; static ACERTOS: Ce<usize> = const { Ce::new(0) }; }
/// Zera e devolve se alguma tabela aberta só pela estrutura teve as linhas pedidas.
pub fn tocou() -> bool { TOCOU.with(|t| t.replace(false)) }
/// Zera e devolve quantas contas o resumo respondeu.
pub fn acertos() -> usize { ACERTOS.with(|t| t.replace(0)) }
pub(super) fn marca_toque(t: &Tabela) { if t.casca { TOCOU.with(|x| x.set(true)) } }

type Passa<'b> = Box<dyn Fn(&V) -> bool + 'b>;
impl<'a> Ev<'a> {
    /// Resposta pelo resumo, quando ele cobre a conta e os filtros. None: calcula no detalhe.
    pub fn agregado(&self, op: &str, c: Option<C>, t: usize, cx: &Cx) -> Option<Result<V>> {
        if self.m.agregs.is_empty() || cx.lin.contains_key(&t) || !cx.usa.is_empty() || !cx.cruza.is_empty() { return None }
        for g in self.m.agregs.iter().filter(|g| g.det == t) {
            let de = |f: Fun, c: Option<C>| g.itens.iter().find(|i| i.fun == f && (f == Fun::Linhas || i.org == c)).map(|i| i.col); let linhas = || de(Fun::Linhas, None);
            let cols: Vec<usize> = match op { "soma" => vec![de(Fun::Soma, c)], "minimo" => vec![de(Fun::Min, c)], "maximo" => vec![de(Fun::Max, c)], "contagem" => vec![de(Fun::Conta, c)], "linhas" => vec![linhas()], "media" => vec![de(Fun::Soma, c), de(Fun::Conta, c)], "distintos" => vec![de(Fun::Grupo, c)], _ => return None }.into_iter().collect::<Option<Vec<_>>>().unwrap_or_default();
            if cols.is_empty() { continue }
            let Some(ls) = self.linhas_resumo(g, cx) else { continue }; ACERTOS.with(|x| x.set(x.get() + 1));
            let a = &self.m.tabs[g.tab]; let k = |i: usize, op: &str| agrega(op, ls.iter().map(|&l| a.cols[cols[i]].v(l)));
            return Some(match op {
                "distintos" => { let mut v: Vec<u32> = ls.iter().map(|&l| a.cols[cols[0]].cod[l]).collect(); v.sort_unstable(); v.dedup(); Ok(if v.is_empty() { V::Null } else { V::Num(v.len() as f64) }) }
                "minimo" | "maximo" => k(0, op),
                "media" => k(0, "soma").and_then(|s| Ok(match (s.num(), k(1, "soma")?.num()) { (Some(s), Some(n)) if n != 0.0 => V::Num(s / n), _ => V::Null })),
                _ => k(0, "soma"),
            });
        }
        None
    }
    /// Linhas do resumo que passam pelos mesmos filtros que chegariam ao detalhe. None: algum filtro não cabe no resumo.
    fn linhas_resumo(&self, g: &Agreg, cx: &Cx) -> Option<Vec<usize>> {
        let grupo = |c: C| g.itens.iter().find(|i| i.fun == Fun::Grupo && i.org == Some(c)).map(|i| i.col); let mut ps: Vec<(usize, Passa)> = vec![];
        for ((_, c), f) in cx.f.range((g.det, 0)..(g.det + 1, 0)) { ps.push((grupo((g.det, *c))?, self.passa_v((g.det, *c), f.clone()))) }
        let vis = self.fora_do_caminho(g.det, cx);
        for (r, o, muitos) in self.vizinhas(g.det, cx, vis) {
            if !self.afetada(o, cx, vis | 1 << r) { continue } if !muitos { return None } let rel = &self.m.rels[r];
            if let Some(k) = grupo(rel.de) {
                // a chave está no resumo: vale o conjunto de valores que sobrou na dimensão
                let d = self.col(rel.para); let mut ok = vec![false; d.dict.len()]; for &l in self.linhas_v(o, cx, vis | 1 << r).iter() { ok[d.cod[l as usize] as usize] = true }
                let ix: HashMap<&V, usize> = d.dict.iter().enumerate().skip(1).map(|(i, v)| (v, i)).collect(); let vazio = ok[0] && !rel.sem_branco();
                ps.push((k, Box::new(move |v| match ix.get(v) { Some(&i) => ok[i], None => vazio })));
            } else {
                // sem a chave, só serve se cada filtro da dimensão for de uma coluna copiada para o resumo
                if cx.lin.contains_key(&o) || self.vizinhas(o, cx, vis | 1 << r).any(|(s, p, _)| self.afetada(p, cx, vis | 1 << r | 1 << s)) { return None }
                for ((_, c), f) in cx.f.range((o, 0)..(o + 1, 0)) { ps.push((grupo((o, *c))?, self.passa_v((o, *c), f.clone()))) }
            }
        }
        let a = &self.m.tabs[g.tab]; let ms: Vec<(usize, Vec<bool>)> = ps.iter().map(|(k, p)| (*k, a.cols[*k].dict.iter().map(p).collect())).collect();
        Some((0..a.n).filter(|&l| ms.iter().all(|(k, m)| m[a.cols[*k].cod[l] as usize])).collect())
    }
    fn passa_v(&self, c: C, f: F) -> Passa<'a> { let ix: HashMap<&'a V, u32> = self.col(c).dict.iter().enumerate().map(|(i, v)| (v, i as u32)).collect(); Box::new(move |v| ix.get(v).is_some_and(|&i| f.tem(i))) }
    /// Filtros em colunas da mesma tabela passam a valer pelas combinações que existem: tirar um depois não solta o outro.
    pub fn combina(&self, cx: &mut Cx) {
        let mut ts: Vec<usize> = cx.f.keys().map(|c| c.0).collect(); ts.dedup();
        for t in ts {
            let cs: Vec<C> = cx.f.keys().filter(|c| c.0 == t).copied().collect(); if cs.len() < 2 || self.m.tabs[t].casca { continue }
            let mut so = Cx { f: cs.iter().map(|c| (*c, cx.f[c].clone())).collect(), ..Default::default() }; if let Some(l) = cx.lin.get(&t) { so.lin.insert(t, l.clone()); }
            let tab = &self.m.tabs[t]; let ls: Vec<usize> = (0..tab.total()).filter(|&l| so.f.iter().all(|(c, f)| f.tem(tab.cols[c.1].cod[l])) && so.lin.get(&t).is_none_or(|(_, m)| m[l])).collect();
            for c in cs { let k = self.col(c); let mut m = vec![false; k.dict.len()]; for &l in &ls { m[k.cod[l] as usize] = true } if (0..m.len()).any(|i| cx.f[&c].tem(i as u32) && !m[i]) { let g = self.novo_cj(m); cx.f.insert(c, g); } }
        }
    }
}
