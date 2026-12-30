//! Árvore de decomposição: abre um valor por campos na ordem que a pessoa escolher, com divisão automática pelo maior ou menor valor.
use super::{consulta::{agrupar, contexto, dim, lista, rotulo, texto_din, valor, Linha, Pedido}, dax::{Cx, Ev}, grafico::{cor_ok, corta, Out, Tema}, tabela::V};
use crate::txt;
use anyhow::{anyhow, Result};
use serde_json::{json, Value};
use std::{fmt::Write, rc::Rc};

struct Nivel { d: usize, modo: String, preso: bool, de: usize, sel: Option<usize>, ls: Vec<Linha> }
/// Nota de um campo na divisão automática: o valor que mais se destaca, no total ou contra a média dos outros.
fn nota(ls: &[Linha], maior: bool, rel: bool) -> Option<f64> {
    let v: Vec<f64> = ls.iter().filter_map(|l| l.v[0].num()).collect(); if v.is_empty() { return None } let s: f64 = v.iter().sum(); let n = v.len() as f64;
    v.iter().map(|x| if !rel { *x } else if n < 2.0 { 0.0 } else { let m = (s - x) / (n - 1.0); if m == 0.0 { 0.0 } else { (x - m) / m.abs() } }).map(|x| if maior { x } else { -x }).max_by(f64::total_cmp)
}
pub fn arvore(ev: &Ev, p: &Pedido, a: &Value, w: f64, h: f64, rola: bool, t: &Tema) -> Result<(String, f64, f64, Value)> {
    let v = p.visual; let f = &v["formato"]; let c = &v["campos"]; *ev.externo.borrow_mut() = Rc::new(contexto(ev, &Cx::default(), &p.fora)?.0);
    let an = valor(ev.m, lista(c, "valores").first().ok_or_else(|| anyhow!("adicione um campo em Analisar"))?)?; let ex = lista(c, "explicar").iter().map(|k| dim(ev.m, k)).collect::<Result<Vec<_>>>()?;
    let mut fs = p.fora.clone(); fs.push(lista(v, "filtros")); fs.push(p.destacar); let (cx, pos) = contexto(ev, &Cx::default(), &fs)?; let cr = Rc::new(cx.clone()); let tot = ev.calc(&an.q, &cr)?; let ttx = texto_din(&an, &tot, &ev.masc(&an.q, &cr));
    let rel = txt(f, "arv_analise") == "relativa"; let est = if a["arvore"].is_array() { &a["arvore"] } else { &v["arvore"] }; let vals = [an]; let (mut cs, mut ks) = (vec![], vec![]); let mut ns: Vec<Nivel> = vec![];
    for e in est.as_array().into_iter().flatten().take(50) {
        let modo = txt(e, "modo").to_owned(); let livre = |i: &usize| !ns.iter().any(|n| n.d == *i); let cxn = ev.com(&cx, &cs, &ks); let abre = |i: usize, desc: bool| agrupar(ev, &cxn, std::slice::from_ref(&ex[i]), &vals, &pos, &json!({"campo": 1, "desc": desc}), 5000); let desc = modo != "menor" && txt(f, "arv_ordem") != "menor";
        let achado = if modo == "maior" || modo == "menor" { let mut m: Option<(f64, usize, Vec<Linha>)> = None; for i in (0..ex.len()).filter(livre) { let ls = abre(i, desc)?; if let Some(x) = nota(&ls, modo == "maior", rel) { if m.as_ref().is_none_or(|m| x > m.0) { m = Some((x, i, ls)) } } } m.map(|m| (m.1, m.2)) }
            else { let i = ex.iter().position(|d| d.json["tabela"] == e["campo"]["tabela"] && d.json["coluna"] == e["campo"]["coluna"]).filter(livre); i.map(|i| Ok::<_, anyhow::Error>((i, abre(i, desc)?))).transpose()? };
        let Some((d, ls)) = achado else { break }; let sel = if e["valor"].is_null() && e["vazio"] != true { None } else { ls.iter().position(|l| ev.dv(&ex[d], l.k[0]).js() == e["valor"]) }; if let Some(s) = sel { cs.push(ex[d].c); ks.push(ls[s].k[0]) }
        ns.push(Nivel { d, modo, preso: e["preso"] == true, de: e["de"].as_u64().unwrap_or(0) as usize, sel, ls }); if sel.is_none() { break }
    }
    let livres: Vec<usize> = (0..ex.len()).filter(|i| !ns.iter().any(|n| n.d == *i)).collect();
    // ---- desenho
    let px = f["arv_fonte"].as_f64().unwrap_or(12.0).clamp(7.0, 30.0); let lh = px * 3.2 + 10.0; let cw = f["arv_larg"].as_f64().unwrap_or(190.0).clamp(90.0, 500.0); let hc = px * 2.0 + 12.0; let cor = cor_ok(txt(f, "cor")).unwrap_or(&t.cores[0]).to_owned(); let vazia = cor_ok(txt(f, "arv_fundo")).unwrap_or(&t.grade).to_owned(); let cabem = (((h - hc - 14.0) / lh).max(1.0) as usize).max(1); let por = f["arv_barras"].as_f64().map_or(cabem, |x| x.clamp(1.0, 100.0) as usize); let por = if rola { por } else { por.min(cabem) };
    let mut o = Out { s: String::new() }; let bw = cw - 48.0; let mais = !livres.is_empty(); let hh = if rola { h.max(hc + por as f64 * lh + 16.0) } else { h }; let ww = if rola { w.max((ns.len() + 1) as f64 * cw + if mais { 0.0 } else { -10.0 }) } else { w };
    let no = |o: &mut Out, x: f64, y: f64, nome: &str, valor: &str, parte: f64, on: bool, dado: String, abre: bool| {
        let _ = write!(o.s, r#"<g class="arv-n{}" {dado}>"#, if on { " on" } else { "" }); o.r(x, y, cw - 14.0, lh - 4.0, "#ffffff", r#"fill-opacity="0" rx="4""#); let _ = write!(o.s, "<title>{}: {}</title>", super::grafico::esc(nome), super::grafico::esc(valor)); o.t(x + 4.0, y + px, &corta(nome, px, bw), px, &t.texto, "start", if on { r#"class="arv-t" font-weight="600""# } else { r#"class="arv-t""# });
        o.r(x + 4.0, y + px + 6.0, bw, px * 0.8, &vazia, r#"rx="2""#); o.r(x + 4.0, y + px + 6.0, bw * parte.clamp(0.0, 1.0), px * 0.8, &cor, r#"class="arv-b" rx="2""#); o.t(x + 4.0, y + px * 3.0 + 4.0, &corta(valor, px, bw), px, &t.sub, "start", r#"class="arv-v""#); o.s += "</g>";
        if abre { let (cx, cy) = (x + bw + 18.0, y + px + 6.0 + px * 0.4); let _ = write!(o.s, r#"<g class="arv-mais" {dado} role="button" aria-label="Abrir {}"><circle cx="{cx:.1}" cy="{cy:.1}" r="8" fill="{}" stroke="{}"/><path d="M{:.1} {cy:.1}h8M{cx:.1} {:.1}v8" stroke="{}" stroke-width="1.5"/></g>"#, super::grafico::esc(nome), t.fundo, t.sub, cx - 4.0, cy - 4.0, t.texto); }
    };
    let raiz_y = hc + ((hh - hc - lh) / 2.0).clamp(0.0, por as f64 * lh / 2.0); no(&mut o, 0.0, raiz_y, &vals[0].nome, &ttx, 1.0, !ns.is_empty(), r#"data-n="-1" data-i="0""#.into(), mais); let mut de_y = raiz_y;
    for (n, nv) in ns.iter().enumerate() {
        let x0 = (n + 1) as f64 * cw; if !rola && x0 + cw > w + 10.0 { o.t(w - 4.0, h - 4.0, &format!("+{} níveis", ns.len() - n), 11.0, &t.sub, "end", ""); break } let d = &ex[nv.d]; let auto = !nv.modo.is_empty(); o.t(x0 + 4.0, px + 2.0, &corta(&d.nome, px, bw - 14.0), px, &t.texto, "start", r#"class="arv-c" font-weight="600""#); if auto { o.t(x0 + 4.0, px * 2.0 + 6.0, if nv.modo == "maior" { "Maior valor" } else { "Menor valor" }, px * 0.85, &t.sub, "start", r#"class="arv-a""#) }
        let xx = x0 + bw + 14.0; if nv.preso { o.p(&format!("M{:.1} {:.1}v-3a3.5 3.5 0 0 1 7 0v3m-8 0h9v6h-9z", xx, px - 2.0), &format!(r#"class="arv-preso" fill="none" stroke="{}" stroke-width="1.3""#, t.sub)) } else { let _ = write!(o.s, r##"<g class="arv-x" data-n="{n}" role="button" aria-label="Tirar {}"><rect x="{:.1}" y="0" width="18" height="18" fill="#ffffff" fill-opacity="0"/><path d="M{xx:.1} {:.1}l8 8m0 -8l-8 8" stroke="{}" stroke-width="1.5"/></g>"##, super::grafico::esc(&d.nome), xx - 5.0, px - 7.0, t.sub); }
        let max = nv.ls.iter().filter_map(|l| l.v[0].num()).map(f64::abs).fold(0.0, f64::max); let de = nv.de.min(nv.ls.len().saturating_sub(por)); let mut prox_y = None;
        for (k, i) in (de..nv.ls.len().min(de + por)).enumerate() { let l = &nv.ls[i]; let y = hc + k as f64 * lh; let on = nv.sel == Some(i); o.p(&format!("M{:.1} {:.1}C{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}", x0 - 22.0, de_y + px * 1.4 + 6.0, x0 - 8.0, de_y + px * 1.4 + 6.0, x0 - 14.0, y + px * 1.4 + 6.0, x0 + 2.0, y + px * 1.4 + 6.0), &format!(r#"class="arv-l" fill="none" stroke="{}" stroke-width="{}""#, if on { &cor } else { &t.grade }, if on { 2.0 } else { 1.0 }));
            no(&mut o, x0, y, &rotulo(ev.dv(d, l.k[0]), &d.fmt), &texto_din(&vals[0], &l.v[0], &l.f[0]), if max > 0.0 { l.v[0].num().unwrap_or(0.0).abs() / max } else { 0.0 }, on, format!(r#"data-n="{n}" data-i="{i}""#), mais); if on { prox_y = Some(y) } }
        for (dy, vai, q) in [(-1.0, de.saturating_sub(por), de > 0), (1.0, de + por, de + por < nv.ls.len())] { if q { let y = if dy < 0.0 { hc - 6.0 } else { hc + por as f64 * lh + 4.0 }; let xm = x0 + 4.0 + bw / 2.0; let _ = write!(o.s, r##"<g class="arv-r" data-n="{n}" data-de="{vai}" role="button" aria-label="{}"><rect x="{:.1}" y="{:.1}" width="60" height="12" fill="#ffffff" fill-opacity="0"/><path d="M{:.1} {:.1}l6 {:.1}l6 {:.1}" fill="none" stroke="{}" stroke-width="1.5"/></g>"##, if dy < 0.0 { "Valores anteriores" } else { "Mais valores" }, xm - 30.0, y - 6.0, xm - 6.0, y - 2.0 * dy, 4.0 * dy, -4.0 * dy, t.sub); } }
        // o item escolhido pode estar fora da parte que aparece
        de_y = prox_y.unwrap_or(if nv.sel.is_some_and(|s| s < de) { hc - lh / 2.0 } else { hc + (por as f64 - 0.5) * lh });
    }
    let js = |x: &V| x.js(); let dados = json!({"nome": vals[0].nome, "total": js(&tot), "texto": ttx, "por_nivel": por, "livres": livres.iter().map(|i| json!({"campo": ex[*i].json, "nome": ex[*i].nome})).collect::<Vec<_>>(), "niveis": ns.iter().map(|n| json!({"campo": ex[n.d].json, "nome": ex[n.d].nome, "modo": n.modo, "preso": n.preso, "de": n.de, "sel": n.sel, "itens": n.ls.iter().map(|l| json!({"nome": rotulo(ev.dv(&ex[n.d], l.k[0]), &ex[n.d].fmt), "chave": ev.dv(&ex[n.d], l.k[0]).js(), "valor": js(&l.v[0]), "texto": texto_din(&vals[0], &l.v[0], &l.f[0])})).collect::<Vec<_>>()})).collect::<Vec<_>>()});
    Ok((o.s, ww, hh, dados))
}
#[cfg(test)]
#[test]
fn nota_da_divisao() {
    let l = |v: &[f64]| v.iter().enumerate().map(|(i, x)| Linha { k: vec![i as u32], v: vec![V::Num(*x)], f: vec![None] }).collect::<Vec<_>>();
    // no total ganha o maior número; na relativa, quem mais foge da média dos outros
    let (a, b) = (l(&[100.0, 95.0]), l(&[60.0, 10.0, 10.0])); assert!(nota(&a, true, false) > nota(&b, true, false) && nota(&a, true, true) < nota(&b, true, true)); assert!(nota(&b, false, false) > nota(&a, false, false) && nota(&[], true, true).is_none());
}
