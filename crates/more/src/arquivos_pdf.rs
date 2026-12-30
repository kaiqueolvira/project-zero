//! PDF: páginas desenhadas pelo próprio Windows; anotações, giro, corte e junção gravados no arquivo.
use crate::base::*;
use anyhow::{anyhow, bail, Result};
use lopdf::{dictionary, Dictionary, Document, Object, ObjectId, Stream};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const MEU: &str = "so-";
pub fn abrir(b: &[u8]) -> Result<Document> {
    let d = Document::load_mem(b).map_err(|e| anyhow!("não consegui abrir este PDF: {e}"))?;
    if d.is_encrypted() { bail!("este PDF tem senha; abra no programa dele") } if d.get_pages().is_empty() { bail!("este PDF não tem páginas") } Ok(d)
}
pub fn bytes(d: &mut Document) -> Result<Vec<u8>> { let mut o = vec![]; d.save_to(&mut o)?; Ok(o) }
fn n(o: &Object) -> f64 { match o { Object::Integer(i) => *i as f64, Object::Real(r) => *r as f64, _ => 0. } }
fn real(v: f64) -> Object { Object::Real(v as f32) }
fn nums(d: &Document, o: &Object) -> Vec<f64> { d.dereference(o).ok().and_then(|x| x.1.as_array().ok()).map(|a| a.iter().map(|x| d.dereference(x).map(|y| n(y.1)).unwrap_or(0.)).collect()).unwrap_or_default() }
/// Valor da página ou herdado dos pais.
fn herda(d: &Document, p: ObjectId, k: &[u8]) -> Option<Object> { let mut i = p; for _ in 0..40 { let x = d.get_dictionary(i).ok()?; if let Ok(v) = x.get(k) { return Some(v.clone()) } i = x.get(b"Parent").ok()?.as_reference().ok()?; } None }
/// Caixa visível (x0, y0, largura, altura, giro) sem girar.
fn caixa(d: &Document, p: ObjectId) -> (f64, f64, f64, f64, i64) {
    let b = [b"CropBox" as &[u8], b"MediaBox"].iter().filter_map(|k| herda(d, p, k)).map(|o| nums(d, &o)).find(|v| v.len() == 4).unwrap_or(vec![0., 0., 612., 792.]);
    let g = herda(d, p, b"Rotate").and_then(|o| d.dereference(&o).ok().map(|x| n(x.1) as i64)).unwrap_or(0).rem_euclid(360) / 90 * 90;
    (b[0].min(b[2]), b[1].min(b[3]), (b[2] - b[0]).abs(), (b[3] - b[1]).abs(), g)
}
/// Da tela (origem em cima à esquerda, página já girada) para a página.
fn para_pdf(c: (f64, f64, f64, f64, i64), x: f64, y: f64) -> (f64, f64) { let (x0, y0, w, h, g) = c; let (a, b) = match g { 90 => (y, x), 180 => (w - x, y), 270 => (w - y, h - x), _ => (x, h - y) }; (x0 + a, y0 + b) }
fn para_tela(c: (f64, f64, f64, f64, i64), a: f64, b: f64) -> (f64, f64) { let (x0, y0, w, h, g) = c; let (a, b) = (a - x0, b - y0); match g { 90 => (b, a), 180 => (w - a, b), 270 => (h - b, w - a), _ => (a, h - b) } }
fn texto_pdf(o: &Object) -> String { let Object::String(b, _) = o else { return String::new() }; if b.starts_with(&[0xfe, 0xff]) { String::from_utf16_lossy(&b[2..].chunks_exact(2).map(|x| u16::from_be_bytes([x[0], x[1]])).collect::<Vec<_>>()) } else { b.iter().map(|&x| cp1252(x)).collect() } }
fn em_utf16(t: &str) -> Object { let mut b = vec![0xfe, 0xff]; for u in t.encode_utf16() { b.extend(u.to_be_bytes()) } Object::String(b, lopdf::StringFormat::Hexadecimal) }
fn anots(d: &Document, p: ObjectId) -> Vec<Object> { d.get_dictionary(p).ok().and_then(|x| x.get(b"Annots").ok()).and_then(|o| d.dereference(o).ok()).and_then(|x| x.1.as_array().ok().cloned()).unwrap_or_default() }
fn dic<'a>(d: &'a Document, o: &'a Object) -> Option<&'a Dictionary> { d.dereference(o).ok()?.1.as_dict().ok() }
fn nm(x: &Dictionary) -> String { x.get(b"NM").map(texto_pdf).unwrap_or_default() }

pub fn dados(b: &[u8]) -> Result<Value> {
    let d = abrir(b)?; let ps = d.get_pages(); let num: BTreeMap<ObjectId, u32> = ps.iter().map(|(n, i)| (*i, *n)).collect();
    let paginas: Vec<Value> = ps.values().map(|p| { let c = caixa(&d, *p); if c.4 % 180 == 0 { json!({"l":c.2,"a":c.3}) } else { json!({"l":c.3,"a":c.2}) } }).collect();
    let mut notas = vec![]; let mut outras = 0;
    for (k, p) in &ps { let c = caixa(&d, *p); for o in anots(&d, *p) { let Some(x) = dic(&d, &o) else { continue }; let i = nm(x);
        if !i.starts_with(MEU) { if !matches!(x.get(b"Subtype").and_then(Object::as_name), Ok(b"Link" | b"Widget" | b"Popup")) { outras += 1 } continue }
        if let Ok(j) = x.get(b"SODados") { if let Ok(mut v) = serde_json::from_str::<Value>(&texto_pdf(j)) { v["id"] = json!(i); v["pagina"] = json!(k);
            // Os pontos ficam na medida da página: continuam no lugar depois de girar.
            v["pontos"] = json!(linhas(&v, "pontos").iter().map(|q| { let (x, y) = para_tela(c, num_em(q, 0), num_em(q, 1)); json!([x, y]) }).collect::<Vec<_>>()); notas.push(v) } } } }
    Ok(json!({"paginas":paginas,"notas":notas,"outras":outras,"sumario":sumario(&d, &num)}))
}
fn num_em(v: &Value, i: usize) -> f64 { v[i].as_f64().unwrap_or(0.) }
fn sumario(d: &Document, num: &BTreeMap<ObjectId, u32>) -> Vec<Value> {
    fn destino(d: &Document, o: &Object, num: &BTreeMap<ObjectId, u32>, f: u8) -> Option<u32> { if f > 4 { return None } match d.dereference(o).ok()?.1 { Object::Array(a) => a.first()?.as_reference().ok().and_then(|i| num.get(&i).copied()), Object::Dictionary(x) => destino(d, x.get(b"D").ok()?, num, f + 1),
        Object::String(b, _) | Object::Name(b) => nomeado(d, b).and_then(|o| destino(d, &o, num, f + 1)), _ => None } }
    fn nomeado(d: &Document, k: &[u8]) -> Option<Object> { let c = d.catalog().ok()?; if let Some(x) = c.get(b"Dests").ok().and_then(|o| dic(d, o)) { if let Ok(v) = x.get(k) { return Some(v.clone()) } }
        fn arv(d: &Document, x: &Dictionary, k: &[u8], f: u8) -> Option<Object> { if f > 20 { return None } if let Some(l) = x.get(b"Names").ok().and_then(|o| d.dereference(o).ok()).and_then(|x| x.1.as_array().ok()) { for q in l.chunks(2) { if q.len() == 2 && matches!(&q[0], Object::String(b, _) if b == k) { return Some(q[1].clone()) } } } for y in x.get(b"Kids").ok().and_then(|o| d.dereference(o).ok()).and_then(|x| x.1.as_array().ok()).into_iter().flatten() { if let Some(r) = dic(d, y).and_then(|y| arv(d, y, k, f + 1)) { return Some(r) } } None }
        arv(d, dic(d, dic(d, c.get(b"Names").ok()?)?.get(b"Dests").ok()?)?, k, 0) }
    fn desce(d: &Document, o: Option<&Object>, nv: usize, num: &BTreeMap<ObjectId, u32>, s: &mut Vec<Value>) { let mut at = o.cloned(); while let Some(o) = at { if s.len() > 2000 || nv > 12 { return } let Some(x) = dic(d, &o) else { return };
        let p = x.get(b"Dest").ok().and_then(|o| destino(d, o, num, 0)).or_else(|| x.get(b"A").ok().and_then(|o| dic(d, o)).and_then(|a| a.get(b"D").ok()).and_then(|o| destino(d, o, num, 0)));
        s.push(json!({"titulo":x.get(b"Title").ok().and_then(|o| d.dereference(o).ok()).map(|t| texto_pdf(t.1)).unwrap_or_default(),"pagina":p,"nivel":nv})); desce(d, x.get(b"First").ok(), nv + 1, num, s); at = x.get(b"Next").ok().cloned(); } }
    let mut s = vec![]; if let Some(x) = d.catalog().ok().and_then(|c| c.get(b"Outlines").ok()).and_then(|o| dic(d, o)) { desce(d, x.get(b"First").ok(), 0, num, &mut s) } s
}
/// O PDF sem as anotações daqui (a tela as desenha) e, se pedido, sem as dos outros programas.
pub fn sem_notas(b: &[u8], todas: bool) -> Result<Vec<u8>> {
    let mut d = abrir(b)?; let mut mudou = false;
    for p in d.get_pages().into_values() { let l = anots(&d, p); let fica: Vec<Object> = l.iter().filter(|o| dic(&d, o).is_none_or(|x| !nm(x).starts_with(MEU) && (!todas || matches!(x.get(b"Subtype").and_then(Object::as_name), Ok(b"Link" | b"Widget"))))).cloned().collect();
        if fica.len() != l.len() { mudou = true; d.get_dictionary_mut(p)?.set("Annots", fica); } }
    if mudou { bytes(&mut d) } else { Ok(b.to_vec()) }
}
/// `mudar`: lista de {op: criar|mudar|apagar, id, pagina, tipo, cor, espessura, opacidade, pontos [[x,y]...], texto}. Pontos em unidades da página como ela aparece, a partir de cima.
pub fn anotar(b: &[u8], mudar: &[Value]) -> Result<(Vec<u8>, Vec<String>)> {
    let mut d = abrir(b)?; let ps = d.get_pages(); let mut feitos = vec![]; if mudar.is_empty() || mudar.len() > 500 { bail!("mande de 1 a 500 mudanças") }
    for m in mudar { let op = txt(m, "op"); let mut velho = Value::Null;
        if op != "criar" { let i = txt(m, "id"); if !i.starts_with(MEU) { bail!("anotação não encontrada") } let mut achou = false;
            for (k, p) in &ps { let l = anots(&d, *p); let fica: Vec<Object> = l.iter().filter(|o| { let e = dic(&d, o).is_some_and(|x| nm(x) == i); if e { achou = true; if let Some(v) = dic(&d, o).and_then(|x| x.get(b"SODados").ok()).and_then(|j| serde_json::from_str::<Value>(&texto_pdf(j)).ok()) { velho = v; let c = caixa(&d, *p); velho["pagina"] = json!(k); velho["pontos"] = json!(linhas(&velho, "pontos").iter().map(|q| { let (x, y) = para_tela(c, num_em(q, 0), num_em(q, 1)); json!([x, y]) }).collect::<Vec<_>>()); } } !e }).cloned().collect(); if fica.len() != l.len() { d.get_dictionary_mut(*p)?.set("Annots", fica); } }
            if !achou { bail!("anotação não encontrada: {i}") } if op == "apagar" { feitos.push(i.to_owned()); continue } if op != "mudar" { bail!("op é criar, mudar ou apagar") } }
        let mut v = if velho.is_object() { velho } else { json!({}) }; for k in ["pagina", "tipo", "cor", "espessura", "opacidade", "pontos", "texto"] { if !m[k].is_null() { v[k] = m[k].clone() } }
        let i = if op == "criar" { format!("{MEU}{}", id()) } else { txt(m, "id").to_owned() };
        let pg = *v["pagina"].as_u64().and_then(|n| ps.get(&(n as u32))).ok_or_else(|| anyhow!("essa página não existe"))?; let c = caixa(&d, pg);
        let (tipo, cor, esp, op) = (txt(&v, "tipo").to_owned(), if txt(&v, "cor").is_empty() { "#d13438".to_owned() } else { txt(&v, "cor").to_owned() }, num(&v, "espessura", 2.), num(&v, "opacidade", 1.));
        if !["caneta", "realce", "retangulo", "elipse", "linha", "seta", "nota"].contains(&tipo.as_str()) { bail!("tipo é caneta, realce, retangulo, elipse, linha, seta ou nota") } if !cor_ok(&cor) { bail!("cor inválida: {cor}") } if !(0.25..=60.).contains(&esp) || !(0.05..=1.).contains(&op) { bail!("espessura vai de 0,25 a 60 e opacidade de 0,05 a 1") } if txt(&v, "texto").chars().count() > 5000 { bail!("o texto da nota vai até 5000 letras") }
        let pt: Vec<(f64, f64)> = linhas(&v, "pontos").iter().map(|q| para_pdf(c, num_em(q, 0), num_em(q, 1))).collect(); let min = match tipo.as_str() { "nota" => 1, _ => 2 }; if pt.len() < min || pt.len() > 20_000 { bail!("faltam pontos para {tipo}") }
        let rgb: Vec<f64> = (0..3).map(|k| u8::from_str_radix(&cor[1 + k * 2..3 + k * 2], 16).unwrap_or(0) as f64 / 255.).collect(); let ap = desenho(&tipo, &pt, &rgb, esp);
        let fo = if tipo == "nota" { 26. } else { esp * 3. + 2. }; let (mut r, mut q) = ([f64::MAX, f64::MAX], [f64::MIN, f64::MIN]); for (x, y) in &pt { r = [r[0].min(*x), r[1].min(*y)]; q = [q[0].max(*x), q[1].max(*y)] } let ret = vec![real(r[0] - fo), real(r[1] - fo), real(q[0] + fo), real(q[1] + fo)];
        let mut gs = dictionary! { "Type" => "ExtGState", "CA" => real(op), "ca" => real(op) }; if tipo == "realce" { gs.set("BM", "Multiply") }
        let fm = d.add_object(Stream::new(dictionary! { "Type" => "XObject", "Subtype" => "Form", "BBox" => ret.clone(), "Resources" => dictionary! { "ExtGState" => dictionary! { "G" => gs } } }, format!("q /G gs {ap} Q").into_bytes()));
        v["cor"] = json!(cor); v["espessura"] = json!(esp); v["opacidade"] = json!(op); v["pontos"] = json!(pt.iter().map(|p| json!([p.0, p.1])).collect::<Vec<_>>()); v.as_object_mut().unwrap().remove("id");
        let sub = match tipo.as_str() { "caneta" | "realce" => "Ink", "retangulo" => "Square", "elipse" => "Circle", "nota" => "Text", _ => "Line" };
        let mut a = dictionary! { "Type" => "Annot", "Subtype" => sub, "Rect" => ret, "NM" => Object::string_literal(i.clone()), "F" => 4, "CA" => real(op), "C" => rgb.iter().map(|x| real(*x)).collect::<Vec<_>>(), "BS" => dictionary! { "W" => real(esp) }, "AP" => dictionary! { "N" => fm }, "Contents" => em_utf16(txt(&v, "texto")), "SODados" => em_utf16(&v.to_string()), "M" => Object::string_literal(chrono::Local::now().format("D:%Y%m%d%H%M%S").to_string()) };
        let chato = |l: &[(f64, f64)]| l.iter().flat_map(|p| [real(p.0), real(p.1)]).collect::<Vec<_>>();
        match sub { "Ink" => a.set("InkList", vec![Object::Array(chato(&pt))]), "Line" => { a.set("L", chato(&[pt[0], pt[pt.len() - 1]])); if tipo == "seta" { a.set("LE", vec![Object::from("None"), Object::from("OpenArrow")]) } } "Text" => a.set("Name", "Comment"), _ => {} }
        let ai = d.add_object(a); let mut l = anots(&d, pg); l.push(ai.into()); d.get_dictionary_mut(pg)?.set("Annots", l); feitos.push(i);
    }
    d.prune_objects(); Ok((bytes(&mut d)?, feitos))
}
fn desenho(tipo: &str, p: &[(f64, f64)], c: &[f64], e: f64) -> String {
    let base = format!("{:.3} {:.3} {:.3} RG {:.3} {:.3} {:.3} rg {e:.2} w 1 J 1 j", c[0], c[1], c[2], c[0], c[1], c[2]); let (a, z) = (p[0], p[p.len() - 1]); let mv = |a: (f64, f64), k: &str| format!("{:.2} {:.2} {k}", a.0, a.1);
    let cam = match tipo {
        "caneta" | "realce" => p.iter().enumerate().map(|(i, q)| mv(*q, if i == 0 { "m" } else { "l" })).collect::<Vec<_>>().join(" ") + " S",
        "retangulo" => format!("{:.2} {:.2} {:.2} {:.2} re S", a.0.min(z.0), a.1.min(z.1), (a.0 - z.0).abs(), (a.1 - z.1).abs()),
        "elipse" => { let (x, y, l, h) = ((a.0 + z.0) / 2., (a.1 + z.1) / 2., (a.0 - z.0).abs() / 2., (a.1 - z.1).abs() / 2.); let k = 0.5523; let cv = |a: f64, b: f64, c: f64, d: f64, e: f64, f: f64| format!("{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c", x + a * l, y + b * h, x + c * l, y + d * h, x + e * l, y + f * h); format!("{} {} {} {} {} S", mv((x + l, y), "m"), cv(1., k, k, 1., 0., 1.), cv(-k, 1., -1., k, -1., 0.), cv(-1., -k, -k, -1., 0., -1.), cv(k, -1., 1., -k, 1., 0.)) }
        "seta" => { let g = (z.1 - a.1).atan2(z.0 - a.0); let t = (e * 4.).max(9.); let asa = |s: f64| (z.0 - t * (g + s).cos(), z.1 - t * (g + s).sin()); format!("{} {} S {} {} {} S", mv(a, "m"), mv(z, "l"), mv(asa(0.5), "m"), mv(z, "l"), mv(asa(-0.5), "l")) }
        "nota" => format!("{:.2} {:.2} 18 18 re f", a.0, a.1 - 18.),
        _ => format!("{} {} S", mv(a, "m"), mv(z, "l")) }; format!("{base} {cam}")
}
fn certas(d: &Document, ps: &[u32]) -> Result<()> { let t = d.get_pages().len() as u32; if ps.is_empty() { bail!("escolha ao menos uma página") } if let Some(p) = ps.iter().find(|p| **p < 1 || **p > t) { bail!("a página {p} não existe; o arquivo tem {t}") } Ok(()) }
pub fn girar(b: &[u8], ps: &[u32], graus: i64) -> Result<Vec<u8>> { if graus % 90 != 0 { bail!("o giro é de 90 em 90 graus") } let mut d = abrir(b)?; certas(&d, ps)?; let l = d.get_pages(); for p in ps { let i = l[p]; let g = caixa(&d, i).4; d.get_dictionary_mut(i)?.set("Rotate", (g + graus).rem_euclid(360)); } bytes(&mut d) }
pub fn remover(b: &[u8], ps: &[u32]) -> Result<Vec<u8>> { let mut d = abrir(b)?; certas(&d, ps)?; let q: std::collections::BTreeSet<u32> = ps.iter().copied().collect(); if q.len() >= d.get_pages().len() { bail!("o PDF precisa ficar com ao menos uma página") } d.delete_pages(&q.into_iter().collect::<Vec<_>>()); d.prune_objects(); bytes(&mut d) }
/// Um PDF novo com páginas de vários, na ordem pedida. `None` leva todas.
pub fn juntar(l: &[(Vec<u8>, Option<Vec<u32>>)]) -> Result<Vec<u8>> {
    let mut s = Document::with_version("1.7"); let raiz = s.new_object_id(); let mut kids: Vec<Object> = vec![];
    for (b, ps) in l { let mut d = abrir(b)?; d.renumber_objects_with(s.max_id + 1); let t = d.get_pages(); let quais = match ps { Some(p) => { certas(&d, p)?; p.clone() } None => t.keys().copied().collect() };
        for i in t.values() { for k in [b"Resources" as &[u8], b"MediaBox", b"CropBox", b"Rotate"] { if let Some(v) = herda(&d, *i, k) { d.get_dictionary_mut(*i)?.set(k, v) } } }
        for p in &quais { let i = t[p]; let mut x = d.get_dictionary(i)?.clone(); x.set("Parent", raiz); x.remove(b"B"); x.remove(b"StructParents"); let i = if kids.iter().any(|k| k.as_reference().is_ok_and(|r| r == i)) { d.new_object_id() } else { i }; d.objects.insert(i, Object::Dictionary(x)); kids.push(i.into()); }
        // Páginas que ficaram de fora saem; o que ninguém mais usa é limpo no fim.
        for (p, i) in &t { if !quais.contains(p) { d.objects.remove(i); } } s.max_id = d.max_id; s.objects.extend(d.objects); }
    let q = kids.len() as i64; s.objects.insert(raiz, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => q })); let c = s.add_object(dictionary! { "Type" => "Catalog", "Pages" => raiz }); s.trailer.set("Root", c); s.prune_objects(); s.renumber_objects(); s.compress(); bytes(&mut s)
}
/// Página em PNG, pelo motor de PDF do Windows.
#[cfg(windows)]
pub fn pagina_png(b: &[u8], pagina: u32, larg: u32) -> Result<Vec<u8>> {
    use windows::{Data::Pdf::{PdfDocument, PdfPageRenderOptions}, Storage::Streams::{DataReader, DataWriter, InMemoryRandomAccessStream}, Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED}};
    unsafe { crate::base::com_vivo(); let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
    let e = InMemoryRandomAccessStream::new()?; let w = DataWriter::CreateDataWriter(&e)?; w.WriteBytes(b)?; w.StoreAsync()?.join()?; w.FlushAsync()?.join()?; w.DetachStream()?; e.Seek(0)?;
    let d = PdfDocument::LoadFromStreamAsync(&e)?.join().map_err(|e| anyhow!("o Windows não conseguiu abrir este PDF: {}", e.message()))?; if pagina < 1 || pagina > d.PageCount()? { bail!("essa página não existe") }
    let p = d.GetPage(pagina - 1)?; let o = PdfPageRenderOptions::new()?; o.SetDestinationWidth(larg.clamp(40, 4000))?; let s = InMemoryRandomAccessStream::new()?; p.RenderWithOptionsToStreamAsync(&s, &o)?.join()?;
    let t = s.Size()? as u32; let r = DataReader::CreateDataReader(&s.GetInputStreamAt(0)?)?; r.LoadAsync(t)?.join()?; let mut o = vec![0u8; t as usize]; r.ReadBytes(&mut o)?; Ok(o)
}
#[cfg(not(windows))]
pub fn pagina_png(_: &[u8], _: u32, _: u32) -> Result<Vec<u8>> { bail!("a prévia de PDF usa o Windows") }

#[cfg(test)]
mod testes {
    use super::*;
    fn exemplo(n: usize) -> Vec<u8> { let mut d = Document::with_version("1.5"); let r = d.new_object_id(); let mut k = vec![]; for i in 0..n { let c = d.add_object(Stream::new(Dictionary::new(), format!("0 0 1 rg {} 700 50 50 re f", 50 * (i + 1)).into_bytes())); k.push(Object::from(d.add_object(dictionary! { "Type" => "Page", "Parent" => r, "Contents" => c }))) } let q = k.len() as i64; d.objects.insert(r, dictionary! { "Type" => "Pages", "Kids" => k, "Count" => q, "MediaBox" => vec![0.into(), 0.into(), 600.into(), 800.into()] }.into()); let c = d.add_object(dictionary! { "Type" => "Catalog", "Pages" => r }); d.trailer.set("Root", c); bytes(&mut d).unwrap() }
    #[test] fn paginas_e_notas() {
        let a = exemplo(3); assert_eq!(dados(&a).unwrap()["paginas"].as_array().unwrap().len(), 3); assert_eq!(dados(&remover(&a, &[2]).unwrap()).unwrap()["paginas"].as_array().unwrap().len(), 2); assert!(remover(&a, &[1, 2, 3]).is_err() && remover(&a, &[9]).is_err());
        let j = juntar(&[(a.clone(), Some(vec![3, 1])), (exemplo(2), None)]).unwrap(); let v = dados(&j).unwrap(); assert_eq!(v["paginas"].as_array().unwrap().len(), 4); assert_eq!(v["paginas"][0]["a"], 800.0);
        let (b, i) = anotar(&a, &[json!({"op":"criar","pagina":2,"tipo":"caneta","cor":"#112233","espessura":3,"pontos":[[10, 20], [30, 40]]})]).unwrap(); let v = dados(&b).unwrap(); assert_eq!(v["notas"][0]["pontos"], json!([[10.0, 20.0], [30.0, 40.0]])); assert_eq!(v["notas"][0]["pagina"], 2);
        for (g, x) in [(90, [780., 10.]), (180, [590., 780.]), (270, [20., 590.])] { let v = dados(&girar(&b, &[2], g).unwrap()).unwrap(); let p = &v["notas"][0]["pontos"][0]; assert!((p[0].as_f64().unwrap() - x[0]).abs() < 0.1 && (p[1].as_f64().unwrap() - x[1]).abs() < 0.1, "{g}: {p}"); }
        assert!(dados(&sem_notas(&b, false).unwrap()).unwrap()["notas"].as_array().unwrap().is_empty()); let (c, _) = anotar(&b, &[json!({"op":"apagar","id":i[0]})]).unwrap(); assert!(dados(&c).unwrap()["notas"].as_array().unwrap().is_empty());
    }
    #[cfg(windows)] #[test] fn windows_desenha() { let p = image::load_from_memory(&pagina_png(&exemplo(1), 1, 600).unwrap()).unwrap().to_rgb8(); assert_eq!(p.dimensions(), (600, 800)); assert_eq!(p.get_pixel(75, 75).0, [0, 0, 255]); assert_eq!(p.get_pixel(300, 400).0, [255, 255, 255]); }
}
