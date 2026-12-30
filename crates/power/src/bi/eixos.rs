//! Gráficos com eixos: colunas, barras, linhas, áreas, combinações e faixas.
//! O mesmo código desenha na vertical e na horizontal; `deitado` troca os lados.
use super::{analise::Quadro, consulta::Serie, grafico::{G, cor_ok, corta, larg, marcas, mistura, nf, sobre, eixo_f}, tabela::V};
use crate::{fmt, txt};
use serde_json::Value;
use std::fmt::Write;

/// Número com unidade e casas escolhidas no painel. Sem escolha, vale o formato automático.
pub fn unidade(n: f64, un: &str, casas: Option<usize>, f: &str) -> Option<String> {
    if un.is_empty() && casas.is_none() { return None }
    let pre = if f.contains("R$") { "R$ " } else { "" };
    if f.contains('%') { return Some(format!("{}%", fmt::numero(n * 100.0, casas.unwrap_or(0), true))) }
    let a = n.abs();
    let (k, s) = match un {
        "nenhuma" => (1.0, ""), "mil" => (1e3, " mil"), "milhao" => (1e6, " mi"), "bilhao" => (1e9, " bi"), "trilhao" => (1e12, " tri"),
        _ if a >= 999.5e9 => (1e12, " tri"), _ if a >= 999.5e6 => (1e9, " bi"), _ if a >= 999.5e3 => (1e6, " mi"), _ if a >= 10e3 => (1e3, " mil"), _ => (1.0, ""),
    };
    let x = n / k; let c = casas.unwrap_or(if x.fract().abs() < 1e-9 { 0 } else { 2 });
    Some(format!("{pre}{}{s}", fmt::numero(x, c, true)))
}
pub fn tracos(e: &str, l: f64) -> String {
    match e {
        "tracejada" => format!(r#"stroke-dasharray="{} {}""#, 4.0 * l.max(1.0), 3.0 * l.max(1.0)),
        "pontilhada" => format!(r#"stroke-dasharray="{} {}""#, l.max(1.0), 2.0 * l.max(1.0)),
        _ => String::new(),
    }
}
/// Traços próprios: só números, separados por espaço ou vírgula.
fn tracos_de(e: &str, padrao: &str, l: f64, escala: bool) -> String {
    if e != "propria" { return tracos(e, l) }
    let n: Vec<f64> = padrao.split([' ', ',', ';']).filter(|x| !x.is_empty()).filter_map(|x| x.parse().ok()).filter(|x: &f64| x.is_finite() && *x >= 0.0).take(12).collect();
    if n.iter().sum::<f64>() <= 0.0 { return String::new() }
    let k = if escala { l } else { 1.0 }; format!(r#"stroke-dasharray="{}""#, n.iter().map(|x| format!("{:.1}", x * k)).collect::<Vec<_>>().join(" "))
}
/// Caminho que passa pelos pontos, na interpolação pedida.
pub fn caminho(p: &[(f64, f64)], modo: &str) -> String {
    let mut o = String::new(); let Some(a) = p.first() else { return o }; let _ = write!(o, "M{:.1} {:.1}", a.0, a.1);
    let n = p.len();
    match modo {
        "degrau" => for w in p.windows(2) { let m = (w[0].0 + w[1].0) / 2.0; let _ = write!(o, "L{m:.1} {:.1}L{m:.1} {:.1}L{:.1} {:.1}", w[0].1, w[1].1, w[1].0, w[1].1); },
        "cardinal" if n > 2 => for i in 0..n - 1 { let g = |k: isize| p[k.clamp(0, n as isize - 1) as usize]; let i = i as isize; let (a, b, c, d) = (g(i - 1), g(i), g(i + 1), g(i + 2)); let _ = write!(o, "C{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}", b.0 + (c.0 - a.0) / 6.0, b.1 + (c.1 - a.1) / 6.0, c.0 - (d.0 - b.0) / 6.0, c.1 - (d.1 - b.1) / 6.0, c.0, c.1); },
        // Fritsch-Carlson: a curva nunca passa do valor dos vizinhos
        "suave" if n > 2 => {
            let s: Vec<f64> = p.windows(2).map(|w| { let d = w[1].0 - w[0].0; if d.abs() < 1e-9 { 0.0 } else { (w[1].1 - w[0].1) / d } }).collect();
            let mut m = vec![s[0]; n]; m[n - 1] = s[n - 2]; for i in 1..n - 1 { m[i] = if s[i - 1] * s[i] <= 0.0 { 0.0 } else { (s[i - 1] + s[i]) / 2.0 } }
            for i in 0..n - 1 { if s[i] == 0.0 { m[i] = 0.0; m[i + 1] = 0.0 } else { let (a, b) = (m[i] / s[i], m[i + 1] / s[i]); let h = a.hypot(b); if h > 3.0 { m[i] = 3.0 * a / h * s[i]; m[i + 1] = 3.0 * b / h * s[i] } } }
            for i in 0..n - 1 { let d = (p[i + 1].0 - p[i].0) / 3.0; let _ = write!(o, "C{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}", p[i].0 + d, p[i].1 + m[i] * d, p[i + 1].0 - d, p[i + 1].1 - m[i + 1] * d, p[i + 1].0, p[i + 1].1); }
        }
        _ => for q in &p[1..] { let _ = write!(o, "L{:.1} {:.1}", q.0, q.1); },
    }
    o
}
/// Marcador de ponto. `r` é a metade do tamanho.
pub fn marcador(forma: &str, x: f64, y: f64, r: f64, cor: &str, extra: &str) -> String {
    let d = match forma {
        "quadrado" => format!("M{:.1} {:.1}h{:.1}v{:.1}h-{:.1}z", x - r, y - r, 2.0 * r, 2.0 * r, 2.0 * r),
        "losango" => format!("M{x:.1} {:.1}L{:.1} {y:.1}L{x:.1} {:.1}L{:.1} {y:.1}z", y - r * 1.2, x + r * 1.2, y + r * 1.2, x - r * 1.2),
        "triangulo" => format!("M{x:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}z", y - r * 1.1, x + r * 1.1, y + r, x - r * 1.1, y + r),
        "cruz" | "xis" => { let t = r * 0.36; let g = if forma == "xis" { format!(r#" transform="rotate(45 {x:.1} {y:.1})""#) } else { String::new() }; return format!(r#"<path d="M{:.1} {:.1}h{:.1}v{:.1}h{:.1}v{:.1}h-{:.1}v{:.1}h-{:.1}v-{:.1}h-{:.1}v-{:.1}h{:.1}z" fill="{cor}"{g} {extra}/>"#, x - t, y - r, 2.0 * t, r - t, r - t, 2.0 * t, r - t, r - t, 2.0 * t, r - t, r - t, 2.0 * t, r - t) }
        _ => return format!(r#"<circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{cor}" {extra}/>"#),
    };
    format!(r#"<path d="{d}" fill="{cor}" {extra}/>"#)
}
/// Limites do eixo em escala logarítmica: potências de dez que cobrem os valores.
fn marcas_log(a: f64, b: f64) -> Vec<f64> {
    let (i, f) = (a.log10().floor() as i32, b.log10().ceil() as i32); let f = f.max(i + 1); let p = ((f - i) / 8 + 1) as usize;
    let mut v: Vec<f64> = (i..=f).step_by(p).map(|k| 10f64.powi(k)).collect(); if v.last().is_some_and(|x| *x < b) { v.push(10f64.powi(f)) } v
}
#[derive(Clone, Copy)]
struct Escala { a: f64, b: f64, log: bool, inv: bool, ini: f64, tam: f64, deitado: bool }
impl Escala {
    fn em(&self, v: f64) -> f64 {
        self.livre(v.clamp(self.a, self.b))
    }
    /// Posição sem prender o valor à escala: a linha que sai do intervalo continua e é cortada na borda.
    fn livre(&self, v: f64) -> f64 {
        let d = (self.b - self.a) * 20.0; let v = v.clamp(self.a - d, self.b + d); let t = |v: f64| if self.log { v.max(1e-300).log10() } else { v };
        let k = (t(v) - t(self.a)) / (t(self.b) - t(self.a)).max(1e-12); let k = if self.inv { 1.0 - k } else { k };
        if self.deitado { self.ini + k * self.tam } else { self.ini + self.tam - k * self.tam }
    }
}
impl G<'_> {
    pub fn n(&self, k: &str) -> Option<f64> { self.f[k].as_f64() }
    pub fn cor_f(&self, k: &str, d: &str) -> String { cor_ok(txt(self.f, k)).unwrap_or(d).to_owned() }
    /// Opção de uma série: a própria, se houver, ou a do visual.
    fn da_serie<'a>(&'a self, s: &Serie, k: &str) -> &'a Value { let v = &self.f["series"][&s.nome][k]; if v.is_null() { &self.f[k] } else { v } }
    fn valor_eixo(&self, v: f64, passo: f64, f0: &str, seg: bool) -> String { let (u, c) = if seg { ("val2_unidade", "val2_casas") } else { ("val_unidade", "val_casas") }; unidade(v, txt(self.f, u), self.n(c).map(|x| x.clamp(0.0, 10.0) as usize), f0).unwrap_or_else(|| eixo_f(v, passo, f0)) }
    pub fn valor_rot(&self, v: f64, f: &str) -> String { unidade(v, txt(self.f, "rot_unidade"), self.n("rot_casas").map(|x| x.clamp(0.0, 10.0) as usize), f).unwrap_or_else(|| nf(v, f)) }
    /// Título do eixo: só o nome, só a unidade ou os dois.
    fn titulo_eixo(&self, chave: &str, un: &str, f0: &str) -> String {
        let t = txt(self.f, chave); let u = match un { "mil" => "milhares", "milhao" => "milhões", "bilhao" => "bilhões", "trilhao" => "trilhões", _ if f0.contains("R$") => "R$", _ if f0.contains('%') => "%", _ => "" };
        match txt(self.f, &format!("{chave}_estilo")) { "unidade" => u.into(), "ambos" if !u.is_empty() => format!("{t} ({u})").trim_start().to_owned(), _ => t.into() }
    }
    /// Texto com fundo opcional: rótulos de dados.
    #[allow(clippy::too_many_arguments)]
    pub fn rotulo(&mut self, x: f64, y: f64, t: &str, px: f64, cor: &str, anc: &str) {
        if let Some(c) = cor_ok(txt(self.f, "rot_fundo")).map(str::to_owned) { let w = larg(t, px) + 8.0; let x0 = match anc { "middle" => x - w / 2.0, "end" => x - w + 4.0, _ => x - 4.0 }; let op = 1.0 - self.n("rot_fundo_transp").unwrap_or(0.0).clamp(0.0, 100.0) / 100.0; self.o.r(x0, y - px * 0.95, w, px * 1.3, &c, &format!(r#"rx="3" fill-opacity="{op}" pointer-events="none""#)) }
        self.o.t(x, y, t, px, cor, anc, r#"pointer-events="none""#);
    }

    pub fn com_eixos(&mut self, tipo: &str, w: f64, h: f64) {
        let deitado = tipo.starts_with("barras"); let faixas = tipo == "faixas"; let d = self.d; let n = d.cats.len();
        let leg = self.series_leg(); let (x0, y0, w, h) = self.legenda(&leg, w, h);
        let cem = tipo.ends_with("_100"); let emp = cem || faixas || tipo.ends_with("empilhada") || tipo.ends_with("empilhadas") || tipo == "combo_empilhado"; let area = tipo.starts_with("area"); let so_linha = area || tipo == "linha";
        let cols: Vec<&Serie> = if so_linha { vec![] } else { d.series.iter().filter(|s| !s.linha).collect() };
        let lins: Vec<&Serie> = if so_linha { d.series.iter().collect() } else { d.series.iter().filter(|s| s.linha).collect() };
        let sec = !so_linha && self.liga("eixo_secundario", false) && !lins.is_empty() && !cols.is_empty();
        let soma = |i: usize| -> f64 { d.series.iter().filter(|s| !s.linha).map(|s| s.val[i].unwrap_or(0.0).abs()).sum() };
        let v = |s: &Serie, i: usize| s.val[i].map(|x| if cem { let t = soma(i); if t == 0.0 { 0.0 } else { x / t } } else { x });
        // ---- limites do eixo de valores
        let lim = |ss: &[&Serie], emp: bool, zero: bool| { let (mut a, mut b) = (f64::MAX, f64::MIN); for i in 0..n { let (mut p, mut q) = (0.0, 0.0); for s in ss { if let Some(x) = v(s, i) { if emp { if x >= 0.0 { p += x } else { q += x } } else { a = a.min(x); b = b.max(x) } } } if emp { a = a.min(q); b = b.max(p) } } if a > b { (0.0, 1.0) } else if zero { (a.min(0.0), b.max(0.0)) } else { (a, b) } };
        let menor = |ss: &[&Serie]| ss.iter().flat_map(|s| (0..n).filter_map(|i| v(s, i))).fold(f64::MAX, f64::min);
        let ls_emp = area && emp;
        let (mut a, mut b) = if so_linha { lim(&lins, ls_emp, area || self.liga("comecar_zero", true)) } else { let (a, b) = lim(&cols, emp, true); if sec || lins.is_empty() { (a, b) } else { let (c, d) = lim(&lins, false, true); (a.min(c), b.max(d)) } };
        if cem { a = a.min(0.0); b = 1.0 }
        if !emp { for (p, q) in d.series.iter().flat_map(|s| s.erro.iter().flatten().flatten()) { a = a.min(*p); b = b.max(*q) } } for (_, p, q) in d.previsao.iter().flatten() { a = a.min(*p); b = b.max(*q) } for (_, p, q, _) in d.anomalias.iter().flatten() { a = a.min(*p); b = b.max(*q) }
        if let (Some(p), Some(q)) = (self.f["_faixa_y"][0].as_f64(), self.f["_faixa_y"][1].as_f64()) { a = a.min(p); b = b.max(q) }
        for (e, v) in self.constantes() { if e == 'y' { a = a.min(v); b = b.max(v) } }
        let (fixo_a, fixo_b) = (self.n("y_min"), self.n("y_max"));
        if let Some(x) = fixo_a { a = x } if let Some(x) = fixo_b { b = x.max(a + 1e-9) }
        let vis: Vec<&Serie> = if so_linha || sec { if so_linha { lins.clone() } else { cols.clone() } } else { d.series.iter().collect() };
        let mn = menor(&vis); let log = self.liga("y_log", false) && !cem && mn > 0.0 && mn < f64::MAX && fixo_a.is_none_or(|x| x > 0.0); // a escala só existe com valores positivos
        let f0 = if cem { "0%".to_owned() } else { d.series.first().map(|s| s.fmt.clone()).unwrap_or_default() };
        let comp = if deitado { (w * 0.6 / 70.0).clamp(2.0, 8.0) } else { (h / 45.0).clamp(2.0, 8.0) } as usize;
        let faz = |mut a: f64, mut b: f64, ma: Option<f64>, mb: Option<f64>, log: bool, mn: f64| {
            let mut mk = if log { if ma.is_none() { a = mn } marcas_log(a, b) } else { marcas(a, b, comp) };
            if f0 == "#,##0" && !log && mk.last().is_some_and(|x| x.fract() == 0.0) && mk.iter().filter(|x| x.fract() == 0.0).count() > 1 { mk.retain(|x| x.fract() == 0.0) } if cem { mk.retain(|x| *x <= 1.0 + 1e-9) }
            if ma.is_some() { mk.retain(|x| *x >= a - 1e-9) } else { a = mk.first().copied().unwrap_or(a) } if mb.is_some() { mk.retain(|x| *x <= b + 1e-9) } else { b = mk.last().copied().unwrap_or(b) }
            (a, b, mk)
        };
        let (a, b, mk) = faz(a, b, fixo_a, fixo_b, log, mn);
        let (mut sa, mut sb, mut mk2) = (0.0, 1.0, vec![]);
        if sec {
            let (p, q) = lim(&lins, false, true); let (f1, f2) = (self.n("y2_min"), self.n("y2_max")); (sa, sb, mk2) = faz(f1.unwrap_or(p), f2.unwrap_or(q).max(f1.unwrap_or(p) + 1e-9), f1, f2, false, 0.0);
            if self.liga("eixos_iguais", false) && f1.is_none() && f2.is_none() && fixo_a.is_none() && fixo_b.is_none() && !log { let (p, q, m) = faz(a.min(sa), b.max(sb), None, None, false, 0.0); (sa, sb, mk2) = (p, q, m.clone()); return self.eixos_corpo(tipo, x0, y0, w, h, Lim { a: p, b: q, mk: m, sa, sb, mk2, log, f0 }) }
        }
        // controle de zoom: a janela pedida vale sobre os limites já calculados
        let (mut a, mut b, mut mk) = (a, b, mk); if let (Some(p), Some(q)) = (self.f["_zoom_y"][0].as_f64(), self.f["_zoom_y"][1].as_f64()) { let t = b - a; let (p, q) = (a + t * p.clamp(0.0, 0.99), a + t * q.clamp(0.01, 1.0)); (a, b, mk) = faz(p, q.max(p + t * 0.005), Some(p), Some(q), false, mn) }
        self.eixos_corpo(tipo, x0, y0, w, h, Lim { a, b, mk, sa, sb, mk2, log, f0 })
    }
    #[allow(clippy::too_many_arguments)]
    fn eixos_corpo(&mut self, tipo: &str, x0: f64, y0: f64, w: f64, h: f64, l: Lim) {
        let Lim { a, b, mk, sa, sb, mk2, log, f0 } = l;
        let deitado = tipo.starts_with("barras"); let faixas = tipo == "faixas"; let d = self.d; let n = d.cats.len(); let nn = n.max(1) as f64;
        let (sub, texto, fundo) = (self.t.sub.clone(), self.t.texto.clone(), self.t.fundo.clone());
        let cem = tipo.ends_with("_100"); let emp = cem || faixas || tipo.ends_with("empilhada") || tipo.ends_with("empilhadas") || tipo == "combo_empilhado"; let area = tipo.starts_with("area"); let so_linha = area || tipo == "linha";
        let cols: Vec<&Serie> = if so_linha { vec![] } else { d.series.iter().filter(|s| !s.linha).collect() };
        let lins: Vec<&Serie> = if so_linha { d.series.iter().collect() } else { d.series.iter().filter(|s| s.linha).collect() };
        let sec = !mk2.is_empty(); let soma = |i: usize| -> f64 { d.series.iter().filter(|s| !s.linha).map(|s| s.val[i].unwrap_or(0.0).abs()).sum() };
        let v = |s: &Serie, i: usize| s.val[i].map(|x| if cem { let t = soma(i); if t == 0.0 { 0.0 } else { x / t } } else { x });
        let si = |s: &Serie| d.series.iter().position(|x| std::ptr::eq(x, s)).unwrap_or(0);
        let rot = self.liga("rotulos", deitado && !emp && cols.len() == 1); let rpx = self.n("rot_tamanho").unwrap_or(11.0).clamp(6.0, 40.0); let totais = emp && !cem && !cols.is_empty() && self.liga("rotulos_total", false);
        // ---- margens
        let (tem_val, tem_cat) = if deitado { (self.liga("eixo_x", !rot || emp), self.liga("eixo_y", true)) } else { (self.liga("eixo_y", !faixas), self.liga("eixo_x", true)) };
        let (vpx, cpx) = (self.n("val_tamanho").unwrap_or(11.0).clamp(6.0, 40.0), self.n("cat_tamanho").unwrap_or(11.0).clamp(6.0, 40.0)); let (vcor, ccor) = (self.cor_f("val_cor", &sub), self.cor_f("cat_cor", &sub));
        let passo = if mk.len() > 1 { mk[1] - mk[0] } else { 1.0 }; let rm: Vec<String> = mk.iter().map(|m| self.valor_eixo(*m, passo, &f0, false)).collect();
        let f2 = lins.first().map(|s| s.fmt.clone()).unwrap_or_default(); let passo2 = if mk2.len() > 1 { mk2[1] - mk2[0] } else { 1.0 }; let rm2: Vec<String> = mk2.iter().map(|m| self.valor_eixo(*m, passo2, &f2, true)).collect();
        let un = txt(self.f, "val_unidade").to_owned(); let (tx, ty) = if deitado { (self.titulo_eixo("titulo_x", &un, &f0), self.titulo_eixo("titulo_y", "", "")) } else { (self.titulo_eixo("titulo_x", "", ""), self.titulo_eixo("titulo_y", &un, &f0)) }; let t2 = if sec { self.titulo_eixo("titulo_y2", txt(self.f, "val2_unidade"), &f2) } else { String::new() };
        let niveis = if self.liga("cat_concatenar", true) || deitado { None } else { d.niveis.first().filter(|x| x.len() > 1).map(Vec::len) };
        let maxl = d.cats.iter().map(|c| larg(c, cpx)).fold(0.0, f64::max); let folga = if (rot && !deitado) || totais && !deitado { 7.0 + rpx } else { 8.0 };
        let (mut ml, mut mr, mut mb) = (4.0, 10.0, 4.0); let mut mt = folga; let mut gira = false;
        if deitado {
            mt = 4.0; if tem_cat { ml = (maxl + 10.0).min(w * 0.38) } if tem_val { mb = vpx + 9.0 }
            if rot && !emp && !matches!(txt(self.f, "rot_pos"), "dentro" | "centro" | "base") { mr = cols.iter().flat_map(|s| s.val.iter().flatten().map(|x| larg(&self.valor_rot(*x, &s.fmt), rpx))).fold(0.0, f64::max) + 8.0 } if totais { mr = (0..n).map(|i| larg(&self.valor_rot(soma(i), &f0), rpx)).fold(0.0, f64::max) + 10.0 }
        } else {
            if tem_val { ml = rm.iter().map(|m| larg(m, vpx)).fold(0.0, f64::max) + 10.0 } if sec { mr = rm2.iter().map(|m| larg(m, vpx)).fold(26.0, f64::max) + 14.0 } if !t2.is_empty() { mr += 16.0 }
            if self.liga("rotulos_serie", false) && so_linha { mr = mr.max(d.series.iter().map(|s| larg(&s.nome, rpx)).fold(0.0, f64::max).min(w * 0.3) + 14.0) }
        }
        if !ty.is_empty() { ml += 16.0 }
        let pw = (w - ml - mr).max(10.0); let banda_h = pw / nn;
        if !deitado && tem_cat { let cabe = maxl + 6.0 <= banda_h; gira = niveis.is_none() && !cabe && !so_linha && banda_h >= 16.0 && maxl > 20.0; mb = if let Some(k) = niveis { k as f64 * (cpx + 5.0) + 4.0 } else if gira { maxl.min(80.0) * 0.6 + cpx + 5.0 } else { cpx + 9.0 } }
        if !tx.is_empty() { mb += 16.0 }
        let (px, py, ph) = (x0 + ml, y0 + mt, (h - mt - mb).max(10.0)); let banda = if deitado { ph / nn } else { banda_h };
        let inv = self.liga("y_inverter", false); let e = Escala { a, b, log, inv, ini: if deitado { px } else { py }, tam: if deitado { pw } else { ph }, deitado }; let e2 = Escala { a: sa, b: sb, log: false, inv: self.liga("y2_inverter", false), ini: py, tam: ph, deitado: false };
        // ---- fundo da área de plotagem
        let img = txt(self.f, "area_imagem").to_owned(); if super::imagem_ok(&img) { let op = 1.0 - self.n("area_transp").unwrap_or(0.0).clamp(0.0, 100.0) / 100.0; let _ = write!(self.o.s, r#"<image class="plot" x="{px:.1}" y="{py:.1}" width="{pw:.1}" height="{ph:.1}" opacity="{op}" preserveAspectRatio="none" href="{img}"/>"#); }
        // ---- grade e eixo de valores
        let gc = self.cor_f("grade_cor", &self.t.grade); let gl = self.n("grade_largura").unwrap_or(1.0).clamp(0.5, 10.0); let gx = format!(r#"class="gd" stroke-width="{gl}" {}"#, tracos(txt(self.f, "grade_estilo"), gl)); let grade = self.liga("grade", true) && (!deitado || tem_val) && !faixas;
        for (m, r) in mk.iter().zip(&rm) { let p = e.em(*m); if deitado { if grade { self.o.l(p, py, p, py + ph, &gc, &gx) } if tem_val { self.o.t(p, py + ph + vpx + 3.0, r, vpx, &vcor, "middle", r#"class="ev""#) } } else { if grade { self.o.l(px, p, px + pw, p, &gc, &gx) } if tem_val { self.o.t(px - 6.0, p + vpx * 0.36, r, vpx, &vcor, "end", r#"class="ev""#) } } }
        for (m, r) in mk2.iter().zip(&rm2) { self.o.t(px + pw + 6.0, e2.em(*m) + vpx * 0.36, r, vpx, &vcor, "start", r#"class="ev2""#) }
        let categorico = txt(self.f, "tipo_x") == "categorico"; let tempo = d.datas.as_ref().filter(|_| so_linha && !categorico && n > 1);
        let cx = |i: usize| -> f64 { if deitado { return py + (i as f64 + 0.5) * banda } match tempo { Some(ds) => { let (p, q) = (ds[0].min(ds[n - 1]), ds[0].max(ds[n - 1])); px + 6.0 + (ds[i] - p) / (q - p).max(1e-9) * (pw - 12.0) } _ => px + (i as f64 + 0.5) * banda } };
        if self.liga("grade_v", false) && !deitado { for i in 0..n { let x = cx(i); self.o.l(x, py, x, py + ph, &gc, &gx.replace("\"gd\"", "\"gv\"")) } } if self.liga("grade_v", false) && deitado { for i in 0..n { let y = cx(i); self.o.l(px, y, px + pw, y, &gc, &gx.replace("\"gd\"", "\"gv\"")) } }
        // ---- rótulos das categorias
        if tem_cat && n > 0 {
            if deitado { if banda >= cpx { for i in 0..n { self.o.t(px - 6.0, cx(i) + cpx * 0.36, &corta(&d.cats[i], cpx, ml - 8.0 - if ty.is_empty() { 0.0 } else { 16.0 }), cpx, &ccor, "end", "") } } }
            else if let Some(k) = niveis {
                // um nível por linha; os de fora aparecem uma vez por trecho igual
                for z in 0..k { let y = py + ph + cpx + 3.0 + (k - 1 - z) as f64 * (cpx + 5.0); let mut i = 0; while i < n { let mut j = i; while j + 1 < n && d.niveis[j + 1][..=z] == d.niveis[i][..=z] { j += 1 } let (p, q) = (cx(i) - banda / 2.0, cx(j) + banda / 2.0); self.o.t((p + q) / 2.0, y, &corta(&d.niveis[i][z], cpx, q - p - 2.0), cpx, &ccor, "middle", &format!(r#"class="nv{z}""#)); if z + 1 < k && j + 1 < n { self.o.l(q, py + ph, q, y + 3.0, &gc, "") } i = j + 1 } }
            }
            else if gira { for i in 0..n { let (x, yy) = (cx(i), py + ph + cpx + 1.0); self.o.t(x, yy, &corta(&d.cats[i], cpx, 80.0), cpx, &ccor, "end", &format!(r#"transform="rotate(-35 {x:.1} {yy:.1})""#)) } }
            else { let pula = (((maxl + 10.0) / banda).ceil() as usize).max(1); let pula = if tempo.is_some() { pula.max(((maxl + 12.0) * nn / pw).ceil() as usize) } else { pula }; let mut ult = -1e9; for i in (0..n).step_by(pula) { let x = cx(i); let k = larg(&d.cats[i], cpx); let x = x.max(px - ml + k / 2.0 + 2.0).min((px + pw + mr - k / 2.0).max(px)); if x - k / 2.0 < ult + 4.0 { continue } ult = x + k / 2.0; self.o.t(x, py + ph + cpx + 4.0, &d.cats[i], cpx, &ccor, "middle", "") } }
        }
        if !ty.is_empty() { let (x, yy) = (x0 + 11.0, py + ph / 2.0); self.o.t(x, yy, &ty, 11.0, &sub, "middle", &format!(r#"class="tv" transform="rotate(-90 {x:.1} {yy:.1})""#)) }
        if !t2.is_empty() { let (x, yy) = (x0 + w - 4.0, py + ph / 2.0); self.o.t(x, yy, &t2, 11.0, &sub, "middle", &format!(r#"class="tv2" transform="rotate(-90 {x:.1} {yy:.1})""#)) }
        if !tx.is_empty() { self.o.t(px + pw / 2.0, y0 + h - 4.0, &tx, 11.0, &sub, "middle", r#"class="th""#) }
        let ap = self.apagado(); let rp = txt(self.f, "rot_pos").to_owned(); let rc = cor_ok(txt(self.f, "rot_cor")).map(str::to_owned);
        let area_q = Quadro { px, py, pw, ph, a, b, deitado }; if !faixas && !cem { self.referencias(&area_q, false, &|v| e.em(v), None, &[]) }
        // ---- colunas e barras
        if faixas { self.faixas(&cols, px, py, pw, ph, rot, rpx) }
        else if !cols.is_empty() {
            let k = if emp { 1 } else { cols.len() }; let kk = k as f64; let g = if k > 1 { self.n("espaco_series").unwrap_or(2.0).clamp(-20.0, 40.0) } else { 0.0 };
            let ocupa = self.n("espaco").map(|x| 1.0 - x.clamp(0.0, 95.0) / 100.0); let teto = if ocupa.is_some() { f64::MAX } else if k == 1 { if deitado { 28.0 } else { 40.0 } } else { 24.0 };
            let lw = ((banda * ocupa.unwrap_or(0.72) - g * (kk - 1.0)) / kk).clamp(1.0, teto); let tot = lw * kk + g * (kk - 1.0); let base0 = 0f64.clamp(a, b);
            for i in 0..n {
                let (mut p, mut q) = (0.0, 0.0); let ulti = |pos: bool| cols.iter().rposition(|s| v(s, i).is_some_and(|x| if pos { x > 0.0 } else { x < 0.0 })); let (up, un) = (ulti(true), ulti(false));
                for (j, s) in cols.iter().enumerate() {
                    let Some(x) = v(s, i) else { continue }; let c = self.cor_ponto(s, i); let m = Self::marca(i, si(s)); let u0 = cx(i) - tot / 2.0 + if emp { 0.0 } else { j as f64 * (lw + g) };
                    let (v0, v1) = if emp { if x >= 0.0 { p += x; (p - x, p) } else { q += x; (q - x, q) } } else { (base0, x) };
                    let (pa, pb) = (e.em(v0), e.em(v1)); let vao = if emp && v0 != 0.0 && (pb - pa).abs() > 3.0 { 2.0 * (pb - pa).signum() } else { 0.0 }; let pa = pa + vao; let (ini, alt) = (pa.min(pb), (pb - pa).abs().max(if x != 0.0 { 0.8 } else { 0.0 }));
                    let ponta = if emp && Some(j) != up && Some(j) != un { ' ' } else { match (deitado, pb < pa) { (false, true) => 'c', (false, false) => 'b', (true, true) => 'e', _ => 'd' } };
                    let bl = |g: &mut Self, ini: f64, alt: f64, ex: &str| if deitado { g.o.barra(ini, u0, alt, lw, &c, ponta, ex) } else { g.o.barra(u0, ini, lw, alt, &c, ponta, ex) };
                    bl(self, ini, alt, &format!("{m} {ap}"));
                    if let Some(z) = s.dest.as_ref().and_then(|z| z[i]) { let r = (z / s.val[i].filter(|x| *x != 0.0).unwrap_or(1.0)).clamp(0.0, 1.0); bl(self, if pb < pa { ini + alt * (1.0 - r) } else { ini }, alt * r, &m) }
                    if !emp { if let Some(Some((p, q))) = s.erro.as_ref().map(|z| z[i]) { self.erro_barra(s, u0 + lw / 2.0, e.em(p), e.em(q), deitado, &c) } }
                    if !rot || self.da_serie(s, "rotulos") == &Value::Bool(false) { continue }
                    let t = if cem { fmt::formatar(&V::Num(x), "0%") } else { self.valor_rot(x, s.fm(i)) }; let tw = larg(&t, rpx); let dentro = emp || matches!(rp.as_str(), "dentro" | "centro" | "base"); let meio = u0 + lw / 2.0; let cr = rc.clone().unwrap_or_else(|| if dentro && self.f["rot_fundo"].is_null() { sobre(&c).into() } else { texto.clone() });
                    let sobe = pb < pa; // a ponta fica para cima (ou para a esquerda, deitado)
                    if deitado { if dentro { if tw + 8.0 < alt && lw >= rpx - 2.0 { let (x, an) = match rp.as_str() { "dentro" if sobe => (ini + 5.0, "start"), "dentro" => (ini + alt - 5.0, "end"), "base" if sobe => (ini + alt - 5.0, "end"), "base" => (ini + 5.0, "start"), _ => (ini + alt / 2.0, "middle") }; self.rotulo(x, meio + rpx * 0.36, &t, rpx, &cr, an) } } else if lw >= rpx - 2.0 { let (x, an) = if sobe && x < 0.0 { (e.em(0.0) + 5.0, "start") } else if sobe { (ini - 5.0, "end") } else { (ini + alt + 5.0, "start") }; self.rotulo(x, meio + rpx * 0.36, &t, rpx, &cr, an) } }
                    else if dentro { if alt > rpx + 4.0 && tw < banda - 2.0 && tw < lw + 14.0 { let y = match rp.as_str() { "dentro" if sobe => ini + rpx + 2.0, "dentro" => ini + alt - 4.0, "base" if sobe => ini + alt - 4.0, "base" => ini + rpx + 2.0, _ => ini + alt / 2.0 + rpx * 0.36 }; self.rotulo(meio, y, &t, rpx, &cr, "middle") } }
                    else if tw < (lw + g).max(banda / kk) + 2.0 { self.rotulo(meio, if sobe { ini - 4.0 } else { ini + alt + rpx + 1.0 }, &t, rpx, &cr, "middle") }
                }
                if totais { let t = self.valor_rot(p + q, &f0); if deitado { let x = e.em(p) + 5.0; self.o.t(x, cx(i) + rpx * 0.36, &t, rpx, &texto, "start", r#"class="tot" font-weight="600""#) } else { let y = e.em(p); self.o.t(cx(i), if inv { y + rpx + 2.0 } else { y - 4.0 }, &t, rpx, &texto, "middle", r#"class="tot" font-weight="600""#) } }
            }
            let z = e.em(base0); if deitado { self.o.l(z, py, z, py + ph, &sub, r#"stroke-opacity="0.5""#) } else { self.o.l(px, z, px + pw, z, &sub, r#"stroke-opacity="0.5""#) }
        }
        // ---- linhas e áreas
        let mut ac = vec![0.0; n]; let ls_emp = area && emp; let el = if sec { e2 } else { e }; let zero = if sec { 0f64.clamp(sa, sb) } else { 0f64.clamp(a, b) }; let mut fins: Vec<(f64, f64, String, String)> = vec![];
        for s in &lins {
            let c = self.cor(s); let base = ac.clone(); let sj = si(s);
            let mut pts: Vec<Option<(f64, f64, f64)>> = vec![]; for i in 0..n { pts.push(match v(s, i) { Some(x) => { if ls_emp { ac[i] += x } let t = if ls_emp { ac[i] } else { x }; Some((cx(i), el.livre(t), el.livre(if ls_emp { base[i] } else { zero }))) } None if ls_emp => Some((cx(i), el.livre(ac[i]), el.livre(base[i]))), None => None }) }
            let lg = self.da_serie(s, "linha_largura").as_f64().unwrap_or(2.0).clamp(0.0, 20.0); let modo = self.da_serie(s, "interpolacao").as_str().unwrap_or("").to_owned(); let est = self.da_serie(s, "linha_estilo").as_str().unwrap_or("").to_owned(); let tr = tracos_de(&est, self.da_serie(s, "linha_tracos").as_str().unwrap_or(""), lg, self.liga("linha_escala", false)); let cap = match txt(self.f, "linha_ponta") { "reta" => "butt", "quadrada" => "square", "redonda" => "round", _ if est == "pontilhada" || est == "tracejada" => "butt", _ => "round" };
            let dentro = |y: f64| y >= py - 0.6 && y <= py + ph + 0.6; let corta_l = pts.iter().flatten().any(|p| !dentro(p.1)); if corta_l { let _ = write!(self.o.s, r##"<clipPath id="q{px:.0}_{py:.0}_{pw:.0}_{ph:.0}"><rect x="{px:.1}" y="{py:.1}" width="{pw:.1}" height="{ph:.1}"/></clipPath><g clip-path="url(#q{px:.0}_{py:.0}_{pw:.0}_{ph:.0})">"##); }
            if let Some(z) = s.erro.as_ref().filter(|_| !emp) { self.erro_faixa(s, &pts, z, &|v| el.livre(v), &c) }
            if d.anomalias.len() == n && so_linha { let o = &self.f["anomalias"]; let k = cor_ok(txt(o, "faixa_cor")).unwrap_or("#8a8a8a").to_owned(); let op = 1.0 - o["faixa_transp"].as_f64().unwrap_or(80.0).clamp(0.0, 100.0) / 100.0; let b: Vec<(f64, f64, f64)> = (0..n).filter_map(|i| d.anomalias[i].map(|x| (cx(i), el.livre(x.1), el.livre(x.2)))).collect(); self.banda(&b, &format!(r#"class="fan" fill="{k}" fill-opacity="{op}" pointer-events="none""#)) }
            if d.previsao.len() == n && so_linha { let o = self.f["previsao"].clone(); let k = cor_ok(txt(&o, "cor")).unwrap_or(&c).to_owned(); let op = 1.0 - o["faixa_transp"].as_f64().unwrap_or(75.0).clamp(0.0, 100.0) / 100.0; let z: Vec<(usize, (f64, f64, f64))> = d.previsao.iter().enumerate().filter_map(|(i, x)| x.map(|x| (i, x))).collect(); if o["faixa"] != false { let fc = cor_ok(txt(&o, "faixa_cor")).unwrap_or(&k).to_owned(); self.banda(&z.iter().map(|(i, x)| (cx(*i), el.livre(x.1), el.livre(x.2))).collect::<Vec<_>>(), &format!(r#"class="fpr" fill="{fc}" fill-opacity="{op}" pointer-events="none""#)) } let lp = o["largura"].as_f64().unwrap_or(2.0).clamp(0.5, 20.0); let q: Vec<(f64, f64)> = z.iter().map(|(i, x)| (cx(*i), el.livre(x.0))).collect(); self.o.p(&caminho(&q, ""), &format!(r#"class="prev" fill="none" stroke="{k}" stroke-width="{lp}" {}"#, tracos(match txt(&o, "estilo") { "" => "tracejada", "solida" => "", x => x }, lp))) }
            // cor por trecho: um degradê com cortes secos, no meio do caminho entre os pontos
            let tinta = if s.cores.iter().any(Option::is_some) { let xs: Vec<f64> = pts.iter().enumerate().map(|(i, _)| cx(i)).collect(); let (p, q) = (px, px + pw); let mut g = String::new(); for i in 0..n { let k = s.cores.get(i).cloned().flatten().unwrap_or(c.clone()); let (l, r) = (if i == 0 { p } else { (xs[i - 1] + xs[i]) / 2.0 }, if i + 1 == n { q } else { (xs[i] + xs[i + 1]) / 2.0 }); let _ = write!(g, r#"<stop offset="{:.4}" stop-color="{k}"/><stop offset="{:.4}" stop-color="{k}"/>"#, (l - p) / (q - p), (r - p) / (q - p)); } use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); (&g, p.to_bits(), q.to_bits()).hash(&mut h); let id = format!("t{:x}", h.finish()); let _ = write!(self.o.s, r#"<linearGradient id="{id}" gradientUnits="userSpaceOnUse" x1="{p:.1}" y1="0" x2="{q:.1}" y2="0">{g}</linearGradient>"#); format!("url(#{id})") } else { c.clone() };
            for q in pts.split(|p| p.is_none()) {
                let q: Vec<_> = q.iter().flatten().copied().collect(); if q.is_empty() { continue } let d1 = caminho(&q.iter().map(|p| (p.0, p.1)).collect::<Vec<_>>(), &modo);
                if area || s.area { let op = self.n("area_preenche_transp").map(|x| 1.0 - x.clamp(0.0, 100.0) / 100.0).unwrap_or(if ls_emp { 0.55 } else { 0.12 }); let d2 = caminho(&q.iter().rev().map(|p| (p.0, p.2)).collect::<Vec<_>>(), if ls_emp { &modo } else { "" }); self.o.p(&format!("{d1}L{}z", &d2[1..]), &format!(r#"class="ar" fill="{tinta}" fill-opacity="{op}""#)) }
                if lg > 0.0 { self.o.p(&d1, &format!(r#"class="ln" fill="none" stroke="{tinta}" stroke-width="{lg}" stroke-linejoin="round" stroke-linecap="{cap}" {tr} {ap}"#)) }
            }
            if corta_l { self.o.s += "</g>" }
            let (mf, mt, mc) = (self.da_serie(s, "marcador_forma").as_str().unwrap_or("").to_owned(), self.da_serie(s, "marcador_tamanho").as_f64().unwrap_or(8.0).clamp(1.0, 60.0) / 2.0, self.da_serie(s, "marcador_cor").as_str().and_then(cor_ok).unwrap_or(&c).to_owned()); let com_m = self.da_serie(s, "marcadores").as_bool().unwrap_or(n <= 24); let com_r = rot && self.f["series"][&s.nome]["rotulos"] != Value::Bool(false);
            for (i, p) in pts.iter().enumerate() {
                let (Some((x, yv, _)), Some(val)) = (p, v(s, i)) else { continue }; if !dentro(*yv) { continue } let bd = format!(r#"stroke="{fundo}" stroke-width="2""#);
                let mc = s.cores.get(i).cloned().flatten().unwrap_or_else(|| mc.clone());
                if let Some(Some((p, q))) = s.erro.as_ref().filter(|_| !emp).map(|z| z[i]) { self.erro_barra(s, *x, el.em(p), el.em(q), false, &c) }
                if com_m { let t = marcador(&mf, *x, *yv, mt, &mc, &format!("{bd} {ap}")); self.o.s += &t }
                if let Some(z) = s.dest.as_ref().and_then(|z| z[i]) { let t = marcador(&mf, *x, el.em(z), mt + 1.0, &mc, &bd); self.o.s += &t }
                if let Some(Some((.., true))) = d.anomalias.get(i).copied() { let o = &self.f["anomalias"]; let k = cor_ok(txt(o, "cor")).unwrap_or("#dc3c3d").to_owned(); let r = o["tamanho"].as_f64().unwrap_or(12.0).clamp(2.0, 60.0) / 2.0; let g = o["rotacao"].as_f64().unwrap_or(0.0); let bc = cor_ok(txt(o, "borda_cor")).unwrap_or(&fundo).to_owned(); let fm = match txt(o, "forma") { "" => "losango", x => x }.to_owned(); let t = marcador(&fm, *x, *yv, r, &k, &format!(r#"data-an="{i}" stroke="{bc}" stroke-width="1.5" transform="rotate({g} {x:.1} {yv:.1})""#)); self.o.s += &t }
                let _ = write!(self.o.s, r#"<circle cx="{x:.1}" cy="{yv:.1}" r="9" fill="{c}" fill-opacity="0" {}/>"#, Self::marca(i, sj));
                if com_r && (larg("0.000 mil", rpx) < banda || i == 0 || i + 1 == n) { let t = if cem { fmt::formatar(&V::Num(val), "0%") } else { self.valor_rot(val, s.fm(i)) }; let cr = rc.clone().unwrap_or_else(|| texto.clone()); self.rotulo(*x, if rp == "abaixo" { yv + rpx + 8.0 } else { yv - 9.0 }, &t, rpx, &cr, "middle") }
            }
            if let Some((x, y, b0)) = pts.iter().rev().flatten().next() { let y = if ls_emp { (y + b0) / 2.0 } else { *y }; if dentro(y) { fins.push((*x, y, s.nome.clone(), c)) } }
        }
        if self.liga("rotulos_serie", false) && so_linha { fins.sort_by(|a, b| a.1.total_cmp(&b.1)); let mut u = f64::MIN; for (x, y, t, c) in fins { let yy = y.max(u + rpx + 2.0); u = yy; let cs = if self.liga("rotulos_serie_cor", true) { c } else { texto.clone() }; if self.liga("rotulos_serie_fundo", false) { let k = larg(&t, rpx) + 8.0; self.o.r(x + 6.0, yy - rpx * 0.6, k, rpx * 1.3, &mistura(&cs, &fundo, 0.85), r#"rx="3""#) } self.o.t(x + 10.0, yy + rpx * 0.36, &corta(&t, rpx, x0 + w - x - 12.0), rpx, &cs, "start", r#"class="sr" font-weight="600""#) } }
        if !faixas && !cem { self.referencias(&area_q, true, &|v| e.em(v), None, &[]) }
    }
    /// Área entre duas linhas: (x, y de baixo, y de cima).
    fn banda(&mut self, b: &[(f64, f64, f64)], ex: &str) { if b.len() < 2 { return } let l = |v: Vec<(f64, f64)>| v.iter().map(|p| format!("{:.1} {:.1}", p.0, p.1)).collect::<Vec<_>>().join("L"); self.o.p(&format!("M{}L{}z", l(b.iter().map(|p| (p.0, p.2)).collect()), l(b.iter().rev().map(|p| (p.0, p.1)).collect())), ex) }
    fn op_erro(&self, s: &Serie) -> Value { let e = &self.f["erros"]; if e[&s.nome].is_object() { e[&s.nome].clone() } else { e["*"].clone() } }
    fn erro_barra(&mut self, s: &Serie, x: f64, p: f64, q: f64, deitado: bool, cor: &str) {
        let o = self.op_erro(s); if o["barra"] == false { return } let c = cor_ok(txt(&o, "cor")).unwrap_or(&mistura(cor, "#000000", 0.45)).to_owned(); let l = o["largura"].as_f64().unwrap_or(1.5).clamp(0.5, 20.0); let t = o["tamanho"].as_f64().unwrap_or(8.0).clamp(0.0, 60.0) / 2.0; let ex = format!(r#"class="err" pointer-events="none" stroke-width="{l}""#); let mut ls = vec![(x, p, x, q)]; match txt(&o, "marcador") { "nenhum" => {} "" | "traco" => ls.extend([(x - t, p, x + t, p), (x - t, q, x + t, q)]), f => { let f = if f == "circulo" { "" } else { f }.to_owned(); for y in [p, q] { let (a, b) = if deitado { (y, x) } else { (x, y) }; let k = marcador(&f, a, b, t.max(1.0), &c, r#"class="erm" pointer-events="none""#); self.o.s += &k } } }
        if let Some(b) = o["borda"].as_f64().filter(|b| *b > 0.0) { let bc = cor_ok(txt(&o, "borda_cor")).unwrap_or(&self.t.fundo).to_owned(); let ex = format!(r#"class="erb" pointer-events="none" stroke-width="{}""#, l + 2.0 * b.min(10.0)); for (a, b, c2, d) in &ls { if deitado { self.o.l(*b, *a, *d, *c2, &bc, &ex) } else { self.o.l(*a, *b, *c2, *d, &bc, &ex) } } }
        for (a, b, c2, d) in ls { if deitado { self.o.l(b, a, d, c2, &c, &ex) } else { self.o.l(a, b, c2, d, &c, &ex) } }
    }
    /// Faixa de erro em volta da linha: área, linhas ou as duas; o rótulo mostra os limites.
    fn erro_faixa(&mut self, s: &Serie, pts: &[Option<(f64, f64, f64)>], z: &[Option<(f64, f64)>], y: &dyn Fn(f64) -> f64, cor: &str) {
        let o = self.op_erro(s); let q: Vec<(f64, f64, f64)> = pts.iter().zip(z).filter_map(|(p, e)| Some((p.as_ref()?.0, y(e.as_ref()?.0), y(e.as_ref()?.1)))).collect(); let c = cor_ok(txt(&o, "faixa_cor")).unwrap_or(cor).to_owned(); let op = 1.0 - o["faixa_transp"].as_f64().unwrap_or(80.0).clamp(0.0, 100.0) / 100.0; let f = txt(&o, "faixa").to_owned();
        if f == "area" || f == "ambos" { self.banda(&q, &format!(r#"class="fer" fill="{c}" fill-opacity="{op}" pointer-events="none""#)) } if f == "linhas" || f == "ambos" { for k in 0..2 { let l: Vec<(f64, f64)> = q.iter().map(|p| (p.0, if k == 0 { p.1 } else { p.2 })).collect(); self.o.p(&caminho(&l, ""), &format!(r#"class="fel" fill="none" stroke="{c}" stroke-width="1" stroke-dasharray="4 3" pointer-events="none""#)) } }
        if o["rotulo"] == true { let k = self.t.sub.clone(); for (p, e) in q.iter().zip(z.iter().flatten()) { let (a, b) = (self.valor_rot(e.0, &s.fmt), self.valor_rot(e.1, &s.fmt)); self.o.t(p.0, p.1 + 12.0, &a, 10.0, &k, "middle", r#"class="erl""#); self.o.t(p.0, p.2 - 4.0, &b, 10.0, &k, "middle", r#"class="erl""#) } }
    }
    /// Faixas: em cada período a maior série fica no topo e fitas ligam as posições.
    #[allow(clippy::too_many_arguments)]
    fn faixas(&mut self, ss: &[&Serie], px: f64, py: f64, pw: f64, ph: f64, rot: bool, rpx: f64) {
        let n = self.d.cats.len(); let val = |s: &Serie, i: usize| s.val[i].unwrap_or(0.0).max(0.0); let mx = (0..n).map(|i| ss.iter().map(|s| val(s, i)).sum::<f64>()).fold(0.0, f64::max).max(1e-12);
        let esp = self.n("faixa_espaco").unwrap_or(5.0).clamp(0.0, 50.0) / 100.0 * ph / ss.len().max(1) as f64; let util = (ph - esp * (ss.len().max(1) - 1) as f64).max(1.0); let banda = pw / n.max(1) as f64; let lw = banda * (1.0 - self.n("espaco").unwrap_or(60.0).clamp(0.0, 95.0) / 100.0);
        let mut pos = vec![vec![(0.0, 0.0); ss.len()]; n]; // (topo, altura)
        for (i, l) in pos.iter_mut().enumerate() { let mut o: Vec<usize> = (0..ss.len()).collect(); o.sort_by(|x, y| val(ss[*x], i).total_cmp(&val(ss[*y], i))); let mut y = py + ph; for j in o { let h = val(ss[j], i) / mx * util; y -= h; l[j] = (y, h); if h > 0.0 { y -= esp } } }
        let op = 1.0 - self.n("faixa_transp").unwrap_or(30.0).clamp(0.0, 100.0) / 100.0; let borda = self.liga("faixa_borda", false); let da_serie = txt(self.f, "faixa_cor") != "cinza"; let ap = self.apagado();
        for (j, s) in ss.iter().enumerate() { let c = self.cor(s); let cf = if da_serie { c.clone() } else { "#8a8a8a".into() };
            for i in 1..n { let ((y1, h1), (y2, h2)) = (pos[i - 1][j], pos[i][j]); if h1 <= 0.0 || h2 <= 0.0 { continue } let (xa, xb) = (px + (i as f64 - 0.5) * banda + lw / 2.0, px + (i as f64 + 0.5) * banda - lw / 2.0); let m = (xa + xb) / 2.0; let _ = write!(self.o.s, r#"<path class="fx" d="M{xa:.1} {y1:.1}C{m:.1} {y1:.1} {m:.1} {y2:.1} {xb:.1} {y2:.1}V{:.1}C{m:.1} {:.1} {m:.1} {:.1} {xa:.1} {:.1}z" fill="{cf}" fill-opacity="{:.2}"/>"#, y2 + h2, y2 + h2, y1 + h1, y1 + h1, op * 0.6);
                if borda { let k = mistura(&cf, "#000000", 0.35); for (p, q) in [(y1, y2), (y1 + h1, y2 + h2)] { self.o.p(&format!("M{xa:.1} {p:.1}C{m:.1} {p:.1} {m:.1} {q:.1} {xb:.1} {q:.1}"), &format!(r#"class="fb" fill="none" stroke="{k}""#)) } } } }
        for (j, s) in ss.iter().enumerate() { let c = self.cor(s); let k = self.d.series.iter().position(|x| std::ptr::eq(x, *s)).unwrap_or(j);
            for (i, l) in pos.iter().enumerate() { let (y, h) = l[j]; if h <= 0.0 { continue } let x = px + (i as f64 + 0.5) * banda - lw / 2.0; let m = Self::marca(i, k); self.o.r(x, y, lw, h, &c, &format!(r#"rx="2" {m} {ap}"#)); if let Some(z) = s.dest.as_ref().and_then(|z| z[i]) { let r = (z / val(s, i).max(1e-12)).clamp(0.0, 1.0); self.o.r(x, y + h * (1.0 - r), lw, h * r, &c, &format!(r#"rx="2" {m}"#)) } if rot { let t = self.valor_rot(val(s, i), s.fm(i)); if h > rpx + 2.0 && larg(&t, rpx) < banda { let q = if larg(&t, rpx) < lw { sobre(&c).to_owned() } else { self.t.texto.clone() }; self.rotulo(x + lw / 2.0, y + h / 2.0 + rpx * 0.36, &t, rpx, &q, "middle") } } } }
    }
}
struct Lim { a: f64, b: f64, mk: Vec<f64>, sa: f64, sb: f64, mk2: Vec<f64>, log: bool, f0: String }

#[cfg(test)]
mod t {
    use super::super::{consulta::{Dados, Serie}, grafico::{Tema, desenhar}};
    use serde_json::{Value, json};
    fn dados(s: &[(&str, &[f64])]) -> Dados { let n = s[0].1.len(); Dados { cats: (0..n).map(|i| format!("C{i}")).collect(), series: s.iter().enumerate().map(|(i, x)| Serie { nome: x.0.into(), val: x.1.iter().map(|v| Some(*v)).collect(), cor: i, fmt: "#,##0".into(), ..Default::default() }).collect(), ..Default::default() } }
    fn faz(t: &str, d: &Dados, f: Value) -> String { desenhar(t, d, &f, 600.0, 400.0, &Tema::de(&json!({}))) }
    /// Números do contorno de cada marca, na ordem do desenho: (x0, y0, x1, y1).
    fn caixas(s: &str) -> Vec<(f64, f64, f64, f64)> {
        s.split('<').filter(|x| x.contains("class=\"m\"")).map(|x| {
            let g = |k: &str| x.split_once(&format!(" {k}=\"")).and_then(|y| y.1.split('"').next()).unwrap_or("").to_owned();
            if x.starts_with("rect") { let n = |k: &str| g(k).parse::<f64>().unwrap(); return (n("x"), n("y"), n("x") + n("width"), n("y") + n("height")) } if x.starts_with("circle") { let n = |k: &str| g(k).parse::<f64>().unwrap(); return (n("cx"), n("cy"), n("cx"), n("cy")) }
            // caminho da barra: M absoluto e o resto relativo
            let d = g("d"); let (mut px, mut py) = (0.0, 0.0); let mut b = (f64::MAX, f64::MAX, f64::MIN, f64::MIN); let mut c = ' '; let mut ns: Vec<f64> = vec![]; let mut cur = String::new();
            let mut fecha = |c: char, ns: &mut Vec<f64>| { match c { 'M' => { px = ns[0]; py = ns[1] } 'h' => px += ns[0], 'v' => py += ns[0], 'q' => { px += ns[2]; py += ns[3] } _ => return } b = (b.0.min(px), b.1.min(py), b.2.max(px), b.3.max(py)); ns.clear() };
            for k in d.chars().chain(['z']) { if k.is_ascii_alphabetic() || k == ' ' || (k == '-' && !cur.is_empty()) { if !cur.is_empty() { ns.push(cur.parse().unwrap()); cur.clear() } if k.is_ascii_alphabetic() { fecha(c, &mut ns); c = k } else if k == '-' { cur.push(k) } } else { cur.push(k) } } b
        }).collect()
    }
    fn perto(a: f64, b: f64) -> bool { (a - b).abs() < 2.6 }
    #[test]
    fn alturas_seguem_os_valores() {
        let d = dados(&[("A", &[10.0, 20.0]), ("B", &[30.0, 20.0])]); let f = json!({"legenda": "nao"});
        // agrupadas: a altura é proporcional ao valor
        let c = caixas(&faz("colunas", &d, f.clone())); let alt = |i: usize| c[i].3 - c[i].1; assert!(perto(alt(1), alt(0) * 3.0) && perto(alt(2), alt(0) * 2.0), "{c:?}"); assert!(c[0].2 < c[1].0 + 0.1);
        // empilhadas: B começa onde A termina
        let c = caixas(&faz("colunas_empilhadas", &d, f.clone())); assert!(perto(c[1].3, c[0].1) && perto(c[0].0, c[1].0), "{c:?}"); assert!(perto(c[1].3 - c[1].1, (c[0].3 - c[0].1) * 3.0));
        // 100%: as duas pilhas têm a mesma altura e A vai de 25% a 50%
        let c = caixas(&faz("colunas_100", &d, f.clone())); let tot = c[0].3 - c[1].1; assert!(perto(tot, c[2].3 - c[3].1) && perto((c[0].3 - c[0].1) / tot * 100.0, 25.0) && perto((c[2].3 - c[2].1) / tot * 100.0, 50.0), "{c:?}");
        // barras: o mesmo, na horizontal
        let c = caixas(&faz("barras", &d, f.clone())); let l = |i: usize| c[i].2 - c[i].0; assert!(perto(l(1), l(0) * 3.0) && c[1].1 >= c[0].3, "{c:?}");
        let c = caixas(&faz("barras_empilhadas", &d, f.clone())); assert!(perto(c[1].0, c[0].2) && perto(c[0].1, c[1].1), "{c:?}"); let c = caixas(&faz("barras_100", &d, f.clone())); assert!(perto(c[1].2, c[3].2) && perto(c[2].2 - c[2].0, (c[3].2 - c[2].0) / 2.0), "{c:?}");
        // linha: y desce conforme o valor sobe; área empilhada soma; área 100% termina no topo
        let c = caixas(&faz("linha", &d, f.clone())); assert!(perto(c[0].1 - c[1].1, (c[0].1 - c[2].1) / 2.0) && perto(c[1].1, c[3].1), "{c:?}"); assert!(faz("area", &d, f.clone()).matches("class=\"ar\"").count() == 2);
        let c = caixas(&faz("area_empilhada", &d, f.clone())); assert!(perto(c[2].1, c[3].1) && c[1].1 < c[0].1, "a soma dá 40 nos dois: {c:?}"); let c = caixas(&faz("area_100", &d, f)); assert!(perto(c[2].1, c[3].1) && c[2].1 < 20.0 && c[1].1 < c[0].1, "{c:?}");
    }
    #[test]
    fn combinados_e_segundo_eixo() {
        let mut d = dados(&[("A", &[10.0, 20.0]), ("B", &[30.0, 20.0]), ("L", &[1000.0, 2000.0])]); d.series[2].linha = true;
        let c = caixas(&faz("combo", &d, json!({"legenda": "nao"}))); let s = faz("combo", &d, json!({"legenda": "nao", "eixo_secundario": true})); let c2 = caixas(&s); assert!(c[0].3 - c[0].1 < 5.0 && c2[0].3 - c2[0].1 > 60.0, "com o segundo eixo as colunas voltam a aparecer"); assert!(s.contains("class=\"ev2\""));
        let c = caixas(&faz("combo_empilhado", &d, json!({"legenda": "nao", "eixo_secundario": true}))); assert!(perto(c[1].3, c[0].1), "{c:?}");
        let s = faz("combo", &d, json!({"eixo_secundario": true, "eixos_iguais": true, "titulo_y2": "Meta"})); let r = |k: &str| s.split(&format!("class=\"{k}\">")).skip(1).map(|x| x.split('<').next().unwrap().to_owned()).collect::<Vec<_>>(); assert_eq!(r("ev"), r("ev2")); assert!(s.contains("Meta"));
        let s = faz("combo", &d, json!({"eixo_secundario": true, "y2_min": 0, "y2_max": 4000, "val2_unidade": "mil"})); assert!(s.contains(">4 mil<"), "{s}");
    }
    #[test]
    fn eixo_de_valores() {
        let d = dados(&[("A", &[10.0, 1000.0])]); let c = caixas(&faz("linha", &d, json!({"y_log": true}))); let (a, b) = (c[0].1, c[1].1); let s = faz("linha", &d, json!({"y_log": true})); assert!(s.contains(">10<") && s.contains(">100<") && s.contains(">1.000<") && a - b > 200.0, "{s}");
        // com zero nos dados a escala continua linear
        assert_eq!(faz("linha", &dados(&[("A", &[0.0, 1000.0])]), json!({"y_log": true})), faz("linha", &dados(&[("A", &[0.0, 1000.0])]), json!({})));
        let c = caixas(&faz("colunas", &d, json!({"y_inverter": true}))); assert!(perto(c[0].1, c[1].1) && c[1].3 > c[0].3, "cresce para baixo: {c:?}");
        let c = caixas(&faz("barras", &d, json!({"y_inverter": true, "rotulos": false}))); assert!(perto(c[0].2, c[1].2) && c[1].0 < c[0].0, "{c:?}");
        let s = faz("colunas", &d, json!({"y_min": 200, "y_max": 800, "val_unidade": "mil", "val_casas": 2, "titulo_y": "Vendas", "titulo_y_estilo": "ambos", "val_cor": "#ff0000", "val_tamanho": 15})); assert!(s.contains(">0,20 mil<") && s.contains(">0,80 mil<") && s.contains("Vendas (milhares)") && s.contains(r##"font-size="15" fill="#ff0000""##), "{s}");
        assert!(faz("colunas", &d, json!({"val_unidade": "mil", "titulo_y": "Vendas", "titulo_y_estilo": "unidade"})).contains(">milhares<"));
        let s = faz("barras", &d, json!({"titulo_x": "Valor", "titulo_y": "Item", "y_min": 100, "eixo_x": true})); assert!(s.contains(">Valor<") && s.contains(">Item<") && !s.contains("class=\"ev\">0<"), "{s}");
    }
    #[test]
    fn categorias_grade_e_colunas() {
        let mut d = dados(&[("A", &[10.0, 20.0, 5.0, 8.0])]); d.cats = ["2024 Jan", "2024 Fev", "2025 Jan", "2025 Fev"].map(String::from).to_vec(); d.niveis = [["2024", "Jan"], ["2024", "Fev"], ["2025", "Jan"], ["2025", "Fev"]].iter().map(|x| x.map(String::from).to_vec()).collect();
        let s = faz("colunas", &d, json!({"cat_concatenar": false})); assert_eq!((s.matches(">2024<").count(), s.matches(">Jan<").count()), (1, 2)); assert!(faz("colunas", &d, json!({})).contains(">2024 Jan<"));
        let s = faz("colunas", &d, json!({"grade_cor": "#112233", "grade_estilo": "tracejada", "grade_largura": 2, "grade_v": true})); assert!(s.contains(r##"stroke="#112233" class="gd" stroke-width="2" stroke-dasharray="8 6""##) && s.matches("class=\"gv\"").count() == 4, "{s}"); assert!(!faz("colunas", &d, json!({"grade": false})).contains("class=\"gd\""));
        let lg = |e: i32| { let c = caixas(&faz("colunas", &d, json!({"espaco": e}))); c[0].2 - c[0].0 }; assert!(lg(0) > lg(50) * 1.9 && lg(50) > lg(80) * 2.0);
        let e = dados(&[("A", &[1.0]), ("B", &[2.0])]); let vao = |x: i32| { let c = caixas(&faz("colunas", &e, json!({"espaco_series": x}))); c[1].0 - c[0].2 }; assert!(perto(vao(20) - vao(2), 18.0));
        let s = faz("colunas", &d, json!({"area_imagem": "data:image/png;base64,AAAA", "area_transp": 40})); assert!(s.contains(r#"opacity="0.6""#) && s.contains("data:image/png;base64,AAAA")); assert!(!faz("colunas", &d, json!({"area_imagem": "http://x/a.png\" onload=\"x"})).contains("onload"));
        let mut t = dados(&[("A", &[1.0, 2.0, 3.0])]); t.datas = Some(vec![0.0, 1.0, 10.0]); let g = |f: Value| { let c = caixas(&faz("linha", &t, f)); (c[1].0 - c[0].0) / (c[2].0 - c[0].0) }; assert!((g(json!({})) - 0.1).abs() < 0.01 && (g(json!({"tipo_x": "categorico"})) - 0.5).abs() < 0.01);
    }
    #[test]
    fn linhas_marcadores_e_rotulos() {
        let d = dados(&[("A", &[10.0, 40.0, 20.0]), ("B", &[5.0, 5.0, 9.0])]); let ln = |f: Value| faz("linha", &d, f).split('<').filter(|x| x.contains("class=\"ln\"")).map(str::to_owned).collect::<Vec<_>>();
        let z = faz("linha", &d, json!({"y_min": 400, "marcadores": true})); assert!(z.contains("<clipPath") && z.contains("</g>")); assert!(z.matches("r=\"9\"").count() < faz("linha", &d, json!({"marcadores": true})).matches("r=\"9\"").count());
        let l = ln(json!({"linha_largura": 5, "linha_estilo": "tracejada", "series": {"B": {"linha_largura": 1, "linha_estilo": "propria", "linha_tracos": "6 2 1", "interpolacao": "degrau"}}})); assert!(l[0].contains(r#"stroke-width="5""#) && l[0].contains(r#"dasharray="20 15""#) && l[1].contains(r#"stroke-width="1""#) && l[1].contains(r#"dasharray="6.0 2.0 1.0""#), "{l:?}"); assert_eq!((l[0].matches('L').count(), l[1].matches('L').count()), (2, 6));
        let l = ln(json!({"linha_estilo": "propria", "linha_tracos": "3 1", "linha_escala": true, "linha_largura": 4, "linha_ponta": "quadrada"})); assert!(l[0].contains(r#"dasharray="12.0 4.0""#) && l[0].contains(r#"linecap="square""#)); for m in ["suave", "cardinal"] { assert!(ln(json!({"interpolacao": m}))[0].matches('C').count() == 2, "{m}") }
        // a curva suave não passa do maior ponto
        let p = super::caminho(&[(0.0, 0.0), (10.0, 0.0), (20.0, 50.0), (30.0, 50.0)], "suave"); assert!(p.contains("C3.3 0.0 6.7 0.0 10.0 0.0") && p.ends_with("50.0 30.0 50.0"), "{p}");
        for (f, k) in [("quadrado", "h12.0v12.0"), ("losango", "L"), ("triangulo", "L"), ("cruz", "h"), ("xis", "rotate(45")] { let s = faz("linha", &d, json!({"marcador_forma": f, "marcador_tamanho": 12, "marcador_cor": "#010203"})); assert!(s.split('<').any(|x| x.contains("#010203") && x.contains(k)), "{f} {s}") }
        assert!(faz("linha", &d, json!({"marcador_tamanho": 20})).contains(r#"r="10.0""#));
        let s = faz("colunas", &d, json!({"rotulos": true, "rot_unidade": "mil", "rot_casas": 3, "rot_cor": "#123456", "rot_fundo": "#eeeeee", "rot_tamanho": 9})); assert!(s.contains("0,040 mil") && s.contains(r##"font-size="9" fill="#123456""##) && s.contains(r##"fill="#eeeeee""##), "{s}");
        let y = |p: &str| { let s = faz("colunas", &dados(&[("A", &[40.0])]), json!({"rotulos": true, "rot_pos": p, "eixo_y": false})); let t = s.split("<text").find(|x| x.contains(">40<")).unwrap(); t.split("y=\"").nth(1).unwrap().split('"').next().unwrap().parse::<f64>().unwrap() }; assert!(y("") < y("dentro") && y("dentro") < y("centro") && y("centro") < y("base"));
        let s = faz("colunas_empilhadas", &d, json!({"rotulos_total": true})); let t: Vec<_> = s.split("class=\"tot\"").skip(1).map(|x| x.split('>').nth(1).unwrap().split('<').next().unwrap()).collect(); assert_eq!(t, ["15", "45", "29"]); assert!(faz("barras_empilhadas", &d, json!({"rotulos_total": true})).contains("class=\"tot\""));
        let s = faz("linha", &d, json!({"rotulos_serie": true, "legenda": "nao", "rotulos_serie_fundo": true})); assert_eq!(s.matches("class=\"sr\"").count(), 2); assert!(s.contains(">A<") && s.contains(">B<"));
        let s = faz("colunas", &d, json!({"rotulos": true, "series": {"B": {"rotulos": false}}})); assert!(s.contains(">40<") && !s.contains(">9<"));
    }
    #[test]
    fn faixas_trocam_de_posicao() {
        let d = dados(&[("A", &[10.0, 30.0]), ("B", &[20.0, 5.0])]); let c = caixas(&faz("faixas", &d, json!({}))); assert!(c[2].1 < c[0].1 && c[1].1 < c[3].1, "o maior fica em cima: {c:?}"); assert!(perto(c[1].3 - c[1].1, (c[0].3 - c[0].1) * 3.0));
        let s = faz("faixas", &d, json!({})); assert!(s.matches("class=\"fx\"").count() == 2 && s.contains(r#"fill-opacity="0.42""#) && !s.contains("class=\"fb\"")); let s = faz("faixas", &d, json!({"faixa_transp": 0, "faixa_borda": true, "faixa_cor": "cinza"})); assert!(s.contains(r#"fill-opacity="0.60""#) && s.matches("class=\"fb\"").count() == 4 && s.contains(r##"class="fx""##) && s.contains("#8a8a8a"));
        let vao = |e: i32| { let c = caixas(&faz("faixas", &d, json!({"faixa_espaco": e}))); c[0].1 - c[2].3 }; assert!(vao(0).abs() < 1.0 && vao(20) > 15.0);
    }
    #[test]
    fn referencias_erros_e_previsao() {
        let d = dados(&[("A", &[10.0, 20.0, 60.0, 30.0]), ("B", &[5.0, 5.0, 5.0, 5.0])]); let s = faz("colunas", &d, json!({"referencias": [{"tipo": "min"}, {"tipo": "max"}, {"tipo": "mediana"}, {"tipo": "percentil", "percentil": 25, "nome": "Q1"}, {"tipo": "media", "serie": "B"}, {"tipo": "y", "valor": 90, "nome": "Teto", "sombra": "depois", "cor": "#123456", "transp": 50, "estilo": "solida", "rot_conteudo": "nome", "frente": false}, {"tipo": "x", "valor": "C2"}, {"tipo": "tendencia", "ligada": false}]}));
        for k in [">Mínimo: 10<", ">Máximo: 60<", ">Mediana: 25<", ">Q1: 18<", ">Média: 5<", ">Teto<", ">C2<", "class=\"som\"", "stroke=\"#123456\" class=\"ref\" data-ref=\"y\" stroke-width=\"1.5\" stroke-opacity=\"0.5\"", ">100<"] { assert!(s.contains(k), "{k}\n{s}") } assert!(!s.contains("class=\"tend\"")); assert!(s.find(">Teto<") < s.find("class=\"m\"") && s.find(">Máximo").unwrap() > s.rfind("class=\"m\"").unwrap(), "atrás e na frente");
        // deitado: a referência fica em pé; tendência por série
        let b = faz("barras", &d, json!({"linhas_constantes": [{"valor": 30, "nome": "Meta"}]})); let l = b.split('<').find(|x| x.contains("data-ref=\"y\"")).unwrap(); let g = |k: &str| l.split_once(&format!(" {k}=\"")).unwrap().1.split('"').next().unwrap().to_owned(); assert_eq!(g("x1"), g("x2")); assert_eq!(faz("linha", &d, json!({"referencias": [{"tipo": "tendencia", "serie": "*"}]})).matches("class=\"tend\"").count(), 2); assert_eq!(faz("linha", &d, json!({"referencias": [{"tipo": "tendencia", "combinar": true}]})).matches("class=\"tend\"").count(), 1);
        // barras de erro e faixa
        let mut e = dados(&[("A", &[10.0, 20.0, 30.0])]); e.series[0].erro = Some(vec![Some((5.0, 15.0)), None, Some((25.0, 95.0))]); let s = faz("colunas", &e, json!({"erros": {"*": {"cor": "#abcdef"}}})); assert_eq!(s.matches("class=\"err\"").count(), 6); assert!(s.contains(">100<") && s.contains("#abcdef")); let s = faz("linha", &e, json!({"erros": {"A": {"barra": false, "faixa": "ambos", "rotulo": true}}})); assert!(!s.contains("class=\"err\"") && s.contains("class=\"fer\"") && s.matches("class=\"fel\"").count() == 2 && s.contains(">95<")); assert_eq!(faz("linha", &e, json!({"erros": {"A": {"marcador": "circulo", "borda": 1}}})).matches("class=\"erm\"").count(), 4);
        // previsão, anomalia e cor por trecho
        let mut p = dados(&[("A", &[10.0, 20.0, 30.0, 40.0, 50.0])]); super::super::analise::aplicar(&mut p, &json!({"previsao": {"ligada": true, "comprimento": 3}})); assert_eq!(p.cats.len(), 8); assert!((p.previsao[7].unwrap().0 - 80.0).abs() < 1.0); let s = faz("linha", &p, json!({"previsao": {"cor": "#00aa11"}})); assert!(s.contains("class=\"prev\"") && s.contains("class=\"fpr\"") && s.contains(">+3<") && s.contains("#00aa11"));
        let mut a = dados(&[("A", &[10.0, 11.0, 10.0, 90.0, 11.0, 10.0, 11.0, 10.0])]); super::super::analise::aplicar(&mut a, &json!({"anomalias": {"ligada": true}})); let s = faz("linha", &a, json!({"anomalias": {"cor": "#ff00ff", "forma": "triangulo", "rotacao": 45}})); assert_eq!(s.matches("data-an=").count(), 1); assert!(s.contains("data-an=\"3\"") && s.contains("class=\"fan\"") && s.contains("rotate(45")); let mut c = dados(&[("A", &[1.0, 2.0])]); c.series[0].cores = vec![Some("#010101".into()), Some("#020202".into())]; let s = faz("linha", &c, json!({})); assert!(s.contains("<linearGradient") && s.contains("url(#t")); assert!(faz("colunas", &c, json!({})).contains("#020202"));
    }
}
