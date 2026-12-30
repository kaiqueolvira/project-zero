//! Uso por várias pessoas (registros presos durante a edição), pacote assinado, editores confiáveis e pastas de nuvem deste computador.
use super::{base::{abre, EXT}, cripto, externo::ps}; use crate::comum::{self as k, b, lista, n, t}; use anyhow::{anyhow, bail, Result}; use serde_json::{json, Value}; use so_core::{s, Ctx};
use sha2::{Digest, Sha256}; use std::{io::{Read, Write}, path::{Path, PathBuf}, time::{Duration, SystemTime, UNIX_EPOCH}};
const VALE: u64 = 90; const POR_PAGINA: i64 = 20;
fn seg() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }
fn arq_t(p: &Path) -> PathBuf { p.with_extension("trava") }
/// Travas que ainda valem. Quem fecha o programa sem soltar perde a dele em 90 segundos.
fn vivas(p: &Path) -> Vec<Value> { let g = seg(); std::fs::read(arq_t(p)).ok().and_then(|d| serde_json::from_slice::<Vec<Value>>(&d).ok()).unwrap_or_default().into_iter().filter(|x| x["em"].as_u64().is_some_and(|e| e + VALE >= g)).collect() }
fn bate(x: &Value, tb: &str, i: Option<i64>) -> bool { if t(x, "tabela").to_lowercase() != tb.to_lowercase() { return false } let (Some(i), Some(j)) = (i, x["id"].as_i64()) else { return true }; if x["linha"] == false { i.div_euclid(POR_PAGINA) == j.div_euclid(POR_PAGINA) } else { i == j } }
fn recusa(x: &Value) -> anyhow::Error { anyhow!("TRAVADO: {} está editando {} de {}", if t(x, "quem").is_empty() { "outra janela" } else { t(x, "quem") }, if x["id"].is_null() { "os registros".into() } else { format!("o registro {}", x["id"]) }, t(x, "tabela")) }
/// Uma mexida por vez no arquivo de travas, entre processos.
fn mexe<R>(p: &Path, f: impl FnOnce(&mut Vec<Value>) -> Result<R>) -> Result<R> {
    let c = p.with_extension("trava-l"); let mut v = 0; loop { match std::fs::OpenOptions::new().write(true).create_new(true).open(&c) { Ok(_) => break, Err(e) => { v += 1; if std::fs::metadata(&c).and_then(|m| m.modified()).ok().and_then(|m| m.elapsed().ok()).is_some_and(|d| d > Duration::from_secs(5)) { let _ = std::fs::remove_file(&c); } if v > 200 { bail!("não consegui registrar a trava: {e}") } std::thread::sleep(Duration::from_millis(15)) } } }
    let mut l = vivas(p); let r = f(&mut l); let g = if r.is_ok() { let a = arq_t(p); if l.is_empty() { let _ = std::fs::remove_file(&a); Ok(()) } else { std::fs::write(&a, serde_json::to_vec(&l)?) } } else { Ok(()) }; let _ = std::fs::remove_file(&c); g?; r
}
pub fn trava(c: &Ctx, a: &Value) -> Result<Value> {
    let p = k::resolver(c, s(a, "nome")?, EXT)?; cripto::guarda(&p)?; if !p.exists() { bail!("banco não encontrado: {}", k::titulo(&p)) } let se = t(a, "sessao"); let tb = t(a, "tabela"); let i = n(a, "id").map(|x| x as i64);
    match s(a, "acao")? {
        "listar" => Ok(json!({"travas":vivas(&p)})), "soltar" => mexe(&p, |l| { l.retain(|x| t(x, "sessao") != se || !tb.is_empty() && !bate(x, tb, i)); Ok(json!({"ok":true})) }),
        "por" => { if se.is_empty() || tb.is_empty() { bail!("informe a sessao e a tabela") } mexe(&p, |l| { if let Some(x) = l.iter().find(|x| t(x, "sessao") != se && bate(&if a["linha"] == false && !x["id"].is_null() { let mut y = (*x).clone(); y["linha"] = json!(false); y } else { (*x).clone() }, tb, i)) { return Err(recusa(x)) } l.retain(|x| !(t(x, "sessao") == se && t(x, "tabela").eq_ignore_ascii_case(tb) && x["id"].as_i64() == i)); l.push(json!({"sessao":se,"quem":a["quem"],"tabela":tb,"id":i,"linha":a["linha"] != false,"em":seg()})); Ok(json!({"ok":true})) }) }
        x => bail!("ação desconhecida: {x}")
    }
}
/// Recusa gravar o que outra sessão está editando.
pub fn livre(p: &Path, tb: &str, ops: &[Value], se: &str) -> Result<()> {
    if !arq_t(p).exists() { return Ok(()) } let l: Vec<Value> = vivas(p).into_iter().filter(|x| t(x, "sessao") != se).collect(); if l.is_empty() { return Ok(()) }
    for o in ops { let ids: Vec<Option<i64>> = match t(o, "op") { "inserir" => { if let Some(x) = l.iter().find(|x| x["id"].is_null() && bate(x, tb, None)) { return Err(recusa(x)) } continue } "substituir" => vec![None], _ => lista(&o["ids"]).iter().map(Value::as_i64).chain(n(o, "id").map(|x| Some(x as i64))).collect() }; for i in ids { if let Some(x) = l.iter().find(|x| bate(x, tb, i)) { return Err(recusa(x)) } } } Ok(())
}

// ---------- pacote assinado ----------
fn resumo(quem: &str, nome: &str, d: &[u8]) -> String { let mut h = Sha256::new(); for x in [quem.as_bytes(), b"\0", nome.as_bytes(), b"\0", d] { h.update(x) } k::para_b64(&h.finalize()) }
/// Impressão curta da chave pública: é o que a pessoa confere com quem mandou o pacote.
fn digital(ch: &str) -> String { Sha256::digest(ch.as_bytes()).iter().take(10).map(|x| format!("{x:02X}")).collect::<Vec<_>>().chunks(2).map(|x| x.concat()).collect::<Vec<_>>().join("-") }
const ASSINA: &str = "Add-Type -AssemblyName System.Security;$r=New-Object Security.Cryptography.RSACryptoServiceProvider 2048;$r.PersistKeyInCsp=$false;if([IO.File]::Exists($a.arq)){$r.FromXmlString([Text.Encoding]::UTF8.GetString([Security.Cryptography.ProtectedData]::Unprotect([IO.File]::ReadAllBytes($a.arq),$null,'CurrentUser')))}else{[IO.File]::WriteAllBytes($a.arq,[Security.Cryptography.ProtectedData]::Protect([Text.Encoding]::UTF8.GetBytes($r.ToXmlString($true)),$null,'CurrentUser'))};$o=@{chave=$r.ToXmlString($false);assin=[Convert]::ToBase64String($r.SignHash([Convert]::FromBase64String($a.hash),'SHA256'))}";
const CONFERE: &str = "$r=New-Object Security.Cryptography.RSACryptoServiceProvider;$r.PersistKeyInCsp=$false;$r.FromXmlString($a.chave);$o=@{ok=$r.VerifyHash([Convert]::FromBase64String($a.hash),'SHA256',[Convert]::FromBase64String($a.assin))}";
fn arq_e(c: &Ctx) -> PathBuf { c.dir.join(".editores.json") }
fn editores(c: &Ctx) -> Vec<Value> { std::fs::read(arq_e(c)).ok().and_then(|d| serde_json::from_slice(&d).ok()).unwrap_or_default() }
pub fn lista_editores(c: &Ctx, a: &Value) -> Result<Value> { let mut l = editores(c); let r = t(a, "remover"); if !r.is_empty() { let q = l.len(); l.retain(|x| x["digital"] != r); if l.len() == q { bail!("editor não encontrado: {r}") } so_core::save(&arq_e(c), &serde_json::to_vec_pretty(&l)?)?; } Ok(json!({"editores":l})) }
pub fn empacota(c: &Ctx, a: &Value) -> Result<Value> {
    let p = k::resolver(c, s(a, "nome")?, EXT)?; cripto::guarda(&p)?; let quem = s(a, "editor")?.trim(); if quem.is_empty() { bail!("informe quem assina") } { let q = abre(&p, true)?; let _ = q.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(())); } let d = k::ler_arquivo(&p)?; let nome = k::titulo(&p); std::fs::create_dir_all(&c.dir)?;
    let r = ps(ASSINA, &json!({"arq":c.dir.join(".assinatura.chave").to_string_lossy(),"hash":resumo(quem, &nome, &d)}))?; let ch = t(&r, "chave").to_string(); let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![])); let op = zip::write::SimpleFileOptions::default(); z.start_file("banco.db", op)?; z.write_all(&d)?; z.start_file("assinatura.json", op)?; z.write_all(&serde_json::to_vec_pretty(&json!({"editor":quem,"nome":nome,"chave":ch,"assinatura":r["assin"],"quando":k::agora()}))?)?; let d = z.finish()?.into_inner();
    let mut o = k::entregar(a, "sopacote", d)?; o["digital"] = json!(digital(&ch)); Ok(o)
}
/// Confere a assinatura e traz o banco. Editor novo só entra com 'confiar' (sempre) ou 'umaVez'.
pub fn desempacota(c: &Ctx, a: &Value) -> Result<Value> {
    let d = if t(a, "dados").is_empty() { k::ler_arquivo(Path::new(s(a, "caminho")?))? } else { k::de_b64(t(a, "dados"))? }; let mut z = zip::ZipArchive::new(std::io::Cursor::new(d)).map_err(|_| anyhow!("o arquivo não é um pacote assinado"))?;
    let mut le = |f: &str| -> Result<Vec<u8>> { let mut v = vec![]; z.by_name(f).map_err(|_| anyhow!("pacote incompleto: falta {f}"))?.take(1 << 30).read_to_end(&mut v)?; Ok(v) }; let i: Value = serde_json::from_slice(&le("assinatura.json")?)?; let d = le("banco.db")?; let (quem, nome, ch) = (t(&i, "editor"), t(&i, "nome"), t(&i, "chave"));
    if ps(CONFERE, &json!({"chave":ch,"hash":resumo(quem, nome, &d),"assin":i["assinatura"]})).ok().is_none_or(|r| r["ok"] != true) { bail!("a assinatura não confere: o pacote foi alterado depois de assinado") } if !d.starts_with(b"SQLite format 3\0") { bail!("o pacote não traz um banco") }
    let dg = digital(ch); let mut l = editores(c); let ja = l.iter().any(|x| x["digital"] == dg); if !ja && !b(a, "confiar") && !b(a, "umaVez") { return Ok(json!({"pede":true,"editor":quem,"digital":dg,"banco":nome})) }
    if !ja && b(a, "confiar") { l.push(json!({"editor":quem,"digital":dg,"desde":k::agora()})); so_core::save(&arq_e(c), &serde_json::to_vec_pretty(&l)?)?; }
    let lv = k::livre(c, &so_core::safe_name(nome)?.to_string(), EXT)?; let p = k::resolver(c, &lv, EXT)?; so_core::save(&p, &d)?; Ok(json!({"nome":lv,"editor":quem,"digital":dg,"confiavel":true}))
}

// ---------- nuvem ----------
/// Pastas que o OneDrive (pessoal, da empresa e bibliotecas do SharePoint sincronizadas) mantém neste computador.
pub fn nuvem(c: &Ctx, a: &Value) -> Result<Value> {
    let mut v: Vec<PathBuf> = vec![]; for e in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"] { if let Some(p) = std::env::var_os(e).map(PathBuf::from).filter(|p| p.is_dir() && !v.contains(p)) { v.push(p) } } let d = t(a, "destino"); if d.is_empty() { return Ok(json!({"pastas":v})) }
    let p = k::resolver(c, s(a, "nome")?, EXT)?; cripto::guarda(&p)?; let d = PathBuf::from(d); if !v.contains(&d) { bail!("escolha uma das pastas sincronizadas") } { let q = abre(&p, true)?; let _ = q.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(())); } let f = d.join(format!("{}.{EXT}", k::titulo(&p))); if f.exists() && !b(a, "substituir") { bail!("JA EXISTE: {}", f.display()) } so_core::save(&f, &k::ler_arquivo(&p)?)?; Ok(json!({"caminho":f}))
}
