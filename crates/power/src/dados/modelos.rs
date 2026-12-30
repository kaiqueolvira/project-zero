//! Modelos de documento: Word com controles de conteúdo (campos, pesquisas e linhas ligadas que se repetem) e Excel
//! com as colunas de uma exibição. O modelo guardado é preenchido com os dados de um registro ou de uma exibição.
use super::banco::{coluna, lista, Bd, Def};
use crate::{bi::tabela::{de_js, V}, entrada, fluxos::planilha::{at, cel, el, filho, filhos, no, poe_at, Pasta}, saida, txt, xml::{esc, Doc, Tipo}};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Map, Value};
use so_core::{s, Ctx};
use std::path::PathBuf;

const LINHAS: usize = 100;
const DOCX: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
const XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

// ---------- modelo em branco ----------
fn mostra(k: &Value) -> bool { !matches!(txt(k, "tipo"), "arquivo" | "imagem") && txt(k, "especie") != "json" }
/// Campo do Word: um controle de texto com o caminho da coluna na marca.
fn campo(rotulo: &str, marca: &str) -> Result<String> { if marca.chars().count() > 64 { bail!("o nome '{marca}' é longo demais para um campo do Word (64 letras)") } Ok(format!("<w:sdt><w:sdtPr><w:alias w:val=\"{0}\"/><w:tag w:val=\"{1}\"/><w:text w:multiLine=\"1\"/></w:sdtPr><w:sdtContent><w:r><w:t xml:space=\"preserve\">{0}</w:t></w:r></w:sdtContent></w:sdt>", esc(rotulo), esc(marca))) }
fn par(x: &str) -> String { format!("<w:p>{x}</w:p>") }
fn run(t: &str, neg: bool) -> String { format!("<w:r>{}<w:t xml:space=\"preserve\">{}</w:t></w:r>", if neg { "<w:rPr><w:b/></w:rPr>" } else { "" }, esc(t)) }
fn titulo(t: &str, n: u8) -> String { format!("<w:p><w:pPr><w:pStyle w:val=\"Heading{n}\"/></w:pPr>{}</w:p>", run(t, false)) }
/// Ligação pedida: a definição do outro lado, o rótulo e as colunas que cabem na tabela.
fn liga(b: &Bd, d: &Def, r: &str) -> Result<(String, Def, String)> {
    if let Some(id) = r.strip_prefix("nn:") { let n = b.nns()?.into_iter().find(|n| txt(n, "id") == id && (n["a"] == d["nome"] || n["b"] == d["nome"])).ok_or_else(|| anyhow!("relação N:N não encontrada: {id}"))?; let o = if n["a"] == d["nome"] { txt(&n, "b") } else { txt(&n, "a") }.to_owned(); let o = b.def(&o)?; let t = txt(&o, "plural").to_owned(); return Ok(("nn".into(), o, t)) }
    if let Some((t, k)) = r.split_once('.') { let o = b.def(t)?; let c = coluna(&o, k)?; if txt(c, "tipo") != "pesquisa" || c["tabela"] != d["nome"] { bail!("'{r}' não aponta para {}", txt(d, "rotulo")) } let t = format!("{} ({})", txt(&o, "plural"), txt(c, "rotulo")); return Ok(("1n".into(), o, t)) }
    let c = coluna(d, r)?; if txt(c, "tipo") != "pesquisa" { bail!("'{r}' não é uma relação de {}", txt(d, "rotulo")) } let t = txt(c, "rotulo").to_owned(); Ok(("n1".into(), b.def(txt(c, "tabela"))?, t))
}
/// Documento do Word com um campo por coluna e uma tabela que se repete para cada relação de vários.
pub fn word_base(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let d = b.def(s(a, "tabela")?)?; let mut x = titulo(txt(&d, "rotulo"), 1);
    for k in lista(&d, "colunas").iter().filter(|k| mostra(k)) { x += &par(&format!("{}{}", run(&format!("{}: ", txt(k, "rotulo")), true), campo(txt(k, "rotulo"), txt(k, "nome"))?)) }
    for r in lista(a, "relacoes").iter().filter_map(Value::as_str) { let (tp, o, rot) = liga(&b, &d, r)?; let cs: Vec<&Value> = lista(&o, "colunas").iter().filter(|k| mostra(k) && !(tp == "1n" && r.ends_with(&format!(".{}", txt(k, "nome"))))).collect(); x += &titulo(&rot, 2);
        if tp == "n1" { for k in cs { x += &par(&format!("{}{}", run(&format!("{}: ", txt(k, "rotulo")), true), campo(txt(k, "rotulo"), &format!("{r}/{}", txt(k, "nome")))?)) } continue }
        let cs: Vec<&Value> = cs.into_iter().take(6).collect(); let w = 9360 / cs.len().max(1); let tc = |t: &str| format!("<w:tc><w:tcPr><w:tcW w:w=\"{w}\" w:type=\"dxa\"/></w:tcPr>{}</w:tc>", par(t)); let marca = format!("repetir:{r}"); if marca.chars().count() > 64 { bail!("o nome da relação é longo demais para o Word: {rot}") }
        x += &format!("<w:tbl><w:tblPr><w:tblStyle w:val=\"TableGrid\"/><w:tblW w:w=\"5000\" w:type=\"pct\"/></w:tblPr><w:tblGrid>{}</w:tblGrid><w:tr>{}</w:tr><w:sdt><w:sdtPr><w:alias w:val=\"{}\"/><w:tag w:val=\"{}\"/></w:sdtPr><w:sdtContent><w:tr>{}</w:tr></w:sdtContent></w:sdt></w:tbl><w:p/>", format!("<w:gridCol w:w=\"{w}\"/>").repeat(cs.len()), cs.iter().map(|k| tc(&run(txt(k, "rotulo"), true))).collect::<String>(), esc(&rot), esc(&marca), cs.iter().map(|k| Ok(tc(&campo(txt(k, "rotulo"), &format!(".{}", txt(k, "nome")))?))).collect::<Result<String>>()?);
    }
    let mut p = Pasta::pacote(&crate::agentes::doc::docx(&[crate::agentes::doc::B::Par(String::new())])?)?; let mut doc = p.doc("word/document.xml")?; let r = no(&doc)?; let corpo = filho(&doc, r, "body").ok_or_else(|| anyhow!("documento vazio"))?; let novo = Doc::ler(&format!("<w:body>{x}</w:body>"))?; let nr = no(&novo)?; let resto = filhos(&doc, corpo, "sectPr"); doc.nos[corpo].filhos.clear(); for f in novo.nos[nr].filhos.clone() { doc.enxerta(corpo, &novo, f); } doc.nos[corpo].filhos.extend(resto); p.grava("word/document.xml", &doc);
    saida(a, &format!("Modelo de {}.docx", txt(&d, "rotulo")), DOCX, &p.fecha()?)
}

// ---------- modelos guardados ----------
fn todos(b: &Bd) -> Result<Vec<Value>> { Ok(b.config("modelos_doc")?.and_then(|v| v.as_array().cloned()).unwrap_or_default()) }
fn acha(b: &Bd, k: &str) -> Result<Value> { todos(b)?.into_iter().find(|m| txt(m, "id") == k || txt(m, "nome") == k).ok_or_else(|| anyhow!("modelo não encontrado: {k}")) }
fn arq(b: &Bd, m: &Value) -> PathBuf { b.dir.join("modelos").join(format!("{}.{}", txt(m, "id"), if m["tipo"] == "word" { "docx" } else { "xlsx" })) }
pub fn listar(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let t = txt(a, "tabela"); Ok(json!({"modelos": todos(&b)?.into_iter().filter(|m| t.is_empty() || m["tabela"] == t).collect::<Vec<_>>()})) }
/// Marcas do Word que o modelo usa e que não existem na tabela.
fn confere_word(b: &Bd, d: &Def, p: &Pasta) -> Result<Vec<String>> {
    let mut ruins = vec![]; let mut n = 0; for q in partes(p) { let doc = p.doc(&q)?; for i in 0..doc.nos.len() { if doc.nos[i].tipo != Tipo::Elem || !doc.nos[i].nome.ends_with(":tag") && doc.nos[i].nome != "tag" { continue } let m = at(&doc, i, "w:val"); if m.is_empty() { continue } n += 1; let ok = if let Some(r) = m.strip_prefix("repetir:") { liga(b, d, r).is_ok() } else if m.starts_with('.') { true } else if let Some((r, k)) = m.split_once('/') { liga(b, d, r).is_ok_and(|(_, o, _)| coluna(&o, k).is_ok()) } else { coluna(d, m).is_ok() || m.starts_with('_') }; if !ok && !ruins.contains(&m.to_owned()) { ruins.push(m.to_owned()) } } if doc.nos.iter().any(|x| x.texto.contains("{{")) { n += 1 } }
    if n == 0 { bail!("o documento não tem nenhum campo: baixe o modelo em branco desta tabela e monte a partir dele, ou escreva {{{{coluna}}}} no texto") } Ok(ruins)
}
fn partes(p: &Pasta) -> Vec<String> { let mut o = vec!["word/document.xml".to_owned()]; for i in 1..10 { for k in ["header", "footer"] { let n = format!("word/{k}{i}.xml"); if p.tem(&n) { o.push(n) } } } o }
pub fn salvar(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let id = txt(a, "id"); let mut m = if id.is_empty() { json!({"id": super::novo_id("m"), "ativo": true, "pessoal": false}) } else { acha(&b, id)? };
    let bytes = if ["arquivo", "caminho", "conteudo_base64"].iter().any(|k| !txt(a, k).is_empty()) { Some(entrada(a)?) } else { None }; if bytes.is_none() && id.is_empty() { bail!("escolha o arquivo do modelo (.docx ou .xlsx)") }
    if let Some(t) = a["tabela"].as_str().filter(|t| !t.is_empty()) { m["tabela"] = b.def(t)?["nome"].clone() } let d = b.def(txt(&m, "tabela")).map_err(|_| anyhow!("diga de que tabela é o modelo"))?;
    let mut avisos = vec![]; if let Some((n, x)) = &bytes { let tp = match n.rsplit('.').next().unwrap_or("").to_lowercase().as_str() { "docx" => "word", "xlsx" => "excel", _ => bail!("o modelo é um arquivo .docx ou .xlsx") }; if !txt(&m, "tipo").is_empty() && m["tipo"] != tp { bail!("troque por um arquivo do mesmo tipo") } m["tipo"] = json!(tp); let p = Pasta::pacote(x)?; if tp == "word" { if !p.tem("word/document.xml") { bail!("o arquivo não é um documento do Word") } avisos = confere_word(&b, &d, &p)? } else { let p = Pasta::abre(x)?; folha_dados(&b, &d, &p)?; } if txt(&m, "nome").is_empty() { m["nome"] = json!(n.rsplit_once('.').map_or(n.as_str(), |z| z.0)) } }
    for k in ["nome", "descricao", "exibicao"] { if let Some(v) = a[k].as_str() { m[k] = json!(v.trim()) } } for k in ["pessoal", "ativo"] { if let Some(v) = a[k].as_bool() { m[k] = json!(v) } } if txt(&m, "nome").is_empty() { bail!("dê um nome ao modelo") } if !txt(&m, "exibicao").is_empty() { super::exib(&d, txt(&m, "exibicao"))?; }
    if todos(&b)?.iter().any(|x| x["id"] != m["id"] && x["nome"] == m["nome"] && x["tabela"] == m["tabela"]) { bail!("já existe um modelo com esse nome nesta tabela") }
    m["modificado"] = json!(super::banco::agora()); if let Some((_, x)) = bytes { let f = arq(&b, &m); std::fs::create_dir_all(f.parent().unwrap_or(&b.dir))?; so_core::save(&f, &x)? } let mut l = todos(&b)?; match l.iter_mut().find(|x| x["id"] == m["id"]) { Some(x) => *x = m.clone(), None => l.push(m.clone()) } b.grava_config("modelos_doc", &json!(l))?; m["campos_desconhecidos"] = json!(avisos); Ok(m)
}
pub fn excluir(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let m = acha(&b, s(a, "id")?)?; let l: Vec<Value> = todos(&b)?.into_iter().filter(|x| x["id"] != m["id"]).collect(); b.grava_config("modelos_doc", &json!(l))?; let _ = std::fs::remove_file(arq(&b, &m)); Ok(json!({"ok": true})) }
fn le(b: &Bd, m: &Value) -> Result<Vec<u8>> { std::fs::read(arq(b, m)).map_err(|_| anyhow!("o arquivo do modelo '{}' sumiu; envie de novo", txt(m, "nome"))) }
pub fn baixar(c: &Ctx, a: &Value) -> Result<Value> { let b = Bd::abrir(c)?; let m = acha(&b, s(a, "id")?)?; let w = m["tipo"] == "word"; saida(a, &format!("{}.{}", txt(&m, "nome"), if w { "docx" } else { "xlsx" }), if w { DOCX } else { XLSX }, &le(&b, &m)?) }
pub fn gerar(c: &Ctx, a: &Value) -> Result<Value> {
    let b = Bd::abrir(c)?; let m = acha(&b, s(a, "id")?)?; if m["ativo"] == false { bail!("este modelo está desativado") } let d = b.def(txt(&m, "tabela"))?; let x = le(&b, &m)?;
    if m["tipo"] == "word" { if d["mala_direta"] == false { bail!("a mala direta está desligada em {}; ligue nas propriedades da tabela", txt(&d, "plural")) } let r = b.ler(&d, s(a, "registro")?)?; let t = r["_texto"][txt(&d, "principal")].as_str().unwrap_or("").chars().filter(|c| !"\\/:*?\"<>|".contains(*c)).take(80).collect::<String>(); return saida(a, &format!("{}{}{t}.docx", txt(&m, "nome"), if t.is_empty() { "" } else { " - " }), DOCX, &preenche(&b, &d, &r, &x)?) }
    let mut q = a.clone(); if txt(&q, "exibicao").is_empty() && !txt(&m, "exibicao").is_empty() { q["exibicao"] = m["exibicao"].clone() } q["tabela"] = d["nome"].clone(); let mut p = super::pedido(&d, &q)?; p["n"] = json!(100_000); let l = b.consultar(&d, &p)?.linhas; saida(a, &format!("{}.xlsx", txt(&m, "nome")), XLSX, &planilha(&b, &d, &l, &x)?)
}

// ---------- preencher o Word ----------
type Reg = Map<String, Value>;
fn valor(d: &Def, r: &Reg, k: &str) -> Result<String> { let n = if k.starts_with('_') { k.to_owned() } else { txt(coluna(d, k)?, "nome").to_owned() }; let c = lista(d, "colunas").iter().find(|c| txt(c, "nome") == n); let t = r["_texto"][&n].as_str().map(str::to_owned).unwrap_or_else(|| match r.get(&n) { None | Some(Value::Null) => String::new(), Some(Value::String(s)) => s.clone(), Some(v) => v.to_string() }); Ok(if c.is_some_and(|c| txt(c, "tipo") == "longo" && txt(c, "especie") == "rico") { crate::agentes::saber::sem_marca(&t) } else { t }) }
struct P<'a> { b: &'a Bd, d: &'a Def, r: &'a Reg }
impl P<'_> {
    /// Texto de uma marca: coluna, `pesquisa/coluna`, ou `.coluna` da linha que se repete.
    fn texto(&self, m: &str, lin: Option<(&Def, &Reg)>) -> Option<String> {
        if let Some(k) = m.strip_prefix('.') { let (d, r) = lin?; return valor(d, r, k).ok() } let Some((p, k)) = m.split_once('/') else { return valor(self.d, self.r, m).ok() };
        let c = coluna(self.d, p).ok()?; let o = self.b.def(txt(c, "tabela")).ok()?; let Some(id) = self.r.get(txt(c, "nome")).and_then(Value::as_str) else { return Some(String::new()) }; valor(&o, &self.b.ler(&o, id).ok()?, k).ok()
    }
    fn linhas(&self, r: &str) -> Result<(Def, Vec<Reg>)> {
        let (tp, o, _) = liga(self.b, self.d, r)?; let eu = self.r.get("_id").and_then(Value::as_str).unwrap_or("");
        let l = if tp == "nn" { let id = &r[3..]; let n = self.b.nns()?.into_iter().find(|n| txt(n, "id") == id).ok_or_else(|| anyhow!("relação não encontrada"))?; let (x, y) = if n["a"] == self.d["nome"] { ("a", "b") } else { ("b", "a") }; let ids: Vec<String> = self.b.c.prepare(&format!("SELECT {y} FROM nn_{} WHERE {x} = ? LIMIT {LINHAS}", txt(&n, "id")))?.query_map([eu], |q| q.get(0))?.collect::<rusqlite::Result<_>>()?; if ids.is_empty() { vec![] } else { self.b.consultar(&o, &json!({"ids": ids, "n": LINHAS}))?.linhas } }
        else if tp == "1n" { let k = r.split_once('.').map(|x| x.1).unwrap_or(""); self.b.consultar(&o, &json!({"filtro": {"condicoes": [{"coluna": k, "op": "=", "valor": eu}]}, "ordem": [{"coluna": "_criado"}], "n": LINHAS}))?.linhas } else { bail!("'{r}' liga a um registro só") }; Ok((o, l))
    }
    fn anda(&self, d: &mut Doc, i: usize, lin: Option<(&Def, &Reg)>) -> Result<()> {
        for f in d.nos[i].filhos.clone() { if d.nos[f].tipo != Tipo::Elem { continue }
            if d.nos[f].nome == "w:sdt" { let m = filho(d, f, "sdtPr").and_then(|p| filho(d, p, "tag")).map(|t| at(d, t, "w:val").to_owned()).unwrap_or_default(); let Some(ct) = filho(d, f, "sdtContent") else { continue };
                if let Some(r) = m.strip_prefix("repetir:") { let (o, l) = self.linhas(r)?; let mut novos = vec![]; let molde = d.clone(); for x in &l { for k in molde.nos[ct].filhos.clone() { let g = d.enxerta(i, &molde, k); d.nos[i].filhos.pop(); /* um nó solto para percorrer com a linha certa */ let cx = d.poe(0, Tipo::Elem, "cx", ""); d.nos[0].filhos.pop(); d.nos[g].pai = cx; d.nos[cx].filhos.push(g); self.anda(d, cx, Some((&o, x)))?; for z in d.nos[cx].filhos.clone() { d.nos[z].pai = i; novos.push(z) } } } let p = d.nos[i].filhos.iter().position(|x| *x == f).unwrap_or(0); d.nos[i].filhos.splice(p..=p, novos); continue }
                if let Some(t) = (!m.is_empty()).then(|| self.texto(&m, lin)).flatten() { poe_no_campo(d, ct, &t); let fs = d.nos[ct].filhos.clone(); let p = d.nos[i].filhos.iter().position(|x| *x == f).unwrap_or(0); for z in &fs { d.nos[*z].pai = i } d.nos[i].filhos.splice(p..=p, fs); continue }
            }
            if d.nos[f].nome == "w:p" { self.chaves(d, f, lin)? } self.anda(d, f, lin)?;
        } Ok(())
    }
    /// `{{coluna}}` escrito direto no texto, mesmo que o Word tenha partido em pedaços.
    fn chaves(&self, d: &mut Doc, p: usize, lin: Option<(&Def, &Reg)>) -> Result<()> {
        for _ in 0..500 { let ts = textos(d, p); let l: Vec<String> = ts.iter().map(|t| d.texto(*t)).collect(); let junto = l.concat(); let mut de = 0; let mut feito = false; while let Some(a) = junto[de..].find("{{").map(|x| x + de) { let Some(z) = junto[a..].find("}}").map(|x| x + a) else { break }; let Some(v) = self.texto(junto[a + 2..z].trim(), lin) else { de = z + 2; continue }; let (mut q, mut pos) = (Some(v), 0); for (t, x) in ts.iter().zip(&l) { let (i0, i1) = (pos, pos + x.len()); pos = i1; let (c0, c1) = (a.max(i0), (z + 2).min(i1)); if c0 >= c1 { continue } let n = format!("{}{}{}", &x[..c0 - i0], q.take().unwrap_or_default(), &x[c1 - i0..]); d.poe_texto(*t, &n); poe_at(d, *t, "xml:space", "preserve") } feito = true; break } if !feito { break } } Ok(())
    }
}
fn textos(d: &Doc, i: usize) -> Vec<usize> { let mut o = vec![]; for f in &d.nos[i].filhos { if d.nos[*f].nome == "w:t" { o.push(*f) } else if d.nos[*f].tipo == Tipo::Elem && d.nos[*f].nome != "w:p" { o.extend(textos(d, *f)) } } o }
/// Põe o texto no primeiro pedaço do controle, com o jeito dele, e tira os outros. Quebra de linha vira `w:br`.
fn poe_no_campo(d: &mut Doc, ct: usize, t: &str) {
    fn runs(d: &Doc, i: usize, o: &mut Vec<usize>) { for f in &d.nos[i].filhos { if d.nos[*f].nome == "w:r" { o.push(*f) } else if d.nos[*f].tipo == Tipo::Elem { runs(d, *f, o) } } } let mut l = vec![]; runs(d, ct, &mut l);
    let r = match l.first() { Some(r) => *r, None => { let p = filho(d, ct, "p").unwrap_or(ct); el(d, p, "w:r", &[]) } }; for x in l.iter().skip(1) { d.tira(*x) } let rp = filho(d, r, "rPr"); d.nos[r].filhos.retain(|f| Some(*f) == rp); if let Some(e) = rp.and_then(|p| filho(d, p, "rStyle")).filter(|e| at(d, *e, "w:val").contains("Placeholder") || at(d, *e, "w:val").contains("EspaoReservado")) { d.tira(e) }
    for (i, x) in t.split('\n').enumerate() { if i > 0 { el(d, r, "w:br", &[]); } let q = el(d, r, "w:t", &[("xml:space", "preserve")]); let x: String = x.chars().filter(|c| *c >= ' ' || *c == '\t').collect(); d.poe_texto(q, &x) }
}
pub fn preenche(b: &Bd, d: &Def, r: &Reg, x: &[u8]) -> Result<Vec<u8>> { let mut p = Pasta::pacote(x)?; let q = P { b, d, r }; for n in partes(&p) { let mut doc = p.doc(&n)?; let i = no(&doc)?; q.anda(&mut doc, i, None)?; p.grava(&n, &doc) } p.fecha() }

// ---------- preencher o Excel ----------
/// Primeira planilha cuja linha 1 traz rótulos da tabela: (parte, coluna da planilha → coluna da tabela).
fn folha_dados(b: &Bd, d: &Def, p: &Pasta) -> Result<(String, Vec<(u32, String)>)> { let _ = b; for (_, a) in p.folhas()? { let doc = p.doc(&a)?; let r = no(&doc)?; let Some(sd) = filho(&doc, r, "sheetData") else { continue }; let Some(l) = filhos(&doc, sd, "row").into_iter().find(|l| at(&doc, *l, "r") == "1") else { continue }; let m: Vec<(u32, String)> = filhos(&doc, l, "c").into_iter().filter_map(|c| { let k = cel(at(&doc, c, "r"))?.0; let v = p.valor(&doc, c, false); let v = v.as_str()?; if v == super::trazer::ID { return Some((k, "_id".to_owned())) } Some((k, txt(lista(d, "colunas").iter().find(|x| txt(x, "rotulo") == v)?, "nome").to_owned())) }).collect(); if m.iter().any(|x| x.1 != "_id") { return Ok((a, m)) } } bail!("nenhuma planilha tem na linha 1 os rótulos das colunas de {}", txt(d, "plural")) }
fn planilha(b: &Bd, d: &Def, l: &[Reg], x: &[u8]) -> Result<Vec<u8>> {
    let mut p = Pasta::abre(x)?; let (a, cs) = folha_dados(b, d, &p)?; let mut doc = p.doc(&a)?; let r = no(&doc)?; let sd = filho(&doc, r, "sheetData").ok_or_else(|| anyhow!("planilha vazia"))?; let velhas = filhos(&doc, sd, "row"); let est: Vec<(u32, String)> = velhas.iter().find(|i| at(&doc, **i, "r") == "2").map(|i| filhos(&doc, *i, "c").into_iter().filter_map(|c| Some((cel(at(&doc, c, "r"))?.0, at(&doc, c, "s").to_owned()))).collect()).unwrap_or_default();
    let larg: Vec<(u32, u32, String)> = filho(&doc, r, "cols").map(|c| filhos(&doc, c, "col").into_iter().map(|c| (at(&doc, c, "min").parse().unwrap_or(0), at(&doc, c, "max").parse().unwrap_or(0), at(&doc, c, "style").to_owned())).collect()).unwrap_or_default(); doc.nos[sd].filhos.retain(|i| !velhas.contains(i)); let cab = velhas.iter().copied().find(|i| at(&doc, *i, "r") == "1"); if let Some(i) = cab { doc.nos[sd].filhos.push(i) }
    for (i, m) in l.iter().enumerate() { let ln = i as u32 + 2; let row = el(&mut doc, sd, "row", &[("r", &ln.to_string())]); for (c, k) in &cs { let v = m.get(k).cloned().unwrap_or(Value::Null); let tp = lista(d, "colunas").iter().find(|x| txt(x, "nome") == k).map(|x| txt(x, "tipo")).unwrap_or(""); let v = if v.is_null() { continue } else if tp.starts_with("data") { match de_js(&v, true) { V::Date(x) => json!(x), _ => v } } else if v.is_number() || v.is_boolean() && tp != "logico" { v } else { json!(m["_texto"][k].as_str().map(str::to_owned).unwrap_or_else(|| v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string()))) }; let e = est.iter().find(|x| x.0 == *c).map(|x| x.1.clone()).filter(|x| !x.is_empty()).or_else(|| larg.iter().find(|x| x.0 <= *c && *c <= x.1).map(|x| x.2.clone())).unwrap_or_default(); Pasta::poe(&mut doc, row, *c, ln, &v, &e) } }
    if let Some(x) = filho(&doc, r, "dimension") { let z = crate::fluxos::planilha::letra(cs.iter().map(|c| c.0).max().unwrap_or(1)); poe_at(&mut doc, x, "ref", &format!("A1:{z}{}", l.len().max(1) + 1)) } p.grava(&a, &doc);
    for t in p.tabelas()?.into_iter().filter(|t| t.folha == a && t.ini.1 == 1) { let mut q = p.doc(&t.arq)?; let i = no(&q)?; let f = crate::fluxos::planilha::refe(t.ini, (t.fim.0, l.len().max(1) as u32 + 1)); poe_at(&mut q, i, "ref", &f); if let Some(z) = filho(&q, i, "autoFilter") { poe_at(&mut q, z, "ref", &f) } p.grava(&t.arq, &q) }
    let mut w = p.doc("xl/workbook.xml")?; let i = no(&w)?; let c = match filho(&w, i, "calcPr") { Some(c) => c, None => el(&mut w, i, "calcPr", &[]) }; poe_at(&mut w, c, "fullCalcOnLoad", "1"); p.grava("xl/workbook.xml", &w); for n in 1..50 { let q = format!("xl/pivotCache/pivotCacheDefinition{n}.xml"); if !p.tem(&q) { break } let mut x = p.doc(&q)?; let i = no(&x)?; poe_at(&mut x, i, "refreshOnLoad", "1"); p.grava(&q, &x) } p.fecha()
}
