//! Tabelas de um PDF, pela posição do texto na página.
use pdf_extract::{output_doc_page, Document, MediaBox, OutputDev, OutputError, Transform};
#[derive(Default)] struct Letras { v: Vec<(f64, f64, f64, f64, String)>, alt: f64 }
impl OutputDev for Letras {
    fn begin_page(&mut self, _: u32, m: &MediaBox, _: Option<(f64, f64, f64, f64)>) -> Result<(), OutputError> { self.alt = m.ury; self.v.clear(); Ok(()) } fn end_page(&mut self) -> Result<(), OutputError> { Ok(()) }
    fn output_character(&mut self, t: &Transform, w: f64, _: f64, f: f64, s: &str) -> Result<(), OutputError> { let k = (t.m21 * t.m21 + t.m22 * t.m22).sqrt(); let h = (t.m11 * t.m11 + t.m12 * t.m12).sqrt(); self.v.push((t.m31, self.alt - t.m32, w * f * h, f * k, s.to_owned())); Ok(()) }
    fn begin_word(&mut self) -> Result<(), OutputError> { Ok(()) } fn end_word(&mut self) -> Result<(), OutputError> { Ok(()) } fn end_line(&mut self) -> Result<(), OutputError> { Ok(()) }
}
/// Pedaço de texto: começo, fim e conteúdo.
type Ped = (f64, f64, String);
pub struct Pagina { pub linhas: Vec<Vec<Option<String>>>, pub tabelas: Vec<Vec<Vec<Option<String>>>> }
fn grade(ls: &[Vec<Ped>]) -> Vec<Vec<Option<String>>> {
    // junta as faixas que se tocam: cada faixa é uma coluna
    let mut f: Vec<(f64, f64)> = ls.iter().flatten().map(|p| (p.0, p.1)).collect(); f.sort_by(|a, b| a.0.total_cmp(&b.0)); let mut c: Vec<(f64, f64)> = vec![]; for (a, b) in f { match c.last_mut() { Some(u) if a < u.1 + 1.0 => u.1 = u.1.max(b), _ => c.push((a, b)) } }
    ls.iter().map(|l| { let mut o: Vec<Option<String>> = vec![None; c.len()]; for p in l { let i = c.iter().position(|q| p.0 >= q.0 - 0.01 && p.0 <= q.1 + 0.01).unwrap_or(0); match &mut o[i] { Some(s) => { s.push(' '); *s += &p.2 } x => *x = Some(p.2.clone()) } } o }).collect()
}
pub fn le(b: &[u8], de: u32, ate: Option<u32>) -> Result<Vec<(u32, Pagina)>, String> {
    let b = b.to_vec(); std::panic::catch_unwind(move || -> Result<_, String> { let d = Document::load_mem(&b).map_err(|e| format!("não consegui abrir o PDF: {e}"))?; if d.is_encrypted() { return Err("o PDF está protegido por senha".into()) } let mut o = vec![];
        for n in d.get_pages().into_keys().filter(|n| *n >= de && ate.is_none_or(|a| *n <= a)) { let mut l = Letras::default(); output_doc_page(&d, &mut l, n).map_err(|e| format!("não consegui ler a página {n}: {e}"))?; let mut v = l.v; v.sort_by(|a, b| a.1.total_cmp(&b.1)); let mut ls: Vec<Vec<(f64, f64, f64, f64, String)>> = vec![]; for x in v { match ls.last_mut() { Some(u) if (x.1 - u[0].1).abs() < (x.3.max(u[0].3) * 0.45).max(1.0) => u.push(x), _ => ls.push(vec![x]) } }
            let mut ped: Vec<(f64, f64, Vec<Ped>)> = vec![]; for mut l in ls { l.sort_by(|a, b| a.0.total_cmp(&b.0)); let (y, h) = (l[0].1, l[0].3); let mut p: Vec<Ped> = vec![]; for x in l { let v = x.4.trim().is_empty(); match p.last_mut() { Some(u) if x.0 - u.1 < x.3 * 0.9 => { if x.0 - u.1 > x.3 * 0.18 && !u.2.ends_with(' ') { u.2.push(' ') } if !v { u.2 += &x.4; u.1 = x.0 + x.2 } else if !u.2.ends_with(' ') { u.2.push(' ') } } _ if v => {} _ => p.push((x.0, x.0 + x.2, x.4)) } } for x in &mut p { x.2 = x.2.trim().to_owned() } p.retain(|x| !x.2.is_empty()); if !p.is_empty() { ped.push((y, h, p)) } }
            let todas: Vec<Vec<Ped>> = ped.iter().map(|x| x.2.clone()).collect(); let mut tabelas = vec![]; let mut at: Vec<Vec<Ped>> = vec![]; let mut ul = (0f64, 0f64); for (y, h, p) in ped { let junto = !at.is_empty() && y - ul.0 < ul.1.max(h) * 3.2; if p.len() >= 2 && (at.is_empty() || junto) { at.push(p) } else { if at.len() >= 2 { tabelas.push(grade(&at)) } at.clear(); if p.len() >= 2 { at.push(p) } } ul = (y, h) } if at.len() >= 2 { tabelas.push(grade(&at)) } o.push((n, Pagina { linhas: grade(&todas), tabelas })) } Ok(o) }).unwrap_or_else(|_| Err("o PDF tem um conteúdo que não consigo ler".into()))
}
pub fn paginas(b: &[u8]) -> Result<usize, String> { Document::load_mem(b).map(|d| d.get_pages().len()).map_err(|e| e.to_string()) }
/// PDF de teste com uma tabela.
#[cfg(test)]
pub fn exemplo(l: &[[&str; 3]]) -> Vec<u8> { use pdf_writer::{Content, Name, Pdf, Rect, Ref, Str}; let mut p = Pdf::new(); let r = |n| Ref::new(n); p.catalog(r(1)).pages(r(2)); p.pages(r(2)).kids([r(3)]).count(1); let mut g = p.page(r(3)); g.media_box(Rect::new(0.0, 0.0, 595.0, 842.0)).parent(r(2)).contents(r(4)); g.resources().fonts().pair(Name(b"F"), r(5)); drop(g); p.type1_font(r(5)).base_font(Name(b"Helvetica")); let mut c = Content::new(); let mut poe = |x: f32, y: f32, s: &str| { c.begin_text(); c.set_font(Name(b"F"), 11.0); c.next_line(x, y); c.show(Str(s.as_bytes())); c.end_text(); }; poe(60.0, 780.0, "Relatorio de vendas do mes"); for (i, l) in l.iter().enumerate() { for (j, s) in l.iter().enumerate() { poe(60.0 + 150.0 * j as f32, 700.0 - 18.0 * i as f32, s) } } p.stream(r(4), &c.finish()); p.finish() }
#[test] fn tabela() { let b = exemplo(&[["Item", "Qtd", "Valor total"], ["Caneta azul", "2", "3,50"], ["Lapis", "10", "12,00"]]); let p = le(&b, 1, None).unwrap(); assert_eq!(p[0].1.tabelas.len(), 1); assert_eq!(p[0].1.tabelas[0][1], [Some("Caneta azul".into()), Some("2".into()), Some("3,50".into())]); assert_eq!(p[0].1.tabelas[0][0][2], Some("Valor total".into())); assert_eq!(p[0].1.linhas.len(), 4); assert!(le(b"nada", 1, None).is_err()); }
