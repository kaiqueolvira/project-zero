//! Conversa por linhas com servidores (FTP, e-mail, diretório, terminal). O TLS é o do Windows, com os certificados em que ele confia.
use super::valor::{Falha, R};
use std::{io::{Read, Write}, net::{TcpStream, ToSocketAddrs}, time::Duration};
pub fn er(m: impl std::fmt::Display) -> Falha { Falha { cod: "conexao".into(), msg: m.to_string() } }
enum Canal { Claro(TcpStream), Tls(Box<native_tls::TlsStream<TcpStream>>) }
pub struct Fio { c: Option<Canal>, buf: Vec<u8>, pub host: String, pub aceita: bool }
/// Em teste e pelo Claude só este computador.
pub fn pode(headless: bool, host: &str) -> R<()> { if host.is_empty() || host.chars().any(|c| c.is_control() || c.is_whitespace() || c == '/') { return Err(er("endereço do servidor inválido")) } if headless && !["127.0.0.1", "localhost", "::1"].contains(&host) { return Err(er(format!("em modo de teste só falo com este computador, não com {host}"))) } Ok(()) }
/// Texto que vai numa linha de comando do protocolo: quebra de linha viraria outro comando.
pub fn limpo(s: &str) -> R<&str> { if s.chars().any(|c| matches!(c, '\r' | '\n' | '\0')) { Err(er("o texto não pode ter quebra de linha")) } else { Ok(s) } }
impl Fio {
    pub fn liga(host: &str, porta: u16, tls: bool, aceita: bool, seg: f64) -> R<Fio> {
        let t = Duration::from_secs_f64(seg.clamp(1.0, 600.0)); let l: Vec<_> = (host, porta).to_socket_addrs().map_err(|_| er(format!("não achei o servidor {host}")))?.collect(); let mut u = None; let mut e = String::new(); for a in &l { match TcpStream::connect_timeout(a, t.min(Duration::from_secs(20))) { Ok(x) => { u = Some(x); break } Err(x) => e = x.to_string() } }
        let s = u.ok_or_else(|| er(format!("{host}:{porta} não respondeu: {e}")))?; let _ = s.set_read_timeout(Some(t)); let _ = s.set_write_timeout(Some(t)); let _ = s.set_nodelay(true); let mut f = Fio { c: Some(Canal::Claro(s)), buf: vec![], host: host.into(), aceita }; if tls { f.sobe()? } Ok(f)
    }
    /// Passa a conversa para TLS. Nada recebido antes da cifra pode sobrar.
    pub fn sobe(&mut self) -> R<()> { if !self.buf.is_empty() { return Err(er("o servidor mandou dados fora de hora; conexão recusada")) } let Some(Canal::Claro(s)) = self.c.take() else { return Err(er("a conexão já está cifrada ou caiu")) }; let k = native_tls::TlsConnector::builder().danger_accept_invalid_certs(self.aceita).danger_accept_invalid_hostnames(self.aceita).build().map_err(er)?; self.c = Some(Canal::Tls(Box::new(k.connect(&self.host, s).map_err(|e| er(format!("não consegui a conexão segura com {}: {e}", self.host)))?))); Ok(()) }
    pub fn cifrado(&self) -> bool { matches!(self.c, Some(Canal::Tls(_))) }
    pub fn prazo(&self, seg: f64) { let t = Some(Duration::from_secs_f64(seg.clamp(0.05, 600.0))); let _ = match &self.c { Some(Canal::Claro(s)) => s.set_read_timeout(t), Some(Canal::Tls(s)) => s.get_ref().set_read_timeout(t), None => Ok(()) }; }
    pub fn local(&self) -> R<std::net::SocketAddr> { match &self.c { Some(Canal::Claro(s)) => s.local_addr(), Some(Canal::Tls(s)) => s.get_ref().local_addr(), None => return Err(er("conexão fechada")) }.map_err(er) }
    pub fn de(s: TcpStream, host: &str, aceita: bool) -> Fio { Fio { c: Some(Canal::Claro(s)), buf: vec![], host: host.into(), aceita } }
    pub fn manda(&mut self, b: &[u8]) -> R<()> { let r = match self.c.as_mut() { Some(Canal::Claro(s)) => s.write_all(b).and_then(|_| s.flush()), Some(Canal::Tls(s)) => s.write_all(b).and_then(|_| s.flush()), None => return Err(er("conexão fechada")) }; r.map_err(|e| er(format!("a conexão caiu: {e}"))) }
    /// Lê o que chegar; `false` no fim da conversa.
    pub fn enche(&mut self) -> R<bool> { let mut b = [0u8; 16384]; let r = match self.c.as_mut() { Some(Canal::Claro(s)) => s.read(&mut b), Some(Canal::Tls(s)) => s.read(&mut b), None => return Ok(false) }; match r { Ok(n) => { self.buf.extend_from_slice(&b[..n]); Ok(n > 0) } Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => Err(Falha { cod: "tempo".into(), msg: "o servidor demorou demais para responder".into() }), Err(e) if matches!(e.kind(), std::io::ErrorKind::UnexpectedEof | std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted) => Ok(false), Err(e) => Err(er(format!("a conexão caiu: {e}"))) } }
    pub fn linha(&mut self) -> R<String> { let mut v = 0; loop { if let Some(i) = self.buf[v..].iter().position(|b| *b == b'\n') { let l: Vec<u8> = self.buf.drain(..=v + i).collect(); return Ok(String::from_utf8_lossy(&l).trim_end_matches(['\r', '\n']).to_owned()) } v = self.buf.len(); if v > 1 << 20 { return Err(er("o servidor mandou uma linha longa demais")) } if !self.enche()? { return Err(er("o servidor fechou a conexão")) } } }
    pub fn n(&mut self, n: usize) -> R<Vec<u8>> { if n > 1 << 30 { return Err(er("o conteúdo passa de 1 GB")) } while self.buf.len() < n { if !self.enche()? { return Err(er("o servidor fechou a conexão")) } } Ok(self.buf.drain(..n).collect()) }
    pub fn tudo(&mut self) -> R<Vec<u8>> { while self.enche()? { if self.buf.len() > 1 << 30 { return Err(er("o arquivo passa de 1 GB")) } } Ok(std::mem::take(&mut self.buf)) }
    /// O que chegou desde a última leitura; `None` quando a conversa acabou.
    pub fn bruto(&mut self) -> R<Option<Vec<u8>>> { if self.buf.is_empty() && !self.enche()? { return Ok(None) } Ok(Some(std::mem::take(&mut self.buf))) }
    pub fn fecha(mut self) { if let Some(Canal::Tls(s)) = self.c.as_mut() { let _ = s.shutdown(); } }
}
