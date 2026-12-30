//! Família de arquivos do Visio: desenho, modelo e estêncil, com e sem macros, mestres no pacote e o XML antigo (.vdx, .vsx, .vtx).
use super::{pagina::plano, vsdx};
use crate::{cena::{self, desenho}, comum::{self as k, esc, filho, filhos, lista, n, t, No, Partes}};
use anyhow::{anyhow, bail, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Value};
use std::fmt::Write;

pub const EXTS: [&str; 6] = ["vsdx", "vstx", "vssx", "vsdm", "vstm", "vssm"];
const CAB: &str = "<?xml version=\"1.0\" encoding=\"utf-8\" standalone=\"yes\"?>";
const NS: &str = "xmlns=\"http://schemas.microsoft.com/office/visio/2012/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xml:space=\"preserve\"";
const RV: &str = "http://schemas.microsoft.com/visio/2010/relationships/";
fn caixa(v: &[Value]) -> (f64, f64, f64, f64) { v.iter().map(desenho::envolve).fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |m, c| (m.0.min(c.0), m.1.min(c.1), m.2.max(c.0 + c.2), m.3.max(c.1 + c.3))) }
/// Encosta os objetos na origem e devolve largura e altura.
fn encosta(v: &mut [Value]) -> (f64, f64) { desenho::religa(v); let c = caixa(v); for o in v.iter_mut() { cena::move_obj(o, -c.0, -c.1) } ((c.2 - c.0).max(1.), (c.3 - c.1).max(1.)) }
fn guid(i: usize, s: &str) -> String { let mut h = 0xcbf29ce484222325u64 ^ i as u64; for b in s.bytes() { h = (h ^ b as u64).wrapping_mul(0x100000001b3) } format!("{{{:08X}-{:04X}-4{:03X}-8{:03X}-{:012X}}}", h as u32, (h >> 32) as u16, (h >> 48) as u16 & 0xfff, h as u16 & 0xfff, h.rotate_left(23) & 0xffff_ffff_ffff) }
/// Uma forma guardada em estêncil: {nome, dica, chaves, objs, midia}.
pub struct Mestre<'a> { pub f: &'a Value }
/// Grava o desenho em qualquer tipo do pacote. `mestres` entram no estêncil do documento; no tipo estêncil são o conteúdo.
pub fn grava(d: &Value, ext: &str, mestres: &[Mestre]) -> Result<Vec<u8>> {
    if !EXTS.contains(&ext) { bail!("tipo de arquivo desconhecido: {ext}") }
    let mut p: Partes = k::abrir_zip(&vsdx::grava(d)?)?; let est = ext.starts_with("vss"); let mut ct = String::new(); let mut rd = String::new();
    if !mestres.is_empty() {
        let (mut lm, mut rm) = (String::new(), String::new());
        for (i, m) in mestres.iter().enumerate() {
            let mut objs = lista(&m.f["objs"]).to_vec(); if objs.is_empty() { continue } let (w, h) = encosta(&mut objs); let nm = t(m.f, "nome");
            let q = k::abrir_zip(&vsdx::grava(&json!({"tema":d["tema"],"w":w,"h":h,"props":{},"midia":m.f["midia"],"paginas":[{"id":"p1","nome":"m","w":w,"h":h,"objs":objs}]}))?)?; let z = i + 1; let pre = format!("m{z}_");
            let x = k::texto_de(&q, "visio/pages/page1.xml").unwrap_or("").replace("PageContents", "MasterContents"); p.insert(format!("visio/masters/master{z}.xml"), x.into_bytes());
            if let Some(r) = k::texto_de(&q, "visio/pages/_rels/page1.xml.rels") { p.insert(format!("visio/masters/_rels/master{z}.xml.rels"), r.replace("media/", &format!("media/{pre}")).into_bytes()); } for (a, b) in &q { if let Some(a) = a.strip_prefix("visio/media/") { p.insert(format!("visio/media/{pre}{a}"), b.clone()); } }
            let pol = |v: f64| format!("{:.6}", v / 72.); let icone = m.f["icone"].as_str().and_then(|u| u.split_once(";base64,")).map(|x| format!("<Section N=\"User\"><Row N=\"soIcone\"><Cell N=\"Value\" V=\"{}\" U=\"STR\"/><Cell N=\"Prompt\" V=\"\"/></Row></Section>", esc(x.1))).unwrap_or_default();
            write!(lm, "<Master ID=\"{}\" NameU=\"{1}\" IsCustomNameU=\"1\" Name=\"{1}\" IsCustomName=\"1\" Prompt=\"{2}\" IconSize=\"1\" AlignName=\"{3}\" MatchByName=\"0\" IconUpdate=\"1\" UniqueID=\"{4}\" BaseID=\"{5}\" PatternFlags=\"0\" Hidden=\"0\" MasterType=\"2\"><PageSheet LineStyle=\"0\" FillStyle=\"0\" TextStyle=\"0\"><Cell N=\"PageWidth\" V=\"{6}\"/><Cell N=\"PageHeight\" V=\"{7}\"/><Cell N=\"PageScale\" V=\"0.393701\"/><Cell N=\"DrawingScale\" V=\"0.393701\"/><Cell N=\"DrawingSizeType\" V=\"3\"/><Cell N=\"DrawingScaleType\" V=\"0\"/><Cell N=\"ShapeKeywords\" V=\"{8}\"/>{icone}</PageSheet><Rel r:id=\"rId{z}\"/></Master>", z + 1, esc(nm), esc(t(m.f, "dica")), match t(m.f, "alinha") { "e" => 1, "d" => 3, _ => 2 }, guid(z, nm), guid(z + 999, nm), pol(w), pol(h), esc(t(m.f, "chaves")))?;
            write!(rm, "<Relationship Id=\"rId{z}\" Type=\"{RV}master\" Target=\"master{z}.xml\"/>")?; write!(ct, "<Override PartName=\"/visio/masters/master{z}.xml\" ContentType=\"application/vnd.ms-visio.master+xml\"/>")?;
        }
        p.insert("visio/masters/masters.xml".into(), format!("{CAB}<Masters {NS}>{lm}</Masters>").into_bytes()); p.insert("visio/masters/_rels/masters.xml.rels".into(), format!("{CAB}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{rm}</Relationships>").into_bytes());
        ct += "<Override PartName=\"/visio/masters/masters.xml\" ContentType=\"application/vnd.ms-visio.masters+xml\"/>"; write!(rd, "<Relationship Id=\"rId90\" Type=\"{RV}masters\" Target=\"masters/masters.xml\"/>")?;
    } else if est { bail!("o estêncil não tem formas") }
    // Projeto de macros do arquivo de origem: vai e volta igual, sem nunca ser executado.
    if ext.ends_with('m') { if let Some(v) = projeto(d)? { p.insert("visio/vbaProject.bin".into(), v); ct += "<Override PartName=\"/visio/vbaProject.bin\" ContentType=\"application/vnd.ms-office.vbaProject\"/>"; rd += "<Relationship Id=\"rId91\" Type=\"http://schemas.microsoft.com/office/2006/relationships/vbaProject\" Target=\"vbaProject.bin\"/>" } }
    if let Some(v) = guardados(d) { p.insert(OBJS.into(), v); ct += "<Default Extension=\"json\" ContentType=\"application/json\"/>"; rd += "<Relationship Id=\"rId92\" Type=\"urn:superoffice:objetos\" Target=\"superoffice/objetos.json\"/>" }
    let troca = |p: &mut Partes, arq: &str, de: &str, pa: &str| { if let Some(b) = p.get_mut(arq) { *b = String::from_utf8_lossy(b).replacen(de, pa, 1).into_bytes() } };
    let tipo = format!("application/vnd.ms-visio.{}{}.main+xml", if est { "stencil" } else if ext.starts_with("vst") { "template" } else { "drawing" }, if ext.ends_with('m') { ".macroEnabled" } else { "" });
    troca(&mut p, "[Content_Types].xml", "application/vnd.ms-visio.drawing.main+xml", &tipo); troca(&mut p, "[Content_Types].xml", "</Types>", &format!("{ct}</Types>")); troca(&mut p, "visio/_rels/document.xml.rels", "</Relationships>", &format!("{rd}</Relationships>"));
    let mut v: Vec<(String, Vec<u8>)> = vec![]; if let Some(b) = p.remove("[Content_Types].xml") { v.push(("[Content_Types].xml".into(), b)) } if let Some(b) = p.remove("_rels/.rels") { v.push(("_rels/.rels".into(), b)) } v.extend(p); k::fechar_zip(&v)
}
/// Projeto VBA que vai no arquivo: o original, byte a byte, se ninguém mexeu no código; senão um novo com os módulos de agora.
fn projeto(d: &Value) -> Result<Option<Vec<u8>>> {
    let ms = lista(&d["macros"]); if d["vbaMudou"] != true { if let Some(b) = d["vba"].as_str().and_then(|v| B64.decode(v).ok()) { return Ok(Some(b)) } } if ms.is_empty() { return Ok(None) } crate::planilha::macros::grava_mods(ms).map(Some)
}
/// Conteúdo editável dos objetos incorporados. O Visio mostra a figura e ignora esta parte; aqui ela volta para o objeto.
const OBJS: &str = "visio/superoffice/objetos.json";
fn figuras<'a>(v: &'a [Value], o: &mut Vec<&'a Value>) { for x in v { if t(x, "tipo") == "imagem" { o.push(x) } figuras(lista(&x["objs"]), o) } }
fn figuras_mut<'a>(v: &'a mut Vec<Value>, o: &mut Vec<&'a mut Value>) { for x in v { if t(x, "tipo") == "imagem" { o.push(x) } else if let Some(q) = x["objs"].as_array_mut() { figuras_mut(q, o) } } }
fn guardados(d: &Value) -> Option<Vec<u8>> {
    let mut r = vec![]; for (i, p) in lista(&d["paginas"]).iter().enumerate() { let mut f = vec![]; figuras(lista(&p["objs"]), &mut f); for (j, o) in f.iter().enumerate() { if o["obj"].is_object() { r.push(json!({"pagina":i,"figura":j,"de":f.len(),"obj":o["obj"]})) } } }
    if r.is_empty() { None } else { serde_json::to_vec(&r).ok() }
}
fn devolve(d: &[u8], m: &mut Value) {
    let Some(v) = k::abrir_zip(d).ok().and_then(|p| p.get(OBJS).and_then(|b| serde_json::from_slice::<Vec<Value>>(b).ok())) else { return };
    let Some(ps) = m["paginas"].as_array_mut() else { return };
    for (i, p) in ps.iter_mut().enumerate() { let Some(q) = p["objs"].as_array_mut() else { continue }; let mut f = vec![]; figuras_mut(q, &mut f); let n = f.len() as u64;
        // Se o desenho mudou em outro programa e as figuras não batem, fica só a figura.
        for g in v.iter().filter(|g| g["pagina"] == i as u64 && g["de"] == n && g["obj"].is_object()) { if let Some(o) = g["figura"].as_u64().and_then(|j| f.get_mut(j as usize)) { o["obj"] = g["obj"].clone() } } }
}
/// Projeto de macros guardado no pacote.
pub fn vba(d: &[u8]) -> Option<String> { let p = k::abrir_zip(d).ok()?; p.iter().find(|x| x.0.ends_with("vbaProject.bin")).map(|x| B64.encode(x.1)) }
fn so_mestres(p: &mut Partes) -> Result<Vec<(String, String, String, String, Option<String>)>> {
    let doc = "visio/document.xml"; let rd = k::rels(p, doc); let m = rd.values().find(|x| x.1 == "masters").map(|x| x.0.clone()).ok_or_else(|| anyhow!("o arquivo não tem formas de estêncil"))?; let rm = k::rels(p, &m); let tx = k::texto_de(p, &m).ok_or_else(|| anyhow!("lista de formas ilegível"))?.to_string(); let x = k::xml(&tx)?; let mut v = vec![];
    for q in filhos(x.root_element(), "Master").filter(|q| filho(*q, "Rel").and_then(|r| k::at(r, "id")).is_some_and(|i| rm.contains_key(i))) { let a = |c: &str| q.attribute(c).unwrap_or("").to_string(); let sh = filho(q, "PageSheet"); let cel = |s: No, c: &str| s.children().find(|x| x.tag_name().name() == "Cell" && x.attribute("N") == Some(c)).and_then(|x| x.attribute("V")).unwrap_or("").to_string(); v.push((if a("Name").is_empty() { a("NameU") } else { a("Name") }, a("Prompt"), sh.map(|s| cel(s, "ShapeKeywords")).unwrap_or_default(), match q.attribute("AlignName") { Some("1") => "e", Some("3") => "d", _ => "c" }.to_string(), sh.and_then(|s| s.descendants().find(|x| x.attribute("N") == Some("soIcone"))).map(|r| cel(r, "Value")).filter(|x| !x.is_empty()))) }
    // Cada mestre passa a ser lido como se fosse uma página.
    let novo = tx.replace("<Masters", "<Pages").replace("</Masters>", "</Pages>").replace("<Master ", "<Page ").replace("</Master>", "</Page>"); p.insert(m.clone(), novo.into_bytes()); for r in rm.values() { if let Some(b) = p.get_mut(&r.0) { *b = String::from_utf8_lossy(b).replace("MasterContents", "PageContents").into_bytes() } }
    let rp = "visio/_rels/document.xml.rels"; let s = k::texto_de(p, rp).unwrap_or("").to_string(); let xr = k::xml(&s)?; let mut o = format!("{CAB}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">"); for r in xr.root_element().children().filter(|c| c.is_element()) { let ty = r.attribute("Type").unwrap_or(""); if ty.ends_with("/pages") || ty.ends_with("/comments") { continue } write!(o, "<Relationship Id=\"{}\" Type=\"{}\" Target=\"{}\"/>", esc(r.attribute("Id").unwrap_or("")), esc(&if ty.ends_with("/masters") { format!("{RV}pages") } else { ty.into() }), esc(r.attribute("Target").unwrap_or("")))? } o += "</Relationships>"; p.insert(rp.into(), o.into_bytes()); Ok(v)
}
/// Formas de um estêncil do Visio, no formato dos estênceis do app.
pub fn mestres(d: &[u8]) -> Result<Vec<Value>> {
    let z; let d = if eh_vdx(d) { z = de_vdx(d)?; &z[..] } else { d }; let mut p = k::abrir_zip(d)?; let inf = so_mestres(&mut p)?; let m = vsdx::le(&k::fechar_zip(&p.into_iter().collect::<Vec<_>>())?)?; let mut v = vec![]; let mut nomes = std::collections::HashSet::new();
    for (q, (nm, dica, chaves, al, ic)) in lista(&m["paginas"]).iter().zip(inf) { let mut objs = lista(&q["objs"]).to_vec(); if objs.is_empty() { continue } encosta(&mut objs); let base = if nm.trim().is_empty() { "Forma".to_string() } else { nm.trim().to_string() }; let nome = (1..).map(|i| if i == 1 { base.clone() } else { format!("{base} {i}") }).find(|x| !nomes.contains(x)).unwrap(); nomes.insert(nome.clone()); let mut us = vec![]; { let mut pl = vec![]; plano(&objs, &mut pl); for o in pl { for c in ["src"] { if let Some(s) = o[c].as_str().and_then(|s| s.strip_prefix("m:")) { us.push(s.to_string()) } } if let Some(s) = o["fundo"]["src"].as_str().and_then(|s| s.strip_prefix("m:")) { us.push(s.to_string()) } } } let mut f = json!({"nome":nome,"objs":objs,"midia":{}}); for u in us { f["midia"][&u] = m["midia"][&u].clone() } for (c, x) in [("dica", dica), ("chaves", chaves)] { if !x.is_empty() { f[c] = json!(x) } } if al != "c" { f["alinha"] = json!(al) } if let Some(i) = ic.filter(|i| i.len() < 400_000) { f["icone"] = json!(format!("data:image/png;base64,{i}")) } v.push(f) }
    if v.is_empty() { bail!("o arquivo não tem formas de estêncil") } Ok(v)
}
/// Lê qualquer arquivo da família. Um estêncil sem páginas abre como um desenho com as formas em grade e o nome embaixo.
pub fn le(d: &[u8]) -> Result<Value> {
    let z; let c = if eh_vdx(d) { z = de_vdx(d)?; &z[..] } else { d }; let r = vsdx::le(c); let vazio = match &r { Ok(m) => lista(&m["paginas"]).iter().all(|p| lista(&p["objs"]).is_empty()), Err(_) => true };
    let mut m = if vazio { match mestres(c) { Ok(v) => grade(&v), Err(_) => r? } } else { r? }; devolve(c, &mut m); if let Some(v) = vba(c) { if m["macros"].is_null() { if let Some(x) = B64.decode(&v).ok().and_then(|b| crate::planilha::macros::ler(&b).ok()) { m["macros"] = json!(x) } } m["vba"] = json!(v); if let Some(p) = m["perdas"].as_array_mut() { p.retain(|x| !x.as_str().unwrap_or("").starts_with("macros")); if p.is_empty() { m.as_object_mut().unwrap().remove("perdas"); } } } Ok(m)
}
fn grade(v: &[Value]) -> Value {
    let (mut objs, mut midia, mut x, mut y, mut alto, mut id) = (vec![], json!({}), 30f64, 30f64, 0f64, 0usize); let larg = 841.9;
    for (i, f) in v.iter().enumerate() { let mut o = lista(&f["objs"]).to_vec(); let c = caixa(&o); let (w, h) = (c.2 - c.0, c.3 - c.1); let col = w.max(70.); if x + col > larg - 30. && x > 30. { x = 30.; y += alto + 44.; alto = 0. } for q in o.iter_mut() { cena::move_obj(q, x + (col - w) / 2. - c.0, y - c.1) } let p = format!("e{i}_"); prefixa(&mut o, &p); for (a, b) in f["midia"].as_object().into_iter().flatten() { midia[a] = b.clone() } objs.extend(o); id += 1; objs.push(json!({"id":format!("n{id}"),"tipo":"texto","geo":"rect","x":x,"y":y + h + 4.,"w":col,"h":24,"est":[{"al":"c","tam":8}],"texto":{"v":"topo","m":[2,2,2,2],"ps":[{"rs":[{"t":f["nome"]}]}]}})); x += col + 24.; alto = alto.max(h) }
    json!({"w":larg,"h":(y + alto + 60.).max(595.3),"tema":desenho::temas()[0],"midia":midia,"props":{},"paginas":[{"id":"p1","nome":"Formas do estêncil","w":larg,"h":(y + alto + 60.).max(595.3),"objs":objs}]})
}
fn prefixa(v: &mut [Value], p: &str) { for o in v { if let Some(i) = o["id"].as_str().map(|i| format!("{p}{i}")) { o["id"] = json!(i) } for c in ["de", "para"] { if let Some(i) = o[c]["id"].as_str().map(|i| format!("{p}{i}")) { o[c]["id"] = json!(i) } } if let Some(q) = o["objs"].as_array_mut() { prefixa(q, p) } } }

// ---------- XML de 2003 a 2010 (.vdx, .vsx, .vtx) ----------
pub fn eh_vdx(d: &[u8]) -> bool { let c = String::from_utf8_lossy(&d[..d.len().min(3000)]).into_owned(); c.contains("<VisioDocument") && !d.starts_with(b"PK") }
/// Seções que repetem linhas no formato antigo: nome do elemento → seção de hoje.
const LINHAS: [(&str, &str); 11] = [("Char", "Character"), ("Para", "Paragraph"), ("Tabs", "Tabs"), ("Prop", "Property"), ("User", "User"), ("Connection", "Connection"), ("Hyperlink", "Hyperlink"), ("Layer", "Layer"), ("Control", "Control"), ("Act", "Actions"), ("Field", "Field")];
const FORA: [&str; 9] = ["Text", "Shapes", "Geom", "ForeignData", "PageSheet", "Connects", "Icon", "Data1", "Data2"];
struct Vdx { midia: Vec<(String, Vec<u8>)>, rels: String, nr: usize }
fn celula(s: &mut String, c: No) { let v = c.text().unwrap_or(""); write!(s, "<Cell N=\"{}\" V=\"{}\"", esc(c.tag_name().name()), esc(v)).unwrap(); if let Some(f) = c.attribute("F").filter(|f| !f.is_empty()) { write!(s, " F=\"{}\"", esc(f)).unwrap() } if let Some(u) = c.attribute("Unit").filter(|u| !u.is_empty()) { write!(s, " U=\"{}\"", esc(u)).unwrap() } s.push_str("/>") }
fn folha(x: No, s: &mut String) {
    for g in x.children().filter(|g| g.is_element()) { let nm = g.tag_name().name(); if FORA.contains(&nm) || LINHAS.iter().any(|l| l.0 == nm) { continue } for c in g.children().filter(|c| c.is_element()) { celula(s, c) } }
    for (de, pa) in LINHAS { let v: Vec<No> = filhos(x, de).collect(); if v.is_empty() { continue } write!(s, "<Section N=\"{pa}\">").unwrap(); for (i, r) in v.iter().enumerate() { let nome = r.attribute("NameU").or(r.attribute("Name")).map(String::from).or(["Property", "User"].contains(&pa).then(|| format!("Row_{}", r.attribute("ID").unwrap_or("1")))); write!(s, "<Row IX=\"{}\"{}>", r.attribute("IX").map(String::from).unwrap_or(i.to_string()), nome.map(|n| format!(" N=\"{}\"", esc(&n))).unwrap_or_default()).unwrap(); for c in r.children().filter(|c| c.is_element()) { celula(s, c) } s.push_str("</Row>") } s.push_str("</Section>") }
    for (i, g) in filhos(x, "Geom").enumerate() { write!(s, "<Section N=\"Geometry\" IX=\"{}\">", g.attribute("IX").map(String::from).unwrap_or(i.to_string())).unwrap(); for r in g.children().filter(|r| r.is_element()) { if r.children().any(|c| c.is_element()) { write!(s, "<Row T=\"{}\" IX=\"{}\">", esc(r.tag_name().name()), r.attribute("IX").unwrap_or("1")).unwrap(); for c in r.children().filter(|c| c.is_element()) { celula(s, c) } s.push_str("</Row>") } else { celula(s, r) } } s.push_str("</Section>") }
}
fn atributos(x: No) -> String { x.attributes().filter(|a| a.namespace().is_none()).map(|a| format!(" {}=\"{}\"", a.name(), esc(a.value()))).collect() }
impl Vdx {
    fn formas(&mut self, x: No, s: &mut String, nivel: usize) { let Some(v) = filho(x, "Shapes").filter(|_| nivel < 40) else { return }; s.push_str("<Shapes>"); for f in filhos(v, "Shape") { write!(s, "<Shape{}>", atributos(f)).unwrap(); folha(f, s);
        if let Some(tx) = filho(f, "Text") { s.push_str("<Text>"); for c in tx.children() { if c.is_text() { s.push_str(&esc(c.text().unwrap_or(""))) } else if c.is_element() { write!(s, "<{0}{1}/>", c.tag_name().name(), atributos(c)).unwrap(); if c.tag_name().name() == "fld" { s.push_str(&esc(c.text().unwrap_or(""))) } } } s.push_str("</Text>") }
        if let Some(i) = filho(f, "ForeignData") { if let Ok(b) = B64.decode(i.text().unwrap_or("").split_whitespace().collect::<String>()) { let e = match &b { b if b.starts_with(b"\x89PNG") => "png", b if b.starts_with(b"\xff\xd8") => "jpeg", b if b.starts_with(b"GIF8") => "gif", b if b.starts_with(b"BM") => "bmp", _ if t_attr(i, "CompressionType") == "" && t_attr(i, "ForeignType") == "EnhMetaFile" => "emf", _ => "bin" }; if e != "bin" { self.nr += 1; let a = format!("vdx{}.{e}", self.nr); write!(self.rels, "<Relationship Id=\"rId{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"../media/{a}\"/>", self.nr).unwrap(); write!(s, "<ForeignData{}><Rel r:id=\"rId{}\"/></ForeignData>", atributos(i), self.nr).unwrap(); self.midia.push((format!("visio/media/{a}"), b)) } } }
        self.formas(f, s, nivel + 1); s.push_str("</Shape>") } s.push_str("</Shapes>") }
    fn parte(&mut self, x: No, raiz: &str) -> (String, String) { self.rels.clear(); let mut s = format!("<?xml version=\"1.0\" encoding=\"utf-8\"?><{raiz} {NS}>"); self.formas(x, &mut s, 0); if let Some(c) = filho(x, "Connects") { s.push_str("<Connects>"); for c in filhos(c, "Connect") { write!(s, "<Connect{}/>", atributos(c)).unwrap() } s.push_str("</Connects>") } write!(s, "</{raiz}>").unwrap(); (s, std::mem::take(&mut self.rels)) }
}
fn t_attr<'a>(x: No<'a, '_>, c: &str) -> &'a str { x.attributes().find(|a| a.name() == c).map(|a| a.value()).unwrap_or("") }
/// Reescreve o XML antigo como um pacote de hoje, que o leitor comum entende.
pub fn de_vdx(d: &[u8]) -> Result<Vec<u8>> {
    let tx = if d.starts_with(&[0xff, 0xfe]) { String::from_utf16_lossy(&d[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()) } else { String::from_utf8_lossy(d).into_owned() }; let x = k::xml(tx.trim_start_matches('\u{feff}')).map_err(|_| anyhow!("o XML do Visio está danificado"))?; let r = x.root_element(); if r.tag_name().name() != "VisioDocument" { bail!("não é um desenho do Visio em XML") }
    let mut v: Vec<(String, Vec<u8>)> = vec![]; let mut e = Vdx { midia: vec![], rels: String::new(), nr: 0 }; let abre = "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">"; let mut rd = String::new();
    for (grupo, item, raiz, pasta, rel) in [("Pages", "Page", "PageContents", "pages", "page"), ("Masters", "Master", "MasterContents", "masters", "master")] {
        let q: Vec<No> = filho(r, grupo).into_iter().flat_map(|g| filhos(g, item).collect::<Vec<_>>()).collect(); if q.is_empty() { continue } let (mut l, mut rl) = (String::new(), String::new());
        for (i, p) in q.iter().enumerate() { let z = i + 1; let (s, rs) = e.parte(*p, raiz); v.push((format!("visio/{pasta}/{rel}{z}.xml"), s.into_bytes())); if !rs.is_empty() { v.push((format!("visio/{pasta}/_rels/{rel}{z}.xml.rels"), format!("{CAB}{abre}{rs}</Relationships>").into_bytes())) } write!(l, "<{item}{}>", atributos(*p))?; if let Some(ps) = filho(*p, "PageSheet") { write!(l, "<PageSheet{}>", atributos(ps))?; folha(ps, &mut l); l += "</PageSheet>" } write!(l, "<Rel r:id=\"rId{z}\"/></{item}>")?; write!(rl, "<Relationship Id=\"rId{z}\" Type=\"{RV}{rel}\" Target=\"{rel}{z}.xml\"/>")? }
        v.push((format!("visio/{pasta}/{pasta}.xml"), format!("{CAB}<{grupo} {NS}>{l}</{grupo}>").into_bytes())); v.push((format!("visio/{pasta}/_rels/{pasta}.xml.rels"), format!("{CAB}{abre}{rl}</Relationships>").into_bytes())); write!(rd, "<Relationship Id=\"r{pasta}\" Type=\"{RV}{pasta}\" Target=\"{pasta}/{pasta}.xml\"/>")?;
    }
    if v.is_empty() { bail!("o arquivo não tem páginas nem formas") }
    let copia = |g: &str, i: &str| filho(r, g).map(|g| filhos(g, i).map(|c| format!("<{i}{}/>", atributos(c))).collect::<String>()).unwrap_or_default(); let mut est = String::new(); for s in filho(r, "StyleSheets").into_iter().flat_map(|g| filhos(g, "StyleSheet").collect::<Vec<_>>()) { write!(est, "<StyleSheet{}>", atributos(s))?; folha(s, &mut est); est += "</StyleSheet>" }
    v.push(("visio/document.xml".into(), format!("{CAB}<VisioDocument {NS}><Colors>{}</Colors><FaceNames>{}</FaceNames><StyleSheets>{est}</StyleSheets></VisioDocument>", copia("Colors", "ColorEntry"), copia("FaceNames", "FaceName")).into_bytes())); v.push(("visio/_rels/document.xml.rels".into(), format!("{CAB}{abre}{rd}</Relationships>").into_bytes())); v.push(("_rels/.rels".into(), format!("{CAB}{abre}<Relationship Id=\"rId1\" Type=\"{RV}document\" Target=\"visio/document.xml\"/></Relationships>").into_bytes()));
    let pr = filho(r, "DocumentProperties"); let g = |c: &str| esc(pr.and_then(|p| filho(p, c)).and_then(|x| x.text()).unwrap_or("")).to_string(); v.push(("docProps/core.xml".into(), format!("{CAB}<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:title>{}</dc:title><dc:creator>{}</dc:creator><dc:subject>{}</dc:subject></cp:coreProperties>", g("Title"), g("Creator"), g("Subject")).into_bytes())); v.extend(e.midia); let _ = n; k::fechar_zip(&v)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn desenho_1() -> Value { json!({"w":600.,"h":400.,"tema":desenho::temas()[0],"midia":{},"props":{"titulo":"T"},"vba":B64.encode(b"projeto"),"paginas":[{"id":"p1","nome":"P","w":600.,"h":400.,"objs":[{"id":"a","tipo":"forma","geo":"rect","nome":"A","x":10,"y":10,"w":100,"h":50,"texto":{"ps":[{"rs":[{"t":"Oi"}]}]}}]}]}) }
    #[test] fn diag_familia() {
        let f = json!({"nome":"Motor","dica":"Gira","chaves":"eixo","alinha":"e","objs":[{"id":"o1","tipo":"forma","geo":"ellipse","x":0,"y":0,"w":80,"h":40,"texto":{"ps":[{"rs":[{"t":"M"}]}]}}],"midia":{}}); let d = desenho_1();
        for e in EXTS { let z = grava(&d, e, &[Mestre { f: &f }]).unwrap(); let p = k::abrir_zip(&z).unwrap(); let ct = k::texto_de(&p, "[Content_Types].xml").unwrap(); let esp = match &e[..3] { "vsd" => "drawing", "vst" => "template", _ => "stencil" }; assert!(ct.contains(&format!("visio.{esp}{}.main+xml", if e.ends_with('m') { ".macroEnabled" } else { "" })), "{e}"); assert_eq!(p.contains_key("visio/vbaProject.bin"), e.ends_with('m')); let m = mestres(&z).unwrap(); assert_eq!(m.len(), 1); assert_eq!((t(&m[0], "nome"), t(&m[0], "dica"), t(&m[0], "chaves"), t(&m[0], "alinha")), ("Motor", "Gira", "eixo", "e")); let v = le(&z).unwrap(); assert_eq!(v["vba"].is_string(), e.ends_with('m')); assert!(v.to_string().contains("Oi")) }
    }
    #[test] fn diag_vdx() {
        let x = r##"<?xml version="1.0" encoding="utf-8"?><VisioDocument xmlns="http://schemas.microsoft.com/visio/2003/core"><DocumentProperties><Title>Velho</Title><Creator>Ana</Creator></DocumentProperties><Colors><ColorEntry IX="0" RGB="#000000"/><ColorEntry IX="2" RGB="#FF0000"/></Colors><FaceNames><FaceName ID="4" Name="Arial"/></FaceNames><StyleSheets><StyleSheet ID="0" NameU="No Style"><Line><LineWeight>0.01</LineWeight><LineColor>0</LineColor><LinePattern>1</LinePattern></Line><Fill><FillForegnd>1</FillForegnd><FillPattern>1</FillPattern></Fill></StyleSheet></StyleSheets><Masters><Master ID="2" NameU="Caixa" Name="Caixa" Prompt="Uma caixa"><PageSheet><PageProps><PageWidth>1</PageWidth><PageHeight>1</PageHeight></PageProps></PageSheet><Shapes><Shape ID="5" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0"><XForm><PinX>0.5</PinX><PinY>0.5</PinY><Width>1</Width><Height>1</Height><LocPinX F="Width*0.5">0.5</LocPinX><LocPinY F="Height*0.5">0.5</LocPinY></XForm><Geom IX="0"><NoFill>0</NoFill><MoveTo IX="1"><X>0</X><Y>0</Y></MoveTo><LineTo IX="2"><X>1</X><Y>0</Y></LineTo><LineTo IX="3"><X>1</X><Y>1</Y></LineTo><LineTo IX="4"><X>0</X><Y>1</Y></LineTo><LineTo IX="5"><X>0</X><Y>0</Y></LineTo></Geom></Shape></Shapes></Master></Masters><Pages><Page ID="0" NameU="Page-1" Name="Folha"><PageSheet><PageProps><PageWidth>8</PageWidth><PageHeight>6</PageHeight></PageProps></PageSheet><Shapes><Shape ID="1" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0"><XForm><PinX>2</PinX><PinY>5</PinY><Width>2</Width><Height>1</Height><LocPinX>1</LocPinX><LocPinY>0.5</LocPinY><Angle>0</Angle></XForm><Fill><FillForegnd>2</FillForegnd><FillPattern>1</FillPattern></Fill><Geom IX="0"><MoveTo IX="1"><X>0</X><Y>0</Y></MoveTo><LineTo IX="2"><X>2</X><Y>0</Y></LineTo><LineTo IX="3"><X>2</X><Y>1</Y></LineTo><LineTo IX="4"><X>0</X><Y>0</Y></LineTo></Geom><Prop NameU="Custo" ID="1"><Value Unit="STR">15</Value><Label>Custo</Label></Prop><Text>Antigo</Text></Shape></Shapes></Page></Pages></VisioDocument>"##;
        assert!(eh_vdx(x.as_bytes())); let v = le(x.as_bytes()).unwrap(); let o = &v["paginas"][0]["objs"][0]; assert_eq!(v["paginas"][0]["nome"], "Folha"); assert_eq!((n(o, "x").unwrap().round(), n(o, "y").unwrap().round(), n(o, "w").unwrap().round(), n(o, "h").unwrap().round()), (72., 36., 144., 72.)); assert!(o.to_string().contains("Antigo") && o.to_string().contains("#FF0000") && o["dadosForma"].to_string().contains("15"), "{o}"); assert_eq!(v["props"]["titulo"], "Velho"); let m = mestres(x.as_bytes()).unwrap(); assert_eq!((m.len(), t(&m[0], "nome"), t(&m[0], "dica")), (1, "Caixa", "Uma caixa"));
    }
}
