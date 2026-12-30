//! PDF marcado para leitores de tela: estrutura (títulos, parágrafos, listas, tabelas, figuras), ordem de leitura e texto alternativo.
//! Quem desenha deixa no SVG um traço fora da página com o número da marca; aqui ele vira marcação de conteúdo no PDF pronto.
use anyhow::{anyhow, Result};
use lopdf::{Dictionary, Document, Object, ObjectId, StringFormat};
use std::{cell::RefCell, collections::HashMap};

#[derive(Default)]
struct Est { liga: bool, ms: Vec<(String, String)>, pilha: Vec<String> }
thread_local! { static E: RefCell<Est> = RefCell::new(Est::default()); }
/// Liga a marcação nesta thread enquanto `f` roda e devolve as marcas feitas: (caminho, texto alternativo).
pub fn marcando<T>(liga: bool, f: impl FnOnce() -> T) -> (T, Vec<(String, String)>) {
    struct Fim; impl Drop for Fim { fn drop(&mut self) { E.with(|e| *e.borrow_mut() = Est::default()) } }
    E.with(|e| *e.borrow_mut() = Est { liga, ..Default::default() }); let _f = Fim; let r = f(); let v = E.with(|e| std::mem::take(&mut e.borrow_mut().ms)); (r, v)
}
pub fn ligado() -> bool { E.with(|e| e.borrow().liga) }
/// Entra num nível da estrutura (`Tag#chave`; vários com "/"). O que for marcado até `sai` fica dentro dele.
pub fn entra(seg: impl Into<String>) { E.with(|e| { let mut e = e.borrow_mut(); if e.liga { e.pilha.push(seg.into()) } }) }
pub fn sai() { E.with(|e| { e.borrow_mut().pilha.pop(); }) }
/// Marca o que vem a seguir no desenho como conteúdo do nível atual (e `extra`, se houver).
pub fn marca(extra: &str, alt: &str) -> String {
    E.with(|e| { let mut e = e.borrow_mut(); if !e.liga { return String::new() } let mut c = e.pilha.join("/"); if !extra.is_empty() { if !c.is_empty() { c.push('/') } c += extra } if c.contains("Artifact") || c.is_empty() { c = "Artifact".into() } e.ms.push((c, alt.to_owned())); format!("<path d=\"M-9000 {}h1v1h-1z\" fill=\"#000000\"/>", e.ms.len() - 1) })
}

/// Marca de um objeto do quadro: título, texto ou figura com o texto alternativo. Objeto decorativo fica fora da leitura.
pub fn objeto(o: &serde_json::Value) -> String {
    if !ligado() { return String::new() } let s = |v: &serde_json::Value| v.as_str().unwrap_or("").to_owned(); let id = s(&o["id"]).replace(['/', '#'], "-"); let tem = o["texto"]["ps"].as_array().is_some_and(|v| v.iter().any(|p| p.as_str().is_some_and(|x| !x.trim().is_empty()) || p["rs"].as_array().is_some_and(|r| r.iter().any(|x| !x["t"].as_str().unwrap_or("").trim().is_empty())))); let ph = s(&o["ph"]["tipo"]); let alt = s(&o["alt"]);
    let tag = match o["tipo"].as_str().unwrap_or("") { _ if o["decorativo"] == true => "Artifact", "tabela" => "Div", "linha" | "conector" if alt.is_empty() => "Artifact", _ if ph == "title" || ph == "ctrTitle" || ph == "titulo" => "H1", _ if tem => "P", _ => "Figure" };
    if tag == "Artifact" { entra("Artifact"); let r = marca("", ""); sai(); r } else { marca(&format!("{tag}#o{id}"), if tag == "Figure" { &alt } else { "" }) }
}
/// Volta ao que não é conteúdo (fundo, moldura).
pub fn enfeite() -> String { entra("Artifact"); let r = marca("", ""); sai(); r }

enum Filho { No(usize), Mc(ObjectId, ObjectId, i64), Anot(ObjectId, ObjectId) }
struct No { tag: String, alt: String, pai: usize, f: Vec<Filho> }
fn tx(s: &str) -> Object { let mut v = vec![0xFE, 0xFF]; for u in s.encode_utf16() { v.extend(u.to_be_bytes()) } Object::String(v, StringFormat::Hexadecimal) }
fn nome(s: &str) -> Object { Object::Name(s.as_bytes().to_vec()) }

/// Acha "-9000 N m … f" no conteúdo e devolve (posição logo depois da pintura, N).
fn acha(c: &[u8]) -> Vec<(usize, usize)> {
    let mut o = vec![]; let mut i = 0; let pal = |i: usize| -> (usize, usize) { let mut a = i; while a < c.len() && c[a].is_ascii_whitespace() { a += 1 } let mut b = a; while b < c.len() && !c[b].is_ascii_whitespace() { b += 1 } (a, b) };
    while let Some(k) = c[i..].windows(6).position(|w| w == b"-9000 ").map(|k| k + i) {
        i = k + 6; if k > 0 && !c[k - 1].is_ascii_whitespace() { continue } let (a, b) = pal(i); let Some(n) = std::str::from_utf8(&c[a..b]).ok().and_then(|s| s.parse::<f64>().ok()) else { continue }; if n < 0. { continue }
        let mut p = b; for _ in 0..40 { let (a, b) = pal(p); if a == b { break } p = b; if matches!(&c[a..b], b"f" | b"f*" | b"F") { o.push((b, n.round() as usize)); break } } i = p;
    }
    o
}

pub fn estrutura(f: Vec<u8>, ms: &[(String, String)]) -> Result<Vec<u8>> {
    let mut d = Document::load_mem(&f)?; let mut nos = vec![No { tag: "Document".into(), alt: String::new(), pai: 0, f: vec![] }]; let mut ids: HashMap<String, usize> = HashMap::new(); let pgs: Vec<ObjectId> = d.get_pages().into_values().collect(); let mut arv: Vec<Vec<usize>> = vec![]; let mut anots: Vec<(ObjectId, usize)> = vec![];
    for (pi, pg) in pgs.iter().enumerate() {
        let xid = { let p = d.get_dictionary(*pg)?; let r = p.get(b"Resources").and_then(|r| d.dereference(r)).map(|x| x.1)?.as_dict()?; r.get(b"XObject").and_then(|r| d.dereference(r)).map(|x| x.1)?.as_dict()?.get(b"S")?.as_reference()? };
        let st = d.get_object_mut(xid)?.as_stream_mut()?; if st.dict.has(b"Filter") { st.decompress()? } let c = std::mem::take(&mut st.content); let mut novo: Vec<u8> = Vec::with_capacity(c.len() + 256); novo.extend(b"/Artifact BMC\n"); let mut mcs = vec![]; let mut a = 0;
        for (p, n) in acha(&c) {
            novo.extend(&c[a..p]); a = p; let Some((cam, alt)) = ms.get(n).filter(|m| m.0 != "Artifact") else { novo.extend(b"\nEMC\n/Artifact BMC\n"); continue };
            let (mut eu, mut k) = (0, String::new()); for seg in cam.split('/') { k = format!("{k}/{seg}"); eu = *ids.entry(k.clone()).or_insert_with(|| { nos.push(No { tag: seg.split('#').next().unwrap_or("P").into(), alt: String::new(), pai: eu, f: vec![] }); let i = nos.len() - 1; nos[eu].f.push(Filho::No(i)); i }) }
            if nos[eu].alt.is_empty() { nos[eu].alt = alt.clone() } let id = mcs.len() as i64; let tag = nos[eu].tag.clone(); nos[eu].f.push(Filho::Mc(*pg, xid, id)); mcs.push(eu); novo.extend(format!("\nEMC\n/{tag} <</MCID {id}>> BDC\n").bytes());
        }
        novo.extend(&c[a..]); novo.extend(b"\nEMC\n"); st.content = novo; st.dict.set("StructParents", pi as i64); st.dict.set("Length", st.content.len() as i64); let _ = st.compress(); arv.push(mcs);
        let an: Vec<ObjectId> = d.get_dictionary(*pg)?.get(b"Annots").and_then(|x| d.dereference(x)).ok().and_then(|x| x.1.as_array().ok().map(|v| v.iter().filter_map(|x| x.as_reference().ok()).collect())).unwrap_or_default(); let p = d.get_object_mut(*pg)?.as_dict_mut()?; p.set("Tabs", nome("S")); p.set("StructParents", (pgs.len() + pi) as i64);
        for q in an { nos.push(No { tag: "Link".into(), alt: "Link".into(), pai: 0, f: vec![Filho::Anot(*pg, q)] }); let i = nos.len() - 1; nos[0].f.push(Filho::No(i)); anots.push((q, i)) }
    }
    let raiz = d.new_object_id(); let refs: Vec<ObjectId> = nos.iter().map(|_| d.new_object_id()).collect();
    for (i, n) in nos.iter().enumerate() {
        let ks: Vec<Object> = n.f.iter().map(|f| match f { Filho::No(j) => Object::Reference(refs[*j]), Filho::Mc(pg, x, id) => { let mut q = Dictionary::new(); q.set("Type", nome("MCR")); q.set("Pg", Object::Reference(*pg)); q.set("Stm", Object::Reference(*x)); q.set("MCID", *id); Object::Dictionary(q) } Filho::Anot(pg, a) => { let mut q = Dictionary::new(); q.set("Type", nome("OBJR")); q.set("Pg", Object::Reference(*pg)); q.set("Obj", Object::Reference(*a)); Object::Dictionary(q) } }).collect();
        let mut q = Dictionary::new(); q.set("Type", nome("StructElem")); q.set("S", nome(&n.tag)); q.set("P", Object::Reference(if i == 0 { raiz } else { refs[n.pai] })); q.set("K", Object::Array(ks)); if n.tag == "Figure" || !n.alt.is_empty() { q.set("Alt", tx(if n.alt.is_empty() { "Figura sem descrição" } else { &n.alt })) } if n.tag == "TH" { let mut a = Dictionary::new(); a.set("O", nome("Table")); a.set("Scope", nome("Column")); q.set("A", Object::Dictionary(a)) } d.objects.insert(refs[i], Object::Dictionary(q));
    }
    let mut nums: Vec<Object> = vec![]; for (i, v) in arv.iter().enumerate() { nums.push((i as i64).into()); nums.push(Object::Array(v.iter().map(|j| Object::Reference(refs[*j])).collect())) } let mut prox = 2 * pgs.len() as i64; for (a, i) in &anots { let q = d.get_object_mut(*a)?.as_dict_mut()?; q.set("StructParent", prox); let u = q.get(b"A").and_then(|x| x.as_dict()).ok().and_then(|x| x.get(b"URI").ok()).cloned(); q.set("Contents", u.unwrap_or_else(|| tx("Ir para outra parte do documento"))); nums.push(prox.into()); nums.push(Object::Reference(refs[*i])); prox += 1 }
    let mut pt = Dictionary::new(); pt.set("Nums", Object::Array(nums)); let pt = d.add_object(Object::Dictionary(pt)); let mut r = Dictionary::new(); r.set("Type", nome("StructTreeRoot")); r.set("K", Object::Array(vec![Object::Reference(refs[0])])); r.set("ParentTree", Object::Reference(pt)); r.set("ParentTreeNextKey", prox); d.objects.insert(raiz, Object::Dictionary(r));
    let cat = d.trailer.get(b"Root").and_then(|x| x.as_reference()).map_err(|_| anyhow!("PDF sem catálogo"))?; let c = d.get_object_mut(cat)?.as_dict_mut()?; c.set("StructTreeRoot", Object::Reference(raiz)); let mut m = Dictionary::new(); m.set("Marked", true); c.set("MarkInfo", Object::Dictionary(m)); let mut v = c.get(b"ViewerPreferences").and_then(|x| x.as_dict()).cloned().unwrap_or_default(); v.set("DisplayDocTitle", true); c.set("ViewerPreferences", Object::Dictionary(v));
    let mut o = vec![]; d.save_to(&mut o)?; Ok(o)
}

#[cfg(test)]
mod testes { use super::*; use crate::comum::{pdf, Pagina};
    #[test] fn marca_o_pdf() {
        let (svg, ms) = marcando(true, || { let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"200\" height=\"100\"><rect width=\"9\" height=\"9\" fill=\"#ff0000\"/>"); s += &marca("H1#1", ""); s += "<text x=\"5\" y=\"20\" font-family=\"Arial\" font-size=\"12\">Olá</text>"; entra("Table#2"); s += &format!("<g transform=\"translate(3,4)\">{}<text x=\"5\" y=\"40\" font-family=\"Arial\" font-size=\"12\">Célula</text></g>", marca("TR#1/TD#1/P#1", "")); sai(); s += &marca("Figure#3", "Um barco"); s + "<rect x=\"50\" y=\"50\" width=\"9\" height=\"9\" fill=\"#00ff00\"/></svg>" });
        assert_eq!(ms.len(), 3); assert!(marca("P", "").is_empty()); let f = estrutura(pdf(&[Pagina { svg, links: vec![(1., 1., 9., 9., "https://a/".into())] }], "T", &[]).unwrap(), &ms).unwrap(); let d = Document::load_mem(&f).unwrap(); let mut tags: Vec<String> = d.objects.values().filter_map(|o| o.as_dict().ok()).filter(|x| x.get(b"Type").and_then(|t| t.as_name()).is_ok_and(|t| t == b"StructElem")).map(|x| String::from_utf8_lossy(x.get(b"S").unwrap().as_name().unwrap()).into_owned()).collect(); tags.sort(); assert_eq!(tags.join(","), "Document,Figure,H1,Link,P,TD,TR,Table");
        let t = d.extract_text(&[1]).unwrap_or_default(); let _ = t; let c = d.catalog().unwrap(); assert!(c.has(b"MarkInfo") && c.has(b"StructTreeRoot"));
    }
}
