//! Fluxos de desktop: subfluxos com ações em lista, variáveis `%Nome%`, blocos de erro, depurador e verificador.
//! O documento é um fluxo comum com o campo `desk`; histórico, autorização, versões e fila são os mesmos.
pub mod ad; pub mod alvos; pub mod cat; pub mod gravador; pub mod cripto; pub mod dados; pub mod disco; pub mod edita; pub mod excel; pub mod fio; pub mod imagens; pub mod ftp; pub mod mail; pub mod mais; pub mod modulos; pub mod motor; pub mod nav; pub mod nuvem; pub mod pc; pub mod pfx; pub mod regras; pub mod term; pub mod valor; pub mod word; pub mod xml; #[cfg(test)] mod provas; #[cfg(test)] mod provas2; #[cfg(test)] mod provas3; #[cfg(test)] mod provas4; #[cfg(test)] mod provas5; #[cfg(test)] mod provas6; #[cfg(test)] mod provas7; #[cfg(test)] mod provas8; #[cfg(test)] mod provas9; #[cfg(test)] mod provas10; #[cfg(test)] mod provas11; #[cfg(test)] mod provas12;
use crate::txt;
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use motor::D;
use serde_json::{json, Value};
use valor::{f, Falha, R};

/// O que fica aberto durante a execução e precisa ser fechado no fim.
pub enum Inst { Excel(Box<excel::Xl>), Sql(Box<mais::Banco>), Access(Box<crate::odbc::Con>), Ajuda(Box<pc::Ajuda>), Cmd(Box<pc::Cmd>), Word(Box<word::Word>), Ftp(Box<ftp::Con>), Correio, Nuvem(Box<nuvem::Nuvem>), Ad(Box<ad::Ldap>), Term(Box<term::Term>), Nav(Box<nav::Nav>) }
impl Inst { fn tipo(&self) -> &'static str { match self { Inst::Excel(_) => "excel", Inst::Sql(_) => "sql", Inst::Access(_) => "access", Inst::Ajuda(_) => "ajuda", Inst::Cmd(_) => "cmd", Inst::Word(_) => "word", Inst::Ftp(_) => "ftp", Inst::Correio => "correio", Inst::Nuvem(n) => n.tipo, Inst::Ad(_) => "ad", Inst::Term(_) => "terminal", Inst::Nav(_) => "navegador" } } }
static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
impl D<'_> {
    pub fn nova(&mut self, i: Inst, t: &str) -> String { let id = format!("{t}{}", SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)); self.inst.insert(id.clone(), i); id }
    /// Confere que o valor é uma instância aberta do tipo pedido e devolve a chave dela.
    pub fn inst_id(&self, v: &Value, t: &str) -> R<String> { let k = txt(v, "$inst"); if k.is_empty() { return valor::log(format!("informe a instância aberta antes, e não {}", valor::nome_tipo(v))) } match self.inst.get(k) { Some(i) if i.tipo() == t => Ok(k.to_owned()), Some(_) => valor::log("a instância é de outro tipo"), None => Err(valor::Falha { cod: "sessao".into(), msg: "esta instância já foi fechada".into() }) } }
}
/// Propriedades que mudam com o tempo: se a sessão segue aberta, o processo dela e onde está a janela do navegador.
pub fn vivo(d: &D<'_>, v: &mut Value) {
    let i = d.inst.get(txt(v, "$inst")); let on = i.is_some(); let sql = v["$inst"].as_str().is_some_and(|k| k.starts_with("sql")); if sql { v["IsClosed"] = json!(!on) } else { v["IsAlive"] = json!(on) }
    match i { Some(Inst::Cmd(c)) => { v["ProcessId"] = json!(c.pid()) } Some(Inst::Nav(n)) => { for (k, x) in ["X", "Y", "Width", "Height"].iter().zip(n.ret) { v[format!("DisplayRectangle{k}")] = json!(x) } v["HtmlDialogs"] = json!(n.avisos) } _ => {} }
}
/// Cadeia de conexão sem a senha, como o original mostra.
pub fn sem_senha(c: &str) -> String { c.split(';').filter(|p| !p.trim().is_empty() && !matches!(p.split('=').next().unwrap_or("").trim().to_lowercase().as_str(), "pwd" | "password" | "senha" | "accesstoken")).collect::<Vec<_>>().join(";") }
pub fn fecha_tudo(d: &mut D<'_>) { d.inst.clear() }
/// Senha digitada na ação: cifrada pela conta do Windows, só abre nesta máquina.
pub fn fecha_senha(s: &str) -> anyhow::Result<Value> { Ok(json!({"cofre": B64.encode(crate::odbc::cofre(s.as_bytes(), true).map_err(|e| anyhow::anyhow!("{e}"))?)})) }
pub fn abre_senha(c: &str) -> R<String> { let e = |m: String| Falha { cod: "cripto".into(), msg: m }; let b = B64.decode(c).map_err(|_| e("a senha guardada está danificada".into()))?; let b = crate::odbc::cofre(&b, false).map_err(|_| e("a senha foi guardada em outra conta ou máquina. Digite de novo".into()))?; String::from_utf8(b).map_err(|_| e("a senha guardada está danificada".into())) }
/// Ações que não são só de dados nem de arquivo.
pub fn acao(d: &mut D<'_>, t: &str, a: &Value, p: &Value) -> R<dados::Fez> { alvos::tenta(d, t, a, p, acao_uma) }
fn acao_uma(d: &mut D<'_>, t: &str, a: &Value, p: &Value) -> R<dados::Fez> {
    if t.starts_with("xl_") { return excel::faz(d, t, p) } if t.starts_with("word_") { return word::faz(d, t, p) }
    if exige(a) { if !d.e.n.autorizado { return f("falhou", "esta ação alcança outro endereço ou mexe no computador, e o fluxo não foi autorizado (ou mudou depois da autorização)") } if d.e.n.c.headless && p["cadeia"].is_string() && t.starts_with("sql_") && !local(d, &valor::texto(&p["cadeia"])) { return f("conexao", "em modo de teste e pelo Claude, só abro banco em arquivo da pasta do fluxo") } }
    if t.starts_with("nv:") { return modulos::da_nuvem(d, t, p) } if cat::acao(t).is_some_and(|x| x["pc"] == true) { if !pc::real(d) { return Ok(pc::simula(d, t)) } if t.starts_with("mod:") { return modulos::roda(d, t, p) } if let Some(x) = pc::faz(d, t, p)? { return Ok(x) } }
    if t.starts_with("wq_") { if let Some(x) = crate::fluxos::trabalho::faz(d, t, p)? { return Ok(x) } } if t.starts_with("nav_") || t == "espera_pagina" { return nav::faz(d, t, p) } if t.starts_with("ad_") { return ad::faz(d, t, p) } if t.starts_with("term_") { return term::faz(d, t, p) } if ["aws_", "az_", "ex_", "cofre_", "gg_", "ibm_", "ms_"].iter().any(|x| t.starts_with(x)) { return nuvem::faz(d, t, p) } if t.starts_with("mail_") || t.starts_with("ol_") { return mail::faz(d, t, p) } if t.starts_with("ftp_") { return ftp::faz(d, t, p) }
    if let Some(x) = mais::faz(d, t, a, p)? { return Ok(x) }
    f("falhou", format!("a ação '{t}' não está disponível"))
}
/// A cadeia ODBC só aponta para um arquivo que o fluxo alcança, sem servidor.
fn local(d: &D<'_>, s: &str) -> bool { let mut ok = false; for x in s.split(';') { let Some((k, v)) = x.split_once('=') else { continue }; match k.trim().to_lowercase().as_str() { "dbq" | "database" => { if disco::cam(&d.e.n.cam, &json!(v.trim())).is_err() { return false } ok = true } "server" | "dsn" | "filedsn" | "host" | "address" | "addr" => return false, _ => {} } } ok }
/// Alcança a rede ou mexe no computador: pede a autorização da pessoa.
pub fn exige(a: &Value) -> bool { txt(a, "tipo") == "sql_executa" && txt(&a["params"], "modo") == "cadeia" || txt(a, "tipo").starts_with("mod:") || txt(a, "tipo").starts_with("se_mod:") || cat::acao(txt(a, "tipo")).is_some_and(|x| x["pc"] == true || x["rede"] == true) }
pub fn condicao(d: &mut D<'_>, t: &str, p: &Value) -> R<bool> { if t == "se_pagina" { return nav::condicao(d, p) } if cat::acao(t).is_some_and(|x| x["pc"] == true) { if !d.e.n.autorizado { return f("falhou", "esta condição olha o computador, e o fluxo não foi autorizado (ou mudou depois da autorização)") } if !pc::real(d) { pc::simula(d, t); return Ok(false) } if let Some(x) = pc::condicao(d, t, p)? { return Ok(x) } } f("falhou", format!("a condição '{t}' não está disponível")) }
pub fn sensiveis(d: &Value) -> Vec<String> { let mut o = vec![]; for s in d["desk"]["subs"].as_array().into_iter().flatten() { for (i, a) in s["acoes"].as_array().into_iter().flatten().enumerate() { if a["desligada"] != true && exige(a) { o.push(format!("{} ({}, linha {})", cat::acao(txt(a, "tipo")).map_or("Ação de um módulo que não está aqui", |x| txt(x, "nome")), txt(s, "nome"), i + 1)) } } } o }
