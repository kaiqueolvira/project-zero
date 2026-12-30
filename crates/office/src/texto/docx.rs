//! Gravação e leitura de .docx (WordprocessingML).
use super::{controles, desenho, estilos::*, folha, props, tabela, tema as tm};
use crate::comum::*;
use anyhow::{anyhow, Result};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

const NS: &str = r#"xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:w14="http://schemas.microsoft.com/office/word/2010/wordml" xmlns:w15="http://schemas.microsoft.com/office/word/2012/wordml" xmlns:v="urn:schemas-microsoft-com:vml" xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape" xmlns:wpg="http://schemas.microsoft.com/office/word/2010/wordprocessingGroup" xmlns:wpc="http://schemas.microsoft.com/office/word/2010/wordprocessingCanvas" mc:Ignorable="w14 w15""#;
const RT: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
fn tw(v: f64) -> i64 { (v * 20.).round() as i64 }
fn data_iso(v: &str) -> String { let d = v.trim_end_matches('Z'); if d.len() < 19 { "2000-01-01T00:00:00Z".into() } else { format!("{}Z", &d[..19]) } }

// ================= gravação =================
#[derive(Default)]
struct Rels { v: Vec<(String, String, bool)> }
impl Rels {
    fn add(&mut self, tipo: &str, alvo: &str, ext: bool) -> String {
        if let Some(i) = self.v.iter().position(|x| x.0 == tipo && x.1 == alvo) { return format!("rId{}", i + 1) }
        self.v.push((tipo.into(), alvo.into(), ext)); format!("rId{}", self.v.len())
    }
    fn xml(&self) -> String {
        format!("{CAB}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{}</Relationships>",
            self.v.iter().enumerate().map(|(i, (t, a, e))| format!("<Relationship Id=\"rId{}\" Type=\"{}\" Target=\"{}\"{}/>", i + 1, if t.contains(':') { t.clone() } else { format!("{RT}/{t}") }, esc(a), if *e { " TargetMode=\"External\"" } else { "" })).collect::<String>())
    }
}
struct Grava<'a> { est: &'a Value, rels: Rels, midias: Vec<(String, Vec<u8>)>, listas: Vec<(String, Value)>, notas: Vec<Value>, fins: Vec<Value>, id: usize, sumario: &'a [(usize, String, usize)], doc: &'a Value, coms_abertos: Vec<i64>, coms_usados: Vec<i64>, sects: HashMap<usize, String>, des: desenho::Pacote<'a>, tema: &'a Value }

/// `sumario`: títulos já paginados (nível, texto, página), para o sumário sair pronto.
pub fn gravar(doc: &Value, sumario: &[(usize, String, usize)]) -> Result<Vec<u8>> {
    let a = &doc["attrs"]; let est = &a["estilos"];
    let tema = desenho::tema(doc); let base = json!({"tema":tema,"midia":{}});
    let mut g = Grava { des: desenho::Pacote::novo(&base), tema: &tema, est, rels: Rels::default(), midias: vec![], listas: vec![], notas: vec![], fins: vec![], id: 1, sumario, doc, coms_abertos: vec![], coms_usados: vec![], sects: HashMap::new() };
    g.rels.add("styles", "styles.xml", false); g.rels.add("settings", "settings.xml", false);
    // Listas presas a estilos entram primeiro: o estilo aponta para elas mesmo sem parágrafo.
    for e in est.as_object().into_iter().flatten().map(|x| x.1) { if e["lista"].is_object() { g.num_de(&e["lista"]); } }
    for (nome, n) in a["listas"].as_object().into_iter().flatten() { g.num_de(&json!({"id":format!("estilo {nome}"),"fmt":"def","n":n,"nome":nome})); }
    let mut partes: Vec<(String, Vec<u8>)> = vec![]; let mut ct = String::new(); let mut sect = String::new();
    // Cabeçalhos e rodapés: cada parte tem as próprias relações.
    let marca = (a["marca"]["img"].is_string() || !t(&a["marca"], "texto").is_empty()).then_some(&a["marca"]); let mut nmarca = 0;
    let secs = super::pagina::secoes(doc);
    for (si, sc) in secs.iter().enumerate() {
    sect.clear();
    for el in ["header", "footer"] {
        for (tipo, w) in [("padrao", "default"), ("primeira", "first"), ("pares", "even")] {
            let c = lista(&(if el == "header" { &sc.cab } else { &sc.rod })[tipo]); let usa = tipo == "padrao" || if tipo == "primeira" { sc.primeira } else { b(a, tipo) }; let proprio = (if el == "header" { &sc.cab } else { &sc.rod })[tipo].is_array();
            if !usa || (si > 0 && !proprio) || (si == 0 && c.is_empty() && !(el == "header" && marca.is_some()) && tipo == "padrao") { continue }
            let corpo_rels = std::mem::take(&mut g.rels);
            let mut x = if c.is_empty() { "<w:p/>".to_owned() } else { g.blocos(c) };
            if let (Some(m), "header") = (marca, el) { nmarca += 1; let (papel, mg) = medidas_sec(&sc.g); x = folha::marca_xml(m, papel, mg, nmarca, &mut |u| g.midia(u).map(|q| q.0)).unwrap_or_default() + &x; }
            let r = std::mem::replace(&mut g.rels, corpo_rels);
            let nome = format!("{el}{}.xml", 1 + si * 3 + ["default", "first", "even"].iter().position(|y| *y == w).unwrap_or(0));
            let tag = if el == "header" { "w:hdr" } else { "w:ftr" };
            partes.push((format!("word/{nome}"), format!("{CAB}<{tag} {NS}>{x}</{tag}>").into_bytes()));
            if !r.v.is_empty() { partes.push((format!("word/_rels/{nome}.rels"), r.xml().into_bytes())); }
            ct += &format!("<Override PartName=\"/word/{nome}\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.{el}+xml\"/>");
            let id = g.rels.add(el, &nome, false); sect += &format!("<w:{el}Reference w:type=\"{w}\" r:id=\"{id}\"/>");
        }
    }
    sect += &propriedades_sec(a, sc);
    if si + 1 < secs.len() { let q = &doc["content"][sc.fim - 1]["attrs"]["secao"]; g.sects.insert(q as *const Value as usize, format!("<w:sectPr>{sect}</w:sectPr>")); }
    }
    // Subdocumento: no arquivo mestre fica só o vínculo; o conteúdo mora no arquivo dele.
    let subs = &doc["attrs"]["subs"]; let mestre: Vec<Value>; let raiz_c = if subs.as_object().is_some_and(|m| !m.is_empty()) { let mut feitos: Vec<String> = vec![]; mestre = lista(&doc["content"]).iter().filter_map(|x| match x["attrs"]["sub"].as_str().filter(|k| subs[*k]["cam"].is_string()) { None => Some(x.clone()), Some(k) if feitos.iter().any(|f| f == k) => None, Some(k) => { feitos.push(k.to_owned()); Some(json!({"type":"subdoc","cam":subs[k]["cam"]})) } }).collect(); &mestre[..] } else { lista(&doc["content"]) };
    let mut corpo = g.blocos(raiz_c);
    if corpo.is_empty() || corpo.ends_with("</w:tbl>") || corpo.ends_with("</w:sdt>") { corpo += "<w:p/>"; }

    // Notas
    for (nomes, un, v) in [("footnotes", "footnote", std::mem::take(&mut g.notas)), ("endnotes", "endnote", std::mem::take(&mut g.fins))] {
        if v.is_empty() { continue }
        let sp = &a["conf"]["notas"]["sep"]; let linha = match sp.as_str() { Some("nada") => String::new(), Some("inteira") => "<w:r><w:continuationSeparator/></w:r>".into(), _ => if sp["t"].is_string() { format!("<w:r><w:rPr><w:sz w:val=\"20\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>", esc(t(sp, "t"))) } else { "<w:r><w:separator/></w:r>".into() } };
        let rels0 = std::mem::take(&mut g.rels);
        let mut x = format!("{CAB}<w:{nomes} {NS}><w:{un} w:type=\"separator\" w:id=\"-1\"><w:p>{linha}</w:p></w:{un}><w:{un} w:type=\"continuationSeparator\" w:id=\"0\"><w:p><w:r><w:continuationSeparator/></w:r></w:p></w:{un}>");
        for (i, nt) in v.iter().enumerate() {
            let ps: Vec<Value> = super::refs::paragrafos_nota("", &super::refs::corpo_nota(nt)).into_iter().enumerate().map(|(k, mut p)| { if k == 0 { if let Some(c) = p["content"].as_array_mut() { c.remove(0); } } p }).collect(); let mut c = g.blocos(&ps);
            let r = format!("<w:r><w:rPr><w:vertAlign w:val=\"superscript\"/></w:rPr><w:{un}Ref/></w:r>"); let em = c.find("</w:pPr>").map(|q| q + 8).or_else(|| c.find('>').map(|q| q + 1)).unwrap_or(0); c.insert_str(em, &r); x += &format!("<w:{un} w:id=\"{}\">{c}</w:{un}>", i + 1);
        }
        let rn = std::mem::replace(&mut g.rels, rels0); if !rn.v.is_empty() { partes.push((format!("word/_rels/{nomes}.xml.rels"), rn.xml().into_bytes())); }
        partes.push((format!("word/{nomes}.xml"), (x + &format!("</w:{nomes}>")).into_bytes())); g.rels.add(nomes, &format!("{nomes}.xml"), false);
        ct += &format!("<Override PartName=\"/word/{nomes}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.{nomes}+xml\"/>");
    }
    // Comentários (respostas e "resolvido" ficam em commentsExtended)
    let cs = lista(&a["comentarios"]);
    if !cs.is_empty() {
        let pid = |c: &Value| format!("{:08X}", 0x10000000u32 + n(c, "id").unwrap_or(0.) as u32);
        let mut x = format!("{CAB}<w:comments {NS}>"); let mut e = format!("{CAB}<w15:commentsEx {NS}>");
        for c in cs {
            let au = t(c, "autor"); let ini: String = au.split_whitespace().filter_map(|p| p.chars().next()).take(3).collect();
            x += &format!("<w:comment w:id=\"{}\" w:author=\"{}\" w:date=\"{}\" w:initials=\"{}\"><w:p w14:paraId=\"{}\"><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p></w:comment>", c["id"], esc(au), data_iso(t(c, "data")), esc(&ini), pid(c), esc(t(c, "texto")));
            let pai = cs.iter().find(|p| !c["pai"].is_null() && p["id"] == c["pai"]).map(|p| format!(" w15:paraIdParent=\"{}\"", pid(p))).unwrap_or_default();
            e += &format!("<w15:commentEx w15:paraId=\"{}\"{pai} w15:done=\"{}\"/>", pid(c), b(c, "resolvido") as u8);
        }
        partes.push(("word/comments.xml".into(), (x + "</w:comments>").into_bytes())); partes.push(("word/commentsExtended.xml".into(), (e + "</w15:commentsEx>").into_bytes()));
        g.rels.add("comments", "comments.xml", false); g.rels.add("http://schemas.microsoft.com/office/2011/relationships/commentsExtended", "commentsExtended.xml", false);
        ct += "<Override PartName=\"/word/comments.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml\"/><Override PartName=\"/word/commentsExtended.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.commentsExtended+xml\"/>";
    }
    // Numeração: um abstractNum por (lista, formato)
    if !g.listas.is_empty() {
        let (mut ab, mut nu) = (String::new(), String::new());
        let mut pics: Vec<String> = vec![]; let mut nr = Rels::default();
        for (i, (_, l)) in g.listas.iter().enumerate() {
            ab += &format!("<w:abstractNum w:abstractNumId=\"{i}\"><w:multiLevelType w:val=\"{}\"/>", if l["n"].is_array() || t(l, "fmt") == "multi" { "multilevel" } else { "hybridMultilevel" });
            if let Some(nm) = l["nome"].as_str().filter(|x| !x.is_empty()) { ab += &format!("<w:styleLink w:val=\"{}\"/>", esc(&id_lista(nm))); }
            for nv in 0..9 {
                let (f, tx) = nivel_l(l, nv); let d = &l["n"][nv]; let (re, de) = recuo_lista(l, nv); let ini = n(d, "ini").or(if nv == 0 { n(l, "ini") } else { None }).unwrap_or(1.) as i64;
                let mut c = d["c"].as_object().cloned().unwrap_or_default(); let simb = f == "bullet" && !c.contains_key("fonte"); if simb { c.insert("fonte".into(), json!("Segoe UI Symbol")); }
                let rp = rpr(&Value::Object(c)).replace("<w:rFonts ", if simb { "<w:rFonts w:hint=\"default\" " } else { "<w:rFonts " });
                let pic = d["img"].as_str().and_then(data_uri).filter(|x| x.0 != "svg").map(|(e, b)| { let nm = match g.midias.iter().find(|m| m.1 == b) { Some(m) => m.0.clone(), None => { let nm = format!("word/media/image{}.{e}", g.midias.len() + 1); g.midias.push((nm.clone(), b)); nm } }; let r = nr.add("image", nm.trim_start_matches("word/"), false); let k = pics.len(); pics.push(format!("<w:numPicBullet w:numPicBulletId=\"{k}\"><w:pict><v:shape id=\"_x0000_i{}\" type=\"#_x0000_t75\" style=\"width:9pt;height:9pt\" o:bullet=\"t\"><v:imagedata r:id=\"{r}\" o:title=\"\"/></v:shape></w:pict></w:numPicBullet>", 1026 + k)); format!("<w:lvlPicBulletId w:val=\"{k}\"/>") }).unwrap_or_default();
                ab += &format!("<w:lvl w:ilvl=\"{nv}\"><w:start w:val=\"{ini}\"/><w:numFmt w:val=\"{f}\"/>{}{}<w:lvlText w:val=\"{}\"/>{pic}<w:lvlJc w:val=\"{}\"/><w:pPr><w:ind w:left=\"{}\"{}/></w:pPr>{}</w:lvl>",
                    est.as_object().into_iter().flatten().find(|(_, e)| e["lista"]["id"] == l["id"] && n(&e["lista"], "nv").unwrap_or(0.) as usize == nv && e["lista"].is_object()).map(|(k, _)| format!("<w:pStyle w:val=\"{}\"/>", esc(k))).unwrap_or_default(),
                    match t(d, "suf") { "espaco" => "<w:suff w:val=\"space\"/>", "nada" => "<w:suff w:val=\"nothing\"/>", _ => "" }, esc(&tx), match t(d, "al") { "centro" => "center", "dir" => "right", _ => "left" }, tw(re), if de <= 0. { format!(" w:hanging=\"{}\"", tw(-de)) } else { format!(" w:firstLine=\"{}\"", tw(de)) }, if rp.is_empty() { rp } else { format!("<w:rPr>{rp}</w:rPr>") });
            }
            ab += "</w:abstractNum>"; nu += &format!("<w:num w:numId=\"{}\"><w:abstractNumId w:val=\"{i}\"/></w:num>", i + 1);
        }
        partes.push(("word/numbering.xml".into(), format!("{CAB}<w:numbering {NS}>{}{ab}{nu}</w:numbering>", pics.concat()).into_bytes())); if !nr.v.is_empty() { partes.push(("word/_rels/numbering.xml.rels".into(), nr.xml().into_bytes())); } g.rels.add("numbering", "numbering.xml", false);
        ct += "<Override PartName=\"/word/numbering.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml\"/>";
    }
    if !lista(&a["fontes"]).is_empty() {
        partes.push(("customXml/item1.xml".into(), fontes_xml(lista(&a["fontes"]), super::citas::estilo(doc)).into_bytes())); g.rels.add("customXml", "../customXml/item1.xml", false);
        partes.push(("customXml/itemProps1.xml".into(), format!("{CAB}<ds:datastoreItem ds:itemID=\"{{5B3D7F0A-6C1E-4E57-9A57-2D1F0C7E4B11}}\" xmlns:ds=\"http://schemas.openxmlformats.org/officeDocument/2006/customXml\"><ds:schemaRefs><ds:schemaRef ds:uri=\"http://schemas.openxmlformats.org/officeDocument/2006/bibliography\"/></ds:schemaRefs></ds:datastoreItem>").into_bytes()));
        let mut r = Rels::default(); r.add("customXmlProps", "itemProps1.xml", false); partes.push(("customXml/_rels/item1.xml.rels".into(), r.xml().into_bytes()));
        ct += "<Override PartName=\"/customXml/itemProps1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.customXmlProperties+xml\"/>";
    }
    let fundo = folha::fundo_xml(a, &tema, &mut |u| g.midia(u).map(|q| q.0));
    let mut pc = std::mem::replace(&mut g.des, desenho::Pacote::novo(&base)); { let c = &a["conf"]; if c["tema"].is_object() || c["fundo"].is_object() { pc.fiel.push((0, format!("{:x}|{}", desenho::soma(fundo.as_deref().unwrap_or("")), json!({"fundo":c["fundo"],"cor":a["corPagina"],"id":c["tema"]["id"],"efeito":c["tema"]["efeito"],"conjunto":c["conjunto"]})))) } } let (ps, cts, fiel) = pc.partes(); partes.extend(ps); ct += &cts; if let Some(x) = fiel { partes.push(("customXml/item2.xml".into(), x.into_bytes())); g.rels.add("customXml", "../customXml/item2.xml", false); }
    if a["conf"]["tema"].is_object() { partes.push(("word/theme/theme1.xml".into(), tm::xml_tema(&tema).into_bytes())); ct += "<Override PartName=\"/word/theme/theme1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.theme+xml\"/>"; g.rels.add("theme", "theme/theme1.xml", false); }
    for (nm, cx, pr) in controles::partes_xml(doc) { g.rels.add("customXml", &format!("../{nm}"), false); if let Some((pn, px)) = pr { let mut r = Rels::default(); r.add("customXmlProps", pn.trim_start_matches("customXml/"), false); partes.push((nm.replace("customXml/", "customXml/_rels/") + ".rels", r.xml().into_bytes())); ct += &format!("<Override PartName=\"/{pn}\" ContentType=\"application/vnd.openxmlformats-officedocument.customXmlProperties+xml\"/>"); partes.push((pn, (CAB.to_owned() + &px).into_bytes())); } partes.push((nm, if cx.trim_start().starts_with("<?xml") { cx } else { CAB.to_owned() + &cx }.into_bytes())); }
    if let Some(x) = controles::glossario(doc, NS) { partes.push(("word/glossary/document.xml".into(), (CAB.to_owned() + &x).into_bytes())); ct += "<Override PartName=\"/word/glossary/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.glossary+xml\"/>"; g.rels.add("glossaryDocument", "glossary/document.xml", false); }
    partes.push(("word/document.xml".into(), format!("{CAB}<w:document {NS}>{}<w:body>{corpo}<w:sectPr>{sect}</w:sectPr></w:body></w:document>", fundo.clone().unwrap_or_default()).into_bytes()));
    if let Some((x, r, fs)) = if b(&a["conf"], "embute") { super::fontes::partes(doc) } else { None } { g.rels.add("fontTable", "fontTable.xml", false); ct += "<Override PartName=\"/word/fontTable.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.fontTable+xml\"/><Default Extension=\"odttf\" ContentType=\"application/vnd.openxmlformats-officedocument.obfuscatedFont\"/>"; partes.push(("word/fontTable.xml".into(), x.into_bytes())); let mut q = Rels::default(); for a in r { q.add("font", &a, false); } partes.push(("word/_rels/fontTable.xml.rels".into(), q.xml().into_bytes())); partes.extend(fs) }
    partes.push(("word/styles.xml".into(), estilos_xml(est, &g.listas).into_bytes()));
    let cf = &a["conf"]; let mirror = format!("{}{}{}", if b(cf, "embute") { "<w:embedTrueTypeFonts/>" } else { "" }, if b(cf, "espelho") { "<w:mirrorMargins/>" } else { "" }, if b(cf, "medTopo") { "<w:gutterAtTop/>" } else { "" });
    let cauda = format!("{}{}{}{}{}{}{}", if b(cf, "hif") { "<w:autoHyphenation/>" } else { "" }, n(cf, "hifMax").filter(|v| *v > 0.).map(|v| format!("<w:consecutiveHyphenLimit w:val=\"{}\"/>", v as i64)).unwrap_or_default(), n(cf, "hifZona").map(|v| format!("<w:hyphenationZone w:val=\"{}\"/>", tw(v))).unwrap_or_default(), if b(cf, "hifMai") { "<w:doNotHyphenateCaps/>" } else { "" }, if b(a, "pares") { "<w:evenAndOddHeaders/>" } else { "" }, if cf["folha"] == "livro" { "<w:bookFoldPrinting/>" } else { "" }, if cf["folha"] == "duas" { "<w:printTwoOnOne/>" } else { "" });
    let tarefas = tarefas_xml(lista(&a["comentarios"]));
    let compat = n(cf, "compat").filter(|v| (11. ..=15.).contains(v)).unwrap_or(15.) as u8; let gravacao = { let q = &cf["gravacao"]; if q["hash"].is_string() || q["recomendado"] == true { let mut p = protecao_xml(&json!({"modo":"readOnly","hash":q["hash"],"sal":q["sal"],"voltas":q["voltas"],"alg":q["alg"]})); p = p.replace("<w:documentProtection w:edit=\"readOnly\" w:enforcement=\"1\"", &format!("<w:writeProtection{}", if q["recomendado"] == true { " w:recommended=\"1\"" } else { "" })); p } else { String::new() } };
    let anexo = match cf["modelo"].as_str().filter(|m| !m.is_empty()) { Some(m) => { let mut r = Rels::default(); r.add("attachedTemplate", &if m.contains(':') && !m.contains("://") { format!("file:///{}", m.replace('\\', "/").replace(' ', "%20")) } else { m.to_owned() }, true); partes.push(("word/_rels/settings.xml.rels".into(), r.xml().into_bytes())); format!("<w:attachedTemplate r:id=\"rId1\"/>{}", if cf["estilosAuto"] == true { "<w:linkStyles/>" } else { "" }) } None => String::new() };
    partes.push(("word/settings.xml".into(), format!("{CAB}<w:settings {NS}>{gravacao}{}{mirror}{anexo}{}<w:defaultTabStop w:val=\"708\"/>{}{}<w:compat><w:compatSetting w:name=\"compatibilityMode\" w:uri=\"http://schemas.microsoft.com/office/word\" w:val=\"{compat}\"/></w:compat>{}</w:settings>", if fundo.is_some() { "<w:displayBackgroundShape/>" } else { "" }, &(if b(a, "controlar") { "<w:trackRevisions/>" } else { "" }.to_owned() + &protecao_xml(&a["conf"]["protecao"])), cauda, props_notas(&a["conf"]["notas"]), tarefas).into_bytes()));
    partes.push(("word/_rels/document.xml.rels".into(), g.rels.xml().into_bytes()));
    let pr = &a["props"];
    let dp = props::partes(pr); let extras = dp.len() > 2; for (nome, x) in dp { partes.push((nome.into(), x.into_bytes())) }
    let mut raiz = Rels::default(); raiz.add("officeDocument", "word/document.xml", false); raiz.add("http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties", "docProps/core.xml", false); raiz.add("extended-properties", "docProps/app.xml", false); if extras { raiz.add("custom-properties", "docProps/custom.xml", false); }
    partes.push(("_rels/.rels".into(), raiz.xml().into_bytes()));
    ct += &g.midias.iter().filter(|m| m.0.starts_with("word/ink/")).map(|m| format!("<Override PartName=\"/{}\" ContentType=\"application/inkml+xml\"/>", m.0)).collect::<String>();
    for (e, m) in [("bin", "application/vnd.openxmlformats-officedocument.oleObject"), ("xlsx", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"), ("xlsm", "application/vnd.ms-excel.sheet.macroEnabled.12"), ("docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document"), ("pptx", "application/vnd.openxmlformats-officedocument.presentationml.presentation")] { if g.midias.iter().any(|q| q.0.starts_with("word/embeddings/") && q.0.ends_with(&format!(".{e}"))) && !ct.contains(&format!("Extension=\"{e}\"")) { ct += &format!("<Default Extension=\"{e}\" ContentType=\"{m}\"/>") } }
    partes.extend(g.midias);
    let def: String = ["png", "jpeg", "gif", "bmp", "webp", "svg"].iter().map(|e| format!("<Default Extension=\"{e}\" ContentType=\"image/{}\"/>", if *e == "svg" { "svg+xml" } else { e })).collect();
    partes.insert(0, ("[Content_Types].xml".into(), format!("{CAB}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/>{def}<Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/><Override PartName=\"/word/settings.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml\"/><Override PartName=\"/docProps/core.xml\" ContentType=\"application/vnd.openxmlformats-package.core-properties+xml\"/><Override PartName=\"/docProps/app.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.extended-properties+xml\"/>{}{ct}</Types>", if extras { "<Override PartName=\"/docProps/custom.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.custom-properties+xml\"/>" } else { "" }).into_bytes()));
    fechar_zip(&partes)
}
fn medidas_sec(p: &Value) -> ((f64, f64), [f64; 4]) { let q = |k: &str, d: f64| n(p, k).unwrap_or(d); ((q("l", 595.3), q("a", 841.9)), [q("ms", 70.85), q("mi", 70.85), q("me", 85.05), q("md", 85.05)]) }
/// Id do estilo de lista a partir do nome.
fn id_lista(nm: &str) -> String { format!("Lista{}", nm.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>()) }
/// Realces que o Word guarda pelo nome; qualquer outra cor vira sombreamento.
const REALCES: &[(&str, &str)] = &[("yellow", "FFFF00"), ("green", "00FF00"), ("cyan", "00FFFF"), ("magenta", "FF00FF"), ("blue", "0000FF"), ("red", "FF0000"), ("darkBlue", "000080"), ("darkCyan", "008080"), ("darkGreen", "008000"), ("darkMagenta", "800080"), ("darkRed", "800000"), ("darkYellow", "808000"), ("darkGray", "808080"), ("lightGray", "C0C0C0"), ("black", "000000")];
pub const SUBS: &[&str] = &["single", "words", "double", "thick", "dotted", "dottedHeavy", "dash", "dashedHeavy", "dashLong", "dashLongHeavy", "dotDash", "dashDotHeavy", "dotDotDash", "dashDotDotHeavy", "wave", "wavyHeavy", "wavyDouble", "none"];
pub const BORDAS: &[&str] = &["single", "thick", "double", "dotted", "dashed", "dotDash", "dotDotDash", "triple", "thinThickSmallGap", "thickThinSmallGap", "wave", "doubleWave", "dashSmallGap", "threeDEmboss", "threeDEngrave", "outset", "inset"];
fn borda_xml(tag: &str, d: &Value) -> String { let e = t(d, "e"); if e == "nenhuma" { return format!("<w:{tag} w:val=\"nil\"/>") } format!("<w:{tag} w:val=\"{}\" w:sz=\"{}\" w:space=\"{}\" w:color=\"{}\"/>", if BORDAS.contains(&e) { e } else { "single" }, (n(d, "l").unwrap_or(0.5) * 8.).round().clamp(2., 96.) as i64, n(d, "esp").unwrap_or(if tag == "bdr" { 0. } else { 4. }) as i64, d["c"].as_str().and_then(cor6).unwrap_or("auto".into())) }
/// Margens [cima, direita, baixo, esquerda] em pontos; `null` deixa a de fora valer.
fn mar_xml(tag: &str, m: &Value) -> String { if !m.is_array() { return String::new() } let v: String = [("top", 0), ("left", 3), ("bottom", 2), ("right", 1)].iter().filter_map(|(k, i)| m[*i].as_f64().map(|v| format!("<w:{k} w:w=\"{}\" w:type=\"dxa\"/>", tw(v)))).collect(); if v.is_empty() { v } else { format!("<w:{tag}>{v}</w:{tag}>") } }
fn ler_mar(x: Option<No>) -> Value { let Some(x) = x else { return Value::Null }; let g = |k: &[&str]| k.iter().find_map(|k| filho(x, k)).and_then(|c| atn(c, "w")).map(|v| json!(v / 20.)).unwrap_or(Value::Null); json!([g(&["top"]), g(&["right", "end"]), g(&["bottom"]), g(&["left", "start"])]) }
fn ler_bds(x: Option<No>) -> Value { let mut o = json!({}); if let Some(x) = x { for (k, w) in tabela::LADOS.iter().chain(&[("d1", "tl2br"), ("d2", "tr2bl")]) { if let Some(b) = filho(x, w).or_else(|| filho(x, match *w { "left" => "start", "right" => "end", w => w })) { o[*k] = ler_borda(b) } } } if o.as_object().is_some_and(|o| o.is_empty()) { Value::Null } else { o } }
fn ler_shd(x: Option<No>) -> Value { x.and_then(|s| at(s, "fill")).filter(|c| c.len() == 6).map(|c| json!(format!("#{c}"))).unwrap_or(Value::Null) }
/// Estilo de tabela lido de `styles.xml`.
fn ler_estilo_tab(s: No) -> Value {
    let p = filho(s, "tblPr"); let g = |k: &str| p.and_then(|p| filho(p, k)); let mut o = json!({"tipo":"tab","nome":filho(s, "name").and_then(|x| at(x, "val")).unwrap_or(""),"t":{},"c":filho(s, "rPr").map(ler_rpr).unwrap_or_default(),"cond":{}}); if let Some(b) = filho(s, "basedOn").and_then(|b| at(b, "val")) { o["base"] = json!(b) }
    let bd = ler_bds(g("tblBorders")); if !bd.is_null() { o["t"]["bd"] = bd } let m = ler_mar(g("tblCellMar")); if !m.is_null() { o["t"]["mar"] = m } let f = ler_shd(filho(s, "tcPr").and_then(|t| filho(t, "shd"))); if !f.is_null() { o["t"]["fundo"] = f }
    for z in filhos(s, "tblStylePr") { let Some((k, ..)) = tabela::REGIOES.iter().find(|r| Some(r.1) == at(z, "type")) else { continue }; let tc = filho(z, "tcPr"); let mut d = json!({}); let bd = ler_bds(tc.and_then(|t| filho(t, "tcBorders"))); if !bd.is_null() { d["bd"] = bd } let f = ler_shd(tc.and_then(|t| filho(t, "shd"))); if !f.is_null() { d["fundo"] = f } let c = filho(z, "rPr").map(ler_rpr).unwrap_or_default(); if !c.is_empty() { d["c"] = json!(c) } o["cond"][*k] = d } o
}
fn ler_borda(b: No) -> Value { let e = at(b, "val").unwrap_or("single"); json!({"e":if matches!(e, "nil" | "none") { "nenhuma" } else if BORDAS.contains(&e) { e } else { "single" },"l":atn(b, "sz").unwrap_or(4.) / 8.,"c":at(b, "color").filter(|c| c.len() == 6).map(|c| format!("#{c}")).unwrap_or("#000000".into())}) }
/// Efeitos do Word 2010 em diante (w14).
fn efeito_xml(e: &Value) -> String {
    let mut x = String::new(); let cor = |v: &Value, d: &str| v.as_str().and_then(cor6).unwrap_or(d.into()); let emu = |v: f64| (v * 12700.).round() as i64;
    if e["bril"].is_object() { let b = &e["bril"]; x += &format!("<w14:glow w14:rad=\"{}\"><w14:srgbClr w14:val=\"{}\"><w14:alpha w14:val=\"60000\"/></w14:srgbClr></w14:glow>", emu(n(b, "r").unwrap_or(5.)), cor(&b["c"], "FFC000")); }
    if e["somb"].is_object() { let s = &e["somb"]; let (dx, dy) = (n(s, "x").unwrap_or(2.), n(s, "y").unwrap_or(2.)); let ang = dy.atan2(dx).to_degrees().rem_euclid(360.); x += &format!("<w14:shadow w14:blurRad=\"{}\" w14:dist=\"{}\" w14:dir=\"{}\" w14:sx=\"100000\" w14:sy=\"100000\" w14:kx=\"0\" w14:ky=\"0\" w14:algn=\"tl\"><w14:srgbClr w14:val=\"{}\"><w14:alpha w14:val=\"40000\"/></w14:srgbClr></w14:shadow>", emu(n(s, "b").unwrap_or(3.)), emu(dx.hypot(dy)), (ang * 60000.).round() as i64, cor(&s["c"], "000000")); }
    if e["refl"].is_object() { x += &format!("<w14:reflection w14:blurRad=\"6350\" w14:stA=\"{}\" w14:stPos=\"0\" w14:endA=\"300\" w14:endPos=\"{}\" w14:dist=\"0\" w14:dir=\"5400000\" w14:fadeDir=\"5400000\" w14:sx=\"100000\" w14:sy=\"-100000\" w14:kx=\"0\" w14:ky=\"0\" w14:algn=\"bl\"/>", (n(&e["refl"], "op").unwrap_or(0.5) * 100000.) as i64, (n(&e["refl"], "tam").unwrap_or(0.5) * 100000.) as i64); }
    if e["cont"].is_object() { let c = &e["cont"]; x += &format!("<w14:textOutline w14:w=\"{}\" w14:cap=\"flat\" w14:cmpd=\"sng\" w14:algn=\"ctr\"><w14:solidFill><w14:srgbClr w14:val=\"{}\"/></w14:solidFill><w14:prstDash w14:val=\"solid\"/><w14:round/></w14:textOutline>", emu(n(c, "l").unwrap_or(0.75)), cor(&c["c"], "000000")); }
    if e["grad"].is_object() { let g = &e["grad"]; x += &format!("<w14:textFill><w14:gradFill><w14:gsLst>{}</w14:gsLst><w14:lin w14:ang=\"{}\" w14:scaled=\"0\"/></w14:gradFill></w14:textFill>", lista(&g["cs"]).iter().map(|c| format!("<w14:gs w14:pos=\"{}\"><w14:srgbClr w14:val=\"{}\"/></w14:gs>", (c[0].as_f64().unwrap_or(0.) * 1000.) as i64, cor(&c[1], "000000"))).collect::<String>(), (n(g, "ang").unwrap_or(90.) * 60000.) as i64); }
    x
}
fn ot_xml(o: &Value) -> String {
    let mut x = String::new(); match t(o, "lig") { "" => {} l => x += &format!("<w14:ligatures w14:val=\"{}\"/>", match l { "contextuais" => "standardContextual", "historicas" => "historicalDiscretional", "todas" => "all", "nenhuma" => "none", _ => "standard" }) }
    if !t(o, "num").is_empty() { x += &format!("<w14:numForm w14:val=\"{}\"/>", if t(o, "num") == "antigo" { "oldStyle" } else { "lining" }); } if !t(o, "esp").is_empty() { x += &format!("<w14:numSpacing w14:val=\"{}\"/>", if t(o, "esp") == "tabular" { "tabular" } else { "proportional" }); }
    if let Some(c) = n(o, "conj").filter(|c| *c >= 1.) { x += &format!("<w14:stylisticSets><w14:styleSet w14:id=\"{}\"/></w14:stylisticSets>", c as i64); } if b(o, "alt") { x += "<w14:cntxtAlts/>"; } x
}
fn ler_w14(e: No, m: &mut Map<String, Value>) {
    let cor = |x: No| desc(x, "srgbClr").and_then(|c| at(c, "val")).map(|c| format!("#{c}")); let emu = |x: No, k: &str| atn(x, k).unwrap_or(0.) / 12700.; let r = |v: f64| (v * 100.).round() / 100.;
    let mut poe = |g: &str, k: &str, v: Value| { let o = m.entry(g.to_owned()).or_insert_with(|| json!({})); o[k] = v; };
    match e.tag_name().name() {
        "glow" => poe("efe", "bril", json!({"r":r(emu(e, "rad")),"c":cor(e).unwrap_or("#FFC000".into())})), "shadow" => { let (d, a) = (emu(e, "dist"), (atn(e, "dir").unwrap_or(0.) / 60000.).to_radians()); poe("efe", "somb", json!({"x":r(d * a.cos()),"y":r(d * a.sin()),"b":r(emu(e, "blurRad")),"c":cor(e).unwrap_or("#000000".into())})) }
        "reflection" => poe("efe", "refl", json!({"op":r(atn(e, "stA").unwrap_or(50000.) / 100000.),"tam":r(atn(e, "endPos").unwrap_or(50000.) / 100000.)})), "textOutline" => if desc(e, "noFill").is_none() { poe("efe", "cont", json!({"l":r(emu(e, "w")),"c":cor(e).unwrap_or("#000000".into())})) },
        "textFill" => if let Some(g) = desc(e, "gradFill") { let cs: Vec<Value> = g.descendants().filter(|x| x.tag_name().name() == "gs").map(|x| json!([atn(x, "pos").unwrap_or(0.) / 1000., cor(x).unwrap_or("#000000".into())])).collect(); if cs.len() > 1 { poe("efe", "grad", json!({"ang":desc(g, "lin").and_then(|l| atn(l, "ang")).unwrap_or(5400000.) / 60000.,"cs":cs})) } },
        "ligatures" => poe("ot", "lig", json!(match at(e, "val") { Some("standardContextual") => "contextuais", Some("historicalDiscretional" | "historical" | "discretional") => "historicas", Some("all") => "todas", Some("none") => "nenhuma", _ => "padrao" })), "numForm" => poe("ot", "num", json!(if at(e, "val") == Some("oldStyle") { "antigo" } else { "alinhado" })), "numSpacing" => poe("ot", "esp", json!(if at(e, "val") == Some("tabular") { "tabular" } else { "proporcional" })),
        "styleSet" => poe("ot", "conj", json!(atn(e, "id").unwrap_or(1.))), "stylisticSets" => if let Some(s) = filho(e, "styleSet") { poe("ot", "conj", json!(atn(s, "id").unwrap_or(1.))) }, "cntxtAlts" => poe("ot", "alt", json!(ligado(Some(e)))), _ => {}
    }
}
fn rpr(c: &Value) -> String {
    let mut x = c["estc"].as_str().filter(|e| !e.is_empty()).map(|e| format!("<w:rStyle w:val=\"{}\"/>", esc(e))).unwrap_or_default(); let ef = &c["efe"]; let liga = |v: &Value, tag: &str| match v { Value::Bool(true) => format!("<w:{tag}/>"), Value::Bool(false) => format!("<w:{tag} w:val=\"0\"/>"), _ => String::new() };
    if let Some(f) = c["fonte"].as_str() { let f = esc(f); x += &format!("<w:rFonts w:ascii=\"{f}\" w:hAnsi=\"{f}\" w:cs=\"{f}\" w:eastAsia=\"{f}\"/>"); }
    x += &liga(&c["neg"], "b"); x += &liga(&c["ita"], "i"); x += &liga(&c["maiusc"], "caps"); x += &liga(&c["versal"], "smallCaps"); x += &liga(&c["tac"], "strike"); x += &liga(&c["dtac"], "dstrike");
    for (k, tag) in [("contc", "outline"), ("sombc", "shadow"), ("rel", "emboss"), ("baixo", "imprint")] { x += &liga(&ef[k], tag); } if c["idioma"] == "" { x += "<w:noProof/>"; } x += &liga(&c["oculto"], "vanish");
    if let Some(k) = c["cor"].as_str().and_then(cor6) { x += &format!("<w:color w:val=\"{k}\"/>"); }
    if let Some(e) = n(c, "esp") { x += &format!("<w:spacing w:val=\"{}\"/>", tw(e)); }
    if let Some(v) = n(c, "escala") { x += &format!("<w:w w:val=\"{}\"/>", v.clamp(1., 600.) as i64); } if let Some(v) = n(c, "kern") { x += &format!("<w:kern w:val=\"{}\"/>", (v * 2.) as i64); } if let Some(v) = n(c, "posi") { x += &format!("<w:position w:val=\"{}\"/>", (v * 2.).round() as i64); }
    if let Some(s) = n(c, "tam") { let s = (s * 2.).round() as i64; x += &format!("<w:sz w:val=\"{s}\"/><w:szCs w:val=\"{s}\"/>"); }
    let rk = c["realce"].as_str().and_then(cor6); let rn = rk.as_ref().and_then(|k| REALCES.iter().find(|r| r.1 == k)); if let Some(r) = rn { x += &format!("<w:highlight w:val=\"{}\"/>", r.0); }
    if let Some(u) = c["sub"].as_str() { x += &format!("<w:u w:val=\"{}\"{}/>", if SUBS.contains(&u) { u } else { "single" }, c["subcor"].as_str().and_then(cor6).map(|k| format!(" w:color=\"{k}\"")).unwrap_or_default()); }
    if c["bordac"].is_object() { x += &borda_xml("bdr", &c["bordac"]); }
    if let (Some(k), None) = (&rk, rn) { x += &format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{k}\"/>"); }
    match c["pos"].as_str() { Some("sobr") => x += "<w:vertAlign w:val=\"superscript\"/>", Some("subs") => x += "<w:vertAlign w:val=\"subscript\"/>", _ => {} }
    if let Some(l) = c["idioma"].as_str().filter(|l| !l.is_empty()) { x += &format!("<w:lang w:val=\"{}\"/>", esc(l)); }
    if ef.is_object() { x += &efeito_xml(ef); } if c["ot"].is_object() { x += &ot_xml(&c["ot"]); }
    x
}
/// Conteúdo do sectPr depois das referências a cabeçalho e rodapé.
/// Posição, formato, início e reinício das notas.
fn props_notas(c: &Value) -> String {
    let mut x = String::new(); for (k, w, fim) in [("rodape", "footnotePr", false), ("fim", "endnotePr", true)] { let c = &c[k]; if !c.is_object() { continue }
        x += &format!("<w:{w}>{}{}{}{}</w:{w}>", match (fim, t(c, "pos")) { (false, "texto") => "<w:pos w:val=\"beneathText\"/>", (true, "secao") => "<w:pos w:val=\"sectEnd\"/>", _ => "" }, c["fmt"].as_str().map(|f| format!("<w:numFmt w:val=\"{}\"/>", esc(f))).unwrap_or_default(), n(c, "ini").map(|i| format!("<w:numStart w:val=\"{}\"/>", i as i64)).unwrap_or_default(), match t(c, "rec") { "sec" => "<w:numRestart w:val=\"eachSect\"/>", "pag" if !fim => "<w:numRestart w:val=\"eachPage\"/>", _ => "" }); } x
}
fn ler_props_notas(r: No, o: &mut Value) { for (k, w) in [("rodape", "footnotePr"), ("fim", "endnotePr")] { let Some(e) = filho(r, w) else { continue }; let v = |q: &str| filho(e, q).and_then(|x| at(x, "val")); let mut c = Map::new(); if let Some(f) = v("numFmt") { c.insert("fmt".into(), json!(f)); } if let Some(i) = v("numStart").and_then(|x| x.parse::<i64>().ok()) { c.insert("ini".into(), json!(i)); } match v("numRestart") { Some("eachSect") => { c.insert("rec".into(), json!("sec")); } Some("eachPage") => { c.insert("rec".into(), json!("pag")); } _ => {} } match v("pos") { Some("beneathText") => { c.insert("pos".into(), json!("texto")); } Some("sectEnd") => { c.insert("pos".into(), json!("secao")); } _ => {} } if !c.is_empty() { o[k] = Value::Object(c) } } }
fn propriedades_sec(a: &Value, sc: &super::pagina::Secao) -> String {
    let p = &sc.g; let mut x = props_notas(&a["conf"]["notas"]); let q = |k: &str, d: f64| tw(n(p, k).unwrap_or(d)); let (l, al) = (q("l", 595.3), q("a", 841.9));
    if let Some(k) = match t(p, "tipo") { "continua" => Some("continuous"), "par" => Some("evenPage"), "impar" => Some("oddPage"), "coluna" => Some("nextColumn"), _ => None } { x += &format!("<w:type w:val=\"{k}\"/>"); }
    x += &format!("<w:pgSz w:w=\"{l}\" w:h=\"{al}\"{}/><w:pgMar w:top=\"{}\" w:right=\"{}\" w:bottom=\"{}\" w:left=\"{}\" w:header=\"{}\" w:footer=\"{}\" w:gutter=\"{}\"/>", if l > al { " w:orient=\"landscape\"" } else { "" }, q("ms", 70.85), q("md", 85.05), q("mi", 70.85), q("me", 85.05), q("dc", 35.4), q("dr", 35.4), q("med", 0.));
    if let Some(b) = p["bandeja"].as_array() { let v = |i: usize| b.get(i).and_then(Value::as_f64).map(|v| v as i64); if let Some(f) = v(0) { x += &format!("<w:paperSrc w:first=\"{f}\" w:other=\"{}\"/>", v(1).unwrap_or(f)); } }
    x += &folha::borda_xml(a);
    let nl = &p["numL"]; if nl.is_object() { x += &format!("<w:lnNumType w:countBy=\"{}\"{}{}{}/>", n(nl, "cada").unwrap_or(1.) as i64, n(nl, "ini").filter(|v| *v > 1.).map(|v| format!(" w:start=\"{}\"", v as i64 - 1)).unwrap_or_default(), n(nl, "dist").map(|v| format!(" w:distance=\"{}\"", tw(v))).unwrap_or_default(), match t(nl, "re") { "pagina" => " w:restart=\"newPage\"", "secao" => " w:restart=\"newSection\"", _ => " w:restart=\"continuous\"" }); }
    if p["ini"].is_number() || p["fmt"].is_string() || p["cap"].is_object() { x += &format!("<w:pgNumType{}{}{}/>", p["fmt"].as_str().map(|f| format!(" w:fmt=\"{}\"", esc(f))).unwrap_or_default(), n(p, "ini").map(|i| format!(" w:start=\"{}\"", i as i64)).unwrap_or_default(), n(&p["cap"], "nv").map(|v| format!(" w:chapStyle=\"{}\" w:chapSep=\"{}\"", (v as i64).clamp(1, 9), SEPS.iter().find(|s| s.1 == t(&p["cap"], "sep")).map(|s| s.0).unwrap_or("hyphen"))).unwrap_or_default()); }
    let c = &p["cols"]; let k = n(c, "n").unwrap_or(1.) as i64; if k > 1 { let sep = if b(c, "linha") { " w:sep=\"1\"" } else { "" }; let lg = lista(&c["larg"]); if lg.len() > 1 { x += &format!("<w:cols w:num=\"{}\"{sep} w:equalWidth=\"0\">", lg.len()); for (i, q) in lg.iter().enumerate() { x += &format!("<w:col w:w=\"{}\"{}/>", tw(q[0].as_f64().unwrap_or(72.)), if i + 1 < lg.len() { format!(" w:space=\"{}\"", tw(q[1].as_f64().unwrap_or(35.4))) } else { String::new() }); } x += "</w:cols>"; } else { x += &format!("<w:cols w:num=\"{k}\"{sep} w:space=\"{}\"/>", tw(n(c, "esp").unwrap_or(35.4))); } }
    if let Some(v) = match t(p, "valign") { "centro" => Some("center"), "baixo" => Some("bottom"), "just" => Some("both"), _ => None } { x += &format!("<w:vAlign w:val=\"{v}\"/>"); }
    if sc.primeira { x += "<w:titlePg/>"; }
    if let Some(v) = n(&p["grade"], "passo").filter(|v| *v > 4.) { x += &format!("<w:docGrid w:type=\"{}\" w:linePitch=\"{}\"/>", "lines", tw(v)); }
    x
}
/// Só as marcas diretas viram rPr (o que vem do estilo fica no estilo).
pub fn marcas_c(m: &Value) -> Value { let mut v = car(&Value::Null, "", m); if let Some(o) = v.as_object_mut() { if o.contains_key("href") { o.remove("cor"); o.remove("sub"); } }
    for k in lista(m) { match t(k, "type") { "cor" => v["cor"] = k["attrs"]["c"].clone(), "sub" => v["sub"] = json!(k["attrs"]["t"].as_str().unwrap_or("single")), _ => {} } } v }
fn ppr(p: &Value) -> String {
    let mut x = String::new(); let liga = |v: &Value, tag: &str| match v { Value::Bool(true) => format!("<w:{tag}/>"), Value::Bool(false) => format!("<w:{tag} w:val=\"0\"/>"), _ => String::new() };
    x += &liga(&p["manter"], "keepNext"); x += &liga(&p["juntas"], "keepLines"); x += &liga(&p["quebraAntes"], "pageBreakBefore"); x += &liga(&p["viuvas"], "widowControl"); x += &p["num"].as_str().unwrap_or("").to_string(); x += &liga(&p["semNum"], "suppressLineNumbers");
    if let Some(o) = p["bordas"].as_object().filter(|o| !o.is_empty()) { x += "<w:pBdr>"; for (l, tag) in [("cima", "top"), ("esq", "left"), ("baixo", "bottom"), ("dir", "right"), ("entre", "between"), ("barra", "bar")] { if o.get(l).is_some_and(Value::is_object) { x += &borda_xml(tag, &o[l]); } } x += "</w:pBdr>"; } else if let Some(k) = p["borda"].as_str() { if k != "nenhuma" { x += "<w:pBdr>"; for (l, tag) in [("cima", "top"), ("esq", "left"), ("baixo", "bottom"), ("dir", "right")] { if k == "caixa" || k.contains(l) { x += &format!("<w:{tag} w:val=\"single\" w:sz=\"6\" w:space=\"4\" w:color=\"auto\"/>"); } } x += "</w:pBdr>"; } }
    let (fk, pd) = (p["fundo"].as_str().and_then(cor6), &p["padrao"]); if fk.is_some() || pd.is_object() { x += &format!("<w:shd w:val=\"{}\" w:color=\"{}\" w:fill=\"{}\"/>", pd["t"].as_str().map(esc).unwrap_or("clear".into()), pd["c"].as_str().and_then(cor6).unwrap_or("auto".into()), fk.unwrap_or("auto".into())); }
    let tb = lista(&p["tabs"]); if !tb.is_empty() { x += "<w:tabs>"; for q in tb { x += &format!("<w:tab w:val=\"{}\"{} w:pos=\"{}\"/>", match t(q, "al") { "centro" => "center", "dir" => "right", "dec" => "decimal", "barra" => "bar", _ => "left" }, match t(q, "ld") { "pontos" => " w:leader=\"dot\"", "traco" => " w:leader=\"hyphen\"", "linha" => " w:leader=\"underscore\"", _ => "" }, tw(n(q, "p").unwrap_or(0.))); } x += "</w:tabs>"; }
    x += &liga(&p["semHif"], "suppressAutoHyphens");
    let (a, d, l) = (n(p, "antes"), n(p, "depois"), n(p, "linha")); let ex = n(p, "exata").filter(|v| *v > 1.); let mi = n(p, "minima").filter(|v| *v > 1.);
    if a.is_some() || d.is_some() || l.is_some() || ex.is_some() || mi.is_some() { x += "<w:spacing"; if let Some(a) = a { x += &format!(" w:before=\"{}\"", tw(a)); } if let Some(a) = d { x += &format!(" w:after=\"{}\"", tw(a)); } if let Some(a) = ex { x += &format!(" w:line=\"{}\" w:lineRule=\"exact\"", tw(a)); } else if let Some(a) = mi { x += &format!(" w:line=\"{}\" w:lineRule=\"atLeast\"", tw(a)); } else if let Some(a) = l { x += &format!(" w:line=\"{}\" w:lineRule=\"auto\"", (a * 240.).round() as i64); } x += "/>"; }
    let (e, d, f) = (n(p, "recE"), n(p, "recD"), n(p, "rec1"));
    if e.is_some() || d.is_some() || f.is_some() { x += "<w:ind"; if let Some(a) = e { x += &format!(" w:left=\"{}\"", tw(a)); } if let Some(a) = d { x += &format!(" w:right=\"{}\"", tw(a)); } if let Some(a) = f { x += &if a < 0. { format!(" w:hanging=\"{}\"", tw(-a)) } else { format!(" w:firstLine=\"{}\"", tw(a)) }; } x += "/>"; }
    x += &liga(&p["contexto"], "contextualSpacing");
    if let Some(k) = p["alin"].as_str() { x += &format!("<w:jc w:val=\"{}\"/>", match k { "centro" => "center", "dir" => "right", "just" => "both", "distr" => "distribute", _ => "left" }); }
    if let Some(v) = n(p, "topico") { x += &format!("<w:outlineLvl w:val=\"{}\"/>", if v < 1. { 9 } else { v as i64 - 1 }); } x += &liga(&p["recolhido"], "collapsed").replace("<w:", "<w15:");
    x
}
/// Estilos de caractere internos do Word: nome na tela e nome gravado.
const NOMES_CAR: [(&str, &str); 7] = [("Forte", "Strong"), ("Ênfase", "Emphasis"), ("Ênfase Sutil", "Subtle Emphasis"), ("Ênfase Intensa", "Intense Emphasis"), ("Referência Sutil", "Subtle Reference"), ("Referência Intensa", "Intense Reference"), ("Título do Livro", "Book Title")];
/// O que o estilo guarda para as listas: galeria, ordem, escondido e travado.
fn ler_modos(s: No, o: &mut Value) { if filho(s, "qFormat").is_none() { o["galeria"] = json!(false) } if let Some(v) = filho(s, "uiPriority").and_then(|x| atn(x, "val")) { o["ordem"] = json!(v) } for (k, t) in [("semiHidden", "escondido"), ("locked", "trava")] { if ligado(filho(s, k)) == Some(true) { o[t] = json!(true) } } }
/// Id aceito pelo Word: os títulos usam os ids internos para o Painel de Navegação reconhecer.
fn estilos_xml(est: &Value, listas: &[(String, Value)]) -> String {
    let mut x = format!("{CAB}<w:styles {NS}><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"Calibri\" w:hAnsi=\"Calibri\" w:cs=\"Calibri\" w:eastAsia=\"Calibri\"/><w:sz w:val=\"22\"/><w:szCs w:val=\"22\"/><w:lang w:val=\"pt-BR\" w:eastAsia=\"en-US\" w:bidi=\"ar-SA\"/></w:rPr></w:rPrDefault><w:pPrDefault/></w:docDefaults>");
    let mut tabs = String::new();
    for (id, e) in est.as_object().into_iter().flatten() {
        if e["tipo"] == "tab" { tabs += &Grava::estilo_tab(id, e, est); continue }
        let q = if e["galeria"] == false { "" } else { "<w:qFormat/>" }; let modos = format!("{}{}{}{q}{}", n(e, "ordem").map(|v| format!("<w:uiPriority w:val=\"{}\"/>", v as i64)).unwrap_or_default(), if e["escondido"] == true { "<w:semiHidden/>" } else { "" }, if e["escondido"] == true { "<w:unhideWhenUsed/>" } else { "" }, if e["trava"] == true { "<w:locked/>" } else { "" });
        if e["tipo"] == "car" { let nm = NOMES_CAR.iter().find(|z| z.0 == t(e, "nome")).map(|z| z.1); x += &format!("<w:style w:type=\"character\"{} w:styleId=\"{}\"><w:name w:val=\"{}\"/>{}{modos}<w:rPr>{}</w:rPr></w:style>", if nm.is_some() { "" } else { " w:customStyle=\"1\"" }, esc(id), esc(nm.unwrap_or(t(e, "nome"))), e["base"].as_str().filter(|k| est[*k].is_object()).map(|k| format!("<w:basedOn w:val=\"{}\"/>", esc(k))).unwrap_or_default(), rpr(&e["c"])); continue }
        let niv = e["niv"].as_u64().unwrap_or(0); let mut ep = e["p"].clone(); if ep.is_null() { ep = json!({}) }
        if let Some(i) = e["lista"].is_object().then(|| listas.iter().position(|z| z.0 == chave_lista(&e["lista"]))).flatten() { ep["num"] = json!(format!("<w:numPr><w:ilvl w:val=\"{}\"/><w:numId w:val=\"{}\"/></w:numPr>", n(&e["lista"], "nv").unwrap_or(0.) as u8, i + 1)); }
        let nome = match (id.as_str(), niv) { ("Normal", _) => "Normal".to_owned(), (_, 1..=9) if id.starts_with("Titulo") || id.starts_with("Heading") => format!("heading {niv}"), ("Titulo", _) => "Title".into(), ("Subtitulo", _) => "Subtitle".into(), ("Citacao", _) => "Quote".into(), ("CitacaoIntensa", _) => "Intense Quote".into(), ("Legenda", _) => "caption".into(), ("Cabecalho", _) => "header".into(), ("Rodape", _) => "footer".into(), ("SemEspacamento", _) => "No Spacing".into(), ("ParagrafoLista", _) => "List Paragraph".into(), _ => t(e, "nome").to_owned() };
        let vinc = serve_car(e); if vinc { x += &format!("<w:style w:type=\"character\" w:customStyle=\"1\" w:styleId=\"{0}Car\"><w:name w:val=\"{1} Car\"/><w:link w:val=\"{0}\"/><w:rPr>{2}</w:rPr></w:style>", esc(id), esc(t(e, "nome")), rpr(&Value::Object(cadeia_car(est, id)))); }
        x += &format!("<w:style w:type=\"paragraph\"{} w:styleId=\"{}\"><w:name w:val=\"{}\"/>", if id == "Normal" { " w:default=\"1\"" } else { "" }, esc(id), esc(&nome));
        if let Some(k) = e["base"].as_str().filter(|k| est[*k].is_object()) { x += &format!("<w:basedOn w:val=\"{}\"/>", esc(k)); }
        if let Some(k) = e["prox"].as_str().filter(|k| est[*k].is_object()) { x += &format!("<w:next w:val=\"{}\"/>", esc(k)); }
        let ol = if niv > 0 { format!("<w:outlineLvl w:val=\"{}\"/>", niv - 1) } else { String::new() };
        if vinc { x += &format!("<w:link w:val=\"{}Car\"/>", esc(id)); }
        x += &format!("{modos}<w:pPr>{}{ol}</w:pPr><w:rPr>{}</w:rPr></w:style>", ppr(&ep), rpr(&e["c"]));
    }
    for (i, (_, l)) in listas.iter().enumerate() { if let Some(nm) = l["nome"].as_str().filter(|x| !x.is_empty()) { x += &format!("<w:style w:type=\"numbering\" w:customStyle=\"1\" w:styleId=\"{}\"><w:name w:val=\"{}\"/><w:pPr><w:numPr><w:numId w:val=\"{}\"/></w:numPr></w:pPr></w:style>", esc(&id_lista(nm)), esc(nm), i + 1); } }
    for i in 1..=4 { x += &format!("<w:style w:type=\"paragraph\" w:styleId=\"Sumario{i}\"><w:name w:val=\"toc {i}\"/><w:basedOn w:val=\"Normal\"/><w:pPr><w:spacing w:after=\"100\"/><w:ind w:left=\"{}\"/></w:pPr></w:style>", 220 * (i - 1)); }
    x + "<w:style w:type=\"character\" w:styleId=\"Hyperlink\"><w:name w:val=\"Hyperlink\"/><w:rPr><w:color w:val=\"0563C1\"/><w:u w:val=\"single\"/></w:rPr></w:style><w:style w:type=\"table\" w:default=\"1\" w:styleId=\"TabelaNormal\"><w:name w:val=\"Normal Table\"/><w:tblPr><w:tblInd w:w=\"0\" w:type=\"dxa\"/><w:tblCellMar><w:top w:w=\"0\" w:type=\"dxa\"/><w:left w:w=\"108\" w:type=\"dxa\"/><w:bottom w:w=\"0\" w:type=\"dxa\"/><w:right w:w=\"108\" w:type=\"dxa\"/></w:tblCellMar></w:tblPr></w:style>" + &tabs + "</w:styles>"
}
/// Listas iguais dividem a mesma numeração: chave = id + formato + início + definição.
fn chave_lista(l: &Value) -> String { format!("{}|{}|{}|{}", l["id"], t(l, "fmt"), n(l, "ini").unwrap_or(1.), l["n"]) }
impl Grava<'_> {
    /// Número (numId - 1) da lista no arquivo, criando se for nova.
    fn num_de(&mut self, l: &Value) -> usize { let k = chave_lista(l); self.listas.iter().position(|x| x.0 == k).unwrap_or_else(|| { self.listas.push((k, l.clone())); self.listas.len() - 1 }) }
    fn blocos(&mut self, v: &[Value]) -> String { let q: Vec<(String, Value)> = v.iter().map(|x| (match t(x, "type") { "paragraph" => self.par(x), "table" => self.tabela(x), "sumario" => self.sumario(x), "subdoc" => { let r = self.rels.add("subDocument", &super::imagem::uri_de(t(x, "cam")), true); format!("<w:p><w:subDoc r:id=\"{r}\"/></w:p>") } _ => String::new() }, x["attrs"]["cc"].clone())).collect(); if q.iter().all(|x| !x.1.is_object()) { q.into_iter().map(|x| x.0).collect() } else { controles::envolve(q, &mut self.id) } }
    fn par(&mut self, p: &Value) -> String {
        let a = &p["attrs"]; let mut d = Map::new();
        for k in PROPS_P { if !a[*k].is_null() { d.insert((*k).into(), a[*k].clone()); } }
        if a["lista"].is_object() {
            let i = self.num_de(&a["lista"]);
            d.insert("num".into(), json!(format!("<w:numPr><w:ilvl w:val=\"{}\"/><w:numId w:val=\"{}\"/></w:numPr>", n(a, "nivel").unwrap_or(0.) as u8, i + 1)));
        } else if a["lista"] == false { d.insert("num".into(), json!("<w:numPr><w:numId w:val=\"0\"/></w:numPr>")); }
        let est = a["estilo"].as_str().unwrap_or("Normal"); let (cap, resto) = self.capitular(p, est);
        let mut x = cap; x += "<w:p><w:pPr>"; if est != "Normal" { x += &format!("<w:pStyle w:val=\"{}\"/>", esc(est)); }
        x += &ppr(&Value::Object(d)); let qb = &a["quebra"]; let mut mk = String::new(); if let Some(tg) = qb["t"].as_str().filter(|k| *k == "ins" || *k == "del") { self.id += 1; mk = format!("<w:{tg} w:id=\"{}\" w:author=\"{}\" w:date=\"{}\"/>", self.id, esc(t(qb, "autor")), data_iso(t(qb, "data"))) } if a["separa"] == true { mk += "<w:vanish/><w:specVanish/>" } if !mk.is_empty() { x += &format!("<w:rPr>{mk}</w:rPr>") } if let Some(q) = self.sects.get(&(&a["secao"] as *const Value as usize)) { x += q; } let ap = &a["altp"]; if ap.is_object() { self.id += 1; x += &format!("<w:pPrChange w:id=\"{}\" w:author=\"{}\" w:date=\"{}\"><w:pPr>{}</w:pPr></w:pPrChange>", self.id, esc(t(ap, "autor")), data_iso(t(ap, "data")), ppr(&ap["ant"])) } x += "</w:pPr>"; x += &self.inline(resto.as_deref().unwrap_or(lista(&p["content"]))); x + "</w:p>"
    }
    /// Parágrafo da letra capitular e o texto sem ela.
    fn capitular(&mut self, p: &Value, est: &str) -> (String, Option<Vec<Value>>) {
        let c = &p["attrs"]["capit"]; let v = lista(&p["content"]); let Some((letra, resto)) = c.is_object().then(|| tira_letra(v)).flatten() else { return (String::new(), None) }; let l = n(c, "l").unwrap_or(3.).clamp(1., 10.);
        let pr = par(self.est, &p["attrs"]); let ca = car(self.est, est, &letra["marks"]); let (tam, linha) = super::pagina::medida_capit(&ca, &corpo_capit(self.est, est, &resto), n(&pr, "linha").unwrap_or(1.), n(&pr, "exata"), l);
        let mut m: Vec<Value> = lista(&letra["marks"]).iter().filter(|m| t(m, "type") != "tam").cloned().collect(); m.push(json!({"type":"tam","attrs":{"v":(tam * 2.).round() / 2.}})); let r = self.inline(&[json!({"type":"text","text":letra["text"],"marks":m})]);
        let est = if est == "Normal" { String::new() } else { format!("<w:pStyle w:val=\"{}\"/>", esc(est)) };
        (format!("<w:p><w:pPr>{est}<w:keepNext/><w:framePr w:dropCap=\"{}\" w:lines=\"{}\"{} w:wrap=\"around\" w:vAnchor=\"text\" w:hAnchor=\"{}\"/><w:spacing w:before=\"0\" w:after=\"0\" w:line=\"{}\" w:lineRule=\"exact\"/><w:ind w:firstLine=\"0\"/><w:textAlignment w:val=\"baseline\"/></w:pPr>{r}</w:p>", if b(c, "m") { "margin" } else { "drop" }, l as i64, n(c, "d").filter(|d| *d > 0.).map(|d| format!(" w:hSpace=\"{}\"", tw(d))).unwrap_or_default(), if b(c, "m") { "page" } else { "text" }, tw(linha * l)), Some(resto))
    }
    fn inline(&mut self, v: &[Value]) -> String {
        let mut x = String::new(); let mut livre = 0; let mut ctl = Value::Null;
        for (i, k) in v.iter().enumerate() {
            let cc = lista(&k["marks"]).iter().find(|m| t(m, "type") == "cc").map(|m| m["attrs"].clone()).unwrap_or(Value::Null); if cc["id"] != ctl["id"] { if ctl.is_object() { x += "</w:sdtContent></w:sdt>" } if cc.is_object() { self.id += 1; x += &format!("<w:sdt>{}<w:sdtContent>", controles::pr(&cc["x"], 700_000_000 + self.id as i64)) } ctl = cc; }
            let ms = lista(&k["marks"]); let lv = ms.iter().any(|m| t(m, "type") == "livre"); if lv && livre == 0 { self.id += 1; livre = self.id; x += &format!("<w:permStart w:id=\"{livre}\" w:edGrp=\"everyone\"/>") } else if !lv && livre > 0 { x += &format!("<w:permEnd w:id=\"{livre}\"/>"); livre = 0 }
            // comentários: abre no primeiro trecho com a marca e fecha no último
            let ids = |v: &Value| -> Vec<i64> { lista(&v["marks"]).iter().filter(|m| t(m, "type") == "com").filter_map(|m| m["attrs"]["id"].as_i64()).collect() };
            for id in ids(k) { if !self.coms_abertos.contains(&id) && !self.coms_usados.contains(&id) { self.coms_abertos.push(id); self.coms_usados.push(id); x += &format!("<w:commentRangeStart w:id=\"{id}\"/>"); } }
            let mut c = marcas_c(&k["marks"]); if let Some(e) = c["estc"].as_str().filter(|e| self.est[*e]["tipo"] != "car" && self.est[*e].is_object()).map(|e| format!("{e}Car")) { c["estc"] = json!(e) } let mut rp = rpr(&c); if let Some(f) = lista(&k["marks"]).iter().find(|m| t(m, "type") == "fmt") { self.id += 1; let v: Value = serde_json::from_str(t(&f["attrs"], "ant")).unwrap_or(json!([])); rp += &format!("<w:rPrChange w:id=\"{}\" w:author=\"{}\" w:date=\"{}\"><w:rPr>{}</w:rPr></w:rPrChange>", self.id, esc(t(&f["attrs"], "autor")), data_iso(t(&f["attrs"], "data")), rpr(&marcas_c(&v))) } let rp = if rp.is_empty() { rp } else { format!("<w:rPr>{rp}</w:rPr>") };
            let del = ms.iter().find(|m| t(m, "type") == "del"); let ins = ms.iter().find(|m| t(m, "type") == "ins"); let link = ms.iter().find(|m| t(m, "type") == "link");
            let a = &k["attrs"];
            let mut r = match t(k, "type") {
                "text" => {
                    let tag = if del.is_some() { "w:delText" } else { "w:t" }; let mut r = format!("<w:r>{rp}");
                    for (j, p) in t(k, "text").split('\t').enumerate() { if j > 0 { r += "<w:tab/>"; } if !p.is_empty() { r += &format!("<{tag} xml:space=\"preserve\">{}</{tag}>", esc(p)); } } r + "</w:r>"
                }
                "quebra" => format!("<w:r>{rp}<w:br{}/></w:r>", match t(a, "tipo") { "pagina" => " w:type=\"page\"", "coluna" => " w:type=\"column\"", "limpa" => " w:type=\"textWrapping\" w:clear=\"all\"", _ => "" }),
                "imagem" if !a["fx"].is_object() => self.imagem(a), "imagem" | "desenho" => self.desenho(k),
                "nota" => { let fim = t(a, "tipo") == "fim"; let l = if fim { &mut self.fins } else { &mut self.notas }; l.push(a.clone()); format!("<w:r><w:rPr><w:vertAlign w:val=\"superscript\"/></w:rPr><w:{}Reference w:id=\"{}\"/></w:r>", if fim { "endnote" } else { "footnote" }, l.len()) }
                "campo" if t(a, "tipo") == "form" => controles::form_xml(&a["x"], &rp),
                "campo" if super::refs::marca(a).is_some() => { let q = |s: &str| s.replace('"', "'"); let r = q(t(a, "rotulo")); let x = q(t(a, "x")); let i = match t(a, "tipo") { "xe" => format!("XE \"{r}\"{}", if x.is_empty() { String::new() } else { format!(" \\t \"{x}\"") }), "tc" => format!("TC \"{r}\" \\l {}", n(a, "n").unwrap_or(1.) as i64), _ => format!("TA \\l \"{r}\" \\s \"{}\" \\c {}", if x.is_empty() { &r } else { &x }, n(a, "n").unwrap_or(1.) as i64) }; format!("<w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText xml:space=\"preserve\"> {} </w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"end\"/></w:r>", esc(&i)) }
                "campo" if t(a, "tipo") == "seq" && a["x"]["nv"].is_number() => { let nv = n(&a["x"], "nv").unwrap_or(1.) as i64; format!("<w:fldSimple w:instr=\" STYLEREF {nv} \\s \"><w:r>{rp}<w:t>{}</w:t></w:r></w:fldSimple><w:r>{rp}<w:t>{}</w:t></w:r><w:fldSimple w:instr=\" SEQ {} \\* ARABIC \\s {nv} \"><w:r>{rp}<w:t>{}</w:t></w:r></w:fldSimple>", esc(a["x"]["c"].as_str().unwrap_or("0")), esc(a["x"]["sep"].as_str().unwrap_or("-")), esc(t(a, "rotulo")), n(a, "n").unwrap_or(1.) as i64) }
                "campo" => { let i = match t(a, "tipo") { "pagina" => "PAGE".into(), "paginas" => "NUMPAGES".into(), "data" => "DATE \\@ \"dd/MM/yyyy\"".into(), "hora" => "TIME \\@ \"HH:mm\"".into(), "titulo" => "TITLE".into(), "autor" => "AUTHOR".into(), "seq" => format!("SEQ {} \\* {}", t(a, "rotulo"), match t(&a["x"], "fmt") { "upperRoman" => "ROMAN", "lowerRoman" => "roman", "upperLetter" => "ALPHABETIC", "lowerLetter" => "alphabetic", _ => "ARABIC" }), "ref" => format!("REF {} \\h", t(a, "rotulo")), "refpag" => format!("PAGEREF {} \\h", t(a, "rotulo")), "mescla" => format!("MERGEFIELD \"{}\"", t(a, "rotulo")), "cit" => format!("CITATION {} \\l 1046", t(a, "rotulo")), "livre" => t(a, "rotulo").to_owned(), _ => "PAGE".to_owned() };
                    if i.contains('{') { x += &fld(&i, &rp, Some(&campo_texto(self.doc, a, 1, 1))); continue }
                    format!("<w:fldSimple w:instr=\" {} \"><w:r>{rp}<w:t>{}</w:t></w:r></w:fldSimple>", esc(&i), esc(&campo_texto(self.doc, a, 1, 1))) }
                "indicador" if t(a, "x") != "" => { let k = 100_000 + t(a, "nome").bytes().fold(7u32, |h, c| (h ^ c as u32).wrapping_mul(16_777_619)) % 800_000; if a["x"] == "ini" { format!("<w:bookmarkStart w:id=\"{k}\" w:name=\"{}\"/>", esc(t(a, "nome"))) } else { format!("<w:bookmarkEnd w:id=\"{k}\"/>") } }
                "indicador" => { self.id += 1; format!("<w:bookmarkStart w:id=\"{0}\" w:name=\"{1}\"/><w:bookmarkEnd w:id=\"{0}\"/>", self.id, esc(t(a, "nome"))) }
                "equacao" => { let q = format!("<m:oMath>{}</m:oMath>", if b(a, "lin") { format!("<m:r><m:t xml:space=\"preserve\">{}</m:t></m:r>", esc(super::equacao::para_linear(&super::equacao::ler(t(a, "tex"))).trim())) } else { super::equacao::omml(t(a, "tex")) }); if b(a, "ex") { format!("<m:oMathPara>{q}</m:oMathPara>") } else { q } }
                _ => String::new(),
            };
            if let Some(l) = link { let h = t(&l["attrs"], "href"); r = if let Some(b) = h.strip_prefix('#') { format!("<w:hyperlink w:anchor=\"{}\">{r}</w:hyperlink>", esc(b)) } else { let id = self.rels.add("hyperlink", h, true); format!("<w:hyperlink r:id=\"{id}\">{r}</w:hyperlink>") }; if rp.is_empty() || !rp.contains("w:color") { r = r.replacen("<w:rPr>", "<w:rPr><w:rStyle w:val=\"Hyperlink\"/>", 1); if !r.contains("rStyle") { r = r.replacen("<w:r>", "<w:r><w:rPr><w:rStyle w:val=\"Hyperlink\"/></w:rPr>", 1); } } }
            for (m, tag) in [(del, "del"), (ins, "ins")] { if let Some(m) = m { self.id += 1; if !m["attrs"]["mov"].is_null() { let (tg, i) = (if tag == "del" { "moveFrom" } else { "moveTo" }, self.id); self.id += 1; let au = format!("w:author=\"{}\" w:date=\"{}\"", esc(t(&m["attrs"], "autor")), data_iso(t(&m["attrs"], "data"))); let nm: String = t(&m["attrs"], "data").chars().filter(char::is_ascii_digit).collect(); r = format!("<w:{tg}RangeStart w:id=\"{i}\" {au} w:name=\"move{nm}\"/><w:{tg} w:id=\"{}\" {au}>{r}</w:{tg}><w:{tg}RangeEnd w:id=\"{i}\"/>", self.id).replace("w:delText", if tag == "del" { "w:t" } else { "w:delText" }); continue } r = format!("<w:{tag} w:id=\"{}\" w:author=\"{}\" w:date=\"{}\">{r}</w:{tag}>", self.id, esc(t(&m["attrs"], "autor")), data_iso(t(&m["attrs"], "data"))); } }
            x += &r;
            let prox = v.get(i + 1).map(|p| ids(p)).unwrap_or_default();
            for id in ids(k) { if !prox.contains(&id) && self.coms_abertos.contains(&id) && !resta(self.doc, k, id) {
                self.coms_abertos.retain(|z| *z != id); x += &format!("<w:commentRangeEnd w:id=\"{id}\"/><w:r><w:commentReference w:id=\"{id}\"/></w:r>");
                for f in lista(&self.doc["attrs"]["comentarios"]) { if f["pai"].as_i64() == Some(id) { x += &format!("<w:commentRangeStart w:id=\"{0}\"/><w:commentRangeEnd w:id=\"{0}\"/><w:r><w:commentReference w:id=\"{0}\"/></w:r>", f["id"]); } }
            } }
        }
        if ctl.is_object() { x += "</w:sdtContent></w:sdt>" } if livre > 0 { x += &format!("<w:permEnd w:id=\"{livre}\"/>") } x
    }
    fn desenho(&mut self, k: &Value) -> String {
        let a = &k["attrs"]; let o = desenho::de_no(k); let m = desenho::medida(a); let Grava { des, rels, id, tema, .. } = self; let Ok(x) = desenho::grafico(des, &o, m, tema, id, &mut |tp, alvo, fora| rels.add(tp, alvo, fora)) else { return String::new() };
        // Traço à mão: o Office lê a tinta (InkML); quem não lê mostra a forma.
        let sv = desenho::objetos(&o, m.0, m.1); if crate::cena::tinta::eh(&sv) { self.id += 1; let i = self.id; let nt = self.midias.iter().filter(|m| m.0.starts_with("word/ink/")).count() + 1; let nm = format!("word/ink/ink{nt}.xml"); let tm = self.tema; self.midias.push((nm.clone(), crate::cena::tinta::inkml(&sv, &|c| crate::cena::desenho::resolve_cor(tm, c).0).into_bytes())); let r = self.rels.add("customXml", &nm[5..], false); let e = |v: f64| (v * 12700.).round() as i64; let l = desenho::lugar(a); let alt = t(a, "alt");
            let g = format!("<a:graphic xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\"><a:graphicData uri=\"http://schemas.microsoft.com/office/word/2010/wordprocessingInk\"><w14:contentPart bwMode=\"auto\" r:id=\"{r}\"><w14:nvContentPartPr><w14:cNvContentPartPr/><w14:nvPr/></w14:nvContentPartPr><w14:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{}\" cy=\"{}\"/></w14:xfrm></w14:contentPart></a:graphicData></a:graphic>", e(m.0), e(m.1)); let nome = format!("Tinta {i}");
            let limpa = |s: String| s.trim_start_matches("<w:r>").trim_end_matches("</w:r>").to_owned(); let ink = limpa(desenho::ancora(&l, m, &nome, alt, i, &g, 0.)); let fig = desenho::ancora(&l, m, &nome, alt, i, &x, 0.); let fig = fig.split_once("<w:drawing>").and_then(|q| q.1.split_once("</w:drawing>")).map(|q| format!("<w:drawing>{}</w:drawing>", q.0)).unwrap_or_default();
            return format!("<w:r><mc:AlternateContent><mc:Choice xmlns:wpi=\"http://schemas.microsoft.com/office/word/2010/wordprocessingInk\" Requires=\"wpi\">{ink}</mc:Choice><mc:Fallback>{fig}</mc:Fallback></mc:AlternateContent></w:r>") }
        let i = self.id; let nome = o["objs"][0]["nome"].as_str().filter(|s| !s.is_empty() && lista(&o["objs"]).len() == 1).map(str::to_owned).unwrap_or(format!("Desenho {i}")); desenho::ancora(&desenho::lugar(a), m, &nome, t(a, "alt"), i, &x, 0.)
    }
    /// Guarda a imagem no pacote e devolve a relação da parte atual.
    fn midia(&mut self, u: &str) -> Option<(String, String)> {
        let (e, d) = data_uri(u)?;
        // O Word antigo não abre SVG/WebP: SVG vai como PNG.
        let (e, d) = if e == "svg" { match std::str::from_utf8(&d).ok().and_then(|s| png(s, 2.).ok()) { Some(p) => ("png", p), None => return None } } else { (e, d) };
        let nome = match self.midias.iter().find(|m| m.1 == d) { Some(m) => m.0.clone(), None => { let nm = format!("word/media/image{}.{e}", self.midias.len() + 1); self.midias.push((nm.clone(), d)); nm } };
        Some((self.rels.add("image", nome.trim_start_matches("word/"), false), nome))
    }
    /// Objeto incorporado ou vinculado, com a imagem que o representa.
    fn objeto(&mut self, a: &Value, img: &str, i: usize) -> Option<String> {
        use super::objeto as ob; let o = &a["obj"]; let (rel, tipo) = match o["vinc"].as_str() { Some(v) => (self.rels.add("oleObject", &super::imagem::uri_de(v), true), "Link"), None => { let (e, d) = ob::parte(o).ok()?; let nm = format!("word/embeddings/objeto{i}.{e}"); self.midias.push((nm.clone(), d)); (self.rels.add(if e == "bin" { "oleObject" } else { "package" }, nm.trim_start_matches("word/"), false), "Embed") } };
        let (w, h) = (n(a, "w").unwrap_or(200.) * 0.75, n(a, "h").unwrap_or(150.) * 0.75); let e = t(o, "nome").rsplit('.').next().unwrap_or("").to_lowercase(); let mut est = format!("width:{w:.2}pt;height:{h:.2}pt"); let mut volta = String::new();
        if a["pos"].is_object() { let l = desenho::lugar(a); let m = l.modo.clone(); let r = |k: &str| match k { "pagina" => "page", "margem" => "margin", _ => "text" }; est = format!("position:absolute;margin-left:{:.2}pt;margin-top:{:.2}pt;{est};z-index:{}{i};mso-position-horizontal-relative:{};mso-position-vertical-relative:{}", l.x, l.y, if m == "atras" { "-" } else { "" }, r(&l.hr), r(&l.vr)); if let Some(v) = [("esq", "left"), ("centro", "center"), ("dir", "right")].iter().find(|q| q.0 == l.ha) { est += &format!(";mso-position-horizontal:{}", v.1) } volta = match m.as_str() { "atras" | "frente" => String::new(), "topo" => "<w10:wrap type=\"topAndBottom\"/>".into(), "justo" => "<w10:wrap type=\"tight\"/>".into(), "atraves" => "<w10:wrap type=\"through\"/>".into(), _ => "<w10:wrap type=\"square\"/>".into() } }
        Some(format!("<w:r><w:object w:dxaOrig=\"{}\" w:dyaOrig=\"{}\"><v:shape id=\"_x0000_i{}\" style=\"{est}\" alt=\"{}\" o:ole=\"\"><v:imagedata r:id=\"{img}\" o:title=\"{}\"/>{}</v:shape><o:OLEObject Type=\"{tipo}\" ProgID=\"{}\" ShapeID=\"_x0000_i{}\" DrawAspect=\"{}\" ObjectID=\"_{}\" r:id=\"{rel}\"{}</w:object></w:r>", (w * 20.) as i64, (h * 20.) as i64, 5000 + i, esc(t(a, "alt")), esc(&ob::titulo(o)), if volta.is_empty() { String::new() } else { volta.replacen("<w10:wrap", "<w10:wrap xmlns:w10=\"urn:schemas-microsoft-com:office:word\"", 1) }, ob::prog_id(&e), 5000 + i, if o["icone"] == true { "Icon" } else { "Content" }, 1_700_000_000u64 + i as u64, if tipo == "Link" { " UpdateMode=\"OnCall\"><o:LinkType>EnhancedMetaFile</o:LinkType><o:LockedField>false</o:LockedField></o:OLEObject>" } else { "/>" }))
    }
    fn imagem(&mut self, a: &Value) -> String {
        let Some((id, _)) = self.midia(t(a, "src")) else { return String::new() }; self.id += 1; let i = self.id; if a["obj"].is_object() { if let Some(x) = self.objeto(a, &id, i) { return x } }
        let vinc = a["vinc"].as_str().filter(|s| !s.is_empty()).map(|s| format!(" r:link=\"{}\"", self.rels.add("image", &super::imagem::uri_de(s), true))).unwrap_or_default(); let (cx, cy) = ((n(a, "w").unwrap_or(200.) * 9525.) as i64, (n(a, "h").unwrap_or(150.) * 9525.) as i64); let alt = esc(t(a, "alt"));
        let g = format!("<wp:docPr id=\"{i}\" name=\"Imagem {i}\" descr=\"{alt}\"/><wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect=\"1\"/></wp:cNvGraphicFramePr><a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:pic><pic:nvPicPr><pic:cNvPr id=\"{i}\" name=\"Imagem {i}\" descr=\"{alt}\"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed=\"{id}\"{vinc}/>{}<a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm{}><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic>", if a["corte"].is_array() { let c = |i: usize| (a["corte"][i].as_f64().unwrap_or(0.) * 100000.).round() as i64; format!("<a:srcRect l=\"{}\" t=\"{}\" r=\"{}\" b=\"{}\"/>", c(0), c(1), c(2), c(3)) } else { String::new() }, n(a, "rot").filter(|r| *r != 0.).map(|r| format!(" rot=\"{}\"", (r * 60000.) as i64)).unwrap_or_default());
        if a["pos"].is_object() { let (gi, gr) = g.split_once("<a:graphic>").map(|x| (x.0, format!("<a:graphic>{}", x.1))).unwrap_or(("", String::new())); let _ = gi; return desenho::ancora(&desenho::lugar(a), desenho::medida(a), &format!("Imagem {i}"), t(a, "alt"), i, &gr, n(a, "rot").unwrap_or(0.)) }
        match t(a, "ajuste") {
            k @ ("esq" | "dir") => format!("<w:r><w:drawing><wp:anchor distT=\"0\" distB=\"0\" distL=\"114300\" distR=\"114300\" simplePos=\"0\" relativeHeight=\"{i}\" behindDoc=\"0\" locked=\"0\" layoutInCell=\"1\" allowOverlap=\"1\"><wp:simplePos x=\"0\" y=\"0\"/><wp:positionH relativeFrom=\"margin\"><wp:align>{}</wp:align></wp:positionH><wp:positionV relativeFrom=\"paragraph\"><wp:posOffset>0</wp:posOffset></wp:positionV><wp:extent cx=\"{cx}\" cy=\"{cy}\"/><wp:effectExtent l=\"0\" t=\"0\" r=\"0\" b=\"0\"/><wp:wrapSquare wrapText=\"bothSides\"/>{g}</wp:anchor></w:drawing></w:r>", if k == "esq" { "left" } else { "right" }),
            _ => format!("<w:r><w:drawing><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\"><wp:extent cx=\"{cx}\" cy=\"{cy}\"/>{g}</wp:inline></w:drawing></w:r>"),
        }
    }
    fn tabela(&mut self, tb: &Value) -> String {
        let a = &tb["attrs"]; let gr = grade(tb); let nc = gr.larg.len().max(1);
        let util = { let p = &self.doc["attrs"]["pagina"]; n(p, "l").unwrap_or(595.) - n(p, "me").unwrap_or(85.) - n(p, "md").unwrap_or(85.) };
        let larg = larguras(&gr, util);
        let bs = if let Some(b) = a["bd"].as_object() { b.clone() } else { tabela::prontas(a) }; let bd = if a["bordas"] == "estilo" && !a["bd"].is_object() { String::new() } else { format!("<w:tblBorders>{}</w:tblBorders>", tabela::LADOS.iter().map(|(k, w)| bs.get(*k).map(|d| { let mut d = d.clone(); d["esp"] = json!(0); borda_xml(w, &d) }).unwrap_or(format!("<w:{w} w:val=\"nil\"/>"))).collect::<String>()) };
        let est = self.doc["attrs"]["estilos"][t(a, "est")].is_object().then(|| format!("<w:tblStyle w:val=\"{}\"/>", esc(t(a, "est")))).unwrap_or_default(); let op = &a["op"]; let on = |k: &str| if op.is_object() { b(op, k) } else { matches!(k, "cab" | "pri" | "fl") };
        let volta = match t(a, "volta") { v @ ("esq" | "dir") => format!("<w:tblpPr w:leftFromText=\"180\" w:rightFromText=\"180\" w:vertAnchor=\"text\" w:horzAnchor=\"margin\" w:tblpXSpec=\"{}\" w:tblpY=\"1\"/><w:tblOverlap w:val=\"never\"/>", if v == "esq" { "left" } else { "right" }), _ => String::new() };
        let mut x = format!("<w:tbl><w:tblPr>{est}{volta}<w:tblW w:w=\"{}\" w:type=\"dxa\"/>{}{}{}{bd}<w:tblLayout w:type=\"fixed\"/>{}<w:tblLook w:val=\"0000\" w:firstRow=\"{}\" w:lastRow=\"{}\" w:firstColumn=\"{}\" w:lastColumn=\"{}\" w:noHBand=\"{}\" w:noVBand=\"{}\"/>{}{}</w:tblPr><w:tblGrid>{}</w:tblGrid>", tw(larg.iter().sum()), match t(a, "alin") { "centro" => "<w:jc w:val=\"center\"/>", "dir" => "<w:jc w:val=\"right\"/>", _ => "" },
            n(a, "esp").filter(|v| *v > 0.).map(|v| format!("<w:tblCellSpacing w:w=\"{}\" w:type=\"dxa\"/>", tw(v / 2.))).unwrap_or_default(), n(a, "rec").filter(|v| *v != 0.).map(|v| format!("<w:tblInd w:w=\"{}\" w:type=\"dxa\"/>", tw(v))).unwrap_or_default(), mar_xml("tblCellMar", &a["mar"]), on("cab") as u8, on("tot") as u8, on("pri") as u8, on("ult") as u8, !on("fl") as u8, !on("fc") as u8,
            a["alt"].as_str().filter(|s| !s.is_empty()).map(|s| format!("<w:tblCaption w:val=\"{}\"/>", esc(s))).unwrap_or_default(), a["altd"].as_str().filter(|s| !s.is_empty()).map(|s| format!("<w:tblDescription w:val=\"{}\"/>", esc(s))).unwrap_or_default(), larg.iter().map(|l| format!("<w:gridCol w:w=\"{}\"/>", tw(*l))).collect::<String>());
        let ncab = tabela::linhas_cab(tb);
        let mut ls: Vec<(String, Value)> = vec![]; let topo = std::mem::take(&mut x);
        for (li, linha) in gr.cel.iter().enumerate() {
            let ra = &tb["content"][li]["attrs"]; let mut rp = String::new(); if b(ra, "inteira") { rp += "<w:cantSplit/>" } if let Some(h) = n(ra, "h").filter(|h| *h > 0.) { rp += &format!("<w:trHeight w:val=\"{}\" w:hRule=\"{}\"/>", tw(h), if ra["hr"] == "exata" { "exact" } else { "atLeast" }) }
            let cab = lista(&tb["content"][li]["content"]).first().is_some_and(|c| t(c, "type") == "table_header"); if li < ncab || (cab && li == 0) { rp += "<w:tblHeader/>" }
            if let Some(k) = ra["alt"]["t"].as_str().filter(|k| matches!(*k, "ins" | "del")) { self.id += 1; rp += &format!("<w:{k} w:id=\"{}\" w:author=\"{}\" w:date=\"{}\"/>", self.id, esc(t(&ra["alt"], "autor")), data_iso(t(&ra["alt"], "data"))) } x += "<w:tr>"; if !rp.is_empty() { x += &format!("<w:trPr>{rp}</w:trPr>") }
            let mut c = 0; while c < nc {
                let Some((l0, c0, cel)) = linha.get(c).copied().flatten() else { x += "<w:tc><w:tcPr/><w:p/></w:tc>"; c += 1; continue };
                let ca = &cel["attrs"]; let cs = (n(ca, "colspan").unwrap_or(1.) as usize).min(nc - c0).max(1); let rs = n(ca, "rowspan").unwrap_or(1.) as usize;
                x += &format!("<w:tc><w:tcPr><w:tcW w:w=\"{}\" w:type=\"dxa\"/>", tw(larg[c0..c0 + cs].iter().sum()));
                if cs > 1 { x += &format!("<w:gridSpan w:val=\"{cs}\"/>"); } if rs > 1 { x += if l0 == li { "<w:vMerge w:val=\"restart\"/>" } else { "<w:vMerge/>" }; }
                if let Some(o) = ca["bd"].as_object().filter(|o| !o.is_empty()) { x += &format!("<w:tcBorders>{}</w:tcBorders>", [("cima", "top"), ("esq", "left"), ("baixo", "bottom"), ("dir", "right"), ("d1", "tl2br"), ("d2", "tr2bl")].iter().filter_map(|(k, w)| o.get(*k).filter(|v| v.is_object()).map(|d| { let mut d = d.clone(); d["esp"] = json!(0); borda_xml(w, &d) })).collect::<String>()); }
                if let Some(f) = ca["fundo"].as_str().and_then(cor6) { x += &format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{f}\"/>"); }
                x += &mar_xml("tcMar", &ca["mar"]); match t(ca, "dir") { "baixo" => x += "<w:textDirection w:val=\"tbRl\"/>", "cima" => x += "<w:textDirection w:val=\"btLr\"/>", _ => {} }
                match t(ca, "valign") { "meio" => x += "<w:vAlign w:val=\"center\"/>", "baixo" => x += "<w:vAlign w:val=\"bottom\"/>", _ => {} }
                x += "</w:tcPr>"; if l0 == li { let k = self.blocos(lista(&cel["content"])); x += &k; if !k.ends_with("</w:p>") { x += "<w:p/>"; } } else { x += "<w:p/>"; }
                x += "</w:tc>"; c = c0 + cs;
            }
            x += "</w:tr>"; ls.push((std::mem::take(&mut x), tb["content"][li]["attrs"]["cc"].clone()));
        }
        topo + &controles::envolve(ls, &mut self.id) + "</w:tbl>"
    }
    /// Estilo de tabela em `styles.xml`.
    fn estilo_tab(id: &str, e: &Value, est: &Value) -> String {
        let bds = |b: &Value, tag: &str| b.as_object().filter(|o| !o.is_empty()).map(|o| format!("<w:{tag}>{}</w:{tag}>", tabela::LADOS.iter().filter_map(|(k, w)| o.get(*k).map(|d| { let mut d = d.clone(); d["esp"] = json!(0); borda_xml(w, &d) })).collect::<String>())).unwrap_or_default(); let shd = |v: &Value| v.as_str().and_then(cor6).map(|f| format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{f}\"/>")).unwrap_or_default(); let rp = |c: &Value| if c.as_object().is_some_and(|c| !c.is_empty()) { format!("<w:rPr>{}</w:rPr>", rpr(c)) } else { String::new() };
        let mut x = format!("<w:style w:type=\"table\" w:customStyle=\"1\" w:styleId=\"{}\"><w:name w:val=\"{}\"/><w:basedOn w:val=\"{}\"/><w:uiPriority w:val=\"59\"/><w:pPr><w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr>{}<w:tblPr><w:tblStyleRowBandSize w:val=\"1\"/><w:tblStyleColBandSize w:val=\"1\"/>{}{}</w:tblPr>", esc(id), esc(t(e, "nome")), esc(e["base"].as_str().filter(|b| est[*b]["tipo"] == "tab").unwrap_or("TabelaNormal")), rp(&e["c"]), bds(&e["t"]["bd"], "tblBorders"), mar_xml("tblCellMar", &e["t"]["mar"]));
        if e["t"]["fundo"].is_string() { x += &format!("<w:tcPr>{}</w:tcPr>", shd(&e["t"]["fundo"])) }
        for (k, w, _) in tabela::REGIOES.iter().rev() { let z = &e["cond"][*k]; if z.is_object() { let tc = bds(&z["bd"], "tcBorders") + &shd(&z["fundo"]); x += &format!("<w:tblStylePr w:type=\"{w}\">{}<w:tblPr/>{}</w:tblStylePr>", rp(&z["c"]), if tc.is_empty() { String::new() } else { format!("<w:tcPr>{tc}</w:tcPr>") }) } }
        x + "</w:style>"
    }
    fn bibliografia(&mut self, tit: &str) -> String {
        let mut x = String::from("<w:sdt><w:sdtPr><w:docPartObj><w:docPartGallery w:val=\"Bibliographies\"/><w:docPartUnique/></w:docPartObj></w:sdtPr><w:sdtContent>");
        if !tit.is_empty() { x += &format!("<w:p><w:r><w:rPr><w:b/><w:sz w:val=\"32\"/></w:rPr><w:t>{}</w:t></w:r></w:p>", esc(tit)); }
        let v = bibliografia(self.doc); let ini = "<w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText xml:space=\"preserve\"> BIBLIOGRAPHY </w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"separate\"/></w:r>";
        if v.is_empty() { x += &format!("<w:p>{ini}</w:p>"); }
        for (i, l) in v.iter().enumerate() { x += &format!("<w:p>{}<w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>", if i == 0 { ini } else { "" }, esc(l)); }
        x + "<w:p><w:r><w:fldChar w:fldCharType=\"end\"/></w:r></w:p></w:sdtContent></w:sdt>"
    }
    fn sumario(&mut self, s: &Value) -> String {
        use super::refs; let a = &s["attrs"]; let nv = n(a, "niveis").unwrap_or(3.) as usize; let tipo = t(a, "tipo"); if tipo == "bibliografia" { return self.bibliografia(t(a, "titulo")) } let rot = a["rotulo"].as_str().unwrap_or("Figura").to_owned(); let forma = t(a, "forma").to_owned(); let sem = b(a, "semPag");
        let cab = t(a, "lider"); let instr = match tipo { "figuras" => format!("TOC \\h \\z \\c \"{rot}\"{}", if sem { " \\n" } else { "" }), "indice" => format!("INDEX {}{}\\c \"{}\" \\z \"1046\"", if b(a, "letras") { "\\h \"A\" " } else { "" }, if b(a, "corrido") { "\\r " } else { "" }, n(a, "cols").unwrap_or(2.) as i64), "autoridades" => format!("TOA \\h \\c \"{}\"{}", n(a, "cat").unwrap_or(0.) as i64, if a["passim"] == false { "" } else { " \\p" }), _ => format!("TOC \\o \"1-{nv}\"{} \\h \\z \\u{}{}", if super::refs::tem_tc(self.doc) { " \\f" } else { "" }, if sem { " \\n" } else { "" }, if b(a, "pagEsq") { " \\p \" \"" } else { "" }) };
        let tit = t(a, "titulo"); let gal = if matches!(tipo, "indice" | "autoridades") { "" } else { "<w:docPartObj><w:docPartGallery w:val=\"Table of Contents\"/><w:docPartUnique/></w:docPartObj>" }; let mut x = format!("<w:sdt><w:sdtPr><w:tag w:val=\"so-sumario;{};{};{cab};{}\"/>{gal}</w:sdtPr><w:sdtContent>", if tipo.is_empty() { "titulos" } else { tipo }, forma, if b(a, "pagEsq") { "esq" } else { "" });
        if !tit.is_empty() { x += &format!("<w:p><w:pPr><w:pStyle w:val=\"Normal\"/></w:pPr><w:r><w:rPr><w:b/><w:sz w:val=\"32\"/></w:rPr><w:t>{}</w:t></w:r></w:p>", esc(tit)); }
        let p = &self.doc["attrs"]["pagina"]; let dir = tw(n(p, "l").unwrap_or(595.) - n(p, "me").unwrap_or(85.) - n(p, "md").unwrap_or(85.)); let ld = match refs::lider(a) { "." => " w:leader=\"dot\"", "-" => " w:leader=\"hyphen\"", "_" => " w:leader=\"underscore\"", _ => "" };
        let itens = refs::linhas(self.doc, self.sumario, a); let ini = format!("<w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText xml:space=\"preserve\"> {} </w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"separate\"/></w:r>", esc(&instr)); let est = match tipo { "indice" => "Index", "autoridades" => "TOA", "figuras" => "TOF", _ => "TOC" };
        for (i, e) in itens.iter().enumerate() { let tx = self.inline(&[json!({"type":"text","text":e.tx,"marks":refs::letra(&forma, e.nv, e.cab)})]); let pg = if e.pg.is_empty() || (sem && tipo != "indice") { String::new() } else if tipo == "indice" { format!("<w:r><w:t xml:space=\"preserve\">, {}</w:t></w:r>", esc(&e.pg)) } else if b(a, "pagEsq") { format!("<w:r><w:t xml:space=\"preserve\"> {}</w:t></w:r>", esc(&e.pg)) } else { format!("<w:r><w:tab/></w:r><w:r><w:t>{}</w:t></w:r>", esc(&e.pg)) }; x += &format!("<w:p><w:pPr><w:pStyle w:val=\"{est}{}\"/><w:tabs><w:tab w:val=\"right\"{ld} w:pos=\"{dir}\"/></w:tabs><w:spacing w:after=\"60\"/><w:ind w:left=\"{}\"/></w:pPr>{}{tx}{pg}</w:p>", if matches!(est, "TOC" | "Index") { e.nv.to_string() } else { String::new() }, (e.nv - 1) * 220, if i == 0 { &ini } else { "" }); }
        if itens.is_empty() { x += &format!("<w:p>{ini}<w:r><w:t>{}</w:t></w:r></w:p>", refs::vazio(a)); }
        x + "<w:p><w:r><w:fldChar w:fldCharType=\"end\"/></w:r></w:p></w:sdtContent></w:sdt>"
    }
}
/// Número mostrado na página física `pag`, com o início e o formato escolhidos.
/// Separador entre o capítulo e o número da página, no arquivo e na tela.
pub const SEPS: &[(&str, &str)] = &[("hyphen", "-"), ("period", "."), ("colon", ":"), ("emDash", "—"), ("enDash", "–")];
pub fn num_pagina(doc: &Value, pag: usize) -> String { if let Some(s) = super::pagina::num_da(pag) { return s } let p = &doc["attrs"]["pagina"]; numero(t(p, "fmt"), (pag as i64 - 1 + n(p, "ini").unwrap_or(1.) as i64).max(0) as usize) }
pub use super::citas::{chamada as citacao, referencias as bibliografia};
/// Tarefas atribuídas nos comentários: ficam numa variável do documento, que o Word mantém ao salvar. A chave é o autor com a data.
fn chave_com(c: &Value) -> String { format!("{}|{}|{}", t(c, "autor"), t(c, "data").replace(' ', "T").get(..16).unwrap_or(""), t(c, "texto").split_whitespace().collect::<Vec<_>>().join(" ").chars().take(60).collect::<String>()) }
fn tarefas_xml(cs: &[Value]) -> String {
    let m: serde_json::Map<String, Value> = cs.iter().filter(|c| c["tarefa"]["para"].is_string()).map(|c| (chave_com(c), json!([c["tarefa"]["para"], c["tarefa"]["feita"] == true]))).collect(); if m.is_empty() { return String::new() }
    let tx: Vec<char> = Value::Object(m).to_string().chars().collect(); format!("<w:docVars>{}</w:docVars>", tx.chunks(30000).enumerate().map(|(i, c)| format!("<w:docVar w:name=\"SuperOfficeTarefas{i}\" w:val=\"{}\"/>", esc(&c.iter().collect::<String>()))).collect::<String>())
}
fn ler_tarefas(r: No, m: &mut Value) {
    let Some(v) = filho(r, "docVars") else { return }; let mut ps: Vec<(usize, &str)> = filhos(v, "docVar").filter_map(|x| Some((at(x, "name")?.strip_prefix("SuperOfficeTarefas")?.parse().ok()?, at(x, "val")?))).collect(); ps.sort(); let Ok(Value::Object(q)) = serde_json::from_str(&ps.iter().map(|x| x.1).collect::<String>()) else { return };
    for c in m["attrs"]["comentarios"].as_array_mut().into_iter().flatten() { if let Some(x) = q.get(&chave_com(c)) { if let Some(p) = x[0].as_str() { c["tarefa"] = json!({"para":p,"feita":x[1] == true}) } } }
}
/// Fontes no formato do Word (customXml/item1.xml).
const NOMES_CIT: &[(&str, &str)] = &[("abnt", "ABNT"), ("apa", "APA"), ("mla", "MLA"), ("chicago", "Chicago"), ("iso690", "ISO 690"), ("ieee", "IEEE"), ("vancouver", "Vancouver"), ("harvard", "Harvard - Anglia")];
fn fontes_xml(v: &[Value], estilo: &str) -> String {
    let mut x = format!("{CAB}<b:Sources xmlns:b=\"http://schemas.openxmlformats.org/officeDocument/2006/bibliography\" xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/bibliography\" SelectedStyle=\"\" StyleName=\"{}\">", NOMES_CIT.iter().find(|x| x.0 == estilo).map_or("ABNT", |x| x.1));
    for f in v {
        let e = |k: &str, tag: &str| if t(f, k).is_empty() { String::new() } else { format!("<b:{tag}>{}</b:{tag}>", esc(t(f, k))) }; let tp = t(f, "tipo");
        let ps: String = t(f, "autor").split(';').filter(|a| !a.trim().is_empty()).map(|a| { let (s, r) = a.trim().split_once(',').unwrap_or((a.trim(), "")); format!("<b:Person><b:Last>{}</b:Last>{}</b:Person>", esc(s.trim()), if r.trim().is_empty() { String::new() } else { format!("<b:First>{}</b:First>", esc(r.trim())) }) }).collect();
        x += &format!("<b:Source><b:Tag>{}</b:Tag><b:SourceType>{}</b:SourceType>{}{}{}{}{}{}</b:Source>", esc(t(f, "id")), match tp { "artigo" => "JournalArticle", "site" => "InternetSite", _ => "Book" }, if ps.is_empty() { ps } else { format!("<b:Author><b:Author><b:NameList>{ps}</b:NameList></b:Author></b:Author>") }, e("titulo", "Title"), e("ano", "Year"), e("cidade", "City"), e("editora", if tp == "artigo" { "JournalName" } else { "Publisher" }), e("url", "URL"));
    }
    x + "</b:Sources>"
}
fn ler_fontes(p: &Partes) -> Vec<Value> {
    let Some(d) = p.iter().filter(|(k, _)| k.starts_with("customXml/item")).filter_map(|(_, b)| std::str::from_utf8(b).ok()).find(|x| x.contains("officeDocument/2006/bibliography") && x.contains("Source>")) else { return vec![] };
    let Ok(d) = xml(d.trim_start_matches('\u{feff}')) else { return vec![] };
    filhos(d.root_element(), "Source").map(|s| { let g = |k: &str| filho(s, k).and_then(|x| x.text()).unwrap_or("").to_owned(); let au: Vec<String> = s.descendants().filter(|n| n.tag_name().name() == "Person").map(|p| { let g = |k: &str| filho(p, k).and_then(|x| x.text()).unwrap_or("").to_owned(); let (l, f) = (g("Last"), g("First")); if f.is_empty() { l } else { format!("{l}, {f}") } }).collect();
        let tp = match g("SourceType").as_str() { "JournalArticle" | "ArticleInAPeriodical" => "artigo", "InternetSite" | "DocumentFromInternetSite" => "site", _ => "livro" }; json!({"id":g("Tag"),"tipo":tp,"autor":au.join("; "),"titulo":g("Title"),"ano":g("Year"),"cidade":g("City"),"editora":if tp == "artigo" { g("JournalName") } else { g("Publisher") },"url":g("URL")}) }).collect()
}
fn ler_estilo_cit(p: &Partes) -> Option<&'static str> { let d = p.iter().filter(|(k, _)| k.starts_with("customXml/item")).filter_map(|(_, b)| std::str::from_utf8(b).ok()).find(|x| x.contains("officeDocument/2006/bibliography"))?; let n = d.split("StyleName=\"").nth(1)?.split('"').next()?.to_uppercase(); NOMES_CIT.iter().find(|x| x.0 != "abnt" && n.starts_with(x.1.split(' ').next().unwrap_or("?").to_uppercase().as_str())).map(|x| x.0) }
/// Texto do parágrafo marcado por um indicador (títulos inteiros; legendas só "Figura 1").
fn texto_ref(doc: &Value, nome: &str) -> String {
    fn anda(v: &Value, nome: &str) -> Option<String> { if lista(&v["content"]).iter().any(|k| t(k, "type") == "indicador" && t(&k["attrs"], "nome") == nome) { let s = super::pagina::texto_par(v); return Some(if t(&v["attrs"], "estilo") == "Legenda" { s.split(" - ").next().unwrap_or("").trim().to_owned() } else { s.trim().to_owned() }) } lista(&v["content"]).iter().find_map(|x| anda(x, nome)) }
    anda(doc, nome).unwrap_or("(referência removida)".into())
}
/// Ainda há trecho deste comentário depois de `k` no documento?
fn resta(doc: &Value, k: &Value, id: i64) -> bool {
    fn anda(v: &Value, k: &Value, id: i64, achou: &mut bool, depois: &mut bool) {
        if std::ptr::eq(v, k) { *achou = true; return }
        if *achou && lista(&v["marks"]).iter().any(|m| t(m, "type") == "com" && m["attrs"]["id"].as_i64() == Some(id)) { *depois = true }
        for c in lista(&v["content"]) { if *depois { return } anda(c, k, id, achou, depois) }
    }
    let (mut a, mut d) = (false, false); anda(doc, k, id, &mut a, &mut d); d
}
/// Texto mostrado por um campo.
pub fn campo_texto(doc: &Value, a: &Value, pag: usize, total: usize) -> String {
    let p = &doc["attrs"]["props"];
    match t(a, "tipo") { "form" => super::controles::form_texto(&a["x"]), "pagina" => num_pagina(doc, pag), "ref" => texto_ref(doc, t(a, "rotulo")), "refpag" => a["n"].as_u64().map(|n| n.to_string()).unwrap_or("1".into()), "mescla" => format!("«{}»", t(a, "rotulo")), "cit" => citacao(doc, t(a, "rotulo")), "paginas" => total.to_string(), "data" => chrono::Local::now().format("%d/%m/%Y").to_string(), "hora" => chrono::Local::now().format("%H:%M").to_string(), "titulo" => t(p, "titulo").into(), "autor" => t(p, "autor").into(), "seq" => super::refs::seq(a), "livre" => super::campos::texto(doc, a, pag, total), _ => String::new() }
}
/// Tabela com células mescladas expandidas: cel[linha][coluna] = (linha de origem, coluna de origem, célula)
pub struct Grade<'a> { pub cel: Vec<Vec<Option<(usize, usize, &'a Value)>>>, pub larg: Vec<Option<f64>> }
pub fn grade(tb: &Value) -> Grade<'_> {
    let ls = lista(&tb["content"]); let mut m: Vec<Vec<Option<(usize, usize, &Value)>>> = vec![vec![]; ls.len()]; let mut larg: Vec<Option<f64>> = vec![];
    for (i, l) in ls.iter().enumerate() {
        let mut c = 0;
        for cel in lista(&l["content"]) {
            while m[i].get(c).is_some_and(Option::is_some) { c += 1 }
            let a = &cel["attrs"]; let (cs, rs) = ((n(a, "colspan").unwrap_or(1.) as usize).clamp(1, 200), (n(a, "rowspan").unwrap_or(1.) as usize).clamp(1, 5000));
            for li in m.iter_mut().skip(i).take(rs) { if li.len() < c + cs { li.resize(c + cs, None) } for k in &mut li[c..c + cs] { *k = Some((i, c, cel)) } }
            if larg.len() < c + cs { larg.resize(c + cs, None) }
            for (k, w) in lista(&a["colwidth"]).iter().enumerate().take(cs) { if let Some(w) = w.as_f64().filter(|w| *w > 0.) { larg[c + k] = Some(w * 0.75) } }
            c += cs;
        }
    }
    let nc = larg.len(); for l in &mut m { l.resize(nc, None) } Grade { cel: m, larg }
}
pub fn larguras(g: &Grade, util: f64) -> Vec<f64> {
    let fixo: f64 = g.larg.iter().flatten().sum(); let livres = g.larg.iter().filter(|x| x.is_none()).count();
    let cada = if livres > 0 { ((util - fixo) / livres as f64).max(20.) } else { 0. }; g.larg.iter().map(|x| x.unwrap_or(cada)).collect()
}

// ================= leitura =================
struct Le<'a> { subs: Map<String, Value>, /** Letra capitular lida à espera do parágrafo dela. */ capit: Option<(Value, Vec<Value>)>, fiel: HashMap<String, (String, Value)>, vinc: HashMap<String, String>, p: &'a Partes, rels: HashMap<String, (String, String, bool)>, est: Value, nums: HashMap<String, Vec<String>>, defs: HashMap<String, Value>, inis: HashMap<String, i64>, notas: HashMap<String, String>, fins: HashMap<String, String>, ricas: HashMap<(bool, String), Value>, coms: Vec<i64>, perms: Vec<String>, dicas: Vec<(String, String)>, extra: Vec<Value>, campo: Vec<Campo>, marcas_ab: Vec<(String, String)>, pular: bool, saltos: usize }
struct Campo { instr: String, res: bool, saiu: bool, ff: Value }
fn ligado(n0: Option<No>) -> Option<bool> { n0.map(|x| !matches!(at(x, "val"), Some("0" | "false" | "none" | "off"))) }

pub fn ler(d: &[u8]) -> Result<Value> {
    let p = abrir_zip(d)?; soma_fontes(super::fontes::le(&p));
    let princ = rels(&p, "").values().find(|r| r.1 == "officeDocument").map(|r| r.0.clone()).unwrap_or("word/document.xml".into());
    let tx = texto_de(&p, &princ).ok_or_else(|| anyhow!("não é um documento .docx"))?;
    let doc = xml(tx)?; let corpo = desc(doc.root_element(), "body").ok_or_else(|| anyhow!("documento sem corpo"))?;
    let rl = rels(&p, &princ); let parte = |tipo: &str| rl.values().find(|r| r.1 == tipo).and_then(|r| texto_de(&p, &r.0));
    let mut l = Le { subs: Map::new(), capit: None, fiel: desenho::le_fiel(&p), vinc: vinculos(parte("styles")), p: &p, rels: rl.clone(), est: ler_estilos(parte("styles"))?, nums: ler_nums(parte("numbering")), defs: ler_defs(&p, parte("numbering")), inis: ler_inis(parte("numbering")), notas: ler_notas(parte("footnotes"), "footnote"), fins: ler_notas(parte("endnotes"), "endnote"), ricas: HashMap::new(), coms: vec![], perms: vec![], dicas: controles::dicas(&p), extra: vec![], campo: vec![], marcas_ab: vec![], pular: false, saltos: 0 };
    for (fim, nomes, un) in [(false, "footnotes", "footnote"), (true, "endnotes", "endnote")] { let Some(d) = parte(nomes).and_then(|t| xml(t).ok()) else { continue }; l.rels = rels(&p, &format!("word/{nomes}.xml"));
        for x in filhos(d.root_element(), un).filter(|x| at(*x, "type").is_none()) { let Some(id) = at(x, "id") else { continue }; let mut v = l.blocos(x); v.retain(|q| t(q, "type") == "paragraph"); l.extra.clear();
            if let Some(c) = v.first_mut().and_then(|q| q["content"].as_array_mut()) { if let Some(k) = c.first_mut() { if let Some(s) = k["text"].as_str().map(|s| s.trim_start().to_owned()) { k["text"] = json!(s) } } c.retain(|k| t(k, "type") != "text" || !t(k, "text").is_empty()); }
            let rica = v.iter().any(|q| lista(&q["content"]).iter().any(|k| t(k, "type") != "text" || lista(&k["marks"]).iter().any(|m| t(m, "type") != "tam" && t(m, "type") != "estc"))); if rica { l.ricas.insert((fim, id.to_owned()), json!(v)); } } }
    l.rels = rl.clone();
    // Estilos numerados: a lista fica no estilo, com o nível dele.
    let chaves: Vec<String> = l.est.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    for k in chaves { let q = l.est[&k]["num"].clone(); if let (Some(id), Some(nv)) = (q[0].as_str(), q[1].as_str()) { if id == "0" { l.est[&k]["lista"] = json!(false) } else if let Some(mut x) = l.lista_num(id, nv.parse().unwrap_or(0)) { x["nv"] = json!(nv.parse::<usize>().unwrap_or(0)); l.est[&k]["lista"] = x; if let Some(p) = l.est[&k]["p"].as_object_mut() { p.remove("recE"); p.remove("rec1"); } } } }
    let mut c = l.blocos(corpo); let subs_lidos = std::mem::take(&mut l.subs); if c.is_empty() { c.push(json!({"type":"paragraph","attrs":{"estilo":"Normal"}})) }
    let mut m = doc_vazio(); m["content"] = json!(c);
    let mut marca = None; let mut borda = None;
    let mut le_sec = |l: &mut Le, s: No| -> (Value, Value, Value, bool) {
        let q = |k: &str, a: &str| filho(s, k).and_then(|x| atn(x, a)); let mut g = json!({}); let (mut cab, mut rod) = (json!({}), json!({}));
        for (k, e, a) in [("l", "pgSz", "w"), ("a", "pgSz", "h"), ("ms", "pgMar", "top"), ("mi", "pgMar", "bottom"), ("me", "pgMar", "left"), ("md", "pgMar", "right"), ("dc", "pgMar", "header"), ("dr", "pgMar", "footer"), ("med", "pgMar", "gutter")] { if let Some(v) = q(e, a) { if !(k == "med" && v == 0.) { g[k] = json!((v.abs() * 5.).round() / 100.) } } }
        if let Some(k) = filho(s, "type").and_then(|x| at(x, "val")) { if let Some(k) = match k { "continuous" => Some("continua"), "evenPage" => Some("par"), "oddPage" => Some("impar"), _ => None } { g["tipo"] = json!(k) } }
        if let Some(x) = filho(s, "paperSrc") { g["bandeja"] = json!([atn(x, "first").unwrap_or(0.), atn(x, "other").unwrap_or(0.)]) }
        if let Some(x) = filho(s, "lnNumType") { let mut o = json!({"cada":atn(x, "countBy").unwrap_or(1.).max(1.)}); if let Some(v) = atn(x, "start") { o["ini"] = json!(v + 1.) } if let Some(v) = atn(x, "distance").filter(|v| *v > 0.) { o["dist"] = json!(v / 20.) } match at(x, "restart") { Some("continuous") => {} Some("newSection") => o["re"] = json!("secao"), _ => o["re"] = json!("pagina") } g["numL"] = o }
        if let Some(x) = filho(s, "pgNumType") { if let Some(i) = atn(x, "start") { g["ini"] = json!(i) } if let Some(f) = at(x, "fmt").filter(|f| ["decimal", "lowerRoman", "upperRoman", "lowerLetter", "upperLetter"].contains(f)) { g["fmt"] = json!(f) } if let Some(v) = atn(x, "chapStyle").filter(|v| (1. ..=9.).contains(v)) { g["cap"] = json!({"nv":v as i64,"sep":SEPS.iter().find(|s| Some(s.0) == at(x, "chapSep")).map(|s| s.1).unwrap_or("-")}) } }
        if let Some(x) = filho(s, "cols") { let cs: Vec<No> = filhos(x, "col").collect(); let k = atn(x, "num").unwrap_or(1.).max(cs.len() as f64); if k > 1. { let mut o = json!({"n":k.min(45.)}); if ligado(filho(s, "cols").filter(|c| at(*c, "sep").is_some_and(|v| v != "0" && v != "false"))).is_some() { o["linha"] = json!(true) } if at(x, "equalWidth").is_some_and(|v| v == "0" || v == "false") && cs.len() > 1 { o["larg"] = json!(cs.iter().map(|c| json!([atn(*c, "w").unwrap_or(1440.) / 20., atn(*c, "space").unwrap_or(0.) / 20.])).collect::<Vec<_>>()) } else { o["esp"] = json!(atn(x, "space").unwrap_or(720.) / 20.) } g["cols"] = o } }
        if let Some(k) = filho(s, "vAlign").and_then(|x| at(x, "val")) { if let Some(k) = match k { "center" => Some("centro"), "bottom" => Some("baixo"), "both" => Some("just"), _ => None } { g["valign"] = json!(k) } }
        if let Some(x) = filho(s, "docGrid").filter(|x| matches!(at(*x, "type"), Some("lines" | "linesAndChars" | "snapToChars"))) { if let Some(v) = atn(x, "linePitch") { g["grade"] = json!({"passo":v / 20.}) } }
        if let Some(b) = filho(s, "pgBorders").and_then(folha::le_borda) { borda = Some(b) }
        for (el, d) in [("headerReference", &mut cab), ("footerReference", &mut rod)] { for r in filhos(s, el) {
            let Some(alvo) = at(r, "id").and_then(|i| rl.get(i)).map(|r| r.0.clone()) else { continue }; let Some(x) = texto_de(&p, &alvo).and_then(|t| xml(t).ok()) else { continue };
            l.rels = rels(&p, &alvo); let tipo = match at(r, "type") { Some("first") => "primeira", Some("even") => "pares", _ => "padrao" };
            if let Some(w) = folha::le_marca(x.root_element(), &|i| l.rels.get(i).and_then(|r| para_uri(&r.0, p.get(&r.0)?))) { marca = Some(w) }
            let v: Vec<Value> = x.root_element().children().filter(|n| n.is_element()).filter(|n| desc(*n, "textpath").is_none() && !n.descendants().any(|q| at(q, "id").is_some_and(|i| i.starts_with("WordPictureWatermark")))).flat_map(|n| l.bloco(n)).collect(); d[tipo] = json!(v);
        } }
        l.rels = rl.clone(); (g, cab, rod, ligado(filho(s, "titlePg")).unwrap_or(false))
    };
    // As quebras de seção ficaram marcadas nos parágrafos, na ordem do arquivo.
    let mut meio = filhos(corpo, "p").filter_map(|x| filho(x, "pPr").and_then(|p| filho(p, "sectPr"))).collect::<Vec<_>>().into_iter();
    for x in m["content"].as_array_mut().into_iter().flatten() { if x["attrs"]["secao"] == true { let Some(s) = meio.next() else { x["attrs"]["secao"] = Value::Null; continue }; let (mut g, c, r, pr) = le_sec(&mut l, s); g["cab"] = c; g["rod"] = r; g["primeira"] = json!(pr); for (k, d) in [("l", 595.3), ("a", 841.9), ("ms", 70.85), ("mi", 70.85), ("me", 85.05), ("md", 85.05)] { if g[k].is_null() { g[k] = json!(d) } } x["attrs"]["secao"] = g } }
    let mut nt = json!({});
    if let Some(s) = filhos(corpo, "sectPr").last() {
        ler_props_notas(s, &mut nt);
        let (g, c, r, pr) = le_sec(&mut l, s); let a = &mut m["attrs"]; for (k, v) in g.as_object().into_iter().flatten() { a["pagina"][k] = v.clone() } a["cab"] = c; a["rod"] = r; a["primeira"] = json!(pr); a["numLinhas"] = json!(g["numL"].is_object());
    }
    if let Some(w) = marca { m["attrs"]["marca"] = w } if let Some(b) = borda { m["attrs"]["bordaPagina"] = b }
    let extra = l.fiel.get("0").cloned(); let mut cfx = json!({});
    if let Some(q) = filho(doc.root_element(), "background") { let cru = &doc.input_text()[q.range()]; let (cor, f) = folha::le_fundo(q, &|i| rl.get(i).and_then(|r| para_uri(&r.0, p.get(&r.0)?))); m["attrs"]["corPagina"] = json!(cor); match extra.as_ref().filter(|e| e.0 == format!("{:x}", desenho::soma(cru)) && e.1["fundo"].is_object()) { Some(e) => { cfx["fundo"] = e.1["fundo"].clone(); m["attrs"]["corPagina"] = e.1["cor"].clone(); } None => if let Some(f) = f { cfx["fundo"] = f } } }
    if p.contains_key("word/theme/theme1.xml") { let mut tm = crate::slides::le::tema(&p, "word/theme/theme1.xml", false); if let Some(e) = &extra { for k in ["id", "efeito"] { if !e.1[k].is_null() { tm[k] = e.1[k].clone() } } if !e.1["conjunto"].is_null() { cfx["conjunto"] = e.1["conjunto"].clone() } } cfx["tema"] = tm }
    m["attrs"]["conf"] = cfx.clone();
    if let Some(s) = parte("settings").and_then(|t| xml(t).ok()) { m["attrs"]["controlar"] = json!(ligado(filho(s.root_element(), "trackRevisions")).unwrap_or(false)); if let Some(p) = filho(s.root_element(), "documentProtection").filter(|p| !matches!(at(*p, "enforcement"), None | Some("0" | "false"))) { let g = |k: &str| at(p, k).unwrap_or("").to_owned(); cfx["protecao"] = json!({"modo":if g("edit") == "none" { String::new() } else { g("edit") },"fmt":if matches!(at(p, "formatting"), Some("1" | "true" | "on")) { json!(true) } else { Value::Null },"hash":if g("hashValue").is_empty() { g("hash") } else { g("hashValue") },"sal":if g("saltValue").is_empty() { g("salt") } else { g("saltValue") },"voltas":at(p, "spinCount").or(at(p, "cryptSpinCount")).and_then(|v| v.parse::<u32>().ok()),"alg":at(p, "algorithmName").or(at(p, "cryptAlgorithmSid"))}); m["attrs"]["conf"] = cfx.clone(); } m["attrs"]["pares"] = json!(ligado(filho(s.root_element(), "evenAndOddHeaders")).unwrap_or(false));
        let r = s.root_element(); let mut cf = cfx.clone(); { let c = desc(r, "compat").map(|c| filhos(c, "compatSetting").find(|q| at(*q, "name") == Some("compatibilityMode")).and_then(|q| atn(q, "val")).unwrap_or(12.)).unwrap_or(12.); if c < 15. { cf["compat"] = json!(c) } if ligado(filho(r, "embedTrueTypeFonts")) == Some(true) { cf["embute"] = json!(true) } if let Some(w) = filho(r, "writeProtection") { let g = |a: &str, b: &str| at(w, a).or(at(w, b)).map(|v| json!(v)).unwrap_or(Value::Null); let h = g("hashValue", "hash"); cf["gravacao"] = json!({"recomendado":matches!(at(w, "recommended"), Some("1" | "true" | "on"))}); if !h.is_null() { cf["gravacao"]["hash"] = h; cf["gravacao"]["sal"] = g("saltValue", "salt"); cf["gravacao"]["voltas"] = json!(at(w, "spinCount").or(at(w, "cryptSpinCount")).and_then(|v| v.parse::<u32>().ok())); cf["gravacao"]["alg"] = g("algorithmName", "cryptAlgorithmSid") } } if let Some(i) = filho(r, "attachedTemplate").and_then(|q| at(q, "id")) { if let Some(a) = rels(&p, "word/settings.xml").get(i) { cf["modelo"] = json!(a.0.trim_start_matches("file:///").replace("%20", " ")) } } if filho(r, "linkStyles").is_some() { cf["estilosAuto"] = json!(true) } } for (k, t) in [("espelho", "mirrorMargins"), ("medTopo", "gutterAtTop"), ("hif", "autoHyphenation"), ("hifMai", "doNotHyphenateCaps")] { if ligado(filho(r, t)) == Some(true) { cf[k] = json!(true) } } for (k, t, d) in [("hifMax", "consecutiveHyphenLimit", 1.), ("hifZona", "hyphenationZone", 20.)] { if let Some(v) = filho(r, t).and_then(|x| atn(x, "val")) { cf[k] = json!(v / d) } }
        if ligado(filho(r, "bookFoldPrinting")) == Some(true) { cf["folha"] = json!("livro") } else if ligado(filho(r, "printTwoOnOne")) == Some(true) { cf["folha"] = json!("duas") } if nt.as_object().is_some_and(|o| o.is_empty()) { ler_props_notas(r, &mut nt); } if let Some(k) = separador_de(parte("footnotes")) { nt["sep"] = k } if nt.as_object().is_some_and(|o| !o.is_empty()) { cf["notas"] = nt } if let Some(e) = ler_estilo_cit(&p) { cf["citas"] = json!(e) } m["attrs"]["conf"] = cf; }
    if let Some(c) = parte("comments").and_then(|t| xml(t).ok()) {
        let ex: HashMap<String, (Option<String>, bool)> = parte("commentsExtended").and_then(|t| xml(t).ok()).map(|e| filhos(e.root_element(), "commentEx").filter_map(|x| Some((at(x, "paraId")?.to_owned(), (at(x, "paraIdParent").map(str::to_owned), at(x, "done") == Some("1"))))).collect()).unwrap_or_default();
        let cs: Vec<No> = filhos(c.root_element(), "comment").collect(); let pid = |x: No| filhos(x, "p").last().and_then(|p| at(p, "paraId")).map(str::to_owned);
        let por: HashMap<String, i64> = cs.iter().filter_map(|x| Some((pid(*x)?, at(*x, "id")?.parse().ok()?))).collect();
        m["attrs"]["comentarios"] = json!(cs.iter().map(|x| { let e = pid(*x).and_then(|i| ex.get(&i)); json!({"id":atn(*x,"id").unwrap_or(0.) as i64,"autor":at(*x,"author").unwrap_or(""),"data":at(*x,"date").unwrap_or("").trim_end_matches('Z'),"texto":filhos(*x,"p").map(texto_no).collect::<Vec<_>>().join("\n"),"resolvido":e.is_some_and(|e| e.1),"pai":e.and_then(|e| e.0.as_ref()).and_then(|p| por.get(p))}) }).collect::<Vec<_>>()); if let Some(s) = parte("settings").and_then(|t| xml(t).ok()) { ler_tarefas(s.root_element(), &mut m) }
    }
    if !subs_lidos.is_empty() { m["attrs"]["subs"] = Value::Object(subs_lidos) }
    props::ler(&|k| texto_de(&p, k).map(|x| x.to_string()), &mut m["attrs"]["props"]);
    // Indicador que fecha em outro parágrafo: o começo passa a ser de trecho.
    { let mut fins = vec![]; fn vai(v: &mut Value, f: &mut dyn FnMut(&mut Value)) { if v["type"] == "indicador" { f(&mut v["attrs"]) } for x in v["content"].as_array_mut().into_iter().flatten() { vai(x, f) } } vai(&mut m, &mut |a| if a["x"] == "fim" { fins.push(a["nome"].clone()) }); if !fins.is_empty() { vai(&mut m, &mut |a| if a["x"].is_null() && fins.contains(&a["nome"]) { a["x"] = json!("ini") }) } }
    if let Some(o) = l.est.as_object_mut() { for e in o.values_mut() { if let Some(x) = e.as_object_mut() { x.remove("num"); } } }
    if let Some(s) = parte("styles").and_then(|t| xml(t).ok()) { let mut o = Map::new(); for e in filhos(s.root_element(), "style").filter(|s| at(*s, "type") == Some("numbering") && at(*s, "customStyle") == Some("1")) { let nm = filho(e, "name").and_then(|x| at(x, "val")).unwrap_or(""); if let Some(d) = desc(e, "numId").and_then(|x| at(x, "val")).and_then(|i| l.defs.get(i)) { if !nm.is_empty() { o.insert(nm.into(), d.clone()); } } } if !o.is_empty() { m["attrs"]["listas"] = Value::Object(o) } }
    controles::ler_partes(&p, &mut m["attrs"]["conf"]);
    m["attrs"]["fontes"] = json!(ler_fontes(&p)); m["attrs"]["estilos"] = l.est.take();
    Ok(m)
}
fn texto_no(x: No) -> String { x.descendants().filter(|n| n.is_element()).map(|n| match n.tag_name().name() { "t" => n.text().unwrap_or(""), "tab" => "\t", "br" => "\n", _ => "" }).collect() }
/// Traço acima das notas quando não é o padrão.
fn separador_de(tx: Option<&str>) -> Option<Value> { let d = xml(tx?).ok()?; let s = filhos(d.root_element(), "footnote").find(|x| at(*x, "type") == Some("separator"))?; if desc(s, "separator").is_some() { None } else if desc(s, "continuationSeparator").is_some() { Some(json!("inteira")) } else { let x = texto_no(s); Some(if x.trim().is_empty() { json!("nada") } else { json!({"t":x}) }) } }
/// "STYLEREF 1" + separador + "SEQ \\s" viram uma legenda só, com o número do capítulo dentro.
fn junta_cap(v: Vec<Value>) -> Vec<Value> {
    let mut o: Vec<Value> = vec![]; let tp = |k: &Value| if t(k, "type") == "campo" { t(&k["attrs"], "tipo").to_owned() } else { String::new() };
    for mut k in v { if tp(&k) == "seq" { let cap = b(&k["attrs"], "cap"); if let Some(a) = k["attrs"].as_object_mut() { a.remove("cap"); } if cap && o.len() >= 2 && tp(&o[o.len() - 2]) == "capitulo" && t(&o[o.len() - 1], "type") == "text" { let sep = t(&o[o.len() - 1], "text").to_owned(); let c = o[o.len() - 2]["attrs"].clone(); o.truncate(o.len() - 2); k["attrs"]["x"] = json!({"nv":c["n"],"c":c["rotulo"],"sep":sep}); } } o.push(k) }
    for k in o.iter_mut() { if tp(k) == "capitulo" { let mut x = json!({"type":"text","text":if t(&k["attrs"], "rotulo").is_empty() { "0" } else { t(&k["attrs"], "rotulo") }}); if k["marks"].is_array() { x["marks"] = k["marks"].clone() } *k = x } } o
}
fn ler_notas(tx: Option<&str>, un: &str) -> HashMap<String, String> {
    let Some(d) = tx.and_then(|t| xml(t).ok()) else { return HashMap::new() };
    filhos(d.root_element(), un).filter(|x| at(*x, "type").is_none()).filter_map(|x| Some((at(x, "id")?.to_owned(), filhos(x, "p").map(texto_no).collect::<Vec<_>>().join("\n").trim().to_owned()))).collect()
}
/// Número inicial de cada lista, quando não é 1.
fn ler_inis(tx: Option<&str>) -> HashMap<String, i64> {
    let Some(d) = tx.and_then(|t| xml(t).ok()) else { return HashMap::new() }; let r = d.root_element();
    let ini = |l: Option<No>, k: &str| l.and_then(|l| filho(l, k)).and_then(|x| atn(x, "val")).map(|v| v as i64); let zero = |v: No| at(v, "ilvl") == Some("0");
    let ab: HashMap<&str, i64> = filhos(r, "abstractNum").filter_map(|a| Some((at(a, "abstractNumId")?, ini(filhos(a, "lvl").find(|l| zero(*l)), "start")?))).collect();
    filhos(r, "num").filter_map(|x| { let i = ini(filhos(x, "lvlOverride").find(|l| zero(*l)), "startOverride").or_else(|| ab.get(at(filho(x, "abstractNumId")?, "val")?).copied())?; if i > 1 { Some((at(x, "numId")?.to_owned(), i)) } else { None } }).collect()
}
/// Listas que fogem dos formatos prontos: guarda a definição completa dos níveis.
fn ler_defs(p: &Partes, tx: Option<&str>) -> HashMap<String, Value> {
    let Some(d) = tx.and_then(|t| xml(t).ok()) else { return HashMap::new() }; let r = d.root_element(); let rl = rels(p, "word/numbering.xml");
    let pics: HashMap<&str, String> = filhos(r, "numPicBullet").filter_map(|x| Some((at(x, "numPicBulletId")?, { let a = &rl.get(at(desc(x, "imagedata")?, "id")?)?.0; para_uri(a, p.get(a)?)? }))).collect();
    let ab: HashMap<&str, Value> = filhos(r, "abstractNum").filter_map(|a| {
        let ns: Vec<No> = filhos(a, "lvl").collect(); let mut igual = true; let mut o: Vec<Value> = vec![]; let curto = nums_de(a);
        for (i, l) in ns.iter().enumerate().take(9) {
            let v = |k| filho(*l, k).and_then(|x| at(x, "val")); let f = v("numFmt").unwrap_or("decimal"); let mut tx = v("lvlText").unwrap_or("").to_owned(); let mut c = filho(*l, "rPr").map(ler_rpr).unwrap_or_default(); let ind = filho(*l, "pPr").and_then(|p| filho(p, "ind")); let g = |k: &str| ind.and_then(|x| atn(x, k)).map(|v| v / 20.);
            let re = g("left").or(g("start")).unwrap_or(0.); let de = g("hanging").or(g("firstLine").map(|v| -v)).unwrap_or(0.);
            if f == "bullet" { let fam = c.get("fonte").and_then(Value::as_str).unwrap_or("").to_owned(); if let Some(s) = simbolo(&fam, &tx) { tx = s.into(); c.remove("fonte"); } else if fam == "Segoe UI Symbol" { c.remove("fonte"); } } if c.get("fonte").and_then(Value::as_str).is_some_and(|f| f.starts_with('@')) { c.remove("fonte"); }
            let (pf, pt) = nivel_def(curto.first().map(String::as_str).unwrap_or("numero"), i); if pf != f || (pt != tx && !(f == "bullet" && ["•", "◦", "▪"].contains(&tx.as_str()) && curto[0] == "marcador")) || !c.is_empty() || (re - 36. * (i as f64 + 1.)).abs() > 0.6 || (de - 18.).abs() > 0.6 || v("suff").is_some() || v("lvlPicBulletId").is_some() || v("lvlJc").is_some_and(|j| !matches!(j, "left" | "start")) { igual = false }
            let mut n = json!({"f":f,"t":tx,"re":re,"de":de}); if !c.is_empty() { n["c"] = Value::Object(c) } if let Some(s) = v("suff").filter(|s| *s != "tab") { n["suf"] = json!(if s == "space" { "espaco" } else { "nada" }) } match v("lvlJc") { Some("center") => n["al"] = json!("centro"), Some("right" | "end") => n["al"] = json!("dir"), _ => {} } if let Some(i) = v("start").and_then(|x| x.parse::<i64>().ok()).filter(|x| *x != 1) { n["ini"] = json!(i) } if let Some(i) = v("lvlPicBulletId").and_then(|i| pics.get(i)) { n["img"] = json!(i) }
            o.push(n)
        }
        if igual || o.is_empty() { None } else { Some((at(a, "abstractNumId")?, json!(o))) }
    }).collect();
    filhos(r, "num").filter_map(|x| Some((at(x, "numId")?.to_owned(), ab.get(at(filho(x, "abstractNumId")?, "val")?)?.clone()))).collect()
}
/// Símbolos das fontes Symbol e Wingdings mais usados pelo Word em marcadores.
fn simbolo(fam: &str, tx: &str) -> Option<&'static str> {
    Some(match (fam, tx) { ("Symbol" | "", "\u{f0b7}" | "·") => "•", ("Courier New", "o") => "◦", ("Wingdings", "\u{f0a7}" | "§") => "▪", ("Wingdings", "\u{f0d8}") => "➤", ("Wingdings", "\u{f0fc}") => "✓", ("Wingdings", "\u{f076}") => "❖", ("Wingdings", "\u{f0a8}" | "\u{f06f}") => "☐", ("Symbol", "\u{f0a8}") => "♦", (_, "\u{f0b7}") => "•", (_, "\u{f0a7}") => "▪", (_, "\u{f0d8}") => "➤", _ => return None })
}
fn ler_nums(tx: Option<&str>) -> HashMap<String, Vec<String>> {
    let Some(d) = tx.and_then(|t| xml(t).ok()) else { return HashMap::new() }; let r = d.root_element();
    let ab: HashMap<&str, Vec<String>> = filhos(r, "abstractNum").filter_map(|a| Some((at(a, "abstractNumId")?, nums_de(a)))).collect();
    filhos(r, "num").filter_map(|x| { let mut v = ab.get(at(filho(x, "abstractNumId")?, "val")?)?.clone(); if v.get(1).is_some_and(|z| z == "multi") { v[0] = "multi".into() } Some((at(x, "numId")?.to_owned(), v)) }).collect()
}
/// Formato pronto mais parecido de cada nível.
fn nums_de(a: No) -> Vec<String> {
    filhos(a, "lvl").map(|l| {
        let v = |k| filho(l, k).and_then(|x| at(x, "val")).unwrap_or(""); let (f, tx) = (v("numFmt"), v("lvlText"));
        match f { "bullet" => match tx { "–" | "-" | "—" => "traco", "☐" | "\u{f0a8}" | "\u{f06f}" | "□" => "check", "➤" | "\u{f0d8}" => "seta", _ => "marcador" }, "lowerLetter" => if tx.ends_with('.') { "numero" } else { "letra" }, "upperLetter" => "letraM", "upperRoman" => "romano", "lowerRoman" => "numero", "none" => "", _ if tx.matches('%').count() > 1 => "multi", _ if tx.ends_with(')') => "parenteses", _ => "numero" }.to_owned()
    }).collect()
}
fn ler_rpr(x: No) -> Map<String, Value> {
    let mut m = Map::new();
    for e in x.children().filter(|c| c.is_element()) {
        let v = at(e, "val"); let mut p = |k: &str, v: Value| { m.insert(k.into(), v); };
        match e.tag_name().name() {
            "rFonts" => if let Some(f) = at(e, "ascii").or(at(e, "hAnsi")) { p("fonte", json!(f)) } else if let Some(f) = at(e, "asciiTheme") { p("fonte", json!(if f.starts_with("major") { "@maior" } else { "@menor" })) },
            "b" => p("neg", json!(ligado(Some(e)))), "i" => p("ita", json!(ligado(Some(e)))), "caps" => p("maiusc", json!(ligado(Some(e)))), "smallCaps" => p("versal", json!(ligado(Some(e)))), "strike" => p("tac", json!(ligado(Some(e)))), "dstrike" => p("dtac", json!(ligado(Some(e)))), "vanish" => p("oculto", json!(ligado(Some(e)))), "noProof" => p("idioma", json!("")), "lang" => if let Some(l) = v { p("idioma", json!(l)) }, "rStyle" => if let Some(l) = v { p("estc", json!(l)) },
            "w" => if let Some(s) = v.and_then(|v| v.parse::<f64>().ok()).filter(|s| *s != 100.) { p("escala", json!(s)) }, "kern" => if let Some(s) = v.and_then(|v| v.parse::<f64>().ok()) { p("kern", json!(s / 2.)) }, "position" => if let Some(s) = v.and_then(|v| v.parse::<f64>().ok()).filter(|s| *s != 0.) { p("posi", json!(s / 2.)) }, "bdr" => { let b = ler_borda(e); if b["e"] != "nenhuma" { p("bordac", b) } }
            k @ ("outline" | "emboss" | "imprint") => { let k = match k { "outline" => "contc", "emboss" => "rel", _ => "baixo" }; if ligado(Some(e)) == Some(true) { let o = m.entry("efe").or_insert_with(|| json!({})); o[k] = json!(true) } } "shadow" if e.tag_name().namespace().is_some_and(|n| n.contains("wordprocessingml/2006") || n.contains("ooxml/wordprocessingml")) => if ligado(Some(e)) == Some(true) { let o = m.entry("efe").or_insert_with(|| json!({})); o["sombc"] = json!(true) },
            "glow" | "shadow" | "reflection" | "textOutline" | "textFill" | "ligatures" | "numForm" | "numSpacing" | "stylisticSets" | "cntxtAlts" => ler_w14(e, &mut m),
            "color" => if let Some(c) = v.filter(|c| c.len() == 6) { p("cor", json!(format!("#{c}"))) }, "sz" => if let Some(s) = v.and_then(|v| v.parse::<f64>().ok()) { p("tam", json!(s / 2.)) },
            "u" => { p("sub", json!(SUBS.iter().find(|s| Some(**s) == v).unwrap_or(&"single"))); if let Some(c) = at(e, "color").filter(|c| c.len() == 6) { p("subcor", json!(format!("#{c}"))) } }
            "highlight" => if let Some(c) = v.and_then(|c| REALCES.iter().find(|r| r.0 == c)) { p("realce", json!(format!("#{}", c.1))) },
            "shd" => if let Some(f) = at(e, "fill").filter(|c| c.len() == 6) { p("realce", json!(format!("#{f}"))) },
            "spacing" => if let Some(s) = v.and_then(|v| v.parse::<f64>().ok()) { p("esp", json!(s / 20.)) }, "vertAlign" => match v { Some("superscript") => p("pos", json!("sobr")), Some("subscript") => p("pos", json!("subs")), _ => {} },
            _ => {}
        }
    }
    m
}
/// Formatação lida do arquivo como marcas do editor.
fn para_marcas(c: &Map<String, Value>, link: bool, sc: Option<Value>) -> Vec<Value> { let mut m = vec![]; for (k, x) in c { m.push(match k.as_str() { "estc" => json!({"type":k,"attrs":{"id":x}}), "idioma" => json!({"type":k,"attrs":{"l":x}}), "dtac" | "oculto" => if x == true { json!({"type":k}) } else { continue }, "escala" | "posi" | "kern" => json!({"type":k,"attrs":{"v":x}}), "efe" | "ot" => json!({"type":k,"attrs":{"o":x}}), "bordac" => json!({"type":k,"attrs":x}), "sub" if !link && x != "none" => json!({"type":"sub","attrs":{"t":x,"c":sc.clone()}}), "neg" | "ita" => json!({"type":k,"attrs":{"v":x}}), "sub" if x == "none" || link => continue, "cor" if link => continue, "sub" => json!({"type":"sub","attrs":{"t":x}}), "tac" | "versal" | "maiusc" => if x == true { json!({"type":k}) } else { continue }, "pos" => json!({"type":x}), "fonte" => json!({"type":k,"attrs":{"f":x}}), "tam" | "esp" => json!({"type":k,"attrs":{"v":x}}), _ => json!({"type":k,"attrs":{"c":x}}) }) } m }
/// Campo com outros campos dentro da instrução: `IF { MERGEFIELD X } = …`.
fn fld(i: &str, rp: &str, res: Option<&str>) -> String {
    let ch = |t: &str| format!("<w:r>{rp}<w:fldChar w:fldCharType=\"{t}\"/></w:r>"); let tx = |s: &str| if s.is_empty() { String::new() } else { format!("<w:r>{rp}<w:instrText xml:space=\"preserve\">{}</w:instrText></w:r>", esc(s)) }; let mut x = ch("begin"); let mut s = i;
    while let Some(a) = s.find('{') { let mut f = 0; let Some(b) = s[a..].char_indices().find_map(|(k, c)| { if c == '{' { f += 1 } else if c == '}' { f -= 1; if f == 0 { return Some(a + k) } } None }) else { break }; x += &tx(&s[..a]); x += &fld(&s[a + 1..b], rp, None); s = &s[b + 1..] }
    x += &tx(s); if let Some(r) = res { x += &ch("separate"); x += &format!("<w:r>{rp}<w:t xml:space=\"preserve\">{}</w:t></w:r>", esc(r)) } x + &ch("end")
}
/// Proteção do documento (edição restrita). Sem senha, vale só como aviso, igual ao Word.
fn protecao_xml(p: &Value) -> String {
    let m = t(p, "modo"); let fm = p["fmt"] == true; let m = if ["readOnly", "comments", "trackedChanges", "forms"].contains(&m) { m } else if fm { "none" } else { return String::new() }; let mut x = format!("<w:documentProtection w:edit=\"{m}\"{} w:enforcement=\"1\"", if fm { " w:formatting=\"1\"" } else { "" });
    if !t(p, "hash").is_empty() { let vo = p["voltas"].as_u64().unwrap_or(100_000); x += &match t(p, "alg") { "" | "SHA-512" => format!(" w:cryptProviderType=\"rsaAES\" w:cryptAlgorithmClass=\"hash\" w:cryptAlgorithmType=\"typeAny\" w:cryptAlgorithmSid=\"14\" w:cryptSpinCount=\"{vo}\" w:hash=\"{}\" w:salt=\"{}\"", esc(t(p, "hash")), esc(t(p, "sal"))), sid => format!(" w:cryptProviderType=\"rsaAES\" w:cryptAlgorithmClass=\"hash\" w:cryptAlgorithmType=\"typeAny\" w:cryptAlgorithmSid=\"{}\" w:cryptSpinCount=\"{vo}\" w:hash=\"{}\" w:salt=\"{}\"", esc(sid), esc(t(p, "hash")), esc(t(p, "sal"))) } } x + "/>"
}
fn ler_ppr(x: No) -> Map<String, Value> {
    let mut m = Map::new(); let mut p = |k: &str, v: Value| { m.insert(k.into(), v); }; let g = |e: No, k: &str| atn(e, k).map(|v| v / 20.);
    for e in x.children().filter(|c| c.is_element()) {
        match e.tag_name().name() {
            "keepNext" => p("manter", json!(ligado(Some(e)))), "keepLines" => p("juntas", json!(ligado(Some(e)))), "tabs" => { let v: Vec<Value> = filhos(e, "tab").filter(|q| at(*q, "val") != Some("clear")).filter_map(|q| Some(json!({"p":g(q, "pos")?,"al":match at(q, "val") { Some("center") => "centro", Some("right" | "end") => "dir", Some("decimal") => "dec", Some("bar") => "barra", _ => "esq" },"ld":match at(q, "leader") { Some("dot" | "middleDot") => json!("pontos"), Some("hyphen") => json!("traco"), Some("underscore" | "heavy") => json!("linha"), _ => Value::Null }}))).collect(); if !v.is_empty() { p("tabs", json!(v)) } } "pageBreakBefore" => p("quebraAntes", json!(ligado(Some(e)))),
            "widowControl" => p("viuvas", json!(ligado(Some(e)))), "suppressLineNumbers" => p("semNum", json!(ligado(Some(e)))), "suppressAutoHyphens" => p("semHif", json!(ligado(Some(e)))), "contextualSpacing" => p("contexto", json!(ligado(Some(e)))), "collapsed" => p("recolhido", json!(ligado(Some(e)))), "outlineLvl" => if let Some(v) = atn(e, "val") { p("topico", json!(if v > 8. { 0. } else { v + 1. })) },
            "spacing" => { if let Some(v) = g(e, "before") { p("antes", json!(v)) } if let Some(v) = g(e, "after") { p("depois", json!(v)) } if let (Some(v), None | Some("auto")) = (atn(e, "line"), at(e, "lineRule")) { p("linha", json!((v / 240. * 100.).round() / 100.)) } if let (Some(v), Some("exact")) = (g(e, "line"), at(e, "lineRule")) { p("exata", json!(v)) } if let (Some(v), Some("atLeast")) = (g(e, "line"), at(e, "lineRule")) { p("minima", json!(v)) } }
            "ind" => { if let Some(v) = g(e, "left").or(g(e, "start")) { p("recE", json!(v)) } if let Some(v) = g(e, "right").or(g(e, "end")) { p("recD", json!(v)) } if let Some(v) = g(e, "hanging").map(|v| -v).or(g(e, "firstLine")) { p("rec1", json!(v)) } }
            "jc" => p("alin", json!(match at(e, "val").unwrap_or("") { "center" => "centro", "right" | "end" => "dir", "both" => "just", "distribute" => "distr", _ => "esq" })),
            "shd" => { if let Some(f) = at(e, "fill").filter(|c| c.len() == 6) { p("fundo", json!(format!("#{f}"))) } if let Some(t) = at(e, "val").filter(|t| !matches!(*t, "clear" | "nil")) { p("padrao", json!({"t":t,"c":at(e, "color").filter(|c| c.len() == 6).map(|c| format!("#{c}")).unwrap_or("#000000".into())})) } }
            "pBdr" => { let l: String = [("top", "cima"), ("left", "esq"), ("bottom", "baixo"), ("right", "dir")].iter().filter(|(k, _)| filho(e, k).is_some_and(|b| !matches!(at(b, "val"), Some("nil" | "none")))).map(|x| x.1).collect();
                // Borda simples de meio ponto a 0,75 pt, automática, é a dos botões prontos; o resto guarda lado a lado.
                let sim = e.children().filter(|b| b.is_element()).all(|b| matches!(at(b, "val"), Some("nil" | "none")) || (at(b, "val") == Some("single") && matches!(at(b, "color"), None | Some("auto")) && atn(b, "sz").unwrap_or(4.) <= 6. && !matches!(b.tag_name().name(), "between" | "bar")));
                if !sim { let mut o = Map::new(); for (k, n) in [("top", "cima"), ("left", "esq"), ("bottom", "baixo"), ("right", "dir"), ("between", "entre"), ("bar", "barra")] { if let Some(b) = filho(e, k) { let b = ler_borda(b); if b["e"] != "nenhuma" { o.insert(n.into(), b); } } } p("bordas", Value::Object(o)); continue }
                p("borda", json!(if l == "cimaesqbaixodir" { "caixa" } else if l.is_empty() { "nenhuma" } else { &l })) }
            _ => {}
        }
    }
    m
}
/// Estilo de caractere vinculado -> estilo de parágrafo dono dele.
fn vinculos(tx: Option<&str>) -> HashMap<String, String> { let Some(d) = tx.and_then(|t| xml(t).ok()) else { return HashMap::new() }; let r = d.root_element(); let pars: Vec<&str> = filhos(r, "style").filter(|s| at(*s, "type") == Some("paragraph")).filter_map(|s| at(s, "styleId")).collect(); filhos(r, "style").filter(|s| at(*s, "type") == Some("character")).filter_map(|s| { let l = filho(s, "link").and_then(|x| at(x, "val"))?; pars.contains(&l).then(|| (at(s, "styleId").unwrap_or("").to_owned(), l.to_owned())) }).collect() }
fn ler_estilos(tx: Option<&str>) -> Result<Value> {
    let Some(tx) = tx else { return Ok(padrao()) }; let d = xml(tx)?; let r = d.root_element(); let mut o = Map::new();
    let base = filho(r, "docDefaults"); let bc = base.and_then(|b| desc(b, "rPr")).map(ler_rpr).unwrap_or_default(); let bp = base.and_then(|b| desc(b, "pPr")).map(ler_ppr).unwrap_or_default();
    for s in filhos(r, "style").filter(|s| at(*s, "type") == Some("paragraph")) {
        let Some(id) = at(s, "styleId") else { continue }; let v = |k| filho(s, k).and_then(|x| at(x, "val")); let nome = v("name").unwrap_or(id); let nl = nome.to_lowercase();
        if nl.starts_with("toc ") { continue }
        let normal = at(s, "default") == Some("1"); let pp = filho(s, "pPr"); let (mut c, mut p) = (filho(s, "rPr").map(ler_rpr).unwrap_or_default(), pp.map(ler_ppr).unwrap_or_default());
        if normal { let mut c0 = bc.clone(); c0.extend(c); c = c0; let mut p0 = bp.clone(); p0.extend(p); p = p0; c.entry("fonte").or_insert(json!("Times New Roman")); c.entry("tam").or_insert(json!(10)); }
        for f in [c.get_mut("fonte")].into_iter().flatten() { if f == "@maior" { *f = json!("Calibri Light") } else if f == "@menor" { *f = json!("Calibri") } }
        p.remove("topico"); let niv = pp.and_then(|p| filho(p, "outlineLvl")).and_then(|x| atn(x, "val")).map(|v| v as u64 + 1).filter(|v| *v < 10).or_else(|| nl.strip_prefix("heading ").and_then(|x| x.parse().ok()));
        let pt = match nl.as_str() { "title" => "Título".into(), "subtitle" => "Subtítulo".into(), "quote" => "Citação".into(), "intense quote" => "Citação Intensa".into(), "caption" => "Legenda".into(), "header" => "Cabeçalho".into(), "footer" => "Rodapé".into(), "no spacing" => "Sem Espaçamento".into(), "list paragraph" => "Parágrafo da Lista".into(), x if x.starts_with("heading ") => format!("Título {}", &x[8..]), _ => nome.to_owned() };
        let mut novo = json!({"nome":pt,"base":if normal {None} else {Some(v("basedOn").unwrap_or("Normal"))},"prox":v("next"),"niv":niv,"c":c,"p":p}); ler_modos(s, &mut novo); novo["vinc"] = json!(filho(s, "link").is_some());
        if let Some(np) = pp.and_then(|p| filho(p, "numPr")) { let g = |k| filho(np, k).and_then(|i| at(i, "val")); if let Some(i) = g("numId") { novo["num"] = json!([i, g("ilvl").unwrap_or("0")]) } }
        o.insert(if normal { "Normal".into() } else { id.to_owned() }, novo);
    }
    for s in filhos(r, "style").filter(|s| at(*s, "type") == Some("table") && at(*s, "default") != Some("1")) { if let Some(id) = at(s, "styleId").filter(|i| !o.contains_key(*i)) { o.insert(id.to_owned(), ler_estilo_tab(s)); } }
    for s in filhos(r, "style").filter(|s| at(*s, "type") == Some("character") && at(*s, "default") != Some("1")) { let Some(id) = at(s, "styleId") else { continue }; if matches!(id, "Hyperlink" | "TextodoEspaoReservado") || o.contains_key(id) || filho(s, "link").and_then(|x| at(x, "val")).is_some_and(|l| o.contains_key(l)) { continue } let mut c = filho(s, "rPr").map(ler_rpr).unwrap_or_default(); c.remove("estc"); if c.get("fonte").and_then(Value::as_str).is_some_and(|f| f.starts_with('@')) { c.remove("fonte"); } let nm = filho(s, "name").and_then(|x| at(x, "val")).unwrap_or(id); let mut novo = json!({"tipo":"car","nome":NOMES_CAR.iter().find(|z| z.1.eq_ignore_ascii_case(nm)).map(|z| z.0).unwrap_or(nm),"c":c}); if let Some(b) = filho(s, "basedOn").and_then(|x| at(x, "val")).filter(|b| o.get(*b).is_some_and(|z| z["tipo"] == "car")) { novo["base"] = json!(b) } ler_modos(s, &mut novo); o.insert(id.to_owned(), novo); }
    let nid = filhos(r, "style").find(|s| at(*s, "type") == Some("paragraph") && at(*s, "default") == Some("1")).and_then(|s| at(s, "styleId")).unwrap_or("Normal").to_owned();
    if nid != "Normal" { for e in o.values_mut() { for k in ["base", "prox"] { if e[k] == nid.as_str() { e[k] = json!("Normal") } } } }
    // Completa com os estilos da casa que faltarem (títulos só se não houver equivalente).
    for (k, e) in padrao().as_object().into_iter().flatten() { let tem = o.values().any(|x| x["nome"] == e["nome"]) || o.contains_key(k); if !tem { o.insert(k.clone(), e.clone()); } }
    Ok(Value::Object(o))
}
impl Le<'_> {
    fn blocos(&mut self, x: No) -> Vec<Value> { let mut v: Vec<Value> = x.children().filter(|c| c.is_element()).flat_map(|c| self.bloco(c)).collect(); if let Some((_, l)) = self.capit.take() { v.push(json!({"type":"paragraph","attrs":{"estilo":"Normal"},"content":l})) } v }
    fn bloco(&mut self, c: No) -> Vec<Value> {
        self.saltos += 1; if self.saltos > 4_000_000 { return vec![] }
        match c.tag_name().name() {
            "p" if filhos(c, "subDoc").next().is_some() => {
                let Some(cam) = filhos(c, "subDoc").next().and_then(|q| at(q, "id")).and_then(|i| self.rels.get(i)).map(|r| super::imagem::caminho_de(&r.0)) else { return vec![] };
                let k = format!("s{}", self.subs.len() + 1); let nome = cam.rsplit(['/', '\\']).next().unwrap_or(&cam).to_owned(); self.subs.insert(k.clone(), json!({"cam":cam})); vec![json!({"type":"paragraph","attrs":{"estilo":"Normal","sub":k},"content":[{"type":"text","text":nome}]})]
            }
            "p" => {
                let estava = self.pular; let p = self.par(c); let mut v = vec![]; let ex = std::mem::take(&mut self.extra);
                // Sumário vindo de campo TOC: o conteúdo pronto é descartado e recriado.
                let sums: Vec<Value> = ex.iter().filter(|e| t(e, "type") == "sumario").cloned().collect(); let tem = !sums.is_empty(); v.extend(sums);
                if !(estava || tem || p.is_null()) { v.push(p) }
                v.extend(ex.into_iter().filter(|e| t(e, "type") != "sumario")); v
            }
            "tbl" => vec![self.tabela(c)],
            "sdt" => {
                let tag = filho(c, "sdtPr").and_then(|p| filho(p, "tag")).and_then(|x| at(x, "val")).filter(|v| v.starts_with("so-sumario;")).unwrap_or(""); let toc = !tag.is_empty() || desc(c, "docPartGallery").is_some_and(|g| at(g, "val") == Some("Table of Contents")); let bib = desc(c, "docPartGallery").is_some_and(|g| at(g, "val") == Some("Bibliographies")); let Some(k) = filho(c, "sdtContent") else { return vec![] };
                if toc { let i: String = c.descendants().filter(|n| n.tag_name().name() == "instrText").filter_map(|n| n.text()).collect(); let ps: Vec<No> = filhos(k, "p").collect();
                    let tit = ps.first().filter(|p| desc(**p, "instrText").is_none()).map(|p| texto_no(*p)).unwrap_or_default(); let mut s = sum(&i, &tit); let g: Vec<&str> = tag.split(';').collect(); for (k, q) in [(2, "forma"), (3, "lider")] { if let Some(v) = g.get(k).filter(|v| !v.is_empty()) { s["attrs"][q] = json!(v) } } return vec![s] }
                if bib { let tit = filho(k, "p").filter(|p| desc(*p, "instrText").is_none()).map(texto_no).unwrap_or_default(); return vec![json!({"type":"sumario","attrs":{"tipo":"bibliografia","titulo":tit,"niveis":1}})] }
                let _ = k; let Some(x) = controles::ler_pr(c, &self.dicas) else { return self.blocos(k) }; let id = c.id().get() as i64; let mut o = vec![];
                for (i, k) in controles::itens_de(c, &x).into_iter().enumerate() { let mut v = self.blocos(k); for q in &mut v { if q["attrs"].is_object() && t(q, "type") != "sumario" && !q["attrs"]["cc"].is_object() { q["attrs"]["cc"] = controles::com_id(&x, id, i) } } o.extend(v) } o
            }
            "ins" | "smartTag" | "customXml" => self.blocos(c),
            _ => vec![],
        }
    }
    fn par(&mut self, x: No) -> Value {
        let mut a = Map::new(); a.insert("estilo".into(), json!("Normal"));
        if let Some(p) = filho(x, "pPr") {
            a.extend(ler_ppr(p)); if filho(p, "rPr").is_some_and(|r| ligado(filho(r, "specVanish")) == Some(true)) { a.insert("separa".into(), json!(true)); }
            let au = |c: No| json!({"autor":at(c, "author").unwrap_or(""),"data":at(c, "date").unwrap_or("").trim_end_matches('Z')}); if let Some(r) = filho(p, "rPr") { for k in ["ins", "del"] { if let Some(c) = filho(r, k) { let mut q = au(c); q["t"] = json!(k); a.insert("quebra".into(), q); } } } if let Some(c) = filho(p, "pPrChange") { let mut q = au(c); let mut v = filho(c, "pPr").map(ler_ppr).unwrap_or_default(); v.insert("estilo".into(), json!(filho(c, "pPr").and_then(|x| filho(x, "pStyle")).and_then(|s| at(s, "val")).filter(|s| self.est[*s].is_object()).unwrap_or("Normal"))); q["ant"] = Value::Object(v); a.insert("altp".into(), q); }
            if let Some(s) = filho(p, "pStyle").and_then(|s| at(s, "val")) { if self.est[s].is_object() { a.insert("estilo".into(), json!(s)); } }
            // Sem numPr próprio, a lista vem do estilo (lista_de resolve).
            let np = filho(p, "numPr"); let g = |k: &str| np.and_then(|n| filho(n, k)).and_then(|i| at(i, "val")).map(str::to_string);
            let nv = g("ilvl").and_then(|x| x.parse().ok()).unwrap_or(0usize).min(8);
            if let Some(id) = g("numId").as_deref() { let base = json!({"estilo":a["estilo"]}); if id == "0" { if lista_de(&self.est, &base).is_some() { a.insert("lista".into(), json!(false)); } } else if let Some(l) = self.lista_num(id, nv) { let (re, r1) = recuo_lista(&l, nv); a.insert("lista".into(), l); a.insert("nivel".into(), json!(nv)); let igual = |k: &str, v: f64| a.get(k).and_then(Value::as_f64).is_none_or(|x| (x - v).abs() < 0.6); let (ie, i1) = (igual("recE", re), igual("rec1", r1)); if ie { a.remove("recE"); } if i1 { a.remove("rec1"); } } }
            if filho(p, "sectPr").is_some() && x.parent().is_some_and(|q| q.tag_name().name() == "body") { a.insert("secao".into(), json!(true)); }
        }
        let mut v = vec![]; self.inline(x, &json!([]), &mut v);
        // Letra capitular: no arquivo é um parágrafo só com a letra; aqui ela volta para o começo do texto.
        if let Some(q) = filho(x, "pPr").and_then(|p| filho(p, "framePr")).filter(|q| at(*q, "dropCap").is_some_and(|k| k == "drop" || k == "margin")) { self.capit = Some((json!({"l":atn(q, "lines").unwrap_or(3.).clamp(1., 10.) as i64,"d":atn(q, "hSpace").unwrap_or(0.) / 20.,"m":at(q, "dropCap") == Some("margin")}), v)); return Value::Null }
        if let Some((c, letra)) = self.capit.take() { a.insert("capit".into(), c); let mut w = letra; for r in &mut w { if let Some(m) = r["marks"].as_array_mut() { m.retain(|m| !matches!(t(m, "type"), "tam" | "posi")); if let Some(z) = v.iter().find(|k| t(k, "type") == "text").and_then(|k| lista(&k["marks"]).iter().find(|m| t(m, "type") == "tam")) { m.push(z.clone()) } } } w.extend(v); v = w }
        let mut o = json!({"type":"paragraph","attrs":a}); if !v.is_empty() { o["content"] = json!(junta(junta_cap(v))) } o
    }
    /// Lista do modelo a partir do numId do arquivo.
    fn lista_num(&self, id: &str, nv: usize) -> Option<Value> {
        let mut l = json!({"id":id.parse::<i64>().unwrap_or(1)}); if let Some(i) = self.inis.get(id) { l["ini"] = json!(i) }
        if let Some(d) = self.defs.get(id) { l["fmt"] = json!("def"); l["n"] = d.clone(); return Some(l) }
        let f = self.nums.get(id).and_then(|v| v.get(nv).or(v.first())).filter(|f| !f.is_empty())?; let f0 = self.nums[id].first().cloned().unwrap_or_default();
        l["fmt"] = json!(if nv > 0 && ["numero", "parenteses", "multi", "marcador"].contains(&f0.as_str()) { f0 } else { f.clone() }); Some(l)
    }
    fn marcas(&self, m: &Value) -> Value { let mut v = lista(m).to_vec(); for c in &self.coms { v.push(json!({"type":"com","attrs":{"id":c}})) } if !self.perms.is_empty() { v.push(json!({"type":"livre"})) } json!(v) }
    fn inline(&mut self, x: No, ms: &Value, v: &mut Vec<Value>) {
        for c in x.children().filter(|c| c.is_element()) {
            let com = |k: Value| { let mut l = lista(ms).to_vec(); l.push(k); json!(l) }; let au = || json!({"autor":at(c, "author").unwrap_or(""),"data":at(c, "date").unwrap_or("").trim_end_matches('Z')});
            match c.tag_name().name() {
                "r" => self.run(c, ms, v),
                "hyperlink" => { let h = at(c, "id").and_then(|i| self.rels.get(i)).map(|r| r.0.clone()).or_else(|| at(c, "anchor").map(|a| format!("#{a}"))); match h.filter(|h| href_ok(h)) { Some(h) => self.inline(c, &com(json!({"type":"link","attrs":{"href":h}})), v), None => self.inline(c, ms, v) } }
                k @ ("ins" | "moveTo" | "del" | "moveFrom") => { let mut q = au(); if k.starts_with("move") { q["mov"] = json!(1) } self.inline(c, &com(json!({"type":if matches!(k, "ins" | "moveTo") { "ins" } else { "del" },"attrs":q})), v) }
                "smartTag" | "sdtContent" | "customXml" | "dir" | "bdo" => self.inline(c, ms, v), "sdt" => if let Some(k) = filho(c, "sdtContent") { match controles::ler_pr(c, &self.dicas).filter(|_| !lista(ms).iter().any(|m| t(m, "type") == "cc")) { Some(x) => { let id = c.id().get(); self.inline(k, &com(json!({"type":"cc","attrs":{"id":id,"x":x}})), v) } None => self.inline(k, ms, v) } },
                "fldSimple" => { let i = at(c, "instr").unwrap_or("").to_owned(); if self.pular { continue } match campo(&i, &texto_no(c)) { Some(k) => v.push(json!({"type":"campo","attrs":k,"marks":self.marcas(ms)})), None => self.inline(c, ms, v) } }
                "bookmarkStart" => if let Some(k) = at(c, "name").filter(|k| !k.starts_with('_') || k.starts_with("_Ref")) { v.push(json!({"type":"indicador","attrs":{"nome":k}})); if !k.starts_with('_') { self.marcas_ab.push((at(c, "id").unwrap_or("").into(), k.into())) } },
                "bookmarkEnd" => { let id = at(c, "id").unwrap_or(""); if let Some(i) = self.marcas_ab.iter().position(|x| x.0 == id) { let nome = self.marcas_ab.remove(i).1; if !v.last().is_some_and(|k| k["type"] == "indicador" && k["attrs"]["nome"] == nome.as_str()) { for k in v.iter_mut().filter(|k| k["type"] == "indicador" && k["attrs"]["nome"] == nome.as_str()) { k["attrs"]["x"] = json!("ini") } v.push(json!({"type":"indicador","attrs":{"nome":nome,"x":"fim"}})) } } }
                "permStart" => self.perms.push(at(c, "id").unwrap_or("").into()), "permEnd" => { let i = at(c, "id").unwrap_or("").to_owned(); self.perms.retain(|z| *z != i) }
                "commentRangeStart" => if let Some(i) = atn(c, "id") { self.coms.push(i as i64) }, "commentRangeEnd" => if let Some(i) = atn(c, "id") { self.coms.retain(|z| *z != i as i64) },
                "oMath" => { let so_texto = c.descendants().filter(|x| x.is_element()).all(|x| matches!(x.tag_name().name(), "oMath" | "r" | "t" | "rPr" | "rFonts" | "i" | "ctrlPr")); let bruto: String = c.descendants().filter(|x| x.has_tag_name((c.tag_name().namespace().unwrap_or(""), "t"))).filter_map(|x| x.text()).collect(); let lin = so_texto && bruto.contains(|k| "/^_√■▒".contains(k)); let tex = if lin { super::equacao::para_tex(&super::equacao::ler_linear(&bruto)) } else { super::equacao::de_omml(c) }; let ex = c.parent().is_some_and(|p| p.tag_name().name() == "oMathPara"); v.push(json!({"type":"equacao","attrs":{"tex":tex,"ex":if ex { json!(true) } else { Value::Null },"lin":if lin { json!(true) } else { Value::Null }}})) } "oMathPara" => self.inline(c, ms, v),
                _ => {}
            }
        }
    }
    fn run(&mut self, r: No, ms: &Value, v: &mut Vec<Value>) {
        let mut m = lista(ms).to_vec(); let del = m.iter().any(|k| t(k, "type") == "del");
        if let Some(p) = filho(r, "rPr") {
            let mut c = ler_rpr(p); if let Some(f) = c.get("fonte").and_then(Value::as_str) { if f.starts_with('@') { c.remove("fonte"); } }
            let link = m.iter().any(|k| t(k, "type") == "link") && filho(p, "rStyle").is_some(); let sc = c.remove("subcor"); if link || c.get("estc").and_then(Value::as_str).is_some_and(|e| !serve_car(&self.est[e])) { let v = c.remove("estc"); if let Some(p) = v.as_ref().and_then(Value::as_str).and_then(|e| self.vinc.get(e)).filter(|_| !link) { c.insert("estc".into(), json!(p)); } } if c.get("idioma").and_then(Value::as_str) == Some("pt-BR") { c.remove("idioma"); }
            m.extend(para_marcas(&c, link, sc)); if let Some(h) = filho(p, "rPrChange") { let mut v = filho(h, "rPr").map(ler_rpr).unwrap_or_default(); let sc = v.remove("subcor"); if v.get("fonte").and_then(Value::as_str).is_some_and(|f| f.starts_with('@')) { v.remove("fonte"); } if v.get("estc").and_then(Value::as_str).is_some_and(|e| !serve_car(&self.est[e])) { v.remove("estc"); } if v.get("idioma").and_then(Value::as_str) == Some("pt-BR") { v.remove("idioma"); } m.push(json!({"type":"fmt","attrs":{"autor":at(h, "author").unwrap_or(""),"data":at(h, "date").unwrap_or("").trim_end_matches('Z'),"ant":json!(para_marcas(&v, false, sc)).to_string()}})) }
        }
        let m = self.marcas(&json!(m));
        for c in r.descendants().filter(|c| c.is_element() && *c != r) {
            // Dentro de desenho só interessa a imagem; quem trata é o próprio "drawing".
            if c.ancestors().skip(1).take_while(|a| *a != r).any(|a| matches!(a.tag_name().name(), "drawing" | "pict" | "object" | "Fallback" | "rPr")) { continue }
            let nome = c.tag_name().name();
            if nome == "fldChar" { match at(c, "fldCharType") { Some("begin") => self.campo.push(Campo { instr: String::new(), res: false, saiu: false, ff: controles::ler_ff(c) }),
                Some("separate") => { if let Some(f) = self.campo.last_mut() { f.res = true; let i = f.instr.clone(); if eh_sumario(&i) { self.extra.push(sum(&i, "")); self.pular = true; } } }
                Some("end") => if let Some(f) = self.campo.pop() { if f.ff.is_object() && f.instr.trim_start().starts_with("FORM") { v.push(json!({"type":"campo","attrs":controles::fim_ff(f.ff),"marks":m})) } else if eh_sumario(&f.instr) { self.pular = false } else if let Some(p) = self.campo.last_mut().filter(|p| !p.res) { p.instr += &format!("{{{}}}", f.instr) } else if !f.saiu && !self.pular { if let Some(k) = campo(&f.instr, "") { v.push(json!({"type":"campo","attrs":k,"marks":m})) } } }, _ => {} } continue }
            if nome == "instrText" { if let Some(f) = self.campo.last_mut() { f.instr += c.text().unwrap_or("") } continue }
            if self.pular { continue }
            if self.campo.iter().any(|f| !f.res) { continue }
            if let Some(f) = self.campo.last_mut().filter(|f| f.ff.is_object() && f.instr.trim_start().starts_with("FORM")) { if nome == "t" && t(&f.ff, "k") == "texto" { f.ff["v"] = json!(format!("{}{}", t(&f.ff, "v"), c.text().unwrap_or(""))) } continue }
            if let Some(f) = self.campo.last_mut() { if campo(&f.instr, "").is_some() { if !f.saiu { f.saiu = true; let k = campo(&f.instr, c.text().unwrap_or("")); v.push(json!({"type":"campo","attrs":k,"marks":m})) } else if let Some(r) = v.last_mut().filter(|k| k["attrs"]["tipo"] == "livre").map(|k| &mut k["attrs"]["x"]["r"]) { *r = json!(format!("{}{}", r.as_str().unwrap_or(""), c.text().unwrap_or(""))) } continue } }
            let mut m2 = m.clone(); if let Some(f) = self.campo.iter().find(|f| f.instr.trim_start().starts_with("HYPERLINK")) { let p: Vec<&str> = f.instr.split('"').collect(); if let Some(h) = p.get(1) { let h = if f.instr.contains("\\l") { format!("#{h}") } else { (*h).to_owned() }; if href_ok(&h) { if let Some(l) = m2.as_array_mut() { l.push(json!({"type":"link","attrs":{"href":h}})) } } } }
            let mut tx = |s: &str| if !s.is_empty() { v.push(json!({"type":"text","text":s,"marks":m2})) };
            match nome {
                "t" => tx(c.text().unwrap_or("")), "delText" if del => tx(c.text().unwrap_or("")), "tab" => tx("\t"), "noBreakHyphen" => tx("\u{2011}"), "sym" => if let Some(k) = at(c, "char").and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32) { tx(&k.to_string()) },
                "br" => v.push(json!({"type":"quebra","attrs":{"tipo":match at(c, "type") { Some("page") => "pagina", Some("column") => "coluna", _ if at(c, "clear").is_some_and(|k| k != "none") => "limpa", _ => "linha" }}})), "cr" => v.push(json!({"type":"quebra","attrs":{"tipo":"linha"}})),
                "footnoteReference" | "endnoteReference" => { let fim = nome.starts_with('e'); let tx = at(c, "id").and_then(|i| if fim { self.fins.get(i) } else { self.notas.get(i) }).cloned().unwrap_or_default(); let rico = at(c, "id").and_then(|i| self.ricas.get(&(fim, i.to_owned()))).cloned(); v.push(json!({"type":"nota","attrs":{"tipo":if fim {"fim"} else {"rodape"},"texto":tx,"rico":rico}})) }
                "drawing" if desc(c, "graphicData").is_some_and(|g| g.children().any(|x| x.is_element())) => if let Some(i) = self.figura(c) { v.push(com_cc(i, ms)) },
                "drawing" | "pict" | "object" => { if let Some(mut i) = self.imagem(c) { self.le_objeto(c, &mut i); v.push(com_cc(i, ms)) } if let Some(b) = desc(c, "txbxContent") { let k = self.blocos(b); self.extra.extend(k) } }
                _ => {}
            }
        }
    }
    /// Forma, grupo, gráfico, diagrama ou imagem, com o lugar na página.
    fn figura(&mut self, c: No) -> Option<Value> {
        let g = desc(c, "graphic")?; let k = desc(c, "graphicData")?.children().find(|x| x.is_element())?; let pos = desenho::le_lugar(c); let simples = k.tag_name().name() == "pic" && filho(k, "spPr").is_none_or(|s| s.children().filter(|x| x.is_element()).all(|x| match x.tag_name().name() { "xfrm" | "noFill" => !x.is_element() || (at(x, "flipH").is_none() && at(x, "flipV").is_none()), "prstGeom" => at(x, "prst") == Some("rect"), "ln" => filho(x, "noFill").is_some() || x.children().count() == 0, "effectLst" => x.children().count() == 0, "extLst" => true, _ => false })) && filho(k, "blipFill").and_then(|b| filho(b, "blip")).is_none_or(|b| b.children().filter(|x| x.is_element()).all(|x| x.tag_name().name() == "extLst"));
        if simples { let mut i = self.imagem(c)?; if !pos.is_null() { let aj = t(&i["attrs"], "ajuste").to_owned(); let simp = pos["m"] == "quadrado" && pos["ha"].is_string() && pos["vr"] == "par" && pos["y"] == json!(0.) && (pos["hr"] == "margem" || pos["hr"] == "coluna") && aj != "linha" && pos["ha"] == aj.as_str() && pos["trava"] != true && pos["semSobre"] != true; if !simp { i["attrs"]["pos"] = pos } } return Some(i) }
        if k.tag_name().name() == "contentPart" { let r = at(k, "id").and_then(|i| self.rels.get(i))?; let (objs, w, h) = crate::cena::tinta::de_inkml(&texto_de(self.p, &r.0)?)?; let r2 = |v: f64| (v * 100.).round() / 100.; let e = desc(c, "extent"); let g = |k, d: f64| e.and_then(|e| atn(e, k)).map(|v| v / 12700.).filter(|v| *v > 0.).unwrap_or(d); return Some(json!({"type":"desenho","attrs":{"o":{"objs":objs,"midia":{},"w":w,"h":h},"w":r2(g("cx", w) / 0.75),"h":r2(g("cy", h) / 0.75),"alt":desc(c, "docPr").and_then(|p| at(p, "descr")).unwrap_or(""),"pos":pos}})) }
        let e = desc(c, "extent"); let m = |k| e.and_then(|e| atn(e, k)).unwrap_or(1_270_000.) / 12700.; let (w, h) = (m("cx"), m("cy")); let p = desc(c, "docPr"); let id = p.and_then(|p| at(p, "id")).unwrap_or(""); let alt = p.and_then(|p| at(p, "descr")).unwrap_or("").to_owned();
        let cru = &c.document().input_text()[g.range()]; let mut o = self.fiel.get(id).and_then(|(h, o)| { let gr: String = g.descendants().filter(|x| x.tag_name().name() == "chart").filter_map(|x| at(x, "id")).filter_map(|i| self.rels.get(i)).filter_map(|r| texto_de(self.p, &r.0)).collect(); (*h == format!("{:x}", desenho::soma(&(cru.to_owned() + &gr)))).then(|| o.clone()) });
        if o.is_none() { let (ps, rl, est) = (self.p, self.rels.clone(), self.est.clone()); o = desenho::le_grafico(ps, &rl, g, (w, h), &mut |x| { let v = self.blocos(x); desenho::texto_de_blocos(&v, &est) }) }
        let Some(mut o) = o else { return self.imagem(c) }; let r2 = |v: f64| (v * 100.).round() / 100.;
        if k.tag_name().name() == "pic" { let mut f = o["objs"][0].clone(); let src = match t(&f, "src").strip_prefix("m:") { Some(k) => o["midia"][k].clone(), None => f["src"].clone() }; let ct = f["corte"].clone(); let rot = n(&f, "rot").unwrap_or(0.); for k in ["id", "x", "y", "w", "h", "src", "corte", "rot", "tipo", "nome", "alt"] { f.as_object_mut()?.remove(k); } return Some(json!({"type":"imagem","attrs":{"src":src,"w":r2(w / 0.75),"h":r2(h / 0.75),"alt":alt,"rot":rot,"corte":ct,"fx":f,"pos":pos}})) }
        // A caixa lida manda no tamanho: o arquivo pode dizer outro para grupos girados.
        let (ow, oh) = (n(&o, "w").unwrap_or(w), n(&o, "h").unwrap_or(h)); if o["midia"].is_null() { o["midia"] = json!({}) } Some(json!({"type":"desenho","attrs":{"o":o,"w":r2(ow / 0.75),"h":r2(oh / 0.75),"alt":alt,"pos":pos}}))
    }
    /// Completa a imagem com o arquivo do objeto, o tamanho e o lugar escritos em VML.
    fn le_objeto(&self, d: No, v: &mut Value) {
        let Some(sh) = desc(d, "shape") else { return }; let est: HashMap<&str, &str> = at(sh, "style").unwrap_or("").split(';').filter_map(|x| x.split_once(':')).map(|(a, b)| (a.trim(), b.trim())).collect(); let pt = |k: &str| est.get(k).and_then(|x| { let i = x.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(x.len()); let q: f64 = x[..i].parse().ok()?; Some(match &x[i..] { "in" => q * 72., "px" => q * 0.75, "cm" => q * 28.3465, "mm" => q * 2.83465, _ => q }) });
        let a = &mut v["attrs"]; if let (Some(w), Some(h)) = (pt("width").filter(|x| *x > 0.), pt("height").filter(|x| *x > 0.)) { a["w"] = json!((w / 0.75 * 100.).round() / 100.); a["h"] = json!((h / 0.75 * 100.).round() / 100.) } if let Some(x) = at(sh, "alt") { a["alt"] = json!(x) }
        if est.get("position") == Some(&"absolute") { let r = |k: &str, p: &str| match est.get(k) { Some(&"page") => "pagina".to_owned(), Some(&"margin") => "margem".into(), _ => p.to_owned() }; let m = match desc(sh, "wrap").and_then(|w| at(w, "type")) { Some("topAndBottom") => "topo", Some("tight") => "justo", Some("through") => "atraves", Some("square") => "quadrado", _ if est.get("z-index").is_some_and(|z| z.starts_with('-')) => "atras", _ => "frente" }; let mut p = json!({"m":m,"hr":r("mso-position-horizontal-relative", "coluna"),"vr":r("mso-position-vertical-relative", "par"),"x":pt("margin-left").unwrap_or(0.),"y":pt("margin-top").unwrap_or(0.)}); if let Some(q) = match est.get("mso-position-horizontal") { Some(&"left") => Some("esq"), Some(&"center") => Some("centro"), Some(&"right") => Some("dir"), _ => None } { p["ha"] = json!(q) } a["pos"] = p; a["ajuste"] = json!("linha") }
        let Some(ole) = desc(d, "OLEObject") else { return }; let Some(r) = at(ole, "id").and_then(|i| self.rels.get(i)) else { return }; let tit = desc(sh, "imagedata").and_then(|x| at(x, "title")).unwrap_or(""); let icone = at(ole, "DrawAspect") == Some("Icon");
        a["obj"] = if at(ole, "Type") == Some("Link") { let c = super::imagem::caminho_de(&r.0); let c = c.split('!').next().unwrap_or("").to_owned(); let mut o = json!({"nome":c.rsplit(['/', '\\']).next().unwrap_or("objeto"),"vinc":c}); if icone { o["icone"] = json!(true) } if let Some(e) = tit.strip_prefix("so:").and_then(|x| serde_json::from_str(x).ok()) { super::objeto::poe_extra(&mut o, &e) } o } else { let Some(b) = self.p.get(&r.0) else { return }; super::objeto::lido(&r.0, b, tit, icone) };
    }
    fn imagem(&self, d: No) -> Option<Value> {
        let vinc = desc(d, "blip").and_then(|b| at(b, "link")).and_then(|i| self.rels.get(i)).map(|r| super::imagem::caminho_de(&r.0)); let id = desc(d, "blip").and_then(|b| at(b, "embed")).or_else(|| desc(d, "imagedata").and_then(|b| at(b, "id")));
        // Só o vínculo, sem cópia no arquivo: mostra um quadro vazio até a pessoa mandar atualizar.
        let src = match id { Some(i) => { let alvo = &self.rels.get(i)?.0; para_uri(alvo, self.p.get(alvo)?)? } None if vinc.is_some() => super::imagem::vazia(), None => return None }; let e = desc(d, "extent"); let nat = medida_img(&src).unwrap_or((200., 150.));
        let g = |k| e.and_then(|e| atn(e, k)).map(|v| (v / 9525. * 100.).round() / 100.); let anc = desc(d, "anchor");
        let ajuste = match anc { None => "linha", Some(a) => match desc(a, "positionH").and_then(|p| desc(p, "align")).and_then(|x| x.text()) { Some("right") => "dir", _ => "esq" } };
        let rot = desc(d, "xfrm").and_then(|x| atn(x, "rot")).unwrap_or(0.) / 60000.;
        Some(json!({"type":"imagem","attrs":{"src":src,"w":g("cx").unwrap_or(nat.0),"h":g("cy").unwrap_or(nat.1),"vinc":vinc,"alt":desc(d,"docPr").and_then(|p| at(p,"descr")).unwrap_or(""),"ajuste":ajuste,"rot":rot,"corte":desc(d, "srcRect").map(|s| ["l", "t", "r", "b"].map(|k| (atn(s, k).unwrap_or(0.) / 100000.).clamp(0., 0.95))).filter(|c| c.iter().any(|v| *v > 0.0005))}}))
    }
    fn tabela(&mut self, x: No) -> Value {
        let larg: Vec<f64> = filho(x, "tblGrid").map(|g| filhos(g, "gridCol").map(|c| atn(c, "w").unwrap_or(0.) / 15.).collect()).unwrap_or_default();
        let mut ls: Vec<Value> = vec![]; let mut ab: HashMap<usize, (usize, usize)> = HashMap::new(); // coluna -> (linha, índice) da mescla vertical
        for (tr, ctl) in controles::linhas(x, &self.dicas) {
            let cab = filho(tr, "trPr").and_then(|p| filho(p, "tblHeader")).is_some(); let mut cs = vec![]; let li = ls.len();
            let mut col = filho(tr, "trPr").and_then(|p| filho(p, "gridBefore")).and_then(|g| atn(g, "val")).unwrap_or(0.) as usize;
            let tcs: Vec<No> = tr.children().filter(|c| c.is_element()).flat_map(|c| if c.tag_name().name() == "sdt" { c.descendants().filter(|z| z.tag_name().name() == "tc").take(1).collect() } else if c.tag_name().name() == "tc" { vec![c] } else { vec![] }).collect();
            for tc in tcs {
                let p = filho(tc, "tcPr"); let g = |k: &str| p.and_then(|p| filho(p, k)); let span = g("gridSpan").and_then(|s| atn(s, "val")).unwrap_or(1.).clamp(1., 200.) as usize;
                if let Some(vm) = g("vMerge") { if at(vm, "val") != Some("restart") { if let Some((l0, i0)) = ab.get(&col) { let c: &mut Value = &mut ls[*l0]["content"][*i0]["attrs"]["rowspan"]; *c = json!(c.as_u64().unwrap_or(1) + 1); col += span; continue } } else { ab.insert(col, (li, cs.len())); } } else { ab.remove(&col); }
                let mut k = self.blocos(tc); if !matches!(k.last().map(|z| t(z, "type")), Some("paragraph")) { k.push(json!({"type":"paragraph","attrs":{"estilo":"Normal"}})) }
                let w: Vec<f64> = (col..col + span).map(|i| larg.get(i).copied().unwrap_or(0.).round()).collect();
                cs.push(json!({"type":if cab {"table_header"} else {"table_cell"},"attrs":{"colspan":span,"rowspan":1,"colwidth":if w.iter().all(|z| *z > 0.) {json!(w)} else {Value::Null},"fundo":g("shd").and_then(|s| at(s, "fill")).filter(|c| c.len() == 6).map(|c| format!("#{c}")),"valign":match g("vAlign").and_then(|v| at(v, "val")) { Some("center") => "meio", Some("bottom") => "baixo", _ => "cima" },"bd":ler_bds(g("tcBorders")),"mar":ler_mar(g("tcMar")),"dir":match g("textDirection").and_then(|v| at(v, "val")) { Some("tbRl" | "tbRlV" | "rl") => json!("baixo"), Some("btLr" | "lr") => json!("cima"), _ => Value::Null }},"content":k})); col += span;
            }
            let tp = filho(tr, "trPr"); let hh = tp.and_then(|p| filho(p, "trHeight")); let mut ra = json!({}); for k in ["ins", "del"] { if let Some(c) = tp.and_then(|p| filho(p, k)) { ra["alt"] = json!({"t":k,"autor":at(c, "author").unwrap_or(""),"data":at(c, "date").unwrap_or("").trim_end_matches('Z')}) } } if let Some(v) = hh.and_then(|h| atn(h, "val")).filter(|v| *v > 0.) { ra["h"] = json!(v / 20.); if hh.and_then(|h| at(h, "hRule")) == Some("exact") { ra["hr"] = json!("exata") } } if ligado(tp.and_then(|p| filho(p, "cantSplit"))) == Some(true) { ra["inteira"] = json!(true) }
            if ctl.is_object() { ra["cc"] = ctl } ls.push(json!({"type":"table_row","attrs":ra,"content":cs}));
        }
        // Linhas só com continuação de mescla não existem no modelo da tela.
        let vazias: Vec<usize> = ls.iter().enumerate().filter(|(_, l)| lista(&l["content"]).is_empty()).map(|x| x.0).collect();
        for i in vazias.into_iter().rev() { ls.remove(i); for (j, l) in ls.iter_mut().enumerate().take(i) { for c in l["content"].as_array_mut().into_iter().flatten() { let rs = c["attrs"]["rowspan"].as_u64().unwrap_or(1); if j as u64 + rs > i as u64 { c["attrs"]["rowspan"] = json!(rs - 1) } } } }
        if ls.is_empty() { return json!({"type":"paragraph","attrs":{"estilo":"Normal"}}) }
        let p = filho(x, "tblPr"); let bs = p.and_then(|p| filho(p, "tblBorders")); let on = |k: &str| bs.and_then(|b| filho(b, k)).is_some_and(|b| !matches!(at(b, "val"), Some("nil" | "none")));
        let g = |k: &str| p.and_then(|p| filho(p, k)); let est = g("tblStyle").and_then(|s| at(s, "val")).filter(|s| self.est[*s]["tipo"] == "tab"); let bd = ler_bds(bs);
        // Bordas simples e iguais viram a opção pronta; o resto fica lado a lado.
        let v: Vec<&Value> = bd.as_object().map(|o| o.values().filter(|b| b["e"] != "nenhuma").collect()).unwrap_or_default(); let igual = v.iter().all(|b| b["e"] == "single" && b["l"] == json!(0.5) && b["c"] == v[0]["c"]); let bd = if igual { Value::Null } else { bd };
        let bordas = match bs { None => if est.is_some() { "estilo" } else if g("tblStyle").is_some() { "todas" } else { "nenhuma" }, Some(_) => match (on("top"), on("left"), on("insideH"), on("insideV")) { (false, false, false, false) => "nenhuma", (true, true, false, false) => "externas", (_, false, true, false) => "horizontais", _ => "todas" } };
        let lk = g("tblLook"); let ln = |k: &str, bit: i64, inv: bool| { let v = lk.and_then(|l| at(l, k).map(|v| matches!(v, "1" | "true" | "on")).or_else(|| at(l, "val").and_then(|v| i64::from_str_radix(v, 16).ok()).map(|v| v & bit != 0))).unwrap_or(false); v != inv }; let op = if est.is_some() && lk.is_some() { json!({"cab":ln("firstRow", 0x20, false),"tot":ln("lastRow", 0x40, false),"pri":ln("firstColumn", 0x80, false),"ult":ln("lastColumn", 0x100, false),"fl":ln("noHBand", 0x200, true),"fc":ln("noVBand", 0x400, true)}) } else { Value::Null };
        json!({"type":"table","attrs":{"est":est,"op":op,"bd":bd,"esp":g("tblCellSpacing").and_then(|s| atn(s, "w")).filter(|v| *v > 0.).map(|v| v / 10.),"rec":g("tblInd").and_then(|s| atn(s, "w")).filter(|v| *v != 0.).map(|v| v / 20.),"mar":ler_mar(g("tblCellMar")),"volta":g("tblpPr").map(|q| if at(q, "tblpXSpec") == Some("right") || (at(q, "tblpXSpec").is_none() && atn(q, "tblpX").unwrap_or(0.) > 4000.) { "dir" } else { "esq" }),"alt":g("tblCaption").and_then(|s| at(s, "val")),"altd":g("tblDescription").and_then(|s| at(s, "val")),"bordas":bordas,"corBorda":bs.and_then(|b| filho(b, "top")).and_then(|b| at(b, "color")).filter(|c| c.len() == 6).map(|c| format!("#{c}")),"alin":match p.and_then(|p| filho(p, "jc")).and_then(|j| at(j, "val")) { Some("center") => "centro", Some("right" | "end") => "dir", _ => "esq" }},"content":ls})
    }
}
pub fn href_ok(h: &str) -> bool { let l = h.trim().to_lowercase(); l.starts_with('#') || ["http://", "https://", "mailto:", "tel:", "file:"].iter().any(|p| l.starts_with(p)) || (!l.contains(':') && !l.is_empty()) }
fn eh_sumario(i: &str) -> bool { let u = i.trim_start().to_uppercase(); ["TOC ", "INDEX", "TOA "].iter().any(|k| u.starts_with(k)) }
/// Textos entre aspas de uma chave do campo: `\\t "x"`.
fn chave_campo<'a>(i: &'a str, k: &str) -> Option<&'a str> { let r = i.split(k).nth(1)?.trim_start(); if let Some(q) = r.strip_prefix('"') { q.split('"').next() } else { r.split_whitespace().next() } }
fn sum(i: &str, tit: &str) -> Value {
    let u = i.trim_start().to_uppercase(); let nv = i.split("\\o").nth(1).and_then(|x| x.chars().filter(|c| c.is_ascii_digit()).nth(1)).and_then(|c| c.to_digit(10)).unwrap_or(3); let num = |k: &str| chave_campo(i, k).and_then(|x| x.parse::<u64>().ok());
    if u.starts_with("INDEX") { return json!({"type":"sumario","attrs":{"tipo":"indice","titulo":tit,"niveis":1,"cols":num("\\c").unwrap_or(1),"letras":i.contains("\\h"),"corrido":i.contains("\\r")}}) } if u.starts_with("TOA") { return json!({"type":"sumario","attrs":{"tipo":"autoridades","titulo":tit,"niveis":1,"cat":num("\\c").unwrap_or(0),"passim":i.contains("\\p")}}) }
    let mut a = json!({"niveis":nv,"titulo":tit,"tipo":if i.contains("\\c") {"figuras"} else {"titulos"},"rotulo":i.split("\\c").nth(1).and_then(|x| x.split('"').nth(1))}); if i.contains("\\n") { a["semPag"] = json!(true) } if i.contains("\\p") { a["pagEsq"] = json!(true) } json!({"type":"sumario","attrs":a})
}
fn campo(i: &str, res: &str) -> Option<Value> {
    let livre = || super::campos::conhece(i).then(|| json!({"tipo":"livre","rotulo":i.trim(),"x":{"r":res}})); if super::campos::proprio(i) && super::campos::conhece(i) { return livre() }
    let mut p = i.split_whitespace();
    Some(json!({"tipo": match p.next()?.to_uppercase().as_str() { "PAGE" => "pagina", "NUMPAGES" => "paginas", "DATE" => "data", "TIME" => "hora", "TITLE" => "titulo", "AUTHOR" => "autor", "REF" if ["\\r", "\\n", "\\w", "\\p"].iter().any(|k| i.split_whitespace().any(|p| p == *k)) => return livre(), "REF" | "PAGEREF" if i.contains("\\h") => { let k = if i.trim_start().to_uppercase().starts_with("REF") { "ref" } else { "refpag" }; return Some(json!({"tipo":k,"rotulo":p.next()?,"n":res.trim().parse::<u64>().ok()})) } "MERGEFIELD" => return Some(json!({"tipo":"mescla","rotulo":i.trim().get(10..)?.split("\\").next()?.trim().trim_matches('"')})), "XE" => { let r = i.split('"').nth(1)?; return Some(json!({"tipo":"xe","rotulo":r,"x":if i.contains("\\t") { chave_campo(i, "\\t") } else { None }})) } "TC" => return Some(json!({"tipo":"tc","rotulo":i.split('"').nth(1)?,"n":chave_campo(i, "\\l").and_then(|x| x.parse::<u64>().ok()).unwrap_or(1)})), "TA" => { let (l, s) = (chave_campo(i, "\\l"), chave_campo(i, "\\s")); return Some(json!({"tipo":"ta","rotulo":l.or(s)?,"x":s.filter(|s| Some(*s) != l),"n":chave_campo(i, "\\c").and_then(|x| x.parse::<u64>().ok()).unwrap_or(1)})) } "STYLEREF" if i.contains("\\s") => return Some(json!({"tipo":"capitulo","n":p.next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(1),"rotulo":res.trim()})), "CITATION" => return Some(json!({"tipo":"cit","rotulo":p.next()?})), "SEQ" => return Some(json!({"tipo":"seq","x":match chave_campo(i, "\\*") { Some("ROMAN") => json!({"fmt":"upperRoman"}), Some("roman") => json!({"fmt":"lowerRoman"}), Some("ALPHABETIC") => json!({"fmt":"upperLetter"}), Some("alphabetic") => json!({"fmt":"lowerLetter"}), _ => Value::Null },"cap":i.contains("\\s"),"rotulo":p.next().unwrap_or("Figura"),"n":res.trim().parse::<u64>().ok().or_else(|| super::refs::de_letras(res.trim())).unwrap_or(1)})), _ => return livre() }}))
}
/// Junta textos vizinhos com as mesmas marcas.
pub fn junta(v: Vec<Value>) -> Vec<Value> {
    let mut o: Vec<Value> = vec![];
    for x in v { if let Some(u) = o.last_mut() { if u["type"] == "text" && x["type"] == "text" && u["marks"] == x["marks"] { let s = format!("{}{}", t(u, "text"), t(&x, "text")); u["text"] = json!(s); continue } } o.push(x) } o
}
/// Imagem dentro de um controle de conteúdo leva a marca dele.
fn com_cc(mut i: Value, ms: &Value) -> Value { let m: Vec<&Value> = lista(ms).iter().filter(|m| matches!(t(m, "type"), "cc" | "link" | "ins" | "del")).collect(); if !m.is_empty() { i["marks"] = json!(m) } i }
