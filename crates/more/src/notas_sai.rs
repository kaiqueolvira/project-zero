//! Notas: exportação em página da web, arquivo único, texto, Markdown, Word, PDF e XPS.
use crate::{base::*, notas::{base_da, html_md, ler, ordem, pag_texto}};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{s, Ctx};
use std::io::Write;

pub const FORMATOS: &[&str] = &["html", "mht", "md", "txt", "docx", "pdf", "xps", "one"];
const CSS: &str = "body{font:15px/1.5 'Segoe UI',sans-serif;margin:32px;color:#1f1f1f}section{position:relative;margin:12px 0 40px}.cx{position:absolute}.cx img{max-width:100%}svg.tinta{position:absolute;inset:0;width:100%;height:100%;pointer-events:none;overflow:visible}table{border-collapse:collapse}td,th{border:1px solid #bbb;padding:4px 8px}p{margin:2px 0}[data-rotulo]::before{content:'['attr(data-rotulo)'] ';color:#6b4fa0;font-size:12px}[data-feita='1']{text-decoration:line-through}";
fn rotulo(v: &Value, m: &str) -> String { if let Ok(x) = ver(v, "marcas", m) { return txt(x, "nome").into() } match m { "definicao" => "definição", "critico" => "crítico", "endereco" => "endereço", "musica" => "música", "reuniao" => "reunião", "email" => "e-mail", "prioridade1" => "prioridade 1", "prioridade2" => "prioridade 2", x => x }.into() }
fn com_rotulos(v: &Value, h: &str) -> String { let mut o = String::new(); let mut r = h; while let Some(i) = r.find("data-marca=\"") { let f = i + 12 + r[i + 12..].find('"').unwrap_or(r.len() - i - 12); o.push_str(&r[..f]); o.push_str(&format!("\" data-rotulo=\"{}", esc(&r[i + 12..f].split(' ').filter(|x| !x.is_empty()).map(|m| rotulo(v, m)).collect::<Vec<_>>().join(", ")))); r = &r[f..]; } o + r }
/// A tinta da página em SVG, com a pressão virando espessura.
pub fn tinta_svg(p: &Value) -> String {
    linhas(p, "tracos").iter().map(|t| { let n: Vec<f64> = linhas(t, "p").iter().filter_map(Value::as_f64).collect(); let e = num(t, "e", 2.); let cor = match txt(t, "ef") { "ouro" => "#b8860b", "prata" => "#8a929b", "lava" => "#d6452b", "oceano" => "#0e6fb8", "galaxia" => "#5b3fa8", "arcoiris" => "#b03a9b", _ => txt(t, "cor") }; let op = if sim(t, "m") { " opacity=\".4\"" } else { "" };
        let pr: Vec<f64> = linhas(t, "pr").iter().filter_map(Value::as_f64).collect(); let q: Vec<&[f64]> = n.chunks_exact(2).collect();
        if pr.len() == q.len() && q.len() > 1 { q.windows(2).enumerate().map(|(i, w)| format!("<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{cor}\" stroke-width=\"{:.2}\" stroke-linecap=\"round\"{op}/>", w[0][0], w[0][1], w[1][0], w[1][1], e * (0.4 + 1.2 * (pr[i] + pr[i + 1]) / 2.))).collect::<String>() }
        else if q.len() == 1 { format!("<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{cor}\"{op}/>", q[0][0], q[0][1], e / 2.) }
        else { format!("<polyline points=\"{}\" fill=\"none\" stroke=\"{cor}\" stroke-width=\"{e}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"{op}/>", q.iter().map(|q| format!("{},{}", q[0], q[1])).collect::<Vec<_>>().join(" ")) } }).collect()
}
fn tamanho(p: &Value) -> (f64, f64) { let (mut l, mut a) = linhas(p, "caixas").iter().fold((600f64, base_da(p).max(120.)), |m, x| (m.0.max(num(x, "x", 0.) + num(x, "l", 480.)), m.1)); for t in linhas(p, "tracos") { for q in linhas(t, "p").chunks_exact(2) { l = l.max(q[0].as_f64().unwrap_or(0.) + 10.); a = a.max(q[1].as_f64().unwrap_or(0.) + 20.); } } (l + 10., a + 20.) }
fn conteudo(c: &Ctx, v: &Value, x: &Value) -> String { match txt(x, "tipo") { "texto" => com_rotulos(v, &embutir(c, txt(x, "html"))), "imagem" => format!("<img alt=\"{}\" style=\"width:100%\" src=\"{}\">", esc(txt(x, "alt")), data_uri(c, txt(x, "anexo")).unwrap_or_default()), _ => format!("📎 {}", esc(txt(x, "nome"))) } }
fn cabeca(p: &Value) -> String { if sim(p, "sem_titulo") { return String::new() } let d = datahora(txt(p, "criada")).map(|d| d.format("%d/%m/%Y %H:%M").to_string()).unwrap_or_default(); format!("<h1>{}</h1><small>{d}</small>", esc(txt(p, "titulo"))) }
/// A página como na tela: cada caixa no lugar e a tinta por cima.
fn livre(c: &Ctx, v: &Value, p: &Value) -> String { let (l, a) = tamanho(p); let cx: String = linhas(p, "caixas").iter().map(|x| format!("<div class=\"cx\" style=\"left:{}px;top:{}px;width:{}px{}\">{}</div>", num(x, "x", 0.), num(x, "y", 0.), num(x, "l", 480.), if sim(x, "fundo") { ";z-index:-1" } else { "" }, conteudo(c, v, x))).collect(); format!("{}<section style=\"width:{l}px;height:{a}px\">{cx}<svg class=\"tinta\">{}</svg></section>", cabeca(p), tinta_svg(p)) }
/// A página em sequência, de cima para baixo, para formatos sem posição livre. A tinta entra como imagem.
fn corrido(c: &Ctx, v: &Value, p: &Value) -> String { let t = tinta_svg(p); let (l, a) = tamanho(p); let im = if t.is_empty() { String::new() } else { png_de_svg(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{l}\" height=\"{a}\">{t}</svg>"), 1.).map(|b| format!("<p><img src=\"data:image/png;base64,{}\" width=\"{}\"></p>", b64(&b), l.min(620.))).unwrap_or_default() }; format!("{}{}{im}", cabeca(p), ordem(p).iter().map(|x| if txt(x, "tipo") == "texto" { conteudo(c, v, x) } else { format!("<p>{}</p>", conteudo(c, v, x)) }).collect::<String>()) }
fn papel(p: &Value) -> (f64, f64, [f64; 4]) { let q = &p["papel"]; let (l, a) = match txt(q, "tam") { "a5" => (148., 210.), "a3" => (297., 420.), "carta" => (215.9, 279.4), "oficio" => (215.9, 355.6), "cartao" => (76.2, 127.), "livre" => (num(q, "l", 210.), num(q, "a", 297.)), _ => (210., 297.) }; let m = linhas(q, "margens"); let m = |i: usize| m.get(i).and_then(Value::as_f64).unwrap_or(12.); let (l, a) = if sim(q, "deitado") { (a, l) } else { (l, a) }; (l, a, [m(0), m(1), m(2), m(3)]) }
/// Cada página de notas começa em folha nova, encolhida para caber na largura do papel dela.
fn pdf(c: &Ctx, v: &Value, ps: &[&Value]) -> Result<Vec<u8>> {
    let mut o = vec![]; for g in ps.chunk_by(|a, b| papel(a) == papel(b)) { let (l, a, m) = papel(g[0]); let util = (l - m[1] - m[3]).max(20.) * 96. / 25.4;
        let h: String = g.iter().map(|p| format!("<div style=\"break-after:page;zoom:{:.3}\">{}</div>", (util / tamanho(p).0).min(1.), livre(c, v, p))).collect();
        o.push((pdf_de_html(&format!("<style>{CSS} body{{margin:0}} @page{{margin:{}mm {}mm {}mm {}mm!important}} body>div:last-child{{break-after:auto!important}}</style>{h}", m[0], m[1], m[2], m[3]), l, a)?, None)); }
    if o.len() == 1 { return Ok(o.remove(0).0) } crate::arquivos_pdf::juntar(&o)
}
fn mht(nome: &str, html: &str) -> String {
    let lim = format!("----=_notas_{}", id()); let mut partes = String::new(); let mut o = String::new(); let mut r = html; let mut n = 0;
    while let Some(i) = r.find("src=\"data:") { let f = i + 5 + r[i + 5..].find('"').unwrap_or(r.len() - i - 5); let u = &r[i + 10..f]; if let Some((t, d)) = u.split_once(";base64,") { n += 1; o.push_str(&r[..i]); o.push_str(&format!("src=\"file:///notas/imagem{n}\"")); partes += &format!("--{lim}\r\nContent-Type: {t}\r\nContent-Transfer-Encoding: base64\r\nContent-Location: file:///notas/imagem{n}\r\n\r\n{}\r\n\r\n", quebra76(d)); } else { o.push_str(&r[..=f]); } r = &r[f + 1..]; } o.push_str(r);
    format!("From: <Notas>\r\nSubject: =?utf-8?B?{}?=\r\nMIME-Version: 1.0\r\nContent-Type: multipart/related; type=\"text/html\"; boundary=\"{lim}\"\r\n\r\n--{lim}\r\nContent-Type: text/html; charset=\"utf-8\"\r\nContent-Transfer-Encoding: base64\r\nContent-Location: file:///notas/pagina.html\r\n\r\n{}\r\n\r\n{partes}--{lim}--\r\n", b64(nome.as_bytes()), quebra76(&b64(o.as_bytes())))
}
fn quebra76(t: &str) -> String { t.as_bytes().chunks(76).map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join("\r\n") }
/// XPS com cada folha como imagem: abre em qualquer leitor, sem depender das fontes da máquina.
fn xps(b: &[u8]) -> Result<Vec<u8>> {
    let n = crate::arquivos_pdf::abrir(b)?.get_pages().len() as u32; if n > 200 { bail!("são {n} folhas; o limite do XPS é 200") } let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![])); let op = zip::write::SimpleFileOptions::default(); let mut põe = |nome: &str, d: &[u8]| -> Result<()> { z.start_file(nome, op)?; z.write_all(d)?; Ok(()) };
    põe("[Content_Types].xml", br#"<?xml version="1.0" encoding="utf-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="png" ContentType="image/png"/><Default Extension="fdseq" ContentType="application/vnd.ms-package.xps-fixeddocumentsequence+xml"/><Default Extension="fdoc" ContentType="application/vnd.ms-package.xps-fixeddocument+xml"/><Default Extension="fpage" ContentType="application/vnd.ms-package.xps-fixedpage+xml"/></Types>"#)?;
    põe("_rels/.rels", br#"<?xml version="1.0" encoding="utf-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="R0" Type="http://schemas.microsoft.com/xps/2005/06/fixedrepresentation" Target="/F.fdseq"/></Relationships>"#)?;
    põe("F.fdseq", br#"<?xml version="1.0" encoding="utf-8"?><FixedDocumentSequence xmlns="http://schemas.microsoft.com/xps/2005/06"><DocumentReference Source="/D/1/F.fdoc"/></FixedDocumentSequence>"#)?; let mut l = String::new();
    for i in 1..=n { let x = crate::arquivos_pdf::pagina_png(b, i, 1600)?; let (w, h) = (u32::from_be_bytes(x[16..20].try_into()?) as f64, u32::from_be_bytes(x[20..24].try_into()?) as f64); let (pw, ph) = (816., (816. * h / w).round()); põe(&format!("D/1/P/{i}.png"), &x)?; l += &format!("<PageContent Source=\"P/{i}.fpage\"/>");
        põe(&format!("D/1/P/{i}.fpage"), format!("<?xml version=\"1.0\" encoding=\"utf-8\"?><FixedPage xmlns=\"http://schemas.microsoft.com/xps/2005/06\" Width=\"{pw}\" Height=\"{ph}\" xml:lang=\"pt-BR\"><Path Data=\"M 0,0 L {pw},0 {pw},{ph} 0,{ph} Z\"><Path.Fill><ImageBrush ImageSource=\"/D/1/P/{i}.png\" Viewbox=\"0,0,{w},{h}\" ViewboxUnits=\"Absolute\" Viewport=\"0,0,{pw},{ph}\" ViewportUnits=\"Absolute\" TileMode=\"None\"/></Path.Fill></Path></FixedPage>").as_bytes())?;
        põe(&format!("D/1/P/_rels/{i}.fpage.rels"), format!("<?xml version=\"1.0\" encoding=\"utf-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"R1\" Type=\"http://schemas.microsoft.com/xps/2005/06/required-resource\" Target=\"/D/1/P/{i}.png\"/></Relationships>").as_bytes())?; }
    põe("D/1/F.fdoc", format!("<?xml version=\"1.0\" encoding=\"utf-8\"?><FixedDocument xmlns=\"http://schemas.microsoft.com/xps/2005/06\">{l}</FixedDocument>").as_bytes())?; drop(põe); Ok(z.finish()?.into_inner())
}
pub fn exportar(c: &Ctx, a: &Value) -> Result<Value> {
    let v = ler(c)?; let f = s(a, "formato")?; if !FORMATOS.contains(&f) { bail!("formato inválido. Use {}", FORMATOS.join(", ")) }
    let trancou = |x: &Value| -> Result<()> { if sim(x, "trancada") { bail!("a seção '{}' está trancada; abra com a senha primeiro", txt(x, "nome")) } Ok(()) };
    let (nome, ps): (String, Vec<&Value>) = if a["ids"].is_array() { let q = linhas(a, "ids"); let l: Vec<&Value> = linhas(&v, "paginas").iter().filter(|p| q.contains(&p["id"])).collect(); if l.is_empty() { bail!("nenhuma página encontrada") } (txt(l[0], "titulo").into(), l) } else { let i = s(a, "id")?;
        if let Ok(p) = ver(&v, "paginas", i) { (txt(p, "titulo").into(), vec![p]) }
        else if let Ok(x) = ver(&v, "secoes", i) { trancou(x)?; (txt(x, "nome").into(), linhas(&v, "paginas").iter().filter(|p| p["secao"] == i).collect()) }
        else { let b = ver(&v, "blocos", i).map_err(|_| anyhow!("não achei essa página, seção ou bloco"))?; for x in linhas(&v, "secoes").iter().filter(|x| x["bloco"] == i) { trancou(x)? } (txt(b, "nome").into(), linhas(&v, "paginas").iter().filter(|p| ver(&v, "secoes", txt(p, "secao")).is_ok_and(|x| x["bloco"] == i)).collect()) } };
    if ps.is_empty() { bail!("não há páginas para exportar") } let nome = if nome.trim().is_empty() { "Sem título".into() } else { nome }; let web = || pagina(&nome, CSS, &ps.iter().map(|p| livre(c, &v, p)).collect::<String>());
    let o = match f {
        "txt" => ps.iter().map(|p| format!("{}\n\n{}", txt(p, "titulo"), pag_texto(p))).collect::<Vec<_>>().join("\n\n----\n\n").into_bytes(),
        "md" => ps.iter().map(|p| format!("{} {}\n\n{}", "#".repeat(1 + num(p, "nivel", 0.0) as usize), txt(p, "titulo"), ordem(p).iter().map(|c| if txt(c, "tipo") == "texto" { html_md(txt(c, "html")) } else { format!("*[{}]*", txt(c, "nome")) }).collect::<Vec<_>>().join("\n\n"))).collect::<Vec<_>>().join("\n\n---\n\n").into_bytes(),
        "html" => web().into_bytes(), "mht" => mht(&nome, &web()).into_bytes(), "pdf" => pdf(c, &v, &ps)?, "xps" => xps(&pdf(c, &v, &ps)?)?,
        "one" => crate::notas_one::fazer(c, &v, &ps, &nome, &std::env::var("USERNAME").unwrap_or_else(|_| "Autor".into()), |p| { let t = tinta_svg(p); let (l, a) = tamanho(p); if t.is_empty() { return None } png_de_svg(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{l}\" height=\"{a}\">{t}</svg>"), 1.).ok().map(|b| (b, l as f32)) })?,
        _ => { let h = pagina(&nome, "", &ps.iter().map(|p| corrido(c, &v, p)).collect::<Vec<_>>().join("<hr>")); let m = so_core::outro_app("texto", "importar", &json!({"nome":format!("{nome}.html"),"dados":b64(h.as_bytes())}))?; let r = so_core::outro_app("texto", "exportar", &json!({"modelo":m.get("modelo").unwrap_or(&m),"formato":"docx"}))?; de_b64(r["base64"].as_str().or(r["dados"].as_str()).ok_or_else(|| anyhow!("o app Texto não devolveu o arquivo"))?)? }
    };
    saida(a, &format!("{nome}.{f}"), &o)
}
