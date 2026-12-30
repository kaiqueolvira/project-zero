//! Controles de conteúdo (w:sdt), campos de formulário herdados, partes XML ligadas aos controles e macros do documento.
use crate::comum::*;
use anyhow::Result;
use serde_json::{json, Value};

fn liga(n: Option<No>) -> Option<bool> { n.map(|x| !matches!(at(x, "val"), Some("0" | "false" | "off"))) }
fn cru(x: &Value, k: &str, tag: &str) -> String { match t(x, k) { "" => String::new(), v => format!("<w:{tag} w:val=\"{}\"/>", esc(v)) } }
fn hex(s: &str) -> bool { s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|c| c.is_ascii_hexdigit()) }
fn ponto(s: &str, pad: char) -> String { format!("{:04X}", s.chars().next().unwrap_or(pad) as u32) }

/// Propriedades de um controle. `x`: tipo, titulo, marca, dica, vazio, trava, visual, cor, temp, multi, itens, fmt, data, on, sim, nao, mapa.
pub fn pr(x: &Value, id: i64) -> String {
    let mut o = format!("<w:sdtPr>{}{}<w:id w:val=\"{id}\"/>", cru(x, "titulo", "alias"), cru(x, "marca", "tag"));
    if let k @ ("sdtLocked" | "contentLocked" | "sdtContentLocked") = t(x, "trava") { o += &format!("<w:lock w:val=\"{k}\"/>") }
    if !t(x, "dica").is_empty() { o += &format!("<w:placeholder><w:docPart w:val=\"{}\"/></w:placeholder>", nome_dica(t(x, "dica"))) }
    if b(x, "temp") { o += "<w:temporary/>" } if b(x, "vazio") { o += "<w:showingPlcHdr/>" }
    let m = &x["mapa"]; if !t(m, "xpath").is_empty() { o += &format!("<w:dataBinding{} w:xpath=\"{}\" w:storeItemID=\"{}\"/>", if t(m, "ns").is_empty() { String::new() } else { format!(" w:prefixMappings=\"{}\"", esc(t(m, "ns"))) }, esc(t(m, "xpath")), esc(t(m, "item"))) }
    if let k @ ("tags" | "hidden") = t(x, "visual") { o += &format!("<w15:appearance w15:val=\"{k}\"/>") }
    if hex(t(x, "cor")) { o += &format!("<w15:color w:val=\"{}\"/>", &t(x, "cor")[1..]) }
    let itens = || lista(&x["itens"]).iter().map(|i| format!("<w:listItem w:displayText=\"{}\" w:value=\"{}\"/>", esc(t(i, "t")), esc(if t(i, "v").is_empty() { t(i, "t") } else { t(i, "v") }))).collect::<String>();
    o += &match t(x, "tipo") {
        "texto" => format!("<w:text{}/>", if b(x, "multi") { " w:multiLine=\"1\"" } else { "" }),
        "caixa" => format!("<w14:checkbox><w14:checked w14:val=\"{}\"/><w14:checkedState w14:val=\"{}\" w14:font=\"MS Gothic\"/><w14:uncheckedState w14:val=\"{}\" w14:font=\"MS Gothic\"/></w14:checkbox>", b(x, "on") as u8, ponto(t(x, "sim"), '☒'), ponto(t(x, "nao"), '☐')),
        "combo" => format!("<w:comboBox>{}</w:comboBox>", itens()), "lista" => format!("<w:dropDownList>{}</w:dropDownList>", itens()),
        "data" => { let d = t(x, "data"); format!("<w:date{}><w:dateFormat w:val=\"{}\"/><w:lid w:val=\"pt-BR\"/><w:storeMappedDataAs w:val=\"dateTime\"/><w:calendar w:val=\"gregorian\"/></w:date>", if d.len() == 10 { format!(" w:fullDate=\"{}T00:00:00Z\"", esc(d)) } else { String::new() }, esc(if t(x, "fmt").is_empty() { "dd/MM/yyyy" } else { t(x, "fmt") })) }
        "imagem" => "<w:picture/>".into(), "blocos" => format!("<w:docPartList><w:docPartGallery w:val=\"{}\"/></w:docPartList>", esc(if t(x, "galeria").is_empty() { "Quick Parts" } else { t(x, "galeria") })),
        "grupo" => "<w:group/>".into(), "rep" => "<w15:repeatingSection/>".into(), _ => "<w:richText/>".into(),
    };
    o + "</w:sdtPr>"
}
/// Lê as propriedades. None: não é um controle do usuário (sumário, bibliografia, número de página…).
pub fn ler_pr(sdt: No, dicas: &[(String, String)]) -> Option<Value> {
    let p = filho(sdt, "sdtPr")?; if filho(p, "docPartObj").is_some() || filho(p, "bibliography").is_some() || filho(p, "citation").is_some() { return None }
    let mut x = json!({"tipo":"rico"}); let v = |k: &str| filho(p, k).and_then(|q| at(q, "val")).unwrap_or("");
    for (k, tag) in [("titulo", "alias"), ("marca", "tag")] { if !v(tag).is_empty() { x[k] = json!(v(tag)) } }
    if matches!(v("lock"), "sdtLocked" | "contentLocked" | "sdtContentLocked") { x["trava"] = json!(v("lock")) }
    if let Some(d) = filho(p, "placeholder").and_then(|q| filho(q, "docPart")).and_then(|q| at(q, "val")).and_then(|n| dicas.iter().find(|q| q.0 == n)) { x["dica"] = json!(d.1) }
    if liga(filho(p, "temporary")) == Some(true) { x["temp"] = json!(true) } if liga(filho(p, "showingPlcHdr")) == Some(true) { x["vazio"] = json!(true) }
    if let Some(d) = filho(p, "dataBinding") { x["mapa"] = json!({"xpath":at(d, "xpath").unwrap_or(""),"item":at(d, "storeItemID").unwrap_or(""),"ns":at(d, "prefixMappings").unwrap_or("")}) }
    if matches!(v("appearance"), "tags" | "hidden") { x["visual"] = json!(v("appearance")) } if v("color").len() == 6 { let c = format!("#{}", v("color")); if hex(&c) { x["cor"] = json!(c) } }
    let itens = |q: No| json!(filhos(q, "listItem").map(|i| { let v = at(i, "value").unwrap_or(""); json!({"t":at(i, "displayText").unwrap_or(v),"v":v}) }).collect::<Vec<_>>());
    if let Some(q) = filho(p, "text") { x["tipo"] = json!("texto"); if at(q, "multiLine").is_some_and(|v| v != "0" && v != "false") { x["multi"] = json!(true) } }
    else if let Some(q) = filho(p, "checkbox") { x["tipo"] = json!("caixa"); x["on"] = json!(liga(filho(q, "checked")) == Some(true)); for (k, e) in [("sim", "checkedState"), ("nao", "uncheckedState")] { if let Some(c) = filho(q, e).and_then(|c| at(c, "val")).and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32) { x[k] = json!(c.to_string()) } } }
    else if let Some(q) = filho(p, "comboBox") { x["tipo"] = json!("combo"); x["itens"] = itens(q) } else if let Some(q) = filho(p, "dropDownList") { x["tipo"] = json!("lista"); x["itens"] = itens(q) }
    else if let Some(q) = filho(p, "date") { x["tipo"] = json!("data"); if let Some(d) = at(q, "fullDate").filter(|d| d.len() >= 10 && d.is_char_boundary(10)) { x["data"] = json!(&d[..10]) } if let Some(f) = filho(q, "dateFormat").and_then(|f| at(f, "val")) { x["fmt"] = json!(f) } }
    else if filho(p, "picture").is_some() { x["tipo"] = json!("imagem") } else if let Some(q) = filho(p, "docPartList") { x["tipo"] = json!("blocos"); if let Some(g) = filho(q, "docPartGallery").and_then(|g| at(g, "val")) { x["galeria"] = json!(g) } }
    else if filho(p, "group").is_some() { x["tipo"] = json!("grupo") } else if filho(p, "repeatingSection").is_some() { x["tipo"] = json!("rep") }
    Some(x)
}
/// Partes de um controle de repetição; qualquer outro controle tem uma parte só.
pub fn itens_de<'a, 'b>(sdt: No<'a, 'b>, x: &Value) -> Vec<No<'a, 'b>> {
    let Some(c) = filho(sdt, "sdtContent") else { return vec![] }; if t(x, "tipo") != "rep" { return vec![c] }
    let v: Vec<No> = c.children().filter(|q| q.is_element() && q.tag_name().name() == "sdt").filter_map(|q| q.children().find(|k| k.is_element() && k.tag_name().name() == "sdtContent")).collect(); if v.is_empty() { vec![c] } else { v }
}
/// Linhas da tabela, inclusive as que estão dentro de controles: (linha, controle, item).
pub fn linhas<'a, 'b>(tb: No<'a, 'b>, dicas: &[(String, String)]) -> Vec<(No<'a, 'b>, Value)> {
    let mut v = vec![]; for c in tb.children().filter(|c| c.is_element()) { match c.tag_name().name() { "tr" => v.push((c, Value::Null)),
        "sdt" => { let x = ler_pr(c, dicas).unwrap_or(json!({"tipo":"rico"})); let id = c.id().get() as i64; for (i, k) in itens_de(c, &x).into_iter().enumerate() { for r in k.children().filter(|r| r.is_element() && r.tag_name().name() == "tr") { v.push((r, com_id(&x, id, i))) } } }
        "customXml" | "ins" | "smartTag" => for r in c.children().filter(|r| r.is_element() && r.tag_name().name() == "tr") { v.push((r, Value::Null)) }, _ => {} } } v
}
pub fn com_id(x: &Value, id: i64, item: usize) -> Value { let mut o = x.clone(); o["id"] = json!(id); if t(x, "tipo") == "rep" { o["it"] = json!(item) } o }
/// Envolve blocos ou linhas seguidos que têm o mesmo controle.
pub fn envolve(v: Vec<(String, Value)>, prox: &mut usize) -> String {
    let mut o = String::new(); let mut i = 0; let mut novo = || { *prox += 1; 700_000_000 + *prox as i64 };
    while i < v.len() {
        let c = &v[i].1; if !c.is_object() { o += &v[i].0; i += 1; continue }
        let mut j = i; while j < v.len() && v[j].1["id"] == c["id"] { j += 1 }
        o += &format!("<w:sdt>{}<w:sdtContent>", pr(c, novo()));
        if t(c, "tipo") == "rep" { let mut k = i; while k < j { let it = &v[k].1["it"]; o += &format!("<w:sdt><w:sdtPr><w:id w:val=\"{}\"/><w15:repeatingSectionItem/></w:sdtPr><w:sdtContent>", novo()); while k < j && &v[k].1["it"] == it { o += &v[k].0; k += 1 } o += "</w:sdtContent></w:sdt>" } }
        else { for q in &v[i..j] { o += &q.0 } }
        o += "</w:sdtContent></w:sdt>"; i = j;
    } o
}

// ---------- texto de dica: vive no documento-glossário, como no Word ----------
fn nome_dica(s: &str) -> String { let h = s.bytes().fold(0xcbf29ce484222325u64, |h, c| (h ^ c as u64).wrapping_mul(0x100000001b3)); format!("SO{h:016X}") }
fn anda(v: &Value, f: &mut dyn FnMut(&Value)) { if v["attrs"]["cc"].is_object() { f(&v["attrs"]["cc"]) } for m in lista(&v["marks"]) { if t(m, "type") == "cc" { f(&m["attrs"]["x"]) } } for c in lista(&v["content"]) { anda(c, f) } }
fn anda_doc(doc: &Value, f: &mut dyn FnMut(&Value)) { anda(doc, f); for k in ["cab", "rod"] { for p in ["padrao", "primeira", "pares"] { for c in lista(&doc["attrs"][k][p]) { anda(c, f) } } } }
pub fn glossario(doc: &Value, ns: &str) -> Option<String> {
    let mut d: Vec<String> = vec![]; anda_doc(doc, &mut |x| { let s = t(x, "dica"); if !s.is_empty() && !d.iter().any(|q| q == s) { d.push(s.into()) } }); if d.is_empty() { return None }
    Some(format!("<w:glossaryDocument {ns}><w:docParts>{}</w:docParts></w:glossaryDocument>", d.iter().map(|s| { let n = nome_dica(s); format!("<w:docPart><w:docPartPr><w:name w:val=\"{n}\"/><w:category><w:name w:val=\"General\"/><w:gallery w:val=\"placeholder\"/></w:category><w:types><w:type w:val=\"bbPlcHdr\"/></w:types><w:behaviors><w:behavior w:val=\"content\"/></w:behaviors><w:guid w:val=\"{{{}-{}-4000-8000-000000000000}}\"/></w:docPartPr><w:docPartBody><w:p><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p></w:docPartBody></w:docPart>", &n[2..10], &n[10..14], esc(s)) }).collect::<String>()))
}
pub fn dicas(p: &Partes) -> Vec<(String, String)> {
    let Some(d) = texto_de(p, "word/glossary/document.xml").and_then(|s| xml(s).ok()) else { return vec![] };
    d.descendants().filter(|n| n.is_element() && n.tag_name().name() == "docPart").filter_map(|x| { let n = desc(x, "docPartPr").and_then(|q| filho(q, "name")).and_then(|q| at(q, "val"))?; let s: String = filho(x, "docPartBody")?.descendants().filter(|q| q.is_element() && q.tag_name().name() == "t").filter_map(|q| q.text()).collect(); Some((n.to_owned(), s)) }).collect()
}

// ---------- campos de formulário herdados ----------
pub fn form_texto(x: &Value) -> String { match t(x, "k") { "caixa" => if b(x, "on") { "☒" } else { "☐" }.into(), "lista" => lista(&x["itens"]).get(x["sel"].as_u64().unwrap_or(0) as usize).and_then(Value::as_str).unwrap_or("     ").into(), _ => match t(x, "v") { "" => "\u{2002}".repeat(5), s => s.into() } } }
pub fn form_xml(x: &Value, rp: &str) -> String {
    let k = t(x, "k"); let mut f = format!("<w:ffData><w:name w:val=\"{}\"/><w:enabled{}/><w:calcOnExit w:val=\"{}\"/>", esc(t(x, "nome")), if b(x, "off") { " w:val=\"0\"" } else { "" }, b(x, "calc") as u8);
    for (c, tag) in [("ajuda", "helpText"), ("status", "statusText")] { if !t(x, c).is_empty() { f += &format!("<w:{tag} w:type=\"text\" w:val=\"{}\"/>", esc(t(x, c))) } }
    let (inst, res) = match k {
        "caixa" => { f += &format!("<w:checkBox>{}<w:default w:val=\"{}\"/><w:checked w:val=\"{}\"/></w:checkBox>", n(x, "tam").map(|v| format!("<w:size w:val=\"{}\"/>", (v * 2.) as i64)).unwrap_or("<w:sizeAuto/>".into()), b(x, "pad") as u8, b(x, "on") as u8); ("FORMCHECKBOX", String::new()) }
        "lista" => { f += &format!("<w:ddList><w:result w:val=\"{}\"/>{}</w:ddList>", x["sel"].as_u64().unwrap_or(0), lista(&x["itens"]).iter().filter_map(Value::as_str).map(|s| format!("<w:listEntry w:val=\"{}\"/>", esc(s))).collect::<String>()); ("FORMDROPDOWN", String::new()) }
        _ => { let tp = match t(x, "tp") { v @ ("number" | "date" | "currentDate" | "currentTime" | "calculated") => format!("<w:type w:val=\"{v}\"/>"), _ => String::new() }; f += &format!("<w:textInput>{tp}{}{}{}</w:textInput>", if t(x, "pad").is_empty() { String::new() } else { format!("<w:default w:val=\"{}\"/>", esc(t(x, "pad"))) }, n(x, "max").filter(|v| *v > 0.).map(|v| format!("<w:maxLength w:val=\"{}\"/>", v as i64)).unwrap_or_default(), if t(x, "fmt").is_empty() { String::new() } else { format!("<w:format w:val=\"{}\"/>", esc(t(x, "fmt"))) }); ("FORMTEXT", form_texto(x)) }
    }; f += "</w:ffData>";
    let ch = |tp: &str, d: &str| if d.is_empty() { format!("<w:r>{rp}<w:fldChar w:fldCharType=\"{tp}\"/></w:r>") } else { format!("<w:r>{rp}<w:fldChar w:fldCharType=\"{tp}\">{d}</w:fldChar></w:r>") };
    format!("{}<w:r>{rp}<w:instrText xml:space=\"preserve\"> {inst} </w:instrText></w:r>{}{}{}", ch("begin", &f), ch("separate", ""), if res.is_empty() { String::new() } else { format!("<w:r>{rp}<w:t xml:space=\"preserve\">{}</w:t></w:r>", esc(&res)) }, ch("end", ""))
}
pub fn ler_ff(c: No) -> Value {
    let Some(f) = filho(c, "ffData") else { return Value::Null }; let v = |q: No, k: &str| filho(q, k).and_then(|z| at(z, "val")).unwrap_or("").to_owned(); let mut x = json!({"nome":v(f, "name")});
    if liga(filho(f, "enabled")) == Some(false) { x["off"] = json!(true) } if liga(filho(f, "calcOnExit")) == Some(true) { x["calc"] = json!(true) } for (c, tag) in [("ajuda", "helpText"), ("status", "statusText")] { if !v(f, tag).is_empty() { x[c] = json!(v(f, tag)) } }
    if let Some(q) = filho(f, "checkBox") { x["k"] = json!("caixa"); let p = liga(filho(q, "default")) == Some(true); x["pad"] = json!(p); x["on"] = json!(liga(filho(q, "checked")).unwrap_or(p)); if let Some(s) = filho(q, "size").and_then(|s| atn(s, "val")) { x["tam"] = json!(s / 2.) } }
    else if let Some(q) = filho(f, "ddList") { x["k"] = json!("lista"); x["itens"] = json!(filhos(q, "listEntry").filter_map(|e| at(e, "val")).collect::<Vec<_>>()); x["sel"] = json!(v(q, "result").parse::<u64>().or(v(q, "default").parse()).unwrap_or(0)) }
    else { x["k"] = json!("texto"); x["v"] = json!(""); if let Some(q) = filho(f, "textInput") { for (c, tag) in [("tp", "type"), ("pad", "default"), ("fmt", "format")] { if !v(q, tag).is_empty() { x[c] = json!(v(q, tag)) } } if let Ok(m) = v(q, "maxLength").parse::<u32>() { x["max"] = json!(m) } } } x
}
/// Fecha a leitura do campo: o resultado de texto só com espaços é "vazio".
pub fn fim_ff(mut x: Value) -> Value { if t(&x, "k") == "texto" && t(&x, "v").trim_matches(|c: char| c == '\u{2002}' || c == ' ').is_empty() { x["v"] = json!("") } json!({"tipo":"form","x":x}) }

// ---------- partes XML e macros ----------
const NS_M: &str = "urn:superoffice:macros";
/// (nome da parte, conteúdo) das partes XML do documento, das propriedades delas e das macros guardadas no .docx.
pub fn partes_xml(doc: &Value) -> Vec<(String, String, Option<(String, String)>)> {
    let cf = &doc["attrs"]["conf"]; let mut v = vec![];
    for (i, x) in lista(&cf["xml"]).iter().enumerate() { let s = t(x, "xml"); let Ok(d) = xml(s) else { continue }; let ns = d.root_element().tag_name().namespace().unwrap_or(""); let k = 20 + i;
        v.push((format!("customXml/item{k}.xml"), s.to_owned(), Some((format!("customXml/itemProps{k}.xml"), format!("<ds:datastoreItem ds:itemID=\"{}\" xmlns:ds=\"http://schemas.openxmlformats.org/officeDocument/2006/customXml\">{}</ds:datastoreItem>", esc(t(x, "id")), if ns.is_empty() { "<ds:schemaRefs/>".into() } else { format!("<ds:schemaRefs><ds:schemaRef ds:uri=\"{}\"/></ds:schemaRefs>", esc(ns)) }))))) }
    if !lista(&cf["macros"]).is_empty() { v.push(("customXml/item9.xml".into(), format!("<macros xmlns=\"{NS_M}\">{}</macros>", para_b64(json!({"macros":cf["macros"],"vba":cf["vba"]}).to_string().as_bytes())), None)) } v
}
pub fn ler_partes(p: &Partes, cf: &mut Value) {
    let mut v = vec![]; let mut nomes: Vec<&String> = p.keys().filter(|k| k.starts_with("customXml/item") && !k.contains("Props")).collect(); nomes.sort();
    for k in nomes { let Some(s) = texto_de(p, k) else { continue }; let s = s.trim_start_matches('\u{feff}');
        if s.contains(NS_M) { if let Some(o) = xml(s).ok().and_then(|d| d.root_element().text().map(str::to_owned)).and_then(|b| de_b64(&b).ok()).and_then(|b| serde_json::from_slice::<Value>(&b).ok()) { cf["macros"] = o["macros"].clone(); if o["vba"].is_string() { cf["vba"] = o["vba"].clone() } } continue }
        let Some(id) = texto_de(p, &k.replace("item", "itemProps")).and_then(|q| xml(q).ok()).and_then(|d| at(d.root_element(), "itemID").map(str::to_owned)) else { continue };
        if s.contains("officeDocument/2006/bibliography") || xml(s).is_err() { continue } v.push(json!({"id":id,"xml":s})) }
    if !v.is_empty() { cf["xml"] = json!(v) }
    if let Some(d) = p.get("word/vbaProject.bin") { if let Ok(m) = crate::planilha::macros::ler(d) { cf["vba"] = json!(para_b64(d)); cf["macros"] = json!(m) } }
}
/// Põe o projeto de macros no pacote .docm/.dotm. Sem mudança no código, volta o projeto original byte a byte.
pub fn poe_vba(p: &mut Partes, cf: &Value) -> Result<()> {
    if lista(&cf["macros"]).is_empty() { return Ok(()) }
    let d = match cf["vba"].as_str().filter(|_| cf["vbaMudou"] != true) { Some(b) => de_b64(b)?, None => { let mut m = lista(&cf["macros"]).to_vec(); if !m.iter().any(|x| t(x, "tipo") == "documento") { m.insert(0, json!({"nome":"ThisDocument","tipo":"documento","codigo":""})) } for x in &mut m { if t(x, "tipo") == "documento" { x["base"] = json!("1Normal.ThisDocument") } } crate::planilha::macros::grava_sobre(cf["vba"].as_str().and_then(|b| de_b64(b).ok()).as_deref(), &m)? } };
    p.insert("word/vbaProject.bin".into(), d); let troca = |p: &mut Partes, k: &str, de: &str, para: &str| if let Some(s) = texto_de(p, k).map(|s| s.replacen(de, para, 1)) { p.insert(k.into(), s.into_bytes()); };
    troca(p, "[Content_Types].xml", "<Default ", "<Default Extension=\"bin\" ContentType=\"application/vnd.ms-office.vbaProject\"/><Default ");
    troca(p, "word/_rels/document.xml.rels", "</Relationships>", "<Relationship Id=\"rIdVba\" Type=\"http://schemas.microsoft.com/office/2006/relationships/vbaProject\" Target=\"vbaProject.bin\"/></Relationships>"); Ok(())
}
/// Preenche pelo título, pela marca ou pelo nome do campo. Devolve quantos mudaram.
pub fn preenche(doc: &mut Value, nome: &str, valor: &Value) -> usize {
    fn casa(x: &Value, n: &str) -> bool { ["titulo", "marca", "nome"].iter().any(|k| !t(x, k).is_empty() && t(x, k) == n) }
    fn vai(v: &mut Value, nome: &str, valor: &Value, k: &mut usize) {
        if let Some(c) = v["content"].as_array_mut() {
            let mut o: Vec<Value> = vec![]; let mut feito: Option<Value> = None;
            for mut q in std::mem::take(c) {
                if q["type"] == "campo" && q["attrs"]["tipo"] == "form" && casa(&q["attrs"]["x"], nome) { let x = &mut q["attrs"]["x"]; match t(x, "k").to_owned().as_str() { "caixa" => x["on"] = json!(verdade(valor)), "lista" => { let s = tx(valor); if let Some(i) = lista(&x["itens"]).iter().position(|z| z == &json!(s)) { x["sel"] = json!(i) } else { o.push(q); continue } } _ => x["v"] = json!(tx(valor)) } *k += 1; o.push(q); continue }
                let m = lista(&q["marks"]).iter().find(|m| t(m, "type") == "cc" && casa(&m["attrs"]["x"], nome)).cloned();
                if let Some(m) = m { let id = m["attrs"]["id"].clone(); if feito.as_ref() == Some(&id) { continue } feito = Some(id); let mut x = m["attrs"]["x"].clone(); let s = match t(&x, "tipo") { "caixa" => { x["on"] = json!(verdade(valor)); let k = if verdade(valor) { "sim" } else { "nao" }; let s = t(&x, k); if s.is_empty() { if verdade(valor) { "☒" } else { "☐" }.to_owned() } else { s.to_owned() } } "data" => { let s = tx(valor); if s.len() == 10 && s.as_bytes()[4] == b'-' { x["data"] = json!(s); chrono::NaiveDate::parse_from_str(&s, "%Y-%m-%d").ok().and_then(|d| d.and_hms_opt(0, 0, 0)).map(|d| super::campos::data(d, if t(&x, "fmt").is_empty() { "dd/MM/yyyy" } else { t(&x, "fmt") })).unwrap_or(s) } else { s } } _ => tx(valor) };
                    if let Some(o) = x.as_object_mut() { o.remove("vazio"); } let ms: Vec<Value> = lista(&q["marks"]).iter().filter(|z| !(t(z, "type") == "cor" && b(&m["attrs"]["x"], "vazio"))).map(|z| if t(z, "type") == "cc" { json!({"type":"cc","attrs":{"id":m["attrs"]["id"],"x":x}}) } else { z.clone() }).collect(); *k += 1; if !s.is_empty() { o.push(json!({"type":"text","text":s,"marks":ms})) } continue }
                vai(&mut q, nome, valor, k); o.push(q)
            } *c = o
        }
    }
    let mut k = 0; vai(doc, nome, valor, &mut k); k
}
fn verdade(v: &Value) -> bool { match v { Value::Bool(b) => *b, Value::Number(n) => n.as_f64() != Some(0.), Value::String(s) => matches!(s.to_lowercase().as_str(), "sim" | "true" | "1" | "x" | "verdadeiro"), _ => false } }
fn tx(v: &Value) -> String { v.as_str().map(str::to_owned).unwrap_or_else(|| if v.is_null() { String::new() } else { v.to_string() }) }
/// Lista dos controles e campos, para o painel e para o MCP.
pub fn lista_ctl(doc: &Value) -> Vec<Value> {
    fn vai(v: &Value, o: &mut Vec<Value>) { if v["type"] == "campo" && v["attrs"]["tipo"] == "form" { let x = &v["attrs"]["x"]; o.push(json!({"nome":x["nome"],"tipo":format!("form-{}", t(x, "k")),"valor":form_texto(x).trim_matches('\u{2002}')})) }
        if v["attrs"]["cc"].is_object() { let x = &v["attrs"]["cc"]; if !o.iter().any(|q| q["bloco"] == x["id"]) { o.push(json!({"titulo":x["titulo"],"marca":x["marca"],"tipo":x["tipo"],"bloco":x["id"]})) } }
        for m in lista(&v["marks"]) { if t(m, "type") == "cc" { let x = &m["attrs"]["x"]; let s = if b(x, "vazio") { "" } else { t(v, "text") }; if let Some(q) = o.last_mut().filter(|q| q["id"] == m["attrs"]["id"] && !q["id"].is_null()) { q["valor"] = json!(format!("{}{s}", t(q, "valor"))) } else { o.push(json!({"id":m["attrs"]["id"],"titulo":x["titulo"],"marca":x["marca"],"tipo":x["tipo"],"valor":s})) } } } for c in lista(&v["content"]) { vai(c, o) } }
    let mut o = vec![]; vai(doc, &mut o); for x in &mut o { if t(x, "tipo") == "caixa" { x["valor"] = json!(t(x, "valor") != "☐") } } o
}

#[cfg(test)]
mod testes {
    use super::*;
    fn doc(c: Value) -> Value { let mut d = super::super::estilos::doc_vazio(); d["content"] = c; d }
    #[test] fn controles_vao_e_voltam() {
        let cc = |id: i64, x: Value, s: &str| json!({"type":"text","text":s,"marks":[{"type":"cc","attrs":{"id":id,"x":x}}]});
        let mut d = doc(json!([{"type":"paragraph","attrs":{"estilo":"Normal"},"content":[{"type":"text","text":"Nome: "}, cc(1, json!({"tipo":"texto","titulo":"Nome","marca":"nome","dica":"Digite <aqui>","vazio":true,"trava":"sdtLocked","cor":"#FF0000"}), "Digite <aqui>"), cc(2, json!({"tipo":"caixa","titulo":"Aceito","on":true}), "☒"), cc(3, json!({"tipo":"lista","titulo":"Cor","itens":[{"t":"Azul","v":"a"}]}), "Azul"), cc(4, json!({"tipo":"data","titulo":"Dia","data":"2026-12-23","fmt":"dd/MM/yyyy"}), "23/12/2026"), {"type":"campo","attrs":{"tipo":"form","x":{"k":"texto","nome":"Texto1","v":"","max":9}}}, {"type":"campo","attrs":{"tipo":"form","x":{"k":"lista","nome":"L1","itens":["Um","Dois"],"sel":1}}}]},
            {"type":"paragraph","attrs":{"estilo":"Normal","cc":{"id":9,"tipo":"rep","titulo":"Itens","it":0}},"content":[{"type":"text","text":"item A"}]}, {"type":"paragraph","attrs":{"estilo":"Normal","cc":{"id":9,"tipo":"rep","titulo":"Itens","it":1}},"content":[{"type":"text","text":"item B"}]}]));
        d["attrs"]["conf"]["xml"] = json!([{"id":"{11111111-2222-3333-4444-555555555555}","xml":"<ficha><nome>Ana</nome></ficha>"}]); d["attrs"]["conf"]["macros"] = json!([{"nome":"Modulo1","tipo":"padrao","codigo":"Sub Oi()\nEnd Sub"}]);
        let g = super::super::docx::gravar(&d, &[]).unwrap(); let v = super::super::docx::ler(&g).unwrap(); let l = lista_ctl(&v);
        assert_eq!(l.iter().map(|x| t(x, "tipo")).collect::<Vec<_>>(), ["texto", "caixa", "lista", "data", "form-texto", "form-lista", "rep"]); let m = &v["content"][0]["content"][1]["marks"]; let x = lista(m).iter().find(|m| t(m, "type") == "cc").unwrap()["attrs"]["x"].clone();
        assert_eq!((t(&x, "dica"), &x["vazio"], t(&x, "trava"), t(&x, "cor")), ("Digite <aqui>", &json!(true), "sdtLocked", "#FF0000")); assert_eq!(l[5]["valor"], "Dois"); assert_eq!(v["content"][2]["attrs"]["cc"]["it"], 1);
        assert!(t(&v["attrs"]["conf"]["xml"][0], "xml").ends_with("<ficha><nome>Ana</nome></ficha>")); assert_eq!(v["attrs"]["conf"]["macros"][0]["nome"], "Modulo1");
        let mut v = v; assert_eq!(preenche(&mut v, "nome", &json!("Bia")), 1); assert_eq!(preenche(&mut v, "Aceito", &json!(false)), 1); let l = lista_ctl(&v); assert_eq!(l[0]["valor"], "Bia"); assert_eq!(l[1]["valor"], false);
        let dm = super::super::formatos::tipo(g, "docm").unwrap(); let p = abrir_zip(&dm).unwrap(); assert!(p.contains_key("word/vbaProject.bin")); let z = super::super::docx::ler(&dm).unwrap(); assert!(lista(&z["attrs"]["conf"]["macros"]).iter().any(|m| t(m, "codigo").contains("Sub Oi")));
    }
}
