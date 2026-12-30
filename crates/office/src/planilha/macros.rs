//! Macros: lê e grava o projeto VBA (MS-OVBA) dos arquivos .xlsm/.xls/.xlam. Só o texto dos módulos entra no programa; a execução é do intérprete próprio da tela.
use super::{livro::*, oforms, ops::Ed};
use crate::comum::{self as k, lista, t, Partes};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use std::io::{Cursor, Read, Write};

const ALTOS: [char; 32] = ['€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ'];
pub(super) fn ansi(d: &[u8]) -> String { d.iter().map(|b| match b { 0x80..=0x9F => ALTOS[(*b - 0x80) as usize], b => *b as char }).collect() }
pub(super) fn para_ansi(s: &str) -> Vec<u8> { s.chars().map(|c| match c as u32 { x @ (0..=0x7F | 0xA0..=0xFF) => x as u8, _ => ALTOS.iter().position(|a| *a == c).map_or(b'?', |i| 0x80 + i as u8) }).collect() }
fn bits(d: usize) -> u32 { let mut n = 4; while (1usize << n) < d { n += 1 } n }

/// Descompacta um contêiner do MS-OVBA (2.4.1).
pub fn abre(d: &[u8]) -> Result<Vec<u8>> {
    if d.first() != Some(&1) { bail!("módulo VBA com assinatura desconhecida") }
    let mut o: Vec<u8> = vec![]; let mut i = 1;
    while i + 2 <= d.len() {
        let h = u16::from_le_bytes([d[i], d[i + 1]]); let fim = (i + (h & 0xFFF) as usize + 3).min(d.len()); i += 2;
        if h & 0x8000 == 0 { o.extend_from_slice(&d[i..fim]); i = fim; continue }
        let ini = o.len();
        while i < fim { let f = d[i]; i += 1; for b in 0..8 { if i >= fim { break } if f >> b & 1 == 0 { o.push(d[i]); i += 1; continue }
            if i + 1 >= fim { i = fim; break } let q = u16::from_le_bytes([d[i], d[i + 1]]) as usize; i += 2; let n = bits(o.len() - ini); let ms = 0xFFFFusize >> n; let (tam, dist) = ((q & ms) + 3, (q >> (16 - n)) + 1);
            if dist > o.len() - ini { bail!("módulo VBA danificado") } for _ in 0..tam { o.push(o[o.len() - dist]) } } }
        if o.len() > 64 << 20 { bail!("projeto VBA grande demais") }
    }
    Ok(o)
}
/// Compacta no mesmo formato, um bloco de 4096 por vez.
pub fn fecha(d: &[u8]) -> Vec<u8> {
    let mut o = vec![1u8];
    for c in d.chunks(4096) {
        let mut z: Vec<u8> = vec![]; let mut i = 0;
        while i < c.len() { let pf = z.len(); z.push(0); for b in 0..8 { if i >= c.len() { break } let n = bits(i); let mx = (0xFFFFusize >> n) + 3; let (mut mt, mut md) = (0, 0); for j in (0..i).rev() { let mut q = 0; while i + q < c.len() && q < mx && c[j + q] == c[i + q] { q += 1 } if q > mt { mt = q; md = i - j; if q == mx { break } } }
            if mt >= 3 { z[pf] |= 1 << b; z.extend_from_slice(&((((md - 1) << (16 - n)) | (mt - 3)) as u16).to_le_bytes()); i += mt } else { z.push(c[i]); i += 1 } } }
        if z.len() >= 4096 { let mut q = c.to_vec(); q.resize(4096, b' '); o.extend_from_slice(&0x3FFFu16.to_le_bytes()); o.extend(q) } else { o.extend_from_slice(&(0xB000u16 | (z.len() - 1) as u16).to_le_bytes()); o.extend(z) }
    }
    o
}
fn sem_atributos(s: &str) -> String { let s = s.replace("\r\n", "\n"); let mut v: Vec<&str> = s.split('\n').collect(); if v.first().is_some_and(|l| l.starts_with("VERSION ")) { if let Some(i) = v.iter().position(|l| l.trim() == "END") { v.drain(..=i); } } v.retain(|l| !l.starts_with("Attribute ")); v.join("\n").trim_end().to_string() }

/// Módulos de um vbaProject.bin (ou do .xls inteiro, que guarda o projeto numa pasta interna).
pub fn ler(d: &[u8]) -> Result<Vec<Value>> {
    let mut c = cfb::CompoundFile::open(Cursor::new(d)).map_err(|e| anyhow!("projeto VBA ilegível: {e}"))?;
    let raiz = c.walk().find(|e| e.is_stream() && e.name().eq_ignore_ascii_case("dir") && e.path().parent().and_then(|p| p.file_name()).is_some_and(|n| n.eq_ignore_ascii_case("VBA"))).map(|e| e.path().to_path_buf()).ok_or_else(|| anyhow!("o arquivo não tem macros"))?;
    let fluxos: Vec<std::path::PathBuf> = c.walk().filter(|e| e.is_stream()).map(|e| e.path().to_path_buf()).collect();
    let mut le = |p: &std::path::Path| -> Result<Vec<u8>> { let mut v = vec![]; c.open_stream(p)?.take(64 << 20).read_to_end(&mut v)?; Ok(v) };
    let dir = abre(&le(&raiz)?)?; let pasta = raiz.parent().unwrap().to_path_buf();
    let mut i = 0; let mut v: Vec<(String, String, usize, &str)> = vec![];
    while i + 6 <= dir.len() {
        let id = u16::from_le_bytes([dir[i], dir[i + 1]]); let mut tam = u32::from_le_bytes(dir[i + 2..i + 6].try_into().unwrap()) as usize; i += 6; if id == 9 { tam = 6 } if i + tam > dir.len() { break } let x = &dir[i..i + tam]; i += tam;
        match id { 0x19 => v.push((ansi(x), String::new(), 0, "padrao")), 0x47 => if let Some(m) = v.last_mut() { m.0 = String::from_utf16_lossy(&x.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect::<Vec<_>>()) },
            0x32 => if let Some(m) = v.last_mut() { m.1 = String::from_utf16_lossy(&x.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect::<Vec<_>>()) }, 0x1A => if let Some(m) = v.last_mut() { m.1 = ansi(x) },
            0x31 if tam == 4 => if let Some(m) = v.last_mut() { m.2 = u32::from_le_bytes(x.try_into().unwrap()) as usize }, 0x22 => if let Some(m) = v.last_mut() { m.3 = "classe" }, 0x10 => break, _ => {} }
    }
    let mut r = vec![];
    for (nome, fluxo, pos, tp) in v { let Ok(b) = le(&pasta.join(&fluxo)) else { continue }; let s = ansi(&abre(b.get(pos..).unwrap_or(&[]))?); let doc = s.lines().any(|l| l.starts_with("Attribute VB_Base = \"0{000208")); let tp = if doc { "documento" } else if s.lines().any(|l| l.starts_with("Attribute VB_Base = \"0{") && l.contains("}{")) { "formExcel" } else { tp }; let mut m = json!({"nome":nome,"tipo":tp,"codigo":sem_atributos(&s)}); if tp == "formExcel" { let des = [&nome, &fluxo].into_iter().map(|n| pasta.parent().unwrap_or(&pasta).join(n)).find_map(|b| { let f: Vec<_> = fluxos.iter().filter(|p| p.starts_with(&b)).cloned().collect(); (!f.is_empty()).then_some((b, f)) }); if let Some((b, f)) = des { let mut a = oforms::Arqs::new(); for q in f { if let (Ok(d), Ok(r)) = (le(&q), q.strip_prefix(&b)) { a.insert(r.to_string_lossy().replace('\\', "/"), d); } } if let Ok(d) = oforms::le(&a) { m["tipo"] = json!("formulario"); m["form"] = d; m["excel"] = json!(true) } } } r.push(m) }
    Ok(r)
}

fn cifra(chave: u8, dado: &[u8], semente: u8) -> String {
    let mut o = vec![semente, semente ^ 2, semente ^ chave]; let (mut u1, mut e1, mut e2) = (chave, semente ^ chave, semente ^ 2);
    let mut poe = |b: u8, o: &mut Vec<u8>| { let z = b ^ e2.wrapping_add(u1); o.push(z); e2 = e1; e1 = z; u1 = b };
    for _ in 0..(semente & 6) / 2 { poe(0x4C, &mut o) } for b in (dado.len() as u32).to_le_bytes() { poe(b, &mut o) } for b in dado { poe(*b, &mut o) }
    o.iter().map(|b| format!("{b:02X}")).collect()
}
/// Projeto com os módulos da pasta, em cima do projeto que veio no arquivo (referências, senha e desenhos dos formulários ficam).
pub fn grava(l: &Livro) -> Result<Vec<u8>> { grava_sobre(l.cfg["vba"].as_str().and_then(|b| k::de_b64(b).ok()).as_deref(), &completos(l)) }
/// Projeto novo só com os módulos dados; `base` no módulo de documento troca o identificador do objeto dono.
pub fn grava_mods(mods: &[Value]) -> Result<Vec<u8>> { edita(Proj::vazio(), mods) }
/// Muda o projeto original; se ele não abrir, monta um novo.
pub fn grava_sobre(orig: Option<&[u8]>, mods: &[Value]) -> Result<Vec<u8>> { match orig.and_then(|d| Proj::abre(d).ok()) { Some(p) => edita(p, mods), None => grava_mods(mods) } }
/// O projeto isolado de um arquivo que o guarda junto com outras coisas (.xls), no formato do vbaProject.bin.
pub fn projeto(d: &[u8]) -> Option<Vec<u8>> { Proj::abre(d).ok()?.fecha().ok() }
/// Partes do projeto: fluxos e pastas, com o caminho a partir da raiz dele, e o `dir` já aberto em registros.
struct Proj { f: std::collections::BTreeMap<String, Vec<u8>>, cls: std::collections::BTreeMap<String, uuid::Uuid>, cab: Vec<(u16, Vec<u8>)>, mods: Vec<Vec<(u16, Vec<u8>)>>, fim: Vec<(u16, Vec<u8>)> }
fn u16s(s: &str) -> Vec<u8> { s.encode_utf16().flat_map(u16::to_le_bytes).collect() }
fn de_u16s(x: &[u8]) -> String { String::from_utf16_lossy(&x.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect::<Vec<_>>()) }
fn reg<'a>(g: &'a [(u16, Vec<u8>)], id: u16) -> Option<&'a [u8]> { g.iter().find(|r| r.0 == id).map(|r| r.1.as_slice()) }
fn nome_de(g: &[(u16, Vec<u8>)], u: u16, a: u16) -> String { reg(g, u).filter(|x| !x.is_empty()).map(de_u16s).or_else(|| reg(g, a).map(ansi)).unwrap_or_default() }
impl Proj {
    fn abre(d: &[u8]) -> Result<Proj> {
        let mut c = cfb::CompoundFile::open(Cursor::new(d))?; let base = c.walk().find(|e| e.is_stream() && e.name().eq_ignore_ascii_case("dir") && e.path().parent().and_then(|p| p.file_name()).is_some_and(|n| n.eq_ignore_ascii_case("VBA"))).and_then(|e| e.path().parent()?.parent().map(|p| p.to_path_buf())).ok_or_else(|| anyhow!("o arquivo não tem macros"))?;
        let v: Vec<(std::path::PathBuf, String, bool, uuid::Uuid)> = c.walk().filter_map(|e| { let r = e.path().strip_prefix(&base).ok()?.to_string_lossy().replace('\\', "/"); (!r.is_empty()).then(|| (e.path().to_path_buf(), r, e.is_stream(), *e.clsid())) }).collect(); let mut p = Proj { f: Default::default(), cls: Default::default(), cab: vec![], mods: vec![], fim: vec![] };
        for (q, r, fl, id) in v { if fl { let mut b = vec![]; c.open_stream(&q)?.take(64 << 20).read_to_end(&mut b)?; p.f.insert(r, b); } else { p.cls.insert(r, id); } }
        let k = p.f.keys().find(|k| k.eq_ignore_ascii_case("VBA/dir")).cloned().ok_or_else(|| anyhow!("projeto sem índice"))?; let dir = abre(&p.f.remove(&k).unwrap())?; let mut i = 0; let mut fim = false;
        while i + 6 <= dir.len() { let id = u16::from_le_bytes([dir[i], dir[i + 1]]); let mut tam = u32::from_le_bytes(dir[i + 2..i + 6].try_into().unwrap()) as usize; i += 6; if id == 9 { tam = 6 } let x = dir.get(i..i + tam).ok_or_else(|| anyhow!("índice do projeto cortado"))?.to_vec(); i += tam; if id == 0x19 { p.mods.push(vec![]) } if id == 0x10 { fim = true } if fim { p.fim.push((id, x)) } else if let Some(m) = p.mods.last_mut() { m.push((id, x)) } else { p.cab.push((id, x)) } }
        if p.f.keys().any(|k| k.eq_ignore_ascii_case("PROJECT")) && reg(&p.cab, 3).is_none_or(|x| x == [0xE4, 4]) { Ok(p) } else { bail!("projeto em outra página de código") }
    }
    fn vazio() -> Proj {
        let mut cab: Vec<(u16, Vec<u8>)> = vec![]; let mut poe = |id: u16, x: &[u8]| cab.push((id, x.to_vec())); poe(1, &3u32.to_le_bytes()); poe(2, &0x409u32.to_le_bytes()); poe(0x14, &0x409u32.to_le_bytes()); poe(3, &1252u16.to_le_bytes()); poe(4, b"VBAProject"); for i in [5, 0x40, 6, 0x3D] { poe(i, b"") } poe(7, &[0; 4]); poe(8, &[0; 4]); poe(9, &[0x2B, 0x1C, 0xF6, 0x65, 0x13, 0]); poe(0x0C, b""); poe(0x3C, b"");
        for (n, lib) in [("stdole", "*\\G{00020430-0000-0000-C000-000000000046}#2.0#0#C:\\Windows\\System32\\stdole2.tlb#OLE Automation"), ("Office", "*\\G{2DF8D04C-5BFA-101B-BDE5-00AA0044DE52}#2.0#0#C:\\Program Files\\Common Files\\Microsoft Shared\\OFFICE16\\MSO.DLL#Microsoft Office 16.0 Object Library")] { cab.extend(refere(n, lib)) }
        cab.push((0x0F, vec![0, 0])); cab.push((0x13, vec![0xFF, 0xFF])); const ID: &str = "{5C1F0B52-8A2D-4E0B-9C62-51D0F3A7B6E4}"; let ch = ID.bytes().fold(0u8, u8::wrapping_add);
        let pj = format!("ID=\"{ID}\"\r\nName=\"VBAProject\"\r\nHelpContextID=\"0\"\r\nVersionCompatible32=\"393222000\"\r\nCMG=\"{}\"\r\nDPB=\"{}\"\r\nGC=\"{}\"\r\n\r\n[Host Extender Info]\r\n&H00000001={{3832D640-CF90-11CF-8E43-00A0C911005A}};VBE;&H00000000\r\n\r\n[Workspace]\r\n", cifra(ch, &[0; 4], 0x10), cifra(ch, &[0], 0x22), cifra(ch, &[0xFF], 0x34));
        Proj { f: [("PROJECT".to_string(), para_ansi(&pj))].into(), cls: Default::default(), cab, mods: vec![], fim: vec![(0x10, vec![])] }
    }
    fn fecha(mut self) -> Result<Vec<u8>> {
        let mut dir: Vec<u8> = vec![]; let nm = self.mods.len() as u16; for (id, x) in self.cab.iter_mut() { if *id == 0x0F { *x = nm.to_le_bytes().to_vec() } } for (id, x) in self.cab.iter().chain(self.mods.iter().flatten()).chain(&self.fim) { dir.extend(id.to_le_bytes()); dir.extend((if *id == 9 { 4 } else { x.len() as u32 }).to_le_bytes()); dir.extend(x) }
        self.f.insert("VBA/dir".into(), fecha(&dir)); self.f.entry("VBA/_VBA_PROJECT".into()).or_insert(vec![0xCC, 0x61, 0xFF, 0xFF, 0, 0, 0]);
        let mut c = cfb::CompoundFile::create(Cursor::new(vec![]))?; let mut feitas = std::collections::HashSet::new(); for (k, d) in &self.f { let mut q = String::new(); let ps: Vec<&str> = k.split('/').collect(); for x in &ps[..ps.len() - 1] { q += "/"; q += x; if feitas.insert(q.clone()) { c.create_storage(&q)?; if let Some(id) = self.cls.get(&q[1..]).filter(|i| !i.is_nil()) { c.set_storage_clsid(&q, *id)? } } } c.create_stream(format!("/{k}"))?.write_all(d)? } c.flush()?; Ok(c.into_inner().into_inner())
    }
    fn pasta(&self, nome: &str) -> oforms::Arqs { let b = format!("{}/", nome.to_lowercase()); self.f.iter().filter(|(k, _)| k.to_lowercase().starts_with(&b)).map(|(k, v)| (k.chars().skip(b.chars().count()).collect(), v.clone())).collect() }
    fn tira_pasta(&mut self, nome: &str) { let b = format!("{}/", nome.to_lowercase()); self.f.retain(|k, _| !k.to_lowercase().starts_with(&b)); }
}
fn refere(n: &str, lib: &str) -> Vec<(u16, Vec<u8>)> { let mut x = (lib.len() as u32).to_le_bytes().to_vec(); x.extend(lib.as_bytes()); x.extend([0; 6]); vec![(0x16, n.as_bytes().to_vec()), (0x3E, u16s(n)), (0x0D, x)] }
/// Nome do procedimento (ou da variável WithEvents) declarado na linha, para devolver o atributo que o arquivo guarda junto dela.
fn declara(l: &str) -> Option<String> { let mut w = l.split(|c: char| c.is_whitespace() || c == '(').filter(|s| !s.is_empty()).peekable(); let mut proc_ = false; while let Some(x) = w.next() { match x.to_lowercase().as_str() { "public" | "private" | "friend" | "static" | "dim" | "global" => {} "sub" | "function" | "property" => { if x.eq_ignore_ascii_case("property") { w.next(); } proc_ = true } "withevents" => proc_ = true, y => return proc_.then(|| y.trim_end_matches(['%', '&', '!', '#', '@', '$']).to_string()) } } None }
/// Texto completo do módulo: cabeçalho de atributos do original com o código novo.
fn com_cabecalho(velho: &str, nome: &str, codigo: &str) -> String {
    let v = velho.replace("\r\n", "\n"); let mut cab = vec![]; let mut pr: Vec<(String, String)> = vec![]; for l in v.lines().filter(|l| l.starts_with("Attribute ")) { if l.starts_with("Attribute VB_Name") { cab.push(format!("Attribute VB_Name = \"{nome}\"")) } else if l.starts_with("Attribute VB_") { cab.push(l.into()) } else if let Some(n) = l[10..].split('.').next() { pr.push((n.to_lowercase(), l.into())) } }
    let mut o = cab.join("\r\n"); o += "\r\n"; for l in codigo.replace("\r\n", "\n").split('\n') { o += l; o += "\r\n"; if let Some(n) = declara(l).filter(|_| !pr.is_empty()) { pr.retain(|(k, a)| if *k == n { o += a; o += "\r\n"; false } else { true }) } } o
}
fn sem_itens(f: &Value) -> Value { let mut f = f.clone(); if let Some(v) = f["ctl"].as_array_mut() { for c in v { if matches!(t(c, "tipo"), "lista" | "combo") { if let Some(m) = c.as_object_mut() { m.remove("itens"); } } } } f }
fn edita(mut p: Proj, mods: &[Value]) -> Result<Vec<u8>> {
    let ig = |a: &str, b: &str| a.to_lowercase() == b.to_lowercase(); let mut usados = std::collections::HashSet::new(); let mut linhas: Vec<(String, Option<String>)> = vec![]; let grupos = std::mem::take(&mut p.mods);
    for mut g in grupos {
        let (nome, fluxo) = (nome_de(&g, 0x47, 0x19), nome_de(&g, 0x32, 0x1A)); let kf = p.f.keys().find(|k| ig(k, &format!("VBA/{fluxo}"))).cloned(); let bruto = kf.and_then(|k| p.f.remove(&k)).unwrap_or_default(); let pos = reg(&g, 0x31).filter(|x| x.len() == 4).map_or(0, |x| u32::from_le_bytes(x.try_into().unwrap()) as usize); let src = abre(bruto.get(pos..).unwrap_or(&[]))?; let txt = ansi(&src);
        let m = mods.iter().enumerate().find(|(i, m)| !usados.contains(i) && ig(m["era"].as_str().unwrap_or(t(m, "nome")), &nome)); let Some((i, m)) = m else { p.tira_pasta(&nome); linhas.push((nome, None)); continue }; usados.insert(i); let nv = t(m, "nome"); let mudou = nv != nome;
        let novo = if !mudou && sem_atributos(&txt) == sem_atributos(t(m, "codigo")) { src } else { para_ansi(&com_cabecalho(&txt, nv, t(m, "codigo"))) }; for r in g.iter_mut() { match r.0 { 0x19 | 0x1A => if mudou { r.1 = para_ansi(nv) }, 0x47 | 0x32 => if mudou { r.1 = u16s(nv) }, 0x31 => r.1 = vec![0; 4], _ => {} } } p.f.insert(format!("VBA/{}", if mudou { nv } else { &fluxo }), fecha(&novo));
        let velha = p.pasta(&nome); if !velha.is_empty() { let muda_des = m["tipo"] == "formulario" && oforms::le(&velha).ok().is_none_or(|v| sem_itens(&v) != sem_itens(&m["form"])); if muda_des { p.tira_pasta(&nome); poe_form(&mut p, nv, &m["form"])? } else if mudou { let cl: Vec<_> = p.cls.iter().filter_map(|(k, v)| k.to_lowercase().strip_prefix(&format!("{}/", nome.to_lowercase())).map(|_| (format!("{nv}{}", &k[nome.len()..]), *v))).collect(); p.tira_pasta(&nome); p.cls.extend(cl); for (k, v) in velha { let v = if k == "\u{3}VBFrame" { let s = ansi(&v); let i = s.find("} ").map(|i| i + 2); match i.and_then(|i| s[i..].find(['\r', '\n']).map(|j| (i, i + j))) { Some((i, j)) => para_ansi(&format!("{}{nv} {}", &s[..i], &s[j..])), None => v } } else { v }; p.f.insert(format!("{nv}/{k}"), v); } } }
        linhas.push((nome, Some(nv.into()))); p.mods.push(g)
    }
    let mut novas = vec![]; for (i, m) in mods.iter().enumerate() { if usados.contains(&i) { continue } let n = t(m, "nome"); let tp = t(m, "tipo"); if tp == "formExcel" { bail!("o formulário {n} veio sem o desenho") } let a = para_ansi(n); let e = || vec![]; p.mods.push(vec![(0x19, a.clone()), (0x47, u16s(n)), (0x1A, a), (0x32, u16s(n)), (0x1C, e()), (0x48, e()), (0x31, vec![0; 4]), (0x1E, vec![0; 4]), (0x2C, vec![0xFF, 0xFF]), (if tp == "padrao" { 0x21 } else { 0x22 }, e()), (0x2B, e())]);
        let doc = tp == "documento"; let form = tp == "formulario"; let mut s = format!("Attribute VB_Name = \"{n}\"\r\n"); if tp != "padrao" { let base = if let Some(q) = m["base"].as_str() { format!("Attribute VB_Base = \"{q}\"\r\n") } else if doc { format!("Attribute VB_Base = \"0{{000208{}-0000-0000-C000-000000000046}}\"\r\n", if m["pasta"] == true { "19" } else { "20" }) } else if form { let g = |k: &str| crate::cena::smart::guid(&format!("form {k} {n} {}", t(m, "codigo").len())); format!("Attribute VB_Base = \"0{}{}\"\r\n", g("a"), g("b")) } else { String::new() }; let vf = |b: bool| if b { "True" } else { "False" }; s += &format!("{base}Attribute VB_GlobalNameSpace = False\r\nAttribute VB_Creatable = False\r\nAttribute VB_PredeclaredId = {}\r\nAttribute VB_Exposed = {}\r\nAttribute VB_TemplateDerived = False\r\nAttribute VB_Customizable = {}\r\n", vf(doc || form), vf(doc), vf(doc)) }
        s += &t(m, "codigo").replace("\r\n", "\n").replace('\n', "\r\n"); s += "\r\n"; p.f.insert(format!("VBA/{n}"), fecha(&para_ansi(&s))); if form { poe_form(&mut p, n, &m["form"])? } novas.push((n.to_string(), tp.to_string())) }
    if mods.iter().any(|m| m["tipo"] == "formulario") && !p.cab.iter().any(|r| r.0 == 0x16 && r.1.eq_ignore_ascii_case(b"MSForms")) { let i = p.cab.iter().position(|r| r.0 == 0x0F).unwrap_or(p.cab.len()); p.cab.splice(i..i, refere("MSForms", "*\\G{0D452EE1-E08F-101A-852E-02608C4D0BB4}#2.0#0#C:\\Windows\\System32\\FM20.DLL#Microsoft Forms 2.0 Object Library")); }
    // Texto do projeto: tira, renomeia e acrescenta linhas; o resto (senha, referências, janelas) fica como veio.
    let kp = p.f.keys().find(|k| k.eq_ignore_ascii_case("PROJECT")).cloned().unwrap(); let tx = ansi(&p.f[&kp]).replace("\r\n", "\n"); let mut o: Vec<String> = vec![]; let mut sec = String::new(); let mut ult = 1; let troca = |n: &str| linhas.iter().find(|l| ig(&l.0, n)).map(|l| l.1.clone());
    for l in tx.trim_end().split('\n') { if l.starts_with('[') { sec = l.into() } let (a, b) = l.split_once('=').unwrap_or((l, "")); if sec.is_empty() && matches!(a, "Document" | "Module" | "Class" | "BaseClass") { let (n, r) = b.split_once('/').map_or((b, String::new()), |x| (x.0, format!("/{}", x.1))); match troca(n) { Some(None) => continue, Some(Some(nv)) => o.push(format!("{a}={nv}{r}")), None => o.push(l.into()) } ult = o.len() } else if sec == "[Workspace]" { match troca(a) { Some(None) => continue, Some(Some(nv)) => o.push(format!("{nv}={b}")), None => o.push(l.into()) } } else { o.push(l.into()); if sec.is_empty() && matches!(a, "Package" | "ID") { ult = o.len() } } }
    let mut add: Vec<String> = novas.iter().map(|(n, tp)| match tp.as_str() { "documento" => format!("Document={n}/&H00000000"), "classe" => format!("Class={n}"), "formulario" => format!("BaseClass={n}"), _ => format!("Module={n}") }).collect(); if novas.iter().any(|x| x.1 == "formulario") && !o.iter().any(|l| l.starts_with("Package=")) { add.insert(0, "Package={AC9F2F90-E877-11CE-9F68-00AA00574A4F}".into()) } o.splice(ult..ult, add); if !o.iter().any(|l| l == "[Workspace]") { o.push(String::new()); o.push("[Workspace]".into()) } o.extend(novas.iter().map(|(n, tp)| format!("{n}=0, 0, 0, 0, C{}", if tp == "formulario" { ", 0, 0, 0, 0, C" } else { "" }))); p.f.insert(kp, para_ansi(&(o.join("\r\n") + "\r\n")));
    let mut wm: Vec<u8> = vec![]; for g in &p.mods { let n = nome_de(g, 0x47, 0x19); wm.extend(para_ansi(&n)); wm.push(0); wm.extend(u16s(&n)); wm.extend([0, 0]) } wm.extend([0, 0]); p.f.retain(|k, _| !ig(k, "PROJECTwm") && !k.to_lowercase().starts_with("vba/__srp_") && !ig(k, "VBA/_VBA_PROJECT")); p.f.insert("PROJECTwm".into(), wm); p.fecha()
}
fn poe_form(p: &mut Proj, n: &str, f: &Value) -> Result<()> { for (k, d) in oforms::grava(n, f)? { if let Some(q) = k.strip_suffix("\u{1}CompObj").filter(|q| !q.is_empty()) { p.cls.insert(format!("{n}/{}", q.trim_end_matches('/')), uuid::Uuid::from_bytes_le(d[12..28].try_into().unwrap())); } p.f.insert(format!("{n}/{k}"), d); } Ok(()) }
/// Nome interno da pasta e das planilhas; o arquivo exige um módulo de documento para cada uma.
pub fn codinomes(l: &Livro) -> (String, Vec<String>) { let v = lista(&l.cfg["codinomes"]); (l.cfg["codPasta"].as_str().unwrap_or("EstaPasta_de_trabalho").into(), (0..l.abas.len()).map(|i| v.get(i).and_then(Value::as_str).map(String::from).unwrap_or(format!("Planilha{}", i + 1))).collect()) }
/// Formulários de macro: vão no projeto VBA, no formato do Office, e uma cópia fica num customXml com o que esse formato não guarda (itens das listas).
pub fn forms(l: &Livro) -> Vec<Value> { lista(&l.cfg["modulos"]).iter().filter(|m| m["tipo"] == "formulario").cloned().collect() }
/// Na abertura, devolve os formulários à lista de módulos.
pub fn junta_forms(l: &mut Livro) { let Some(o) = l.cfg.as_object_mut() else { return }; let Some(Value::Array(f)) = o.remove("formularios") else { return }; if !l.cfg["modulos"].is_array() { l.cfg["modulos"] = json!([]) } if let Some(c) = l.cfg["modulos"].as_array_mut() { for m in f { match c.iter_mut().find(|x| t(x, "nome").eq_ignore_ascii_case(t(&m, "nome"))) { Some(x) => if x["form"].is_object() && m["form"].is_object() { oforms::completa(&mut x["form"], &m["form"]) }, None => c.push(m) } } } }
fn confere_form(f: &Value) -> Result<()> {
    let med = |v: &Value, a: f64, z: f64| v.as_f64().is_some_and(|x| x >= a && x <= z); if !med(&f["w"], 60., 1200.) || !med(&f["h"], 40., 900.) { bail!("tamanho do formulário inválido: largura de 60 a 1200 e altura de 40 a 900 pontos") } let cs = lista(&f["ctl"]); if cs.len() > 300 { bail!("um formulário aceita até 300 controles") } let mut vistos = std::collections::HashSet::new();
    for c in cs { let n = t(c, "nome"); if !n.chars().next().is_some_and(char::is_alphabetic) || !n.chars().all(|x| x.is_alphanumeric() || x == '_') || !vistos.insert(n.to_lowercase()) { bail!("nome de controle inválido ou repetido: {n}") } if !["rotulo", "texto", "botao", "caixa", "opcao", "lista", "combo", "quadro", "girar", "rolagem", "alternar", "imagem", "abas", "paginas"].contains(&t(c, "tipo")) { bail!("tipo de controle desconhecido: {}", t(c, "tipo")) } if !med(&c["x"], 0., 2000.) || !med(&c["y"], 0., 2000.) || !med(&c["w"], 6., 2000.) || !med(&c["h"], 6., 2000.) { bail!("medida inválida no controle {n}") } } Ok(())
}
fn completos(l: &Livro) -> Vec<Value> { let mut v: Vec<Value> = lista(&l.cfg["modulos"]).to_vec(); let (p, abas) = codinomes(l); let tem = |v: &[Value], n: &str| v.iter().position(|m| t(m, "nome").eq_ignore_ascii_case(n)); match tem(&v, &p) { Some(i) => v[i]["pasta"] = json!(true), None => v.insert(0, json!({"nome":p,"tipo":"documento","codigo":"","pasta":true})) } for a in abas { if tem(&v, &a).is_none() { v.push(json!({"nome":a,"tipo":"documento","codigo":""})) } } v }

/// Ao abrir: guarda o projeto original e mostra os módulos. Nada é executado aqui.
pub fn importa(l: &mut Livro, p: &Partes, princ: &str) { let Some(d) = p.iter().find(|(n, _)| n.ends_with("vbaProject.bin")).map(|x| x.1) else { return };
    let cod = |s: &str, tag: &str| s.find(&format!("<{tag} ")).and_then(|i| { let q = &s[i..]; let q = &q[..q.find('>')?]; let j = q.find("codeName=\"")? + 10; Some(q[j..].split('"').next()?.to_string()) }); if let Some(s) = k::texto_de(p, princ) { if let Some(c) = cod(s, "workbookPr") { l.cfg["codPasta"] = json!(c) } let rl = k::rels(p, princ); if let Ok(x) = k::xml(s) { l.cfg["codinomes"] = json!(x.descendants().filter(|n| n.tag_name().name() == "sheet").enumerate().map(|(i, n)| n.attributes().find(|a| a.name() == "id" && a.namespace().is_some()).and_then(|a| rl.get(a.value())).and_then(|r| k::texto_de(p, &r.0)).and_then(|s| cod(s, "sheetPr")).unwrap_or(format!("Planilha{}", i + 1))).collect::<Vec<_>>()) } }
    // Projeto que não dá para ler fica guardado como veio, para não se perder ao salvar.
    l.cfg["vba"] = json!(k::para_b64(d)); if let Ok(v) = ler(d) { l.cfg["modulos"] = json!(v); } }
pub fn bin(l: &Livro) -> Option<Vec<u8>> { if l.cfg["vbaMudou"] != true { if let Some(d) = l.cfg["vba"].as_str().and_then(|b| k::de_b64(b).ok()) { return Some(d) } } if lista(&l.cfg["modulos"]).is_empty() { None } else { grava(l).ok() } }
/// Na gravação: os nomes internos que ligam cada módulo de documento à sua planilha.
pub fn nomes_xml(l: &Livro, p: &mut Partes) { let (pasta, abas) = codinomes(l); if let Some(s) = k::texto_de(p, "xl/workbook.xml").filter(|s| !s.contains("codeName=")) { let s = s.replacen("<workbookPr", &format!("<workbookPr codeName=\"{}\"", k::esc(&pasta)), 1); p.insert("xl/workbook.xml".into(), s.into_bytes()); }
    for (i, c) in abas.iter().enumerate() { let nm = super::grava::caminho(l, i); let Some(s) = k::texto_de(p, &nm).filter(|s| !s.contains("codeName=")).map(String::from) else { continue }; let s = if s.contains("<sheetPr") { s.replacen("<sheetPr", &format!("<sheetPr codeName=\"{}\"", k::esc(c)), 1) } else { let Some(a) = s.find("<worksheet").and_then(|i| s[i..].find('>').map(|j| i + j + 1)) else { continue }; format!("{}<sheetPr codeName=\"{}\"/>{}", &s[..a], k::esc(c), &s[a..]) }; p.insert(nm, s.into_bytes()); } }
/// Módulos de outro arquivo (.xlsm, .xlam ou .xls), para trazer ou usar como suplemento.
pub fn de_arquivo(d: &[u8]) -> Result<Vec<Value>> { if d.starts_with(b"PK") { let p = k::abrir_zip(d)?; let b = p.iter().find(|(n, _)| n.ends_with("vbaProject.bin")).ok_or_else(|| anyhow!("o arquivo não tem macros"))?.1; ler(b) } else { ler(d) } }
pub fn lista_mods(l: &Livro) -> Value { let (pasta, abas) = codinomes(l); json!({"pasta":pasta,"codinomes":abas,"modulos":if l.cfg["modulos"].is_array() { l.cfg["modulos"].clone() } else { json!([]) }}) }

impl Ed<'_> { pub(super) fn macros(&mut self, o: &Value) -> Result<Value> { if !self.l.cfg["modulos"].is_array() { self.l.cfg["modulos"] = json!([]) } let c = self.l.cfg["modulos"].as_array_mut().unwrap(); let ac = |c: &[Value], n: &str| c.iter().position(|m| t(m, "nome").eq_ignore_ascii_case(n));
    if o["form"].is_object() { confere_form(&o["form"])?; if let Some(i) = ac(c, o["antigo"].as_str().unwrap_or(t(o, "nome")).trim()) { let k = &c[i]; if (k["tipo"] == "formExcel" || k["form"]["externos"].as_u64().unwrap_or(0) > 0) && sem_itens(&k["form"]) != sem_itens(&o["form"]) { bail!("este formulário tem controles de outros programas, que o desenho daqui não sabe refazer. O código pode ser mudado; o desenho, só no Excel") } } } else if o["tipo"] == "formulario" && ac(c, t(o, "nome").trim()).is_none() { bail!("formulário novo precisa do desenho em 'form'") }
    let r = match t(o, "op") {
        "modulo" => { let nm = t(o, "nome").trim().to_string(); if nm.is_empty() || nm.chars().count() > 31 || !nm.chars().next().is_some_and(char::is_alphabetic) || !nm.chars().all(|x| x.is_alphanumeric() || x == '_') { bail!("nome de módulo inválido: comece com letra e use só letras, números e _") } let an = o["antigo"].as_str().unwrap_or(&nm); let i = ac(c, an); if let Some(j) = ac(c, &nm) { if Some(j) != i { bail!("já existe um módulo chamado {nm}") } } match i { Some(i) => { if t(&c[i], "nome") != nm && !c[i]["era"].is_string() { c[i]["era"] = c[i]["nome"].clone() } c[i]["nome"] = json!(nm); if let Some(s) = o["codigo"].as_str() { c[i]["codigo"] = json!(s) } if o["form"].is_object() { c[i]["form"] = o["form"].clone() } } None => { let mut m = json!({"nome":nm,"tipo":o["tipo"].as_str().unwrap_or("padrao"),"codigo":t(o, "codigo")}); if o["form"].is_object() { m["form"] = o["form"].clone() } c.push(m) } } json!({"nome":nm}) }
        "excluirModulo" => { let i = ac(c, t(o, "nome")).ok_or_else(|| anyhow!("módulo não encontrado"))?; if c[i]["tipo"] == "documento" { c[i]["codigo"] = json!("") } else { c.remove(i); } Value::Null }
        x => bail!("operação desconhecida: {x}") };
    self.l.cfg["vbaMudou"] = json!(true); Ok(r) } }
