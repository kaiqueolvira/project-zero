//! Desenhado por cima da forma: gráficos de dados, marcas do BPMN e campos das entidades de banco.
use super::pagina::{faixa, numero, txt};
use crate::{cena::desenho::{self, Cena}, comum::{self as k, b, esc, lista, n, t}};
use serde_json::Value;

/// Gráfico de dados que vale para a forma: o escolhido nela ou o do desenho.
pub fn gd_de<'a>(d: &'a Value, o: &Value) -> &'a Value { if let Some(x) = o["gdUsa"].as_str() { if let Some(g) = lista(&d["gds"]).iter().find(|g| g["nome"] == x) { return g } } &d["gd"] }
pub fn decora(d: &Value, c: &Cena, o: &Value) -> String { let mut s = String::new(); if o["bpmn"].is_object() { s += &bpmn(c, o) } if o["er"].is_object() { s += &er(c, o) } if o["planta"].is_object() { s += &planta(o) } s + &dados(d, c, o) }
fn letra(c: &Cena, x: f64, y: f64, tam: f64, cor: &str, anc: &str, neg: bool, s: &str) -> String { format!("<text x=\"{x:.1}\" y=\"{y:.1}\" font-family=\"{}\" font-size=\"{tam}\" fill=\"{cor}\" text-anchor=\"{anc}\"{}>{}</text>", esc(&c.familia("@c")), if neg { " font-weight=\"bold\"" } else { "" }, esc(s)) }

// ---------- gráficos de dados ----------
/// Desenho de cada ícone dos conjuntos: (cor, caminho no quadro de -6 a 6, vazado).
fn icone(conj: &str, i: usize) -> (&'static str, &'static str, bool) {
    let c = ["#D13438", "#F2A100", "#107C10"][i.min(2)]; match conj {
        "setas" => (c, ["M0 6L-5 0H-2V-6H2V0H5Z", "M6 0L0 -5V-2H-6V2H0V5Z", "M0 -6L-5 0H-2V6H2V0H5Z"][i.min(2)], true), "bandeiras" => (c, "M-4 -6V6H-3V1H5L3 -2.5L5 -6Z", true), "sinais" => (c, ["M-6 6L0 -5L6 6Z", "M0 -6L6 0L0 6L-6 0Z", "M-6 0A6 6 0 1 1 6 0A6 6 0 1 1 -6 0"][i.min(2)], true),
        "rostos" => (c, ["M-6 0A6 6 0 1 1 6 0A6 6 0 1 1 -6 0M-2.4 -2V-1.4M2.4 -2V-1.4M-3 3.4Q0 .8 3 3.4", "M-6 0A6 6 0 1 1 6 0A6 6 0 1 1 -6 0M-2.4 -2V-1.4M2.4 -2V-1.4M-3 2.6H3", "M-6 0A6 6 0 1 1 6 0A6 6 0 1 1 -6 0M-2.4 -2V-1.4M2.4 -2V-1.4M-3 1.8Q0 4.6 3 1.8"][i.min(2)], false),
        "fases" => ("#4472C4", ["M-6 0A6 6 0 1 1 6 0A6 6 0 1 1 -6 0", "M0 -6A6 6 0 0 1 0 6Z", "M0 -6A6 6 0 1 1 -.01 -6Z"][i.min(2)], i > 0), _ => (c, ["M-3 -3L3 3M3 -3L-3 3", "M0 -3.4V.8M0 2.6V3", "M-3.2 .2L-1 2.6L3.4 -2.4"][i.min(2)], false) }
}
fn dados(d: &Value, c: &Cena, o: &Value) -> String {
    let gd = gd_de(d, o); if gd["ligado"] == false || o["gd"] == false || !o["dadosForma"].is_object() || !o["x1"].is_null() { return String::new() } let (x, y, w, h) = desenho::envolve(o); let geral = o["gdPos"].as_str().or(gd["pos"].as_str()).unwrap_or("dir"); let gs: Vec<&Value> = lista(&gd["itens"]).iter().filter(|g| g["tipo"] != "cor" && !o["dadosForma"][t(g, "campo")].is_null()).collect(); let f = c.familia("@c"); let (tx, _) = c.cor("@tx1"); let mut s = String::new(); let alt = |g: &Value| if t(g, "tipo") == "medidor" { 30. } else { 15. };
    for pos in ["dir", "esq", "cima", "baixo", "dentro"] { let v: Vec<&&Value> = gs.iter().filter(|g| o["gdPos"].as_str().or(g["pos"].as_str().filter(|p| !p.is_empty())).unwrap_or(geral) == pos).collect(); if v.is_empty() { continue } let tot: f64 = v.iter().map(|g| alt(g)).sum(); let (px, mut py) = match pos { "esq" => (x - 98., y + (h - tot) / 2.), "baixo" => (x + w / 2. - 46., y + h + 4.), "cima" => (x + w / 2. - 46., y - tot - 4.), "dentro" => (x + 5., y + h - tot - 3.), _ => (x + w + 6., y + (h - tot) / 2.) };
        for g in v { let v = &o["dadosForma"][t(g, "campo")]; let cor = c.cor(&faixa(g, v).unwrap_or_else(|| g["cor"].as_str().unwrap_or("@ac1").to_string())).0; let rot = |x: f64, s: &str, cor: &str| format!("<text x=\"{x:.1}\" y=\"{:.1}\" font-family=\"{}\" font-size=\"8\" fill=\"{cor}\">{}</text>", py + 10.5, esc(&f), esc(s)); let nx = numero(v); let (mi, ma) = (n(g, "min").unwrap_or(0.), n(g, "max").unwrap_or(100.)); let q = nx.map_or(0., |v| ((v - mi) / (ma - mi).abs().max(1e-9)).clamp(0., 1.)); let rotulo = if b(g, "rotulo") { format!("{}: {}", t(g, "campo"), txt(v)) } else { txt(v) }; match t(g, "tipo") {
            "barra" => { s += &format!("<rect x=\"{px:.1}\" y=\"{:.1}\" width=\"58\" height=\"9\" rx=\"1.5\" fill=\"#FFFFFF\" stroke=\"#8A8A8A\" stroke-width=\".6\"/><rect data-barra=\"{q:.3}\" x=\"{px:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"9\" rx=\"1.5\" fill=\"{cor}\"/>", py + 3., py + 3., 58. * q); s += &rot(px + 62., &txt(v), &tx) }
            // Velocímetro: meio círculo com ponteiro.
            "medidor" => { let a = std::f64::consts::PI * (1. - q); let (cx, cy) = (px + 22., py + 24.); let arco = |q: f64| { let a = std::f64::consts::PI * (1. - q); format!("M{:.1} {cy:.1}A20 20 0 0 1 {:.1} {:.1}", cx - 20., cx + 20. * a.cos(), cy - 20. * a.sin()) }; s += &format!("<path d=\"{}\" fill=\"none\" stroke=\"#D9D9D9\" stroke-width=\"5\"/><path data-medidor=\"{q:.3}\" d=\"{}\" fill=\"none\" stroke=\"{cor}\" stroke-width=\"5\"/><path d=\"M{cx:.1} {cy:.1}L{:.1} {:.1}\" stroke=\"#444444\" stroke-width=\"1.4\"/>", arco(1.), arco(q), cx + 15. * a.cos(), cy - 15. * a.sin()); s += &letra(c, px + 48., py + 22., 8., &tx, "start", false, &rotulo) }
            "termometro" => { s += &format!("<path d=\"M{:.1} {:.1}H{:.1}\" stroke=\"#D9D9D9\" stroke-width=\"5\" stroke-linecap=\"round\"/><path data-termometro=\"{q:.3}\" d=\"M{:.1} {:.1}h{:.1}\" stroke=\"{cor}\" stroke-width=\"5\" stroke-linecap=\"round\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"{cor}\"/>", px + 6., py + 7.5, px + 56., px + 6., py + 7.5, 50. * q, px + 5., py + 7.5); s += &rot(px + 62., &txt(v), &tx) }
            "estrelas" => { let k = q * 5.; for i in 0..5 { let cheia = k >= i as f64 + 0.5; let (cx, cy) = (px + 6. + i as f64 * 12., py + 7.5); let pts: Vec<String> = (0..10).map(|j| { let r = if j % 2 == 0 { 5.5 } else { 2.3 }; let a = std::f64::consts::PI * (j as f64 / 5. - 0.5); format!("{:.1} {:.1}", cx + r * a.cos(), cy + r * a.sin()) }).collect(); s += &format!("<path{} d=\"M{}Z\" fill=\"{}\" stroke=\"#C58B00\" stroke-width=\".5\"/>", if cheia { " data-estrela=\"1\"" } else { "" }, pts.join("L"), if cheia { "#F2B200" } else { "#FFFFFF" }) } }
            "andamento" => { let a = std::f64::consts::TAU * q - std::f64::consts::FRAC_PI_2; let (cx, cy) = (px + 7., py + 7.5); s += &format!("<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"6\" fill=\"#FFFFFF\" stroke=\"{cor}\" stroke-width=\".8\"/>"); s += &if q > 0.999 { format!("<circle data-andamento=\"1\" cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"6\" fill=\"{cor}\"/>") } else { format!("<path data-andamento=\"{q:.3}\" d=\"M{cx:.1} {cy:.1}V{:.1}A6 6 0 {} 1 {:.1} {:.1}Z\" fill=\"{cor}\"/>", cy - 6., (q > 0.5) as u8, cx + 6. * a.cos(), cy + 6. * a.sin()) }; s += &rot(px + 17., &rotulo, &tx) }
            "icone" => { let ic = nx.map(|v| if let (Some(a), Some(z)) = (n(g, "min"), n(g, "max")) { if v < a { 0 } else if v < z { 1 } else { 2 } } else { 1 }).unwrap_or(match txt(v).to_lowercase().as_str() { "sim" | "ok" | "concluído" | "pronto" | "alto" => 2, "não" | "atrasado" | "erro" | "parado" | "baixo" => 0, _ => 1 }); let conj = t(g, "conj"); let (c1, d1, cheio) = icone(conj, ic); let base = conj.is_empty() || conj == "semaforo"; s += &format!("<g data-icone=\"{}{ic}\" transform=\"translate({:.1} {:.1})\">{}<path d=\"{d1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\"/></g>", if base { "semaforo" } else { conj }, px + 6., py + 7.5, if base { format!("<circle r=\"6\" fill=\"{c1}\"/>") } else { String::new() }, if cheio { c1 } else { "none" }, if base { "#FFFFFF" } else { c1 }, if cheio { 0. } else { 1.5 }); s += &rot(px + 16., &rotulo, &tx) }
            _ => { let r = if g["rotulo"] == false { txt(v) } else { format!("{}: {}", t(g, "campo"), txt(v)) }; let lw = 8. + k::fonte(&f, false, false).largura(&r, 8.) as f64; s += &format!("<rect x=\"{px:.1}\" y=\"{:.1}\" width=\"{lw:.1}\" height=\"13\" rx=\"2\" fill=\"#FFFFFF\" fill-opacity=\".92\" stroke=\"{cor}\" stroke-width=\".8\"/>", py + 1.); s += &rot(px + 4., &r, "#222222") } } py += alt(g) } }
    s
}

// ---------- BPMN ----------
/// Caminhos num quadro de 12 × 12.
fn sinal(q: &str) -> Option<&'static str> { Some(match q {
    "mensagem" | "envio" | "recepcao" => "M1 2.5H11V9.5H1ZM1 2.5L6 6.5L11 2.5", "tempo" => "M6 1A5 5 0 1 1 5.99 1M6 3V6L8.2 7.2", "sinal" => "M6 1.5L11 10H1Z", "condicional" => "M2 1H10V11H2ZM3.5 3.5H8.5M3.5 6H8.5M3.5 8.5H8.5", "erro" => "M1 10L4 2L7.5 8L11 1.5L8 10.5L4.5 5Z", "escalada" => "M6 1L10 11L6 7L2 11Z", "cancelar" => "M2 2L10 10M10 2L2 10", "compensacao" => "M6 2V10L1 6ZM11 2V10L6 6Z", "ligacao" => "M1 4H7V1.5L11 6L7 10.5V8H1Z", "terminar" => "M6 1.5A4.5 4.5 0 1 1 5.99 1.5Z", "multiplo" => "M6 1L11 4.8L9 10.8H3L1 4.8Z", "multiploPar" => "M4.5 1H7.5V4.5H11V7.5H7.5V11H4.5V7.5H1V4.5H4.5Z",
    "usuario" => "M6 1.2A2.3 2.3 0 1 1 5.99 1.2M1.5 11C1.5 7.5 3.5 6.3 6 6.3S10.5 7.5 10.5 11Z", "servico" => "M6 3.5A2.5 2.5 0 1 1 5.99 3.5M6 .8V2.5M6 9.5V11.2M.8 6H2.5M9.5 6H11.2M2.3 2.3L3.5 3.5M8.5 8.5L9.7 9.7M9.7 2.3L8.5 3.5M3.5 8.5L2.3 9.7", "manual" => "M1 5L5 2H7L5.5 4H11V5.5H7M11 5.5V7H7M10.5 7V8.5H7M10 8.5V10H4L1 8.5Z", "script" => "M3 1H10C8.5 3 10.5 5 9 7S9 10 10 11H3C1.5 9.5 3.5 7.5 2.5 5.5S1.5 2.5 3 1M4 4H8M4 6.3H7.6M4 8.6H8", "regra" => "M1 2H11V10H1ZM1 4.5H11M4 4.5V10M1 7.2H11",
    "padrao" => "M8.5 10A4.5 4.5 0 1 0 3.5 10M3.5 10V7.4M3.5 10H1", "paralelo" => "M3 1.5V10.5M6 1.5V10.5M9 1.5V10.5", "sequencia" => "M1.5 3H10.5M1.5 6H10.5M1.5 9H10.5", "mais" => "M1 1H11V11H1ZM6 3V9M3 6H9", "adhoc" => "M1 7.5C3 3.5 4.5 4.5 6 6S9 8.5 11 4.5", "complexo" => "M6 .5V11.5M.5 6H11.5M2.1 2.1L9.9 9.9M9.9 2.1L2.1 9.9", _ => return None }) }
fn bpmn(c: &Cena, o: &Value) -> String {
    let q = &o["bpmn"]; let (x, y, w, h) = desenho::caixa(o); let cor = c.cor(o["linha"]["c"].as_str().unwrap_or("@tx1")).0; let mut s = String::new(); let mut poe = |nome: &str, cx: f64, cy: f64, tam: f64, cheio: bool| if let Some(d) = sinal(nome) { let e = tam / 12.; s += &format!("<path data-bpmn=\"{nome}\" transform=\"translate({:.2} {:.2}) scale({e:.3})\" d=\"{d}\" fill=\"{}\" fill-opacity=\"{}\" stroke=\"{}\" stroke-width=\"1\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>", cx - tam / 2., cy - tam / 2., if cheio { &cor } else { "#FFFFFF" }, if cheio { 1. } else { 0. }, if cheio && ["envio", "mensagem"].contains(&nome) { "#FFFFFF" } else { &cor }) };
    match t(q, "tipo") {
        "atividade" => { let ta = t(q, "tarefa"); poe(ta, x + 11., y + 11., 12., ta == "envio"); let mut m: Vec<&str> = vec![]; let la = t(q, "laco"); if !la.is_empty() { m.push(la) } if b(q, "adhoc") { m.push("adhoc") } if b(q, "comp") { m.push("compensacao") } if b(q, "sub") && !b(q, "expandido") { m.push("mais") } let l = m.len() as f64 * 13.; for (i, z) in m.iter().enumerate() { poe(z, x + w / 2. - l / 2. + 6.5 + i as f64 * 13., y + h - 8., 10., false) } if t(q, "especial") == "transacao" { s += &format!("<rect data-bpmn=\"transacao\" x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"6\" fill=\"none\" stroke=\"{cor}\" stroke-width=\"1\"/>", x + 3., y + 3., (w - 6.).max(1.), (h - 6.).max(1.)) } }
        "evento" => { let g = t(q, "gatilho"); poe(g, x + w / 2., y + h / 2., w.min(h) * 0.5, b(q, "lanca") || t(q, "momento") == "fim" || g == "terminar") }
        "gateway" => { let (cx, cy, r) = (x + w / 2., y + h / 2., w.min(h) / 2.); match t(q, "gateway") { "complexo" => poe("complexo", cx, cy, r * 0.9, false), z @ ("evento" | "eventoPar") => { poe(if z == "evento" { "multiplo" } else { "multiploPar" }, cx, cy, r * 0.55, false); s += &format!("<circle data-bpmn=\"roda\" cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{:.1}\" fill=\"none\" stroke=\"{cor}\"/>", r * 0.5) } _ => {} } }
        _ => {} } s
}

// ---------- planta baixa ----------
/// Vão branco onde a porta ou a janela corta a parede. A base do símbolo fica no eixo da parede.
fn planta(o: &Value) -> String {
    let p = &o["planta"]; let ty = t(p, "t"); if !["porta", "portaDupla", "abertura"].contains(&ty) || p["parede"].is_null() { return String::new() } let (x, y, w, h) = desenho::caixa(o); let e = n(p, "esp").unwrap_or(8.) + 1.; let yb = if ty == "abertura" { y + h / 2. } else { y + h };
    format!("<g transform=\"rotate({:.2} {:.2} {:.2})\"><rect data-planta=\"vao\" x=\"{x:.2}\" y=\"{:.2}\" width=\"{w:.2}\" height=\"{e:.2}\" fill=\"#FFFFFF\"/><path d=\"M{x:.2} {:.2}v{e:.2}M{:.2} {:.2}v{e:.2}\" stroke=\"#404040\" stroke-width=\".8\"/></g>", n(o, "rot").unwrap_or(0.), x + w / 2., y + h / 2., yb - e / 2., yb - e / 2., x + w, yb - e / 2.)
}

// ---------- entidade de banco ----------
pub const LINHA_ER: f64 = 13.;
fn er(c: &Cena, o: &Value) -> String {
    let e = &o["er"]; let (x, y, w, _) = desenho::caixa(o); let cor = c.cor(o["linha"]["c"].as_str().unwrap_or("@tx1")).0; let tx = c.cor("@tx1").0; let idef = t(e, "not") == "idef"; let mut s = String::new(); let topo = if idef { s += &letra(c, x, y - 4., 9.5, &tx, "start", true, t(e, "nome")); 3. } else { 20. }; let risco = |yy: f64| format!("<path data-er=\"risco\" d=\"M{x:.1} {yy:.1}h{w:.1}\" stroke=\"{cor}\" stroke-width=\".8\"/>"); if !idef { s += &risco(y + topo) }
    let cs = lista(&e["campos"]); let mut v: Vec<&Value> = cs.iter().filter(|c| b(c, "pk")).collect(); let np = v.len(); v.extend(cs.iter().filter(|c| !b(c, "pk"))); let mut yy = y + topo; for (i, q) in v.iter().enumerate() { if i == np && np > 0 { yy += 2.; s += &risco(yy); yy += 1. } let mut nm = t(q, "n").to_string(); if e["tipos"] != false && !t(q, "t").is_empty() { nm = format!("{nm}: {}", t(q, "t")) } if idef { if b(q, "fk") { nm += " (FK)" } if b(q, "un") { nm += " (AK1.1)" } } else { let m = [(b(q, "pk"), "PK"), (b(q, "fk"), "FK"), (b(q, "un"), "U")].iter().filter(|x| x.0).map(|x| x.1).collect::<Vec<_>>().join(","); if !m.is_empty() { s += &letra(c, x + 4., yy + 10., 7.5, &tx, "start", true, &m) } } s += &letra(c, x + if idef { 6. } else { 32. }, yy + 10., 8.5, &tx, "start", b(q, "nn"), &nm); yy += LINHA_ER } s
}
#[cfg(test)]
mod testes {
    use serde_json::json;
    #[test]
    fn diag_grafico_escolhido() {
        let d = json!({"gd":{"itens":[{"campo":"A"}]},"gds":[{"nome":"X","itens":[{"campo":"B"}]}]});
        assert_eq!(super::gd_de(&d, &json!({"gdUsa":"X"}))["itens"][0]["campo"], "B");
        assert_eq!(super::gd_de(&d, &json!({"gdUsa":"sumiu"}))["itens"][0]["campo"], "A");
        assert_eq!(super::gd_de(&d, &json!({}))["itens"][0]["campo"], "A");
    }
    #[test]
    fn diag_sinais_existem() { for s in ["mensagem", "tempo", "sinal", "condicional", "erro", "escalada", "cancelar", "compensacao", "ligacao", "multiplo", "multiploPar", "terminar", "usuario", "servico", "manual", "script", "regra", "envio", "recepcao", "padrao", "paralelo", "sequencia", "mais", "adhoc", "complexo"] { assert!(super::sinal(s).is_some(), "{s}") } }
}
