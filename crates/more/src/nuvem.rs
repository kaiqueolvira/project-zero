//! Pastas que um serviço já instalado mantém em dia (OneDrive, SharePoint, Google Drive, Dropbox), pastas da rede e a pasta da equipe: ver, trazer um arquivo e salvar nelas.
//! O app não fala com serviço nenhum: lê e grava numa pasta comum, só quando a pessoa pede. Quem sincroniza é o programa que já cuida dela.
use crate::base::*;
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use so_core::{cmd, s, save, Cmd, Ctx};
use std::path::{Path, PathBuf};

fn arq(c: &Ctx) -> PathBuf { c.dir.join("pastas.json") }
fn minhas(c: &Ctx) -> Vec<Value> { std::fs::read(arq(c)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
/// Em teste, só as pastas de mentira que o teste indicou: as de verdade nunca são lidas.
fn achadas(c: &Ctx) -> Vec<(String, PathBuf)> {
    let sub = |d: &Path| -> Vec<(String, PathBuf)> { std::fs::read_dir(d).into_iter().flatten().flatten().filter(|e| e.path().is_dir()).map(|e| (e.file_name().to_string_lossy().into_owned(), e.path())).collect() };
    if let Ok(d) = std::env::var("SO_PASTAS") { return sub(&Path::new(&d).join("nuvem")) } if c.dir.starts_with(std::env::temp_dir()) { return vec![] }
    let mut o: Vec<(String, PathBuf)> = vec![]; let mut por = |n: String, p: PathBuf| if p.is_dir() && !o.iter().any(|x| x.1 == p) { o.push((n, p)) };
    for (v, n) in [("OneDriveConsumer", "OneDrive"), ("OneDriveCommercial", "OneDrive do trabalho"), ("OneDrive", "OneDrive")] { if let Some(p) = std::env::var_os(v) { por(n.into(), p.into()) } }
    if let Some(h) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
        for n in ["Google Drive", "Meu Drive", "My Drive", "Dropbox", "iCloudDrive", "Box"] { por(n.into(), h.join(n)) }
        // As bibliotecas do SharePoint ficam numa pasta com o nome da organização, ao lado da pasta "OneDrive - Organização".
        if let Some(org) = std::env::var_os("OneDriveCommercial").map(PathBuf::from).and_then(|p| Some(p.file_name()?.to_str()?.strip_prefix("OneDrive - ")?.to_owned())) { for (n, p) in sub(&h.join(&org)) { por(format!("{n} (SharePoint)"), p) } }
    }
    for l in 'D'..='Z' { let r = PathBuf::from(format!("{l}:\\")); for n in ["Meu Drive", "My Drive"] { por("Google Drive".into(), r.join(n)) } }
    o
}
fn raizes(c: &Ctx) -> Vec<(String, PathBuf, bool)> { achadas(c).into_iter().map(|(n, p)| (n, p, false)).chain(minhas(c).iter().map(|x| (txt(x, "nome").to_owned(), PathBuf::from(txt(x, "pasta")), true))).filter(|x| x.1.is_dir()).collect() }
/// O caminho precisa ficar dentro de uma das pastas da lista; atalho que aponta para fora não vale.
pub fn dentro(c: &Ctx, p: &str) -> Result<PathBuf> { let q = Path::new(p).canonicalize().context("essa pasta ou arquivo não existe mais")?; if raizes(c).iter().any(|r| r.1.canonicalize().is_ok_and(|r| q.starts_with(r))) { Ok(q) } else { bail!("esse lugar não está na lista de pastas") } }
pub fn limpo(p: &Path) -> String { let s = p.to_string_lossy(); if let Some(r) = s.strip_prefix(r"\\?\UNC\") { return format!(r"\\{r}") } s.strip_prefix(r"\\?\").unwrap_or(&s).to_owned() }

pub fn comandos() -> Vec<Cmd> { vec![
    cmd("pastas_ver", "Pastas da nuvem já instaladas neste computador e as que a pessoa pôs na lista. Com 'pasta', o que há dentro dela", json!({"pasta":t()}), &[], false, |c, a| {
        let Some(p) = a["pasta"].as_str().filter(|x| !x.is_empty()) else { return Ok(json!({"raizes":raizes(c).iter().map(|(n, p, m)| json!({"nome":n,"pasta":p,"minha":m})).collect::<Vec<_>>()})) };
        let d = dentro(c, p)?; let mut l: Vec<(bool, String, Value)> = std::fs::read_dir(&d)?.flatten().filter_map(|e| { let n = e.file_name().to_string_lossy().into_owned(); if n.starts_with('.') || n.starts_with('~') || n.eq_ignore_ascii_case("desktop.ini") { return None } let m = e.metadata().ok()?; Some((m.is_file(), n.to_lowercase(), json!({"nome":n,"pasta":m.is_dir(),"tam":m.len(),"caminho":limpo(&e.path())}))) }).collect();
        l.sort_by(|x, y| (x.0, &x.1).cmp(&(y.0, &y.1))); let n = l.len(); let raiz = raizes(c).iter().any(|r| r.1.canonicalize().is_ok_and(|r| r == d));
        Ok(json!({"aqui":limpo(&d),"acima":if raiz { Value::Null } else { json!(d.parent().map(limpo)) },"itens":l.into_iter().take(1000).map(|x| x.2).collect::<Vec<_>>(),"total":n}))
    }),
    cmd("pasta_minha", "Põe uma pasta da nuvem, da rede ou do computador na lista, ou tira com 'tirar'. Tirar da lista não apaga nada", json!({"nome":t(),"pasta":t(),"tirar":{"type":"boolean"}}), &["pasta"], true, |c, a| {
        let p = s(a, "pasta")?.trim().trim_matches('"'); let mut l = minhas(c); l.retain(|x| x["pasta"] != p); if !sim(a, "tirar") { let q = Path::new(p); if !q.is_absolute() || !q.is_dir() { bail!("escreva o caminho inteiro de uma pasta que existe") } if l.len() >= 30 { bail!("no máximo 30 pastas na lista") } let n = txt(a, "nome").trim(); l.push(json!({"nome":if n.is_empty() { q.file_name().map_or(p.into(), |n| n.to_string_lossy().into_owned()) } else { n.chars().take(80).collect() },"pasta":p})) }
        save(&arq(c), json!(l).to_string().as_bytes())?; Ok(json!({"ok":true}))
    }),
    cmd("pasta_arquivo", "Lê um arquivo de uma pasta da lista, em partes de até 6 MB", json!({"caminho":t(),"inicio":{"type":"integer"}}), &["caminho"], false, |c, a| {
        use std::io::{Read, Seek}; let p = dentro(c, s(a, "caminho")?)?; if !p.is_file() { bail!("isto não é um arquivo") } let mut f = std::fs::File::open(&p)?; let z = f.metadata()?.len(); if z > 2 << 30 { bail!("o arquivo passa de 2 GB") } f.seek(std::io::SeekFrom::Start(a["inicio"].as_u64().unwrap_or(0).min(z)))?; let mut b = vec![]; f.take(6 << 20).read_to_end(&mut b)?;
        Ok(json!({"nome":p.file_name().map(|n| n.to_string_lossy().into_owned()),"base64":b64(&b),"total":z}))
    }),
    cmd("pasta_guardar", "Salva um arquivo numa pasta da lista, sem substituir o que já existe: com nome igual, entra um número. Em partes, repita com o 'nome' devolvido e 'continua'", json!({"pasta":t(),"nome":t(),"base64":t(),"continua":{"type":"boolean"}}), &["pasta", "nome", "base64"], true, |c, a| { crate::publicar::exige("baixar")?;
        use std::io::Write; let d = dentro(c, s(a, "pasta")?)?; let n: String = s(a, "nome")?.chars().map(|x| if r#"\/:*?"<>|"#.contains(x) || x.is_control() { '-' } else { x }).collect(); let n = n.trim().trim_end_matches('.'); if n.is_empty() || n.len() > 200 { bail!("nome de arquivo inválido") } let b = de_b64(s(a, "base64")?)?;
        if sim(a, "continua") { let p = d.join(n); if !p.is_file() { bail!("o envio não começou") } std::fs::OpenOptions::new().append(true).open(&p)?.write_all(&b)?; return Ok(json!({"nome":n,"caminho":limpo(&p)})) }
        let q = Path::new(n); let (r, x) = (q.file_stem().map_or(n.into(), |x| x.to_string_lossy()), q.extension().map(|x| format!(".{}", x.to_string_lossy())).unwrap_or_default());
        for i in 1..1000 { let m = if i == 1 { n.to_owned() } else { format!("{r} ({i}){x}") }; match std::fs::OpenOptions::new().write(true).create_new(true).open(d.join(&m)) { Ok(mut f) => { f.write_all(&b)?; return Ok(json!({"nome":m,"caminho":limpo(&d.join(&m))})) } Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {} Err(e) => return Err(e).context("não consegui gravar nessa pasta") } } bail!("há arquivos demais com esse nome")
    }),
] }
#[cfg(test)] mod t {
    use super::*;
    #[test] fn so_o_que_esta_na_lista() {
        let r = std::env::temp_dir().join(format!("so-nuvem-{}", id())); let (d, f) = (r.join("dados"), r.join("fora")); for p in [&d, &f, &r.join("dentro/sub")] { std::fs::create_dir_all(p).unwrap() } std::fs::write(f.join("s.txt"), "segredo").unwrap(); let c = Ctx { dir: d.clone(), headless: true }; let l = comandos(); let r1 = |n: &str, a: Value| (l.iter().find(|x| x.name == n).unwrap().run)(&c, &a);
        let p = r.join("dentro"); r1("pasta_minha", json!({"pasta":p})).unwrap(); assert!(r1("pasta_minha", json!({"pasta":"relativa"})).is_err()); assert!(r1("pasta_arquivo", json!({"caminho":f.join("s.txt")})).is_err()); assert!(r1("pasta_arquivo", json!({"caminho":p.join("../fora/s.txt")})).is_err()); assert!(r1("pasta_guardar", json!({"pasta":f,"nome":"a.txt","base64":"b2k="})).is_err());
        let g = |n: &str| txt(&r1("pasta_guardar", json!({"pasta":p,"nome":n,"base64":"b2k="})).unwrap(), "nome").to_owned(); assert_eq!((g("a.txt"), g("a.txt"), g("../x.txt")), ("a.txt".into(), "a (2).txt".into(), "..-x.txt".into())); assert_eq!(r1("pastas_ver", json!({"pasta":p})).unwrap()["itens"][0]["nome"], "sub"); assert_eq!(r1("pasta_arquivo", json!({"caminho":p.join("a (2).txt")})).unwrap()["base64"], "b2k=");
    }
}
