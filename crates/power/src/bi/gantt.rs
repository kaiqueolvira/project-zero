//! Gráfico de Gantt: tarefas em até quatro níveis, progresso, marcos, colunas extras, escala de ano a dia e dias sombreados.
use super::{consulta::{agrupar, contexto, dim, lista, rotulo, texto_din, valor, Dim, Linha, Pedido, Valor}, dax::{Cx, Ev}, grafico::{cor_ok, corta, esc, larg, mistura, Out, Tema}, tabela::{date, serial, V}};
use crate::{fmt, txt};
use anyhow::{bail, Result};
use chrono::{Datelike, Duration, NaiveDate};
use serde_json::{json, Value};
use std::{collections::{HashMap, HashSet}, fmt::Write, rc::Rc};

const MESES: [&str; 12] = ["jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez"];
/// Escala, dias em cada traço e menor largura do traço.
const ESCALAS: [(&str, f64, f64); 5] = [("dia", 1.0, 20.0), ("semana", 7.0, 38.0), ("mes", 30.4, 30.0), ("trimestre", 91.3, 34.0), ("ano", 365.25, 34.0)];

struct Barra { niv: usize, nome: String, k: Vec<u32>, ini: Option<f64>, fim: Option<f64>, prog: Option<f64>, ext: Vec<String>, filhos: bool, aberto: bool }
struct Arv<'a> { ev: &'a Ev<'a>, ds: &'a [Dim], vals: &'a [Valor], por: HashMap<Vec<u32>, Vec<Linha>>, i_fim: Option<usize>, i_prog: Option<usize>, i_ext: usize, abre: bool, muda: HashSet<String>, max: usize, out: Vec<Barra>, cortado: bool }
impl Arv<'_> {
    fn chave(&self, k: &[u32]) -> Vec<Value> { k.iter().zip(self.ds).map(|(k, d)| self.ev.dv(d, *k).js()).collect() }
    fn anda(&mut self, pai: &[u32]) {
        for l in self.por.remove(pai).unwrap_or_default() {
            if self.out.len() >= self.max { self.cortado = true; return }
            let niv = l.k.len() - 1; let filhos = self.por.contains_key(&l.k); let aberto = self.abre != self.muda.contains(&json!(self.chave(&l.k)).to_string()); let ini = l.v[0].num(); let fim = self.i_fim.and_then(|i| l.v[i].num()).map(|x| if x.fract() == 0.0 { x + 1.0 } else { x });
            let (ini, fim) = match (ini, fim) { (Some(a), Some(b)) if b < a => (Some(b - 1.0), Some(a + 1.0)), x => x }; let prog = self.i_prog.and_then(|i| l.v[i].num().map(|n| (if n > 1.0 && !self.vals[i].fmt.contains('%') { n / 100.0 } else { n }).clamp(0.0, 1.0)));
            let ext = (self.i_ext..self.vals.len()).map(|i| texto_din(&self.vals[i], &l.v[i], &l.f[i])).collect(); let d = &self.ds[niv]; self.out.push(Barra { niv, nome: rotulo(self.ev.dv(d, l.k[niv]), &d.fmt), k: l.k.clone(), ini, fim, prog, ext, filhos, aberto }); if filhos && aberto { self.anda(&l.k) }
        }
    }
}
fn alinha(d: NaiveDate, e: &str) -> NaiveDate { match e { "dia" => d, "semana" => d - Duration::days(d.weekday().num_days_from_monday() as i64), "mes" => d.with_day(1).unwrap_or(d), "trimestre" => NaiveDate::from_ymd_opt(d.year(), d.month0() / 3 * 3 + 1, 1).unwrap_or(d), _ => NaiveDate::from_ymd_opt(d.year(), 1, 1).unwrap_or(d) } }
fn prox(d: NaiveDate, e: &str) -> NaiveDate { alinha(d + Duration::days(match e { "dia" => 1, "semana" => 7, "mes" => 32, "trimestre" => 93, _ => 367 }), e) }
fn sr(d: NaiveDate) -> f64 { serial(d.and_hms_opt(0, 0, 0).unwrap_or_default()) }
/// Datas digitadas em "25/12, 01/01/2027": sem ano valem todos os anos.
fn dias(s: &str) -> Vec<(u32, u32, Option<i32>)> { s.split([',', ';', '\n']).filter_map(|x| { let p: Vec<&str> = x.trim().split('/').collect(); Some((p.first()?.trim().parse().ok()?, p.get(1)?.trim().parse().ok()?, p.get(2).and_then(|a| a.trim().parse().ok()))) }).collect() }

pub fn gantt(ev: &Ev, p: &Pedido, a: &Value, w: f64, h: f64, rola: bool, t: &Tema) -> Result<(String, f64, f64, Value)> {
    let v = p.visual; let f = &v["formato"]; let c = &v["campos"]; *ev.externo.borrow_mut() = Rc::new(contexto(ev, &Cx::default(), &p.fora)?.0);
    let ds = lista(c, "tarefas").iter().take(4).map(|k| dim(ev.m, k)).collect::<Result<Vec<_>>>()?; if ds.is_empty() { bail!("adicione um campo em Tarefa") }
    let um = |k: &str, op: &str| lista(c, k).first().map(|x| { let mut x = x.clone(); if txt(&x, "medida").is_empty() && txt(&x, "op").is_empty() { x["op"] = json!(op) } valor(ev.m, &x) }).transpose();
    let mut vals = vec![um("inicio", "minimo")?.ok_or_else(|| anyhow::anyhow!("adicione uma data em Início"))?]; let mut poe = |x: Option<Valor>| x.map(|x| { vals.push(x); vals.len() - 1 }); let i_fim = poe(um("fim", "maximo")?); let i_prog = poe(um("progresso", "media")?); let i_ext = vals.len(); for k in lista(c, "valores") { vals.push(valor(ev.m, k)?) }
    let mut fs = p.fora.clone(); fs.push(lista(v, "filtros")); fs.push(p.destacar); let (cx, pos) = contexto(ev, &Cx::default(), &fs)?; let mut por: HashMap<Vec<u32>, Vec<Linha>> = HashMap::new();
    for d in 1..=ds.len() { for l in agrupar(ev, &cx, &ds[..d], &vals, &pos, &json!({}), usize::MAX)? { por.entry(l.k[..d - 1].to_vec()).or_default().push(l) } }
    if txt(f, "gantt_ordem") != "nome" { for l in por.values_mut() { l.sort_by(|a, b| a.v[0].num().unwrap_or(f64::MAX).total_cmp(&b.v[0].num().unwrap_or(f64::MAX))) } }
    let muda = lista(a, "abertas").iter().filter_map(|x| x.as_str().map(str::to_owned)).collect(); let mut ar = Arv { ev, ds: &ds, vals: &vals, por, i_fim, i_prog, i_ext, abre: a["expandir"] != false, muda, max: f["gantt_max"].as_f64().unwrap_or(1000.0).clamp(1.0, 1000.0) as usize, out: vec![], cortado: false }; ar.anda(&[]);
    let chaves: Vec<Vec<Value>> = ar.out.iter().map(|b| ar.chave(&b.k)).collect(); let (ls, cortado) = (std::mem::take(&mut ar.out), ar.cortado);
    let total: Vec<String> = if f["gantt_total"] == true && i_ext < vals.len() { let cr = Rc::new(cx.clone()); vals[i_ext..].iter().map(|q| Ok(texto_din(q, &ev.calc(&q.q, &cr)?, &ev.masc(&q.q, &cr)))).collect::<Result<_>>()? } else { vec![] };
    // ---- período visível
    let (mut lo, mut hi) = ls.iter().fold((f64::MAX, f64::MIN), |(a, b), l| (l.ini.map_or(a, |x| a.min(x)), l.fim.or(l.ini.map(|x| x + 1.0)).map_or(b, |x| b.max(x)))); let mut o = Out { s: String::new() };
    if lo > hi { o.t(w / 2.0, h / 2.0, "Sem datas para os filtros atuais", 12.0, &t.sub, "middle", ""); return Ok((o.s, w, h, json!({"linhas": [], "nomes": [], "campos": []}))) }
    if let (Some(p), Some(q)) = (a["zoom"]["x"][0].as_f64(), a["zoom"]["x"][1].as_f64()) { let r = hi - lo; (lo, hi) = (lo + r * p.clamp(0.0, 0.98), lo + r * q.clamp(0.02, 1.0)) } let folga = ((hi - lo) * 0.02).min(3.0); (lo, hi) = (lo - folga, hi + folga);
    let n = |k: &str, d: f64, a: f64, b: f64| f[k].as_f64().unwrap_or(d).clamp(a, b); let cor = |k: &str, d: &str| cor_ok(txt(f, k)).unwrap_or(d).to_owned();
    let px = n("gantt_fonte", 12.0, 7.0, 30.0); let lh = n("gantt_linha", 26.0, 14.0, 80.0); let hc = px * 2.0 + 16.0; let ce = n("gantt_ext_larg", 80.0, 30.0, 400.0); let ne = vals.len() - i_ext; let cn = n("gantt_nome_larg", (w * 0.28).clamp(80.0, 220.0), 40.0, 600.0); let lw = cn + ne as f64 * ce;
    let mut tw = (w - lw).max(120.0); let r = hi - lo; let fixa = ESCALAS.iter().find(|e| e.0 == txt(f, "gantt_escala")); let es = fixa.unwrap_or_else(|| ESCALAS.iter().find(|e| tw / r * e.1 >= e.2).unwrap_or(&ESCALAS[4])); if fixa.is_some() && rola { tw = tw.max(r / es.1 * es.2).min(20000.0) }
    let x = |d: f64| lw + (d - lo) / r * tw; let ha = if total.is_empty() { 0.0 } else { lh }; let cabe = if rola { ls.len() } else { (((h - hc - ha) / lh).max(0.0) as usize).min(ls.len()) }; let hh = if rola { h.max(hc + ls.len() as f64 * lh + ha + 2.0) } else { h }; let ww = if rola { lw + tw } else { w };
    // ---- fundo: dias sombreados, traços e hoje
    let _ = write!(o.s, r#"<svg x="0" y="0" width="{ww:.1}" height="{hh:.1}">"#); let _ = write!(o.s, r#"<svg x="{lw:.1}" y="0" width="{tw:.1}" height="{hh:.1}" viewBox="{lw:.1} 0 {tw:.1} {hh:.1}">"#); let (d0, d1) = (date(lo).date(), date(hi).date()); let pd = tw / r;
    let fer = dias(txt(f, "gantt_dias")); if pd >= 1.5 { let mut d = d0; let cs = cor("gantt_fds_cor", &mistura(&t.fundo, &t.texto, 0.07)); while d <= d1 { let fds = f["gantt_fds"] != false && d.weekday().num_days_from_monday() >= 5; if fds || fer.iter().any(|x| x.0 == d.day() && x.1 == d.month() && x.2.is_none_or(|a| a == d.year())) { o.r(x(sr(d)), hc, pd, hh - hc, &cs, if fds { r#"class="gt-fds""# } else { r#"class="gt-dia""# }) } d += Duration::days(1) } }
    let mut cab = Out { s: String::new() }; let mut d = alinha(d0, es.0); let mut ult = String::new(); let mut sup: Vec<(f64, String)> = vec![];
    while d <= d1 { let q = prox(d, es.0); let (a, b) = (x(sr(d)), x(sr(q))); o.l(a, hc, a, hh, &t.grade, ""); let r1 = match es.0 { "dia" => d.format("%d").to_string(), "semana" => d.format("%d/%m").to_string(), "mes" => MESES[d.month0() as usize].into(), "trimestre" => format!("T{}", d.month0() / 3 + 1), _ => d.year().to_string() }; let vis = a.max(lw); if larg(&r1, px) < b - vis + 8.0 { cab.t(vis + 3.0, hc - 6.0, &r1, px, &t.sub, "start", r#"class="gt-m""#) }
        let r2 = match es.0 { "dia" | "semana" => format!("{} {}", MESES[d.month0() as usize], d.year()), "ano" => String::new(), _ => d.year().to_string() }; if r2 != ult { if vis > lw + 1.0 { cab.l(vis, 2.0, vis, hc, &t.grade, "") } sup.push((vis, r2.clone())); ult = r2 } if q <= d { break } d = q }
    // um nome que não cabe antes do próximo fica de fora
    for i in 0..sup.len() { let (a, r) = &sup[i]; if larg(r, px) + 8.0 < sup.get(i + 1).map_or(f64::MAX, |x| x.0) - a { cab.t(a + 3.0, px + 4.0, r, px, &t.texto, "start", r#"class="gt-g" font-weight="600""#) } }
    // ---- barras
    let base = cor("cor", &t.cores[0]); let nv = ds.len(); let modo = txt(f, "gantt_prog"); let alt = n("gantt_barra", 62.0, 10.0, 100.0) / 100.0 * lh; let mut esq = Out { s: String::new() }; let transp = |niv: usize| if txt(f, "gantt_transp") == "nenhuma" { 0.0 } else { [0.0, 0.7, 0.8, 0.9, 1.0][niv.min(4)] };
    for (i, l) in ls.iter().enumerate().take(cabe) {
        let y = hc + i as f64 * lh; let m = format!(r#"class="m gt-l" data-i="{i}" data-s="0""#); let _ = write!(o.s, "<g {m}>"); o.r(lw, y, tw, lh, "#ffffff", r#"fill-opacity="0""#); let dica = { let q = |d: Option<f64>, k: f64| d.map(|d| V::Date(if d.fract() == 0.0 { d - k } else { d }).txt()); let mut s = l.nome.clone(); if let Some(a) = q(l.ini, 0.0) { s += &format!("\n{}: {a}", vals[0].nome) } if let Some(b) = q(l.fim, 1.0) { s += &format!("\n{}: {b}", i_fim.map_or("", |i| &vals[i].nome)) } if let Some(p) = l.prog { s += &format!("\nProgresso: {}", fmt::formatar(&V::Num(p), "0%")) } format!("<title>{}</title>", esc(&s)) }; o.s += &dica;
        if let Some(a) = l.ini { let yb = y + (lh - alt) / 2.0; match l.fim {
            None => { let (cx, cy, q) = (x(a), y + lh / 2.0, alt / 2.0); o.p(&format!("M{cx:.1} {:.1}L{:.1} {cy:.1}L{cx:.1} {:.1}L{:.1} {cy:.1}z", cy - q, cx + q, cy + q, cx - q), &format!(r#"class="gt-marco" fill="{}""#, cor("gantt_marco", &base))) }
            Some(b) => { let (x0, x1) = (x(a), x(b)); let bw = (x1 - x0).max(2.0); let op = 1.0 - transp(l.niv); let contorno = modo == "contorno" || op == 0.0; let fundo = if l.prog.is_some() && op > 0.4 { 0.4 } else { op }; if contorno { o.r(x0, yb, bw, alt, "none", &format!(r#"class="gt-b" rx="3" stroke="{base}""#)) } else { o.r(x0, yb, bw, alt, &base, &format!(r#"class="gt-b" rx="3" fill-opacity="{fundo:.2}""#)) }
                if let Some(p) = l.prog { let (hy, ha) = if modo.is_empty() { (yb + alt * 0.28, alt * 0.44) } else { (yb, alt) }; o.r(x0, hy, bw * p, ha, &cor("gantt_prog_cor", &base), r#"class="gt-p" rx="3""#) }
                let r = match txt(f, "gantt_rotulo") { "nome" => l.nome.clone(), "progresso" => l.prog.map(|p| fmt::formatar(&V::Num(p), "0%")).unwrap_or_default(), "datas" => format!("{} a {}", V::Date(a).txt(), V::Date(if b.fract() == 0.0 { b - 1.0 } else { b }).txt()), _ => String::new() }; if !r.is_empty() { if x0 + bw + larg(&r, px) + 6.0 < lw + tw || x0 - larg(&r, px) < lw { o.t(x0 + bw + 4.0, y + lh / 2.0 + px * 0.35, &r, px, &t.texto, "start", r#"class="gt-r""#) } else { o.t(x0 - 4.0, y + lh / 2.0 + px * 0.35, &r, px, &t.texto, "end", r#"class="gt-r""#) } } } } }
        o.s += "</g>"; let _ = write!(esq.s, "<g {m}>"); esq.r(0.0, y, lw, lh, "#ffffff", r#"fill-opacity="0""#); esq.s += &dica; let xi = 4.0 + l.niv as f64 * 14.0; let yy = y + lh / 2.0 + px * 0.35;
        if l.filhos { let (cx, cy) = (xi + 5.0, y + lh / 2.0); let _ = write!(esq.s, r#"<g class="gt-ab" data-k="{}" aria-expanded="{}">"#, esc(&json!(chaves[i]).to_string()), l.aberto); esq.r(xi - 2.0, y, 15.0, lh, "#ffffff", r#"fill-opacity="0""#); esq.p(&if l.aberto { format!("M{:.1} {:.1}l4 4l4 -4", cx - 4.0, cy - 2.0) } else { format!("M{:.1} {:.1}l4 4l-4 4", cx - 2.0, cy - 4.0) }, &format!(r#"fill="none" stroke="{}" stroke-width="1.5""#, t.sub)); esq.s += "</g>" }
        let xt = xi + if nv > 1 { 14.0 } else { 0.0 }; esq.t(xt, yy, &corta(&l.nome, px, cn - xt - 4.0), px, &t.texto, "start", if l.filhos { r#"class="gt-n" font-weight="600""# } else { r#"class="gt-n""# }); for (j, e) in l.ext.iter().enumerate() { esq.t(cn + (j + 1) as f64 * ce - 6.0, yy, &corta(e, px, ce - 10.0), px, &t.texto, "end", r#"class="gt-e""#) } esq.s += "</g>"; esq.l(0.0, y + lh, lw, y + lh, &t.grade, "");
    }
    if f["gantt_hoje"] == true { let a = x(sr(chrono::Local::now().date_naive())); if a >= lw && a <= lw + tw { o.l(a, hc, a, hh, &cor("gantt_hoje_cor", "#d13438"), r#"class="gt-hoje" stroke-width="1.5""#) } }
    o.s += "</svg>"; let faixa = |x: f64, y: f64, w: f64, h: f64| format!(r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" fill="{}"/>"#, t.fundo);
    if !total.is_empty() { let y = hc + cabe as f64 * lh; esq.t(4.0, y + lh / 2.0 + px * 0.35, "Total", px, &t.texto, "start", r#"font-weight="600""#); for (j, e) in total.iter().enumerate() { esq.t(cn + (j + 1) as f64 * ce - 6.0, y + lh / 2.0 + px * 0.35, &corta(e, px, ce - 10.0), px, &t.texto, "end", r#"class="gt-tot" font-weight="600""#) } }
    let _ = write!(o.s, r#"<g class="gt-esq">{}{}<line x1="{lw:.1}" y1="0" x2="{lw:.1}" y2="{hh:.1}" stroke="{}"/></g>"#, faixa(0.0, 0.0, lw, hh), esq.s, t.sub); let _ = write!(o.s, r#"<g class="gt-cab"><svg x="{lw:.1}" y="0" width="{tw:.1}" height="{hc:.1}" viewBox="{lw:.1} 0 {tw:.1} {hc:.1}">{}{}</svg></g>"#, faixa(lw, 0.0, tw, hc), cab.s);
    let mut ca = Out { s: faixa(0.0, 0.0, lw, hc) }; ca.t(4.0, hc - 6.0, &corta(&ds.last().map(|d| d.nome.clone()).unwrap_or_default(), px, cn - 8.0), px, &t.texto, "start", r#"font-weight="600""#); for (j, q) in vals[i_ext..].iter().enumerate() { ca.t(cn + (j + 1) as f64 * ce - 6.0, hc - 6.0, &corta(&q.nome, px, ce - 10.0), px, &t.texto, "end", r#"class="gt-ce" font-weight="600""#) } ca.l(0.0, hc, lw, hc, &t.sub, ""); let _ = write!(o.s, r#"<g class="gt-canto">{}</g>"#, ca.s); if cabe < ls.len() { o.t(w - 4.0, h - 4.0, &format!("+{} tarefas", ls.len() - cabe), 11.0, &t.sub, "end", "") } o.s += "</svg>";
    let dt = |x: Option<f64>, k: f64| x.map_or(Value::Null, |x| V::Date(if x.fract() == 0.0 { x - k } else { x }).js()); let dados = json!({"campos": ds.iter().map(|d| d.json.clone()).collect::<Vec<_>>(), "nomes": ds.iter().map(|d| d.nome.clone()).chain(vals.iter().map(|q| q.nome.clone())).collect::<Vec<_>>(), "escala": es.0, "cortado": cortado, "periodo": [V::Date(lo.ceil()).txt(), V::Date(hi.floor()).txt()], "total": total,
        "linhas": ls.iter().zip(&chaves).map(|(l, k)| json!({"nivel": l.niv, "nome": l.nome, "chave": k, "inicio": dt(l.ini, 0.0), "fim": dt(l.fim, 1.0), "progresso": l.prog, "marco": l.ini.is_some() && l.fim.is_none(), "extras": l.ext, "filhos": l.filhos, "aberto": l.aberto})).collect::<Vec<_>>()});
    Ok((o.s, ww, hh, dados))
}
