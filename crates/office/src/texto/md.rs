//! Conversões do modelo: Markdown (ida e volta), HTML, texto puro e modelos prontos.
use super::{docx::{campo_texto, grade, href_ok}, estilos::*, pagina::texto_par};
use crate::comum::*;
use anyhow::{bail, Result};
use pulldown_cmark::{Alignment, CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
use serde_json::{json, Value};

pub fn de_markdown(tx: &str) -> Value {
    let mut m = doc_vazio(); let mut o: Vec<Value> = vec![]; let mut marcas: Vec<Value> = vec![]; let mut inl: Vec<Value> = vec![]; let mut at = json!({"estilo":"Normal"}); let mut listas: Vec<(Value, bool)> = vec![]; let mut lid = 0; let mut cit = false; let mut cod = false;
    let mut tab: Option<(Vec<Value>, Vec<Value>, Vec<Alignment>, bool)> = None; let mut notas: Vec<(String, String)> = vec![]; let mut nota: Option<String> = None;
    fn fecha(o: &mut Vec<Value>, inl: &mut Vec<Value>, at: &Value) { if inl.is_empty() { return } let v = std::mem::take(inl); if v.iter().all(|q| t(q, "type") == "text") { match v.iter().map(|q| t(q, "text")).collect::<String>().trim() { "[[sumario]]" | "[[sumário]]" => { o.push(json!({"type":"sumario","attrs":{"niveis":3,"titulo":"Sumário","tipo":"titulos"}})); return } "[[quebra]]" => { o.push(json!({"type":"paragraph","attrs":{"estilo":"Normal"},"content":[{"type":"quebra","attrs":{"tipo":"pagina"}}]})); return } _ => {} } } o.push(json!({"type":"paragraph","attrs":at,"content":super::docx::junta(v)})) }
    let par = |listas: &[(Value, bool)], cit: bool| { let mut a = json!({"estilo":if cit {"Citacao"} else {"Normal"}}); if let Some((l, _)) = listas.last() { a["lista"] = l.clone(); a["nivel"] = json!(listas.len() - 1); a["depois"] = json!(2) } a };
    for e in Parser::new_ext(tx, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_FOOTNOTES | Options::ENABLE_MATH) {
        match e {
            Event::Start(Tag::Paragraph) => at = par(&listas, cit), Event::Start(Tag::Heading { level, .. }) => at = json!({"estilo":format!("Titulo{}", (level as u8).min(4))}),
            Event::End(TagEnd::Paragraph | TagEnd::Heading(_)) => if let Some(k) = nota.clone() { let s: String = inl.drain(..).map(|x| t(&x, "text").to_owned()).collect(); notas.push((k, s)) } else { fecha(&mut o, &mut inl, &at) },
            Event::Start(Tag::BlockQuote(_)) => cit = true, Event::End(TagEnd::BlockQuote(_)) => cit = false,
            Event::Start(Tag::CodeBlock(k)) => { cod = true; let _ = matches!(k, CodeBlockKind::Fenced(_)); } Event::End(TagEnd::CodeBlock) => cod = false,
            Event::Start(Tag::List(ini)) => { fecha(&mut o, &mut inl, &at); if listas.is_empty() { lid += 1 } listas.push((json!({"id":lid,"fmt":if ini.is_some() {"numero"} else {"marcador"}}), false)) }
            Event::End(TagEnd::List(_)) => { listas.pop(); } Event::Start(Tag::Item) => at = par(&listas, cit), Event::End(TagEnd::Item) => { fecha(&mut o, &mut inl, &at); }
            Event::TaskListMarker(f) => { at["lista"]["fmt"] = json!("check"); at["lista"]["id"] = json!(1000 + lid); if f { at["feito"] = json!(true) } }
            Event::Start(Tag::Strong) => marcas.push(json!({"type":"neg","attrs":{"v":true}})), Event::Start(Tag::Emphasis) => marcas.push(json!({"type":"ita","attrs":{"v":true}})), Event::Start(Tag::Strikethrough) => marcas.push(json!({"type":"tac"})),
            Event::Start(Tag::Link { dest_url, .. }) => marcas.push(if href_ok(&dest_url) { json!({"type":"link","attrs":{"href":&*dest_url}}) } else { json!({"type":"sub","attrs":{"t":"single"}}) }),
            Event::End(TagEnd::Strong | TagEnd::Emphasis | TagEnd::Strikethrough | TagEnd::Link) => { marcas.pop(); }
            Event::Start(Tag::Image { dest_url, .. }) => { if let Ok((u, w, h)) = imagem_de(&dest_url) { let l = w.min(560.); inl.push(json!({"type":"imagem","attrs":{"src":u,"w":l,"h":h * l / w,"alt":"","ajuste":"linha","rot":0}})) } }
            Event::Text(s) if cod => for l in s.lines() { let mut p = json!({"type":"paragraph","attrs":{"estilo":"Codigo"}}); if !l.is_empty() { p["content"] = json!([{"type":"text","text":l}]) } o.push(p) },
            Event::Text(s) => inl.push(json!({"type":"text","text":&*s,"marks":marcas})), Event::Code(s) => { let mut k = marcas.clone(); k.push(json!({"type":"fonte","attrs":{"f":"Consolas"}})); inl.push(json!({"type":"text","text":&*s,"marks":k})) }
            Event::InlineMath(s) => inl.push(json!({"type":"equacao","attrs":{"tex":&*s}})), Event::DisplayMath(s) => inl.push(json!({"type":"equacao","attrs":{"tex":&*s,"ex":true}})),
            Event::SoftBreak => inl.push(json!({"type":"text","text":" ","marks":marcas})), Event::HardBreak => inl.push(json!({"type":"quebra","attrs":{"tipo":"linha"}})),
            Event::Rule => o.push(json!({"type":"paragraph","attrs":{"estilo":"Normal","borda":"baixo"}})),
            Event::FootnoteReference(k) => inl.push(json!({"type":"nota","attrs":{"tipo":"rodape","texto":format!("\u{1}{k}")}})), Event::Start(Tag::FootnoteDefinition(k)) => nota = Some(k.to_string()), Event::End(TagEnd::FootnoteDefinition) => nota = None,
            Event::Start(Tag::Table(al)) => tab = Some((vec![], vec![], al, false)), Event::Start(Tag::TableHead) => if let Some(t) = &mut tab { t.3 = true }, Event::End(TagEnd::TableHead | TagEnd::TableRow) => if let Some(t) = &mut tab { let c = std::mem::take(&mut t.1); t.0.push(json!({"type":"table_row","content":c})); t.3 = false },
            Event::End(TagEnd::TableCell) => if let Some(t) = &mut tab { let al = match t.2.get(t.1.len()) { Some(Alignment::Center) => json!("centro"), Some(Alignment::Right) => json!("dir"), _ => Value::Null }; let mut c = super::docx::junta(std::mem::take(&mut inl)); if t.3 { for x in &mut c { let mut k = lista(&x["marks"]).to_vec(); k.push(json!({"type":"neg","attrs":{"v":true}})); x["marks"] = json!(k) } } let mut p = json!({"type":"paragraph","attrs":{"estilo":"Normal","alin":al,"depois":0,"linha":1}}); if !c.is_empty() { p["content"] = json!(c) } t.1.push(json!({"type":if t.3 {"table_header"} else {"table_cell"},"attrs":{"colspan":1,"rowspan":1,"colwidth":null,"fundo":if t.3 {Some("#DEEAF6")} else {None}},"content":[p]})) },
            Event::End(TagEnd::Table) => if let Some(t) = tab.take() { o.push(json!({"type":"table","attrs":{"bordas":"todas","corBorda":"#8EAADB"},"content":t.0})) },
            Event::Html(s) | Event::InlineHtml(s) => if !s.trim_start().starts_with('<') { inl.push(json!({"type":"text","text":&*s})) },
            _ => {}
        }
    }
    fecha(&mut o, &mut inl, &at);
    fn troca(v: &mut Value, ns: &[(String, String)]) { if let Some(k) = v["attrs"]["texto"].as_str().and_then(|s| s.strip_prefix('\u{1}')).map(str::to_owned) { v["attrs"]["texto"] = json!(ns.iter().find(|n| n.0 == k).map(|n| n.1.as_str()).unwrap_or("")) } if let Some(c) = v["content"].as_array_mut() { for x in c { troca(x, ns) } } }
    if o.is_empty() { o.push(json!({"type":"paragraph","attrs":{"estilo":"Normal"}})) }
    m["content"] = json!(o); troca(&mut m, &notas); m
}
/// {pagina}, {paginas}, {data}, {titulo}, {autor} viram campos.
pub fn campos(p: &mut Value) {
    let Some(c) = p["content"].as_array() else { return }; let mut o = vec![];
    for x in c { if x["type"] != "text" { o.push(x.clone()); continue } let mut r = t(x, "text"); while let Some(i) = r.find('{') { let Some(f) = r[i..].find('}') else { break }; let k = &r[i + 1..i + f]; if ["pagina", "paginas", "data", "hora", "titulo", "autor"].contains(&k) { if i > 0 { o.push(json!({"type":"text","text":&r[..i],"marks":x["marks"]})) } o.push(json!({"type":"campo","attrs":{"tipo":k},"marks":x["marks"]})) } else { o.push(json!({"type":"text","text":&r[..i + f + 1],"marks":x["marks"]})) } r = &r[i + f + 1..] } if !r.is_empty() { o.push(json!({"type":"text","text":r,"marks":x["marks"]})) } }
    p["content"] = json!(o)
}
pub fn texto(m: &Value) -> String {
    fn anda(m: &Value, v: &Value, c: &mut Contador, o: &mut String) { for x in lista(&v["content"]) { match t(x, "type") {
        "paragraph" => { if let Some(k) = c.marcador(&m["attrs"]["estilos"], &x["attrs"]) { *o += &format!("{k} ") } for k in lista(&x["content"]) { if lista(&k["marks"]).iter().any(|z| t(z, "type") == "del") { continue } match t(k, "type") { "text" => *o += t(k, "text"), "quebra" => o.push('\n'), "campo" => *o += &campo_texto(m, &k["attrs"], 1, 1), "equacao" => *o += t(&k["attrs"], "tex"), _ => {} } } o.push('\n') }
        "table" => for l in lista(&x["content"]) { let v: Vec<String> = lista(&l["content"]).iter().map(|c| lista(&c["content"]).iter().map(texto_par).collect::<Vec<_>>().join(" ")).collect(); *o += &v.join("\t"); o.push('\n') }, _ => {} } } }
    let mut o = String::new(); anda(m, m, &mut Contador::default(), &mut o); o.trim_end().to_owned()
}
fn md_inline(m: &Value, p: &Value, notas: &mut Vec<String>) -> String {
    let mut o = String::new();
    for k in lista(&p["content"]) {
        let ms = lista(&k["marks"]); let tem = |x: &str| ms.iter().find(|m| t(m, "type") == x); if tem("del").is_some() { continue } let a = &k["attrs"];
        match t(k, "type") {
            "text" => { let s = t(k, "text"); let (e, mi) = (s.len() - s.trim_start().len(), s.trim()); if mi.is_empty() { o += s; continue } let mut x: String = mi.chars().flat_map(|c| if "*_`[]\\".contains(c) { vec!['\\', c] } else { vec![c] }).collect(); let on = |k: &str| tem(k).is_some_and(|m| m["attrs"]["v"] != false);
                if tem("fonte").is_some_and(|f| f["attrs"]["f"] == "Consolas") { x = format!("`{mi}`") } if on("neg") { x = format!("**{x}**") } if on("ita") { x = format!("*{x}*") } if tem("tac").is_some() { x = format!("~~{x}~~") } if let Some(l) = tem("link") { x = format!("[{x}]({})", t(&l["attrs"], "href")) } o += &s[..e]; o += &x; o += &s[e + mi.len()..] }
            "quebra" => o += if t(a, "tipo") == "pagina" { "[[quebra]]" } else { "  \n" }, "nota" => { notas.push(t(a, "texto").into()); o += &format!("[^{}]", notas.len()) } "campo" => o += &campo_texto(m, a, 1, 1), "equacao" => o += &if b(a, "ex") { format!("$${}$$", t(a, "tex")) } else { format!("${}$", t(a, "tex")) }, "imagem" => o += &format!("[imagem: {}]", t(a, "alt")), "desenho" => { let s = super::desenho::texto(&a["o"]); o += &if s.trim().is_empty() { format!("[desenho: {}]", t(a, "alt")) } else { format!("[desenho: {}]", s.replace('\n', " / ")) } } _ => {}
        }
    }
    o
}
pub fn markdown(m: &Value) -> String {
    let est = &m["attrs"]["estilos"]; let mut o = String::new(); let mut c = Contador::default(); let mut notas = vec![]; let mut ant = false;
    for x in lista(&m["content"]) { let mut l = false; match t(x, "type") {
        "paragraph" => { let a = &x["attrs"]; let mk = c.marcador(est, a); let s = md_inline(m, x, &mut notas); let nv = nivel_titulo(est, a);
            if let Some(k) = mk { l = true; let r = "   ".repeat(n(a, "nivel").unwrap_or(0.) as usize); o += &if k.starts_with(|c: char| c.is_ascii_digit()) { format!("{r}{k} {s}\n") } else if "☐☑".contains(&k) { format!("{r}- [{}] {s}\n", if k == "☑" { "x" } else { " " }) } else { format!("{r}- {s}\n") }; ant = true; continue }
            if ant { o.push('\n') } if t(a, "estilo") == "Titulo" { o += &format!("# {s}") } else if nv > 0 { o += &format!("{} {s}", "#".repeat(nv.min(6))) } else if t(a, "estilo") == "Codigo" { o += &format!("    {}", texto_par(x)) } else if t(a, "estilo").starts_with("Citacao") { o += &format!("> {s}") } else if s.is_empty() && a["borda"] == "baixo" { o += "---" } else { o += &s } o += if t(a, "estilo") == "Codigo" { "\n" } else { "\n\n" } }
        "table" => { if ant { o.push('\n') } for (i, l) in grade(x).cel.iter().enumerate() { let v: Vec<String> = l.iter().map(|c| c.map(|(_, _, c)| lista(&c["content"]).iter().map(|p| md_inline(m, p, &mut notas)).collect::<Vec<_>>().join(" ").replace('|', "\\|")).unwrap_or_default()).map(|s| match s.strip_prefix("**").and_then(|r| r.strip_suffix("**")) { Some(r) if i == 0 && !r.contains("**") => r.to_string(), _ => s }).collect(); o += &format!("| {} |\n", v.join(" | ")); if i == 0 { o.push('|'); for c in l.iter() { let al = c.map(|(_, _, c)| t(&c["content"][0]["attrs"], "alin")).unwrap_or_default(); o += match al { "dir" => " ---: |", "centro" => " :---: |", _ => " --- |" } } o.push('\n') } } o.push('\n') }
        "sumario" => o += "[[sumario]]\n\n", _ => {} } ant = l }
    for (i, x) in notas.iter().enumerate() { o += &format!("[^{}]: {x}\n", i + 1) } let mut s = o.trim_end().to_owned(); s.push('\n'); s
}
fn css(c: &Value) -> String {
    let mut s = String::new(); if let Some(f) = c["fonte"].as_str() { s += &format!("font-family:'{}';", f.replace(['\'', '"', '<', ';'], "")) } if let Some(z) = n(c, "tam") { s += &format!("font-size:{z}pt;") } if b(c, "neg") { s += "font-weight:bold;" } if c["neg"] == false { s += "font-weight:normal;" } if b(c, "ita") { s += "font-style:italic;" }
    if let Some(k) = c["cor"].as_str().and_then(cor6) { s += &format!("color:#{k};") } if let Some(k) = c["realce"].as_str().and_then(cor6) { s += &format!("background:#{k};") } let u = c["sub"].as_str().is_some_and(|x| x != "none"); if u || b(c, "tac") { s += &format!("text-decoration:{}{};", if u { "underline " } else { "" }, if b(c, "tac") { "line-through" } else { "" }) } if b(c, "maiusc") { s += "text-transform:uppercase;" } if b(c, "versal") { s += "font-variant:small-caps;" } s
}
pub fn html(m: &Value) -> String {
    let est = &m["attrs"]["estilos"]; let mut notas: Vec<String> = vec![];
    fn bl(m: &Value, est: &Value, v: &Value, c: &mut Contador, ns: &mut Vec<String>) -> String { lista(&v["content"]).iter().map(|x| match t(x, "type") {
        "paragraph" => { let a = &x["attrs"]; let p = par(est, a); let nv = nivel_titulo(est, a).min(6); let tag = if nv > 0 { format!("h{nv}") } else { "p".into() }; let e = a["estilo"].as_str().unwrap_or("Normal"); let mut st = css(&car(est, e, &Value::Null)); let g = |k: &str| n(&p, k).unwrap_or(0.);
            st += &format!("margin:{}pt {}pt {}pt {}pt;line-height:{};text-indent:{}pt;", g("antes"), g("recD"), g("depois"), g("recE"), n(&p, "linha").unwrap_or(1.) * 1.2, g("rec1")); if let Some(k) = p["alin"].as_str() { st += &format!("text-align:{};", match k { "centro" => "center", "dir" => "right", "just" => "justify", _ => "left" }) } if let Some(k) = p["fundo"].as_str().and_then(cor6) { st += &format!("background:#{k};") } if t(&p, "borda").contains("baixo") { st += "border-bottom:1px solid;" }
            let mut s = c.marcador(est, a).map(|k| format!("{} ", esc(&k))).unwrap_or_default();
            for k in lista(&x["content"]) { let ms = lista(&k["marks"]); if ms.iter().any(|z| t(z, "type") == "del") { continue } let q = &k["attrs"]; let mut r = match t(k, "type") { "text" => esc(t(k, "text")), "quebra" => "<br>".into(), "campo" => esc(&campo_texto(m, q, 1, 1)), "equacao" => super::equacao::mathml(t(q, "tex"), b(q, "ex")), "nota" => { ns.push(t(q, "texto").into()); format!("<sup><a href=\"#n{0}\">{0}</a></sup>", ns.len()) }, "desenho" => { let (w, h) = super::desenho::medida(q); let s = super::desenho::svg(&q["o"], w, h, &super::desenho::tema(m), "h"); let x = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" overflow=\"visible\">{s}</svg>"); format!("<img src=\"{}\" width=\"{}\" height=\"{}\" alt=\"{}\">", para_uri("a.svg", x.as_bytes()).unwrap_or_default(), n(q, "w").unwrap_or(0.), n(q, "h").unwrap_or(0.), esc(&if t(q, "alt").is_empty() { super::desenho::texto(&q["o"]) } else { t(q, "alt").to_owned() })) } "imagem" => format!("<img src=\"{}\" width=\"{}\" height=\"{}\" alt=\"{}\">", esc(t(q, "src")), n(q, "w").unwrap_or(0.), n(q, "h").unwrap_or(0.), esc(t(q, "alt"))), "indicador" => format!("<a id=\"{}\"></a>", esc(t(q, "nome"))), _ => String::new() };
                let cs = css(&car(&Value::Null, "", &k["marks"])); if !cs.is_empty() { r = format!("<span style=\"{}\">{r}</span>", esc(&cs)) } for z in ms { match t(z, "type") { "sobr" => r = format!("<sup>{r}</sup>"), "subs" => r = format!("<sub>{r}</sub>"), "link" if href_ok(t(&z["attrs"], "href")) => r = format!("<a href=\"{}\">{r}</a>", esc(t(&z["attrs"], "href"))), _ => {} } } s += &r }
            if s.is_empty() { s = "&nbsp;".into() } format!("<{tag} style=\"{}\">{s}</{tag}>\n", esc(&st)) }
        "table" => format!("<table style=\"border-collapse:collapse\"{}>{}</table>\n", if x["attrs"]["bordas"] == "nenhuma" { "" } else { " border=\"1\" cellpadding=\"5\"" }, lista(&x["content"]).iter().map(|l| format!("<tr>{}</tr>", lista(&l["content"]).iter().map(|k| { let g = if t(k, "type") == "table_header" { "th" } else { "td" }; let a = &k["attrs"]; format!("<{g} colspan=\"{}\" rowspan=\"{}\"{}>{}</{g}>", n(a, "colspan").unwrap_or(1.), n(a, "rowspan").unwrap_or(1.), a["fundo"].as_str().and_then(cor6).map(|c| format!(" style=\"background:#{c}\"")).unwrap_or_default(), bl(m, est, k, c, ns)) }).collect::<String>())).collect::<String>()),
        _ => String::new() }).collect() }
    let c = bl(m, est, m, &mut Contador::default(), &mut notas); let ns: String = notas.iter().enumerate().map(|(i, x)| format!("<p id=\"n{0}\"><sup>{0}</sup> {1}</p>", i + 1, esc(x))).collect();
    format!("<!doctype html><html lang=\"pt-BR\"><head><meta charset=\"utf-8\"><title>{}</title></head><body style=\"max-width:800px;margin:2em auto\">\n{c}{}{ns}</body></html>\n", esc(t(&m["attrs"]["props"], "titulo")), if ns.is_empty() { "" } else { "<hr>" })
}
pub const MODELOS: &[(&str, &str, &str)] = &[
    ("branco", "Documento em branco", ""),
    ("curriculo", "Currículo", "# Seu Nome\n\nCidade, UF · (00) 00000-0000 · email@exemplo.com\n\n---\n\n## Resumo\n\nDuas ou três frases sobre sua experiência e o que você procura.\n\n## Experiência\n\n### Cargo, Empresa\n\n*Mês de ano até o momento*\n\n- Resultado mais importante, com número\n- Responsabilidade principal\n\n### Cargo anterior, Empresa\n\n*Mês de ano a mês de ano*\n\n- Resultado mais importante\n\n## Formação\n\n### Curso, Instituição\n\n*Ano de conclusão*\n\n## Habilidades\n\n- Habilidade 1\n- Habilidade 2\n"),
    ("carta", "Carta", "Seu nome\\\nSeu endereço\n\nCidade, data\n\nNome do destinatário\\\nEndereço do destinatário\n\nPrezado(a) destinatário(a),\n\nEscreva aqui o assunto da carta logo no primeiro parágrafo.\n\nDesenvolva os detalhes no segundo parágrafo.\n\nAtenciosamente,\n\nSeu nome\n"),
    ("relatorio", "Relatório", "# Título do relatório\n\n[[sumario]]\n\n[[quebra]]\n\n# Introdução\n\nContexto e objetivo do relatório.\n\n# Análise\n\n## Dados\n\n| Item | Valor |\n| --- | ---: |\n| Primeiro | 10 |\n| Segundo | 20 |\n\n## Discussão\n\nO que os dados mostram.\n\n# Conclusão\n\nPróximos passos.\n"),
    ("ata", "Ata de reunião", "# Ata de reunião\n\n**Data:** \\\n**Participantes:** \\\n**Pauta:** \n\n## Decisões\n\n1. Decisão\n\n## Tarefas\n\n| Tarefa | Responsável | Prazo |\n| --- | --- | --- |\n| | | |\n"),
    ("convite", "Convite", "# Você está convidado\n\nNome do evento\n\n**Data:** \\\n**Hora:** \\\n**Local:** \n\nConfirme sua presença até a data tal pelo telefone (00) 00000-0000.\n"),
    ("recibo", "Recibo", "# Recibo\n\n**Valor:** R$ 0,00\n\nRecebi de *nome de quem pagou*, CPF ou CNPJ *número*, a quantia de *valor por extenso*, referente a *motivo*.\n\nPara clareza, firmo o presente recibo.\n\nCidade, data\n\n---\n\nNome e documento de quem recebeu\n"),
    ("contrato", "Contrato de prestação de serviço", "# Contrato de prestação de serviço\n\n**Contratante:** nome, documento e endereço.\n\n**Contratado:** nome, documento e endereço.\n\n## 1. Objeto\n\nDescreva o serviço.\n\n## 2. Prazo\n\nInício, fim e entregas.\n\n## 3. Preço e pagamento\n\n| Parcela | Vencimento | Valor |\n| --- | --- | ---: |\n| 1 | | |\n\n## 4. Obrigações das partes\n\n1. Do contratado\n2. Do contratante\n\n## 5. Rescisão\n\nCondições e aviso prévio.\n\n## 6. Foro\n\nCidade e estado.\n\n---\n\nContratante\n\n---\n\nContratado\n"),
    ("proposta", "Proposta comercial", "# Proposta comercial\n\nPreparada para *cliente*\n\n## O que você precisa\n\nResumo do problema do cliente.\n\n## O que propomos\n\n- Entrega principal\n- Entrega adicional\n\n## Investimento\n\n| Item | Quantidade | Valor |\n| --- | ---: | ---: |\n| Serviço | 1 | R$ 0,00 |\n\n## Prazo e validade\n\nProposta válida por 15 dias.\n"),
    ("orcamento", "Orçamento", "# Orçamento\n\n**Cliente:** \\\n**Data:** \\\n**Validade:** \n\n| Descrição | Quantidade | Preço | Total |\n| --- | ---: | ---: | ---: |\n| | | | |\n| | | | |\n\n**Total:** R$ 0,00\n\nCondições de pagamento.\n"),
    ("oficio", "Ofício", "Ofício nº 000/ano\n\nCidade, data\n\nAo Senhor(a)\\\nNome e cargo\n\n**Assunto:** resumo do assunto\n\nSenhor(a) cargo,\n\nTexto do ofício.\n\nRespeitosamente,\n\nNome\\\nCargo\n"),
    ("memorando", "Memorando", "# Memorando\n\n**De:** \\\n**Para:** \\\n**Data:** \\\n**Assunto:** \n\n---\n\nTexto do memorando.\n"),
    ("declaracao", "Declaração", "# Declaração\n\nEu, *nome*, *nacionalidade*, *profissão*, CPF *número*, declaro para os devidos fins que *texto da declaração*.\n\nPor ser verdade, assino.\n\nCidade, data\n\n---\n\nNome\n"),
    ("procuracao", "Procuração", "# Procuração\n\n**Outorgante:** nome, documento e endereço.\n\n**Outorgado:** nome, documento e endereço.\n\n**Poderes:** descreva o que a pessoa pode fazer em seu nome e até quando.\n\nCidade, data\n\n---\n\nAssinatura do outorgante\n"),
    ("projeto", "Plano de projeto", "# Plano de projeto\n\n[[sumario]]\n\n# Objetivo\n\nO que muda quando o projeto terminar.\n\n# Escopo\n\n- Dentro\n- Fora\n\n# Cronograma\n\n| Fase | Início | Fim | Responsável |\n| --- | --- | --- | --- |\n| Planejamento | | | |\n| Execução | | | |\n| Entrega | | | |\n\n# Riscos\n\n| Risco | Impacto | O que fazer |\n| --- | --- | --- |\n| | | |\n"),
    ("tarefas", "Lista de tarefas", "# Lista de tarefas\n\n| Feito | Tarefa | Prazo | Responsável |\n| --- | --- | --- | --- |\n| ☐ | | | |\n| ☐ | | | |\n| ☐ | | | |\n| ☐ | | | |\n"),
    ("agenda", "Agenda da semana", "# Agenda da semana\n\n| Hora | Segunda | Terça | Quarta | Quinta | Sexta |\n| --- | --- | --- | --- | --- | --- |\n| 8h | | | | | |\n| 10h | | | | | |\n| 14h | | | | | |\n| 16h | | | | | |\n"),
    ("artigo", "Trabalho acadêmico", "# Título do trabalho\n\nNome do autor\n\n[[quebra]]\n\n# Resumo\n\nTexto do resumo.\n\n**Palavras-chave:** primeira; segunda; terceira.\n\n[[quebra]]\n\n[[sumario]]\n\n[[quebra]]\n\n# Introdução\n\nTema, problema e objetivos.\n\n# Revisão da literatura\n\nO que já se sabe.\n\n# Metodologia\n\nComo foi feito.\n\n# Resultados\n\nO que foi encontrado.\n\n# Conclusão\n\nO que se conclui.\n\n# Referências\n"),
    ("manual", "Manual de instruções", "# Manual\n\n[[sumario]]\n\n# Antes de começar\n\nO que é preciso ter em mãos.\n\n# Passo a passo\n\n1. Primeiro passo\n2. Segundo passo\n3. Terceiro passo\n\n# Problemas comuns\n\n| Problema | Causa | Solução |\n| --- | --- | --- |\n| | | |\n"),
    ("boletim", "Boletim informativo", "# Boletim informativo\n\nEdição e data\n\n## Destaque\n\nA notícia mais importante em um parágrafo.\n\n## Aconteceu\n\n- Notícia curta\n- Notícia curta\n\n## Próximos eventos\n\n| Data | Evento |\n| --- | --- |\n| | |\n"),
    ("receita", "Receita", "# Nome da receita\n\n**Rendimento:** \\\n**Tempo de preparo:** \n\n## Ingredientes\n\n- Ingrediente\n- Ingrediente\n\n## Modo de fazer\n\n1. Primeiro passo\n2. Segundo passo\n"),
    ("cardapio", "Cardápio", "# Cardápio\n\n## Entradas\n\n| Prato | Preço |\n| --- | ---: |\n| | |\n\n## Principais\n\n| Prato | Preço |\n| --- | ---: |\n| | |\n\n## Bebidas\n\n| Bebida | Preço |\n| --- | ---: |\n| | |\n"),
    ("apresentacao", "Carta de apresentação", "Seu nome\\\nTelefone e e-mail\n\nCidade, data\n\nPrezado(a) recrutador(a),\n\nEscrevo para me candidatar à vaga de *cargo*.\n\nConte em um parágrafo o resultado que mais combina com a vaga.\n\nFico à disposição para conversar.\n\nAtenciosamente,\n\nSeu nome\n"),
    ("certificado", "Certificado", "# Certificado\n\nCertificamos que\n\n**Nome do participante**\n\nconcluiu o curso *nome do curso*, com carga de *número* horas.\n\nCidade, data\n\n---\n\nNome e cargo\n"),
];
pub fn modelo(id: &str) -> Result<Value> {
    let Some(x) = MODELOS.iter().find(|m| m.0 == id) else { bail!("modelo desconhecido: {id}") }; if id == "branco" { return Ok(doc_vazio()) }
    let mut m = de_markdown(x.2); if !["carta", "oficio", "apresentacao"].contains(&id) { m["content"][0]["attrs"]["estilo"] = json!("Titulo") } m["attrs"]["props"]["titulo"] = json!(x.1); Ok(m)
}
