//! Legendas em texto: arquivos .srt, .vtt, .ass e .ssa, e as faixas guardadas dentro de
//! arquivos .mkv/.webm e .mp4/.mov/.m4v (lidas aqui mesmo, sem depender de programa nenhum).

use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

pub const EXTS: &[&str] = &["srt", "vtt", "ass", "ssa"];

#[derive(Clone, Debug, PartialEq)]
pub struct Fala {
    pub ini: f64,
    pub fim: f64,
    pub texto: String,
    /// Vai em cima da imagem em vez de embaixo.
    pub topo: bool,
}

// ---------------------------------------------------------------- texto

/// Bytes para texto: UTF-8, UTF-16 com marca, ou o antigo Windows-1252.
pub fn decodificar(b: &[u8]) -> String {
    match b {
        [0xEF, 0xBB, 0xBF, r @ ..] => String::from_utf8_lossy(r).into_owned(),
        [0xFF, 0xFE, r @ ..] => String::from_utf16_lossy(&r.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()),
        [0xFE, 0xFF, r @ ..] => String::from_utf16_lossy(&r.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect::<Vec<_>>()),
        _ => match std::str::from_utf8(b) {
            Ok(s) => s.to_string(),
            Err(_) => b.iter().map(|c| cp1252(*c)).collect(),
        },
    }
}

fn cp1252(c: u8) -> char {
    const T: [u16; 32] = [
        0x20AC, 0x81, 0x201A, 0x192, 0x201E, 0x2026, 0x2020, 0x2021, 0x2C6, 0x2030, 0x160, 0x2039, 0x152, 0x8D, 0x17D, 0x8F, 0x90, 0x2018, 0x2019, 0x201C,
        0x201D, 0x2022, 0x2013, 0x2014, 0x2DC, 0x2122, 0x161, 0x203A, 0x153, 0x9D, 0x17E, 0x178,
    ];
    if (0x80..0xA0).contains(&c) { char::from_u32(T[c as usize - 0x80] as u32).unwrap_or(' ') } else { c as char }
}

/// `1:02:03,456`, `02:03.456` ou `0:00:01.23` em segundos.
fn tempo(s: &str) -> Option<f64> {
    let mut total = 0.0;
    let mut n = 0;
    for p in s.trim().replace(',', ".").split(':') {
        let v: f64 = p.trim().parse().ok()?;
        if v < 0.0 || !v.is_finite() {
            return None;
        }
        total = total * 60.0 + v;
        n += 1;
    }
    (2..=3).contains(&n).then_some(total)
}

fn entidades(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", " ").replace("&lrm;", "").replace("&rlm;", "").replace("&quot;", "\"").replace("&amp;", "&")
}

/// Tira `<i>`, `<font ...>`, `<v Nome>` e `{\an8}`; diz se a marca pede o alto da tela.
fn limpar(s: &str) -> (String, bool) {
    let mut out = String::with_capacity(s.len());
    let mut topo = false;
    let mut desenho = false;
    let mut resto = s;
    while let Some(c) = resto.chars().next() {
        if c == '{' {
            if let Some(f) = resto.find('}') {
                let m = &resto[1..f];
                if m.contains('\\') {
                    topo |= ["\\an7", "\\an8", "\\an9", "\\a5", "\\a6", "\\a7"].iter().any(|t| m.contains(t));
                    for p in m.split('\\') {
                        if let Some(n) = p.strip_prefix('p').and_then(|n| n.trim().parse::<u32>().ok()) {
                            desenho = n > 0;
                        }
                    }
                    resto = &resto[f + 1..];
                    continue;
                }
            }
        }
        if c == '<' {
            // Só é marca se vier letra, barra ou número (tempo do VTT); "a < b" fica como está.
            let marca = resto[1..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '/');
            if let Some(f) = resto.find('>').filter(|_| marca) {
                resto = &resto[f + 1..];
                continue;
            }
        }
        if !desenho {
            out.push(c);
        }
        resto = &resto[c.len_utf8()..];
    }
    let out = out.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n");
    (entidades(&out), topo)
}

fn arrumar(mut v: Vec<Fala>) -> Vec<Fala> {
    v.retain(|f| !f.texto.is_empty() && f.fim > f.ini);
    v.sort_by(|a, b| a.ini.total_cmp(&b.ini));
    v
}

/// SRT e VTT: blocos com uma linha de tempo `a --> b`.
pub fn ler_srt_vtt(t: &str) -> Vec<Fala> {
    let mut v = Vec::new();
    let linhas: Vec<&str> = t.lines().map(|l| l.trim_end_matches('\r')).collect();
    let tempos = |l: &str| -> Option<(f64, f64, bool)> {
        let (a, b) = l.split_once("-->")?;
        let b = b.trim();
        let (b, op) = b.split_once(char::is_whitespace).unwrap_or((b, ""));
        // `line:0` ou uma porcentagem baixa põem a fala no alto.
        let topo = op.split_whitespace().filter_map(|o| o.strip_prefix("line:")).any(|l| {
            let l = l.split(',').next().unwrap_or("");
            match l.strip_suffix('%') {
                Some(p) => p.parse::<f32>().is_ok_and(|p| p < 40.0),
                None => l.parse::<i32>().is_ok_and(|n| (0..5).contains(&n)),
            }
        });
        Some((tempo(a)?, tempo(b)?, topo))
    };
    let mut i = 0;
    while i < linhas.len() {
        let Some((ini, fim, topo)) = tempos(linhas[i]) else {
            i += 1;
            continue;
        };
        i += 1;
        let mut txt = Vec::new();
        while i < linhas.len() && !linhas[i].trim().is_empty() && tempos(linhas[i]).is_none() {
            txt.push(linhas[i]);
            i += 1;
        }
        // Sem linha em branco entre os blocos: o número do próximo não é fala.
        if i < linhas.len() && tempos(linhas[i]).is_some() && txt.last().is_some_and(|l| l.trim().parse::<u32>().is_ok()) {
            txt.pop();
        }
        let (texto, t2) = limpar(&txt.join("\n"));
        v.push(Fala { ini, fim, texto, topo: topo || t2 });
    }
    arrumar(v)
}

fn texto_ass(s: &str) -> (String, bool) {
    limpar(&s.replace("\\N", "\n").replace("\\n", "\n").replace("\\h", " "))
}

pub fn ler_ass(t: &str) -> Vec<Fala> {
    let mut v = Vec::new();
    let mut secao = String::new();
    let mut formato: Vec<String> = Vec::new();
    let mut estilos: Vec<(String, bool)> = Vec::new();
    let campos = |s: &str| s.split(',').map(|c| c.trim().to_ascii_lowercase()).collect::<Vec<_>>();
    let mut legado = false;
    for l in t.lines() {
        let l = l.trim();
        if l.starts_with('[') {
            secao = l.to_ascii_lowercase();
            legado = secao.starts_with("[v4 styles") || (legado && secao.starts_with("[events"));
            formato.clear();
            continue;
        }
        let Some((chave, valor)) = l.split_once(':') else { continue };
        let valor = valor.trim_start();
        match chave.trim().to_ascii_lowercase().as_str() {
            "format" => formato = campos(valor),
            "style" if secao.contains("styles") => {
                let c: Vec<&str> = valor.split(',').collect();
                let pega = |n: &str| formato.iter().position(|f| f == n).and_then(|i| c.get(i)).map(|s| s.trim());
                let al = pega("alignment").and_then(|a| a.parse::<u32>().ok()).unwrap_or(2);
                let topo = if legado { (5..=7).contains(&al) } else { (7..=9).contains(&al) };
                if let Some(n) = pega("name") {
                    estilos.push((n.trim_start_matches('*').to_string(), topo));
                }
            }
            "dialogue" if secao.starts_with("[events") => {
                if formato.is_empty() {
                    formato = campos("layer,start,end,style,name,marginl,marginr,marginv,effect,text");
                }
                let c: Vec<&str> = valor.splitn(formato.len(), ',').collect();
                let pega = |n: &str| formato.iter().position(|f| f == n).and_then(|i| c.get(i)).copied();
                let (Some(ini), Some(fim), Some(txt)) = (pega("start").and_then(tempo), pega("end").and_then(tempo), pega("text")) else { continue };
                let (texto, t2) = texto_ass(txt);
                let est = pega("style").unwrap_or("").trim().trim_start_matches('*').to_string();
                let topo = t2 || estilos.iter().any(|(n, t)| *t && *n == est);
                v.push(Fala { ini, fim, texto, topo });
            }
            _ => {}
        }
    }
    arrumar(v)
}

pub fn ler_arquivo(p: &Path) -> Result<Vec<Fala>, String> {
    let tam = std::fs::metadata(p).map_err(|e| e.to_string())?.len();
    if tam > 50_000_000 {
        return Err("o arquivo é grande demais para ser uma legenda".into());
    }
    let t = decodificar(&std::fs::read(p).map_err(|e| e.to_string())?);
    let ext = p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let v = if ext == "ass" || ext == "ssa" || t.contains("[Events]") { ler_ass(&t) } else { ler_srt_vtt(&t) };
    if v.is_empty() { Err("não há nenhuma fala neste arquivo".into()) } else { Ok(v) }
}

/// Arquivos de legenda ao lado do vídeo com o mesmo nome (`filme.srt`, `filme.pt-BR.srt`).
/// O de nome igual vem primeiro, depois os em português.
pub fn vizinhas(video: &Path) -> Vec<PathBuf> {
    let (Some(dir), Some(nome)) = (video.parent(), video.file_stem()) else { return Vec::new() };
    let nome = nome.to_string_lossy().to_lowercase();
    let mut v: Vec<(u8, PathBuf)> = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        let ext = p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        if !EXTS.contains(&ext.as_str()) {
            continue;
        }
        let s = p.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
        let Some(resto) = s.strip_prefix(&nome) else { continue };
        let ordem = match resto {
            "" => 0,
            r if r.starts_with(['.', '-', '_', ' ']) => {
                let r = &r[1..];
                if r.starts_with("pt") || r.starts_with("por") { 1 } else { 2 }
            }
            _ => continue,
        };
        v.push((ordem, p));
    }
    v.sort();
    v.into_iter().map(|x| x.1).collect()
}

/// O que mostrar em `t`: (embaixo, em cima).
pub fn em(v: &[Fala], t: f64) -> (String, String) {
    let fim = v.partition_point(|f| f.ini <= t);
    let (mut baixo, mut cima) = (Vec::new(), Vec::new());
    // Falas longas podem ter começado bem antes; 200 para trás cobre qualquer caso real.
    for f in &v[fim.saturating_sub(200)..fim] {
        if f.fim > t {
            let l = if f.topo { &mut cima } else { &mut baixo };
            if !l.contains(&f.texto.as_str()) {
                l.push(f.texto.as_str());
            }
        }
    }
    (baixo.join("\n"), cima.join("\n"))
}

// ---------------------------------------------------------------- dentro do vídeo

#[derive(Clone, Debug, PartialEq)]
pub struct Embutida {
    pub id: u64,
    pub nome: String,
}

fn nome_faixa(n: usize, idioma: &str, nome: &str) -> String {
    let i = crate::mf::idioma(idioma);
    let mut p = vec![if i.is_empty() { format!("Legenda {n}") } else { i }];
    if !nome.trim().is_empty() {
        p.push(nome.trim().to_string());
    }
    format!("{} (no vídeo)", p.join(" · "))
}

fn e_mkv(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("mkv") || e.eq_ignore_ascii_case("webm") || e.eq_ignore_ascii_case("mka"))
}

fn e_mp4(p: &Path) -> bool {
    p.extension().is_some_and(|e| ["mp4", "m4v", "mov"].iter().any(|x| e.eq_ignore_ascii_case(x)))
}

/// Faixas de legenda em texto que o vídeo traz.
pub fn embutidas(p: &Path) -> Vec<Embutida> {
    let r = if e_mkv(p) {
        mkv_faixas(p).map(|(_, v)| v.into_iter().enumerate().map(|(i, f)| Embutida { id: f.num, nome: nome_faixa(i + 1, &f.idioma, &f.nome) }).collect())
    } else if e_mp4(p) {
        mp4_faixas(p).map(|v| v.into_iter().enumerate().map(|(i, f)| Embutida { id: f.id, nome: nome_faixa(i + 1, &f.idioma, "") }).collect())
    } else {
        None
    };
    r.unwrap_or_default()
}

/// Lê todas as falas de uma faixa embutida. Pode demorar em arquivo grande; `parar` cancela.
pub fn ler_embutida(p: &Path, id: u64, parar: &AtomicBool) -> Result<Vec<Fala>, String> {
    let r = if e_mkv(p) { mkv_ler(p, id, parar) } else { mp4_ler(p, id) };
    match r {
        Some(v) if !v.is_empty() => Ok(v),
        _ => Err("não deu para ler esta legenda do vídeo".into()),
    }
}

// Matroska

struct Ebml {
    r: BufReader<File>,
    pos: u64,
    tam: u64,
}

impl Ebml {
    fn abrir(p: &Path) -> Option<Self> {
        let f = File::open(p).ok()?;
        let tam = f.metadata().ok()?.len();
        Some(Ebml { r: BufReader::with_capacity(1 << 16, f), pos: 0, tam })
    }

    fn bytes(&mut self, n: u64) -> Option<Vec<u8>> {
        if n > 32_000_000 || self.pos + n > self.tam {
            return None;
        }
        let mut b = vec![0; n as usize];
        self.r.read_exact(&mut b).ok()?;
        self.pos += n;
        Some(b)
    }

    fn pular(&mut self, n: u64) -> Option<()> {
        if self.pos.checked_add(n)? > self.tam {
            return None;
        }
        self.r.seek_relative(n as i64).ok()?;
        self.pos += n;
        Some(())
    }

    fn vint(&mut self, tirar: bool) -> Option<u64> {
        let b = self.bytes(1)?[0];
        let n = b.leading_zeros() as u64;
        if n > 7 {
            return None;
        }
        let mut v = if tirar { b as u64 & ((1u64 << (7 - n)) - 1) } else { b as u64 };
        for x in self.bytes(n)? {
            v = v << 8 | x as u64;
        }
        // Tamanho desconhecido (gravação ao vivo): tudo 1.
        if tirar && v == (1u64 << (7 * (n + 1))) - 1 {
            return Some(u64::MAX);
        }
        Some(v)
    }

    /// (id, tamanho do conteúdo).
    fn elemento(&mut self) -> Option<(u64, u64)> {
        Some((self.vint(false)?, self.vint(true)?))
    }
}

fn num(b: &[u8]) -> u64 {
    b.iter().fold(0, |v, x| v << 8 | *x as u64)
}

/// Percorre os elementos dentro de um bloco já lido.
fn filhos(b: &[u8]) -> Vec<(u64, &[u8])> {
    let mut v = Vec::new();
    let mut i = 0;
    let vint = |i: &mut usize, tirar: bool| -> Option<u64> {
        let p = *b.get(*i)?;
        let n = p.leading_zeros() as usize;
        if n > 7 {
            return None;
        }
        let mut v = if tirar { p as u64 & ((1u64 << (7 - n)) - 1) } else { p as u64 };
        for k in 1..=n {
            v = v << 8 | *b.get(*i + k)? as u64;
        }
        *i += n + 1;
        Some(v)
    };
    while i < b.len() {
        let (Some(id), Some(t)) = (vint(&mut i, false), vint(&mut i, true)) else { break };
        let Some(c) = (t as usize).checked_add(i).and_then(|f| b.get(i..f)) else { break };
        v.push((id, c));
        i += t as usize;
    }
    v
}

#[derive(Default, Clone)]
struct FaixaMkv {
    num: u64,
    tipo: u64,
    codec: String,
    idioma: String,
    nome: String,
    /// 0: zlib; 3: começo comum tirado.
    compressao: Option<(u64, Vec<u8>)>,
}

fn faixa_mkv(b: &[u8]) -> FaixaMkv {
    let mut f = FaixaMkv { idioma: "eng".into(), ..Default::default() };
    let txt = |b: &[u8]| String::from_utf8_lossy(b).trim_end_matches('\0').to_string();
    for (id, c) in filhos(b) {
        match id {
            0xD7 => f.num = num(c),
            0x83 => f.tipo = num(c),
            0x86 => f.codec = txt(c),
            0x22B59C | 0x22B59D => f.idioma = txt(c),
            0x536E => f.nome = txt(c),
            0x6D80 => {
                for (_, enc) in filhos(c).into_iter().filter(|x| x.0 == 0x6240) {
                    for (_, comp) in filhos(enc).into_iter().filter(|x| x.0 == 0x5034) {
                        let mut r = (0, Vec::new());
                        for (id, c) in filhos(comp) {
                            match id {
                                0x4254 => r.0 = num(c),
                                0x4255 => r.1 = c.to_vec(),
                                _ => {}
                            }
                        }
                        f.compressao = Some(r);
                    }
                }
            }
            _ => {}
        }
    }
    f
}

fn legivel(f: &FaixaMkv) -> bool {
    f.tipo == 0x11 && f.codec.starts_with("S_TEXT/") && f.compressao.as_ref().is_none_or(|c| c.0 == 0 || c.0 == 3)
}

const SEGMENTO: u64 = 0x18538067;
const CLUSTER: u64 = 0x1F43B675;
const TRILHAS: u64 = 0x1654AE6B;
const INFO: u64 = 0x1549A966;

/// (escala do tempo em ns, faixas de texto).
fn mkv_faixas(p: &Path) -> Option<(u64, Vec<FaixaMkv>)> {
    let mut e = Ebml::abrir(p)?;
    let mut escala = 1_000_000;
    loop {
        let (id, t) = e.elemento()?;
        match id {
            SEGMENTO => {}
            INFO => {
                if let Some((_, c)) = filhos(&e.bytes(t)?).into_iter().find(|x| x.0 == 0x2AD7B1) {
                    escala = num(c).max(1);
                }
            }
            TRILHAS => {
                let b = e.bytes(t)?;
                let v = filhos(&b).into_iter().filter(|x| x.0 == 0xAE).map(|x| faixa_mkv(x.1)).filter(legivel).collect();
                return Some((escala, v));
            }
            CLUSTER => return None,
            _ => e.pular(t)?,
        }
    }
}

fn mkv_ler(p: &Path, id: u64, parar: &AtomicBool) -> Option<Vec<Fala>> {
    let (escala, fx) = mkv_faixas(p)?;
    let f = fx.into_iter().find(|f| f.num == id)?;
    let mut e = Ebml::abrir(p)?;
    let ass = f.codec.contains("ASS") || f.codec.contains("SSA");
    let mut v: Vec<Fala> = Vec::new();
    let (mut base, mut nosso, mut n) = (0u64, false, 0u32);
    let s = |t: f64| t * escala as f64 / 1e9;
    // Arquivo cortado no meio: fica com o que já leu.
    while let Some((el, t)) = e.elemento() {
        n = n.wrapping_add(1);
        if n % 4096 == 0 && parar.load(Ordering::Relaxed) {
            return None;
        }
        let ok = match el {
            SEGMENTO | CLUSTER => Some(()),
            0xA0 => {
                nosso = false;
                Some(())
            }
            0xE7 => e.bytes(t).map(|b| base = num(&b)),
            0x9B => e.bytes(t).map(|b| {
                if let (true, Some(u)) = (nosso, v.last_mut()) {
                    u.fim = u.ini + s(num(&b) as f64);
                }
            }),
            0xA1 | 0xA3 => (|| {
                let ini = e.pos;
                let faixa = e.vint(true)?;
                let resto = t.checked_sub(e.pos - ini)?;
                if faixa != id {
                    nosso = false;
                    return e.pular(resto);
                }
                let b = e.bytes(resto)?;
                let rel = i16::from_be_bytes([*b.first()?, *b.get(1)?]);
                let d = b.get(3..)?;
                let d = match &f.compressao {
                    Some((0, _)) => miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(d, 1 << 20).ok()?,
                    Some((_, pre)) => [pre.as_slice(), d].concat(),
                    None => d.to_vec(),
                };
                let t = decodificar(&d);
                let (texto, topo) = if ass { texto_ass(t.splitn(9, ',').nth(8).unwrap_or("")) } else { limpar(&t) };
                let ini = s(base as f64 + rel as f64);
                // Sem duração gravada: 4 s, ou até a próxima fala.
                v.push(Fala { ini, fim: ini + 4.0, texto, topo });
                nosso = true;
                Some(())
            })(),
            _ if t == u64::MAX => None,
            _ => e.pular(t),
        };
        if ok.is_none() {
            break;
        }
    }
    Some(arrumar(v))
}

// MP4

struct FaixaMp4 {
    id: u64,
    idioma: String,
    codec: [u8; 4],
    escala: u32,
    stbl: Vec<u8>,
}

fn caixas(b: &[u8]) -> Vec<([u8; 4], &[u8])> {
    let mut v = Vec::new();
    let mut i = 0usize;
    while let Some(c) = b.get(i..i + 8) {
        let mut t = u32::from_be_bytes([c[0], c[1], c[2], c[3]]) as usize;
        let mut cab = 8;
        if t == 1 {
            let Some(g) = b.get(i + 8..i + 16) else { break };
            (t, cab) = (num(g) as usize, 16);
        } else if t == 0 {
            t = b.len() - i;
        }
        let Some(d) = i.checked_add(t).and_then(|f| b.get(i + cab..f)) else { break };
        v.push(([c[4], c[5], c[6], c[7]], d));
        i += t;
    }
    v
}

fn caixa<'a>(b: &'a [u8], n: &[u8; 4]) -> Option<&'a [u8]> {
    caixas(b).into_iter().find(|c| c.0 == *n).map(|c| c.1)
}

fn u32em(b: &[u8], i: usize) -> Option<u32> {
    b.get(i..i + 4).map(|c| num(c) as u32)
}

/// A caixa `moov`: a descrição das faixas do MP4.
fn mp4_moov(p: &Path) -> Option<Vec<u8>> {
    let mut f = File::open(p).ok()?;
    let tam = f.metadata().ok()?.len();
    let mut pos = 0u64;
    loop {
        let mut c = [0u8; 16];
        f.seek(SeekFrom::Start(pos)).ok()?;
        f.read_exact(&mut c[..8]).ok()?;
        let mut t = num(&c[..4]);
        let mut cab = 8;
        if t == 1 {
            f.read_exact(&mut c[8..]).ok()?;
            (t, cab) = (num(&c[8..]), 16);
        } else if t == 0 {
            t = tam - pos;
        }
        if t < cab {
            return None;
        }
        if &c[4..8] == b"moov" {
            if t > 128_000_000 || pos + t > tam {
                return None;
            }
            let mut b = vec![0; (t - cab) as usize];
            f.read_exact(&mut b).ok()?;
            return Some(b);
        }
        pos = pos.checked_add(t)?;
    }
}

/// Imagem e som de um MP4 na ordem do arquivo: (é som, está ligada).
pub fn mp4_trilhas(p: &Path) -> Option<Vec<(bool, bool)>> {
    if !e_mp4(p) {
        return None;
    }
    let moov = mp4_moov(p)?;
    let v = caixas(&moov).into_iter().filter(|c| c.0 == *b"trak").filter_map(|(_, trak)| {
        let tipo = caixa(caixa(trak, b"mdia")?, b"hdlr")?.get(8..12)?;
        let ligada = caixa(trak, b"tkhd")?.get(3)? & 1 != 0;
        match tipo {
            b"soun" => Some((true, ligada)),
            b"vide" => Some((false, ligada)),
            _ => None,
        }
    });
    Some(v.collect())
}

fn mp4_faixas(p: &Path) -> Option<Vec<FaixaMp4>> {
    let moov = mp4_moov(p)?;
    let mut v = Vec::new();
    for (i, (_, trak)) in caixas(&moov).into_iter().filter(|c| c.0 == *b"trak").enumerate() {
        let um = || -> Option<FaixaMp4> {
            let mdia = caixa(trak, b"mdia")?;
            let hdlr = caixa(mdia, b"hdlr")?;
            if ![b"sbtl", b"text", b"subt"].iter().any(|t| hdlr.get(8..12) == Some(&t[..])) {
                return None;
            }
            let mdhd = caixa(mdia, b"mdhd")?;
            let v1 = *mdhd.first()? == 1;
            let escala = u32em(mdhd, if v1 { 20 } else { 12 })?.max(1);
            let l = num(mdhd.get(if v1 { 32..34 } else { 20..22 })?);
            let idioma = [10, 5, 0].iter().map(|s| ((l >> s & 31) as u8 + 0x60) as char).collect();
            let stbl = caixa(caixa(mdia, b"minf")?, b"stbl")?;
            let codec: [u8; 4] = caixa(stbl, b"stsd")?.get(12..16)?.try_into().ok()?;
            matches!(&codec, b"tx3g" | b"text" | b"wvtt").then(|| FaixaMp4 { id: i as u64, idioma, codec, escala, stbl: stbl.to_vec() })
        };
        v.extend(um());
    }
    Some(v)
}

fn mp4_ler(p: &Path, id: u64) -> Option<Vec<Fala>> {
    let f = mp4_faixas(p)?.into_iter().find(|f| f.id == id)?;
    let st = &f.stbl;
    let stsz = caixa(st, b"stsz")?;
    let (fixo, n) = (u32em(stsz, 4)?, u32em(stsz, 8)? as usize);
    if n > 1_000_000 {
        return None;
    }
    let tams: Vec<u32> = (0..n).map(|i| if fixo > 0 { Some(fixo) } else { u32em(stsz, 12 + i * 4) }).collect::<Option<_>>()?;
    let stts = caixa(st, b"stts")?;
    let mut durs = Vec::with_capacity(n);
    for i in 0..u32em(stts, 4)? as usize {
        let (c, d) = (u32em(stts, 8 + i * 8)?, u32em(stts, 12 + i * 8)?);
        durs.extend(std::iter::repeat_n(d, (c as usize).min(n - durs.len())));
    }
    let blocos: Vec<u64> = if let Some(b) = caixa(st, b"stco") {
        (0..u32em(b, 4)? as usize).map(|i| u32em(b, 8 + i * 4).map(u64::from)).collect::<Option<_>>()?
    } else {
        let b = caixa(st, b"co64")?;
        (0..u32em(b, 4)? as usize).map(|i| b.get(8 + i * 8..16 + i * 8).map(num)).collect::<Option<_>>()?
    };
    let stsc = caixa(st, b"stsc")?;
    let regras: Vec<(u32, u32)> = (0..u32em(stsc, 4)? as usize).map(|i| Some((u32em(stsc, 8 + i * 12)?, u32em(stsc, 12 + i * 12)?))).collect::<Option<_>>()?;
    let mut arq = File::open(p).ok()?;
    let (mut i, mut t) = (0usize, 0u64);
    let mut v = Vec::new();
    for (k, bl) in blocos.iter().enumerate() {
        let por = regras.iter().take_while(|r| r.0 as usize <= k + 1).last()?.1;
        let mut pos = *bl;
        for _ in 0..por {
            let (Some(&tam), Some(&d)) = (tams.get(i), durs.get(i)) else { break };
            i += 1;
            let ini = t as f64 / f.escala as f64;
            t += d as u64;
            let mut b = vec![0; tam.min(1 << 20) as usize];
            arq.seek(SeekFrom::Start(pos)).ok()?;
            arq.read_exact(&mut b).ok()?;
            pos += tam as u64;
            let txt = if &f.codec == b"wvtt" {
                caixas(&b).into_iter().filter(|c| c.0 == *b"vttc").filter_map(|c| caixa(c.1, b"payl")).map(decodificar).collect::<Vec<_>>().join("\n")
            } else {
                let n = num(b.get(..2).unwrap_or(&[])) as usize;
                decodificar(b.get(2..2 + n).unwrap_or(&[]))
            };
            let (texto, topo) = limpar(&txt);
            v.push(Fala { ini, fim: t as f64 / f.escala as f64, texto, topo });
        }
    }
    Some(arrumar(v))
}

// ---------------------------------------------------------------- arquivos inventados

#[cfg(test)]
pub mod sintetico {
    /// Elemento Matroska.
    pub fn el(id: u64, c: &[u8]) -> Vec<u8> {
        let mut v: Vec<u8> = id.to_be_bytes().into_iter().skip_while(|b| *b == 0).collect();
        v.extend_from_slice(&(0x1000_0000u32 | c.len() as u32).to_be_bytes());
        v.extend_from_slice(c);
        v
    }

    /// Caixa MP4.
    pub fn cx(n: &[u8; 4], c: &[u8]) -> Vec<u8> {
        let mut v = (c.len() as u32 + 8).to_be_bytes().to_vec();
        v.extend_from_slice(n);
        v.extend_from_slice(c);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::sintetico::{cx, el};
    use super::*;

    fn f(ini: f64, fim: f64, t: &str, topo: bool) -> Fala {
        Fala { ini, fim, texto: t.into(), topo }
    }

    #[test]
    fn srt() {
        let t = "1\r\n00:00:01,500 --> 00:00:03,000\r\n<i>Olá</i>,\r\n<font color=\"red\">mundo</font>\r\n\r\n2\r\n0:01:02.25 --> 0:01:03,5\r\n{\\an8}Em cima\r\n3\r\n00:01:04,000 --> 00:01:05,000\r\n3 < 5 & tudo bem\r\n\r\n4\r\nlixo\r\n";
        assert_eq!(ler_srt_vtt(t), vec![f(1.5, 3.0, "Olá,\nmundo", false), f(62.25, 63.5, "Em cima", true), f(64.0, 65.0, "3 < 5 & tudo bem", false)]);
        assert!(ler_srt_vtt("").is_empty());
        assert!(ler_srt_vtt("a --> b\nx\n--> \n").is_empty());
    }

    #[test]
    fn vtt() {
        let t = "WEBVTT - título\n\nNOTE comentário\n\nSTYLE\n::cue { color: red }\n\nfala1\n00:01.000 --> 00:02.500 align:start line:0\n<v Ana>Oi &amp; tchau\n\n1:00:00.000 --> 1:00:01.000 line:90%\n<c.amarelo>Fim</c>\n";
        assert_eq!(ler_srt_vtt(t), vec![f(1.0, 2.5, "Oi & tchau", true), f(3600.0, 3601.0, "Fim", false)]);
    }

    #[test]
    fn ass() {
        let t = "[Script Info]\nTitle: x\n[V4+ Styles]\nFormat: Name, Fontname, Alignment\nStyle: Default,Arial,2\nStyle: Placa,Arial,8\n[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\nComment: 0,0:00:00.00,0:00:09.00,Default,,0,0,0,,não\nDialogue: 0,0:00:05.10,0:00:06.00,Placa,,0,0,0,,Placa\nDialogue: 0,0:00:01.00,0:00:02.50,Default,,0,0,0,,{\\i1}Oi{\\i0}, você\\Ntudo bem?\nDialogue: 0,0:00:03.00,0:00:04.00,Default,,0,0,0,,{\\p1}m 0 0 l 10 10{\\p0}\n";
        assert_eq!(ler_ass(t), vec![f(1.0, 2.5, "Oi, você\ntudo bem?", false), f(5.1, 6.0, "Placa", true)]);
    }

    #[test]
    fn codificacoes() {
        assert_eq!(decodificar("ação".as_bytes()), "ação");
        assert_eq!(decodificar(&[b'a', 0xE7, 0xE3, b'o', 0x80]), "ação€");
        let mut u = vec![0xFF, 0xFE];
        u.extend("ação".encode_utf16().flat_map(|c| c.to_le_bytes()));
        assert_eq!(decodificar(&u), "ação");
    }

    #[test]
    fn fala_do_momento() {
        let v = vec![f(1.0, 5.0, "a", false), f(2.0, 3.0, "b", false), f(2.0, 3.0, "c", true)];
        assert_eq!(em(&v, 0.5), (String::new(), String::new()));
        assert_eq!(em(&v, 2.5), ("a\nb".into(), "c".into()));
        assert_eq!(em(&v, 3.0), ("a".into(), String::new()));
        assert_eq!(em(&v, 5.0), (String::new(), String::new()));
    }

    #[test]
    fn vizinhas_do_video() {
        let d = std::env::temp_dir().join(format!("mp-leg-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        for n in ["Filme.mp4", "filme.en.srt", "Filme.pt-BR.srt", "Filme.vtt", "Filme 2.txt", "Filmes.srt", "Outro.srt"] {
            std::fs::write(d.join(n), "1\n00:00:01,000 --> 00:00:02,000\noi\n").unwrap();
        }
        let v: Vec<String> = vizinhas(&d.join("Filme.mp4")).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
        assert_eq!(v, ["Filme.vtt", "Filme.pt-BR.srt", "filme.en.srt"]);
        assert_eq!(ler_arquivo(&d.join("Filme.vtt")).unwrap().len(), 1);
        std::fs::write(d.join("vazia.srt"), "nada").unwrap();
        assert!(ler_arquivo(&d.join("vazia.srt")).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn dentro_do_mkv() {
        let faixa = |n: u8, codec: &str, tipo: u8, extra: Vec<u8>| {
            el(0xAE, &[el(0xD7, &[n]), el(0x83, &[tipo]), el(0x86, codec.as_bytes()), el(0x22B59C, b"por"), extra].concat())
        };
        let zlib = el(0x6D80, &el(0x6240, &el(0x5034, &el(0x4254, &[0]))));
        let bloco = |n: u8, t: i16, d: &[u8]| [&[0x80 | n][..], &t.to_be_bytes(), &[0], d].concat();
        let seg = [
            el(INFO, &el(0x2AD7B1, &1_000_000u32.to_be_bytes())),
            el(TRILHAS, &[faixa(1, "V_MPEG4/ISO/AVC", 1, vec![]), faixa(2, "S_TEXT/UTF8", 0x11, el(0x536E, b"Completa")), faixa(3, "S_TEXT/ASS", 0x11, zlib), faixa(4, "S_HDMV/PGS", 0x11, vec![])].concat()),
            el(CLUSTER, &[el(0xE7, &[0x03, 0xE8]), el(0xA3, &bloco(1, 0, &[9; 500])), el(0xA0, &[el(0xA1, &bloco(2, 500, "<i>Olá</i>".as_bytes())), el(0x9B, &[0x07, 0xD0])].concat()), el(0xA0, &[el(0xA1, &bloco(1, 40, &[1; 90])), el(0x9B, &[40])].concat())].concat()),
            el(CLUSTER, &[el(0xE7, &[0x27, 0x10]), el(0xA0, &[el(0xA1, &bloco(3, -100, &miniz_oxide::deflate::compress_to_vec_zlib(b"0,0,Default,,0,0,0,,{\\an8}Oi,\\Nvoc\xC3\xAA", 6))), el(0x9B, &[0x03, 0xE8])].concat()), el(0xA3, &bloco(2, 0, b"fim"))].concat()),
        ]
        .concat();
        let p = std::env::temp_dir().join(format!("mp-{}.mkv", std::process::id()));
        std::fs::write(&p, [el(0x1A45DFA3, &[]), el(SEGMENTO, &seg)].concat()).unwrap();
        let e = embutidas(&p);
        assert_eq!(e.iter().map(|e| (e.id, e.nome.as_str())).collect::<Vec<_>>(), [(2, "Português · Completa (no vídeo)"), (3, "Português (no vídeo)")]);
        let nao = AtomicBool::new(false);
        assert_eq!(ler_embutida(&p, 2, &nao).unwrap(), vec![f(1.5, 3.5, "Olá", false), f(10.0, 14.0, "fim", false)]);
        assert_eq!(ler_embutida(&p, 3, &nao).unwrap(), vec![f(9.9, 10.9, "Oi,\nvocê", true)]);
        // Arquivo cortado ou lixo não pode derrubar o app.
        let b = std::fs::read(&p).unwrap();
        for n in (0..b.len()).step_by(7) {
            std::fs::write(&p, &b[..n]).unwrap();
            let _ = (embutidas(&p), ler_embutida(&p, 2, &nao));
        }
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn dentro_do_mp4() {
        let am = |t: &str| [&(t.len() as u16).to_be_bytes()[..], t.as_bytes()].concat();
        let (a, vazio, c) = (am("Olá"), am(""), am("tchau"));
        let ftyp = cx(b"ftyp", b"isom0000");
        let mdat = cx(b"mdat", &[a.clone(), vazio.clone(), c.clone()].concat());
        let ini = ftyp.len() as u32 + 8;
        let u = |v: &[u32]| v.iter().flat_map(|x| x.to_be_bytes()).collect::<Vec<u8>>();
        let stbl = [
            cx(b"stsd", &[u(&[0, 1]), cx(b"tx3g", &[0; 30])].concat()),
            cx(b"stts", &u(&[0, 2, 2, 1000, 1, 500])),
            cx(b"stsc", &u(&[0, 2, 1, 2, 1, 2, 1, 1])),
            cx(b"stsz", &u(&[0, 0, 3, a.len() as u32, 2, c.len() as u32])),
            cx(b"stco", &u(&[0, 2, ini, ini + a.len() as u32 + 2])),
        ]
        .concat();
        let por = ((b'p' - 0x60) as u32) << 10 | ((b'o' - 0x60) as u32) << 5 | (b'r' - 0x60) as u32;
        let mdia = [cx(b"mdhd", &u(&[0, 0, 0, 1000, 2500, por << 16])), cx(b"hdlr", &[u(&[0, 0]), b"sbtl".to_vec(), vec![0; 12]].concat()), cx(b"minf", &cx(b"stbl", &stbl))].concat();
        let p = std::env::temp_dir().join(format!("mp-leg-{}.mp4", std::process::id()));
        let tudo = [ftyp, mdat, cx(b"moov", &cx(b"trak", &cx(b"mdia", &mdia)))].concat();
        std::fs::write(&p, &tudo).unwrap();
        assert_eq!(embutidas(&p), vec![Embutida { id: 0, nome: "Português (no vídeo)".into() }]);
        assert_eq!(ler_embutida(&p, 0, &AtomicBool::new(false)).unwrap(), vec![f(0.0, 1.0, "Olá", false), f(2.0, 2.5, "tchau", false)]);
        for n in (0..tudo.len()).step_by(5) {
            std::fs::write(&p, &tudo[..n]).unwrap();
            let _ = (embutidas(&p), ler_embutida(&p, 0, &AtomicBool::new(false)));
        }
        let _ = std::fs::remove_file(&p);
    }
}
