//! Gráfico vinculado: os dados vêm de um intervalo de uma planilha no disco e podem ser atualizados quando ela muda.
//! `g.vinc = {cam, aba, faixa, quando}`. No .pptx vai como vínculo externo, no formato do PowerPoint.
use crate::{comum::{self as k, filho, lista, t, texto_de, xml, Partes}, planilha::{formula::{a1, le_ref, le_ref_aba, P, V}, le, livro::Livro}};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};

fn livro(cam: &str) -> Result<Livro> {
    let p = std::path::Path::new(cam); if !p.is_absolute() { bail!("informe o caminho completo da planilha") } if !p.is_file() { bail!("a planilha não foi encontrada: {cam}") } let d = k::ler_arquivo(p)?;
    match p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase().as_str() { "xlsx" | "xlsm" => Ok(le::ler(&d)?.0), "csv" | "txt" => le::csv(&d, None), "tsv" => le::csv(&d, Some('\t')), x => bail!("não dá para vincular um arquivo .{x}; use .xlsx, .xlsm, .csv ou .tsv") }
}
/// Lê o intervalo. Sem `faixa`, usa a área preenchida da planilha.
pub fn busca(a: &Value) -> Result<Value> {
    let cam = so_core::s(a, "caminho")?.trim().trim_matches('"').to_string(); let l = livro(&cam)?; let nome = t(a, "planilha"); let i = if nome.is_empty() { l.abas.iter().position(|x| !x.cel.is_empty()).unwrap_or(0) } else { l.abas.iter().position(|x| x.nome.eq_ignore_ascii_case(nome)).ok_or_else(|| anyhow!("a planilha '{nome}' não existe nesse arquivo"))? };
    let ab = &l.abas[i]; let f = t(a, "faixa").trim(); let (z, q): (P, P) = if f.is_empty() { let u = ab.usado(); ((ab.cel.keys().map(|p| p.0).min().unwrap_or(0), ab.cel.keys().map(|p| p.1).min().unwrap_or(0)), u) } else { let r = le_ref(&f.replace('$', "").to_uppercase()).ok_or_else(|| anyhow!("intervalo inválido: {f}. Exemplo: A1:D5"))?; (r.a, r.b) };
    if q.0 <= z.0 || q.1 <= z.1 { bail!("o intervalo precisa de uma linha de títulos, uma coluna de categorias e os números") } if q.0 - z.0 > 2000 || q.1 - z.1 > 255 { bail!("o intervalo é grande demais para um gráfico") }
    let dados: Vec<Vec<Value>> = (z.0..=q.0).map(|r| (z.1..=q.1).map(|c| match ab.valor((r, c)) { V::Vazio => json!(""), V::N(x) if r > z.0 && c > z.1 => json!(x), _ => json!(l.mostra(i, (r, c))) }).collect()).collect();
    Ok(json!({"dados":dados,"vinc":{"cam":cam,"aba":ab.nome,"faixa":format!("{}:{}", a1(z), a1(q)),"quando":quando(&cam)},"planilhas":l.abas.iter().map(|x| &x.nome).collect::<Vec<_>>()}))
}
fn quando(c: &str) -> Option<u64> { std::fs::metadata(c).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs()) }

fn sem_embutido(p: &mut super::grava::Pac, kk: usize) { let n = format!("ppt/embeddings/dados{kk}.xlsx"); p.partes.retain(|x| x.0 != n); }
/// Troca a planilha embutida do gráfico `kk` pelo vínculo externo. Com séries escondidas as colunas não batem: aí fica a cópia embutida.
pub fn grava(p: &mut super::grava::Pac, o: &Value, kk: usize) {
    let v = &o["g"]["vinc"]; let (cam, aba) = (t(v, "cam"), t(v, "aba")); let Some(z) = le_ref(t(v, "faixa")) else { return }; if cam.is_empty() || lista(&o["g"]["series"]).iter().any(|s| s["oculta"] == true) || !lista(&o["g"]["ocCats"]).is_empty() { return }
    let nx = format!("ppt/charts/chart{kk}.xml"); let nr = format!("ppt/charts/_rels/chart{kk}.xml.rels"); if !p.partes.iter().any(|x| x.0 == nx) || !p.partes.iter().any(|x| x.0 == nr) { return }
    let arq = std::path::Path::new(cam).file_name().and_then(|x| x.to_str()).unwrap_or("").to_string(); let pre = format!("[{arq}]{aba}"); let pre = if pre.chars().all(|c| c.is_alphanumeric() || "[]._".contains(c)) { pre } else { format!("'{}'", pre.replace('\'', "''")) };
    let cel = regex::Regex::new(r"\$([A-Z]{1,3})\$(\d+)").unwrap(); let re = regex::Regex::new(r"<c:f>'?Dados'?!([^<]*)</c:f>").unwrap();
    let anda = |s: &str| cel.replace_all(s, |c: &regex::Captures| match le_ref(&format!("{}{}", &c[1], &c[2])) { Some(r) => { let q = a1((r.a.0 + z.a.0, r.a.1 + z.a.1)); let i = q.find(|x: char| x.is_ascii_digit()).unwrap_or(0); format!("${}${}", &q[..i], &q[i..]) } None => c[0].to_string() }).into_owned();
    for (n, d) in p.partes.iter_mut() { if *n == nx { let s = String::from_utf8_lossy(d).into_owned(); *d = re.replace_all(&s, |c: &regex::Captures| format!("<c:f>{}!{}</c:f>", k::esc(&pre), anda(&c[1]))).into_owned().into_bytes(); } else if *n == nr { let s = String::from_utf8_lossy(d).into_owned(); let r = regex::Regex::new(r#"Type="[^"]*/package" Target="[^"]*""#).unwrap(); let novo = format!("Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/oleObject\" Target=\"{}\" TargetMode=\"External\"", k::esc(&format!("file:///{cam}"))); *d = r.replace(&s, regex::NoExpand(&novo)).into_owned().into_bytes(); } }
    sem_embutido(p, kk)
}
/// O vínculo guardado no arquivo, se houver. Só o caminho é lido: nada é aberto sem a pessoa pedir.
pub fn le(ps: &Partes, parte: &str) -> Option<Value> {
    let d = xml(texto_de(ps, parte)?).ok()?; let r = d.root_element(); let e = filho(r, "externalData")?; let id = e.attributes().find(|a| a.name() == "id")?.value().to_string(); let rs = k::rels(ps, parte); let (alvo, _, fora) = rs.get(&id)?; if !*fora { return None }
    let cam = alvo.trim_start_matches("file:///").replace("%20", " ").replace('/', "\\"); let (mut aba, mut q): (String, Option<(P, P)>) = (String::new(), None);
    for f in r.descendants().filter(|x| x.is_element() && x.tag_name().name() == "f") { let Some(x) = f.text().and_then(|s| le_ref_aba(&s.replace('$', ""))) else { continue }; if let Some(n) = &x.aba { aba = n.rsplit(']').next().unwrap_or(n).to_string() } q = Some(match q { None => (x.a, x.b), Some((a, b)) => ((a.0.min(x.a.0), a.1.min(x.a.1)), (b.0.max(x.b.0), b.1.max(x.b.1))) }) }
    let (a, b) = q?; Some(json!({"cam":cam,"aba":aba,"faixa":format!("{}:{}", a1(a), a1(b))}))
}

#[cfg(test)] mod prova {
    use super::*;
    #[test] fn grafico_vinculado() {
        let dir = std::env::temp_dir().join(format!("so-vinc-{}", std::process::id())); std::fs::create_dir_all(&dir).unwrap(); let c = dir.join("vendas do mês.csv"); std::fs::write(&c, "x;x;x;x\nx;Mês;Um;Dois\nx;Jan;10;4\nx;Fev;20;8\n").unwrap(); let cam = c.to_str().unwrap();
        let r = busca(&json!({"caminho":cam,"faixa":"B2:D4"})).unwrap(); assert_eq!(r["dados"], json!([["Mês","Um","Dois"],["Jan",10.0,4.0],["Fev",20.0,8.0]])); assert!(busca(&json!({"caminho":cam,"faixa":"B2"})).is_err()); assert!(busca(&json!({"caminho":"x.csv"})).is_err());
        let mut d = crate::slides::padrao::modelo("branco").unwrap_or_else(|_| panic!()); d["slides"][0]["objs"] = json!([{"id":"o2","tipo":"grafico","x":50,"y":50,"w":300,"h":200,"dados":r["dados"],"g":{"sub":"coluna","vinc":r["vinc"]}}]);
        let z = crate::slides::grava::grava(&d).unwrap(); let ps = k::abrir_zip(&z).unwrap(); let x = texto_de(&ps, "ppt/charts/chart1.xml").unwrap(); assert!(x.contains("$C$3:$C$4") && x.contains("[vendas do mês.csv]"), "{}", &x[..x.len().min(1500)]); assert!(texto_de(&ps, "ppt/charts/_rels/chart1.xml.rels").unwrap().contains("TargetMode=\"External\"")); assert!(!ps.keys().any(|n| n.contains("embeddings/dados1")));
        let v = le(&ps, "ppt/charts/chart1.xml").unwrap(); assert_eq!((t(&v, "cam"), t(&v, "faixa")), (cam, "B2:D4")); std::fs::remove_dir_all(&dir).ok();
    }
}
