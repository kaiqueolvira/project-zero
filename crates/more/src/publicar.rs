//! Publicar com link: manda um arquivo pronto para um espaço da própria pessoa na internet (WebDAV: Nextcloud, ownCloud, hospedagem de sites) e devolve o endereço que qualquer um abre.
//! Também o envio para o YouTube com a chave que a pessoa criou, e as regras que o administrador deixa no computador. Tudo desligado até alguém configurar na tela.
use crate::{base::*, correio::{senha_apagar, senha_gravar, senha_ler}, rede};
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};
use so_core::{cmd, s, save, Cmd, Ctx};
use std::path::PathBuf;

const TETO: u64 = 500 << 20;
fn geral(c: &Ctx, n: &str) -> PathBuf { c.dir.parent().unwrap_or(&c.dir).join(n) }
fn le(p: &PathBuf) -> Value { std::fs::read(p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(json!({})) }
fn guarda(p: &PathBuf, v: &Value) -> Result<()> { save(p, v.to_string().as_bytes()) }
fn alvo(v: &Value, q: &str) -> String { format!("SuperOffice/{q}/{}", txt(v, "cofre")) }
fn pc(t: &str) -> String { t.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
fn app(c: &Ctx) -> &str { c.dir.file_name().and_then(|n| n.to_str()).unwrap_or("") }

// ---------- regras do administrador ----------
/// O arquivo fica em ProgramData, onde só um administrador grava. Sem ele, tudo liberado.
pub fn regras() -> Value { let p = std::env::var_os("SO_REGRAS").or_else(|| std::env::var_os("ProgramData").map(|d| PathBuf::from(d).join("SuperOffice").join("regras.json").into())).map(PathBuf::from).unwrap_or_default(); let v = le(&p); let on = |k: &str| v[k] != json!(false); json!({"ia":on("ia"),"gravar":on("gravar"),"baixar":on("baixar"),"existe":v.as_object().is_some_and(|o| !o.is_empty())}) }
pub fn exige(k: &str) -> Result<()> { if regras()[k] == json!(false) { bail!("o administrador deste computador desligou {}", match k { "ia" => "a IA", "gravar" => "a gravação", _ => "a saída de arquivos" }) } Ok(()) }

// ---------- o arquivo chega em partes e espera aqui ----------
fn espera(c: &Ctx, a: &Value) -> Result<Option<(PathBuf, Vec<u8>)>> {
    let i = s(a, "envio")?; if !(1..=40).contains(&i.len()) || !i.bytes().all(|b| b.is_ascii_alphanumeric()) { bail!("envio inválido") } let p = std::env::temp_dir().join(format!("so-envio-{}-{i}", app(c))); let b = de_b64(s(a, "base64")?)?;
    use std::io::Write; let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&p)?; f.write_all(&b)?; if f.metadata()?.len() > TETO { drop(f); let _ = std::fs::remove_file(&p); bail!("o arquivo passa de {} MB", TETO >> 20) } drop(f);
    if !sim(a, "fim") { return Ok(None) } let b = std::fs::read(&p)?; Ok(Some((p, b)))
}

// ---------- YouTube ----------
fn google(x: &str) -> String { std::env::var("SO_GOOGLE").unwrap_or_else(|_| format!("https://{x}.googleapis.com")) }
fn forma(u: &str, l: &[(&str, &str)]) -> Result<Value> { let b = l.iter().map(|(k, v)| format!("{k}={}", pc(v))).collect::<Vec<_>>().join("&"); let (_, _, _, r) = rede::pedido("POST", u, false, 1 << 20, "Content-Type: application/x-www-form-urlencoded\r\n", b.as_bytes())?; serde_json::from_slice(&r).map_err(|_| anyhow!("o Google respondeu algo que não entendi")) }
fn segredos(v: &Value) -> Result<Value> { serde_json::from_str(&senha_ler(&alvo(v, "youtube")).context("ligue antes a sua conta do YouTube")?).context("ligue de novo a sua conta do YouTube") }

pub fn comandos() -> Vec<Cmd> { vec![
    cmd("regras_ver", "O que o administrador deste computador deixou ligado: ia, gravar e baixar", json!({}), &[], false, |_, _| Ok(regras())),
    cmd("publicar_ver", "Onde a pessoa publica e o que este app já publicou", json!({}), &[], false, |c, _| { let v = le(&geral(c, "publicar.json")); Ok(json!({"endereco":v["endereco"],"publico":v["publico"],"usuario":v["usuario"],"feitos":linhas(&v, "feitos").iter().filter(|x| x["app"] == app(c)).cloned().collect::<Vec<_>>()})) }),
    cmd("publicar_lugar", "Guarda o endereço WebDAV onde publicar. 'publico' é o começo do link que os outros abrem. A senha fica no cofre do Windows", json!({"endereco":t(),"publico":t(),"usuario":t(),"senha":t(),"tirar":{"type":"boolean"}}), &[], true, |c, a| {
        let p = geral(c, "publicar.json"); let mut v = le(&p); if txt(&v, "cofre").is_empty() { v["cofre"] = json!(id() + &id()) } if sim(a, "tirar") { senha_apagar(&alvo(&v, "publicar")); for k in ["endereco", "publico", "usuario"] { v[k] = Value::Null } guarda(&p, &v)?; return Ok(json!({"ok":true})) }
        let e = s(a, "endereco")?.trim().trim_end_matches('/'); let b = a["publico"].as_str().map(|x| x.trim().trim_end_matches('/')).filter(|x| !x.is_empty()).unwrap_or(e); for u in [e, b] { if !(u.starts_with("https://") || u.starts_with("http://")) || u.len() > 500 || u.chars().any(|c| c.is_whitespace() || c.is_control() || "?#\"<>".contains(c)) { bail!("escreva o endereço inteiro, começando com https://") } }
        // Endereço novo não recebe a senha do antigo.
        let u = txt(a, "usuario").trim(); if !txt(a, "senha").is_empty() { senha_gravar(&alvo(&v, "publicar"), u, txt(a, "senha"))? } else if v["endereco"] != e || v["usuario"] != u { senha_apagar(&alvo(&v, "publicar")); if !u.is_empty() { bail!("escreva a senha deste endereço") } }
        v["endereco"] = json!(e); v["publico"] = json!(b); v["usuario"] = json!(u); guarda(&p, &v)?; Ok(json!({"ok":true})) }),
    cmd("publicar_enviar", "Publica um arquivo e devolve o link. Em partes: repita com o mesmo 'envio' e marque 'fim' na última. O mesmo 'item' troca o que já estava publicado e o link continua", json!({"envio":t(),"base64":t(),"fim":{"type":"boolean"},"nome":t(),"tipo":t(),"item":t(),"titulo":t()}), &["envio", "base64", "nome", "item"], true, |c, a| {
        exige("baixar")?; let Some((t, b)) = espera(c, a)? else { return Ok(json!({"ok":true})) }; let _ = std::fs::remove_file(t); let p = geral(c, "publicar.json"); let mut v = le(&p); let e = txt(&v, "endereco").to_owned(); if e.is_empty() { bail!("diga antes onde publicar") }
        let i = s(a, "item")?; let (n, x) = s(a, "nome")?.rsplit_once('.').ok_or_else(|| anyhow!("o nome precisa de extensão"))?; let velho = linhas(&v, "feitos").iter().find(|f| f["app"] == app(c) && f["item"] == i && f["base"] == e).cloned();
        let arq = velho.as_ref().map(|f| txt(f, "arq").to_owned()).filter(|q| q.ends_with(&format!(".{x}"))).unwrap_or_else(|| { let n: String = plano(n).chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect::<String>().split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-").chars().take(50).collect(); format!("{n}-{}.{}", id(), x.to_ascii_lowercase()) });
        let u = txt(&v, "usuario").to_owned(); let se = if u.is_empty() { String::new() } else { senha_ler(&alvo(&v, "publicar"))? }; rede::por(&format!("{e}/{arq}"), a["tipo"].as_str().filter(|t| t.len() < 80 && !t.chars().any(char::is_control)).unwrap_or("application/octet-stream"), &b, &u, &se)?;
        let f = json!({"app":app(c),"item":i,"arq":arq,"base":e,"link":format!("{}/{arq}", txt(&v, "publico")),"titulo":txt(a, "titulo").chars().take(200).collect::<String>(),"em":agora()}); if !v["feitos"].is_array() { v["feitos"] = json!([]) } let l = tab(&mut v, "feitos"); l.retain(|y| !(y["app"] == f["app"] && y["item"] == f["item"] && y["base"] == f["base"])); l.push(f.clone()); guarda(&p, &v)?; Ok(f) }),
    cmd("publicar_tirar", "Tira da internet um arquivo publicado", json!({"link":t()}), &["link"], true, |c, a| {
        let p = geral(c, "publicar.json"); let mut v = le(&p); let k = s(a, "link")?; let f = linhas(&v, "feitos").iter().find(|f| f["link"] == k).cloned().ok_or_else(|| anyhow!("esse link não está na lista"))?; let e = txt(&f, "base"); let u = txt(&v, "usuario"); let mesmo = v["endereco"] == e; let cab = if u.is_empty() || !mesmo { String::new() } else { format!("Authorization: Basic {}\r\n", b64(format!("{u}:{}", senha_ler(&alvo(&v, "publicar"))?).as_bytes())) };
        let (cod, ..) = rede::pedido("DELETE", &format!("{e}/{}", txt(&f, "arq")), false, 1 << 20, &cab, &[])?; if !(200..=204).contains(&cod) && ![404, 410].contains(&cod) { bail!("o servidor não deixou tirar (erro {cod})") } tab(&mut v, "feitos").retain(|f| f["link"] != k); guarda(&p, &v)?; Ok(json!({"ok":true})) }),
    cmd("youtube_ligar", "Começa a ligação com o YouTube, com o código de cliente que a pessoa criou no Google. Devolve o código para digitar no site do Google", json!({"cliente":t(),"segredo":t()}), &["cliente", "segredo"], true, |c, a| {
        let r = forma(&format!("{}/device/code", google("oauth2")), &[("client_id", s(a, "cliente")?.trim()), ("scope", "https://www.googleapis.com/auth/youtube")])?; let cod = txt(&r, "user_code"); let u = txt(&r, "verification_url"); if cod.is_empty() || !u.starts_with("https://www.google.com/") { bail!("o Google não aceitou esse código de cliente") }
        let p = geral(c, "youtube.json"); let mut v = le(&p); if txt(&v, "cofre").is_empty() { v["cofre"] = json!(id() + &id()) } v["ligada"] = json!(false); senha_gravar(&alvo(&v, "youtube"), "youtube", &json!({"c":a["cliente"].as_str().unwrap_or("").trim(),"s":s(a, "segredo")?.trim(),"d":r["device_code"]}).to_string())?; guarda(&p, &v)?; Ok(json!({"codigo":cod,"site":u,"espera":r["interval"].as_u64().unwrap_or(5).clamp(1, 60)})) }),
    cmd("youtube_ver", "Diz se a conta do YouTube está ligada. Enquanto a pessoa digita o código no site, pergunta ao Google se ela terminou", json!({"perguntar":{"type":"boolean"},"sair":{"type":"boolean"}}), &[], false, |c, a| {
        let p = geral(c, "youtube.json"); let mut v = le(&p); if sim(a, "sair") { senha_apagar(&alvo(&v, "youtube")); v["ligada"] = json!(false); guarda(&p, &v)? } if !sim(a, "perguntar") || sim(&v, "ligada") { return Ok(json!({"ligada":sim(&v, "ligada")})) }
        let g = segredos(&v)?; let r = forma(&format!("{}/token", google("oauth2")), &[("client_id", txt(&g, "c")), ("client_secret", txt(&g, "s")), ("device_code", txt(&g, "d")), ("grant_type", "urn:ietf:params:oauth:grant-type:device_code")])?;
        match txt(&r, "error") { "" => { let f = txt(&r, "refresh_token"); if f.is_empty() { bail!("o Google não mandou a chave da conta") } senha_gravar(&alvo(&v, "youtube"), "youtube", &json!({"c":g["c"],"s":g["s"],"r":f}).to_string())?; v["ligada"] = json!(true); guarda(&p, &v)?; Ok(json!({"ligada":true})) } "authorization_pending" | "slow_down" => Ok(json!({"ligada":false,"esperando":true})), "access_denied" => bail!("a ligação foi recusada no site do Google"), _ => bail!("o código venceu; comece de novo") } }),
    cmd("youtube_enviar", "Manda um vídeo .mp4 para a conta do YouTube ligada. Em partes, como publicar_enviar. 'quem': private, unlisted ou public", json!({"envio":t(),"base64":t(),"fim":{"type":"boolean"},"titulo":t(),"descricao":t(),"etiquetas":t(),"quem":{"type":"string","enum":["private","unlisted","public"]}}), &["envio", "base64", "titulo"], true, |c, a| {
        exige("baixar")?; let ti = s(a, "titulo")?.trim(); if ti.is_empty() || ti.chars().count() > 100 || ti.contains(['<', '>']) { bail!("o título precisa ter de 1 a 100 letras, sem < nem >") } let q = a["quem"].as_str().unwrap_or("private"); if !["private", "unlisted", "public"].contains(&q) { bail!("escolha quem pode ver") }
        let Some((t, b)) = espera(c, a)? else { return Ok(json!({"ok":true})) }; let _ = std::fs::remove_file(t); let v = le(&geral(c, "youtube.json")); if !sim(&v, "ligada") { bail!("ligue antes a sua conta do YouTube") } let g = segredos(&v)?;
        let r = forma(&format!("{}/token", google("oauth2")), &[("client_id", txt(&g, "c")), ("client_secret", txt(&g, "s")), ("refresh_token", txt(&g, "r")), ("grant_type", "refresh_token")])?; let k = txt(&r, "access_token"); if k.is_empty() || k.chars().any(char::is_control) { bail!("o Google não aceitou a conta; ligue de novo") }
        let ficha = json!({"snippet":{"title":ti,"description":txt(a, "descricao").replace(['<', '>'], "").chars().take(4900).collect::<String>(),"tags":txt(a, "etiquetas").split(',').map(str::trim).filter(|x| !x.is_empty()).take(30).collect::<Vec<_>>()},"status":{"privacyStatus":q,"selfDeclaredMadeForKids":false}});
        let base = google("www"); let (cod, _, ir, _) = rede::pedido("POST", &format!("{base}/upload/youtube/v3/videos?uploadType=resumable&part=snippet,status"), false, 1 << 20, &format!("Authorization: Bearer {k}\r\nContent-Type: application/json; charset=UTF-8\r\nX-Upload-Content-Type: video/mp4\r\nX-Upload-Content-Length: {}\r\n", b.len()), ficha.to_string().as_bytes())?;
        if cod != 200 || !ir.starts_with(&format!("{base}/")) { bail!("{}", if cod == 403 { "o YouTube recusou: a cota do dia acabou ou a conta não tem canal".into() } else { format!("o YouTube não aceitou o vídeo (erro {cod})") }) } let (cod, _, _, r) = rede::pedido("PUT", &ir, false, 1 << 20, &format!("Authorization: Bearer {k}\r\nContent-Type: video/mp4\r\n"), &b)?; let r: Value = serde_json::from_slice(&r).unwrap_or_default(); let i = txt(&r, "id"); if !(200..=201).contains(&cod) || i.is_empty() || !i.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') { bail!("o envio parou no meio (erro {cod}); tente de novo") }
        Ok(json!({"link":format!("https://youtu.be/{i}")})) }),
] }
