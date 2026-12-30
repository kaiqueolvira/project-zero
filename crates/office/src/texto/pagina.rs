//! Paginação própria: transforma o modelo em páginas SVG (daí saem PDF, imagem e os números do sumário).
use super::{desenho::{self, Lugar}, folha, refs, tabela, letras, docx::{bibliografia, campo_texto, grade, larguras, num_pagina}, estilos::*};
use crate::{cena::acesso, comum::*};
use anyhow::Result;
use serde_json::{json, Value};

/// Pedaço vertical que não quebra: uma linha de texto ou uma linha de tabela.
#[derive(Default, Clone)]
struct Linha { h: f32, antes: f32, svg: String, gruda: bool, quebra: bool, coluna: bool, inicio: bool, notas: Vec<(usize, String)>, links: Vec<(f32, f32, f32, f32, String)>, titulo: Option<(usize, String)>, alvos: Vec<String>, sem_num: bool, cab: Option<std::rc::Rc<Linha>>, div: Option<Box<Faixa>>, soltos: Vec<Solto> }
/// Objeto fora do fluxo (atrás ou na frente do texto): só ganha lugar quando a página é montada.
#[derive(Clone, Default)] struct Solto { l: Option<Lugar>, w: f32, h: f32, svg: String, col: f32 }
/// Objeto com o texto correndo em volta. `w`: quanto toma a partir da borda da coluna; `y0..h`: altura ocupada; `cont`: contorno por faixa.
#[derive(Clone, Default)] struct Flut { esq: bool, w: f32, h: f32, svg: String, y0: f32, dx: Option<f32>, dy: f32, cheio: bool, cont: Vec<f32> }
impl Flut { fn pega(&self, y: f32, lh: f32) -> f32 { if self.cheio || y + lh * 0.7 <= self.y0 || y >= self.h { return 0. } if self.cont.is_empty() { return self.w } let nc = self.cont.len() as f32; let hb = (self.h - self.y0).max(1.); let k = |v: f32| ((v - self.y0) / hb * nc).floor().clamp(0., nc - 1.) as usize; self.cont[k(y)..=k(y + lh)].iter().copied().fold(0., f32::max) } }
pub struct Doc { pub paginas: Vec<Pagina>, pub titulos: Vec<(usize, String, usize)>, pub indicadores: Vec<(String, usize)> }
struct Motor<'a> { doc: &'a Value, est: &'a Value, marcacao: bool, nota: usize, nota_sec: usize, fins: Vec<String>, fins_sec: usize, cont: Contador, pag: usize, total: usize, sumario: Vec<(usize, String, usize)>, seqs: std::collections::HashMap<String, usize>, inds: Vec<(String, usize)>, viz: [bool; 4], tabc: Value, grade: f32, hif: Option<bool>, pend: Vec<Flut>, novos: Vec<(Lugar, f32, f32, String, Vec<(f64, f64)>)>, tema: Value, folha: [f32; 4], fixo: Option<f32>, /** Ordem do bloco, chave dele na estrutura do PDF acessível. */ ordem: usize } // tabc: letra que vem do estilo da tabela; pend: tabelas com texto ao redor ainda abertas; viz: mesmo estilo antes/depois, mesmas bordas antes/depois
#[derive(Clone)]
struct Ped { tx: String, p: std::rc::Rc<Value>, w: f32, sobe: f32, desce: f32, tipo: u8, svg: String } // tipo: 0 texto, 1 espaço (svg com hífen opcional), 2 tab, 3 quebra, 4 quebra de página, 5 desenho, 7 quebra de coluna
fn f(v: &Value, k: &str, d: f32) -> f32 { n(v, k).map(|x| x as f32).unwrap_or(d) }
fn fmt(x: f32) -> String { format!("{:.2}", x) }

pub fn paginar(doc: &Value, marcacao: bool) -> Result<Doc> {
    let mut tit = titulos(doc); let mut total = 1; let mut inds = vec![]; zera_nums(); let mut r = passo(doc, marcacao, tit.clone(), total, &inds);
    // Repete até os números do sumário e o total de páginas assentarem.
    for _ in 0..4 { if r.titulos == tit && r.paginas.len() == total && r.indicadores == inds && ((tit.is_empty() && inds.is_empty()) || nums_iguais()) { break } tit = r.titulos.clone(); total = r.paginas.len(); inds = r.indicadores.clone(); r = passo(doc, marcacao, tit.clone(), total, &inds); }
    Ok(r)
}
pub fn texto_par(p: &Value) -> String { lista(&p["content"]).iter().filter(|k| !lista(&k["marks"]).iter().any(|m| t(m, "type") == "del")).map(|k| match t(k, "type") { "text" => t(k, "text").to_owned(), "quebra" => " ".into(), "campo" => if t(&k["attrs"], "tipo") == "mescla" { format!("«{}»", t(&k["attrs"], "rotulo")) } else { match t(&k["attrs"], "tipo") { "form" => super::controles::form_texto(&k["attrs"]["x"]), "seq" => refs::seq(&k["attrs"]), x if refs::OCULTOS.iter().any(|o| o.0 == x) => String::new(), _ => k["attrs"]["n"].as_u64().map(|n| n.to_string()).unwrap_or_default() } }, _ => String::new() }).collect() }
fn titulos(doc: &Value) -> Vec<(usize, String, usize)> {
    fn anda(v: &Value, est: &Value, o: &mut Vec<(usize, String, usize)>) { for x in lista(&v["content"]) { if t(x, "type") == "paragraph" { let nv = if t(&x["attrs"], "estilo") == "Legenda" { 99 } else { nivel_titulo(est, &x["attrs"]) }; let s = texto_par(x); if nv > 0 && !s.trim().is_empty() { o.push((nv, s, 0)) } for k in lista(&x["content"]) { if t(k, "type") == "campo" { if let Some((nv, s)) = refs::marca(&k["attrs"]) { o.push((nv, s, 0)) } } } } else { anda(x, est, o) } } }
    let mut o = vec![]; anda(doc, &doc["attrs"]["estilos"], &mut o); o
}
thread_local! { static NUMS: std::cell::RefCell<Vec<(i64, String)>> = const { std::cell::RefCell::new(vec![]) };
    /// Os números da passada anterior: o sumário vem antes das páginas que cita, e nesta passada elas ainda não existem.
    static ANTES: std::cell::RefCell<Vec<(i64, String)>> = const { std::cell::RefCell::new(vec![]) }; }
/// Número e formato da página `p` na última paginação desta thread; None sem paginação (vale o início do documento).
pub fn num_da(p: usize) -> Option<String> { let q = NUMS.with(|v| v.borrow().get(p.wrapping_sub(1)).cloned()).or_else(|| ANTES.with(|v| v.borrow().get(p.wrapping_sub(1)).cloned())); q.map(|(n, f)| { let (f, pre) = f.split_once('\u{1}').unwrap_or((&f, "")); format!("{pre}{}", numero(f, n.max(0) as usize)) }) }
/// Número do capítulo em que a página está: vale o primeiro título do nível `nv` que aparece nela, ou o último antes dela.
pub fn capitulo(sum: &[(usize, String, usize)], nv: usize, p: usize) -> String {
    let nv = nv.clamp(1, 9); let mut c = [0usize; 9]; let mut achou = false;
    for (k, _, pg) in sum.iter().filter(|q| (1..=9).contains(&q.0)) { if *pg > p || (achou && *pg == p) { break } c[k - 1] += 1; c[*k..].fill(0); achou = *k == nv && *pg == p }
    c[..nv].iter().map(usize::to_string).collect::<Vec<_>>().join(".")
}
/// Tamanho da letra capitular (do alto da primeira linha à base da linha `l`) e altura de cada linha do texto, em pontos.
pub fn medida_capit(letra: &Value, corpo: &Value, linha: f64, exata: Option<f64>, l: f64) -> (f64, f64) {
    let fo = |c: &Value| fonte(c["fonte"].as_str().unwrap_or("Calibri"), b(c, "neg"), b(c, "ita")); let z = n(corpo, "tam").unwrap_or(11.); let f = fo(corpo); let lh = exata.filter(|v| *v > 1.).unwrap_or((f.sobe + f.desce) as f64 * z * linha.max(0.5));
    (((l - 1.) * lh + f.maiusc as f64 * z) / fo(letra).maiusc.max(0.2) as f64, lh)
}
pub fn zera_nums() { NUMS.with(|v| v.borrow_mut().clear()); ANTES.with(|v| v.borrow_mut().clear()) }
fn vira_nums() { ANTES.with(|a| NUMS.with(|v| *a.borrow_mut() = std::mem::take(&mut *v.borrow_mut()))) }
fn nums_iguais() -> bool { ANTES.with(|a| NUMS.with(|v| *a.borrow() == *v.borrow())) }
/// Seção do documento: quem a fecha é o último parágrafo dela (atributo `secao`); a última usa os atributos do documento.
pub struct Secao { pub g: Value, pub cab: Value, pub rod: Value, pub primeira: bool, pub ini: usize, pub fim: usize }
pub fn secoes(doc: &Value) -> Vec<Secao> {
    let a = &doc["attrs"]; let c = lista(&doc["content"]); let mut v = vec![]; let mut ini = 0;
    for (i, x) in c.iter().enumerate() { let g = &x["attrs"]["secao"]; if g.is_object() { v.push(Secao { g: g.clone(), cab: g["cab"].clone(), rod: g["rod"].clone(), primeira: b(g, "primeira"), ini, fim: i + 1 }); ini = i + 1 } }
    let mut g = a["pagina"].clone(); if !g.is_object() { g = json!({}) } if b(a, "numLinhas") { if !g["numL"].is_object() { g["numL"] = json!({"cada":1}) } } else { g["numL"] = Value::Null }
    v.push(Secao { g, cab: a["cab"].clone(), rod: a["rod"].clone(), primeira: b(a, "primeira"), ini, fim: c.len() }); v
}
#[derive(Clone, Copy, PartialEq)] pub struct Geo { pub l: f32, pub a: f32, pub ms: f32, pub mi: f32, pub me: f32, pub md: f32, pub dc: f32, pub dr: f32 }
/// Medidas da página: medianiz, margens espelho, meia folha (livro e duas por folha).
pub fn geo(g: &Value, conf: &Value, p: usize) -> Geo {
    let (mut l, mut a) = (f(g, "l", 595.3), f(g, "a", 841.9)); if conf["folha"].is_string() { if l > a { l /= 2. } else { a /= 2. } } let med = f(g, "med", 0.); let (mut me, mut md, mut ms) = (f(g, "me", 85.05), f(g, "md", 85.05), f(g, "ms", 70.85));
    if b(conf, "medTopo") { ms += med } else { me += med } if (b(conf, "espelho") || conf["folha"] == "livro") && p % 2 == 0 { std::mem::swap(&mut me, &mut md) }
    Geo { l, a, ms, mi: f(g, "mi", 70.85), me, md, dc: f(g, "dc", 35.4), dr: f(g, "dr", 35.4) }
}
/// Colunas da seção: (x, largura) dentro da área útil.
pub fn colunas(g: &Value, util: f32) -> Vec<(f32, f32)> {
    let c = &g["cols"]; let k = n(c, "n").unwrap_or(1.) as usize; if k < 2 { return vec![(0., util)] } let k = k.min(45); let lg = lista(&c["larg"]);
    if lg.len() > 1 { let mut x = 0.; return lg.iter().map(|q| { let (w, e) = (q[0].as_f64().unwrap_or(72.) as f32, q[1].as_f64().unwrap_or(0.) as f32); let r = (x, w.max(20.)); x += w + e; r }).collect() }
    let e = f(c, "esp", 35.4); let w = ((util - e * (k as f32 - 1.)) / k as f32).max(20.); (0..k).map(|i| (i as f32 * (w + e), w)).collect()
}
struct Item { x: f32, y: f32, soltos: Vec<Solto>, svg: String, links: Vec<(f32, f32, f32, f32, String)>, inicio: bool }
struct Folha { g: Geo, sec: usize, topo: f32, base: f32, cab: Vec<Linha>, rod: Vec<Linha>, itens: Vec<Item>, notas: Vec<(usize, f32, Vec<Linha>)>, fixo: String, fim: f32 }
fn soma(v: &[Linha]) -> f32 { v.iter().map(|x| x.h + x.antes).sum() }
/// Menor altura em que as linhas cabem em `k` colunas (colunas niveladas antes de uma seção contínua).
fn nivela(ls: &[Linha], cap: f32, k: usize) -> Option<f32> {
    let mut gr: Vec<(f32, f32)> = vec![]; let mut junta = false; for x in ls { if x.quebra || x.coluna { return None } if junta { if let Some(u) = gr.last_mut() { u.1 += x.antes + x.h } } else { gr.push((x.antes, x.h)) } junta = x.gruda }
    let tot: f32 = gr.iter().map(|q| q.0 + q.1).sum(); if tot > cap * k as f32 { return None } let mut h = tot / k as f32;
    while h <= cap { let (mut c, mut y) = (1, 0.); for q in &gr { if y > 0. && y + q.0 + q.1 > h + 0.5 { c += 1; y = q.1 } else { y += if y == 0. { q.1 } else { q.0 + q.1 } } } if c <= k { return Some(h.max(gr.iter().map(|q| q.1).fold(0., f32::max)) + 0.6) } h += 3. } None
}
fn passo(doc: &Value, marcacao: bool, sumario: Vec<(usize, String, usize)>, total: usize, inds0: &[(String, usize)]) -> Doc {
    let a = &doc["attrs"]; let conf = &a["conf"]; let secs = secoes(doc); vira_nums();
    let mut m = Motor { doc, est: &a["estilos"], marcacao, nota: 0, nota_sec: 0, fins: vec![], fins_sec: 0, cont: Contador::default(), pag: 1, total, sumario, seqs: Default::default(), inds: inds0.to_vec(), viz: [false; 4], tabc: Value::Null, grade: 0., hif: if b(conf, "hif") { Some(!b(conf, "hifMai")) } else { None }, pend: vec![], novos: vec![], tema: desenho::tema(doc), folha: [85., 425., 595., 71.], fixo: None, ordem: 0 };
    let conteudo = lista(&doc["content"]); let mut fl: Vec<Folha> = vec![]; let mut tits = vec![]; let mut inds = vec![]; let mut linhas_n: i64 = 0; let mut num_pag = 0; let mut num_sec = usize::MAX;
    fn abre(m: &mut Motor, fl: &mut Vec<Folha>, secs: &[Secao], s: usize, inicio: bool, a: &Value) {
        let p = fl.len() + 1; let sc = &secs[s]; let mut k = NUMS.with(|v| v.borrow().last().map(|x| x.0 + 1)).unwrap_or(1); if inicio || p == 1 { if let Some(i) = n(&sc.g, "ini") { k = i as i64 } } if inicio && p > 1 && ((sc.g["tipo"] == "par" && k % 2 != 0) || (sc.g["tipo"] == "impar" && k % 2 == 0)) { k += 1 }
        { let q = &sc.g["cap"]; let mut f = t(&sc.g, "fmt").to_owned(); if let Some(nv) = n(q, "nv") { f += &format!("\u{1}{}{}", capitulo(&m.sumario, nv as usize, p), q["sep"].as_str().unwrap_or("-")) } NUMS.with(|v| v.borrow_mut().push((k, f))) } let qual = if inicio && sc.primeira { "primeira" } else if k % 2 == 0 && b(a, "pares") { "pares" } else { "padrao" }; let g = geo(&sc.g, &a["conf"], p); let util = (g.l - g.me - g.md).max(40.);
        let mut z = |cab: bool| { let v = (0..=s).rev().map(|i| if cab { &secs[i].cab } else { &secs[i].rod }).find(|v| v[qual].is_array()).map(|v| &v[qual]).unwrap_or(&Value::Null); m.pag = p; let c = std::mem::take(&mut m.cont); let gr = std::mem::take(&mut m.grade); m.folha = [g.me, util, g.l, g.ms]; m.fixo = Some(if cab { g.dc } else { g.a - g.dr - 14. }); acesso::entra("Artifact"); let r = m.blocos(lista(v), util, 400.); acesso::sai(); m.fixo = None; m.cont = c; m.grade = gr; r }; let (cab, rod) = (z(true), z(false));
        let topo = g.ms.max(g.dc + soma(&cab)); let base = g.a - g.mi.max(g.dr + soma(&rod)); fl.push(Folha { g, sec: s, topo, base, cab, rod, itens: vec![], notas: vec![], fixo: String::new(), fim: topo });
    }
    for (si, sc) in secs.iter().enumerate() {
        let g1 = geo(&sc.g, conf, 1); let mut y0 = 0.; let nova = match fl.last() { None => true, Some(f) => sc.g["tipo"] != "continua" || (f.g.l - g1.l).abs() > 0.5 || (f.g.a - g1.a).abs() > 0.5 };
        if nova { abre(&mut m, &mut fl, &secs, si, true, a) } else { let f = fl.last().unwrap(); y0 = f.fim; let res: f32 = reserva(&f.notas); if f.base - res - y0 < 15. { abre(&mut m, &mut fl, &secs, si, false, a); y0 = 0. } }
        let util = (g1.l - g1.me - g1.md).max(40.); let cols = colunas(&sc.g, util); let alt_max = (fl.last().unwrap().base - fl.last().unwrap().topo).max(40.); m.grade = f(&sc.g["grade"], "passo", 0.); m.folha = [g1.me, util, g1.l, g1.ms];
        let desigual = cols.iter().any(|c| (c.1 - cols[0].1).abs() > 0.5); let mut larg: Vec<f32> = vec![cols[0].1; sc.fim - sc.ini]; let foto = (m.nota, m.fins.len(), m.seqs.clone()); let cont0 = std::mem::take(&mut m.cont); let mut volta = 0; let nota0 = foto.0;
        let ini_f = (fl.len(), fl.last().map(|f| (f.itens.len(), f.notas.len(), f.fixo.len(), f.fim)).unwrap(), tits.len(), inds.len(), linhas_n, num_pag, num_sec, NUMS.with(|v| v.borrow().len())); let y00 = y0;
        loop {
            m.nota = nota0; m.nota_sec = nota0; m.fins_sec = foto.1; m.fins.truncate(foto.1); m.seqs = foto.2.clone(); m.cont = cont0.clone(); let ct = &conteudo[sc.ini..sc.fim]; let mut ls: Vec<Linha> = vec![]; let mut dono: Vec<usize> = vec![]; let mut k = 0;
            while k < ct.len() { let mut e = k + 1; while e < ct.len() && larg[e] == larg[k] { e += 1 } let v = m.blocos(&ct[k..e], larg[k], alt_max); if desigual { let mut q = k; for (j, l) in v.iter().enumerate() { if j > 0 && l.inicio && q + 1 < e { q += 1 } dono.push(q) } } ls.extend(v); k = e }
            let por_sec = conf["notas"]["fim"]["pos"] == "secao"; let de = if por_sec { foto.1 } else { 0 }; if (por_sec || si + 1 == secs.len()) && m.fins.len() > de { let fins: Vec<String> = m.fins[de..].to_vec(); let mut v = m.separador(cols[0].1, 12.); for x in &fins { let (r, c) = x.split_once('\u{1}').unwrap_or(("", x)); v.extend(m.blocos(&refs::paragrafos_nota(r, c), cols[0].1, alt_max)) } if desigual { dono.extend(v.iter().map(|_| usize::MAX)) } ls.extend(v) }
            let mut viu: std::collections::HashMap<usize, f32> = Default::default(); let mut i = 0; let mut c = 0; let mut quadro = fl.last().unwrap().notas.iter().map(|x| x.0 + 1).max().unwrap_or(0); let mut res = reserva(&fl.last().unwrap().notas); let mut vt = if y0 > 0. { y0 } else { fl.last().unwrap().topo }; let mut maior = vt; let mut fresco = y0 <= 0.;
            let prox_cont = secs.get(si + 1).is_some_and(|s| s.g["tipo"] == "continua"); let nv = |ls: &[Linha], cap: f32| if cols.len() > 1 && prox_cont { nivela(ls, cap, cols.len()) } else { None }; let mut alvo = nv(&ls, fl.last().unwrap().base - res - vt);
            let risca = |f: &mut Folha, vt: f32, maior: f32| if cols.len() > 1 && b(&sc.g["cols"], "linha") { for w in cols.windows(2) { let x = f.g.me + (w[0].0 + w[0].1 + w[1].0) / 2.; f.fixo += &format!("<rect x=\"{}\" y=\"{}\" width=\"0.5\" height=\"{}\" fill=\"#000000\"/>", fmt(x), fmt(vt), fmt(maior - vt)) } };
            loop {
                let p = fl.len(); let f = fl.last_mut().unwrap(); let (cx, cw) = cols[c.min(cols.len() - 1)]; let x0 = f.g.me + cx; let base = (f.base - res).min(alvo.map(|h| vt + h).unwrap_or(f32::MAX)); let mut y = vt; let mut notas: Vec<Linha> = vec![]; let ini = i; let mut motivo = 0;
                // Tabela que continua na página seguinte repete a linha de cabeçalho.
                if let Some(q) = ls.get(i).filter(|_| c == 0 && fresco).and_then(|x| x.cab.clone()) { f.itens.push(Item { x: x0, y, soltos: vec![], svg: q.svg.clone(), links: vec![], inicio: true }); y += q.h }
                while i < ls.len() {
                    if ls[i].quebra && !(i == ini && c == 0 && fresco) { motivo = 2; break } if ls[i].coluna && i > ini { motivo = 1; break }
                    // Linha de tabela que não cabe: parte o conteúdo entre as duas páginas.
                    if cols.len() == 1 && ls[i].div.is_some() && y + ls[i].h + soma(&notas) > base + 0.5 { let d = ls[i].div.take().unwrap(); match d.divide(base - y - soma(&notas), i == ini && fresco) { Ok((p, mut r)) => { r.cab = ls[i].cab.clone(); ls[i] = p; ls.insert(i + 1, r) } Err(d) => ls[i].div = Some(Box::new(d)) } }
                    let x = &ls[i]; let livre = i > ini || !fresco || (c > 0 && alvo.is_none() && false);
                    // Conjunto que precisa ficar junto (manter com o próximo, viúvas e órfãs)
                    let mut fim = i; let mut hh = 0.; let mut nn: Vec<(usize, String)> = vec![];
                    loop { hh += ls[fim].h + if fim == ini && fresco { 0. } else { ls[fim].antes }; nn.extend(ls[fim].notas.iter().cloned()); if ls[fim].gruda && fim + 1 < ls.len() && !ls[fim + 1].quebra && !ls[fim + 1].coluna && fim - i < 60 { fim += 1 } else { break } }
                    let mut novas = vec![]; for (_, tx) in &nn { novas.extend(m.nota_linhas(tx, cw, notas.is_empty() && novas.is_empty())) }
                    if y + hh + soma(&notas) + soma(&novas) > base + 0.5 && livre { if hh + soma(&novas) <= f.base - f.topo || !x.gruda { motivo = 1; break } fim = i; }
                    for k in i..=fim {
                        let x = &ls[k]; if k > i && y + x.h + soma(&notas) > base + 0.5 { fim = k - 1; break }
                        if k > ini || !fresco { y += x.antes }
                        if desigual { let e = viu.entry(dono[k.min(dono.len() - 1)]).or_insert(f32::MAX); *e = e.min(cw) }
                        let mut s = if x.svg.is_empty() { String::new() } else { x.svg.clone() }; let nl = &sc.g["numL"];
                        if nl.is_object() && !x.sem_num && x.svg.contains("<text") && x.cab.is_none() && x.div.is_none() { let re = t(nl, "re"); let i0 = n(nl, "ini").unwrap_or(1.) as i64; if linhas_n == 0 && num_pag == 0 || (re == "pagina" && num_pag != p) || (re == "secao" && num_sec != si) { linhas_n = i0 } else { linhas_n += 1 } num_pag = p; num_sec = si; if linhas_n % (n(nl, "cada").unwrap_or(1.) as i64).max(1) == 0 { s += &format!("<text x=\"{}\" y=\"{}\" font-family=\"Calibri\" font-size=\"9\" fill=\"#808080\" text-anchor=\"end\">{linhas_n}</text>", fmt(-self::f(nl, "dist", 12.)), fmt(x.h * 0.75)) } }
                        f.itens.push(Item { x: x0, y, soltos: x.soltos.clone(), svg: s, links: x.links.clone(), inicio: x.inicio });
                        if let Some((nv, tx)) = &x.titulo { tits.push((*nv, tx.clone(), p)) } for q in &x.alvos { if let Some((nv, tx)) = q.strip_prefix('\u{2}').and_then(|q| q.split_once('\u{3}')) { tits.push((nv.parse().unwrap_or(1), tx.to_owned(), p)) } else { inds.push((q.clone(), p - 1)) } } inds.extend(x.notas.iter().map(|q| (format!("\u{2}nota{}", q.0), p - 1)));
                        y += x.h;
                    }
                    notas.extend(novas); i = fim + 1;
                }
                if i < ls.len() && i == ini && c == 0 && fresco && motivo != 2 { i += 1 }
                if !notas.is_empty() { f.notas.push((quadro, cx, notas)) } maior = maior.max(y); f.fim = maior;
                if i >= ls.len() { risca(f, vt, maior); break }
                if motivo != 2 && c + 1 < cols.len() { c += 1; continue }
                risca(f, vt, maior); if fl.len() > 5000 { break } abre(&mut m, &mut fl, &secs, si, false, a); let f = fl.last().unwrap(); c = 0; vt = f.topo; maior = vt; fresco = true; res = 0.; quadro = 0; alvo = nv(&ls[i..], f.base - vt);
            }
            if !desigual || volta == 6 { break } let novo: Vec<f32> = (0..larg.len()).map(|k| viu.get(&k).copied().unwrap_or(larg[k])).collect(); if novo == larg { break } larg = novo; volta += 1;
            // Refaz a seção com as larguras das colunas onde cada bloco caiu.
            fl.truncate(ini_f.0); let f = fl.last_mut().unwrap(); f.itens.truncate(ini_f.1.0); f.notas.truncate(ini_f.1.1); f.fixo.truncate(ini_f.1.2); f.fim = ini_f.1.3; tits.truncate(ini_f.2); inds.truncate(ini_f.3); linhas_n = ini_f.4; num_pag = ini_f.5; num_sec = ini_f.6; NUMS.with(|v| v.borrow_mut().truncate(ini_f.7)); y0 = y00;
        }
        if si + 1 == secs.len() { m.fins.clear() }
    }
    let np = fl.len(); let mut paginas = vec![]; let tm_folha = desenho::tema(doc); let mut fl_sec = usize::MAX;
    for (pi, f) in fl.into_iter().enumerate() {
        let g = f.g; let (l, al) = (g.l, g.a); let mut svg = String::new(); let mut links = vec![]; let va = t(&secs[f.sec].g, "valign"); let sobra = (f.base - reserva(&f.notas) - f.fim).max(0.); let ult = f.itens.last().map(|x| x.y).unwrap_or(0.); let ini = f.itens.iter().filter(|x| x.inicio && x.y > f.topo + 0.1).count(); let mut passou = 0;
        let mut atras: Vec<(i64, String)> = vec![]; let mut frente: Vec<(i64, String)> = vec![];
        for x in &f.itens { if x.inicio && x.y > f.topo + 0.1 { passou += 1 } let dy = match va { "centro" => sobra / 2., "baixo" => sobra, "just" if ini > 0 && pi + 1 < np => sobra * passou as f32 / ini as f32, _ => 0. }; let y = x.y + dy; let _ = ult; for q in &x.soltos { let Some(l) = &q.l else { continue }; let (px, py) = na_folha(l, q, x.x, y, &g); (if l.modo == "atras" { &mut atras } else { &mut frente }).push((l.z, format!("<g transform=\"translate({},{})\">{}</g>", fmt(px), fmt(py), q.svg))) } if !x.svg.is_empty() { svg += &format!("<g transform=\"translate({},{})\">{}</g>", fmt(x.x), fmt(y), x.svg) } links.extend(x.links.iter().map(|q| (q.0 + x.x, q.1 + y, q.2, q.3, q.4.clone()))) }
        svg += &f.fixo; let mut base = if a["conf"]["notas"]["rodape"]["pos"] == "texto" { (f.fim + 6. + reserva(&f.notas)).min(f.base) } else { f.base }; let mut qs: Vec<usize> = f.notas.iter().map(|x| x.0).collect(); qs.dedup(); for q in qs.into_iter().rev() { let mut mx = 0f32; for (_, cx, v) in f.notas.iter().filter(|x| x.0 == q) { let h = soma(v); mx = mx.max(h); let mut yn = base - h; for x in v { yn += x.antes; svg += &format!("<g transform=\"translate({},{})\">{}</g>", fmt(g.me + cx), fmt(yn), x.svg); yn += x.h } } base -= mx }
        for (v, y0) in [(&f.cab, g.dc), (&f.rod, al - g.dr - soma(&f.rod))] { let mut y = y0; for x in v { y += x.antes; svg += &format!("<g transform=\"translate({},{})\">{}</g>", fmt(g.me), fmt(y), x.svg); y += x.h } }
        let mut fundo = folha::svg(a, &tm_folha, (l as f64, al as f64), [g.ms as f64, g.mi as f64, g.me as f64, g.md as f64], pi == 0 || fl_sec != f.sec, &format!("fl{pi}x")); fl_sec = f.sec;
        atras.sort_by_key(|q| q.0); frente.sort_by_key(|q| q.0); for q in atras { fundo += &q.1 } for q in frente { svg += &q.1 }
        paginas.push(Pagina { svg: format!("<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{l}\" height=\"{al}\" viewBox=\"0 0 {l} {al}\">{fundo}{svg}</svg>"), links });
    }
    for g in &mut paginas { for l in &mut g.links { if let Some(k) = l.4.strip_prefix('#') { l.4 = format!("#{}", k.strip_prefix("pag").and_then(|x| x.parse::<usize>().ok()).map(|x| x.saturating_sub(1)).or_else(|| inds.iter().find(|q| q.0 == k).map(|q| q.1)).unwrap_or(0)) } } }
    Doc { paginas, titulos: tits, indicadores: inds }
}
/// Canto de cima, à esquerda, de um objeto fora do fluxo.
fn na_folha(l: &Lugar, q: &Solto, xc: f32, y: f32, g: &Geo) -> (f32, f32) {
    let (w, h) = (q.w as f64, q.h as f64); let x = match l.hr.as_str() { "pagina" | "margem" => g.me as f64 + desenho::x_na_coluna(l, w, q.col as f64, g.me as f64, (g.l - g.me - g.md) as f64, g.l as f64), _ => xc as f64 + desenho::x_na_coluna(l, w, q.col as f64, 0., q.col as f64, q.col as f64) };
    let (o, t) = match l.vr.as_str() { "pagina" => (0., g.a as f64), "margem" => (g.ms as f64, (g.a - g.ms - g.mi) as f64), _ => (y as f64, 0.) }; let v = match l.va.as_str() { "topo" => o, "meio" if t > 0. => o + (t - h) / 2., "base" if t > 0. => o + t - h, _ => o + l.y }; (x as f32, v as f32)
}
/// Altura que as notas já postas na página ocupam (cada quadro de colunas empilha sobre o seguinte).
fn reserva(v: &[(usize, f32, Vec<Linha>)]) -> f32 { let mut o: std::collections::BTreeMap<usize, f32> = Default::default(); for x in v { let e = o.entry(x.0).or_default(); *e = e.max(soma(&x.2)) } o.values().sum() }
/// Monta as folhas de impressão: livro (dobrado ao meio) ou duas páginas por folha. Fora disso devolve as próprias páginas.
pub fn folhas(doc: &Value, v: Vec<Pagina>) -> (Vec<Pagina>, Vec<usize>) {
    let k = t(&doc["attrs"]["conf"], "folha").to_owned(); let np = v.len(); if k.is_empty() || np == 0 { return (v, (0..np).collect()) }
    let ordem: Vec<Option<usize>> = if k == "livro" { let n4 = np.div_ceil(4) * 4; (0..n4 / 2).flat_map(|i| { let (x, y) = (n4 - 1 - i, i); if i % 2 == 0 { [x, y] } else { [y, x] } }).map(|i| (i < np).then_some(i)).collect() } else { (0..np.div_ceil(2) * 2).map(|i| (i < np).then_some(i)).collect() };
    let tam = |s: &str, k: &str| s.split_once(&format!(" {k}=\"")).and_then(|x| x.1.split_once('"')).and_then(|x| x.0.parse::<f32>().ok()).unwrap_or(595.3); let deitada = n(&doc["attrs"]["pagina"], "l").unwrap_or(0.) > n(&doc["attrs"]["pagina"], "a").unwrap_or(1.); let mut onde = vec![0; np]; let mut o = vec![];
    for (fi, par) in ordem.chunks(2).enumerate() { let (w, h) = (tam(&v[0].svg, "width"), tam(&v[0].svg, "height")); let mut s = String::new(); let mut links = vec![]; for (j, p) in par.iter().enumerate() { let Some(p) = p else { continue }; onde[*p] = fi; let (x, y) = if deitada { (w * j as f32, 0.) } else { (0., h * j as f32) }; s += &format!("<svg x=\"{}\" y=\"{}\"{}", fmt(x), fmt(y), v[*p].svg.trim_start_matches("<svg")); links.extend(v[*p].links.iter().map(|l| (l.0 + x, l.1 + y, l.2, l.3, l.4.clone()))) } let (lw, lh) = if deitada { (w * 2., h) } else { (w, h * 2.) };
        o.push(Pagina { svg: format!("<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{lw}\" height=\"{lh}\" viewBox=\"0 0 {lw} {lh}\"><rect width=\"{lw}\" height=\"{lh}\" fill=\"#fff\"/>{s}</svg>"), links }) }
    for g in &mut o { for l in &mut g.links { if let Some(i) = l.4.strip_prefix('#').and_then(|x| x.parse::<usize>().ok()) { l.4 = format!("#{}", onde.get(i).copied().unwrap_or(0)) } } } (o, onde)
}
/// Pontos de separação silábica em português (posições em caracteres).
pub fn silabas(p: &str) -> Vec<usize> {
    let c: Vec<char> = p.to_lowercase().chars().collect(); let vog = |x: char| "aeiouáéíóúâêôãõàü".contains(x); let nz = c.len(); let mut v = vec![]; if nz < 4 || c.iter().any(|x| !x.is_alphabetic()) { return v }
    let e_v = |i: usize| vog(c[i]) && !(c[i] == 'u' && i > 0 && (c[i - 1] == 'q' || c[i - 1] == 'g') && i + 1 < nz && "eiéíêaáoó".contains(c[i + 1]));
    let mut i = 0; while i < nz { if !e_v(i) { i += 1; continue } let mut j = i + 1; while j < nz && e_v(j) { j += 1 } let ini = j; let mut e = j; while e < nz && !e_v(e) { e += 1 } if e >= nz { break }
        // consoantes entre duas vogais: a última (ou o grupo inseparável) vai para a sílaba seguinte
        let mut cs: Vec<usize> = (ini..e).collect(); if cs.last().is_some_and(|k| c[*k] == 'u') { cs.pop(); } if !cs.is_empty() { let u = *cs.last().unwrap(); let junto = cs.len() > 1 && { let (x, y) = (c[u - 1], c[u]); (y == 'h' && "cln".contains(x)) || (y == 'r' && "bcdfgptv".contains(x)) || (y == 'l' && "bcfgpt".contains(x)) }; let pos = if junto { u - 1 } else { u }; if pos >= 2 && nz - pos >= 2 { v.push(pos) } } i = e }
    v
}
impl Motor<'_> {
    fn nota_linhas(&mut self, tx: &str, w: f32, primeira: bool) -> Vec<Linha> {
        let (r, c) = tx.split_once('\u{1}').unwrap_or(("", tx)); let mut v = if primeira { self.separador(w, 0.) } else { vec![] }; v.extend(self.blocos(&refs::paragrafos_nota(r, c), w, 400.)); v
    }
    /// Traço, linha inteira, texto próprio ou nada acima das notas.
    fn separador(&mut self, w: f32, antes: f32) -> Vec<Linha> {
        let sp = &self.doc["attrs"]["conf"]["notas"]["sep"]; let k = sp.as_str().unwrap_or("curta"); if sp["t"].is_string() { let p = json!({"type":"paragraph","attrs":{"estilo":"Normal","depois":2,"linha":1,"antes":antes},"content":[{"type":"text","text":sp["t"],"marks":[{"type":"tam","attrs":{"v":10}}]}]}); return if t(sp, "t").is_empty() { vec![] } else { self.par(&p, w) } }
        vec![Linha { h: 8., antes, svg: if k == "nada" { String::new() } else { format!("<rect y=\"3\" width=\"{}\" height=\"0.6\" fill=\"#000\"/>", if k == "inteira" { w } else { 144. }) }, ..Default::default() }]
    }
    fn car(&self, est: &str, m: &Value) -> Value { let mut c = car(self.est, est, m); for (k, v) in self.tabc.as_object().into_iter().flatten() { if c[k].is_null() { c[k] = v.clone() } } c }
    /// Espaço que ainda falta para passar das tabelas com texto ao redor.
    fn passa(&mut self, o: &mut Vec<Linha>, w: f32) { let h = std::mem::take(&mut self.pend).into_iter().map(|q| { if !q.svg.is_empty() { let x = q.dx.unwrap_or(if q.esq { 0. } else { w - q.w + 9. }); o.push(Linha { svg: format!("<g transform=\"translate({},{})\">{}</g>", fmt(x), fmt(q.dy), q.svg), ..Default::default() }) } q.h }).fold(0., f32::max); if h > 0. { o.push(Linha { h, ..Default::default() }) } }
    fn blocos(&mut self, v: &[Value], w: f32, alt: f32) -> Vec<Linha> { let fora = std::mem::take(&mut self.pend); let mut o = self.blocos_(v, w, alt); self.passa(&mut o, w); self.pend = fora; o }
    /// Lugar do bloco na estrutura do PDF acessível. Itens seguidos de uma lista ficam na mesma lista.
    fn papel(&self, v: &[Value], i: usize, x: &Value) -> String {
        let k = self.ordem; if t(x, "type") == "table" { return format!("Table#{k}") } if t(x, "type") == "sumario" { return format!("TOC#{k}") } if let Some(n) = Some(nivel_titulo(self.est, &x["attrs"])).filter(|n| (1..90).contains(n)) { return format!("H{}#{k}", n.min(6)) }
        let eh = |q: &Value| super::estilos::lista_de(self.est, &q["attrs"]).is_some(); if eh(x) { let n = v[..i].iter().rev().take_while(|q| eh(q)).count(); return format!("L#{}/LI#{k}/LBody#{k}", k - n) } format!("P#{k}")
    }
    fn blocos_(&mut self, v: &[Value], w: f32, alt: f32) -> Vec<Linha> {
        let mut o: Vec<Linha> = vec![]; let junto; let v = if v.iter().any(|p| p["attrs"]["separa"] == true) { junto = separados(v); &junto[..] } else { v };
        for (i, x) in v.iter().enumerate() { let n0 = o.len(); let marca = acesso::ligado(); if marca { self.ordem += 1; acesso::entra(self.papel(v, i, x)) } self.bloco(&mut o, v, i, x, w, alt); if marca { if t(x, "type") != "table" { for l in &mut o[n0..] { l.svg.insert_str(0, &acesso::marca("", "")) } } acesso::sai() } if let Some(l) = o.get_mut(n0) { l.inicio = true } }
        o
    }
    fn bloco(&mut self, o: &mut Vec<Linha>, v: &[Value], i: usize, x: &Value, w: f32, alt: f32) {
        match t(x, "type") {
            "paragraph" => {
                let eh = |q: &&Value| t(q, "type") == "paragraph"; let (ant, pro) = (i.checked_sub(1).and_then(|i| v.get(i)).filter(eh), v.get(i + 1).filter(eh)); let e = |q: &Value| q["attrs"]["estilo"].as_str().unwrap_or("Normal").to_owned(); let eu = e(x);
                let mb = |q: &Value| { let p = par(self.est, &q["attrs"]); (letras::bordas(&p), p["recE"].as_f64(), p["recD"].as_f64()) }; let b = mb(x); let igual = |q: Option<&Value>| b.0.is_object() && q.is_some_and(|q| mb(q) == b);
                self.viz = [ant.is_some_and(|q| e(q) == eu), pro.is_some_and(|q| e(q) == eu), igual(ant), igual(pro)]; o.extend(self.par(x, w)) } "table" => {
                let lado = t(&x["attrs"], "volta").to_owned(); let lw = larguras(&grade(x), w as f64).iter().sum::<f64>() as f32;
                if !lado.is_empty() && lw < w - 40. { let ls = self.tabela(x, w, alt); let mut s = String::new(); let mut y = 0.; for l in &ls { s += &format!("<g transform=\"translate(0,{})\">{}</g>", fmt(y), l.svg); y += l.h } self.pend.push(Flut { esq: lado == "esq", w: lw + 9., h: y + 6., svg: s, ..Default::default() }); }
                else { self.passa(o, w); o.extend(self.tabela(x, w, alt)) } }
            "sumario" => {
                let a = &x["attrs"];
                if !t(a, "titulo").is_empty() { o.extend(self.par(&json!({"type":"paragraph","attrs":{"estilo":"Normal"},"content":[{"type":"text","text":t(a,"titulo"),"marks":[{"type":"neg"},{"type":"tam","attrs":{"v":16}}]}]}), w)) }
                if t(a, "tipo") == "bibliografia" { for l in bibliografia(self.doc) { o.extend(self.par(&json!({"type":"paragraph","attrs":{"estilo":"Normal","depois":8,"linha":1},"content":[{"type":"text","text":l}]}), w)) } return }
                let es = refs::linhas(self.doc, &self.sumario.clone(), a); let forma = t(a, "forma").to_owned(); let sem = b(a, "semPag"); let ld = refs::lider(a); let tipo = t(a, "tipo").to_owned(); let nc = if tipo == "indice" { (n(a, "cols").unwrap_or(2.) as usize).clamp(1, 4) } else { 1 }; let wc = (w - 18. * (nc as f32 - 1.)) / nc as f32; let mut tudo: Vec<Vec<Linha>> = vec![];
                if es.is_empty() { o.extend(self.par(&json!({"type":"paragraph","attrs":{"estilo":"Normal"},"content":[{"type":"text","text":refs::vazio(a)}]}), w)) }
                for e in &es {
                    let rec = (e.nv as f32 - 1.) * 11.; let mm = refs::letra(&forma, e.nv, e.cab); let junto = tipo == "indice" || b(a, "pagEsq") || e.pg.is_empty() || sem; let txt = if e.pg.is_empty() || (sem && tipo != "indice") { e.tx.clone() } else if tipo == "indice" { format!("{}, {}", e.tx, e.pg) } else if junto { format!("{} {}", e.tx, e.pg) } else { e.tx.clone() };
                    let mut ls = self.par(&json!({"type":"paragraph","attrs":{"estilo":"Normal","recE":rec + if junto { 11. } else { 0. },"rec1":if junto { -11. } else { 0. },"recD":if junto { 0. } else { 24. },"antes":if e.cab { 6 } else { 0 },"depois":if tipo == "indice" { 1 } else { 5 },"linha":1},"content":[{"type":"text","text":txt,"marks":mm}]}), wc);
                    if !junto { if let Some(u) = ls.iter_mut().rev().find(|l| l.svg.contains("<text")) { let ft = fonte("Calibri", false, false); let np = &e.pg; let xn = wc - ft.largura(np, 11.); let neg = mm.iter().any(|m| t(m, "type") == "neg"); let fb = fonte("Calibri", neg, false); let mais = mm.iter().any(|m| matches!(t(m, "type"), "maiusc" | "versal")); let lt = if mais { fb.largura(&e.tx.to_uppercase(), 11.) } else { fb.largura(&e.tx, 11.) }; let fimtx = rec + lt.min(w) + 4.; let y = u.h * 0.78; let pt = ft.largura(if ld.is_empty() { "." } else { ld }, 11.); let nd = ((xn - 4. - fimtx) / pt).max(0.) as usize;
                        u.svg += &format!("<text x=\"{}\" y=\"{y}\" font-family=\"Calibri\" font-size=\"11\">{}</text><text x=\"{}\" y=\"{y}\" font-family=\"Calibri\" font-size=\"11\">{np}</text>", xn - 4. - nd as f32 * pt, ld.repeat(nd), xn); } }
                    if e.ir > 0 { if let Some(u) = ls.first_mut() { u.links.push((0., 0., wc, u.h, format!("#pag{}", e.ir))) } } if nc == 1 { o.extend(ls) } else { tudo.push(ls) }
                }
                if nc > 1 { let v: Vec<Linha> = tudo.into_iter().flatten().collect(); let mut it = v.into_iter().peekable(); while it.peek().is_some() { let bl: Vec<Linha> = it.by_ref().take(40 * nc).collect(); let alt = bl.len().div_ceil(nc); let mut lin: Vec<Linha> = (0..alt).map(|_| Linha::default()).collect(); for (i, l) in bl.into_iter().enumerate() { let (c, r) = (i / alt, i % alt); let dx = c as f32 * (wc + 18.); let d = &mut lin[r]; let y = if r == 0 { 0. } else { l.antes }; d.svg += &format!("<g transform=\"translate({},{})\">{}</g>", fmt(dx), fmt(y), l.svg); d.links.extend(l.links.iter().map(|z| (z.0 + dx, z.1 + y, z.2, z.3, z.4.clone()))); d.h = d.h.max(l.h + y) } o.extend(lin) } }
            }
            _ => {}
        }
    }
    fn pedacos(&mut self, p: &Value, est: &str, linhas: &mut Linha) -> Vec<Ped> {
        let mut o: Vec<Ped> = vec![];
        let ped = |tx: &str, c: &std::rc::Rc<Value>, tipo: u8| -> Ped { let z = Self::tam(c); let ft = fonte(c["fonte"].as_str().unwrap_or("Calibri"), b(c, "neg"), b(c, "ita")); let s = if b(c, "maiusc") || b(c, "versal") { tx.to_uppercase() } else { tx.to_owned() }; let z2 = if b(c, "versal") { z * 0.82 } else { z }; let w = if tipo > 1 { 0. } else { letras::largura(&s, c, z2) }; let e = c["pos"].is_string(); let z0 = if e { z / 0.65 } else { z }; let po = f(c, "posi", 0.); Ped { tx: s, w, sobe: ft.sobe * z0 + po.max(0.), desce: ft.desce * z0 + (-po).max(0.), p: c.clone(), tipo, svg: String::new() } };
        for k in lista(&p["content"]) {
            let c = std::rc::Rc::new(self.car(est, &k["marks"])); if (b(&c, "del") && !self.marcacao) || b(&c, "oculto") { continue } let a = &k["attrs"];
            let tx = |s: &str, o: &mut Vec<Ped>| { let mut at = String::new(); let mut esp = false; for ch in s.chars() { if ch == '\u{ad}' { if !at.is_empty() { o.push(ped(&at, &c, esp as u8)); at.clear() } let mut q = ped("", &c, 1); q.svg = "\u{ad}".into(); o.push(q); esp = false; continue } if ch == '\t' { if !at.is_empty() { o.push(ped(&at, &c, esp as u8)); at.clear() } o.push(ped("", &c, 2)); continue } let e = ch == ' '; if e != esp && !at.is_empty() { o.push(ped(&at, &c, esp as u8)); at.clear() } esp = e; at.push(ch); if ch == '-' || ch == '–' || ch == '/' { o.push(ped(&at, &c, 0)); o.push(ped("", &c, 1)); at.clear() } } if !at.is_empty() { o.push(ped(&at, &c, esp as u8)) } };
            match t(k, "type") {
                "text" => tx(t(k, "text"), &mut o),
                "campo" if refs::marca(a).is_some() => if let Some((nv, s)) = refs::marca(a) { linhas.alvos.push(format!("\u{2}{nv}\u{3}{s}")) },
                "campo" => { let s = if t(a, "tipo") == "seq" { refs::seq(a) } else if t(a, "tipo") == "refpag" { self.inds.iter().find(|q| q.0 == t(a, "rotulo")).map(|q| num_pagina(self.doc, q.1 + 1)).unwrap_or("?".into()) } else { campo_texto(self.doc, a, self.pag, self.total) }; tx(&s, &mut o) }
                "quebra" => o.push(ped("", &c, match t(a, "tipo") { "pagina" => 4, "coluna" => 7, "limpa" => 8, _ => 3 })),
                "indicador" => linhas.alvos.push(t(a, "nome").into()),
                "nota" => { let fim = t(a, "tipo") == "fim"; let cf = &self.doc["attrs"]["conf"]; let s = if fim { let r = refs::rotulo_nota(cf, true, self.fins.len() + 1, self.fins_sec, None); self.fins.push(format!("{r}\u{1}{}", refs::corpo_nota(a))); r } else { self.nota += 1; let pg = |k: usize| self.inds.iter().find(|q| q.0 == format!("\u{2}nota{k}")).map(|q| q.1); let antes = pg(self.nota).map(|p| (1..self.nota).filter(|k| pg(*k).is_some_and(|x| x < p)).count()); refs::rotulo_nota(cf, false, self.nota, self.nota_sec, antes) }; let mut c2 = (*c).clone(); c2["pos"] = json!("sobr"); let mut q = ped(&s, &std::rc::Rc::new(c2), 0); if !fim { q.svg = format!("{}\u{1}{s}\u{1}{}", self.nota, refs::corpo_nota(a)) } o.push(q) }
                "equacao" => { let z = f(&c, "tam", 11.); let cor = c["cor"].as_str().unwrap_or("#000").to_owned(); let (s, w, su, de) = if b(a, "lin") { let x = super::equacao::para_linear(&super::equacao::ler(t(a, "tex"))); super::equacao::svg_ex(&format!("\\text{{{}}}", x.trim()), z, &cor, false) } else { super::equacao::svg_ex(t(a, "tex"), z, &cor, b(a, "ex")) }; let s = if acesso::ligado() { self.ordem += 1; format!("{}{s}{}", acesso::marca(&format!("Formula#{}", self.ordem), t(a, "tex")), acesso::marca("", "")) } else { s }; o.push(Ped { tx: String::new(), p: c.clone(), w, sobe: su, desce: de, tipo: 5, svg: s }) }
                "imagem" if a["fx"].is_object() => { let (w, h) = desenho::medida(a); let pf = format!("t{}x", self.idd()); let s = desenho::svg(&desenho::de_no(k), w, h, &self.tema, &pf); if let Some(q) = self.poe_obj(k, &c, w as f32, h as f32, format!("<g transform=\"translate(0,{})\">{s}</g>", -h)) { o.push(q) } }
                "imagem" => { let (w, h) = (f(a, "w", 100.) * 0.75, f(a, "h", 100.) * 0.75); let r = f(a, "rot", 0.); let ct: Vec<f32> = (0..4).map(|i| a["corte"][i].as_f64().unwrap_or(0.) as f32).collect(); let (iw, ih) = (w / (1. - ct[0] - ct[2]).max(0.02), h / (1. - ct[1] - ct[3]).max(0.02)); let s = format!("<g{}><svg x=\"0\" y=\"{}\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\"><image x=\"{}\" y=\"{}\" width=\"{iw}\" height=\"{ih}\" preserveAspectRatio=\"none\" xlink:href=\"{}\"/></svg></g>", if r != 0. { format!(" transform=\"rotate({r} {} {})\"", w / 2., -h / 2.) } else { String::new() }, -h, -iw * ct[0], -ih * ct[1], esc(t(a, "src"))); if let Some(q) = self.poe_obj(k, &c, w, h, s) { o.push(q) } }
                "desenho" => { let (w, h) = desenho::medida(a); let pf = format!("t{}x", self.idd()); let s = desenho::svg(&a["o"], w, h, &self.tema, &pf); if let Some(q) = self.poe_obj(k, &c, w as f32, h as f32, format!("<g transform=\"translate(0,{})\">{s}</g>", -h)) { o.push(q) } }
                _ => {}
            }
        }
        o
    }
    /// Número que não se repete: os degradês e filtros de cada desenho precisam de nome próprio.
    fn idd(&mut self) -> usize { thread_local!(static K: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }); K.with(|k| { k.set(k.get() + 1); k.get() }) }
    /// Em linha vira pedaço do texto; nos outros modos fica guardado para o parágrafo pôr no lugar.
    fn poe_obj(&mut self, k: &Value, c: &std::rc::Rc<Value>, w: f32, h: f32, svg: String) -> Option<Ped> { let svg = if acesso::ligado() { self.ordem += 1; format!("{}{svg}{}", acesso::marca(&format!("Figure#{}", self.ordem), t(&k["attrs"], "alt")), acesso::marca("", "")) } else { svg };
        let l = desenho::lugar(&k["attrs"]); if l.modo == "linha" { return Some(Ped { tx: String::new(), p: c.clone(), w, sobe: h, desce: 0., tipo: 5, svg }) }
        let ct = if l.modo == "justo" || l.modo == "atraves" { let (w, h) = (w as f64, h as f64); desenho::contorno(&desenho::de_no(k), w, h) } else { vec![] }; self.novos.push((l, w, h, svg, ct)); None
    }
    /// Separa o que flutua (o texto corre em volta) do que fica atrás ou na frente. Devolve também o que já entra na linha.
    fn lugares(&mut self, larg: f32, flut: &mut Vec<Flut>) -> (Vec<Solto>, String, String) {
        let mut so = vec![]; let (mut antes, mut depois) = (String::new(), String::new()); let [me, util, folha, ms] = self.folha;
        for (l, w, h, svg, ct) in std::mem::take(&mut self.novos) {
            let x = desenho::x_na_coluna(&l, w as f64, larg as f64, me as f64, util as f64, folha as f64) as f32; let solto = l.modo == "atras" || l.modo == "frente"; let svg0 = format!("<g transform=\"translate(0,{})\">{svg}</g>", fmt(h));
            let y = match (l.vr.as_str(), self.fixo) { ("pagina", Some(y0)) => l.y as f32 - y0, ("margem", Some(y0)) => l.y as f32 + ms - y0, ("pagina", None) if !solto => (l.y as f32 - ms).max(0.), _ => l.y as f32 };
            if solto { if self.fixo.is_some() { let g = format!("<g transform=\"translate({},{})\">{svg0}</g>", fmt(x), fmt(y)); if l.modo == "atras" { antes += &g } else { depois += &g } } else { so.push(Solto { l: Some(l), w, h, svg: svg0, col: larg }) } continue }
            let d = l.d.map(|v| v as f32); let y = y.max(0.); let mut esq = match l.lado.as_str() { "esq" => false, "dir" => true, _ => x + w / 2. <= larg / 2. + 0.1 }; if l.ha == "esq" { esq = true } if l.ha == "dir" { esq = false }
            // Vários do mesmo lado, encostados na borda, ficam um ao lado do outro.
            let ja = if l.ha == "esq" || l.ha == "dir" { flut.iter().filter(|q| q.esq == esq && !q.cheio && q.y0 < y + h && q.h > y).map(|q| q.w).fold(0., f32::max) } else { 0. }; let x = if esq { x + ja } else { x - ja };
            let toma = if esq { x + w + d[1] } else { larg - x + d[3] }; let cheio = l.modo == "topo" || larg - toma < 40.; let (y0, y1) = ((y - d[0]).max(0.), y + h + d[2]);
            let cont = if ct.is_empty() || cheio { vec![] } else { ct.iter().map(|c| if c.1 < c.0 { 0. } else if esq { x + c.1 as f32 + d[1] } else { larg - x - c.0 as f32 + d[3] }).collect() };
            flut.push(Flut { esq, w: toma, h: y1, svg, y0, dx: Some(x), dy: y + h, cheio, cont })
        }
        (so, antes, depois)
    }
    fn tam(c: &Value) -> f32 { let z = f(c, "tam", 11.); if c["pos"].is_string() { z * 0.65 } else { z } }
    fn par(&mut self, p: &Value, larg: f32) -> Vec<Linha> {
        let viz = std::mem::take(&mut self.viz); let p0 = p; let sem; let cap = p["attrs"]["capit"].is_object().then(|| tira_letra(lista(&p["content"]))).flatten(); let p = match &cap { Some((_, r)) => { sem = json!({"type":"paragraph","attrs":p["attrs"],"content":r}); &sem } None => p }; let a = &p["attrs"]; let est = a["estilo"].as_str().unwrap_or("Normal").to_owned(); let mut pr = par(self.est, a); let marc = self.cont.marcador(self.est, a);
        let mut meta = Linha::default(); let peds = self.pedacos(p, &est, &mut meta); let base = std::rc::Rc::new(self.car(&est, &Value::Null)); let ft = fonte(base["fonte"].as_str().unwrap_or("Calibri"), b(&base, "neg"), b(&base, "ita")); let z0 = f(&base, "tam", 11.);
        if b(&pr, "contexto") { if viz[0] { pr["antes"] = json!(0) } if viz[1] { pr["depois"] = json!(0) } } let bds = letras::bordas(&pr); let nivel = lista_de(self.est, a).map(|(l, nv)| l["n"][nv].clone()).unwrap_or(Value::Null); let minima = f(&pr, "minima", 0.);
        let (re, rd, r1, antes, depois, ml) = (f(&pr, "recE", 0.), f(&pr, "recD", 0.), f(&pr, "rec1", 0.), f(&pr, "antes", 0.), f(&pr, "depois", 0.), f(&pr, "linha", 1.).max(0.5)); let exata = n(&pr, "exata").filter(|v| *v > 1.).map(|v| v as f32); let paradas: Vec<(f32, String, String)> = { let mut v: Vec<_> = lista(&pr["tabs"]).iter().filter(|x| t(x, "al") != "barra").map(|x| (f(x, "p", 0.), t(x, "al").to_owned(), match t(x, "ld") { "pontos" => ".", "traco" => "-", "linha" => "_", _ => "" }.to_owned())).collect(); v.sort_by(|a, b| a.0.total_cmp(&b.0)); v };
        // Quebra em linhas: guarda os índices [ini,fim) e se a quebra foi forçada.
        struct L { ped: Vec<Ped>, forcada: bool, pagina: u8, x0: f32, w: f32 }
        let mut flut: Vec<Flut> = std::mem::take(&mut self.pend); let (soltos, sv0, sv1) = self.lugares(larg, &mut flut); let mut nlc = 0;
        if let Some((le, resto)) = &cap { let q = &a["capit"]; let l = n(q, "l").unwrap_or(3.).clamp(1., 10.); let d = f(q, "d", 0.); let co = corpo_capit(self.est, &est, resto); let mut ca = self.car(&est, &le["marks"]); let (tam, lc) = medida_capit(&ca, &co, ml as f64, n(&pr, "exata"), l); let (tam, lc) = (tam as f32, lc as f32); ca["tam"] = json!(tam); nlc = l as usize;
            let s = t(le, "text"); let lw = letras::largura(s, &ca, tam); let fc = fonte(co["fonte"].as_str().unwrap_or("Calibri"), b(&co, "neg"), b(&co, "ita")); let zc = f(&co, "tam", 11.); let base = lc * (l as f32 - 1.) + fc.sobe * zc + (lc - (fc.sobe + fc.desce) * zc).max(0.) * 0.8;
            let mar = b(q, "m"); flut.push(Flut { esq: true, w: if mar { 0. } else { lw + d }, h: lc * l as f32 - 0.5, svg: letras::desenha(s, 0., 0., &ca, 0., lw, tam, &|s, x, y, c, ws| Self::tx(s, x, y, c, ws, None)), y0: 0., dx: Some(if mar { re - lw - d } else { re }), dy: base, ..Default::default() }) }
        let mut pre: std::collections::BTreeMap<usize, f32> = Default::default(); let lh = (ft.sobe + ft.desce) * z0;
        let pula = |y: &mut f32, i: usize, pre: &mut std::collections::BTreeMap<usize, f32>, fl: &[Flut]| while let Some(q) = fl.iter().find(|q| q.cheio && q.y0 < *y + lh * 0.7 && q.h > *y + 0.05) { *pre.entry(i).or_default() += q.h - *y; *y = q.h };
        let mut ls: Vec<L> = vec![]; let mut at: Vec<Ped> = vec![]; let mut w = 0.; let mut y = 0f32; let mut vazio: std::collections::HashMap<usize, f32> = Default::default(); let sil = if b(&pr, "semHif") { None } else { self.hif };
        let faixa = |i: usize, y: f32| { let e = flut.iter().filter(|q| q.esq).map(|q| q.pega(y, lh)).fold(0., f32::max); let d = flut.iter().filter(|q| !q.esq).map(|q| q.pega(y, lh)).fold(0., f32::max); let x0 = re + if i == 0 { r1 } else { 0. } + e; (x0, (larg - rd - d - x0).max(20.)) };
        let alt = |v: &[Ped]| { let (s, d) = v.iter().fold((ft.sobe * z0, ft.desce * z0), |m, q| (m.0.max(q.sobe), m.1.max(q.desce))); if let Some(e) = exata { (s, d, e) } else if v.iter().any(|q| q.tipo == 5) { (s, d, s + d + (ml - 1.) * z0) } else { (s, d, ((s + d) * ml).max(minima)) } }; let gr = self.grade; let alt = move |v: &[Ped]| { let r = alt(v); if gr > 4. && exata.is_none() { (r.0, r.1, ((r.2 - 0.3) / gr).ceil().max(1.) * gr) } else { r } };
        // O marcador de lista ocupa o recuo da primeira linha.
        let mut fila: std::collections::VecDeque<Ped> = peds.into_iter().filter(|q| q.tipo != 6).collect();
        while let Some(q) = fila.pop_front() {
            if at.is_empty() { pula(&mut y, ls.len(), &mut pre, &flut) }
            let (x0, lw) = faixa(ls.len(), y); let lw = if ls.is_empty() && marc.is_some() { lw + r1.min(0.) } else { lw };
            match q.tipo {
                3 | 4 | 7 | 8 => { let pg = match q.tipo { 4 => 1, 7 => 2, _ => 0 }; let limpa = q.tipo == 8; at.push(q); y += alt(&at).2; if limpa { if let Some(b) = flut.iter().map(|q| q.h).filter(|b| *b > y).reduce(f32::max) { vazio.insert(ls.len(), b - y); y = b } } ls.push(L { ped: std::mem::take(&mut at), forcada: true, pagina: pg, x0, w: lw }); w = 0. }
                2 => { let mut q = q; let abs = x0 + w; let par1 = paradas.iter().find(|p| p.0 > abs + 0.5 && !(re > abs + 0.5 && ls.is_empty() && re < p.0));
                    let alvo = if let Some((p, al, ld)) = par1 { q.svg = ld.clone(); let mut wf = 0.; for z in fila.iter().take_while(|z| z.tipo < 2 || (z.tipo > 4 && z.tipo < 7)) { if al == "dec" { if let Some(c) = z.tx.find(',') { let fq = fonte(z.p["fonte"].as_str().unwrap_or("Calibri"), b(&z.p, "neg"), b(&z.p, "ita")); wf += fq.largura(&z.tx[..c], Self::tam(&z.p)); break } } wf += z.w } (match al.as_str() { "dir" | "dec" => p - wf, "centro" => p - wf / 2., _ => *p }).max(abs) } else if re > abs + 0.5 && ls.is_empty() { re } else { ((abs / 35.4).floor() + 1.) * 35.4 }; q.w = alvo - abs; w += q.w; at.push(q) }
                1 => { w += q.w; at.push(q) }
                _ => {
                    if w + q.w > lw + 0.05 && at.iter().any(|z| z.tipo != 1) {
                        // Hifenização: parte a palavra na última sílaba que ainda cabe com o hífen.
                        if let Some(mai) = sil.filter(|_| q.tipo == 0 && q.svg.is_empty() && at.last().is_some_and(|z| z.tipo == 1)) { let nu = q.tx.chars().count(); let mi = q.tx.trim_end_matches(|c: char| !c.is_alphabetic()); let nm = mi.chars().count(); if mai || q.tx.chars().any(char::is_lowercase) { let mk = |s: String| { let z = Self::tam(&q.p); let w = letras::largura(&s, &q.p, if b(&q.p, "versal") { z * 0.82 } else { z }); Ped { tx: s, w, ..q.clone() } };
                            if let Some(p1) = silabas(mi).into_iter().rev().filter(|k| *k < nm).map(|k| (k, mk(q.tx.chars().take(k).chain(['-']).collect()))).find(|(_, p)| w + p.w <= lw) { let resto = mk(q.tx.chars().skip(p1.0).take(nu).collect()); at.push(p1.1); y += alt(&at).2; ls.push(L { ped: std::mem::take(&mut at), forcada: false, pagina: 0, x0, w: lw }); w = 0.; fila.push_front(resto); continue } } }
                        // volta até o último espaço
                        if let Some(k) = at.iter().rposition(|z| z.tipo == 1 || z.tipo == 2 || z.tipo == 5).filter(|k| *k + 1 <= at.len()) { let resto: Vec<Ped> = at.split_off(k + 1); fila.push_front(q); for r in resto.into_iter().rev() { fila.push_front(r) } if let Some(u) = at.last_mut().filter(|u| u.svg == "\u{ad}") { u.svg.clear(); u.tipo = 0; u.tx = "-".into(); u.w = fonte(u.p["fonte"].as_str().unwrap_or("Calibri"), b(&u.p, "neg"), b(&u.p, "ita")).largura("-", Self::tam(&u.p)) } y += alt(&at).2; ls.push(L { ped: std::mem::take(&mut at), forcada: false, pagina: 0, x0, w: lw }); w = 0.; continue }
                        fila.push_front(q); y += alt(&at).2; ls.push(L { ped: std::mem::take(&mut at), forcada: false, pagina: 0, x0, w: lw }); w = 0.; continue
                    }
                    if q.w > lw && q.tipo == 0 && q.tx.chars().count() > 1 { // palavra maior que a linha
                        let fq = fonte(q.p["fonte"].as_str().unwrap_or("Calibri"), b(&q.p, "neg"), b(&q.p, "ita")); let z = Self::tam(&q.p); let mut n = 0; let mut s = 0.; for ch in q.tx.chars() { s += fq.largura(&ch.to_string(), z); if s > lw && n > 0 { break } n += 1 }
                        let (a1, b1): (String, String) = (q.tx.chars().take(n).collect(), q.tx.chars().skip(n).collect()); if !b1.is_empty() { let mk = |s: String| { let w = fq.largura(&s, z); Ped { tx: s, w, ..q.clone() } }; let (x, y2) = (mk(a1), mk(b1)); y += alt(&[x.clone()]).2; ls.push(L { ped: vec![x], forcada: false, pagina: 0, x0, w: lw }); fila.push_front(y2); w = 0.; continue }
                    }
                    w += q.w; at.push(q)
                }
            }
        }
        let depois_pag = ls.last().is_some_and(|l| l.pagina > 0) && at.is_empty();
        if !at.is_empty() || ls.is_empty() || ls.last().is_some_and(|l| l.forcada && l.pagina == 0) { if at.is_empty() { pula(&mut y, ls.len(), &mut pre, &flut) } let (x0, lw) = faixa(ls.len(), y); ls.push(L { ped: at, forcada: true, pagina: 0, x0, w: lw }) }
        let nl = ls.len(); let mut o: Vec<Linha> = vec![]; let ultq = ls.last().map(|l| l.pagina).unwrap_or(0); let mut quebra = b(&pr, "quebraAntes") as u8; let alin = pr["alin"].as_str().unwrap_or("esq").to_owned();
        for (i, l) in ls.into_iter().enumerate() {
            let (s, _, h) = alt(&l.ped); let mut li = Linha { h: h + vazio.get(&i).copied().unwrap_or(0.), quebra: quebra == 1, coluna: quebra == 2, sem_num: b(&pr, "semNum"), ..Default::default() }; quebra = l.pagina; let extra_y = if l.ped.iter().any(|q| q.tipo == 5) { 0. } else { (h - alt(&l.ped).0 - alt(&l.ped).1).max(0.) * 0.8 }; let yb = s + extra_y;
            let fimt = l.ped.iter().rposition(|q| q.tipo != 1 && q.tipo != 3 && q.tipo != 4 && q.tipo < 7).map(|k| k + 1).unwrap_or(0); let wt: f32 = l.ped[..fimt].iter().map(|q| q.w).sum(); let folga = l.w - wt;
            let ne: usize = l.ped[..fimt].iter().filter(|q| q.tipo == 1).map(|q| q.tx.chars().count()).sum(); let just = (alin == "distr" || (alin == "just" && !l.forcada && i + 1 < nl)) && ne > 0 && folga > 0. && !l.ped.iter().any(|q| q.tipo == 2); let ws = if just { folga / ne as f32 } else { 0. };
            let mut x = l.x0 + match alin.as_str() { "centro" => folga / 2., "dir" => folga, _ => 0. };
            if i == 0 { if let Some(m) = &marc {
                let mut c = self.car(&est, &Value::Null); for k in ["fonte", "tam", "cor", "neg", "ita", "sub"] { if !nivel["c"][k].is_null() { c[k] = nivel["c"][k].clone() } } let bala = !m.chars().any(|c| c.is_ascii_alphanumeric()) && nivel["c"]["fonte"].is_null(); let zm = Self::tam(&c);
                let img = nivel["img"].as_str(); let wm = if img.is_some() { zm * 0.9 } else if m.is_empty() { 0. } else { letras::largura(m, &c, zm) }; let xm = x - match t(&nivel, "al") { "dir" => wm, "centro" => wm / 2., _ => 0. };
                if let Some(s) = img { li.svg += &format!("<image x=\"{}\" y=\"{}\" width=\"{2}\" height=\"{2}\" xlink:href=\"{3}\"/>", fmt(xm), fmt(yb - wm * 0.9), fmt(wm), esc(s)) } else if !m.is_empty() { li.svg += &Self::tx(m, xm, yb, &c, 0., if bala { Some("Segoe UI Symbol") } else { None }) }
                x = match t(&nivel, "suf") { "nada" => xm + wm, "espaco" => xm + wm + ft.largura(" ", z0), _ => if xm + wm + 2. < re { re } else { xm + wm + 4. } } } }
            // Junta pedaços vizinhos de mesma formatação num único <text>
            let mut k = 0; while k < fimt {
                let q = &l.ped[k];
                if q.tipo == 5 { li.svg += &format!("<g transform=\"translate({},{})\">{}</g>", fmt(x), fmt(yb), q.svg); x += q.w; k += 1; continue }
                if q.tipo >= 2 { if q.tipo == 2 && !q.svg.is_empty() { let z = Self::tam(&q.p); let fq = fonte(q.p["fonte"].as_str().unwrap_or("Calibri"), false, false); let lc = fq.largura(&q.svg, z).max(0.5); let nq = ((q.w - 2.) / lc).max(0.) as usize; li.svg += &Self::tx(&q.svg.repeat(nq), x + q.w - nq as f32 * lc, yb, &q.p, 0., None) } x += q.w; k += 1; continue }
                let mut s = String::new(); let mut w = 0.; let mut e = k; let c = q.p.clone();
                while e < fimt && l.ped[e].tipo < 2 && std::rc::Rc::ptr_eq(&l.ped[e].p, &c) { let r = &l.ped[e]; s += &r.tx; w += r.w + if r.tipo == 1 { ws * r.tx.chars().count() as f32 } else { 0. }; if let Some((nn, tx)) = r.svg.split_once('\u{1}') { li.notas.push((nn.parse().unwrap_or(1), tx.into())) } e += 1 }
                let z = Self::tam(&c); let dy = match c["pos"].as_str() { Some("sobr") => -z * 0.55, Some("subs") => z * 0.2, _ => 0. } - f(&c, "posi", 0.); let cor = Self::cor(&c, self.marcacao);
                if let Some(r) = c["realce"].as_str().and_then(cor6) { li.svg += &format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#{r}\"/>", fmt(x), fmt(yb - z * 0.95), fmt(w), fmt(z * 1.22)) }
                if c["bordac"].is_object() { let q = &c["bordac"]; let (y0, hb) = (yb - z * 0.98, z * 1.28); for (a, b, w, h) in [(x, y0, w, 0.), (x, y0 + hb, w, 0.), (x, y0, 0., hb), (x + w, y0, 0., hb)] { li.svg += &letras::traco(q, a, b, w, h) } }
                { let mut v = (*c).clone(); v["cor"] = json!(cor); if self.marcacao && (b(&c, "ins") || b(&c, "del")) { v["efe"]["grad"] = Value::Null } if v["efe"].is_null() || v["efe"].as_object().is_some_and(|o| o.values().all(Value::is_null)) { if let Some(o) = v.as_object_mut() { o.remove("efe"); } } li.svg += &letras::desenha(&s, x, yb + dy, &v, ws, w, if b(&c, "versal") { z * 0.82 } else { z }, &|s, x, y, c, ws| Self::tx(s, x, y, c, ws, None)); }
                let risco = |y: f32| format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{cor}\"/>", fmt(x), fmt(y), fmt(w), fmt((z * 0.05).max(0.4)));
                match c["sub"].as_str() { Some("none") | None => {} Some(k) => { let cs = c["subcor"].as_str().and_then(cor6).map(|c| format!("#{c}")).unwrap_or(cor.clone()); let y = yb - f(&c, "posi", 0.) + z * 0.13;
                    if k == "words" { let mut xp = x; for p in s.split_inclusive(' ') { let t0 = p.trim_end_matches(' '); let wp = letras::largura(t0, &c, z); if !t0.is_empty() { li.svg += &letras::sublinha("single", xp, y, wp, z, &cs) } xp += letras::largura(p, &c, z) + ws * (p.len() - t0.len()) as f32 } } else { li.svg += &letras::sublinha(k, x, y, w, z, &cs) } } }
                if b(&c, "dtac") { li.svg += &risco(yb + dy - z * 0.34); li.svg += &risco(yb + dy - z * 0.23) }
                if b(&c, "ins") && self.marcacao { li.svg += &risco(yb + z * 0.14) } if b(&c, "tac") || (b(&c, "del") && self.marcacao) { li.svg += &risco(yb + dy - z * 0.28) }
                if let Some(h) = c["href"].as_str() { li.links.push((x, yb - z, w, z * 1.25, h.into())) }
                x += w; k = e;
            }
            // Fundo e bordas do parágrafo
            let mut fd = String::new(); let (bx, bw) = (re.min(re + r1), larg - rd - re.min(re + r1)); if let Some(c) = letras::fundo(&pr) { fd += &format!("<rect x=\"{}\" y=\"-0.1\" width=\"{}\" height=\"{}\" fill=\"#{c}\"/>", fmt(bx), fmt(bw), fmt(h + 0.2)) }
            if bds.is_object() {
                let (pri, ult) = (i == 0 && !viz[2], i + 1 == nl && !viz[3]); let (y0, y1) = (if pri { -2.6 } else { -if i == 0 { antes } else { 0. } }, if ult { h + 2.4 } else { h + if i + 1 == nl { depois } else { 0. } }); let mut rt = |l: &str, x: f32, y: f32, w: f32, hh: f32| if bds[l].is_object() { fd += &letras::traco(&bds[l], x, y, w, hh) };
                if pri { rt("cima", bx - 4., y0, bw + 8., 0.) } if ult { rt("baixo", bx - 4., y1, bw + 8., 0.) } else if i + 1 == nl { rt("entre", bx - 4., h + depois / 2., bw + 8., 0.) } rt("esq", bx - 4., y0, 0., y1 - y0); rt("dir", bx + bw + 4., y0, 0., y1 - y0); rt("barra", -8., y0, 0., y1 - y0) }
            for q in lista(&pr["tabs"]).iter().filter(|q| t(q, "al") == "barra") { fd += &format!("<rect x=\"{}\" y=\"-0.1\" width=\"0.6\" height=\"{}\" fill=\"#000000\"/>", fmt(f(q, "p", 0.)), fmt(h + 0.2)) }
            li.svg = fd + &li.svg;
            if i == 0 { li.antes = antes; let nv = if est == "Legenda" { 99 } else { nivel_titulo(self.est, a) }; let s = texto_par(p0); if nv > 0 && !s.trim().is_empty() { li.titulo = Some((nv, s)) } li.alvos = std::mem::take(&mut meta.alvos) }
            // Viúvas/órfãs e "manter com o próximo"
            li.gruda = i + 1 < nlc.min(nl) || (nl > 1 && pr["viuvas"] != false && (i == 0 || i + 2 == nl) && i + 1 < nl) || (i + 1 < nl && b(&pr, "juntas")) || (i + 1 == nl && b(&pr, "manter"));
            o.push(li)
        }
        for (i, h) in pre.into_iter().rev() { let mut z = Linha { h, gruda: true, sem_num: true, ..Default::default() }; if let Some(p) = o.get_mut(i) { if i == 0 { z.antes = std::mem::take(&mut p.antes); z.quebra = std::mem::take(&mut p.quebra); z.coluna = std::mem::take(&mut p.coluna) } } o.insert(i.min(o.len()), z) }
        if let Some(p) = o.first_mut() { let mut s = sv0; for q in &flut { if !q.svg.is_empty() { s += &format!("<g transform=\"translate({},{})\">{}</g>", fmt(q.dx.unwrap_or(if q.esq { re } else { larg - rd - q.w + 9. })), fmt(q.dy), q.svg) } } p.svg = s + &p.svg; p.soltos = soltos }
        if let Some(u) = o.last_mut() { u.h += depois; u.svg += &sv1 }
        // O que passa do parágrafo continua valendo para os seguintes, que não podem se separar dele.
        let tot = o.iter().map(|l| l.h).sum::<f32>(); for mut q in flut { if q.h > tot + 0.5 { q.svg.clear(); if !q.cont.is_empty() { let k = (q.cont.len() as f32 * ((tot - q.y0) / (q.h - q.y0)).clamp(0., 0.99)) as usize; q.cont.drain(..k); } q.h -= tot; q.y0 = (q.y0 - tot).max(0.); self.pend.push(q) } } if !self.pend.is_empty() { for l in &mut o { l.gruda = true } }
        if depois_pag { o.push(Linha { quebra: ultq == 1, coluna: ultq == 2, ..Default::default() }) }
        o
    }
    fn cor(c: &Value, marc: bool) -> String { if marc && b(c, "ins") { "#107c10".into() } else if marc && b(c, "del") { "#c50f1f".into() } else { c["cor"].as_str().and_then(cor6).map(|c| format!("#{c}")).unwrap_or("#000000".into()) } }
    fn tx(s: &str, x: f32, y: f32, c: &Value, ws: f32, fam: Option<&str>) -> String {
        let z = Self::tam(c); let z = if b(c, "versal") { z * 0.82 } else { z }; let f0 = fam.unwrap_or(c["fonte"].as_str().unwrap_or("Calibri")).replace(['\'', '"', ','], "");
        format!("<text x=\"{}\" y=\"{}\" font-family=\"'{}'\" font-size=\"{}\" fill=\"{}\"{}{}{}{} xml:space=\"preserve\">{}</text>", fmt(x), fmt(y), esc(&f0), fmt(z), c["cor"].as_str().and_then(cor6).map(|c| format!("#{c}")).unwrap_or("#000000".into()),
            if b(c, "neg") { " font-weight=\"bold\"" } else { "" }, if b(c, "ita") { " font-style=\"italic\"" } else { "" }, if ws != 0. { format!(" word-spacing=\"{ws:.3}\"") } else { String::new() }, n(c, "esp").filter(|e| *e != 0.).map(|e| format!(" letter-spacing=\"{e}\"")).unwrap_or_default(), esc(s))
    }
    fn tabela(&mut self, tb: &Value, larg: f32, alt: f32) -> Vec<Linha> { let (fx, fo) = (self.fixo, self.folha); if fx.is_none() { self.fixo = Some(fo[3]) } let r = self.tabela_(tb, larg, alt); self.fixo = fx; r }
    fn tabela_(&mut self, tb: &Value, larg: f32, alt: f32) -> Vec<Linha> {
        let g = grade(tb); let lw: Vec<f32> = larguras(&g, larg as f64).iter().map(|x| *x as f32).collect(); let nc = lw.len(); let a = &tb["attrs"]; let tot: f32 = lw.iter().sum(); let x0 = if a["volta"].is_string() { 0. } else { match t(a, "alin") { "centro" => (larg - tot) / 2., "dir" => larg - tot, _ => f(a, "rec", 0.) } };
        let xs: Vec<f32> = (0..=nc).map(|i| x0 + lw[..i].iter().sum::<f32>()).collect(); let nl = g.cel.len(); let fm = tabela::formata(self.est, tb, &g); let e = f(a, "esp", 0.).max(0.) / 2.; let ncab = tabela::linhas_cab(tb); let antes = std::mem::take(&mut self.tabc);
        let ra = |i: usize| &tb["content"][i]["attrs"]; let alt_l = |i: usize| f(ra(i), "h", 0.); let mut lin: Vec<Vec<Cel>> = vec![];
        for (i, l) in g.cel.iter().enumerate() { let mut v = vec![]; for (c, x) in l.iter().enumerate() { let Some((l0, c0, cel)) = x else { continue }; if *c0 != c { continue }
            let ca = &cel["attrs"]; let cs = (n(ca, "colspan").unwrap_or(1.) as usize).min(nc - c).max(1); let rs = (n(ca, "rowspan").unwrap_or(1.) as usize).min(nl - l0).max(1); let m = &fm[*l0][c]; let dono = *l0 == i; let dir = match t(ca, "dir") { "baixo" => 1, "cima" => 2, _ => 0 };
            let w = xs[c + cs] - xs[c] - m.mar[1] - m.mar[3] - 2. * e; let wt = if dir > 0 { let h: f32 = (i..i + rs).map(alt_l).sum(); (if h > 0. { h } else { 72. }) - m.mar[0] - m.mar[2] - 2. * e } else { w };
            let ls = if dono { self.tabc = m.c.clone(); acesso::entra(format!("TR#{i}/{}#{c}", if i < ncab { "TH" } else { "TD" })); let q = self.blocos(lista(&cel["content"]), wt.max(8.), alt); acesso::sai(); q.into_iter().map(std::rc::Rc::new).collect() } else { vec![] };
            v.push(Cel { xa: xs[c] + e, xb: xs[c + cs] - e, ls, f: m.clone(), va: match t(ca, "valign") { "meio" => 1, "baixo" => 2, _ => 0 }, dir, wt, rs, dono, ult: l0 + rs - 1 == i || i + 1 == nl, hs: 0. }) } lin.push(v) }
        self.tabc = antes; let pede = |c: &Cel| if c.dir > 0 { c.wt } else { c.alt() } + 1. + c.f.mar[0] + c.f.mar[2] + 2. * e;
        let mut hs: Vec<f32> = lin.iter().enumerate().map(|(i, l)| if ra(i)["hr"] == "exata" && alt_l(i) > 0. { alt_l(i) } else { l.iter().filter(|c| c.rs == 1).map(pede).fold(alt_l(i).max(14.), f32::max) }).collect();
        for (i, l) in lin.iter().enumerate() { for c in l.iter().filter(|c| c.dono && c.rs > 1) { let d = pede(c) - hs[i..i + c.rs].iter().sum::<f32>(); if d > 0. && ra(i + c.rs - 1)["hr"] != "exata" { hs[i + c.rs - 1] += d } } }
        for (i, l) in lin.iter_mut().enumerate() { for c in l.iter_mut().filter(|c| c.dono) { c.hs = hs[i..i + c.rs].iter().sum() } }
        let mut o: Vec<Linha> = vec![]; let atravessa: Vec<bool> = lin.iter().map(|l| l.iter().any(|c| c.rs > 1 || c.dir > 0)).collect();
        for (i, cel) in lin.into_iter().enumerate() {
            let ex = ra(i)["hr"] == "exata" && alt_l(i) > 0.; let fx = Faixa { cel, e, corta: ex, topo: true }; let mut li = fx.monta(hs[i]); li.gruda = (i == 0 && nl > 1) || i < ncab;
            if i >= ncab && !ex && !b(ra(i), "inteira") && !atravessa[i] { li.div = Some(Box::new(fx)) } o.push(li)
        }
        if ncab > 0 && o.len() > ncab { let mut c = Linha::default(); for l in &o[..ncab] { c.svg += &format!("<g transform=\"translate(0,{})\">{}</g>", fmt(c.h), l.svg); c.h += l.h } let c = std::rc::Rc::new(c); for l in &mut o[ncab..] { l.cab = Some(c.clone()) } }
        if let Some(u) = o.last_mut() { u.h += 1.; u.div = u.div.take() } o
    }
}
/// Célula já quebrada em linhas. `hs` é a altura total quando ela atravessa várias linhas da tabela.
#[derive(Clone)]
struct Cel { xa: f32, xb: f32, ls: Vec<std::rc::Rc<Linha>>, f: tabela::Fmt, va: u8, dir: u8, wt: f32, rs: usize, dono: bool, ult: bool, hs: f32 }
impl Cel { fn alt(&self) -> f32 { self.ls.iter().map(|x| x.h + x.antes).sum() } }
/// Uma linha da tabela, que pode ser partida entre duas páginas.
#[derive(Clone)]
struct Faixa { cel: Vec<Cel>, e: f32, corta: bool, topo: bool }
impl Faixa {
    fn monta(&self, h: f32) -> Linha {
        let mut li = Linha { h, ..Default::default() }; let e = self.e; let (mut fd, mut tx, mut bd) = (String::new(), String::new(), String::new());
        for c in &self.cel {
            let hc = if c.rs > 1 { c.hs } else { h }; let m = c.f.mar; let y0 = e + m[0];
            if c.dono { if let Some(k) = c.f.fundo.as_deref().and_then(cor6) { fd += &format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#{k}\"/>", fmt(c.xa), fmt(e), fmt(c.xb - c.xa), fmt(hc - 2. * e)) }
                let sobra = if c.dir > 0 { c.xb - c.xa - m[1] - m[3] } else { hc - 2. * e - m[0] - m[2] } - c.alt(); let mut y = if self.topo { match c.va { 1 => sobra / 2., 2 => sobra - 1., _ => 0. } } else { 0. }.max(0.); let mut s = String::new();
                for q in &c.ls { y += q.antes; s += &format!("<g transform=\"translate(0,{})\">{}</g>", fmt(y), q.svg); if c.dir == 0 { li.links.extend(q.links.iter().map(|z| (z.0 + c.xa + m[3], z.1 + y0 + y, z.2, z.3, z.4.clone()))) } li.notas.extend(q.notas.iter().cloned()); li.alvos.extend(q.alvos.iter().cloned()); if li.titulo.is_none() { li.titulo = q.titulo.clone() } y += q.h }
                if !s.is_empty() { let g = match c.dir { 1 => format!("<g transform=\"translate({},{}) rotate(90)\">{s}</g>", fmt(c.xb - m[1]), fmt(y0)), 2 => format!("<g transform=\"translate({},{}) rotate(-90)\">{s}</g>", fmt(c.xa + m[3]), fmt(hc - e - m[2])), _ => format!("<g transform=\"translate({},{})\">{s}</g>", fmt(c.xa + m[3]), fmt(y0)) }; tx += &if self.corta { format!("<svg x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" overflow=\"hidden\">{g}</svg>", fmt(c.xb), fmt(hc)) } else { g } }
                for (k, inv) in [("d1", false), ("d2", true)] { if let Some(d) = c.f.bd.get(k) { if d["e"] != "nenhuma" { let (ya, yb) = if inv { (hc - e, e) } else { (e, hc - e) }; bd += &format!("<path d=\"M{} {}L{} {}\" stroke=\"#{}\" stroke-width=\"{}\"/>", fmt(c.xa), fmt(ya), fmt(c.xb), fmt(yb), d["c"].as_str().and_then(cor6).unwrap_or("000000".into()), fmt(f(d, "l", 0.5))) } } } }
            let w = c.xb - c.xa; let l = |k: &str| c.f.bd.get(k).filter(|d| d["e"] != "nenhuma"); let g = |k: &str| l(k).map(|d| f(d, "l", 0.5)).unwrap_or(0.) / 2.;
            // As laterais avançam até o meio das horizontais, para os cantos fecharem.
            if let Some(d) = l("esq") { bd += &letras::traco(d, c.xa, e - g("cima"), 0., h - 2. * e + g("cima") + g("baixo")) } if let Some(d) = l("dir") { bd += &letras::traco(d, c.xb, e - g("cima"), 0., h - 2. * e + g("cima") + g("baixo")) }
            if c.dono || !self.topo { if let Some(d) = l("cima") { bd += &letras::traco(d, c.xa, e, w, 0.) } } if c.ult { if let Some(d) = l("baixo") { bd += &letras::traco(d, c.xa, h - e, w, 0.) } }
        }
        if acesso::ligado() { acesso::entra("Artifact"); fd.insert_str(0, &acesso::marca("", "")); bd.insert_str(0, &acesso::marca("", "")); acesso::sai() } li.svg = fd + &tx + &bd; li
    }
    /// Parte a linha para caber em `h`. Devolve a si mesma se nem a primeira linha de texto couber.
    fn divide(mut self, h: f32, forca: bool) -> std::result::Result<(Linha, Linha), Faixa> {
        let quanto = |c: &Cel| { let lim = h - c.f.mar[0] - c.f.mar[2] - 2. * self.e - 1.; let mut y = 0.; c.ls.iter().take_while(|q| { y += q.antes + q.h; y <= lim }).count() }; let k: Vec<usize> = self.cel.iter().map(quanto).collect();
        let ruim = if forca { k.iter().all(|k| *k == 0) } else { self.cel.iter().zip(&k).any(|(c, k)| *k == 0 && !c.ls.is_empty()) }; if ruim || self.cel.iter().zip(&k).all(|(c, k)| *k == c.ls.len()) { return Err(self) }
        let alt = |v: &[Cel], e: f32| v.iter().map(|c| c.alt() + 1. + c.f.mar[0] + c.f.mar[2] + 2. * e).fold(14f32, f32::max); let mut resto = vec![];
        for (c, k) in self.cel.iter_mut().zip(k) { let ls = c.ls.split_off(k); resto.push(Cel { xa: c.xa, xb: c.xb, ls, f: c.f.clone(), va: 0, dir: 0, wt: c.wt, rs: 1, dono: true, ult: c.ult, hs: 0. }); c.va = 0; c.ult = true }
        let e = self.e; let a = self.monta(alt(&self.cel, e).min(h)); let r = Faixa { cel: resto, e, corta: false, topo: false }; let mut b = r.monta(alt(&r.cel, e)); b.div = Some(Box::new(r)); Ok((a, b))
    }
}
/// Separador de estilos: o parágrafo marcado e o seguinte ficam na mesma linha, cada parte com a letra do seu estilo.
fn separados(v: &[Value]) -> Vec<Value> { let mut o: Vec<Value> = vec![]; let mut junta = false; for x in v { let sep = x["attrs"]["separa"] == true; if junta && t(x, "type") == "paragraph" { let id = x["attrs"]["estilo"].as_str().unwrap_or("Normal"); let c: Vec<Value> = lista(&x["content"]).iter().map(|k| { let mut k = k.clone(); let mut m = lista(&k["marks"]).to_vec(); if !m.iter().any(|z| t(z, "type") == "base") { m.insert(0, json!({"type":"base","attrs":{"id":id}})) } k["marks"] = json!(m); k }).collect(); if let Some(u) = o.last_mut() { let mut z = lista(&u["content"]).to_vec(); z.extend(c); u["content"] = json!(z) } } else { o.push(x.clone()) } junta = sep && t(x, "type") == "paragraph" } o }
