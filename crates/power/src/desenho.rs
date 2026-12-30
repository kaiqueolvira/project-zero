//! SVG para PNG e PDF, sem navegador.
use anyhow::{anyhow, Result};
use std::{collections::HashMap, sync::{Arc, OnceLock}};

fn arvore(svg: &str) -> Result<usvg::Tree> {
    static F: OnceLock<Arc<usvg::fontdb::Database>> = OnceLock::new(); static TODAS: OnceLock<Arc<usvg::fontdb::Database>> = OnceLock::new();
    let todas = || TODAS.get_or_init(|| { let mut d = usvg::fontdb::Database::new(); d.load_system_fonts(); d.set_sans_serif_family("Segoe UI"); Arc::new(d) });
    // ler todas as fontes do Windows leva muitos segundos na primeira exportação: isso só acontece quando o tema usa outra fonte
    let f = F.get_or_init(|| { let mut d = usvg::fontdb::Database::new(); let p = std::path::PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| "C:/Windows".into())).join("Fonts");
        for x in ["segoeui.ttf", "segoeuib.ttf", "segoeuii.ttf", "segoeuiz.ttf", "seguisb.ttf", "segoeuisl.ttf", "seguisym.ttf", "arial.ttf", "arialbd.ttf"] { let _ = d.load_font_file(p.join(x)); }
        d.set_sans_serif_family("Segoe UI"); Arc::new(d) });
    let conhece = |n: &str| { let n = n.trim().trim_matches('\''); matches!(n, "sans-serif" | "system-ui") || f.faces().any(|x| x.families.iter().any(|y| y.0.eq_ignore_ascii_case(n))) };
    let f = if f.is_empty() || svg.split("font-family=\"").skip(1).any(|x| !x.split('"').next().unwrap_or("").split(',').next().is_some_and(conhece)) { todas() } else { f };
    let o = usvg::Options { fontdb: f.clone(), font_family: "Segoe UI".into(), ..Default::default() };
    usvg::Tree::from_str(svg, &o).map_err(|e| anyhow!("desenho inválido: {e}"))
}
pub fn png(svg: &str, escala: f32) -> Result<Vec<u8>> {
    let t = arvore(svg)?;
    let (w, h) = ((t.size().width() * escala).ceil() as u32, (t.size().height() * escala).ceil() as u32);
    let mut p = resvg::tiny_skia::Pixmap::new(w.clamp(1, 12000), h.clamp(1, 12000)).ok_or_else(|| anyhow!("imagem grande demais"))?;
    resvg::render(&t, resvg::tiny_skia::Transform::from_scale(escala, escala), &mut p.as_mut());
    Ok(p.encode_png()?)
}
pub fn pdf(svgs: &[String]) -> Result<Vec<u8>> {
    use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref};
    let mut al = Ref::new(1);
    let (cat, pgs) = (al.bump(), al.bump());
    let mut pdf = Pdf::new();
    let mut kids = vec![];
    for s in svgs {
        let t = arvore(s)?;
        let (w, h) = (t.size().width() * 0.75, t.size().height() * 0.75);
        let (ch, id) = svg2pdf::to_chunk(&t, svg2pdf::ConversionOptions::default()).map_err(|e| anyhow!("não consegui gerar o PDF: {e}"))?;
        let mut m = HashMap::new();
        let ch = ch.renumber(|o| *m.entry(o).or_insert_with(|| al.bump()));
        let id = *m.get(&id).ok_or_else(|| anyhow!("PDF sem conteúdo"))?;
        let (pg, ct) = (al.bump(), al.bump());
        kids.push(pg);
        let mut p = pdf.page(pg);
        p.media_box(Rect::new(0.0, 0.0, w, h)).parent(pgs).contents(ct);
        p.resources().x_objects().pair(Name(b"S"), id);
        p.finish();
        let mut c = Content::new();
        c.transform([w, 0.0, 0.0, h, 0.0, 0.0]).x_object(Name(b"S"));
        pdf.stream(ct, &c.finish());
        pdf.extend(&ch);
    }
    pdf.pages(pgs).count(kids.len() as i32).kids(kids);
    pdf.catalog(cat).pages(pgs);
    Ok(pdf.finish())
}
