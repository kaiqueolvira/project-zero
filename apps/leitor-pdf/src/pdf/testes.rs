//! O leitor inteiro contra PDFs montados aqui: xref clássica, em fluxo, quebrada, arquivos
//! cortados e com bytes trocados.

use super::doc::Doc;
use super::{extras, texto};
use crate::folha::{Alvo, Opcoes, Procura};
use std::io::Write;
use std::sync::Arc;

fn flate(b: &[u8]) -> Vec<u8> {
    let mut e = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::default());
    e.write_all(b).unwrap();
    e.finish().unwrap()
}
fn fluxo(dic: &str, b: &[u8]) -> Vec<u8> {
    let mut v = format!("<<{dic}/Length {}>>stream\n", b.len()).into_bytes();
    v.extend(b);
    v.extend(b"\nendstream");
    v
}

/// Duas páginas, sumário com filho, um link interno, um para fora e um que chama um programa.
fn objetos() -> Vec<(u32, Vec<u8>)> {
    let t = |s: &str| s.as_bytes().to_vec();
    vec![
        (1, t("<</Type/Catalog/Pages 2 0 R/Outlines 8 0 R/OpenAction<</S/JavaScript/JS(app.alert\\(1\\))>>>>")),
        (2, t("<</Type/Pages/Kids[3 0 R 4 0 R]/Count 2/MediaBox[0 0 600 800]/Resources<</Font<</F1 5 0 R>>>>>>")),
        (3, t("<</Type/Page/Parent 2 0 R/Contents 6 0 R/Annots[<</Subtype/Link/Rect[100 700 200 720]/Dest[4 0 R/XYZ 0 400 0]>><</Subtype/Link/Rect[100 600 200 620]/A<</S/URI/URI(https://exemplo.org/a)>>>><</Subtype/Link/Rect[100 500 200 520]/A<</S/Launch/F(cmd.exe)>>>>]>>")),
        (4, t("<</Type/Page/Parent 2 0 R/Contents 7 0 R/Rotate 90>>")),
        (5, t("<</Type/Font/Subtype/Type1/BaseFont/Helvetica/Encoding/WinAnsiEncoding>>")),
        (6, fluxo("/Filter/FlateDecode", &flate(b"BT /F1 20 Tf 100 700 Td (Ol\xE1 mundo) Tj 0 -30 Td (Segunda linha) Tj ET"))),
        (7, fluxo("", b"BT /F1 20 Tf 100 700 Td (Cora\xE7\xE3o girado) Tj ET")),
        (8, t("<</First 9 0 R/Last 9 0 R/Count 1>>")),
        (9, t("<</Title(Cap\\355tulo)/Parent 8 0 R/Dest[3 0 R/Fit]/First 10 0 R/Last 10 0 R/Count 1>>")),
        (10, t("<</Title(Parte)/Parent 9 0 R/A<</S/GoTo/D[4 0 R/XYZ 0 800 0]>>>>")),
        (11, t("<</Title(Teste)/Author(Ningu\\351m)>>")),
    ]
}
fn classico() -> Vec<u8> {
    let mut b = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut pos = vec![];
    for (n, o) in objetos() {
        pos.push(b.len());
        b.extend(format!("{n} 0 obj\n").as_bytes());
        b.extend(o);
        b.extend(b"\nendobj\n");
    }
    let x = b.len();
    b.extend(format!("xref\n0 {}\n0000000000 65535 f \n", pos.len() + 1).as_bytes());
    for p in &pos {
        b.extend(format!("{p:010} 00000 n \n").as_bytes());
    }
    b.extend(format!("trailer\n<</Size {}/Root 1 0 R/Info 11 0 R>>\nstartxref\n{x}\n%%EOF", pos.len() + 1).as_bytes());
    b
}
/// Os dicionários num pacote de objetos e a tabela num fluxo com preditor PNG.
fn moderno() -> Vec<u8> {
    let mut b = b"%PDF-1.5\n".to_vec();
    let (mut cab, mut corpo, mut dentro) = (String::new(), vec![], vec![]);
    let mut linhas = vec![[0u8, 0, 0, 0]; 14];
    for (n, o) in objetos() {
        if n == 6 || n == 7 {
            linhas[n as usize] = [1, (b.len() >> 8) as u8, b.len() as u8, 0];
            b.extend(format!("{n} 0 obj\n").as_bytes());
            b.extend(o);
            b.extend(b"\nendobj\n");
        } else {
            linhas[n as usize] = [2, 0, 12, dentro.len() as u8];
            cab += &format!("{n} {} ", corpo.len());
            dentro.push(n);
            corpo.extend(o);
            corpo.push(b' ');
        }
    }
    let mut p = cab.clone().into_bytes();
    p.extend(corpo);
    linhas[12] = [1, (b.len() >> 8) as u8, b.len() as u8, 0];
    b.extend(b"12 0 obj\n");
    b.extend(fluxo(&format!("/Type/ObjStm/N {}/First {}/Filter/FlateDecode", dentro.len(), cab.len()), &flate(&p)));
    b.extend(b"\nendobj\n");
    let x = b.len();
    linhas[13] = [1, (x >> 8) as u8, x as u8, 0];
    let (mut t, mut ant) = (vec![], [0u8; 4]);
    for l in linhas {
        t.push(2);
        t.extend((0..4).map(|i| l[i].wrapping_sub(ant[i])));
        ant = l;
    }
    b.extend(b"13 0 obj\n");
    b.extend(fluxo("/Type/XRef/Size 14/W[1 2 1]/Root 1 0 R/Info 11 0 R/Filter/FlateDecode/DecodeParms<</Predictor 12/Columns 4>>", &flate(&t)));
    b.extend(format!("\nendobj\nstartxref\n{x}\n%%EOF").as_bytes());
    b
}

fn confere(b: Vec<u8>) {
    let d = Doc::abre(Arc::new(b), "").unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(d.pags.len(), 2);
    let t = texto::le(&d, &d.pags[0]);
    assert_eq!(t.trecho(0, 999).trim_end(), "Olá mundo\nSegunda linha");
    // A letra O: linha de base a 700 de 800, começo a 100 de 600.
    let r = t.caixas[0];
    assert!((r[0] - 100. / 600.).abs() < 0.005 && r[1] < 0.125 && r[3] >= 0.124 && r[3] < 0.135, "{r:?}");
    let g = texto::le(&d, &d.pags[1]);
    assert_eq!(g.trecho(0, 999).trim_end(), "Coração girado");
    // Girada 90° à direita: o alto da folha vira a direita, e a linha desce.
    let (a, z) = (g.caixas[0], g.caixas[13]);
    assert!(a[0] > 0.8 && z[1] > a[1] && (a[0] - z[0]).abs() < 0.03, "{a:?} {z:?}");
    let s = extras::sumario(&d);
    assert_eq!(s.iter().map(|s| (s.nivel, s.titulo.as_str())).collect::<Vec<_>>(), [(0, "Capítulo"), (1, "Parte")]);
    assert!(matches!(s[1].alvo, Some(Alvo::Pagina(1, _))));
    let l = extras::links(&d, &d.pags[0]);
    assert_eq!(l.len(), 2, "o Launch não vira link: {l:?}");
    assert!(matches!(l[0].alvo, Alvo::Pagina(1, _)));
    assert!(matches!(&l[1].alvo, Alvo::Endereco(u) if u == "https://exemplo.org/a"));
    assert!(extras::propriedades(&d).iter().any(|p| p.1 == "Ninguém"));
    assert_eq!(Procura::nova("ola MUNDO segunda", Opcoes::default()).unwrap().acha(&t).len(), 1);
}

#[test]
fn xref_classica() {
    confere(classico());
}
#[test]
fn xref_em_fluxo_com_pacote() {
    confere(moderno());
}
#[test]
fn xref_quebrada_e_refeita() {
    for b in [classico(), moderno()] {
        let p = b.windows(9).rposition(|w| w == b"startxref").unwrap();
        confere(b[..p].to_vec());
        let mut c = b"\n\nlixo de e-mail\n".to_vec();
        c.extend(&b);
        confere(c);
    }
    // Tabela apontando para lugares errados
    let mut b = classico();
    let p = b.windows(5).position(|w| w == b"xref\n").unwrap();
    for i in (p + 28..b.len()).filter(|i| i % 20 == 5).collect::<Vec<_>>() {
        if b[i].is_ascii_digit() {
            b[i] = b'7';
        }
    }
    assert_eq!(Doc::abre(Arc::new(b), "").unwrap().pags.len(), 2);
}

fn mexe_em_tudo(b: Vec<u8>) {
    if let Ok(d) = Doc::abre(Arc::new(b), "") {
        for p in d.pags.iter().take(4) {
            let t = texto::le(&d, p);
            assert_eq!(t.letras.len(), t.caixas.len());
            let _ = (t.palavra(0.5, 0.5), t.linha(0.2, 0.2), t.retangulos(0, usize::MAX));
            extras::links(&d, p);
        }
        extras::sumario(&d);
        extras::propriedades(&d);
    }
}
#[test]
fn cortado_em_qualquer_lugar() {
    for b in [classico(), moderno()] {
        for n in (0..b.len()).step_by(7) {
            mexe_em_tudo(b[..n].to_vec());
        }
    }
}
#[test]
fn bytes_trocados() {
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    let mut sorte = move |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % n as u64) as usize
    };
    for b in [classico(), moderno()] {
        for _ in 0..1500 {
            let mut c = b.clone();
            for _ in 0..1 + sorte(6) {
                let i = sorte(c.len());
                c[i] = match sorte(4) {
                    0 => b"0123456789"[sorte(10)],
                    1 => b"<>[]()/ R-"[sorte(10)],
                    _ => sorte(256) as u8,
                };
            }
            mexe_em_tudo(c);
        }
    }
}

/// Compara com arquivos de outros programas: `LEITOR_TESTE_PASTA` tem `x.pdf`, o texto esperado
/// em `x.txt` e, se houver, a senha em `x.senha`. Sem a variável, não faz nada.
#[test]
fn arquivos_de_fora() {
    let Some(d) = std::env::var_os("LEITOR_TESTE_PASTA") else { return };
    let mut ruins = vec![];
    crate::desenho::liga_com();
    for e in std::fs::read_dir(d).unwrap().flatten() {
        let p = e.path();
        if p.extension().is_none_or(|x| x != "pdf") {
            continue;
        }
        let nome = e.file_name().to_string_lossy().into_owned();
        let senha = std::fs::read_to_string(p.with_extension("senha")).unwrap_or_default();
        let b = std::fs::read(&p).unwrap();
        let junta = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
        let quer = junta(&std::fs::read_to_string(p.with_extension("txt")).unwrap());
        let m = crate::desenho::Motor::abre(&b, std::path::Path::new(""), crate::desenho::Tipo::Pdf, &senha);
        if !senha.is_empty() {
            for errada in ["", "outra"] {
                let r = crate::desenho::Motor::abre(&b, std::path::Path::new(""), crate::desenho::Tipo::Pdf, errada);
                assert!(matches!(r, Err(crate::desenho::Falha::Senha)), "{nome}: sem a senha certa não abre");
            }
            assert!(m.is_ok(), "{nome}: abre com a senha");
        }
        match Doc::abre(Arc::new(b), &senha) {
            Ok(d) => {
                if let Some(c) = d.sem_cifra() {
                    let e = Doc::abre(Arc::new(c), "").unwrap();
                    assert!(e.cripto.is_none(), "{nome}");
                    assert_eq!(e.pags.len(), d.pags.len(), "{nome}");
                    for (x, y) in e.pags.iter().zip(&d.pags) {
                        assert_eq!(texto::le(&e, x).trecho(0, usize::MAX), texto::le(&d, y).trecho(0, usize::MAX), "{nome}");
                    }
                }
                let tem = junta(&d.pags.iter().map(|p| texto::le(&d, p).trecho(0, usize::MAX)).collect::<Vec<_>>().join("\n"));
                println!("{nome}: {} páginas, {} letras, {} no sumário, windows {}", d.pags.len(), tem.chars().count(), extras::sumario(&d).len(), m.as_ref().map_or_else(|e| format!("{e:?}"), |m| m.total.to_string()));
                if tem != quer {
                    ruins.push(format!("{nome}\n  quer {:.300}\n  tem  {:.300}", quer, tem));
                }
                if let Ok(m) = m {
                    assert_eq!(m.total, d.pags.len(), "{nome}");
                    for (i, p) in d.pags.iter().enumerate() {
                        let ((a, b), (w, h)) = (p.tamanho(), m.tamanho(i).unwrap());
                        assert!((a / b - w as f64 / h as f64).abs() < 0.01, "{nome} {i}: {a}x{b} {w}x{h}");
                        let q = m.desenha(i, 200, 200, None).unwrap();
                        assert_eq!((q.w, q.h), (200, 200));
                    }
                } else {
                    ruins.push(format!("{nome}: o Windows não abriu"));
                }
            }
            Err(e) => ruins.push(format!("{nome}: {e:?}")),
        }
    }
    assert!(ruins.is_empty(), "{}", ruins.join("\n"));
}
