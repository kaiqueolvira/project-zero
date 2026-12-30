//! Proteção de planilha e de pasta: senha guardada como o Excel guarda (SHA-512 com sal), permissões e intervalos liberados.
use super::{formula::*, livro::*, ops::Ed};
use crate::comum::{self as k, at, atn, b, filho, filhos, lista, t, No};
use anyhow::{bail, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha512};

/// Permissão da tela, atributo do arquivo, texto, bloqueada quando o atributo falta.
pub const PERM: [(&str, &str, &str, bool); 15] = [("selBloq", "selectLockedCells", "Selecionar células bloqueadas", false), ("selLivre", "selectUnlockedCells", "Selecionar células desbloqueadas", false), ("formCel", "formatCells", "Formatar células", true), ("formCol", "formatColumns", "Formatar colunas", true), ("formLin", "formatRows", "Formatar linhas", true), ("insCol", "insertColumns", "Inserir colunas", true), ("insLin", "insertRows", "Inserir linhas", true), ("insLink", "insertHyperlinks", "Inserir links", true), ("excCol", "deleteColumns", "Excluir colunas", true), ("excLin", "deleteRows", "Excluir linhas", true), ("ordenar", "sort", "Classificar", true), ("filtrar", "autoFilter", "Usar AutoFiltro", true), ("dinamica", "pivotTables", "Usar Tabela Dinâmica", true), ("objetos", "objects", "Editar objetos", false), ("cenarios", "scenarios", "Editar cenários", false)];
const VOLTAS: u32 = 100_000;
pub(crate) fn hash(senha: &str, sal: &[u8], voltas: u32) -> String { let p: Vec<u8> = senha.encode_utf16().flat_map(|c| c.to_le_bytes()).collect(); let mut x = Sha512::new(); x.update(sal); x.update(&p); let mut h = x.finalize(); for i in 0..voltas { let mut x = Sha512::new(); x.update(h); x.update(i.to_le_bytes()); h = x.finalize() } k::para_b64(&h) }
/// Resumo de 16 bits dos arquivos antigos.
fn velho(s: &str) -> u16 { let mut h = 0u16; for c in s.chars().rev() { h = ((h >> 14) & 1) | ((h << 1) & 0x7fff); h ^= c as u32 as u16 } h = ((h >> 14) & 1) | ((h << 1) & 0x7fff); h ^ s.chars().count() as u16 ^ 0xCE4B }
/// Guarda uma senha (vazia = sem senha).
pub fn guarda(s: &str) -> Value { if s.is_empty() { return json!({}) } let mut sal = vec![0u8; 16]; { use std::hash::{BuildHasher, Hasher}; for q in sal.chunks_mut(8) { let mut a = std::collections::hash_map::RandomState::new().build_hasher(); a.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos())); q.copy_from_slice(&a.finish().to_le_bytes()) } } json!({"hash":hash(s, &sal, VOLTAS),"sal":k::para_b64(&sal),"voltas":VOLTAS}) }
pub fn tem_senha(g: &Value) -> bool { g["hash"].is_string() || g["velho"].is_string() }
pub fn confere(g: &Value, s: &str) -> bool { if let Some(h) = g["hash"].as_str() { return k::de_b64(t(g, "sal")).is_ok_and(|sal| hash(s, &sal, g["voltas"].as_u64().unwrap_or(0).min(10_000_000) as u32) == h) } match g["velho"].as_str() { Some(h) => u16::from_str_radix(h, 16) == Ok(velho(s)), None => true } }
/// Atributos de senha: `pre` vazio (planilha, intervalo) ou "workbook".
fn atr(g: &Value, pre: &str) -> String { let q = |s: &str| if pre.is_empty() { s.to_string() } else { format!("{pre}{}{}", s[..1].to_uppercase(), &s[1..]) }; if g["hash"].is_string() { format!(" {}=\"SHA-512\" {}=\"{}\" {}=\"{}\" {}=\"{}\"", q("algorithmName"), q("hashValue"), t(g, "hash"), q("saltValue"), t(g, "sal"), q("spinCount"), g["voltas"]) } else if let Some(v) = g["velho"].as_str() { format!(" {}=\"{v}\"", q("password")) } else { String::new() } }
fn le_atr(x: No, pre: &str) -> Value { let g = |s: &str| if pre.is_empty() { at(x, s) } else { at(x, &format!("{pre}{}{}", s[..1].to_uppercase(), &s[1..])) }; match (g("hashValue"), g("saltValue")) { (Some(h), Some(s)) if g("algorithmName") == Some("SHA-512") => json!({"hash":h,"sal":s,"voltas":g("spinCount").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0)}), (Some(_), _) => json!({"hash":"?","sal":"","voltas":0}), _ => match g("password") { Some(p) => json!({"velho":p}), None => json!({}) } } }
pub fn permite(a: &Aba, q: &str) -> bool { a.op.get("prot") != Some(&json!(true)) || a.op.get("protCfg").map(|c| lista(&c["permite"]).iter().any(|x| x == q)).unwrap_or(q == "selBloq" || q == "selLivre") }
/// O que cada operação exige numa planilha protegida ("" = não se aplica, "-" = nunca pode).
pub fn exige(o: &Value) -> &'static str { let col = t(o, "que") == "colunas"; match t(o, "op") { "formatar" | "decimais" | "borda" | "condicional" | "excluirCondicional" | "textoRico" => "formCel", "largura" => "formCol", "altura" => "formLin", "ocultar" | "reexibir" => if col { "formCol" } else { "formLin" }, "inserirLinhas" => "insLin", "inserirColunas" => "insCol", "excluirLinhas" => "excLin", "excluirColunas" => "excCol", "link" => "insLink", "classificar" => "ordenar", "filtro" | "filtrar" | "limparFiltro" | "segmentar" | "periodo" | "filtroTabela" => "filtrar", "atualizarDinamicas" | "dinamicaAcao" => "dinamica", "objeto" | "excluirObjeto" | "objetos" | "grafico" | "graficoInverter" | "graficoMover" | "comentario" | "minigrafico" | "excluirMinigrafico" | "segmentacao" | "linhaTempo" => "objetos", "cenario" => "cenarios", "mesclar" | "desmesclar" | "inserirCelulas" | "excluirCelulas" | "tabela" | "tabelaOpcao" | "subtotais" | "filtroAvancado" | "duplicadas" | "dinamica" | "excluirDinamica" | "validacao" | "agrupar" | "desagrupar" | "tabelaDados" => "-", _ => "" } }
/// Célula dentro de um intervalo que a pessoa pode editar.
pub fn liberada(a: &Aba, p: P) -> bool { let c = a.op.get("protCfg"); let lib = a.op.get("libera").cloned().unwrap_or(Value::Null); c.is_some_and(|c| lista(&c["intervalos"]).iter().any(|i| (!tem_senha(i) || lista(&lib).contains(&i["nome"])) && lista(&i["r"]).iter().filter_map(ret).any(|r| contem(r.0, r.1, p)))) }
impl Ed<'_> {
    pub(super) fn protecao(&mut self, aba: usize, o: &Value) -> Result<Value> {
        let senha = t(o, "senha"); let on = self.l.abas[aba].op.get("prot") == Some(&json!(true)); let mut c = self.l.abas[aba].op.get("protCfg").cloned().unwrap_or(json!({}));
        match t(o, "op") {
            "proteger" => { if on { bail!("a planilha já está protegida") } let g = guarda(senha); for q in ["hash", "sal", "voltas", "velho"] { c[q] = g[q].clone() } c["permite"] = if o["permite"].is_array() { for x in lista(&o["permite"]) { if !PERM.iter().any(|p| x == p.0) { bail!("permissão desconhecida: {x}") } } o["permite"].clone() } else { json!(["selBloq", "selLivre"]) }; let a = self.l.ab(aba); a.op.insert("prot".into(), json!(true)); a.op.insert("protCfg".into(), c); a.op.remove("libera"); }
            "desproteger" => { if on && !confere(&c, senha) { bail!("senha incorreta") } let a = self.l.ab(aba); a.op.remove("prot"); a.op.remove("libera"); }
            "intervaloLivre" => { if on { bail!("desproteja a planilha para mudar os intervalos") } let nome = t(o, "nome").trim(); if nome.is_empty() { bail!("dê um nome ao intervalo") } let mut v = lista(&c["intervalos"]).to_vec(); v.retain(|x| t(x, "nome") != nome); if t(o, "acao") != "excluir" { let mut x = guarda(senha); x["nome"] = json!(nome); x["r"] = json!(self.rfs(o)?.iter().map(|r| jret(r.0, r.1)).collect::<Vec<_>>()); v.push(x) } c["intervalos"] = json!(v); self.l.ab(aba).op.insert("protCfg".into(), c); }
            "liberar" => { let v: Vec<Value> = lista(&c["intervalos"]).iter().filter(|i| tem_senha(i) && (t(o, "nome").is_empty() || i["nome"] == o["nome"]) && confere(i, senha)).map(|i| i["nome"].clone()).collect(); if v.is_empty() { bail!("senha incorreta") } let a = self.l.ab(aba); let mut q = lista(a.op.get("libera").unwrap_or(&Value::Null)).to_vec(); q.extend(v.clone()); a.op.insert("libera".into(), json!(q)); return Ok(json!(v)) }
            "protegerPasta" => { if self.l.props["estrutura"].is_object() { bail!("a estrutura já está protegida") } let mut g = guarda(senha); g["on"] = json!(true); self.l.props["estrutura"] = g }
            "desprotegerPasta" => { if !confere(&self.l.props["estrutura"], senha) { bail!("senha incorreta") } self.l.props["estrutura"] = Value::Null }
            _ => { // arquivo: final, recomendar, senhaGrav, senhaAbrir
                for q in ["final", "recomendar"] { if let Some(v) = o[q].as_bool() { self.l.props[q] = if v { json!(true) } else { Value::Null } } } if let Some(s) = o["senhaGrav"].as_str() { self.l.props["senhaGrav"] = if s.is_empty() { Value::Null } else { guarda(s) } } if let Some(s) = o["senhaAbrir"].as_str() { if s.chars().count() > 255 { bail!("a senha pode ter até 255 letras") } self.l.senha = s.into(); self.l.props["cifrado"] = json!(!s.is_empty()) } }
        } Ok(Value::Null)
    }
}
/// `<sheetProtection>` e `<protectedRanges>` da planilha.
pub fn xml_folha(a: &Aba) -> Option<String> {
    let vz = json!({}); let c = a.op.get("protCfg").unwrap_or(&vz); let on = a.op.get("prot") == Some(&json!(true)); let mut s = String::new();
    if on { s = format!("<sheetProtection{} sheet=\"1\"", atr(c, "")); for (q, n, _, pad) in PERM { let bl = !permite(a, q); if bl != pad { s += &format!(" {n}=\"{}\"", bl as u8) } } s += "/>" }
    let v = lista(&c["intervalos"]); if !v.is_empty() { s += "<protectedRanges>"; for i in v { s += &format!("<protectedRange{} sqref=\"{}\" name=\"{}\"/>", atr(i, ""), lista(&i["r"]).iter().filter_map(ret).map(|r| area_txt(r.0, r.1)).collect::<Vec<_>>().join(" "), k::esc(t(i, "nome"))) } s += "</protectedRanges>" } if s.is_empty() { None } else { Some(s) }
}
pub fn le_folha(a: &mut Aba, r: No) {
    let mut c = json!({}); if let Some(x) = filho(r, "sheetProtection") { if matches!(at(x, "sheet"), Some("1" | "true")) { c = le_atr(x, ""); c["permite"] = json!(PERM.iter().filter(|(_, n, _, pad)| !match at(x, n) { Some(v) => v == "1" || v == "true", None => *pad }).map(|p| p.0).collect::<Vec<_>>()); a.op.insert("prot".into(), json!(true)); } }
    if let Some(x) = filho(r, "protectedRanges") { c["intervalos"] = json!(filhos(x, "protectedRange").map(|q| { let mut i = le_atr(q, ""); i["nome"] = json!(at(q, "name").unwrap_or("")); i["r"] = json!(at(q, "sqref").unwrap_or("").split(' ').filter_map(le_ref).map(|r| jret(r.a, r.b)).collect::<Vec<_>>()); i }).collect::<Vec<_>>()) } if c.as_object().is_some_and(|o| !o.is_empty()) { a.op.insert("protCfg".into(), c); }
}
/// Coloca no `workbook.xml` a proteção da estrutura, a senha de gravação e a recomendação de leitura.
pub fn xml_pasta(l: &Livro, s: &mut String) {
    let e = &l.props["estrutura"]; if e.is_object() { let x = format!("<workbookProtection{} lockStructure=\"1\"/>", atr(e, "workbook")); if let Some(i) = s.find("<bookViews") { s.insert_str(i, &x) } }
    let g = &l.props["senhaGrav"]; if g.is_object() || b(&l.props, "recomendar") { let x = format!("<fileSharing{}{}/>", if b(&l.props, "recomendar") { " readOnlyRecommended=\"1\"" } else { "" }, if g.is_object() { format!(" userName=\"{}\"{}", k::esc(l.props["autor"].as_str().unwrap_or("SuperOffice")), atr(g, "")) } else { String::new() }); if let Some(i) = s.find("<workbookPr") { s.insert_str(i, &x) } }
}
pub fn le_pasta(l: &mut Livro, w: No, custom: Option<&str>) {
    if let Some(x) = filho(w, "workbookProtection").filter(|x| matches!(at(*x, "lockStructure"), Some("1" | "true"))) { let mut e = le_atr(x, "workbook"); e["on"] = json!(true); l.props["estrutura"] = e }
    if let Some(x) = filho(w, "fileSharing") { if matches!(at(x, "readOnlyRecommended"), Some("1" | "true")) { l.props["recomendar"] = json!(true) } let g = le_atr(x, ""); if tem_senha(&g) { l.props["senhaGrav"] = g } } if custom.is_some_and(|s| s.split("_MarkAsFinal").nth(1).is_some_and(|s| s.contains("<vt:bool>true") || s.contains("<vt:bool>1"))) { l.props["final"] = json!(true) } let _ = atn(w, "x");
}
#[cfg(test)]
mod testes { use super::*; #[test] fn antigo() { assert_eq!(velho("abcdefghij"), 0xFEF1); } }
