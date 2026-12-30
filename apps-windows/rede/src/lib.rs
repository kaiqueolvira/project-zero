//! Baixa um endereço por HTTPS usando o WinHTTP que já vem no Windows.
//!
//! Só o Clima e as Notícias dependem desta crate. Regras: só HTTPS (também nos desvios), sem
//! cookies, sem senha automática, sem identificação (User-Agent genérico), com limite de tamanho
//! e de tempo. Com `APPS_TESTE` ligado nada vai para a internet: as respostas saem da pasta
//! `REDE_TESTE_PASTA` (arquivo `mapa.txt`, linhas `começo do endereço<TAB>arquivo`).

use std::ffi::c_void;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

type H = *mut c_void;

#[link(name = "winhttp", kind = "raw-dylib")]
unsafe extern "system" {
    fn WinHttpOpen(agente: *const u16, acesso: u32, proxy: *const u16, desvio: *const u16, opcoes: u32) -> H;
    fn WinHttpConnect(sessao: H, servidor: *const u16, porta: u16, reservado: u32) -> H;
    fn WinHttpOpenRequest(con: H, verbo: *const u16, caminho: *const u16, versao: *const u16, origem: *const u16, aceita: *const *const u16, opcoes: u32) -> H;
    fn WinHttpSetOption(h: H, opcao: u32, valor: *const c_void, tam: u32) -> i32;
    fn WinHttpSetTimeouts(h: H, nome: i32, conexao: i32, envio: i32, resposta: i32) -> i32;
    fn WinHttpSendRequest(h: H, cab: *const u16, tam_cab: u32, dados: *const c_void, tam: u32, total: u32, ctx: usize) -> i32;
    fn WinHttpReceiveResponse(h: H, reservado: *mut c_void) -> i32;
    fn WinHttpQueryHeaders(h: H, qual: u32, nome: *const u16, buf: *mut c_void, tam: *mut u32, indice: *mut u32) -> i32;
    fn WinHttpReadData(h: H, buf: *mut c_void, tam: u32, lido: *mut u32) -> i32;
    fn WinHttpCloseHandle(h: H) -> i32;
}

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn GetLastError() -> u32;
}

/// Genérico de propósito: não diz qual é o app, a pessoa nem o computador.
const AGENTE: &str = "Mozilla/5.0";

#[derive(Debug, Clone, PartialEq)]
pub enum Erro {
    /// O endereço não é `https://servidor/...`.
    Endereco,
    /// Sem internet, nome não encontrado ou servidor que não atende.
    SemConexao,
    Demorou,
    /// Certificado recusado ou desvio para um endereço sem HTTPS.
    Seguranca,
    /// Resposta diferente de 200.
    Codigo(u32),
    GrandeDemais,
    Cancelado,
    Outro(u32),
}

impl std::fmt::Display for Erro {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Erro::Endereco => write!(f, "O endereço precisa começar com https://"),
            Erro::SemConexao => write!(f, "Sem conexão com o servidor. Confira a internet."),
            Erro::Demorou => write!(f, "O servidor demorou demais para responder."),
            Erro::Seguranca => write!(f, "A conexão segura com o servidor falhou."),
            Erro::Codigo(404 | 410) => write!(f, "O endereço não existe mais no servidor."),
            Erro::Codigo(429) => write!(f, "O servidor pediu para tentar mais tarde."),
            Erro::Codigo(c) => write!(f, "O servidor respondeu com o erro {c}."),
            Erro::GrandeDemais => write!(f, "A resposta é grande demais e foi recusada."),
            Erro::Cancelado => write!(f, "Cancelado."),
            Erro::Outro(c) => write!(f, "Falha de rede ({c})."),
        }
    }
}

impl std::error::Error for Erro {}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Resposta {
    pub corpo: Vec<u8>,
    /// Cabeçalho `Content-Type`, em minúsculas (traz a codificação do texto).
    pub tipo: String,
}

/// Separa `https://servidor[:porta]/caminho`. Recusa usuário e senha no endereço, espaço e
/// caractere de controle; o que vem depois de `#` não é mandado.
fn separar(url: &str) -> Option<(String, u16, String)> {
    let url = url.trim();
    if url.len() > 4096 || url.chars().any(|c| c.is_control() || c.is_whitespace() || c == '\\') {
        return None;
    }
    let ini = url.get(..8)?;
    if !ini.eq_ignore_ascii_case("https://") {
        return None;
    }
    let resto = url[8..].split('#').next()?;
    let corte = resto.find(['/', '?']).unwrap_or(resto.len());
    let (srv, caminho) = resto.split_at(corte);
    let (nome, porta) = match srv.rsplit_once(':') {
        Some((n, p)) => (n, p.parse().ok().filter(|p| *p != 0)?),
        None => (srv, 443),
    };
    let ok = !nome.is_empty() && nome.contains('.') && nome.chars().all(|c| c.is_alphanumeric() || c == '.' || c == '-');
    let caminho = if caminho.starts_with('/') { caminho.to_string() } else { format!("/{caminho}") };
    ok.then(|| (nome.to_string(), porta, caminho))
}

/// `true` se `baixar` aceitaria o endereço.
pub fn endereco_ok(url: &str) -> bool {
    separar(url).is_some()
}

struct Alca(H);
impl Drop for Alca {
    fn drop(&mut self) {
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn largo(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn erro() -> Erro {
    match unsafe { GetLastError() } {
        12002 => Erro::Demorou,
        12007 | 12029 | 12030 => Erro::SemConexao,
        12037 | 12038 | 12044 | 12045 | 12055 | 12057 | 12156 | 12157 | 12169 | 12170 | 12175 | 12179 => Erro::Seguranca,
        c => Erro::Outro(c),
    }
}

fn alca(h: H) -> Result<Alca, Erro> {
    if h.is_null() { Err(erro()) } else { Ok(Alca(h)) }
}

fn certo(r: i32) -> Result<(), Erro> {
    if r == 0 { Err(erro()) } else { Ok(()) }
}

/// Baixa `url` inteiro, até `max` bytes (já descomprimidos) e em até `prazo`. Bloqueia: chame fora
/// da thread da interface. `parar` cancela entre um pedaço e outro.
pub fn baixar(url: &str, aceita: &str, max: usize, prazo: Duration, parar: Option<&AtomicBool>) -> Result<Resposta, Erro> {
    let (servidor, porta, caminho) = separar(url).ok_or(Erro::Endereco)?;
    if std::env::var_os("APPS_TESTE").is_some() {
        let pasta = std::env::var_os("REDE_TESTE_PASTA").ok_or(Erro::SemConexao)?;
        return de_teste(Path::new(&pasta), url, max);
    }
    let inicio = Instant::now();
    let conferir = || {
        if parar.is_some_and(|p| p.load(Ordering::Relaxed)) {
            Err(Erro::Cancelado)
        } else if inicio.elapsed() > prazo {
            Err(Erro::Demorou)
        } else {
            Ok(())
        }
    };
    let ms = prazo.as_millis().clamp(1000, 60_000) as i32;
    let (agente, servidor, caminho) = (largo(AGENTE), largo(&servidor), largo(&caminho));
    let cab = largo(&format!("Accept: {}\r\nAccept-Language: pt-BR,pt;q=0.9\r\n", aceita.replace(['\r', '\n'], "")));
    unsafe {
        // 4 = usa o proxy configurado no Windows, sem perguntar nada.
        let s = alca(WinHttpOpen(agente.as_ptr(), 4, std::ptr::null(), std::ptr::null(), 0))?;
        WinHttpSetTimeouts(s.0, ms, ms, ms, ms);
        let c = alca(WinHttpConnect(s.0, servidor.as_ptr(), porta, 0))?;
        // 0x00800000 = WINHTTP_FLAG_SECURE.
        let p = alca(WinHttpOpenRequest(c.0, std::ptr::null(), caminho.as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 0x0080_0000))?;
        let opcao = |o: u32, v: u32| WinHttpSetOption(p.0, o, (&raw const v).cast(), 4);
        // Sem cookies (1) e sem mandar a senha do Windows (4). Sem isto, não segue.
        certo(opcao(63, 1 | 4))?;
        // Desvio: nunca de HTTPS para HTTP; no máximo 5.
        certo(opcao(88, 1))?;
        opcao(89, 5);
        // Só gzip, aberto pelo próprio WinHTTP: o "deflate" do Open-Meteo ele não sabe abrir.
        opcao(118, 1);
        certo(WinHttpSendRequest(p.0, cab.as_ptr(), u32::MAX, std::ptr::null(), 0, 0, 0))?;
        certo(WinHttpReceiveResponse(p.0, std::ptr::null_mut()))?;
        conferir()?;
        let (mut codigo, mut tam) = (0u32, 4u32);
        // 19 = código da resposta; 0x20000000 = como número.
        certo(WinHttpQueryHeaders(p.0, 19 | 0x2000_0000, std::ptr::null(), (&raw mut codigo).cast(), &mut tam, std::ptr::null_mut()))?;
        if codigo != 200 {
            return Err(Erro::Codigo(codigo));
        }
        let mut tipo = [0u16; 256];
        let mut tam = 510u32;
        let n = if WinHttpQueryHeaders(p.0, 1, std::ptr::null(), tipo.as_mut_ptr().cast(), &mut tam, std::ptr::null_mut()) != 0 { tam as usize / 2 } else { 0 };
        let tipo = String::from_utf16_lossy(&tipo[..n.min(255)]).to_lowercase();
        let mut corpo = Vec::new();
        let mut pedaco = vec![0u8; 32 * 1024];
        loop {
            conferir()?;
            let mut lido = 0u32;
            certo(WinHttpReadData(p.0, pedaco.as_mut_ptr().cast(), pedaco.len() as u32, &mut lido))?;
            if lido == 0 {
                return Ok(Resposta { corpo, tipo });
            }
            if corpo.len() + lido as usize > max {
                return Err(Erro::GrandeDemais);
            }
            corpo.extend_from_slice(&pedaco[..lido as usize]);
        }
    }
}

fn de_teste(pasta: &Path, url: &str, max: usize) -> Result<Resposta, Erro> {
    let mapa = std::fs::read_to_string(pasta.join("mapa.txt")).map_err(|_| Erro::SemConexao)?;
    let arq = mapa.lines().filter_map(|l| l.split_once('\t')).find(|(ini, _)| url.starts_with(ini)).ok_or(Erro::SemConexao)?.1.trim();
    if let Some(c) = arq.strip_prefix("erro ") {
        return Err(Erro::Codigo(c.parse().unwrap_or(500)));
    }
    let corpo = std::fs::read(pasta.join(arq)).map_err(|_| Erro::Codigo(404))?;
    if corpo.len() > max { Err(Erro::GrandeDemais) } else { Ok(Resposta { corpo, tipo: String::new() }) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_https_e_sem_pegadinha() {
        assert_eq!(separar("https://a.com"), Some(("a.com".into(), 443, "/".into())));
        assert_eq!(separar("HTTPS://a.com:8443/x?y=1#z"), Some(("a.com".into(), 8443, "/x?y=1".into())));
        assert_eq!(separar("https://a.com?q=1"), Some(("a.com".into(), 443, "/?q=1".into())));
        for u in ["http://a.com", "ftp://a.com", "https://", "https://localhost/x", "https://u:p@a.com/", "https://a.com/a b",
            "https://a.com\\b", "https://a.com/\r\nX: y", "https://a.com:0/", "https://a.com:x/", "file:///c:/x", "é", ""] {
            assert_eq!(separar(u), None, "{u}");
        }
    }

    #[test]
    fn respostas_de_teste() {
        let d = std::env::temp_dir().join(format!("rede-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("mapa.txt"), "https://a.com/x\tx.txt\nhttps://a.com/e\terro 503\n").unwrap();
        std::fs::write(d.join("x.txt"), "oi").unwrap();
        assert_eq!(de_teste(&d, "https://a.com/x?1", 9).unwrap().corpo, b"oi");
        assert_eq!(de_teste(&d, "https://a.com/x", 1), Err(Erro::GrandeDemais));
        assert_eq!(de_teste(&d, "https://a.com/e", 9), Err(Erro::Codigo(503)));
        assert_eq!(de_teste(&d, "https://b.com/", 9), Err(Erro::SemConexao));
        let _ = std::fs::remove_dir_all(&d);
    }
}
