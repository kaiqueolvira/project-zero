//! A publicação por e-mail: página ou publicação no corpo da mensagem, ou como anexo, com ou sem mala direta.
use super::*;
use crate::email;
const FORMAS: [&str; 5] = ["pagina", "publicacao", "publi", "pdf", "xps"];
fn nome_arq(s: &str) -> String { let x: String = s.chars().map(|c| if "<>:\"/\\|?*".contains(c) || c.is_control() { '_' } else { c }).take(80).collect(); if x.trim().is_empty() { "Publicação".into() } else { x.trim().into() } }
/// Completa a mensagem com o conteúdo pedido.
fn conteudo(c: &Ctx, d: &Value, tipo: &str, a: &Value, m: &mut Value) -> Result<()> {
    if matches!(tipo, "publi" | "pdf" | "xps") { let r = exportar(c, &json!({"modelo":d,"formato":tipo}))?; m["anexos"] = json!([{"nome":format!("{}.{tipo}", nome_arq(t(&d["props"], "titulo"))),"dados":r["dados"]}]); return Ok(()) }
    let total = lista(&d["paginas"]).len(); let quais: Vec<usize> = if tipo == "pagina" { let i = a["pagina"].as_u64().unwrap_or(1) as usize; if i == 0 || i > total { bail!("a publicação não tem a página {i}") } vec![i] } else { (1..=total).collect() };
    if quais.len() > 20 { bail!("são {} páginas no corpo da mensagem; mande como PDF", quais.len()) }
    let (w, h) = medida(d); let (pw, ph) = ((w * 96. / 72.).round(), (h * 96. / 72.).round()); let corpo = t(m, "corpo").to_string(); let mut html = String::from("<!doctype html><html lang=\"pt-BR\"><head><meta charset=\"utf-8\"></head><body>"); for l in corpo.lines() { html += &format!("<p>{}</p>", k::esc(l)) } let mut puro = corpo.clone(); let mut im = vec![];
    let ps = saida::paginas(d, &json!({"modo":"paginas","paginas":quais}))?.0; for (i, p) in quais.iter().zip(&ps) {
        let mut so = d.clone(); so["paginas"] = json!([d["paginas"][*i - 1]]); let tx = texto_de(&so); let tx = tx.split_once("---\r\n\r\n").map_or("", |x| x.1).replace('\u{FFFC}', ""); let alt = tx.split_whitespace().collect::<Vec<_>>().join(" "); puro += &format!("\r\n\r\n{}", tx.trim()); let mut mapa = String::new();
        for l in &p.links { let u = l.4.trim(); let b = u.to_lowercase(); if ["http://", "https://", "mailto:", "tel:"].iter().any(|x| b.starts_with(x)) { let z = 96. / 72.; mapa += &format!("<area shape=\"rect\" coords=\"{:.0},{:.0},{:.0},{:.0}\" href=\"{}\" alt=\"Link\">", l.0 * z, l.1 * z, (l.0 + l.2) * z, (l.1 + l.3) * z, k::esc(u)) } }
        html += &format!("<img src=\"cid:pagina{i}\" width=\"{pw}\" height=\"{ph}\" alt=\"{}\" style=\"display:block;border:0;margin:0 0 12px\"{}>", k::esc(&alt), if mapa.is_empty() { String::new() } else { format!(" usemap=\"#m{i}\"") }); if !mapa.is_empty() { html += &format!("<map name=\"m{i}\">{mapa}</map>") } im.push(json!({"id":format!("pagina{i}"),"dados":k::para_b64(&k::png(&p.svg, 2.)?)})) }
    m["html"] = json!(html + "</body></html>"); m["corpo"] = json!(puro.trim()); m["imagens"] = json!(im); Ok(())
}
pub fn enviar(c: &Ctx, a: &Value) -> Result<Value> {
    let d = modelo(c, a)?; let tipo = s(a, "tipo")?; if !FORMAS.contains(&tipo) { bail!("tipo desconhecido: {tipo}. Use {}", FORMAS.join(", ")) } let col = t(a, "coluna");
    if col.is_empty() { let mut m = json!({}); for k in ["para", "cc", "cco", "assunto", "corpo", "caminho", "substituir", "abrir"] { m[k] = a[k].clone() } if t(&m, "assunto").is_empty() { m["assunto"] = d["props"]["titulo"].clone() } conteudo(c, &d, tipo, a, &mut m)?; return email::entrega(c, &m) }
    // Mala direta: uma mensagem por registro incluído, só com os dados dele.
    let ma = d["mala"].clone(); let cols = lista(&ma["cols"]); let pos = cols.iter().position(|x| x == col).ok_or_else(|| anyhow!("a lista não tem a coluna {col}"))?; let fora = lista(&ma["fora"]); let puro = |v: &Value| v.as_str().map(String::from).unwrap_or_else(|| if v.is_null() { String::new() } else { v.to_string() }); let (mut z, mut sem) = (vec![], vec![]);
    for (i, l) in lista(&ma["linhas"]).iter().enumerate() { if fora.iter().any(|f| f.as_u64() == Some(i as u64)) { continue } let para = puro(&l[pos]); if !para.contains('@') { sem.push(i + 1); continue }
        let mut x = d.clone(); x["mala"]["linhas"] = json!([l]); x["mala"]["fora"] = json!([]); let x = mescla(&x, &json!({}))?; let troca = |k: &str| { let mut s = t(a, k).to_string(); for (j, c) in cols.iter().enumerate() { let c = puro(c); let v = puro(&l[j]); s = s.replace(&format!("{{{{{c}}}}}"), &v).replace(&format!("«{c}»"), &v) } s };
        let mut m = json!({"para":para,"cc":a["cc"],"cco":a["cco"],"assunto":troca("assunto"),"corpo":troca("corpo")}); if t(&m, "assunto").is_empty() { m["assunto"] = d["props"]["titulo"].clone() } conteudo(c, &x, tipo, a, &mut m)?; z.push((format!("{:03} {}.eml", i + 1, nome_arq(&para)), email::monta(&m)?)) }
    if z.is_empty() { bail!("nenhum registro incluído tem e-mail na coluna {col}") } if a["abrir"] == true { let mut r = email::abre_varios(c, &z)?; r["sem_endereco"] = json!(sem.len()); return Ok(r) } let n = z.len(); let mut r = k::entregar(&json!({"caminho":a["caminho"],"substituir":a["substituir"]}), "zip", k::fechar_zip(&z)?)?; r["mensagens"] = json!(n); r["sem_endereco"] = json!(sem.len()); r["registros_sem_endereco"] = json!(sem); Ok(r)
}
