//! Desenhos do documento (formas, caixas de texto, SmartArt, WordArt, gráficos e imagens com efeito): lugar na página, SVG e DrawingML do Word.
//! O modelo dos objetos é o mesmo do Slides (`cena`); o nó `desenho` guarda `{objs, midia, w, h}` em pontos e o tamanho na tela em pixels.
use crate::{cena::{self, desenho as cd}, comum::{at, atn, b, cor6, desc, esc, filho, filhos, lista, n, t, xml, No, Partes, CAB}, slides::{grava as sg, le as sl}};
use serde_json::{json, Value};
use std::collections::HashMap;

/// Tema do documento (cores e fontes); sem escolha vale o claro.
pub fn tema(doc: &Value) -> Value { let q = &doc["attrs"]["conf"]["tema"]; if q["cores"].is_object() { let mut q = q.clone(); if !q["fontes"].is_object() { q["fontes"] = json!({"t":"Calibri Light","c":"Calibri"}) } q } else { cd::temas()[0].clone() } }

// ---------- lugar na página ----------
/// Onde o objeto fica. `modo`: linha, quadrado, justo, atraves, topo, atras ou frente. Medidas em pontos.
#[derive(Clone, Debug, PartialEq)]
pub struct Lugar { pub modo: String, pub hr: String, pub ha: String, pub x: f64, pub vr: String, pub va: String, pub y: f64, pub d: [f64; 4], pub lado: String, pub solto: bool, pub trava: bool, pub sem_sobre: bool, pub z: i64 }
pub const MODOS: [&str; 7] = ["linha", "quadrado", "justo", "atraves", "topo", "atras", "frente"];
pub fn lugar(a: &Value) -> Lugar {
    let p = &a["pos"]; let s = |k: &str, d: &str| p[k].as_str().unwrap_or(d).to_owned(); let g = |i: usize, d: f64| p["d"][i].as_f64().unwrap_or(d);
    let mut l = Lugar { modo: s("m", "linha"), hr: s("hr", "coluna"), ha: s("ha", ""), x: n(p, "x").unwrap_or(0.), vr: s("vr", "par"), va: s("va", ""), y: n(p, "y").unwrap_or(0.), d: [g(0, 0.), g(1, 9.), g(2, 0.), g(3, 9.)], lado: s("lado", "maior"), solto: b(p, "solto"), trava: b(p, "trava"), sem_sobre: b(p, "semSobre"), z: p["z"].as_i64().unwrap_or(0) };
    if !p.is_object() { let k = t(a, "ajuste"); if k == "esq" || k == "dir" { l.modo = "quadrado".into(); l.ha = k.into(); l.d = [0., 9., 6., 9.] } }
    if !MODOS.contains(&l.modo.as_str()) { l.modo = "linha".into() } l
}
/// Posição horizontal em relação à coluna. `col`: largura da coluna; `me`/`larg`: margem esquerda e largura da folha.
pub fn x_na_coluna(l: &Lugar, w: f64, col: f64, me: f64, util: f64, larg: f64) -> f64 {
    let (o, t) = match l.hr.as_str() { "pagina" => (-me, larg), "margem" => (0., util), _ => (0., col) };
    match l.ha.as_str() { "esq" => o, "centro" => o + (t - w) / 2., "dir" => o + t - w, _ => o + l.x }
}

// ---------- objetos ----------
fn escala_obj(o: &mut Value, kx: f64, ky: f64) {
    for (k, f) in [("x", kx), ("w", kx), ("x1", kx), ("x2", kx), ("y", ky), ("h", ky), ("y1", ky), ("y2", ky)] { if let Some(v) = n(o, k) { o[k] = json!(v * f) } }
    if let Some(v) = o["meio"].as_array_mut() { for p in v { for (i, f) in [(0, kx), (1, ky)] { if let Some(x) = p[i].as_f64() { p[i] = json!(x * f) } } } }
    if let Some(v) = o["objs"].as_array_mut() { for x in v { escala_obj(x, kx, ky) } }
}
/// Objetos do desenho no tamanho pedido (pontos). Texto e espessura de linha não mudam, como no Word.
pub fn objetos(o: &Value, w: f64, h: f64) -> Vec<Value> {
    let (w0, h0) = (n(o, "w").unwrap_or(w).max(0.1), n(o, "h").unwrap_or(h).max(0.1)); let (kx, ky) = (w / w0, h / h0); let mut v = lista(&o["objs"]).to_vec();
    if (kx - 1.).abs() > 0.001 || (ky - 1.).abs() > 0.001 { for x in &mut v { escala_obj(x, kx, ky) } } v
}
/// O desenho como `{objs, midia, w, h}`, também para a imagem com efeito (`fx`).
pub fn de_no(no: &Value) -> Value {
    let a = &no["attrs"]; if t(no, "type") != "imagem" { return a["o"].clone() }
    let (w, h) = medida(a); let mut o = a["fx"].clone(); if !o.is_object() { o = json!({}) } for (k, v) in [("id", json!("o1")), ("tipo", json!("imagem")), ("x", json!(0)), ("y", json!(0)), ("w", json!(w)), ("h", json!(h)), ("src", a["src"].clone())] { o[k] = v } if o["geo"].is_null() { o["geo"] = json!("rect") }
    if a["corte"].is_array() { o["corte"] = a["corte"].clone() } if let Some(r) = n(a, "rot").filter(|r| *r != 0.) { o["rot"] = json!(r) } json!({"objs":[o],"midia":{},"w":w,"h":h})
}
pub fn medida(a: &Value) -> (f64, f64) { (n(a, "w").unwrap_or(200.) * 0.75, n(a, "h").unwrap_or(150.) * 0.75) }
fn cena_do<'a>(o: &'a Value, tema: &'a Value, pref: &str) -> cd::Cena<'a> { let mut c = cd::Cena::nova(tema); c.midia = cena::midia_de(&o["midia"]); c.pref = pref.into(); c }
/// SVG do desenho com a origem no canto de cima, à esquerda.
pub fn svg(o: &Value, w: f64, h: f64, tema: &Value, pref: &str) -> String { let mut v = objetos(o, w, h); cd::religa(&mut v); cena_do(o, tema, pref).objetos(&v) }
/// Contorno para o texto correr justo: por faixa de altura, onde o desenho começa e termina.
pub fn contorno(o: &Value, w: f64, h: f64) -> Vec<(f64, f64)> {
    let ps: Vec<(f64, f64)> = objetos(o, w, h).iter().filter(|q| !b(q, "oculto")).flat_map(|q| if q["x1"].is_number() || q["tipo"] == "grupo" { let c = cd::envolve(q); vec![vec![(c.0, c.1), (c.0 + c.2, c.1), (c.0 + c.2, c.1 + c.3), (c.0, c.1 + c.3)]] } else { vec![cd::pontos_de(q)] }).flat_map(|v| { let k = v.len(); (0..k).flat_map(|i| { let (a, z) = (v[i], v[(i + 1) % k]); (0..12).map(move |j| (a.0 + (z.0 - a.0) * j as f64 / 12., a.1 + (z.1 - a.1) * j as f64 / 12.)) }).collect::<Vec<_>>() }).collect();
    let nf = 24usize; (0..nf).map(|i| { let (y0, y1) = (h * i as f64 / nf as f64, h * (i + 1) as f64 / nf as f64); ps.iter().filter(|p| p.1 >= y0 - 1. && p.1 <= y1 + 1.).fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0))) }).collect()
}
pub fn texto(o: &Value) -> String { fn vai(v: &[Value], s: &mut Vec<String>) { for o in v { let x = cena::letras::puro(&o["texto"]); if !x.trim().is_empty() { s.push(x) } vai(lista(&o["objs"]), s) } } let mut s = vec![]; vai(lista(&o["objs"]), &mut s); s.join("\n") }

/// Confere e completa um desenho vindo de fora: aceita objetos resumidos (texto em string, imagem por caminho) e ajusta a caixa.
pub fn prepara(objs: &[Value]) -> anyhow::Result<Value> {
    let mut v = vec![]; let mut m = json!({}); for x in objs { if x["tipo"] == "tabela" { anyhow::bail!("tabela não entra em desenho: use uma tabela do documento") } cena::opera(&mut v, &mut m, &json!({"op":"adicionar","objeto":x}))?; } if v.is_empty() { anyhow::bail!("o desenho não tem objetos") }
    Ok(ajusta(v, m))
}
/// Encosta os objetos na origem e mede a caixa que os contém.
pub fn ajusta(mut v: Vec<Value>, midia: Value) -> Value {
    let cx: Vec<_> = if v.len() == 1 { vec![cd::caixa(&v[0])] } else { v.iter().map(cd::envolve).collect() }; let r = cx.iter().fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |a, c| (a.0.min(c.0), a.1.min(c.1), a.2.max(c.0 + c.2), a.3.max(c.1 + c.3)));
    for x in &mut v { cena::move_obj(x, -r.0, -r.1) } json!({"objs":v,"midia":midia,"w":(r.2 - r.0).max(1.),"h":(r.3 - r.1).max(1.)})
}
/// Nó pronto para o modelo.
pub fn no(o: Value, pos: Value) -> Value { let (w, h) = (n(&o, "w").unwrap_or(100.), n(&o, "h").unwrap_or(100.)); json!({"type":"desenho","attrs":{"o":o,"w":w / 0.75,"h":h / 0.75,"alt":"","pos":pos}}) }

// ---------- gravação no .docx ----------
/// Tudo que os desenhos acrescentam ao pacote: mídias, gráficos e a cópia fiel para reabrir sem perda.
pub struct Pacote<'a> { pub pac: sg::Pac<'a>, pub fiel: Vec<(usize, String)> }
impl<'a> Pacote<'a> {
    pub fn novo(base: &'a Value) -> Pacote<'a> { Pacote { pac: sg::Pac::novo(base), fiel: vec![] } }
    /// Partes já com os nomes do Word, os tipos de conteúdo e a cópia fiel.
    pub fn partes(self) -> (Vec<(String, Vec<u8>)>, String, Option<String>) {
        let nm = |x: &str| x.replacen("ppt/", "word/", 1); let ct = self.pac.tipos.iter().map(|(k, v)| format!("<Override PartName=\"{}\" ContentType=\"{v}\"/>", nm(k))).collect(); let fiel = (!self.fiel.is_empty()).then(|| format!("{CAB}<d xmlns=\"urn:superoffice:texto\">{}</d>", self.fiel.iter().map(|(i, s)| format!("<o id=\"{i}\">{}</o>", esc(s))).collect::<String>()));
        (self.pac.partes.into_iter().map(|(k, d)| (nm(&k), d)).collect(), ct, fiel)
    }
}
/// Troca `m:chave` pelo conteúdo, para os desenhos dividirem um só pacote de mídias.
fn embute(v: &mut Value, m: &Value) { match v { Value::String(s) => if let Some(u) = s.strip_prefix("m:").and_then(|k| m[k].as_str()) { *s = u.into() }, Value::Array(a) => a.iter_mut().for_each(|x| embute(x, m)), Value::Object(o) => o.values_mut().for_each(|x| embute(x, m)), _ => {} } }
pub fn soma(s: &str) -> u64 { s.bytes().fold(0xcbf29ce484222325, |h, c| (h ^ c as u64).wrapping_mul(0x100000001b3)) }
/// XML de `<a:graphic>` do Word. `id` é o contador de ids do documento; `rel(tipo, alvo, fora)` registra a relação.
pub fn grafico(pk: &mut Pacote, o: &Value, (w, h): (f64, f64), tema: &Value, id: &mut usize, rel: &mut dyn FnMut(&str, &str, bool) -> String) -> anyhow::Result<String> {
    let mut v = objetos(o, w, h); cd::religa(&mut v); for x in &mut v { embute(x, &o["midia"]) }
    let mut ids: HashMap<String, u32> = HashMap::new(); fn anda(v: &[Value], ids: &mut HashMap<String, u32>, id: &mut usize) { for x in v { *id += 1; ids.insert(t(x, "id").into(), *id as u32); anda(lista(&x["objs"]), ids, id) } } anda(&v, &mut ids, id);
    let varios = v.len() > 1; if varios { v = vec![json!({"id":"_g","tipo":"grupo","objs":v})]; *id += 1; ids.insert("_g".into(), *id as u32); }
    let antes = pk.pac.partes.len(); let mut r = sg::Rels::default(); let x = pk.pac.objetos(&v, &ids, &mut r)?; let d = format!("<z {} xmlns:p14=\"http://schemas.microsoft.com/office/powerpoint/2010/main\">{x}</z>", sg::NS); let dx = xml(&d)?;
    let raiz = dx.root_element().children().find(|c| c.is_element()).ok_or_else(|| anyhow::anyhow!("desenho vazio"))?; let mut s = para_word(raiz, &d, tema, true);
    let mut novos = vec![]; for (i, (tp, alvo, fora)) in r.itens().iter().enumerate() { let novo = rel(tp, alvo.trim_start_matches("../"), *fora); novos.push(novo.clone()); s = s.replace(&format!("\"rId{}\"", i + 1), &format!("\"\u{1}{novo}\"")) } s = s.replace('\u{1}', ""); for (nm, d) in pk.pac.partes[antes..].iter_mut() { if nm.starts_with("ppt/diagrams/data") { let v = String::from_utf8_lossy(d).into_owned(); if let Some(q) = novos.get(4) { *d = crate::cena::smart::liga(&v, q).into_bytes() } } }
    let graf: String = pk.pac.partes[antes..].iter().filter(|p| p.0.contains("/charts/chart")).map(|p| String::from_utf8_lossy(&p.1).into_owned()).collect(); let mut fiel = o.clone(); fiel["w"] = json!(w); fiel["h"] = json!(h); fiel["objs"] = json!(objetos(o, w, h)); pk.fiel.push((*id, format!("{:x}|{}", soma(&(s.clone() + &graf)), fiel))); Ok(s)
}
fn cru<'a>(x: No, s: &'a str) -> &'a str { &s[x.range()] }
fn dentro(x: No, s: &str) -> String { x.children().map(|c| &s[c.range()]).collect() }
/// `p:sp` e parentes → `wps`, `wpg`, `pic` ou gráfico.
fn para_word(x: No, s: &str, tema: &Value, raiz: bool) -> String {
    let nv = |tag: &str| desc(x, "cNvPr").map(|c| { let q = |k: &str| at(c, k).map(|v| format!(" {k}=\"{}\"", esc(v))).unwrap_or_default(); format!("<{tag}{}{}{}{}/>", q("id"), q("name"), q("descr"), q("hidden")) }).unwrap_or_default();
    let gd = |uri: &str, c: String| if raiz { format!("<a:graphic><a:graphicData uri=\"{uri}\">{c}</a:graphicData></a:graphic>") } else { c };
    match x.tag_name().name() {
        "pic" => { let sp = filho(x, "spPr").map(|p| dentro(p, s)).unwrap_or_default(); let bf = filho(x, "blipFill").map(|p| dentro(p, s)).unwrap_or_default(); gd("http://schemas.openxmlformats.org/drawingml/2006/picture", format!("<pic:pic>{}{}</pic:pic>", format_args!("<pic:nvPicPr>{}<pic:cNvPicPr/></pic:nvPicPr>", nv("pic:cNvPr")), format_args!("<pic:blipFill>{bf}</pic:blipFill><pic:spPr>{sp}</pic:spPr>"))) }
        "sp" | "cxnSp" => {
            let sp = filho(x, "spPr").map(|p| dentro(p, s)).unwrap_or_default(); let caixa = desc(x, "cNvSpPr").and_then(|c| at(c, "txBox")) == Some("1"); let tb = filho(x, "txBody"); let ps = tb.map(|b| filhos(b, "p").map(|p| par_word(p, tema)).collect::<String>()).unwrap_or_default(); let vazio = tb.is_none_or(|b| !b.descendants().any(|d| d.has_tag_name("t") || d.tag_name().name() == "t" || d.tag_name().name() == "br"));
            let bp = tb.and_then(|b| filho(b, "bodyPr")).map(|b| cru(b, s).replacen("<a:bodyPr", "<wps:bodyPr", 1).replace("</a:bodyPr>", "</wps:bodyPr>")).unwrap_or("<wps:bodyPr/>".into());
            gd("http://schemas.microsoft.com/office/word/2010/wordprocessingShape", format!("<wps:wsp>{}{}<wps:spPr>{sp}</wps:spPr>{}{bp}</wps:wsp>", nv("wps:cNvPr"), if x.tag_name().name() == "cxnSp" { "<wps:cNvCnPr/>" } else if caixa { "<wps:cNvSpPr txBox=\"1\"/>" } else { "<wps:cNvSpPr/>" }, if vazio && !caixa { String::new() } else { format!("<wps:txbx><w:txbxContent>{}</w:txbxContent></wps:txbx>", if ps.is_empty() { "<w:p/>".into() } else { ps }) }))
        }
        "grpSp" => { let pr = filho(x, "grpSpPr").map(|p| dentro(p, s)).unwrap_or_default(); let f: String = x.children().filter(|c| c.is_element() && matches!(c.tag_name().name(), "sp" | "cxnSp" | "pic" | "grpSp" | "graphicFrame")).map(|c| para_word(c, s, tema, false)).collect(); let tag = if raiz { "wpg:wgp" } else { "wpg:grpSp" }; gd("http://schemas.microsoft.com/office/word/2010/wordprocessingGroup", format!("<{tag}>{}<wpg:cNvGrpSpPr/><wpg:grpSpPr>{pr}</wpg:grpSpPr>{f}</{tag}>", nv("wpg:cNvPr"))) }
        "graphicFrame" => { let g = filho(x, "graphic").map(|g| cru(g, s).to_owned()).unwrap_or_default(); if raiz { g } else { format!("<wpg:graphicFrame>{}<wpg:cNvFrPr/><wpg:xfrm>{}</wpg:xfrm>{g}</wpg:graphicFrame>", nv("wpg:cNvPr"), filho(x, "xfrm").map(|p| dentro(p, s)).unwrap_or_default()) } }
        _ => String::new(),
    }
}
fn cor_w(x: No, tema: &Value) -> Option<String> { sl::cor_de(x).map(|c| cd::resolve_cor(tema, &c).0.trim_start_matches('#').to_owned()) }
fn fonte_w(f: &str, tema: &Value) -> String { match f { "+mj-lt" => t(&tema["fontes"], "t").to_owned(), "+mn-lt" => t(&tema["fontes"], "c").to_owned(), x => x.to_owned() } }
fn run_word(r: Option<No>, tema: &Value) -> String {
    let Some(r) = r else { return String::new() }; let lig = |k: &str| matches!(at(r, k), Some("1" | "true")); let mut s = String::new();
    if let Some(f) = filho(r, "latin").and_then(|f| at(f, "typeface")) { let f = esc(&fonte_w(f, tema)); s += &format!("<w:rFonts w:ascii=\"{f}\" w:hAnsi=\"{f}\" w:cs=\"{f}\"/>") } if lig("b") { s += "<w:b/>" } if lig("i") { s += "<w:i/>" } match at(r, "cap") { Some("all") => s += "<w:caps/>", Some("small") => s += "<w:smallCaps/>", _ => {} } match at(r, "strike") { Some("sngStrike") => s += "<w:strike/>", Some("dblStrike") => s += "<w:dstrike/>", _ => {} }
    let gr = filho(r, "gradFill"); if let Some(c) = filho(r, "solidFill").and_then(|c| cor_w(c, tema)).or_else(|| gr.and_then(|g| desc(g, "gs")).and_then(|c| cor_w(c, tema))) { s += &format!("<w:color w:val=\"{c}\"/>") } if let Some(v) = atn(r, "spc").filter(|v| *v != 0.) { s += &format!("<w:spacing w:val=\"{}\"/>", (v / 5.).round() as i64) }
    if let Some(v) = atn(r, "sz") { s += &format!("<w:sz w:val=\"{0}\"/><w:szCs w:val=\"{0}\"/>", (v / 50.).round() as i64) } match at(r, "u") { None | Some("none") => {} Some(u) => s += &format!("<w:u w:val=\"{}\"/>", match u { "dbl" => "double", "words" => "words", "heavy" => "thick", "dotted" => "dotted", "dash" => "dash", "wavy" => "wave", _ => "single" }) }
    if let Some(c) = filho(r, "highlight").and_then(|c| cor_w(c, tema)) { s += &format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{c}\"/>") } if let Some(v) = atn(r, "baseline").filter(|v| *v != 0.) { s += &format!("<w:vertAlign w:val=\"{}\"/>", if v > 0. { "superscript" } else { "subscript" }) }
    if let Some(l) = filho(r, "ln") { if let Some(c) = filho(l, "solidFill").and_then(|c| cor_w(c, tema)) { s += &format!("<w14:textOutline w14:w=\"{}\" w14:cap=\"flat\" w14:cmpd=\"sng\" w14:algn=\"ctr\"><w14:solidFill><w14:srgbClr w14:val=\"{c}\"/></w14:solidFill><w14:prstDash w14:val=\"solid\"/><w14:round/></w14:textOutline>", atn(l, "w").unwrap_or(9525.) as i64) } }
    if let Some(g) = gr { let gs: String = g.descendants().filter(|q| q.tag_name().name() == "gs").filter_map(|q| cor_w(q, tema).map(|c| format!("<w14:gs w14:pos=\"{}\"><w14:srgbClr w14:val=\"{c}\"/></w14:gs>", atn(q, "pos").unwrap_or(0.) as i64))).collect(); s += &format!("<w14:textFill><w14:gradFill><w14:gsLst>{gs}</w14:gsLst><w14:lin w14:ang=\"{}\" w14:scaled=\"0\"/></w14:gradFill></w14:textFill>", desc(g, "lin").and_then(|l| atn(l, "ang")).unwrap_or(5_400_000.) as i64) }
    if s.is_empty() { s } else { format!("<w:rPr>{s}</w:rPr>") }
}
fn par_word(p: No, tema: &Value) -> String {
    let pr = filho(p, "pPr"); let tw = |v: f64| (v / 635.).round() as i64; let mut s = String::new(); let mut marca = String::new();
    // Espaço padrão do estilo Normal não vale dentro da forma: o desenho traz os próprios.
    let g = |k: &str| pr.and_then(|x| filho(x, k)).and_then(|x| filho(x, "spcPts")).and_then(|x| atn(x, "val")).map(|v| (v / 5.).round() as i64).unwrap_or(0); let li = pr.and_then(|x| filho(x, "lnSpc")); let (ln, regra) = match li.and_then(|l| filho(l, "spcPts")).and_then(|x| atn(x, "val")) { Some(v) => ((v / 5.) as i64, "exact"), None => ((li.and_then(|l| filho(l, "spcPct")).and_then(|x| atn(x, "val")).unwrap_or(100_000.) * 0.0024).round() as i64, "auto") };
    s += &format!("<w:spacing w:before=\"{}\" w:after=\"{}\" w:line=\"{ln}\" w:lineRule=\"{regra}\"/>", g("spcBef"), g("spcAft"));
    if let Some(x) = pr { let (l, i) = (atn(x, "marL").unwrap_or(0.), atn(x, "indent").unwrap_or(0.)); if l != 0. || i != 0. { s += &format!("<w:ind w:left=\"{}\" w:{}=\"{}\"/>", tw(l), if i < 0. { "hanging" } else { "firstLine" }, tw(i.abs())) } match at(x, "algn") { Some("ctr") => s += "<w:jc w:val=\"center\"/>", Some("r") => s += "<w:jc w:val=\"right\"/>", Some("just" | "dist") => s += "<w:jc w:val=\"both\"/>", _ => {} } if let Some(c) = filho(x, "buChar").and_then(|c| at(c, "char")) { marca = format!("<w:r><w:t>{}</w:t><w:tab/></w:r>", esc(c)) } }
    let mut o = format!("<w:p><w:pPr>{s}</w:pPr>{marca}"); for r in p.children().filter(|r| r.is_element()) { match r.tag_name().name() { "r" | "fld" => { let tx = filho(r, "t").and_then(|t| t.text()).unwrap_or(""); let rp = run_word(filho(r, "rPr"), tema); o += &format!("<w:r>{rp}"); for (j, q) in tx.split('\t').enumerate() { if j > 0 { o += "<w:tab/>" } if !q.is_empty() { o += &format!("<w:t xml:space=\"preserve\">{}</w:t>", esc(q)) } } o += "</w:r>" } "br" => o += "<w:r><w:br/></w:r>", _ => {} } } o + "</w:p>"
}
/// Envolve o gráfico no lugar pedido (`wp:inline` ou `wp:anchor`). `sobra`: quanto os efeitos passam da caixa.
pub fn ancora(l: &Lugar, (w, h): (f64, f64), nome: &str, alt: &str, id: usize, g: &str, rot: f64) -> String {
    let e = |v: f64| (v * 12700.).round() as i64; let (cx, cy) = (e(w), e(h)); let a = rot.to_radians(); let (bw, bh) = ((w * a.cos()).abs() + (h * a.sin()).abs(), (w * a.sin()).abs() + (h * a.cos()).abs()); let (ex, ey) = (e(((bw - w) / 2.).max(0.)), e(((bh - h) / 2.).max(0.)));
    let ef = format!("<wp:effectExtent l=\"{ex}\" t=\"{ey}\" r=\"{ex}\" b=\"{ey}\"/>"); let pr = format!("<wp:docPr id=\"{id}\" name=\"{}\"{}/><wp:cNvGraphicFramePr/>", esc(nome), if alt.is_empty() { String::new() } else { format!(" descr=\"{}\"", esc(alt)) });
    let d = if l.modo == "linha" { format!("<wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\"><wp:extent cx=\"{cx}\" cy=\"{cy}\"/>{ef}{pr}{g}</wp:inline>") } else {
        let eixo = |tag: &str, rel: &str, al: &str, v: f64| format!("<wp:{tag} relativeFrom=\"{rel}\">{}</wp:{tag}>", if al.is_empty() { format!("<wp:posOffset>{}</wp:posOffset>", e(v)) } else { format!("<wp:align>{al}</wp:align>") });
        let hx = eixo("positionH", match l.hr.as_str() { "pagina" => "page", "margem" => "margin", _ => "column" }, match l.ha.as_str() { "esq" => "left", "centro" => "center", "dir" => "right", _ => "" }, l.x); let vx = eixo("positionV", match l.vr.as_str() { "pagina" => "page", "margem" => "margin", "linha" => "line", _ => "paragraph" }, match l.va.as_str() { "topo" => "top", "meio" => "center", "base" => "bottom", _ => "" }, l.y);
        let lado = match l.lado.as_str() { "esq" => "left", "dir" => "right", "ambos" => "bothSides", _ => "largest" }; let pol = "<wp:wrapPolygon edited=\"0\"><wp:start x=\"0\" y=\"0\"/><wp:lineTo x=\"0\" y=\"21600\"/><wp:lineTo x=\"21600\" y=\"21600\"/><wp:lineTo x=\"21600\" y=\"0\"/><wp:lineTo x=\"0\" y=\"0\"/></wp:wrapPolygon>";
        let wr = match l.modo.as_str() { "quadrado" => format!("<wp:wrapSquare wrapText=\"{lado}\"/>"), "justo" => format!("<wp:wrapTight wrapText=\"{lado}\">{pol}</wp:wrapTight>"), "atraves" => format!("<wp:wrapThrough wrapText=\"{lado}\">{pol}</wp:wrapThrough>"), "topo" => "<wp:wrapTopAndBottom/>".into(), _ => "<wp:wrapNone/>".into() };
        format!("<wp:anchor distT=\"{}\" distB=\"{}\" distL=\"{}\" distR=\"{}\" simplePos=\"0\" relativeHeight=\"{}\" behindDoc=\"{}\" locked=\"{}\" layoutInCell=\"1\" allowOverlap=\"{}\"><wp:simplePos x=\"0\" y=\"0\"/>{hx}{vx}<wp:extent cx=\"{cx}\" cy=\"{cy}\"/>{ef}{wr}{pr}{g}</wp:anchor>", e(l.d[0]), e(l.d[2]), e(l.d[3]), e(l.d[1]), 251_658_240 + l.z * 1024 + id as i64 % 1024, (l.modo == "atras") as u8, l.trava as u8, !l.sem_sobre as u8)
    };
    let novo = g.contains("wordprocessingShape") || g.contains("wordprocessingGroup"); let d = format!("<w:drawing>{d}</w:drawing>"); if novo { format!("<w:r><mc:AlternateContent><mc:Choice Requires=\"{}\">{d}</mc:Choice><mc:Fallback/></mc:AlternateContent></w:r>", if g.contains("wordprocessingGroup") { "wpg" } else { "wps" }) } else { format!("<w:r>{d}</w:r>") }
}

// ---------- leitura do .docx ----------
/// Lugar escrito no arquivo; None quando está em linha com o texto.
pub fn le_lugar(d: No) -> Value {
    let Some(a) = desc(d, "anchor") else { return Value::Null }; let pt = |k: &str| atn(a, k).unwrap_or(0.) / 12700.; let r2 = |v: f64| (v * 100.).round() / 100.; let modo = if desc(a, "wrapSquare").is_some() { "quadrado" } else if desc(a, "wrapTight").is_some() { "justo" } else if desc(a, "wrapThrough").is_some() { "atraves" } else if desc(a, "wrapTopAndBottom").is_some() { "topo" } else if at(a, "behindDoc") == Some("1") { "atras" } else { "frente" };
    let eixo = |k: &str| { let e = filho(a, k); (e.and_then(|e| at(e, "relativeFrom")).unwrap_or("").to_owned(), e.and_then(|e| filho(e, "align")).and_then(|e| e.text()).unwrap_or("").to_owned(), e.and_then(|e| filho(e, "posOffset")).and_then(|e| e.text()).and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(0.) / 12700.) }; let (h, v) = (eixo("positionH"), eixo("positionV"));
    let mut p = json!({"m":modo,"hr":match h.0.as_str() { "page" => "pagina", "margin" => "margem", _ => "coluna" },"x":r2(h.2),"vr":match v.0.as_str() { "page" => "pagina", "margin" => "margem", "line" => "linha", _ => "par" },"y":r2(v.2),"d":[r2(pt("distT")), r2(pt("distR")), r2(pt("distB")), r2(pt("distL"))]});
    match h.1.as_str() { "left" | "inside" => p["ha"] = json!("esq"), "center" => p["ha"] = json!("centro"), "right" | "outside" => p["ha"] = json!("dir"), _ => {} } match v.1.as_str() { "top" | "inside" => p["va"] = json!("topo"), "center" => p["va"] = json!("meio"), "bottom" | "outside" => p["va"] = json!("base"), _ => {} }
    if let Some(l) = a.children().find(|c| c.tag_name().name().starts_with("wrap")).and_then(|c| at(c, "wrapText")) { p["lado"] = json!(match l { "left" => "esq", "right" => "dir", "bothSides" => "ambos", _ => "maior" }) } if at(a, "locked") == Some("1") { p["trava"] = json!(true) } if at(a, "allowOverlap") == Some("0") { p["semSobre"] = json!(true) } if v.0 == "page" || v.0 == "margin" { p["solto"] = json!(true) } let z = (atn(a, "relativeHeight").unwrap_or(251_658_240.) as i64 - 251_658_240) / 1024; if z != 0 && z.abs() < 100_000 { p["z"] = json!(z) } p
}
/// Cópia fiel gravada junto: `id do objeto → (soma do XML, desenho)`.
pub fn le_fiel(ps: &Partes) -> HashMap<String, (String, Value)> { let Some(d) = ps.iter().filter(|(k, _)| k.starts_with("customXml/item")).filter_map(|(_, b)| std::str::from_utf8(b).ok()).find(|x| x.contains("urn:superoffice:texto")) else { return HashMap::new() }; let Ok(x) = xml(d) else { return HashMap::new() }; filhos(x.root_element(), "o").filter_map(|o| { let s = o.text()?; let (h, j) = s.split_once('|')?; Some((at(o, "id")?.to_owned(), (h.to_owned(), serde_json::from_str(j).ok()?))) }).collect() }
/// Lê `<a:graphic>` (forma, grupo, tela, gráfico, diagrama ou imagem) para `{objs, midia, w, h}`. `tx` transforma os parágrafos do Word no texto do objeto.
pub fn le_grafico(ps: &Partes, rl: &HashMap<String, (String, String, bool)>, g: No, (w, h): (f64, f64), tx: &mut dyn FnMut(No) -> Value) -> Option<Value> {
    let gd = filho(g, "graphicData")?; let mut le = sl::Le::novo(ps); let q = le.parte_rels("word/document.xml", rl); let k = gd.children().find(|c| c.is_element())?; let ex = |v: f64| (v * 12700.).round() as i64; let xf = format!("<a:off x=\"0\" y=\"0\"/><a:ext cx=\"{}\" cy=\"{}\"/>", ex(w), ex(h));
    let fonte = g.document().input_text(); let ns: String = g.namespaces().filter_map(|n| n.name().filter(|n| *n != "xml").map(|p| format!(" xmlns:{p}=\"{}\"", esc(n.uri())))).collect(); let mut txs: Vec<Value> = vec![]; let mut s = String::new();
    match k.tag_name().name() { "chart" | "relIds" | "chartex" => s = format!("<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id=\"2\" name=\"\"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm>{xf}</p:xfrm>{}</p:graphicFrame>", cru(g, fonte)), "wpc" => for c in k.children().filter(|c| c.is_element()) { s += &para_p(c, fonte, tx, &mut txs) }, _ => s = para_p(k, fonte, tx, &mut txs) }
    if s.is_empty() { return None } let tem = |p: &str| ns.contains(&format!("xmlns:{p}=")); let mut raiz = ns.clone(); for (p, u) in [("p", "http://schemas.openxmlformats.org/presentationml/2006/main"), ("a", "http://schemas.openxmlformats.org/drawingml/2006/main"), ("r", "http://schemas.openxmlformats.org/officeDocument/2006/relationships")] { if !tem(p) { raiz += &format!(" xmlns:{p}=\"{u}\"") } }
    let d = format!("<z{raiz}>{s}</z>"); let dx = xml(&d).ok()?; let mut v = le.arvore(dx.root_element(), &q); poe_textos(&mut v, &txs); if v.is_empty() { return None }
    if v.len() == 1 && v[0]["x1"].is_null() { let (cw, ch) = { let c = cd::caixa(&v[0]); (c.2, c.3) }; if v[0]["tipo"] != "grupo" && (cw < 0.5 || ch < 0.5) { v[0]["w"] = json!(w); v[0]["h"] = json!(h) } } let o = ajusta(v, le.midia.clone()); Some(o)
}
/// Cada texto do Word entra no objeto pelo número deixado no lugar dele.
fn poe_textos(v: &mut [Value], txs: &[Value]) { for o in v { if let Some(i) = lista(&o["texto"]["ps"]).first().and_then(|p| p["rs"][0]["t"].as_str()).and_then(|s| s.strip_prefix('\u{E000}')).and_then(|s| s.parse::<usize>().ok()) { if let Some(x) = txs.get(i) { o["texto"]["ps"] = x.clone() } } if let Some(k) = o["objs"].as_array_mut() { poe_textos(k, txs) } } }
fn para_p(x: No, s: &str, tx: &mut dyn FnMut(No) -> Value, txs: &mut Vec<Value>) -> String {
    let nv = || filho(x, "cNvPr").or_else(|| filho(x, "nvPicPr").and_then(|n| filho(n, "cNvPr"))).map(|c| { let q = |k: &str| at(c, k).map(|v| format!(" {k}=\"{}\"", esc(v))).unwrap_or_default(); format!("<p:cNvPr id=\"{}\"{}{}{}/>", at(c, "id").unwrap_or("2"), if at(c, "name").is_some() { q("name") } else { " name=\"\"".into() }, q("descr"), q("hidden")) }).unwrap_or(format!("<p:cNvPr id=\"{}\" name=\"\"/>", 900 + x.range().start % 100_000)); let sp = |k: &str| filho(x, k).map(|p| dentro(p, s)).unwrap_or_default();
    match x.tag_name().name() {
        "wsp" => { if let Some(c) = filho(x, "cNvCnPr") { let _ = c; return format!("<p:cxnSp><p:nvCxnSpPr>{}<p:cNvCxnSpPr/><p:nvPr/></p:nvCxnSpPr><p:spPr>{}</p:spPr>{}</p:cxnSp>", nv(), sp("spPr"), filho(x, "style").map(|e| format!("<p:style>{}</p:style>", dentro(e, s))).unwrap_or_default()) } let cx = filho(x, "cNvSpPr").and_then(|c| at(c, "txBox")) == Some("1"); let bp = filho(x, "bodyPr").map(|b| { let pr = b.prefix_de(s); cru(b, s).replacen(&format!("<{pr}bodyPr"), "<a:bodyPr", 1).replace(&format!("</{pr}bodyPr>"), "</a:bodyPr>") }).unwrap_or("<a:bodyPr/>".into()); let corpo = desc(x, "txbxContent").map(|t| { txs.push(tx(t)); format!("<a:p><a:r><a:t>\u{E000}{}</a:t></a:r></a:p>", txs.len() - 1) }).unwrap_or("<a:p/>".into()); format!("<p:sp><p:nvSpPr>{}<p:cNvSpPr{}/><p:nvPr/></p:nvSpPr><p:spPr>{}</p:spPr>{}<p:txBody>{bp}{corpo}</p:txBody></p:sp>", nv(), if cx { " txBox=\"1\"" } else { "" }, sp("spPr"), filho(x, "style").map(|e| format!("<p:style>{}</p:style>", dentro(e, s))).unwrap_or_default()) }
        "pic" => format!("<p:pic><p:nvPicPr>{}<p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill>{}</p:blipFill><p:spPr>{}</p:spPr></p:pic>", nv(), sp("blipFill"), sp("spPr")),
        "wgp" | "grpSp" => { let f: String = x.children().filter(|c| c.is_element()).map(|c| para_p(c, s, tx, txs)).collect(); format!("<p:grpSp><p:nvGrpSpPr>{}<p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr>{}</p:grpSpPr>{f}</p:grpSp>", nv(), sp("grpSpPr")) }
        "graphicFrame" => format!("<p:graphicFrame><p:nvGraphicFramePr>{}<p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm>{}</p:xfrm>{}</p:graphicFrame>", nv(), sp("xfrm"), filho(x, "graphic").map(|g| cru(g, s)).unwrap_or("")),
        _ => String::new(),
    }
}
trait Prefixo { fn prefix_de(&self, s: &str) -> String; }
impl Prefixo for No<'_, '_> { fn prefix_de(&self, s: &str) -> String { cru(*self, s).trim_start_matches('<').split(|c: char| c.is_whitespace() || c == '/' || c == '>').next().and_then(|t| t.split_once(':')).map(|p| format!("{}:", p.0)).unwrap_or_default() } }
/// Parágrafos do modelo do Texto → texto de objeto (`ps`), com a letra que vale em cada trecho.
pub fn texto_de_blocos(v: &[Value], est: &Value) -> Value {
    fn junta<'a>(v: &'a [Value], o: &mut Vec<&'a Value>) { for x in v { if t(x, "type") == "paragraph" { o.push(x) } else { junta(lista(&x["content"]), o) } } } let mut ps = vec![]; junta(v, &mut ps); let mut cont = super::estilos::Contador::default();
    json!(ps.iter().map(|p| { let a = &p["attrs"]; let e = a["estilo"].as_str().unwrap_or("Normal"); let pr = super::estilos::par(est, a); let mut q = json!({"al":match t(&pr, "alin") { "centro" => "c", "dir" => "d", "just" => "j", "distr" => "t", _ => "e" }}); for (k, z) in [("antes", "antes"), ("depois", "depois"), ("recE", "me"), ("rec1", "pl"), ("exata", "entPt"), ("linha", "ent")] { if let Some(x) = n(&pr, k) { q[z] = json!(x) } } if let Some(m) = cont.marcador(est, a) { q["marc"] = json!({"c":m}) }
        q["rs"] = json!(lista(&p["content"]).iter().filter_map(|k| { if t(k, "type") == "quebra" { return Some(json!({"br":true})) } if t(k, "type") != "text" { return None } let c = super::estilos::car(est, e, &k["marks"]); let mut r = json!({"t":k["text"],"fonte":c["fonte"].as_str().unwrap_or("Calibri"),"tam":n(&c, "tam").unwrap_or(11.)}); for (a, z) in [("neg", "neg"), ("ita", "ita"), ("tac", "tac")] { if b(&c, a) { r[z] = json!(true) } } if c["sub"].is_string() && c["sub"] != "none" { r["sub"] = json!(true) } if let Some(x) = c["cor"].as_str().and_then(cor6) { r["cor"] = json!(format!("#{x}")) } if let Some(x) = c["realce"].as_str().and_then(cor6) { r["realce"] = json!(format!("#{x}")) } match t(&c, "pos") { "sobr" => r["pos"] = json!(30), "subs" => r["pos"] = json!(-25), _ => {} } if b(&c, "maiusc") { r["caixa"] = json!("alta") } if b(&c, "versal") { r["caixa"] = json!("versal") } Some(r) }).collect::<Vec<_>>()); q }).collect::<Vec<_>>())
}

#[cfg(test)]
mod testes {
    use super::*;
    fn caixa_tx() -> Value { prepara(&[json!({"tipo":"forma","geo":"roundRect","x":10,"y":20,"w":120,"h":60,"fundo":{"t":"cor","c":"@ac1"},"texto":"Olá\nmundo"})]).unwrap() }
    #[test] fn encosta_na_origem() { let o = caixa_tx(); assert_eq!((n(&o, "w"), n(&o, "h")), (Some(120.), Some(60.))); assert_eq!(n(&o["objs"][0], "x"), Some(0.)); let v = objetos(&o, 240., 60.); assert_eq!(n(&v[0], "w"), Some(240.)) }
    #[test] fn contorno_da_elipse() { let o = prepara(&[json!({"tipo":"forma","geo":"ellipse","x":0,"y":0,"w":100,"h":100})]).unwrap(); let c = contorno(&o, 100., 100.); assert!(c[0].0 > 20. && c[0].1 < 80., "{:?}", c[0]); assert!(c[12].0 < 2. && c[12].1 > 98., "{:?}", c[12]) }
    #[test] fn lugar_antigo_e_novo() { assert_eq!(lugar(&json!({"ajuste":"dir"})).ha, "dir"); let l = lugar(&json!({"pos":{"m":"frente","hr":"pagina","ha":"centro"}})); assert_eq!(x_na_coluna(&l, 100., 400., 85., 425., 595.), 162.5) }
}
