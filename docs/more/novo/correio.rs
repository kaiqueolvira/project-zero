//! Correio: IMAP, POP3 e SMTP escritos direto sobre TCP e TLS (o TLS é o do Windows, pela crate native-tls).
//! Só conecta aos servidores que a pessoa cadastrou. Sem cifra, só com este computador.
use crate::base::*;
use anyhow::{anyhow, bail, Context, Result};
use std::{io::{BufRead, BufReader, Read, Write}, net::{TcpStream, ToSocketAddrs}, time::Duration};

pub enum Fio { Tcp(TcpStream), Tls(Box<native_tls::TlsStream<TcpStream>>) }
impl Read for Fio { fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> { match self { Fio::Tcp(x) => x.read(b), Fio::Tls(x) => x.read(b) } } }
impl Write for Fio { fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { match self { Fio::Tcp(x) => x.write(b), Fio::Tls(x) => x.write(b) } } fn flush(&mut self) -> std::io::Result<()> { match self { Fio::Tcp(x) => x.flush(), Fio::Tls(x) => x.flush() } } }
/// Endereço de um servidor e o tipo de proteção: `tls`, `starttls` ou `nada`.
pub struct Onde { pub host: String, pub porta: u16, pub seg: String }
pub struct Linha { fio: Option<BufReader<Fio>>, host: String, n: u32 }
/// Maior resposta aceita de uma vez: protege a memória de um servidor malicioso.
const TETO: usize = 60 << 20;

fn sem_controle(t: &str) -> Result<&str> { if t.chars().any(|c| c.is_control()) { bail!("há caracteres inválidos no endereço, no usuário ou na senha") } Ok(t) }
impl Linha {
    pub fn abrir(o: &Onde) -> Result<Linha> {
        let host = sem_controle(o.host.trim())?; if host.is_empty() { bail!("faltou o servidor") }
        let l: Vec<_> = (host, o.porta).to_socket_addrs().with_context(|| format!("não achei o servidor {host}"))?.collect();
        if o.seg == "nada" && !l.iter().all(|a| a.ip().is_loopback()) { bail!("sem cifra a senha iria aberta pela rede: escolha TLS ou STARTTLS") }
        let mut erro = None; let mut t = None; for a in &l { match TcpStream::connect_timeout(a, Duration::from_secs(12)) { Ok(x) => { t = Some(x); break } Err(e) => erro = Some(e) } }
        let t = t.ok_or_else(|| anyhow!("{host} não respondeu: {}", erro.map(|e| e.to_string()).unwrap_or_default()))?; t.set_read_timeout(Some(Duration::from_secs(40)))?; t.set_write_timeout(Some(Duration::from_secs(40)))?; let _ = t.set_nodelay(true);
        let f = if o.seg == "tls" { cifrar(t, host)? } else { Fio::Tcp(t) }; Ok(Linha { fio: Some(BufReader::new(f)), host: host.to_owned(), n: 0 })
    }
    /// Passa a conversa para TLS no meio (STARTTLS). Nada que o servidor mandou antes da cifra pode sobrar.
    fn subir(&mut self) -> Result<()> { let b = self.fio.take().context("conexão fechada")?; if !b.buffer().is_empty() { bail!("o servidor mandou dados fora de hora; conexão recusada") } let Fio::Tcp(t) = b.into_inner() else { bail!("a conexão já está cifrada") }; self.fio = Some(BufReader::new(cifrar(t, &self.host)?)); Ok(()) }
    fn b(&mut self) -> Result<&mut BufReader<Fio>> { self.fio.as_mut().context("conexão fechada") }
    pub fn manda(&mut self, b: &[u8]) -> Result<()> { let f = self.b()?.get_mut(); f.write_all(b).and_then(|_| f.flush()).context("a conexão caiu") }
    pub fn linha(&mut self) -> Result<Vec<u8>> { let mut o = vec![]; let n = self.b()?.take(1 << 20).read_until(b'\n', &mut o).map_err(|e| if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) { anyhow!("o servidor demorou demais para responder") } else { anyhow!("a conexão caiu: {e}") })?; if n == 0 { bail!("o servidor fechou a conexão") } while matches!(o.last(), Some(b'\r' | b'\n')) { o.pop(); } Ok(o) }
    fn bytes(&mut self, n: usize) -> Result<Vec<u8>> { if n > TETO { bail!("mensagem grande demais: {} MB", n >> 20) } let mut o = vec![0; n]; self.b()?.read_exact(&mut o).context("a conexão caiu no meio de uma mensagem")?; Ok(o) }
}
fn cifrar(t: TcpStream, host: &str) -> Result<Fio> { let c = native_tls::TlsConnector::builder().min_protocol_version(Some(native_tls::Protocol::Tlsv12)).build()?; Ok(Fio::Tls(Box::new(c.connect(host, t).map_err(|e| anyhow!("não consegui uma conexão segura com {host}: {e}"))?))) }

// ---------- IMAP ----------
/// Nome de pasta em UTF-7 modificado (RFC 3501), como o IMAP guarda.
pub fn utf7(t: &str) -> String { let mut o = String::new(); let mut f: Vec<u16> = vec![]; let fecha = |f: &mut Vec<u16>, o: &mut String| if !f.is_empty() { let b: Vec<u8> = f.drain(..).flat_map(u16::to_be_bytes).collect(); o.push('&'); o.push_str(b64(&b).trim_end_matches('=').replace('/', ",").as_str()); o.push('-') }; for c in t.chars() { if (' '..='~').contains(&c) { fecha(&mut f, &mut o); o.push(c); if c == '&' { o.push('-') } } else { let mut b = [0; 2]; f.extend_from_slice(c.encode_utf16(&mut b)) } } fecha(&mut f, &mut o); o }
pub fn de_utf7(t: &str) -> String { let mut o = String::new(); let mut r = t; while let Some(i) = r.find('&') { o += &r[..i]; r = &r[i + 1..]; let Some(k) = r.find('-') else { o.push('&'); break }; if k == 0 { o.push('&') } else { let mut s = r[..k].replace(',', "/"); while s.len() % 4 != 0 { s.push('=') } match de_b64(&s) { Ok(b) => o += &String::from_utf16_lossy(&b.chunks_exact(2).map(|x| u16::from_be_bytes([x[0], x[1]])).collect::<Vec<_>>()), Err(_) => { o.push('&'); o += &r[..=k] } } } r = &r[k + 1..]; } o + r }
/// Uma resposta: o texto da linha, com cada literal trocado por `\0`, e os literais na ordem.
pub struct Resp { pub t: String, pub l: Vec<Vec<u8>> }
pub struct Pasta { pub nome: String, pub sep: String, pub marcas: Vec<String> }
pub struct Imap { l: Linha, pub cap: String }
#[derive(Debug, Default, Clone)]
pub struct Item { pub uid: u32, pub marcas: Vec<String>, pub corpo: Option<Vec<u8>>, pub tam: usize }
fn aspas(t: &str) -> String { format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\"")) }
impl Imap {
    pub fn entrar(o: &Onde, usuario: &str, senha: &str) -> Result<Imap> {
        let mut i = Imap { l: Linha::abrir(o)?, cap: String::new() }; let r = i.resposta()?; if !r.t.to_uppercase().starts_with("* OK") { bail!("o servidor recusou a conexão: {}", r.t) }
        i.capacidade()?; if o.seg == "starttls" { if !i.tem("STARTTLS") { bail!("o servidor não aceita STARTTLS; tente TLS") } i.cmd("STARTTLS")?; i.l.subir()?; i.capacidade()?; }
        sem_controle(usuario)?; sem_controle(senha)?; let r = if i.tem("AUTH=PLAIN") { let c = b64(format!("\0{usuario}\0{senha}").as_bytes()); i.l.n += 1; let n = i.l.n; i.l.manda(format!("a{n} AUTHENTICATE PLAIN\r\n").as_bytes())?; i.fim(n, Some(&c)) } else { if !usuario.is_ascii() || !senha.is_ascii() { bail!("este servidor não aceita acento no usuário ou na senha") } i.cmd(&format!("LOGIN {} {}", aspas(usuario), aspas(senha))) };
        r.map_err(|e| anyhow!("usuário ou senha recusados pelo servidor. Gmail e outros pedem uma senha de aplicativo. ({e})"))?; i.capacidade()?; Ok(i)
    }
    pub fn tem(&self, c: &str) -> bool { self.cap.split_whitespace().any(|x| x.eq_ignore_ascii_case(c)) }
    fn capacidade(&mut self) -> Result<()> { let r = self.cmd("CAPABILITY")?; self.cap = r.iter().filter_map(|x| x.t.strip_prefix("* CAPABILITY ")).collect::<Vec<_>>().join(" "); Ok(()) }
    fn resposta(&mut self) -> Result<Resp> { let mut t = String::new(); let mut l = vec![]; let mut soma = 0; loop { let b = self.l.linha()?; let s = String::from_utf8_lossy(&b); match s.strip_suffix('}').and_then(|x| x.rsplit_once('{')).and_then(|(a, n)| Some((a.to_owned(), n.trim_end_matches('+').parse::<usize>().ok()?))) { Some((a, n)) => { soma += n; if soma > TETO { bail!("resposta grande demais") } t += &a; t.push('\0'); l.push(self.l.bytes(n)?) } None => { t += &s; return Ok(Resp { t, l }) } } } }
    fn fim(&mut self, n: u32, extra: Option<&str>) -> Result<Vec<Resp>> { let m = format!("a{n} "); let mut o = vec![]; let mut extra = extra; loop { let r = self.resposta()?; if r.t.starts_with('+') { self.l.manda(format!("{}\r\n", extra.take().unwrap_or("*")).as_bytes())?; continue } if let Some(f) = r.t.strip_prefix(&m) { let f = f.to_owned(); if !f.to_uppercase().starts_with("OK") { bail!("{}", f.split_once(' ').map_or(f.as_str(), |x| x.1)) } o.push(r); return Ok(o) } o.push(r); } }
    pub fn cmd(&mut self, c: &str) -> Result<Vec<Resp>> { self.l.n += 1; let n = self.l.n; self.l.manda(format!("a{n} {c}\r\n").as_bytes())?; self.fim(n, None) }
    pub fn pastas(&mut self) -> Result<Vec<Pasta>> { Ok(self.cmd("LIST \"\" \"*\"")?.iter().filter_map(ler_list).filter(|p| !p.marcas.iter().any(|m| m.eq_ignore_ascii_case("\\Noselect"))).collect()) }
    /// Abre a pasta. Devolve (UIDVALIDITY, quantas mensagens).
    pub fn abrir(&mut self, p: &str) -> Result<(u32, u32)> { let r = self.cmd(&format!("SELECT {}", aspas(&utf7(p))))?; let val = r.iter().find_map(|x| Some(x.t.split_once("[UIDVALIDITY ")?.1.split(']').next()?.parse().ok()?)).unwrap_or(0); let q = r.iter().find_map(|x| x.t.strip_prefix("* ")?.strip_suffix(" EXISTS")?.parse().ok()).unwrap_or(0); Ok((val, q)) }
    pub fn uids(&mut self, busca: &str) -> Result<Vec<u32>> { let mut o: Vec<u32> = self.cmd(&format!("UID SEARCH {busca}"))?.iter().filter_map(|x| x.t.strip_prefix("* SEARCH")).flat_map(|x| x.split_whitespace().filter_map(|n| n.parse().ok()).collect::<Vec<_>>()).collect(); o.sort_unstable(); o.dedup(); Ok(o) }
    pub fn marcas(&mut self, faixa: &str) -> Result<Vec<Item>> { Ok(self.cmd(&format!("UID FETCH {faixa} (UID FLAGS RFC822.SIZE)"))?.iter().filter_map(ler_fetch).collect()) }
    pub fn baixar(&mut self, uid: u32) -> Result<Option<Item>> { Ok(self.cmd(&format!("UID FETCH {uid} (UID FLAGS BODY.PEEK[])"))?.iter().filter_map(ler_fetch).find(|x| x.uid == uid && x.corpo.is_some())) }
    pub fn marcar(&mut self, uid: u32, marca: &str, por: bool) -> Result<()> { self.cmd(&format!("UID STORE {uid} {}FLAGS.SILENT ({marca})", if por { '+' } else { '-' })).map(|_| ()) }
    pub fn apagar(&mut self, uid: u32) -> Result<()> { self.marcar(uid, "\\Deleted", true)?; if self.tem("UIDPLUS") { self.cmd(&format!("UID EXPUNGE {uid}"))?; } else { self.cmd("EXPUNGE")?; } Ok(()) }
    /// Move e devolve o número novo, quando o servidor conta.
    pub fn mover(&mut self, uid: u32, p: &str) -> Result<Option<u32>> { let d = aspas(&utf7(p)); let r = if self.tem("MOVE") { self.cmd(&format!("UID MOVE {uid} {d}"))? } else { let r = self.cmd(&format!("UID COPY {uid} {d}"))?; self.apagar(uid)?; r }; Ok(r.iter().find_map(|x| x.t.split_once("[COPYUID ")?.1.split(']').next()?.split_whitespace().nth(2)?.parse().ok())) }
    pub fn criar(&mut self, p: &str) -> Result<()> { self.cmd(&format!("CREATE {}", aspas(&utf7(p)))).map(|_| ()) }
    pub fn guardar(&mut self, p: &str, marcas: &str, b: &[u8]) -> Result<Option<u32>> { self.l.n += 1; let n = self.l.n; self.l.manda(format!("a{n} APPEND {} ({marcas}) {{{}}}\r\n", aspas(&utf7(p)), b.len()).as_bytes())?; let r = self.resposta()?; if !r.t.starts_with('+') { bail!("o servidor não aceitou guardar a cópia: {}", r.t) } self.l.manda(b)?; self.l.manda(b"\r\n")?; Ok(self.fim(n, None)?.iter().find_map(|x| x.t.split_once("[APPENDUID ")?.1.split(']').next()?.split_whitespace().nth(1)?.parse().ok())) }
    pub fn sair(mut self) { let _ = self.cmd("LOGOUT"); }
}
fn ler_list(r: &Resp) -> Option<Pasta> { let t = r.t.strip_prefix("* LIST (")?; let (m, t) = t.split_once(") ")?; let (sep, nome) = if let Some(x) = t.strip_prefix('"') { let i = if x.starts_with('\\') { 2 } else { 1 }; (x.get(..i)?.trim_start_matches('\\').to_owned(), x.get(i + 2..)?) } else { (String::new(), t.split_once(' ')?.1) }; let nome = if nome.trim() == "\0" { String::from_utf8_lossy(r.l.first()?).into_owned() } else if let Some(x) = nome.trim().strip_prefix('"') { x.strip_suffix('"')?.replace("\\\"", "\"").replace("\\\\", "\\") } else { nome.trim().to_owned() }; Some(Pasta { nome: de_utf7(&nome), sep, marcas: m.split_whitespace().map(Into::into).collect() }) }
fn ler_fetch(r: &Resp) -> Option<Item> { let t = r.t.strip_prefix("* ")?; let (_, t) = t.split_once(" FETCH (")?; let n = |k: &str| t.split_once(k).and_then(|x| x.1.split(|c: char| !c.is_ascii_digit()).next()?.parse::<usize>().ok()); Some(Item { uid: n("UID ")? as u32, tam: n("RFC822.SIZE ").unwrap_or(0), marcas: t.split_once("FLAGS (").and_then(|x| x.1.split_once(')')).map(|x| x.0.split_whitespace().map(Into::into).collect()).unwrap_or_default(), corpo: r.l.first().cloned() }) }

// ---------- POP3 ----------
pub struct Pop { l: Linha }
impl Pop {
    pub fn entrar(o: &Onde, usuario: &str, senha: &str) -> Result<Pop> { let mut p = Pop { l: Linha::abrir(o)? }; p.ok()?; if o.seg == "starttls" { p.cmd("STLS")?; p.l.subir()?; } p.cmd(&format!("USER {}", sem_controle(usuario)?))?; p.cmd(&format!("PASS {}", sem_controle(senha)?)).map_err(|e| anyhow!("usuário ou senha recusados pelo servidor ({e})"))?; Ok(p) }
    fn ok(&mut self) -> Result<String> { let t = String::from_utf8_lossy(&self.l.linha()?).into_owned(); if t.starts_with("+OK") { Ok(t) } else { bail!("{}", t.trim_start_matches("-ERR").trim()) } }
    fn cmd(&mut self, c: &str) -> Result<String> { self.l.manda(format!("{c}\r\n").as_bytes())?; self.ok() }
    fn varias(&mut self) -> Result<Vec<u8>> { let mut o = vec![]; loop { let l = self.l.linha()?; if l == b"." { return Ok(o) } o.extend_from_slice(l.strip_prefix(b".").filter(|_| l.starts_with(b"..")).unwrap_or(&l)); o.extend_from_slice(b"\r\n"); if o.len() > TETO { bail!("mensagem grande demais") } } }
    /// (número na caixa, identificador que não muda)
    pub fn lista(&mut self) -> Result<Vec<(u32, String)>> { self.cmd("UIDL")?; Ok(String::from_utf8_lossy(&self.varias()?).lines().filter_map(|l| { let (n, i) = l.trim().split_once(' ')?; Some((n.parse().ok()?, i.to_owned())) }).collect()) }
    pub fn baixar(&mut self, n: u32) -> Result<Vec<u8>> { self.cmd(&format!("RETR {n}"))?; self.varias() }
    pub fn apagar(&mut self, n: u32) -> Result<()> { self.cmd(&format!("DELE {n}")).map(|_| ()) }
    pub fn sair(mut self) -> Result<()> { self.cmd("QUIT").map(|_| ()) }
}

// ---------- SMTP ----------
pub struct Smtp { l: Linha, ext: Vec<String> }
impl Smtp {
    pub fn entrar(o: &Onde, usuario: &str, senha: &str) -> Result<Smtp> {
        let mut s = Smtp { l: Linha::abrir(o)?, ext: vec![] }; s.le(2)?; s.ola()?; if o.seg == "starttls" { if !s.tem("STARTTLS") { bail!("o servidor de saída não aceita STARTTLS; tente TLS") } s.cmd("STARTTLS", 2)?; s.l.subir()?; s.ola()?; }
        if !usuario.is_empty() { let mec = s.ext.iter().find(|x| x.to_uppercase().starts_with("AUTH")).map(|x| x.to_uppercase()).unwrap_or_default(); let e = |r: Result<String>| r.map_err(|e| anyhow!("o servidor de saída recusou o usuário ou a senha ({e})")); if mec.contains("PLAIN") { e(s.cmd(&format!("AUTH PLAIN {}", b64(format!("\0{}\0{}", sem_controle(usuario)?, sem_controle(senha)?).as_bytes())), 2))?; } else if mec.contains("LOGIN") { s.cmd("AUTH LOGIN", 3)?; s.cmd(&b64(usuario.as_bytes()), 3)?; e(s.cmd(&b64(senha.as_bytes()), 2))?; } else { bail!("o servidor de saída não oferece uma forma de entrada conhecida") } }
        Ok(s)
    }
    fn ola(&mut self) -> Result<()> { let r = self.cmd("EHLO [127.0.0.1]", 2)?; self.ext = r.lines().skip(1).map(|l| l.get(4..).unwrap_or("").to_owned()).collect(); Ok(()) }
    pub fn tem(&self, c: &str) -> bool { self.ext.iter().any(|x| x.split_whitespace().next().is_some_and(|y| y.eq_ignore_ascii_case(c))) }
    fn le(&mut self, quer: u8) -> Result<String> { let mut o = String::new(); loop { let l = String::from_utf8_lossy(&self.l.linha()?).into_owned(); o += &l; o.push('\n'); if o.len() > 1 << 18 { bail!("resposta grande demais") } if l.as_bytes().get(3) != Some(&b'-') { break } } if o.as_bytes().first().is_some_and(|b| b.wrapping_sub(b'0') == quer) { Ok(o) } else { bail!("{}", o.trim()) } }
    fn cmd(&mut self, c: &str, quer: u8) -> Result<String> { self.l.manda(format!("{c}\r\n").as_bytes())?; self.le(quer) }
    /// Entrega a mensagem. Volta com os endereços recusados; se todos forem, é erro.
    pub fn enviar(&mut self, de: &str, para: &[String], b: &[u8], avisar_entrega: bool) -> Result<Vec<String>> {
        let bom = |e: &str| -> Result<()> { if e.contains('@') && e.is_ascii() && !e.chars().any(|c| c.is_control() || c.is_whitespace() || "<>".contains(c)) { Ok(()) } else { bail!("endereço inválido: {e}") } }; bom(de)?; for p in para { bom(p)?; } if para.is_empty() { bail!("faltou o destinatário") }
        let dsn = avisar_entrega && self.tem("DSN"); self.cmd(&format!("MAIL FROM:<{de}>{}", if dsn { " RET=HDRS" } else { "" }), 2)?; let mut fora = vec![]; let mut ult = String::new(); for p in para { if let Err(e) = self.cmd(&format!("RCPT TO:<{p}>{}", if dsn { " NOTIFY=SUCCESS,FAILURE,DELAY" } else { "" }), 2) { ult = e.to_string(); fora.push(p.clone()) } } if fora.len() == para.len() { let _ = self.cmd("RSET", 2); bail!("nenhum destinatário aceito: {ult}") }
        self.cmd("DATA", 3)?; self.l.manda(&pontos(b))?; self.cmd(".", 2)?; Ok(fora)
    }
    pub fn sair(mut self) { let _ = self.cmd("QUIT", 2); }
}
/// Corpo do DATA: linhas em CRLF e o ponto do começo dobrado.
fn pontos(b: &[u8]) -> Vec<u8> { let mut o = Vec::with_capacity(b.len() + 64); for l in b.split(|x| *x == b'\n') { let l = l.strip_suffix(b"\r").unwrap_or(l); if l.starts_with(b".") { o.push(b'.') } o.extend_from_slice(l); o.extend_from_slice(b"\r\n"); } if b.ends_with(b"\n") { o.truncate(o.len() - 2) } o }

// ---------- senha no cofre do Windows ----------
/// Guarda a senha no Gerenciador de Credenciais do Windows. Nos testes (`SO_COFRE`), num arquivo da pasta do teste.
pub fn senha_gravar(alvo: &str, usuario: &str, senha: &str) -> Result<()> {
    if let Some(a) = de_teste(alvo) { return Ok(std::fs::write(a, senha)?) } use windows::{core::PWSTR, Win32::Security::Credentials::*}; let mut n: Vec<u16> = alvo.encode_utf16().chain([0]).collect(); let mut u: Vec<u16> = usuario.encode_utf16().chain([0]).collect(); let mut b = senha.as_bytes().to_vec();
    let c = CREDENTIALW { Type: CRED_TYPE_GENERIC, TargetName: PWSTR(n.as_mut_ptr()), UserName: PWSTR(u.as_mut_ptr()), CredentialBlob: b.as_mut_ptr(), CredentialBlobSize: b.len() as u32, Persist: CRED_PERSIST_LOCAL_MACHINE, ..Default::default() };
    // SAFETY: os ponteiros valem até o fim da chamada, e os textos terminam em zero.
    unsafe { CredWriteW(&c, 0) }.context("o Windows não guardou a senha")
}
pub fn senha_ler(alvo: &str) -> Result<String> {
    if let Some(a) = de_teste(alvo) { return std::fs::read_to_string(a).context("falta a senha desta conta") } use windows::{core::PCWSTR, Win32::Security::Credentials::*}; let n: Vec<u16> = alvo.encode_utf16().chain([0]).collect(); let mut p = std::ptr::null_mut();
    // SAFETY: o Windows devolve um bloco válido ou erro; ele é copiado antes de ser solto.
    unsafe { CredReadW(PCWSTR(n.as_ptr()), CRED_TYPE_GENERIC, None, &mut p).context("falta a senha desta conta")?; let c = &*p; let o = String::from_utf8_lossy(std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize)).into_owned(); CredFree(p as _); Ok(o) }
}
pub fn senha_apagar(alvo: &str) { if let Some(a) = de_teste(alvo) { let _ = std::fs::remove_file(a); return } use windows::{core::PCWSTR, Win32::Security::Credentials::*}; let n: Vec<u16> = alvo.encode_utf16().chain([0]).collect(); let _ = unsafe { CredDeleteW(PCWSTR(n.as_ptr()), CRED_TYPE_GENERIC, None) }; }
fn de_teste(alvo: &str) -> Option<std::path::PathBuf> { let d = std::path::PathBuf::from(std::env::var_os("SO_COFRE")?); std::fs::create_dir_all(&d).ok()?; Some(d.join(alvo.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect::<String>())) }

#[cfg(test)]
mod testes { use super::*;
    #[test] fn nomes_de_pasta() { for t in ["Entrada", "Itens Excluídos", "A & B", "日本語", "Lixo/é"] { assert_eq!(de_utf7(&utf7(t)), t) } assert_eq!(utf7("Itens Excluídos"), "Itens Exclu&AO0-dos"); assert_eq!(utf7("A & B"), "A &- B") }
    #[test] fn respostas() { let p = ler_list(&Resp { t: "* LIST (\\HasNoChildren \\Sent) \"/\" \"Exclu&AO0-dos \\\"x\\\"\"".into(), l: vec![] }).unwrap(); assert_eq!((p.nome.as_str(), p.sep.as_str()), ("Excluídos \"x\"", "/")); assert_eq!(p.marcas[1], "\\Sent"); let p = ler_list(&Resp { t: "* LIST () NIL INBOX".into(), l: vec![] }).unwrap(); assert_eq!(p.nome, "INBOX");
        let f = ler_fetch(&Resp { t: "* 3 FETCH (UID 77 FLAGS (\\Seen \\Flagged) BODY[] \0)".into(), l: vec![b"oi".to_vec()] }).unwrap(); assert_eq!((f.uid, f.marcas.len(), f.corpo.unwrap()), (77, 2, b"oi".to_vec())) }
    #[test] fn ponto_dobrado() { assert_eq!(pontos(b"a\n.b\r\n..c\n"), b"a\r\n..b\r\n...c\r\n") }
    #[test] fn sem_cifra_so_aqui() { let e = Linha::abrir(&Onde { host: "192.0.2.1".into(), porta: 25, seg: "nada".into() }).err().unwrap(); assert!(e.to_string().contains("aberta")) }
}
