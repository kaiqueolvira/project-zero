//! Pastas e arquivos de "Meus arquivos" compartilhados pela pasta da equipe.
//! Cada pessoa guarda na pasta a sua lista {caminho: resumo, carimbo}; o conteúdo vai uma vez só, com o nome do resumo.
//! Vale a mudança mais nova; quando duas pessoas mudam o mesmo arquivo, a versão que perdeu fica ao lado, como cópia.
use crate::{arquivos as arq, base::*, equipe as eq};
use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use so_core::{cmd, s, save, Cmd, Ctx};
use std::{collections::{BTreeMap, BTreeSet}, io::{Read, Write}, path::Path, time::{Duration, Instant, UNIX_EPOCH}};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Reg { h: String, t: u64, q: String, #[serde(default)] d: bool, #[serde(default)] tam: u64 }
type Lista = BTreeMap<String, Reg>;
const TETO: usize = 20_000;

fn resumo(p: &Path) -> Result<String> { let mut f = std::fs::File::open(p)?; let mut h = Sha256::new(); let mut b = vec![0u8; 1 << 16]; loop { let n = f.read(&mut b)?; if n == 0 { break } h.update(&b[..n]); } Ok(h.finalize().iter().map(|x| format!("{x:02x}")).collect()) }
fn h_ok(h: &str) -> bool { h.len() == 64 && h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) }
fn caminho_ok(r: &str) -> bool { r == "." || (!r.is_empty() && r.len() < 400 && r.split('/').count() <= 40 && r.split('/').all(|n| !n.is_empty() && arq::nome_ok(n).is_ok())) }
/// Cópia com limite de velocidade (KB por segundo; 0 não limita). Só aparece no destino quando está inteira.
fn copia(de: &Path, para: &Path, kbs: u64) -> Result<()> {
    std::fs::create_dir_all(para.parent().context("sem pasta")?)?; let t = para.with_file_name(format!(".{}.parte", id()));
    let r = (|| -> Result<()> { let (mut a, mut b) = (std::fs::File::open(de)?, std::fs::File::create(&t)?); let mut z = vec![0u8; 1 << 16]; let ini = Instant::now(); let mut foi = 0u64;
        loop { let n = a.read(&mut z)?; if n == 0 { break } b.write_all(&z[..n])?; foi += n as u64; if kbs > 0 { let quer = Duration::from_secs_f64(foi as f64 / 1024. / kbs as f64); if quer > ini.elapsed() { std::thread::sleep(quer - ini.elapsed()) } } } b.sync_all()?; Ok(()) })();
    if r.is_ok() { std::fs::rename(&t, para)?; } else { let _ = std::fs::remove_file(&t); } r
}
fn marca(p: &Path) -> Option<(u64, u64)> { let m = std::fs::metadata(p).ok()?; Some((m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64, m.len())) }
fn onde(raiz: &str, r: &str) -> String { if r == "." { raiz.to_owned() } else { format!("{raiz}/{r}") } }
fn listas(d: &Path) -> Vec<(String, Lista)> { eq::de_cada(&d.join("partes")).into_iter().filter_map(|(p, v)| Some((p, serde_json::from_value::<Lista>(v["arqs"].clone()).ok()?))).collect() }
fn fora_de(b: &Value, r: &str) -> bool { linhas(b, "fora").iter().filter_map(Value::as_str).any(|p| r == p || r.starts_with(&format!("{p}/"))) }
fn quieto_por_energia(b: &Value) -> bool { sim(b, "poupar") && economia() || sim(b, "poupar_rede") && rede_limitada() }
/// Conexão que o Windows marca como limitada: celular, plano com franquia ou roaming.
#[cfg(windows)] fn rede_limitada() -> bool { if let Ok(x) = std::env::var("SO_ENERGIA") { return x == "rede" } use windows::Win32::{Networking::NetworkListManager::*, System::Com::*};
    // SAFETY: chamadas COM comuns, na própria linha de execução; sem o serviço, vale como rede normal.
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); let mut c = 0u32; CoCreateInstance::<_, INetworkCostManager>(&NetworkListManager, None, CLSCTX_ALL).and_then(|m| m.GetCost(&mut c, std::ptr::null())).is_ok() && c & 0x0005_0006 != 0 } }
#[cfg(not(windows))] fn rede_limitada() -> bool { false }
#[cfg(windows)] #[repr(C)] #[derive(Default)] struct Energia { linha: u8, bateria: u8, carga: u8, poupa: u8, vida: u32, cheia: u32 }
#[cfg(windows)] #[link(name = "kernel32")] unsafe extern "system" { fn GetSystemPowerStatus(e: *mut Energia) -> i32; }
/// Na economia de bateria do Windows, ou na bateria com menos de 20%.
#[cfg(windows)] fn economia() -> bool { if let Ok(x) = std::env::var("SO_ENERGIA") { return x == "poupar" } let mut e = Energia::default(); unsafe { GetSystemPowerStatus(&mut e) != 0 && (e.poupa == 1 || e.linha == 0 && e.carga < 20) } }
#[cfg(not(windows))] fn economia() -> bool { false }

pub fn compartilhar(c: &Ctx, caminho: &str) -> Result<(String, String)> {
    let r = arq::limpo(caminho); arq::existe(c, &r)?; if eq::ligados(c).iter().any(|x| { let y = txt(&x.1, "raiz"); y == r || r.starts_with(&format!("{y}/")) || y.starts_with(&format!("{r}/")) }) { bail!("esta pasta já está numa área compartilhada, ou contém uma") } Ok((r.clone(), arq::nome(&r).to_owned()))
}
/// Entra num item: cria a pasta em Meus arquivos com um nome livre.
pub fn entrar(c: &Ctx, d: &Path, m: &Value) -> Result<String> {
    let l = listas(d); if l.is_empty() && !sim(m, "pasta") { bail!("o item ainda não chegou por inteiro; tente daqui a pouco") } let n = txt(m, "titulo"); arq::nome_ok(n)?; let r = arq::livre(c, "", n)?;
    if sim(m, "pasta") { std::fs::create_dir_all(arq::meu(c, &r)?)? } Ok(r)
}
/// O app moveu ou renomeou: o que está compartilhado acompanha.
pub fn mudou_de_lugar(c: &Ctx, de: &str, para: &str) { for (i, mut b) in eq::ligados(c) { let r = txt(&b, "raiz").to_owned(); if r == de || r.starts_with(&format!("{de}/")) { b["raiz"] = json!(format!("{para}{}", &r[de.len()..])); let _ = save(&eq::arq_base(c, &i), b.to_string().as_bytes()); } } }

pub fn sinc(c: &Ctx, e: &eq::Eu, i: &str) -> Result<Value> {
    let bp = eq::arq_base(c, i); let mut b = eq::ler_json(&bp).ok_or_else(|| anyhow!("este item não está compartilhado"))?; let raiz = txt(&b, "raiz").to_owned(); let d = eq::pasta_item(e, "arquivos", i)?;
    let fim = |t: &str, x: &str| -> Result<Value> { std::fs::remove_file(&bp)?; eq::avisar(c, vec![json!({"id":id(),"quando":agora(),"tipo":"fim","titulo":t,"item":i})])?; Ok(json!({"item":i,"fim":true,"aviso":x})) };
    let m = match eq::meta(e, "arquivos", i) { Ok(m) => m, Err(x) if e.pasta.join("pessoas").is_dir() => return fim(txt(&b, "titulo"), &format!("{x}; a sua cópia ficou aqui")), Err(x) => return Err(x) }; let pode = eq::permissao(&m, &e.pid); if pode == "nao" { return fim(txt(&m, "titulo"), "o seu acesso terminou; a sua cópia ficou aqui") }
    if quieto_por_energia(&eu_cfg(c)) { return Ok(json!({"item":i,"raiz":raiz,"mudou":false,"poupando":true})) }
    let kbs = eu_cfg(c)["limite_kbs"].as_u64().unwrap_or(0); let pasta = sim(&m, "pasta"); let base = arq::meu(c, &raiz)?; let mut regs: Lista = serde_json::from_value(b["regs"].clone()).unwrap_or_default(); let nova = regs.is_empty();
    if !base.exists() && !nova { std::fs::remove_file(&bp)?; return Ok(json!({"item":i,"fim":true,"aviso":"você tirou o item daqui; os outros continuam com ele"})) }
    // Na pasta: quem só entrega arquivos não vê os dos outros.
    if pode == "enviar" { return Ok(json!({"item":i,"raiz":raiz,"mudou":false,"pode":pode})) }
    let mut nuvem: BTreeSet<String> = linhas(&b, "nuvem").iter().filter_map(|x| x.as_str().map(str::to_owned)).collect(); let fixos: BTreeSet<String> = linhas(&b, "fixos").iter().filter_map(|x| x.as_str().map(str::to_owned)).collect(); let demanda = sim(&b, "demanda");
    // 1. O que mudou aqui.
    let cache = b["cache"].take(); let mut novo_cache = Map::new(); let mut aqui: BTreeMap<String, (String, u64)> = BTreeMap::new();
    let mut olha = |r: String, p: &Path| -> Result<()> { let Some((t, n)) = marca(p) else { return Ok(()) }; let h = match cache[&r].as_array() { Some(a) if a[0] == t && a[1] == n => a[2].as_str().unwrap_or("").to_owned(), _ => match resumo(p) { Ok(h) => h, Err(_) => return Ok(()) } }; novo_cache.insert(r.clone(), json!([t, n, h])); aqui.insert(r, (h, n)); Ok(()) };
    if pasta { if base.is_dir() { for (p, r, x) in arq::tudo(c, &raiz)? { if x.is_file() { let q = r[raiz.len() + 1..].to_owned(); if caminho_ok(&q) { olha(q, &p)? } } } } } else if base.is_file() { olha(".".into(), &base)? }
    let ocupado = |r: &str| cache.get(r).is_some() && !aqui.contains_key(r) && arq::meu(c, &onde(&raiz, r)).is_ok_and(|p| p.exists()); // existe, mas outro programa não deixou ler
    let topo = regs.values().map(|x| x.t).max().unwrap_or(0); let agora_ms = eq::ms().max(topo + 1); let mut meus = BTreeSet::new(); let mut estranhos = vec![];
    for (r, (h, n)) in &aqui { if fora_de(&b, r) { continue } if regs.get(r).is_none_or(|x| x.d || x.h != *h) { nuvem.remove(r); if pode == "editar" { if regs.len() >= TETO { bail!("a pasta passa de {TETO} arquivos") } regs.insert(r.clone(), Reg { h: h.clone(), t: agora_ms, q: e.pid.clone(), d: false, tam: *n }); meus.insert(r.clone()); } else { estranhos.push(r.clone()) } } }
    let sumidos: Vec<String> = regs.iter().filter(|(r, x)| !x.d && !aqui.contains_key(*r) && !nuvem.contains(*r) && !fora_de(&b, r) && !cache[r.as_str()].is_null() && !ocupado(r)).map(|x| x.0.clone()).collect();
    if pode == "editar" { for r in &sumidos { let x = regs.get_mut(r).unwrap(); x.d = true; x.t = agora_ms; x.q = e.pid.clone(); meus.insert(r.clone()); } }
    // 2. O que mudou nos outros.
    let teto = eq::ms() + 86_400_000; let ps = eq::pessoas(e); let mut chegou: BTreeMap<String, Reg> = BTreeMap::new(); let mut briga = vec![];
    for (p, l) in listas(&d) { if p == e.pid || eq::permissao(&m, &p) != "editar" { continue } for (r, x) in l.into_iter().take(TETO) { if !caminho_ok(&r) || !h_ok(&x.h) || x.t >= teto || eq::permissao(&m, &x.q) != "editar" || pasta == (r == ".") { continue } let a = regs.get(&r); if a.is_some_and(|a| (a.t, &a.q) >= (x.t, &x.q)) { continue } if meus.contains(&r) && a.is_some_and(|a| !a.d && a.h != x.h) { briga.push(r.clone()) } meus.remove(&r); chegou.insert(r.clone(), x.clone()); regs.insert(r, x); } }
    // 3. Aplica: a versão que perde uma disputa vira cópia ao lado, e nada é apagado de vez.
    let mut mudou = false; let mut faltam = 0; let anx = d.join("anexos");
    let quer: Vec<String> = regs.iter().filter(|(r, x)| !fora_de(&b, r) && (chegou.contains_key(*r) || estranhos.contains(r) || (pode != "editar" && sumidos.contains(r)) || (!x.d && !aqui.contains_key(*r) && (!nuvem.contains(*r) || fixos.contains(*r) || !demanda) && !ocupado(r)))).map(|x| x.0.clone()).collect();
    quieto(c, arq::semente, |v| { for r in &quer { let x = regs[r].clone(); let rel = onde(&raiz, r); let Ok(p) = arq::meu(c, &rel) else { continue }; let tem = aqui.get(r);
            if x.d { nuvem.remove(r); if p.is_file() { arq::joga(c, v, &rel)?; mudou = true } novo_cache.remove(r); continue }
            if tem.is_some_and(|t| t.0 == x.h) { continue }
            if demanda && !fixos.contains(r) && tem.is_none() { mudou |= nuvem.insert(r.clone()); if let Some(q) = p.parent() { std::fs::create_dir_all(q)? } continue }
            let o = anx.join(&x.h); if !o.is_file() { faltam += 1; if tem.is_none() { nuvem.insert(r.clone()); } continue }
            if tem.is_some() { if briga.contains(r) || estranhos.contains(r) { let n = arq::nome(&rel); let (a, z) = n.rsplit_once('.').map(|(a, z)| (a.to_owned(), format!(".{z}"))).unwrap_or((n.to_owned(), String::new())); let k = arq::livre(c, arq::pai(&rel), &format!("{a} (cópia de {}){z}", arq::nome_ok(&e.nome).unwrap_or("outra pessoa")))?; if pode == "editar" || !pasta { std::fs::copy(&p, arq::meu(c, &k)?)?; } else { arq::guarda(c, v, &rel)? } } else { arq::guarda(c, v, &rel)? } }
            if copia(&o, &p, kbs).is_err() { faltam += 1; continue } if resumo(&p)? != x.h { let _ = std::fs::remove_file(&p); faltam += 1; nuvem.insert(r.clone()); continue }
            nuvem.remove(r); mudou = true; if let Some((t, n)) = marca(&p) { novo_cache.insert(r.clone(), json!([t, n, x.h])); } } Ok(()) })?;
    // 4. Entregas de quem só envia: entram na pasta com o nome de quem mandou.
    if m["dono"] == e.pid.as_str() { let mut ja: BTreeSet<String> = linhas(&b, "entregues").iter().filter_map(|x| x.as_str().map(str::to_owned)).collect(); for (p, l) in eq::de_cada(&d.join("entregas")) { for f in linhas(&l, "arqs") { let (h, n) = (txt(f, "h"), txt(f, "nome")); let k = format!("{p}/{}", txt(f, "id")); if ja.contains(&k) || !h_ok(h) || arq::nome_ok(n).is_err() || !anx.join(h).is_file() { continue } let para = arq::livre(c, &raiz, &format!("{} - {n}", arq::nome_ok(&eq::nome_de(&ps, &p)).unwrap_or("alguém")))?; copia(&anx.join(h), &arq::meu(c, &para)?, kbs)?; ja.insert(k); mudou = true; eq::avisar(c, vec![json!({"id":id(),"quando":agora(),"tipo":"entrega","de":eq::nome_de(&ps, &p),"titulo":m["titulo"],"texto":n,"item":i,"raiz":raiz})])?; } } b["entregues"] = json!(ja); }
    // 5. Manda os meus: conteúdo primeiro, lista depois.
    let meu_arq = d.join("partes").join(format!("{}.json", e.pid));
    if pode == "editar" { for r in regs.iter().filter(|(_, x)| !x.d && x.q == e.pid).map(|x| x.0.clone()).collect::<Vec<_>>() { let h = regs[&r].h.clone(); let o = anx.join(&h); if !o.is_file() { let p = arq::meu(c, &onde(&raiz, &r))?; if p.is_file() { copia(&p, &o, kbs)?; } } } if !meus.is_empty() || !chegou.is_empty() || !meu_arq.is_file() { save(&meu_arq, json!({"arqs":regs}).to_string().as_bytes())? } }
    let mut por: BTreeMap<String, usize> = BTreeMap::new(); if !nova { for x in chegou.values() { *por.entry(x.q.clone()).or_default() += 1 } } eq::avisar(c, por.into_iter().map(|(q, n)| json!({"id":id(),"quando":agora(),"tipo":"mudanca","de":eq::nome_de(&ps, &q),"n":n,"titulo":m["titulo"],"item":i,"raiz":raiz})).collect())?;
    let conv = eq::conversa(e, &d, &ps); let visto0 = b["visto"].as_u64().unwrap_or(0); if !nova { eq::avisar(c, conv.iter().filter(|f| f["minha"] != true && f["ordem"].as_u64().unwrap_or(0) > visto0).map(|f| json!({"id":id(),"quando":agora(),"tipo":if eq::cita(&f["texto"], &e.nome) { "mencao" } else { "comentario" },"de":f["de"],"texto":f["texto"],"titulo":m["titulo"],"item":i,"raiz":raiz})).collect())? }
    b["visto"] = json!(conv.iter().filter_map(|f| f["ordem"].as_u64()).max().unwrap_or(0).max(visto0)); b["regs"] = json!(regs); b["cache"] = json!(novo_cache); b["nuvem"] = json!(nuvem); b["faltam"] = json!(faltam); if eq::ler_json(&bp).as_ref() != Some(&b) { save(&bp, b.to_string().as_bytes())? }
    if mudou || !meus.is_empty() { save(&c.dir.join(".rev"), (eq::ms() as u128 * 1_000_000).to_string().as_bytes())? }
    Ok(json!({"item":i,"raiz":raiz,"mudou":mudou,"enviadas":meus.len(),"recebidas":chegou.len(),"faltam":faltam,"pode":pode,"conflitos":briga}))
}
/// Pasta do Windows da pessoa. Em teste, só a pasta de mentira indicada pelo teste.
fn do_windows(q: &str) -> Result<std::path::PathBuf> {
    if let Ok(d) = std::env::var("SO_PASTAS") { return Ok(Path::new(&d).join(q)) }
    #[cfg(windows)] { use windows::Win32::{System::Com::CoTaskMemFree, UI::Shell::{FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Pictures, SHGetKnownFolderPath, KF_FLAG_DEFAULT}}; let i = match q { "area" => &FOLDERID_Desktop, "documentos" => &FOLDERID_Documents, _ => &FOLDERID_Pictures }; unsafe { let p = SHGetKnownFolderPath(i, KF_FLAG_DEFAULT, None)?; let t = p.to_string(); CoTaskMemFree(Some(p.0 as _)); return Ok(t.map_err(|_| anyhow!("pasta do Windows ilegível"))?.into()) } }
    #[cfg(not(windows))] { let _ = q; bail!("só no Windows") }
}
fn eu_cfg(c: &Ctx) -> Value { eq::ler_json(&c.dir.join("equipe/ajustes.json")).unwrap_or(json!({})) }
/// O item que contém o caminho, com o resto do caminho dentro dele.
fn do_caminho(c: &Ctx, r: &str) -> Result<(String, Value, String)> { let r = arq::limpo(r); eq::ligados(c).into_iter().find_map(|(i, b)| { let z = txt(&b, "raiz").to_owned(); if r == z { return Some((i, b, ".".to_owned())) } r.strip_prefix(&format!("{z}/")).map(|x| (i, b.clone(), x.to_owned())) }).ok_or_else(|| anyhow!("isto não está numa pasta compartilhada")) }
fn troca(b: &mut Value, k: &str, x: &str, por: bool) { let l = tab(b, k); l.retain(|y| y != x); if por { l.push(json!(x)) } }

pub fn comandos() -> Vec<Cmd> {
    let b = || json!({"type":"boolean"}); let um = || json!({"caminho":t()});
    vec![
        cmd("equipe_arquivos", "Situação dos arquivos compartilhados numa pasta: em dia, chegando ou só na pasta da equipe, com quem criou e mudou. Sem 'pasta', de todas", json!({"pasta":t()}), &[], false, |c, a| {
            let ps = eq::exige(c).map(|e| eq::pessoas(&e)).unwrap_or_default(); let p = arq::limpo(a["pasta"].as_str().unwrap_or("")); let mut o = Map::new(); let mut fs = Map::new(); let mut so = vec![];
            for (i, b) in eq::ligados(c) { let raiz = txt(&b, "raiz"); fs.insert(i.clone(), json!(linhas(&b, "fora"))); let regs: Lista = serde_json::from_value(b["regs"].clone()).unwrap_or_default(); o.insert(raiz.to_owned(), json!({"estado":if num(&b, "faltam", 0.) > 0. { "chegando" } else { "ok" },"raiz":true,"item":i,"demanda":b["demanda"]}));
                for (r, x) in regs.iter().filter(|x| !x.1.d) { let k = onde(raiz, r); if a["pasta"].is_string() && arq::pai(&k) != p && k != p { continue } let nu = linhas(&b, "nuvem").iter().any(|y| y == r.as_str()); let f = fora_de(&b, r); let v = json!({"estado":if f { "fora" } else if nu { "nuvem" } else { "ok" },"quem":eq::nome_de(&ps, &x.q),"tam":x.tam,"quando":x.t,"fixo":linhas(&b, "fixos").iter().any(|y| y == r.as_str()),"item":i,"raiz":r == ".","demanda":b["demanda"]}); if nu || f { so.push(json!({"nome":arq::nome(&k),"caminho":k,"tam":x.tam,"tipo":tipo(&k),"fora":f})) } o.insert(k, v); } }
            Ok(json!({"arquivos":o,"so_na_equipe":so,"ajustes":eu_cfg(c),"fora":fs}))
        }),
        cmd("equipe_baixar", "Traz para este computador um arquivo que está só na pasta da equipe. 'sempre' o mantém aqui; 'liberar' tira daqui e deixa só na equipe", json!({"caminho":t(),"sempre":b(),"liberar":b()}), &["caminho"], false, |c, a| {
            let e = eq::exige(c)?; let (i, mut b, r) = do_caminho(c, s(a, "caminho")?)?; let regs: Lista = serde_json::from_value(b["regs"].clone()).unwrap_or_default(); let rel = onde(txt(&b, "raiz"), &r); let p = arq::meu(c, &rel)?; let d = eq::pasta_item(&e, "arquivos", &i)?.join("anexos");
            let alvos: Vec<String> = regs.iter().filter(|(k, x)| !x.d && (**k == r || k.starts_with(&format!("{r}/")))).map(|x| x.0.clone()).collect(); if alvos.is_empty() { bail!("esse arquivo não existe na pasta da equipe") } let mut n = 0;
            for k in alvos { let x = &regs[&k]; let p = if k == r { p.clone() } else { arq::meu(c, &onde(txt(&b, "raiz"), &k))? }; let o = d.join(&x.h);
                if a["liberar"] == true { if !o.is_file() { bail!("o conteúdo ainda não está inteiro na pasta da equipe; não dá para tirar daqui") } if p.is_file() { if resumo(&p)? != x.h { bail!("o arquivo mudou aqui e ainda não foi enviado; sincronize antes") } std::fs::remove_file(&p)?; n += 1 } b["cache"].as_object_mut().map(|m| m.remove(&k)); troca(&mut b, "nuvem", &k, true); troca(&mut b, "fixos", &k, false); b["demanda"] = json!(true) }
                else { if !p.is_file() { if !o.is_file() { bail!("o conteúdo ainda não chegou à pasta da equipe") } copia(&o, &p, eu_cfg(c)["limite_kbs"].as_u64().unwrap_or(0))?; if resumo(&p)? != x.h { let _ = std::fs::remove_file(&p); bail!("o arquivo na pasta da equipe está incompleto; tente daqui a pouco") } let (t, z) = marca(&p).context("não consegui ler o arquivo")?; b["cache"][&k] = json!([t, z, x.h]); n += 1 } troca(&mut b, "nuvem", &k, false); if let Some(q) = a["sempre"].as_bool() { troca(&mut b, "fixos", &k, q) } } }
            save(&eq::arq_base(c, &i), b.to_string().as_bytes())?; Ok(json!({"ok":true,"arquivos":n}))
        }),
        cmd("equipe_ajustes", "Ajustes da troca de arquivos. 'item' com 'demanda' (só baixa ao abrir) e 'fora' (pastas que não vêm para cá). Gerais: 'limite_kbs' (KB por segundo; 0 sem limite) e 'poupar' (para na economia de bateria), 'poupar_rede' (para em rede limitada) e 'iniciar' (abre com o Windows, sem janela, para manter as pastas em dia)", json!({"item":t(),"demanda":b(),"fora":{"type":"array","items":t()},"limite_kbs":{"type":"integer"},"poupar":b(),"poupar_rede":b(),"iniciar":b()}), &[], false, |c, a| {
            let p = c.dir.join("equipe/ajustes.json"); let mut g = eu_cfg(c); if let Some(n) = a["limite_kbs"].as_u64() { if n > 0 && n < 10 { bail!("o limite vai de 10 KB por segundo para cima") } g["limite_kbs"] = json!(n) } for k in ["poupar", "poupar_rede", "iniciar"] { if let Some(x) = a[k].as_bool() { g[k] = json!(x) } } save(&p, g.to_string().as_bytes())?; if a["iniciar"].is_boolean() { crate::agenda_fundo::acertar_arquivos(c)?; }
            if let Some(i) = a["item"].as_str() { let q = eq::arq_base(c, so_core::safe_name(i)?); let mut b = eq::ler_json(&q).ok_or_else(|| anyhow!("este item não está compartilhado"))?; if let Some(x) = a["demanda"].as_bool() { b["demanda"] = json!(x) }
                if let Some(l) = a["fora"].as_array() { let mut f = vec![]; for x in l { let x = arq::limpo(x.as_str().unwrap_or("")); if !caminho_ok(&x) || x == "." { bail!("pasta inválida: {x}") } f.push(x) } let regs: Lista = serde_json::from_value(b["regs"].clone()).unwrap_or_default(); let raiz = txt(&b, "raiz").to_owned();
                    // Tira daqui só o que está igual ao da equipe; o que mudou aqui fica até ser enviado.
                    for k in regs.iter().filter(|(k, x)| !x.d && f.iter().any(|p| k.starts_with(&format!("{p}/")))).map(|x| x.0.clone()) { let q = arq::meu(c, &onde(&raiz, &k))?; if q.is_file() { if resumo(&q)? != regs[&k].h { bail!("“{k}” mudou aqui e ainda não foi enviado; sincronize antes") } std::fs::remove_file(&q)? } b["cache"].as_object_mut().map(|m| m.remove(&k)); }
                    for x in &f { let q = arq::meu(c, &onde(&raiz, x))?; if q.is_dir() && arq::tudo(c, &onde(&raiz, x))?.iter().all(|y| y.2.is_dir()) { std::fs::remove_dir_all(&q)? } } b["fora"] = json!(f) }
                save(&q, b.to_string().as_bytes())? } Ok(eu_cfg(c))
        }),
        cmd("equipe_entregar", "Entrega um arquivo num pedido de arquivos de outra pessoa. Só quem pediu vê o que cada um mandou", json!({"item":t(),"nome":t(),"base64":t(),"caminho":t()}), &["item"], false, |c, a| {
            let e = eq::exige(c)?; let i = eq::item_do_link("arquivos", s(a, "item")?)?; let m = eq::meta(&e, "arquivos", &i)?; if eq::permissao(&m, &e.pid) == "nao" || txt(&m, "pedido").is_empty() { bail!("este item não aceita entregas") } let d = eq::pasta_item(&e, "arquivos", &i)?;
            let (n, b) = if let Some(r) = a["caminho"].as_str() { let p = arq::existe(c, r)?; if !p.is_file() { bail!("escolha um arquivo") } (arq::nome(&arq::limpo(r)).to_owned(), std::fs::read(p)?) } else { (s(a, "nome")?.to_owned(), de_b64(s(a, "base64")?)?) }; arq::nome_ok(&n)?; if b.is_empty() { bail!("o arquivo está vazio") }
            let h: String = Sha256::digest(&b).iter().map(|x| format!("{x:02x}")).collect(); let o = d.join("anexos").join(&h); if !o.is_file() { std::fs::create_dir_all(d.join("anexos"))?; save(&o, &b)? } eq::no_meu(&d, "entregas", &e, |v| { tab(v, "arqs").push(json!({"id":id(),"nome":n,"h":h,"quando":agora()})); Ok(()) })?; Ok(json!({"ok":true}))
        }),
        cmd("backup_pastas", "Cópia da Área de Trabalho, Documentos e Imagens do Windows em Meus arquivos/Backup. 'quais': area, documentos, imagens (vazio desliga); 'copiar' traz agora o que mudou. O original nunca muda", json!({"quais":{"type":"array","items":{"type":"string","enum":["area", "documentos", "imagens"]}},"copiar":b()}), &[], true, |c, a| {
            let mut g = eu_cfg(c); if let Some(l) = a["quais"].as_array() { if l.iter().any(|x| !["area", "documentos", "imagens"].iter().any(|y| x == y)) { bail!("pasta desconhecida") } g["backup"] = json!(l); save(&c.dir.join("equipe/ajustes.json"), g.to_string().as_bytes())? }
            let quais: Vec<String> = linhas(&g, "backup").iter().filter_map(|x| x.as_str().map(str::to_owned)).collect(); let mut n = 0; let mut pulados = 0; if a["copiar"] == true { quieto(c, arq::semente, |v| { for q in &quais { let de = do_windows(q)?; let nome = match q.as_str() { "area" => "Área de Trabalho", "documentos" => "Documentos", _ => "Imagens" }; let mut l = vec![]; let mut k = 0; arq::anda(&de, "", 0, &mut |p, r, m| { if m.is_file() { l.push((p.to_owned(), r.to_owned(), m.len())) } true }, &mut k);
                for (p, r, z) in l { let rel = format!("Backup/{nome}/{r}"); let Ok(d) = arq::meu(c, &rel) else { pulados += 1; continue }; let m = marca(&p); if z > 2 << 30 { pulados += 1; continue } if marca(&d).is_some_and(|x| Some(x.1) == m.map(|m| m.1) && x.0 >= m.map_or(0, |m| m.0)) { continue } if d.is_file() { arq::guarda(c, v, &rel)? } if copia(&p, &d, 0).is_ok() { n += 1 } else { pulados += 1 } } } Ok(()) })? }
            Ok(json!({"quais":quais,"copiados":n,"pulados":pulados}))
        }),
        cmd("equipe_quem", "Quem criou e quem mudou por último um arquivo compartilhado", um(), &["caminho"], false, |c, a| { let e = eq::exige(c)?; let (_, b, r) = do_caminho(c, s(a, "caminho")?)?; let g: Lista = serde_json::from_value(b["regs"].clone()).unwrap_or_default(); let x = g.get(&r).ok_or_else(|| anyhow!("esse arquivo ainda não foi trocado"))?; Ok(json!({"mudou":eq::nome_de(&eq::pessoas(&e), &x.q),"tam":x.tam})) }),
    ]
}
#[cfg(test)]
mod testes {
    use super::*;
    fn pessoa(n: &str, comum: &Path) -> Ctx { let d = std::env::temp_dir().join(format!("so-arq-{}", id())).join("arquivos"); std::fs::create_dir_all(d.join("meus")).unwrap(); let c = Ctx { dir: d, headless: true }; so_call(&c, "equipe_pasta", json!({"nome":n,"pasta":comum})).unwrap(); c }
    fn so_call(c: &Ctx, n: &str, a: Value) -> Result<Value> { (eq::comandos().into_iter().chain(comandos()).find(|x| x.name == n).unwrap().run)(c, &a) }
    fn le(c: &Ctx, p: &str) -> Option<String> { std::fs::read_to_string(c.dir.join("meus").join(p)).ok() }
    #[test] fn troca_entre_duas_pessoas() {
        let comum = std::env::temp_dir().join(format!("so-com-{}", id())); std::fs::create_dir_all(&comum).unwrap(); let (a, b) = (pessoa("Ana", &comum), pessoa("Beto", &comum)); let poe = |c: &Ctx, p: &str, t: &str| { let q = c.dir.join("meus").join(p); std::fs::create_dir_all(q.parent().unwrap()).unwrap(); std::fs::write(q, t).unwrap() }; let s = |c: &Ctx| so_call(c, "equipe_sinc", json!({})).unwrap();
        poe(&a, "Obra/planta.txt", "um"); poe(&a, "Obra/fotos/a.txt", "foto"); let l = so_call(&a, "equipe_compartilhar", json!({"tab":"arquivos","id":"Obra"})).unwrap(); let i = txt(&l, "item").to_owned(); so_call(&b, "equipe_entrar", json!({"item":i})).unwrap(); assert_eq!((le(&b, "Obra/planta.txt").as_deref(), le(&b, "Obra/fotos/a.txt").as_deref()), (Some("um"), Some("foto")));
        // mudança, novo, exclusão vai para a lixeira
        poe(&b, "Obra/planta.txt", "dois"); poe(&b, "Obra/novo.txt", "n"); std::fs::remove_file(b.dir.join("meus/Obra/fotos/a.txt")).unwrap(); s(&b); s(&a); assert_eq!((le(&a, "Obra/planta.txt").as_deref(), le(&a, "Obra/novo.txt").as_deref(), le(&a, "Obra/fotos/a.txt")), (Some("dois"), Some("n"), None)); assert_eq!(linhas(&ler(&a, arq::semente).unwrap(), "lixeira").len(), 1);
        // os dois mudam o mesmo: vale a mais nova e a outra fica como cópia
        poe(&a, "Obra/planta.txt", "da Ana"); poe(&b, "Obra/planta.txt", "do Beto!"); s(&a); std::thread::sleep(Duration::from_millis(5)); s(&b); s(&a); s(&b); let (x, y) = (le(&a, "Obra/planta.txt").unwrap(), le(&b, "Obra/planta.txt").unwrap()); assert_eq!(x, y); let todos: String = std::fs::read_dir(a.dir.join("meus/Obra")).unwrap().flatten().filter_map(|e| std::fs::read_to_string(e.path()).ok()).collect(); let td2: String = std::fs::read_dir(b.dir.join("meus/Obra")).unwrap().flatten().filter_map(|e| std::fs::read_to_string(e.path()).ok()).collect(); let vers = |c: &Ctx| walk(&c.dir.join("versoes")); assert!((todos + &td2 + &vers(&a) + &vers(&b)).contains("da Ana"));
        // só ver: o que o Beto muda volta
        so_call(&a, "equipe_compartilhar", json!({"item":i,"todos":"ver"})).unwrap(); poe(&b, "Obra/novo.txt", "rabisco"); s(&b); s(&a); assert_eq!((le(&a, "Obra/novo.txt").as_deref(), le(&b, "Obra/novo.txt").as_deref()), (Some("n"), Some("n"))); std::fs::remove_file(b.dir.join("meus/Obra/novo.txt")).unwrap(); s(&b); assert_eq!(le(&b, "Obra/novo.txt").as_deref(), Some("n"));
        // sob demanda, sempre aqui e pastas que não vêm
        so_call(&a, "equipe_compartilhar", json!({"item":i,"todos":"editar"})).unwrap(); so_call(&b, "equipe_baixar", json!({"caminho":"Obra/novo.txt","liberar":true})).unwrap(); s(&b); s(&a); assert_eq!((le(&a, "Obra/novo.txt").as_deref(), le(&b, "Obra/novo.txt")), (Some("n"), None)); poe(&a, "Obra/grande.txt", "g"); s(&a); s(&b); assert_eq!(le(&b, "Obra/grande.txt"), None); so_call(&b, "equipe_baixar", json!({"caminho":"Obra/grande.txt","sempre":true})).unwrap(); assert_eq!(le(&b, "Obra/grande.txt").as_deref(), Some("g"));
        poe(&a, "Obra/fotos/b.txt", "bb"); s(&a); so_call(&b, "equipe_ajustes", json!({"item":i,"demanda":false})).unwrap(); s(&b); assert_eq!(le(&b, "Obra/fotos/b.txt").as_deref(), Some("bb")); so_call(&b, "equipe_ajustes", json!({"item":i,"fora":["fotos"]})).unwrap(); s(&b); s(&a); assert_eq!((le(&a, "Obra/fotos/b.txt").as_deref(), le(&b, "Obra/fotos/b.txt")), (Some("bb"), None));
        // nomes que sairiam da pasta são ignorados
        let mau = comum.join("SuperOffice/itens/arquivos").join(&i).join("partes"); let pid = eq::exige(&b).unwrap().pid; let mut v = eq::ler_json(&mau.join(format!("{pid}.json"))).unwrap(); let mut r = v["arqs"]["novo.txt"].clone(); r["t"] = json!(eq::ms() + 5); v["arqs"]["../../fora.txt"] = r.clone(); v["arqs"]["C:/x.txt"] = r; std::fs::write(mau.join(format!("{pid}.json")), v.to_string()).unwrap(); s(&a); assert!(!a.dir.join("fora.txt").exists() && !a.dir.join("meus/fora.txt").exists());
        for d in [a.dir.parent().unwrap(), b.dir.parent().unwrap(), &comum] { let _ = std::fs::remove_dir_all(d); }
    }
    fn walk(p: &Path) -> String { std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| if e.path().is_dir() { walk(&e.path()) } else { std::fs::read_to_string(e.path()).unwrap_or_default() }).collect() }
}
