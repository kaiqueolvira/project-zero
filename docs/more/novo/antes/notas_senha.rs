//! Seções com senha: as páginas ficam cifradas dentro de `dados.json` e os anexos, cifrados no disco.
//! A chave só existe na memória deste processo, enquanto a seção está aberta.
use crate::{arquivos_cofre::{aleatorio, cifra, decifra, deriva}, base::*};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use so_core::{save, Ctx};
use std::{path::PathBuf, sync::Mutex, time::{Duration, Instant}};

struct Aberta { dir: PathBuf, sec: String, chave: [u8; 32], uso: Instant }
static ABERTAS: Mutex<Vec<Aberta>> = Mutex::new(vec![]);
pub fn cfg(c: &Ctx) -> Value { std::fs::read(c.dir.join("prefs.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).map(|v| v["cfg"].clone()).unwrap_or(Value::Null) }
/// Tempo parado até trancar sozinha. 0 = nunca. Padrão: 10 minutos.
fn prazo(c: &Ctx) -> Option<Duration> { if let Some(s) = std::env::var("SO_NOTAS_SEG").ok().and_then(|x| x.parse().ok()) { return Some(Duration::from_secs(s)) } match num(&cfg(c), "trancar_min", 10.) { m if m <= 0. => None, m => Some(Duration::from_secs_f64(m.min(10080.) * 60.)) } }
fn lista<T>(c: &Ctx, f: impl FnOnce(&mut Vec<Aberta>) -> T) -> T { let mut l = ABERTAS.lock().unwrap_or_else(|e| e.into_inner()); let p = prazo(c); l.retain(|x| x.dir != c.dir || p.is_none_or(|p| x.uso.elapsed() < p)); f(&mut l) }
pub fn chave(c: &Ctx, sec: &str) -> Option<[u8; 32]> { lista(c, |l| l.iter().find(|x| x.dir == c.dir && x.sec == sec).map(|x| x.chave)) }
/// Uso de verdade da seção: adia a hora de trancar.
pub fn usou(c: &Ctx, sec: &str) { lista(c, |l| if let Some(x) = l.iter_mut().find(|x| x.dir == c.dir && x.sec == sec) { x.uso = Instant::now() }) }
fn destranca(c: &Ctx, sec: &str, k: [u8; 32]) { lista(c, |l| { l.retain(|x| x.dir != c.dir || x.sec != sec); l.push(Aberta { dir: c.dir.clone(), sec: sec.into(), chave: k, uso: Instant::now() }) }) }
pub fn trancar(c: &Ctx, sec: Option<&str>) { lista(c, |l| l.retain(|x| x.dir != c.dir || sec.is_some_and(|s| x.sec != s))) }
fn senha_ok(s: &str) -> Result<()> { if s.chars().count() < 4 { bail!("a senha precisa de ao menos 4 letras ou números") } Ok(()) }
fn envelope(senha: &str, k: &[u8; 32]) -> Result<Value> { let sal: [u8; 16] = aleatorio(); Ok(json!({"sal":b64(&sal),"chave":b64(&cifra(&deriva(senha, &sal)?, k, "chave")?)})) }
fn chave_da_senha(cofre: &Value, senha: &str) -> Result<[u8; 32]> { decifra(&deriva(senha, &de_b64(txt(cofre, "sal"))?)?, &de_b64(txt(cofre, "chave"))?, "chave").map_err(|_| anyhow!("senha errada"))?.try_into().map_err(|_| anyhow!("proteção danificada")) }
pub fn proteger(c: &Ctx, s: &mut Value, senha: &str) -> Result<()> { senha_ok(senha)?; if s["cofre"].is_object() { bail!("esta seção já tem senha") } let k: [u8; 32] = aleatorio(); s["cofre"] = envelope(senha, &k)?; destranca(c, txt(s, "id"), k); Ok(()) }
pub fn abrir_com(c: &Ctx, s: &Value, senha: &str) -> Result<()> { if !s["cofre"].is_object() { bail!("esta seção não tem senha") } let k = chave_da_senha(&s["cofre"], senha)?; destranca(c, txt(s, "id"), k); Ok(()) }
/// Trocar a senha só refaz o envelope da chave: as páginas não precisam ser cifradas de novo.
pub fn trocar(c: &Ctx, s: &mut Value, velha: &str, nova: &str) -> Result<()> { senha_ok(nova)?; let k = chave_da_senha(&s["cofre"], velha)?; let e = envelope(nova, &k)?; s["cofre"]["sal"] = e["sal"].clone(); s["cofre"]["chave"] = e["chave"].clone(); destranca(c, txt(s, "id"), k); Ok(()) }
pub fn cifrar(k: &[u8; 32], v: &Value) -> Result<String> { Ok(b64(&cifra(k, v.to_string().as_bytes(), "paginas")?)) }
pub fn decifrar(k: &[u8; 32], t: &str) -> Result<Value> { Ok(serde_json::from_slice(&decifra(k, &de_b64(t)?, "paginas")?)?) }

pub struct Selo { sec: String, chave: [u8; 32], antes: String }
const TABS: [&str; 2] = ["paginas", "lixeira"];
fn onde<'a>(v: &'a mut Value, i: &str) -> Option<&'a mut Value> { let t = if linhas(v, "secoes").iter().any(|x| x["id"] == i) { "secoes" } else { "lixeira_secoes" }; tab(v, t).iter_mut().find(|x| x["id"] == i) }
/// Põe as páginas das seções abertas de volta nas tabelas e marca as trancadas.
pub fn abrir(c: &Ctx, v: &mut Value) -> Result<Vec<Selo>> {
    let mut o = vec![]; let ss: Vec<(String, String)> = ["secoes", "lixeira_secoes"].iter().flat_map(|t| linhas(v, t).iter().filter(|s| s["cofre"].is_object()).map(|s| (txt(s, "id").to_owned(), txt(&s["cofre"], "dados").to_owned())).collect::<Vec<_>>()).collect();
    for (i, d) in ss { let k = chave(c, &i); if let Some(x) = onde(v, &i) { x["trancada"] = json!(k.is_none()); } let Some(k) = k else { continue }; let mut antes = String::new();
        if !d.is_empty() { let p = decifrar(&k, &d)?; antes = p.to_string(); for t in TABS { tab(v, t).extend(linhas(&p, t).iter().cloned()); } } o.push(Selo { sec: i, chave: k, antes }); }
    Ok(o)
}
/// Desfaz o `abrir` antes de gravar. Seção sem mudança mantém o mesmo texto cifrado.
pub fn fechar(c: &Ctx, v: &mut Value, mut selos: Vec<Selo>) -> Result<()> {
    for s in linhas(v, "secoes").iter().filter(|s| s["cofre"].is_object()) { let i = txt(s, "id"); if !selos.iter().any(|x| x.sec == i) { if let Some(k) = chave(c, i) { selos.push(Selo { sec: i.into(), chave: k, antes: String::new() }) } } }
    if !selos.is_empty() { anexos(c, v, &selos)?; }
    for s in selos {
        match onde(v, &s.sec) { Some(x) if x["cofre"].is_object() => {} , _ => continue }
        let mut p = json!({}); for t in TABS { let (d, f): (Vec<_>, Vec<_>) = std::mem::take(tab(v, t)).into_iter().partition(|x| x["secao"] == s.sec.as_str()); p[t] = json!(d); v[t] = json!(f); }
        if p.to_string() != s.antes { let d = cifrar(&s.chave, &p)?; onde(v, &s.sec).unwrap()["cofre"]["dados"] = json!(d); }
    }
    for t in ["secoes", "lixeira_secoes"] { for x in tab(v, t) { x.as_object_mut().unwrap().remove("trancada"); } } Ok(())
}
/// Ids dos anexos que a página usa (caixas e imagens dentro do texto).
pub fn usados(p: &Value) -> Vec<String> { let mut o = vec![]; for x in linhas(p, "caixas") { if let Some(a) = x["anexo"].as_str().filter(|a| !a.is_empty()) { o.push(a.to_owned()) } for q in txt(x, "html").split("data-anexo=\"").skip(1) { if let Some(f) = q.find('"') { o.push(q[..f].to_owned()) } } } o }
/// Cada anexo acompanha a página: cifrado na seção com senha, aberto fora dela.
fn anexos(c: &Ctx, v: &Value, selos: &[Selo]) -> Result<()> {
    for t in TABS { for p in linhas(v, t) { let s = selos.iter().find(|s| p["secao"] == s.sec.as_str() && (linhas(v, "secoes").iter().chain(linhas(v, "lixeira_secoes")).any(|x| x["id"] == s.sec.as_str() && x["cofre"].is_object())));
        for i in usados(p) { let Ok(f) = anexo(c, &i) else { continue }; let mut m = [0u8; 6]; let ja = { use std::io::Read; std::fs::File::open(&f)?.read_exact(&mut m).is_ok() && m == MARCA_CIFRA };
            if let (Some(s), false) = (s, ja) { save(&f, &fecha_anexo(&s.sec, &s.chave, &std::fs::read(&f)?)?)?; } else if s.is_none() && ja { let b = ler_anexo(c, &i)?; save(&f, &b)?; } } } } Ok(())
}
fn fecha_anexo(sec: &str, k: &[u8; 32], b: &[u8]) -> Result<Vec<u8>> { Ok([MARCA_CIFRA, &[sec.len() as u8], sec.as_bytes(), &cifra(k, b, "anexo")?].concat()) }
pub fn abre_anexo(c: &Ctx, b: &[u8]) -> Result<Vec<u8>> { let n = *b.get(6).ok_or_else(|| anyhow!("anexo danificado"))? as usize; let sec = b.get(7..7 + n).and_then(|x| std::str::from_utf8(x).ok()).ok_or_else(|| anyhow!("anexo danificado"))?; let k = chave(c, sec).ok_or_else(|| anyhow!("este anexo é de uma seção trancada"))?; decifra(&k, &b[7 + n..], "anexo") }
