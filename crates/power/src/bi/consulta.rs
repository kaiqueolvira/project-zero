//! Do visual (campos, filtros, detalhamento) para os números. Usado pela tela, pelo MCP e pela exportação.
use super::{visual::{calculos, Malha}, dax::{conta, Cx, Ev, C}, modelo::{agregacao, Modelo}, tabela::{agrega, compara, de_js, ord, V}};
use crate::{fmt, txt};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use std::{collections::HashMap, rc::Rc};

#[derive(Clone, Debug)]
pub enum Q { Col(C, String), Med(usize) }
#[derive(Clone, Debug)]
pub struct Valor { pub q: Q, pub nome: String, pub fmt: String, pub pct: bool, pub json: Value,
    /// Calculado só para uma regra ou opção; não aparece nem segura a linha.
    pub extra: bool }
#[derive(Clone, Debug)]
pub struct Dim { pub c: C, pub nome: String, pub fmt: String, pub json: Value }

pub fn lista<'a>(v: &'a Value, k: &str) -> &'a [Value] { v[k].as_array().map(Vec::as_slice).unwrap_or(&[]) }
pub fn e_dim(m: &Modelo, f: &Value) -> Result<bool> {
    if !txt(f, "medida").is_empty() { return Ok(false) }
    let c = m.campo(txt(f, "tabela"), txt(f, "coluna"))?;
    Ok(match txt(f, "op") { "nenhuma" => true, "" => { let k = &m.tabs[c.0].cols[c.1]; let a = agregacao(k); a == "nenhuma" || !k.numerica() } _ => false })
}
pub fn valor(m: &Modelo, f: &Value) -> Result<Valor> {
    let nome = |d: String| if txt(f, "nome").is_empty() { d } else { txt(f, "nome").to_owned() };
    let pct = txt(f, "mostrar") == "pct_total";
    if !txt(f, "medida").is_empty() {
        let i = m.med(txt(f, "medida")).ok_or_else(|| anyhow!("medida não encontrada: {}", txt(f, "medida")))?;
        if let Err(e) = &m.meds[i].ast { bail!("medida [{}]: {e}", m.meds[i].nome) }
        return Ok(Valor { q: Q::Med(i), nome: nome(m.meds[i].nome.clone()), fmt: if pct { "0.0%".into() } else if !txt(f, "formato").is_empty() { txt(f, "formato").into() } else { m.meds[i].formato.clone() }, pct, json: f.clone(), extra: false });
    }
    let c = m.campo(txt(f, "tabela"), txt(f, "coluna"))?;
    let k = &m.tabs[c.0].cols[c.1];
    // "não resumir" só vale onde o campo agrupa (tabelas); num poço de valores cai na agregação padrão
    let op = match txt(f, "op") { "" | "nenhuma" => match agregacao(k) { "nenhuma" => "contagem", a => a }, o => o }.to_owned();
    agrega(&op, std::iter::empty())?;
    let r = match &*op { "soma" => "Soma", "media" => "Média", "minimo" => "Mínimo", "maximo" => "Máximo", "contagem" => "Contagem", "distintos" => "Contagem distinta", "mediana" => "Mediana", "desvio" => "Desvio padrão", "variancia" => "Variância", "primeiro" => "Primeiro", "ultimo" => "Último", _ => "Linhas" };
    let fm = if pct { "0.0%".into() } else if !txt(f, "formato").is_empty() { txt(f, "formato").into() } else if matches!(&*op, "contagem" | "distintos" | "linhas") { "#,##0".into() } else if !k.formato.is_empty() { k.formato.clone() } else { match &*k.tipo { "moeda" => "R$ #,##0.00", "percentual" => "0.00%", "data" | "datahora" => "", "inteiro" if op != "media" => "#,##0", _ => "#,##0.00" }.into() };
    Ok(Valor { q: Q::Col(c, op), nome: nome(format!("{r} de {}", k.nome)), fmt: fm, pct, json: f.clone(), extra: false })
}
pub fn dim(m: &Modelo, f: &Value) -> Result<Dim> {
    if !txt(f, "medida").is_empty() { bail!("a medida [{}] não pode agrupar; use uma coluna", txt(f, "medida")) }
    let c = m.campo(txt(f, "tabela"), txt(f, "coluna"))?; let k = &m.tabs[c.0].cols[c.1];
    let nome = if !txt(f, "nome").is_empty() { txt(f, "nome").to_owned() } else if let Some(p) = k.auto_de { k.nome[m.tabs[c.0].cols[p].nome.len() + 1..].to_owned() } else { k.nome.clone() };
    let fm = if !txt(f, "formato").is_empty() { txt(f, "formato").into() } else if !k.formato.is_empty() { k.formato.clone() } else { match &*k.tipo { "moeda" => "R$ #,##0.00", "percentual" => "0.00%", _ => "" }.into() };
    Ok(Dim { c, nome, fmt: fm, json: json!({"tabela": m.tabs[c.0].nome, "coluna": k.nome}) })
}
pub fn rotulo(v: &V, f: &str) -> String { if v.vazio() { "(Em branco)".into() } else { fmt::formatar(v, f) } }
pub fn padrao(v: &V, f: &str) -> String { if f.is_empty() { match v { V::Num(n) => fmt::formatar(v, if n.fract() == 0.0 { "#,##0" } else { "#,##0.00" }), v => v.txt() } } else { fmt::formatar(v, f) } }
pub fn texto_valor(v: &Valor, x: &V) -> String { padrao(x, &v.fmt) }
/// Texto com a máscara calculada (formato dinâmico) quando a medida ou o item de cálculo tiver uma.
pub fn texto_din(v: &Valor, x: &V, m: &Option<String>) -> String { match m { Some(m) if !v.pct => padrao(x, m), _ => texto_valor(v, x) } }
/// Troca cada parâmetro de campo pelos campos escolhidos no contexto. Devolve `None` se o visual não usa nenhum.
pub fn sem_parametros(ev: &Ev, v: &Value, fora: &[&[Value]]) -> Result<Option<Value>> {
    // a segmentação do parâmetro escolhe o campo; com "valores_campo" ela mostra os valores do campo escolhido
    if txt(v, "tipo") == "segmentacao" && v["formato"]["valores_campo"] != true { return Ok(None) }
    let par = |f: &Value| ev.m.tab(txt(f, "tabela")).filter(|&t| ev.m.tabs[t].param); let usa = v["campos"].as_object().is_some_and(|m| m.values().any(|l| l.as_array().into_iter().flatten().any(|f| par(f).is_some()))); if !usa { return Ok(None) }
    let mut v = v.clone(); let fs = [fora, &[lista(&v, "filtros")]].concat(); let cx = contexto(ev, &Cx::default(), &fs.iter().map(|x| x.to_vec()).collect::<Vec<_>>().iter().map(Vec::as_slice).collect::<Vec<_>>())?.0;
    for l in v["campos"].as_object_mut().into_iter().flat_map(|m| m.values_mut()) {
        let mut o = vec![];
        for f in l.as_array().into_iter().flatten() { let Some(t) = par(f) else { o.push(f.clone()); continue }; let tab = &ev.m.tabs[t];
            let mut ls: Vec<usize> = ev.linhas(t, &cx).iter().map(|&l| l as usize).filter(|&l| l < tab.n).collect(); ls.sort_by(|a, b| ord(tab.cols[2].v(*a), tab.cols[2].v(*b)));
            for i in ls { let r = tab.cols[1].v(i).txt(); let (tn, cn) = r.rsplit_once('[').map(|(a, b)| (a.trim().trim_matches('\'').to_owned(), b.trim_end_matches(']').to_owned())).ok_or_else(|| anyhow!("parâmetro de campo {}: referência inválida '{r}'", tab.nome))?; let mut n = f.clone(); n["nome"] = json!(tab.cols[0].v(i).txt()); n["parametro"] = json!(tab.nome); if ev.m.tab(&tn).is_some_and(|t| ev.m.tabs[t].col(&cn).is_some()) { n["tabela"] = json!(tn); n["coluna"] = json!(cn) } else if ev.m.med(&cn).is_some() { n["medida"] = json!(cn); if let Some(x) = n.as_object_mut() { x.remove("tabela"); x.remove("coluna"); } } else { bail!("parâmetro de campo {}: {r} não existe", tab.nome) } o.push(n) }
        }
        *l = json!(o);
    }
    Ok(Some(v))
}

impl Ev<'_> {
    pub fn masc(&self, q: &Q, cx: &Rc<Cx>) -> Option<String> { match q { Q::Med(i) => self.mascara(*i, cx), _ => None } }
    pub fn calc(&self, q: &Q, cx: &Rc<Cx>) -> Result<V> {
        match q {
            Q::Med(i) => self.medida(*i, cx).map_err(|e| e.context(format!("medida [{}]", self.m.meds[*i].nome))),
            Q::Col(c, op) => { let t = &self.m.tabs[c.0]; let k = &t.cols[c.1]; let r = self.linhas(c.0, cx); let v = agrega(op, r.iter().filter(|&&l| (l as usize) < t.n).map(|&l| k.v(l as usize)))?; Ok(if matches!((&v, &**op), (V::Num(n), "contagem" | "distintos" | "linhas") if *n == 0.0) { V::Null } else { v }) }
        }
    }
    /// Junta um filtro ao contexto. Filtros sobre medidas são devolvidos para aplicar depois do cálculo.
    pub fn filtrar(&self, cx: &mut Cx, f: &Value) -> Result<bool> {
        if f["desligado"].as_bool() == Some(true) || super::filtro::vazio(f) { return Ok(true) }
        if !txt(f, "medida").is_empty() { return Ok(false) }
        if let Some(cs) = f["campos"].as_array() {
            // seleção de outro visual: várias combinações de valores
            let cs = cs.iter().map(|x| self.m.campo(txt(x, "tabela"), txt(x, "coluna"))).collect::<Result<Vec<_>>>()?; let fora = f["excluir"] == true; if cs.is_empty() { return Ok(true) }
            // uma combinação mais curta vale para tudo que está abaixo dela (hierarquia)
            let vs: Vec<Vec<u32>> = lista(f, "valores").iter().filter_map(|t| cs.iter().zip(t.as_array()?).map(|(c, x)| self.codigo(*c, x)).collect::<Option<Vec<u32>>>()).collect();
            if cs.len() > 1 && cs.iter().all(|c| c.0 == cs[0].0) {
                let t = &self.m.tabs[cs[0].0]; let m = (0..=t.n).map(|l| vs.iter().any(|v| cs.iter().zip(v).all(|(c, x)| t.cols[c.1].cod[l] == *x)) != fora).collect(); self.por_linhas(cx, cs[0].0, m);
            } else {
                if cs.len() > 1 { self.tuplas(cx, &cs, &vs, fora) }
                if cs.len() == 1 || !fora { for (i, c) in cs.iter().enumerate() { if vs.iter().any(|v| v.len() <= i) { continue } let mut m = vec![false; self.m.tabs[c.0].cols[c.1].dict.len()]; for v in &vs { m[v[i] as usize] = true } if fora { for x in &mut m { *x = !*x } } let g = self.novo_cj(m); self.intersecta(cx, *c, g) } }
            }
            return Ok(true);
        }
        let c = self.m.campo(txt(f, "tabela"), txt(f, "coluna"))?;
        let k = &self.m.tabs[c.0].cols[c.1];
        if let Some(t) = f["topn"].as_object() {
            let n = t.get("n").and_then(Value::as_u64).unwrap_or(10) as usize; let fim = t.get("fim").and_then(Value::as_bool).unwrap_or(false);
            let q = valor(self.m, t.get("por").ok_or_else(|| anyhow!("o filtro N principais precisa de 'por'"))?)?.q;
            let mut v = vec![];
            for x in self.valores(c, cx) { let y = self.calc(&q, &Rc::new(self.com(cx, &[c], &[x])))?; if !matches!(y, V::Null) { v.push((x, y)) } }
            v.sort_by(|a, b| { let o = ord(&a.1, &b.1); if fim { o } else { o.reverse() } });
            let mut m = vec![false; k.dict.len()]; for (x, _) in v.into_iter().take(n) { m[x as usize] = true }
            let g = self.novo_cj(m); self.intersecta(cx, c, g); return Ok(true);
        }
        if txt(f, "op") == "relativo" { let (i, z) = super::filtro::relativo(&f["valor"], &k.dict)?; let m = k.dict.iter().map(|v| matches!(v, V::Date(x) if *x >= i - 1e-7 && *x < z - 1e-7)).collect(); let g = self.novo_cj(m); self.intersecta(cx, c, g); return Ok(true) }
        let uma = [f.clone()];
        let cs = if f["conds"].is_array() { lista(f, "conds") } else { &uma };
        let ou = txt(f, "juncao") == "ou";
        let mut m = Vec::with_capacity(k.dict.len());
        for v in &k.dict { let mut r = !ou; for x in cs { let y = compara(v, txt(x, "op"), &x["valor"])?; if ou { r |= y } else { r &= y } } m.push(r || cs.is_empty()) }
        let g = self.novo_cj(m); self.intersecta(cx, c, g);
        Ok(true)
    }
    pub fn codigo(&self, c: C, v: &Value) -> Option<u32> { let k = &self.m.tabs[c.0].cols[c.1]; if v.is_null() { return Some(0) } let x = de_js(v, k.e_data()); k.dict.iter().position(|y| *y == x || matches!((y, &x), (V::Str(a), V::Str(b)) if a.to_lowercase() == b.to_lowercase())).map(|i| i as u32) }
    pub fn dv(&self, d: &Dim, k: u32) -> &V { &self.m.tabs[d.c.0].cols[d.c.1].dict[k as usize] }
    /// Valor usado para ordenar a coluna (respeita "Classificar por coluna").
    fn ordem(&self, d: &Dim) -> HashMap<u32, V> { let t = &self.m.tabs[d.c.0]; let k = &t.cols[d.c.1]; let Some(o) = k.ordem else { return HashMap::new() }; let mut h = HashMap::new(); for l in 0..t.n { h.entry(k.cod[l]).or_insert_with(|| t.cols[o].v(l).clone()); } h }
}
/// Prepara contexto e filtros de medida a partir de listas de filtros.
pub fn contexto(ev: &Ev, base: &Cx, fs: &[&[Value]]) -> Result<(Cx, Vec<Value>)> {
    let (mut cx, mut pos) = (base.clone(), vec![]);
    // N principais por último, já com os outros filtros valendo
    for top in [false, true] { for f in fs.iter().flat_map(|x| x.iter()) { if f["topn"].is_object() == top && !ev.filtrar(&mut cx, f)? { pos.push(f.clone()) } } }
    Ok((cx, pos))
}
/// Filtro por medida numa tabela: vale no menor nível, e o total soma só as linhas que ficaram.
pub fn so_passam(ev: &Ev, cx: Cx, dims: &[Dim], pos: Vec<Value>) -> Result<(Cx, Vec<Value>)> {
    if pos.is_empty() || dims.is_empty() { return Ok((cx, pos)) }
    let vs: Vec<Vec<u32>> = agrupar(ev, &cx, dims, &[], &pos, &json!({}), usize::MAX)?.into_iter().map(|l| l.k).collect(); let cs: Vec<C> = dims.iter().map(|d| d.c).collect(); let mut n = cx;
    if cs.len() > 1 { ev.tuplas(&mut n, &cs, &vs, false) }
    for (i, c) in cs.iter().enumerate() { let mut m = vec![false; ev.m.tabs[c.0].cols[c.1].dict.len()]; for v in &vs { m[v[i] as usize] = true } let g = ev.novo_cj(m); ev.intersecta(&mut n, *c, g) }
    Ok((n, vec![]))
}
pub struct Linha { pub k: Vec<u32>, pub v: Vec<V>, pub f: Vec<Option<String>> }
/// Agrupa e calcula. `ordem`: {"campo": índice no conjunto dims+valores ou "", "desc": bool}.
pub fn agrupar(ev: &Ev, cx: &Cx, dims: &[Dim], vals: &[Valor], pos: &[Value], ordem: &Value, max: usize) -> Result<Vec<Linha>> {
    let cs: Vec<C> = dims.iter().map(|d| d.c).collect();
    let pq = pos.iter().map(|f| Ok((valor(ev.m, f)?.q, f))).collect::<Result<Vec<_>>>()?;
    let mut out = vec![];
    let total: Vec<V> = if vals.iter().any(|v| v.pct) { let c = Rc::new(cx.clone()); vals.iter().map(|v| if v.pct { ev.calc(&v.q, &c) } else { Ok(V::Null) }).collect::<Result<_>>()? } else { vec![] };
    'l: for k in ev.combos(&cs, cx)? {
        let c = Rc::new(ev.com(cx, &cs, &k));
        for (q, f) in &pq { let x = ev.calc(q, &c)?; let cs = if f["conds"].is_array() { lista(f, "conds").to_vec() } else { vec![(*f).clone()] }; for y in cs { if !compara(&x, txt(&y, "op"), &y["valor"])? { continue 'l } } }
        let mut v = Vec::with_capacity(vals.len());
        for (i, x) in vals.iter().enumerate() { let y = ev.calc(&x.q, &c)?; v.push(if x.pct { match &total[i] { V::Num(t) if *t != 0.0 && !matches!(y, V::Null) => conta("/", &y, &total[i])?, _ => V::Null } } else { y }) }
        if !dims.is_empty() && vals.iter().any(|x| !x.extra) && vals.iter().zip(&v).all(|(q, x)| q.extra || matches!(x, V::Null)) { continue }
        let f = vals.iter().map(|x| ev.masc(&x.q, &c)).collect(); out.push(Linha { k, v, f });
    }
    let or: Vec<HashMap<u32, V>> = dims.iter().map(|d| ev.ordem(d)).collect();
    let od = |i: usize, a: u32, b: u32| if a == b { std::cmp::Ordering::Equal } else { match (or[i].get(&a), or[i].get(&b)) { (Some(x), Some(y)) => ord(x, y).then_with(|| ord(ev.dv(&dims[i], a), ev.dv(&dims[i], b))), _ => ord(ev.dv(&dims[i], a), ev.dv(&dims[i], b)) } };
    let (campo, desc) = (ordem["campo"].as_u64().map(|x| x as usize), ordem["desc"].as_bool().unwrap_or(false));
    let mais: Vec<(Option<usize>, bool)> = lista(ordem, "mais").iter().map(|m| (m["campo"].as_u64().map(|x| x as usize), m["desc"] == true)).collect();
    let nat = |a: &Linha, b: &Linha| (0..dims.len()).map(|i| od(i, a.k[i], b.k[i])).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal);
    out.sort_by(|a, b| { let um = |campo: Option<usize>, desc: bool| { let o = match campo { Some(i) if i < dims.len() => od(i, a.k[i], b.k[i]), Some(i) if i - dims.len() < vals.len() => ord(&a.v[i - dims.len()], &b.v[i - dims.len()]), _ => return std::cmp::Ordering::Equal }; if desc { o.reverse() } else { o } }; let mut o = if campo.is_none() && desc { nat(a, b).reverse() } else { um(campo, desc) }; for m in &mais { if o.is_ne() { break } o = um(m.0, m.1) } o.then_with(|| nat(a, b)) });
    out.truncate(max);
    Ok(out)
}

#[derive(Default, Debug, Clone)]
pub struct Serie { pub nome: String, pub val: Vec<Option<f64>>, pub fmt: String, pub linha: bool, /** Série em linha com a área pintada, no combinado. */ pub area: bool, pub cor: usize, pub chave: Option<Value>, pub dest: Option<Vec<Option<f64>>>, pub masc: Vec<Option<String>>, /// Cor de cada ponto, quando vem de uma regra.
    pub cores: Vec<Option<String>>, /// Limite de baixo e de cima da barra de erro.
    pub erro: Option<Vec<Option<(f64, f64)>>> }
impl Serie {
    /// Máscara do ponto: a calculada ou a da série.
    pub fn fm(&self, i: usize) -> &str { self.masc.get(i).and_then(|x| x.as_deref()).unwrap_or(&self.fmt) }
    pub fn textos(&self) -> Vec<Option<String>> { self.val.iter().enumerate().map(|(i, v)| v.map(|n| padrao(&V::Num(n), self.fm(i)))).collect() }
}
/// Dados prontos para desenhar.
#[derive(Default, Debug, Clone)]
pub struct Dados { pub cats: Vec<String>, pub chaves: Vec<Vec<Value>>, pub campos: Vec<Value>, pub legenda: Option<Value>, pub series: Vec<Serie>, pub datas: Option<Vec<f64>>, pub eixo: String, pub cortado: bool, /// Rótulo de cada nível do eixo, por categoria.
    pub niveis: Vec<Vec<String>>, /// Campos extras da dica: nome e textos por série e categoria.
    pub dicas: Vec<(String, Vec<Vec<String>>)>, /// Total de categorias antes do controle de zoom.
    pub total: usize, /// Grupo de cada linha (detalhes da pizza e do mapa de árvore, legenda da dispersão).
    pub grupos: Vec<usize>, pub nomes_grupo: Vec<String>, /// Valor do meio da rosca: nome, número e máscara.
    pub centro: Option<(String, f64, String)>, /// Previsto, mínimo e máximo por posição.
    pub previsao: Vec<Option<(f64, f64, f64)>>, /// Esperado, mínimo, máximo e se está fora.
    pub anomalias: Vec<Option<(f64, f64, f64, bool)>>, /// Escala fixa da reprodução: x, y e maior tamanho.
    pub escala: Option<[f64; 5]>, pub quadro: Option<String>, pub quadros: Vec<Value> }
impl Dados {
    /// Fica só com as categorias da janela do controle de zoom (0 a 1).
    pub fn janela(&mut self, p: f64, q: f64) {
        let n = self.cats.len(); self.total = n; if n == 0 { return } let i = ((p.clamp(0.0, 1.0) * n as f64 + 1e-6).floor() as usize).min(n - 1); let j = ((q.clamp(0.0, 1.0) * n as f64 - 1e-6).ceil() as usize).clamp(i + 1, n);
        fn c<T>(v: &mut Vec<T>, i: usize, j: usize) { if v.len() >= j { v.truncate(j); v.drain(..i); } }
        c(&mut self.cats, i, j); c(&mut self.chaves, i, j); c(&mut self.niveis, i, j); c(&mut self.grupos, i, j); c(&mut self.previsao, i, j); c(&mut self.anomalias, i, j); if let Some(d) = &mut self.datas { c(d, i, j) } for s in &mut self.series { c(&mut s.val, i, j); c(&mut s.masc, i, j); c(&mut s.cores, i, j); if let Some(z) = &mut s.erro { c(z, i, j) } if let Some(d) = &mut s.dest { c(d, i, j) } } for d in &mut self.dicas { for l in &mut d.1 { c(l, i, j) } }
    }
    pub fn json(&self) -> Value { json!({"categorias": self.cats, "chaves": self.chaves, "campos": self.campos, "legenda": self.legenda, "eixo": self.eixo, "cortado": self.cortado, "total": if self.total == 0 { self.cats.len() } else { self.total }, "dicas": self.dicas.iter().map(|d| json!({"nome": d.0, "textos": d.1})).collect::<Vec<_>>(),
        "series": self.series.iter().map(|s| json!({"nome": s.nome, "chave": s.chave, "valores": s.val, "textos": s.textos(), "destaque": s.dest, "destaque_textos": s.dest.as_ref().map(|l| l.iter().enumerate().map(|(i, v)| v.map(|n| padrao(&V::Num(n), s.fm(i)))).collect::<Vec<_>>()), "linha": s.linha, "cores": s.cores, "erro": s.erro})).collect::<Vec<_>>(),
        "grupos": self.grupos, "nomes_grupo": self.nomes_grupo, "previsao": self.previsao, "anomalias": self.anomalias, "quadro": self.quadro, "quadros": self.quadros, "centro": self.centro.as_ref().map(|c| json!({"nome": c.0, "valor": c.1}))}) }
}
/// Opções de uma consulta de visual, vindas da tela ou do MCP.
pub struct Pedido<'a> { pub visual: &'a Value, pub fora: Vec<&'a [Value]>, pub destacar: &'a [Value], pub nivel: usize, pub expandir: bool, pub caminho: &'a [Value] }

pub fn eixos(p: &Pedido, m: &Modelo) -> Result<Vec<Dim>> {
    let e = lista(&p.visual["campos"], "eixo"); if e.is_empty() { return Ok(vec![]) }
    let n = p.nivel.min(e.len() - 1);
    if p.expandir { e[..=n].iter().map(|f| dim(m, f)).collect() } else { Ok(vec![dim(m, &e[n])?]) }
}
pub const MAX_SERIES: usize = 60;
pub fn grafico(ev: &Ev, p: &Pedido) -> Result<Dados> {
    let (m, v) = (ev.m, p.visual); let c = &v["campos"]; let tipo = txt(v, "tipo");
    *ev.externo.borrow_mut() = Rc::new(contexto(ev, &Cx::default(), &p.fora)?.0);
    let mut fs = p.fora.clone(); fs.push(lista(v, "filtros")); fs.push(p.caminho);
    let (cx, pos) = contexto(ev, &Cx::default(), &fs)?;
    let mut dims = eixos(p, m)?; let base = dims.len();
    // detalhes e legenda que dividem cada linha, em vez de virar série
    let divide = match tipo { "pizza" | "rosca" | "treemap" => "detalhes", "dispersao" => "legenda", _ => "" }; if !divide.is_empty() { for f in lista(c, divide).iter().take(1) { dims.push(dim(m, f)?) } } let dividido = dims.len() > base;
    let vals = lista(c, "valores").iter().map(|f| valor(m, f)).collect::<Result<Vec<_>>>()?;
    let l2 = lista(c, "linhas2").iter().map(|f| valor(m, f)).collect::<Result<Vec<_>>>()?;
    let leg = if tipo == "dispersao" { None } else { lista(c, if tipo == "cascata" { "detalhes" } else { "legenda" }).first().map(|f| dim(m, f)).transpose()? };
    let todos: Vec<Valor> = vals.iter().chain(&l2).cloned().collect();
    if todos.is_empty() { bail!("adicione um campo em Valores") } let cv = calculos(v); let some = |f: &Valor| f.json["oculto"] == true;
    let serie_t = tipo == "linha" || tipo.starts_with("area"); let ff = &v["formato"]; let max = ff[if tipo == "dispersao" { "max_pontos" } else { "max_categorias" }].as_u64().unwrap_or(if serie_t || tipo == "dispersao" { 3500 } else { 200 }).clamp(1, 30_000) as usize;
    // ordem padrão: eixo de data em ordem; categorias pelo maior valor, como no original
    let tempo = dims.first().is_some_and(|d| { let k = &m.tabs[d.c.0].cols[d.c.1]; k.e_data() || k.auto_de.is_some() || k.ordem.is_some() || k.numerica() });
    let po = json!({"campo": if tempo || dims.is_empty() || tipo == "linha" || tipo.starts_with("area") || tipo == "cascata" { None } else { Some(dims.len()) }, "desc": !tempo});
    let ordem = if v["ordem"].is_object() { v["ordem"].clone() } else { po };
    let mut linhas = agrupar(ev, &cx, &dims, &todos, &pos, &ordem, 1_000_000)?;
    let cortado = linhas.len() > max; if cortado { reduz(&mut linhas, max, txt(ff, "reducao"), ff["alta_densidade"] != false && (serie_t || tipo == "dispersao"), if tipo == "dispersao" { 2 } else { 1 }) }
    let mut d = Dados { cortado, eixo: dims.iter().map(|d| d.nome.clone()).collect::<Vec<_>>().join(" / "), campos: dims.iter().map(|d| d.json.clone()).collect(), ..Default::default() };
    for l in &linhas { d.cats.push(dims.iter().zip(&l.k).map(|(x, k)| rotulo(ev.dv(x, *k), &x.fmt)).collect::<Vec<_>>().join(" ")); if dims.len() > 1 { d.niveis.push(dims.iter().zip(&l.k).map(|(x, k)| rotulo(ev.dv(x, *k), &x.fmt)).collect()) } d.chaves.push(dims.iter().zip(&l.k).map(|(x, k)| ev.dv(x, *k).js()).collect()) }
    if dividido { let g = |l: &Linha| -> (Vec<u32>, String) { let r = if divide == "legenda" { base..dims.len() } else { 0..base }; (l.k[r.clone()].to_vec(), r.map(|i| rotulo(ev.dv(&dims[i], l.k[i]), &dims[i].fmt)).collect::<Vec<_>>().join(" ")) }; let mut ks: Vec<(Vec<u32>, String)> = vec![]; if base > 0 || divide == "legenda" { for l in &linhas { let x = g(l); if !ks.iter().any(|k| k.0 == x.0) { ks.push(x) } } if divide == "legenda" { ks.sort_by(|a, b| ord(ev.dv(&dims[base], a.0[0]), ev.dv(&dims[base], b.0[0]))) } d.grupos = linhas.iter().map(|l| { let k = g(l).0; ks.iter().position(|x| x.0 == k).unwrap_or(0) }).collect(); d.nomes_grupo = ks.into_iter().map(|x| x.1).collect(); if d.niveis.is_empty() { d.niveis = linhas.iter().map(|l| dims.iter().zip(&l.k).map(|(x, k)| rotulo(ev.dv(x, *k), &x.fmt)).collect()).collect() } } if divide == "legenda" { d.legenda = None } }
    if dims.len() == 1 && m.tabs[dims[0].c.0].cols[dims[0].c.1].e_data() { d.datas = Some(linhas.iter().map(|l| ev.dv(&dims[0], l.k[0]).num().unwrap_or(0.0)).collect()) }
    let num = |v: &V| v.num();
    let ch = if p.destacar.is_empty() { None } else { let f = [&p.fora[..], &[lista(v, "filtros"), p.caminho, p.destacar]].concat(); Some(contexto(ev, &Cx::default(), &f)?.0) };
    let cs: Vec<C> = dims.iter().map(|d| d.c).collect();
    let dest = |q: &Valor, extra: Option<(C, u32)>| -> Result<Option<Vec<Option<f64>>>> { let Some(h) = &ch else { return Ok(None) }; let mut o = vec![]; for l in &linhas { let mut c = h.clone(); let mut ks: Vec<(C, u32)> = cs.iter().copied().zip(l.k.iter().copied()).collect(); ks.extend(extra); for (c1, k) in ks { ev.intersecta(&mut c, c1, super::dax::F::Um(k)) } o.push(num(&ev.calc(&q.q, &Rc::new(c))?)) } Ok(Some(o)) };
    let mm = if cv.iter().any(|c| !c.oculto) { Some(Malha::nova(ev, &cx, v, &dims, leg.as_slice(), &todos, &pos)?) } else { None };
    match leg {
        Some(g) if !vals.is_empty() => {
            d.legenda = Some(g.json.clone());
            // mede cada item da legenda para saber quem fica e quem vira "Outros"
            let tot = agrupar(ev, &cx, std::slice::from_ref(&g), &vals[..1], &[], &json!({}), 5000)?;
            let mut rank: Vec<(f64, u32)> = tot.iter().map(|l| (l.v[0].num().unwrap_or(0.0), l.k[0])).collect(); rank.sort_by(|a, b| b.0.total_cmp(&a.0));
            let nmax = ff["max_series"].as_u64().map(|x| x.clamp(2, 60) as usize).unwrap_or(MAX_SERIES.min(20_000 / linhas.len().max(1)).max(8));
            let fica: Vec<u32> = if rank.len() > nmax { rank[..nmax - 1].iter().map(|x| x.1).collect() } else { rank.iter().map(|x| x.1).collect() };
            // a cor segue o item, não a posição: usa o domínio inteiro quando cabe
            let mut dom: Vec<u32> = ev.valores(g.c, &Cx::default()); let or = ev.ordem(&g); dom.sort_by(|a, b| match (or.get(a), or.get(b)) { (Some(x), Some(y)) => ord(x, y), _ => ord(ev.dv(&g, *a), ev.dv(&g, *b)) });
            let mut itens: Vec<u32> = tot.iter().map(|l| l.k[0]).filter(|k| fica.contains(k)).collect(); itens.sort_by_key(|k| dom.iter().position(|x| x == k));
            let mut cs2 = cs.clone(); cs2.push(g.c);
            for (i, k) in itens.iter().enumerate() {
                let mut s = Serie { nome: rotulo(ev.dv(&g, *k), &g.fmt), fmt: vals[0].fmt.clone(), cor: if dom.len() <= nmax { dom.iter().position(|x| x == k).unwrap_or(i) } else { i }, chave: Some(ev.dv(&g, *k).js()), ..Default::default() };
                for l in &linhas { let mut k2 = l.k.clone(); k2.push(*k); let c = Rc::new(ev.com(&cx, &cs2, &k2)); s.val.push(num(&ev.calc(&vals[0].q, &c)?)); s.masc.push(ev.masc(&vals[0].q, &c)) }
                s.dest = dest(&vals[0], Some((g.c, *k)))?;
                let mut outras = vec![]; if let Some(mm) = &mm { for (j, c) in cv.iter().enumerate().filter(|c| !c.1.oculto) { outras.push(Serie { nome: if some(&vals[0]) && cv.iter().filter(|c| !c.oculto).count() == 1 { s.nome.clone() } else { format!("{} – {}", s.nome, c.nome) }, fmt: c.fmt.clone(), cor: s.cor, val: linhas.iter().map(|l| mm.em(ev, &l.k, &[*k], j).map(|x| num(&x))).collect::<Result<_>>()?, chave: s.chave.clone(), ..Default::default() }) } }
                if !some(&vals[0]) { d.series.push(s) } d.series.extend(outras);
            }
            if rank.len() > nmax && !some(&vals[0]) {
                let mut mk = vec![false; m.tabs[g.c.0].cols[g.c.1].dict.len()]; for x in &rank[nmax - 1..] { mk[x.1 as usize] = true }
                let mut c = cx.clone(); let f = ev.novo_cj(mk); ev.intersecta(&mut c, g.c, f);
                let mut s = Serie { nome: "Outros".into(), fmt: vals[0].fmt.clone(), cor: 99, ..Default::default() };
                for l in &linhas { s.val.push(num(&ev.calc(&vals[0].q, &Rc::new(ev.com(&c, &cs, &l.k)))?)) }
                d.series.push(s);
            }
        }
        _ => { for (i, q) in vals.iter().enumerate() { if some(q) { continue } d.series.push(Serie { nome: q.nome.clone(), fmt: q.fmt.clone(), cor: i, val: linhas.iter().map(|l| num(&l.v[i])).collect(), masc: linhas.iter().map(|l| l.f[i].clone()).collect(), dest: dest(q, None)?, ..Default::default() }) }
            if let Some(mm) = &mm { for (j, c) in cv.iter().enumerate().filter(|c| !c.1.oculto) { d.series.push(Serie { nome: c.nome.clone(), fmt: c.fmt.clone(), cor: d.series.len(), linha: tipo == "combo", val: linhas.iter().map(|l| mm.em(ev, &l.k, &[], j).map(|x| num(&x))).collect::<Result<_>>()?, ..Default::default() }) } }
        }
    }
    for (i, q) in l2.iter().enumerate() { let j = vals.len() + i; d.series.push(Serie { nome: q.nome.clone(), fmt: q.fmt.clone(), cor: d.series.len(), linha: true, val: linhas.iter().map(|l| num(&l.v[j])).collect(), masc: linhas.iter().map(|l| l.f[j].clone()).collect(), dest: dest(q, None)?, ..Default::default() }) }
    if let Some(f) = lista(c, "centro").first() { let q = valor(m, f)?; let x = ev.calc(&q.q, &Rc::new(cx.clone()))?; d.centro = Some((q.nome, x.num().unwrap_or(0.0), q.fmt)) }
    // cor por regra e barras de erro: um cálculo por ponto, no contexto dele
    let gl = lista(c, "legenda").first().or(lista(c, "detalhes").first()).filter(|_| d.legenda.is_some()).map(|f| dim(m, f)).transpose()?;
    let ponto = |s: &Serie, l: &Linha, q: &Q| -> Result<V> { let (mut c2, mut k2) = (cs.clone(), l.k.clone()); if let (Some(g), Some(ch)) = (&gl, &s.chave) { if let Some(k) = ev.codigo(g.c, ch) { c2.push(g.c); k2.push(k) } } ev.calc(q, &Rc::new(ev.com(&cx, &c2, &k2))) };
    if ff["cor_regra"]["campo"].is_object() { let q = valor(m, &ff["cor_regra"]["campo"])?; let mut vs = vec![]; for s in &d.series { let mut l1 = vec![]; for (i, l) in linhas.iter().enumerate() { l1.push(if s.val.get(i).copied().flatten().is_none() { V::Null } else { ponto(s, l, &q.q)? }) } vs.push(l1) } let todos: Vec<V> = vs.iter().flatten().cloned().collect(); let r = super::condicao::cores(&ff["cor_regra"], &todos, ev.tema.as_ref()); let n = linhas.len(); for (j, s) in d.series.iter_mut().enumerate() { s.cores = r[j * n..(j + 1) * n].to_vec() } }
    if let Some(es) = ff["erros"].as_object() { for j in 0..d.series.len() {
        let Some(o) = es.get(&d.series[j].nome).filter(|x| x.is_object()).or(es.get("*").filter(|_| !d.series[j].nome.is_empty())) else { continue }; if o["ligada"] == false { continue } let s = &d.series[j]; let mut z = vec![];
        if txt(o, "tipo") == "campo" { let q = |k: &str| lista_um(&o[k]).map(|f| valor(m, f)).transpose(); let (su, inf) = (q("superior")?, q("inferior")?); let rel = o["relativo"] == true; for (i, l) in linhas.iter().enumerate() { let Some(v) = s.val[i] else { z.push(None); continue }; let g = |q: &Option<Valor>, sg: f64| -> Result<f64> { Ok(match q { Some(q) => ponto(s, l, &q.q)?.num().map_or(v, |x| if rel { v + sg * x } else { x }), None => v }) }; z.push(Some((g(if inf.is_none() && o["simetrica"] == true { &su } else { &inf }, -1.0)?, g(&su, 1.0)?))) } }
        else if txt(o, "tipo") == "desvio" { let v: Vec<f64> = s.val.iter().flatten().copied().collect(); let n = v.len().max(1) as f64; let me = v.iter().sum::<f64>() / n; let dp = (v.iter().map(|x| (x - me).powi(2)).sum::<f64>() / n).sqrt() * o["desvios"].as_f64().unwrap_or(1.0).abs(); z = s.val.iter().map(|v| v.map(|v| (v - dp, v + dp))).collect() }
        else { let (p, q) = (o["pct_inferior"].as_f64().unwrap_or(o["pct_superior"].as_f64().unwrap_or(10.0)) / 100.0, o["pct_superior"].as_f64().unwrap_or(10.0) / 100.0); z = s.val.iter().map(|v| v.map(|v| (v - v.abs() * p, v + v.abs() * q))).collect() }
        d.series[j].erro = Some(z);
    } }
    if (serie_t || tipo.starts_with("combo")) && (tempo || dims.is_empty()) { super::analise::aplicar(&mut d, ff) }
    for f in lista(c, "dicas") {
        let q = valor(m, f)?; let mut ts = vec![]; let leg = lista(c, "legenda").first().map(|f| dim(m, f)).transpose()?;
        for s in &d.series { let mut l1 = vec![]; for l in &linhas { let (mut c2, mut k2) = (cs.clone(), l.k.clone()); if let (Some(g), Some(ch)) = (&leg, &s.chave) { if let Some(k) = ev.codigo(g.c, ch) { c2.push(g.c); k2.push(k) } } let cc = Rc::new(ev.com(&cx, &c2, &k2)); l1.push(texto_din(&q, &ev.calc(&q.q, &cc)?, &ev.masc(&q.q, &cc))) } ts.push(l1) }
        d.dicas.push((q.nome, ts));
    }
    Ok(d)
}
fn lista_um(v: &Value) -> Option<&Value> { if v.is_object() { Some(v) } else { v.as_array().and_then(|x| x.first()).filter(|x| x.is_object()) } }
/// Escolhe quais linhas ficam quando passam do limite. Com alta densidade, guarda o menor e o maior de cada trecho.
fn reduz(l: &mut Vec<Linha>, max: usize, modo: &str, densa: bool, vs: usize) {
    let n = l.len(); if n <= max { return } let mut fica: Vec<usize> = match modo { "primeiros" => (0..max).collect(), "ultimos" => (n - max..n).collect(), "" | "janela" if !densa => (0..max).collect(), m if m == "amostra" || !densa || max < 4 => (0..max).map(|i| i * n / max).collect(), _ => {
        let pt = max / (2 * vs); let mut o = std::collections::BTreeSet::new(); o.insert(0); o.insert(n - 1);
        for k in 0..pt { let (a, b) = (k * n / pt, ((k + 1) * n / pt).max(k * n / pt + 1)); for j in 0..vs { let f = |i: &usize| l[*i].v.get(j).and_then(V::num); if let Some(x) = (a..b).filter(|i| f(i).is_some()).min_by(|x, y| f(x).unwrap().total_cmp(&f(y).unwrap())) { o.insert(x); } if let Some(x) = (a..b).filter(|i| f(i).is_some()).max_by(|x, y| f(x).unwrap().total_cmp(&f(y).unwrap())) { o.insert(x); } } }
        for j in 0..vs { let f = |i: &usize| l[*i].v.get(j).and_then(V::num).unwrap_or(0.0); if let Some(x) = (0..n).max_by(|a, b| f(a).total_cmp(&f(b))) { o.insert(x); } if let Some(x) = (0..n).min_by(|a, b| f(a).total_cmp(&f(b))) { o.insert(x); } } o.into_iter().collect() } };
    fica.sort_unstable(); let mut i = 0; let mut k = 0; l.retain(|_| { let r = k < fica.len() && fica[k] == i; if r { k += 1 } i += 1; r });
}
#[cfg(test)]
#[test]
fn reduz_guarda_extremos() {
    let faz = || (0..1000).map(|i| Linha { k: vec![i], v: vec![V::Num(match i { 137 => 900.0, 733 => -900.0, _ => (i as f64 / 50.0).sin() })], f: vec![None] }).collect::<Vec<_>>(); let ks = |l: &[Linha]| l.iter().map(|x| x.k[0]).collect::<Vec<_>>();
    let mut l = faz(); reduz(&mut l, 100, "", true, 1); let k = ks(&l); assert!(k.contains(&137) && k.contains(&733) && k.contains(&0) && k.contains(&999) && k.len() <= 106, "{}", k.len()); assert!(k.windows(2).all(|w| w[0] < w[1] && w[1] - w[0] < 60));
    for (m, a, b) in [("primeiros", 0, 99), ("ultimos", 900, 999), ("amostra", 0, 990)] { let mut l = faz(); reduz(&mut l, 100, m, true, 1); let k = ks(&l); assert_eq!((k.len(), k[0], k[99]), (100, a, b), "{m}") } let mut l = faz(); reduz(&mut l, 5000, "", true, 1); assert_eq!(l.len(), 1000);
}
/// Cartões, indicador e KPI: valores soltos no contexto do visual.
pub fn cartao(ev: &Ev, p: &Pedido) -> Result<Vec<(String, V, String)>> {
    let v = p.visual;
    *ev.externo.borrow_mut() = Rc::new(contexto(ev, &Cx::default(), &p.fora)?.0);
    let mut fs = p.fora.clone(); fs.push(lista(v, "filtros")); fs.push(p.destacar);
    let cx = Rc::new(contexto(ev, &Cx::default(), &fs)?.0);
    let mut o = vec![];
    for k in ["valores", "meta", "minimo", "maximo"] { for f in lista(&v["campos"], k) { let q = valor(ev.m, f)?; let x = ev.calc(&q.q, &cx)?; let t = texto_din(&q, &x, &ev.masc(&q.q, &cx)); o.push((if k == "valores" { q.nome } else { format!("{k}:{}", q.nome) }, x, t)) } }
    if o.is_empty() { bail!("adicione um campo em Valores") }
    let cv = calculos(v); if !cv.is_empty() { let fs = lista(&v["campos"], "valores"); let vals = fs.iter().map(|f| valor(ev.m, f)).collect::<Result<Vec<_>>>()?; let mm = Malha::nova(ev, &cx, v, &[], &[], &vals, &[])?; let mut i = 0; o.retain(|_| { i += 1; fs.get(i - 1).is_none_or(|f| f["oculto"] != true) }); for (j, c) in cv.iter().enumerate().filter(|c| !c.1.oculto) { let x = mm.em(ev, &[], &[], j)?; let t = padrao(&x, &c.fmt); o.push((c.nome.clone(), x, t)) } }
    Ok(o)
}
/// Itens de uma segmentação, com os filtros dos outros visuais valendo.
pub fn itens(ev: &Ev, f: &Value, fora: &[&[Value]], busca: &str, max: usize) -> Result<Value> {
    let d = dim(ev.m, f)?; let (cx, _) = contexto(ev, &Cx::default(), fora)?;
    let l = agrupar(ev, &cx, std::slice::from_ref(&d), &[], &[], &json!({}), usize::MAX)?;
    let b = busca.to_lowercase(); let k = &ev.m.tabs[d.c.0].cols[d.c.1];
    let v: Vec<(Value, String)> = l.iter().map(|l| { let x = ev.dv(&d, l.k[0]); (x.js(), rotulo(x, &d.fmt)) }).filter(|x| b.is_empty() || x.1.to_lowercase().contains(&b)).collect();
    let nums: Vec<&V> = l.iter().map(|l| ev.dv(&d, l.k[0])).filter(|v| v.num().is_some()).collect();
    Ok(json!({"campo": d.json, "nome": d.nome, "tipo": k.tipo, "total": v.len(), "itens": v.iter().take(max).map(|(a, b)| match (k.categoria == "imagem").then(|| super::imagens::de_texto(b)).flatten() { Some(i) => json!([a, b, i]), None => json!([a, b]) }).collect::<Vec<_>>(), "minimo": nums.first().map(|v| v.js()), "maximo": nums.last().map(|v| v.js())}))
}
