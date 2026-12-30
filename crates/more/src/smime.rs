//! S/MIME: assinar, conferir, cifrar e abrir mensagens com os certificados que a pessoa já tem no Windows.
//! Nada sai daqui: a cadeia do certificado é conferida só com o que o Windows já guarda, sem consultar a internet.
use crate::{agenda, agenda::mexe, base::*};
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};
use sha2::Digest;
use so_core::{cmd, s, Cmd, Ctx};
use std::{ffi::c_void, ptr::{null, null_mut}};

// Só o que se usa do crypt32.dll, com o formato de memória do Windows de 64 bits.
#[repr(C)] #[derive(Clone, Copy)] struct Bloco { n: u32, p: *mut u8 }
#[repr(C)] #[derive(Clone, Copy)] struct Alg { oid: *const u8, par: Bloco }
#[repr(C)] struct Info { versao: u32, serie: Bloco, alg: Alg, emissor: Bloco, de: [u32; 2], ate: [u32; 2] }
#[repr(C)] struct Ficha { cod: u32, der: *const u8, n: u32, info: *const Info, loja: *mut c_void }
#[repr(C)] struct Assinar { n: u32, cod: u32, cert: *const Ficha, hash: Alg, aux: *mut c_void, ncert: u32, certs: *const *const Ficha, ncrl: u32, crls: *mut c_void, naut: u32, aut: *mut c_void, nnao: u32, nao: *mut c_void, opcoes: u32, interno: u32 }
#[repr(C)] struct Cifrar { n: u32, cod: u32, prov: usize, alg: Alg, aux: *mut c_void, opcoes: u32, interno: u32 }
#[repr(C)] struct Decifrar { n: u32, cod: u32, nloja: u32, lojas: *const *mut c_void }
#[repr(C)] struct Conferir { n: u32, cod: u32, prov: usize, busca: *const c_void, arg: *mut c_void }
#[repr(C)] struct UsoCadeia { tipo: u32, n: u32, oids: *const *const u8 }
#[repr(C)] struct ParCadeia { n: u32, uso: UsoCadeia }
#[repr(C)] struct Cadeia { n: u32, erro: u32, info: u32 }
#[link(name = "crypt32")] extern "system" {
    fn CertOpenSystemStoreW(p: usize, n: *const u16) -> *mut c_void;
    fn CertCloseStore(l: *mut c_void, f: u32) -> i32;
    fn PFXImportCertStore(b: *const Bloco, senha: *const u16, f: u32) -> *mut c_void;
    fn CertEnumCertificatesInStore(l: *mut c_void, a: *const Ficha) -> *const Ficha;
    fn CertDuplicateCertificateContext(c: *const Ficha) -> *const Ficha;
    fn CertFreeCertificateContext(c: *const Ficha) -> i32;
    fn CertCreateCertificateContext(cod: u32, b: *const u8, n: u32) -> *const Ficha;
    fn CertGetCertificateContextProperty(c: *const Ficha, q: u32, d: *mut c_void, n: *mut u32) -> i32;
    fn CertGetNameStringW(c: *const Ficha, t: u32, f: u32, a: *const c_void, o: *mut u16, n: u32) -> u32;
    fn CertVerifyTimeValidity(q: *const c_void, i: *const Info) -> i32;
    fn CertGetCertificateChain(m: *mut c_void, c: *const Ficha, q: *const c_void, l: *mut c_void, p: *const ParCadeia, f: u32, r: *mut c_void, o: *mut *const Cadeia) -> i32;
    fn CertFreeCertificateChain(c: *const Cadeia);
    fn CryptSignMessage(p: *const Assinar, solta: i32, n: u32, bs: *const *const u8, ns: *const u32, o: *mut u8, on: *mut u32) -> i32;
    fn CryptEncryptMessage(p: *const Cifrar, n: u32, cs: *const *const Ficha, b: *const u8, bn: u32, o: *mut u8, on: *mut u32) -> i32;
    fn CryptDecryptMessage(p: *const Decifrar, b: *const u8, bn: u32, o: *mut u8, on: *mut u32, c: *mut *const Ficha) -> i32;
    fn CryptVerifyDetachedMessageSignature(p: *const Conferir, i: u32, b: *const u8, bn: u32, n: u32, bs: *const *const u8, ns: *const u32, c: *mut *const Ficha) -> i32;
    fn CryptVerifyMessageSignature(p: *const Conferir, i: u32, b: *const u8, bn: u32, o: *mut u8, on: *mut u32, c: *mut *const Ficha) -> i32;
}
const COD: u32 = 0x10001;
const SHA256: &[u8] = b"2.16.840.1.101.3.4.2.1\0";
const AES256: &[u8] = b"2.16.840.1.101.3.4.1.42\0";
const MAX: usize = 100 << 20;
fn alg(oid: &'static [u8]) -> Alg { Alg { oid: oid.as_ptr(), par: Bloco { n: 0, p: null_mut() } } }
fn falha(q: &str) -> anyhow::Error { anyhow!("{q}: {}", std::io::Error::last_os_error()) }

struct Loja(*mut c_void); impl Drop for Loja { fn drop(&mut self) { unsafe { CertCloseStore(self.0, 0); } } }
struct Cert(*const Ficha); impl Drop for Cert { fn drop(&mut self) { unsafe { CertFreeCertificateContext(self.0); } } }
/// Certificados da pessoa no Windows. Nos testes (`SO_CERTS`, um .pfx), só na memória: o Windows não guarda nada.
fn loja() -> Result<Loja> {
    // SAFETY: os textos terminam em zero e o bloco vive até o fim da chamada.
    let l = unsafe { match std::env::var_os("SO_CERTS") {
        Some(a) => { let mut b = std::fs::read(a)?; let q = Bloco { n: b.len() as u32, p: b.as_mut_ptr() }; let z: Vec<u16> = "teste\0".encode_utf16().collect(); PFXImportCertStore(&q, z.as_ptr(), 0x8000 | 0x200) }
        None => { let n: Vec<u16> = "MY\0".encode_utf16().collect(); CertOpenSystemStoreW(0, n.as_ptr()) } } };
    if l.is_null() { return Err(falha("não consegui abrir os certificados do Windows")) } Ok(Loja(l))
}
impl Cert {
    fn de_der(b: &[u8]) -> Result<Cert> { let c = unsafe { CertCreateCertificateContext(COD, b.as_ptr(), b.len() as u32) }; if c.is_null() { bail!("certificado inválido") } Ok(Cert(c)) }
    fn der(&self) -> &[u8] { unsafe { std::slice::from_raw_parts((*self.0).der, (*self.0).n as usize) } }
    fn nome(&self, tipo: u32, f: u32) -> String { let mut b = [0u16; 400]; let n = unsafe { CertGetNameStringW(self.0, tipo, f, null(), b.as_mut_ptr(), 400) }; String::from_utf16_lossy(&b[..(n as usize).saturating_sub(1)]) }
    fn email(&self) -> String { self.nome(1, 0).to_lowercase() }
    fn em_dia(&self) -> bool { unsafe { CertVerifyTimeValidity(null(), (*self.0).info) == 0 } }
    fn ate(&self) -> String { let t = unsafe { (*(*self.0).info).ate }; let s = ((t[1] as i64) << 32 | t[0] as i64) / 10_000_000 - 11_644_473_600; chrono::DateTime::from_timestamp(s, 0).map_or(String::new(), |d| d.format("%Y-%m-%d").to_string()) }
    fn com_chave(&self) -> bool { [2u32, 5, 78].iter().any(|q| { let mut n = 0; unsafe { CertGetCertificateContextProperty(self.0, *q, null_mut(), &mut n) != 0 } }) }
    fn marca(&self) -> String { sha2::Sha256::digest(self.der()).iter().map(|b| format!("{b:02x}")).collect() }
    /// A cadeia chega a uma autoridade em que este Windows confia? Sem internet: só com o que já está guardado.
    fn confiavel(&self) -> bool { let p = ParCadeia { n: size_of::<ParCadeia>() as u32, uso: UsoCadeia { tipo: 0, n: 0, oids: null() } }; let mut o = null(); unsafe { if CertGetCertificateChain(null_mut(), self.0, null(), (*self.0).loja, &p, 0x4, null_mut(), &mut o) == 0 || o.is_null() { return false } let e = (*o).erro; CertFreeCertificateChain(o); e == 0 } }
    fn ficha(&self) -> Value { json!({"nome":self.nome(4, 0),"email":self.email(),"emissor":self.nome(4, 1),"validade":self.ate(),"em_dia":self.em_dia(),"confiavel":self.confiavel(),"marca":self.marca(),"der":b64(self.der())}) }
}
fn meus() -> Result<Vec<Cert>> { let l = loja()?; let mut o = vec![]; let mut p = null(); loop { p = unsafe { CertEnumCertificatesInStore(l.0, p) }; if p.is_null() { break } let c = Cert(unsafe { CertDuplicateCertificateContext(p) }); if c.com_chave() && !c.email().is_empty() { o.push(c) } } Ok(o) }
fn meu(email: &str) -> Result<Cert> { let e = email.to_lowercase(); let mut l: Vec<Cert> = meus()?.into_iter().filter(|c| c.email() == e && c.em_dia()).collect(); l.sort_by_key(|c| c.ate()); l.pop().ok_or_else(|| anyhow!("não há certificado válido de {email} neste Windows")) }
/// Certificado de outra pessoa: o que você aceitou, ou o de uma mensagem assinada por autoridade confiável.
fn de_outro(v: &Value, email: &str) -> Result<Cert> {
    let e = email.to_lowercase(); if let Ok(c) = meu(&e) { return Ok(c) }
    let mut l: Vec<Cert> = linhas(v, "certs").iter().filter(|x| x["email"] == e).filter_map(|x| Cert::de_der(&crate::base::de_b64(txt(x, "der")).ok()?).ok()).filter(|c| c.em_dia()).collect();
    if l.is_empty() { l = linhas(v, "emails").iter().map(|m| &m["smime"]["assinatura"]).filter(|a| a["email"] == e && sim(a, "ok") && sim(a, "confere")).filter_map(|a| Cert::de_der(&crate::base::de_b64(txt(a, "der")).ok()?).ok()).filter(|c| c.em_dia() && c.confiavel()).collect() }
    l.sort_by_key(|c| c.ate()); l.pop().ok_or_else(|| anyhow!("falta o certificado de {email}. Peça uma mensagem assinada e escolha Confiar neste certificado"))
}
/// Chama duas vezes, como o Windows pede: a primeira diz o tamanho.
fn dois(q: &str, f: impl Fn(*mut u8, *mut u32) -> i32) -> Result<Vec<u8>> { let mut n = 0; if f(null_mut(), &mut n) == 0 { return Err(falha(q)) } if n as usize > MAX { bail!("{q}: grande demais") } let mut o = vec![0u8; n as usize]; if f(o.as_mut_ptr(), &mut n) == 0 { return Err(falha(q)) } o.truncate(n as usize); Ok(o) }
fn assina(b: &[u8], c: &Cert) -> Result<Vec<u8>> {
    let um = [c.0]; let p = Assinar { n: size_of::<Assinar>() as u32, cod: COD, cert: c.0, hash: alg(SHA256), aux: null_mut(), ncert: 1, certs: um.as_ptr(), ncrl: 0, crls: null_mut(), naut: 0, aut: null_mut(), nnao: 0, nao: null_mut(), opcoes: 0, interno: 0 }; let (bs, ns) = ([b.as_ptr()], [b.len() as u32]);
    dois("não consegui assinar", |o, n| unsafe { CryptSignMessage(&p, 1, 1, bs.as_ptr(), ns.as_ptr(), o, n) })
}
fn cifra(b: &[u8], cs: &[Cert]) -> Result<Vec<u8>> { let l: Vec<*const Ficha> = cs.iter().map(|c| c.0).collect(); let p = Cifrar { n: size_of::<Cifrar>() as u32, cod: COD, prov: 0, alg: alg(AES256), aux: null_mut(), opcoes: 0, interno: 0 }; dois("não consegui cifrar", |o, n| unsafe { CryptEncryptMessage(&p, l.len() as u32, l.as_ptr(), b.as_ptr(), b.len() as u32, o, n) }) }
fn decifra(b: &[u8]) -> Result<Vec<u8>> { let l = loja()?; let ls = [l.0]; let p = Decifrar { n: size_of::<Decifrar>() as u32, cod: COD, nloja: 1, lojas: ls.as_ptr() }; dois("nenhum certificado deste Windows abre esta mensagem", |o, n| unsafe { CryptDecryptMessage(&p, b.as_ptr(), b.len() as u32, o, n, null_mut()) }) }
/// Confere a assinatura e devolve a ficha de quem assinou. `None` em `corpo`: o conteúdo está dentro da própria assinatura.
fn confere(sig: &[u8], corpo: Option<&[u8]>) -> Result<(Option<Vec<u8>>, Value)> {
    let p = Conferir { n: size_of::<Conferir>() as u32, cod: COD, prov: 0, busca: null(), arg: null_mut() }; let mut c = null(); let dentro = match corpo {
        Some(b) => { let (bs, ns) = ([b.as_ptr()], [b.len() as u32]); if unsafe { CryptVerifyDetachedMessageSignature(&p, 0, sig.as_ptr(), sig.len() as u32, 1, bs.as_ptr(), ns.as_ptr(), &mut c) } == 0 { bail!("a mensagem foi alterada depois de assinada") } None }
        None => { let b = dois("a mensagem foi alterada depois de assinada", |o, n| unsafe { CryptVerifyMessageSignature(&p, 0, sig.as_ptr(), sig.len() as u32, o, n, null_mut()) })?; let mut n = b.len() as u32; let mut o = b.clone(); if unsafe { CryptVerifyMessageSignature(&p, 0, sig.as_ptr(), sig.len() as u32, o.as_mut_ptr(), &mut n, &mut c) } == 0 { bail!("a mensagem foi alterada depois de assinada") } Some(b) } };
    if c.is_null() { bail!("a assinatura não traz o certificado") } Ok((dentro, Cert(c).ficha()))
}

// ---------- a mensagem ----------
fn crlf(b: &[u8]) -> Vec<u8> { let mut o = Vec::with_capacity(b.len() + 256); let mut a = 0; for x in b { if *x == b'\n' && a != b'\r' { o.push(b'\r') } o.push(*x); a = *x } o }
fn acha(b: &[u8], q: &[u8], de: usize) -> Option<usize> { if q.is_empty() || b.len() < de + q.len() { return None } b[de..].windows(q.len()).position(|w| w == q).map(|i| i + de) }
/// (campos do cabeçalho, cada um com as continuações; corpo)
fn partir(b: &[u8]) -> (Vec<Vec<u8>>, &[u8]) { let (cab, corpo) = if b.starts_with(b"\r\n") { (&b[..0], &b[2..]) } else { match acha(b, b"\r\n\r\n", 0) { Some(i) => (&b[..i + 2], &b[i + 4..]), None => (b, &b[b.len()..]) } }; let mut l: Vec<Vec<u8>> = vec![]; for x in cab.split_inclusive(|x| *x == b'\n') { match l.last_mut() { Some(u) if x.starts_with(b" ") || x.starts_with(b"\t") => u.extend_from_slice(x), _ => l.push(x.to_vec()) } } (l, corpo) }
fn do_conteudo(c: &[u8]) -> bool { c.len() > 8 && c[..8].eq_ignore_ascii_case(b"content-") }
fn em_linhas(b: &[u8]) -> String { b64(b).as_bytes().chunks(76).map(|c| std::str::from_utf8(c).unwrap_or("")).collect::<Vec<_>>().join("\r\n") }
fn valor(l: &[Vec<u8>], q: &str) -> String { l.iter().find_map(|c| { let t = String::from_utf8_lossy(c); let (k, v) = t.split_once(':')?; k.trim().eq_ignore_ascii_case(q).then(|| v.replace(['\r', '\n'], "").replace('\t', " ").trim().to_owned()) }).unwrap_or_default() }
fn param(v: &str, q: &str) -> String { let mut r = v; while let Some(i) = r.find(';') { r = r[i + 1..].trim_start(); if let Some((k, x)) = r.split_once('=') { if k.trim().eq_ignore_ascii_case(q) { let x = x.trim_start(); return match x.strip_prefix('"') { Some(y) => y.split('"').next().unwrap_or("").to_owned(), None => x.split(';').next().unwrap_or("").trim().to_owned() } } } } String::new() }
fn corpo_de(l: &[Vec<u8>], b: &[u8]) -> Result<Vec<u8>> { if valor(l, "content-transfer-encoding").eq_ignore_ascii_case("base64") { let t: String = b.iter().filter(|x| !x.is_ascii_whitespace()).map(|x| *x as char).collect(); crate::base::de_b64(&t).context("a mensagem protegida está quebrada") } else { Ok(b.to_vec()) } }

pub fn quer(e: &Value) -> (bool, bool) { (sim(e, "assinar"), sim(e, "cifrar") || sim(&e["rotulo"], "cifrar")) }
/// Antes de pôr na Caixa de Saída: já diz o que falta, em vez de falhar na hora de mandar.
pub fn da_para(v: &Value, e: &Value, de: &str, para: &[String]) -> Result<()> { let (a, z) = quer(e); if a || z { meu(de)?; } if z { for p in para { de_outro(v, p)?; } } Ok(()) }
/// Assina e cifra a mensagem pronta. O cabeçalho (de, para, assunto) fica à vista, como manda o padrão.
pub fn proteger(v: &Value, e: &Value, b: &[u8], de: &str, para: &[String]) -> Result<Vec<u8>> {
    let (a, z) = quer(e); if !a && !z { return Ok(b.to_vec()) } let b = crlf(b); let (l, corpo) = partir(&b); let mut fora: Vec<u8> = l.iter().filter(|c| !do_conteudo(c)).flatten().copied().collect(); if valor(&l, "mime-version").is_empty() { fora.extend_from_slice(b"MIME-Version: 1.0\r\n") }
    let mut ent: Vec<u8> = l.iter().filter(|c| do_conteudo(c)).flatten().copied().collect(); ent.extend_from_slice(b"\r\n"); ent.extend_from_slice(corpo); let eu = meu(de)?;
    if a { let sg = assina(&ent, &eu)?; let m = format!("so{}{}", id(), id()); let mut n = format!("Content-Type: multipart/signed; protocol=\"application/pkcs7-signature\"; micalg=sha-256;\r\n\tboundary=\"{m}\"\r\n\r\n--{m}\r\n").into_bytes(); n.extend_from_slice(&ent); n.extend_from_slice(format!("\r\n--{m}\r\nContent-Type: application/pkcs7-signature; name=\"smime.p7s\"\r\nContent-Transfer-Encoding: base64\r\nContent-Disposition: attachment; filename=\"smime.p7s\"\r\n\r\n{}\r\n--{m}--\r\n", em_linhas(&sg)).as_bytes()); ent = n }
    if z { let mut cs = vec![eu]; for p in para { let c = de_outro(v, p)?; if cs.iter().all(|x| x.der() != c.der()) { cs.push(c) } } ent = format!("Content-Type: application/pkcs7-mime; smime-type=enveloped-data; name=\"smime.p7m\"\r\nContent-Transfer-Encoding: base64\r\nContent-Disposition: attachment; filename=\"smime.p7m\"\r\n\r\n{}\r\n", em_linhas(&cifra(&ent, &cs)?)).into_bytes() }
    fora.extend_from_slice(&ent); Ok(fora)
}
/// Mensagem que chegou: abre o que estiver cifrado e confere a assinatura. `None` se ela não usa S/MIME.
pub fn abrir(b: &[u8]) -> Option<(Vec<u8>, Value)> {
    let bruto = crlf(b); let (l, corpo) = partir(&bruto); let ct = valor(&l, "content-type").to_lowercase(); if !ct.contains("pkcs7") { return None }
    let de = mail_parser::MessageParser::default().parse_headers(b).and_then(|m| m.from().and_then(|a| a.first().and_then(|x| x.address().map(str::to_lowercase)))).unwrap_or_default();
    let fora: Vec<u8> = l.iter().filter(|c| !do_conteudo(c)).flatten().copied().collect(); let mut ent: Vec<u8> = l.iter().filter(|c| do_conteudo(c)).flatten().copied().collect(); ent.extend_from_slice(b"\r\n"); ent.extend_from_slice(corpo); let mut o = json!({"cifrada":false});
    let dono = |mut f: Value| { f["ok"] = json!(true); f["confere"] = json!(f["email"] == de.as_str()); f };
    for _ in 0..4 {
        let (l, corpo) = partir(&ent); let v = valor(&l, "content-type"); let t = v.split(';').next().unwrap_or("").trim().to_lowercase();
        let novo = if t == "application/pkcs7-mime" || t == "application/x-pkcs7-mime" {
            let c = match corpo_de(&l, corpo) { Ok(c) => c, Err(e) => { o["erro"] = json!(e.to_string()); break } };
            if param(&v, "smime-type").eq_ignore_ascii_case("signed-data") { match confere(&c, None) { Ok((Some(d), f)) => { o["assinatura"] = dono(f); d } Ok(_) => break, Err(e) => { o["assinatura"] = json!({"ok":false,"erro":e.to_string()}); break } } } else { o["cifrada"] = json!(true); match decifra(&c) { Ok(d) => d, Err(_) => { o["erro"] = json!("Esta mensagem foi cifrada para um certificado que não está neste Windows."); break } } }
        } else if t == "multipart/signed" && param(&v, "protocol").to_lowercase().contains("pkcs7") {
            let m = param(&v, "boundary"); let (ini, meio) = (format!("--{m}\r\n"), format!("\r\n--{m}")); let r = (|| { let i = if corpo.starts_with(ini.as_bytes()) { ini.len() } else { acha(corpo, format!("\r\n{ini}").as_bytes(), 0)? + ini.len() + 2 }; let f = acha(corpo, meio.as_bytes(), i)?; let g = acha(corpo, b"\r\n", f + meio.len())? + 2; let h = acha(corpo, meio.as_bytes(), g)?; Some((&corpo[i..f], &corpo[g..h])) })();
            let Some((dentro, sg)) = r else { o["assinatura"] = json!({"ok":false,"erro":"a assinatura está quebrada"}); break }; let (sl, sc) = partir(sg); o["assinatura"] = match corpo_de(&sl, sc).and_then(|x| confere(&x, Some(dentro))) { Ok((_, f)) => dono(f), Err(e) => json!({"ok":false,"erro":e.to_string()}) }; dentro.to_vec()
        } else { break };
        ent = crlf(&novo);
    }
    let mut r = fora; r.extend_from_slice(&ent); Some((r, o))
}
/// O conteúdo legível de uma mensagem guardada como chegou.
pub fn claro(b: Vec<u8>) -> Vec<u8> { match abrir(&b) { Some((x, _)) => x, None => b } }

pub fn cmds() -> Vec<Cmd> { vec![
    cmd("certificados", "Certificados de e-mail (S/MIME): os seus, guardados no Windows, e os das pessoas em que você confia", json!({}), &[], false, |c, _| { let v = agenda::le(c)?; let sem = |mut f: Value| { if let Some(o) = f.as_object_mut() { o.remove("der"); } f }; Ok(json!({"meus":meus().unwrap_or_default().iter().map(|c| sem(c.ficha())).collect::<Vec<_>>(),"outros":linhas(&v, "certs").iter().map(|x| sem(x.clone())).collect::<Vec<_>>()})) }),
    cmd("certificado_confiar", "Aceita o certificado de quem assinou uma mensagem, para poder mandar mensagens cifradas a essa pessoa", json!({"id":t()}), &["id"], true, |c, a| mexe(c, "", |v| { let m = ver(v, "emails", s(a, "id")?)?; let f = &m["smime"]["assinatura"]; if !sim(f, "ok") { bail!("a assinatura desta mensagem não confere") } if !sim(f, "confere") { bail!("o certificado é de outro endereço: {}", txt(f, "email")) } let x = json!({"id":id(),"email":f["email"],"nome":f["nome"],"emissor":f["emissor"],"validade":f["validade"],"marca":f["marca"],"der":f["der"]}); let l = tab(v, "certs"); l.retain(|y| y["email"] != x["email"]); l.push(x); Ok(json!({"ok":true})) })),
    cmd("certificado_excluir", "Deixa de confiar no certificado de uma pessoa", json!({"id":t()}), &["id"], true, |c, a| mexe(c, "", |v| { tirar(v, "certs", s(a, "id")?)?; Ok(json!({"ok":true})) })),
] }

#[cfg(test)] mod testes { use super::*;
    #[test] fn cabecalho_e_parametros() { let b = crlf(b"From: a\nContent-Type: multipart/signed; protocol=\"x/pkcs7-signature\";\n\tboundary=\"b=1\"\n\ncorpo\n"); let (l, c) = partir(&b); assert_eq!((l.len(), c), (2, &b"corpo\r\n"[..])); let v = valor(&l, "content-type"); assert_eq!((param(&v, "boundary").as_str(), param(&v, "protocol").as_str(), param(&v, "nada").as_str()), ("b=1", "x/pkcs7-signature", "")); assert!(abrir(b"From: a@b\r\nContent-Type: text/plain\r\n\r\noi").is_none()) }
    #[test] fn medidas_do_windows() { assert_eq!((size_of::<Assinar>(), size_of::<Cifrar>(), size_of::<Decifrar>(), size_of::<Conferir>(), size_of::<Ficha>(), std::mem::offset_of!(Info, ate)), (120, 56, 24, 32, 40, 72)) }
    #[test] fn quebrada_nao_derruba() { for b in ["From: a@b\r\nContent-Type: application/pkcs7-mime\r\nContent-Transfer-Encoding: base64\r\n\r\n!!", "From: a@b\r\nContent-Type: multipart/signed; protocol=\"application/pkcs7-signature\"; boundary=x\r\n\r\n--x\r\n", "Content-Type: multipart/signed; protocol=pkcs7"] { assert!(abrir(b.as_bytes()).is_some()) } }
}
