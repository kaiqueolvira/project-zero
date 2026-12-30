//! Escolha do caminho quando um filtro pode chegar à mesma tabela por mais de um lado.
//! Ordem da documentação: só um→muitos; um→muitos ou muitos↔muitos; só muitos→um; ida e volta por uma tabela
//! do meio; a mesma ida e volta com muitos↔muitos; o resto. Empatou, vale o que tem USERELATIONSHIP e o mais curto.
use super::*;

/// Passo do filtro, da origem para o destino: '1' um→muitos, 'N' muitos→um, 'M' muitos↔muitos, '=' um para um.
type Passo = (usize, char);

fn prioridade(p: &[char]) -> u8 {
    let p: Vec<char> = p.iter().copied().filter(|c| *c != '=').collect(); let i = p.iter().position(|c| *c == 'N').unwrap_or(p.len());
    if p.iter().all(|c| *c == '1') { 1 } else if i == p.len() { 2 } else if p.iter().all(|c| *c == 'N') { 3 }
    else if p[..i].iter().all(|c| *c == '1') && p[i..].iter().all(|c| *c == 'N') { 4 } else if p[i..].iter().all(|c| *c != '1') { 5 } else { 6 }
}
/// Nota de cada caminho, já sem as relações que aparecem em todos eles.
fn notas(ps: &[Vec<Passo>]) -> Vec<u8> {
    ps.iter().map(|p| prioridade(&p.iter().filter(|x| !ps.iter().all(|q| q.iter().any(|y| y.0 == x.0))).map(|x| x.1).collect::<Vec<_>>())).collect()
}

impl<'a> Ev<'a> {
    /// O desenho das relações tem alguma volta? Sem volta não existe escolha a fazer.
    pub fn tem_volta(m: &Modelo) -> bool {
        let mut p: Vec<usize> = (0..m.tabs.len()).collect(); fn raiz(p: &mut [usize], mut x: usize) -> usize { while p[x] != x { p[x] = p[p[x]]; x = p[x] } x }
        m.rels.iter().any(|r| { let (a, b) = (raiz(&mut p, r.de.0), raiz(&mut p, r.para.0)); p[a] = b; a == b })
    }
    /// Todos os caminhos pelos quais um filtro chega a `t`, por tabela de origem.
    fn chegadas(&self, t: usize, cx: &Cx) -> BTreeMap<usize, Vec<Vec<Passo>>> {
        fn go(e: &Ev, t: usize, cx: &Cx, vis: &mut Vec<usize>, ate: &mut Vec<Passo>, o: &mut BTreeMap<usize, Vec<Vec<Passo>>>, n: &mut usize) {
            for (r, viz, muitos) in e.vizinhas(t, cx, 0).collect::<Vec<_>>() {
                if vis.contains(&viz) || *n > 2000 { continue } *n += 1;
                let rel = &e.m.rels[r]; ate.push((r, if rel.nn() { 'M' } else if rel.card == "1:1" { '=' } else if muitos { '1' } else { 'N' })); vis.push(viz);
                o.entry(viz).or_default().push(ate.iter().rev().copied().collect()); go(e, viz, cx, vis, ate, o, n); vis.pop(); ate.pop();
            }
        }
        let mut o = BTreeMap::new(); go(self, t, cx, &mut vec![t], &mut vec![], &mut o, &mut 0); o
    }
    /// Relações que ficam de fora ao filtrar `t`, porque há caminho melhor.
    pub fn fora_do_caminho(&self, t: usize, cx: &Cx) -> u64 {
        if !self.volta { return 0 }
        let mut fontes: Vec<usize> = cx.f.keys().map(|k| k.0).chain(cx.lin.keys().copied()).filter(|x| *x != t).collect(); fontes.sort_unstable(); fontes.dedup(); if fontes.is_empty() { return 0 }
        let k = (t, fontes, cx.usa.iter().copied().collect::<Vec<_>>(), cx.cruza.clone()); if let Some(x) = self.cams.borrow().get(&k) { return *x }
        let (mut usa, mut todas, mut escolheu) = (0u64, 0u64, false);
        for (o, ps) in self.chegadas(t, cx) {
            for p in &ps { for x in p { todas |= 1 << x.0 } } if !k.1.contains(&o) { continue }
            escolheu |= ps.len() > 1; let ns = notas(&ps);
            if let Some(i) = (0..ps.len()).min_by_key(|&i| (ns[i], std::cmp::Reverse(ps[i].iter().filter(|x| cx.usa.contains(&x.0)).count()), ps[i].len())) { for x in &ps[i] { usa |= 1 << x.0 } }
        }
        let r = if escolheu { todas & !usa } else { 0 }; self.cams.borrow_mut().insert(k, r); r
    }
}
/// Duas rotas com a mesma prioridade entre as mesmas tabelas, uma delas passando pela relação `r`.
pub fn empate(m: &Modelo, r: usize) -> Option<(String, String)> {
    let e = Ev::new(m); if !e.volta { return None } let cx = Cx::default();
    for t in 0..m.tabs.len() { for (o, ps) in e.chegadas(t, &cx) {
        if ps.len() < 2 { continue } let ns = notas(&ps); let m0 = *ns.iter().min()?; let b: Vec<_> = ps.iter().zip(&ns).filter(|x| *x.1 == m0).map(|x| x.0).collect();
        if b.len() > 1 && b.iter().any(|p| p.iter().any(|x| x.0 == r)) { return Some((m.tabs[o].nome.clone(), m.tabs[t].nome.clone())) }
    } }
    None
}
