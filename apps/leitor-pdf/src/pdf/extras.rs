//! Sumário, links, propriedades e textos soltos do PDF. De todas as ações possíveis, só duas são
//! lidas: ir para uma página deste documento e um endereço da internet (que a pessoa confirma).
//! JavaScript, Launch, GoToR, SubmitForm, anexos e OpenAction são ignorados.

use super::doc::{Doc, Pag, como_dic};
use super::obj::*;
use crate::folha::{Alvo, ItemSumario, Link, endereco_aceito};
use std::collections::HashSet;
use std::rc::Rc;

const MAX_ITENS: usize = 20_000;
const MAX_LINKS: usize = 5_000;

/// Tabela do PDFDocEncoding onde ela difere do Latin-1.
const PDFDOC: [(u8, char); 41] = [
    (0x18, '˘'), (0x19, 'ˇ'), (0x1A, 'ˆ'), (0x1B, '˙'), (0x1C, '˝'), (0x1D, '˛'), (0x1E, '˚'), (0x1F, '˜'), (0x80, '•'), (0x81, '†'), (0x82, '‡'), (0x83, '…'),
    (0x84, '—'), (0x85, '–'), (0x86, 'ƒ'), (0x87, '⁄'), (0x88, '‹'), (0x89, '›'), (0x8A, '−'), (0x8B, '‰'), (0x8C, '„'), (0x8D, '“'), (0x8E, '”'), (0x8F, '‘'),
    (0x90, '’'), (0x91, '‚'), (0x92, '™'), (0x93, 'ﬁ'), (0x94, 'ﬂ'), (0x95, 'Ł'), (0x96, 'Œ'), (0x97, 'Š'), (0x98, 'Ÿ'), (0x99, 'Ž'), (0x9A, 'ı'), (0x9B, 'ł'),
    (0x9C, 'œ'), (0x9D, 'š'), (0x9E, 'ž'), (0xA0, '€'), (0xAD, '-'),
];

/// Um texto do PDF (título, autor, item do sumário): UTF-16, UTF-8 ou PDFDocEncoding.
pub fn texto(s: &[u8]) -> String {
    let u16s = |b: &[u8], f: fn([u8; 2]) -> u16| String::from_utf16_lossy(&b.chunks_exact(2).map(|c| f([c[0], c[1]])).collect::<Vec<_>>());
    match s {
        [0xFE, 0xFF, r @ ..] => u16s(r, u16::from_be_bytes),
        [0xFF, 0xFE, r @ ..] => u16s(r, u16::from_le_bytes),
        [0xEF, 0xBB, 0xBF, r @ ..] => String::from_utf8_lossy(r).into_owned(),
        _ => s.iter().map(|b| PDFDOC.iter().find(|(k, _)| k == b).map_or(*b as char, |x| x.1)).collect(),
    }
}
/// A senha como as revisões antigas guardam.
pub fn para_pdfdoc(s: &str) -> Vec<u8> {
    s.chars().map(|c| PDFDOC.iter().find(|(_, k)| *k == c).map(|x| x.0).unwrap_or_else(|| u8::try_from(c as u32).unwrap_or(b'?'))).collect()
}
/// Uma linha só, sem controles, de tamanho razoável.
fn linha(s: &[u8], max: usize) -> String {
    texto(s).chars().map(|c| if c.is_control() { ' ' } else { c }).take(max).collect::<String>().trim().to_string()
}

// ------------------------------------------------------------ destinos

fn alvo(doc: &Doc, d: &Dic) -> Option<Alvo> {
    if let Some(o) = d.get(&b"Dest"[..]) {
        return destino(doc, o);
    }
    let a = doc.pega_dic(d, b"A")?;
    match doc.pega(&a, b"S").nome()? {
        b"GoTo" => destino(doc, a.get(&b"D"[..])?),
        b"URI" => {
            let u = doc.pega(&a, b"URI");
            endereco_aceito(&texto(u.texto()?)).map(Alvo::Endereco)
        }
        _ => None,
    }
}

fn destino(doc: &Doc, o: &Obj) -> Option<Alvo> {
    let mut o = doc.r(o);
    if let Some(nome) = o.nome().map(<[u8]>::to_vec).or_else(|| o.texto().map(|s| s.to_vec())) {
        o = nomeado(doc, &nome)?;
    }
    if let Some(d) = o.dic() {
        o = doc.pega(d, b"D");
    }
    let v = o.arr()?;
    let pag = match v.first()? {
        Obj::Ref(n, _) => doc.indice_da_pagina(*n)?,
        // O número direto só é usado para outro arquivo, mas aparece.
        o => usize::try_from(o.int()?).ok().filter(|i| *i < doc.pags.len())?,
    };
    let p = doc.pags.get(pag)?;
    let y = match v.get(1).and_then(|o| o.nome().map(<[u8]>::to_vec)).as_deref() {
        Some(b"XYZ") => v.get(3).and_then(|o| doc.r(o).num()),
        Some(b"FitH" | b"FitBH") => v.get(2).and_then(|o| doc.r(o).num()),
        Some(b"FitR") => v.get(5).and_then(|o| doc.r(o).num()),
        _ => None,
    };
    // Só faz sentido numa página em pé.
    let y = y.filter(|_| p.giro == 0).map(|y| p.fracao(p.caixa[0], y).1.clamp(0., 1.) as f32).unwrap_or(0.);
    Some(Alvo::Pagina(pag, y))
}

fn nomeado(doc: &Doc, nome: &[u8]) -> Option<Obj> {
    let c = doc.catalogo()?;
    if let Some(d) = doc.pega_dic(&c, b"Dests")
        && let Some(o) = d.get(nome)
    {
        return Some(doc.r(o));
    }
    // Árvore de nomes, com os limites de cada galho.
    let raiz = doc.pega_dic(&c, b"Names").and_then(|n| n.get(&b"Dests"[..]).cloned())?;
    let mut pilha = vec![raiz];
    let mut vistos = HashSet::new();
    let mut passos = 0;
    while let Some(o) = pilha.pop() {
        passos += 1;
        if passos > 10_000 {
            return None;
        }
        if let Obj::Ref(n, _) = o
            && !vistos.insert(n)
        {
            continue;
        }
        let Some(d) = como_dic(doc.r(&o)) else { continue };
        if let Some(l) = doc.pega(&d, b"Limits").arr()
            && let (Some(Obj::Str(a)), Some(Obj::Str(b))) = (l.first().map(|o| doc.r(o)), l.get(1).map(|o| doc.r(o)))
            && (nome < &a[..] || nome > &b[..])
        {
            continue;
        }
        if let Some(v) = doc.pega(&d, b"Names").arr() {
            for p in v.chunks_exact(2) {
                if doc.r(&p[0]).texto().is_some_and(|s| s[..] == *nome) {
                    return Some(doc.r(&p[1]));
                }
            }
        }
        if let Some(k) = doc.pega(&d, b"Kids").arr() {
            pilha.extend(k.iter().rev().take(10_000).cloned());
        }
    }
    None
}

// ------------------------------------------------------------ sumário

pub fn sumario(doc: &Doc) -> Vec<ItemSumario> {
    let mut v = vec![];
    let Some(raiz) = doc.catalogo().and_then(|c| doc.pega_dic(&c, b"Outlines")) else { return v };
    let mut vistos = HashSet::new();
    // (objeto, nível): o irmão espera embaixo do filho.
    let mut pilha = vec![(raiz.get(&b"First"[..]).cloned().unwrap_or_default(), 0usize)];
    while let Some((o, nivel)) = pilha.pop() {
        // Um item sem referência não tem como ser seguido sem risco de laço.
        let Obj::Ref(n, _) = o else { continue };
        if !vistos.insert(n) || v.len() >= MAX_ITENS {
            continue;
        }
        let Some(d) = como_dic(doc.r(&o)) else { continue };
        let titulo = doc.pega(&d, b"Title").texto().map(|s| linha(s, 300)).unwrap_or_default();
        let aberto = doc.pega(&d, b"Count").int().unwrap_or(0) > 0;
        v.push(ItemSumario { nivel, titulo: if titulo.is_empty() { "(sem título)".into() } else { titulo }, alvo: alvo(doc, &d), aberto });
        if let Some(p) = d.get(&b"Next"[..]) {
            pilha.push((p.clone(), nivel));
        }
        if let Some(f) = d.get(&b"First"[..])
            && nivel < 32
        {
            pilha.push((f.clone(), nivel + 1));
        }
    }
    v
}

// ------------------------------------------------------------ links

pub fn links(doc: &Doc, p: &Pag) -> Vec<Link> {
    let mut v = vec![];
    let a = doc.pega(&p.dic, b"Annots");
    for o in a.arr().map(|a| a.as_slice()).unwrap_or(&[]).iter().take(4 * MAX_LINKS) {
        let Some(d) = como_dic(doc.r(o)) else { continue };
        if doc.pega(&d, b"Subtype").nome() != Some(b"Link") || v.len() >= MAX_LINKS {
            continue;
        }
        // Escondida.
        if doc.pega(&d, b"F").int().unwrap_or(0) & 2 != 0 {
            continue;
        }
        let r = d.get(&b"Rect"[..]).map(|o| doc.numeros(o)).unwrap_or_default();
        let (Ok(r), Some(alvo)) = (<[f64; 4]>::try_from(r), alvo(doc, &d)) else { continue };
        v.push(Link { caixa: p.fracao_ret(r), alvo });
    }
    v
}

// ------------------------------------------------------------ propriedades

pub fn propriedades(doc: &Doc) -> Vec<(&'static str, String)> {
    let t = doc.trailer.borrow().clone();
    let info: Rc<Dic> = doc.pega_dic(&t, b"Info").unwrap_or_default();
    let mut v = vec![];
    for (k, n) in [(&b"Title"[..], "Título"), (b"Author", "Autor"), (b"Subject", "Assunto"), (b"Keywords", "Palavras-chave"), (b"Creator", "Criado com"), (b"Producer", "Gerado por")] {
        if let Some(s) = doc.pega(&info, k).texto() {
            v.push((n, linha(s, 500)));
        }
    }
    for (k, n) in [(&b"CreationDate"[..], "Criado em"), (b"ModDate", "Modificado em")] {
        if let Some(s) = doc.pega(&info, k).texto() {
            v.push((n, data(&texto(s))));
        }
    }
    v.push(("Versão do PDF", doc.versao()));
    let p = match &doc.cripto {
        None => "Nenhuma".to_string(),
        Some(c) => {
            let q = c.permissoes;
            let sim = |b: bool| if b { "sim" } else { "não" };
            format!("{} (copiar: {}, imprimir: {})", c.nome, sim(q.copiar), sim(q.imprimir))
        }
    };
    v.push(("Proteção", p));
    v.retain(|(_, s)| !s.is_empty());
    v
}

/// "D:20260102030405-03'00'" vira "02/01/2026 03:04".
fn data(s: &str) -> String {
    let t = s.strip_prefix("D:").unwrap_or(s);
    let d: String = t.chars().take_while(char::is_ascii_digit).collect();
    let p = |a: usize, b: usize| d.get(a..b);
    match (p(0, 4), p(4, 6), p(6, 8)) {
        (Some(a), Some(m), Some(dia)) => match (p(8, 10), p(10, 12)) {
            (Some(h), Some(mi)) => format!("{dia}/{m}/{a} {h}:{mi}"),
            _ => format!("{dia}/{m}/{a}"),
        },
        _ => linha(s.as_bytes(), 60),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn textos() {
        assert_eq!(texto(b"\xFE\xFF\0A\0\xE7"), "Aç");
        assert_eq!(texto(b"\xEF\xBB\xBF\xC3\xA7"), "ç");
        assert_eq!(texto(b"caf\xE9 \x80"), "café •");
        assert_eq!(para_pdfdoc("é•"), [0xE9, 0x80]);
        assert_eq!(linha(b"a\nb\0", 9), "a b");
    }
    #[test]
    fn datas() {
        assert_eq!(data("D:20261224153000-03'00'"), "24/12/2026 15:30");
        assert_eq!(data("D:2026"), "D:2026");
        assert_eq!(data("20261224"), "24/12/2026");
    }
}
