//! Texto com formatação e valores ligados aos dados, narrativa automática, botões e formas.
use super::{analise, consulta::{self, lista, Pedido}, dax::Ev, grafico::{cor_ok, esc, larg, Tema}, imagens, tabela::V};
use crate::txt;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use std::{collections::HashMap, fmt::Write};

// ---------- valores ----------
/// Resumo de um campo ao longo de um eixo: nomes e valores, na ordem do gráfico.
type Linha = (Vec<String>, Vec<Option<f64>>, Vec<Option<String>>, String, bool);
pub struct Vivos<'a> { ev: &'a Ev<'a>, fora: Vec<&'a [Value]>, ja: HashMap<String, Linha> }
impl<'a> Vivos<'a> {
    pub fn novo(ev: &'a Ev<'a>, fora: Vec<&'a [Value]>) -> Self { Vivos { ev, fora, ja: HashMap::new() } }
    fn linha(&mut self, x: &Value) -> Result<&Linha> {
        let k = json!([x["campo"], x["eixo"], x["filtros"]]).to_string(); if !self.ja.contains_key(&k) {
            let d = consulta::dim(self.ev.m, &x["eixo"])?; let c = &self.ev.m.tabs[d.c.0].cols[d.c.1]; let dt = c.e_data() || c.auto_de.is_some();
            let v = json!({"tipo": if dt { "linha" } else { "barras" }, "campos": {"eixo": [x["eixo"]], "valores": [x["campo"]]}, "filtros": lista(x, "filtros"), "formato": {"max_categorias": 30000}});
            let g = consulta::grafico(self.ev, &Pedido { visual: &v, fora: self.fora.clone(), destacar: &[], nivel: 0, expandir: true, caminho: &[] })?; let s = g.series.first().ok_or_else(|| anyhow!("sem dados"))?; self.ja.insert(k.clone(), (g.cats.clone(), s.val.clone(), s.textos(), s.fmt.clone(), dt));
        }
        Ok(&self.ja[&k])
    }
    /// Texto de um valor: `{campo, formato?, filtros?, eixo?, pega?}`. Sem `pega`, é o total do campo.
    pub fn texto(&mut self, x: &Value) -> Result<String> {
        let pega = txt(x, "pega"); let fm = txt(x, "formato").to_owned();
        if matches!(pega, "" | "valor") { let r = consulta::cartao(self.ev, &Pedido { visual: &json!({"campos": {"valores": [x["campo"]]}, "filtros": lista(x, "filtros")}), fora: self.fora.clone(), destacar: &[], nivel: 0, expandir: false, caminho: &[] })?; let (_, v, t) = &r[0]; return Ok(if v.vazio() { "(Em branco)".into() } else if fm.is_empty() { t.clone() } else { consulta::padrao(v, &fm) }) }
        let (cats, vals, txs, f, _) = self.linha(x)?; let mut l: Vec<(usize, f64)> = vals.iter().enumerate().filter_map(|(i, v)| Some((i, (*v)?))).collect(); if l.is_empty() { return Ok("(Em branco)".into()) }
        let v = |i: usize| if fm.is_empty() { txs[i].clone().unwrap_or_default() } else { consulta::padrao(&V::Num(vals[i].unwrap_or(0.0)), &fm) }; let (pri, ult) = (l[0], l[l.len() - 1]); let soma: f64 = l.iter().map(|x| x.1).sum(); let pct = |x: f64| consulta::padrao(&V::Num(x), if fm.is_empty() { "0.0%" } else { &fm });
        Ok(match pega {
            "primeiro" => v(pri.0), "primeiro_nome" => cats[pri.0].clone(), "ultimo" => v(ult.0), "ultimo_nome" => cats[ult.0].clone(), "quantos" => l.len().to_string(),
            "media" => consulta::padrao(&V::Num(soma / l.len() as f64), if fm.is_empty() { f } else { &fm }),
            "variacao" => if pri.1 == 0.0 { "sem base para comparar".into() } else { pct(((ult.1 - pri.1) / pri.1).abs()) }, "sentido" => if ult.1 > pri.1 { "aumentou" } else if ult.1 < pri.1 { "caiu" } else { "ficou igual" }.into(),
            _ => { l.sort_by(|a, b| b.1.total_cmp(&a.1)); let k = match pega.split('_').next().unwrap_or("") { "max" | "parte" => l[0], "min" => l[l.len() - 1], "seg" => *l.get(1).unwrap_or(&l[0]), o => bail!("cálculo desconhecido no valor: {o}") }; if pega.ends_with("_nome") { cats[k.0].clone() } else if pega == "parte_max" { if soma == 0.0 { pct(0.0) } else { pct(k.1 / soma) } } else { v(k.0) } }
        })
    }
}
/// Textos de todos os valores de uma caixa. Erro num valor aparece no lugar dele, sem derrubar o resto.
fn vivos(ev: &Ev, v: &Value, fora: &[&[Value]]) -> HashMap<String, String> { let mut q = Vivos::novo(ev, fora.to_vec()); lista(v, "valores").iter().map(|x| (txt(x, "id").to_owned(), q.texto(x).unwrap_or_else(|e| format!("[{e}]")))).collect() }

// ---------- texto com formatação ----------
/// Parágrafos `{al, lista, r: [trechos]}`; trecho `{t, n, i, s, x, sup, sub, cor, fundo, px, f, link, v}`.
fn paragrafos(v: &Value, chave: &str) -> Vec<Value> { if let Some(l) = v["rico"].as_array().filter(|l| !l.is_empty() && chave == "texto") { return l.clone() } txt(v, chave).lines().map(|l| json!({"r": [{"t": l}]})).collect() }
struct Base<'a> { px: f64, cor: &'a str, fonte: &'a str, neg: bool, ita: bool, sub: bool, al: &'a str }
fn fonte_ok(f: &str) -> Option<&str> { (!f.is_empty() && f.len() < 60 && f.chars().all(|c| c.is_alphanumeric() || " ,-_".contains(c))).then_some(f) }
/// Quebra em linhas da largura pedida. Devolve o SVG e a altura usada.
fn compoe(ps: &[Value], b: &Base, vs: &HashMap<String, String>, w: f64, link: &str) -> (String, f64) {
    let mut o = String::new(); let mut y = 0.0; let mut num = 0;
    for p in ps {
        let rs = lista(p, "r"); let li = txt(p, "lista"); num = if li == "num" { num + 1 } else { 0 }; let rec = if li.is_empty() { 0.0 } else { b.px * 1.6 }; let px = |r: &Value| r["px"].as_f64().unwrap_or(b.px).clamp(4.0, 400.0); let md = |r: &Value, s: &str| larg(s, px(r) * if r["sup"] == true || r["sub"] == true { 0.65 } else { 1.0 }) * if r["n"].as_bool().unwrap_or(b.neg) { 1.06 } else { 1.0 };
        // palavras: pedaços de trechos vizinhos sem espaço no meio não se separam
        let ts: Vec<String> = rs.iter().map(|r| if txt(r, "v").is_empty() { txt(r, "t").to_owned() } else { vs.get(txt(r, "v")).cloned().unwrap_or_default() }).collect(); let mut pal: Vec<Vec<(usize, &str)>> = vec![vec![]]; for (i, t) in ts.iter().enumerate() { for q in t.split_inclusive(' ') { if let Some(z) = pal.last_mut() { z.push((i, q)) } if q.ends_with(' ') { pal.push(vec![]) } } }
        let mut ls: Vec<Vec<(usize, String)>> = vec![vec![]]; let mut x = 0.0; for a in pal { if a.is_empty() { continue } let q: f64 = a.iter().map(|(i, s)| md(&rs[*i], s.trim_end())).sum(); if x > 0.0 && x + q > w - rec { ls.push(vec![]); x = 0.0 } let Some(z) = ls.last_mut() else { continue }; for (i, s) in a { x += md(&rs[i], s); if let Some(u) = z.last_mut().filter(|u| u.0 == i) { u.1 += s } else { z.push((i, s.into())) } } }
        for (n, l) in ls.iter().enumerate() {
            let alt = l.iter().map(|(i, _)| px(&rs[*i])).fold(if l.is_empty() { b.px } else { 0.0 }, f64::max); y += alt * 1.05; let tl: f64 = l.iter().map(|(i, s)| md(&rs[*i], s)).sum(); let al = if txt(p, "al").is_empty() { b.al } else { txt(p, "al") }; let (x, an) = match al { "centro" => ((w + rec) / 2.0, "middle"), "direita" => (w, "end"), _ => (rec, "start") }; let ini = match an { "middle" => x - tl / 2.0, "end" => x - tl, _ => x };
            if n == 0 && !li.is_empty() { let _ = write!(o, r#"<text x="{:.1}" y="{y:.1}" font-size="{}" fill="{}" text-anchor="end">{}</text>"#, ini - b.px * 0.4, b.px, b.cor, if li == "num" { format!("{num}.") } else { "•".into() }); }
            let mut fx = ini; for (i, s) in l { let m = md(&rs[*i], s); if let Some(c) = cor_ok(txt(&rs[*i], "fundo")) { let _ = write!(o, r#"<rect x="{fx:.1}" y="{:.1}" width="{m:.1}" height="{:.1}" fill="{c}"/>"#, y - alt * 0.9, alt * 1.2); } fx += m; }
            let _ = write!(o, r#"<text x="{x:.1}" y="{y:.1}" text-anchor="{an}" xml:space="preserve">"#); let mut sobe = 0.0;
            for (i, s) in l {
                let r = &rs[*i]; let q = px(r); let (z, dy) = if r["sup"] == true { (q * 0.65, -q * 0.35) } else if r["sub"] == true { (q * 0.65, q * 0.18) } else { (q, 0.0) }; let lk = txt(r, "link"); let c = cor_ok(txt(r, "cor")).unwrap_or(if lk.is_empty() { b.cor } else { link }); let mut dec = vec![]; if r["s"].as_bool().unwrap_or(b.sub || !lk.is_empty()) { dec.push("underline") } if r["x"] == true { dec.push("line-through") }
                let _ = write!(o, r#"<tspan font-size="{z:.1}" fill="{c}"{}{}{}{}{}{}>{}</tspan>"#, if dy != sobe { format!(r#" dy="{:.1}""#, dy - sobe) } else { String::new() }, if r["n"].as_bool().unwrap_or(b.neg) { r#" font-weight="600""# } else { "" }, if r["i"].as_bool().unwrap_or(b.ita) { r#" font-style="italic""# } else { "" }, if dec.is_empty() { String::new() } else { format!(r#" text-decoration="{}""#, dec.join(" ")) }, fonte_ok(txt(r, "f")).or(fonte_ok(b.fonte)).map(|f| format!(r#" font-family="{f}""#)).unwrap_or_default(), if lk.is_empty() { if txt(r, "v").is_empty() { String::new() } else { format!(r#" class="vv" data-v="{}""#, esc(txt(r, "v"))) } } else { format!(r#" class="lk" data-lk="{}""#, esc(lk)) }, esc(s)); sobe = dy;
            }
            o += "</text>"; y += alt * 0.35;
        }
    }
    (o, y)
}
fn base<'a>(f: &'a Value, cor: &'a str, px: f64) -> Base<'a> { Base { px: f["tamanho"].as_f64().unwrap_or(px).clamp(4.0, 400.0), cor: cor_ok(txt(f, "cor_texto")).unwrap_or(cor), fonte: txt(f, "fonte"), neg: f["negrito"] == true, ita: f["italico"] == true, sub: f["sublinhado"] == true, al: txt(f, "alinhar") } }
pub fn caixa(ev: &Ev, v: &Value, fora: &[&[Value]], w: f64, h: f64, rola: bool, t: &Tema) -> (String, f64, Value) {
    let vs = vivos(ev, v, fora); let f = &v["formato"]; let b = base(f, &t.texto, 14.0); let (s, a) = compoe(&paragrafos(v, "texto"), &b, &vs, (w - 8.0).max(10.0), &t.cores[0]); let dy = match txt(f, "alinhar_v") { "meio" => ((h - a) / 2.0).max(0.0), "base" => (h - a).max(0.0), _ => 0.0 };
    (format!(r#"<g transform="translate(4,{dy:.1})">{s}</g>"#), if rola && a > h { a + 4.0 } else { h }, json!({"valores": vs}))
}

// ---------- narrativa automática ----------
struct Escreve { r: Vec<Value>, vs: Vec<Value>, fs: Value }
impl Escreve {
    fn t(&mut self, s: &str) { self.r.push(json!({"t": s})) }
    fn v(&mut self, nome: &str, campo: &Value, eixo: Option<&Value>, pega: &str) { let id = format!("n{}", self.vs.len() + 1); let mut x = json!({"id": id, "nome": nome, "campo": campo}); if let Some(e) = eixo { x["eixo"] = e.clone(); x["pega"] = json!(pega) } if self.fs.as_array().is_some_and(|l| !l.is_empty()) { x["filtros"] = self.fs.clone() } self.vs.push(x); self.r.push(json!({"v": id, "n": true})) }
}
/// Frases de um visual com os números ligados aos dados: tendência no tempo, maior, menor e participação.
pub fn resumo(ev: &Ev, v: &Value, titulo: &str, n0: usize) -> Option<(Vec<Value>, Vec<Value>)> {
    let c = &v["campos"]; let mut fs = lista(v, "filtros").to_vec(); if v["filtro"].is_object() { fs.push(v["filtro"].clone()) } let mut va: Vec<Value> = [lista(c, "valores"), lista(c, "linhas2")].concat(); let mut ei = [lista(c, "eixo"), lista(c, "linhas"), lista(c, "categorias"), lista(c, "explicar")].concat().first().cloned(); if va.is_empty() { va = lista(c, "analisar").to_vec() }
    if matches!(txt(v, "tipo"), "tabela" | "cartao_linhas") { let (a, b): (Vec<_>, Vec<_>) = va.into_iter().partition(|f| consulta::e_dim(ev.m, f).unwrap_or(false)); ei = a.first().cloned(); va = b }
    va.retain(|f| consulta::valor(ev.m, f).is_ok() && f["oculto"] != true); if va.is_empty() { return None } let mut e = Escreve { r: vec![], vs: vec![Value::Null; n0], fs: json!(fs) };
    let ei = ei.filter(|e| consulta::dim(ev.m, e).is_ok()); if !titulo.is_empty() && ei.is_some() { e.r.push(json!({"t": format!("{titulo}. "), "n": true})) }
    for (i, f) in va.iter().take(3).enumerate() {
        let nome = consulta::valor(ev.m, f).ok()?.nome; if i > 0 { e.t(" ") } let f = &{ let mut f = f.clone(); if let Some(o) = f.as_object_mut() { o.remove("mostrar_como"); } f };
        let Some(x) = &ei else { e.t(&format!("{nome}: ")); e.v(&nome, f, None, ""); e.t("."); continue }; let mut q = Vivos::novo(ev, vec![]); let l = q.linha(&json!({"campo": f, "eixo": x, "filtros": fs})).ok()?; let (n, dt) = (l.1.iter().flatten().count(), l.4); let en = consulta::dim(ev.m, x).ok()?.nome; let x = Some(x);
        if n == 0 { continue } if n == 1 { e.v(&format!("Único em {en}"), f, x, "max_nome"); e.t(&format!(" tem {nome} de ")); e.v(&nome, f, x, "max"); e.t("."); continue }
        if dt { e.t(&format!("{nome} ")); e.v("Direção", f, x, "sentido"); e.t(" "); e.v("Variação", f, x, "variacao"); e.t(" de "); e.v("Início do período", f, x, "primeiro_nome"); e.t(" a "); e.v("Fim do período", f, x, "ultimo_nome"); e.t(", de "); e.v("Primeiro valor", f, x, "primeiro"); e.t(" para "); e.v("Último valor", f, x, "ultimo"); e.t(". O maior valor foi "); e.v("Maior valor", f, x, "max"); e.t(", em "); e.v("Quando foi o maior", f, x, "max_nome"); e.t(", e o menor foi "); e.v("Menor valor", f, x, "min"); e.t(", em "); e.v("Quando foi o menor", f, x, "min_nome"); e.t(".") }
        else { e.v(&format!("Maior em {en}"), f, x, "max_nome"); e.t(&format!(" tem o maior valor de {nome}, com ")); e.v("Maior valor", f, x, "max"); e.t(" ("); e.v("Parte do total", f, x, "parte_max"); e.t(" do total)"); if n > 2 { e.t(", seguido de "); e.v("Segundo lugar", f, x, "seg_nome"); e.t(", com "); e.v("Segundo valor", f, x, "seg"); } e.t(". O menor é "); e.v(&format!("Menor em {en}"), f, x, "min_nome"); e.t(", com "); e.v("Menor valor", f, x, "min"); e.t(".") }
    }
    if let Some(g) = lista(c, "legenda").first().filter(|g| consulta::dim(ev.m, g).is_ok()) { let en = consulta::dim(ev.m, g).ok()?.nome; e.t(&format!(" Em {en}, o destaque é ")); e.v(&format!("Maior em {en}"), &va[0], Some(g), "max_nome"); e.t(", com "); e.v("Valor do destaque", &va[0], Some(g), "max"); e.t(".") }
    e.vs.drain(..n0); Some((vec![json!({"r": e.r})], e.vs))
}

// ---------- formas ----------
#[cfg(test)]
pub const FORMAS: &[&str] = &["retangulo", "arredondado", "pilula", "aba", "cortado", "cortado2", "elipse", "triangulo", "triangulo_ret", "losango", "paralelogramo", "trapezio", "pentagono", "hexagono", "octogono", "seta_dir", "seta_esq", "seta_cima", "seta_baixo", "seta_dupla", "divisa", "etiqueta", "estrela", "estrela4", "cruz", "coracao", "balao", "arco", "linha", "linha_v"];
/// Contorno de uma forma na caixa (x, y, w, h). `k` é o ajuste de 0 a 1: canto, ponta ou inclinação.
pub fn contorno(nome: &str, x: f64, y: f64, w: f64, h: f64, k: Option<f64>) -> String {
    let m = w.min(h); let q = |d: f64| k.unwrap_or(d).clamp(0.0, 1.0); let pt = |l: &[(f64, f64)]| format!("M{}z", l.iter().map(|(a, b)| format!("{:.1} {:.1}", x + a * w, y + b * h)).collect::<Vec<_>>().join("L")); let reg = |n: usize, g: f64| pt(&(0..n).map(|i| { let a = std::f64::consts::TAU * i as f64 / n as f64 + g; (0.5 + 0.5 * a.sin(), 0.5 - 0.5 * a.cos()) }).collect::<Vec<_>>());
    let estrela = |n: usize, r: f64| pt(&(0..2 * n).map(|i| { let a = std::f64::consts::PI * i as f64 / n as f64; let z = if i % 2 == 0 { 0.5 } else { 0.5 * r }; (0.5 + z * a.sin(), 0.5 - z * a.cos()) }).collect::<Vec<_>>());
    let canto = |a: f64, b: f64| { let (x2, y2) = (x + w, y + h); let mut s = format!("M{:.1} {y:.1}H{:.1}A{a:.1} {a:.1} 0 0 1 {x2:.1} {:.1}V{:.1}", x + a, x2 - a, y + a, y2 - b); s += &if b > 0.0 { format!("A{b:.1} {b:.1} 0 0 1 {:.1} {y2:.1}H{:.1}A{b:.1} {b:.1} 0 0 1 {x:.1} {:.1}", x2 - b, x + b, y2 - b) } else { format!("H{x:.1}") }; s + &format!("V{:.1}A{a:.1} {a:.1} 0 0 1 {:.1} {y:.1}z", y + a, x + a) };
    let seta = |t: f64| { let c = (1.0 - (h * t.max(0.2) / w.max(1.0)).min(0.6)).max(0.3); [(0.0, 0.25), (c, 0.25), (c, 0.0), (1.0, 0.5), (c, 1.0), (c, 0.75), (0.0, 0.75)] }; let em_pe = |t: f64| { let c = (w * t.max(0.2) / h.max(1.0)).min(0.6); [(0.25, 1.0), (0.25, c), (0.0, c), (0.5, 0.0), (1.0, c), (0.75, c), (0.75, 1.0)] };
    match nome {
        "arredondado" => { let r = k.map_or(12.0f64.min(m / 2.0), |k| k.clamp(0.0, 1.0) * m / 2.0); canto(r, r) } "pilula" => canto(m / 2.0, m / 2.0), "aba" => canto(q(0.4) * m / 2.0, 0.0),
        "cortado" => { let c = q(0.3) * m; format!("M{x:.1} {y:.1}H{:.1}L{:.1} {:.1}V{:.1}H{x:.1}z", x + w - c, x + w, y + c, y + h) } "cortado2" => { let c = q(0.3) * m; format!("M{:.1} {y:.1}H{:.1}L{:.1} {:.1}V{:.1}H{x:.1}V{:.1}z", x + c, x + w - c, x + w, y + c, y + h, y + c) }
        "elipse" => format!("M{x:.1} {:.1}a{:.1} {:.1} 0 1 1 {w:.1} 0a{:.1} {:.1} 0 1 1 {:.1} 0z", y + h / 2.0, w / 2.0, h / 2.0, w / 2.0, h / 2.0, -w),
        "triangulo" => { let a = q(0.5); pt(&[(a, 0.0), (1.0, 1.0), (0.0, 1.0)]) } "triangulo_ret" => pt(&[(0.0, 0.0), (1.0, 1.0), (0.0, 1.0)]), "losango" => pt(&[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)]),
        "paralelogramo" => { let a = q(0.25); pt(&[(a, 0.0), (1.0, 0.0), (1.0 - a, 1.0), (0.0, 1.0)]) } "trapezio" => { let a = q(0.4) / 2.0; pt(&[(a, 0.0), (1.0 - a, 0.0), (1.0, 1.0), (0.0, 1.0)]) }
        "pentagono" => reg(5, 0.0), "hexagono" => { let a = q(0.25) / 1.0; pt(&[(a, 0.0), (1.0 - a, 0.0), (1.0, 0.5), (1.0 - a, 1.0), (a, 1.0), (0.0, 0.5)]) } "octogono" => { let a = q(0.29); pt(&[(a, 0.0), (1.0 - a, 0.0), (1.0, a), (1.0, 1.0 - a), (1.0 - a, 1.0), (a, 1.0), (0.0, 1.0 - a), (0.0, a)]) }
        "seta_dir" => pt(&seta(q(0.7))), "seta_esq" => pt(&seta(q(0.7)).map(|p| (1.0 - p.0, p.1))), "seta_cima" => pt(&em_pe(q(0.7))), "seta_baixo" => pt(&em_pe(q(0.7)).map(|p| (p.0, 1.0 - p.1))),
        "seta_dupla" => { let c = (h * q(0.6).max(0.2) / w.max(1.0)).min(0.45); pt(&[(0.0, 0.5), (c, 0.0), (c, 0.25), (1.0 - c, 0.25), (1.0 - c, 0.0), (1.0, 0.5), (1.0 - c, 1.0), (1.0 - c, 0.75), (c, 0.75), (c, 1.0)]) }
        "divisa" => { let c = (h * q(0.4) / w.max(1.0)).min(0.9); pt(&[(0.0, 0.0), (1.0 - c, 0.0), (1.0, 0.5), (1.0 - c, 1.0), (0.0, 1.0), (c, 0.5)]) } "etiqueta" => { let c = (h * q(0.4) / w.max(1.0)).min(0.9); pt(&[(0.0, 0.0), (1.0 - c, 0.0), (1.0, 0.5), (1.0 - c, 1.0), (0.0, 1.0)]) }
        "estrela" => estrela(5, q(0.45)), "estrela4" => estrela(4, q(0.4)), "cruz" => { let a = q(0.33); pt(&[(a, 0.0), (1.0 - a, 0.0), (1.0 - a, a), (1.0, a), (1.0, 1.0 - a), (1.0 - a, 1.0 - a), (1.0 - a, 1.0), (a, 1.0), (a, 1.0 - a), (0.0, 1.0 - a), (0.0, a), (a, a)]) }
        "coracao" => { let p = |a: f64, b: f64| format!("{:.1} {:.1}", x + a * w, y + b * h); format!("M{}C{} {} {}C{} {} {}C{} {} {}C{} {} {}z", p(0.5, 0.25), p(0.5, 0.0), p(0.0, 0.0), p(0.0, 0.35), p(0.0, 0.6), p(0.3, 0.8), p(0.5, 1.0), p(0.7, 0.8), p(1.0, 0.6), p(1.0, 0.35), p(1.0, 0.0), p(0.5, 0.0), p(0.5, 0.25)) }
        "balao" => { let (r, b) = ((m * 0.15).min(12.0), y + h * 0.78); let x2 = x + w; format!("M{:.1} {y:.1}H{:.1}A{r:.1} {r:.1} 0 0 1 {x2:.1} {:.1}V{:.1}A{r:.1} {r:.1} 0 0 1 {:.1} {b:.1}H{:.1}L{:.1} {:.1}L{:.1} {b:.1}H{:.1}A{r:.1} {r:.1} 0 0 1 {x:.1} {:.1}V{:.1}A{r:.1} {r:.1} 0 0 1 {:.1} {y:.1}z", x + r, x2 - r, y + r, b - r, x2 - r, x + w * 0.42, x + w * 0.2, y + h, x + w * 0.22, x + r, b - r, y + r, x + r) }
        "arco" => format!("M{x:.1} {:.1}A{:.1} {h:.1} 0 0 1 {:.1} {:.1}z", y + h, w / 2.0, x + w, y + h), "linha" => format!("M{x:.1} {0:.1}H{1:.1}", y + h / 2.0, x + w), "linha_v" => format!("M{0:.1} {y:.1}V{1:.1}", x + w / 2.0, y + h), _ => pt(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
    }
}
/// Ícones de traço num quadro de 24.
fn icone(n: &str) -> Option<&'static str> { Some(match n { "seta_dir" => "M4 12h16M14 6l6 6-6 6", "seta_esq" | "voltar" => "M20 12H4M10 6l-6 6 6 6", "info" => "M12 3a9 9 0 1 0 .01 0M12 11v6M12 7.5v.1", "ajuda" => "M12 3a9 9 0 1 0 .01 0M9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.7.4-1 .8-1 1.7M12 17v.1", "marcador" => "M7 3h10v18l-5-4-5 4z", "redefinir" => "M5 12a7 7 0 1 1 2 5M5 6v5h5", "pergunta" => "M4 5h16v11h-9l-4 4v-4H4z", "filtro" => "M4 6h16M7 12h10M10 18h4", "limpar" => "M6 6l12 12M18 6L6 18", "inicio" => "M4 11l8-7 8 7v9h-5v-6H9v6H4z", "detalhar" => "M12 4v12M7 11l5 5 5-5M5 20h14", "aplicar" => "M5 12l5 5 9-10", "fluxo" => "M5 4h6v5H5zM13 15h6v5h-6zM8 9v3h8v3", "link" => "M10 14l4-4M8 11l-2 2a3.5 3.5 0 0 0 5 5l2-2M16 13l2-2a3.5 3.5 0 0 0-5-5l-2 2", _ => return None }) }
/// Botão ou forma num estado. As opções do estado valem por cima das comuns.
pub fn elemento(ev: &Ev, v: &Value, fora: &[&[Value]], estado: &str, w: f64, h: f64, t: &Tema) -> String {
    let bt = txt(v, "tipo") != "forma"; let mut v2; let v = if let Some(e) = v["formato"]["estados"][estado].as_object() { v2 = v.clone(); for (k, x) in e { if x.is_null() { continue } if k == "texto" { v2["texto"] = x.clone(); v2["rico"] = Value::Null } else { v2["formato"][k] = x.clone() } } &v2 } else { v };
    let f = &v["formato"]; let n = |k: &str, d: f64, a: f64, b: f64| f[k].as_f64().unwrap_or(d).clamp(a, b); let fm = match txt(f, "forma") { "" if bt => "arredondado", x => x }; let lin = fm.starts_with("linha"); let lg = n("linha_larg", if lin { 2.0 } else { 0.0 }, 0.0, 60.0); let k = f["ajuste"].as_f64().map(|x| x / 100.0).or((bt && txt(f, "forma").is_empty()).then(|| 8.0 / w.min(h).max(8.0)));
    let enche = cor_ok(txt(f, "cor")).unwrap_or(&t.cores[0]).to_owned(); let op = 1.0 - n("fill_transp", 0.0, 0.0, 100.0) / 100.0; let tr = cor_ok(txt(f, "linha_cor")).unwrap_or(if lin { &enche } else { &t.texto }).to_owned(); let d = contorno(fm, lg / 2.0, lg / 2.0, (w - lg).max(1.0), (h - lg).max(1.0), k); let mut o = String::new();
    let _ = write!(o, r#"<path class="el-f" d="{d}" fill="{}" fill-opacity="{op:.2}" stroke="{}" stroke-width="{lg}" stroke-opacity="{:.2}" stroke-linejoin="round"{}/>"#, if lin { "none" } else { &enche }, if lg > 0.0 { &tr } else { "none" }, 1.0 - n("linha_transp", 0.0, 0.0, 100.0) / 100.0, match txt(f, "linha_estilo") { "tracejada" => format!(r#" stroke-dasharray="{} {}""#, lg * 4.0, lg * 3.0), "pontilhada" => format!(r#" stroke-dasharray="{lg} {}""#, lg * 1.6), _ => String::new() });
    if let Some(u) = f["fundo_img"].as_str().filter(|u| !u.is_empty()) { let id = format!("r{}{estado}", txt(v, "id").chars().filter(char::is_ascii_alphanumeric).collect::<String>()); let _ = write!(o, r#"<clipPath id="{id}"><path d="{d}"/></clipPath><g clip-path="url(#{id})">{}</g>"#, imagens::desenha(u, imagens::Caixa { x: 0.0, y: 0.0, w, h }, if txt(f, "fundo_modo").is_empty() { "preencher" } else { txt(f, "fundo_modo") }, "")); }
    // ícone e texto dividem a área de dentro
    let mg = n("margem_in", 6.0, 0.0, 200.0); let (mut x, mut y, mut iw, mut ih) = (mg, mg.min(h / 4.0), (w - 2.0 * mg).max(4.0), (h - 2.0 * mg.min(h / 4.0)).max(4.0)); let cort = if bt { "#ffffff" } else { super::grafico::sobre(&enche) }.to_owned(); let mut b = base(f, &cort, 14.0); if f["negrito"].is_null() && bt { b.neg = true } if b.al.is_empty() { b.al = "centro" }
    let tem = !txt(v, "texto").is_empty() || !lista(v, "rico").is_empty(); let ic = txt(f, "icone"); if !matches!(ic, "" | "nenhum") { let z = n("icone_px", 20.0, 4.0, 400.0).min(iw).min(ih); let pos = if !tem { "centro" } else if txt(f, "icone_pos").is_empty() { "esquerda" } else { txt(f, "icone_pos") }; let (ax, ay) = match pos { "direita" => (x + iw - z, y + (ih - z) / 2.0), "cima" => (x + (iw - z) / 2.0, y), "baixo" => (x + (iw - z) / 2.0, y + ih - z), "centro" => (x + (iw - z) / 2.0, y + (ih - z) / 2.0), _ => (x, y + (ih - z) / 2.0) }; match pos { "esquerda" => { x += z + 6.0; iw -= z + 6.0 } "direita" => iw -= z + 6.0, "cima" => { y += z + 4.0; ih -= z + 4.0 } "baixo" => ih -= z + 4.0, _ => {} }
        if ic == "proprio" { o += &imagens::desenha(txt(f, "icone_img"), imagens::Caixa { x: ax, y: ay, w: z, h: z }, txt(f, "icone_modo"), "") } else if let Some(p) = icone(ic) { let e = z / 24.0; let _ = write!(o, r#"<path class="el-i" d="{p}" transform="translate({ax:.1},{ay:.1}) scale({e:.3})" fill="none" stroke="{}" stroke-width="{:.2}" stroke-linecap="round" stroke-linejoin="round"/>"#, cor_ok(txt(f, "icone_cor")).unwrap_or(b.cor), n("icone_traco", 1.6, 0.2, 10.0) / e); } }
    if tem { let (s, a) = compoe(&paragrafos(v, "texto"), &b, &vivos(ev, v, fora), iw.max(8.0), if bt { b.cor } else { &t.cores[0] }); let dy = match txt(f, "alinhar_v") { "topo" => 0.0, "base" => ih - a, _ => (ih - a) / 2.0 }; let g = n("giro_texto", 0.0, -360.0, 360.0); let _ = write!(o, r#"<g transform="translate({x:.1},{:.1}){}">{s}</g>"#, y + dy, if g != 0.0 { format!(" rotate({g} {:.1} {:.1})", iw / 2.0, a / 2.0) } else { String::new() }); }
    let g = n("giro", 0.0, -360.0, 360.0); if g != 0.0 { o = format!(r#"<g transform="rotate({g} {:.1} {:.1})">{o}</g>"#, w / 2.0, h / 2.0) } o
}
pub fn estados(ev: &Ev, v: &Value, fora: &[&[Value]], w: f64, h: f64, t: &Tema) -> Value { json!(v["formato"]["estados"].as_object().into_iter().flatten().filter(|(k, x)| ["passar", "pressionado", "desabilitado", "carregando"].contains(&&***k) && x.as_object().is_some_and(|x| !x.is_empty())).map(|(k, _)| (k.clone(), json!(elemento(ev, v, fora, k, w, h, t)))).collect::<serde_json::Map<_, _>>()) }

// ---------- explicação de anomalia ----------
/// Procura, campo por campo, o item que mais responde pela distância entre o valor e o esperado.
pub fn explica(ev: &Ev, v: &Value, fora: Vec<&[Value]>, i: usize, campos: &[Value]) -> Result<Value> {
    let ei = lista(&v["campos"], "eixo"); let va = lista(&v["campos"], "valores"); let (Some(ex), Some(f)) = (ei.last(), va.first()) else { bail!("a explicação precisa de eixo e valor") }; let sens = v["formato"]["anomalias"]["sensibilidade"].as_f64().unwrap_or(70.0); let roda = |lg: Option<&Value>| { let mut c = json!({"eixo": ei, "valores": [f]}); if let Some(l) = lg { c["legenda"] = json!([l]) } let q = json!({"tipo": "linha", "campos": c, "filtros": lista(v, "filtros"), "ordem": v["ordem"], "formato": {"max_series": 60, "max_categorias": v["formato"]["max_categorias"]}}); consulta::grafico(ev, &Pedido { visual: &q, fora: fora.clone(), destacar: &[], nivel: ei.len() - 1, expandir: true, caminho: &[] }) };
    let d = roda(None)?; let s = d.series.first().ok_or_else(|| anyhow!("sem dados"))?; let an = analise::anomalias(&s.val, sens).get(i).copied().flatten().ok_or_else(|| anyhow!("não há anomalia neste ponto"))?; let x = s.val[i].unwrap_or(0.0); let dif = x - an.0; let tx = |n: f64| consulta::padrao(&V::Num(n), if s.fmt.is_empty() && n.fract() != 0.0 { "#,##0.00" } else { &s.fmt });
    let ed = consulta::dim(ev.m, ex)?.c; let cs: Vec<Value> = if campos.is_empty() { ev.m.tabs.iter().enumerate().filter(|t| !t.1.oculta).flat_map(|(ti, t)| t.cols.iter().enumerate().filter(move |(ci, c)| (ti, *ci) != ed && !c.oculta && !c.e_data() && c.auto_de.is_none() && !c.numerica() && (2..=50).contains(&c.dict.len())).map(|(_, c)| json!({"tabela": t.nome, "coluna": c.nome}))).take(25).collect() } else { campos.to_vec() }; let mut o = vec![];
    for c in &cs { let Ok(g) = roda(Some(c)) else { if campos.is_empty() { continue } else { return Err(roda(Some(c)).err().unwrap_or_else(|| anyhow!("campo inválido"))) } }; if g.cats.len() != d.cats.len() || g.series.len() < 2 { continue } let q: Vec<(usize, f64, f64)> = g.series.iter().enumerate().filter_map(|(j, s)| { let z: Vec<Option<f64>> = s.val.iter().map(|v| Some(v.unwrap_or(0.0))).collect(); let e = analise::anomalias(&z, sens).get(i).copied().flatten()?.0; Some((j, z[i].unwrap_or(0.0), e)) }).collect(); let Some(m) = q.iter().max_by(|a, b| ((a.1 - a.2) / dif).total_cmp(&((b.1 - b.2) / dif))) else { continue };
        // campo sem ligação com os dados repete o total em todos os itens
        if g.series.iter().all(|z| z.val.get(i) == s.val.get(i)) { continue } let p = ((m.1 - m.2) / dif).clamp(0.0, 1.0); if p < 0.05 { continue } let z = &g.series[m.0]; o.push(json!({"campo": c, "nome": g.legenda.as_ref().and_then(|l| consulta::dim(ev.m, l).ok()).map(|d| d.nome), "item": z.nome, "chave": z.chave, "forca": p, "valor": tx(m.1), "esperado": tx(m.2), "serie": z.val})) }
    o.sort_by(|a, b| b["forca"].as_f64().unwrap_or(0.0).total_cmp(&a["forca"].as_f64().unwrap_or(0.0))); o.truncate(12); Ok(json!({"ponto": d.cats[i], "valor": tx(x), "esperado": tx(an.0), "acima": dif > 0.0, "de": tx(an.1), "ate": tx(an.2), "categorias": d.cats, "explicacoes": o}))
}

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn quebra_e_formato() {
        let b = Base { px: 10.0, cor: "#111111", fonte: "", neg: false, ita: false, sub: false, al: "" }; let vs = HashMap::from([("a".to_owned(), "R$ 10".to_owned())]);
        let p = json!([{"r": [{"t": "Total de "}, {"v": "a", "n": true, "cor": "#ff0000"}, {"t": "x"}, {"t": "2", "sup": true}]}, {"lista": "num", "r": [{"t": "um", "link": "https://a.b/?q=\"x"}]}, {"lista": "num", "al": "direita", "r": [{"t": "dois"}]}]); let (s, h) = compoe(p.as_array().unwrap(), &b, &vs, 400.0, "#0000ff"); assert_eq!(s.matches("<text").count(), 5); assert!(s.contains(r##"fill="#ff0000" font-weight="600" class="vv" data-v="a">R$ 10<"##), "{s}"); assert!(s.contains(r##"font-size="6.5" fill="#111111" dy="-3.5""##) && s.contains("&quot;x") && s.contains(">2.</text>") && s.contains(r##"x="400.0" y="##)); assert!((h - 42.0).abs() < 0.1);
        let p = json!([{"r": [{"t": "palavra longa que passa da linha e quebra"}]}]); let (s, h2) = compoe(p.as_array().unwrap(), &b, &vs, 80.0, ""); assert!(s.matches("<text").count() >= 3 && h2 > 40.0); let p = json!([{"r": [{"t": "ab"}, {"t": "cd", "n": true}, {"t": " ef"}]}]); let (s, _) = compoe(p.as_array().unwrap(), &b, &vs, 24.0, ""); assert_eq!(s.matches("<text").count(), 2, "abcd fica junto: {s}");
    }
    #[test]
    fn formas_fechadas() { let mut j = std::collections::HashSet::new(); for f in FORMAS { let d = contorno(f, 0.0, 0.0, 100.0, 50.0, None); assert!(!d.contains("NaN") && d.starts_with('M'), "{f}"); assert!(j.insert(d), "{f} igual a outra"); } assert_ne!(contorno("divisa", 0.0, 0.0, 100.0, 50.0, Some(0.9)), contorno("divisa", 0.0, 0.0, 100.0, 50.0, Some(0.1))); assert!(icone("voltar").is_some() && icone("x").is_none()); }
}
