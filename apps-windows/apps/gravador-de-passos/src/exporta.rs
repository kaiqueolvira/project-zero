//! Salvar a gravação: página HTML num arquivo só, ZIP (página + imagens) e PDF. Tudo o que vem
//! de fora (títulos, nomes, comentários) é escapado; a página não tem script nem busca nada na
//! internet. Não entra nome de usuário, nome do PC nem caminho de programa.

use crate::arq::{Modo, erro_disco, grava, grava_com};
use crate::cofre::Pasta;
use crate::imagem;
use crate::passo::{Passo, invisivel};
use crate::prefs::Formato;
use base64::Engine;
use pacote::pdf::{A4, Imagem, Letra, Pagina, Pdf, largura, linhas};
use std::io::Write;
use std::path::Path;

/// Largura máxima das imagens exportadas.
const MAX: u32 = 1920;

/// `anda(feitos, total)` é chamado a cada passo.
pub fn exporta(f: Formato, passos: &[Passo], pasta: &Pasta, para: &Path, modo: Modo, anda: &dyn Fn(usize, usize)) -> Result<(), String> {
    if passos.is_empty() {
        return Err("Não há nenhum passo para salvar.".into());
    }
    match f {
        Formato::Html => grava_com(para, modo, |w| {
            pagina(w, passos, "data:", |k, p| {
                anda(k, passos.len());
                let Some(b) = figura(pasta, p)? else { return Ok(None) };
                Ok(Some(format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(b))))
            })
        }),
        Formato::Zip => {
            let mut z = pacote::zip::Escritor::novo();
            let mut h = vec![];
            pagina(&mut h, passos, "'self' file:", |k, p| {
                anda(k, passos.len());
                let Some(b) = figura(pasta, p)? else { return Ok(None) };
                let n = format!("imagens/passo-{:03}.jpg", k + 1);
                z.por(&n, &b, false)?;
                Ok(Some(n))
            })?;
            z.por("passos.html", &h, true)?;
            grava(para, &z.fim(), modo)
        }
        Formato::Pdf => grava_com(para, modo, |w| pdf(w, passos, pasta, anda)),
    }
}

/// A imagem do passo em JPEG. Se ela não abre, a exportação para: melhor avisar do que sair
/// um arquivo sem ela.
fn figura(pasta: &Pasta, p: &Passo) -> Result<Option<Vec<u8>>, String> {
    let Some(n) = &p.imagem else { return Ok(None) };
    let i = pasta.abre(n)?;
    Ok(Some(imagem::jpeg(&i, MAX)?.0))
}

pub fn escapa(s: &str) -> String {
    let mut r = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => r += "&amp;",
            '<' => r += "&lt;",
            '>' => r += "&gt;",
            '"' => r += "&quot;",
            '\'' => r += "&#39;",
            '\n' => r.push('\n'),
            c if c.is_control() || invisivel(c) => {}
            c => r.push(c),
        }
    }
    r
}

const ESTILO: &str = "body{font:16px/1.5 'Segoe UI',system-ui,sans-serif;color:#1c1f26;background:#f3f4f7;margin:0}\
main{max-width:1100px;margin:0 auto;padding:24px 16px}\
h1{font-size:28px;margin:0 0 4px}h2{font-size:18px;margin:0 0 4px}\
.r{color:#565d6b;margin:0 0 20px}\
article{background:#fff;border:1px solid #d9dce3;border-radius:10px;padding:16px;margin:0 0 16px;break-inside:avoid}\
article p{margin:4px 0;overflow-wrap:anywhere}\
.m{color:#565d6b;font-size:14px}\
.c{white-space:pre-wrap;background:#eef3ff;border:1px solid #cbd8f5;border-radius:6px;padding:8px 12px}\
.s{background:#fff6e0;border:1px solid #ecd9a4;border-radius:6px;padding:8px 12px;font-size:14px}\
img{display:block;max-width:100%;height:auto;margin-top:10px;border:1px solid #d9dce3;border-radius:6px}\
table{border-collapse:collapse;width:100%;font-size:14px;background:#fff}\
td,th{border:1px solid #d9dce3;padding:6px 8px;text-align:left;vertical-align:top;overflow-wrap:anywhere}\
nav a{color:#1a56c4}";

pub fn quantos(n: usize) -> String {
    if n == 1 { "1 passo".into() } else { format!("{n} passos") }
}

fn resumo(passos: &[Passo]) -> String {
    let n = quantos(passos.len());
    // Reordenar não muda o começo e o fim da gravação.
    match (passos.iter().min_by_key(|p| p.quando), passos.iter().max_by_key(|p| p.quando)) {
        (Some(a), Some(b)) => format!("{n}, de {} a {}", a.data_hora(), b.data_hora()),
        _ => n,
    }
}

/// `imagens`: de onde a página pode mostrar imagens. `figura(k, passo)` devolve o endereço.
fn pagina(w: &mut impl Write, passos: &[Passo], imagens: &str, mut figura: impl FnMut(usize, &Passo) -> Result<Option<String>, String>) -> Result<(), String> {
    let mut poe = |s: &str| w.write_all(s.as_bytes()).map_err(|e| erro_disco(&e));
    poe(&format!(
        "<!DOCTYPE html>\n<html lang=\"pt-BR\">\n<head>\n<meta charset=\"utf-8\">\n\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src {imagens}; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<meta name=\"referrer\" content=\"no-referrer\">\n\
<title>Passos gravados</title>\n<style>{ESTILO}</style>\n</head>\n<body>\n<main>\n<h1>Passos gravados</h1>\n<p class=\"r\">{}</p>\n\
<nav><p><a href=\"#detalhes\">Ir para os detalhes</a></p></nav>\n",
        escapa(&resumo(passos))
    ))?;
    for (k, p) in passos.iter().enumerate() {
        let n = k + 1;
        poe(&format!("<article id=\"p{n}\">\n<h2>Passo {n}</h2>\n<p>{}</p>\n<p class=\"m\">{}</p>\n", escapa(&p.descricao), escapa(&miudos(p))))?;
        if !p.comentario.trim().is_empty() {
            poe(&format!("<p class=\"c\">{}</p>\n", escapa(&p.comentario)))?;
        }
        match figura(k, p)? {
            Some(e) => poe(&format!("<img alt=\"Tela do passo {n}\" src=\"{}\">\n", escapa(&e)))?,
            None if !p.motivo.is_empty() => poe(&format!("<p class=\"s\">{}</p>\n", escapa(&p.motivo)))?,
            None => {}
        }
        poe("</article>\n")?;
    }
    poe("<h2 id=\"detalhes\">Detalhes</h2>\n<table>\n<tr><th>Passo</th><th>Hora</th><th>Programa</th><th>Janela</th><th>O que foi feito</th></tr>\n")?;
    for (k, p) in passos.iter().enumerate() {
        let n = k + 1;
        poe(&format!(
            "<tr><td><a href=\"#p{n}\">{n}</a></td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>\n",
            escapa(&p.data_hora()),
            escapa(&p.programa),
            escapa(&p.janela),
            escapa(&p.descricao)
        ))?;
    }
    poe("</table>\n</main>\n</body>\n</html>\n")
}

fn miudos(p: &Passo) -> String {
    let mut v = vec![p.hora()];
    if !p.programa.is_empty() {
        v.push(p.programa.clone());
    }
    v.join(" · ")
}

const MARGEM: f32 = 40.;
const TINTA: [u8; 3] = [28, 31, 38];
const FRACA: [u8; 3] = [86, 93, 107];

fn pdf(w: &mut impl Write, passos: &[Passo], pasta: &Pasta, anda: &dyn Fn(usize, usize)) -> Result<(), String> {
    let mut d = Pdf::novo(w)?;
    let (cabe_w, fundo) = (A4.0 - 2. * MARGEM, A4.1 - MARGEM);
    let mut pg = Pagina::nova(A4);
    let mut numero = 1;
    let rodape = |pg: &mut Pagina, n: usize| {
        let t = n.to_string();
        pg.texto(A4.0 - MARGEM - largura(&t, 9., Letra::Normal), A4.1 - 20., 9., Letra::Normal, FRACA, &t);
    };
    pg.texto(MARGEM, MARGEM + 16., 20., Letra::Negrito, TINTA, "Passos gravados");
    pg.texto(MARGEM, MARGEM + 34., 10., Letra::Normal, FRACA, &resumo(passos));
    let mut y = MARGEM + 58.;
    for (k, p) in passos.iter().enumerate() {
        anda(k, passos.len());
        // O texto do passo, linha a linha: (texto, tamanho, letra, cor, entrelinha).
        let mut t = vec![(format!("Passo {}", k + 1), 13., Letra::Negrito, TINTA, 18.)];
        let mut junta = |s: &str, tam: f32, cor, alto| t.extend(linhas(s, tam, Letra::Normal, cabe_w).into_iter().map(|l| (l, tam, Letra::Normal, cor, alto)));
        junta(&p.descricao, 11., TINTA, 15.);
        junta(&miudos(p), 9., FRACA, 13.);
        if !p.comentario.trim().is_empty() {
            junta(&format!("Comentário: {}", p.comentario), 11., TINTA, 15.);
        }
        if p.imagem.is_none() && !p.motivo.is_empty() {
            junta(&p.motivo, 9., FRACA, 13.);
        }
        let alto_texto: f32 = t.iter().map(|l| l.4).sum();
        let fig = match figura(pasta, p)? {
            Some(b) => Some(d.imagem(&Imagem::Jpeg(&b))?),
            None => None,
        };
        // A imagem fica junto do texto dela; a altura cede para caber na folha.
        let medida = fig.map(|f| {
            let e = (cabe_w / f.w as f32).min(420. / f.h as f32).min(1.);
            (f, f.w as f32 * e, f.h as f32 * e)
        });
        let alto = alto_texto + medida.map_or(0., |m| m.2 + 8.);
        if y + alto > fundo && y > MARGEM + 60. {
            rodape(&mut pg, numero);
            d.pagina(std::mem::replace(&mut pg, Pagina::nova(A4)))?;
            numero += 1;
            y = MARGEM;
        }
        for (l, tam, letra, cor, alto) in t {
            // Um comentário maior que a folha continua na seguinte.
            if y + alto > fundo {
                rodape(&mut pg, numero);
                d.pagina(std::mem::replace(&mut pg, Pagina::nova(A4)))?;
                numero += 1;
                y = MARGEM;
            }
            pg.texto(MARGEM, y + tam, tam, letra, cor, &l);
            y += alto;
        }
        if let Some((f, lw, lh)) = medida {
            if y + 4. + lh > fundo {
                rodape(&mut pg, numero);
                d.pagina(std::mem::replace(&mut pg, Pagina::nova(A4)))?;
                numero += 1;
                y = MARGEM;
            }
            pg.figura(f, MARGEM, y + 4., lw, lh);
            y += lh + 8.;
        }
        y += 14.;
    }
    rodape(&mut pg, numero);
    d.pagina(pg)?;
    d.fim("Passos gravados").map(|_| ())
}

/// "Passos gravados 2026-12-24 14h03.html", pela hora do primeiro passo.
pub fn sugestao(passos: &[Passo], f: Formato) -> String {
    let d = passos.iter().map(|p| p.quando).min().and_then(chrono::DateTime::from_timestamp_millis);
    let d = d.map(|d| d.with_timezone(&chrono::Local).format(" %Y-%m-%d %Hh%M").to_string()).unwrap_or_default();
    format!("Passos gravados{d}.{}", f.extensao())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::RgbaImage;

    const MAU: &str = "<script>alert(1)</script>\" onerror='x' & \u{202E}fim";

    fn exemplo(nome: &str) -> (Pasta, Vec<Passo>, std::path::PathBuf) {
        let d = crate::teste::pasta(nome);
        let p = Pasta::em(&d);
        let (n, _) = p.guarda(&RgbaImage::from_pixel(2400, 600, image::Rgba([10, 200, 30, 255]))).unwrap();
        let v = vec![
            Passo { imagem: Some(n), quando: 1_700_000_000_000, programa: MAU.into(), janela: MAU.into(), descricao: MAU.into(), comentario: format!("{MAU}\nsegunda linha"), ..Default::default() },
            Passo { motivo: crate::motor::SENHA.into(), quando: 1_700_000_060_000, descricao: "Clique".into(), ..Default::default() },
        ];
        (p, v, d)
    }

    fn sem_nada_ativo(h: &str) {
        let m = h.to_lowercase();
        for x in ["<script", "javascript:", "http://", "https://", "<iframe", "<link", "<object", "url(", "\u{202E}"] {
            assert!(!m.contains(x), "a página tem {x}");
        }
        // Nenhuma marca do HTML veio de fora: só as nossas aparecem.
        let nossas = ["!doctype", "html", "head", "meta", "title", "style", "body", "main", "h1", "h2", "p", "nav", "a", "article", "img", "table", "tr", "td", "th"];
        for t in m.split('<').skip(1) {
            let n: String = t.trim_start_matches('/').chars().take_while(|c| c.is_alphanumeric() || *c == '!').collect();
            assert!(nossas.contains(&n.as_str()), "marca estranha: {n}");
        }
        for v in ["USERNAME", "COMPUTERNAME"] {
            if let Ok(v) = std::env::var(v)
                && v.len() > 3
            {
                assert!(!m.contains(&v.to_lowercase()));
            }
        }
    }

    #[test]
    fn html_num_arquivo_so_e_escapado() {
        let (p, v, d) = exemplo("html");
        let a = d.join("saida.html");
        exporta(Formato::Html, &v, &p, &a, Modo::Novo, &|_, _| {}).unwrap();
        let h = std::fs::read_to_string(&a).unwrap();
        sem_nada_ativo(&h);
        assert!(h.contains("default-src 'none'; img-src data:;") && h.contains("&lt;script&gt;alert(1)&lt;/script&gt;&quot; onerror=&#39;x&#39; &amp; fim"));
        assert!(h.contains("segunda linha") && h.contains(crate::motor::SENHA) && h.contains("2 passos, de "));
        // A imagem embutida é um JPEG inteiro, já diminuído.
        let b = h.split("base64,").nth(1).unwrap().split('"').next().unwrap();
        let b = base64::engine::general_purpose::STANDARD.decode(b).unwrap();
        assert_eq!(pacote::pdf::medida_jpeg(&b), Some((1920, 480, 3)));
        assert!(exporta(Formato::Html, &v, &p, &a, Modo::Novo, &|_, _| {}).is_err(), "não passa por cima sem pedir");
        assert!(exporta(Formato::Html, &[], &p, &d.join("x.html"), Modo::Novo, &|_, _| {}).is_err());
    }

    #[test]
    fn zip_tem_a_pagina_e_as_imagens() {
        let (p, v, d) = exemplo("zip");
        let a = d.join("saida.zip");
        exporta(Formato::Zip, &v, &p, &a, Modo::Novo, &|_, _| {}).unwrap();
        let z = pacote::zip::Zip::abrir(std::fs::read(&a).unwrap()).unwrap();
        assert_eq!(z.nomes().count(), 2);
        let h = String::from_utf8(z.ler("passos.html", 1 << 20).unwrap()).unwrap();
        sem_nada_ativo(&h);
        assert!(h.contains("src=\"imagens/passo-001.jpg\"") && !h.contains("data:"));
        assert!(pacote::pdf::medida_jpeg(&z.ler("imagens/passo-001.jpg", 1 << 24).unwrap()).is_some());
    }

    #[test]
    fn pdf_pagina_o_que_nao_cabe() {
        let (p, mut v, d) = exemplo("pdf");
        v[1].comentario = "palavra ".repeat(3000);
        let a = d.join("saida.pdf");
        exporta(Formato::Pdf, &v, &p, &a, Modo::Novo, &|_, _| {}).unwrap();
        let t: String = std::fs::read(&a).unwrap().iter().map(|b| *b as char).collect();
        assert!(t.starts_with("%PDF-1.5") && t.ends_with("%%EOF\n") && t.contains("/DCTDecode"));
        let n: usize = t.split("/Type/Pages/Count ").nth(1).unwrap().split('/').next().unwrap().trim().parse().unwrap();
        assert!(n >= 4, "{n} páginas");
        assert!(!t.contains("/Author") && !t.contains("/Creator") && !t.contains("/Producer"));
    }

    #[test]
    fn imagem_perdida_avisa_em_vez_de_sumir() {
        let (p, mut v, d) = exemplo("perdida");
        v[0].imagem = Some("00077.png".into());
        assert!(exporta(Formato::Html, &v, &p, &d.join("a.html"), Modo::Novo, &|_, _| {}).is_err());
        assert!(!d.join("a.html").exists());
        assert!(sugestao(&v, Formato::Pdf).starts_with("Passos gravados 2023-11-1") && sugestao(&[], Formato::Zip) == "Passos gravados.zip");
    }
}
