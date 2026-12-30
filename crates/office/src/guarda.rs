//! Versões guardadas, recuperação do que não foi salvo, modelos da pessoa e navegação de pastas. Serve a qualquer app.
use crate::comum::{self as k, t, Tipo};
use crate::cena::senha;
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{s, Ctx};
use std::path::{Path, PathBuf};
fn dir(c: &Ctx, q: &str) -> Result<PathBuf> { let p = k::pasta(c).join(q); std::fs::create_dir_all(&p)?; Ok(p) }
fn limpo(s: &str) -> String { let v: Vec<char> = s.chars().map(|c| if c.is_alphanumeric() || " -_()".contains(c) { c } else { '_' }).collect(); v[v.len().saturating_sub(100)..].iter().collect() }
fn le(p: &Path) -> Vec<PathBuf> { let mut v: Vec<PathBuf> = std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).collect(); v.sort(); v }
fn abre(ti: &Tipo, d: &[u8], a: &Value) -> Result<Value> { if senha::eh_cfb(d) { if t(a, "senha").is_empty() { bail!("SENHA: o arquivo tem senha de abertura") } (ti.ler)(&senha::destranca(d, t(a, "senha"))?) } else { (ti.ler)(d) } }
/// Sem 'versao', lista. Com 'guardar', copia o arquivo de agora (ficam as 30 últimas). Com 'versao', devolve o modelo daquela cópia; com 'restaurar', põe a cópia no lugar do arquivo.
pub fn versoes(ti: &Tipo, c: &Ctx, a: &Value) -> Result<Value> {
    let nm = s(a, "nome")?; let arq = k::resolver(c, nm, ti.ext)?; let p = dir(c, &format!(".versoes/{}", limpo(nm)))?;
    let guarda = || -> Result<bool> { let d = k::ler_arquivo(&arq)?; let v = le(&p); if v.last().is_some_and(|u| std::fs::read(u).is_ok_and(|x| x == d)) { return Ok(false) } std::fs::write(p.join(format!("{}.{}", chrono::Local::now().format("%Y-%m-%d %H-%M-%S%.3f"), ti.ext)), d)?; for x in v.iter().take((v.len() + 1).saturating_sub(30)) { std::fs::remove_file(x)? } Ok(true) };
    if a["guardar"] == true { return Ok(json!({"guardada":guarda()?})) }
    if let Some(v) = a["versao"].as_str() { let d = le(&p).into_iter().find(|x| k::titulo(x) == v).ok_or_else(|| anyhow!("versão não encontrada: {v}")).and_then(|f| Ok(std::fs::read(f)?))?; if a["restaurar"] == true { guarda()?; k::grava_doc(c, &arq, &d)?; return Ok(json!({"versao":k::versao(&arq)})) } return Ok(json!({"modelo":abre(ti, &d, a)?})) }
    let mut v = le(&p); v.reverse(); Ok(json!(v.iter().map(|x| json!({"versao":k::titulo(x),"bytes":x.metadata().map(|m| m.len()).unwrap_or(0)})).collect::<Vec<_>>()))
}
pub fn recupera(ti: &Tipo, c: &Ctx, a: &Value) -> Result<Value> {
    let p = dir(c, ".recuperar")?; let id = limpo(t(a, "id")); let arq = p.join(format!("{id}.{}", ti.ext)); let inf = p.join(format!("{id}.json"));
    match t(a, "acao") {
        "guardar" => { if id.is_empty() { bail!("falta o id") } let mut d = (ti.gravar)(&a["modelo"])?; let se = t(a, "senha"); if !se.is_empty() { d = senha::tranca(&d, se)? } std::fs::write(&arq, d)?; std::fs::write(&inf, json!({"id":id,"nome":a["nome"],"quando":k::agora(),"senha":!se.is_empty()}).to_string())?; Ok(json!({"ok":true})) }
        "descartar" => { for f in [arq, inf] { let _ = std::fs::remove_file(f); } Ok(json!({"ok":true})) }
        "abrir" => Ok(json!({"modelo":abre(ti, &std::fs::read(&arq).map_err(|_| anyhow!("cópia não encontrada"))?, a)?})),
        "listar" => { let mut v: Vec<Value> = le(&p).iter().filter(|x| x.extension().is_some_and(|e| e == "json")).filter_map(|x| serde_json::from_slice(&std::fs::read(x).ok()?).ok()).collect(); v.sort_by(|a, b| t(b, "quando").cmp(t(a, "quando"))); Ok(json!(v)) } x => bail!("acao: guardar, descartar, abrir ou listar (veio {x})"),
    }
}
/// Modelos da pessoa, na pasta Modelos da biblioteca. `exts` = extensões aceitas; a primeira é a de gravação.
pub fn modelos(ti: &Tipo, exts: &[&str], tipo: fn(Vec<u8>, &str) -> Result<Vec<u8>>, c: &Ctx, a: &Value) -> Result<Value> {
    let p = dir(c, "Modelos")?; let v: Vec<PathBuf> = le(&p).into_iter().filter(|x| x.extension().is_some_and(|e| exts.iter().any(|q| e.eq_ignore_ascii_case(q)))).collect(); let acha = |m: &str| v.iter().find(|x| k::titulo(x) == m).ok_or_else(|| anyhow!("modelo não encontrado: {m}"));
    if let Some(n) = a["guardar"].as_str() { let e = a["ext"].as_str().filter(|e| exts.contains(e)).unwrap_or(exts[0]); let nm = limpo(n.trim()); if nm.trim().is_empty() { bail!("dê um nome ao modelo") } so_core::save(&p.join(format!("{nm}.{e}")), &tipo((ti.gravar)(&a["modelo"])?, e)?)?; return Ok(json!({"nome":nm})) }
    if let Some(m) = a["excluir"].as_str() { let f = acha(m)?; let g = k::pasta(c).join(".lixeira"); std::fs::create_dir_all(&g)?; std::fs::rename(f, g.join(format!("{} {}", chrono::Local::now().format("%Y%m%d%H%M%S"), f.file_name().unwrap_or_default().to_string_lossy())))?; return Ok(json!({"ok":true})) }
    if let Some(m) = a["usar"].as_str() { return Ok(json!({"modelo":(ti.ler)(&k::ler_arquivo(acha(m)?)?)?})) }
    Ok(json!(v.iter().map(|x| json!({"nome":k::titulo(x),"caminho":x.to_string_lossy()})).collect::<Vec<_>>()))
}
/// Quem está com o arquivo aberto. Um arquivinho por janela, ao lado do documento; vale também em pasta de rede.
pub fn presenca(ti: &Tipo, c: &Ctx, a: &Value) -> Result<Value> {
    let arq = k::resolver(c, s(a, "nome")?, ti.ext)?; let id = limpo(s(a, "id")?); let p = arq.parent().ok_or_else(|| anyhow!("sem pasta"))?.join(".presenca").join(limpo(&k::titulo(&arq))); let meu = p.join(format!("{id}.json"));
    if a["sair"] == true { let _ = std::fs::remove_file(meu); return Ok(json!({"outros":[]})) } if a["dados"].is_object() { std::fs::create_dir_all(&p)?; std::fs::write(&meu, a["dados"].to_string())? }
    let mut o = vec![]; for x in le(&p) { if x == meu { continue } if !x.metadata().and_then(|m| m.modified()).ok().and_then(|m| m.elapsed().ok()).is_none_or(|t| t.as_secs() < 20) { let _ = std::fs::remove_file(&x); continue } if let Some(mut v) = std::fs::read(&x).ok().and_then(|d| serde_json::from_slice::<Value>(&d).ok()).filter(|v| v.is_object()) { v["id"] = json!(k::titulo(&x)); o.push(v) } } Ok(json!({"outros":o}))
}
/// Pastas do computador para os diálogos de abrir e salvar.
pub fn pastas(ti: &Tipo, c: &Ctx, a: &Value) -> Result<Value> {
    let p = match t(a, "caminho") { "" => k::pasta(c), x => PathBuf::from(x) }; if !p.is_absolute() || !p.is_dir() { bail!("a pasta não existe: {}", p.display()) }
    if let Some(n) = a["criar"].as_str() { let n = n.trim(); if n.is_empty() || n.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) || n.starts_with('.') { bail!("esse nome de pasta não serve") } std::fs::create_dir(p.join(n))?; }
    let casa = std::env::var("USERPROFILE").map(PathBuf::from).ok(); let mut at = vec![json!({"nome":"Biblioteca","caminho":k::pasta(c).to_string_lossy()})]; for (n, q) in [("Área de trabalho", "Desktop"), ("Documentos", "Documents"), ("Downloads", "Downloads")] { if let Some(x) = casa.as_ref().map(|h| h.join(q)).filter(|x| x.is_dir()) { at.push(json!({"nome":n,"caminho":x.to_string_lossy()})) } } for l in b'A'..=b'Z' { let q = format!("{}:\\", l as char); if Path::new(&q).is_dir() { at.push(json!({"nome":q,"caminho":q})) } }
    let exts: Vec<&str> = a["exts"].as_array().map(|v| v.iter().filter_map(|x| x.as_str()).collect()).unwrap_or(vec![ti.ext]); let (mut ps, mut fs) = (vec![], vec![]); for x in le(&p) { let n = x.file_name().unwrap_or_default().to_string_lossy().into_owned(); if n.starts_with(['.', '$']) || n.starts_with("~$") { continue } if x.is_dir() { ps.push(json!(n)) } else if x.extension().is_some_and(|e| exts.iter().any(|q| e.eq_ignore_ascii_case(q))) { fs.push(json!({"nome":n,"caminho":x.to_string_lossy(),"bytes":x.metadata().map(|m| m.len()).unwrap_or(0)})) } }
    ps.sort_by_key(|x| x.as_str().unwrap_or("").to_lowercase()); Ok(json!({"caminho":p.to_string_lossy(),"pai":p.parent().map(|x| x.to_string_lossy().into_owned()),"pastas":ps,"arquivos":fs,"atalhos":at}))
}
#[macro_export]
macro_rules! cmds_guarda { ($t:expr, $exts:expr, $tipo:expr) => {{ use serde_json::json; use so_core::cmd; let st = || json!({"type":"string"}); let bo = || json!({"type":"boolean"}); vec![
    cmd("versoes", "Histórico de versões de um arquivo: lista; guarda a versão de agora (guardar); devolve o modelo de uma versão (versao) ou a põe no lugar (versao + restaurar)", json!({"nome":st(),"guardar":bo(),"versao":st(),"restaurar":bo(),"senha":st()}), &["nome"], true, |c, a| $crate::guarda::versoes(&$t, c, a)),
    cmd("recuperacao", "Cópias de recuperação do que não foi salvo. acao: guardar {id, modelo, nome}, listar, abrir {id}, descartar {id}", json!({"acao":st(),"id":st(),"modelo":{"type":"object"},"nome":st(),"senha":st()}), &["acao"], false, |c, a| $crate::guarda::recupera(&$t, c, a)),
    cmd("modelos_pessoais", "Modelos guardados pela pessoa: lista; guarda (guardar + modelo); abre um (usar); manda para a lixeira (excluir)", json!({"guardar":st(),"ext":st(),"modelo":{"type":"object"},"usar":st(),"excluir":st()}), &[], false, |c, a| $crate::guarda::modelos(&$t, $exts, $tipo, c, a)),
    cmd("presenca", "Diz quem está com o arquivo aberto; com 'dados' {autor, bloco, travas} anuncia a própria janela", json!({"nome":st(),"id":st(),"dados":{"type":"object"},"sair":bo()}), &["nome", "id"], false, |c, a| $crate::guarda::presenca(&$t, c, a)),
    cmd("pastas", "Lista pastas e arquivos do computador para os diálogos de abrir e salvar. 'criar' faz uma pasta nova ali", json!({"caminho":st(),"exts":{"type":"array","items":{"type":"string"}},"criar":st()}), &[], false, |c, a| $crate::guarda::pastas(&$t, c, a)),
] }} }
