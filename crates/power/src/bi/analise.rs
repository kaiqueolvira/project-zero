//! Painel de análise: linhas de referência, tendência, previsão, anomalias, simetria e proporção.
use super::{consulta::Dados, eixos::{tracos, unidade}, grafico::{cor_ok, larg, nf, G}};
use crate::txt;
use serde_json::{json, Value};

/// Área do gráfico e limites da escala de valores.
pub struct Quadro { pub px: f64, pub py: f64, pub pw: f64, pub ph: f64, pub a: f64, pub b: f64, pub deitado: bool }
pub fn percentil(v: &[f64], p: f64) -> f64 { let mut v = v.to_vec(); v.sort_by(f64::total_cmp); if v.is_empty() { return f64::NAN } let k = p.clamp(0.0, 1.0) * (v.len() - 1) as f64; let i = k.floor() as usize; v[i] + (v[(i + 1).min(v.len() - 1)] - v[i]) * (k - i as f64) }
/// Reta de mínimos quadrados: (inclinação, valor em zero).
pub fn reta(p: &[(f64, f64)]) -> Option<(f64, f64)> { let k = p.len() as f64; if p.len() < 2 { return None } let (mx, my) = (p.iter().map(|p| p.0).sum::<f64>() / k, p.iter().map(|p| p.1).sum::<f64>() / k); let d = p.iter().map(|p| (p.0 - mx).powi(2)).sum::<f64>(); if d <= 0.0 { return None } let s = p.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum::<f64>() / d; Some((s, my - s * mx)) }

impl G<'_> {
    /// Todas as linhas pedidas, com as opções antigas (linhas constantes, média e tendência) no mesmo formato.
    fn refs(&self) -> Vec<Value> {
        let mut o: Vec<Value> = self.f["linhas_constantes"].as_array().into_iter().flatten().map(|x| { let mut y = x.clone(); y["tipo"] = json!("y"); y }).collect();
        if self.liga("linha_media", false) { o.push(json!({"tipo": "media", "nome": "Média"})) } if self.liga("tendencia", false) { o.push(json!({"tipo": "tendencia"})) }
        o.extend(self.f["referencias"].as_array().into_iter().flatten().filter(|x| x["ligada"] != false).cloned()); o
    }
    /// Valores fixos de cada eixo: entram no cálculo da escala.
    pub fn constantes(&self) -> Vec<(char, f64)> { self.refs().iter().filter_map(|r| Some((match txt(r, "tipo") { "y" => 'y', "x" => 'x', _ => return None }, r["valor"].as_f64()?))).collect() }
    fn pos_x(&self, r: &Value) -> Option<f64> { // no eixo de categorias: data, número da coluna ou nome
        let d = self.d; if let (Some(ds), Some(v)) = (&d.datas, r["valor"].as_f64()) { let n = ds.len(); if n > 1 && v >= ds[0] && v <= ds[n - 1] { let i = ds.iter().rposition(|x| *x <= v)?; return Some(i as f64 + if i + 1 < n { (v - ds[i]) / (ds[i + 1] - ds[i]).max(1e-12) } else { 0.0 }) } return None }
        let t = r["valor"].as_str().map(str::to_owned).unwrap_or_else(|| r["valor"].as_f64().map(|x| x.to_string()).unwrap_or_default()); if let Some(i) = d.cats.iter().position(|c| c.eq_ignore_ascii_case(t.trim())) { return Some(i as f64) } let i = t.trim().parse::<f64>().ok()? - 1.0; (i >= 0.0 && i <= d.cats.len() as f64 - 1.0).then_some(i)
    }
    /// Desenha as linhas atrás ou na frente dos dados. `ex`: escala X numérica (dispersão); sem ela, o eixo é de categorias.
    #[allow(clippy::type_complexity)]
    pub fn referencias(&mut self, q: &Quadro, frente: bool, ey: &dyn Fn(f64) -> f64, ex: Option<(&dyn Fn(f64) -> f64, (f64, f64))>, xy: &[(f64, f64, usize)]) {
        let d = self.d; let (sub, texto, fundo) = (self.t.sub.clone(), self.t.texto.clone(), self.t.fundo.clone()); let f0 = d.series.get(if ex.is_some() { 1 } else { 0 }).or(d.series.first()).map(|s| s.fmt.clone()).unwrap_or_default(); let n = d.cats.len().max(1) as f64;
        for r in self.refs() {
            let tipo = txt(&r, "tipo").to_owned(); if (r["frente"] != false) != frente { continue } let cor = cor_ok(txt(&r, "cor")).unwrap_or(&sub).to_owned(); let lg = r["largura"].as_f64().unwrap_or(1.5).clamp(0.5, 20.0); let op = 1.0 - r["transp"].as_f64().unwrap_or(0.0).clamp(0.0, 100.0) / 100.0; let est = match txt(&r, "estilo") { "" => "tracejada", "solida" => "", x => x }.to_owned(); let st = format!(r#"class="ref" data-ref="{tipo}" stroke-width="{lg}" stroke-opacity="{op}" pointer-events="none" {}"#, tracos(&est, lg)); let nome = txt(&r, "nome").to_owned();
            let escolhidas: Vec<usize> = { let s = txt(&r, "serie"); if s == "*" { (0..d.series.len()).collect() } else { vec![d.series.iter().position(|x| x.nome == s).unwrap_or(if ex.is_some() { 1.min(d.series.len().saturating_sub(1)) } else { 0 })] } };
            match &*tipo {
                "simetria" => { let Some((x, (a, b))) = ex else { continue }; let (lo, hi) = (a.max(q.a), b.min(q.b)); if hi <= lo { continue } let c2 = cor_ok(txt(&r, "cor2")).unwrap_or("#f47230").to_owned(); let op = 1.0 - r["transp"].as_f64().unwrap_or(85.0).clamp(0.0, 100.0) / 100.0; let c1 = cor_ok(txt(&r, "cor")).unwrap_or("#257de0").to_owned(); // acima da diagonal Y é maior; abaixo, X
                    let (x0, x1, y0, y1) = (q.px, q.px + q.pw, q.py, q.py + q.ph); let (p, k) = ((x(lo), ey(lo)), (x(hi), ey(hi))); self.o.p(&format!("M{x0:.1} {y0:.1}L{:.1} {y0:.1}L{:.1} {:.1}L{:.1} {:.1}L{x0:.1} {y1:.1}z", k.0, k.0, k.1, p.0, p.1), &format!(r#"class="sim" fill="{c1}" fill-opacity="{op}" pointer-events="none""#)); self.o.p(&format!("M{x1:.1} {y1:.1}L{:.1} {y1:.1}L{:.1} {:.1}L{:.1} {:.1}L{x1:.1} {y0:.1}z", p.0, p.0, p.1, k.0, k.1), &format!(r#"class="sim" fill="{c2}" fill-opacity="{op}" pointer-events="none""#)) }
                "proporcao" => { let Some((x, (a, b))) = ex else { continue }; let (sx, sy) = xy.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1)); if sx == 0.0 { continue } let m = sy / sx; let (mut p, mut k) = (a, b); if m > 0.0 { p = p.max(q.a / m); k = k.min(q.b / m) } if k > p { self.o.l(x(p), ey(p * m), x(k), ey(k * m), &cor, &st) } }
                "tendencia" => {
                    let mut grupos: Vec<(String, Vec<(f64, f64)>)> = if ex.is_some() { if r["combinar"] == false && !d.grupos.is_empty() { (0..d.nomes_grupo.len()).map(|g| (self.cor_n(g), xy.iter().filter(|p| p.2 == g).map(|p| (p.0, p.1)).collect())).collect() } else { vec![(cor.clone(), xy.iter().map(|p| (p.0, p.1)).collect())] } } else { let ss: Vec<usize> = if r["combinar"] == false || txt(&r, "serie") == "*" { (0..d.series.len()).collect() } else { escolhidas.clone() }; ss.iter().map(|j| { let s = &d.series[*j]; (if ss.len() > 1 { self.cor(s) } else { cor.clone() }, s.val.iter().enumerate().filter_map(|(i, v)| v.map(|v| (i as f64, v))).collect()) }).collect() };
                    if ex.is_none() && r["combinar"] == true && d.series.len() > 1 { grupos = vec![(cor.clone(), d.series.iter().flat_map(|s| s.val.iter().enumerate().filter_map(|(i, v)| v.map(|v| (i as f64, v)))).collect())] }
                    for (c, p) in grupos { let Some((m, b)) = reta(&p) else { continue }; let (i, f) = p.iter().fold((f64::MAX, f64::MIN), |(a, z), p| (a.min(p.0), z.max(p.0))); let st = st.replace(r#"class="ref""#, r#"class="tend""#); let cl = |v: f64| v.clamp(q.a, q.b); if let Some((x, _)) = ex { self.o.l(x(i), ey(cl(m * i + b)), x(f), ey(cl(m * f + b)), &c, &st) } else { let cx = |i: f64| if q.deitado { q.py + (i + 0.5) * q.ph / n } else { q.px + (i + 0.5) * q.pw / n }; let (y1, y2) = (ey(cl(m * i + b)), ey(cl(m * f + b))); if q.deitado { self.o.l(y1, cx(i), y2, cx(f), &c, &st) } else { self.o.l(cx(i), y1, cx(f), y2, &c, &st) } } }
                }
                "x" => {
                    let (p, v) = if let Some((x, (a, b))) = ex { let Some(v) = r["valor"].as_f64() else { continue }; if v < a || v > b { continue } (x(v), nf(v, &d.series[0].fmt)) } else { let Some(i) = self.pos_x(&r) else { continue }; (if q.deitado { q.py + (i + 0.5) * q.ph / n } else { q.px + (i + 0.5) * q.pw / n }, d.cats.get(i.round() as usize).cloned().unwrap_or_default()) };
                    self.sombra_ref(&r, q, p, !q.deitado, &cor); if q.deitado { self.o.l(q.px, p, q.px + q.pw, p, &cor, &st) } else { self.o.l(p, q.py, p, q.py + q.ph, &cor, &st) } if r["rotulo"] != false { let t = Self::texto_ref(&r, &nome, &v); let baixo = txt(&r, "rot_v") == "abaixo"; let c = cor_ok(txt(&r, "rot_cor")).unwrap_or(&texto).to_owned(); let fora = if q.deitado { false } else { p + 6.0 + larg(&t, 11.0) > q.px + q.pw || txt(&r, "rot_h") == "esquerda" }; let hl = format!(r#"class="rt" paint-order="stroke" stroke="{fundo}" stroke-width="3" pointer-events="none""#); if q.deitado { self.o.t(q.px + q.pw - 2.0, p - 5.0, &t, 11.0, &c, "end", &hl) } else { self.o.t(if fora { p - 5.0 } else { p + 5.0 }, if baixo { q.py + q.ph - 5.0 } else { q.py + 11.0 }, &t, 11.0, &c, if fora { "end" } else { "start" }, &hl) } }
                }
                _ => for j in escolhidas { // valor único na escala de valores
                    let v: Vec<f64> = if ex.is_some() { xy.iter().map(|p| p.1).collect() } else { d.series[j].val.iter().flatten().copied().collect() }; if v.is_empty() { continue }
                    let k = match &*tipo { "y" => match r["valor"].as_f64() { Some(x) => x, None => continue }, "min" => v.iter().copied().fold(f64::MAX, f64::min), "max" => v.iter().copied().fold(f64::MIN, f64::max), "media" => v.iter().sum::<f64>() / v.len() as f64, "mediana" => percentil(&v, 0.5), "percentil" => percentil(&v, r["percentil"].as_f64().unwrap_or(50.0) / 100.0), _ => continue };
                    if k < q.a || k > q.b { continue } let p = ey(k); self.sombra_ref(&r, q, p, q.deitado, &cor); if q.deitado { self.o.l(p, q.py, p, q.py + q.ph, &cor, &st) } else { self.o.l(q.px, p, q.px + q.pw, p, &cor, &st) }
                    if r["rotulo"] == false { continue } let vt = unidade(k, txt(&r, "rot_unidade"), r["rot_casas"].as_f64().map(|x| x.clamp(0.0, 10.0) as usize), &f0).unwrap_or_else(|| nf(k, &f0)); let padrao = match &*tipo { "min" => "Mínimo", "max" => "Máximo", "media" => "Média", "mediana" => "Mediana", "percentil" => "Percentil", _ => "" }; let nm = if nome.is_empty() { padrao.to_owned() } else { nome.clone() }; let t = Self::texto_ref(&r, &nm, &vt); let c = cor_ok(txt(&r, "rot_cor")).unwrap_or(&texto).to_owned();
                    let hl = format!(r#"class="rt" paint-order="stroke" stroke="{fundo}" stroke-width="3" pointer-events="none""#); if q.deitado { self.o.t(p + 4.0, if txt(&r, "rot_v") == "abaixo" { q.py + q.ph - 5.0 } else { q.py + 11.0 }, &t, 11.0, &c, "start", &hl) } else { let esq = txt(&r, "rot_h") == "esquerda"; self.o.t(if esq { q.px + 4.0 } else { q.px + q.pw - 2.0 }, if txt(&r, "rot_v") == "abaixo" { p + 14.0 } else { p - 5.0 }, &t, 11.0, &c, if esq { "start" } else { "end" }, &hl) }
                },
            }
        }
    }
    fn texto_ref(r: &Value, nome: &str, v: &str) -> String { match txt(r, "rot_conteudo") { "nome" => nome.into(), "valor" => v.into(), _ if nome.is_empty() => v.into(), _ => format!("{nome}: {v}") } }
    /// Preenche o lado antes ou depois da linha. `vert`: a linha é vertical.
    fn sombra_ref(&mut self, r: &Value, q: &Quadro, p: f64, vert: bool, cor: &str) {
        let s = txt(r, "sombra"); if s != "antes" && s != "depois" { return } let c = cor_ok(txt(r, "sombra_cor")).unwrap_or(cor).to_owned(); let ex = format!(r#"class="som" fill-opacity="{}" pointer-events="none""#, 1.0 - r["sombra_transp"].as_f64().unwrap_or(80.0).clamp(0.0, 100.0) / 100.0);
        if vert { if s == "antes" { self.o.r(q.px, q.py, p - q.px, q.ph, &c, &ex) } else { self.o.r(p, q.py, q.px + q.pw - p, q.ph, &c, &ex) } } else if s == "antes" { self.o.r(q.px, p, q.pw, q.py + q.ph - p, &c, &ex) } else { self.o.r(q.px, q.py, q.pw, p - q.py, &c, &ex) }
    }
}

/// Suavização exponencial (Holt-Winters aditivo): devolve (previsto, margem) por passo à frente.
pub fn prever(v: &[f64], passos: usize, conf: f64, saz: Option<usize>) -> Vec<(f64, f64)> {
    let n = v.len(); if n < 2 { return vec![] } let z = match conf as u32 { 0..=75 => 1.150, 76..=80 => 1.282, 81..=85 => 1.440, 86..=90 => 1.645, 91..=95 => 1.960, _ => 2.576 };
    let m = saz.unwrap_or_else(|| estacao(v)); let m = if m >= 2 && n >= 2 * m { m } else { 1 };
    let roda = |al: f64, be: f64, ga: f64| -> (f64, f64, f64, Vec<f64>) {
        let (mut l, mut b, mut s) = if m > 1 { let a = v[..m].iter().sum::<f64>() / m as f64; let c = v[m..2 * m].iter().sum::<f64>() / m as f64; (a, (c - a) / m as f64, v[..m].iter().map(|x| x - a).collect::<Vec<_>>()) } else { (v[0], v[1] - v[0], vec![0.0]) }; let ini = if m > 1 { m } else { 1 }; let mut e2 = 0.0;
        if m > 1 { l += b * (m as f64 - 1.0) / 2.0; for (i, x) in s.iter_mut().enumerate() { *x -= b * (i as f64 - (m as f64 - 1.0) / 2.0) } }
        for (i, x) in v.iter().enumerate().skip(ini) { let k = if m > 1 { s[i % m] } else { 0.0 }; let p = l + b + k; let e = x - p; e2 += e * e; let l2 = al * (x - k) + (1.0 - al) * (l + b); b = be * (l2 - l) + (1.0 - be) * b; l = l2; if m > 1 { s[i % m] = ga * (x - l) + (1.0 - ga) * k } } ((e2 / (n - ini).max(1) as f64), l, b, s) };
    let g = [0.05, 0.2, 0.4, 0.6, 0.8, 0.95]; let mut melhor = (f64::MAX, 0.5, 0.1, 0.1); for a in g { for b in [0.01, 0.1, 0.3, 0.6] { for c in if m > 1 { vec![0.05, 0.2, 0.5] } else { vec![0.0] } { let e = roda(a, b, c).0; if e < melhor.0 { melhor = (e, a, b, c) } } } }
    let (e, a, be, c) = melhor; let (_, l, b, s) = roda(a, be, c); let dp = e.sqrt(); let mut var = 1.0; (1..=passos).map(|h| { if h > 1 { var += (a * (1.0 + (h - 1) as f64 * be)).powi(2) } (l + b * h as f64 + if m > 1 { s[(n + h - 1) % m] } else { 0.0 }, z * dp * var.sqrt()) }).collect()
}
/// Período que mais se repete, pela autocorrelação da série sem tendência (1 = nenhum).
pub fn estacao(v: &[f64]) -> usize {
    let n = v.len(); let p: Vec<(f64, f64)> = v.iter().enumerate().map(|(i, x)| (i as f64, *x)).collect(); let (m, b) = reta(&p).unwrap_or((0.0, 0.0)); let r: Vec<f64> = p.iter().map(|p| p.1 - m * p.0 - b).collect(); let t: f64 = r.iter().map(|x| x * x).sum(); if t <= 1e-12 { return 1 }
    let mut o = (0.35, 1); for k in 2..=(n / 2).min(60) { let c: f64 = r.iter().zip(&r[k..]).map(|(a, b)| a * b).sum::<f64>() / t * n as f64 / (n - k) as f64; if c > o.0 + 0.05 { o = (c, k) } } o.1
}
/// Valor esperado e faixa de cada ponto: mediana da vizinhança (e da mesma estação) com desvio absoluto mediano.
pub fn anomalias(v: &[Option<f64>], sens: f64) -> Vec<Option<(f64, f64, f64, bool)>> {
    let x: Vec<(usize, f64)> = v.iter().enumerate().filter_map(|(i, v)| v.map(|v| (i, v))).collect(); if x.len() < 4 { return vec![None; v.len()] } let y: Vec<f64> = x.iter().map(|p| p.1).collect(); let n = y.len(); let m = estacao(&y); let sz: Vec<f64> = if m > 1 && n >= 2 * m { let g = percentil(&y, 0.5); (0..m).map(|k| percentil(&(k..n).step_by(m).map(|i| y[i]).collect::<Vec<_>>(), 0.5) - g).collect() } else { vec![0.0] };
    let ds: Vec<f64> = y.iter().enumerate().map(|(i, x)| x - sz[i % sz.len()]).collect(); let jan = (n / 8).clamp(2, 7); let esp: Vec<f64> = (0..n).map(|i| { let (a, b) = (i.saturating_sub(jan), (i + jan + 1).min(n)); percentil(&(a..b).filter(|j| *j != i).map(|j| ds[j]).collect::<Vec<_>>(), 0.5) + sz[i % sz.len()] }).collect();
    let res: Vec<f64> = y.iter().zip(&esp).map(|(a, b)| (a - b).abs()).collect(); let mad = percentil(&res, 0.5) * 1.4826; let esc = mad.max(percentil(&y.iter().map(|x| x.abs()).collect::<Vec<_>>(), 0.5) * 0.01).max((percentil(&y, 0.75) - percentil(&y, 0.25)) * 0.35).max(1e-12); let k = 1.0 + (100.0 - sens.clamp(0.0, 100.0)) / 100.0 * 7.0;
    let mut o = vec![None; v.len()]; for (j, (i, val)) in x.iter().enumerate() { let (a, b) = (esp[j] - k * esc, esp[j] + k * esc); o[*i] = Some((esp[j], a, b, *val < a || *val > b)) } o
}
/// Acrescenta aos dados a previsão e as anomalias pedidas no formato. Só com uma série e eixo em ordem.
pub fn aplicar(d: &mut Dados, f: &Value) {
    if d.series.len() != 1 { return }
    if f["anomalias"]["ligada"] == true { let a = anomalias(&d.series[0].val, f["anomalias"]["sensibilidade"].as_f64().unwrap_or(70.0)); if a.iter().any(Option::is_some) { d.anomalias = a } }
    let p = &f["previsao"]; if p["ligada"] != true { return } let ig = p["ignorar"].as_u64().unwrap_or(0) as usize; let passos = p["comprimento"].as_u64().unwrap_or(10).clamp(1, 500) as usize; let n = d.cats.len(); if n < 3 + ig { return }
    let base: Vec<f64> = d.series[0].val[..n - ig].iter().map(|v| v.unwrap_or(0.0)).collect(); let r = prever(&base, passos + ig, p["confianca"].as_f64().unwrap_or(95.0), p["sazonalidade"].as_u64().filter(|x| *x > 0).map(|x| x as usize)); if r.is_empty() { return }
    let ini = n - ig; let mut o = vec![None; ini + r.len()]; o[ini - 1] = Some((base[ini - 1], base[ini - 1], base[ini - 1])); for (i, (x, m)) in r.iter().enumerate() { o[ini + i] = Some((*x, x - m, x + m)) }
    let ds = d.datas.clone(); for k in 0..o.len() - n { // rótulos dos períodos futuros
        let rot = match &ds { Some(ds) if ds.len() > 1 => { let u = ds[ds.len() - 1]; let t = proxima(ds, k + 1, u); if let Some(z) = &mut d.datas { z.push(t) } let fm = d.campos.first().map(|c| txt(c, "formato").to_owned()).filter(|x| !x.is_empty()).unwrap_or("dd/MM/yyyy".into()); crate::fmt::formatar(&super::tabela::V::Date(t), &fm) } _ => format!("+{}", k + 1) };
        d.cats.push(rot.clone()); d.chaves.push(vec![Value::Null]); if !d.niveis.is_empty() { d.niveis.push(vec![rot]) } for s in &mut d.series { s.val.push(None); if !s.masc.is_empty() { s.masc.push(None) } if let Some(z) = &mut s.dest { z.push(None) } if let Some(z) = &mut s.erro { z.push(None) } if !s.cores.is_empty() { s.cores.push(None) } } for x in &mut d.dicas { for l in &mut x.1 { l.push(String::new()) } } if !d.anomalias.is_empty() { d.anomalias.push(None) } }
    d.previsao = o;
}
/// Data k passos depois da última; meses e anos seguem o calendário.
fn proxima(ds: &[f64], k: usize, u: f64) -> f64 { let mut p: Vec<f64> = ds.windows(2).map(|w| w[1] - w[0]).collect(); p.sort_by(f64::total_cmp); let passo = p[p.len() / 2]; let meses = if (28.0..=31.0).contains(&passo) { 1 } else if (89.0..=92.0).contains(&passo) { 3 } else if (365.0..=366.0).contains(&passo) { 12 } else { 0 }; if meses == 0 { u + passo * k as f64 } else { { use chrono::Datelike; let x = super::tabela::date(u); let m = x.month() as i32 + meses * k as i32; let fim = super::tabela::ymd(x.year(), m + 1, 1) - 1.0; (super::tabela::ymd(x.year(), m, 1) + x.day() as f64 - 1.0).min(fim) + u.fract() } } }

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn previsao_e_anomalia() {
        let v: Vec<f64> = (0..24).map(|i| 100.0 + 5.0 * i as f64).collect(); let r = prever(&v, 3, 95.0, None); assert!((r[0].0 - 220.0).abs() < 1.0 && (r[2].0 - 230.0).abs() < 1.5, "{r:?}");
        let s: Vec<f64> = (0..36).map(|i| 100.0 + i as f64 + [0.0, 30.0, -10.0, 5.0][i % 4]).collect(); assert_eq!(estacao(&s) % 4, 0); let r = prever(&s, 4, 90.0, None); for (h, x) in r.iter().enumerate() { let i = 36 + h; let q = 100.0 + i as f64 + [0.0, 30.0, -10.0, 5.0][i % 4]; assert!((x.0 - q).abs() < 4.0, "{h}: {} x {q}", x.0) } let l: Vec<f64> = (0..20).map(|i| 50.0 + ((i * 7919) % 13) as f64).collect(); let (a, b) = (prever(&l, 5, 75.0, Some(1)), prever(&l, 5, 99.0, Some(1))); assert!(b[0].1 > a[0].1 && a[4].1 > a[0].1, "faixa cresce com a confiança e com a distância");
        let mut w: Vec<Option<f64>> = [3, 7, 1, 9, 4, 6, 2, 8, 5, 10, 0, 6, 3, 9, 7, 2, 5, 8, 4, 1, 6, 9, 3, 7, 10, 2, 8, 5, 4, 6].iter().map(|i| Some(100.0 + *i as f64)).collect(); w[17] = Some(180.0); let a = anomalias(&w, 70.0); assert_eq!(a.iter().enumerate().filter(|x| x.1.is_some_and(|x| x.3)).map(|x| x.0).collect::<Vec<_>>(), [17]); assert!(anomalias(&w, 100.0).iter().flatten().filter(|x| x.3).count() > 1, "mais sensível marca mais"); assert!(anomalias(&w[..3], 70.0).iter().all(Option::is_none)); assert_eq!(percentil(&[1.0, 2.0, 3.0, 4.0], 0.5), 2.5);
    }
}
